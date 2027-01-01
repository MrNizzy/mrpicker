//! Notification-area icon and context menu.

use std::fmt;

#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::{WM_CONTEXTMENU, WM_LBUTTONUP, WM_RBUTTONUP};

pub const TRAY_ICON_ID: u32 = 1;
pub const TRAY_TOOLTIP: &str = "mrpicker";
pub const TRAY_CALLBACK_MESSAGE: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 1;

pub const MENU_PICK: u32 = 1;
pub const MENU_HISTORY: u32 = 4;
pub const MENU_SETTINGS: u32 = 2;
pub const MENU_TOUR: u32 = 5;
pub const MENU_QUIT: u32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayCommand {
    Pick,
    History,
    Settings,
    Quit,
}

/// Tray menu entries in display order before the separator and Quit.
pub const TRAY_MENU_ITEMS: [(u32, &str); 4] = [
    (MENU_PICK, crate::i18n::TRAY_PICK),
    (MENU_HISTORY, crate::i18n::HISTORY_SECTION),
    (MENU_SETTINGS, crate::i18n::TRAY_SETTINGS),
    (MENU_TOUR, crate::i18n::TRAY_TOUR),
];

use std::sync::atomic::{AtomicBool, Ordering};

static TOUR_REQUESTED: AtomicBool = AtomicBool::new(false);

/// Requests that the next Settings window presentation opens the tour from step 1.
pub fn request_tour() {
    TOUR_REQUESTED.store(true, Ordering::SeqCst);
}

/// Consumes a pending tray "Show tour" request.
pub fn take_tour_request() -> bool {
    TOUR_REQUESTED.swap(false, Ordering::SeqCst)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayClick {
    Pick,
    Menu,
}

pub fn tray_command_from_id(id: u32) -> Option<TrayCommand> {
    match id {
        MENU_PICK => Some(TrayCommand::Pick),
        MENU_HISTORY => Some(TrayCommand::History),
        // "Show tour" opens Settings; `decode_tray_selection` also flags the tour request.
        MENU_SETTINGS | MENU_TOUR => Some(TrayCommand::Settings),
        MENU_QUIT => Some(TrayCommand::Quit),
        _ => None,
    }
}

/// Decodes a popup-menu id into the host command and whether it should open the tour.
pub fn decode_tray_selection(id: u32) -> (Option<TrayCommand>, bool) {
    (tray_command_from_id(id), id == MENU_TOUR)
}

pub fn tray_action_for_message(message: u32) -> Option<TrayClick> {
    match message {
        WM_LBUTTONUP => Some(TrayClick::Pick),
        WM_RBUTTONUP | WM_CONTEXTMENU => Some(TrayClick::Menu),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayError {
    pub operation: &'static str,
    pub code: u32,
}

impl fmt::Display for TrayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "tray {} failed (error {})", self.operation, self.code)
    }
}

impl std::error::Error for TrayError {}

#[cfg(windows)]
pub use platform::{TrayIcon, show_tray_menu};

#[cfg(windows)]
mod platform {
    use super::{
        MENU_QUIT, TRAY_CALLBACK_MESSAGE, TRAY_ICON_ID, TRAY_MENU_ITEMS, TRAY_TOOLTIP,
        TrayCommand, TrayError, decode_tray_selection,
    };
    use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, POINT, WPARAM};
    use windows::Win32::UI::Shell::{
        NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_WARNING, NIM_ADD, NIM_DELETE, NIM_MODIFY,
        NOTIFYICONDATAW, Shell_NotifyIconW,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, IDI_APPLICATION, LoadIconW,
        MF_SEPARATOR, MF_STRING, PostMessageW, SetForegroundWindow, TPM_NONOTIFY, TPM_RETURNCMD,
        TPM_RIGHTBUTTON, TrackPopupMenu, WM_NULL,
    };
    use windows::core::PCWSTR;

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn fill_wide(buffer: &mut [u16], text: &str) {
        buffer.fill(0);
        if buffer.is_empty() {
            return;
        }
        for (index, unit) in text.encode_utf16().enumerate() {
            if index + 1 >= buffer.len() {
                break;
            }
            buffer[index] = unit;
        }
    }

    pub struct TrayIcon {
        data: NOTIFYICONDATAW,
        added: bool,
        // Owned app logo icon; destroyed after the tray entry is removed.
        _icon: Option<crate::appicon::AppIcon>,
    }

    impl TrayIcon {
        pub fn install(hwnd: HWND) -> Result<Self, TrayError> {
            let owned_icon = crate::appicon::app_icon_big();
            let icon = match owned_icon.as_ref() {
                Some(app_icon) => app_icon.handle(),
                None => unsafe { LoadIconW(HINSTANCE::default(), IDI_APPLICATION) }.map_err(
                    |error| TrayError {
                        operation: "icon load",
                        code: error.code().0 as u32,
                    },
                )?,
            };
            let mut data = NOTIFYICONDATAW {
                cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: hwnd,
                uID: TRAY_ICON_ID,
                uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
                uCallbackMessage: TRAY_CALLBACK_MESSAGE,
                hIcon: icon,
                ..Default::default()
            };
            fill_wide(&mut data.szTip, TRAY_TOOLTIP);
            let ok = unsafe { Shell_NotifyIconW(NIM_ADD, &data) };
            if ok.0 == 0 {
                return Err(TrayError {
                    operation: "add",
                    code: unsafe { windows::Win32::Foundation::GetLastError().0 },
                });
            }
            Ok(Self {
                data,
                added: true,
                _icon: owned_icon,
            })
        }

        /// Shows a balloon notification (tray notice for hotkey conflicts).
        pub fn notify(&self, title: &str, message: &str) -> bool {
            if !self.added {
                return false;
            }
            let mut data = self.data;
            data.uFlags = NIF_INFO;
            data.dwInfoFlags = NIIF_WARNING;
            data.Anonymous.uTimeout = 10_000;
            fill_wide(&mut data.szInfoTitle, title);
            fill_wide(&mut data.szInfo, message);
            let ok = unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) };
            ok.0 != 0
        }

        pub fn remove(&mut self) {
            if self.added {
                let mut data = self.data;
                data.uFlags = windows::Win32::UI::Shell::NOTIFY_ICON_DATA_FLAGS(0);
                unsafe {
                    let _ = Shell_NotifyIconW(NIM_DELETE, &data);
                }
                self.added = false;
            }
        }
    }

    impl Drop for TrayIcon {
        fn drop(&mut self) {
            self.remove();
        }
    }

    pub fn show_tray_menu(hwnd: HWND, lang: crate::i18n::Lang) -> Option<TrayCommand> {
        let menu = unsafe { CreatePopupMenu() }.ok()?;
        let labels: Vec<Vec<u16>> = TRAY_MENU_ITEMS
            .iter()
            .map(|(_, key)| wide(crate::i18n::tr(lang, key)))
            .collect();
        let quit_label = wide(crate::i18n::tr(lang, crate::i18n::TRAY_QUIT));
        let mut build = Ok(());
        for ((id, _), label) in TRAY_MENU_ITEMS.iter().zip(labels.iter()) {
            build = build.and_then(|()| unsafe {
                AppendMenuW(menu, MF_STRING, *id as usize, PCWSTR(label.as_ptr()))
            });
        }
        let build = build
            .and_then(|()| unsafe { AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null()) })
            .and_then(|()| unsafe {
                AppendMenuW(
                    menu,
                    MF_STRING,
                    MENU_QUIT as usize,
                    PCWSTR(quit_label.as_ptr()),
                )
            });
        if build.is_err() {
            unsafe {
                let _ = DestroyMenu(menu);
            }
            return None;
        }

        let mut point = POINT::default();
        unsafe {
            let _ = GetCursorPos(&mut point);
            let _ = SetForegroundWindow(hwnd);
        }
        let selected = unsafe {
            TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY,
                point.x,
                point.y,
                0,
                hwnd,
                None,
            )
        };
        let (command, requests_tour) = decode_tray_selection(selected.0 as u32);
        if requests_tour {
            super::request_tour();
        }
        unsafe {
            let _ = DestroyMenu(menu);
            let _ = PostMessageW(hwnd, WM_NULL, WPARAM(0), LPARAM(0));
        }
        command
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_menu_ids_map_to_commands_only_when_known() {
        assert_eq!(tray_command_from_id(MENU_PICK), Some(TrayCommand::Pick));
        assert_eq!(
            tray_command_from_id(MENU_HISTORY),
            Some(TrayCommand::History)
        );
        assert_eq!(
            tray_command_from_id(MENU_SETTINGS),
            Some(TrayCommand::Settings)
        );
        assert_eq!(tray_command_from_id(MENU_TOUR), Some(TrayCommand::Settings));
        assert_eq!(tray_command_from_id(MENU_QUIT), Some(TrayCommand::Quit));
        assert_eq!(tray_command_from_id(0), None);
        assert_eq!(tray_command_from_id(99), None);
        assert_eq!(
            decode_tray_selection(MENU_TOUR),
            (Some(TrayCommand::Settings), true)
        );
        assert_eq!(
            decode_tray_selection(MENU_SETTINGS),
            (Some(TrayCommand::Settings), false)
        );
        assert_eq!(decode_tray_selection(99), (None, false));
    }

    #[test]
    fn tray_menu_has_no_quick_palette_item_and_localized_labels() {
        use crate::i18n::{HISTORY_SECTION, Lang, TRAY_PICK, TRAY_SETTINGS, TRAY_TOUR, tr};
        assert_eq!(
            TRAY_MENU_ITEMS.map(|(id, _)| id),
            [MENU_PICK, MENU_HISTORY, MENU_SETTINGS, MENU_TOUR]
        );
        assert_eq!(
            TRAY_MENU_ITEMS.map(|(_, key)| key),
            [TRAY_PICK, HISTORY_SECTION, TRAY_SETTINGS, TRAY_TOUR]
        );
        assert_eq!(tr(Lang::En, TRAY_PICK), "Pick color");
        assert_eq!(tr(Lang::Es, TRAY_PICK), "Elegir color");
        assert_eq!(tr(Lang::En, TRAY_TOUR), "Show tour");
        assert_eq!(tr(Lang::Es, TRAY_TOUR), "Ver tour");
        assert_eq!(
            TRAY_MENU_ITEMS[2].0,
            MENU_SETTINGS,
            "Show tour sits right after Settings"
        );
        assert_eq!(TRAY_MENU_ITEMS[3].0, MENU_TOUR);
        assert!(TRAY_MENU_ITEMS.iter().all(|(id, _)| *id != MENU_QUIT));
        let mut ids: Vec<u32> = TRAY_MENU_ITEMS.iter().map(|(id, _)| *id).collect();
        ids.push(MENU_QUIT);
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 5, "every menu command uses a unique id");
        assert!(!TRAY_MENU_ITEMS.iter().any(|(_, key)| key.contains("quick")));
    }

    #[test]
    fn tour_request_flag_roundtrips_and_clears() {
        let _ = take_tour_request();
        assert!(!take_tour_request());
        request_tour();
        assert!(take_tour_request());
        assert!(!take_tour_request());
    }

    #[test]
    fn tray_clicks_map_left_to_pick_and_right_to_menu() {
        assert_eq!(tray_action_for_message(WM_LBUTTONUP), Some(TrayClick::Pick));
        assert_eq!(tray_action_for_message(WM_RBUTTONUP), Some(TrayClick::Menu));
        assert_eq!(tray_action_for_message(WM_CONTEXTMENU), Some(TrayClick::Menu));
        assert_eq!(tray_action_for_message(0), None);
        assert_eq!(tray_action_for_message(TRAY_CALLBACK_MESSAGE), None);
    }

    #[test]
    fn tooltip_is_mrpicker() {
        assert_eq!(TRAY_TOOLTIP, "mrpicker");
        assert_eq!(TRAY_ICON_ID, 1);
    }
}

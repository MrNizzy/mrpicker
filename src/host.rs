//! Hidden message-only window that owns the tray icon, global hotkey and IPC.

use std::fmt;

pub const HOST_WINDOW_CLASS: &str = "MrPickerHost";
pub const WM_APP_TRAY: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 1;
pub const WM_APP_DO_PICK: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 2;
pub const WM_APP_REMOTE: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 3;
pub const WM_APP_DO_QUICK_PALETTE: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 4;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostError {
    pub code: u32,
}

impl fmt::Display for HostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "host window creation failed (error {})", self.code)
    }
}

impl std::error::Error for HostError {}

#[cfg(windows)]
pub use platform::{
    HostState, create_host_window, destroy_host_window, post_pick, register_palette_hotkey,
    set_state_pointer, take_deferred_pick,
};

#[cfg(windows)]
pub fn host_class_wide() -> Vec<u16> {
    HOST_WINDOW_CLASS
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect()
}

#[cfg(windows)]
mod platform {
    use super::{
        HostError, WM_APP_DO_PICK, WM_APP_DO_QUICK_PALETTE, WM_APP_REMOTE, WM_APP_TRAY,
    };
    use crate::config::Config;
    use crate::history::History;
    use crate::hotkey::{
        HOTKEY_ID, HOTKEY_ID_PALETTE, HotkeyRegistration, parse_palette_hotkey,
    };
    use crate::i18n::Lang;
    use crate::instance::{RemoteAction, current_packed_version, decode_remote_command, resolve_remote};
    use crate::look::ResolvedLook;
    use crate::overlay;
    use crate::palettes::PaletteStore;
    use crate::quick_palette::{self, QuickPaletteAction};
    use crate::settings_window::SettingsWindow;
    use crate::tray::{TrayClick, TrayCommand, TrayIcon};
    use std::sync::atomic::{AtomicBool, Ordering};
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, GetWindowLongPtrW, HMENU, HWND_MESSAGE,
        PostMessageW, PostQuitMessage, RegisterClassExW, SetWindowLongPtrW, WINDOW_EX_STYLE,
        WINDOW_STYLE, WM_DESTROY, WM_HOTKEY, WNDCLASSEXW, GWLP_USERDATA,
    };
    use windows::core::{PCWSTR, w};

    #[derive(Default)]
    pub struct HostState {
        pub tray: Option<TrayIcon>,
        pub hotkey: Option<HotkeyRegistration>,
        pub palette_hotkey: Option<HotkeyRegistration>,
        pub config: Config,
        pub look: ResolvedLook,
        pub lang: Lang,
        pub history: History,
        pub palettes: PaletteStore,
        pub settings: Option<SettingsWindow>,
    }

    impl HostState {
        pub fn new(config: Config, look: ResolvedLook, lang: Lang) -> Self {
            Self {
                tray: None,
                hotkey: None,
                palette_hotkey: None,
                config,
                look,
                lang,
                history: crate::history::load(),
                palettes: crate::palettes::load_from_env(),
                settings: None,
            }
        }
    }

    /// Registers (or re-registers) the Quick Palette global hotkey from the
    /// current config. An empty `palette_hotkey` disables it and clears any
    /// previous registration. A conflict notifies through the tray and leaves
    /// the pick hotkey working. Settings can call this again when the chord
    /// changes.
    pub fn register_palette_hotkey(
        hwnd: HWND,
        state: &mut HostState,
    ) -> Result<(), crate::hotkey::HotkeyError> {
        state.palette_hotkey = None;
        let Some(hotkey) = parse_palette_hotkey(&state.config.palette_hotkey) else {
            return Ok(());
        };
        match HotkeyRegistration::register(hwnd, HOTKEY_ID_PALETTE, hotkey) {
            Ok(registration) => {
                state.palette_hotkey = Some(registration);
                Ok(())
            }
            Err(error) => {
                eprintln!("mrpicker: quick palette hotkey: {error}");
                if let Some(tray) = &state.tray {
                    let message = crate::i18n::tr_fmt(
                        state.lang,
                        crate::i18n::TRAY_PALETTE_HOTKEY_CONFLICT,
                        &hotkey.format(),
                    );
                    let _ = tray.notify("mrpicker", &message);
                }
                Err(error)
            }
        }
    }

    fn state_ptr(hwnd: HWND) -> *mut HostState {
        (unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) }) as *mut HostState
    }

    fn show_settings(hwnd: HWND) {
        let pointer = state_ptr(hwnd);
        if pointer.is_null() {
            return;
        }
        let state = unsafe { &mut *pointer };
        crate::settings_window::show(hwnd, state);
    }

    static DEFERRED_PICK: AtomicBool = AtomicBool::new(false);

    pub fn post_pick(hwnd: HWND) {
        unsafe {
            let _ = PostMessageW(hwnd, WM_APP_DO_PICK, WPARAM(0), LPARAM(0));
        }
    }

    fn defer_pick() {
        DEFERRED_PICK.store(true, Ordering::SeqCst);
    }

    /// Consumes a pick that was requested while the Quick Palette panel was
    /// open; the main loop posts it once the panel's nested loop has ended.
    pub fn take_deferred_pick() -> bool {
        DEFERRED_PICK.swap(false, Ordering::SeqCst)
    }

    fn request_pick_or_close_panel(hwnd: HWND) {
        if quick_palette::is_active() {
            quick_palette::request_close();
            defer_pick();
        } else if overlay::is_active() {
            overlay::request_cancel();
        } else {
            post_pick(hwnd);
        }
    }

    fn post_quick_palette(hwnd: HWND) {
        unsafe {
            let _ = PostMessageW(hwnd, WM_APP_DO_QUICK_PALETTE, WPARAM(0), LPARAM(0));
        }
    }

    /// Opens/toggles/closes the Quick Palette panel according to the shared
    /// rule: ignored while the pick overlay is active, toggled otherwise.
    fn toggle_quick_palette(hwnd: HWND) {
        match quick_palette::quick_palette_toggle_action(
            overlay::is_active(),
            quick_palette::is_active(),
        ) {
            QuickPaletteAction::Ignore => {}
            QuickPaletteAction::Close => quick_palette::request_close(),
            QuickPaletteAction::Open => post_quick_palette(hwnd),
        }
    }

    unsafe extern "system" fn host_wndproc(
        hwnd: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        match message {
            WM_HOTKEY => {
                let id = wparam.0 as i32;
                if id == HOTKEY_ID_PALETTE {
                    toggle_quick_palette(hwnd);
                } else if id == HOTKEY_ID {
                    // If the quick panel is open, close it and defer the pick
                    // until the panel's nested loop ends.
                    request_pick_or_close_panel(hwnd);
                }
                return LRESULT(0);
            }
            WM_APP_TRAY => {
                let event = (lparam.0 as u32) & 0xFFFF;
                match crate::tray::tray_action_for_message(event) {
                    Some(TrayClick::Pick) => request_pick_or_close_panel(hwnd),
                    Some(TrayClick::Menu) => {
                        let pointer = state_ptr(hwnd);
                        let lang = if pointer.is_null() {
                            Lang::En
                        } else {
                            unsafe { (*pointer).lang }
                        };
                        if let Some(command) = crate::tray::show_tray_menu(hwnd, lang) {
                            match command {
                                TrayCommand::Pick => request_pick_or_close_panel(hwnd),
                                // History lives in the settings window; the menu item opens it directly.
                                TrayCommand::History | TrayCommand::Settings => {
                                    show_settings(hwnd)
                                }
                                TrayCommand::QuickPalette => toggle_quick_palette(hwnd),
                                TrayCommand::Quit => unsafe {
                                    PostQuitMessage(0);
                                },
                            }
                        }
                    }
                    None => {}
                }
                return LRESULT(0);
            }
            WM_APP_REMOTE => {
                let code = wparam.0 as u32;
                let sender_version = lparam.0 as u32;
                let Some(command) = decode_remote_command(code) else {
                    return LRESULT(0);
                };
                let action = resolve_remote(command, current_packed_version(), sender_version);
                match action {
                    RemoteAction::Exit { .. } => unsafe {
                        PostQuitMessage(0);
                    },
                    RemoteAction::Pick => request_pick_or_close_panel(hwnd),
                    RemoteAction::Settings => show_settings(hwnd),
                    RemoteAction::Stay => {}
                }
                return LRESULT(action.reply_code());
            }
            WM_DESTROY => {
                unsafe {
                    PostQuitMessage(0);
                }
                return LRESULT(0);
            }
            _ => {}
        }
        unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
    }

    pub fn create_host_window() -> Result<HWND, HostError> {
        let hinstance = unsafe { GetModuleHandleW(None) }.map_err(|error| HostError {
            code: error.code().0 as u32,
        })?;
        let class_wide = super::host_class_wide();
        let class = PCWSTR(class_wide.as_ptr());
        let window_class = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(host_wndproc),
            hInstance: hinstance.into(),
            lpszClassName: class,
            ..Default::default()
        };
        unsafe {
            let _ = RegisterClassExW(&window_class);
        }
        unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                class,
                w!("mrpicker"),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                HMENU::default(),
                hinstance,
                None,
            )
        }
        .map_err(|error| HostError {
            code: error.code().0 as u32,
        })
    }

    pub fn set_state_pointer(hwnd: HWND, state: *mut HostState) {
        unsafe {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state as isize);
        }
    }

    pub fn destroy_host_window(hwnd: HWND) {
        unsafe {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            let _ = DestroyWindow(hwnd);
        }
    }
}

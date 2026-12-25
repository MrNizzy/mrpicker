//! Hidden message-only window that owns the tray icon and global hotkey.

use std::fmt;

pub const WM_APP_TRAY: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 1;
pub const WM_APP_DO_PICK: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 2;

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
pub use platform::{HostState, create_host_window, destroy_host_window};

#[cfg(windows)]
mod platform {
    use super::{HostError, WM_APP_DO_PICK, WM_APP_TRAY};
    use crate::hotkey::HotkeyRegistration;
    use crate::overlay;
    use crate::tray::{TrayClick, TrayCommand, TrayIcon};
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, HMENU, HWND_MESSAGE, PostMessageW,
        PostQuitMessage, RegisterClassExW, SetWindowLongPtrW, WINDOW_EX_STYLE, WINDOW_STYLE,
        WM_DESTROY, WM_HOTKEY, WNDCLASSEXW, GWLP_USERDATA,
    };
    use windows::core::w;

    #[derive(Default)]
    pub struct HostState {
        pub tray: Option<TrayIcon>,
        pub hotkey: Option<HotkeyRegistration>,
    }

    fn post_pick(hwnd: HWND) {
        unsafe {
            let _ = PostMessageW(hwnd, WM_APP_DO_PICK, WPARAM(0), LPARAM(0));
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
                if overlay::is_active() {
                    overlay::request_cancel();
                } else {
                    post_pick(hwnd);
                }
                return LRESULT(0);
            }
            WM_APP_TRAY => {
                let event = (lparam.0 as u32) & 0xFFFF;
                match crate::tray::tray_action_for_message(event) {
                    Some(TrayClick::Pick) => {
                        if overlay::is_active() {
                            overlay::request_cancel();
                        } else {
                            post_pick(hwnd);
                        }
                    }
                    Some(TrayClick::Menu) => {
                        if let Some(command) = crate::tray::show_tray_menu(hwnd) {
                            match command {
                                TrayCommand::Pick => {
                                    if overlay::is_active() {
                                        overlay::request_cancel();
                                    } else {
                                        post_pick(hwnd);
                                    }
                                }
                                TrayCommand::Settings => {
                                    eprintln!(
                                        "mrpicker: settings window is not available yet"
                                    );
                                }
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
        let class = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(host_wndproc),
            hInstance: hinstance.into(),
            lpszClassName: w!("MrPickerHostWindow"),
            ..Default::default()
        };
        unsafe {
            let _ = RegisterClassExW(&class);
        }
        unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("MrPickerHostWindow"),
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

    pub fn destroy_host_window(hwnd: HWND) {
        unsafe {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            let _ = DestroyWindow(hwnd);
        }
    }
}

// mrpicker: lean Win32 tray + hotkey + non-activating pick overlay.
#![allow(dead_code)]

mod args;
mod capture;
mod clipboard;
mod color;
mod config;
mod format;
mod host;
mod hotkey;
mod layout;
mod look;
mod overlay;
mod paths;
mod tray;

#[cfg(windows)]
fn enable_dpi_awareness() {
    use windows::Win32::UI::HiDpi::{
        DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
    };
    use windows::Win32::UI::WindowsAndMessaging::SetProcessDPIAware;
    unsafe {
        if SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2).is_err() {
            let _ = SetProcessDPIAware();
        }
    }
}

#[cfg(not(windows))]
fn enable_dpi_awareness() {}

fn main() {
    enable_dpi_awareness();
    let args = args::parse_env();
    let resolved = look::resolve_from_env(&args);
    let _language = look::effective_language(
        resolved.language.as_deref(),
        look::windows_display_language().as_deref(),
    );

    let config = config::load();
    let exit_code = match args.command {
        args::Command::Quit => 0,
        args::Command::Uninstall => 0,
        args::Command::Settings => {
            eprintln!("mrpicker: settings window is not available yet");
            0
        }
        args::Command::Pick => run_pick_standalone(config.default_format),
        args::Command::Open | args::Command::Resident => run_resident(config.default_format),
    };
    std::process::exit(exit_code);
}

fn report_color(rgb: color::Rgb) {
    eprintln!(
        "mrpicker: picked {} ({}, {}, {})",
        rgb.to_hex(),
        rgb.r,
        rgb.g,
        rgb.b
    );
}

#[cfg(windows)]
fn run_pick_standalone(default_format: format::ColorFormat) -> i32 {
    use crate::hotkey::{HOTKEY_ID, HotkeyRegistration, default_hotkey};
    use crate::host::HostState;
    use crate::overlay::PickOutcome;

    let hwnd = match host::create_host_window() {
        Ok(hwnd) => hwnd,
        Err(error) => {
            eprintln!("mrpicker: {error}");
            return 1;
        }
    };
    let mut state = HostState::default();
    // Best effort: lets pressing the hotkey again cancel a standalone --pick.
    if let Ok(registration) = HotkeyRegistration::register(hwnd, HOTKEY_ID, default_hotkey()) {
        state.hotkey = Some(registration);
    }

    let outcome = overlay::pick_once(default_format);

    state.hotkey = None;
    host::destroy_host_window(hwnd);

    match outcome {
        Ok(PickOutcome::Picked(rgb)) => {
            report_color(rgb);
            0
        }
        Ok(PickOutcome::Cancelled) => 0,
        Err(error) => {
            eprintln!("mrpicker: pick failed: {error}");
            1
        }
    }
}

#[cfg(not(windows))]
fn run_pick_standalone(_default_format: format::ColorFormat) -> i32 {
    eprintln!("mrpicker: overlay is only supported on Windows");
    1
}

#[cfg(windows)]
fn run_resident(default_format: format::ColorFormat) -> i32 {
    use crate::host::{HostState, WM_APP_DO_PICK};
    use crate::hotkey::{DEFAULT_HOTKEY, HOTKEY_ID, HotkeyRegistration, default_hotkey};
    use crate::overlay::PickOutcome;
    use crate::tray::TrayIcon;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetMessageW, MSG, TranslateMessage,
    };

    let hwnd = match host::create_host_window() {
        Ok(hwnd) => hwnd,
        Err(error) => {
            eprintln!("mrpicker: {error}");
            return 1;
        }
    };
    let mut state = HostState::default();

    match TrayIcon::install(hwnd) {
        Ok(icon) => state.tray = Some(icon),
        Err(error) => eprintln!("mrpicker: {error}"),
    }

    match HotkeyRegistration::register(hwnd, HOTKEY_ID, default_hotkey()) {
        Ok(registration) => state.hotkey = Some(registration),
        Err(error) => {
            eprintln!("mrpicker: {error}");
            if let Some(tray) = &state.tray {
                let _ = tray.notify(
                    "mrpicker",
                    &format!(
                        "{DEFAULT_HOTKEY} is already in use. Use the tray menu to pick a color, or configure a fallback hotkey in Settings."
                    ),
                );
            }
        }
    }

    loop {
        let mut message = MSG::default();
        let result = unsafe { GetMessageW(&mut message, HWND::default(), 0, 0) };
        if result.0 <= 0 {
            break;
        }
        if message.message == WM_APP_DO_PICK {
            match overlay::pick_once(default_format) {
                Ok(PickOutcome::Picked(rgb)) => report_color(rgb),
                Ok(PickOutcome::Cancelled) => {}
                Err(error) => eprintln!("mrpicker: pick failed: {error}"),
            }
            continue;
        }
        unsafe {
            let _ = TranslateMessage(&message);
            let _ = DispatchMessageW(&message);
        }
    }

    state.tray = None;
    state.hotkey = None;
    host::destroy_host_window(hwnd);
    0
}

#[cfg(not(windows))]
fn run_resident(_default_format: format::ColorFormat) -> i32 {
    eprintln!("mrpicker: resident mode is only supported on Windows");
    1
}

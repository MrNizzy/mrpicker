// mrpicker: lean Win32 tray + hotkey + non-activating pick overlay.
// Release builds are GUI-subsystem apps: no console window appears when
// mrpicker is launched from rustyfiles or double-clicked.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(dead_code)]

mod appicon;
mod args;
mod autostart;
mod capture;
mod clipboard;
mod color;
mod config;
mod format;
mod history;
mod host;
mod hotkey;
mod i18n;
mod instance;
mod launcher;
mod layout;
mod look;
mod overlay;
mod palettes;
mod paths;
mod quick_palette;
mod raster;
mod settings_window;
mod tray;

use args::Command;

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
    let parsed_args = args::parse_env();

    if parsed_args.command == Command::Uninstall {
        std::process::exit(run_uninstall());
    }

    if let Ok(exe) = std::env::current_exe() {
        let layout = layout::Layout::detect(&exe);
        let forwarded: Vec<String> = std::env::args().skip(1).collect();
        if launcher::delegate_if_launcher(&layout, &exe, &forwarded) {
            std::process::exit(0);
        }
        launcher::refresh_if_addon(&layout, &exe);
    }

    let resolved = look::resolve_from_env(&parsed_args);
    let config = config::load();
    let lang = i18n::resolve_lang(
        config.language.as_deref(),
        resolved.language.as_deref(),
        look::windows_display_language().as_deref(),
    );

    let exit_code = match parsed_args.command {
        Command::Uninstall => 0,
        Command::Quit => run_quit(),
        Command::Settings => run_settings(&config, &resolved, lang),
        Command::Pick => run_pick(&config),
        Command::Open => run_open(&config, &resolved, lang),
        Command::Resident => run_resident_command(&config, &resolved, lang),
    };
    std::process::exit(exit_code);
}

fn run_uninstall() -> i32 {
    let Ok(exe) = std::env::current_exe() else {
        return 0;
    };
    let layout = layout::Layout::detect(&exe);
    let Some(root) = layout.root() else {
        return 0;
    };
    match autostart::forget_inside(root) {
        Ok(true) => eprintln!("mrpicker: removed autostart entry"),
        Ok(false) => {}
        Err(error) => eprintln!("mrpicker: {error}"),
    }
    match instance::send_remote(args::Remote::Uninstall, instance::current_packed_version()) {
        instance::SendOutcome::Replied(_) => {
            if !instance::wait_for_host_gone(instance::SHUTDOWN_WAIT_MS) {
                eprintln!("mrpicker: running instance did not exit within 3 s");
            }
        }
        instance::SendOutcome::NoInstance => {}
        instance::SendOutcome::Failed(code) => {
            eprintln!("mrpicker: could not signal running instance (error {code})");
        }
    }
    0
}

fn run_quit() -> i32 {
    match instance::send_remote(args::Remote::Quit, instance::current_packed_version()) {
        instance::SendOutcome::Replied(_) | instance::SendOutcome::NoInstance => {}
        instance::SendOutcome::Failed(code) => {
            eprintln!("mrpicker: could not signal running instance (error {code})");
        }
    }
    0
}

fn run_settings(
    config: &config::Config,
    look: &look::ResolvedLook,
    lang: i18n::Lang,
) -> i32 {
    if !instance::multi_instance_enabled() {
        match instance::send_remote(args::Remote::Settings, instance::current_packed_version()) {
            instance::SendOutcome::Replied(_) => return 0,
            instance::SendOutcome::NoInstance => {}
            instance::SendOutcome::Failed(code) => {
                eprintln!("mrpicker: could not signal running instance (error {code})");
                return 0;
            }
        }
    }
    run_resident(config.clone(), look.clone(), lang, true)
}

fn run_pick(config: &config::Config) -> i32 {
    if !instance::multi_instance_enabled() {
        match instance::send_remote(args::Remote::Pick, instance::current_packed_version()) {
            instance::SendOutcome::Replied(_) => return 0,
            instance::SendOutcome::NoInstance => {}
            instance::SendOutcome::Failed(code) => {
                eprintln!("mrpicker: could not signal running instance (error {code})");
                return 1;
            }
        }
    }
    run_pick_with_hotkey(config.default_format, &config.hotkey)
}

fn run_open(
    config: &config::Config,
    look: &look::ResolvedLook,
    lang: i18n::Lang,
) -> i32 {
    if !instance::multi_instance_enabled() {
        match instance::send_remote(args::Remote::Open, instance::current_packed_version()) {
            instance::SendOutcome::Replied(reply) => match instance::follow_open_reply(reply) {
                instance::OpenSenderAction::StayDone => return 0,
                instance::OpenSenderAction::TakeOver => {
                    if !instance::wait_for_host_gone(instance::SHUTDOWN_WAIT_MS) {
                        eprintln!("mrpicker: previous instance did not exit within 3 s");
                    }
                    return run_resident(config.clone(), look.clone(), lang, true);
                }
            },
            instance::SendOutcome::NoInstance => {}
            instance::SendOutcome::Failed(code) => {
                eprintln!("mrpicker: could not signal running instance (error {code})");
                return 1;
            }
        }
    }
    // Open (a bare start or the add-ons page Open button) shows the settings
    // window instead of staying quietly in the tray.
    run_resident(config.clone(), look.clone(), lang, true)
}

fn run_resident_command(
    config: &config::Config,
    look: &look::ResolvedLook,
    lang: i18n::Lang,
) -> i32 {
    if !instance::multi_instance_enabled() {
        match instance::send_remote(args::Remote::Resident, instance::current_packed_version()) {
            instance::SendOutcome::Replied(reply) => match instance::follow_open_reply(reply) {
                instance::OpenSenderAction::StayDone => return 0,
                instance::OpenSenderAction::TakeOver => {
                    if !instance::wait_for_host_gone(instance::SHUTDOWN_WAIT_MS) {
                        eprintln!("mrpicker: previous instance did not exit within 3 s");
                    }
                    return run_resident(config.clone(), look.clone(), lang, false);
                }
            },
            instance::SendOutcome::NoInstance => {}
            instance::SendOutcome::Failed(code) => {
                eprintln!("mrpicker: could not signal running instance (error {code})");
                return 1;
            }
        }
    }
    run_resident(config.clone(), look.clone(), lang, false)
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

fn record_pick_history(history: &mut history::History, rgb: color::Rgb) {
    history.record(rgb);
    if let Err(error) = history::save(history) {
        eprintln!("mrpicker: could not save history: {error}");
    }
}

#[cfg(windows)]
fn run_pick_with_hotkey(default_format: format::ColorFormat, hotkey_spec: &str) -> i32 {
    use crate::hotkey::{HOTKEY_ID, HotkeyRegistration, parse_hotkey_or_default};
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
    let hotkey = parse_hotkey_or_default(hotkey_spec);
    if let Ok(registration) = HotkeyRegistration::register(hwnd, HOTKEY_ID, hotkey) {
        state.hotkey = Some(registration);
    }

    let outcome = overlay::pick_once(default_format);

    state.hotkey = None;
    host::destroy_host_window(hwnd);

    match outcome {
        Ok(PickOutcome::Picked(rgb)) => {
            let mut history = history::load();
            record_pick_history(&mut history, rgb);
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
fn run_pick_with_hotkey(_default_format: format::ColorFormat, _hotkey_spec: &str) -> i32 {
    eprintln!("mrpicker: overlay is only supported on Windows");
    1
}

#[cfg(windows)]
fn run_resident(
    config: config::Config,
    look: look::ResolvedLook,
    lang: i18n::Lang,
    show_settings: bool,
) -> i32 {
    use crate::host::{HostState, WM_APP_DO_PICK, WM_APP_DO_QUICK_PALETTE};
    use crate::hotkey::{HOTKEY_ID, HotkeyRegistration, parse_hotkey_or_default};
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
    let mut state = Box::new(HostState::new(config, look, lang));
    host::set_state_pointer(hwnd, &mut *state as *mut HostState);

    match TrayIcon::install(hwnd) {
        Ok(icon) => state.tray = Some(icon),
        Err(error) => eprintln!("mrpicker: {error}"),
    }

    let hotkey_spec = state.config.hotkey.clone();
    let hotkey = parse_hotkey_or_default(&hotkey_spec);
    match HotkeyRegistration::register(hwnd, HOTKEY_ID, hotkey) {
        Ok(registration) => state.hotkey = Some(registration),
        Err(error) => {
            eprintln!("mrpicker: {error}");
            if let Some(tray) = &state.tray {
                let message = i18n::tr_fmt(
                    state.lang,
                    i18n::TRAY_HOTKEY_CONFLICT,
                    &hotkey.format(),
                );
                let _ = tray.notify("mrpicker", &message);
            }
            // S2: open the hotkey editor so the user can pick a free chord.
            if !show_settings {
                settings_window::show(hwnd, &mut state);
            }
        }
    }
    // Best effort second hotkey for the Quick Palette panel; a conflict only
    // notifies through the tray and never breaks the pick hotkey.
    if let Err(error) = host::register_palette_hotkey(hwnd, &mut state) {
        eprintln!("mrpicker: quick palette hotkey unavailable: {error}");
    }

    if show_settings {
        settings_window::show(hwnd, &mut state);
    }

    loop {
        let mut message = MSG::default();
        let result = unsafe { GetMessageW(&mut message, HWND::default(), 0, 0) };
        if result.0 <= 0 {
            break;
        }
        if message.message == WM_APP_DO_PICK {
            let default_format = state.config.default_format;
            match overlay::pick_once(default_format) {
                Ok(PickOutcome::Picked(rgb)) => {
                    record_pick_history(&mut state.history, rgb);
                    report_color(rgb);
                }
                Ok(PickOutcome::Cancelled) => {}
                Err(error) => eprintln!("mrpicker: pick failed: {error}"),
            }
            // The overlay may have switched the active palette or saved a
            // picked colour; reload before repainting the settings window.
            state.palettes = crate::palettes::load_from_env();
            settings_window::refresh_history_if_open(&mut state);
            continue;
        }
        if message.message == WM_APP_DO_QUICK_PALETTE {
            // The quick panel runs a nested loop on this thread and mutates
            // the resident HostState (history, target palette) directly.
            match quick_palette::open(&mut *state as *mut HostState) {
                Ok(()) => {}
                Err(error) => eprintln!("mrpicker: quick palette failed: {error}"),
            }
            settings_window::refresh_history_if_open(&mut state);
            if host::take_deferred_pick() {
                host::post_pick(hwnd);
            }
            continue;
        }
        unsafe {
            let _ = TranslateMessage(&message);
            let _ = DispatchMessageW(&message);
        }
    }

    settings_window::destroy(&mut state);
    state.tray = None;
    state.hotkey = None;
    state.palette_hotkey = None;
    host::destroy_host_window(hwnd);
    0
}

#[cfg(not(windows))]
fn run_resident(
    _config: config::Config,
    _look: look::ResolvedLook,
    _lang: i18n::Lang,
    _show_settings: bool,
) -> i32 {
    eprintln!("mrpicker: resident mode is only supported on Windows");
    1
}

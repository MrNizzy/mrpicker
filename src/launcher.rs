//! Stable launcher copy and launcher-to-installed-version delegation.

use crate::layout::{Layout, RUN_TARGET_NAME};
use std::path::{Path, PathBuf};

pub fn refresh_target(layout: &Layout, current_exe: &Path) -> Option<PathBuf> {
    match layout {
        Layout::Addon { root, .. } => {
            if current_exe
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.eq_ignore_ascii_case(RUN_TARGET_NAME))
            {
                None
            } else {
                Some(root.join(RUN_TARGET_NAME))
            }
        }
        Layout::Standalone | Layout::Launcher { .. } => None,
    }
}

pub fn should_refresh(existing: Option<&[u8]>, current: &[u8]) -> bool {
    existing != Some(current)
}

pub fn delegation_target(layout: &Layout, target_exists: bool) -> Option<&Path> {
    match layout {
        Layout::Launcher { target, .. } if target_exists => Some(target.as_path()),
        _ => None,
    }
}

pub fn command_line(target: &Path, args: &[String]) -> String {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    crate::layout::format_run_value(target, &args)
}

pub fn refresh_if_addon(layout: &Layout, current_exe: &Path) {
    let Some(target) = refresh_target(layout, current_exe) else {
        return;
    };
    let existing = std::fs::read(&target).ok();
    let current = match std::fs::read(current_exe) {
        Ok(bytes) => bytes,
        Err(error) => {
            eprintln!(
                "mrpicker: could not read current executable {}: {error}",
                current_exe.display()
            );
            return;
        }
    };
    if !should_refresh(existing.as_deref(), &current) {
        return;
    }

    let temp = target.with_file_name(format!("{RUN_TARGET_NAME}.{}.tmp", std::process::id()));
    let result = std::fs::write(&temp, &current).and_then(|()| std::fs::rename(&temp, &target));
    if let Err(error) = result {
        let _ = std::fs::remove_file(&temp);
        eprintln!(
            "mrpicker: could not refresh {} (keeping existing launcher if any): {error}",
            target.display()
        );
    }
}

pub fn delegate_if_launcher(layout: &Layout, current_exe: &Path, args: &[String]) -> bool {
    let Layout::Launcher { target, .. } = layout else {
        return false;
    };
    if target == current_exe {
        eprintln!(
            "mrpicker: launcher target {} points to itself; starting without delegation",
            target.display()
        );
        return false;
    }
    if !target.is_file() {
        eprintln!(
            "mrpicker: launcher target {} is missing; starting without delegation",
            target.display()
        );
        return false;
    }
    let Some(selected) = delegation_target(layout, true) else {
        return false;
    };
    match spawn_delegated(selected, args) {
        Ok(()) => true,
        Err(error) => {
            eprintln!(
                "mrpicker: could not start {}: {error}; starting without delegation",
                selected.display()
            );
            false
        }
    }
}

#[cfg(windows)]
fn spawn_delegated(target: &Path, args: &[String]) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Foundation::{BOOL, CloseHandle};
    use windows::Win32::System::Threading::{
        CreateProcessW, PROCESS_CREATION_FLAGS, PROCESS_INFORMATION, STARTUPINFOW,
    };
    use windows::core::{PCWSTR, PWSTR};

    let application: Vec<u16> = target
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut command: Vec<u16> = command_line(target, args)
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let startup = STARTUPINFOW {
        cb: std::mem::size_of::<STARTUPINFOW>() as u32,
        ..Default::default()
    };
    let mut process = PROCESS_INFORMATION::default();
    unsafe {
        CreateProcessW(
            PCWSTR(application.as_ptr()),
            PWSTR(command.as_mut_ptr()),
            None,
            None,
            BOOL(0),
            PROCESS_CREATION_FLAGS(0),
            None,
            PCWSTR::null(),
            &startup,
            &mut process,
        )
    }
    .map_err(|error| format!("CreateProcessW failed (error {})", error.code().0))?;
    unsafe {
        let _ = CloseHandle(process.hThread);
        let _ = CloseHandle(process.hProcess);
    }
    Ok(())
}

#[cfg(not(windows))]
fn spawn_delegated(_target: &Path, _args: &[String]) -> Result<(), String> {
    Err("launcher delegation is only supported on Windows".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refresh_target_only_in_addon_mode_and_points_at_stable_launcher() {
        let root = PathBuf::from(r"C:\Users\u\AppData\Roaming\rustyfiles\addons\mrpicker");
        let exe = root.join("mrpicker.exe");
        let addon = Layout::Addon {
            root: root.clone(),
            version: "1.2.3".into(),
        };
        assert_eq!(
            refresh_target(&addon, &exe),
            Some(root.join("mrpicker-start.exe"))
        );
        assert_eq!(
            refresh_target(&addon, &root.join("MRPICKER-START.EXE")),
            None,
            "never copy the launcher onto itself"
        );
        assert_eq!(
            refresh_target(
                &Layout::Launcher {
                    root: root.clone(),
                    target: exe.clone(),
                },
                &root.join("mrpicker-start.exe")
            ),
            None
        );
        assert_eq!(refresh_target(&Layout::Standalone, &exe), None);
    }

    #[test]
    fn refresh_is_needed_when_missing_or_bytes_differ() {
        assert!(should_refresh(None, b"abc"));
        assert!(!should_refresh(Some(b"abc"), b"abc"));
        assert!(should_refresh(Some(b"old"), b"new"));
        assert!(should_refresh(Some(b""), b"new"));
    }

    #[test]
    fn delegation_target_is_the_installed_target_only_when_present() {
        let root = PathBuf::from(r"C:\addons\mrpicker");
        let target = root.join("mrpicker.exe");
        let launcher = Layout::Launcher {
            root: root.clone(),
            target: target.clone(),
        };
        assert_eq!(delegation_target(&launcher, true), Some(target.as_path()));
        assert_eq!(delegation_target(&launcher, false), None);
        assert_eq!(
            delegation_target(
                &Layout::Addon {
                    root: root.clone(),
                    version: "1.2.3".into(),
                },
                true
            ),
            None
        );
        assert_eq!(delegation_target(&Layout::Standalone, true), None);
    }

    #[test]
    fn launcher_command_line_quotes_exe_and_args() {
        let exe = Path::new(r"C:\Program Files\mrpicker\mrpicker.exe");
        assert_eq!(
            command_line(
                exe,
                &["--theme".to_string(), "dark".to_string(), "a b".to_string()]
            ),
            r#""C:\Program Files\mrpicker\mrpicker.exe" --theme dark "a b""#
        );
        assert_eq!(
            command_line(exe, &[]),
            r#""C:\Program Files\mrpicker\mrpicker.exe""#
        );
    }
}

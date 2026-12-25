//! HKCU Run autostart value targeting and cleanup.

use crate::layout::{Layout, RUN_TARGET_NAME, format_run_value};
use std::fmt;
use std::path::{Path, PathBuf};

pub const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
pub const RUN_VALUE_NAME: &str = "mrpicker";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutostartError {
    pub operation: &'static str,
    pub code: u32,
}

impl fmt::Display for AutostartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "autostart {} failed (error {})",
            self.operation, self.code
        )
    }
}

impl std::error::Error for AutostartError {}

pub fn run_target(layout: &Layout, current_exe: &Path) -> PathBuf {
    match layout {
        Layout::Addon { root, .. } | Layout::Launcher { root, .. } => root.join(RUN_TARGET_NAME),
        Layout::Standalone => current_exe.to_path_buf(),
    }
}

pub fn run_command(exe: &Path, resident: bool) -> String {
    let args: &[&str] = if resident { &["--resident"] } else { &[] };
    format_run_value(exe, args)
}

pub fn should_forget(value: Option<&str>, root: &Path) -> bool {
    value.is_some_and(|value| crate::layout::run_value_inside(value, root))
}

#[cfg(windows)]
pub use platform::forget_inside;
#[cfg(windows)]
#[allow(unused_imports)]
pub use platform::{is_on, set};

#[cfg(windows)]
mod platform {
    use super::{AutostartError, RUN_KEY, RUN_VALUE_NAME, run_command, run_target, should_forget};
    use crate::layout::Layout;
    use std::path::Path;
    use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ,
        RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW,
        RegSetValueExW,
    };
    use windows::core::PCWSTR;

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn read_value() -> Result<Option<String>, AutostartError> {
        let subkey = wide(RUN_KEY);
        let value_name = wide(RUN_VALUE_NAME);
        let mut key = HKEY::default();
        let status = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                PCWSTR(subkey.as_ptr()),
                0,
                KEY_QUERY_VALUE,
                &mut key,
            )
        };
        if status == ERROR_FILE_NOT_FOUND {
            return Ok(None);
        }
        if status != ERROR_SUCCESS {
            return Err(AutostartError {
                operation: "open key",
                code: status.0,
            });
        }
        let mut size = 0u32;
        let status = unsafe {
            RegQueryValueExW(
                key,
                PCWSTR(value_name.as_ptr()),
                None,
                None,
                None,
                Some(&mut size),
            )
        };
        if status == ERROR_FILE_NOT_FOUND {
            unsafe {
                let _ = RegCloseKey(key);
            }
            return Ok(None);
        }
        if status != ERROR_SUCCESS {
            unsafe {
                let _ = RegCloseKey(key);
            }
            return Err(AutostartError {
                operation: "query size",
                code: status.0,
            });
        }
        let mut buffer = vec![0u16; ((size as usize).div_ceil(2)).max(1)];
        let mut actual = size;
        let status = unsafe {
            RegQueryValueExW(
                key,
                PCWSTR(value_name.as_ptr()),
                None,
                None,
                Some(buffer.as_mut_ptr() as *mut u8),
                Some(&mut actual),
            )
        };
        unsafe {
            let _ = RegCloseKey(key);
        }
        if status != ERROR_SUCCESS {
            return Err(AutostartError {
                operation: "query value",
                code: status.0,
            });
        }
        let units = (actual as usize / 2).min(buffer.len());
        let mut text = String::from_utf16_lossy(&buffer[..units]);
        while text.ends_with('\0') {
            text.pop();
        }
        Ok(Some(text))
    }

    fn write_value(command: Option<&str>) -> Result<bool, AutostartError> {
        let subkey = wide(RUN_KEY);
        let value_name = wide(RUN_VALUE_NAME);
        match command {
            Some(command) => {
                let mut key = HKEY::default();
                let status = unsafe {
                    RegCreateKeyExW(
                        HKEY_CURRENT_USER,
                        PCWSTR(subkey.as_ptr()),
                        0,
                        PCWSTR::null(),
                        REG_OPTION_NON_VOLATILE,
                        KEY_SET_VALUE,
                        None,
                        &mut key,
                        None,
                    )
                };
                if status != ERROR_SUCCESS {
                    return Err(AutostartError {
                        operation: "create key",
                        code: status.0,
                    });
                }
                let data = wide(command);
                let bytes = unsafe {
                    std::slice::from_raw_parts(
                        data.as_ptr() as *const u8,
                        data.len() * std::mem::size_of::<u16>(),
                    )
                };
                let status = unsafe {
                    RegSetValueExW(
                        key,
                        PCWSTR(value_name.as_ptr()),
                        0,
                        REG_SZ,
                        Some(bytes),
                    )
                };
                unsafe {
                    let _ = RegCloseKey(key);
                }
                if status != ERROR_SUCCESS {
                    return Err(AutostartError {
                        operation: "set value",
                        code: status.0,
                    });
                }
                Ok(true)
            }
            None => {
                let mut key = HKEY::default();
                let status = unsafe {
                    RegOpenKeyExW(
                        HKEY_CURRENT_USER,
                        PCWSTR(subkey.as_ptr()),
                        0,
                        KEY_SET_VALUE,
                        &mut key,
                    )
                };
                if status == ERROR_FILE_NOT_FOUND {
                    return Ok(false);
                }
                if status != ERROR_SUCCESS {
                    return Err(AutostartError {
                        operation: "open key",
                        code: status.0,
                    });
                }
                let status = unsafe { RegDeleteValueW(key, PCWSTR(value_name.as_ptr())) };
                unsafe {
                    let _ = RegCloseKey(key);
                }
                if status == ERROR_FILE_NOT_FOUND {
                    return Ok(false);
                }
                if status != ERROR_SUCCESS {
                    return Err(AutostartError {
                        operation: "delete value",
                        code: status.0,
                    });
                }
                Ok(true)
            }
        }
    }

    pub fn is_on() -> bool {
        matches!(read_value(), Ok(Some(_)))
    }

    pub fn set(on: bool) -> Result<(), AutostartError> {
        if !on {
            write_value(None)?;
            return Ok(());
        }
        let exe = std::env::current_exe().map_err(|error| AutostartError {
            operation: "current exe",
            code: error.raw_os_error().unwrap_or(0) as u32,
        })?;
        let layout = Layout::detect(&exe);
        let target = run_target(&layout, &exe);
        let command = run_command(&target, true);
        write_value(Some(&command))?;
        Ok(())
    }

    pub fn forget_inside(root: &Path) -> Result<bool, AutostartError> {
        let existing = read_value()?;
        if !should_forget(existing.as_deref(), root) {
            return Ok(false);
        }
        write_value(None)
    }
}

#[cfg(not(windows))]
pub use fallback::forget_inside;
#[cfg(not(windows))]
#[allow(unused_imports)]
pub use fallback::{is_on, set};

#[cfg(not(windows))]
mod fallback {
    use super::AutostartError;
    use std::path::Path;

    pub fn is_on() -> bool {
        false
    }

    pub fn set(_on: bool) -> Result<(), AutostartError> {
        Ok(())
    }

    pub fn forget_inside(_root: &Path) -> Result<bool, AutostartError> {
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::format_run_value;

    fn root() -> PathBuf {
        PathBuf::from(r"C:\Users\u\AppData\Roaming\rustyfiles\addons\mrpicker")
    }

    #[test]
    fn run_target_uses_stable_launcher_in_addon_modes_and_exe_standalone() {
        let root = root();
        let exe = root.join("mrpicker.exe");
        assert_eq!(
            run_target(
                &Layout::Addon {
                    root: root.clone(),
                    version: "1.2.3".into(),
                },
                &exe
            ),
            root.join("mrpicker-start.exe")
        );
        assert_eq!(
            run_target(
                &Layout::Launcher {
                    root: root.clone(),
                    target: exe.clone(),
                },
                &exe
            ),
            root.join("mrpicker-start.exe")
        );
        let standalone = PathBuf::from(r"C:\Tools\mrpicker.exe");
        assert_eq!(run_target(&Layout::Standalone, &standalone), standalone);
    }

    #[test]
    fn run_command_quotes_exe_and_optionally_adds_resident() {
        let exe = Path::new(r"C:\Users\u\App Data\mrpicker-start.exe");
        assert_eq!(
            run_command(exe, true),
            r#""C:\Users\u\App Data\mrpicker-start.exe" --resident"#
        );
        assert_eq!(
            run_command(exe, false),
            r#""C:\Users\u\App Data\mrpicker-start.exe""#
        );
    }

    #[test]
    fn forget_only_removes_run_values_inside_its_own_root() {
        let root = root();
        let inside = format_run_value(&root.join("mrpicker-start.exe"), &["--resident"]);
        assert!(should_forget(Some(&inside), &root));
        assert!(should_forget(Some(&format_run_value(&root.join("mrpicker.exe"), &[])), &root));

        let outside = format_run_value(Path::new(r"C:\Tools\mrpicker.exe"), &["--resident"]);
        assert!(!should_forget(Some(&outside), &root));

        let sibling = format_run_value(
            Path::new(r"C:\Users\u\AppData\Roaming\rustyfiles\addons\mrpicker2\mrpicker-start.exe"),
            &["--resident"],
        );
        assert!(!should_forget(Some(&sibling), &root));

        let escaped = format_run_value(
            Path::new(r"C:\Users\u\AppData\Roaming\rustyfiles\addons\mrpicker\..\other\mrpicker.exe"),
            &[],
        );
        assert!(!should_forget(Some(&escaped), &root));

        assert!(!should_forget(None, &root));
        assert!(!should_forget(Some(""), &root));
        assert!(!should_forget(Some("not a valid value"), &root));
    }
}

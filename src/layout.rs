//! Add-on layout detection and Run-key value handling.

use std::path::{Path, PathBuf};

pub const RUN_TARGET_NAME: &str = "mrpicker-start.exe";
pub const INSTALLED_FILE_NAME: &str = "installed.json";
pub const HOST_EXE_NAME: &str = "mrpicker.exe";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledInfo {
    pub version: String,
    pub exe: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Layout {
    Standalone,
    Addon { root: PathBuf, version: String },
    Launcher { root: PathBuf, target: PathBuf },
}

impl Layout {
    pub fn detect(exe_path: &Path) -> Layout {
        detect_layout(exe_path)
    }

    pub fn run_target(&self) -> Option<PathBuf> {
        match self {
            Layout::Addon { root, .. } | Layout::Launcher { root, .. } => {
                Some(root.join(RUN_TARGET_NAME))
            }
            Layout::Standalone => None,
        }
    }

    pub fn root(&self) -> Option<&Path> {
        match self {
            Layout::Addon { root, .. } | Layout::Launcher { root, .. } => Some(root),
            Layout::Standalone => None,
        }
    }
}

pub fn valid_installed_version(version: &str) -> bool {
    let mut segments = version.split('.');
    let mut count = 0;
    for segment in segments.by_ref() {
        count += 1;
        if segment.is_empty() || !segment.bytes().all(|byte| byte.is_ascii_digit()) {
            return false;
        }
    }
    count == 3
}

pub fn valid_exe_name(exe: &str) -> bool {
    if exe.is_empty() || exe == "." || exe == ".." {
        return false;
    }
    !exe.contains(['/', '\\', ':', '\0'])
}

pub fn parse_installed_json(input: &str) -> Option<InstalledInfo> {
    let value: serde_json::Value = serde_json::from_str(input).ok()?;
    let object = value.as_object()?;
    let version = object.get("version")?.as_str()?;
    let exe = object.get("exe")?.as_str()?;
    if !valid_installed_version(version) || !valid_exe_name(exe) {
        return None;
    }
    Some(InstalledInfo {
        version: version.to_string(),
        exe: exe.to_string(),
    })
}

pub fn detect_layout_from(exe_path: &Path, installed_json: Option<&str>) -> Layout {
    let Some(root) = exe_path.parent() else {
        return Layout::Standalone;
    };
    let Some(file_name) = exe_path.file_name().and_then(|name| name.to_str()) else {
        return Layout::Standalone;
    };
    let Some(info) = installed_json.and_then(parse_installed_json) else {
        return Layout::Standalone;
    };
    if file_name.eq_ignore_ascii_case(RUN_TARGET_NAME) {
        return Layout::Launcher {
            root: root.to_path_buf(),
            target: root.join(info.exe),
        };
    }
    if file_name.eq_ignore_ascii_case(&info.exe) {
        return Layout::Addon {
            root: root.to_path_buf(),
            version: info.version,
        };
    }
    Layout::Standalone
}

fn read_installed_json(root: &Path) -> Option<String> {
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.flatten() {
            if entry
                .file_name()
                .to_str()
                .is_some_and(|name| name.eq_ignore_ascii_case(INSTALLED_FILE_NAME))
            {
                return std::fs::read_to_string(entry.path()).ok();
            }
        }
    }
    std::fs::read_to_string(root.join(INSTALLED_FILE_NAME)).ok()
}

pub fn detect_layout(exe_path: &Path) -> Layout {
    let installed = exe_path.parent().and_then(read_installed_json);
    detect_layout_from(exe_path, installed.as_deref())
}

fn quote_argument(argument: &str) -> String {
    if argument.is_empty() || argument.contains([' ', '\t', '"']) {
        format!("\"{}\"", argument.replace('"', "\\\""))
    } else {
        argument.to_string()
    }
}

pub fn format_run_value(exe: &Path, args: &[&str]) -> String {
    let mut value = format!("\"{}\"", exe.display());
    for arg in args {
        value.push(' ');
        value.push_str(&quote_argument(arg));
    }
    value
}

fn split_command_line(input: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut has_token = false;
    for ch in input.chars() {
        if ch == '"' {
            in_quotes = !in_quotes;
            has_token = true;
        } else if ch.is_whitespace() && !in_quotes {
            if has_token {
                args.push(std::mem::take(&mut current));
                has_token = false;
            }
        } else {
            current.push(ch);
            has_token = true;
        }
    }
    if has_token {
        args.push(current);
    }
    args
}

pub fn parse_run_value(value: &str) -> Option<(PathBuf, Vec<String>)> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(rest) = trimmed.strip_prefix('"') {
        let end = rest.find('"')?;
        let exe = &rest[..end];
        if exe.is_empty() {
            return None;
        }
        let args = split_command_line(&rest[end + 1..]);
        Some((PathBuf::from(exe), args))
    } else {
        let mut parts = trimmed.splitn(2, char::is_whitespace);
        let exe = parts.next()?;
        if exe.is_empty() {
            return None;
        }
        let args = parts
            .next()
            .map(split_command_line)
            .unwrap_or_default();
        Some((PathBuf::from(exe), args))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum PathPart {
    Prefix(String),
    Root,
    Normal(String),
}

fn normalize_components(path: &Path) -> Option<Vec<PathPart>> {
    use std::path::Component;
    let mut parts: Vec<PathPart> = Vec::new();
    for component in path.components() {
        match component {
            Component::Prefix(prefix) => {
                parts.push(PathPart::Prefix(
                    prefix.as_os_str().to_string_lossy().to_lowercase(),
                ));
            }
            Component::RootDir => parts.push(PathPart::Root),
            Component::CurDir => {}
            Component::ParentDir => match parts.last() {
                Some(PathPart::Normal(_)) => {
                    parts.pop();
                }
                _ => return None,
            },
            Component::Normal(segment) => {
                parts.push(PathPart::Normal(segment.to_string_lossy().to_lowercase()));
            }
        }
    }
    Some(parts)
}

pub fn path_inside_root(candidate: &Path, root: &Path) -> bool {
    let Some(candidate_parts) = normalize_components(candidate) else {
        return false;
    };
    let Some(root_parts) = normalize_components(root) else {
        return false;
    };
    candidate_parts.len() > root_parts.len() && candidate_parts.starts_with(&root_parts)
}

pub fn run_value_inside(value: &str, addon_root: &Path) -> bool {
    let Some((exe, _)) = parse_run_value(value) else {
        return false;
    };
    path_inside_root(&exe, addon_root)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> PathBuf {
        PathBuf::from(r"C:\Users\u\AppData\Roaming\rustyfiles\addons\mrpicker")
    }

    #[test]
    fn installed_version_requires_three_numeric_segments() {
        for ok in ["0.1.0", "1.2.3", "10.200.3000"] {
            assert!(valid_installed_version(ok), "{ok}");
        }
        for bad in [
            "", "1", "1.2", "1.2.3.4", "1.2.x", "1..2", "v1.2.3", "1.2.3-beta", " 1.2.3",
        ] {
            assert!(!valid_installed_version(bad), "{bad}");
        }
    }

    #[test]
    fn installed_exe_name_rejects_separators_and_dot_names() {
        for ok in ["mrpicker.exe", "MRPicker.EXE", "start.exe"] {
            assert!(valid_exe_name(ok), "{ok}");
        }
        for bad in ["", ".", "..", r"sub\mrpicker.exe", "sub/mrpicker.exe", r"C:\mrpicker.exe"] {
            assert!(!valid_exe_name(bad), "{bad}");
        }
    }

    #[test]
    fn installed_json_parses_and_validates() {
        let info = parse_installed_json(r#"{"version":"1.2.3","exe":"mrpicker.exe"}"#)
            .expect("valid installed.json");
        assert_eq!(info.version, "1.2.3");
        assert_eq!(info.exe, "mrpicker.exe");

        assert!(parse_installed_json(r#"{"version":"1.2.3","exe":"sub\\mrpicker.exe"}"#).is_none());
        assert!(parse_installed_json(r#"{"version":"1.2","exe":"mrpicker.exe"}"#).is_none());
        assert!(parse_installed_json(r#"{"version":"1.2.3"}"#).is_none());
        assert!(parse_installed_json("not json").is_none());
    }

    #[test]
    fn detects_addon_layout_case_insensitively() {
        let exe = root().join("MRPICKER.EXE");
        let installed = r#"{"version":"1.2.3","exe":"MrPicker.Exe"}"#;
        assert_eq!(
            detect_layout_from(&exe, Some(installed)),
            Layout::Addon {
                root: root(),
                version: "1.2.3".into(),
            }
        );
    }

    #[test]
    fn detects_launcher_layout_case_insensitively() {
        let exe = root().join("MRPICKER-START.EXE");
        let installed = r#"{"version":"1.2.3","exe":"mrpicker.exe"}"#;
        assert_eq!(
            detect_layout_from(&exe, Some(installed)),
            Layout::Launcher {
                root: root(),
                target: root().join("mrpicker.exe"),
            }
        );
    }

    #[test]
    fn detects_standalone_without_valid_matching_installed_json() {
        let exe = root().join("mrpicker.exe");
        let installed = r#"{"version":"1.2.3","exe":"mrpicker.exe"}"#;
        assert_eq!(detect_layout_from(&exe, None), Layout::Standalone);
        assert_eq!(
            detect_layout_from(&exe, Some("broken")),
            Layout::Standalone
        );
        assert_eq!(
            detect_layout_from(&root().join("other.exe"), Some(installed)),
            Layout::Standalone
        );
        assert_eq!(
            detect_layout_from(&root().join("mrpicker-start.exe"), None),
            Layout::Standalone
        );
    }

    #[test]
    fn run_target_points_at_stable_launcher_in_addon_and_launcher_modes() {
        let addon = Layout::Addon {
            root: root(),
            version: "1.2.3".into(),
        };
        assert_eq!(addon.run_target(), Some(root().join("mrpicker-start.exe")));

        let launcher = Layout::Launcher {
            root: root(),
            target: root().join("mrpicker.exe"),
        };
        assert_eq!(
            launcher.run_target(),
            Some(root().join("mrpicker-start.exe"))
        );
        assert_eq!(Layout::Standalone.run_target(), None);
    }

    #[test]
    fn run_value_formats_quoted_exe_and_roundtrips_args() {
        let exe = Path::new(r"C:\Users\u\App Data\mrpicker-start.exe");
        let formatted = format_run_value(exe, &["--resident"]);
        assert_eq!(
            formatted,
            r#""C:\Users\u\App Data\mrpicker-start.exe" --resident"#
        );
        let (parsed_exe, parsed_args) = parse_run_value(&formatted).expect("roundtrip");
        assert_eq!(parsed_exe, exe);
        assert_eq!(parsed_args, vec!["--resident".to_string()]);

        let formatted_no_args = format_run_value(exe, &[]);
        assert_eq!(
            formatted_no_args,
            r#""C:\Users\u\App Data\mrpicker-start.exe""#
        );
        assert!(parse_run_value("").is_none());
        assert!(parse_run_value("   ").is_none());
        assert!(parse_run_value(r#""C:\no-closing-quote.exe"#).is_none());
    }

    #[test]
    fn run_value_parser_handles_unquoted_values() {
        let (exe, args) = parse_run_value(r"C:\mrpicker\mrpicker.exe --resident --pick")
            .expect("unquoted value");
        assert_eq!(exe, PathBuf::from(r"C:\mrpicker\mrpicker.exe"));
        assert_eq!(args, vec!["--resident".to_string(), "--pick".to_string()]);

        let (exe, args) = parse_run_value(r#""C:\my dir\mrpicker.exe" --resident"#).expect("quoted");
        assert_eq!(exe, PathBuf::from(r"C:\my dir\mrpicker.exe"));
        assert_eq!(args, vec!["--resident".to_string()]);
    }

    #[test]
    fn run_value_inside_only_matches_paths_inside_its_own_root() {
        let root = root();
        let inside = format_run_value(&root.join("mrpicker-start.exe"), &["--resident"]);
        assert!(run_value_inside(&inside, &root));

        let nested = format_run_value(&root.join("bin").join("mrpicker.exe"), &[]);
        assert!(run_value_inside(&nested, &root));

        let casing = format_run_value(
            Path::new(r"C:\USERS\u\APPDATA\ROAMING\RUSTYFILES\ADDONS\MRPICKER\mrpicker-start.exe"),
            &["--resident"],
        );
        assert!(run_value_inside(&casing, &root));

        let sibling = format_run_value(
            Path::new(r"C:\Users\u\AppData\Roaming\rustyfiles\addons\mrpicker2\mrpicker-start.exe"),
            &["--resident"],
        );
        assert!(!run_value_inside(&sibling, &root));

        let escaped = format_run_value(
            Path::new(r"C:\Users\u\AppData\Roaming\rustyfiles\addons\mrpicker\..\other\mrpicker.exe"),
            &[],
        );
        assert!(!run_value_inside(&escaped, &root));

        let outside = format_run_value(
            Path::new(r"C:\Users\u\AppData\Roaming\rustyfiles\addons\mrpicker-backup\mrpicker.exe"),
            &[],
        );
        assert!(!run_value_inside(&outside, &root));

        assert!(!run_value_inside("", &root));
        assert!(!run_value_inside("not a valid value", &root));
        assert!(!run_value_inside(&format_run_value(&root, &[]), &root));
    }

    #[test]
    fn path_inside_root_is_boundary_safe() {
        let root = root();
        assert!(path_inside_root(&root.join("mrpicker.exe"), &root));
        assert!(path_inside_root(&root.join("a").join("b.exe"), &root));
        assert!(!path_inside_root(&root, &root));
        assert!(!path_inside_root(
            &root.with_file_name("mrpicker2").join("mrpicker.exe"),
            &root
        ));
        assert!(!path_inside_root(
            &root.join("..").join("mrpicker2").join("mrpicker.exe"),
            &root
        ));
    }
}

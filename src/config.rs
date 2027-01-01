//! Persistent settings in `%APPDATA%\mrpicker\settings.toml` (or
//! `MRPICKER_CONFIG_DIR`).
//!
//! Reading is tolerant: a missing file, unreadable file or invalid TOML falls
//! back to the defaults, and individual keys with bad values fall back to that
//! key's default without discarding the rest of the file. Unknown keys are
//! ignored on read and are not written back on save. Loading never writes to
//! disk, so a corrupt settings file is left untouched until the user (or a
//! later explicit save) replaces it; saves are atomic via temp file + rename in
//! the same directory.

use crate::format::ColorFormat;
use crate::hotkey::{DEFAULT_HOTKEY, parse_hotkey};
use std::io;
use std::path::{Path, PathBuf};

pub const SETTINGS_FILE_NAME: &str = "settings.toml";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub default_format: ColorFormat,
    pub hotkey: String,
    pub language: Option<String>,
    pub autostart: bool,
    pub show_name: bool,
    pub tour_seen: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            default_format: ColorFormat::Hex,
            hotkey: DEFAULT_HOTKEY.to_string(),
            language: None,
            autostart: false,
            show_name: false,
            tour_seen: false,
        }
    }
}

pub fn parse_config(input: &str) -> Result<Config, toml::de::Error> {
    let table: toml::Table = toml::from_str(input)?;
    let mut config = Config::default();
    if let Some(raw) = table.get("default_format").and_then(toml::Value::as_str)
        && let Some(format) = ColorFormat::from_id(raw)
    {
        config.default_format = format;
    }
    if let Some(raw) = table.get("hotkey").and_then(toml::Value::as_str)
        && let Ok(hotkey) = parse_hotkey(raw)
    {
        config.hotkey = hotkey.format();
    }
    if let Some(raw) = table.get("language").and_then(toml::Value::as_str) {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            config.language = Some(trimmed.to_string());
        }
    }
    if let Some(value) = table.get("autostart").and_then(toml::Value::as_bool) {
        config.autostart = value;
    }
    if let Some(value) = table.get("show_name").and_then(toml::Value::as_bool) {
        config.show_name = value;
    }
    if let Some(value) = table.get("tour_seen").and_then(toml::Value::as_bool) {
        config.tour_seen = value;
    }
    Ok(config)
}

pub fn serialize_config(config: &Config) -> String {
    let mut table = toml::Table::new();
    table.insert(
        "default_format".to_string(),
        toml::Value::String(config.default_format.as_str().to_string()),
    );
    table.insert(
        "hotkey".to_string(),
        toml::Value::String(config.hotkey.clone()),
    );
    if let Some(language) = &config.language {
        table.insert(
            "language".to_string(),
            toml::Value::String(language.clone()),
        );
    }
    table.insert("autostart".to_string(), toml::Value::Boolean(config.autostart));
    table.insert("show_name".to_string(), toml::Value::Boolean(config.show_name));
    table.insert("tour_seen".to_string(), toml::Value::Boolean(config.tour_seen));
    toml::to_string(&table).unwrap_or_default()
}

pub fn settings_path() -> Option<PathBuf> {
    crate::paths::data_dir_from_env().map(|dir| dir.join(SETTINGS_FILE_NAME))
}

pub fn load() -> Config {
    match settings_path() {
        Some(path) => load_from_path(&path),
        None => Config::default(),
    }
}

pub fn load_from_path(path: &Path) -> Config {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Config::default();
    };
    parse_config(&text).unwrap_or_default()
}

pub fn save(config: &Config) -> io::Result<()> {
    let path = settings_path().ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "config directory is unavailable")
    })?;
    save_to_path(&path, config)
}

pub fn save_to_path(path: &Path, config: &Config) -> io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    let mut temp_os = path.as_os_str().to_os_string();
    temp_os.push(".tmp");
    let temp_path = PathBuf::from(temp_os);
    let text = serialize_config(config);
    std::fs::write(&temp_path, text.as_bytes())?;
    match std::fs::rename(&temp_path, path) {
        Ok(()) => Ok(()),
        Err(error) => {
            let _ = std::fs::remove_file(&temp_path);
            Err(error)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new() -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let path = std::env::temp_dir().join(format!(
                "mrpicker-config-test-{}-{nanos}",
                std::process::id()
            ));
            std::fs::create_dir_all(&path).expect("create temp dir");
            Self { path }
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn defaults_match_spec() {
        let config = Config::default();
        assert_eq!(config.default_format, ColorFormat::Hex);
        assert_eq!(config.hotkey, "Ctrl+Alt+C");
        assert_eq!(config.language, None);
        assert!(!config.autostart);
        assert!(!config.show_name);
        assert!(!config.tour_seen);
    }

    #[test]
    fn parse_reads_all_fields_and_normalizes_hotkey() {
        let input = r#"
default_format = "hsl"
hotkey = " alt + shift + x "
language = "es-CO"
autostart = true
show_name = true
tour_seen = true
"#;
        let config = parse_config(input).expect("valid toml");
        assert_eq!(config.default_format, ColorFormat::Hsl);
        assert_eq!(config.hotkey, "Alt+Shift+X");
        assert_eq!(config.language.as_deref(), Some("es-CO"));
        assert!(config.autostart);
        assert!(config.show_name);
        assert!(config.tour_seen);
    }

    #[test]
    fn parse_missing_keys_keeps_each_default() {
        let config = parse_config("").expect("empty toml");
        assert_eq!(config, Config::default());
        let config = parse_config("show_name = true").expect("valid toml");
        assert_eq!(config.default_format, ColorFormat::Hex);
        assert_eq!(config.hotkey, "Ctrl+Alt+C");
        assert_eq!(config.language, None);
        assert!(!config.autostart);
        assert!(config.show_name);
    }

    #[test]
    fn parse_ignores_unknown_keys_safely() {
        let input = r#"
default_format = "rgb"
future_flag = true
[future_section]
value = 42
"#;
        let config = parse_config(input).expect("unknown keys are accepted");
        assert_eq!(config.default_format, ColorFormat::Rgb);
        assert_eq!(config.hotkey, "Ctrl+Alt+C");
    }

    #[test]
    fn parse_bad_values_fall_back_per_key() {
        let input = r#"
default_format = "cmyk"
hotkey = "Ctrl+Alt"
language = 42
autostart = "yes"
show_name = 1
tour_seen = "yes"
"#;
        let config = parse_config(input).expect("valid toml with bad value types");
        assert_eq!(config, Config::default());

        let input = r#"
default_format = "cmyk"
hotkey = "Ctrl+Alt+X"
language = ""
autostart = true
show_name = "nope"
tour_seen = 1
"#;
        let config = parse_config(input).expect("valid toml");
        assert_eq!(config.default_format, ColorFormat::Hex);
        assert_eq!(config.hotkey, "Ctrl+Alt+X");
        assert_eq!(config.language, None);
        assert!(config.autostart);
        assert!(!config.show_name);
    }

    #[test]
    fn parse_rejects_malformed_toml() {
        assert!(parse_config("default_format = ").is_err());
        assert!(parse_config("not toml").is_err());
    }

    #[test]
    fn load_missing_returns_defaults_and_corrupt_file_is_left_untouched() {
        let dir = TempDir::new();
        let missing = dir.path.join("missing.toml");
        assert_eq!(load_from_path(&missing), Config::default());
        assert!(!missing.exists());

        let corrupt = dir.path.join("settings.toml");
        let body = "default_format = ";
        std::fs::write(&corrupt, body).expect("write corrupt file");
        assert_eq!(load_from_path(&corrupt), Config::default());
        assert_eq!(
            std::fs::read_to_string(&corrupt).expect("read corrupt file"),
            body,
            "loading must not overwrite the corrupt file"
        );
    }

    #[test]
    fn save_and_load_roundtrip_atomically() {
        let dir = TempDir::new();
        let path = dir.path.join("nested").join(SETTINGS_FILE_NAME);
        let config = Config {
            default_format: ColorFormat::Hsl,
            hotkey: "Ctrl+Shift+H".to_string(),
            language: Some("es".to_string()),
            autostart: true,
            show_name: true,
            tour_seen: true,
        };

        save_to_path(&path, &config).expect("save");
        assert_eq!(load_from_path(&path), config);

        let text = std::fs::read_to_string(&path).expect("read saved file");
        assert!(text.contains("default_format = \"hsl\""));
        assert!(text.contains("hotkey = \"Ctrl+Shift+H\""));
        assert!(text.contains("language = \"es\""));
        assert!(text.contains("autostart = true"));
        assert!(text.contains("show_name = true"));
        assert!(text.contains("tour_seen = true"));
        assert!(
            !path.with_file_name("settings.toml.tmp").exists(),
            "temp file must be renamed away"
        );

        let mut updated = config.clone();
        updated.default_format = ColorFormat::Rgb;
        updated.language = None;
        updated.autostart = false;
        save_to_path(&path, &updated).expect("overwrite");
        assert_eq!(load_from_path(&path), updated);
        let text = std::fs::read_to_string(&path).expect("read updated file");
        assert!(!text.contains("language"));
    }

    #[test]
    fn serialize_roundtrips_through_parse() {
        let config = Config {
            default_format: ColorFormat::Rgb,
            hotkey: "Ctrl+Alt+C".to_string(),
            language: Some("fr".to_string()),
            autostart: false,
            show_name: true,
            tour_seen: true,
        };
        let text = serialize_config(&config);
        assert_eq!(parse_config(&text).expect("valid toml"), config);
    }

    #[test]
    fn old_palette_hotkey_is_ignored_on_load_and_omitted_on_save() {
        let dir = TempDir::new();
        let path = dir.path.join(SETTINGS_FILE_NAME);
        let legacy = r#"
default_format = "rgb"
hotkey = "Alt+Shift+X"
palette_hotkey = "Ctrl+Alt+P"
language = "es"
autostart = true
show_name = true
"#;
        std::fs::write(&path, legacy).expect("write legacy config");
        let loaded = load_from_path(&path);
        assert_eq!(loaded.default_format, ColorFormat::Rgb);
        assert_eq!(loaded.hotkey, "Alt+Shift+X");
        assert_eq!(loaded.language.as_deref(), Some("es"));
        assert!(loaded.autostart);
        assert!(loaded.show_name);

        let text = serialize_config(&loaded);
        assert!(!text.contains("palette_hotkey"), "new saves omit the removed key");
        assert_eq!(parse_config(&text).expect("roundtrip"), loaded);

        let empty = parse_config("palette_hotkey = \"\"").expect("old key is ignored");
        assert_eq!(empty, Config::default());
        let bad_type = parse_config("palette_hotkey = 42").expect("old key type is ignored");
        assert_eq!(bad_type, Config::default());

        save_to_path(&path, &loaded).expect("save");
        let saved = std::fs::read_to_string(&path).expect("read saved config");
        assert!(!saved.contains("palette_hotkey"));
    }

    #[test]
    fn missing_tour_seen_is_backward_compatible_and_roundtrips() {
        let legacy = "default_format = \"rgb\"\nhotkey = \"Ctrl+Alt+C\"";
        let loaded = parse_config(legacy).expect("legacy config without tour_seen");
        assert_eq!(loaded.default_format, ColorFormat::Rgb);
        assert!(!loaded.tour_seen, "missing tour_seen defaults to false");

        let mut updated = loaded.clone();
        updated.tour_seen = true;
        let text = serialize_config(&updated);
        assert!(text.contains("tour_seen = true"));
        let reparsed = parse_config(&text).expect("roundtrip");
        assert_eq!(reparsed, updated);
        assert!(reparsed.tour_seen);

        let bad = parse_config("tour_seen = \"yes\"").expect("valid toml, bad type");
        assert!(!bad.tour_seen);
    }
}

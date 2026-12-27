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
use crate::hotkey::{
    DEFAULT_HOTKEY, DEFAULT_PALETTE_HOTKEY, normalize_palette_hotkey, parse_hotkey,
};
use std::io;
use std::path::{Path, PathBuf};

pub const SETTINGS_FILE_NAME: &str = "settings.toml";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub default_format: ColorFormat,
    pub hotkey: String,
    /// Quick Palette hotkey (TOML `palette_hotkey`). Default `Ctrl+Alt+P`;
    /// an empty string disables the shortcut.
    pub palette_hotkey: String,
    pub language: Option<String>,
    pub autostart: bool,
    pub show_name: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            default_format: ColorFormat::Hex,
            hotkey: DEFAULT_HOTKEY.to_string(),
            palette_hotkey: DEFAULT_PALETTE_HOTKEY.to_string(),
            language: None,
            autostart: false,
            show_name: false,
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
    if let Some(raw) = table.get("palette_hotkey").and_then(toml::Value::as_str) {
        config.palette_hotkey = normalize_palette_hotkey(raw);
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
    table.insert(
        "palette_hotkey".to_string(),
        toml::Value::String(config.palette_hotkey.clone()),
    );
    if let Some(language) = &config.language {
        table.insert(
            "language".to_string(),
            toml::Value::String(language.clone()),
        );
    }
    table.insert("autostart".to_string(), toml::Value::Boolean(config.autostart));
    table.insert("show_name".to_string(), toml::Value::Boolean(config.show_name));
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
        assert_eq!(config.palette_hotkey, "Ctrl+Alt+P");
        assert_eq!(config.language, None);
        assert!(!config.autostart);
        assert!(!config.show_name);
    }

    #[test]
    fn parse_reads_all_fields_and_normalizes_hotkey() {
        let input = r#"
default_format = "hsl"
hotkey = " alt + shift + x "
palette_hotkey = " ctrl + shift + 9 "
language = "es-CO"
autostart = true
show_name = true
"#;
        let config = parse_config(input).expect("valid toml");
        assert_eq!(config.default_format, ColorFormat::Hsl);
        assert_eq!(config.hotkey, "Alt+Shift+X");
        assert_eq!(config.palette_hotkey, "Ctrl+Shift+9");
        assert_eq!(config.language.as_deref(), Some("es-CO"));
        assert!(config.autostart);
        assert!(config.show_name);
    }

    #[test]
    fn parse_missing_keys_keeps_each_default() {
        let config = parse_config("").expect("empty toml");
        assert_eq!(config, Config::default());
        let config = parse_config("show_name = true").expect("valid toml");
        assert_eq!(config.default_format, ColorFormat::Hex);
        assert_eq!(config.hotkey, "Ctrl+Alt+C");
        assert_eq!(config.palette_hotkey, "Ctrl+Alt+P");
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
palette_hotkey = "Ctrl+Alt"
language = 42
autostart = "yes"
show_name = 1
"#;
        let config = parse_config(input).expect("valid toml with bad value types");
        assert_eq!(config, Config::default());

        let input = r#"
default_format = "cmyk"
hotkey = "Ctrl+Alt+X"
language = ""
autostart = true
show_name = "nope"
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
            palette_hotkey: "Ctrl+Shift+P".to_string(),
            language: Some("es".to_string()),
            autostart: true,
            show_name: true,
        };

        save_to_path(&path, &config).expect("save");
        assert_eq!(load_from_path(&path), config);

        let text = std::fs::read_to_string(&path).expect("read saved file");
        assert!(text.contains("default_format = \"hsl\""));
        assert!(text.contains("hotkey = \"Ctrl+Shift+H\""));
        assert!(text.contains("palette_hotkey = \"Ctrl+Shift+P\""));
        assert!(text.contains("language = \"es\""));
        assert!(text.contains("autostart = true"));
        assert!(text.contains("show_name = true"));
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
            palette_hotkey: "Ctrl+Alt+P".to_string(),
            language: Some("fr".to_string()),
            autostart: false,
            show_name: true,
        };
        let text = serialize_config(&config);
        assert_eq!(parse_config(&text).expect("valid toml"), config);
    }

    #[test]
    fn palette_hotkey_defaults_roundtrips_disables_and_falls_back_when_invalid() {
        assert_eq!(Config::default().palette_hotkey, "Ctrl+Alt+P");

        let empty = parse_config("palette_hotkey = \"\"").expect("valid toml");
        assert_eq!(empty.palette_hotkey, "", "empty disables the shortcut");
        let text = serialize_config(&empty);
        assert!(text.contains("palette_hotkey = \"\""));
        assert_eq!(parse_config(&text).expect("roundtrip"), empty);

        let invalid = parse_config("palette_hotkey = \"not-a-chord\"").expect("valid toml");
        assert_eq!(invalid.palette_hotkey, "Ctrl+Alt+P");
        let missing_key = parse_config("palette_hotkey = \"Ctrl+Alt\"").expect("valid toml");
        assert_eq!(missing_key.palette_hotkey, "Ctrl+Alt+P");
        let bad_type = parse_config("palette_hotkey = 42").expect("valid toml");
        assert_eq!(bad_type.palette_hotkey, "Ctrl+Alt+P");

        let custom = Config {
            palette_hotkey: "Ctrl+Shift+9".to_string(),
            ..Config::default()
        };
        let text = serialize_config(&custom);
        assert!(text.contains("palette_hotkey = \"Ctrl+Shift+9\""));
        assert_eq!(parse_config(&text).expect("roundtrip"), custom);

        let normalized = parse_config("palette_hotkey = \" alt + win + f5 \"").expect("toml");
        assert_eq!(normalized.palette_hotkey, "Alt+Win+F5");
    }

    #[test]
    fn disabled_palette_hotkey_survives_save_and_load_roundtrip() {
        let dir = TempDir::new();
        let path = dir.path.join(SETTINGS_FILE_NAME);
        let config = Config {
            palette_hotkey: String::new(),
            ..Config::default()
        };
        save_to_path(&path, &config).expect("save");
        let loaded = load_from_path(&path);
        assert_eq!(loaded.palette_hotkey, "");
        assert_eq!(loaded, config);
        let text = std::fs::read_to_string(&path).expect("read saved file");
        assert!(text.contains("palette_hotkey = \"\""));
    }
}

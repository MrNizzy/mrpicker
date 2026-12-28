//! Pure parsing of rustyfiles' look/settings files and the add-on's
//! `--theme`/`--lang` fallbacks.

use crate::color::Rgb;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const LOOK_JSON_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
    Black,
}

impl Theme {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "system" => Some(Theme::System),
            "light" => Some(Theme::Light),
            "dark" => Some(Theme::Dark),
            "black" => Some(Theme::Black),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Theme::System => "system",
            Theme::Light => "light",
            Theme::Dark => "dark",
            Theme::Black => "black",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct RustySettings {
    pub theme: Option<String>,
    pub language: Option<String>,
    pub accent_color: Option<String>,
    pub backdrop: Option<String>,
    pub theme_folder: Option<String>,
    pub font: Option<String>,
    pub text_percent: Option<f32>,
    pub animations: Option<bool>,
    pub hg: BTreeMap<String, toml::Value>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct LookJson {
    pub version: u32,
    pub theme: Option<String>,
    pub theme_setting: Option<String>,
    pub language: Option<String>,
    pub accent: Option<String>,
    pub font: Option<String>,
    pub text_percent: Option<f32>,
    pub material: Option<String>,
    pub glass: Option<bool>,
    pub colors: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ResolvedLook {
    pub theme: Theme,
    pub language: Option<String>,
    pub accent: Option<String>,
    pub backdrop: Option<String>,
    pub font: Option<String>,
    pub text_percent: Option<f32>,
    pub animations: Option<bool>,
    pub material: Option<String>,
    pub glass: Option<bool>,
    pub colors: BTreeMap<String, serde_json::Value>,
    pub hg: BTreeMap<String, toml::Value>,
}

pub fn parse_settings_toml(input: &str) -> Result<RustySettings, toml::de::Error> {
    let table: toml::Table = toml::from_str(input)?;
    let string_key = |key: &str| {
        table
            .get(key)
            .and_then(|value| value.as_str())
            .map(ToOwned::to_owned)
    };
    let text_percent = table.get("text_percent").and_then(|value| match value {
        toml::Value::Float(number) => Some(*number as f32),
        toml::Value::Integer(number) => Some(*number as f32),
        _ => None,
    });
    let animations = table
        .get("animations")
        .and_then(|value| value.as_bool());
    let mut hg = BTreeMap::new();
    for (key, value) in &table {
        if key.starts_with("hg_") {
            hg.insert(key.clone(), value.clone());
        }
    }
    Ok(RustySettings {
        theme: string_key("theme"),
        language: string_key("language"),
        accent_color: string_key("accent_color"),
        backdrop: string_key("backdrop"),
        theme_folder: string_key("theme_folder"),
        font: string_key("font"),
        text_percent,
        animations,
        hg,
    })
}

pub fn parse_look_json(input: &str) -> Option<LookJson> {
    let value: serde_json::Value = serde_json::from_str(input).ok()?;
    let object = value.as_object()?;
    let version = object.get("version")?.as_u64()?;
    if version != u64::from(LOOK_JSON_VERSION) {
        return None;
    }
    let string_field = |key: &str| {
        object
            .get(key)
            .and_then(|value| value.as_str())
            .map(ToOwned::to_owned)
    };
    let text_percent = object
        .get("text_percent")
        .and_then(|value| value.as_f64())
        .map(|number| number as f32);
    let glass = object.get("glass").and_then(|value| value.as_bool());
    let colors = object
        .get("colors")
        .and_then(|value| value.as_object())
        .map(|map| map.iter().map(|(key, value)| (key.clone(), value.clone())).collect())
        .unwrap_or_default();
    Some(LookJson {
        version: LOOK_JSON_VERSION,
        theme: string_field("theme"),
        theme_setting: string_field("theme_setting"),
        language: string_field("language"),
        accent: string_field("accent"),
        font: string_field("font"),
        text_percent,
        material: string_field("material"),
        glass,
        colors,
    })
}

pub fn parse_theme_accent(input: &str) -> Option<String> {
    let table: toml::Table = toml::from_str(input).ok()?;
    let nonempty = |value: Option<&str>| {
        value
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(ToOwned::to_owned)
    };
    if let Some(accent) = nonempty(table.get("accent").and_then(|value| value.as_str())) {
        return Some(accent);
    }
    if let Some(accent) = nonempty(
        table
            .get("accent_color")
            .and_then(|value| value.as_str()),
    ) {
        return Some(accent);
    }
    if let Some(colors) = table.get("colors").and_then(|value| value.as_table())
        && let Some(accent) = nonempty(colors.get("accent").and_then(|value| value.as_str()))
    {
        return Some(accent);
    }
    None
}

fn file_theme(raw: &str) -> Option<Theme> {
    if raw.trim().is_empty() {
        Some(Theme::System)
    } else {
        Theme::parse(raw)
    }
}

fn nonempty_string(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(ToOwned::to_owned)
}

pub fn resolve_look(
    settings: Option<&RustySettings>,
    look_json: Option<&LookJson>,
    theme_accent: Option<&str>,
    arg_theme: Option<Theme>,
    arg_lang: Option<&str>,
) -> ResolvedLook {
    let theme = settings
        .and_then(|value| value.theme.as_deref())
        .and_then(file_theme)
        .or_else(|| {
            look_json
                .and_then(|value| value.theme.as_deref())
                .and_then(file_theme)
        })
        .or_else(|| {
            look_json
                .and_then(|value| value.theme_setting.as_deref())
                .and_then(file_theme)
        })
        .or(arg_theme)
        .unwrap_or(Theme::System);
    let language = nonempty_string(settings.and_then(|value| value.language.as_deref()))
        .or_else(|| nonempty_string(look_json.and_then(|value| value.language.as_deref())))
        .or_else(|| nonempty_string(arg_lang));
    let accent = nonempty_string(settings.and_then(|value| value.accent_color.as_deref()))
        .or_else(|| nonempty_string(look_json.and_then(|value| value.accent.as_deref())))
        .or_else(|| nonempty_string(theme_accent));
    let font = nonempty_string(settings.and_then(|value| value.font.as_deref()))
        .or_else(|| nonempty_string(look_json.and_then(|value| value.font.as_deref())));
    let text_percent = settings
        .and_then(|value| value.text_percent)
        .or_else(|| look_json.and_then(|value| value.text_percent));
    ResolvedLook {
        theme,
        language,
        accent,
        backdrop: settings.and_then(|value| value.backdrop.clone()),
        font,
        text_percent,
        animations: settings.and_then(|value| value.animations),
        material: look_json.and_then(|value| value.material.clone()),
        glass: look_json.and_then(|value| value.glass),
        colors: look_json.map(|value| value.colors.clone()).unwrap_or_default(),
        hg: settings.map(|value| value.hg.clone()).unwrap_or_default(),
    }
}

pub fn resolve_rustyfiles_config_dir(
    config_dir: Option<&Path>,
    appdata: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(dir) = config_dir.filter(|path| !path.as_os_str().is_empty()) {
        return Some(dir.to_path_buf());
    }
    appdata
        .filter(|path| !path.as_os_str().is_empty())
        .map(|dir| dir.join("rustyfiles"))
}

pub fn resolve_look_json_path(
    look_env: Option<&Path>,
    exe_path: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(path) = look_env.filter(|path| !path.as_os_str().is_empty())
        && path.is_absolute()
    {
        return Some(path.to_path_buf());
    }
    exe_path
        .filter(|path| !path.as_os_str().is_empty())
        .and_then(Path::parent)
        .and_then(Path::parent)
        .map(|dir| dir.join("look.json"))
}

pub fn theme_toml_candidates(config_dir: &Path, theme_folder: &str) -> Vec<PathBuf> {
    let folder = theme_folder.trim();
    if folder.is_empty() {
        return Vec::new();
    }
    let path = PathBuf::from(folder);
    if path.is_absolute() {
        vec![path.join("theme.toml")]
    } else if folder.contains('/') || folder.contains('\\') {
        vec![config_dir.join(path).join("theme.toml")]
    } else {
        vec![
            config_dir.join(&path).join("theme.toml"),
            config_dir.join("themes").join(&path).join("theme.toml"),
        ]
    }
}

pub fn normalize_language(code: &str) -> Option<String> {
    let trimmed = code.trim();
    if trimmed.is_empty() {
        return None;
    }
    let base = trimmed.split(['-', '_']).next()?.trim();
    if base.is_empty() {
        None
    } else {
        Some(base.to_ascii_lowercase())
    }
}

pub fn effective_language(resolved: Option<&str>, windows_locale: Option<&str>) -> String {
    resolved
        .and_then(normalize_language)
        .or_else(|| windows_locale.and_then(normalize_language))
        .unwrap_or_else(|| "en".to_string())
}

/// Resolved colors for the settings window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsPalette {
    pub window_bg: Rgb,
    pub card_bg: Rgb,
    /// Inset tonal surface for fields and sunken containers.
    pub surface_low: Rgb,
    /// Raised tonal surface for expressive cards and grouped panels.
    pub surface_high: Rgb,
    /// Highest tonal step for tracks and strong inset surfaces.
    pub surface_highest: Rgb,
    pub text: Rgb,
    pub muted_text: Rgb,
    pub control_bg: Rgb,
    pub control_text: Rgb,
    pub hover_bg: Rgb,
    pub pressed_bg: Rgb,
    pub border: Rgb,
    pub card_border: Rgb,
    pub accent: Rgb,
    pub accent_soft: Rgb,
    pub accent_text: Rgb,
    pub error: Rgb,
    /// Subtle boundary for disabled controls (exempt from 3:1).
    pub disabled_border: Rgb,
    /// Muted label colour for disabled controls (exempt from 4.5:1).
    pub disabled_text: Rgb,
}

/// WCAG 2.x relative luminance for an sRGB color in `0..=1`.
pub fn relative_luminance(color: Rgb) -> f64 {
    let linear = |channel: u8| {
        let value = f64::from(channel) / 255.0;
        if value <= 0.03928 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
}

/// WCAG contrast ratio between two colors in `1..=21`.
pub fn contrast_ratio(a: Rgb, b: Rgb) -> f64 {
    let first = relative_luminance(a);
    let second = relative_luminance(b);
    let (lighter, darker) = if first >= second {
        (first, second)
    } else {
        (second, first)
    };
    (lighter + 0.05) / (darker + 0.05)
}

pub fn parse_hex_color(raw: &str) -> Option<Rgb> {
    crate::color::parse_hex(raw)
}

/// Linearly blends `from` toward `to` (`t = 0` returns `from`, `t = 1` returns `to`).
pub fn blend_color(from: Rgb, to: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    let channel = |a: u8, b: u8| {
        (f32::from(a) + (f32::from(b) - f32::from(a)) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Rgb::new(
        channel(from.r, to.r),
        channel(from.g, to.g),
        channel(from.b, to.b),
    )
}

pub fn contrast_text(background: Rgb) -> Rgb {
    let luma = 0.2126 * f64::from(background.r)
        + 0.7152 * f64::from(background.g)
        + 0.0722 * f64::from(background.b);
    if luma > 140.0 {
        Rgb::new(0, 0, 0)
    } else {
        Rgb::new(255, 255, 255)
    }
}

pub fn resolve_settings_palette(
    theme: Theme,
    system_dark: bool,
    accent: Option<&str>,
) -> SettingsPalette {
    let is_black = theme == Theme::Black;
    let is_dark = match theme {
        Theme::Light => false,
        Theme::Dark | Theme::Black => true,
        Theme::System => system_dark,
    };
    let (mut palette, soft_t) = if is_black {
        (
            SettingsPalette {
                window_bg: Rgb::new(10, 7, 9),
                card_bg: Rgb::new(20, 13, 17),
                surface_low: Rgb::new(30, 20, 25),
                surface_high: Rgb::new(40, 26, 33),
                surface_highest: Rgb::new(52, 35, 44),
                text: Rgb::new(252, 235, 240),
                muted_text: Rgb::new(216, 185, 196),
                control_bg: Rgb::new(30, 20, 25),
                control_text: Rgb::new(252, 235, 240),
                hover_bg: Rgb::new(40, 26, 33),
                pressed_bg: Rgb::new(52, 35, 44),
                border: Rgb::new(190, 158, 168),
                card_border: Rgb::new(74, 52, 62),
                accent: Rgb::new(255, 179, 92),
                accent_soft: Rgb::new(0, 0, 0),
                accent_text: Rgb::new(0, 0, 0),
                error: Rgb::new(255, 143, 154),
                disabled_border: Rgb::new(74, 52, 62),
                disabled_text: Rgb::new(0, 0, 0),
            },
            0.20,
        )
    } else if is_dark {
        (
            SettingsPalette {
                window_bg: Rgb::new(20, 13, 17),
                card_bg: Rgb::new(29, 19, 24),
                surface_low: Rgb::new(39, 26, 33),
                surface_high: Rgb::new(51, 34, 43),
                surface_highest: Rgb::new(64, 44, 54),
                text: Rgb::new(252, 235, 240),
                muted_text: Rgb::new(230, 198, 209),
                control_bg: Rgb::new(39, 26, 33),
                control_text: Rgb::new(252, 235, 240),
                hover_bg: Rgb::new(51, 34, 43),
                pressed_bg: Rgb::new(64, 44, 54),
                border: Rgb::new(198, 166, 176),
                card_border: Rgb::new(99, 72, 83),
                accent: Rgb::new(255, 179, 92),
                accent_soft: Rgb::new(0, 0, 0),
                accent_text: Rgb::new(0, 0, 0),
                error: Rgb::new(255, 143, 154),
                disabled_border: Rgb::new(99, 72, 83),
                disabled_text: Rgb::new(0, 0, 0),
            },
            0.16,
        )
    } else {
        (
            SettingsPalette {
                window_bg: Rgb::new(244, 238, 241),
                card_bg: Rgb::new(255, 251, 253),
                surface_low: Rgb::new(247, 240, 243),
                surface_high: Rgb::new(243, 231, 237),
                surface_highest: Rgb::new(233, 220, 226),
                text: Rgb::new(34, 16, 22),
                muted_text: Rgb::new(98, 80, 90),
                control_bg: Rgb::new(243, 234, 238),
                control_text: Rgb::new(34, 16, 22),
                hover_bg: Rgb::new(236, 224, 230),
                pressed_bg: Rgb::new(227, 212, 220),
                border: Rgb::new(122, 101, 112),
                card_border: Rgb::new(230, 216, 223),
                accent: Rgb::new(154, 74, 0),
                accent_soft: Rgb::new(0, 0, 0),
                accent_text: Rgb::new(255, 255, 255),
                error: Rgb::new(179, 38, 30),
                disabled_border: Rgb::new(230, 216, 223),
                disabled_text: Rgb::new(0, 0, 0),
            },
            0.14,
        )
    };
    palette.disabled_text = blend_color(palette.control_bg, palette.muted_text, 0.55);
    let accent = accent
        .and_then(parse_hex_color)
        .unwrap_or(palette.accent);
    palette.accent = accent;
    palette.accent_text = contrast_text(accent);
    palette.accent_soft = blend_color(palette.card_bg, accent, soft_t);
    palette
}

#[cfg(windows)]
pub fn system_uses_dark_theme() -> bool {
    use windows::Win32::Foundation::ERROR_SUCCESS;
    use windows::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, REG_DWORD, RegCloseKey, RegOpenKeyExW,
        RegQueryValueExW,
    };
    use windows::core::PCWSTR;

    let subkey: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let value_name: Vec<u16> = "AppsUseLightTheme"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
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
    if status != ERROR_SUCCESS {
        return false;
    }
    let mut data = 0u32;
    let mut size = std::mem::size_of::<u32>() as u32;
    let mut kind = windows::Win32::System::Registry::REG_VALUE_TYPE::default();
    let status = unsafe {
        RegQueryValueExW(
            key,
            PCWSTR(value_name.as_ptr()),
            None,
            Some(&mut kind),
            Some((&mut data as *mut u32).cast::<u8>()),
            Some(&mut size),
        )
    };
    unsafe {
        let _ = RegCloseKey(key);
    }
    status == ERROR_SUCCESS && kind == REG_DWORD && data == 0
}

#[cfg(not(windows))]
pub fn system_uses_dark_theme() -> bool {
    false
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetUserDefaultLocaleName(locale_name: *mut u16, locale_name_length: i32) -> i32;
}

pub fn windows_display_language() -> Option<String> {
    #[cfg(windows)]
    {
        let mut buffer = [0u16; 85];
        // SAFETY: `buffer` is writable for `buffer.len()` UTF-16 code units.
        let len = unsafe {
            GetUserDefaultLocaleName(buffer.as_mut_ptr(), buffer.len() as i32)
        };
        if len <= 0 {
            return None;
        }
        let count = (len as usize).saturating_sub(1).min(buffer.len());
        String::from_utf16(&buffer[..count]).ok()
    }
    #[cfg(not(windows))]
    {
        std::env::var("LANG").ok()
    }
}

fn read_theme_accent(config_dir: &Path, theme_folder: &str) -> Option<String> {
    for candidate in theme_toml_candidates(config_dir, theme_folder) {
        if let Ok(text) = std::fs::read_to_string(&candidate)
            && let Some(accent) = parse_theme_accent(&text)
        {
            return Some(accent);
        }
    }
    None
}

pub fn resolve_from_env(args: &crate::args::Args) -> ResolvedLook {
    let appdata = std::env::var_os("APPDATA")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from);
    let config_env = std::env::var_os("RUSTYFILES_CONFIG_DIR")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from);
    let config_dir = resolve_rustyfiles_config_dir(config_env.as_deref(), appdata.as_deref());

    let settings = config_dir.as_ref().and_then(|dir| {
        let text = std::fs::read_to_string(dir.join("settings.toml")).ok()?;
        parse_settings_toml(&text).ok()
    });

    let look_env = std::env::var_os("RUSTYFILES_LOOK")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from);
    let exe_path = std::env::current_exe().ok();
    let look_json = resolve_look_json_path(look_env.as_deref(), exe_path.as_deref())
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| parse_look_json(&text));

    let theme_accent = config_dir.as_deref().and_then(|dir| {
        let folder = settings.as_ref()?.theme_folder.as_deref()?;
        read_theme_accent(dir, folder)
    });

    resolve_look(
        settings.as_ref(),
        look_json.as_ref(),
        theme_accent.as_deref(),
        args.theme,
        args.lang.as_deref(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn theme_parse_accepts_known_values_and_rejects_others() {
        assert_eq!(Theme::parse("system"), Some(Theme::System));
        assert_eq!(Theme::parse("light"), Some(Theme::Light));
        assert_eq!(Theme::parse("dark"), Some(Theme::Dark));
        assert_eq!(Theme::parse("black"), Some(Theme::Black));
        assert_eq!(Theme::parse(" DARK "), Some(Theme::Dark));
        assert_eq!(Theme::parse(""), None);
        assert_eq!(Theme::parse("blue"), None);
    }

    #[test]
    fn settings_toml_reads_all_documented_top_level_keys() {
        let input = r##"
theme = "dark"
language = "es"
accent_color = "#ff8800"
backdrop = "mica"
theme_folder = "themes\\midnight"
font = "Inal Sans"
text_percent = 115
animations = true
hg_blur = 18
hg_opacity = 0.82

[nested]
theme = "light"
hg_blur = 1
"##;
        let settings = parse_settings_toml(input).expect("valid toml");
        assert_eq!(settings.theme.as_deref(), Some("dark"));
        assert_eq!(settings.language.as_deref(), Some("es"));
        assert_eq!(settings.accent_color.as_deref(), Some("#ff8800"));
        assert_eq!(settings.backdrop.as_deref(), Some("mica"));
        assert_eq!(settings.theme_folder.as_deref(), Some("themes\\midnight"));
        assert_eq!(settings.font.as_deref(), Some("Inal Sans"));
        assert_eq!(settings.text_percent, Some(115.0));
        assert_eq!(settings.animations, Some(true));
        assert_eq!(
            settings.hg.get("hg_blur").and_then(|v| v.as_integer()),
            Some(18)
        );
        assert_eq!(
            settings.hg.get("hg_opacity").and_then(|v| v.as_float()),
            Some(0.82)
        );
        assert_eq!(settings.hg.len(), 2, "nested keys must not be collected");
    }

    #[test]
    fn settings_toml_accepts_float_text_percent_and_malformed_errors() {
        let settings = parse_settings_toml("text_percent = 92.5").expect("valid toml");
        assert_eq!(settings.text_percent, Some(92.5));
        assert!(parse_settings_toml("theme = ").is_err());
    }

    #[test]
    fn look_json_requires_version_1_and_reads_documented_fields() {
        let input = r##"{
            "version": 1,
            "theme": "dark",
            "theme_setting": "black",
            "language": "es-CO",
            "accent": "#112233",
            "font": "Segoe UI",
            "text_percent": 100,
            "material": "acrylic",
            "glass": true,
            "colors": { "panel": "#111111", "text": "#ffffff" }
        }"##;
        let look = parse_look_json(input).expect("valid look.json");
        assert_eq!(look.version, 1);
        assert_eq!(look.theme.as_deref(), Some("dark"));
        assert_eq!(look.theme_setting.as_deref(), Some("black"));
        assert_eq!(look.language.as_deref(), Some("es-CO"));
        assert_eq!(look.accent.as_deref(), Some("#112233"));
        assert_eq!(look.font.as_deref(), Some("Segoe UI"));
        assert_eq!(look.text_percent, Some(100.0));
        assert_eq!(look.material.as_deref(), Some("acrylic"));
        assert_eq!(look.glass, Some(true));
        assert_eq!(
            look.colors.get("panel").and_then(|v| v.as_str()),
            Some("#111111")
        );
        assert_eq!(look.colors.len(), 2);
    }

    #[test]
    fn look_json_rejects_missing_or_other_versions_and_invalid_json() {
        assert!(parse_look_json(r#"{"theme":"dark"}"#).is_none());
        assert!(parse_look_json(r#"{"version":2,"theme":"dark"}"#).is_none());
        assert!(parse_look_json("not json").is_none());
    }

    #[test]
    fn theme_toml_reads_accent_key_and_fallbacks() {
        assert_eq!(
            parse_theme_accent("accent = \"#abcdef\"\n").as_deref(),
            Some("#abcdef")
        );
        assert_eq!(
            parse_theme_accent("accent_color = \"#010203\"\n").as_deref(),
            Some("#010203")
        );
        assert_eq!(
            parse_theme_accent("[colors]\naccent = \"#aabbcc\"\n").as_deref(),
            Some("#aabbcc")
        );
        assert_eq!(parse_theme_accent("accent = \"\"\n"), None);
        assert_eq!(parse_theme_accent("theme = \"dark\"\n"), None);
        assert_eq!(parse_theme_accent("broken = "), None);
    }

    #[test]
    fn resolve_prefers_settings_file_over_look_json_and_launch_args() {
        let settings = RustySettings {
            theme: Some("dark".into()),
            language: Some("es".into()),
            accent_color: Some("#111111".into()),
            backdrop: Some("mica".into()),
            font: Some("Settings Font".into()),
            text_percent: Some(120.0),
            animations: Some(false),
            hg: BTreeMap::from([("hg_blur".into(), toml::Value::Integer(12))]),
            ..Default::default()
        };
        let look = LookJson {
            version: 1,
            theme: Some("light".into()),
            theme_setting: Some("black".into()),
            language: Some("fr".into()),
            accent: Some("#222222".into()),
            font: Some("Look Font".into()),
            text_percent: Some(90.0),
            material: Some("acrylic".into()),
            glass: Some(true),
            colors: BTreeMap::from([("panel".into(), serde_json::Value::String("#000".into()))]),
        };
        let got = resolve_look(
            Some(&settings),
            Some(&look),
            Some("#333333"),
            Some(Theme::Black),
            Some("de"),
        );
        assert_eq!(got.theme, Theme::Dark);
        assert_eq!(got.language.as_deref(), Some("es"));
        assert_eq!(got.accent.as_deref(), Some("#111111"));
        assert_eq!(got.backdrop.as_deref(), Some("mica"));
        assert_eq!(got.font.as_deref(), Some("Settings Font"));
        assert_eq!(got.text_percent, Some(120.0));
        assert_eq!(got.animations, Some(false));
        assert_eq!(got.material.as_deref(), Some("acrylic"));
        assert_eq!(got.glass, Some(true));
        assert_eq!(got.hg.len(), 1);
        assert_eq!(got.colors.len(), 1);
    }

    #[test]
    fn resolve_falls_back_to_look_json_then_args_then_system() {
        let look = LookJson {
            version: 1,
            theme: Some("light".into()),
            language: Some("fr".into()),
            accent: Some("#222222".into()),
            font: Some("Look Font".into()),
            text_percent: Some(90.0),
            material: Some("acrylic".into()),
            glass: Some(true),
            ..Default::default()
        };
        let settings = RustySettings::default();
        let got = resolve_look(
            Some(&settings),
            Some(&look),
            Some("#333333"),
            Some(Theme::Black),
            Some("de"),
        );
        assert_eq!(got.theme, Theme::Light);
        assert_eq!(got.language.as_deref(), Some("fr"));
        assert_eq!(got.accent.as_deref(), Some("#222222"));
        assert_eq!(got.font.as_deref(), Some("Look Font"));
        assert_eq!(got.text_percent, Some(90.0));

        let got = resolve_look(None, None, Some("#333333"), Some(Theme::Dark), Some("de"));
        assert_eq!(got.theme, Theme::Dark);
        assert_eq!(got.language.as_deref(), Some("de"));
        assert_eq!(got.accent.as_deref(), Some("#333333"));

        let got = resolve_look(None, None, None, None, None);
        assert_eq!(got.theme, Theme::System);
        assert_eq!(got.language, None);
        assert_eq!(got.accent, None);
    }

    #[test]
    fn resolve_treats_empty_or_system_theme_as_follow_windows() {
        for raw in ["system", "", "  "] {
            let settings = RustySettings {
                theme: Some(raw.into()),
                ..Default::default()
            };
            let got = resolve_look(Some(&settings), None, None, Some(Theme::Dark), None);
            assert_eq!(got.theme, Theme::System, "raw={raw:?}");
        }
    }

    #[test]
    fn resolve_uses_look_theme_setting_when_theme_is_absent() {
        let look = LookJson {
            version: 1,
            theme: None,
            theme_setting: Some("black".into()),
            ..Default::default()
        };
        let got = resolve_look(None, Some(&look), None, Some(Theme::Light), None);
        assert_eq!(got.theme, Theme::Black);
    }

    #[test]
    fn resolve_ignores_invalid_file_theme_and_uses_next_layer() {
        let settings = RustySettings {
            theme: Some("bogus".into()),
            ..Default::default()
        };
        let look = LookJson {
            version: 1,
            theme: Some("light".into()),
            ..Default::default()
        };
        let got = resolve_look(Some(&settings), Some(&look), None, Some(Theme::Dark), None);
        assert_eq!(got.theme, Theme::Light);

        let got = resolve_look(Some(&settings), None, None, Some(Theme::Dark), None);
        assert_eq!(got.theme, Theme::Dark);

        let got = resolve_look(Some(&settings), None, None, None, None);
        assert_eq!(got.theme, Theme::System);
    }

    #[test]
    fn resolve_ignores_empty_accent_and_uses_theme_accent_last() {
        let settings = RustySettings {
            accent_color: Some("   ".into()),
            ..Default::default()
        };
        let look = LookJson {
            version: 1,
            accent: Some("".into()),
            ..Default::default()
        };
        let got = resolve_look(
            Some(&settings),
            Some(&look),
            Some("#445566"),
            None,
            None,
        );
        assert_eq!(got.accent.as_deref(), Some("#445566"));
    }

    #[test]
    fn rustyfiles_config_dir_prefers_env_override_then_appdata() {
        let env_dir = PathBuf::from(r"C:\custom\rustyfiles");
        let appdata = PathBuf::from(r"C:\Users\u\AppData\Roaming");
        assert_eq!(
            resolve_rustyfiles_config_dir(Some(&env_dir), Some(&appdata)),
            Some(env_dir.clone())
        );
        assert_eq!(
            resolve_rustyfiles_config_dir(None, Some(&appdata)),
            Some(appdata.join("rustyfiles"))
        );
        assert_eq!(
            resolve_rustyfiles_config_dir(Some(Path::new("")), Some(&appdata)),
            Some(appdata.join("rustyfiles"))
        );
        assert_eq!(resolve_rustyfiles_config_dir(None, None), None);
    }

    #[test]
    fn look_json_path_prefers_absolute_env_and_falls_back_two_folders_above_exe() {
        let env_path = PathBuf::from(r"C:\look\look.json");
        let exe = PathBuf::from(r"C:\root\addons\mrpicker\mrpicker.exe");
        assert_eq!(
            resolve_look_json_path(Some(&env_path), Some(&exe)),
            Some(env_path.clone())
        );
        assert_eq!(
            resolve_look_json_path(Some(Path::new(r"relative\look.json")), Some(&exe)),
            Some(PathBuf::from(r"C:\root\addons\look.json"))
        );
        assert_eq!(resolve_look_json_path(None, Some(&exe)), Some(PathBuf::from(r"C:\root\addons\look.json")));
        assert_eq!(resolve_look_json_path(None, None), None);
    }

    #[test]
    fn theme_toml_candidates_handle_absolute_relative_and_bare_names() {
        let config = Path::new(r"C:\Users\u\AppData\Roaming\rustyfiles");
        assert_eq!(
            theme_toml_candidates(config, r"C:\themes\dark"),
            vec![PathBuf::from(r"C:\themes\dark\theme.toml")]
        );
        assert_eq!(
            theme_toml_candidates(config, "themes/dark"),
            vec![config.join("themes/dark/theme.toml")]
        );
        assert_eq!(
            theme_toml_candidates(config, "dark"),
            vec![
                config.join("dark").join("theme.toml"),
                config.join("themes").join("dark").join("theme.toml"),
            ]
        );
        assert!(theme_toml_candidates(config, "   ").is_empty());
    }

    #[test]
    fn language_normalization_and_fallback() {
        assert_eq!(normalize_language("es-CO").as_deref(), Some("es"));
        assert_eq!(normalize_language("es_CO").as_deref(), Some("es"));
        assert_eq!(normalize_language("EN-us").as_deref(), Some("en"));
        assert_eq!(normalize_language("fr").as_deref(), Some("fr"));
        assert_eq!(normalize_language("  "), None);

        assert_eq!(effective_language(Some("es-CO"), Some("de-DE")), "es");
        assert_eq!(effective_language(None, Some("de-DE")), "de");
        assert_eq!(effective_language(None, None), "en");
        assert_eq!(effective_language(Some(""), Some("")), "en");
    }

    #[test]
    fn hex_colors_parse_and_reject_invalid_values() {
        assert_eq!(parse_hex_color("#ff8800"), Some(Rgb::new(255, 136, 0)));
        assert_eq!(parse_hex_color("ff8800"), Some(Rgb::new(255, 136, 0)));
        assert_eq!(parse_hex_color("  #00AAff "), Some(Rgb::new(0, 170, 255)));
        assert_eq!(parse_hex_color("#fff"), None);
        assert_eq!(parse_hex_color("#gggggg"), None);
        assert_eq!(parse_hex_color(""), None);
    }

    #[test]
    fn contrast_text_picks_black_or_white_by_luminance() {
        assert_eq!(contrast_text(Rgb::new(255, 255, 255)), Rgb::new(0, 0, 0));
        assert_eq!(contrast_text(Rgb::new(0, 0, 0)), Rgb::new(255, 255, 255));
        assert_eq!(contrast_text(Rgb::new(255, 255, 0)), Rgb::new(0, 0, 0));
        assert_eq!(contrast_text(Rgb::new(0, 0, 128)), Rgb::new(255, 255, 255));
    }

    #[test]
    fn settings_palette_follows_theme_system_fallback_and_accent() {
        let light = resolve_settings_palette(Theme::Light, true, None);
        let dark = resolve_settings_palette(Theme::Dark, false, None);
        let black = resolve_settings_palette(Theme::Black, false, None);
        assert!(light.window_bg.r > dark.window_bg.r);
        assert!(dark.window_bg.r > black.window_bg.r);
        assert!(light.text.r < light.window_bg.r);
        assert!(dark.text.r > dark.window_bg.r);

        assert_eq!(
            resolve_settings_palette(Theme::System, false, None),
            light
        );
        assert_eq!(
            resolve_settings_palette(Theme::System, true, None),
            dark
        );

        let accented = resolve_settings_palette(Theme::Light, false, Some("#ff8800"));
        assert_eq!(accented.accent, Rgb::new(255, 136, 0));
        assert_eq!(accented.accent_text, contrast_text(accented.accent));
        let invalid = resolve_settings_palette(Theme::Light, false, Some("bogus"));
        assert_eq!(invalid.accent, light.accent);
    }

    #[test]
    fn blend_color_interpolates_and_clamps() {
        let a = Rgb::new(0, 100, 200);
        let b = Rgb::new(255, 0, 100);
        assert_eq!(blend_color(a, b, 0.0), a);
        assert_eq!(blend_color(a, b, 1.0), b);
        assert_eq!(blend_color(a, b, 0.5), Rgb::new(128, 50, 150));
        assert_eq!(blend_color(a, b, -1.0), a);
        assert_eq!(blend_color(a, b, 2.0), b);
    }

    #[test]
    fn wcag_relative_luminance_and_contrast_ratio_match_known_values() {
        assert!((relative_luminance(Rgb::new(0, 0, 0)) - 0.0).abs() < 1e-9);
        assert!((relative_luminance(Rgb::new(255, 255, 255)) - 1.0).abs() < 1e-9);
        assert!((contrast_ratio(Rgb::new(0, 0, 0), Rgb::new(255, 255, 255)) - 21.0).abs() < 1e-6);
        assert!((contrast_ratio(Rgb::new(255, 255, 255), Rgb::new(0, 0, 0)) - 21.0).abs() < 1e-6);
        assert!((contrast_ratio(Rgb::new(10, 20, 30), Rgb::new(10, 20, 30)) - 1.0).abs() < 1e-9);
        assert!(contrast_ratio(Rgb::new(0, 0, 0), Rgb::new(118, 118, 118)) >= 4.5);
    }

    #[test]
    fn settings_palette_meets_wcag_non_text_and_text_contrast() {
        for (theme, dark) in [
            (Theme::Light, false),
            (Theme::Dark, true),
            (Theme::Black, true),
        ] {
            let p = resolve_settings_palette(theme, dark, None);
            for (background, label) in [
                (p.card_bg, "card_bg"),
                (p.window_bg, "window_bg"),
                (p.control_bg, "control_bg"),
            ] {
                assert!(
                    contrast_ratio(p.border, background) >= 3.0,
                    "{theme:?}: border vs {label} = {:.2}",
                    contrast_ratio(p.border, background)
                );
            }
            for (background, label) in [
                (p.card_bg, "card_bg"),
                (p.control_bg, "control_bg"),
                (p.hover_bg, "hover_bg"),
                (p.pressed_bg, "pressed_bg"),
                (p.accent_soft, "accent_soft"),
            ] {
                assert!(
                    contrast_ratio(p.text, background) >= 4.5,
                    "{theme:?}: text vs {label} = {:.2}",
                    contrast_ratio(p.text, background)
                );
            }
            for (background, label) in [
                (p.card_bg, "card_bg"),
                (p.control_bg, "control_bg"),
                (p.hover_bg, "hover_bg"),
                (p.pressed_bg, "pressed_bg"),
            ] {
                assert!(
                    contrast_ratio(p.muted_text, background) >= 4.5,
                    "{theme:?}: muted_text vs {label} = {:.2}",
                    contrast_ratio(p.muted_text, background)
                );
            }
            assert!(
                contrast_ratio(p.error, p.card_bg) >= 4.5,
                "{theme:?}: error vs card_bg"
            );
            assert!(
                contrast_ratio(p.error, p.control_bg) >= 4.5,
                "{theme:?}: error vs control_bg"
            );
            assert!(
                contrast_ratio(p.accent, p.card_bg) >= 3.0,
                "{theme:?}: accent vs card_bg"
            );
            assert!(
                contrast_ratio(p.accent_text, p.accent) >= 4.5,
                "{theme:?}: accent_text vs accent = {:.2}",
                contrast_ratio(p.accent_text, p.accent)
            );
            assert_ne!(p.card_border, p.card_bg, "{theme:?}: decorative border visible");
            assert!(
                contrast_ratio(p.card_border, p.card_bg) < 3.0,
                "{theme:?}: decorative card border stays subtle"
            );
            assert_ne!(p.disabled_border, p.border);
            assert_ne!(p.disabled_text, p.muted_text);
            assert!(
                contrast_ratio(p.disabled_border, p.control_bg) < 3.0,
                "{theme:?}: disabled border is exempt from 3:1"
            );
            assert!(
                contrast_ratio(p.disabled_border, p.control_bg) > 1.05,
                "{theme:?}: disabled border stays visible"
            );
        }
    }

    #[test]
    fn expressive_surface_tokens_follow_theme_contrast_and_accent() {
        for (theme, dark) in [
            (Theme::Light, false),
            (Theme::Dark, true),
            (Theme::Black, true),
        ] {
            let p = resolve_settings_palette(theme, dark, None);
            assert_ne!(p.surface_low, p.card_bg, "{theme:?}: low tone differs");
            assert_ne!(p.surface_high, p.card_bg, "{theme:?}: high tone differs");
            assert_ne!(p.surface_highest, p.surface_high, "{theme:?}: highest tone differs");
            for (background, label) in [
                (p.surface_low, "surface_low"),
                (p.surface_high, "surface_high"),
                (p.surface_highest, "surface_highest"),
                (p.accent_soft, "accent_soft"),
            ] {
                assert!(
                    contrast_ratio(p.text, background) >= 4.5,
                    "{theme:?}: text vs {label} = {:.2}",
                    contrast_ratio(p.text, background)
                );
                assert!(
                    contrast_ratio(p.muted_text, background) >= 4.5,
                    "{theme:?}: muted vs {label} = {:.2}",
                    contrast_ratio(p.muted_text, background)
                );
            }
            assert!(
                contrast_ratio(p.border, p.surface_high) >= 3.0,
                "{theme:?}: border vs surface_high"
            );
        }

        let base = resolve_settings_palette(Theme::Dark, true, None);
        let custom = resolve_settings_palette(Theme::Dark, true, Some("#7c5cff"));
        assert_eq!(custom.surface_low, base.surface_low);
        assert_eq!(custom.surface_high, base.surface_high);
        assert_eq!(custom.surface_highest, base.surface_highest);
        assert_eq!(custom.accent, Rgb::new(124, 92, 255));
        assert_eq!(custom.accent_text, contrast_text(custom.accent));
        assert_ne!(custom.accent_soft, base.accent_soft);
    }

    #[test]
    fn extended_palette_has_surface_states_and_accent_tint() {
        for (theme, dark) in [
            (Theme::Light, false),
            (Theme::Dark, true),
            (Theme::Black, true),
        ] {
            let p = resolve_settings_palette(theme, dark, None);
            assert_ne!(p.card_bg, p.window_bg);
            assert_ne!(p.card_border, p.border);
            assert_ne!(p.hover_bg, p.control_bg);
            assert_ne!(p.pressed_bg, p.hover_bg);
            assert_eq!(p.accent_soft, blend_color(p.card_bg, p.accent, match theme {
                Theme::Light => 0.14,
                Theme::Dark => 0.16,
                Theme::Black => 0.20,
                Theme::System => unreachable!(),
            }));
        }
        let custom = resolve_settings_palette(Theme::Dark, true, Some("#ff0088"));
        assert_eq!(custom.accent, Rgb::new(255, 0, 136));
        assert_eq!(custom.accent_text, contrast_text(custom.accent));
        assert_eq!(custom.accent_soft, blend_color(custom.card_bg, custom.accent, 0.16));
        assert_ne!(custom.accent_soft, resolve_settings_palette(Theme::Dark, true, None).accent_soft);
    }
}

//! Global hotkey parsing and registration.

use std::fmt;

pub const DEFAULT_HOTKEY: &str = "Ctrl+Alt+C";
pub const HOTKEY_ID: i32 = 1;
pub const DEFAULT_PALETTE_HOTKEY: &str = "Ctrl+Alt+P";
pub const HOTKEY_ID_PALETTE: i32 = 2;

// Win32 MOD_* / virtual-key values kept as plain integers so the parser stays
// pure and independently testable.
pub const MOD_ALT: u32 = 0x0001;
pub const MOD_CONTROL: u32 = 0x0002;
pub const MOD_SHIFT: u32 = 0x0004;
pub const MOD_WIN: u32 = 0x0008;
pub const MOD_NOREPEAT: u32 = 0x4000;

pub const ERROR_HOTKEY_ALREADY_REGISTERED: u32 = 1409;
const HRESULT_FROM_WIN32_HOTKEY_ALREADY_REGISTERED: u32 = 0x8007_0000 | 1409;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hotkey {
    pub modifiers: u32,
    pub vk: u32,
}

impl Hotkey {
    pub fn new(modifiers: u32, vk: u32) -> Self {
        Self { modifiers, vk }
    }

    /// Modifiers passed to `RegisterHotKey`: parsed modifiers plus
    /// `MOD_NOREPEAT` so holding the combination does not spam the overlay.
    pub fn win_modifiers(self) -> u32 {
        self.modifiers | MOD_NOREPEAT
    }

    /// Canonical display form (for example `Ctrl+Alt+C`).
    pub fn format(self) -> String {
        let mut parts = Vec::new();
        if self.modifiers & MOD_CONTROL != 0 {
            parts.push("Ctrl".to_string());
        }
        if self.modifiers & MOD_ALT != 0 {
            parts.push("Alt".to_string());
        }
        if self.modifiers & MOD_SHIFT != 0 {
            parts.push("Shift".to_string());
        }
        if self.modifiers & MOD_WIN != 0 {
            parts.push("Win".to_string());
        }
        parts.push(format_vk(self.vk));
        parts.join("+")
    }
}

fn format_vk(vk: u32) -> String {
    if (b'A' as u32..=b'Z' as u32).contains(&vk) {
        return char::from_u32(vk).map(|c| c.to_string()).unwrap_or_default();
    }
    if (b'0' as u32..=b'9' as u32).contains(&vk) {
        return char::from_u32(vk).map(|c| c.to_string()).unwrap_or_default();
    }
    if (0x70..=0x87).contains(&vk) {
        return format!("F{}", vk - 0x70 + 1);
    }
    match vk {
        0x20 => "Space".to_string(),
        0x09 => "Tab".to_string(),
        0x0D => "Enter".to_string(),
        0x1B => "Esc".to_string(),
        other => format!("VK_{other:02X}"),
    }
}

pub fn default_hotkey() -> Hotkey {
    Hotkey::new(MOD_CONTROL | MOD_ALT, b'C' as u32)
}

pub fn default_palette_hotkey() -> Hotkey {
    Hotkey::new(MOD_CONTROL | MOD_ALT, b'P' as u32)
}

pub fn parse_hotkey_or_default(spec: &str) -> Hotkey {
    parse_hotkey(spec).unwrap_or_else(|_| default_hotkey())
}

/// Normalizes the stored Quick Palette hotkey: an empty string means disabled,
/// valid chords are canonicalized and invalid stored values fall back to the
/// default `Ctrl+Alt+P` without breaking config load/save.
pub fn normalize_palette_hotkey(spec: &str) -> String {
    let trimmed = spec.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    parse_hotkey(trimmed)
        .map(|hotkey| hotkey.format())
        .unwrap_or_else(|_| DEFAULT_PALETTE_HOTKEY.to_string())
}

/// Runtime parse of the Quick Palette hotkey: empty means disabled (`None`),
/// any other value falls back to the default chord when invalid.
pub fn parse_palette_hotkey(spec: &str) -> Option<Hotkey> {
    let trimmed = spec.trim();
    if trimmed.is_empty() {
        return None;
    }
    Some(parse_hotkey(trimmed).unwrap_or_else(|_| default_palette_hotkey()))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyParseError {
    Empty,
    EmptyPart,
    UnknownToken,
    MissingKey,
    MultipleKeys,
}

impl fmt::Display for HotkeyParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            HotkeyParseError::Empty => "hotkey is empty",
            HotkeyParseError::EmptyPart => "hotkey has an empty component",
            HotkeyParseError::UnknownToken => "hotkey contains an unknown key or modifier",
            HotkeyParseError::MissingKey => "hotkey has no main key",
            HotkeyParseError::MultipleKeys => "hotkey has more than one main key",
        };
        f.write_str(message)
    }
}

pub fn parse_hotkey(spec: &str) -> Result<Hotkey, HotkeyParseError> {
    let trimmed = spec.trim();
    if trimmed.is_empty() {
        return Err(HotkeyParseError::Empty);
    }
    let mut modifiers = 0u32;
    let mut vk: Option<u32> = None;
    for raw in trimmed.split('+') {
        let token = raw.trim();
        if token.is_empty() {
            return Err(HotkeyParseError::EmptyPart);
        }
        let lower = token.to_ascii_lowercase();
        let modifier = match lower.as_str() {
            "ctrl" | "control" => Some(MOD_CONTROL),
            "alt" => Some(MOD_ALT),
            "shift" => Some(MOD_SHIFT),
            "win" | "windows" | "meta" => Some(MOD_WIN),
            _ => None,
        };
        if let Some(bit) = modifier {
            modifiers |= bit;
            continue;
        }
        let code = parse_key(token).ok_or(HotkeyParseError::UnknownToken)?;
        if vk.replace(code).is_some() {
            return Err(HotkeyParseError::MultipleKeys);
        }
    }
    let vk = vk.ok_or(HotkeyParseError::MissingKey)?;
    Ok(Hotkey::new(modifiers, vk))
}

// Win32 virtual-key codes used by the recorder.
pub const VK_ESCAPE: u32 = 0x1B;

pub fn is_modifier_vk(vk: u32) -> bool {
    matches!(vk, 0x10 | 0x11 | 0x12 | 0x5B | 0x5C | 0xA0..=0xA5)
}

pub fn modifier_bits(ctrl: bool, alt: bool, shift: bool, win: bool) -> u32 {
    let mut bits = 0u32;
    if ctrl {
        bits |= MOD_CONTROL;
    }
    if alt {
        bits |= MOD_ALT;
    }
    if shift {
        bits |= MOD_SHIFT;
    }
    if win {
        bits |= MOD_WIN;
    }
    bits
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChordError {
    ModifierOnly,
    MissingModifier,
    UnsupportedKey,
    ReservedKey,
}

impl fmt::Display for ChordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            ChordError::ModifierOnly => "a modifier key alone is not a hotkey",
            ChordError::MissingModifier => "hotkey needs Ctrl, Alt, Shift or Win",
            ChordError::UnsupportedKey => "that key cannot be used in a hotkey",
            ChordError::ReservedKey => "that key is reserved",
        };
        f.write_str(message)
    }
}

pub fn build_chord(modifiers: u32, vk: u32) -> Result<Hotkey, ChordError> {
    if is_modifier_vk(vk) {
        return Err(ChordError::ModifierOnly);
    }
    if vk == VK_ESCAPE {
        return Err(ChordError::ReservedKey);
    }
    let modifiers = modifiers & (MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_WIN);
    if modifiers == 0 {
        return Err(ChordError::MissingModifier);
    }
    let supported = (b'A' as u32..=b'Z' as u32).contains(&vk)
        || (b'0' as u32..=b'9' as u32).contains(&vk)
        || (0x70..=0x87).contains(&vk)
        || matches!(vk, 0x20 | 0x09 | 0x0D);
    if !supported {
        return Err(ChordError::UnsupportedKey);
    }
    Ok(Hotkey::new(modifiers, vk))
}

fn parse_key(token: &str) -> Option<u32> {
    let upper = token.to_ascii_uppercase();
    if upper.len() == 1 {
        let byte = upper.as_bytes()[0];
        if byte.is_ascii_uppercase() || byte.is_ascii_digit() {
            return Some(byte as u32);
        }
    }
    match upper.as_str() {
        "SPACE" => return Some(0x20),
        "TAB" => return Some(0x09),
        "ENTER" | "RETURN" => return Some(0x0D),
        "ESC" | "ESCAPE" => return Some(0x1B),
        _ => {}
    }
    if let Some(rest) = upper.strip_prefix('F') {
        let number: u32 = rest.parse().ok()?;
        if (1..=24).contains(&number) {
            return Some(0x70 + number - 1);
        }
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyErrorKind {
    Conflict,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HotkeyError {
    pub kind: HotkeyErrorKind,
    pub code: u32,
}

impl HotkeyError {
    pub fn from_code(code: u32) -> Self {
        Self {
            kind: classify_register_error(code),
            code,
        }
    }
}

impl fmt::Display for HotkeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            HotkeyErrorKind::Conflict => write!(
                f,
                "hotkey is already registered by another application (error {})",
                self.code
            ),
            HotkeyErrorKind::Other => {
                write!(f, "failed to register hotkey (error {})", self.code)
            }
        }
    }
}

pub fn classify_register_error(code: u32) -> HotkeyErrorKind {
    if code == ERROR_HOTKEY_ALREADY_REGISTERED
        || code == HRESULT_FROM_WIN32_HOTKEY_ALREADY_REGISTERED
    {
        HotkeyErrorKind::Conflict
    } else {
        HotkeyErrorKind::Other
    }
}

#[cfg(windows)]
mod platform {
    use super::{Hotkey, HotkeyError};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        HOT_KEY_MODIFIERS, RegisterHotKey, UnregisterHotKey,
    };

    /// Owns one registered global hotkey and unregisters it on drop.
    pub struct HotkeyRegistration {
        hwnd: HWND,
        id: i32,
        active: bool,
    }

    impl HotkeyRegistration {
        pub fn register(hwnd: HWND, id: i32, hotkey: Hotkey) -> Result<Self, HotkeyError> {
            let result = unsafe {
                RegisterHotKey(
                    hwnd,
                    id,
                    HOT_KEY_MODIFIERS(hotkey.win_modifiers()),
                    hotkey.vk,
                )
            };
            match result {
                Ok(()) => Ok(Self {
                    hwnd,
                    id,
                    active: true,
                }),
                Err(error) => Err(HotkeyError::from_code(error.code().0 as u32)),
            }
        }

        pub fn unregister(&mut self) {
            if self.active {
                unsafe {
                    let _ = UnregisterHotKey(self.hwnd, self.id);
                }
                self.active = false;
            }
        }
    }

    impl Drop for HotkeyRegistration {
        fn drop(&mut self) {
            self.unregister();
        }
    }
}

#[cfg(windows)]
pub use platform::HotkeyRegistration;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_hotkey_is_ctrl_alt_c() {
        let hotkey = parse_hotkey(DEFAULT_HOTKEY).expect("default parses");
        assert_eq!(hotkey, default_hotkey());
        assert_eq!(hotkey.modifiers, MOD_CONTROL | MOD_ALT);
        assert_eq!(hotkey.vk, b'C' as u32);
        assert_eq!(hotkey.format(), "Ctrl+Alt+C");
    }

    #[test]
    fn configured_hotkey_parses_custom_value_and_invalid_falls_back_to_default() {
        assert_eq!(
            parse_hotkey_or_default("Ctrl+Shift+H"),
            Hotkey::new(MOD_CONTROL | MOD_SHIFT, b'H' as u32)
        );
        assert_eq!(parse_hotkey_or_default("Alt+F9"), Hotkey::new(MOD_ALT, 0x70 + 8));
        assert_eq!(parse_hotkey_or_default(""), default_hotkey());
        assert_eq!(parse_hotkey_or_default("Ctrl+Alt"), default_hotkey());
        assert_eq!(parse_hotkey_or_default("no-such-key"), default_hotkey());
    }

    #[test]
    fn parser_accepts_case_whitespace_and_aliases() {
        assert_eq!(
            parse_hotkey("  ctrl + ALT + c ").unwrap(),
            Hotkey::new(MOD_CONTROL | MOD_ALT, b'C' as u32)
        );
        assert_eq!(
            parse_hotkey("control+shift+win+9").unwrap(),
            Hotkey::new(MOD_CONTROL | MOD_SHIFT | MOD_WIN, b'9' as u32)
        );
        assert_eq!(
            parse_hotkey("meta+windows+alt+f12").unwrap(),
            Hotkey::new(MOD_WIN | MOD_ALT, 0x70 + 11)
        );
        assert_eq!(
            parse_hotkey("f24").unwrap(),
            Hotkey::new(0, 0x70 + 23)
        );
        assert_eq!(
            parse_hotkey("Ctrl+Ctrl+C").unwrap(),
            Hotkey::new(MOD_CONTROL, b'C' as u32)
        );
        assert_eq!(
            parse_hotkey("Alt+Space").unwrap(),
            Hotkey::new(MOD_ALT, 0x20)
        );
    }

    #[test]
    fn parser_rejects_malformed_specs() {
        assert_eq!(parse_hotkey(""), Err(HotkeyParseError::Empty));
        assert_eq!(parse_hotkey("   "), Err(HotkeyParseError::Empty));
        assert_eq!(parse_hotkey("Ctrl+Alt+"), Err(HotkeyParseError::EmptyPart));
        assert_eq!(parse_hotkey("Ctrl++C"), Err(HotkeyParseError::EmptyPart));
        assert_eq!(parse_hotkey("Ctrl+Alt"), Err(HotkeyParseError::MissingKey));
        assert_eq!(
            parse_hotkey("Ctrl+Alt+C+B"),
            Err(HotkeyParseError::MultipleKeys)
        );
        assert_eq!(parse_hotkey("Ctrl+Alt+F25"), Err(HotkeyParseError::UnknownToken));
        assert_eq!(parse_hotkey("Ctrl+Alt+?"), Err(HotkeyParseError::UnknownToken));
        assert_eq!(parse_hotkey("Hyper+C"), Err(HotkeyParseError::UnknownToken));
    }

    #[test]
    fn registration_modifiers_add_norepeat_without_mutating_parsed_value() {
        let hotkey = default_hotkey();
        assert_eq!(hotkey.win_modifiers(), MOD_CONTROL | MOD_ALT | MOD_NOREPEAT);
        assert_eq!(hotkey.modifiers, MOD_CONTROL | MOD_ALT);
    }

    #[test]
    fn conflict_error_codes_are_classified() {
        assert_eq!(
            classify_register_error(1409),
            HotkeyErrorKind::Conflict
        );
        assert_eq!(
            classify_register_error(0x8007_0581),
            HotkeyErrorKind::Conflict
        );
        assert_eq!(classify_register_error(5), HotkeyErrorKind::Other);
        assert_eq!(classify_register_error(0), HotkeyErrorKind::Other);
        let err = HotkeyError::from_code(1409);
        assert_eq!(err.kind, HotkeyErrorKind::Conflict);
        assert!(err.to_string().contains("already registered"));
    }

    #[test]
    fn chord_builder_requires_modifier_and_supported_key() {
        assert_eq!(
            build_chord(MOD_CONTROL | MOD_ALT, b'C' as u32),
            Ok(Hotkey::new(MOD_CONTROL | MOD_ALT, b'C' as u32))
        );
        assert_eq!(
            build_chord(MOD_CONTROL, 0x70),
            Ok(Hotkey::new(MOD_CONTROL, 0x70))
        );
        assert_eq!(
            build_chord(MOD_SHIFT | MOD_WIN, b'9' as u32),
            Ok(Hotkey::new(MOD_SHIFT | MOD_WIN, b'9' as u32))
        );
        assert_eq!(
            build_chord(MOD_ALT, 0x20),
            Ok(Hotkey::new(MOD_ALT, 0x20))
        );
        assert_eq!(
            build_chord(MOD_CONTROL, 0x0D),
            Ok(Hotkey::new(MOD_CONTROL, 0x0D))
        );

        assert_eq!(
            build_chord(MOD_CONTROL, 0x11),
            Err(ChordError::ModifierOnly)
        );
        assert_eq!(build_chord(0, b'C' as u32), Err(ChordError::MissingModifier));
        assert_eq!(
            build_chord(MOD_CONTROL, 0xBF),
            Err(ChordError::UnsupportedKey)
        );
        assert_eq!(
            build_chord(MOD_CONTROL, 0x1B),
            Err(ChordError::ReservedKey)
        );
        assert_eq!(
            build_chord(MOD_CONTROL | 0x8000, b'X' as u32),
            Ok(Hotkey::new(MOD_CONTROL, b'X' as u32))
        );
    }

    #[test]
    fn chord_builder_helpers_classify_modifier_virtual_keys() {
        for vk in [0x10, 0x11, 0x12, 0x5B, 0x5C, 0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5] {
            assert!(is_modifier_vk(vk), "vk={vk:#x}");
        }
        for vk in [b'A' as u32, b'0' as u32, 0x70, 0x20, 0x1B] {
            assert!(!is_modifier_vk(vk), "vk={vk:#x}");
        }
        assert_eq!(modifier_bits(true, false, true, false), MOD_CONTROL | MOD_SHIFT);
        assert_eq!(modifier_bits(false, true, false, true), MOD_ALT | MOD_WIN);
        assert_eq!(modifier_bits(false, false, false, false), 0);
    }

    #[test]
    fn palette_hotkey_defaults_to_ctrl_alt_p_and_uses_a_separate_id() {
        assert_ne!(HOTKEY_ID_PALETTE, HOTKEY_ID);
        assert_eq!(HOTKEY_ID_PALETTE, 2);
        assert_eq!(
            parse_hotkey(DEFAULT_PALETTE_HOTKEY).unwrap(),
            default_palette_hotkey()
        );
        assert_eq!(default_palette_hotkey().format(), "Ctrl+Alt+P");
        assert_eq!(default_palette_hotkey().modifiers, MOD_CONTROL | MOD_ALT);
        assert_eq!(default_palette_hotkey().vk, b'P' as u32);
        assert_ne!(default_palette_hotkey(), default_hotkey());
    }

    #[test]
    fn palette_hotkey_normalization_handles_disabled_valid_and_invalid() {
        assert_eq!(normalize_palette_hotkey(""), "");
        assert_eq!(normalize_palette_hotkey("   "), "");
        assert_eq!(normalize_palette_hotkey(" ctrl + alt + p "), "Ctrl+Alt+P");
        assert_eq!(normalize_palette_hotkey("Ctrl+Shift+9"), "Ctrl+Shift+9");
        assert_eq!(normalize_palette_hotkey("Alt+F9"), "Alt+F9");
        assert_eq!(normalize_palette_hotkey("not-a-hotkey"), DEFAULT_PALETTE_HOTKEY);
        assert_eq!(normalize_palette_hotkey("Ctrl+Alt"), DEFAULT_PALETTE_HOTKEY);
        assert_eq!(normalize_palette_hotkey("Ctrl+Alt+C+B"), DEFAULT_PALETTE_HOTKEY);

        assert_eq!(parse_palette_hotkey(""), None);
        assert_eq!(parse_palette_hotkey("   "), None);
        assert_eq!(
            parse_palette_hotkey("ctrl+alt+p"),
            Some(default_palette_hotkey())
        );
        assert_eq!(
            parse_palette_hotkey("Ctrl+Shift+H"),
            Some(Hotkey::new(MOD_CONTROL | MOD_SHIFT, b'H' as u32))
        );
        assert_eq!(
            parse_palette_hotkey("garbage"),
            Some(default_palette_hotkey()),
            "invalid runtime values fall back to the default"
        );
    }

    #[test]
    fn built_chord_formats_and_parses_back() {
        let chord = build_chord(MOD_CONTROL | MOD_ALT, b'C' as u32).expect("valid chord");
        assert_eq!(chord.format(), "Ctrl+Alt+C");
        assert_eq!(parse_hotkey(&chord.format()), Ok(chord));
    }
}

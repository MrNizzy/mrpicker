//! Small embedded string tables (English, Spanish and Korean) with English fallback,
//! plus the language resolution rule used by the settings window and tray.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    En,
    Es,
    Ko,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LanguageChoice {
    System,
    English,
    Spanish,
    Korean,
}

pub const TRAY_PICK: &str = "tray.pick";
pub const TRAY_SETTINGS: &str = "tray.settings";
pub const TRAY_QUIT: &str = "tray.quit";
pub const TRAY_HOTKEY_CONFLICT: &str = "tray.hotkey_conflict";

pub const HOTKEY_SECTION: &str = "hotkey.section";
pub const HOTKEY_HINT: &str = "hotkey.hint";
pub const HOTKEY_RECORDING: &str = "hotkey.recording";
pub const HOTKEY_ERROR_MISSING_MODIFIER: &str = "hotkey.error.missing_modifier";
pub const HOTKEY_ERROR_UNSUPPORTED_KEY: &str = "hotkey.error.unsupported_key";
pub const HOTKEY_ERROR_RESERVED_KEY: &str = "hotkey.error.reserved_key";
pub const HOTKEY_ERROR_MODIFIER_ONLY: &str = "hotkey.error.modifier_only";
pub const HOTKEY_ERROR_CONFLICT: &str = "hotkey.error.conflict";
pub const HOTKEY_ERROR_FAILED: &str = "hotkey.error.failed";
pub const HOTKEY_ERROR_RESTORE: &str = "hotkey.error.restore";
pub const HOTKEY_CANCELLED: &str = "hotkey.cancelled";

pub const FORMAT_SECTION: &str = "format.section";
pub const FORMAT_HEX: &str = "format.hex";
pub const FORMAT_RGB: &str = "format.rgb";
pub const FORMAT_HSL: &str = "format.hsl";

pub const AUTOSTART_LABEL: &str = "autostart.label";
pub const AUTOSTART_ERROR: &str = "autostart.error";

pub const LANGUAGE_SECTION: &str = "language.section";
pub const LANGUAGE_SYSTEM: &str = "language.system";
pub const LANGUAGE_ENGLISH: &str = "language.english";
pub const LANGUAGE_SPANISH: &str = "language.spanish";
pub const LANGUAGE_KOREAN: &str = "language.korean";

pub const HISTORY_SECTION: &str = "history.section";
pub const HISTORY_CLEAR: &str = "history.clear";
pub const HISTORY_EMPTY: &str = "history.empty";
pub const HISTORY_CLEARED: &str = "history.cleared";
pub const HISTORY_SAVE_FAILED: &str = "history.save_failed";

pub const ABOUT_DESCRIPTION: &str = "about.description";
pub const ABOUT_VERSION_FORMAT: &str = "about.version_format";
pub const HEADER_SUBTITLE_FORMAT: &str = "header.subtitle_format";
pub const BEHAVIOUR_SECTION: &str = "behaviour.section";
pub const HISTORY_COPIED_FORMAT: &str = "history.copied_format";
pub const HISTORY_COPY_FAILED: &str = "history.copy_failed";

pub const STATUS_SAVED: &str = "status.saved";
pub const STATUS_SAVE_FAILED: &str = "status.save_failed";

pub const OVERLAY_HINT: &str = "overlay.hint";
pub const OVERLAY_COPIED: &str = "overlay.copied";
pub const OVERLAY_COPY_FAILED: &str = "overlay.copy_failed";

const EN_TABLE: &[(&str, &str)] = &[
    (TRAY_PICK, "Pick color"),
    (TRAY_SETTINGS, "Settings"),
    (TRAY_QUIT, "Quit"),
    (TRAY_HOTKEY_CONFLICT, "{} is already in use. Use the tray menu to pick a color, or configure another hotkey in Settings."),
    (HOTKEY_SECTION, "Hotkey"),
    (HOTKEY_HINT, "Click the field and press a new chord. Esc cancels."),
    (HOTKEY_RECORDING, "Press a chord… (Esc cancels)"),
    (HOTKEY_ERROR_MISSING_MODIFIER, "Use Ctrl, Alt, Shift or Win plus a key."),
    (HOTKEY_ERROR_UNSUPPORTED_KEY, "That key cannot be used in a hotkey."),
    (HOTKEY_ERROR_RESERVED_KEY, "That key is reserved."),
    (HOTKEY_ERROR_MODIFIER_ONLY, "Hold a modifier and press a key."),
    (HOTKEY_ERROR_CONFLICT, "That hotkey is already in use by another application."),
    (HOTKEY_ERROR_FAILED, "Could not register that hotkey (error {})."),
    (HOTKEY_ERROR_RESTORE, "Could not restore the previous hotkey."),
    (HOTKEY_CANCELLED, "Recording cancelled."),
    (FORMAT_SECTION, "Default format"),
    (FORMAT_HEX, "HEX"),
    (FORMAT_RGB, "RGB"),
    (FORMAT_HSL, "HSL"),
    (AUTOSTART_LABEL, "Start with Windows"),
    (AUTOSTART_ERROR, "Could not update autostart: {}"),
    (LANGUAGE_SECTION, "Language"),
    (LANGUAGE_SYSTEM, "System"),
    (LANGUAGE_ENGLISH, "English"),
    (LANGUAGE_SPANISH, "Español"),
    (LANGUAGE_KOREAN, "한국어"),
    (HISTORY_SECTION, "History"),
    (HISTORY_CLEAR, "Clear"),
    (HISTORY_EMPTY, "No colours yet"),
    (HISTORY_CLEARED, "History cleared"),
    (HISTORY_SAVE_FAILED, "Could not save history: {}"),
    (ABOUT_DESCRIPTION, "A fast color picker add-on for rustyfiles."),
    (ABOUT_VERSION_FORMAT, "mrpicker {} — MIT"),
    (HEADER_SUBTITLE_FORMAT, "v{} · MIT"),
    (BEHAVIOUR_SECTION, "Behaviour"),
    (HISTORY_COPIED_FORMAT, "Copied {}"),
    (HISTORY_COPY_FAILED, "Could not copy the colour"),
    (STATUS_SAVED, "Settings saved"),
    (STATUS_SAVE_FAILED, "Could not save settings: {}"),
    (OVERLAY_HINT, "Click to copy · Esc to cancel"),
    (OVERLAY_COPIED, "Copied"),
    (OVERLAY_COPY_FAILED, "Copy failed"),
];

const ES_TABLE: &[(&str, &str)] = &[
    (TRAY_PICK, "Elegir color"),
    (TRAY_SETTINGS, "Ajustes"),
    (TRAY_QUIT, "Salir"),
    (TRAY_HOTKEY_CONFLICT, "{} ya está en uso. Usa el menú de la bandeja para elegir un color o configura otro atajo en Ajustes."),
    (HOTKEY_SECTION, "Atajo"),
    (HOTKEY_HINT, "Haz clic en el campo y pulsa una nueva combinación. Esc cancela."),
    (HOTKEY_RECORDING, "Pulsa una combinación… (Esc cancela)"),
    (HOTKEY_ERROR_MISSING_MODIFIER, "Usa Ctrl, Alt, Mayús o Win más una tecla."),
    (HOTKEY_ERROR_UNSUPPORTED_KEY, "Esa tecla no se puede usar en un atajo."),
    (HOTKEY_ERROR_RESERVED_KEY, "Esa tecla está reservada."),
    (HOTKEY_ERROR_MODIFIER_ONLY, "Mantén un modificador y pulsa una tecla."),
    (HOTKEY_ERROR_CONFLICT, "Ese atajo ya lo usa otra aplicación."),
    (HOTKEY_ERROR_FAILED, "No se pudo registrar ese atajo (error {})."),
    (HOTKEY_ERROR_RESTORE, "No se pudo restaurar el atajo anterior."),
    (HOTKEY_CANCELLED, "Grabación cancelada."),
    (FORMAT_SECTION, "Formato predeterminado"),
    (FORMAT_HEX, "HEX"),
    (FORMAT_RGB, "RGB"),
    (FORMAT_HSL, "HSL"),
    (AUTOSTART_LABEL, "Iniciar con Windows"),
    (AUTOSTART_ERROR, "No se pudo actualizar el inicio automático: {}"),
    (LANGUAGE_SECTION, "Idioma"),
    (LANGUAGE_SYSTEM, "Sistema"),
    (LANGUAGE_ENGLISH, "Inglés"),
    (LANGUAGE_SPANISH, "Español"),
    (LANGUAGE_KOREAN, "한국어"),
    (HISTORY_SECTION, "Historial"),
    (HISTORY_CLEAR, "Borrar"),
    (HISTORY_EMPTY, "Aún no hay colores"),
    (HISTORY_CLEARED, "Historial borrado"),
    (HISTORY_SAVE_FAILED, "No se pudo guardar el historial: {}"),
    (ABOUT_DESCRIPTION, "Un selector de color rápido para rustyfiles."),
    (HEADER_SUBTITLE_FORMAT, "v{} · MIT"),
    (BEHAVIOUR_SECTION, "Comportamiento"),
    (HISTORY_COPIED_FORMAT, "Copiado {}"),
    (HISTORY_COPY_FAILED, "No se pudo copiar el color"),
    (STATUS_SAVED, "Ajustes guardados"),
    (STATUS_SAVE_FAILED, "No se pudieron guardar los ajustes: {}"),
    (OVERLAY_HINT, "Clic para copiar · Esc para cancelar"),
    (OVERLAY_COPIED, "Copiado"),
    (OVERLAY_COPY_FAILED, "Error al copiar"),
];

const KO_TABLE: &[(&str, &str)] = &[
    (TRAY_PICK, "색상 선택"),
    (TRAY_SETTINGS, "설정"),
    (TRAY_QUIT, "종료"),
    (TRAY_HOTKEY_CONFLICT, "{} 단축키는 이미 사용 중입니다. 트레이 메뉴에서 색상을 선택하거나 설정에서 다른 단축키를 지정하세요."),
    (HOTKEY_SECTION, "단축키"),
    (HOTKEY_HINT, "입력란을 클릭한 후 새 키 조합을 누르세요. Esc 키로 취소할 수 있습니다."),
    (HOTKEY_RECORDING, "키 조합을 누르세요… (Esc 키로 취소)"),
    (HOTKEY_ERROR_MISSING_MODIFIER, "Ctrl, Alt, Shift 또는 Win 키와 다른 키를 함께 누르세요."),
    (HOTKEY_ERROR_UNSUPPORTED_KEY, "이 키는 단축키로 사용할 수 없습니다."),
    (HOTKEY_ERROR_RESERVED_KEY, "예약된 키입니다."),
    (HOTKEY_ERROR_MODIFIER_ONLY, "보조 키를 누른 상태에서 다른 키를 누르세요."),
    (HOTKEY_ERROR_CONFLICT, "다른 앱에서 이 단축키를 사용 중입니다."),
    (HOTKEY_ERROR_FAILED, "단축키를 등록할 수 없습니다(오류 {})."),
    (HOTKEY_ERROR_RESTORE, "이전 단축키를 복원할 수 없습니다."),
    (HOTKEY_CANCELLED, "입력 취소됨."),
    (FORMAT_SECTION, "기본 형식"),
    (FORMAT_HEX, "HEX"),
    (FORMAT_RGB, "RGB"),
    (FORMAT_HSL, "HSL"),
    (AUTOSTART_LABEL, "Windows 시작 시 실행"),
    (AUTOSTART_ERROR, "자동 시작 설정을 변경할 수 없습니다: {}"),
    (LANGUAGE_SECTION, "언어"),
    (LANGUAGE_SYSTEM, "시스템"),
    (LANGUAGE_ENGLISH, "English"),
    (LANGUAGE_SPANISH, "Español"),
    (LANGUAGE_KOREAN, "한국어"),
    (HISTORY_SECTION, "기록"),
    (HISTORY_CLEAR, "지우기"),
    (HISTORY_EMPTY, "아직 색상 기록이 없습니다"),
    (HISTORY_CLEARED, "기록을 지웠습니다"),
    (HISTORY_SAVE_FAILED, "기록을 저장할 수 없습니다: {}"),
    (ABOUT_DESCRIPTION, "rustyfiles용 빠른 색상 선택 추가 기능입니다."),
    (ABOUT_VERSION_FORMAT, "mrpicker {} — MIT"),
    (HEADER_SUBTITLE_FORMAT, "v{} · MIT"),
    (BEHAVIOUR_SECTION, "동작"),
    (HISTORY_COPIED_FORMAT, "{} 복사됨"),
    (HISTORY_COPY_FAILED, "색상을 복사할 수 없습니다"),
    (STATUS_SAVED, "설정을 저장했습니다"),
    (STATUS_SAVE_FAILED, "설정을 저장할 수 없습니다: {}"),
    (OVERLAY_HINT, "클릭하여 복사 · Esc 키로 취소"),
    (OVERLAY_COPIED, "복사됨"),
    (OVERLAY_COPY_FAILED, "복사 실패"),
];

pub fn lookup(lang: Lang, key: &str) -> Option<&'static str> {
    let table = match lang {
        Lang::En => EN_TABLE,
        Lang::Es => ES_TABLE,
        Lang::Ko => KO_TABLE,
    };
    table
        .iter()
        .find(|(candidate, _)| *candidate == key)
        .map(|(_, value)| *value)
}

pub fn tr(lang: Lang, key: &'static str) -> &'static str {
    lookup(lang, key)
        .or_else(|| if lang == Lang::En { None } else { lookup(Lang::En, key) })
        .unwrap_or(key)
}

/// Substitutes the first `{}` placeholder in a translated string.
pub fn tr_fmt(lang: Lang, key: &'static str, argument: &str) -> String {
    tr(lang, key).replacen("{}", argument, 1)
}

pub fn parse_language(code: &str) -> Option<Lang> {
    let trimmed = code.trim();
    if trimmed.is_empty() {
        return None;
    }
    let base = trimmed
        .split(['-', '_'])
        .next()?
        .trim()
        .to_ascii_lowercase();
    match base.as_str() {
        "en" => Some(Lang::En),
        "es" => Some(Lang::Es),
        "ko" => Some(Lang::Ko),
        _ => None,
    }
}

fn non_empty(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|text| !text.is_empty())
}

pub fn resolve_lang(
    config_override: Option<&str>,
    look_language: Option<&str>,
    windows_language: Option<&str>,
) -> Lang {
    if let Some(code) = non_empty(config_override)
        && !code.eq_ignore_ascii_case("system")
    {
        return parse_language(code).unwrap_or(Lang::En);
    }
    if let Some(code) = non_empty(look_language) {
        return parse_language(code).unwrap_or(Lang::En);
    }
    if let Some(code) = non_empty(windows_language) {
        return parse_language(code).unwrap_or(Lang::En);
    }
    Lang::En
}

pub fn language_choice(config_language: Option<&str>) -> LanguageChoice {
    let Some(code) = non_empty(config_language) else {
        return LanguageChoice::System;
    };
    if code.eq_ignore_ascii_case("system") {
        return LanguageChoice::System;
    }
    match parse_language(code) {
        Some(Lang::Es) => LanguageChoice::Spanish,
        Some(Lang::Ko) => LanguageChoice::Korean,
        _ => LanguageChoice::English,
    }
}

pub fn language_config_value(choice: LanguageChoice) -> Option<&'static str> {
    match choice {
        LanguageChoice::System => None,
        LanguageChoice::English => Some("en"),
        LanguageChoice::Spanish => Some("es"),
        LanguageChoice::Korean => Some("ko"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_and_spanish_tables_have_translations() {
        assert_eq!(tr(Lang::En, TRAY_PICK), "Pick color");
        assert_eq!(tr(Lang::Es, TRAY_PICK), "Elegir color");
        assert_eq!(tr(Lang::En, TRAY_SETTINGS), "Settings");
        assert_eq!(tr(Lang::Es, TRAY_SETTINGS), "Ajustes");
        assert_eq!(tr(Lang::En, HOTKEY_SECTION), "Hotkey");
        assert_eq!(tr(Lang::Es, HOTKEY_SECTION), "Atajo");
        assert_eq!(tr(Lang::En, LANGUAGE_SYSTEM), "System");
        assert_eq!(tr(Lang::Es, LANGUAGE_SYSTEM), "Sistema");
    }

    #[test]
    fn history_labels_are_localized_in_both_languages() {
        assert_eq!(tr(Lang::En, HISTORY_SECTION), "History");
        assert_eq!(tr(Lang::Es, HISTORY_SECTION), "Historial");
        assert_eq!(tr(Lang::En, HISTORY_CLEAR), "Clear");
        assert_eq!(tr(Lang::Es, HISTORY_CLEAR), "Borrar");
        assert_eq!(tr(Lang::En, HISTORY_EMPTY), "No colours yet");
        assert_eq!(tr(Lang::Es, HISTORY_EMPTY), "Aún no hay colores");
        assert_eq!(tr(Lang::En, HISTORY_CLEARED), "History cleared");
        assert_eq!(tr(Lang::Es, HISTORY_CLEARED), "Historial borrado");
        assert_eq!(
            tr_fmt(Lang::En, HISTORY_SAVE_FAILED, "disk full"),
            "Could not save history: disk full"
        );
        assert_eq!(
            tr_fmt(Lang::Es, HISTORY_SAVE_FAILED, "disk full"),
            "No se pudo guardar el historial: disk full"
        );
    }

    #[test]
    fn missing_spanish_string_and_unknown_key_fall_back_to_english_or_key() {
        assert_eq!(lookup(Lang::Es, ABOUT_VERSION_FORMAT), None);
        assert_eq!(
            tr(Lang::Es, ABOUT_VERSION_FORMAT),
            "mrpicker {} — MIT"
        );
        assert_eq!(tr(Lang::Es, "no.such.key"), "no.such.key");
    }

    #[test]
    fn language_codes_normalize_and_resolve_in_precedence_order() {
        assert_eq!(parse_language("es-CO"), Some(Lang::Es));
        assert_eq!(parse_language("ES_es"), Some(Lang::Es));
        assert_eq!(parse_language("en-US"), Some(Lang::En));
        assert_eq!(parse_language("fr"), None);
        assert_eq!(parse_language(""), None);

        assert_eq!(
            resolve_lang(Some("es"), Some("en"), Some("en-US")),
            Lang::Es
        );
        assert_eq!(
            resolve_lang(None, Some("es-CO"), Some("en-US")),
            Lang::Es
        );
        assert_eq!(resolve_lang(None, None, Some("es-MX")), Lang::Es);
        assert_eq!(resolve_lang(None, None, None), Lang::En);
        assert_eq!(resolve_lang(Some("system"), None, Some("es-ES")), Lang::Es);
        assert_eq!(resolve_lang(Some("en"), Some("es"), Some("es")), Lang::En);
        assert_eq!(resolve_lang(Some("fr"), Some("es"), Some("es")), Lang::En);
        assert_eq!(resolve_lang(None, Some("fr"), Some("es")), Lang::En);
    }

    #[test]
    fn translations_fill_placeholders_with_fallback_strings() {
        assert_eq!(
            tr_fmt(Lang::En, ABOUT_VERSION_FORMAT, "0.1.0"),
            "mrpicker 0.1.0 — MIT"
        );
        assert_eq!(
            tr_fmt(Lang::Es, ABOUT_VERSION_FORMAT, "0.1.0"),
            "mrpicker 0.1.0 — MIT"
        );
        assert_eq!(
            tr_fmt(Lang::Es, STATUS_SAVE_FAILED, "disk full"),
            "No se pudieron guardar los ajustes: disk full"
        );
    }

    #[test]
    fn overlay_strings_have_english_and_spanish_entries_and_fallback() {
        assert_eq!(tr(Lang::En, OVERLAY_HINT), "Click to copy · Esc to cancel");
        assert_eq!(tr(Lang::Es, OVERLAY_HINT), "Clic para copiar · Esc para cancelar");
        assert_eq!(tr(Lang::En, OVERLAY_COPIED), "Copied");
        assert_eq!(tr(Lang::Es, OVERLAY_COPIED), "Copiado");
        assert_eq!(tr(Lang::En, OVERLAY_COPY_FAILED), "Copy failed");
        assert_eq!(tr(Lang::Es, OVERLAY_COPY_FAILED), "Error al copiar");
        for key in [OVERLAY_HINT, OVERLAY_COPIED, OVERLAY_COPY_FAILED] {
            assert!(lookup(Lang::En, key).is_some());
            assert!(lookup(Lang::Es, key).is_some());
        }
        assert_eq!(tr(Lang::Es, "overlay.missing"), "overlay.missing");
        assert_eq!(tr(Lang::En, "overlay.missing"), "overlay.missing");
    }

    #[test]
    fn new_settings_labels_have_english_spanish_and_fallback() {
        assert_eq!(tr_fmt(Lang::En, HEADER_SUBTITLE_FORMAT, "0.1.0"), "v0.1.0 · MIT");
        assert_eq!(tr_fmt(Lang::Es, HEADER_SUBTITLE_FORMAT, "0.1.0"), "v0.1.0 · MIT");
        assert_eq!(tr(Lang::En, BEHAVIOUR_SECTION), "Behaviour");
        assert_eq!(tr(Lang::Es, BEHAVIOUR_SECTION), "Comportamiento");
        assert_eq!(tr_fmt(Lang::En, HISTORY_COPIED_FORMAT, "#ff8800"), "Copied #ff8800");
        assert_eq!(tr_fmt(Lang::Es, HISTORY_COPIED_FORMAT, "#ff8800"), "Copiado #ff8800");
        assert_eq!(tr(Lang::En, HISTORY_COPY_FAILED), "Could not copy the colour");
        assert_eq!(tr(Lang::Es, HISTORY_COPY_FAILED), "No se pudo copiar el color");
        for key in [
            HEADER_SUBTITLE_FORMAT,
            BEHAVIOUR_SECTION,
            HISTORY_COPIED_FORMAT,
            HISTORY_COPY_FAILED,
        ] {
            assert!(lookup(Lang::En, key).is_some());
            assert!(lookup(Lang::Es, key).is_some());
        }
        assert_eq!(tr(Lang::Es, "settings.missing"), "settings.missing");
    }

    #[test]
    fn settings_language_choice_maps_to_config_values() {
        assert_eq!(language_choice(None), LanguageChoice::System);
        assert_eq!(language_choice(Some("")), LanguageChoice::System);
        assert_eq!(language_choice(Some("system")), LanguageChoice::System);
        assert_eq!(language_choice(Some("en-US")), LanguageChoice::English);
        assert_eq!(language_choice(Some("es-CO")), LanguageChoice::Spanish);
        assert_eq!(language_config_value(LanguageChoice::System), None);
        assert_eq!(language_config_value(LanguageChoice::English), Some("en"));
        assert_eq!(language_config_value(LanguageChoice::Spanish), Some("es"));
    }

    #[test]
    fn korean_table_covers_every_english_key_and_preserves_arguments() {
        assert_eq!(EN_TABLE.len(), KO_TABLE.len());
        for (key, english) in EN_TABLE {
            let translated = lookup(Lang::Ko, key).expect(key);
            assert!(!translated.is_empty());
            assert_eq!(english.matches("{}").count(), translated.matches("{}").count(), "{key}");
        }
        assert_eq!(parse_language("ko-KR"), Some(Lang::Ko));
        assert_eq!(resolve_lang(None, Some("ko-KR"), Some("en")), Lang::Ko);
        assert_eq!(resolve_lang(None, None, Some("ko-KR")), Lang::Ko);
        assert_eq!(language_choice(Some("ko-KR")), LanguageChoice::Korean);
        assert_eq!(language_config_value(LanguageChoice::Korean), Some("ko"));
        assert_eq!(tr(Lang::Ko, TRAY_SETTINGS), "설정");
    }

}

//! Small embedded string tables (English + Spanish) with English fallback,
//! plus the language resolution rule used by the settings window and tray.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    En,
    Es,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LanguageChoice {
    System,
    English,
    Spanish,
}

pub const TRAY_PICK: &str = "tray.pick";
pub const TRAY_SETTINGS: &str = "tray.settings";
pub const TRAY_QUICK_PALETTE: &str = "tray.quick_palette";
pub const TRAY_QUIT: &str = "tray.quit";
pub const TRAY_HOTKEY_CONFLICT: &str = "tray.hotkey_conflict";
pub const TRAY_PALETTE_HOTKEY_CONFLICT: &str = "tray.palette_hotkey_conflict";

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
pub const HOTKEY_ERROR_PICK_CONFLICT: &str = "hotkey.error.pick_conflict";
pub const HOTKEY_CANCELLED: &str = "hotkey.cancelled";
pub const PALETTE_HOTKEY_LABEL: &str = "palette_hotkey.label";
pub const PALETTE_HOTKEY_HINT: &str = "palette_hotkey.hint";
pub const PALETTE_HOTKEY_DISABLE: &str = "palette_hotkey.disable";
pub const PALETTE_HOTKEY_DISABLED: &str = "palette_hotkey.disabled";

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

pub const HISTORY_SECTION: &str = "history.section";
pub const HISTORY_CLEAR: &str = "history.clear";
pub const HISTORY_CLEAR_CONFIRM: &str = "history.clear_confirm";
pub const HISTORY_EMPTY: &str = "history.empty";
pub const HISTORY_EMPTY_ACTION_FORMAT: &str = "history.empty_action_format";
pub const HISTORY_COPY_HINT: &str = "history.copy_hint";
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
pub const OVERLAY_PALETTE_NAME_FORMAT: &str = "overlay.palette.name_format";
pub const OVERLAY_PALETTE_COLOR_FORMAT: &str = "overlay.palette.color_format";
pub const OVERLAY_PALETTE_TARGET_FORMAT: &str = "overlay.palette.target_format";
pub const OVERLAY_PALETTE_TARGET_COLOR_FORMAT: &str = "overlay.palette.target_color_format";
pub const OVERLAY_PALETTE_SWITCH_HINT: &str = "overlay.palette.switch_hint";
pub const OVERLAY_COPIED_VALUE_FORMAT: &str = "overlay.copied_value_format";
pub const OVERLAY_SAVE_ADDED_FORMAT: &str = "overlay.save_added_format";
pub const OVERLAY_SAVE_ALREADY_FORMAT: &str = "overlay.save_already_format";
pub const OVERLAY_SAVE_FULL_FORMAT: &str = "overlay.save_full_format";
pub const OVERLAY_SAVE_FAILED: &str = "overlay.save_failed";

pub const QUICK_PALETTE_TITLE_FORMAT: &str = "quick_palette.title_format";
pub const QUICK_PALETTE_TITLE_COLOR_FORMAT: &str = "quick_palette.title_color_format";
pub const QUICK_PALETTE_EMPTY: &str = "quick_palette.empty";
pub const QUICK_PALETTE_HINT: &str = "quick_palette.hint";
pub const QUICK_PALETTE_COPY_FAILED: &str = "quick_palette.copy_failed";

pub const SETTINGS_TAB_GENERAL: &str = "settings.tab.general";
pub const SETTINGS_TAB_PALETTES: &str = "settings.tab.palettes";
pub const PALETTES_EMPTY: &str = "palettes.empty";
pub const PALETTES_NEW: &str = "palettes.new";
pub const PALETTES_RENAME: &str = "palettes.rename";
pub const PALETTES_DELETE: &str = "palettes.delete";
pub const PALETTES_DELETE_CONFIRM: &str = "palettes.delete_confirm";
pub const PALETTES_TARGET: &str = "palettes.target";
pub const PALETTES_SAVE: &str = "palettes.save";
pub const PALETTES_CANCEL: &str = "palettes.cancel";
pub const PALETTES_INFO_TARGET_FORMAT: &str = "palettes.info_target_format";
pub const PALETTES_NO_SELECTION: &str = "palettes.no_selection";
pub const PALETTES_COLORS_SECTION: &str = "palettes.colors_section";
pub const PALETTES_COLORS_TITLE_TARGET_FORMAT: &str = "palettes.colors_title_target_format";
pub const PALETTES_TARGET_HINT: &str = "palettes.target_hint";
pub const PALETTES_COLORS_EMPTY: &str = "palettes.colors_empty";
pub const PALETTES_ADD_COLOR: &str = "palettes.add_color";
pub const PALETTES_APPLY_COLOR: &str = "palettes.apply_color";
pub const PALETTES_REMOVE_COLOR: &str = "palettes.remove_color";
pub const PALETTES_MOVE_LEFT: &str = "palettes.move_left";
pub const PALETTES_MOVE_RIGHT: &str = "palettes.move_right";
pub const PALETTES_HEX_HINT: &str = "palettes.hex_hint";
pub const PALETTES_COPY_HINT: &str = "palettes.copy_hint";
pub const PALETTES_PAGE_FORMAT: &str = "palettes.page_format";
pub const PALETTES_NAME_PLACEHOLDER: &str = "palettes.name_placeholder";
pub const PALETTES_HEX_PLACEHOLDER: &str = "palettes.hex_placeholder";
pub const PALETTES_NEW_NAME_FORMAT: &str = "palettes.new_name_format";
pub const PALETTES_STATUS_SAVED: &str = "palettes.status.saved";
pub const PALETTES_STATUS_CREATED: &str = "palettes.status.created";
pub const PALETTES_STATUS_DELETED: &str = "palettes.status.deleted";
pub const PALETTES_STATUS_RENAMED: &str = "palettes.status.renamed";
pub const PALETTES_STATUS_TARGET: &str = "palettes.status.target";
pub const PALETTES_STATUS_COLOR_ADDED: &str = "palettes.status.color_added";
pub const PALETTES_STATUS_COLOR_UPDATED: &str = "palettes.status.color_updated";
pub const PALETTES_STATUS_COLOR_REMOVED: &str = "palettes.status.color_removed";
pub const PALETTES_STATUS_COLOR_MOVED: &str = "palettes.status.color_moved";
pub const PALETTES_SAVE_FAILED: &str = "palettes.save_failed";
pub const PALETTES_ERROR_NOT_FOUND: &str = "palettes.error.not_found";
pub const PALETTES_ERROR_NAME_EMPTY: &str = "palettes.error.name_empty";
pub const PALETTES_ERROR_NAME_TOO_LONG: &str = "palettes.error.name_too_long";
pub const PALETTES_ERROR_TOO_MANY_PALETTES: &str = "palettes.error.too_many_palettes";
pub const PALETTES_ERROR_TOO_MANY_COLORS: &str = "palettes.error.too_many_colors";
pub const PALETTES_ERROR_INVALID_COLOR: &str = "palettes.error.invalid_color";
pub const PALETTES_ERROR_DUPLICATE_COLOR: &str = "palettes.error.duplicate_color";
pub const PALETTES_ERROR_OUT_OF_RANGE: &str = "palettes.error.out_of_range";
pub const PALETTES_ERROR_LAST_PALETTE: &str = "palettes.error.last_palette";

const EN_TABLE: &[(&str, &str)] = &[
    (TRAY_PICK, "Pick color"),
    (TRAY_SETTINGS, "Settings"),
    (TRAY_QUICK_PALETTE, "Quick palette"),
    (TRAY_QUIT, "Quit"),
    (TRAY_HOTKEY_CONFLICT, "{} is already in use. Use the tray menu to pick a color, or configure another hotkey in Settings."),
    (TRAY_PALETTE_HOTKEY_CONFLICT, "Quick palette hotkey {} is already in use. Change or disable it in Settings; the pick hotkey still works."),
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
    (HOTKEY_ERROR_PICK_CONFLICT, "That hotkey is already used by the pick hotkey."),
    (HOTKEY_CANCELLED, "Recording cancelled."),
    (PALETTE_HOTKEY_LABEL, "Quick palette hotkey"),
    (PALETTE_HOTKEY_HINT, "Opens the Quick Palette panel. Click the field and press a new chord. Esc cancels."),
    (PALETTE_HOTKEY_DISABLE, "Disable"),
    (PALETTE_HOTKEY_DISABLED, "Disabled"),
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
    (HISTORY_SECTION, "History"),
    (HISTORY_CLEAR, "Clear"),
    (HISTORY_CLEAR_CONFIRM, "Confirm clear?"),
    (HISTORY_EMPTY_ACTION_FORMAT, "No colours yet — press {} to pick one."),
    (HISTORY_COPY_HINT, "Click a colour to copy it."),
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
    (OVERLAY_PALETTE_NAME_FORMAT, "Palette: {}"),
    (OVERLAY_PALETTE_COLOR_FORMAT, "Palette: {} · {}"),
    (OVERLAY_PALETTE_TARGET_FORMAT, "Saving to: {}"),
    (OVERLAY_PALETTE_TARGET_COLOR_FORMAT, "Saving to: {} · {}"),
    (OVERLAY_PALETTE_SWITCH_HINT, "Switch palette: ←/→ or wheel"),
    (OVERLAY_COPIED_VALUE_FORMAT, "Copied {}"),
    (OVERLAY_SAVE_ADDED_FORMAT, "Saved to {}"),
    (OVERLAY_SAVE_ALREADY_FORMAT, "Already in {}"),
    (OVERLAY_SAVE_FULL_FORMAT, "{} is full"),
    (OVERLAY_SAVE_FAILED, "Could not save palette"),
    (QUICK_PALETTE_TITLE_FORMAT, "Target palette: {}"),
    (QUICK_PALETTE_TITLE_COLOR_FORMAT, "Target palette: {} · {}"),
    (QUICK_PALETTE_EMPTY, "This palette has no colours yet"),
    (QUICK_PALETTE_HINT, "1–9/0 copy · arrows + Enter · Tab/wheel palette · Esc close"),
    (QUICK_PALETTE_COPY_FAILED, "Could not copy the colour"),
    (SETTINGS_TAB_GENERAL, "General"),
    (SETTINGS_TAB_PALETTES, "Palettes"),
    (PALETTES_EMPTY, "No palettes yet — create one with + New."),
    (PALETTES_TARGET_HINT, "The target palette receives every new pick."),
    (PALETTES_NEW, "+ New"),
    (PALETTES_RENAME, "Rename"),
    (PALETTES_DELETE, "Delete"),
    (PALETTES_DELETE_CONFIRM, "Confirm delete?"),
    (PALETTES_TARGET, "Target"),
    (PALETTES_SAVE, "Save"),
    (PALETTES_CANCEL, "Cancel"),
    (PALETTES_INFO_TARGET_FORMAT, "{} · target · {} colours"),
    (PALETTES_NO_SELECTION, "Select a palette to edit its colours."),
    (PALETTES_COLORS_SECTION, "Colours"),
    (PALETTES_COLORS_TITLE_TARGET_FORMAT, "Colours — {} (target)"),
    (PALETTES_COLORS_EMPTY, "No colours yet — type a HEX value below."),
    (PALETTES_ADD_COLOR, "Add colour"),
    (PALETTES_APPLY_COLOR, "Apply"),
    (PALETTES_REMOVE_COLOR, "Remove"),
    (PALETTES_MOVE_LEFT, "Move left"),
    (PALETTES_MOVE_RIGHT, "Move right"),
    (PALETTES_HEX_HINT, "Select a colour to edit, remove or move it. Type a HEX value and press Add colour."),
    (PALETTES_COPY_HINT, "Enter or double-click: copy colour"),
    (PALETTES_PAGE_FORMAT, "Page {}/{}"),
    (PALETTES_NAME_PLACEHOLDER, "Palette name"),
    (PALETTES_HEX_PLACEHOLDER, "#rrggbb"),
    (PALETTES_NEW_NAME_FORMAT, "Palette {}"),
    (PALETTES_STATUS_SAVED, "Saved"),
    (PALETTES_STATUS_CREATED, "Palette created"),
    (PALETTES_STATUS_DELETED, "Palette deleted"),
    (PALETTES_STATUS_RENAMED, "Palette renamed"),
    (PALETTES_STATUS_TARGET, "Target palette set"),
    (PALETTES_STATUS_COLOR_ADDED, "Colour added"),
    (PALETTES_STATUS_COLOR_UPDATED, "Colour updated"),
    (PALETTES_STATUS_COLOR_REMOVED, "Colour removed"),
    (PALETTES_STATUS_COLOR_MOVED, "Colour moved"),
    (PALETTES_SAVE_FAILED, "Could not save palettes: {}"),
    (PALETTES_ERROR_NOT_FOUND, "Palette not found."),
    (PALETTES_ERROR_NAME_EMPTY, "Enter a palette name."),
    (PALETTES_ERROR_NAME_TOO_LONG, "Palette name is too long (max 32 characters)."),
    (PALETTES_ERROR_TOO_MANY_PALETTES, "You can have at most 20 palettes."),
    (PALETTES_ERROR_TOO_MANY_COLORS, "This palette already has 64 colours."),
    (PALETTES_ERROR_INVALID_COLOR, "Enter a valid HEX colour like #1a2b3c."),
    (PALETTES_ERROR_DUPLICATE_COLOR, "That colour is already in this palette."),
    (PALETTES_ERROR_OUT_OF_RANGE, "That item no longer exists."),
    (PALETTES_ERROR_LAST_PALETTE, "At least one palette must remain."),
];

const ES_TABLE: &[(&str, &str)] = &[
    (TRAY_PICK, "Elegir color"),
    (TRAY_SETTINGS, "Ajustes"),
    (TRAY_QUICK_PALETTE, "Paleta rápida"),
    (TRAY_QUIT, "Salir"),
    (TRAY_HOTKEY_CONFLICT, "{} ya está en uso. Usa el menú de la bandeja para elegir un color o configura otro atajo en Ajustes."),
    (TRAY_PALETTE_HOTKEY_CONFLICT, "El atajo de paleta rápida {} ya está en uso. Cámbialo o desactívalo en Ajustes; el atajo de captura sigue funcionando."),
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
    (HOTKEY_ERROR_PICK_CONFLICT, "Ese atajo ya lo usa el atajo de captura."),
    (HOTKEY_CANCELLED, "Grabación cancelada."),
    (PALETTE_HOTKEY_LABEL, "Atajo de paleta rápida"),
    (PALETTE_HOTKEY_HINT, "Abre el panel de paleta rápida. Haz clic en el campo y pulsa una nueva combinación. Esc cancela."),
    (PALETTE_HOTKEY_DISABLE, "Desactivar"),
    (PALETTE_HOTKEY_DISABLED, "Desactivado"),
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
    (HISTORY_SECTION, "Historial"),
    (HISTORY_CLEAR, "Borrar"),
    (HISTORY_CLEAR_CONFIRM, "¿Confirmar borrado?"),
    (HISTORY_EMPTY_ACTION_FORMAT, "Aún no hay colores: pulsa {} para elegir uno."),
    (HISTORY_COPY_HINT, "Haz clic en un color para copiarlo."),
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
    (OVERLAY_PALETTE_NAME_FORMAT, "Paleta: {}"),
    (OVERLAY_PALETTE_COLOR_FORMAT, "Paleta: {} · {}"),
    (OVERLAY_PALETTE_TARGET_FORMAT, "Guardando en: {}"),
    (OVERLAY_PALETTE_TARGET_COLOR_FORMAT, "Guardando en: {} · {}"),
    (OVERLAY_PALETTE_SWITCH_HINT, "Cambiar paleta: ←/→ o rueda"),
    (OVERLAY_COPIED_VALUE_FORMAT, "Copiado {}"),
    (OVERLAY_SAVE_ADDED_FORMAT, "Guardado en {}"),
    (OVERLAY_SAVE_ALREADY_FORMAT, "Ya está en {}"),
    (OVERLAY_SAVE_FULL_FORMAT, "{} está llena"),
    (OVERLAY_SAVE_FAILED, "No se pudo guardar la paleta"),
    (QUICK_PALETTE_TITLE_FORMAT, "Paleta destino: {}"),
    (QUICK_PALETTE_TITLE_COLOR_FORMAT, "Paleta destino: {} · {}"),
    (QUICK_PALETTE_EMPTY, "Esta paleta aún no tiene colores"),
    (QUICK_PALETTE_HINT, "1–9/0 copiar · flechas + Intro · Tab/rueda paleta · Esc cerrar"),
    (QUICK_PALETTE_COPY_FAILED, "No se pudo copiar el color"),
    (SETTINGS_TAB_GENERAL, "General"),
    (SETTINGS_TAB_PALETTES, "Paletas"),
    (PALETTES_EMPTY, "Aún no hay paletas: crea una con + Nueva."),
    (PALETTES_TARGET_HINT, "La paleta destino recibe cada nueva captura."),
    (PALETTES_NEW, "+ Nueva"),
    (PALETTES_RENAME, "Renombrar"),
    (PALETTES_DELETE, "Eliminar"),
    (PALETTES_DELETE_CONFIRM, "¿Confirmar eliminación?"),
    (PALETTES_TARGET, "Destino"),
    (PALETTES_SAVE, "Guardar"),
    (PALETTES_CANCEL, "Cancelar"),
    (PALETTES_INFO_TARGET_FORMAT, "{} · destino · {} colores"),
    (PALETTES_NO_SELECTION, "Selecciona una paleta para editar sus colores."),
    (PALETTES_COLORS_SECTION, "Colores"),
    (PALETTES_COLORS_TITLE_TARGET_FORMAT, "Colores — {} (destino)"),
    (PALETTES_COLORS_EMPTY, "Aún no hay colores: escribe un valor HEX abajo."),
    (PALETTES_ADD_COLOR, "Añadir color"),
    (PALETTES_APPLY_COLOR, "Aplicar"),
    (PALETTES_REMOVE_COLOR, "Quitar"),
    (PALETTES_MOVE_LEFT, "Mover izq."),
    (PALETTES_MOVE_RIGHT, "Mover der."),
    (PALETTES_HEX_HINT, "Selecciona un color para editarlo, quitarlo o moverlo. Escribe un valor HEX y pulsa Añadir color."),
    (PALETTES_COPY_HINT, "Intro o doble clic: copiar color"),
    (PALETTES_PAGE_FORMAT, "Página {}/{}"),
    (PALETTES_NAME_PLACEHOLDER, "Nombre de paleta"),
    (PALETTES_HEX_PLACEHOLDER, "#rrggbb"),
    (PALETTES_NEW_NAME_FORMAT, "Paleta {}"),
    (PALETTES_STATUS_SAVED, "Guardado"),
    (PALETTES_STATUS_CREATED, "Paleta creada"),
    (PALETTES_STATUS_DELETED, "Paleta eliminada"),
    (PALETTES_STATUS_RENAMED, "Paleta renombrada"),
    (PALETTES_STATUS_TARGET, "Paleta destino establecida"),
    (PALETTES_STATUS_COLOR_ADDED, "Color añadido"),
    (PALETTES_STATUS_COLOR_UPDATED, "Color actualizado"),
    (PALETTES_STATUS_COLOR_REMOVED, "Color quitado"),
    (PALETTES_STATUS_COLOR_MOVED, "Color movido"),
    (PALETTES_SAVE_FAILED, "No se pudieron guardar las paletas: {}"),
    (PALETTES_ERROR_NOT_FOUND, "No se encontró la paleta."),
    (PALETTES_ERROR_NAME_EMPTY, "Escribe un nombre de paleta."),
    (PALETTES_ERROR_NAME_TOO_LONG, "El nombre de paleta es demasiado largo (máx. 32 caracteres)."),
    (PALETTES_ERROR_TOO_MANY_PALETTES, "Puedes tener como máximo 20 paletas."),
    (PALETTES_ERROR_TOO_MANY_COLORS, "Esta paleta ya tiene 64 colores."),
    (PALETTES_ERROR_INVALID_COLOR, "Escribe un color HEX válido como #1a2b3c."),
    (PALETTES_ERROR_DUPLICATE_COLOR, "Ese color ya está en esta paleta."),
    (PALETTES_ERROR_OUT_OF_RANGE, "Ese elemento ya no existe."),
    (PALETTES_ERROR_LAST_PALETTE, "Debe quedar al menos una paleta."),
];

pub fn lookup(lang: Lang, key: &str) -> Option<&'static str> {
    let table = match lang {
        Lang::En => EN_TABLE,
        Lang::Es => ES_TABLE,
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

/// Substitutes the first two `{}` placeholders in a translated string in order.
pub fn tr_fmt2(lang: Lang, key: &'static str, first: &str, second: &str) -> String {
    tr(lang, key).replacen("{}", first, 1).replacen("{}", second, 1)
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
        _ => LanguageChoice::English,
    }
}

pub fn language_config_value(choice: LanguageChoice) -> Option<&'static str> {
    match choice {
        LanguageChoice::System => None,
        LanguageChoice::English => Some("en"),
        LanguageChoice::Spanish => Some("es"),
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
    fn overlay_palette_strings_are_localized_and_fallback_works() {
        assert_eq!(
            tr_fmt(Lang::En, OVERLAY_PALETTE_NAME_FORMAT, "Material"),
            "Palette: Material"
        );
        assert_eq!(
            tr_fmt(Lang::Es, OVERLAY_PALETTE_NAME_FORMAT, "Material"),
            "Paleta: Material"
        );
        assert_eq!(tr(Lang::En, OVERLAY_PALETTE_SWITCH_HINT), "Switch palette: ←/→ or wheel");
        assert_eq!(tr(Lang::Es, OVERLAY_PALETTE_SWITCH_HINT), "Cambiar paleta: ←/→ o rueda");
        assert_eq!(
            tr_fmt(Lang::En, OVERLAY_PALETTE_TARGET_FORMAT, "Material"),
            "Saving to: Material"
        );
        assert_eq!(
            tr_fmt(Lang::Es, OVERLAY_PALETTE_TARGET_FORMAT, "Material"),
            "Guardando en: Material"
        );
        assert_eq!(
            tr_fmt2(Lang::En, OVERLAY_PALETTE_TARGET_COLOR_FORMAT, "Material", "#4caf50"),
            "Saving to: Material · #4caf50"
        );
        assert_eq!(
            tr_fmt2(Lang::Es, OVERLAY_PALETTE_TARGET_COLOR_FORMAT, "Material", "#4caf50"),
            "Guardando en: Material · #4caf50"
        );
        assert_eq!(
            tr_fmt(Lang::En, OVERLAY_COPIED_VALUE_FORMAT, "#ff6a1a"),
            "Copied #ff6a1a"
        );
        assert_eq!(
            tr_fmt(Lang::Es, OVERLAY_COPIED_VALUE_FORMAT, "#ff6a1a"),
            "Copiado #ff6a1a"
        );
        assert_eq!(
            tr_fmt(Lang::En, OVERLAY_SAVE_ADDED_FORMAT, "Material"),
            "Saved to Material"
        );
        assert_eq!(
            tr_fmt(Lang::Es, OVERLAY_SAVE_ADDED_FORMAT, "Material"),
            "Guardado en Material"
        );
        assert_eq!(
            tr_fmt(Lang::En, OVERLAY_SAVE_ALREADY_FORMAT, "Material"),
            "Already in Material"
        );
        assert_eq!(
            tr_fmt(Lang::Es, OVERLAY_SAVE_ALREADY_FORMAT, "Material"),
            "Ya está en Material"
        );
        assert_eq!(
            tr_fmt(Lang::En, OVERLAY_SAVE_FULL_FORMAT, "Default"),
            "Default is full"
        );
        assert_eq!(
            tr_fmt(Lang::Es, OVERLAY_SAVE_FULL_FORMAT, "Default"),
            "Default está llena"
        );
        assert_eq!(
            tr(Lang::En, OVERLAY_SAVE_FAILED),
            "Could not save palette"
        );
        assert_eq!(
            tr(Lang::Es, OVERLAY_SAVE_FAILED),
            "No se pudo guardar la paleta"
        );
        assert!(lookup(Lang::En, "overlay.save_hint_format").is_none());
        assert!(lookup(Lang::Es, "overlay.save_hint_format").is_none());
        for key in [
            OVERLAY_PALETTE_NAME_FORMAT,
            OVERLAY_PALETTE_TARGET_FORMAT,
            OVERLAY_PALETTE_TARGET_COLOR_FORMAT,
            OVERLAY_PALETTE_SWITCH_HINT,
            OVERLAY_COPIED_VALUE_FORMAT,
            OVERLAY_SAVE_ADDED_FORMAT,
            OVERLAY_SAVE_ALREADY_FORMAT,
            OVERLAY_SAVE_FULL_FORMAT,
            OVERLAY_SAVE_FAILED,
        ] {
            assert!(lookup(Lang::En, key).is_some(), "missing EN for {key}");
            assert!(lookup(Lang::Es, key).is_some(), "missing ES for {key}");
        }
        assert_eq!(tr(Lang::Es, "overlay.palette.missing"), "overlay.palette.missing");
    }

    #[test]
    fn palette_ui_strings_are_localized_and_fallback_works() {
        assert_eq!(tr(Lang::En, SETTINGS_TAB_GENERAL), "General");
        assert_eq!(tr(Lang::Es, SETTINGS_TAB_GENERAL), "General");
        assert_eq!(tr(Lang::En, SETTINGS_TAB_PALETTES), "Palettes");
        assert_eq!(tr(Lang::Es, SETTINGS_TAB_PALETTES), "Paletas");
        assert_eq!(tr(Lang::En, PALETTES_EMPTY), "No palettes yet — create one with + New.");
        assert_eq!(tr(Lang::Es, PALETTES_EMPTY), "Aún no hay paletas: crea una con + Nueva.");
        assert_eq!(tr(Lang::En, PALETTES_NEW), "+ New");
        assert_eq!(tr(Lang::Es, PALETTES_NEW), "+ Nueva");
        assert_eq!(tr(Lang::En, PALETTES_RENAME), "Rename");
        assert_eq!(tr(Lang::Es, PALETTES_RENAME), "Renombrar");
        assert_eq!(tr(Lang::En, PALETTES_DELETE), "Delete");
        assert_eq!(tr(Lang::Es, PALETTES_DELETE), "Eliminar");
        assert_eq!(tr(Lang::En, PALETTES_TARGET), "Target");
        assert_eq!(tr(Lang::Es, PALETTES_TARGET), "Destino");
        assert_eq!(tr(Lang::En, PALETTES_ADD_COLOR), "Add colour");
        assert_eq!(tr(Lang::Es, PALETTES_ADD_COLOR), "Añadir color");
        assert_eq!(tr(Lang::En, PALETTES_APPLY_COLOR), "Apply");
        assert_eq!(tr(Lang::Es, PALETTES_APPLY_COLOR), "Aplicar");
        assert_eq!(tr(Lang::En, PALETTES_COLORS_EMPTY), "No colours yet — type a HEX value below.");
        assert_eq!(tr(Lang::Es, PALETTES_COLORS_EMPTY), "Aún no hay colores: escribe un valor HEX abajo.");
        assert_eq!(tr(Lang::En, PALETTES_STATUS_CREATED), "Palette created");
        assert_eq!(tr(Lang::Es, PALETTES_STATUS_CREATED), "Paleta creada");
        assert_eq!(tr(Lang::En, PALETTES_STATUS_DELETED), "Palette deleted");
        assert_eq!(tr(Lang::Es, PALETTES_STATUS_DELETED), "Paleta eliminada");
        assert_eq!(tr(Lang::En, PALETTES_STATUS_RENAMED), "Palette renamed");
        assert_eq!(tr(Lang::Es, PALETTES_STATUS_RENAMED), "Paleta renombrada");
        assert_eq!(tr(Lang::En, PALETTES_STATUS_COLOR_ADDED), "Colour added");
        assert_eq!(tr(Lang::Es, PALETTES_STATUS_COLOR_ADDED), "Color añadido");
        assert_eq!(tr(Lang::En, PALETTES_STATUS_COLOR_UPDATED), "Colour updated");
        assert_eq!(tr(Lang::Es, PALETTES_STATUS_COLOR_UPDATED), "Color actualizado");
        assert_eq!(tr(Lang::En, PALETTES_STATUS_COLOR_REMOVED), "Colour removed");
        assert_eq!(tr(Lang::Es, PALETTES_STATUS_COLOR_REMOVED), "Color quitado");
        assert_eq!(tr(Lang::En, PALETTES_STATUS_COLOR_MOVED), "Colour moved");
        assert_eq!(tr(Lang::Es, PALETTES_STATUS_COLOR_MOVED), "Color movido");
        assert_eq!(
            tr_fmt2(Lang::En, PALETTES_INFO_TARGET_FORMAT, "Web", "12"),
            "Web · target · 12 colours"
        );
        assert_eq!(
            tr_fmt2(Lang::Es, PALETTES_INFO_TARGET_FORMAT, "Web", "12"),
            "Web · destino · 12 colores"
        );
        assert_eq!(
            tr_fmt(Lang::En, PALETTES_NEW_NAME_FORMAT, "4"),
            "Palette 4"
        );
        assert_eq!(
            tr_fmt(Lang::Es, PALETTES_NEW_NAME_FORMAT, "4"),
            "Paleta 4"
        );
        assert_eq!(
            tr_fmt(Lang::En, PALETTES_SAVE_FAILED, "disk full"),
            "Could not save palettes: disk full"
        );
        assert_eq!(
            tr_fmt(Lang::Es, PALETTES_SAVE_FAILED, "disk full"),
            "No se pudieron guardar las paletas: disk full"
        );
        for key in [
            SETTINGS_TAB_GENERAL,
            SETTINGS_TAB_PALETTES,
            PALETTES_EMPTY,
            PALETTES_NEW,
            PALETTES_RENAME,
            PALETTES_DELETE,
            PALETTES_TARGET,
            PALETTES_TARGET_HINT,
            PALETTES_SAVE,
            PALETTES_CANCEL,
            PALETTES_INFO_TARGET_FORMAT,
            PALETTES_NO_SELECTION,
            PALETTES_COLORS_SECTION,
            PALETTES_COLORS_TITLE_TARGET_FORMAT,
            PALETTES_COPY_HINT,
            PALETTES_PAGE_FORMAT,
            PALETTES_COLORS_EMPTY,
            PALETTES_ADD_COLOR,
            PALETTES_APPLY_COLOR,
            PALETTES_REMOVE_COLOR,
            PALETTES_MOVE_LEFT,
            PALETTES_MOVE_RIGHT,
            PALETTES_HEX_HINT,
            PALETTES_NAME_PLACEHOLDER,
            PALETTES_HEX_PLACEHOLDER,
            PALETTES_NEW_NAME_FORMAT,
            PALETTES_STATUS_SAVED,
            PALETTES_STATUS_CREATED,
            PALETTES_STATUS_DELETED,
            PALETTES_STATUS_RENAMED,
            PALETTES_STATUS_TARGET,
            PALETTES_STATUS_COLOR_ADDED,
            PALETTES_STATUS_COLOR_UPDATED,
            PALETTES_STATUS_COLOR_REMOVED,
            PALETTES_STATUS_COLOR_MOVED,
            PALETTES_SAVE_FAILED,
            PALETTES_ERROR_NOT_FOUND,
            PALETTES_ERROR_NAME_EMPTY,
            PALETTES_ERROR_NAME_TOO_LONG,
            PALETTES_ERROR_TOO_MANY_PALETTES,
            PALETTES_ERROR_TOO_MANY_COLORS,
            PALETTES_ERROR_INVALID_COLOR,
            PALETTES_ERROR_DUPLICATE_COLOR,
            PALETTES_ERROR_OUT_OF_RANGE,
            PALETTES_ERROR_LAST_PALETTE,
        ] {
            assert!(lookup(Lang::En, key).is_some(), "missing EN for {key}");
            assert!(lookup(Lang::Es, key).is_some(), "missing ES for {key}");
        }
        assert_eq!(tr(Lang::En, PALETTES_ERROR_TOO_MANY_COLORS), "This palette already has 64 colours.");
        assert_eq!(tr(Lang::Es, PALETTES_ERROR_TOO_MANY_COLORS), "Esta paleta ya tiene 64 colores.");
        assert_eq!(tr(Lang::En, PALETTES_ERROR_LAST_PALETTE), "At least one palette must remain.");
        assert_eq!(tr(Lang::Es, PALETTES_ERROR_LAST_PALETTE), "Debe quedar al menos una paleta.");
        assert_eq!(lookup(Lang::Es, PALETTES_ERROR_INVALID_COLOR), Some("Escribe un color HEX válido como #1a2b3c."));
        assert_eq!(tr(Lang::Es, "palettes.missing"), "palettes.missing");
    }

    #[test]
    fn ux_microcopy_and_confirmations_are_localized_with_fallback() {
        assert_eq!(tr(Lang::En, HISTORY_CLEAR_CONFIRM), "Confirm clear?");
        assert_eq!(tr(Lang::Es, HISTORY_CLEAR_CONFIRM), "¿Confirmar borrado?");
        assert_eq!(tr(Lang::En, PALETTES_DELETE_CONFIRM), "Confirm delete?");
        assert_eq!(tr(Lang::Es, PALETTES_DELETE_CONFIRM), "¿Confirmar eliminación?");
        assert_eq!(
            tr_fmt(Lang::En, HISTORY_EMPTY_ACTION_FORMAT, "Ctrl+Alt+C"),
            "No colours yet — press Ctrl+Alt+C to pick one."
        );
        assert_eq!(
            tr_fmt(Lang::Es, HISTORY_EMPTY_ACTION_FORMAT, "Ctrl+Alt+C"),
            "Aún no hay colores: pulsa Ctrl+Alt+C para elegir uno."
        );
        assert_eq!(tr(Lang::En, HISTORY_COPY_HINT), "Click a colour to copy it.");
        assert_eq!(tr(Lang::Es, HISTORY_COPY_HINT), "Haz clic en un color para copiarlo.");
        assert_eq!(
            tr(Lang::En, PALETTES_HEX_HINT),
            "Select a colour to edit, remove or move it. Type a HEX value and press Add colour."
        );
        assert_eq!(
            tr(Lang::Es, PALETTES_HEX_HINT),
            "Selecciona un color para editarlo, quitarlo o moverlo. Escribe un valor HEX y pulsa Añadir color."
        );
        assert_eq!(
            tr(Lang::En, PALETTES_TARGET_HINT),
            "The target palette receives every new pick."
        );
        assert_eq!(
            tr(Lang::Es, PALETTES_TARGET_HINT),
            "La paleta destino recibe cada nueva captura."
        );
        assert_eq!(
            tr_fmt(Lang::En, PALETTES_COLORS_TITLE_TARGET_FORMAT, "Default"),
            "Colours — Default (target)"
        );
        assert_eq!(
            tr_fmt(Lang::Es, PALETTES_COLORS_TITLE_TARGET_FORMAT, "Default"),
            "Colores — Default (destino)"
        );
        assert_eq!(
            tr(Lang::En, PALETTES_COPY_HINT),
            "Enter or double-click: copy colour"
        );
        assert_eq!(
            tr(Lang::Es, PALETTES_COPY_HINT),
            "Intro o doble clic: copiar color"
        );
        assert_eq!(
            tr_fmt2(Lang::En, PALETTES_PAGE_FORMAT, "1", "2"),
            "Page 1/2"
        );
        assert_eq!(
            tr_fmt2(Lang::Es, PALETTES_PAGE_FORMAT, "1", "2"),
            "Página 1/2"
        );
        assert_eq!(
            tr_fmt2(Lang::En, OVERLAY_PALETTE_COLOR_FORMAT, "Material", "#4caf50"),
            "Palette: Material · #4caf50"
        );
        assert_eq!(
            tr_fmt2(Lang::Es, OVERLAY_PALETTE_COLOR_FORMAT, "Material", "#4caf50"),
            "Paleta: Material · #4caf50"
        );
        for key in [
            HISTORY_CLEAR_CONFIRM,
            HISTORY_EMPTY_ACTION_FORMAT,
            HISTORY_COPY_HINT,
            PALETTES_DELETE_CONFIRM,
            PALETTES_TARGET_HINT,
            PALETTES_COLORS_TITLE_TARGET_FORMAT,
            PALETTES_COPY_HINT,
            PALETTES_PAGE_FORMAT,
            OVERLAY_PALETTE_COLOR_FORMAT,
        ] {
            assert!(lookup(Lang::En, key).is_some(), "missing EN for {key}");
            assert!(lookup(Lang::Es, key).is_some(), "missing ES for {key}");
        }
        assert_eq!(tr(Lang::Es, "ux.missing"), "ux.missing");
    }

    #[test]
    fn quick_palette_strings_are_localized_and_fallback_works() {
        assert_eq!(tr(Lang::En, TRAY_QUICK_PALETTE), "Quick palette");
        assert_eq!(tr(Lang::Es, TRAY_QUICK_PALETTE), "Paleta rápida");
        assert_eq!(
            tr_fmt(Lang::En, TRAY_PALETTE_HOTKEY_CONFLICT, "Ctrl+Alt+P"),
            "Quick palette hotkey Ctrl+Alt+P is already in use. Change or disable it in Settings; the pick hotkey still works."
        );
        assert_eq!(
            tr_fmt(Lang::Es, TRAY_PALETTE_HOTKEY_CONFLICT, "Ctrl+Alt+P"),
            "El atajo de paleta rápida Ctrl+Alt+P ya está en uso. Cámbialo o desactívalo en Ajustes; el atajo de captura sigue funcionando."
        );
        assert_eq!(
            tr_fmt(Lang::En, QUICK_PALETTE_TITLE_FORMAT, "Material"),
            "Target palette: Material"
        );
        assert_eq!(
            tr_fmt(Lang::Es, QUICK_PALETTE_TITLE_FORMAT, "Material"),
            "Paleta destino: Material"
        );
        assert_eq!(
            tr_fmt2(Lang::En, QUICK_PALETTE_TITLE_COLOR_FORMAT, "Material", "#4caf50"),
            "Target palette: Material · #4caf50"
        );
        assert_eq!(
            tr_fmt2(Lang::Es, QUICK_PALETTE_TITLE_COLOR_FORMAT, "Material", "#4caf50"),
            "Paleta destino: Material · #4caf50"
        );
        assert_eq!(tr(Lang::En, QUICK_PALETTE_EMPTY), "This palette has no colours yet");
        assert_eq!(tr(Lang::Es, QUICK_PALETTE_EMPTY), "Esta paleta aún no tiene colores");
        assert_eq!(
            tr(Lang::En, QUICK_PALETTE_HINT),
            "1–9/0 copy · arrows + Enter · Tab/wheel palette · Esc close"
        );
        assert_eq!(
            tr(Lang::Es, QUICK_PALETTE_HINT),
            "1–9/0 copiar · flechas + Intro · Tab/rueda paleta · Esc cerrar"
        );
        assert_eq!(tr(Lang::En, QUICK_PALETTE_COPY_FAILED), "Could not copy the colour");
        assert_eq!(tr(Lang::Es, QUICK_PALETTE_COPY_FAILED), "No se pudo copiar el color");
        for key in [
            TRAY_QUICK_PALETTE,
            TRAY_PALETTE_HOTKEY_CONFLICT,
            QUICK_PALETTE_TITLE_FORMAT,
            QUICK_PALETTE_TITLE_COLOR_FORMAT,
            QUICK_PALETTE_EMPTY,
            QUICK_PALETTE_HINT,
            QUICK_PALETTE_COPY_FAILED,
        ] {
            assert!(lookup(Lang::En, key).is_some(), "missing EN for {key}");
            assert!(lookup(Lang::Es, key).is_some(), "missing ES for {key}");
        }
        assert_eq!(tr(Lang::Es, "quick_palette.missing"), "quick_palette.missing");
    }

    #[test]
    fn palette_hotkey_recorder_strings_are_localized_and_fallback_works() {
        assert_eq!(tr(Lang::En, PALETTE_HOTKEY_LABEL), "Quick palette hotkey");
        assert_eq!(tr(Lang::Es, PALETTE_HOTKEY_LABEL), "Atajo de paleta rápida");
        assert_eq!(
            tr(Lang::En, PALETTE_HOTKEY_HINT),
            "Opens the Quick Palette panel. Click the field and press a new chord. Esc cancels."
        );
        assert_eq!(
            tr(Lang::Es, PALETTE_HOTKEY_HINT),
            "Abre el panel de paleta rápida. Haz clic en el campo y pulsa una nueva combinación. Esc cancela."
        );
        assert_eq!(tr(Lang::En, PALETTE_HOTKEY_DISABLE), "Disable");
        assert_eq!(tr(Lang::Es, PALETTE_HOTKEY_DISABLE), "Desactivar");
        assert_eq!(tr(Lang::En, PALETTE_HOTKEY_DISABLED), "Disabled");
        assert_eq!(tr(Lang::Es, PALETTE_HOTKEY_DISABLED), "Desactivado");
        assert_eq!(
            tr(Lang::En, HOTKEY_ERROR_PICK_CONFLICT),
            "That hotkey is already used by the pick hotkey."
        );
        assert_eq!(
            tr(Lang::Es, HOTKEY_ERROR_PICK_CONFLICT),
            "Ese atajo ya lo usa el atajo de captura."
        );
        for key in [
            PALETTE_HOTKEY_LABEL,
            PALETTE_HOTKEY_HINT,
            PALETTE_HOTKEY_DISABLE,
            PALETTE_HOTKEY_DISABLED,
            HOTKEY_ERROR_PICK_CONFLICT,
        ] {
            assert!(lookup(Lang::En, key).is_some(), "missing EN for {key}");
            assert!(lookup(Lang::Es, key).is_some(), "missing ES for {key}");
        }
        assert_eq!(tr(Lang::Es, "palette_hotkey.missing"), "palette_hotkey.missing");
    }

    #[test]
    fn english_and_spanish_tables_have_parity_except_documented_fallback() {
        for (key, _) in EN_TABLE {
            if *key == ABOUT_VERSION_FORMAT {
                assert!(lookup(Lang::Es, key).is_none());
            } else {
                assert!(lookup(Lang::Es, key).is_some(), "missing ES for {key}");
            }
        }
        for (key, _) in ES_TABLE {
            assert!(lookup(Lang::En, key).is_some(), "missing EN for {key}");
        }
        for obsolete in [
            "palettes.set_active",
            "palettes.active",
            "palettes.info_format",
            "palettes.info_active_format",
            "palettes.colors_title_format",
            "palettes.colors_title_active_format",
            "palettes.active_hint",
            "palettes.status.active",
        ] {
            assert!(lookup(Lang::En, obsolete).is_none(), "obsolete EN key {obsolete}");
            assert!(lookup(Lang::Es, obsolete).is_none(), "obsolete ES key {obsolete}");
        }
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
}

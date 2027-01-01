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
pub const TRAY_TOUR: &str = "tray.tour";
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
pub const OVERLAY_HINT_PICKER_MENUS: &str = "overlay.hint.picker_menus";
pub const OVERLAY_HINT_HARMONY_MENUS: &str = "overlay.hint.harmony_menus";
pub const OVERLAY_COPIED: &str = "overlay.copied";
pub const OVERLAY_COPY_FAILED: &str = "overlay.copy_failed";
pub const OVERLAY_PALETTE_TARGET_FORMAT: &str = "overlay.palette.target_format";
pub const OVERLAY_PALETTE_TARGET_COLOR_FORMAT: &str = "overlay.palette.target_color_format";
pub const OVERLAY_PALETTE_HINT: &str = "overlay.palette.hint";
pub const OVERLAY_PALETTE_EMPTY: &str = "overlay.palette.empty";
pub const OVERLAY_PALETTE_COPY_FAILED: &str = "overlay.palette.copy_failed";
pub const OVERLAY_COPIED_VALUE_FORMAT: &str = "overlay.copied_value_format";
pub const OVERLAY_SAVE_ADDED_FORMAT: &str = "overlay.save_added_format";
pub const OVERLAY_SAVE_ALREADY_FORMAT: &str = "overlay.save_already_format";
pub const OVERLAY_SAVE_FULL_FORMAT: &str = "overlay.save_full_format";
pub const OVERLAY_SAVE_FAILED: &str = "overlay.save_failed";

pub const OVERLAY_HARMONY_HINT: &str = "overlay.harmony.hint";
pub const OVERLAY_HARMONY_TITLE: &str = "overlay.harmony.title";
pub const OVERLAY_HARMONY_SUBTITLE: &str = "overlay.harmony.subtitle";
pub const OVERLAY_HARMONY_REFERENCE: &str = "overlay.harmony.reference";
pub const OVERLAY_HARMONY_REFERENCE_HINT: &str = "overlay.harmony.reference_hint";
pub const OVERLAY_HARMONY_COPY_REFERENCE: &str = "overlay.harmony.copy_reference";
pub const OVERLAY_HARMONY_ADD_REFERENCE: &str = "overlay.harmony.add_reference";
pub const OVERLAY_HARMONY_ADD_ALL: &str = "overlay.harmony.add_all";
pub const OVERLAY_HARMONY_ADD_ALL_FORMAT: &str = "overlay.harmony.add_all_format";
pub const OVERLAY_HARMONY_GAMUT_OK: &str = "overlay.harmony.gamut_ok";
pub const OVERLAY_HARMONY_GAMUT_MAPPED: &str = "overlay.harmony.gamut_mapped";
pub const OVERLAY_HARMONY_REFERENCE_ADDED_FORMAT: &str = "overlay.harmony.reference_added_format";
pub const OVERLAY_HARMONY_REFERENCE_ALREADY_FORMAT: &str =
    "overlay.harmony.reference_already_format";
pub const OVERLAY_HARMONY_REFERENCE_FULL_FORMAT: &str = "overlay.harmony.reference_full_format";
pub const OVERLAY_HARMONY_SCHEME_FORMAT: &str = "overlay.harmony.scheme_format";
pub const OVERLAY_HARMONY_ADDED_FORMAT: &str = "overlay.harmony.added_format";
pub const OVERLAY_HARMONY_SKIPPED_FORMAT: &str = "overlay.harmony.skipped_format";
pub const OVERLAY_HARMONY_ALL_PRESENT_FORMAT: &str = "overlay.harmony.all_present_format";
pub const OVERLAY_HARMONY_FULL_SKIPPED_FORMAT: &str = "overlay.harmony.full_skipped_format";
pub const OVERLAY_HARMONY_WCAG_AA: &str = "overlay.harmony.wcag_aa";
pub const OVERLAY_HARMONY_WCAG_AAA: &str = "overlay.harmony.wcag_aaa";

pub const OVERLAY_HARMONY_SCHEME_COMPLEMENTARY: &str =
    "overlay.harmony.scheme.complementary";
pub const OVERLAY_HARMONY_SCHEME_ANALOGOUS: &str = "overlay.harmony.scheme.analogous";
pub const OVERLAY_HARMONY_SCHEME_SPLIT: &str = "overlay.harmony.scheme.split_complementary";
pub const OVERLAY_HARMONY_SCHEME_TRIADIC: &str = "overlay.harmony.scheme.triadic";
pub const OVERLAY_HARMONY_SCHEME_TETRADIC: &str = "overlay.harmony.scheme.tetradic";
pub const OVERLAY_HARMONY_SCHEME_SQUARE: &str = "overlay.harmony.scheme.square";
pub const OVERLAY_HARMONY_SCHEME_MONOCHROMATIC: &str =
    "overlay.harmony.scheme.monochromatic";
pub const OVERLAY_HARMONY_SCHEME_TONAL_RAMP: &str = "overlay.harmony.scheme.tonal_ramp";
pub const OVERLAY_HARMONY_SCHEME_NEUTRAL_ACCENT: &str =
    "overlay.harmony.scheme.neutral_accent";
pub const OVERLAY_HARMONY_SCHEME_CONTRAST_PAIRS: &str =
    "overlay.harmony.scheme.contrast_pairs";

/// Maps deterministic colour-engine role strings to localization keys.
pub const HARMONY_ROLE_LABELS: &[(&str, &str)] = &[
    ("Base", "overlay.harmony.role.base"),
    ("Complement", "overlay.harmony.role.complement"),
    ("Analogous -30°", "overlay.harmony.role.analogous_minus"),
    ("Analogous +30°", "overlay.harmony.role.analogous_plus"),
    ("Split 150°", "overlay.harmony.role.split_150"),
    ("Split 210°", "overlay.harmony.role.split_210"),
    ("Triad 120°", "overlay.harmony.role.triad_120"),
    ("Triad 240°", "overlay.harmony.role.triad_240"),
    ("Tetrad 60°", "overlay.harmony.role.tetrad_60"),
    ("Tetrad 180°", "overlay.harmony.role.tetrad_180"),
    ("Tetrad 240°", "overlay.harmony.role.tetrad_240"),
    ("Square 90°", "overlay.harmony.role.square_90"),
    ("Square 180°", "overlay.harmony.role.square_180"),
    ("Square 270°", "overlay.harmony.role.square_270"),
    ("Mono Lighter", "overlay.harmony.role.mono_lighter"),
    ("Mono Darker", "overlay.harmony.role.mono_darker"),
    ("Mono Muted", "overlay.harmony.role.mono_muted"),
    ("Mono Pale", "overlay.harmony.role.mono_pale"),
    ("Tonal 95", "overlay.harmony.role.tonal_95"),
    ("Tonal 80", "overlay.harmony.role.tonal_80"),
    ("Tonal 60", "overlay.harmony.role.tonal_60"),
    ("Tonal 40", "overlay.harmony.role.tonal_40"),
    ("Tonal 20", "overlay.harmony.role.tonal_20"),
    ("Tonal 10", "overlay.harmony.role.tonal_10"),
    ("Neutral 96", "overlay.harmony.role.neutral_96"),
    ("Neutral 82", "overlay.harmony.role.neutral_82"),
    ("Neutral 62", "overlay.harmony.role.neutral_62"),
    ("Neutral 35", "overlay.harmony.role.neutral_35"),
    ("Accent", "overlay.harmony.role.accent"),
    ("Accent Complement", "overlay.harmony.role.accent_complement"),
    ("On-Base Light", "overlay.harmony.role.on_base_light"),
    ("On-Base Dark", "overlay.harmony.role.on_base_dark"),
    ("Base on Light", "overlay.harmony.role.base_on_light"),
    ("Base on Dark", "overlay.harmony.role.base_on_dark"),
];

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
pub const PALETTES_PREV_PAGE: &str = "palettes.prev_page";
pub const PALETTES_NEXT_PAGE: &str = "palettes.next_page";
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

pub const PICKER_TITLE: &str = "picker.title";
pub const PICKER_CLOSE: &str = "picker.close";
pub const PICKER_OPEN: &str = "picker.open";
pub const PICKER_MODE_OKLCH: &str = "picker.mode.oklch";
pub const PICKER_MODE_HSV: &str = "picker.mode.hsv";
pub const PICKER_CURRENT: &str = "picker.current";
pub const PICKER_NEW: &str = "picker.new";
pub const PICKER_PREVIEW: &str = "picker.preview";
pub const PICKER_OKLCH: &str = "picker.oklch";
pub const PICKER_INVALID_HEX: &str = "picker.invalid_hex";
pub const PICKER_HINT: &str = "picker.hint";
pub const PICKER_FIELD_OKLCH: &str = "picker.field.oklch";
pub const PICKER_FIELD_HSV: &str = "picker.field.hsv";
pub const PICKER_HUE: &str = "picker.hue";

pub const TOUR_PROGRESS_FORMAT: &str = "tour.progress_format";
pub const TOUR_BACK: &str = "tour.back";
pub const TOUR_NEXT: &str = "tour.next";
pub const TOUR_FINISH: &str = "tour.finish";
pub const TOUR_SKIP: &str = "tour.skip";
pub const TOUR_CLOSE: &str = "tour.close";
pub const TOUR_SHOW: &str = "tour.show";
pub const TOUR_STEP1_TITLE: &str = "tour.step1.title";
pub const TOUR_STEP1_BODY: &str = "tour.step1.body";
pub const TOUR_STEP1_TIP1: &str = "tour.step1.tip1";
pub const TOUR_STEP1_TIP2: &str = "tour.step1.tip2";
pub const TOUR_STEP1_TIP3: &str = "tour.step1.tip3";
pub const TOUR_STEP2_TITLE: &str = "tour.step2.title";
pub const TOUR_STEP2_BODY: &str = "tour.step2.body";
pub const TOUR_STEP2_TIP1: &str = "tour.step2.tip1";
pub const TOUR_STEP2_TIP2: &str = "tour.step2.tip2";
pub const TOUR_STEP2_TIP3: &str = "tour.step2.tip3";
pub const TOUR_STEP3_TITLE: &str = "tour.step3.title";
pub const TOUR_STEP3_BODY: &str = "tour.step3.body";
pub const TOUR_STEP3_TIP1: &str = "tour.step3.tip1";
pub const TOUR_STEP3_TIP2: &str = "tour.step3.tip2";
pub const TOUR_STEP3_TIP3: &str = "tour.step3.tip3";
pub const TOUR_STEP4_TITLE: &str = "tour.step4.title";
pub const TOUR_STEP4_BODY: &str = "tour.step4.body";
pub const TOUR_STEP4_TIP1: &str = "tour.step4.tip1";
pub const TOUR_STEP4_TIP2: &str = "tour.step4.tip2";
pub const TOUR_STEP4_TIP3: &str = "tour.step4.tip3";
pub const TOUR_STEP5_TITLE: &str = "tour.step5.title";
pub const TOUR_STEP5_BODY: &str = "tour.step5.body";
pub const TOUR_STEP5_TIP1: &str = "tour.step5.tip1";
pub const TOUR_STEP5_TIP2: &str = "tour.step5.tip2";
pub const TOUR_STEP5_TIP3: &str = "tour.step5.tip3";

const EN_TABLE: &[(&str, &str)] = &[
    (TRAY_PICK, "Pick color"),
    (TRAY_SETTINGS, "Settings"),
    (TRAY_TOUR, "Show tour"),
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
    (OVERLAY_HINT_PICKER_MENUS, "Picker · Hold Alt: menus"),
    (OVERLAY_HINT_HARMONY_MENUS, "Harmony · Hold Alt: menus"),
    (OVERLAY_COPIED, "Copied"),
    (OVERLAY_COPY_FAILED, "Copy failed"),
    (OVERLAY_PALETTE_TARGET_FORMAT, "Saving to: {}"),
    (OVERLAY_PALETTE_TARGET_COLOR_FORMAT, "Saving to: {} · {}"),
    (
        OVERLAY_PALETTE_HINT,
        "Tab palette · arrows · Enter copy · H: harmony · Esc close · Alt: menus",
    ),
    (OVERLAY_PALETTE_EMPTY, "This palette has no colours yet"),
    (OVERLAY_PALETTE_COPY_FAILED, "Could not copy the colour"),
    (OVERLAY_COPIED_VALUE_FORMAT, "Copied {}"),
    (OVERLAY_SAVE_ADDED_FORMAT, "Saved to {}"),
    (OVERLAY_SAVE_ALREADY_FORMAT, "Already in {}"),
    (OVERLAY_SAVE_FULL_FORMAT, "{} is full"),
    (OVERLAY_SAVE_FAILED, "Could not save palette"),
    (
        OVERLAY_HARMONY_HINT,
        "Tab scheme · arrows ref. · Enter copy · A add all · H/Esc back · Alt: menus",
    ),
    (OVERLAY_HARMONY_TITLE, "Harmony"),
    (
        OVERLAY_HARMONY_SUBTITLE,
        "Tap a colour to make it the reference — the orbit recomposes around it",
    ),
    (OVERLAY_HARMONY_REFERENCE, "Reference"),
    (
        OVERLAY_HARMONY_REFERENCE_HINT,
        "Click a colour as reference.",
    ),
    (OVERLAY_HARMONY_COPY_REFERENCE, "Copy reference"),
    (OVERLAY_HARMONY_ADD_REFERENCE, "Add reference"),
    (OVERLAY_HARMONY_ADD_ALL, "Add all to palette"),
    (OVERLAY_HARMONY_ADD_ALL_FORMAT, "Add all to {}"),
    (OVERLAY_HARMONY_GAMUT_OK, "sRGB gamut"),
    (OVERLAY_HARMONY_GAMUT_MAPPED, "Gamut mapped"),
    (OVERLAY_HARMONY_REFERENCE_ADDED_FORMAT, "Added {} to {}"),
    (OVERLAY_HARMONY_REFERENCE_ALREADY_FORMAT, "{} is already in {}"),
    (OVERLAY_HARMONY_REFERENCE_FULL_FORMAT, "{} is full"),
    (OVERLAY_HARMONY_SCHEME_FORMAT, "{} · {}/10"),
    (OVERLAY_HARMONY_ADDED_FORMAT, "Added {} colours to {}"),
    (OVERLAY_HARMONY_SKIPPED_FORMAT, "{} skipped"),
    (OVERLAY_HARMONY_ALL_PRESENT_FORMAT, "All colours are already in {}"),
    (OVERLAY_HARMONY_FULL_SKIPPED_FORMAT, "{} is full · {} skipped"),
    (OVERLAY_HARMONY_WCAG_AA, "AA"),
    (OVERLAY_HARMONY_WCAG_AAA, "AAA"),
    (OVERLAY_HARMONY_SCHEME_COMPLEMENTARY, "Complementary"),
    (OVERLAY_HARMONY_SCHEME_ANALOGOUS, "Analogous"),
    (OVERLAY_HARMONY_SCHEME_SPLIT, "Split complementary"),
    (OVERLAY_HARMONY_SCHEME_TRIADIC, "Triadic"),
    (OVERLAY_HARMONY_SCHEME_TETRADIC, "Tetradic"),
    (OVERLAY_HARMONY_SCHEME_SQUARE, "Square"),
    (OVERLAY_HARMONY_SCHEME_MONOCHROMATIC, "Monochromatic"),
    (OVERLAY_HARMONY_SCHEME_TONAL_RAMP, "Tonal ramp"),
    (OVERLAY_HARMONY_SCHEME_NEUTRAL_ACCENT, "Neutral + accent"),
    (OVERLAY_HARMONY_SCHEME_CONTRAST_PAIRS, "Contrast pairs"),
    ("overlay.harmony.role.base", "Base"),
    ("overlay.harmony.role.complement", "Complement"),
    ("overlay.harmony.role.analogous_minus", "Analogous -30°"),
    ("overlay.harmony.role.analogous_plus", "Analogous +30°"),
    ("overlay.harmony.role.split_150", "Split 150°"),
    ("overlay.harmony.role.split_210", "Split 210°"),
    ("overlay.harmony.role.triad_120", "Triad 120°"),
    ("overlay.harmony.role.triad_240", "Triad 240°"),
    ("overlay.harmony.role.tetrad_60", "Tetrad 60°"),
    ("overlay.harmony.role.tetrad_180", "Tetrad 180°"),
    ("overlay.harmony.role.tetrad_240", "Tetrad 240°"),
    ("overlay.harmony.role.square_90", "Square 90°"),
    ("overlay.harmony.role.square_180", "Square 180°"),
    ("overlay.harmony.role.square_270", "Square 270°"),
    ("overlay.harmony.role.mono_lighter", "Lighter"),
    ("overlay.harmony.role.mono_darker", "Darker"),
    ("overlay.harmony.role.mono_muted", "Muted"),
    ("overlay.harmony.role.mono_pale", "Pale"),
    ("overlay.harmony.role.tonal_95", "Tonal 95"),
    ("overlay.harmony.role.tonal_80", "Tonal 80"),
    ("overlay.harmony.role.tonal_60", "Tonal 60"),
    ("overlay.harmony.role.tonal_40", "Tonal 40"),
    ("overlay.harmony.role.tonal_20", "Tonal 20"),
    ("overlay.harmony.role.tonal_10", "Tonal 10"),
    ("overlay.harmony.role.neutral_96", "Neutral 96"),
    ("overlay.harmony.role.neutral_82", "Neutral 82"),
    ("overlay.harmony.role.neutral_62", "Neutral 62"),
    ("overlay.harmony.role.neutral_35", "Neutral 35"),
    ("overlay.harmony.role.accent", "Accent"),
    ("overlay.harmony.role.accent_complement", "Accent complement"),
    ("overlay.harmony.role.on_base_light", "On-base light"),
    ("overlay.harmony.role.on_base_dark", "On-base dark"),
    ("overlay.harmony.role.base_on_light", "Base on light"),
    ("overlay.harmony.role.base_on_dark", "Base on dark"),
    (SETTINGS_TAB_GENERAL, "General"),
    (SETTINGS_TAB_PALETTES, "Palettes"),
    (PALETTES_EMPTY, "No palettes yet — create one with New."),
    (PALETTES_TARGET_HINT, "The target palette receives every new pick."),
    (PALETTES_NEW, "New"),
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
    (PALETTES_PREV_PAGE, "Previous page"),
    (PALETTES_NEXT_PAGE, "Next page"),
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
    (PICKER_TITLE, "Colour picker"),
    (PICKER_CLOSE, "Close"),
    (PICKER_OPEN, "Open colour picker"),
    (PICKER_MODE_OKLCH, "OKLCH"),
    (PICKER_MODE_HSV, "HSV"),
    (PICKER_CURRENT, "Current"),
    (PICKER_NEW, "New"),
    (PICKER_PREVIEW, "Preview"),
    (PICKER_OKLCH, "OKLCH"),
    (PICKER_INVALID_HEX, "Invalid HEX — use #rrggbb."),
    (PICKER_HINT, "Drag or arrows · Enter applies · Esc cancels"),
    (PICKER_FIELD_OKLCH, "Lightness / Chroma"),
    (PICKER_FIELD_HSV, "Saturation / Value"),
    (PICKER_HUE, "Hue"),
    (TOUR_PROGRESS_FORMAT, "Step {} of {}"),
    (TOUR_BACK, "Back"),
    (TOUR_NEXT, "Next"),
    (TOUR_FINISH, "Finish"),
    (TOUR_SKIP, "Skip"),
    (TOUR_CLOSE, "Close"),
    (TOUR_SHOW, "Show tour"),
    (TOUR_STEP1_TITLE, "Pick any colour on screen"),
    (
        TOUR_STEP1_BODY,
        "Press Ctrl+Alt+C to open a dimmed snapshot with only the loupe picker. Move the mouse to preview the live colour and value; click to copy, or press Esc / right-click to close.",
    ),
    (TOUR_STEP1_TIP1, "Ctrl+Alt+C — open the picker"),
    (TOUR_STEP1_TIP2, "Move mouse — live HEX / RGB / HSL preview"),
    (TOUR_STEP1_TIP3, "Esc or right-click — close"),
    (TOUR_STEP2_TITLE, "Hold Alt for menus and palettes"),
    (
        TOUR_STEP2_BODY,
        "Hold Alt to reveal the palette card over the picker; release Alt to hide it. The loupe hint shows the active mode and Alt menus. The palette has 48 px tiles in an 8×4 paged grid; with menus hidden, clicking the screen samples, copies, saves and closes.",
    ),
    (TOUR_STEP2_TIP1, "Tab / Shift+Tab or wheel — switch palette"),
    (TOUR_STEP2_TIP2, "Arrows · Enter / Space / 1–9 / 0 / click — copy, stay open"),
    (TOUR_STEP2_TIP3, "Click screen (menus hidden) — sample, copy, save, close"),
    (TOUR_STEP3_TITLE, "Harmony: build from a reference"),
    (
        TOUR_STEP3_BODY,
        "With Alt held and menus visible, press H for the Harmony orbit. Click, use arrows or press 1–9 / 0 on any derived token to make it the new reference and regenerate; with menus hidden, click the screen to sample a new reference and stay in Harmony. Copy reference, Add reference, Add all to palette and A add colours; H or Esc goes back.",
    ),
    (TOUR_STEP3_TIP1, "10 scheme chips · Tab / Shift+Tab / wheel — cycle schemes"),
    (TOUR_STEP3_TIP2, "Click / arrows / 1–9 / 0 — new reference; Enter / Space copies"),
    (TOUR_STEP3_TIP3, "A — add all; H / Esc — back"),
    (TOUR_STEP4_TITLE, "Settings and the colour picker"),
    (
        TOUR_STEP4_BODY,
        "General holds the hotkey recorder, HEX / RGB / HSL format, autostart, language and the 20-colour history. Palettes manages names, target and 64-colour grids. The picker dialog offers OKLCH and HSV fields with previews, HEX entry, readouts, Add colour / Apply and Cancel.",
    ),
    (TOUR_STEP4_TIP1, "Hotkey recorder — click, press a chord; Esc cancels"),
    (TOUR_STEP4_TIP2, "History — click a colour to copy; Clear asks to confirm"),
    (TOUR_STEP4_TIP3, "Palettes — New / Rename / Delete, target chip, 8×4 pages"),
    (TOUR_STEP5_TITLE, "You're ready to pick"),
    (
        TOUR_STEP5_BODY,
        "That's the tour! Repeat it any time from Show tour in Settings or from the tray menu. mrpicker lives in the system tray and keeps your hotkey, history and palettes ready while it waits.",
    ),
    (TOUR_STEP5_TIP1, "Show tour — Settings General or tray menu"),
    (TOUR_STEP5_TIP2, "Tray — Pick color, History, Settings, Show tour, Quit"),
    (TOUR_STEP5_TIP3, "Ctrl+Alt+C — start picking anywhere"),
];

const ES_TABLE: &[(&str, &str)] = &[
    (TRAY_PICK, "Elegir color"),
    (TRAY_SETTINGS, "Ajustes"),
    (TRAY_TOUR, "Ver tour"),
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
    (OVERLAY_HINT_PICKER_MENUS, "Selector · Alt: menús"),
    (OVERLAY_HINT_HARMONY_MENUS, "Armonía · Alt: menús"),
    (OVERLAY_COPIED, "Copiado"),
    (OVERLAY_COPY_FAILED, "Error al copiar"),
    (OVERLAY_PALETTE_TARGET_FORMAT, "Guardando en: {}"),
    (OVERLAY_PALETTE_TARGET_COLOR_FORMAT, "Guardando en: {} · {}"),
    (
        OVERLAY_PALETTE_HINT,
        "Tab paleta · flechas · Intro copiar · H: armonía · Esc cerrar · Alt: menús",
    ),
    (OVERLAY_PALETTE_EMPTY, "Esta paleta aún no tiene colores"),
    (OVERLAY_PALETTE_COPY_FAILED, "No se pudo copiar el color"),
    (OVERLAY_COPIED_VALUE_FORMAT, "Copiado {}"),
    (OVERLAY_SAVE_ADDED_FORMAT, "Guardado en {}"),
    (OVERLAY_SAVE_ALREADY_FORMAT, "Ya está en {}"),
    (OVERLAY_SAVE_FULL_FORMAT, "{} está llena"),
    (OVERLAY_SAVE_FAILED, "No se pudo guardar la paleta"),
    (
        OVERLAY_HARMONY_HINT,
        "Tab esquema · flechas ref. · Intro copiar · A añadir · H/Esc volver · Alt: menús",
    ),
    (OVERLAY_HARMONY_TITLE, "Armonía"),
    (
        OVERLAY_HARMONY_SUBTITLE,
        "Toca un color para hacerlo referencia — la órbita se recompone a su alrededor",
    ),
    (OVERLAY_HARMONY_REFERENCE, "Referencia"),
    (
        OVERLAY_HARMONY_REFERENCE_HINT,
        "Elige un color como referencia.",
    ),
    (OVERLAY_HARMONY_COPY_REFERENCE, "Copiar referencia"),
    (OVERLAY_HARMONY_ADD_REFERENCE, "Añadir referencia"),
    (OVERLAY_HARMONY_ADD_ALL, "Añadir todo a la paleta"),
    (OVERLAY_HARMONY_ADD_ALL_FORMAT, "Añadir todo a {}"),
    (OVERLAY_HARMONY_GAMUT_OK, "Gama sRGB"),
    (OVERLAY_HARMONY_GAMUT_MAPPED, "Gama ajustada"),
    (OVERLAY_HARMONY_REFERENCE_ADDED_FORMAT, "Añadido {} a {}"),
    (OVERLAY_HARMONY_REFERENCE_ALREADY_FORMAT, "{} ya está en {}"),
    (OVERLAY_HARMONY_REFERENCE_FULL_FORMAT, "{} está llena"),
    (OVERLAY_HARMONY_SCHEME_FORMAT, "{} · {}/10"),
    (OVERLAY_HARMONY_ADDED_FORMAT, "Añadidos {} colores a {}"),
    (OVERLAY_HARMONY_SKIPPED_FORMAT, "{} omitidos"),
    (OVERLAY_HARMONY_ALL_PRESENT_FORMAT, "Todos los colores ya están en {}"),
    (OVERLAY_HARMONY_FULL_SKIPPED_FORMAT, "{} está llena · {} omitidos"),
    (OVERLAY_HARMONY_WCAG_AA, "AA"),
    (OVERLAY_HARMONY_WCAG_AAA, "AAA"),
    (OVERLAY_HARMONY_SCHEME_COMPLEMENTARY, "Complementario"),
    (OVERLAY_HARMONY_SCHEME_ANALOGOUS, "Análogo"),
    (OVERLAY_HARMONY_SCHEME_SPLIT, "Complementario dividido"),
    (OVERLAY_HARMONY_SCHEME_TRIADIC, "Tríada"),
    (OVERLAY_HARMONY_SCHEME_TETRADIC, "Tétrada"),
    (OVERLAY_HARMONY_SCHEME_SQUARE, "Cuadrado"),
    (OVERLAY_HARMONY_SCHEME_MONOCHROMATIC, "Monocromático"),
    (OVERLAY_HARMONY_SCHEME_TONAL_RAMP, "Rampa tonal"),
    (OVERLAY_HARMONY_SCHEME_NEUTRAL_ACCENT, "Neutro + acento"),
    (OVERLAY_HARMONY_SCHEME_CONTRAST_PAIRS, "Pares de contraste"),
    ("overlay.harmony.role.base", "Base"),
    ("overlay.harmony.role.complement", "Complementario"),
    ("overlay.harmony.role.analogous_minus", "Análogo -30°"),
    ("overlay.harmony.role.analogous_plus", "Análogo +30°"),
    ("overlay.harmony.role.split_150", "Dividido 150°"),
    ("overlay.harmony.role.split_210", "Dividido 210°"),
    ("overlay.harmony.role.triad_120", "Tríada 120°"),
    ("overlay.harmony.role.triad_240", "Tríada 240°"),
    ("overlay.harmony.role.tetrad_60", "Tétrada 60°"),
    ("overlay.harmony.role.tetrad_180", "Tétrada 180°"),
    ("overlay.harmony.role.tetrad_240", "Tétrada 240°"),
    ("overlay.harmony.role.square_90", "Cuadrado 90°"),
    ("overlay.harmony.role.square_180", "Cuadrado 180°"),
    ("overlay.harmony.role.square_270", "Cuadrado 270°"),
    ("overlay.harmony.role.mono_lighter", "Más claro"),
    ("overlay.harmony.role.mono_darker", "Más oscuro"),
    ("overlay.harmony.role.mono_muted", "Apagado"),
    ("overlay.harmony.role.mono_pale", "Pálido"),
    ("overlay.harmony.role.tonal_95", "Tono 95"),
    ("overlay.harmony.role.tonal_80", "Tono 80"),
    ("overlay.harmony.role.tonal_60", "Tono 60"),
    ("overlay.harmony.role.tonal_40", "Tono 40"),
    ("overlay.harmony.role.tonal_20", "Tono 20"),
    ("overlay.harmony.role.tonal_10", "Tono 10"),
    ("overlay.harmony.role.neutral_96", "Neutro 96"),
    ("overlay.harmony.role.neutral_82", "Neutro 82"),
    ("overlay.harmony.role.neutral_62", "Neutro 62"),
    ("overlay.harmony.role.neutral_35", "Neutro 35"),
    ("overlay.harmony.role.accent", "Acento"),
    ("overlay.harmony.role.accent_complement", "Complemento del acento"),
    ("overlay.harmony.role.on_base_light", "Sobre base claro"),
    ("overlay.harmony.role.on_base_dark", "Sobre base oscuro"),
    ("overlay.harmony.role.base_on_light", "Base sobre claro"),
    ("overlay.harmony.role.base_on_dark", "Base sobre oscuro"),
    (SETTINGS_TAB_GENERAL, "General"),
    (SETTINGS_TAB_PALETTES, "Paletas"),
    (PALETTES_EMPTY, "Aún no hay paletas: crea una con Nueva."),
    (PALETTES_TARGET_HINT, "La paleta destino recibe cada nueva captura."),
    (PALETTES_NEW, "Nueva"),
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
    (PALETTES_PREV_PAGE, "Página anterior"),
    (PALETTES_NEXT_PAGE, "Página siguiente"),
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
    (PICKER_TITLE, "Selector de color"),
    (PICKER_CLOSE, "Cerrar"),
    (PICKER_OPEN, "Abrir selector de color"),
    (PICKER_MODE_OKLCH, "OKLCH"),
    (PICKER_MODE_HSV, "HSV"),
    (PICKER_CURRENT, "Actual"),
    (PICKER_NEW, "Nuevo"),
    (PICKER_PREVIEW, "Vista previa"),
    (PICKER_OKLCH, "OKLCH"),
    (PICKER_INVALID_HEX, "HEX no válido: usa #rrggbb."),
    (PICKER_HINT, "Arrastra o flechas · Intro aplica · Esc cancela"),
    (PICKER_FIELD_OKLCH, "Luminosidad / Cromo"),
    (PICKER_FIELD_HSV, "Saturación / Valor"),
    (PICKER_HUE, "Tono"),
    (TOUR_PROGRESS_FORMAT, "Paso {} de {}"),
    (TOUR_BACK, "Atrás"),
    (TOUR_NEXT, "Siguiente"),
    (TOUR_FINISH, "Finalizar"),
    (TOUR_SKIP, "Omitir"),
    (TOUR_CLOSE, "Cerrar"),
    (TOUR_SHOW, "Ver tour"),
    (TOUR_STEP1_TITLE, "Elige cualquier color en pantalla"),
    (
        TOUR_STEP1_BODY,
        "Pulsa Ctrl+Alt+C para abrir una captura atenuada solo con la lupa. Mueve el ratón para ver el color y su valor; haz clic para copiar, o pulsa Esc / clic derecho para cerrar.",
    ),
    (TOUR_STEP1_TIP1, "Ctrl+Alt+C — abre el selector"),
    (TOUR_STEP1_TIP2, "Mueve el ratón — vista previa HEX / RGB / HSL"),
    (TOUR_STEP1_TIP3, "Esc o clic derecho — cerrar"),
    (TOUR_STEP2_TITLE, "Mantén Alt para menús y paletas"),
    (
        TOUR_STEP2_BODY,
        "Mantén Alt para mostrar la tarjeta de paleta sobre el selector; suelta Alt para ocultarla. La lupa indica el modo activo y los menús con Alt. La paleta tiene fichas de 48 px en una cuadrícula 8×4 paginada; con los menús ocultos, hacer clic en pantalla muestrea, copia, guarda y cierra.",
    ),
    (TOUR_STEP2_TIP1, "Tab / Mayús+Tab o rueda — cambiar paleta"),
    (TOUR_STEP2_TIP2, "Flechas · Intro / Espacio / 1–9 / 0 / clic — copiar sin cerrar"),
    (TOUR_STEP2_TIP3, "Clic en pantalla (menús ocultos) — muestrea, copia, guarda, cierra"),
    (TOUR_STEP3_TITLE, "Armonía: crea desde una referencia"),
    (
        TOUR_STEP3_BODY,
        "Con Alt pulsado y los menús visibles, pulsa H para la órbita de Armonía. Haz clic, usa las flechas o pulsa 1–9 / 0 sobre un tono derivado para hacerlo la nueva referencia y regenerar; con los menús ocultos, haz clic en pantalla para muestrear una referencia nueva sin salir. Copiar referencia, Añadir referencia, Añadir todo a la paleta y A añaden colores; H o Esc vuelve.",
    ),
    (TOUR_STEP3_TIP1, "10 chips de esquema · Tab / Mayús+Tab / rueda — cambiar esquema"),
    (TOUR_STEP3_TIP2, "Clic / flechas / 1–9 / 0 — nueva referencia; Intro / Espacio copia"),
    (TOUR_STEP3_TIP3, "A — añadir todo; H / Esc — volver"),
    (TOUR_STEP4_TITLE, "Ajustes y selector de color"),
    (
        TOUR_STEP4_BODY,
        "General incluye el grabador de atajo, formato HEX / RGB / HSL, inicio automático, idioma e historial de 20 colores. Paletas gestiona nombres, destino y cuadrículas de 64 colores. El selector ofrece OKLCH y HSV con vistas previas, entrada HEX, lecturas, Añadir color / Aplicar y Cancelar.",
    ),
    (TOUR_STEP4_TIP1, "Grabador de atajo — clic, pulsa una combinación; Esc cancela"),
    (TOUR_STEP4_TIP2, "Historial — clic en un color para copiar; Borrar pide confirmar"),
    (TOUR_STEP4_TIP3, "Paletas — Nueva / Renombrar / Eliminar, chip destino, páginas 8×4"),
    (TOUR_STEP5_TITLE, "Listo para elegir"),
    (
        TOUR_STEP5_BODY,
        "¡Eso es todo! Repite el tour cuando quieras con Ver tour en Ajustes o en el menú de la bandeja. mrpicker vive en la bandeja del sistema y mantiene tu atajo, historial y paletas listos mientras espera.",
    ),
    (TOUR_STEP5_TIP1, "Ver tour — General en Ajustes o menú de bandeja"),
    (TOUR_STEP5_TIP2, "Bandeja — Elegir color, Historial, Ajustes, Ver tour, Salir"),
    (TOUR_STEP5_TIP3, "Ctrl+Alt+C — empieza a elegir en cualquier sitio"),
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

/// Stable localization key for a Harmony scheme name.
pub fn harmony_scheme_key(scheme: crate::color_engine::HarmonyScheme) -> &'static str {
    use crate::color_engine::HarmonyScheme;
    match scheme {
        HarmonyScheme::Complementary => OVERLAY_HARMONY_SCHEME_COMPLEMENTARY,
        HarmonyScheme::Analogous => OVERLAY_HARMONY_SCHEME_ANALOGOUS,
        HarmonyScheme::SplitComplementary => OVERLAY_HARMONY_SCHEME_SPLIT,
        HarmonyScheme::Triadic => OVERLAY_HARMONY_SCHEME_TRIADIC,
        HarmonyScheme::Tetradic => OVERLAY_HARMONY_SCHEME_TETRADIC,
        HarmonyScheme::Square => OVERLAY_HARMONY_SCHEME_SQUARE,
        HarmonyScheme::Monochromatic => OVERLAY_HARMONY_SCHEME_MONOCHROMATIC,
        HarmonyScheme::TonalRamp => OVERLAY_HARMONY_SCHEME_TONAL_RAMP,
        HarmonyScheme::NeutralAccent => OVERLAY_HARMONY_SCHEME_NEUTRAL_ACCENT,
        HarmonyScheme::ContrastPairs => OVERLAY_HARMONY_SCHEME_CONTRAST_PAIRS,
    }
}

pub fn harmony_scheme_name(
    lang: Lang,
    scheme: crate::color_engine::HarmonyScheme,
) -> &'static str {
    tr(lang, harmony_scheme_key(scheme))
}

/// Stable localization key for a token role string from the colour engine.
pub fn harmony_role_key(role: &str) -> Option<&'static str> {
    HARMONY_ROLE_LABELS
        .iter()
        .find(|(candidate, _)| *candidate == role)
        .map(|(_, key)| *key)
}

/// Localized role label with English fallback and raw-role fallback.
pub fn harmony_role_label(lang: Lang, role: &'static str) -> &'static str {
    let Some(key) = harmony_role_key(role) else {
        return role;
    };
    lookup(lang, key)
        .or_else(|| lookup(Lang::En, key))
        .unwrap_or(role)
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
    fn tour_strings_are_localized_and_fallback_works() {
        assert_eq!(tr(Lang::En, TOUR_SHOW), "Show tour");
        assert_eq!(tr(Lang::Es, TOUR_SHOW), "Ver tour");
        assert_eq!(tr(Lang::En, TRAY_TOUR), "Show tour");
        assert_eq!(tr(Lang::Es, TRAY_TOUR), "Ver tour");
        assert_eq!(tr(Lang::En, TOUR_BACK), "Back");
        assert_eq!(tr(Lang::Es, TOUR_BACK), "Atrás");
        assert_eq!(tr(Lang::En, TOUR_NEXT), "Next");
        assert_eq!(tr(Lang::Es, TOUR_NEXT), "Siguiente");
        assert_eq!(tr(Lang::En, TOUR_FINISH), "Finish");
        assert_eq!(tr(Lang::Es, TOUR_FINISH), "Finalizar");
        assert_eq!(tr(Lang::En, TOUR_SKIP), "Skip");
        assert_eq!(tr(Lang::Es, TOUR_SKIP), "Omitir");
        assert_eq!(tr(Lang::En, TOUR_CLOSE), "Close");
        assert_eq!(tr(Lang::Es, TOUR_CLOSE), "Cerrar");
        assert_eq!(
            tr_fmt2(Lang::En, TOUR_PROGRESS_FORMAT, "1", "5"),
            "Step 1 of 5"
        );
        assert_eq!(
            tr_fmt2(Lang::Es, TOUR_PROGRESS_FORMAT, "1", "5"),
            "Paso 1 de 5"
        );
        assert_eq!(tr(Lang::En, TOUR_STEP1_TITLE), "Pick any colour on screen");
        assert_eq!(tr(Lang::Es, TOUR_STEP1_TITLE), "Elige cualquier color en pantalla");
        assert_eq!(tr(Lang::En, TOUR_STEP3_TITLE), "Harmony: build from a reference");
        assert_eq!(tr(Lang::Es, TOUR_STEP3_TITLE), "Armonía: crea desde una referencia");
        assert_eq!(tr(Lang::En, TOUR_STEP4_TITLE), "Settings and the colour picker");
        assert_eq!(tr(Lang::Es, TOUR_STEP4_TITLE), "Ajustes y selector de color");
        assert_eq!(tr(Lang::En, TOUR_STEP5_TITLE), "You're ready to pick");
        assert_eq!(tr(Lang::Es, TOUR_STEP5_TITLE), "Listo para elegir");
        for key in [
            TOUR_PROGRESS_FORMAT,
            TOUR_BACK,
            TOUR_NEXT,
            TOUR_FINISH,
            TOUR_SKIP,
            TOUR_CLOSE,
            TOUR_SHOW,
            TOUR_STEP1_TITLE,
            TOUR_STEP1_BODY,
            TOUR_STEP1_TIP1,
            TOUR_STEP1_TIP2,
            TOUR_STEP1_TIP3,
            TOUR_STEP2_TITLE,
            TOUR_STEP2_BODY,
            TOUR_STEP2_TIP1,
            TOUR_STEP2_TIP2,
            TOUR_STEP2_TIP3,
            TOUR_STEP3_TITLE,
            TOUR_STEP3_BODY,
            TOUR_STEP3_TIP1,
            TOUR_STEP3_TIP2,
            TOUR_STEP3_TIP3,
            TOUR_STEP4_TITLE,
            TOUR_STEP4_BODY,
            TOUR_STEP4_TIP1,
            TOUR_STEP4_TIP2,
            TOUR_STEP4_TIP3,
            TOUR_STEP5_TITLE,
            TOUR_STEP5_BODY,
            TOUR_STEP5_TIP1,
            TOUR_STEP5_TIP2,
            TOUR_STEP5_TIP3,
        ] {
            assert!(lookup(Lang::En, key).is_some(), "missing EN for {key}");
            assert!(lookup(Lang::Es, key).is_some(), "missing ES for {key}");
        }
        assert_eq!(tr(Lang::Es, "tour.missing"), "tour.missing");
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
        assert_eq!(
            tr(Lang::En, OVERLAY_HINT_PICKER_MENUS),
            "Picker · Hold Alt: menus"
        );
        assert_eq!(
            tr(Lang::Es, OVERLAY_HINT_PICKER_MENUS),
            "Selector · Alt: menús"
        );
        assert_eq!(
            tr(Lang::En, OVERLAY_HINT_HARMONY_MENUS),
            "Harmony · Hold Alt: menus"
        );
        assert_eq!(
            tr(Lang::Es, OVERLAY_HINT_HARMONY_MENUS),
            "Armonía · Alt: menús"
        );
        assert_eq!(tr(Lang::En, OVERLAY_COPIED), "Copied");
        assert_eq!(tr(Lang::Es, OVERLAY_COPIED), "Copiado");
        assert_eq!(tr(Lang::En, OVERLAY_COPY_FAILED), "Copy failed");
        assert_eq!(tr(Lang::Es, OVERLAY_COPY_FAILED), "Error al copiar");
        for key in [
            OVERLAY_HINT,
            OVERLAY_HINT_PICKER_MENUS,
            OVERLAY_HINT_HARMONY_MENUS,
            OVERLAY_COPIED,
            OVERLAY_COPY_FAILED,
        ] {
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
            tr(Lang::En, OVERLAY_PALETTE_HINT),
            "Tab palette · arrows · Enter copy · H: harmony · Esc close · Alt: menus"
        );
        assert_eq!(
            tr(Lang::Es, OVERLAY_PALETTE_HINT),
            "Tab paleta · flechas · Intro copiar · H: armonía · Esc cerrar · Alt: menús"
        );
        assert_eq!(
            tr(Lang::En, OVERLAY_PALETTE_EMPTY),
            "This palette has no colours yet"
        );
        assert_eq!(
            tr(Lang::Es, OVERLAY_PALETTE_EMPTY),
            "Esta paleta aún no tiene colores"
        );
        assert_eq!(
            tr(Lang::En, OVERLAY_PALETTE_COPY_FAILED),
            "Could not copy the colour"
        );
        assert_eq!(
            tr(Lang::Es, OVERLAY_PALETTE_COPY_FAILED),
            "No se pudo copiar el color"
        );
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
            OVERLAY_PALETTE_TARGET_FORMAT,
            OVERLAY_PALETTE_TARGET_COLOR_FORMAT,
            OVERLAY_PALETTE_HINT,
            OVERLAY_PALETTE_EMPTY,
            OVERLAY_PALETTE_COPY_FAILED,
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
        assert_eq!(tr(Lang::En, PALETTES_EMPTY), "No palettes yet — create one with New.");
        assert_eq!(tr(Lang::Es, PALETTES_EMPTY), "Aún no hay paletas: crea una con Nueva.");
        assert_eq!(tr(Lang::En, PALETTES_NEW), "New");
        assert_eq!(tr(Lang::Es, PALETTES_NEW), "Nueva");
        assert_eq!(tr(Lang::En, PALETTES_PREV_PAGE), "Previous page");
        assert_eq!(tr(Lang::Es, PALETTES_PREV_PAGE), "Página anterior");
        assert_eq!(tr(Lang::En, PALETTES_NEXT_PAGE), "Next page");
        assert_eq!(tr(Lang::Es, PALETTES_NEXT_PAGE), "Página siguiente");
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
            PALETTES_PREV_PAGE,
            PALETTES_NEXT_PAGE,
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
        for key in [
            HISTORY_CLEAR_CONFIRM,
            HISTORY_EMPTY_ACTION_FORMAT,
            HISTORY_COPY_HINT,
            PALETTES_DELETE_CONFIRM,
            PALETTES_TARGET_HINT,
            PALETTES_COLORS_TITLE_TARGET_FORMAT,
            PALETTES_COPY_HINT,
            PALETTES_PAGE_FORMAT,
        ] {
            assert!(lookup(Lang::En, key).is_some(), "missing EN for {key}");
            assert!(lookup(Lang::Es, key).is_some(), "missing ES for {key}");
        }
        assert_eq!(tr(Lang::Es, "ux.missing"), "ux.missing");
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
            "tray.quick_palette",
            "tray.palette_hotkey_conflict",
            "palette_hotkey.label",
            "palette_hotkey.hint",
            "palette_hotkey.disable",
            "palette_hotkey.disabled",
            "quick_palette.title_format",
            "quick_palette.title_color_format",
            "quick_palette.empty",
            "quick_palette.hint",
            "quick_palette.copy_failed",
            "overlay.palette.name_format",
            "overlay.palette.color_format",
            "overlay.palette.switch_hint",
            "hotkey.error.pick_conflict",
        ] {
            assert!(lookup(Lang::En, obsolete).is_none(), "obsolete EN key {obsolete}");
            assert!(lookup(Lang::Es, obsolete).is_none(), "obsolete ES key {obsolete}");
        }
    }

    #[test]
    fn harmony_strings_scheme_names_and_role_labels_are_localized_with_fallback() {
        use crate::color_engine::HarmonyScheme;

        for scheme in HarmonyScheme::ALL {
            let key = harmony_scheme_key(scheme);
            assert!(lookup(Lang::En, key).is_some(), "missing EN scheme {key}");
            assert!(lookup(Lang::Es, key).is_some(), "missing ES scheme {key}");
            let en = harmony_scheme_name(Lang::En, scheme);
            let es = harmony_scheme_name(Lang::Es, scheme);
            assert!(!en.is_empty() && !es.is_empty());
            assert_ne!(en, scheme.id());
            assert_ne!(es, scheme.id());
        }
        assert_eq!(
            harmony_scheme_name(Lang::En, HarmonyScheme::Complementary),
            "Complementary"
        );
        assert_eq!(
            harmony_scheme_name(Lang::Es, HarmonyScheme::Complementary),
            "Complementario"
        );
        assert_eq!(
            harmony_scheme_name(Lang::En, HarmonyScheme::TonalRamp),
            "Tonal ramp"
        );
        assert_eq!(
            harmony_scheme_name(Lang::Es, HarmonyScheme::TonalRamp),
            "Rampa tonal"
        );

        assert_eq!(harmony_role_key("Base"), Some("overlay.harmony.role.base"));
        assert_eq!(harmony_role_key("Unknown Role"), None);
        assert_eq!(harmony_role_label(Lang::En, "Base"), "Base");
        assert_eq!(harmony_role_label(Lang::Es, "Base"), "Base");
        assert_eq!(harmony_role_label(Lang::En, "On-Base Light"), "On-base light");
        assert_eq!(harmony_role_label(Lang::Es, "On-Base Light"), "Sobre base claro");
        assert_eq!(harmony_role_label(Lang::En, "Unknown Role"), "Unknown Role");
        for (role, key) in HARMONY_ROLE_LABELS {
            assert!(!role.is_empty());
            assert!(lookup(Lang::En, key).is_some(), "missing EN role {key}");
            assert!(lookup(Lang::Es, key).is_some(), "missing ES role {key}");
            assert_ne!(harmony_role_label(Lang::En, role), "");
            assert_ne!(harmony_role_label(Lang::Es, role), "");
        }

        for key in [
            OVERLAY_HARMONY_HINT,
            OVERLAY_HARMONY_TITLE,
            OVERLAY_HARMONY_SUBTITLE,
            OVERLAY_HARMONY_REFERENCE,
            OVERLAY_HARMONY_REFERENCE_HINT,
            OVERLAY_HARMONY_COPY_REFERENCE,
            OVERLAY_HARMONY_ADD_REFERENCE,
            OVERLAY_HARMONY_ADD_ALL,
            OVERLAY_HARMONY_ADD_ALL_FORMAT,
            OVERLAY_HARMONY_GAMUT_OK,
            OVERLAY_HARMONY_GAMUT_MAPPED,
            OVERLAY_HARMONY_REFERENCE_ADDED_FORMAT,
            OVERLAY_HARMONY_REFERENCE_ALREADY_FORMAT,
            OVERLAY_HARMONY_REFERENCE_FULL_FORMAT,
            OVERLAY_HARMONY_SCHEME_FORMAT,
            OVERLAY_HARMONY_ADDED_FORMAT,
            OVERLAY_HARMONY_SKIPPED_FORMAT,
            OVERLAY_HARMONY_ALL_PRESENT_FORMAT,
            OVERLAY_HARMONY_FULL_SKIPPED_FORMAT,
            OVERLAY_HARMONY_WCAG_AA,
            OVERLAY_HARMONY_WCAG_AAA,
        ] {
            assert!(lookup(Lang::En, key).is_some(), "missing EN for {key}");
            assert!(lookup(Lang::Es, key).is_some(), "missing ES for {key}");
        }
        assert_eq!(
            tr(Lang::En, OVERLAY_HARMONY_HINT),
            "Tab scheme · arrows ref. · Enter copy · A add all · H/Esc back · Alt: menus"
        );
        assert_eq!(
            tr(Lang::Es, OVERLAY_HARMONY_HINT),
            "Tab esquema · flechas ref. · Intro copiar · A añadir · H/Esc volver · Alt: menús"
        );
        assert_eq!(tr(Lang::En, OVERLAY_HARMONY_TITLE), "Harmony");
        assert_eq!(tr(Lang::Es, OVERLAY_HARMONY_TITLE), "Armonía");
        assert_eq!(tr(Lang::En, OVERLAY_HARMONY_REFERENCE), "Reference");
        assert_eq!(tr(Lang::Es, OVERLAY_HARMONY_COPY_REFERENCE), "Copiar referencia");
        assert_eq!(tr_fmt(Lang::En, OVERLAY_HARMONY_ADD_ALL_FORMAT, "Default"), "Add all to Default");
        assert_eq!(tr_fmt(Lang::Es, OVERLAY_HARMONY_ADD_ALL_FORMAT, "Default"), "Añadir todo a Default");
        assert_eq!(tr(Lang::En, OVERLAY_HARMONY_GAMUT_OK), "sRGB gamut");
        assert_eq!(tr(Lang::Es, OVERLAY_HARMONY_GAMUT_MAPPED), "Gama ajustada");
        assert_eq!(tr_fmt2(Lang::En, OVERLAY_HARMONY_REFERENCE_ADDED_FORMAT, "#7c5cff", "Default"), "Added #7c5cff to Default");
        assert_eq!(tr_fmt2(Lang::Es, OVERLAY_HARMONY_REFERENCE_ALREADY_FORMAT, "#7c5cff", "Default"), "#7c5cff ya está en Default");
        assert_eq!(tr_fmt(Lang::En, OVERLAY_HARMONY_REFERENCE_FULL_FORMAT, "Default"), "Default is full");
        assert_eq!(
            tr_fmt2(Lang::En, OVERLAY_HARMONY_SCHEME_FORMAT, "Complementary", "1"),
            "Complementary · 1/10"
        );
        assert_eq!(
            tr_fmt2(Lang::Es, OVERLAY_HARMONY_SCHEME_FORMAT, "Complementario", "1"),
            "Complementario · 1/10"
        );
        assert_eq!(
            tr_fmt2(Lang::En, OVERLAY_HARMONY_ADDED_FORMAT, "3", "Default"),
            "Added 3 colours to Default"
        );
        assert_eq!(
            tr_fmt2(Lang::Es, OVERLAY_HARMONY_ADDED_FORMAT, "3", "Default"),
            "Añadidos 3 colores a Default"
        );
        assert_eq!(
            tr_fmt(Lang::En, OVERLAY_HARMONY_SKIPPED_FORMAT, "2"),
            "2 skipped"
        );
        assert_eq!(
            tr_fmt(Lang::En, OVERLAY_HARMONY_ALL_PRESENT_FORMAT, "Default"),
            "All colours are already in Default"
        );
        assert_eq!(
            tr_fmt2(Lang::En, OVERLAY_HARMONY_FULL_SKIPPED_FORMAT, "Default", "2"),
            "Default is full · 2 skipped"
        );
        assert_eq!(tr(Lang::En, OVERLAY_HARMONY_WCAG_AA), "AA");
        assert_eq!(tr(Lang::Es, OVERLAY_HARMONY_WCAG_AAA), "AAA");
        assert_eq!(tr(Lang::En, "overlay.harmony.missing"), "overlay.harmony.missing");
    }

    #[test]
    fn color_picker_strings_are_localized_and_fallback_works() {
        assert_eq!(tr(Lang::En, PICKER_TITLE), "Colour picker");
        assert_eq!(tr(Lang::Es, PICKER_TITLE), "Selector de color");
        assert_eq!(tr(Lang::En, PICKER_CURRENT), "Current");
        assert_eq!(tr(Lang::Es, PICKER_CURRENT), "Actual");
        assert_eq!(tr(Lang::En, PICKER_NEW), "New");
        assert_eq!(tr(Lang::Es, PICKER_NEW), "Nuevo");
        assert_eq!(tr(Lang::En, PICKER_PREVIEW), "Preview");
        assert_eq!(tr(Lang::Es, PICKER_PREVIEW), "Vista previa");
        assert_eq!(tr(Lang::En, PICKER_MODE_OKLCH), "OKLCH");
        assert_eq!(tr(Lang::En, PICKER_MODE_HSV), "HSV");
        assert_eq!(tr(Lang::En, PICKER_OKLCH), "OKLCH");
        assert_eq!(tr(Lang::En, PICKER_HUE), "Hue");
        assert_eq!(tr(Lang::Es, PICKER_HUE), "Tono");
        assert_eq!(
            tr(Lang::En, PICKER_FIELD_OKLCH),
            "Lightness / Chroma"
        );
        assert_eq!(
            tr(Lang::Es, PICKER_FIELD_OKLCH),
            "Luminosidad / Cromo"
        );
        assert_eq!(
            tr(Lang::En, PICKER_FIELD_HSV),
            "Saturation / Value"
        );
        assert_eq!(
            tr(Lang::Es, PICKER_FIELD_HSV),
            "Saturación / Valor"
        );
        assert_eq!(tr(Lang::En, PICKER_INVALID_HEX), "Invalid HEX — use #rrggbb.");
        assert_eq!(
            tr(Lang::Es, PICKER_INVALID_HEX),
            "HEX no válido: usa #rrggbb."
        );
        assert_eq!(
            tr(Lang::En, PICKER_HINT),
            "Drag or arrows · Enter applies · Esc cancels"
        );
        assert_eq!(
            tr(Lang::Es, PICKER_HINT),
            "Arrastra o flechas · Intro aplica · Esc cancela"
        );
        assert_eq!(tr(Lang::En, PICKER_OPEN), "Open colour picker");
        assert_eq!(tr(Lang::Es, PICKER_OPEN), "Abrir selector de color");
        assert_eq!(tr(Lang::En, PICKER_CLOSE), "Close");
        assert_eq!(tr(Lang::Es, PICKER_CLOSE), "Cerrar");
        for key in [
            PICKER_TITLE,
            PICKER_CLOSE,
            PICKER_OPEN,
            PICKER_MODE_OKLCH,
            PICKER_MODE_HSV,
            PICKER_CURRENT,
            PICKER_NEW,
            PICKER_PREVIEW,
            PICKER_OKLCH,
            PICKER_INVALID_HEX,
            PICKER_HINT,
            PICKER_FIELD_OKLCH,
            PICKER_FIELD_HSV,
            PICKER_HUE,
        ] {
            assert!(lookup(Lang::En, key).is_some(), "missing EN for {key}");
            assert!(lookup(Lang::Es, key).is_some(), "missing ES for {key}");
        }
        assert_eq!(tr(Lang::Es, "picker.missing"), "picker.missing");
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

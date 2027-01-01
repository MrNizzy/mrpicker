//! Modeless settings window: a calm, custom-drawn card layout that follows
//! rustyfiles' look palette and keeps every setting keyboard-accessible.

use crate::color::Rgb;
use crate::format::{ColorFormat, format_palette_color, format_samples};
use crate::history::HISTORY_LIMIT;
use crate::i18n::{self, Lang, LanguageChoice};
use crate::look::SettingsPalette;
use crate::palettes::{MAX_NAME_LEN, MAX_PALETTES, PaletteError, PaletteStore};
pub use crate::ui::UiRect;

pub const CLIENT_W: i32 = 560;
pub const CLIENT_H: i32 = 700;

pub const FOCUS_RECORDER: usize = 0;
pub const FOCUS_FORMAT_HEX: usize = 1;
pub const FOCUS_FORMAT_RGB: usize = 2;
pub const FOCUS_FORMAT_HSL: usize = 3;
pub const FOCUS_AUTOSTART: usize = 4;
pub const FOCUS_LANG_SYSTEM: usize = 5;
pub const FOCUS_LANG_ENGLISH: usize = 6;
pub const FOCUS_LANG_SPANISH: usize = 7;
pub const FOCUS_CLEAR_HISTORY: usize = 8;
pub const CONTROL_COUNT: usize = 9;
pub const FOCUS_TAB_GENERAL: usize = 9;
pub const FOCUS_TAB_PALETTES: usize = 10;
pub const FOCUS_HISTORY_GRID: usize = 11;
pub const FOCUS_SHOW_TOUR: usize = 12;
pub const GENERAL_FOCUS_ORDER: [usize; 13] = [
    FOCUS_TAB_GENERAL,
    FOCUS_TAB_PALETTES,
    FOCUS_RECORDER,
    FOCUS_FORMAT_HEX,
    FOCUS_FORMAT_RGB,
    FOCUS_FORMAT_HSL,
    FOCUS_AUTOSTART,
    FOCUS_LANG_SYSTEM,
    FOCUS_LANG_ENGLISH,
    FOCUS_LANG_SPANISH,
    FOCUS_HISTORY_GRID,
    FOCUS_CLEAR_HISTORY,
    FOCUS_SHOW_TOUR,
];

pub const HISTORY_COLUMNS: usize = 5;
pub const HISTORY_ROWS: usize = 4;

pub const PALETTE_COLUMNS: usize = 4;
pub const PALETTE_ROWS: usize = 5;
pub const COLOR_COLUMNS: usize = 8;
pub const COLOR_ROWS: usize = 4;
pub const COLOR_PAGE_SIZE: usize = COLOR_COLUMNS * COLOR_ROWS;

/// Outer rounded window shell painted inside the client bounds.
pub fn window_shell_rect() -> UiRect {
    UiRect::new(6, 6, 548, 688)
}

pub fn header_logo_rect() -> UiRect {
    UiRect::new(24, 16, 52, 52)
}

pub fn header_icon_rect() -> UiRect {
    UiRect::new(34, 26, 32, 32)
}

pub fn header_title_rect() -> UiRect {
    UiRect::new(88, 26, 244, 32)
}

pub fn header_subtitle_rect() -> UiRect {
    UiRect::new(88, 58, 244, 16)
}

pub fn tab_general_rect() -> UiRect {
    UiRect::new(340, 24, 94, 34)
}

pub fn tab_palettes_rect() -> UiRect {
    UiRect::new(440, 24, 96, 34)
}

/// Pill track backing the segmented General/Palettes tabs.
pub fn tabs_track_rect() -> UiRect {
    let left = tab_general_rect().left;
    let right = tab_palettes_rect().right();
    UiRect::new(left - 4, 20, right - left + 8, 42)
}

pub fn header_accent_rect() -> UiRect {
    UiRect::new(24, 78, 52, 2)
}

pub fn header_line_rect() -> UiRect {
    UiRect::new(84, 79, 452, 1)
}

pub fn hotkey_card_rect() -> UiRect {
    UiRect::new(28, 88, 504, 94)
}

pub fn hotkey_title_rect() -> UiRect {
    UiRect::new(44, 98, 472, 16)
}

pub fn recorder_rect() -> UiRect {
    UiRect::new(44, 118, 472, 38)
}

pub fn hotkey_message_rect() -> UiRect {
    UiRect::new(44, 160, 472, 18)
}

pub fn format_card_rect() -> UiRect {
    UiRect::new(28, 190, 504, 118)
}

pub fn format_title_rect() -> UiRect {
    UiRect::new(44, 200, 352, 18)
}

/// Horizontal expressive format option pills.
pub fn format_row_rect(index: usize) -> UiRect {
    UiRect::new(44 + index as i32 * 160, 228, 152, 70)
}

pub fn format_indicator_rect(index: usize) -> UiRect {
    let row = format_row_rect(index);
    UiRect::new(row.right() - 26, row.top + 12, 14, 14)
}

pub fn format_name_rect(index: usize) -> UiRect {
    let row = format_row_rect(index);
    UiRect::new(row.left + 14, row.top + 10, row.width - 46, 18)
}

pub fn format_sample_rect(index: usize) -> UiRect {
    let row = format_row_rect(index);
    UiRect::new(row.left + 14, row.top + 32, row.width - 28, 22)
}

pub fn format_preview_rect() -> UiRect {
    UiRect::new(410, 200, 106, 22)
}

pub fn behaviour_card_rect() -> UiRect {
    UiRect::new(28, 316, 246, 88)
}

pub fn behaviour_title_rect() -> UiRect {
    UiRect::new(44, 326, 214, 16)
}

pub fn toggle_rect() -> UiRect {
    UiRect::new(44, 354, 48, 28)
}

pub fn autostart_label_rect() -> UiRect {
    UiRect::new(100, 354, 158, 28)
}

pub fn autostart_hit_rect() -> UiRect {
    UiRect::new(44, 348, 214, 40)
}

pub fn language_card_rect() -> UiRect {
    UiRect::new(286, 316, 246, 88)
}

pub fn language_title_rect() -> UiRect {
    UiRect::new(302, 326, 214, 16)
}

pub fn language_segment_rect(index: usize) -> UiRect {
    UiRect::new(302 + index as i32 * 72, 354, 68, 32)
}

/// Pill track backing the language segmented control.
pub fn language_track_rect() -> UiRect {
    let first = language_segment_rect(0);
    let last = language_segment_rect(2);
    UiRect::new(first.left - 4, first.top - 4, last.right() - first.left + 8, 40)
}

pub fn history_card_rect() -> UiRect {
    UiRect::new(28, 412, 504, 176)
}

pub fn history_title_rect() -> UiRect {
    UiRect::new(44, 420, 240, 18)
}

pub fn clear_history_rect() -> UiRect {
    UiRect::new(364, 416, 152, 30)
}

/// Repeat entry point for the onboarding tour, in the gap below History.
pub fn show_tour_rect() -> UiRect {
    UiRect::new(392, 592, 124, 30)
}

pub fn history_helper_rect() -> UiRect {
    UiRect::new(44, 444, 316, 16)
}

pub fn history_grid_rect() -> UiRect {
    UiRect::new(44, 464, 472, 110)
}

pub fn history_tile_rect(index: usize) -> UiRect {
    let column = (index % HISTORY_COLUMNS) as i32;
    let row = (index / HISTORY_COLUMNS) as i32;
    UiRect::new(44 + column * 96, 464 + row * 28, 88, 26)
}

pub fn history_tile_swatch_rect(index: usize) -> UiRect {
    let tile = history_tile_rect(index);
    UiRect::new(tile.left + 7, tile.top + 6, 14, 14)
}

pub fn history_tile_label_rect(index: usize) -> UiRect {
    let tile = history_tile_rect(index);
    UiRect::new(tile.left + 27, tile.top, tile.width - 32, tile.height)
}

pub fn footer_line_rect() -> UiRect {
    UiRect::new(28, 628, 504, 1)
}

pub fn about_line_rect() -> UiRect {
    UiRect::new(28, 636, 504, 18)
}

pub fn about_desc_rect() -> UiRect {
    UiRect::new(28, 654, 504, 16)
}

pub fn status_line_rect() -> UiRect {
    UiRect::new(28, 674, 504, 18)
}

pub fn palettes_card_rect() -> UiRect {
    UiRect::new(28, 88, 504, 262)
}

pub fn palettes_title_rect() -> UiRect {
    UiRect::new(44, 96, 300, 18)
}

pub fn palette_new_rect() -> UiRect {
    UiRect::new(44, 118, 88, 30)
}

pub fn palette_rename_rect() -> UiRect {
    UiRect::new(140, 118, 98, 30)
}

pub fn palette_delete_rect() -> UiRect {
    UiRect::new(246, 118, 164, 30)
}

pub fn palette_name_field_rect() -> UiRect {
    UiRect::new(44, 152, 336, 30)
}

pub fn palette_name_save_rect() -> UiRect {
    UiRect::new(388, 152, 64, 30)
}

pub fn palette_name_cancel_rect() -> UiRect {
    UiRect::new(458, 152, 58, 30)
}

pub fn palette_info_rect() -> UiRect {
    UiRect::new(44, 152, 472, 30)
}

pub fn palettes_target_hint_rect() -> UiRect {
    UiRect::new(44, 188, 472, 16)
}

pub fn palette_list_rect() -> UiRect {
    UiRect::new(44, 212, 472, 128)
}

pub fn palette_empty_rect() -> UiRect {
    palette_list_rect()
}

pub fn palette_chip_rect(index: usize) -> UiRect {
    let column = (index % PALETTE_COLUMNS) as i32;
    let row = (index / PALETTE_COLUMNS) as i32;
    UiRect::new(44 + column * 119, 212 + row * 26, 115, 24)
}

pub fn palette_chip_label_rect(index: usize) -> UiRect {
    let chip = palette_chip_rect(index);
    UiRect::new(chip.left + 6, chip.top, 61, chip.height)
}

pub fn palette_chip_count_rect(index: usize) -> UiRect {
    let chip = palette_chip_rect(index);
    UiRect::new(chip.left + 93, chip.top, 16, chip.height)
}

pub fn palette_chip_dot_rect(index: usize) -> UiRect {
    let chip = palette_chip_rect(index);
    UiRect::new(chip.left + 110, chip.top + 10, 4, 4)
}

pub fn palette_chip_target_rect(index: usize) -> UiRect {
    let chip = palette_chip_rect(index);
    UiRect::new(chip.left + 70, chip.top + 5, 39, 14)
}

pub fn color_card_rect() -> UiRect {
    UiRect::new(28, 358, 504, 262)
}

pub fn color_title_rect() -> UiRect {
    UiRect::new(44, 366, 472, 18)
}

pub fn color_grid_rect() -> UiRect {
    UiRect::new(44, 388, 472, 126)
}

pub fn color_empty_rect() -> UiRect {
    color_grid_rect()
}

/// Rect of the tile at page-local `slot` (0..=31) in the 8x4 colour grid.
pub fn color_tile_rect(slot: usize) -> UiRect {
    let column = (slot % COLOR_COLUMNS) as i32;
    let row = (slot / COLOR_COLUMNS) as i32;
    UiRect::new(44 + column * 59, 388 + row * 32, 55, 30)
}

pub fn color_tile_swatch_rect(slot: usize) -> UiRect {
    let tile = color_tile_rect(slot);
    UiRect::new(tile.left + 5, tile.top + 3, 45, 12)
}

pub fn color_tile_label_rect(slot: usize) -> UiRect {
    let tile = color_tile_rect(slot);
    UiRect::new(tile.left + 2, tile.top + 15, 51, 14)
}

pub fn color_page_prev_rect() -> UiRect {
    UiRect::new(44, 520, 30, 26)
}

pub fn color_page_label_rect() -> UiRect {
    UiRect::new(80, 520, 100, 26)
}

pub fn color_page_next_rect() -> UiRect {
    UiRect::new(186, 520, 30, 26)
}

/// Clickable colour preview/icon button that opens the ColorPicker popover.
pub fn color_picker_button_rect() -> UiRect {
    UiRect::new(44, 550, 30, 30)
}

pub fn hex_field_rect() -> UiRect {
    UiRect::new(80, 550, 118, 30)
}

pub fn color_primary_rect() -> UiRect {
    UiRect::new(204, 550, 104, 30)
}

pub fn color_remove_rect() -> UiRect {
    UiRect::new(314, 550, 58, 30)
}

pub fn color_move_left_rect() -> UiRect {
    UiRect::new(378, 550, 64, 30)
}

pub fn color_move_right_rect() -> UiRect {
    UiRect::new(448, 550, 68, 30)
}

pub fn palette_hint_rect() -> UiRect {
    UiRect::new(44, 586, 472, 16)
}

pub fn palette_copy_hint_rect() -> UiRect {
    UiRect::new(44, 604, 472, 14)
}

pub const TOUR_STEP_COUNT: usize = 5;
pub const TOUR_FOCUS_BACK: usize = 0;
pub const TOUR_FOCUS_PRIMARY: usize = 1;
pub const TOUR_FOCUS_SKIP: usize = 2;
pub const TOUR_FOCUS_COUNT: usize = 3;
/// Single focus-order authority for the tour footer; the first entry is the
/// initial focus and Tab/Shift+Tab cycle through this array.
pub const TOUR_FOCUS_ORDER: [usize; TOUR_FOCUS_COUNT] =
    [TOUR_FOCUS_PRIMARY, TOUR_FOCUS_SKIP, TOUR_FOCUS_BACK];

/// Full-client dimming scrim behind the modal card.
pub fn tour_scrim_rect() -> UiRect {
    UiRect::new(0, 0, CLIENT_W, CLIENT_H)
}

pub fn tour_card_rect() -> UiRect {
    UiRect::new(20, 48, 520, 604)
}

pub fn tour_progress_rect() -> UiRect {
    UiRect::new(44, 64, 260, 18)
}

pub fn tour_dot_rect(index: usize) -> UiRect {
    UiRect::new(444 + index as i32 * 16, 68, 8, 8)
}

pub fn tour_illustration_rect() -> UiRect {
    UiRect::new(44, 90, 472, 196)
}

pub fn tour_title_rect() -> UiRect {
    UiRect::new(44, 296, 472, 34)
}

pub fn tour_body_rect() -> UiRect {
    UiRect::new(44, 334, 472, 102)
}

pub fn tour_tips_rect() -> UiRect {
    UiRect::new(44, 446, 472, 100)
}

pub fn tour_tip_row_rect(index: usize) -> UiRect {
    UiRect::new(58, 454 + index as i32 * 28, 444, 24)
}

pub fn tour_tip_text_rect(index: usize) -> UiRect {
    UiRect::new(74, 454 + index as i32 * 28, 428, 24)
}

pub fn tour_footer_line_rect() -> UiRect {
    UiRect::new(44, 558, 472, 1)
}

pub fn tour_skip_rect() -> UiRect {
    UiRect::new(44, 576, 108, 40)
}

pub fn tour_back_rect() -> UiRect {
    UiRect::new(268, 576, 112, 40)
}

pub fn tour_primary_rect() -> UiRect {
    UiRect::new(392, 576, 124, 40)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsTab {
    #[default]
    General,
    Palettes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteFocus {
    TabGeneral,
    TabPalettes,
    New,
    Rename,
    Delete,
    PaletteList,
    ColorGrid,
    PagePrev,
    PageNext,
    Hex,
    Primary,
    Remove,
    MoveLeft,
    MoveRight,
}

const PALETTE_FOCUS_ORDER: [PaletteFocus; 14] = [
    PaletteFocus::TabGeneral,
    PaletteFocus::TabPalettes,
    PaletteFocus::New,
    PaletteFocus::Rename,
    PaletteFocus::Delete,
    PaletteFocus::PaletteList,
    PaletteFocus::ColorGrid,
    PaletteFocus::PagePrev,
    PaletteFocus::PageNext,
    PaletteFocus::Hex,
    PaletteFocus::Primary,
    PaletteFocus::Remove,
    PaletteFocus::MoveLeft,
    PaletteFocus::MoveRight,
];

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TextBuffer {
    text: String,
}

pub const MAX_HEX_CHARS: usize = 7;

pub fn name_char_allowed(ch: char) -> bool {
    !ch.is_control()
}

pub fn hex_char_allowed(ch: char) -> bool {
    ch == '#' || ch.is_ascii_hexdigit()
}

impl TextBuffer {
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
        }
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    pub fn set(&mut self, text: &str) {
        self.text = text.to_string();
    }

    pub fn clear(&mut self) {
        self.text.clear();
    }

    pub fn char_count(&self) -> usize {
        self.text.chars().count()
    }

    pub fn push(&mut self, ch: char, max_chars: usize, allowed: fn(char) -> bool) -> bool {
        if self.text.chars().count() >= max_chars || !allowed(ch) {
            return false;
        }
        self.text.push(ch);
        true
    }

    pub fn backspace(&mut self) -> bool {
        self.text.pop().is_some()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameEditKind {
    New,
    Rename,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameEdit {
    pub kind: NameEditKind,
    pub buffer: TextBuffer,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalettesUi {
    pub selected_palette: Option<String>,
    pub selected_color: Option<usize>,
    pub page: usize,
    pub focus: PaletteFocus,
    pub name_edit: Option<NameEdit>,
    pub hex_text: TextBuffer,
}

pub fn color_page_count(color_len: usize) -> usize {
    color_len.div_ceil(COLOR_PAGE_SIZE).max(1)
}

pub fn color_page_for_index(index: usize) -> usize {
    index / COLOR_PAGE_SIZE
}

impl PalettesUi {
    pub fn new(store: &PaletteStore) -> Self {
        let selected_palette = store
            .active_palette()
            .map(|palette| palette.id.clone())
            .or_else(|| store.palettes.first().map(|palette| palette.id.clone()));
        let focus = if store.palettes.is_empty() {
            PaletteFocus::New
        } else {
            PaletteFocus::PaletteList
        };
        Self {
            selected_palette,
            selected_color: None,
            page: 0,
            focus,
            name_edit: None,
            hex_text: TextBuffer::default(),
        }
    }

    pub fn sync(&mut self, store: &PaletteStore) {
        let target = store
            .active_palette()
            .map(|palette| palette.id.clone())
            .or_else(|| store.palettes.first().map(|palette| palette.id.clone()));
        if self.selected_palette != target {
            self.selected_palette = target;
            self.selected_color = None;
            self.hex_text.clear();
            self.name_edit = None;
            self.page = 0;
        }
        let palette_valid = self
            .selected_palette
            .as_deref()
            .and_then(|id| store.palette_by_id(id))
            .is_some();
        if !palette_valid {
            self.selected_color = None;
            self.hex_text.clear();
            self.name_edit = None;
            self.page = 0;
        }
        let color_len = self
            .selected_palette(store)
            .map(|palette| palette.colors.len())
            .unwrap_or(0);
        let page_count = color_page_count(color_len);
        if self.page >= page_count {
            self.page = page_count - 1;
        }
        match self.selected_color {
            Some(index) if index >= color_len => {
                self.selected_color = None;
                self.hex_text.clear();
            }
            Some(index) => {
                let page = color_page_for_index(index);
                if self.page != page {
                    self.page = page;
                }
            }
            None => {}
        }
        if !palette_focus_enabled(self.focus, store, self) {
            self.focus = if store.palettes.is_empty() {
                PaletteFocus::New
            } else {
                PaletteFocus::PaletteList
            };
        }
    }

    pub fn selected_palette<'a>(&self, store: &'a PaletteStore) -> Option<&'a crate::palettes::Palette> {
        self.selected_palette
            .as_deref()
            .and_then(|id| store.palette_by_id(id))
    }
}

pub fn tab_hit_test(x: i32, y: i32) -> Option<SettingsTab> {
    if tab_general_rect().contains(x, y) {
        Some(SettingsTab::General)
    } else if tab_palettes_rect().contains(x, y) {
        Some(SettingsTab::Palettes)
    } else {
        None
    }
}

pub fn select_palette_at(ui: &mut PalettesUi, store: &mut PaletteStore, index: usize) -> bool {
    let Some(palette) = store.palettes.get(index).cloned() else {
        return false;
    };
    let changed_selection = ui.selected_palette.as_deref() != Some(palette.id.as_str());
    if changed_selection {
        ui.selected_palette = Some(palette.id.clone());
        ui.selected_color = None;
        ui.hex_text.clear();
        ui.page = 0;
    }
    ui.name_edit = None;
    let changed_active = store.active.as_deref() != Some(palette.id.as_str());
    if changed_active {
        let _ = store.set_active(&palette.id);
    }
    changed_selection || changed_active
}

pub fn select_color_at(ui: &mut PalettesUi, store: &PaletteStore, index: usize) -> bool {
    let Some(hex) = ui
        .selected_palette(store)
        .and_then(|palette| palette.colors.get(index))
        .cloned()
    else {
        return false;
    };
    ui.selected_color = Some(index);
    ui.hex_text.set(&hex);
    ui.page = color_page_for_index(index);
    true
}

pub fn palette_set_page(
    ui: &mut PalettesUi,
    store: &PaletteStore,
    page: usize,
) -> bool {
    let color_len = ui
        .selected_palette(store)
        .map(|palette| palette.colors.len())
        .unwrap_or(0);
    let page_count = color_page_count(color_len);
    let new_page = page.min(page_count - 1);
    if new_page == ui.page {
        return false;
    }
    ui.page = new_page;
    if let Some(index) = ui.selected_color
        && color_page_for_index(index) != new_page
    {
        ui.selected_color = None;
        ui.hex_text.clear();
    }
    true
}

pub fn palette_page_prev(ui: &mut PalettesUi, store: &PaletteStore) -> bool {
    if ui.page == 0 {
        return false;
    }
    palette_set_page(ui, store, ui.page - 1)
}

pub fn palette_page_next(ui: &mut PalettesUi, store: &PaletteStore) -> bool {
    let color_len = ui
        .selected_palette(store)
        .map(|palette| palette.colors.len())
        .unwrap_or(0);
    let page_count = color_page_count(color_len);
    if ui.page + 1 >= page_count {
        return false;
    }
    palette_set_page(ui, store, ui.page + 1)
}

pub fn palette_copy_value(hex: &str, format: ColorFormat) -> Option<String> {
    format_palette_color(hex, format).map(|(_, text)| text)
}

pub fn selected_color_copy_text(
    ui: &PalettesUi,
    store: &PaletteStore,
    format: ColorFormat,
) -> Option<String> {
    let palette = ui.selected_palette(store)?;
    let index = ui.selected_color?;
    let hex = palette.colors.get(index)?;
    palette_copy_value(hex, format)
}

pub fn palette_copied_status(lang: Lang, value: &str) -> String {
    i18n::tr_fmt(lang, i18n::HISTORY_COPIED_FORMAT, value)
}

pub fn palette_copy_failed_status(lang: Lang) -> &'static str {
    i18n::tr(lang, i18n::HISTORY_COPY_FAILED)
}

pub fn start_new_palette_edit(ui: &mut PalettesUi, suggested_name: &str) {
    ui.name_edit = Some(NameEdit {
        kind: NameEditKind::New,
        buffer: TextBuffer::new(suggested_name),
    });
}

pub fn start_rename_palette_edit(ui: &mut PalettesUi, store: &PaletteStore) -> bool {
    let Some(palette) = ui.selected_palette(store) else {
        return false;
    };
    let name = palette.name.clone();
    ui.name_edit = Some(NameEdit {
        kind: NameEditKind::Rename,
        buffer: TextBuffer::new(&name),
    });
    true
}

pub fn cancel_name_edit(ui: &mut PalettesUi) {
    ui.name_edit = None;
}

pub fn name_edit_push(ui: &mut PalettesUi, ch: char) -> bool {
    let Some(edit) = ui.name_edit.as_mut() else {
        return false;
    };
    edit.buffer.push(ch, MAX_NAME_LEN, name_char_allowed)
}

pub fn name_edit_backspace(ui: &mut PalettesUi) -> bool {
    let Some(edit) = ui.name_edit.as_mut() else {
        return false;
    };
    edit.buffer.backspace()
}

pub fn hex_push(ui: &mut PalettesUi, ch: char) -> bool {
    ui.hex_text.push(ch, MAX_HEX_CHARS, hex_char_allowed)
}

pub fn hex_backspace(ui: &mut PalettesUi) -> bool {
    ui.hex_text.backspace()
}

fn selected_palette_id(ui: &PalettesUi, store: &PaletteStore) -> Result<String, PaletteError> {
    let id = ui.selected_palette.clone().ok_or(PaletteError::NotFound)?;
    if store.palette_by_id(&id).is_none() {
        return Err(PaletteError::NotFound);
    }
    Ok(id)
}

pub fn ui_create_palette(
    store: &mut PaletteStore,
    ui: &mut PalettesUi,
    name: &str,
) -> Result<String, PaletteError> {
    let id = store.create(name)?;
    store.set_active(&id)?;
    ui.selected_palette = Some(id.clone());
    ui.selected_color = None;
    ui.page = 0;
    ui.hex_text.clear();
    ui.name_edit = None;
    ui.focus = PaletteFocus::PaletteList;
    Ok(id)
}

pub fn ui_rename_palette(
    store: &mut PaletteStore,
    ui: &mut PalettesUi,
    name: &str,
) -> Result<(), PaletteError> {
    let id = selected_palette_id(ui, store)?;
    store.rename(&id, name)?;
    ui.name_edit = None;
    Ok(())
}

pub fn ui_delete_selected_palette(
    store: &mut PaletteStore,
    ui: &mut PalettesUi,
) -> Result<(), PaletteError> {
    let id = selected_palette_id(ui, store)?;
    store.delete(&id)?;
    ui.name_edit = None;
    ui.selected_color = None;
    ui.page = 0;
    ui.hex_text.clear();
    ui.selected_palette = store
        .active
        .clone()
        .filter(|active| store.palette_by_id(active).is_some())
        .or_else(|| store.palettes.first().map(|palette| palette.id.clone()));
    if store.palettes.is_empty() {
        ui.focus = PaletteFocus::New;
    } else if !palette_focus_enabled(ui.focus, store, ui) {
        ui.focus = PaletteFocus::PaletteList;
    }
    Ok(())
}

pub fn palette_new_name_suggestion(store: &PaletteStore, lang: Lang) -> String {
    let next = store.palettes.len().saturating_add(1).to_string();
    let candidate = i18n::tr_fmt(lang, i18n::PALETTES_NEW_NAME_FORMAT, &next);
    candidate.chars().take(MAX_NAME_LEN).collect()
}

/// Persists a candidate palette store and returns it only when the write
/// succeeds. Callers keep their existing snapshot on error.
pub fn persist_palette_candidate(
    candidate: PaletteStore,
    save: impl FnOnce(&PaletteStore) -> std::io::Result<()>,
) -> std::io::Result<PaletteStore> {
    save(&candidate)?;
    Ok(candidate)
}

pub fn ui_add_color(
    store: &mut PaletteStore,
    ui: &mut PalettesUi,
    raw: &str,
) -> Result<usize, PaletteError> {
    let id = selected_palette_id(ui, store)?;
    if !store.add_color(&id, raw)? {
        return Err(PaletteError::DuplicateColor);
    }
    let palette = store.palette_by_id(&id).ok_or(PaletteError::NotFound)?;
    let index = palette.colors.len().saturating_sub(1);
    let hex = palette.colors[index].clone();
    ui.selected_color = Some(index);
    ui.hex_text.set(&hex);
    ui.page = color_page_for_index(index);
    Ok(index)
}

pub fn ui_update_color(
    store: &mut PaletteStore,
    ui: &mut PalettesUi,
    raw: &str,
) -> Result<usize, PaletteError> {
    let id = selected_palette_id(ui, store)?;
    let Some(index) = ui.selected_color else {
        return Err(PaletteError::OutOfRange);
    };
    store.update_color(&id, index, raw)?;
    let hex = store
        .palette_by_id(&id)
        .and_then(|palette| palette.colors.get(index))
        .cloned()
        .ok_or(PaletteError::OutOfRange)?;
    ui.hex_text.set(&hex);
    Ok(index)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorPrimaryOutcome {
    Added(usize),
    Updated(usize),
}

pub fn ui_primary_color(
    store: &mut PaletteStore,
    ui: &mut PalettesUi,
    raw: &str,
) -> Result<ColorPrimaryOutcome, PaletteError> {
    if ui.selected_color.is_some() {
        ui_update_color(store, ui, raw).map(ColorPrimaryOutcome::Updated)
    } else {
        ui_add_color(store, ui, raw).map(ColorPrimaryOutcome::Added)
    }
}

pub fn ui_remove_color(
    store: &mut PaletteStore,
    ui: &mut PalettesUi,
) -> Result<usize, PaletteError> {
    let id = selected_palette_id(ui, store)?;
    let Some(index) = ui.selected_color else {
        return Err(PaletteError::OutOfRange);
    };
    store.remove_color(&id, index)?;
    let colors_len = store
        .palette_by_id(&id)
        .map(|palette| palette.colors.len())
        .unwrap_or(0);
    if colors_len == 0 {
        ui.selected_color = None;
        ui.page = 0;
        ui.hex_text.clear();
    } else {
        let next = index.min(colors_len - 1);
        ui.selected_color = Some(next);
        ui.page = color_page_for_index(next);
        let hex = store
            .palette_by_id(&id)
            .and_then(|palette| palette.colors.get(next))
            .cloned()
            .unwrap_or_default();
        ui.hex_text.set(&hex);
    }
    Ok(index)
}

pub fn ui_move_color(
    store: &mut PaletteStore,
    ui: &mut PalettesUi,
    delta: i8,
) -> Result<usize, PaletteError> {
    let id = selected_palette_id(ui, store)?;
    let Some(from) = ui.selected_color else {
        return Err(PaletteError::OutOfRange);
    };
    let len = store
        .palette_by_id(&id)
        .map(|palette| palette.colors.len())
        .ok_or(PaletteError::NotFound)?;
    let target = from as isize + isize::from(delta);
    if target < 0 || target >= len as isize {
        return Err(PaletteError::OutOfRange);
    }
    let to = target as usize;
    store.move_color(&id, from, to)?;
    ui.selected_color = Some(to);
    ui.page = color_page_for_index(to);
    let hex = store
        .palette_by_id(&id)
        .and_then(|palette| palette.colors.get(to))
        .cloned()
        .ok_or(PaletteError::OutOfRange)?;
    ui.hex_text.set(&hex);
    Ok(to)
}

pub fn palette_focus_enabled(
    focus: PaletteFocus,
    store: &PaletteStore,
    ui: &PalettesUi,
) -> bool {
    let palette = ui.selected_palette(store);
    let color_len = palette.map(|palette| palette.colors.len()).unwrap_or(0);
    let page_count = color_page_count(color_len);
    match focus {
        PaletteFocus::TabGeneral | PaletteFocus::TabPalettes => true,
        PaletteFocus::New => store.palettes.len() < MAX_PALETTES,
        PaletteFocus::Rename | PaletteFocus::Delete => palette.is_some(),
        PaletteFocus::PaletteList => !store.palettes.is_empty(),
        PaletteFocus::ColorGrid => color_len > 0,
        PaletteFocus::PagePrev => palette.is_some() && ui.page > 0 && page_count > 1,
        PaletteFocus::PageNext => palette.is_some() && ui.page + 1 < page_count,
        PaletteFocus::Hex | PaletteFocus::Primary => palette.is_some(),
        PaletteFocus::Remove => {
            matches!(ui.selected_color, Some(index) if index < color_len)
        }
        PaletteFocus::MoveLeft => {
            matches!(ui.selected_color, Some(index) if index > 0 && index < color_len)
        }
        PaletteFocus::MoveRight => {
            matches!(ui.selected_color, Some(index) if index + 1 < color_len)
        }
    }
}

pub fn next_palette_focus(
    current: PaletteFocus,
    reverse: bool,
    store: &PaletteStore,
    ui: &PalettesUi,
) -> PaletteFocus {
    let Some(current_index) = PALETTE_FOCUS_ORDER.iter().position(|f| *f == current) else {
        return current;
    };
    let len = PALETTE_FOCUS_ORDER.len();
    let step = if reverse { len - 1 } else { 1 };
    let mut index = current_index;
    for _ in 0..len {
        index = (index + step) % len;
        let candidate = PALETTE_FOCUS_ORDER[index];
        if palette_focus_enabled(candidate, store, ui) {
            return candidate;
        }
    }
    current
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteNav {
    None,
    FocusChanged,
    SelectionChanged,
    SwitchTab(SettingsTab),
}

pub fn palette_arrow(
    ui: &mut PalettesUi,
    store: &mut PaletteStore,
    arrow: Arrow,
) -> PaletteNav {
    match ui.focus {
        PaletteFocus::TabGeneral | PaletteFocus::TabPalettes => match arrow {
            Arrow::Left | Arrow::Right => {
                let other = if ui.focus == PaletteFocus::TabGeneral {
                    SettingsTab::Palettes
                } else {
                    SettingsTab::General
                };
                PaletteNav::SwitchTab(other)
            }
            _ => PaletteNav::None,
        },
        PaletteFocus::PaletteList => {
            let len = store.palettes.len();
            if len == 0 {
                return PaletteNav::None;
            }
            let current = ui
                .selected_palette
                .as_deref()
                .and_then(|id| store.palette_index(id))
                .unwrap_or(0);
            let next = match arrow {
                Arrow::Left => (current + len - 1) % len,
                Arrow::Right => (current + 1) % len,
                Arrow::Up => current.saturating_sub(PALETTE_COLUMNS),
                Arrow::Down => (current + PALETTE_COLUMNS).min(len - 1),
            };
            if next != current && select_palette_at(ui, store, next) {
                PaletteNav::SelectionChanged
            } else {
                PaletteNav::None
            }
        }
        PaletteFocus::ColorGrid => {
            let color_len = ui
                .selected_palette(store)
                .map(|palette| palette.colors.len())
                .unwrap_or(0);
            if color_len == 0 {
                return PaletteNav::None;
            }
            let target = match ui.selected_color {
                None => match arrow {
                    Arrow::Left | Arrow::Up => color_len - 1,
                    Arrow::Right | Arrow::Down => 0,
                },
                Some(current) => match arrow {
                    Arrow::Left => {
                        if current == 0 {
                            color_len - 1
                        } else {
                            current - 1
                        }
                    }
                    Arrow::Right => {
                        if current + 1 >= color_len {
                            0
                        } else {
                            current + 1
                        }
                    }
                    Arrow::Up => current.saturating_sub(COLOR_COLUMNS),
                    Arrow::Down => (current + COLOR_COLUMNS).min(color_len - 1),
                },
            };
            if select_color_at(ui, store, target) {
                PaletteNav::SelectionChanged
            } else {
                PaletteNav::None
            }
        }
        _ => {
            let reverse = matches!(arrow, Arrow::Left | Arrow::Up);
            let next = next_palette_focus(ui.focus, reverse, store, ui);
            if next != ui.focus {
                ui.focus = next;
                PaletteNav::FocusChanged
            } else {
                PaletteNav::None
            }
        }
    }
}

pub fn palettes_hit_test(
    x: i32,
    y: i32,
    store: &PaletteStore,
    ui: &PalettesUi,
) -> HitTarget {
    if let Some(tab) = tab_hit_test(x, y) {
        return HitTarget::Tab(tab);
    }
    let palette = ui.selected_palette(store);
    let colors_len = palette.map(|palette| palette.colors.len()).unwrap_or(0);
    if store.palettes.len() < MAX_PALETTES && palette_new_rect().contains(x, y) {
        return HitTarget::PaletteNew;
    }
    if palette.is_some() && palette_rename_rect().contains(x, y) {
        return HitTarget::PaletteRename;
    }
    if palette.is_some() && palette_delete_rect().contains(x, y) {
        return HitTarget::PaletteDelete;
    }
    if ui.name_edit.is_some() {
        if palette_name_field_rect().contains(x, y) {
            return HitTarget::PaletteNameField;
        }
        if palette_name_save_rect().contains(x, y) {
            return HitTarget::PaletteNameSave;
        }
        if palette_name_cancel_rect().contains(x, y) {
            return HitTarget::PaletteNameCancel;
        }
    }
    for index in 0..store.palettes.len().min(MAX_PALETTES) {
        if palette_chip_rect(index).contains(x, y) {
            return HitTarget::PaletteChip(index);
        }
    }
    if palette.is_some() {
        let page_count = color_page_count(colors_len);
        if ui.page > 0 && color_page_prev_rect().contains(x, y) {
            return HitTarget::ColorPagePrev;
        }
        if ui.page + 1 < page_count && color_page_next_rect().contains(x, y) {
            return HitTarget::ColorPageNext;
        }
        let start = ui.page * COLOR_PAGE_SIZE;
        if start < colors_len {
            let visible = (colors_len - start).min(COLOR_PAGE_SIZE);
            for slot in 0..visible {
                if color_tile_rect(slot).contains(x, y) {
                    return HitTarget::ColorTile(start + slot);
                }
            }
        }
        if color_picker_button_rect().contains(x, y) {
            return HitTarget::ColorPickerButton;
        }
        if hex_field_rect().contains(x, y) {
            return HitTarget::HexField;
        }
        if color_primary_rect().contains(x, y) {
            return HitTarget::ColorPrimary;
        }
        if color_remove_rect().contains(x, y)
            && matches!(ui.selected_color, Some(index) if index < colors_len)
        {
            return HitTarget::ColorRemove;
        }
        if color_move_left_rect().contains(x, y)
            && matches!(ui.selected_color, Some(index) if index > 0 && index < colors_len)
        {
            return HitTarget::ColorMoveLeft;
        }
        if color_move_right_rect().contains(x, y)
            && matches!(ui.selected_color, Some(index) if index + 1 < colors_len)
        {
            return HitTarget::ColorMoveRight;
        }
    }
    HitTarget::None
}

pub fn palette_error_text(lang: Lang, error: PaletteError) -> &'static str {
    let key = match error {
        PaletteError::NotFound => i18n::PALETTES_ERROR_NOT_FOUND,
        PaletteError::NameEmpty => i18n::PALETTES_ERROR_NAME_EMPTY,
        PaletteError::NameTooLong => i18n::PALETTES_ERROR_NAME_TOO_LONG,
        PaletteError::TooManyPalettes => i18n::PALETTES_ERROR_TOO_MANY_PALETTES,
        PaletteError::TooManyColors => i18n::PALETTES_ERROR_TOO_MANY_COLORS,
        PaletteError::InvalidColor => i18n::PALETTES_ERROR_INVALID_COLOR,
        PaletteError::DuplicateColor => i18n::PALETTES_ERROR_DUPLICATE_COLOR,
        PaletteError::OutOfRange => i18n::PALETTES_ERROR_OUT_OF_RANGE,
        PaletteError::LastPalette => i18n::PALETTES_ERROR_LAST_PALETTE,
    };
    i18n::tr(lang, key)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HitTarget {
    #[default]
    None,
    Control(usize),
    HistoryTile(usize),
    Tab(SettingsTab),
    PaletteChip(usize),
    ColorTile(usize),
    ColorPagePrev,
    ColorPageNext,
    PaletteNew,
    PaletteRename,
    PaletteDelete,
    PaletteNameField,
    PaletteNameSave,
    PaletteNameCancel,
    HexField,
    ColorPickerButton,
    ColorPrimary,
    ColorRemove,
    ColorMoveLeft,
    ColorMoveRight,
    PickerClose,
    PickerModeOklch,
    PickerModeHsv,
    PickerField,
    PickerHue,
    PickerHex,
    PickerPrimary,
    PickerCancel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlAction {
    StartRecording,
    SetFormat(ColorFormat),
    ToggleAutostart,
    SetLanguage(LanguageChoice),
    ClearHistory,
    CopyHistory,
    ShowTour,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrow {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavAction {
    MoveFocus(usize),
    ChooseFormat { focus: usize, format: ColorFormat },
    ChooseLanguage { focus: usize, choice: LanguageChoice },
}

pub fn format_control_index(format: ColorFormat) -> usize {
    FOCUS_FORMAT_HEX
        + match format {
            ColorFormat::Hex => 0,
            ColorFormat::Rgb => 1,
            ColorFormat::Hsl => 2,
        }
}

pub fn format_for_control(index: usize) -> Option<ColorFormat> {
    match index {
        FOCUS_FORMAT_HEX => Some(ColorFormat::Hex),
        FOCUS_FORMAT_RGB => Some(ColorFormat::Rgb),
        FOCUS_FORMAT_HSL => Some(ColorFormat::Hsl),
        _ => None,
    }
}

pub fn language_control_index(choice: LanguageChoice) -> usize {
    FOCUS_LANG_SYSTEM
        + match choice {
            LanguageChoice::System => 0,
            LanguageChoice::English => 1,
            LanguageChoice::Spanish => 2,
        }
}

pub fn language_for_control(index: usize) -> Option<LanguageChoice> {
    match index {
        FOCUS_LANG_SYSTEM => Some(LanguageChoice::System),
        FOCUS_LANG_ENGLISH => Some(LanguageChoice::English),
        FOCUS_LANG_SPANISH => Some(LanguageChoice::Spanish),
        _ => None,
    }
}

pub fn hit_test(x: i32, y: i32, history_len: usize) -> HitTarget {
    if let Some(tab) = tab_hit_test(x, y) {
        return HitTarget::Tab(tab);
    }
    if recorder_rect().contains(x, y) {
        return HitTarget::Control(FOCUS_RECORDER);
    }
    for index in 0..3 {
        if format_row_rect(index).contains(x, y) {
            return HitTarget::Control(FOCUS_FORMAT_HEX + index);
        }
    }
    if autostart_hit_rect().contains(x, y) {
        return HitTarget::Control(FOCUS_AUTOSTART);
    }
    for index in 0..3 {
        if language_segment_rect(index).contains(x, y) {
            return HitTarget::Control(FOCUS_LANG_SYSTEM + index);
        }
    }
    // Clear stays reachable even with an empty history so a failed clear save can be retried.
    if clear_history_rect().contains(x, y) {
        return HitTarget::Control(FOCUS_CLEAR_HISTORY);
    }
    if show_tour_rect().contains(x, y) {
        return HitTarget::Control(FOCUS_SHOW_TOUR);
    }
    let visible = history_len.min(HISTORY_LIMIT);
    for index in 0..visible {
        if history_tile_rect(index).contains(x, y) {
            return HitTarget::HistoryTile(index);
        }
    }
    HitTarget::None
}

pub fn control_action(target: HitTarget) -> ControlAction {
    match target {
        HitTarget::Control(FOCUS_RECORDER) => ControlAction::StartRecording,
        HitTarget::Control(FOCUS_FORMAT_HEX) => ControlAction::SetFormat(ColorFormat::Hex),
        HitTarget::Control(FOCUS_FORMAT_RGB) => ControlAction::SetFormat(ColorFormat::Rgb),
        HitTarget::Control(FOCUS_FORMAT_HSL) => ControlAction::SetFormat(ColorFormat::Hsl),
        HitTarget::Control(FOCUS_AUTOSTART) => ControlAction::ToggleAutostart,
        HitTarget::Control(FOCUS_LANG_SYSTEM) => {
            ControlAction::SetLanguage(LanguageChoice::System)
        }
        HitTarget::Control(FOCUS_LANG_ENGLISH) => {
            ControlAction::SetLanguage(LanguageChoice::English)
        }
        HitTarget::Control(FOCUS_LANG_SPANISH) => {
            ControlAction::SetLanguage(LanguageChoice::Spanish)
        }
        HitTarget::Control(FOCUS_CLEAR_HISTORY) => ControlAction::ClearHistory,
        HitTarget::Control(FOCUS_SHOW_TOUR) => ControlAction::ShowTour,
        HitTarget::HistoryTile(_) => ControlAction::CopyHistory,
        _ => ControlAction::None,
    }
}

pub fn tab_focus(current: usize, reverse: bool) -> usize {
    let current = current % CONTROL_COUNT;
    if reverse {
        (current + CONTROL_COUNT - 1) % CONTROL_COUNT
    } else {
        (current + 1) % CONTROL_COUNT
    }
}

pub fn arrow_action(current: usize, arrow: Arrow) -> NavAction {
    let backwards = matches!(arrow, Arrow::Left | Arrow::Up);
    if let Some(format) = format_for_control(current) {
        let index = format_control_index(format) - FOCUS_FORMAT_HEX;
        let next = if backwards {
            (index + 2) % 3
        } else {
            (index + 1) % 3
        };
        return NavAction::ChooseFormat {
            focus: FOCUS_FORMAT_HEX + next,
            format: ColorFormat::ALL[next],
        };
    }
    if let Some(choice) = language_for_control(current) {
        let index = language_control_index(choice) - FOCUS_LANG_SYSTEM;
        let next = if backwards {
            (index + 2) % 3
        } else {
            (index + 1) % 3
        };
        let choices = [
            LanguageChoice::System,
            LanguageChoice::English,
            LanguageChoice::Spanish,
        ];
        return NavAction::ChooseLanguage {
            focus: FOCUS_LANG_SYSTEM + next,
            choice: choices[next],
        };
    }
    NavAction::MoveFocus(tab_focus(current, backwards))
}

/// General-tab keyboard focus helpers. The legacy `tab_focus` / `arrow_action`
/// helpers remain for the original nine-control ring; the window uses these
/// richer helpers so tabs, history tiles and disabled Clear are covered.
pub fn general_focus_enabled(focus: usize, history_len: usize) -> bool {
    match focus {
        FOCUS_TAB_GENERAL | FOCUS_TAB_PALETTES => true,
        FOCUS_RECORDER
        | FOCUS_FORMAT_HEX
        | FOCUS_FORMAT_RGB
        | FOCUS_FORMAT_HSL
        | FOCUS_AUTOSTART
        | FOCUS_LANG_SYSTEM
        | FOCUS_LANG_ENGLISH
        | FOCUS_LANG_SPANISH => true,
        FOCUS_HISTORY_GRID => history_len > 0,
        // Clearing an empty history retries saving the cleared state.
        FOCUS_CLEAR_HISTORY => true,
        FOCUS_SHOW_TOUR => true,
        _ => false,
    }
}

pub fn sync_general_focus(current: usize, history_len: usize) -> usize {
    if general_focus_enabled(current, history_len) {
        current
    } else {
        next_general_focus(current, false, history_len)
    }
}

pub fn next_general_focus(current: usize, reverse: bool, history_len: usize) -> usize {
    let Some(current_index) = GENERAL_FOCUS_ORDER.iter().position(|f| *f == current) else {
        return if general_focus_enabled(FOCUS_TAB_GENERAL, history_len) {
            FOCUS_TAB_GENERAL
        } else {
            FOCUS_RECORDER
        };
    };
    let len = GENERAL_FOCUS_ORDER.len();
    let step = if reverse { len - 1 } else { 1 };
    let mut index = current_index;
    for _ in 0..len {
        index = (index + step) % len;
        let candidate = GENERAL_FOCUS_ORDER[index];
        if general_focus_enabled(candidate, history_len) {
            return candidate;
        }
    }
    current
}

pub fn history_arrow(current: Option<usize>, arrow: Arrow, len: usize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let current = current.filter(|index| *index < len);
    match current {
        None => Some(match arrow {
            Arrow::Left | Arrow::Up => len - 1,
            Arrow::Right | Arrow::Down => 0,
        }),
        Some(index) => Some(match arrow {
            Arrow::Left => index.saturating_sub(1),
            Arrow::Right => (index + 1).min(len - 1),
            Arrow::Up => {
                if index >= HISTORY_COLUMNS {
                    index - HISTORY_COLUMNS
                } else {
                    index
                }
            }
            Arrow::Down => (index + HISTORY_COLUMNS).min(len - 1),
        }),
    }
}

pub fn sync_history_selection(current: Option<usize>, len: usize) -> Option<usize> {
    if len == 0 {
        None
    } else {
        Some(current.unwrap_or(0).min(len - 1))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeneralNav {
    MoveFocus(usize),
    ChooseFormat { focus: usize, format: ColorFormat },
    ChooseLanguage { focus: usize, choice: LanguageChoice },
    MoveHistory(Option<usize>),
}

pub fn general_arrow_action(
    current: usize,
    history_selected: Option<usize>,
    arrow: Arrow,
    history_len: usize,
) -> GeneralNav {
    if current == FOCUS_HISTORY_GRID {
        return GeneralNav::MoveHistory(history_arrow(history_selected, arrow, history_len));
    }
    match arrow_action(current, arrow) {
        NavAction::ChooseFormat { focus, format } => {
            GeneralNav::ChooseFormat { focus, format }
        }
        NavAction::ChooseLanguage { focus, choice } => {
            GeneralNav::ChooseLanguage { focus, choice }
        }
        NavAction::MoveFocus(_) => {
            let backwards = matches!(arrow, Arrow::Left | Arrow::Up);
            GeneralNav::MoveFocus(next_general_focus(current, backwards, history_len))
        }
    }
}

/// Two-pixel accent outline used for every focused control.
pub fn focus_ring_style(palette: &SettingsPalette) -> (Rgb, i32) {
    (palette.accent, 2)
}

/// Inner focus border keeps the ring visible on accent-filled controls.
pub fn focus_ring_inner(palette: &SettingsPalette, on_accent_fill: bool) -> Rgb {
    if on_accent_fill {
        palette.accent_text
    } else {
        palette.accent
    }
}

/// Shared border rule: focused controls always get the 2px ring; selected or
/// hovered controls get a 1px accent edge; disabled controls stay subtle.
pub fn control_border(
    focused: bool,
    hovered: bool,
    selected: bool,
    enabled: bool,
    palette: &SettingsPalette,
) -> (Rgb, i32) {
    if !enabled {
        (palette.disabled_border, 1)
    } else if focused {
        focus_ring_style(palette)
    } else if selected || hovered {
        (palette.accent, 1)
    } else {
        (palette.border, 1)
    }
}

pub const CONFIRM_DISARM_MS: u64 = 4000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisarmTimerAction {
    Stop,
    Reschedule,
    DisarmAndStop,
}

/// WM_TIMER step for the destructive-confirm timer: once disarmed the timer
/// must be stopped instead of being re-armed in a no-op loop.
pub fn disarm_timer_step(confirm: &mut DestructiveConfirm, now_ms: u64) -> DisarmTimerAction {
    if confirm.armed() == DestructiveKind::None {
        return DisarmTimerAction::Stop;
    }
    if confirm.tick(now_ms) {
        DisarmTimerAction::DisarmAndStop
    } else {
        DisarmTimerAction::Reschedule
    }
}

/// WM_KEYDOWN bit 30 is set when the key was already down (auto-repeat).
pub fn key_press_is_repeat(lparam: isize) -> bool {
    (lparam & (1 << 30)) != 0
}

/// Keyboard auto-repeat must not arm and confirm destructive actions.
pub fn activation_blocked_by_repeat(is_destructive_target: bool, repeat: bool) -> bool {
    is_destructive_target && repeat
}

pub fn chord_error_text(lang: Lang, error: crate::hotkey::ChordError) -> &'static str {
    use crate::hotkey::ChordError;
    match error {
        ChordError::ModifierOnly => i18n::tr(lang, i18n::HOTKEY_ERROR_MODIFIER_ONLY),
        ChordError::MissingModifier => i18n::tr(lang, i18n::HOTKEY_ERROR_MISSING_MODIFIER),
        ChordError::UnsupportedKey => i18n::tr(lang, i18n::HOTKEY_ERROR_UNSUPPORTED_KEY),
        ChordError::ReservedKey => i18n::tr(lang, i18n::HOTKEY_ERROR_RESERVED_KEY),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DestructiveKind {
    #[default]
    None,
    ClearHistory,
    DeletePalette,
}

/// Two-step armed confirmation for destructive actions. A first click arms
/// the control, a second click within `CONFIRM_DISARM_MS` executes it, and
/// expiry, cancellation or any other click disarms without deleting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DestructiveConfirm {
    armed: DestructiveKind,
    armed_at_ms: u64,
}

impl DestructiveConfirm {
    pub fn armed(&self) -> DestructiveKind {
        self.armed
    }

    pub fn is_armed(&self, kind: DestructiveKind) -> bool {
        self.armed == kind
    }

    pub fn arm(&mut self, kind: DestructiveKind, now_ms: u64) {
        self.armed = kind;
        self.armed_at_ms = now_ms;
    }

    pub fn disarm(&mut self) {
        self.armed = DestructiveKind::None;
        self.armed_at_ms = 0;
    }

    pub fn expired(&self, now_ms: u64) -> bool {
        self.armed != DestructiveKind::None
            && now_ms.saturating_sub(self.armed_at_ms) >= CONFIRM_DISARM_MS
    }

    /// Expires the armed state if the timeout elapsed. Returns true when the
    /// visual state changed.
    pub fn tick(&mut self, now_ms: u64) -> bool {
        if self.expired(now_ms) {
            self.disarm();
            true
        } else {
            false
        }
    }

    /// Handles a click on a destructive control. Returns true only when this
    /// click confirms an already-armed action within the timeout.
    pub fn click(&mut self, kind: DestructiveKind, now_ms: u64) -> bool {
        if self.armed == kind && !self.expired(now_ms) {
            self.disarm();
            return true;
        }
        if self.armed != DestructiveKind::None && self.armed != kind {
            self.disarm();
            return false;
        }
        if self.expired(now_ms) {
            self.disarm();
            return false;
        }
        self.arm(kind, now_ms);
        false
    }
}

pub fn clear_label(armed: bool, lang: Lang) -> String {
    if armed {
        i18n::tr(lang, i18n::HISTORY_CLEAR_CONFIRM).to_string()
    } else {
        i18n::tr(lang, i18n::HISTORY_CLEAR).to_string()
    }
}

pub fn delete_label(armed: bool, lang: Lang) -> String {
    if armed {
        i18n::tr(lang, i18n::PALETTES_DELETE_CONFIRM).to_string()
    } else {
        i18n::tr(lang, i18n::PALETTES_DELETE).to_string()
    }
}

pub fn history_empty_text(lang: Lang, hotkey: &str) -> String {
    i18n::tr_fmt(lang, i18n::HISTORY_EMPTY_ACTION_FORMAT, hotkey)
}

pub fn palette_colors_title(lang: Lang, name: &str) -> String {
    i18n::tr_fmt(lang, i18n::PALETTES_COLORS_TITLE_TARGET_FORMAT, name)
}

pub fn palette_page_label(lang: Lang, page: usize, page_count: usize) -> String {
    i18n::tr_fmt2(
        lang,
        i18n::PALETTES_PAGE_FORMAT,
        &page.to_string(),
        &page_count.to_string(),
    )
}

pub fn recorder_label(recording: bool, lang: Lang, chord: &str) -> String {
    if recording {
        i18n::tr(lang, i18n::HOTKEY_RECORDING).to_string()
    } else {
        chord.to_string()
    }
}

pub fn format_choice_labels(lang: Lang, sample: Rgb) -> [(String, String); 3] {
    let samples = format_samples(sample);
    [
        (
            i18n::tr(lang, i18n::FORMAT_HEX).to_string(),
            samples[0].1.clone(),
        ),
        (
            i18n::tr(lang, i18n::FORMAT_RGB).to_string(),
            samples[1].1.clone(),
        ),
        (
            i18n::tr(lang, i18n::FORMAT_HSL).to_string(),
            samples[2].1.clone(),
        ),
    ]
}

/// Modal onboarding tour state: current step and focused footer control.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TourState {
    pub step: usize,
    pub focus: usize,
}

impl Default for TourState {
    fn default() -> Self {
        Self::new()
    }
}

impl TourState {
    pub const fn new() -> Self {
        Self {
            step: 0,
            focus: TOUR_FOCUS_ORDER[0],
        }
    }

    pub fn at_step(step: usize) -> Self {
        Self {
            step: Self::clamp_step(step),
            focus: TOUR_FOCUS_ORDER[0],
        }
    }

    pub const fn clamp_step(step: usize) -> usize {
        if step >= TOUR_STEP_COUNT {
            TOUR_STEP_COUNT - 1
        } else {
            step
        }
    }

    pub fn clamped_step(&self) -> usize {
        Self::clamp_step(self.step)
    }

    pub fn is_last(&self) -> bool {
        self.clamped_step() + 1 >= TOUR_STEP_COUNT
    }

    pub fn progress(&self) -> (usize, usize) {
        (self.clamped_step() + 1, TOUR_STEP_COUNT)
    }

    pub fn progress_text(&self, lang: Lang) -> String {
        let (current, total) = self.progress();
        i18n::tr_fmt2(
            lang,
            i18n::TOUR_PROGRESS_FORMAT,
            &current.to_string(),
            &total.to_string(),
        )
    }

    pub fn primary_label(&self, lang: Lang) -> &'static str {
        if self.is_last() {
            i18n::tr(lang, i18n::TOUR_FINISH)
        } else {
            i18n::tr(lang, i18n::TOUR_NEXT)
        }
    }

    pub fn skip_label(&self, lang: Lang) -> &'static str {
        if self.is_last() {
            i18n::tr(lang, i18n::TOUR_CLOSE)
        } else {
            i18n::tr(lang, i18n::TOUR_SKIP)
        }
    }

    pub fn tips(&self, lang: Lang) -> [&'static str; 3] {
        tour_step_tip_keys(self.clamped_step()).map(|key| i18n::tr(lang, key))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TourHit {
    #[default]
    None,
    Back,
    Primary,
    Skip,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TourKey {
    Left,
    Right,
    Up,
    Down,
    Enter,
    Space,
    Escape,
    Tab,
    BackTab,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TourAction {
    None,
    Previous,
    Next,
    Finish,
    Close,
}

pub fn tour_progress_text(lang: Lang, step: usize) -> String {
    TourState::at_step(step).progress_text(lang)
}

pub fn tour_step_title_key(step: usize) -> &'static str {
    match TourState::clamp_step(step) {
        0 => i18n::TOUR_STEP1_TITLE,
        1 => i18n::TOUR_STEP2_TITLE,
        2 => i18n::TOUR_STEP3_TITLE,
        3 => i18n::TOUR_STEP4_TITLE,
        _ => i18n::TOUR_STEP5_TITLE,
    }
}

pub fn tour_step_body_key(step: usize) -> &'static str {
    match TourState::clamp_step(step) {
        0 => i18n::TOUR_STEP1_BODY,
        1 => i18n::TOUR_STEP2_BODY,
        2 => i18n::TOUR_STEP3_BODY,
        3 => i18n::TOUR_STEP4_BODY,
        _ => i18n::TOUR_STEP5_BODY,
    }
}

pub fn tour_step_tip_keys(step: usize) -> [&'static str; 3] {
    match TourState::clamp_step(step) {
        0 => [i18n::TOUR_STEP1_TIP1, i18n::TOUR_STEP1_TIP2, i18n::TOUR_STEP1_TIP3],
        1 => [i18n::TOUR_STEP2_TIP1, i18n::TOUR_STEP2_TIP2, i18n::TOUR_STEP2_TIP3],
        2 => [i18n::TOUR_STEP3_TIP1, i18n::TOUR_STEP3_TIP2, i18n::TOUR_STEP3_TIP3],
        3 => [i18n::TOUR_STEP4_TIP1, i18n::TOUR_STEP4_TIP2, i18n::TOUR_STEP4_TIP3],
        _ => [i18n::TOUR_STEP5_TIP1, i18n::TOUR_STEP5_TIP2, i18n::TOUR_STEP5_TIP3],
    }
}

pub fn tour_step_title(lang: Lang, step: usize) -> &'static str {
    i18n::tr(lang, tour_step_title_key(step))
}

pub fn tour_step_body(lang: Lang, step: usize) -> &'static str {
    i18n::tr(lang, tour_step_body_key(step))
}

pub fn tour_step_tips(lang: Lang, step: usize) -> [&'static str; 3] {
    TourState::at_step(step).tips(lang)
}

pub fn tour_primary_label(lang: Lang, step: usize) -> &'static str {
    TourState::at_step(step).primary_label(lang)
}

pub fn tour_skip_label(lang: Lang, step: usize) -> &'static str {
    TourState::at_step(step).skip_label(lang)
}

pub fn tour_auto_show(tour_seen: bool, requested: bool) -> bool {
    requested || !tour_seen
}

/// Single first-run/existing-window decision for opening or deferring the tour.
pub fn tour_should_open(tour_seen: bool, requested: bool, tour_open: bool) -> bool {
    !tour_open && tour_auto_show(tour_seen, requested)
}

/// Marks the first-run tour as seen; returns true when the value changed.
pub fn mark_tour_seen(config: &mut crate::config::Config) -> bool {
    if config.tour_seen {
        false
    } else {
        config.tour_seen = true;
        true
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TourRequestOutcome {
    Start,
    Defer,
    Ignore,
}

/// Queues tour requests while a transient edit (ColorPicker or palette name
/// editing) is open so unsaved input is preserved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TourRequestState {
    pending: bool,
}

impl TourRequestState {
    pub fn request(
        &mut self,
        tour_open: bool,
        picker_open: bool,
        name_edit_open: bool,
    ) -> TourRequestOutcome {
        if tour_open {
            self.pending = false;
            return TourRequestOutcome::Ignore;
        }
        if picker_open || name_edit_open {
            self.pending = true;
            TourRequestOutcome::Defer
        } else {
            self.pending = false;
            TourRequestOutcome::Start
        }
    }

    pub fn settle(
        &mut self,
        tour_open: bool,
        picker_open: bool,
        name_edit_open: bool,
    ) -> bool {
        if self.pending && !tour_open && !picker_open && !name_edit_open {
            self.pending = false;
            true
        } else {
            false
        }
    }

    pub fn clear(&mut self) {
        self.pending = false;
    }
}

pub const TOUR_SUPPRESS_KEY_RETURN: u32 = 0x0D;
pub const TOUR_SUPPRESS_KEY_SPACE: u32 = 0x20;

/// Ignores auto-repeat Enter/Space keydowns after they close the tour until
/// the matching keyup arrives (or focus is lost).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TourKeySuppression {
    enter: bool,
    space: bool,
}

impl TourKeySuppression {
    pub fn suppress(&mut self, vk: u32) {
        match vk {
            TOUR_SUPPRESS_KEY_RETURN => self.enter = true,
            TOUR_SUPPRESS_KEY_SPACE => self.space = true,
            _ => {}
        }
    }

    pub fn is_suppressed(&self, vk: u32) -> bool {
        match vk {
            TOUR_SUPPRESS_KEY_RETURN => self.enter,
            TOUR_SUPPRESS_KEY_SPACE => self.space,
            _ => false,
        }
    }

    pub fn release(&mut self, vk: u32) -> bool {
        match vk {
            TOUR_SUPPRESS_KEY_RETURN => std::mem::take(&mut self.enter),
            TOUR_SUPPRESS_KEY_SPACE => std::mem::take(&mut self.space),
            _ => false,
        }
    }

    pub fn clear(&mut self) {
        self.enter = false;
        self.space = false;
    }
}

/// A native Settings close while the tour is open counts as skipping it.
pub fn native_close_marks_tour_seen(tour_open: bool) -> bool {
    tour_open
}

fn normalize_tour_focus(focus: usize) -> usize {
    if TOUR_FOCUS_ORDER.contains(&focus) {
        focus
    } else {
        TOUR_FOCUS_ORDER[0]
    }
}

fn cycle_tour_focus(focus: usize, reverse: bool) -> usize {
    let index = TOUR_FOCUS_ORDER
        .iter()
        .position(|&candidate| candidate == focus)
        .unwrap_or(0);
    let len = TOUR_FOCUS_ORDER.len();
    if reverse {
        TOUR_FOCUS_ORDER[(index + len - 1) % len]
    } else {
        TOUR_FOCUS_ORDER[(index + 1) % len]
    }
}

pub fn tour_key_action(state: &mut TourState, key: TourKey) -> TourAction {
    state.step = TourState::clamp_step(state.step);
    state.focus = normalize_tour_focus(state.focus);
    match key {
        TourKey::Tab => {
            state.focus = cycle_tour_focus(state.focus, false);
            TourAction::None
        }
        TourKey::BackTab => {
            state.focus = cycle_tour_focus(state.focus, true);
            TourAction::None
        }
        TourKey::Left | TourKey::Up => {
            if state.step > 0 {
                state.step -= 1;
                TourAction::Previous
            } else {
                TourAction::None
            }
        }
        TourKey::Right | TourKey::Down => {
            if !state.is_last() {
                state.step += 1;
                TourAction::Next
            } else {
                TourAction::None
            }
        }
        TourKey::Escape => TourAction::Close,
        TourKey::Enter | TourKey::Space => match state.focus {
            TOUR_FOCUS_BACK => {
                if state.step > 0 {
                    state.step -= 1;
                    TourAction::Previous
                } else {
                    TourAction::None
                }
            }
            TOUR_FOCUS_SKIP => TourAction::Close,
            _ => {
                if state.is_last() {
                    TourAction::Finish
                } else {
                    state.step += 1;
                    TourAction::Next
                }
            }
        },
    }
}

pub fn tour_hit_test(x: i32, y: i32) -> TourHit {
    if tour_back_rect().contains(x, y) {
        TourHit::Back
    } else if tour_primary_rect().contains(x, y) {
        TourHit::Primary
    } else if tour_skip_rect().contains(x, y) {
        TourHit::Skip
    } else {
        TourHit::None
    }
}

pub fn tour_hit_action(hit: TourHit, state: &mut TourState) -> TourAction {
    state.step = TourState::clamp_step(state.step);
    match hit {
        TourHit::None => TourAction::None,
        TourHit::Back => {
            state.focus = TOUR_FOCUS_BACK;
            if state.step > 0 {
                state.step -= 1;
                TourAction::Previous
            } else {
                TourAction::None
            }
        }
        TourHit::Primary => {
            state.focus = TOUR_FOCUS_PRIMARY;
            if state.is_last() {
                TourAction::Finish
            } else {
                state.step += 1;
                TourAction::Next
            }
        }
        TourHit::Skip => {
            state.focus = TOUR_FOCUS_SKIP;
            TourAction::Close
        }
    }
}

#[cfg(windows)]
pub use platform::{SettingsWindow, destroy, refresh_history_if_open, show};

#[cfg(windows)]
mod platform {
    use super::*;
    use crate::appicon::AppIcon;
    use crate::color_picker::{self, ColorPickerState, PickerDrag, PickerFocus, PickerHit, PickerMode};
    use crate::config;
    use crate::format::ColorFormat;
    use crate::history;
    use crate::host::HostState;
    use crate::icons::{self, Icon, IconSize};
    use crate::ui::{
        self, BadgeKind, ButtonVariant, ControlState, SwatchTileKind, TextFieldState, UiTheme,
    };
    use crate::hotkey::{
        HOTKEY_ID, Hotkey, HotkeyErrorKind, HotkeyRegistration, build_chord, is_modifier_vk,
        modifier_bits, parse_hotkey_or_default,
    };
    use crate::look::{self, ResolvedLook, SettingsPalette, contrast_text};
    use crate::palettes::PaletteStore;
    use crate::raster::Canvas;
    use crate::i18n::{
        ABOUT_DESCRIPTION, ABOUT_VERSION_FORMAT, AUTOSTART_ERROR, AUTOSTART_LABEL,
        BEHAVIOUR_SECTION, FORMAT_SECTION, HEADER_SUBTITLE_FORMAT, HISTORY_CLEARED,
        HISTORY_COPIED_FORMAT, HISTORY_COPY_FAILED, HISTORY_SAVE_FAILED, HISTORY_SECTION,
        HOTKEY_CANCELLED, HOTKEY_ERROR_CONFLICT, HOTKEY_ERROR_FAILED, HOTKEY_ERROR_RESTORE,
        HOTKEY_HINT, HOTKEY_SECTION, LANGUAGE_ENGLISH, LANGUAGE_SECTION, LANGUAGE_SPANISH,
        LANGUAGE_SYSTEM, STATUS_SAVED, STATUS_SAVE_FAILED,
    };
    use std::ffi::c_void;
    use windows::Win32::Foundation::{
        COLORREF, HANDLE, HINSTANCE, HWND, LPARAM, LRESULT, RECT, SIZE, WPARAM,
    };
    use windows::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CreateCompatibleDC, CreateDIBSection,
        CreateFontW, DIB_RGB_COLORS, DRAW_TEXT_FORMAT, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT,
        DT_RIGHT, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK, DeleteDC, DeleteObject, DrawTextW,
        GetTextExtentPoint32W, HDC, HFONT, HGDIOBJ, InvalidateRect, SRCCOPY, SelectObject,
        SetBkMode, SetPixelV, SetTextColor, TRANSPARENT,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetKeyState, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VIRTUAL_KEY, VK_CONTROL,
        VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT, SetFocus,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        AdjustWindowRectEx, CREATESTRUCTW, CreateWindowExW, DI_NORMAL, DefWindowProcW,
        DestroyWindow, DrawIconEx, GetClientRect, GetWindowLongPtrW, GWLP_USERDATA, HICON,
        ICON_BIG, ICON_SMALL, IDC_ARROW, KillTimer, LoadCursorW, SW_HIDE, SW_SHOWNORMAL,
        SendMessageW, SetForegroundWindow, SetTimer, SetWindowLongPtrW, ShowWindow, CS_DBLCLKS,
        WM_CHAR, WM_CLOSE, WM_COMMAND, WM_CREATE, WM_DESTROY, WM_ERASEBKGND, WM_KEYDOWN,
        WM_KEYUP, WM_KILLFOCUS, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
        WM_NCCREATE, WM_NCDESTROY, WM_PAINT, WM_SETFOCUS, WM_SETICON, WM_SYSCHAR,
        WM_SYSKEYDOWN, WM_SYSKEYUP, WM_TIMER, WNDCLASSEXW, WINDOW_EX_STYLE, WS_CAPTION,
        WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU,
    };
    use windows::core::PCWSTR;

    const SETTINGS_CLASS: &str = "MrPickerSettings";
    const SETTINGS_TITLE: &str = "mrpicker";
    const SAMPLE_COLOR: Rgb = Rgb::new(58, 123, 213);

    const VK_BACK: u32 = 0x08;
    const VK_TAB: u32 = 0x09;
    const VK_RETURN: u32 = 0x0D;
    const VK_ESCAPE_RECORDER: u32 = crate::hotkey::VK_ESCAPE;
    const VK_SPACE: u32 = 0x20;
    const VK_LEFT: u32 = 0x25;
    const VK_UP: u32 = 0x26;
    const VK_RIGHT: u32 = 0x27;
    const VK_DOWN: u32 = 0x28;
    const VK_DELETE: u32 = 0x2E;
    const VK_PRIOR: u32 = 0x21;
    const VK_NEXT: u32 = 0x22;
    const WM_MOUSELEAVE: u32 = 0x02A3;
    const WM_MOUSEWHEEL: u32 = 0x020A;
    const WM_MOUSEHWHEEL: u32 = 0x020E;
    const DISARM_TIMER_ID: usize = 1;

    pub struct SettingsWindow {
        hwnd: HWND,
        ctx: Box<SettingsContext>,
        ctx_ptr: *mut SettingsContext,
    }

    impl SettingsWindow {
        fn new(hwnd: HWND, ctx: Box<SettingsContext>, ctx_ptr: *mut SettingsContext) -> Self {
            Self {
                hwnd,
                ctx,
                ctx_ptr,
            }
        }
    }

    fn set_window_icons(hwnd: HWND, small: Option<&AppIcon>, big: Option<&AppIcon>) {
        unsafe {
            if let Some(icon) = small {
                let _ = SendMessageW(
                    hwnd,
                    WM_SETICON,
                    WPARAM(ICON_SMALL as usize),
                    LPARAM(icon.handle().0 as isize),
                );
            }
            if let Some(icon) = big {
                let _ = SendMessageW(
                    hwnd,
                    WM_SETICON,
                    WPARAM(ICON_BIG as usize),
                    LPARAM(icon.handle().0 as isize),
                );
            }
        }
    }

    struct SettingsContext {
        host_state: *mut HostState,
        host_hwnd: HWND,
        lang: Lang,
        palette: SettingsPalette,
        theme: UiTheme,
        fonts: Fonts,
        small_icon: Option<AppIcon>,
        big_icon: Option<AppIcon>,
        window_hwnd: HWND,
        recording: bool,
        hotkey_message: String,
        hotkey_msg_error: bool,
        status_text: String,
        status_is_error: bool,
        tab: SettingsTab,
        palettes_ui: PalettesUi,
        picker: Option<ColorPickerState>,
        last_picker_rgb: Option<Rgb>,
        focus: usize,
        history_selected: Option<usize>,
        destructive: DestructiveConfirm,
        clock_origin: std::time::Instant,
        has_focus: bool,
        hover: HitTarget,
        pressed: HitTarget,
        tracking_mouse: bool,
        autostart_on: bool,
        tour: Option<TourState>,
        tour_hover: TourHit,
        tour_pressed: TourHit,
        tour_requests: TourRequestState,
        tour_key_suppression: TourKeySuppression,
    }

    impl SettingsContext {
        fn new(
            host_hwnd: HWND,
            host_state: *mut HostState,
            small_icon: Option<AppIcon>,
            big_icon: Option<AppIcon>,
        ) -> Self {
            let host = unsafe { &*host_state };
            let palette = look::resolve_settings_palette(
                host.look.theme,
                look::system_uses_dark_theme(),
                host.look.accent.as_deref(),
            );
            let theme = UiTheme::from_palette(&palette);
            let fonts = Fonts::new(&host.look);
            let autostart_on = crate::autostart::is_on();
            let lang = host.lang;
            let hotkey_message = i18n::tr(lang, HOTKEY_HINT).to_string();
            let palettes_ui = PalettesUi::new(&host.palettes);
            Self {
                host_state,
                host_hwnd,
                lang,
                palette,
                theme,
                fonts,
                small_icon,
                big_icon,
                window_hwnd: HWND::default(),
                recording: false,
                hotkey_message,
                hotkey_msg_error: false,
                status_text: String::new(),
                status_is_error: false,
                tab: SettingsTab::General,
                palettes_ui,
                picker: None,
                last_picker_rgb: None,
                focus: FOCUS_RECORDER,
                history_selected: None,
                destructive: DestructiveConfirm::default(),
                clock_origin: std::time::Instant::now(),
                has_focus: false,
                hover: HitTarget::None,
                pressed: HitTarget::None,
                tracking_mouse: false,
                autostart_on,
                tour: None,
                tour_hover: TourHit::None,
                tour_pressed: TourHit::None,
                tour_requests: TourRequestState::default(),
                tour_key_suppression: TourKeySuppression::default(),
            }
        }

        fn host(&self) -> &HostState {
            unsafe { &*self.host_state }
        }

        fn host_mut(&mut self) -> &mut HostState {
            unsafe { &mut *self.host_state }
        }

        fn repaint(&self) {
            if !self.window_hwnd.0.is_null() {
                unsafe {
                    let _ = InvalidateRect(self.window_hwnd, None, false);
                }
            }
        }

        fn now_ms(&self) -> u64 {
            self.clock_origin
                .elapsed()
                .as_millis()
                .min(u64::MAX as u128) as u64
        }
    }

    struct Fonts {
        title: HFONT,
        subtitle: HFONT,
        section: HFONT,
        body: HFONT,
        body_strong: HFONT,
        small: HFONT,
        small_strong: HFONT,
        tiny: HFONT,
        control: HFONT,
    }

    impl Fonts {
        fn new(look: &ResolvedLook) -> Self {
            let face = look
                .font
                .as_deref()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .unwrap_or("Segoe UI");
            let scale = look
                .text_percent
                .unwrap_or(100.0)
                .clamp(80.0, 140.0)
                / 100.0;
            let face_wide = wide(face);
            let make = |pixels: f32, weight: i32| -> HFONT {
                let height = -((pixels * scale).round() as i32).max(9);
                unsafe {
                    CreateFontW(
                        height,
                        0,
                        0,
                        0,
                        weight,
                        0,
                        0,
                        0,
                        1,
                        0,
                        0,
                        5,
                        0,
                        PCWSTR(face_wide.as_ptr()),
                    )
                }
            };
            Self {
                title: make(26.0, 700),
                subtitle: make(12.5, 400),
                section: make(12.5, 700),
                body: make(13.5, 400),
                body_strong: make(13.5, 700),
                small: make(12.0, 400),
                small_strong: make(12.0, 700),
                tiny: make(10.5, 600),
                control: make(18.0, 600),
            }
        }
    }

    impl Drop for Fonts {
        fn drop(&mut self) {
            for font in [
                self.title,
                self.subtitle,
                self.section,
                self.body,
                self.body_strong,
                self.small,
                self.small_strong,
                self.tiny,
                self.control,
            ] {
                if !font.0.is_null() {
                    unsafe {
                        let _ = DeleteObject(HGDIOBJ(font.0));
                    }
                }
            }
        }
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn colorref(rgb: Rgb) -> COLORREF {
        COLORREF(u32::from(rgb.r) | (u32::from(rgb.g) << 8) | (u32::from(rgb.b) << 16))
    }

    fn lparam_xy(lparam: LPARAM) -> (i32, i32) {
        let x = (lparam.0 & 0xFFFF) as i16 as i32;
        let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
        (x, y)
    }

    fn set_status(ctx: &mut SettingsContext, text: impl Into<String>, is_error: bool) {
        ctx.status_text = text.into();
        ctx.status_is_error = is_error;
        ctx.repaint();
    }

    fn set_hotkey_message(ctx: &mut SettingsContext, text: impl Into<String>, is_error: bool) {
        ctx.hotkey_message = text.into();
        ctx.hotkey_msg_error = is_error;
        ctx.repaint();
    }

    fn current_hotkey_text(ctx: &SettingsContext) -> String {
        parse_hotkey_or_default(&ctx.host().config.hotkey).format()
    }

    fn latest_sample_color(ctx: &SettingsContext) -> Rgb {
        ctx.host()
            .history
            .latest_color()
            .unwrap_or(SAMPLE_COLOR)
    }

    fn sync_autostart_snapshot(ctx: &mut SettingsContext) {
        let on = crate::autostart::is_on();
        if ctx.host().config.autostart != on {
            ctx.host_mut().config.autostart = on;
        }
        ctx.autostart_on = on;
    }

    fn refresh_from_state(ctx: &mut SettingsContext) {
        ctx.lang = ctx.host().lang;
        let lang = ctx.lang;
        ctx.recording = false;
        ctx.hotkey_message = i18n::tr(lang, HOTKEY_HINT).to_string();
        ctx.hotkey_msg_error = false;
        sync_autostart_snapshot(ctx);
        disarm_destructive(ctx);
        let history_len = ctx.host().history.len();
        ctx.history_selected = sync_history_selection(ctx.history_selected, history_len);
        ctx.focus = sync_general_focus(ctx.focus, history_len);
        let store = ctx.host().palettes.clone();
        ctx.palettes_ui.sync(&store);
        ctx.picker = None;
        ctx.hover = HitTarget::None;
        ctx.pressed = HitTarget::None;
        ctx.repaint();
        settle_pending_tour(ctx);
    }

    fn picker_trigger_color(ctx: &SettingsContext) -> Rgb {
        let store = &ctx.host().palettes;
        let ui = &ctx.palettes_ui;
        if let Some(hex) = ui
            .selected_color
            .and_then(|index| ui.selected_palette(store)?.colors.get(index))
            && let Some(rgb) = crate::color::parse_hex(hex)
        {
            return rgb;
        }
        if let Some(rgb) = crate::color::parse_hex(ui.hex_text.as_str()) {
            return rgb;
        }
        if let Some(rgb) = ctx.last_picker_rgb {
            return rgb;
        }
        if let Some(rgb) = ui
            .selected_palette(store)
            .and_then(|palette| palette.colors.first())
            .and_then(|hex| crate::color::parse_hex(hex))
        {
            return rgb;
        }
        color_picker::PICKER_FALLBACK_RGB
    }

    fn sync_picker_preview(ctx: &mut SettingsContext) {
        if let Some(picker) = ctx.picker.as_ref() {
            ctx.last_picker_rgb = Some(picker.rgb);
        }
    }

    fn open_color_picker(ctx: &mut SettingsContext) {
        let store = ctx.host().palettes.clone();
        let selected_hex = ctx
            .palettes_ui
            .selected_color
            .and_then(|index| {
                ctx.palettes_ui
                    .selected_palette(&store)
                    .and_then(|palette| palette.colors.get(index))
                    .cloned()
            });
        let first_hex = ctx
            .palettes_ui
            .selected_palette(&store)
            .and_then(|palette| palette.colors.first())
            .cloned();
        let seed = color_picker::initial_picker_color(
            selected_hex.as_deref(),
            ctx.palettes_ui.hex_text.as_str(),
            ctx.last_picker_rgb,
            first_hex.as_deref(),
        );
        let editing = selected_hex.is_some();
        ctx.picker = Some(ColorPickerState::open(seed, editing));
        ctx.last_picker_rgb = Some(seed);
        ctx.hover = HitTarget::None;
        ctx.pressed = HitTarget::None;
        ctx.repaint();
    }

    fn close_color_picker(ctx: &mut SettingsContext, remember_preview: bool) {
        if remember_preview && let Some(picker) = ctx.picker.as_ref() {
            ctx.last_picker_rgb = Some(picker.rgb);
        }
        if ctx.picker.take().is_some() {
            ctx.hover = HitTarget::None;
            ctx.pressed = HitTarget::None;
            ctx.repaint();
        }
        settle_pending_tour(ctx);
    }

    fn toggle_picker_mode(ctx: &mut SettingsContext) {
        if let Some(picker) = ctx.picker.as_mut() {
            picker.focus = PickerFocus::Mode;
            picker.toggle_mode();
        }
        sync_picker_preview(ctx);
        ctx.repaint();
    }

    fn current_client_size(ctx: &SettingsContext) -> (i32, i32) {
        if ctx.window_hwnd.0.is_null() {
            return (CLIENT_W, CLIENT_H);
        }
        let mut rect = RECT::default();
        let ok = unsafe { GetClientRect(ctx.window_hwnd, &mut rect) }.is_ok();
        let width = rect.right - rect.left;
        let height = rect.bottom - rect.top;
        if ok && width > 0 && height > 0 {
            (width, height)
        } else {
            (CLIENT_W, CLIENT_H)
        }
    }

    fn current_picker_layout(ctx: &SettingsContext) -> color_picker::PickerLayout {
        let (width, height) = current_client_size(ctx);
        color_picker::picker_layout(width, height)
    }

    fn picker_update_field_at(
        ctx: &mut SettingsContext,
        layout: &color_picker::PickerLayout,
        x: i32,
        y: i32,
    ) {
        let (u, v) = color_picker::field_point_from_xy(layout.field(), x, y);
        if let Some(picker) = ctx.picker.as_mut() {
            picker.set_field_normalized(u, v);
        }
        sync_picker_preview(ctx);
    }

    fn picker_update_hue_at(
        ctx: &mut SettingsContext,
        layout: &color_picker::PickerLayout,
        x: i32,
    ) {
        let hue = color_picker::hue_from_xy(layout.hue(), x);
        if let Some(picker) = ctx.picker.as_mut() {
            picker.set_hue_degrees(hue);
        }
        sync_picker_preview(ctx);
    }

    fn picker_apply(ctx: &mut SettingsContext) {
        let lang = ctx.lang;
        let Some(mut picker) = ctx.picker.take() else {
            return;
        };
        let mut candidate_store = ctx.host().palettes.clone();
        let mut candidate_ui = ctx.palettes_ui.clone();
        match color_picker::apply_picker_to_palette(
            &mut picker,
            &mut candidate_store,
            &mut candidate_ui,
        ) {
            Ok(outcome) => match persist_palette_candidate(candidate_store, |store| {
                store.save_to_env()
            }) {
                Ok(committed) => {
                    ctx.host_mut().palettes = committed;
                    ctx.palettes_ui = candidate_ui;
                    ctx.last_picker_rgb = Some(picker.rgb);
                    ctx.hover = HitTarget::None;
                    ctx.pressed = HitTarget::None;
                    let status_key = match outcome {
                        ColorPrimaryOutcome::Added(_) => i18n::PALETTES_STATUS_COLOR_ADDED,
                        ColorPrimaryOutcome::Updated(_) => i18n::PALETTES_STATUS_COLOR_UPDATED,
                    };
                    set_status(ctx, i18n::tr(lang, status_key), false);
                    settle_pending_tour(ctx);
                }
                Err(error) => {
                    let message = i18n::tr_fmt(
                        lang,
                        i18n::PALETTES_SAVE_FAILED,
                        &error.to_string(),
                    );
                    picker.action_error = Some(message);
                    ctx.picker = Some(picker);
                    ctx.repaint();
                }
            },
            Err(error) => {
                let message = color_picker::picker_apply_error_text(lang, &error);
                picker.action_error = Some(message.to_string());
                ctx.picker = Some(picker);
                ctx.repaint();
            }
        }
    }

    fn handle_picker_click(ctx: &mut SettingsContext, x: i32, y: i32) {
        let layout = current_picker_layout(ctx);
        match color_picker::picker_hit_test(&layout, x, y) {
            PickerHit::Outside | PickerHit::Close | PickerHit::Cancel => {
                close_color_picker(ctx, true);
            }
            PickerHit::Card => {}
            PickerHit::ModeOklch => {
                if let Some(picker) = ctx.picker.as_mut() {
                    picker.focus = PickerFocus::Mode;
                    picker.switch_mode(PickerMode::Oklch);
                }
                sync_picker_preview(ctx);
                ctx.repaint();
            }
            PickerHit::ModeHsv => {
                if let Some(picker) = ctx.picker.as_mut() {
                    picker.focus = PickerFocus::Mode;
                    picker.switch_mode(PickerMode::Hsv);
                }
                sync_picker_preview(ctx);
                ctx.repaint();
            }
            PickerHit::Field => {
                if let Some(picker) = ctx.picker.as_mut() {
                    picker.focus = PickerFocus::Field;
                    picker.drag = Some(PickerDrag::Field);
                }
                picker_update_field_at(ctx, &layout, x, y);
                ctx.pressed = HitTarget::PickerField;
                ctx.repaint();
            }
            PickerHit::Hue => {
                if let Some(picker) = ctx.picker.as_mut() {
                    picker.focus = PickerFocus::Hue;
                    picker.drag = Some(PickerDrag::Hue);
                }
                picker_update_hue_at(ctx, &layout, x);
                ctx.pressed = HitTarget::PickerHue;
                ctx.repaint();
            }
            PickerHit::Hex => {
                if let Some(picker) = ctx.picker.as_mut() {
                    picker.focus = PickerFocus::Hex;
                }
                ctx.repaint();
            }
            PickerHit::Primary => {
                if let Some(picker) = ctx.picker.as_mut() {
                    picker.focus = PickerFocus::Primary;
                }
                picker_apply(ctx);
            }
        }
    }

    fn handle_picker_key(ctx: &mut SettingsContext, vk: u32, _key_repeat: bool) {
        let Some(focus) = ctx.picker.as_ref().map(|picker| picker.focus) else {
            return;
        };
        let shift = key_down(VK_SHIFT);
        match vk {
            VK_ESCAPE_RECORDER => close_color_picker(ctx, true),
            VK_TAB => {
                if let Some(picker) = ctx.picker.as_mut() {
                    picker.focus = picker.focus.next(shift);
                }
                ctx.repaint();
            }
            VK_RETURN => match focus {
                PickerFocus::Close | PickerFocus::Cancel => close_color_picker(ctx, true),
                PickerFocus::Mode => toggle_picker_mode(ctx),
                _ => picker_apply(ctx),
            },
            VK_SPACE => match focus {
                PickerFocus::Close | PickerFocus::Cancel => close_color_picker(ctx, true),
                PickerFocus::Mode => toggle_picker_mode(ctx),
                PickerFocus::Primary => picker_apply(ctx),
                _ => {}
            },
            VK_BACK => {
                if focus == PickerFocus::Hex {
                    if let Some(picker) = ctx.picker.as_mut() {
                        picker.hex_backspace();
                    }
                    sync_picker_preview(ctx);
                    ctx.repaint();
                }
            }
            VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN | VK_PRIOR | VK_NEXT => match focus {
                PickerFocus::Mode => {
                    if matches!(vk, VK_LEFT | VK_RIGHT) {
                        toggle_picker_mode(ctx);
                    }
                }
                PickerFocus::Field => {
                    let page = matches!(vk, VK_PRIOR | VK_NEXT);
                    let step = if page {
                        color_picker::PICKER_FIELD_PAGE_STEP
                    } else if shift {
                        color_picker::PICKER_FIELD_BIG_STEP
                    } else {
                        color_picker::PICKER_FIELD_STEP
                    };
                    let (du, dv) = match vk {
                        VK_LEFT => (-step, 0.0),
                        VK_RIGHT => (step, 0.0),
                        VK_UP | VK_PRIOR => (0.0, -step),
                        _ => (0.0, step),
                    };
                    if let Some(picker) = ctx.picker.as_mut() {
                        picker.nudge_field_normalized(du, dv);
                    }
                    sync_picker_preview(ctx);
                    ctx.repaint();
                }
                PickerFocus::Hue => {
                    let page = matches!(vk, VK_PRIOR | VK_NEXT);
                    let step = if page {
                        color_picker::PICKER_HUE_PAGE_STEP_DEG
                    } else if shift {
                        color_picker::PICKER_HUE_BIG_STEP_DEG
                    } else {
                        color_picker::PICKER_HUE_STEP_DEG
                    };
                    let delta = match vk {
                        VK_LEFT | VK_DOWN | VK_NEXT => -step,
                        _ => step,
                    };
                    if let Some(picker) = ctx.picker.as_mut() {
                        picker.nudge_hue(delta);
                    }
                    sync_picker_preview(ctx);
                    ctx.repaint();
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn picker_hit_target(layout: &color_picker::PickerLayout, x: i32, y: i32) -> HitTarget {
        match color_picker::picker_hit_test(layout, x, y) {
            PickerHit::Close => HitTarget::PickerClose,
            PickerHit::ModeOklch => HitTarget::PickerModeOklch,
            PickerHit::ModeHsv => HitTarget::PickerModeHsv,
            PickerHit::Field => HitTarget::PickerField,
            PickerHit::Hue => HitTarget::PickerHue,
            PickerHit::Hex => HitTarget::PickerHex,
            PickerHit::Primary => HitTarget::PickerPrimary,
            PickerHit::Cancel => HitTarget::PickerCancel,
            PickerHit::Outside | PickerHit::Card => HitTarget::None,
        }
    }

    fn stop_disarm_timer(ctx: &SettingsContext) {
        if !ctx.window_hwnd.0.is_null() {
            unsafe {
                let _ = KillTimer(ctx.window_hwnd, DISARM_TIMER_ID);
            }
        }
    }

    fn disarm_destructive(ctx: &mut SettingsContext) -> bool {
        if ctx.destructive.armed() == DestructiveKind::None {
            return false;
        }
        ctx.destructive.disarm();
        stop_disarm_timer(ctx);
        true
    }

    fn schedule_disarm_timer(ctx: &mut SettingsContext) {
        stop_disarm_timer(ctx);
        if !ctx.window_hwnd.0.is_null() {
            unsafe {
                let _ = SetTimer(
                    ctx.window_hwnd,
                    DISARM_TIMER_ID,
                    CONFIRM_DISARM_MS as u32,
                    None,
                );
            }
        }
    }

    fn ensure_history_selection(ctx: &mut SettingsContext) {
        let len = ctx.host().history.len();
        ctx.history_selected = sync_history_selection(ctx.history_selected, len);
        ctx.focus = sync_general_focus(ctx.focus, len);
    }

    fn start_recording(ctx: &mut SettingsContext) {
        if ctx.recording {
            return;
        }
        ctx.recording = true;
        ctx.focus = FOCUS_RECORDER;
        ctx.hotkey_message.clear();
        ctx.hotkey_msg_error = false;
        ctx.repaint();
    }

    fn finish_recording(ctx: &mut SettingsContext) {
        ctx.recording = false;
        ctx.repaint();
    }

    fn cancel_recording(ctx: &mut SettingsContext, cancelled_by_user: bool) {
        if !ctx.recording {
            return;
        }
        ctx.recording = false;
        let lang = ctx.lang;
        let message = if cancelled_by_user {
            i18n::tr(lang, HOTKEY_CANCELLED)
        } else {
            i18n::tr(lang, HOTKEY_HINT)
        };
        set_hotkey_message(ctx, message, false);
    }

    fn persist_tour_seen(ctx: &mut SettingsContext) {
        let mut candidate = ctx.host().config.clone();
        if !mark_tour_seen(&mut candidate) {
            return;
        }
        match config::save(&candidate) {
            Ok(()) => {
                ctx.host_mut().config = candidate;
            }
            Err(error) => {
                let lang = ctx.lang;
                let message = i18n::tr_fmt(lang, i18n::STATUS_SAVE_FAILED, &error.to_string());
                set_status(ctx, message, true);
            }
        }
    }

    fn start_tour(ctx: &mut SettingsContext) {
        ctx.recording = false;
        disarm_destructive(ctx);
        stop_disarm_timer(ctx);
        ctx.tour_requests.clear();
        ctx.tour = Some(TourState::new());
        ctx.tour_hover = TourHit::None;
        ctx.tour_pressed = TourHit::None;
        ctx.hover = HitTarget::None;
        ctx.pressed = HitTarget::None;
        ctx.repaint();
    }

    fn request_tour(ctx: &mut SettingsContext) {
        match ctx.tour_requests.request(
            ctx.tour.is_some(),
            ctx.picker.is_some(),
            ctx.palettes_ui.name_edit.is_some(),
        ) {
            TourRequestOutcome::Start => start_tour(ctx),
            TourRequestOutcome::Defer => ctx.repaint(),
            TourRequestOutcome::Ignore => {}
        }
    }

    fn settle_pending_tour(ctx: &mut SettingsContext) {
        if ctx.tour_requests.settle(
            ctx.tour.is_some(),
            ctx.picker.is_some(),
            ctx.palettes_ui.name_edit.is_some(),
        ) {
            start_tour(ctx);
        }
    }

    fn close_tour(ctx: &mut SettingsContext, mark_seen: bool) {
        ctx.tour = None;
        ctx.tour_hover = TourHit::None;
        ctx.tour_pressed = TourHit::None;
        if mark_seen {
            persist_tour_seen(ctx);
        }
        ctx.repaint();
    }

    fn perform_tour_action(ctx: &mut SettingsContext, action: TourAction) {
        match action {
            TourAction::Finish | TourAction::Close => {
                close_tour(ctx, true);
            }
            TourAction::Previous | TourAction::Next | TourAction::None => {
                ctx.repaint();
            }
        }
    }

    fn handle_tour_key(ctx: &mut SettingsContext, vk: u32, key_repeat: bool) {
        if matches!(vk, VK_RETURN | VK_SPACE) {
            ctx.tour_key_suppression.suppress(vk);
            if key_repeat {
                return;
            }
        }
        let key = match vk {
            VK_TAB => {
                if key_down(VK_SHIFT) {
                    TourKey::BackTab
                } else {
                    TourKey::Tab
                }
            }
            VK_LEFT => TourKey::Left,
            VK_UP => TourKey::Up,
            VK_RIGHT => TourKey::Right,
            VK_DOWN => TourKey::Down,
            VK_RETURN => TourKey::Enter,
            VK_SPACE => TourKey::Space,
            VK_ESCAPE_RECORDER => TourKey::Escape,
            _ => return,
        };
        let action = {
            let Some(tour) = ctx.tour.as_mut() else {
                return;
            };
            tour_key_action(tour, key)
        };
        perform_tour_action(ctx, action);
    }

    fn handle_tour_click(ctx: &mut SettingsContext, x: i32, y: i32) {
        let hit = tour_hit_test(x, y);
        ctx.tour_hover = hit;
        if hit == TourHit::None {
            ctx.tour_pressed = TourHit::None;
            return;
        }
        ctx.tour_pressed = hit;
        let action = {
            let Some(tour) = ctx.tour.as_mut() else {
                return;
            };
            tour_hit_action(hit, tour)
        };
        perform_tour_action(ctx, action);
    }

    fn restore_hotkey(host: &mut HostState, hwnd: HWND, old_hotkey: Hotkey) -> bool {
        match HotkeyRegistration::register(hwnd, HOTKEY_ID, old_hotkey) {
            Ok(registration) => {
                host.hotkey = Some(registration);
                true
            }
            Err(_) => {
                host.hotkey = None;
                false
            }
        }
    }

    fn apply_hotkey(ctx: &mut SettingsContext, candidate: Hotkey) -> bool {
        let host_hwnd = ctx.host_hwnd;
        let old_hotkey = parse_hotkey_or_default(&ctx.host().config.hotkey);
        let old_config = ctx.host().config.clone();
        let had_registration = ctx.host().hotkey.is_some();

        if let Some(registration) = ctx.host_mut().hotkey.take() {
            drop(registration);
        }
        match HotkeyRegistration::register(host_hwnd, HOTKEY_ID, candidate) {
            Ok(registration) => {
                let mut candidate_config = old_config;
                candidate_config.hotkey = candidate.format();
                match config::save(&candidate_config) {
                    Ok(()) => {
                        let host = ctx.host_mut();
                        host.config = candidate_config;
                        host.hotkey = Some(registration);
                        let lang = ctx.lang;
                        set_hotkey_message(ctx, i18n::tr(lang, HOTKEY_HINT), false);
                        set_status(ctx, i18n::tr(lang, STATUS_SAVED), false);
                        true
                    }
                    Err(error) => {
                        drop(registration);
                        let restored = if had_registration {
                            restore_hotkey(ctx.host_mut(), host_hwnd, old_hotkey)
                        } else {
                            ctx.host_mut().hotkey = None;
                            true
                        };
                        let lang = ctx.lang;
                        let message = if restored {
                            i18n::tr_fmt(lang, STATUS_SAVE_FAILED, &error.to_string())
                        } else {
                            i18n::tr(lang, HOTKEY_ERROR_RESTORE).to_string()
                        };
                        set_status(ctx, message, true);
                        false
                    }
                }
            }
            Err(error) => {
                let restored = if had_registration {
                    restore_hotkey(ctx.host_mut(), host_hwnd, old_hotkey)
                } else {
                    ctx.host_mut().hotkey = None;
                    true
                };
                let lang = ctx.lang;
                let message = if !restored {
                    i18n::tr(lang, HOTKEY_ERROR_RESTORE).to_string()
                } else {
                    match error.kind {
                        HotkeyErrorKind::Conflict => {
                            i18n::tr(lang, HOTKEY_ERROR_CONFLICT).to_string()
                        }
                        HotkeyErrorKind::Other => i18n::tr_fmt(
                            lang,
                            HOTKEY_ERROR_FAILED,
                            &error.code.to_string(),
                        ),
                    }
                };
                set_hotkey_message(ctx, message, true);
                false
            }
        }
    }

    fn key_down(vk: VIRTUAL_KEY) -> bool {
        let state = unsafe { GetKeyState(vk.0 as i32) };
        (state as u16 & 0x8000) != 0
    }

    fn handle_recorder_key(ctx: &mut SettingsContext, vk: u32) -> bool {
        if !ctx.recording {
            return false;
        }
        if vk == VK_ESCAPE_RECORDER {
            cancel_recording(ctx, true);
            return true;
        }
        if is_modifier_vk(vk) {
            return false;
        }
        let modifiers = modifier_bits(
            key_down(VK_CONTROL),
            key_down(VK_MENU),
            key_down(VK_SHIFT),
            key_down(VK_LWIN) || key_down(VK_RWIN),
        );
        match build_chord(modifiers, vk) {
            Ok(candidate) => {
                if apply_hotkey(ctx, candidate) {
                    finish_recording(ctx);
                }
                true
            }
            Err(error) => {
                let lang = ctx.lang;
                let message = chord_error_text(lang, error);
                set_hotkey_message(ctx, message, true);
                true
            }
        }
    }

    fn apply_format(ctx: &mut SettingsContext, format: ColorFormat) {
        if ctx.host().config.default_format == format {
            ctx.repaint();
            return;
        }
        let mut candidate = ctx.host().config.clone();
        candidate.default_format = format;
        match config::save(&candidate) {
            Ok(()) => {
                ctx.host_mut().config = candidate;
                let lang = ctx.lang;
                set_status(ctx, i18n::tr(lang, STATUS_SAVED), false);
            }
            Err(error) => {
                let lang = ctx.lang;
                let message = i18n::tr_fmt(lang, STATUS_SAVE_FAILED, &error.to_string());
                set_status(ctx, message, true);
            }
        }
    }

    fn apply_language(ctx: &mut SettingsContext, choice: LanguageChoice) {
        if i18n::language_choice(ctx.host().config.language.as_deref()) == choice {
            ctx.repaint();
            return;
        }
        let mut candidate = ctx.host().config.clone();
        candidate.language = i18n::language_config_value(choice).map(str::to_string);
        match config::save(&candidate) {
            Ok(()) => {
                let new_lang = {
                    let host = ctx.host_mut();
                    host.config = candidate;
                    let lang = i18n::resolve_lang(
                        host.config.language.as_deref(),
                        host.look.language.as_deref(),
                        look::windows_display_language().as_deref(),
                    );
                    host.lang = lang;
                    lang
                };
                ctx.lang = new_lang;
                ctx.hotkey_message = i18n::tr(new_lang, HOTKEY_HINT).to_string();
                ctx.hotkey_msg_error = false;
                set_status(ctx, i18n::tr(new_lang, STATUS_SAVED), false);
            }
            Err(error) => {
                let lang = ctx.lang;
                let message = i18n::tr_fmt(lang, STATUS_SAVE_FAILED, &error.to_string());
                set_status(ctx, message, true);
            }
        }
    }

    fn apply_autostart(ctx: &mut SettingsContext, desired: bool) {
        let previous = crate::autostart::is_on();
        if desired == previous {
            sync_autostart_snapshot(ctx);
            ctx.repaint();
            return;
        }
        if let Err(error) = crate::autostart::set(desired) {
            sync_autostart_snapshot(ctx);
            let lang = ctx.lang;
            let message = i18n::tr_fmt(lang, AUTOSTART_ERROR, &error.to_string());
            set_status(ctx, message, true);
            return;
        }
        let mut candidate = ctx.host().config.clone();
        candidate.autostart = desired;
        match config::save(&candidate) {
            Ok(()) => {
                ctx.host_mut().config = candidate;
                sync_autostart_snapshot(ctx);
                let lang = ctx.lang;
                set_status(ctx, i18n::tr(lang, STATUS_SAVED), false);
            }
            Err(error) => {
                let _ = crate::autostart::set(previous);
                sync_autostart_snapshot(ctx);
                let lang = ctx.lang;
                let message = i18n::tr_fmt(lang, STATUS_SAVE_FAILED, &error.to_string());
                set_status(ctx, message, true);
            }
        }
    }

    fn clear_history(ctx: &mut SettingsContext) {
        ctx.host_mut().history.clear();
        let save_result = {
            let host = ctx.host();
            history::save(&host.history)
        };
        ctx.history_selected = None;
        ctx.hover = HitTarget::None;
        ensure_history_selection(ctx);
        let lang = ctx.lang;
        match save_result {
            Ok(()) => {
                set_status(ctx, i18n::tr(lang, HISTORY_CLEARED), false);
            }
            Err(error) => {
                eprintln!("mrpicker: could not save history: {error}");
                let message = i18n::tr_fmt(lang, HISTORY_SAVE_FAILED, &error.to_string());
                set_status(ctx, message, true);
            }
        }
    }

    fn copy_history_at(ctx: &mut SettingsContext, index: usize) {
        let Some(hex) = ctx.host().history.entries().get(index).cloned() else {
            return;
        };
        let lang = ctx.lang;
        match crate::clipboard::write_text(&hex) {
            Ok(()) => {
                let message = i18n::tr_fmt(lang, HISTORY_COPIED_FORMAT, &hex);
                set_status(ctx, message, false);
            }
            Err(error) => {
                eprintln!("mrpicker: could not copy {hex}: {error}");
                set_status(ctx, i18n::tr(lang, HISTORY_COPY_FAILED), true);
            }
        }
    }

    fn copy_palette_color(ctx: &mut SettingsContext) {
        let store = ctx.host().palettes.clone();
        let format = ctx.host().config.default_format;
        let Some(formatted) = selected_color_copy_text(&ctx.palettes_ui, &store, format) else {
            return;
        };
        let lang = ctx.lang;
        match crate::clipboard::write_text(&formatted) {
            Ok(()) => {
                set_status(ctx, palette_copied_status(lang, &formatted), false);
            }
            Err(error) => {
                eprintln!("mrpicker: could not copy {formatted}: {error}");
                set_status(ctx, palette_copy_failed_status(lang), true);
            }
        }
    }

    fn begin_or_confirm_clear(ctx: &mut SettingsContext) {
        if ctx.host().history.is_empty() {
            // Nothing to lose: retry persisting the cleared state (e.g. after a failed save).
            let _ = disarm_destructive(ctx);
            stop_disarm_timer(ctx);
            clear_history(ctx);
            ctx.repaint();
            return;
        }
        let now = ctx.now_ms();
        if ctx.destructive.click(DestructiveKind::ClearHistory, now) {
            stop_disarm_timer(ctx);
            clear_history(ctx);
        } else {
            ctx.destructive.tick(now);
            if ctx.destructive.is_armed(DestructiveKind::ClearHistory) {
                schedule_disarm_timer(ctx);
            } else {
                stop_disarm_timer(ctx);
            }
            ctx.repaint();
        }
    }

    fn begin_or_confirm_delete(ctx: &mut SettingsContext) {
        let store = ctx.host().palettes.clone();
        if ctx.palettes_ui.selected_palette(&store).is_none() {
            if disarm_destructive(ctx) {
                ctx.repaint();
            }
            return;
        }
        let now = ctx.now_ms();
        if ctx.destructive.click(DestructiveKind::DeletePalette, now) {
            stop_disarm_timer(ctx);
            palette_delete(ctx);
        } else {
            ctx.destructive.tick(now);
            if ctx.destructive.is_armed(DestructiveKind::DeletePalette) {
                schedule_disarm_timer(ctx);
            } else {
                stop_disarm_timer(ctx);
            }
            ctx.repaint();
        }
    }

    fn perform_action(ctx: &mut SettingsContext, action: ControlAction) {
        match action {
            ControlAction::StartRecording => start_recording(ctx),
            ControlAction::SetFormat(format) => apply_format(ctx, format),
            ControlAction::ToggleAutostart => {
                let desired = !ctx.autostart_on;
                apply_autostart(ctx, desired);
            }
            ControlAction::SetLanguage(choice) => apply_language(ctx, choice),
            ControlAction::ClearHistory => begin_or_confirm_clear(ctx),
            ControlAction::ShowTour => request_tour(ctx),
            ControlAction::CopyHistory | ControlAction::None => {}
        }
    }

    fn activate_target(ctx: &mut SettingsContext, target: HitTarget) {
        match target {
            HitTarget::Control(_) => {
                let action = control_action(target);
                perform_action(ctx, action);
            }
            HitTarget::HistoryTile(index) => {
                let len = ctx.host().history.len();
                ctx.history_selected = sync_history_selection(Some(index), len);
                copy_history_at(ctx, index);
            }
            HitTarget::None => {}
            _ => {}
        }
    }

    fn activate_control_focus(ctx: &mut SettingsContext) {
        let action = control_action(HitTarget::Control(ctx.focus));
        perform_action(ctx, action);
    }

    fn activate_general_focus(ctx: &mut SettingsContext) {
        let history_len = ctx.host().history.len();
        ctx.focus = sync_general_focus(ctx.focus, history_len);
        let keeps_armed = ctx.destructive.armed() == DestructiveKind::ClearHistory
            && ctx.focus == FOCUS_CLEAR_HISTORY;
        if !keeps_armed && disarm_destructive(ctx) {
            ctx.repaint();
        }
        match ctx.focus {
            FOCUS_TAB_GENERAL => switch_tab(ctx, SettingsTab::General),
            FOCUS_TAB_PALETTES => switch_tab(ctx, SettingsTab::Palettes),
            FOCUS_HISTORY_GRID => {
                ctx.history_selected = sync_history_selection(ctx.history_selected, history_len);
                if let Some(index) = ctx.history_selected {
                    copy_history_at(ctx, index);
                }
            }
            _ => activate_control_focus(ctx),
        }
    }

    fn current_hit_target(ctx: &SettingsContext, x: i32, y: i32) -> HitTarget {
        if ctx.picker.is_some() {
            let layout = current_picker_layout(ctx);
            return picker_hit_target(&layout, x, y);
        }
        match ctx.tab {
            SettingsTab::General => {
                let len = ctx.host().history.len();
                hit_test(x, y, len)
            }
            SettingsTab::Palettes => {
                let store = &ctx.host().palettes;
                palettes_hit_test(x, y, store, &ctx.palettes_ui)
            }
        }
    }

    fn switch_tab(ctx: &mut SettingsContext, tab: SettingsTab) {
        if ctx.tab == tab {
            return;
        }
        if ctx.recording {
            cancel_recording(ctx, false);
        }
        disarm_destructive(ctx);
        ctx.tab = tab;
        ctx.picker = None;
        ctx.hover = HitTarget::None;
        ctx.pressed = HitTarget::None;
        if tab == SettingsTab::Palettes {
            let store = ctx.host().palettes.clone();
            ctx.palettes_ui.sync(&store);
        } else {
            let history_len = ctx.host().history.len();
            ctx.focus = sync_general_focus(ctx.focus, history_len);
            ctx.history_selected = sync_history_selection(ctx.history_selected, history_len);
        }
        ctx.repaint();
    }

    fn commit_palette_candidate(
        ctx: &mut SettingsContext,
        candidate: PaletteStore,
        ui: PalettesUi,
        success_key: &'static str,
    ) {
        match persist_palette_candidate(candidate, |store| store.save_to_env()) {
            Ok(committed) => {
                ctx.host_mut().palettes = committed;
                ctx.palettes_ui = ui;
                let lang = ctx.lang;
                set_status(ctx, i18n::tr(lang, success_key), false);
            }
            Err(error) => {
                let lang = ctx.lang;
                let message =
                    i18n::tr_fmt(lang, i18n::PALETTES_SAVE_FAILED, &error.to_string());
                set_status(ctx, message, true);
            }
        }
    }

    fn set_palette_error(ctx: &mut SettingsContext, error: PaletteError) {
        let lang = ctx.lang;
        set_status(ctx, palette_error_text(lang, error), true);
    }

    fn palette_new(ctx: &mut SettingsContext) {
        let suggestion = {
            let store = ctx.host().palettes.clone();
            palette_new_name_suggestion(&store, ctx.lang)
        };
        start_new_palette_edit(&mut ctx.palettes_ui, &suggestion);
        ctx.repaint();
    }

    fn palette_rename_start(ctx: &mut SettingsContext) {
        let store = ctx.host().palettes.clone();
        if start_rename_palette_edit(&mut ctx.palettes_ui, &store) {
            ctx.repaint();
        }
    }

    fn palette_commit_name(ctx: &mut SettingsContext) {
        let Some(edit) = ctx.palettes_ui.name_edit.as_ref() else {
            return;
        };
        let kind = edit.kind;
        let name = edit.buffer.as_str().to_string();
        let mut candidate_store = ctx.host().palettes.clone();
        let mut candidate_ui = ctx.palettes_ui.clone();
        let result: Result<&'static str, PaletteError> = match kind {
            NameEditKind::New => {
                ui_create_palette(&mut candidate_store, &mut candidate_ui, &name)
                    .map(|_| i18n::PALETTES_STATUS_CREATED)
            }
            NameEditKind::Rename => {
                ui_rename_palette(&mut candidate_store, &mut candidate_ui, &name)
                    .map(|_| i18n::PALETTES_STATUS_RENAMED)
            }
        };
        match result {
            Ok(key) => {
                commit_palette_candidate(ctx, candidate_store, candidate_ui, key);
                settle_pending_tour(ctx);
            }
            Err(error) => set_palette_error(ctx, error),
        }
    }

    fn palette_delete(ctx: &mut SettingsContext) {
        let mut candidate_store = ctx.host().palettes.clone();
        let mut candidate_ui = ctx.palettes_ui.clone();
        match ui_delete_selected_palette(&mut candidate_store, &mut candidate_ui) {
            Ok(()) => {
                commit_palette_candidate(
                    ctx,
                    candidate_store,
                    candidate_ui,
                    i18n::PALETTES_STATUS_DELETED,
                );
                settle_pending_tour(ctx);
            }
            Err(error) => set_palette_error(ctx, error),
        }
    }

    fn palette_add_or_update(ctx: &mut SettingsContext) {
        let raw = ctx.palettes_ui.hex_text.as_str().to_string();
        let mut candidate_store = ctx.host().palettes.clone();
        let mut candidate_ui = ctx.palettes_ui.clone();
        match ui_primary_color(&mut candidate_store, &mut candidate_ui, &raw) {
            Ok(ColorPrimaryOutcome::Added(_)) => commit_palette_candidate(
                ctx,
                candidate_store,
                candidate_ui,
                i18n::PALETTES_STATUS_COLOR_ADDED,
            ),
            Ok(ColorPrimaryOutcome::Updated(_)) => commit_palette_candidate(
                ctx,
                candidate_store,
                candidate_ui,
                i18n::PALETTES_STATUS_COLOR_UPDATED,
            ),
            Err(error) => set_palette_error(ctx, error),
        }
    }

    fn palette_remove(ctx: &mut SettingsContext) {
        let mut candidate_store = ctx.host().palettes.clone();
        let mut candidate_ui = ctx.palettes_ui.clone();
        match ui_remove_color(&mut candidate_store, &mut candidate_ui) {
            Ok(_) => commit_palette_candidate(
                ctx,
                candidate_store,
                candidate_ui,
                i18n::PALETTES_STATUS_COLOR_REMOVED,
            ),
            Err(error) => set_palette_error(ctx, error),
        }
    }

    fn palette_move(ctx: &mut SettingsContext, delta: i8) {
        let mut candidate_store = ctx.host().palettes.clone();
        let mut candidate_ui = ctx.palettes_ui.clone();
        match ui_move_color(&mut candidate_store, &mut candidate_ui, delta) {
            Ok(_) => commit_palette_candidate(
                ctx,
                candidate_store,
                candidate_ui,
                i18n::PALETTES_STATUS_COLOR_MOVED,
            ),
            Err(error) => set_palette_error(ctx, error),
        }
    }

    fn palette_select_chip(ctx: &mut SettingsContext, index: usize) {
        disarm_destructive(ctx);
        let store = ctx.host().palettes.clone();
        let mut candidate_store = store.clone();
        let mut candidate_ui = ctx.palettes_ui.clone();
        let _ = select_palette_at(&mut candidate_ui, &mut candidate_store, index);
        candidate_ui.focus = PaletteFocus::PaletteList;
        if candidate_store != store {
            commit_palette_candidate(
                ctx,
                candidate_store,
                candidate_ui,
                i18n::PALETTES_STATUS_TARGET,
            );
        } else {
            ctx.palettes_ui = candidate_ui;
            ctx.repaint();
        }
    }

    fn palette_select_color(ctx: &mut SettingsContext, index: usize) {
        let store = ctx.host().palettes.clone();
        if select_color_at(&mut ctx.palettes_ui, &store, index) {
            disarm_destructive(ctx);
            ctx.repaint();
        }
    }

    fn ensure_palette_page_focus(ctx: &mut SettingsContext, store: &PaletteStore) {
        if palette_focus_enabled(ctx.palettes_ui.focus, store, &ctx.palettes_ui) {
            return;
        }
        ctx.palettes_ui.focus = if palette_focus_enabled(
            PaletteFocus::PagePrev,
            store,
            &ctx.palettes_ui,
        ) {
            PaletteFocus::PagePrev
        } else if palette_focus_enabled(PaletteFocus::PageNext, store, &ctx.palettes_ui) {
            PaletteFocus::PageNext
        } else {
            PaletteFocus::Hex
        };
    }

    fn palette_page_prev_action(ctx: &mut SettingsContext) {
        let store = ctx.host().palettes.clone();
        if palette_page_prev(&mut ctx.palettes_ui, &store) {
            ensure_palette_page_focus(ctx, &store);
            disarm_destructive(ctx);
            ctx.repaint();
        }
    }

    fn palette_page_next_action(ctx: &mut SettingsContext) {
        let store = ctx.host().palettes.clone();
        if palette_page_next(&mut ctx.palettes_ui, &store) {
            ensure_palette_page_focus(ctx, &store);
            disarm_destructive(ctx);
            ctx.repaint();
        }
    }

    fn palette_hex_cancel(ctx: &mut SettingsContext) {
        let store = ctx.host().palettes.clone();
        let color_len = ctx
            .palettes_ui
            .selected_palette(&store)
            .map(|palette| palette.colors.len())
            .unwrap_or(0);
        let selected_hex = ctx.palettes_ui.selected_color.and_then(|index| {
            ctx.palettes_ui
                .selected_palette(&store)
                .and_then(|palette| palette.colors.get(index).cloned())
        });
        if let Some(hex) = selected_hex {
            ctx.palettes_ui.hex_text.set(&hex);
        } else {
            ctx.palettes_ui.hex_text.clear();
        }
        ctx.palettes_ui.focus = if color_len > 0 {
            PaletteFocus::ColorGrid
        } else {
            PaletteFocus::Primary
        };
        ctx.repaint();
    }

    fn activate_palette_focus(ctx: &mut SettingsContext) {
        let keeps_armed = ctx.destructive.armed() == DestructiveKind::DeletePalette
            && ctx.palettes_ui.focus == PaletteFocus::Delete;
        if !keeps_armed && disarm_destructive(ctx) {
            ctx.repaint();
        }
        match ctx.palettes_ui.focus {
            PaletteFocus::TabGeneral => switch_tab(ctx, SettingsTab::General),
            PaletteFocus::TabPalettes => switch_tab(ctx, SettingsTab::Palettes),
            PaletteFocus::New => palette_new(ctx),
            PaletteFocus::Rename => palette_rename_start(ctx),
            PaletteFocus::Delete => begin_or_confirm_delete(ctx),
            PaletteFocus::PaletteList => {}
            PaletteFocus::ColorGrid => {
                let store = ctx.host().palettes.clone();
                let color_len = ctx
                    .palettes_ui
                    .selected_palette(&store)
                    .map(|palette| palette.colors.len())
                    .unwrap_or(0);
                if matches!(ctx.palettes_ui.selected_color, Some(index) if index < color_len) {
                    copy_palette_color(ctx);
                } else if color_len > 0 {
                    let index = (ctx.palettes_ui.page * COLOR_PAGE_SIZE).min(color_len - 1);
                    if select_color_at(&mut ctx.palettes_ui, &store, index) {
                        ctx.repaint();
                    }
                }
            }
            PaletteFocus::PagePrev => palette_page_prev_action(ctx),
            PaletteFocus::PageNext => palette_page_next_action(ctx),
            PaletteFocus::Hex => {
                ctx.palettes_ui.focus = PaletteFocus::Hex;
                ctx.repaint();
            }
            PaletteFocus::Primary => palette_add_or_update(ctx),
            PaletteFocus::Remove => palette_remove(ctx),
            PaletteFocus::MoveLeft => palette_move(ctx, -1),
            PaletteFocus::MoveRight => palette_move(ctx, 1),
        }
    }

    fn handle_palette_target(ctx: &mut SettingsContext, target: HitTarget) {
        match target {
            HitTarget::Tab(tab) => switch_tab(ctx, tab),
            HitTarget::PaletteChip(index) => palette_select_chip(ctx, index),
            HitTarget::ColorTile(index) => palette_select_color(ctx, index),
            HitTarget::ColorPagePrev => palette_page_prev_action(ctx),
            HitTarget::ColorPageNext => palette_page_next_action(ctx),
            HitTarget::PaletteNew => palette_new(ctx),
            HitTarget::PaletteRename => palette_rename_start(ctx),
            HitTarget::PaletteDelete => begin_or_confirm_delete(ctx),
            HitTarget::PaletteNameField => {}
            HitTarget::PaletteNameSave => palette_commit_name(ctx),
            HitTarget::PaletteNameCancel => {
                cancel_name_edit(&mut ctx.palettes_ui);
                ctx.repaint();
                settle_pending_tour(ctx);
            }
            HitTarget::HexField => {
                ctx.palettes_ui.focus = PaletteFocus::Hex;
                ctx.repaint();
            }
            HitTarget::ColorPickerButton => open_color_picker(ctx),
            HitTarget::ColorPrimary => palette_add_or_update(ctx),
            HitTarget::ColorRemove => palette_remove(ctx),
            HitTarget::ColorMoveLeft => palette_move(ctx, -1),
            HitTarget::ColorMoveRight => palette_move(ctx, 1),
            _ => {}
        }
    }

    fn cycle_palette_focus(ctx: &mut SettingsContext, reverse: bool) {
        disarm_destructive(ctx);
        let store = ctx.host().palettes.clone();
        let next = next_palette_focus(ctx.palettes_ui.focus, reverse, &store, &ctx.palettes_ui);
        if next != ctx.palettes_ui.focus {
            ctx.palettes_ui.focus = next;
            ctx.repaint();
        }
    }

    fn handle_palette_key(ctx: &mut SettingsContext, vk: u32, key_repeat: bool) {
        if vk == VK_ESCAPE_RECORDER && ctx.destructive.armed() != DestructiveKind::None {
            disarm_destructive(ctx);
            ctx.repaint();
            return;
        }
        if ctx.palettes_ui.name_edit.is_some() {
            match vk {
                VK_RETURN => palette_commit_name(ctx),
                VK_ESCAPE_RECORDER => {
                    cancel_name_edit(&mut ctx.palettes_ui);
                    ctx.repaint();
                    settle_pending_tour(ctx);
                }
                VK_BACK if name_edit_backspace(&mut ctx.palettes_ui) => ctx.repaint(),
                _ => {}
            }
            return;
        }
        if ctx.palettes_ui.focus == PaletteFocus::Hex {
            match vk {
                VK_RETURN => {
                    if disarm_destructive(ctx) {
                        ctx.repaint();
                    }
                    palette_add_or_update(ctx);
                    return;
                }
                VK_ESCAPE_RECORDER => {
                    palette_hex_cancel(ctx);
                    return;
                }
                VK_BACK => {
                    if hex_backspace(&mut ctx.palettes_ui) {
                        ctx.repaint();
                    }
                    return;
                }
                VK_TAB => {
                    let reverse = key_down(VK_SHIFT);
                    cycle_palette_focus(ctx, reverse);
                    return;
                }
                _ => {}
            }
        }
        match vk {
            VK_TAB => {
                let reverse = key_down(VK_SHIFT);
                cycle_palette_focus(ctx, reverse);
            }
            VK_RETURN | VK_SPACE => {
                let destructive = ctx.palettes_ui.focus == PaletteFocus::Delete;
                if activation_blocked_by_repeat(destructive, key_repeat) {
                    return;
                }
                activate_palette_focus(ctx)
            }
            VK_LEFT | VK_UP | VK_RIGHT | VK_DOWN => {
                disarm_destructive(ctx);
                let arrow = match vk {
                    VK_LEFT => Arrow::Left,
                    VK_UP => Arrow::Up,
                    VK_RIGHT => Arrow::Right,
                    _ => Arrow::Down,
                };
                let store = ctx.host().palettes.clone();
                let mut candidate_store = store.clone();
                let mut candidate_ui = ctx.palettes_ui.clone();
                match palette_arrow(&mut candidate_ui, &mut candidate_store, arrow) {
                    PaletteNav::SwitchTab(tab) => switch_tab(ctx, tab),
                    PaletteNav::SelectionChanged if candidate_store != store => {
                        commit_palette_candidate(
                            ctx,
                            candidate_store,
                            candidate_ui,
                            i18n::PALETTES_STATUS_TARGET,
                        );
                    }
                    PaletteNav::FocusChanged
                    | PaletteNav::SelectionChanged
                    | PaletteNav::None => {
                        ctx.palettes_ui = candidate_ui;
                        ctx.repaint();
                    }
                }
            }
            _ => {}
        }
    }

    struct TextOp {
        font: HFONT,
        text: String,
        rect: UiRect,
        color: Rgb,
        flags: DRAW_TEXT_FORMAT,
    }

    struct IconOp {
        icon: HICON,
        rect: UiRect,
    }

    struct CaretOp {
        font: HFONT,
        prefix: String,
        origin_left: i32,
        top: i32,
        height: i32,
        max_right: i32,
        color: Rgb,
    }

    struct Scene {
        canvas: Canvas,
        texts: Vec<TextOp>,
        icons: Vec<IconOp>,
        carets: Vec<CaretOp>,
    }

    impl Scene {
        fn new(width: i32, height: i32, background: Rgb) -> Self {
            Self {
                canvas: Canvas::new(width, height, background),
                texts: Vec::new(),
                icons: Vec::new(),
                carets: Vec::new(),
            }
        }

        fn transparent(width: i32, height: i32) -> Self {
            Self {
                canvas: Canvas::transparent(width, height),
                texts: Vec::new(),
                icons: Vec::new(),
                carets: Vec::new(),
            }
        }

        fn fill_rect(&mut self, rect: UiRect, color: Rgb) {
            self.canvas
                .fill_rect(rect.left, rect.top, rect.width, rect.height, color);
        }

        fn fill_round_rect(
            &mut self,
            rect: UiRect,
            radius: i32,
            fill: Rgb,
            border: Option<(Rgb, i32)>,
        ) {
            self.canvas.fill_round_rect(
                rect.left,
                rect.top,
                rect.width,
                rect.height,
                radius,
                fill,
                border,
            );
        }

        fn focus_halo(&mut self, rect: UiRect, radius: i32, color: Rgb) {
            let halo = UiRect::new(rect.left - 2, rect.top - 2, rect.width + 4, rect.height + 4);
            self.fill_round_rect(halo, radius + 2, color, None);
        }

        fn fill_ellipse(&mut self, rect: UiRect, fill: Rgb, border: Option<(Rgb, i32)>) {
            self.canvas
                .fill_ellipse(rect.left, rect.top, rect.width, rect.height, fill, border);
        }

        fn text(
            &mut self,
            font: HFONT,
            text: &str,
            rect: UiRect,
            color: Rgb,
            flags: DRAW_TEXT_FORMAT,
        ) {
            if text.is_empty() || font.0.is_null() {
                return;
            }
            self.texts.push(TextOp {
                font,
                text: text.to_string(),
                rect,
                color,
                flags,
            });
        }

        fn icon(&mut self, icon: HICON, rect: UiRect) {
            self.icons.push(IconOp { icon, rect });
        }

        #[allow(clippy::too_many_arguments)]
        fn caret(
            &mut self,
            font: HFONT,
            prefix: &str,
            origin_left: i32,
            top: i32,
            height: i32,
            max_right: i32,
            color: Rgb,
        ) {
            if font.0.is_null() {
                return;
            }
            self.carets.push(CaretOp {
                font,
                prefix: prefix.to_string(),
                origin_left,
                top,
                height,
                max_right,
                color,
            });
        }

        fn paint_overlay(&self, hdc: HDC) {
            for item in &self.icons {
                unsafe {
                    let _ = DrawIconEx(
                        hdc,
                        item.rect.left,
                        item.rect.top,
                        item.icon,
                        item.rect.width,
                        item.rect.height,
                        0,
                        None,
                        DI_NORMAL,
                    );
                }
            }
            for item in &self.texts {
                draw_text(
                    hdc, item.font, &item.text, item.rect, item.color, item.flags,
                );
            }
            for item in &self.carets {
                unsafe {
                    let old_font = SelectObject(hdc, HGDIOBJ(item.font.0));
                    let mut size = SIZE::default();
                    if !item.prefix.is_empty() {
                        let wide_prefix: Vec<u16> = item.prefix.encode_utf16().collect();
                        let _ = GetTextExtentPoint32W(hdc, &wide_prefix, &mut size);
                    }
                    SelectObject(hdc, old_font);
                    let x = (item.origin_left + size.cx)
                        .min(item.max_right - 2)
                        .max(item.origin_left);
                    let color = colorref(item.color);
                    for y in item.top..(item.top + item.height) {
                        let _ = SetPixelV(hdc, x, y, color);
                        let _ = SetPixelV(hdc, x + 1, y, color);
                    }
                }
            }
        }
    }

    fn draw_text(
        hdc: HDC,
        font: HFONT,
        text: &str,
        rect: UiRect,
        color: Rgb,
        flags: DRAW_TEXT_FORMAT,
    ) {
        if text.is_empty() || font.0.is_null() {
            return;
        }
        let mut wide_text: Vec<u16> = text.encode_utf16().collect();
        let mut bounds = RECT {
            left: rect.left,
            top: rect.top,
            right: rect.right(),
            bottom: rect.bottom(),
        };
        unsafe {
            let old_font = SelectObject(hdc, HGDIOBJ(font.0));
            let _ = SetBkMode(hdc, TRANSPARENT);
            let _ = SetTextColor(hdc, colorref(color));
            let _ = DrawTextW(hdc, &mut wide_text, &mut bounds, flags);
            SelectObject(hdc, old_font);
        }
    }

    fn draw_card(scene: &mut Scene, palette: &SettingsPalette, rect: UiRect) {
        scene.fill_round_rect(
            rect,
            24,
            palette.surface_high,
            Some((palette.card_border, 1)),
        );
    }

    fn paint_header(ctx: &SettingsContext, scene: &mut Scene) {
        let palette = &ctx.palette;
        let logo = header_logo_rect();
        ui::paint_tilted_round_rect(
            &mut scene.canvas,
            logo.left + logo.width / 2,
            logo.top + logo.height / 2,
            logo.width,
            logo.height,
            17,
            -5.0,
            palette.accent_soft,
            Some((palette.accent, 1)),
        );
        if let Some(icon) = ctx.big_icon.as_ref() {
            scene.icon(icon.handle(), header_icon_rect());
        }
        scene.text(
            ctx.fonts.title,
            "mrpicker",
            header_title_rect(),
            palette.text,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        let subtitle = i18n::tr_fmt(
            ctx.lang,
            HEADER_SUBTITLE_FORMAT,
            env!("CARGO_PKG_VERSION"),
        );
        scene.text(
            ctx.fonts.subtitle,
            &subtitle,
            header_subtitle_rect(),
            palette.muted_text,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        scene.fill_round_rect(header_accent_rect(), 1, palette.accent, None);
        scene.fill_rect(header_line_rect(), palette.card_border);
        paint_tabs(ctx, scene);
    }

    fn paint_tabs(ctx: &SettingsContext, scene: &mut Scene) {
        let palette = &ctx.palette;
        scene.fill_round_rect(
            tabs_track_rect(),
            21,
            palette.control_bg,
            Some((palette.card_border, 1)),
        );
        let tabs = [
            (SettingsTab::General, tab_general_rect(), i18n::SETTINGS_TAB_GENERAL),
            (SettingsTab::Palettes, tab_palettes_rect(), i18n::SETTINGS_TAB_PALETTES),
        ];
        for (tab, rect, key) in tabs {
            let selected = ctx.tab == tab;
            let focused = ctx.has_focus
                && match ctx.tab {
                    SettingsTab::General => match tab {
                        SettingsTab::General => ctx.focus == FOCUS_TAB_GENERAL,
                        SettingsTab::Palettes => ctx.focus == FOCUS_TAB_PALETTES,
                    },
                    SettingsTab::Palettes => match tab {
                        SettingsTab::General => ctx.palettes_ui.focus == PaletteFocus::TabGeneral,
                        SettingsTab::Palettes => ctx.palettes_ui.focus == PaletteFocus::TabPalettes,
                    },
                };
            let state = ControlState {
                hovered: ctx.hover == HitTarget::Tab(tab),
                pressed: ctx.pressed == HitTarget::Tab(tab),
                focused,
                ..ControlState::normal()
            };
            let style = ui::resolve_segment_style(&ctx.theme, selected, state);
            ui::paint_surface(&mut scene.canvas, rect, &style);
            scene.text(
                ctx.fonts.body_strong,
                i18n::tr(ctx.lang, key),
                rect,
                style.text,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_kit_button(
        ctx: &SettingsContext,
        scene: &mut Scene,
        rect: UiRect,
        label: &str,
        variant: ButtonVariant,
        state: ControlState,
        leading: Option<Icon>,
        trailing: Option<Icon>,
    ) {
        let style = ui::resolve_button_style(&ctx.theme, variant, state);
        ui::paint_surface(&mut scene.canvas, rect, &style);
        let layout = ui::button_layout(rect, variant, leading.is_some(), trailing.is_some());
        if let (Some(icon), Some(icon_rect)) = (leading, layout.leading_icon) {
            icons::draw_icon(
                &mut scene.canvas,
                icon,
                layout.icon_size,
                icon_rect.left,
                icon_rect.top,
                style.icon,
            );
        }
        if let (Some(icon), Some(icon_rect)) = (trailing, layout.trailing_icon) {
            icons::draw_icon(
                &mut scene.canvas,
                icon,
                layout.icon_size,
                icon_rect.left,
                icon_rect.top,
                style.icon,
            );
        }
        if let Some(label_rect) = layout.label
            && !label.is_empty()
        {
            scene.text(
                ctx.fonts.small_strong,
                label,
                label_rect,
                style.text,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }
    }

    fn paint_icon_button(
        ctx: &SettingsContext,
        scene: &mut Scene,
        rect: UiRect,
        icon: Icon,
        accessible_label: &str,
        state: ControlState,
    ) {
        // No tooltip layer exists in the settings window yet; the accessible
        // label is kept at every call site for future metadata/automation.
        let _ = accessible_label;
        let style = ui::resolve_button_style(&ctx.theme, ButtonVariant::IconOnly, state);
        ui::paint_surface(&mut scene.canvas, rect, &style);
        let layout = ui::button_layout(rect, ButtonVariant::IconOnly, true, false);
        if let Some(icon_rect) = layout.leading_icon {
            icons::draw_icon(
                &mut scene.canvas,
                icon,
                layout.icon_size,
                icon_rect.left,
                icon_rect.top,
                style.icon,
            );
        }
    }

    fn paint_section_title(
        ctx: &SettingsContext,
        scene: &mut Scene,
        title: &str,
        rect: UiRect,
        icon: Option<Icon>,
        color: Rgb,
    ) {
        if let Some(icon) = icon {
            let icon_rect = UiRect::new(
                rect.left,
                rect.top + (rect.height - 16) / 2,
                16,
                16,
            );
            icons::draw_icon(
                &mut scene.canvas,
                icon,
                crate::icons::IconSize::Px16,
                icon_rect.left,
                icon_rect.top,
                color,
            );
            let text_rect = UiRect::new(
                rect.left + 22,
                rect.top,
                (rect.width - 22).max(0),
                rect.height,
            );
            scene.text(
                ctx.fonts.section,
                title,
                text_rect,
                color,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        } else {
            scene.text(
                ctx.fonts.section,
                title,
                rect,
                color,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE,
            );
        }
    }

    fn paint_hotkey_card(ctx: &SettingsContext, scene: &mut Scene) {
        let palette = &ctx.palette;
        let card = hotkey_card_rect();
        draw_card(scene, palette, card);
        scene.text(
            ctx.fonts.section,
            i18n::tr(ctx.lang, HOTKEY_SECTION),
            hotkey_title_rect(),
            palette.muted_text,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );

        let recorder = recorder_rect();
        let recording_pick = ctx.recording;
        let focused = ctx.has_focus && ctx.focus == FOCUS_RECORDER;
        let hovered = ctx.hover == HitTarget::Control(FOCUS_RECORDER);
        let pressed = ctx.pressed == HitTarget::Control(FOCUS_RECORDER);
        let mut field_style = ui::resolve_text_field_style(
            &ctx.theme,
            TextFieldState {
                focused: recording_pick || focused,
                hovered,
                pressed,
                disabled: false,
                invalid: false,
            },
        );
        if recording_pick {
            field_style.surface.fill = palette.accent_soft;
            field_style.surface.border = Some((palette.accent, 2));
            field_style.surface.focus_halo = None;
            field_style.text = palette.accent;
            field_style.placeholder = palette.muted_text;
            field_style.caret = palette.accent;
        }
        ui::paint_text_field(&mut scene.canvas, recorder, &field_style);
        let chord = current_hotkey_text(ctx);
        let label = recorder_label(recording_pick, ctx.lang, &chord);
        let text_rect = UiRect::new(
            recorder.left + 16,
            recorder.top,
            recorder.width - 32,
            recorder.height,
        );
        scene.text(
            ctx.fonts.control,
            &label,
            text_rect,
            field_style.text,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );

        if !ctx.hotkey_message.is_empty() {
            let color = if ctx.hotkey_msg_error {
                palette.error
            } else {
                palette.muted_text
            };
            scene.text(
                ctx.fonts.small,
                &ctx.hotkey_message,
                hotkey_message_rect(),
                color,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }
    }

    fn paint_format_card(ctx: &SettingsContext, scene: &mut Scene) {
        let palette = &ctx.palette;
        let theme = &ctx.theme;
        let card = format_card_rect();
        draw_card(scene, palette, card);
        scene.text(
            ctx.fonts.section,
            i18n::tr(ctx.lang, FORMAT_SECTION),
            format_title_rect(),
            palette.muted_text,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );

        let sample = latest_sample_color(ctx);
        let labels = format_choice_labels(ctx.lang, sample);
        let selected = ctx.host().config.default_format;
        for (index, (name, value)) in labels.iter().enumerate() {
            let row = format_row_rect(index);
            let format = ColorFormat::ALL[index];
            let is_selected = format == selected;
            let control_index = FOCUS_FORMAT_HEX + index;
            let focused = ctx.has_focus && ctx.focus == control_index;
            let hovered = ctx.hover == HitTarget::Control(control_index);
            let pressed = ctx.pressed == HitTarget::Control(control_index);
            let fill = if is_selected {
                theme.accent_soft
            } else if pressed {
                theme.pressed
            } else if hovered {
                theme.hover
            } else {
                theme.control
            };
            let border = if focused || is_selected {
                Some((theme.accent, 2))
            } else if hovered || pressed {
                Some((theme.accent, 1))
            } else {
                Some((theme.border, 1))
            };
            let surface = ui::SurfaceStyle {
                fill,
                border,
                text: theme.text,
                icon: theme.text,
                radius: 18,
                focus_halo: if focused { Some(theme.accent) } else { None },
            };
            ui::paint_surface(&mut scene.canvas, row, &surface);

            let indicator = format_indicator_rect(index);
            let indicator_border = if is_selected { theme.accent } else { theme.muted };
            scene.fill_ellipse(
                indicator,
                fill,
                Some((indicator_border, if is_selected { 2 } else { 1 })),
            );
            if is_selected {
                let dot = UiRect::new(indicator.left + 4, indicator.top + 4, 6, 6);
                scene.fill_ellipse(dot, theme.accent, Some((theme.accent, 1)));
            }

            scene.text(
                ctx.fonts.body_strong,
                name,
                format_name_rect(index),
                if is_selected {
                    theme.text
                } else {
                    theme.control_text
                },
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
            scene.text(
                ctx.fonts.small,
                value,
                format_sample_rect(index),
                if is_selected {
                    theme.text
                } else {
                    theme.muted
                },
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }

        let preview = format_preview_rect();
        scene.fill_round_rect(preview, 11, sample, Some((theme.border, 1)));
        let hex = sample.to_hex();
        scene.text(
            ctx.fonts.small_strong,
            &hex,
            preview,
            contrast_text(sample),
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
    }

    fn paint_behaviour_card(ctx: &SettingsContext, scene: &mut Scene) {
        let palette = &ctx.palette;
        let theme = &ctx.theme;
        draw_card(scene, palette, behaviour_card_rect());
        scene.text(
            ctx.fonts.section,
            i18n::tr(ctx.lang, BEHAVIOUR_SECTION),
            behaviour_title_rect(),
            palette.muted_text,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );

        let focused = ctx.has_focus && ctx.focus == FOCUS_AUTOSTART;
        let hovered = ctx.hover == HitTarget::Control(FOCUS_AUTOSTART);
        let pressed = ctx.pressed == HitTarget::Control(FOCUS_AUTOSTART);
        let state = ControlState {
            hovered,
            pressed,
            focused,
            ..ControlState::normal()
        };
        if let Some(row_style) = ui::resolve_row_highlight(theme, state) {
            ui::paint_surface(&mut scene.canvas, autostart_hit_rect(), &row_style);
        }
        ui::paint_switch(
            &mut scene.canvas,
            theme,
            toggle_rect(),
            ctx.autostart_on,
            state,
        );
        scene.text(
            ctx.fonts.body_strong,
            i18n::tr(ctx.lang, AUTOSTART_LABEL),
            autostart_label_rect(),
            theme.text,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
    }

    fn paint_language_card(ctx: &SettingsContext, scene: &mut Scene) {
        let palette = &ctx.palette;
        draw_card(scene, palette, language_card_rect());
        scene.text(
            ctx.fonts.section,
            i18n::tr(ctx.lang, LANGUAGE_SECTION),
            language_title_rect(),
            palette.muted_text,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );

        scene.fill_round_rect(
            language_track_rect(),
            20,
            palette.control_bg,
            Some((palette.card_border, 1)),
        );
        let selected = i18n::language_choice(ctx.host().config.language.as_deref());
        let choices = [
            (LanguageChoice::System, LANGUAGE_SYSTEM),
            (LanguageChoice::English, LANGUAGE_ENGLISH),
            (LanguageChoice::Spanish, LANGUAGE_SPANISH),
        ];
        for (index, (choice, key)) in choices.into_iter().enumerate() {
            let segment = language_segment_rect(index);
            let is_selected = choice == selected;
            let control_index = FOCUS_LANG_SYSTEM + index;
            let focused = ctx.has_focus && ctx.focus == control_index;
            let state = ControlState {
                hovered: ctx.hover == HitTarget::Control(control_index),
                pressed: ctx.pressed == HitTarget::Control(control_index),
                focused,
                ..ControlState::normal()
            };
            let style = ui::resolve_segment_style(&ctx.theme, is_selected, state);
            ui::paint_surface(&mut scene.canvas, segment, &style);
            scene.text(
                ctx.fonts.small_strong,
                i18n::tr(ctx.lang, key),
                segment,
                style.text,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }
    }

    fn paint_history_card(ctx: &SettingsContext, scene: &mut Scene) {
        let palette = &ctx.palette;
        let theme = &ctx.theme;
        draw_card(scene, palette, history_card_rect());
        paint_section_title(
            ctx,
            scene,
            i18n::tr(ctx.lang, HISTORY_SECTION),
            history_title_rect(),
            Some(Icon::History),
            palette.muted_text,
        );

        let entries = ctx.host().history.entries();
        let has_history = !entries.is_empty();
        let clear_armed = ctx.destructive.is_armed(DestructiveKind::ClearHistory);
        let clear = clear_history_rect();
        let clear_state = ControlState {
            hovered: ctx.hover == HitTarget::Control(FOCUS_CLEAR_HISTORY),
            pressed: ctx.pressed == HitTarget::Control(FOCUS_CLEAR_HISTORY),
            focused: ctx.has_focus && ctx.focus == FOCUS_CLEAR_HISTORY,
            armed: clear_armed,
            ..ControlState::normal()
        };
        paint_kit_button(
            ctx,
            scene,
            clear,
            &clear_label(clear_armed, ctx.lang),
            ButtonVariant::Secondary,
            clear_state,
            Some(Icon::Trash),
            None,
        );

        if !has_history {
            let empty = history_grid_rect();
            scene.fill_round_rect(
                empty,
                18,
                theme.control,
                Some((theme.card_border, 1)),
            );
            let hotkey = current_hotkey_text(ctx);
            scene.text(
                ctx.fonts.body,
                &history_empty_text(ctx.lang, &hotkey),
                empty,
                theme.muted,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
            return;
        }

        scene.text(
            ctx.fonts.small,
            i18n::tr(ctx.lang, i18n::HISTORY_COPY_HINT),
            history_helper_rect(),
            theme.muted,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );

        let history_focus = ctx.has_focus && ctx.focus == FOCUS_HISTORY_GRID;
        for (index, hex) in entries.iter().enumerate().take(HISTORY_LIMIT) {
            let Some(rgb) = crate::color::parse_hex(hex) else {
                continue;
            };
            let tile = history_tile_rect(index);
            let state = ControlState {
                hovered: ctx.hover == HitTarget::HistoryTile(index),
                pressed: ctx.pressed == HitTarget::HistoryTile(index),
                focused: history_focus && ctx.history_selected == Some(index),
                ..ControlState::normal()
            };
            let style = ui::resolve_swatch_tile_style(theme, SwatchTileKind::History, state);
            ui::paint_swatch_tile(
                &mut scene.canvas,
                tile,
                history_tile_swatch_rect(index),
                rgb,
                &style,
            );
            scene.text(
                ctx.fonts.small,
                hex,
                history_tile_label_rect(index),
                style.label,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }
    }

    fn paint_palettes_card(ctx: &SettingsContext, scene: &mut Scene) {
        let palette_theme = &ctx.palette;
        let theme = &ctx.theme;
        let store = &ctx.host().palettes;
        let ui = &ctx.palettes_ui;
        let lang = ctx.lang;
        draw_card(scene, palette_theme, palettes_card_rect());
        paint_section_title(
            ctx,
            scene,
            i18n::tr(lang, i18n::SETTINGS_TAB_PALETTES),
            palettes_title_rect(),
            Some(Icon::Palette),
            palette_theme.muted_text,
        );

        let selected_palette = ui.selected_palette(store);
        let new_enabled = store.palettes.len() < MAX_PALETTES;
        let has_selection = selected_palette.is_some();
        let delete_armed = ctx.destructive.is_armed(DestructiveKind::DeletePalette);
        paint_kit_button(
            ctx,
            scene,
            palette_new_rect(),
            i18n::tr(lang, i18n::PALETTES_NEW),
            ButtonVariant::Secondary,
            ControlState {
                hovered: ctx.hover == HitTarget::PaletteNew,
                pressed: ctx.pressed == HitTarget::PaletteNew,
                focused: ctx.has_focus && ui.focus == PaletteFocus::New,
                disabled: !new_enabled,
                ..ControlState::normal()
            },
            Some(Icon::Plus),
            None,
        );
        paint_kit_button(
            ctx,
            scene,
            palette_rename_rect(),
            i18n::tr(lang, i18n::PALETTES_RENAME),
            ButtonVariant::Secondary,
            ControlState {
                hovered: ctx.hover == HitTarget::PaletteRename,
                pressed: ctx.pressed == HitTarget::PaletteRename,
                focused: ctx.has_focus && ui.focus == PaletteFocus::Rename,
                disabled: !has_selection,
                ..ControlState::normal()
            },
            Some(Icon::Edit),
            None,
        );
        paint_kit_button(
            ctx,
            scene,
            palette_delete_rect(),
            &delete_label(delete_armed, lang),
            ButtonVariant::Secondary,
            ControlState {
                hovered: ctx.hover == HitTarget::PaletteDelete,
                pressed: ctx.pressed == HitTarget::PaletteDelete,
                focused: ctx.has_focus && ui.focus == PaletteFocus::Delete,
                disabled: !has_selection,
                armed: delete_armed,
                ..ControlState::normal()
            },
            Some(Icon::Trash),
            None,
        );

        if let Some(edit) = ui.name_edit.as_ref() {
            let field = palette_name_field_rect();
            let field_style = ui::resolve_text_field_style(
                theme,
                TextFieldState {
                    focused: true,
                    ..TextFieldState::default()
                },
            );
            ui::paint_text_field(&mut scene.canvas, field, &field_style);
            let layout = ui::text_field_layout(field);
            if edit.buffer.as_str().is_empty() {
                scene.text(
                    ctx.fonts.body,
                    i18n::tr(lang, i18n::PALETTES_NAME_PLACEHOLDER),
                    layout.text_rect,
                    field_style.placeholder,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
                );
            } else {
                scene.text(
                    ctx.fonts.body_strong,
                    edit.buffer.as_str(),
                    layout.text_rect,
                    field_style.text,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
                );
            }
            scene.caret(
                ctx.fonts.body_strong,
                edit.buffer.as_str(),
                layout.caret_left,
                layout.caret_top,
                layout.caret_height,
                layout.caret_max_right,
                field_style.caret,
            );
            paint_kit_button(
                ctx,
                scene,
                palette_name_save_rect(),
                i18n::tr(lang, i18n::PALETTES_SAVE),
                ButtonVariant::Primary,
                ControlState {
                    hovered: ctx.hover == HitTarget::PaletteNameSave,
                    pressed: ctx.pressed == HitTarget::PaletteNameSave,
                    ..ControlState::normal()
                },
                None,
                None,
            );
            paint_kit_button(
                ctx,
                scene,
                palette_name_cancel_rect(),
                i18n::tr(lang, i18n::PALETTES_CANCEL),
                ButtonVariant::Secondary,
                ControlState {
                    hovered: ctx.hover == HitTarget::PaletteNameCancel,
                    pressed: ctx.pressed == HitTarget::PaletteNameCancel,
                    ..ControlState::normal()
                },
                None,
                None,
            );
        } else {
            let info = if let Some(palette) = selected_palette {
                let count = palette.colors.len().to_string();
                i18n::tr_fmt2(
                    lang,
                    i18n::PALETTES_INFO_TARGET_FORMAT,
                    &palette.name,
                    &count,
                )
            } else {
                i18n::tr(lang, i18n::PALETTES_NO_SELECTION).to_string()
            };
            scene.text(
                if has_selection {
                    ctx.fonts.small_strong
                } else {
                    ctx.fonts.small
                },
                &info,
                palette_info_rect(),
                if has_selection {
                    theme.text
                } else {
                    theme.muted
                },
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }

        scene.text(
            ctx.fonts.small,
            i18n::tr(lang, i18n::PALETTES_TARGET_HINT),
            palettes_target_hint_rect(),
            theme.muted,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );

        if store.palettes.is_empty() {
            let empty = palette_empty_rect();
            scene.fill_round_rect(
                empty,
                18,
                theme.control,
                Some((theme.card_border, 1)),
            );
            scene.text(
                ctx.fonts.body,
                i18n::tr(lang, i18n::PALETTES_EMPTY),
                empty,
                theme.muted,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
            return;
        }

        for (index, palette) in store.palettes.iter().enumerate().take(MAX_PALETTES) {
            let chip = palette_chip_rect(index);
            let selected = ui.selected_palette.as_deref() == Some(palette.id.as_str());
            let target = store.active.as_deref() == Some(palette.id.as_str());
            let focused = ctx.has_focus && ui.focus == PaletteFocus::PaletteList && selected;
            let state = ControlState {
                hovered: ctx.hover == HitTarget::PaletteChip(index),
                pressed: ctx.pressed == HitTarget::PaletteChip(index),
                focused,
                ..ControlState::normal()
            };
            let style = ui::resolve_chip_style(theme, selected, state);
            ui::paint_surface(&mut scene.canvas, chip, &style);
            scene.text(
                ctx.fonts.small_strong,
                &palette.name,
                palette_chip_label_rect(index),
                style.text,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
            if target {
                let pill = palette_chip_target_rect(index);
                let badge = ui::resolve_badge_style(theme, BadgeKind::Target);
                ui::paint_badge(&mut scene.canvas, pill, &badge);
                let text_rect = UiRect::new(
                    pill.left + 2,
                    pill.top,
                    pill.width - 4,
                    pill.height,
                );
                scene.text(
                    ctx.fonts.tiny,
                    i18n::tr(lang, i18n::PALETTES_TARGET),
                    text_rect,
                    badge.text,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
                );
            } else {
                scene.text(
                    ctx.fonts.small,
                    &palette.colors.len().to_string(),
                    palette_chip_count_rect(index),
                    theme.muted,
                    DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
                );
            }
        }
    }

    fn paint_color_picker_trigger(
        ctx: &SettingsContext,
        scene: &mut Scene,
        rect: UiRect,
        color: Rgb,
        enabled: bool,
    ) {
        let theme = &ctx.theme;
        if !enabled {
            let state = ControlState {
                disabled: true,
                ..ControlState::normal()
            };
            let style = ui::resolve_button_style(theme, ButtonVariant::IconOnly, state);
            ui::paint_surface(&mut scene.canvas, rect, &style);
            let layout = ui::button_layout(rect, ButtonVariant::IconOnly, true, false);
            if let Some(icon_rect) = layout.leading_icon {
                icons::draw_icon(
                    &mut scene.canvas,
                    Icon::ColorPicker,
                    layout.icon_size,
                    icon_rect.left,
                    icon_rect.top,
                    style.icon,
                );
            }
            return;
        }
        let hovered = ctx.hover == HitTarget::ColorPickerButton;
        let pressed = ctx.pressed == HitTarget::ColorPickerButton;
        let border = if pressed || hovered {
            (theme.accent, 2)
        } else {
            (theme.border, 1)
        };
        scene.fill_round_rect(rect, 12, color, Some(border));
        ui::paint_icon(
            &mut scene.canvas,
            Icon::ColorPicker,
            IconSize::Px16,
            rect,
            contrast_text(color),
        );
    }

    fn paint_color_card(ctx: &SettingsContext, scene: &mut Scene) {
        let palette_theme = &ctx.palette;
        let theme = &ctx.theme;
        let store = &ctx.host().palettes;
        let ui = &ctx.palettes_ui;
        let lang = ctx.lang;
        draw_card(scene, palette_theme, color_card_rect());
        let selected_palette = ui.selected_palette(store);
        let title = if let Some(palette) = selected_palette {
            palette_colors_title(lang, &palette.name)
        } else {
            i18n::tr(lang, i18n::PALETTES_COLORS_SECTION).to_string()
        };
        paint_section_title(
            ctx,
            scene,
            &title,
            color_title_rect(),
            Some(Icon::ColorSwatch),
            theme.muted,
        );

        let colors_len = selected_palette
            .map(|palette| palette.colors.len())
            .unwrap_or(0);
        if selected_palette.is_none() {
            let empty = color_empty_rect();
            scene.fill_round_rect(
                empty,
                18,
                theme.control,
                Some((theme.card_border, 1)),
            );
            scene.text(
                ctx.fonts.body,
                i18n::tr(lang, i18n::PALETTES_NO_SELECTION),
                empty,
                theme.muted,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        } else if colors_len == 0 {
            let empty = color_empty_rect();
            scene.fill_round_rect(
                empty,
                18,
                theme.control,
                Some((theme.card_border, 1)),
            );
            scene.text(
                ctx.fonts.body,
                i18n::tr(lang, i18n::PALETTES_COLORS_EMPTY),
                empty,
                theme.muted,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        } else if let Some(palette) = selected_palette {
            let start = ui.page * COLOR_PAGE_SIZE;
            if start < colors_len {
                let visible = (colors_len - start).min(COLOR_PAGE_SIZE);
                for slot in 0..visible {
                    let index = start + slot;
                    let Some(hex) = palette.colors.get(index) else {
                        continue;
                    };
                    let Some(rgb) = crate::color::parse_hex(hex) else {
                        continue;
                    };
                    let tile = color_tile_rect(slot);
                    let selected = ui.selected_color == Some(index);
                    let focused =
                        ctx.has_focus && ui.focus == PaletteFocus::ColorGrid && selected;
                    let state = ControlState {
                        hovered: ctx.hover == HitTarget::ColorTile(index),
                        pressed: ctx.pressed == HitTarget::ColorTile(index),
                        focused,
                        selected,
                        ..ControlState::normal()
                    };
                    let style =
                        ui::resolve_swatch_tile_style(theme, SwatchTileKind::Palette, state);
                    ui::paint_swatch_tile(
                        &mut scene.canvas,
                        tile,
                        color_tile_swatch_rect(slot),
                        rgb,
                        &style,
                    );
                    scene.text(
                        ctx.fonts.small,
                        hex,
                        color_tile_label_rect(slot),
                        style.label,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
                    );
                }
            }
        }

        if let Some(_palette) = selected_palette {
            let page_count = color_page_count(colors_len);
            let prev_enabled = ui.page > 0;
            let next_enabled = ui.page + 1 < page_count;
            paint_icon_button(
                ctx,
                scene,
                color_page_prev_rect(),
                Icon::ChevronLeft,
                i18n::tr(lang, i18n::PALETTES_PREV_PAGE),
                ControlState {
                    hovered: ctx.hover == HitTarget::ColorPagePrev,
                    pressed: ctx.pressed == HitTarget::ColorPagePrev,
                    focused: ctx.has_focus && ui.focus == PaletteFocus::PagePrev,
                    disabled: !prev_enabled,
                    ..ControlState::normal()
                },
            );
            paint_icon_button(
                ctx,
                scene,
                color_page_next_rect(),
                Icon::ChevronRight,
                i18n::tr(lang, i18n::PALETTES_NEXT_PAGE),
                ControlState {
                    hovered: ctx.hover == HitTarget::ColorPageNext,
                    pressed: ctx.pressed == HitTarget::ColorPageNext,
                    focused: ctx.has_focus && ui.focus == PaletteFocus::PageNext,
                    disabled: !next_enabled,
                    ..ControlState::normal()
                },
            );
            let page_label = palette_page_label(lang, ui.page + 1, page_count);
            scene.text(
                ctx.fonts.small_strong,
                &page_label,
                color_page_label_rect(),
                theme.muted,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }

        let has_palette = selected_palette.is_some();
        let valid_color = ui
            .selected_color
            .map(|index| index < colors_len)
            .unwrap_or(false);
        paint_color_picker_trigger(
            ctx,
            scene,
            color_picker_button_rect(),
            picker_trigger_color(ctx),
            has_palette,
        );
        let hex_focused = ctx.has_focus && ui.focus == PaletteFocus::Hex;
        let hex_field = hex_field_rect();
        let hex_hovered = ctx.hover == HitTarget::HexField;
        let hex_pressed = ctx.pressed == HitTarget::HexField;
        let invalid = has_palette
            && !ui.hex_text.as_str().is_empty()
            && crate::color::parse_hex(ui.hex_text.as_str()).is_none();
        let field_style = ui::resolve_text_field_style(
            theme,
            TextFieldState {
                focused: hex_focused && has_palette,
                hovered: hex_hovered,
                pressed: hex_pressed,
                disabled: !has_palette,
                invalid,
            },
        );
        ui::paint_text_field(&mut scene.canvas, hex_field, &field_style);
        let layout = ui::text_field_layout(hex_field);
        if ui.hex_text.as_str().is_empty() {
            scene.text(
                ctx.fonts.body,
                i18n::tr(lang, i18n::PALETTES_HEX_PLACEHOLDER),
                layout.text_rect,
                field_style.placeholder,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        } else {
            scene.text(
                ctx.fonts.body_strong,
                ui.hex_text.as_str(),
                layout.text_rect,
                field_style.text,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }
        if has_palette && hex_focused {
            scene.caret(
                ctx.fonts.body_strong,
                ui.hex_text.as_str(),
                layout.caret_left,
                layout.caret_top,
                layout.caret_height,
                layout.caret_max_right,
                field_style.caret,
            );
        }

        let primary_label = if ui.selected_color.is_some() {
            i18n::tr(lang, i18n::PALETTES_APPLY_COLOR)
        } else {
            i18n::tr(lang, i18n::PALETTES_ADD_COLOR)
        };
        let primary_icon = if ui.selected_color.is_some() {
            Icon::Check
        } else {
            Icon::Plus
        };
        paint_kit_button(
            ctx,
            scene,
            color_primary_rect(),
            primary_label,
            ButtonVariant::Primary,
            ControlState {
                hovered: ctx.hover == HitTarget::ColorPrimary,
                pressed: ctx.pressed == HitTarget::ColorPrimary,
                focused: ctx.has_focus && ui.focus == PaletteFocus::Primary,
                disabled: !has_palette,
                ..ControlState::normal()
            },
            Some(primary_icon),
            None,
        );
        paint_kit_button(
            ctx,
            scene,
            color_remove_rect(),
            i18n::tr(lang, i18n::PALETTES_REMOVE_COLOR),
            ButtonVariant::Secondary,
            ControlState {
                hovered: ctx.hover == HitTarget::ColorRemove,
                pressed: ctx.pressed == HitTarget::ColorRemove,
                focused: ctx.has_focus && ui.focus == PaletteFocus::Remove,
                disabled: !valid_color,
                ..ControlState::normal()
            },
            None,
            None,
        );
        paint_kit_button(
            ctx,
            scene,
            color_move_left_rect(),
            i18n::tr(lang, i18n::PALETTES_MOVE_LEFT),
            ButtonVariant::Secondary,
            ControlState {
                hovered: ctx.hover == HitTarget::ColorMoveLeft,
                pressed: ctx.pressed == HitTarget::ColorMoveLeft,
                focused: ctx.has_focus && ui.focus == PaletteFocus::MoveLeft,
                disabled: !(valid_color
                    && ui.selected_color.is_some_and(|index| index > 0)),
                ..ControlState::normal()
            },
            None,
            None,
        );
        paint_kit_button(
            ctx,
            scene,
            color_move_right_rect(),
            i18n::tr(lang, i18n::PALETTES_MOVE_RIGHT),
            ButtonVariant::Secondary,
            ControlState {
                hovered: ctx.hover == HitTarget::ColorMoveRight,
                pressed: ctx.pressed == HitTarget::ColorMoveRight,
                focused: ctx.has_focus && ui.focus == PaletteFocus::MoveRight,
                disabled: !(valid_color
                    && ui
                        .selected_color
                        .is_some_and(|index| index + 1 < colors_len)),
                ..ControlState::normal()
            },
            None,
            None,
        );
        scene.text(
            ctx.fonts.small,
            i18n::tr(lang, i18n::PALETTES_HEX_HINT),
            palette_hint_rect(),
            theme.muted,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        scene.text(
            ctx.fonts.small,
            i18n::tr(lang, i18n::PALETTES_COPY_HINT),
            palette_copy_hint_rect(),
            theme.muted,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
    }

    fn mix_rgb(a: Rgb, b: Rgb, t: f32) -> Rgb {
        let t = t.clamp(0.0, 1.0);
        let mix = |x: u8, y: u8| -> u8 {
            (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8
        };
        Rgb::new(mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b))
    }

    fn paint_color_picker(
        ctx: &SettingsContext,
        scene: &mut Scene,
        layout: &color_picker::PickerLayout,
    ) {
        let Some(picker) = ctx.picker.as_ref() else {
            return;
        };
        let palette = &ctx.palette;
        let theme = &ctx.theme;
        let lang = ctx.lang;
        let card = layout.card;
        let shadow = mix_rgb(palette.window_bg, Rgb::new(0, 0, 0), 0.38);
        scene.fill_round_rect(
            UiRect::new(card.left + 3, card.top + 7, card.width, card.height),
            28,
            shadow,
            None,
        );
        scene.fill_round_rect(card, 28, palette.card_bg, Some((palette.card_border, 1)));
        scene.text(
            ctx.fonts.title,
            i18n::tr(lang, i18n::PICKER_TITLE),
            layout.title(),
            theme.text,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        let close_state = ControlState {
            hovered: ctx.hover == HitTarget::PickerClose,
            pressed: ctx.pressed == HitTarget::PickerClose,
            focused: ctx.has_focus && picker.focus == PickerFocus::Close,
            ..ControlState::normal()
        };
        paint_icon_button(
            ctx,
            scene,
            layout.close(),
            Icon::X,
            i18n::tr(lang, i18n::PICKER_CLOSE),
            close_state,
        );

        let mode_track_left = layout.mode_oklch().left.min(layout.mode_hsv().left);
        let mode_track_right = layout.mode_oklch().right().max(layout.mode_hsv().right());
        let mode_track = UiRect::new(
            mode_track_left - 4,
            layout.mode_oklch().top - 4,
            mode_track_right - mode_track_left + 8,
            38,
        );
        scene.fill_round_rect(
            mode_track,
            19,
            palette.control_bg,
            Some((palette.card_border, 1)),
        );
        let mode_segments = [
            (
                PickerMode::Oklch,
                layout.mode_oklch(),
                HitTarget::PickerModeOklch,
                i18n::tr(lang, i18n::PICKER_MODE_OKLCH),
            ),
            (
                PickerMode::Hsv,
                layout.mode_hsv(),
                HitTarget::PickerModeHsv,
                i18n::tr(lang, i18n::PICKER_MODE_HSV),
            ),
        ];
        for (mode, rect, hit, label) in mode_segments {
            let selected = picker.mode == mode;
            let focused = ctx.has_focus && picker.focus == PickerFocus::Mode && selected;
            let state = ControlState {
                hovered: ctx.hover == hit,
                pressed: ctx.pressed == hit,
                focused,
                selected,
                ..ControlState::normal()
            };
            let style = ui::resolve_segment_style(theme, selected, state);
            ui::paint_surface(&mut scene.canvas, rect, &style);
            scene.text(
                ctx.fonts.small_strong,
                label,
                rect,
                style.text,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }

        // Expressive colour hero: big Current vs New preview blocks.
        let current_label_rect = layout.current_label();
        let current_rect = layout.current_swatch();
        let new_label_rect = layout.new_label();
        let after_rect = layout.new_swatch();
        let hero_rect = UiRect::new(
            current_label_rect.left - 12,
            current_label_rect.top - 12,
            current_label_rect.width + 24,
            after_rect.bottom() + 12 - (current_label_rect.top - 12),
        );
        scene.fill_round_rect(
            hero_rect,
            24,
            palette.surface_high,
            Some((palette.card_border, 1)),
        );
        scene.text(
            ctx.fonts.tiny,
            i18n::tr(lang, i18n::PICKER_CURRENT),
            current_label_rect,
            theme.muted,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        let before = picker.original;
        let after = picker.rgb;
        scene.fill_round_rect(current_rect, 16, before, Some((theme.border, 1)));
        scene.text(
            ctx.fonts.body_strong,
            &before.to_hex(),
            current_rect,
            contrast_text(before),
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        scene.text(
            ctx.fonts.tiny,
            &color_picker::picker_new_label(lang),
            new_label_rect,
            theme.muted,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        scene.fill_round_rect(after_rect, 20, after, Some((theme.accent, 2)));
        scene.text(
            ctx.fonts.title,
            &after.to_hex(),
            after_rect,
            contrast_text(after),
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );

        let field = layout.field();
        let field_focused = ctx.has_focus && picker.focus == PickerFocus::Field;
        if field_focused {
            scene.fill_round_rect(field.inflated(3), 23, theme.accent, None);
        }
        let mode = picker.mode;
        let field_hue = match mode {
            PickerMode::Oklch => picker.oklch.h,
            PickerMode::Hsv => picker.hsv.h,
        };
        let field_border = if field_focused {
            Some((theme.accent, 2))
        } else {
            Some((theme.border, 1))
        };
        scene.canvas.fill_round_rect_sampled(
            field.left,
            field.top,
            field.width,
            field.height,
            20,
            field_border,
            |u, v| match mode {
                PickerMode::Oklch => color_picker::oklch_field_sample(
                    field_hue,
                    f64::from(u),
                    f64::from(v),
                ),
                PickerMode::Hsv => color_picker::hsv_field_sample(
                    field_hue,
                    f64::from(u),
                    f64::from(v),
                ),
            },
        );
        // Subtle quarter grid inside the field.
        for step in [0.25_f32, 0.5, 0.75] {
            let x = field.left + (field.width as f32 * step).round() as i32;
            let y = field.top + (field.height as f32 * step).round() as i32;
            for py in (field.top + 3)..(field.bottom() - 3) {
                scene.canvas.blend_pixel(x, py, theme.muted, 0.16);
            }
            for px in (field.left + 3)..(field.right() - 3) {
                scene.canvas.blend_pixel(px, y, theme.muted, 0.16);
            }
        }
        let (marker_u, marker_v) = match mode {
            PickerMode::Oklch => {
                color_picker::oklch_field_marker(picker.oklch.l, picker.oklch.c)
            }
            PickerMode::Hsv => color_picker::hsv_field_marker(picker.hsv.s, picker.hsv.v),
        };
        let marker_x = ((f64::from(field.left) + marker_u * f64::from(field.width)).round()
            as i32)
            .clamp(field.left + 11, field.right() - 11);
        let marker_y = ((f64::from(field.top) + marker_v * f64::from(field.height)).round()
            as i32)
            .clamp(field.top + 11, field.bottom() - 11);
        scene.fill_ellipse(
            UiRect::new(marker_x - 11, marker_y - 11, 22, 22),
            Rgb::new(20, 20, 20),
            None,
        );
        scene.fill_ellipse(
            UiRect::new(marker_x - 9, marker_y - 9, 18, 18),
            Rgb::new(255, 255, 255),
            None,
        );
        scene.fill_ellipse(
            UiRect::new(marker_x - 6, marker_y - 6, 12, 12),
            picker.rgb,
            None,
        );
        scene.text(
            ctx.fonts.tiny,
            i18n::tr(
                lang,
                match mode {
                    PickerMode::Oklch => i18n::PICKER_FIELD_OKLCH,
                    PickerMode::Hsv => i18n::PICKER_FIELD_HSV,
                },
            ),
            layout.field_label(),
            theme.muted,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );

        // Hue rail.
        let rail = layout.hue();
        let hue_focused = ctx.has_focus && picker.focus == PickerFocus::Hue;
        if hue_focused {
            scene.fill_round_rect(rail.inflated(3), 16, theme.accent, None);
        }
        let rail_border = if hue_focused {
            Some((theme.accent, 2))
        } else {
            Some((theme.border, 1))
        };
        scene.canvas.fill_round_rect_sampled(
            rail.left,
            rail.top,
            rail.width,
            rail.height,
            13,
            rail_border,
            |u, _v| match mode {
                PickerMode::Oklch => color_picker::oklch_hue_rail_sample(f64::from(u)),
                PickerMode::Hsv => color_picker::hsv_hue_rail_sample(f64::from(u)),
            },
        );
        let hue_u = color_picker::hue_rail_marker_u(picker.current_hue_deg()) as f32;
        let hue_x = (rail.left as f32 + hue_u * rail.width as f32).round() as i32;
        let hue_x = hue_x.clamp(rail.left + 5, rail.right() - 5);
        scene.fill_round_rect(
            UiRect::new(hue_x - 5, rail.top - 3, 10, rail.height + 6),
            5,
            Rgb::new(255, 255, 255),
            Some((Rgb::new(20, 20, 20), 1)),
        );
        scene.text(
            ctx.fonts.tiny,
            i18n::tr(lang, i18n::PICKER_HUE),
            layout.hue_label(),
            theme.muted,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );

        // HEX field.
        scene.text(
            ctx.fonts.small_strong,
            i18n::tr(lang, i18n::FORMAT_HEX),
            layout.hex_label(),
            theme.muted,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        let hex_rect = layout.hex();
        let hex_focused = ctx.has_focus && picker.focus == PickerFocus::Hex;
        let hex_style = ui::resolve_text_field_style(
            theme,
            TextFieldState {
                focused: hex_focused,
                hovered: ctx.hover == HitTarget::PickerHex,
                pressed: ctx.pressed == HitTarget::PickerHex,
                disabled: false,
                invalid: picker.hex_error,
            },
        );
        ui::paint_text_field(&mut scene.canvas, hex_rect, &hex_style);
        let hex_layout = ui::text_field_layout(hex_rect);
        if picker.hex_text.is_empty() {
            scene.text(
                ctx.fonts.body,
                i18n::tr(lang, i18n::PALETTES_HEX_PLACEHOLDER),
                hex_layout.text_rect,
                hex_style.placeholder,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        } else {
            scene.text(
                ctx.fonts.body_strong,
                &picker.hex_text,
                hex_layout.text_rect,
                hex_style.text,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }
        if hex_focused {
            scene.caret(
                ctx.fonts.body_strong,
                &picker.hex_text,
                hex_layout.caret_left,
                hex_layout.caret_top,
                hex_layout.caret_height,
                hex_layout.caret_max_right,
                hex_style.caret,
            );
        }

        if let Some(error) = picker.visible_error(lang) {
            scene.text(
                ctx.fonts.small,
                &error,
                layout.status(),
                theme.error,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        } else {
            scene.text(
                ctx.fonts.small,
                i18n::tr(lang, i18n::PICKER_HINT),
                layout.status(),
                theme.muted,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }

        let readout_rgb = layout.readout_rgb();
        let readout_oklch = layout.readout_oklch();
        let readout_box = UiRect::new(
            readout_rgb.left - 10,
            readout_rgb.top - 6,
            readout_rgb.width + 20,
            readout_oklch.bottom() + 6 - (readout_rgb.top - 6),
        );
        scene.fill_round_rect(
            readout_box,
            16,
            palette.surface_high,
            Some((palette.card_border, 1)),
        );
        let readouts = picker.readouts();
        let readout_lines = [
            (
                layout.readout_rgb(),
                i18n::tr(lang, i18n::FORMAT_RGB),
                readouts.rgb.as_str(),
            ),
            (
                layout.readout_hsl(),
                i18n::tr(lang, i18n::FORMAT_HSL),
                readouts.hsl.as_str(),
            ),
            (
                layout.readout_oklch(),
                i18n::tr(lang, i18n::PICKER_OKLCH),
                readouts.oklch.as_str(),
            ),
        ];
        for (rect, label, value) in readout_lines {
            let line = format!("{label}  {value}");
            scene.text(
                ctx.fonts.small,
                &line,
                rect,
                theme.muted,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }

        let primary_rect = layout.primary();
        let primary_label = i18n::tr(lang, picker.primary_label_key());
        let primary_icon = if picker.editing {
            Icon::Check
        } else {
            Icon::Plus
        };
        paint_kit_button(
            ctx,
            scene,
            primary_rect,
            primary_label,
            ButtonVariant::Primary,
            ControlState {
                hovered: ctx.hover == HitTarget::PickerPrimary,
                pressed: ctx.pressed == HitTarget::PickerPrimary,
                focused: ctx.has_focus && picker.focus == PickerFocus::Primary,
                ..ControlState::normal()
            },
            Some(primary_icon),
            None,
        );
        paint_kit_button(
            ctx,
            scene,
            layout.cancel(),
            i18n::tr(lang, i18n::PALETTES_CANCEL),
            ButtonVariant::Secondary,
            ControlState {
                hovered: ctx.hover == HitTarget::PickerCancel,
                pressed: ctx.pressed == HitTarget::PickerCancel,
                focused: ctx.has_focus && picker.focus == PickerFocus::Cancel,
                ..ControlState::normal()
            },
            None,
            None,
        );
    }

    const TOUR_SWATCHES: [Rgb; 16] = [
        Rgb::new(244, 67, 54),
        Rgb::new(233, 30, 99),
        Rgb::new(156, 39, 176),
        Rgb::new(103, 58, 183),
        Rgb::new(63, 81, 181),
        Rgb::new(33, 150, 243),
        Rgb::new(3, 169, 244),
        Rgb::new(0, 188, 212),
        Rgb::new(0, 150, 136),
        Rgb::new(76, 175, 80),
        Rgb::new(139, 195, 74),
        Rgb::new(205, 220, 57),
        Rgb::new(255, 193, 7),
        Rgb::new(255, 152, 0),
        Rgb::new(255, 87, 34),
        Rgb::new(121, 85, 72),
    ];

    fn tour_hue_color(t: f32) -> Rgb {
        const STOPS: [Rgb; 7] = [
            Rgb::new(235, 64, 64),
            Rgb::new(235, 200, 64),
            Rgb::new(70, 200, 90),
            Rgb::new(64, 190, 220),
            Rgb::new(70, 100, 230),
            Rgb::new(200, 70, 210),
            Rgb::new(235, 64, 64),
        ];
        let t = t.clamp(0.0, 1.0) * 6.0;
        let index = (t.floor() as usize).min(5);
        let frac = t - index as f32;
        crate::look::blend_color(STOPS[index], STOPS[index + 1], frac)
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_dashed_ring(
        canvas: &mut Canvas,
        cx: f32,
        cy: f32,
        radius: f32,
        thickness: f32,
        color: Rgb,
        dash_count: u32,
        duty: f32,
        rotation: f32,
    ) {
        let reach = radius + thickness + 2.0;
        let x_start = ((cx - reach).floor() as i32).max(0);
        let y_start = ((cy - reach).floor() as i32).max(0);
        let x_end = ((cx + reach).ceil() as i32).min(canvas.width());
        let y_end = ((cy + reach).ceil() as i32).min(canvas.height());
        for y in y_start..y_end {
            for x in x_start..x_end {
                let coverage = crate::raster::dashed_ring_coverage(
                    x as f32 + 0.5,
                    y as f32 + 0.5,
                    cx,
                    cy,
                    radius,
                    thickness,
                    dash_count,
                    duty,
                    rotation,
                );
                if coverage > 0.0 {
                    canvas.blend_pixel(x, y, color, coverage);
                }
            }
        }
    }

    fn paint_tour_illustration_step_picker(ctx: &SettingsContext, scene: &mut Scene) {
        let palette = &ctx.palette;
        let screen = UiRect::new(64, 108, 432, 160);
        scene.fill_round_rect(screen, 18, palette.control_bg, Some((palette.card_border, 1)));
        let blocks = [
            (78, 122, 120, 52, Rgb::new(242, 196, 108)),
            (210, 122, 92, 84, Rgb::new(92, 160, 220)),
            (314, 122, 166, 42, Rgb::new(232, 128, 150)),
            (78, 186, 150, 66, Rgb::new(98, 190, 150)),
            (242, 218, 112, 34, Rgb::new(150, 120, 230)),
            (368, 176, 112, 76, Rgb::new(245, 165, 90)),
        ];
        for (left, top, width, height, color) in blocks {
            scene.fill_round_rect(UiRect::new(left, top, width, height), 10, color, None);
        }
        scene.canvas.blend_round_rect(
            screen.left + 2,
            screen.top + 2,
            screen.width - 4,
            screen.height - 4,
            16,
            Rgb::new(10, 8, 12),
            0.42,
        );
        scene.canvas.blend_round_rect(138, 186, 288, 1, 0, palette.accent, 0.55);
        scene.canvas.blend_round_rect(330, 126, 1, 94, 0, palette.accent, 0.55);

        let loupe = UiRect::new(304, 136, 92, 92);
        scene.fill_ellipse(loupe, palette.card_bg, Some((palette.accent, 2)));
        let preview = UiRect::new(316, 146, 68, 44);
        scene.fill_round_rect(preview, 12, SAMPLE_COLOR, Some((palette.border, 1)));
        let hex = SAMPLE_COLOR.to_hex();
        scene.text(
            ctx.fonts.small_strong,
            &hex,
            UiRect::new(310, 194, 80, 18),
            palette.text,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
        let badge = UiRect::new(76, 226, 150, 28);
        scene.fill_round_rect(badge, 14, palette.accent, None);
        scene.text(
            ctx.fonts.small_strong,
            "Ctrl+Alt+C",
            badge,
            palette.accent_text,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
    }

    fn paint_tour_illustration_step_palette(ctx: &SettingsContext, scene: &mut Scene) {
        let palette = &ctx.palette;
        let screen = UiRect::new(60, 116, 174, 144);
        scene.fill_round_rect(screen, 16, palette.control_bg, Some((palette.card_border, 1)));
        scene.fill_round_rect(UiRect::new(72, 128, 72, 42), 8, Rgb::new(232, 128, 150), None);
        scene.fill_round_rect(UiRect::new(152, 128, 68, 70), 8, Rgb::new(92, 160, 220), None);
        scene.fill_round_rect(UiRect::new(72, 180, 146, 66), 8, Rgb::new(98, 190, 150), None);
        scene.canvas.blend_round_rect(62, 118, 170, 140, 14, Rgb::new(10, 8, 12), 0.45);
        let loupe = UiRect::new(150, 164, 56, 56);
        scene.fill_ellipse(loupe, palette.card_bg, Some((palette.accent, 2)));
        scene.fill_round_rect(UiRect::new(162, 176, 32, 20), 6, SAMPLE_COLOR, None);

        let card = UiRect::new(244, 108, 248, 160);
        scene.fill_round_rect(card, 20, palette.card_bg, Some((palette.accent, 1)));
        let alt = UiRect::new(258, 120, 56, 26);
        scene.fill_round_rect(alt, 13, palette.accent, None);
        scene.text(
            ctx.fonts.small_strong,
            "Alt",
            alt,
            palette.accent_text,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
        for index in 0..32 {
            let column = (index % 8) as i32;
            let row = (index / 8) as i32;
            let tile = UiRect::new(258 + column * 27, 154 + row * 27, 24, 24);
            let color = TOUR_SWATCHES[index % TOUR_SWATCHES.len()];
            if index == 9 {
                scene.fill_round_rect(tile.inflated(3), 11, palette.accent, None);
            }
            scene.fill_round_rect(
                tile,
                8,
                color,
                Some((if index == 9 { palette.accent } else { palette.border }, 1)),
            );
            if index == 9 {
                icons::draw_icon_centered(
                    &mut scene.canvas,
                    Icon::Check,
                    IconSize::Px16,
                    tile.left,
                    tile.top,
                    tile.width,
                    tile.height,
                    contrast_text(color),
                );
            }
        }
    }

    fn paint_tour_illustration_step_harmony(ctx: &SettingsContext, scene: &mut Scene) {
        let palette = &ctx.palette;
        let keycap = UiRect::new(62, 108, 86, 24);
        scene.fill_round_rect(keycap, 12, palette.accent, None);
        scene.text(
            ctx.fonts.small_strong,
            "Alt + H",
            keycap,
            palette.accent_text,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );

        let center_x = 220.0;
        let center_y = 182.0;
        paint_dashed_ring(
            &mut scene.canvas,
            center_x,
            center_y,
            52.0,
            2.0,
            palette.border,
            32,
            0.55,
            0.0,
        );
        let derived = [
            Rgb::new(232, 108, 92),
            Rgb::new(246, 178, 72),
            Rgb::new(88, 184, 134),
            Rgb::new(142, 110, 218),
            Rgb::new(86, 166, 218),
            Rgb::new(214, 96, 158),
        ];
        for (index, color) in derived.iter().enumerate() {
            let angle = index as f32 * std::f32::consts::TAU / 6.0
                - std::f32::consts::FRAC_PI_2;
            let cx = center_x + 52.0 * angle.cos();
            let cy = center_y + 52.0 * angle.sin();
            let token = UiRect::new(
                cx.round() as i32 - 13,
                cy.round() as i32 - 13,
                26,
                26,
            );
            scene.fill_ellipse(token, *color, Some((palette.card_bg, 2)));
        }
        let ref_outer = UiRect::new(
            center_x as i32 - 31,
            center_y as i32 - 31,
            62,
            62,
        );
        scene.fill_ellipse(ref_outer, palette.surface_low, Some((palette.accent, 2)));
        let ref_inner = UiRect::new(
            center_x as i32 - 21,
            center_y as i32 - 21,
            42,
            42,
        );
        scene.fill_ellipse(ref_inner, SAMPLE_COLOR, Some((palette.card_bg, 2)));
        icons::draw_icon_centered(
            &mut scene.canvas,
            Icon::Check,
            IconSize::Px20,
            ref_inner.left,
            ref_inner.top,
            ref_inner.width,
            ref_inner.height,
            contrast_text(SAMPLE_COLOR),
        );
        for index in 0..10 {
            let chip = UiRect::new(64 + index * 24, 252, 20, 10);
            let selected = index == 0;
            scene.fill_round_rect(
                chip,
                5,
                if selected {
                    palette.accent
                } else {
                    palette.control_bg
                },
                Some((
                    if selected {
                        palette.accent
                    } else {
                        palette.card_border
                    },
                    1,
                )),
            );
        }

        let actions = [
            (i18n::tr(ctx.lang, i18n::OVERLAY_HARMONY_COPY_REFERENCE), Icon::Copy),
            (i18n::tr(ctx.lang, i18n::OVERLAY_HARMONY_ADD_REFERENCE), Icon::Plus),
            (i18n::tr(ctx.lang, i18n::OVERLAY_HARMONY_ADD_ALL), Icon::Palette),
        ];
        for (index, (label, icon)) in actions.iter().enumerate() {
            let pill = UiRect::new(330, 132 + index as i32 * 34, 178, 26);
            scene.fill_round_rect(
                pill,
                13,
                if index == 0 {
                    palette.accent_soft
                } else {
                    palette.control_bg
                },
                Some((if index == 0 { palette.accent } else { palette.card_border }, 1)),
            );
            icons::draw_icon(
                &mut scene.canvas,
                *icon,
                IconSize::Px16,
                pill.left + 8,
                pill.top + 5,
                palette.text,
            );
            scene.text(
                ctx.fonts.tiny,
                label,
                UiRect::new(pill.left + 26, pill.top, 146, pill.height),
                palette.text,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }
    }

    fn paint_tour_illustration_step_settings(ctx: &SettingsContext, scene: &mut Scene) {
        let palette = &ctx.palette;
        let settings = UiRect::new(60, 110, 232, 156);
        scene.fill_round_rect(settings, 16, palette.card_bg, Some((palette.card_border, 1)));
        scene.fill_round_rect(
            UiRect::new(72, 122, 24, 24),
            8,
            palette.accent_soft,
            Some((palette.accent, 1)),
        );
        scene.fill_round_rect(
            UiRect::new(102, 128, 76, 12),
            6,
            palette.surface_highest,
            None,
        );
        let hotkey = UiRect::new(72, 154, 208, 22);
        scene.fill_round_rect(hotkey, 11, palette.control_bg, Some((palette.card_border, 1)));
        scene.fill_round_rect(UiRect::new(82, 162, 92, 6), 3, palette.muted_text, None);
        for index in 0..3 {
            let pill = UiRect::new(72 + index * 70, 184, 64, 20);
            scene.fill_round_rect(
                pill,
                10,
                if index == 0 {
                    palette.accent
                } else {
                    palette.control_bg
                },
                Some((if index == 0 { palette.accent } else { palette.card_border }, 1)),
            );
        }
        for index in 0..10 {
            let column = (index % 5) as i32;
            let row = (index / 5) as i32;
            let tile = UiRect::new(72 + column * 42, 214 + row * 18, 38, 14);
            let color = TOUR_SWATCHES[index % TOUR_SWATCHES.len()];
            scene.fill_round_rect(tile, 6, color, Some((palette.card_border, 1)));
        }

        let picker = UiRect::new(270, 118, 202, 152);
        scene.fill_round_rect(picker, 18, palette.card_bg, Some((palette.accent, 1)));
        let oklch = UiRect::new(282, 128, 78, 22);
        scene.fill_round_rect(oklch, 11, palette.accent, None);
        scene.text(
            ctx.fonts.tiny,
            i18n::tr(ctx.lang, i18n::PICKER_MODE_OKLCH),
            oklch,
            palette.accent_text,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
        let hsv = UiRect::new(364, 128, 66, 22);
        scene.fill_round_rect(hsv, 11, palette.control_bg, Some((palette.card_border, 1)));
        scene.text(
            ctx.fonts.tiny,
            i18n::tr(ctx.lang, i18n::PICKER_MODE_HSV),
            hsv,
            palette.muted_text,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
        let field = UiRect::new(282, 158, 96, 84);
        scene.canvas.fill_round_rect_sampled(
            field.left,
            field.top,
            field.width,
            field.height,
            14,
            Some((palette.border, 1)),
            |u, v| {
                let base = crate::look::blend_color(
                    Rgb::new(245, 240, 250),
                    Rgb::new(224, 72, 120),
                    u,
                );
                crate::look::blend_color(base, Rgb::new(48, 84, 200), v * 0.35)
            },
        );
        let hue = UiRect::new(386, 158, 10, 84);
        scene.canvas.fill_round_rect_sampled(
            hue.left,
            hue.top,
            hue.width,
            hue.height,
            5,
            Some((palette.border, 1)),
            |_u, v| tour_hue_color(v),
        );
        let current = UiRect::new(404, 158, 28, 22);
        scene.fill_round_rect(current, 7, SAMPLE_COLOR, Some((palette.border, 1)));
        let next = UiRect::new(438, 158, 24, 22);
        scene.fill_round_rect(next, 7, Rgb::new(160, 90, 210), Some((palette.border, 1)));
        scene.text(
            ctx.fonts.tiny,
            "HEX",
            UiRect::new(404, 184, 58, 14),
            palette.muted_text,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        for index in 0..3 {
            scene.fill_round_rect(
                UiRect::new(404, 200 + index * 12, 58 - index * 10, 5),
                2,
                palette.surface_highest,
                None,
            );
        }
        let cancel = UiRect::new(282, 248, 68, 18);
        scene.fill_round_rect(cancel, 9, palette.control_bg, Some((palette.card_border, 1)));
        scene.text(
            ctx.fonts.tiny,
            i18n::tr(ctx.lang, i18n::PALETTES_CANCEL),
            cancel,
            palette.muted_text,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
        let apply = UiRect::new(358, 248, 94, 18);
        scene.fill_round_rect(apply, 9, palette.accent, None);
        scene.text(
            ctx.fonts.tiny,
            i18n::tr(ctx.lang, i18n::PALETTES_APPLY_COLOR),
            apply,
            palette.accent_text,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
    }

    fn paint_tour_illustration_step_finish(ctx: &SettingsContext, scene: &mut Scene) {
        let palette = &ctx.palette;
        let settings = UiRect::new(62, 112, 238, 148);
        scene.fill_round_rect(settings, 16, palette.card_bg, Some((palette.card_border, 1)));
        scene.fill_round_rect(
            UiRect::new(74, 124, 24, 24),
            8,
            palette.accent_soft,
            Some((palette.accent, 1)),
        );
        scene.fill_round_rect(
            UiRect::new(104, 130, 86, 12),
            6,
            palette.surface_highest,
            None,
        );
        for index in 0..3 {
            let pill = UiRect::new(74 + index * 68, 160, 62, 18);
            scene.fill_round_rect(
                pill,
                9,
                if index == 0 {
                    palette.accent
                } else {
                    palette.control_bg
                },
                Some((if index == 0 { palette.accent } else { palette.card_border }, 1)),
            );
        }
        for index in 0..5 {
            let tile = UiRect::new(74 + index as i32 * 42, 186, 38, 14);
            let color = TOUR_SWATCHES[index % TOUR_SWATCHES.len()];
            scene.fill_round_rect(tile, 6, color, Some((palette.card_border, 1)));
        }
        let show_tour = UiRect::new(74, 216, 132, 30);
        scene.fill_round_rect(show_tour, 15, palette.accent, None);
        icons::draw_icon(
            &mut scene.canvas,
            Icon::Settings,
            IconSize::Px16,
            show_tour.left + 10,
            show_tour.top + 7,
            palette.accent_text,
        );
        scene.text(
            ctx.fonts.small_strong,
            i18n::tr(ctx.lang, i18n::TOUR_SHOW),
            UiRect::new(show_tour.left + 30, show_tour.top, 94, show_tour.height),
            palette.accent_text,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );

        let badge = UiRect::new(354, 106, 64, 64);
        scene.fill_ellipse(badge, palette.accent, None);
        icons::draw_icon_centered(
            &mut scene.canvas,
            Icon::Check,
            IconSize::Px24,
            badge.left,
            badge.top,
            badge.width,
            badge.height,
            palette.accent_text,
        );
        let tray = UiRect::new(334, 184, 136, 80);
        scene.fill_round_rect(tray, 14, palette.card_bg, Some((palette.card_border, 1)));
        let rows = [
            i18n::tr(ctx.lang, i18n::TRAY_PICK),
            i18n::tr(ctx.lang, i18n::HISTORY_SECTION),
            i18n::tr(ctx.lang, i18n::TRAY_SETTINGS),
            i18n::tr(ctx.lang, i18n::TOUR_SHOW),
        ];
        for (index, label) in rows.iter().enumerate() {
            let row = UiRect::new(344, 190 + index as i32 * 18, 116, 16);
            if index == 3 {
                scene.fill_round_rect(row, 8, palette.accent_soft, Some((palette.accent, 1)));
            }
            let dot = UiRect::new(352, 195 + index as i32 * 18, 6, 6);
            scene.fill_ellipse(
                dot,
                if index == 3 {
                    palette.accent
                } else {
                    palette.muted_text
                },
                None,
            );
            scene.text(
                ctx.fonts.tiny,
                label,
                UiRect::new(364, row.top, 92, row.height),
                if index == 3 {
                    palette.text
                } else {
                    palette.muted_text
                },
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }
    }

    fn paint_tour_illustration(ctx: &SettingsContext, scene: &mut Scene, step: usize) {
        let palette = &ctx.palette;
        let rect = tour_illustration_rect();
        scene.fill_round_rect(rect, 24, palette.surface_low, Some((palette.card_border, 1)));
        match step {
            0 => paint_tour_illustration_step_picker(ctx, scene),
            1 => paint_tour_illustration_step_palette(ctx, scene),
            2 => paint_tour_illustration_step_harmony(ctx, scene),
            3 => paint_tour_illustration_step_settings(ctx, scene),
            _ => paint_tour_illustration_step_finish(ctx, scene),
        }
    }

    fn paint_tour_card(ctx: &SettingsContext, scene: &mut Scene) {
        let Some(tour) = ctx.tour else {
            return;
        };
        let palette = &ctx.palette;
        let step = tour.clamped_step();
        scene.fill_round_rect(
            tour_card_rect(),
            28,
            palette.card_bg,
            Some((palette.accent, 1)),
        );
        let progress = tour.progress_text(ctx.lang);
        scene.text(
            ctx.fonts.small_strong,
            &progress,
            tour_progress_rect(),
            palette.muted_text,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
        for index in 0..TOUR_STEP_COUNT {
            let dot = tour_dot_rect(index);
            let active = index == step;
            let done = index < step;
            let fill = if active {
                palette.accent
            } else if done {
                palette.accent_soft
            } else {
                palette.control_bg
            };
            let border = if active || done {
                palette.accent
            } else {
                palette.card_border
            };
            scene.fill_ellipse(dot, fill, Some((border, 1)));
        }
        paint_tour_illustration(ctx, scene, step);
        scene.text(
            ctx.fonts.control,
            tour_step_title(ctx.lang, step),
            tour_title_rect(),
            palette.text,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        scene.text(
            ctx.fonts.body,
            tour_step_body(ctx.lang, step),
            tour_body_rect(),
            palette.text,
            DT_LEFT | DT_WORDBREAK,
        );

        scene.fill_round_rect(
            tour_tips_rect(),
            18,
            palette.control_bg,
            Some((palette.card_border, 1)),
        );
        let tips = tour.tips(ctx.lang);
        for (index, tip) in tips.iter().enumerate() {
            let row = tour_tip_row_rect(index);
            let bullet = UiRect::new(row.left, row.top + 9, 6, 6);
            scene.fill_ellipse(bullet, palette.accent, None);
            scene.text(
                ctx.fonts.small,
                tip,
                tour_tip_text_rect(index),
                palette.text,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }
        scene.fill_rect(tour_footer_line_rect(), palette.card_border);

        let skip_state = ControlState {
            hovered: ctx.tour_hover == TourHit::Skip,
            pressed: ctx.tour_pressed == TourHit::Skip,
            focused: ctx.has_focus && tour.focus == TOUR_FOCUS_SKIP,
            ..ControlState::normal()
        };
        paint_kit_button(
            ctx,
            scene,
            tour_skip_rect(),
            tour.skip_label(ctx.lang),
            ButtonVariant::Ghost,
            skip_state,
            None,
            None,
        );
        let back_state = ControlState {
            hovered: ctx.tour_hover == TourHit::Back,
            pressed: ctx.tour_pressed == TourHit::Back,
            focused: ctx.has_focus && tour.focus == TOUR_FOCUS_BACK,
            ..ControlState::normal()
        };
        paint_kit_button(
            ctx,
            scene,
            tour_back_rect(),
            i18n::tr(ctx.lang, i18n::TOUR_BACK),
            ButtonVariant::Secondary,
            back_state,
            Some(Icon::ArrowLeft),
            None,
        );
        let primary_state = ControlState {
            hovered: ctx.tour_hover == TourHit::Primary,
            pressed: ctx.tour_pressed == TourHit::Primary,
            focused: ctx.has_focus && tour.focus == TOUR_FOCUS_PRIMARY,
            ..ControlState::normal()
        };
        let trailing = if tour.is_last() {
            Icon::Check
        } else {
            Icon::ArrowRight
        };
        paint_kit_button(
            ctx,
            scene,
            tour_primary_rect(),
            tour.primary_label(ctx.lang),
            ButtonVariant::Primary,
            primary_state,
            None,
            Some(trailing),
        );
    }

    fn paint_tour_scene(ctx: &SettingsContext, width: i32, height: i32) -> Option<Scene> {
        ctx.tour?;
        let width = width.max(0);
        let height = height.max(0);
        let mut scene = Scene::transparent(width, height);
        let scrim = tour_scrim_rect();
        scene.canvas.blend_round_rect(
            scrim.left.min(width),
            scrim.top.min(height),
            scrim.width.min(width),
            scrim.height.min(height),
            0,
            Rgb::new(10, 8, 12),
            0.55,
        );
        paint_tour_card(ctx, &mut scene);
        Some(scene)
    }

    fn paint_show_tour_button(ctx: &SettingsContext, scene: &mut Scene) {
        let state = ControlState {
            hovered: ctx.hover == HitTarget::Control(FOCUS_SHOW_TOUR),
            pressed: ctx.pressed == HitTarget::Control(FOCUS_SHOW_TOUR),
            focused: ctx.has_focus && ctx.focus == FOCUS_SHOW_TOUR,
            ..ControlState::normal()
        };
        paint_kit_button(
            ctx,
            scene,
            show_tour_rect(),
            i18n::tr(ctx.lang, i18n::TOUR_SHOW),
            ButtonVariant::Secondary,
            state,
            Some(Icon::Settings),
            None,
        );
    }

    fn paint_footer(ctx: &SettingsContext, scene: &mut Scene) {
        let palette = &ctx.palette;
        scene.fill_round_rect(footer_line_rect(), 1, palette.card_border, None);
        let about = i18n::tr_fmt(
            ctx.lang,
            ABOUT_VERSION_FORMAT,
            env!("CARGO_PKG_VERSION"),
        );
        scene.text(
            ctx.fonts.small_strong,
            &about,
            about_line_rect(),
            palette.text,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        scene.text(
            ctx.fonts.small,
            i18n::tr(ctx.lang, ABOUT_DESCRIPTION),
            about_desc_rect(),
            palette.muted_text,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        if !ctx.status_text.is_empty() {
            let color = ui::status_line_color(&ctx.theme, ctx.status_is_error);
            let pill = status_line_rect();
            scene.fill_round_rect(
                pill,
                12,
                palette.control_bg,
                Some((palette.card_border, 1)),
            );
            scene.text(
                ctx.fonts.small_strong,
                &ctx.status_text,
                pill,
                color,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }
    }

    fn paint_scene(ctx: &SettingsContext, width: i32, height: i32) -> Scene {
        let mut scene = Scene::new(width.max(0), height.max(0), ctx.palette.window_bg);
        scene.fill_round_rect(
            window_shell_rect(),
            28,
            ctx.palette.card_bg,
            Some((ctx.palette.card_border, 1)),
        );
        paint_header(ctx, &mut scene);
        match ctx.tab {
            SettingsTab::General => {
                paint_hotkey_card(ctx, &mut scene);
                paint_format_card(ctx, &mut scene);
                paint_behaviour_card(ctx, &mut scene);
                paint_language_card(ctx, &mut scene);
                paint_history_card(ctx, &mut scene);
                paint_show_tour_button(ctx, &mut scene);
            }
            SettingsTab::Palettes => {
                paint_palettes_card(ctx, &mut scene);
                paint_color_card(ctx, &mut scene);
            }
        }
        paint_footer(ctx, &mut scene);
        scene
    }

    fn paint_picker_scene(ctx: &SettingsContext, width: i32, height: i32) -> Option<Scene> {
        ctx.picker.as_ref()?;
        let layout = color_picker::picker_layout(width, height);
        let mut scene = Scene::transparent(width.max(0), height.max(0));
        paint_color_picker(ctx, &mut scene, &layout);
        Some(scene)
    }

    fn composite_canvas_over_bits(
        bits: *mut u8,
        width: i32,
        height: i32,
        canvas: &Canvas,
    ) {
        if bits.is_null()
            || width <= 0
            || height <= 0
            || canvas.width() != width
            || canvas.height() != height
        {
            return;
        }
        let total = width as usize * height as usize;
        let pixels = canvas.pixels();
        for index in 0..total {
            let src = &pixels[index * 4..index * 4 + 4];
            let alpha = src[3];
            if alpha == 0 {
                continue;
            }
            unsafe {
                let ptr = bits.add(index * 4);
                let dst = [*ptr, *ptr.add(1), *ptr.add(2), *ptr.add(3)];
                let out = crate::raster::blend_over(
                    dst,
                    Rgb::new(src[2], src[1], src[0]),
                    f32::from(alpha) / 255.0,
                );
                std::ptr::copy_nonoverlapping(out.as_ptr(), ptr, 4);
            }
        }
    }

    fn paint_window(ctx: &SettingsContext, hwnd: HWND) {
        unsafe {
            let mut paint = windows::Win32::Graphics::Gdi::PAINTSTRUCT::default();
            let hdc = windows::Win32::Graphics::Gdi::BeginPaint(hwnd, &mut paint);
            if hdc.0.is_null() {
                return;
            }
            let mut client = RECT::default();
            let _ = GetClientRect(hwnd, &mut client);
            let width = client.right - client.left;
            let height = client.bottom - client.top;
            if width > 0 && height > 0 {
                let scene = paint_scene(ctx, width, height);
                let info = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER {
                        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                        biWidth: width,
                        // Negative height selects a top-down DIB.
                        biHeight: -height,
                        biPlanes: 1,
                        biBitCount: 32,
                        biCompression: BI_RGB.0,
                        biSizeImage: (width * height * 4) as u32,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                let mut bits: *mut c_void = std::ptr::null_mut();
                if let Ok(bitmap) = CreateDIBSection(
                    HDC::default(),
                    &info,
                    DIB_RGB_COLORS,
                    &mut bits,
                    HANDLE::default(),
                    0,
                ) {
                    if !bits.is_null() {
                        std::ptr::copy_nonoverlapping(
                            scene.canvas.pixels().as_ptr(),
                            bits as *mut u8,
                            scene.canvas.pixels().len(),
                        );
                    }
                    let mem_dc = CreateCompatibleDC(hdc);
                    if !mem_dc.0.is_null() {
                        let old = SelectObject(mem_dc, HGDIOBJ(bitmap.0));
                        scene.paint_overlay(mem_dc);
                        if let Some(picker_scene) = paint_picker_scene(ctx, width, height) {
                            composite_canvas_over_bits(
                                bits as *mut u8,
                                width,
                                height,
                                &picker_scene.canvas,
                            );
                            picker_scene.paint_overlay(mem_dc);
                        }
                        if let Some(tour_scene) = paint_tour_scene(ctx, width, height) {
                            composite_canvas_over_bits(
                                bits as *mut u8,
                                width,
                                height,
                                &tour_scene.canvas,
                            );
                            tour_scene.paint_overlay(mem_dc);
                        }
                        let _ = BitBlt(hdc, 0, 0, width, height, mem_dc, 0, 0, SRCCOPY);
                        SelectObject(mem_dc, old);
                        let _ = DeleteDC(mem_dc);
                    }
                    let _ = DeleteObject(HGDIOBJ(bitmap.0));
                }
            }
            let _ = windows::Win32::Graphics::Gdi::EndPaint(hwnd, &paint);
        }
    }

    unsafe extern "system" fn settings_wndproc(
        hwnd: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if message == WM_NCCREATE {
            let create = lparam.0 as *const CREATESTRUCTW;
            if !create.is_null() {
                let params = unsafe { (*create).lpCreateParams } as *mut SettingsContext;
                unsafe {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, params as isize);
                }
            }
        }
        let ctx_ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut SettingsContext;
        if !ctx_ptr.is_null() {
            let ctx = unsafe { &mut *ctx_ptr };
            match message {
                WM_CREATE => {
                    ctx.window_hwnd = hwnd;
                    set_window_icons(hwnd, ctx.small_icon.as_ref(), ctx.big_icon.as_ref());
                    refresh_from_state(ctx);
                    return LRESULT(0);
                }
                WM_PAINT => {
                    paint_window(ctx, hwnd);
                    return LRESULT(0);
                }
                WM_ERASEBKGND => return LRESULT(1),
                WM_SETFOCUS => {
                    ctx.has_focus = true;
                    ctx.repaint();
                    return LRESULT(0);
                }
                WM_KILLFOCUS => {
                    ctx.has_focus = false;
                    ctx.tour_pressed = TourHit::None;
                    ctx.tour_key_suppression.clear();
                    disarm_destructive(ctx);
                    if ctx.picker.is_some() {
                        close_color_picker(ctx, true);
                    }
                    if ctx.recording {
                        cancel_recording(ctx, false);
                    } else {
                        ctx.repaint();
                    }
                    return LRESULT(0);
                }
                WM_MOUSEMOVE => {
                    let (x, y) = lparam_xy(lparam);
                    if ctx.tour.is_some() {
                        let hit = tour_hit_test(x, y);
                        if ctx.tour_hover != hit {
                            ctx.tour_hover = hit;
                            ctx.repaint();
                        }
                        if !ctx.tracking_mouse {
                            let mut track = TRACKMOUSEEVENT {
                                cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                                dwFlags: TME_LEAVE,
                                hwndTrack: hwnd,
                                dwHoverTime: 0,
                            };
                            let _ = unsafe { TrackMouseEvent(&mut track) };
                            ctx.tracking_mouse = true;
                        }
                        return LRESULT(0);
                    }
                    if let Some(drag) = ctx.picker.as_ref().and_then(|picker| picker.drag) {
                        let layout = current_picker_layout(ctx);
                        match drag {
                            PickerDrag::Field => picker_update_field_at(ctx, &layout, x, y),
                            PickerDrag::Hue => picker_update_hue_at(ctx, &layout, x),
                        }
                        ctx.repaint();
                    }
                    let target = current_hit_target(ctx, x, y);
                    if ctx.hover != target {
                        ctx.hover = target;
                        ctx.repaint();
                    }
                    if !ctx.tracking_mouse {
                        let mut track = TRACKMOUSEEVENT {
                            cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                            dwFlags: TME_LEAVE,
                            hwndTrack: hwnd,
                            dwHoverTime: 0,
                        };
                        let _ = unsafe { TrackMouseEvent(&mut track) };
                        ctx.tracking_mouse = true;
                    }
                    return LRESULT(0);
                }
                WM_MOUSELEAVE => {
                    ctx.tracking_mouse = false;
                    let mut changed = false;
                    if ctx.hover != HitTarget::None {
                        ctx.hover = HitTarget::None;
                        changed = true;
                    }
                    if ctx.tour_hover != TourHit::None {
                        ctx.tour_hover = TourHit::None;
                        changed = true;
                    }
                    if changed {
                        ctx.repaint();
                    }
                    return LRESULT(0);
                }
                WM_LBUTTONDOWN => {
                    let (x, y) = lparam_xy(lparam);
                    let _ = unsafe { SetFocus(hwnd) };
                    if ctx.tour.is_some() {
                        handle_tour_click(ctx, x, y);
                        return LRESULT(0);
                    }
                    if ctx.picker.is_some() {
                        handle_picker_click(ctx, x, y);
                        return LRESULT(0);
                    }
                    let target = current_hit_target(ctx, x, y);
                    if ctx.tab == SettingsTab::Palettes {
                        if ctx.destructive.armed() == DestructiveKind::DeletePalette
                            && target != HitTarget::PaletteDelete
                        {
                            disarm_destructive(ctx);
                        }
                    } else if ctx.destructive.armed() == DestructiveKind::ClearHistory
                        && target != HitTarget::Control(FOCUS_CLEAR_HISTORY)
                    {
                        disarm_destructive(ctx);
                    }
                    if ctx.recording && target != HitTarget::Control(FOCUS_RECORDER) {
                        cancel_recording(ctx, false);
                    }
                    if let HitTarget::Tab(tab) = target {
                        switch_tab(ctx, tab);
                        return LRESULT(0);
                    }
                    if ctx.tab == SettingsTab::Palettes
                        && ctx.palettes_ui.name_edit.is_some()
                        && !matches!(
                            target,
                            HitTarget::PaletteNameField
                                | HitTarget::PaletteNameSave
                                | HitTarget::PaletteNameCancel
                        )
                    {
                        cancel_name_edit(&mut ctx.palettes_ui);
                    }
                    if ctx.tab == SettingsTab::General {
                        match target {
                            HitTarget::Control(index) => ctx.focus = index,
                            HitTarget::HistoryTile(index) => {
                                ctx.focus = FOCUS_HISTORY_GRID;
                                let len = ctx.host().history.len();
                                ctx.history_selected = sync_history_selection(Some(index), len);
                            }
                            _ => {}
                        }
                    } else {
                        ctx.palettes_ui.focus = match target {
                            HitTarget::PaletteNew => PaletteFocus::New,
                            HitTarget::PaletteRename => PaletteFocus::Rename,
                            HitTarget::PaletteDelete => PaletteFocus::Delete,
                            HitTarget::PaletteChip(_) => PaletteFocus::PaletteList,
                            HitTarget::ColorTile(_) => PaletteFocus::ColorGrid,
                            HitTarget::ColorPagePrev => PaletteFocus::PagePrev,
                            HitTarget::ColorPageNext => PaletteFocus::PageNext,
                            HitTarget::HexField => PaletteFocus::Hex,
                            HitTarget::ColorPickerButton => PaletteFocus::Hex,
                            HitTarget::ColorPrimary => PaletteFocus::Primary,
                            HitTarget::ColorRemove => PaletteFocus::Remove,
                            HitTarget::ColorMoveLeft => PaletteFocus::MoveLeft,
                            HitTarget::ColorMoveRight => PaletteFocus::MoveRight,
                            _ => ctx.palettes_ui.focus,
                        };
                    }
                    ctx.pressed = target;
                    if target != HitTarget::None {
                        if ctx.tab == SettingsTab::Palettes {
                            handle_palette_target(ctx, target);
                        } else {
                            activate_target(ctx, target);
                        }
                    }
                    settle_pending_tour(ctx);
                    ctx.repaint();
                    return LRESULT(0);
                }
                WM_LBUTTONUP => {
                    if ctx.tour.is_some() {
                        let changed = ctx.tour_pressed != TourHit::None;
                        ctx.tour_pressed = TourHit::None;
                        if changed {
                            ctx.repaint();
                        }
                        return LRESULT(0);
                    }
                    let mut changed = false;
                    if let Some(picker) = ctx.picker.as_mut()
                        && picker.drag.take().is_some()
                    {
                        changed = true;
                    }
                    if ctx.pressed != HitTarget::None {
                        ctx.pressed = HitTarget::None;
                        changed = true;
                    }
                    if changed {
                        ctx.repaint();
                    }
                    return LRESULT(0);
                }
                WM_LBUTTONDBLCLK => {
                    let (x, y) = lparam_xy(lparam);
                    let target = current_hit_target(ctx, x, y);
                    let _ = unsafe { SetFocus(hwnd) };
                    if ctx.tour.is_some() {
                        return LRESULT(0);
                    }
                    if ctx.picker.is_some() {
                        return LRESULT(0);
                    }
                    if ctx.tab == SettingsTab::Palettes
                        && let HitTarget::ColorTile(index) = target
                    {
                        ctx.palettes_ui.focus = PaletteFocus::ColorGrid;
                        let store = ctx.host().palettes.clone();
                        if select_color_at(&mut ctx.palettes_ui, &store, index) {
                            disarm_destructive(ctx);
                            copy_palette_color(ctx);
                        }
                    }
                    return LRESULT(0);
                }
                WM_KEYDOWN => {
                    let vk = wparam.0 as u32;
                    let repeat = key_press_is_repeat(lparam.0);
                    if ctx.tour.is_some() {
                        handle_tour_key(ctx, vk, repeat);
                        return LRESULT(0);
                    }
                    if ctx.tour_key_suppression.is_suppressed(vk) {
                        return LRESULT(0);
                    }
                    if ctx.recording {
                        let _ = handle_recorder_key(ctx, vk);
                        return LRESULT(0);
                    }
                    if ctx.picker.is_some() {
                        handle_picker_key(ctx, vk, repeat);
                        return LRESULT(0);
                    }
                    if vk == VK_TAB && key_down(VK_CONTROL) {
                        let next = if ctx.tab == SettingsTab::General {
                            SettingsTab::Palettes
                        } else {
                            SettingsTab::General
                        };
                        switch_tab(ctx, next);
                        return LRESULT(0);
                    }
                    if ctx.tab == SettingsTab::Palettes {
                        handle_palette_key(ctx, vk, repeat);
                        return LRESULT(0);
                    }
                    let history_len = ctx.host().history.len();
                    match vk {
                        VK_ESCAPE_RECORDER => {
                            if disarm_destructive(ctx) {
                                ctx.repaint();
                            }
                            return LRESULT(0);
                        }
                        VK_TAB => {
                            disarm_destructive(ctx);
                            let reverse = key_down(VK_SHIFT);
                            ctx.focus = next_general_focus(ctx.focus, reverse, history_len);
                            ctx.history_selected =
                                sync_history_selection(ctx.history_selected, history_len);
                            ctx.repaint();
                            return LRESULT(0);
                        }
                        VK_RETURN | VK_SPACE => {
                            let destructive = ctx.focus == FOCUS_CLEAR_HISTORY;
                            if activation_blocked_by_repeat(destructive, repeat) {
                                return LRESULT(0);
                            }
                            activate_general_focus(ctx);
                            return LRESULT(0);
                        }
                        VK_LEFT | VK_UP | VK_RIGHT | VK_DOWN => {
                            disarm_destructive(ctx);
                            let arrow = match vk {
                                VK_LEFT => Arrow::Left,
                                VK_UP => Arrow::Up,
                                VK_RIGHT => Arrow::Right,
                                _ => Arrow::Down,
                            };
                            match general_arrow_action(
                                ctx.focus,
                                ctx.history_selected,
                                arrow,
                                history_len,
                            ) {
                                GeneralNav::MoveFocus(focus) => {
                                    ctx.focus = focus;
                                    ctx.history_selected = sync_history_selection(
                                        ctx.history_selected,
                                        history_len,
                                    );
                                    ctx.repaint();
                                }
                                GeneralNav::ChooseFormat { focus, format } => {
                                    ctx.focus = focus;
                                    apply_format(ctx, format);
                                }
                                GeneralNav::ChooseLanguage { focus, choice } => {
                                    ctx.focus = focus;
                                    apply_language(ctx, choice);
                                }
                                GeneralNav::MoveHistory(selection) => {
                                    ctx.history_selected = selection;
                                    ctx.repaint();
                                }
                            }
                            return LRESULT(0);
                        }
                        _ => {}
                    }
                }
                WM_TIMER => {
                    if wparam.0 == DISARM_TIMER_ID {
                        let now = ctx.now_ms();
                        match disarm_timer_step(&mut ctx.destructive, now) {
                            DisarmTimerAction::Stop => stop_disarm_timer(ctx),
                            DisarmTimerAction::DisarmAndStop => {
                                stop_disarm_timer(ctx);
                                ctx.repaint();
                            }
                            DisarmTimerAction::Reschedule => schedule_disarm_timer(ctx),
                        }
                    }
                    return LRESULT(0);
                }
                WM_SYSKEYDOWN => {
                    if ctx.tour.is_some() {
                        return LRESULT(0);
                    }
                    if ctx.recording {
                        let _ = handle_recorder_key(ctx, wparam.0 as u32);
                        return LRESULT(0);
                    }
                }
                WM_KEYUP | WM_SYSKEYUP => {
                    let vk = wparam.0 as u32;
                    let was_suppressed = ctx.tour_key_suppression.release(vk);
                    if was_suppressed || ctx.tour.is_some() || ctx.recording {
                        return LRESULT(0);
                    }
                }
                WM_CHAR | WM_SYSCHAR => {
                    if ctx.tour.is_some() {
                        return LRESULT(0);
                    }
                    if ctx.picker.is_some() {
                        let code = wparam.0 as u32;
                        if let Some(ch) = char::from_u32(code)
                            && !ch.is_control()
                            && ctx.picker.as_ref().is_some_and(|picker| {
                                picker.focus == PickerFocus::Hex
                            })
                        {
                            if let Some(picker) = ctx.picker.as_mut() {
                                picker.push_hex_char(ch);
                            }
                            sync_picker_preview(ctx);
                            ctx.repaint();
                        }
                        return LRESULT(0);
                    }
                    if ctx.tab == SettingsTab::Palettes && !ctx.recording {
                        let code = wparam.0 as u32;
                        if let Some(ch) = char::from_u32(code)
                            && !ch.is_control()
                        {
                            if ctx.palettes_ui.name_edit.is_some() {
                                if name_edit_push(&mut ctx.palettes_ui, ch) {
                                    ctx.repaint();
                                }
                                return LRESULT(0);
                            }
                            if ctx.palettes_ui.focus == PaletteFocus::Hex {
                                if hex_push(&mut ctx.palettes_ui, ch) {
                                    ctx.repaint();
                                }
                                return LRESULT(0);
                            }
                        }
                    }
                    return LRESULT(0);
                }
                WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
                    if ctx.tour.is_some() {
                        return LRESULT(0);
                    }
                }
                WM_CLOSE => {
                    if native_close_marks_tour_seen(ctx.tour.is_some()) {
                        persist_tour_seen(ctx);
                    }
                    ctx.recording = false;
                    disarm_destructive(ctx);
                    ctx.tour_requests.clear();
                    ctx.tour_key_suppression.clear();
                    ctx.picker = None;
                    ctx.tour = None;
                    ctx.tour_hover = TourHit::None;
                    ctx.tour_pressed = TourHit::None;
                    ctx.hover = HitTarget::None;
                    ctx.pressed = HitTarget::None;
                    unsafe {
                        let _ = ShowWindow(hwnd, SW_HIDE);
                    }
                    return LRESULT(0);
                }
                WM_DESTROY => return LRESULT(0),
                WM_NCDESTROY => {
                    unsafe {
                        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                    }
                    return LRESULT(0);
                }
                WM_COMMAND => return LRESULT(0),
                _ => {}
            }
        }
        unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
    }

    fn register_settings_class(hinstance: HINSTANCE) {
        let class_wide = wide(SETTINGS_CLASS);
        let cursor =
            unsafe { LoadCursorW(HINSTANCE::default(), IDC_ARROW) }.unwrap_or_default();
        let class = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_DBLCLKS,
            lpfnWndProc: Some(settings_wndproc),
            hInstance: hinstance,
            hCursor: cursor,
            lpszClassName: PCWSTR(class_wide.as_ptr()),
            ..Default::default()
        };
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::RegisterClassExW(&class);
        }
    }

    pub fn refresh_history_if_open(state: &mut HostState) {
        let Some(window) = state.settings.as_ref() else {
            return;
        };
        let ctx_ptr = window.ctx_ptr;
        if ctx_ptr.is_null() {
            return;
        }
        unsafe {
            let ctx = &mut *ctx_ptr;
            refresh_from_state(ctx);
        }
    }

    pub fn show(host_hwnd: HWND, state: &mut HostState) {
        let existing = state
            .settings
            .as_ref()
            .map(|window| (window.hwnd, window.ctx_ptr));
        if let Some((hwnd, ctx_ptr)) = existing {
            unsafe {
                let ctx = &mut *ctx_ptr;
                ctx.recording = false;
                let requested = crate::tray::take_tour_request();
                let should_request = tour_should_open(
                    ctx.host().config.tour_seen,
                    requested,
                    ctx.tour.is_some(),
                );
                let preserve_transient = should_request
                    && (ctx.picker.is_some() || ctx.palettes_ui.name_edit.is_some());
                if !preserve_transient {
                    refresh_from_state(ctx);
                }
                if should_request {
                    request_tour(ctx);
                }
                let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
                let _ = SetForegroundWindow(hwnd);
                let _ = SetFocus(hwnd);
            }
            return;
        }

        let requested_tour = crate::tray::take_tour_request();
        let auto_tour = tour_should_open(state.config.tour_seen, requested_tour, false);
        let host_state = state as *mut HostState;
        let small_icon = crate::appicon::app_icon_small();
        let big_icon = crate::appicon::app_icon_big();
        let mut ctx = Box::new(SettingsContext::new(
            host_hwnd,
            host_state,
            small_icon,
            big_icon,
        ));
        if auto_tour {
            request_tour(&mut ctx);
        }
        let ctx_ptr = &mut *ctx as *mut SettingsContext;

        let Ok(hinstance) = (unsafe { GetModuleHandleW(None) }) else {
            return;
        };
        let hinstance: HINSTANCE = hinstance.into();
        register_settings_class(hinstance);

        let class_wide = wide(SETTINGS_CLASS);
        let title_wide = wide(SETTINGS_TITLE);
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: CLIENT_W,
            bottom: CLIENT_H,
        };
        unsafe {
            let _ = AdjustWindowRectEx(&mut rect, style, false, WINDOW_EX_STYLE(0));
        }
        let width = rect.right - rect.left;
        let height = rect.bottom - rect.top;
        let hwnd = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                PCWSTR(class_wide.as_ptr()),
                PCWSTR(title_wide.as_ptr()),
                style,
                100,
                100,
                width,
                height,
                HWND::default(),
                windows::Win32::UI::WindowsAndMessaging::HMENU::default(),
                hinstance,
                Some(ctx_ptr.cast()),
            )
        };
        match hwnd {
            Ok(hwnd) => {
                let window = SettingsWindow::new(hwnd, ctx, ctx_ptr);
                state.settings = Some(window);
                unsafe {
                    let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
                    let _ = SetForegroundWindow(hwnd);
                    let _ = SetFocus(hwnd);
                }
            }
            Err(error) => {
                eprintln!(
                    "mrpicker: settings window creation failed (error {})",
                    error.code().0
                );
            }
        }
    }

    pub fn destroy(state: &mut HostState) {
        if let Some(window) = state.settings.take() {
            unsafe {
                let _ = DestroyWindow(window.hwnd);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Lang, LanguageChoice};
    use crate::palettes::MAX_COLORS;

    fn assert_inside(inner: UiRect, outer: UiRect, label: &str) {
        assert!(inner.width > 0 && inner.height > 0, "{label}: positive size");
        assert!(inner.left >= outer.left, "{label}: left inside");
        assert!(inner.top >= outer.top, "{label}: top inside");
        assert!(inner.right() <= outer.right(), "{label}: right inside");
        assert!(inner.bottom() <= outer.bottom(), "{label}: bottom inside");
    }

    #[test]
    fn layout_cards_are_spacious_ordered_and_inside_the_client() {
        let client = UiRect::new(0, 0, CLIENT_W, CLIENT_H);
        assert!((520..=580).contains(&CLIENT_W));
        assert_eq!(CLIENT_H, 700, "settings returns to its compact single-hotkey height");
        let cards = [
            hotkey_card_rect(),
            format_card_rect(),
            behaviour_card_rect(),
            language_card_rect(),
            history_card_rect(),
        ];
        for card in cards {
            assert_inside(card, client, "card");
            assert!(card.width >= 240, "cards keep breathing room");
        }
        for (index, pair) in cards.windows(2).enumerate() {
            if index == 2 {
                // Behaviour and language share a row.
                assert_eq!(pair[0].top, pair[1].top);
                assert!(pair[0].right() + 8 <= pair[1].left);
            } else {
                assert!(
                    pair[0].bottom() + 8 <= pair[1].top,
                    "cards separated at index {index}"
                );
            }
        }
        assert_inside(header_logo_rect(), client, "logo");
        assert_inside(header_title_rect(), client, "title");
        assert_inside(header_subtitle_rect(), client, "subtitle");
        assert!(header_logo_rect().bottom() < hotkey_card_rect().top);
        assert!(history_card_rect().bottom() < footer_line_rect().top);
        assert_inside(about_line_rect(), client, "about line");
        assert_inside(about_desc_rect(), client, "about description");
        assert_inside(status_line_rect(), client, "status line");
    }

    #[test]
    fn expressive_window_shell_header_and_pill_tracks_stay_inside_the_client() {
        let client = UiRect::new(0, 0, CLIENT_W, CLIENT_H);
        let shell = window_shell_rect();
        assert_inside(shell, client, "window shell");
        assert!(shell.width >= 540 && shell.height >= 680);
        assert_inside(header_logo_rect(), shell, "logo tile");
        assert!(header_logo_rect().width >= 48 && header_logo_rect().height >= 48);
        assert_inside(header_icon_rect(), header_logo_rect(), "logo icon");
        assert_inside(tabs_track_rect(), shell, "tabs track");
        assert_inside(tab_general_rect(), tabs_track_rect(), "general tab");
        assert_inside(tab_palettes_rect(), tabs_track_rect(), "palettes tab");
        assert!(tab_general_rect().right() + 4 <= tab_palettes_rect().left);
        assert_inside(language_track_rect(), language_card_rect(), "language track");
        for index in 0..3 {
            assert_inside(
                language_segment_rect(index),
                language_track_rect(),
                "language segment inside track",
            );
        }
        assert_inside(toggle_rect(), autostart_hit_rect(), "expressive switch");
        assert!(toggle_rect().width >= 44 && toggle_rect().height >= 28);
        assert!(format_row_rect(0).width >= 140);
        assert_eq!(format_row_rect(0).top, format_row_rect(2).top);
        assert!(history_grid_rect().bottom() < footer_line_rect().top);
    }

    #[test]
    fn card_children_stay_inside_their_cards_without_overlap() {
        let hotkey = hotkey_card_rect();
        assert_inside(hotkey_title_rect(), hotkey, "hotkey title");
        assert_inside(recorder_rect(), hotkey, "recorder");
        assert_inside(hotkey_message_rect(), hotkey, "hotkey message");
        assert!(hotkey_title_rect().bottom() <= recorder_rect().top);
        assert!(recorder_rect().bottom() <= hotkey_message_rect().top);
        assert!(hotkey_message_rect().bottom() <= hotkey.bottom());

        let format = format_card_rect();
        assert_inside(format_title_rect(), format, "format title");
        for index in 0..3 {
            assert_inside(format_row_rect(index), format, "format row");
            assert_inside(format_name_rect(index), format_row_rect(index), "format name");
            assert_inside(format_sample_rect(index), format_row_rect(index), "format sample");
            assert_inside(
                format_indicator_rect(index),
                format_row_rect(index),
                "format indicator",
            );
        }
        assert_inside(format_preview_rect(), format, "format preview");
        assert!(format_title_rect().right() + 8 <= format_preview_rect().left);
        assert!(format_preview_rect().bottom() <= format_row_rect(0).top);
        for index in 0..3 {
            assert!(
                format_name_rect(index).bottom() <= format_sample_rect(index).top,
                "format pill name and sample stack cleanly"
            );
            if index < 2 {
                assert!(
                    format_row_rect(index).right() + 8 <= format_row_rect(index + 1).left,
                    "format pills sit in a horizontal expressive row"
                );
            }
        }
        assert_eq!(format_row_rect(0).top, format_row_rect(2).top);
        assert_eq!(format_row_rect(0).bottom(), format_row_rect(2).bottom());

        for (index, _) in [
            LanguageChoice::System,
            LanguageChoice::English,
            LanguageChoice::Spanish,
        ]
        .into_iter()
        .enumerate()
        {
            assert_inside(
                language_segment_rect(index),
                language_card_rect(),
                "language segment",
            );
        }
        assert_inside(toggle_rect(), autostart_hit_rect(), "toggle");
        assert_inside(autostart_label_rect(), autostart_hit_rect(), "autostart label");
        assert_inside(autostart_hit_rect(), behaviour_card_rect(), "autostart hit area");

        let history = history_card_rect();
        assert_inside(history_title_rect(), history, "history title");
        assert_inside(clear_history_rect(), history, "clear history");
        assert_inside(history_grid_rect(), history, "history grid");
        assert!(history_title_rect().right() <= clear_history_rect().left);
        assert!(history_title_rect().bottom() <= history_grid_rect().top);
    }

    #[test]
    fn header_icon_is_centered_in_the_logo_slot_and_aligned_with_title() {
        let logo = header_logo_rect();
        let icon = header_icon_rect();
        let title = header_title_rect();
        assert_eq!(icon.left, logo.left + (logo.width - icon.width) / 2);
        assert_eq!(icon.top, logo.top + (logo.height - icon.height) / 2);
        assert_eq!(icon.width, 32);
        assert_eq!(icon.height, 32);
        assert_eq!(icon.top + icon.height / 2, title.top + title.height / 2);
    }

    #[test]
    fn history_grid_fills_the_inner_width_and_stays_in_its_card() {
        let card = history_card_rect();
        let grid = history_grid_rect();
        assert_eq!(history_tile_rect(0).left, grid.left);
        assert_eq!(history_tile_rect(4).right(), grid.right());
        assert_eq!(history_tile_rect(19).bottom(), grid.bottom());
        for index in 0..HISTORY_LIMIT {
            let tile = history_tile_rect(index);
            assert_inside(tile, card, "history tile");
            assert_inside(history_tile_swatch_rect(index), tile, "tile swatch");
            assert_inside(history_tile_label_rect(index), tile, "tile label");
            assert!(
                history_tile_swatch_rect(index).right() <= history_tile_label_rect(index).left
            );
            if index % HISTORY_COLUMNS != HISTORY_COLUMNS - 1 {
                assert!(tile.right() + 2 <= history_tile_rect(index + 1).left);
            }
            if index + HISTORY_COLUMNS < HISTORY_LIMIT {
                assert!(tile.bottom() + 2 <= history_tile_rect(index + HISTORY_COLUMNS).top);
            }
        }
    }

    #[test]
    fn hit_test_maps_controls_and_visible_history_tiles() {
        let recorder = recorder_rect();
        assert_eq!(
            hit_test(recorder.left, recorder.top, 0),
            HitTarget::Control(FOCUS_RECORDER)
        );
        assert_eq!(
            hit_test(recorder.right() - 1, recorder.bottom() - 1, 0),
            HitTarget::Control(FOCUS_RECORDER)
        );
        assert_eq!(hit_test(recorder.right(), recorder.top, 0), HitTarget::None);
        assert_eq!(
            hit_test(100, 185, 0),
            HitTarget::None,
            "the removed second-hotkey row is not interactive"
        );
        assert_eq!(hit_test(10, 10, 20), HitTarget::None);

        for index in 0..3 {
            let row = format_row_rect(index);
            assert_eq!(
                hit_test(row.left + 4, row.top + 4, 20),
                HitTarget::Control(FOCUS_FORMAT_HEX + index)
            );
        }
        let label = autostart_label_rect();
        assert_eq!(
            hit_test(label.left + 4, label.top + 4, 20),
            HitTarget::Control(FOCUS_AUTOSTART)
        );
        for index in 0..3 {
            let segment = language_segment_rect(index);
            assert_eq!(
                hit_test(segment.left + 4, segment.top + 4, 20),
                HitTarget::Control(FOCUS_LANG_SYSTEM + index)
            );
        }
        let clear = clear_history_rect();
        assert_eq!(
            hit_test(clear.left + 4, clear.top + 4, 20),
            HitTarget::Control(FOCUS_CLEAR_HISTORY)
        );

        let tile = history_tile_rect(2);
        assert_eq!(
            hit_test(tile.left + 3, tile.top + 3, 3),
            HitTarget::HistoryTile(2)
        );
        assert_eq!(
            hit_test(tile.left + 3, tile.top + 3, 2),
            HitTarget::None,
            "tiles beyond the current history length are not clickable"
        );
        assert_eq!(hit_test(tile.left + 3, tile.top + 3, 0), HitTarget::None);

        let last = history_tile_rect(19);
        assert_eq!(
            hit_test(last.right() - 1, last.bottom() - 1, 20),
            HitTarget::HistoryTile(19)
        );
    }

    #[test]
    fn tab_and_arrow_navigation_wrap_within_groups_and_controls() {
        assert_eq!(tab_focus(FOCUS_RECORDER, false), FOCUS_FORMAT_HEX);
        assert_eq!(tab_focus(FOCUS_CLEAR_HISTORY, false), FOCUS_RECORDER);
        assert_eq!(tab_focus(FOCUS_RECORDER, true), FOCUS_CLEAR_HISTORY);
        assert_eq!(tab_focus(FOCUS_CLEAR_HISTORY, true), FOCUS_LANG_SPANISH);

        assert_eq!(
            arrow_action(FOCUS_FORMAT_HEX, Arrow::Right),
            NavAction::ChooseFormat {
                focus: FOCUS_FORMAT_RGB,
                format: ColorFormat::Rgb
            }
        );
        assert_eq!(
            arrow_action(FOCUS_FORMAT_HEX, Arrow::Left),
            NavAction::ChooseFormat {
                focus: FOCUS_FORMAT_HSL,
                format: ColorFormat::Hsl
            }
        );
        assert_eq!(
            arrow_action(FOCUS_FORMAT_HSL, Arrow::Down),
            NavAction::ChooseFormat {
                focus: FOCUS_FORMAT_HEX,
                format: ColorFormat::Hex
            }
        );
        assert_eq!(
            arrow_action(FOCUS_LANG_SYSTEM, Arrow::Left),
            NavAction::ChooseLanguage {
                focus: FOCUS_LANG_SPANISH,
                choice: LanguageChoice::Spanish
            }
        );
        assert_eq!(
            arrow_action(FOCUS_LANG_SYSTEM, Arrow::Down),
            NavAction::ChooseLanguage {
                focus: FOCUS_LANG_ENGLISH,
                choice: LanguageChoice::English
            }
        );
        assert_eq!(
            arrow_action(FOCUS_LANG_SPANISH, Arrow::Right),
            NavAction::ChooseLanguage {
                focus: FOCUS_LANG_SYSTEM,
                choice: LanguageChoice::System
            }
        );
        assert_eq!(
            arrow_action(FOCUS_RECORDER, Arrow::Right),
            NavAction::MoveFocus(FOCUS_FORMAT_HEX)
        );
        assert_eq!(
            arrow_action(FOCUS_RECORDER, Arrow::Up),
            NavAction::MoveFocus(FOCUS_CLEAR_HISTORY)
        );
        assert_eq!(
            arrow_action(FOCUS_CLEAR_HISTORY, Arrow::Down),
            NavAction::MoveFocus(FOCUS_RECORDER)
        );
        assert_eq!(
            arrow_action(FOCUS_AUTOSTART, Arrow::Left),
            NavAction::MoveFocus(FOCUS_FORMAT_HSL)
        );
    }

    #[test]
    fn control_action_maps_every_visible_control() {
        assert_eq!(
            control_action(HitTarget::Control(FOCUS_RECORDER)),
            ControlAction::StartRecording
        );
        assert_eq!(
            control_action(HitTarget::Control(FOCUS_FORMAT_HEX)),
            ControlAction::SetFormat(ColorFormat::Hex)
        );
        assert_eq!(
            control_action(HitTarget::Control(FOCUS_FORMAT_RGB)),
            ControlAction::SetFormat(ColorFormat::Rgb)
        );
        assert_eq!(
            control_action(HitTarget::Control(FOCUS_FORMAT_HSL)),
            ControlAction::SetFormat(ColorFormat::Hsl)
        );
        assert_eq!(
            control_action(HitTarget::Control(FOCUS_AUTOSTART)),
            ControlAction::ToggleAutostart
        );
        assert_eq!(
            control_action(HitTarget::Control(FOCUS_LANG_SYSTEM)),
            ControlAction::SetLanguage(LanguageChoice::System)
        );
        assert_eq!(
            control_action(HitTarget::Control(FOCUS_LANG_ENGLISH)),
            ControlAction::SetLanguage(LanguageChoice::English)
        );
        assert_eq!(
            control_action(HitTarget::Control(FOCUS_LANG_SPANISH)),
            ControlAction::SetLanguage(LanguageChoice::Spanish)
        );
        assert_eq!(
            control_action(HitTarget::Control(FOCUS_CLEAR_HISTORY)),
            ControlAction::ClearHistory
        );
        assert_eq!(
            control_action(HitTarget::Control(FOCUS_SHOW_TOUR)),
            ControlAction::ShowTour
        );
        assert_eq!(
            control_action(HitTarget::HistoryTile(0)),
            ControlAction::CopyHistory
        );
        assert_eq!(control_action(HitTarget::None), ControlAction::None);
    }

    #[test]
    fn recorder_and_format_labels_are_localized() {
        assert_eq!(
            recorder_label(true, Lang::En, "Ctrl+Alt+C"),
            i18n::tr(Lang::En, i18n::HOTKEY_RECORDING)
        );
        assert_eq!(
            recorder_label(true, Lang::Es, "Ctrl+Alt+C"),
            i18n::tr(Lang::Es, i18n::HOTKEY_RECORDING)
        );
        assert_eq!(recorder_label(false, Lang::En, "Ctrl+Alt+C"), "Ctrl+Alt+C");
        assert_eq!(recorder_label(false, Lang::Es, "Ctrl+Alt+C"), "Ctrl+Alt+C");

        let sample = Rgb::new(58, 123, 213);
        let en = format_choice_labels(Lang::En, sample);
        let es = format_choice_labels(Lang::Es, sample);
        assert_eq!(en[0].0, "HEX");
        assert_eq!(en[1].0, "RGB");
        assert_eq!(en[2].0, "HSL");
        assert_eq!(es[0].0, "HEX");
        assert_eq!(en[0].1, "#3a7bd5");
        assert_eq!(en[1].1, "rgb(58, 123, 213)");
        assert_eq!(en[2].1, crate::format::format_color(sample, ColorFormat::Hsl));
        assert_eq!(en, es);
    }

    fn custom_store(colors: &[&str]) -> PaletteStore {
        let mut store = PaletteStore::defaults();
        store.palettes.truncate(1);
        store.palettes[0].name = "Test".to_string();
        store.palettes[0].colors = colors.iter().map(|color| (*color).to_string()).collect();
        store.active = Some("p1".to_string());
        store
    }

    #[test]
    fn palette_ui_layout_stays_inside_window_without_overlap() {
        let client = UiRect::new(0, 0, CLIENT_W, CLIENT_H);
        let general = tab_general_rect();
        let palettes = tab_palettes_rect();
        assert_inside(general, client, "general tab");
        assert_inside(palettes, client, "palettes tab");
        assert!(general.right() + 4 <= palettes.left);
        assert!(header_title_rect().right() <= general.left);
        assert!(header_subtitle_rect().right() <= general.left);
        assert!(general.bottom() <= header_line_rect().top);
        assert!(palettes.bottom() <= header_line_rect().top);

        let palettes_card = palettes_card_rect();
        let color_card = color_card_rect();
        assert_inside(palettes_card, client, "palettes card");
        assert_inside(color_card, client, "color card");
        assert!(palettes_card.bottom() + 8 <= color_card.top);
        assert!(color_card.bottom() < footer_line_rect().top);

        assert_inside(palettes_title_rect(), palettes_card, "palettes title");
        for rect in [
            palette_new_rect(),
            palette_rename_rect(),
            palette_delete_rect(),
        ] {
            assert_inside(rect, palettes_card, "palette action");
        }
        assert!(palette_new_rect().right() <= palette_rename_rect().left);
        assert!(palette_rename_rect().right() <= palette_delete_rect().left);
        assert!(palette_delete_rect().right() <= palettes_card.right());
        assert_inside(palette_name_field_rect(), palettes_card, "name field");
        assert_inside(palette_name_save_rect(), palettes_card, "name save");
        assert_inside(palette_name_cancel_rect(), palettes_card, "name cancel");
        assert!(palette_name_field_rect().right() <= palette_name_save_rect().left);
        assert!(palette_name_save_rect().right() <= palette_name_cancel_rect().left);
        assert_inside(palette_info_rect(), palettes_card, "palette info");
        assert_inside(palette_list_rect(), palettes_card, "palette list");

        for index in 0..MAX_PALETTES {
            let chip = palette_chip_rect(index);
            assert_inside(chip, palette_list_rect(), "palette chip");
            assert_inside(palette_chip_label_rect(index), chip, "chip label");
            assert_inside(palette_chip_count_rect(index), chip, "chip count");
            assert_inside(palette_chip_dot_rect(index), chip, "chip dot");
            assert!(palette_chip_label_rect(index).right() <= palette_chip_count_rect(index).left);
            assert!(palette_chip_count_rect(index).right() <= palette_chip_dot_rect(index).left);
            if index % PALETTE_COLUMNS != PALETTE_COLUMNS - 1 {
                assert!(chip.right() + 4 <= palette_chip_rect(index + 1).left);
            }
            if index + PALETTE_COLUMNS < MAX_PALETTES {
                assert!(chip.bottom() + 2 <= palette_chip_rect(index + PALETTE_COLUMNS).top);
            }
        }
        let last_chip = palette_chip_rect(MAX_PALETTES - 1);
        assert!(last_chip.right() <= palette_list_rect().right());
        assert!(last_chip.bottom() <= palette_list_rect().bottom());

        assert_inside(color_title_rect(), color_card, "color title");
        assert_inside(color_grid_rect(), color_card, "color grid");
        assert_inside(color_page_prev_rect(), color_card, "page prev");
        assert_inside(color_page_label_rect(), color_card, "page label");
        assert_inside(color_page_next_rect(), color_card, "page next");
        assert_inside(hex_field_rect(), color_card, "hex field");
        assert_inside(color_primary_rect(), color_card, "color primary");
        assert_inside(color_remove_rect(), color_card, "color remove");
        assert_inside(color_move_left_rect(), color_card, "color move left");
        assert_inside(color_move_right_rect(), color_card, "color move right");
        assert_inside(palette_hint_rect(), color_card, "palette hint");
        assert_inside(palette_copy_hint_rect(), color_card, "palette copy hint");
        assert!(color_grid_rect().bottom() <= color_page_prev_rect().top);
        assert!(color_page_prev_rect().right() <= color_page_label_rect().left);
        assert!(color_page_label_rect().right() <= color_page_next_rect().left);
        assert!(color_page_prev_rect().bottom() <= hex_field_rect().top);
        assert!(hex_field_rect().right() <= color_primary_rect().left);
        assert!(color_primary_rect().right() <= color_remove_rect().left);
        assert!(color_remove_rect().right() <= color_move_left_rect().left);
        assert!(color_move_left_rect().right() <= color_move_right_rect().left);
        assert!(hex_field_rect().bottom() <= palette_hint_rect().top);
        assert!(palette_hint_rect().bottom() <= palette_copy_hint_rect().top);
        for slot in 0..COLOR_PAGE_SIZE {
            let tile = color_tile_rect(slot);
            assert_inside(tile, color_grid_rect(), "color tile");
            assert_inside(color_tile_swatch_rect(slot), tile, "tile swatch");
            assert_inside(color_tile_label_rect(slot), tile, "tile label");
            assert!(
                color_tile_swatch_rect(slot).bottom() <= color_tile_label_rect(slot).top
            );
            if slot % COLOR_COLUMNS != COLOR_COLUMNS - 1 {
                assert!(tile.right() + 2 <= color_tile_rect(slot + 1).left);
            }
            if slot + COLOR_COLUMNS < COLOR_PAGE_SIZE {
                assert!(
                    tile.bottom() + 2 <= color_tile_rect(slot + COLOR_COLUMNS).top
                );
            }
        }
    }

    #[test]
    fn palette_hit_test_maps_tabs_chips_tiles_and_actions() {
        let mut store = PaletteStore::defaults();
        let mut ui = PalettesUi::new(&store);
        assert_eq!(ui.selected_palette.as_deref(), Some("p1"));
        assert_eq!(ui.selected_color, None);

        let tab = tab_palettes_rect();
        assert_eq!(palettes_hit_test(tab.left + 2, tab.top + 2, &store, &ui), HitTarget::Tab(SettingsTab::Palettes));
        let tab = tab_general_rect();
        assert_eq!(palettes_hit_test(tab.right() - 1, tab.bottom() - 1, &store, &ui), HitTarget::Tab(SettingsTab::General));

        let chip = palette_chip_rect(2);
        assert_eq!(palettes_hit_test(chip.left + 2, chip.top + 2, &store, &ui), HitTarget::PaletteChip(2));
        let new = palette_new_rect();
        assert_eq!(palettes_hit_test(new.left + 2, new.top + 2, &store, &ui), HitTarget::PaletteNew);
        let rename = palette_rename_rect();
        assert_eq!(palettes_hit_test(rename.left + 2, rename.top + 2, &store, &ui), HitTarget::PaletteRename);
        let delete = palette_delete_rect();
        assert_eq!(palettes_hit_test(delete.left + 2, delete.top + 2, &store, &ui), HitTarget::PaletteDelete);
        assert!(select_palette_at(&mut ui, &mut store, 1));
        assert_eq!(ui.selected_palette.as_deref(), Some("p2"));
        assert_eq!(store.active.as_deref(), Some("p2"));

        let tile = color_tile_rect(3);
        assert_eq!(
            palettes_hit_test(tile.left + 2, tile.top + 2, &store, &ui),
            HitTarget::ColorTile(3)
        );
        let hex = hex_field_rect();
        assert_eq!(palettes_hit_test(hex.left + 2, hex.top + 2, &store, &ui), HitTarget::HexField);
        let primary = color_primary_rect();
        assert_eq!(palettes_hit_test(primary.left + 2, primary.top + 2, &store, &ui), HitTarget::ColorPrimary);
        let remove = color_remove_rect();
        assert_eq!(palettes_hit_test(remove.left + 2, remove.top + 2, &store, &ui), HitTarget::None);
        assert!(select_color_at(&mut ui, &store, 2));
        assert_eq!(palettes_hit_test(remove.left + 2, remove.top + 2, &store, &ui), HitTarget::ColorRemove);
        let left = color_move_left_rect();
        let right = color_move_right_rect();
        assert_eq!(palettes_hit_test(left.left + 2, left.top + 2, &store, &ui), HitTarget::ColorMoveLeft);
        assert_eq!(palettes_hit_test(right.left + 2, right.top + 2, &store, &ui), HitTarget::ColorMoveRight);
        assert!(select_color_at(&mut ui, &store, 0));
        assert_eq!(palettes_hit_test(left.left + 2, left.top + 2, &store, &ui), HitTarget::None);
        assert!(select_color_at(&mut ui, &store, 11));
        assert_eq!(palettes_hit_test(right.left + 2, right.top + 2, &store, &ui), HitTarget::None);

        start_new_palette_edit(&mut ui, "Palette 4");
        let field = palette_name_field_rect();
        assert_eq!(
            palettes_hit_test(field.left + 2, field.top + 2, &store, &ui),
            HitTarget::PaletteNameField
        );
        let save = palette_name_save_rect();
        assert_eq!(
            palettes_hit_test(save.left + 2, save.top + 2, &store, &ui),
            HitTarget::PaletteNameSave
        );
        let cancel = palette_name_cancel_rect();
        assert_eq!(
            palettes_hit_test(cancel.left + 2, cancel.top + 2, &store, &ui),
            HitTarget::PaletteNameCancel
        );

        let mut empty = PaletteStore {
            palettes: Vec::new(),
            active: None,
        };
        let mut empty_ui = PalettesUi::new(&empty);
        assert_eq!(empty_ui.focus, PaletteFocus::New);
        assert_eq!(palettes_hit_test(new.left + 2, new.top + 2, &empty, &empty_ui), HitTarget::PaletteNew);
        assert_eq!(palettes_hit_test(rename.left + 2, rename.top + 2, &empty, &empty_ui), HitTarget::None);

        for index in 0..MAX_PALETTES {
            let name = format!("P{index}");
            empty.create(&name).unwrap();
        }
        empty_ui.sync(&empty);
        assert_eq!(palettes_hit_test(new.left + 2, new.top + 2, &empty, &empty_ui), HitTarget::None);
    }

    #[test]
    fn palette_focus_cycle_skips_disabled_and_arrows_navigate() {
        let mut store = PaletteStore::defaults();
        store.set_active("p2").unwrap();
        let mut ui = PalettesUi::new(&store);
        ui.focus = PaletteFocus::PaletteList;
        assert_eq!(next_palette_focus(PaletteFocus::PaletteList, false, &store, &ui), PaletteFocus::ColorGrid);
        assert_eq!(next_palette_focus(PaletteFocus::ColorGrid, false, &store, &ui), PaletteFocus::Hex);
        assert_eq!(next_palette_focus(PaletteFocus::Hex, false, &store, &ui), PaletteFocus::Primary);
        assert_eq!(next_palette_focus(PaletteFocus::Primary, false, &store, &ui), PaletteFocus::TabGeneral);
        assert_eq!(next_palette_focus(PaletteFocus::TabGeneral, true, &store, &ui), PaletteFocus::Primary);
        assert_eq!(next_palette_focus(PaletteFocus::New, false, &store, &ui), PaletteFocus::Rename);

        let empty = PaletteStore { palettes: Vec::new(), active: None };
        let empty_ui = PalettesUi::new(&empty);
        assert_eq!(next_palette_focus(PaletteFocus::New, false, &empty, &empty_ui), PaletteFocus::TabGeneral);
        assert_eq!(next_palette_focus(PaletteFocus::TabGeneral, true, &empty, &empty_ui), PaletteFocus::New);

        ui.focus = PaletteFocus::PaletteList;
        ui.selected_color = None;
        assert!(select_palette_at(&mut ui, &mut store, 0));
        assert_eq!(palette_arrow(&mut ui, &mut store, Arrow::Right), PaletteNav::SelectionChanged);
        assert_eq!(ui.selected_palette.as_deref(), Some("p2"));
        assert_eq!(palette_arrow(&mut ui, &mut store, Arrow::Left), PaletteNav::SelectionChanged);
        assert_eq!(ui.selected_palette.as_deref(), Some("p1"));
        assert_eq!(palette_arrow(&mut ui, &mut store, Arrow::Down), PaletteNav::SelectionChanged);
        assert_eq!(ui.selected_palette.as_deref(), Some("p4"));
        assert_eq!(palette_arrow(&mut ui, &mut store, Arrow::Up), PaletteNav::SelectionChanged);
        assert_eq!(ui.selected_palette.as_deref(), Some("p1"));

        assert!(select_palette_at(&mut ui, &mut store, 1));
        ui.focus = PaletteFocus::ColorGrid;
        ui.selected_color = None;
        ui.hex_text.clear();
        assert_eq!(palette_arrow(&mut ui, &mut store, Arrow::Right), PaletteNav::SelectionChanged);
        assert_eq!(ui.selected_color, Some(0));
        assert_eq!(ui.hex_text.as_str(), "#f44336");
        assert_eq!(palette_arrow(&mut ui, &mut store, Arrow::Right), PaletteNav::SelectionChanged);
        assert_eq!(ui.selected_color, Some(1));
        assert_eq!(palette_arrow(&mut ui, &mut store, Arrow::Down), PaletteNav::SelectionChanged);
        assert_eq!(ui.selected_color, Some(9));
        assert_eq!(palette_arrow(&mut ui, &mut store, Arrow::Up), PaletteNav::SelectionChanged);
        assert_eq!(ui.selected_color, Some(1));
        assert_eq!(palette_arrow(&mut ui, &mut store, Arrow::Left), PaletteNav::SelectionChanged);
        assert_eq!(ui.selected_color, Some(0));

        ui.focus = PaletteFocus::TabGeneral;
        assert_eq!(palette_arrow(&mut ui, &mut store, Arrow::Right), PaletteNav::SwitchTab(SettingsTab::Palettes));
        ui.focus = PaletteFocus::TabPalettes;
        assert_eq!(palette_arrow(&mut ui, &mut store, Arrow::Left), PaletteNav::SwitchTab(SettingsTab::General));
    }

    #[test]
    fn text_buffers_sanitize_lengths_and_backspace() {
        let mut name = TextBuffer::new("");
        assert!(name.push('é', MAX_NAME_LEN, name_char_allowed));
        assert!(!name.push('\n', MAX_NAME_LEN, name_char_allowed));
        assert!(!name.push('\t', MAX_NAME_LEN, name_char_allowed));
        for _ in 0..(MAX_NAME_LEN - 1) {
            assert!(name.push('a', MAX_NAME_LEN, name_char_allowed));
        }
        assert_eq!(name.char_count(), MAX_NAME_LEN);
        assert!(!name.push('b', MAX_NAME_LEN, name_char_allowed));
        assert_eq!(name.as_str().chars().count(), MAX_NAME_LEN);
        assert!(name.backspace());
        assert_eq!(name.char_count(), MAX_NAME_LEN - 1);
        name.clear();
        assert_eq!(name.as_str(), "");
        assert!(!name.backspace());

        let mut hex = TextBuffer::new("");
        assert!(hex.push('#', MAX_HEX_CHARS, hex_char_allowed));
        for ch in ['A', 'b', '0', '9', 'f'] {
            assert!(hex.push(ch, MAX_HEX_CHARS, hex_char_allowed));
        }
        assert_eq!(hex.as_str(), "#Ab09f");
        assert!(hex.push('F', MAX_HEX_CHARS, hex_char_allowed));
        assert_eq!(hex.char_count(), MAX_HEX_CHARS);
        assert!(!hex.push('0', MAX_HEX_CHARS, hex_char_allowed));
        assert!(!hex.push('g', MAX_HEX_CHARS, hex_char_allowed));
        assert!(!hex.push(' ', MAX_HEX_CHARS, hex_char_allowed));
        assert!(hex.backspace());
        assert_eq!(hex.as_str(), "#Ab09f");

        let store = PaletteStore::defaults();
        let mut ui = PalettesUi::new(&store);
        start_new_palette_edit(&mut ui, "Palette 4");
        assert_eq!(ui.name_edit.as_ref().unwrap().kind, NameEditKind::New);
        assert!(name_edit_push(&mut ui, '!'));
        assert_eq!(ui.name_edit.as_ref().unwrap().buffer.as_str(), "Palette 4!");
        assert!(name_edit_backspace(&mut ui));
        assert_eq!(ui.name_edit.as_ref().unwrap().buffer.as_str(), "Palette 4");
        cancel_name_edit(&mut ui);
        assert!(ui.name_edit.is_none());
        assert!(!name_edit_push(&mut ui, 'x'));
        assert!(!name_edit_backspace(&mut ui));

        assert!(start_rename_palette_edit(&mut ui, &store));
        assert_eq!(ui.name_edit.as_ref().unwrap().kind, NameEditKind::Rename);
        assert_eq!(ui.name_edit.as_ref().unwrap().buffer.as_str(), "Default");
        cancel_name_edit(&mut ui);
        assert!(hex_push(&mut ui, 'A'));
        assert_eq!(ui.hex_text.as_str(), "A");
        assert!(hex_backspace(&mut ui));
        assert_eq!(ui.hex_text.as_str(), "");
    }

    #[test]
    fn palette_ui_create_rename_delete_and_target_transitions() {
        let mut store = PaletteStore::defaults();
        let mut ui = PalettesUi::new(&store);
        assert_eq!(palette_new_name_suggestion(&store, Lang::En), "Palette 5");
        assert_eq!(palette_new_name_suggestion(&store, Lang::Es), "Paleta 5");

        assert!(select_palette_at(&mut ui, &mut store, 1));
        assert_eq!(store.active.as_deref(), Some("p2"));
        assert!(start_rename_palette_edit(&mut ui, &store));
        let before = store.clone();
        assert_eq!(ui_rename_palette(&mut store, &mut ui, "   "), Err(PaletteError::NameEmpty));
        assert_eq!(store, before);
        assert!(ui.name_edit.is_some(), "failed rename keeps the edit open");
        assert_eq!(ui_rename_palette(&mut store, &mut ui, "  Work  "), Ok(()));
        assert_eq!(store.palette_by_id("p2").unwrap().name, "Work");
        assert_eq!(store.palette_by_id("p2").unwrap().colors.len(), 12);
        assert!(ui.name_edit.is_none());

        assert_eq!(ui_create_palette(&mut store, &mut ui, "Custom"), Ok("p5".to_string()));
        assert_eq!(ui.selected_palette.as_deref(), Some("p5"));
        assert_eq!(store.active.as_deref(), Some("p5"), "create targets the new palette");
        assert_eq!(ui.selected_color, None);
        assert_eq!(ui.hex_text.as_str(), "");
        assert_eq!(ui.focus, PaletteFocus::PaletteList);
        assert!(ui.name_edit.is_none());

        assert!(select_palette_at(&mut ui, &mut store, 2));
        assert_eq!(store.active.as_deref(), Some("p3"));
        assert!(select_color_at(&mut ui, &store, 2));
        assert_eq!(ui_delete_selected_palette(&mut store, &mut ui), Ok(()));
        assert_eq!(store.active.as_deref(), Some("p4"));
        assert_eq!(ui.selected_palette.as_deref(), Some("p4"));
        assert_eq!(ui.selected_color, None);
        assert_eq!(ui.hex_text.as_str(), "");

        assert!(select_palette_at(&mut ui, &mut store, 0));
        assert_eq!(ui_delete_selected_palette(&mut store, &mut ui), Ok(()));
        assert_eq!(store.active.as_deref(), Some("p2"));
        assert_eq!(ui.selected_palette.as_deref(), Some("p2"));

        assert!(select_palette_at(&mut ui, &mut store, 1));
        assert_eq!(store.active.as_deref(), Some("p4"));
        assert_eq!(ui.selected_palette.as_deref(), Some("p4"));

        assert_eq!(ui_delete_selected_palette(&mut store, &mut ui), Ok(()));
        assert_eq!(store.active.as_deref(), Some("p5"));
        assert_eq!(ui.selected_palette.as_deref(), Some("p5"));
        assert_eq!(ui_delete_selected_palette(&mut store, &mut ui), Ok(()));
        assert_eq!(store.active.as_deref(), Some("p2"));
        assert_eq!(ui.selected_palette.as_deref(), Some("p2"));
        assert_eq!(store.palettes.len(), 1);
        let snapshot = store.clone();
        assert_eq!(ui_delete_selected_palette(&mut store, &mut ui), Err(PaletteError::LastPalette));
        assert_eq!(store, snapshot);
        assert_eq!(ui.selected_palette.as_deref(), Some("p2"));

        assert_eq!(ui_create_palette(&mut store, &mut ui, "First"), Ok("p3".to_string()));
        assert_eq!(store.active.as_deref(), Some("p3"));
        assert_eq!(ui.selected_palette.as_deref(), Some("p3"));
        assert_eq!(ui.focus, PaletteFocus::PaletteList);
    }

    #[test]
    fn palette_ui_color_add_update_remove_move_transitions() {
        let mut store = PaletteStore::defaults();
        store.set_active("p2").unwrap();
        let mut ui = PalettesUi::new(&store);
        assert_eq!(ui.selected_palette.as_deref(), Some("p2"));
        ui.selected_color = None;
        ui.hex_text.clear();

        assert_eq!(ui_add_color(&mut store, &mut ui, "#ABCDEF"), Ok(12));
        assert_eq!(store.palette_by_id("p2").unwrap().colors[12], "#abcdef");
        assert_eq!(ui.selected_color, Some(12));
        assert_eq!(ui.hex_text.as_str(), "#abcdef");
        let snapshot = store.clone();
        assert_eq!(ui_add_color(&mut store, &mut ui, "#abcdef"), Err(PaletteError::DuplicateColor));
        assert_eq!(ui_add_color(&mut store, &mut ui, "bogus"), Err(PaletteError::InvalidColor));
        assert_eq!(store, snapshot);

        assert!(select_color_at(&mut ui, &store, 0));
        assert_eq!(ui.selected_color, Some(0));
        assert_eq!(ui.hex_text.as_str(), "#f44336");
        assert!(select_color_at(&mut ui, &store, 0));
        assert_eq!(ui.selected_color, Some(0), "clicking selects only and keeps selection");

        assert_eq!(ui_update_color(&mut store, &mut ui, "#111111"), Ok(0));
        assert_eq!(store.palette_by_id("p2").unwrap().colors[0], "#111111");
        assert_eq!(ui.hex_text.as_str(), "#111111");
        let snapshot = store.clone();
        assert_eq!(
            ui_update_color(&mut store, &mut ui, "#e91e63"),
            Err(PaletteError::DuplicateColor)
        );
        assert_eq!(store, snapshot);
        assert_eq!(ui_update_color(&mut store, &mut ui, "nope"), Err(PaletteError::InvalidColor));

        assert_eq!(
            ui_primary_color(&mut store, &mut ui, "#222222"),
            Ok(ColorPrimaryOutcome::Updated(0))
        );
        ui.selected_color = None;
        assert_eq!(
            ui_primary_color(&mut store, &mut ui, "#333333"),
            Ok(ColorPrimaryOutcome::Added(13))
        );
        assert_eq!(ui.selected_color, Some(13));
        assert_eq!(ui.hex_text.as_str(), "#333333");

        assert_eq!(ui_remove_color(&mut store, &mut ui), Ok(13));
        assert_eq!(store.palette_by_id("p2").unwrap().colors.len(), 13);
        assert_eq!(ui.selected_color, Some(12));
        assert_eq!(ui.hex_text.as_str(), "#abcdef");

        let mut small = custom_store(&["#000000", "#111111", "#222222", "#333333"]);
        let mut small_ui = PalettesUi::new(&small);
        assert!(select_color_at(&mut small_ui, &small, 1));
        assert_eq!(ui_move_color(&mut small, &mut small_ui, -1), Ok(0));
        assert_eq!(small.palette_by_id("p1").unwrap().colors, vec!["#111111", "#000000", "#222222", "#333333"]);
        assert_eq!(small_ui.selected_color, Some(0));
        assert_eq!(small_ui.hex_text.as_str(), "#111111");
        let snapshot = small.clone();
        assert_eq!(ui_move_color(&mut small, &mut small_ui, -1), Err(PaletteError::OutOfRange));
        assert_eq!(small, snapshot);
        assert_eq!(ui_move_color(&mut small, &mut small_ui, 1), Ok(1));
        assert_eq!(small_ui.selected_color, Some(1));
        assert_eq!(small_ui.hex_text.as_str(), "#111111");
        assert_eq!(ui_remove_color(&mut small, &mut small_ui), Ok(1));
        assert_eq!(small.palette_by_id("p1").unwrap().colors, vec!["#000000", "#222222", "#333333"]);
        assert_eq!(small_ui.selected_color, Some(1));
        assert_eq!(small_ui.hex_text.as_str(), "#222222");
        while !small.palette_by_id("p1").unwrap().colors.is_empty() {
            assert!(ui_remove_color(&mut small, &mut small_ui).is_ok());
        }
        assert_eq!(small_ui.selected_color, None);
        assert_eq!(small_ui.hex_text.as_str(), "");
        assert_eq!(ui_remove_color(&mut small, &mut small_ui), Err(PaletteError::OutOfRange));

        let full_colors: Vec<String> = (0..MAX_COLORS)
            .map(|index| format!("#{index:06x}"))
            .collect();
        let full_refs: Vec<&str> = full_colors.iter().map(String::as_str).collect();
        let mut full = custom_store(&full_refs);
        let mut full_ui = PalettesUi::new(&full);
        assert_eq!(ui_add_color(&mut full, &mut full_ui, "#ffffff"), Err(PaletteError::TooManyColors));
    }

    #[test]
    fn palette_errors_map_to_localized_messages() {
        assert_eq!(
            palette_error_text(Lang::En, PaletteError::InvalidColor),
            "Enter a valid HEX colour like #1a2b3c."
        );
        assert_eq!(
            palette_error_text(Lang::Es, PaletteError::InvalidColor),
            "Escribe un color HEX válido como #1a2b3c."
        );
        assert_eq!(
            palette_error_text(Lang::En, PaletteError::DuplicateColor),
            "That colour is already in this palette."
        );
        assert_eq!(
            palette_error_text(Lang::Es, PaletteError::DuplicateColor),
            "Ese color ya está en esta paleta."
        );
        assert_eq!(
            palette_error_text(Lang::Es, PaletteError::TooManyPalettes),
            "Puedes tener como máximo 20 paletas."
        );
        for error in [
            PaletteError::NotFound,
            PaletteError::NameEmpty,
            PaletteError::NameTooLong,
            PaletteError::TooManyPalettes,
            PaletteError::TooManyColors,
            PaletteError::InvalidColor,
            PaletteError::DuplicateColor,
            PaletteError::OutOfRange,
            PaletteError::LastPalette,
        ] {
            for lang in [Lang::En, Lang::Es] {
                let text = palette_error_text(lang, error.clone());
                assert!(!text.is_empty());
                assert_ne!(text, error.to_string());
            }
        }
        assert_eq!(
            palette_error_text(Lang::En, PaletteError::LastPalette),
            "At least one palette must remain."
        );
        assert_eq!(
            palette_error_text(Lang::Es, PaletteError::LastPalette),
            "Debe quedar al menos una paleta."
        );
    }

    #[test]
    fn palette_save_failure_keeps_previous_snapshot_and_ui() {
        let original_store = PaletteStore::defaults();
        let original_ui = PalettesUi::new(&original_store);
        let mut candidate_store = original_store.clone();
        let mut candidate_ui = original_ui.clone();
        ui_create_palette(&mut candidate_store, &mut candidate_ui, "Work").unwrap();
        assert_eq!(candidate_store.palettes.len(), 5);
        assert_eq!(candidate_store.active.as_deref(), Some("p5"));
        assert_eq!(candidate_ui.selected_palette.as_deref(), Some("p5"));

        let result = persist_palette_candidate(candidate_store.clone(), |store| {
            assert_eq!(store.palettes.len(), 5);
            Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "disk full",
            ))
        });
        assert!(result.is_err());
        assert_eq!(original_store, PaletteStore::defaults());
        assert_eq!(original_ui.selected_palette.as_deref(), Some("p1"));

        let committed =
            persist_palette_candidate(candidate_store.clone(), |_| Ok(())).unwrap();
        assert_eq!(committed, candidate_store);
        assert_eq!(committed.palettes.len(), 5);
    }

    #[test]
    fn general_focus_order_covers_tabs_controls_and_history_and_skips_disabled_clear() {
        assert_eq!(
            next_general_focus(FOCUS_TAB_GENERAL, false, 0),
            FOCUS_TAB_PALETTES
        );
        assert_eq!(
            next_general_focus(FOCUS_LANG_SPANISH, false, 0),
            FOCUS_CLEAR_HISTORY,
            "empty history skips the history grid but keeps Clear retryable"
        );
        assert_eq!(
            next_general_focus(FOCUS_LANG_SPANISH, false, 3),
            FOCUS_HISTORY_GRID
        );
        assert_eq!(
            next_general_focus(FOCUS_HISTORY_GRID, false, 3),
            FOCUS_CLEAR_HISTORY
        );
        assert_eq!(
            next_general_focus(FOCUS_CLEAR_HISTORY, false, 3),
            FOCUS_SHOW_TOUR
        );
        assert_eq!(
            next_general_focus(FOCUS_SHOW_TOUR, false, 3),
            FOCUS_TAB_GENERAL
        );
        assert_eq!(
            next_general_focus(FOCUS_TAB_GENERAL, true, 0),
            FOCUS_SHOW_TOUR
        );
        assert_eq!(
            sync_general_focus(FOCUS_CLEAR_HISTORY, 0),
            FOCUS_CLEAR_HISTORY
        );
        assert_eq!(sync_general_focus(FOCUS_CLEAR_HISTORY, 1), FOCUS_CLEAR_HISTORY);

        let mut seen = Vec::new();
        let mut current = FOCUS_TAB_GENERAL;
        for _ in 0..GENERAL_FOCUS_ORDER.len() {
            seen.push(current);
            current = next_general_focus(current, false, 4);
        }
        assert_eq!(current, FOCUS_TAB_GENERAL, "tab order wraps cleanly");
        seen.sort_unstable();
        assert_eq!(seen, (0..GENERAL_FOCUS_ORDER.len()).collect::<Vec<_>>());

        assert!(general_focus_enabled(FOCUS_CLEAR_HISTORY, 0));
        assert!(general_focus_enabled(FOCUS_CLEAR_HISTORY, 1));
        assert!(!general_focus_enabled(FOCUS_HISTORY_GRID, 0));
        assert!(general_focus_enabled(FOCUS_HISTORY_GRID, 1));
        assert!(general_focus_enabled(FOCUS_TAB_GENERAL, 0));
        assert!(general_focus_enabled(FOCUS_TAB_PALETTES, 0));
        assert!(general_focus_enabled(FOCUS_SHOW_TOUR, 0));
    }

    #[test]
    fn general_arrows_navigate_groups_and_history_tiles() {
        assert_eq!(
            general_arrow_action(FOCUS_RECORDER, None, Arrow::Right, 0),
            GeneralNav::MoveFocus(FOCUS_FORMAT_HEX),
            "the single recorder moves straight to format controls"
        );
        assert_eq!(
            general_arrow_action(FOCUS_RECORDER, None, Arrow::Left, 0),
            GeneralNav::MoveFocus(FOCUS_TAB_PALETTES)
        );
        assert_eq!(
            general_arrow_action(FOCUS_FORMAT_HEX, None, Arrow::Right, 0),
            GeneralNav::ChooseFormat {
                focus: FOCUS_FORMAT_RGB,
                format: ColorFormat::Rgb
            }
        );
        assert_eq!(
            general_arrow_action(FOCUS_LANG_SYSTEM, None, Arrow::Left, 0),
            GeneralNav::ChooseLanguage {
                focus: FOCUS_LANG_SPANISH,
                choice: LanguageChoice::Spanish
            }
        );
        assert_eq!(
            general_arrow_action(FOCUS_HISTORY_GRID, Some(0), Arrow::Down, 12),
            GeneralNav::MoveHistory(Some(HISTORY_COLUMNS))
        );
        assert_eq!(history_arrow(None, Arrow::Right, 5), Some(0));
        assert_eq!(history_arrow(None, Arrow::Left, 5), Some(4));
        assert_eq!(history_arrow(Some(4), Arrow::Right, 5), Some(4));
        assert_eq!(history_arrow(Some(0), Arrow::Left, 5), Some(0));
        assert_eq!(history_arrow(Some(0), Arrow::Down, 12), Some(5));
        assert_eq!(history_arrow(Some(7), Arrow::Down, 12), Some(11));
        assert_eq!(history_arrow(Some(9), Arrow::Up, 12), Some(4));
        assert_eq!(history_arrow(Some(2), Arrow::Up, 12), Some(2));
        assert_eq!(history_arrow(Some(4), Arrow::Up, 12), Some(4));
        assert_eq!(history_arrow(Some(0), Arrow::Up, 12), Some(0));
        assert_eq!(history_arrow(None, Arrow::Right, 0), None);
        assert_eq!(sync_history_selection(None, 0), None);
        assert_eq!(sync_history_selection(Some(9), 3), Some(2));
        assert_eq!(sync_history_selection(None, 3), Some(0));
    }

    #[test]
    fn destructive_confirmation_arms_confirms_disarms_and_expires() {
        let mut state = DestructiveConfirm::default();
        assert_eq!(state.armed(), DestructiveKind::None);
        assert!(!state.click(DestructiveKind::ClearHistory, 1_000));
        assert!(state.is_armed(DestructiveKind::ClearHistory));
        assert!(state.click(DestructiveKind::ClearHistory, 4_999));
        assert_eq!(state.armed(), DestructiveKind::None);

        assert!(!state.click(DestructiveKind::DeletePalette, 10_000));
        assert!(state.is_armed(DestructiveKind::DeletePalette));
        assert!(
            !state.click(DestructiveKind::DeletePalette, 14_000),
            "exactly 4 seconds later the click disarms instead of deleting"
        );
        assert_eq!(state.armed(), DestructiveKind::None);

        assert!(!state.click(DestructiveKind::ClearHistory, 20_000));
        assert!(!state.tick(23_999));
        assert!(state.is_armed(DestructiveKind::ClearHistory));
        assert!(state.tick(24_000));
        assert_eq!(state.armed(), DestructiveKind::None);

        assert!(!state.click(DestructiveKind::ClearHistory, 30_000));
        assert!(
            !state.click(DestructiveKind::DeletePalette, 30_100),
            "clicking another control disarms without arming or deleting"
        );
        assert_eq!(state.armed(), DestructiveKind::None);
        assert!(!state.click(DestructiveKind::DeletePalette, 30_200));
        assert!(state.is_armed(DestructiveKind::DeletePalette));
        state.disarm();
        assert_eq!(state.armed(), DestructiveKind::None);
    }

    #[test]
    fn destructive_labels_and_microcopy_are_localized() {
        assert_eq!(clear_label(false, Lang::En), "Clear");
        assert_eq!(clear_label(true, Lang::En), "Confirm clear?");
        assert_eq!(clear_label(false, Lang::Es), "Borrar");
        assert_eq!(clear_label(true, Lang::Es), "¿Confirmar borrado?");
        assert_eq!(delete_label(false, Lang::En), "Delete");
        assert_eq!(delete_label(true, Lang::En), "Confirm delete?");
        assert_eq!(delete_label(false, Lang::Es), "Eliminar");
        assert_eq!(delete_label(true, Lang::Es), "¿Confirmar eliminación?");
        assert_eq!(
            history_empty_text(Lang::En, "Ctrl+Alt+C"),
            "No colours yet — press Ctrl+Alt+C to pick one."
        );
        assert_eq!(
            history_empty_text(Lang::Es, "Ctrl+Alt+C"),
            "Aún no hay colores: pulsa Ctrl+Alt+C para elegir uno."
        );
        assert_eq!(
            history_empty_text(Lang::En, "Alt+Shift+X"),
            "No colours yet — press Alt+Shift+X to pick one."
        );
        assert_eq!(
            palette_colors_title(Lang::En, "Default"),
            "Colours — Default (target)"
        );
        assert_eq!(
            palette_colors_title(Lang::En, "Tailwind"),
            "Colours — Tailwind (target)"
        );
        assert_eq!(
            palette_colors_title(Lang::Es, "Default"),
            "Colores — Default (destino)"
        );
    }

    #[test]
    fn disabled_destructive_controls_are_not_hit_testable_or_focusable() {
        let clear = clear_history_rect();
        assert_eq!(
            hit_test(clear.left + 4, clear.top + 4, 0),
            HitTarget::Control(FOCUS_CLEAR_HISTORY),
            "Clear stays reachable with an empty history to retry saving"
        );
        assert_eq!(
            hit_test(clear.left + 4, clear.top + 4, 1),
            HitTarget::Control(FOCUS_CLEAR_HISTORY)
        );
        let empty = PaletteStore {
            palettes: Vec::new(),
            active: None,
        };
        let ui = PalettesUi::new(&empty);
        assert!(!palette_focus_enabled(PaletteFocus::Delete, &empty, &ui));
        assert_eq!(
            palettes_hit_test(
                palette_delete_rect().left + 4,
                palette_delete_rect().top + 4,
                &empty,
                &ui
            ),
            HitTarget::None
        );
        let store = custom_store(&["#000000", "#111111"]);
        let ui = PalettesUi::new(&store);
        assert!(!palette_focus_enabled(PaletteFocus::PagePrev, &store, &ui));
        assert!(!palette_focus_enabled(PaletteFocus::PageNext, &store, &ui));
        assert_eq!(
            palettes_hit_test(
                color_page_prev_rect().left + 4,
                color_page_prev_rect().top + 4,
                &store,
                &ui
            ),
            HitTarget::None
        );
        assert_eq!(
            palettes_hit_test(
                color_page_next_rect().left + 4,
                color_page_next_rect().top + 4,
                &store,
                &ui
            ),
            HitTarget::None
        );
    }

    #[test]
    fn every_interactive_rect_is_at_least_24px_and_inside_the_client() {
        let client = UiRect::new(0, 0, CLIENT_W, CLIENT_H);
        let mut rects = vec![
            ("tab general", tab_general_rect()),
            ("tab palettes", tab_palettes_rect()),
            ("recorder", recorder_rect()),
            ("autostart row", autostart_hit_rect()),
            ("autostart toggle", toggle_rect()),
            ("clear history", clear_history_rect()),
            ("show tour", show_tour_rect()),
            ("palette new", palette_new_rect()),
            ("palette rename", palette_rename_rect()),
            ("palette delete", palette_delete_rect()),
            ("palette name field", palette_name_field_rect()),
            ("palette name save", palette_name_save_rect()),
            ("palette name cancel", palette_name_cancel_rect()),
            ("color page prev", color_page_prev_rect()),
            ("color page next", color_page_next_rect()),
            ("color picker trigger", color_picker_button_rect()),
            ("hex field", hex_field_rect()),
            ("color primary", color_primary_rect()),
            ("color remove", color_remove_rect()),
            ("color move left", color_move_left_rect()),
            ("color move right", color_move_right_rect()),
        ];
        for index in 0..3 {
            rects.push(("format row", format_row_rect(index)));
            rects.push(("language segment", language_segment_rect(index)));
        }
        for index in 0..HISTORY_LIMIT {
            rects.push(("history tile", history_tile_rect(index)));
        }
        for index in 0..MAX_PALETTES {
            rects.push(("palette chip", palette_chip_rect(index)));
        }
        for index in 0..COLOR_PAGE_SIZE {
            rects.push(("color tile", color_tile_rect(index)));
        }
        for (label, rect) in rects {
            assert!(
                rect.width >= 24 && rect.height >= 24,
                "{label} is {}x{}, below the 24x24 target",
                rect.width,
                rect.height
            );
            assert_inside(rect, client, label);
        }
        assert!(clear_history_rect().width >= 140, "fits the confirm label");
        assert!(palette_delete_rect().width >= 140, "fits the confirm label");
        assert!(palette_delete_rect().right() <= palettes_card_rect().right());
        assert!(palette_chip_target_rect(0).right() <= palette_chip_rect(0).right());
        assert!(palette_chip_target_rect(0).bottom() <= palette_chip_rect(0).bottom());
        assert!(history_title_rect().right() <= clear_history_rect().left);
        assert!(history_helper_rect().right() <= clear_history_rect().left);
    }

    #[test]
    fn color_picker_trigger_sits_next_to_hex_and_is_hit_testable() {
        let card = color_card_rect();
        let trigger = color_picker_button_rect();
        let hex = hex_field_rect();
        let primary = color_primary_rect();
        assert_inside(trigger, card, "color picker trigger");
        assert!(trigger.width >= 24 && trigger.height >= 24);
        assert!(trigger.right() <= hex.left);
        assert!(hex.right() <= primary.left);
        assert!(hex.width >= 100, "HEX field keeps room for #rrggbb");

        let mut store = PaletteStore::defaults();
        let mut ui = PalettesUi::new(&store);
        assert_eq!(
            palettes_hit_test(
                trigger.left + trigger.width / 2,
                trigger.top + trigger.height / 2,
                &store,
                &ui,
            ),
            HitTarget::ColorPickerButton
        );
        // Clicking the trigger does not steal the hex field hit area.
        assert_eq!(
            palettes_hit_test(hex.left + 2, hex.top + 2, &store, &ui),
            HitTarget::HexField
        );
        // With no palette selected the trigger/hex/primary are inert.
        store.palettes.clear();
        store.active = None;
        ui.sync(&store);
        assert_eq!(
            palettes_hit_test(
                trigger.left + trigger.width / 2,
                trigger.top + trigger.height / 2,
                &store,
                &ui,
            ),
            HitTarget::None
        );
    }

    #[test]
    fn focus_ring_style_is_two_pixel_accent_and_visible_on_accent_fills() {
        use crate::look::{Theme, contrast_ratio, resolve_settings_palette};

        for (theme, dark) in [
            (Theme::Light, false),
            (Theme::Dark, true),
            (Theme::Black, true),
        ] {
            let palette = resolve_settings_palette(theme, dark, None);
            let (ring, width) = focus_ring_style(&palette);
            assert_eq!(ring, palette.accent);
            assert_eq!(width, 2);
            assert!(contrast_ratio(ring, palette.card_bg) >= 3.0);
            assert_eq!(
                control_border(true, false, false, true, &palette),
                focus_ring_style(&palette)
            );
            assert_eq!(
                control_border(false, false, false, false, &palette),
                (palette.disabled_border, 1)
            );
            assert_eq!(focus_ring_inner(&palette, false), palette.accent);
            assert_eq!(focus_ring_inner(&palette, true), palette.accent_text);
            assert!(contrast_ratio(palette.accent_text, palette.accent) >= 4.5);
        }
    }

    #[test]
    fn palette_tab_order_and_hit_test_cover_every_interactive_control() {
        let expected = [
            PaletteFocus::TabGeneral,
            PaletteFocus::TabPalettes,
            PaletteFocus::New,
            PaletteFocus::Rename,
            PaletteFocus::Delete,
            PaletteFocus::PaletteList,
            PaletteFocus::ColorGrid,
            PaletteFocus::PagePrev,
            PaletteFocus::PageNext,
            PaletteFocus::Hex,
            PaletteFocus::Primary,
            PaletteFocus::Remove,
            PaletteFocus::MoveLeft,
            PaletteFocus::MoveRight,
        ];
        assert_eq!(PALETTE_FOCUS_ORDER.to_vec(), expected);
        let general = tab_general_rect();
        let palettes = tab_palettes_rect();
        assert_eq!(
            hit_test(general.left + 1, general.top + 1, 0),
            HitTarget::Tab(SettingsTab::General)
        );
        assert_eq!(
            hit_test(palettes.left + 1, palettes.top + 1, 0),
            HitTarget::Tab(SettingsTab::Palettes)
        );

        let mut store = PaletteStore::defaults();
        let mut ui = PalettesUi::new(&store);
        ui.focus = PaletteFocus::TabGeneral;
        let mut seen = Vec::new();
        loop {
            seen.push(ui.focus);
            let next = next_palette_focus(ui.focus, false, &store, &ui);
            if next == seen[0] {
                break;
            }
            ui.focus = next;
        }
        assert_eq!(seen.len(), 8, "empty default skips ColorGrid, Remove and Move controls");

        assert!(select_palette_at(&mut ui, &mut store, 1));
        assert!(select_color_at(&mut ui, &store, 2));
        ui.focus = PaletteFocus::TabGeneral;
        let mut seen = Vec::new();
        loop {
            seen.push(ui.focus);
            let next = next_palette_focus(ui.focus, false, &store, &ui);
            if next == seen[0] {
                break;
            }
            ui.focus = next;
        }
        assert_eq!(
            seen.len(),
            12,
            "selected colour enables Remove, Move left and Move right for keyboard use"
        );
        for focus in [
            PaletteFocus::Remove,
            PaletteFocus::MoveLeft,
            PaletteFocus::MoveRight,
        ] {
            assert!(seen.contains(&focus), "missing {focus:?} from tab order");
        }
    }

    #[test]
    fn palette_selection_equals_target_and_syncs_to_external_target() {
        let mut store = PaletteStore::defaults();
        let mut ui = PalettesUi::new(&store);
        assert_eq!(ui.selected_palette.as_deref(), Some("p1"));
        assert!(select_palette_at(&mut ui, &mut store, 2));
        assert_eq!(store.active.as_deref(), Some("p3"));
        assert_eq!(ui.selected_palette.as_deref(), Some("p3"));
        assert!(select_color_at(&mut ui, &store, 2));
        assert!(!select_palette_at(&mut ui, &mut store, 2));
        assert_eq!(ui.selected_palette.as_deref(), Some("p3"));
        assert_eq!(ui.selected_color, Some(2));

        store.set_active("p4").unwrap();
        ui.page = 1;
        ui.sync(&store);
        assert_eq!(ui.selected_palette.as_deref(), Some("p4"));
        assert_eq!(ui.selected_color, None);
        assert_eq!(ui.page, 0);

        let committed =
            persist_palette_candidate(store.clone(), |candidate| {
                assert_eq!(candidate.active.as_deref(), Some("p4"));
                Ok(())
            })
            .expect("selection target persists atomically");
        assert_eq!(committed.active.as_deref(), Some("p4"));

        let mut failed = store.clone();
        failed.set_active("p2").unwrap();
        let result = persist_palette_candidate(failed, |_| {
            Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "disk full",
            ))
        });
        assert!(result.is_err());
        assert_eq!(store.active.as_deref(), Some("p4"));
    }

    #[test]
    fn palette_copy_formats_value_localizes_status_and_keeps_selection() {
        let store = custom_store(&["#ff8000"]);
        let mut ui = PalettesUi::new(&store);
        assert_eq!(selected_color_copy_text(&ui, &store, ColorFormat::Hex), None);
        assert!(select_color_at(&mut ui, &store, 0));
        assert_eq!(ui.selected_color, Some(0));
        assert_eq!(
            palette_copy_value("#ff8000", ColorFormat::Hex).as_deref(),
            Some("#ff8000")
        );
        assert_eq!(
            palette_copy_value("#ff8000", ColorFormat::Rgb).as_deref(),
            Some("rgb(255, 128, 0)")
        );
        assert_eq!(
            palette_copy_value("#ff8000", ColorFormat::Hsl).as_deref(),
            Some("hsl(30, 100%, 50%)")
        );
        assert_eq!(
            selected_color_copy_text(&ui, &store, ColorFormat::Hex).as_deref(),
            Some("#ff8000")
        );
        assert_eq!(ui.selected_color, Some(0), "copy keeps selection");
        assert_eq!(palette_copy_value("bogus", ColorFormat::Hex), None);
        assert_eq!(palette_copied_status(Lang::En, "#ff8000"), "Copied #ff8000");
        assert_eq!(palette_copied_status(Lang::Es, "#ff8000"), "Copiado #ff8000");
        assert_eq!(
            palette_copy_failed_status(Lang::En),
            "Could not copy the colour"
        );
        assert_eq!(
            palette_copy_failed_status(Lang::Es),
            "No se pudo copiar el color"
        );
    }

    #[test]
    fn color_paging_layout_hit_test_navigation_and_page_reset() {
        assert_eq!(color_page_count(0), 1);
        assert_eq!(color_page_count(32), 1);
        assert_eq!(color_page_count(33), 2);
        assert_eq!(color_page_count(64), 2);
        assert_eq!(COLOR_COLUMNS, 8);
        assert_eq!(COLOR_ROWS, 4);
        assert_eq!(COLOR_PAGE_SIZE, 32);

        let colors: Vec<String> = (0..64).map(|index| format!("#{index:06x}")).collect();
        let refs: Vec<&str> = colors.iter().map(String::as_str).collect();
        let mut store = custom_store(&refs);
        let mut ui = PalettesUi::new(&store);

        let tile0 = color_tile_rect(0);
        let tile31 = color_tile_rect(31);
        let prev = color_page_prev_rect();
        let next = color_page_next_rect();
        assert_eq!(
            palettes_hit_test(tile0.left + 2, tile0.top + 2, &store, &ui),
            HitTarget::ColorTile(0)
        );
        assert_eq!(
            palettes_hit_test(tile31.left + 2, tile31.top + 2, &store, &ui),
            HitTarget::ColorTile(31)
        );
        assert_eq!(
            palettes_hit_test(prev.left + 2, prev.top + 2, &store, &ui),
            HitTarget::None
        );
        assert_eq!(
            palettes_hit_test(next.left + 2, next.top + 2, &store, &ui),
            HitTarget::ColorPageNext
        );
        assert!(palette_focus_enabled(PaletteFocus::PageNext, &store, &ui));
        assert!(!palette_focus_enabled(PaletteFocus::PagePrev, &store, &ui));
        assert!(palette_page_next(&mut ui, &store));
        assert_eq!(ui.page, 1);
        assert!(!palette_focus_enabled(PaletteFocus::PageNext, &store, &ui));
        assert!(palette_focus_enabled(PaletteFocus::PagePrev, &store, &ui));
        assert_eq!(
            palettes_hit_test(tile0.left + 2, tile0.top + 2, &store, &ui),
            HitTarget::ColorTile(32),
            "page two maps the same slots to global indices"
        );
        assert_eq!(
            palettes_hit_test(tile31.left + 2, tile31.top + 2, &store, &ui),
            HitTarget::ColorTile(63)
        );
        assert_eq!(
            palettes_hit_test(prev.left + 2, prev.top + 2, &store, &ui),
            HitTarget::ColorPagePrev
        );
        assert_eq!(
            palettes_hit_test(next.left + 2, next.top + 2, &store, &ui),
            HitTarget::None
        );

        let mut forty = store.clone();
        forty.palettes[0].colors.truncate(40);
        let mut ui40 = PalettesUi::new(&forty);
        assert!(palette_page_next(&mut ui40, &forty));
        let beyond = color_tile_rect(8);
        assert_eq!(
            palettes_hit_test(beyond.left + 2, beyond.top + 2, &forty, &ui40),
            HitTarget::None,
            "slots beyond the current page length are not hit-testable"
        );

        assert_eq!(palette_page_label(Lang::En, 1, 2), "Page 1/2");
        assert_eq!(palette_page_label(Lang::Es, 2, 2), "Página 2/2");

        let mut nav_ui = PalettesUi::new(&store);
        nav_ui.focus = PaletteFocus::ColorGrid;
        assert!(select_color_at(&mut nav_ui, &store, 31));
        assert_eq!(nav_ui.page, 0);
        assert_eq!(
            palette_arrow(&mut nav_ui, &mut store, Arrow::Right),
            PaletteNav::SelectionChanged
        );
        assert_eq!(nav_ui.selected_color, Some(32));
        assert_eq!(nav_ui.page, 1);
        assert_eq!(
            palette_arrow(&mut nav_ui, &mut store, Arrow::Left),
            PaletteNav::SelectionChanged
        );
        assert_eq!(nav_ui.selected_color, Some(31));
        assert_eq!(nav_ui.page, 0);

        assert!(select_color_at(&mut nav_ui, &store, 0));
        assert_eq!(
            palette_arrow(&mut nav_ui, &mut store, Arrow::Left),
            PaletteNav::SelectionChanged
        );
        assert_eq!(nav_ui.selected_color, Some(63));
        assert_eq!(nav_ui.page, 1);
        assert_eq!(
            palette_arrow(&mut nav_ui, &mut store, Arrow::Right),
            PaletteNav::SelectionChanged
        );
        assert_eq!(nav_ui.selected_color, Some(0));
        assert_eq!(nav_ui.page, 0);

        assert!(select_color_at(&mut nav_ui, &store, 31));
        assert_eq!(
            palette_arrow(&mut nav_ui, &mut store, Arrow::Down),
            PaletteNav::SelectionChanged
        );
        assert_eq!(nav_ui.selected_color, Some(39));
        assert_eq!(nav_ui.page, 1);
        assert_eq!(
            palette_arrow(&mut nav_ui, &mut store, Arrow::Up),
            PaletteNav::SelectionChanged
        );
        assert_eq!(nav_ui.selected_color, Some(31));
        assert_eq!(nav_ui.page, 0);

        assert!(palette_set_page(&mut nav_ui, &store, 1));
        assert_eq!(nav_ui.page, 1);
        let mut multi = PaletteStore::defaults();
        multi.palettes[0].colors = colors.clone();
        let mut multi_ui = PalettesUi::new(&multi);
        assert!(palette_set_page(&mut multi_ui, &multi, 1));
        assert!(select_palette_at(&mut multi_ui, &mut multi, 1));
        assert_eq!(multi_ui.page, 0, "selecting another palette resets the page");

        let mut move_store = custom_store(&refs[..33]);
        let mut move_ui = PalettesUi::new(&move_store);
        assert!(select_color_at(&mut move_ui, &move_store, 32));
        assert_eq!(move_ui.page, 1);
        assert_eq!(ui_move_color(&mut move_store, &mut move_ui, -1), Ok(31));
        assert_eq!(move_ui.selected_color, Some(31));
        assert_eq!(move_ui.page, 0);

        let head32: Vec<&str> = refs.iter().take(32).copied().collect();
        let mut add_store = custom_store(&head32);
        let mut add_ui = PalettesUi::new(&add_store);
        assert_eq!(ui_add_color(&mut add_store, &mut add_ui, "#ffffff"), Ok(32));
        assert_eq!(add_ui.selected_color, Some(32));
        assert_eq!(add_ui.page, 1, "adding a colour jumps to its page");
        assert_eq!(ui_remove_color(&mut add_store, &mut add_ui), Ok(32));
        assert_eq!(add_store.palette_by_id("p1").unwrap().colors.len(), 32);
        assert_eq!(add_ui.selected_color, Some(31));
        assert_eq!(add_ui.page, 0);
    }

    #[test]
    fn single_hotkey_layout_has_no_second_row_and_compact_tabs_fit() {
        let client = UiRect::new(0, 0, CLIENT_W, CLIENT_H);
        assert_eq!(CLIENT_H, 700);
        assert_eq!(
            GENERAL_FOCUS_ORDER,
            [
                FOCUS_TAB_GENERAL,
                FOCUS_TAB_PALETTES,
                FOCUS_RECORDER,
                FOCUS_FORMAT_HEX,
                FOCUS_FORMAT_RGB,
                FOCUS_FORMAT_HSL,
                FOCUS_AUTOSTART,
                FOCUS_LANG_SYSTEM,
                FOCUS_LANG_ENGLISH,
                FOCUS_LANG_SPANISH,
                FOCUS_HISTORY_GRID,
                FOCUS_CLEAR_HISTORY,
                FOCUS_SHOW_TOUR,
            ]
        );
        assert_eq!(
            next_general_focus(FOCUS_RECORDER, false, 0),
            FOCUS_FORMAT_HEX
        );
        assert_eq!(
            next_general_focus(FOCUS_FORMAT_HEX, true, 0),
            FOCUS_RECORDER
        );
        let palettes_card = palettes_card_rect();
        let color_card = color_card_rect();
        assert_inside(palettes_card, client, "palettes card");
        assert_inside(color_card, client, "color card");
        assert!(palettes_card.bottom() + 8 <= color_card.top);
        assert!(color_card.bottom() < footer_line_rect().top);
        assert!(history_card_rect().bottom() < footer_line_rect().top);
        assert_eq!(color_page_count(64), 2);
        assert_eq!(COLOR_PAGE_SIZE, 32);
    }

    #[test]
    fn advisory_repeat_guard_and_disarm_timer_do_not_rearm_when_disarmed() {
        assert!(!key_press_is_repeat(0));
        assert!(!key_press_is_repeat(1 << 29));
        assert!(key_press_is_repeat(1 << 30));
        assert!(key_press_is_repeat(0x4000_0001));
        assert!(activation_blocked_by_repeat(true, true));
        assert!(!activation_blocked_by_repeat(true, false));
        assert!(!activation_blocked_by_repeat(false, true));

        let mut confirm = DestructiveConfirm::default();
        assert_eq!(
            disarm_timer_step(&mut confirm, 1_000),
            DisarmTimerAction::Stop,
            "a disarmed confirmation must not reinstall a timer"
        );
        assert_eq!(confirm.armed(), DestructiveKind::None);
        confirm.arm(DestructiveKind::ClearHistory, 1_000);
        assert_eq!(
            disarm_timer_step(&mut confirm, 1_500),
            DisarmTimerAction::Reschedule
        );
        assert!(confirm.is_armed(DestructiveKind::ClearHistory));
        assert_eq!(
            disarm_timer_step(&mut confirm, 5_000),
            DisarmTimerAction::DisarmAndStop
        );
        assert_eq!(confirm.armed(), DestructiveKind::None);
        assert_eq!(
            disarm_timer_step(&mut confirm, 6_000),
            DisarmTimerAction::Stop
        );
    }

    #[test]
    fn tour_layout_stays_inside_client_without_overlap_and_large_targets() {
        let client = UiRect::new(0, 0, CLIENT_W, CLIENT_H);
        let shell = window_shell_rect();
        let card = tour_card_rect();
        assert_inside(card, shell, "tour card inside shell");
        assert_inside(card, client, "tour card inside client");
        assert!(card.width >= 480 && card.height >= 560);

        let progress = tour_progress_rect();
        let illustration = tour_illustration_rect();
        let title = tour_title_rect();
        let body = tour_body_rect();
        let tips = tour_tips_rect();
        let line = tour_footer_line_rect();
        assert_inside(progress, card, "tour progress");
        assert_inside(illustration, card, "tour illustration");
        assert_inside(title, card, "tour title");
        assert_inside(body, card, "tour body");
        assert_inside(tips, card, "tour tips");
        assert_inside(line, card, "tour footer line");
        assert!(progress.bottom() <= illustration.top);
        assert!(illustration.bottom() <= title.top);
        assert!(title.bottom() <= body.top);
        assert!(body.bottom() <= tips.top);
        assert!(tips.bottom() <= line.top);

        for index in 0..TOUR_STEP_COUNT {
            let dot = tour_dot_rect(index);
            assert_inside(dot, card, "tour dot");
            assert!(dot.top >= progress.top && dot.bottom() <= progress.bottom());
            if index + 1 < TOUR_STEP_COUNT {
                assert!(dot.right() + 4 <= tour_dot_rect(index + 1).left);
            }
        }
        for index in 0..3 {
            let row = tour_tip_row_rect(index);
            let text = tour_tip_text_rect(index);
            assert_inside(row, tips, "tour tip row");
            assert_inside(text, tips, "tour tip text");
            assert!(text.left >= row.left && text.right() <= row.right());
            if index < 2 {
                assert!(row.bottom() + 2 <= tour_tip_row_rect(index + 1).top);
            }
        }

        let skip = tour_skip_rect();
        let back = tour_back_rect();
        let primary = tour_primary_rect();
        for (label, rect) in [
            ("tour skip", skip),
            ("tour back", back),
            ("tour primary", primary),
        ] {
            assert_inside(rect, card, label);
            assert!(rect.width >= 24 && rect.height >= 24, "{label} target");
            assert!(rect.top >= line.bottom());
        }
        assert!(skip.right() + 8 <= back.left);
        assert!(back.right() + 8 <= primary.left);

        let show = show_tour_rect();
        assert_inside(show, client, "show tour button");
        assert_inside(show, shell, "show tour inside shell");
        assert!(show.width >= 24 && show.height >= 24);
        assert!(history_card_rect().bottom() < show.top);
        assert!(show.bottom() < footer_line_rect().top);
        assert!(show.right() <= history_card_rect().right());
        assert_eq!(
            hit_test(show.left + 4, show.top + 4, 0),
            HitTarget::Control(FOCUS_SHOW_TOUR)
        );
    }

    #[test]
    fn tour_state_navigates_wraps_clamps_and_actions() {
        let mut state = TourState::new();
        assert_eq!(state.step, 0);
        assert_eq!(state.focus, TOUR_FOCUS_PRIMARY);
        assert_eq!(state.progress(), (1, TOUR_STEP_COUNT));
        assert!(!state.is_last());
        assert_eq!(TourState::clamp_step(99), TOUR_STEP_COUNT - 1);

        assert_eq!(tour_key_action(&mut state, TourKey::Left), TourAction::None);
        assert_eq!(state.step, 0, "Back clamps at the first step");
        assert_eq!(tour_key_action(&mut state, TourKey::Right), TourAction::Next);
        assert_eq!(state.step, 1);
        assert_eq!(tour_key_action(&mut state, TourKey::Up), TourAction::Previous);
        assert_eq!(state.step, 0);
        for _ in 0..TOUR_STEP_COUNT + 2 {
            let _ = tour_key_action(&mut state, TourKey::Right);
        }
        assert_eq!(state.step, TOUR_STEP_COUNT - 1);
        assert!(state.is_last());
        assert_eq!(state.progress(), (TOUR_STEP_COUNT, TOUR_STEP_COUNT));
        assert_eq!(tour_key_action(&mut state, TourKey::Right), TourAction::None);
        assert_eq!(state.step, TOUR_STEP_COUNT - 1, "Next clamps at the last step");
        assert_eq!(tour_key_action(&mut state, TourKey::Enter), TourAction::Finish);

        let mut keys = TourState::new();
        assert_eq!(tour_key_action(&mut keys, TourKey::Tab), TourAction::None);
        assert_eq!(keys.focus, TOUR_FOCUS_SKIP);
        assert_eq!(tour_key_action(&mut keys, TourKey::Enter), TourAction::Close);
        assert_eq!(tour_key_action(&mut keys, TourKey::Tab), TourAction::None);
        assert_eq!(keys.focus, TOUR_FOCUS_BACK);
        assert_eq!(tour_key_action(&mut keys, TourKey::Enter), TourAction::None);
        assert_eq!(tour_key_action(&mut keys, TourKey::BackTab), TourAction::None);
        assert_eq!(keys.focus, TOUR_FOCUS_SKIP);
        assert_eq!(tour_key_action(&mut keys, TourKey::Escape), TourAction::Close);
        let mut space = TourState::new();
        assert_eq!(tour_key_action(&mut space, TourKey::Space), TourAction::Next);
        assert_eq!(space.step, 1);

        let mut clicks = TourState::new();
        assert_eq!(
            tour_hit_test(tour_back_rect().left + 4, tour_back_rect().top + 4),
            TourHit::Back
        );
        assert_eq!(
            tour_hit_test(tour_primary_rect().left + 4, tour_primary_rect().top + 4),
            TourHit::Primary
        );
        assert_eq!(
            tour_hit_test(tour_skip_rect().left + 4, tour_skip_rect().top + 4),
            TourHit::Skip
        );
        assert_eq!(
            tour_hit_test(tour_card_rect().left + 8, tour_card_rect().top + 8),
            TourHit::None
        );
        assert_eq!(tour_hit_action(TourHit::None, &mut clicks), TourAction::None);
        assert_eq!(tour_hit_action(TourHit::Back, &mut clicks), TourAction::None);
        assert_eq!(clicks.focus, TOUR_FOCUS_BACK);
        assert_eq!(tour_hit_action(TourHit::Primary, &mut clicks), TourAction::Next);
        assert_eq!(clicks.step, 1);
        assert_eq!(clicks.focus, TOUR_FOCUS_PRIMARY);
        assert_eq!(tour_hit_action(TourHit::Skip, &mut clicks), TourAction::Close);
        assert_eq!(clicks.focus, TOUR_FOCUS_SKIP);
        clicks.step = TOUR_STEP_COUNT - 1;
        assert_eq!(tour_hit_action(TourHit::Primary, &mut clicks), TourAction::Finish);
    }

    #[test]
    fn tour_content_has_five_localized_steps_with_expected_behavior() {
        assert_eq!(TOUR_STEP_COUNT, 5);
        for step in 0..TOUR_STEP_COUNT {
            for lang in [Lang::En, Lang::Es] {
                let title = tour_step_title(lang, step);
                let body = tour_step_body(lang, step);
                let tips = tour_step_tips(lang, step);
                assert!(!title.is_empty(), "step {step} title");
                assert!(!body.is_empty(), "step {step} body");
                assert!(body.chars().count() <= 440, "step {step} body stays concise");
                for tip in tips {
                    assert!(!tip.is_empty(), "step {step} tip");
                    assert!(tip.chars().count() <= 90, "step {step} tip stays concise");
                }
            }
        }
        let combined = |step: usize| {
            let tips = tour_step_tips(Lang::En, step);
            format!(
                "{} {} {} {} {}",
                tour_step_title(Lang::En, step),
                tour_step_body(Lang::En, step),
                tips[0],
                tips[1],
                tips[2]
            )
        };
        let step1 = combined(0);
        for token in ["Ctrl+Alt+C", "loupe", "Esc", "right-click"] {
            assert!(step1.contains(token), "step 1 describes {token}");
        }
        let step2 = combined(1);
        for token in ["Alt", "48 px", "8×4", "Tab", "wheel", "1–9", "0"] {
            assert!(step2.contains(token), "step 2 describes {token}");
        }
        let step3 = combined(2);
        for token in [
            "Harmony",
            "reference",
            "Copy reference",
            "Add reference",
            "Add all",
            "scheme",
            "H",
            "A",
        ] {
            assert!(step3.contains(token), "step 3 describes {token}");
        }
        let step4 = combined(3);
        for token in [
            "hotkey",
            "HEX",
            "RGB",
            "HSL",
            "autostart",
            "language",
            "20-colour",
            "OKLCH",
            "HSV",
            "Add colour",
            "Apply",
            "Cancel",
        ] {
            assert!(step4.contains(token), "step 4 describes {token}");
        }
        let step5 = combined(4);
        for token in ["Show tour", "Settings", "tray"] {
            assert!(step5.contains(token), "step 5 describes {token}");
        }
        let es5 = format!(
            "{} {}",
            tour_step_body(Lang::Es, 4),
            tour_step_tips(Lang::Es, 4)[0]
        );
        assert!(es5.contains("Ver tour"));
        assert!(es5.contains("bandeja"));

        assert_eq!(tour_progress_text(Lang::En, 0), "Step 1 of 5");
        assert_eq!(tour_progress_text(Lang::Es, 4), "Paso 5 de 5");
        assert_eq!(tour_progress_text(Lang::En, 99), "Step 5 of 5");
        assert_eq!(tour_primary_label(Lang::En, 0), "Next");
        assert_eq!(tour_primary_label(Lang::En, 4), "Finish");
        assert_eq!(tour_primary_label(Lang::Es, 4), "Finalizar");
        assert_eq!(tour_skip_label(Lang::En, 0), "Skip");
        assert_eq!(tour_skip_label(Lang::En, 4), "Close");
        assert_eq!(tour_skip_label(Lang::Es, 4), "Cerrar");
        assert_eq!(tour_step_title_key(99), i18n::TOUR_STEP5_TITLE);
    }

    #[test]
    fn first_run_tour_decision_and_config_marking_preserve_other_fields() {
        assert!(tour_auto_show(false, false));
        assert!(!tour_auto_show(true, false));
        assert!(tour_auto_show(false, true));
        assert!(tour_auto_show(true, true));

        let mut config = crate::config::Config {
            default_format: ColorFormat::Hsl,
            hotkey: "Ctrl+Shift+H".to_string(),
            language: Some("es".to_string()),
            autostart: true,
            show_name: true,
            tour_seen: false,
        };
        assert!(mark_tour_seen(&mut config));
        assert!(config.tour_seen);
        assert_eq!(config.default_format, ColorFormat::Hsl);
        assert_eq!(config.hotkey, "Ctrl+Shift+H");
        assert_eq!(config.language.as_deref(), Some("es"));
        assert!(config.autostart);
        assert!(config.show_name);
        assert!(!mark_tour_seen(&mut config), "already seen is not rewritten");
        let text = crate::config::serialize_config(&config);
        assert!(text.contains("tour_seen = true"));
        assert_eq!(crate::config::parse_config(&text).expect("roundtrip"), config);
    }

    #[test]
    fn tour_repeat_entry_points_reset_to_step_one_and_controls_are_reachable() {
        assert_eq!(TourState::new().step, 0);
        assert_eq!(TourState::new().step, 0, "repeat always restarts at step 1");
        assert_eq!(
            control_action(HitTarget::Control(FOCUS_SHOW_TOUR)),
            ControlAction::ShowTour
        );
        assert!(general_focus_enabled(FOCUS_SHOW_TOUR, 0));
        let mut focus = FOCUS_CLEAR_HISTORY;
        focus = next_general_focus(focus, false, 0);
        assert_eq!(focus, FOCUS_SHOW_TOUR);
        assert_eq!(next_general_focus(focus, false, 0), FOCUS_TAB_GENERAL);
        assert_eq!(next_general_focus(FOCUS_TAB_GENERAL, true, 0), FOCUS_SHOW_TOUR);
    }

    #[test]
    fn tour_focus_order_is_the_single_focus_authority() {
        assert_eq!(TOUR_FOCUS_ORDER.len(), TOUR_FOCUS_COUNT);
        for control in [TOUR_FOCUS_BACK, TOUR_FOCUS_PRIMARY, TOUR_FOCUS_SKIP] {
            assert!(TOUR_FOCUS_ORDER.contains(&control));
        }
        let mut state = TourState::new();
        assert_eq!(state.focus, TOUR_FOCUS_ORDER[0]);
        for expected in TOUR_FOCUS_ORDER.iter().skip(1) {
            assert_eq!(tour_key_action(&mut state, TourKey::Tab), TourAction::None);
            assert_eq!(state.focus, *expected);
        }
        assert_eq!(tour_key_action(&mut state, TourKey::Tab), TourAction::None);
        assert_eq!(state.focus, TOUR_FOCUS_ORDER[0], "Tab wraps in order");
        assert_eq!(tour_key_action(&mut state, TourKey::BackTab), TourAction::None);
        assert_eq!(state.focus, TOUR_FOCUS_ORDER[TOUR_FOCUS_ORDER.len() - 1]);
        state.focus = usize::MAX;
        assert_eq!(tour_key_action(&mut state, TourKey::Tab), TourAction::None);
        assert_eq!(state.focus, TOUR_FOCUS_ORDER[1 % TOUR_FOCUS_ORDER.len()]);
    }

    #[test]
    fn tour_state_methods_drive_progress_labels_and_tips() {
        let first = TourState::at_step(0);
        assert_eq!(first.progress(), (1, TOUR_STEP_COUNT));
        assert_eq!(first.progress_text(Lang::En), tour_progress_text(Lang::En, 0));
        assert_eq!(first.primary_label(Lang::En), "Next");
        assert_eq!(first.skip_label(Lang::En), "Skip");
        assert_eq!(first.tips(Lang::En), tour_step_tips(Lang::En, 0));

        let last = TourState::at_step(TOUR_STEP_COUNT + 4);
        assert!(last.is_last());
        assert_eq!(last.progress(), (TOUR_STEP_COUNT, TOUR_STEP_COUNT));
        assert_eq!(last.progress_text(Lang::Es), tour_progress_text(Lang::Es, 99));
        assert_eq!(last.primary_label(Lang::Es), "Finalizar");
        assert_eq!(last.skip_label(Lang::Es), "Cerrar");
        assert_eq!(last.tips(Lang::Es), tour_step_tips(Lang::Es, 99));

        let mut state = TourState::new();
        while !state.is_last() {
            assert_eq!(tour_key_action(&mut state, TourKey::Right), TourAction::Next);
        }
        assert_eq!(tour_key_action(&mut state, TourKey::Enter), TourAction::Finish);
    }

    #[test]
    fn tour_open_decision_and_deferral_state_preserve_transient_edits() {
        assert!(tour_should_open(false, false, false));
        assert!(tour_should_open(true, true, false));
        assert!(!tour_should_open(true, false, true));
        assert!(!tour_should_open(false, true, true));
        assert!(!tour_should_open(false, false, true));

        let mut requests = TourRequestState::default();
        assert_eq!(
            requests.request(false, true, false),
            TourRequestOutcome::Defer
        );
        assert!(requests.pending, "picker edit keeps the request queued");
        assert!(!requests.settle(false, true, false));
        assert!(requests.pending, "edit still open keeps the tour queued");
        assert!(requests.settle(false, false, false), "closing picker opens queued tour");
        assert!(!requests.pending);
        assert!(!requests.settle(false, false, false), "queued tour consumed once");

        assert_eq!(
            requests.request(false, false, true),
            TourRequestOutcome::Defer
        );
        assert!(requests.pending, "palette name edit keeps the request queued");
        assert!(!requests.settle(false, false, true));
        assert!(requests.settle(false, false, false), "closing name edit opens queued tour");

        assert_eq!(
            requests.request(false, false, false),
            TourRequestOutcome::Start
        );
        assert!(!requests.pending, "Settings button repeat starts immediately");

        assert_eq!(
            requests.request(true, true, false),
            TourRequestOutcome::Ignore
        );
        assert!(!requests.pending, "already-open tour is not restarted");
        requests.pending = true;
        requests.clear();
        assert!(!requests.pending);
    }

    #[test]
    fn post_tour_enter_space_suppression_clears_on_keyup_or_focus_loss() {
        let mut suppression = TourKeySuppression::default();
        assert!(!suppression.is_suppressed(TOUR_SUPPRESS_KEY_RETURN));
        assert!(!suppression.is_suppressed(TOUR_SUPPRESS_KEY_SPACE));
        suppression.suppress(TOUR_SUPPRESS_KEY_RETURN);
        suppression.suppress(TOUR_SUPPRESS_KEY_SPACE);
        assert!(suppression.is_suppressed(TOUR_SUPPRESS_KEY_RETURN));
        assert!(suppression.is_suppressed(TOUR_SUPPRESS_KEY_SPACE));
        assert!(!suppression.is_suppressed(0x41), "other keys are unaffected");
        assert!(suppression.release(TOUR_SUPPRESS_KEY_RETURN));
        assert!(!suppression.release(TOUR_SUPPRESS_KEY_RETURN));
        assert!(!suppression.is_suppressed(TOUR_SUPPRESS_KEY_RETURN));
        assert!(suppression.is_suppressed(TOUR_SUPPRESS_KEY_SPACE));
        suppression.clear();
        assert!(!suppression.is_suppressed(TOUR_SUPPRESS_KEY_SPACE));
    }

    #[test]
    fn native_close_with_open_tour_marks_seen_once() {
        assert!(!native_close_marks_tour_seen(false));
        assert!(native_close_marks_tour_seen(true));
        let mut config = crate::config::Config {
            default_format: ColorFormat::Hex,
            hotkey: "Ctrl+Alt+C".to_string(),
            language: None,
            autostart: false,
            show_name: false,
            tour_seen: false,
        };
        assert!(native_close_marks_tour_seen(true));
        assert!(mark_tour_seen(&mut config));
        assert!(config.tour_seen);
        assert!(!tour_auto_show(config.tour_seen, false));
        assert!(!mark_tour_seen(&mut config));
    }
}

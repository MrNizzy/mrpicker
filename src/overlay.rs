//! Non-activating picking overlay: a static dimmed snapshot layer plus a
//! rounded magnifier loupe card that follows the cursor while temporary
//! low-level hooks are installed.

use crate::capture::{CaptureError, VirtualScreen};
use crate::color::Rgb;
use crate::color_engine::{HarmonyScheme, HarmonyToken, harmony_tokens};
use crate::i18n::{Lang, harmony_role_label, harmony_scheme_name};
use crate::look::contrast_text;
use std::fmt;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicIsize, Ordering};

pub const GRID_CELLS: i32 = 15;
pub const GRID_RADIUS: i32 = GRID_CELLS / 2;
pub const CELL_PX: i32 = 14;
pub const CELL_GAP: i32 = 1;
pub const CELL_PITCH: i32 = CELL_PX + CELL_GAP;
pub const GRID_PX: i32 = GRID_CELLS * CELL_PX + (GRID_CELLS - 1) * CELL_GAP;
pub const PANEL_PAD: i32 = 18;
pub const GRID_LEFT: i32 = PANEL_PAD;
pub const GRID_TOP: i32 = PANEL_PAD;
pub const CARD_W: i32 = PANEL_PAD * 2 + GRID_PX;
pub const SWATCH_SIZE: i32 = 44;
pub const SWATCH_LEFT: i32 = PANEL_PAD;
pub const SWATCH_GAP: i32 = 10;
pub const SWATCH_RADIUS: i32 = 10;
pub const INFO_TOP: i32 = GRID_TOP + GRID_PX + 12;
pub const SWATCH_TOP: i32 = INFO_TOP;
pub const TEXT_LEFT: i32 = SWATCH_LEFT + SWATCH_SIZE + SWATCH_GAP;
pub const HINT_TOP: i32 = INFO_TOP + SWATCH_SIZE + 10;
pub const HINT_HEIGHT: i32 = 14;
pub const DIVIDER_TOP: i32 = HINT_TOP - 5;
pub const BADGE_W: i32 = 96;
pub const BADGE_H: i32 = 20;
pub const CARD_H: i32 = HINT_TOP + HINT_HEIGHT + 14;
pub const CARD_RADIUS: i32 = 14;
pub const SHADOW_MARGIN: i32 = 10;
pub const SHADOW_OFFSET_Y: i32 = 2;
pub const SHADOW_SPREAD: i32 = 8;
pub const CARD_LEFT: i32 = SHADOW_MARGIN;
pub const CARD_TOP: i32 = SHADOW_MARGIN;
pub const PANEL_W: i32 = CARD_W + SHADOW_MARGIN * 2;
pub const PANEL_H: i32 = CARD_H + SHADOW_MARGIN * 2;
pub const LOUPE_GAP: i32 = 12;
pub const DIM_PERCENT: u32 = 50;
pub const FRAME_INTERVAL_MS: u32 = 16;
pub const TIMER_ID: usize = 1;
/// How long the Copied / pick result confirmation stays visible before the
/// overlay closes.
pub const CONFIRMATION_MS: u32 = 1200;
pub const CONFIRM_TIMER_ID: usize = 2;
/// Timer that clears the transient palette-copy toast.
pub const PALETTE_TOAST_TIMER_ID: usize = 3;
pub const PALETTE_TOAST_MS: u32 = 1200;
pub const VK_TAB_CODE: u32 = 0x09;
pub const VK_ENTER_CODE: u32 = 0x0D;
pub const VK_SPACE_CODE: u32 = 0x20;
pub const VK_ESCAPE_CODE: u32 = 0x1B;
pub const VK_LEFT_CODE: u32 = 0x25;
pub const VK_UP_CODE: u32 = 0x26;
pub const VK_RIGHT_CODE: u32 = 0x27;
pub const VK_DOWN_CODE: u32 = 0x28;

// Unified stationary palette panel: 8 columns x 4 rows per page (32 swatches,
// two pages for the 64-colour palette cap).
pub const PANEL_COLUMNS: usize = 8;
pub const PANEL_MAX_ROWS: usize = 4;
pub const PANEL_PAGE_SIZE: usize = PANEL_COLUMNS * PANEL_MAX_ROWS;
pub const PANEL_MAX_SWATCHES: usize = crate::palettes::MAX_COLORS;
pub const PANEL_TILE_PX: i32 = 28;
pub const PANEL_TILE_GAP: i32 = 6;
pub const PANEL_TILE_PITCH: i32 = PANEL_TILE_PX + PANEL_TILE_GAP;
pub const PANEL_PAD_X: i32 = 18;
pub const PANEL_GRID_W: i32 =
    PANEL_COLUMNS as i32 * PANEL_TILE_PX + (PANEL_COLUMNS as i32 - 1) * PANEL_TILE_GAP;
pub const PANEL_CARD_W: i32 = PANEL_GRID_W + PANEL_PAD_X * 2;
pub const PANEL_PAD_TOP: i32 = 10;
pub const PANEL_TITLE_H: i32 = 16;
pub const PANEL_TITLE_GAP: i32 = 6;
pub const PANEL_GRID_TOP: i32 = PANEL_PAD_TOP + PANEL_TITLE_H + PANEL_TITLE_GAP;
pub const PANEL_EMPTY_H: i32 = 22;
pub const PANEL_STATUS_GAP: i32 = 8;
pub const PANEL_STATUS_H: i32 = 18;
pub const PANEL_HINT_GAP: i32 = 2;
pub const PANEL_HINT_H: i32 = 14;
pub const PANEL_PAD_BOTTOM: i32 = 10;
pub const PANEL_CARD_RADIUS: i32 = 14;
pub const PANEL_SHADOW_MARGIN: i32 = 10;
pub const PANEL_DOCK_GAP: i32 = 24;
pub const PANEL_TILE_RADIUS: i32 = 6;
pub const PANEL_PAGE_INDICATOR_W: i32 = 64;
pub const PANEL_PAGE_GAP: i32 = 6;

// Harmony card: a larger stationary bottom panel replacing the palette panel
// while Harmony mode is active. Fixed size for every scheme so the dock and
// loupe reservation never jump when the scheme changes.
pub const HARMONY_CARD_W: i32 = 452;
pub const HARMONY_PAD_X: i32 = 18;
pub const HARMONY_PAD_TOP: i32 = 10;
pub const HARMONY_HEADER_H: i32 = 16;
pub const HARMONY_STRIP_GAP: i32 = 6;
pub const HARMONY_STRIP_H: i32 = 8;
pub const HARMONY_STRIP_GAP_X: i32 = 4;
pub const HARMONY_STRIP_WIDTH: i32 = HARMONY_CARD_W - HARMONY_PAD_X * 2;
pub const HARMONY_STRIP_SEGMENT_W: i32 =
    (HARMONY_STRIP_WIDTH - (HarmonyScheme::ALL.len() as i32 - 1) * HARMONY_STRIP_GAP_X)
        / HarmonyScheme::ALL.len() as i32;
pub const HARMONY_CONTENT_GAP: i32 = 10;
pub const HARMONY_CONTENT_TOP: i32 =
    HARMONY_PAD_TOP + HARMONY_HEADER_H + HARMONY_STRIP_GAP + HARMONY_STRIP_H + HARMONY_CONTENT_GAP;
pub const HARMONY_CONTENT_H: i32 = 236;
pub const HARMONY_MODULE_GAP: i32 = 8;
pub const HARMONY_DETAILS_H: i32 = 18;
pub const HARMONY_TOAST_GAP: i32 = 6;
pub const HARMONY_TOAST_H: i32 = 18;
pub const HARMONY_HINT_GAP: i32 = 4;
pub const HARMONY_HINT_H: i32 = 14;
pub const HARMONY_PAD_BOTTOM: i32 = 10;
pub const HARMONY_DETAILS_TOP: i32 =
    HARMONY_CONTENT_TOP + HARMONY_CONTENT_H + HARMONY_MODULE_GAP;
pub const HARMONY_TOAST_TOP: i32 =
    HARMONY_DETAILS_TOP + HARMONY_DETAILS_H + HARMONY_TOAST_GAP;
pub const HARMONY_HINT_TOP: i32 =
    HARMONY_TOAST_TOP + HARMONY_TOAST_H + HARMONY_HINT_GAP;
pub const HARMONY_CARD_H: i32 = HARMONY_HINT_TOP + HARMONY_HINT_H + HARMONY_PAD_BOTTOM;
pub const HARMONY_CARD_RADIUS: i32 = 14;
pub const HARMONY_SHADOW_MARGIN: i32 = 10;
pub const HARMONY_DOCK_GAP: i32 = 24;
pub const HARMONY_BASE_SIZE: i32 = 64;
pub const HARMONY_RING_TOKEN_SIZE: i32 = 36;
pub const HARMONY_RING_RADIUS: i32 = 88;
pub const HARMONY_TILE_SIZE: i32 = 56;
pub const HARMONY_TILE_GAP: i32 = 10;
pub const HARMONY_TILE_LABEL_H: i32 = 28;
pub const HARMONY_NEUTRAL_ROW_GAP: i32 = 14;
pub const HARMONY_CONTRAST_TILE_W: i32 = 116;
pub const HARMONY_CONTRAST_TILE_H: i32 = 64;
pub const HARMONY_CONTRAST_GAP_X: i32 = 16;
pub const HARMONY_CONTRAST_GAP_Y: i32 = 12;
pub const HARMONY_CONTRAST_LABEL_H: i32 = 28;
pub const HARMONY_SURFACE_W: i32 = HARMONY_CARD_W + HARMONY_SHADOW_MARGIN * 2;
pub const HARMONY_SURFACE_H: i32 = HARMONY_CARD_H + HARMONY_SHADOW_MARGIN * 2;

const _: () = {
    assert!(GRID_LEFT >= 0 && GRID_TOP >= 0);
    assert!(GRID_LEFT + GRID_PX == CARD_W - PANEL_PAD);
    assert!(TEXT_LEFT > SWATCH_LEFT + SWATCH_SIZE);
    assert!(SWATCH_TOP > GRID_TOP + GRID_PX);
    assert!(HINT_TOP > SWATCH_TOP + SWATCH_SIZE);
    assert!(CARD_H == HINT_TOP + HINT_HEIGHT + 14);
    assert!(PANEL_W == CARD_W + SHADOW_MARGIN * 2);
    assert!(PANEL_H == CARD_H + SHADOW_MARGIN * 2);
    assert!(CELL_PITCH == CELL_PX + CELL_GAP);
    assert!(PANEL_COLUMNS == 8 && PANEL_MAX_ROWS == 4);
    assert!(PANEL_PAGE_SIZE == 32);
    assert!(PANEL_MAX_SWATCHES == 64);
    assert!(PANEL_MAX_SWATCHES == PANEL_PAGE_SIZE * 2);
    assert!(PANEL_TILE_PX >= 26 && PANEL_TILE_PX <= 30);
    assert!(PANEL_TILE_PITCH == PANEL_TILE_PX + PANEL_TILE_GAP);
    assert!(PANEL_GRID_W == 266);
    assert!(PANEL_CARD_W == 302);
    assert!(PANEL_GRID_TOP == 32);
    assert!(PALETTE_TOAST_MS >= 900 && PALETTE_TOAST_MS <= 1500);
    assert!(HARMONY_STRIP_SEGMENT_W > 0);
    assert!(HARMONY_STRIP_WIDTH == HARMONY_STRIP_SEGMENT_W * 10 + HARMONY_STRIP_GAP_X * 9);
    assert!(HARMONY_BASE_SIZE >= 28 && HARMONY_RING_TOKEN_SIZE >= 28);
    assert!(HARMONY_TILE_SIZE >= 28 && HARMONY_CONTRAST_TILE_W >= 28);
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickOutcome {
    Picked(Rgb),
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyStatus {
    Copied,
    CopyFailed,
}

/// Active palette snapshot used by the unified overlay panel.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ActivePaletteView {
    pub name: String,
    pub colors: Vec<Rgb>,
    pub can_cycle: bool,
}

impl ActivePaletteView {
    pub fn page_count(&self) -> usize {
        palette_panel_page_count(self.colors.len())
    }

    pub fn color_count(&self) -> usize {
        self.colors.len().min(PANEL_MAX_SWATCHES)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ConfirmState {
    pub active: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveOutcome {
    Added,
    AlreadyPresent,
    Full,
    Failed,
    NoPalette,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PalettePanelHit {
    Swatch(usize),
    Empty,
    Outside,
}

impl ConfirmState {
    pub fn begin(&mut self) {
        self.active = true;
    }

    pub fn end(&mut self) {
        *self = Self::default();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverlayPalette {
    pub card_bg: Rgb,
    pub card_border: Rgb,
    pub grid_separator: Rgb,
    pub divider: Rgb,
    pub text: Rgb,
    pub muted_text: Rgb,
    pub accent: Rgb,
    pub accent_text: Rgb,
    pub error: Rgb,
    pub error_text: Rgb,
}

/// Overlay style derived from the resolved look accent and UI language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverlayStyle {
    pub lang: Lang,
    pub palette: OverlayPalette,
}

/// Blends two colours linearly (`t = 0` returns `a`, `t = 1` returns `b`).
pub fn mix_color(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    let channel = |from: u8, to: u8| {
        (f32::from(from) + (f32::from(to) - f32::from(from)) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Rgb::new(
        channel(a.r, b.r),
        channel(a.g, b.g),
        channel(a.b, b.b),
    )
}

/// Dark card palette with the look accent; falls back to the blue accent.
pub fn overlay_palette(accent: Option<Rgb>) -> OverlayPalette {
    let accent = accent.unwrap_or(Rgb::new(76, 194, 255));
    let card_bg = Rgb::new(24, 25, 29);
    let error = Rgb::new(255, 107, 107);
    OverlayPalette {
        card_bg,
        card_border: mix_color(accent, card_bg, 0.55),
        grid_separator: Rgb::new(44, 46, 53),
        divider: Rgb::new(48, 50, 58),
        text: Rgb::new(246, 247, 250),
        muted_text: Rgb::new(154, 158, 170),
        accent,
        accent_text: contrast_text(accent),
        error,
        error_text: contrast_text(error),
    }
}

pub fn overlay_style(accent: Option<&str>, lang: Lang) -> OverlayStyle {
    let accent = accent.and_then(crate::color::parse_hex);
    OverlayStyle {
        lang,
        palette: overlay_palette(accent),
    }
}

/// Resolves the look accent and language for the overlay from the same sources
/// as the rest of the app without changing public call signatures.
pub fn resolve_current_style() -> OverlayStyle {
    let parsed = crate::args::parse_env();
    let resolved = crate::look::resolve_from_env(&parsed);
    let config = crate::config::load();
    let lang = crate::i18n::resolve_lang(
        config.language.as_deref(),
        resolved.language.as_deref(),
        crate::look::windows_display_language().as_deref(),
    );
    overlay_style(resolved.accent.as_deref(), lang)
}

#[derive(Debug)]
pub enum OverlayError {
    Capture(CaptureError),
    CaptureWorker,
    InvalidBounds,
    Stage { stage: &'static str, code: u32 },
}

impl fmt::Display for OverlayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OverlayError::Capture(error) => write!(f, "capture failed: {error}"),
            OverlayError::CaptureWorker => f.write_str("capture worker thread panicked"),
            OverlayError::InvalidBounds => f.write_str("virtual desktop has no usable bounds"),
            OverlayError::Stage { stage, code } => {
                write!(f, "overlay {stage} failed (error {code})")
            }
        }
    }
}

impl std::error::Error for OverlayError {}

impl From<CaptureError> for OverlayError {
    fn from(error: CaptureError) -> Self {
        OverlayError::Capture(error)
    }
}

fn stage(name: &'static str, code: u32) -> OverlayError {
    OverlayError::Stage {
        stage: name,
        code,
    }
}

/// Screen-space rectangle in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    pub fn new(left: i32, top: i32, width: i32, height: i32) -> Option<Self> {
        if width > 0 && height > 0 {
            Some(Self {
                left,
                top,
                width,
                height,
            })
        } else {
            None
        }
    }

    pub fn from_virtual(screen: VirtualScreen) -> Option<Self> {
        Self::new(screen.x, screen.y, screen.width, screen.height)
    }

    pub fn right(&self) -> i32 {
        self.left.saturating_add(self.width)
    }

    pub fn bottom(&self) -> i32 {
        self.top.saturating_add(self.height)
    }

    pub fn offset(&self, dx: i32, dy: i32) -> Self {
        Self {
            left: self.left.saturating_add(dx),
            top: self.top.saturating_add(dy),
            width: self.width,
            height: self.height,
        }
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right() && y >= self.top && y < self.bottom()
    }

    pub fn inflate(&self, margin: i32) -> Self {
        let margin = margin.max(0);
        Self {
            left: self.left.saturating_sub(margin),
            top: self.top.saturating_sub(margin),
            width: self.width.saturating_add(margin.saturating_mul(2)),
            height: self.height.saturating_add(margin.saturating_mul(2)),
        }
    }
}

/// Card-local rectangle of grid cell `(grid_x, grid_y)`.
pub fn cell_rect(grid_x: i32, grid_y: i32) -> Rect {
    Rect {
        left: GRID_LEFT + grid_x * CELL_PITCH,
        top: GRID_TOP + grid_y * CELL_PITCH,
        width: CELL_PX,
        height: CELL_PX,
    }
}

/// Card-local rectangle of the swatch in the info bar.
pub fn swatch_rect() -> Rect {
    Rect {
        left: SWATCH_LEFT,
        top: SWATCH_TOP,
        width: SWATCH_SIZE,
        height: SWATCH_SIZE,
    }
}

/// Card-local rectangle of the Copied / Copy failed badge on the hint row.
pub fn status_badge_rect() -> Rect {
    Rect {
        left: PANEL_PAD,
        top: HINT_TOP - 4,
        width: BADGE_W,
        height: BADGE_H,
    }
}

/// Mouse-wheel mapping: wheel up = previous palette, wheel down = next.
pub fn cycle_direction_for_wheel(delta: i16) -> Option<i8> {
    if delta > 0 {
        Some(-1)
    } else if delta < 0 {
        Some(1)
    } else {
        None
    }
}

/// Extracts the signed wheel delta from `MSLLHOOKSTRUCT::mouseData`.
pub fn wheel_delta_from_mouse_data(mouse_data: u32) -> i16 {
    (mouse_data >> 16) as u16 as i16
}

pub fn palette_cycling_enabled(palette_count: usize) -> bool {
    palette_count >= 2
}

pub fn palette_panel_page_count(color_count: usize) -> usize {
    let count = color_count.min(PANEL_MAX_SWATCHES);
    count.div_ceil(PANEL_PAGE_SIZE).max(1)
}

pub fn palette_panel_page_for_index(index: usize) -> usize {
    index.min(PANEL_MAX_SWATCHES.saturating_sub(1)) / PANEL_PAGE_SIZE
}

pub fn palette_panel_rows(color_count: usize) -> i32 {
    let count = color_count.min(PANEL_MAX_SWATCHES);
    (count.div_ceil(PANEL_COLUMNS) as i32).min(PANEL_MAX_ROWS as i32)
}

pub fn palette_panel_grid_height(color_count: usize) -> i32 {
    let rows = palette_panel_rows(color_count);
    if rows == 0 {
        PANEL_EMPTY_H
    } else {
        rows * PANEL_TILE_PX + (rows - 1) * PANEL_TILE_GAP
    }
}

pub fn palette_panel_status_top(color_count: usize) -> i32 {
    PANEL_GRID_TOP + palette_panel_grid_height(color_count) + PANEL_STATUS_GAP
}

pub fn palette_panel_hint_top(color_count: usize) -> i32 {
    palette_panel_status_top(color_count) + PANEL_STATUS_H + PANEL_HINT_GAP
}

pub fn palette_panel_card_height(color_count: usize) -> i32 {
    palette_panel_hint_top(color_count) + PANEL_HINT_H + PANEL_PAD_BOTTOM
}

pub fn palette_panel_card_size(color_count: usize) -> (i32, i32) {
    (PANEL_CARD_W, palette_panel_card_height(color_count))
}

pub fn palette_panel_surface_size(color_count: usize) -> (i32, i32) {
    let (width, height) = palette_panel_card_size(color_count);
    (
        width + PANEL_SHADOW_MARGIN * 2,
        height + PANEL_SHADOW_MARGIN * 2,
    )
}

/// Card-local header title rectangle; reserves room for the page indicator
/// when the palette needs more than one page.
pub fn palette_panel_title_rect(color_count: usize) -> Rect {
    let page_space = if palette_panel_page_count(color_count) > 1 {
        PANEL_PAGE_INDICATOR_W + PANEL_PAGE_GAP
    } else {
        0
    };
    Rect {
        left: PANEL_PAD_X,
        top: PANEL_PAD_TOP,
        width: (PANEL_CARD_W - PANEL_PAD_X * 2 - page_space).max(0),
        height: PANEL_TITLE_H,
    }
}

/// Card-local page indicator rectangle (`Page x/y`), only when >1 page.
pub fn palette_panel_page_rect(color_count: usize) -> Option<Rect> {
    (palette_panel_page_count(color_count) > 1).then_some(Rect {
        left: PANEL_CARD_W - PANEL_PAD_X - PANEL_PAGE_INDICATOR_W,
        top: PANEL_PAD_TOP,
        width: PANEL_PAGE_INDICATOR_W,
        height: PANEL_TITLE_H,
    })
}

pub fn palette_panel_empty_rect() -> Rect {
    Rect {
        left: PANEL_PAD_X,
        top: PANEL_GRID_TOP,
        width: PANEL_CARD_W - PANEL_PAD_X * 2,
        height: PANEL_EMPTY_H,
    }
}

pub fn palette_panel_status_rect(color_count: usize) -> Rect {
    Rect {
        left: PANEL_PAD_X,
        top: palette_panel_status_top(color_count),
        width: PANEL_CARD_W - PANEL_PAD_X * 2,
        height: PANEL_STATUS_H,
    }
}

pub fn palette_panel_hint_rect(color_count: usize) -> Rect {
    Rect {
        left: PANEL_PAD_X,
        top: palette_panel_hint_top(color_count),
        width: PANEL_CARD_W - PANEL_PAD_X * 2,
        height: PANEL_HINT_H,
    }
}

/// Card-local rectangle of global swatch `index` in the 8-column, 4-row page.
pub fn palette_panel_tile_rect(color_count: usize, index: usize) -> Option<Rect> {
    let count = color_count.min(PANEL_MAX_SWATCHES);
    if index >= count {
        return None;
    }
    let slot = index % PANEL_PAGE_SIZE;
    let col = (slot % PANEL_COLUMNS) as i32;
    let row = (slot / PANEL_COLUMNS) as i32;
    Some(Rect {
        left: PANEL_PAD_X + col * PANEL_TILE_PITCH,
        top: PANEL_GRID_TOP + row * PANEL_TILE_PITCH,
        width: PANEL_TILE_PX,
        height: PANEL_TILE_PX,
    })
}

fn panel_surface_y(work: Rect, color_count: usize) -> i32 {
    let surface_h = palette_panel_surface_size(color_count).1;
    let card_top = work
        .bottom()
        .saturating_sub(PANEL_DOCK_GAP)
        .saturating_sub(palette_panel_card_height(color_count));
    let max_y = work.bottom().saturating_sub(surface_h).max(work.top);
    (card_top - PANEL_SHADOW_MARGIN).clamp(work.top, max_y)
}

/// Top-left screen position of the stationary panel surface, fixed at the
/// bottom-centre of the work area of the monitor under the cursor at open.
pub fn palette_panel_surface_position(work: Rect, color_count: usize) -> (i32, i32) {
    let (surface_w, _) = palette_panel_surface_size(color_count);
    let card_left = work.left + (work.width - PANEL_CARD_W) / 2;
    let max_x = work.right().saturating_sub(surface_w).max(work.left);
    let x = (card_left - PANEL_SHADOW_MARGIN).clamp(work.left, max_x);
    (x, panel_surface_y(work, color_count))
}

/// Screen-space card rectangle (excluding the transparent shadow margin).
pub fn palette_panel_card_screen_rect(position: (i32, i32), color_count: usize) -> Rect {
    Rect {
        left: position.0.saturating_add(PANEL_SHADOW_MARGIN),
        top: position.1.saturating_add(PANEL_SHADOW_MARGIN),
        width: PANEL_CARD_W,
        height: palette_panel_card_height(color_count),
    }
}

/// Screen-space rectangle of global swatch `index`.
pub fn palette_panel_tile_screen_rect(
    position: (i32, i32),
    color_count: usize,
    index: usize,
) -> Option<Rect> {
    let tile = palette_panel_tile_rect(color_count, index)?;
    Some(Rect {
        left: position.0.saturating_add(PANEL_SHADOW_MARGIN + tile.left),
        top: position.1.saturating_add(PANEL_SHADOW_MARGIN + tile.top),
        width: tile.width,
        height: tile.height,
    })
}

/// Returns the global swatch index under `point` on the visible `page`, if any.
pub fn palette_panel_swatch_at(
    point: (i32, i32),
    position: (i32, i32),
    color_count: usize,
    page: usize,
) -> Option<usize> {
    let count = color_count.min(PANEL_MAX_SWATCHES);
    let start = page.saturating_mul(PANEL_PAGE_SIZE);
    if start >= count {
        return None;
    }
    let end = (start + PANEL_PAGE_SIZE).min(count);
    (start..end).find(|&index| {
        palette_panel_tile_screen_rect(position, count, index)
            .map(|rect| rect.contains(point.0, point.1))
            .unwrap_or(false)
    })
}

/// Resolves a left click against the panel: swatch hit (global index), empty
/// card area (consumed, no screen sample) or outside.
pub fn palette_panel_hit_test(
    point: (i32, i32),
    position: (i32, i32),
    color_count: usize,
    page: usize,
) -> PalettePanelHit {
    let count = color_count.min(PANEL_MAX_SWATCHES);
    if let Some(index) = palette_panel_swatch_at(point, position, count, page) {
        return PalettePanelHit::Swatch(index);
    }
    let card = palette_panel_card_screen_rect(position, count);
    if card.contains(point.0, point.1) {
        PalettePanelHit::Empty
    } else {
        PalettePanelHit::Outside
    }
}

/// Reserved bottom band of the stationary palette panel so the loupe never
/// overlaps it. `edge` is the panel surface top.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PanelReservation {
    pub edge: i32,
}

pub fn palette_panel_reservation(work_area: Rect, color_count: usize) -> PanelReservation {
    let (_, y) = palette_panel_surface_position(work_area, color_count);
    PanelReservation { edge: y }
}

/// Loupe clamp that always reserves the stationary panel's bottom band when
/// there is enough room; otherwise falls back to the regular clamp.
pub fn clamp_loupe_position_avoiding_panel(
    cursor: (i32, i32),
    loupe_size: (i32, i32),
    bounds: Rect,
    gap: i32,
    reservation: Option<PanelReservation>,
) -> (i32, i32) {
    if let Some(reservation) = reservation {
        let limit_bottom = reservation.edge.saturating_sub(gap);
        if limit_bottom.saturating_sub(bounds.top) >= loupe_size.1 {
            let reduced = Rect {
                left: bounds.left,
                top: bounds.top,
                width: bounds.width,
                height: limit_bottom - bounds.top,
            };
            return clamp_loupe_position(cursor, loupe_size, reduced, gap);
        }
    }
    clamp_loupe_position(cursor, loupe_size, bounds, gap)
}

/// Keyboard mapping: top-row digits `1`–`9` target swatches #1–#9 and `0`
/// targets swatch #10 (numpad digits behave the same).
pub fn digit_swatch_index(vk: u32) -> Option<usize> {
    match vk {
        0x31..=0x39 => Some((vk - 0x31) as usize),
        0x30 => Some(9),
        0x61..=0x69 => Some((vk - 0x61) as usize),
        0x60 => Some(9),
        _ => None,
    }
}

/// Colour of the swatch at global `index` in the view, if it exists.
pub fn palette_swatch_color(view: &ActivePaletteView, index: usize) -> Option<Rgb> {
    view.colors.get(index).copied()
}

/// Swatch colour targeted by a digit key, if that index exists in the view.
pub fn digit_swatch_color(view: &ActivePaletteView, vk: u32) -> Option<Rgb> {
    let index = digit_swatch_index(vk)?;
    palette_swatch_color(view, index)
}

/// Hover/pressed state of the palette-panel swatches. Hover is cleared when the
/// pointer leaves a swatch, on click and when the palette switches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PalettePanelHover {
    pub hovered: Option<usize>,
    pub pressed: Option<usize>,
}

impl PalettePanelHover {
    pub fn update_hover(
        &mut self,
        point: (i32, i32),
        position: (i32, i32),
        color_count: usize,
        page: usize,
    ) -> bool {
        let next = if palette_panel_hit_test(point, position, color_count, page)
            == PalettePanelHit::Empty
        {
            None
        } else {
            palette_panel_swatch_at(point, position, color_count, page)
        };
        let mut changed = next != self.hovered;
        self.hovered = next;
        if self.pressed.is_some() && self.pressed != next {
            self.pressed = None;
            changed = true;
        }
        changed
    }

    pub fn clear_hover(&mut self) -> bool {
        let changed = self.hovered.is_some();
        self.hovered = None;
        changed
    }

    pub fn clear_pressed(&mut self) -> bool {
        let changed = self.pressed.is_some();
        self.pressed = None;
        changed
    }

    pub fn on_pointer_leave(&mut self) -> bool {
        let changed = self.hovered.is_some() || self.pressed.is_some();
        self.hovered = None;
        self.pressed = None;
        changed
    }

    pub fn on_click_swatch(&mut self, index: usize) -> bool {
        let changed = self.hovered.is_some() || self.pressed != Some(index);
        self.hovered = None;
        self.pressed = Some(index);
        changed
    }

    pub fn reset(&mut self) -> bool {
        let changed = *self != Self::default();
        *self = Self::default();
        changed
    }
}

/// Hovered swatch colour formatted as `#rrggbb`.
pub fn palette_panel_hover_hex(
    view: &ActivePaletteView,
    hovered: Option<usize>,
) -> Option<String> {
    hovered
        .and_then(|index| view.colors.get(index))
        .map(|color| color.to_hex())
}

/// Header text: target palette (`Saving to: <name>`), plus the hovered swatch
/// HEX when applicable.
pub fn palette_panel_title_text(
    lang: Lang,
    palette_name: &str,
    hover_hex: Option<&str>,
) -> String {
    match hover_hex {
        Some(hex) => crate::i18n::tr_fmt2(
            lang,
            crate::i18n::OVERLAY_PALETTE_TARGET_COLOR_FORMAT,
            palette_name,
            hex,
        ),
        None => crate::i18n::tr_fmt(
            lang,
            crate::i18n::OVERLAY_PALETTE_TARGET_FORMAT,
            palette_name,
        ),
    }
}

/// Combined hover label for a view + hover state.
pub fn palette_panel_hover_label(
    view: &ActivePaletteView,
    hover: &PalettePanelHover,
    lang: Lang,
) -> String {
    let hover_hex = palette_panel_hover_hex(view, hover.hovered);
    palette_panel_title_text(lang, &view.name, hover_hex.as_deref())
}

/// Header page indicator (`Page x/y`) when the palette spans more than one page.
pub fn palette_panel_page_text(lang: Lang, page: usize, page_count: usize) -> Option<String> {
    (page_count > 1).then(|| {
        crate::i18n::tr_fmt2(
            lang,
            crate::i18n::PALETTES_PAGE_FORMAT,
            &(page + 1).to_string(),
            &page_count.to_string(),
        )
    })
}

/// Visual feedback for a palette-panel swatch while hovered or pressed.
pub fn palette_panel_swatch_fill(color: Rgb, hovered: bool, pressed: bool) -> Rgb {
    if pressed {
        mix_color(color, Rgb::new(255, 255, 255), 0.25)
    } else if hovered {
        mix_color(color, Rgb::new(255, 255, 255), 0.12)
    } else {
        color
    }
}

/// Accent outline drawn around a hovered or pressed swatch.
pub fn palette_panel_swatch_ring(
    accent: Rgb,
    is_hovered: bool,
    is_pressed: bool,
) -> Option<(Rgb, i32)> {
    if is_pressed {
        Some((accent, 3))
    } else if is_hovered {
        Some((accent, 2))
    } else {
        None
    }
}

/// Selection ring colours: accent outline plus a contrasting inner outline.
pub fn palette_panel_selection_ring(accent: Rgb, tile_color: Rgb) -> (Rgb, Rgb) {
    (accent, crate::look::contrast_text(tile_color))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionMove {
    Left,
    Right,
    Up,
    Down,
}

fn panel_row_len(color_count: usize, row: usize) -> usize {
    let start = row.saturating_mul(PANEL_COLUMNS);
    color_count
        .min(PANEL_MAX_SWATCHES)
        .saturating_sub(start)
        .min(PANEL_COLUMNS)
}

/// Moves the grid selection across all colours in the 8-column grid. Left and
/// Right wrap linearly; Up and Down move one row (±8), preserving the column
/// or clamping it to the last valid row. Page changes follow the selection.
pub fn move_palette_selection(
    current: Option<usize>,
    movement: SelectionMove,
    color_count: usize,
) -> Option<usize> {
    let count = color_count.min(PANEL_MAX_SWATCHES);
    if count == 0 {
        return None;
    }
    let Some(current) = current.filter(|&index| index < count) else {
        return Some(0);
    };
    let last = count - 1;
    let row = current / PANEL_COLUMNS;
    let col = current % PANEL_COLUMNS;
    let last_row = last / PANEL_COLUMNS;
    Some(match movement {
        SelectionMove::Left => {
            if current == 0 {
                last
            } else {
                current - 1
            }
        }
        SelectionMove::Right => {
            if current == last {
                0
            } else {
                current + 1
            }
        }
        SelectionMove::Up => {
            if row == 0 {
                current
            } else {
                let target_row = row - 1;
                let row_len = panel_row_len(count, target_row);
                target_row * PANEL_COLUMNS + col.min(row_len.saturating_sub(1))
            }
        }
        SelectionMove::Down => {
            if row >= last_row {
                current
            } else {
                let target_row = row + 1;
                let row_len = panel_row_len(count, target_row);
                target_row * PANEL_COLUMNS + col.min(row_len.saturating_sub(1))
            }
        }
    })
}

/// Which panel the single-hotkey overlay currently shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OverlayMode {
    #[default]
    Picker,
    Harmony,
}

/// Keyboard action while the pick overlay is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayKey {
    Close,
    Back,
    ToggleHarmony,
    CyclePalette(i8),
    CycleScheme(i8),
    MoveSelection(SelectionMove),
    CopySelected,
    CopyIndex(usize),
    AppendToPalette,
    /// Global pick hotkey / right click: always closes the whole overlay.
    GlobalCancel,
}

/// High-level command after resolving a key for the active overlay mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayCommand {
    Cancel,
    EnterHarmony,
    LeaveHarmony,
    CyclePalette(i8),
    CycleScheme(i8),
    MoveSelection(SelectionMove),
    CopySelected,
    CopyIndex(usize),
    AppendToPalette,
    Ignore,
}

const VK_H_CODE: u32 = 0x48;
const VK_A_CODE: u32 = 0x41;

/// Modifier-aware keyboard mapping for the unified overlay: Tab/Shift+Tab
/// cycle palettes, arrows move the grid selection, Enter/Space copy the
/// selected swatch, digits 1–9/0 copy swatches #1–#10, H opens Harmony and
/// Esc closes. A is only consumed in Harmony mode by the harmony mapping.
/// Keys carrying Ctrl, Alt or Win are never consumed so the global hotkey and
/// OS shortcuts keep working.
pub fn map_overlay_key_with_modifiers(
    vk: u32,
    shift: bool,
    ctrl: bool,
    alt: bool,
    win: bool,
) -> Option<OverlayKey> {
    if ctrl || alt || win {
        return None;
    }
    match vk {
        VK_ESCAPE_CODE => Some(OverlayKey::Close),
        VK_TAB_CODE => Some(OverlayKey::CyclePalette(if shift { -1 } else { 1 })),
        VK_H_CODE if !shift => Some(OverlayKey::ToggleHarmony),
        VK_ENTER_CODE | VK_SPACE_CODE if !shift => Some(OverlayKey::CopySelected),
        VK_LEFT_CODE if !shift => Some(OverlayKey::MoveSelection(SelectionMove::Left)),
        VK_UP_CODE if !shift => Some(OverlayKey::MoveSelection(SelectionMove::Up)),
        VK_RIGHT_CODE if !shift => Some(OverlayKey::MoveSelection(SelectionMove::Right)),
        VK_DOWN_CODE if !shift => Some(OverlayKey::MoveSelection(SelectionMove::Down)),
        other if !shift => digit_swatch_index(other).map(OverlayKey::CopyIndex),
        _ => None,
    }
}

pub fn map_overlay_key(vk: u32, shift: bool) -> Option<OverlayKey> {
    map_overlay_key_with_modifiers(vk, shift, false, false, false)
}

/// Modifier-aware mapping inside Harmony mode: Tab/Shift+Tab cycle schemes,
/// arrows move token selection, Enter/Space copy the selected token, digits
/// 1–9/0 copy derived token #1–#10 (base is token #0), A appends all tokens,
/// H toggles back and Esc returns to the picker.
pub fn map_harmony_key_with_modifiers(
    vk: u32,
    shift: bool,
    ctrl: bool,
    alt: bool,
    win: bool,
) -> Option<OverlayKey> {
    if ctrl || alt || win {
        return None;
    }
    match vk {
        VK_ESCAPE_CODE => Some(OverlayKey::Back),
        VK_TAB_CODE => Some(OverlayKey::CycleScheme(if shift { -1 } else { 1 })),
        VK_H_CODE if !shift => Some(OverlayKey::ToggleHarmony),
        VK_A_CODE if !shift => Some(OverlayKey::AppendToPalette),
        VK_ENTER_CODE | VK_SPACE_CODE if !shift => Some(OverlayKey::CopySelected),
        VK_LEFT_CODE if !shift => Some(OverlayKey::MoveSelection(SelectionMove::Left)),
        VK_UP_CODE if !shift => Some(OverlayKey::MoveSelection(SelectionMove::Up)),
        VK_RIGHT_CODE if !shift => Some(OverlayKey::MoveSelection(SelectionMove::Right)),
        VK_DOWN_CODE if !shift => Some(OverlayKey::MoveSelection(SelectionMove::Down)),
        other if !shift => harmony_token_index_for_digit(other).map(OverlayKey::CopyIndex),
        _ => None,
    }
}

pub fn map_harmony_key(vk: u32, shift: bool) -> Option<OverlayKey> {
    map_harmony_key_with_modifiers(vk, shift, false, false, false)
}

pub fn map_overlay_key_for_mode(
    mode: OverlayMode,
    vk: u32,
    shift: bool,
    ctrl: bool,
    alt: bool,
    win: bool,
) -> Option<OverlayKey> {
    match mode {
        OverlayMode::Picker => map_overlay_key_with_modifiers(vk, shift, ctrl, alt, win),
        OverlayMode::Harmony => map_harmony_key_with_modifiers(vk, shift, ctrl, alt, win),
    }
}

/// Pure dispatch table for the overlay mode state machine. H toggles between
/// Picker and Harmony, Esc returns from Harmony (Back) or cancels from Picker
/// (Close), and GlobalCancel (global hotkey / right click) always cancels the
/// whole overlay regardless of mode.
pub fn resolve_overlay_command(mode: OverlayMode, key: OverlayKey) -> OverlayCommand {
    match key {
        OverlayKey::GlobalCancel => OverlayCommand::Cancel,
        OverlayKey::ToggleHarmony => match mode {
            OverlayMode::Picker => OverlayCommand::EnterHarmony,
            OverlayMode::Harmony => OverlayCommand::LeaveHarmony,
        },
        OverlayKey::Close => match mode {
            OverlayMode::Picker => OverlayCommand::Cancel,
            OverlayMode::Harmony => OverlayCommand::LeaveHarmony,
        },
        OverlayKey::Back => match mode {
            OverlayMode::Harmony => OverlayCommand::LeaveHarmony,
            OverlayMode::Picker => OverlayCommand::Cancel,
        },
        OverlayKey::CyclePalette(direction) => match mode {
            OverlayMode::Picker => OverlayCommand::CyclePalette(direction),
            OverlayMode::Harmony => OverlayCommand::CycleScheme(direction),
        },
        OverlayKey::CycleScheme(direction) => match mode {
            OverlayMode::Harmony => OverlayCommand::CycleScheme(direction),
            OverlayMode::Picker => OverlayCommand::CyclePalette(direction),
        },
        OverlayKey::MoveSelection(movement) => OverlayCommand::MoveSelection(movement),
        OverlayKey::CopySelected => OverlayCommand::CopySelected,
        OverlayKey::CopyIndex(index) => OverlayCommand::CopyIndex(index),
        OverlayKey::AppendToPalette => match mode {
            OverlayMode::Harmony => OverlayCommand::AppendToPalette,
            OverlayMode::Picker => OverlayCommand::Ignore,
        },
    }
}

/// Resolution of a left click inside the overlay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayClickAction {
    CopySwatch(usize),
    Consume,
    SamplePixel,
}

impl OverlayClickAction {
    /// Palette copies stay open so several colours can be copied in a row;
    /// a screen pixel sample shows its confirmation and closes.
    pub fn keeps_overlay_open(self) -> bool {
        matches!(self, OverlayClickAction::CopySwatch(_))
    }
}

pub fn classify_overlay_click(
    panel_hit: PalettePanelHit,
    inside_loupe: bool,
) -> OverlayClickAction {
    match panel_hit {
        PalettePanelHit::Swatch(index) => OverlayClickAction::CopySwatch(index),
        PalettePanelHit::Empty => OverlayClickAction::Consume,
        PalettePanelHit::Outside => {
            if inside_loupe {
                OverlayClickAction::Consume
            } else {
                OverlayClickAction::SamplePixel
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Harmony mode (pure state, layout, actions and status helpers)
// ---------------------------------------------------------------------------

/// Cycles the 10 schemes in `HarmonyScheme::ALL` order with wrap-around.
pub fn cycle_harmony_scheme(scheme: HarmonyScheme, direction: i8) -> HarmonyScheme {
    let len = HarmonyScheme::ALL.len() as isize;
    let index = HarmonyScheme::ALL
        .iter()
        .position(|&candidate| candidate == scheme)
        .unwrap_or(0) as isize;
    let next = (index + isize::from(direction)).rem_euclid(len) as usize;
    HarmonyScheme::ALL[next]
}

/// Digits `1`–`9` target derived tokens #1–#9 and `0` targets derived token
/// #10; the base is token #0 and is copied through selection/Enter/click.
pub fn harmony_token_index_for_digit(vk: u32) -> Option<usize> {
    digit_swatch_index(vk).map(|index| index + 1)
}

/// Cached harmony state for one base colour and scheme. Tokens are only
/// recomputed when the base or scheme actually changes; selection is clamped
/// whenever the token list shrinks after a scheme/base change.
#[derive(Debug, Clone, PartialEq)]
pub struct HarmonyState {
    base: Rgb,
    scheme: HarmonyScheme,
    tokens: Vec<HarmonyToken>,
    selected: usize,
}

impl HarmonyState {
    pub fn new(base: Rgb, scheme: HarmonyScheme) -> Self {
        Self {
            base,
            scheme,
            tokens: harmony_tokens(base, scheme),
            selected: 0,
        }
    }

    pub fn base(&self) -> Rgb {
        self.base
    }

    pub fn scheme(&self) -> HarmonyScheme {
        self.scheme
    }

    pub fn tokens(&self) -> &[HarmonyToken] {
        &self.tokens
    }

    pub fn selected_index(&self) -> Option<usize> {
        (self.selected < self.tokens.len()).then_some(self.selected)
    }

    pub fn selected_token(&self) -> Option<&HarmonyToken> {
        self.tokens.get(self.selected)
    }

    pub fn token_for_digit(&self, vk: u32) -> Option<usize> {
        let index = harmony_token_index_for_digit(vk)?;
        (index < self.tokens.len()).then_some(index)
    }

    pub fn set_base(&mut self, base: Rgb) {
        if self.base == base {
            return;
        }
        self.base = base;
        self.recompute();
    }

    pub fn set_scheme(&mut self, scheme: HarmonyScheme) {
        if self.scheme == scheme {
            return;
        }
        self.scheme = scheme;
        self.recompute();
    }

    pub fn cycle_scheme(&mut self, direction: i8) {
        let next = cycle_harmony_scheme(self.scheme, direction);
        self.set_scheme(next);
    }

    pub fn select(&mut self, index: usize) -> bool {
        if index >= self.tokens.len() || index == self.selected {
            return false;
        }
        self.selected = index;
        true
    }

    pub fn move_selection(&mut self, movement: SelectionMove) -> bool {
        let next = move_harmony_selection(
            self.selected_index(),
            movement,
            self.tokens.len(),
            self.scheme,
        );
        match next {
            Some(index) if index != self.selected && index < self.tokens.len() => {
                self.selected = index;
                true
            }
            _ => false,
        }
    }

    fn recompute(&mut self) {
        self.tokens = harmony_tokens(self.base, self.scheme);
        if self.tokens.is_empty() {
            self.selected = 0;
        } else if self.selected >= self.tokens.len() {
            self.selected = self.tokens.len() - 1;
        }
    }
}

/// Visual layout family of a Harmony scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HarmonyLayoutKind {
    /// Hue-wheel schemes: base swatch centred, derived tokens on a ring at
    /// their hue offsets.
    RadialRing,
    /// Single row of swatch tiles (monochromatic / tonal ramp).
    Row,
    /// Neutrals row (up to 4) plus a second row for accent tokens.
    NeutralRows,
    /// Contrast-pair tiles with ratio badges, up to 3 columns.
    ContrastGrid,
}

pub fn harmony_layout_kind(scheme: HarmonyScheme) -> HarmonyLayoutKind {
    match scheme {
        HarmonyScheme::Complementary
        | HarmonyScheme::Analogous
        | HarmonyScheme::SplitComplementary
        | HarmonyScheme::Triadic
        | HarmonyScheme::Tetradic
        | HarmonyScheme::Square => HarmonyLayoutKind::RadialRing,
        HarmonyScheme::Monochromatic | HarmonyScheme::TonalRamp => HarmonyLayoutKind::Row,
        HarmonyScheme::NeutralAccent => HarmonyLayoutKind::NeutralRows,
        HarmonyScheme::ContrastPairs => HarmonyLayoutKind::ContrastGrid,
    }
}

pub fn harmony_content_rect() -> Rect {
    Rect {
        left: HARMONY_PAD_X,
        top: HARMONY_CONTENT_TOP,
        width: HARMONY_CARD_W - HARMONY_PAD_X * 2,
        height: HARMONY_CONTENT_H,
    }
}

fn harmony_ring_center() -> (i32, i32) {
    let content = harmony_content_rect();
    (
        content.left + content.width / 2,
        content.top + content.height / 2,
    )
}

fn harmony_ring_token_center(index: usize, token: &HarmonyToken) -> (i32, i32) {
    let (cx, cy) = harmony_ring_center();
    if index == 0 {
        return (cx, cy);
    }
    let offset = f64::from(token.hue_offset_deg.unwrap_or(0.0));
    let angle = (offset - 90.0).to_radians();
    (
        (f64::from(cx) + f64::from(HARMONY_RING_RADIUS) * angle.cos()).round() as i32,
        (f64::from(cy) + f64::from(HARMONY_RING_RADIUS) * angle.sin()).round() as i32,
    )
}

fn harmony_row_rects(
    tokens: &[HarmonyToken],
    scheme: HarmonyScheme,
) -> Vec<Rect> {
    let count = tokens.len();
    if count == 0 {
        return Vec::new();
    }
    let content = harmony_content_rect();
    match harmony_layout_kind(scheme) {
        HarmonyLayoutKind::Row => {
            let total_w = count as i32 * HARMONY_TILE_SIZE
                + (count as i32 - 1) * HARMONY_TILE_GAP;
            let left = content.left + (content.width - total_w) / 2;
            let top = content.top
                + (content.height - (HARMONY_TILE_SIZE + HARMONY_TILE_LABEL_H)) / 2;
            (0..count)
                .map(|index| Rect {
                    left: left + index as i32 * (HARMONY_TILE_SIZE + HARMONY_TILE_GAP),
                    top,
                    width: HARMONY_TILE_SIZE,
                    height: HARMONY_TILE_SIZE,
                })
                .collect()
        }
        HarmonyLayoutKind::NeutralRows => {
            let columns = 4usize;
            let rows = count.div_ceil(columns);
            let total_h = rows as i32 * (HARMONY_TILE_SIZE + HARMONY_TILE_LABEL_H)
                + (rows as i32 - 1) * HARMONY_NEUTRAL_ROW_GAP;
            let top0 = content.top + (content.height - total_h) / 2;
            let mut rects = Vec::with_capacity(count);
            for row in 0..rows {
                let start = row * columns;
                let row_len = (count - start).min(columns);
                let row_w = row_len as i32 * HARMONY_TILE_SIZE
                    + (row_len as i32 - 1) * HARMONY_TILE_GAP;
                let left = content.left + (content.width - row_w) / 2;
                let top = top0
                    + row as i32
                        * (HARMONY_TILE_SIZE + HARMONY_TILE_LABEL_H + HARMONY_NEUTRAL_ROW_GAP);
                for col in 0..row_len {
                    rects.push(Rect {
                        left: left + col as i32 * (HARMONY_TILE_SIZE + HARMONY_TILE_GAP),
                        top,
                        width: HARMONY_TILE_SIZE,
                        height: HARMONY_TILE_SIZE,
                    });
                }
            }
            rects
        }
        HarmonyLayoutKind::ContrastGrid => {
            let columns = 3usize;
            let rows = count.div_ceil(columns);
            let total_h = rows as i32 * (HARMONY_CONTRAST_TILE_H + HARMONY_CONTRAST_LABEL_H)
                + (rows as i32 - 1) * HARMONY_CONTRAST_GAP_Y;
            let top0 = content.top + (content.height - total_h) / 2;
            let mut rects = Vec::with_capacity(count);
            for row in 0..rows {
                let start = row * columns;
                let row_len = (count - start).min(columns);
                let row_w = row_len as i32 * HARMONY_CONTRAST_TILE_W
                    + (row_len as i32 - 1) * HARMONY_CONTRAST_GAP_X;
                let left = content.left + (content.width - row_w) / 2;
                let top = top0
                    + row as i32
                        * (HARMONY_CONTRAST_TILE_H
                            + HARMONY_CONTRAST_LABEL_H
                            + HARMONY_CONTRAST_GAP_Y);
                for col in 0..row_len {
                    rects.push(Rect {
                        left: left + col as i32 * (HARMONY_CONTRAST_TILE_W + HARMONY_CONTRAST_GAP_X),
                        top,
                        width: HARMONY_CONTRAST_TILE_W,
                        height: HARMONY_CONTRAST_TILE_H,
                    });
                }
            }
            rects
        }
        HarmonyLayoutKind::RadialRing => Vec::new(),
    }
}

/// Card-local rectangles for every harmony token in token-vector order.
pub fn harmony_token_rects(tokens: &[HarmonyToken], scheme: HarmonyScheme) -> Vec<Rect> {
    if tokens.is_empty() {
        return Vec::new();
    }
    match harmony_layout_kind(scheme) {
        HarmonyLayoutKind::RadialRing => tokens
            .iter()
            .enumerate()
            .map(|(index, token)| {
                let (cx, cy) = harmony_ring_token_center(index, token);
                let size = if index == 0 {
                    HARMONY_BASE_SIZE
                } else {
                    HARMONY_RING_TOKEN_SIZE
                };
                Rect {
                    left: cx - size / 2,
                    top: cy - size / 2,
                    width: size,
                    height: size,
                }
            })
            .collect(),
        _ => harmony_row_rects(tokens, scheme),
    }
}

/// Card-local label rectangle under a non-ring token tile (role + hex).
pub fn harmony_token_label_rect(
    tokens: &[HarmonyToken],
    scheme: HarmonyScheme,
    index: usize,
) -> Option<Rect> {
    if harmony_layout_kind(scheme) == HarmonyLayoutKind::RadialRing {
        return None;
    }
    let tile = harmony_token_rects(tokens, scheme).into_iter().nth(index)?;
    Some(Rect {
        left: tile.left,
        top: tile.bottom() + 1,
        width: tile.width,
        height: HARMONY_TILE_LABEL_H - 2,
    })
}

/// Moves token selection consistently per layout: ring wraps around token
/// order in every direction; rows/grids move left/right linearly with wrap
/// and up/down across rows (clamping to the last row's length).
pub fn move_harmony_selection(
    current: Option<usize>,
    movement: SelectionMove,
    token_count: usize,
    scheme: HarmonyScheme,
) -> Option<usize> {
    if token_count == 0 {
        return None;
    }
    let Some(current) = current.filter(|&index| index < token_count) else {
        return Some(0);
    };
    let last = token_count - 1;
    let kind = harmony_layout_kind(scheme);
    if kind == HarmonyLayoutKind::RadialRing {
        return Some(match movement {
            SelectionMove::Left | SelectionMove::Up => {
                if current == 0 {
                    last
                } else {
                    current - 1
                }
            }
            SelectionMove::Right | SelectionMove::Down => {
                if current == last {
                    0
                } else {
                    current + 1
                }
            }
        });
    }
    let columns = match kind {
        HarmonyLayoutKind::Row => token_count,
        HarmonyLayoutKind::NeutralRows => 4,
        HarmonyLayoutKind::ContrastGrid => 3,
        HarmonyLayoutKind::RadialRing => unreachable!(),
    };
    Some(match movement {
        SelectionMove::Left => {
            if current == 0 {
                last
            } else {
                current - 1
            }
        }
        SelectionMove::Right => {
            if current == last {
                0
            } else {
                current + 1
            }
        }
        SelectionMove::Up => {
            let row = current / columns;
            if row == 0 {
                current
            } else {
                let target_row = row - 1;
                let row_start = target_row * columns;
                let row_len = (token_count - row_start).min(columns);
                row_start + (current % columns).min(row_len - 1)
            }
        }
        SelectionMove::Down => {
            let row = current / columns;
            let last_row = last / columns;
            if row >= last_row {
                current
            } else {
                let target_row = row + 1;
                let row_start = target_row * columns;
                let row_len = (token_count - row_start).min(columns);
                row_start + (current % columns).min(row_len - 1)
            }
        }
    })
}

/// Hover/pressed state for Harmony token tiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HarmonyHover {
    pub hovered: Option<usize>,
    pub pressed: Option<usize>,
}

impl HarmonyHover {
    pub fn update_hover(
        &mut self,
        point: (i32, i32),
        position: (i32, i32),
        tokens: &[HarmonyToken],
        scheme: HarmonyScheme,
    ) -> bool {
        let next = harmony_token_at(point, position, tokens, scheme);
        let mut changed = next != self.hovered;
        self.hovered = next;
        if self.pressed.is_some() && self.pressed != next {
            self.pressed = None;
            changed = true;
        }
        changed
    }

    pub fn on_click_token(&mut self, index: usize) -> bool {
        let changed = self.hovered.is_some() || self.pressed != Some(index);
        self.hovered = None;
        self.pressed = Some(index);
        changed
    }

    pub fn clear_pressed(&mut self) -> bool {
        let changed = self.pressed.is_some();
        self.pressed = None;
        changed
    }

    pub fn reset(&mut self) -> bool {
        let changed = *self != Self::default();
        *self = Self::default();
        changed
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HarmonyPanelHit {
    Token(usize),
    Empty,
    Outside,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HarmonyClickAction {
    CopyToken(usize),
    Consume,
}

impl HarmonyClickAction {
    pub fn keeps_overlay_open(self) -> bool {
        true
    }
}

/// Inside Harmony mode clicks never sample the screen or close the overlay:
/// clicking a token copies it; clicking the card background or anywhere else
/// on screen is consumed as a no-op.
pub fn classify_harmony_click(hit: HarmonyPanelHit) -> HarmonyClickAction {
    match hit {
        HarmonyPanelHit::Token(index) => HarmonyClickAction::CopyToken(index),
        HarmonyPanelHit::Empty | HarmonyPanelHit::Outside => HarmonyClickAction::Consume,
    }
}

/// Stationary bottom-centre position of the Harmony card surface.
pub fn harmony_panel_surface_position(work: Rect) -> (i32, i32) {
    let card_left = work.left + (work.width - HARMONY_CARD_W) / 2;
    let max_x = work.right().saturating_sub(HARMONY_SURFACE_W).max(work.left);
    let x = (card_left - HARMONY_SHADOW_MARGIN).clamp(work.left, max_x);
    let card_top = work
        .bottom()
        .saturating_sub(HARMONY_DOCK_GAP)
        .saturating_sub(HARMONY_CARD_H);
    let max_y = work
        .bottom()
        .saturating_sub(HARMONY_SURFACE_H)
        .max(work.top);
    let y = (card_top - HARMONY_SHADOW_MARGIN).clamp(work.top, max_y);
    (x, y)
}

pub fn harmony_panel_card_screen_rect(position: (i32, i32)) -> Rect {
    Rect {
        left: position.0.saturating_add(HARMONY_SHADOW_MARGIN),
        top: position.1.saturating_add(HARMONY_SHADOW_MARGIN),
        width: HARMONY_CARD_W,
        height: HARMONY_CARD_H,
    }
}

pub fn harmony_panel_reservation(work_area: Rect) -> PanelReservation {
    PanelReservation {
        edge: harmony_panel_surface_position(work_area).1,
    }
}

pub fn harmony_token_screen_rect(
    position: (i32, i32),
    tokens: &[HarmonyToken],
    scheme: HarmonyScheme,
    index: usize,
) -> Option<Rect> {
    let rect = harmony_token_rects(tokens, scheme).into_iter().nth(index)?;
    Some(Rect {
        left: position.0.saturating_add(HARMONY_SHADOW_MARGIN + rect.left),
        top: position.1.saturating_add(HARMONY_SHADOW_MARGIN + rect.top),
        width: rect.width,
        height: rect.height,
    })
}

pub fn harmony_token_at(
    point: (i32, i32),
    position: (i32, i32),
    tokens: &[HarmonyToken],
    scheme: HarmonyScheme,
) -> Option<usize> {
    harmony_token_rects(tokens, scheme)
        .into_iter()
        .position(|rect| {
            let screen = Rect {
                left: position.0.saturating_add(HARMONY_SHADOW_MARGIN + rect.left),
                top: position.1.saturating_add(HARMONY_SHADOW_MARGIN + rect.top),
                width: rect.width,
                height: rect.height,
            };
            screen.contains(point.0, point.1)
        })
}

pub fn harmony_panel_hit_test(
    point: (i32, i32),
    position: (i32, i32),
    tokens: &[HarmonyToken],
    scheme: HarmonyScheme,
) -> HarmonyPanelHit {
    if let Some(index) = harmony_token_at(point, position, tokens, scheme) {
        return HarmonyPanelHit::Token(index);
    }
    let card = harmony_panel_card_screen_rect(position);
    if card.contains(point.0, point.1) {
        HarmonyPanelHit::Empty
    } else {
        HarmonyPanelHit::Outside
    }
}

/// Inputs for the pure base-colour resolution when entering Harmony mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HarmonyBaseInput {
    /// Active screen-pick confirmation colour (H during the confirmation).
    pub picked_confirmation: Option<Rgb>,
    /// Palette swatch currently hovered by the pointer, if any.
    pub hovered_swatch: Option<Rgb>,
    /// Whether the pointer is inside the palette panel card.
    pub panel_pointer_inside: bool,
    /// Currently selected palette swatch in the panel.
    pub selected_swatch: Option<Rgb>,
    /// Last palette swatch copied/selected through the palette panel.
    pub last_copied_swatch: Option<Rgb>,
    /// Live colour under the loupe (same value as the loupe header label).
    pub live_color: Rgb,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HarmonyBaseSource {
    Picked,
    HoveredSwatch,
    SelectedSwatch,
    LastCopiedSwatch,
    LiveColor,
}

/// Documented base-colour precedence when H opens Harmony:
/// 1. the screen-pick confirmation colour (H during the confirmation),
/// 2. the palette swatch under the pointer,
/// 3. the selected palette swatch while the pointer is over the panel,
/// 4. the last copied/selected palette swatch (keyboard/click without leaving
///    the panel; cleared when the pointer moves back over the screen),
/// 5. the live colour under the loupe (matching the loupe label).
pub fn resolve_harmony_base(input: &HarmonyBaseInput) -> (Rgb, HarmonyBaseSource) {
    if let Some(picked) = input.picked_confirmation {
        return (picked, HarmonyBaseSource::Picked);
    }
    if let Some(hovered) = input.hovered_swatch {
        return (hovered, HarmonyBaseSource::HoveredSwatch);
    }
    if input.panel_pointer_inside
        && let Some(selected) = input.selected_swatch
    {
        return (selected, HarmonyBaseSource::SelectedSwatch);
    }
    if let Some(copied) = input.last_copied_swatch {
        return (copied, HarmonyBaseSource::LastCopiedSwatch);
    }
    (input.live_color, HarmonyBaseSource::LiveColor)
}

/// Result of A (append all harmony tokens) against the target palette.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HarmonyAppendOutcome {
    pub added: usize,
    pub duplicates: usize,
    pub full_skipped: usize,
    pub save_failed: bool,
    pub no_palette: bool,
    pub palette_name: String,
}

/// Appends every harmony token (base + derived, lowercase normalized hex) to
/// the active target palette through `PaletteStore::add_color`, persisting once
/// atomically only when at least one colour was added. The palette cap of 64 is
/// respected without eviction; failed persistence rolls memory back.
pub fn append_harmony_tokens<F>(
    store: &mut crate::palettes::PaletteStore,
    tokens: &[HarmonyToken],
    persist: F,
) -> HarmonyAppendOutcome
where
    F: FnOnce(&crate::palettes::PaletteStore) -> std::io::Result<()>,
{
    let Some(active_id) = store.active.clone() else {
        eprintln!("mrpicker: no active palette to append harmony colours");
        return HarmonyAppendOutcome {
            added: 0,
            duplicates: 0,
            full_skipped: 0,
            save_failed: false,
            no_palette: true,
            palette_name: String::new(),
        };
    };
    let Some(active) = store.palette_by_id(&active_id) else {
        eprintln!("mrpicker: active palette is missing");
        return HarmonyAppendOutcome {
            added: 0,
            duplicates: 0,
            full_skipped: 0,
            save_failed: false,
            no_palette: true,
            palette_name: String::new(),
        };
    };
    let palette_name = active.name.clone();
    let mut candidate = store.clone();
    let mut seen = std::collections::HashSet::new();
    let mut added = 0usize;
    let mut duplicates = 0usize;
    let mut full_skipped = 0usize;
    for token in tokens {
        let hex = token.hex.to_ascii_lowercase();
        if !seen.insert(hex.clone()) {
            duplicates += 1;
            continue;
        }
        match candidate.add_color(&active_id, &hex) {
            Ok(true) => added += 1,
            Ok(false) => duplicates += 1,
            Err(crate::palettes::PaletteError::TooManyColors) => full_skipped += 1,
            Err(error) => {
                eprintln!("mrpicker: could not add harmony colour: {error}");
                duplicates += 1;
            }
        }
    }
    let mut save_failed = false;
    if added > 0 {
        match persist(&candidate) {
            Ok(()) => *store = candidate,
            Err(error) => {
                eprintln!("mrpicker: could not save palettes: {error}");
                save_failed = true;
            }
        }
    }
    HarmonyAppendOutcome {
        added,
        duplicates,
        full_skipped,
        save_failed,
        no_palette: false,
        palette_name,
    }
}

/// Localized status for A (append all): reports added/skipped counts, all
/// duplicates, full target, or save failure as an error toast.
pub fn harmony_append_toast(lang: Lang, outcome: &HarmonyAppendOutcome) -> PaletteToast {
    if outcome.no_palette || outcome.save_failed {
        return PaletteToast::Failed(
            crate::i18n::tr(lang, crate::i18n::OVERLAY_SAVE_FAILED).to_string(),
        );
    }
    let skipped = outcome.duplicates + outcome.full_skipped;
    let name = outcome.palette_name.as_str();
    if outcome.added > 0 {
        let base = crate::i18n::tr_fmt2(
            lang,
            crate::i18n::OVERLAY_HARMONY_ADDED_FORMAT,
            &outcome.added.to_string(),
            name,
        );
        if skipped > 0 {
            let tail = crate::i18n::tr_fmt(
                lang,
                crate::i18n::OVERLAY_HARMONY_SKIPPED_FORMAT,
                &skipped.to_string(),
            );
            PaletteToast::Copied(format!("{base} · {tail}"))
        } else {
            PaletteToast::Copied(base)
        }
    } else if outcome.full_skipped > 0 {
        PaletteToast::Copied(crate::i18n::tr_fmt2(
            lang,
            crate::i18n::OVERLAY_HARMONY_FULL_SKIPPED_FORMAT,
            name,
            &skipped.to_string(),
        ))
    } else if outcome.duplicates > 0 {
        PaletteToast::Copied(crate::i18n::tr_fmt(
            lang,
            crate::i18n::OVERLAY_HARMONY_ALL_PRESENT_FORMAT,
            name,
        ))
    } else {
        PaletteToast::Copied(crate::i18n::tr_fmt2(
            lang,
            crate::i18n::OVERLAY_HARMONY_ADDED_FORMAT,
            "0",
            name,
        ))
    }
}

/// Contrast-ratio badge text: `7.2:1 AAA` / `4.8:1 AA` / `2.1:1`, localized
/// through the AA/AAA label keys.
pub fn harmony_contrast_badge(ratio: f32, lang: Lang) -> String {
    let ratio = if ratio.is_finite() {
        ratio.clamp(1.0, 21.0)
    } else {
        1.0
    };
    let mut text = format!("{ratio:.1}:1");
    if ratio >= crate::color_engine::WCAG_AAA_TEXT_MIN as f32 {
        text.push(' ');
        text.push_str(crate::i18n::tr(
            lang,
            crate::i18n::OVERLAY_HARMONY_WCAG_AAA,
        ));
    } else if ratio >= crate::color_engine::WCAG_AA_TEXT_MIN as f32 {
        text.push(' ');
        text.push_str(crate::i18n::tr(
            lang,
            crate::i18n::OVERLAY_HARMONY_WCAG_AA,
        ));
    }
    text
}

/// Details line: localized role + hex + optional localized contrast badge.
pub fn harmony_details_text(lang: Lang, token: &HarmonyToken) -> String {
    let role = harmony_role_label(lang, token.role);
    let mut text = format!("{role} · {}", token.hex);
    if let Some(ratio) = token.contrast_ratio {
        text.push_str(" · ");
        text.push_str(&harmony_contrast_badge(ratio, lang));
    }
    text
}

/// Header scheme label plus its 1-based position out of 10.
pub fn harmony_scheme_header_text(lang: Lang, scheme: HarmonyScheme) -> String {
    let index = HarmonyScheme::ALL
        .iter()
        .position(|&candidate| candidate == scheme)
        .unwrap_or(0)
        + 1;
    let name = harmony_scheme_name(lang, scheme);
    crate::i18n::tr_fmt2(
        lang,
        crate::i18n::OVERLAY_HARMONY_SCHEME_FORMAT,
        name,
        &index.to_string(),
    )
}

/// Builds the static Harmony card chrome (shadow + rounded AA card + accent
/// border) once; per-frame renders copy it before drawing tokens and text.
pub fn build_harmony_panel_base(palette: OverlayPalette) -> Vec<u8> {
    let stride = HARMONY_SURFACE_W.max(0) as usize * 4;
    let rows = HARMONY_SURFACE_H.max(0) as usize;
    let mut pixels = vec![0u8; stride * rows];
    if stride < 4 || rows == 0 {
        return pixels;
    }
    let card = Rect {
        left: HARMONY_SHADOW_MARGIN,
        top: HARMONY_SHADOW_MARGIN,
        width: HARMONY_CARD_W,
        height: HARMONY_CARD_H,
    };
    draw_card_chrome(&mut pixels, stride, card, HARMONY_CARD_RADIUS, palette);
    draw_rounded_frame_bgra(
        &mut pixels,
        stride,
        card,
        HARMONY_CARD_RADIUS,
        1,
        palette.accent,
    );
    pixels
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaletteToast {
    Copied(String),
    Failed(String),
}

impl PaletteToast {
    pub fn text(&self) -> &str {
        match self {
            PaletteToast::Copied(text) | PaletteToast::Failed(text) => text,
        }
    }

    pub fn is_error(&self) -> bool {
        matches!(self, PaletteToast::Failed(_))
    }
}

/// Toasts after copying a palette colour: `Copied <formatted>` in the
/// configured format, or the localized failure text when the clipboard fails.
pub fn palette_copy_toast(
    lang: Lang,
    copied_ok: bool,
    rgb: Rgb,
    format: crate::format::ColorFormat,
) -> PaletteToast {
    if copied_ok {
        let value = crate::format::format_color(rgb, format);
        PaletteToast::Copied(crate::i18n::tr_fmt(
            lang,
            crate::i18n::OVERLAY_COPIED_VALUE_FORMAT,
            &value,
        ))
    } else {
        PaletteToast::Failed(
            crate::i18n::tr(lang, crate::i18n::OVERLAY_PALETTE_COPY_FAILED).to_string(),
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaletteCopyOutcome {
    pub toast: PaletteToast,
    pub keeps_overlay_open: bool,
    pub recorded_history: bool,
    pub persist_failed: bool,
}

/// Applies a palette-swatch copy: successful clipboard copies are recorded in
/// the bounded history and persisted, failed copies leave history untouched.
/// Either way the overlay stays open and shows the localized toast.
pub fn apply_palette_copy<F>(
    history: &mut crate::history::History,
    copied_ok: bool,
    rgb: Rgb,
    format: crate::format::ColorFormat,
    lang: Lang,
    persist: F,
) -> PaletteCopyOutcome
where
    F: FnOnce(&crate::history::History) -> std::io::Result<()>,
{
    let mut recorded_history = false;
    let mut persist_failed = false;
    if copied_ok {
        history.record(rgb);
        recorded_history = true;
        persist_failed = persist(history).is_err();
    }
    PaletteCopyOutcome {
        toast: palette_copy_toast(lang, copied_ok, rgb, format),
        keeps_overlay_open: true,
        recorded_history,
        persist_failed,
    }
}

/// Snapshot of the active palette for the unified panel and pick confirmation.
pub fn active_palette_view(
    store: &crate::palettes::PaletteStore,
) -> Option<ActivePaletteView> {
    let palette = store.active_palette()?;
    let colors = palette
        .colors
        .iter()
        .filter_map(|hex| crate::color::parse_hex(hex))
        .take(PANEL_MAX_SWATCHES)
        .collect();
    Some(ActivePaletteView {
        name: palette.name.clone(),
        colors,
        can_cycle: palette_cycling_enabled(store.palettes.len()),
    })
}

/// Adds the picked colour to the active palette and persists atomically. The
/// in-memory store only changes when persistence succeeds. A full palette is
/// reported separately and never evicts existing colours; a missing active
/// palette is reported as `NoPalette` so the confirmation can stay plain.
pub fn save_picked_color<F>(
    store: &mut crate::palettes::PaletteStore,
    rgb: Rgb,
    persist: F,
) -> SaveOutcome
where
    F: FnOnce(&crate::palettes::PaletteStore) -> std::io::Result<()>,
{
    let Some(active_id) = store.active.clone() else {
        eprintln!("mrpicker: no active palette to save colour");
        return SaveOutcome::NoPalette;
    };
    if store.palette_by_id(&active_id).is_none() {
        eprintln!("mrpicker: active palette is missing");
        return SaveOutcome::NoPalette;
    }
    let mut candidate = store.clone();
    match candidate.add_color(&active_id, &rgb.to_hex()) {
        Ok(false) => SaveOutcome::AlreadyPresent,
        Ok(true) => match persist(&candidate) {
            Ok(()) => {
                *store = candidate;
                SaveOutcome::Added
            }
            Err(error) => {
                eprintln!("mrpicker: could not save palettes: {error}");
                SaveOutcome::Failed
            }
        },
        Err(crate::palettes::PaletteError::TooManyColors) => SaveOutcome::Full,
        Err(error) => {
            eprintln!("mrpicker: could not add colour to palette: {error}");
            SaveOutcome::Failed
        }
    }
}

/// Pure pick-confirmation copy: the copied value (in the configured format)
/// plus the palette save outcome, localized in EN/ES. `copy_ok == false` keeps
/// the copy failure visible while still reporting an independent palette save.
pub fn pick_confirmation_text(
    lang: Lang,
    copied_value: &str,
    copy_ok: bool,
    outcome: SaveOutcome,
    palette_name: Option<&str>,
) -> String {
    let prefix = if copy_ok {
        crate::i18n::tr_fmt(lang, crate::i18n::OVERLAY_COPIED_VALUE_FORMAT, copied_value)
    } else {
        crate::i18n::tr(lang, crate::i18n::OVERLAY_COPY_FAILED).to_string()
    };
    let suffix = match outcome {
        SaveOutcome::Added => palette_name.map(|name| {
            crate::i18n::tr_fmt(lang, crate::i18n::OVERLAY_SAVE_ADDED_FORMAT, name)
        }),
        SaveOutcome::AlreadyPresent => palette_name.map(|name| {
            crate::i18n::tr_fmt(lang, crate::i18n::OVERLAY_SAVE_ALREADY_FORMAT, name)
        }),
        SaveOutcome::Full => palette_name.map(|name| {
            crate::i18n::tr_fmt(lang, crate::i18n::OVERLAY_SAVE_FULL_FORMAT, name)
        }),
        SaveOutcome::Failed => {
            Some(crate::i18n::tr(lang, crate::i18n::OVERLAY_SAVE_FAILED).to_string())
        }
        SaveOutcome::NoPalette => None,
    };
    match suffix {
        Some(suffix) => format!("{prefix} · {suffix}"),
        None => prefix,
    }
}

/// Cycles the active palette (no-op with fewer than two palettes) and persists
/// the new active id.
pub fn cycle_active_palette<F>(
    store: &mut crate::palettes::PaletteStore,
    direction: i8,
    persist: F,
) -> bool
where
    F: FnOnce(&crate::palettes::PaletteStore) -> std::io::Result<()>,
{
    if !palette_cycling_enabled(store.palettes.len()) {
        return false;
    }
    let before = store.active.clone();
    let next = store.cycle_active(direction);
    if next.is_none() || next == before {
        return false;
    }
    if let Err(error) = persist(store) {
        eprintln!("mrpicker: could not save palettes: {error}");
    }
    true
}

/// Signed distance from a point to a rounded rectangle (negative inside).
pub fn sdf_rounded_rect(px: f32, py: f32, rect: Rect, radius: i32) -> f32 {
    if rect.width <= 0 || rect.height <= 0 {
        return f32::INFINITY;
    }
    let max_radius = rect.width.min(rect.height) / 2;
    let radius = radius.clamp(0, max_radius) as f32;
    let cx = rect.left as f32 + rect.width as f32 / 2.0;
    let cy = rect.top as f32 + rect.height as f32 / 2.0;
    let hx = rect.width as f32 / 2.0 - radius;
    let hy = rect.height as f32 / 2.0 - radius;
    let qx = (px - cx).abs() - hx;
    let qy = (py - cy).abs() - hy;
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    outside + qx.max(qy).min(0.0) - radius
}

/// Anti-aliased pixel coverage of a rounded rectangle at a pixel centre.
pub fn rounded_rect_coverage(px: f32, py: f32, rect: Rect, radius: i32) -> f32 {
    match sdf_rounded_rect(px, py, rect, radius) {
        distance if distance.is_finite() => (0.5 - distance).clamp(0.0, 1.0),
        _ => 0.0,
    }
}

/// Soft shadow alpha falloff for a positive distance from the shadow shape.
pub fn shadow_falloff(distance: f32, spread: f32) -> f32 {
    if distance <= 0.0 {
        return 1.0;
    }
    if spread <= 0.0 || distance >= spread {
        return 0.0;
    }
    let t = 1.0 - distance / spread;
    t * t
}

/// Source-over blend of a straight colour onto a premultiplied BGRA pixel.
pub fn blend_premultiplied_bgra(destination: &mut [u8], color: Rgb, coverage: f32) {
    if destination.len() < 4 {
        return;
    }
    let alpha = coverage.clamp(0.0, 1.0);
    if alpha <= 0.0 {
        return;
    }
    let inverse = 1.0 - alpha;
    let dst_alpha = f32::from(destination[3]) / 255.0;
    let out_alpha = alpha + dst_alpha * inverse;
    let blend = |src: u8, dst: u8| -> u8 {
        (f32::from(src) * alpha + f32::from(dst) * inverse)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    destination[0] = blend(color.b, destination[0]);
    destination[1] = blend(color.g, destination[1]);
    destination[2] = blend(color.r, destination[2]);
    destination[3] = (out_alpha * 255.0).round().clamp(0.0, 255.0) as u8;
}

pub(crate) fn draw_rounded_rect_bgra(
    pixels: &mut [u8],
    stride: usize,
    rect: Rect,
    radius: i32,
    color: Rgb,
    alpha: f32,
) {
    if stride < 4 || rect.width <= 0 || rect.height <= 0 || pixels.len() < stride {
        return;
    }
    let rows = pixels.len() / stride;
    let cols = stride / 4;
    let x0 = (rect.left - 1).max(0) as usize;
    let y0 = (rect.top - 1).max(0) as usize;
    let x1 = (rect.right() + 1).max(0) as usize;
    let y1 = (rect.bottom() + 1).max(0) as usize;
    let x1 = x1.min(cols);
    let y1 = y1.min(rows);
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    for row in y0..y1 {
        let row_start = row * stride;
        for col in x0..x1 {
            let coverage = rounded_rect_coverage(
                col as f32 + 0.5,
                row as f32 + 0.5,
                rect,
                radius,
            ) * alpha;
            if coverage <= 0.0 {
                continue;
            }
            let offset = row_start + col * 4;
            blend_premultiplied_bgra(&mut pixels[offset..offset + 4], color, coverage);
        }
    }
}

pub(crate) fn draw_rounded_frame_bgra(
    pixels: &mut [u8],
    stride: usize,
    rect: Rect,
    radius: i32,
    border: i32,
    color: Rgb,
) {
    if border <= 0 || rect.width <= border * 2 || rect.height <= border * 2 {
        return;
    }
    let inner = Rect {
        left: rect.left + border,
        top: rect.top + border,
        width: rect.width - border * 2,
        height: rect.height - border * 2,
    };
    let inner_radius = (radius - border).max(0);
    if stride < 4 || pixels.len() < stride {
        return;
    }
    let rows = pixels.len() / stride;
    let cols = stride / 4;
    let x0 = (rect.left - 1).max(0) as usize;
    let y0 = (rect.top - 1).max(0) as usize;
    let x1 = (rect.right() + 1).max(0) as usize;
    let y1 = (rect.bottom() + 1).max(0) as usize;
    let x1 = x1.min(cols);
    let y1 = y1.min(rows);
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    for row in y0..y1 {
        let row_start = row * stride;
        let py = row as f32 + 0.5;
        for col in x0..x1 {
            let px = col as f32 + 0.5;
            let outer = rounded_rect_coverage(px, py, rect, radius);
            let inner_coverage = rounded_rect_coverage(px, py, inner, inner_radius);
            let coverage = (outer - inner_coverage).max(0.0);
            if coverage <= 0.0 {
                continue;
            }
            let offset = row_start + col * 4;
            blend_premultiplied_bgra(&mut pixels[offset..offset + 4], color, coverage);
        }
    }
}

/// Anti-aliased line segment in a top-down BGRA buffer using a distance field.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_line_bgra(
    pixels: &mut [u8],
    stride: usize,
    from: (f32, f32),
    to: (f32, f32),
    thickness: f32,
    color: Rgb,
    alpha: f32,
) {
    if stride < 4 || thickness <= 0.0 || alpha <= 0.0 || pixels.len() < stride {
        return;
    }
    let rows = pixels.len() / stride;
    let cols = stride / 4;
    let pad = thickness * 0.5 + 1.0;
    let x0 = ((from.0.min(to.0) - pad).floor().max(0.0)) as usize;
    let y0 = ((from.1.min(to.1) - pad).floor().max(0.0)) as usize;
    let x1 = ((from.0.max(to.0) + pad).ceil().max(0.0) as usize).min(cols);
    let y1 = ((from.1.max(to.1) + pad).ceil().max(0.0) as usize).min(rows);
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let dx = to.0 - from.0;
    let dy = to.1 - from.1;
    let len_sq = dx * dx + dy * dy;
    for row in y0..y1 {
        let row_start = row * stride;
        let py = row as f32 + 0.5;
        for col in x0..x1 {
            let px = col as f32 + 0.5;
            let t = if len_sq > 0.0 {
                (((px - from.0) * dx + (py - from.1) * dy) / len_sq).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let cx = from.0 + t * dx;
            let cy = from.1 + t * dy;
            let distance = ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
                - thickness * 0.5;
            let coverage = (0.5 - distance).clamp(0.0, 1.0) * alpha;
            if coverage <= 0.0 {
                continue;
            }
            let offset = row_start + col * 4;
            blend_premultiplied_bgra(&mut pixels[offset..offset + 4], color, coverage);
        }
    }
}

pub(crate) fn draw_card_chrome(
    pixels: &mut [u8],
    stride: usize,
    card: Rect,
    radius: i32,
    palette: OverlayPalette,
) {
    if stride < 4 || pixels.len() < stride {
        return;
    }
    let rows = pixels.len() / stride;
    let shadow_rect = Rect {
        top: card.top + SHADOW_OFFSET_Y,
        ..card
    };
    for row in 0..rows {
        let row_start = row * stride;
        let py = row as f32 + 0.5;
        for col in 0..stride / 4 {
            let px = col as f32 + 0.5;
            let distance = sdf_rounded_rect(px, py, shadow_rect, radius);
            if distance <= 0.0 {
                continue;
            }
            let alpha = shadow_falloff(distance, SHADOW_SPREAD as f32) * 0.45;
            if alpha <= 0.002 {
                continue;
            }
            let offset = row_start + col * 4;
            blend_premultiplied_bgra(&mut pixels[offset..offset + 4], Rgb::new(0, 0, 0), alpha);
        }
    }
    draw_rounded_rect_bgra(pixels, stride, card, radius, palette.card_bg, 1.0);
    draw_rounded_frame_bgra(pixels, stride, card, radius, 1, palette.card_border);
}

/// Builds the static panel chrome (shadow, rounded card, accent border, grid
/// separator backdrop and divider) once so per-frame repaints only copy it.
pub fn build_panel_base(width: i32, height: i32, palette: OverlayPalette) -> Vec<u8> {
    let stride = width.max(0) as usize * 4;
    let rows = height.max(0) as usize;
    let mut pixels = vec![0u8; stride * rows];
    if stride < 4 || rows == 0 {
        return pixels;
    }
    let card = Rect {
        left: CARD_LEFT,
        top: CARD_TOP,
        width: CARD_W,
        height: CARD_H,
    };
    draw_card_chrome(&mut pixels, stride, card, CARD_RADIUS, palette);

    let grid = Rect {
        left: CARD_LEFT + GRID_LEFT,
        top: CARD_TOP + GRID_TOP,
        width: GRID_PX,
        height: GRID_PX,
    };
    fill_bgra_rect(
        &mut pixels,
        stride,
        grid.left,
        grid.top,
        grid.width,
        grid.height,
        palette.grid_separator,
    );
    fill_bgra_rect(
        &mut pixels,
        stride,
        CARD_LEFT + PANEL_PAD,
        CARD_TOP + DIVIDER_TOP,
        CARD_W - PANEL_PAD * 2,
        1,
        palette.divider,
    );
    pixels
}

/// Builds the static chrome for the stationary unified palette panel: soft
/// shadow, rounded AA card and accent border. Always present (even empty).
pub fn build_palette_panel_base(
    width: i32,
    height: i32,
    color_count: usize,
    palette: OverlayPalette,
) -> Vec<u8> {
    let stride = width.max(0) as usize * 4;
    let rows = height.max(0) as usize;
    let mut pixels = vec![0u8; stride * rows];
    if stride < 4 || rows == 0 {
        return pixels;
    }
    let card = Rect {
        left: PANEL_SHADOW_MARGIN,
        top: PANEL_SHADOW_MARGIN,
        width: PANEL_CARD_W,
        height: palette_panel_card_height(color_count),
    };
    draw_card_chrome(&mut pixels, stride, card, PANEL_CARD_RADIUS, palette);
    draw_rounded_frame_bgra(
        &mut pixels,
        stride,
        card,
        PANEL_CARD_RADIUS,
        1,
        palette.accent,
    );
    pixels
}

fn draw_center_marker(
    pixels: &mut [u8],
    stride: usize,
    card_offset: (i32, i32),
    center_color: Rgb,
    palette: OverlayPalette,
) {
    let cell = cell_rect(GRID_RADIUS, GRID_RADIUS).offset(card_offset.0, card_offset.1);
    let outline = contrast_text(center_color);
    let outer = Rect {
        left: cell.left - 2,
        top: cell.top - 2,
        width: CELL_PX + 4,
        height: CELL_PX + 4,
    };
    let inner = Rect {
        left: cell.left - 1,
        top: cell.top - 1,
        width: CELL_PX + 2,
        height: CELL_PX + 2,
    };
    draw_rounded_frame_bgra(pixels, stride, outer, 5, 1, outline);
    draw_rounded_frame_bgra(pixels, stride, inner, 4, 1, palette.accent);
}

/// Places the loupe near the cursor, flipping to the other side near the
/// right/bottom edges and clamping it inside the virtual desktop (including
/// negative multi-monitor origins).
pub fn clamp_loupe_position(
    cursor: (i32, i32),
    loupe_size: (i32, i32),
    bounds: Rect,
    gap: i32,
) -> (i32, i32) {
    let right = bounds.right();
    let bottom = bounds.bottom();
    let mut x = cursor.0.saturating_add(gap);
    let mut y = cursor.1.saturating_add(gap);
    if x.saturating_add(loupe_size.0) > right {
        x = cursor.0.saturating_sub(gap).saturating_sub(loupe_size.0);
    }
    if y.saturating_add(loupe_size.1) > bottom {
        y = cursor.1.saturating_sub(gap).saturating_sub(loupe_size.1);
    }
    let max_x = right.saturating_sub(loupe_size.0).max(bounds.left);
    let max_y = bottom.saturating_sub(loupe_size.1).max(bounds.top);
    (
        x.clamp(bounds.left, max_x),
        y.clamp(bounds.top, max_y),
    )
}

/// Screen point shown by grid cell `(grid_x, grid_y)` for a grid centered on
/// `cursor`.
pub fn grid_screen_point(cursor: (i32, i32), grid_x: i32, grid_y: i32, radius: i32) -> (i32, i32) {
    (
        cursor.0 + grid_x - radius,
        cursor.1 + grid_y - radius,
    )
}

/// Coalescable point encoding for cross-thread/hook message transfer.
pub fn pack_point(point: (i32, i32)) -> i64 {
    ((point.0 as i64) << 32) | (point.1 as u32 as i64)
}

pub fn unpack_point(packed: i64) -> (i32, i32) {
    ((packed >> 32) as i32, (packed as u32) as i32)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameAction {
    Idle,
    Render,
    Schedule(u32),
}

/// Throttling rule for loupe repaints: dirty frames render immediately when at
/// least one `FRAME_INTERVAL_MS` elapsed, otherwise schedule the remainder.
pub fn frame_action(elapsed_ms: u32, dirty: bool) -> FrameAction {
    if !dirty {
        FrameAction::Idle
    } else if elapsed_ms >= FRAME_INTERVAL_MS {
        FrameAction::Render
    } else {
        FrameAction::Schedule(FRAME_INTERVAL_MS - elapsed_ms)
    }
}

/// Pure bookkeeping for installed low-level hooks: each type can be installed
/// once, and draining returns every still-installed handle exactly once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HookTracker {
    mouse: Option<usize>,
    keyboard: Option<usize>,
}

impl HookTracker {
    pub fn add_mouse(&mut self, handle: usize) -> bool {
        if self.mouse.is_some() {
            return false;
        }
        self.mouse = Some(handle);
        true
    }

    pub fn add_keyboard(&mut self, handle: usize) -> bool {
        if self.keyboard.is_some() {
            return false;
        }
        self.keyboard = Some(handle);
        true
    }

    pub fn mouse(&self) -> Option<usize> {
        self.mouse
    }

    pub fn keyboard(&self) -> Option<usize> {
        self.keyboard
    }

    pub fn remove_mouse(&mut self) -> Option<usize> {
        self.mouse.take()
    }

    pub fn remove_keyboard(&mut self) -> Option<usize> {
        self.keyboard.take()
    }

    pub fn drain(&mut self) -> Vec<usize> {
        let mut handles = Vec::new();
        if let Some(handle) = self.mouse.take() {
            handles.push(handle);
        }
        if let Some(handle) = self.keyboard.take() {
            handles.push(handle);
        }
        handles
    }

    pub fn is_active(&self) -> bool {
        self.mouse.is_some() || self.keyboard.is_some()
    }
}

/// Darkens BGRA source bytes into a fully opaque BGRA destination buffer.
pub fn dim_bgra(source: &[u8], destination: &mut [u8], percent: u32) {
    let factor = percent.min(100);
    let len = source.len().min(destination.len());
    let mut index = 0usize;
    while index + 4 <= len {
        destination[index] = ((source[index] as u32 * factor) / 100) as u8;
        destination[index + 1] = ((source[index + 1] as u32 * factor) / 100) as u8;
        destination[index + 2] = ((source[index + 2] as u32 * factor) / 100) as u8;
        destination[index + 3] = 255;
        index += 4;
    }
}

/// Fills an axis-aligned rectangle in a top-down BGRA buffer, clipping to the
/// buffer bounds.
pub fn fill_bgra_rect(
    pixels: &mut [u8],
    stride: usize,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    color: Rgb,
) {
    if stride < 4 || width <= 0 || height <= 0 || pixels.len() < stride {
        return;
    }
    let rows = pixels.len() / stride;
    let cols = stride / 4;
    let x0 = x.max(0) as usize;
    let y0 = y.max(0) as usize;
    let x1 = (x.saturating_add(width)).max(0) as usize;
    let y1 = (y.saturating_add(height)).max(0) as usize;
    let x1 = x1.min(cols);
    let y1 = y1.min(rows);
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let pixel = [color.b, color.g, color.r, 255];
    for row in y0..y1 {
        let row_start = row * stride;
        for col in x0..x1 {
            let offset = row_start + col * 4;
            if offset + 4 <= pixels.len() {
                pixels[offset..offset + 4].copy_from_slice(&pixel);
            }
        }
    }
}

static ACTIVE_OVERLAY: AtomicIsize = AtomicIsize::new(0);
static HARMONY_ACTIVE: AtomicBool = AtomicBool::new(false);
static PENDING_MOVE: AtomicI64 = AtomicI64::new(0);
static PICK_POINT: AtomicI64 = AtomicI64::new(0);
static MOVE_POSTED: AtomicBool = AtomicBool::new(false);

pub fn is_active() -> bool {
    ACTIVE_OVERLAY.load(Ordering::SeqCst) != 0
}

/// Asks the visible overlay to close as if cancelled (hotkey pressed again).
pub fn request_cancel() {
    #[cfg(windows)]
    {
        let active = ACTIVE_OVERLAY.load(Ordering::SeqCst);
        if active != 0 {
            unsafe {
                let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                    windows::Win32::Foundation::HWND(active as *mut core::ffi::c_void),
                    WM_APP_OVERLAY_CANCEL,
                    windows::Win32::Foundation::WPARAM(0),
                    windows::Win32::Foundation::LPARAM(0),
                );
            }
        }
    }
}

#[cfg(windows)]
const WM_APP_OVERLAY_MOVE: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 0x20;
#[cfg(windows)]
const WM_APP_OVERLAY_PICK: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 0x21;
#[cfg(windows)]
const WM_APP_OVERLAY_CANCEL: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 0x22;
#[cfg(windows)]
const WM_APP_OVERLAY_CYCLE: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 0x23;
#[cfg(windows)]
const WM_APP_OVERLAY_KEY: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 0x24;

#[cfg(windows)]
pub use platform::pick_once;

#[cfg(windows)]
pub(crate) mod platform {
    use super::*;
    use crate::capture::Frame;
    use crate::color::Rgb;
    use crate::format::{ColorFormat, format_color, format_overlay_value};
    use crate::i18n::{Lang, OVERLAY_COPIED, OVERLAY_COPY_FAILED, OVERLAY_HINT, tr};
    use crate::palettes::PaletteStore;
    use std::ffi::c_void;
    use std::sync::atomic::Ordering;
    use std::time::Instant;
    use windows::Win32::Foundation::{
        COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM,
    };
    use windows::Win32::Graphics::Gdi::{
        AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
        CreateCompatibleDC, CreateDIBSection, CreateFontW, DIB_RGB_COLORS, DRAW_TEXT_FORMAT,
        DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_RIGHT, DT_SINGLELINE, DT_VCENTER, DeleteDC,
        DeleteObject, DrawTextW, GdiFlush, GetDC, HDC, HFONT, HGDIOBJ, ReleaseDC, SelectObject,
        SetBkMode, SetTextColor, TRANSPARENT,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
        GetCursorPos, GetMessageW, GetWindowLongPtrW, HHOOK, HMENU, IDC_CROSS, KBDLLHOOKSTRUCT,
        KillTimer, LoadCursorW, MA_NOACTIVATE, MSLLHOOKSTRUCT, MSG, PostMessageW, PostQuitMessage,
        RegisterClassExW, SW_SHOWNOACTIVATE, SetTimer, SetWindowLongPtrW, SetWindowsHookExW,
        ShowWindow, TranslateMessage, UnhookWindowsHookEx, UpdateLayeredWindow, ULW_ALPHA,
        WH_KEYBOARD_LL, WH_MOUSE_LL, WINDOW_EX_STYLE, WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
        WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, GWLP_USERDATA, WM_ERASEBKGND, WM_KEYDOWN,
        WM_LBUTTONDOWN, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCCREATE,
        WM_RBUTTONDOWN, WM_SYSKEYDOWN, WM_TIMER,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::core::w;

    fn colorref(color: Rgb) -> COLORREF {
        COLORREF(
            u32::from(color.r)
                | (u32::from(color.g) << 8)
                | (u32::from(color.b) << 16),
        )
    }

    pub(crate) fn create_ui_font(height: i32, weight: i32) -> HFONT {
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
                w!("Segoe UI"),
            )
        }
    }

    pub(crate) fn draw_text(
        hdc: HDC,
        font: HFONT,
        text: &str,
        rect: (i32, i32, i32, i32),
        color: Rgb,
        flags: DRAW_TEXT_FORMAT,
    ) {
        if font.0.is_null() {
            return;
        }
        let mut wide: Vec<u16> = text.encode_utf16().collect();
        let mut bounds = RECT {
            left: rect.0,
            top: rect.1,
            right: rect.2,
            bottom: rect.3,
        };
        unsafe {
            let old_font = SelectObject(hdc, HGDIOBJ(font.0));
            let _ = SetBkMode(hdc, TRANSPARENT);
            let _ = SetTextColor(hdc, colorref(color));
            let _ = DrawTextW(hdc, &mut wide, &mut bounds, flags);
            SelectObject(hdc, old_font);
        }
    }

    #[derive(Default)]
    struct HookGuard {
        tracker: HookTracker,
    }

    impl HookGuard {
        fn install(hinstance: HINSTANCE) -> Result<Self, OverlayError> {
            let mouse = unsafe {
                SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook_proc), hinstance, 0)
            }
            .map_err(|error| stage("mouse hook", error.code().0 as u32))?;
            let mut tracker = HookTracker::default();
            if !tracker.add_mouse(mouse.0 as usize) {
                unsafe {
                    let _ = UnhookWindowsHookEx(mouse);
                }
                return Err(stage("mouse hook", 0));
            }
            let mut guard = Self { tracker };
            match unsafe {
                SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook_proc), hinstance, 0)
            } {
                Ok(keyboard) => {
                    if !guard.tracker.add_keyboard(keyboard.0 as usize) {
                        unsafe {
                            let _ = UnhookWindowsHookEx(keyboard);
                        }
                        return Err(stage("keyboard hook", 0));
                    }
                    Ok(guard)
                }
                Err(error) => {
                    let _ = &mut guard;
                    Err(stage("keyboard hook", error.code().0 as u32))
                }
            }
        }
    }

    impl Drop for HookGuard {
        fn drop(&mut self) {
            for handle in self.tracker.drain() {
                unsafe {
                    let _ = UnhookWindowsHookEx(HHOOK(handle as *mut c_void));
                }
            }
        }
    }

    pub(crate) struct LayeredSurface {
        hdc: HDC,
        bitmap: windows::Win32::Graphics::Gdi::HBITMAP,
        old: HGDIOBJ,
        bits: *mut u8,
        width: i32,
        height: i32,
        len: usize,
    }

    impl LayeredSurface {
        pub(crate) fn create(width: i32, height: i32) -> Result<Self, OverlayError> {
            if width <= 0 || height <= 0 {
                return Err(OverlayError::InvalidBounds);
            }
            let hdc = unsafe { CreateCompatibleDC(HDC::default()) };
            if hdc.0.is_null() {
                return Err(stage("memory DC", 0));
            }
            let len = (width as usize)
                .checked_mul(height as usize)
                .and_then(|pixels| pixels.checked_mul(4))
                .ok_or(OverlayError::InvalidBounds)?;
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: width,
                    biHeight: -height,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    biSizeImage: 0,
                    biXPelsPerMeter: 0,
                    biYPelsPerMeter: 0,
                    biClrUsed: 0,
                    biClrImportant: 0,
                },
                ..Default::default()
            };
            let mut bits: *mut c_void = std::ptr::null_mut();
            let bitmap = match unsafe {
                CreateDIBSection(
                    HDC::default(),
                    &info,
                    DIB_RGB_COLORS,
                    &mut bits,
                    windows::Win32::Foundation::HANDLE::default(),
                    0,
                )
            } {
                Ok(bitmap) => bitmap,
                Err(error) => {
                    unsafe {
                        let _ = DeleteDC(hdc);
                    }
                    return Err(stage("create bitmap", error.code().0 as u32));
                }
            };
            if bits.is_null() {
                unsafe {
                    let _ = DeleteObject(HGDIOBJ(bitmap.0));
                    let _ = DeleteDC(hdc);
                }
                return Err(stage("bitmap storage", 0));
            }
            let old = unsafe { SelectObject(hdc, bitmap) };
            Ok(Self {
                hdc,
                bitmap,
                old,
                bits: bits as *mut u8,
                width,
                height,
                len,
            })
        }

        pub(crate) fn pixels(&mut self) -> &mut [u8] {
            unsafe { std::slice::from_raw_parts_mut(self.bits, self.len) }
        }

        pub(crate) fn hdc(&self) -> HDC {
            self.hdc
        }

        pub(crate) fn present(
            &self,
            hwnd: HWND,
            position: (i32, i32),
            size: (i32, i32),
        ) -> Result<(), OverlayError> {
            let screen_dc = unsafe { GetDC(HWND::default()) };
            if screen_dc.0.is_null() {
                return Err(stage("screen DC", 0));
            }
            let destination = POINT {
                x: position.0,
                y: position.1,
            };
            let source = POINT { x: 0, y: 0 };
            let dimensions = SIZE {
                cx: size.0,
                cy: size.1,
            };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let result = unsafe {
                UpdateLayeredWindow(
                    hwnd,
                    screen_dc,
                    Some(&destination),
                    Some(&dimensions),
                    self.hdc,
                    Some(&source),
                    COLORREF(0),
                    Some(&blend),
                    ULW_ALPHA,
                )
            };
            unsafe {
                ReleaseDC(HWND::default(), screen_dc);
            }
            result.map_err(|error| stage("present", error.code().0 as u32))
        }
    }

    impl Drop for LayeredSurface {
        fn drop(&mut self) {
            unsafe {
                SelectObject(self.hdc, self.old);
                let _ = DeleteObject(HGDIOBJ(self.bitmap.0));
                let _ = DeleteDC(self.hdc);
            }
        }
    }

    struct RenderState<'a> {
        copy_status: Option<CopyStatus>,
        pick_result: Option<(SaveOutcome, Option<&'a str>)>,
    }

    struct LoupeSurface {
        surface: LayeredSurface,
        base: Vec<u8>,
        palette: OverlayPalette,
        lang: Lang,
        value_font: HFONT,
        secondary_font: HFONT,
        hint_font: HFONT,
        badge_font: HFONT,
    }

    impl LoupeSurface {
        fn new(palette: OverlayPalette, lang: Lang) -> Result<Self, OverlayError> {
            let surface = LayeredSurface::create(PANEL_W, PANEL_H)?;
            let base = super::build_panel_base(PANEL_W, PANEL_H, palette);
            let value_font = create_ui_font(-20, 700);
            let secondary_font = create_ui_font(-13, 400);
            let hint_font = create_ui_font(-12, 400);
            let badge_font = create_ui_font(-12, 600);
            Ok(Self {
                surface,
                base,
                palette,
                lang,
                value_font,
                secondary_font,
                hint_font,
                badge_font,
            })
        }

        fn render(
            &mut self,
            frame: &Frame,
            cursor: (i32, i32),
            color: Rgb,
            default_format: ColorFormat,
            state: RenderState<'_>,
        ) {
            let RenderState {
                copy_status,
                pick_result,
            } = state;
            let stride = PANEL_W as usize * 4;
            let pixels = self.surface.pixels();
            pixels.copy_from_slice(&self.base);
            let card_offset = (CARD_LEFT, CARD_TOP);

            for grid_y in 0..GRID_CELLS {
                for grid_x in 0..GRID_CELLS {
                    let sample = grid_screen_point(cursor, grid_x, grid_y, GRID_RADIUS);
                    let cell_color = frame.sample_or_black(sample.0, sample.1);
                    let rect =
                        super::cell_rect(grid_x, grid_y).offset(card_offset.0, card_offset.1);
                    fill_bgra_rect(
                        pixels,
                        stride,
                        rect.left,
                        rect.top,
                        rect.width,
                        rect.height,
                        cell_color,
                    );
                }
            }
            super::draw_center_marker(pixels, stride, card_offset, color, self.palette);

            let swatch = super::swatch_rect().offset(card_offset.0, card_offset.1);
            super::draw_rounded_rect_bgra(pixels, stride, swatch, SWATCH_RADIUS, color, 1.0);
            super::draw_rounded_frame_bgra(
                pixels,
                stride,
                swatch,
                SWATCH_RADIUS,
                2,
                crate::look::contrast_text(color),
            );

            let (primary, secondary) = format_overlay_value(color, default_format);
            let mut badge_rect: Option<(Rect, String, Rgb)> = None;
            if let Some((outcome, palette_name)) = pick_result {
                let copy_ok = copy_status == Some(CopyStatus::Copied);
                let copied_value = format_color(color, default_format);
                let text = super::pick_confirmation_text(
                    self.lang,
                    &copied_value,
                    copy_ok,
                    outcome,
                    palette_name,
                );
                let error = !copy_ok || outcome == SaveOutcome::Failed;
                let muted = outcome == SaveOutcome::AlreadyPresent
                    || outcome == SaveOutcome::Full;
                let (background, color_text) = if error {
                    (self.palette.error, self.palette.error_text)
                } else if muted {
                    (
                        mix_color(self.palette.accent, self.palette.card_bg, 0.35),
                        self.palette.accent_text,
                    )
                } else {
                    (self.palette.accent, self.palette.accent_text)
                };
                let pill = Rect {
                    left: PANEL_PAD,
                    top: HINT_TOP - 4,
                    width: CARD_W - PANEL_PAD * 2,
                    height: BADGE_H,
                }
                .offset(card_offset.0, card_offset.1);
                super::draw_rounded_rect_bgra(
                    pixels,
                    stride,
                    pill,
                    BADGE_H / 2,
                    background,
                    1.0,
                );
                badge_rect = Some((pill, text, color_text));
            } else if let Some(status) = copy_status {
                let (background, color_text, text) = match status {
                    CopyStatus::Copied => (
                        self.palette.accent,
                        self.palette.accent_text,
                        tr(self.lang, OVERLAY_COPIED).to_string(),
                    ),
                    CopyStatus::CopyFailed => (
                        self.palette.error,
                        self.palette.error_text,
                        tr(self.lang, OVERLAY_COPY_FAILED).to_string(),
                    ),
                };
                let badge = super::status_badge_rect().offset(card_offset.0, card_offset.1);
                super::draw_rounded_rect_bgra(
                    pixels,
                    stride,
                    badge,
                    BADGE_H / 2,
                    background,
                    1.0,
                );
                badge_rect = Some((badge, text, color_text));
            }

            let hdc = self.surface.hdc;
            let dx = card_offset.0;
            let dy = card_offset.1;
            let mut text_rects = Vec::with_capacity(5);
            if let Some(secondary_text) = secondary.as_deref() {
                let primary_rect = (
                    dx + TEXT_LEFT,
                    dy + SWATCH_TOP + 1,
                    dx + CARD_W - PANEL_PAD,
                    dy + SWATCH_TOP + 26,
                );
                draw_text(
                    hdc,
                    self.value_font,
                    &primary,
                    primary_rect,
                    self.palette.text,
                    DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
                );
                text_rects.push(primary_rect);
                let secondary_rect = (
                    dx + TEXT_LEFT,
                    dy + SWATCH_TOP + 26,
                    dx + CARD_W - PANEL_PAD,
                    dy + SWATCH_TOP + SWATCH_SIZE,
                );
                draw_text(
                    hdc,
                    self.secondary_font,
                    secondary_text,
                    secondary_rect,
                    self.palette.muted_text,
                    DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
                );
                text_rects.push(secondary_rect);
            } else {
                let primary_rect = (
                    dx + TEXT_LEFT,
                    dy + SWATCH_TOP,
                    dx + CARD_W - PANEL_PAD,
                    dy + SWATCH_TOP + SWATCH_SIZE,
                );
                draw_text(
                    hdc,
                    self.value_font,
                    &primary,
                    primary_rect,
                    self.palette.text,
                    DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
                );
                text_rects.push(primary_rect);
            }

            if let Some((badge, text, text_color)) = badge_rect {
                let badge_text_rect = (badge.left, badge.top, badge.right(), badge.bottom());
                draw_text(
                    hdc,
                    self.badge_font,
                    &text,
                    badge_text_rect,
                    text_color,
                    DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
                );
                text_rects.push(badge_text_rect);
            } else {
                let hint_rect = (
                    dx + PANEL_PAD,
                    dy + HINT_TOP,
                    dx + CARD_W - PANEL_PAD,
                    dy + HINT_TOP + HINT_HEIGHT,
                );
                draw_text(
                    hdc,
                    self.hint_font,
                    tr(self.lang, OVERLAY_HINT),
                    hint_rect,
                    self.palette.muted_text,
                    DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
                );
                text_rects.push(hint_rect);
            }

            unsafe {
                let _ = GdiFlush();
            }

            // GDI text may clear the alpha channel; the card is opaque, so
            // restore alpha inside the text rectangles to keep it solid.
            let pixels = self.surface.pixels();
            for (left, top, right, bottom) in text_rects {
                let x0 = left.max(0) as usize;
                let y0 = top.max(0) as usize;
                let x1 = right.clamp(0, PANEL_W) as usize;
                let y1 = bottom.clamp(0, PANEL_H) as usize;
                for row in y0..y1 {
                    let row_start = row * stride;
                    for col in x0..x1 {
                        let offset = row_start + col * 4;
                        if offset + 4 <= pixels.len() {
                            pixels[offset + 3] = 255;
                        }
                    }
                }
            }
        }

        fn present(&self, hwnd: HWND, position: (i32, i32)) -> Result<(), OverlayError> {
            self.surface
                .present(hwnd, position, (PANEL_W, PANEL_H))
        }
    }

    impl Drop for LoupeSurface {
        fn drop(&mut self) {
            for font in [
                self.value_font,
                self.secondary_font,
                self.hint_font,
                self.badge_font,
            ] {
                if !font.0.is_null() {
                    unsafe {
                        let _ = DeleteObject(HGDIOBJ(font.0));
                    }
                }
            }
        }
    }

    struct PalettePanelSurface {
        surface: LayeredSurface,
        base: Vec<u8>,
        palette: OverlayPalette,
        lang: Lang,
        surface_size: (i32, i32),
        title_font: HFONT,
        toast_font: HFONT,
        hint_font: HFONT,
    }

    impl PalettePanelSurface {
        fn new(
            palette: OverlayPalette,
            lang: Lang,
            color_count: usize,
        ) -> Result<Self, OverlayError> {
            let (surface_w, surface_h) = palette_panel_surface_size(color_count);
            let surface = LayeredSurface::create(surface_w, surface_h)?;
            let base = super::build_palette_panel_base(surface_w, surface_h, color_count, palette);
            let title_font = create_ui_font(-12, 600);
            let toast_font = create_ui_font(-12, 600);
            let hint_font = create_ui_font(-11, 400);
            Ok(Self {
                surface,
                base,
                palette,
                lang,
                surface_size: (surface_w, surface_h),
                title_font,
                toast_font,
                hint_font,
            })
        }

        fn render(
            &mut self,
            view: &ActivePaletteView,
            page: usize,
            selection: Option<usize>,
            hover: &PalettePanelHover,
            toast: Option<&PaletteToast>,
        ) {
            let count = view.colors.len().min(PANEL_MAX_SWATCHES);
            let (surface_w, surface_h) = self.surface_size;
            let stride = surface_w as usize * 4;
            let card_offset = (PANEL_SHADOW_MARGIN, PANEL_SHADOW_MARGIN);
            let palette = self.palette;
            self.surface.pixels().copy_from_slice(&self.base);
            {
                let pixels = self.surface.pixels();
                let start = page.saturating_mul(PANEL_PAGE_SIZE);
                let end = (start + PANEL_PAGE_SIZE).min(count);
                for index in start..end {
                    let Some(tile_color) = view.colors.get(index).copied() else {
                        break;
                    };
                    let Some(tile) = palette_panel_tile_rect(count, index) else {
                        continue;
                    };
                    let rect = tile.offset(card_offset.0, card_offset.1);
                    let is_hovered = hover.hovered == Some(index);
                    let is_pressed = hover.pressed == Some(index);
                    let is_selected = selection == Some(index);
                    let fill =
                        palette_panel_swatch_fill(tile_color, is_hovered, is_pressed);
                    draw_rounded_rect_bgra(
                        pixels,
                        stride,
                        rect,
                        PANEL_TILE_RADIUS,
                        fill,
                        1.0,
                    );
                    let base_border = mix_color(
                        crate::look::contrast_text(tile_color),
                        palette.card_bg,
                        0.55,
                    );
                    draw_rounded_frame_bgra(
                        pixels,
                        stride,
                        rect,
                        PANEL_TILE_RADIUS,
                        1,
                        base_border,
                    );
                    if is_selected {
                        let (accent_ring, contrast_ring) =
                            palette_panel_selection_ring(palette.accent, tile_color);
                        let outer = rect.inflate(1);
                        draw_rounded_frame_bgra(
                            pixels,
                            stride,
                            outer,
                            PANEL_TILE_RADIUS + 1,
                            2,
                            accent_ring,
                        );
                        draw_rounded_frame_bgra(
                            pixels,
                            stride,
                            rect,
                            PANEL_TILE_RADIUS,
                            1,
                            contrast_ring,
                        );
                    }
                    if let Some((ring_color, ring_width)) =
                        palette_panel_swatch_ring(palette.accent, is_hovered, is_pressed)
                    {
                        draw_rounded_frame_bgra(
                            pixels,
                            stride,
                            rect,
                            PANEL_TILE_RADIUS,
                            ring_width,
                            ring_color,
                        );
                    }
                }
                if let Some(toast) = toast {
                    let pill =
                        palette_panel_status_rect(count).offset(card_offset.0, card_offset.1);
                    let background = if toast.is_error() {
                        palette.error
                    } else {
                        palette.accent
                    };
                    draw_rounded_rect_bgra(
                        pixels,
                        stride,
                        pill,
                        PANEL_STATUS_H / 2,
                        background,
                        1.0,
                    );
                }
            }

            let hdc = self.surface.hdc();
            let mut text_rects: Vec<(i32, i32, i32, i32)> = Vec::with_capacity(5);
            let hover_hex = palette_panel_hover_hex(view, hover.hovered);
            let title = palette_panel_title_text(self.lang, &view.name, hover_hex.as_deref());
            let title_rect = palette_panel_title_rect(count).offset(card_offset.0, card_offset.1);
            let title_bounds = (
                title_rect.left,
                title_rect.top,
                title_rect.right(),
                title_rect.bottom(),
            );
            draw_text(
                hdc,
                self.title_font,
                &title,
                title_bounds,
                palette.text,
                DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
            );
            text_rects.push(title_bounds);

            if let Some(page_text) =
                palette_panel_page_text(self.lang, page, palette_panel_page_count(count))
                && let Some(page_rect) = palette_panel_page_rect(count)
            {
                let rect = page_rect.offset(card_offset.0, card_offset.1);
                let bounds = (rect.left, rect.top, rect.right(), rect.bottom());
                draw_text(
                    hdc,
                    self.title_font,
                    &page_text,
                    bounds,
                    palette.muted_text,
                    DT_RIGHT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
                );
                text_rects.push(bounds);
            }

            if count == 0 {
                let empty = palette_panel_empty_rect().offset(card_offset.0, card_offset.1);
                let empty_bounds = (empty.left, empty.top, empty.right(), empty.bottom());
                draw_text(
                    hdc,
                    self.hint_font,
                    tr(self.lang, crate::i18n::OVERLAY_PALETTE_EMPTY),
                    empty_bounds,
                    palette.muted_text,
                    DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
                );
                text_rects.push(empty_bounds);
            }

            if let Some(toast) = toast {
                let pill =
                    palette_panel_status_rect(count).offset(card_offset.0, card_offset.1);
                let (foreground, font) = if toast.is_error() {
                    (palette.error_text, self.toast_font)
                } else {
                    (palette.accent_text, self.toast_font)
                };
                let pill_bounds = (pill.left, pill.top, pill.right(), pill.bottom());
                draw_text(
                    hdc,
                    font,
                    toast.text(),
                    pill_bounds,
                    foreground,
                    DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
                );
                text_rects.push(pill_bounds);
            }

            let hint = palette_panel_hint_rect(count).offset(card_offset.0, card_offset.1);
            let hint_bounds = (hint.left, hint.top, hint.right(), hint.bottom());
            draw_text(
                hdc,
                self.hint_font,
                tr(self.lang, crate::i18n::OVERLAY_PALETTE_HINT),
                hint_bounds,
                palette.muted_text,
                DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
            );
            text_rects.push(hint_bounds);

            unsafe {
                let _ = GdiFlush();
            }
            let pixels = self.surface.pixels();
            for (left, top, right, bottom) in text_rects {
                let x0 = left.max(0) as usize;
                let y0 = top.max(0) as usize;
                let x1 = right.clamp(0, surface_w) as usize;
                let y1 = bottom.clamp(0, surface_h) as usize;
                for row in y0..y1 {
                    let row_start = row * stride;
                    for col in x0..x1 {
                        let offset = row_start + col * 4;
                        if offset + 4 <= pixels.len() {
                            pixels[offset + 3] = 255;
                        }
                    }
                }
            }
        }

        fn present(
            &self,
            hwnd: HWND,
            position: (i32, i32),
        ) -> Result<(), OverlayError> {
            self.surface.present(hwnd, position, self.surface_size)
        }
    }

    impl Drop for PalettePanelSurface {
        fn drop(&mut self) {
            for font in [self.title_font, self.toast_font, self.hint_font] {
                if !font.0.is_null() {
                    unsafe {
                        let _ = DeleteObject(HGDIOBJ(font.0));
                    }
                }
            }
        }
    }

    struct HarmonyPanelSurface {
        surface: LayeredSurface,
        base: Vec<u8>,
        palette: OverlayPalette,
        lang: Lang,
        title_font: HFONT,
        detail_font: HFONT,
        small_font: HFONT,
        badge_font: HFONT,
        hint_font: HFONT,
    }

    impl HarmonyPanelSurface {
        fn new(palette: OverlayPalette, lang: Lang) -> Result<Self, OverlayError> {
            let surface = LayeredSurface::create(HARMONY_SURFACE_W, HARMONY_SURFACE_H)?;
            let base = super::build_harmony_panel_base(palette);
            let title_font = create_ui_font(-12, 700);
            let detail_font = create_ui_font(-12, 600);
            let small_font = create_ui_font(-10, 400);
            let badge_font = create_ui_font(-10, 700);
            let hint_font = create_ui_font(-11, 400);
            Ok(Self {
                surface,
                base,
                palette,
                lang,
                title_font,
                detail_font,
                small_font,
                badge_font,
                hint_font,
            })
        }

        #[allow(clippy::too_many_lines)]
        fn render(
            &mut self,
            state: &HarmonyState,
            hover: &HarmonyHover,
            toast: Option<&PaletteToast>,
            target_name: &str,
        ) {
            let stride = HARMONY_SURFACE_W as usize * 4;
            let card_offset = (HARMONY_SHADOW_MARGIN, HARMONY_SHADOW_MARGIN);
            let palette = self.palette;
            let scheme = state.scheme();
            let tokens = state.tokens();
            let scheme_index = HarmonyScheme::ALL
                .iter()
                .position(|&candidate| candidate == scheme)
                .unwrap_or(0);
            let rects = harmony_token_rects(tokens, scheme);
            let selected = state.selected_index();
            let mut badge_jobs: Vec<(String, Rect)> = Vec::new();
            let mut label_jobs: Vec<(String, String, Rect)> = Vec::new();
            self.surface.pixels().copy_from_slice(&self.base);
            {
                let pixels = self.surface.pixels();
                // Scheme selector strip (decorative position indicator;
                // Tab/wheel change the scheme).
                let strip_top = HARMONY_PAD_TOP + HARMONY_HEADER_H + HARMONY_STRIP_GAP;
                for segment in 0..HarmonyScheme::ALL.len() {
                    let rect = Rect {
                        left: HARMONY_PAD_X
                            + segment as i32
                                * (HARMONY_STRIP_SEGMENT_W + HARMONY_STRIP_GAP_X),
                        top: strip_top,
                        width: HARMONY_STRIP_SEGMENT_W,
                        height: HARMONY_STRIP_H,
                    }
                    .offset(card_offset.0, card_offset.1);
                    let color = if segment == scheme_index {
                        palette.accent
                    } else {
                        palette.grid_separator
                    };
                    draw_rounded_rect_bgra(pixels, stride, rect, 4, color, 1.0);
                }

                // Ring arc + connector spokes behind the tokens.
                if harmony_layout_kind(scheme) == HarmonyLayoutKind::RadialRing
                    && tokens.len() > 1
                {
                    let (rx, ry) = harmony_ring_center();
                    let center = (
                        card_offset.0 as f32 + rx as f32,
                        card_offset.1 as f32 + ry as f32,
                    );
                    let radius = HARMONY_RING_RADIUS as f32;
                    const SEGMENTS: usize = 64;
                    for step in 0..SEGMENTS {
                        let a0 = std::f32::consts::TAU * step as f32 / SEGMENTS as f32;
                        let a1 = std::f32::consts::TAU * (step + 1) as f32 / SEGMENTS as f32;
                        let from = (center.0 + radius * a0.cos(), center.1 + radius * a0.sin());
                        let to = (center.0 + radius * a1.cos(), center.1 + radius * a1.sin());
                        draw_line_bgra(
                            pixels,
                            stride,
                            from,
                            to,
                            1.0,
                            palette.divider,
                            0.55,
                        );
                    }
                    for (index, token) in tokens.iter().enumerate().skip(1) {
                        let (tx, ty) = harmony_ring_token_center(index, token);
                        let to = (
                            card_offset.0 as f32 + tx as f32,
                            card_offset.1 as f32 + ty as f32,
                        );
                        draw_line_bgra(
                            pixels,
                            stride,
                            center,
                            to,
                            1.0,
                            palette.divider,
                            0.65,
                        );
                    }
                }

                // Token swatches + contrast badges.
                for (index, token) in tokens.iter().enumerate() {
                    let Some(rect) = rects.get(index).copied() else {
                        continue;
                    };
                    let surface_rect = rect.offset(card_offset.0, card_offset.1);
                    let is_hovered = hover.hovered == Some(index);
                    let is_pressed = hover.pressed == Some(index);
                    let is_selected = selected == Some(index);
                    let radius = if harmony_layout_kind(scheme) == HarmonyLayoutKind::RadialRing
                        && index == 0
                    {
                        16
                    } else {
                        10
                    };
                    let fill = palette_panel_swatch_fill(token.rgb, is_hovered, is_pressed);
                    draw_rounded_rect_bgra(pixels, stride, surface_rect, radius, fill, 1.0);
                    let border = mix_color(contrast_text(token.rgb), palette.card_bg, 0.55);
                    draw_rounded_frame_bgra(pixels, stride, surface_rect, radius, 1, border);
                    if is_selected {
                        let (accent_ring, contrast_ring) =
                            palette_panel_selection_ring(palette.accent, token.rgb);
                        draw_rounded_frame_bgra(
                            pixels,
                            stride,
                            surface_rect.inflate(1),
                            radius + 1,
                            2,
                            accent_ring,
                        );
                        draw_rounded_frame_bgra(
                            pixels,
                            stride,
                            surface_rect,
                            radius,
                            1,
                            contrast_ring,
                        );
                    }
                    if let Some((ring_color, ring_width)) =
                        palette_panel_swatch_ring(palette.accent, is_hovered, is_pressed)
                    {
                        draw_rounded_frame_bgra(
                            pixels,
                            stride,
                            surface_rect,
                            radius,
                            ring_width,
                            ring_color,
                        );
                    }
                    if let Some(ratio) = token.contrast_ratio {
                        let badge = Rect {
                            left: surface_rect.left + 6,
                            top: surface_rect.bottom() - 23,
                            width: surface_rect.width - 12,
                            height: 17,
                        };
                        draw_rounded_rect_bgra(pixels, stride, badge, 8, palette.card_bg, 0.88);
                        badge_jobs.push((harmony_contrast_badge(ratio, self.lang), badge));
                    }
                    if let Some(label_rect) = harmony_token_label_rect(tokens, scheme, index) {
                        label_jobs.push((
                            harmony_role_label(self.lang, token.role).to_string(),
                            token.hex.clone(),
                            label_rect.offset(card_offset.0, card_offset.1),
                        ));
                    }
                }

                if let Some(toast) = toast {
                    let pill = Rect {
                        left: HARMONY_PAD_X,
                        top: HARMONY_TOAST_TOP,
                        width: HARMONY_CARD_W - HARMONY_PAD_X * 2,
                        height: HARMONY_TOAST_H,
                    }
                    .offset(card_offset.0, card_offset.1);
                    let background = if toast.is_error() {
                        palette.error
                    } else {
                        palette.accent
                    };
                    draw_rounded_rect_bgra(
                        pixels,
                        stride,
                        pill,
                        HARMONY_TOAST_H / 2,
                        background,
                        1.0,
                    );
                }
            }

            let hdc = self.surface.hdc;
            let dx = card_offset.0;
            let dy = card_offset.1;
            let mut text_rects: Vec<(i32, i32, i32, i32)> = Vec::new();

            let scheme_rect = (
                dx + HARMONY_PAD_X,
                dy + HARMONY_PAD_TOP,
                dx + HARMONY_PAD_X + 240,
                dy + HARMONY_PAD_TOP + HARMONY_HEADER_H,
            );
            draw_text(
                hdc,
                self.title_font,
                &harmony_scheme_header_text(self.lang, scheme),
                scheme_rect,
                palette.text,
                DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
            );
            text_rects.push(scheme_rect);

            let target_text = crate::i18n::tr_fmt(
                self.lang,
                crate::i18n::OVERLAY_PALETTE_TARGET_FORMAT,
                target_name,
            );
            let target_rect = (
                dx + HARMONY_PAD_X + 248,
                dy + HARMONY_PAD_TOP,
                dx + HARMONY_CARD_W - HARMONY_PAD_X,
                dy + HARMONY_PAD_TOP + HARMONY_HEADER_H,
            );
            draw_text(
                hdc,
                self.hint_font,
                &target_text,
                target_rect,
                palette.muted_text,
                DT_RIGHT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
            );
            text_rects.push(target_rect);

            let detail_index = hover.hovered.or(selected);
            let details = detail_index
                .and_then(|index| tokens.get(index))
                .map(|token| harmony_details_text(self.lang, token))
                .unwrap_or_default();
            let detail_rect = (
                dx + HARMONY_PAD_X,
                dy + HARMONY_DETAILS_TOP,
                dx + HARMONY_CARD_W - HARMONY_PAD_X,
                dy + HARMONY_DETAILS_TOP + HARMONY_DETAILS_H,
            );
            draw_text(
                hdc,
                self.detail_font,
                &details,
                detail_rect,
                palette.text,
                DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
            );
            text_rects.push(detail_rect);

            for (text, badge) in &badge_jobs {
                let bounds = (badge.left, badge.top, badge.right(), badge.bottom());
                draw_text(
                    hdc,
                    self.badge_font,
                    text,
                    bounds,
                    palette.text,
                    DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
                );
                text_rects.push(bounds);
            }
            for (role, hex, label) in &label_jobs {
                let half = (label.height / 2).max(1);
                let line1 = (
                    label.left,
                    label.top,
                    label.right(),
                    label.top + half,
                );
                let line2 = (
                    label.left,
                    label.top + half,
                    label.right(),
                    label.bottom(),
                );
                draw_text(
                    hdc,
                    self.small_font,
                    role,
                    line1,
                    palette.text,
                    DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
                );
                draw_text(
                    hdc,
                    self.small_font,
                    hex,
                    line2,
                    palette.muted_text,
                    DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
                );
                text_rects.push(line1);
                text_rects.push(line2);
            }

            if let Some(toast) = toast {
                let pill = Rect {
                    left: HARMONY_PAD_X,
                    top: HARMONY_TOAST_TOP,
                    width: HARMONY_CARD_W - HARMONY_PAD_X * 2,
                    height: HARMONY_TOAST_H,
                }
                .offset(dx, dy);
                let bounds = (pill.left, pill.top, pill.right(), pill.bottom());
                let foreground = if toast.is_error() {
                    palette.error_text
                } else {
                    palette.accent_text
                };
                draw_text(
                    hdc,
                    self.detail_font,
                    toast.text(),
                    bounds,
                    foreground,
                    DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
                );
                text_rects.push(bounds);
            }

            let hint_rect = (
                dx + HARMONY_PAD_X,
                dy + HARMONY_HINT_TOP,
                dx + HARMONY_CARD_W - HARMONY_PAD_X,
                dy + HARMONY_HINT_TOP + HARMONY_HINT_H,
            );
            draw_text(
                hdc,
                self.hint_font,
                tr(self.lang, crate::i18n::OVERLAY_HARMONY_HINT),
                hint_rect,
                palette.muted_text,
                DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
            );
            text_rects.push(hint_rect);

            unsafe {
                let _ = GdiFlush();
            }
            let pixels = self.surface.pixels();
            for (left, top, right, bottom) in text_rects {
                let x0 = left.max(0) as usize;
                let y0 = top.max(0) as usize;
                let x1 = right.clamp(0, HARMONY_SURFACE_W) as usize;
                let y1 = bottom.clamp(0, HARMONY_SURFACE_H) as usize;
                for row in y0..y1 {
                    let row_start = row * stride;
                    for col in x0..x1 {
                        let offset = row_start + col * 4;
                        if offset + 4 <= pixels.len() {
                            pixels[offset + 3] = 255;
                        }
                    }
                }
            }
        }

        fn present(&self, hwnd: HWND, position: (i32, i32)) -> Result<(), OverlayError> {
            self.surface
                .present(hwnd, position, (HARMONY_SURFACE_W, HARMONY_SURFACE_H))
        }
    }

    impl Drop for HarmonyPanelSurface {
        fn drop(&mut self) {
            for font in [
                self.title_font,
                self.detail_font,
                self.small_font,
                self.badge_font,
                self.hint_font,
            ] {
                if !font.0.is_null() {
                    unsafe {
                        let _ = DeleteObject(HGDIOBJ(font.0));
                    }
                }
            }
        }
    }

    type PanelRenderKey = (
        ActivePaletteView,
        usize,
        Option<usize>,
        PalettePanelHover,
        Option<PaletteToast>,
    );

    type HarmonyRenderKey = (
        Rgb,
        HarmonyScheme,
        usize,
        HarmonyHover,
        Option<PaletteToast>,
        String,
    );

    struct OverlayRuntime {
        frame: Frame,
        virtual_rect: Rect,
        dim_hwnd: HWND,
        loupe_hwnd: HWND,
        panel_hwnd: HWND,
        dim_surface: LayeredSurface,
        loupe_surface: LoupeSurface,
        hooks: Option<HookGuard>,
        pending_cursor: (i32, i32),
        rendered_cursor: (i32, i32),
        loupe_position: (i32, i32),
        panel_surface: Option<PalettePanelSurface>,
        panel_rendered: Option<PanelRenderKey>,
        panel_position: (i32, i32),
        panel_visible: bool,
        panel_work: Rect,
        panel_view: ActivePaletteView,
        panel_page: usize,
        panel_selected: Option<usize>,
        panel_hover: PalettePanelHover,
        last_copied_palette_swatch: Option<Rgb>,
        panel_pointer_inside: bool,
        mode: OverlayMode,
        harmony_state: Option<HarmonyState>,
        harmony_hover: HarmonyHover,
        harmony_surface: Option<HarmonyPanelSurface>,
        harmony_rendered: Option<HarmonyRenderKey>,
        last_render: Instant,
        timer_active: bool,
        default_format: ColorFormat,
        palettes: PaletteStore,
        display_color: Rgb,
        copy_status: Option<CopyStatus>,
        save_result: Option<(SaveOutcome, String)>,
        confirmation: ConfirmState,
        outcome: Option<PickOutcome>,
        done: bool,
        palette_toast: Option<PaletteToast>,
        toast_timer_active: bool,
        history: crate::history::History,
    }

    impl OverlayRuntime {
        fn stop_timer(&mut self) {
            if self.timer_active {
                unsafe {
                    let _ = KillTimer(self.dim_hwnd, TIMER_ID);
                }
                self.timer_active = false;
            }
        }

        fn stop_confirmation_timer(&mut self) {
            if !self.dim_hwnd.0.is_null() {
                unsafe {
                    let _ = KillTimer(self.dim_hwnd, CONFIRM_TIMER_ID);
                }
            }
        }

        fn stop_toast_timer(&mut self) {
            if !self.dim_hwnd.0.is_null() {
                unsafe {
                    let _ = KillTimer(self.dim_hwnd, PALETTE_TOAST_TIMER_ID);
                }
            }
            self.toast_timer_active = false;
        }

        fn arm_toast_timer(&mut self) {
            self.stop_toast_timer();
            if !self.dim_hwnd.0.is_null() {
                let timer =
                    unsafe { SetTimer(self.dim_hwnd, PALETTE_TOAST_TIMER_ID, PALETTE_TOAST_MS, None) };
                self.toast_timer_active = timer != 0;
            }
        }

        fn current_view(&self) -> ActivePaletteView {
            active_palette_view(&self.palettes).unwrap_or_default()
        }

        fn reset_panel_selection(&mut self, view: ActivePaletteView) {
            self.panel_view = view;
            self.panel_selected = if self.panel_view.colors.is_empty() {
                None
            } else {
                Some(0)
            };
            self.panel_page = 0;
            self.panel_hover.reset();
            self.last_copied_palette_swatch = None;
        }

        fn tick(&mut self) {
            if self.confirmation.active {
                self.stop_timer();
                return;
            }
            let elapsed = self
                .last_render
                .elapsed()
                .as_millis()
                .min(u32::MAX as u128) as u32;
            let dirty = self.pending_cursor != self.rendered_cursor;
            match frame_action(elapsed, dirty) {
                FrameAction::Idle => self.stop_timer(),
                FrameAction::Render => {
                    self.stop_timer();
                    self.render_now();
                }
                FrameAction::Schedule(ms) => {
                    if !self.timer_active {
                        unsafe {
                            let _ = SetTimer(self.dim_hwnd, TIMER_ID, ms.max(1), None);
                        }
                        self.timer_active = true;
                    }
                }
            }
        }

        fn redraw(&mut self, reposition: bool) {
            if reposition {
                let reservation = if self.mode == OverlayMode::Harmony {
                    harmony_panel_reservation(self.panel_work)
                } else {
                    let count = self
                        .panel_view
                        .colors
                        .len()
                        .min(PANEL_MAX_SWATCHES);
                    palette_panel_reservation(self.panel_work, count)
                };
                self.loupe_position = clamp_loupe_position_avoiding_panel(
                    self.rendered_cursor,
                    (PANEL_W, PANEL_H),
                    self.virtual_rect,
                    LOUPE_GAP,
                    Some(reservation),
                );
            }
            let pick_owned = self.save_result.clone();
            let pick_ref = pick_owned.as_ref().map(|(outcome, name)| {
                (
                    *outcome,
                    if name.is_empty() {
                        None
                    } else {
                        Some(name.as_str())
                    },
                )
            });
            self.loupe_surface.render(
                &self.frame,
                self.rendered_cursor,
                self.display_color,
                self.default_format,
                RenderState {
                    copy_status: self.copy_status,
                    pick_result: pick_ref,
                },
            );
            if !self.loupe_hwnd.0.is_null() {
                let _ = self
                    .loupe_surface
                    .present(self.loupe_hwnd, self.loupe_position);
            }
            self.last_render = Instant::now();
        }

        fn update_panel_hover(&mut self, point: (i32, i32)) -> bool {
            let count = self.panel_view.colors.len().min(PANEL_MAX_SWATCHES);
            self.panel_hover.update_hover(
                point,
                self.panel_position,
                count,
                self.panel_page,
            )
        }

        fn update_panel(&mut self) {
            if self.mode == OverlayMode::Harmony {
                self.update_harmony_panel();
            } else {
                self.update_palette_panel();
            }
        }

        fn update_palette_panel(&mut self) {
            let view = self.current_view();
            let count = view.colors.len().min(PANEL_MAX_SWATCHES);
            if self.panel_view != view {
                let next = view;
                self.reset_panel_selection(next);
            } else {
                if self.panel_selected.is_some_and(|index| index >= count) {
                    self.panel_selected = if count > 0 { Some(0) } else { None };
                    self.panel_page = 0;
                    self.panel_hover.reset();
                } else if self.panel_selected.is_none() && count > 0 {
                    self.panel_selected = Some(0);
                }
                if let Some(index) = self.panel_selected {
                    self.panel_page = palette_panel_page_for_index(index);
                }
                let page_count = palette_panel_page_count(count);
                if self.panel_page >= page_count {
                    self.panel_page = page_count - 1;
                }
            }
            let view = self.panel_view.clone();
            let position = palette_panel_surface_position(self.panel_work, count);
            let expected_size = palette_panel_surface_size(count);
            let key = (
                view.clone(),
                self.panel_page,
                self.panel_selected,
                self.panel_hover,
                self.palette_toast.clone(),
            );
            let surface_stale = self
                .panel_surface
                .as_ref()
                .map(|surface| surface.surface_size != expected_size)
                .unwrap_or(true);
            let key_changed = self.panel_rendered.as_ref() != Some(&key);
            if surface_stale || self.panel_surface.is_none() {
                let palette = self.loupe_surface.palette;
                let lang = self.loupe_surface.lang;
                match PalettePanelSurface::new(palette, lang, count) {
                    Ok(mut surface) => {
                        surface.render(
                            &view,
                            self.panel_page,
                            self.panel_selected,
                            &self.panel_hover,
                            self.palette_toast.as_ref(),
                        );
                        if !self.panel_hwnd.0.is_null() {
                            if let Err(error) =
                                surface.present(self.panel_hwnd, position)
                            {
                                eprintln!("mrpicker: palette panel present failed: {error}");
                            }
                            if !self.panel_visible {
                                unsafe {
                                    let _ = ShowWindow(self.panel_hwnd, SW_SHOWNOACTIVATE);
                                }
                                self.panel_visible = true;
                            }
                        }
                        self.panel_surface = Some(surface);
                    }
                    Err(error) => eprintln!("mrpicker: palette panel failed: {error}"),
                }
            } else if (key_changed || position != self.panel_position)
                && let Some(surface) = self.panel_surface.as_mut()
            {
                if key_changed {
                    surface.render(
                        &view,
                        self.panel_page,
                        self.panel_selected,
                        &self.panel_hover,
                        self.palette_toast.as_ref(),
                    );
                }
                if !self.panel_hwnd.0.is_null() {
                    if let Err(error) = surface.present(self.panel_hwnd, position) {
                        eprintln!("mrpicker: palette panel present failed: {error}");
                    }
                    if !self.panel_visible {
                        unsafe {
                            let _ = ShowWindow(self.panel_hwnd, SW_SHOWNOACTIVATE);
                        }
                        self.panel_visible = true;
                    }
                }
            }
            self.panel_position = position;
            self.panel_rendered = Some(key);
        }

        fn update_harmony_panel(&mut self) {
            let Some(state) = self.harmony_state.as_ref() else {
                return;
            };
            let palette = self.loupe_surface.palette;
            let lang = self.loupe_surface.lang;
            let position = harmony_panel_surface_position(self.panel_work);
            let target_name = self
                .palettes
                .active_palette()
                .map(|palette| palette.name.clone())
                .unwrap_or_default();
            let key = (
                state.base(),
                state.scheme(),
                state.selected_index().unwrap_or(0),
                self.harmony_hover,
                self.palette_toast.clone(),
                target_name.clone(),
            );
            let key_changed = self.harmony_rendered.as_ref() != Some(&key);
            if self.harmony_surface.is_none() {
                match HarmonyPanelSurface::new(palette, lang) {
                    Ok(mut surface) => {
                        surface.render(
                            state,
                            &self.harmony_hover,
                            self.palette_toast.as_ref(),
                            &target_name,
                        );
                        if !self.panel_hwnd.0.is_null() {
                            if let Err(error) = surface.present(self.panel_hwnd, position) {
                                eprintln!("mrpicker: harmony panel present failed: {error}");
                            }
                            if !self.panel_visible {
                                unsafe {
                                    let _ = ShowWindow(self.panel_hwnd, SW_SHOWNOACTIVATE);
                                }
                                self.panel_visible = true;
                            }
                        }
                        self.harmony_surface = Some(surface);
                    }
                    Err(error) => eprintln!("mrpicker: harmony panel failed: {error}"),
                }
            } else if (key_changed || position != self.panel_position)
                && let Some(surface) = self.harmony_surface.as_mut()
            {
                if key_changed {
                    surface.render(
                        state,
                        &self.harmony_hover,
                        self.palette_toast.as_ref(),
                        &target_name,
                    );
                }
                if !self.panel_hwnd.0.is_null() {
                    if let Err(error) = surface.present(self.panel_hwnd, position) {
                        eprintln!("mrpicker: harmony panel present failed: {error}");
                    }
                    if !self.panel_visible {
                        unsafe {
                            let _ = ShowWindow(self.panel_hwnd, SW_SHOWNOACTIVATE);
                        }
                        self.panel_visible = true;
                    }
                }
            }
            self.panel_position = position;
            self.harmony_rendered = Some(key);
        }

        fn render_now(&mut self) {
            let cursor = self.pending_cursor;
            let color = self.frame.sample_or_black(cursor.0, cursor.1);
            self.rendered_cursor = cursor;
            self.display_color = color;
            self.copy_status = None;
            self.save_result = None;
            self.redraw(true);
        }

        fn copy_color(&self, color: Rgb) -> bool {
            let label = format_color(color, self.default_format);
            match crate::clipboard::write_text(&label) {
                Ok(()) => true,
                Err(error) => {
                    eprintln!("mrpicker: clipboard copy failed: {error}");
                    false
                }
            }
        }

        fn arm_confirmation(&mut self, duration_ms: u32) {
            self.stop_confirmation_timer();
            let timer = unsafe {
                SetTimer(self.dim_hwnd, CONFIRM_TIMER_ID, duration_ms, None)
            };
            if timer == 0 {
                self.confirmation.end();
                self.done = true;
            }
        }

        fn cancel(&mut self) {
            self.stop_toast_timer();
            self.palette_toast = None;
            if self.confirmation.active {
                self.stop_confirmation_timer();
                self.confirmation.end();
                self.done = true;
            } else {
                if self.outcome.is_none() {
                    self.outcome = Some(PickOutcome::Cancelled);
                }
                self.done = true;
            }
        }

        fn finish_confirmation(&mut self) {
            self.stop_confirmation_timer();
            self.confirmation.end();
            self.done = true;
        }

        fn copy_palette_color(&mut self, rgb: Rgb) {
            let label = format_color(rgb, self.default_format);
            let copied = match crate::clipboard::write_text(&label) {
                Ok(()) => true,
                Err(error) => {
                    eprintln!("mrpicker: clipboard copy failed: {error}");
                    false
                }
            };
            let lang = self.loupe_surface.lang;
            let outcome = apply_palette_copy(
                &mut self.history,
                copied,
                rgb,
                self.default_format,
                lang,
                crate::history::save,
            );
            if outcome.persist_failed {
                eprintln!("mrpicker: could not save history");
            }
            self.palette_toast = Some(outcome.toast);
            self.arm_toast_timer();
            self.update_panel();
        }

        fn copy_palette_index(&mut self, index: usize, select: bool) {
            let Some(color) = self.panel_view.colors.get(index).copied() else {
                return;
            };
            self.last_copied_palette_swatch = Some(color);
            if select {
                self.panel_selected = Some(index);
                self.panel_page = palette_panel_page_for_index(index);
                self.panel_hover.reset();
            }
            self.copy_palette_color(color);
        }

        fn move_panel_selection(&mut self, movement: SelectionMove) {
            let count = self.panel_view.colors.len().min(PANEL_MAX_SWATCHES);
            let next = move_palette_selection(self.panel_selected, movement, count);
            if next != self.panel_selected {
                self.panel_selected = next;
                self.last_copied_palette_swatch = next
                    .and_then(|index| self.panel_view.colors.get(index))
                    .copied();
                self.panel_page = next
                    .map(palette_panel_page_for_index)
                    .unwrap_or(0);
                self.panel_hover.on_pointer_leave();
                self.update_panel();
            }
        }

        fn update_panel_pointer_state(&mut self, point: (i32, i32)) {
            let count = self.panel_view.colors.len().min(PANEL_MAX_SWATCHES);
            let position = palette_panel_surface_position(self.panel_work, count);
            let card = palette_panel_card_screen_rect(position, count);
            let inside = card.contains(point.0, point.1);
            self.panel_pointer_inside = inside;
            if !inside {
                self.last_copied_palette_swatch = None;
            }
        }

        fn update_harmony_hover(&mut self, point: (i32, i32)) -> bool {
            let Some(state) = self.harmony_state.as_ref() else {
                return false;
            };
            let tokens = &state.tokens;
            let scheme = state.scheme;
            self.harmony_hover
                .update_hover(point, self.panel_position, tokens, scheme)
        }

        fn resolve_base_for_harmony(&self) -> Rgb {
            let input = HarmonyBaseInput {
                picked_confirmation: self
                    .confirmation
                    .active
                    .then_some(self.display_color),
                hovered_swatch: self
                    .panel_hover
                    .hovered
                    .and_then(|index| self.panel_view.colors.get(index).copied()),
                panel_pointer_inside: self.panel_pointer_inside,
                selected_swatch: self
                    .panel_selected
                    .and_then(|index| self.panel_view.colors.get(index).copied()),
                last_copied_swatch: self.last_copied_palette_swatch,
                live_color: self.display_color,
            };
            resolve_harmony_base(&input).0
        }

        fn enter_harmony(&mut self) {
            let base = self.resolve_base_for_harmony();
            let was_confirmation = self.confirmation.active;
            if was_confirmation {
                self.stop_confirmation_timer();
                self.confirmation.end();
                self.copy_status = None;
                self.save_result = None;
            }
            self.stop_toast_timer();
            self.palette_toast = None;
            if let Some(state) = self.harmony_state.as_mut() {
                state.set_base(base);
            } else {
                self.harmony_state = Some(HarmonyState::new(base, HarmonyScheme::Complementary));
            }
            self.mode = OverlayMode::Harmony;
            HARMONY_ACTIVE.store(true, Ordering::SeqCst);
            self.harmony_hover.reset();
            self.panel_rendered = None;
            self.harmony_rendered = None;
            self.update_panel();
            self.redraw(true);
        }

        fn exit_harmony(&mut self) {
            self.mode = OverlayMode::Picker;
            HARMONY_ACTIVE.store(false, Ordering::SeqCst);
            self.harmony_hover.reset();
            self.stop_toast_timer();
            self.palette_toast = None;
            self.panel_rendered = None;
            self.harmony_rendered = None;
            self.update_panel_pointer_state(self.pending_cursor);
            self.update_panel();
            self.redraw(true);
        }

        fn cycle_harmony_scheme(&mut self, direction: i8) {
            if let Some(state) = self.harmony_state.as_mut() {
                state.cycle_scheme(direction);
            }
            self.harmony_hover.reset();
            self.palette_toast = None;
            self.stop_toast_timer();
            self.update_panel();
        }

        fn move_harmony_selection(&mut self, movement: SelectionMove) {
            let changed = self
                .harmony_state
                .as_mut()
                .map(|state| state.move_selection(movement))
                .unwrap_or(false);
            if changed {
                self.harmony_hover.reset();
                self.update_panel();
            }
        }

        fn copy_harmony_token(&mut self, index: usize, select: bool) {
            let Some(state) = self.harmony_state.as_mut() else {
                return;
            };
            let Some(token) = state.tokens.get(index).cloned() else {
                return;
            };
            if select {
                state.select(index);
            }
            let label = format_color(token.rgb, self.default_format);
            let copied = match crate::clipboard::write_text(&label) {
                Ok(()) => true,
                Err(error) => {
                    eprintln!("mrpicker: clipboard copy failed: {error}");
                    false
                }
            };
            let lang = self.loupe_surface.lang;
            let outcome = apply_palette_copy(
                &mut self.history,
                copied,
                token.rgb,
                self.default_format,
                lang,
                crate::history::save,
            );
            if outcome.persist_failed {
                eprintln!("mrpicker: could not save history");
            }
            self.palette_toast = Some(outcome.toast);
            self.arm_toast_timer();
            self.update_panel();
        }

        fn append_harmony_to_palette(&mut self) {
            let Some(state) = self.harmony_state.as_ref() else {
                return;
            };
            let tokens = state.tokens.clone();
            let outcome = append_harmony_tokens(&mut self.palettes, &tokens, |candidate| {
                candidate.save_to_env()
            });
            let lang = self.loupe_surface.lang;
            self.palette_toast = Some(harmony_append_toast(lang, &outcome));
            self.arm_toast_timer();
            self.update_panel();
        }

        fn on_harmony_token_click(&mut self, index: usize) {
            let valid = self
                .harmony_state
                .as_ref()
                .map(|state| index < state.tokens.len())
                .unwrap_or(false);
            if !valid {
                return;
            }
            self.harmony_hover.on_click_token(index);
            self.copy_harmony_token(index, true);
            if self.harmony_hover.clear_pressed() {
                self.update_panel();
            }
        }

        fn on_cycle(&mut self, direction: i8) {
            if self.mode == OverlayMode::Harmony {
                self.cycle_harmony_scheme(direction);
            } else {
                self.cycle_palette(direction);
            }
        }

        fn on_key(&mut self, vk: u32, shift: bool) {
            let Some(action) =
                map_overlay_key_for_mode(self.mode, vk, shift, false, false, false)
            else {
                return;
            };
            if self.confirmation.active {
                if action == OverlayKey::ToggleHarmony {
                    self.enter_harmony();
                }
                return;
            }
            let command = resolve_overlay_command(self.mode, action);
            match command {
                OverlayCommand::Cancel => self.cancel(),
                OverlayCommand::EnterHarmony => self.enter_harmony(),
                OverlayCommand::LeaveHarmony => self.exit_harmony(),
                OverlayCommand::CyclePalette(direction) => self.cycle_palette(direction),
                OverlayCommand::CycleScheme(direction) => self.cycle_harmony_scheme(direction),
                OverlayCommand::MoveSelection(movement) => match self.mode {
                    OverlayMode::Picker => self.move_panel_selection(movement),
                    OverlayMode::Harmony => self.move_harmony_selection(movement),
                },
                OverlayCommand::CopySelected => match self.mode {
                    OverlayMode::Picker => {
                        if let Some(index) = self.panel_selected {
                            self.copy_palette_index(index, false);
                        }
                    }
                    OverlayMode::Harmony => {
                        if let Some(index) = self
                            .harmony_state
                            .as_ref()
                            .and_then(|state| state.selected_index())
                        {
                            self.copy_harmony_token(index, false);
                        }
                    }
                },
                OverlayCommand::CopyIndex(index) => match self.mode {
                    OverlayMode::Picker => {
                        let count = self.panel_view.colors.len().min(PANEL_MAX_SWATCHES);
                        if index < count {
                            self.copy_palette_index(index, true);
                        }
                    }
                    OverlayMode::Harmony => {
                        let valid = self
                            .harmony_state
                            .as_ref()
                            .map(|state| index < state.tokens.len())
                            .unwrap_or(false);
                        if valid {
                            self.copy_harmony_token(index, true);
                        }
                    }
                },
                OverlayCommand::AppendToPalette => {
                    if self.mode == OverlayMode::Harmony {
                        self.append_harmony_to_palette();
                    }
                }
                OverlayCommand::Ignore => {}
            }
        }

        fn on_panel_swatch_click(&mut self, index: usize) {
            if index >= self.panel_view.colors.len() {
                return;
            }
            self.panel_hover.on_click_swatch(index);
            self.panel_selected = Some(index);
            self.panel_page = palette_panel_page_for_index(index);
            self.copy_palette_index(index, false);
            if self.panel_hover.clear_pressed() {
                self.update_panel();
            }
        }

        fn on_pick(&mut self, point: (i32, i32)) {
            if self.mode == OverlayMode::Harmony {
                let hit = match self.harmony_state.as_ref() {
                    Some(state) => harmony_panel_hit_test(
                        point,
                        self.panel_position,
                        &state.tokens,
                        state.scheme,
                    ),
                    None => HarmonyPanelHit::Outside,
                };
                match classify_harmony_click(hit) {
                    HarmonyClickAction::CopyToken(index) => {
                        self.on_harmony_token_click(index);
                    }
                    HarmonyClickAction::Consume => {
                        if self.harmony_hover.pressed.take().is_some() {
                            self.update_panel();
                        }
                    }
                }
                return;
            }
            if self.confirmation.active {
                return;
            }
            let count = self.panel_view.colors.len().min(PANEL_MAX_SWATCHES);
            let hit =
                palette_panel_hit_test(point, self.panel_position, count, self.panel_page);
            let loupe_rect = Rect {
                left: self.loupe_position.0,
                top: self.loupe_position.1,
                width: PANEL_W,
                height: PANEL_H,
            };
            match classify_overlay_click(hit, loupe_rect.contains(point.0, point.1)) {
                OverlayClickAction::CopySwatch(index) => {
                    self.on_panel_swatch_click(index);
                    return;
                }
                OverlayClickAction::Consume => {
                    if self.panel_hover.on_pointer_leave() {
                        self.update_panel();
                    }
                    return;
                }
                OverlayClickAction::SamplePixel => {
                    if self.panel_hover.reset() {
                        self.update_panel();
                    }
                }
            }
            let Some(color) = self.frame.sample(point.0, point.1) else {
                self.cancel();
                return;
            };
            let copied = self.copy_color(color);
            let palette_name = self
                .palettes
                .active_palette()
                .map(|palette| palette.name.clone());
            let save_outcome = save_picked_color(&mut self.palettes, color, |store| {
                store.save_to_env()
            });
            let saved_name = palette_name.unwrap_or_else(|| {
                self.palettes
                    .active_palette()
                    .map(|palette| palette.name.clone())
                    .unwrap_or_default()
            });
            self.stop_timer();
            self.stop_toast_timer();
            self.palette_toast = None;
            self.pending_cursor = point;
            self.rendered_cursor = point;
            self.display_color = color;
            self.last_copied_palette_swatch = None;
            self.copy_status = Some(if copied {
                CopyStatus::Copied
            } else {
                CopyStatus::CopyFailed
            });
            self.save_result = Some((save_outcome, saved_name));
            self.confirmation.begin();
            self.outcome = Some(PickOutcome::Picked(color));
            self.update_panel();
            self.redraw(true);
            self.arm_confirmation(CONFIRMATION_MS);
        }

        fn cycle_palette(&mut self, direction: i8) {
            if self.confirmation.active {
                return;
            }
            let changed =
                cycle_active_palette(&mut self.palettes, direction, |store| store.save_to_env());
            if !changed {
                return;
            }
            let view = self.current_view();
            self.reset_panel_selection(view);
            self.update_panel();
            self.redraw(true);
        }

        fn shutdown(&mut self) {
            self.stop_timer();
            self.stop_confirmation_timer();
            self.stop_toast_timer();
            self.hooks.take();
            ACTIVE_OVERLAY.store(0, Ordering::SeqCst);
            HARMONY_ACTIVE.store(false, Ordering::SeqCst);
            self.panel_surface = None;
            self.panel_rendered = None;
            self.panel_hover = PalettePanelHover::default();
            self.harmony_surface = None;
            self.harmony_rendered = None;
            self.harmony_hover = HarmonyHover::default();
            if !self.panel_hwnd.0.is_null() {
                unsafe {
                    let _ = DestroyWindow(self.panel_hwnd);
                }
                self.panel_hwnd = HWND::default();
            }
            if !self.loupe_hwnd.0.is_null() {
                unsafe {
                    let _ = DestroyWindow(self.loupe_hwnd);
                }
                self.loupe_hwnd = HWND::default();
            }
            if !self.dim_hwnd.0.is_null() {
                unsafe {
                    let _ = DestroyWindow(self.dim_hwnd);
                }
                self.dim_hwnd = HWND::default();
            }
        }
    }

    unsafe fn runtime_from(hwnd: HWND) -> *mut OverlayRuntime {
        unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut OverlayRuntime }
    }

    unsafe extern "system" fn overlay_wndproc(
        hwnd: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if message == WM_NCCREATE {
            let create = lparam.0 as *const windows::Win32::UI::WindowsAndMessaging::CREATESTRUCTW;
            if !create.is_null() {
                let params = unsafe { (*create).lpCreateParams };
                unsafe {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, params as isize);
                }
            }
        }
        let pointer = unsafe { runtime_from(hwnd) };
        if !pointer.is_null() {
            let runtime = unsafe { &mut *pointer };
            match message {
                WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
                WM_ERASEBKGND => return LRESULT(1),
                WM_APP_OVERLAY_MOVE => {
                    MOVE_POSTED.store(false, Ordering::SeqCst);
                    if runtime.confirmation.active {
                        return LRESULT(0);
                    }
                    let point = unpack_point(PENDING_MOVE.load(Ordering::SeqCst));
                    runtime.pending_cursor = point;
                    if runtime.mode == OverlayMode::Harmony {
                        if runtime.update_harmony_hover(point) {
                            runtime.update_panel();
                        }
                    } else {
                        runtime.update_panel_pointer_state(point);
                        if runtime.update_panel_hover(point) {
                            runtime.update_panel();
                        }
                    }
                    runtime.tick();
                    return LRESULT(0);
                }
                WM_APP_OVERLAY_PICK => {
                    let point = unpack_point(PICK_POINT.load(Ordering::SeqCst));
                    runtime.on_pick(point);
                    return LRESULT(0);
                }
                WM_APP_OVERLAY_CYCLE => {
                    let direction = if wparam.0 == 0 { -1 } else { 1 };
                    runtime.on_cycle(direction);
                    return LRESULT(0);
                }
                WM_APP_OVERLAY_KEY => {
                    runtime.on_key(wparam.0 as u32, lparam.0 != 0);
                    return LRESULT(0);
                }
                WM_APP_OVERLAY_CANCEL => {
                    runtime.cancel();
                    return LRESULT(0);
                }
                WM_TIMER if wparam.0 == TIMER_ID => {
                    runtime.timer_active = false;
                    runtime.tick();
                    return LRESULT(0);
                }
                WM_TIMER if wparam.0 == CONFIRM_TIMER_ID => {
                    runtime.finish_confirmation();
                    return LRESULT(0);
                }
                WM_TIMER if wparam.0 == PALETTE_TOAST_TIMER_ID => {
                    runtime.stop_toast_timer();
                    if runtime.palette_toast.take().is_some() {
                        runtime.update_panel();
                    }
                    return LRESULT(0);
                }
                _ => {}
            }
        }
        unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
    }

    unsafe extern "system" fn mouse_hook_proc(
        code: i32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if code >= 0 && lparam.0 != 0 {
            let message = wparam.0 as u32;
            let active = ACTIVE_OVERLAY.load(Ordering::SeqCst);
            if active != 0
                && matches!(
                    message,
                    WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MOUSEWHEEL
                )
            {
                let info = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
                let target = HWND(active as *mut c_void);
                match message {
                    WM_MOUSEMOVE => {
                        PENDING_MOVE.store(pack_point((info.pt.x, info.pt.y)), Ordering::SeqCst);
                        if !MOVE_POSTED.swap(true, Ordering::SeqCst) {
                            unsafe {
                                let _ = PostMessageW(
                                    target,
                                    WM_APP_OVERLAY_MOVE,
                                    WPARAM(0),
                                    LPARAM(0),
                                );
                            }
                        }
                    }
                    WM_MOUSEWHEEL => {
                        let delta = wheel_delta_from_mouse_data(info.mouseData);
                        if let Some(direction) = cycle_direction_for_wheel(delta) {
                            let encoded = if direction < 0 { 0 } else { 1 };
                            unsafe {
                                let _ = PostMessageW(
                                    target,
                                    WM_APP_OVERLAY_CYCLE,
                                    WPARAM(encoded),
                                    LPARAM(0),
                                );
                            }
                            return LRESULT(1);
                        }
                    }
                    WM_LBUTTONDOWN => {
                        PICK_POINT.store(pack_point((info.pt.x, info.pt.y)), Ordering::SeqCst);
                        unsafe {
                            let _ = PostMessageW(
                                target,
                                WM_APP_OVERLAY_PICK,
                                WPARAM(0),
                                LPARAM(0),
                            );
                        }
                        return LRESULT(1);
                    }
                    WM_RBUTTONDOWN => {
                        unsafe {
                            let _ = PostMessageW(
                                target,
                                WM_APP_OVERLAY_CANCEL,
                                WPARAM(0),
                                LPARAM(0),
                            );
                        }
                        return LRESULT(1);
                    }
                    _ => {}
                }
            }
        }
        unsafe { CallNextHookEx(HHOOK(std::ptr::null_mut()), code, wparam, lparam) }
    }

    unsafe extern "system" fn keyboard_hook_proc(
        code: i32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if code >= 0 && lparam.0 != 0 {
            let message = wparam.0 as u32;
            if message == WM_KEYDOWN || message == WM_SYSKEYDOWN {
                let info = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
                let active = ACTIVE_OVERLAY.load(Ordering::SeqCst);
                if active != 0 {
                    let down = |vk: i32| unsafe {
                        (GetAsyncKeyState(vk) as u16 & 0x8000) != 0
                    };
                    let shift = down(VK_SHIFT.0 as i32);
                    let ctrl = down(VK_CONTROL.0 as i32);
                    let alt = down(VK_MENU.0 as i32);
                    let win = down(VK_LWIN.0 as i32) || down(VK_RWIN.0 as i32);
                    let mapped = if HARMONY_ACTIVE.load(Ordering::SeqCst) {
                        map_harmony_key_with_modifiers(
                            info.vkCode,
                            shift,
                            ctrl,
                            alt,
                            win,
                        )
                    } else {
                        map_overlay_key_with_modifiers(
                            info.vkCode,
                            shift,
                            ctrl,
                            alt,
                            win,
                        )
                    };
                    if let Some(action) = mapped {
                        let target = HWND(active as *mut c_void);
                        match action {
                            OverlayKey::Close => {
                                unsafe {
                                    let _ = PostMessageW(
                                        target,
                                        WM_APP_OVERLAY_CANCEL,
                                        WPARAM(0),
                                        LPARAM(0),
                                    );
                                }
                            }
                            OverlayKey::CyclePalette(direction)
                            | OverlayKey::CycleScheme(direction) => {
                                let encoded = if direction < 0 { 0 } else { 1 };
                                unsafe {
                                    let _ = PostMessageW(
                                        target,
                                        WM_APP_OVERLAY_CYCLE,
                                        WPARAM(encoded),
                                        LPARAM(0),
                                    );
                                }
                            }
                            _ => {
                                unsafe {
                                    let _ = PostMessageW(
                                        target,
                                        WM_APP_OVERLAY_KEY,
                                        WPARAM(info.vkCode as usize),
                                        LPARAM(if shift { 1 } else { 0 }),
                                    );
                                }
                            }
                        }
                        return LRESULT(1);
                    }
                }
            }
        }
        unsafe { CallNextHookEx(HHOOK(std::ptr::null_mut()), code, wparam, lparam) }
    }

    fn register_overlay_class(hinstance: HINSTANCE) {
        let cursor = unsafe { LoadCursorW(HINSTANCE::default(), IDC_CROSS) }.unwrap_or_default();
        let class = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(overlay_wndproc),
            hInstance: hinstance,
            hCursor: cursor,
            lpszClassName: w!("MrPickerOverlayWindow"),
            ..Default::default()
        };
        unsafe {
            let _ = RegisterClassExW(&class);
        }
    }

    pub(crate) fn cursor_position() -> Result<(i32, i32), OverlayError> {
        let mut point = POINT::default();
        unsafe { GetCursorPos(&mut point) }.map_err(|error| stage("cursor", error.code().0 as u32))?;
        Ok((point.x, point.y))
    }

    pub(crate) fn overlay_ex_style() -> WINDOW_EX_STYLE {
        WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE
    }

    fn run_message_loop(runtime_ptr: *mut OverlayRuntime) {
        loop {
            if unsafe { (*runtime_ptr).done } {
                break;
            }
            let mut message = MSG::default();
            let result = unsafe { GetMessageW(&mut message, HWND::default(), 0, 0) };
            if result.0 == 0 {
                unsafe {
                    PostQuitMessage(0);
                    (*runtime_ptr).cancel();
                }
                break;
            }
            if result.0 < 0 {
                unsafe {
                    (*runtime_ptr).cancel();
                }
                break;
            }
            unsafe {
                let _ = TranslateMessage(&message);
                let _ = DispatchMessageW(&message);
            }
        }
    }

    /// Work area (`rcWork`, excluding the taskbar) in physical pixels of the
    /// monitor under `point`; falls back to the full virtual desktop when
    /// monitor detection fails.
    pub(crate) fn work_area_for_point(point: (i32, i32), fallback: Rect) -> Rect {
        use windows::Win32::Graphics::Gdi::{
            GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
        };
        let monitor = unsafe {
            MonitorFromPoint(
                POINT {
                    x: point.0,
                    y: point.1,
                },
                MONITOR_DEFAULTTONEAREST,
            )
        };
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool()
            && let Some(rect) = Rect::new(
                info.rcWork.left,
                info.rcWork.top,
                info.rcWork.right - info.rcWork.left,
                info.rcWork.bottom - info.rcWork.top,
            )
        {
            return rect;
        }
        fallback
    }

    /// Captures the desktop on a worker thread, shows the non-activating
    /// overlay, pumps input until a click/cancel, and always removes hooks.
    pub fn pick_once(default_format: ColorFormat) -> Result<PickOutcome, OverlayError> {
        let capture = std::thread::spawn(crate::capture::capture_virtual_screen);
        let style: OverlayStyle = super::resolve_current_style();
        let frame = capture
            .join()
            .map_err(|_| OverlayError::CaptureWorker)?
            .map_err(OverlayError::Capture)?;
        let virtual_rect =
            Rect::from_virtual(frame.screen).ok_or(OverlayError::InvalidBounds)?;

        let hinstance: HINSTANCE = unsafe { GetModuleHandleW(None) }
            .map_err(|error| stage("module handle", error.code().0 as u32))?
            .into();
        register_overlay_class(hinstance);

        let mut dim_surface = LayeredSurface::create(virtual_rect.width, virtual_rect.height)?;
        dim_bgra(frame.bytes(), dim_surface.pixels(), DIM_PERCENT);
        let mut loupe_surface = LoupeSurface::new(style.palette, style.lang)?;
        let palettes = crate::palettes::load_from_env();
        let history = crate::history::load();
        let initial_cursor = cursor_position()?;
        // The panel monitor/work area is fixed for the whole overlay session.
        let panel_work = work_area_for_point(initial_cursor, virtual_rect);
        let initial_view = active_palette_view(&palettes).unwrap_or_default();
        let initial_count = initial_view.colors.len().min(PANEL_MAX_SWATCHES);
        let initial_selected = if initial_count > 0 { Some(0) } else { None };
        let initial_color = frame.sample_or_black(initial_cursor.0, initial_cursor.1);
        loupe_surface.render(
            &frame,
            initial_cursor,
            initial_color,
            default_format,
            RenderState {
                copy_status: None,
                pick_result: None,
            },
        );
        let initial_reservation = palette_panel_reservation(panel_work, initial_count);
        let initial_position = clamp_loupe_position_avoiding_panel(
            initial_cursor,
            (PANEL_W, PANEL_H),
            virtual_rect,
            LOUPE_GAP,
            Some(initial_reservation),
        );
        let initial_panel_size = palette_panel_surface_size(initial_count);
        let initial_panel_position = palette_panel_surface_position(panel_work, initial_count);
        let initial_pointer_inside = palette_panel_card_screen_rect(
            initial_panel_position,
            initial_count,
        )
        .contains(initial_cursor.0, initial_cursor.1);
        HARMONY_ACTIVE.store(false, Ordering::SeqCst);

        let runtime = Box::new(OverlayRuntime {
            frame,
            virtual_rect,
            dim_hwnd: HWND::default(),
            loupe_hwnd: HWND::default(),
            panel_hwnd: HWND::default(),
            dim_surface,
            loupe_surface,
            hooks: None,
            pending_cursor: initial_cursor,
            rendered_cursor: initial_cursor,
            loupe_position: initial_position,
            panel_surface: None,
            panel_rendered: None,
            panel_position: initial_panel_position,
            panel_visible: false,
            panel_work,
            panel_view: initial_view,
            panel_page: 0,
            panel_selected: initial_selected,
            panel_hover: PalettePanelHover::default(),
            last_copied_palette_swatch: None,
            panel_pointer_inside: initial_pointer_inside,
            mode: OverlayMode::Picker,
            harmony_state: None,
            harmony_hover: HarmonyHover::default(),
            harmony_surface: None,
            harmony_rendered: None,
            last_render: Instant::now(),
            timer_active: false,
            default_format,
            palettes,
            display_color: initial_color,
            copy_status: None,
            save_result: None,
            confirmation: ConfirmState::default(),
            outcome: None,
            done: false,
            palette_toast: None,
            toast_timer_active: false,
            history,
        });
        let runtime_ptr = Box::into_raw(runtime);

        let result = (|| -> Result<(), OverlayError> {
            let runtime = unsafe { &mut *runtime_ptr };
            let params = runtime_ptr as *const c_void;
            let dim = unsafe {
                CreateWindowExW(
                    overlay_ex_style(),
                    w!("MrPickerOverlayWindow"),
                    w!("mrpicker overlay"),
                    WS_POPUP,
                    virtual_rect.left,
                    virtual_rect.top,
                    virtual_rect.width,
                    virtual_rect.height,
                    HWND::default(),
                    HMENU::default(),
                    hinstance,
                    Some(params),
                )
            }
            .map_err(|error| stage("create dim window", error.code().0 as u32))?;
            runtime.dim_hwnd = dim;

            let loupe = unsafe {
                CreateWindowExW(
                    overlay_ex_style(),
                    w!("MrPickerOverlayWindow"),
                    w!("mrpicker loupe"),
                    WS_POPUP,
                    initial_position.0,
                    initial_position.1,
                    PANEL_W,
                    PANEL_H,
                    HWND::default(),
                    HMENU::default(),
                    hinstance,
                    Some(params),
                )
            }
            .map_err(|error| stage("create loupe window", error.code().0 as u32))?;
            runtime.loupe_hwnd = loupe;

            let panel = unsafe {
                CreateWindowExW(
                    overlay_ex_style(),
                    w!("MrPickerOverlayWindow"),
                    w!("mrpicker palette panel"),
                    WS_POPUP,
                    initial_panel_position.0,
                    initial_panel_position.1,
                    initial_panel_size.0,
                    initial_panel_size.1,
                    HWND::default(),
                    HMENU::default(),
                    hinstance,
                    Some(params),
                )
            }
            .map_err(|error| stage("create palette panel window", error.code().0 as u32))?;
            runtime.panel_hwnd = panel;

            MOVE_POSTED.store(false, Ordering::SeqCst);
            ACTIVE_OVERLAY.store(runtime.dim_hwnd.0 as isize, Ordering::SeqCst);
            let hooks = HookGuard::install(hinstance)?;
            runtime.hooks = Some(hooks);

            runtime.dim_surface.present(
                runtime.dim_hwnd,
                (virtual_rect.left, virtual_rect.top),
                (virtual_rect.width, virtual_rect.height),
            )?;
            runtime
                .loupe_surface
                .present(runtime.loupe_hwnd, initial_position)?;

            unsafe {
                let _ = ShowWindow(runtime.dim_hwnd, SW_SHOWNOACTIVATE);
                let _ = ShowWindow(runtime.loupe_hwnd, SW_SHOWNOACTIVATE);
            }
            runtime.update_panel();

            run_message_loop(runtime_ptr);
            Ok(())
        })();

        let runtime = unsafe { &mut *runtime_ptr };
        runtime.shutdown();
        let outcome = runtime.outcome.unwrap_or(PickOutcome::Cancelled);
        unsafe {
            drop(Box::from_raw(runtime_ptr));
        }
        result?;
        Ok(outcome)
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::{ColorFormat, format_color};
    use crate::history::{History, HISTORY_LIMIT};
    use crate::palettes::{MAX_COLORS, Palette, PaletteStore};
    use std::cell::Cell;

    fn color_store(colors: &[&str]) -> PaletteStore {
        PaletteStore {
            palettes: vec![Palette {
                id: "p1".to_string(),
                name: "Test".to_string(),
                colors: colors.iter().map(|color| color.to_string()).collect(),
            }],
            active: Some("p1".to_string()),
        }
    }

    #[test]
    fn loupe_flips_and_clamps_around_cursor() {
        let bounds = Rect::new(0, 0, 1920, 1080).unwrap();
        assert_eq!(
            clamp_loupe_position((100, 100), (176, 212), bounds, 16),
            (116, 116)
        );
        assert_eq!(
            clamp_loupe_position((1900, 1070), (176, 212), bounds, 16),
            (1708, 842)
        );
        assert_eq!(
            clamp_loupe_position((1900, 100), (176, 212), bounds, 16),
            (1708, 116)
        );
        assert_eq!(
            clamp_loupe_position((100, 1070), (176, 212), bounds, 16),
            (116, 842)
        );
    }

    #[test]
    fn loupe_position_handles_negative_multi_monitor_origins() {
        let bounds = Rect::new(-1920, -200, 3840, 1280).unwrap();
        assert_eq!(
            clamp_loupe_position((-10, -10), (176, 212), bounds, 16),
            (6, 6)
        );
        assert_eq!(
            clamp_loupe_position((-1920, -200), (176, 212), bounds, 16),
            (-1904, -184)
        );
        assert_eq!(
            clamp_loupe_position((-1, 1079), (176, 212), bounds, 16),
            (15, 851)
        );
        assert_eq!(
            clamp_loupe_position((1919, 1079), (176, 212), bounds, 16),
            (1727, 851)
        );
    }

    #[test]
    fn loupe_clamps_inside_tiny_bounds() {
        let bounds = Rect::new(10, 20, 100, 100).unwrap();
        assert_eq!(
            clamp_loupe_position((50, 50), (176, 212), bounds, 16),
            (10, 20)
        );
    }

    #[test]
    fn loupe_panel_flips_and_never_covers_the_cursor() {
        let bounds = Rect::new(0, 0, 1920, 1080).unwrap();
        let size = (PANEL_W, PANEL_H);
        let inside = clamp_loupe_position((500, 400), size, bounds, LOUPE_GAP);
        assert_eq!(inside, (512, 412));
        assert!(inside.0 > 500 || inside.0 + PANEL_W <= 500);
        assert!(inside.1 > 400 || inside.1 + PANEL_H <= 400);

        let right_edge = clamp_loupe_position((1910, 400), size, bounds, LOUPE_GAP);
        assert_eq!(right_edge.0, 1910 - LOUPE_GAP - PANEL_W);
        let bottom_edge = clamp_loupe_position((500, 1070), size, bounds, LOUPE_GAP);
        assert_eq!(bottom_edge.1, 1070 - LOUPE_GAP - PANEL_H);
        for (cursor, placed) in [
            ((500, 400), inside),
            ((1910, 400), right_edge),
            ((500, 1070), bottom_edge),
        ] {
            assert!(placed.0 >= bounds.left && placed.0 + PANEL_W <= bounds.right());
            assert!(placed.1 >= bounds.top && placed.1 + PANEL_H <= bounds.bottom());
            assert_ne!(cursor, placed);
        }
    }

    #[test]
    fn grid_cells_map_around_cursor() {
        assert_eq!(grid_screen_point((100, 200), 0, 0, GRID_RADIUS), (93, 193));
        assert_eq!(
            grid_screen_point((100, 200), GRID_RADIUS, GRID_RADIUS, GRID_RADIUS),
            (100, 200)
        );
        assert_eq!(grid_screen_point((100, 200), 14, 14, GRID_RADIUS), (107, 207));
    }

    #[test]
    fn panel_geometry_keeps_grid_cells_crisp_and_inside_card() {
        assert_eq!(GRID_CELLS, 15);
        assert_eq!(GRID_RADIUS, 7);
        assert!((13..=15).contains(&CELL_PX));
        assert_eq!(CELL_GAP, 1);
        assert_eq!(CELL_PITCH, CELL_PX + CELL_GAP);
        assert_eq!(
            GRID_PX,
            GRID_CELLS * CELL_PX + (GRID_CELLS - 1) * CELL_GAP
        );
        assert!((240..=280).contains(&CARD_W));
        assert_eq!(GRID_LEFT, PANEL_PAD);
        assert_eq!(GRID_LEFT + GRID_PX, CARD_W - PANEL_PAD);

        let first = cell_rect(0, 0);
        let last = cell_rect(GRID_CELLS - 1, GRID_CELLS - 1);
        assert_eq!((first.left, first.top), (GRID_LEFT, GRID_TOP));
        assert_eq!(first.width, CELL_PX);
        assert_eq!(first.height, CELL_PX);
        assert!(last.right() <= GRID_LEFT + GRID_PX);
        assert!(last.bottom() <= GRID_TOP + GRID_PX);

        let center = cell_rect(GRID_RADIUS, GRID_RADIUS);
        assert_eq!(
            center.left + CELL_PX / 2,
            GRID_LEFT + GRID_RADIUS * CELL_PITCH + CELL_PX / 2
        );
        let swatch = swatch_rect();
        assert_eq!(swatch.left, SWATCH_LEFT);
        assert_eq!(swatch.top, INFO_TOP);
        assert_eq!(swatch.width, SWATCH_SIZE);
        assert!(swatch.right() < CARD_W - PANEL_PAD + 1);
        assert!(TEXT_LEFT > swatch.right());
        assert!(HINT_TOP > swatch.bottom());
        let badge = status_badge_rect();
        assert!(badge.left >= PANEL_PAD);
        assert!(badge.right() <= CARD_W - PANEL_PAD);
        assert!(badge.bottom() <= CARD_H);
    }

    #[test]
    fn rounded_rect_coverage_is_solid_inside_and_zero_outside() {
        let rect = Rect::new(10, 20, 40, 30).unwrap();
        assert_eq!(rounded_rect_coverage(30.5, 35.5, rect, 8), 1.0);
        assert_eq!(rounded_rect_coverage(5.5, 35.5, rect, 8), 0.0);
        assert_eq!(rounded_rect_coverage(50.5, 35.5, rect, 8), 0.0);
        assert_eq!(rounded_rect_coverage(30.5, 55.5, rect, 8), 0.0);
        assert_eq!(rounded_rect_coverage(10.5, 20.5, rect, 8), 0.0);
        let corner = rounded_rect_coverage(13.5, 21.5, rect, 8);
        assert!(corner > 0.0 && corner < 1.0, "corner coverage={corner}");
        let pill = rounded_rect_coverage(30.5, 35.5, rect, 500);
        assert_eq!(pill, 1.0);
    }

    #[test]
    fn premultiplied_blend_respects_alpha_and_opacity() {
        let mut pixel = [0u8, 0, 0, 0];
        blend_premultiplied_bgra(&mut pixel, Rgb::new(200, 100, 50), 0.5);
        assert_eq!(pixel, [25, 50, 100, 128]);

        let mut opaque = [0u8, 0, 0, 0];
        blend_premultiplied_bgra(&mut opaque, Rgb::new(10, 20, 30), 1.0);
        assert_eq!(opaque, [30, 20, 10, 255]);

        let mut unchanged = [9u8, 8, 7, 6];
        blend_premultiplied_bgra(&mut unchanged, Rgb::new(255, 255, 255), 0.0);
        assert_eq!(unchanged, [9, 8, 7, 6]);
    }

    #[test]
    fn shadow_falloff_is_strongest_at_the_edge_and_fades_out() {
        assert_eq!(shadow_falloff(-1.0, 8.0), 1.0);
        assert_eq!(shadow_falloff(0.0, 8.0), 1.0);
        assert_eq!(shadow_falloff(8.0, 8.0), 0.0);
        assert_eq!(shadow_falloff(12.0, 8.0), 0.0);
        let near = shadow_falloff(1.0, 8.0);
        let far = shadow_falloff(5.0, 8.0);
        assert!(near > far && far > 0.0);
    }

    #[test]
    fn palette_uses_look_accent_and_falls_back_to_blue() {
        let fallback = overlay_palette(None);
        assert_eq!(fallback.accent, Rgb::new(76, 194, 255));
        assert_eq!(fallback.accent_text, contrast_text(fallback.accent));
        assert_eq!(fallback.error_text, contrast_text(fallback.error));
        let card_luma = u16::from(fallback.card_bg.r)
            + u16::from(fallback.card_bg.g)
            + u16::from(fallback.card_bg.b);
        let text_luma = u16::from(fallback.text.r)
            + u16::from(fallback.text.g)
            + u16::from(fallback.text.b);
        assert!(text_luma > card_luma);
        let border_luma = u16::from(fallback.card_border.r)
            + u16::from(fallback.card_border.g)
            + u16::from(fallback.card_border.b);
        assert!(border_luma > card_luma);
        assert!(border_luma < u16::from(fallback.accent.r)
            + u16::from(fallback.accent.g)
            + u16::from(fallback.accent.b));

        let accented = overlay_palette(Some(Rgb::new(255, 128, 0)));
        assert_eq!(accented.accent, Rgb::new(255, 128, 0));
        assert_eq!(accented.accent_text, contrast_text(accented.accent));
        assert_ne!(accented.card_border, fallback.card_border);

        let style = overlay_style(Some("#ff8000"), Lang::Es);
        assert_eq!(style.lang, Lang::Es);
        assert_eq!(style.palette.accent, Rgb::new(255, 128, 0));
        let invalid = overlay_style(Some("bogus"), Lang::En);
        assert_eq!(invalid.palette.accent, fallback.accent);
        assert_eq!(
            mix_color(Rgb::new(0, 0, 0), Rgb::new(255, 255, 255), 0.5),
            Rgb::new(128, 128, 128)
        );
    }

    #[test]
    fn panel_base_draws_rounded_accent_card_and_transparent_shadow() {
        let palette = overlay_palette(None);
        for count in [0usize, 12, 64] {
            let (width, height) = palette_panel_surface_size(count);
            let base = build_palette_panel_base(width, height, count, palette);
            assert_eq!(base.len(), width as usize * height as usize * 4);
            let stride = width as usize * 4;
            assert_eq!(base[3], 0, "surface corner stays transparent");
            let cx = PANEL_SHADOW_MARGIN + PANEL_CARD_W / 2;
            let cy = PANEL_SHADOW_MARGIN + palette_panel_card_height(count) / 2;
            let offset = cy as usize * stride + cx as usize * 4;
            assert_eq!(base[offset + 3], 255, "panel card centre is opaque");
            assert_eq!(
                &base[offset..offset + 3],
                &[palette.card_bg.b, palette.card_bg.g, palette.card_bg.r]
            );
            let border_x = PANEL_SHADOW_MARGIN;
            let accent_offset = cy as usize * stride + border_x as usize * 4;
            assert_eq!(
                &base[accent_offset..accent_offset + 3],
                &[palette.accent.b, palette.accent.g, palette.accent.r],
                "panel card border uses the look accent"
            );
        }
        let empty = build_palette_panel_base(0, 0, 0, palette);
        assert!(empty.is_empty());
    }

    #[test]
    fn panel_base_has_transparent_shadow_edges_and_opaque_card() {
        let palette = overlay_palette(None);
        let base = build_panel_base(PANEL_W, PANEL_H, palette);
        assert_eq!(base.len(), PANEL_W as usize * PANEL_H as usize * 4);
        let stride = PANEL_W as usize * 4;
        assert_eq!(base[3], 0);
        let cx = CARD_LEFT + CARD_W / 2;
        let cy = CARD_TOP + CARD_H / 2;
        let offset = cy as usize * stride + cx as usize * 4;
        assert_eq!(base[offset + 3], 255);
        let shadow_offset =
            (CARD_TOP + CARD_H + 3) as usize * stride + (CARD_LEFT + CARD_W / 2) as usize * 4;
        assert!(base[shadow_offset + 3] > 0 && base[shadow_offset + 3] < 255);
    }

    #[test]
    fn dim_percent_stays_balanced_so_the_desktop_remains_visible() {
        assert!((45..=55).contains(&DIM_PERCENT));
        let source = [200u8, 100, 50, 255];
        let mut destination = [0u8; 4];
        dim_bgra(&source, &mut destination, DIM_PERCENT);
        assert_eq!(destination, [100, 50, 25, 255]);
    }

    #[test]
    fn frame_throttle_never_exceeds_60fps_and_renders_final_position() {
        assert_eq!(frame_action(100, false), FrameAction::Idle);
        assert_eq!(frame_action(0, true), FrameAction::Schedule(16));
        assert_eq!(frame_action(15, true), FrameAction::Schedule(1));
        assert_eq!(frame_action(16, true), FrameAction::Render);
        assert_eq!(frame_action(200, true), FrameAction::Render);
    }

    #[test]
    fn point_packing_roundtrips_negative_coordinates() {
        for point in [(0, 0), (-1920, -200), (1919, 1079), (-1, -1)] {
            assert_eq!(unpack_point(pack_point(point)), point);
        }
        assert_eq!(pack_point((1, 2)), (1i64 << 32) | 2);
    }

    #[test]
    fn hook_tracker_prevents_double_install_and_drains_once() {
        let mut tracker = HookTracker::default();
        assert!(!tracker.is_active());
        assert!(tracker.add_mouse(11));
        assert!(!tracker.add_mouse(22));
        assert_eq!(tracker.mouse(), Some(11));
        assert!(tracker.is_active());
        assert!(tracker.add_keyboard(33));
        assert!(!tracker.add_keyboard(44));
        assert_eq!(tracker.keyboard(), Some(33));
        assert_eq!(tracker.drain(), vec![11, 33]);
        assert!(!tracker.is_active());
        assert_eq!(tracker.drain(), Vec::<usize>::new());
        assert_eq!(tracker.remove_mouse(), None);
        assert_eq!(tracker.remove_keyboard(), None);
    }

    #[test]
    fn hook_tracker_removes_mouse_and_keyboard_independently() {
        let mut tracker = HookTracker::default();
        assert!(tracker.add_mouse(5));
        assert!(tracker.add_keyboard(6));
        assert_eq!(tracker.remove_mouse(), Some(5));
        assert_eq!(tracker.mouse(), None);
        assert_eq!(tracker.keyboard(), Some(6));
        assert!(tracker.is_active());
        assert_eq!(tracker.remove_keyboard(), Some(6));
        assert!(!tracker.is_active());
    }

    #[test]
    fn dim_bgra_darkens_three_channels_and_sets_alpha() {
        let source = [200u8, 100, 50, 0];
        let mut destination = [0u8; 4];
        dim_bgra(&source, &mut destination, 55);
        assert_eq!(destination, [110, 55, 27, 255]);
        dim_bgra(&source, &mut destination, 200);
        assert_eq!(destination, [200, 100, 50, 255]);
    }

    #[test]
    fn stationary_panel_geometry_bottom_work_area_and_loupe_reservation() {
        for work in [
            Rect::new(0, 0, 1920, 1040).unwrap(),
            Rect::new(1920, 0, 2560, 1400).unwrap(),
            Rect::new(-1920, -200, 1920, 1040).unwrap(),
        ] {
            for count in [0usize, 12, 32, 64] {
                let pos = palette_panel_surface_position(work, count);
                assert_eq!(
                    pos,
                    palette_panel_surface_position(work, count),
                    "stationary position is deterministic and never follows the mouse"
                );
                let card = palette_panel_card_screen_rect(pos, count);
                assert_eq!(
                    card.left + card.width / 2,
                    work.left + work.width / 2,
                    "centred under work={work:?} count={count}"
                );
                assert_eq!(card.bottom(), work.bottom() - PANEL_DOCK_GAP);
                assert_eq!(card.height, palette_panel_card_height(count));
                let (surface_w, surface_h) = palette_panel_surface_size(count);
                assert!(pos.0 >= work.left && pos.0 + surface_w <= work.right());
                assert!(pos.1 >= work.top && pos.1 + surface_h <= work.bottom());
                assert!(card.left >= work.left && card.right() <= work.right());
                assert!(card.top >= work.top);
            }
        }

        let bounds = Rect::new(0, 0, 1920, 1080).unwrap();
        let work = Rect::new(0, 0, 1920, 1040).unwrap();
        let loupe = (PANEL_W, PANEL_H);
        for count in [0usize, 12, 64] {
            let reservation = palette_panel_reservation(work, count);
            assert_eq!(
                reservation.edge,
                palette_panel_surface_position(work, count).1
            );
            for cursor in [
                (960, 1020),
                (960, 900),
                (500, 1039),
                (100, 100),
                (1900, 1039),
                (960, 400),
            ] {
                let position = clamp_loupe_position_avoiding_panel(
                    cursor,
                    loupe,
                    bounds,
                    LOUPE_GAP,
                    Some(reservation),
                );
                assert!(
                    position.1 + loupe.1 <= reservation.edge - LOUPE_GAP,
                    "cursor={cursor:?} count={count} pos={position:?} edge={}",
                    reservation.edge
                );
                assert!(position.0 >= bounds.left && position.0 + loupe.0 <= bounds.right());
                assert!(position.1 >= bounds.top);
            }
        }
        assert_eq!(
            clamp_loupe_position_avoiding_panel((500, 400), loupe, bounds, LOUPE_GAP, None),
            clamp_loupe_position((500, 400), loupe, bounds, LOUPE_GAP)
        );
    }

    #[test]
    fn panel_rows_tiles_and_dynamic_height_stay_inside_work_area() {
        assert_eq!(PANEL_COLUMNS, 8);
        assert_eq!(PANEL_MAX_ROWS, 4);
        assert_eq!(PANEL_PAGE_SIZE, 32);
        assert_eq!(PANEL_MAX_SWATCHES, MAX_COLORS);
        assert!((26..=30).contains(&PANEL_TILE_PX));
        assert_eq!(palette_panel_rows(0), 0);
        assert_eq!(palette_panel_rows(1), 1);
        assert_eq!(palette_panel_rows(8), 1);
        assert_eq!(palette_panel_rows(9), 2);
        assert_eq!(palette_panel_rows(12), 2);
        assert_eq!(palette_panel_rows(32), 4);
        assert_eq!(palette_panel_rows(33), 4);
        assert_eq!(palette_panel_rows(64), 4);
        assert_eq!(palette_panel_rows(99), 4);

        assert_eq!(
            palette_panel_card_height(0),
            palette_panel_hint_top(0) + PANEL_HINT_H + PANEL_PAD_BOTTOM
        );
        assert!(palette_panel_card_height(0) < palette_panel_card_height(1));
        assert!(palette_panel_card_height(1) < palette_panel_card_height(12));
        assert!(palette_panel_card_height(12) < palette_panel_card_height(33));
        assert_eq!(
            palette_panel_card_height(33),
            palette_panel_card_height(64),
            "height caps at four rows"
        );
        for count in [0usize, 1, 12, 32, 64] {
            let (surface_w, surface_h) = palette_panel_surface_size(count);
            assert_eq!(surface_w, PANEL_CARD_W + PANEL_SHADOW_MARGIN * 2);
            assert_eq!(
                surface_h,
                palette_panel_card_height(count) + PANEL_SHADOW_MARGIN * 2
            );
            assert_eq!(palette_panel_card_size(count).0, PANEL_CARD_W);
            assert!(palette_panel_hint_rect(count).bottom() < palette_panel_card_height(count));
            assert!(
                palette_panel_status_rect(count).bottom()
                    < palette_panel_hint_rect(count).top
            );
        }
        assert!(palette_panel_card_height(64) < 260, "panel stays compact");

        let first = palette_panel_tile_rect(12, 0).unwrap();
        assert_eq!((first.left, first.top), (PANEL_PAD_X, PANEL_GRID_TOP));
        assert_eq!((first.width, first.height), (PANEL_TILE_PX, PANEL_TILE_PX));
        assert!(first.width >= 24 && first.height >= 24);
        let eighth = palette_panel_tile_rect(12, 7).unwrap();
        assert_eq!(eighth.top, first.top);
        assert_eq!(eighth.left, first.left + 7 * PANEL_TILE_PITCH);
        assert!(eighth.right() <= PANEL_CARD_W - PANEL_PAD_X);
        let row2 = palette_panel_tile_rect(12, 8).unwrap();
        assert_eq!(row2.left, first.left);
        assert_eq!(row2.top, first.top + PANEL_TILE_PITCH);
        let last12 = palette_panel_tile_rect(12, 11).unwrap();
        assert_eq!(last12.left, first.left + 3 * PANEL_TILE_PITCH);
        assert!(last12.bottom() < palette_panel_card_height(12));
        assert!(palette_panel_tile_rect(12, 12).is_none());
        assert!(palette_panel_tile_rect(0, 0).is_none());

        let last64 = palette_panel_tile_rect(64, 63).unwrap();
        assert_eq!(last64.left, first.left + 7 * PANEL_TILE_PITCH);
        assert_eq!(last64.top, first.top + 3 * PANEL_TILE_PITCH);
        assert!(last64.right() <= PANEL_CARD_W - PANEL_PAD_X);
        assert!(last64.bottom() <= palette_panel_card_height(64) - PANEL_PAD_BOTTOM);
        assert!(palette_panel_tile_rect(64, 64).is_none());
        let page2_first = palette_panel_tile_rect(64, 32).unwrap();
        assert_eq!(page2_first, first, "page two reuses the 8x4 grid slots");
    }

    #[test]
    fn panel_page_indicator_appears_only_for_more_than_one_page() {
        assert_eq!(palette_panel_page_count(0), 1);
        assert_eq!(palette_panel_page_count(32), 1);
        assert_eq!(palette_panel_page_count(33), 2);
        assert_eq!(palette_panel_page_count(64), 2);
        assert_eq!(palette_panel_page_count(99), 2);
        assert_eq!(palette_panel_page_for_index(0), 0);
        assert_eq!(palette_panel_page_for_index(31), 0);
        assert_eq!(palette_panel_page_for_index(32), 1);
        assert_eq!(palette_panel_page_for_index(63), 1);

        for count in [0usize, 12, 32] {
            assert!(palette_panel_page_rect(count).is_none());
            assert_eq!(palette_panel_page_text(Lang::En, 0, 1), None);
            let title = palette_panel_title_rect(count);
            assert_eq!(title.right(), PANEL_CARD_W - PANEL_PAD_X);
        }
        for count in [33usize, 64] {
            let page = palette_panel_page_rect(count).expect("page indicator");
            let title = palette_panel_title_rect(count);
            assert!(title.right() + PANEL_PAGE_GAP <= page.left);
            assert!(page.right() <= PANEL_CARD_W - PANEL_PAD_X);
            assert_eq!(page.top, PANEL_PAD_TOP);
        }
        assert_eq!(
            palette_panel_page_text(Lang::En, 0, 2).as_deref(),
            Some("Page 1/2")
        );
        assert_eq!(
            palette_panel_page_text(Lang::Es, 1, 2).as_deref(),
            Some("Página 2/2")
        );
    }

    #[test]
    fn panel_paging_layout_and_hit_testing_resolve_global_swatches() {
        let work = Rect::new(0, 0, 1920, 1040).unwrap();
        let count = 40;
        let pos = palette_panel_surface_position(work, count);
        let card = palette_panel_card_screen_rect(pos, count);
        assert_eq!(card.width, PANEL_CARD_W);
        assert_eq!(card.height, palette_panel_card_height(count));

        let tile0 = palette_panel_tile_screen_rect(pos, count, 0).unwrap();
        let point0 = (tile0.left + 3, tile0.top + 3);
        assert_eq!(
            palette_panel_hit_test(point0, pos, count, 0),
            PalettePanelHit::Swatch(0)
        );
        assert_eq!(
            palette_panel_hit_test(point0, pos, count, 1),
            PalettePanelHit::Swatch(32),
            "the visible page maps the same slot to its global swatch"
        );
        assert_eq!(palette_panel_swatch_at(point0, pos, count, 0), Some(0));
        assert_eq!(
            palette_panel_swatch_at(point0, pos, count, 1),
            Some(32)
        );

        let last_page0 = palette_panel_tile_screen_rect(pos, count, 31).unwrap();
        let last_p0_point = (
            last_page0.left + last_page0.width / 2,
            last_page0.top + last_page0.height / 2,
        );
        assert_eq!(
            palette_panel_hit_test(last_p0_point, pos, count, 0),
            PalettePanelHit::Swatch(31)
        );
        let page1_last = palette_panel_tile_screen_rect(pos, count, 39).unwrap();
        assert_eq!(
            palette_panel_swatch_at(
                (page1_last.left + 1, page1_last.top + 1),
                pos,
                count,
                1
            ),
            Some(39)
        );
        let beyond = (page1_last.left + 2, page1_last.top + 2);
        assert_eq!(
            palette_panel_swatch_at(beyond, pos, 36, 1),
            None,
            "slots beyond the palette length have no swatch"
        );
        assert_eq!(
            palette_panel_hit_test(beyond, pos, 36, 1),
            PalettePanelHit::Empty,
            "empty card area is consumed without sampling"
        );

        let gap = (tile0.right() + 1, tile0.top + 2);
        assert_eq!(
            palette_panel_hit_test(gap, pos, count, 0),
            PalettePanelHit::Empty
        );
        let title_area = (card.left + 4, card.top + 4);
        assert_eq!(
            palette_panel_hit_test(title_area, pos, count, 0),
            PalettePanelHit::Empty
        );
        let outside = (card.left - 2, card.top - 2);
        assert_eq!(
            palette_panel_hit_test(outside, pos, count, 0),
            PalettePanelHit::Outside
        );
        assert_eq!(palette_panel_tile_screen_rect(pos, 0, 0), None);
        let empty_pos = palette_panel_surface_position(work, 0);
        let empty_card = palette_panel_card_screen_rect(empty_pos, 0);
        assert_eq!(
            palette_panel_hit_test(
                (empty_card.left + 4, empty_card.top + 4),
                empty_pos,
                0,
                0
            ),
            PalettePanelHit::Empty
        );
    }

    #[test]
    fn arrow_selection_moves_across_grid_pages_and_clamps_last_row() {
        assert_eq!(move_palette_selection(None, SelectionMove::Right, 0), None);
        assert_eq!(move_palette_selection(Some(0), SelectionMove::Left, 0), None);
        assert_eq!(move_palette_selection(None, SelectionMove::Right, 12), Some(0));
        assert_eq!(move_palette_selection(None, SelectionMove::Left, 12), Some(0));
        assert_eq!(move_palette_selection(Some(99), SelectionMove::Left, 12), Some(0));

        assert_eq!(move_palette_selection(Some(0), SelectionMove::Right, 12), Some(1));
        assert_eq!(move_palette_selection(Some(7), SelectionMove::Right, 12), Some(8));
        assert_eq!(
            move_palette_selection(Some(11), SelectionMove::Right, 12),
            Some(0),
            "right wraps from the last swatch"
        );
        assert_eq!(
            move_palette_selection(Some(0), SelectionMove::Left, 12),
            Some(11),
            "left wraps from the first swatch"
        );
        assert_eq!(move_palette_selection(Some(8), SelectionMove::Left, 12), Some(7));

        assert_eq!(move_palette_selection(Some(0), SelectionMove::Down, 12), Some(8));
        assert_eq!(
            move_palette_selection(Some(3), SelectionMove::Down, 12),
            Some(11)
        );
        assert_eq!(
            move_palette_selection(Some(6), SelectionMove::Down, 12),
            Some(11),
            "clamps the column to the last valid row"
        );
        assert_eq!(
            move_palette_selection(Some(8), SelectionMove::Down, 12),
            Some(8),
            "down clamps on the last row"
        );
        assert_eq!(move_palette_selection(Some(8), SelectionMove::Up, 12), Some(0));
        assert_eq!(move_palette_selection(Some(0), SelectionMove::Up, 12), Some(0));

        assert_eq!(
            move_palette_selection(Some(31), SelectionMove::Down, 64),
            Some(39)
        );
        assert_eq!(palette_panel_page_for_index(39), 1);
        assert_eq!(
            move_palette_selection(Some(32), SelectionMove::Up, 64),
            Some(24)
        );
        assert_eq!(palette_panel_page_for_index(24), 0);
        assert_eq!(
            move_palette_selection(Some(63), SelectionMove::Right, 64),
            Some(0)
        );
        assert_eq!(
            move_palette_selection(Some(0), SelectionMove::Left, 64),
            Some(63)
        );
        assert_eq!(palette_panel_page_for_index(63), 1);
        assert_eq!(
            move_palette_selection(Some(63), SelectionMove::Up, 64),
            Some(55)
        );
        assert_eq!(
            move_palette_selection(Some(2), SelectionMove::Down, 40),
            Some(10)
        );
        assert_eq!(
            move_palette_selection(Some(39), SelectionMove::Down, 40),
            Some(39)
        );
    }

    #[test]
    fn key_mapping_covers_tab_arrows_enter_space_digits_and_escape() {
        assert_eq!(
            map_overlay_key(VK_TAB_CODE, false),
            Some(OverlayKey::CyclePalette(1))
        );
        assert_eq!(
            map_overlay_key(VK_TAB_CODE, true),
            Some(OverlayKey::CyclePalette(-1))
        );
        assert_eq!(map_overlay_key(VK_ESCAPE_CODE, false), Some(OverlayKey::Close));
        assert_eq!(map_overlay_key(VK_ESCAPE_CODE, true), Some(OverlayKey::Close));
        assert_eq!(map_overlay_key(VK_ENTER_CODE, false), Some(OverlayKey::CopySelected));
        assert_eq!(map_overlay_key(VK_SPACE_CODE, false), Some(OverlayKey::CopySelected));
        assert_eq!(map_overlay_key(0x41, false), None);
        assert_eq!(map_overlay_key(0x53, false), None, "S is not an overlay action");

        assert_eq!(
            map_overlay_key(VK_LEFT_CODE, false),
            Some(OverlayKey::MoveSelection(SelectionMove::Left))
        );
        assert_eq!(
            map_overlay_key(VK_UP_CODE, false),
            Some(OverlayKey::MoveSelection(SelectionMove::Up))
        );
        assert_eq!(
            map_overlay_key(VK_RIGHT_CODE, false),
            Some(OverlayKey::MoveSelection(SelectionMove::Right))
        );
        assert_eq!(
            map_overlay_key(VK_DOWN_CODE, false),
            Some(OverlayKey::MoveSelection(SelectionMove::Down))
        );
        assert_eq!(map_overlay_key(VK_LEFT_CODE, true), None);
        assert_eq!(map_overlay_key(VK_ENTER_CODE, true), None);
        assert_eq!(map_overlay_key(VK_SPACE_CODE, true), None);

        for digit in 1..=9u32 {
            assert_eq!(
                map_overlay_key(0x30 + digit, false),
                Some(OverlayKey::CopyIndex(digit as usize - 1))
            );
            assert_eq!(
                map_overlay_key(0x60 + digit, false),
                Some(OverlayKey::CopyIndex(digit as usize - 1))
            );
        }
        assert_eq!(map_overlay_key(0x30, false), Some(OverlayKey::CopyIndex(9)));
        assert_eq!(map_overlay_key(0x60, false), Some(OverlayKey::CopyIndex(9)));

        assert_eq!(
            map_overlay_key_with_modifiers(VK_TAB_CODE, false, false, true, false),
            None,
            "Alt+Tab is never swallowed"
        );
        assert_eq!(
            map_overlay_key_with_modifiers(VK_DOWN_CODE, false, false, false, true),
            None,
            "Win+arrow is never swallowed"
        );
        assert_eq!(
            map_overlay_key_with_modifiers(VK_ENTER_CODE, false, true, false, false),
            None
        );
        assert_eq!(
            map_overlay_key_with_modifiers(0x39, false, true, false, false),
            None,
            "Ctrl+9 is left for the global hotkey/shortcuts"
        );
        assert_eq!(
            map_overlay_key_with_modifiers(0x31, true, false, false, false),
            None
        );
    }

    #[test]
    fn palette_cycle_inputs_map_wheel_and_persist_active_target() {
        assert_eq!(cycle_direction_for_wheel(120), Some(-1));
        assert_eq!(cycle_direction_for_wheel(-120), Some(1));
        assert_eq!(cycle_direction_for_wheel(0), None);
        assert_eq!(wheel_delta_from_mouse_data(120u32 << 16), 120);
        assert_eq!(
            wheel_delta_from_mouse_data(((-120i16 as u16) as u32) << 16),
            -120
        );
        assert_eq!(wheel_delta_from_mouse_data(0), 0);
        assert_eq!(
            cycle_direction_for_wheel(wheel_delta_from_mouse_data(120u32 << 16)),
            Some(-1)
        );

        assert!(!palette_cycling_enabled(0));
        assert!(!palette_cycling_enabled(1));
        assert!(palette_cycling_enabled(2));
        assert!(palette_cycling_enabled(3));

        let mut store = PaletteStore::defaults();
        let saves = Cell::new(0);
        assert!(cycle_active_palette(&mut store, 1, |candidate| {
            saves.set(saves.get() + 1);
            assert_eq!(candidate.active.as_deref(), Some("p2"));
            Ok(())
        }));
        assert_eq!(store.active.as_deref(), Some("p2"));
        assert_eq!(saves.get(), 1);
        assert!(cycle_active_palette(&mut store, -1, |_| {
            saves.set(saves.get() + 1);
            Ok(())
        }));
        assert_eq!(store.active.as_deref(), Some("p1"));
        assert_eq!(saves.get(), 2);
        assert!(cycle_active_palette(&mut store, -1, |_| {
            saves.set(saves.get() + 1);
            Ok(())
        }));
        assert_eq!(store.active.as_deref(), Some("p4"));

        let mut single = PaletteStore {
            palettes: vec![Palette {
                id: "p1".to_string(),
                name: "Only".to_string(),
                colors: Vec::new(),
            }],
            active: Some("p1".to_string()),
        };
        let called = Cell::new(false);
        assert!(!cycle_active_palette(&mut single, 1, |_| {
            called.set(true);
            Ok(())
        }));
        assert!(!called.get());
        assert_eq!(single.active.as_deref(), Some("p1"));

        let mut empty = PaletteStore {
            palettes: Vec::new(),
            active: None,
        };
        assert!(!cycle_active_palette(&mut empty, 1, |_| {
            called.set(true);
            Ok(())
        }));
        assert!(!called.get());
        assert_eq!(empty.active, None);

        let mut failing = PaletteStore::defaults();
        assert!(cycle_active_palette(&mut failing, 1, |_| {
            Err(std::io::Error::other("disk"))
        }));
        assert_eq!(failing.active.as_deref(), Some("p2"));
    }

    #[test]
    fn active_palette_view_reads_all_64_colors_and_cycles_flag() {
        let mut store = PaletteStore::defaults();
        let view = active_palette_view(&store).expect("defaults have active palette");
        assert_eq!(view.name, "Default");
        assert!(view.colors.is_empty());
        assert_eq!(view.page_count(), 1);
        assert!(view.can_cycle);

        store.set_active("p2").unwrap();
        let view = active_palette_view(&store).expect("Material active");
        assert_eq!(view.name, "Material");
        assert_eq!(view.colors.len(), 12);
        assert_eq!(view.colors[0], Rgb::new(0xf4, 0x43, 0x36));
        assert_eq!(view.page_count(), 1);
        assert!(view.can_cycle);

        let no_palettes = PaletteStore {
            palettes: Vec::new(),
            active: None,
        };
        assert!(active_palette_view(&no_palettes).is_none());

        let many: Vec<String> = (0..MAX_COLORS).map(|index| format!("#{index:06x}")).collect();
        let full = PaletteStore {
            palettes: vec![Palette {
                id: "p1".to_string(),
                name: "Big".to_string(),
                colors: many,
            }],
            active: Some("p1".to_string()),
        };
        let full_view = active_palette_view(&full).unwrap();
        assert_eq!(full_view.colors.len(), MAX_COLORS);
        assert_eq!(full_view.page_count(), 2);
        assert!(!full_view.can_cycle);

        let with_invalid = PaletteStore {
            palettes: vec![Palette {
                id: "p1".to_string(),
                name: "Mixed".to_string(),
                colors: vec![
                    "#ff0000".to_string(),
                    "bogus".to_string(),
                    "#00FF00".to_string(),
                ],
            }],
            active: Some("p1".to_string()),
        };
        let mixed = active_palette_view(&with_invalid).unwrap();
        assert_eq!(
            mixed.colors,
            vec![Rgb::new(255, 0, 0), Rgb::new(0, 255, 0)]
        );
    }

    #[test]
    fn confirmation_state_tracks_active_only() {
        let mut state = ConfirmState::default();
        assert!(!state.active);
        state.begin();
        assert!(state.active);
        state.end();
        assert_eq!(state, ConfirmState::default());
    }

    #[test]
    fn save_picked_color_classifies_added_duplicate_full_failure_and_missing() {
        let mut store = PaletteStore::defaults();
        assert_eq!(store.active.as_deref(), Some("p1"));
        let rgb = Rgb::new(0x12, 0x34, 0x56);
        let outcome = save_picked_color(&mut store, rgb, |candidate| {
            let palette = candidate.active_palette().expect("active palette");
            assert_eq!(palette.colors.last().map(String::as_str), Some("#123456"));
            Ok(())
        });
        assert_eq!(outcome, SaveOutcome::Added);
        assert_eq!(
            store
                .active_palette()
                .expect("active")
                .colors
                .last()
                .map(String::as_str),
            Some("#123456")
        );

        let mut persisted = false;
        let outcome = save_picked_color(&mut store, rgb, |_| {
            persisted = true;
            Ok(())
        });
        assert_eq!(outcome, SaveOutcome::AlreadyPresent);
        assert!(!persisted, "duplicate does not need a disk write");

        let snapshot = store.clone();
        let outcome = save_picked_color(&mut store, Rgb::new(0xaa, 0xbb, 0xcc), |_| {
            Err(std::io::Error::other("disk"))
        });
        assert_eq!(outcome, SaveOutcome::Failed);
        assert_eq!(store, snapshot, "failed persistence rolls back memory");

        let mut none = PaletteStore {
            palettes: Vec::new(),
            active: None,
        };
        let mut called = false;
        assert_eq!(
            save_picked_color(&mut none, rgb, |_| {
                called = true;
                Ok(())
            }),
            SaveOutcome::NoPalette
        );
        assert!(!called);

        let missing_active = PaletteStore {
            palettes: Vec::new(),
            active: Some("ghost".to_string()),
        };
        assert_eq!(
            save_picked_color(&mut { missing_active }, rgb, |_| Ok(())),
            SaveOutcome::NoPalette
        );

        let colors: Vec<String> = (0..MAX_COLORS)
            .map(|index| format!("#{index:06x}"))
            .collect();
        let mut full = PaletteStore {
            palettes: vec![Palette {
                id: "p1".to_string(),
                name: "Full".to_string(),
                colors,
            }],
            active: Some("p1".to_string()),
        };
        let snapshot = full.clone();
        let mut persisted = false;
        assert_eq!(
            save_picked_color(&mut full, Rgb::new(1, 2, 3), |_| {
                persisted = true;
                Ok(())
            }),
            SaveOutcome::Full
        );
        assert!(!persisted, "full palette rejects without touching disk");
        assert_eq!(full, snapshot, "full palette never evicts");
        assert_eq!(
            save_picked_color(&mut full, crate::color::parse_hex("#000000").unwrap(), |_| Ok(())),
            SaveOutcome::AlreadyPresent,
            "existing colour stays a no-op when full"
        );
        assert_eq!(full, snapshot);
    }

    #[test]
    fn pick_confirmation_text_is_localized_for_every_outcome_and_copy_failure() {
        assert_eq!(
            pick_confirmation_text(Lang::En, "#ff6a1a", true, SaveOutcome::Added, Some("Default")),
            "Copied #ff6a1a · Saved to Default"
        );
        assert_eq!(
            pick_confirmation_text(Lang::Es, "#ff6a1a", true, SaveOutcome::Added, Some("Default")),
            "Copiado #ff6a1a · Guardado en Default"
        );
        assert_eq!(
            pick_confirmation_text(Lang::En, "#ff6a1a", true, SaveOutcome::AlreadyPresent, Some("Default")),
            "Copied #ff6a1a · Already in Default"
        );
        assert_eq!(
            pick_confirmation_text(Lang::En, "#ff6a1a", true, SaveOutcome::Full, Some("Default")),
            "Copied #ff6a1a · Default is full"
        );
        assert_eq!(
            pick_confirmation_text(Lang::En, "#ff6a1a", true, SaveOutcome::Failed, Some("Default")),
            "Copied #ff6a1a · Could not save palette"
        );
        assert_eq!(
            pick_confirmation_text(Lang::En, "#ff6a1a", true, SaveOutcome::NoPalette, None),
            "Copied #ff6a1a"
        );
        assert_eq!(
            pick_confirmation_text(Lang::En, "rgb(255, 128, 0)", true, SaveOutcome::Added, Some("Default")),
            "Copied rgb(255, 128, 0) · Saved to Default"
        );
        assert_eq!(
            pick_confirmation_text(Lang::En, "#ff6a1a", false, SaveOutcome::Added, Some("Default")),
            "Copy failed · Saved to Default"
        );
        assert_eq!(
            pick_confirmation_text(Lang::Es, "#ff6a1a", false, SaveOutcome::Added, Some("Default")),
            "Error al copiar · Guardado en Default"
        );
        assert_eq!(
            pick_confirmation_text(Lang::En, "#ff6a1a", false, SaveOutcome::NoPalette, None),
            "Copy failed"
        );
        assert_eq!(
            pick_confirmation_text(Lang::Es, "#ff6a1a", false, SaveOutcome::NoPalette, None),
            "Error al copiar"
        );
    }

    #[test]
    fn confirmation_timing_is_a_short_readable_window() {
        assert_eq!(CONFIRMATION_MS, 1200);
        assert_eq!(PALETTE_TOAST_MS, 1200);
        assert!((900..=1500).contains(&CONFIRMATION_MS));
        assert!((900..=1500).contains(&PALETTE_TOAST_MS));
    }

    #[test]
    fn fill_bgra_rect_writes_bgra_and_clips() {
        let stride = 4 * 4;
        let mut pixels = vec![0u8; stride * 3];
        fill_bgra_rect(&mut pixels, stride, 1, 1, 2, 2, Rgb::new(10, 20, 30));
        assert_eq!(&pixels[(stride + 4)..(stride + 8)], &[30, 20, 10, 255]);
        assert_eq!(&pixels[(2 * stride + 8)..(2 * stride + 12)], &[30, 20, 10, 255]);
        assert_eq!(&pixels[0..4], &[0, 0, 0, 0]);

        fill_bgra_rect(&mut pixels, stride, 3, 2, 10, 10, Rgb::new(1, 2, 3));
        assert_eq!(&pixels[(2 * stride + 12)..(2 * stride + 16)], &[3, 2, 1, 255]);
        fill_bgra_rect(&mut pixels, stride, -5, -5, 2, 2, Rgb::new(9, 9, 9));
        assert_eq!(&pixels[0..4], &[0, 0, 0, 0]);
    }

    #[test]
    fn panel_hover_tracks_swatches_clears_and_shows_header_hex() {
        let mut store = PaletteStore::defaults();
        store.set_active("p2").unwrap();
        let view = active_palette_view(&store).expect("default active palette");
        let work = Rect::new(0, 0, 1920, 1040).unwrap();
        let count = view.colors.len();
        let position = palette_panel_surface_position(work, count);
        let tile = palette_panel_tile_screen_rect(position, count, 8).expect("tile 8");
        let point = (tile.left + tile.width / 2, tile.top + tile.height / 2);

        let mut hover = PalettePanelHover::default();
        assert!(hover.update_hover(point, position, count, 0));
        assert_eq!(hover.hovered, Some(8));
        assert!(!hover.update_hover(point, position, count, 0));
        assert_eq!(
            palette_panel_hover_hex(&view, hover.hovered).as_deref(),
            Some("#4caf50")
        );
        assert_eq!(
            palette_panel_hover_label(&view, &hover, Lang::En),
            "Saving to: Material · #4caf50"
        );
        assert_eq!(
            palette_panel_hover_label(&view, &hover, Lang::Es),
            "Guardando en: Material · #4caf50"
        );

        let outside = (position.0 - 12, position.1 - 12);
        assert!(hover.update_hover(outside, position, count, 0));
        assert_eq!(hover.hovered, None);
        assert_eq!(
            palette_panel_hover_label(&view, &hover, Lang::En),
            "Saving to: Material"
        );

        assert!(hover.update_hover(point, position, count, 0));
        assert!(hover.on_click_swatch(8));
        assert_eq!(hover.hovered, None, "click clears hover");
        assert_eq!(hover.pressed, Some(8));
        assert!(hover.clear_pressed());
        assert_eq!(hover.pressed, None, "pressed clears after click");
        assert!(hover.on_click_swatch(8));
        assert!(hover.reset());
        assert_eq!(hover, PalettePanelHover::default());
        assert!(!hover.update_hover(point, position, count, 1));
        assert_eq!(hover.hovered, None, "only the visible page is hoverable");
        assert_eq!(palette_panel_hover_hex(&view, Some(99)), None);
    }

    #[test]
    fn panel_hover_and_selected_swatch_feedback_is_distinct() {
        let color = Rgb::new(0x4c, 0xaf, 0x50);
        let accent = Rgb::new(76, 194, 255);
        assert_eq!(palette_panel_swatch_fill(color, false, false), color);
        let hovered = palette_panel_swatch_fill(color, true, false);
        let pressed = palette_panel_swatch_fill(color, false, true);
        assert_ne!(hovered, color);
        assert_ne!(pressed, hovered);
        assert_eq!(palette_panel_swatch_ring(accent, false, false), None);
        assert_eq!(
            palette_panel_swatch_ring(accent, true, false),
            Some((accent, 2))
        );
        assert_eq!(
            palette_panel_swatch_ring(accent, false, true),
            Some((accent, 3))
        );
        let (accent_ring, contrast_ring) = palette_panel_selection_ring(accent, color);
        assert_eq!(accent_ring, accent);
        assert_eq!(contrast_ring, contrast_text(color));
        assert_ne!(accent_ring, contrast_ring);
    }

    #[test]
    fn digits_copy_global_swatches_one_through_ten() {
        for digit in 1..=9u32 {
            assert_eq!(digit_swatch_index(0x30 + digit), Some(digit as usize - 1));
            assert_eq!(digit_swatch_index(0x60 + digit), Some(digit as usize - 1));
        }
        assert_eq!(digit_swatch_index(0x30), Some(9));
        assert_eq!(digit_swatch_index(0x60), Some(9));
        assert_eq!(digit_swatch_index(0x53), None, "S is not a quick-copy digit");
        assert_eq!(digit_swatch_index(0x0D), None);
        assert_eq!(digit_swatch_index(0x20), None);

        let colors: Vec<String> = (0..64)
            .map(|i| format!("#{i:02x}{i:02x}{i:02x}"))
            .collect();
        let store = PaletteStore {
            palettes: vec![Palette {
                id: "p1".into(),
                name: "Big".into(),
                colors,
            }],
            active: Some("p1".into()),
        };
        let view = active_palette_view(&store).unwrap();
        for digit in 1..=9u32 {
            let color = digit_swatch_color(&view, 0x30 + digit).expect("digit exists");
            let expected = (digit - 1) as u8;
            assert_eq!(color, Rgb::new(expected, expected, expected));
        }
        assert_eq!(digit_swatch_color(&view, 0x30), Some(Rgb::new(9, 9, 9)));
        assert_eq!(digit_swatch_color(&view, 0x56), None);
        assert_eq!(
            palette_swatch_color(&view, 32),
            Some(Rgb::new(32, 32, 32)),
            "selection/digits address global swatches across pages"
        );

        let five = color_store(&["#000000", "#010101", "#020202", "#030303", "#040404"]);
        let view = active_palette_view(&five).unwrap();
        assert_eq!(digit_swatch_color(&view, 0x35), Some(Rgb::new(4, 4, 4)));
        assert_eq!(digit_swatch_color(&view, 0x36), None);
        assert_eq!(digit_swatch_color(&view, 0x30), None);
    }

    #[test]
    fn click_classification_maps_panel_loupe_and_screen_pixel() {
        assert_eq!(
            classify_overlay_click(PalettePanelHit::Swatch(3), true),
            OverlayClickAction::CopySwatch(3)
        );
        assert_eq!(
            classify_overlay_click(PalettePanelHit::Empty, false),
            OverlayClickAction::Consume
        );
        assert_eq!(
            classify_overlay_click(PalettePanelHit::Outside, true),
            OverlayClickAction::Consume
        );
        assert_eq!(
            classify_overlay_click(PalettePanelHit::Outside, false),
            OverlayClickAction::SamplePixel
        );
        let swatch = classify_overlay_click(PalettePanelHit::Swatch(0), false);
        assert!(swatch.keeps_overlay_open());
        let screen = classify_overlay_click(PalettePanelHit::Outside, false);
        assert!(!screen.keeps_overlay_open());
        assert!(!OverlayClickAction::Consume.keeps_overlay_open());
    }

    #[test]
    fn palette_copy_stays_open_toasts_and_records_persisted_history() {
        let rgb = Rgb::new(255, 106, 26);
        let mut history = History::default();
        let persist_calls = Cell::new(0);
        let outcome = apply_palette_copy(
            &mut history,
            true,
            rgb,
            ColorFormat::Hex,
            Lang::En,
            |saved| {
                persist_calls.set(persist_calls.get() + 1);
                assert_eq!(saved.entries(), vec!["#ff6a1a".to_string()]);
                Ok(())
            },
        );
        assert!(outcome.keeps_overlay_open);
        assert!(outcome.recorded_history);
        assert!(!outcome.persist_failed);
        assert_eq!(persist_calls.get(), 1);
        assert_eq!(history.entries(), vec!["#ff6a1a".to_string()]);
        assert_eq!(
            outcome.toast,
            PaletteToast::Copied("Copied #ff6a1a".to_string())
        );
        assert!(!outcome.toast.is_error());

        let mut es_history = History::default();
        let es = apply_palette_copy(
            &mut es_history,
            true,
            rgb,
            ColorFormat::Rgb,
            Lang::Es,
            |_| Ok(()),
        );
        assert_eq!(
            es.toast,
            PaletteToast::Copied("Copiado rgb(255, 106, 26)".to_string())
        );
        assert_eq!(
            format_color(rgb, ColorFormat::Hsl),
            "hsl(21, 100%, 55%)"
        );
        assert_eq!(
            palette_copy_toast(Lang::En, true, rgb, ColorFormat::Hsl),
            PaletteToast::Copied("Copied hsl(21, 100%, 55%)".to_string())
        );

        let mut unchanged = History::default();
        let failed = apply_palette_copy(
            &mut unchanged,
            false,
            rgb,
            ColorFormat::Hex,
            Lang::En,
            |_| {
                panic!("failed clip must not persist history");
            },
        );
        assert!(failed.keeps_overlay_open);
        assert!(!failed.recorded_history);
        assert!(!failed.persist_failed);
        assert!(unchanged.is_empty());
        assert_eq!(
            failed.toast,
            PaletteToast::Failed("Could not copy the colour".to_string())
        );
        assert!(failed.toast.is_error());
        let failed_es = palette_copy_toast(Lang::Es, false, rgb, ColorFormat::Hex);
        assert_eq!(
            failed_es,
            PaletteToast::Failed("No se pudo copiar el color".to_string())
        );

        let mut save_failed = History::default();
        let failed_persist = apply_palette_copy(
            &mut save_failed,
            true,
            rgb,
            ColorFormat::Hex,
            Lang::En,
            |_| Err(std::io::Error::other("disk")),
        );
        assert!(failed_persist.persist_failed);
        assert!(failed_persist.keeps_overlay_open);
        assert!(failed_persist.recorded_history);
        assert_eq!(save_failed.entries(), vec!["#ff6a1a".to_string()]);

        let mut ring = History::default();
        for value in 0..25u8 {
            let outcome = apply_palette_copy(
                &mut ring,
                true,
                Rgb::new(value, 0, 0),
                ColorFormat::Hex,
                Lang::En,
                |_| Ok(()),
            );
            assert!(outcome.keeps_overlay_open);
        }
        assert_eq!(ring.len(), HISTORY_LIMIT);
        assert_eq!(ring.latest_color(), Some(Rgb::new(24, 0, 0)));
    }

    #[test]
    fn screen_pick_closes_while_palette_copy_stays_open() {
        let swatch_click = classify_overlay_click(PalettePanelHit::Swatch(5), false);
        assert!(swatch_click.keeps_overlay_open());
        let screen_click = classify_overlay_click(PalettePanelHit::Outside, false);
        assert_eq!(screen_click, OverlayClickAction::SamplePixel);
        assert!(!screen_click.keeps_overlay_open());

        let mut history = History::default();
        let outcome = apply_palette_copy(
            &mut history,
            true,
            Rgb::new(1, 2, 3),
            ColorFormat::Hex,
            Lang::En,
            |_| Ok(()),
        );
        assert!(outcome.keeps_overlay_open);
        assert!(outcome.recorded_history);

        let mut confirmation = ConfirmState::default();
        confirmation.begin();
        assert!(confirmation.active, "screen pick confirmation closes after the timer");
        confirmation.end();
        assert!(!confirmation.active);
    }

    #[test]
    fn header_labels_use_saving_to_wording_and_hover_hex() {
        assert_eq!(
            palette_panel_title_text(Lang::En, "Material", None),
            "Saving to: Material"
        );
        assert_eq!(
            palette_panel_title_text(Lang::Es, "Material", None),
            "Guardando en: Material"
        );
        assert_eq!(
            palette_panel_title_text(Lang::En, "Default", Some("#4caf50")),
            "Saving to: Default · #4caf50"
        );
        assert_eq!(
            palette_panel_title_text(Lang::Es, "Default", Some("#4caf50")),
            "Guardando en: Default · #4caf50"
        );
    }

    #[test]
    fn harmony_mode_state_machine_toggles_back_and_global_cancel_closes() {
        const H_KEY: u32 = 0x48;
        assert_eq!(
            map_overlay_key(H_KEY, false),
            Some(OverlayKey::ToggleHarmony)
        );
        assert_eq!(
            map_harmony_key(H_KEY, false),
            Some(OverlayKey::ToggleHarmony)
        );
        assert_eq!(
            map_overlay_key_for_mode(OverlayMode::Picker, H_KEY, false, false, false, false),
            Some(OverlayKey::ToggleHarmony)
        );
        assert_eq!(
            map_overlay_key_for_mode(OverlayMode::Harmony, H_KEY, false, false, false, false),
            Some(OverlayKey::ToggleHarmony)
        );
        assert_eq!(
            resolve_overlay_command(OverlayMode::Picker, OverlayKey::ToggleHarmony),
            OverlayCommand::EnterHarmony
        );
        assert_eq!(
            resolve_overlay_command(OverlayMode::Harmony, OverlayKey::ToggleHarmony),
            OverlayCommand::LeaveHarmony
        );
        assert_eq!(
            map_harmony_key(VK_ESCAPE_CODE, false),
            Some(OverlayKey::Back)
        );
        assert_eq!(
            resolve_overlay_command(OverlayMode::Harmony, OverlayKey::Back),
            OverlayCommand::LeaveHarmony
        );
        assert_eq!(
            map_overlay_key(VK_ESCAPE_CODE, false),
            Some(OverlayKey::Close)
        );
        assert_eq!(
            resolve_overlay_command(OverlayMode::Picker, OverlayKey::Close),
            OverlayCommand::Cancel
        );
        assert_eq!(
            resolve_overlay_command(OverlayMode::Picker, OverlayKey::GlobalCancel),
            OverlayCommand::Cancel
        );
        assert_eq!(
            resolve_overlay_command(OverlayMode::Harmony, OverlayKey::GlobalCancel),
            OverlayCommand::Cancel,
            "global hotkey/right click always closes everything"
        );
        assert_eq!(
            map_harmony_key(0x41, false),
            Some(OverlayKey::AppendToPalette)
        );
        assert_eq!(map_overlay_key(0x41, false), None);
        assert_eq!(
            resolve_overlay_command(OverlayMode::Picker, OverlayKey::AppendToPalette),
            OverlayCommand::Ignore
        );
        assert_eq!(
            resolve_overlay_command(OverlayMode::Harmony, OverlayKey::AppendToPalette),
            OverlayCommand::AppendToPalette
        );
        assert_eq!(
            map_harmony_key(0x48, false),
            Some(OverlayKey::ToggleHarmony)
        );
        assert_eq!(
            map_overlay_key_with_modifiers(0x48, false, false, true, false),
            None,
            "Alt+H passes through"
        );
    }

    #[test]
    fn harmony_base_resolution_follows_documented_precedence() {
        let live = Rgb::new(1, 2, 3);
        let selected = Rgb::new(4, 5, 6);
        let hovered = Rgb::new(7, 8, 9);
        let picked = Rgb::new(10, 11, 12);
        let base_input = HarmonyBaseInput {
            picked_confirmation: Some(picked),
            hovered_swatch: Some(hovered),
            panel_pointer_inside: true,
            selected_swatch: Some(selected),
            last_copied_swatch: Some(selected),
            live_color: live,
        };
        assert_eq!(
            resolve_harmony_base(&base_input),
            (picked, HarmonyBaseSource::Picked)
        );
        let no_pick = HarmonyBaseInput {
            picked_confirmation: None,
            ..base_input
        };
        assert_eq!(
            resolve_harmony_base(&no_pick),
            (hovered, HarmonyBaseSource::HoveredSwatch)
        );
        let pointer_over_panel = HarmonyBaseInput {
            hovered_swatch: None,
            ..no_pick
        };
        assert_eq!(
            resolve_harmony_base(&pointer_over_panel),
            (selected, HarmonyBaseSource::SelectedSwatch)
        );
        let pointer_over_screen = HarmonyBaseInput {
            panel_pointer_inside: false,
            ..pointer_over_panel
        };
        assert_eq!(
            resolve_harmony_base(&pointer_over_screen),
            (selected, HarmonyBaseSource::LastCopiedSwatch)
        );
        let live_only = HarmonyBaseInput {
            last_copied_swatch: None,
            ..pointer_over_screen
        };
        assert_eq!(
            resolve_harmony_base(&live_only),
            (live, HarmonyBaseSource::LiveColor)
        );
    }

    #[test]
    fn harmony_scheme_cycling_follows_all_order_and_wraps() {
        let base = Rgb::new(51, 102, 204);
        let first = HarmonyScheme::ALL[0];
        let last = *HarmonyScheme::ALL.last().unwrap();
        let mut state = HarmonyState::new(base, first);
        for expected in HarmonyScheme::ALL.iter().skip(1) {
            state.cycle_scheme(1);
            assert_eq!(state.scheme(), *expected);
        }
        state.cycle_scheme(1);
        assert_eq!(state.scheme(), first, "forward cycling wraps");
        state.cycle_scheme(-1);
        assert_eq!(state.scheme(), last, "backward cycling wraps");
        assert_eq!(cycle_harmony_scheme(first, -1), last);
        assert_eq!(cycle_harmony_scheme(last, 1), first);
        assert_eq!(
            map_harmony_key(VK_TAB_CODE, false),
            Some(OverlayKey::CycleScheme(1))
        );
        assert_eq!(
            map_harmony_key(VK_TAB_CODE, true),
            Some(OverlayKey::CycleScheme(-1))
        );
        assert_eq!(
            resolve_overlay_command(OverlayMode::Harmony, OverlayKey::CycleScheme(-1)),
            OverlayCommand::CycleScheme(-1)
        );
        assert_eq!(cycle_direction_for_wheel(120), Some(-1));
        assert_eq!(cycle_direction_for_wheel(-120), Some(1));
    }

    #[test]
    fn harmony_state_caches_tokens_per_base_and_scheme() {
        let base = Rgb::new(51, 102, 204);
        let other = Rgb::new(200, 50, 20);
        let mut state = HarmonyState::new(base, HarmonyScheme::Complementary);
        let tokens = state.tokens().to_vec();
        state.set_base(base);
        assert_eq!(state.tokens(), tokens.as_slice(), "same base reuses tokens");
        state.set_scheme(HarmonyScheme::Complementary);
        assert_eq!(state.tokens(), tokens.as_slice(), "same scheme reuses tokens");
        state.set_base(other);
        assert_eq!(state.base(), other);
        assert_eq!(state.tokens(), harmony_tokens(other, HarmonyScheme::Complementary).as_slice());
        state.set_scheme(HarmonyScheme::Triadic);
        assert_eq!(state.tokens(), harmony_tokens(other, HarmonyScheme::Triadic).as_slice());
    }

    #[test]
    fn harmony_selection_navigation_matches_ring_and_row_layouts() {
        assert_eq!(
            move_harmony_selection(None, SelectionMove::Right, 0, HarmonyScheme::Complementary),
            None
        );
        let ring = HarmonyScheme::Complementary;
        assert_eq!(move_harmony_selection(Some(0), SelectionMove::Right, 2, ring), Some(1));
        assert_eq!(move_harmony_selection(Some(1), SelectionMove::Right, 2, ring), Some(0));
        assert_eq!(move_harmony_selection(Some(0), SelectionMove::Left, 2, ring), Some(1));
        assert_eq!(move_harmony_selection(Some(0), SelectionMove::Down, 2, ring), Some(1));
        assert_eq!(move_harmony_selection(Some(1), SelectionMove::Up, 2, ring), Some(0));

        let row = HarmonyScheme::Monochromatic;
        assert_eq!(move_harmony_selection(Some(0), SelectionMove::Right, 5, row), Some(1));
        assert_eq!(move_harmony_selection(Some(0), SelectionMove::Left, 5, row), Some(4));
        assert_eq!(move_harmony_selection(Some(2), SelectionMove::Up, 5, row), Some(2));
        assert_eq!(move_harmony_selection(Some(2), SelectionMove::Down, 5, row), Some(2));

        let neutral = HarmonyScheme::NeutralAccent;
        assert_eq!(move_harmony_selection(Some(0), SelectionMove::Down, 6, neutral), Some(4));
        assert_eq!(move_harmony_selection(Some(4), SelectionMove::Down, 6, neutral), Some(4));
        assert_eq!(move_harmony_selection(Some(4), SelectionMove::Up, 6, neutral), Some(0));
        assert_eq!(move_harmony_selection(Some(2), SelectionMove::Down, 6, neutral), Some(5));
        assert_eq!(move_harmony_selection(Some(1), SelectionMove::Right, 6, neutral), Some(2));
        assert_eq!(move_harmony_selection(Some(3), SelectionMove::Right, 6, neutral), Some(4));
        assert_eq!(move_harmony_selection(Some(5), SelectionMove::Right, 6, neutral), Some(0));

        let pairs = HarmonyScheme::ContrastPairs;
        assert_eq!(move_harmony_selection(Some(0), SelectionMove::Down, 5, pairs), Some(3));
        assert_eq!(move_harmony_selection(Some(3), SelectionMove::Down, 5, pairs), Some(3));
        assert_eq!(move_harmony_selection(Some(2), SelectionMove::Down, 5, pairs), Some(4));
        assert_eq!(move_harmony_selection(Some(4), SelectionMove::Up, 5, pairs), Some(1));

        let base = Rgb::new(51, 102, 204);
        let mut state = HarmonyState::new(base, HarmonyScheme::NeutralAccent);
        assert_eq!(state.tokens().len(), 6);
        assert!(state.select(5));
        assert_eq!(state.selected_index(), Some(5));
        state.set_scheme(HarmonyScheme::Complementary);
        assert_eq!(state.selected_index(), Some(state.tokens().len() - 1));
        assert!(state.selected_index().unwrap() < state.tokens().len());
        let gray = HarmonyState::new(Rgb::new(128, 128, 128), HarmonyScheme::Complementary);
        assert_eq!(gray.tokens().len(), 1);
        assert_eq!(gray.selected_index(), Some(0));
        assert!(gray.tokens()[0].is_base);
    }

    #[test]
    fn harmony_layout_rects_stay_inside_card_and_targets_are_large_enough() {
        for base in [
            Rgb::new(51, 102, 204),
            Rgb::new(128, 128, 128),
            Rgb::new(0, 0, 0),
        ] {
            for scheme in HarmonyScheme::ALL {
                let tokens = harmony_tokens(base, scheme);
                let rects = harmony_token_rects(&tokens, scheme);
                assert_eq!(rects.len(), tokens.len(), "{}", scheme.id());
                let content = harmony_content_rect();
                for (index, rect) in rects.iter().enumerate() {
                    assert!(
                        rect.width >= 28 && rect.height >= 28,
                        "{} token {index} too small: {rect:?}",
                        scheme.id()
                    );
                    assert!(
                        rect.left >= content.left
                            && rect.top >= content.top
                            && rect.right() <= content.right()
                            && rect.bottom() <= content.bottom(),
                        "{} token {index} outside content {content:?}: {rect:?}",
                        scheme.id()
                    );
                    assert!(rect.left >= 0 && rect.top >= 0);
                    assert!(rect.right() <= HARMONY_CARD_W);
                    assert!(rect.bottom() <= HARMONY_CARD_H);
                }
                match harmony_layout_kind(scheme) {
                    HarmonyLayoutKind::RadialRing => {
                        let center_x = content.left + content.width / 2;
                        let center_y = content.top + content.height / 2;
                        let base_rect = rects[0];
                        assert_eq!(base_rect.left + base_rect.width / 2, center_x);
                        assert_eq!(base_rect.top + base_rect.height / 2, center_y);
                        for (index, rect) in rects.iter().enumerate().skip(1) {
                            let cx = rect.left + rect.width / 2;
                            let cy = rect.top + rect.height / 2;
                            let distance = (((cx - center_x).pow(2)
                                + (cy - center_y).pow(2)) as f64)
                                .sqrt();
                            assert!(
                                (distance - f64::from(HARMONY_RING_RADIUS)).abs() <= 1.5,
                                "{} token {index} ring distance {distance}",
                                scheme.id()
                            );
                            let token_offset = tokens[index].hue_offset_deg.unwrap() as f64;
                            let angle = (token_offset - 90.0).to_radians();
                            let expected_x =
                                f64::from(center_x) + f64::from(HARMONY_RING_RADIUS) * angle.cos();
                            let expected_y =
                                f64::from(center_y) + f64::from(HARMONY_RING_RADIUS) * angle.sin();
                            assert!((cx as f64 - expected_x).abs() <= 1.5, "{} x", scheme.id());
                            assert!((cy as f64 - expected_y).abs() <= 1.5, "{} y", scheme.id());
                        }
                    }
                    _ => {
                        for pair in rects.windows(2) {
                            let (a, b) = (pair[0], pair[1]);
                            assert!(
                                b.top > a.top || (b.top == a.top && b.left > a.left),
                                "{} tokens must follow vector order: {a:?} then {b:?}",
                                scheme.id()
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn harmony_hit_testing_and_click_classification_cover_tokens_card_and_screen() {
        let work = Rect::new(0, 0, 1920, 1040).unwrap();
        let position = harmony_panel_surface_position(work);
        let card = harmony_panel_card_screen_rect(position);
        assert_eq!(card.left + card.width / 2, work.left + work.width / 2);
        assert_eq!(card.bottom(), work.bottom() - PANEL_DOCK_GAP);
        assert_eq!(harmony_panel_reservation(work).edge, position.1);

        let tokens = harmony_tokens(Rgb::new(51, 102, 204), HarmonyScheme::Triadic);
        let rects = harmony_token_rects(&tokens, HarmonyScheme::Triadic);
        for (index, rect) in rects.iter().enumerate() {
            let point = (
                position.0 + HARMONY_SHADOW_MARGIN + rect.left + rect.width / 2,
                position.1 + HARMONY_SHADOW_MARGIN + rect.top + rect.height / 2,
            );
            assert_eq!(
                harmony_panel_hit_test(point, position, &tokens, HarmonyScheme::Triadic),
                HarmonyPanelHit::Token(index)
            );
        }
        let empty = (card.left + 4, card.top + 4);
        assert_eq!(
            harmony_panel_hit_test(empty, position, &tokens, HarmonyScheme::Triadic),
            HarmonyPanelHit::Empty
        );
        let outside = (card.left - 4, card.top - 4);
        assert_eq!(
            harmony_panel_hit_test(outside, position, &tokens, HarmonyScheme::Triadic),
            HarmonyPanelHit::Outside
        );
        assert_eq!(
            classify_harmony_click(HarmonyPanelHit::Token(2)),
            HarmonyClickAction::CopyToken(2)
        );
        assert_eq!(
            classify_harmony_click(HarmonyPanelHit::Empty),
            HarmonyClickAction::Consume
        );
        assert_eq!(
            classify_harmony_click(HarmonyPanelHit::Outside),
            HarmonyClickAction::Consume,
            "screen clicks are no-ops in Harmony mode"
        );
        assert!(HarmonyClickAction::CopyToken(0).keeps_overlay_open());
        assert!(HarmonyClickAction::Consume.keeps_overlay_open());

        let bounds = Rect::new(0, 0, 1920, 1080).unwrap();
        let reservation = harmony_panel_reservation(work);
        let loupe = clamp_loupe_position_avoiding_panel(
            (960, 1000),
            (PANEL_W, PANEL_H),
            bounds,
            LOUPE_GAP,
            Some(reservation),
        );
        assert!(loupe.1 + PANEL_H <= reservation.edge - LOUPE_GAP);
    }

    #[test]
    fn harmony_copy_mapping_formats_tokens_and_records_history() {
        let base = Rgb::new(51, 102, 204);
        let state = HarmonyState::new(base, HarmonyScheme::Triadic);
        assert_eq!(state.tokens().len(), 3);
        assert!(state.tokens()[0].is_base);
        assert_eq!(harmony_token_index_for_digit(0x31), Some(1));
        assert_eq!(harmony_token_index_for_digit(0x39), Some(9));
        assert_eq!(harmony_token_index_for_digit(0x30), Some(10));
        assert_eq!(harmony_token_index_for_digit(0x53), None);
        assert_eq!(
            map_harmony_key(0x31, false),
            Some(OverlayKey::CopyIndex(1))
        );
        assert_eq!(
            map_harmony_key(0x30, false),
            Some(OverlayKey::CopyIndex(10))
        );
        assert_eq!(
            map_harmony_key(VK_ENTER_CODE, false),
            Some(OverlayKey::CopySelected)
        );
        assert_eq!(
            map_harmony_key(VK_SPACE_CODE, false),
            Some(OverlayKey::CopySelected)
        );
        assert_eq!(state.token_for_digit(0x32), Some(2));
        assert_eq!(state.token_for_digit(0x33), None);

        let token = state.tokens()[1].clone();
        let formatted = format_color(token.rgb, ColorFormat::Rgb);
        let mut history = History::default();
        let outcome = apply_palette_copy(
            &mut history,
            true,
            token.rgb,
            ColorFormat::Rgb,
            Lang::En,
            |_| Ok(()),
        );
        assert!(outcome.keeps_overlay_open);
        assert!(outcome.recorded_history);
        assert_eq!(history.entries(), vec![token.hex.clone()]);
        assert_eq!(outcome.toast.text(), format!("Copied {formatted}"));
        assert_eq!(
            format_color(token.rgb, ColorFormat::Hex),
            token.hex,
            "history keeps canonical lowercase hex"
        );
    }

    #[test]
    fn harmony_append_dedupes_caps_full_and_handles_save_failure() {
        let base = Rgb::new(51, 102, 204);
        let tokens = harmony_tokens(base, HarmonyScheme::Complementary);
        assert_eq!(tokens.len(), 2);

        let mut store = color_store(&[]);
        let persist_calls = Cell::new(0);
        let outcome = append_harmony_tokens(&mut store, &tokens, |candidate| {
            persist_calls.set(persist_calls.get() + 1);
            let palette = candidate.active_palette().expect("active");
            assert_eq!(palette.colors, vec![tokens[0].hex.clone(), tokens[1].hex.clone()]);
            Ok(())
        });
        assert_eq!(outcome.added, 2);
        assert_eq!(outcome.duplicates, 0);
        assert_eq!(outcome.full_skipped, 0);
        assert!(!outcome.save_failed && !outcome.no_palette);
        assert_eq!(outcome.palette_name, "Test");
        assert_eq!(persist_calls.get(), 1);
        assert_eq!(
            harmony_append_toast(Lang::En, &outcome),
            PaletteToast::Copied("Added 2 colours to Test".to_string())
        );
        assert_eq!(
            harmony_append_toast(Lang::Es, &outcome),
            PaletteToast::Copied("Añadidos 2 colores a Test".to_string())
        );

        let again = append_harmony_tokens(&mut store, &tokens, |_| {
            panic!("duplicates must not write to disk");
        });
        assert_eq!(again.added, 0);
        assert_eq!(again.duplicates, 2);
        assert_eq!(
            harmony_append_toast(Lang::En, &again),
            PaletteToast::Copied("All colours are already in Test".to_string())
        );
        assert_eq!(
            harmony_append_toast(Lang::Es, &again),
            PaletteToast::Copied("Todos los colores ya están en Test".to_string())
        );

        let mut partial = color_store(&[tokens[0].hex.as_str()]);
        let partial_outcome = append_harmony_tokens(&mut partial, &tokens, |_| Ok(()));
        assert_eq!(partial_outcome.added, 1);
        assert_eq!(partial_outcome.duplicates, 1);
        assert_eq!(
            harmony_append_toast(Lang::En, &partial_outcome),
            PaletteToast::Copied("Added 1 colours to Test · 1 skipped".to_string())
        );

        let dup_tokens = vec![tokens[0].clone(), tokens[0].clone()];
        let mut dedupe_store = color_store(&[]);
        let dedupe = append_harmony_tokens(&mut dedupe_store, &dup_tokens, |_| Ok(()));
        assert_eq!(dedupe.added, 1);
        assert_eq!(dedupe.duplicates, 1);

        let ramp_tokens = harmony_tokens(Rgb::new(0x12, 0x34, 0x56), HarmonyScheme::TonalRamp);
        let existing: Vec<String> = (0..62).map(|index| format!("#0000{index:02x}")).collect();
        let mut near_full = PaletteStore {
            palettes: vec![Palette {
                id: "p1".to_string(),
                name: "Full".to_string(),
                colors: existing.clone(),
            }],
            active: Some("p1".to_string()),
        };
        let partial_full = append_harmony_tokens(&mut near_full, &ramp_tokens, |_| Ok(()));
        assert_eq!(partial_full.added, 2);
        assert_eq!(partial_full.full_skipped, 4);
        assert_eq!(
            harmony_append_toast(Lang::En, &partial_full),
            PaletteToast::Copied("Added 2 colours to Full · 4 skipped".to_string())
        );
        let colors = &near_full.palettes[0].colors;
        assert_eq!(colors.len(), MAX_COLORS);
        assert_eq!(colors[..62], existing[..]);
        assert_eq!(colors[62], ramp_tokens[0].hex);
        assert_eq!(colors[63], ramp_tokens[1].hex);

        let mut full = PaletteStore {
            palettes: vec![Palette {
                id: "p1".to_string(),
                name: "Full".to_string(),
                colors: (0..MAX_COLORS)
                    .map(|index| format!("#00{index:04x}"))
                    .collect(),
            }],
            active: Some("p1".to_string()),
        };
        let snapshot = full.clone();
        let full_outcome = append_harmony_tokens(&mut full, &tokens, |_| {
            panic!("full palette must not write to disk")
        });
        assert_eq!(full_outcome.added, 0);
        assert_eq!(full_outcome.full_skipped, 2);
        assert_eq!(full, snapshot, "full palette never evicts");
        assert_eq!(
            harmony_append_toast(Lang::En, &full_outcome),
            PaletteToast::Copied("Full is full · 2 skipped".to_string())
        );

        let mut failing = color_store(&[]);
        let snapshot = failing.clone();
        let failed = append_harmony_tokens(&mut failing, &tokens, |_| {
            Err(std::io::Error::other("disk"))
        });
        assert!(failed.save_failed);
        assert_eq!(failing, snapshot, "failed persistence rolls back memory");
        assert_eq!(
            harmony_append_toast(Lang::En, &failed),
            PaletteToast::Failed("Could not save palette".to_string())
        );
        assert_eq!(
            harmony_append_toast(Lang::Es, &failed),
            PaletteToast::Failed("No se pudo guardar la paleta".to_string())
        );

        let mut no_active = PaletteStore {
            palettes: Vec::new(),
            active: None,
        };
        let missing = append_harmony_tokens(&mut no_active, &tokens, |_| {
            panic!("no palette must not persist")
        });
        assert!(missing.no_palette);
        assert_eq!(
            harmony_append_toast(Lang::En, &missing),
            PaletteToast::Failed("Could not save palette".to_string())
        );
    }

    #[test]
    fn harmony_contrast_badges_details_and_header_text_are_localized() {
        assert_eq!(harmony_contrast_badge(7.2, Lang::En), "7.2:1 AAA");
        assert_eq!(harmony_contrast_badge(7.2, Lang::Es), "7.2:1 AAA");
        assert_eq!(harmony_contrast_badge(4.5, Lang::En), "4.5:1 AA");
        assert_eq!(harmony_contrast_badge(4.4, Lang::En), "4.4:1");
        assert_eq!(harmony_contrast_badge(2.1, Lang::En), "2.1:1");
        assert_eq!(harmony_contrast_badge(7.04, Lang::En), "7.0:1 AAA");

        let tokens = harmony_tokens(Rgb::new(16, 16, 16), HarmonyScheme::ContrastPairs);
        let light = tokens
            .iter()
            .find(|token| token.role == "On-Base Light")
            .expect("On-Base Light");
        assert!(light.contrast_ratio.unwrap() >= 7.0);
        let en = harmony_details_text(Lang::En, light);
        assert!(en.starts_with("On-base light · "), "{en}");
        assert!(en.contains(&light.hex), "{en}");
        assert!(en.ends_with("AAA"), "{en}");
        let es = harmony_details_text(Lang::Es, light);
        assert!(es.starts_with("Sobre base claro · "), "{es}");
        assert!(es.ends_with("AAA"), "{es}");

        let plain = harmony_tokens(Rgb::new(51, 102, 204), HarmonyScheme::Complementary)
            .pop()
            .unwrap();
        assert_eq!(
            harmony_details_text(Lang::En, &plain),
            format!("Complement · {}", plain.hex)
        );
        assert_eq!(
            harmony_details_text(Lang::Es, &plain),
            format!("Complementario · {}", plain.hex)
        );
        assert_eq!(
            harmony_scheme_header_text(Lang::En, HarmonyScheme::Complementary),
            "Complementary · 1/10"
        );
        assert_eq!(
            harmony_scheme_header_text(Lang::Es, HarmonyScheme::ContrastPairs),
            "Pares de contraste · 10/10"
        );
        assert_eq!(
            crate::i18n::tr(Lang::En, crate::i18n::OVERLAY_HARMONY_HINT),
            "Tab: scheme · arrows: select · Enter: copy · A: add to palette · H/Esc: back"
        );
        assert_eq!(
            crate::i18n::tr(Lang::Es, crate::i18n::OVERLAY_HARMONY_HINT),
            "Tab: esquema · flechas: elegir · Intro: copiar · A: añadir a paleta · H/Esc: volver"
        );
    }

    #[test]
    fn harmony_panel_base_draws_accent_card_with_transparent_shadow() {
        let palette = overlay_palette(None);
        let base = build_harmony_panel_base(palette);
        assert_eq!(
            base.len(),
            (HARMONY_CARD_W + HARMONY_SHADOW_MARGIN * 2) as usize
                * (HARMONY_CARD_H + HARMONY_SHADOW_MARGIN * 2) as usize
                * 4
        );
        assert_eq!(base[3], 0, "surface corner stays transparent");
        let stride = (HARMONY_CARD_W + HARMONY_SHADOW_MARGIN * 2) as usize * 4;
        let cx = HARMONY_SHADOW_MARGIN + HARMONY_CARD_W / 2;
        let cy = HARMONY_SHADOW_MARGIN + HARMONY_CARD_H / 2;
        let offset = cy as usize * stride + cx as usize * 4;
        assert_eq!(base[offset + 3], 255);
        assert_eq!(
            &base[offset..offset + 3],
            &[palette.card_bg.b, palette.card_bg.g, palette.card_bg.r]
        );
    }
}

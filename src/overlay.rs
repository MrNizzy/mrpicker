//! Non-activating picking overlay: a static dimmed snapshot layer plus a
//! rounded magnifier loupe card that follows the cursor while temporary
//! low-level hooks are installed.

use crate::capture::{CaptureError, VirtualScreen};
use crate::color::Rgb;
use crate::i18n::Lang;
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
/// Timer that completes a palette-bar docking dwell without further mouse input.
pub const DOCK_TIMER_ID: usize = 3;
/// Percentage of the work area at the top/bottom that triggers a bar flip.
pub const DOCK_BAND_PERCENT: i32 = 15;
/// How long the pointer must dwell in a trigger band before the bar flips.
pub const DOCK_DWELL_MS: u32 = 270;
/// Inflate (px) around the bar card where docking never flips (sticky guard).
pub const BAR_STICKY_INFLATE: i32 = 4;
pub const VK_LEFT_CODE: u32 = 0x25;
pub const VK_RIGHT_CODE: u32 = 0x27;
pub const BAR_TILE_PX: i32 = 24;
pub const BAR_TILE_GAP: i32 = 4;
pub const BAR_TILE_PITCH: i32 = BAR_TILE_PX + BAR_TILE_GAP;
pub const BAR_TILE_RADIUS: i32 = 6;
pub const BAR_MAX_TILES: usize = 16;
pub const BAR_OVERFLOW_GAP: i32 = 4;
pub const BAR_OVERFLOW_CHIP_W: i32 = 34;
pub const BAR_CARD_MIN_W: i32 = 220;
pub const BAR_PAD_X: i32 = 18;
pub const BAR_PAD_TOP: i32 = 8;
pub const BAR_NAME_HEIGHT: i32 = 16;
pub const BAR_HINT_TOP: i32 = BAR_PAD_TOP + BAR_NAME_HEIGHT;
pub const BAR_HINT_HEIGHT: i32 = 14;
pub const BAR_GRID_TOP: i32 = BAR_HINT_TOP + BAR_HINT_HEIGHT + 6;
pub const BAR_PAD_BOTTOM: i32 = 10;
pub const BAR_CARD_H: i32 = BAR_GRID_TOP + BAR_TILE_PX + BAR_PAD_BOTTOM;
pub const BAR_CARD_RADIUS: i32 = 14;
pub const BAR_SHADOW_MARGIN: i32 = 10;
pub const BAR_DOCK_GAP: i32 = 24;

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
    assert!(BAR_MAX_TILES == 16);
    assert!(BAR_TILE_PITCH == BAR_TILE_PX + BAR_TILE_GAP);
    assert!(DOCK_BAND_PERCENT == 15);
    assert!(DOCK_DWELL_MS >= 250 && DOCK_DWELL_MS <= 300);
    assert!(BAR_GRID_TOP + BAR_TILE_PX + BAR_PAD_BOTTOM == BAR_CARD_H);
    assert!(BAR_CARD_H >= 64 && BAR_CARD_H <= 84);
    assert!(BAR_CARD_H + BAR_SHADOW_MARGIN * 2 < PANEL_H);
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

/// Active palette snapshot used by the overlay strip and pick confirmation.
/// `colors` holds at most the first `BAR_MAX_TILES` colours; `total_colors`
/// keeps the full valid count so the bar can show an overflow chip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivePaletteView {
    pub name: String,
    pub colors: Vec<Rgb>,
    pub total_colors: usize,
    pub can_cycle: bool,
}

impl ActivePaletteView {
    /// The strip is omitted when there are no valid colours to draw.
    pub fn has_strip(&self) -> bool {
        !self.colors.is_empty()
    }

    /// Number of valid colours beyond the first `BAR_MAX_TILES` swatches.
    pub fn overflow(&self) -> usize {
        self.total_colors.saturating_sub(BAR_MAX_TILES)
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
pub enum PaletteBarHit {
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

/// Arrow-key mapping: Left = previous, Right = next.
pub fn cycle_direction_for_key(vk: u32) -> Option<i8> {
    match vk {
        VK_LEFT_CODE => Some(-1),
        VK_RIGHT_CODE => Some(1),
        _ => None,
    }
}

/// Mouse-wheel mapping: wheel up = previous, wheel down = next.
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

/// Number of overflow colours beyond the first `BAR_MAX_TILES` swatches.
pub fn palette_bar_overflow_count(color_count: usize) -> usize {
    color_count.saturating_sub(BAR_MAX_TILES)
}

/// Informational `+N` overflow chip label, or `None` when there is no overflow.
pub fn palette_bar_overflow_text(color_count: usize) -> Option<String> {
    let overflow = palette_bar_overflow_count(color_count);
    (overflow > 0).then(|| format!("+{overflow}"))
}

/// Width of the single swatch row (first 16 tiles plus optional overflow chip).
fn palette_bar_row_width(color_count: usize) -> Option<i32> {
    let count = color_count.min(BAR_MAX_TILES);
    if count == 0 {
        return None;
    }
    let tiles_w = count as i32 * BAR_TILE_PX + (count as i32 - 1) * BAR_TILE_GAP;
    let extra = if palette_bar_overflow_count(color_count) > 0 {
        BAR_OVERFLOW_GAP + BAR_OVERFLOW_CHIP_W
    } else {
        0
    };
    Some(tiles_w + extra)
}

/// Card width of the stationary palette bar for `color_count` total colours.
/// Returns `None` when the bar is omitted (no colours).
pub fn palette_bar_card_width(color_count: usize) -> Option<i32> {
    let row_w = palette_bar_row_width(color_count)?;
    Some((row_w + BAR_PAD_X * 2).max(BAR_CARD_MIN_W))
}

/// Full layered surface size of the palette bar (card plus shadow margin).
pub fn palette_bar_surface_size(color_count: usize) -> Option<(i32, i32)> {
    let card_w = palette_bar_card_width(color_count)?;
    Some((
        card_w + BAR_SHADOW_MARGIN * 2,
        BAR_CARD_H + BAR_SHADOW_MARGIN * 2,
    ))
}

/// Card-local rectangle of bar swatch `index` in the single-row grid.
pub fn palette_bar_tile_rect(color_count: usize, index: usize) -> Option<Rect> {
    let count = color_count.min(BAR_MAX_TILES);
    let card_w = palette_bar_card_width(color_count)?;
    let row_w = palette_bar_row_width(color_count)?;
    if index >= count {
        return None;
    }
    let left0 = (card_w - row_w) / 2;
    Some(Rect {
        left: left0 + index as i32 * BAR_TILE_PITCH,
        top: BAR_GRID_TOP,
        width: BAR_TILE_PX,
        height: BAR_TILE_PX,
    })
}

/// Card-local rectangle of the non-interactive `+N` overflow chip, if any.
pub fn palette_bar_overflow_chip_rect(color_count: usize) -> Option<Rect> {
    if palette_bar_overflow_count(color_count) == 0 {
        return None;
    }
    let count = color_count.min(BAR_MAX_TILES);
    let card_w = palette_bar_card_width(color_count)?;
    let row_w = palette_bar_row_width(color_count)?;
    let left0 = (card_w - row_w) / 2;
    let tiles_w = count as i32 * BAR_TILE_PX + (count as i32 - 1) * BAR_TILE_GAP;
    Some(Rect {
        left: left0 + tiles_w + BAR_OVERFLOW_GAP,
        top: BAR_GRID_TOP,
        width: BAR_OVERFLOW_CHIP_W,
        height: BAR_TILE_PX,
    })
}

/// Card-local palette name label rectangle.
pub fn palette_bar_name_rect(color_count: usize, _can_cycle: bool) -> Option<Rect> {
    let card_w = palette_bar_card_width(color_count)?;
    Some(Rect {
        left: BAR_PAD_X,
        top: BAR_PAD_TOP,
        width: (card_w - BAR_PAD_X * 2).max(0),
        height: BAR_NAME_HEIGHT,
    })
}

/// Card-local palette switch-hint rectangle (only when cycling is available).
pub fn palette_bar_switch_rect(color_count: usize) -> Option<Rect> {
    let card_w = palette_bar_card_width(color_count)?;
    Some(Rect {
        left: BAR_PAD_X,
        top: BAR_HINT_TOP,
        width: (card_w - BAR_PAD_X * 2).max(0),
        height: BAR_HINT_HEIGHT,
    })
}

/// Which work-area edge the palette bar is currently docked to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DockSide {
    #[default]
    Bottom,
    Top,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockZone {
    TopBand,
    Middle,
    BottomBand,
}

/// Inclusive vertical limits of the top and bottom trigger bands as
/// `(top_limit, bottom_start)`: the top band is `y <= top_limit`, the bottom
/// band is `y >= bottom_start`, and the middle 70 % keeps the current side.
pub fn dock_band_limits(work: Rect) -> (i32, i32) {
    let height = work.height.max(0);
    let top_limit = work
        .top
        .saturating_add(height.saturating_mul(DOCK_BAND_PERCENT) / 100);
    let bottom_start = work
        .top
        .saturating_add(height.saturating_mul(100 - DOCK_BAND_PERCENT) / 100);
    (top_limit, bottom_start)
}

pub fn dock_zone(point: (i32, i32), work: Rect) -> DockZone {
    let (top_limit, bottom_start) = dock_band_limits(work);
    if point.1 <= top_limit {
        DockZone::TopBand
    } else if point.1 >= bottom_start {
        DockZone::BottomBand
    } else {
        DockZone::Middle
    }
}

/// Pure docking state machine: default bottom; flips to top after dwelling in
/// the bottom band and back to bottom after dwelling in the top band. Never
/// flips while the pointer is over the sticky bar rect and resets the dwell
/// timer whenever the pointer leaves the trigger band.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DockState {
    pub side: DockSide,
    pub candidate: Option<DockSide>,
    pub candidate_since_ms: u64,
}

impl DockState {
    pub fn reset_dwell(&mut self) {
        self.candidate = None;
        self.candidate_since_ms = 0;
    }

    /// Remaining dwell time in ms while a side change is pending.
    pub fn pending_remaining_ms(&self, now_ms: u64) -> Option<u32> {
        let candidate = self.candidate?;
        if candidate == self.side {
            return None;
        }
        let elapsed = now_ms.saturating_sub(self.candidate_since_ms);
        let elapsed = elapsed.min(u64::from(DOCK_DWELL_MS)) as u32;
        Some(DOCK_DWELL_MS.saturating_sub(elapsed))
    }

    /// Feeds a pointer sample at monotonic `now_ms`; returns `true` only when
    /// a side change completes (dwell elapsed, not sticky).
    pub fn update(
        &mut self,
        point: (i32, i32),
        work: Rect,
        sticky_rect: Option<Rect>,
        now_ms: u64,
    ) -> bool {
        if let Some(rect) = sticky_rect
            && rect.contains(point.0, point.1)
        {
            self.reset_dwell();
            return false;
        }
        let zone = dock_zone(point, work);
        let target = match (self.side, zone) {
            (DockSide::Bottom, DockZone::BottomBand) => Some(DockSide::Top),
            (DockSide::Top, DockZone::TopBand) => Some(DockSide::Bottom),
            _ => None,
        };
        let Some(target) = target else {
            self.reset_dwell();
            return false;
        };
        if self.candidate != Some(target) {
            self.candidate = Some(target);
            self.candidate_since_ms = now_ms;
            return false;
        }
        let elapsed = now_ms.saturating_sub(self.candidate_since_ms);
        if elapsed >= u64::from(DOCK_DWELL_MS) {
            self.side = target;
            self.reset_dwell();
            return true;
        }
        false
    }
}

/// Pure action for the docking dwell timer, shared by the overlay bar and the
/// quick palette panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockTimerAction {
    /// Timer already armed (or nothing to do).
    Leave,
    /// Arm the docking dwell timer for the given milliseconds.
    Arm(u32),
    /// Kill any armed timer and clear its flag.
    Disarm,
}

/// Decides what to do with the docking dwell timer after a pointer or timer
/// event: arm it when a side change is pending and no timer is armed, disarm it
/// when no side change is pending, otherwise leave it alone.
pub fn dock_timer_action(armed: bool, pending_remaining_ms: Option<u32>) -> DockTimerAction {
    match pending_remaining_ms {
        Some(remaining) => {
            if armed {
                DockTimerAction::Leave
            } else {
                DockTimerAction::Arm(remaining.max(1))
            }
        }
        None => {
            if armed {
                DockTimerAction::Disarm
            } else {
                DockTimerAction::Leave
            }
        }
    }
}

/// When the docking timer fires, the WM_TIMER handler must always kill it:
/// `SetTimer` timers are periodic, so clearing only the active flag would leave
/// a periodic timer firing until shutdown.
pub fn dock_timer_on_fire() -> DockTimerAction {
    DockTimerAction::Disarm
}

fn bar_surface_y(work_area: Rect, side: DockSide) -> i32 {
    let surface_h = BAR_CARD_H + BAR_SHADOW_MARGIN * 2;
    let card_top = match side {
        DockSide::Bottom => work_area
            .bottom()
            .saturating_sub(BAR_DOCK_GAP)
            .saturating_sub(BAR_CARD_H),
        DockSide::Top => work_area.top.saturating_add(BAR_DOCK_GAP),
    };
    let max_y = work_area
        .bottom()
        .saturating_sub(surface_h)
        .max(work_area.top);
    (card_top - BAR_SHADOW_MARGIN).clamp(work_area.top, max_y)
}

/// Top-left screen position of the bar surface docked at the horizontal centre
/// of `work_area` on `side` (bottom by default).
pub fn palette_bar_surface_position(
    work_area: Rect,
    color_count: usize,
    side: DockSide,
) -> Option<(i32, i32)> {
    let (surface_w, _) = palette_bar_surface_size(color_count)?;
    let card_w = surface_w - BAR_SHADOW_MARGIN * 2;
    let card_left = work_area.left + (work_area.width - card_w) / 2;
    let max_x = work_area
        .right()
        .saturating_sub(surface_w)
        .max(work_area.left);
    let x = (card_left - BAR_SHADOW_MARGIN).clamp(work_area.left, max_x);
    let y = bar_surface_y(work_area, side);
    Some((x, y))
}

/// Screen-space card rectangle (excluding the transparent shadow margin).
pub fn palette_bar_card_screen_rect(
    bar_position: (i32, i32),
    color_count: usize,
) -> Option<Rect> {
    let card_w = palette_bar_card_width(color_count)?;
    Some(Rect {
        left: bar_position.0.saturating_add(BAR_SHADOW_MARGIN),
        top: bar_position.1.saturating_add(BAR_SHADOW_MARGIN),
        width: card_w,
        height: BAR_CARD_H,
    })
}

/// Card rectangle inflated by the sticky margin: docking never flips while the
/// pointer is inside it so swatches remain clickable.
pub fn palette_bar_sticky_rect(
    work_area: Rect,
    color_count: usize,
    side: DockSide,
) -> Option<Rect> {
    let position = palette_bar_surface_position(work_area, color_count, side)?;
    let card = palette_bar_card_screen_rect(position, color_count)?;
    Some(card.inflate(BAR_STICKY_INFLATE))
}

/// Vertical band reserved for the docked bar so the loupe never overlaps it.
/// `edge` is the bar surface top for `Bottom` and the surface bottom for `Top`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BarReservation {
    pub side: DockSide,
    pub edge: i32,
}

pub fn palette_bar_reservation(
    work_area: Rect,
    has_bar: bool,
    side: DockSide,
) -> Option<BarReservation> {
    if !has_bar {
        return None;
    }
    let surface_h = BAR_CARD_H + BAR_SHADOW_MARGIN * 2;
    let y = bar_surface_y(work_area, side);
    let edge = match side {
        DockSide::Bottom => y,
        DockSide::Top => y.saturating_add(surface_h),
    };
    Some(BarReservation { side, edge })
}

/// Screen-space rectangle of bar swatch `index`.
pub fn palette_bar_swatch_screen_rect(
    bar_position: (i32, i32),
    color_count: usize,
    index: usize,
) -> Option<Rect> {
    let tile = palette_bar_tile_rect(color_count, index)?;
    Some(Rect {
        left: bar_position.0.saturating_add(BAR_SHADOW_MARGIN + tile.left),
        top: bar_position.1.saturating_add(BAR_SHADOW_MARGIN + tile.top),
        width: tile.width,
        height: tile.height,
    })
}

/// Returns the bar swatch index under `point`, if any.
pub fn palette_bar_swatch_at(
    point: (i32, i32),
    bar_position: (i32, i32),
    color_count: usize,
) -> Option<usize> {
    let count = color_count.min(BAR_MAX_TILES);
    (0..count).find(|&index| {
        palette_bar_swatch_screen_rect(bar_position, color_count, index)
            .map(|rect| rect.contains(point.0, point.1))
            .unwrap_or(false)
    })
}

/// Resolves a left click against the palette bar: swatch hit, empty card area
/// (consumed, no screen sample) or outside the bar. The overflow chip is inside
/// the card but not a swatch, so it resolves as `Empty`.
pub fn palette_bar_hit_test(
    point: (i32, i32),
    bar_position: (i32, i32),
    color_count: usize,
) -> PaletteBarHit {
    if palette_bar_card_width(color_count).is_none() {
        return PaletteBarHit::Outside;
    }
    if let Some(index) = palette_bar_swatch_at(point, bar_position, color_count) {
        return PaletteBarHit::Swatch(index);
    }
    match palette_bar_card_screen_rect(bar_position, color_count) {
        Some(card) if card.contains(point.0, point.1) => PaletteBarHit::Empty,
        _ => PaletteBarHit::Outside,
    }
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

/// Colour of the swatch at `index` in the view, if it exists. Shared by the
/// overlay digit copy path and the quick palette panel.
pub fn palette_swatch_color(view: &ActivePaletteView, index: usize) -> Option<Rgb> {
    view.colors.get(index).copied()
}

/// Swatch colour targeted by a digit key, if that index exists in the view.
pub fn digit_swatch_color(view: &ActivePaletteView, vk: u32) -> Option<Rgb> {
    let index = digit_swatch_index(vk)?;
    palette_swatch_color(view, index)
}

/// Hover/pressed state of the palette-bar swatches. Hover is cleared when the
/// pointer leaves a swatch, on click and when the palette switches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PaletteBarHover {
    pub hovered: Option<usize>,
    pub pressed: Option<usize>,
}

impl PaletteBarHover {
    pub fn update_hover(
        &mut self,
        point: (i32, i32),
        bar_position: (i32, i32),
        color_count: usize,
    ) -> bool {
        let next = palette_bar_swatch_at(point, bar_position, color_count);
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

    /// Pointer left the swatch row/bar: clears hover and any lingering pressed
    /// state.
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
pub fn palette_bar_hover_hex(
    view: &ActivePaletteView,
    hovered: Option<usize>,
) -> Option<String> {
    hovered
        .and_then(|index| view.colors.get(index))
        .map(|color| color.to_hex())
}

/// Header text for the palette bar: target palette (`Saving to: <name>`), plus
/// the hovered swatch HEX when applicable.
pub fn palette_bar_label_text(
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
pub fn palette_bar_hover_label(
    view: &ActivePaletteView,
    hover: &PaletteBarHover,
    lang: Lang,
) -> String {
    let hover_hex = palette_bar_hover_hex(view, hover.hovered);
    palette_bar_label_text(lang, &view.name, hover_hex.as_deref())
}

/// Visual feedback for a palette-bar swatch while hovered or pressed.
pub fn palette_bar_swatch_fill(color: Rgb, hovered: bool, pressed: bool) -> Rgb {
    if pressed {
        mix_color(color, Rgb::new(255, 255, 255), 0.25)
    } else if hovered {
        mix_color(color, Rgb::new(255, 255, 255), 0.12)
    } else {
        color
    }
}

/// Accent outline drawn around a hovered or pressed swatch.
pub fn palette_bar_swatch_ring(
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

/// Loupe clamp that keeps the card outside the reserved palette-bar band when
/// there is enough room; otherwise falls back to the regular clamp. Bottom bars
/// push the loupe above their surface top; top bars push it below their
/// surface bottom.
pub fn clamp_loupe_position_avoiding_bar(
    cursor: (i32, i32),
    loupe_size: (i32, i32),
    bounds: Rect,
    gap: i32,
    reservation: Option<BarReservation>,
) -> (i32, i32) {
    if let Some(reservation) = reservation {
        match reservation.side {
            DockSide::Bottom => {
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
            DockSide::Top => {
                let limit_top = reservation.edge.saturating_add(gap);
                if bounds.bottom().saturating_sub(limit_top) >= loupe_size.1 {
                    let reduced = Rect {
                        left: bounds.left,
                        top: limit_top,
                        width: bounds.width,
                        height: bounds.bottom() - limit_top,
                    };
                    return clamp_loupe_position(cursor, loupe_size, reduced, gap);
                }
            }
        }
    }
    clamp_loupe_position(cursor, loupe_size, bounds, gap)
}

/// Snapshot of the active palette for the strip and pick confirmation.
pub fn active_palette_view(
    store: &crate::palettes::PaletteStore,
) -> Option<ActivePaletteView> {
    let palette = store.active_palette()?;
    let parsed: Vec<Rgb> = palette
        .colors
        .iter()
        .filter_map(|hex| crate::color::parse_hex(hex))
        .collect();
    let total_colors = parsed.len();
    let colors = parsed.into_iter().take(BAR_MAX_TILES).collect();
    Some(ActivePaletteView {
        name: palette.name.clone(),
        colors,
        total_colors,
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

/// Builds the static chrome for the stationary palette bar. Empty color counts
/// return a fully transparent surface so the bar can be omitted.
pub fn build_palette_bar_base(
    width: i32,
    height: i32,
    color_count: usize,
    palette: OverlayPalette,
) -> Vec<u8> {
    let stride = width.max(0) as usize * 4;
    let rows = height.max(0) as usize;
    let mut pixels = vec![0u8; stride * rows];
    let Some(card_w) = palette_bar_card_width(color_count) else {
        return pixels;
    };
    if stride < 4 || rows == 0 {
        return pixels;
    }
    let card = Rect {
        left: BAR_SHADOW_MARGIN,
        top: BAR_SHADOW_MARGIN,
        width: card_w,
        height: BAR_CARD_H,
    };
    draw_card_chrome(&mut pixels, stride, card, BAR_CARD_RADIUS, palette);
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
const WM_APP_OVERLAY_DIGIT: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 0x24;

#[cfg(windows)]
pub use platform::pick_once;

#[cfg(windows)]
pub(crate) mod platform {
    use super::*;
    use crate::capture::Frame;
    use crate::color::Rgb;
    use crate::format::{ColorFormat, format_color, format_overlay_value};
    use crate::i18n::{
        Lang, OVERLAY_COPIED, OVERLAY_COPY_FAILED, OVERLAY_HINT, OVERLAY_PALETTE_SWITCH_HINT, tr,
    };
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
        DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_SINGLELINE, DT_VCENTER, DeleteDC,
        DeleteObject, DrawTextW, GdiFlush, GetDC, HDC, HFONT, HGDIOBJ, ReleaseDC, SelectObject,
        SetBkMode, SetTextColor, TRANSPARENT,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
        GetCursorPos, GetMessageW, GetWindowLongPtrW, HHOOK, HMENU, IDC_CROSS, KBDLLHOOKSTRUCT,
        KillTimer, LoadCursorW, MA_NOACTIVATE, MSLLHOOKSTRUCT, MSG, PostMessageW, PostQuitMessage,
        RegisterClassExW, SW_HIDE, SW_SHOWNOACTIVATE, SetTimer, SetWindowLongPtrW, SetWindowsHookExW,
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

    struct PaletteBarSurface {
        surface: LayeredSurface,
        base: Vec<u8>,
        palette: OverlayPalette,
        lang: Lang,
        surface_size: (i32, i32),
        name_font: HFONT,
        hint_font: HFONT,
    }

    impl PaletteBarSurface {
        fn new(
            palette: OverlayPalette,
            lang: Lang,
            view: &ActivePaletteView,
            hover: &PaletteBarHover,
        ) -> Result<Self, OverlayError> {
            let total = view.total_colors.max(view.colors.len());
            let (surface_w, surface_h) =
                palette_bar_surface_size(total).ok_or(OverlayError::InvalidBounds)?;
            let surface = LayeredSurface::create(surface_w, surface_h)?;
            let base = super::build_palette_bar_base(surface_w, surface_h, total, palette);
            let name_font = create_ui_font(-12, 600);
            let hint_font = create_ui_font(-12, 400);
            let mut bar = Self {
                surface,
                base,
                palette,
                lang,
                surface_size: (surface_w, surface_h),
                name_font,
                hint_font,
            };
            bar.render(view, hover);
            Ok(bar)
        }

        fn render(&mut self, view: &ActivePaletteView, hover: &PaletteBarHover) {
            let total = view.total_colors.max(view.colors.len());
            let count = view.colors.len().min(BAR_MAX_TILES);
            let (surface_w, surface_h) = self.surface_size;
            let stride = surface_w as usize * 4;
            let card_offset = (BAR_SHADOW_MARGIN, BAR_SHADOW_MARGIN);
            let palette = self.palette;
            self.surface.pixels().copy_from_slice(&self.base);
            {
                let pixels = self.surface.pixels();
                for (index, &tile_color) in view.colors.iter().enumerate().take(count) {
                    let Some(tile) = palette_bar_tile_rect(total, index) else {
                        break;
                    };
                    let rect = tile.offset(card_offset.0, card_offset.1);
                    let is_hovered = hover.hovered == Some(index);
                    let is_pressed = hover.pressed == Some(index);
                    let fill = super::palette_bar_swatch_fill(tile_color, is_hovered, is_pressed);
                    super::draw_rounded_rect_bgra(
                        pixels,
                        stride,
                        rect,
                        BAR_TILE_RADIUS,
                        fill,
                        1.0,
                    );
                    let base_border = mix_color(
                        crate::look::contrast_text(tile_color),
                        palette.card_bg,
                        0.55,
                    );
                    let (ring_color, ring_width) = super::palette_bar_swatch_ring(
                        palette.accent,
                        is_hovered,
                        is_pressed,
                    )
                    .unwrap_or((base_border, 1));
                    super::draw_rounded_frame_bgra(
                        pixels,
                        stride,
                        rect,
                        BAR_TILE_RADIUS,
                        ring_width,
                        ring_color,
                    );
                }
                if let Some(chip) = palette_bar_overflow_chip_rect(total) {
                    let rect = chip.offset(card_offset.0, card_offset.1);
                    super::draw_rounded_rect_bgra(
                        pixels,
                        stride,
                        rect,
                        BAR_TILE_RADIUS,
                        palette.grid_separator,
                        1.0,
                    );
                    super::draw_rounded_frame_bgra(
                        pixels,
                        stride,
                        rect,
                        BAR_TILE_RADIUS,
                        1,
                        palette.divider,
                    );
                }
            }
            let hdc = self.surface.hdc;
            let mut text_rects = Vec::with_capacity(3);
            if let Some(name) = palette_bar_name_rect(total, view.can_cycle) {
                let rect = (
                    card_offset.0 + name.left,
                    card_offset.1 + name.top,
                    card_offset.0 + name.right(),
                    card_offset.1 + name.bottom(),
                );
                let text = super::palette_bar_hover_label(view, hover, self.lang);
                draw_text(
                    hdc,
                    self.name_font,
                    &text,
                    rect,
                    palette.text,
                    DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
                );
                text_rects.push(rect);
            }
            if view.can_cycle && let Some(switch) = palette_bar_switch_rect(total) {
                let rect = (
                    card_offset.0 + switch.left,
                    card_offset.1 + switch.top,
                    card_offset.0 + switch.right(),
                    card_offset.1 + switch.bottom(),
                );
                draw_text(
                    hdc,
                    self.hint_font,
                    tr(self.lang, OVERLAY_PALETTE_SWITCH_HINT),
                    rect,
                    palette.text,
                    DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
                );
                text_rects.push(rect);
            }
            if let Some(text) = palette_bar_overflow_text(total)
                && let Some(chip) = palette_bar_overflow_chip_rect(total)
            {
                let rect = (
                    card_offset.0 + chip.left,
                    card_offset.1 + chip.top,
                    card_offset.0 + chip.right(),
                    card_offset.1 + chip.bottom(),
                );
                draw_text(
                    hdc,
                    self.hint_font,
                    &text,
                    rect,
                    palette.text,
                    DT_CENTER | DT_SINGLELINE | DT_VCENTER,
                );
                text_rects.push(rect);
            }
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

        fn present(&self, hwnd: HWND, position: (i32, i32)) -> Result<(), OverlayError> {
            self.surface.present(hwnd, position, self.surface_size)
        }
    }

    impl Drop for PaletteBarSurface {
        fn drop(&mut self) {
            for font in [self.name_font, self.hint_font] {
                if !font.0.is_null() {
                    unsafe {
                        let _ = DeleteObject(HGDIOBJ(font.0));
                    }
                }
            }
        }
    }

    struct OverlayRuntime {
        frame: Frame,
        virtual_rect: Rect,
        dim_hwnd: HWND,
        loupe_hwnd: HWND,
        dim_surface: LayeredSurface,
        loupe_surface: LoupeSurface,
        hooks: Option<HookGuard>,
        pending_cursor: (i32, i32),
        rendered_cursor: (i32, i32),
        loupe_position: (i32, i32),
        bar_hwnd: HWND,
        bar_surface: Option<PaletteBarSurface>,
        bar_rendered: Option<ActivePaletteView>,
        bar_hover: PaletteBarHover,
        bar_rendered_hover: PaletteBarHover,
        bar_position: (i32, i32),
        bar_visible: bool,
        bar_work: Rect,
        bar_side: DockSide,
        dock: DockState,
        dock_clock: Instant,
        dock_timer_active: bool,
        last_render: Instant,
        timer_active: bool,
        default_format: ColorFormat,
        palettes: PaletteStore,
        display_color: Rgb,
        copy_status: Option<CopyStatus>,
        save_result: Option<(SaveOutcome, String)>,
        confirmation: ConfirmState,
        done: bool,
        outcome: Option<PickOutcome>,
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

        fn stop_dock_timer(&mut self) {
            if !self.dim_hwnd.0.is_null() {
                unsafe {
                    let _ = KillTimer(self.dim_hwnd, DOCK_TIMER_ID);
                }
            }
            self.dock_timer_active = false;
        }

        fn now_ms(&self) -> u64 {
            self.dock_clock
                .elapsed()
                .as_millis()
                .min(u64::MAX as u128) as u64
        }

        /// Total valid colour count of the active palette, or `None` when the
        /// bar is omitted (no palette or no colours). Derived from
        /// `active_palette_view` so presence and count share one rule.
        fn active_bar_total(&self) -> Option<usize> {
            active_palette_view(&self.palettes)
                .filter(ActivePaletteView::has_strip)
                .map(|view| view.total_colors)
        }

        fn update_work_for_point(&mut self, point: (i32, i32)) {
            let work = work_area_for_point(point, self.virtual_rect);
            if work == self.bar_work {
                return;
            }
            self.bar_work = work;
            self.dock.reset_dwell();
            self.stop_dock_timer();
            self.bar_hover.reset();
            self.update_bar();
            self.redraw(true);
        }

        fn evaluate_dock(&mut self, point: (i32, i32)) {
            if self.confirmation.active {
                self.dock.reset_dwell();
                self.stop_dock_timer();
                return;
            }
            let sticky = self
                .active_bar_total()
                .and_then(|total| palette_bar_sticky_rect(self.bar_work, total, self.bar_side));
            let now = self.now_ms();
            if self.dock.update(point, self.bar_work, sticky, now) {
                self.flip_dock();
                return;
            }
            match dock_timer_action(
                self.dock_timer_active,
                self.dock.pending_remaining_ms(now),
            ) {
                DockTimerAction::Arm(ms) => {
                    if self.dim_hwnd.0.is_null() {
                        return;
                    }
                    let timer = unsafe { SetTimer(self.dim_hwnd, DOCK_TIMER_ID, ms, None) };
                    self.dock_timer_active = timer != 0;
                }
                DockTimerAction::Disarm => self.stop_dock_timer(),
                DockTimerAction::Leave => {}
            }
        }

        fn flip_dock(&mut self) {
            self.stop_dock_timer();
            self.dock.reset_dwell();
            self.bar_side = self.dock.side;
            self.bar_hover.reset();
            if self.rendered_cursor != self.pending_cursor {
                self.rendered_cursor = self.pending_cursor;
                self.display_color = self
                    .frame
                    .sample_or_black(self.rendered_cursor.0, self.rendered_cursor.1);
            }
            self.update_bar();
            self.redraw(true);
        }

        fn tick(&mut self) {
            if self.confirmation.active {
                self.stop_timer();
                self.stop_dock_timer();
                self.dock.reset_dwell();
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
            let has_bar = self.active_bar_total().is_some();
            if reposition {
                let reservation =
                    palette_bar_reservation(self.bar_work, has_bar, self.bar_side);
                self.loupe_position = clamp_loupe_position_avoiding_bar(
                    self.rendered_cursor,
                    (PANEL_W, PANEL_H),
                    self.virtual_rect,
                    LOUPE_GAP,
                    reservation,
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
                let _ = self.loupe_surface.present(self.loupe_hwnd, self.loupe_position);
            }
            self.last_render = Instant::now();
        }

        fn update_bar_hover(&mut self, point: (i32, i32)) -> bool {
            let Some(total) = self.active_bar_total() else {
                return self.bar_hover.on_pointer_leave();
            };
            self.bar_hover
                .update_hover(point, self.bar_position, total)
        }

        fn update_bar(&mut self) {
            let view = active_palette_view(&self.palettes);
            let visible = view
                .as_ref()
                .map(ActivePaletteView::has_strip)
                .unwrap_or(false);
            if !visible {
                if self.bar_visible {
                    if !self.bar_hwnd.0.is_null() {
                        unsafe {
                            let _ = ShowWindow(self.bar_hwnd, SW_HIDE);
                        }
                    }
                    self.bar_visible = false;
                }
                self.bar_surface = None;
                self.bar_rendered = None;
                self.bar_hover = PaletteBarHover::default();
                self.bar_rendered_hover = PaletteBarHover::default();
                return;
            }
            let view = view.expect("visible bar has an active view");
            let total = view.total_colors.max(view.colors.len());
            let Some(position) =
                palette_bar_surface_position(self.bar_work, total, self.bar_side)
            else {
                return;
            };
            let palette = self.loupe_surface.palette;
            let lang = self.loupe_surface.lang;
            let view_changed = self.bar_rendered.as_ref() != Some(&view);
            if view_changed {
                self.bar_hover.reset();
            }
            let hover = self.bar_hover;
            let expected_size = palette_bar_surface_size(total).unwrap_or((0, 0));
            let surface_stale = self
                .bar_surface
                .as_ref()
                .map(|surface| surface.surface_size != expected_size)
                .unwrap_or(true);
            if view_changed || self.bar_surface.is_none() || surface_stale {
                match PaletteBarSurface::new(palette, lang, &view, &hover) {
                    Ok(surface) => {
                        if !self.bar_hwnd.0.is_null() {
                            if let Err(error) = surface.present(self.bar_hwnd, position) {
                                eprintln!("mrpicker: palette bar present failed: {error}");
                            }
                            if !self.bar_visible {
                                unsafe {
                                    let _ = ShowWindow(self.bar_hwnd, SW_SHOWNOACTIVATE);
                                }
                                self.bar_visible = true;
                            }
                        }
                        self.bar_position = position;
                        self.bar_surface = Some(surface);
                        self.bar_rendered = Some(view);
                        self.bar_rendered_hover = hover;
                    }
                    Err(error) => eprintln!("mrpicker: palette bar failed: {error}"),
                }
                return;
            }
            let moved = position != self.bar_position;
            if moved {
                self.bar_position = position;
            }
            let hover_changed = self.bar_rendered_hover != hover;
            if !moved && !hover_changed {
                return;
            }
            let hwnd = self.bar_hwnd;
            let bar_position = self.bar_position;
            if let Some(surface) = self.bar_surface.as_mut() {
                if hover_changed {
                    surface.render(&view, &hover);
                    self.bar_rendered_hover = hover;
                }
                if !hwnd.0.is_null()
                    && let Err(error) = surface.present(hwnd, bar_position)
                {
                    eprintln!("mrpicker: palette bar present failed: {error}");
                }
            }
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
            self.stop_dock_timer();
            self.dock.reset_dwell();
            if self.confirmation.active {
                self.stop_confirmation_timer();
                self.confirmation.end();
                self.done = true;
            } else {
                self.outcome = Some(PickOutcome::Cancelled);
                self.done = true;
            }
        }

        fn finish_confirmation(&mut self) {
            self.stop_confirmation_timer();
            self.stop_dock_timer();
            self.dock.reset_dwell();
            self.confirmation.end();
            self.done = true;
        }

        fn copy_swatch(&mut self, color: Rgb) {
            let copied = self.copy_color(color);
            self.stop_timer();
            self.stop_dock_timer();
            self.dock.reset_dwell();
            self.display_color = color;
            self.copy_status = Some(if copied {
                CopyStatus::Copied
            } else {
                CopyStatus::CopyFailed
            });
            self.save_result = None;
            self.confirmation.begin();
            self.outcome = Some(PickOutcome::Picked(color));
            self.redraw(false);
            self.arm_confirmation(CONFIRMATION_MS);
        }

        fn on_digit(&mut self, index: usize) {
            if self.confirmation.active {
                return;
            }
            let Some(color) = active_palette_view(&self.palettes)
                .and_then(|view| palette_swatch_color(&view, index))
            else {
                return;
            };
            if self.bar_hover.reset() {
                self.update_bar();
            }
            self.copy_swatch(color);
        }

        fn on_pick(&mut self, point: (i32, i32)) {
            if self.confirmation.active {
                return;
            }
            if let Some(view) = active_palette_view(&self.palettes) {
                let total = view.total_colors.max(view.colors.len());
                if total > 0 {
                    match palette_bar_hit_test(point, self.bar_position, total) {
                        PaletteBarHit::Swatch(index) => {
                            self.bar_hover.on_click_swatch(index);
                            self.update_bar();
                            if let Some(&color) = view.colors.get(index) {
                                self.copy_swatch(color);
                            }
                            if self.bar_hover.clear_pressed() {
                                self.update_bar();
                            }
                            return;
                        }
                        PaletteBarHit::Empty => {
                            if self.bar_hover.on_pointer_leave() {
                                self.update_bar();
                            }
                            return;
                        }
                        PaletteBarHit::Outside => {}
                    }
                }
            }
            if self.bar_hover.reset() {
                self.update_bar();
            }
            let loupe_rect = Rect {
                left: self.loupe_position.0,
                top: self.loupe_position.1,
                width: PANEL_W,
                height: PANEL_H,
            };
            if loupe_rect.contains(point.0, point.1) {
                return;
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
            self.stop_dock_timer();
            self.dock.reset_dwell();
            self.pending_cursor = point;
            self.rendered_cursor = point;
            self.display_color = color;
            self.copy_status = Some(if copied {
                CopyStatus::Copied
            } else {
                CopyStatus::CopyFailed
            });
            self.save_result = Some((save_outcome, saved_name));
            self.confirmation.begin();
            self.outcome = Some(PickOutcome::Picked(color));
            self.update_bar();
            self.redraw(true);
            self.arm_confirmation(CONFIRMATION_MS);
        }

        fn cycle_palette(&mut self, direction: i8) {
            let changed =
                cycle_active_palette(&mut self.palettes, direction, |store| store.save_to_env());
            if !changed {
                return;
            }
            self.bar_hover.reset();
            self.update_bar();
            self.redraw(true);
        }

        fn shutdown(&mut self) {
            self.stop_timer();
            self.stop_confirmation_timer();
            self.stop_dock_timer();
            self.hooks.take();
            ACTIVE_OVERLAY.store(0, Ordering::SeqCst);
            self.bar_surface = None;
            self.bar_rendered = None;
            self.bar_hover = PaletteBarHover::default();
            self.bar_rendered_hover = PaletteBarHover::default();
            if !self.bar_hwnd.0.is_null() {
                unsafe {
                    let _ = DestroyWindow(self.bar_hwnd);
                }
                self.bar_hwnd = HWND::default();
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
                    runtime.update_work_for_point(point);
                    let bar_changed = runtime.update_bar_hover(point);
                    runtime.pending_cursor = point;
                    runtime.tick();
                    if bar_changed {
                        runtime.update_bar();
                    }
                    runtime.evaluate_dock(point);
                    return LRESULT(0);
                }
                WM_APP_OVERLAY_PICK => {
                    let point = unpack_point(PICK_POINT.load(Ordering::SeqCst));
                    runtime.on_pick(point);
                    return LRESULT(0);
                }
                WM_APP_OVERLAY_CYCLE => {
                    let direction = if wparam.0 == 0 { -1 } else { 1 };
                    runtime.cycle_palette(direction);
                    return LRESULT(0);
                }
                WM_APP_OVERLAY_DIGIT => {
                    runtime.on_digit(wparam.0);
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
                WM_TIMER if wparam.0 == DOCK_TIMER_ID => {
                    // Always kill the periodic timer before clearing its flag.
                    if dock_timer_on_fire() == DockTimerAction::Disarm {
                        runtime.stop_dock_timer();
                    }
                    let point = runtime.pending_cursor;
                    runtime.evaluate_dock(point);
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
                    let target = HWND(active as *mut c_void);
                    if info.vkCode == VK_ESCAPE.0 as u32 {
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
                    if let Some(direction) = cycle_direction_for_key(info.vkCode) {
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
                    if let Some(index) = digit_swatch_index(info.vkCode) {
                        unsafe {
                            let _ = PostMessageW(
                                target,
                                WM_APP_OVERLAY_DIGIT,
                                WPARAM(index),
                                LPARAM(0),
                            );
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
        let initial_cursor = cursor_position()?;
        let bar_work = work_area_for_point(initial_cursor, virtual_rect);
        let initial_side = DockSide::Bottom;
        let initial_color = frame.sample_or_black(initial_cursor.0, initial_cursor.1);
        let initial_view = active_palette_view(&palettes);
        let initial_has_bar = initial_view
            .as_ref()
            .map(ActivePaletteView::has_strip)
            .unwrap_or(false);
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
        let initial_reservation =
            palette_bar_reservation(bar_work, initial_has_bar, initial_side);
        let initial_position = clamp_loupe_position_avoiding_bar(
            initial_cursor,
            (PANEL_W, PANEL_H),
            virtual_rect,
            LOUPE_GAP,
            initial_reservation,
        );
        let default_bar_size = (
            BAR_CARD_MIN_W + BAR_SHADOW_MARGIN * 2,
            BAR_CARD_H + BAR_SHADOW_MARGIN * 2,
        );
        let (initial_bar_size, initial_bar_position) = if initial_has_bar {
            let total = initial_view
                .as_ref()
                .map(|view| view.total_colors.max(view.colors.len()))
                .unwrap_or(0);
            (
                palette_bar_surface_size(total).unwrap_or(default_bar_size),
                palette_bar_surface_position(bar_work, total, initial_side)
                    .unwrap_or((bar_work.left, bar_work.top)),
            )
        } else {
            (default_bar_size, (bar_work.left, bar_work.top))
        };

        let runtime = Box::new(OverlayRuntime {
            frame,
            virtual_rect,
            dim_hwnd: HWND::default(),
            loupe_hwnd: HWND::default(),
            dim_surface,
            loupe_surface,
            hooks: None,
            pending_cursor: initial_cursor,
            rendered_cursor: initial_cursor,
            loupe_position: initial_position,
            bar_hwnd: HWND::default(),
            bar_surface: None,
            bar_rendered: None,
            bar_hover: PaletteBarHover::default(),
            bar_rendered_hover: PaletteBarHover::default(),
            bar_position: initial_bar_position,
            bar_visible: false,
            bar_work,
            bar_side: initial_side,
            dock: DockState::default(),
            dock_clock: Instant::now(),
            dock_timer_active: false,
            last_render: Instant::now(),
            timer_active: false,
            default_format,
            palettes,
            display_color: initial_color,
            copy_status: None,
            save_result: None,
            confirmation: ConfirmState::default(),
            done: false,
            outcome: None,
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

            let bar = unsafe {
                CreateWindowExW(
                    overlay_ex_style(),
                    w!("MrPickerOverlayWindow"),
                    w!("mrpicker palette bar"),
                    WS_POPUP,
                    initial_bar_position.0,
                    initial_bar_position.1,
                    initial_bar_size.0,
                    initial_bar_size.1,
                    HWND::default(),
                    HMENU::default(),
                    hinstance,
                    Some(params),
                )
            }
            .map_err(|error| stage("create palette bar window", error.code().0 as u32))?;
            runtime.bar_hwnd = bar;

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
            runtime.update_bar();
            runtime.evaluate_dock(initial_cursor);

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
        assert!(
            inside.0 > 500 || inside.0 + PANEL_W <= 500,
            "panel must not cover cursor horizontally"
        );
        assert!(
            inside.1 > 400 || inside.1 + PANEL_H <= 400,
            "panel must not cover cursor vertically"
        );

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
        // The exact corner cut by the radius is outside the coverage.
        assert_eq!(rounded_rect_coverage(10.5, 20.5, rect, 8), 0.0);
        // A pixel straddling the rounded arc is only partially covered.
        let corner = rounded_rect_coverage(13.5, 21.5, rect, 8);
        assert!(corner > 0.0 && corner < 1.0, "corner coverage={corner}");
        // Clamping a large radius behaves like a pill without panicking.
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
        assert_eq!(mix_color(Rgb::new(0, 0, 0), Rgb::new(255, 255, 255), 0.5), Rgb::new(128, 128, 128));
    }

    #[test]
    fn palette_bar_base_draws_rounded_card_and_omits_when_empty() {
        let palette = overlay_palette(None);
        let count = 12;
        let (width, height) = palette_bar_surface_size(count).expect("bar size");
        let base = build_palette_bar_base(width, height, count, palette);
        assert_eq!(base.len(), width as usize * height as usize * 4);
        let stride = width as usize * 4;
        assert_eq!(base[3], 0, "surface corner stays transparent");
        let card_w = palette_bar_card_width(count).unwrap();
        let cx = BAR_SHADOW_MARGIN + card_w / 2;
        let cy = BAR_SHADOW_MARGIN + BAR_CARD_H / 2;
        let offset = cy as usize * stride + cx as usize * 4;
        assert_eq!(base[offset + 3], 255, "bar card centre is opaque");

        let empty = build_palette_bar_base(width, height, 0, palette);
        assert!(empty.iter().all(|&byte| byte == 0));
    }

    #[test]
    fn panel_base_has_transparent_shadow_edges_and_opaque_card() {
        let palette = overlay_palette(None);
        let base = build_panel_base(PANEL_W, PANEL_H, palette);
        assert_eq!(base.len(), PANEL_W as usize * PANEL_H as usize * 4);
        let stride = PANEL_W as usize * 4;
        // Surface corner sits outside the shadow and card.
        assert_eq!(base[3], 0);
        // Card centre is opaque card background.
        let cx = CARD_LEFT + CARD_W / 2;
        let cy = CARD_TOP + CARD_H / 2;
        let offset = cy as usize * stride + cx as usize * 4;
        assert_eq!(base[offset + 3], 255);
        // Shadow below the card is translucent.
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
    fn palette_bar_layout_is_compact_and_omits_when_empty() {
        assert!(palette_bar_card_width(0).is_none());
        assert!(palette_bar_surface_size(0).is_none());
        assert_eq!(palette_bar_hit_test((0, 0), (0, 0), 0), PaletteBarHit::Outside);
        assert!((64..=84).contains(&BAR_CARD_H));
        assert!((22..=24).contains(&BAR_TILE_PX));
        for count in 1..=BAR_MAX_TILES {
            let card_w = palette_bar_card_width(count).expect("bar width");
            assert!(
                (100..=620).contains(&card_w),
                "count={count} card_w={card_w}"
            );
            let (sw, sh) = palette_bar_surface_size(count).expect("surface size");
            assert_eq!(sw, card_w + BAR_SHADOW_MARGIN * 2);
            assert_eq!(sh, BAR_CARD_H + BAR_SHADOW_MARGIN * 2);
        }
        assert_eq!(palette_bar_card_width(16), Some(480));
        assert_eq!(palette_bar_card_width(1), Some(BAR_CARD_MIN_W));
        assert!(palette_bar_card_width(30).unwrap() > palette_bar_card_width(16).unwrap());
    }

    #[test]
    fn palette_bar_swatches_form_one_compact_row_inside_card() {
        let card_w = palette_bar_card_width(16).expect("max width");
        let first = palette_bar_tile_rect(16, 0).expect("first tile");
        let last = palette_bar_tile_rect(16, 15).expect("last tile");
        assert_eq!((first.width, first.height), (BAR_TILE_PX, BAR_TILE_PX));
        assert_eq!(first.top, BAR_GRID_TOP);
        assert_eq!(last.top, BAR_GRID_TOP);
        assert_eq!(last.left, first.left + 15 * BAR_TILE_PITCH);
        assert!(first.left >= BAR_PAD_X);
        assert!(last.right() <= card_w - BAR_PAD_X);
        assert!(palette_bar_tile_rect(16, 16).is_none());
        assert!(palette_bar_tile_rect(0, 0).is_none());

        let three_first = palette_bar_tile_rect(3, 0).expect("3 first");
        let three_last = palette_bar_tile_rect(3, 2).expect("3 last");
        assert_eq!(three_first.left, 220 - three_last.right());
        assert!(three_first.left > BAR_PAD_X);
        assert!(three_last.bottom() < BAR_CARD_H);
    }

    #[test]
    fn palette_bar_hit_testing_resolves_swatches_empty_and_outside() {
        let monitor = Rect::new(0, 0, 1920, 1080).unwrap();
        let count = 12;
        let pos = palette_bar_surface_position(monitor, count, DockSide::Bottom)
            .expect("bar position");
        let card = palette_bar_card_screen_rect(pos, count).expect("bar card");
        assert_eq!(card.width, palette_bar_card_width(count).unwrap());
        assert_eq!(card.height, BAR_CARD_H);
        assert_eq!(card.left + card.width / 2, monitor.left + monitor.width / 2);
        assert_eq!(card.bottom(), monitor.bottom() - BAR_DOCK_GAP);

        let tile = palette_bar_swatch_screen_rect(pos, count, 5).expect("tile 5");
        let swatch_point = (tile.left + 3, tile.top + 3);
        assert_eq!(
            palette_bar_hit_test(swatch_point, pos, count),
            PaletteBarHit::Swatch(5)
        );
        assert_eq!(palette_bar_swatch_at(swatch_point, pos, count), Some(5));

        let gap = (tile.right() + 1, tile.top + 2);
        assert_eq!(palette_bar_hit_test(gap, pos, count), PaletteBarHit::Empty);
        let name_area = (card.left + 4, card.top + 4);
        assert_eq!(
            palette_bar_hit_test(name_area, pos, count),
            PaletteBarHit::Empty
        );

        let outside = (card.left - 2, card.top - 2);
        assert_eq!(
            palette_bar_hit_test(outside, pos, count),
            PaletteBarHit::Outside
        );
        assert_eq!(
            palette_bar_hit_test((10, 10), pos, count),
            PaletteBarHit::Outside
        );

        let last12 = palette_bar_swatch_screen_rect(pos, 12, 11).expect("tile 11");
        let beyond = (last12.left + 2, last12.top + 2);
        assert_eq!(palette_bar_swatch_at(beyond, pos, 4), None);
        assert_eq!(palette_bar_hit_test(beyond, pos, 4), PaletteBarHit::Outside);
        assert_eq!(palette_bar_hit_test(swatch_point, pos, 0), PaletteBarHit::Outside);
    }

    #[test]
    fn palette_bar_hit_rects_follow_palette_switching_and_monitor_position() {
        let monitor = Rect::new(0, 0, 1920, 1080).unwrap();
        let pos = palette_bar_surface_position(monitor, 12, DockSide::Bottom).unwrap();
        let tile0 = palette_bar_swatch_screen_rect(pos, 12, 0).expect("tile 0");
        let point0 = (tile0.left + 3, tile0.top + 3);
        assert_eq!(palette_bar_swatch_at(point0, pos, 12), Some(0));
        assert_eq!(palette_bar_swatch_at(point0, pos, 0), None);

        let tile10 = palette_bar_swatch_screen_rect(pos, 12, 10).expect("tile 10");
        let point10 = (tile10.left + 2, tile10.top + 2);
        assert_eq!(palette_bar_swatch_at(point10, pos, 12), Some(10));

        let switched_pos =
            palette_bar_surface_position(monitor, 3, DockSide::Bottom).unwrap();
        assert_ne!(switched_pos, pos, "bar width changes with the palette");
        let three_tile0 = palette_bar_swatch_screen_rect(switched_pos, 3, 0).expect("3 tile 0");
        assert_eq!(palette_bar_swatch_at((three_tile0.left + 1, three_tile0.top + 1), switched_pos, 3), Some(0));
        assert_eq!(palette_bar_swatch_at(point0, switched_pos, 3), None);

        let second_monitor = Rect::new(1920, 0, 2560, 1440).unwrap();
        let second_pos =
            palette_bar_surface_position(second_monitor, 12, DockSide::Bottom).unwrap();
        let second_card = palette_bar_card_screen_rect(second_pos, 12).unwrap();
        assert_eq!(
            second_card.left + second_card.width / 2,
            second_monitor.left + second_monitor.width / 2
        );
        assert_eq!(second_card.bottom(), second_monitor.bottom() - BAR_DOCK_GAP);
    }

    #[test]
    fn loupe_clamp_avoids_reserved_palette_bar_region() {
        let monitor = Rect::new(0, 0, 1920, 1080).unwrap();
        let bounds = Rect::new(0, 0, 1920, 1080).unwrap();
        let reserved = palette_bar_reservation(monitor, true, DockSide::Bottom)
            .expect("reserved bottom bar");
        assert_eq!(reserved.side, DockSide::Bottom);
        assert!(palette_bar_reservation(monitor, false, DockSide::Bottom).is_none());
        let loupe = (PANEL_W, PANEL_H);
        for cursor in [
            (960, 1020),
            (960, 900),
            (500, 1070),
            (1900, 1070),
            (100, 100),
            (960, 400),
        ] {
            let position = clamp_loupe_position_avoiding_bar(
                cursor,
                loupe,
                bounds,
                LOUPE_GAP,
                Some(reserved),
            );
            assert!(
                position.1 + loupe.1 <= reserved.edge.saturating_sub(LOUPE_GAP),
                "cursor={cursor:?} pos={position:?} reserved={reserved:?}"
            );
            assert!(position.0 >= bounds.left);
            assert!(position.0 + loupe.0 <= bounds.right());
            assert!(position.1 >= bounds.top);
        }
        assert_eq!(
            clamp_loupe_position_avoiding_bar((500, 400), loupe, bounds, LOUPE_GAP, None),
            clamp_loupe_position((500, 400), loupe, bounds, LOUPE_GAP)
        );
    }

    #[test]
    fn palette_cycle_inputs_map_previous_for_left_and_wheel_up() {
        assert_eq!(cycle_direction_for_key(VK_LEFT_CODE), Some(-1));
        assert_eq!(cycle_direction_for_key(VK_RIGHT_CODE), Some(1));
        assert_eq!(cycle_direction_for_key(0x53), None, "S is not a cycle key");
        assert_eq!(cycle_direction_for_key(0x0D), None);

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
    }

    #[test]
    fn palette_cycling_requires_two_palettes_and_persists_active() {
        use crate::palettes::{Palette, PaletteStore};
        use std::cell::Cell;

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
    fn active_palette_view_omits_strip_without_palette_or_colors() {
        use crate::palettes::{Palette, PaletteStore};

        let mut store = PaletteStore::defaults();
        let view = active_palette_view(&store).expect("defaults have active palette");
        assert_eq!(view.name, "Default");
        assert!(view.colors.is_empty());
        assert!(!view.has_strip());
        assert!(view.can_cycle);

        store.set_active("p2").unwrap();
        let view = active_palette_view(&store).expect("Material active");
        assert_eq!(view.name, "Material");
        assert_eq!(view.colors.len(), 12);
        assert!(view.has_strip());
        assert!(view.can_cycle);
        assert_eq!(view.colors[0], Rgb::new(0xf4, 0x43, 0x36));

        let no_palettes = PaletteStore {
            palettes: Vec::new(),
            active: None,
        };
        assert!(active_palette_view(&no_palettes).is_none());

        let empty_palette = PaletteStore {
            palettes: vec![Palette {
                id: "p1".to_string(),
                name: "Empty".to_string(),
                colors: Vec::new(),
            }],
            active: Some("p1".to_string()),
        };
        let view = active_palette_view(&empty_palette).expect("active palette exists");
        assert_eq!(view.name, "Empty");
        assert!(view.colors.is_empty());
        assert!(!view.has_strip());
        assert!(!view.can_cycle);

        let missing_active = PaletteStore {
            palettes: empty_palette.palettes.clone(),
            active: None,
        };
        assert!(active_palette_view(&missing_active).is_none());

        let many: Vec<String> = (0..20)
            .map(|index| format!("#{index:02x}{index:02x}{index:02x}"))
            .collect();
        let full = PaletteStore {
            palettes: vec![Palette {
                id: "p1".to_string(),
                name: "Big".to_string(),
                colors: many,
            }],
            active: Some("p1".to_string()),
        };
        let full_view = active_palette_view(&full).unwrap();
        assert_eq!(full_view.colors.len(), BAR_MAX_TILES);
        assert_eq!(full_view.total_colors, 20);
        assert_eq!(full_view.overflow(), 4);
    }

    #[test]
    fn confirmation_state_tracks_active_only_and_s_key_does_nothing() {
        let mut state = ConfirmState::default();
        assert!(!state.active);
        state.begin();
        assert!(state.active);
        state.end();
        assert_eq!(state, ConfirmState::default());

        assert_eq!(cycle_direction_for_key(0x53), None, "S has no overlay action");
    }

    #[test]
    fn save_picked_color_classifies_added_duplicate_full_failure_and_missing() {
        use crate::palettes::{MAX_COLORS, Palette, PaletteStore};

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
        use crate::i18n::Lang;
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
            pick_confirmation_text(Lang::Es, "#ff6a1a", true, SaveOutcome::AlreadyPresent, Some("Default")),
            "Copiado #ff6a1a · Ya está en Default"
        );
        assert_eq!(
            pick_confirmation_text(Lang::En, "#ff6a1a", true, SaveOutcome::Full, Some("Default")),
            "Copied #ff6a1a · Default is full"
        );
        assert_eq!(
            pick_confirmation_text(Lang::Es, "#ff6a1a", true, SaveOutcome::Full, Some("Default")),
            "Copiado #ff6a1a · Default está llena"
        );
        assert_eq!(
            pick_confirmation_text(Lang::En, "#ff6a1a", true, SaveOutcome::Failed, Some("Default")),
            "Copied #ff6a1a · Could not save palette"
        );
        assert_eq!(
            pick_confirmation_text(Lang::Es, "#ff6a1a", true, SaveOutcome::Failed, Some("Default")),
            "Copiado #ff6a1a · No se pudo guardar la paleta"
        );
        assert_eq!(
            pick_confirmation_text(Lang::En, "#ff6a1a", true, SaveOutcome::NoPalette, None),
            "Copied #ff6a1a"
        );
        assert_eq!(
            pick_confirmation_text(Lang::Es, "#ff6a1a", true, SaveOutcome::NoPalette, None),
            "Copiado #ff6a1a"
        );
        assert_eq!(
            pick_confirmation_text(Lang::En, "rgb(255, 128, 0)", true, SaveOutcome::Added, Some("Default")),
            "Copied rgb(255, 128, 0) · Saved to Default",
            "uses the formatted copied value"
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
            pick_confirmation_text(Lang::En, "#ff6a1a", false, SaveOutcome::AlreadyPresent, Some("Default")),
            "Copy failed · Already in Default"
        );
        assert_eq!(
            pick_confirmation_text(Lang::Es, "#ff6a1a", false, SaveOutcome::AlreadyPresent, Some("Default")),
            "Error al copiar · Ya está en Default"
        );
        assert_eq!(
            pick_confirmation_text(Lang::En, "#ff6a1a", false, SaveOutcome::Full, Some("Default")),
            "Copy failed · Default is full"
        );
        assert_eq!(
            pick_confirmation_text(Lang::Es, "#ff6a1a", false, SaveOutcome::Full, Some("Default")),
            "Error al copiar · Default está llena"
        );
        assert_eq!(
            pick_confirmation_text(Lang::En, "#ff6a1a", false, SaveOutcome::Failed, Some("Default")),
            "Copy failed · Could not save palette"
        );
        assert_eq!(
            pick_confirmation_text(Lang::Es, "#ff6a1a", false, SaveOutcome::Failed, Some("Default")),
            "Error al copiar · No se pudo guardar la paleta"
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
        assert!((900..=1500).contains(&CONFIRMATION_MS));
    }

    #[test]
    fn fill_bgra_rect_writes_bgra_and_clips() {
        let stride = 4 * 4;
        let mut pixels = vec![0u8; stride * 3];
        fill_bgra_rect(&mut pixels, stride, 1, 1, 2, 2, Rgb::new(10, 20, 30));
        assert_eq!(&pixels[(stride + 4)..(stride + 8)], &[30, 20, 10, 255]);
        assert_eq!(&pixels[(2 * stride + 8)..(2 * stride + 12)], &[30, 20, 10, 255]);
        assert_eq!(&pixels[0..4], &[0, 0, 0, 0]);

        // Clipping at the right/bottom edges must not panic or overflow.
        fill_bgra_rect(&mut pixels, stride, 3, 2, 10, 10, Rgb::new(1, 2, 3));
        assert_eq!(&pixels[(2 * stride + 12)..(2 * stride + 16)], &[3, 2, 1, 255]);
        fill_bgra_rect(&mut pixels, stride, -5, -5, 2, 2, Rgb::new(9, 9, 9));
        assert_eq!(&pixels[0..4], &[0, 0, 0, 0]);
    }

    #[test]
    fn palette_bar_hover_tracks_swatches_clears_outside_and_shows_hex() {
        use crate::i18n::Lang;
        use crate::palettes::PaletteStore;

        let mut store = PaletteStore::defaults();
        store.set_active("p2").unwrap();
        let view = active_palette_view(&store).expect("default active palette");
        let monitor = Rect::new(0, 0, 1920, 1080).unwrap();
        let count = view.colors.len();
        let position = palette_bar_surface_position(monitor, count, DockSide::Bottom)
            .expect("bar position");
        let tile = palette_bar_swatch_screen_rect(position, count, 8).expect("tile 8");
        let point = (tile.left + tile.width / 2, tile.top + tile.height / 2);

        let mut hover = PaletteBarHover::default();
        assert!(hover.update_hover(point, position, count));
        assert_eq!(hover.hovered, Some(8));
        assert!(!hover.update_hover(point, position, count), "unchanged hover");
        assert_eq!(
            palette_bar_hover_hex(&view, hover.hovered).as_deref(),
            Some("#4caf50")
        );
        assert_eq!(
            palette_bar_hover_label(&view, &hover, Lang::En),
            "Saving to: Material · #4caf50"
        );
        assert_eq!(
            palette_bar_hover_label(&view, &hover, Lang::Es),
            "Guardando en: Material · #4caf50"
        );

        let outside = (position.0 - 12, position.1 - 12);
        assert!(hover.update_hover(outside, position, count));
        assert_eq!(hover.hovered, None);
        assert_eq!(palette_bar_hover_hex(&view, hover.hovered), None);
        assert_eq!(
            palette_bar_hover_label(&view, &hover, Lang::En),
            "Saving to: Material"
        );
        assert!(!hover.update_hover(outside, position, count));

        assert!(hover.update_hover(point, position, count));
        assert!(hover.on_click_swatch(8));
        assert_eq!(hover.hovered, None, "click clears hover");
        assert_eq!(hover.pressed, Some(8));
        assert!(hover.clear_pressed());
        assert_eq!(hover.pressed, None, "pressed clears after click");
        assert!(hover.on_click_swatch(8));
        assert!(hover.reset());
        assert_eq!(hover, PaletteBarHover::default());
        assert!(!hover.clear_hover());
        assert_eq!(palette_bar_hover_hex(&view, Some(99)), None);
    }

    #[test]
    fn palette_bar_hover_and_pressed_swatch_feedback_is_distinct() {
        let color = Rgb::new(0x4c, 0xaf, 0x50);
        let accent = Rgb::new(76, 194, 255);
        assert_eq!(palette_bar_swatch_fill(color, false, false), color);
        let hovered = palette_bar_swatch_fill(color, true, false);
        let pressed = palette_bar_swatch_fill(color, false, true);
        assert_ne!(hovered, color);
        assert_ne!(pressed, hovered);
        assert_eq!(palette_bar_swatch_ring(accent, false, false), None);
        assert_eq!(
            palette_bar_swatch_ring(accent, true, false),
            Some((accent, 2))
        );
        assert_eq!(
            palette_bar_swatch_ring(accent, false, true),
            Some((accent, 3))
        );
    }

    #[test]
    fn palette_bar_geometry_keeps_title_hint_and_targets_readable() {
        for count in 1..=BAR_MAX_TILES {
            let card_w = palette_bar_card_width(count).unwrap();
            let name = palette_bar_name_rect(count, true).unwrap();
            let switch = palette_bar_switch_rect(count).unwrap();
            assert!(name.left >= BAR_PAD_X);
            assert!(name.right() <= card_w - BAR_PAD_X);
            assert_eq!(name.top, BAR_PAD_TOP);
            assert!(switch.left >= BAR_PAD_X);
            assert!(switch.right() <= card_w - BAR_PAD_X);
            assert!(switch.top >= name.bottom());
            assert!(switch.bottom() < BAR_GRID_TOP);
            assert!(switch.height >= 12, "switch hint stays legible");
            for index in 0..count {
                let tile = palette_bar_tile_rect(count, index).unwrap();
                assert!(tile.width >= 24 && tile.height >= 24);
                assert_eq!(tile.top, BAR_GRID_TOP);
                assert!(tile.bottom() < BAR_CARD_H);
            }
        }
    }

    #[test]
    fn dock_state_defaults_bottom_and_flips_after_band_dwell_with_hysteresis() {
        let work = Rect::new(0, 0, 1920, 1040).unwrap();
        let (top_limit, bottom_start) = dock_band_limits(work);
        assert_eq!(top_limit, 156);
        assert_eq!(bottom_start, 884);
        assert_eq!(dock_zone((500, 156), work), DockZone::TopBand);
        assert_eq!(dock_zone((500, 157), work), DockZone::Middle);
        assert_eq!(dock_zone((500, 883), work), DockZone::Middle);
        assert_eq!(dock_zone((500, 884), work), DockZone::BottomBand);

        let mut state = DockState::default();
        assert_eq!(state.side, DockSide::Bottom);
        assert!(state.candidate.is_none());

        // Middle keeps the current side and accumulates no dwell.
        assert!(!state.update((500, 500), work, None, 100));
        assert_eq!(state.side, DockSide::Bottom);
        assert!(state.candidate.is_none());

        // Bottom-band dwell jumps to top only after the dwell completes.
        assert!(!state.update((500, 950), work, None, 1_000));
        assert_eq!(state.candidate, Some(DockSide::Top));
        assert_eq!(state.pending_remaining_ms(1_000), Some(DOCK_DWELL_MS));
        assert!(!state.update(
            (500, 950),
            work,
            None,
            1_000 + u64::from(DOCK_DWELL_MS) - 1
        ));
        assert_eq!(state.side, DockSide::Bottom);
        assert!(state.update(
            (500, 950),
            work,
            None,
            1_000 + u64::from(DOCK_DWELL_MS)
        ));
        assert_eq!(state.side, DockSide::Top);
        assert!(state.candidate.is_none());

        // Top-band dwell returns to bottom.
        assert!(!state.update((500, 100), work, None, 5_000));
        assert_eq!(state.side, DockSide::Top);
        assert!(state.update(
            (500, 100),
            work,
            None,
            5_000 + u64::from(DOCK_DWELL_MS)
        ));
        assert_eq!(state.side, DockSide::Bottom);

        // Opposite band does nothing for the current side.
        let mut top = DockState {
            side: DockSide::Top,
            ..DockState::default()
        };
        assert!(!top.update((500, 500), work, None, 0));
        assert_eq!(top.side, DockSide::Top);
        assert!(!top.update((500, 950), work, None, 100));
        assert_eq!(top.side, DockSide::Top, "bottom band leaves a top bar in place");
        assert!(top.candidate.is_none());

        // Leaving the band resets the dwell timer.
        let mut reset = DockState::default();
        assert!(!reset.update((500, 950), work, None, 1_000));
        assert!(!reset.update((500, 500), work, None, 1_200));
        assert!(reset.candidate.is_none());
        assert!(!reset.update((500, 950), work, None, 1_300));
        assert!(!reset.update(
            (500, 950),
            work,
            None,
            1_300 + u64::from(DOCK_DWELL_MS) - 1
        ));
        assert!(reset.update(
            (500, 950),
            work,
            None,
            1_300 + u64::from(DOCK_DWELL_MS)
        ));
        assert_eq!(reset.side, DockSide::Top);
    }

    #[test]
    fn dock_sticky_guard_over_bar_never_flips() {
        let work = Rect::new(0, 0, 1920, 1040).unwrap();
        let total = 12;
        let sticky = palette_bar_sticky_rect(work, total, DockSide::Bottom).expect("sticky rect");
        let pos = palette_bar_surface_position(work, total, DockSide::Bottom).unwrap();
        let card = palette_bar_card_screen_rect(pos, total).unwrap();
        assert_eq!(
            dock_zone((card.left + 2, card.top + 2), work),
            DockZone::BottomBand,
            "the bottom-docked bar sits inside the bottom band"
        );
        let inside = (card.left + card.width / 2, card.top + card.height / 2);
        let mut state = DockState::default();
        for now in [0u64, 100, 500, 1_000] {
            assert!(!state.update(inside, work, Some(sticky), now));
            assert_eq!(state.side, DockSide::Bottom);
            assert!(state.candidate.is_none());
        }
        // The inflated edge is sticky too.
        assert!(!state.update((sticky.left, sticky.top), work, Some(sticky), 2_000));
        assert!(state.candidate.is_none());
        // Just outside the inflated rect, the bottom band flips after dwell.
        let outside = (
            card.left - BAR_STICKY_INFLATE - 2,
            card.top + card.height / 2,
        );
        assert!(!sticky.contains(outside.0, outside.1));
        assert!(!state.update(outside, work, Some(sticky), 3_000));
        assert!(state.update(
            outside,
            work,
            Some(sticky),
            3_000 + u64::from(DOCK_DWELL_MS)
        ));
        assert_eq!(state.side, DockSide::Top);
    }

    #[test]
    fn work_area_top_and_bottom_bar_rects_are_centred_and_contained() {
        for work in [
            Rect::new(0, 0, 1920, 1040).unwrap(),
            Rect::new(-1920, -200, 1920, 1040).unwrap(),
        ] {
            for total in [12usize, 64] {
                let bottom = palette_bar_surface_position(work, total, DockSide::Bottom)
                    .expect("bottom position");
                let bottom_card = palette_bar_card_screen_rect(bottom, total).unwrap();
                assert_eq!(
                    bottom_card.left + bottom_card.width / 2,
                    work.left + work.width / 2
                );
                assert_eq!(bottom_card.bottom(), work.bottom() - BAR_DOCK_GAP);
                assert!(bottom_card.left >= work.left);
                assert!(bottom_card.right() <= work.right());
                let (surface_w, surface_h) = palette_bar_surface_size(total).unwrap();
                assert!(bottom.0 >= work.left && bottom.0 + surface_w <= work.right());
                assert!(bottom.1 >= work.top && bottom.1 + surface_h <= work.bottom());

                let top = palette_bar_surface_position(work, total, DockSide::Top)
                    .expect("top position");
                let top_card = palette_bar_card_screen_rect(top, total).unwrap();
                assert_eq!(
                    top_card.left + top_card.width / 2,
                    work.left + work.width / 2
                );
                assert_eq!(top_card.top, work.top + BAR_DOCK_GAP);
                assert!(top_card.left >= work.left);
                assert!(top_card.right() <= work.right());
                assert!(top.0 >= work.left && top.0 + surface_w <= work.right());
                assert!(top.1 >= work.top && top.1 + surface_h <= work.bottom());
                assert!(
                    top_card.bottom() < bottom_card.top,
                    "top and bottom bars are disjoint"
                );
            }
        }
    }

    #[test]
    fn loupe_clamp_avoids_top_and_bottom_bar_bands() {
        let work = Rect::new(0, 0, 1920, 1040).unwrap();
        let bounds = work;
        let loupe = (PANEL_W, PANEL_H);
        let bottom = palette_bar_reservation(work, true, DockSide::Bottom).unwrap();
        let top = palette_bar_reservation(work, true, DockSide::Top).unwrap();
        assert!(top.edge < bottom.edge);
        for cursor in [(960, 1010), (500, 400), (1900, 1020), (100, 10)] {
            let pos =
                clamp_loupe_position_avoiding_bar(cursor, loupe, bounds, LOUPE_GAP, Some(bottom));
            assert!(
                pos.1 + loupe.1 <= bottom.edge - LOUPE_GAP,
                "cursor={cursor:?} pos={pos:?} bottom={bottom:?}"
            );
            assert!(pos.0 >= bounds.left && pos.0 + loupe.0 <= bounds.right());
            assert!(pos.1 >= bounds.top);

            let pos =
                clamp_loupe_position_avoiding_bar(cursor, loupe, bounds, LOUPE_GAP, Some(top));
            assert!(
                pos.1 >= top.edge + LOUPE_GAP,
                "cursor={cursor:?} pos={pos:?} top={top:?}"
            );
            assert!(pos.1 + loupe.1 <= bounds.bottom());
            assert!(pos.0 >= bounds.left && pos.0 + loupe.0 <= bounds.right());
        }

        let negative = Rect::new(-1920, -200, 1920, 1040).unwrap();
        let reservation = palette_bar_reservation(negative, true, DockSide::Top).unwrap();
        let pos = clamp_loupe_position_avoiding_bar(
            (-500, -100),
            loupe,
            negative,
            LOUPE_GAP,
            Some(reservation),
        );
        assert!(pos.1 >= reservation.edge + LOUPE_GAP);
        assert!(pos.0 >= negative.left && pos.0 + loupe.0 <= negative.right());
        assert!(pos.1 + loupe.1 <= negative.bottom());
    }

    #[test]
    fn overflow_chip_layout_and_width_adapt_only_above_sixteen_colors() {
        for count in [1usize, 12, 16] {
            assert_eq!(palette_bar_overflow_count(count), 0);
            assert_eq!(palette_bar_overflow_text(count), None);
            assert!(palette_bar_overflow_chip_rect(count).is_none());
        }
        let width16 = palette_bar_card_width(16).unwrap();
        let width17 = palette_bar_card_width(17).unwrap();
        let width64 = palette_bar_card_width(64).unwrap();
        assert!(width17 > width16);
        assert_eq!(width17, width64, "chip width is fixed for one or two digits");
        assert_eq!(palette_bar_overflow_count(64), 48);
        assert_eq!(palette_bar_overflow_text(17).as_deref(), Some("+1"));
        assert_eq!(palette_bar_overflow_text(64).as_deref(), Some("+48"));

        for count in [17usize, 30, 64] {
            let card_w = palette_bar_card_width(count).unwrap();
            let last = palette_bar_tile_rect(count, 15).unwrap();
            let chip = palette_bar_overflow_chip_rect(count).unwrap();
            assert_eq!(chip.top, BAR_GRID_TOP);
            assert_eq!(chip.height, BAR_TILE_PX);
            assert_eq!(chip.width, BAR_OVERFLOW_CHIP_W);
            assert_eq!(last.right() + BAR_OVERFLOW_GAP, chip.left);
            assert!(chip.right() <= card_w - BAR_PAD_X);
            assert!(palette_bar_tile_rect(count, 16).is_none());
            let (surface_w, _) = palette_bar_surface_size(count).unwrap();
            assert_eq!(surface_w - BAR_SHADOW_MARGIN * 2, card_w);
        }

        let work = Rect::new(0, 0, 1920, 1040).unwrap();
        let count = 20;
        let pos = palette_bar_surface_position(work, count, DockSide::Bottom).unwrap();
        let chip = palette_bar_overflow_chip_rect(count).unwrap();
        let chip_screen = Rect {
            left: pos.0 + BAR_SHADOW_MARGIN + chip.left,
            top: pos.1 + BAR_SHADOW_MARGIN + chip.top,
            width: chip.width,
            height: chip.height,
        };
        let point = (chip_screen.left + 2, chip_screen.top + 2);
        assert_eq!(palette_bar_swatch_at(point, pos, count), None);
        assert_eq!(
            palette_bar_hit_test(point, pos, count),
            PaletteBarHit::Empty,
            "the overflow chip is informational, not a swatch"
        );
        let (surface_w, surface_h) = palette_bar_surface_size(count).unwrap();
        assert!(pos.0 >= work.left && pos.0 + surface_w <= work.right());
        assert!(pos.1 >= work.top && pos.1 + surface_h <= work.bottom());
    }

    #[test]
    fn palette_bar_target_label_uses_saving_to_wording() {
        assert_eq!(
            palette_bar_label_text(Lang::En, "Material", None),
            "Saving to: Material"
        );
        assert_eq!(
            palette_bar_label_text(Lang::Es, "Material", None),
            "Guardando en: Material"
        );
        assert_eq!(
            palette_bar_label_text(Lang::En, "Default", Some("#4caf50")),
            "Saving to: Default · #4caf50"
        );
        assert_eq!(
            palette_bar_label_text(Lang::Es, "Default", Some("#4caf50")),
            "Guardando en: Default · #4caf50"
        );
    }

    #[test]
    fn digits_map_one_to_nine_and_zero_to_swatches_one_through_ten() {
        for digit in 1..=9u32 {
            assert_eq!(digit_swatch_index(0x30 + digit), Some(digit as usize - 1));
            assert_eq!(digit_swatch_index(0x60 + digit), Some(digit as usize - 1));
        }
        assert_eq!(digit_swatch_index(0x30), Some(9));
        assert_eq!(digit_swatch_index(0x60), Some(9));
        assert_eq!(digit_swatch_index(0x53), None, "S is not a quick-copy digit");
        assert_eq!(digit_swatch_index(0x0D), None);
        assert_eq!(digit_swatch_index(0x20), None);

        use crate::palettes::{Palette, PaletteStore};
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
        assert_eq!(view.overflow(), 48);
        for digit in 1..=9u32 {
            let color = digit_swatch_color(&view, 0x30 + digit).expect("digit exists");
            let expected = (digit - 1) as u8;
            assert_eq!(color, Rgb::new(expected, expected, expected));
        }
        assert_eq!(digit_swatch_color(&view, 0x30), Some(Rgb::new(9, 9, 9)));
        assert_eq!(digit_swatch_color(&view, 0x56), None, "non-digit does nothing");

        let five = PaletteStore {
            palettes: vec![Palette {
                id: "p1".into(),
                name: "Five".into(),
                colors: (0..5)
                    .map(|i| format!("#{i:02x}{i:02x}{i:02x}"))
                    .collect(),
            }],
            active: Some("p1".into()),
        };
        let view = active_palette_view(&five).unwrap();
        assert_eq!(digit_swatch_color(&view, 0x35), Some(Rgb::new(4, 4, 4)));
        assert_eq!(digit_swatch_color(&view, 0x36), None);
        assert_eq!(digit_swatch_color(&view, 0x30), None);
    }

    #[test]
    fn dock_timer_action_arms_disarms_and_always_kills_on_fire() {
        assert_eq!(dock_timer_action(false, None), DockTimerAction::Leave);
        assert_eq!(dock_timer_action(true, None), DockTimerAction::Disarm);
        assert_eq!(
            dock_timer_action(false, Some(120)),
            DockTimerAction::Arm(120)
        );
        assert_eq!(
            dock_timer_action(false, Some(0)),
            DockTimerAction::Arm(1),
            "arm delay is never zero"
        );
        assert_eq!(
            dock_timer_action(true, Some(120)),
            DockTimerAction::Leave,
            "an armed timer is not re-armed on every mouse move"
        );
        assert_eq!(
            dock_timer_on_fire(),
            DockTimerAction::Disarm,
            "firing the repeating dock timer always kills it"
        );
    }

    #[test]
    fn palette_swatch_color_shared_helper_bounds_checks() {
        use crate::palettes::PaletteStore;
        let mut store = PaletteStore::defaults();
        store.set_active("p2").unwrap();
        let view = active_palette_view(&store).unwrap();
        assert_eq!(
            palette_swatch_color(&view, 0),
            Some(Rgb::new(0xf4, 0x43, 0x36))
        );
        assert_eq!(palette_swatch_color(&view, 11), Some(Rgb::new(0xff, 0x57, 0x22)));
        assert_eq!(palette_swatch_color(&view, 12), None);
        assert_eq!(
            palette_swatch_color(&view, 0),
            digit_swatch_color(&view, 0x31)
        );
    }

    #[test]
    fn pressed_state_clears_on_pointer_leave_after_click_and_palette_switch() {
        let work = Rect::new(0, 0, 1920, 1040).unwrap();
        let total = 12;
        let pos = palette_bar_surface_position(work, total, DockSide::Bottom).unwrap();
        let tile0 = palette_bar_swatch_screen_rect(pos, total, 0).unwrap();
        let tile2 = palette_bar_swatch_screen_rect(pos, total, 2).unwrap();
        let p0 = (tile0.left + 4, tile0.top + 4);
        let p2 = (tile2.left + 4, tile2.top + 4);

        let mut hover = PaletteBarHover::default();
        assert!(hover.update_hover(p0, pos, total));
        assert!(hover.on_click_swatch(0));
        assert_eq!(hover.pressed, Some(0));
        assert!(hover.update_hover(p0, pos, total));
        assert_eq!(hover.hovered, Some(0));
        assert_eq!(hover.pressed, Some(0), "still over the pressed swatch");
        assert!(hover.update_hover(p2, pos, total));
        assert_eq!(hover.hovered, Some(2));
        assert_eq!(hover.pressed, None, "leaving the pressed swatch clears it");

        assert!(hover.on_click_swatch(2));
        assert!(hover.on_pointer_leave());
        assert_eq!(hover, PaletteBarHover::default());

        assert!(hover.on_click_swatch(2));
        assert!(hover.clear_pressed(), "pressed clears after click");
        assert_eq!(hover.pressed, None);
        assert!(!hover.clear_pressed());

        assert!(hover.on_click_swatch(1));
        assert!(hover.reset(), "palette switch / flip resets hover and pressed");
        assert_eq!(hover, PaletteBarHover::default());
    }
}

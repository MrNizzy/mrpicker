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
pub const BADGE_W: i32 = 112;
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
pub const CONFIRMATION_MS: u32 = 600;
pub const CONFIRM_TIMER_ID: usize = 2;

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

fn draw_rounded_rect_bgra(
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

fn draw_rounded_frame_bgra(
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
    let shadow_rect = Rect {
        top: card.top + SHADOW_OFFSET_Y,
        ..card
    };
    for row in 0..rows {
        let row_start = row * stride;
        let py = row as f32 + 0.5;
        for col in 0..stride / 4 {
            let px = col as f32 + 0.5;
            let distance = sdf_rounded_rect(px, py, shadow_rect, CARD_RADIUS);
            if distance <= 0.0 {
                continue;
            }
            let alpha =
                shadow_falloff(distance, SHADOW_SPREAD as f32) * 0.45;
            if alpha <= 0.002 {
                continue;
            }
            let offset = row_start + col * 4;
            blend_premultiplied_bgra(&mut pixels[offset..offset + 4], Rgb::new(0, 0, 0), alpha);
        }
    }
    draw_rounded_rect_bgra(&mut pixels, stride, card, CARD_RADIUS, palette.card_bg, 1.0);
    draw_rounded_frame_bgra(&mut pixels, stride, card, CARD_RADIUS, 1, palette.card_border);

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
pub use platform::pick_once;

#[cfg(windows)]
mod platform {
    use super::{
        ACTIVE_OVERLAY, BADGE_H, CARD_LEFT, CARD_TOP, CARD_W, CONFIRM_TIMER_ID, CONFIRMATION_MS,
        CopyStatus, DIM_PERCENT, FrameAction, GRID_CELLS, GRID_RADIUS, HINT_HEIGHT, HINT_TOP,
        HookTracker, LOUPE_GAP, MOVE_POSTED, OverlayError, OverlayPalette, OverlayStyle, PANEL_H,
        PANEL_W, PANEL_PAD, PENDING_MOVE, PICK_POINT, PickOutcome, Rect, SWATCH_RADIUS,
        SWATCH_SIZE, SWATCH_TOP, TEXT_LEFT, TIMER_ID, WM_APP_OVERLAY_CANCEL,
        WM_APP_OVERLAY_MOVE, WM_APP_OVERLAY_PICK, clamp_loupe_position, dim_bgra,
        fill_bgra_rect, frame_action, grid_screen_point, pack_point, stage, unpack_point,
    };
    use crate::capture::Frame;
    use crate::color::Rgb;
    use crate::format::{ColorFormat, format_overlay_value};
    use crate::i18n::{Lang, OVERLAY_COPIED, OVERLAY_COPY_FAILED, OVERLAY_HINT, tr};
    use std::ffi::c_void;
    use std::sync::atomic::Ordering;
    use std::time::Instant;
    use windows::Win32::Foundation::{
        COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM,
    };
    use windows::Win32::Graphics::Gdi::{
        AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
        CreateCompatibleDC, CreateDIBSection, CreateFontW, DIB_RGB_COLORS, DRAW_TEXT_FORMAT,
        DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_SINGLELINE, DT_VCENTER, DeleteDC, DeleteObject,
        DrawTextW, GdiFlush, GetDC, HDC, HFONT, HGDIOBJ, ReleaseDC, SelectObject, SetBkMode,
        SetTextColor, TRANSPARENT,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
        GetCursorPos, GetMessageW, GetWindowLongPtrW, HHOOK, HMENU, IDC_CROSS, KBDLLHOOKSTRUCT,
        KillTimer, LoadCursorW, MA_NOACTIVATE, MSLLHOOKSTRUCT, MSG, PostMessageW, PostQuitMessage,
        RegisterClassExW, SW_SHOWNOACTIVATE, SetTimer, SetWindowLongPtrW, SetWindowsHookExW,
        ShowWindow, TranslateMessage, UnhookWindowsHookEx, UpdateLayeredWindow, ULW_ALPHA,
        WH_KEYBOARD_LL, WH_MOUSE_LL, WINDOW_EX_STYLE, WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
        WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, GWLP_USERDATA, WM_ERASEBKGND, WM_KEYDOWN,
        WM_LBUTTONDOWN, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_NCCREATE, WM_RBUTTONDOWN, WM_SYSKEYDOWN,
        WM_TIMER,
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

    fn create_ui_font(height: i32, weight: i32) -> HFONT {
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

    fn draw_text(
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

    struct LayeredSurface {
        hdc: HDC,
        bitmap: windows::Win32::Graphics::Gdi::HBITMAP,
        old: HGDIOBJ,
        bits: *mut u8,
        width: i32,
        height: i32,
        len: usize,
    }

    impl LayeredSurface {
        fn create(width: i32, height: i32) -> Result<Self, OverlayError> {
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

        fn pixels(&mut self) -> &mut [u8] {
            unsafe { std::slice::from_raw_parts_mut(self.bits, self.len) }
        }

        fn present(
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
            let badge_font = create_ui_font(-13, 600);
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
            primary: &str,
            secondary: Option<&str>,
            status: Option<CopyStatus>,
        ) {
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
            super::draw_center_marker(
                pixels,
                stride,
                card_offset,
                color,
                self.palette,
            );

            let swatch =
                super::swatch_rect().offset(card_offset.0, card_offset.1);
            super::draw_rounded_rect_bgra(
                pixels,
                stride,
                swatch,
                SWATCH_RADIUS,
                color,
                1.0,
            );
            super::draw_rounded_frame_bgra(
                pixels,
                stride,
                swatch,
                SWATCH_RADIUS,
                2,
                crate::look::contrast_text(color),
            );

            let mut status_text_color = self.palette.accent_text;
            let mut badge_rect = None;
            if let Some(status) = status {
                let (background, color_text, text) = match status {
                    CopyStatus::Copied => (
                        self.palette.accent,
                        self.palette.accent_text,
                        tr(self.lang, OVERLAY_COPIED),
                    ),
                    CopyStatus::CopyFailed => (
                        self.palette.error,
                        self.palette.error_text,
                        tr(self.lang, OVERLAY_COPY_FAILED),
                    ),
                };
                status_text_color = color_text;
                let badge =
                    super::status_badge_rect().offset(card_offset.0, card_offset.1);
                super::draw_rounded_rect_bgra(
                    pixels,
                    stride,
                    badge,
                    BADGE_H / 2,
                    background,
                    1.0,
                );
                badge_rect = Some((badge, text));
            }

            let hdc = self.surface.hdc;
            let dx = card_offset.0;
            let dy = card_offset.1;
            let mut text_rects = Vec::with_capacity(3);
            if let Some(secondary_text) = secondary {
                let primary_rect = (
                    dx + TEXT_LEFT,
                    dy + SWATCH_TOP + 1,
                    dx + CARD_W - PANEL_PAD,
                    dy + SWATCH_TOP + 26,
                );
                draw_text(
                    hdc,
                    self.value_font,
                    primary,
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
                    primary,
                    primary_rect,
                    self.palette.text,
                    DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
                );
                text_rects.push(primary_rect);
            }

            if let Some((badge, text)) = badge_rect {
                let badge_text_rect = (
                    badge.left,
                    badge.top,
                    badge.right(),
                    badge.bottom(),
                );
                draw_text(
                    hdc,
                    self.badge_font,
                    text,
                    badge_text_rect,
                    status_text_color,
                    DT_CENTER | DT_SINGLELINE | DT_VCENTER,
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
        last_render: Instant,
        timer_active: bool,
        default_format: ColorFormat,
        confirmation_active: bool,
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

        fn tick(&mut self) {
            if self.confirmation_active {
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

        fn show_loupe(
            &mut self,
            cursor: (i32, i32),
            color: Rgb,
            status: Option<CopyStatus>,
        ) {
            let (primary, secondary) = format_overlay_value(color, self.default_format);
            self.loupe_surface.render(
                &self.frame,
                cursor,
                color,
                &primary,
                secondary.as_deref(),
                status,
            );
            let position = clamp_loupe_position(
                cursor,
                (PANEL_W, PANEL_H),
                self.virtual_rect,
                LOUPE_GAP,
            );
            let _ = self.loupe_surface.present(self.loupe_hwnd, position);
            self.rendered_cursor = cursor;
            self.last_render = Instant::now();
        }

        fn render_now(&mut self) {
            let cursor = self.pending_cursor;
            let color = self.frame.sample_or_black(cursor.0, cursor.1);
            self.show_loupe(cursor, color, None);
        }

        fn cancel(&mut self) {
            if self.confirmation_active {
                self.stop_confirmation_timer();
                self.done = true;
            } else {
                self.outcome = Some(PickOutcome::Cancelled);
                self.done = true;
            }
        }

        fn finish_confirmation(&mut self) {
            self.stop_confirmation_timer();
            self.confirmation_active = false;
            self.done = true;
        }

        fn on_pick(&mut self, point: (i32, i32)) {
            let Some(color) = self.frame.sample(point.0, point.1) else {
                self.cancel();
                return;
            };
            let label = crate::format::format_color(color, self.default_format);
            let copied = match crate::clipboard::write_text(&label) {
                Ok(()) => true,
                Err(error) => {
                    eprintln!("mrpicker: clipboard copy failed: {error}");
                    false
                }
            };
            self.stop_timer();
            self.pending_cursor = point;
            self.outcome = Some(PickOutcome::Picked(color));
            self.confirmation_active = true;
            let status = if copied {
                CopyStatus::Copied
            } else {
                CopyStatus::CopyFailed
            };
            self.show_loupe(point, color, Some(status));
            let timer = unsafe {
                SetTimer(self.dim_hwnd, CONFIRM_TIMER_ID, CONFIRMATION_MS, None)
            };
            if timer == 0 {
                self.confirmation_active = false;
                self.done = true;
            }
        }

        fn shutdown(&mut self) {
            self.stop_timer();
            self.stop_confirmation_timer();
            self.hooks.take();
            ACTIVE_OVERLAY.store(0, Ordering::SeqCst);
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
                    if runtime.confirmation_active {
                        return LRESULT(0);
                    }
                    let point = unpack_point(PENDING_MOVE.load(Ordering::SeqCst));
                    runtime.pending_cursor = point;
                    runtime.tick();
                    return LRESULT(0);
                }
                WM_APP_OVERLAY_PICK => {
                    if runtime.confirmation_active {
                        return LRESULT(0);
                    }
                    let point = unpack_point(PICK_POINT.load(Ordering::SeqCst));
                    runtime.on_pick(point);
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
                && matches!(message, WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_RBUTTONDOWN)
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
                if info.vkCode == VK_ESCAPE.0 as u32 {
                    let active = ACTIVE_OVERLAY.load(Ordering::SeqCst);
                    if active != 0 {
                        unsafe {
                            let _ = PostMessageW(
                                HWND(active as *mut c_void),
                                WM_APP_OVERLAY_CANCEL,
                                WPARAM(0),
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

    fn cursor_position() -> Result<(i32, i32), OverlayError> {
        let mut point = POINT::default();
        unsafe { GetCursorPos(&mut point) }.map_err(|error| stage("cursor", error.code().0 as u32))?;
        Ok((point.x, point.y))
    }

    fn overlay_ex_style() -> WINDOW_EX_STYLE {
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
        let initial_cursor = cursor_position()?;
        let initial_color = frame.sample_or_black(initial_cursor.0, initial_cursor.1);
        let (initial_primary, initial_secondary) =
            format_overlay_value(initial_color, default_format);
        loupe_surface.render(
            &frame,
            initial_cursor,
            initial_color,
            &initial_primary,
            initial_secondary.as_deref(),
            None,
        );
        let initial_position = clamp_loupe_position(
            initial_cursor,
            (PANEL_W, PANEL_H),
            virtual_rect,
            LOUPE_GAP,
        );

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
            last_render: Instant::now(),
            timer_active: false,
            default_format,
            confirmation_active: false,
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
}

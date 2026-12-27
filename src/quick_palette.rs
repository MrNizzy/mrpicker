//! Quick Palette panel: a compact, non-activating topmost layered window that
//! copies colours from the target palette and stays open for multiple copies.
//!
//! Pure geometry, key mapping, selection/hover state and toast helpers live at
//! the top of this module so they are unit-testable without Win32. The
//! Windows platform code at the bottom reuses the overlay's anti-aliased
//! raster helpers, layered-surface presentation, docking state machine and
//! low-level hook pattern.

use crate::color::{Rgb, parse_hex};
use crate::format::{ColorFormat, format_color};
use crate::i18n::Lang;
use crate::overlay::{
    DockSide, DockTimerAction, OverlayPalette, Rect, dock_timer_action, dock_timer_on_fire,
    palette_bar_swatch_fill, palette_bar_swatch_ring, palette_cycling_enabled,
};
use std::sync::atomic::{AtomicIsize, Ordering};

pub const QP_COLUMNS: usize = 8;
pub const QP_MAX_ROWS: usize = 8;
pub const QP_MAX_SWATCHES: usize = QP_COLUMNS * QP_MAX_ROWS;
pub const QP_TILE_PX: i32 = 24;
pub const QP_TILE_GAP: i32 = 4;
pub const QP_TILE_PITCH: i32 = QP_TILE_PX + QP_TILE_GAP;
pub const QP_PAD_X: i32 = 18;
pub const QP_GRID_W: i32 =
    QP_COLUMNS as i32 * QP_TILE_PX + (QP_COLUMNS as i32 - 1) * QP_TILE_GAP;
pub const QP_CARD_W: i32 = QP_GRID_W + QP_PAD_X * 2;
pub const QP_PAD_TOP: i32 = 10;
pub const QP_TITLE_H: i32 = 16;
pub const QP_TITLE_GAP: i32 = 6;
pub const QP_GRID_TOP: i32 = QP_PAD_TOP + QP_TITLE_H + QP_TITLE_GAP;
pub const QP_EMPTY_H: i32 = 22;
pub const QP_STATUS_GAP: i32 = 8;
pub const QP_STATUS_H: i32 = 18;
pub const QP_HINT_GAP: i32 = 2;
pub const QP_HINT_H: i32 = 14;
pub const QP_PAD_BOTTOM: i32 = 10;
pub const QP_CARD_RADIUS: i32 = 14;
pub const QP_SHADOW_MARGIN: i32 = 10;
pub const QP_DOCK_GAP: i32 = 24;
pub const QP_STICKY_INFLATE: i32 = 4;
pub const QP_TILE_RADIUS: i32 = 6;
pub const QP_TOAST_MS: u32 = 1200;

const _: () = {
    assert!(QP_MAX_SWATCHES == 64);
    assert!(QP_MAX_SWATCHES == crate::palettes::MAX_COLORS);
    assert!(QP_TILE_PX >= 24 && QP_TILE_PX <= 26);
    assert!(QP_TILE_PITCH == QP_TILE_PX + QP_TILE_GAP);
    assert!(QP_GRID_W == 220);
    assert!(QP_CARD_W == 256);
    assert!(QP_GRID_TOP == 32);
    assert!(QP_TOAST_MS >= 900 && QP_TOAST_MS <= 1500);
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickPaletteAction {
    Open,
    Close,
    Ignore,
}

/// Shared rule for the Quick Palette hotkey and tray entry: ignored while the
/// pick overlay is active (so the overlay keeps priority), toggled otherwise.
pub fn quick_palette_toggle_action(
    overlay_active: bool,
    panel_active: bool,
) -> QuickPaletteAction {
    if overlay_active {
        QuickPaletteAction::Ignore
    } else if panel_active {
        QuickPaletteAction::Close
    } else {
        QuickPaletteAction::Open
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickPaletteView {
    pub name: String,
    pub colors: Vec<Rgb>,
    pub can_cycle: bool,
}

/// Snapshot of the target palette for the quick panel: all valid colours up to
/// the 64-swatch grid cap (unlike the overlay bar, which caps at 16).
pub fn quick_palette_view(store: &crate::palettes::PaletteStore) -> QuickPaletteView {
    let palette = store.active_palette();
    let colors = palette
        .map(|palette| {
            palette
                .colors
                .iter()
                .filter_map(|hex| parse_hex(hex))
                .take(QP_MAX_SWATCHES)
                .collect::<Vec<Rgb>>()
        })
        .unwrap_or_default();
    QuickPaletteView {
        name: palette.map(|palette| palette.name.clone()).unwrap_or_default(),
        colors,
        can_cycle: palette_cycling_enabled(store.palettes.len()),
    }
}

pub fn quick_panel_rows(color_count: usize) -> i32 {
    let count = color_count.min(QP_MAX_SWATCHES);
    count.div_ceil(QP_COLUMNS) as i32
}

pub fn quick_panel_grid_height(color_count: usize) -> i32 {
    let rows = quick_panel_rows(color_count);
    if rows == 0 {
        QP_EMPTY_H
    } else {
        rows * QP_TILE_PX + (rows - 1) * QP_TILE_GAP
    }
}

pub fn quick_panel_status_top(color_count: usize) -> i32 {
    QP_GRID_TOP + quick_panel_grid_height(color_count) + QP_STATUS_GAP
}

pub fn quick_panel_hint_top(color_count: usize) -> i32 {
    quick_panel_status_top(color_count) + QP_STATUS_H + QP_HINT_GAP
}

pub fn quick_panel_card_height(color_count: usize) -> i32 {
    quick_panel_hint_top(color_count) + QP_HINT_H + QP_PAD_BOTTOM
}

pub fn quick_panel_card_size(color_count: usize) -> (i32, i32) {
    (QP_CARD_W, quick_panel_card_height(color_count))
}

pub fn quick_panel_surface_size(color_count: usize) -> (i32, i32) {
    let (width, height) = quick_panel_card_size(color_count);
    (
        width + QP_SHADOW_MARGIN * 2,
        height + QP_SHADOW_MARGIN * 2,
    )
}

/// Card-local title rectangle (target palette name + optional hovered hex).
pub fn quick_panel_title_rect() -> Rect {
    Rect {
        left: QP_PAD_X,
        top: QP_PAD_TOP,
        width: QP_CARD_W - QP_PAD_X * 2,
        height: QP_TITLE_H,
    }
}

/// Card-local empty-state message rectangle shown when the palette has no
/// colours (occupies the grid area).
pub fn quick_panel_empty_rect() -> Rect {
    Rect {
        left: QP_PAD_X,
        top: QP_GRID_TOP,
        width: QP_CARD_W - QP_PAD_X * 2,
        height: QP_EMPTY_H,
    }
}

/// Card-local toast/status pill rectangle.
pub fn quick_panel_status_rect(color_count: usize) -> Rect {
    Rect {
        left: QP_PAD_X,
        top: quick_panel_status_top(color_count),
        width: QP_CARD_W - QP_PAD_X * 2,
        height: QP_STATUS_H,
    }
}

/// Card-local hint line rectangle.
pub fn quick_panel_hint_rect(color_count: usize) -> Rect {
    Rect {
        left: QP_PAD_X,
        top: quick_panel_hint_top(color_count),
        width: QP_CARD_W - QP_PAD_X * 2,
        height: QP_HINT_H,
    }
}

/// Card-local rectangle of swatch `index` in the 8-column grid.
pub fn quick_panel_tile_rect(color_count: usize, index: usize) -> Option<Rect> {
    let count = color_count.min(QP_MAX_SWATCHES);
    if index >= count {
        return None;
    }
    let col = (index % QP_COLUMNS) as i32;
    let row = (index / QP_COLUMNS) as i32;
    Some(Rect {
        left: QP_PAD_X + col * QP_TILE_PITCH,
        top: QP_GRID_TOP + row * QP_TILE_PITCH,
        width: QP_TILE_PX,
        height: QP_TILE_PX,
    })
}

fn panel_surface_y(work: Rect, color_count: usize, side: DockSide) -> i32 {
    let surface_h = quick_panel_surface_size(color_count).1;
    let card_top = match side {
        DockSide::Bottom => work
            .bottom()
            .saturating_sub(QP_DOCK_GAP)
            .saturating_sub(quick_panel_card_height(color_count)),
        DockSide::Top => work.top.saturating_add(QP_DOCK_GAP),
    };
    let max_y = work
        .bottom()
        .saturating_sub(surface_h)
        .max(work.top);
    (card_top - QP_SHADOW_MARGIN).clamp(work.top, max_y)
}

/// Top-left screen position of the panel surface docked at the horizontal
/// centre of `work` on `side`.
pub fn quick_panel_surface_position(
    work: Rect,
    color_count: usize,
    side: DockSide,
) -> (i32, i32) {
    let (surface_w, _) = quick_panel_surface_size(color_count);
    let card_w = surface_w - QP_SHADOW_MARGIN * 2;
    let card_left = work.left + (work.width - card_w) / 2;
    let max_x = work
        .right()
        .saturating_sub(surface_w)
        .max(work.left);
    let x = (card_left - QP_SHADOW_MARGIN).clamp(work.left, max_x);
    (x, panel_surface_y(work, color_count, side))
}

/// Screen-space card rectangle (excluding the transparent shadow margin).
pub fn quick_panel_card_screen_rect(position: (i32, i32), color_count: usize) -> Rect {
    Rect {
        left: position.0.saturating_add(QP_SHADOW_MARGIN),
        top: position.1.saturating_add(QP_SHADOW_MARGIN),
        width: QP_CARD_W,
        height: quick_panel_card_height(color_count),
    }
}

/// Screen-space rectangle of swatch `index`.
pub fn quick_panel_tile_screen_rect(
    position: (i32, i32),
    color_count: usize,
    index: usize,
) -> Option<Rect> {
    let tile = quick_panel_tile_rect(color_count, index)?;
    Some(Rect {
        left: position.0.saturating_add(QP_SHADOW_MARGIN + tile.left),
        top: position.1.saturating_add(QP_SHADOW_MARGIN + tile.top),
        width: tile.width,
        height: tile.height,
    })
}

/// Returns the swatch index under `point`, if any.
pub fn quick_panel_swatch_at(
    point: (i32, i32),
    position: (i32, i32),
    color_count: usize,
) -> Option<usize> {
    let count = color_count.min(QP_MAX_SWATCHES);
    (0..count).find(|&index| {
        quick_panel_tile_screen_rect(position, color_count, index)
            .map(|rect| rect.contains(point.0, point.1))
            .unwrap_or(false)
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickPanelHit {
    Swatch(usize),
    Empty,
    Outside,
}

/// Resolves a click against the quick panel: swatch hit, card area (consumed,
/// never closes the panel) or outside (closes the panel).
pub fn quick_panel_hit_test(
    point: (i32, i32),
    position: (i32, i32),
    color_count: usize,
) -> QuickPanelHit {
    if let Some(index) = quick_panel_swatch_at(point, position, color_count) {
        return QuickPanelHit::Swatch(index);
    }
    if quick_panel_card_screen_rect(position, color_count).contains(point.0, point.1) {
        QuickPanelHit::Empty
    } else {
        QuickPanelHit::Outside
    }
}

/// Card rectangle inflated by the sticky margin: docking never flips while the
/// pointer is inside it so swatches remain clickable.
pub fn quick_panel_sticky_rect(
    work: Rect,
    color_count: usize,
    side: DockSide,
) -> Rect {
    quick_panel_card_screen_rect(
        quick_panel_surface_position(work, color_count, side),
        color_count,
    )
    .inflate(QP_STICKY_INFLATE)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionMove {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickPanelKey {
    Close,
    MoveSelection(SelectionMove),
    CopySelected,
    CopyIndex(usize),
    CyclePalette(i8),
}

/// Keyboard mapping while the panel is open: Esc closes, Tab/Shift+Tab cycles
/// palettes, arrows move the grid selection, Enter/Space copies the selection
/// and digits `1`–`9`/`0` (top row or numpad) copy swatches #1–#10.
pub fn map_quick_panel_key(vk: u32, shift: bool) -> Option<QuickPanelKey> {
    map_quick_panel_key_with_modifiers(vk, shift, false, false, false)
}

/// Modifier-aware mapping used by the keyboard hook: keys carrying Ctrl, Alt
/// or Win are never consumed, so the configured palette hotkey (even one that
/// uses a mapped key such as Ctrl+Shift+9) and OS shortcuts like Alt+Tab or
/// Win+arrow keep working while the panel is open. Shift is only meaningful
/// for Tab (reverse palette cycle); other keys require no Shift.
pub fn map_quick_panel_key_with_modifiers(
    vk: u32,
    shift: bool,
    ctrl: bool,
    alt: bool,
    win: bool,
) -> Option<QuickPanelKey> {
    if ctrl || alt || win {
        return None;
    }
    match vk {
        0x1B => Some(QuickPanelKey::Close),
        0x09 => Some(QuickPanelKey::CyclePalette(if shift { -1 } else { 1 })),
        0x0D | 0x20 if !shift => Some(QuickPanelKey::CopySelected),
        0x25 if !shift => Some(QuickPanelKey::MoveSelection(SelectionMove::Left)),
        0x26 if !shift => Some(QuickPanelKey::MoveSelection(SelectionMove::Up)),
        0x27 if !shift => Some(QuickPanelKey::MoveSelection(SelectionMove::Right)),
        0x28 if !shift => Some(QuickPanelKey::MoveSelection(SelectionMove::Down)),
        other if !shift => {
            crate::overlay::digit_swatch_index(other).map(QuickPanelKey::CopyIndex)
        }
        _ => None,
    }
}

/// Moves the grid selection: Left/Right wrap linearly (row wrap), Up/Down
/// step by one row (8 columns) and clamp at the first/last available row.
pub fn move_selection(
    current: Option<usize>,
    movement: SelectionMove,
    color_count: usize,
) -> Option<usize> {
    let count = color_count.min(QP_MAX_SWATCHES);
    if count == 0 {
        return None;
    }
    let Some(current) = current.filter(|&index| index < count) else {
        return Some(0);
    };
    let next = match movement {
        SelectionMove::Left => (current + count - 1) % count,
        SelectionMove::Right => (current + 1) % count,
        SelectionMove::Up => {
            if current >= QP_COLUMNS {
                current - QP_COLUMNS
            } else {
                current
            }
        }
        SelectionMove::Down => {
            let target = current + QP_COLUMNS;
            if target < count { target } else { current }
        }
    };
    Some(next)
}

/// Selection ring colours: accent outline plus a contrasting inner outline.
pub fn quick_panel_selection_ring(accent: Rgb, tile_color: Rgb) -> (Rgb, Rgb) {
    (accent, crate::look::contrast_text(tile_color))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct QuickPanelHover {
    pub hovered: Option<usize>,
    pub pressed: Option<usize>,
}

impl QuickPanelHover {
    pub fn update_hover(
        &mut self,
        point: (i32, i32),
        position: (i32, i32),
        color_count: usize,
    ) -> bool {
        let next = quick_panel_swatch_at(point, position, color_count);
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

/// Visual feedback for a quick-panel swatch while hovered or pressed.
pub fn quick_panel_swatch_fill(color: Rgb, hovered: bool, pressed: bool) -> Rgb {
    palette_bar_swatch_fill(color, hovered, pressed)
}

/// Accent outline for a hovered or pressed quick-panel swatch.
pub fn quick_panel_swatch_ring(
    accent: Rgb,
    is_hovered: bool,
    is_pressed: bool,
) -> Option<(Rgb, i32)> {
    palette_bar_swatch_ring(accent, is_hovered, is_pressed)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuickToast {
    Copied(String),
    Failed(String),
}

impl QuickToast {
    pub fn text(&self) -> &str {
        match self {
            QuickToast::Copied(text) | QuickToast::Failed(text) => text,
        }
    }

    pub fn is_error(&self) -> bool {
        matches!(self, QuickToast::Failed(_))
    }
}

/// Toasts after copying a palette colour: `Copied <formatted>` in the
/// configured format, or the localized failure text when the clipboard fails.
pub fn quick_palette_copied_toast(lang: Lang, copied_value: &str) -> String {
    crate::i18n::tr_fmt(lang, crate::i18n::OVERLAY_COPIED_VALUE_FORMAT, copied_value)
}

pub fn quick_palette_copy_failed_toast(lang: Lang) -> String {
    crate::i18n::tr(lang, crate::i18n::QUICK_PALETTE_COPY_FAILED).to_string()
}

pub fn quick_palette_copy_toast(
    lang: Lang,
    copied_ok: bool,
    rgb: Rgb,
    format: ColorFormat,
) -> QuickToast {
    if copied_ok {
        let value = format_color(rgb, format);
        QuickToast::Copied(quick_palette_copied_toast(lang, &value))
    } else {
        QuickToast::Failed(quick_palette_copy_failed_toast(lang))
    }
}

/// Header text: target palette name plus the hovered swatch HEX when present.
pub fn quick_palette_title(
    lang: Lang,
    palette_name: &str,
    hover_hex: Option<&str>,
) -> String {
    match hover_hex {
        Some(hex) => crate::i18n::tr_fmt2(
            lang,
            crate::i18n::QUICK_PALETTE_TITLE_COLOR_FORMAT,
            palette_name,
            hex,
        ),
        None => crate::i18n::tr_fmt(
            lang,
            crate::i18n::QUICK_PALETTE_TITLE_FORMAT,
            palette_name,
        ),
    }
}

/// Hovered swatch HEX (`#rrggbb`), if any.
pub fn quick_panel_hover_hex(view: &QuickPaletteView, hovered: Option<usize>) -> Option<String> {
    hovered
        .and_then(|index| view.colors.get(index))
        .map(|color| color.to_hex())
}

/// Builds the static panel chrome (shadow, rounded card, accent border) once
/// so per-frame repaints only copy it.
pub fn build_quick_panel_base(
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
        left: QP_SHADOW_MARGIN,
        top: QP_SHADOW_MARGIN,
        width: QP_CARD_W,
        height: quick_panel_card_height(color_count),
    };
    crate::overlay::draw_card_chrome(&mut pixels, stride, card, QP_CARD_RADIUS, palette);
    pixels
}

#[derive(Debug)]
pub enum QuickPaletteError {
    Stage { stage: &'static str, code: u32 },
}

impl std::fmt::Display for QuickPaletteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            QuickPaletteError::Stage { stage, code } => {
                write!(f, "quick palette {stage} failed (error {code})")
            }
        }
    }
}

impl std::error::Error for QuickPaletteError {}

static ACTIVE_PANEL: AtomicIsize = AtomicIsize::new(0);

/// Whether the Quick Palette panel is currently open.
pub fn is_active() -> bool {
    ACTIVE_PANEL.load(Ordering::SeqCst) != 0
}

#[cfg(windows)]
const WM_APP_QP_MOVE: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 0x30;
#[cfg(windows)]
const WM_APP_QP_CLICK: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 0x31;
#[cfg(windows)]
const WM_APP_QP_CYCLE: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 0x32;
#[cfg(windows)]
const WM_APP_QP_KEY: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 0x33;
#[cfg(windows)]
const WM_APP_QP_CLOSE: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 0x34;
#[cfg(windows)]
const WM_APP_QP_RCLICK: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 0x35;

/// Asks the open Quick Palette panel to close itself (hotkey again, tray, or
/// another command taking over).
#[cfg(windows)]
pub fn request_close() {
    let active = ACTIVE_PANEL.load(Ordering::SeqCst);
    if active != 0 {
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                windows::Win32::Foundation::HWND(active as *mut core::ffi::c_void),
                WM_APP_QP_CLOSE,
                windows::Win32::Foundation::WPARAM(0),
                windows::Win32::Foundation::LPARAM(0),
            );
        }
    }
}

#[cfg(windows)]
pub use platform::open;

#[cfg(windows)]
mod platform {
    use super::*;
    use crate::clipboard;
    use crate::host::HostState;
    use crate::i18n::{QUICK_PALETTE_EMPTY, QUICK_PALETTE_HINT, tr};
    use crate::overlay::platform::{
        LayeredSurface, create_ui_font, cursor_position, draw_text, overlay_ex_style,
        work_area_for_point,
    };
    use crate::overlay::{
        DockState, HookTracker, OverlayError, OverlayStyle, cycle_active_palette,
        cycle_direction_for_wheel, draw_rounded_frame_bgra, draw_rounded_rect_bgra, mix_color,
        overlay_style, pack_point, unpack_point, wheel_delta_from_mouse_data,
    };
    use std::ffi::c_void;
    use std::time::Instant;
    use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::Graphics::Gdi::{
        DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_SINGLELINE, DT_VCENTER, DeleteObject, GdiFlush,
        HFONT, HGDIOBJ,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
        GetMessageW, GetSystemMetrics, GetWindowLongPtrW, HHOOK, HMENU, IDC_ARROW,
        KBDLLHOOKSTRUCT, KillTimer, LoadCursorW, MA_NOACTIVATE, MSG, MSLLHOOKSTRUCT,
        PostMessageW, PostQuitMessage, RegisterClassExW, SM_CXVIRTUALSCREEN,
        SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SW_SHOWNOACTIVATE, SetTimer,
        SetWindowLongPtrW, SetWindowsHookExW, ShowWindow, TranslateMessage,
        UnhookWindowsHookEx, WH_KEYBOARD_LL, WH_MOUSE_LL, WNDCLASSEXW, WS_POPUP, GWLP_USERDATA,
        WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_MOUSEWHEEL,
        WM_NCCREATE, WM_RBUTTONDOWN, WM_SYSKEYDOWN, WM_TIMER,
    };
    use windows::core::w;

    const QP_DOCK_TIMER_ID: usize = 1;
    const QP_TOAST_TIMER_ID: usize = 2;

    const _: () = {
        assert!(QP_DOCK_TIMER_ID != QP_TOAST_TIMER_ID);
    };

    fn stage(stage: &'static str, code: u32) -> QuickPaletteError {
        QuickPaletteError::Stage { stage, code }
    }

    struct QuickPanelSurface {
        surface: LayeredSurface,
        base: Vec<u8>,
        palette: OverlayPalette,
        lang: Lang,
        surface_size: (i32, i32),
        title_font: HFONT,
        toast_font: HFONT,
        hint_font: HFONT,
    }

    impl QuickPanelSurface {
        fn new(
            palette: OverlayPalette,
            lang: Lang,
            color_count: usize,
        ) -> Result<Self, OverlayError> {
            let (surface_w, surface_h) = quick_panel_surface_size(color_count);
            let surface = LayeredSurface::create(surface_w, surface_h)?;
            let base = build_quick_panel_base(surface_w, surface_h, color_count, palette);
            let title_font = create_ui_font(-12, 600);
            let toast_font = create_ui_font(-12, 600);
            let hint_font = create_ui_font(-12, 400);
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
            view: &QuickPaletteView,
            selection: Option<usize>,
            hover: &QuickPanelHover,
            toast: Option<&QuickToast>,
        ) {
            let count = view.colors.len().min(QP_MAX_SWATCHES);
            let (surface_w, surface_h) = self.surface_size;
            let stride = surface_w as usize * 4;
            let card_offset = (QP_SHADOW_MARGIN, QP_SHADOW_MARGIN);
            let palette = self.palette;
            self.surface.pixels().copy_from_slice(&self.base);
            {
                let pixels = self.surface.pixels();
                for (index, &tile_color) in view.colors.iter().enumerate().take(count) {
                    let Some(tile) = quick_panel_tile_rect(count, index) else {
                        break;
                    };
                    let rect = tile.offset(card_offset.0, card_offset.1);
                    let is_hovered = hover.hovered == Some(index);
                    let is_pressed = hover.pressed == Some(index);
                    let is_selected = selection == Some(index);
                    let fill = quick_panel_swatch_fill(tile_color, is_hovered, is_pressed);
                    draw_rounded_rect_bgra(pixels, stride, rect, QP_TILE_RADIUS, fill, 1.0);
                    let base_border = mix_color(
                        crate::look::contrast_text(tile_color),
                        palette.card_bg,
                        0.55,
                    );
                    draw_rounded_frame_bgra(
                        pixels,
                        stride,
                        rect,
                        QP_TILE_RADIUS,
                        1,
                        base_border,
                    );
                    if is_selected {
                        let (accent_ring, contrast_ring) =
                            quick_panel_selection_ring(palette.accent, tile_color);
                        let outer = rect.inflate(1);
                        draw_rounded_frame_bgra(
                            pixels,
                            stride,
                            outer,
                            QP_TILE_RADIUS + 1,
                            2,
                            accent_ring,
                        );
                        draw_rounded_frame_bgra(
                            pixels,
                            stride,
                            rect,
                            QP_TILE_RADIUS,
                            1,
                            contrast_ring,
                        );
                    }
                    if let Some((ring_color, ring_width)) =
                        quick_panel_swatch_ring(palette.accent, is_hovered, is_pressed)
                    {
                        draw_rounded_frame_bgra(
                            pixels,
                            stride,
                            rect,
                            QP_TILE_RADIUS,
                            ring_width,
                            ring_color,
                        );
                    }
                }
                if let Some(toast) = toast {
                    let pill =
                        quick_panel_status_rect(count).offset(card_offset.0, card_offset.1);
                    let background = if toast.is_error() {
                        palette.error
                    } else {
                        palette.accent
                    };
                    draw_rounded_rect_bgra(
                        pixels,
                        stride,
                        pill,
                        QP_STATUS_H / 2,
                        background,
                        1.0,
                    );
                }
            }

            let hdc = self.surface.hdc();
            let mut text_rects: Vec<(i32, i32, i32, i32)> = Vec::with_capacity(4);
            let hover_hex = quick_panel_hover_hex(view, hover.hovered);
            let title = quick_palette_title(self.lang, &view.name, hover_hex.as_deref());
            let title_rect = quick_panel_title_rect().offset(card_offset.0, card_offset.1);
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

            if count == 0 {
                let empty = quick_panel_empty_rect().offset(card_offset.0, card_offset.1);
                let empty_bounds = (empty.left, empty.top, empty.right(), empty.bottom());
                draw_text(
                    hdc,
                    self.hint_font,
                    tr(self.lang, QUICK_PALETTE_EMPTY),
                    empty_bounds,
                    palette.muted_text,
                    DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS,
                );
                text_rects.push(empty_bounds);
            }

            if let Some(toast) = toast {
                let pill = quick_panel_status_rect(count).offset(card_offset.0, card_offset.1);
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

            let hint = quick_panel_hint_rect(count).offset(card_offset.0, card_offset.1);
            let hint_bounds = (hint.left, hint.top, hint.right(), hint.bottom());
            draw_text(
                hdc,
                self.hint_font,
                tr(self.lang, QUICK_PALETTE_HINT),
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
            size: (i32, i32),
        ) -> Result<(), OverlayError> {
            self.surface.present(hwnd, position, size)
        }
    }

    impl Drop for QuickPanelSurface {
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

    struct QuickHookGuard {
        tracker: HookTracker,
    }

    impl QuickHookGuard {
        fn install(hinstance: HINSTANCE) -> Result<Self, QuickPaletteError> {
            let mouse = unsafe {
                SetWindowsHookExW(WH_MOUSE_LL, Some(panel_mouse_hook_proc), hinstance, 0)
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
                SetWindowsHookExW(WH_KEYBOARD_LL, Some(panel_keyboard_hook_proc), hinstance, 0)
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
                Err(error) => Err(stage("keyboard hook", error.code().0 as u32)),
            }
        }
    }

    impl Drop for QuickHookGuard {
        fn drop(&mut self) {
            for handle in self.tracker.drain() {
                unsafe {
                    let _ = UnhookWindowsHookEx(HHOOK(handle as *mut c_void));
                }
            }
        }
    }

    type RenderKey = (
        QuickPaletteView,
        Option<usize>,
        QuickPanelHover,
        Option<QuickToast>,
    );

    struct QuickPanelRuntime {
        host_state: *mut HostState,
        style: OverlayStyle,
        default_format: ColorFormat,
        view: QuickPaletteView,
        selection: Option<usize>,
        hover: QuickPanelHover,
        toast: Option<QuickToast>,
        surface: Option<QuickPanelSurface>,
        rendered: Option<RenderKey>,
        panel_hwnd: HWND,
        position: (i32, i32),
        visible: bool,
        work: Rect,
        side: DockSide,
        dock: DockState,
        dock_clock: Instant,
        dock_timer_active: bool,
        pending_point: (i32, i32),
        hooks: Option<QuickHookGuard>,
        done: bool,
    }

    impl QuickPanelRuntime {
        fn now_ms(&self) -> u64 {
            self.dock_clock
                .elapsed()
                .as_millis()
                .min(u64::MAX as u128) as u64
        }

        fn update_panel(&mut self) {
            let view = {
                let state = unsafe { &*self.host_state };
                quick_palette_view(&state.palettes)
            };
            let count = view.colors.len();
            if view != self.view {
                self.view = view.clone();
                self.selection = if count > 0 { Some(0) } else { None };
                self.hover.reset();
            } else if let Some(index) = self.selection
                && index >= count
            {
                self.selection = if count > 0 { Some(0) } else { None };
            }
            let position = quick_panel_surface_position(self.work, count, self.side);
            let expected_size = quick_panel_surface_size(count);
            let surface_stale = self
                .surface
                .as_ref()
                .map(|surface| surface.surface_size != expected_size)
                .unwrap_or(true);
            let render_key = (
                self.view.clone(),
                self.selection,
                self.hover,
                self.toast.clone(),
            );
            let key_changed = self.rendered.as_ref() != Some(&render_key);
            if surface_stale || self.surface.is_none() {
                match QuickPanelSurface::new(self.style.palette, self.style.lang, count) {
                    Ok(mut surface) => {
                        surface.render(
                            &self.view,
                            self.selection,
                            &self.hover,
                            self.toast.as_ref(),
                        );
                        if !self.panel_hwnd.0.is_null() {
                            if let Err(error) =
                                surface.present(self.panel_hwnd, position, expected_size)
                            {
                                eprintln!("mrpicker: quick palette present failed: {error}");
                            }
                            if !self.visible {
                                unsafe {
                                    let _ = ShowWindow(self.panel_hwnd, SW_SHOWNOACTIVATE);
                                }
                                self.visible = true;
                            }
                        }
                        self.surface = Some(surface);
                    }
                    Err(error) => eprintln!("mrpicker: quick palette surface failed: {error}"),
                }
            } else if (key_changed || position != self.position)
                && let Some(surface) = self.surface.as_mut()
            {
                if key_changed {
                    surface.render(
                        &self.view,
                        self.selection,
                        &self.hover,
                        self.toast.as_ref(),
                    );
                }
                if !self.panel_hwnd.0.is_null() {
                    if let Err(error) = surface.present(self.panel_hwnd, position, expected_size)
                    {
                        eprintln!("mrpicker: quick palette present failed: {error}");
                    }
                    if !self.visible {
                        unsafe {
                            let _ = ShowWindow(self.panel_hwnd, SW_SHOWNOACTIVATE);
                        }
                        self.visible = true;
                    }
                }
            }
            self.position = position;
            self.rendered = Some(render_key);
        }

        fn update_hover(&mut self, point: (i32, i32)) -> bool {
            let count = self.view.colors.len();
            self.hover.update_hover(point, self.position, count)
        }

        fn apply_dock_timer_action(&mut self, action: DockTimerAction) {
            match action {
                DockTimerAction::Leave => {}
                DockTimerAction::Arm(ms) => {
                    if self.panel_hwnd.0.is_null() {
                        return;
                    }
                    let timer =
                        unsafe { SetTimer(self.panel_hwnd, QP_DOCK_TIMER_ID, ms, None) };
                    self.dock_timer_active = timer != 0;
                }
                DockTimerAction::Disarm => {
                    if !self.panel_hwnd.0.is_null() {
                        unsafe {
                            let _ = KillTimer(self.panel_hwnd, QP_DOCK_TIMER_ID);
                        }
                    }
                    self.dock_timer_active = false;
                }
            }
        }

        fn evaluate_dock(&mut self, point: (i32, i32)) {
            let count = self.view.colors.len();
            let sticky = quick_panel_sticky_rect(self.work, count, self.side);
            let now = self.now_ms();
            if self.dock.update(point, self.work, Some(sticky), now) {
                self.flip_dock();
                return;
            }
            let action = dock_timer_action(
                self.dock_timer_active,
                self.dock.pending_remaining_ms(now),
            );
            self.apply_dock_timer_action(action);
        }

        fn flip_dock(&mut self) {
            self.apply_dock_timer_action(DockTimerAction::Disarm);
            self.dock.reset_dwell();
            self.side = self.dock.side;
            self.hover.reset();
            self.update_panel();
        }

        fn on_move(&mut self, point: (i32, i32)) {
            let fallback = virtual_screen_bounds();
            let work = work_area_for_point(point, fallback);
            if work != self.work {
                self.work = work;
                self.dock.reset_dwell();
                self.apply_dock_timer_action(DockTimerAction::Disarm);
                self.hover.reset();
                self.update_panel();
            }
            let hover_changed = self.update_hover(point);
            self.pending_point = point;
            if hover_changed {
                self.update_panel();
            }
            self.evaluate_dock(point);
        }

        fn arm_toast_timer(&mut self) {
            if self.panel_hwnd.0.is_null() {
                return;
            }
            unsafe {
                let _ = KillTimer(self.panel_hwnd, QP_TOAST_TIMER_ID);
                let _ = SetTimer(
                    self.panel_hwnd,
                    QP_TOAST_TIMER_ID,
                    QP_TOAST_MS,
                    None,
                );
            }
        }

        fn stop_toast_timer(&mut self) {
            if !self.panel_hwnd.0.is_null() {
                unsafe {
                    let _ = KillTimer(self.panel_hwnd, QP_TOAST_TIMER_ID);
                }
            }
        }

        fn copy_color(&mut self, color: Rgb) {
            let label = format_color(color, self.default_format);
            let copied = match clipboard::write_text(&label) {
                Ok(()) => true,
                Err(error) => {
                    eprintln!("mrpicker: clipboard copy failed: {error}");
                    false
                }
            };
            let lang = self.style.lang;
            if copied {
                let state = unsafe { &mut *self.host_state };
                state.history.record(color);
                if let Err(error) = crate::history::save(&state.history) {
                    eprintln!("mrpicker: could not save history: {error}");
                }
                crate::settings_window::refresh_history_if_open(state);
            }
            self.toast = Some(quick_palette_copy_toast(
                lang,
                copied,
                color,
                self.default_format,
            ));
            self.arm_toast_timer();
            self.update_panel();
        }

        fn copy_swatch(&mut self, index: usize) {
            let Some(color) = self.view.colors.get(index).copied() else {
                return;
            };
            self.copy_color(color);
        }

        fn on_click(&mut self, point: (i32, i32)) {
            let count = self.view.colors.len();
            match quick_panel_hit_test(point, self.position, count) {
                QuickPanelHit::Swatch(index) => {
                    self.hover.on_click_swatch(index);
                    self.selection = Some(index);
                    self.update_panel();
                    self.copy_swatch(index);
                    if self.hover.clear_pressed() {
                        self.update_panel();
                    }
                }
                QuickPanelHit::Empty => {}
                QuickPanelHit::Outside => {
                    self.done = true;
                }
            }
        }

        fn on_rclick(&mut self, point: (i32, i32)) {
            let count = self.view.colors.len();
            if quick_panel_hit_test(point, self.position, count) == QuickPanelHit::Outside {
                self.done = true;
            }
        }

        fn on_key(&mut self, vk: u32, shift: bool) {
            let Some(action) = map_quick_panel_key(vk, shift) else {
                return;
            };
            match action {
                QuickPanelKey::Close => self.done = true,
                QuickPanelKey::MoveSelection(movement) => {
                    let count = self.view.colors.len();
                    let next = move_selection(self.selection, movement, count);
                    if next != self.selection {
                        self.selection = next;
                        self.update_panel();
                    }
                }
                QuickPanelKey::CopySelected => {
                    if let Some(index) = self.selection {
                        self.copy_swatch(index);
                    }
                }
                QuickPanelKey::CopyIndex(index) => {
                    if index < self.view.colors.len() {
                        self.hover.reset();
                        self.selection = Some(index);
                        self.copy_swatch(index);
                    }
                }
                QuickPanelKey::CyclePalette(direction) => self.cycle_palette(direction),
            }
        }

        fn cycle_palette(&mut self, direction: i8) {
            let changed = {
                let state = unsafe { &mut *self.host_state };
                let changed =
                    cycle_active_palette(&mut state.palettes, direction, |store| {
                        store.save_to_env()
                    });
                if changed {
                    crate::settings_window::refresh_history_if_open(state);
                }
                changed
            };
            if !changed {
                return;
            }
            self.hover.reset();
            self.update_panel();
        }

        fn shutdown(&mut self) {
            self.apply_dock_timer_action(DockTimerAction::Disarm);
            self.stop_toast_timer();
            self.hooks.take();
            ACTIVE_PANEL.store(0, Ordering::SeqCst);
            self.surface = None;
            self.rendered = None;
            if !self.panel_hwnd.0.is_null() {
                unsafe {
                    let _ = DestroyWindow(self.panel_hwnd);
                }
                self.panel_hwnd = HWND::default();
            }
        }
    }

    unsafe fn runtime_from(hwnd: HWND) -> *mut QuickPanelRuntime {
        unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut QuickPanelRuntime }
    }

    unsafe extern "system" fn quick_panel_wndproc(
        hwnd: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if message == WM_NCCREATE {
            let create =
                lparam.0 as *const windows::Win32::UI::WindowsAndMessaging::CREATESTRUCTW;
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
                x if x == WM_APP_QP_MOVE => {
                    PENDING_MOVE_POSTED.store(false, Ordering::SeqCst);
                    let point = unpack_point(PENDING_MOVE_POINT.load(Ordering::SeqCst));
                    runtime.on_move(point);
                    return LRESULT(0);
                }
                x if x == WM_APP_QP_CLICK => {
                    let point = unpack_point(CLICK_POINT.load(Ordering::SeqCst));
                    runtime.on_click(point);
                    return LRESULT(0);
                }
                x if x == WM_APP_QP_RCLICK => {
                    let point = unpack_point(CLICK_POINT.load(Ordering::SeqCst));
                    runtime.on_rclick(point);
                    return LRESULT(0);
                }
                x if x == WM_APP_QP_CYCLE => {
                    let direction = if wparam.0 == 0 { -1 } else { 1 };
                    runtime.cycle_palette(direction);
                    return LRESULT(0);
                }
                x if x == WM_APP_QP_KEY => {
                    runtime.on_key(wparam.0 as u32, lparam.0 != 0);
                    return LRESULT(0);
                }
                x if x == WM_APP_QP_CLOSE => {
                    runtime.done = true;
                    return LRESULT(0);
                }
                WM_TIMER if wparam.0 == QP_DOCK_TIMER_ID => {
                    runtime.apply_dock_timer_action(dock_timer_on_fire());
                    let point = runtime.pending_point;
                    runtime.evaluate_dock(point);
                    return LRESULT(0);
                }
                WM_TIMER if wparam.0 == QP_TOAST_TIMER_ID => {
                    runtime.stop_toast_timer();
                    if runtime.toast.take().is_some() {
                        runtime.update_panel();
                    }
                    return LRESULT(0);
                }
                _ => {}
            }
        }
        unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
    }

    static PENDING_MOVE_POINT: std::sync::atomic::AtomicI64 =
        std::sync::atomic::AtomicI64::new(0);
    static PENDING_MOVE_POSTED: std::sync::atomic::AtomicBool =
        std::sync::atomic::AtomicBool::new(false);
    static CLICK_POINT: std::sync::atomic::AtomicI64 =
        std::sync::atomic::AtomicI64::new(0);

    unsafe extern "system" fn panel_mouse_hook_proc(
        code: i32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if code >= 0 && lparam.0 != 0 {
            let message = wparam.0 as u32;
            let active = ACTIVE_PANEL.load(Ordering::SeqCst);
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
                        PENDING_MOVE_POINT
                            .store(pack_point((info.pt.x, info.pt.y)), Ordering::SeqCst);
                        if !PENDING_MOVE_POSTED.swap(true, Ordering::SeqCst) {
                            unsafe {
                                let _ = PostMessageW(
                                    target,
                                    WM_APP_QP_MOVE,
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
                                    WM_APP_QP_CYCLE,
                                    WPARAM(encoded),
                                    LPARAM(0),
                                );
                            }
                            return LRESULT(1);
                        }
                    }
                    WM_LBUTTONDOWN => {
                        CLICK_POINT.store(pack_point((info.pt.x, info.pt.y)), Ordering::SeqCst);
                        unsafe {
                            let _ = PostMessageW(target, WM_APP_QP_CLICK, WPARAM(0), LPARAM(0));
                        }
                        return LRESULT(1);
                    }
                    WM_RBUTTONDOWN => {
                        CLICK_POINT.store(pack_point((info.pt.x, info.pt.y)), Ordering::SeqCst);
                        unsafe {
                            let _ = PostMessageW(target, WM_APP_QP_RCLICK, WPARAM(0), LPARAM(0));
                        }
                        return LRESULT(1);
                    }
                    _ => {}
                }
            }
        }
        unsafe { CallNextHookEx(HHOOK(std::ptr::null_mut()), code, wparam, lparam) }
    }

    unsafe extern "system" fn panel_keyboard_hook_proc(
        code: i32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if code >= 0 && lparam.0 != 0 {
            let message = wparam.0 as u32;
            if message == WM_KEYDOWN || message == WM_SYSKEYDOWN {
                let info = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
                let active = ACTIVE_PANEL.load(Ordering::SeqCst);
                if active != 0 {
                    let down = |vk: i32| unsafe {
                        (GetAsyncKeyState(vk) as u16 & 0x8000) != 0
                    };
                    let shift = down(VK_SHIFT.0 as i32);
                    let ctrl = down(VK_CONTROL.0 as i32);
                    let alt = down(VK_MENU.0 as i32);
                    let win = down(VK_LWIN.0 as i32) || down(VK_RWIN.0 as i32);
                    if map_quick_panel_key_with_modifiers(info.vkCode, shift, ctrl, alt, win)
                        .is_some()
                    {
                        let target = HWND(active as *mut c_void);
                        unsafe {
                            let _ = PostMessageW(
                                target,
                                WM_APP_QP_KEY,
                                WPARAM(info.vkCode as usize),
                                LPARAM(if shift { 1 } else { 0 }),
                            );
                        }
                        return LRESULT(1);
                    }
                }
            }
        }
        unsafe { CallNextHookEx(HHOOK(std::ptr::null_mut()), code, wparam, lparam) }
    }

    fn register_quick_panel_class(hinstance: HINSTANCE) {
        let cursor =
            unsafe { LoadCursorW(HINSTANCE::default(), IDC_ARROW) }.unwrap_or_default();
        let class = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(quick_panel_wndproc),
            hInstance: hinstance,
            hCursor: cursor,
            lpszClassName: w!("MrPickerQuickPalette"),
            ..Default::default()
        };
        unsafe {
            let _ = RegisterClassExW(&class);
        }
    }

    fn virtual_screen_bounds() -> Rect {
        let x = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
        let y = unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) };
        let width = unsafe { GetSystemMetrics(SM_CXVIRTUALSCREEN) };
        let height = unsafe { GetSystemMetrics(SM_CYVIRTUALSCREEN) };
        Rect::new(x, y, width, height).unwrap_or(Rect {
            left: 0,
            top: 0,
            width: 1920,
            height: 1080,
        })
    }

    fn run_message_loop(runtime_ptr: *mut QuickPanelRuntime) {
        loop {
            if unsafe { (*runtime_ptr).done } {
                break;
            }
            let mut message = MSG::default();
            let result = unsafe { GetMessageW(&mut message, HWND::default(), 0, 0) };
            if result.0 == 0 {
                // Propagate a pending quit to the host loop.
                unsafe {
                    PostQuitMessage(0);
                    (*runtime_ptr).done = true;
                }
                break;
            }
            if result.0 < 0 {
                unsafe {
                    (*runtime_ptr).done = true;
                }
                break;
            }
            unsafe {
                let _ = TranslateMessage(&message);
                let _ = DispatchMessageW(&message);
            }
        }
    }

    /// Opens the Quick Palette panel against the resident `HostState` and
    /// blocks in a nested message loop until the panel closes. Historic
    /// history entries, palette switches and target changes are written to the
    /// resident state (and persisted) as they happen.
    pub fn open(host_state: *mut HostState) -> Result<(), QuickPaletteError> {
        if host_state.is_null() {
            return Ok(());
        }
        let (style, default_format) = {
            let state = unsafe { &*host_state };
            let lang = state.lang;
            (
                overlay_style(state.look.accent.as_deref(), lang),
                state.config.default_format,
            )
        };
        let initial_view = {
            let state = unsafe { &*host_state };
            quick_palette_view(&state.palettes)
        };
        let initial_cursor = cursor_position().map_err(|_| stage("cursor", 0))?;
        let fallback = virtual_screen_bounds();
        let work = work_area_for_point(initial_cursor, fallback);
        let count = initial_view.colors.len();
        let selection = if count > 0 { Some(0) } else { None };
        let side = DockSide::Bottom;
        let position = quick_panel_surface_position(work, count, side);
        let (surface_w, surface_h) = quick_panel_surface_size(count);
        let hinstance: HINSTANCE = unsafe { GetModuleHandleW(None) }
            .map_err(|error| stage("module handle", error.code().0 as u32))?
            .into();
        register_quick_panel_class(hinstance);

        let runtime = Box::new(QuickPanelRuntime {
            host_state,
            style,
            default_format,
            view: initial_view,
            selection,
            hover: QuickPanelHover::default(),
            toast: None,
            surface: None,
            rendered: None,
            panel_hwnd: HWND::default(),
            position,
            visible: false,
            work,
            side,
            dock: DockState::default(),
            dock_clock: Instant::now(),
            dock_timer_active: false,
            pending_point: initial_cursor,
            hooks: None,
            done: false,
        });
        let runtime_ptr = Box::into_raw(runtime);

        let result = (|| -> Result<(), QuickPaletteError> {
            let runtime = unsafe { &mut *runtime_ptr };
            let params = runtime_ptr as *const c_void;
            let hwnd = unsafe {
                CreateWindowExW(
                    overlay_ex_style(),
                    w!("MrPickerQuickPalette"),
                    w!("mrpicker quick palette"),
                    WS_POPUP,
                    position.0,
                    position.1,
                    surface_w,
                    surface_h,
                    HWND::default(),
                    HMENU::default(),
                    hinstance,
                    Some(params),
                )
            }
            .map_err(|error| stage("create window", error.code().0 as u32))?;
            runtime.panel_hwnd = hwnd;
            ACTIVE_PANEL.store(hwnd.0 as isize, Ordering::SeqCst);
            let hooks = QuickHookGuard::install(hinstance)?;
            runtime.hooks = Some(hooks);
            runtime.update_panel();
            runtime.evaluate_dock(initial_cursor);
            run_message_loop(runtime_ptr);
            Ok(())
        })();

        let runtime = unsafe { &mut *runtime_ptr };
        runtime.shutdown();
        unsafe {
            drop(Box::from_raw(runtime_ptr));
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::overlay::DockState;
    use crate::palettes::{Palette, PaletteStore};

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

    fn full_colors(count: usize) -> Vec<String> {
        (0..count)
            .map(|index| format!("#{:02x}{:02x}{:02x}", index, index, index))
            .collect()
    }

    #[test]
    fn quick_palette_view_reads_target_palette_up_to_64_colors() {
        let mut store = PaletteStore::defaults();
        let empty = quick_palette_view(&store);
        assert_eq!(empty.name, "Default");
        assert!(empty.colors.is_empty());
        assert!(empty.can_cycle);

        store.set_active("p2").unwrap();
        let material = quick_palette_view(&store);
        assert_eq!(material.name, "Material");
        assert_eq!(material.colors.len(), 12);
        assert_eq!(material.colors[0], Rgb::new(0xf4, 0x43, 0x36));
        assert!(material.can_cycle);

        let many = PaletteStore {
            palettes: vec![Palette {
                id: "p1".to_string(),
                name: "Big".to_string(),
                colors: full_colors(64),
            }],
            active: Some("p1".to_string()),
        };
        let view = quick_palette_view(&many);
        assert_eq!(view.colors.len(), 64);
        assert!(!view.can_cycle, "single palette cannot cycle");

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
        let view = quick_palette_view(&with_invalid);
        assert_eq!(
            view.colors,
            vec![Rgb::new(255, 0, 0), Rgb::new(0, 255, 0)]
        );

        let missing_active = PaletteStore {
            palettes: vec![Palette {
                id: "p1".to_string(),
                name: "Hidden".to_string(),
                colors: Vec::new(),
            }],
            active: None,
        };
        let view = quick_palette_view(&missing_active);
        assert_eq!(view.name, "");
        assert!(view.colors.is_empty());
        assert!(!view.can_cycle);
    }

    #[test]
    fn layout_uses_8_column_grid_with_24px_targets_and_caps_at_64() {
        assert_eq!(QP_COLUMNS, 8);
        assert_eq!(QP_MAX_SWATCHES, 64);
        assert!((24..=26).contains(&QP_TILE_PX));
        assert_eq!(quick_panel_rows(0), 0);
        assert_eq!(quick_panel_rows(1), 1);
        assert_eq!(quick_panel_rows(8), 1);
        assert_eq!(quick_panel_rows(9), 2);
        assert_eq!(quick_panel_rows(12), 2);
        assert_eq!(quick_panel_rows(64), 8);
        assert_eq!(quick_panel_rows(100), 8, "never more than 8 rows");

        let first = quick_panel_tile_rect(12, 0).unwrap();
        assert_eq!((first.left, first.top), (QP_PAD_X, QP_GRID_TOP));
        assert_eq!((first.width, first.height), (QP_TILE_PX, QP_TILE_PX));
        assert!(first.width >= 24 && first.height >= 24);
        let eighth = quick_panel_tile_rect(12, 7).unwrap();
        assert_eq!(eighth.top, first.top);
        assert_eq!(
            eighth.left,
            first.left + 7 * QP_TILE_PITCH
        );
        assert!(eighth.right() <= QP_CARD_W - QP_PAD_X);
        let row2 = quick_panel_tile_rect(12, 8).unwrap();
        assert_eq!(row2.left, first.left);
        assert_eq!(row2.top, first.top + QP_TILE_PITCH);
        let last12 = quick_panel_tile_rect(12, 11).unwrap();
        assert_eq!(last12.left, first.left + 3 * QP_TILE_PITCH);
        assert!(last12.bottom() < quick_panel_card_height(12));
        assert!(quick_panel_tile_rect(12, 12).is_none());
        assert!(quick_panel_tile_rect(0, 0).is_none());

        let last64 = quick_panel_tile_rect(64, 63).unwrap();
        assert_eq!(last64.left, first.left + 7 * QP_TILE_PITCH);
        assert_eq!(last64.top, first.top + 7 * QP_TILE_PITCH);
        assert!(last64.right() <= QP_CARD_W - QP_PAD_X);
        assert!(last64.bottom() <= quick_panel_card_height(64) - QP_PAD_BOTTOM);
        assert!(quick_panel_tile_rect(64, 64).is_none());

        let (surface_w, surface_h) = quick_panel_surface_size(64);
        assert_eq!(surface_w, QP_CARD_W + QP_SHADOW_MARGIN * 2);
        assert_eq!(
            surface_h,
            quick_panel_card_height(64) + QP_SHADOW_MARGIN * 2
        );
        assert!(surface_h < 400, "panel stays compact for 64 colours");
        assert!(quick_panel_card_height(0) < quick_panel_card_height(64));
    }

    #[test]
    fn empty_state_layout_is_readable_and_text_rects_stay_inside_card() {
        for count in [0usize, 1, 12, 64] {
            let card_h = quick_panel_card_height(count);
            let title = quick_panel_title_rect();
            let status = quick_panel_status_rect(count);
            let hint = quick_panel_hint_rect(count);
            assert_eq!(title.left, QP_PAD_X);
            assert_eq!(title.right(), QP_CARD_W - QP_PAD_X);
            assert!(status.top >= title.bottom());
            assert!(status.bottom() < hint.top);
            assert!(hint.bottom() <= card_h - QP_PAD_BOTTOM + 1);
            assert!(hint.left >= QP_PAD_X);
            assert!(hint.right() <= QP_CARD_W - QP_PAD_X);
            assert!(status.width >= 200);
            assert!(status.height >= 16);
            assert!(hint.height >= 12);
        }
        let empty = quick_panel_empty_rect();
        assert_eq!(empty.top, QP_GRID_TOP);
        assert_eq!(empty.height, QP_EMPTY_H);
        assert_eq!(
            quick_panel_grid_height(0),
            QP_EMPTY_H,
            "empty state occupies the grid area"
        );
    }

    #[test]
    fn panel_positions_center_on_work_area_top_and_bottom_within_bounds() {
        for work in [
            Rect::new(0, 0, 1920, 1040).unwrap(),
            Rect::new(1920, 0, 2560, 1400).unwrap(),
            Rect::new(-1920, -200, 1920, 1040).unwrap(),
        ] {
            for count in [0usize, 12, 64] {
                for side in [DockSide::Bottom, DockSide::Top] {
                    let pos = quick_panel_surface_position(work, count, side);
                    let card = quick_panel_card_screen_rect(pos, count);
                    assert_eq!(
                        card.left + card.width / 2,
                        work.left + work.width / 2,
                        "work={work:?} count={count} side={side:?}"
                    );
                    let (surface_w, surface_h) = quick_panel_surface_size(count);
                    assert!(pos.0 >= work.left);
                    assert!(pos.0 + surface_w <= work.right());
                    assert!(pos.1 >= work.top);
                    assert!(pos.1 + surface_h <= work.bottom());
                    match side {
                        DockSide::Bottom => {
                            assert_eq!(card.bottom(), work.bottom() - QP_DOCK_GAP);
                        }
                        DockSide::Top => {
                            assert_eq!(card.top, work.top + QP_DOCK_GAP);
                        }
                    }
                }
                let bottom = quick_panel_surface_position(work, count, DockSide::Bottom);
                let top = quick_panel_surface_position(work, count, DockSide::Top);
                let bottom_card = quick_panel_card_screen_rect(bottom, count);
                let top_card = quick_panel_card_screen_rect(top, count);
                assert!(top_card.bottom() < bottom_card.top);
            }
        }
    }

    #[test]
    fn panel_hit_testing_resolves_swatches_empty_and_outside() {
        let work = Rect::new(0, 0, 1920, 1040).unwrap();
        let count = 12;
        let pos = quick_panel_surface_position(work, count, DockSide::Bottom);
        let card = quick_panel_card_screen_rect(pos, count);

        let tile5 = quick_panel_tile_screen_rect(pos, count, 5).unwrap();
        let point5 = (
            tile5.left + tile5.width / 2,
            tile5.top + tile5.height / 2,
        );
        assert_eq!(
            quick_panel_hit_test(point5, pos, count),
            QuickPanelHit::Swatch(5)
        );
        assert_eq!(quick_panel_swatch_at(point5, pos, count), Some(5));

        let tile8 = quick_panel_tile_screen_rect(pos, count, 8).unwrap();
        assert_eq!(
            quick_panel_swatch_at((tile8.left + 1, tile8.top + 1), pos, count),
            Some(8)
        );

        let gap = (tile5.right() + 1, tile5.top + 2);
        assert_eq!(
            quick_panel_hit_test(gap, pos, count),
            QuickPanelHit::Empty
        );
        let title_area = (card.left + 4, card.top + 4);
        assert_eq!(
            quick_panel_hit_test(title_area, pos, count),
            QuickPanelHit::Empty
        );
        assert_eq!(
            quick_panel_hit_test((card.left - 2, card.top - 2), pos, count),
            QuickPanelHit::Outside
        );

        let last = quick_panel_tile_screen_rect(pos, count, 11).unwrap();
        let beyond = (last.left + 2, last.top + 2);
        assert_eq!(quick_panel_swatch_at(beyond, pos, 4), None);
        assert_eq!(
            quick_panel_hit_test(beyond, pos, 4),
            QuickPanelHit::Empty,
            "a former swatch slot inside the smaller card is panel chrome"
        );
        assert_eq!(
            quick_panel_hit_test((card.right() + 5, card.top), pos, 4),
            QuickPanelHit::Outside
        );

        // Empty palette: no swatches act, card area stays Empty.
        let empty_pos = quick_panel_surface_position(work, 0, DockSide::Bottom);
        let empty_card = quick_panel_card_screen_rect(empty_pos, 0);
        assert_eq!(
            quick_panel_hit_test(
                (empty_card.left + 4, empty_card.top + 4),
                empty_pos,
                0
            ),
            QuickPanelHit::Empty
        );
        assert!(quick_panel_swatch_at(point5, pos, 0).is_none());
    }

    #[test]
    fn sticky_rect_inflates_card_and_stays_over_panel_for_docking_guard() {
        let work = Rect::new(0, 0, 1920, 1040).unwrap();
        let count = 24;
        for side in [DockSide::Bottom, DockSide::Top] {
            let pos = quick_panel_surface_position(work, count, side);
            let card = quick_panel_card_screen_rect(pos, count);
            let sticky = quick_panel_sticky_rect(work, count, side);
            assert_eq!(sticky.left, card.left - QP_STICKY_INFLATE);
            assert_eq!(sticky.top, card.top - QP_STICKY_INFLATE);
            assert_eq!(sticky.width, card.width + QP_STICKY_INFLATE * 2);
            assert_eq!(sticky.height, card.height + QP_STICKY_INFLATE * 2);
            assert!(sticky.contains(card.left, card.top));
            let inside = (card.left + card.width / 2, card.top + card.height / 2);
            let mut dock = DockState::default();
            for now in [0u64, 100, 500, 2_000] {
                assert!(!dock.update(inside, work, Some(sticky), now));
                assert!(dock.candidate.is_none());
            }
        }
    }

    #[test]
    fn key_mapping_covers_digits_arrows_enter_space_tab_wheel_and_esc() {
        for digit in 1..=9u32 {
            assert_eq!(
                map_quick_panel_key(0x30 + digit, false),
                Some(QuickPanelKey::CopyIndex(digit as usize - 1))
            );
            assert_eq!(
                map_quick_panel_key(0x60 + digit, false),
                Some(QuickPanelKey::CopyIndex(digit as usize - 1))
            );
        }
        assert_eq!(
            map_quick_panel_key(0x30, false),
            Some(QuickPanelKey::CopyIndex(9))
        );
        assert_eq!(
            map_quick_panel_key(0x60, false),
            Some(QuickPanelKey::CopyIndex(9))
        );

        assert_eq!(
            map_quick_panel_key(0x25, false),
            Some(QuickPanelKey::MoveSelection(SelectionMove::Left))
        );
        assert_eq!(
            map_quick_panel_key(0x26, false),
            Some(QuickPanelKey::MoveSelection(SelectionMove::Up))
        );
        assert_eq!(
            map_quick_panel_key(0x27, false),
            Some(QuickPanelKey::MoveSelection(SelectionMove::Right))
        );
        assert_eq!(
            map_quick_panel_key(0x28, false),
            Some(QuickPanelKey::MoveSelection(SelectionMove::Down))
        );
        assert_eq!(map_quick_panel_key(0x0D, false), Some(QuickPanelKey::CopySelected));
        assert_eq!(map_quick_panel_key(0x20, false), Some(QuickPanelKey::CopySelected));
        assert_eq!(
            map_quick_panel_key(0x09, false),
            Some(QuickPanelKey::CyclePalette(1))
        );
        assert_eq!(
            map_quick_panel_key(0x09, true),
            Some(QuickPanelKey::CyclePalette(-1))
        );
        assert_eq!(map_quick_panel_key(0x1B, false), Some(QuickPanelKey::Close));
        assert_eq!(map_quick_panel_key(0x1B, true), Some(QuickPanelKey::Close));

        for other in [0x41u32, 0x50, 0xBD, 0x70] {
            assert_eq!(map_quick_panel_key(other, false), None);
        }
        // Modifier-aware matching never consumes modified keys: the configured
        // palette hotkey and OS shortcuts must reach their normal targets.
        assert_eq!(
            map_quick_panel_key_with_modifiers(0x39, true, true, false, false),
            None,
            "Ctrl+Shift+9 is left for the palette hotkey toggle"
        );
        assert_eq!(
            map_quick_panel_key_with_modifiers(0x09, false, false, true, false),
            None,
            "Alt+Tab is never swallowed"
        );
        assert_eq!(
            map_quick_panel_key_with_modifiers(0x25, false, false, false, true),
            None,
            "Win+arrow is never swallowed"
        );
        assert_eq!(
            map_quick_panel_key_with_modifiers(0x31, false, true, false, false),
            None,
            "Ctrl+1 is not copy swatch"
        );
        assert_eq!(
            map_quick_panel_key_with_modifiers(0x31, true, false, false, false),
            None,
            "Shift+1 is not copy swatch"
        );
        assert_eq!(
            map_quick_panel_key_with_modifiers(0x0D, true, false, false, false),
            None
        );
        assert_eq!(
            map_quick_panel_key_with_modifiers(0x25, true, false, false, false),
            None
        );
        assert_eq!(
            map_quick_panel_key_with_modifiers(0x39, false, false, false, false),
            Some(QuickPanelKey::CopyIndex(8))
        );
        assert_eq!(
            crate::overlay::cycle_direction_for_wheel(120),
            Some(-1),
            "wheel up goes to the previous palette"
        );
        assert_eq!(crate::overlay::cycle_direction_for_wheel(-120), Some(1));
    }

    #[test]
    fn selection_moves_in_8_column_grid_with_row_wrap_and_clamping() {
        assert_eq!(move_selection(None, SelectionMove::Right, 0), None);
        assert_eq!(move_selection(Some(0), SelectionMove::Left, 0), None);
        assert_eq!(move_selection(None, SelectionMove::Right, 12), Some(0));
        assert_eq!(move_selection(None, SelectionMove::Left, 12), Some(0));
        assert_eq!(move_selection(Some(99), SelectionMove::Left, 12), Some(0));

        assert_eq!(move_selection(Some(0), SelectionMove::Right, 12), Some(1));
        assert_eq!(move_selection(Some(7), SelectionMove::Right, 12), Some(8));
        assert_eq!(
            move_selection(Some(11), SelectionMove::Right, 12),
            Some(0),
            "right wraps from the last swatch"
        );
        assert_eq!(
            move_selection(Some(0), SelectionMove::Left, 12),
            Some(11),
            "left wraps from the first swatch"
        );
        assert_eq!(move_selection(Some(8), SelectionMove::Left, 12), Some(7));

        assert_eq!(move_selection(Some(0), SelectionMove::Down, 12), Some(8));
        assert_eq!(
            move_selection(Some(8), SelectionMove::Down, 12),
            Some(8),
            "down clamps when the next row has no swatch in this column"
        );
        assert_eq!(move_selection(Some(3), SelectionMove::Down, 12), Some(11));
        assert_eq!(move_selection(Some(11), SelectionMove::Down, 12), Some(11));
        assert_eq!(move_selection(Some(8), SelectionMove::Up, 12), Some(0));
        assert_eq!(
            move_selection(Some(0), SelectionMove::Up, 12),
            Some(0),
            "up clamps at the first row"
        );
        assert_eq!(move_selection(Some(63), SelectionMove::Right, 64), Some(0));
        assert_eq!(move_selection(Some(63), SelectionMove::Up, 64), Some(55));
    }

    #[test]
    fn hover_selection_and_pressed_state_clear_on_leave_click_and_switch() {
        let work = Rect::new(0, 0, 1920, 1040).unwrap();
        let count = 12;
        let pos = quick_panel_surface_position(work, count, DockSide::Bottom);
        let tile0 = quick_panel_tile_screen_rect(pos, count, 0).unwrap();
        let tile9 = quick_panel_tile_screen_rect(pos, count, 9).unwrap();
        let p0 = (tile0.left + 4, tile0.top + 4);
        let p9 = (tile9.left + 4, tile9.top + 4);

        let mut hover = QuickPanelHover::default();
        assert!(hover.update_hover(p0, pos, count));
        assert_eq!(hover.hovered, Some(0));
        assert!(!hover.update_hover(p0, pos, count));
        assert!(hover.update_hover(p9, pos, count));
        assert_eq!(hover.hovered, Some(9));

        assert!(hover.on_click_swatch(9));
        assert_eq!(hover.hovered, None, "click clears hover");
        assert_eq!(hover.pressed, Some(9));
        assert!(hover.update_hover(p9, pos, count));
        assert_eq!(hover.pressed, Some(9), "still over the pressed swatch");
        assert!(hover.update_hover(p0, pos, count));
        assert_eq!(hover.pressed, None, "leaving clears pressed");
        assert_eq!(hover.hovered, Some(0));
        assert!(hover.on_pointer_leave());
        assert_eq!(hover, QuickPanelHover::default());
        assert!(!hover.clear_hover());
        assert!(!hover.clear_pressed());

        assert!(hover.on_click_swatch(3));
        assert!(hover.clear_pressed(), "pressed clears after click");
        assert_eq!(hover.pressed, None);
        assert!(hover.update_hover(p0, pos, count));
        assert!(hover.reset(), "palette switch resets hover and pressed");
        assert_eq!(hover, QuickPanelHover::default());

        let view = QuickPaletteView {
            name: "Test".to_string(),
            colors: (0..12).map(|i| Rgb::new(i, i, i)).collect(),
            can_cycle: true,
        };
        assert_eq!(
            quick_panel_hover_hex(&view, Some(0)).as_deref(),
            Some("#000000")
        );
        assert_eq!(
            quick_panel_hover_hex(&view, Some(11)).as_deref(),
            Some("#0b0b0b")
        );
        assert_eq!(quick_panel_hover_hex(&view, None), None);
        assert_eq!(quick_panel_hover_hex(&view, Some(99)), None);
    }

    #[test]
    fn selection_and_hover_swatch_feedback_are_distinct() {
        let color = Rgb::new(0x4c, 0xaf, 0x50);
        let accent = Rgb::new(76, 194, 255);
        assert_eq!(quick_panel_swatch_fill(color, false, false), color);
        let hovered = quick_panel_swatch_fill(color, true, false);
        let pressed = quick_panel_swatch_fill(color, false, true);
        assert_ne!(hovered, color);
        assert_ne!(pressed, hovered);
        assert_eq!(quick_panel_swatch_ring(accent, false, false), None);
        assert_eq!(
            quick_panel_swatch_ring(accent, true, false),
            Some((accent, 2))
        );
        assert_eq!(
            quick_panel_swatch_ring(accent, false, true),
            Some((accent, 3))
        );
        let (accent_ring, contrast_ring) = quick_panel_selection_ring(accent, color);
        assert_eq!(accent_ring, accent);
        assert_eq!(contrast_ring, crate::look::contrast_text(color));
        assert_ne!(accent_ring, contrast_ring);
    }

    #[test]
    fn copied_values_and_toasts_are_formatted_and_localized() {
        let rgb = Rgb::new(255, 106, 26);
        assert_eq!(format_color(rgb, ColorFormat::Hex), "#ff6a1a");
        assert_eq!(
            quick_palette_copied_toast(Lang::En, "#ff6a1a"),
            "Copied #ff6a1a"
        );
        assert_eq!(
            quick_palette_copied_toast(Lang::Es, "#ff6a1a"),
            "Copiado #ff6a1a"
        );
        assert_eq!(
            quick_palette_copy_toast(Lang::En, true, rgb, ColorFormat::Hex),
            QuickToast::Copied("Copied #ff6a1a".to_string())
        );
        assert_eq!(
            quick_palette_copy_toast(Lang::Es, true, rgb, ColorFormat::Hex),
            QuickToast::Copied("Copiado #ff6a1a".to_string())
        );
        assert_eq!(
            quick_palette_copy_toast(Lang::En, true, rgb, ColorFormat::Rgb),
            QuickToast::Copied("Copied rgb(255, 106, 26)".to_string())
        );
        assert_eq!(
            quick_palette_copy_toast(Lang::En, true, rgb, ColorFormat::Hsl),
            QuickToast::Copied("Copied hsl(21, 100%, 55%)".to_string())
        );
        let failed_en = quick_palette_copy_toast(Lang::En, false, rgb, ColorFormat::Hex);
        assert_eq!(failed_en, QuickToast::Failed("Could not copy the colour".to_string()));
        assert!(failed_en.is_error());
        assert_eq!(failed_en.text(), "Could not copy the colour");
        let failed_es = quick_palette_copy_toast(Lang::Es, false, rgb, ColorFormat::Hex);
        assert_eq!(failed_es, QuickToast::Failed("No se pudo copiar el color".to_string()));
        assert!(failed_es.is_error());
        assert_eq!(
            quick_palette_copy_toast(Lang::En, true, rgb, ColorFormat::Hex).text(),
            "Copied #ff6a1a"
        );
    }

    #[test]
    fn title_text_includes_target_palette_and_hovered_hex_in_both_languages() {
        assert_eq!(
            quick_palette_title(Lang::En, "Material", None),
            "Target palette: Material"
        );
        assert_eq!(
            quick_palette_title(Lang::Es, "Material", None),
            "Paleta destino: Material"
        );
        assert_eq!(
            quick_palette_title(Lang::En, "Material", Some("#4caf50")),
            "Target palette: Material · #4caf50"
        );
        assert_eq!(
            quick_palette_title(Lang::Es, "Material", Some("#4caf50")),
            "Paleta destino: Material · #4caf50"
        );
    }

    #[test]
    fn toggle_rule_ignores_hotkey_while_overlay_is_active_and_toggles_panel() {
        assert_eq!(
            quick_palette_toggle_action(true, false),
            QuickPaletteAction::Ignore
        );
        assert_eq!(
            quick_palette_toggle_action(true, true),
            QuickPaletteAction::Ignore
        );
        assert_eq!(
            quick_palette_toggle_action(false, false),
            QuickPaletteAction::Open
        );
        assert_eq!(
            quick_palette_toggle_action(false, true),
            QuickPaletteAction::Close
        );
    }

    #[test]
    fn panel_base_draws_rounded_card_with_accent_border_and_transparent_shadow() {
        let palette = crate::overlay::overlay_palette(None);
        for count in [0usize, 12, 64] {
            let (width, height) = quick_panel_surface_size(count);
            let base = build_quick_panel_base(width, height, count, palette);
            assert_eq!(base.len(), width as usize * height as usize * 4);
            let stride = width as usize * 4;
            assert_eq!(base[3], 0, "surface corner stays transparent");
            let cx = QP_SHADOW_MARGIN + QP_CARD_W / 2;
            let cy = QP_SHADOW_MARGIN + quick_panel_card_height(count) / 2;
            let offset = cy as usize * stride + cx as usize * 4;
            assert_eq!(base[offset + 3], 255, "panel card centre is opaque");
            assert_eq!(
                &base[offset..offset + 3],
                &[palette.card_bg.b, palette.card_bg.g, palette.card_bg.r],
                "card fills with the dark overlay background"
            );
        }
        let empty_base = build_quick_panel_base(0, 0, 0, palette);
        assert!(empty_base.is_empty());
    }

    #[test]
    fn toast_duration_is_a_short_readable_window() {
        assert_eq!(QP_TOAST_MS, 1200);
        assert!((900..=1500).contains(&QP_TOAST_MS));
    }

    #[test]
    fn color_store_helper_keeps_sample_values() {
        let store = color_store(&["#ff0000", "#00ff00"]);
        let view = quick_palette_view(&store);
        assert_eq!(view.name, "Test");
        assert_eq!(view.colors.len(), 2);
        assert_eq!(view.colors[1], Rgb::new(0, 255, 0));
    }
}

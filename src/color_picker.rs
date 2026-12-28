//! Web-like colour picker state, conversions, geometry and pure helpers for
//! the Settings › Palettes popover.
//!
//! # Scales
//! - **HSV**: `h` in `[0, 360]` degrees (`360` aliases `0` when converted),
//!   `s` and `v` in `[0, 1]`.
//! - **OKLCH**: `l` in `[0, 1]`, `c` in `[0, OKLCH_FIELD_MAX_C]` for the picker
//!   field, `h` in degrees (wrapped modulo 360 when sampled).
//! - **Field coordinates** `(u, v)` are normalised to `[0, 1]`: `u = 0` is the
//!   left edge, `u = 1` the right edge, `v = 0` the top edge and `v = 1` the
//!   bottom edge.
//! - **Hue rail coordinate** `u` maps linearly to `0..=360` degrees.

use crate::color::Rgb;
use crate::color_engine::{
    Oklch, gamut_map_oklch, normalize_hue, rgb_to_oklch,
};
use crate::format::{ColorFormat, format_color};
use crate::i18n::{self, Lang};
use crate::palettes::{PaletteError, PaletteStore};
use crate::settings_window::{
    ColorPrimaryOutcome, PalettesUi, ui_add_color, ui_update_color,
};
use crate::ui::UiRect;

/// Maximum chroma represented by the OKLCH 2D field (`u = 1`).
pub const OKLCH_FIELD_MAX_C: f64 = 0.37;
/// Fixed lightness used by the OKLCH hue rail gradient samples.
pub const OKLCH_HUE_RAIL_L: f64 = 0.68;
/// Fixed chroma used by the OKLCH hue rail gradient samples.
pub const OKLCH_HUE_RAIL_C: f64 = 0.20;
/// Arrow-key step in normalised field coordinates (1%).
pub const PICKER_FIELD_STEP: f64 = 0.01;
/// Shift+arrow step in normalised field coordinates (5%).
pub const PICKER_FIELD_BIG_STEP: f64 = 0.05;
/// PageUp/PageDown step in normalised field coordinates (10%).
pub const PICKER_FIELD_PAGE_STEP: f64 = 0.10;
/// Arrow-key step for hue in degrees.
pub const PICKER_HUE_STEP_DEG: f64 = 1.0;
/// Shift+arrow step for hue in degrees.
pub const PICKER_HUE_BIG_STEP_DEG: f64 = 10.0;
/// PageUp/PageDown step for hue in degrees.
pub const PICKER_HUE_PAGE_STEP_DEG: f64 = 15.0;
/// Fallback picker colour when no tile/typed/last colour exists.
pub const PICKER_FALLBACK_RGB: Rgb = Rgb::new(58, 123, 213);

/// HSV colour using `h` in `0..=360` degrees and `s`/`v` in `0..=1`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Hsv {
    pub h: f64,
    pub s: f64,
    pub v: f64,
}

fn clamp01(value: f64) -> f64 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn clamp_hue(value: f64) -> f64 {
    if value.is_finite() {
        value.clamp(0.0, 360.0)
    } else {
        0.0
    }
}

fn clamp_oklch(lch: Oklch) -> Oklch {
    Oklch {
        l: clamp01(lch.l),
        c: lch.c.clamp(0.0, OKLCH_FIELD_MAX_C),
        h: clamp_hue(lch.h),
    }
}

/// Convert sRGB into HSV (`h` in `0..=360`, `s`/`v` in `0..=1`).
pub fn rgb_to_hsv(rgb: Rgb) -> Hsv {
    let r = f64::from(rgb.r) / 255.0;
    let g = f64::from(rgb.g) / 255.0;
    let b = f64::from(rgb.b) / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let h = if delta <= 1e-12 {
        0.0
    } else if max == r {
        60.0 * (((g - b) / delta) % 6.0)
    } else if max == g {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };
    let h = if h < 0.0 { h + 360.0 } else { h };
    let s = if max <= 1e-12 { 0.0 } else { delta / max };
    Hsv {
        h: h.clamp(0.0, 360.0),
        s: clamp01(s),
        v: clamp01(max),
    }
}

/// Convert HSV (`h` degrees, `s`/`v` in `0..=1`) into sRGB.
pub fn hsv_to_rgb(hsv: Hsv) -> Rgb {
    let h = normalize_hue(hsv.h);
    let s = clamp01(hsv.s);
    let v = clamp01(hsv.v);
    let c = v * s;
    let hp = h / 60.0;
    let x = c * (1.0 - ((hp % 2.0) - 1.0).abs());
    let (r1, g1, b1) = if hp < 1.0 {
        (c, x, 0.0)
    } else if hp < 2.0 {
        (x, c, 0.0)
    } else if hp < 3.0 {
        (0.0, c, x)
    } else if hp < 4.0 {
        (0.0, x, c)
    } else if hp < 5.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    let m = v - c;
    let to_u8 = |value: f64| ((value + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    Rgb::new(to_u8(r1), to_u8(g1), to_u8(b1))
}

/// HSV -> lowercase `#rrggbb`.
pub fn hsv_to_hex(hsv: Hsv) -> String {
    hsv_to_rgb(hsv).to_hex()
}

/// OKLCH 2D field sample for normalised coordinates `(u, v)` at `hue`.
///
/// Colours are gamut-mapped with [`gamut_map_oklch`] so out-of-range chroma
/// collapses to the visible sRGB boundary.
pub fn oklch_field_sample(hue: f64, u: f64, v: f64) -> Rgb {
    let lch = oklch_field_coords(u, v, hue);
    gamut_map_oklch(lch).0
}

/// Convert normalised OKLCH field coordinates into OKLCH values.
pub fn oklch_field_coords(u: f64, v: f64, hue: f64) -> Oklch {
    Oklch {
        l: 1.0 - clamp01(v),
        c: clamp01(u) * OKLCH_FIELD_MAX_C,
        h: clamp_hue(hue),
    }
}

/// Convert OKLCH values into normalised marker coordinates `(u, v)`.
pub fn oklch_field_marker(l: f64, c: f64) -> (f64, f64) {
    (clamp01(c / OKLCH_FIELD_MAX_C), 1.0 - clamp01(l))
}

/// HSV 2D field sample for normalised coordinates `(u, v)` at `hue`.
pub fn hsv_field_sample(hue: f64, u: f64, v: f64) -> Rgb {
    hsv_to_rgb(hsv_field_coords(u, v, hue))
}

/// Convert normalised HSV field coordinates into HSV values.
pub fn hsv_field_coords(u: f64, v: f64, hue: f64) -> Hsv {
    Hsv {
        h: clamp_hue(hue),
        s: clamp01(u),
        v: 1.0 - clamp01(v),
    }
}

/// Convert HSV values into normalised marker coordinates `(u, v)`.
pub fn hsv_field_marker(s: f64, v: f64) -> (f64, f64) {
    (clamp01(s), 1.0 - clamp01(v))
}

/// OKLCH hue rail gradient sample at normalised `u` in `0..=1`.
pub fn oklch_hue_rail_sample(u: f64) -> Rgb {
    let hue = clamp01(u) * 360.0;
    gamut_map_oklch(Oklch {
        l: OKLCH_HUE_RAIL_L,
        c: OKLCH_HUE_RAIL_C,
        h: hue,
    })
    .0
}

/// HSV hue rail gradient sample at normalised `u` in `0..=1`.
pub fn hsv_hue_rail_sample(u: f64) -> Rgb {
    hsv_to_rgb(Hsv {
        h: clamp01(u) * 360.0,
        s: 1.0,
        v: 1.0,
    })
}

/// Map a normalised hue rail coordinate to degrees.
pub fn hue_from_rail_u(u: f64) -> f64 {
    clamp01(u) * 360.0
}

/// Map hue degrees to a normalised hue rail marker coordinate.
pub fn hue_rail_marker_u(hue_deg: f64) -> f64 {
    clamp_hue(hue_deg) / 360.0
}

/// Normalised field point from client coordinates, clamped to the rect.
pub fn field_point_from_xy(rect: UiRect, x: i32, y: i32) -> (f64, f64) {
    if rect.width <= 0 || rect.height <= 0 {
        return (0.0, 0.0);
    }
    let u = (f64::from(x - rect.left) / f64::from(rect.width)).clamp(0.0, 1.0);
    let v = (f64::from(y - rect.top) / f64::from(rect.height)).clamp(0.0, 1.0);
    (u, v)
}

/// Normalised hue rail coordinate from a client x position, clamped.
pub fn hue_from_xy(rect: UiRect, x: i32) -> f64 {
    if rect.width <= 0 {
        return 0.0;
    }
    let u = (f64::from(x - rect.left) / f64::from(rect.width)).clamp(0.0, 1.0);
    hue_from_rail_u(u)
}

/// Deterministic OKLCH readout for the picker (CSS-like, rounded for display).
pub fn format_oklch_readout(rgb: Rgb) -> String {
    let lch = rgb_to_oklch(rgb);
    let hue = (lch.h.round() as i64).rem_euclid(360);
    format!(
        "oklch({:.1}% {:.3} {}°)",
        lch.l * 100.0,
        lch.c,
        hue
    )
}

/// Read-only formatted values shown under the picker HEX field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickerReadouts {
    pub hex: String,
    pub rgb: String,
    pub hsl: String,
    pub oklch: String,
}

/// Build all readout strings for a colour.
pub fn picker_readouts(rgb: Rgb) -> PickerReadouts {
    PickerReadouts {
        hex: rgb.to_hex(),
        rgb: format_color(rgb, ColorFormat::Rgb),
        hsl: format_color(rgb, ColorFormat::Hsl),
        oklch: format_oklch_readout(rgb),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PickerMode {
    #[default]
    Oklch,
    Hsv,
}

impl PickerMode {
    pub const ALL: [PickerMode; 2] = [PickerMode::Oklch, PickerMode::Hsv];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PickerFocus {
    Mode,
    #[default]
    Field,
    Hue,
    Hex,
    Primary,
    Cancel,
    Close,
}

impl PickerFocus {
    /// Keyboard Tab order required by the task: mode toggle -> field -> hue
    /// -> HEX -> action buttons (then the header close button).
    pub const ORDER: [PickerFocus; 7] = [
        PickerFocus::Mode,
        PickerFocus::Field,
        PickerFocus::Hue,
        PickerFocus::Hex,
        PickerFocus::Primary,
        PickerFocus::Cancel,
        PickerFocus::Close,
    ];

    pub fn next(self, reverse: bool) -> PickerFocus {
        let Some(position) = Self::ORDER.iter().position(|focus| *focus == self) else {
            return self;
        };
        let step = if reverse { Self::ORDER.len() - 1 } else { 1 };
        Self::ORDER[(position + step) % Self::ORDER.len()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickerDrag {
    Field,
    Hue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickerHit {
    Outside,
    Card,
    Close,
    ModeOklch,
    ModeHsv,
    Field,
    Hue,
    Hex,
    Primary,
    Cancel,
}

/// Resolved popover geometry for a concrete window client size.
///
/// The card is clamped inside the client with a 12px margin; all child rects
/// derive from the same card origin and width so painting and hit-testing
/// always agree and never extend past the client edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PickerLayout {
    pub card: UiRect,
    pub field_height: i32,
}

impl PickerLayout {
    fn pad(&self) -> i32 {
        if self.card.width < 420 { 16 } else { 20 }
    }

    fn inner_left(&self) -> i32 {
        self.card.left + self.pad()
    }

    fn inner_right(&self) -> i32 {
        self.card.right() - self.pad()
    }

    fn inner_width(&self) -> i32 {
        (self.inner_right() - self.inner_left()).max(0)
    }

    pub fn title(&self) -> UiRect {
        let mode_oklch = self.mode_oklch();
        UiRect::new(
            self.inner_left(),
            self.card.top + 16,
            (mode_oklch.left - 12 - self.inner_left()).max(0),
            32,
        )
    }

    pub fn close(&self) -> UiRect {
        UiRect::new(self.inner_right() - 32, self.card.top + 16, 32, 32)
    }

    pub fn mode_oklch(&self) -> UiRect {
        let hsv = self.mode_hsv();
        UiRect::new(hsv.left - 2 - 84, hsv.top, 84, 30)
    }

    pub fn mode_hsv(&self) -> UiRect {
        let close = self.close();
        UiRect::new(close.left - 12 - 84, self.card.top + 17, 84, 30)
    }

    fn body_top(&self) -> i32 {
        self.card.top + 64
    }

    fn actions_top(&self) -> i32 {
        self.card.bottom() - 16 - 36
    }

    fn left_column_width(&self) -> i32 {
        ((self.inner_width() * 38) / 100).clamp(128, 184)
    }

    fn right_column_left(&self) -> i32 {
        self.inner_left() + self.left_column_width() + 16
    }

    fn right_column_width(&self) -> i32 {
        (self.inner_right() - self.right_column_left()).max(0)
    }

    fn hero_rect(&self) -> UiRect {
        UiRect::new(
            self.inner_left(),
            self.body_top(),
            self.left_column_width(),
            self.field_height + 176,
        )
    }

    fn hero_inner_left(&self) -> i32 {
        self.inner_left() + 12
    }

    fn hero_inner_width(&self) -> i32 {
        (self.left_column_width() - 24).max(0)
    }

    fn swatch_split(&self) -> (i32, i32) {
        let inner_h = (self.hero_rect().height - 24).max(0);
        let available = (inner_h - 50).max(48);
        let current = ((available * 42) / 100).max(24);
        let new = (available - current).max(24);
        (current, new)
    }

    pub fn field(&self) -> UiRect {
        UiRect::new(
            self.right_column_left(),
            self.body_top(),
            self.right_column_width(),
            self.field_height,
        )
    }

    pub fn field_label(&self) -> UiRect {
        let field = self.field();
        UiRect::new(field.left, field.bottom() + 4, field.width, 14)
    }

    pub fn current_label(&self) -> UiRect {
        let hero = self.hero_rect();
        UiRect::new(
            self.hero_inner_left(),
            hero.top + 12,
            self.hero_inner_width(),
            14,
        )
    }

    pub fn current_swatch(&self) -> UiRect {
        let label = self.current_label();
        let (current, _) = self.swatch_split();
        UiRect::new(label.left, label.bottom() + 4, label.width, current)
    }

    pub fn new_label(&self) -> UiRect {
        let current = self.current_swatch();
        UiRect::new(current.left, current.bottom() + 14, current.width, 14)
    }

    pub fn new_swatch(&self) -> UiRect {
        let label = self.new_label();
        let (_, new) = self.swatch_split();
        UiRect::new(label.left, label.bottom() + 4, label.width, new)
    }

    pub fn hue(&self) -> UiRect {
        let y = self.field_label().bottom() + 8;
        let width = (self.right_column_width() - 52 - 8).max(24);
        UiRect::new(self.right_column_left(), y, width, 26)
    }

    pub fn hue_label(&self) -> UiRect {
        let hue = self.hue();
        UiRect::new(self.inner_right() - 52, hue.top, 52, 26)
    }

    pub fn hex_label(&self) -> UiRect {
        let y = self.hue().bottom() + 12;
        UiRect::new(self.right_column_left(), y, 36, 30)
    }

    pub fn hex(&self) -> UiRect {
        let label = self.hex_label();
        let width = (self.right_column_width() - 42).max(60);
        UiRect::new(label.right() + 6, label.top, width, 30)
    }

    pub fn status(&self) -> UiRect {
        let hex = self.hex();
        UiRect::new(
            self.right_column_left(),
            hex.bottom() + 6,
            self.right_column_width(),
            16,
        )
    }

    pub fn readout_rgb(&self) -> UiRect {
        let status = self.status();
        UiRect::new(status.left, status.bottom() + 8, status.width, 16)
    }

    pub fn readout_hsl(&self) -> UiRect {
        let rgb = self.readout_rgb();
        UiRect::new(rgb.left, rgb.bottom() + 2, rgb.width, 16)
    }

    pub fn readout_oklch(&self) -> UiRect {
        let hsl = self.readout_hsl();
        UiRect::new(hsl.left, hsl.bottom() + 2, hsl.width, 16)
    }

    pub fn primary(&self) -> UiRect {
        UiRect::new(self.inner_right() - 150, self.actions_top(), 150, 36)
    }

    pub fn cancel(&self) -> UiRect {
        let primary = self.primary();
        UiRect::new(primary.left - 10 - 96, primary.top, 96, 36)
    }
}

/// Compute the popover layout clamped inside `client_w` x `client_h`.
pub fn picker_layout(client_w: i32, client_h: i32) -> PickerLayout {
    let margin = 12;
    let available_w = (client_w - margin * 2).max(1);
    let available_h = (client_h - margin * 2).max(1);
    let card_w = 508.min(available_w);
    let card_h = 500.min(available_h);
    let max_left = (client_w - margin - card_w).max(margin);
    let max_top = (client_h - margin - card_h).max(margin);
    let left = ((client_w - card_w) / 2).clamp(margin, max_left);
    let top = ((client_h - card_h) / 2).clamp(margin, max_top);
    let field_height = (card_h - 300).clamp(24, 200);
    PickerLayout {
        card: UiRect::new(left, top, card_w, card_h),
        field_height,
    }
}

/// Hit-test the popover in client coordinates using the same layout as paint.
pub fn picker_hit_test(layout: &PickerLayout, x: i32, y: i32) -> PickerHit {
    if !layout.card.contains(x, y) {
        return PickerHit::Outside;
    }
    if layout.close().contains(x, y) {
        PickerHit::Close
    } else if layout.mode_oklch().contains(x, y) {
        PickerHit::ModeOklch
    } else if layout.mode_hsv().contains(x, y) {
        PickerHit::ModeHsv
    } else if layout.field().contains(x, y) {
        PickerHit::Field
    } else if layout.hue().contains(x, y) {
        PickerHit::Hue
    } else if layout.hex().contains(x, y) {
        PickerHit::Hex
    } else if layout.primary().contains(x, y) {
        PickerHit::Primary
    } else if layout.cancel().contains(x, y) {
        PickerHit::Cancel
    } else {
        PickerHit::Card
    }
}

/// Seed colour rule: selected tile > currently typed valid HEX > last valid
/// preview > first palette colour > fallback.
pub fn initial_picker_color(
    selected_hex: Option<&str>,
    typed_hex: &str,
    last_preview: Option<Rgb>,
    palette_first_hex: Option<&str>,
) -> Rgb {
    if let Some(rgb) = selected_hex.and_then(crate::color::parse_hex) {
        return rgb;
    }
    if let Some(rgb) = crate::color::parse_hex(typed_hex) {
        return rgb;
    }
    if let Some(rgb) = last_preview {
        return rgb;
    }
    if let Some(rgb) = palette_first_hex.and_then(crate::color::parse_hex) {
        return rgb;
    }
    PICKER_FALLBACK_RGB
}

/// Label for the live "new" preview: localized `New · Preview`.
pub fn picker_new_label(lang: Lang) -> String {
    format!(
        "{} · {}",
        i18n::tr(lang, i18n::PICKER_NEW),
        i18n::tr(lang, i18n::PICKER_PREVIEW)
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PickerApplyError {
    InvalidHex,
    Palette(PaletteError),
}

/// Pure state machine for the ColorPicker popover.
#[derive(Debug, Clone, PartialEq)]
pub struct ColorPickerState {
    pub mode: PickerMode,
    pub original: Rgb,
    pub rgb: Rgb,
    pub oklch: Oklch,
    pub hsv: Hsv,
    pub editing: bool,
    pub focus: PickerFocus,
    pub drag: Option<PickerDrag>,
    pub hex_text: String,
    pub hex_error: bool,
    pub action_error: Option<String>,
}

impl ColorPickerState {
    pub fn open(seed: Rgb, editing: bool) -> Self {
        Self {
            mode: PickerMode::Oklch,
            original: seed,
            rgb: seed,
            oklch: clamp_oklch(rgb_to_oklch(seed)),
            hsv: rgb_to_hsv(seed),
            editing,
            focus: PickerFocus::Field,
            drag: None,
            hex_text: seed.to_hex(),
            hex_error: false,
            action_error: None,
        }
    }

    pub fn primary_label_key(&self) -> &'static str {
        if self.editing {
            i18n::PALETTES_APPLY_COLOR
        } else {
            i18n::PALETTES_ADD_COLOR
        }
    }

    pub fn current_hex(&self) -> String {
        self.rgb.to_hex()
    }

    pub fn current_hue_deg(&self) -> f64 {
        match self.mode {
            PickerMode::Oklch => self.oklch.h,
            PickerMode::Hsv => self.hsv.h,
        }
    }

    fn apply_oklch_coords(&mut self) {
        let lch = clamp_oklch(self.oklch);
        let (rgb, _) = gamut_map_oklch(lch);
        self.oklch = lch;
        self.rgb = rgb;
        self.hsv = rgb_to_hsv(rgb);
        self.hex_text = rgb.to_hex();
        self.hex_error = false;
        self.action_error = None;
    }

    fn apply_hsv_coords(&mut self) {
        let hsv = Hsv {
            h: clamp_hue(self.hsv.h),
            s: clamp01(self.hsv.s),
            v: clamp01(self.hsv.v),
        };
        let rgb = hsv_to_rgb(hsv);
        self.hsv = hsv;
        self.rgb = rgb;
        self.oklch = clamp_oklch(rgb_to_oklch(rgb));
        self.hex_text = rgb.to_hex();
        self.hex_error = false;
        self.action_error = None;
    }

    /// Switch OKLCH/HSV while keeping the picked RGB colour unchanged.
    pub fn switch_mode(&mut self, mode: PickerMode) {
        self.mode = mode;
        self.oklch = clamp_oklch(rgb_to_oklch(self.rgb));
        self.hsv = rgb_to_hsv(self.rgb);
    }

    pub fn toggle_mode(&mut self) {
        match self.mode {
            PickerMode::Oklch => self.switch_mode(PickerMode::Hsv),
            PickerMode::Hsv => self.switch_mode(PickerMode::Oklch),
        }
    }

    /// Update the current colour from normalised field coordinates.
    pub fn set_field_normalized(&mut self, u: f64, v: f64) {
        let u = clamp01(u);
        let v = clamp01(v);
        match self.mode {
            PickerMode::Oklch => {
                self.oklch = oklch_field_coords(u, v, self.oklch.h);
                self.apply_oklch_coords();
            }
            PickerMode::Hsv => {
                self.hsv = hsv_field_coords(u, v, self.hsv.h);
                self.apply_hsv_coords();
            }
        }
    }

    /// Set hue degrees (`0..=360`) from the hue rail, preserving L/C or S/V.
    pub fn set_hue_degrees(&mut self, hue_deg: f64) {
        let hue = clamp_hue(hue_deg);
        match self.mode {
            PickerMode::Oklch => {
                self.oklch.h = hue;
                self.apply_oklch_coords();
            }
            PickerMode::Hsv => {
                self.hsv.h = hue;
                self.apply_hsv_coords();
            }
        }
    }

    /// Set hue from the normalised hue rail coordinate.
    pub fn set_hue_normalized(&mut self, u: f64) {
        self.set_hue_degrees(hue_from_rail_u(u));
    }

    /// Nudge the 2D field by a normalised `du`/`dv` (positive `dv` goes down,
    /// i.e. towards black).
    pub fn nudge_field_normalized(&mut self, du: f64, dv: f64) {
        match self.mode {
            PickerMode::Oklch => {
                self.oklch.c =
                    (self.oklch.c + du * OKLCH_FIELD_MAX_C).clamp(0.0, OKLCH_FIELD_MAX_C);
                self.oklch.l = (self.oklch.l - dv).clamp(0.0, 1.0);
                self.apply_oklch_coords();
            }
            PickerMode::Hsv => {
                self.hsv.s = (self.hsv.s + du).clamp(0.0, 1.0);
                self.hsv.v = (self.hsv.v - dv).clamp(0.0, 1.0);
                self.apply_hsv_coords();
            }
        }
    }

    /// Nudge hue in degrees, wrapping around 360.
    pub fn nudge_hue(&mut self, delta_deg: f64) {
        let current = self.current_hue_deg();
        let next = (current + delta_deg).rem_euclid(360.0);
        self.set_hue_degrees(next);
    }

    fn set_rgb_from_hex_edit(&mut self, rgb: Rgb) {
        self.rgb = rgb;
        self.oklch = clamp_oklch(rgb_to_oklch(rgb));
        self.hsv = rgb_to_hsv(rgb);
    }

    fn hex_edited(&mut self) {
        if self.hex_text.is_empty() {
            self.hex_error = false;
            self.action_error = None;
            return;
        }
        match crate::color::parse_hex(&self.hex_text) {
            Some(rgb) => {
                self.set_rgb_from_hex_edit(rgb);
                self.hex_error = false;
                self.action_error = None;
            }
            None => {
                self.hex_error = true;
                self.action_error = None;
            }
        }
    }

    /// Append a hex character to the picker HEX field.
    pub fn push_hex_char(&mut self, ch: char) -> bool {
        if self.hex_text.chars().count() >= crate::settings_window::MAX_HEX_CHARS
            || !crate::settings_window::hex_char_allowed(ch)
        {
            return false;
        }
        self.hex_text.push(ch);
        self.hex_edited();
        true
    }

    /// Remove the last HEX character.
    pub fn hex_backspace(&mut self) -> bool {
        if self.hex_text.pop().is_none() {
            return false;
        }
        self.hex_edited();
        true
    }

    /// Validate and normalise the HEX buffer for applying.
    pub fn apply_hex(&mut self) -> Result<String, PickerApplyError> {
        match crate::color::parse_hex(&self.hex_text) {
            Some(rgb) => {
                self.set_rgb_from_hex_edit(rgb);
                self.hex_text = rgb.to_hex();
                self.hex_error = false;
                self.action_error = None;
                Ok(self.hex_text.clone())
            }
            None => {
                self.hex_error = true;
                Err(PickerApplyError::InvalidHex)
            }
        }
    }

    pub fn readouts(&self) -> PickerReadouts {
        picker_readouts(self.rgb)
    }

    /// Inline error text: palette/action error first, then live HEX error.
    pub fn visible_error(&self, lang: Lang) -> Option<String> {
        if let Some(error) = &self.action_error {
            return Some(error.clone());
        }
        if self.hex_error {
            return Some(i18n::tr(lang, i18n::PICKER_INVALID_HEX).to_string());
        }
        None
    }
}

/// Localized inline error text for a picker apply failure.
pub fn picker_apply_error_text(lang: Lang, error: &PickerApplyError) -> &'static str {
    match error {
        PickerApplyError::InvalidHex => i18n::tr(lang, i18n::PICKER_INVALID_HEX),
        PickerApplyError::Palette(error) => {
            crate::settings_window::palette_error_text(lang, error.clone())
        }
    }
}

/// Apply the picker colour through the existing add/update palette paths.
pub fn apply_picker_to_palette(
    picker: &mut ColorPickerState,
    store: &mut PaletteStore,
    ui: &mut PalettesUi,
) -> Result<ColorPrimaryOutcome, PickerApplyError> {
    let raw = picker.apply_hex()?;
    let outcome = if picker.editing {
        ui_update_color(store, ui, &raw).map(ColorPrimaryOutcome::Updated)
    } else {
        ui_add_color(store, ui, &raw).map(ColorPrimaryOutcome::Added)
    };
    match outcome {
        Ok(outcome) => {
            picker.action_error = None;
            Ok(outcome)
        }
        Err(error) => Err(PickerApplyError::Palette(error)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings_window::{CLIENT_H, CLIENT_W};

    fn assert_close(actual: f64, expected: f64, tol: f64, label: &str) {
        assert!(
            (actual - expected).abs() <= tol,
            "{label}: actual={actual} expected={expected} tol={tol}"
        );
    }

    fn assert_rgb_step(actual: Rgb, expected: Rgb, max_step: u8, label: &str) {
        assert!(
            actual.r.abs_diff(expected.r) <= max_step
                && actual.g.abs_diff(expected.g) <= max_step
                && actual.b.abs_diff(expected.b) <= max_step,
            "{label}: actual={actual:?} expected={expected:?}"
        );
    }

    #[test]
    fn hsv_conversions_cover_primaries_grays_and_known_values() {
        assert_eq!(rgb_to_hsv(Rgb::new(0, 0, 0)), Hsv { h: 0.0, s: 0.0, v: 0.0 });
        assert_eq!(rgb_to_hsv(Rgb::new(255, 255, 255)), Hsv { h: 0.0, s: 0.0, v: 1.0 });
        assert_eq!(rgb_to_hsv(Rgb::new(255, 0, 0)), Hsv { h: 0.0, s: 1.0, v: 1.0 });
        assert_eq!(rgb_to_hsv(Rgb::new(0, 255, 0)), Hsv { h: 120.0, s: 1.0, v: 1.0 });
        assert_eq!(rgb_to_hsv(Rgb::new(0, 0, 255)), Hsv { h: 240.0, s: 1.0, v: 1.0 });
        let cyan = rgb_to_hsv(Rgb::new(0, 255, 255));
        assert_close(cyan.h, 180.0, 1e-9, "cyan hue");
        assert_close(cyan.s, 1.0, 1e-9, "cyan saturation");
        assert_close(cyan.v, 1.0, 1e-9, "cyan value");
        let gray = rgb_to_hsv(Rgb::new(128, 128, 128));
        assert_eq!(gray.h, 0.0);
        assert_eq!(gray.s, 0.0);
        assert_close(gray.v, 128.0 / 255.0, 1e-9, "gray value");

        assert_eq!(hsv_to_rgb(Hsv { h: 0.0, s: 1.0, v: 1.0 }), Rgb::new(255, 0, 0));
        assert_eq!(hsv_to_rgb(Hsv { h: 120.0, s: 1.0, v: 1.0 }), Rgb::new(0, 255, 0));
        assert_eq!(hsv_to_rgb(Hsv { h: 240.0, s: 0.0, v: 1.0 }), Rgb::new(255, 255, 255));
        assert_eq!(hsv_to_rgb(Hsv { h: 360.0, s: 1.0, v: 1.0 }), Rgb::new(255, 0, 0));
        assert_eq!(hsv_to_hex(Hsv { h: 60.0, s: 1.0, v: 1.0 }), "#ffff00");
    }

    #[test]
    fn hsv_roundtrips_rgb_within_one_step() {
        for rgb in [
            Rgb::new(0, 0, 0),
            Rgb::new(255, 255, 255),
            Rgb::new(255, 0, 0),
            Rgb::new(0, 255, 0),
            Rgb::new(0, 0, 255),
            Rgb::new(255, 255, 0),
            Rgb::new(0, 255, 255),
            Rgb::new(255, 0, 255),
            Rgb::new(128, 128, 128),
            Rgb::new(255, 128, 0),
            Rgb::new(204, 153, 102),
            Rgb::new(58, 123, 213),
            Rgb::new(53, 51, 49),
        ] {
            let back = hsv_to_rgb(rgb_to_hsv(rgb));
            assert_rgb_step(back, rgb, 1, "HSV round trip");
        }
        for r in (0..=255).step_by(51) {
            for g in (0..=255).step_by(51) {
                for b in (0..=255).step_by(51) {
                    let rgb = Rgb::new(r, g, b);
                    let back = hsv_to_rgb(rgb_to_hsv(rgb));
                    assert_rgb_step(back, rgb, 1, "HSV grid round trip");
                }
            }
        }
    }

    #[test]
    fn oklch_field_sampling_covers_corners_center_and_gamut_clamp() {
        // Top-left: L=1, C=0 -> white; bottom-left: L=0 -> black.
        assert_eq!(oklch_field_sample(210.0, 0.0, 0.0), Rgb::new(255, 255, 255));
        assert_eq!(oklch_field_sample(210.0, 0.0, 1.0), Rgb::new(0, 0, 0));
        let mid = oklch_field_sample(210.0, 0.5, 0.5);
        assert!(mid.r > 0 || mid.g > 0 || mid.b > 0);
        assert_ne!(mid, Rgb::new(255, 255, 255));

        // Out-of-range coordinates clamp instead of panicking or exploding.
        assert_eq!(oklch_field_sample(30.0, -5.0, -5.0), Rgb::new(255, 255, 255));
        assert_eq!(oklch_field_sample(30.0, 5.0, 5.0), Rgb::new(0, 0, 0));

        // High chroma at the right edge stays inside the sRGB gamut and the
        // sampled colour round-trips to a finite OKLCH value.
        for hue in [0.0, 60.0, 120.0, 210.0, 300.0] {
            let edge = oklch_field_sample(hue, 1.0, 0.5);
            let lch = rgb_to_oklch(edge);
            assert!(lch.l.is_finite() && lch.c.is_finite() && lch.h.is_finite());
            assert!(lch.c <= OKLCH_FIELD_MAX_C + 1e-3);
        }
        // Different hues produce different saturated samples.
        assert_ne!(
            oklch_field_sample(30.0, 1.0, 0.5),
            oklch_field_sample(210.0, 1.0, 0.5)
        );
    }

    #[test]
    fn hue_rail_samples_cover_hue_order_and_mapping() {
        assert_close(hue_from_rail_u(0.0), 0.0, 1e-9, "left hue");
        assert_close(hue_from_rail_u(0.5), 180.0, 1e-9, "middle hue");
        assert_close(hue_from_rail_u(1.0), 360.0, 1e-9, "right hue");
        assert_eq!(hue_from_rail_u(-1.0), 0.0);
        assert_eq!(hue_from_rail_u(2.0), 360.0);
        assert_close(hue_rail_marker_u(90.0), 0.25, 1e-9, "marker 90");
        assert_eq!(hue_rail_marker_u(360.0), 1.0);
        assert_eq!(hue_rail_marker_u(999.0), 1.0);

        assert_eq!(hsv_hue_rail_sample(0.0), Rgb::new(255, 0, 0));
        assert_eq!(hsv_hue_rail_sample(1.0 / 3.0), Rgb::new(0, 255, 0));
        assert_eq!(hsv_hue_rail_sample(2.0 / 3.0), Rgb::new(0, 0, 255));
        assert_ne!(oklch_hue_rail_sample(0.0), oklch_hue_rail_sample(0.5));
        assert_ne!(oklch_hue_rail_sample(0.25), oklch_hue_rail_sample(0.75));
        for index in 0..=8 {
            let sample = oklch_hue_rail_sample(index as f64 / 8.0);
            let lch = rgb_to_oklch(sample);
            assert!(lch.l.is_finite() && lch.c.is_finite());
        }
    }

    #[test]
    fn field_coordinate_roundtrips_and_clamping_are_deterministic() {
        let rect = UiRect::new(196, 324, 204, 156);
        assert_eq!(field_point_from_xy(rect, rect.left, rect.top), (0.0, 0.0));
        assert_eq!(
            field_point_from_xy(rect, rect.right() - 1, rect.bottom() - 1),
            (
                f64::from(rect.width - 1) / f64::from(rect.width),
                f64::from(rect.height - 1) / f64::from(rect.height)
            )
        );
        assert_eq!(field_point_from_xy(rect, -100, -100), (0.0, 0.0));
        assert_eq!(field_point_from_xy(rect, 9999, 9999), (1.0, 1.0));
        assert_close(
            hue_from_xy(UiRect::new(10, 0, 200, 24), 110),
            180.0,
            1e-9,
            "hue midpoint",
        );
        assert_eq!(hue_from_xy(UiRect::new(10, 0, 200, 24), 999), 360.0);

        for (u, v) in [(0.0, 0.0), (0.25, 0.75), (0.5, 0.5), (1.0, 1.0)] {
            let lch = oklch_field_coords(u, v, 123.0);
            let (back_u, back_v) = oklch_field_marker(lch.l, lch.c);
            assert_close(back_u, u, 1e-9, "oklch u round trip");
            assert_close(back_v, v, 1e-9, "oklch v round trip");
            let hsv = hsv_field_coords(u, v, 123.0);
            let (back_u, back_v) = hsv_field_marker(hsv.s, hsv.v);
            assert_close(back_u, u, 1e-9, "hsv u round trip");
            assert_close(back_v, v, 1e-9, "hsv v round trip");
        }
        let clamped = oklch_field_coords(-1.0, 2.0, 400.0);
        assert_eq!(clamped.l, 0.0);
        assert_eq!(clamped.c, 0.0);
        assert_eq!(clamped.h, 360.0);
        let hsv_clamped = hsv_field_coords(2.0, -1.0, -10.0);
        assert_eq!(hsv_clamped.s, 1.0);
        assert_eq!(hsv_clamped.v, 1.0);
        assert_eq!(hsv_clamped.h, 0.0);
    }

    #[test]
    fn readouts_format_hex_rgb_hsl_and_oklch() {
        let readouts = picker_readouts(Rgb::new(255, 128, 0));
        assert_eq!(readouts.hex, "#ff8000");
        assert_eq!(readouts.rgb, "rgb(255, 128, 0)");
        assert_eq!(readouts.hsl, "hsl(30, 100%, 50%)");
        assert!(readouts.oklch.starts_with("oklch("));
        assert!(readouts.oklch.ends_with("°)"));
        let red = format_oklch_readout(Rgb::new(255, 0, 0));
        assert_eq!(red, "oklch(62.8% 0.258 29°)");
        let black = format_oklch_readout(Rgb::new(0, 0, 0));
        assert_eq!(black, "oklch(0.0% 0.000 0°)");
    }

    #[test]
    fn state_open_toggle_keeps_colour_and_switches_conversions() {
        let seed = Rgb::new(58, 123, 213);
        let mut state = ColorPickerState::open(seed, false);
        assert_eq!(state.original, seed);
        assert_eq!(state.rgb, seed);
        assert_eq!(state.mode, PickerMode::Oklch);
        assert_eq!(state.focus, PickerFocus::Field);
        assert_eq!(state.hex_text, "#3a7bd5");
        assert!(!state.editing);
        assert_eq!(state.primary_label_key(), i18n::PALETTES_ADD_COLOR);

        let edit = ColorPickerState::open(seed, true);
        assert_eq!(edit.primary_label_key(), i18n::PALETTES_APPLY_COLOR);

        let before = state.rgb;
        state.toggle_mode();
        assert_eq!(state.mode, PickerMode::Hsv);
        assert_eq!(state.rgb, before, "mode toggle preserves the picked RGB");
        assert_eq!(state.hex_text, before.to_hex());
        let back = hsv_to_rgb(state.hsv);
        assert_rgb_step(back, before, 1, "HSV conversion preserved");
        state.toggle_mode();
        assert_eq!(state.mode, PickerMode::Oklch);
        assert_eq!(state.rgb, before, "toggle back preserves the picked RGB");
        let mapped = gamut_map_oklch(state.oklch).0;
        assert_rgb_step(mapped, before, 1, "OKLCH conversion preserved");
    }

    #[test]
    fn state_field_and_hue_updates_clamp_and_sync_hex() {
        let mut state = ColorPickerState::open(Rgb::new(58, 123, 213), false);
        state.set_field_normalized(0.0, 0.0);
        assert_eq!(state.rgb, Rgb::new(255, 255, 255));
        assert_eq!(state.hex_text, "#ffffff");
        state.set_field_normalized(1.0, 1.0);
        assert_eq!(state.rgb, Rgb::new(0, 0, 0));
        assert_eq!(state.hex_text, "#000000");
        // Clamping outside the field keeps the boundary colour.
        state.set_field_normalized(-2.0, -2.0);
        assert_eq!(state.rgb, Rgb::new(255, 255, 255));

        let mut hsv_state = ColorPickerState::open(Rgb::new(200, 50, 50), false);
        hsv_state.switch_mode(PickerMode::Hsv);
        hsv_state.set_field_normalized(1.0, 0.0);
        assert_eq!(hsv_state.rgb, Rgb::new(255, 0, 0));
        hsv_state.set_hue_degrees(120.0);
        assert_eq!(hsv_state.rgb, Rgb::new(0, 255, 0));
        assert_eq!(hsv_state.hsv.s, 1.0);
        assert_eq!(hsv_state.hsv.v, 1.0);
        hsv_state.set_field_normalized(0.0, 0.5);
        assert_eq!(hsv_state.rgb, Rgb::new(128, 128, 128));
        hsv_state.set_hue_degrees(999.0);
        assert_eq!(hsv_state.hsv.h, 360.0);

        let mut oklch_state = ColorPickerState::open(Rgb::new(255, 0, 0), false);
        oklch_state.set_hue_degrees(120.0);
        assert_eq!(oklch_state.oklch.h, 120.0);
        assert_ne!(oklch_state.rgb, Rgb::new(255, 0, 0));
    }

    #[test]
    fn keyboard_steps_match_documented_sizes_and_wrap_hue() {
        assert_eq!(PICKER_FIELD_STEP, 0.01);
        assert_eq!(PICKER_FIELD_BIG_STEP, 0.05);
        assert_eq!(PICKER_FIELD_PAGE_STEP, 0.10);
        assert_eq!(PICKER_HUE_STEP_DEG, 1.0);
        assert_eq!(PICKER_HUE_BIG_STEP_DEG, 10.0);
        assert_eq!(PICKER_HUE_PAGE_STEP_DEG, 15.0);

        let mut state = ColorPickerState::open(Rgb::new(255, 0, 0), false);
        state.switch_mode(PickerMode::Hsv);
        state.set_field_normalized(0.5, 0.5);
        let s0 = state.hsv.s;
        let v0 = state.hsv.v;
        state.nudge_field_normalized(PICKER_FIELD_STEP, 0.0);
        assert_close(state.hsv.s, (s0 + 0.01).min(1.0), 1e-9, "right step");
        state.nudge_field_normalized(-PICKER_FIELD_STEP, 0.0);
        assert_close(state.hsv.s, s0, 1e-9, "left step");
        state.nudge_field_normalized(0.0, -PICKER_FIELD_BIG_STEP);
        assert_close(state.hsv.v, (v0 + 0.05).min(1.0), 1e-9, "up step");
        state.nudge_field_normalized(0.0, PICKER_FIELD_PAGE_STEP);
        assert_close(
            state.hsv.v,
            (v0 + 0.05 - 0.10).max(0.0),
            1e-9,
            "down page step",
        );

        let mut hue = ColorPickerState::open(Rgb::new(255, 0, 0), false);
        hue.switch_mode(PickerMode::Hsv);
        hue.set_hue_degrees(0.0);
        hue.nudge_hue(-PICKER_HUE_STEP_DEG);
        assert_close(hue.hsv.h, 359.0, 1e-9, "hue wraps left");
        hue.set_hue_degrees(350.0);
        hue.nudge_hue(PICKER_HUE_BIG_STEP_DEG);
        assert_close(hue.hsv.h, 0.0, 1e-9, "hue wraps right");
        hue.set_hue_degrees(10.0);
        hue.nudge_hue(PICKER_HUE_PAGE_STEP_DEG);
        assert_close(hue.hsv.h, 25.0, 1e-9, "hue page step");

        // Clamp field adjustments at the containment edges.
        let mut edge = ColorPickerState::open(Rgb::new(128, 128, 128), false);
        edge.switch_mode(PickerMode::Hsv);
        edge.set_field_normalized(1.0, 0.0);
        edge.nudge_field_normalized(0.1, -0.1);
        assert_eq!(edge.hsv.s, 1.0);
        assert_eq!(edge.hsv.v, 1.0);
        edge.set_field_normalized(0.0, 1.0);
        edge.nudge_field_normalized(-0.1, 0.1);
        assert_eq!(edge.hsv.s, 0.0);
        assert_eq!(edge.hsv.v, 0.0);
    }

    #[test]
    fn hex_editing_validates_live_and_keeps_last_valid_preview() {
        let mut state = ColorPickerState::open(Rgb::new(58, 123, 213), false);
        state.hex_text.clear();
        state.hex_error = false;
        assert!(!state.push_hex_char('z'), "non-hex char rejected");
        assert!(state.push_hex_char('#'));
        for ch in "ff80".chars() {
            assert!(state.push_hex_char(ch));
        }
        assert!(state.hex_error, "partial hex keeps inline error");
        assert_eq!(state.rgb, Rgb::new(58, 123, 213), "preview keeps last valid colour");
        assert!(state.visible_error(Lang::En).is_some());

        assert!(state.push_hex_char('0'));
        assert!(state.push_hex_char('0'));
        assert_eq!(state.hex_text, "#ff8000");
        assert!(!state.hex_error);
        assert_eq!(state.rgb, Rgb::new(255, 128, 0));
        assert_eq!(state.hex_text, "#ff8000");
        // Full-length buffer rejects extra characters but keeps editing valid.
        assert!(!state.push_hex_char('a'));
        assert_eq!(state.hex_text, "#ff8000");

        assert!(state.hex_backspace());
        assert_eq!(state.hex_text, "#ff800");
        assert!(state.hex_error);
        assert_eq!(state.rgb, Rgb::new(255, 128, 0), "preview stays on last valid colour");

        state.hex_text = "ff8000".to_string();
        state.hex_edited();
        assert!(!state.hex_error);
        assert_eq!(state.rgb, Rgb::new(255, 128, 0));
        assert_eq!(state.apply_hex(), Ok("#ff8000".to_string()));
        assert_eq!(state.hex_text, "#ff8000");

        state.hex_text = "nothex".to_string();
        state.hex_edited();
        assert_eq!(state.apply_hex(), Err(PickerApplyError::InvalidHex));
        assert!(state.hex_error);
        assert_eq!(state.rgb, Rgb::new(255, 128, 0));
    }

    #[test]
    fn focus_order_and_toggle_follow_keyboard_contract() {
        assert_eq!(
            PickerFocus::ORDER,
            [
                PickerFocus::Mode,
                PickerFocus::Field,
                PickerFocus::Hue,
                PickerFocus::Hex,
                PickerFocus::Primary,
                PickerFocus::Cancel,
                PickerFocus::Close,
            ]
        );
        assert_eq!(PickerFocus::Mode.next(false), PickerFocus::Field);
        assert_eq!(PickerFocus::Field.next(false), PickerFocus::Hue);
        assert_eq!(PickerFocus::Hue.next(false), PickerFocus::Hex);
        assert_eq!(PickerFocus::Hex.next(false), PickerFocus::Primary);
        assert_eq!(PickerFocus::Primary.next(false), PickerFocus::Cancel);
        assert_eq!(PickerFocus::Cancel.next(false), PickerFocus::Close);
        assert_eq!(PickerFocus::Close.next(false), PickerFocus::Mode);
        assert_eq!(PickerFocus::Mode.next(true), PickerFocus::Close);
        assert_eq!(PickerFocus::Field.next(true), PickerFocus::Mode);
        assert_eq!(ColorPickerState::open(Rgb::new(1, 2, 3), false).focus, PickerFocus::Field);
    }

    #[test]
    fn popover_layout_fits_inside_client_and_targets_are_at_least_24px() {
        let layout = picker_layout(CLIENT_W, CLIENT_H);
        let card = layout.card;
        assert!(card.left >= 12 && card.top >= 12);
        assert!(card.right() <= CLIENT_W - 12);
        assert!(card.bottom() <= CLIENT_H - 12);
        assert!(card.width >= 480 && card.width <= 536);
        assert!(card.height >= 480 && card.height <= 520);
        assert!(
            card.bottom() <= 600,
            "popover must stay above the footer/status band"
        );

        let controls = [
            ("close", layout.close()),
            ("mode oklch", layout.mode_oklch()),
            ("mode hsv", layout.mode_hsv()),
            ("field", layout.field()),
            ("hue", layout.hue()),
            ("hex", layout.hex()),
            ("primary", layout.primary()),
            ("cancel", layout.cancel()),
        ];
        for (label, rect) in controls {
            assert!(rect.width >= 24 && rect.height >= 24, "{label} target too small");
            assert!(
                rect.left >= card.left + 8
                    && rect.top >= card.top + 8
                    && rect.right() <= card.right() - 8
                    && rect.bottom() <= card.bottom() - 8,
                "{label} must stay inside the popover card content bounds"
            );
        }

        let all_rects = [
            layout.title(),
            layout.close(),
            layout.mode_oklch(),
            layout.mode_hsv(),
            layout.field(),
            layout.field_label(),
            layout.current_label(),
            layout.current_swatch(),
            layout.new_label(),
            layout.new_swatch(),
            layout.hue(),
            layout.hue_label(),
            layout.hex_label(),
            layout.hex(),
            layout.status(),
            layout.readout_rgb(),
            layout.readout_hsl(),
            layout.readout_oklch(),
            layout.primary(),
            layout.cancel(),
        ];
        for rect in all_rects {
            assert!(
                rect.left >= card.left
                    && rect.top >= card.top
                    && rect.right() <= card.right()
                    && rect.bottom() <= card.bottom(),
                "content rect outside card: {rect:?}"
            );
        }

        let field = layout.field();
        assert!(field.width >= 240, "expressive 2D field is wide enough");
        assert!(field.height >= 160, "expressive 2D field is tall enough");
        assert_eq!(layout.primary().height, 36);
        assert!(layout.title().right() + 8 <= layout.mode_oklch().left);
        assert!(layout.mode_oklch().right() <= layout.mode_hsv().left);
        assert!(layout.mode_hsv().right() + 8 <= layout.close().left);
        assert!(layout.new_swatch().right() + 12 <= field.left);
        assert_eq!(layout.current_label().width, layout.current_swatch().width);
        assert!(layout.current_label().width >= 120, "preview labels fit EN/ES");
        assert!(layout.current_swatch().width >= 120);
        assert!(layout.current_swatch().height >= 64, "current hero block is larger");
        assert!(layout.new_swatch().height >= 64, "new hero block is larger");
        assert!(layout.current_label().bottom() <= layout.current_swatch().top);
        assert!(layout.current_swatch().bottom() <= layout.new_label().top);
        assert!(layout.new_label().bottom() <= layout.new_swatch().top);
        assert!(layout.new_swatch().bottom() <= layout.primary().top);
        assert!(
            layout.field_label().width >= 180,
            "field axis label fits without truncation"
        );
        assert!(field.bottom() <= layout.field_label().top);
        assert!(layout.field_label().bottom() <= layout.hue().top);
        assert!(layout.hue().bottom() <= layout.hex().top);
        assert!(layout.hex().right() <= card.right() - 16);
        assert!(layout.status().bottom() <= layout.readout_rgb().top);
        assert!(layout.readout_rgb().bottom() <= layout.readout_hsl().top);
        assert!(layout.readout_hsl().bottom() <= layout.readout_oklch().top);
        assert!(layout.readout_oklch().bottom() <= layout.primary().top);
        assert!(layout.primary().left >= layout.cancel().right());
        assert_eq!(layout.primary().bottom(), card.bottom() - 16);
    }

    #[test]
    fn popover_layout_clamps_inside_smaller_clients_and_hit_test_uses_same_rect() {
        for (width, height) in [(CLIENT_W, CLIENT_H), (460, 520), (400, 450)] {
            let layout = picker_layout(width, height);
            assert!(layout.card.left >= 12, "{width}x{height} left");
            assert!(layout.card.top >= 12, "{width}x{height} top");
            assert!(layout.card.right() <= width - 12, "{width}x{height} right");
            assert!(layout.card.bottom() <= height - 12, "{width}x{height} bottom");
            assert_eq!(
                picker_hit_test(&layout, layout.card.left - 1, layout.card.top),
                PickerHit::Outside
            );
            assert_eq!(
                picker_hit_test(&layout, layout.card.right(), layout.card.top),
                PickerHit::Outside
            );
            assert_eq!(
                picker_hit_test(&layout, layout.card.right() - 1, layout.card.bottom() - 1),
                PickerHit::Card
            );
            assert_eq!(
                picker_hit_test(
                    &layout,
                    layout.primary().left + 2,
                    layout.primary().top + 2,
                ),
                PickerHit::Primary
            );
            for rect in [
                layout.title(),
                layout.close(),
                layout.mode_oklch(),
                layout.mode_hsv(),
                layout.field(),
                layout.field_label(),
                layout.current_label(),
                layout.current_swatch(),
                layout.new_label(),
                layout.new_swatch(),
                layout.hue(),
                layout.hue_label(),
                layout.hex_label(),
                layout.hex(),
                layout.status(),
                layout.readout_rgb(),
                layout.readout_hsl(),
                layout.readout_oklch(),
                layout.primary(),
                layout.cancel(),
            ] {
                assert!(
                    rect.left >= layout.card.left
                        && rect.top >= layout.card.top
                        && rect.right() <= layout.card.right()
                        && rect.bottom() <= layout.card.bottom(),
                    "{width}x{height}: content outside clamped card: {rect:?}"
                );
            }
        }
    }

    #[test]
    fn popover_hit_test_maps_every_control_and_outside_click() {
        let layout = picker_layout(CLIENT_W, CLIENT_H);
        assert_eq!(picker_hit_test(&layout, -10, 100), PickerHit::Outside);
        assert_eq!(picker_hit_test(&layout, CLIENT_W + 10, 100), PickerHit::Outside);
        assert_eq!(
            picker_hit_test(&layout, layout.card.left - 1, layout.card.top),
            PickerHit::Outside
        );

        for (rect, expected) in [
            (layout.close(), PickerHit::Close),
            (layout.mode_oklch(), PickerHit::ModeOklch),
            (layout.mode_hsv(), PickerHit::ModeHsv),
            (layout.field(), PickerHit::Field),
            (layout.hue(), PickerHit::Hue),
            (layout.hex(), PickerHit::Hex),
            (layout.primary(), PickerHit::Primary),
            (layout.cancel(), PickerHit::Cancel),
        ] {
            assert_eq!(
                picker_hit_test(
                    &layout,
                    rect.left + rect.width / 2,
                    rect.top + rect.height / 2
                ),
                expected,
                "center of {rect:?}"
            );
            assert_eq!(
                picker_hit_test(&layout, rect.left, rect.top),
                expected,
                "top-left {rect:?}"
            );
        }
        assert_eq!(
            picker_hit_test(
                &layout,
                layout.current_swatch().left + 2,
                layout.current_swatch().top + 2
            ),
            PickerHit::Card
        );
    }

    #[test]
    fn initial_color_respects_seed_precedence() {
        let selected = initial_picker_color(
            Some("#112233"),
            "#445566",
            Some(Rgb::new(1, 2, 3)),
            Some("#778899"),
        );
        assert_eq!(selected, Rgb::new(0x11, 0x22, 0x33));
        assert_eq!(
            initial_picker_color(None, "#445566", Some(Rgb::new(1, 2, 3)), Some("#778899")),
            Rgb::new(0x44, 0x55, 0x66)
        );
        assert_eq!(
            initial_picker_color(None, "bad", Some(Rgb::new(1, 2, 3)), Some("#778899")),
            Rgb::new(1, 2, 3)
        );
        assert_eq!(
            initial_picker_color(None, "", None, Some("#778899")),
            Rgb::new(0x77, 0x88, 0x99)
        );
        assert_eq!(
            initial_picker_color(None, "bad", None, Some("nope")),
            PICKER_FALLBACK_RGB
        );
    }

    #[test]
    fn picker_apply_maps_add_update_and_errors_atomically() {
        let mut store = PaletteStore::defaults();
        let mut ui = PalettesUi::new(&store);

        // Add mode appends and selects the new page/colour.
        let mut add = ColorPickerState::open(Rgb::new(255, 128, 0), false);
        add.hex_text = "#ff8000".to_string();
        let outcome = apply_picker_to_palette(&mut add, &mut store, &mut ui).unwrap();
        assert_eq!(outcome, ColorPrimaryOutcome::Added(0));
        assert_eq!(store.palette_by_id("p1").unwrap().colors, vec!["#ff8000"]);
        assert_eq!(ui.selected_color, Some(0));
        assert_eq!(ui.hex_text.as_str(), "#ff8000");

        // Duplicate error leaves the store/UI unchanged and keeps picker open.
        let before_store = store.clone();
        let before_ui = ui.clone();
        let mut duplicate = ColorPickerState::open(Rgb::new(255, 128, 0), false);
        duplicate.hex_text = "#FF8000".to_string();
        let error = apply_picker_to_palette(&mut duplicate, &mut store, &mut ui).unwrap_err();
        assert_eq!(error, PickerApplyError::Palette(PaletteError::DuplicateColor));
        assert_eq!(store, before_store);
        assert_eq!(ui, before_ui);
        assert_eq!(
            picker_apply_error_text(Lang::En, &error),
            "That colour is already in this palette."
        );
        assert_eq!(
            picker_apply_error_text(Lang::Es, &error),
            "Ese color ya está en esta paleta."
        );

        // Invalid HEX keeps the current preview and reports inline.
        let mut invalid = ColorPickerState::open(Rgb::new(10, 20, 30), false);
        invalid.hex_text = "#12".to_string();
        invalid.hex_edited();
        let error = apply_picker_to_palette(&mut invalid, &mut store, &mut ui).unwrap_err();
        assert_eq!(error, PickerApplyError::InvalidHex);
        assert_eq!(invalid.rgb, Rgb::new(10, 20, 30));
        assert!(invalid.hex_error);
        assert_eq!(
            picker_apply_error_text(Lang::En, &error),
            "Invalid HEX — use #rrggbb."
        );
        assert_eq!(
            picker_apply_error_text(Lang::Es, &error),
            "HEX no válido: usa #rrggbb."
        );

        // Edit mode updates the selected tile in place and preserves selection.
        let mut edit = ColorPickerState::open(Rgb::new(255, 128, 0), true);
        edit.hex_text = "#00ff00".to_string();
        edit.hex_edited();
        let outcome = apply_picker_to_palette(&mut edit, &mut store, &mut ui).unwrap();
        assert_eq!(outcome, ColorPrimaryOutcome::Updated(0));
        assert_eq!(store.palette_by_id("p1").unwrap().colors, vec!["#00ff00"]);
        assert_eq!(ui.selected_color, Some(0));
        assert_eq!(ui.hex_text.as_str(), "#00ff00");
        assert_eq!(edit.primary_label_key(), i18n::PALETTES_APPLY_COLOR);

        // Edit mode duplicate of another existing colour keeps the original.
        assert!(store.add_color("p1", "#123456").unwrap());
        let before_store = store.clone();
        let mut edit_dup = ColorPickerState::open(Rgb::new(0, 255, 0), true);
        edit_dup.hex_text = "#123456".to_string();
        edit_dup.hex_edited();
        let error = apply_picker_to_palette(&mut edit_dup, &mut store, &mut ui).unwrap_err();
        assert_eq!(error, PickerApplyError::Palette(PaletteError::DuplicateColor));
        assert_eq!(store, before_store);
    }

    #[test]
    fn picker_apply_maps_cap_and_out_of_range_errors() {
        let colors: Vec<String> = (0..64).map(|index| format!("#{index:06x}")).collect();
        let mut store = PaletteStore::defaults();
        store.palettes.truncate(1);
        store.palettes[0].colors = colors;
        store.active = Some("p1".to_string());
        let mut ui = PalettesUi::new(&store);

        let mut picker = ColorPickerState::open(Rgb::new(255, 0, 0), false);
        picker.hex_text = "#ff0000".to_string();
        picker.hex_edited();
        let error = apply_picker_to_palette(&mut picker, &mut store, &mut ui).unwrap_err();
        assert_eq!(error, PickerApplyError::Palette(PaletteError::TooManyColors));
        assert_eq!(
            picker_apply_error_text(Lang::En, &error),
            "This palette already has 64 colours."
        );
        assert_eq!(store.palette_by_id("p1").unwrap().colors.len(), 64);

        let mut edit = ColorPickerState::open(Rgb::new(0, 0, 0), true);
        edit.hex_text = "#123456".to_string();
        edit.hex_edited();
        ui.selected_color = Some(999);
        let error = apply_picker_to_palette(&mut edit, &mut store, &mut ui).unwrap_err();
        assert_eq!(error, PickerApplyError::Palette(PaletteError::OutOfRange));
    }
}

//! Native UI component kit: tokens, state→style resolution, AA surfaces and
//! pure geometry helpers shared by the custom-drawn settings window.
//!
//! Shapes are painted through `raster::Canvas` (coverage anti-aliasing);
//! callers paint text/icons on top from the returned layout/rects.

use crate::color::Rgb;
use crate::icons::{Icon, IconSize};
use crate::look::SettingsPalette;
use crate::raster::Canvas;

pub const SPACE_4: i32 = 4;
pub const SPACE_8: i32 = 8;
pub const SPACE_12: i32 = 12;
pub const SPACE_16: i32 = 16;
pub const RADIUS_6: i32 = 6;
pub const RADIUS_10: i32 = 10;
pub const RADIUS_14: i32 = 14;
pub const RADIUS_18: i32 = 18;
pub const RADIUS_20: i32 = 20;
pub const RADIUS_24: i32 = 24;
pub const RADIUS_28: i32 = 28;
pub const FOCUS_RING_WIDTH: i32 = 2;
pub const FOCUS_HALO_WIDTH: i32 = 2;
pub const MIN_TARGET: i32 = 24;
pub const BUTTON_HEIGHT_SM: i32 = 26;
pub const BUTTON_HEIGHT_MD: i32 = 30;
pub const ICON_SIZE_SM: u16 = 16;
pub const ICON_SIZE_MD: u16 = 20;
pub const ICON_SIZE_LG: u16 = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UiRect {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
}

impl UiRect {
    pub const fn new(left: i32, top: i32, width: i32, height: i32) -> Self {
        Self {
            left,
            top,
            width,
            height,
        }
    }

    pub const fn right(&self) -> i32 {
        self.left + self.width
    }

    pub const fn bottom(&self) -> i32 {
        self.top + self.height
    }

    pub const fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right() && y >= self.top && y < self.bottom()
    }

    pub const fn inflated(&self, by: i32) -> Self {
        Self::new(
            self.left - by,
            self.top - by,
            self.width + by * 2,
            self.height + by * 2,
        )
    }

    pub const fn inset(&self, by: i32) -> Self {
        self.inflated(-by)
    }

    pub const fn centered_in(&self, width: i32, height: i32) -> Self {
        Self::new(
            self.left + (self.width - width) / 2,
            self.top + (self.height - height) / 2,
            width,
            height,
        )
    }
}

/// Semantic colour tokens derived from `look::SettingsPalette`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiTheme {
    pub window: Rgb,
    pub card: Rgb,
    pub surface_low: Rgb,
    pub surface_high: Rgb,
    pub surface_highest: Rgb,
    pub text: Rgb,
    pub muted: Rgb,
    pub control: Rgb,
    pub control_text: Rgb,
    pub hover: Rgb,
    pub pressed: Rgb,
    pub border: Rgb,
    pub card_border: Rgb,
    pub accent: Rgb,
    pub accent_soft: Rgb,
    pub accent_text: Rgb,
    pub danger: Rgb,
    pub error: Rgb,
    pub disabled_border: Rgb,
    pub disabled_text: Rgb,
}

impl UiTheme {
    pub fn from_palette(palette: &SettingsPalette) -> Self {
        Self {
            window: palette.window_bg,
            card: palette.card_bg,
            surface_low: palette.surface_low,
            surface_high: palette.surface_high,
            surface_highest: palette.surface_highest,
            text: palette.text,
            muted: palette.muted_text,
            control: palette.control_bg,
            control_text: palette.control_text,
            hover: palette.hover_bg,
            pressed: palette.pressed_bg,
            border: palette.border,
            card_border: palette.card_border,
            accent: palette.accent,
            accent_soft: palette.accent_soft,
            accent_text: palette.accent_text,
            danger: palette.error,
            error: palette.error,
            disabled_border: palette.disabled_border,
            disabled_text: palette.disabled_text,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ControlState {
    pub hovered: bool,
    pub pressed: bool,
    pub focused: bool,
    pub disabled: bool,
    pub selected: bool,
    pub armed: bool,
}

impl ControlState {
    pub const fn normal() -> Self {
        Self {
            hovered: false,
            pressed: false,
            focused: false,
            disabled: false,
            selected: false,
            armed: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SurfaceStyle {
    pub fill: Rgb,
    pub border: Option<(Rgb, i32)>,
    pub text: Rgb,
    pub icon: Rgb,
    pub radius: i32,
    pub focus_halo: Option<Rgb>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Ghost,
    Danger,
    IconOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ButtonLayout {
    pub content: UiRect,
    pub leading_icon: Option<UiRect>,
    pub trailing_icon: Option<UiRect>,
    pub label: Option<UiRect>,
    pub icon_size: IconSize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SwitchStyle {
    pub track: SurfaceStyle,
    pub knob: UiRect,
    pub knob_color: Rgb,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeKind {
    Target,
    Neutral,
    Danger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BadgeStyle {
    pub fill: Option<Rgb>,
    pub border: Option<(Rgb, i32)>,
    pub text: Rgb,
    pub radius: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwatchTileKind {
    History,
    Palette,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SwatchTileStyle {
    pub surface: SurfaceStyle,
    pub swatch_border: Rgb,
    pub label: Rgb,
    pub swatch_radius: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TextFieldState {
    pub focused: bool,
    pub hovered: bool,
    pub pressed: bool,
    pub disabled: bool,
    pub invalid: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextFieldStyle {
    pub surface: SurfaceStyle,
    pub text: Rgb,
    pub placeholder: Rgb,
    pub caret: Rgb,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextFieldLayout {
    pub text_rect: UiRect,
    pub caret_left: i32,
    pub caret_top: i32,
    pub caret_height: i32,
    pub caret_max_right: i32,
}

/// Resolves a complete button surface style for a variant and state.
pub fn resolve_button_style(
    theme: &UiTheme,
    variant: ButtonVariant,
    state: ControlState,
) -> SurfaceStyle {
    let radius = RADIUS_18;
    if state.disabled {
        return SurfaceStyle {
            fill: theme.control,
            border: Some((theme.disabled_border, 1)),
            text: theme.disabled_text,
            icon: theme.disabled_text,
            radius,
            focus_halo: None,
        };
    }
    let danger = matches!(variant, ButtonVariant::Danger) || state.armed;
    if danger {
        let fill = if state.pressed {
            theme.pressed
        } else if state.hovered {
            theme.hover
        } else {
            theme.control
        };
        return SurfaceStyle {
            fill,
            border: Some((theme.danger, 2)),
            text: theme.danger,
            icon: theme.danger,
            radius,
            focus_halo: if state.focused { Some(theme.accent) } else { None },
        };
    }
    match variant {
        ButtonVariant::Primary => SurfaceStyle {
            fill: theme.accent,
            border: Some((
                if state.focused {
                    theme.accent_text
                } else {
                    theme.accent
                },
                if state.focused { 2 } else { 1 },
            )),
            text: theme.accent_text,
            icon: theme.accent_text,
            radius,
            focus_halo: if state.focused { Some(theme.accent) } else { None },
        },
        ButtonVariant::Ghost => SurfaceStyle {
            fill: if state.pressed {
                theme.pressed
            } else if state.hovered {
                theme.hover
            } else {
                theme.card
            },
            border: if state.focused {
                Some((theme.accent, 2))
            } else {
                None
            },
            text: theme.control_text,
            icon: theme.control_text,
            radius,
            focus_halo: None,
        },
        ButtonVariant::Secondary | ButtonVariant::IconOnly => {
            let fill = if state.pressed {
                theme.pressed
            } else if state.hovered {
                theme.hover
            } else {
                theme.control
            };
            let border = if state.focused {
                Some((theme.accent, 2))
            } else if state.hovered {
                Some((theme.accent, 1))
            } else {
                Some((theme.border, 1))
            };
            SurfaceStyle {
                fill,
                border,
                text: theme.control_text,
                icon: theme.control_text,
                radius,
                focus_halo: None,
            }
        }
        ButtonVariant::Danger => unreachable!(),
    }
}

/// Paints a surface style (optional focus halo, fill and border) onto a canvas.
pub fn paint_surface(canvas: &mut Canvas, rect: UiRect, style: &SurfaceStyle) {
    if let Some(halo) = style.focus_halo {
        let halo_rect = rect.inflated(FOCUS_HALO_WIDTH);
        canvas.fill_round_rect(
            halo_rect.left,
            halo_rect.top,
            halo_rect.width,
            halo_rect.height,
            style.radius + FOCUS_HALO_WIDTH,
            halo,
            None,
        );
    }
    canvas.fill_round_rect(
        rect.left,
        rect.top,
        rect.width,
        rect.height,
        style.radius,
        style.fill,
        style.border,
    );
}

/// Computes the content/icon/label rectangles for a button of `variant`.
pub fn button_layout(
    rect: UiRect,
    variant: ButtonVariant,
    leading: bool,
    trailing: bool,
) -> ButtonLayout {
    let icon_size = icon_size_for_target(rect);
    if matches!(variant, ButtonVariant::IconOnly) {
        let icon = centered_icon_rect(rect, icon_size);
        return ButtonLayout {
            content: icon,
            leading_icon: Some(icon),
            trailing_icon: None,
            label: None,
            icon_size,
        };
    }
    let icon_px = i32::from(icon_size.pixels());
    let has_icon = leading || trailing;
    let compact = rect.height <= 28;
    let tight = rect.width <= 112;
    let pad = if !has_icon {
        0
    } else if compact || tight {
        6
    } else {
        10
    };
    let gap = if compact || tight { 4 } else { 6 };
    let content = UiRect::new(
        rect.left + pad,
        rect.top,
        (rect.width - pad * 2).max(0),
        rect.height,
    );
    let icon_top = rect.top + (rect.height - icon_px) / 2;
    let leading_icon = leading.then(|| UiRect::new(content.left, icon_top, icon_px, icon_px));
    let trailing_icon = trailing.then(|| {
        UiRect::new(content.right() - icon_px, icon_top, icon_px, icon_px)
    });
    let label_left = content.left
        + if leading {
            icon_px + gap
        } else {
            0
        };
    let label_right = content.right()
        - if trailing {
            icon_px + gap
        } else {
            0
        };
    let label = Some(UiRect::new(
        label_left,
        content.top,
        (label_right - label_left).max(0),
        content.height,
    ));
    ButtonLayout {
        content,
        leading_icon,
        trailing_icon,
        label,
        icon_size,
    }
}

/// Picks the nearest embedded icon size for an interactive target.
pub fn icon_size_for_target(rect: UiRect) -> IconSize {
    let shortest = rect.width.min(rect.height);
    if shortest >= 56 {
        IconSize::Px24
    } else if shortest >= 40 {
        IconSize::Px20
    } else {
        IconSize::Px16
    }
}

/// Centres an icon-sized rectangle inside `rect`.
pub fn centered_icon_rect(rect: UiRect, size: IconSize) -> UiRect {
    let pixels = i32::from(size.pixels());
    rect.centered_in(pixels, pixels)
}

/// Resolves the row highlight used around a full-row control (switch rows).
pub fn resolve_row_highlight(theme: &UiTheme, state: ControlState) -> Option<SurfaceStyle> {
    if !(state.focused || state.hovered || state.pressed) {
        return None;
    }
    let fill = if state.pressed {
        theme.pressed
    } else if state.hovered && !state.focused {
        theme.hover
    } else {
        theme.accent_soft
    };
    Some(SurfaceStyle {
        fill,
        border: if state.focused {
            Some((theme.accent, FOCUS_RING_WIDTH))
        } else {
            None
        },
        text: theme.control_text,
        icon: theme.control_text,
        radius: RADIUS_18,
        focus_halo: None,
    })
}

/// Knob rectangle inside a switch track for the on/off state.
pub fn switch_knob_rect(track: UiRect, on: bool) -> UiRect {
    let inset = 4;
    let knob = (track.height - inset * 2).max(12);
    let x = if on {
        track.right() - inset - knob
    } else {
        track.left + inset
    };
    let y = track.top + (track.height - knob) / 2;
    UiRect::new(x, y, knob, knob)
}

/// Resolves a switch track + knob style.
pub fn resolve_switch_style(
    theme: &UiTheme,
    track: UiRect,
    on: bool,
    state: ControlState,
) -> SwitchStyle {
    let radius = track.height / 2;
    let knob = switch_knob_rect(track, on);
    if state.disabled {
        return SwitchStyle {
            track: SurfaceStyle {
                fill: theme.control,
                border: Some((theme.disabled_border, 1)),
                text: theme.disabled_text,
                icon: theme.disabled_text,
                radius,
                focus_halo: None,
            },
            knob,
            knob_color: theme.disabled_text,
        };
    }
    let fill = if on {
        theme.accent
    } else if state.pressed {
        theme.pressed
    } else if state.hovered {
        theme.hover
    } else {
        theme.surface_highest
    };
    let border = if on || state.focused || state.hovered {
        Some((theme.accent, if state.focused { 2 } else { 1 }))
    } else {
        Some((theme.border, 1))
    };
    SwitchStyle {
        track: SurfaceStyle {
            fill,
            border,
            text: if on { theme.accent_text } else { theme.control_text },
            icon: if on { theme.accent_text } else { theme.control_text },
            radius,
            focus_halo: None,
        },
        knob,
        knob_color: if on { theme.accent_text } else { theme.muted },
    }
}

/// Paints a switch track and knob onto the canvas.
pub fn paint_switch(
    canvas: &mut Canvas,
    theme: &UiTheme,
    track: UiRect,
    on: bool,
    state: ControlState,
) -> SwitchStyle {
    let style = resolve_switch_style(theme, track, on, state);
    paint_surface(canvas, track, &style.track);
    canvas.fill_ellipse(
        style.knob.left,
        style.knob.top,
        style.knob.width,
        style.knob.height,
        style.knob_color,
        Some((style.knob_color, 1)),
    );
    style
}

/// Resolves one segment of a segmented control / tab strip.
pub fn resolve_segment_style(
    theme: &UiTheme,
    selected: bool,
    state: ControlState,
) -> SurfaceStyle {
    let radius = RADIUS_18;
    if state.disabled {
        return SurfaceStyle {
            fill: theme.control,
            border: Some((theme.disabled_border, 1)),
            text: theme.disabled_text,
            icon: theme.disabled_text,
            radius,
            focus_halo: None,
        };
    }
    let fill = if selected {
        theme.accent
    } else if state.pressed {
        theme.pressed
    } else if state.hovered {
        theme.hover
    } else {
        theme.control
    };
    let border = if state.focused {
        Some((
            if selected {
                theme.accent_text
            } else {
                theme.accent
            },
            2,
        ))
    } else if selected || state.hovered {
        Some((theme.accent, 1))
    } else {
        None
    };
    let idle_text = if state.hovered || state.pressed {
        theme.text
    } else {
        theme.muted
    };
    SurfaceStyle {
        fill,
        border,
        text: if selected { theme.accent_text } else { idle_text },
        icon: if selected { theme.accent_text } else { idle_text },
        radius,
        focus_halo: if state.focused && selected {
            Some(theme.accent)
        } else {
            None
        },
    }
}

/// Resolves a selectable chip (e.g. palette chip in the palette list).
pub fn resolve_chip_style(
    theme: &UiTheme,
    selected: bool,
    state: ControlState,
) -> SurfaceStyle {
    let radius = RADIUS_14;
    if state.disabled {
        return SurfaceStyle {
            fill: theme.control,
            border: Some((theme.disabled_border, 1)),
            text: theme.disabled_text,
            icon: theme.disabled_text,
            radius,
            focus_halo: None,
        };
    }
    let fill = if selected {
        theme.accent_soft
    } else if state.pressed {
        theme.pressed
    } else if state.hovered {
        theme.hover
    } else {
        theme.control
    };
    let border = if state.focused || selected {
        Some((theme.accent, 2))
    } else if state.hovered || state.pressed {
        Some((theme.accent, 1))
    } else {
        Some((theme.border, 1))
    };
    SurfaceStyle {
        fill,
        border,
        text: theme.text,
        icon: theme.text,
        radius,
        focus_halo: None,
    }
}

/// Resolves a small non-interactive badge (target pill, count, role).
pub fn resolve_badge_style(theme: &UiTheme, kind: BadgeKind) -> BadgeStyle {
    match kind {
        BadgeKind::Target => BadgeStyle {
            fill: Some(theme.accent),
            border: None,
            text: theme.accent_text,
            radius: 7,
        },
        BadgeKind::Neutral => BadgeStyle {
            fill: None,
            border: None,
            text: theme.muted,
            radius: 7,
        },
        BadgeKind::Danger => BadgeStyle {
            fill: Some(theme.error),
            border: None,
            text: crate::look::contrast_text(theme.error),
            radius: 7,
        },
    }
}

/// Paints a badge background into the canvas; callers draw its label.
pub fn paint_badge(canvas: &mut Canvas, rect: UiRect, style: &BadgeStyle) {
    if let Some(fill) = style.fill {
        canvas.fill_round_rect(
            rect.left,
            rect.top,
            rect.width,
            rect.height,
            style.radius,
            fill,
            style.border,
        );
    }
}

/// Resolves a swatch tile style for history tiles or palette colour tiles.
pub fn resolve_swatch_tile_style(
    theme: &UiTheme,
    kind: SwatchTileKind,
    state: ControlState,
) -> SwatchTileStyle {
    if state.disabled {
        return SwatchTileStyle {
            surface: SurfaceStyle {
                fill: theme.control,
                border: Some((theme.disabled_border, 1)),
                text: theme.disabled_text,
                icon: theme.disabled_text,
                radius: RADIUS_14,
                focus_halo: None,
            },
            swatch_border: theme.disabled_border,
            label: theme.disabled_text,
            swatch_radius: RADIUS_6,
        };
    }
    match kind {
        SwatchTileKind::History => {
            let fill = if state.pressed {
                theme.pressed
            } else if state.hovered {
                theme.hover
            } else {
                theme.control
            };
            let border = if state.focused {
                Some((theme.accent, 2))
            } else if state.hovered || state.pressed {
                Some((theme.accent, 1))
            } else {
                Some((theme.border, 1))
            };
            SwatchTileStyle {
                surface: SurfaceStyle {
                    fill,
                    border,
                    text: theme.text,
                    icon: theme.text,
                    radius: RADIUS_14,
                    focus_halo: None,
                },
                swatch_border: theme.border,
                label: theme.text,
                swatch_radius: RADIUS_6,
            }
        }
        SwatchTileKind::Palette => {
            let fill = if state.selected {
                theme.accent_soft
            } else if state.pressed {
                theme.pressed
            } else if state.hovered {
                theme.hover
            } else {
                theme.control
            };
            let border = if state.focused || state.selected {
                Some((theme.accent, 2))
            } else if state.hovered || state.pressed {
                Some((theme.accent, 1))
            } else {
                Some((theme.border, 1))
            };
            let label = if state.selected {
                theme.text
            } else {
                theme.muted
            };
            SwatchTileStyle {
                surface: SurfaceStyle {
                    fill,
                    border,
                    text: label,
                    icon: label,
                    radius: RADIUS_14,
                    focus_halo: None,
                },
                swatch_border: theme.border,
                label,
                swatch_radius: RADIUS_6,
            }
        }
    }
}

/// Paints the tile background and its inner colour swatch.
pub fn paint_swatch_tile(
    canvas: &mut Canvas,
    tile: UiRect,
    swatch: UiRect,
    swatch_color: Rgb,
    style: &SwatchTileStyle,
) {
    paint_surface(canvas, tile, &style.surface);
    canvas.fill_round_rect(
        swatch.left,
        swatch.top,
        swatch.width,
        swatch.height,
        style.swatch_radius,
        swatch_color,
        Some((style.swatch_border, 1)),
    );
}

/// Resolves a text field surface (focus ring, hover, disabled, invalid).
pub fn resolve_text_field_style(theme: &UiTheme, state: TextFieldState) -> TextFieldStyle {
    let radius = RADIUS_14;
    if state.disabled {
        return TextFieldStyle {
            surface: SurfaceStyle {
                fill: theme.control,
                border: Some((theme.disabled_border, 1)),
                text: theme.muted,
                icon: theme.muted,
                radius,
                focus_halo: None,
            },
            text: theme.muted,
            placeholder: theme.muted,
            caret: theme.muted,
        };
    }
    let fill = if state.pressed {
        theme.pressed
    } else if state.hovered {
        theme.hover
    } else {
        theme.control
    };
    let border = if state.invalid {
        Some((theme.error, 2))
    } else if state.focused {
        Some((theme.accent, 2))
    } else if state.hovered || state.pressed {
        Some((theme.accent, 1))
    } else {
        Some((theme.border, 1))
    };
    let focus_halo = if state.focused {
        Some(if state.invalid {
            theme.error
        } else {
            theme.accent
        })
    } else {
        None
    };
    TextFieldStyle {
        surface: SurfaceStyle {
            fill,
            border,
            text: theme.text,
            icon: theme.text,
            radius,
            focus_halo,
        },
        text: theme.text,
        placeholder: theme.muted,
        caret: if state.invalid {
            theme.error
        } else {
            theme.accent
        },
    }
}

/// Paints the text field surface into the canvas.
pub fn paint_text_field(canvas: &mut Canvas, rect: UiRect, style: &TextFieldStyle) {
    paint_surface(canvas, rect, &style.surface);
}

/// Shared text/caret layout for single-line text fields.
pub fn text_field_layout(rect: UiRect) -> TextFieldLayout {
    TextFieldLayout {
        text_rect: UiRect::new(rect.left + 10, rect.top, (rect.width - 20).max(0), rect.height),
        caret_left: rect.left + 10,
        caret_top: rect.top + 7,
        caret_height: (rect.height - 14).max(0),
        caret_max_right: rect.right() - 8,
    }
}

/// Semantic status line colour (existing footer status behaviour).
pub fn status_line_color(theme: &UiTheme, is_error: bool) -> Rgb {
    if is_error { theme.error } else { theme.accent }
}

/// Surface style for a transient toast/status card.
pub fn resolve_toast_style(theme: &UiTheme, is_error: bool) -> SurfaceStyle {
    let color = if is_error { theme.error } else { theme.accent };
    SurfaceStyle {
        fill: theme.card,
        border: Some((color, 1)),
        text: if is_error { theme.error } else { theme.text },
        icon: color,
        radius: RADIUS_10,
        focus_halo: None,
    }
}

/// Draws an icon into `rect` using the kit's target icon-size rule.
pub fn paint_icon(canvas: &mut Canvas, icon: Icon, size: IconSize, rect: UiRect, tint: Rgb) {
    let target = centered_icon_rect(rect, size);
    crate::icons::draw_icon(canvas, icon, size, target.left, target.top, tint);
}

/// Paints a rotated rounded-rectangle tile with AA coverage (expressive logo tile).
#[allow(clippy::too_many_arguments)]
pub fn paint_tilted_round_rect(
    canvas: &mut Canvas,
    center_x: i32,
    center_y: i32,
    width: i32,
    height: i32,
    radius: i32,
    angle_deg: f32,
    fill: Rgb,
    border: Option<(Rgb, i32)>,
) {
    if width <= 0 || height <= 0 {
        return;
    }
    let half_width = width as f32 / 2.0;
    let half_height = height as f32 / 2.0;
    let radius = (radius.max(0) as f32)
        .min(half_width)
        .min(half_height);
    let (sin, cos) = angle_deg.to_radians().sin_cos();
    let reach = (half_width.max(half_height) + 2.0).ceil() as i32;
    let x_start = (center_x - reach).max(0);
    let x_end = (center_x + reach).min(canvas.width());
    let y_start = (center_y - reach).max(0);
    let y_end = (center_y + reach).min(canvas.height());
    for y in y_start..y_end {
        for x in x_start..x_end {
            let dx = x as f32 + 0.5 - center_x as f32;
            let dy = y as f32 + 0.5 - center_y as f32;
            let local_x = dx * cos + dy * sin;
            let local_y = -dx * sin + dy * cos;
            let qx = local_x.abs() - (half_width - radius);
            let qy = local_y.abs() - (half_height - radius);
            let outside = (qx.max(0.0) * qx.max(0.0) + qy.max(0.0) * qy.max(0.0)).sqrt();
            let inside = qx.max(qy).min(0.0);
            let distance = outside + inside - radius;
            let outer = (0.5 - distance).clamp(0.0, 1.0);
            if outer <= 0.0 {
                continue;
            }
            match border {
                Some((border_color, border_width)) if border_width > 0 => {
                    canvas.blend_pixel(x, y, border_color, outer);
                    let inner = (0.5 - (distance + border_width as f32)).clamp(0.0, 1.0);
                    canvas.blend_pixel(x, y, fill, inner);
                }
                _ => canvas.blend_pixel(x, y, fill, outer),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::{Theme, resolve_settings_palette};

    fn light_theme() -> UiTheme {
        UiTheme::from_palette(&resolve_settings_palette(Theme::Light, false, None))
    }

    #[test]
    fn ui_rect_geometry_helpers() {
        let rect = UiRect::new(10, 20, 60, 30);
        assert_eq!(rect.right(), 70);
        assert_eq!(rect.bottom(), 50);
        assert!(rect.contains(10, 20));
        assert!(rect.contains(69, 49));
        assert!(!rect.contains(70, 49));
        assert!(!rect.contains(69, 50));
        assert_eq!(rect.inflated(2), UiRect::new(8, 18, 64, 34));
        assert_eq!(rect.inset(2), UiRect::new(12, 22, 56, 26));
        assert_eq!(rect.centered_in(16, 16), UiRect::new(32, 27, 16, 16));
    }

    #[test]
    fn theme_maps_semantic_tokens() {
        let palette = resolve_settings_palette(Theme::Light, false, None);
        let theme = UiTheme::from_palette(&palette);
        assert_eq!(theme.window, palette.window_bg);
        assert_eq!(theme.card, palette.card_bg);
        assert_eq!(theme.text, palette.text);
        assert_eq!(theme.muted, palette.muted_text);
        assert_eq!(theme.control, palette.control_bg);
        assert_eq!(theme.hover, palette.hover_bg);
        assert_eq!(theme.pressed, palette.pressed_bg);
        assert_eq!(theme.accent, palette.accent);
        assert_eq!(theme.accent_soft, palette.accent_soft);
        assert_eq!(theme.accent_text, palette.accent_text);
        assert_eq!(theme.danger, palette.error);
        assert_eq!(theme.disabled_border, palette.disabled_border);
        assert_eq!(theme.disabled_text, palette.disabled_text);
    }

    #[test]
    fn button_styles_cover_variants_and_states() {
        let theme = light_theme();
        let primary = resolve_button_style(&theme, ButtonVariant::Primary, ControlState::normal());
        assert_eq!(primary.fill, theme.accent);
        assert_eq!(primary.radius, RADIUS_18);
        assert_eq!(primary.text, theme.accent_text);
        assert_eq!(primary.icon, theme.accent_text);
        assert_eq!(primary.border, Some((theme.accent, 1)));
        assert_eq!(primary.focus_halo, None);

        let focused_primary = resolve_button_style(
            &theme,
            ButtonVariant::Primary,
            ControlState {
                focused: true,
                ..ControlState::normal()
            },
        );
        assert_eq!(focused_primary.focus_halo, Some(theme.accent));
        assert_eq!(focused_primary.border, Some((theme.accent_text, 2)));

        let secondary =
            resolve_button_style(&theme, ButtonVariant::Secondary, ControlState::normal());
        assert_eq!(secondary.fill, theme.control);
        assert_eq!(secondary.text, theme.control_text);
        assert_eq!(secondary.border, Some((theme.border, 1)));
        let hovered = resolve_button_style(
            &theme,
            ButtonVariant::Secondary,
            ControlState {
                hovered: true,
                ..ControlState::normal()
            },
        );
        assert_eq!(hovered.fill, theme.hover);
        assert_eq!(hovered.border, Some((theme.accent, 1)));
        let pressed = resolve_button_style(
            &theme,
            ButtonVariant::Secondary,
            ControlState {
                pressed: true,
                ..ControlState::normal()
            },
        );
        assert_eq!(pressed.fill, theme.pressed);
        let focused_secondary = resolve_button_style(
            &theme,
            ButtonVariant::Secondary,
            ControlState {
                focused: true,
                ..ControlState::normal()
            },
        );
        assert_eq!(focused_secondary.border, Some((theme.accent, 2)));
        assert_eq!(focused_secondary.focus_halo, None);

        let ghost = resolve_button_style(&theme, ButtonVariant::Ghost, ControlState::normal());
        assert_eq!(ghost.fill, theme.card);
        assert_eq!(ghost.border, None);
        let ghost_hover = resolve_button_style(
            &theme,
            ButtonVariant::Ghost,
            ControlState {
                hovered: true,
                ..ControlState::normal()
            },
        );
        assert_eq!(ghost_hover.fill, theme.hover);
        assert_eq!(ghost_hover.border, None);

        let danger = resolve_button_style(&theme, ButtonVariant::Danger, ControlState::normal());
        assert_eq!(danger.fill, theme.control);
        assert_eq!(danger.border, Some((theme.danger, 2)));
        assert_eq!(danger.text, theme.danger);
        assert_eq!(danger.icon, theme.danger);
        let armed = resolve_button_style(
            &theme,
            ButtonVariant::Secondary,
            ControlState {
                armed: true,
                ..ControlState::normal()
            },
        );
        assert_eq!(armed.border, Some((theme.danger, 2)));
        assert_eq!(armed.text, theme.danger);
        let focused_danger = resolve_button_style(
            &theme,
            ButtonVariant::Danger,
            ControlState {
                focused: true,
                ..ControlState::normal()
            },
        );
        assert_eq!(focused_danger.focus_halo, Some(theme.accent));

        for variant in [
            ButtonVariant::Primary,
            ButtonVariant::Secondary,
            ButtonVariant::Ghost,
            ButtonVariant::Danger,
            ButtonVariant::IconOnly,
        ] {
            let disabled = resolve_button_style(
                &theme,
                variant,
                ControlState {
                    disabled: true,
                    ..ControlState::normal()
                },
            );
            assert_eq!(disabled.fill, theme.control);
            assert_eq!(disabled.border, Some((theme.disabled_border, 1)));
            assert_eq!(disabled.text, theme.disabled_text);
            assert_eq!(disabled.icon, theme.disabled_text);
            assert_eq!(disabled.focus_halo, None);
        }
    }

    #[test]
    fn button_layout_places_icons_and_labels() {
        let rect = UiRect::new(10, 20, 150, 30);
        let layout = button_layout(rect, ButtonVariant::Secondary, true, true);
        assert_eq!(layout.icon_size, IconSize::Px16);
        let leading = layout.leading_icon.unwrap();
        let trailing = layout.trailing_icon.unwrap();
        let label = layout.label.unwrap();
        assert!(leading.left >= rect.left);
        assert!(leading.right() <= rect.right());
        assert!(trailing.right() <= rect.right());
        assert_eq!(leading.top, rect.top + (rect.height - 16) / 2);
        assert_eq!(trailing.top, leading.top);
        assert!(leading.right() <= label.left);
        assert!(label.right() <= trailing.left);
        assert!(label.height > 0);

        let only_leading = button_layout(rect, ButtonVariant::Secondary, true, false);
        assert!(only_leading.leading_icon.is_some());
        assert!(only_leading.trailing_icon.is_none());
        assert_eq!(only_leading.label.unwrap().right(), only_leading.content.right());

        let plain = button_layout(rect, ButtonVariant::Secondary, false, false);
        assert!(plain.leading_icon.is_none());
        assert!(plain.trailing_icon.is_none());
        assert_eq!(plain.label.unwrap(), plain.content);

        let icon_button = button_layout(
            UiRect::new(0, 0, 30, 24),
            ButtonVariant::IconOnly,
            true,
            false,
        );
        let icon = icon_button.leading_icon.unwrap();
        assert_eq!(icon.width, 16);
        assert_eq!(icon.height, 16);
        assert_eq!(icon, UiRect::new(7, 4, 16, 16));
        assert!(icon_button.label.is_none());
        assert_eq!(
            icon_size_for_target(UiRect::new(0, 0, 44, 44)),
            IconSize::Px20
        );
        assert_eq!(
            icon_size_for_target(UiRect::new(0, 0, 60, 60)),
            IconSize::Px24
        );
        assert_eq!(
            centered_icon_rect(UiRect::new(4, 4, 30, 24), IconSize::Px16),
            UiRect::new(11, 8, 16, 16)
        );
    }

    #[test]
    fn switch_geometry_preserves_track_and_knob() {
        let theme = light_theme();
        let track = UiRect::new(44, 354, 48, 28);
        let off = resolve_switch_style(&theme, track, false, ControlState::normal());
        assert_eq!(off.knob, UiRect::new(48, 358, 20, 20));
        assert_eq!(off.track.fill, theme.surface_highest);
        assert_eq!(off.track.border, Some((theme.border, 1)));
        assert_eq!(off.knob_color, theme.muted);

        let on = resolve_switch_style(&theme, track, true, ControlState::normal());
        assert_eq!(on.knob, UiRect::new(68, 358, 20, 20));
        assert_eq!(on.track.fill, theme.accent);
        assert_eq!(on.track.border, Some((theme.accent, 1)));
        assert_eq!(on.knob_color, theme.accent_text);
        assert_eq!(switch_knob_rect(track, true), on.knob);

        let focused = resolve_switch_style(
            &theme,
            track,
            false,
            ControlState {
                focused: true,
                ..ControlState::normal()
            },
        );
        assert_eq!(focused.track.border, Some((theme.accent, 2)));
        let hovered = resolve_switch_style(
            &theme,
            track,
            false,
            ControlState {
                hovered: true,
                ..ControlState::normal()
            },
        );
        assert_eq!(hovered.track.fill, theme.hover);
        assert_eq!(hovered.track.border, Some((theme.accent, 1)));
        let pressed = resolve_switch_style(
            &theme,
            track,
            false,
            ControlState {
                pressed: true,
                ..ControlState::normal()
            },
        );
        assert_eq!(pressed.track.fill, theme.pressed);
        let disabled = resolve_switch_style(
            &theme,
            track,
            true,
            ControlState {
                disabled: true,
                ..ControlState::normal()
            },
        );
        assert_eq!(disabled.track.fill, theme.control);
        assert_eq!(
            disabled.track.border,
            Some((theme.disabled_border, 1))
        );

        let mut canvas = Canvas::transparent(track.width, track.height);
        let painted = paint_switch(&mut canvas, &theme, UiRect::new(0, 0, 48, 28), true, ControlState::normal());
        assert_eq!(painted.track.fill, theme.accent);
        assert_eq!(canvas.pixel(24, 14).unwrap()[3], 255);
    }

    #[test]
    fn row_highlight_follows_focus_hover_and_press() {
        let theme = light_theme();
        assert!(resolve_row_highlight(&theme, ControlState::normal()).is_none());
        let focused = resolve_row_highlight(
            &theme,
            ControlState {
                focused: true,
                ..ControlState::normal()
            },
        )
        .unwrap();
        assert_eq!(focused.fill, theme.accent_soft);
        assert_eq!(focused.border, Some((theme.accent, 2)));
        assert_eq!(focused.focus_halo, None);
        let hovered = resolve_row_highlight(
            &theme,
            ControlState {
                hovered: true,
                ..ControlState::normal()
            },
        )
        .unwrap();
        assert_eq!(hovered.fill, theme.hover);
        assert_eq!(hovered.border, None);
        let pressed = resolve_row_highlight(
            &theme,
            ControlState {
                pressed: true,
                hovered: true,
                ..ControlState::normal()
            },
        )
        .unwrap();
        assert_eq!(pressed.fill, theme.pressed);
    }

    #[test]
    fn segmented_and_chip_styles_select_and_focus() {
        let theme = light_theme();
        let selected = resolve_segment_style(&theme, true, ControlState::normal());
        assert_eq!(selected.fill, theme.accent);
        assert_eq!(selected.text, theme.accent_text);
        assert_eq!(selected.border, Some((theme.accent, 1)));
        assert_eq!(selected.radius, RADIUS_18);
        let focused_selected = resolve_segment_style(
            &theme,
            true,
            ControlState {
                focused: true,
                ..ControlState::normal()
            },
        );
        assert_eq!(focused_selected.focus_halo, Some(theme.accent));
        assert_eq!(focused_selected.border, Some((theme.accent_text, 2)));
        let focused = resolve_segment_style(
            &theme,
            false,
            ControlState {
                focused: true,
                ..ControlState::normal()
            },
        );
        assert_eq!(focused.focus_halo, None);
        assert_eq!(focused.border, Some((theme.accent, 2)));
        assert_eq!(focused.fill, theme.control);
        let hovered = resolve_segment_style(
            &theme,
            false,
            ControlState {
                hovered: true,
                ..ControlState::normal()
            },
        );
        assert_eq!(hovered.fill, theme.hover);
        assert_eq!(hovered.border, Some((theme.accent, 1)));
        let pressed = resolve_segment_style(
            &theme,
            false,
            ControlState {
                pressed: true,
                ..ControlState::normal()
            },
        );
        assert_eq!(pressed.fill, theme.pressed);

        let chip_selected = resolve_chip_style(&theme, true, ControlState::normal());
        assert_eq!(chip_selected.fill, theme.accent_soft);
        assert_eq!(chip_selected.border, Some((theme.accent, 2)));
        assert_eq!(chip_selected.radius, RADIUS_14);
        let chip_focused = resolve_chip_style(
            &theme,
            true,
            ControlState {
                focused: true,
                ..ControlState::normal()
            },
        );
        assert_eq!(chip_focused.border, Some((theme.accent, 2)));
        let chip_hover = resolve_chip_style(
            &theme,
            false,
            ControlState {
                hovered: true,
                ..ControlState::normal()
            },
        );
        assert_eq!(chip_hover.fill, theme.hover);
        assert_eq!(chip_hover.border, Some((theme.accent, 1)));

        let target = resolve_badge_style(&theme, BadgeKind::Target);
        assert_eq!(target.fill, Some(theme.accent));
        assert_eq!(target.text, theme.accent_text);
        assert_eq!(target.border, None);
        let neutral = resolve_badge_style(&theme, BadgeKind::Neutral);
        assert_eq!(neutral.fill, None);
        assert_eq!(neutral.text, theme.muted);
    }

    #[test]
    fn swatch_tile_styles_and_paint() {
        let theme = light_theme();
        let history = resolve_swatch_tile_style(
            &theme,
            SwatchTileKind::History,
            ControlState::normal(),
        );
        assert_eq!(history.surface.fill, theme.control);
        assert_eq!(history.surface.border, Some((theme.border, 1)));
        assert_eq!(history.label, theme.text);
        assert_eq!(history.swatch_border, theme.border);
        let focused_history = resolve_swatch_tile_style(
            &theme,
            SwatchTileKind::History,
            ControlState {
                focused: true,
                ..ControlState::normal()
            },
        );
        assert_eq!(focused_history.surface.border, Some((theme.accent, 2)));
        let hovered_history = resolve_swatch_tile_style(
            &theme,
            SwatchTileKind::History,
            ControlState {
                hovered: true,
                ..ControlState::normal()
            },
        );
        assert_eq!(hovered_history.surface.fill, theme.hover);
        assert_eq!(hovered_history.surface.border, Some((theme.accent, 1)));

        let palette = resolve_swatch_tile_style(
            &theme,
            SwatchTileKind::Palette,
            ControlState {
                selected: true,
                ..ControlState::normal()
            },
        );
        assert_eq!(palette.surface.fill, theme.accent_soft);
        assert_eq!(palette.surface.border, Some((theme.accent, 2)));
        assert_eq!(palette.label, theme.text);
        let unselected = resolve_swatch_tile_style(
            &theme,
            SwatchTileKind::Palette,
            ControlState::normal(),
        );
        assert_eq!(unselected.label, theme.muted);
        assert_eq!(unselected.surface.border, Some((theme.border, 1)));
        let disabled = resolve_swatch_tile_style(
            &theme,
            SwatchTileKind::History,
            ControlState {
                disabled: true,
                ..ControlState::normal()
            },
        );
        assert_eq!(disabled.surface.border, Some((theme.disabled_border, 1)));
        assert_eq!(disabled.label, theme.disabled_text);

        let tile = UiRect::new(0, 0, 55, 30);
        let swatch = UiRect::new(5, 3, 45, 12);
        let mut canvas = Canvas::new(55, 30, theme.window);
        paint_swatch_tile(
            &mut canvas,
            tile,
            swatch,
            Rgb::new(255, 0, 0),
            &unselected,
        );
        assert_eq!(canvas.pixel(27, 9).unwrap(), [0, 0, 255, 255]);
        assert_eq!(canvas.pixel(1, 1).unwrap()[0], theme.window.b);
    }

    #[test]
    fn text_field_styles_layout_and_paint() {
        let theme = light_theme();
        let default = resolve_text_field_style(&theme, TextFieldState::default());
        assert_eq!(default.surface.fill, theme.control);
        assert_eq!(default.surface.border, Some((theme.border, 1)));
        assert_eq!(default.text, theme.text);
        assert_eq!(default.placeholder, theme.muted);
        assert_eq!(default.caret, theme.accent);
        assert_eq!(default.surface.radius, RADIUS_14);

        let focused = resolve_text_field_style(
            &theme,
            TextFieldState {
                focused: true,
                ..TextFieldState::default()
            },
        );
        assert_eq!(focused.surface.border, Some((theme.accent, 2)));
        assert_eq!(focused.surface.focus_halo, Some(theme.accent));
        let hovered = resolve_text_field_style(
            &theme,
            TextFieldState {
                hovered: true,
                ..TextFieldState::default()
            },
        );
        assert_eq!(hovered.surface.fill, theme.hover);
        assert_eq!(hovered.surface.border, Some((theme.accent, 1)));
        let invalid = resolve_text_field_style(
            &theme,
            TextFieldState {
                invalid: true,
                ..TextFieldState::default()
            },
        );
        assert_eq!(invalid.surface.border, Some((theme.error, 2)));
        assert_eq!(invalid.caret, theme.error);
        let disabled = resolve_text_field_style(
            &theme,
            TextFieldState {
                disabled: true,
                ..TextFieldState::default()
            },
        );
        assert_eq!(disabled.surface.fill, theme.control);
        assert_eq!(disabled.surface.border, Some((theme.disabled_border, 1)));
        assert_eq!(disabled.text, theme.muted);
        assert_eq!(disabled.caret, theme.muted);
        assert_eq!(disabled.surface.focus_halo, None);

        let rect = UiRect::new(44, 528, 140, 30);
        let layout = text_field_layout(rect);
        assert_eq!(layout.text_rect, UiRect::new(54, 528, 120, 30));
        assert_eq!(layout.caret_left, 54);
        assert_eq!(layout.caret_top, 535);
        assert_eq!(layout.caret_height, 16);
        assert_eq!(layout.caret_max_right, rect.right() - 8);

        let mut canvas = Canvas::new(140, 30, theme.window);
        paint_text_field(&mut canvas, UiRect::new(0, 0, 140, 30), &default);
        assert_eq!(canvas.pixel(70, 15).unwrap()[3], 255);
        assert_eq!(canvas.pixel(70, 15).unwrap()[0], theme.control.b);
    }

    #[test]
    fn status_helpers_and_toast_styles() {
        let theme = light_theme();
        assert_eq!(status_line_color(&theme, false), theme.accent);
        assert_eq!(status_line_color(&theme, true), theme.error);
        let info = resolve_toast_style(&theme, false);
        assert_eq!(info.fill, theme.card);
        assert_eq!(info.border, Some((theme.accent, 1)));
        assert_eq!(info.text, theme.text);
        let error = resolve_toast_style(&theme, true);
        assert_eq!(error.fill, theme.card);
        assert_eq!(error.border, Some((theme.error, 1)));
        assert_eq!(error.text, theme.error);
        let mut canvas = Canvas::new(80, 24, theme.window);
        paint_badge(
            &mut canvas,
            UiRect::new(2, 2, 40, 14),
            &resolve_badge_style(&theme, BadgeKind::Target),
        );
        assert_eq!(canvas.pixel(20, 8).unwrap()[0], theme.accent.b);
    }

    #[test]
    fn tilted_logo_tile_paints_aa_inside_its_bounds() {
        let theme = light_theme();
        let background = theme.window;
        let mut canvas = Canvas::new(80, 80, background);
        let fill = theme.accent;
        paint_tilted_round_rect(
            &mut canvas,
            40,
            40,
            44,
            44,
            15,
            -5.0,
            fill,
            Some((theme.border, 1)),
        );
        assert_ne!(canvas.pixel(40, 40).unwrap(), [background.b, background.g, background.r, 255]);
        assert_eq!(canvas.pixel(2, 2).unwrap(), [background.b, background.g, background.r, 255]);
        assert_eq!(canvas.pixel(77, 77).unwrap(), [background.b, background.g, background.r, 255]);
    }

    #[test]
    fn paint_icon_uses_center_and_bounds() {
        let theme = light_theme();
        let mut canvas = Canvas::transparent(30, 24);
        paint_icon(
            &mut canvas,
            Icon::Check,
            IconSize::Px16,
            UiRect::new(0, 0, 30, 24),
            theme.accent,
        );
        assert!(
            (0..24).any(|y| (0..30).any(|x| canvas.pixel(x, y).unwrap()[3] > 0)),
            "icon paints inside its target rect"
        );
    }
}

//! Tabler outline icon subset (MIT) embedded as 8-bit alpha masks.
//!
//! The masks live in `assets/icons/masks/<name>-<size>.alpha`, generated from
//! the vendored SVGs in `assets/icons/tabler/` by `tools/render_icons.ps1`.
//! Each file is raw row-major top-down alpha coverage (`size * size` bytes,
//! no header); icons are tinted at runtime into the AA raster canvas.

use crate::color::Rgb;
use crate::raster::Canvas;

/// Available raster sizes for the vendored masks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconSize {
    Px16,
    Px20,
    Px24,
}

impl IconSize {
    pub const ALL: [IconSize; 3] = [IconSize::Px16, IconSize::Px20, IconSize::Px24];

    pub const fn pixels(self) -> u16 {
        match self {
            IconSize::Px16 => 16,
            IconSize::Px20 => 20,
            IconSize::Px24 => 24,
        }
    }

    pub const fn from_pixels(pixels: u16) -> Option<Self> {
        match pixels {
            16 => Some(IconSize::Px16),
            20 => Some(IconSize::Px20),
            24 => Some(IconSize::Px24),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Icon {
    Palette,
    ColorPicker,
    ColorSwatch,
    Copy,
    CopyCheck,
    Plus,
    Edit,
    Trash,
    Check,
    X,
    ChevronLeft,
    ChevronRight,
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    ArrowDown,
    History,
    Settings,
    Contrast,
    Droplet,
    Sun,
    Moon,
}

impl Icon {
    pub const ALL: [Icon; 22] = [
        Icon::Palette,
        Icon::ColorPicker,
        Icon::ColorSwatch,
        Icon::Copy,
        Icon::CopyCheck,
        Icon::Plus,
        Icon::Edit,
        Icon::Trash,
        Icon::Check,
        Icon::X,
        Icon::ChevronLeft,
        Icon::ChevronRight,
        Icon::ArrowLeft,
        Icon::ArrowRight,
        Icon::ArrowUp,
        Icon::ArrowDown,
        Icon::History,
        Icon::Settings,
        Icon::Contrast,
        Icon::Droplet,
        Icon::Sun,
        Icon::Moon,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Icon::Palette => "palette",
            Icon::ColorPicker => "color-picker",
            Icon::ColorSwatch => "color-swatch",
            Icon::Copy => "copy",
            Icon::CopyCheck => "copy-check",
            Icon::Plus => "plus",
            Icon::Edit => "edit",
            Icon::Trash => "trash",
            Icon::Check => "check",
            Icon::X => "x",
            Icon::ChevronLeft => "chevron-left",
            Icon::ChevronRight => "chevron-right",
            Icon::ArrowLeft => "arrow-left",
            Icon::ArrowRight => "arrow-right",
            Icon::ArrowUp => "arrow-up",
            Icon::ArrowDown => "arrow-down",
            Icon::History => "history",
            Icon::Settings => "settings",
            Icon::Contrast => "contrast",
            Icon::Droplet => "droplet",
            Icon::Sun => "sun",
            Icon::Moon => "moon",
        }
    }

    /// Raw alpha mask for `size` (`size * size` bytes, row-major top-down).
    pub fn mask(self, size: IconSize) -> &'static [u8] {
        macro_rules! masks {
            ($slug:literal) => {
                match size {
                    IconSize::Px16 => &include_bytes!(concat!(
                        "../assets/icons/masks/",
                        $slug,
                        "-16.alpha"
                    ))[..],
                    IconSize::Px20 => &include_bytes!(concat!(
                        "../assets/icons/masks/",
                        $slug,
                        "-20.alpha"
                    ))[..],
                    IconSize::Px24 => &include_bytes!(concat!(
                        "../assets/icons/masks/",
                        $slug,
                        "-24.alpha"
                    ))[..],
                }
            };
        }
        match self {
            Icon::Palette => masks!("palette"),
            Icon::ColorPicker => masks!("color-picker"),
            Icon::ColorSwatch => masks!("color-swatch"),
            Icon::Copy => masks!("copy"),
            Icon::CopyCheck => masks!("copy-check"),
            Icon::Plus => masks!("plus"),
            Icon::Edit => masks!("edit"),
            Icon::Trash => masks!("trash"),
            Icon::Check => masks!("check"),
            Icon::X => masks!("x"),
            Icon::ChevronLeft => masks!("chevron-left"),
            Icon::ChevronRight => masks!("chevron-right"),
            Icon::ArrowLeft => masks!("arrow-left"),
            Icon::ArrowRight => masks!("arrow-right"),
            Icon::ArrowUp => masks!("arrow-up"),
            Icon::ArrowDown => masks!("arrow-down"),
            Icon::History => masks!("history"),
            Icon::Settings => masks!("settings"),
            Icon::Contrast => masks!("contrast"),
            Icon::Droplet => masks!("droplet"),
            Icon::Sun => masks!("sun"),
            Icon::Moon => masks!("moon"),
        }
    }
}

/// Draws a tinted icon at `(left, top)` into the canvas (clipped by bounds).
pub fn draw_icon(
    canvas: &mut Canvas,
    icon: Icon,
    size: IconSize,
    left: i32,
    top: i32,
    tint: Rgb,
) {
    let pixels = i32::from(size.pixels());
    canvas.draw_alpha_mask(left, top, pixels, pixels, icon.mask(size), tint);
}

/// Draws a tinted icon centred inside `rect`.
#[allow(clippy::too_many_arguments)]
pub fn draw_icon_centered(
    canvas: &mut Canvas,
    icon: Icon,
    size: IconSize,
    rect_left: i32,
    rect_top: i32,
    rect_width: i32,
    rect_height: i32,
    tint: Rgb,
) {
    let pixels = i32::from(size.pixels());
    let left = rect_left + (rect_width - pixels) / 2;
    let top = rect_top + (rect_height - pixels) / 2;
    draw_icon(canvas, icon, size, left, top, tint);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_has_valid_alpha_masks_for_all_sizes() {
        for icon in Icon::ALL {
            for size in IconSize::ALL {
                let pixels = usize::from(size.pixels());
                let mask = icon.mask(size);
                assert_eq!(
                    mask.len(),
                    pixels * pixels,
                    "{} at {}px has wrong mask length",
                    icon.name(),
                    pixels
                );
                let corners = [0, pixels - 1, (pixels - 1) * pixels, pixels * pixels - 1];
                for corner in corners {
                    assert_eq!(
                        mask[corner], 0,
                        "{} at {}px corner {corner} must be transparent",
                        icon.name(),
                        pixels
                    );
                }
                let covered = mask.iter().filter(|&&alpha| alpha >= 16).count();
                assert!(
                    covered >= 12,
                    "{} at {}px mask is empty ({covered} pixels)",
                    icon.name(),
                    pixels
                );
                assert!(
                    mask.iter().any(|&alpha| (16..=239).contains(&alpha)),
                    "{} at {}px mask should keep anti-aliased edges",
                    icon.name(),
                    pixels
                );
                assert!(
                    mask.iter().any(|&alpha| alpha >= 128),
                    "{} at {}px mask should have strong stroke coverage",
                    icon.name(),
                    pixels
                );
            }
        }
    }

    #[test]
    fn icon_draw_tints_mask_into_canvas_and_clips() {
        let tint = Rgb::new(10, 20, 30);
        let mut canvas = Canvas::transparent(16, 16);
        draw_icon(&mut canvas, Icon::Plus, IconSize::Px16, 0, 0, tint);
        let mask = Icon::Plus.mask(IconSize::Px16);
        for y in 0..16 {
            for x in 0..16 {
                let alpha = mask[y * 16 + x];
                let pixel = canvas.pixel(x as i32, y as i32).unwrap();
                if alpha == 0 {
                    assert_eq!(pixel[3], 0, "({x},{y}) should stay transparent");
                } else {
                    assert_eq!(pixel[0], tint.b);
                    assert_eq!(pixel[1], tint.g);
                    assert_eq!(pixel[2], tint.r);
                    assert_eq!(pixel[3], alpha);
                }
            }
        }
        // Clipping: drawing partly off-canvas must not panic and should paint
        // the visible overlap.
        let mut clipped = Canvas::transparent(8, 8);
        draw_icon(&mut clipped, Icon::Plus, IconSize::Px16, -4, -4, tint);
        assert!(
            (0..8).any(|y| (0..8).any(|x| clipped.pixel(x, y).unwrap()[3] > 0)),
            "clipped icon should still paint visible pixels"
        );
        // Centring helper places a 16px icon in a 30x24 target.
        let mut centered = Canvas::transparent(30, 24);
        draw_icon_centered(
            &mut centered,
            Icon::Plus,
            IconSize::Px16,
            0,
            0,
            30,
            24,
            tint,
        );
        let mut visible = Vec::new();
        for y in 0..24 {
            for x in 0..30 {
                if centered.pixel(x, y).unwrap()[3] > 0 {
                    visible.push((x, y));
                }
            }
        }
        assert!(!visible.is_empty());
        let min_x = visible.iter().map(|(x, _)| *x).min().unwrap();
        let max_x = visible.iter().map(|(x, _)| *x).max().unwrap();
        assert!(min_x >= 7 && max_x < 23, "centred horizontally: {min_x}..{max_x}");
    }
}

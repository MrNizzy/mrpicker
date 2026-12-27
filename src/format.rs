//! Clipboard color formats (HEX, RGB, HSL).

use crate::color::{Rgb, rgb_to_hsl};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColorFormat {
    #[default]
    Hex,
    Rgb,
    Hsl,
}

impl ColorFormat {
    pub const ALL: [ColorFormat; 3] = [ColorFormat::Hex, ColorFormat::Rgb, ColorFormat::Hsl];

    pub const fn as_str(self) -> &'static str {
        match self {
            ColorFormat::Hex => "hex",
            ColorFormat::Rgb => "rgb",
            ColorFormat::Hsl => "hsl",
        }
    }

    pub fn from_id(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "hex" => Some(ColorFormat::Hex),
            "rgb" => Some(ColorFormat::Rgb),
            "hsl" => Some(ColorFormat::Hsl),
            _ => None,
        }
    }
}

pub fn format_color(rgb: Rgb, format: ColorFormat) -> String {
    match format {
        ColorFormat::Hex => rgb.to_hex(),
        ColorFormat::Rgb => format!("rgb({}, {}, {})", rgb.r, rgb.g, rgb.b),
        ColorFormat::Hsl => {
            let hsl = rgb_to_hsl(rgb);
            format!("hsl({}, {}%, {}%)", hsl.h, hsl.s, hsl.l)
        }
    }
}

/// Sample values shown in the settings window for each built-in format.
pub fn format_samples(rgb: Rgb) -> [(ColorFormat, String); 3] {
    ColorFormat::ALL.map(|format| (format, format_color(rgb, format)))
}

/// Parses a stored palette colour and formats it with `format`. Returns
/// `None` for invalid stored values.
pub fn format_palette_color(hex: &str, format: ColorFormat) -> Option<(Rgb, String)> {
    let rgb = crate::color::parse_hex(hex)?;
    Some((rgb, format_color(rgb, format)))
}

/// Overlay info-bar text: the main value in the configured format plus an
/// optional secondary `#rrggbb` line when the main format is RGB or HSL.
pub fn format_overlay_value(rgb: Rgb, format: ColorFormat) -> (String, Option<String>) {
    let primary = format_color(rgb, format);
    let secondary = match format {
        ColorFormat::Hex => None,
        ColorFormat::Rgb | ColorFormat::Hsl => Some(rgb.to_hex()),
    };
    (primary, secondary)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_format_is_hex() {
        assert_eq!(ColorFormat::default(), ColorFormat::Hex);
        assert_eq!(ColorFormat::Hex.as_str(), "hex");
    }

    #[test]
    fn format_ids_roundtrip_and_reject_unknown() {
        for format in ColorFormat::ALL {
            assert_eq!(ColorFormat::from_id(format.as_str()), Some(format));
        }
        assert_eq!(ColorFormat::from_id(" HEX "), Some(ColorFormat::Hex));
        assert_eq!(ColorFormat::from_id("Rgb"), Some(ColorFormat::Rgb));
        assert_eq!(ColorFormat::from_id("hsl"), Some(ColorFormat::Hsl));
        assert_eq!(ColorFormat::from_id(""), None);
        assert_eq!(ColorFormat::from_id("hsv"), None);
        assert_eq!(ColorFormat::from_id("hexadecimal"), None);
    }

    #[test]
    fn formats_black_white_and_spec_example() {
        assert_eq!(format_color(Rgb::new(0, 0, 0), ColorFormat::Hex), "#000000");
        assert_eq!(format_color(Rgb::new(0, 0, 0), ColorFormat::Rgb), "rgb(0, 0, 0)");
        assert_eq!(format_color(Rgb::new(0, 0, 0), ColorFormat::Hsl), "hsl(0, 0%, 0%)");

        assert_eq!(
            format_color(Rgb::new(255, 255, 255), ColorFormat::Hex),
            "#ffffff"
        );
        assert_eq!(
            format_color(Rgb::new(255, 255, 255), ColorFormat::Rgb),
            "rgb(255, 255, 255)"
        );
        assert_eq!(
            format_color(Rgb::new(255, 255, 255), ColorFormat::Hsl),
            "hsl(0, 0%, 100%)"
        );
    }

    #[test]
    fn formats_primaries_and_hsl_spacing() {
        let color = Rgb::new(255, 128, 0);
        assert_eq!(format_color(color, ColorFormat::Hex), "#ff8000");
        assert_eq!(format_color(color, ColorFormat::Rgb), "rgb(255, 128, 0)");
        assert_eq!(
            format_color(color, ColorFormat::Hsl),
            "hsl(30, 100%, 50%)"
        );

        let spec = Rgb::new(53, 51, 49);
        assert_eq!(format_color(spec, ColorFormat::Hex), "#353331");
        assert_eq!(format_color(spec, ColorFormat::Rgb), "rgb(53, 51, 49)");
        assert_eq!(format_color(spec, ColorFormat::Hsl), "hsl(30, 4%, 20%)");
    }

    #[test]
    fn palette_colors_format_in_every_configured_format() {
        assert_eq!(
            format_palette_color("#ff8000", ColorFormat::Hex),
            Some((Rgb::new(255, 128, 0), "#ff8000".to_string()))
        );
        assert_eq!(
            format_palette_color("#ff8000", ColorFormat::Rgb),
            Some((Rgb::new(255, 128, 0), "rgb(255, 128, 0)".to_string()))
        );
        assert_eq!(
            format_palette_color("#ff8000", ColorFormat::Hsl),
            Some((Rgb::new(255, 128, 0), "hsl(30, 100%, 50%)".to_string()))
        );
        assert_eq!(format_palette_color("bogus", ColorFormat::Hex), None);
    }

    #[test]
    fn overlay_value_keeps_hex_primary_and_adds_secondary_hex_for_rgb_and_hsl() {
        let color = Rgb::new(255, 128, 0);
        assert_eq!(
            format_overlay_value(color, ColorFormat::Hex),
            ("#ff8000".to_string(), None)
        );
        assert_eq!(
            format_overlay_value(color, ColorFormat::Rgb),
            ("rgb(255, 128, 0)".to_string(), Some("#ff8000".to_string()))
        );
        assert_eq!(
            format_overlay_value(color, ColorFormat::Hsl),
            ("hsl(30, 100%, 50%)".to_string(), Some("#ff8000".to_string()))
        );
    }

    #[test]
    fn format_samples_cover_every_built_in_format_in_order() {
        let sample = Rgb::new(58, 123, 213);
        let samples = format_samples(sample);
        assert_eq!(samples[0], (ColorFormat::Hex, "#3a7bd5".to_string()));
        assert_eq!(samples[1], (ColorFormat::Rgb, "rgb(58, 123, 213)".to_string()));
        assert_eq!(
            samples[2],
            (
                ColorFormat::Hsl,
                format_color(sample, ColorFormat::Hsl)
            )
        );
        assert_eq!(
            samples.iter().map(|(format, _)| *format).collect::<Vec<_>>(),
            ColorFormat::ALL.to_vec()
        );
        let other = format_samples(Rgb::new(0, 0, 0));
        assert_eq!(other[0].1, "#000000");
        assert_ne!(samples, other);
    }
}

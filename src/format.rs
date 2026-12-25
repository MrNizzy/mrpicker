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
}

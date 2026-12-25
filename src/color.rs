//! RGB color values, hex parsing and RGB<->HSL conversions.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// Integer HSL representation: hue in degrees (`0..=359`), saturation and
/// lightness in percent (`0..=100`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Hsl {
    pub h: u16,
    pub s: u8,
    pub l: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Lowercase `#rrggbb` as used by the overlay label and HEX format.
    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

/// Parses `#rrggbb` or bare `rrggbb` (case-insensitive, surrounding whitespace
/// ignored). Anything else is rejected.
pub fn parse_hex(input: &str) -> Option<Rgb> {
    let trimmed = input.trim();
    let body = trimmed.strip_prefix('#').unwrap_or(trimmed);
    if body.len() != 6 || !body.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let parse = |part: &str| u8::from_str_radix(part, 16).ok();
    Some(Rgb::new(
        parse(&body[0..2])?,
        parse(&body[2..4])?,
        parse(&body[4..6])?,
    ))
}

pub fn rgb_to_hsl(rgb: Rgb) -> Hsl {
    let r = f64::from(rgb.r) / 255.0;
    let g = f64::from(rgb.g) / 255.0;
    let b = f64::from(rgb.b) / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    let delta = max - min;
    let (h, s) = if delta == 0.0 {
        (0.0, 0.0)
    } else {
        let denominator = 1.0 - (2.0 * l - 1.0).abs();
        let s = if denominator == 0.0 {
            0.0
        } else {
            delta / denominator
        };
        let sector = if max == r {
            ((g - b) / delta) % 6.0
        } else if max == g {
            (b - r) / delta + 2.0
        } else {
            (r - g) / delta + 4.0
        };
        let mut h = sector * 60.0;
        if h < 0.0 {
            h += 360.0;
        }
        (h, s)
    };
    let rounded_h = h.round().rem_euclid(360.0) as u16 % 360;
    Hsl {
        h: rounded_h,
        s: (s * 100.0).round().clamp(0.0, 100.0) as u8,
        l: (l * 100.0).round().clamp(0.0, 100.0) as u8,
    }
}

pub fn hsl_to_rgb(hsl: Hsl) -> Rgb {
    let h = f64::from(hsl.h % 360);
    let s = f64::from(hsl.s.min(100)) / 100.0;
    let l = f64::from(hsl.l.min(100)) / 100.0;
    if s == 0.0 {
        let value = (l * 255.0).round().clamp(0.0, 255.0) as u8;
        return Rgb::new(value, value, value);
    }
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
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
    let m = l - c / 2.0;
    let to_u8 = |value: f64| ((value + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    Rgb::new(to_u8(r1), to_u8(g1), to_u8(b1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_uses_lowercase_and_zero_padding() {
        assert_eq!(Rgb::new(0, 0, 0).to_hex(), "#000000");
        assert_eq!(Rgb::new(255, 255, 255).to_hex(), "#ffffff");
        assert_eq!(Rgb::new(1, 2, 3).to_hex(), "#010203");
        assert_eq!(Rgb::new(255, 0, 10).to_hex(), "#ff000a");
    }

    #[test]
    fn parse_hex_accepts_hash_bare_and_mixed_case() {
        assert_eq!(parse_hex("#ff8800"), Some(Rgb::new(255, 136, 0)));
        assert_eq!(parse_hex("ff8800"), Some(Rgb::new(255, 136, 0)));
        assert_eq!(parse_hex("  #A0B1C2  "), Some(Rgb::new(160, 177, 194)));
        assert_eq!(parse_hex("000000"), Some(Rgb::new(0, 0, 0)));
        assert_eq!(parse_hex("#FFFFFF"), Some(Rgb::new(255, 255, 255)));
    }

    #[test]
    fn parse_hex_rejects_malformed_values() {
        for bad in [
            "", "#", "000", "#000", "0000", "0000000", "#0000000", "##000000", "00000g",
            "0x0000", "ff 8800", "#ff-800",
        ] {
            assert_eq!(parse_hex(bad), None, "input={bad:?}");
        }
    }

    #[test]
    fn rgb_to_hsl_handles_black_white_primaries_and_grays() {
        assert_eq!(rgb_to_hsl(Rgb::new(0, 0, 0)), Hsl { h: 0, s: 0, l: 0 });
        assert_eq!(
            rgb_to_hsl(Rgb::new(255, 255, 255)),
            Hsl { h: 0, s: 0, l: 100 }
        );
        assert_eq!(rgb_to_hsl(Rgb::new(255, 0, 0)), Hsl { h: 0, s: 100, l: 50 });
        assert_eq!(rgb_to_hsl(Rgb::new(0, 255, 0)), Hsl { h: 120, s: 100, l: 50 });
        assert_eq!(rgb_to_hsl(Rgb::new(0, 0, 255)), Hsl { h: 240, s: 100, l: 50 });
        assert_eq!(rgb_to_hsl(Rgb::new(255, 255, 0)), Hsl { h: 60, s: 100, l: 50 });
        assert_eq!(rgb_to_hsl(Rgb::new(0, 255, 255)), Hsl { h: 180, s: 100, l: 50 });
        assert_eq!(rgb_to_hsl(Rgb::new(255, 0, 255)), Hsl { h: 300, s: 100, l: 50 });
        assert_eq!(rgb_to_hsl(Rgb::new(128, 128, 128)), Hsl { h: 0, s: 0, l: 50 });
        assert_eq!(rgb_to_hsl(Rgb::new(51, 51, 51)), Hsl { h: 0, s: 0, l: 20 });
        assert_eq!(rgb_to_hsl(Rgb::new(100, 100, 100)), Hsl { h: 0, s: 0, l: 39 });
    }

    #[test]
    fn rgb_to_hsl_rounds_to_integer_degrees_and_percentages() {
        // The example from the spec: hsl(30, 4%, 20%).
        assert_eq!(rgb_to_hsl(Rgb::new(53, 51, 49)), Hsl { h: 30, s: 4, l: 20 });
        assert_eq!(rgb_to_hsl(Rgb::new(255, 128, 0)), Hsl { h: 30, s: 100, l: 50 });
        assert_eq!(rgb_to_hsl(Rgb::new(204, 153, 102)), Hsl { h: 30, s: 50, l: 60 });
        assert_eq!(rgb_to_hsl(Rgb::new(64, 128, 192)), Hsl { h: 210, s: 50, l: 50 });
    }

    #[test]
    fn hsl_to_rgb_converts_primaries_grays_and_spec_example() {
        assert_eq!(hsl_to_rgb(Hsl { h: 0, s: 100, l: 50 }), Rgb::new(255, 0, 0));
        assert_eq!(hsl_to_rgb(Hsl { h: 120, s: 100, l: 50 }), Rgb::new(0, 255, 0));
        assert_eq!(hsl_to_rgb(Hsl { h: 240, s: 100, l: 50 }), Rgb::new(0, 0, 255));
        assert_eq!(hsl_to_rgb(Hsl { h: 0, s: 0, l: 0 }), Rgb::new(0, 0, 0));
        assert_eq!(
            hsl_to_rgb(Hsl { h: 0, s: 0, l: 100 }),
            Rgb::new(255, 255, 255)
        );
        assert_eq!(hsl_to_rgb(Hsl { h: 0, s: 0, l: 50 }), Rgb::new(128, 128, 128));
        assert_eq!(hsl_to_rgb(Hsl { h: 30, s: 4, l: 20 }), Rgb::new(53, 51, 49));
        assert_eq!(
            hsl_to_rgb(Hsl { h: 390, s: 100, l: 50 }),
            Rgb::new(255, 128, 0),
            "hue wraps modulo 360"
        );
        assert_eq!(
            hsl_to_rgb(Hsl { h: 0, s: 0, l: 250 }),
            Rgb::new(255, 255, 255),
            "lightness clamps to 100%"
        );
    }

    #[test]
    fn rgb_hsl_rgb_roundtrips_within_one_step() {
        for rgb in [
            Rgb::new(0, 0, 0),
            Rgb::new(255, 255, 255),
            Rgb::new(255, 0, 0),
            Rgb::new(0, 255, 0),
            Rgb::new(0, 0, 255),
            Rgb::new(128, 128, 128),
            Rgb::new(51, 51, 51),
            Rgb::new(255, 128, 0),
            Rgb::new(204, 153, 102),
            Rgb::new(64, 128, 192),
            Rgb::new(53, 51, 49),
            Rgb::new(100, 100, 100),
            Rgb::new(30, 30, 30),
        ] {
            let back = hsl_to_rgb(rgb_to_hsl(rgb));
            assert!(back.r.abs_diff(rgb.r) <= 1, "{rgb:?} -> {back:?}");
            assert!(back.g.abs_diff(rgb.g) <= 1, "{rgb:?} -> {back:?}");
            assert!(back.b.abs_diff(rgb.b) <= 1, "{rgb:?} -> {back:?}");
        }
    }
}

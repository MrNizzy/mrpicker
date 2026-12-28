//! Deterministic colour-harmony engine for mrpicker.
//!
//! # Conversions
//! Uses f64 internally for precision and standard OKLab matrices from
//! Björn Ottosson, "A perceptual color space for image processing" (2020),
//! following CSS Color 4. sRGB transfer functions are the standard piecewise
//! IEC 61966-2-1 curves.
//!
//! # Gamut mapping
//! OKLCH -> sRGB uses chroma reduction: at fixed `L` and `h`, binary-search
//! the largest in-gamut chroma (CSS Color 4 style, deltaEOK-free). This keeps
//! hue and lightness stable instead of clipping RGB channels.
//!
//! # WCAG
//! Relative luminance uses sRGB linearisation with coefficients
//! 0.2126 / 0.7152 / 0.0722. Contrast ratios are in `[1, 21]`; helpers cover
//! WCAG 2.2 AA text (>= 4.5), AA large/UI (>= 3.0) and AAA text (>= 7.0).
//!
//! # Harmony
//! Token lists are pure, deterministic and sRGB 8-bit (same capture model as
//! the rest of mrpicker). Hex strings reuse `color::Rgb::to_hex`, always
//! lowercase `#rrggbb`.

use crate::color::Rgb;

/// OKLab coordinates (`L` lightness, `a` green-red, `b` blue-yellow).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Oklab {
    pub l: f64,
    pub a: f64,
    pub b: f64,
}

/// OKLCH cylindrical coordinates (`L` lightness, `C` chroma, `h` hue degrees).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Oklch {
    pub l: f64,
    pub c: f64,
    pub h: f64,
}

/// Chroma below this is treated as neutral (hue undefined) in OKLCH.
pub const NEUTRAL_CHROMA_EPSILON: f64 = 1e-6;

/// WCAG 2.2 AA normal text minimum contrast ratio.
pub const WCAG_AA_TEXT_MIN: f64 = 4.5;
/// WCAG 2.2 AA large text / non-text UI minimum contrast ratio.
pub const WCAG_AA_LARGE_UI_MIN: f64 = 3.0;
/// WCAG 2.2 AAA normal text minimum contrast ratio.
pub const WCAG_AAA_TEXT_MIN: f64 = 7.0;

/// Documented lightness stops for [`HarmonyScheme::TonalRamp`]
/// (Material-inspired 95/80/60/40/20/10).
pub const TONAL_LIGHTNESS_STOPS: [f64; 6] = [0.95, 0.80, 0.60, 0.40, 0.20, 0.10];
/// Lightness stops for the low-chroma neutrals of
/// [`HarmonyScheme::NeutralAccent`].
pub const NEUTRAL_LIGHTNESS_STOPS: [f64; 4] = [0.96, 0.82, 0.62, 0.35];
/// Fixed low chroma used for neutral steps (derived hue, near-neutral).
pub const NEUTRAL_CHROMA: f64 = 0.015;

/// Convert an sRGB `Rgb` into linear light channels in `[0, 1]`.
pub fn srgb_to_linear(rgb: Rgb) -> [f64; 3] {
    fn channel(value: u8) -> f64 {
        let c = f64::from(value) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }
    [channel(rgb.r), channel(rgb.g), channel(rgb.b)]
}

/// Convert linear light channels (clamped to `[0, 1]`) back into sRGB `Rgb`.
pub fn linear_to_srgb(linear: [f64; 3]) -> Rgb {
    fn channel(value: f64) -> u8 {
        let v = if value.is_finite() {
            value.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let encoded = if v <= 0.0031308 {
            12.92 * v
        } else {
            1.055 * v.powf(1.0 / 2.4) - 0.055
        };
        (encoded * 255.0).round().clamp(0.0, 255.0) as u8
    }
    Rgb::new(
        channel(linear[0]),
        channel(linear[1]),
        channel(linear[2]),
    )
}

fn linear_to_oklab(linear: [f64; 3]) -> Oklab {
    let [r, g, b] = linear;
    let l = 0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b;
    let m = 0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b;
    let s = 0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b;
    let l_ = l.cbrt();
    let m_ = m.cbrt();
    let s_ = s.cbrt();
    Oklab {
        l: 0.2104542553 * l_ + 0.7936177850 * m_ - 0.0040720468 * s_,
        a: 1.9779984951 * l_ - 2.4285922050 * m_ + 0.4505937099 * s_,
        b: 0.0259040371 * l_ + 0.7827717662 * m_ - 0.8086757660 * s_,
    }
}

fn oklab_to_linear(lab: Oklab) -> [f64; 3] {
    let l_ = lab.l + 0.3963377774 * lab.a + 0.2158037573 * lab.b;
    let m_ = lab.l - 0.1055613458 * lab.a - 0.0638541728 * lab.b;
    let s_ = lab.l - 0.0894841775 * lab.a - 1.2914855480 * lab.b;
    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;
    [
        4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
        -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
        -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s,
    ]
}

/// Convert sRGB `Rgb` into OKLab.
pub fn rgb_to_oklab(rgb: Rgb) -> Oklab {
    linear_to_oklab(srgb_to_linear(rgb))
}

/// Convert OKLab into sRGB `Rgb`, clamping out-of-range channels (raw
/// conversion; use [`gamut_map_oklch`] for perceptual gamut mapping).
pub fn oklab_to_rgb(lab: Oklab) -> Rgb {
    linear_to_srgb(oklab_to_linear(lab))
}

/// Convert OKLab into OKLCH, normalising hue to `[0, 360)` and using hue `0`
/// for neutral colours (chroma near zero).
pub fn oklab_to_oklch(lab: Oklab) -> Oklch {
    let c = lab.a.hypot(lab.b);
    if !c.is_finite() || c <= NEUTRAL_CHROMA_EPSILON {
        return Oklch {
            l: lab.l,
            c: 0.0,
            h: 0.0,
        };
    }
    Oklch {
        l: lab.l,
        c,
        h: normalize_hue(lab.b.atan2(lab.a).to_degrees()),
    }
}

/// Convert OKLCH into OKLab (hue wraps modulo 360).
pub fn oklch_to_oklab(lch: Oklch) -> Oklab {
    let h = normalize_hue(lch.h).to_radians();
    Oklab {
        l: lch.l,
        a: lch.c * h.cos(),
        b: lch.c * h.sin(),
    }
}

/// Convert sRGB `Rgb` into OKLCH.
pub fn rgb_to_oklch(rgb: Rgb) -> Oklch {
    oklab_to_oklch(rgb_to_oklab(rgb))
}

/// Convert OKLCH directly to sRGB `Rgb`, clamping channels (raw conversion;
/// use [`gamut_map_oklch`] for out-of-gamut colours).
pub fn oklch_to_rgb(lch: Oklch) -> Rgb {
    let l = if lch.l.is_finite() { lch.l } else { 0.0 };
    let c = if lch.c.is_finite() { lch.c.max(0.0) } else { 0.0 };
    oklab_to_rgb(oklch_to_oklab(Oklch {
        l,
        c,
        h: normalize_hue(lch.h),
    }))
}

/// Normalise an angle in degrees to `[0, 360)`; non-finite values become `0`.
pub fn normalize_hue(hue_deg: f64) -> f64 {
    if !hue_deg.is_finite() {
        return 0.0;
    }
    let h = hue_deg.rem_euclid(360.0);
    if h >= 360.0 { 0.0 } else { h }
}

const GAMUT_EPSILON: f64 = 1e-7;

/// Whether an OKLCH colour lies inside the sRGB gamut (small epsilon).
pub fn is_in_srgb_gamut(lch: Oklch) -> bool {
    if !lch.l.is_finite() || !lch.c.is_finite() {
        return false;
    }
    if !(0.0..=1.0).contains(&lch.l) || lch.c < 0.0 {
        return false;
    }
    let linear = oklab_to_linear(oklch_to_oklab(Oklch {
        l: lch.l,
        c: lch.c,
        h: normalize_hue(lch.h),
    }));
    linear
        .iter()
        .all(|&value| (-GAMUT_EPSILON..=1.0 + GAMUT_EPSILON).contains(&value))
}

/// Map an OKLCH colour into sRGB by reducing chroma at fixed `L` and `h`.
///
/// `L` is clamped to `[0, 1]` and negative/NaN chroma becomes `0`. Returns the
/// mapped sRGB colour and whether chroma had to be reduced.
pub fn gamut_map_oklch(lch: Oklch) -> (Rgb, bool) {
    let l = if lch.l.is_finite() {
        lch.l.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let requested_c = if lch.c.is_finite() {
        lch.c.max(0.0)
    } else {
        0.0
    };
    let h = normalize_hue(lch.h);
    if l <= 0.0 {
        return (Rgb::new(0, 0, 0), requested_c > 1e-9);
    }
    if l >= 1.0 {
        return (Rgb::new(255, 255, 255), requested_c > 1e-9);
    }
    if requested_c <= 1e-12 {
        return (oklch_to_rgb(Oklch { l, c: 0.0, h: 0.0 }), false);
    }
    let requested = Oklch { l, c: requested_c, h };
    if is_in_srgb_gamut(requested) {
        return (oklch_to_rgb(requested), false);
    }
    let mut lo = 0.0;
    let mut hi = requested_c;
    for _ in 0..32 {
        let mid = (lo + hi) * 0.5;
        let candidate = Oklch { l, c: mid, h };
        if is_in_srgb_gamut(candidate) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (oklch_to_rgb(Oklch { l, c: lo, h }), true)
}

/// WCAG relative luminance of an sRGB colour (`[0, 1]`).
pub fn relative_luminance(rgb: Rgb) -> f64 {
    let [r, g, b] = srgb_to_linear(rgb);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// WCAG contrast ratio between two sRGB colours, clamped to `[1, 21]`.
pub fn contrast_ratio(a: Rgb, b: Rgb) -> f64 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    ((hi + 0.05) / (lo + 0.05)).clamp(1.0, 21.0)
}

/// Whether a ratio meets WCAG 2.2 AA normal text (>= 4.5:1).
pub fn passes_wcag_aa_text(ratio: f64) -> bool {
    ratio >= WCAG_AA_TEXT_MIN
}

/// Whether a ratio meets WCAG 2.2 AA large text / UI (>= 3.0:1).
pub fn passes_wcag_aa_large_or_ui(ratio: f64) -> bool {
    ratio >= WCAG_AA_LARGE_UI_MIN
}

/// Whether a ratio meets WCAG 2.2 AAA normal text (>= 7.0:1).
pub fn passes_wcag_aaa_text(ratio: f64) -> bool {
    ratio >= WCAG_AAA_TEXT_MIN
}

/// The ten deterministic harmony schemes shown in the Harmony panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HarmonyScheme {
    Complementary,
    Analogous,
    SplitComplementary,
    Triadic,
    Tetradic,
    Square,
    Monochromatic,
    TonalRamp,
    NeutralAccent,
    ContrastPairs,
}

impl HarmonyScheme {
    /// All schemes in UI display order.
    pub const ALL: [HarmonyScheme; 10] = [
        HarmonyScheme::Complementary,
        HarmonyScheme::Analogous,
        HarmonyScheme::SplitComplementary,
        HarmonyScheme::Triadic,
        HarmonyScheme::Tetradic,
        HarmonyScheme::Square,
        HarmonyScheme::Monochromatic,
        HarmonyScheme::TonalRamp,
        HarmonyScheme::NeutralAccent,
        HarmonyScheme::ContrastPairs,
    ];

    /// Stable kebab-case id for persistence/i18n mapping.
    pub const fn id(self) -> &'static str {
        match self {
            HarmonyScheme::Complementary => "complementary",
            HarmonyScheme::Analogous => "analogous",
            HarmonyScheme::SplitComplementary => "split-complementary",
            HarmonyScheme::Triadic => "triadic",
            HarmonyScheme::Tetradic => "tetradic",
            HarmonyScheme::Square => "square",
            HarmonyScheme::Monochromatic => "monochromatic",
            HarmonyScheme::TonalRamp => "tonal-ramp",
            HarmonyScheme::NeutralAccent => "neutral-accent",
            HarmonyScheme::ContrastPairs => "contrast-pairs",
        }
    }

    /// Parse a stable id case-insensitively (surrounding whitespace ignored).
    pub fn from_id(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "complementary" => Some(HarmonyScheme::Complementary),
            "analogous" => Some(HarmonyScheme::Analogous),
            "split-complementary" => Some(HarmonyScheme::SplitComplementary),
            "triadic" => Some(HarmonyScheme::Triadic),
            "tetradic" => Some(HarmonyScheme::Tetradic),
            "square" => Some(HarmonyScheme::Square),
            "monochromatic" => Some(HarmonyScheme::Monochromatic),
            "tonal-ramp" => Some(HarmonyScheme::TonalRamp),
            "neutral-accent" => Some(HarmonyScheme::NeutralAccent),
            "contrast-pairs" => Some(HarmonyScheme::ContrastPairs),
            _ => None,
        }
    }
}

/// One generated colour token for the Harmony panel.
#[derive(Debug, Clone, PartialEq)]
pub struct HarmonyToken {
    /// Lowercase `#rrggbb`.
    pub hex: String,
    /// Quantised sRGB colour.
    pub rgb: Rgb,
    /// Stable English role label (UI may localize by role/id).
    pub role: &'static str,
    /// Hue offset in degrees from the base colour for radial placement;
    /// `Some` only for hue-wheel schemes, `None` for non-wheel patterns.
    pub hue_offset_deg: Option<f32>,
    /// Contrast ratio versus the base colour when relevant (contrast pairs).
    pub contrast_ratio: Option<f32>,
    /// Whether this token is the original base colour.
    pub is_base: bool,
    /// Whether the requested OKLCH colour was already in sRGB before mapping.
    pub in_gamut: bool,
}

fn token_from_oklch(
    lch: Oklch,
    role: &'static str,
    hue_offset: Option<f32>,
    is_base: bool,
) -> HarmonyToken {
    let (rgb, reduced) = gamut_map_oklch(lch);
    HarmonyToken {
        hex: rgb.to_hex(),
        rgb,
        role,
        hue_offset_deg: hue_offset,
        contrast_ratio: None,
        is_base,
        in_gamut: !reduced,
    }
}

fn base_token(base: Rgb, role: &'static str, hue_offset: Option<f32>) -> HarmonyToken {
    HarmonyToken {
        hex: base.to_hex(),
        rgb: base,
        role,
        hue_offset_deg: hue_offset,
        contrast_ratio: None,
        is_base: true,
        in_gamut: true,
    }
}

fn dedupe_tokens(tokens: Vec<HarmonyToken>) -> Vec<HarmonyToken> {
    let mut seen = std::collections::HashSet::with_capacity(tokens.len());
    let mut unique = Vec::with_capacity(tokens.len());
    for token in tokens {
        if seen.insert(token.hex.clone()) {
            unique.push(token);
        }
    }
    unique
}

fn hue_scheme_tokens(base: Rgb, offsets: &[(f32, &'static str)]) -> Vec<HarmonyToken> {
    let base_lch = rgb_to_oklch(base);
    let mut tokens = Vec::with_capacity(offsets.len());
    for (index, &(offset, role)) in offsets.iter().enumerate() {
        if index == 0 {
            tokens.push(base_token(base, role, Some(offset)));
        } else {
            let lch = Oklch {
                l: base_lch.l,
                c: base_lch.c,
                h: normalize_hue(base_lch.h + f64::from(offset)),
            };
            tokens.push(token_from_oklch(lch, role, Some(offset), false));
        }
    }
    dedupe_tokens(tokens)
}

fn monochromatic_tokens(base: Rgb) -> Vec<HarmonyToken> {
    let base_lch = rgb_to_oklch(base);
    let mut tokens = vec![base_token(base, "Base", None)];
    let variants: [(&'static str, Oklch); 4] = [
        (
            "Mono Lighter",
            Oklch {
                l: base_lch.l + (1.0 - base_lch.l) * 0.35,
                c: base_lch.c,
                h: base_lch.h,
            },
        ),
        (
            "Mono Darker",
            Oklch {
                l: base_lch.l * 0.65,
                c: base_lch.c,
                h: base_lch.h,
            },
        ),
        (
            "Mono Muted",
            Oklch {
                l: base_lch.l,
                c: base_lch.c * 0.4,
                h: base_lch.h,
            },
        ),
        (
            "Mono Pale",
            Oklch {
                l: base_lch.l + (1.0 - base_lch.l) * 0.65,
                c: base_lch.c * 0.5,
                h: base_lch.h,
            },
        ),
    ];
    for (role, lch) in variants {
        tokens.push(token_from_oklch(lch, role, None, false));
    }
    dedupe_tokens(tokens)
}

fn tonal_ramp_tokens(base: Rgb) -> Vec<HarmonyToken> {
    const ROLES: [&str; 6] = [
        "Tonal 95",
        "Tonal 80",
        "Tonal 60",
        "Tonal 40",
        "Tonal 20",
        "Tonal 10",
    ];
    let base_lch = rgb_to_oklch(base);
    let mut tokens = Vec::with_capacity(TONAL_LIGHTNESS_STOPS.len());
    for (stop, role) in TONAL_LIGHTNESS_STOPS.into_iter().zip(ROLES) {
        let lch = Oklch {
            l: stop,
            c: base_lch.c,
            h: base_lch.h,
        };
        tokens.push(token_from_oklch(lch, role, None, false));
    }
    dedupe_tokens(tokens)
}

fn neutral_accent_tokens(base: Rgb) -> Vec<HarmonyToken> {
    const ROLES: [&str; 4] = ["Neutral 96", "Neutral 82", "Neutral 62", "Neutral 35"];
    let base_lch = rgb_to_oklch(base);
    let mut tokens = Vec::with_capacity(6);
    for (stop, role) in NEUTRAL_LIGHTNESS_STOPS.into_iter().zip(ROLES) {
        let lch = Oklch {
            l: stop,
            c: NEUTRAL_CHROMA,
            h: base_lch.h,
        };
        tokens.push(token_from_oklch(lch, role, None, false));
    }
    tokens.push(base_token(base, "Accent", None));
    let complement = Oklch {
        l: base_lch.l,
        c: base_lch.c,
        h: normalize_hue(base_lch.h + 180.0),
    };
    tokens.push(token_from_oklch(
        complement,
        "Accent Complement",
        None,
        false,
    ));
    dedupe_tokens(tokens)
}

#[derive(Clone, Copy)]
enum Direction {
    Lighter,
    Darker,
}

struct ContrastCandidate {
    rgb: Rgb,
    reduced: bool,
    ratio: f64,
}

fn search_contrast_candidate(
    base: Rgb,
    base_l: f64,
    direction: Direction,
    end_l: f64,
    chroma: f64,
    hue: f64,
) -> ContrastCandidate {
    const STEPS: u32 = 200;
    let reachable = match direction {
        Direction::Lighter => end_l >= base_l,
        Direction::Darker => end_l <= base_l,
    };
    if reachable {
        let mut aa: Option<ContrastCandidate> = None;
        let mut aaa: Option<ContrastCandidate> = None;
        for step in 0..=STEPS {
            let t = f64::from(step) / f64::from(STEPS);
            let l = base_l + (end_l - base_l) * t;
            let lch = Oklch { l, c: chroma, h: hue };
            let (rgb, reduced) = gamut_map_oklch(lch);
            let ratio = contrast_ratio(base, rgb);
            if aa.is_none() && ratio >= WCAG_AA_TEXT_MIN {
                aa = Some(ContrastCandidate { rgb, reduced, ratio });
            }
            if ratio >= WCAG_AAA_TEXT_MIN {
                aaa = Some(ContrastCandidate { rgb, reduced, ratio });
                break;
            }
        }
        if let Some(candidate) = aaa.or(aa) {
            return candidate;
        }
    }
    let lch = Oklch {
        l: end_l,
        c: chroma,
        h: hue,
    };
    let (rgb, reduced) = gamut_map_oklch(lch);
    let ratio = contrast_ratio(base, rgb);
    ContrastCandidate {
        rgb,
        reduced,
        ratio,
    }
}

fn contrast_pair_tokens(base: Rgb) -> Vec<HarmonyToken> {
    let base_lch = rgb_to_oklch(base);
    let mut tokens = vec![base_token(base, "Base", None)];
    let fg_chroma = (base_lch.c * 0.25).clamp(0.0, 0.03);
    let fg_light = search_contrast_candidate(
        base,
        base_lch.l,
        Direction::Lighter,
        0.96,
        fg_chroma,
        base_lch.h,
    );
    let fg_dark = search_contrast_candidate(
        base,
        base_lch.l,
        Direction::Darker,
        0.06,
        fg_chroma,
        base_lch.h,
    );
    let bg_light = search_contrast_candidate(
        base,
        base_lch.l,
        Direction::Lighter,
        1.0,
        0.0,
        base_lch.h,
    );
    let bg_dark = search_contrast_candidate(
        base,
        base_lch.l,
        Direction::Darker,
        0.0,
        0.0,
        base_lch.h,
    );
    for (role, candidate) in [
        ("On-Base Light", fg_light),
        ("On-Base Dark", fg_dark),
        ("Base on Light", bg_light),
        ("Base on Dark", bg_dark),
    ] {
        tokens.push(HarmonyToken {
            hex: candidate.rgb.to_hex(),
            rgb: candidate.rgb,
            role,
            hue_offset_deg: None,
            contrast_ratio: Some(candidate.ratio as f32),
            is_base: false,
            in_gamut: !candidate.reduced,
        });
    }
    dedupe_tokens(tokens)
}

/// Generate the deterministic token list for `base` and `scheme`.
pub fn harmony_tokens(base: Rgb, scheme: HarmonyScheme) -> Vec<HarmonyToken> {
    match scheme {
        HarmonyScheme::Complementary => {
            hue_scheme_tokens(base, &[(0.0, "Base"), (180.0, "Complement")])
        }
        HarmonyScheme::Analogous => hue_scheme_tokens(
            base,
            &[
                (0.0, "Base"),
                (-30.0, "Analogous -30°"),
                (30.0, "Analogous +30°"),
            ],
        ),
        HarmonyScheme::SplitComplementary => hue_scheme_tokens(
            base,
            &[(0.0, "Base"), (150.0, "Split 150°"), (210.0, "Split 210°")],
        ),
        HarmonyScheme::Triadic => hue_scheme_tokens(
            base,
            &[(0.0, "Base"), (120.0, "Triad 120°"), (240.0, "Triad 240°")],
        ),
        HarmonyScheme::Tetradic => hue_scheme_tokens(
            base,
            &[
                (0.0, "Base"),
                (60.0, "Tetrad 60°"),
                (180.0, "Tetrad 180°"),
                (240.0, "Tetrad 240°"),
            ],
        ),
        HarmonyScheme::Square => hue_scheme_tokens(
            base,
            &[
                (0.0, "Base"),
                (90.0, "Square 90°"),
                (180.0, "Square 180°"),
                (270.0, "Square 270°"),
            ],
        ),
        HarmonyScheme::Monochromatic => monochromatic_tokens(base),
        HarmonyScheme::TonalRamp => tonal_ramp_tokens(base),
        HarmonyScheme::NeutralAccent => neutral_accent_tokens(base),
        HarmonyScheme::ContrastPairs => contrast_pair_tokens(base),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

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

    fn hue_delta(a: f64, b: f64) -> f64 {
        let diff = (normalize_hue(a) - normalize_hue(b)).abs();
        diff.min(360.0 - diff)
    }

    fn assert_hex_normalized(hex: &str) {
        assert_eq!(hex.len(), 7, "hex={hex:?}");
        assert!(hex.starts_with('#'), "hex={hex:?}");
        assert!(
            hex[1..]
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
            "hex must be lowercase: {hex:?}"
        );
    }

    fn assert_valid_tokens(tokens: &[HarmonyToken], label: &str) {
        assert!(!tokens.is_empty(), "{label}: tokens must not be empty");
        let mut seen = HashSet::new();
        for token in tokens {
            assert_hex_normalized(&token.hex);
            assert_eq!(token.hex, token.rgb.to_hex(), "{label}: hex/rgb mismatch");
            assert_eq!(
                crate::color::parse_hex(&token.hex),
                Some(token.rgb),
                "{label}: hex must parse back"
            );
            assert!(seen.insert(token.hex.clone()), "{label}: duplicate {}", token.hex);
        }
    }

    #[test]
    fn known_oklab_and_oklch_reference_values() {
        let black = rgb_to_oklab(Rgb::new(0, 0, 0));
        assert_close(black.l, 0.0, 1e-6, "black L");
        assert_close(black.a, 0.0, 1e-6, "black a");
        assert_close(black.b, 0.0, 1e-6, "black b");

        let white = rgb_to_oklab(Rgb::new(255, 255, 255));
        assert_close(white.l, 1.0, 1e-4, "white L");
        assert_close(white.a, 0.0, 1e-4, "white a");
        assert_close(white.b, 0.0, 1e-4, "white b");

        let red = rgb_to_oklch(Rgb::new(255, 0, 0));
        assert_close(red.l, 0.627955, 0.002, "red L");
        assert_close(red.c, 0.257683, 0.002, "red C");
        assert_close(red.h, 29.2339, 0.5, "red h");

        let green = rgb_to_oklch(Rgb::new(0, 255, 0));
        assert_close(green.l, 0.86644, 0.002, "green L");
        assert_close(green.c, 0.29483, 0.002, "green C");
        assert_close(green.h, 142.495, 0.5, "green h");

        let blue = rgb_to_oklch(Rgb::new(0, 0, 255));
        assert_close(blue.l, 0.452014, 0.002, "blue L");
        assert_close(blue.c, 0.313214, 0.002, "blue C");
        assert_close(blue.h, 264.052, 0.5, "blue h");
    }

    #[test]
    fn srgb_linear_endpoints_and_transfer() {
        assert_close(srgb_to_linear(Rgb::new(0, 0, 0))[0], 0.0, 1e-12, "lin black");
        assert_close(srgb_to_linear(Rgb::new(255, 255, 255))[0], 1.0, 1e-12, "lin white");
        assert_close(
            srgb_to_linear(Rgb::new(128, 128, 128))[0],
            0.2158605,
            1e-5,
            "lin mid gray",
        );
        assert_eq!(linear_to_srgb([0.0, 0.0, 0.0]), Rgb::new(0, 0, 0));
        assert_eq!(linear_to_srgb([1.0, 1.0, 1.0]), Rgb::new(255, 255, 255));
        assert_eq!(linear_to_srgb([2.0, -1.0, 0.5]).r, 255);
        assert_eq!(linear_to_srgb([2.0, -1.0, 0.5]).g, 0);
    }

    #[test]
    fn srgb_oklab_srgb_roundtrips_within_one_step() {
        for rgb in [
            Rgb::new(0, 0, 0),
            Rgb::new(255, 255, 255),
            Rgb::new(255, 0, 0),
            Rgb::new(0, 255, 0),
            Rgb::new(0, 0, 255),
            Rgb::new(128, 128, 128),
            Rgb::new(255, 128, 0),
            Rgb::new(18, 52, 86),
            Rgb::new(171, 205, 239),
            Rgb::new(53, 51, 49),
            Rgb::new(58, 123, 213),
        ] {
            let back = oklab_to_rgb(rgb_to_oklab(rgb));
            assert_rgb_step(back, rgb, 1, "oklab roundtrip");

            let lch = rgb_to_oklch(rgb);
            let back_lch = oklch_to_rgb(lch);
            assert_rgb_step(back_lch, rgb, 1, "oklch roundtrip");
        }
    }

    #[test]
    fn hue_normalization_and_neutral_hue_are_finite() {
        assert_close(normalize_hue(0.0), 0.0, 1e-12, "0");
        assert_close(normalize_hue(360.0), 0.0, 1e-12, "360");
        assert_close(normalize_hue(370.0), 10.0, 1e-12, "370");
        assert_close(normalize_hue(-30.0), 330.0, 1e-12, "-30");
        assert_close(normalize_hue(-390.0), 330.0, 1e-12, "-390");
        assert_eq!(normalize_hue(f64::NAN), 0.0);
        assert_eq!(normalize_hue(f64::INFINITY), 0.0);

        let neutral = oklab_to_oklch(Oklab { l: 0.5, a: 0.0, b: 0.0 });
        assert_close(neutral.c, 0.0, 1e-12, "neutral C");
        assert_eq!(neutral.h, 0.0);

        let gray = rgb_to_oklch(Rgb::new(128, 128, 128));
        assert!(gray.l.is_finite() && gray.c.is_finite() && gray.h.is_finite());
        assert!(gray.c < 1e-4);
        assert_eq!(gray.h, 0.0);
    }

    #[test]
    fn gamut_mapping_reduces_out_of_gamut_chroma_without_hue_shift() {
        let requested = Oklch { l: 0.70, c: 0.40, h: 195.0 };
        assert!(!is_in_srgb_gamut(requested));
        let (rgb, reduced) = gamut_map_oklch(requested);
        assert!(reduced, "high-chroma cyan must be reduced");
        let mapped = rgb_to_oklch(rgb);
        assert_close(mapped.l, 0.70, 0.02, "mapped L");
        assert!(hue_delta(mapped.h, 195.0) < 4.0, "mapped h={}", mapped.h);
        assert!(mapped.c < requested.c * 0.5, "chroma must shrink: {}", mapped.c);

        let blue = Oklch { l: 0.55, c: 0.35, h: 264.0 };
        assert!(!is_in_srgb_gamut(blue));
        let (rgb, reduced) = gamut_map_oklch(blue);
        assert!(reduced);
        let mapped = rgb_to_oklch(rgb);
        assert_close(mapped.l, 0.55, 0.02, "blue mapped L");
        assert!(hue_delta(mapped.h, 264.0) < 4.0, "blue mapped h={}", mapped.h);
    }

    #[test]
    fn gamut_mapping_leaves_in_gamut_unchanged() {
        for rgb in [
            Rgb::new(0, 0, 0),
            Rgb::new(255, 255, 255),
            Rgb::new(51, 102, 204),
            Rgb::new(255, 128, 0),
            Rgb::new(128, 128, 128),
            Rgb::new(18, 52, 86),
        ] {
            let lch = rgb_to_oklch(rgb);
            assert!(is_in_srgb_gamut(lch), "{rgb:?} should be in gamut: {lch:?}");
            let (mapped, reduced) = gamut_map_oklch(lch);
            assert!(!reduced, "{rgb:?}");
            assert_rgb_step(mapped, rgb, 1, "in-gamut unchanged");
            if rgb != Rgb::new(128, 128, 128) {
                assert_eq!(mapped, rgb, "{rgb:?} exact in gamut");
            }
        }
    }

    #[test]
    fn gamut_mapping_clamps_lightness_and_handles_neutral_or_bad_hue() {
        let (black, reduced) = gamut_map_oklch(Oklch { l: -0.5, c: 0.1, h: 120.0 });
        assert_eq!(black, Rgb::new(0, 0, 0));
        assert!(reduced, "chroma at L<=0 is reduced to zero");

        let (white, reduced) = gamut_map_oklch(Oklch { l: 1.5, c: 0.0, h: 120.0 });
        assert_eq!(white, Rgb::new(255, 255, 255));
        assert!(!reduced);

        let (neutral, reduced) = gamut_map_oklch(Oklch { l: 0.5, c: 0.0, h: f64::NAN });
        assert!(!reduced);
        let neutral_lch = rgb_to_oklch(neutral);
        assert_close(neutral_lch.l, 0.5, 0.02, "neutral L");
        assert!(neutral_lch.c < 0.01);

        let (mapped, _) = gamut_map_oklch(Oklch { l: 0.6, c: -0.2, h: 40.0 });
        assert!(rgb_to_oklch(mapped).l.is_finite());
    }

    #[test]
    fn relative_luminance_and_contrast_ratio_reference_values() {
        assert_close(relative_luminance(Rgb::new(0, 0, 0)), 0.0, 1e-12, "black lum");
        assert_close(relative_luminance(Rgb::new(255, 255, 255)), 1.0, 1e-12, "white lum");
        assert_close(
            contrast_ratio(Rgb::new(0, 0, 0), Rgb::new(255, 255, 255)),
            21.0,
            1e-9,
            "black/white",
        );
        let gray_white = contrast_ratio(Rgb::new(0x77, 0x77, 0x77), Rgb::new(255, 255, 255));
        assert_close(gray_white, 4.478, 0.02, "#777/#fff");
        let gray_black = contrast_ratio(Rgb::new(0x77, 0x77, 0x77), Rgb::new(0, 0, 0));
        assert_close(gray_black, 4.69, 0.03, "#777/#000");
        assert_close(
            contrast_ratio(Rgb::new(51, 102, 204), Rgb::new(51, 102, 204)),
            1.0,
            1e-12,
            "self",
        );
        let ratio = contrast_ratio(Rgb::new(10, 20, 30), Rgb::new(240, 230, 220));
        assert!((1.0..=21.0).contains(&ratio));
        assert_close(
            ratio,
            contrast_ratio(Rgb::new(240, 230, 220), Rgb::new(10, 20, 30)),
            1e-12,
            "symmetric",
        );
    }

    #[test]
    fn wcag_pass_thresholds() {
        assert!(passes_wcag_aa_text(4.5));
        assert!(!passes_wcag_aa_text(4.4999));
        assert!(passes_wcag_aa_large_or_ui(3.0));
        assert!(!passes_wcag_aa_large_or_ui(2.9999));
        assert!(passes_wcag_aaa_text(7.0));
        assert!(!passes_wcag_aaa_text(6.9999));
        assert!(passes_wcag_aa_text(21.0));
        assert!(!passes_wcag_aa_text(1.0));
    }

    #[test]
    fn harmony_scheme_ids_roundtrip_all_ten() {
        assert_eq!(HarmonyScheme::ALL.len(), 10);
        let mut ids = HashSet::new();
        for scheme in HarmonyScheme::ALL {
            let id = scheme.id();
            assert!(ids.insert(id), "duplicate scheme id {id}");
            assert_eq!(HarmonyScheme::from_id(id), Some(scheme));
            assert_eq!(
                HarmonyScheme::from_id(&format!("  {}  ", id.to_uppercase())),
                Some(scheme)
            );
        }
        assert_eq!(HarmonyScheme::from_id(""), None);
        assert_eq!(HarmonyScheme::from_id("hsv"), None);
    }

    #[test]
    fn hue_schemes_counts_roles_offsets_and_gamut() {
        let base = Rgb::new(51, 102, 204);
        let base_lch = rgb_to_oklch(base);

        let cases: &[(HarmonyScheme, &[(&str, f32)])] = &[
            (
                HarmonyScheme::Complementary,
                &[("Base", 0.0), ("Complement", 180.0)],
            ),
            (
                HarmonyScheme::Analogous,
                &[
                    ("Base", 0.0),
                    ("Analogous -30°", -30.0),
                    ("Analogous +30°", 30.0),
                ],
            ),
            (
                HarmonyScheme::SplitComplementary,
                &[
                    ("Base", 0.0),
                    ("Split 150°", 150.0),
                    ("Split 210°", 210.0),
                ],
            ),
            (
                HarmonyScheme::Triadic,
                &[
                    ("Base", 0.0),
                    ("Triad 120°", 120.0),
                    ("Triad 240°", 240.0),
                ],
            ),
            (
                HarmonyScheme::Tetradic,
                &[
                    ("Base", 0.0),
                    ("Tetrad 60°", 60.0),
                    ("Tetrad 180°", 180.0),
                    ("Tetrad 240°", 240.0),
                ],
            ),
            (
                HarmonyScheme::Square,
                &[
                    ("Base", 0.0),
                    ("Square 90°", 90.0),
                    ("Square 180°", 180.0),
                    ("Square 270°", 270.0),
                ],
            ),
        ];

        for (scheme, expected) in cases {
            let tokens = harmony_tokens(base, *scheme);
            assert_valid_tokens(&tokens, scheme.id());
            assert_eq!(tokens.len(), expected.len(), "{}", scheme.id());
            for (token, (role, offset)) in tokens.iter().zip(expected.iter()) {
                assert_eq!(token.role, *role, "{}", scheme.id());
                assert_close(
                    f64::from(token.hue_offset_deg.expect("hue offset")),
                    f64::from(*offset),
                    1e-6,
                    "offset",
                );
                assert_eq!(token.contrast_ratio, None);
            }
            assert!(tokens[0].is_base);
            assert_eq!(tokens[0].rgb, base);
            assert!(tokens[0].in_gamut);
            assert!(tokens[1..].iter().all(|t| !t.is_base));

            for (token, (_, offset)) in tokens.iter().zip(expected.iter()).skip(1) {
                let lch = rgb_to_oklch(token.rgb);
                let expected_h = normalize_hue(base_lch.h + f64::from(*offset));
                assert!(
                    hue_delta(lch.h, expected_h) < 5.0,
                    "{} {}: h={} expected={}",
                    scheme.id(),
                    token.role,
                    lch.h,
                    expected_h
                );
                assert_close(lch.l, base_lch.l, 0.03, "lightness kept");
                assert!(lch.c <= base_lch.c + 0.02, "chroma not increased");
            }
        }
    }

    #[test]
    fn monochromatic_has_lighter_darker_muted_and_pale_variants() {
        let base = Rgb::new(51, 102, 204);
        let tokens = harmony_tokens(base, HarmonyScheme::Monochromatic);
        assert_valid_tokens(&tokens, "monochromatic");
        let roles: Vec<&str> = tokens.iter().map(|t| t.role).collect();
        assert_eq!(
            roles,
            vec!["Base", "Mono Lighter", "Mono Darker", "Mono Muted", "Mono Pale"]
        );
        assert!(tokens.iter().all(|t| t.hue_offset_deg.is_none()));
        assert!(tokens.iter().all(|t| t.contrast_ratio.is_none()));
        assert_eq!(tokens[0].rgb, base);

        let base_lch = rgb_to_oklch(base);
        let lighter = rgb_to_oklch(tokens[1].rgb);
        let darker = rgb_to_oklch(tokens[2].rgb);
        let muted = rgb_to_oklch(tokens[3].rgb);
        let pale = rgb_to_oklch(tokens[4].rgb);
        assert!(lighter.l > base_lch.l, "lighter L={} base={}", lighter.l, base_lch.l);
        assert!(darker.l < base_lch.l);
        assert_close(muted.l, base_lch.l, 0.03, "muted keeps L");
        assert!(muted.c < base_lch.c * 0.6);
        assert!(pale.l > base_lch.l);
        for lch in [lighter, darker, muted, pale] {
            assert!(hue_delta(lch.h, base_lch.h) < 5.0);
        }
    }

    #[test]
    fn tonal_ramp_has_documented_stops_and_monotonic_lightness() {
        let base = Rgb::new(51, 102, 204);
        let tokens = harmony_tokens(base, HarmonyScheme::TonalRamp);
        assert_valid_tokens(&tokens, "tonal-ramp");
        assert_eq!(tokens.len(), TONAL_LIGHTNESS_STOPS.len());
        let roles: Vec<&str> = tokens.iter().map(|t| t.role).collect();
        assert_eq!(
            roles,
            vec!["Tonal 95", "Tonal 80", "Tonal 60", "Tonal 40", "Tonal 20", "Tonal 10"]
        );
        assert!(tokens.iter().all(|t| !t.is_base));
        assert!(tokens.iter().all(|t| t.hue_offset_deg.is_none()));
        for (token, stop) in tokens.iter().zip(TONAL_LIGHTNESS_STOPS) {
            let lch = rgb_to_oklch(token.rgb);
            assert_close(lch.l, stop, 0.03, "tonal stop");
        }
        let lums: Vec<f64> = tokens.iter().map(|t| relative_luminance(t.rgb)).collect();
        for pair in lums.windows(2) {
            assert!(pair[0] > pair[1], "ramp must darken: {lums:?}");
        }
    }

    #[test]
    fn neutral_accent_has_low_chroma_steps_and_base_plus_complement() {
        let base = Rgb::new(51, 102, 204);
        let tokens = harmony_tokens(base, HarmonyScheme::NeutralAccent);
        assert_valid_tokens(&tokens, "neutral-accent");
        let roles: Vec<&str> = tokens.iter().map(|t| t.role).collect();
        assert_eq!(
            roles,
            vec![
                "Neutral 96",
                "Neutral 82",
                "Neutral 62",
                "Neutral 35",
                "Accent",
                "Accent Complement"
            ]
        );
        assert!(tokens.iter().all(|t| t.hue_offset_deg.is_none()));
        for token in &tokens[0..4] {
            let lch = rgb_to_oklch(token.rgb);
            assert!(
                lch.c < 0.03,
                "{} chroma should be low, got {}",
                token.role,
                lch.c
            );
        }
        let accent = &tokens[4];
        assert!(accent.is_base);
        assert_eq!(accent.rgb, base);
        let complement = &tokens[5];
        assert!(!complement.is_base);
        let base_lch = rgb_to_oklch(base);
        let complement_lch = rgb_to_oklch(complement.rgb);
        assert!(hue_delta(base_lch.h + 180.0, complement_lch.h) < 5.0);
        assert_close(complement_lch.l, base_lch.l, 0.03, "complement L");
    }

    #[test]
    fn contrast_pairs_fill_ratios_and_meet_aa_where_feasible() {
        let base = Rgb::new(51, 102, 204);
        let tokens = harmony_tokens(base, HarmonyScheme::ContrastPairs);
        assert_valid_tokens(&tokens, "contrast-pairs");
        let roles: Vec<&str> = tokens.iter().map(|t| t.role).collect();
        assert_eq!(
            roles,
            vec![
                "Base",
                "On-Base Light",
                "On-Base Dark",
                "Base on Light",
                "Base on Dark"
            ]
        );
        assert_eq!(tokens[0].rgb, base);
        assert!(tokens[0].is_base);
        assert_eq!(tokens[0].contrast_ratio, None);
        assert!(tokens[1..].iter().all(|t| t.contrast_ratio.is_some()));
        assert!(tokens.iter().all(|t| t.hue_offset_deg.is_none()));

        for token in &tokens[1..] {
            let returned = f64::from(token.contrast_ratio.unwrap());
            let expected = contrast_ratio(base, token.rgb);
            assert_close(returned, expected, 1e-4, "stored contrast ratio");
            assert!((1.0..=21.0).contains(&returned));
        }

        let on_base_max = [
            f64::from(tokens[1].contrast_ratio.unwrap()),
            f64::from(tokens[2].contrast_ratio.unwrap()),
        ]
        .into_iter()
        .fold(0.0_f64, f64::max);
        assert!(
            passes_wcag_aa_text(on_base_max),
            "at least one foreground on base must reach AA: {on_base_max}"
        );
        let base_on_max = [
            f64::from(tokens[3].contrast_ratio.unwrap()),
            f64::from(tokens[4].contrast_ratio.unwrap()),
        ]
        .into_iter()
        .fold(0.0_f64, f64::max);
        assert!(
            passes_wcag_aa_text(base_on_max),
            "at least one background for base must reach AA: {base_on_max}"
        );

        // A dark base reaches AAA with a light foreground/background.
        let dark = harmony_tokens(Rgb::new(16, 16, 16), HarmonyScheme::ContrastPairs);
        let light_on_dark = dark
            .iter()
            .find(|t| t.role == "On-Base Light")
            .expect("On-Base Light");
        assert!(
            passes_wcag_aaa_text(f64::from(light_on_dark.contrast_ratio.unwrap())),
            "dark base should reach AAA with light foreground"
        );
    }

    #[test]
    fn harmony_tokens_are_deterministic_for_all_schemes_and_bases() {
        for base in [
            Rgb::new(0, 0, 0),
            Rgb::new(255, 255, 255),
            Rgb::new(128, 128, 128),
            Rgb::new(51, 102, 204),
            Rgb::new(255, 0, 0),
            Rgb::new(0, 255, 0),
            Rgb::new(255, 128, 0),
        ] {
            for scheme in HarmonyScheme::ALL {
                let first = harmony_tokens(base, scheme);
                let second = harmony_tokens(base, scheme);
                assert_eq!(first, second, "{base:?} {}", scheme.id());
                assert!(!first.is_empty());
                assert_hex_normalized(&first[0].hex);
                let mut seen = HashSet::new();
                for token in &first {
                    assert_hex_normalized(&token.hex);
                    assert!(seen.insert(token.hex.clone()), "{} dup {}", scheme.id(), token.hex);
                    let lch = rgb_to_oklch(token.rgb);
                    assert!(lch.l.is_finite() && lch.c.is_finite() && lch.h.is_finite());
                    assert!((0.0..=1.0).contains(&lch.l));
                    assert!(lch.c >= 0.0);
                    assert!((0.0..360.0).contains(&lch.h));
                }
            }
        }
    }

    #[test]
    fn dedupe_preserves_order_and_drops_repeated_hex() {
        let tokens = harmony_tokens(Rgb::new(0, 0, 0), HarmonyScheme::Monochromatic);
        assert_valid_tokens(&tokens, "mono-black");
        let roles: Vec<&str> = tokens.iter().map(|t| t.role).collect();
        assert_eq!(roles, vec!["Base", "Mono Lighter", "Mono Pale"]);
        assert_eq!(tokens[0].hex, "#000000");

        let white = harmony_tokens(Rgb::new(255, 255, 255), HarmonyScheme::TonalRamp);
        assert_valid_tokens(&white, "tonal-white");
        assert!(white.iter().any(|t| t.role == "Tonal 95"));
    }

    #[test]
    fn hue_offsets_wrap_around_360() {
        // Pure red has OKLCH hue ~29.2 deg; -30 deg wraps to ~359.2 deg.
        let base = Rgb::new(255, 0, 0);
        let base_h = rgb_to_oklch(base).h;
        let tokens = harmony_tokens(base, HarmonyScheme::Analogous);
        assert_valid_tokens(&tokens, "analogous-red");
        let left = &tokens[1];
        assert_eq!(left.role, "Analogous -30°");
        assert_eq!(left.hue_offset_deg, Some(-30.0));
        let left_h = rgb_to_oklch(left.rgb).h;
        let expected = normalize_hue(base_h - 30.0);
        assert!((0.0..360.0).contains(&left_h));
        assert!(
            hue_delta(left_h, expected) < 5.0,
            "left h={left_h} expected={expected}"
        );
        assert!(left_h > 330.0, "wrapped hue should be near 359, got {left_h}");
    }
}

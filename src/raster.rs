//! Coverage-based anti-aliased raster primitives for the settings window.
//!
//! Pure-Rust, dependency-free software rasterizer over a top-down 32-bit BGRA
//! buffer (straight alpha). Shapes are filled/stroked with signed-distance
//! coverage so rounded corners and circles stay smooth at 100% scaling.

use crate::color::Rgb;

/// Top-down 32-bit BGRA pixel buffer with straight (non-premultiplied) alpha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Canvas {
    width: i32,
    height: i32,
    pixels: Vec<u8>,
}

/// Source-over blend of `src` with `coverage` over a BGRA destination pixel.
///
/// Both input and output use `[B, G, R, A]` byte order with straight alpha.
pub fn blend_over(dst: [u8; 4], src: Rgb, coverage: f32) -> [u8; 4] {
    let alpha = coverage.clamp(0.0, 1.0);
    blend_premultiplied(
        dst,
        f32::from(src.b) * alpha,
        f32::from(src.g) * alpha,
        f32::from(src.r) * alpha,
        alpha,
    )
}

fn blend_premultiplied(
    dst: [u8; 4],
    src_b: f32,
    src_g: f32,
    src_r: f32,
    src_a: f32,
) -> [u8; 4] {
    let sa = src_a.clamp(0.0, 1.0);
    if sa <= 0.0 {
        return dst;
    }
    let da = f32::from(dst[3]) / 255.0;
    let out_a = sa + da * (1.0 - sa);
    if out_a <= 0.0 {
        return [0, 0, 0, 0];
    }
    let dst_weight = da * (1.0 - sa);
    let channel = |src: f32, dst_channel: u8| {
        ((src + f32::from(dst_channel) * dst_weight) / out_a)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    [
        channel(src_b, dst[0]),
        channel(src_g, dst[1]),
        channel(src_r, dst[2]),
        (out_a * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}

/// Maps a signed distance (negative inside) to pixel coverage in `0..=1`.
pub fn coverage(distance: f32) -> f32 {
    (0.5 - distance).clamp(0.0, 1.0)
}

/// Anti-aliased coverage of a circle centred at `(cx, cy)`.
pub fn circle_coverage(px: f32, py: f32, cx: f32, cy: f32, radius: f32) -> f32 {
    if radius <= 0.0 {
        return 0.0;
    }
    let distance = ((px - cx).powi(2) + (py - cy).powi(2)).sqrt() - radius;
    coverage(distance)
}

/// Anti-aliased coverage of an organic, slightly asymmetric circular blob.
///
/// `phase` rotates the two low-frequency lobes so neighbouring tokens can use
/// distinct shapes while staying deterministic.
pub fn blob_coverage(
    px: f32,
    py: f32,
    cx: f32,
    cy: f32,
    radius: f32,
    phase: f32,
) -> f32 {
    if radius <= 0.0 {
        return 0.0;
    }
    let dx = px - cx;
    let dy = py - cy;
    let distance = (dx * dx + dy * dy).sqrt();
    let angle = dy.atan2(dx);
    let wobble = 1.0 + 0.055 * (2.0 * angle + phase).sin() + 0.03 * (3.0 * angle - phase).cos();
    coverage(distance - radius * wobble)
}

/// Anti-aliased coverage of a stroked circle ring.
pub fn ring_coverage(
    px: f32,
    py: f32,
    cx: f32,
    cy: f32,
    radius: f32,
    thickness: f32,
) -> f32 {
    if radius <= 0.0 || thickness <= 0.0 {
        return 0.0;
    }
    let distance = ((px - cx).powi(2) + (py - cy).powi(2)).sqrt();
    coverage((distance - radius).abs() - thickness * 0.5)
}

/// Anti-aliased coverage of a dashed circle ring.
///
/// `dash_count` dashes are spread around the full turn, each covering `duty`
/// of its angular cell; the dash ends are anti-aliased in arc-length space.
#[allow(clippy::too_many_arguments)]
pub fn dashed_ring_coverage(
    px: f32,
    py: f32,
    cx: f32,
    cy: f32,
    radius: f32,
    thickness: f32,
    dash_count: u32,
    duty: f32,
    rotation: f32,
) -> f32 {
    let base = ring_coverage(px, py, cx, cy, radius, thickness);
    if base <= 0.0 {
        return 0.0;
    }
    let dashes = dash_count.max(1) as f32;
    let duty = duty.clamp(0.05, 0.95);
    let angle = (py - cy).atan2(px - cx) + rotation;
    let turn = (angle / std::f32::consts::TAU).rem_euclid(1.0);
    let cell = (turn * dashes).fract();
    let arc_len = std::f32::consts::TAU * radius.max(1.0) / dashes;
    let signed_arc = if cell <= duty {
        cell.min(duty - cell) * arc_len
    } else {
        -(cell - duty).min(1.0 - cell) * arc_len
    };
    let dash_coverage = (0.5 + signed_arc).clamp(0.0, 1.0);
    base * dash_coverage
}

fn rounded_rect_sdf(
    px: f32,
    py: f32,
    cx: f32,
    cy: f32,
    half_width: f32,
    half_height: f32,
    radius: f32,
) -> f32 {
    let qx = (px - cx).abs() - (half_width - radius);
    let qy = (py - cy).abs() - (half_height - radius);
    let outside = (qx.max(0.0) * qx.max(0.0) + qy.max(0.0) * qy.max(0.0)).sqrt();
    let inside = qx.max(qy).min(0.0);
    outside + inside - radius
}

fn ellipse_sdf(px: f32, py: f32, cx: f32, cy: f32, half_width: f32, half_height: f32) -> f32 {
    let dx = px - cx;
    let dy = py - cy;
    let ux = dx / half_width;
    let uy = dy / half_height;
    let k = (ux * ux + uy * uy).sqrt();
    if k <= 1.0e-6 {
        return -half_width.min(half_height);
    }
    let gx = dx / (half_width * half_width);
    let gy = dy / (half_height * half_height);
    let gradient = (gx * gx + gy * gy).sqrt() / k;
    (k - 1.0) / gradient.max(1.0e-6)
}

impl Canvas {
    /// Creates an opaque canvas pre-filled with `background`.
    pub fn new(width: i32, height: i32, background: Rgb) -> Self {
        let width = width.max(0);
        let height = height.max(0);
        let mut pixels = vec![0u8; width as usize * height as usize * 4];
        for pixel in pixels.as_chunks_mut::<4>().0 {
            pixel[0] = background.b;
            pixel[1] = background.g;
            pixel[2] = background.r;
            pixel[3] = 255;
        }
        Self {
            width,
            height,
            pixels,
        }
    }

    /// Creates a fully transparent canvas.
    pub fn transparent(width: i32, height: i32) -> Self {
        let width = width.max(0);
        let height = height.max(0);
        Self {
            width,
            height,
            pixels: vec![0u8; width as usize * height as usize * 4],
        }
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    pub fn pixel(&self, x: i32, y: i32) -> Option<[u8; 4]> {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return None;
        }
        let index = (y as usize * self.width as usize + x as usize) * 4;
        let pixel = &self.pixels[index..index + 4];
        Some([pixel[0], pixel[1], pixel[2], pixel[3]])
    }

    /// Blends a tinted row-major 8-bit alpha mask at `(left, top)`.
    ///
    /// `mask` must contain at least `width * height` bytes; pixels outside the
    /// canvas are clipped.
    pub fn draw_alpha_mask(
        &mut self,
        left: i32,
        top: i32,
        width: i32,
        height: i32,
        mask: &[u8],
        color: Rgb,
    ) {
        if width <= 0 || height <= 0 {
            return;
        }
        let required = width as usize * height as usize;
        if mask.len() < required {
            return;
        }
        for y in 0..height {
            let py = top + y;
            if py < 0 || py >= self.height {
                continue;
            }
            for x in 0..width {
                let px = left + x;
                if px < 0 || px >= self.width {
                    continue;
                }
                let alpha = mask[(y as usize) * (width as usize) + x as usize];
                if alpha == 0 {
                    continue;
                }
                let a = f32::from(alpha) / 255.0;
                self.composite(
                    px,
                    py,
                    f32::from(color.b) * a,
                    f32::from(color.g) * a,
                    f32::from(color.r) * a,
                    a,
                );
            }
        }
    }

    /// Blends a single pixel with `coverage` (source-over, clipped to bounds).
    pub fn blend_pixel(&mut self, x: i32, y: i32, color: Rgb, coverage: f32) {
        let alpha = coverage.clamp(0.0, 1.0);
        if alpha <= 0.0 {
            return;
        }
        self.composite(
            x,
            y,
            f32::from(color.b) * alpha,
            f32::from(color.g) * alpha,
            f32::from(color.r) * alpha,
            alpha,
        );
    }

    fn composite(&mut self, x: i32, y: i32, src_b: f32, src_g: f32, src_r: f32, src_a: f32) {
        if src_a <= 0.0 || x < 0 || y < 0 || x >= self.width || y >= self.height {
            return;
        }
        let index = (y as usize * self.width as usize + x as usize) * 4;
        let dst = [
            self.pixels[index],
            self.pixels[index + 1],
            self.pixels[index + 2],
            self.pixels[index + 3],
        ];
        let out = blend_premultiplied(dst, src_b, src_g, src_r, src_a);
        self.pixels[index..index + 4].copy_from_slice(&out);
    }

    /// Fills an axis-aligned rectangle with crisp integer-aligned edges.
    pub fn fill_rect(&mut self, left: i32, top: i32, width: i32, height: i32, color: Rgb) {
        self.fill_round_rect(left, top, width, height, 0, color, None);
    }

    /// Fills and optionally strokes a rounded rectangle (pills clamp the radius).
    #[allow(clippy::too_many_arguments)]
    pub fn fill_round_rect(
        &mut self,
        left: i32,
        top: i32,
        width: i32,
        height: i32,
        radius: i32,
        fill: Rgb,
        border: Option<(Rgb, i32)>,
    ) {
        if width <= 0 || height <= 0 || self.width <= 0 || self.height <= 0 {
            return;
        }
        let half_width = width as f32 / 2.0;
        let half_height = height as f32 / 2.0;
        let center_x = left as f32 + half_width;
        let center_y = top as f32 + half_height;
        let radius = (radius.max(0) as f32).min(half_width).min(half_height);
        let x_start = left.max(0);
        let y_start = top.max(0);
        let x_end = (left + width).min(self.width);
        let y_end = (top + height).min(self.height);
        for y in y_start..y_end {
            let py = y as f32 + 0.5;
            for x in x_start..x_end {
                let px = x as f32 + 0.5;
                let distance =
                    rounded_rect_sdf(px, py, center_x, center_y, half_width, half_height, radius);
                self.composite_shape(x, y, distance, fill, border);
            }
        }
    }

    /// Fills and optionally strokes an ellipse bounded by the given rectangle.
    pub fn fill_ellipse(
        &mut self,
        left: i32,
        top: i32,
        width: i32,
        height: i32,
        fill: Rgb,
        border: Option<(Rgb, i32)>,
    ) {
        if width <= 0 || height <= 0 || self.width <= 0 || self.height <= 0 {
            return;
        }
        let half_width = width as f32 / 2.0;
        let half_height = height as f32 / 2.0;
        let center_x = left as f32 + half_width;
        let center_y = top as f32 + half_height;
        let x_start = left.max(0);
        let y_start = top.max(0);
        let x_end = (left + width).min(self.width);
        let y_end = (top + height).min(self.height);
        for y in y_start..y_end {
            let py = y as f32 + 0.5;
            for x in x_start..x_end {
                let px = x as f32 + 0.5;
                let distance = ellipse_sdf(px, py, center_x, center_y, half_width, half_height);
                self.composite_shape(x, y, distance, fill, border);
            }
        }
    }

    /// Source-over blends a translucent rounded rectangle over existing pixels.
    /// `opacity` is clamped to `0..=1`; edges keep the same AA coverage as fills.
    #[allow(clippy::too_many_arguments)]
    pub fn blend_round_rect(
        &mut self,
        left: i32,
        top: i32,
        width: i32,
        height: i32,
        radius: i32,
        color: Rgb,
        opacity: f32,
    ) {
        let opacity = opacity.clamp(0.0, 1.0);
        if width <= 0 || height <= 0 || opacity <= 0.0 || self.width <= 0 || self.height <= 0 {
            return;
        }
        let half_width = width as f32 / 2.0;
        let half_height = height as f32 / 2.0;
        let center_x = left as f32 + half_width;
        let center_y = top as f32 + half_height;
        let radius = (radius.max(0) as f32).min(half_width).min(half_height);
        let x_start = left.max(0);
        let y_start = top.max(0);
        let x_end = (left + width).min(self.width);
        let y_end = (top + height).min(self.height);
        for y in y_start..y_end {
            let py = y as f32 + 0.5;
            for x in x_start..x_end {
                let px = x as f32 + 0.5;
                let distance =
                    rounded_rect_sdf(px, py, center_x, center_y, half_width, half_height, radius);
                let coverage = coverage(distance);
                if coverage <= 0.0 {
                    continue;
                }
                self.blend_pixel(x, y, color, coverage * opacity);
            }
        }
    }

    /// Fills (and optionally strokes) a rounded rectangle with a per-pixel
    /// sampled colour. `sample` receives normalised pixel-centre coordinates
    /// `(u, v)` in `0..=1` relative to the rect.
    #[allow(clippy::too_many_arguments)]
    pub fn fill_round_rect_sampled<F>(
        &mut self,
        left: i32,
        top: i32,
        width: i32,
        height: i32,
        radius: i32,
        border: Option<(Rgb, i32)>,
        mut sample: F,
    ) where
        F: FnMut(f32, f32) -> Rgb,
    {
        if width <= 0 || height <= 0 || self.width <= 0 || self.height <= 0 {
            return;
        }
        let half_width = width as f32 / 2.0;
        let half_height = height as f32 / 2.0;
        let center_x = left as f32 + half_width;
        let center_y = top as f32 + half_height;
        let radius = (radius.max(0) as f32).min(half_width).min(half_height);
        let x_start = left.max(0);
        let y_start = top.max(0);
        let x_end = (left + width).min(self.width);
        let y_end = (top + height).min(self.height);
        for y in y_start..y_end {
            let py = y as f32 + 0.5;
            let v = ((py - top as f32) / height as f32).clamp(0.0, 1.0);
            for x in x_start..x_end {
                let px = x as f32 + 0.5;
                let u = ((px - left as f32) / width as f32).clamp(0.0, 1.0);
                let distance =
                    rounded_rect_sdf(px, py, center_x, center_y, half_width, half_height, radius);
                let outer = coverage(distance);
                if outer <= 0.0 {
                    continue;
                }
                let fill = sample(u, v);
                let (src_b, src_g, src_r) = match border {
                    Some((border_color, border_width)) if border_width > 0 => {
                        let inner = coverage(distance + border_width as f32).min(outer);
                        let ring = (outer - inner).max(0.0);
                        (
                            f32::from(border_color.b) * ring + f32::from(fill.b) * inner,
                            f32::from(border_color.g) * ring + f32::from(fill.g) * inner,
                            f32::from(border_color.r) * ring + f32::from(fill.r) * inner,
                        )
                    }
                    _ => (
                        f32::from(fill.b) * outer,
                        f32::from(fill.g) * outer,
                        f32::from(fill.r) * outer,
                    ),
                };
                self.composite(x, y, src_b, src_g, src_r, outer);
            }
        }
    }

    fn composite_shape(
        &mut self,
        x: i32,
        y: i32,
        distance: f32,
        fill: Rgb,
        border: Option<(Rgb, i32)>,
    ) {
        let outer = coverage(distance);
        if outer <= 0.0 {
            return;
        }
        let (src_b, src_g, src_r) = match border {
            Some((border_color, border_width)) if border_width > 0 => {
                let inner = coverage(distance + border_width as f32).min(outer);
                let ring = (outer - inner).max(0.0);
                (
                    f32::from(border_color.b) * ring + f32::from(fill.b) * inner,
                    f32::from(border_color.g) * ring + f32::from(fill.g) * inner,
                    f32::from(border_color.r) * ring + f32::from(fill.r) * inner,
                )
            }
            _ => (
                f32::from(fill.b) * outer,
                f32::from(fill.g) * outer,
                f32::from(fill.r) * outer,
            ),
        };
        self.composite(x, y, src_b, src_g, src_r, outer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blend_over_matches_source_over_math() {
        let black = [0, 0, 0, 255];
        assert_eq!(
            blend_over(black, Rgb::new(255, 255, 255), 0.5),
            [128, 128, 128, 255]
        );
        assert_eq!(blend_over(black, Rgb::new(255, 255, 255), 0.0), black);
        assert_eq!(
            blend_over(black, Rgb::new(10, 20, 30), 1.0),
            [30, 20, 10, 255]
        );
        let transparent = [0, 0, 0, 0];
        let half_red = blend_over(transparent, Rgb::new(255, 0, 0), 0.5);
        assert_eq!(half_red, [0, 0, 255, 128]);
        let over = blend_over(half_red, Rgb::new(0, 255, 0), 0.5);
        assert_eq!(over, [0, 170, 85, 192]);
    }

    #[test]
    fn rounded_rect_corners_are_anti_aliased_and_interior_is_clean() {
        let mut canvas = Canvas::transparent(24, 24);
        canvas.fill_round_rect(2, 2, 20, 20, 6, Rgb::new(255, 255, 255), None);
        assert_eq!(canvas.pixel(0, 0).unwrap()[3], 0);
        assert_eq!(canvas.pixel(2, 2).unwrap()[3], 0);
        assert_eq!(canvas.pixel(1, 12).unwrap()[3], 0);
        assert_eq!(canvas.pixel(22, 12).unwrap()[3], 0);
        assert_eq!(canvas.pixel(12, 2).unwrap()[3], 255);
        assert_eq!(canvas.pixel(12, 12).unwrap()[3], 255);
        assert_eq!(canvas.pixel(21, 12).unwrap()[3], 255);
        let mut partial = false;
        for y in 2..8 {
            for x in 2..8 {
                let alpha = canvas.pixel(x, y).unwrap()[3];
                if alpha > 0 && alpha < 255 {
                    partial = true;
                }
            }
        }
        assert!(partial, "rounded corner must contain partial coverage");
    }

    #[test]
    fn filled_rect_covers_exact_bounds_and_clips_to_the_canvas() {
        let mut clipped = Canvas::transparent(10, 10);
        clipped.fill_rect(-2, -2, 20, 20, Rgb::new(1, 2, 3));
        assert_eq!(clipped.pixel(0, 0).unwrap(), [3, 2, 1, 255]);
        assert_eq!(clipped.pixel(9, 9).unwrap(), [3, 2, 1, 255]);

        let mut canvas = Canvas::transparent(10, 10);
        canvas.fill_rect(2, 3, 4, 2, Rgb::new(255, 255, 255));
        for y in 0..10 {
            for x in 0..10 {
                let alpha = canvas.pixel(x, y).unwrap()[3];
                let inside = (2..6).contains(&x) && (3..5).contains(&y);
                assert_eq!(alpha, if inside { 255 } else { 0 }, "({x},{y})");
            }
        }
    }

    #[test]
    fn stroked_rect_keeps_fill_interior_and_border_ring() {
        let mut canvas = Canvas::new(20, 20, Rgb::new(0, 0, 0));
        canvas.fill_round_rect(
            4,
            4,
            12,
            12,
            3,
            Rgb::new(255, 0, 0),
            Some((Rgb::new(0, 255, 0), 2)),
        );
        assert_eq!(canvas.pixel(2, 2).unwrap(), [0, 0, 0, 255]);
        assert_eq!(canvas.pixel(10, 4).unwrap(), [0, 255, 0, 255]);
        assert_eq!(canvas.pixel(10, 5).unwrap(), [0, 255, 0, 255]);
        assert_eq!(canvas.pixel(10, 6).unwrap(), [0, 0, 255, 255]);
        assert_eq!(canvas.pixel(10, 10).unwrap(), [0, 0, 255, 255]);
    }

    #[test]
    fn circle_coverage_is_symmetric_and_anti_aliased() {
        let mut canvas = Canvas::transparent(20, 20);
        canvas.fill_ellipse(0, 0, 20, 20, Rgb::new(0, 128, 255), None);
        for y in 0..20 {
            for x in 0..20 {
                let pixel = canvas.pixel(x, y).unwrap();
                assert_eq!(pixel, canvas.pixel(19 - x, y).unwrap(), "x mirror");
                assert_eq!(pixel, canvas.pixel(x, 19 - y).unwrap(), "y mirror");
            }
        }
        assert_eq!(canvas.pixel(0, 0).unwrap()[3], 0);
        assert_eq!(canvas.pixel(10, 10).unwrap()[3], 255);
        let top = canvas.pixel(9, 0).unwrap();
        assert!(top[3] > 0 && top[3] < 255, "top={top:?}");
        assert_eq!(top, canvas.pixel(10, 0).unwrap());
    }

    #[test]
    fn ellipse_respects_non_square_dimensions() {
        let mut canvas = Canvas::transparent(30, 20);
        canvas.fill_ellipse(2, 2, 26, 16, Rgb::new(255, 255, 255), None);
        assert_eq!(canvas.pixel(15, 10).unwrap()[3], 255);
        assert_eq!(canvas.pixel(2, 2).unwrap()[3], 0);
        assert_eq!(canvas.pixel(27, 2).unwrap()[3], 0);
        assert_eq!(canvas.pixel(15, 1).unwrap()[3], 0);
        assert_eq!(canvas.pixel(1, 10).unwrap()[3], 0);
        let left = canvas.pixel(2, 10).unwrap()[3];
        let right = canvas.pixel(27, 10).unwrap()[3];
        assert!(left > 0 && left < 255, "left={left}");
        assert!(right > 0 && right < 255, "right={right}");
        assert_eq!(canvas.pixel(3, 10).unwrap()[3], 255);
        assert_eq!(canvas.pixel(26, 10).unwrap()[3], 255);
        assert_eq!(canvas.pixel(15, 3).unwrap()[3], 255);
    }

    #[test]
    fn sampled_round_rect_paints_gradient_border_and_aa_edges() {
        let mut canvas = Canvas::transparent(20, 20);
        canvas.fill_round_rect_sampled(
            2,
            2,
            16,
            16,
            4,
            Some((Rgb::new(0, 255, 0), 2)),
            |u, _v| Rgb::new((u * 255.0).round() as u8, 0, 0),
        );
        assert_eq!(canvas.pixel(0, 0).unwrap()[3], 0);
        assert_eq!(canvas.pixel(2, 10).unwrap(), [0, 255, 0, 255]);
        assert_eq!(canvas.pixel(17, 10).unwrap(), [0, 255, 0, 255]);
        let center = canvas.pixel(10, 10).unwrap();
        assert_eq!(center[1], 0, "green channel comes from sampled fill");
        assert_eq!(center[3], 255);
        assert!(center[2] > 100, "red channel sampled from u");
        let mut partial = false;
        for y in 2..7 {
            for x in 2..7 {
                let alpha = canvas.pixel(x, y).unwrap()[3];
                if alpha > 0 && alpha < 255 {
                    partial = true;
                }
            }
        }
        assert!(partial, "sampled rounded corners keep AA coverage");
    }

    #[test]
    fn blend_pixel_alpha_and_clipping() {
        let mut canvas = Canvas::new(4, 4, Rgb::new(0, 0, 0));
        canvas.blend_pixel(1, 1, Rgb::new(255, 255, 255), 0.5);
        let pixel = canvas.pixel(1, 1).unwrap();
        assert_eq!(pixel, [128, 128, 128, 255]);
        canvas.blend_pixel(1, 1, Rgb::new(255, 255, 255), 0.0);
        assert_eq!(canvas.pixel(1, 1).unwrap(), [128, 128, 128, 255]);
        canvas.blend_pixel(-5, -5, Rgb::new(255, 255, 255), 1.0);
        canvas.blend_pixel(99, 99, Rgb::new(255, 255, 255), 1.0);
        assert_eq!(canvas.pixel(0, 0).unwrap(), [0, 0, 0, 255]);
    }

    #[test]
    fn circle_blob_ring_and_dashed_ring_coverage_are_anti_aliased() {
        assert_eq!(circle_coverage(10.5, 10.5, 10.5, 10.5, 6.0), 1.0);
        assert_eq!(circle_coverage(0.5, 0.5, 10.5, 10.5, 6.0), 0.0);
        let edge = circle_coverage(10.5, 4.5, 10.5, 10.5, 6.0);
        assert!(edge > 0.0 && edge < 1.0, "edge={edge}");

        let center = blob_coverage(20.0, 20.0, 20.0, 20.0, 10.0, 0.4);
        assert_eq!(center, 1.0);
        assert_eq!(blob_coverage(60.0, 60.0, 20.0, 20.0, 10.0, 0.4), 0.0);
        let bowed = blob_coverage(20.0 + 10.3, 20.0, 20.0, 20.0, 10.0, 0.4);
        assert!(bowed > 0.0 && bowed < 1.0, "blob edge={bowed}");
        assert_ne!(
            blob_coverage(29.0, 22.0, 20.0, 20.0, 10.0, 0.0),
            blob_coverage(29.0, 22.0, 20.0, 20.0, 10.0, std::f32::consts::PI)
        );

        assert!(ring_coverage(30.5, 20.5, 20.5, 20.5, 10.0, 2.0) > 0.5);
        assert_eq!(ring_coverage(20.5, 20.5, 20.5, 20.5, 10.0, 2.0), 0.0);
        assert_eq!(ring_coverage(40.5, 20.5, 20.5, 20.5, 10.0, 2.0), 0.0);
        let ring_edge = ring_coverage(20.5, 9.6, 20.5, 20.5, 10.0, 2.0);
        assert!(ring_edge > 0.0 && ring_edge < 1.0, "ring edge={ring_edge}");

        let solid_on = dashed_ring_coverage(30.5, 20.5, 20.5, 20.5, 10.0, 2.0, 8, 0.55, 0.0);
        assert!(solid_on > 0.0);
        let mut gap_found = false;
        let mut dash_found = false;
        for step in 0..80 {
            let angle = std::f32::consts::TAU * step as f32 / 80.0;
            let px = 20.5 + 10.0 * angle.cos();
            let py = 20.5 + 10.0 * angle.sin();
            let cov = dashed_ring_coverage(px, py, 20.5, 20.5, 10.0, 2.0, 8, 0.55, 0.0);
            if cov > 0.5 {
                dash_found = true;
            }
            if cov == 0.0 {
                gap_found = true;
            }
        }
        assert!(dash_found && gap_found, "dashed ring alternates dashes and gaps");
        assert_eq!(
            dashed_ring_coverage(20.5, 20.5, 20.5, 20.5, 10.0, 2.0, 8, 0.55, 0.0),
            0.0
        );
    }

    #[test]
    fn blend_round_rect_blends_semi_transparently_and_clips() {
        let mut canvas = Canvas::new(12, 12, Rgb::new(0, 0, 0));
        canvas.blend_round_rect(2, 2, 8, 8, 2, Rgb::new(255, 255, 255), 0.5);
        assert_eq!(canvas.pixel(6, 6).unwrap(), [128, 128, 128, 255]);
        assert_eq!(canvas.pixel(1, 1).unwrap(), [0, 0, 0, 255]);
        assert_eq!(canvas.pixel(1, 1).unwrap(), [0, 0, 0, 255]);
        let corner = canvas.pixel(2, 2).unwrap()[0];
        assert!(corner > 0 && corner < 128, "rounded corner keeps AA: {corner}");
        let edge = canvas.pixel(2, 6).unwrap()[0];
        assert!(edge > 0 && edge <= 128, "AA edge blends: {edge}");
        canvas.blend_round_rect(-3, -3, 30, 30, 0, Rgb::new(0, 0, 0), 0.0);
        assert_eq!(canvas.pixel(6, 6).unwrap(), [128, 128, 128, 255]);
    }

    #[test]
    fn blend_round_rect_visible_opacity_clips_out_of_bounds_and_negative_origin() {
        let mut canvas = Canvas::new(12, 12, Rgb::new(0, 0, 0));
        canvas.blend_round_rect(-4, -4, 10, 10, 0, Rgb::new(255, 255, 255), 0.5);
        assert_eq!(canvas.pixel(0, 0).unwrap(), [128, 128, 128, 255]);
        assert_eq!(canvas.pixel(5, 5).unwrap(), [128, 128, 128, 255]);
        assert_eq!(canvas.pixel(6, 6).unwrap(), [0, 0, 0, 255]);
        assert_eq!(canvas.pixel(11, 11).unwrap(), [0, 0, 0, 255]);

        let mut clipped = Canvas::transparent(10, 10);
        clipped.blend_round_rect(6, 6, 10, 10, 3, Rgb::new(255, 0, 0), 1.0);
        assert_eq!(clipped.pixel(9, 9).unwrap(), [0, 0, 255, 255]);
        assert_eq!(clipped.pixel(5, 5).unwrap(), [0, 0, 0, 0]);
        assert_eq!(clipped.pixel(0, 0).unwrap(), [0, 0, 0, 0]);

        let mut negative_rounded = Canvas::transparent(12, 12);
        negative_rounded.blend_round_rect(
            -4,
            -4,
            10,
            10,
            2,
            Rgb::new(255, 255, 255),
            0.5,
        );
        assert_eq!(negative_rounded.pixel(0, 0).unwrap(), [255, 255, 255, 128]);
        let corner = negative_rounded.pixel(5, 5).unwrap();
        assert!(
            corner[3] > 0 && corner[3] < 128,
            "visible rounded corner keeps partial AA alpha: {corner:?}"
        );
        assert_eq!(negative_rounded.pixel(6, 6).unwrap(), [0, 0, 0, 0]);
        assert_eq!(negative_rounded.pixel(11, 11).unwrap(), [0, 0, 0, 0]);
    }

    #[test]
    fn pill_shape_clamps_radius_to_half_height() {
        let mut pill = Canvas::transparent(40, 24);
        pill.fill_round_rect(4, 4, 32, 16, 8, Rgb::new(255, 255, 255), None);
        let mut larger = Canvas::transparent(40, 24);
        larger.fill_round_rect(4, 4, 32, 16, 100, Rgb::new(255, 255, 255), None);
        let mut tall = Canvas::transparent(40, 24);
        tall.fill_round_rect(4, 4, 32, 16, 16, Rgb::new(255, 255, 255), None);
        assert_eq!(pill.pixels(), larger.pixels());
        assert_eq!(pill.pixels(), tall.pixels());
        assert_eq!(pill.pixel(4, 4).unwrap()[3], 0);
        assert_eq!(pill.pixel(36, 4).unwrap()[3], 0);
        assert_eq!(pill.pixel(20, 12).unwrap()[3], 255);
    }
}

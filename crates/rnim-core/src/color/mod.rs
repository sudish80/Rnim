//! Colors: [`ManimColor`] plus every Manim palette.
//!
//! Palettes are generated from Manim CE 0.19.1 (`tools/gen_palettes.py`):
//! [`manim_colors`] (global names like `BLUE_C`), and the namespaced
//! [`xkcd`], [`x11`], [`bs381`], [`as2700`], [`dvipsnames`], [`svgnames`].

pub mod as2700;
pub mod bs381;
pub mod dvipsnames;
pub mod manim_colors;
pub mod svgnames;
pub mod x11;
pub mod xkcd;

use crate::error::{Result, RnimError};
use crate::rng::Rng;

/// RGBA color with `f64` components in `[0, 1]`, like Manim's `ManimColor`.
///
/// ```
/// use rnim_core::color::ManimColor;
/// let c = ManimColor::from_hex("#58C4DD").unwrap();
/// assert_eq!(c.to_hex(), "#58C4DD");
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ManimColor {
    /// Red in `[0, 1]`.
    pub r: f64,
    /// Green in `[0, 1]`.
    pub g: f64,
    /// Blue in `[0, 1]`.
    pub b: f64,
    /// Alpha (opacity) in `[0, 1]`.
    pub a: f64,
}

impl ManimColor {
    /// Build from a `0xRRGGBB` integer (opaque). Usable in `const` context.
    pub const fn from_hex_const(rgb: u32) -> Self {
        ManimColor {
            r: ((rgb >> 16) & 0xFF) as f64 / 255.0,
            g: ((rgb >> 8) & 0xFF) as f64 / 255.0,
            b: (rgb & 0xFF) as f64 / 255.0,
            a: 1.0,
        }
    }

    /// Build from RGB floats, alpha 1.
    pub const fn from_rgb(r: f64, g: f64, b: f64) -> Self {
        ManimColor { r, g, b, a: 1.0 }
    }

    /// Build from RGBA floats.
    pub const fn from_rgba(r: f64, g: f64, b: f64, a: f64) -> Self {
        ManimColor { r, g, b, a }
    }

    /// Build from 8-bit components.
    pub fn from_rgb_u8(r: u8, g: u8, b: u8) -> Self {
        Self::from_rgb(r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0)
    }

    /// Parse `#RGB`, `#RRGGBB`, `#RRGGBBAA` (leading `#` optional).
    ///
    /// # Errors
    /// [`RnimError::InvalidColor`] on malformed input.
    pub fn from_hex(s: &str) -> Result<Self> {
        let h = s.trim().trim_start_matches('#');
        let bad = || RnimError::InvalidColor(s.to_string());
        let nib = |c: char| c.to_digit(16).ok_or_else(bad);
        let chars: Vec<char> = h.chars().collect();
        let (r, g, b, a) = match chars.len() {
            3 => {
                let v: Vec<u32> = chars
                    .iter()
                    .map(|&c| nib(c).map(|d| d * 17))
                    .collect::<Result<_>>()?;
                (v[0], v[1], v[2], 255)
            }
            6 | 8 => {
                let byte =
                    |i: usize| -> Result<u32> { Ok(nib(chars[i])? * 16 + nib(chars[i + 1])?) };
                (
                    byte(0)?,
                    byte(2)?,
                    byte(4)?,
                    if chars.len() == 8 { byte(6)? } else { 255 },
                )
            }
            _ => return Err(bad()),
        };
        Ok(ManimColor::from_rgba(
            r as f64 / 255.0,
            g as f64 / 255.0,
            b as f64 / 255.0,
            a as f64 / 255.0,
        ))
    }

    /// Parse a hex string or a name from the Manim palette (case-insensitive,
    /// e.g. `"BLUE_C"`, `"red"`).
    ///
    /// # Errors
    /// [`RnimError::InvalidColor`] if neither a valid hex string nor a known name.
    pub fn parse(s: &str) -> Result<Self> {
        if s.trim_start().starts_with('#') {
            return Self::from_hex(s);
        }
        let up = s.trim().to_ascii_uppercase();
        manim_colors::ALL
            .iter()
            .find(|(n, _)| *n == up)
            .map(|(_, c)| *c)
            .ok_or_else(|| RnimError::InvalidColor(s.to_string()))
    }

    /// Build from HSV (`h`, `s`, `v` in `[0, 1]`) with alpha.
    pub fn from_hsv(h: f64, s: f64, v: f64, alpha: f64) -> Self {
        let (r, g, b) = hsv_to_rgb(h, s, v);
        ManimColor::from_rgba(r, g, b, alpha)
    }

    /// `(r, g, b)`.
    pub fn to_rgb(&self) -> [f64; 3] {
        [self.r, self.g, self.b]
    }

    /// `(r, g, b, a)`.
    pub fn to_rgba(&self) -> [f64; 4] {
        [self.r, self.g, self.b, self.a]
    }

    /// `(r, g, b, a)` with the alpha replaced.
    pub fn to_rgba_with_alpha(&self, alpha: f64) -> [f64; 4] {
        [self.r, self.g, self.b, alpha]
    }

    /// Uppercase `#RRGGBB` (alpha dropped).
    pub fn to_hex(&self) -> String {
        let q = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        format!("#{:02X}{:02X}{:02X}", q(self.r), q(self.g), q(self.b))
    }

    /// `(h, s, v)` in `[0, 1]`.
    pub fn to_hsv(&self) -> [f64; 3] {
        let (mx, mn) = (
            self.r.max(self.g).max(self.b),
            self.r.min(self.g).min(self.b),
        );
        let d = mx - mn;
        let h = if d == 0.0 {
            0.0
        } else if mx == self.r {
            ((self.g - self.b) / d).rem_euclid(6.0) / 6.0
        } else if mx == self.g {
            ((self.b - self.r) / d + 2.0) / 6.0
        } else {
            ((self.r - self.g) / d + 4.0) / 6.0
        };
        [h, if mx == 0.0 { 0.0 } else { d / mx }, mx]
    }

    /// Same color with opacity `o`.
    pub fn opacity(&self, o: f64) -> Self {
        ManimColor { a: o, ..*self }
    }

    /// Linearly inverted color; alpha is kept unless `with_alpha`.
    pub fn invert(&self, with_alpha: bool) -> Self {
        ManimColor {
            r: 1.0 - self.r,
            g: 1.0 - self.g,
            b: 1.0 - self.b,
            a: if with_alpha { 1.0 - self.a } else { self.a },
        }
    }

    /// Interpolate in RGBA space (`alpha = 0` is `self`).
    pub fn interpolate(&self, other: &Self, alpha: f64) -> Self {
        let l = |a: f64, b: f64| a * (1.0 - alpha) + b * alpha;
        ManimColor {
            r: l(self.r, other.r),
            g: l(self.g, other.g),
            b: l(self.b, other.b),
            a: l(self.a, other.a),
        }
    }

    /// Blend towards black, keeping opacity (default blend 0.2).
    pub fn darker(&self, blend: f64) -> Self {
        self.interpolate(&manim_colors::BLACK, blend)
            .opacity(self.a)
    }

    /// Blend towards white, keeping opacity (default blend 0.2).
    pub fn lighter(&self, blend: f64) -> Self {
        self.interpolate(&manim_colors::WHITE, blend)
            .opacity(self.a)
    }

    /// Light or dark color that contrasts with `self` by YIQ luminance
    /// (`threshold` default 0.5; light default white, dark default black).
    pub fn contrasting(&self, threshold: f64, light: Option<Self>, dark: Option<Self>) -> Self {
        let y = 0.30 * self.r + 0.59 * self.g + 0.11 * self.b;
        if y < threshold {
            light.unwrap_or(manim_colors::WHITE)
        } else {
            dark.unwrap_or(manim_colors::BLACK)
        }
    }
}

impl Default for ManimColor {
    fn default() -> Self {
        manim_colors::WHITE
    }
}

impl From<(u8, u8, u8)> for ManimColor {
    fn from(c: (u8, u8, u8)) -> Self {
        ManimColor::from_rgb_u8(c.0, c.1, c.2)
    }
}

fn hsv_to_rgb(h: f64, s: f64, v: f64) -> (f64, f64, f64) {
    if s == 0.0 {
        return (v, v, v);
    }
    let i = (h * 6.0).floor();
    let f = h * 6.0 - i;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    match (i as i64).rem_euclid(6) {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    }
}

/// Linearly inverted color (see [`ManimColor::invert`]).
pub fn invert_color(c: ManimColor) -> ManimColor {
    c.invert(false)
}

/// Interpolate two colors.
pub fn interpolate_color(a: ManimColor, b: ManimColor, alpha: f64) -> ManimColor {
    a.interpolate(&b, alpha)
}

/// Mean RGB of colors with alpha 1 (`average_color`).
pub fn average_color(colors: &[ManimColor]) -> ManimColor {
    let n = colors.len().max(1) as f64;
    let s = colors.iter().fold([0.0; 3], |acc, c| {
        [acc[0] + c.r, acc[1] + c.g, acc[2] + c.b]
    });
    ManimColor::from_rgb(s[0] / n, s[1] / n, s[2] / n)
}

/// `length` colors evenly sampled along the gradient through `reference_colors`
/// (`color_gradient`). A single reference color is repeated; empty input gives empty output.
///
/// ```
/// use rnim_core::color::{color_gradient, manim_colors::{RED, BLUE}};
/// let g = color_gradient(&[RED, BLUE], 3);
/// assert_eq!(g[0], RED);
/// assert_eq!(g[2], BLUE);
/// ```
pub fn color_gradient(reference_colors: &[ManimColor], length: usize) -> Vec<ManimColor> {
    match reference_colors.len() {
        0 => return Vec::new(),
        1 => return vec![reference_colors[0]; length],
        _ => {}
    }
    let n = reference_colors.len();
    (0..length)
        .map(|k| {
            let pos = if length > 1 {
                k as f64 * (n - 1) as f64 / (length - 1) as f64
            } else {
                0.0
            };
            let i = (pos.floor() as usize).min(n - 1);
            let mut frac = pos - i as f64;
            if k == length - 1 || i + 1 >= n {
                frac = 1.0;
            }
            let (c0, c1) = if i + 1 < n {
                (reference_colors[i], reference_colors[i + 1])
            } else {
                (reference_colors[n - 2], reference_colors[n - 1])
            };
            let rgb = c0.interpolate(&c1, frac);
            ManimColor::from_rgb(rgb.r, rgb.g, rgb.b)
        })
        .collect()
}

/// Random color from Manim's main palette using the seeded RNG (`random_color`).
pub fn random_color(rng: &mut Rng) -> ManimColor {
    let all = manim_colors::ALL;
    all[rng.index(all.len())].1
}

/// Random color pushed halfway towards white (`random_bright_color`).
pub fn random_bright_color(rng: &mut Rng) -> ManimColor {
    let c = random_color(rng);
    ManimColor::from_rgb(0.5 * (c.r + 1.0), 0.5 * (c.g + 1.0), 0.5 * (c.b + 1.0))
}

//! Font registry and face loading.
//!
//! rnim ships a small font set (see `fonts/`, feature `bundled-fonts`, on by default) so text
//! rendering is deterministic and does not depend on the system. Families are resolved the way
//! Pango resolves them: a family name plus a weight and a slant selects the closest bundled
//! face.

use std::borrow::Cow;
use std::str::FromStr;

/// Font weight (Manim `weight` parameter values).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
    /// Thin (100).
    Thin,
    /// Ultra light (200).
    UltraLight,
    /// Light (300).
    Light,
    /// Normal (400).
    Normal,
    /// Book (500).
    Book,
    /// Medium (500).
    Medium,
    /// Semi bold (600).
    SemiBold,
    /// Bold (700).
    Bold,
    /// Ultra bold (800).
    UltraBold,
    /// Heavy (900).
    Heavy,
    /// Ultra heavy (1000).
    UltraHeavy,
}

impl Weight {
    fn numeric(self) -> u16 {
        match self {
            Weight::Thin => 100,
            Weight::UltraLight => 200,
            Weight::Light => 300,
            Weight::Normal => 400,
            Weight::Book => 500,
            Weight::Medium => 500,
            Weight::SemiBold => 600,
            Weight::Bold => 700,
            Weight::UltraBold => 800,
            Weight::Heavy => 900,
            Weight::UltraHeavy => 1000,
        }
    }
}

impl FromStr for Weight {
    type Err = std::convert::Infallible;

    /// Parse a Manim weight string (`"NORMAL"`, `"BOLD"`, ...).
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s.to_ascii_uppercase().as_str() {
            "THIN" => Weight::Thin,
            "ULTRALIGHT" => Weight::UltraLight,
            "LIGHT" => Weight::Light,
            "BOOK" => Weight::Book,
            "MEDIUM" => Weight::Medium,
            "SEMIBOLD" => Weight::SemiBold,
            "BOLD" => Weight::Bold,
            "ULTRABOLD" => Weight::UltraBold,
            "HEAVY" => Weight::Heavy,
            "ULTRAHEAVY" => Weight::UltraHeavy,
            _ => Weight::Normal,
        })
    }
}

/// Font slant (Manim `slant` parameter values).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slant {
    /// Upright.
    Normal,
    /// Italic.
    Italic,
    /// Oblique.
    Oblique,
}

impl FromStr for Slant {
    type Err = std::convert::Infallible;

    /// Parse a Manim slant string (`"NORMAL"`, `"ITALIC"`, `"OBLIQUE"`).
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s.to_ascii_uppercase().as_str() {
            "ITALIC" => Slant::Italic,
            "OBLIQUE" => Slant::Oblique,
            _ => Slant::Normal,
        })
    }
}



struct FaceVariant {
    family: &'static str,
    weight: u16,
    italic: bool,
    data: &'static [u8],
}

const FONT_FILES: &[FaceVariant] = &[
    FaceVariant { family: "DejaVu Sans", weight: 400, italic: false, data: include_bytes!("../fonts/dejavu/DejaVuSans.ttf") },
    FaceVariant { family: "DejaVu Sans", weight: 700, italic: false, data: include_bytes!("../fonts/dejavu/DejaVuSans-Bold.ttf") },
    FaceVariant { family: "DejaVu Sans", weight: 400, italic: true, data: include_bytes!("../fonts/dejavu/DejaVuSans-Oblique.ttf") },
    FaceVariant { family: "DejaVu Sans", weight: 700, italic: true, data: include_bytes!("../fonts/dejavu/DejaVuSans-BoldOblique.ttf") },
    FaceVariant { family: "DejaVu Serif", weight: 400, italic: false, data: include_bytes!("../fonts/dejavu/DejaVuSerif.ttf") },
    FaceVariant { family: "DejaVu Serif", weight: 700, italic: false, data: include_bytes!("../fonts/dejavu/DejaVuSerif-Bold.ttf") },
    FaceVariant { family: "DejaVu Serif", weight: 400, italic: true, data: include_bytes!("../fonts/dejavu/DejaVuSerif-Italic.ttf") },
    FaceVariant { family: "DejaVu Serif", weight: 700, italic: true, data: include_bytes!("../fonts/dejavu/DejaVuSerif-BoldItalic.ttf") },
    FaceVariant { family: "DejaVu Sans Mono", weight: 400, italic: false, data: include_bytes!("../fonts/dejavu/DejaVuSansMono.ttf") },
    FaceVariant { family: "DejaVu Sans Mono", weight: 700, italic: false, data: include_bytes!("../fonts/dejavu/DejaVuSansMono-Bold.ttf") },
    FaceVariant { family: "DejaVu Sans Mono", weight: 400, italic: true, data: include_bytes!("../fonts/dejavu/DejaVuSansMono-Oblique.ttf") },
    FaceVariant { family: "DejaVu Sans Mono", weight: 700, italic: true, data: include_bytes!("../fonts/dejavu/DejaVuSansMono-BoldOblique.ttf") },
    FaceVariant { family: "Noto Sans Devanagari", weight: 400, italic: false, data: include_bytes!("../fonts/noto/NotoSansDevanagari-Regular.ttf") },
    FaceVariant { family: "Noto Sans Devanagari", weight: 700, italic: false, data: include_bytes!("../fonts/noto/NotoSansDevanagari-Bold.ttf") },
    FaceVariant { family: "Noto Naskh Arabic", weight: 400, italic: false, data: include_bytes!("../fonts/noto/NotoNaskhArabic-Regular.ttf") },
    FaceVariant { family: "Noto Naskh Arabic", weight: 700, italic: false, data: include_bytes!("../fonts/noto/NotoNaskhArabic-Bold.ttf") },
    #[cfg(feature = "bundled-cm")]
    FaceVariant { family: "Latin Modern Roman", weight: 400, italic: false, data: include_bytes!("../fonts/lmodern/lmroman10-regular.otf") },
    #[cfg(feature = "bundled-cm")]
    FaceVariant { family: "Latin Modern Roman", weight: 700, italic: false, data: include_bytes!("../fonts/lmodern/lmroman10-bold.otf") },
    #[cfg(feature = "bundled-cm")]
    FaceVariant { family: "Latin Modern Roman", weight: 400, italic: true, data: include_bytes!("../fonts/lmodern/lmroman10-italic.otf") },
    #[cfg(feature = "bundled-cm")]
    FaceVariant { family: "Latin Modern Roman", weight: 700, italic: true, data: include_bytes!("../fonts/lmodern/lmroman10-bolditalic.otf") },
    #[cfg(feature = "bundled-cm")]
    FaceVariant { family: "Latin Modern Sans", weight: 400, italic: false, data: include_bytes!("../fonts/lmodern/lmsans10-regular.otf") },
    #[cfg(feature = "bundled-cm")]
    FaceVariant { family: "Latin Modern Sans", weight: 700, italic: false, data: include_bytes!("../fonts/lmodern/lmsans10-bold.otf") },
    #[cfg(feature = "bundled-cm")]
    FaceVariant { family: "Latin Modern Sans", weight: 400, italic: true, data: include_bytes!("../fonts/lmodern/lmsans10-oblique.otf") },
    #[cfg(feature = "bundled-cm")]
    FaceVariant { family: "Latin Modern Sans", weight: 700, italic: true, data: include_bytes!("../fonts/lmodern/lmsans10-boldoblique.otf") },
];

/// Resolved face data.
pub struct FaceData {
    data: &'static [u8],
    face: ttf_parser::Face<'static>,
}

impl FaceData {
    /// Parse a face from its bytes.
    pub fn parse(data: &'static [u8]) -> Self {
        let face = ttf_parser::Face::parse(data, 0).expect("bundled font is a valid TTF");
        FaceData { data, face }
    }

    /// Raw font bytes.
    pub fn data(&self) -> &'static [u8] {
        self.data
    }

    /// Units per em.
    pub fn units_per_em(&self) -> u16 {
        self.face.units_per_em()
    }

    /// Ascender in font units (hhea), used for the first-line baseline.
    pub fn ascender(&self) -> i16 {
        self.face.ascender()
    }

    /// Advance width in font units for a glyph id.
    pub fn advance(&self, glyph_id: u16) -> u16 {
        self.face.glyph_hor_advance(ttf_parser::GlyphId(glyph_id)).unwrap_or(0)
    }

    /// Whether the font contains a glyph for `c`.
    pub fn has_glyph(&self, c: char) -> bool {
        self.face.glyph_index(c).is_some()
    }
}

/// Resolve a font family, weight and slant to face data.
///
/// Unknown families (and the empty string) fall back to the bundled default `DejaVu Sans`
/// like Pango falls back to its default family. Weight/slant pick the closest bundled face.
pub fn resolve(family: &str, weight: Weight, slant: Slant) -> FaceData {
    let family = normalize_family(family);
    let w = weight.numeric();
    let italic = matches!(slant, Slant::Italic | Slant::Oblique);

    let mut best: Option<&FaceVariant> = None;
    let mut best_score = i64::MAX;
    for v in FONT_FILES {
        if v.family != family {
            continue;
        }
        let score = (v.weight as i64 - w as i64).abs() * 2 + i64::from(v.italic != italic);
        if score < best_score {
            best_score = score;
            best = Some(v);
        }
    }
    let data = best.map(|v| v.data).or_else(|| {
        #[cfg(feature = "system-fonts")]
        {
            system::find(&family, w, italic)
        }
        #[cfg(not(feature = "system-fonts"))]
        {
            let _ = (family, w, italic);
            None
        }
    });
    let data = data.unwrap_or_else(|| {
        FONT_FILES
            .iter()
            .find(|v| v.family == "DejaVu Sans" && v.weight == 400 && !v.italic)
            .expect("default DejaVu Sans is bundled")
            .data
    });
    FaceData::parse(data)
}

fn normalize_family(family: &str) -> Cow<'_, str> {
    let f = family.trim();
    if f.is_empty() || f.eq_ignore_ascii_case("sans-serif") {
        Cow::Borrowed("DejaVu Sans")
    } else {
        Cow::Borrowed(f)
    }
}

/// System font lookup (feature `system-fonts`): scans the usual font
/// directories once, then matches families by name with weight/slant scoring
/// like the bundled table. Loaded face bytes live for the process lifetime
/// (a bounded, one-time cost).
#[cfg(feature = "system-fonts")]
mod system {
    use std::collections::HashMap;
    use std::path::{Path, PathBuf};
    use std::sync::{LazyLock, Mutex};

    pub struct SystemFace {
        pub weight: u16,
        pub italic: bool,
        pub data: &'static [u8],
    }

    static SYSTEM_FONTS: LazyLock<Mutex<Option<HashMap<String, Vec<SystemFace>>>>> =
        LazyLock::new(|| Mutex::new(None));

    fn dirs() -> Vec<PathBuf> {
        let mut v = Vec::new();
        if let Some(h) = std::env::var_os("HOME") {
            let h = PathBuf::from(h);
            v.push(h.join(".fonts"));
            v.push(h.join(".local/share/fonts"));
        }
        for p in [
            "/usr/share/fonts",
            "/usr/local/share/fonts",
            "/Library/Fonts",
            "/System/Library/Fonts",
        ] {
            v.push(PathBuf::from(p));
        }
        if let Some(w) = std::env::var_os("WINDIR") {
            v.push(PathBuf::from(w).join("Fonts"));
        }
        v
    }

    fn walk(dir: &Path, map: &mut HashMap<String, Vec<SystemFace>>, depth: usize) {
        if depth > 6 {
            return;
        }
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, map, depth + 1);
                continue;
            }
            let ext = p.extension().and_then(|x| x.to_str()).unwrap_or("");
            if ext.eq_ignore_ascii_case("ttf") || ext.eq_ignore_ascii_case("otf") {
                if let Some(f) = parse_face(&p) {
                    map.entry(f.family.to_lowercase())
                        .or_default()
                        .push(SystemFace { weight: f.weight, italic: f.italic, data: f.data });
                }
            }
        }
    }

    struct Parsed {
        family: String,
        weight: u16,
        italic: bool,
        data: &'static [u8],
    }

    fn parse_face(p: &Path) -> Option<Parsed> {
        let bytes = std::fs::read(p).ok()?;
        let face = ttf_parser::Face::parse(&bytes, 0).ok()?;
        let family = face
            .names()
            .into_iter()
            .find(|n| {
                n.name_id == ttf_parser::name_id::TYPOGRAPHIC_FAMILY
                    || n.name_id == ttf_parser::name_id::FAMILY
            })
            .and_then(|n| n.to_string())
            .or_else(|| p.file_stem().and_then(|s| s.to_str()).map(String::from))?;
        let weight = face.tables().os2.map(|o| o.weight().to_number()).unwrap_or(400);
        let lower = family.to_lowercase();
        let italic = lower.contains("italic") || lower.contains("oblique");
        let data: &'static [u8] = Box::leak(bytes.into_boxed_slice());
        Some(Parsed { family, weight, italic, data })
    }

    /// Resolve `family` (already normalized) among system fonts; `None` if no
    /// match or no system font directory is readable.
    pub fn find(family: &str, weight: u16, italic: bool) -> Option<&'static [u8]> {
        let mut guard = SYSTEM_FONTS.lock().ok()?;
        if guard.is_none() {
            let mut map: HashMap<String, Vec<SystemFace>> = HashMap::new();
            for root in dirs() {
                if root.exists() {
                    walk(&root, &mut map, 0);
                }
            }
            *guard = Some(map);
        }
        let map = guard.as_ref()?;
        let candidates = map.get(&family.to_lowercase())?;
        let mut best: Option<&SystemFace> = None;
        let mut best_score = i64::MAX;
        for f in candidates {
            let score = (i64::from(f.weight) - i64::from(weight)).abs() * 2
                + i64::from(f.italic != italic);
            if score < best_score {
                best_score = score;
                best = Some(f);
            }
        }
        best.map(|f| f.data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_default_to_dejavu_sans() {
        let f = resolve("", Weight::Normal, Slant::Normal);
        assert!(f.units_per_em() == 2048);
        assert_eq!(f.ascender(), 1901);
    }

    #[test]
    fn resolves_unknown_family_to_default() {
        let f = resolve("No Such Font XYZ", Weight::Normal, Slant::Normal);
        assert_eq!(f.ascender(), 1901);
    }

    #[cfg(feature = "system-fonts")]
    #[test]
    fn system_fonts_do_not_break_resolution() {
        // Bundled families still resolve identically.
        let f = resolve("DejaVu Sans", Weight::Bold, Slant::Normal);
        assert_eq!(f.ascender(), 1901);
        // Unknown families fall back to the bundled default even when the scan
        // is enabled (no panic, deterministic).
        let g = resolve("Arial", Weight::Normal, Slant::Normal);
        assert!(g.units_per_em() > 0);
    }

    #[test]
    fn resolves_bold_italic_bundled_faces() {
        let f = resolve("DejaVu Sans", Weight::Bold, Slant::Italic);
        assert_eq!(f.ascender(), 1901);
        // Bold Oblique face has a different glyph set; just check it parses.
        let _ = resolve("DejaVu Serif", Weight::Bold, Slant::Italic);
        let _ = resolve("DejaVu Sans Mono", Weight::Normal, Slant::Normal);
        let _ = resolve("Noto Sans Devanagari", Weight::Normal, Slant::Normal);
        let _ = resolve("Noto Naskh Arabic", Weight::Bold, Slant::Normal);
    }
}

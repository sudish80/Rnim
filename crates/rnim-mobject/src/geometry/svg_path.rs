//! Minimal SVG path-data parser (commands `M m L l H h V v C c Q q Z z`) used by [`super::brace`].
//! Full SVG import arrives with `rnim-svg` in Phase 9.

use rnim_core::Vec3;

/// Parse path data into cubic-Bezier points in Manim's layout (`VMobjectFromSVGPath`):
/// 4 points per curve, lines and quads converted to cubics, subpaths closed by `z`.
pub(crate) fn parse_to_points(d: &str) -> Vec<Vec3> {
    let mut tokens: Vec<Tok> = Vec::new();
    let b: Vec<char> = d.chars().collect();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c.is_ascii_alphabetic() && c != 'e' && c != 'E' {
            tokens.push(Tok::Cmd(c));
            i += 1;
        } else if c.is_ascii_digit() || c == '-' || c == '+' || c == '.' {
            let start = i;
            i += 1;
            let mut seen_dot = c == '.';
            while i < b.len() {
                let ch = b[i];
                if ch.is_ascii_digit() {
                    i += 1;
                } else if ch == '.' && !seen_dot {
                    seen_dot = true;
                    i += 1;
                } else if (ch == 'e' || ch == 'E') && i + 1 < b.len() {
                    i += 1;
                    if b[i] == '-' || b[i] == '+' {
                        i += 1;
                    }
                } else {
                    break;
                }
            }
            let s: String = b[start..i].iter().collect();
            tokens.push(Tok::Num(s.parse().unwrap_or(0.0)));
        } else {
            i += 1;
        }
    }

    let mut pts: Vec<Vec3> = Vec::new();
    let (mut cur, mut start) = (Vec3::ZERO, Vec3::ZERO);
    let mut last_move = Vec3::ZERO;
    let mut last_true = Vec3::ZERO;
    let mut idx = 0;
    let mut cmd = ' ';
    let line = |pts: &mut Vec<Vec3>, a: Vec3, e: Vec3| {
        pts.extend([a, (a + a + e) / 3.0, (a + e + e) / 3.0, e])
    };
    let num = |idx: &mut usize, toks: &[Tok]| -> Option<f64> {
        if let Some(Tok::Num(n)) = toks.get(*idx) {
            *idx += 1;
            Some(*n)
        } else {
            None
        }
    };
    while idx < tokens.len() {
        if let Tok::Cmd(c) = tokens[idx] {
            cmd = c;
            idx += 1;
            if c == 'z' || c == 'Z' {
                if (last_move - last_true).length() > 0.0001 {
                    line(&mut pts, last_move, last_true);
                }
                cur = start;
                last_move = last_true;
                continue;
            }
        }
        let rel = cmd.is_ascii_lowercase();
        let base = if rel { cur } else { Vec3::ZERO };
        match cmd.to_ascii_uppercase() {
            'M' => {
                let (Some(x), Some(y)) = (num(&mut idx, &tokens), num(&mut idx, &tokens)) else {
                    break;
                };
                cur = base + Vec3::new(x, y, 0.0);
                start = cur;
                last_move = cur;
                last_true = cur;
                cmd = if rel { 'l' } else { 'L' };
            }
            'L' => {
                let (Some(x), Some(y)) = (num(&mut idx, &tokens), num(&mut idx, &tokens)) else {
                    break;
                };
                let e = base + Vec3::new(x, y, 0.0);
                line(&mut pts, cur, e);
                cur = e;
                last_move = e;
            }
            'H' => {
                let Some(x) = num(&mut idx, &tokens) else {
                    break;
                };
                let e = Vec3::new(if rel { cur.x + x } else { x }, cur.y, 0.0);
                line(&mut pts, cur, e);
                cur = e;
                last_move = e;
            }
            'V' => {
                let Some(y) = num(&mut idx, &tokens) else {
                    break;
                };
                let e = Vec3::new(cur.x, if rel { cur.y + y } else { y }, 0.0);
                line(&mut pts, cur, e);
                cur = e;
                last_move = e;
            }
            'C' => {
                let mut v = [0.0; 6];
                for slot in v.iter_mut() {
                    let Some(n) = num(&mut idx, &tokens) else {
                        return pts;
                    };
                    *slot = n;
                }
                let (c1, c2, e) = (
                    base + Vec3::new(v[0], v[1], 0.0),
                    base + Vec3::new(v[2], v[3], 0.0),
                    base + Vec3::new(v[4], v[5], 0.0),
                );
                pts.extend([cur, c1, c2, e]);
                cur = e;
                last_move = e;
            }
            'Q' => {
                let mut v = [0.0; 4];
                for slot in v.iter_mut() {
                    let Some(n) = num(&mut idx, &tokens) else {
                        return pts;
                    };
                    *slot = n;
                }
                let (cp, e) = (
                    base + Vec3::new(v[0], v[1], 0.0),
                    base + Vec3::new(v[2], v[3], 0.0),
                );
                pts.extend([cur, (cur + cp + cp) / 3.0, (cp + cp + e) / 3.0, e]);
                cur = e;
                last_move = e;
            }
            _ => break,
        }
    }
    pts
}

enum Tok {
    Cmd(char),
    Num(f64),
}

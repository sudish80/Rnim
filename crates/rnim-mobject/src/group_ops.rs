//! Submobject-list operations: arrange, grid layout, sort, shuffle, z-order.

use crate::tree::{MobjectId, MobjectTree};
use rnim_core::constants::*;
use rnim_core::error::{Result, RnimError};
use rnim_core::rng::Rng;
use rnim_core::Vec3;

/// Options for [`MobjectTree::arrange_in_grid`] (`Mobject.arrange_in_grid` kwargs).
#[derive(Clone, Debug)]
pub struct GridOptions {
    /// Number of rows (`None`: derived).
    pub rows: Option<usize>,
    /// Number of columns (`None`: derived).
    pub cols: Option<usize>,
    /// Horizontal and vertical buffer between cells.
    pub buff: (f64, f64),
    /// Alignment of each mobject within its cell.
    pub cell_alignment: Vec3,
    /// Per-row vertical alignment: `'u'`, `'c'`, `'d'`.
    pub row_alignments: Option<Vec<char>>,
    /// Per-column horizontal alignment: `'l'`, `'c'`, `'r'`.
    pub col_alignments: Option<Vec<char>>,
    /// Fixed row heights (`None` entries are measured).
    pub row_heights: Option<Vec<Option<f64>>>,
    /// Fixed column widths (`None` entries are measured).
    pub col_widths: Option<Vec<Option<f64>>>,
    /// Fill order: `"rd"`, `"dr"`, `"ld"`, `"dl"`, `"ru"`, `"ur"`, `"lu"`, `"ul"`.
    pub flow_order: String,
}

impl Default for GridOptions {
    fn default() -> Self {
        GridOptions {
            rows: None,
            cols: None,
            buff: (MED_SMALL_BUFF, MED_SMALL_BUFF),
            cell_alignment: ORIGIN,
            row_alignments: None,
            col_alignments: None,
            row_heights: None,
            col_widths: None,
            flow_order: "rd".into(),
        }
    }
}

fn sign(x: f64) -> f64 {
    if x == 0.0 {
        0.0
    } else {
        x.signum()
    }
}

impl MobjectTree {
    /// Arrange the submobjects in a line along `direction` and center the group (`arrange`).
    pub fn arrange(
        &mut self,
        id: MobjectId,
        direction: Vec3,
        buff: f64,
        center: bool,
        aligned_edge: Vec3,
    ) {
        let kids = self.children(id).to_vec();
        for w in kids.windows(2) {
            self.next_to(w[1], w[0], direction, buff, aligned_edge);
        }
        if center {
            self.center(id);
        }
    }

    /// Arrange the submobjects on a grid (`arrange_in_grid`).
    ///
    /// # Errors
    /// [`RnimError::InvalidArgument`] if the grid is too small, an alignment/size list has the
    /// wrong length, or `flow_order` is unknown.
    pub fn arrange_in_grid(&mut self, id: MobjectId, o: &GridOptions) -> Result<()> {
        let mobs: Vec<MobjectId> = self.children(id).to_vec();
        let start_pos = self.get_center(id);
        let init = |num: Option<usize>, a: Option<usize>, s: Option<usize>| num.or(a).or(s);
        let mut cols = init(
            o.cols,
            o.col_alignments.as_ref().map(|v| v.len()),
            o.col_widths.as_ref().map(|v| v.len()),
        );
        let mut rows = init(
            o.rows,
            o.row_alignments.as_ref().map(|v| v.len()),
            o.row_heights.as_ref().map(|v| v.len()),
        );
        let n = mobs.len();
        if rows.is_none() && cols.is_none() {
            cols = Some((n as f64).sqrt().ceil() as usize);
        }
        let rows = rows
            .take()
            .unwrap_or_else(|| n.div_ceil(cols.unwrap_or(1).max(1)));
        let cols = cols.unwrap_or_else(|| n.div_ceil(rows.max(1)));
        if rows * cols < n {
            return Err(RnimError::InvalidArgument(
                "Too few rows and columns to fit all submobjects.".into(),
            ));
        }
        let (buff_x, buff_y) = o.buff;
        let row_al: Vec<Vec3> = match &o.row_alignments {
            None => vec![o.cell_alignment * RIGHT; rows],
            Some(v) if v.len() != rows => {
                return Err(RnimError::InvalidArgument(
                    "row_alignments has a mismatching size.".into(),
                ))
            }
            Some(v) => v
                .iter()
                .map(|c| match c {
                    'u' => Ok(UP),
                    'c' => Ok(ORIGIN),
                    'd' => Ok(DOWN),
                    _ => Err(RnimError::InvalidArgument(format!(
                        "row alignment `{c}` must be one of u, c, d"
                    ))),
                })
                .collect::<Result<_>>()?,
        };
        let col_al: Vec<Vec3> = match &o.col_alignments {
            None => vec![o.cell_alignment * UP; cols],
            Some(v) if v.len() != cols => {
                return Err(RnimError::InvalidArgument(
                    "col_alignments has a mismatching size.".into(),
                ))
            }
            Some(v) => v
                .iter()
                .map(|c| match c {
                    'l' => Ok(LEFT),
                    'c' => Ok(ORIGIN),
                    'r' => Ok(RIGHT),
                    _ => Err(RnimError::InvalidArgument(format!(
                        "col alignment `{c}` must be one of l, c, r"
                    ))),
                })
                .collect::<Result<_>>()?,
        };
        let flow = |r: usize, c: usize| -> Result<usize> {
            Ok(match o.flow_order.as_str() {
                "dr" => rows - r - 1 + c * rows,
                "dl" => rows - r - 1 + (cols - c - 1) * rows,
                "ur" => r + c * rows,
                "ul" => r + (cols - c - 1) * rows,
                "rd" => (rows - r - 1) * cols + c,
                "ld" => (rows - r - 1) * cols + (cols - c - 1),
                "ru" => r * cols + c,
                "lu" => r * cols + (cols - c - 1),
                _ => {
                    return Err(RnimError::InvalidArgument(
                        "flow_order must be one of the following values: \"dr\", \"rd\", \"ld\" \"dl\", \"ru\", \"ur\", \"lu\", \"ul\".".into(),
                    ))
                }
            })
        };
        let mut row_al = row_al;
        row_al.reverse();
        let mut row_heights = o.row_heights.clone();
        if let Some(h) = row_heights.as_mut() {
            h.reverse();
        }
        let mut grid: Vec<Vec<Option<MobjectId>>> = Vec::with_capacity(rows);
        for r in 0..rows {
            let mut row = Vec::with_capacity(cols);
            for c in 0..cols {
                row.push(mobs.get(flow(r, c)?).copied());
            }
            grid.push(row);
        }
        let h_of = |t: &MobjectTree, m: Option<MobjectId>| m.map_or(0.0, |m| t.get_height(m));
        let w_of = |t: &MobjectTree, m: Option<MobjectId>| m.map_or(0.0, |m| t.get_width(m));
        let measured_h: Vec<f64> = (0..rows)
            .map(|r| {
                (0..cols)
                    .map(|c| h_of(self, grid[r][c]))
                    .fold(0.0, f64::max)
            })
            .collect();
        let measured_w: Vec<f64> = (0..cols)
            .map(|c| {
                (0..rows)
                    .map(|r| w_of(self, grid[r][c]))
                    .fold(0.0, f64::max)
            })
            .collect();
        let sizes = |given: &Option<Vec<Option<f64>>>,
                     num: usize,
                     measured: &[f64],
                     name: &str|
         -> Result<Vec<f64>> {
            match given {
                None => Ok(measured.to_vec()),
                Some(v) if v.len() != num => Err(RnimError::InvalidArgument(format!(
                    "{name} has a mismatching size."
                ))),
                Some(v) => Ok(v
                    .iter()
                    .enumerate()
                    .map(|(i, s)| s.unwrap_or(measured[i]))
                    .collect()),
            }
        };
        let heights = sizes(&row_heights, rows, &measured_h, "row_heights")?;
        let widths = sizes(&o.col_widths, cols, &measured_w, "col_widths")?;
        let mut y = 0.0;
        for r in 0..rows {
            let mut x = 0.0;
            for c in 0..cols {
                if let Some(m) = grid[r][c] {
                    let al = row_al[r] + col_al[c];
                    // `move_to(Line(a, b), al)` targets the bounding-box critical point of the cell.
                    let center = Vec3::new(x + widths[c] / 2.0, y + heights[r] / 2.0, 0.0);
                    let target = center
                        + Vec3::new(
                            sign(al.x) * widths[c] / 2.0,
                            sign(al.y) * heights[r] / 2.0,
                            0.0,
                        );
                    self.move_to(m, target, al, Vec3::ONE);
                }
                x += widths[c] + buff_x;
            }
            y += heights[r] + buff_y;
        }
        self.move_to(id, start_pos, ORIGIN, Vec3::ONE);
        Ok(())
    }

    /// Sort submobjects by `key(center)` (`sort`).
    pub fn sort_submobjects(&mut self, id: MobjectId, key: impl Fn(Vec3) -> f64) {
        let mut kids = self.children(id).to_vec();
        kids.sort_by(|&a, &b| key(self.get_center(a)).total_cmp(&key(self.get_center(b))));
        if let Some(n) = self.node_mut_opt(id) {
            n.children = kids;
        }
    }

    /// Shuffle submobjects with a seeded RNG (`shuffle`).
    pub fn shuffle_submobjects(&mut self, id: MobjectId, rng: &mut Rng, recursive: bool) {
        if recursive {
            for c in self.children(id).to_vec() {
                self.shuffle_submobjects(c, rng, true);
            }
        }
        if let Some(n) = self.node_mut_opt(id) {
            rng.shuffle(&mut n.children);
        }
    }

    /// Reverse the submobject order (`invert`).
    pub fn invert_submobjects(&mut self, id: MobjectId, recursive: bool) {
        if recursive {
            for c in self.children(id).to_vec() {
                self.invert_submobjects(c, true);
            }
        }
        if let Some(n) = self.node_mut_opt(id) {
            n.children.reverse();
        }
    }

    /// Move `children` to the front of `parent`'s submobject list (drawn first, `add_to_back`).
    pub fn add_to_back(&mut self, parent: MobjectId, children: &[MobjectId]) {
        if let Some(n) = self.node_mut_opt(parent) {
            n.children.retain(|c| !children.contains(c));
            let mut new = children.to_vec();
            new.dedup();
            new.extend(n.children.iter().copied());
            n.children = new;
        }
    }
}

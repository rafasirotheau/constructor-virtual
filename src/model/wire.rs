use crate::model::ColorRef;

/// Orthogonal 6-vertex (5-segment) wire (`Cable`).
#[derive(Debug, Clone)]
pub struct Cable {
    /// 6 polyline vertices V0..V5 in canvas coordinates.
    pub v: [(i32, i32); 6],
    /// Immutable wire color (`COLORREF`, default blue `0x00FF0000`).
    pub color: ColorRef,
    /// Stroke thickness in pixels (default 5).
    pub width: i32,
    /// Board ID at endpoint V0.
    pub board_id_a: i32,
    /// Board ID at endpoint V5.
    pub board_id_b: i32,
    /// Resolved port index on board_id_a.
    pub port_idx_a: Option<usize>,
    /// Resolved port index on board_id_b.
    pub port_idx_b: Option<usize>,
    /// Locked departure orientation during interactive creation: Some(true) = H-first, Some(false) = V-first.
    pub h_first: Option<bool>,
}

impl Cable {
    pub fn start_new(
        start: (i32, i32),
        board_id_a: i32,
        port_idx_a: usize,
        color: ColorRef,
    ) -> Self {
        Self {
            v: [start; 6],
            color,
            width: 5,
            board_id_a,
            board_id_b: -1,
            port_idx_a: Some(port_idx_a),
            port_idx_b: None,
            h_first: None,
        }
    }

    pub fn from_serialized(
        color: ColorRef,
        width: i32,
        v: [(i32, i32); 6],
        board_id_a: i32,
        board_id_b: i32,
    ) -> Self {
        Self {
            v,
            color,
            width,
            board_id_a,
            board_id_b,
            port_idx_a: None,
            port_idx_b: None,
            h_first: None,
        }
    }

    /// Update rubber-band orthogonal routing from V0 to `cursor` while creating a wire.
    /// Locks departure orientation once |dx| > 4 or |dy| > 4, placing bends so interior segments
    /// V1-V2, V2-V3, V3-V4 exist and can be reshaped afterward.
    pub fn update_creation(&mut self, cursor: (i32, i32)) {
        let (x0, y0) = self.v[0];
        let (x5, y5) = cursor;
        let dx = (x5 - x0).abs();
        let dy = (y5 - y0).abs();

        if self.h_first.is_none() && (dx > 4 || dy > 4) {
            self.h_first = Some(dx >= dy);
        }

        let horizontal_first = self.h_first.unwrap_or(dx >= dy);
        if horizontal_first {
            // H -> V -> H -> V -> H style with midpoint splits so V1-V2, V2-V3, V3-V4 are editable
            let mx = (x0 + x5) / 2;
            let my = (y0 + y5) / 2;
            self.v[1] = (mx, y0);
            self.v[2] = (mx, my);
            self.v[3] = (mx, y5);
            self.v[4] = (x5, y5);
            self.v[5] = (x5, y5);
            // Better: keep V0-V1 as short stub or half, V1-V2 horizontal/vertical, V2-V3 middle, V3-V4
            // Specifically:
            // V0 = (x0, y0)
            // V1 = (x0, y0) -> wait: if V0==V1, then V0-V1 has zero length, and V1-V2 goes (x0,y0)->(mx,y0),
            // V2-V3 goes (mx,y0)->(mx,y5), V3-V4 goes (mx,y5)->(x5,y5), V4-V5 is (x5,y5)->(x5,y5).
            // That makes ALL visible segments interior (V1-V2, V2-V3, V3-V4) editable when first created,
            // and dragging V1-V2 vertically automatically creates a non-zero V0-V1 vertical stub!
            self.v[1] = (x0, y0);
            self.v[2] = (mx, y0);
            self.v[3] = (mx, y5);
            self.v[4] = (x5, y5);
            self.v[5] = (x5, y5);
        } else {
            let my = (y0 + y5) / 2;
            self.v[1] = (x0, y0);
            self.v[2] = (x0, my);
            self.v[3] = (x5, my);
            self.v[4] = (x5, y5);
            self.v[5] = (x5, y5);
        }
    }

    /// Hit-test ONLY the 3 interior editable segments:
    /// seg 1 = V1-V2, seg 2 = V2-V3, seg 3 = V3-V4 (per spec §5.3).
    /// Returns `Some(seg_idx)` in `1..=3` if `(px, py)` lies within `tolerance` px of that segment.
    pub fn hit_test_interior(&self, px: i32, py: i32) -> Option<usize> {
        let tol = (self.width / 2).max(3) + 2;
        for seg in 1..=3 {
            let (ax, ay) = self.v[seg];
            let (bx, by) = self.v[seg + 1];
            if ax == bx && ay == by {
                continue;
            }
            if point_near_orthogonal_segment(px, py, ax, ay, bx, by, tol) {
                return Some(seg);
            }
        }
        None
    }

    /// Translate an interior segment (`seg` in 1..=3) perpendicular to its axis (`Cable::Modifica`),
    /// preserving orthogonal connectivity while keeping V0 and V5 anchored.
    pub fn reshape_segment(&mut self, seg: usize, cursor: (i32, i32)) {
        if !(1..=3).contains(&seg) {
            return;
        }
        let (ax, ay) = self.v[seg];
        let (bx, by) = self.v[seg + 1];

        let is_horizontal = (ay == by) && (ax != bx);
        let is_vertical = (ax == bx) && (ay != by);

        if is_horizontal {
            let new_y = cursor.1;
            self.v[seg].1 = new_y;
            self.v[seg + 1].1 = new_y;
            // Maintain orthogonality with adjacent outer anchors if needed:
            // V0 stays fixed; V0-V1 is vertical if V1.x == V0.x.
            if seg == 1 {
                self.v[1].0 = self.v[0].0;
            }
            if seg == 3 {
                self.v[4].0 = self.v[5].0;
            }
        } else if is_vertical {
            let new_x = cursor.0;
            self.v[seg].0 = new_x;
            self.v[seg + 1].0 = new_x;
            if seg == 1 {
                self.v[1].1 = self.v[0].1;
            }
            if seg == 3 {
                self.v[4].1 = self.v[5].1;
            }
        }
    }

    /// Shift attached endpoints when a board moves by `(dx, dy)` (`Cable::Desplaza`).
    pub fn shift_for_board(&mut self, moved_board_id: i32, dx: i32, dy: i32) {
        let a_moved = self.board_id_a == moved_board_id;
        let b_moved = self.board_id_b == moved_board_id;
        if a_moved && b_moved {
            for pt in &mut self.v {
                pt.0 += dx;
                pt.1 += dy;
            }
            return;
        }
        if a_moved {
            let old_v0 = self.v[0];
            self.v[0].0 += dx;
            self.v[0].1 += dy;
            // Keep V0-V1-V2 orthogonal
            if self.v[1] == old_v0 {
                self.v[1] = self.v[0];
                if self.v[2].1 == old_v0.1 {
                    self.v[2].1 += dy;
                } else if self.v[2].0 == old_v0.0 {
                    self.v[2].0 += dx;
                }
            } else if self.v[1].0 == old_v0.0 {
                self.v[1].0 += dx;
                if self.v[2].0 == old_v0.0 {
                    self.v[2].0 += dx;
                }
            } else if self.v[1].1 == old_v0.1 {
                self.v[1].1 += dy;
                if self.v[2].1 == old_v0.1 {
                    self.v[2].1 += dy;
                }
            } else {
                self.v[1].0 += dx;
                self.v[1].1 += dy;
            }
        }
        if b_moved {
            let old_v5 = self.v[5];
            self.v[5].0 += dx;
            self.v[5].1 += dy;
            if self.v[4] == old_v5 {
                self.v[4] = self.v[5];
                if self.v[3].1 == old_v5.1 {
                    self.v[3].1 += dy;
                } else if self.v[3].0 == old_v5.0 {
                    self.v[3].0 += dx;
                }
            } else if self.v[4].0 == old_v5.0 {
                self.v[4].0 += dx;
                if self.v[3].0 == old_v5.0 {
                    self.v[3].0 += dx;
                }
            } else if self.v[4].1 == old_v5.1 {
                self.v[4].1 += dy;
                if self.v[3].1 == old_v5.1 {
                    self.v[3].1 += dy;
                }
            } else {
                self.v[4].0 += dx;
                self.v[4].1 += dy;
            }
        }
    }

    /// Generate chamfered polyline points with 3 px corner chamfers (`Cable::Redondea`).
    pub fn chamfered_points(&self) -> Vec<(f32, f32)> {
        // Deduplicate consecutive identical vertices
        let mut pts: Vec<(i32, i32)> = Vec::with_capacity(6);
        for &p in &self.v {
            if pts.last().copied() != Some(p) {
                pts.push(p);
            }
        }
        if pts.len() <= 2 {
            return pts.into_iter().map(|(x, y)| (x as f32, y as f32)).collect();
        }

        let mut out = Vec::with_capacity(pts.len() * 2);
        out.push((pts[0].0 as f32, pts[0].1 as f32));

        for i in 1..(pts.len() - 1) {
            let prev = pts[i - 1];
            let curr = pts[i];
            let next = pts[i + 1];

            let dx1 = (curr.0 - prev.0) as f32;
            let dy1 = (curr.1 - prev.1) as f32;
            let len1 = (dx1 * dx1 + dy1 * dy1).sqrt();

            let dx2 = (next.0 - curr.0) as f32;
            let dy2 = (next.1 - curr.1) as f32;
            let len2 = (dx2 * dx2 + dy2 * dy2).sqrt();

            // Check if collinear or too short to chamfer
            if len1 < 1.0 || len2 < 1.0 {
                out.push((curr.0 as f32, curr.1 as f32));
                continue;
            }
            let cross = (dx1 * dy2 - dy1 * dx2).abs();
            if cross < 0.5 {
                // Collinear
                continue;
            }

            let chamfer = 3.0_f32.min(len1 * 0.45).min(len2 * 0.45);
            let p_before = (
                curr.0 as f32 - (dx1 / len1) * chamfer,
                curr.1 as f32 - (dy1 / len1) * chamfer,
            );
            let p_after = (
                curr.0 as f32 + (dx2 / len2) * chamfer,
                curr.1 as f32 + (dy2 / len2) * chamfer,
            );
            out.push(p_before);
            out.push(p_after);
        }

        let last = pts[pts.len() - 1];
        out.push((last.0 as f32, last.1 as f32));
        out
    }
}

fn point_near_orthogonal_segment(
    px: i32,
    py: i32,
    ax: i32,
    ay: i32,
    bx: i32,
    by: i32,
    tol: i32,
) -> bool {
    let min_x = ax.min(bx) - tol;
    let max_x = ax.max(bx) + tol;
    let min_y = ay.min(by) - tol;
    let max_y = ay.max(by) + tol;
    if px < min_x || px > max_x || py < min_y || py > max_y {
        return false;
    }
    if ax == bx {
        (px - ax).abs() <= tol
    } else if ay == by {
        (py - ay).abs() <= tol
    } else {
        // General segment distance fallback
        let dx = (bx - ax) as f32;
        let dy = (by - ay) as f32;
        let len_sq = dx * dx + dy * dy;
        if len_sq < 1e-6 {
            return false;
        }
        let t = (((px - ax) as f32 * dx + (py - ay) as f32 * dy) / len_sq).clamp(0.0, 1.0);
        let proj_x = ax as f32 + t * dx;
        let proj_y = ay as f32 + t * dy;
        let dist_sq = (px as f32 - proj_x).powi(2) + (py as f32 - proj_y).powi(2);
        dist_sq <= (tol as f32).powi(2)
    }
}

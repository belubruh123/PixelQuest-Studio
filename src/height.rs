//! Ground height, Link's Awakening style: raised ground with cliffs, ledges you hop
//! down, stairs between levels and holes you fall into.
//!
//! Heights are painted per cell (level 0..=3). The cliff face is worked out
//! automatically: the cells just below higher ground become rock (solid), one row per
//! level. The engine draws the cliffs, stairs and holes itself, so painting a level is
//! all it takes.
use crate::gfx::Frame;
use crate::project::{Color, Dir, Img, Map};

pub const MARK_NONE: u8 = 0;
pub const MARK_STAIRS: u8 = 1;
pub const MARK_LEDGE: u8 = 2;
pub const MARK_HOLE: u8 = 3;
pub const MAX_LEVEL: u8 = 3;

pub const STYLE_NAMES: [&str; 3] = ["Rock", "Stone", "Earth"];

impl Map {
    /// Does this map use heights or special cells at all?
    pub fn has_heights(&self) -> bool {
        !self.heights.is_empty() || !self.marks.is_empty()
    }
    pub fn level(&self, x: i32, y: i32) -> i32 {
        if self.heights.is_empty() || !self.inside(x, y) {
            return 0;
        }
        self.heights[self.idx(x, y)] as i32
    }
    pub fn mark(&self, x: i32, y: i32) -> u8 {
        if self.marks.is_empty() || !self.inside(x, y) {
            return MARK_NONE;
        }
        self.marks[self.idx(x, y)]
    }
    pub fn is_stairs(&self, x: i32, y: i32) -> bool {
        self.mark(x, y) == MARK_STAIRS
    }
    pub fn is_ledge(&self, x: i32, y: i32) -> bool {
        self.mark(x, y) == MARK_LEDGE
    }
    pub fn is_hole(&self, x: i32, y: i32) -> bool {
        self.mark(x, y) == MARK_HOLE && self.face(x, y).is_none()
    }
    pub fn set_level(&mut self, x: i32, y: i32, l: u8) {
        if !self.inside(x, y) {
            return;
        }
        if self.heights.len() != self.w * self.h {
            if l == 0 && self.heights.is_empty() {
                return;
            }
            self.heights.resize(self.w * self.h, 0);
        }
        let i = self.idx(x, y);
        self.heights[i] = l.min(MAX_LEVEL);
        if self.heights.iter().all(|v| *v == 0) {
            self.heights.clear();
        }
    }
    pub fn set_mark(&mut self, x: i32, y: i32, m: u8) {
        if !self.inside(x, y) {
            return;
        }
        if self.marks.len() != self.w * self.h {
            if m == 0 && self.marks.is_empty() {
                return;
            }
            self.marks.resize(self.w * self.h, 0);
        }
        let i = self.idx(x, y);
        self.marks[i] = m;
        if self.marks.iter().all(|v| *v == 0) {
            self.marks.clear();
        }
    }
    /// Is this cell part of a cliff face (the rock just below higher ground)?
    /// Returns (row counted from the top, starting at 1; rows in the whole face).
    pub fn face(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        if self.heights.is_empty() || !self.inside(x, y) || self.is_stairs(x, y) {
            return None;
        }
        let l = self.level(x, y);
        for k in 1..=MAX_LEVEL as i32 {
            if y - k < 0 || self.is_stairs(x, y - k) {
                return None;
            }
            let hk = self.level(x, y - k);
            if hk - l >= k {
                return Some((k, (hk - l).min(MAX_LEVEL as i32)));
            }
            if hk != l {
                return None;
            }
        }
        None
    }
}

/// What a single step does, height-wise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HStep {
    Walk,
    /// Jump down a ledge and land on this cell.
    Hop(i32, i32),
    Blocked,
}

/// The height rules for one step from `from` in direction `d`.
/// `can_hop`: ledges may be jumped down (the player can, people can't).
pub fn step(map: &Map, from: (i32, i32), d: Dir, can_hop: bool) -> HStep {
    if !map.has_heights() {
        return HStep::Walk;
    }
    let (dx, dy) = d.delta();
    let t = (from.0 + dx, from.1 + dy);
    if !map.inside(t.0, t.1) {
        return HStep::Walk;
    }
    let lf = map.level(from.0, from.1);
    let lt = map.level(t.0, t.1);
    let ledge = map.is_ledge(from.0, from.1) || map.is_ledge(t.0, t.1);
    if map.face(t.0, t.1).is_some() && map.face(from.0, from.1).is_none() {
        if can_hop && ledge && d == Dir::Down && lf > lt {
            let mut l = t;
            for _ in 0..4 {
                if map.face(l.0, l.1).is_some() {
                    l.1 += 1;
                } else {
                    break;
                }
            }
            if map.inside(l.0, l.1) && map.face(l.0, l.1).is_none() && map.level(l.0, l.1) <= lf {
                return HStep::Hop(l.0, l.1);
            }
        }
        return HStep::Blocked;
    }
    if map.face(t.0, t.1).is_some() {
        // Walking along inside a face (only when placed there by a script).
        return if lt == lf { HStep::Walk } else { HStep::Blocked };
    }
    if map.is_stairs(from.0, from.1) || map.is_stairs(t.0, t.1) {
        return HStep::Walk;
    }
    if lt == lf {
        return HStep::Walk;
    }
    if lt < lf && can_hop && ledge {
        return HStep::Hop(t.0, t.1);
    }
    HStep::Blocked
}

/// For smooth movement: can the player's box overlap this cell when standing at `plevel`?
pub fn blocks_free(map: &Map, x: i32, y: i32, plevel: i32, on_stairs: bool) -> bool {
    if !map.has_heights() || !map.inside(x, y) {
        return false;
    }
    if map.face(x, y).is_some() {
        return true;
    }
    if on_stairs || map.is_stairs(x, y) {
        return false;
    }
    map.level(x, y) != plevel
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Everything that decides how the height overlay of one cell looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Look {
    pub style: u8,
    /// Cliff face row (1 = top) and rows in total; 0 = not a face.
    pub face: u8,
    pub depth: u8,
    /// The face below a ledge: a low grassy step instead of rock.
    pub ledge_face: bool,
    /// The face ends here on the left / right.
    pub side_l: bool,
    pub side_r: bool,
    /// Top of raised ground next to lower ground: bit 1 north, 2 east, 4 west.
    pub rim: u8,
    pub ledge_rim: bool,
    /// Shadow at the foot of a face above.
    pub shadow_top: bool,
    /// Shadow from higher ground on the left.
    pub shadow_l: bool,
    /// 0 none, 1 steps going up / down, 2 steps going left / right.
    pub stairs: u8,
    pub hole: bool,
    /// Hole edges that touch solid ground: bit 1 north, 2 east, 4 south, 8 west.
    pub hole_edges: u8,
    pub var: u8,
}

impl Look {
    pub fn is_empty(&self) -> bool {
        self.face == 0 && self.rim == 0 && !self.shadow_top && !self.shadow_l && self.stairs == 0 && !self.hole
    }
}

pub fn look(map: &Map, x: i32, y: i32) -> Option<Look> {
    if !map.has_heights() || !map.inside(x, y) {
        return None;
    }
    let mut lk = Look { style: map.cliff_style.min(STYLE_NAMES.len() as u8 - 1), var: (x & 3) as u8, ..Default::default() };
    let l = map.level(x, y);
    if let Some((row, depth)) = map.face(x, y) {
        lk.face = row as u8;
        lk.depth = depth as u8;
        lk.ledge_face = map.is_ledge(x, y - row) || map.is_ledge(x, y);
        let face_level = |xx: i32| map.face(xx, y).map(|(r, _)| map.level(xx, y - r));
        let top = map.level(x, y - row);
        lk.side_l = face_level(x - 1) != Some(top);
        lk.side_r = face_level(x + 1) != Some(top);
        return Some(lk);
    }
    if map.is_stairs(x, y) {
        let horiz = map.level(x - 1, y) != map.level(x + 1, y) && map.level(x, y - 1) == map.level(x, y + 1);
        lk.stairs = if horiz { 2 } else { 1 };
    }
    if map.is_hole(x, y) {
        lk.hole = true;
        let solid = |xx: i32, yy: i32| map.inside(xx, yy) && !map.is_hole(xx, yy);
        lk.hole_edges = (solid(x, y - 1) as u8) | (solid(x + 1, y) as u8) << 1 | (solid(x, y + 1) as u8) << 2 | (solid(x - 1, y) as u8) << 3;
    }
    if lk.stairs == 0 && !lk.hole {
        let lower = |xx: i32, yy: i32| map.inside(xx, yy) && map.level(xx, yy) < l && !map.is_stairs(xx, yy) && map.face(xx, yy).is_none();
        lk.rim = (lower(x, y - 1) as u8) | (lower(x + 1, y) as u8) << 1 | (lower(x - 1, y) as u8) << 2;
        lk.ledge_rim = lk.rim != 0 && map.is_ledge(x, y);
    }
    // Shadows on lower ground.
    if map.face(x, y - 1).is_some() && !lk.hole {
        lk.shadow_top = true;
    }
    if map.inside(x - 1, y) && (map.level(x - 1, y) > l || map.face(x - 1, y).is_some()) && !map.is_stairs(x - 1, y) && !lk.hole {
        lk.shadow_l = true;
    }
    if lk.is_empty() {
        None
    } else {
        Some(lk)
    }
}

/// Colors of a kind of cliff, dark to light.
fn ramp(style: u8) -> [Color; 6] {
    match style {
        1 => [0x262a3eff, 0x40465eff, 0x626a80ff, 0x8a92a2ff, 0xb2bac0ff, 0xdce0dcff],
        2 => [0x3c2430ff, 0x5e3a38ff, 0x865840ff, 0xac7c50ff, 0xcaa068ff, 0xe4c48cff],
        _ => [0x30262eff, 0x504246ff, 0x766460ff, 0x9c8a7cff, 0xc2b29aff, 0xe4d8bcff],
    }
}

fn shade(a: u8) -> Color {
    0x16143400 | a as u32
}

/// The same "random" number 0..n every time for this place.
fn pick(x: i32, y: i32, n: i32) -> i32 {
    let v = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263);
    ((v ^ (v >> 13)).wrapping_mul(1274126177) >> 16) as i32 % n
}

/// Rock seen from the front: upright slabs of different widths and heights, lit from the top left.
/// It repeats every 64 pixels. Gives how light the pixel is, 0..=5.
fn rock(gx: i32, gy: i32) -> i32 {
    const WIDTHS: [i32; 8] = [9, 6, 10, 7, 8, 6, 11, 7];
    let gx = gx.rem_euclid(64);
    let (mut sx, mut k) = (0, 0);
    while gx >= sx + WIDTHS[k] {
        sx += WIDTHS[k];
        k += 1;
    }
    let (ix, w, k) = (gx - sx, WIDTHS[k], k as i32);
    // every slab is broken at its own heights
    let h = 8 + pick(k, 1, 5);
    let y = gy + pick(k, 2, 7);
    let (iy, n) = (y.rem_euclid(h), y.div_euclid(h));
    if ix == w - 1 || (iy == h - 1 && ix > 0) {
        return 0;
    }
    let mut v = 3 - (ix * 2 / w) + (pick(k, n + 9, 3) == 0) as i32;
    if iy == 0 {
        v += 2;
    } else if ix == 0 || iy == 1 && ix < w / 2 {
        v += 1;
    } else if iy >= h - 2 {
        v -= 1;
    }
    if pick(gx / 2, gy / 2, 11) == 0 {
        v -= 1;
    }
    v.clamp(1, 5)
}

/// Draw the overlay of one cell into a 16x16 picture (transparent where nothing is drawn).
pub fn render_look(lk: &Look) -> Img {
    let mut img = Img::new(16, 16);
    let p = ramp(lk.style);
    let put = |img: &mut Img, x: i32, y: i32, c: Color| {
        if (0..16).contains(&x) && (0..16).contains(&y) {
            let i = y as usize * 16 + x as usize;
            img.px[i] = if (c & 0xff) == 0xff || (img.px[i] & 0xff) == 0 { c } else { crate::gfx::blend(img.px[i], c) };
        }
    };
    if lk.face > 0 {
        let row = lk.face as i32 - 1;
        // a ledge to hop down from is a low step, a cliff is as high as its squares
        let total = if lk.ledge_face { 11 } else { lk.depth as i32 * 16 };
        for x in 0..16 {
            let gx = x + lk.var as i32 * 16;
            // The ground hangs over the edge in tufts (left see-through), and the foot is ragged.
            let lip = [1, 2, 3, 3, 2, 1, 2, 4, 3, 2, 2, 3, 1, 1, 2, 3][gx as usize % 16] + (pick(gx / 3, 5, 3) == 0) as i32;
            let foot = total - [0, 0, 1, 1, 0, 0, 2, 1][(gx / 2) as usize % 8];
            // the ends are rounded
            let end = if lk.side_l { x } else { 16 }.min(if lk.side_r { 15 - x } else { 16 });
            for y in 0..16 {
                let gy = row * 16 + y;
                let cut = if end == 0 { 2 } else { 0 };
                if gy < lip || gy >= foot + 2 {
                    continue;
                }
                if gy >= foot - cut {
                    put(&mut img, x, y, shade(120));
                    continue;
                }
                let mut v = rock(gx, gy);
                if gy <= lip + 1 {
                    v = (gy - lip).min(v); // the shadow right under the grass
                }
                if gy >= foot - 1 {
                    v = 0;
                } else if gy >= foot - 4 {
                    v -= 1;
                }
                if end == 0 {
                    v = 0;
                } else if end == 1 && lk.side_r {
                    v -= 1;
                }
                put(&mut img, x, y, p[v.clamp(0, 5) as usize]);
            }
        }
        return img;
    }
    if lk.hole {
        let e = lk.hole_edges;
        for x in 0..16 {
            let gx = x + lk.var as i32 * 16;
            let lip = [0, 1, 1, 2, 1, 0, 1, 2][(gx / 2) as usize % 8];
            for y in 0..16 {
                let mut c: Color = 0x0c0a16ff;
                if e & 1 != 0 {
                    // the far wall of the hole: rock that fades into the dark
                    if y < lip {
                        continue;
                    }
                    let v = rock(gx, y + 5) - 1 - (y - lip) / 2;
                    if y <= lip + 1 {
                        c = p[(y - lip) as usize];
                    } else if v >= 0 && y < 8 {
                        c = p[v.min(3) as usize];
                    } else if y < 10 && pick(gx / 2, y, 3) > 0 {
                        c = p[0];
                    }
                }
                if e & 8 != 0 && x < 2 {
                    c = if x == 0 { p[1] } else { p[0] };
                }
                if e & 2 != 0 && x >= 14 {
                    c = if x == 15 { p[2] } else { p[0] };
                }
                if e & 4 != 0 && y >= 15 - lip / 2 {
                    if y == 15 {
                        continue;
                    }
                    c = p[1];
                }
                put(&mut img, x, y, c);
            }
        }
        return img;
    }
    if lk.stairs > 0 {
        for y in 0..16 {
            for x in 0..16 {
                let (along, across) = if lk.stairs == 1 { (y, x) } else { (x, y) };
                let step = along / 4;
                let mut v = match along % 4 {
                    0 => 5,
                    1 => 4,
                    2 => 3,
                    _ => 1,
                };
                // worn corners and a crack here and there
                if pick(across / 3 + step * 5, step + lk.var as i32, 6) == 0 && v > 1 {
                    v -= 1;
                }
                if across <= 1 || across >= 14 {
                    v = if across == 0 || across == 15 { 0 } else if across == 1 { 3 } else { 2 };
                }
                put(&mut img, x, y, p[v as usize]);
            }
        }
        return img;
    }
    if lk.shadow_top {
        for x in 0..16 {
            // the cliff throws a shadow with a ragged edge
            let gx = x + lk.var as i32 * 16;
            for y in 0..4 + [0, 1, 1, 2, 1, 0, 0, 1][(gx / 2) as usize % 8] {
                put(&mut img, x, y, shade(92));
            }
        }
    }
    if lk.shadow_l {
        for y in 0..16 {
            for x in 0..5 {
                if !(lk.shadow_top && y < 5) {
                    put(&mut img, x, y, shade(92));
                }
            }
        }
    }
    let (edge, inner) = if lk.ledge_rim { (p[5], p[4] & 0xffffff90) } else { (p[1], 0xffffc838) };
    if lk.rim & 1 != 0 {
        for x in 0..16 {
            put(&mut img, x, 0, edge);
            put(&mut img, x, 1, inner);
        }
    }
    if lk.rim & 2 != 0 {
        for y in 0..16 {
            put(&mut img, 15, y, edge);
            put(&mut img, 14, y, inner);
        }
    }
    if lk.rim & 4 != 0 {
        for y in 0..16 {
            put(&mut img, 0, y, edge);
            put(&mut img, 1, y, inner);
        }
    }
    if lk.ledge_rim {
        // Little notches so ledges read as "you can hop here".
        for x in (2..14).step_by(4) {
            if lk.rim & 1 != 0 {
                put(&mut img, x, 2, p[2]);
            }
        }
    }
    img
}

/// Draw the cliffs, stairs and holes of the visible cells.
pub fn draw(fb: &mut Frame, map: &Map, cache: &mut std::collections::HashMap<Look, Img>, cx: i32, cy: i32, (x0, y0, x1, y1): (i32, i32, i32, i32)) {
    if !map.auto_cliffs || !map.has_heights() {
        return;
    }
    for ty in y0..=y1 {
        for tx in x0..=x1 {
            if let Some(lk) = look(map, tx, ty) {
                let img = cache.entry(lk).or_insert_with(|| render_look(&lk));
                fb.blit(img, tx * 16 - cx, ty * 16 - cy, false);
            }
        }
    }
}

/// A soft round shadow under something in the air.
pub fn draw_shadow(fb: &mut Frame, x: i32, y: i32, w: i32) {
    let c = shade(90);
    fb.fill_rect(x - w / 2 + 1, y - 1, w - 2, 3, c);
    fb.fill_rect(x - w / 2, y, w, 1, c);
}


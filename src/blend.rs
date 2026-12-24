//! Soft edges between ground tiles, and mixed-up ground.
//!
//! Every tile has a blend level (`Tile::blend`, 0 = off). Where a ground tile
//! meets a neighbor with a higher level, the neighbor spills over it with a
//! bumpy edge and a soft shadow: grass over dirt, dirt over sand, sand over
//! water. Nobody has to draw edge tiles, and painting just works.
//!
//! Tiles marked `vary` are mirrored by their position, so a texture doesn't
//! repeat every 16 pixels and the grid disappears.

use crate::gfx::Frame;
use crate::project::{Color, Img, Map, Project};
use std::collections::HashMap;

/// The highest blend level.
pub const MAX_LEVEL: u8 = 9;

/// What the levels mean, for the editor.
pub fn level_name(l: u8) -> &'static str {
    match l {
        0 => "Off",
        1 => "1 · deep water",
        2 => "2 · shallow water",
        3 => "3 · wet sand",
        4 => "4 · sand",
        5 => "5 · dirt, stone",
        6 => "6 · forest floor",
        7 => "7 · grass",
        8 => "8 · meadow, tall grass",
        _ => "9 · on top of all",
    }
}

/// The level and mirroring the built-in tiles get, by name.
pub fn defaults(name: &str) -> (u8, bool) {
    match name {
        "Water" | "Sea" | "Lily Pad" => (1, false),
        "Shallows" | "Reeds" => (2, false),
        "Wet Sand" => (3, true),
        "Sand" | "Beach Sand" | "Shells" => (4, true),
        "Path" | "Dirt" | "Mud" | "Ruin Floor" => (5, true),
        "Forest Floor" => (6, true),
        "Grass" | "Grass Tufts" | "Red Flowers" | "Flowers" | "Pebbles" => (7, true),
        "Meadow" | "Meadow Flowers" | "Tall Grass" | "Clover" => (8, true),
        _ => (0, false),
    }
}

// Neighbor bits: N S W E, then the corners.
const N: u8 = 1;
const S: u8 = 2;
const W: u8 = 4;
const E: u8 = 8;
const NW: u8 = 16;
const NE: u8 = 32;
const SW: u8 = 64;
const SE: u8 = 128;
const DIRS: [(i32, i32, u8); 8] = [(0, -1, N), (0, 1, S), (-1, 0, W), (1, 0, E), (-1, -1, NW), (1, -1, NE), (-1, 1, SW), (1, 1, SE)];

/// How far an edge reaches into the cell, along the edge. It repeats every
/// 16 pixels, so the edges of side-by-side cells join up.
fn depth(t: i32) -> i32 {
    const D: [i32; 16] = [3, 4, 5, 5, 5, 4, 3, 3, 4, 5, 5, 4, 3, 2, 2, 3];
    D[(t & 15) as usize]
}

/// A rounded corner where only the diagonal neighbor spills in.
fn corner(x: i32, y: i32) -> bool {
    let (a, b) = (x as f32 + 0.5, y as f32 + 0.5);
    a * a + b * b < 13.0
}

/// Is pixel (x, y) of a cell covered by the neighbors in `dirs`?
pub fn covered(dirs: u8, x: i32, y: i32) -> bool {
    if !(0..16).contains(&x) || !(0..16).contains(&y) {
        return false;
    }
    (dirs & N != 0 && y < depth(x))
        || (dirs & S != 0 && 15 - y < depth(x + 5))
        || (dirs & W != 0 && x < depth(y + 3))
        || (dirs & E != 0 && 15 - x < depth(y + 11))
        || (dirs & NW != 0 && corner(x, y))
        || (dirs & NE != 0 && corner(15 - x, y))
        || (dirs & SW != 0 && corner(x, 15 - y))
        || (dirs & SE != 0 && corner(15 - x, 15 - y))
}

fn darken(c: Color, f: u32) -> Color {
    let ch = |s: u32| (((c >> s) & 0xff) * (256 - f) / 256) << s;
    ch(24) | ch(16) | ch(8) | (c & 0xff)
}

/// The picture laid over a cell: the higher tile where it spills in, a darker
/// rim on its edge and a soft shadow just outside it.
pub fn overlay(top: &Img, dirs: u8) -> Img {
    let mut o = Img::new(16, 16);
    for y in 0..16 {
        for x in 0..16 {
            let next = [(1, 0), (-1, 0), (0, 1), (0, -1)];
            let i = (y * 16 + x) as usize;
            if covered(dirs, x, y) {
                let c = top.get(x.min(top.w as i32 - 1), y.min(top.h as i32 - 1));
                let rim = next.iter().any(|(dx, dy)| {
                    let (nx, ny) = (x + dx, y + dy);
                    (0..16).contains(&nx) && (0..16).contains(&ny) && !covered(dirs, nx, ny)
                });
                o.px[i] = if rim { darken(c, 40) } else { c };
            } else if next.iter().any(|(dx, dy)| covered(dirs, x + dx, y + dy)) {
                o.px[i] = 0x1a10202c;
            } else if covered(dirs, x, y - 1) || covered(dirs, x, y - 2) {
                // The edge throws a little more shadow downwards.
                o.px[i] = 0x1a102018;
            }
        }
    }
    o
}

fn level(proj: &Project, t: i32) -> u8 {
    if t < 0 {
        return 0;
    }
    proj.tiles.get(t as usize).map(|t| t.blend).unwrap_or(0)
}

/// The neighbors spilling over cell (x, y): (tile, bits), lowest level first.
pub fn edges(proj: &Project, map: &Map, x: i32, y: i32) -> Vec<(usize, u8)> {
    let mut out: Vec<(usize, u8)> = vec![];
    if !map.inside(x, y) {
        return out;
    }
    let base = level(proj, map.ground[map.idx(x, y)]);
    if base == 0 {
        return out;
    }
    for (dx, dy, bit) in DIRS {
        let (nx, ny) = (x + dx, y + dy);
        if !map.inside(nx, ny) {
            continue;
        }
        let t = map.ground[map.idx(nx, ny)];
        if level(proj, t) <= base {
            continue;
        }
        match out.iter_mut().find(|(k, _)| *k == t as usize) {
            Some(e) => e.1 |= bit,
            None => out.push((t as usize, bit)),
        }
    }
    for e in &mut out {
        // A corner only counts when neither side next to it is the same tile.
        let d = e.1;
        for (c, a, b) in [(NW, N, W), (NE, N, E), (SW, S, W), (SE, S, E)] {
            if d & c != 0 && d & (a | b) != 0 {
                e.1 &= !c;
            }
        }
    }
    out.sort_by_key(|(t, _)| proj.tiles[*t].blend);
    out
}

/// Draw the soft edges of the cells in view, on top of the ground layer.
pub fn draw(fb: &mut Frame, proj: &Project, map: &Map, cache: &mut HashMap<(usize, usize, u8), Img>, cx: i32, cy: i32, cells: (i32, i32, i32, i32), anim_frame: usize) {
    let (x0, y0, x1, y1) = cells;
    for ty in y0..=y1 {
        for tx in x0..=x1 {
            for (t, dirs) in edges(proj, map, tx, ty) {
                let tile = &proj.tiles[t];
                let f = anim_frame % tile.frames.len().max(1);
                let img = cache.entry((t, f, dirs)).or_insert_with(|| overlay(&tile.frames[f], dirs));
                fb.blit(img, tx * 16 - cx, ty * 16 - cy, false);
            }
        }
    }
}

/// How a "vary" tile is mirrored at (x, y): (left-right, up-down).
pub fn flips(x: i32, y: i32) -> (bool, bool) {
    let h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    let h = h ^ (h >> 15);
    let h = h.wrapping_mul(0x2C1B_3C6D);
    let h = h ^ (h >> 12);
    (h & 1 != 0, h & 2 != 0)
}

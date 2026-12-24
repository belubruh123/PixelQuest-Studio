//! Art for the adventure sample: overworld, beach, woods, caves, a dungeon, a tower,
//! monsters and items. Mostly drawn in code (shaded shapes, noise, automatic edges)
//! so it all shares one look with the built-in art.
use crate::art::{cat, character, character_with, CharPal, B2, B4, D1, D2, D3, D4, G1, G2, G3, G4, K, L1, L2, L3, R1, R2, R3, S1, S2, S3, S4, T1, T2, T3, T4, WHITE};
use crate::project::*;

// ---- extra colors ----------------------------------------------------------
const SAND: Color = 0xf0d898ff;
const SAND_D: Color = 0xd8b878ff;
const SAND_L: Color = 0xfcecc0ff;
const WET: Color = 0xd0b080ff;
const SEA: Color = 0x3a7ad8ff;
const SEA_D: Color = 0x2a58b0ff;
const SEA_L: Color = 0x78b0f0ff;
const FOAM: Color = 0xe8f8ffff;
const SHAL: Color = 0x70b8e8ff;
const SHAL_L: Color = 0xa8dcf8ff;
const DIRT: Color = 0xc89a64ff;
const DIRT_D: Color = 0xa87a48ff;
const DIRT_L: Color = 0xdcb680ff;
const MUD: Color = 0x6e5440ff;
const MUD_D: Color = 0x4e3a2cff;
const CAVE: Color = 0x6a5a6eff;
const CAVE_D: Color = 0x4a3e52ff;
const CAVE_L: Color = 0x8c7c90ff;
const CAVE_K: Color = 0x2a2232ff;
const BRICK: Color = 0x8a7464ff;
const BRICK_D: Color = 0x5e4c42ff;
const BRICK_L: Color = 0xae9884ff;
const TOWER: Color = 0xd8dce8ff;
const TOWER_D: Color = 0xa4a8bcff;
const TOWER_L: Color = 0xf4f6fcff;
const TOWER_K: Color = 0x6a6e88ff;
const FIRE1: Color = 0xffd040ff;
const FIRE2: Color = 0xff8020ff;
const FIRE3: Color = 0xffffa0ff;
const GOLD: Color = 0xf0c040ff;
const GOLD_D: Color = 0xb88420ff;
const GOLD_L: Color = 0xfff0a0ff;
const MOSS: Color = 0x6a9a48ff;
const PURP: Color = 0x8a5ab8ff;
const PURP_D: Color = 0x5e3a88ff;
const PURP_L: Color = 0xb88ae0ff;
const THATCH: Color = 0xd8b060ff;
const THATCH_D: Color = 0xa88040ff;
const THATCH_L: Color = 0xf0d088ff;

// ---- tiny drawing kit --------------------------------------------------------
fn h(x: i32, y: i32, seed: u32) -> u32 {
    let mut v = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263) ^ seed.wrapping_mul(2246822519);
    v = (v ^ (v >> 13)).wrapping_mul(1274126177);
    v ^ (v >> 16)
}
fn blank() -> Img {
    Img::new(16, 16)
}
fn fill(c: Color) -> Img {
    Img::filled(16, 16, c)
}
/// A base color with random specks: (color, 1 in n).
fn speckle(base: Color, specks: &[(Color, u32)], seed: u32) -> Img {
    let mut img = fill(base);
    for y in 0..16 {
        for x in 0..16 {
            for (k, (c, n)) in specks.iter().enumerate() {
                if h(x, y, seed + k as u32 * 77) % n == 0 {
                    img.set(x, y, *c);
                    break;
                }
            }
        }
    }
    img
}
fn over(base: &Img, top: &Img) -> Img {
    let mut o = base.clone();
    for i in 0..o.px.len().min(top.px.len()) {
        if alpha(top.px[i]) > 0 {
            o.px[i] = top.px[i];
        }
    }
    o
}
fn rect(img: &mut Img, x: i32, y: i32, w: i32, hh: i32, c: Color) {
    for yy in y..y + hh {
        for xx in x..x + w {
            img.set(xx, yy, c);
        }
    }
}
fn disc(img: &mut Img, cx: f32, cy: f32, rx: f32, ry: f32, c: Color) {
    for y in 0..img.h as i32 {
        for x in 0..img.w as i32 {
            let (dx, dy) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
            if dx * dx + dy * dy <= 1.0 {
                img.set(x, y, c);
            }
        }
    }
}
/// An ellipse lit from the top left.
fn ball(img: &mut Img, cx: f32, cy: f32, rx: f32, ry: f32, light: Color, mid: Color, dark: Color) {
    for y in 0..img.h as i32 {
        for x in 0..img.w as i32 {
            let (dx, dy) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
            let d = dx * dx + dy * dy;
            if d <= 1.0 {
                let lit = -dx * 0.6 - dy * 0.8;
                let c = if lit > 0.45 && d < 0.55 { light } else if dx * 0.5 + dy * 0.9 > 0.45 { dark } else { mid };
                img.set(x, y, c);
            }
        }
    }
}
fn line(img: &mut Img, x0: i32, y0: i32, x1: i32, y1: i32, c: Color) {
    let n = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
    for i in 0..=n {
        let x = x0 + (x1 - x0) * i / n;
        let y = y0 + (y1 - y0) * i / n;
        img.set(x, y, c);
    }
}
/// Dark outline around the drawn shape.
fn outline(img: &Img) -> Img {
    let mut o = img.clone();
    for y in 0..img.h as i32 {
        for x in 0..img.w as i32 {
            if alpha(img.get(x, y)) == 0 && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| alpha(img.get(x + dx, y + dy)) > 0) {
                o.set(x, y, K);
            }
        }
    }
    o
}
fn bevel(img: &mut Img, x: i32, y: i32, w: i32, hh: i32, light: Color, mid: Color, dark: Color) {
    rect(img, x, y, w, hh, mid);
    rect(img, x, y, w, 1, light);
    rect(img, x, y, 1, hh, light);
    rect(img, x, y + hh - 1, w, 1, dark);
    rect(img, x + w - 1, y, 1, hh, dark);
}
fn tile(name: &str, img: Img, solid: bool) -> Tile {
    let (blend, vary) = crate::blend::defaults(name);
    Tile { name: name.into(), frames: vec![img], solid, above: false, blend, vary, ..Default::default() }
}
fn tile_above(name: &str, img: Img) -> Tile {
    Tile { name: name.into(), frames: vec![img], solid: false, above: true, ..Default::default() }
}
fn anim(name: &str, frames: Vec<Img>, solid: bool) -> Tile {
    let (blend, vary) = crate::blend::defaults(name);
    Tile { name: name.into(), frames, solid, above: false, blend, vary, ..Default::default() }
}
fn obj(name: &str, frames: Vec<Img>, fps: f32) -> Sprite {
    Sprite { name: name.into(), kind: SpriteKind::Object, frames, fps, back: false }
}
/// A monster that looks the same from every side, with two walking frames.
fn creature(name: &str, a: Img, b: Img) -> Sprite {
    Sprite { name: name.into(), kind: SpriteKind::Character, frames: vec![a.clone(), b.clone(), a.clone(), b.clone(), a.clone(), b.clone(), a.flipped_h(), b.flipped_h()], fps: 0.0, back: false }
}
/// Split a 32x32 picture into four tiles.
fn quarters(img: &Img) -> [Img; 4] {
    [img.crop(0, 0, 16, 16), img.crop(16, 0, 16, 16), img.crop(0, 16, 16, 16), img.crop(16, 16, 16, 16)]
}

// ---- ground ------------------------------------------------------------------
// Ground is calm (few specks): the soft edges and the details placed on the map
// do the talking, and the 16-pixel grid stays out of sight.
fn grass() -> Img {
    crate::art::grass()
}
fn meadow() -> Img {
    let mut m = speckle(G2, &[(G1, 53), (G4, 47)], 9);
    for &(x, y) in &[(4, 4), (12, 10)] {
        m.set(x, y, G4);
        m.set(x + 2, y, G4);
        m.set(x + 1, y + 1, G4);
    }
    m
}
fn forest_floor() -> Img {
    speckle(0x4a9244ff, &[(G4, 23), (0x357838ff, 41)], 19)
}
fn dirt() -> Img {
    let mut d = speckle(DIRT, &[(DIRT_D, 37), (DIRT_L, 43)], 21);
    for &(x, y) in &[(4, 5), (11, 11)] {
        rect(&mut d, x, y, 2, 1, DIRT_L);
        rect(&mut d, x, y + 1, 2, 1, DIRT_D);
    }
    d
}
fn sand() -> Img {
    speckle(SAND, &[(SAND_D, 41), (SAND_L, 47)], 31)
}
fn sea(frame: i32) -> Img {
    let mut w = speckle(SEA, &[(SEA_D, 19)], 41);
    for (i, &(x, y)) in [(2, 3), (10, 5), (5, 10), (12, 12), (7, 1)].iter().enumerate() {
        let off = if (i as i32 + frame) % 2 == 0 { 0 } else { 1 };
        line(&mut w, x + off, y, x + off + 2, y, SEA_L);
        w.set(x + off + 3, y - 1, FOAM);
    }
    w
}
fn shallow(frame: i32) -> Img {
    let mut w = speckle(SHAL, &[(SHAL_L, 13)], 51 + frame as u32);
    for &(x, y) in &[(3, 4), (11, 9), (6, 13)] {
        let o = frame;
        line(&mut w, x + o, y, x + 2 + o, y, SHAL_L);
    }
    w
}

/// Edge kinds for blending two textures: where the *outer* texture shows.
#[derive(Clone, Copy)]
enum Edge {
    N,
    S,
    W,
    E,
    NW,
    NE,
    SW,
    SE,
    InNW,
    InNE,
    InSW,
    InSE,
}
const EDGES: [(Edge, &str); 12] = [
    (Edge::N, "N"),
    (Edge::S, "S"),
    (Edge::W, "W"),
    (Edge::E, "E"),
    (Edge::NW, "NW"),
    (Edge::NE, "NE"),
    (Edge::SW, "SW"),
    (Edge::SE, "SE"),
    (Edge::InNW, "Inner NW"),
    (Edge::InNE, "Inner NE"),
    (Edge::InSW, "Inner SW"),
    (Edge::InSE, "Inner SE"),
];
/// Is (x, y) on the outer side of this edge? A wobbly line about 4 pixels in.
fn outer_side(e: Edge, x: i32, y: i32, seed: u32) -> bool {
    let w = |v: i32| 4 + (h(v, 0, seed) % 3) as i32 - 1;
    let n = y < w(x);
    let s = y > 15 - w(x + 40);
    let wst = x < w(y + 80);
    let est = x > 15 - w(y + 120);
    match e {
        Edge::N => n,
        Edge::S => s,
        Edge::W => wst,
        Edge::E => est,
        Edge::NW => n || wst,
        Edge::NE => n || est,
        Edge::SW => s || wst,
        Edge::SE => s || est,
        Edge::InNW => n && wst,
        Edge::InNE => n && est,
        Edge::InSW => s && wst,
        Edge::InSE => s && est,
    }
}
fn blend_edge(inner: &Img, outer: &Img, e: Edge, rim: Option<Color>, seed: u32) -> Img {
    let mut o = inner.clone();
    for y in 0..16 {
        for x in 0..16 {
            if outer_side(e, x, y, seed) {
                o.set(x, y, outer.get(x, y));
            } else if let Some(c) = rim {
                if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| {
                    let (xx, yy) = (x + dx, y + dy);
                    (0..16).contains(&xx) && (0..16).contains(&yy) && outer_side(e, xx, yy, seed)
                }) {
                    o.set(x, y, c);
                }
            }
        }
    }
    o
}

fn flowers(base: &Img, cols: &[Color], seed: u32) -> Img {
    let mut o = base.clone();
    for k in 0..5 {
        let x = 2 + (h(k, 1, seed) % 12) as i32;
        let y = 2 + (h(k, 2, seed) % 12) as i32;
        let c = cols[k as usize % cols.len()];
        o.set(x, y - 1, c);
        o.set(x - 1, y, c);
        o.set(x + 1, y, c);
        o.set(x, y + 1, c);
        o.set(x, y, GOLD);
    }
    o
}

/// A round tree that fills its 2 x 2 squares, so trees side by side touch and
/// a wood reads as one mass of leaves, not separate dots.
fn big_tree(top: Color, mid: Color, dark: Color, trunk: Color) -> Img {
    let mut t = Img::new(32, 32);
    rect(&mut t, 12, 20, 8, 10, trunk);
    rect(&mut t, 17, 20, 3, 10, D3);
    rect(&mut t, 9, 28, 4, 2, trunk);
    rect(&mut t, 19, 28, 4, 2, D3);
    // Clumps of leaves, the back ones first.
    for &(cx, cy, r) in &[(16.0, 8.0, 9.0), (7.5, 11.0, 7.5), (24.5, 11.0, 7.5), (8.5, 18.5, 7.5), (23.5, 18.5, 7.5), (16.0, 18.5, 8.5)] {
        ball(&mut t, cx, cy, r, r * 0.9, top, mid, dark);
    }
    // Little leaf marks.
    for k in 0..44 {
        let x = 2 + (h(k, 3, 7) % 28) as i32;
        let y = 1 + (h(k, 4, 7) % 24) as i32;
        let c = t.get(x, y);
        if c == mid {
            let m = if y < 13 { top } else { dark };
            t.set(x, y + 1, m);
            t.set(x + 1, y, m);
            t.set(x + 2, y + 1, m);
        }
    }
    let mut t = outline(&t);
    // Its shadow on the ground (after the outline, so it stays soft).
    for y in 26..32 {
        for x in 0..32 {
            let (dx, dy) = ((x as f32 + 0.5 - 16.0) / 13.0, (y as f32 + 0.5 - 28.5) / 3.5);
            if dx * dx + dy * dy <= 1.0 && alpha(t.get(x, y)) == 0 {
                t.set(x, y, 0x1a102050);
            }
        }
    }
    t
}
fn tall_tree(top: Color, mid: Color, dark: Color, palm: bool) -> Img {
    let mut t = Img::new(16, 32);
    if palm {
        for y in 12..30 {
            let x = 7 + ((y as f32 * 0.3).sin() * 1.5) as i32;
            t.set(x, y, D2);
            t.set(x + 1, y, D1);
            if y % 3 == 0 {
                t.set(x + 1, y, D3);
            }
        }
        for (dx, dy) in [(-7, 3), (7, 3), (-6, -4), (6, -4), (0, -6)] {
            line(&mut t, 8, 10, 8 + dx, 10 + dy, mid);
            line(&mut t, 8, 11, 8 + dx, 11 + dy, dark);
            line(&mut t, 8, 9, 8 + dx, 9 + dy, top);
        }
        disc(&mut t, 8.0, 11.0, 2.0, 2.0, D3);
    } else {
        rect(&mut t, 7, 25, 3, 5, D2);
        for (i, (cy, r)) in [(22.0, 7.5), (16.0, 6.5), (10.0, 5.0), (5.0, 3.0)].iter().enumerate() {
            let _ = i;
            for y in 0..32 {
                for x in 0..16 {
                    let dy = y as f32 + 0.5 - cy;
                    let half = r * (1.0 - (dy + 4.0) / 8.0);
                    if dy > -4.0 && dy < 3.0 && (x as f32 + 0.5 - 8.0).abs() <= half.max(0.0) {
                        let c = if x < 7 { top } else if x > 9 { dark } else { mid };
                        t.set(x, y, c);
                    }
                }
            }
        }
    }
    outline(&t)
}

fn boulder() -> Img {
    let mut t = Img::new(32, 32);
    disc(&mut t, 16.0, 28.0, 14.0, 3.0, 0x00000040);
    ball(&mut t, 16.0, 17.0, 14.0, 12.0, S4, S1, S3);
    for k in 0..14 {
        let x = 4 + (h(k, 9, 3) % 24) as i32;
        let y = 8 + (h(k, 10, 3) % 16) as i32;
        if alpha(t.get(x, y)) > 0 {
            t.set(x, y, S2);
            t.set(x + 1, y, S3);
        }
    }
    line(&mut t, 10, 12, 14, 18, S3);
    line(&mut t, 14, 18, 13, 23, S3);
    outline(&t)
}

fn small_rock(moss: bool) -> Img {
    let mut t = blank();
    disc(&mut t, 8.0, 13.5, 7.0, 2.0, 0x00000040);
    ball(&mut t, 8.0, 9.5, 6.5, 5.5, S4, S1, S3);
    if moss {
        for x in 3..13 {
            let top = (0..16).find(|y| alpha(t.get(x, *y)) > 0).unwrap_or(8);
            t.set(x, top, MOSS);
            t.set(x, top + 1, if x % 2 == 0 { MOSS } else { G2 });
        }
    }
    outline(&t)
}

/// A straw roof in layered rows, so a roof reads as one roof: a ridge on top,
/// rows of straw that overlap like shingles, and a fringe hanging over the wall.
fn thatch(kind: u8) -> Img {
    // 0 left, 1 middle, 2 right, 3/4/5 = eave left/middle/right
    let mut t = fill(THATCH);
    let top = kind < 3;
    for y in 0..16i32 {
        let gy = y + if top { 0 } else { 16 }; // y on the whole roof
        let r = (gy - 3).rem_euclid(5); // place inside a straw row
        let row = (gy - 3).div_euclid(5);
        for x in 0..16i32 {
            let tip = (x + row * 2).rem_euclid(4) == 0;
            let c = if r == 4 || (r == 3 && tip) {
                THATCH_D
            } else if r == 0 && h(x, row, 71) % 3 != 0 {
                THATCH_L
            } else if h(x, row * 7 + r / 2, 61) % 7 == 0 {
                THATCH_D
            } else {
                THATCH
            };
            t.set(x, y, c);
        }
    }
    if top {
        // The ridge
        rect(&mut t, 0, 0, 16, 1, K);
        rect(&mut t, 0, 1, 16, 2, THATCH_D);
        for x in (1..16).step_by(3) {
            t.set(x, 1, THATCH);
        }
    } else {
        // The fringe over the wall, in its shadow
        for x in 0..16 {
            t.set(x, 13, THATCH_D);
            t.set(x, 14, if x % 2 == 0 { THATCH_D } else { K });
            t.set(x, 15, if x % 3 == 0 { THATCH_D } else { 0x5a3c28ff });
        }
    }
    if kind % 3 == 0 {
        rect(&mut t, 0, 0, 1, 16, K);
        rect(&mut t, 1, 0, 1, 16, THATCH_D);
    }
    if kind % 3 == 2 {
        rect(&mut t, 15, 0, 1, 16, K);
        rect(&mut t, 13, 0, 2, 16, THATCH_D);
    }
    t
}

fn hut_wall(kind: u8) -> Img {
    // 0 plain, 1 window, 2 door
    let mut t = fill(L1);
    for y in [4, 9, 14] {
        rect(&mut t, 0, y, 16, 1, L2);
    }
    rect(&mut t, 0, 0, 1, 16, D2);
    rect(&mut t, 15, 0, 1, 16, D2);
    match kind {
        1 => {
            bevel(&mut t, 4, 3, 8, 8, D1, B2, D3);
            rect(&mut t, 5, 4, 6, 6, B2);
            rect(&mut t, 5, 4, 2, 2, B4);
            rect(&mut t, 7, 4, 1, 6, D2);
            rect(&mut t, 5, 7, 6, 1, D2);
        }
        2 => {
            bevel(&mut t, 3, 2, 10, 14, D4, D1, D3);
            rect(&mut t, 4, 3, 8, 13, D2);
            for x in [5, 8, 11] {
                rect(&mut t, x, 3, 1, 13, D3);
            }
            t.set(10, 9, GOLD);
        }
        _ => {}
    }
    t
}

fn planks(vertical: bool) -> Img {
    let mut t = fill(D1);
    for i in 0..16 {
        for j in 0..16 {
            let (a, b) = if vertical { (i, j) } else { (j, i) };
            if a % 5 == 4 {
                t.set(i, j, D3);
            } else if (b + a / 5 * 7) % 11 == 0 {
                t.set(i, j, D2);
            } else if a % 5 == 0 {
                t.set(i, j, D4);
            }
        }
    }
    t
}

fn cave_floor(rocks: bool) -> Img {
    let mut t = speckle(CAVE, &[(CAVE_D, 11), (CAVE_L, 17)], 71);
    if rocks {
        for k in 0..3 {
            let x = 2 + (h(k, 1, 73) % 11) as i32;
            let y = 2 + (h(k, 2, 73) % 11) as i32;
            rect(&mut t, x, y, 2, 2, CAVE_L);
            t.set(x + 1, y + 1, CAVE_K);
            t.set(x + 2, y + 1, CAVE_D);
        }
    }
    t
}
fn cave_wall(face: bool) -> Img {
    let mut t = speckle(CAVE_D, &[(CAVE_K, 7), (CAVE, 13)], 75);
    if face {
        for x in 0..16 {
            let top = 1 + (h(x / 3, 0, 77) % 3) as i32;
            for y in 0..16 {
                let c = if y < top {
                    CAVE_K
                } else if (x + h(x / 4, y / 5, 79) as i32) % 5 == 0 {
                    CAVE_K
                } else if x % 5 == 1 {
                    CAVE_L
                } else {
                    CAVE
                };
                t.set(x, y, c);
            }
        }
        rect(&mut t, 0, 15, 16, 1, CAVE_K);
    }
    t
}

fn brick_floor(moss: bool) -> Img {
    let mut t = fill(BRICK_L);
    for y in 0..16 {
        for x in 0..16 {
            let off = if (y / 8) % 2 == 0 { 0 } else { 4 };
            if y % 8 == 7 || (x + off) % 8 == 7 {
                t.set(x, y, BRICK);
            } else if h(x, y, 81) % 17 == 0 {
                t.set(x, y, BRICK);
            }
        }
    }
    if moss {
        for k in 0..18 {
            let x = (h(k, 1, 83) % 9) as i32 + 1;
            let y = (h(k, 2, 83) % 7) as i32 + 7;
            t.set(x, y, MOSS);
            t.set(x + 1, y, G4);
        }
    }
    t
}
fn brick_wall(face: bool) -> Img {
    if !face {
        let mut t = speckle(BRICK_D, &[(K, 9), (BRICK, 13)], 85);
        rect(&mut t, 0, 15, 16, 1, K);
        return t;
    }
    let mut t = fill(BRICK);
    for y in 0..16 {
        for x in 0..16 {
            let off = if (y / 4) % 2 == 0 { 0 } else { 3 };
            if y % 4 == 3 || (x + off) % 6 == 5 {
                t.set(x, y, BRICK_D);
            } else if y % 4 == 0 {
                t.set(x, y, BRICK_L);
            }
        }
    }
    rect(&mut t, 0, 0, 16, 2, K);
    rect(&mut t, 0, 14, 16, 2, BRICK_D);
    t
}
fn doorway(base: &Img, dir: u8) -> Img {
    // An opening in a wall: 0 north (top), 1 south, 2 west, 3 east.
    let mut t = base.clone();
    let (x, y, w, hh) = match dir {
        0 => (3, 0, 10, 16),
        1 => (3, 0, 10, 16),
        2 => (0, 3, 16, 10),
        _ => (0, 3, 16, 10),
    };
    rect(&mut t, x - 1, y, w + 2, hh, K);
    rect(&mut t, x, y, w, hh, 0x1a1422ff);
    match dir {
        0 => {
            disc(&mut t, 8.0, 3.0, 5.0, 3.0, 0x1a1422ff);
            rect(&mut t, x, 12, w, 4, BRICK_L);
        }
        1 => rect(&mut t, x, 0, w, 4, BRICK_L),
        2 => rect(&mut t, 12, y, 4, hh, BRICK_L),
        _ => rect(&mut t, 0, y, 4, hh, BRICK_L),
    }
    t
}

fn tower_floor(pattern: bool) -> Img {
    let mut t = fill(TOWER);
    for y in 0..16 {
        for x in 0..16 {
            if x % 8 == 0 || y % 8 == 0 {
                t.set(x, y, TOWER_D);
            } else if pattern && ((x % 8) - 4).abs() + ((y % 8) - 4).abs() == 2 {
                t.set(x, y, 0x9ab8e8ff);
            } else if h(x, y, 91) % 23 == 0 {
                t.set(x, y, TOWER_L);
            }
        }
    }
    t
}
fn tower_wall(kind: u8) -> Img {
    // 0 top, 1 face, 2 window
    if kind == 0 {
        let mut t = speckle(TOWER_K, &[(0x4a4e66ff, 7), (TOWER_D, 15)], 93);
        rect(&mut t, 0, 15, 16, 1, K);
        return t;
    }
    let mut t = fill(TOWER);
    for y in 0..16 {
        for x in 0..16 {
            let off = if (y / 5) % 2 == 0 { 0 } else { 4 };
            if y % 5 == 4 || (x + off) % 8 == 7 {
                t.set(x, y, TOWER_D);
            } else if y % 5 == 0 {
                t.set(x, y, TOWER_L);
            }
        }
    }
    rect(&mut t, 0, 0, 16, 1, TOWER_K);
    if kind == 2 {
        rect(&mut t, 5, 3, 6, 9, TOWER_K);
        disc(&mut t, 8.0, 4.0, 3.0, 2.0, 0x203060ff);
        rect(&mut t, 6, 4, 4, 7, 0x203060ff);
        t.set(7, 6, 0xffffffff);
        t.set(9, 9, 0xc0d8ffff);
    }
    t
}

fn flame(img: &mut Img, cx: f32, base: f32, hgt: f32, frame: i32) {
    let w = 3.0 + frame as f32 * 0.4;
    for y in 0..img.h as i32 {
        for x in 0..img.w as i32 {
            let t = (base - y as f32) / hgt;
            if !(0.0..=1.0).contains(&t) {
                continue;
            }
            let half = w * (1.0 - t) * (0.6 + 0.4 * (t * 3.0 + frame as f32).sin().abs());
            let dx = (x as f32 + 0.5 - cx - (t * 4.0 + frame as f32).sin() * 0.8).abs();
            if dx <= half {
                img.set(x, y, if dx < half * 0.4 && t < 0.6 { FIRE3 } else if dx < half * 0.75 { FIRE1 } else { FIRE2 });
            }
        }
    }
}
fn torch(base: &Img, frame: i32) -> Img {
    let mut t = base.clone();
    rect(&mut t, 6, 9, 4, 6, BRICK_D);
    rect(&mut t, 5, 8, 6, 2, S3);
    rect(&mut t, 5, 8, 6, 1, S1);
    flame(&mut t, 8.0, 8.5, 7.0, frame);
    t
}
fn brazier(frame: i32) -> Img {
    let mut t = blank();
    disc(&mut t, 8.0, 14.0, 6.0, 1.5, 0x00000050);
    rect(&mut t, 3, 9, 10, 4, GOLD_D);
    rect(&mut t, 3, 9, 10, 1, GOLD);
    rect(&mut t, 6, 13, 4, 2, GOLD_D);
    flame(&mut t, 8.0, 9.5, 8.0, frame);
    t
}

fn statue() -> Img {
    let mut t = blank();
    rect(&mut t, 3, 11, 10, 4, S3);
    rect(&mut t, 3, 11, 10, 1, S1);
    ball(&mut t, 8.0, 7.0, 4.5, 5.0, S4, S1, S2);
    disc(&mut t, 6.0, 3.0, 1.5, 2.0, S1);
    disc(&mut t, 10.0, 3.0, 1.5, 2.0, S1);
    t.set(6, 7, K);
    t.set(10, 7, K);
    outline(&t)
}

fn stairs_down(base: &Img) -> Img {
    let mut t = base.clone();
    rect(&mut t, 2, 2, 12, 12, K);
    for (i, c) in [S2, S3, 0x3a3448ff, 0x241e30ff, 0x141020ff].iter().enumerate() {
        rect(&mut t, 3, 3 + i as i32 * 2, 10, 2, *c);
    }
    rect(&mut t, 3, 13, 10, 1, 0x0a0810ff);
    t
}

pub fn adventure_tiles() -> Vec<Tile> {
    let g = grass();
    let m = meadow();
    let d = dirt();
    let s = sand();
    let mut v = vec![
        tile("Meadow", m.clone(), false),
        tile("Forest Floor", forest_floor(), false),
        tile("Meadow Flowers", flowers(&m, &[0x9ac8ffff, WHITE], 3), false),
        tile("Red Flowers", flowers(&g, &[R1, R3], 4), false),
        tile("Clover", speckle(G1, &[(G4, 9), (G3, 21)], 13), false),
        tile("Dirt", d.clone(), false),
        tile("Mud", speckle(MUD, &[(MUD_D, 7), (DIRT_D, 19)], 17), false),
        tile("Beach Sand", s.clone(), false),
        tile("Wet Sand", speckle(WET, &[(SAND_D, 9), (SAND, 15)], 33), false),
        tile("Shells", {
            let mut t = s.clone();
            for &(x, y, c) in &[(3, 4, WHITE), (11, 6, PINK_SHELL), (6, 12, WHITE)] {
                disc(&mut t, x as f32 + 0.5, y as f32 + 0.5, 1.5, 1.2, c);
                t.set(x, y + 1, SAND_D);
            }
            t
        }, false),
        anim("Sea", vec![sea(0), sea(1)], true),
        anim("Shallows", vec![shallow(0), shallow(1)], false),
        tile("Pebbles", {
            let mut t = g.clone();
            for k in 0..6 {
                let x = 2 + (h(k, 1, 23) % 12) as i32;
                let y = 2 + (h(k, 2, 23) % 12) as i32;
                rect(&mut t, x, y, 2, 1, S1);
                t.set(x, y + 1, S3);
            }
            t
        }, false),
        tile("Reeds", {
            let mut t = shallow(0);
            for k in 0..5 {
                let x = 2 + k * 3;
                line(&mut t, x, 15, x + (k % 2), 4 + k % 3, T2);
                line(&mut t, x + 1, 15, x + 1, 7, T1);
                rect(&mut t, x, 3 + k % 3, 2, 3, D2);
            }
            t
        }, false),
        tile("Lily Pad", {
            let mut t = sea(0);
            disc(&mut t, 8.0, 8.0, 5.0, 4.0, T1);
            disc(&mut t, 7.0, 7.0, 3.0, 2.0, T3);
            line(&mut t, 8, 8, 13, 6, T2);
            t.set(9, 6, PINK_SHELL);
            t
        }, true),
    ];
    for (e, n) in EDGES {
        v.push(tile(&format!("Path {n}"), blend_edge(&d, &g, e, Some(DIRT_D), 101), false));
    }
    for (e, n) in EDGES {
        v.push(tile(&format!("Shore {n}"), blend_edge(&s, &sea(0), e, Some(FOAM), 202), false));
    }
    let oak = quarters(&big_tree(T3, T1, T2, D2));
    v.push(tile_above("Oak TL", oak[0].clone()));
    v.push(tile_above("Oak TR", oak[1].clone()));
    v.push(tile("Oak BL", oak[2].clone(), true));
    v.push(tile("Oak BR", oak[3].clone(), true));
    let dark_oak = quarters(&big_tree(0x4a8a48ff, 0x2e6a3aff, T4, D3));
    v.push(tile_above("Dark Oak TL", dark_oak[0].clone()));
    v.push(tile_above("Dark Oak TR", dark_oak[1].clone()));
    v.push(tile("Dark Oak BL", dark_oak[2].clone(), true));
    v.push(tile("Dark Oak BR", dark_oak[3].clone(), true));
    let pine = tall_tree(T3, T1, T4, false);
    v.push(tile_above("Pine Top", pine.crop(0, 0, 16, 16)));
    v.push(tile("Pine Bottom", pine.crop(0, 16, 16, 16), true));
    let palm = tall_tree(T3, T1, T2, true);
    v.push(tile_above("Palm Top", palm.crop(0, 0, 16, 16)));
    v.push(tile("Palm Bottom", palm.crop(0, 16, 16, 16), true));
    v.push(tile("Stump", {
        let mut t = blank();
        disc(&mut t, 8.0, 13.0, 6.0, 2.0, 0x00000040);
        rect(&mut t, 3, 7, 10, 6, D2);
        disc(&mut t, 8.0, 7.0, 5.0, 2.5, D4);
        disc(&mut t, 8.0, 7.0, 3.0, 1.5, D1);
        outline(&t)
    }, true));
    v.push(tile("Dead Tree", {
        let mut t = blank();
        line(&mut t, 8, 15, 8, 4, D3);
        line(&mut t, 7, 15, 7, 6, D2);
        line(&mut t, 8, 8, 12, 4, D3);
        line(&mut t, 7, 9, 3, 5, D3);
        line(&mut t, 8, 5, 10, 1, D3);
        outline(&t)
    }, true));
    let bd = quarters(&boulder());
    for (i, n) in ["Boulder TL", "Boulder TR", "Boulder BL", "Boulder BR"].iter().enumerate() {
        v.push(tile(n, bd[i].clone(), true));
    }
    v.push(tile("Mossy Rock", small_rock(true), true));
    v.push(tile("Gray Rock", small_rock(false), true));
    v.push(tile("Hedge", {
        let mut t = speckle(T1, &[(T3, 5), (T2, 4)], 111);
        rect(&mut t, 0, 14, 16, 2, T4);
        t
    }, true));
    v.push(tile("Picket Fence", {
        let mut t = blank();
        rect(&mut t, 0, 6, 16, 2, L2);
        rect(&mut t, 0, 11, 16, 2, L2);
        for x in [1, 6, 11] {
            bevel(&mut t, x, 3, 4, 12, WHITE, L1, L3);
            t.set(x + 1, 2, L1);
            t.set(x + 2, 2, L1);
        }
        t
    }, true));
    // Village
    for (i, n) in ["Thatch Left", "Thatch", "Thatch Right", "Thatch Eave Left", "Thatch Eave", "Thatch Eave Right"].iter().enumerate() {
        v.push(tile(n, thatch(i as u8), true));
    }
    v.push(tile("Hut Wall", hut_wall(0), true));
    v.push(tile("Hut Window", hut_wall(1), true));
    v.push(tile("Hut Door", hut_wall(2), false));
    v.push(tile("Dock", planks(true), false));
    v.push(tile("Rope Bridge", {
        let mut t = planks(false);
        rect(&mut t, 0, 0, 16, 1, D3);
        rect(&mut t, 0, 15, 16, 1, D3);
        t
    }, false));
    v.push(tile("Dock Post", {
        let mut t = sea(1);
        disc(&mut t, 8.0, 9.0, 4.0, 4.0, D2);
        disc(&mut t, 8.0, 8.0, 4.0, 3.0, D4);
        disc(&mut t, 8.0, 8.0, 2.0, 1.5, D1);
        t
    }, true));
    v.push(tile("Well", {
        let mut t = blank();
        disc(&mut t, 8.0, 9.0, 7.0, 6.0, S3);
        disc(&mut t, 8.0, 8.0, 7.0, 6.0, S1);
        disc(&mut t, 8.0, 8.0, 4.5, 3.5, SEA_D);
        disc(&mut t, 7.0, 7.0, 1.5, 1.0, SEA_L);
        t
    }, true));
    v.push(tile("Grave", {
        let mut t = blank();
        rect(&mut t, 4, 4, 8, 10, S1);
        disc(&mut t, 8.0, 4.5, 4.0, 3.0, S1);
        rect(&mut t, 10, 4, 2, 10, S2);
        line(&mut t, 8, 6, 8, 10, S3);
        line(&mut t, 6, 7, 10, 7, S3);
        rect(&mut t, 3, 13, 10, 2, S3);
        outline(&t)
    }, true));
    v.push(tile("Ruin Floor", {
        let mut t = speckle(S1, &[(S2, 9), (S4, 21)], 121);
        rect(&mut t, 0, 7, 16, 1, S2);
        rect(&mut t, 7, 0, 1, 7, S2);
        rect(&mut t, 11, 8, 1, 8, S2);
        for k in 0..5 {
            t.set((h(k, 1, 123) % 16) as i32, (h(k, 2, 123) % 16) as i32, MOSS);
        }
        t
    }, false));
    v.push(tile("Ruin Pillar", {
        let mut t = blank();
        disc(&mut t, 8.0, 14.0, 6.0, 2.0, 0x00000040);
        rect(&mut t, 4, 2, 8, 12, S1);
        rect(&mut t, 4, 2, 2, 12, S4);
        rect(&mut t, 10, 2, 2, 12, S2);
        rect(&mut t, 3, 1, 10, 2, S4);
        rect(&mut t, 3, 13, 10, 2, S2);
        t.set(7, 6, MOSS);
        t.set(8, 7, MOSS);
        outline(&t)
    }, true));
    v.push(tile("Broken Pillar", {
        let mut t = blank();
        disc(&mut t, 8.0, 14.0, 6.0, 2.0, 0x00000040);
        rect(&mut t, 4, 8, 8, 6, S1);
        rect(&mut t, 4, 8, 2, 6, S4);
        rect(&mut t, 10, 8, 2, 6, S2);
        for x in 4..12 {
            t.set(x, 7 + (h(x, 0, 125) % 2) as i32, S4);
        }
        rect(&mut t, 3, 13, 10, 2, S2);
        outline(&t)
    }, true));
    v.push(tile("Ruin Wall", {
        let mut t = fill(S1);
        for y in 0..16 {
            for x in 0..16 {
                let off = if (y / 5) % 2 == 0 { 0 } else { 4 };
                if y % 5 == 4 || (x + off) % 8 == 7 {
                    t.set(x, y, S3);
                } else if h(x, y, 127) % 13 == 0 {
                    t.set(x, y, MOSS);
                }
            }
        }
        t
    }, true));
    // Caves
    v.push(tile("Cave Floor", cave_floor(false), false));
    v.push(tile("Cave Floor Rocks", cave_floor(true), false));
    v.push(tile("Cave Wall", cave_wall(false), true));
    v.push(tile("Cave Wall Face", cave_wall(true), true));
    v.push(tile("Cave Mouth", {
        let mut t = cave_wall(true);
        disc(&mut t, 8.0, 9.0, 6.0, 7.0, K);
        disc(&mut t, 8.0, 10.0, 5.0, 6.5, 0x100c18ff);
        rect(&mut t, 3, 10, 10, 6, 0x100c18ff);
        t
    }, false));
    v.push(tile("Stalagmite", {
        let mut t = blank();
        disc(&mut t, 8.0, 14.0, 5.0, 1.5, 0x00000050);
        for y in 2..15 {
            let half = (y - 1) as f32 * 0.4;
            for x in 0..16 {
                let dx = x as f32 + 0.5 - 8.0;
                if dx.abs() <= half {
                    t.set(x, y, if dx < -half * 0.3 { CAVE_L } else if dx > half * 0.4 { CAVE_K } else { CAVE });
                }
            }
        }
        outline(&t)
    }, true));
    v.push(tile("Glow Mushrooms", {
        let mut t = cave_floor(false);
        for &(x, y) in &[(4, 6), (10, 4), (8, 11), (12, 12)] {
            rect(&mut t, x, y + 1, 1, 2, L1);
            disc(&mut t, x as f32 + 0.5, y as f32 + 0.5, 2.0, 1.3, 0x60e0d0ff);
            t.set(x - 1, y, 0xb0fff0ff);
        }
        t
    }, false));
    v.push(tile("Stairs Down", stairs_down(&cave_floor(false)), false));
    // Dungeon (bricks)
    let bf = brick_floor(false);
    let bw = brick_wall(true);
    let bt = brick_wall(false);
    v.push(tile("Brick Floor", bf.clone(), false));
    v.push(tile("Mossy Bricks", brick_floor(true), false));
    v.push(tile("Brick Wall Top", bt.clone(), true));
    v.push(tile("Brick Wall", bw.clone(), true));
    v.push(tile("Doorway N", doorway(&bw, 0), false));
    v.push(tile("Doorway S", doorway(&bt, 1), false));
    v.push(tile("Doorway W", doorway(&bt, 2), false));
    v.push(tile("Doorway E", doorway(&bt, 3), false));
    v.push(anim("Wall Torch", vec![torch(&bw, 0), torch(&bw, 1)], true));
    v.push(tile("Statue", statue(), true));
    v.push(tile("Stone Block", {
        let mut t = bf.clone();
        bevel(&mut t, 1, 1, 14, 14, S4, S1, S3);
        rect(&mut t, 4, 4, 8, 8, S2);
        bevel(&mut t, 4, 4, 8, 8, S3, S2, S4);
        t
    }, true));
    v.push(tile("Cracked Floor", {
        let mut t = bf.clone();
        line(&mut t, 2, 3, 7, 8, BRICK_D);
        line(&mut t, 7, 8, 6, 13, BRICK_D);
        line(&mut t, 7, 8, 13, 10, BRICK_D);
        t
    }, false));
    v.push(tile("Red Carpet", {
        let mut t = fill(R2);
        rect(&mut t, 0, 0, 2, 16, GOLD_D);
        rect(&mut t, 14, 0, 2, 16, GOLD_D);
        for y in (2..16).step_by(4) {
            t.set(7, y, GOLD);
            t.set(8, y, GOLD);
            t.set(6, y + 1, R1);
            t.set(9, y + 1, R1);
        }
        t
    }, false));
    v.push(tile("Dungeon Stairs", stairs_down(&bf), false));
    // Tower
    v.push(tile("Tower Floor", tower_floor(false), false));
    v.push(tile("Tower Tiles", tower_floor(true), false));
    v.push(tile("Tower Wall Top", tower_wall(0), true));
    v.push(tile("Tower Wall", tower_wall(1), true));
    v.push(tile("Tower Window", tower_wall(2), true));
    v.push(tile("Tower Door N", {
        let mut t = tower_wall(1);
        rect(&mut t, 3, 2, 10, 14, TOWER_K);
        disc(&mut t, 8.0, 4.0, 4.0, 3.0, 0x141020ff);
        rect(&mut t, 4, 4, 8, 12, 0x141020ff);
        t
    }, false));
    v.push(anim("Brazier", vec![brazier(0), brazier(1)], true));
    v.push(tile("Tower Stairs", stairs_down(&tower_floor(false)), false));
    let lens = {
        let mut t = Img::new(32, 32);
        rect(&mut t, 4, 22, 24, 8, GOLD_D);
        rect(&mut t, 4, 22, 24, 2, GOLD);
        ball(&mut t, 16.0, 14.0, 11.0, 11.0, 0xf0f8ffff, 0xa8d0ffff, 0x6890d8ff);
        for k in 0..6 {
            let a = k as f32 * 1.05;
            line(&mut t, 16, 14, 16 + (a.cos() * 8.0) as i32, 14 + (a.sin() * 8.0) as i32, 0xd8ecffff);
        }
        outline(&t)
    };
    let lq = quarters(&lens);
    for (i, n) in ["Beacon Lens TL", "Beacon Lens TR", "Beacon Lens BL", "Beacon Lens BR"].iter().enumerate() {
        v.push(tile(n, lq[i].clone(), true));
    }
    v.push(tile("Starry Sky", {
        let mut t = fill(0x101830ff);
        for k in 0..6 {
            t.set((h(k, 1, 131) % 16) as i32, (h(k, 2, 131) % 16) as i32, if k % 2 == 0 { WHITE } else { 0x9ab0ffff });
        }
        t
    }, true));
    v
}

const PINK_SHELL: Color = 0xf8a8b8ff;

// ---- creatures -------------------------------------------------------------
fn slime(body: Color, light: Color, dark: Color, squish: bool) -> Img {
    let mut t = blank();
    let (rx, ry, cy) = if squish { (7.0, 4.2, 12.0) } else { (5.8, 5.2, 11.0) };
    disc(&mut t, 8.0, 15.0, rx, 1.2, 0x00000050);
    ball(&mut t, 8.0, cy, rx, ry, light, body, dark);
    let ey = cy as i32 - 1;
    for ex in [5, 10] {
        rect(&mut t, ex, ey, 2, 2, K);
        t.set(ex, ey, WHITE);
    }
    rect(&mut t, 4, cy as i32 - ry as i32 + 1, 2, 1, WHITE);
    outline(&t)
}
fn bat(up: bool) -> Img {
    let mut t = blank();
    let (wy, tip) = if up { (6, 2) } else { (9, 12) };
    for side in [-1i32, 1] {
        for k in 0..6 {
            let x = 8 + side * (2 + k);
            let y0 = wy + (tip - wy) * k / 6;
            line(&mut t, x, y0, x, wy + 2, PURP_D);
            t.set(x, y0, PURP);
        }
    }
    ball(&mut t, 8.0, 8.0, 3.2, 3.5, PURP_L, PURP, PURP_D);
    t.set(6, 4, PURP);
    t.set(10, 4, PURP);
    t.set(7, 7, R1);
    t.set(9, 7, R1);
    t.set(8, 9, WHITE);
    outline(&t)
}
fn crab(claws_up: bool) -> Img {
    let mut t = blank();
    disc(&mut t, 8.0, 14.5, 6.0, 1.2, 0x00000050);
    for k in 0..3 {
        line(&mut t, 4 - k, 11 + k, 2 - k, 13 + k, R2);
        line(&mut t, 11 + k, 11 + k, 13 + k, 13 + k, R2);
    }
    ball(&mut t, 8.0, 10.0, 5.5, 3.8, R3, R1, R2);
    let cy = if claws_up { 4.0 } else { 7.0 };
    ball(&mut t, 2.5, cy, 2.3, 2.0, R3, R1, R2);
    ball(&mut t, 13.5, cy, 2.3, 2.0, R3, R1, R2);
    t.set(2, cy as i32 - 1, 0);
    t.set(13, cy as i32 - 1, 0);
    rect(&mut t, 6, 5, 1, 3, R2);
    rect(&mut t, 9, 5, 1, 3, R2);
    t.set(6, 5, K);
    t.set(9, 5, K);
    outline(&t)
}
fn spitter(open: bool) -> Img {
    let mut t = blank();
    disc(&mut t, 4.0, 13.0, 3.5, 2.0, T1);
    disc(&mut t, 12.0, 13.0, 3.5, 2.0, T1);
    disc(&mut t, 8.0, 14.0, 3.0, 1.5, T2);
    rect(&mut t, 7, 9, 2, 4, T2);
    ball(&mut t, 8.0, 6.5, 5.0, 4.5, PINK_SHELL, 0xd85890ff, 0x983868ff);
    for &(x, y) in &[(5, 4), (10, 5), (7, 3)] {
        t.set(x, y, WHITE);
    }
    let r = if open { 2.2 } else { 1.3 };
    disc(&mut t, 8.0, 8.0, r, r * 0.9, K);
    outline(&t)
}
fn wisp(frame: i32) -> Img {
    let mut t = blank();
    ball(&mut t, 8.0, 7.0, 5.0, 5.0, 0xf0ffffff, 0xa0e8f0ff, 0x60b0d0ff);
    for x in 3..13 {
        let len = 3 + ((x + frame * 2) % 4) as i32;
        line(&mut t, x, 10, x, 10 + len, if x % 2 == 0 { 0xa0e8f0ff } else { 0x60b0d0ff });
    }
    rect(&mut t, 6, 6, 1, 2, K);
    rect(&mut t, 10, 6, 1, 2, K);
    outline(&t)
}
fn toad(crouch: bool) -> Img {
    let mut t = Img::new(32, 32);
    let (ry, cy) = if crouch { (9.0, 22.0) } else { (11.0, 20.0) };
    disc(&mut t, 16.0, 30.0, 14.0, 2.0, 0x00000050);
    // legs
    ball(&mut t, 5.0, 26.0, 4.5, 3.5, 0x8ab858ff, 0x5a8838ff, 0x3a6028ff);
    ball(&mut t, 27.0, 26.0, 4.5, 3.5, 0x8ab858ff, 0x5a8838ff, 0x3a6028ff);
    ball(&mut t, 16.0, cy, 13.5, ry, 0x9ac868ff, 0x6a9a48ff, 0x3e6a2eff);
    disc(&mut t, 16.0, cy + 4.0, 9.0, ry * 0.45, 0xd8d090ff);
    for &(x, y) in &[(8, 16), (22, 15), (12, 12), (25, 21), (6, 21)] {
        disc(&mut t, x as f32, y as f32 + if crouch { 2.0 } else { 0.0 }, 1.6, 1.2, 0x4a7a32ff);
    }
    for ex in [9.0, 23.0] {
        ball(&mut t, ex, cy - ry + 1.0, 4.0, 3.5, 0xb0d880ff, 0x7aa850ff, 0x4a7a32ff);
        disc(&mut t, ex, cy - ry + 1.0, 2.0, 2.0, GOLD);
        rect(&mut t, ex as i32, (cy - ry) as i32, 1, 3, K);
    }
    line(&mut t, 8, cy as i32 + 1, 24, cy as i32 + 1, 0x2a4a1eff);
    outline(&t)
}
fn wraith(frame: i32) -> Img {
    let mut t = Img::new(32, 32);
    for y in 2..30 {
        let half = if y < 12 { (y as f32 - 1.0) * 0.9 } else { 9.0 + (y - 12) as f32 * 0.25 };
        for x in 0..32 {
            let dx = x as f32 + 0.5 - 16.0;
            let wave = if y > 24 { ((x as f32 * 0.9 + frame as f32 * 2.0).sin() + 1.0) * 2.0 } else { 0.0 };
            if dx.abs() <= half && (y as f32) < 30.0 - wave {
                t.set(x, y, if dx < -half * 0.4 { 0x9a8ab8ff } else if dx > half * 0.5 { 0x4a3e6aff } else { 0x6e5e92ff });
            }
        }
    }
    disc(&mut t, 16.0, 11.0, 5.5, 5.0, 0x1a1028ff);
    disc(&mut t, 13.5, 11.0, 1.4, 1.2, 0xfff060ff);
    disc(&mut t, 18.5, 11.0, 1.4, 1.2, 0xfff060ff);
    for (sx, y) in [(-1, 16), (1, 16)] {
        let x0 = 16 + sx * 9;
        line(&mut t, x0, y, x0 + sx * 5, y + 4 + frame, 0x6e5e92ff);
        line(&mut t, x0, y + 1, x0 + sx * 5, y + 5 + frame, 0x4a3e6aff);
    }
    outline(&t)
}

// ---- items -------------------------------------------------------------------
fn heart_shape(t: &mut Img, s: f32, c: Color) {
    let (cx, cy) = (8.0, 8.0);
    disc(t, cx - 2.6 * s, cy - 1.5 * s, 3.0 * s, 3.0 * s, c);
    disc(t, cx + 2.6 * s, cy - 1.5 * s, 3.0 * s, 3.0 * s, c);
    for y in 0..16 {
        for x in 0..16 {
            let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            if dy >= -1.5 * s && dy <= 5.5 * s && dx.abs() <= (5.5 * s - dy) {
                t.set(x, y, c);
            }
        }
    }
}
fn heart(big: bool) -> Img {
    let mut t = blank();
    let s = if big {
        heart_shape(&mut t, 1.1, GOLD);
        0.8
    } else {
        0.7
    };
    heart_shape(&mut t, s, R1);
    let (hx, hy) = ((8.0 - 3.0 * s) as i32, (8.0 - 2.5 * s) as i32);
    t.set(hx, hy, R3);
    t.set(hx + 1, hy - 1, WHITE);
    outline(&t)
}
fn sword_item() -> Img {
    let mut t = blank();
    line(&mut t, 4, 12, 12, 4, S4);
    line(&mut t, 5, 12, 13, 4, S2);
    line(&mut t, 12, 3, 13, 3, WHITE);
    line(&mut t, 2, 9, 6, 13, GOLD);
    line(&mut t, 3, 13, 2, 14, D2);
    t.set(1, 15, GOLD_D);
    outline(&t)
}
fn feather() -> Img {
    let mut t = blank();
    for i in 0..11 {
        let (x, y) = (3 + i, 13 - i);
        t.set(x, y, WHITE);
        for k in 1..=(if i < 9 { 2 } else { 1 }) {
            t.set(x - k, y - k + 1, if (i + k) % 3 == 0 { 0xc8d8f0ff } else { 0xe8f0ffff });
            t.set(x + k, y + k - 1, if k == 2 { 0xa8b8e0ff } else { 0xd8e4f8ff });
        }
    }
    line(&mut t, 2, 14, 4, 12, D2);
    outline(&t)
}
fn big_key() -> Img {
    let mut t = blank();
    disc(&mut t, 5.0, 5.0, 3.8, 3.8, GOLD);
    disc(&mut t, 5.0, 5.0, 1.6, 1.6, 0);
    line(&mut t, 7, 7, 13, 13, GOLD);
    line(&mut t, 8, 7, 14, 13, GOLD_D);
    line(&mut t, 11, 13, 13, 11, GOLD);
    line(&mut t, 13, 14, 15, 12, GOLD);
    t.set(4, 3, GOLD_L);
    outline(&t)
}
fn ember(frame: i32) -> Img {
    let mut t = blank();
    for k in 0..8 {
        let a = k as f32 * 0.785 + frame as f32 * 0.39;
        line(&mut t, 8, 8, 8 + (a.cos() * 7.0) as i32, 8 + (a.sin() * 7.0) as i32, if k % 2 == 0 { FIRE1 } else { FIRE2 });
    }
    ball(&mut t, 8.0, 8.0, 4.0, 4.0, FIRE3, FIRE1, FIRE2);
    t
}
fn bush_obj() -> Img {
    let mut t = blank();
    disc(&mut t, 8.0, 14.0, 7.0, 1.6, 0x00000040);
    ball(&mut t, 8.0, 9.0, 7.0, 6.0, T3, T1, T2);
    for k in 0..12 {
        let x = 2 + (h(k, 1, 141) % 12) as i32;
        let y = 4 + (h(k, 2, 141) % 9) as i32;
        if alpha(t.get(x, y)) > 0 {
            t.set(x, y, if k % 2 == 0 { T3 } else { T2 });
        }
    }
    outline(&t)
}
fn shutter() -> Img {
    let mut t = blank();
    rect(&mut t, 1, 0, 14, 16, 0x2a2232ff);
    for x in [3, 6, 9, 12] {
        rect(&mut t, x, 0, 2, 16, S2);
        rect(&mut t, x, 0, 1, 16, S4);
    }
    rect(&mut t, 1, 4, 14, 2, S3);
    rect(&mut t, 1, 11, 14, 2, S3);
    outline(&t)
}
fn crystal(on: bool) -> Img {
    let mut t = blank();
    rect(&mut t, 4, 11, 8, 4, S3);
    rect(&mut t, 4, 11, 8, 1, S1);
    let (l, m, d) = if on { (0xffb0b0ff, R1, R2) } else { (0xb0d0ffff, U1_C, 0x2a50a8ff) };
    for y in 1..11 {
        let half = if y < 6 { (y - 1) as f32 * 0.8 } else { (11 - y) as f32 * 0.8 + 0.5 };
        for x in 0..16 {
            let dx = x as f32 + 0.5 - 8.0;
            if dx.abs() <= half {
                t.set(x, y, if dx < -half * 0.3 { l } else if dx > half * 0.4 { d } else { m });
            }
        }
    }
    outline(&t)
}
const U1_C: Color = 0x5480d8ff;
fn torch_stand(frame: i32) -> Img {
    let mut t = blank();
    disc(&mut t, 8.0, 15.0, 4.0, 1.0, 0x00000050);
    rect(&mut t, 7, 7, 2, 8, D2);
    rect(&mut t, 5, 6, 6, 2, S3);
    flame(&mut t, 8.0, 6.5, 6.0, frame);
    outline(&t)
}
fn boat() -> Img {
    let mut t = blank();
    disc(&mut t, 8.0, 9.0, 7.5, 5.0, D2);
    disc(&mut t, 8.0, 8.5, 6.5, 4.0, D1);
    disc(&mut t, 8.0, 9.0, 5.0, 2.8, D3);
    rect(&mut t, 7, 4, 2, 10, D4);
    outline(&t)
}
fn fox_statue() -> Img {
    let fox = cat("x", S1, S3);
    let mut t = fox.frames[0].clone();
    for p in t.px.iter_mut() {
        if alpha(*p) > 0 && *p != K {
            let [r, g, b, _] = split(*p);
            let v = ((r as u32 + g as u32 + b as u32) / 3) as u8;
            *p = rgba(v, v, (v as u32 + 12).min(255) as u8, 255);
        }
    }
    let mut base = blank();
    rect(&mut base, 2, 13, 12, 3, S3);
    rect(&mut base, 2, 13, 12, 1, S1);
    over(&base, &t)
}

pub fn adventure_sprites() -> Vec<Sprite> {
    let pal = |hair: Color, hair_d: Color, shirt: Color, shirt_d: Color, pants: Color, pants_d: Color, long_hair: bool| CharPal { hair, hair_d, shirt, shirt_d, pants, pants_d, long_hair };
    vec![
        character("Wren", &pal(0xc0603aff, 0x8a3e26ff, 0x3aa8a0ff, 0x2a7a78ff, 0x5a4a7aff, 0x3e3058ff, false)),
        character("Elder Maro", &pal(0xe8e8f0ff, 0xb8b8c8ff, PURP, PURP_D, PURP_D, 0x3e2468ff, false)),
        character("Smith Bo", &pal(0x2a2230ff, 0x18121eff, D2, D3, 0x5a5060ff, 0x3a3240ff, false)),
        character("Nell", &pal(0xf088b0ff, 0xc05888ff, 0xf0e070ff, 0xc8b048ff, 0x4878c8ff, 0x305898ff, true)),
        character("Fisher Tam", &pal(0x6a4a2aff, 0x4a321cff, 0x4878c8ff, 0x305898ff, 0xc89a64ff, 0xa87a48ff, false)),
        character("Lio", &pal(0xf0c040ff, 0xc09020ff, R1, R2, 0x4a6a3aff, 0x2e4a24ff, false)),
        character("Hermit Ysa", &pal(0xa8a8b0ff, 0x78787eff, 0x4a8a48ff, 0x2e6a3aff, 0x4a8a48ff, 0x2e6a3aff, true)),
        cat("Pip", 0xf08838ff, 0xc05820ff),
        creature("Slime", slime(G1, G3, G4, false), slime(G1, G3, G4, true)),
        creature("Red Slime", slime(R1, R3, R2, false), slime(R1, R3, R2, true)),
        creature("Bat", bat(true), bat(false)),
        creature("Crab", crab(true), crab(false)),
        creature("Seedspitter", spitter(false), spitter(true)),
        character_with("Bonewalker", &pal(0x6a6e88ff, 0x4a4e66ff, 0xe8e4d4ff, 0xb0ac9cff, 0x4a4e66ff, 0x2e3044ff, false), 0xe8e4d4ff, 0xb0ac9cff),
        creature("Wisp", wisp(0), wisp(1)),
        creature("Bog Toad", toad(false), toad(true)),
        creature("Fog Wraith", wraith(0), wraith(1)),
        obj("Heart", vec![heart(false)], 0.0),
        obj("Heart Container", vec![heart(true)], 0.0),
        obj("Sword", vec![sword_item()], 0.0),
        obj("Feather", vec![feather()], 0.0),
        obj("Big Key", vec![big_key()], 0.0),
        obj("Sun Ember", vec![ember(0), ember(1)], 4.0),
        obj("Bush", vec![bush_obj()], 0.0),
        obj("Shutter", vec![shutter()], 0.0),
        obj("Crystal Switch", vec![crystal(false), crystal(true)], 0.0),
        obj("Torch Stand", vec![torch_stand(0), torch_stand(1)], 6.0),
        obj("Boat", vec![boat()], 0.0),
        obj("Fox Statue", vec![fox_statue()], 0.0),
        obj("Big Flame", vec![
            {
                let mut t = blank();
                flame(&mut t, 8.0, 15.5, 15.0, 0);
                t
            },
            {
                let mut t = blank();
                flame(&mut t, 8.0, 15.5, 14.0, 1);
                t
            },
        ], 6.0),
        obj("Invisible", vec![blank()], 0.0),
    ]
}

/// How many pictures the adventure adds (tiles + sprite frames).
#[allow(dead_code)]
pub fn count() -> usize {
    adventure_tiles().iter().map(|t| t.frames.len()).sum::<usize>() + adventure_sprites().iter().map(|s| s.frames.len()).sum::<usize>()
}


//! Built-in pixel art: the default tiles and sprites every new project starts with.
//! Drawn with "string art" (one character = one pixel) plus a few procedural textures.

use crate::project::*;

// ---- Palette ---------------------------------------------------------------
pub const K: Color = 0x2a1e2eff;
pub const WHITE: Color = 0xffffffff;
pub const G1: Color = 0x7cc85aff;
pub const G2: Color = 0x5aa848ff;
pub const G3: Color = 0xa6dc70ff;
pub const G4: Color = 0x3f8a3fff;
pub const P1: Color = 0xe6cc90ff;
pub const P2: Color = 0xceaa6cff;
pub const P3: Color = 0xf4e0b0ff;
pub const B1: Color = 0x4a98ecff;
pub const B2: Color = 0x80c4ffff;
pub const B3: Color = 0x2f6cc8ff;
pub const B4: Color = 0xdaf2ffff;
pub const T1: Color = 0x3c9c4aff;
pub const T2: Color = 0x2a7538ff;
pub const T3: Color = 0x6cc65cff;
pub const T4: Color = 0x1a4a2aff;
pub const D1: Color = 0xcf9256ff;
pub const D2: Color = 0xa86c3cff;
pub const D3: Color = 0x6a3e22ff;
pub const D4: Color = 0xe8b878ff;
pub const R1: Color = 0xd85450ff;
pub const R2: Color = 0xa83a3cff;
pub const R3: Color = 0xf08470ff;
pub const U1: Color = 0x5480d8ff;
pub const U2: Color = 0x3a5aa8ff;
pub const U3: Color = 0x84aaf0ff;
pub const L1: Color = 0xf4e8ccff;
pub const L2: Color = 0xd8c49cff;
pub const L3: Color = 0xb49c78ff;
pub const S1: Color = 0xb4b4c4ff;
pub const S2: Color = 0x8c8ca4ff;
pub const S3: Color = 0x5e5e78ff;
pub const S4: Color = 0xdcdce8ff;
pub const SK: Color = 0xf8cca4ff;
pub const SKD: Color = 0xd89c78ff;
pub const RED: Color = 0xe84850ff;
pub const RED_D: Color = 0xb03038ff;
pub const YEL: Color = 0xf8d848ff;
pub const PINK: Color = 0xf890c0ff;
pub const GOLD: Color = 0xf0b830ff;
pub const GOLD_D: Color = 0xb87818ff;
pub const SHOE: Color = 0x5a3424ff;

/// Colors shown in the sprite editor palette.
pub fn default_palette() -> Vec<Color> {
    vec![
        K, 0x000000ff, S3, S2, S1, S4, WHITE, 0x5a3424ff, //
        D3, D2, D1, D4, P2, P1, P3, 0xf2e2a6ff, //
        T4, G4, T2, G2, T1, G1, G3, T3, //
        B3, B1, B2, B4, U2, U1, 0x8858c0ff, 0xb8a8f8ff, //
        R2, R1, RED, R3, PINK, 0xf08838ff, GOLD_D, GOLD, //
        YEL, SKD, SK, L3, L2, L1, 0x402838ff, 0x8c4a28ff,
    ]
}

// ---- Helpers ---------------------------------------------------------------

/// String art: each character is one pixel, looked up in the legend. '.' = transparent.
pub fn art(rows: &[&str], legend: &[(char, Color)]) -> Img {
    let h = rows.len().max(1);
    let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(16).max(1);
    let mut img = Img::new(w, h);
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            if let Some((_, c)) = legend.iter().find(|(k, _)| *k == ch) {
                img.set(x as i32, y as i32, *c);
            }
        }
    }
    img
}

fn fit16(img: Img) -> Img {
    if img.w == TS && img.h == TS {
        img
    } else {
        img.crop(0, 0, TS, TS)
    }
}

fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263) ^ seed.wrapping_mul(2246822519);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^ (h >> 16)
}

fn fill(c: Color) -> Img {
    Img::filled(TS, TS, c)
}

fn overlay(base: &Img, top: &Img) -> Img {
    let mut o = base.clone();
    for i in 0..o.px.len().min(top.px.len()) {
        if alpha(top.px[i]) > 0 {
            o.px[i] = top.px[i];
        }
    }
    o
}

fn tile(name: &str, img: Img, solid: bool) -> Tile {
    let (blend, vary) = crate::blend::defaults(name);
    Tile { name: name.into(), frames: vec![fit16(img)], solid, above: false, blend, vary, ..Default::default() }
}

// ---- Ground textures ----------------------------------------------------

/// Calm grass: a flat color with a few specks, so the grid doesn't show.
fn grass_base(seed: u32, tufts: &[(i32, i32)]) -> Img {
    let mut g = fill(G1);
    for y in 0..16 {
        for x in 0..16 {
            let h = hash(x, y, seed) % 71;
            if h == 0 {
                g.set(x, y, G3);
            } else if h <= 2 {
                g.set(x, y, G2);
            }
        }
    }
    for &(x, y) in tufts {
        g.set(x, y, G2);
        g.set(x + 2, y, G2);
        g.set(x + 1, y + 1, G2);
        g.set(x, y - 1, G3);
    }
    g
}

pub fn grass() -> Img {
    grass_base(1, &[(3, 5), (11, 12)])
}

fn path_tex() -> Img {
    let mut p = fill(P1);
    for y in 0..16 {
        for x in 0..16 {
            let h = hash(x, y, 7) % 43;
            if h == 0 {
                p.set(x, y, P2);
            } else if h == 1 {
                p.set(x, y, P3);
            }
        }
    }
    for &(x, y) in &[(3, 3), (11, 9), (6, 13)] {
        p.set(x, y, P2);
        p.set(x + 1, y, P2);
        p.set(x, y - 1, P3);
    }
    p
}

fn water(frame: i32) -> Img {
    let mut w = fill(B1);
    for y in 0..16 {
        for x in 0..16 {
            if hash(x, y, 11) % 29 == 0 {
                w.set(x, y, B3);
            }
        }
    }
    let waves = [(2, 3), (9, 6), (4, 10), (12, 13), (13, 1)];
    for (i, &(x, y)) in waves.iter().enumerate() {
        let off = if (i as i32 + frame) % 2 == 0 { 0 } else { 1 };
        let x = x + off;
        w.set(x, y, B2);
        w.set(x + 1, y, B2);
        w.set(x + 2, y - 1 + off, B4);
        w.set(x - 1, y + 1, B3);
    }
    w
}

fn plaza() -> Img {
    let mut p = fill(S1);
    for y in 0..16 {
        for x in 0..16 {
            let (bx, by) = (x % 8, y % 8);
            if bx == 7 || by == 7 {
                p.set(x, y, S2);
            } else if bx == 0 || by == 0 {
                p.set(x, y, S4);
            } else if hash(x, y, 3) % 19 == 0 {
                p.set(x, y, S2);
            }
        }
    }
    p
}

fn stone_wall() -> Img {
    let mut p = fill(S1);
    for y in 0..16 {
        for x in 0..16 {
            let row = y / 4;
            let off = if row % 2 == 0 { 0 } else { 4 };
            if y % 4 == 3 || (x + off) % 8 == 7 {
                p.set(x, y, S3);
            } else if y % 4 == 0 {
                p.set(x, y, S4);
            } else if hash(x, y, 5) % 13 == 0 {
                p.set(x, y, S2);
            }
        }
    }
    p
}

fn roof(c1: Color, c2: Color, c3: Color, side: i32, eave: bool) -> Img {
    let mut r = fill(c1);
    for y in 0..16 {
        for x in 0..16 {
            let row = y / 4;
            let off = if row % 2 == 0 { 0 } else { 2 };
            let ly = y % 4;
            if ly == 3 {
                r.set(x, y, c2);
            } else if ly == 0 && (x + off) % 4 != 3 {
                r.set(x, y, c3);
            } else if (x + off) % 4 == 3 && ly != 0 {
                r.set(x, y, c2);
            }
        }
    }
    if eave {
        for x in 0..16 {
            r.set(x, 13, c2);
            r.set(x, 14, K);
            r.set(x, 15, 0x00000060);
        }
    }
    if side < 0 {
        for y in 0..16 {
            r.set(0, y, K);
            r.set(1, y, c2);
        }
    } else if side > 0 {
        for y in 0..16 {
            r.set(15, y, K);
            r.set(14, y, c2);
        }
    }
    r
}

fn house_wall() -> Img {
    let mut w = fill(L1);
    for y in 0..16 {
        for x in 0..16 {
            if hash(x, y, 9) % 17 == 0 {
                w.set(x, y, L2);
            }
            if x % 8 == 0 && y < 13 {
                w.set(x, y, L2);
            }
        }
    }
    for x in 0..16 {
        w.set(x, 13, L3);
        w.set(x, 14, S2);
        w.set(x, 15, S3);
    }
    w
}

fn wood_floor() -> Img {
    let mut f = fill(D1);
    let seams = [3, 11, 7, 14];
    for y in 0..16 {
        for x in 0..16 {
            let row = (y / 4) as usize;
            if y % 4 == 3 {
                f.set(x, y, D2);
            } else if x == seams[row] {
                f.set(x, y, D2);
            } else if y % 4 == 0 && hash(x, y, 2) % 5 == 0 {
                f.set(x, y, D4);
            }
        }
    }
    f
}

fn inner_wall() -> Img {
    let mut w = fill(0xf0dcb4ff);
    for y in 0..16 {
        for x in 0..16 {
            if x % 4 == 1 {
                w.set(x, y, 0xe4cca0ff);
            }
        }
    }
    for x in 0..16 {
        w.set(x, 0, D3);
        w.set(x, 1, D2);
        w.set(x, 12, D3);
        w.set(x, 13, D2);
        w.set(x, 14, D2);
        w.set(x, 15, D3);
    }
    w
}

fn rug() -> Img {
    let mut r = fill(0xc84848ff);
    for y in 0..16 {
        for x in 0..16 {
            let d = ((x - 7) as i32).abs() + ((y - 7) as i32).abs();
            if d == 6 || d == 2 {
                r.set(x, y, GOLD);
            } else if d < 2 {
                r.set(x, y, 0xe8a040ff);
            }
            if hash(x, y, 4) % 23 == 0 && d > 6 {
                r.set(x, y, 0xa83838ff);
            }
        }
    }
    r
}

fn fountain_part(qx: i32, qy: i32) -> Img {
    let mut img = Img::new(16, 16);
    let base = plaza();
    for y in 0..16 {
        for x in 0..16 {
            let gx = qx * 16 + x;
            let gy = qy * 16 + y;
            let dx = gx as f32 - 15.5;
            let dy = gy as f32 - 15.5;
            let r = (dx * dx + dy * dy).sqrt();
            let c = if r < 2.5 {
                B4
            } else if r < 4.0 {
                S1
            } else if r < 4.8 {
                S3
            } else if r < 11.5 {
                if (r - 7.5).abs() < 0.5 && hash(gx, gy, 1) % 2 == 0 {
                    B2
                } else if hash(gx, gy, 8) % 31 == 0 {
                    B4
                } else {
                    B1
                }
            } else if r < 12.5 {
                S3
            } else if r < 14.5 {
                if dx + dy < 0.0 {
                    S4
                } else {
                    S1
                }
            } else if r < 15.5 {
                S3
            } else {
                base.get(x, y)
            };
            img.set(x, y, c);
        }
    }
    img
}

fn bridge() -> Img {
    let mut b = fill(D1);
    for y in 0..16 {
        for x in 0..16 {
            if x % 4 == 3 {
                b.set(x, y, D2);
            } else if hash(x, y, 6) % 11 == 0 {
                b.set(x, y, D4);
            }
        }
    }
    for x in 0..16 {
        b.set(x, 0, D3);
        b.set(x, 1, D2);
        b.set(x, 14, D2);
        b.set(x, 15, D3);
    }
    b
}

fn tall_grass() -> Img {
    let mut g = fill(G1);
    for y in 0..16 {
        for x in 0..16 {
            let lx = x % 4;
            let ly = (y + (x / 4) * 2) % 8;
            if ly >= 3 && (lx == 1 || (lx == 0 && ly >= 5) || (lx == 2 && ly >= 5)) {
                g.set(x, y, G2);
            }
            if ly == 3 && lx == 1 {
                g.set(x, y, G3);
            }
        }
    }
    g
}

fn forest_floor() -> Img {
    let mut g = fill(0x5ea84cff);
    for y in 0..16 {
        for x in 0..16 {
            let h = hash(x, y, 13) % 19;
            if h == 0 {
                g.set(x, y, G4);
            } else if h == 1 {
                g.set(x, y, G1);
            }
        }
    }
    for &(x, y) in &[(3, 5), (11, 2), (8, 12)] {
        g.set(x, y, G4);
        g.set(x + 2, y, G4);
        g.set(x + 1, y + 1, G4);
    }
    g
}

fn sand() -> Img {
    let mut s = fill(0xf2e2a6ff);
    for y in 0..16 {
        for x in 0..16 {
            if hash(x, y, 21) % 13 == 0 {
                s.set(x, y, 0xdcc888ff);
            } else if hash(x, y, 22) % 29 == 0 {
                s.set(x, y, WHITE);
            }
        }
    }
    s
}

fn counter() -> Img {
    let mut c = fill(D1);
    for x in 0..16 {
        c.set(x, 0, D3);
        c.set(x, 1, D4);
        c.set(x, 7, D3);
        for y in 8..16 {
            c.set(x, y, if x % 4 == 0 { D3 } else { D2 });
        }
        c.set(x, 15, D3);
    }
    c
}

fn doormat() -> Img {
    let mut m = wood_floor();
    for y in 3..13 {
        for x in 1..15 {
            let border = y == 3 || y == 12 || x == 1 || x == 14;
            m.set(x, y, if border { 0x7a3030ff } else if (x + y) % 4 == 0 { 0xc06040ff } else { 0xa84838ff });
        }
    }
    m
}

// ---- String art ----------------------------------------------------------

const BUSH: [&str; 16] = [
    "................",
    "................",
    ".....oooooo.....",
    "...oohhhhhhoo...",
    "..ohhhmhhhhhho..",
    "..ohmmhhhhmhho..",
    ".ohhhhhhhhmmhho.",
    ".ohmhhhhhhhhhho.",
    ".ohhhhmmhhhhmho.",
    ".ohhhhhhhhhhhho.",
    ".oddhhhhhhhmhdo.",
    "..oddhhhhhhddo..",
    "...ooddddddoo...",
    ".....oooooo.....",
    "................",
    "................",
];

const TREE: [&str; 16] = [
    "....oooooooo....",
    "..oohhhmmhhhoo..",
    ".ohhhmmmmhhhhho.",
    ".ohhmmhhhhhmhho.",
    "ohhhhhhhhmmhhhho",
    "ohmhhhhhhhhhhhdo",
    "ohhhhhmhhhhhhddo",
    "ohhhhmmhhhhhhddo",
    ".ohdhhhhhhhhddo.",
    ".oddhhhhhhhdddo.",
    "..oddddddddddo..",
    "...oooottoooo...",
    "......otTo......",
    "......otTo......",
    ".....ootTToo....",
    "................",
];

const FENCE: [&str; 16] = [
    "................",
    "................",
    "..ooo......ooo..",
    "..o4o......o4o..",
    "..o1o......o1o..",
    "ooo1oooooooo1ooo",
    "4441444444441444",
    "1112111111112111",
    "ooo1oooooooo1ooo",
    "..o1o......o1o..",
    "ooo1oooooooo1ooo",
    "4441444444441444",
    "1112111111112111",
    "ooo2oooooooo2ooo",
    "..o2o......o2o..",
    "..ooo......ooo..",
];

const FENCE_V: [&str; 16] = [
    "......o12o......",
    "......o12o......",
    ".....oo12oo.....",
    ".....o4112o.....",
    ".....o1112o.....",
    ".....oo12oo.....",
    "......o12o......",
    "......o12o......",
    "......o12o......",
    "......o12o......",
    ".....oo12oo.....",
    ".....o4112o.....",
    ".....o1112o.....",
    ".....oo12oo.....",
    "......o12o......",
    "......o12o......",
];

const ROCK: [&str; 16] = [
    "................",
    "................",
    "................",
    "....oooooooo....",
    "...o44441111o...",
    "..o4441111112o..",
    ".o44111111112o..",
    ".o41111111122o..",
    ".o11111111222o..",
    ".o11111112222o..",
    ".o21111122222o..",
    "..o222222222o...",
    "...ooooooooo....",
    "................",
    "................",
    "................",
];

const WINDOW: [&str; 16] = [
    "................",
    "................",
    "...oooooooooo...",
    "...o44444444o...",
    "...o4bbobbw2o...",
    "...o4bwobbb2o...",
    "...o4bbobbb2o...",
    "...o4oooooo2o...",
    "...o4bbobbb2o...",
    "...o4bbobbb2o...",
    "...o22222222o...",
    "..oooooooooooo..",
    "................",
    "................",
    "................",
    "................",
];

const DOOR_TILE: [&str; 16] = [
    "................",
    "...oooooooooo...",
    "..o4111oo1112o..",
    "..o4111oo1112o..",
    "..o4111oo1112o..",
    "..o4111oo1112o..",
    "..o4111oo1112o..",
    "..o4111oo11yyo..",
    "..o4111oo11yyo..",
    "..o4111oo1112o..",
    "..o4111oo1112o..",
    "..o4111oo1112o..",
    "..o4111oo1112o..",
    "..o2222oo2222o..",
    "..oooooooooooo..",
    "..kkkkkkkkkkkk..",
];

const MUSHROOMS: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "....oooo........",
    "...orrwro.......",
    "..orwrrrro......",
    "..orrrrwro......",
    "..oooooooo......",
    "....owwo...ooo..",
    "....owwo..orwro.",
    "....owwo..oooooo",
    "...oooooo..owo..",
    "...........owo..",
    "..........ooooo.",
    "................",
];

const BARREL: [&str; 16] = [
    "................",
    "....oooooooo....",
    "...o44111122o...",
    "...ommmmmmmmo...",
    "..o4111111122o..",
    "..o4111111122o..",
    "..o1111111122o..",
    "..ommmmmmmmmmo..",
    "..o4111111122o..",
    "..o1111111122o..",
    "..o1111111122o..",
    "...ommmmmmmmo...",
    "...o11111122o...",
    "....oooooooo....",
    "................",
    "................",
];

const CRATE: [&str; 16] = [
    "................",
    ".oooooooooooooo.",
    ".o444444444444o.",
    ".o4oooooooooo2o.",
    ".o4o11111122o2o.",
    ".o4o41111122o2o.",
    ".o4o14111222o2o.",
    ".o4o11411222o2o.",
    ".o4o11141222o2o.",
    ".o4o11114222o2o.",
    ".o4o11111422o2o.",
    ".o4o11111242o2o.",
    ".o4oooooooooo2o.",
    ".o222222222222o.",
    ".oooooooooooooo.",
    "................",
];

const TABLE: [&str; 16] = [
    "................",
    "................",
    ".oooooooooooooo.",
    ".o444444444444o.",
    ".o411111111112o.",
    ".o411111111112o.",
    ".o411111111112o.",
    ".o411111111112o.",
    ".o411111111112o.",
    ".o222222222222o.",
    ".oooooooooooooo.",
    ".o2o........o2o.",
    ".o2o........o2o.",
    ".ooo........ooo.",
    "................",
    "................",
];

const BOOKSHELF: [&str; 16] = [
    "oooooooooooooooo",
    "o22222222222222o",
    "o2rrbbggyyrrbb2o",
    "o2rRbBgGyYrRbB2o",
    "o2rRbBgGyYrRbB2o",
    "o2rrbbggyyrrbb2o",
    "o22222222222222o",
    "o2bbyyrrggbbpp2o",
    "o2bByYrRgGbBpP2o",
    "o2bByYrRgGbBpP2o",
    "o2bbyyrrggbbpp2o",
    "o22222222222222o",
    "o2ggkkrrrbbkyy2o",
    "o2gGkkrRrbBkyY2o",
    "o22222222222222o",
    "oooooooooooooooo",
];

const PLANT: [&str; 16] = [
    "................",
    ".......oo.......",
    "...oo.o11o.oo...",
    "..o11oo11oo11o..",
    "..o121o11o121o..",
    "...o12o12o21o...",
    "..oo11211211oo..",
    ".o112111111211o.",
    ".o12oo1111oo21o.",
    "..oo..o22o..oo..",
    "....oooooooo....",
    "....o444444o....",
    "....o4ttttto....",
    ".....otttto.....",
    ".....oooooo.....",
    "................",
];

fn tile_bush() -> Img {
    art(&BUSH, &[('o', T4), ('h', T1), ('m', T3), ('d', T2)])
}
fn tile_tree() -> Img {
    art(&TREE, &[('o', T4), ('h', T1), ('m', T3), ('d', T2), ('t', 0x9a6434ff), ('T', 0x6b4122ff)])
}

// ---- Characters -------------------------------------------------------------

const CH_DOWN: [&str; 16] = [
    "................",
    ".....oooooo.....",
    "....ohhhhhho....",
    "...ohhhhhhhho...",
    "..ohhhhhhhhhho..",
    "..ohHhhhhhhHho..",
    "..ohhsshhsshho..",
    "..ohsossssosho..",
    "..oSsossssosSo..",
    "...oSssssssSo...",
    "...oCccccccCo...",
    "..osCccccccCso..",
    "..oSoCccccCoSo..",
    "...oPppppppPo...",
    "...obbo..oppo...",
    "....oo...obbo...",
];

const CH_DOWN_LONG: [&str; 16] = [
    "................",
    ".....oooooo.....",
    "....ohhhhhho....",
    "...ohhhhhhhho...",
    "..ohhhhhhhhhho..",
    "..ohHhhhhhhHho..",
    "..ohhsshhsshho..",
    ".ohhsossssoshho.",
    ".ohSsossssosSho.",
    ".ohoSssssssSoho.",
    ".ohoCccccccCoho.",
    "..osCccccccCso..",
    "..oSoCccccCoSo..",
    "...oPppppppPo...",
    "...obbo..oppo...",
    "....oo...obbo...",
];

const CH_UP: [&str; 16] = [
    "................",
    ".....oooooo.....",
    "....ohhhhhho....",
    "...ohhhhhhhho...",
    "..ohhhhhhhhhho..",
    "..ohhhhhhhhhho..",
    "..ohhhhhhhhhho..",
    "..ohHhhhhhhHho..",
    "..oHhHhhhhHhHo..",
    "...oHHHHHHHHo...",
    "...oCccccccCo...",
    "..osCccccccCso..",
    "..oSoCccccCoSo..",
    "...oPppppppPo...",
    "...obbo..oppo...",
    "....oo...obbo...",
];

const CH_UP_LONG: [&str; 16] = [
    "................",
    ".....oooooo.....",
    "....ohhhhhho....",
    "...ohhhhhhhho...",
    "..ohhhhhhhhhho..",
    "..ohhhhhhhhhho..",
    "..ohhhhhhhhhho..",
    ".ohhHhhhhhhHhho.",
    ".ohHhHhhhhHhHho.",
    ".ohHHHHHHHHHHho.",
    ".ohhCccccccChho.",
    "..oHCccccccCHo..",
    "..oSoCccccCoSo..",
    "...oPppppppPo...",
    "...obbo..oppo...",
    "....oo...obbo...",
];

const CH_LEFT0: [&str; 16] = [
    "................",
    ".....oooooo.....",
    "....ohhhhhho....",
    "...ohhhhhhhho...",
    "..ohhhhhhhhhho..",
    "..ohhhhhhhhHho..",
    "..osshhhhhhhho..",
    "..osoSshhhhHho..",
    "..ossSshhhHHo...",
    "...oSSsoHHHo....",
    "....oCcccCo.....",
    "....oCsccCo.....",
    "....oCSccCo.....",
    "....oPpppPo.....",
    "....oppPpo......",
    "....obbobbo.....",
];

const CH_LEFT1: [&str; 16] = [
    "................",
    ".....oooooo.....",
    "....ohhhhhho....",
    "...ohhhhhhhho...",
    "..ohhhhhhhhhho..",
    "..ohhhhhhhhHho..",
    "..osshhhhhhhho..",
    "..osoSshhhhHho..",
    "..ossSshhhHHo...",
    "...oSSsoHHHo....",
    "....oCcccCo.....",
    "....osCccCo.....",
    "....oSCccCo.....",
    "....oPpppPo.....",
    "...oppo.oppo....",
    "...obbo.obbo....",
];

const CH_LEFT_LONG0: [&str; 16] = [
    "................",
    ".....oooooo.....",
    "....ohhhhhho....",
    "...ohhhhhhhho...",
    "..ohhhhhhhhhho..",
    "..ohhhhhhhhHho..",
    "..osshhhhhhhho..",
    "..osoSshhhhHho..",
    "..ossSshhhhHho..",
    "...oSSsohhhHho..",
    "....oCccchHho...",
    "....oCsccChho...",
    "....oCSccCoo....",
    "....oPpppPo.....",
    "....oppPpo......",
    "....obbobbo.....",
];

const CH_LEFT_LONG1: [&str; 16] = [
    "................",
    ".....oooooo.....",
    "....ohhhhhho....",
    "...ohhhhhhhho...",
    "..ohhhhhhhhhho..",
    "..ohhhhhhhhHho..",
    "..osshhhhhhhho..",
    "..osoSshhhhHho..",
    "..ossSshhhhHho..",
    "...oSSsohhhHho..",
    "....oCccchHho...",
    "....osCccChho...",
    "....oSCccCoo....",
    "....oPpppPo.....",
    "...oppo.oppo....",
    "...obbo.obbo....",
];

pub struct CharPal {
    pub hair: Color,
    pub hair_d: Color,
    pub shirt: Color,
    pub shirt_d: Color,
    pub pants: Color,
    pub pants_d: Color,
    pub long_hair: bool,
}

pub fn character(name: &str, p: &CharPal) -> Sprite {
    character_with(name, p, SK, SKD)
}

/// A character with its own skin colors (monsters, skeletons...).
pub fn character_with(name: &str, p: &CharPal, skin: Color, skin_d: Color) -> Sprite {
    let legend = [
        ('o', K),
        ('h', p.hair),
        ('H', p.hair_d),
        ('s', skin),
        ('S', skin_d),
        ('c', p.shirt),
        ('C', p.shirt_d),
        ('p', p.pants),
        ('P', p.pants_d),
        ('b', SHOE),
        ('w', WHITE),
    ];
    let (down, up, l0, l1) = if p.long_hair {
        (&CH_DOWN_LONG, &CH_UP_LONG, &CH_LEFT_LONG0, &CH_LEFT_LONG1)
    } else {
        (&CH_DOWN, &CH_UP, &CH_LEFT0, &CH_LEFT1)
    };
    let d0 = art(down, &legend);
    let u0 = art(up, &legend);
    let left0 = art(l0, &legend);
    let left1 = art(l1, &legend);
    Sprite {
        name: name.into(),
        kind: SpriteKind::Character,
        frames: vec![
            d0.clone(),
            d0.flipped_h(),
            u0.clone(),
            u0.flipped_h(),
            left0.clone(),
            left1.clone(),
            left0.flipped_h(),
            left1.flipped_h(),
        ],
        fps: 0.0,
        back: false,
    }
}

const CAT_DOWN: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "....o......o....",
    "...ofo....ofo...",
    "...offooooffo...",
    "...offffffffo...",
    "...ofkffffkfo...",
    "...offffnfffo...",
    "....offwwffo....",
    "....offwwffo....",
    "...offffffffo...",
    "...offffffffo...",
    "...ofoffffofo...",
    "....oo....oo....",
];

const CAT_UP: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "....o......o....",
    "...ofo....ofo...",
    "...offooooffo...",
    "...offffffffo...",
    "...offffffffo...",
    "...offFffFffo...",
    "....offffffo....",
    "....offffffo....",
    "...offffffffo...",
    "...offffffffooo.",
    "...ofoffffofoFo.",
    "....oo....oo.o..",
];

const CAT_LEFT0: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "..o.o...........",
    ".ofofo......oo..",
    ".offffo.....ofo.",
    "okffffoooooooFo.",
    "onfffffffffffo..",
    ".offwfffffffFo..",
    "..offffffffffo..",
    "..offFffffFffo..",
    "..ofoffooffofo..",
    "..oo.oo..oo.oo..",
    "................",
];

const CAT_LEFT1: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "..o.o...........",
    ".ofofo.......oo.",
    ".offffo.....oFo.",
    "okffffooooooofo.",
    "onfffffffffffo..",
    ".offwfffffffFo..",
    "..offffffffffo..",
    "..offFffffFffo..",
    "...offoffoffo...",
    "...oo.oooo.oo...",
    "................",
];

pub fn cat(name: &str, fur: Color, fur_d: Color) -> Sprite {
    let legend = [('o', K), ('f', fur), ('F', fur_d), ('k', K), ('n', PINK), ('w', WHITE)];
    let d = art(&CAT_DOWN, &legend);
    let u = art(&CAT_UP, &legend);
    let l0 = art(&CAT_LEFT0, &legend);
    let l1 = art(&CAT_LEFT1, &legend);
    Sprite {
        name: name.into(),
        kind: SpriteKind::Character,
        frames: vec![d.clone(), d.flipped_h(), u.clone(), u.flipped_h(), l0.clone(), l1.clone(), l0.flipped_h(), l1.flipped_h()],
        fps: 0.0,
        back: false,
    }
}

// ---- Objects & items ----------------------------------------------------

fn obj(name: &str, frames: Vec<Img>) -> Sprite {
    Sprite { name: name.into(), kind: SpriteKind::Object, frames, fps: 0.0, back: false }
}

const SIGN: [&str; 16] = [
    "................",
    "................",
    ".oooooooooooooo.",
    ".o444444444444o.",
    ".o411111111112o.",
    ".o41kkkkkk1112o.",
    ".o411111111112o.",
    ".o41kkkkkkkk12o.",
    ".o411111111112o.",
    ".o222222222222o.",
    ".oooooooooooooo.",
    "......o12o......",
    "......o12o......",
    "......o12o......",
    ".....oo22oo.....",
    "................",
];

const CHEST_CLOSED: [&str; 16] = [
    "................",
    "................",
    "................",
    "..oooooooooooo..",
    "..o4444444444o..",
    "..o4111111112o..",
    "..o1111111122o..",
    "..ooooogGooooo..",
    "..o4111gG1112o..",
    "..o1111111112o..",
    "..o1111111122o..",
    "..o2222222222o..",
    "..oooooooooooo..",
    "................",
    "................",
    "................",
];

const CHEST_OPEN: [&str; 16] = [
    "................",
    "..oooooooooooo..",
    "..o4444444444o..",
    "..o2222222222o..",
    "..oooooooooooo..",
    "..okkkkkkkkkko..",
    "..okkkkkkkkkko..",
    "..oooooooooooo..",
    "..o4111111112o..",
    "..o1111111112o..",
    "..o1111111122o..",
    "..o2222222222o..",
    "..oooooooooooo..",
    "................",
    "................",
    "................",
];

const POT: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    ".....oooooo.....",
    "....o222222o....",
    "....oooooooo....",
    "...o11111112o...",
    "..o4111111122o..",
    "..o4111111122o..",
    "..o1111111122o..",
    "..o1111111222o..",
    "...o11112222o...",
    "....oooooooo....",
    "................",
    "................",
];

const BED: [&str; 16] = [
    ".oooooooooooooo.",
    ".o222222222222o.",
    ".oooooooooooooo.",
    ".owwwwwwwwwwwwo.",
    ".owwwwwwwwwwwgo.",
    ".oooooooooooooo.",
    ".obbbbbbbbbbbbo.",
    ".oBBBBBBBBBBBBo.",
    ".obbbbbbbbbbbbo.",
    ".obbbbbbbbbbbbo.",
    ".oBBBBBBBBBBBBo.",
    ".obbbbbbbbbbbbo.",
    ".obbbbbbbbbbbbo.",
    ".oBBBBBBBBBBBBo.",
    ".oooooooooooooo.",
    ".o2o........o2o.",
];

const DOOR: [&str; 16] = [
    "..oooooooooooo..",
    "..o4111oo1112o..",
    "..o4111oo1112o..",
    "..o4111oo1112o..",
    "..o4111oo1112o..",
    "..o4111oo1112o..",
    "..o4111oo1112o..",
    "..o4111oo11yyo..",
    "..o4111oo11yyo..",
    "..o4111oo1112o..",
    "..o4111oo1112o..",
    "..o4111oo1112o..",
    "..o4111oo1112o..",
    "..o4111oo1112o..",
    "..o2222oo2222o..",
    "..oooooooooooo..",
];

const GATE: [&str; 16] = [
    "oooooooooooooooo",
    "o41111111111112o",
    "o41111111111112o",
    "ommmmmmmmmmmmmmo",
    "o41111111111112o",
    "o41111oooo11112o",
    "o4111oyyyyo1112o",
    "o4111oyKKyo1112o",
    "o4111oyyyyo1112o",
    "o41111oooo11112o",
    "o41111111111112o",
    "ommmmmmmmmmmmmmo",
    "o41111111111112o",
    "o41111111111112o",
    "o22222222222222o",
    "oooooooooooooooo",
];

const APPLE: [&str; 16] = [
    "................",
    "................",
    "........o.......",
    ".......o3o.oo...",
    "....oooo3ollo...",
    "...orrrrorroo...",
    "..orwwrrrrrrro..",
    "..orwrrrrrrrro..",
    "..orrrrrrrrrro..",
    "..orrrrrrrrrRo..",
    "..orrrrrrrrRRo..",
    "...orrrrrrRRo...",
    "....orrooRRo....",
    ".....oo..oo.....",
    "................",
    "................",
];

const LEVER: [&str; 16] = [
    "................",
    "................",
    "..oo............",
    ".orRo...........",
    ".oRRo...........",
    "..oolo..........",
    "....olo.........",
    ".....olo........",
    "......olo.......",
    "...oooooooooo...",
    "..o2222222222o..",
    "..o2111111112o..",
    "..o2111111112o..",
    "..o2222222222o..",
    "...oooooooooo...",
    "................",
];

const KEY: [&str; 16] = [
    "................",
    "................",
    "................",
    "................",
    "...oooo.........",
    "..oyyyyo........",
    ".oyyooyyo.......",
    ".oyo..oyoooooo..",
    ".oyo..oyyyyyyyo.",
    ".oyyooyyoooyoyo.",
    "..oyyyyo...oooo.",
    "...oooo.........",
    "................",
    "................",
    "................",
    "................",
];

const COIN: [&str; 16] = [
    "................",
    "................",
    "................",
    ".....oooooo.....",
    "....oyyyyyyo....",
    "...oywyyyyyYo...",
    "...oyyyYYyyYo...",
    "...oyyYyyyyYo...",
    "...oyyyYyyyYo...",
    "...oyyyyYyyYo...",
    "...oyyYYyyYYo...",
    "....oYYYYYYo....",
    ".....oooooo.....",
    "................",
    "................",
    "................",
];

const GEM: [&str; 16] = [
    "................",
    "................",
    "......oooo......",
    ".....owwppo.....",
    "....owwpppPo....",
    "...owpppppPPo...",
    "..owppppppPPPo..",
    "..oppppppPPPPo..",
    "...oppppPPPPo...",
    "....opppPPPo....",
    ".....oppPPo.....",
    "......oPPo......",
    ".......oo.......",
    "................",
    "................",
    "................",
];

const POTION: [&str; 16] = [
    "................",
    "................",
    "......oooo......",
    "......o41o......",
    "......oooo......",
    "......owgo......",
    ".....owgggo.....",
    "....owrrrrro....",
    "...owrrrrrrro...",
    "...orrrrrrrro...",
    "...orrrrrrrRo...",
    "...orrrrrrRRo...",
    "....orrrRRRo....",
    ".....oooooo.....",
    "................",
    "................",
];

const WOOD: [(char, Color); 7] = [('o', D3), ('1', D1), ('2', D2), ('4', D4), ('k', D3), ('y', GOLD), ('g', GOLD)];

pub fn default_tiles() -> Vec<Tile> {
    let wood = &WOOD;
    let stone = [('o', S3), ('1', S1), ('2', S2), ('4', S4)];
    let mut v = vec![
        tile("Grass", grass(), false),
        tile("Grass Tufts", grass_base(2, &[(1, 3), (6, 2), (11, 4), (3, 8), (9, 9), (13, 10), (5, 13), (11, 14)]), false),
        tile("Flowers", {
            let f = art(
                &[
                    "................",
                    "................",
                    "...w............",
                    "..wyw.......r...",
                    "...w.......ryr..",
                    "............r...",
                    "................",
                    "................",
                    "......r.........",
                    ".....ryr....w...",
                    "......r....wyw..",
                    "............w...",
                    "..w.............",
                    ".wyw............",
                    "..w.............",
                    "................",
                ],
                &[('w', WHITE), ('y', YEL), ('r', RED)],
            );
            overlay(&grass(), &f)
        }, false),
        tile("Tall Grass", tall_grass(), false),
        tile("Path", path_tex(), false),
        tile("Sand", sand(), false),
        tile("Plaza", plaza(), false),
        tile("Forest Floor", forest_floor(), false),
        Tile { name: "Water".into(), frames: vec![water(0), water(1)], solid: true, above: false, blend: 1, vary: false, ..Default::default() },
        tile("Bridge", bridge(), false),
        tile("Tree", tile_tree(), true),
        tile("Bush", tile_bush(), true),
        tile("Rock", art(&ROCK, &stone), true),
        tile("Fence", art(&FENCE, wood), true),
        tile("Fence Post", art(&FENCE_V, wood), true),
        tile("Mushrooms", art(&MUSHROOMS, &[('o', K), ('r', RED), ('w', WHITE)]), false),
        tile("Barrel", art(&BARREL, &[('o', D3), ('1', D1), ('2', D2), ('4', D4), ('m', S2)]), true),
        tile("Crate", art(&CRATE, wood), true),
        tile("Stone Wall", stone_wall(), true),
        tile("Roof Left", roof(R1, R2, R3, -1, false), true),
        tile("Roof", roof(R1, R2, R3, 0, false), true),
        tile("Roof Right", roof(R1, R2, R3, 1, false), true),
        tile("Eave Left", roof(R1, R2, R3, -1, true), true),
        tile("Eave", roof(R1, R2, R3, 0, true), true),
        tile("Eave Right", roof(R1, R2, R3, 1, true), true),
        tile("Blue Roof Left", roof(U1, U2, U3, -1, false), true),
        tile("Blue Roof", roof(U1, U2, U3, 0, false), true),
        tile("Blue Roof Right", roof(U1, U2, U3, 1, false), true),
        tile("Blue Eave Left", roof(U1, U2, U3, -1, true), true),
        tile("Blue Eave", roof(U1, U2, U3, 0, true), true),
        tile("Blue Eave Right", roof(U1, U2, U3, 1, true), true),
        tile("House Wall", house_wall(), true),
        tile("House Window", overlay(&house_wall(), &art(&WINDOW, &[('o', D3), ('4', D4), ('2', D2), ('b', B2), ('w', B4)])), true),
        tile("House Door", overlay(&house_wall(), &art(&DOOR_TILE, &[('o', D3), ('1', D1), ('2', D2), ('4', D4), ('y', GOLD), ('k', 0x00000050)])), false),
        tile("Fountain TL", fountain_part(0, 0), true),
        tile("Fountain TR", fountain_part(1, 0), true),
        tile("Fountain BL", fountain_part(0, 1), true),
        tile("Fountain BR", fountain_part(1, 1), true),
        tile("Wood Floor", wood_floor(), false),
        tile("Inner Wall", inner_wall(), true),
        tile("Inner Window", overlay(&inner_wall(), &art(&WINDOW, &[('o', D3), ('4', D4), ('2', D2), ('b', B2), ('w', B4)])), true),
        tile("Bookshelf", art(&BOOKSHELF, &[
            ('o', D3), ('2', D2), ('k', D3),
            ('r', RED), ('R', RED_D), ('b', U1), ('B', U2), ('g', T1), ('G', T2), ('y', YEL), ('Y', GOLD_D), ('p', 0x9868d0ff), ('P', 0x6848a0ff),
        ]), true),
        tile("Rug", rug(), false),
        tile("Table", art(&TABLE, wood), true),
        tile("Counter", counter(), true),
        tile("Doormat", doormat(), false),
        tile("Plant", art(&PLANT, &[('o', T4), ('1', T1), ('2', T3), ('4', 0xe8a070ff), ('t', 0xc87048ff)]), true),
        tile("Black", fill(0x14101cff), true),
    ];
    // Keep transparent object tiles crisp on top of grass by default.
    for t in v.iter_mut() {
        if t.frames.is_empty() {
            t.frames.push(Img::new(TS, TS));
        }
    }
    v
}

pub fn default_sprites() -> Vec<Sprite> {
    let wood = &WOOD;
    vec![
        character("Hero", &CharPal { hair: 0x8c4a28ff, hair_d: 0x5e2e18ff, shirt: 0x4878d8ff, shirt_d: 0x2e50a0ff, pants: 0x50506aff, pants_d: 0x383850ff, long_hair: false }),
        character("Villager", &CharPal { hair: 0x6a4a30ff, hair_d: 0x4a3020ff, shirt: 0xd05050ff, shirt_d: 0xa03838ff, pants: 0x485078ff, pants_d: 0x303858ff, long_hair: false }),
        character("Mom", &CharPal { hair: 0xc87838ff, hair_d: 0x985020ff, shirt: 0xe87890ff, shirt_d: 0xb85068ff, pants: 0xa04860ff, pants_d: 0x783048ff, long_hair: true }),
        character("Mayor", &CharPal { hair: 0xb8b8c0ff, hair_d: 0x8a8a98ff, shirt: 0x8858c0ff, shirt_d: 0x603c90ff, pants: 0x403048ff, pants_d: 0x2a2030ff, long_hair: false }),
        character("Kid", &CharPal { hair: 0xf0c840ff, hair_d: 0xc09820ff, shirt: 0xf08838ff, shirt_d: 0xc06020ff, pants: 0x4868a8ff, pants_d: 0x304878ff, long_hair: false }),
        character("Shopkeeper", &CharPal { hair: 0x403040ff, hair_d: 0x281c28ff, shirt: 0x58a050ff, shirt_d: 0x387838ff, pants: 0x705838ff, pants_d: 0x503c24ff, long_hair: false }),
        character("Girl", &CharPal { hair: 0x402838ff, hair_d: 0x281420ff, shirt: 0xf0d050ff, shirt_d: 0xc0a030ff, pants: 0x48a0a0ff, pants_d: 0x307070ff, long_hair: true }),
        character("Old Man", &CharPal { hair: 0xe8e8f0ff, hair_d: 0xb0b0c0ff, shirt: 0x8a6a48ff, shirt_d: 0x664c30ff, pants: 0x664c30ff, pants_d: 0x4a3420ff, long_hair: false }),
        character("Fisher", &CharPal { hair: 0x885030ff, hair_d: 0x603820ff, shirt: 0x4890c0ff, shirt_d: 0x306890ff, pants: 0x605040ff, pants_d: 0x403428ff, long_hair: false }),
        cat("Cat", 0xf0a040ff, 0xc07828ff),
        obj("Sign", vec![art(&SIGN, wood)]),
        obj("Chest", vec![
            art(&CHEST_CLOSED, &[('o', D3), ('1', D1), ('2', D2), ('4', D4), ('g', GOLD), ('G', GOLD_D)]),
            art(&CHEST_OPEN, &[('o', D3), ('1', D1), ('2', D2), ('4', D4), ('k', 0x3a2418ff)]),
        ]),
        obj("Pot", vec![art(&POT, &[('o', 0x5a2c1cff), ('1', 0xc87048ff), ('2', 0x9a4c30ff), ('4', 0xe8a070ff)])]),
        obj("Bed", vec![art(&BED, &[('o', D3), ('2', D2), ('w', WHITE), ('g', S4), ('b', U1), ('B', U2)])]),
        obj("Door", vec![art(&DOOR, wood)]),
        obj("Gate", vec![art(&GATE, &[('o', D3), ('1', D1), ('2', D2), ('4', D4), ('m', S2), ('y', GOLD), ('K', K)])]),
        obj("Apple", vec![art(&APPLE, &[('o', K), ('r', RED), ('R', RED_D), ('w', WHITE), ('3', D3), ('l', T3)])]),
        obj("Key", vec![art(&KEY, &[('o', GOLD_D), ('y', GOLD)])]),
        obj("Gold", vec![art(&COIN, &[('o', GOLD_D), ('y', GOLD), ('Y', 0xd89820ff), ('w', WHITE)])]),
        obj("Gem", vec![art(&GEM, &[('o', 0x382858ff), ('w', WHITE), ('p', 0xb8a8f8ff), ('P', 0x7868d0ff)])]),
        obj("Potion", vec![art(&POTION, &[('o', K), ('4', D4), ('1', D2), ('w', WHITE), ('g', 0xd8f0f8ff), ('r', RED), ('R', RED_D)])]),
        {
            let off = art(&LEVER, &[('o', K), ('r', R3), ('R', RED), ('l', S2), ('1', S1), ('2', S3)]);
            let on = off.flipped_h();
            obj("Lever", vec![off, on])
        },
    ]
}

/// Render every default tile and sprite into one sheet (developer preview).
pub fn preview_sheet(tiles: &[Tile], sprites: &[Sprite], scale: usize) -> Img {
    let cols = 12;
    let rows_t = tiles.len().div_ceil(cols);
    let rows_s = sprites.len();
    let w = cols.max(8) * 18;
    let h = rows_t * 18 + rows_s * 18 + 8;
    let mut sheet = Img::filled(w, h, 0x303040ff);
    let blit = |sheet: &mut Img, img: &Img, x: usize, y: usize| {
        for yy in 0..img.h {
            for xx in 0..img.w {
                let c = img.get(xx as i32, yy as i32);
                if alpha(c) > 0 {
                    sheet.set((x + xx) as i32, (y + yy) as i32, c | 0xff);
                }
            }
        }
    };
    for (i, t) in tiles.iter().enumerate() {
        blit(&mut sheet, &t.frames[0], (i % cols) * 18 + 1, (i / cols) * 18 + 1);
    }
    let y0 = rows_t * 18 + 8;
    for (r, s) in sprites.iter().enumerate() {
        for (f, img) in s.frames.iter().enumerate() {
            blit(&mut sheet, img, f * 18 + 1, y0 + r * 18);
        }
    }
    // scale up
    let mut big = Img::new(sheet.w * scale, sheet.h * scale);
    for y in 0..big.h {
        for x in 0..big.w {
            big.px[y * big.w + x] = sheet.px[(y / scale) * sheet.w + x / scale];
        }
    }
    big
}

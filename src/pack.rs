//! The built-in texture pack: houses, trees, rocks, walls, plants and items.
//!
//! The pictures are drawn by the scripts in `tools/art` (see STYLE.md there) and
//! packed into one big picture by `export.py`. A piece can cover many squares: a
//! house is placed with one click. Each of its squares becomes a normal tile of
//! the game, called "Cottage 2,3" (column, row) or "Daisies (pack)", so everything else (walls,
//! saving, exporting) works as always.
//!
//! Where pieces overlap, the one that stands lower on the map is in front. The
//! squares they share become one tile with both pictures, called "A 1,2 + B 3,1".

use crate::gfx;
use crate::project::{alpha, Img, Layer, Map, Project, Sprite, SpriteKind, Tile, TS};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Deserialize)]
pub struct Piece {
    pub name: String,
    /// ground, wall, big, deco, item, thing, worn, person, monster
    pub kind: String,
    pub group: String,
    /// Size in squares.
    pub w: i32,
    pub h: i32,
    pub fps: f32,
    pub blend: u8,
    /// One string per row: '#' solid, '^' in front of the player, '.' walk on it.
    solid: Vec<String>,
    pub door: Option<(i32, i32)>,
    /// Where each animation frame is in the big picture (in squares).
    pub at: Vec<(usize, usize)>,
    /// How a monster fights when it is put on a map.
    #[serde(default)]
    pub fight: Option<Fight>,
    /// What shines at night: (x, y, radius) in dots from the top left.
    #[serde(default)]
    pub light: Vec<(i32, i32, i32)>,
}

/// The first settings of a monster from the pack. They can be changed like those of any Enemy.
#[derive(Clone, Default, Deserialize)]
pub struct Fight {
    pub ai: String,
    pub hp: i32,
    pub damage: i32,
    pub speed: f32,
    pub sight: f32,
    /// Stays defeated.
    pub boss: bool,
    /// What it throws (an item).
    #[serde(default)]
    pub shot: String,
    /// What its hit also does: "poison 4".
    #[serde(default)]
    pub effect: String,
}

impl Piece {
    fn mark(&self, c: i32, r: i32) -> u8 {
        self.solid.get(r as usize).and_then(|s| s.as_bytes().get(c as usize)).copied().unwrap_or(b'.')
    }
    /// Items, usable things, people and monsters are placed as objects, the rest as tiles.
    pub fn is_object(&self) -> bool {
        matches!(self.kind.as_str(), "item" | "thing") || self.is_walker()
    }
    /// People and monsters: 8 pictures, two steps in each direction.
    pub fn is_walker(&self) -> bool {
        matches!(self.kind.as_str(), "person" | "monster")
    }
    /// How an item looks on the player (see gear.rs): nothing to place on a map.
    pub fn is_worn(&self) -> bool {
        self.kind == "worn"
    }
    pub fn is_ground(&self) -> bool {
        self.kind == "ground"
    }
    /// The left square of the trunk: the first solid square of the lowest solid row.
    pub fn trunk(&self) -> (i32, i32) {
        for r in (0..self.h).rev() {
            if let Some(c) = (0..self.w).find(|&c| self.mark(c, r) == b'#') {
                return (c, r);
            }
        }
        (0, self.h - 1)
    }
    pub fn trunk_width(&self) -> i32 {
        let (c, r) = self.trunk();
        (c..self.w).take_while(|&c| self.mark(c, r) == b'#').count().max(1) as i32
    }
    /// Where it stands: the middle of its solid part (in squares from the left) and the lowest solid row.
    fn foot(&self) -> (f32, i32) {
        for r in (0..self.h).rev() {
            let c: Vec<i32> = (0..self.w).filter(|&c| self.mark(c, r) == b'#').collect();
            if let (Some(a), Some(b)) = (c.first(), c.last()) {
                return ((a + b + 1) as f32 / 2.0, r);
            }
        }
        (self.w as f32 / 2.0, self.h - 1)
    }
}

pub struct Pack {
    pub pieces: Vec<Piece>,
    /// All pictures in one.
    pub img: Img,
    by_name: HashMap<String, usize>,
}

pub fn get() -> &'static Pack {
    static PACK: OnceLock<Pack> = OnceLock::new();
    PACK.get_or_init(|| {
        let pieces: Vec<Piece> = serde_json::from_str(include_str!("../assets/pack/pack.json")).expect("pack.json");
        let img = crate::media::decode_picture(include_bytes!("../assets/pack/pack.png")).expect("pack.png");
        let by_name = pieces.iter().enumerate().map(|(i, p)| (p.name.clone(), i)).collect();
        Pack { pieces, img, by_name }
    })
}

/// Ends the tile name of pieces that are one square.
const SINGLE: &str = " (pack)";

/// One square of a piece: (piece, column, row).
type Part = (usize, i32, i32);

impl Pack {
    pub fn find(&self, name: &str) -> Option<usize> {
        self.by_name.get(name).copied()
    }
    /// The groups of things to place on a map, what belongs together side by side.
    pub fn groups(&self) -> Vec<&str> {
        const ORDER: [&str; 30] = [
            "Ground", "Winter ground", "Floors", "Walls", "Blocks", "Rooms", "Doors", "Houses", "Village", "Winter houses", "Winter village", "Furniture", "Trees", "Plants", "Rocks", "Winter nature", "Heroes", "People", "Animals", "Monsters", "Bosses", "Things", "Weapons", "Armor", "Pickups",
            "Treasure", "Tools", "Potions", "Food", "Materials",
        ];
        let mut all: Vec<&str> = vec![];
        for p in self.pieces.iter().filter(|p| !p.is_worn()) {
            if !all.contains(&p.group.as_str()) {
                all.push(&p.group);
            }
        }
        all.sort_by_key(|g| ORDER.iter().position(|o| o == g).unwrap_or(ORDER.len()));
        all
    }
    /// The whole picture of a piece.
    pub fn picture(&self, piece: usize, frame: usize) -> Img {
        let p = &self.pieces[piece];
        let (x, y) = p.at[frame % p.at.len()];
        self.cut(x * TS, y * TS, p.w as usize * TS, p.h as usize * TS)
    }
    fn cut(&self, x: usize, y: usize, w: usize, h: usize) -> Img {
        let mut o = Img::new(w, h);
        for j in 0..h {
            let a = (y + j) * self.img.w + x;
            o.px[j * w..(j + 1) * w].copy_from_slice(&self.img.px[a..a + w]);
        }
        o
    }
    fn square(&self, (i, c, r): Part, frame: usize) -> Img {
        let p = &self.pieces[i];
        let (x, y) = p.at[frame % p.at.len()];
        self.cut((x + c as usize) * TS, (y + r as usize) * TS, TS, TS)
    }
    fn part_name(&self, (i, c, r): Part) -> String {
        let p = &self.pieces[i];
        if p.w == 1 && p.h == 1 {
            // so that it can't be mixed up with a tile of the user that has the same name
            format!("{}{SINGLE}", p.name)
        } else {
            format!("{} {},{}", p.name, c + 1, r + 1)
        }
    }
    fn parse_part(&self, s: &str) -> Option<Part> {
        if let Some(n) = s.strip_suffix(SINGLE) {
            return self.find(n).filter(|&i| self.pieces[i].w == 1 && self.pieces[i].h == 1).map(|i| (i, 0, 0));
        }
        let (name, at) = s.rsplit_once(' ')?;
        let (c, r) = at.split_once(',')?;
        let (c, r) = (c.parse::<i32>().ok()? - 1, r.parse::<i32>().ok()? - 1);
        let i = self.find(name)?;
        (c >= 0 && r >= 0 && c < self.pieces[i].w && r < self.pieces[i].h).then_some((i, c, r))
    }
    /// Is this the name of a tile that only makes sense together with others?
    pub fn is_fragment(&self, tile: &str) -> bool {
        tile.contains(" + ") || self.parse_part(tile).is_some_and(|(i, _, _)| self.pieces[i].w * self.pieces[i].h > 1)
    }
}

/// The lamps in a tile, or in a sprite that came from the pack: (x, y, radius) from its top left corner.
pub fn lamps(name: &str) -> Vec<(i32, i32, i32)> {
    let pack = get();
    let mut v = vec![];
    for part in name.split(" + ") {
        if let Some((i, c, r)) = pack.parse_part(part) {
            v.extend(pack.pieces[i].light.iter().filter(|l| l.0 / 16 == c && l.1 / 16 == r).map(|l| (l.0 - c * 16, l.1 - r * 16, l.2)));
        }
    }
    v
}
/// The lamps in a sprite of the pack.
pub fn sprite_lamps(name: &str) -> &'static [(i32, i32, i32)] {
    let pack = get();
    pack.find(name).map(|i| pack.pieces[i].light.as_slice()).unwrap_or(&[])
}

/// What one square of the map is made of: pack parts, or a tile of the user (by name).
#[derive(Clone, PartialEq)]
enum Bit {
    Pack(Part),
    Own(String),
}

fn bits_of(proj: &Project, tile: i32) -> Vec<Bit> {
    let Some(t) = usize::try_from(tile).ok().and_then(|i| proj.tiles.get(i)) else { return vec![] };
    if t.name.contains(" + ") {
        return t.name.split(" + ").map(|s| get().parse_part(s).map(Bit::Pack).unwrap_or_else(|| Bit::Own(s.into()))).collect();
    }
    vec![get().parse_part(&t.name).map(Bit::Pack).unwrap_or_else(|| Bit::Own(t.name.clone()))]
}

/// The tile that shows these parts on top of each other (made when it's new). -1 for nothing.
fn tile_for(proj: &mut Project, bits: &[Bit], layer: Layer) -> i32 {
    if bits.is_empty() {
        return -1;
    }
    let pack = get();
    let name = bits.iter().map(|b| match b { Bit::Pack(p) => pack.part_name(*p), Bit::Own(s) => s.clone() }).collect::<Vec<_>>().join(" + ");
    if let Some(i) = proj.tile_index(&name) {
        return i as i32;
    }
    let count = bits.iter().map(|b| match b {
        Bit::Pack((i, _, _)) => pack.pieces[*i].at.len(),
        Bit::Own(s) => proj.tile_index(s).map(|i| proj.tiles[i].frames.len()).unwrap_or(1),
    }).max().unwrap_or(1);
    let mut solid = false;
    let mut blend = 0;
    let mut frames = vec![Img::new(TS, TS); count.max(1)];
    for b in bits {
        match b {
            Bit::Pack(p) => {
                solid |= pack.pieces[p.0].mark(p.1, p.2) == b'#';
                blend = pack.pieces[p.0].blend;
            }
            Bit::Own(s) => solid |= proj.tile_index(s).is_some_and(|i| proj.tiles[i].solid),
        }
        for (f, out) in frames.iter_mut().enumerate() {
            let top = match b {
                Bit::Pack(p) => pack.square(*p, f),
                Bit::Own(s) => match proj.tile_index(s) {
                    Some(i) => proj.tiles[i].frames[f % proj.tiles[i].frames.len()].clone(),
                    None => continue,
                },
            };
            for (o, t) in out.px.iter_mut().zip(&top.px) {
                if alpha(*t) == 255 || alpha(*o) == 0 {
                    if alpha(*t) > 0 {
                        *o = *t;
                    }
                } else if alpha(*t) > 0 {
                    // a shadow on something: keep how see-through the lower one was
                    let a = alpha(*o).max(alpha(*t)) as u32;
                    *o = (gfx::blend(*o | 0xff, *t) & 0xffffff00) | a;
                }
            }
        }
    }
    proj.tiles.push(Tile { name, frames, solid, above: layer == Layer::Above, blend, vary: layer == Layer::Ground && blend > 0, ..Default::default() }.named());
    proj.tiles.len() as i32 - 1
}

/// Sort the parts of one map square from back to front and share them between the layers.
fn settle(proj: &mut Project, map: usize, x: i32, y: i32, mut bits: Vec<Bit>) {
    let pack = get();
    // what stands lower on the map is in front; the user's own tiles are at the back
    bits.sort_by_key(|b| match b { Bit::Pack((i, _, r)) => y - r + pack.pieces[*i].h, Bit::Own(_) => i32::MIN });
    let front = |b: &Bit| matches!(b, Bit::Pack((i, c, r)) if pack.pieces[*i].mark(*c, *r) == b'^');
    let split = bits.iter().rposition(|b| !front(b)).map(|i| i + 1).unwrap_or(0);
    let decor = tile_for(proj, &bits[..split], Layer::Decor);
    let above = tile_for(proj, &bits[split..], Layer::Above);
    let m = &mut proj.maps[map];
    let i = m.idx(x, y);
    m.decor[i] = decor;
    m.above[i] = above;
}

fn bits_at(proj: &Project, map: usize, x: i32, y: i32) -> Vec<Bit> {
    let m = &proj.maps[map];
    let i = m.idx(x, y);
    let mut b = bits_of(proj, m.decor[i]);
    b.extend(bits_of(proj, m.above[i]));
    b
}

/// Where the top left square goes when the mouse is at (x, y): the piece stands on the mouse.
pub fn origin(piece: usize, x: i32, y: i32) -> (i32, i32) {
    let p = &get().pieces[piece];
    (x - (p.w - 1) / 2, y - p.h + 1)
}

/// Paint one square with a ground of the pack. Big patterns (the ice of a lake) fit together on the whole map.
pub fn ground(proj: &mut Project, map: usize, piece: usize, x: i32, y: i32) {
    let p = &get().pieces[piece];
    if proj.maps[map].inside(x, y) {
        let t = tile_for(proj, &[Bit::Pack((piece, x.rem_euclid(p.w), y.rem_euclid(p.h)))], Layer::Ground);
        let m = &mut proj.maps[map];
        let i = m.idx(x, y);
        m.ground[i] = t;
    }
}

/// Put a whole piece on a map, its top left square at (x, y).
pub fn place(proj: &mut Project, map: usize, piece: usize, x: i32, y: i32) {
    let pack = get();
    let p = &pack.pieces[piece];
    for r in 0..p.h {
        for c in 0..p.w {
            let (mx, my) = (x + c, y + r);
            if !proj.maps[map].inside(mx, my) || pack.square((piece, c, r), 0).px.iter().all(|c| alpha(*c) == 0) {
                continue;
            }
            let bit = Bit::Pack((piece, c, r));
            if p.is_ground() {
                let t = tile_for(proj, &[bit], Layer::Ground);
                let m = &mut proj.maps[map];
                let i = m.idx(mx, my);
                m.ground[i] = t;
                continue;
            }
            let mut bits = bits_at(proj, map, mx, my);
            if !bits.contains(&bit) {
                bits.push(bit);
            }
            settle(proj, map, mx, my, bits);
        }
    }
}

/// The piece in front at a map square, with the place of its top left square.
pub fn piece_at(proj: &Project, map: usize, x: i32, y: i32) -> Option<(usize, i32, i32)> {
    match bits_at(proj, map, x, y).last() {
        Some(Bit::Pack((i, c, r))) => Some((*i, x - c, y - r)),
        _ => None,
    }
}

/// Take a whole piece away again; what was behind it comes back.
pub fn remove(proj: &mut Project, map: usize, (piece, x, y): (usize, i32, i32)) {
    let (w, h) = (get().pieces[piece].w, get().pieces[piece].h);
    for r in 0..h {
        for c in 0..w {
            let (mx, my) = (x + c, y + r);
            if proj.maps[map].inside(mx, my) {
                let mut bits = bits_at(proj, map, mx, my);
                let n = bits.len();
                bits.retain(|b| *b != Bit::Pack((piece, c, r)));
                if bits.len() != n {
                    settle(proj, map, mx, my, bits);
                }
            }
        }
    }
}

/// Make sure the game has the sprite of an item, thing, person or monster. Gives its name.
pub fn sprite(proj: &mut Project, piece: usize) -> String {
    let pack = get();
    let p = &pack.pieces[piece];
    if proj.sprite_index(&p.name).is_none() {
        proj.sprites.push(Sprite { name: p.name.clone(), kind: if p.is_worn() || p.is_walker() { SpriteKind::Character } else { SpriteKind::Object }, frames: (0..p.at.len()).map(|f| pack.picture(piece, f)).collect(), fps: p.fps, back: false });
    }
    p.name.clone()
}

/// Remove tiles of the pack that no map uses any more (after undo, or after trying things out).
pub fn tidy(proj: &mut Project) -> usize {
    drop_tiles(proj, |t| get().is_fragment(&t.name))
}

/// Remove the tiles that `which` picks, if no map uses them.
pub fn drop_tiles(proj: &mut Project, which: impl Fn(&Tile) -> bool) -> usize {
    let mut used = vec![false; proj.tiles.len()];
    let layers = |m: &Map| m.ground.iter().chain(&m.decor).chain(&m.above).copied().collect::<Vec<i32>>();
    for m in &proj.maps {
        for v in layers(m) {
            if v >= 0 && (v as usize) < used.len() {
                used[v as usize] = true;
            }
        }
    }
    let keep: Vec<bool> = proj.tiles.iter().zip(&used).map(|(t, u)| *u || !which(t)).collect();
    let mut new = vec![-1i32; keep.len()];
    let mut n = 0;
    for (i, k) in keep.iter().enumerate() {
        if *k {
            new[i] = n;
            n += 1;
        }
    }
    let gone = keep.len() - n as usize;
    if gone > 0 {
        let mut it = keep.iter();
        proj.tiles.retain(|_| *it.next().unwrap());
        for m in &mut proj.maps {
            for l in [&mut m.ground, &mut m.decor, &mut m.above] {
                for v in l.iter_mut() {
                    if *v >= 0 {
                        *v = new.get(*v as usize).copied().unwrap_or(-1);
                    }
                }
            }
        }
    }
    gone
}

/// Every piece on real maps of the engine, with the hero next to it: shows that sizes fit.
pub fn size_maps(proj: &mut Project, hero: &str) -> Vec<usize> {
    let pack = get();
    let grass = pack.find("Grass 1");
    let (w, h) = (48i32, 40i32);
    let mut maps = vec![];
    let (mut x, mut y, mut row) = (w, h, 0);
    let mut order: Vec<usize> = (0..pack.pieces.len()).filter(|&i| !pack.pieces[i].is_worn()).collect();
    order.sort_by_key(|&i| (pack.pieces[i].is_object(), pack.pieces[i].is_ground(), -pack.pieces[i].h));
    for i in order {
        let p = &pack.pieces[i];
        let (pw, ph) = if p.is_ground() { (3, 3) } else { (p.w, p.h) };
        if x + pw + 1 > w {
            x = 1;
            y += row + 1;
            row = ph;
        }
        if y + ph + 1 > h || maps.is_empty() {
            proj.maps.push(Map::new(&format!("Sizes {}", maps.len() + 1), w as usize, h as usize, 0));
            maps.push(proj.maps.len() - 1);
            if let Some(g) = grass {
                let m = proj.maps.len() - 1;
                for yy in 0..h {
                    for xx in 0..w {
                        place(proj, m, g, xx, yy);
                    }
                }
            }
            (x, y, row) = (1, 1, ph);
        }
        let m = *maps.last().unwrap();
        row = row.max(ph);
        let object = |proj: &mut Project, sprite: String, x: i32, y: i32| {
            proj.maps[m].add_object(crate::project::Object { name: format!("{sprite} {x},{y}"), sprite, x, y, ..Default::default() });
        };
        if p.is_object() {
            let s = sprite(proj, i);
            object(proj, s, x + (pw - 1) / 2, y + ph - 1);
        } else if p.is_ground() {
            for k in 0..9 {
                place(proj, m, i, x + k % 3, y + k / 3);
            }
        } else {
            place(proj, m, i, x, y);
            if ph > 1 {
                object(proj, hero.into(), x + pw, y + ph - 1);
            }
        }
        x += pw + if p.is_object() || p.is_ground() || ph == 1 { 1 } else { 2 };
    }
    maps
}

/// Replace old things on a map by pieces of the pack. An old thing is a group of tiles with the first
/// one (`names[0]`) at its top left; `w` is its width in squares, `h` its height. What was blocked stays blocked.
pub fn swap(proj: &mut Project, map: usize, names: &[&str], (w, h): (i32, i32), with: &[&str]) {
    let with: Vec<usize> = with.iter().filter_map(|n| get().find(n)).collect();
    if with.is_empty() {
        return;
    }
    let old: Vec<i32> = names.iter().filter_map(|n| proj.tile_index(n)).map(|i| i as i32).collect();
    let Some(&first) = old.first() else { return };
    let (mw, mh) = (proj.maps[map].w as i32, proj.maps[map].h as i32);
    let mut spots = vec![];
    let mut blocked = vec![];
    for y in 0..mh {
        for x in 0..mw {
            let m = &proj.maps[map];
            let i = m.idx(x, y);
            let here = [m.decor[i], m.above[i], m.ground[i]];
            if here.contains(&first) {
                spots.push((x, y));
            }
            if here[..2].iter().any(|t| old.contains(t)) {
                if proj.cell_solid(m, x, y) {
                    blocked.push((x, y));
                }
                let m = &mut proj.maps[map];
                for l in [&mut m.decor, &mut m.above] {
                    if old.contains(&l[i]) {
                        l[i] = -1;
                    }
                }
            }
        }
    }
    for (x, y) in spots {
        let n = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263);
        let piece = with[((n ^ (n >> 13)).wrapping_mul(1274126177) >> 16) as usize % with.len()];
        let (c, r) = get().pieces[piece].foot();
        place(proj, map, piece, (x as f32 + w as f32 / 2.0 - c).round() as i32, y + h - 1 - r);
    }
    for (x, y) in blocked {
        if !proj.cell_solid(&proj.maps[map], x, y) {
            let i = proj.maps[map].idx(x, y);
            proj.maps[map].walls[i] = 1;
        }
    }
}

/// Give a tile of the game the picture of a one-square piece (grass, dirt...).
pub fn redraw(proj: &mut Project, tile: &str, piece: &str) {
    if let (Some(t), Some(i)) = (proj.tile_index(tile), get().find(piece)) {
        proj.tiles[t].frames = (0..get().pieces[i].at.len()).map(|f| get().picture(i, f)).collect();
    }
}

/// Turn a ground tile with a picture on it (flowers on grass) into plain ground with a piece standing on it.
pub fn plant(proj: &mut Project, map: usize, tile: &str, ground: &str, with: &[&str]) {
    let with: Vec<usize> = with.iter().filter_map(|n| get().find(n)).collect();
    let (Some(old), Some(new)) = (proj.tile_index(tile), proj.tile_index(ground)) else { return };
    if with.is_empty() {
        return;
    }
    let (mw, mh) = (proj.maps[map].w as i32, proj.maps[map].h as i32);
    for y in 0..mh {
        for x in 0..mw {
            let i = proj.maps[map].idx(x, y);
            if proj.maps[map].ground[i] == old as i32 {
                proj.maps[map].ground[i] = new as i32;
                let piece = with[(x * 7 + y * 3 + x * y) as usize % with.len()];
                let (ox, oy) = origin(piece, x, y);
                place(proj, map, piece, ox, oy);
            }
        }
    }
}

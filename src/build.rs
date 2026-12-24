//! What new games start with, and helpers that build maps from the texture pack.
//! The built-in games are made with these.

use crate::art;
use crate::blend;
use crate::pack;
use crate::project::{Img, Project, Sprite, SpriteKind, Tile};
use std::collections::HashSet;

/// The tiles of a new game: name, the piece of the pack it shows, how it blends with its neighbors
/// (see blend.rs, 0 = not), and if it blocks the player.
const TILES: [(&str, &str, u8, bool); 43] = [
    ("Grass", "Grass 4", 7, false),
    ("Grass Tufts", "Grass 3", 7, false),
    ("Meadow", "Deep Meadow", 8, false),
    ("Path", "Dirt Ground", 5, false),
    ("Sand", "Rippled Sand", 4, false),
    ("Water", "Open Water", 1, true),
    ("Snow", "Dented Snow", 8, false),
    ("Forest Floor", "Forest Floor", 6, false),
    ("Autumn Leaves", "Autumn Leaf Floor", 6, false),
    ("Mud", "Mud With Puddles", 5, false),
    ("Field", "Ploughed Field", 5, false),
    ("Gravel", "Gravel", 5, false),
    ("Cobbles", "Cobbles", 5, false),
    ("Plaza", "Flagstones", 5, false),
    ("Brick Path", "Herringbone Brick Path", 5, false),
    ("Cave Floor", "Cave Floor", 5, false),
    ("Bridge", "Plank Bridge Upright", 0, false),
    ("Bridge Across", "Plank Bridge Across", 0, false),
    ("Tall Grass", "Tall Grass", 0, false),
    ("Daisies", "Daisies", 0, false),
    ("Poppies", "Poppies", 0, false),
    ("Tulips", "Tulips", 0, false),
    ("Bluebells", "Bluebells", 0, false),
    ("Mushrooms", "Red Capped Mushrooms", 0, false),
    ("Pebbles", "Pebbles", 0, false),
    ("Seashells", "Seashells", 0, false),
    ("Rock", "Mossy Stone", 0, true),
    ("Small Rock", "Field Stone", 0, true),
    ("Hedge", "Hedge Upright", 0, true),
    ("Barrel", "Barrel", 0, true),
    ("Crate", "Crate", 0, true),
    ("Hay Bale", "Hay Bale Block", 0, true),
    ("Stone Block", "Stone Block", 0, true),
    ("Brick Block", "Brick Block", 0, true),
    ("Ice Block", "Ice Block", 0, true),
    ("Wood Floor", "Home Floor", 0, false),
    ("Wall Top", "Home Wall Top", 0, true),
    ("Wall", "Home Wall Face", 0, true),
    ("Window", "Home Window", 0, true),
    ("Dungeon Floor", "Crypt Floor", 0, false),
    ("Dungeon Wall Top", "Crypt Wall Top", 0, true),
    ("Dungeon Wall", "Crypt Wall Face", 0, true),
    ("Room Shadow", "Room Shadow", 0, false),
];

/// The people, monsters and things of a new game. What has a second picture (an open chest) names it after a "+".
const SPRITES: [(&str, &str); 42] = [
    ("Hero", "Brave Hero"),
    ("Villager", "Farmer"),
    ("Mom", "Young Mother"),
    ("Mayor", "Town Mayor"),
    ("Kid", "Messy Boy"),
    ("Shopkeeper", "Pack Merchant"),
    ("Girl", "Pigtail Girl"),
    ("Old Man", "Village Elder"),
    ("Fisher", "Fisherman"),
    ("Cat", "Ginger Cat"),
    ("Dog", "Farm Dog"),
    ("Sign", "Signpost"),
    ("Chest", "Chest+Open Chest"),
    ("Pot", "Clay Pot"),
    ("Bed", "Small Bed"),
    ("Door", "Oak Arch Door"),
    ("Gate", "Chained Door"),
    ("Shutter", "Iron Portcullis"),
    ("Lever", "Lever"),
    ("Crystal Switch", "Crystal Switch+Crystal Switch Lit"),
    ("Bush", "Berry Shrub"),
    ("Torch Stand", "Standing Torch"),
    ("Apple", "Apple"),
    ("Key", "Iron Key"),
    ("Big Key", "Lion Key"),
    ("Gold", "Coin"),
    ("Gem", "Diamond"),
    ("Potion", "Round Flask"),
    ("Heart", "Red Heart"),
    ("Heart Container", "Heart Crest"),
    ("Sword", "Short Sword"),
    ("Feather", "White Quill"),
    ("Sun Ember", "Burning Sunstone"),
    ("Slime", "Meadow Slime"),
    ("Red Slime", "Ember Slime"),
    ("Bat", "Cave Bat"),
    ("Crab", "Shore Crab"),
    ("Seedspitter", "Snoutbloom"),
    ("Bonewalker", "Skeleton Warrior"),
    ("Wisp", "Ghost Wisp"),
    ("Bog Toad", "Bog Toad"),
    ("Fog Wraith", "Fog Wraith"),
];

/// All frames of a piece. "Chest+Open Chest" are the first frames of two pieces.
fn frames(piece: &str) -> Option<(Vec<Img>, f32, SpriteKind)> {
    let pack = pack::get();
    if piece.contains('+') {
        let v: Vec<Img> = piece.split('+').filter_map(|n| pack.find(n)).map(|i| pack.picture(i, 0)).collect();
        return (!v.is_empty()).then_some((v, 0.0, SpriteKind::Object));
    }
    let i = pack.find(piece)?;
    let p = &pack.pieces[i];
    Some(((0..p.at.len()).map(|f| pack.picture(i, f)).collect(), p.fps, if p.is_walker() { SpriteKind::Character } else { SpriteKind::Object }))
}

/// A person, monster or thing with the pictures of the pack. Replaces the look if the game has it already.
pub fn cast(p: &mut Project, name: &str, piece: &str) {
    let Some((frames, fps, kind)) = frames(piece) else {
        debug_assert!(false, "the pack has no {piece}");
        return;
    };
    let s = Sprite { name: name.into(), kind, frames, fps, back: false };
    match p.sprite_index(name) {
        Some(i) => p.sprites[i] = s,
        None => p.sprites.push(s),
    }
}

pub fn tiles() -> Vec<Tile> {
    let mut v: Vec<Tile> = TILES
        .iter()
        .filter_map(|(name, piece, blend, solid)| Some(Tile { name: name.to_string(), frames: frames(piece)?.0, solid: *solid, above: false, blend: *blend, vary: blend::defaults(name).1, ..Default::default() }.named()))
        .collect();
    v.push(Tile { name: "Black".into(), frames: vec![Img::filled(16, 16, 0x14101cff)], solid: true, above: false, ..Default::default() });
    v
}

pub fn sprites(p: &mut Project) {
    for (name, piece) in SPRITES {
        cast(p, name, piece);
    }
    // the lever tips over when it is used
    if let Some(i) = p.sprite_index("Lever") {
        let on = p.sprites[i].frames[0].flipped_h();
        p.sprites[i].frames.push(on);
    }
    p.sprites.push(Sprite { name: "Invisible".into(), kind: SpriteKind::Object, frames: vec![Img::new(16, 16)], fps: 0.0, back: false });
}

/// Take the flat tiles of the first versions out again, where no map uses them.
pub fn drop_old_tiles(p: &mut Project, keep: &[&str]) {
    let old: HashSet<String> = art::default_tiles().into_iter().chain(crate::art_adv::adventure_tiles()).map(|t| t.name).filter(|n| !keep.contains(&n.as_str())).collect();
    pack::drop_tiles(p, |t| old.contains(&t.name));
}

/// Put a piece on a map, its top left square at (x, y).
pub fn put(p: &mut Project, m: usize, piece: &str, x: i32, y: i32) {
    match pack::get().find(piece) {
        Some(i) => pack::place(p, m, i, x, y),
        None => debug_assert!(false, "the pack has no {piece}"),
    }
}

pub fn put_all(p: &mut Project, m: usize, things: &[(&str, i32, i32)]) {
    for (piece, x, y) in things {
        put(p, m, piece, *x, *y);
        // things you can use (an anvil) have no solid squares of their own
        if pack::get().find(piece).is_some_and(|i| pack::get().pieces[i].kind == "thing") && p.maps[m].inside(*x, *y) {
            let i = p.maps[m].idx(*x, *y);
            p.maps[m].walls[i] = 1;
        }
    }
}

/// Paint the ground of a whole map from its plan: which ground of the pack each letter shows.
pub fn ground(p: &mut Project, m: usize, rows: &[&str], legend: &[(char, &str)]) {
    let pieces: Vec<(char, usize)> = legend.iter().filter_map(|(c, n)| Some((*c, pack::get().find(n)?))).collect();
    debug_assert!(pieces.len() == legend.len(), "a ground is missing in the pack");
    for (y, r) in rows.iter().enumerate() {
        for (x, c) in r.chars().enumerate() {
            if let Some((_, piece)) = pieces.iter().find(|(k, _)| *k == c) {
                pack::ground(p, m, *piece, x as i32, y as i32);
            }
        }
    }
}

fn pick(x: i32, y: i32, n: usize) -> usize {
    let h = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263);
    ((h ^ (h >> 13)).wrapping_mul(1274126177) >> 16) as usize % n.max(1)
}

/// One of these small pieces on every square marked `c` in the plan.
pub fn scatter(p: &mut Project, m: usize, rows: &[&str], c: char, pieces: &[&str]) {
    for (y, r) in rows.iter().enumerate() {
        for (x, _) in r.chars().enumerate().filter(|(_, k)| *k == c) {
            let (x, y) = (x as i32, y as i32);
            let piece = pieces[pick(x, y, pieces.len())];
            let h = pack::get().find(piece).map(|i| pack::get().pieces[i].h).unwrap_or(1);
            put(p, m, piece, x, y - h + 1);
        }
    }
}

/// Grow a wood on the squares marked `c` in the plan. At the edge of the map it goes on outside, so half
/// trees stand at the edge. `big` trees have a trunk of two squares, `small` ones fill the gaps.
/// Nobody can walk into it.
pub fn forest(p: &mut Project, m: usize, rows: &[&str], c: char, big: &[&str], small: &[&str]) {
    let pack = pack::get();
    let (w, h) = (p.maps[m].w as i32, p.maps[m].h as i32);
    let is = |x: i32, y: i32| rows[y.clamp(0, h - 1) as usize].as_bytes()[x.clamp(0, w - 1) as usize] == c as u8;
    let mut covered: HashSet<(i32, i32)> = HashSet::new();
    let mut feet: Vec<(i32, i32)> = vec![];
    let plant = |p: &mut Project, covered: &mut HashSet<(i32, i32)>, piece: usize, x: i32, y: i32| {
        // (x, y) is the left square of the trunk
        let q = &pack.pieces[piece];
        let (c, r) = q.trunk();
        pack::place(p, m, piece, x - c, y - r);
        for yy in y - r..=y {
            for xx in x..x + q.trunk_width() {
                covered.insert((xx, yy));
            }
        }
    };
    let find = |names: &[&str]| -> Vec<usize> { names.iter().filter_map(|n| pack.find(n)).collect() };
    let (big, small) = (find(big), find(small));
    if big.is_empty() || small.is_empty() {
        return;
    }
    for y in 0..h + 6 {
        for x in -1..w {
            if feet.iter().any(|(a, b)| (a - x).abs() < 2 && (b - y).abs() < 2) {
                continue;
            }
            let piece = big[pick(x, y, big.len())];
            let top = y - pack.pieces[piece].h + 1;
            if top < h && (top..=y).all(|yy| is(x, yy) && is(x + 1, yy)) {
                plant(p, &mut covered, piece, x, y);
                feet.push((x, y));
            }
        }
    }
    for y in (0..h).rev() {
        for x in 0..w {
            if is(x, y) && !covered.contains(&(x, y)) {
                let two = is(x + 1, y) && !covered.contains(&(x + 1, y)) && x + 1 < w;
                let piece = if two { big[pick(x, y, big.len())] } else { small[pick(x, y, small.len())] };
                plant(p, &mut covered, piece, x, y);
            }
        }
    }
    for y in 0..h {
        for x in 0..w {
            if is(x, y) && !p.cell_solid(&p.maps[m], x, y) {
                let i = p.maps[m].idx(x, y);
                p.maps[m].walls[i] = 1;
            }
        }
    }
}

/// The plan of a small house: 10 x 9 squares, the way out at the bottom.
pub const HUT: [&str; 9] = [
    "##########",
    "#WNWWWWNW#",
    "#........#",
    "#........#",
    "#........#",
    "#........#",
    "#........#",
    "#........#",
    "####.#####",
];

/// Build a room from its plan: walls with a dark top, a front and a shadow on the floor, then the furniture.
/// `kind` is one of the wall sets of the pack: Home, Crypt, Tower, Grotto.
///
/// `#` wall, `W` its front, `D` with a detail, `N` window, `T` torch, `n s e w` doorways, `,` floor with a
/// detail, `*` the night sky outside; `S P B K c M b` statue, pillar, blocks, candles, columns.
pub fn room(p: &mut Project, m: usize, kind: &str, rows: &[&str], things: &[(&str, i32, i32)]) {
    let map = &mut p.maps[m];
    let n = map.ground.len();
    (map.ground, map.decor, map.above, map.walls) = (vec![-1; n], vec![-1; n], vec![-1; n], vec![0; n]);
    let (w, h) = (map.w as i32, map.h as i32);
    let size = |piece: &str| pack::get().find(piece).map(|i| (pack::get().pieces[i].w, pack::get().pieces[i].h)).unwrap_or((1, 1));
    // first the night outside a high tower (a picture of 3 x 3 squares), then the floor over it
    let at = |x: i32, y: i32| if x < 0 || y < 0 || x >= w || y >= h { '#' } else { rows[y as usize].as_bytes()[x as usize] as char };
    for y in (0..h).step_by(3) {
        for x in (0..w).step_by(3).filter(|&x| at(x, y) == '*') {
            put(p, m, "Night Sky", x, y);
        }
    }
    let floor = format!("{kind} Floor");
    let (fw, fh) = size(&floor);
    for y in (0..h).step_by(fh as usize) {
        for x in (0..w).step_by(fw as usize).filter(|&x| at(x, y) != '*') {
            put(p, m, &floor, x, y);
        }
    }
    for y in 0..h {
        for x in 0..w {
            let c = at(x, y);
            let wall = match c {
                '*' => {
                    // nobody walks in the sky
                    let i = p.maps[m].idx(x, y);
                    p.maps[m].walls[i] = 1;
                    continue;
                }
                '#' => " Wall Top",
                'W' => " Wall Face",
                'D' => " Wall Face Detail",
                'N' => " Window",
                'T' if kind == "Tower" => " Lamp Wall",
                'T' => " Torch Wall",
                'n' => " Doorway North",
                's' => " Doorway South",
                'e' => " Doorway East",
                'w' => " Doorway West",
                ',' => " Floor Detail",
                _ => "",
            };
            if !wall.is_empty() {
                put(p, m, &format!("{kind}{wall}"), x, y);
            }
            let open = |c: char| !"#WDNTnsew*".contains(c);
            if open(c) {
                if "WDNT".contains(at(x, y - 1)) {
                    put(p, m, "Room Shadow", x, y);
                }
                if at(x - 1, y) == '#' {
                    put(p, m, "Room Shadow Left", x, y);
                }
            }
            let thing = match c {
                'S' => "Owl Statue",
                'P' => "Stone Pillar",
                'B' => "Mossy Block",
                'K' => "Skull Block",
                'c' => "Candle Stand",
                'M' => "Marble Column",
                'b' => "Broken Column",
                _ => continue,
            };
            put(p, m, thing, x, y + 1 - size(thing).1);
        }
    }
    put_all(p, m, things);
}

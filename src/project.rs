//! Project data: everything a game is made of (tiles, sprites, maps, songs, scripts).
//! Saved as one JSON file (*.rpgproj).

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;

/// Tile / sprite size in pixels.
pub const TS: usize = 16;

/// Packed color 0xRRGGBBAA. Alpha 0 = transparent.
pub type Color = u32;

pub fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    ((r as u32) << 24) | ((g as u32) << 16) | ((b as u32) << 8) | a as u32
}
pub fn split(c: Color) -> [u8; 4] {
    [(c >> 24) as u8, (c >> 16) as u8, (c >> 8) as u8, c as u8]
}
pub fn alpha(c: Color) -> u8 {
    c as u8
}

// ---------------------------------------------------------------------------
// Images
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Img {
    pub w: usize,
    pub h: usize,
    pub px: Vec<Color>,
}

impl Default for Img {
    fn default() -> Self {
        Img::new(TS, TS)
    }
}

impl Img {
    pub fn new(w: usize, h: usize) -> Self {
        Img { w, h, px: vec![0; w * h] }
    }
    pub fn filled(w: usize, h: usize, c: Color) -> Self {
        Img { w, h, px: vec![c; w * h] }
    }
    #[inline]
    pub fn get(&self, x: i32, y: i32) -> Color {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            return 0;
        }
        self.px[y as usize * self.w + x as usize]
    }
    #[inline]
    pub fn set(&mut self, x: i32, y: i32, c: Color) {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            return;
        }
        self.px[y as usize * self.w + x as usize] = c;
    }
    pub fn flipped_h(&self) -> Img {
        let mut o = Img::new(self.w, self.h);
        for y in 0..self.h {
            for x in 0..self.w {
                o.px[y * self.w + x] = self.px[y * self.w + (self.w - 1 - x)];
            }
        }
        o
    }
    pub fn flipped_v(&self) -> Img {
        let mut o = Img::new(self.w, self.h);
        for y in 0..self.h {
            for x in 0..self.w {
                o.px[y * self.w + x] = self.px[(self.h - 1 - y) * self.w + x];
            }
        }
        o
    }
    pub fn shifted(&self, dx: i32, dy: i32) -> Img {
        let mut o = Img::new(self.w, self.h);
        for y in 0..self.h as i32 {
            for x in 0..self.w as i32 {
                let sx = (x - dx).rem_euclid(self.w as i32);
                let sy = (y - dy).rem_euclid(self.h as i32);
                o.set(x, y, self.get(sx, sy));
            }
        }
        o
    }
    pub fn has_transparency(&self) -> bool {
        self.px.iter().any(|c| alpha(*c) < 255)
    }
    pub fn to_rgba_bytes(&self) -> Vec<u8> {
        let mut v = Vec::with_capacity(self.px.len() * 4);
        for c in &self.px {
            v.extend_from_slice(&split(*c));
        }
        v
    }
    pub fn from_rgba_bytes(w: usize, h: usize, b: &[u8]) -> Img {
        let mut img = Img::new(w, h);
        for (i, ch) in b.chunks(4).enumerate().take(w * h) {
            if ch.len() == 4 {
                img.px[i] = rgba(ch[0], ch[1], ch[2], ch[3]);
            }
        }
        img
    }
    /// Copy a sub-rectangle.
    pub fn crop(&self, x0: usize, y0: usize, w: usize, h: usize) -> Img {
        let mut o = Img::new(w, h);
        for y in 0..h {
            for x in 0..w {
                o.set(x as i32, y as i32, self.get((x0 + x) as i32, (y0 + y) as i32));
            }
        }
        o
    }
    /// Recolor exact colors.
    pub fn recolor(&self, map: &[(Color, Color)]) -> Img {
        let mut o = self.clone();
        for c in o.px.iter_mut() {
            for (from, to) in map {
                if *c == *from {
                    *c = *to;
                    break;
                }
            }
        }
        o
    }
}

#[derive(Serialize, Deserialize)]
struct ImgSer {
    w: usize,
    h: usize,
    data: String,
}

impl Serialize for Img {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        ImgSer { w: self.w, h: self.h, data: b64_encode(&self.to_rgba_bytes()) }.serialize(s)
    }
}
impl<'de> Deserialize<'de> for Img {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = ImgSer::deserialize(d)?;
        let bytes = b64_decode(&s.data);
        Ok(Img::from_rgba_bytes(s.w, s.h, &bytes))
    }
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn b64_encode(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len() * 4 / 3 + 4);
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(B64[(n >> 18) as usize & 63] as char);
        out.push(B64[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { B64[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { B64[n as usize & 63] as char } else { '=' });
    }
    out
}

pub fn b64_decode(s: &str) -> Vec<u8> {
    let mut val = [255u8; 256];
    for (i, c) in B64.iter().enumerate() {
        val[*c as usize] = i as u8;
    }
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let mut buf = 0u32;
    let mut bits = 0;
    for c in s.bytes() {
        let v = val[c as usize];
        if v == 255 {
            continue;
        }
        buf = (buf << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Basic enums
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Dir {
    #[default]
    Down,
    Up,
    Left,
    Right,
}

impl Dir {
    pub const ALL: [Dir; 4] = [Dir::Down, Dir::Up, Dir::Left, Dir::Right];
    pub fn delta(self) -> (i32, i32) {
        match self {
            Dir::Down => (0, 1),
            Dir::Up => (0, -1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }
    pub fn opposite(self) -> Dir {
        match self {
            Dir::Down => Dir::Up,
            Dir::Up => Dir::Down,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Dir::Down => "down",
            Dir::Up => "up",
            Dir::Left => "left",
            Dir::Right => "right",
        }
    }
    pub fn parse(s: &str) -> Option<Dir> {
        match s.trim().to_lowercase().as_str() {
            "down" | "south" | "s" | "d" => Some(Dir::Down),
            "up" | "north" | "n" | "u" => Some(Dir::Up),
            "left" | "west" | "w" | "l" => Some(Dir::Left),
            "right" | "east" | "e" | "r" => Some(Dir::Right),
            _ => None,
        }
    }
    /// Index into a character sprite's frame list (2 frames per direction).
    pub fn frame_base(self) -> usize {
        match self {
            Dir::Down => 0,
            Dir::Up => 2,
            Dir::Left => 4,
            Dir::Right => 6,
        }
    }
    pub fn arrow(self) -> &'static str {
        match self {
            Dir::Down => "⬇",
            Dir::Up => "⬆",
            Dir::Left => "⬅",
            Dir::Right => "➡",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum CameraMode {
    /// Link's Awakening style: the screen slides when you reach the edge.
    #[default]
    Screen,
    /// The camera follows the player.
    Follow,
}

impl CameraMode {
    pub fn label(self) -> &'static str {
        match self {
            CameraMode::Screen => "Screen by screen (slide at edges)",
            CameraMode::Follow => "Follow the player",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum MoveStyle {
    /// Pokémon style: move one tile at a time.
    #[default]
    Grid,
    /// Zelda style: smooth free movement.
    Free,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum MoveKind {
    #[default]
    Still,
    Look,
    Wander,
    Patrol,
}

impl MoveKind {
    pub const ALL: [MoveKind; 4] = [MoveKind::Still, MoveKind::Look, MoveKind::Wander, MoveKind::Patrol];
    pub fn label(self) -> &'static str {
        match self {
            MoveKind::Still => "Stand still",
            MoveKind::Look => "Look around",
            MoveKind::Wander => "Wander around",
            MoveKind::Patrol => "Walk back and forth",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SpriteKind {
    /// 8 frames: down, up, left, right (2 walking frames each).
    #[default]
    Character,
    /// Any number of frames, plays as a loop (or picked by scripts).
    Object,
}

// ---------------------------------------------------------------------------
// Tiles & sprites
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Tile {
    pub name: String,
    /// One image, or several for an animated tile (water...).
    pub frames: Vec<Img>,
    /// Blocks walking.
    pub solid: bool,
    /// Drawn in front of the player (tree tops, roof edges).
    pub above: bool,
    /// Soft edges: a ground tile spills over neighbors with a lower level
    /// (grass over dirt, sand over water). 0 = hard square edges.
    pub blend: u8,
    /// Mirrored by position so the texture doesn't repeat every tile.
    pub vary: bool,
    /// Who walks here leaves footprints: snow, sand.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub prints: bool,
    /// The player slides on it: ice.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub slippery: bool,
}

impl Default for Tile {
    fn default() -> Self {
        Tile { name: "New Tile".into(), frames: vec![Img::new(TS, TS)], solid: false, above: false, blend: 0, vary: false, prints: false, slippery: false }
    }
}

impl Tile {
    /// Footprints and ice, by the name of a finished ground: "Fresh Snow", "Frozen Lake".
    pub fn named(mut self) -> Tile {
        let n = self.name.to_lowercase();
        self.prints = ["snow", "sand", "frosting", "beach"].iter().any(|w| n.contains(w)) && self.blend > 0 && !self.solid;
        self.slippery = ["frozen lake", "slippery"].iter().any(|w| n.contains(w)) && !self.solid;
        self
    }
    pub fn img(&self) -> &Img {
        &self.frames[0]
    }
    /// Where this tile goes when painting with the automatic layer:
    /// "above" tiles in front of the player, see-through tiles on top of the ground.
    pub fn auto_layer(&self) -> Layer {
        if self.above {
            Layer::Above
        } else if self.img().has_transparency() {
            Layer::Decor
        } else {
            Layer::Ground
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Sprite {
    pub name: String,
    pub kind: SpriteKind,
    pub frames: Vec<Img>,
    /// Animation speed for objects (frames per second). 0 = don't animate.
    pub fps: f32,
    /// Plays back and forth (1 2 3 2 1) instead of starting again (1 2 3 1 2 3).
    #[serde(skip_serializing_if = "is_false")]
    pub back: bool,
}

impl Default for Sprite {
    fn default() -> Self {
        Sprite { name: "New Sprite".into(), kind: SpriteKind::Object, frames: vec![Img::new(TS, TS)], fps: 0.0, back: false }
    }
}

fn is_false(b: &bool) -> bool {
    !*b
}

pub const CHAR_FRAME_NAMES: [&str; 8] = ["Down 1", "Down 2", "Up 1", "Up 2", "Left 1", "Left 2", "Right 1", "Right 2"];

impl Sprite {
    pub fn new_character(name: &str) -> Sprite {
        Sprite { name: name.into(), kind: SpriteKind::Character, frames: vec![Img::new(TS, TS); 8], fps: 0.0, back: false }
    }
    pub fn thumb(&self) -> &Img {
        &self.frames[0]
    }
    /// The picture that shows after t seconds.
    pub fn frame_at(&self, t: f64) -> usize {
        let n = self.frames.len().max(1);
        if self.fps <= 0.0 || n < 2 {
            return 0;
        }
        let k = (t * self.fps as f64) as usize;
        if self.back {
            let k = k % (2 * n - 2);
            if k < n { k } else { 2 * n - 2 - k }
        } else {
            k % n
        }
    }
}

// ---------------------------------------------------------------------------
// Maps & objects
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Object {
    pub id: u32,
    pub name: String,
    pub x: i32,
    pub y: i32,
    /// Sprite name ("" = invisible).
    pub sprite: String,
    pub facing: Dir,
    /// Blocks the player.
    pub solid: bool,
    /// Built-in behavior id ("talk", "door", ... or "custom").
    pub behavior: String,
    /// Behavior settings.
    pub params: BTreeMap<String, String>,
    pub movement: MoveKind,
    /// Wander radius / patrol distance.
    pub move_range: i32,
    /// Patrol direction.
    pub move_dir: Dir,
    /// Code (JavaScript): all of it when behavior == "custom". Monsters, pots, bushes and shutter
    /// doors: your own code on top of the ready-made one (see actions.rs).
    pub script: String,
    /// Starts hidden (a script can show() it).
    pub hidden: bool,
    /// Appears (only) once this event has happened.
    pub show_when: String,
    /// Disappears once this event has happened.
    pub hide_when: String,
    /// Fires this event when the player uses (or steps on) it.
    pub fires: String,
    /// How it moves all the time, and how fast.
    #[serde(skip_serializing_if = "crate::anim::Loop::is_still")]
    pub anim: crate::anim::Loop,
    #[serde(skip_serializing_if = "crate::anim::Pace::is_normal")]
    pub pace: crate::anim::Pace,
    /// How it walks.
    #[serde(skip_serializing_if = "crate::anim::Walk::is_steps")]
    pub walk: crate::anim::Walk,
}

impl Default for Object {
    fn default() -> Self {
        Object {
            id: 0,
            name: "Object".into(),
            x: 0,
            y: 0,
            sprite: String::new(),
            facing: Dir::Down,
            solid: true,
            behavior: "none".into(),
            params: BTreeMap::new(),
            movement: MoveKind::Still,
            move_range: 2,
            move_dir: Dir::Right,
            script: String::new(),
            hidden: false,
            show_when: String::new(),
            hide_when: String::new(),
            fires: String::new(),
            anim: Default::default(),
            pace: Default::default(),
            walk: Default::default(),
        }
    }
}

impl Object {
    pub fn param(&self, k: &str) -> &str {
        self.params.get(k).map(|s| s.as_str()).unwrap_or("")
    }
}

/// A named place on a map. Scripts and scenes can use it instead of numbers:
/// walk_to("Well"), teleport("Gate"), camera_to("Hill", 2).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Spot {
    pub name: String,
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Map {
    pub name: String,
    pub w: usize,
    pub h: usize,
    pub ground: Vec<i32>,
    pub decor: Vec<i32>,
    pub above: Vec<i32>,
    /// 0 = automatic (from tiles), 1 = always blocked, 2 = always walkable.
    pub walls: Vec<u8>,
    pub objects: Vec<Object>,
    pub camera: CameraMode,
    pub music: String,
    /// Code with an `enter()` function, run when the player arrives.
    pub script: String,
    pub bg: Color,
    pub next_id: u32,
    pub spots: Vec<Spot>,
    /// Ground height per cell, 0..=3 (empty = all flat). See height.rs.
    pub heights: Vec<u8>,
    /// Special cells: 1 stairs, 2 ledge, 3 hole (empty = none).
    pub marks: Vec<u8>,
    /// Draw cliffs, stairs and holes automatically.
    pub auto_cliffs: bool,
    /// 0 rock, 1 stone, 2 earth.
    pub cliff_style: u8,
    /// Falling into a hole lands on this map ("" = back to solid ground, losing a heart).
    pub hole_to: String,
    /// Snow, rain...
    #[serde(skip_serializing_if = "crate::anim::Weather::is_clear")]
    pub weather: crate::anim::Weather,
    /// Day or night.
    #[serde(skip_serializing_if = "crate::anim::Light::is_day")]
    pub light: crate::anim::Light,
}

impl Default for Map {
    fn default() -> Self {
        Map::new("Map", 20, 18, 0)
    }
}

impl Map {
    pub fn new(name: &str, w: usize, h: usize, fill: i32) -> Map {
        Map {
            name: name.into(),
            w,
            h,
            ground: vec![fill; w * h],
            decor: vec![-1; w * h],
            above: vec![-1; w * h],
            walls: vec![0; w * h],
            objects: vec![],
            camera: CameraMode::Screen,
            music: String::new(),
            script: String::new(),
            bg: rgba(24, 20, 32, 255),
            next_id: 1,
            spots: vec![],
            heights: vec![],
            marks: vec![],
            auto_cliffs: true,
            cliff_style: 0,
            hole_to: String::new(),
            weather: Default::default(),
            light: Default::default(),
        }
    }
    #[inline]
    pub fn inside(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h
    }
    #[inline]
    pub fn idx(&self, x: i32, y: i32) -> usize {
        y as usize * self.w + x as usize
    }
    pub fn layer(&self, l: Layer) -> &Vec<i32> {
        match l {
            Layer::Ground => &self.ground,
            Layer::Decor => &self.decor,
            Layer::Above => &self.above,
        }
    }
    pub fn layer_mut(&mut self, l: Layer) -> &mut Vec<i32> {
        match l {
            Layer::Ground => &mut self.ground,
            Layer::Decor => &mut self.decor,
            Layer::Above => &mut self.above,
        }
    }
    /// Resize keeping existing content in the top-left corner.
    pub fn resize(&mut self, nw: usize, nh: usize, fill: i32) {
        let nw = nw.clamp(1, 512);
        let nh = nh.clamp(1, 512);
        let remap = |v: &Vec<i32>, def: i32| -> Vec<i32> {
            let mut o = vec![def; nw * nh];
            for y in 0..nh.min(self.h) {
                for x in 0..nw.min(self.w) {
                    o[y * nw + x] = v[y * self.w + x];
                }
            }
            o
        };
        let g = remap(&self.ground, fill);
        let d = remap(&self.decor, -1);
        let a = remap(&self.above, -1);
        let mut wl = vec![0u8; nw * nh];
        for y in 0..nh.min(self.h) {
            for x in 0..nw.min(self.w) {
                wl[y * nw + x] = self.walls[y * self.w + x];
            }
        }
        let remap8 = |v: &Vec<u8>| -> Vec<u8> {
            if v.len() != self.w * self.h {
                return vec![];
            }
            let mut o = vec![0u8; nw * nh];
            for y in 0..nh.min(self.h) {
                for x in 0..nw.min(self.w) {
                    o[y * nw + x] = v[y * self.w + x];
                }
            }
            o
        };
        self.heights = remap8(&self.heights);
        self.marks = remap8(&self.marks);
        self.ground = g;
        self.decor = d;
        self.above = a;
        self.walls = wl;
        self.w = nw;
        self.h = nh;
        self.objects.retain(|o| o.x >= 0 && o.y >= 0 && (o.x as usize) < nw && (o.y as usize) < nh);
        self.spots.retain(|s| s.x >= 0 && s.y >= 0 && (s.x as usize) < nw && (s.y as usize) < nh);
    }
    pub fn spot(&self, name: &str) -> Option<&Spot> {
        let n = name.trim();
        self.spots.iter().find(|s| s.name == n).or_else(|| self.spots.iter().find(|s| s.name.eq_ignore_ascii_case(n)))
    }
    pub fn spot_at(&self, x: i32, y: i32) -> Option<usize> {
        self.spots.iter().rposition(|s| s.x == x && s.y == y)
    }
    pub fn object_at(&self, x: i32, y: i32) -> Option<usize> {
        self.objects.iter().rposition(|o| o.x == x && o.y == y)
    }
    pub fn add_object(&mut self, mut o: Object) -> usize {
        o.id = self.next_id;
        self.next_id += 1;
        self.objects.push(o);
        self.objects.len() - 1
    }
    /// Make sure layer vectors have the right length (old/hand-edited files).
    pub fn fix(&mut self) {
        let n = self.w * self.h;
        self.ground.resize(n, -1);
        self.decor.resize(n, -1);
        self.above.resize(n, -1);
        self.walls.resize(n, 0);
        if !self.heights.is_empty() {
            self.heights.resize(n, 0);
        }
        if !self.marks.is_empty() {
            self.marks.resize(n, 0);
        }
        let max = self.objects.iter().map(|o| o.id).max().unwrap_or(0);
        if self.next_id <= max {
            self.next_id = max + 1;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Ground,
    Decor,
    Above,
}

// ---------------------------------------------------------------------------
// Music
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Instrument {
    #[default]
    Square,
    Pulse,
    Thin,
    Triangle,
    Saw,
    Sine,
    Drums,
    // The orchestra (instruments.rs)
    MusicBox,
    Piano,
    Harp,
    Harpsichord,
    Strings,
    Plucked,
    Horns,
    Flute,
    Choir,
    Bells,
    Timpani,
}

impl Instrument {
    /// The beeps of the old consoles, and the drums.
    pub const RETRO: [Instrument; 7] = [
        Instrument::Square,
        Instrument::Pulse,
        Instrument::Thin,
        Instrument::Triangle,
        Instrument::Saw,
        Instrument::Sine,
        Instrument::Drums,
    ];
    pub const ORCHESTRA: [Instrument; 11] = [
        Instrument::MusicBox,
        Instrument::Piano,
        Instrument::Harp,
        Instrument::Harpsichord,
        Instrument::Strings,
        Instrument::Plucked,
        Instrument::Horns,
        Instrument::Flute,
        Instrument::Choir,
        Instrument::Bells,
        Instrument::Timpani,
    ];
    pub fn is_orchestra(self) -> bool {
        Self::ORCHESTRA.contains(&self)
    }
    pub fn label(self) -> &'static str {
        match self {
            Instrument::Square => "Square (classic lead)",
            Instrument::Pulse => "Pulse (bright)",
            Instrument::Thin => "Thin pulse (nasal)",
            Instrument::Triangle => "Triangle (soft bass)",
            Instrument::Saw => "Saw (buzzy)",
            Instrument::Sine => "Sine (flute)",
            Instrument::Drums => "Drums",
            Instrument::MusicBox => "Music box (magic)",
            Instrument::Piano => "Piano",
            Instrument::Harp => "Harp (dreamy)",
            Instrument::Harpsichord => "Harpsichord (spooky)",
            Instrument::Strings => "Strings (big, warm)",
            Instrument::Plucked => "Plucked strings (sneaky)",
            Instrument::Horns => "Horns (heroic)",
            Instrument::Flute => "Flute (gentle)",
            Instrument::Choir => "Choir (aah)",
            Instrument::Bells => "Church bells",
            Instrument::Timpani => "Kettledrums (mighty)",
        }
    }
}

pub const DRUM_NAMES: [&str; 12] = ["Kick", "Snare", "Hi-hat", "Open hat", "Clap", "Tom", "Big drum", "March snare", "Cymbal", "Sleigh bells", "Wood block", "Triangle"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub step: u32,
    pub len: u32,
    /// MIDI note number (60 = middle C). For drums: drum index.
    pub pitch: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Track {
    pub name: String,
    pub inst: Instrument,
    pub volume: f32,
    pub notes: Vec<Note>,
    pub muted: bool,
    /// Envelope (seconds). Advanced.
    pub attack: f32,
    pub release: f32,
    /// Where it sits: -1 = left, 0 = in the middle, 1 = right.
    #[serde(skip_serializing_if = "is_zero")]
    pub pan: f32,
}

fn is_zero(x: &f32) -> bool {
    *x == 0.0
}

impl Default for Track {
    fn default() -> Self {
        Track {
            name: "Track".into(),
            inst: Instrument::Square,
            volume: 0.7,
            notes: vec![],
            muted: false,
            attack: 0.005,
            release: 0.06,
            pan: 0.0,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Song {
    pub name: String,
    pub bpm: f32,
    /// Length in steps (16th notes). 16 steps = 1 bar.
    pub length: u32,
    /// Echo: 0 = none (like an old console), 1 = a great hall.
    #[serde(skip_serializing_if = "is_zero")]
    pub echo: f32,
    pub tracks: Vec<Track>,
    /// Recorded audio (imported WAV / MP3 / OGG). Plays together with the notes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<AudioClip>,
    pub audio_volume: f32,
}

/// A recorded sound: mono, 16-bit. Cheap to clone (the samples are shared).
#[derive(Clone, Default)]
pub struct AudioClip {
    pub rate: u32,
    pub samples: std::sync::Arc<Vec<i16>>,
}

impl AudioClip {
    pub fn seconds(&self) -> f32 {
        self.samples.len() as f32 / self.rate.max(1) as f32
    }
}

impl std::fmt::Debug for AudioClip {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "AudioClip({} Hz, {:.1} s)", self.rate, self.seconds())
    }
}

#[derive(Serialize, Deserialize)]
struct ClipSer {
    rate: u32,
    data: String,
}

impl Serialize for AudioClip {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut bytes = Vec::with_capacity(self.samples.len() * 2);
        for v in self.samples.iter() {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        ClipSer { rate: self.rate, data: b64_encode(&bytes) }.serialize(s)
    }
}
impl<'de> Deserialize<'de> for AudioClip {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let c = ClipSer::deserialize(d)?;
        let bytes = b64_decode(&c.data);
        let samples: Vec<i16> = bytes.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
        Ok(AudioClip { rate: c.rate.max(1), samples: std::sync::Arc::new(samples) })
    }
}

impl Default for Song {
    fn default() -> Self {
        Song {
            name: "New Song".into(),
            bpm: 120.0,
            length: 64,
            echo: 0.0,
            tracks: vec![
                Track { name: "Melody".into(), inst: Instrument::Square, volume: 0.6, ..Default::default() },
                Track { name: "Harmony".into(), inst: Instrument::Pulse, volume: 0.45, ..Default::default() },
                Track { name: "Bass".into(), inst: Instrument::Triangle, volume: 0.8, ..Default::default() },
                Track { name: "Drums".into(), inst: Instrument::Drums, volume: 0.6, ..Default::default() },
            ],
            audio: None,
            audio_volume: 0.8,
        }
    }
}

// ---------------------------------------------------------------------------
// Settings & project
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ItemStack {
    pub name: String,
    pub count: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub title: String,
    pub start_map: String,
    pub start_x: i32,
    pub start_y: i32,
    pub start_facing: Dir,
    pub player_sprite: String,
    pub movement: MoveStyle,
    pub player_speed: f32,
    pub screen_w: usize,
    pub screen_h: usize,
    pub show_names: bool,
    pub text_speed: f32,
    pub show_hearts: bool,
    pub max_hp: i32,
    pub start_items: Vec<ItemStack>,
    pub title_screen: bool,
    /// The place behind the title: "map" or "map: spot" ("" = where the game starts).
    pub title_place: String,
    /// The song of the title screen (empty = no music).
    pub title_music: String,
    pub dialog_bg: Color,
    pub dialog_fg: Color,
    pub dialog_border: Color,
    /// Sprite used as the icon of the exported game (empty = the player).
    pub icon_sprite: String,
    /// Scene that plays when a new game starts ("" = none).
    pub intro_scene: String,
    /// Screen opened by Esc / X ("" = the built-in menu).
    pub pause_screen: String,
    /// Screen always drawn over the game ("" = none).
    pub hud_screen: String,
    /// The player can jump (C key), like with a feather.
    pub can_jump: bool,
    /// Jumping needs this item ("" = always).
    pub jump_item: String,
    /// Hearts lost when falling into a hole (in half hearts).
    pub hole_damage: i32,
    /// The player can swing a sword (Z when nothing to talk to).
    pub can_attack: bool,
    /// The sword needs this item ("" = always).
    pub attack_item: String,
    /// New gear is put on right away when that place is still free.
    pub auto_wear: bool,
    /// How the player walks.
    pub walk: crate::anim::Walk,
    /// How hard the player hits without a weapon, and how many hits out of 100 miss without armor.
    pub attack: i32,
    pub defense: i32,
    /// Monsters give XP, and with enough of it the player gets to the next level.
    pub levels: bool,
    /// XP for level 2. Every level needs more: level 5 needs 5 times as much.
    pub xp_needed: i32,
    /// The player's health is a bar, not hearts.
    pub health_as_bar: bool,
    /// Numbers fly up when somebody is hit.
    pub hit_numbers: bool,
    /// The buttons on phones, when they were moved or renamed (empty = the usual ones).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub touch: Vec<TouchKey>,
}

/// A button on the screen of a phone.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TouchKey {
    /// "stick", "a", "b", "c", "v" or "f"
    pub key: String,
    pub label: String,
    /// Measured from the lower right corner, not from the lower left one.
    pub right: bool,
    /// Its middle and its size, in hundredths of the short side of the screen.
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub hidden: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            title: "My Game".into(),
            start_map: String::new(),
            start_x: 2,
            start_y: 2,
            start_facing: Dir::Down,
            player_sprite: "Hero".into(),
            movement: MoveStyle::Grid,
            player_speed: 5.0,
            screen_w: 10,
            screen_h: 9,
            show_names: true,
            text_speed: 45.0,
            show_hearts: false,
            max_hp: 6,
            start_items: vec![],
            title_screen: true,
            title_place: String::new(),
            title_music: String::new(),
            dialog_bg: rgba(248, 248, 240, 255),
            dialog_fg: rgba(32, 28, 40, 255),
            dialog_border: rgba(40, 36, 56, 255),
            icon_sprite: String::new(),
            intro_scene: String::new(),
            pause_screen: String::new(),
            hud_screen: String::new(),
            can_jump: false,
            jump_item: String::new(),
            hole_damage: 1,
            can_attack: false,
            attack_item: String::new(),
            auto_wear: true,
            walk: Default::default(),
            attack: 1,
            defense: 0,
            levels: false,
            xp_needed: 10,
            health_as_bar: false,
            hit_numbers: true,
            touch: vec![],
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Project {
    pub version: u32,
    pub settings: Settings,
    pub tiles: Vec<Tile>,
    pub sprites: Vec<Sprite>,
    pub maps: Vec<Map>,
    pub songs: Vec<Song>,
    /// Code that runs when the game starts: `start_game()`. Advanced.
    pub game_script: String,
    /// Code of the player's buttons and moves ("" = the ready-made code in actions.rs).
    pub player_script: String,
    /// Cutscenes (Story tab).
    pub scenes: Vec<crate::story::Scene>,
    /// Conversations with choices (Story tab).
    pub dialogs: Vec<crate::story::DialogTree>,
    /// Menus and HUDs (Screens tab).
    pub screens: Vec<crate::screens::Screen>,
    /// Event names made in the Events list (more are found automatically).
    pub events: Vec<String>,
    /// Only in old projects: see items::from_old_gear.
    #[serde(skip_serializing)]
    pub gear: Vec<crate::items::OldGear>,
    /// Everything the player can have (Items tab).
    pub items: Vec<crate::items::Item>,
}

impl Project {
    /// All buttons for phones: where they are, and whether this game shows them.
    pub fn touch_all(&self) -> Vec<TouchKey> {
        let k = |key: &str, label: &str, right: bool, x: f32, y: f32, size: f32| TouchKey { key: key.into(), label: label.into(), right, x, y, size, hidden: false };
        let mut all = vec![
            k("stick", "Walk", false, 24.0, 26.0, 36.0),
            k("a", "A", true, 14.0, 22.0, 20.0),
            k("b", "B", true, 35.0, 15.0, 16.0),
            k("c", "Jump", true, 31.0, 34.0, 15.0),
            k("v", "Item", true, 12.0, 44.0, 14.0),
            k("f", "F", true, 48.0, 29.0, 13.0),
        ];
        // Only the ones this game uses.
        let scripts = || {
            let own = [&self.game_script, &self.player_script];
            own.into_iter().chain(self.items.iter().map(|i| &i.script)).chain(self.maps.iter().flat_map(|m| std::iter::once(&m.script).chain(m.objects.iter().map(|o| &o.script))))
        };
        let uses = |w: &str| scripts().any(|s| s.contains(w));
        let tools = self.items.iter().any(|i| i.kind == crate::items::Kind::Tool || i.kind == crate::items::Kind::Food);
        for t in &mut all {
            t.hidden = match t.key.as_str() {
                "c" => !self.settings.can_jump && !uses("pressC") && !uses(".c"),
                "v" => !tools && !uses("pressV"),
                "f" => !uses("pressF"),
                _ => false,
            };
            if let Some(own) = self.settings.touch.iter().find(|o| o.key == t.key) {
                *t = own.clone();
            }
        }
        all
    }
    /// The buttons a phone shows.
    pub fn touch_keys(&self) -> Vec<TouchKey> {
        self.touch_all().into_iter().filter(|t| !t.hidden).collect()
    }
    pub fn load(path: &std::path::Path) -> Result<Project, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("Could not read file: {e}"))?;
        Project::from_json(&text)
    }
    pub fn from_json(text: &str) -> Result<Project, String> {
        let mut p: Project = serde_json::from_str(text).map_err(|e| format!("This file is not a valid project: {e}"))?;
        p.fix();
        Ok(p)
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
    pub fn save(&self, path: &std::path::Path) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        self.keep_old(path);
        // Write to a temp file first so a crash never leaves a broken project.
        let tmp = path.with_extension("rpgproj.tmp");
        std::fs::write(&tmp, self.to_json()).map_err(|e| format!("Could not save: {e}"))?;
        std::fs::rename(&tmp, path).map_err(|e| format!("Could not save: {e}"))
    }
    /// The first save of a project from an older version (its scripts were Lua): the old file
    /// stays next to it, so nothing can be lost.
    fn keep_old(&self, path: &std::path::Path) {
        #[derive(serde::Deserialize)]
        struct Head {
            #[serde(default)]
            version: u32,
        }
        let Ok(text) = std::fs::read_to_string(path) else { return };
        if serde_json::from_str::<Head>(&text).map_or(true, |h| h.version >= 4) {
            return;
        }
        let name = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        let copy = path.with_file_name(format!("{name} - before JavaScript.rpgproj"));
        if !copy.exists() {
            let _ = std::fs::copy(path, copy);
        }
    }
    pub fn fix(&mut self) {
        for m in &mut self.maps {
            m.fix();
        }
        for d in &mut self.dialogs {
            d.fix();
        }
        for s in &mut self.screens {
            s.fix();
        }
        for t in &mut self.tiles {
            if t.frames.is_empty() {
                t.frames.push(Img::new(TS, TS));
            }
        }
        if self.version < 2 {
            // Projects from before soft edges: the built-in ground tiles get them.
            for t in &mut self.tiles {
                if t.blend == 0 && !t.vary {
                    (t.blend, t.vary) = crate::blend::defaults(&t.name);
                }
            }
            self.version = 2;
        }
        if self.version < 3 {
            // Before, monsters and pots ignored their script. If one was left over from
            // something else, keep it as a note so it doesn't suddenly run.
            for o in self.maps.iter_mut().flat_map(|m| m.objects.iter_mut()) {
                if crate::actions::is_action(&o.behavior) && !o.script.trim().is_empty() {
                    o.script = o.script.lines().map(|l| format!("// {l}\n")).collect();
                }
            }
            self.version = 3;
        }
        crate::items::from_old_gear(self);
        if self.version < 4 {
            crate::upgrade::to_javascript(self);
            self.version = 4;
        }
        crate::items::collect(self);
        crate::cards::collect(self);
        for s in &mut self.sprites {
            if s.kind == SpriteKind::Character && s.frames.len() < 8 {
                let f = s.frames.first().cloned().unwrap_or_default();
                s.frames.resize(8, f);
            }
            if s.frames.is_empty() {
                s.frames.push(Img::new(TS, TS));
            }
        }
        if self.settings.screen_w < 6 {
            self.settings.screen_w = 10;
        }
        if self.settings.screen_h < 5 {
            self.settings.screen_h = 9;
        }
        if self.map_index(&self.settings.start_map).is_none() {
            if let Some(m) = self.maps.first() {
                self.settings.start_map = m.name.clone();
            }
        }
    }
    /// All places that can be behind the title, and where they are.
    pub fn places(&self) -> Vec<(String, (usize, i32, i32))> {
        let mut v = vec![];
        for (i, m) in self.maps.iter().enumerate() {
            v.push((m.name.clone(), (i, m.w as i32 / 2, m.h as i32 / 2)));
            v.extend(m.spots.iter().map(|s| (format!("{}: {}", m.name, s.name), (i, s.x, s.y))));
        }
        v
    }
    pub fn title_place(&self) -> Option<(usize, i32, i32)> {
        let want = &self.settings.title_place;
        (!want.is_empty()).then(|| self.places().into_iter().find(|p| p.0 == *want).map(|p| p.1)).flatten()
    }
    pub fn map_index(&self, name: &str) -> Option<usize> {
        self.maps.iter().position(|m| m.name == name)
    }
    pub fn sprite_index(&self, name: &str) -> Option<usize> {
        if name.is_empty() {
            return None;
        }
        self.sprites.iter().position(|s| s.name == name)
    }
    pub fn song_index(&self, name: &str) -> Option<usize> {
        if name.is_empty() {
            return None;
        }
        self.songs.iter().position(|s| s.name == name)
    }
    pub fn scene_index(&self, name: &str) -> Option<usize> {
        if name.is_empty() {
            return None;
        }
        self.scenes.iter().position(|s| s.name == name)
    }
    pub fn dialog_index(&self, name: &str) -> Option<usize> {
        if name.is_empty() {
            return None;
        }
        self.dialogs.iter().position(|s| s.name == name)
    }
    pub fn screen_index(&self, name: &str) -> Option<usize> {
        if name.is_empty() {
            return None;
        }
        self.screens.iter().position(|s| s.name == name)
    }
    pub fn tile_index(&self, name: &str) -> Option<usize> {
        self.tiles.iter().position(|t| t.name == name)
    }
    /// Remove a tile and fix every map that used tiles after it.
    pub fn delete_tile(&mut self, i: usize) {
        if i >= self.tiles.len() {
            return;
        }
        self.tiles.remove(i);
        let i = i as i32;
        for m in &mut self.maps {
            for layer in [&mut m.ground, &mut m.decor, &mut m.above] {
                for v in layer.iter_mut() {
                    if *v == i {
                        *v = -1;
                    } else if *v > i {
                        *v -= 1;
                    }
                }
            }
        }
    }
    /// Move tile `from` to position `to`, keeping maps correct.
    pub fn move_tile(&mut self, from: usize, to: usize) {
        if from >= self.tiles.len() || to >= self.tiles.len() || from == to {
            return;
        }
        let t = self.tiles.remove(from);
        self.tiles.insert(to, t);
        let (f, t) = (from as i32, to as i32);
        for m in &mut self.maps {
            for layer in [&mut m.ground, &mut m.decor, &mut m.above] {
                for v in layer.iter_mut() {
                    if *v == f {
                        *v = t;
                    } else if f < t && *v > f && *v <= t {
                        *v -= 1;
                    } else if f > t && *v >= t && *v < f {
                        *v += 1;
                    }
                }
            }
        }
    }
    pub fn rename_sprite(&mut self, old: &str, new: &str) {
        for m in &mut self.maps {
            for o in &mut m.objects {
                if o.sprite == old {
                    o.sprite = new.into();
                }
            }
        }
        for g in &mut self.items {
            if g.look == old {
                g.look = new.into();
            }
            // an item shows the sprite with its own name
            if g.pic == old || g.pic.is_empty() && g.name == old {
                g.pic = new.into();
            }
        }
        if self.settings.player_sprite == old {
            self.settings.player_sprite = new.into();
        }
        if self.settings.icon_sprite == old {
            self.settings.icon_sprite = new.into();
        }
        for sc in &mut self.screens {
            for e in &mut sc.elems {
                if e.sprite == old {
                    e.sprite = new.into();
                }
            }
        }
        for s in &mut self.scenes {
            for st in &mut s.steps {
                if st.kind == crate::story::StepKind::Sprite && st.name == old {
                    st.name = new.into();
                }
            }
        }
    }
    pub fn rename_map(&mut self, old: &str, new: &str) {
        if self.settings.start_map == old {
            self.settings.start_map = new.into();
        }
        if let Some(rest) = self.settings.title_place.strip_prefix(old).filter(|r| r.is_empty() || r.starts_with(": ")) {
            self.settings.title_place = format!("{new}{rest}");
        }
        for s in &mut self.scenes {
            if s.map == old {
                s.map = new.into();
            }
        }
        for m in &mut self.maps {
            if m.hole_to == old {
                m.hole_to = new.into();
            }
            for o in &mut m.objects {
                if let Some(v) = o.params.get_mut("map") {
                    if v == old {
                        *v = new.into();
                    }
                }
            }
        }
    }
    pub fn rename_song(&mut self, old: &str, new: &str) {
        if self.settings.title_music == old {
            self.settings.title_music = new.into();
        }
        for m in &mut self.maps {
            if m.music == old {
                m.music = new.into();
            }
        }
        for s in &mut self.scenes {
            for st in &mut s.steps {
                if st.kind == crate::story::StepKind::Music && st.name == old {
                    st.name = new.into();
                }
            }
        }
    }
    /// Rename an object everywhere scenes refer to it (same map only).
    pub fn rename_object(&mut self, map: usize, old: &str, new: &str) {
        let Some(mname) = self.maps.get(map).map(|m| m.name.clone()) else { return };
        for s in &mut self.scenes {
            if s.map == mname {
                for st in &mut s.steps {
                    if st.who == old {
                        st.who = new.into();
                    }
                }
            }
        }
    }
    pub fn rename_scene(&mut self, old: &str, new: &str) {
        if self.settings.intro_scene == old {
            self.settings.intro_scene = new.into();
        }
        for m in &mut self.maps {
            for o in &mut m.objects {
                if let Some(v) = o.params.get_mut("scene") {
                    if v == old {
                        *v = new.into();
                    }
                }
            }
        }
        self.rename_in_acts(crate::story::ActKind::Scene, old, new);
    }
    pub fn rename_dialog(&mut self, old: &str, new: &str) {
        for m in &mut self.maps {
            for o in &mut m.objects {
                if let Some(v) = o.params.get_mut("dialog") {
                    if v == old {
                        *v = new.into();
                    }
                }
            }
        }
        for s in &mut self.scenes {
            for st in &mut s.steps {
                if st.kind == crate::story::StepKind::Dialog && st.name == old {
                    st.name = new.into();
                }
            }
        }
    }
    pub fn rename_screen(&mut self, old: &str, new: &str) {
        for v in [&mut self.settings.pause_screen, &mut self.settings.hud_screen] {
            if v == old {
                *v = new.into();
            }
        }
        for m in &mut self.maps {
            for o in &mut m.objects {
                if let Some(v) = o.params.get_mut("screen") {
                    if v == old {
                        *v = new.into();
                    }
                }
            }
        }
        self.rename_in_acts(crate::story::ActKind::Screen, old, new);
    }
    fn rename_in_acts(&mut self, kind: crate::story::ActKind, old: &str, new: &str) {
        let fix = |acts: &mut Vec<crate::story::Act>| {
            for a in acts.iter_mut() {
                if a.kind == kind && a.name == old {
                    a.name = new.into();
                }
            }
        };
        for d in &mut self.dialogs {
            for n in &mut d.nodes {
                fix(&mut n.acts);
                for c in &mut n.choices {
                    fix(&mut c.acts);
                }
            }
        }
        for sc in &mut self.screens {
            for e in &mut sc.elems {
                fix(&mut e.acts);
            }
        }
    }
    pub fn unique_name(existing: impl Iterator<Item = String>, base: &str) -> String {
        let names: Vec<String> = existing.collect();
        if !names.iter().any(|n| n == base) {
            return base.to_string();
        }
        for i in 2.. {
            let n = format!("{base} {i}");
            if !names.iter().any(|x| *x == n) {
                return n;
            }
        }
        unreachable!()
    }
    /// Is this cell blocked by the map itself (tiles / walls)?
    pub fn cell_solid(&self, map: &Map, x: i32, y: i32) -> bool {
        if !map.inside(x, y) {
            return true;
        }
        let i = map.idx(x, y);
        match map.walls[i] {
            1 => return true,
            2 => return false,
            _ => {}
        }
        for v in [map.ground[i], map.decor[i]] {
            if v >= 0 {
                if let Some(t) = self.tiles.get(v as usize) {
                    if t.solid {
                        return true;
                    }
                }
            }
        }
        false
    }
}

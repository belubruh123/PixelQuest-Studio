//! Easy animation: how things move by themselves, how people walk and how weapons swing.
//! You pick a style from a short list; nobody has to draw extra pictures for it.

use crate::project::Dir;
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

/// A picture moved, stretched and leaned around the middle of its feet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub dx: f32,
    pub dy: f32,
    pub sx: f32,
    pub sy: f32,
    /// How far the top leans to the side (0.2 = a bit to the right).
    pub lean: f32,
    /// 0..1: how much it shines white.
    pub shine: f32,
}

impl Pose {
    pub const STILL: Pose = Pose { dx: 0.0, dy: 0.0, sx: 1.0, sy: 1.0, lean: 0.0, shine: 0.0 };
    pub fn and(self, o: Pose) -> Pose {
        Pose { dx: self.dx + o.dx, dy: self.dy + o.dy, sx: self.sx * o.sx, sy: self.sy * o.sy, lean: self.lean + o.lean, shine: self.shine.max(o.shine) }
    }
    /// Where a point of the picture goes. (u, v) counts from the middle of the bottom edge.
    pub fn map(&self, u: f32, v: f32) -> (f32, f32) {
        (u * self.sx - v * self.lean + self.dx, v * self.sy + self.dy)
    }
}

/// The three speeds of everything here.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Pace {
    Slow,
    #[default]
    Normal,
    Fast,
}

impl Pace {
    pub const ALL: [Pace; 3] = [Pace::Slow, Pace::Normal, Pace::Fast];
    pub fn name(self) -> &'static str {
        match self {
            Pace::Slow => "Slow",
            Pace::Normal => "Normal",
            Pace::Fast => "Fast",
        }
    }
    pub fn speed(self) -> f32 {
        match self {
            Pace::Slow => 0.55,
            Pace::Normal => 1.0,
            Pace::Fast => 1.7,
        }
    }
    pub fn is_normal(&self) -> bool {
        *self == Pace::Normal
    }
}

fn find<T: Copy>(all: &[T], name: fn(T) -> &'static str, s: &str) -> Option<T> {
    all.iter().copied().find(|x| name(*x).eq_ignore_ascii_case(s.trim()))
}

/// What something does all the time, over and over.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Loop {
    #[default]
    Still,
    Float,
    Bounce,
    Spin,
    Sway,
    Pulse,
    Jelly,
    Shake,
    Twinkle,
}

impl Loop {
    pub const ALL: [Loop; 9] = [Loop::Still, Loop::Float, Loop::Bounce, Loop::Spin, Loop::Sway, Loop::Pulse, Loop::Jelly, Loop::Shake, Loop::Twinkle];
    pub fn name(self) -> &'static str {
        match self {
            Loop::Still => "Still",
            Loop::Float => "Float",
            Loop::Bounce => "Bounce",
            Loop::Spin => "Spin",
            Loop::Sway => "Sway",
            Loop::Pulse => "Pulse",
            Loop::Jelly => "Jelly",
            Loop::Shake => "Shake",
            Loop::Twinkle => "Twinkle",
        }
    }
    pub fn parse(s: &str) -> Option<Loop> {
        if s.trim().is_empty() || s.trim().eq_ignore_ascii_case("stop") {
            return Some(Loop::Still);
        }
        find(&Self::ALL, Self::name, s)
    }
    pub fn is_still(&self) -> bool {
        *self == Loop::Still
    }
    /// How it looks after t seconds.
    pub fn pose(self, t: f32) -> Pose {
        let p = Pose::STILL;
        match self {
            Loop::Still => p,
            Loop::Float => Pose { dy: -3.0 - 2.0 * (t * 3.0).sin(), ..p },
            Loop::Bounce => {
                let k = (t * 4.5).sin().abs();
                let flat = (1.0 - k).powi(3);
                Pose { dy: -7.0 * k, sx: 1.0 + 0.2 * flat, sy: 1.0 - 0.22 * flat, ..p }
            }
            Loop::Spin => {
                let c = (t * 4.0).cos();
                Pose { sx: if c.abs() < 0.12 { 0.12 * if c < 0.0 { -1.0 } else { 1.0 } } else { c }, dy: -1.0, ..p }
            }
            Loop::Sway => Pose { lean: 0.2 * (t * 2.6).sin(), ..p },
            Loop::Pulse => {
                let k = 1.0 + 0.13 * (t * 4.0).sin();
                Pose { sx: k, sy: k, ..p }
            }
            Loop::Jelly => {
                let k = (t * 5.5).sin();
                Pose { sx: 1.0 - 0.12 * k, sy: 1.0 + 0.14 * k, ..p }
            }
            Loop::Shake => {
                // a short rattle, then a rest
                let on = t.rem_euclid(1.5) < 0.45;
                Pose { dx: if on { 1.4 * (t * 45.0).sin() } else { 0.0 }, dy: if on { -0.6 } else { 0.0 }, ..p }
            }
            Loop::Twinkle => Pose { shine: (t * 3.2).sin().max(0.0).powi(6) * 0.75, ..p },
        }
    }
    /// Is it in the air (so it needs a shadow)?
    pub fn flies(self) -> bool {
        matches!(self, Loop::Float | Loop::Bounce)
    }
}

/// How somebody walks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Walk {
    #[default]
    Steps,
    Bouncy,
    Waddle,
    Hop,
    Glide,
}

impl Walk {
    pub const ALL: [Walk; 5] = [Walk::Steps, Walk::Bouncy, Walk::Waddle, Walk::Hop, Walk::Glide];
    pub fn name(self) -> &'static str {
        match self {
            Walk::Steps => "Steps",
            Walk::Bouncy => "Bouncy",
            Walk::Waddle => "Waddle",
            Walk::Hop => "Hop",
            Walk::Glide => "Glide",
        }
    }
    pub fn parse(s: &str) -> Option<Walk> {
        find(&Self::ALL, Self::name, s)
    }
    pub fn is_steps(&self) -> bool {
        *self == Walk::Steps
    }
    /// After walking for t seconds: which of the two step pictures, and how it is moved.
    pub fn step(self, t: f32) -> (usize, Pose) {
        let p = Pose::STILL;
        let n = (t * 7.0) as usize % 2;
        let k = (t * 7.0 * PI).sin().abs();
        match self {
            Walk::Steps => (n, p),
            Walk::Bouncy => (n, Pose { dy: -3.0 * k, sy: 1.0 + 0.06 * k, ..p }),
            Walk::Waddle => (n, Pose { lean: 0.22 * (t * 3.5 * PI).sin(), dy: -k, ..p }),
            Walk::Hop => {
                let k = (t * 3.2 * PI).sin().abs();
                let flat = (1.0 - k).powi(3);
                ((k > 0.35) as usize, Pose { dy: -8.0 * k, sx: 1.0 + 0.16 * flat, sy: 1.0 - 0.2 * flat, ..p })
            }
            Walk::Glide => (0, Pose { dy: -2.0 + (t * 5.0).sin(), ..p }),
        }
    }
}

/// How a weapon is used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Swing {
    #[default]
    Slash,
    Stab,
    Chop,
    Spin,
    Throw,
}

impl Swing {
    pub const ALL: [Swing; 5] = [Swing::Slash, Swing::Stab, Swing::Chop, Swing::Spin, Swing::Throw];
    pub fn name(self) -> &'static str {
        match self {
            Swing::Slash => "Slash",
            Swing::Stab => "Stab",
            Swing::Chop => "Chop",
            Swing::Spin => "Spin",
            Swing::Throw => "Throw",
        }
    }
    pub fn about(self) -> &'static str {
        match self {
            Swing::Slash => "From side to side, like a sword",
            Swing::Stab => "Straight ahead, like a spear: reaches further",
            Swing::Chop => "From above, like an axe or a hammer",
            Swing::Spin => "Once around: hits everything next to the player",
            Swing::Throw => "It flies away and hits the first thing in its way",
        }
    }
    pub fn parse(s: &str) -> Option<Swing> {
        find(&Self::ALL, Self::name, s)
    }
    pub fn seconds(self, pace: Pace) -> f32 {
        let s = match self {
            Swing::Slash | Swing::Stab => 0.24,
            Swing::Chop => 0.3,
            Swing::Spin => 0.36,
            Swing::Throw => 0.16,
        };
        // a slow weapon is heavy, not asleep
        s / match pace {
            Pace::Slow => 0.65,
            Pace::Normal => 1.0,
            Pace::Fast => 1.5,
        }
    }
    /// Where the weapon points (degrees, 0 = right, 90 = down) and how far the hand reaches, k = 0..1.
    pub fn at(self, dir: Dir, k: f32) -> (f32, f32) {
        let base: f32 = match dir {
            Dir::Right => 0.0,
            Dir::Down => 90.0,
            Dir::Left => 180.0,
            Dir::Up => 270.0,
        };
        let side = if dir == Dir::Left { -1.0 } else { 1.0 };
        match self {
            Swing::Slash => (base - 80.0 + 160.0 * k, 5.0),
            Swing::Stab => (base, 1.0 + 11.0 * (PI * k).sin()),
            Swing::Chop => {
                // up slowly, down fast
                let e = if k < 0.4 { 0.0 } else { ((k - 0.4) / 0.35).min(1.0) };
                (base + side * (-115.0 - 15.0 * (k / 0.4).min(1.0) + 130.0 * e * e), 5.0)
            }
            Swing::Spin => (base - 45.0 * side + 360.0 * k * side, 6.0),
            Swing::Throw => (base - side * 100.0 * (1.0 - k), 4.0),
        }
    }
    /// The part of the move that hits.
    pub fn hits(self, k: f32) -> bool {
        match self {
            Swing::Chop => (0.5..0.95).contains(&k),
            Swing::Throw => false,
            _ => (0.1..0.92).contains(&k),
        }
    }
}

// ---------------------------------------------------------------------------
// The sky: weather and light
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Weather {
    #[default]
    Clear,
    Snow,
    Blizzard,
    Rain,
    Leaves,
    Sparkles,
    Fireworks,
}

impl Weather {
    pub const ALL: [Weather; 7] = [Weather::Clear, Weather::Snow, Weather::Blizzard, Weather::Rain, Weather::Leaves, Weather::Sparkles, Weather::Fireworks];
    pub fn name(self) -> &'static str {
        match self {
            Weather::Clear => "Clear",
            Weather::Snow => "Snow",
            Weather::Blizzard => "Blizzard",
            Weather::Rain => "Rain",
            Weather::Leaves => "Leaves",
            Weather::Sparkles => "Sparkles",
            Weather::Fireworks => "Fireworks",
        }
    }
    pub fn parse(s: &str) -> Option<Weather> {
        find(&Self::ALL, Self::name, s)
    }
    pub fn is_clear(&self) -> bool {
        *self == Weather::Clear
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Light {
    #[default]
    Day,
    Evening,
    Night,
    Dark,
}

impl Light {
    pub const ALL: [Light; 4] = [Light::Day, Light::Evening, Light::Night, Light::Dark];
    pub fn name(self) -> &'static str {
        match self {
            Light::Day => "Day",
            Light::Evening => "Evening",
            Light::Night => "Night",
            Light::Dark => "Dark",
        }
    }
    pub fn parse(s: &str) -> Option<Light> {
        find(&Self::ALL, Self::name, s)
    }
    pub fn is_day(&self) -> bool {
        *self == Light::Day
    }
    /// What is left of red, green and blue away from the lamps (of 256).
    fn shade(self) -> [u32; 3] {
        match self {
            Light::Day => [256, 256, 256],
            Light::Evening => [184, 180, 228],
            Light::Night => [104, 124, 206],
            Light::Dark => [38, 40, 64],
        }
    }
}

/// Make the picture dark and let the lamps shine. lamps: (x, y, radius) on the screen.
pub fn draw_light(fb: &mut crate::gfx::Frame, light: Light, lamps: &[(i32, i32, i32)], time: f32) {
    if light == Light::Day {
        return;
    }
    let (w, h) = (fb.w as i32, fb.h as i32);
    let mut lit = vec![0u8; (w * h) as usize];
    for (n, (cx, cy, r)) in lamps.iter().enumerate() {
        // lamps breathe a little
        let r = *r as f32 + (time * 2.3 + n as f32 * 1.7).sin() * 1.2;
        let ri = r.ceil() as i32;
        for y in (cy - ri).max(0)..(cy + ri + 1).min(h) {
            for x in (cx - ri).max(0)..(cx + ri + 1).min(w) {
                let (dx, dy) = ((x - cx) as f32, (y - cy) as f32);
                // rings of light with a rough edge, like the rest of the pixel art
                let d = (dx * dx + dy * dy).sqrt() / r + if (x + y) % 2 == 0 { 0.03 } else { -0.03 };
                let v = if d < 0.45 { 4 } else if d < 0.65 { 3 } else if d < 0.83 { 2 } else if d < 1.0 { 1 } else { 0 };
                let o = &mut lit[(y * w + x) as usize];
                *o = (*o).max(v);
            }
        }
    }
    let s = light.shade();
    // five steps from dark to lamp light (a little yellow)
    let lamp = [256u32, 246, 214];
    let steps: Vec<[u32; 3]> = (0..5u32).map(|k| std::array::from_fn(|c| (s[c] * (4 - k) + lamp[c].max(s[c]) * k) / 4)).collect();
    for (p, v) in fb.px.iter_mut().zip(&lit) {
        let m = &steps[*v as usize];
        let c = *p;
        *p = (((c >> 24) * m[0] >> 8) << 24) | ((((c >> 16) & 255) * m[1] >> 8) << 16) | ((((c >> 8) & 255) * m[2] >> 8) << 8) | (c & 255);
    }
}

/// Snow, rain, leaves... over the picture. (cx, cy): where the camera is, so it stays with the world.
pub fn draw_weather(fb: &mut crate::gfx::Frame, weather: Weather, time: f32, cx: i32, cy: i32) {
    let (w, h) = (fb.w as i32, fb.h as i32);
    let rnd = |i: i32, k: i32| -> f32 {
        let mut x = (i.wrapping_mul(374_761_393)).wrapping_add(k.wrapping_mul(668_265_263)) as u32;
        x = (x ^ (x >> 13)).wrapping_mul(1_274_126_177);
        ((x ^ (x >> 16)) % 10_000) as f32 / 10_000.0
    };
    if weather == Weather::Fireworks {
        for k in 0..5 {
            // five rockets, one after the other, again and again
            let t = time * 0.5 + k as f32 * 0.43;
            let (n, f) = (t.floor() as i32 * 5 + k, t.fract());
            let (x, top) = (w as f32 * (0.12 + 0.76 * rnd(n, 11)), h as f32 * (0.12 + 0.3 * rnd(n, 12)));
            let color = [0xff6868ffu32, 0xffd860ff, 0x78e088ff, 0x70b8ffff, 0xf890e0ff, 0xfff4d0ff][(rnd(n, 13) * 6.0) as usize % 6];
            if f < 0.3 {
                let u = 1.0 - (1.0 - f / 0.3).powi(2);
                let y = h as f32 + (top - h as f32) * u;
                for q in 0..5 {
                    fb.put(x as i32 + (q == 3) as i32, y as i32 + q, if q == 0 { 0xffffffff } else { 0xffd89000 | (200 - q as u32 * 36) });
                }
                continue;
            }
            let b = (f - 0.3) / 0.7;
            if b < 0.06 {
                fb.fill_rect(x as i32 - 2, top as i32 - 2, 5, 5, 0xffffffff);
            }
            let far = (12.0 + 14.0 * rnd(n, 14)) * (1.0 - (1.0 - b).powi(3));
            for q in 0..22 {
                // they go out one after the other
                if b > 0.45 + 0.5 * rnd(n * 31 + q, 15) {
                    continue;
                }
                let (a, r) = (q as f32 * 0.571, if q % 2 == 0 { far } else { far * 0.6 });
                let (px, py) = ((x + a.cos() * r) as i32, (top + a.sin() * r * 0.9 + b * b * 16.0) as i32);
                fb.put(px, py, if b < 0.25 || q % 5 == 0 { 0xffffffff } else { color });
                fb.put(px, py - 1, (color & 0xffffff00) | 0x60);
            }
        }
        return;
    }
    // (how many per 100 x 100 dots, down, sideways)
    let (many, down, side) = match weather {
        Weather::Clear | Weather::Fireworks => return,
        Weather::Snow => (11.0, 22.0, -6.0),
        Weather::Blizzard => (34.0, 70.0, -120.0),
        Weather::Rain => (16.0, 260.0, -60.0),
        Weather::Leaves => (2.6, 16.0, -22.0),
        Weather::Sparkles => (6.0, -7.0, 3.0),
    };
    let n = (w * h) as f32 / 10_000.0 * many;
    for i in 0..n as i32 {
        let near = 0.6 + 0.8 * rnd(i, 3); // near ones are faster
        let sway = (time * (0.8 + rnd(i, 4)) + rnd(i, 5) * 6.3).sin() * if weather == Weather::Rain { 0.0 } else { 5.0 };
        let x = (rnd(i, 1) * 4096.0 + time * side * near + sway - cx as f32).rem_euclid(w as f32 + 8.0) as i32 - 4;
        let y = (rnd(i, 2) * 4096.0 + time * down * near - cy as f32).rem_euclid(h as f32 + 8.0) as i32 - 4;
        match weather {
            Weather::Snow | Weather::Blizzard => {
                if near > 1.05 {
                    fb.fill_rect(x, y, 2, 2, 0xffffffe8);
                } else {
                    fb.put(x, y, 0xe8f4ffc8);
                }
                if weather == Weather::Blizzard {
                    fb.put(x + 2, y - 1, 0xffffff80);
                    fb.put(x + 3, y - 1, 0xffffff50);
                }
            }
            Weather::Rain => {
                for k in 0..4 {
                    fb.put(x - k / 3, y + k, 0xa8c8f080);
                }
            }
            Weather::Leaves => {
                let c = [0xd87830ffu32, 0xc84828ff, 0xe8b040ff][i as usize % 3];
                let flat = (time * 5.0 + i as f32).sin() > 0.0;
                fb.fill_rect(x, y, if flat { 3 } else { 2 }, if flat { 2 } else { 3 }, c);
                fb.put(x + 1, y + 1, 0x80381cff);
            }
            Weather::Sparkles => {
                let k = (time * 2.4 + rnd(i, 6) * 6.3).sin();
                if k > 0.2 {
                    fb.put(x, y, 0xfff8c8ff);
                    if k > 0.75 {
                        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                            fb.put(x + dx, y + dy, 0xfff0a0b0);
                        }
                    }
                }
            }
            Weather::Clear | Weather::Fireworks => {}
        }
    }
    if weather == Weather::Blizzard {
        fb.overlay(0xe8f0ffff, 0.12);
    }
}

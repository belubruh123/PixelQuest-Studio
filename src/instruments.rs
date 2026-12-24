//! The orchestra of the music maker: music box, piano, harp, strings, horns, choir ... and the hall
//! they play in. Everything is worked out while it plays (sums of overtones), so a song stays as
//! small as its notes. The beeps of the old consoles are in audio.rs.

use crate::project::Instrument;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::rc::Rc;
use std::sync::OnceLock;

/// Dots in one turn of a wave.
const SIZE: usize = 2048;

fn sine() -> &'static [f32] {
    static S: OnceLock<Vec<f32>> = OnceLock::new();
    S.get_or_init(|| (0..=SIZE).map(|i| (i as f32 / SIZE as f32 * TAU).sin()).collect())
}

#[inline]
fn read(t: &[f32], ph: f32) -> f32 {
    let x = ph * SIZE as f32;
    let i = (x as usize).min(SIZE - 1);
    t[i] + (t[i + 1] - t[i]) * (x - i as f32)
}

type Wave = Rc<[f32]>;

/// One turn of a wave made of overtones. `spread` moves them against each other (softer peaks).
fn wave(f: f32, most: usize, spread: bool, level: impl Fn(usize) -> f32) -> Wave {
    let s = sine();
    let top = ((14000.0 / f) as usize).clamp(1, most);
    let mut v = vec![0.0f32; SIZE + 1];
    for k in 1..=top {
        let a = level(k);
        if a.abs() < 1e-4 {
            continue;
        }
        let off = if spread { (k * k * 397) % SIZE } else { 0 };
        for (i, x) in v[..SIZE].iter_mut().enumerate() {
            *x += a * s[(i * k + off) & (SIZE - 1)];
        }
    }
    v[SIZE] = v[0];
    v.into()
}

/// The waves that were needed so far: they are made when a note is played for the first time.
#[derive(Default)]
pub struct Waves(HashMap<(u8, u8), Vec<Wave>>);

impl Waves {
    fn get(&mut self, inst: Instrument, pitch: u8, f: f32) -> Vec<Wave> {
        self.0.entry((inst as u8, pitch)).or_insert_with(|| make(inst, f)).clone()
    }
}

fn make(inst: Instrument, f: f32) -> Vec<Wave> {
    // Plucked and struck strings: low, middle and high overtones, which die away at their own speed.
    let three = |most: usize, a: usize, b: usize, level: &dyn Fn(f32) -> f32| {
        vec![
            wave(f, a, false, |k| level(k as f32)),
            wave(f, b, false, |k| if k > a { level(k as f32) } else { 0.0 }),
            wave(f, most, false, |k| if k > b { level(k as f32) } else { 0.0 }),
        ]
    };
    match inst {
        Instrument::Strings => vec![wave(f, 32, true, |k| {
            let q = k as f32 * f;
            // the wooden body: warm around 300 to 700, a little shine at 2500
            let body = 0.75 + 0.5 * (-((q - 480.0) / 260.0).powi(2)).exp() + 0.3 * (-((q - 2500.0) / 700.0).powi(2)).exp();
            // deep strings growl: the overtones are what a small speaker can play
            let growl = 1.2 - 0.35 * ((150.0 - f) / 90.0).clamp(0.0, 1.0);
            body / (k as f32).powf(growl)
        })],
        Instrument::Horns => vec![
            wave(f, 18, true, |k| (-(k as f32 - 1.0) * 0.62).exp() / (k as f32).powf(0.35)),
            wave(f, 24, true, |k| (-(k as f32 - 1.0) * 0.31).exp() / (k as f32).powf(0.35)),
        ],
        Instrument::Choir => vec![wave(f, 40, true, |k| {
            // "aah": the mouth makes some overtones louder
            let q = k as f32 * f;
            let bump = |at: f32, wide: f32| (-((q - at) / wide).powi(2)).exp();
            bump(650.0, 280.0) + 0.6 * bump(1100.0, 260.0) + 0.25 * bump(2700.0, 500.0) + if k == 1 { 0.45 } else { 0.05 }
        })],
        Instrument::Flute => vec![wave(f, 5, false, |k| [1.0, 0.34, 0.16, 0.05, 0.03][k - 1])],
        Instrument::Plucked => three(8, 1, 3, &|k| 1.0 / k.powf(1.4)),
        Instrument::Harp => three(12, 1, 3, &|k| 1.0 / k.powf(1.65)),
        Instrument::Piano => three(18, 2, 5, &|k| (k * PI / 7.6).sin().abs() * 1.9 / k.powf(1.25)),
        Instrument::Harpsichord => three(26, 3, 8, &|k| (0.25 + (k * PI * 0.13).sin().abs()) / k.powf(0.95) * if k as i32 % 2 == 0 { 1.25 } else { 1.0 }),
        _ => vec![],
    }
}

/// How loud, how long the note rings on after its end, how much of it the hall gets.
struct Feel {
    gain: f32,
    release: f32,
    hall: f32,
}

fn feel(i: Instrument) -> Feel {
    let (gain, release, hall) = match i {
        Instrument::MusicBox => (0.30, 0.0, 0.85),
        Instrument::Bells => (0.24, 0.0, 1.0),
        Instrument::Piano => (0.26, 0.18, 0.4),
        Instrument::Harp => (0.34, 0.7, 0.6),
        Instrument::Harpsichord => (0.23, 0.1, 0.45),
        Instrument::Plucked => (0.36, 0.0, 0.45),
        Instrument::Strings => (0.17, 0.32, 0.55),
        Instrument::Horns => (0.125, 0.16, 0.6),
        Instrument::Flute => (0.23, 0.12, 0.6),
        Instrument::Choir => (0.10, 0.45, 0.95),
        Instrument::Timpani => (0.36, 0.0, 0.5),
        _ => (0.2, 0.05, 0.3),
    };
    Feel { gain, release, hall }
}

/// The overtones of bells and music boxes don't fit together evenly: (how high, how loud, how fast it fades).
const MUSIC_BOX: [(f32, f32, f32); 5] = [(1.0, 1.0, 2.3), (2.0, 0.25, 3.5), (3.98, 0.3, 7.0), (6.2, 0.12, 14.0), (9.1, 0.05, 25.0)];
const BELLS: [(f32, f32, f32); 7] = [(0.5, 0.3, 0.7), (1.0, 0.8, 0.8), (1.19, 0.35, 1.2), (1.5, 0.5, 1.3), (2.0, 0.55, 1.6), (2.74, 0.3, 2.6), (3.76, 0.18, 4.0)];

/// One note of an instrument of the orchestra.
pub struct Player {
    inst: Instrument,
    waves: Vec<Wave>,
    freq: f32,
    ph: [f32; 7],
    /// Loudness of each overtone (or group), and what it is multiplied with each time.
    amp: [f32; 7],
    fade: [f32; 7],
    left: f32,
    right: f32,
    /// How much goes to the hall.
    pub hall: f32,
    age: f32,
    gate: f32,
    attack: f32,
    release: f32,
    vib: f32,
    /// Another song begins: be gone in this many seconds.
    cut: Option<(f32, f32)>,
    air: f32,
    pub done: bool,
}

pub struct NoteOn {
    pub inst: Instrument,
    pub pitch: u8,
    pub volume: f32,
    pub gate: f32,
    pub attack: f32,
    pub release: f32,
    /// -1 = left, 0 = in the middle, 1 = right
    pub pan: f32,
    /// 0 = dry, 1 = a great hall
    pub echo: f32,
}

/// Left and right loudness; in the middle both are 1.
pub fn sides(pan: f32) -> (f32, f32) {
    let a = (pan.clamp(-1.0, 1.0) + 1.0) * PI / 4.0;
    (a.cos() * std::f32::consts::SQRT_2, a.sin() * std::f32::consts::SQRT_2)
}

impl Player {
    pub fn new(n: &NoteOn, waves: &mut Waves, sr: f32, luck: f32) -> Player {
        let f = 440.0 * 2f32.powf((n.pitch as f32 - 69.0) / 12.0);
        let feel = feel(n.inst);
        let mut p = Player {
            inst: n.inst,
            waves: waves.get(n.inst, n.pitch, f),
            freq: f / sr,
            ph: [0.0; 7],
            amp: [0.0; 7],
            fade: [1.0; 7],
            left: 0.0,
            right: 0.0,
            // deep notes make a hall muddy
            hall: n.echo * feel.hall * ((n.pitch as f32 - 28.0) / 32.0).clamp(0.15, 1.0),
            age: 0.0,
            gate: n.gate,
            attack: n.attack,
            release: n.release.max(feel.release),
            vib: luck.fract().abs(),
            cut: None,
            air: 0.0,
            done: false,
        };
        let (l, r) = sides(n.pan);
        // nobody plays every note exactly as loud as the last one
        let vol = n.volume * feel.gain * (0.95 + 0.1 * luck.fract().abs());
        (p.left, p.right) = (l * vol, r * vol);
        let parts = |p: &mut Player, list: &[(f32, f32, f32)], quick: f32| {
            for (i, (high, loud, fade)) in list.iter().enumerate() {
                if high * f < sr * 0.45 {
                    p.amp[i] = *loud;
                    p.fade[i] = (-fade * quick / sr).exp();
                }
            }
        };
        let high = (f / 262.0).max(0.2);
        match n.inst {
            Instrument::MusicBox => parts(&mut p, &MUSIC_BOX, 1.0),
            Instrument::Bells => parts(&mut p, &BELLS, 1.0),
            Instrument::Plucked => parts(&mut p, &[(1.0, 1.0, 8.0), (1.0, 1.0, 13.0), (1.0, 1.0, 24.0)], high.powf(0.35)),
            Instrument::Harp => parts(&mut p, &[(1.0, 1.0, 1.5), (1.0, 1.0, 3.4), (1.0, 1.0, 8.0)], high.powf(0.55)),
            Instrument::Piano => parts(&mut p, &[(1.0, 1.0, 1.1), (1.0, 1.0, 2.4), (1.0, 1.0, 6.5)], high.powf(0.6)),
            Instrument::Harpsichord => parts(&mut p, &[(1.0, 1.0, 2.6), (1.0, 1.0, 4.4), (1.0, 1.0, 9.0)], high.powf(0.5)),
            Instrument::Timpani => parts(&mut p, &[(1.0, 0.85, 3.6), (1.0, 0.5, 6.0), (1.0, 1.1, 38.0)], 1.0),
            Instrument::Strings => {
                p.attack = p.attack.max((0.3 * n.gate).min(0.13));
                p.ph = [0.0, 0.37, 0.71, 0.0, 0.0, 0.0, 0.0];
            }
            Instrument::Horns => {
                p.attack = p.attack.max(0.022);
                p.ph = [0.0, 0.43, 0.0, 0.0, 0.0, 0.0, 0.0];
            }
            Instrument::Choir => {
                p.attack = p.attack.max((0.4 * n.gate).min(0.2));
                p.ph = [0.0, 0.29, 0.66, 0.0, 0.0, 0.0, 0.0];
            }
            Instrument::Flute => p.attack = p.attack.max(0.035),
            _ => p.done = true,
        }
        p
    }

    /// Another song begins: fade out quickly.
    pub fn cut(&mut self, secs: f32) {
        if self.cut.is_none() {
            self.cut = Some((secs, secs));
        }
    }

    #[inline]
    fn turn(&mut self, i: usize, by: f32) -> f32 {
        let p = self.ph[i];
        let next = p + self.freq * by;
        self.ph[i] = next - next.floor();
        p
    }

    /// The next bit of sound: left and right.
    pub fn sample(&mut self, dt: f32, noise: f32) -> (f32, f32) {
        let t = self.age;
        self.age += dt;
        // Struck things ring until they are silent (or until the note ends, for keys); blown and bowed ones hold.
        let mut env = if self.release > 0.0 && t > self.gate {
            let r = 1.0 - (t - self.gate) / self.release;
            if r <= 0.0 {
                self.done = true;
                return (0.0, 0.0);
            }
            r * r.sqrt()
        } else {
            1.0
        };
        if t < self.attack {
            let a = t / self.attack;
            env *= a * a.sqrt();
        }
        if let Some((left, all)) = &mut self.cut {
            *left -= dt;
            env *= (*left / *all).max(0.0);
            if *left <= 0.0 {
                self.done = true;
            }
        }
        let s = sine();
        match self.inst {
            Instrument::MusicBox | Instrument::Bells => {
                let list: &[(f32, f32, f32)] = if self.inst == Instrument::MusicBox { &MUSIC_BOX } else { &BELLS };
                let (mut l, mut r) = (0.0, 0.0);
                for (i, (high, ..)) in list.iter().enumerate() {
                    if self.amp[i] > 1e-4 {
                        let ph = self.turn(i, *high);
                        let x = read(s, ph) * self.amp[i];
                        self.amp[i] *= self.fade[i];
                        // the overtones come from slightly different places
                        let side = [0.0, 0.25, -0.3, 0.3, -0.2, 0.2, -0.25][i];
                        l += x * (1.0 - side);
                        r += x * (1.0 + side);
                    }
                }
                if self.amp.iter().all(|a| *a < 2e-3) {
                    self.done = true;
                }
                (l * env * self.left, r * env * self.right)
            }
            Instrument::Plucked | Instrument::Harp | Instrument::Piano | Instrument::Harpsichord => {
                let ph = self.turn(0, 1.0);
                let (mut x, mut y) = (0.0, 0.0);
                // A piano has more than one string for each key.
                let second = (self.inst == Instrument::Piano).then(|| self.turn(1, 1.0007));
                for i in 0..3 {
                    if self.amp[i] > 1e-4 {
                        let a = read(&self.waves[i], ph) * self.amp[i];
                        x += a;
                        y += second.map(|p| read(&self.waves[i], p) * self.amp[i]).unwrap_or(a);
                        self.amp[i] *= self.fade[i];
                    }
                }
                if self.amp[0] < 2e-3 {
                    self.done = true;
                }
                // the little knock of the hammer or the finger
                if t < 0.02 {
                    let knock = noise * (1.0 - t / 0.02) * if self.inst == Instrument::Piano { 0.10 } else { 0.05 };
                    x += knock;
                    y += knock;
                }
                let (a, b) = if second.is_some() { (x * 0.65 + y * 0.35, x * 0.35 + y * 0.65) } else { (x, y) };
                (a * env * self.left, b * env * self.right)
            }
            Instrument::Strings | Instrument::Choir => {
                // Many players, a little out of tune, from the left to the right.
                let strings = self.inst == Instrument::Strings;
                let (rate, deep, tune) = if strings { (5.3, 0.0022, 0.0042) } else { (4.7, 0.0032, 0.0052) };
                self.vib += rate * dt;
                self.vib -= self.vib.floor();
                let v = read(s, self.vib) * deep * (t * 2.0).min(1.0);
                let (a, b, c) = (self.turn(0, 1.0 - tune + v), self.turn(1, 1.0 - v * 0.6), self.turn(2, 1.0 + tune + v * 0.8));
                let w = &self.waves[0];
                let (a, b, c) = (read(w, a), read(w, b), read(w, c));
                // long notes swell a little
                let e = env * (0.86 + 0.14 * (t * 1.6).min(1.0)) * 0.72;
                ((a + b * 0.7 + c * 0.25) * e * self.left, (c + b * 0.7 + a * 0.25) * e * self.right)
            }
            Instrument::Horns => {
                // The overtones open up with the blow.
                let open = (t / 0.05).min(1.0) * (0.45 + 0.55 / (1.0 + t * 3.5));
                self.vib += 4.6 * dt;
                self.vib -= self.vib.floor();
                let v = read(s, self.vib) * 0.0014 * (t - 0.25).clamp(0.0, 1.0);
                let (a, b) = (self.turn(0, 1.0016 + v), self.turn(1, 0.9984 + v));
                let x = read(&self.waves[0], a) * (1.0 - open) + read(&self.waves[1], a) * open;
                let y = read(&self.waves[0], b) * (1.0 - open) + read(&self.waves[1], b) * open;
                ((x + y * 0.6) * env * self.left, (y + x * 0.6) * env * self.right)
            }
            Instrument::Flute => {
                self.vib += 5.2 * dt;
                self.vib -= self.vib.floor();
                let v = read(s, self.vib);
                let bend = v * 0.0028 * ((t - 0.12) * 3.0).clamp(0.0, 1.0);
                let ph = self.turn(0, 1.0 + bend);
                // the breath
                self.air += (noise - self.air) * 0.25;
                let air = self.air * (0.07 + 0.25 * (-t * 28.0).exp());
                let x = (read(&self.waves[0], ph) * (1.0 + 0.05 * v) + air) * env;
                (x * self.left, x * self.right)
            }
            Instrument::Timpani => {
                let bend = 1.0 + 0.5 * (-t * 32.0).exp();
                let (a, b) = (self.turn(0, bend), self.turn(1, 1.5 * bend));
                self.air += (noise - self.air) * 0.22;
                let x = read(s, a) * self.amp[0] + read(s, b) * self.amp[1] + self.air * self.amp[2] * 2.0;
                for i in 0..3 {
                    self.amp[i] *= self.fade[i];
                }
                if self.amp[0] < 2e-3 {
                    self.done = true;
                }
                let x = (x * 1.3) / (1.0 + (x * 1.3).abs() * 0.35) * env;
                (x * self.left, x * self.right)
            }
            _ => (0.0, 0.0),
        }
    }
}

// ---------------------------------------------------------------------------
// The hall
// ---------------------------------------------------------------------------

struct Line {
    buf: Vec<f32>,
    at: usize,
}

impl Line {
    fn new(n: usize) -> Line {
        Line { buf: vec![0.0; n], at: 0 }
    }
    #[inline]
    fn get(&self) -> f32 {
        self.buf[self.at]
    }
    #[inline]
    fn put(&mut self, x: f32) {
        self.buf[self.at] = x;
        self.at += 1;
        if self.at == self.buf.len() {
            self.at = 0;
        }
    }
    /// Smears a sound without changing its colour.
    #[inline]
    fn smear(&mut self, x: f32) -> f32 {
        let old = self.get();
        let y = old - x * 0.6;
        self.put(x + y * 0.6);
        y
    }
}

/// Eight walls that throw the sound to each other, a little darker each time.
pub struct Hall {
    smear: [[Line; 3]; 2],
    walls: [Line; 8],
    keep: [f32; 8],
    dark: [f32; 8],
    /// Seconds until it is silent for sure.
    pub rings: f32,
}

const WALLS: [usize; 8] = [1427, 1637, 1871, 2053, 2389, 2689, 3083, 3511];
const RING_SECS: f32 = 2.4;

impl Hall {
    pub fn new(sr: f32) -> Hall {
        let line = |n: usize| Line::new((n as f32 * sr / 44100.0) as usize + 1);
        Hall {
            smear: [[line(225), line(556), line(341)], [line(241), line(579), line(313)]],
            walls: WALLS.map(line),
            keep: WALLS.map(|n| 10f32.powf(-3.0 * n as f32 / 44100.0 / RING_SECS)),
            dark: [0.0; 8],
            rings: 0.0,
        }
    }

    pub fn run(&mut self, l: f32, r: f32, dt: f32) -> (f32, f32) {
        if l.abs() + r.abs() > 1e-5 {
            self.rings = RING_SECS * 1.3;
        } else if self.rings <= 0.0 {
            return (0.0, 0.0);
        }
        self.rings -= dt;
        let (mut a, mut b) = (l, r);
        for i in 0..3 {
            a = self.smear[0][i].smear(a);
            b = self.smear[1][i].smear(b);
        }
        let mut x = [0.0f32; 8];
        for i in 0..8 {
            let v = self.walls[i].get() * self.keep[i];
            // 1e-18: never so quiet that the processor gets slow
            self.dark[i] += (v - self.dark[i]) * 0.42 + 1e-18;
            x[i] = self.dark[i];
        }
        let out = ((x[0] - x[2] + x[4] - x[6]) * 0.85, (x[1] - x[3] + x[5] - x[7]) * 0.85);
        // everybody to everybody (Hadamard)
        for step in [1, 2, 4] {
            for i in 0..8 {
                if i & step == 0 {
                    let (p, q) = (x[i], x[i + step]);
                    (x[i], x[i + step]) = (p + q, p - q);
                }
            }
        }
        for i in 0..8 {
            self.walls[i].put(x[i] * 0.353_553_4 + if i % 2 == 0 { a } else { b } * 0.5);
        }
        out
    }
}

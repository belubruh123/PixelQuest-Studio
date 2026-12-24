//! Tiny chiptune synthesizer + step sequencer. (The instruments of the orchestra are in instruments.rs.)
//! Runs on its own thread and talks to the system's own audio (no extra libraries):
//! winmm on Windows, AudioToolbox on macOS.

use crate::instruments::{sides, Hall, NoteOn, Player, Waves};
use crate::project::{Instrument, Song, DRUM_NAMES};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;

pub const SAMPLE_RATE: u32 = 44100;
const BUF_SAMPLES: usize = 1024;
const NUM_BUFS: usize = 4;
/// So many notes of the orchestra ring at the same time.
const MAX_PLAYERS: usize = 56;
pub const NO_STEP: u32 = u32::MAX;

pub enum AudioCmd {
    PlaySong { song: Song, looping: bool, from: u32 },
    UpdateSong(Song),
    StopSong,
    Sfx(String),
    Note { inst: Instrument, pitch: u8, volume: f32 },
    Volume(f32),
}

pub struct Audio {
    /// On a website there is no second thread: the page asks for the sound with `fill`.
    #[cfg(target_os = "emscripten")]
    synth: std::cell::RefCell<Synth>,
    #[cfg_attr(target_os = "emscripten", allow(dead_code))]
    tx: Sender<AudioCmd>,
    step: Arc<AtomicU32>,
    pub available: bool,
    playing_name: std::cell::RefCell<String>,
    /// Where each song was left, and when: a visit to a house doesn't begin the song of the village again.
    left: std::cell::RefCell<std::collections::HashMap<String, (u32, std::time::Instant)>>,
}

/// So long after it was left, a song goes on where it was. Later it begins again.
const GOES_ON: Duration = Duration::from_secs(75);

impl Audio {
    pub fn new() -> Audio {
        let (tx, rx) = channel();
        let step = Arc::new(AtomicU32::new(NO_STEP));
        let step2 = step.clone();
        let available = cfg!(any(windows, target_os = "macos", target_os = "emscripten"));
        #[cfg(target_os = "emscripten")]
        drop((rx, step2));
        #[cfg(not(target_os = "emscripten"))]
        let _ = std::thread::Builder::new()
            .name("audio".into())
            .spawn(move || audio_thread(rx, step2));
        Audio {
            #[cfg(target_os = "emscripten")]
            synth: std::cell::RefCell::new(Synth::new()),
            tx,
            step,
            available,
            playing_name: Default::default(),
            left: Default::default(),
        }
    }
    #[cfg(not(target_os = "emscripten"))]
    pub fn send(&self, c: AudioCmd) {
        let _ = self.tx.send(c);
    }
    #[cfg(target_os = "emscripten")]
    pub fn send(&self, c: AudioCmd) {
        self.synth.borrow_mut().handle(c);
    }
    /// The next bit of sound, 44100 numbers per second for each ear: first all for the left one, then the right one.
    #[cfg(target_os = "emscripten")]
    pub fn fill(&self, out: &mut [f32]) {
        let mut s = self.synth.borrow_mut();
        let (left, right) = out.split_at_mut(out.len() / 2);
        for (l, r) in left.iter_mut().zip(right) {
            (*l, *r) = s.sample(&self.step);
        }
    }
    pub fn play_song(&self, song: &Song, looping: bool) {
        *self.playing_name.borrow_mut() = song.name.clone();
        self.send(AudioCmd::PlaySong { song: song.clone(), looping, from: 0 });
    }
    pub fn play_song_from(&self, song: &Song, looping: bool, from: u32) {
        *self.playing_name.borrow_mut() = song.name.clone();
        self.send(AudioCmd::PlaySong { song: song.clone(), looping, from });
    }
    /// Play a song only if it's not already the one playing.
    pub fn ensure_song(&self, song: Option<&Song>) {
        match song {
            Some(s) => {
                let now = self.playing_name.borrow().clone();
                if now != s.name || self.current_step().is_none() {
                    if let (false, Some(step)) = (now.is_empty(), self.current_step()) {
                        self.left.borrow_mut().insert(now, (step, std::time::Instant::now()));
                    }
                    let from = self.left.borrow().get(&s.name).filter(|(_, at)| at.elapsed() < GOES_ON).map(|(step, _)| *step);
                    self.play_song_from(s, true, from.unwrap_or(0));
                }
            }
            None => self.stop_song(),
        }
    }
    pub fn update_song(&self, song: &Song) {
        self.send(AudioCmd::UpdateSong(song.clone()));
    }
    pub fn stop_song(&self) {
        self.playing_name.borrow_mut().clear();
        self.left.borrow_mut().clear();
        self.send(AudioCmd::StopSong);
    }
    pub fn sfx(&self, name: &str) {
        self.send(AudioCmd::Sfx(name.to_string()));
    }
    pub fn note(&self, inst: Instrument, pitch: u8) {
        self.send(AudioCmd::Note { inst, pitch, volume: 0.7 });
    }
    pub fn current_step(&self) -> Option<u32> {
        let s = self.step.load(Ordering::Relaxed);
        if s == NO_STEP {
            None
        } else {
            Some(s)
        }
    }
}

pub const SFX_NAMES: [&str; 21] = [
    "blip", "select", "coin", "item", "chest", "door", "heal", "hurt", "bump", "jump", "secret", "talk", "error", "warp", "fall", "swing", "hit", "defeat",
    "break", "shoot", "land",
];

// ---------------------------------------------------------------------------
// Synth
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum Wave {
    Square(f32),
    Triangle,
    Saw,
    Sine,
    Noise,
}

fn inst_wave(i: Instrument) -> Wave {
    match i {
        Instrument::Square => Wave::Square(0.5),
        Instrument::Pulse => Wave::Square(0.25),
        Instrument::Thin => Wave::Square(0.125),
        Instrument::Triangle => Wave::Triangle,
        Instrument::Saw => Wave::Saw,
        Instrument::Sine => Wave::Sine,
        Instrument::Drums => Wave::Noise,
        _ => Wave::Sine, // the orchestra is in instruments.rs
    }
}

fn wave_gain(w: Wave) -> f32 {
    match w {
        Wave::Square(_) => 0.16,
        Wave::Triangle => 0.32,
        Wave::Saw => 0.14,
        Wave::Sine => 0.3,
        Wave::Noise => 0.2,
    }
}

fn midi_freq(p: u8) -> f32 {
    440.0 * 2f32.powf((p as f32 - 69.0) / 12.0)
}

struct Voice {
    wave: Wave,
    freq: f32,
    phase: f32,
    vol: f32,
    age: f32,
    gate: f32,
    attack: f32,
    release: f32,
    drum: Option<u8>,
    done: bool,
    hp_prev: f32,
    left: f32,
    right: f32,
    hall: f32,
}

struct Seg {
    wave: Wave,
    f0: f32,
    f1: f32,
    dur: f32,
    vol: f32,
}

struct SfxVoice {
    segs: Vec<Seg>,
    idx: usize,
    t: f32,
    phase: f32,
}

struct SongState {
    song: Song,
    step: u32,
    to_next: f64,
    looping: bool,
    finished: bool,
    /// Position in the song's recorded audio, in clip samples.
    audio_pos: f64,
}

impl SongState {
    fn audio_playing(&self) -> bool {
        self.song.audio.as_ref().map(|c| self.audio_pos < c.samples.len() as f64).unwrap_or(false)
    }
}

struct Synth {
    sr: f32,
    song: Option<SongState>,
    voices: Vec<Voice>,
    players: Vec<Player>,
    waves: Waves,
    hall: Hall,
    sfx: Vec<SfxVoice>,
    rng: u32,
    master: f32,
}

impl Synth {
    fn new() -> Synth {
        Synth { sr: SAMPLE_RATE as f32, song: None, voices: vec![], players: vec![], waves: Waves::default(), hall: Hall::new(SAMPLE_RATE as f32), sfx: vec![], rng: 0x1234567, master: 0.9 }
    }

    fn noise(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    fn handle(&mut self, cmd: AudioCmd) {
        match cmd {
            AudioCmd::PlaySong { song, looping, from } => {
                self.hush(0.35);
                let from = if from >= song.length.max(1) { 0 } else { from };
                let step_secs = 60.0 / song.bpm.clamp(30.0, 300.0) as f64 / 4.0;
                let audio_pos = song.audio.as_ref().map(|c| from as f64 * step_secs * c.rate as f64).unwrap_or(0.0);
                self.song = Some(SongState { song, step: from, to_next: 0.0, looping, finished: false, audio_pos });
            }
            AudioCmd::UpdateSong(s) => {
                if let Some(st) = &mut self.song {
                    st.song = s;
                }
            }
            AudioCmd::StopSong => {
                self.song = None;
                self.hush(0.6);
            }
            AudioCmd::Sfx(name) => {
                if let Some(s) = sfx_def(&name) {
                    if self.sfx.len() > 6 {
                        self.sfx.remove(0);
                    }
                    self.sfx.push(SfxVoice { segs: s, idx: 0, t: 0.0, phase: 0.0 });
                }
            }
            AudioCmd::Note { inst, pitch, volume } => {
                let echo = self.song.as_ref().map(|s| s.song.echo).unwrap_or(0.0);
                self.start_voice(NoteOn { inst, pitch, volume, gate: 0.3, attack: 0.005, release: 0.08, pan: 0.0, echo });
            }
            AudioCmd::Volume(v) => self.master = v.clamp(0.0, 1.0),
        }
    }

    /// What still plays ends soon.
    fn hush(&mut self, secs: f32) {
        for v in &mut self.voices {
            v.gate = v.gate.min(v.age);
            v.release = v.release.min(secs);
        }
        self.players.iter_mut().for_each(|p| p.cut(secs));
    }

    fn start_voice(&mut self, n: NoteOn) {
        if n.inst.is_orchestra() {
            if self.players.len() >= MAX_PLAYERS {
                self.players.remove(0);
            }
            let luck = self.noise();
            let p = Player::new(&n, &mut self.waves, self.sr, luck);
            self.players.push(p);
            return;
        }
        let NoteOn { inst, pitch, volume, gate, attack, release, pan, echo } = n;
        if self.voices.len() > 48 {
            self.voices.remove(0);
        }
        let (left, right) = sides(pan);
        let wave = inst_wave(inst);
        let drum = if inst == Instrument::Drums { Some(pitch.min(DRUM_NAMES.len() as u8 - 1)) } else { None };
        self.voices.push(Voice {
            wave,
            freq: midi_freq(pitch),
            phase: 0.0,
            vol: volume * wave_gain(wave),
            age: 0.0,
            gate,
            attack: attack.max(0.001),
            release: release.max(0.005),
            drum,
            done: false,
            hp_prev: 0.0,
            left,
            right,
            // a kick with an echo is only mud
            hall: echo * if drum == Some(0) { 0.08 } else { 0.35 },
        });
    }

    fn advance_song(&mut self, step_out: &AtomicU32) {
        let Some(st) = &mut self.song else { return };
        if st.finished {
            return;
        }
        let bpm = st.song.bpm.clamp(30.0, 300.0) as f64;
        let samples_per_step = self.sr as f64 * 60.0 / bpm / 4.0;
        st.to_next -= 1.0;
        if st.to_next > 0.0 {
            return;
        }
        st.to_next += samples_per_step;
        let len = st.song.length.max(1);
        // A song ends when both its notes and its recorded audio are done.
        if st.step >= len && !st.audio_playing() {
            if st.looping {
                st.step = 0;
                st.audio_pos = 0.0;
            } else {
                st.finished = true;
                step_out.store(NO_STEP, Ordering::Relaxed);
                return;
            }
        }
        let step = st.step;
        step_out.store(step, Ordering::Relaxed);
        let step_secs = (samples_per_step / self.sr as f64) as f32;
        let mut to_start = Vec::new();
        for t in &st.song.tracks {
            if t.muted {
                continue;
            }
            for n in &t.notes {
                if n.step == step {
                    let gate = if t.inst == Instrument::Drums { 0.05 } else { (n.len.max(1) as f32 * step_secs) * 0.92 };
                    to_start.push(NoteOn { inst: t.inst, pitch: n.pitch, volume: t.volume, gate, attack: t.attack, release: t.release, pan: t.pan, echo: st.song.echo });
                }
            }
        }
        st.step += 1;
        for n in to_start {
            self.start_voice(n);
        }
    }

    /// The next bit of sound: for the left and the right ear.
    fn sample(&mut self, step_out: &AtomicU32) -> (f32, f32) {
        self.advance_song(step_out);
        let dt = 1.0 / self.sr;
        let mut out = 0.0f32;
        // Recorded audio
        if let Some(st) = &mut self.song {
            if !st.finished {
                if let Some(c) = &st.song.audio {
                    let i = st.audio_pos as usize;
                    if i + 1 < c.samples.len() {
                        let k = (st.audio_pos - i as f64) as f32;
                        let s = c.samples[i] as f32 * (1.0 - k) + c.samples[i + 1] as f32 * k;
                        out += s / 32768.0 * st.song.audio_volume.clamp(0.0, 1.5);
                    }
                    st.audio_pos += c.rate as f64 / self.sr as f64;
                }
            }
        }
        let (mut left, mut right, mut hall_l, mut hall_r) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        // The orchestra
        let air = if self.players.is_empty() { 0.0 } else { self.noise() };
        for p in &mut self.players {
            let (l, r) = p.sample(dt, air);
            left += l;
            right += r;
            hall_l += l * p.hall;
            hall_r += r * p.hall;
        }
        self.players.retain(|p| !p.done);
        // Music voices
        for i in 0..self.voices.len() {
            let n = if self.voices[i].wave == Wave::Noise { self.noise() } else { 0.0 };
            let v = &mut self.voices[i];
            if v.done {
                continue;
            }
            let s = if let Some(d) = v.drum {
                drum_sample(v, d, n, dt)
            } else {
                let env = if v.age < v.attack {
                    v.age / v.attack
                } else if v.age < v.gate {
                    // gentle decay to 70% for a plucky chip sound
                    0.7 + 0.3 * (-(v.age - v.attack) * 4.0).exp()
                } else {
                    let r = 1.0 - (v.age - v.gate) / v.release;
                    if r <= 0.0 {
                        v.done = true;
                        0.0
                    } else {
                        r * 0.7
                    }
                };
                v.phase = (v.phase + v.freq * dt).fract();
                osc(v.wave, v.phase, n) * env * v.vol
            };
            v.age += dt;
            left += s * v.left;
            right += s * v.right;
            hall_l += s * v.left * v.hall;
            hall_r += s * v.right * v.hall;
        }
        self.voices.retain(|v| !v.done);
        let (l, r) = self.hall.run(hall_l, hall_r, dt);
        left += l;
        right += r;
        // Sound effects
        for i in 0..self.sfx.len() {
            let n = self.noise();
            let sv = &mut self.sfx[i];
            if sv.idx >= sv.segs.len() {
                continue;
            }
            let seg = &sv.segs[sv.idx];
            let k = (sv.t / seg.dur).min(1.0);
            let f = seg.f0 + (seg.f1 - seg.f0) * k;
            sv.phase = (sv.phase + f * dt).fract();
            let env = if k > 0.8 { (1.0 - k) / 0.2 } else { 1.0 };
            out += osc(seg.wave, sv.phase, n) * seg.vol * env * 0.5;
            sv.t += dt;
            if sv.t >= seg.dur {
                sv.t = 0.0;
                sv.idx += 1;
            }
        }
        self.sfx.retain(|s| s.idx < s.segs.len());
        let soft = |x: f32| {
            let x = (x * self.master).clamp(-1.5, 1.5);
            x - x * x * x / 6.75
        };
        (soft(out + left), soft(out + right))
    }

    fn idle(&self) -> bool {
        self.song.as_ref().map(|s| s.finished).unwrap_or(true) && self.voices.is_empty() && self.players.is_empty() && self.hall.rings <= 0.0 && self.sfx.is_empty()
    }
}

/// A song as sound, without playing it: left, right, left, right ... (44100 of each per second).
pub fn render(song: &Song, secs: f32) -> Vec<f32> {
    let (mut s, step) = (Synth::new(), AtomicU32::new(NO_STEP));
    s.handle(AudioCmd::PlaySong { song: song.clone(), looping: false, from: 0 });
    let mut out = Vec::with_capacity((secs * SAMPLE_RATE as f32) as usize * 2);
    for _ in 0..(secs * SAMPLE_RATE as f32) as usize {
        let (l, r) = s.sample(&step);
        out.extend([l, r]);
    }
    out
}

fn osc(w: Wave, phase: f32, noise: f32) -> f32 {
    match w {
        Wave::Square(d) => {
            if phase < d {
                1.0
            } else {
                -1.0
            }
        }
        Wave::Triangle => 4.0 * (phase - 0.5).abs() - 1.0,
        Wave::Saw => 2.0 * phase - 1.0,
        Wave::Sine => (phase * std::f32::consts::TAU).sin(),
        Wave::Noise => noise,
    }
}

fn drum_sample(v: &mut Voice, d: u8, n: f32, dt: f32) -> f32 {
    let t = v.age;
    let s = match d {
        // Kick: sine with falling pitch
        0 => {
            let f = 45.0 + 110.0 * (-t * 30.0).exp();
            v.phase = (v.phase + f * dt).fract();
            let env = (-t * 12.0).exp();
            if t > 0.35 {
                v.done = true;
            }
            (v.phase * std::f32::consts::TAU).sin() * env * 3.2
        }
        // Snare: noise + body
        1 => {
            v.phase = (v.phase + 185.0 * dt).fract();
            let body = (4.0 * (v.phase - 0.5).abs() - 1.0) * (-t * 30.0).exp();
            if t > 0.25 {
                v.done = true;
            }
            n * (-t * 16.0).exp() * 1.4 + body * 0.8
        }
        // Hi-hat (closed / open): high-passed noise
        2 | 3 => {
            let hp = n - v.hp_prev;
            v.hp_prev = n;
            let decay = if d == 2 { 60.0 } else { 9.0 };
            if t > if d == 2 { 0.08 } else { 0.4 } {
                v.done = true;
            }
            hp * (-t * decay).exp() * 0.7
        }
        // Clap: bursts of noise
        4 => {
            let burst = if t < 0.03 { ((t * 100.0) as i32 % 2) as f32 } else { 1.0 };
            if t > 0.25 {
                v.done = true;
            }
            n * burst * (-(t - 0.02).max(0.0) * 18.0).exp() * 1.2
        }
        // Big drum: you feel it in your belly
        6 => {
            let f = 34.0 + 62.0 * (-t * 9.0).exp();
            v.phase = (v.phase + f * dt).fract();
            v.hp_prev += (n - v.hp_prev) * 0.05;
            if t > 1.6 {
                v.done = true;
            }
            (v.phase * std::f32::consts::TAU).sin() * (-t * 3.6).exp() * 2.3 + v.hp_prev * (-t * 9.0).exp() * 7.0
        }
        // March snare: rattles longer than the other one
        7 => {
            let hp = n - v.hp_prev;
            v.hp_prev += (n - v.hp_prev) * 0.35;
            v.phase = (v.phase + 188.0 * dt).fract();
            if t > 0.28 {
                v.done = true;
            }
            hp * (-t * 17.0).exp() * 1.9 + (v.phase * std::f32::consts::TAU).sin() * (-t * 30.0).exp() * 0.9
        }
        // Cymbal
        8 => {
            let hp = n - v.hp_prev;
            v.hp_prev = n;
            if t > 2.4 {
                v.done = true;
            }
            hp * ((-t * 1.9).exp() * 0.95 + (-t * 14.0).exp() * 0.5)
        }
        // Sleigh bells: many little bells, shaken
        9 => {
            if t > 0.3 {
                v.done = true;
            }
            let shake = 1.0 + 0.8 * (t * 239.0).sin();
            let mut s = 0.0;
            for (i, f) in [5230.0f32, 6110.0, 6890.0, 7740.0, 8630.0, 9410.0].iter().enumerate() {
                s += (t * f * std::f32::consts::TAU + i as f32 * 2.0).sin() * (-t * (17.0 + i as f32)).exp();
            }
            s * shake * 0.5
        }
        // Wood block: tock!
        10 => {
            v.phase = (v.phase + 880.0 * dt).fract();
            if t > 0.12 {
                v.done = true;
            }
            let a = v.phase * std::f32::consts::TAU;
            (a.sin() + 0.5 * (a * 2.76).sin()) * (-t * 48.0).exp() * 1.5
        }
        // Triangle: ting
        11 => {
            if t > 1.3 {
                v.done = true;
            }
            let a = t * std::f32::consts::TAU;
            ((a * 4180.0).sin() + 0.6 * (a * 6730.0).sin() + 0.35 * (a * 9120.0).sin()) * (-t * 3.6).exp() * 0.55
        }
        // Tom
        _ => {
            let f = 85.0 + 70.0 * (-t * 14.0).exp();
            v.phase = (v.phase + f * dt).fract();
            if t > 0.4 {
                v.done = true;
            }
            (v.phase * std::f32::consts::TAU).sin() * (-t * 9.0).exp() * 2.2
        }
    };
    s * v.vol
}

fn seg(wave: Wave, f0: f32, f1: f32, dur: f32, vol: f32) -> Seg {
    Seg { wave, f0, f1, dur, vol }
}

fn sfx_def(name: &str) -> Option<Vec<Seg>> {
    use Wave::*;
    let sq = Square(0.5);
    let pu = Square(0.25);
    Some(match name {
        "blip" => vec![seg(pu, 1320.0, 1320.0, 0.035, 0.25)],
        "talk" => vec![seg(pu, 900.0, 900.0, 0.018, 0.12)],
        "select" => vec![seg(sq, 660.0, 660.0, 0.04, 0.25), seg(sq, 990.0, 990.0, 0.06, 0.25)],
        "coin" => vec![seg(sq, 988.0, 988.0, 0.07, 0.3), seg(sq, 1319.0, 1319.0, 0.28, 0.3)],
        "item" => vec![
            seg(pu, 784.0, 784.0, 0.09, 0.3),
            seg(pu, 988.0, 988.0, 0.09, 0.3),
            seg(pu, 1175.0, 1175.0, 0.09, 0.3),
            seg(pu, 1568.0, 1568.0, 0.35, 0.3),
        ],
        "chest" => vec![
            seg(sq, 523.0, 523.0, 0.06, 0.25),
            seg(sq, 659.0, 659.0, 0.06, 0.25),
            seg(sq, 784.0, 784.0, 0.06, 0.25),
            seg(sq, 1047.0, 1047.0, 0.2, 0.25),
        ],
        "door" => vec![seg(Triangle, 220.0, 90.0, 0.12, 0.6), seg(Noise, 0.0, 0.0, 0.05, 0.15)],
        "heal" => vec![
            seg(Sine, 523.0, 523.0, 0.07, 0.4),
            seg(Sine, 659.0, 659.0, 0.07, 0.4),
            seg(Sine, 784.0, 784.0, 0.07, 0.4),
            seg(Sine, 1047.0, 1047.0, 0.07, 0.4),
            seg(Sine, 1319.0, 1319.0, 0.25, 0.4),
        ],
        "hurt" => vec![seg(sq, 300.0, 90.0, 0.18, 0.35), seg(Noise, 0.0, 0.0, 0.06, 0.2)],
        "land" => vec![seg(Triangle, 420.0, 180.0, 0.05, 0.35)],
        "bump" => vec![seg(Triangle, 120.0, 80.0, 0.07, 0.6)],
        "jump" => vec![seg(pu, 300.0, 750.0, 0.12, 0.25)],
        "secret" => vec![
            seg(pu, 659.0, 659.0, 0.1, 0.25),
            seg(pu, 622.0, 622.0, 0.1, 0.25),
            seg(pu, 784.0, 784.0, 0.1, 0.25),
            seg(pu, 1047.0, 1047.0, 0.1, 0.25),
            seg(pu, 1319.0, 1319.0, 0.3, 0.25),
        ],
        "error" => vec![seg(sq, 196.0, 196.0, 0.08, 0.3), seg(sq, 147.0, 147.0, 0.16, 0.3)],
        "warp" => vec![seg(Sine, 300.0, 1400.0, 0.4, 0.4)],
        "fall" => vec![seg(Sine, 1000.0, 140.0, 0.6, 0.35)],
        "swing" => vec![seg(Noise, 0.0, 0.0, 0.07, 0.22), seg(pu, 900.0, 1400.0, 0.04, 0.1)],
        "hit" => vec![seg(sq, 520.0, 180.0, 0.08, 0.3), seg(Noise, 0.0, 0.0, 0.04, 0.25)],
        "defeat" => vec![seg(sq, 700.0, 1100.0, 0.06, 0.25), seg(Noise, 0.0, 0.0, 0.18, 0.3)],
        "break" => vec![seg(Noise, 0.0, 0.0, 0.12, 0.35), seg(Triangle, 300.0, 120.0, 0.08, 0.3)],
        "shoot" => vec![seg(pu, 260.0, 520.0, 0.07, 0.22)],
        _ => return None,
    })
}

// ---------------------------------------------------------------------------
// Output thread
// ---------------------------------------------------------------------------

#[cfg_attr(target_os = "emscripten", allow(dead_code))]
fn audio_thread(rx: Receiver<AudioCmd>, step: Arc<AtomicU32>) {
    let mut synth = Synth::new();
    #[cfg(any(windows, target_os = "macos"))]
    {
        #[cfg(target_os = "macos")]
        use audiotoolbox as output;
        #[cfg(windows)]
        use winmm as output;
        if let Some(mut dev) = output::Device::open(SAMPLE_RATE) {
            let mut quiet = 0;
            let mut scratch = vec![0i16; BUF_SAMPLES * 2];
            loop {
                // Drain commands.
                loop {
                    match rx.try_recv() {
                        Ok(c) => synth.handle(c),
                        Err(std::sync::mpsc::TryRecvError::Empty) => break,
                        Err(_) => return,
                    }
                }
                if synth.song.as_ref().map(|s| s.finished).unwrap_or(true) {
                    step.store(NO_STEP, Ordering::Relaxed);
                }
                if synth.idle() && dev.all_done() {
                    // Nothing to play: sleep until a command arrives (uses no CPU).
                    match rx.recv_timeout(Duration::from_millis(200)) {
                        Ok(c) => synth.handle(c),
                        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                            quiet += 1;
                            if quiet == 5 {
                                dev.rest();
                            }
                        }
                        Err(_) => return,
                    }
                    continue;
                }
                quiet = 0;
                let mut wrote = false;
                while let Some(i) = dev.free_buffer() {
                    for s in scratch.chunks_exact_mut(2) {
                        let (l, r) = synth.sample(&step);
                        (s[0], s[1]) = ((l * 30000.0) as i16, (r * 30000.0) as i16);
                    }
                    dev.write(i, &scratch);
                    wrote = true;
                }
                if !wrote {
                    std::thread::sleep(Duration::from_millis(5));
                }
            }
        }
    }
    // No audio device: just keep the step counter roughly right and drain commands.
    while let Ok(c) = rx.recv() {
        synth.handle(c);
    }
}

#[cfg(windows)]
mod winmm {
    use super::{BUF_SAMPLES, NUM_BUFS};

    #[repr(C)]
    struct WaveFormatEx {
        format_tag: u16,
        channels: u16,
        samples_per_sec: u32,
        avg_bytes_per_sec: u32,
        block_align: u16,
        bits_per_sample: u16,
        cb_size: u16,
    }

    #[repr(C)]
    struct WaveHdr {
        data: *mut i8,
        buffer_length: u32,
        bytes_recorded: u32,
        user: usize,
        flags: u32,
        loops: u32,
        next: *mut WaveHdr,
        reserved: usize,
    }

    type HWaveOut = isize;
    const WAVE_MAPPER: u32 = 0xFFFF_FFFF;
    const WHDR_DONE: u32 = 1;

    #[link(name = "winmm")]
    extern "system" {
        fn waveOutOpen(h: *mut HWaveOut, dev: u32, fmt: *const WaveFormatEx, cb: usize, inst: usize, flags: u32) -> u32;
        fn waveOutPrepareHeader(h: HWaveOut, hdr: *mut WaveHdr, size: u32) -> u32;
        fn waveOutUnprepareHeader(h: HWaveOut, hdr: *mut WaveHdr, size: u32) -> u32;
        fn waveOutWrite(h: HWaveOut, hdr: *mut WaveHdr, size: u32) -> u32;
        fn waveOutReset(h: HWaveOut) -> u32;
        fn waveOutClose(h: HWaveOut) -> u32;
    }

    pub struct Device {
        h: HWaveOut,
        hdrs: Box<[WaveHdr; NUM_BUFS]>,
        bufs: Vec<Vec<i16>>,
        in_flight: [bool; NUM_BUFS],
    }

    impl Device {
        pub fn open(rate: u32) -> Option<Device> {
            let fmt = WaveFormatEx {
                format_tag: 1,
                channels: 2,
                samples_per_sec: rate,
                avg_bytes_per_sec: rate * 4,
                block_align: 4,
                bits_per_sample: 16,
                cb_size: 0,
            };
            let mut h: HWaveOut = 0;
            let r = unsafe { waveOutOpen(&mut h, WAVE_MAPPER, &fmt, 0, 0, 0) };
            if r != 0 {
                return None;
            }
            let mut bufs: Vec<Vec<i16>> = (0..NUM_BUFS).map(|_| vec![0i16; BUF_SAMPLES * 2]).collect();
            let hdrs: Box<[WaveHdr; NUM_BUFS]> = Box::new(std::array::from_fn(|i| WaveHdr {
                data: bufs[i].as_mut_ptr() as *mut i8,
                buffer_length: (BUF_SAMPLES * 4) as u32,
                bytes_recorded: 0,
                user: 0,
                flags: 0,
                loops: 0,
                next: std::ptr::null_mut(),
                reserved: 0,
            }));
            let mut d = Device { h, hdrs, bufs, in_flight: [false; NUM_BUFS] };
            for i in 0..NUM_BUFS {
                unsafe {
                    waveOutPrepareHeader(d.h, &mut d.hdrs[i], std::mem::size_of::<WaveHdr>() as u32);
                }
            }
            Some(d)
        }
        fn is_done(&self, i: usize) -> bool {
            // The driver sets this flag from another thread.
            let flags = unsafe { std::ptr::read_volatile(&self.hdrs[i].flags) };
            flags & WHDR_DONE != 0
        }
        pub fn free_buffer(&mut self) -> Option<usize> {
            for i in 0..NUM_BUFS {
                if !self.in_flight[i] || self.is_done(i) {
                    self.in_flight[i] = false;
                    return Some(i);
                }
            }
            None
        }
        pub fn all_done(&mut self) -> bool {
            (0..NUM_BUFS).all(|i| !self.in_flight[i] || self.is_done(i))
        }
        /// Nothing has played for a second (winmm needs no rest).
        pub fn rest(&mut self) {}
        pub fn write(&mut self, i: usize, data: &[i16]) {
            self.bufs[i].copy_from_slice(&data[..BUF_SAMPLES * 2]);
            self.hdrs[i].flags &= !WHDR_DONE;
            self.in_flight[i] = true;
            unsafe {
                waveOutWrite(self.h, &mut self.hdrs[i], std::mem::size_of::<WaveHdr>() as u32);
            }
        }
    }

    impl Drop for Device {
        fn drop(&mut self) {
            unsafe {
                waveOutReset(self.h);
                for i in 0..NUM_BUFS {
                    waveOutUnprepareHeader(self.h, &mut self.hdrs[i], std::mem::size_of::<WaveHdr>() as u32);
                }
                waveOutClose(self.h);
            }
        }
    }
}

/// macOS: an AudioQueue (part of the system, in AudioToolbox).
#[cfg(target_os = "macos")]
mod audiotoolbox {
    use super::{BUF_SAMPLES, NUM_BUFS};
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    use std::sync::atomic::{AtomicBool, Ordering};

    /// AudioStreamBasicDescription
    #[repr(C)]
    struct StreamFormat {
        sample_rate: f64,
        format_id: u32,
        format_flags: u32,
        bytes_per_packet: u32,
        frames_per_packet: u32,
        bytes_per_frame: u32,
        channels_per_frame: u32,
        bits_per_channel: u32,
        reserved: u32,
    }

    /// AudioQueueBuffer
    #[repr(C)]
    struct QueueBuffer {
        capacity: u32,
        data: *mut c_void,
        size: u32,
        user: *mut c_void,
        packet_capacity: u32,
        packets: *mut c_void,
        packet_count: u32,
    }

    type Queue = *mut c_void;
    type Callback = extern "C" fn(*mut c_void, Queue, *mut QueueBuffer);

    const LINEAR_PCM: u32 = u32::from_be_bytes(*b"lpcm");
    const SIGNED_INTEGER: u32 = 1 << 2;
    const PACKED: u32 = 1 << 3;

    #[link(name = "AudioToolbox", kind = "framework")]
    extern "C" {
        fn AudioQueueNewOutput(format: *const StreamFormat, done: Callback, user: *mut c_void, run_loop: *const c_void, mode: *const c_void, flags: u32, queue: *mut Queue) -> i32;
        fn AudioQueueAllocateBuffer(queue: Queue, bytes: u32, buffer: *mut *mut QueueBuffer) -> i32;
        fn AudioQueueEnqueueBuffer(queue: Queue, buffer: *mut QueueBuffer, packets: u32, descriptions: *const c_void) -> i32;
        fn AudioQueueStart(queue: Queue, time: *const c_void) -> i32;
        fn AudioQueuePause(queue: Queue) -> i32;
        fn AudioQueueDispose(queue: Queue, now: u8) -> i32;
    }

    /// The system calls this (on its own thread) when a buffer has been played.
    extern "C" fn buffer_done(_user: *mut c_void, _queue: Queue, buffer: *mut QueueBuffer) {
        unsafe {
            let free = (*buffer).user as *const AtomicBool;
            if !free.is_null() {
                (*free).store(true, Ordering::Release);
            }
        }
    }

    pub struct Device {
        queue: Queue,
        bufs: [*mut QueueBuffer; NUM_BUFS],
        free: Box<[AtomicBool; NUM_BUFS]>,
        running: bool,
    }

    impl Device {
        pub fn open(rate: u32) -> Option<Device> {
            let format = StreamFormat {
                sample_rate: rate as f64,
                format_id: LINEAR_PCM,
                format_flags: SIGNED_INTEGER | PACKED,
                bytes_per_packet: 4,
                frames_per_packet: 1,
                bytes_per_frame: 4,
                channels_per_frame: 2,
                bits_per_channel: 16,
                reserved: 0,
            };
            let mut queue: Queue = null_mut();
            // No run loop: the queue calls back on a thread of its own.
            if unsafe { AudioQueueNewOutput(&format, buffer_done, null_mut(), null(), null(), 0, &mut queue) } != 0 || queue.is_null() {
                return None;
            }
            let mut d = Device { queue, bufs: [null_mut(); NUM_BUFS], free: Box::new(std::array::from_fn(|_| AtomicBool::new(true))), running: false };
            for i in 0..NUM_BUFS {
                unsafe {
                    if AudioQueueAllocateBuffer(d.queue, (BUF_SAMPLES * 4) as u32, &mut d.bufs[i]) != 0 || d.bufs[i].is_null() {
                        return None;
                    }
                    (*d.bufs[i]).user = &d.free[i] as *const AtomicBool as *mut c_void;
                }
            }
            Some(d)
        }
        pub fn free_buffer(&mut self) -> Option<usize> {
            (0..NUM_BUFS).find(|&i| self.free[i].load(Ordering::Acquire))
        }
        pub fn all_done(&mut self) -> bool {
            self.free.iter().all(|f| f.load(Ordering::Acquire))
        }
        /// Nothing has played for a second: let the sound hardware sleep.
        pub fn rest(&mut self) {
            if self.running {
                unsafe { AudioQueuePause(self.queue) };
                self.running = false;
            }
        }
        pub fn write(&mut self, i: usize, data: &[i16]) {
            self.free[i].store(false, Ordering::Release);
            unsafe {
                let b = self.bufs[i];
                std::ptr::copy_nonoverlapping(data.as_ptr(), (*b).data as *mut i16, (BUF_SAMPLES * 2).min(data.len()));
                (*b).size = (BUF_SAMPLES * 4) as u32;
                if AudioQueueEnqueueBuffer(self.queue, b, 0, null()) != 0 {
                    // Not accepted: wait as long as it would have played, so this can't spin.
                    std::thread::sleep(std::time::Duration::from_millis(20));
                    self.free[i].store(true, Ordering::Release);
                }
                if !self.running {
                    self.running = AudioQueueStart(self.queue, null()) == 0;
                }
            }
        }
    }

    impl Drop for Device {
        fn drop(&mut self) {
            // Frees the buffers too, and no callback comes after it.
            unsafe { AudioQueueDispose(self.queue, 1) };
        }
    }
}

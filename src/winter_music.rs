//! The music of Snowlight Eve: every region has a song of its own, played by the orchestra of
//! instruments.rs. Holly's waltz is hidden in many of them: big in the title and at the end, slow
//! and dark on the Castle Road, upside down with the witch.

use crate::project::{Instrument, Note, Song, Track};
use crate::sample::note_num;
use Instrument::*;

// ---------------------------------------------------------------------------
// Writing a song
// ---------------------------------------------------------------------------

struct Score {
    song: Song,
    /// Steps in a bar: 16, or 12 for a waltz.
    bar: u32,
}

/// The notes of a chord: ("C/E" -> C E G over an E) as numbers from 0 (C) to 11 (B): the bass, the fifth, all.
fn chord(name: &str) -> (u8, u8, Vec<u8>) {
    let tone = |s: &str| note_num(&format!("{s}4")).map(|n| n % 12).unwrap_or(0);
    let (main, bass) = name.split_once('/').unwrap_or((name, ""));
    let cut = if main[1..].starts_with(['#', 'b']) { 2 } else { 1 };
    let (root, kind) = (tone(&main[..cut]), &main[cut..]);
    let steps: &[u8] = match kind {
        "" => &[0, 4, 7],
        "m" => &[0, 3, 7],
        "7" => &[0, 4, 7, 10],
        "m7" => &[0, 3, 7, 10],
        "maj7" => &[0, 4, 7, 11],
        "6" => &[0, 4, 7, 9],
        "m6" => &[0, 3, 7, 9],
        "sus" => &[0, 5, 7],
        "m7b5" => &[0, 3, 6, 10],
        "dim" => &[0, 3, 6, 9],
        "aug" => &[0, 4, 8],
        _ => {
            debug_assert!(false, "no such chord: {name}");
            &[0, 4, 7]
        }
    };
    let bass = if bass.is_empty() { root } else { tone(bass) };
    (bass, (root + steps[2]) % 12, steps.iter().map(|s| (root + s) % 12).collect())
}

impl Score {
    fn new(name: &str, bpm: f32, bar: u32, bars: u32, echo: f32) -> Score {
        Score { song: Song { name: name.into(), bpm, length: bar * bars, echo, tracks: vec![], ..Default::default() }, bar }
    }
    /// Somebody sits down in the orchestra. pan: -1 left ... 1 right.
    fn seat(&mut self, name: &str, inst: Instrument, volume: f32, pan: f32) -> usize {
        self.song.tracks.push(Track { name: name.into(), inst, volume, pan, ..Default::default() });
        self.song.tracks.len() - 1
    }
    /// "E5:4 G5:4 C6:4 | B5:8 -:4" from bar `at` on, `up` half tones higher.
    fn tune(&mut self, seat: usize, at: u32, up: i32, notes: &str) {
        self.tune_slow(seat, at, up, 1, notes);
    }
    /// The same, every note `slow` times as long.
    fn tune_slow(&mut self, seat: usize, at: u32, up: i32, slow: u32, notes: &str) {
        let mut step = at * self.bar;
        for (i, bar) in notes.split('|').enumerate() {
            let from = step;
            for tok in bar.split_whitespace() {
                let (n, len) = tok.split_once(':').unwrap_or((tok, "4"));
                let len = len.parse::<u32>().unwrap_or(4) * slow;
                if n != "-" {
                    match note_num(n) {
                        Some(p) => self.song.tracks[seat].notes.push(Note { step, len, pitch: (p as i32 + up) as u8 }),
                        None => debug_assert!(false, "{}: no such note: {n}", self.song.name),
                    }
                }
                step += len;
            }
            debug_assert!(step - from == self.bar * slow, "{}, {}: bar {} has {} steps", self.song.name, self.song.tracks[seat].name, at + i as u32 * slow + 1, step - from);
        }
    }
    /// Plays a pattern for every chord. In the pattern: 0 1 2 ... = the notes of the chord from `low`
    /// upwards, * = the lowest three, b = the bass, f = its fifth, o = the bass one octave up, - = a rest.
    fn chords(&mut self, seat: usize, at: u32, low: &str, chords: &str, pattern: &str) {
        let low = note_num(low).unwrap_or(48);
        let above = |tone: u8, from: u8| from + (tone + 12 - from % 12) % 12;
        let pattern: Vec<(&str, u32)> = pattern.split_whitespace().map(|t| t.split_once(':').map(|(a, b)| (a, b.parse().unwrap_or(4))).unwrap_or((t, 4))).collect();
        let (mut step, mut before) = (at * self.bar, "");
        for name in chords.split_whitespace().filter(|c| *c != "|") {
            let (bass, fifth, tones) = chord(name);
            // A long chord that stays the same is one long note.
            if pattern.len() == 1 && name == before {
                let end = step;
                for n in self.song.tracks[seat].notes.iter_mut().filter(|n| n.step + n.len == end) {
                    n.len += pattern[0].1;
                }
                step += pattern[0].1;
                continue;
            }
            before = name;
            let mut stack: Vec<u8> = (0..4).flat_map(|o| tones.iter().map(move |t| above(*t, low) + o * 12)).collect();
            stack.sort_unstable();
            for (what, len) in &pattern {
                let b = above(bass, low);
                for c in what.chars() {
                    let list: Vec<u8> = match c {
                        '*' => stack[..3].to_vec(),
                        'b' => vec![b],
                        'f' => vec![above(fifth, b + 1)],
                        'o' => vec![b + 12],
                        c => c.to_digit(10).map(|d| stack[(d as usize).min(stack.len() - 1)]).into_iter().collect(),
                    };
                    self.song.tracks[seat].notes.extend(list.into_iter().map(|pitch| Note { step, len: *len, pitch }));
                }
                step += len;
            }
        }
    }
    /// Drums for `bars` bars, one letter for each step: k kick, s snare, h hat, o open hat, c clap, t tom,
    /// B big drum, m march snare, C cymbal, j sleigh bells, w wood block, i triangle.
    fn beat(&mut self, seat: usize, at: u32, bars: u32, pattern: &str) {
        let pattern: Vec<char> = pattern.chars().filter(|c| *c != ' ').collect();
        debug_assert!(pattern.len() as u32 % self.bar == 0, "{}: a beat of {} steps", self.song.name, pattern.len());
        for i in 0..bars * self.bar {
            if let Some(d) = "kshoctBmCjwi".find(pattern[i as usize % pattern.len()]) {
                self.song.tracks[seat].notes.push(Note { step: at * self.bar + i, len: 1, pitch: d as u8 });
            }
        }
    }
    fn done(self) -> Song {
        debug_assert!(self.song.tracks.len() <= 8, "{}: more than 8 tracks", self.song.name);
        debug_assert!(self.song.tracks.iter().flat_map(|t| &t.notes).all(|n| n.step + n.len <= self.song.length), "{}: longer than its end", self.song.name);
        self.song
    }
}

// ---------------------------------------------------------------------------
// Holly's waltz
// ---------------------------------------------------------------------------

const TUNE: &str = "E5:4 G5:4 C6:4 | B5:8 G5:4 | A5:4 C6:4 F5:4 | E5:12 | D5:4 E5:4 F5:4 | G5:8 E5:4 | D5:4 B4:4 D5:4 | C5:12 | \
    E5:4 G5:4 C6:4 | D6:8 B5:4 | C6:4 B5:4 A5:4 | G5:12 | F5:4 A5:4 G5:4 | E5:8 C5:4 | D5:4 E5:4 B4:4 | C5:12";
const TUNE_8: &str = "E5:4 G5:4 C6:4 | B5:8 G5:4 | A5:4 C6:4 F5:4 | E5:12 | D5:4 E5:4 F5:4 | G5:8 E5:4 | D5:4 B4:4 D5:4 | C5:12";
const UNDER: &str = "C G F C | Dm C G C | C G Am C | F C G C";
/// The horns below it.
const HORN: &str = "E4:12 | D4:12 | C4:12 | G4:12 | F4:12 | E4:12 | F4:8 D4:4 | E4:12 | G4:12 | G4:12 | E4:12 | E4:12 | C4:12 | G4:12 | F4:12 | E4:12";
const ROLL: &str = "0:2 1:2 2:2 3:2 2:2 1:2";

/// How the game opens: a music box in the snow, then everybody.
fn title() -> Song {
    let mut s = Score::new("Snowlight Eve", 96.0, 12, 36, 0.9);
    let (music_box, violins, horns) = (s.seat("Music box", MusicBox, 0.75, 0.15), s.seat("Violins", Strings, 0.62, -0.35), s.seat("Horns", Horns, 0.42, 0.35));
    let (harp, pad, choir) = (s.seat("Harp", Harp, 0.42, -0.45), s.seat("Soft strings", Strings, 0.26, 0.25), s.seat("Choir", Choir, 0.3, 0.0));
    let (bass, drums) = (s.seat("Basses", Strings, 0.6, 0.1), s.seat("Sleigh bells", Drums, 0.42, 0.0));
    s.tune_slow(music_box, 0, 12, 2, TUNE_8);
    let slow = "C C G G F F C C Dm Dm C C G7 G7 C C";
    s.chords(harp, 0, "G3", slow, ROLL);
    s.chords(pad, 4, "G3", "F F C C Dm Dm C C G7 G7 C C", "*:12");
    s.chords(choir, 8, "E4", "Dm Dm C C G G C C", "*:12");
    s.chords(bass, 8, "C2", "Dm Dm C C G G C C", "b:12");
    s.tune(violins, 16, 0, TUNE);
    s.tune(music_box, 16, 12, TUNE);
    s.tune(horns, 16, 0, HORN);
    s.chords(harp, 16, "G3", UNDER, ROLL);
    s.chords(pad, 16, "G3", UNDER, "*:12");
    s.chords(choir, 24, "E4", "C G Am C F C G C", "*:12");
    s.chords(bass, 16, "C2", UNDER, "b:8 f:4");
    s.beat(drums, 16, 1, "C...j...j...");
    s.beat(drums, 17, 15, "j...j...j...");
    s.chords(harp, 32, "G3", "C Fm C C", ROLL);
    s.chords(pad, 32, "G3", "C Fm C C", "*:12");
    s.tune(music_box, 32, 12, "G5:12 | Ab5:8 F5:4 | E5:8 D5:4 | C5:12");
    s.done()
}

/// Pinebell: the waltz, warm and round.
fn village() -> Song {
    let mut s = Score::new("Snowlight Waltz", 150.0, 12, 48, 0.55);
    let (music_box, flute, violins, horns) = (s.seat("Music box", MusicBox, 0.7, 0.15), s.seat("Flute", Flute, 0.42, -0.35), s.seat("Violins", Strings, 0.58, -0.25), s.seat("Horns", Horns, 0.36, 0.4));
    let (pah, bass, pad, bells) = (s.seat("Pah-pah", Plucked, 0.42, 0.3), s.seat("Bass", Plucked, 0.8, 0.0), s.seat("Soft strings", Strings, 0.2, 0.3), s.seat("Sleigh bells", Drums, 0.34, -0.1));
    let middle = "F F C C | G7 G7 C C7 | F Fm C A7 | Dm G7 C G7";
    for (at, chords) in [(0, UNDER), (16, middle), (32, UNDER)] {
        s.chords(bass, at, "E2", chords, "b:4 -:8");
        s.chords(pah, at, "E4", chords, "-:4 *:2 -:2 *:2 -:2");
    }
    s.tune(music_box, 0, 0, TUNE);
    s.tune(flute, 8, 0, "-:4 G5:4 E5:4 | -:4 D5:4 G5:4 | -:8 E5:4 | E5:8 C5:4 | C5:12 | -:4 G5:4 E5:4 | B4:4 C5:4 D5:4 | E5:12");
    s.chords(pad, 8, "G3", "C G Am C F C G C", "*:12");
    // in the middle the violins sing
    s.tune(
        violins,
        16,
        0,
        "A4:4 C5:4 F5:4 | A5:8 G5:4 | G5:4 E5:4 C5:4 | E5:12 | D5:4 F5:4 B5:4 | A5:8 G5:4 | G5:4 A5:4 G5:4 | E5:8 Bb4:4 | \
         A4:4 C5:4 F5:4 | Ab5:8 F5:4 | G5:4 E5:4 C5:4 | C#5:4 E5:4 A5:4 | A5:4 F5:4 D5:4 | B4:4 D5:4 F5:4 | E5:8 C5:4 | D5:4 C5:4 B4:4",
    );
    s.chords(pad, 16, "G3", middle, "*:12");
    s.tune(music_box, 18, 0, "-:4 G5:2 C6:2 E6:4 | -:4 C6:2 G5:2 E5:4");
    s.tune(music_box, 22, 0, "-:4 G5:2 C6:2 E6:4 | -:4 E6:2 C6:2 Bb5:4");
    s.tune(music_box, 30, 0, "-:4 G5:2 C6:2 E6:4 | -:4 G5:4 F5:4");
    s.tune(violins, 32, 0, TUNE);
    s.tune(music_box, 32, 12, TUNE);
    s.tune(horns, 32, 0, HORN);
    s.chords(pad, 32, "G3", UNDER, "*:12");
    s.beat(bells, 0, 16, "j...j...j...");
    s.beat(bells, 16, 16, "i...........j...........");
    s.beat(bells, 32, 1, "C...j...j...");
    s.beat(bells, 33, 15, "j...j.j.j...");
    s.done()
}

/// In the houses: a fire, a blanket and a harp.
fn fireside() -> Song {
    let mut s = Score::new("By the Fire", 76.0, 16, 32, 0.45);
    let (flute, violins, music_box) = (s.seat("Flute", Flute, 0.5, -0.2), s.seat("Violins", Strings, 0.5, -0.3), s.seat("Music box", MusicBox, 0.42, 0.35));
    let (harp, pad, bass) = (s.seat("Harp", Harp, 0.55, 0.25), s.seat("Soft strings", Strings, 0.24, 0.1), s.seat("Bass", Plucked, 0.6, 0.0));
    let first = "F C/E Dm Bb | F Gm7 C7 C7";
    let second = "F C/E Dm Bb | Bbm F C7 F";
    for at in [0, 16] {
        for (at, chords) in [(at, first), (at + 8, second)] {
            s.chords(harp, at, "C4", chords, "0:2 1:2 2:2 3:2 4:2 3:2 2:2 1:2");
            s.chords(bass, at, "E2", chords, "b:8 f:8");
            s.chords(pad, at, "F3", chords, "*:16");
        }
    }
    let tune_a = "C5:4 F5:4 A5:6 G5:2 | G5:6 F5:2 E5:4 C5:4 | D5:4 F5:4 A5:6 G5:2 | F5:12 D5:4 | C5:4 F5:4 A5:4 C6:4 | Bb5:6 A5:2 G5:8 | G5:4 A5:2 G5:2 E5:4 D5:4 | C5:12 -:4";
    let tune_b = "C5:4 F5:4 A5:6 G5:2 | G5:4 C6:4 G5:4 E5:4 | F5:6 E5:2 D5:4 A5:4 | Bb5:8 F5:4 D5:4 | F5:4 Db5:4 Bb4:4 Db5:4 | C5:4 F5:4 A5:8 | G5:6 A5:2 G5:4 E5:4 | F5:12 -:4";
    s.tune(flute, 0, 0, tune_a);
    s.tune(flute, 8, 0, tune_b);
    s.tune(violins, 16, 0, tune_a);
    s.tune(violins, 24, 0, tune_b);
    s.tune(music_box, 8, 0, "-:8 C6:4 F6:4 | -:16 | -:8 A5:4 D6:4 | -:16 | -:8 F5:4 Bb5:4 | -:16 | -:16 | -:4 A5:4 C6:4 F6:4");
    // the flute answers when the violins hold their breath
    s.tune(flute, 16, 0, "-:16 | -:16 | -:16 | -:8 Bb5:4 F5:4 | -:16 | -:8 Bb5:4 D6:4 | -:16 | -:4 E5:4 G5:4 Bb5:4 | A5:16 | -:16 | -:16 | -:16 | -:16 | -:16 | -:16 | -:4 C5:4 A5:8");
    s.tune(music_box, 24, 0, "-:8 C6:4 F6:4 | -:16 | -:8 A5:4 D6:4 | -:16 | -:8 F5:4 Bb5:4 | -:16 | -:16 | -:4 A5:4 C6:4 F6:4");
    s.done()
}

/// Nib's workshop: hammers, clocks and little wheels.
fn workshop() -> Song {
    let mut s = Score::new("Toy Workshop", 132.0, 16, 32, 0.35);
    let (music_box, flute, violins) = (s.seat("Xylophone", MusicBox, 0.62, 0.2), s.seat("Piccolo", Flute, 0.36, -0.4), s.seat("Violins", Strings, 0.42, -0.2));
    let (pluck, bass, horns, tools) = (s.seat("Plucked strings", Plucked, 0.42, 0.35), s.seat("Bass", Plucked, 0.8, 0.0), s.seat("Horns", Horns, 0.28, 0.3), s.seat("Tools", Drums, 0.4, -0.15));
    let a = "C Am Dm G | C F G7 C";
    let b = "Am E7 Am A7 | Dm G7 C G7";
    let tune_a = "G5:2 E5:2 C5:2 E5:2 G5:2 G5:2 G5:4 | A5:2 E5:2 C5:2 E5:2 A5:2 A5:2 A5:4 | F5:2 A5:2 D6:2 C6:2 A5:2 F5:2 D5:4 | G5:2 F5:2 E5:2 D5:2 B4:4 G4:4 | \
        G5:2 E5:2 C5:2 E5:2 G5:2 G5:2 G5:4 | A5:2 C6:2 A5:2 F5:2 C5:2 F5:2 A5:4 | B5:2 A5:2 G5:2 F5:2 D5:2 F5:2 B4:4 | C5:4 E5:2 G5:2 C6:4 -:4";
    let tune_b = "E5:2 A5:2 E5:2 C5:2 D5:2 E5:2 A4:4 | G#4:2 B4:2 E5:2 D5:2 C5:2 B4:2 G#4:4 | A4:2 C5:2 E5:2 A5:2 G5:2 E5:2 C5:4 | C#5:2 E5:2 G5:2 A5:2 G5:2 E5:2 C#5:4 | \
        D5:2 F5:2 A5:2 D6:2 C6:2 A5:2 F5:4 | B4:2 D5:2 F5:2 G5:2 F5:2 D5:2 B4:4 | E5:2 G5:2 C6:2 E6:2 D6:2 C6:2 G5:4 | F5:2 D5:2 B4:2 D5:2 G4:4 -:4";
    for (at, chords) in [(0, a), (8, a), (16, b), (24, a)] {
        s.chords(bass, at, "E2", chords, "b:2 -:6 f:2 -:6");
        s.chords(pluck, at, "E4", chords, "-:4 *:2 -:6 *:2 -:2");
    }
    s.tune(music_box, 0, 0, tune_a);
    s.tune(violins, 8, 0, tune_a);
    s.tune(flute, 8, 0, "-:12 E6:2 G6:2 | -:12 C6:2 E6:2 | -:16 | -:8 D6:2 B5:2 G5:4 | -:12 E6:2 G6:2 | -:12 C6:2 F6:2 | -:16 | -:4 G5:2 C6:2 E6:4 -:4");
    s.tune(flute, 16, 0, tune_b);
    s.chords(horns, 16, "E3", b, "*:16");
    s.tune(music_box, 24, 0, tune_a);
    s.tune(flute, 24, 12, tune_a);
    s.chords(violins, 24, "E4", a, "0:2 1:2 0:2 1:2 0:2 1:2 0:2 1:2");
    s.chords(horns, 24, "E3", a, "*:4 -:4 *:4 -:4");
    s.beat(tools, 0, 8, "w...w...w...w.w.");
    s.beat(tools, 8, 8, "w.h.w.h.w.h.wwh.");
    s.beat(tools, 16, 8, "w...i...w...w.w.");
    s.beat(tools, 24, 8, "k.h.m.h.k.h.mmw.");
    s.done()
}

/// The Gingerbread Wood: on tiptoe between naughty cookies.
fn gingerbread() -> Song {
    let mut s = Score::new("Gingerbread March", 112.0, 16, 32, 0.4);
    let (flute, music_box, violins, horns) = (s.seat("Flute", Flute, 0.5, -0.25), s.seat("Music box", MusicBox, 0.5, 0.3), s.seat("Violins", Strings, 0.42, -0.3), s.seat("Horns", Horns, 0.4, 0.35));
    let (pluck, bass, drums) = (s.seat("Plucked strings", Plucked, 0.42, 0.25), s.seat("Tiptoe bass", Plucked, 0.85, 0.0), s.seat("Drums", Drums, 0.38, -0.1));
    let a = "G G | C G | Am G | D D | G G | C G | Am D | G G";
    let b = "Em Em | B7 B7 | Em Em | D D | C C | G/B G/B | Am Am | D7 D7";
    let tune_a = "G4:2 B4:2 D5:2 B4:2 G5:4 D5:4 | E5:2 D5:2 C5:2 E5:2 D5:8 | C5:2 E5:2 A4:2 C5:2 B4:2 D5:2 G4:4 | A4:2 B4:2 C5:2 A4:2 D5:8 | \
        G4:2 B4:2 D5:2 G5:2 F#5:2 E5:2 D5:4 | E5:2 C5:2 E5:2 G5:2 D5:8 | C5:2 B4:2 A4:2 C5:2 B4:2 A4:2 F#4:4 | G4:4 D5:4 G5:4 -:4";
    let tune_b = "E5:3 F#5:1 G5:2 E5:2 B4:4 -:2 B4:2 | D#5:3 E5:1 F#5:2 D#5:2 B4:4 -:4 | E5:3 F#5:1 G5:2 B5:2 A5:2 G5:2 F#5:2 E5:2 | F#5:4 D5:2 A4:2 D5:8 | \
        E5:3 D5:1 C5:2 E5:2 G5:4 -:2 G5:2 | D5:3 C5:1 B4:2 D5:2 G5:4 -:4 | C5:2 E5:2 A5:2 G5:2 F#5:2 E5:2 D5:2 C5:2 | A4:2 C5:2 F#5:2 E5:2 D5:4 -:4";
    for (at, chords) in [(0, a), (8, a), (16, b), (24, a)] {
        s.chords(bass, at, "E2", chords, "b:2 -:2 f:2 -:2");
        s.chords(pluck, at, "D4", chords, "-:2 *:2 -:2 *:2");
    }
    s.tune(flute, 0, 0, tune_a);
    s.tune(music_box, 8, 0, tune_a);
    s.tune(flute, 8, 0, "-:16 | -:8 G5:2 F#5:2 G5:2 B5:2 | -:16 | -:8 F#5:2 A5:2 D6:4 | -:16 | -:8 G5:2 F#5:2 G5:2 B5:2 | -:16 | -:16");
    s.tune(violins, 16, 0, tune_b);
    s.tune(music_box, 16, 0, "-:12 G5:2 B5:2 | -:12 F#5:2 A5:2 | -:16 | -:8 A5:2 F#5:2 A5:4 | -:12 E5:2 G5:2 | -:12 D5:2 G5:2 | -:16 | -:8 -:4 F#5:2 A5:2");
    s.tune(horns, 24, 0, tune_a);
    s.tune(flute, 24, 12, tune_a);
    s.tune(violins, 24, 0, "B4:16 | G4:8 B4:8 | E5:8 D5:8 | F#4:16 | D5:16 | G4:8 B4:8 | E5:8 F#4:8 | B4:12 -:4");
    s.beat(drums, 0, 8, "..h...h...h...hw");
    s.beat(drums, 8, 8, "k.h.m.h.k.h.m.mw");
    s.beat(drums, 16, 8, "w.....w.w.....ww");
    s.beat(drums, 24, 8, "k.hmm.h.k.hmm.mm");
    s.done()
}

/// The Candy Witch: a waltz that has lost its mind.
fn witch() -> Song {
    let mut s = Score::new("The Candy Witch", 204.0, 12, 64, 0.5);
    let (keys, violins, horns, choir) = (s.seat("Harpsichord", Harpsichord, 0.72, -0.25), s.seat("Violins", Strings, 0.55, -0.35), s.seat("Horns", Horns, 0.42, 0.35), s.seat("Choir", Choir, 0.36, 0.1));
    let (pah, bass, kettle, drums) = (s.seat("Plucked strings", Plucked, 0.45, 0.3), s.seat("Basses", Strings, 0.62, 0.05), s.seat("Kettledrums", Timpani, 0.5, 0.0), s.seat("Drums", Drums, 0.42, -0.1));
    let a = "Dm Dm Dm A7 | Gm Gm A7 Dm | Dm D7 Gm Eb | Dm A7 A7 Dm";
    let b = "Bb Bb F F | C7 C7 F F | Gm Gm Dm Dm | E7 E7 A7 A7";
    let tune_a = "D5:4 F5:4 A5:4 | G#5:4 A5:8 | F5:4 E5:4 D5:4 | C#5:12 | D5:4 G5:4 Bb5:4 | A5:4 G5:8 | E5:4 G5:4 C#5:4 | D5:8 -:4 | \
        D5:4 F5:4 A5:4 | C6:8 A5:4 | Bb5:4 A5:4 G5:4 | G5:8 Eb5:4 | F5:4 D5:4 F5:4 | E5:4 C#5:4 E5:4 | A5:4 G5:4 E5:4 | D5:12";
    let tune_b = "F5:8 D5:4 | Bb5:12 | A5:8 F5:4 | C5:12 | E5:8 G5:4 | Bb5:8 G5:4 | A5:12 | F5:12 | \
        G5:8 Bb5:4 | D6:12 | A5:8 F5:4 | D5:12 | E5:4 G#5:4 B5:4 | D6:8 B5:4 | C#6:12 | A5:4 G5:4 E5:4";
    for (at, chords) in [(0, a), (16, a), (32, b), (48, a)] {
        s.chords(bass, at, "D2", chords, if at == 32 { "b:2 -:2 o:2 -:2 o:2 -:2" } else { "b:3 -:1 f:2 -:2 f:2 -:2" });
        s.chords(pah, at, "D4", chords, "-:4 *:2 -:2 *:2 -:2");
    }
    s.tune(keys, 0, 0, tune_a);
    s.tune(keys, 16, 0, tune_a);
    s.tune(violins, 16, 0, tune_a);
    s.chords(choir, 24, "A4", "Dm D7 Gm Eb Dm A7 A7 Dm", "*:12");
    s.tune(horns, 32, 0, tune_b);
    s.chords(keys, 32, "D5", b, ROLL);
    s.chords(choir, 32, "A4", b, "*:12");
    s.tune(violins, 48, 0, tune_a);
    s.tune(horns, 48, -12, tune_a);
    s.tune(keys, 48, 0, tune_a);
    s.chords(choir, 48, "A4", a, "*:12");
    s.chords(kettle, 0, "D2", a, "b:12");
    s.chords(kettle, 16, "D2", a, "b:4 -:4 b:4");
    s.chords(kettle, 32, "D2", b, "b:8 b:4");
    s.chords(kettle, 48, "D2", a, "b:4 -:4 b:2 b:2");
    s.beat(drums, 16, 16, "k...h...h...");
    s.beat(drums, 32, 1, "C...h.h.h...");
    s.beat(drums, 33, 15, "k...h.h.h...");
    s.beat(drums, 48, 1, "C...s...s...");
    s.beat(drums, 49, 15, "k...s...s.h.");
    s.done()
}

/// The Frozen Lake: long, easy strides over the ice.
fn lake() -> Song {
    let mut s = Score::new("Skating on the Lake", 132.0, 12, 48, 0.75);
    let (flute, violins, music_box, horns) = (s.seat("Flute", Flute, 0.55, -0.2), s.seat("Violins", Strings, 0.52, -0.3), s.seat("Music box", MusicBox, 0.45, 0.35), s.seat("Horns", Horns, 0.32, 0.35));
    let (harp, pad, bass, bells) = (s.seat("Harp", Harp, 0.52, 0.3), s.seat("Soft strings", Strings, 0.24, 0.1), s.seat("Basses", Strings, 0.42, 0.0), s.seat("Ice", Drums, 0.26, 0.2));
    let a = "D A/C# Bm F#m | G D/F# Em A7 | D A/C# Bm F#m | G Gm D A7";
    let b = "G A F#m Bm | Em A7 D D7 | G A F#m Bm | Em A7 D D";
    let tune_a = "F#5:8 A5:4 | E5:12 | D5:8 F#5:4 | C#5:12 | B4:4 D5:4 G5:4 | F#5:8 D5:4 | E5:4 F#5:4 G5:4 | A5:12 | \
        F#5:8 A5:4 | C#6:8 A5:4 | B5:8 F#5:4 | A5:12 | G5:4 F#5:4 D5:4 | D5:4 G5:4 Bb5:4 | A5:8 F#5:4 | E5:12";
    let tune_b = "D6:8 B5:4 | C#6:8 A5:4 | A5:8 F#5:4 | B5:12 | G5:8 B5:4 | A5:8 G5:4 | F#5:12 | -:4 D5:4 F#5:4 | \
        B5:8 A5:4 | A5:8 E5:4 | F#5:8 C#5:4 | D5:12 | E5:8 G5:4 | C#5:4 E5:4 G5:4 | F#5:8 E5:4 | D5:12";
    for (at, chords) in [(0, a), (16, b), (32, a)] {
        s.chords(harp, at, "A3", chords, ROLL);
        s.chords(bass, at, "D2", chords, "b:12");
        s.chords(pad, at, "F#3", chords, "*:12");
    }
    s.tune(flute, 0, 0, tune_a);
    s.tune(violins, 16, 0, tune_b);
    s.tune(flute, 16, 0, "-:12 | -:12 | -:4 C#6:4 F#6:4 | D6:12 | -:12 | -:12 | -:4 A5:4 D6:4 | C6:12 | -:12 | -:12 | -:4 C#6:4 A5:4 | F#5:12 | -:12 | -:12 | -:4 A5:4 C#6:4 | D6:12");
    s.tune(horns, 24, 0, "D4:12 | C#4:12 | C#4:12 | D4:12 | G4:12 | G4:12 | F#4:12 | F#4:12");
    s.tune(violins, 32, 0, tune_a);
    s.tune(music_box, 32, 12, tune_a);
    s.tune(horns, 32, 0, "A4:12 | A4:12 | F#4:12 | F#4:12 | G4:12 | A4:12 | G4:12 | G4:12 | A4:12 | A4:12 | F#4:12 | F#4:12 | B4:12 | Bb4:12 | A4:12 | G4:12");
    s.tune(music_box, 0, 0, "-:12 | -:4 A5:2 C#6:2 E6:4 | -:12 | -:4 A5:2 C#6:2 F#6:4 | -:12 | -:12 | -:12 | -:4 G5:2 A5:2 C#6:4 | -:12 | -:12 | -:12 | -:4 C#6:2 A5:2 F#5:4 | -:12 | -:12 | -:12 | -:4 A5:2 C#6:2 G6:4");
    s.beat(bells, 0, 16, "i.......................");
    s.beat(bells, 16, 16, "j...j...j...");
    s.beat(bells, 32, 1, "C...j...j...");
    s.beat(bells, 33, 15, "j...j...j...");
    s.done()
}

/// The Castle Road: against the wind, one foot before the other.
fn road() -> Song {
    let mut s = Score::new("The Castle Road", 104.0, 16, 32, 0.7);
    let (horns, violins, choir, music_box) = (s.seat("Horns", Horns, 0.55, 0.25), s.seat("Violins", Strings, 0.55, -0.35), s.seat("Choir", Choir, 0.34, 0.0), s.seat("Icicles", MusicBox, 0.3, 0.45));
    let (march, bass, kettle, drums) = (s.seat("Marching strings", Strings, 0.36, -0.1), s.seat("Basses", Strings, 0.62, 0.05), s.seat("Kettledrums", Timpani, 0.55, 0.0), s.seat("Drums", Drums, 0.36, 0.0));
    let a = "Em Em C D | Em Em Am B7";
    let b = "C D Bm Em | C Am B7 B7";
    // the first notes of Holly's waltz, but in the storm
    let tune_a = "E4:4 G4:4 B4:8 | A4:4 G4:4 F#4:4 E4:4 | G4:4 C5:4 E5:6 D5:2 | D5:12 A4:4 | B4:4 E5:4 G5:8 | F#5:4 E5:4 B4:8 | C5:4 B4:4 A4:4 C5:4 | B4:12 -:4";
    let tune_b = "E5:12 G5:4 | F#5:12 A5:4 | D5:8 F#5:8 | G5:8 E5:8 | E5:4 G5:4 C6:8 | A5:8 E5:8 | D#5:8 F#5:8 | B5:12 -:4";
    for (at, chords) in [(0, a), (8, a), (16, b), (24, a)] {
        s.chords(march, at, "E3", chords, "0:2 0:1 0:1 1:2 0:2 2:2 1:2 0:2 1:2");
        s.chords(bass, at, "D2", chords, "b:16");
    }
    s.tune(horns, 0, 0, tune_a);
    s.tune(violins, 8, 0, "-:16 | -:16 | -:16 | A5:8 F#5:8 | -:16 | -:16 | E5:8 C5:8 | D#5:12 -:4");
    s.tune(horns, 8, 0, tune_a);
    s.tune(music_box, 4, 0, "-:12 B5:2 E6:2 | -:16 | -:12 A5:2 E6:2 | -:16 | -:12 B5:2 G6:2 | -:16 | -:12 C6:2 G6:2 | -:16 | -:12 B5:2 G6:2 | -:16 | -:12 A5:2 E6:2 | -:16");
    s.tune(violins, 16, 0, tune_b);
    s.chords(choir, 16, "B3", b, "*:16");
    s.tune(horns, 16, 0, "G4:16 | A4:16 | F#4:16 | G4:16 | G4:16 | C5:16 | B4:16 | A4:12 -:4");
    s.tune(violins, 24, 12, tune_a);
    s.tune(horns, 24, 0, tune_a);
    s.chords(choir, 24, "B3", a, "*:16");
    s.chords(kettle, 0, "D2", a, "b:16");
    s.chords(kettle, 8, "D2", a, "b:12 b:2 b:2");
    s.chords(kettle, 16, "D2", b, "b:8 b:8");
    s.chords(kettle, 24, "D2", a, "b:6 b:2 b:4 b:2 b:2");
    s.beat(drums, 8, 8, "B.......m.....mm");
    s.beat(drums, 16, 1, "C.......B.......");
    s.beat(drums, 17, 7, "B.......B.......");
    s.beat(drums, 24, 1, "C...m.mmB...m.mm");
    s.beat(drums, 25, 7, "B...m.mmB...m.mm");
    s.done()
}

/// The Ice Castle: big, empty rooms, and everything has an echo.
fn halls() -> Song {
    let mut s = Score::new("Frozen Halls", 84.0, 16, 32, 1.0);
    let (music_box, choir, violins, bells) = (s.seat("Music box", MusicBox, 0.62, 0.15), s.seat("Choir", Choir, 0.36, -0.1), s.seat("Violins", Strings, 0.46, -0.35), s.seat("Church bells", Bells, 0.3, 0.4));
    let (harp, pad, bass, drops) = (s.seat("Icicles", Harp, 0.42, 0.35), s.seat("Cold strings", Strings, 0.22, 0.2), s.seat("Basses", Strings, 0.5, 0.0), s.seat("Drops", Drums, 0.22, -0.4));
    let a = "Am Em F G | C G E7 Am";
    let b = "Dm Am Bb F | Dm E7 Am E7";
    let tune_a = "A4:6 E5:2 D5:4 C5:4 | B4:8 E4:8 | F4:4 A4:4 C5:4 E5:4 | D5:16 | C5:6 G5:2 F5:4 E5:4 | D5:8 B4:8 | B4:4 D5:4 C5:4 G#4:4 | A4:16";
    let tune_b = "D5:4 F5:4 A5:8 | A5:4 E5:4 C5:8 | D5:4 F5:4 Bb5:8 | A5:4 F5:4 C5:8 | F5:6 E5:2 D5:8 | G#5:8 B5:8 | A5:4 E5:4 C5:4 A4:4 | B4:12 -:4";
    for (at, chords) in [(0, a), (8, a), (16, b), (24, a)] {
        s.chords(harp, at, "A3", chords, "0:4 2:4 3:4 2:4");
        s.chords(bass, at, "E2", chords, "b:16");
    }
    s.tune(music_box, 0, 12, tune_a);
    s.tune(violins, 8, 0, tune_a);
    s.chords(pad, 8, "G3", a, "*:16");
    s.tune(music_box, 8, 0, "-:12 E6:4 | -:12 B5:4 | -:12 C6:4 | -:8 B5:4 G5:4 | -:12 C6:4 | -:12 D6:4 | -:16 | -:4 A5:4 C6:4 E6:4");
    s.tune(choir, 16, 0, tune_b);
    s.chords(pad, 16, "G3", b, "*:16");
    s.tune(music_box, 16, 0, "-:8 D6:2 F6:2 A6:4 | -:8 C6:2 E6:2 A6:4 | -:8 D6:2 F6:2 Bb6:4 | -:8 C6:2 F6:2 A6:4 | -:8 D6:2 F6:2 A6:4 | -:16 | -:16 | -:8 B5:2 D6:2 G#6:4");
    s.tune(violins, 24, 0, tune_a);
    s.tune(music_box, 24, 12, tune_a);
    s.chords(choir, 24, "E4", a, "*:16");
    s.chords(pad, 24, "G3", a, "*:16");
    s.tune(bells, 0, 0, "A4:16 | -:16 | -:16 | -:16 | -:16 | -:16 | -:16 | -:16 | A4:16");
    s.tune(bells, 16, 0, "D5:16 | -:16 | -:16 | -:16 | D5:16 | E5:16 | -:16 | -:16 | A4:16 | E4:16 | F4:16 | G4:16 | C5:16 | G4:16 | E4:16 | A4:16");
    s.beat(drops, 0, 32, "......i......................i.......w..........");
    s.done()
}

/// The Nutcracker General: left, right, left, right!
fn general() -> Song {
    let mut s = Score::new("The Nutcracker General", 144.0, 16, 40, 0.45);
    let (horns, piccolo, violins, choir) = (s.seat("Horns", Horns, 0.66, 0.2), s.seat("Piccolo", Flute, 0.34, -0.45), s.seat("Violins", Strings, 0.52, -0.3), s.seat("Choir", Choir, 0.34, 0.0));
    let (low, bass, kettle, drums) = (s.seat("Low horns", Horns, 0.42, 0.35), s.seat("Basses", Strings, 0.62, 0.0), s.seat("Kettledrums", Timpani, 0.55, 0.0), s.seat("March", Drums, 0.46, -0.05));
    let a = "Cm Cm Ab G7 | Cm Fm G7 Cm";
    let b = "Eb Bb Cm G | Ab Eb Fm G7";
    let c = "Cm G/B Bb F/A | Ab Eb/G Fm G7";
    let tune_a = "C5:3 C5:1 C5:4 Eb5:4 G5:4 | F5:3 Eb5:1 D5:2 Eb5:2 C5:8 | Ab4:3 C5:1 Eb5:4 Ab5:6 G5:2 | F5:4 D5:4 B4:8 | \
        C5:3 C5:1 C5:4 Eb5:4 G5:4 | Ab5:3 G5:1 F5:4 C5:4 F5:4 | D5:3 Eb5:1 F5:2 D5:2 B4:4 G4:4 | C5:8 -:8";
    let tune_b = "G5:6 F5:2 Eb5:4 Bb4:4 | F5:6 Eb5:2 D5:8 | Eb5:6 D5:2 C5:4 G4:4 | D5:12 G4:4 | C5:4 Eb5:4 Ab5:4 C6:4 | Bb5:6 Ab5:2 G5:8 | Ab5:2 G5:2 F5:2 Eb5:2 C5:4 F5:4 | G5:4 G5:2 G5:2 G5:4 -:4";
    for (at, chords) in [(0, a), (8, a), (16, b), (24, c), (32, a)] {
        s.chords(bass, at, "C2", chords, if at == 24 { "b:2 b:2 b:2 b:2 b:2 b:2 b:2 b:2" } else { "b:3 -:1 f:3 -:1 b:3 -:1 f:3 -:1" });
    }
    for (at, chords) in [(0, a), (8, a), (16, b), (32, a)] {
        s.chords(low, at, "G3", chords, "-:4 *:2 -:6 *:2 -:2");
        s.chords(kettle, at, "C2", chords, "b:4 -:4 b:4 b:2 b:2");
    }
    s.tune(horns, 0, 0, tune_a);
    s.tune(horns, 8, 0, tune_a);
    s.tune(piccolo, 8, 12, "G5:16 | -:8 G5:2 F5:2 Eb5:2 D5:2 | C5:16 | -:8 G5:2 A5:2 B5:2 D6:2 | G5:16 | -:8 C6:2 Ab5:2 F5:4 | -:16 | C5:2 Eb5:2 G5:4 -:8");
    s.tune(violins, 16, 0, tune_b);
    s.tune(horns, 16, -12, tune_b);
    // he counts his soldiers: it creeps up on you
    s.chords(violins, 24, "C4", c, "0:2 1:2 2:2 3:2 2:2 1:2 2:2 3:2");
    s.tune(choir, 24, 0, "G4:16 | D5:16 | D5:16 | C5:16 | Eb5:16 | Eb5:16 | F5:16 | G5:12 -:4");
    s.chords(kettle, 24, "C2", c, "b:2 b:2 b:2 b:2 b:2 b:2 b:2 b:2");
    s.tune(violins, 32, 12, tune_a);
    s.tune(horns, 32, 0, tune_a);
    s.chords(choir, 32, "G4", a, "*:16");
    s.beat(drums, 0, 8, "m..mm.m.m..mmmmm");
    s.beat(drums, 8, 8, "k..mm.m.k..mmmmm");
    s.beat(drums, 16, 1, "C..mm.m.k..mm.m.");
    s.beat(drums, 17, 7, "k..mm.m.k..mm.m.");
    s.beat(drums, 24, 6, "B...............");
    s.beat(drums, 30, 2, "B.......m.m.m.m.m.m.m.m.mmmmmmmm");
    s.beat(drums, 32, 1, "C..mm.m.k..mmmmm");
    s.beat(drums, 33, 7, "k..mm.m.k..mmmmm");
    s.done()
}

/// Jingle's game: presents fall out of the sky. Run!
fn presents() -> Song {
    let mut s = Score::new("Catch the Presents", 172.0, 16, 24, 0.35);
    let (music_box, flute, violins, horns) = (s.seat("Xylophone", MusicBox, 0.6, 0.2), s.seat("Piccolo", Flute, 0.4, -0.35), s.seat("Violins", Strings, 0.44, -0.25), s.seat("Horns", Horns, 0.36, 0.35));
    let (pluck, bass, drums) = (s.seat("Plucked strings", Plucked, 0.45, 0.3), s.seat("Bass", Plucked, 0.85, 0.0), s.seat("Drums", Drums, 0.42, -0.05));
    let a = "F C7 C7 F | F Bb C7 F";
    let b = "Dm A7 Dm G7 | C F G7 C7";
    let tune_a = "C5:2 F5:2 A5:2 F5:2 C6:4 A5:4 | Bb5:2 G5:2 E5:2 G5:2 C5:4 -:4 | E5:2 G5:2 Bb5:2 G5:2 C6:4 Bb5:4 | A5:2 F5:2 C5:2 F5:2 A5:4 -:4 | \
        C5:2 F5:2 A5:2 F5:2 C6:4 A5:4 | D6:2 Bb5:2 F5:2 Bb5:2 D6:4 Bb5:4 | Bb5:2 A5:2 G5:2 F5:2 E5:2 D5:2 E5:2 G5:2 | F5:4 A5:4 F5:4 -:4";
    let tune_b = "D5:2 E5:2 F5:2 G5:2 A5:4 A5:4 | G5:2 F5:2 E5:2 D5:2 C#5:4 A4:4 | D5:2 F5:2 A5:2 D6:2 A5:4 F5:4 | B5:2 A5:2 G5:2 F5:2 D5:4 G5:4 | \
        E5:2 G5:2 C6:2 G5:2 E6:4 C6:4 | A5:2 C6:2 A5:2 F5:2 C5:4 F5:4 | D5:2 F5:2 G5:2 B5:2 D6:4 B5:4 | C6:4 Bb5:4 G5:4 E5:4";
    for (at, chords) in [(0, a), (8, b), (16, a)] {
        s.chords(bass, at, "E2", chords, "b:4 f:4 b:4 f:4");
        s.chords(pluck, at, "E4", chords, "-:2 *:2 -:2 *:2 -:2 *:2 -:2 *:2");
    }
    s.tune(music_box, 0, 0, tune_a);
    s.tune(flute, 8, 0, tune_b);
    s.tune(violins, 8, 0, tune_b);
    s.tune(music_box, 16, 0, tune_a);
    s.tune(flute, 16, 12, tune_a);
    s.chords(horns, 16, "F3", a, "*:6 -:2 *:4 -:4");
    s.beat(drums, 0, 8, "k.h.m.h.k.h.m.h.");
    s.beat(drums, 8, 8, "k.h.m.hhk.h.m.mm");
    s.beat(drums, 16, 1, "C.hjm.hjk.hjm.hj");
    s.beat(drums, 17, 7, "k.hjm.hjk.hjmmhj");
    s.done()
}

/// The night when the Star Lights are torn from the tree.
fn storm() -> Song {
    let mut s = Score::new("The Storm", 126.0, 16, 16, 0.8);
    let (horns, choir, violins, shiver) = (s.seat("Horns", Horns, 0.62, 0.2), s.seat("Choir", Choir, 0.46, 0.0), s.seat("Violins", Strings, 0.42, -0.35), s.seat("Shivering strings", Strings, 0.38, 0.3));
    let (bells, bass, kettle, drums) = (s.seat("Church bells", Bells, 0.42, -0.2), s.seat("Basses", Strings, 0.7, 0.0), s.seat("Kettledrums", Timpani, 0.6, 0.0), s.seat("Thunder", Drums, 0.55, 0.0));
    let chords = "Dm Dm Bb A | Dm Eb Gm A7";
    for at in [0, 8] {
        s.chords(shiver, at, "D4", chords, "0:1 1:1 0:1 1:1 0:1 1:1 0:1 1:1 0:1 1:1 0:1 1:1 0:1 1:1 0:1 1:1");
        s.chords(bass, at, "D2", chords, "b:16");
        s.chords(choir, at, "A4", chords, "*:16");
        s.chords(kettle, at, "D2", chords, "b:4 -:4 b:2 b:2 b:2 b:2");
        s.beat(drums, at, 8, "B...............C.......B.......");
    }
    let tune = "D4:8 F4:8 | A4:12 G#4:2 A4:2 | Bb4:8 D5:8 | C#5:16 | D5:8 A4:8 | G4:12 Eb4:4 | Bb4:4 A4:4 G4:8 | E4:4 G4:4 C#5:8";
    s.tune(horns, 0, 0, tune);
    s.tune(horns, 8, 0, tune);
    s.tune(violins, 8, 12, tune);
    s.tune(bells, 0, 0, "D4:16 | -:16 | -:16 | A4:16 | D4:16 | -:16 | -:16 | A4:16 | D4:16 | -:16 | -:16 | A4:16 | D4:16 | -:16 | -:16 | A4:16");
    s.done()
}

/// The end: the tree shines, and the whole orchestra stands up. In the middle everything goes up a step.
fn christmas() -> Song {
    let mut s = Score::new("Merry Christmas", 160.0, 12, 48, 0.75);
    let (violins, horns, music_box, choir) = (s.seat("Violins", Strings, 0.62, -0.35), s.seat("Horns", Horns, 0.52, 0.3), s.seat("Music box", MusicBox, 0.55, 0.2), s.seat("Choir", Choir, 0.36, 0.0));
    let (church, pah, bass, drums) = (s.seat("Church bells", Bells, 0.26, -0.4), s.seat("Strings", Strings, 0.3, 0.3), s.seat("Basses", Strings, 0.66, 0.0), s.seat("Drums", Drums, 0.46, 0.0));
    let high = "D A G D | Em D A D | D A Bm D | G D A D";
    let middle = "F F C C | G7 G7 C C7 | F Fm C Am | Dm G7 A7 A7";
    for (at, chords, up) in [(0, UNDER, 0), (32, high, 2)] {
        s.tune(violins, at, up, TUNE);
        s.tune(music_box, at, 12 + up, TUNE);
        s.tune(horns, at, up - 12, TUNE);
        s.chords(choir, at, "E4", chords, "*:12");
        s.chords(pah, at, "E4", chords, "-:4 *:3 -:1 *:3 -:1");
        s.chords(bass, at, "D2", chords, "b:7 -:1 f:3 -:1");
        s.chords(church, at, "C4", chords, "b:12");
        s.beat(drums, at, 1, "C...m...m...");
        s.beat(drums, at + 1, 7, "B..jm..jm..j");
        s.beat(drums, at + 8, 1, "C...m...m...");
        s.beat(drums, at + 9, 7, "B..jm..jm.mj");
    }
    s.tune(
        horns,
        16,
        0,
        "A4:4 C5:4 F5:4 | A5:8 G5:4 | G5:4 E5:4 C5:4 | E5:12 | D5:4 F5:4 B5:4 | A5:8 G5:4 | G5:4 A5:4 G5:4 | E5:8 Bb4:4 | \
         A4:4 C5:4 F5:4 | Ab5:8 F5:4 | G5:4 E5:4 C5:4 | C5:4 E5:4 A5:4 | A5:4 F5:4 D5:4 | B4:4 D5:4 F5:4 | E5:12 | A4:4 C#5:4 E5:4",
    );
    s.chords(violins, 16, "C5", middle, ROLL);
    s.chords(choir, 16, "E4", middle, "*:12");
    s.chords(pah, 16, "E4", middle, "-:4 *:3 -:1 *:3 -:1");
    s.chords(bass, 16, "D2", middle, "b:7 -:1 f:3 -:1");
    s.beat(drums, 16, 14, "j...j...j...");
    s.beat(drums, 30, 2, "m.m.m.m.m.m.mmmmmmmmmmmm");
    s.done()
}

/// Carol sings at home: "Snow on the roof, snow on the lake, a light in the window for everyone's sake."
fn carol() -> Song {
    let mut s = Score::new("Carol's Song", 112.0, 12, 32, 0.5);
    let (voice, second, music_box) = (s.seat("Carol", Choir, 0.75, -0.05), s.seat("Second voice", Choir, 0.42, 0.3), s.seat("Music box", MusicBox, 0.35, 0.4));
    let (piano, pad, bass) = (s.seat("Piano", Piano, 0.55, -0.25), s.seat("Soft strings", Strings, 0.22, 0.2), s.seat("Piano, left hand", Piano, 0.55, -0.1));
    let chords = "G G C C | Em G Am D7 | G G7 C Cm | G Em D7 G";
    let tune = "D5:4 B4:4 C5:4 | D5:12 | E5:4 C5:4 D5:4 | E5:12 | G5:4 F#5:4 E5:4 | D5:8 B4:4 | C5:4 B4:4 A4:4 | A4:8 -:4 | \
        D5:4 B4:4 C5:4 | D5:8 F5:4 | E5:4 C5:4 D5:4 | Eb5:8 -:4 | D5:4 G5:4 B5:4 | B5:8 G5:4 | A5:4 G5:4 F#5:4 | G5:8 -:4";
    for at in [0, 16] {
        s.chords(piano, at, "B3", chords, "-:2 0:2 1:2 2:2 1:2 0:2");
        s.chords(bass, at, "G2", chords, "b:12");
        s.tune(voice, at, 0, tune);
    }
    s.chords(pad, 8, "G3", "G G7 C Cm G Em D7 G | G G C C Em G Am D7 | G G7 C Cm G Em D7 G", "*:12");
    s.tune(second, 16, 0, "B4:4 G4:4 A4:4 | B4:12 | C5:4 G4:4 G4:4 | C5:12 | B4:12 | B4:8 G4:4 | E4:12 | F#4:8 -:4 | B4:4 G4:4 A4:4 | B4:12 | C5:4 G4:4 G4:4 | C5:8 -:4 | B4:4 D5:4 G5:4 | G5:8 E5:4 | F#5:4 E5:4 D5:4 | D5:8 -:4");
    s.tune(music_box, 7, 0, "-:4 F#5:4 A5:4 | -:12 | -:12 | -:12 | -:4 G5:4 C6:4 | -:12 | -:12 | -:12 | -:4 B5:2 D6:2 G6:4");
    s.tune(music_box, 23, 0, "-:4 F#5:4 A5:4 | -:12 | -:12 | -:12 | -:4 G5:4 C6:4 | -:12 | -:12 | -:12 | -:4 B5:2 D6:2 G6:4");
    s.done()
}

pub fn songs() -> Vec<Song> {
    vec![title(), village(), fireside(), carol(), workshop(), presents(), gingerbread(), witch(), lake(), road(), halls(), general(), storm(), christmas()]
}

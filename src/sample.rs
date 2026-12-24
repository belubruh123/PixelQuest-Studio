//! Built-in content: songs, the starter template, and the sample game "Mossbrook"
//! (made with the same building blocks the editor uses).

use crate::behaviors;
use crate::build::{self, HUT};
use crate::pack;
use crate::project::*;
use crate::screens;
use crate::story::*;

// ---------------------------------------------------------------------------
// Music helpers
// ---------------------------------------------------------------------------

pub fn note_num(s: &str) -> Option<u8> {
    let b = s.as_bytes();
    let base = match b.first()?.to_ascii_uppercase() {
        b'C' => 0,
        b'D' => 2,
        b'E' => 4,
        b'F' => 5,
        b'G' => 7,
        b'A' => 9,
        b'B' => 11,
        _ => return None,
    };
    let mut semi = base as i32;
    let mut i = 1;
    match b.get(1) {
        Some(b'#') => {
            semi += 1;
            i = 2
        }
        Some(b'b') => {
            semi -= 1;
            i = 2
        }
        _ => {}
    }
    let oct: i32 = s.get(i..)?.parse().ok()?;
    Some((12 * (oct + 1) + semi).clamp(0, 127) as u8)
}

/// "C5:2 E5:2 -:4" -> notes. "-" is a rest. Length is in steps (16 steps = 1 bar).
pub fn seq(s: &str) -> Vec<Note> {
    let mut step = 0;
    let mut out = vec![];
    for tok in s.split_whitespace() {
        let (n, l) = tok.split_once(':').unwrap_or((tok, "1"));
        let len: u32 = l.parse().unwrap_or(1);
        if n != "-" {
            if let Some(p) = note_num(n) {
                out.push(Note { step, len, pitch: p });
            }
        }
        step += len;
    }
    out
}

pub fn track(name: &str, inst: Instrument, volume: f32, notes: Vec<Note>) -> Track {
    Track { name: name.into(), inst, volume, notes, ..Default::default() }
}

/// Simple drum pattern: per bar, a string of 16 chars. k=kick s=snare h=hat o=open hat c=clap t=tom.
pub fn drums(bars: &[&str]) -> Vec<Note> {
    let mut out = vec![];
    for (b, pat) in bars.iter().enumerate() {
        for (i, ch) in pat.chars().enumerate() {
            let d = match ch {
                'k' => 0,
                's' => 1,
                'h' => 2,
                'o' => 3,
                'c' => 4,
                't' => 5,
                _ => continue,
            };
            out.push(Note { step: (b * 16 + i) as u32, len: 1, pitch: d });
        }
    }
    out
}

fn chord_stabs(chords: &[&str], offsets: &[u32], len: u32) -> Vec<Note> {
    let mut out = vec![];
    for (b, c) in chords.iter().enumerate() {
        let tones: &[u8] = match *c {
            "C" => &[64, 67],
            "F" => &[65, 69],
            "G" => &[62, 67],
            "Am" => &[64, 69],
            "Dm" => &[62, 65],
            "E" => &[64, 68],
            _ => &[],
        };
        for off in offsets {
            for t in tones {
                out.push(Note { step: b as u32 * 16 + off, len, pitch: *t });
            }
        }
    }
    out
}

fn arps(roots: &[&str]) -> Vec<Note> {
    let mut out = vec![];
    for (b, r) in roots.iter().enumerate() {
        let Some(root) = note_num(r) else { continue };
        for (i, off) in [0u8, 7, 12, 7].iter().enumerate() {
            out.push(Note { step: b as u32 * 16 + i as u32 * 4, len: 4, pitch: root + off });
        }
    }
    out
}

pub fn default_songs() -> Vec<Song> {
    let town = Song {
        name: "Town Theme".into(),
        bpm: 132.0,
        length: 128,
        tracks: vec![
            track(
                "Melody",
                Instrument::Square,
                0.55,
                seq("C5:2 E5:2 G5:2 E5:2 F5:2 A5:2 G5:4  E5:2 G5:2 C6:4 B5:2 A5:2 G5:4  \
                     A5:2 G5:2 F5:2 E5:2 D5:2 E5:2 F5:4  E5:2 D5:2 C5:2 D5:2 E5:8  \
                     C5:2 E5:2 G5:2 E5:2 F5:2 A5:2 C6:4  B5:2 A5:2 G5:2 F5:2 E5:4 G5:4  \
                     F5:2 E5:2 D5:2 C5:2 D5:4 B4:4  C5:12 -:4"),
            ),
            track("Chords", Instrument::Pulse, 0.3, chord_stabs(&["C", "C", "F", "C", "C", "Am", "F", "C"], &[2, 6, 10, 14], 2)),
            track(
                "Bass",
                Instrument::Triangle,
                0.8,
                seq("C3:4 G3:4 C3:4 G3:4  C3:4 G3:4 E3:4 G3:4  F3:4 C4:4 F3:4 C4:4  C3:4 G3:4 C3:4 G3:4  \
                     C3:4 G3:4 C3:4 G3:4  A2:4 E3:4 C3:4 G3:4  F3:4 C4:4 G3:4 D4:4  C3:4 G3:4 C3:8"),
            ),
            track(
                "Drums",
                Instrument::Drums,
                0.55,
                drums(&[
                    "k.h.s.h.k.h.s.h.",
                    "k.h.s.h.k.h.s.h.",
                    "k.h.s.h.k.h.s.h.",
                    "k.h.s.h.k.k.s.hh",
                    "k.h.s.h.k.h.s.h.",
                    "k.h.s.h.k.h.s.h.",
                    "k.h.s.h.k.h.s.s.",
                    "k...s...k...o...",
                ]),
            ),
        ],
        ..Default::default()
    };
    let home = Song {
        name: "Home".into(),
        bpm: 96.0,
        length: 128,
        tracks: vec![
            track(
                "Melody",
                Instrument::Sine,
                0.7,
                seq("E5:4 G5:4 C5:6 D5:2  E5:4 D5:4 C5:8  A4:4 C5:4 F5:6 E5:2  D5:4 B4:4 G4:8  \
                     E5:4 G5:4 C6:6 B5:2  A5:4 G5:4 E5:8  F5:4 E5:4 D5:4 B4:4  C5:12 -:4"),
            ),
            track("Arp", Instrument::Triangle, 0.75, arps(&["C3", "C3", "F3", "G3", "C3", "A2", "F3", "C3"])),
            track("Pad", Instrument::Thin, 0.18, chord_stabs(&["C", "C", "F", "G", "C", "Am", "F", "C"], &[0, 8], 8)),
        ],
        ..Default::default()
    };
    let melody = seq(
        "A4:4 C5:4 E5:4 D5:4  C5:4 B4:4 A4:8  F4:4 A4:4 C5:4 B4:4  G#4:4 B4:4 E5:8  \
         A4:4 C5:4 E5:4 A5:4  G5:4 F5:4 E5:8  D5:4 C5:4 B4:4 G#4:4  A4:12 -:4",
    );
    let echo: Vec<Note> = melody.iter().map(|n| Note { step: (n.step + 3) % 128, len: n.len.min(3), pitch: n.pitch.saturating_sub(12) }).collect();
    let forest = Song {
        name: "Forest".into(),
        bpm: 100.0,
        length: 128,
        tracks: vec![
            track("Melody", Instrument::Thin, 0.5, melody),
            track("Echo", Instrument::Sine, 0.25, echo),
            track("Bass", Instrument::Triangle, 0.8, seq("A2:8 E3:8  A2:8 E3:8  F2:8 C3:8  E2:8 B2:8  A2:8 E3:8  C3:8 G3:8  D3:8 E3:8  A2:16")),
            track(
                "Drums",
                Instrument::Drums,
                0.4,
                drums(&[
                    "k.......h.......",
                    "k.......h.......",
                    "k.......h.......",
                    "k.......h...t.t.",
                    "k.......h.......",
                    "k.......h.......",
                    "k.......h.......",
                    "k.......h...t...",
                ]),
            ),
        ],
        ..Default::default()
    };
    vec![town, home, forest]
}

// ---------------------------------------------------------------------------
// Map helpers
// ---------------------------------------------------------------------------

/// Paint a map from text. Each character maps to tile names; each tile goes on its natural layer.
pub fn paint(proj: &Project, map: &mut Map, rows: &[&str], legend: &[(char, &[&str])]) {
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            if x >= map.w || y >= map.h {
                continue;
            }
            let Some((_, names)) = legend.iter().find(|(c, _)| *c == ch) else { continue };
            let i = y * map.w + x;
            for name in names.iter() {
                if let Some(t) = proj.tile_index(name) {
                    let layer = proj.tiles[t].auto_layer();
                    map.layer_mut(layer)[i] = t as i32;
                }
            }
        }
    }
}

pub fn place(map: &mut Map, behavior: &str, name: &str, x: i32, y: i32, params: &[(&str, &str)]) -> usize {
    let b = behaviors::get(behavior);
    let mut o = Object {
        name: name.into(),
        x,
        y,
        sprite: b.default_sprite.into(),
        solid: b.solid,
        behavior: behavior.into(),
        params: behaviors::default_params(behavior),
        ..Default::default()
    };
    for (k, v) in params {
        o.params.insert(k.to_string(), v.to_string());
    }
    map.add_object(o)
}

const OUTDOOR: &[(char, &[&str])] = &[
    ('.', &["Grass"]),
    (',', &["Grass Tufts"]),
    ('*', &["Grass"]),
    ('"', &["Grass", "Tall Grass"]),
    ('=', &["Path"]),
    ('p', &["Plaza"]),
    ('T', &["Meadow"]),
    ('w', &["Water"]),
    ('b', &["Bridge"]),
    ('r', &["Grass", "Rock"]),
    (':', &["Meadow"]),
    ('m', &["Meadow", "Mushrooms"]),
    ('-', &["Forest Floor"]),
];

const FLOWERS: [&str; 4] = ["Poppies", "Tulips", "Daisies", "Bluebells"];
const BIG_TREES: [&str; 4] = ["Great Oak", "Great Oak", "Pine", "Great Oak"];
const SMALL_TREES: [&str; 2] = ["Oak", "Birch"];

pub fn base_project(title: &str) -> Project {
    let mut p = Project {
        version: 4,
        settings: Settings { title: title.into(), ..Default::default() },
        tiles: build::tiles(),
        maps: vec![],
        songs: default_songs(),
        game_script: String::new(),
        ..Default::default()
    };
    build::sprites(&mut p);
    p.settings.player_sprite = "Hero".into();
    p
}

// ---------------------------------------------------------------------------
// Starter template (what "New Project" gives you)
// ---------------------------------------------------------------------------

pub fn starter_project(title: &str) -> Project {
    let mut p = base_project(title);
    let mut m = Map::new("Town", 20, 18, 0);
    m.camera = CameraMode::Screen;
    m.music = "Town Theme".into();
    let rows = [
        "T.......TTTTTTTTTTTT",
        "T.......TTTTTTTTTTTT",
        "T.............,....T",
        "T.............*....T",
        "T...........*...*..T",
        "T..................T",
        "T...=..............T",
        "T...=========......T",
        "T...........=...*..T",
        "T..*........=......T",
        "T........*..=......T",
        "T..,........=......T",
        "T...........=......T",
        "T..wwww.....=..*...T",
        "T.wwwwww....====...T",
        "T.wwwwww...........T",
        "T..wwww......*.....T",
        "TTTTTTTTTTTTTTTTTTTT",
    ];
    paint(&p, &mut m, &rows, OUTDOOR);
    place(&mut m, "sign", "Sign", 8, 6, &[("text", "Welcome to your game!\nTip: in the editor, click a person or sign to change what it says.")]);
    let v = place(&mut m, "talk", "Villager", 12, 8, &[("lines", "Hi! I'm a villager.\nSelect me in the Map editor to change what I say!"), ("after", "Try pressing Play after you change me!")]);
    m.objects[v].movement = MoveKind::Wander;
    place(&mut m, "chest", "Chest", 17, 3, &[("item", "Gold"), ("amount", "10")]);
    let locked = place(&mut m, "sign", "Locked Door", 4, 5, &[("text", "The door is locked.\n(Make a new map, then put a Door object here to go inside!)")]);
    m.objects[locked].sprite = String::new(); // invisible: the door of the house shows through
    let girl = place(&mut m, "chat", "Girl", 8, 11, &[("dialog", "Girl Chat")]);
    m.objects[girl].sprite = "Girl".into();
    m.spots.push(Spot { name: "Pond".into(), x: 8, y: 14 });
    p.dialogs.push(DialogTree {
        name: "Girl Chat".into(),
        nodes: vec![
            DNode {
                id: 1,
                label: "Start".into(),
                text: "Hi! Do you want an apple?".into(),
                choices: vec![
                    DChoice { text: "Yes, please!".into(), acts: vec![Act::new(ActKind::Give, "Apple")], next: 2, ..Default::default() },
                    DChoice { text: "No, thanks".into(), next: 3, ..Default::default() },
                ],
                ..Default::default()
            },
            DNode { id: 2, label: "Yes".into(), text: "Here you go!\n(Change this talk in Story > Dialogs.)".into(), ..Default::default() },
            DNode { id: 3, label: "No".into(), text: "Okay! Come back if you get hungry.".into(), ..Default::default() },
        ],
        next_id: 4,
    });
    p.settings.start_map = "Town".into();
    p.settings.start_x = 6;
    p.settings.start_y = 8;
    p.maps.push(m);
    build::scatter(&mut p, 0, &rows, '*', &FLOWERS);
    build::forest(&mut p, 0, &rows, 'T', &BIG_TREES, &SMALL_TREES);
    build::put_all(&mut p, 0, &[
        ("Cottage", 2, 0), ("Street Lamp", 8, 3), ("Apple Tree", 4, 8), ("Roofed Well", 15, 11), ("Cherry Tree", 13, 4),
        ("Lily Pads", 3, 14), ("Cattails", 7, 13), ("Reeds", 2, 13), ("Blue Berry Bush", 9, 14), ("Mossy Boulder", 16, 8),
    ]);
    p.screens.push(screens::default_pause(&p.settings));
    p.screens.push(screens::default_hud(&p.settings));
    p.settings.pause_screen = "Pause".into();
    p.settings.hud_screen = "HUD".into();
    crate::items::collect(&mut p);
    p
}

/// An empty project: art and music, plus one blank grass map.
pub fn empty_project(title: &str) -> Project {
    let mut p = base_project(title);
    let m = Map::new("Map 1", 20, 18, 0);
    p.settings.start_map = "Map 1".into();
    p.settings.start_x = 9;
    p.settings.start_y = 8;
    p.maps.push(m);
    crate::items::collect(&mut p);
    p
}

// ---------------------------------------------------------------------------
// Sample game: Mossbrook
// ---------------------------------------------------------------------------

pub fn mossbrook() -> Project {
    let mut p = base_project("Mossbrook");
    // The quest item and the people with a look of their own.
    for (name, piece) in [("Moonstone", "Crystal Ball"), ("Zola", "Swamp Witch"), ("Bram", "Baker"), ("Rowan", "Hermit")] {
        build::cast(&mut p, name, piece);
    }

    // ---- Home ----
    let mut home = Map::new("Home", 10, 9, 0);
    home.music = "Home".into();
    // The bed is a piece of furniture of 2 x 3 squares: you can lie down from the side.
    for y in [3, 4] {
        let bed = place(&mut home, "bed", "Bed", 7, y, &[]);
        home.objects[bed].sprite = String::new();
    }
    place(&mut home, "chest", "Chest", 1, 2, &[("item", "Gold"), ("amount", "10")]);
    let b = place(&mut home, "sign", "Bookshelf", 2, 2, &[("text", "A book: \"Coding for Heroes\".\nChapter 1: Every great adventure starts with say(\"Hello!\")")]);
    home.objects[b].sprite = String::new();
    let mom = place(&mut home, "custom", "Mom", 5, 5, &[]);
    home.objects[mom].sprite = "Mom".into();
    home.objects[mom].movement = MoveKind::Look;
    home.objects[mom].script = r#"// Mom gets the adventure started.
interact() {
  facePlayer()
  if (!marked()) {
    say("Good morning, sleepyhead!")
    say("Today is the Lantern Festival! The Mayor was looking for you.")
    say("He's by the fountain. Oh, and grab your pocket money from the chest!")
    mark()
  } else if (count("Gold") == 0 && !get("quest_started")) {
    say("Don't forget the chest in the corner, dear.")
  } else {
    say("Go on, the Mayor is waiting by the fountain!")
  }
}
"#
    .into();
    place(&mut home, "door", "Front Door", 4, 8, &[("map", "Town"), ("x", "4"), ("y", "8"), ("face", "down")]);

    // ---- Shop ----
    let mut shop = Map::new("Shop", 10, 9, 0);
    shop.music = "Home".into();
    place(&mut shop, "shop", "Shopkeeper", 2, 2, &[("greeting", "Welcome to the Mossbrook Shop!")]);
    let c = place(&mut shop, "talk", "Bram", 6, 5, &[("lines", "The apples here are the best in the valley!\nLittle Pip eats about ten a day.")]);
    shop.objects[c].sprite = "Bram".into();
    shop.objects[c].movement = MoveKind::Wander;
    shop.objects[c].move_range = 2;
    place(&mut shop, "door", "Shop Door", 4, 8, &[("map", "Town"), ("x", "26"), ("y", "8"), ("face", "down")]);

    // ---- Town ----
    let mut town = Map::new("Town", 30, 24, 0);
    town.camera = CameraMode::Follow;
    town.music = "Town Theme".into();
    let town_rows = [
        "TTTTTT........=........TTTTTTT",
        "TTTTTT........=........TTTTTTT",
        "T.............==.............T",
        "T.............==.............T",
        "T.............==.............T",
        "T.............==.............T",
        "T.............==.............T",
        "T..,..........==.............T",
        "T..=========================.T",
        "T..........pppppppp..........T",
        "T..........pppppppp..........T",
        "T..........pppppppp..........T",
        "T..........pppppppp..........T",
        "T..........pppppppp....*.*...T",
        "T..........pppppppp..........T",
        "T.............==.......*.....T",
        "T.wwwww.......==....*.*.*.*..T",
        "T.wwwwww......==.....***.*...T",
        "T.wwwwwww.....==....*.*.**...T",
        "T..wwwwww.....==.....*.*.....T",
        "T...,.........==.............T",
        "T.............==.............T",
        "T.............==.............T",
        "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
    ];
    paint(&p, &mut town, &town_rows, OUTDOOR);
    place(&mut town, "door", "Home Door", 4, 7, &[("map", "Home"), ("x", "4"), ("y", "7"), ("face", "up")]);
    place(&mut town, "door", "Shop Door", 26, 7, &[("map", "Shop"), ("x", "4"), ("y", "7"), ("face", "up")]);
    place(&mut town, "door", "To Whisperwood", 14, 0, &[("map", "Whisperwood"), ("x", "10"), ("y", "16"), ("face", "up")]);
    place(&mut town, "locked", "Forest Gate", 14, 1, &[("key", "Gate Key"), ("locked", "The gate to Whisperwood is locked. I heard little Pip found the key...")]);
    place(&mut town, "sign", "Sign", 12, 7, &[("text", "Welcome to MOSSBROOK!\nNorth: Whisperwood Forest")]);
    place(&mut town, "sign", "Sign", 8, 7, &[("text", "Your house.")]);
    place(&mut town, "sign", "Sign", 21, 7, &[("text", "MOSSBROOK SHOP\nApples - Potions - Smiles")]);
    place(&mut town, "sign", "Sign", 17, 22, &[("text", "The south road is blocked by a fallen tree.")]);
    let gold = place(&mut town, "item", "Gold", 27, 20, &[("item", "Gold"), ("amount", "5")]);
    town.objects[gold].sprite = "Gold".into();
    let mayor = place(&mut town, "custom", "Mayor", 16, 13, &[]);
    town.objects[mayor].sprite = "Mayor".into();
    town.objects[mayor].facing = Dir::Left;
    town.objects[mayor].script = r#"// The Mayor runs the Lantern Festival quest.
interact() {
  facePlayer()
  if (get("festival_done")) {
    say("What a wonderful festival! Thank you, hero.")
    return
  }

  if (has("Moonstone")) {
    say("Is that... the Moonstone? You found it!")
    take("Moonstone")
    emote("heart")
    say("Now the Lantern Festival can begin!")
    set("festival_done", true)
    sound("secret")
    fadeOut()
    wait(0.5)
    fadeIn()
    hop()
    hop("player")
    say("Everyone! The lanterns are lit!")
    theEnd("You saved the Lantern Festival! Thanks for playing Mossbrook.")
    return
  }

  if (!get("quest_started")) {
    say("Ah, there you are! Terrible news...")
    emote("...")
    say("The Moonstone for tonight's Lantern Festival has gone missing!")
    say("Old Rowan lives in Whisperwood, north of town. He might have another.")
    say("The forest gate is locked, but little Pip has the key. Pip loves apples...")
    set("quest_started", true)
    notify("New quest: Find a Moonstone!")
  } else {
    say("Please find a Moonstone! Old Rowan in Whisperwood might help.")
  }
}
"#
    .into();
    let pip = place(
        &mut town,
        "quest",
        "Pip",
        22,
        18,
        &[
            ("want", "Apple"),
            ("ask", "I'm SO hungry...\nIf you bring me an Apple, I'll give you something cool!"),
            ("thanks", "An Apple! Yum yum!\nHere, I found this key by the forest gate."),
            ("reward", "Gate Key"),
            ("amount", "1"),
            ("done", "Did you open the forest gate yet? Say hi to Old Rowan!"),
        ],
    );
    town.objects[pip].sprite = "Kid".into();
    town.objects[pip].movement = MoveKind::Look;
    let lily = place(
        &mut town,
        "talk",
        "Lily",
        9,
        11,
        &[("lines", "Isn't the fountain pretty?\nTonight the whole town lights lanterns around it."), ("after", "I can't wait for the festival!")],
    );
    town.objects[lily].sprite = "Girl".into();
    town.objects[lily].movement = MoveKind::Wander;
    town.objects[lily].move_range = 3;
    let fisher = place(
        &mut town,
        "talk",
        "Finn",
        9,
        19,
        &[("lines", "Shh... the fish are biting.\nThey say the pond was dug by the town's founders.\nTip: press X or Esc to see your items!")],
    );
    town.objects[fisher].sprite = "Fisher".into();
    town.objects[fisher].facing = Dir::Left;
    let cat = place(&mut town, "custom", "Cat", 22, 10, &[]);
    town.objects[cat].sprite = "Cat".into();
    town.objects[cat].movement = MoveKind::Wander;
    town.objects[cat].move_range = 3;
    town.objects[cat].script = r#"// A friendly cat.
interact() {
  facePlayer()
  emote("heart")
  say("Meow!")
  if (chance(30)) {
    say("(The cat purrs happily.)", "")
  }
}
"#
    .into();

    // ---- Whisperwood ----
    let mut forest = Map::new("Whisperwood", 20, 18, 7);
    forest.camera = CameraMode::Screen;
    forest.music = "Forest".into();
    let wood_rows = [
        "TTTTTTTTTTTTTTTTTTTT",
        "TTTTTTTTTTTTTTTTTTTT",
        "T:::::TTT::::::::::T",
        "T:::::::T::::::::::T",
        "T::m:::::::::::::::T",
        "TT:::::--------:*::T",
        "T::::::-:::::m:::::T",
        "T:*::::-:::::::::::T",
        "T::::::-::::::::*:TT",
        "wwwwwwwbwwwwwwwwwwww",
        "wwwwwwwbwwwwwwwwwwww",
        "T::::::-::::::::m::T",
        "T::::::-::TT:::::::T",
        "TT:::::--:TT::*::::T",
        "T:::::::--:::::::::T",
        "T::*:::::--::::::m:T",
        "TT::::::::--:::::TTT",
        "TTTTTTTTTT--TTTTTTTT",
    ];
    let mut wood_legend = OUTDOOR.to_vec();
    wood_legend.push(('*', &["Meadow"][..]));
    wood_legend.reverse();
    paint(&p, &mut forest, &wood_rows, &wood_legend);
    forest.script = r#"// Runs when the player enters the forest.
enter() {
  if (!get("forest_visited")) {
    set("forest_visited", true)
    say("The air in Whisperwood feels... magical.", "")
  }
}
"#
    .into();
    place(&mut forest, "door", "Exit", 10, 17, &[("map", "Town"), ("x", "14"), ("y", "2"), ("face", "down")]);
    place(&mut forest, "door", "Exit", 11, 17, &[("map", "Town"), ("x", "14"), ("y", "2"), ("face", "down")]);
    place(&mut forest, "sign", "Sign", 12, 15, &[("text", "WHISPERWOOD\nOld Rowan's camp: north, across the bridge.")]);
    place(&mut forest, "chest", "Chest", 2, 2, &[("item", "Gold"), ("amount", "15")]);
    place(&mut forest, "item", "Apple", 17, 13, &[("item", "Apple"), ("amount", "1")]);
    place(&mut forest, "trigger", "Mushroom Smell", 3, 13, &[("lines", "Mmm, you smell sweet mushrooms."), ("once", "true")]);
    let fox = place(&mut forest, "talk", "Forest Cat", 14, 13, &[("lines", "Mrrrow?"), ("after", "...purr.")]);
    forest.objects[fox].sprite = "Cat".into();
    forest.objects[fox].movement = MoveKind::Wander;
    let fire = place(&mut forest, "none", "Campfire", 13, 4, &[]);
    forest.objects[fire].sprite = "Campfire".into();
    forest.objects[fire].solid = true;
    let rowan = place(&mut forest, "custom", "Old Rowan", 15, 5, &[]);
    forest.objects[rowan].sprite = "Rowan".into();
    forest.objects[rowan].facing = Dir::Left;
    forest.objects[rowan].script = r#"// Old Rowan asks a riddle before giving the Moonstone.
interact() {
  facePlayer()
  if (marked()) {
    say("Take good care of that Moonstone, young one.")
    return
  }
  if (!get("quest_started")) {
    say("Hmm? A visitor? I'm just enjoying the quiet of the forest.")
    return
  }
  say("A Moonstone for the festival, you say? I have one...")
  say("But first, a riddle!")
  let answer = ask("What has roots nobody sees, and is taller than trees?", "A mountain", "A giant", "A cloud")
  if (answer == "A mountain") {
    emote("!")
    say("Correct! Ho ho, you're a sharp one.")
    give("Moonstone")
    mark()
    say("Hurry back to the Mayor!")
  } else {
    sound("error")
    say("Hmm, no... Think about it and come back.")
  }
}
"#
    .into();

    // ---- Story: spots, a switch that fires an event, a choice dialog, scenes ----
    town.spots.push(Spot { name: "Gate".into(), x: 14, y: 3 });
    town.spots.push(Spot { name: "Fountain".into(), x: 14, y: 13 });
    town.spots.push(Spot { name: "Shop".into(), x: 26, y: 8 });
    place(&mut town, "switch", "Old Lever", 4, 21, &[("event", "lever_pulled"), ("message", "Click! Something rumbled nearby..."), ("once", "true")]);
    let secret = place(&mut town, "chest", "Secret Chest", 6, 21, &[("item", "Potion"), ("amount", "1")]);
    town.objects[secret].show_when = "lever_pulled".into();
    let zola = place(&mut town, "chat", "Zola", 20, 11, &[("dialog", "Zola")]);
    town.objects[zola].sprite = "Zola".into();
    town.objects[zola].facing = Dir::Left;
    p.events.push("lever_pulled".into());
    p.dialogs.push(DialogTree {
        name: "Zola".into(),
        nodes: vec![
            DNode {
                id: 1,
                label: "Start".into(),
                speaker: "Zola".into(),
                text: "Welcome, traveler...\nWhat do you seek?".into(),
                choices: vec![
                    DChoice { text: "My fortune".into(), acts: vec![Act::new(ActKind::Function, "tell_fortune")], next: 0, ..Default::default() },
                    DChoice { text: "A town tour".into(), acts: vec![Act::new(ActKind::Scene, "Town Tour")], next: 0, ..Default::default() },
                    DChoice {
                        text: "Something to eat".into(),
                        show_if: Cond { kind: CondKind::NoItem, name: "Apple".into() },
                        acts: vec![Act::new(ActKind::Give, "Apple")],
                        next: 2,
                        ..Default::default()
                    },
                    DChoice { text: "Nothing".into(), next: 3, ..Default::default() },
                ],
                ..Default::default()
            },
            DNode { id: 2, label: "Apple".into(), speaker: "Zola".into(), text: "Take this apple.\nSomeone in town may want it more than you...".into(), ..Default::default() },
            DNode { id: 3, label: "Bye".into(), speaker: "Zola".into(), text: "The stars will wait for you.".into(), ..Default::default() },
        ],
        next_id: 4,
    });
    p.scenes.push(Scene {
        name: "Town Tour".into(),
        map: "Town".into(),
        hide_player: false,
        bars: true,
        cam_x: 20.5,
        cam_y: 10.5,
        after: SceneAfter::Return,
        steps: vec![
            Step { kind: StepKind::Camera, x: 14.5, y: 4.5, secs: 2.5, wait: true, ..Default::default() },
            Step { kind: StepKind::Say, who: "Zola".into(), text: "North is the gate to Whisperwood.\nAn old hermit lives in that forest...".into(), wait: true, ..Default::default() },
            Step { kind: StepKind::Camera, x: 25.5, y: 6.5, secs: 2.0, wait: true, ..Default::default() },
            Step { kind: StepKind::Say, who: "Zola".into(), text: "And there is the shop.\nApples, potions... and smiles.".into(), wait: true, ..Default::default() },
            Step { kind: StepKind::Camera, x: 20.5, y: 10.5, secs: 1.5, wait: true, ..Default::default() },
        ],
        ..Default::default()
    });

    // ---- The opening: a tall stage map the camera slides down ----
    let mut stage = Map::new("Opening", 10, 27, 0);
    stage.music = "Town Theme".into();
    let stage_rows = [
        "TTTTTTTTTT",
        "TTTTTTTTTT",
        "TT:m:::TTT",
        "T::::m::TT",
        "T::m::-::T",
        "T:::::-::T",
        "T:*:::-::T",
        "T.....-.*T",
        "wwwwwwbwww",
        "wwwwwwbwww",
        "T.,...=..T",
        "T.....=..T",
        "T*....=.*T",
        "T.....=..T",
        "T.....=..T",
        "......=..T",
        "......=..T",
        "......=..T",
        "......=..T",
        "......=..T",
        "......=..T",
        "T.======.T",
        "T.pppppp.T",
        "T.pppppp.T",
        "T.pppppp.T",
        "T.pppppp.T",
        "TTTTTTTTTT",
    ];
    paint(&p, &mut stage, &stage_rows, OUTDOOR);
    let sm = place(&mut stage, "none", "Mayor", 7, 23, &[]);
    stage.objects[sm].sprite = "Mayor".into();
    stage.objects[sm].facing = Dir::Left;
    let sl = place(&mut stage, "none", "Lily", 2, 23, &[]);
    stage.objects[sl].sprite = "Girl".into();
    stage.objects[sl].facing = Dir::Right;
    p.scenes.push(Scene {
        name: "Opening".into(),
        map: "Opening".into(),
        hide_player: true,
        bars: true,
        cam_x: 5.0,
        cam_y: 4.5,
        after: SceneAfter::Return,
        steps: vec![
            Step { kind: StepKind::Title, text: "MOSSBROOK".into(), secs: 2.5, wait: true, ..Default::default() },
            Step { kind: StepKind::Camera, x: 5.0, y: 22.5, secs: 7.0, wait: true, ..Default::default() },
            Step { kind: StepKind::Walk, who: "Mayor".into(), x: 6.0, y: 22.0, wait: true, ..Default::default() },
            Step { kind: StepKind::Emote, who: "Mayor".into(), name: "!".into(), wait: true, ..Default::default() },
            Step { kind: StepKind::Say, who: "Mayor".into(), text: "Tonight is the Lantern Festival!\nBut... where is the Moonstone?".into(), wait: true, ..Default::default() },
            Step { kind: StepKind::Emote, who: "Lily".into(), name: "?".into(), wait: true, ..Default::default() },
            Step { kind: StepKind::Say, who: "Lily".into(), text: "Without it, the lanterns won't shine...".into(), wait: true, ..Default::default() },
            Step { kind: StepKind::Wait, secs: 0.5, wait: true, ..Default::default() },
        ],
        ..Default::default()
    });
    p.settings.intro_scene = "Opening".into();

    p.maps = vec![home, town, shop, forest, stage];
    build::room(&mut p, 0, "Home", &HUT, &[("Round Rug", 3, 4), ("Cozy Bed", 7, 2), ("Bookshelf", 2, 1), ("Fireplace", 4, 0), ("Round Table with Meal", 7, 6), ("Potted Fern", 1, 6), ("Woven Doormat", 4, 8)]);
    build::scatter(&mut p, 1, &town_rows, '*', &FLOWERS);
    build::forest(&mut p, 1, &town_rows, 'T', &BIG_TREES, &SMALL_TREES);
    build::put_all(&mut p, 1, &[
        ("Field Stone Wall", 6, 0), ("Field Stone Wall", 8, 0), ("Field Stone Wall", 10, 0), ("Wall Pillar", 12, -1), ("Wall Pillar", 15, -1), ("Field Stone Wall", 17, 0), ("Field Stone Wall", 19, 0), ("Field Stone Wall", 21, 0),
        ("Cottage", 2, 2), ("General Shop", 22, 1), ("Dovecote", 8, 2), ("Hand Cart", 17, 5), ("Stone Fountain", 13, 9),
        ("Street Lamp", 9, 6), ("Street Lamp", 19, 6), ("Street Lamp", 9, 12), ("Street Lamp", 19, 12), ("Cherry Tree", 22, 11),
        ("Picket Fence", 2, 9), ("Picket Fence", 4, 9), ("Picket Fence", 6, 9), ("Carrot Bed", 2, 11), ("Carrot Bed", 4, 11), ("Cabbage", 2, 13), ("Cabbage", 3, 13), ("Cabbage", 2, 14), ("Cabbage", 3, 14), ("Pumpkin Patch", 5, 13),
        ("Great Oak", 10, 18), ("Fallen Trunk", 13, 21), ("Blue Berry Bush", 20, 20), ("Blue Berry Bush", 25, 20), ("Mossy Boulder", 26, 18), ("Lily Pads", 3, 17), ("Lily Pads", 5, 18), ("Cattails", 2, 15), ("Reeds", 7, 16),
    ]);
    build::room(&mut p, 2, "Home", &HUT, &[("Wide Rug", 4, 4), ("Shop Counter", 1, 3), ("Kitchen Shelf with Pots", 3, 0), ("Display Case", 7, 1), ("Grandfather Clock", 5, 0), ("Barrel", 1, 7), ("Grain Sack", 2, 7), ("Apple Basket", 8, 7), ("Crate", 8, 6), ("Woven Doormat", 4, 8)]);
    build::scatter(&mut p, 3, &wood_rows, '*', &["Bluebells", "Fern", "Tall Grass"]);
    build::forest(&mut p, 3, &wood_rows, 'T', &["Great Oak", "Weeping Willow", "Great Oak", "Pine", "Hollow Face Tree"], &SMALL_TREES);
    build::put_all(&mut p, 3, &[("Striped Tent", 14, 0), ("Giant Mushroom Tree", 9, 1), ("Mushroom Ring", 2, 12), ("Fallen Trunk", 12, 15), ("Rocks In Water", 15, 9), ("Lily Pads", 2, 9), ("Lily Pads", 11, 9), ("Cattails", 5, 9), ("Fern", 4, 4), ("Carved Standing Stone", 2, 5), ("Mossy Boulder", 15, 11)]);
    build::scatter(&mut p, 4, &stage_rows, '*', &FLOWERS);
    build::forest(&mut p, 4, &stage_rows, 'T', &BIG_TREES, &SMALL_TREES);
    build::put_all(&mut p, 4, &[("Cottage", 0, 15), ("Street Lamp", 7, 17), ("Stone Fountain", 3, 22), ("Lily Pads", 2, 8), ("Mossy Stone", 2, 10)]);
    pack::tidy(&mut p);
    for s in ["Campfire"] {
        build::cast(&mut p, s, s);
    }
    p.settings.start_map = "Home".into();
    p.settings.start_x = 6;
    p.settings.start_y = 3;
    p.settings.start_facing = Dir::Down;
    p.settings.show_hearts = true;
    p.settings.max_hp = 6;
    p.screens.push(screens::default_pause(&p.settings));
    p.screens.push(screens::default_hud(&p.settings));
    p.settings.title_place = "Town: Fountain".into();
    p.settings.pause_screen = "Pause".into();
    p.settings.hud_screen = "HUD".into();
    p.game_script = r#"// The game script runs first. Functions here can be used by every object!
startGame() {
  say("Mossbrook. The morning of the Lantern Festival...", "")
}

// Zola's dialog runs this when you choose "My fortune" (see Story > Dialogs).
function tellFortune() {
  let fortunes = [
    "I see... a shiny stone, deep in the woods.",
    "A small friend will trade a key for something sweet.",
    "Pull the old lever by the south road...",
  ]
  say(fortunes[random(fortunes.length) - 1], "Zola")
}
"#
    .into();
    crate::items::collect(&mut p);
    p
}

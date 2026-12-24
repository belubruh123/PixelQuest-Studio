//! Story tools: scenes (cutscenes), dialogs with choices, actions and conditions.
//!
//! Scenes and dialogs are stored as simple data that the editor shows as cards.
//! When a game starts they are turned into JavaScript, so they run exactly like
//! hand-written scripts (Advanced mode can show that code to learn from).

use crate::js::{self, text};
use crate::project::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt::Write as _;

/// A number for code (no "NaN", short when whole).
pub fn short_num(v: f32) -> String {
    let v = if v.is_finite() { v } else { 0.0 };
    if v.fract() == 0.0 {
        format!("{}", v as i64)
    } else {
        format!("{:.2}", v).trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

// ---------------------------------------------------------------------------
// Conditions
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CondKind {
    #[default]
    Always,
    Event,
    NotEvent,
    HasItem,
    NoItem,
    Memory,
    NotMemory,
}

impl CondKind {
    pub const ALL: [CondKind; 7] =
        [CondKind::Always, CondKind::Event, CondKind::NotEvent, CondKind::HasItem, CondKind::NoItem, CondKind::Memory, CondKind::NotMemory];
    pub fn label(self) -> &'static str {
        match self {
            CondKind::Always => "Always",
            CondKind::Event => "Only if event happened",
            CondKind::NotEvent => "Only if event did NOT happen",
            CondKind::HasItem => "Only if player has item",
            CondKind::NoItem => "Only if player does NOT have item",
            CondKind::Memory => "Only if memory is true",
            CondKind::NotMemory => "Only if memory is false",
        }
    }
}

/// "Only show this if ..." used by choices and screen parts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Cond {
    pub kind: CondKind,
    pub name: String,
}

impl Cond {
    pub fn is_always(&self) -> bool {
        self.kind == CondKind::Always || self.name.trim().is_empty()
    }
    pub fn code(&self) -> String {
        if self.is_always() {
            return "true".into();
        }
        let n = text(self.name.trim());
        match self.kind {
            CondKind::Always => "true".into(),
            CondKind::Event => format!("happened({n})"),
            CondKind::NotEvent => format!("!happened({n})"),
            CondKind::HasItem => format!("has({n})"),
            CondKind::NoItem => format!("!has({n})"),
            CondKind::Memory => format!("get({n})"),
            CondKind::NotMemory => format!("!get({n})"),
        }
    }
}

/// Lines somebody wrote themselves, as a part of a bigger script. With a mistake in them only
/// they don't work, not the whole conversation.
fn own_code(code: &str) -> String {
    match js::compile(code, js::Mode::Lines) {
        Ok(_) => format!("{{\n{}\n}}", code.trim_end()),
        Err(_) if js::looks_old(code) => format!("__lua({})", text(code)), // from an old project
        Err(e) => format!("throw {}", text(&format!("There is a mistake in line {} of the code: {}", e.line, e.msg))),
    }
}

// ---------------------------------------------------------------------------
// Actions ("then do this")
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ActKind {
    #[default]
    Fire,
    Unfire,
    Give,
    Take,
    SetMemory,
    AddMemory,
    Scene,
    Screen,
    CloseScreen,
    Function,
    Code,
    Sound,
    Music,
    Heal,
    Save,
    Warp,
    Title,
}

impl ActKind {
    pub const ALL: [ActKind; 17] = [
        ActKind::Fire,
        ActKind::Unfire,
        ActKind::Give,
        ActKind::Take,
        ActKind::SetMemory,
        ActKind::AddMemory,
        ActKind::Scene,
        ActKind::Screen,
        ActKind::CloseScreen,
        ActKind::Function,
        ActKind::Code,
        ActKind::Sound,
        ActKind::Music,
        ActKind::Heal,
        ActKind::Save,
        ActKind::Warp,
        ActKind::Title,
    ];
    pub fn label(self) -> &'static str {
        match self {
            ActKind::Fire => "⚡ Fire an event",
            ActKind::Unfire => "⚡ Undo an event",
            ActKind::Give => "🎒 Give an item",
            ActKind::Take => "🎒 Take an item",
            ActKind::SetMemory => "📌 Remember (set to true)",
            ActKind::AddMemory => "📌 Add to a number",
            ActKind::Scene => "🎬 Play a scene",
            ActKind::Screen => "🖼 Open a screen",
            ActKind::CloseScreen => "🖼 Close this screen",
            ActKind::Function => "📜 Run a function",
            ActKind::Code => "📜 Run some code",
            ActKind::Sound => "🔊 Play a sound",
            ActKind::Music => "🎵 Change the music",
            ActKind::Heal => "❤ Heal the player",
            ActKind::Save => "💾 Save the game",
            ActKind::Warp => "🚪 Go to a map",
            ActKind::Title => "🏠 Back to the title screen",
        }
    }
    /// What the `name` field means for this action ("" = not used).
    pub fn name_label(self) -> &'static str {
        match self {
            ActKind::Fire | ActKind::Unfire => "Event",
            ActKind::Give | ActKind::Take => "Item",
            ActKind::SetMemory | ActKind::AddMemory => "Memory name",
            ActKind::Scene => "Scene",
            ActKind::Screen => "Screen",
            ActKind::Function => "Function name",
            ActKind::Sound => "Sound",
            ActKind::Music => "Song",
            ActKind::Warp => "Map",
            _ => "",
        }
    }
    pub fn uses_amount(self) -> bool {
        matches!(self, ActKind::Give | ActKind::Take | ActKind::AddMemory)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Act {
    pub kind: ActKind,
    pub name: String,
    pub amount: f64,
    /// Warp: arrival spot on the other map.
    pub spot: String,
    /// Code: what to run.
    pub code: String,
}

impl Default for Act {
    fn default() -> Self {
        Act { kind: ActKind::Fire, name: String::new(), amount: 1.0, spot: String::new(), code: String::new() }
    }
}

impl Act {
    pub fn new(kind: ActKind, name: &str) -> Act {
        Act { kind, name: name.into(), ..Default::default() }
    }
    /// One line of code (or a block for code). `env` is where function names are looked up:
    /// the script of the object the player talks to.
    pub fn line(&self, env: &str) -> String {
        let n = self.name.trim();
        let q = text(n);
        let amt = js::num(self.amount);
        let needs_name = !self.kind.name_label().is_empty() && self.kind != ActKind::Music;
        if needs_name && n.is_empty() {
            return format!("// ({}: nothing chosen)", self.kind.label());
        }
        match self.kind {
            ActKind::Fire => format!("fire({q})"),
            ActKind::Unfire => format!("unfire({q})"),
            ActKind::Give => format!("give({q}, {amt})"),
            ActKind::Take => format!("take({q}, {amt})"),
            ActKind::SetMemory => format!("set({q}, true)"),
            ActKind::AddMemory => format!("add({q}, {amt})"),
            ActKind::Scene => format!("playScene({q})"),
            ActKind::Screen => format!("openScreen({q})"),
            ActKind::CloseScreen => "closeScreen()".into(),
            ActKind::Function => format!("__callf({q}, {env})"),
            ActKind::Code if self.code.trim().is_empty() => "// (no code yet)".into(),
            ActKind::Code => own_code(&self.code),
            ActKind::Sound => format!("sound({q})"),
            ActKind::Music if n.is_empty() => "stopMusic()".into(),
            ActKind::Music => format!("music({q})"),
            ActKind::Heal => "heal()".into(),
            ActKind::Save => "saveGame()".into(),
            ActKind::Warp if self.spot.trim().is_empty() => format!("warp({q})"),
            ActKind::Warp => format!("warp({q}, {})", text(self.spot.trim())),
            ActKind::Title => "toTitle()".into(),
        }
    }
    /// Short text for lists ("Fire an event: bridge_open").
    pub fn summary(&self) -> String {
        let l = self.kind.label();
        let n = self.name.trim();
        match self.kind {
            ActKind::Give | ActKind::Take => format!("{l}: {} x{}", if n.is_empty() { "?" } else { n }, self.amount),
            ActKind::Code => format!("{l}"),
            _ if !self.kind.name_label().is_empty() => format!("{l}: {}", if n.is_empty() { "?" } else { n }),
            _ => l.to_string(),
        }
    }
}

fn put(o: &mut String, indent: &str, code: &str) {
    for l in code.lines() {
        o.push_str(indent);
        o.push_str(l);
        o.push('\n');
    }
}

/// What a button of a screen does: `function pressed() { ... }`.
pub fn button_code(acts: &[Act]) -> String {
    let mut o = String::from("function pressed() {\n");
    acts.iter().for_each(|a| put(&mut o, "  ", &a.line("null")));
    o + "}\n"
}

// ---------------------------------------------------------------------------
// Dialogs with choices
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DChoice {
    pub text: String,
    pub show_if: Cond,
    pub acts: Vec<Act>,
    /// Node to go to next (0 = the conversation ends).
    pub next: u32,
}

impl Default for DChoice {
    fn default() -> Self {
        DChoice { text: "OK".into(), show_if: Cond::default(), acts: vec![], next: 0 }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DNode {
    pub id: u32,
    /// Short name shown in the editor ("Start", "Buy an apple").
    pub label: String,
    /// Name above the message box ("" = whoever the player talks to).
    pub speaker: String,
    /// Each line is one message box. With choices, the last line is the question.
    pub text: String,
    pub choices: Vec<DChoice>,
    /// Without choices: what happens after the text.
    pub acts: Vec<Act>,
    /// Without choices: node to continue with (0 = end).
    pub next: u32,
}

impl Default for DNode {
    fn default() -> Self {
        DNode { id: 1, label: "Start".into(), speaker: String::new(), text: "Hello!".into(), choices: vec![], acts: vec![], next: 0 }
    }
}

impl DNode {
    pub fn lines(&self) -> Vec<String> {
        self.text.lines().map(|l| l.trim_end().to_string()).filter(|l| !l.trim().is_empty()).collect()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DialogTree {
    pub name: String,
    pub nodes: Vec<DNode>,
    pub next_id: u32,
}

impl Default for DialogTree {
    fn default() -> Self {
        DialogTree {
            name: "New Dialog".into(),
            nodes: vec![DNode {
                id: 1,
                label: "Start".into(),
                text: "Hello there!\nCan I help you?".into(),
                choices: vec![
                    DChoice { text: "Yes, please".into(), next: 2, ..Default::default() },
                    DChoice { text: "No, thanks".into(), next: 0, ..Default::default() },
                ],
                ..Default::default()
            }, DNode { id: 2, label: "Help".into(), text: "Here, take this!".into(), acts: vec![Act { kind: ActKind::Give, name: "Apple".into(), ..Default::default() }], ..Default::default() }],
            next_id: 3,
        }
    }
}

impl DialogTree {
    pub fn node(&self, id: u32) -> Option<&DNode> {
        self.nodes.iter().find(|n| n.id == id)
    }
    pub fn add_node(&mut self, label: &str) -> u32 {
        let id = self.next_id.max(self.nodes.iter().map(|n| n.id).max().unwrap_or(0) + 1);
        self.next_id = id + 1;
        self.nodes.push(DNode { id, label: label.into(), text: "...".into(), ..Default::default() });
        id
    }
    pub fn fix(&mut self) {
        let max = self.nodes.iter().map(|n| n.id).max().unwrap_or(0);
        if self.next_id <= max {
            self.next_id = max + 1;
        }
        if self.nodes.is_empty() {
            self.nodes.push(DNode::default());
            self.next_id = self.next_id.max(2);
        }
    }

    /// `function dialog(__env) { ... }`. Each part of the conversation is a function.
    pub fn code(&self) -> String {
        let mut o = String::from("function dialog(__env) {\n  const part = {}\n");
        let go = |id: u32| if id != 0 && self.nodes.iter().any(|n| n.id == id) { format!("return part[{id}]()") } else { "return".to_string() };
        for n in &self.nodes {
            let label = n.label.trim().replace(['\r', '\n'], " ");
            let _ = writeln!(o, "\n  part[{}] = () => {{{}", n.id, if label.is_empty() { String::new() } else { format!("   // {label}") });
            let speaker = n.speaker.trim();
            let by = if speaker.is_empty() { String::new() } else { format!(", {}", text(speaker)) };
            let mut lines = n.lines();
            let question = if n.choices.is_empty() { String::new() } else { lines.pop().unwrap_or_default() };
            for l in &lines {
                let _ = writeln!(o, "    say({}{by})", text(l));
            }
            if n.choices.is_empty() {
                n.acts.iter().for_each(|a| put(&mut o, "    ", &a.line("__env")));
                let _ = writeln!(o, "    {}\n  }}", go(n.next));
                continue;
            }
            let who = if speaker.is_empty() { "null".to_string() } else { text(speaker) };
            if n.choices.iter().all(|c| c.show_if.is_always()) {
                let all: Vec<String> = n.choices.iter().map(|c| text(&c.text)).collect();
                let _ = writeln!(o, "    const pick = askAs({who}, {}, [{}])", text(&question), all.join(", "));
            } else {
                o.push_str("    const answers = [], numbers = []\n");
                for (ci, c) in n.choices.iter().enumerate() {
                    let _ = writeln!(o, "    if ({}) {{ answers.push({}); numbers.push({}) }}", c.show_if.code(), text(&c.text), ci + 1);
                }
                o.push_str("    if (answers.length == 0) return\n");
                let _ = writeln!(o, "    const pick = numbers[askAs({who}, {}, answers) - 1]", text(&question));
            }
            for (ci, c) in n.choices.iter().enumerate() {
                let _ = writeln!(o, "    if (pick == {}) {{", ci + 1);
                c.acts.iter().for_each(|a| put(&mut o, "      ", &a.line("__env")));
                let _ = writeln!(o, "      {}\n    }}", go(c.next));
            }
            o.push_str("  }\n");
        }
        if let Some(first) = self.nodes.first() {
            let _ = writeln!(o, "\n  return part[{}]()", first.id);
        }
        o + "}\n"
    }
}

// ---------------------------------------------------------------------------
// Scenes (cutscenes)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum StepKind {
    #[default]
    Camera,
    Follow,
    Walk,
    Place,
    Face,
    Say,
    Dialog,
    Show,
    Hide,
    Emote,
    Hop,
    Wait,
    FadeOut,
    FadeIn,
    Title,
    Shake,
    Music,
    Sound,
    Fire,
    Sprite,
    Code,
}

impl StepKind {
    pub const ALL: [StepKind; 21] = [
        StepKind::Camera,
        StepKind::Follow,
        StepKind::Walk,
        StepKind::Place,
        StepKind::Face,
        StepKind::Say,
        StepKind::Dialog,
        StepKind::Show,
        StepKind::Hide,
        StepKind::Emote,
        StepKind::Hop,
        StepKind::Wait,
        StepKind::FadeOut,
        StepKind::FadeIn,
        StepKind::Title,
        StepKind::Shake,
        StepKind::Music,
        StepKind::Sound,
        StepKind::Fire,
        StepKind::Sprite,
        StepKind::Code,
    ];
    pub fn icon(self) -> &'static str {
        match self {
            StepKind::Camera => "🎥",
            StepKind::Follow => "🔁",
            StepKind::Walk => "🚶",
            StepKind::Place => "🎯",
            StepKind::Face => "👁",
            StepKind::Say => "💬",
            StepKind::Dialog => "🔀",
            StepKind::Show => "✨",
            StepKind::Hide => "🙈",
            StepKind::Emote => "❗",
            StepKind::Hop => "⤴",
            StepKind::Wait => "⏱",
            StepKind::FadeOut => "🌅",
            StepKind::FadeIn => "🌄",
            StepKind::Title => "⭐",
            StepKind::Shake => "💥",
            StepKind::Music => "🎵",
            StepKind::Sound => "🔊",
            StepKind::Fire => "⚡",
            StepKind::Sprite => "🎞",
            StepKind::Code => "📜",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            StepKind::Camera => "Move camera",
            StepKind::Follow => "Camera follows",
            StepKind::Walk => "Walk to",
            StepKind::Place => "Jump to (no walking)",
            StepKind::Face => "Turn",
            StepKind::Say => "Say",
            StepKind::Dialog => "Dialog with choices",
            StepKind::Show => "Appear",
            StepKind::Hide => "Disappear",
            StepKind::Emote => "Emote bubble",
            StepKind::Hop => "Hop",
            StepKind::Wait => "Wait",
            StepKind::FadeOut => "Fade to black",
            StepKind::FadeIn => "Fade back in",
            StepKind::Title => "Big title text",
            StepKind::Shake => "Shake screen",
            StepKind::Music => "Change music",
            StepKind::Sound => "Play sound",
            StepKind::Fire => "Fire an event",
            StepKind::Sprite => "Change look (sprite)",
            StepKind::Code => "Run code",
        }
    }
    pub fn help(self) -> &'static str {
        match self {
            StepKind::Camera => "Slides the camera so this frame is on screen. Drag the yellow frame on the stage.",
            StepKind::Follow => "The camera follows someone (they can walk while it follows). Choose Player to go back to normal.",
            StepKind::Walk => "Walks someone to a spot. Drag the character on the stage to where they should go.",
            StepKind::Place => "Moves someone instantly. Drag the character on the stage.",
            StepKind::Face => "Turns someone to look in a direction.",
            StepKind::Say => "Shows a message box. Each line is one box.",
            StepKind::Dialog => "Plays a dialog with choices (make them in Story → Dialogs).",
            StepKind::Show => "Makes a hidden character or thing appear.",
            StepKind::Hide => "Makes a character or thing disappear.",
            StepKind::Emote => "Shows a bubble over someone: ! ? heart ... angry note",
            StepKind::Hop => "Someone does a little jump.",
            StepKind::Wait => "Waits a moment.",
            StepKind::FadeOut => "The screen fades to black.",
            StepKind::FadeIn => "The screen fades back in from black.",
            StepKind::Title => "Shows big text in the middle of the screen, like \"Chapter 1\".",
            StepKind::Shake => "Shakes the screen (an earthquake, a door slamming...).",
            StepKind::Music => "Changes the music (empty = stop the music).",
            StepKind::Sound => "Plays a sound effect.",
            StepKind::Fire => "Fires an event: things waiting for it appear, disappear or react.",
            StepKind::Sprite => "Changes how someone looks (an animation, a costume...).",
            StepKind::Code => "Runs your own code.",
        }
    }
    pub fn uses_who(self) -> bool {
        matches!(
            self,
            StepKind::Follow
                | StepKind::Walk
                | StepKind::Place
                | StepKind::Face
                | StepKind::Say
                | StepKind::Show
                | StepKind::Hide
                | StepKind::Emote
                | StepKind::Hop
                | StepKind::Sprite
        )
    }
    pub fn uses_xy(self) -> bool {
        matches!(self, StepKind::Camera | StepKind::Walk | StepKind::Place)
    }
    pub fn uses_secs(self) -> bool {
        matches!(self, StepKind::Camera | StepKind::Wait | StepKind::FadeOut | StepKind::FadeIn | StepKind::Title | StepKind::Shake)
    }
    /// Steps that can run while the next one starts.
    pub fn can_overlap(self) -> bool {
        matches!(self, StepKind::Camera | StepKind::Walk | StepKind::Emote | StepKind::Hop | StepKind::FadeOut | StepKind::FadeIn)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Step {
    pub kind: StepKind,
    /// Who it's about: an object name on the stage, or "player".
    pub who: String,
    /// Camera: center of the view (tiles). Walk / Place: the tile.
    pub x: f32,
    pub y: f32,
    pub secs: f32,
    /// Say / Title: the text. Code: the code.
    pub text: String,
    /// Dialog / song / sound / event / sprite / emote / direction.
    pub name: String,
    /// Wait for this step to finish before the next one.
    pub wait: bool,
}

impl Default for Step {
    fn default() -> Self {
        Step { kind: StepKind::Wait, who: String::new(), x: 0.0, y: 0.0, secs: 1.0, text: String::new(), name: String::new(), wait: true }
    }
}

impl Step {
    pub fn new(kind: StepKind) -> Step {
        let mut s = Step { kind, ..Default::default() };
        match kind {
            StepKind::Camera => s.secs = 2.0,
            StepKind::FadeOut | StepKind::FadeIn => s.secs = 0.6,
            StepKind::Title => {
                s.secs = 2.5;
                s.text = "Chapter 1".into();
            }
            StepKind::Shake => s.secs = 0.5,
            StepKind::Say => s.text = "...".into(),
            StepKind::Emote => s.name = "!".into(),
            StepKind::Face => s.name = "down".into(),
            StepKind::Follow => s.who = "player".into(),
            _ => {}
        }
        s
    }
    pub fn who_label(&self) -> &str {
        if self.who.is_empty() || self.who.eq_ignore_ascii_case("player") {
            "Player"
        } else {
            &self.who
        }
    }
    /// One line describing the step for the timeline.
    pub fn summary(&self) -> String {
        let k = self.kind;
        let first_line = |t: &str| {
            let l = t.lines().next().unwrap_or("").trim().to_string();
            if l.chars().count() > 28 {
                format!("{}...", l.chars().take(26).collect::<String>())
            } else {
                l
            }
        };
        let body = match k {
            StepKind::Camera => format!("to {}, {} in {}s", short_num(self.x), short_num(self.y), short_num(self.secs)),
            StepKind::Follow => self.who_label().to_string(),
            StepKind::Walk | StepKind::Place => format!("{} to {}, {}", self.who_label(), self.x as i32, self.y as i32),
            StepKind::Face => format!("{} {}", self.who_label(), self.name),
            StepKind::Say => {
                let who = if self.who.is_empty() { String::new() } else { format!("{}: ", self.who_label()) };
                format!("{who}\"{}\"", first_line(&self.text))
            }
            StepKind::Dialog | StepKind::Music | StepKind::Sound | StepKind::Fire => {
                if self.name.is_empty() {
                    "(choose...)".into()
                } else {
                    self.name.clone()
                }
            }
            StepKind::Show | StepKind::Hide | StepKind::Hop => self.who_label().to_string(),
            StepKind::Emote => format!("{} {}", self.who_label(), self.name),
            StepKind::Wait | StepKind::FadeOut | StepKind::FadeIn | StepKind::Shake => format!("{}s", short_num(self.secs)),
            StepKind::Title => format!("\"{}\"", first_line(&self.text)),
            StepKind::Sprite => format!("{} becomes {}", self.who_label(), self.name),
            StepKind::Code => first_line(&self.text),
        };
        let mut s = format!("{} {}  {}", k.icon(), k.name(), body);
        if !self.wait && k.can_overlap() {
            s.push_str("  (+ next)");
        }
        s
    }

    pub fn code(&self) -> String {
        let me = self.who.is_empty() || self.who.eq_ignore_ascii_case("player");
        let who = if me { "\"player\"".into() } else { text(&self.who) };
        let (x, y) = (short_num(self.x), short_num(self.y));
        let (xi, yi) = (self.x.round() as i32, self.y.round() as i32);
        let secs = short_num(self.secs.max(0.0));
        let wait = self.wait || !self.kind.can_overlap();
        let name = text(self.name.trim());
        let nothing = self.name.trim().is_empty();
        // (the names with __ start something and don't wait for it)
        match self.kind {
            StepKind::Camera if wait => format!("cameraTo({x}, {y}, {secs})"),
            StepKind::Camera => format!("__camera_to({x}, {y}, {secs})"),
            StepKind::Follow if me => "cameraFollow()".into(),
            StepKind::Follow => format!("cameraFollow({who})"),
            StepKind::Walk if wait => format!("walkTo({xi}, {yi}, {who})"),
            StepKind::Walk => format!("__walk_to({xi}, {yi}, {who})"),
            StepKind::Place => format!("teleport({xi}, {yi}, {who})"),
            StepKind::Face => format!("face({}, {who})", if nothing { "\"down\"".into() } else { name }),
            StepKind::Say => {
                let speaker = if me { "\"\"".into() } else { who };
                let lines: Vec<String> = self.text.lines().filter(|l| !l.trim().is_empty()).map(|l| format!("say({}, {speaker})", text(l.trim_end()))).collect();
                lines.join("\n")
            }
            StepKind::Dialog if nothing => "// (no dialog chosen)".into(),
            StepKind::Dialog => format!("talk({name})"),
            StepKind::Show => format!("show({who})"),
            StepKind::Hide => format!("hide({who})"),
            StepKind::Emote => format!("{}({}, {who})", if wait { "emote" } else { "__emote" }, if nothing { "\"!\"".into() } else { name }),
            StepKind::Hop => format!("{}({who})", if wait { "hop" } else { "__hop" }),
            StepKind::Wait => format!("wait({secs})"),
            StepKind::FadeOut if wait => format!("fadeOut({secs})"),
            StepKind::FadeOut => format!("__fade(1, {secs})"),
            StepKind::FadeIn if wait => format!("fadeIn({secs})"),
            StepKind::FadeIn => format!("__fade(0, {secs})"),
            StepKind::Title => format!("titleCard({}, {secs})", text(&self.text)),
            StepKind::Shake => format!("shake({secs})"),
            StepKind::Music if nothing => "stopMusic()".into(),
            StepKind::Music => format!("music({name})"),
            StepKind::Sound if nothing => "// (no sound chosen)".into(),
            StepKind::Sound => format!("sound({name})"),
            StepKind::Fire if nothing => "// (no event chosen)".into(),
            StepKind::Fire => format!("fire({name})"),
            StepKind::Sprite if nothing => "// (no sprite chosen)".into(),
            StepKind::Sprite => format!("sprite({name}, {who})"),
            StepKind::Code if self.text.trim().is_empty() => "// (no code yet)".into(),
            StepKind::Code => own_code(&self.text),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SceneAfter {
    /// Go back to where the player was before the scene.
    #[default]
    Return,
    /// Stay on the stage map (the player keeps playing there).
    Stay,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Scene {
    pub name: String,
    /// The map the scene plays on ("" = wherever the player is).
    pub map: String,
    pub hide_player: bool,
    /// Black bars at the top and bottom, like a movie.
    pub bars: bool,
    /// Where the camera starts (center of the view, in tiles).
    pub cam_x: f32,
    pub cam_y: f32,
    /// Put the player on this tile when the scene starts.
    pub place_player: bool,
    pub player_x: i32,
    pub player_y: i32,
    pub player_face: Dir,
    pub after: SceneAfter,
    pub steps: Vec<Step>,
}

impl Default for Scene {
    fn default() -> Self {
        Scene {
            name: "New Scene".into(),
            map: String::new(),
            hide_player: false,
            bars: true,
            cam_x: 5.0,
            cam_y: 4.5,
            place_player: false,
            player_x: 2,
            player_y: 2,
            player_face: Dir::Down,
            after: SceneAfter::Return,
            steps: vec![],
        }
    }
}

impl Scene {
    /// `function scene() { ... }`, run as a cutscene.
    pub fn code(&self) -> String {
        let mut o = String::from("function scene() {\n");
        let _ = writeln!(
            o,
            "  __scene_begin({}, {}, {}, {}, {}, {}, {}, {}, {})",
            text(&self.map),
            self.hide_player,
            self.bars,
            short_num(self.cam_x),
            short_num(self.cam_y),
            self.place_player,
            self.player_x,
            self.player_y,
            text(self.player_face.name())
        );
        self.steps.iter().for_each(|s| put(&mut o, "  ", &s.code()));
        let _ = writeln!(o, "  __scene_end({})", self.after == SceneAfter::Return);
        o + "}\n"
    }
}

/// Where everyone is at some point of a scene (for the editor's stage view).
#[derive(Clone, Debug, Default)]
pub struct StageState {
    /// Camera center in tiles.
    pub cam: (f32, f32),
    /// Object name / "player" -> (x, y, visible, facing).
    pub actors: HashMap<String, (i32, i32, bool, Dir)>,
    /// Who the camera follows (None = it stays where it was put).
    pub follow: Option<String>,
}

/// Play the scene "in your head" up to (and including) step `upto`
/// (None = the starting positions).
pub fn stage_state(scene: &Scene, map: &Map, upto: Option<usize>) -> StageState {
    let mut st = StageState { cam: (scene.cam_x, scene.cam_y), ..Default::default() };
    for o in &map.objects {
        st.actors.entry(o.name.clone()).or_insert((o.x, o.y, !o.hidden && o.show_when.trim().is_empty(), o.facing));
    }
    let (px, py) = if scene.place_player { (scene.player_x, scene.player_y) } else { (map.w as i32 / 2, map.h as i32 / 2) };
    st.actors.insert("player".into(), (px, py, !scene.hide_player, scene.player_face));
    let Some(upto) = upto else { return st };
    let key = |s: &Step| if s.who.is_empty() || s.who.eq_ignore_ascii_case("player") { "player".to_string() } else { s.who.clone() };
    for s in scene.steps.iter().take(upto + 1) {
        match s.kind {
            StepKind::Camera => {
                st.cam = (s.x, s.y);
                st.follow = None;
            }
            StepKind::Follow => {
                st.follow = Some(key(s));
            }
            StepKind::Walk | StepKind::Place => {
                if let Some(a) = st.actors.get_mut(&key(s)) {
                    let (nx, ny) = (s.x.round() as i32, s.y.round() as i32);
                    if s.kind == StepKind::Walk {
                        let (dx, dy) = (nx - a.0, ny - a.1);
                        if dx != 0 || dy != 0 {
                            a.3 = if dy.abs() > 0 && dy.abs() >= dx.abs() {
                                if dy > 0 {
                                    Dir::Down
                                } else {
                                    Dir::Up
                                }
                            } else if dx > 0 {
                                Dir::Right
                            } else {
                                Dir::Left
                            };
                        }
                    }
                    a.0 = nx;
                    a.1 = ny;
                }
            }
            StepKind::Face => {
                if let (Some(a), Some(d)) = (st.actors.get_mut(&key(s)), Dir::parse(&s.name)) {
                    a.3 = d;
                }
            }
            StepKind::Show => {
                if let Some(a) = st.actors.get_mut(&key(s)) {
                    a.2 = true;
                }
            }
            StepKind::Hide => {
                if let Some(a) = st.actors.get_mut(&key(s)) {
                    a.2 = false;
                }
            }
            _ => {}
        }
        if let Some(f) = &st.follow {
            if let Some(a) = st.actors.get(f) {
                st.cam = (a.0 as f32 + 0.5, a.1 as f32 + 0.5);
            }
        }
    }
    st
}

/// All event names a project mentions (objects, dialogs, scenes, screens, scripts).
pub fn all_events(proj: &Project) -> Vec<String> {
    let mut v: Vec<String> = proj.events.clone();
    let mut add = |s: &str| {
        let s = s.trim();
        if !s.is_empty() && !v.iter().any(|e| e == s) {
            v.push(s.to_string());
        }
    };
    let acts = |a: &Act, add: &mut dyn FnMut(&str)| {
        if matches!(a.kind, ActKind::Fire | ActKind::Unfire) {
            add(&a.name);
        }
    };
    for m in &proj.maps {
        if m.objects.iter().any(|o| o.behavior == "enemy") {
            add(&format!("{} cleared", m.name)); // fires by itself when all are beaten
        }
        for o in &m.objects {
            add(&o.show_when);
            add(&o.hide_when);
            add(&o.fires);
            if let Some(e) = o.params.get("event") {
                add(e);
            }
        }
    }
    for d in &proj.dialogs {
        for n in &d.nodes {
            for a in &n.acts {
                acts(a, &mut add);
            }
            for c in &n.choices {
                for a in &c.acts {
                    acts(a, &mut add);
                }
                if matches!(c.show_if.kind, CondKind::Event | CondKind::NotEvent) {
                    add(&c.show_if.name);
                }
            }
        }
    }
    for s in &proj.scenes {
        for st in &s.steps {
            if st.kind == StepKind::Fire {
                add(&st.name);
            }
        }
    }
    for sc in &proj.screens {
        for e in &sc.elems {
            for a in &e.acts {
                acts(a, &mut add);
            }
            if matches!(e.show_if.kind, CondKind::Event | CondKind::NotEvent) {
                add(&e.show_if.name);
            }
        }
    }
    v.sort_by_key(|s| s.to_lowercase());
    v
}

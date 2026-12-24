//! What causes what: who fires an event and what happens then, what opens a door, where a
//! key comes from. The editor shows this in plain words and as lines on the map.

use crate::actions::is_action;
use crate::behaviors::SHUTTER_OPENS;
use crate::game::combat::prm;
use crate::project::*;
use crate::story::{Act, ActKind, CondKind, StepKind};

/// Where something is in the project (to jump to it).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    None,
    Object(usize, u32),
    Dialog(usize),
    Scene(usize),
    Screen(usize),
    /// The script of an object (map, id), a map, the game or the player.
    Script(usize, u32),
    MapScript(usize),
    GameScript,
    PlayerScript,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub icon: &'static str,
    pub text: String,
    pub place: Place,
}

fn part(icon: &'static str, text: String, place: Place) -> Part {
    Part { icon, text, place }
}

/// Everything about one event.
#[derive(Clone, Debug, Default)]
pub struct EventStory {
    /// It happens when...
    pub causes: Vec<Part>,
    /// Then...
    pub results: Vec<Part>,
}

/// How a door opens, in words.
#[derive(Clone, Debug, Default)]
pub struct DoorStory {
    pub text: String,
    /// The things that make it open.
    pub parts: Vec<Part>,
    /// Why it can't work, if it can't.
    pub problem: String,
}

/// A line on the map from a cause to what it changes.
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub from: u32,
    pub to: u32,
    pub label: String,
    pub kind: LinkKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkKind {
    Beat,
    Event,
    Key,
}

/// The room (screen) a tile belongs to, like World::room_at.
pub fn room_of(proj: &Project, m: &Map, x: i32, y: i32) -> (i32, i32) {
    if m.camera != CameraMode::Screen {
        return (0, 0);
    }
    (x.div_euclid(proj.settings.screen_w.max(1) as i32), y.div_euclid(proj.settings.screen_h.max(1) as i32))
}

fn opens_by_event(o: &Object) -> bool {
    prm(o, "opens") == SHUTTER_OPENS[1]
}

/// What makes this object fire its event: "Bog Toad is beaten".
pub fn trigger(o: &Object) -> String {
    let n = &o.name;
    match o.behavior.as_str() {
        "enemy" => format!("{n} is beaten"),
        "pot" => format!("{n} is smashed"),
        "bush" => format!("{n} is cut"),
        "switch" => format!("the player uses {n}"),
        _ if o.solid => format!("the player uses {n}"),
        _ => format!("the player steps on {n}"),
    }
}

/// The events this object fires by itself (a switch can have two).
pub fn events_of(o: &Object) -> Vec<&str> {
    let mut v = vec![o.fires.trim()];
    if o.behavior == "switch" {
        v.push(o.param("event").trim());
    }
    v.retain(|e| !e.is_empty());
    v
}

/// Can this object fire an event when something happens to it?
pub fn can_fire(o: &Object) -> bool {
    o.behavior != "shutter"
}

/// Every script in the project: (what it is, where, code).
fn scripts(proj: &Project) -> Vec<(String, Place, &str)> {
    let mut v = vec![("the Game script".to_string(), Place::GameScript, proj.game_script.as_str()), ("the Player script".to_string(), Place::PlayerScript, proj.player_script.as_str())];
    for (mi, m) in proj.maps.iter().enumerate() {
        v.push((format!("the map script of {}", m.name), Place::MapScript(mi), m.script.as_str()));
        for o in &m.objects {
            if o.behavior == "custom" || is_action(&o.behavior) {
                v.push((format!("the script of {} ({})", o.name, m.name), Place::Script(mi, o.id), o.script.as_str()));
            }
        }
    }
    v.retain(|s| !s.2.trim().is_empty());
    v
}

/// Does `code` call f("name")? (and not for example unfire("name"))
fn calls(code: &str, f: &str, name: &str) -> bool {
    for q in ['"', '\''] {
        let needle = format!("{f}({q}{name}{q}");
        if code.match_indices(&needle).any(|(i, _)| !code[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_')) {
            return true;
        }
    }
    false
}

fn mentions(code: &str, name: &str) -> bool {
    code.contains(&format!("\"{name}\"")) || code.contains(&format!("'{name}'"))
}

/// Every list of actions in dialogs and screens: (what it is, where, actions).
fn act_lists(proj: &Project) -> Vec<(String, Place, &Vec<Act>)> {
    let mut v = vec![];
    for (i, d) in proj.dialogs.iter().enumerate() {
        for n in &d.nodes {
            v.push((format!("the dialog \"{}\" gets to \"{}\"", d.name, short(&n.text)), Place::Dialog(i), &n.acts));
            for c in &n.choices {
                v.push((format!("the player answers \"{}\" in the dialog \"{}\"", short(&c.text), d.name), Place::Dialog(i), &c.acts));
            }
        }
    }
    for (i, s) in proj.screens.iter().enumerate() {
        for e in &s.elems {
            v.push((format!("the player presses {} on the screen \"{}\"", e.label(), s.name), Place::Screen(i), &e.acts));
        }
    }
    v
}

fn short(s: &str) -> String {
    let l = s.lines().next().unwrap_or("").trim();
    if l.chars().count() > 28 {
        format!("{}...", l.chars().take(26).collect::<String>())
    } else {
        l.to_string()
    }
}

pub fn event_story(proj: &Project, ev: &str) -> EventStory {
    let mut s = EventStory::default();
    let ev = ev.trim();
    if ev.is_empty() {
        return s;
    }
    for (mi, m) in proj.maps.iter().enumerate() {
        if ev == format!("{} cleared", m.name) {
            let n = m.objects.iter().filter(|o| o.behavior == "enemy").count();
            s.causes.push(part("👾", format!("all {n} monsters on the map {} are beaten (this event fires by itself)", m.name), Place::None));
        }
        for o in &m.objects {
            let at = Place::Object(mi, o.id);
            if events_of(o).contains(&ev) {
                let icon = crate::behaviors::get(&o.behavior).icon;
                s.causes.push(part(icon, format!("{} ({})", trigger(o), m.name), at));
            }
            if o.behavior == "shutter" && opens_by_event(o) && o.param("event").trim() == ev {
                s.results.push(part("🚪", format!("{} opens ({})", o.name, m.name), at));
            }
            if o.show_when.trim() == ev {
                s.results.push(part("✨", format!("{} appears ({})", o.name, m.name), at));
            }
            if o.hide_when.trim() == ev {
                s.results.push(part("🙈", format!("{} disappears ({})", o.name, m.name), at));
            }
        }
    }
    for (what, at, acts) in act_lists(proj) {
        for a in acts.iter().filter(|a| a.name.trim() == ev) {
            match a.kind {
                ActKind::Fire => s.causes.push(part("💬", what.clone(), at)),
                ActKind::Unfire => s.results.push(part("↩", format!("it is taken back when {what}"), at)),
                _ => {}
            }
        }
    }
    for (i, sc) in proj.scenes.iter().enumerate() {
        if sc.steps.iter().any(|st| st.kind == StepKind::Fire && st.name.trim() == ev) {
            s.causes.push(part("🎬", format!("the scene \"{}\" plays", sc.name), Place::Scene(i)));
        }
    }
    let on = |c: &crate::story::Cond| matches!(c.kind, CondKind::Event | CondKind::NotEvent) && c.name.trim() == ev;
    for (i, d) in proj.dialogs.iter().enumerate() {
        if d.nodes.iter().any(|n| n.choices.iter().any(|c| on(&c.show_if))) {
            s.results.push(part("💬", format!("the dialog \"{}\" has other answers", d.name), Place::Dialog(i)));
        }
    }
    for (i, sc) in proj.screens.iter().enumerate() {
        if sc.elems.iter().any(|e| on(&e.show_if)) {
            s.results.push(part("🖼", format!("the screen \"{}\" looks different", sc.name), Place::Screen(i)));
        }
    }
    for (what, at, code) in scripts(proj) {
        if !mentions(code, ev) {
            continue;
        }
        let fires = calls(code, "fire", ev);
        if fires {
            s.causes.push(part("📜", format!("fire(\"{ev}\") runs in {what}"), at));
        }
        if calls(code, "unfire", ev) {
            s.results.push(part("↩", format!("it can be taken back by {what}"), at));
        }
        if calls(code, "happened", ev) || ((code.contains("on_event") || code.contains("onEvent")) && !fires) {
            s.results.push(part("📜", format!("{what} checks it"), at));
        }
    }
    s
}

/// Where the player can get an item.
pub fn item_sources(proj: &Project, item: &str) -> Vec<Part> {
    let item = item.trim();
    let mut v = vec![];
    if item.is_empty() {
        return v;
    }
    if proj.settings.start_items.iter().any(|i| i.name.trim() == item && i.count > 0) {
        v.push(part("🎒", "the player has it from the start".into(), Place::None));
    }
    for (mi, m) in proj.maps.iter().enumerate() {
        for o in &m.objects {
            let is = |k: &str| prm(o, k).trim() == item;
            let how = match o.behavior.as_str() {
                "chest" if is("item") => "📦 is in",
                "item" if is("item") => "🍎 lies on the map:",
                "gift" if is("item") => "🎁 is a gift from",
                "quest" if is("reward") => "❗ is the reward of",
                "shop" if is("item1") || is("item2") || is("item3") => "💰 is sold by",
                "enemy" | "pot" | "bush" if crate::cards::parse_drops(&prm(o, "drops")).iter().any(|d| d.item == item && d.chance > 0.0) => "👾 is dropped by",
                _ => continue,
            };
            let (icon, how) = how.split_once(' ').unwrap_or(("", how));
            v.push(part(icon, format!("it {how} {} ({})", o.name, m.name), Place::Object(mi, o.id)));
        }
    }
    for (what, at, acts) in act_lists(proj) {
        if acts.iter().any(|a| a.kind == ActKind::Give && a.name.trim() == item) {
            v.push(part("💬", format!("you get it when {what}"), at));
        }
    }
    for (what, at, code) in scripts(proj) {
        if calls(code, "give", item) || calls(code, "drop", item) {
            v.push(part("📜", format!("{what} gives it"), at));
        }
    }
    v
}

/// What opens this object, if it is some kind of door.
pub fn door_story(proj: &Project, mi: usize, o: &Object) -> Option<DoorStory> {
    let m = proj.maps.get(mi)?;
    let mut d = DoorStory::default();
    match o.behavior.as_str() {
        "shutter" if opens_by_event(o) => {
            let ev = o.param("event").trim();
            if ev.is_empty() {
                d.text = "Stays shut until an event happens.".into();
                d.problem = "No event is chosen yet, so it never opens.".into();
                return Some(d);
            }
            d.text = format!("Stays shut until the event ⚡ {ev} happens. That is when:");
            d.parts = event_story(proj, ev).causes;
            if d.parts.is_empty() {
                d.problem = format!("Nothing fires ⚡ {ev}, so it never opens.");
            }
        }
        "shutter" => {
            let room = room_of(proj, m, o.x, o.y);
            d.parts = m
                .objects
                .iter()
                .filter(|e| e.behavior == "enemy" && room_of(proj, m, e.x, e.y) == room)
                .map(|e| part("👾", e.name.clone(), Place::Object(mi, e.id)))
                .collect();
            d.text = match d.parts.len() {
                0 => "Shuts while the player is in this room with monsters.".into(),
                1 => "Shuts when the player walks into this room. Opens when this monster is beaten:".into(),
                n => format!("Shuts when the player walks into this room. Opens when these {n} monsters are all beaten:"),
            };
            if d.parts.is_empty() {
                d.problem = "There are no monsters in this room, so it never shuts.".into();
            }
        }
        "locked" => {
            let key = prm(o, "key");
            d.text = format!("Opens when the player uses it and has a {key}. Getting the {key}:");
            d.parts = item_sources(proj, &key);
            if d.parts.is_empty() {
                d.problem = format!("The player can't get a {key} anywhere yet.");
            }
        }
        "door" => {
            let to = o.param("map").trim();
            d.text = if to.is_empty() { "Always open.".into() } else { format!("Always open: walking into it leads to {to}.") };
            d.parts = m
                .objects
                .iter()
                .filter(|s| s.id != o.id && s.x == o.x && s.y == o.y && s.solid && matches!(s.behavior.as_str(), "shutter" | "locked"))
                .map(|s| part("🚪", format!("but {} stands in the way until it opens", s.name), Place::Object(mi, s.id)))
                .collect();
            if to.is_empty() {
                d.problem = "It leads nowhere yet: choose a map.".into();
            }
        }
        _ => return None,
    }
    Some(d)
}

/// All causes and results that are both on this map, for drawing lines between them.
pub fn map_links(proj: &Project, mi: usize) -> Vec<Link> {
    let mut v = vec![];
    let Some(m) = proj.maps.get(mi) else { return v };
    let shutters: Vec<&Object> = m.objects.iter().filter(|o| o.behavior == "shutter").collect();
    for s in shutters.iter().filter(|s| !opens_by_event(s)) {
        let room = room_of(proj, m, s.x, s.y);
        for e in m.objects.iter().filter(|e| e.behavior == "enemy" && room_of(proj, m, e.x, e.y) == room) {
            v.push(Link { from: e.id, to: s.id, label: "all beaten: opens".into(), kind: LinkKind::Beat });
        }
    }
    for o in &m.objects {
        let mut evs: Vec<String> = events_of(o).into_iter().map(String::from).collect();
        if o.behavior == "custom" || is_action(&o.behavior) {
            // Events fired by its own code.
            for t in m.objects.iter() {
                for e in [t.show_when.trim(), t.hide_when.trim(), if t.behavior == "shutter" { t.param("event").trim() } else { "" }] {
                    if !e.is_empty() && !evs.iter().any(|x| x == e) && calls(&o.script, "fire", e) {
                        evs.push(e.to_string());
                    }
                }
            }
        }
        for ev in &evs {
            for t in m.objects.iter().filter(|t| t.id != o.id) {
                let mut add = |what: &str| v.push(Link { from: o.id, to: t.id, label: format!("⚡ {ev}: {what}"), kind: LinkKind::Event });
                if t.behavior == "shutter" && opens_by_event(t) && t.param("event").trim() == ev {
                    add("opens");
                }
                if t.show_when.trim() == ev {
                    add("appears");
                }
                if t.hide_when.trim() == ev {
                    add("disappears");
                }
            }
        }
    }
    for l in m.objects.iter().filter(|o| o.behavior == "locked") {
        let key = prm(l, "key");
        for s in item_sources(proj, &key) {
            if let Place::Object(om, id) | Place::Script(om, id) = s.place {
                if om == mi {
                    v.push(Link { from: id, to: l.id, label: format!("{key} opens it"), kind: LinkKind::Key });
                }
            }
        }
    }
    v
}

/// What dragging the ⚡ of `from` onto `to` can do: (words, what to set).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LinkAct {
    Open,
    Appear,
    Disappear,
}

pub fn link_choices(to: &Object) -> Vec<(LinkAct, String)> {
    let mut v = vec![];
    if to.behavior == "shutter" {
        v.push((LinkAct::Open, format!("🚪 {} opens", to.name)));
    }
    if to.behavior == "locked" {
        v.push((LinkAct::Disappear, format!("🚪 {} opens", to.name)));
        return v;
    }
    v.push((LinkAct::Appear, format!("✨ {} appears", to.name)));
    v.push((LinkAct::Disappear, format!("🙈 {} disappears", to.name)));
    v
}

/// Make the link: when something happens to `from`, `to` opens / appears / disappears.
/// Uses the event `from` already fires, or makes a new one. Returns the event's name.
pub fn make_link(proj: &mut Project, mi: usize, from: u32, to: u32, act: LinkAct) -> Option<String> {
    let all = crate::story::all_events(proj);
    let m = proj.maps.get_mut(mi)?;
    let a = m.objects.iter_mut().find(|o| o.id == from)?;
    let mut ev = events_of(a).first().copied().unwrap_or("").to_string();
    if ev.is_empty() {
        let end = match a.behavior.as_str() {
            "enemy" => "beaten",
            "pot" => "smashed",
            "bush" => "cut",
            _ => "used",
        };
        ev = Project::unique_name(all.into_iter(), &format!("{} {end}", a.name));
        if a.behavior == "switch" {
            a.params.insert("event".into(), ev.clone());
        } else {
            a.fires = ev.clone();
        }
    }
    let b = m.objects.iter_mut().find(|o| o.id == to)?;
    match act {
        LinkAct::Open => {
            b.params.insert("opens".into(), SHUTTER_OPENS[1].into());
            b.params.insert("event".into(), ev.clone());
        }
        LinkAct::Appear => b.show_when = ev.clone(),
        LinkAct::Disappear => b.hide_when = ev.clone(),
    }
    Some(ev)
}

//! Cards: what things are, written down in a few words instead of code.
//!
//! ```js
//! type: "weapon"
//! damage: 3
//! effect: { freeze: 2 }
//! ```
//!
//! A card is not a second copy of the settings: it IS the settings of the item, the monster
//! or the player, written as text. The forms in the editor and the lines at the top of a
//! script change the same thing. Below a card there can be code.

use crate::anim::{Pace, Swing};
use crate::behaviors::{self, ParamKind};
use crate::items::{Item, Kind};
use crate::js::{self, Setting, Val};
use crate::project::{Object, Project, Settings};
use std::fmt::Write;

// ---------------------------------------------------------------------------
// What monsters leave behind: "Heart 25%, Gold 25% x3, Small Key"
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Drop {
    pub item: String,
    /// Out of 100.
    pub chance: f64,
    pub count: i64,
}

pub fn parse_drops(s: &str) -> Vec<Drop> {
    let mut v = vec![];
    for part in s.split(',') {
        let mut words: Vec<&str> = part.split_whitespace().collect();
        let (mut chance, mut count) = (100.0, 1);
        if words.len() > 1 {
            if let Some(n) = words.last().and_then(|w| w.strip_prefix('x')).and_then(|n| n.parse::<i64>().ok()) {
                count = n.clamp(1, 9999);
                words.pop();
            }
        }
        if words.len() > 1 {
            if let Some(n) = words.last().and_then(|w| w.strip_suffix('%')).and_then(|n| n.parse::<f64>().ok()) {
                chance = n.clamp(0.0, 100.0);
                words.pop();
            }
        }
        let item = words.join(" ");
        if !item.is_empty() {
            v.push(Drop { item, chance, count });
        }
    }
    v
}

pub fn drops_text(v: &[Drop]) -> String {
    let one = |d: &Drop| {
        let mut s = d.item.replace(',', " ").trim().to_string();
        if d.chance < 100.0 {
            let _ = write!(s, " {}%", js::num(d.chance));
        }
        if d.count > 1 {
            let _ = write!(s, " x{}", d.count);
        }
        s
    };
    v.iter().filter(|d| !d.item.trim().is_empty()).map(one).collect::<Vec<_>>().join(", ")
}

fn drops_val(v: &[Drop]) -> Val {
    Val::Map(v.iter().map(|d| (d.item.clone(), if d.count > 1 { Val::List(vec![Val::Num(d.chance), Val::Num(d.count as f64)]) } else { Val::Num(d.chance) })).collect())
}

/// `"Heart"`, `["Heart", "Gold"]`, `{ Heart: 25, Gold: [25, 3] }`
fn val_drops(v: &Val) -> Option<Vec<Drop>> {
    Some(match v {
        Val::Nil => vec![],
        Val::Bool(false) => vec![],
        Val::Str(s) => parse_drops(s),
        Val::List(l) => l.iter().filter_map(|v| v.str()).map(|item| Drop { item, chance: 100.0, count: 1 }).collect(),
        Val::Map(m) => {
            let mut out = vec![];
            for (item, v) in m {
                let (chance, count) = match v {
                    Val::List(l) => (l.first()?.num()?, l.get(1).and_then(|n| n.num()).unwrap_or(1.0)),
                    v => (v.num()?, 1.0),
                };
                out.push(Drop { item: item.clone(), chance: chance.clamp(0.0, 100.0), count: (count.round() as i64).clamp(1, 9999) });
            }
            out
        }
        _ => return None,
    })
}

// ---------------------------------------------------------------------------
// Effects: "poison 4, slow 2" (what, how many seconds)
// ---------------------------------------------------------------------------

/// The effects the engine knows: name, what it does, color. Scripts can use any other word, too.
pub const EFFECTS: [(&str, &str, u32); 8] = [
    ("poison", "loses health, slowly (the player keeps the last half heart)", 0x70c850ff),
    ("burn", "loses health, fast", 0xf88030ff),
    ("freeze", "can't move", 0x70c8ffff),
    ("slow", "walks half as fast", 0x9090b8ff),
    ("fast", "walks much faster", 0xf8e070ff),
    ("strong", "hits twice as hard", 0xf05050ff),
    ("shield", "can't be hurt", 0x80a8ffff),
    ("regen", "gets health back, slowly", 0xf890b0ff),
];

pub fn effect_color(name: &str) -> u32 {
    EFFECTS.iter().find(|e| e.0 == name).map(|e| e.2).unwrap_or(0xffffffff)
}

pub fn parse_effects(s: &str) -> Vec<(String, f64)> {
    let one = |part: &str| {
        let part = part.trim();
        let (name, secs) = part.rsplit_once(' ').and_then(|(n, s)| Some((n.trim(), s.parse::<f64>().ok()?))).unwrap_or((part, 3.0));
        (!name.is_empty()).then(|| (name.to_string(), secs))
    };
    s.split(',').filter_map(one).collect()
}

pub fn effects_text(v: &[(String, f64)]) -> String {
    v.iter().filter(|e| !e.0.trim().is_empty()).map(|(n, s)| format!("{} {}", n.trim(), js::num(*s))).collect::<Vec<_>>().join(", ")
}

fn effects_val(s: &str) -> Val {
    Val::Map(parse_effects(s).into_iter().map(|(n, s)| (n, Val::Num(s))).collect())
}

fn val_effects(v: &Val) -> Option<String> {
    Some(match v {
        Val::Nil | Val::Bool(false) => String::new(),
        Val::Str(s) => effects_text(&parse_effects(s)),
        Val::Map(m) => effects_text(&m.iter().map(|(n, v)| Some((n.clone(), v.num()?))).collect::<Option<Vec<_>>>()?),
        _ => return None,
    })
}

// ---------------------------------------------------------------------------
// Reading and writing
// ---------------------------------------------------------------------------

/// Something in a card that is not right: (line, what).
pub type Wrong = (u32, String);

fn line(o: &mut String, key: &str, val: String) {
    let _ = writeln!(o, "{key}: {val}");
}

fn unknown(s: &Setting, known: &[&str], what: &str) -> Wrong {
    let hint = match js::nearest(&s.key, known.iter().copied()) {
        Some(w) => format!("Did you mean \"{w}\"?"),
        None => format!("It can be: {}", known.join(", ")),
    };
    (s.line, format!("{what} has no \"{}\". {hint}", s.key))
}

fn need_num(s: &Setting) -> Result<f64, Wrong> {
    s.val.num().ok_or_else(|| (s.line, format!("{}: write a number, like {}: 3", s.key, s.key)))
}
fn need_text(s: &Setting) -> Result<String, Wrong> {
    s.val.str().ok_or_else(|| (s.line, format!("{}: write a text in quotes", s.key)))
}

/// One of a few words: "slash", also with other big letters or only the start of it.
fn choice<'a>(s: &Setting, all: &[&'a str]) -> Result<&'a str, Wrong> {
    let v = need_text(s)?;
    let v = v.trim().to_lowercase();
    if let Some(a) = all.iter().find(|a| a.to_lowercase() == v) {
        return Ok(a);
    }
    let some: Vec<&&str> = all.iter().filter(|a| !v.is_empty() && a.to_lowercase().contains(&v)).collect();
    if some.len() == 1 {
        return Ok(some[0]);
    }
    Err((s.line, format!("{}: there is no \"{v}\". Try: {}", s.key, all.join(", "))))
}

// ---------------------------------------------------------------------------
// Items
// ---------------------------------------------------------------------------

pub const ITEM_KEYS: [&str; 13] = ["type", "damage", "armor", "heals", "swing", "pace", "effect", "bonus", "price", "text", "picture", "look", "moves"];
/// What an item can add while it is worn, held (or, for a thing, carried).
pub const BONUS_KEYS: [&str; 5] = ["attack", "defense", "speed", "maxHealth", "grip"];

/// The word for a kind of item in a card.
pub fn kind_word(k: Kind) -> &'static str {
    match k {
        Kind::Thing => "thing",
        Kind::Food => "food",
        Kind::Tool => "tool",
        Kind::Weapon => "weapon",
        Kind::Shield => "shield",
        Kind::Body => "clothes",
        Kind::Head => "hat",
    }
}

pub fn item_card(i: &Item) -> String {
    let mut o = String::new();
    line(&mut o, "type", js::text(kind_word(i.kind)));
    match i.kind {
        Kind::Weapon => {
            line(&mut o, "damage", js::num(i.damage() as f64));
            line(&mut o, "swing", js::text(&i.swing.name().to_lowercase()));
            if !i.pace.is_normal() {
                line(&mut o, "pace", js::text(&i.pace.name().to_lowercase()));
            }
        }
        k if k.worn() => line(&mut o, "armor", js::num(i.power as f64)),
        Kind::Food => line(&mut o, "heals", js::num(i.power as f64)),
        _ => {}
    }
    if !i.effect.trim().is_empty() {
        line(&mut o, "effect", effects_val(&i.effect).code());
    }
    if !i.bonus.is_empty() {
        line(&mut o, "bonus", Val::Map(i.bonus.iter().map(|(k, v)| (k.clone(), Val::Num(*v))).collect()).code());
    }
    line(&mut o, "price", js::num(i.price as f64));
    if !i.text.trim().is_empty() {
        line(&mut o, "text", js::text(i.text.trim()));
    }
    o
}

pub fn apply_item(i: &mut Item, set: &[Setting]) -> Result<(), Wrong> {
    // the type first: it says what the numbers mean
    let mut set: Vec<&Setting> = set.iter().collect();
    set.sort_by_key(|s| s.key != "type");
    for s in set {
        match s.key.as_str() {
            "type" | "kind" => {
                let words: Vec<&str> = Kind::ALL.iter().map(|k| kind_word(*k)).collect();
                let w = match need_text(s)?.trim().to_lowercase().as_str() {
                    "armor" | "body" | "coat" => "clothes",
                    "head" | "helmet" => "hat",
                    "potion" | "drink" => "food",
                    "sword" => "weapon",
                    _ => choice(s, &words)?,
                };
                i.kind = Kind::ALL[words.iter().position(|x| *x == w).unwrap_or(0)];
            }
            "damage" => {
                i.power = need_num(s)?.round().clamp(1.0, 999.0) as i32 - 1;
                if i.kind == Kind::Thing {
                    i.kind = Kind::Weapon;
                }
            }
            "armor" => i.power = need_num(s)?.round().clamp(0.0, 90.0) as i32,
            "heals" => {
                i.power = need_num(s)?.round().clamp(0.0, 999.0) as i32;
                if i.kind == Kind::Thing {
                    i.kind = Kind::Food;
                }
            }
            "swing" => {
                let w = choice(s, &["slash", "stab", "chop", "spin", "throw"])?;
                i.swing = Swing::parse(w).unwrap_or_default();
            }
            "pace" => {
                let names: Vec<String> = Pace::ALL.iter().map(|p| p.name().to_lowercase()).collect();
                let words: Vec<&str> = names.iter().map(|n| n.as_str()).collect();
                let w = choice(s, &words)?;
                i.pace = Pace::ALL[words.iter().position(|x| *x == w).unwrap_or(0)];
            }
            "effect" => i.effect = val_effects(&s.val).ok_or_else(|| (s.line, "effect: write it like { freeze: 2 }: what, and how many seconds".to_string()))?,
            "bonus" => {
                let Val::Map(m) = &s.val else { return Err((s.line, "bonus: write it like { speed: 1, attack: 2 }".into())) };
                i.bonus.clear();
                for (k, v) in m {
                    let Some(key) = BONUS_KEYS.iter().find(|b| b.eq_ignore_ascii_case(k)) else {
                        return Err((s.line, format!("bonus: there is no \"{k}\". It can be: {}", BONUS_KEYS.join(", "))));
                    };
                    let n = v.num().ok_or_else(|| (s.line, format!("bonus: {k} needs a number")))?;
                    i.bonus.insert(key.to_string(), n);
                }
            }
            "price" => i.price = need_num(s)?.round().max(0.0) as i64,
            "text" => i.text = need_text(s)?,
            "picture" => i.pic = need_text(s)?,
            "look" => i.look = need_text(s)?,
            "moves" => i.anim = crate::anim::Loop::parse(&need_text(s)?).ok_or_else(|| (s.line, "moves: try float, bounce, spin, sway, pulse, twinkle or still".to_string()))?,
            _ => return Err(unknown(s, &ITEM_KEYS, "An item")),
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Things on the map: the settings of their behavior
// ---------------------------------------------------------------------------

/// How a setting is called in a card and in a script (me.useUp).
pub fn param_word(key: &str) -> String {
    crate::lua_to_js::camel(key)
}

fn param_val(kind: ParamKind, v: &str) -> Val {
    match kind {
        ParamKind::Lines => Val::List(behaviors::split_lines(v).into_iter().map(Val::Str).collect()),
        ParamKind::Number => Val::Num(behaviors::parse_num(v)),
        ParamKind::Bool => Val::Bool(behaviors::parse_bool(v)),
        ParamKind::Drops => drops_val(&parse_drops(v)),
        ParamKind::Effect => effects_val(v),
        _ => Val::Str(v.trim().to_string()),
    }
}

/// The settings of a thing. `all`: also those that are not changed.
pub fn object_card(o: &Object, all: bool) -> String {
    let mut s = String::new();
    for p in behaviors::get(&o.behavior).params {
        let v = o.params.get(p.key).map(|v| v.as_str()).unwrap_or(p.default);
        // what is empty anyway only shows when it is used
        let nothing = |v: &str| v.trim().is_empty() || p.kind == ParamKind::Bool && !behaviors::parse_bool(v);
        let quiet = nothing(v) && nothing(p.default) || p.key == "bar" && v.trim() == p.default;
        if all || !quiet {
            line(&mut s, &param_word(p.key), param_val(p.kind, v).code());
        }
    }
    s
}

pub fn apply_object(o: &mut Object, set: &[Setting]) -> Result<(), Wrong> {
    let def = behaviors::get(&o.behavior);
    let words: Vec<String> = def.params.iter().map(|p| param_word(p.key)).collect();
    for s in set {
        let Some(k) = words.iter().position(|w| *w == s.key).or_else(|| def.params.iter().position(|p| p.key == s.key)) else {
            let known: Vec<&str> = words.iter().map(|w| w.as_str()).collect();
            return Err(unknown(s, &known, &format!("\"{}\"", def.name)));
        };
        let p = &def.params[k];
        let v = match p.kind {
            ParamKind::Number => js::num(need_num(s)?),
            ParamKind::Bool => s.val.yes().to_string(),
            ParamKind::Lines => match &s.val {
                Val::List(l) => l.iter().filter_map(|v| v.str()).collect::<Vec<_>>().join("\n"),
                _ => need_text(s)?,
            },
            ParamKind::Drops => drops_text(&val_drops(&s.val).ok_or_else(|| (s.line, format!("{}: write it like {{ Heart: 25, Gold: 50 }}: what, and how often out of 100", s.key)))?),
            ParamKind::Effect => val_effects(&s.val).ok_or_else(|| (s.line, format!("{}: write it like {{ poison: 4 }}: what, and how many seconds", s.key)))?,
            ParamKind::Choice(all) => choice(s, all)?.to_string(),
            _ if matches!(s.val, Val::Nil) => String::new(),
            _ => need_text(s)?,
        };
        o.params.insert(p.key.to_string(), v);
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// The player
// ---------------------------------------------------------------------------

pub const PLAYER_KEYS: [&str; 12] = ["health", "attack", "defense", "speed", "levels", "xpNeeded", "sword", "swordItem", "jump", "jumpItem", "healthBar", "numbers"];

pub fn player_card(s: &Settings) -> String {
    let mut o = String::new();
    line(&mut o, "health", js::num(s.max_hp as f64));
    line(&mut o, "attack", js::num(s.attack as f64));
    line(&mut o, "defense", js::num(s.defense as f64));
    line(&mut o, "speed", js::num(s.player_speed as f64));
    line(&mut o, "levels", s.levels.to_string());
    if s.levels {
        line(&mut o, "xpNeeded", js::num(s.xp_needed as f64));
    }
    line(&mut o, "sword", s.can_attack.to_string());
    if !s.attack_item.trim().is_empty() {
        line(&mut o, "swordItem", js::text(s.attack_item.trim()));
    }
    line(&mut o, "jump", s.can_jump.to_string());
    if !s.jump_item.trim().is_empty() {
        line(&mut o, "jumpItem", js::text(s.jump_item.trim()));
    }
    if s.health_as_bar {
        line(&mut o, "healthBar", "true".into());
    }
    if !s.hit_numbers {
        line(&mut o, "numbers", "false".into());
    }
    o
}

pub fn apply_player(p: &mut Settings, set: &[Setting]) -> Result<(), Wrong> {
    for s in set {
        match s.key.as_str() {
            "health" | "maxHealth" => p.max_hp = need_num(s)?.round().clamp(1.0, 999.0) as i32,
            "attack" => p.attack = need_num(s)?.round().clamp(1.0, 999.0) as i32,
            "defense" => p.defense = need_num(s)?.round().clamp(0.0, 90.0) as i32,
            "speed" => p.player_speed = need_num(s)?.clamp(1.0, 20.0) as f32,
            "levels" => p.levels = s.val.yes(),
            "xpNeeded" => p.xp_needed = need_num(s)?.round().clamp(1.0, 99999.0) as i32,
            "sword" => p.can_attack = s.val.yes(),
            "swordItem" => p.attack_item = need_text(s)?,
            "jump" => p.can_jump = s.val.yes(),
            "jumpItem" => p.jump_item = need_text(s)?,
            "healthBar" => p.health_as_bar = s.val.yes(),
            "numbers" => p.hit_numbers = s.val.yes(),
            _ => return Err(unknown(s, &PLAYER_KEYS, "The player")),
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Card + code
// ---------------------------------------------------------------------------

/// Take the card out of a text: `apply` gets the settings, the code stays.
/// With a mistake in it nothing changes.
pub fn split(text: &str, apply: impl FnOnce(&[Setting]) -> Result<(), Wrong>) -> Result<String, Wrong> {
    let (set, code) = js::settings(text).map_err(|e| (e.line, e.msg))?;
    if set.is_empty() {
        return Ok(text.to_string());
    }
    apply(&set)?;
    Ok(code.trim_start_matches(['\n', '\r']).to_string())
}

/// The text of a thing: its card, a free line, its code.
pub fn join(card: String, code: &str) -> String {
    if code.trim().is_empty() {
        return card;
    }
    if card.is_empty() {
        return code.to_string();
    }
    format!("{card}\n{code}")
}

pub fn item_text(i: &Item) -> String {
    join(item_card(i), &i.script)
}
pub fn set_item_text(i: &mut Item, text: &str) -> Result<(), Wrong> {
    let mut n = i.clone();
    // what is not in the card any more is gone
    (n.effect, n.text, n.price) = (String::new(), String::new(), 0);
    n.bonus.clear();
    n.pace = Pace::Normal;
    n.script = split(text, |s| apply_item(&mut n, s))?;
    *i = n;
    Ok(())
}

pub fn object_text(o: &Object) -> String {
    join(object_card(o, false), &o.script)
}
pub fn set_object_text(o: &mut Object, text: &str) -> Result<(), Wrong> {
    let mut n = o.clone();
    for p in behaviors::get(&o.behavior).params {
        n.params.insert(p.key.into(), p.default.into());
    }
    n.script = split(text, |s| apply_object(&mut n, s))?;
    *o = n;
    Ok(())
}
pub fn player_text(p: &Project) -> String {
    join(player_card(&p.settings), &p.player_script)
}
pub fn set_player_text(p: &mut Project, text: &str) -> Result<(), Wrong> {
    let mut n = p.settings.clone();
    let normal = Settings::default();
    (n.attack, n.defense, n.levels) = (normal.attack, normal.defense, false);
    (n.can_attack, n.can_jump) = (false, false);
    (n.attack_item, n.jump_item) = (String::new(), String::new());
    (n.health_as_bar, n.hit_numbers) = (false, true);
    let code = split(text, |s| apply_player(&mut n, s))?;
    (p.settings, p.player_script) = (n, code);
    Ok(())
}

/// Cards that were left in the scripts (written by hand, or in a project of somebody else) become settings.
pub fn collect(proj: &mut Project) {
    for i in &mut proj.items {
        let mut n = i.clone();
        if let Ok(code) = split(&i.script, |s| apply_item(&mut n, s)) {
            n.script = code;
            *i = n;
        }
    }
    for o in proj.maps.iter_mut().flat_map(|m| m.objects.iter_mut()).filter(|o| crate::actions::is_action(&o.behavior)) {
        let mut n = o.clone();
        if let Ok(code) = split(&o.script, |s| apply_object(&mut n, s)) {
            n.script = code;
            *o = n;
        }
    }
    let mut n = proj.settings.clone();
    if let Ok(code) = split(&proj.player_script, |s| apply_player(&mut n, s)) {
        proj.settings = n;
        proj.player_script = code;
    }
}

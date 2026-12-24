//! Items: everything the player can carry, eat, use or wear, in one place (the Items tab).
//!
//! An item is a name, a picture, what kind of thing it is, some numbers and a script. All of
//! it but the name can be written as text, too (cards.rs). What an item does when it is used
//! is a script like everything else: `ready()` gives the ready-made part, the item's own
//! script goes on top of it. These functions can be in it: got(), interact(), hit(), update().

use crate::anim::{Loop, Pace, Swing};
use crate::behaviors::{self, ParamKind};
use crate::pack;
use crate::project::{ItemStack, Project};
use crate::story::{ActKind, CondKind};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    #[default]
    Thing,
    Food,
    Tool,
    Weapon,
    Shield,
    Body,
    Head,
}

impl Kind {
    pub const ALL: [Kind; 7] = [Kind::Thing, Kind::Food, Kind::Tool, Kind::Weapon, Kind::Shield, Kind::Body, Kind::Head];
    pub fn name(self) -> &'static str {
        match self {
            Kind::Thing => "Thing",
            Kind::Food => "Food",
            Kind::Tool => "Tool",
            Kind::Weapon => "Weapon",
            Kind::Shield => "Shield",
            Kind::Body => "Clothes",
            Kind::Head => "Hat",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            Kind::Thing => "💎",
            Kind::Food => "🍎",
            Kind::Tool => "🔧",
            Kind::Weapon => "⚔",
            Kind::Shield => "🛡",
            Kind::Body => "👕",
            Kind::Head => "🎩",
        }
    }
    pub fn about(self) -> &'static str {
        match self {
            Kind::Thing => "To keep, to trade or to open something: a key, a gem, a letter.",
            Kind::Food => "Heals the player and is used up.",
            Kind::Tool => "Can be used again and again. V uses it. Its script says what happens.",
            Kind::Weapon => "The player holds it. Z swings it.",
            Kind::Shield => "The player holds it. It stops some of the hits.",
            Kind::Body => "The player wears it. It stops some of the hits.",
            Kind::Head => "The player wears it. It stops some of the hits.",
        }
    }
    /// Goes on the player.
    pub fn worn(self) -> bool {
        matches!(self, Kind::Weapon | Kind::Shield | Kind::Body | Kind::Head)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Item {
    pub name: String,
    pub kind: Kind,
    /// Food: half hearts it heals. Weapon: how much harder it hits. Worn: hits out of 100 it stops.
    pub power: i32,
    pub price: i64,
    /// What the player reads about it.
    pub text: String,
    /// Its picture ("" = the sprite with the same name).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub pic: String,
    /// The sprite drawn on the player who wears it.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub look: String,
    /// How it moves when it lies on the map.
    #[serde(skip_serializing_if = "Loop::is_still")]
    pub anim: Loop,
    /// How a weapon is used, and how fast.
    pub swing: Swing,
    #[serde(skip_serializing_if = "Pace::is_normal")]
    pub pace: Pace,
    /// What it does to who it hits (food: to who eats it): "freeze 2".
    #[serde(skip_serializing_if = "String::is_empty")]
    pub effect: String,
    /// What it adds while the player wears or carries it: attack, defense, speed, maxHealth, and grip (no sliding on ice).
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub bonus: BTreeMap<String, f64>,
    /// Its own code, on top of the ready-made one: got(), interact(), hit(), update().
    #[serde(skip_serializing_if = "String::is_empty")]
    pub script: String,
}

/// Gear of projects made before there were items.
#[derive(Clone, Debug, Deserialize, Serialize, Default)]
#[serde(default)]
pub struct OldGear {
    item: String,
    slot: String,
    look: String,
    power: i32,
}

pub fn index(proj: &Project, name: &str) -> Option<usize> {
    let n = name.trim();
    if n.is_empty() {
        return None;
    }
    proj.items.iter().position(|i| i.name.trim().eq_ignore_ascii_case(n))
}
pub fn find<'a>(proj: &'a Project, name: &str) -> Option<&'a Item> {
    index(proj, name).map(|i| &proj.items[i])
}

/// The sprite that shows an item. "Gate Key" falls back to "Key", "Red Gem" to "Gem".
pub fn pic(proj: &Project, name: &str) -> Option<usize> {
    find(proj, name)
        .and_then(|i| proj.sprite_index(&i.pic))
        .or_else(|| proj.sprite_index(name.trim()))
        .or_else(|| proj.sprites.iter().position(|s| s.name.eq_ignore_ascii_case(name.trim())))
        .or_else(|| name.split_whitespace().last().and_then(|l| proj.sprite_index(l)))
}

impl Item {
    pub fn about(&self) -> String {
        if self.text.trim().is_empty() {
            let an = if self.name.starts_with(|c: char| "AEIOUaeiou".contains(c)) { "an" } else { "a" };
            return format!("It's {an} {}.", self.name);
        }
        self.text.trim().to_string()
    }
    /// How hard a weapon hits (in the hand of a player without any other strength).
    pub fn damage(&self) -> i32 {
        self.power + 1
    }
    /// The ready-made code for this kind of item.
    pub fn ready(&self) -> &'static str {
        match self.kind {
            Kind::Thing => {
                r#"// The player looks at it in the item menu.
interact() {
  say(item.text)              // what you wrote about it
}
"#
            }
            Kind::Food => {
                r#"// The player eats or drinks it: V, or in the item menu.
interact() {
  if (player.health >= player.maxHealth && !item.effect) {
    say("You are not hurt.")
  } else {
    player.take(item)         // one is gone
    player.heal(item.heals)
    player.status(item.effect)
    sound("heal")
  }
}
"#
            }
            Kind::Tool => {
                r#"// The player uses it: V, or in the item menu.
interact() {
  say(item.text)              // write here what it does
}
"#
            }
            Kind::Weapon => {
                r#"// Take it in the hand, or put it away.
interact() {
  if (player.wearing(item)) player.takeOff(item)
  else player.wear(item)
  sound("select")
}

// It hits something. (The damage is done by the monster's own hit().)
hit(target) {
  target.status(item.effect)
}
"#
            }
            _ => {
                r#"// Put it on, or take it off.
interact() {
  if (player.wearing(item)) player.takeOff(item)
  else player.wear(item)
  sound("select")
}
"#
            }
        }
    }
    /// Does its own script have this function?
    pub fn has(&self, func: &str) -> bool {
        !self.script.trim().is_empty() && has_function(&self.script, self.plain(), func)
    }
    /// A script without any function is what happens when the player uses it, or gets it.
    pub fn plain(&self) -> &'static str {
        if matches!(self.kind, Kind::Food | Kind::Tool) {
            "interact"
        } else {
            "got"
        }
    }
    /// It does something of its own when it is used (used() is the old name).
    pub fn has_use(&self) -> bool {
        self.has("interact") || self.has("used")
    }
    /// Stays in the menu when it is chosen (instead of closing it).
    pub fn quiet(&self) -> bool {
        (self.kind.worn() || self.kind == Kind::Food) && !self.has_use()
    }
    /// V uses it again.
    pub fn handy(&self) -> bool {
        matches!(self.kind, Kind::Food | Kind::Tool) || self.kind == Kind::Thing && self.has_use()
    }
}

/// Is there a function with this name in the script? `plain`: the function that a script
/// without functions is.
pub fn has_function(code: &str, plain: &str, func: &str) -> bool {
    if code.trim().is_empty() {
        return false;
    }
    match crate::js::compile(code, crate::js::Mode::Plain(plain)) {
        Ok(c) => c.names.iter().any(|n| n == func || crate::lua_to_js::snake(n) == func),
        // old Lua, or a mistake in it
        Err(_) => code.lines().any(|l| l.split("--").next().unwrap_or("").split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == func)),
    }
}

// ---------------------------------------------------------------------------
// The items of the texture pack
// ---------------------------------------------------------------------------

/// What the gear of the texture pack does: name, power, how it is swung, how fast.
const GEAR: [(&str, i32, Swing, Pace); 45] = [
    ("Dagger", 0, Swing::Stab, Pace::Fast),
    ("Bone Knife", 0, Swing::Slash, Pace::Fast),
    ("Gnarled Staff", 0, Swing::Chop, Pace::Normal),
    ("Short Sword", 1, Swing::Slash, Pace::Normal),
    ("Curved Saber", 1, Swing::Slash, Pace::Fast),
    ("Rapier", 1, Swing::Stab, Pace::Fast),
    ("Hand Axe", 1, Swing::Chop, Pace::Normal),
    ("Spear", 1, Swing::Stab, Pace::Normal),
    ("Spiked Club", 1, Swing::Chop, Pace::Normal),
    ("Star Wand", 1, Swing::Slash, Pace::Normal),
    ("Notched Broadsword", 2, Swing::Slash, Pace::Slow),
    ("Double Axe", 2, Swing::Spin, Pace::Slow),
    ("War Hammer", 2, Swing::Chop, Pace::Slow),
    ("Trident", 2, Swing::Stab, Pace::Normal),
    ("Halberd", 2, Swing::Spin, Pace::Normal),
    ("Crystal Staff", 2, Swing::Slash, Pace::Normal),
    ("Boomerang", 0, Swing::Throw, Pace::Normal),
    ("Pinwheel Blade", 1, Swing::Throw, Pace::Fast),
    ("Candy Cane Sword", 1, Swing::Slash, Pace::Normal),
    ("Icicle Blade", 2, Swing::Stab, Pace::Fast),
    ("Snowball", 0, Swing::Throw, Pace::Fast),
    ("Wooden Shield", 10, Swing::Slash, Pace::Normal),
    ("Shell Shield", 12, Swing::Slash, Pace::Normal),
    ("Round Iron Shield", 15, Swing::Slash, Pace::Normal),
    ("Knight Shield", 20, Swing::Slash, Pace::Normal),
    ("Sun Shield", 22, Swing::Slash, Pace::Normal),
    ("Tower Shield", 25, Swing::Slash, Pace::Normal),
    ("Snowflake Shield", 18, Swing::Slash, Pace::Normal),
    ("Leather Tunic", 10, Swing::Slash, Pace::Normal),
    ("Wizard Robe", 8, Swing::Slash, Pace::Normal),
    ("Fox Cloak", 12, Swing::Slash, Pace::Normal),
    ("Chest Plate", 20, Swing::Slash, Pace::Normal),
    ("Royal Armor", 25, Swing::Slash, Pace::Normal),
    ("Dragon Scale", 30, Swing::Slash, Pace::Normal),
    ("Warm Coat", 12, Swing::Slash, Pace::Normal),
    ("Leather Cap", 5, Swing::Slash, Pace::Normal),
    ("Wizard Hat", 6, Swing::Slash, Pace::Normal),
    ("Fox Hood", 7, Swing::Slash, Pace::Normal),
    ("Bobble Hat", 6, Swing::Slash, Pace::Normal),
    ("Crown", 8, Swing::Slash, Pace::Normal),
    ("Iron Helmet", 12, Swing::Slash, Pace::Normal),
    ("Horned Helmet", 14, Swing::Slash, Pace::Normal),
    ("Bomb", 2, Swing::Throw, Pace::Slow),
    ("Whip", 0, Swing::Spin, Pace::Fast),
    ("Sword", 0, Swing::Slash, Pace::Normal),
];

const WORN: &str = " (worn)";

fn kind_of_look(group: &str) -> Option<Kind> {
    Some(match group {
        "Worn weapon" => Kind::Weapon,
        "Worn shield" => Kind::Shield,
        "Worn body" => Kind::Body,
        "Worn head" => Kind::Head,
        _ => return None,
    })
}

/// Everything in the texture pack that shows on the player: (item, kind).
pub fn wearable_in_pack() -> Vec<(String, Kind)> {
    pack::get().pieces.iter().filter_map(|p| Some((p.name.strip_suffix(WORN)?.to_string(), kind_of_look(&p.group)?))).collect()
}

/// A new thing with a picture of its own and a script.
pub fn add_new(proj: &mut Project, name: &str, pic: &str, text: &str, script: &str) {
    proj.items.push(Item { name: name.into(), pic: pic.into(), text: text.into(), script: script.into(), ..Default::default() });
}

/// A finished item for something from the texture pack. The game gets its pictures too.
/// Gives its place in the list; None when the pack has no such item.
pub fn add_from_pack(proj: &mut Project, name: &str) -> Option<usize> {
    let pack = pack::get();
    if let Some(i) = index(proj, name) {
        return Some(i);
    }
    let piece = pack.find(name).filter(|i| pack.pieces[*i].kind == "item");
    let worn = pack.find(&format!("{name}{WORN}"));
    if piece.is_none() && worn.is_none() {
        return None;
    }
    let mut it = Item { name: name.into(), ..Default::default() };
    if let Some(i) = piece {
        pack::sprite(proj, i);
        (it.kind, it.power, it.price) = match pack.pieces[i].group.as_str() {
            "Food" => (Kind::Food, if ["Stew Bowl", "Berry Pie", "Cake Slice", "Drumstick", "Christmas Pudding", "Hot Cocoa"].contains(&name) { 4 } else { 2 }, 5),
            "Potions" => (Kind::Food, if name == "Heart Bottle" { 40 } else { 6 }, 15),
            "Tools" if name.ends_with("Key") => (Kind::Thing, 0, 10),
            "Tools" => (Kind::Tool, 0, 15),
            "Treasure" => (Kind::Thing, 0, 25),
            _ => (Kind::Thing, 0, 3),
        };
    }
    if let Some(g) = GEAR.iter().find(|g| g.0 == name) {
        (it.power, it.swing, it.pace) = (g.1, g.2, g.3);
        if it.swing == Swing::Throw {
            it.kind = Kind::Weapon;
        }
    }
    if let Some(i) = worn {
        it.kind = kind_of_look(&pack.pieces[i].group).unwrap_or(Kind::Weapon);
        it.look = pack::sprite(proj, i);
    }
    if it.kind.worn() {
        it.price = if it.kind == Kind::Weapon { 20 + 20 * it.power as i64 } else { 10 + 2 * it.power as i64 };
    }
    if name == "Lantern" {
        // an example of an item with a script
        it.script = "// A lantern shines in the dark as soon as you have it.\ngot() {\n  player.glow(5)              // how many tiles far\n}\n".into();
        it.text = "It shines in the dark.".into();
    }
    proj.items.push(it);
    Some(proj.items.len() - 1)
}

// ---------------------------------------------------------------------------
// Keeping the list complete
// ---------------------------------------------------------------------------

/// Every place in the game that names an item.
fn each_name(proj: &mut Project, f: &mut dyn FnMut(&mut String)) {
    let s = &mut proj.settings;
    for it in &mut s.start_items {
        f(&mut it.name);
    }
    f(&mut s.attack_item);
    f(&mut s.jump_item);
    for o in proj.maps.iter_mut().flat_map(|m| m.objects.iter_mut()) {
        for pd in behaviors::get(&o.behavior).params {
            let Some(v) = o.params.get_mut(pd.key) else { continue };
            match pd.kind {
                ParamKind::Item => f(v),
                ParamKind::Drops => {
                    let mut d = crate::cards::parse_drops(v);
                    d.iter_mut().for_each(|d| f(&mut d.item));
                    *v = crate::cards::drops_text(&d);
                }
                _ => {}
            }
        }
    }
    let acts = |acts: &mut Vec<crate::story::Act>, f: &mut dyn FnMut(&mut String)| {
        for a in acts.iter_mut().filter(|a| matches!(a.kind, ActKind::Give | ActKind::Take)) {
            f(&mut a.name);
        }
    };
    for n in proj.dialogs.iter_mut().flat_map(|d| d.nodes.iter_mut()) {
        acts(&mut n.acts, f);
        for c in &mut n.choices {
            acts(&mut c.acts, f);
            if matches!(c.show_if.kind, CondKind::HasItem | CondKind::NoItem) {
                f(&mut c.show_if.name);
            }
        }
    }
    for e in proj.screens.iter_mut().flat_map(|s| s.elems.iter_mut()) {
        acts(&mut e.acts, f);
        if matches!(e.show_if.kind, CondKind::HasItem | CondKind::NoItem) {
            f(&mut e.show_if.name);
        }
    }
}

/// Hearts go straight to the player's health: they are not carried around.
pub fn is_heart(name: &str) -> bool {
    matches!(name.trim().to_ascii_lowercase().as_str(), "heart" | "heart container")
}

/// Every item that is used somewhere is in the list.
pub fn collect(proj: &mut Project) {
    let mut names: Vec<String> = vec!["Gold".into()];
    each_name(proj, &mut |n| {
        if !n.trim().is_empty() && !is_heart(n) {
            names.push(n.trim().to_string());
        }
    });
    for n in names {
        if index(proj, &n).is_none() {
            let text = if n == "Gold" { "Shiny! Shops want it.".into() } else { String::new() };
            proj.items.push(Item { name: n, text, ..Default::default() });
        }
    }
}

/// Old projects kept what can be worn in a list of its own.
pub fn from_old_gear(proj: &mut Project) {
    for g in std::mem::take(&mut proj.gear) {
        if g.item.trim().is_empty() || index(proj, &g.item).is_some() {
            continue;
        }
        let kind = match g.slot.as_str() {
            "shield" => Kind::Shield,
            "body" => Kind::Body,
            "head" => Kind::Head,
            _ => Kind::Weapon,
        };
        let (swing, pace) = GEAR.iter().find(|x| x.0 == g.item).map(|x| (x.2, x.3)).unwrap_or_default();
        proj.items.push(Item { name: g.item, kind, power: g.power, look: g.look, swing, pace, ..Default::default() });
    }
}

/// Give an item another name, everywhere.
pub fn rename(proj: &mut Project, i: usize, new: &str) {
    let old = std::mem::replace(&mut proj.items[i].name, new.to_string());
    if old == new || old.trim().is_empty() || new.trim().is_empty() {
        return;
    }
    if proj.items[i].pic.is_empty() && proj.sprite_index(new).is_none() && proj.sprite_index(&old).is_some() {
        proj.items[i].pic = old.clone(); // keeps its picture
    }
    each_name(proj, &mut |n| {
        if n.trim().eq_ignore_ascii_case(old.trim()) {
            *n = new.to_string();
        }
    });
    // scripts name items in quotes
    let (a, b) = (format!("\"{old}\""), format!("\"{new}\""));
    let fix = |s: &mut String| {
        if s.contains(&a) {
            *s = s.replace(&a, &b);
        }
    };
    proj.items.iter_mut().for_each(|i| fix(&mut i.script));
    proj.maps.iter_mut().for_each(|m| {
        fix(&mut m.script);
        m.objects.iter_mut().for_each(|o| fix(&mut o.script));
    });
    fix(&mut proj.game_script);
    fix(&mut proj.player_script);
}

/// How many the player has when a new game starts.
pub fn start_count(proj: &Project, name: &str) -> i64 {
    proj.settings.start_items.iter().filter(|s| s.name.eq_ignore_ascii_case(name)).map(|s| s.count).sum()
}
pub fn set_start_count(proj: &mut Project, name: &str, n: i64) {
    proj.settings.start_items.retain(|s| !s.name.eq_ignore_ascii_case(name));
    if n > 0 {
        proj.settings.start_items.push(ItemStack { name: name.into(), count: n });
    }
}

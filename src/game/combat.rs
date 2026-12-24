//! Action combat, Zelda style: the sword, enemies, pots and bushes, drops and thrown pots.
//!
//! The engine does the moving, bumping and drawing. WHAT everything does (when the sword
//! swings, how a monster hunts, when a shutter door opens) is a script: see actions.rs for
//! the ready-made code, which the Scripts tab shows and lets you change.
use super::*;
use crate::anim::{Pace, Swing as Style};
use crate::behaviors;
use mlua::Value;


#[derive(Clone, Debug)]
pub struct Swing {
    pub t: f32,
    pub dir: Dir,
    pub hit: Vec<usize>,
    /// How hard it hits.
    pub power: i32,
    pub style: Style,
    pub time: f32,
}

#[derive(Clone, Debug)]
pub enum ShotKind {
    /// What a monster shoots: a rock, or a picture of its own.
    Rock(Option<usize>),
    /// A thrown weapon: its picture.
    Weapon(Option<usize>),
    /// A thrown pot: its sprite and the object it was.
    Pot(Option<usize>, usize),
}

#[derive(Clone, Debug)]
pub struct Shot {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub t: f32,
    pub life: f32,
    /// How hard it hits.
    pub power: i32,
    pub kind: ShotKind,
    /// What else it does to the player: "poison 4".
    pub effect: String,
}

/// Something a script must hear about next (it can't be called while the world is busy).
#[derive(Clone, Debug, PartialEq)]
pub enum Hook {
    /// Monster i ran out of health: defeated()
    Defeated(usize),
    /// Pot or bush i is in pieces: broken()
    Broken(usize),
    /// The player got hit: hurt(amount, effect) in the Player script.
    Hurt(i32, String),
    /// Enough XP for the next level: levelUp() in the Player script.
    LevelUp,
    /// use() in the Player script: talk to the thing in front.
    Use,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FxKind {
    Poof,
    Shards,
    Leaves,
    Spark,
    Dust,
}

#[derive(Clone, Debug)]
pub struct Effect {
    pub x: f32,
    pub y: f32,
    pub t: f32,
    pub kind: FxKind,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Loot {
    Heart,
    Gold(i64),
    Item(String),
}

/// Something on the ground: it pops out of where it was, or falls out of the sky, bounces
/// twice and lies still. When the player comes close it flies to them.
#[derive(Clone, Debug)]
pub struct Drop {
    /// Where it comes to lie.
    pub x: f32,
    pub y: f32,
    pub t: f32,
    pub loot: Loot,
    pub from: (f32, f32),
    pub sky: bool,
    /// How often it hit the ground.
    pub bounced: u8,
    /// How fast it flies to the player.
    pub pull: f32,
}

impl Drop {
    /// The jumps of the way down: seconds and height in dots.
    fn jumps(&self) -> [(f32, f32); 3] {
        if self.sky {
            [(0.9, 130.0), (0.34, 12.0), (0.2, 4.0)]
        } else {
            [(0.42, 20.0), (0.24, 7.0), (0.15, 2.5)]
        }
    }
    /// Where it is now: on the ground, how high over it, and how often it hit the ground.
    pub fn now(&self) -> (f32, f32, f32, u8) {
        let all: f32 = self.jumps().iter().map(|j| j.0).sum();
        let k = 1.0 - (1.0 - (self.t / all).min(1.0)).powi(2);
        let (x, y) = (self.from.0 + (self.x - self.from.0) * k, self.from.1 + (self.y - self.from.1) * k);
        let mut t = self.t;
        for (i, (secs, high)) in self.jumps().into_iter().enumerate() {
            if t < secs {
                let u = t / secs;
                let z = if i == 0 && self.sky { high * (1.0 - u * u) } else { high * 4.0 * u * (1.0 - u) };
                return (x, y, z, i as u8);
            }
            t -= secs;
        }
        (x, y, 0.0, 3)
    }
    fn name(&self) -> &str {
        match &self.loot {
            Loot::Heart => "Heart",
            Loot::Gold(_) => "Gold",
            Loot::Item(n) => n,
        }
    }
}

/// Something the player just got: it flies from whoever gave it over the player's head.
#[derive(Clone, Debug)]
pub struct Pop {
    pub name: String,
    pub count: i64,
    /// When it starts (in the time of the world).
    pub at: f64,
    pub from: Option<(f32, f32)>,
}
/// How long one can be seen.
const POP_TIME: f64 = 1.1;

#[derive(Clone, Copy, Debug)]
pub struct Print {
    pub x: f32,
    pub y: f32,
    pub t: f32,
}

/// Fighting state of the current map.
#[derive(Clone, Debug, Default)]
pub struct Combat {
    pub swing: Option<Swing>,
    pub shots: Vec<Shot>,
    pub effects: Vec<Effect>,
    pub drops: Vec<Drop>,
    pub pops: Vec<Pop>,
    /// Footprints, and where everybody made the last one (the player comes last).
    pub prints: Vec<Print>,
    pub last_print: Vec<(f32, f32)>,
    /// The pot the player holds over its head.
    pub carry: Option<usize>,
    /// Player knockback: velocity and time left.
    pub knock: Option<(f32, f32, f32)>,
    pub had_enemies: bool,
    pub cleared: bool,
    pub hooks: Vec<Hook>,
    pub numbers: Vec<stats::Number>,
}

/// What got hit this frame.
#[derive(Default)]
pub struct Outcome {
    /// (object, strength, where the hit came from, with the player's weapon)
    pub hits: Vec<(usize, i32, (f32, f32), bool)>,
    pub switches: Vec<usize>,
}

/// An object setting, or the behavior's default.
pub fn prm(o: &Object, key: &str) -> String {
    if let Some(v) = o.params.get(key) {
        return v.clone();
    }
    behaviors::get(&o.behavior).params.iter().find(|p| p.key == key).map(|p| p.default.to_string()).unwrap_or_default()
}
pub fn prm_num(o: &Object, key: &str, def: f32) -> f32 {
    prm(o, key).trim().parse::<f32>().unwrap_or(def)
}
pub fn is_enemy(a: &Actor) -> bool {
    a.obj.behavior == "enemy"
}
pub fn alive_enemy(a: &Actor) -> bool {
    is_enemy(a) && a.visible && !a.dead
}
/// The mark that keeps a "stays defeated" enemy gone.
pub fn defeat_mark(map: &str, id: u32) -> String {
    format!("defeated {map}#{id}")
}

type Bx = (f32, f32, f32, f32);

/// The body of an actor standing at (fx, fy), in pixels.
fn box_at(a: &Actor, fx: f32, fy: f32) -> Bx {
    let s = a.size as f32;
    if s <= 16.0 {
        (fx + 2.0, fy + 4.0, fx + 14.0, fy + 15.0)
    } else {
        let half = s / 2.0 - 3.0;
        (fx + 8.0 - half, fy + 16.0 - s * 0.7, fx + 8.0 + half, fy + 15.0)
    }
}
pub fn actor_box(a: &Actor) -> Bx {
    box_at(a, a.fx, a.fy)
}
fn tile_box(a: &Actor) -> Bx {
    (a.fx + 1.0, a.fy + 1.0, a.fx + 15.0, a.fy + 15.0)
}
fn overlap(a: Bx, b: Bx) -> bool {
    a.0 < b.2 && a.2 > b.0 && a.1 < b.3 && a.3 > b.1
}
fn center(b: Bx) -> (f32, f32) {
    ((b.0 + b.2) / 2.0, (b.1 + b.3) / 2.0)
}
fn dir_of(vx: f32, vy: f32) -> Dir {
    if vx.abs() > vy.abs() {
        if vx > 0.0 {
            Dir::Right
        } else {
            Dir::Left
        }
    } else if vy > 0.0 {
        Dir::Down
    } else {
        Dir::Up
    }
}

impl World {
    pub fn enemies_left(&self) -> usize {
        self.actors.iter().filter(|a| alive_enemy(a)).count()
    }
    /// Swinging or knocked back: the player can't walk.
    pub fn fighting_busy(&self) -> bool {
        self.combat.swing.is_some() || self.combat.knock.is_some()
    }
    /// What the player is facing (also across a counter or table).
    pub fn in_front(&self) -> Option<usize> {
        let (dx, dy) = self.player.facing.delta();
        let (fx, fy) = if self.free_mode() {
            let cx = self.player.fx + 8.0 + dx as f32 * 12.0;
            let cy = self.player.fy + 11.0 + dy as f32 * 12.0;
            ((cx / 16.0).floor() as i32, (cy / 16.0).floor() as i32)
        } else {
            (self.player.x + dx, self.player.y + dy)
        };
        let at = self.visible_actor_at(fx, fy);
        // A monster the sword can reach comes first, even right behind a sign.
        let weapon = gear::weapon(&self.proj, &self.worn);
        let set = &self.proj.settings;
        let armed = weapon.is_some() || set.can_attack && (set.attack_item.trim().is_empty() || self.count(set.attack_item.trim()) > 0);
        if armed && self.combat.carry.is_none() && at.is_some_and(|i| self.front_kind(i) == "thing") {
            let blade = self.sword_box(self.player.facing, weapon.map(|w| w.swing).unwrap_or_default());
            if let Some(i) = self.actors.iter().position(|a| alive_enemy(a) && overlap(blade, actor_box(a))) {
                return Some(i);
            }
        }
        if at.is_some() {
            return at;
        }
        // Not quite close enough, or a bit to the side: people don't mind.
        if self.free_mode() {
            let (px, py) = (self.player.fx + 8.0, self.player.fy + 11.0);
            for (far, side) in [(20.0, 0.0), (12.0, 5.0), (12.0, -5.0), (20.0, 5.0), (20.0, -5.0)] {
                let (x, y) = (px + dx as f32 * far + dy as f32 * side, py + dy as f32 * far + dx as f32 * side);
                let i = self.visible_actor_at((x / 16.0).floor() as i32, (y / 16.0).floor() as i32);
                if let Some(i) = i.filter(|i| self.front_kind(*i) == "thing") {
                    return Some(i);
                }
            }
        }
        // Talk over counters and tables.
        let map = self.cur_map();
        if map.inside(fx, fy) {
            let i = map.idx(fx, fy);
            let over = [map.ground[i], map.decor[i]].iter().filter(|v| **v >= 0).filter_map(|v| self.proj.tiles.get(*v as usize)).any(|t| {
                let n = t.name.to_lowercase();
                n.contains("counter") || n.contains("table")
            });
            if over {
                return self.visible_actor_at(fx + dx, fy + dy);
            }
        }
        None
    }
    /// What kind of thing object i is for the player's buttons ("" = nothing to do with it).
    pub fn front_kind(&self, i: usize) -> &'static str {
        match self.actors[i].obj.behavior.as_str() {
            "enemy" => "monster",
            "pot" => "pot",
            "bush" => "bush",
            _ if self.actors[i].usable => "thing",
            _ => "",
        }
    }
    pub fn start_swing(&mut self, power: i32, style: Option<Style>) {
        if self.combat.swing.is_some() || self.combat.carry.is_some() {
            return;
        }
        let dir = self.player.facing;
        let held = gear::weapon(&self.proj, &self.worn);
        let style = style.or(held.map(|w| w.swing)).unwrap_or_default();
        let pace = held.map(|w| w.pace).unwrap_or_default();
        let name = held.map(|w| w.name.clone());
        self.combat.swing = Some(Swing { t: 0.0, dir, hit: vec![], power: power.max(1), style, time: style.seconds(pace) });
        if style == Style::Throw {
            self.throw(power, dir, pace, &name.unwrap_or_default());
        } else {
            self.sound("swing");
        }
    }
    /// The player throws something: a weapon that flies, or shoot() in the script of an item.
    pub fn throw(&mut self, power: i32, dir: Dir, pace: Pace, pic: &str) {
        let (dx, dy) = dir.delta();
        let v = if pace == Pace::Slow { 110.0 } else { 175.0 * pace.speed().sqrt() };
        self.combat.shots.push(Shot {
            x: self.player.fx + 8.0 + dx as f32 * 6.0,
            y: self.player.fy + 8.0 + dy as f32 * 6.0,
            vx: dx as f32 * v,
            vy: dy as f32 * v,
            t: 0.0,
            life: 88.0 / v,
            power: power.max(1),
            kind: ShotKind::Weapon(items::pic(&self.proj, pic)),
            effect: String::new(),
        });
        self.sound("jump");
    }
    /// Where something lies that a monster left (for the tests).
    pub fn drop_at(&self) -> Option<(f32, f32)> {
        self.combat.drops.first().map(|d| (d.x, d.y))
    }
    /// Freeze every monster the player can see (with the screen camera: in the room).
    pub fn freeze_all(&mut self, secs: f32) {
        let room = self.player_room();
        let (px, py) = (self.player.fx, self.player.fy);
        let (w, h) = (self.vw as f32, self.vh as f32);
        for i in 0..self.actors.len() {
            let a = &self.actors[i];
            let near = (a.fx - px).abs() < w && (a.fy - py).abs() < h;
            if alive_enemy(a) && near && self.room_at(a.obj.x, a.obj.y) == room {
                self.actors[i].frozen = secs;
            }
        }
    }
    pub fn lift(&mut self, i: usize) {
        if self.combat.carry.is_some() {
            return;
        }
        self.combat.carry = Some(i);
        self.actors[i].visible = false;
        self.sound("bump");
    }
    pub fn throw_carried(&mut self) {
        if let Some(i) = self.combat.carry.take() {
            let (dx, dy) = self.player.facing.delta();
            let sprite = self.actors[i].sprite;
            self.combat.shots.push(Shot {
                x: self.player.fx + 8.0,
                y: self.player.fy + 12.0,
                vx: dx as f32 * 150.0,
                vy: dy as f32 * 150.0,
                t: 0.0,
                life: 0.42,
                power: 2,
                kind: ShotKind::Pot(sprite, i),
                effect: String::new(),
            });
            self.sound("jump");
        }
    }
    /// How hard the player hits: the own attack, the weapon, what other things add, and effects.
    pub fn sword_power(&self) -> i32 {
        let n = (self.own("attack").max(1.0) + self.bonus("attack")).round() as i32 + self.weapon_power();
        n.max(1) * if self.player.has_status("strong") { 2 } else { 1 }
    }
    fn sword_box(&self, dir: Dir, style: Style) -> Bx {
        let (px, py) = (self.player.fx, self.player.fy);
        if style == Style::Spin {
            return (px - 10.0, py - 9.0, px + 26.0, py + 26.0);
        }
        if style == Style::Stab {
            return match dir {
                Dir::Down => (px + 3.0, py + 9.0, px + 13.0, py + 34.0),
                Dir::Up => (px + 3.0, py - 16.0, px + 13.0, py + 9.0),
                Dir::Left => (px - 18.0, py + 4.0, px + 6.0, py + 15.0),
                Dir::Right => (px + 10.0, py + 4.0, px + 34.0, py + 15.0),
            };
        }
        match dir {
            // as far as the blade looks
            Dir::Down => (px - 1.0, py + 9.0, px + 17.0, py + 31.0),
            Dir::Up => (px - 1.0, py - 12.0, px + 17.0, py + 9.0),
            Dir::Left => (px - 15.0, py + 1.0, px + 6.0, py + 19.0),
            Dir::Right => (px + 10.0, py + 1.0, px + 31.0, py + 19.0),
        }
    }
    fn effect(&mut self, x: f32, y: f32, kind: FxKind) {
        self.combat.effects.push(Effect { x, y, t: 0.0, kind });
    }
    /// The middle of object i.
    fn middle(&self, i: usize) -> (f32, f32) {
        let a = &self.actors[i];
        if is_enemy(a) {
            center(actor_box(a))
        } else {
            (a.fx + 8.0, a.fy + 10.0)
        }
    }
    /// Leave something behind where object i is: "Heart", "Gold" or any item, `n` of it.
    pub fn drop_loot(&mut self, i: usize, what: &str, n: i64) {
        let loot = match what.trim() {
            "" => return,
            w if w.eq_ignore_ascii_case("heart") => Loot::Heart,
            w if w.eq_ignore_ascii_case("gold") => Loot::Gold(n.max(1)),
            w => Loot::Item(w.to_string()),
        };
        let from = self.middle(i);
        self.scatter(from, loot, n, false);
    }
    /// Let something fall out of the sky.
    pub fn drop_sky(&mut self, x: f32, y: f32, what: &str, n: i64) {
        let loot = match what.trim() {
            "" => return,
            w if w.eq_ignore_ascii_case("heart") => Loot::Heart,
            w if w.eq_ignore_ascii_case("gold") => Loot::Gold(n.max(1)),
            w => Loot::Item(w.to_string()),
        };
        // somewhere the player can walk, as close as possible
        let (mut to, mut best) = ((x, y), f32::MAX);
        for dy in -5i32..=5 {
            for dx in -5i32..=5 {
                let (tx, ty) = (x.round() as i32 + dx, y.round() as i32 + dy);
                let far = ((dx * dx + dy * dy) as f32).sqrt();
                let map = self.cur_map();
                if far < best && map.inside(tx, ty) && !self.proj.cell_solid(map, tx, ty) && !map.is_hole(tx, ty) {
                    (to, best) = (if far == 0.0 { (x, y) } else { (tx as f32, ty as f32) }, far);
                }
            }
        }
        self.scatter((to.0 * 16.0 + 8.0, to.1 * 16.0 + 9.0), loot, n, true);
    }
    /// Several things come to lie around the place, not on top of each other.
    fn scatter(&mut self, from: (f32, f32), loot: Loot, n: i64, sky: bool) {
        // much gold is some coins, not one
        let parts: Vec<Loot> = match loot {
            Loot::Gold(n) => {
                let coins = n.min(6);
                (0..coins).map(|c| Loot::Gold(n / coins + (c < n % coins) as i64)).collect()
            }
            l => vec![l; n.clamp(1, 8) as usize],
        };
        for loot in parts {
            let k = self.combat.drops.iter().filter(|d| (d.x - from.0).abs() < 24.0 && (d.y - from.1).abs() < 24.0).count();
            let (a, r) = (k as f32 * 2.4, if k == 0 { 0.0 } else { (8.0 + k as f32 * 1.6).min(20.0) });
            let (mut x, mut y) = (from.0 + a.cos() * r, from.1 + 2.0 + a.sin() * r * 0.8);
            // never in a wall or a hole
            let free = |x: f32, y: f32| {
                let (tx, ty) = ((x / 16.0).floor() as i32, (y / 16.0).floor() as i32);
                !self.proj.cell_solid(self.cur_map(), tx, ty) && !self.cur_map().is_hole(tx, ty)
            };
            if !free(x, y) || !free((x + from.0) / 2.0, (y + from.1) / 2.0) {
                (x, y) = from;
            }
            self.combat.drops.push(Drop { x, y, t: 0.0, loot, from, sky, bounced: 0, pull: 0.0 });
        }
    }
    /// The player got something: show it.
    pub fn show_got(&mut self, item: &str, n: i64) {
        let from = self.owner_actor().filter(|i| self.actors.get(*i).is_some_and(|a| a.visible)).map(|i| self.middle(i));
        self.pop(item, n, from);
    }
    fn pop(&mut self, item: &str, n: i64, from: Option<(f32, f32)>) {
        let time = self.time;
        self.combat.pops.retain(|p| time < p.at + POP_TIME);
        if let Some(p) = self.combat.pops.last_mut().filter(|p| p.name.eq_ignore_ascii_case(item)) {
            // coin after coin: one picture that counts
            p.count += n;
            p.at = p.at.max(time - 0.3);
            return;
        }
        // one after the other
        let at = self.combat.pops.last().map_or(time, |p| time.max(p.at + 0.55));
        if self.combat.pops.len() < 8 {
            self.combat.pops.push(Pop { name: item.to_string(), count: n, at, from });
        }
    }
    /// Who walks over snow or sand leaves footprints.
    fn update_prints(&mut self, dt: f32) {
        for p in &mut self.combat.prints {
            p.t += dt;
        }
        self.combat.prints.retain(|p| p.t < 7.0);
        let n = self.actors.len();
        let here = |a: &Actor| (a.fx + 8.0, a.fy + 14.0);
        if self.combat.last_print.len() != n + 1 {
            self.combat.last_print = self.actors.iter().chain([&self.player]).map(here).collect();
            return;
        }
        for i in 0..=n {
            let a = if i < n { &self.actors[i] } else { &self.player };
            let (now, old) = (here(a), self.combat.last_print[i]);
            let far = (now.0 - old.0).powi(2) + (now.1 - old.1).powi(2);
            if far < 49.0 {
                continue;
            }
            let flies = is_enemy(a) && ["fly", "circle"].iter().any(|w| prm(&a.obj, "moves").to_lowercase().contains(w));
            let on_ground = a.visible && a.z <= 0.0 && !flies && far < 400.0;
            self.combat.last_print[i] = now;
            let (tx, ty) = ((now.0 / 16.0).floor() as i32, (now.1 / 16.0).floor() as i32);
            if on_ground && self.ground_is(tx, ty, |t| t.prints) {
                // left, right, left...
                let (dx, dy) = (now.0 - old.0, now.1 - old.1);
                let l = far.sqrt();
                let side = if self.combat.prints.len() % 2 == 0 { 2.0 } else { -2.0 };
                self.combat.prints.push(Print { x: now.0 - dy / l * side, y: now.1 + dx / l * side * 0.7, t: 0.0 });
            }
        }
        let many = self.combat.prints.len().saturating_sub(160);
        self.combat.prints.drain(..many);
    }
    /// What the uppermost ground on this square is like.
    pub fn ground_is(&self, x: i32, y: i32, f: impl Fn(&Tile) -> bool) -> bool {
        let map = self.cur_map();
        map.inside(x, y) && {
            let i = map.idx(x, y);
            self.proj.tiles.get(map.ground[i].max(-1) as usize).is_some_and(&f)
        }
    }
    /// Smash a pot or cut a bush.
    pub fn smash(&mut self, i: usize) {
        if self.actors[i].dead {
            return;
        }
        let (x, y) = self.middle(i);
        let kind = if self.actors[i].obj.behavior == "bush" { FxKind::Leaves } else { FxKind::Shards };
        self.actors[i].visible = false;
        self.actors[i].dead = true;
        self.effect(x, y, kind);
        self.sound("break");
        self.combat.hooks.push(Hook::Broken(i));
    }
    /// Object i loses health; at 0 it is beaten.
    pub fn lose_health(&mut self, i: usize, n: i32) {
        let a = &mut self.actors[i];
        if a.dead || n <= 0 {
            return;
        }
        if a.has_status("shield") {
            self.sound("bump");
            return;
        }
        a.hp -= n;
        a.flash = 0.35;
        self.number(Target::Actor(i), n, false);
        let a = &mut self.actors[i];
        if a.hp > 0 {
            self.sound("hit");
            return;
        }
        a.dead = true;
        a.visible = false;
        let (x, y) = self.middle(i);
        self.effect(x, y, FxKind::Poof);
        if prm(&self.actors[i].obj, "bar") == "Boss" {
            // a boss goes with a bang
            self.shake = 0.8;
            for k in 1..7 {
                let a = k as f32 * 2.1;
                self.combat.effects.push(Effect { x: x + a.cos() * 14.0, y: y + a.sin() * 12.0, t: -0.11 * k as f32, kind: FxKind::Poof });
            }
        }
        self.sound("defeat");
        self.combat.hooks.push(Hook::Defeated(i));
    }
    /// The sword or a thrown pot reaches object i. False = it was hit just now already.
    fn take_hit(&mut self, i: usize, from: (f32, f32)) -> bool {
        let a = &mut self.actors[i];
        if a.dead || !a.visible || a.cool > 0.0 {
            return false;
        }
        a.cool = 0.15;
        if is_enemy(a) {
            let c = center(actor_box(a));
            let (dx, dy) = (c.0 - from.0, c.1 - from.1);
            let l = (dx * dx + dy * dy).sqrt().max(1.0);
            let k = if a.size > 16 { 50.0 } else { 170.0 };
            a.kb = (dx / l * k, dy / l * k, 0.16);
            a.vel = (0.0, 0.0);
            a.ai_timer = 0.0;
            self.effect(c.0, c.1, FxKind::Spark);
        }
        true
    }
    /// The player gets hit by object i.
    pub fn hurt_player_by(&mut self, i: usize, dmg: i32, effect: &str) {
        let from = self.middle(i);
        let k = if self.actors[i].has_status("strong") { 2 } else { 1 };
        self.hurt_player(dmg * k, from, effect);
    }
    /// The player gets hit by something at `from`: blink and get knocked away.
    /// hurt(amount, effect) in the Player script takes the health.
    fn hurt_player(&mut self, dmg: i32, from: (f32, f32), effect: &str) {
        if dmg <= 0 || self.hurt_t > 0.0 || self.faint > 0.0 {
            return;
        }
        self.hurt_t = 1.0;
        if self.player.has_status("shield") {
            self.sound("bump");
            return;
        }
        self.combat.hooks.push(Hook::Hurt(dmg, effect.to_string()));
        let pc = center(player_box(self.player.fx, self.player.fy));
        let (dx, dy) = (pc.0 - from.0, pc.1 - from.1);
        if self.free_mode() {
            let l = (dx * dx + dy * dy).sqrt().max(1.0);
            self.combat.knock = Some((dx / l * 170.0, dy / l * 170.0, 0.16));
        } else {
            let d = dir_of(dx, dy);
            if !self.player.moving && self.air.is_none() {
                let (ddx, ddy) = d.delta();
                let (x, y) = (self.player.x, self.player.y);
                let (nx, ny) = (x + ddx, y + ddy);
                if !self.blocked(nx, ny, Some(Target::Player)) && !self.door_on(nx, ny) && self.hstep((x, y), d, false) == HStep::Walk && !self.cur_map().is_hole(nx, ny) {
                    let facing = self.player.facing;
                    self.player.start_step(d);
                    self.player.facing = facing;
                }
            }
            self.combat.knock = Some((0.0, 0.0, 0.2));
        }
        self.combat.carry = None;
    }

    fn update_swing(&mut self, dt: f32, out: &mut Outcome) {
        let Some(mut s) = self.combat.swing.take() else { return };
        s.t += dt;
        if s.style.hits(s.t / s.time) {
            let hb = self.sword_box(s.dir, s.style);
            let from = (self.player.fx + 8.0, self.player.fy + 10.0);
            for i in 0..self.actors.len() {
                let a = &self.actors[i];
                if s.hit.contains(&i) || !a.visible || a.dead {
                    continue;
                }
                if overlap(hb, if is_enemy(a) { actor_box(a) } else { tile_box(a) }) {
                    s.hit.push(i);
                    if a.obj.behavior == "switch" {
                        out.switches.push(i);
                    } else {
                        out.hits.push((i, s.power, from, true));
                    }
                }
            }
            // The sword knocks rocks away.
            let mut sparks = vec![];
            self.combat.shots.retain(|sh| {
                let hit = matches!(sh.kind, ShotKind::Rock(_)) && overlap(hb, (sh.x - 3.0, sh.y - 3.0, sh.x + 3.0, sh.y + 3.0));
                if hit {
                    sparks.push((sh.x, sh.y));
                }
                !hit
            });
            for (x, y) in sparks {
                self.effect(x, y, FxKind::Spark);
                self.sound("hit");
            }
        }
        if s.style == Style::Chop && s.t >= s.time * 0.75 && s.t - dt < s.time * 0.75 {
            self.shake = self.shake.max(0.08);
        }
        if s.t < s.time {
            self.combat.swing = Some(s);
        }
    }

    /// The screen a tile belongs to. With the sliding-screen camera every screen is a
    /// room of its own (monsters stay in theirs); with the follow camera the map is one room.
    pub fn room_at(&self, x: i32, y: i32) -> (i32, i32) {
        if self.camera_mode != CameraMode::Screen {
            return (0, 0);
        }
        let (sw, sh) = ((self.vw / TS as i32).max(1), (self.vh / TS as i32).max(1));
        (x.div_euclid(sw), y.div_euclid(sh))
    }
    /// The room the player is in now.
    pub fn player_room(&self) -> (i32, i32) {
        let (x, y) = self.player_tile();
        self.room_at(x, y)
    }
    /// The pixel rectangle of an enemy's home room (where it is allowed to go).
    fn home_rect(&self, a: &Actor) -> Option<Bx> {
        if self.camera_mode != CameraMode::Screen {
            return None;
        }
        let (rx, ry) = self.room_at(a.obj.x, a.obj.y);
        let (w, h) = (self.vw as f32, self.vh as f32);
        Some((rx as f32 * w, ry as f32 * h, (rx + 1) as f32 * w, (ry + 1) as f32 * h))
    }

    /// Can enemy i stand at (fx, fy)?
    fn enemy_free(&self, i: usize, fx: f32, fy: f32, flying: bool) -> bool {
        let a = &self.actors[i];
        let b = box_at(a, fx, fy);
        let map = self.cur_map();
        if b.0 < 0.0 || b.1 < 0.0 || b.2 > (map.w * TS) as f32 || b.3 > (map.h * TS) as f32 {
            return false;
        }
        if let Some(r) = self.home_rect(a) {
            if b.0 < r.0 || b.1 < r.1 || b.2 > r.2 || b.3 > r.3 {
                return false;
            }
        }
        if flying {
            return true;
        }
        for ty in (b.1 / 16.0).floor() as i32..=((b.3 - 0.01) / 16.0).floor() as i32 {
            for tx in (b.0 / 16.0).floor() as i32..=((b.2 - 0.01) / 16.0).floor() as i32 {
                if self.proj.cell_solid(map, tx, ty) || height::blocks_free(map, tx, ty, a.level, false) || map.is_hole(tx, ty) {
                    return false;
                }
            }
        }
        for (j, o) in self.actors.iter().enumerate() {
            if j != i && o.visible && o.solid && !is_enemy(o) && overlap(b, tile_box(o)) {
                return false;
            }
        }
        true
    }

    /// Are object i and the player in the same room?
    pub fn player_in_room(&self, i: usize) -> bool {
        let o = &self.actors[i].obj;
        self.room_at(o.x, o.y) == self.player_room()
    }
    /// Monsters left in a room.
    pub fn monsters_in(&self, room: (i32, i32)) -> usize {
        self.actors.iter().filter(|e| alive_enemy(e) && self.room_at(e.obj.x, e.obj.y) == room).count()
    }
    /// Shut or open door i (nothing happens if it already is).
    pub fn set_door(&mut self, i: usize, want_shut: bool) {
        let first = !self.actors[i].door_set;
        self.actors[i].door_set = true;
        let shut = self.actors[i].visible;
        if want_shut && !shut {
            // Never close on top of the player: wait until they are through.
            let t = tile_box(&self.actors[i]);
            let grown = (t.0 - 3.0, t.1 - 3.0, t.2 + 3.0, t.3 + 3.0);
            if first || !overlap(player_box(self.player.fx, self.player.fy), grown) {
                self.actors[i].visible = true;
                if !first {
                    self.sound("door");
                }
            }
        } else if !want_shut && shut {
            self.actors[i].visible = false;
            if !first {
                self.sound("door");
                let (x, y) = (self.actors[i].fx + 8.0, self.actors[i].fy + 8.0);
                self.effect(x, y, FxKind::Poof);
            }
        }
    }

    /// Move enemy i; false if a wall stopped it.
    fn move_enemy(&mut self, i: usize, mx: f32, my: f32, flying: bool) -> bool {
        let mut ok = true;
        if mx != 0.0 {
            let (fx, fy) = (self.actors[i].fx, self.actors[i].fy);
            if self.enemy_free(i, fx + mx, fy, flying) {
                self.actors[i].fx += mx;
            } else {
                ok = false;
            }
        }
        if my != 0.0 {
            let (fx, fy) = (self.actors[i].fx, self.actors[i].fy);
            if self.enemy_free(i, fx, fy + my, flying) {
                self.actors[i].fy += my;
            } else {
                ok = false;
            }
        }
        let a = &mut self.actors[i];
        a.x = ((a.fx + 8.0) / 16.0).floor() as i32;
        a.y = ((a.fy + 11.0) / 16.0).floor() as i32;
        a.prev = (a.x, a.y);
        ok
    }

    // ---- What monster scripts can do (speeds in pixels per second) ----

    /// From object i to the player: (dx, dy, distance) in pixels.
    pub fn to_player(&self, i: usize) -> (f32, f32, f32) {
        let pc = center(player_box(self.player.fx, self.player.fy));
        let ec = self.middle(i);
        let (dx, dy) = (pc.0 - ec.0, pc.1 - ec.1);
        (dx, dy, (dx * dx + dy * dy).sqrt())
    }
    /// The player is within `range` pixels, on the same height (flyers see everywhere).
    pub fn sees_player(&self, i: usize, range: f32) -> bool {
        let a = &self.actors[i];
        self.player.visible && self.fall.is_none() && self.faint <= 0.0 && (a.flying || a.level == self.plevel) && self.to_player(i).2 <= range
    }
    pub fn chase(&mut self, i: usize, speed: f32, wobble: f32) {
        let (dx, dy, dist) = self.to_player(i);
        let (ux, uy) = if dist > 0.5 { (dx / dist, dy / dist) } else { (0.0, 0.0) };
        let wob = (self.time as f32 * 3.0 + i as f32).sin() * wobble;
        let a = &mut self.actors[i];
        a.vel = ((ux - uy * wob) * speed, (uy + ux * wob) * speed);
        a.roaming = false;
    }
    pub fn stay(&mut self, i: usize) {
        self.actors[i].vel = (0.0, 0.0);
        self.actors[i].roaming = false;
    }
    /// Fly in circles around the place it started.
    pub fn circle_home(&mut self, i: usize, speed: f32) {
        let t = (self.time as f32 * 3.0 + i as f32) * 0.5;
        let a = &mut self.actors[i];
        let (tx, ty) = ((a.home.0 * 16) as f32 + t.cos() * 24.0, (a.home.1 * 16) as f32 + t.sin() * 16.0);
        let (dx, dy) = (tx - a.fx, ty - a.fy);
        let l = (dx * dx + dy * dy).sqrt().max(1.0);
        a.vel = (dx / l * speed, dy / l * speed);
        a.roaming = false;
    }
    /// Keep going for a while, then pick a new way (or rest), staying near home.
    pub fn wander(&mut self, i: usize, speed: f32) {
        self.actors[i].roaming = true;
        if self.actors[i].ai_timer > 0.0 {
            let a = &mut self.actors[i];
            let l = (a.vel.0 * a.vel.0 + a.vel.1 * a.vel.1).sqrt();
            a.vel = if l > 0.01 { (a.vel.0 / l * speed, a.vel.1 / l * speed) } else { (0.0, 0.0) };
            return;
        }
        let r = rand_f(self);
        let wait = 0.7 + rand_f(self) * 1.3;
        let a = &mut self.actors[i];
        let range = (a.obj.move_range.max(3) * 16) as f32;
        let (dx, dy) = ((a.home.0 * 16) as f32 - a.fx, (a.home.1 * 16) as f32 - a.fy);
        a.vel = if dx.abs() > range || dy.abs() > range {
            let l = (dx * dx + dy * dy).sqrt().max(1.0);
            (dx / l * speed, dy / l * speed)
        } else if r < 0.25 {
            (0.0, 0.0)
        } else {
            let (ddx, ddy) = Dir::ALL[((r - 0.25) / 0.75 * 4.0) as usize % 4].delta();
            (ddx as f32 * speed, ddy as f32 * speed)
        };
        a.ai_timer = wait;
    }
    /// Is the player straight above, below or beside object i?
    pub fn lined_up(&self, i: usize) -> bool {
        let (dx, dy, _) = self.to_player(i);
        dx.abs() < 10.0 || dy.abs() < 10.0
    }
    /// Object i shoots a rock: in a direction, or at the player (`aim`: at any angle).
    /// `pic`: what it looks like (an item or sprite). Without it: the setting "It throws", or a rock.
    pub fn shoot(&mut self, i: usize, power: i32, dir: Option<Dir>, aim: bool, pic: &str) {
        let (dx, dy, dist) = self.to_player(i);
        let (sx, sy) = match dir {
            Some(d) => {
                let (x, y) = d.delta();
                (x as f32, y as f32)
            }
            None if aim && dist > 0.5 => (dx / dist, dy / dist),
            None if dx.abs() > dy.abs() => (dx.signum(), 0.0),
            None => (0.0, dy.signum()),
        };
        let (x, y) = self.middle(i);
        let pic = if pic.trim().is_empty() { prm(&self.actors[i].obj, "throws") } else { pic.to_string() };
        let pic = items::pic(&self.proj, &pic);
        self.actors[i].facing = dir_of(sx, sy);
        let effect = prm(&self.actors[i].obj, "effect");
        self.combat.shots.push(Shot { x, y: y - 2.0, vx: sx * 110.0, vy: sy * 110.0, t: 0.0, life: 2.5, power, kind: ShotKind::Rock(pic), effect });
        self.sound("shoot");
    }

    /// Get monster i ready for this frame. None = it is beaten, or waits on another
    /// screen. Some(false) = it is being knocked back and can't think now.
    fn monster_ready(&mut self, i: usize, dt: f32) -> Option<bool> {
        if !alive_enemy(&self.actors[i]) {
            return None;
        }
        if self.camera_mode == CameraMode::Screen && !self.player_in_room(i) {
            // Not on screen: wait at home, like the monsters of old handheld adventures.
            let a = &mut self.actors[i];
            let (hx, hy) = (a.obj.x, a.obj.y);
            if a.x != hx || a.y != hy || a.vel != (0.0, 0.0) {
                a.place(hx, hy);
                a.vel = (0.0, 0.0);
                a.kb = (0.0, 0.0, 0.0);
            }
            return None;
        }
        let bob = ((self.time as f32) * 5.0 + i as f32).sin() * 2.0;
        let a = &mut self.actors[i];
        a.ai_timer -= dt;
        a.touch_t -= dt;
        a.z = if a.flying { 7.0 + bob } else { 0.0 };
        a.frozen -= dt;
        Some(a.kb.2 <= 0.0 && a.frozen <= 0.0)
    }
    /// Move monster i the way its script wants. True = it bumps into the player now.
    fn monster_step(&mut self, i: usize, dt: f32, thinks: bool) -> bool {
        if !alive_enemy(&self.actors[i]) {
            return false; // its own script may have beaten it
        }
        let flying = self.actors[i].flying;
        if thinks {
            let (vel, k) = (self.actors[i].vel, self.actors[i].haste());
            let vel = (vel.0 * k, vel.1 * k);
            let (mx, my) = (vel.0 * dt, vel.1 * dt);
            let moved = self.move_enemy(i, mx, my, flying);
            let a = &mut self.actors[i];
            a.bumped = !moved && (mx != 0.0 || my != 0.0);
            if a.bumped && a.roaming {
                a.ai_timer = 0.0;
            }
            a.walking = vel.0.abs() + vel.1.abs() > 1.0;
            if a.walking {
                a.anim += dt;
                a.facing = dir_of(vel.0, vel.1);
            }
        } else {
            let (vx, vy, t) = self.actors[i].kb;
            self.move_enemy(i, vx * dt, vy * dt, flying);
            self.actors[i].kb.2 = t - dt;
        }
        let pbox = player_box(self.player.fx, self.player.fy);
        let touching = self.actors[i].frozen <= 0.0 && self.hurt_t <= 0.0 && self.player.z < 4.0 && self.fall.is_none() && overlap(actor_box(&self.actors[i]), pbox);
        let a = &mut self.actors[i];
        if touching && a.touch_t <= 0.0 {
            a.touch_t = 0.5;
            return true;
        }
        false
    }

    fn wall_at(&self, x: f32, y: f32) -> bool {
        let map = self.cur_map();
        let (tx, ty) = ((x / 16.0).floor() as i32, (y / 16.0).floor() as i32);
        !map.inside(tx, ty) || self.proj.cell_solid(map, tx, ty) || map.face(tx, ty).is_some()
    }

    fn update_shots(&mut self, dt: f32, out: &mut Outcome) {
        let pbox = player_box(self.player.fx, self.player.fy);
        let mut shots = std::mem::take(&mut self.combat.shots);
        let mut keep = Vec::with_capacity(shots.len());
        for mut s in shots.drain(..) {
            s.t += dt;
            s.x += s.vx * dt;
            s.y += s.vy * dt;
            match s.kind {
                ShotKind::Rock(_) => {
                    let b = (s.x - 3.0, s.y - 3.0, s.x + 3.0, s.y + 3.0);
                    if s.t > s.life || self.wall_at(s.x, s.y) {
                        self.effect(s.x, s.y, FxKind::Spark);
                        continue;
                    }
                    if self.hurt_t <= 0.0 && self.player.z < 4.0 && overlap(pbox, b) {
                        self.hurt_player(s.power, (s.x - s.vx, s.y - s.vy), &s.effect);
                        self.effect(s.x, s.y, FxKind::Spark);
                        continue;
                    }
                    keep.push(s);
                }
                ShotKind::Weapon(_) => {
                    let b = (s.x - 6.0, s.y - 6.0, s.x + 6.0, s.y + 8.0);
                    let hit = (0..self.actors.len()).find(|&j| {
                        let a = &self.actors[j];
                        a.visible && !a.dead && (is_enemy(a) || matches!(a.obj.behavior.as_str(), "pot" | "bush" | "switch") || a.hittable) && overlap(b, if is_enemy(a) { actor_box(a) } else { tile_box(a) })
                    });
                    match hit {
                        Some(j) if self.actors[j].obj.behavior == "switch" => out.switches.push(j),
                        Some(j) => out.hits.push((j, s.power, (s.x - s.vx, s.y - s.vy), true)),
                        None if s.t > s.life || self.wall_at(s.x, s.y) => {}
                        None => {
                            keep.push(s);
                            continue;
                        }
                    }
                    self.effect(s.x, s.y, FxKind::Spark);
                    self.sound("hit");
                }
                ShotKind::Pot(_, src) => {
                    let b = (s.x - 5.0, s.y - 5.0, s.x + 5.0, s.y + 5.0);
                    let hit_enemy = (0..self.actors.len()).find(|&j| alive_enemy(&self.actors[j]) && overlap(b, actor_box(&self.actors[j])));
                    if s.t > s.life || self.wall_at(s.x, s.y) || hit_enemy.is_some() {
                        self.effect(s.x, s.y, FxKind::Shards);
                        self.sound("break");
                        if let Some(j) = hit_enemy {
                            out.hits.push((j, s.power, (s.x - s.vx, s.y - s.vy), false));
                        }
                        if src < self.actors.len() {
                            // What was inside falls out where it broke.
                            let a = &mut self.actors[src];
                            a.dead = true;
                            a.fx = s.x - 8.0;
                            a.fy = s.y - 10.0;
                            self.combat.hooks.push(Hook::Broken(src));
                        }
                        continue;
                    }
                    keep.push(s);
                }
            }
        }
        keep.append(&mut self.combat.shots);
        self.combat.shots = keep;
    }

    fn update_drops(&mut self, dt: f32) {
        let pbox = player_box(self.player.fx, self.player.fy);
        let (px, py) = center(pbox);
        let mut got = vec![];
        let mut landed = vec![];
        let near = self.combat.drops.iter().map(|d| {
            // (not through a wall)
            let (mx, my) = (((d.x + px) / 32.0).floor() as i32, ((d.y + py) / 32.0).floor() as i32);
            (d.x - px).powi(2) + (d.y - py).powi(2) < 26.0 * 26.0 && !self.proj.cell_solid(self.cur_map(), mx, my)
        });
        let near: Vec<bool> = near.collect();
        for (k, d) in self.combat.drops.iter_mut().enumerate() {
            d.t += dt;
            let (x, y, z, bounced) = d.now();
            if bounced > d.bounced {
                d.bounced = bounced;
                if bounced == 1 {
                    landed.push((x, y, d.sky));
                }
            }
            if bounced == 3 && near[k] {
                d.pull += dt * 260.0;
                let l = ((px - d.x).powi(2) + (py - d.y).powi(2)).sqrt().max(0.1);
                let step = (d.pull * dt).min(l);
                d.x += (px - d.x) / l * step;
                d.y += (py - d.y) / l * step;
                d.from = (d.x, d.y);
            }
            if d.t > 0.25 && z < 14.0 && overlap(pbox, (x - 5.0, y - 5.0, x + 5.0, y + 5.0)) {
                got.push(k);
            }
        }
        for (x, y, sky) in landed {
            self.sound("land");
            if sky {
                self.effect(x, y + 3.0, FxKind::Dust);
            }
        }
        for k in got.iter().rev() {
            let d = self.combat.drops.remove(*k);
            // (it doesn't fly in from the thing whose script is running)
            let shown = self.combat.pops.len();
            match d.loot {
                Loot::Heart => {
                    let v = self.hp + 2;
                    self.set_hp(v);
                    self.sound("heal");
                    self.pop("Heart", 1, None);
                }
                Loot::Gold(n) => {
                    self.give("Gold", n);
                    self.sound("coin");
                }
                Loot::Item(name) => {
                    self.give(&name, 1);
                    let t = format!("Got {name}!");
                    if !self.toasts.iter().any(|x| x.0 == t) {
                        self.toast(&t);
                    }
                    self.sound("item");
                }
            }
            for p in self.combat.pops.iter_mut().skip(shown) {
                p.from = None;
            }
        }
        self.combat.drops.retain(|d| matches!(d.loot, Loot::Item(_)) || d.t < 10.0);
    }

    /// Is there a door on this square? Nobody is knocked out of a room.
    fn door_on(&self, x: i32, y: i32) -> bool {
        self.actors.iter().any(|a| a.visible && a.obj.behavior == "door" && (a.obj.x, a.obj.y) == (x, y))
    }
    fn over_door(&self, fx: f32, fy: f32) -> bool {
        let b = player_box(fx, fy);
        let c = center(b);
        [(c.0, b.1), (c.0, b.3), (b.0, c.1), (b.2, c.1)].iter().any(|(x, y)| self.door_on((x / 16.0).floor() as i32, (y / 16.0).floor() as i32))
    }

    /// The player is knocked back. True = it just ended.
    fn update_knock(&mut self, dt: f32) -> bool {
        let Some((vx, vy, t)) = self.combat.knock else { return false };
        if self.free_mode() {
            let (fx, fy) = (self.player.fx, self.player.fy);
            if !self.free_collides(fx + vx * dt, fy) && !self.over_door(fx + vx * dt, fy) {
                self.player.fx += vx * dt;
            }
            let fx = self.player.fx;
            if !self.free_collides(fx, fy + vy * dt) && !self.over_door(fx, fy + vy * dt) {
                self.player.fy += vy * dt;
            }
            let (tx, ty) = self.player_tile();
            self.player.x = tx;
            self.player.y = ty;
            self.player.prev = (tx, ty);
        }
        let t = t - dt;
        if t <= 0.0 {
            self.combat.knock = None;
            return true;
        }
        self.combat.knock = Some((vx, vy, t));
        false
    }
}

impl Game {
    /// Sword, enemies, shots, drops and effects. `active`: the game is being played
    /// (no dialog, cutscene or menu).
    pub(super) fn update_combat(&mut self, dt: f32, active: bool) {
        {
            let mut w = self.world.borrow_mut();
            for e in w.combat.effects.iter_mut() {
                e.t += dt;
            }
            w.combat.effects.retain(|e| e.t < 0.5);
            w.update_prints(dt);
            if active {
                w.update_statuses(dt);
            }
            for a in w.actors.iter_mut() {
                a.flash = (a.flash - dt).max(0.0);
                a.cool = (a.cool - dt).max(0.0);
            }
        }
        if active {
            self.host.player_update(dt);
            self.host.items_update(dt);
            let mut out = Outcome::default();
            self.world.borrow_mut().update_swing(dt, &mut out);
            self.deliver(out);
            self.update_monsters(dt);
            let mut out = Outcome::default();
            let knock_end = {
                let mut w = self.world.borrow_mut();
                w.update_shots(dt, &mut out);
                w.update_drops(dt);
                w.update_knock(dt)
            };
            self.deliver(out);
            if knock_end {
                self.after_player_step();
            }
            self.update_shutters(dt);
            let mut w = self.world.borrow_mut();
            let left = w.enemies_left();
            if left > 0 {
                w.combat.had_enemies = true;
            } else if w.combat.had_enemies && !w.combat.cleared {
                w.combat.cleared = true;
                let n = format!("{} cleared", w.cur_map().name);
                w.fire_event(&n);
                w.sound("secret");
            }
        }
        self.run_hooks();
    }

    /// Tell the things that were hit: their hit(strength) decides what happens.
    fn deliver(&mut self, out: Outcome) {
        for (i, power, from, weapon) in out.hits {
            if self.host.has_event(i, "hit") && self.world.borrow_mut().take_hit(i, from) {
                self.host.run_hook(i, "hit", Value::Integer(power as _), String::new());
                // the weapon's own script: hit()
                let w = self.world.borrow();
                let item = gear::weapon(&w.proj, &w.worn).filter(|g| weapon && (g.has("hit") || !g.effect.is_empty())).map(|g| g.name.clone());
                drop(w);
                if let Some(item) = item {
                    self.host.run_item(&item, "hit", Some(i));
                }
            }
        }
        for i in out.switches {
            let fires = self.world.borrow().actors[i].obj.fires.trim().to_string();
            if self.host.has_event(i, "interact") {
                self.host.run_event_then(i, "interact", true, fires);
            }
        }
        self.run_hooks();
    }

    /// Every monster on the screen: its update(dt) decides, the engine moves it.
    fn update_monsters(&mut self, dt: f32) {
        let n = self.world.borrow().actors.len();
        for i in 0..n {
            let ready = self.world.borrow_mut().monster_ready(i, dt);
            let Some(thinks) = ready else { continue };
            if thinks {
                self.host.run_update(i, dt);
            }
            let touches = self.world.borrow_mut().monster_step(i, dt, thinks);
            if touches {
                self.host.run_hook(i, "touch_player", Value::Nil, String::new());
            }
        }
        self.run_hooks();
    }

    /// Shutter doors: their update(dt) calls open_door() or close_door().
    pub(super) fn update_shutters(&mut self, dt: f32) {
        let doors: Vec<usize> = self.world.borrow().actors.iter().enumerate().filter(|(_, a)| a.obj.behavior == "shutter" && !a.dead).map(|(i, _)| i).collect();
        for i in doors {
            self.host.run_update(i, dt);
        }
    }

    /// Call the script functions that are waiting: defeated(), broken(), hurt(), use().
    pub(super) fn run_hooks(&mut self) {
        for _ in 0..8 {
            let hooks = std::mem::take(&mut self.world.borrow_mut().combat.hooks);
            if hooks.is_empty() {
                return;
            }
            for h in hooks {
                let name = if matches!(h, Hook::Broken(_)) { "broken" } else { "defeated" };
                match h {
                    Hook::Defeated(i) | Hook::Broken(i) => {
                        let fires = self.world.borrow().actors.get(i).map(|a| a.obj.fires.trim().to_string()).unwrap_or_default();
                        if self.host.has_event(i, name) {
                            self.host.run_hook(i, name, Value::Nil, fires);
                        } else if !fires.is_empty() {
                            self.world.borrow_mut().fire_event(&fires);
                        }
                    }
                    Hook::Hurt(n, effect) => self.host.run_player("hurt", Value::Integer(n as _), self.host.effects(&effect)),
                    Hook::LevelUp => self.host.run_player("level_up", Value::Nil, Value::Nil),
                    Hook::Use => self.use_front(),
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// A picture turned by quarters to the right.
fn turn(img: &Img, quarters: i32) -> Img {
    let mut o = img.clone();
    for _ in 0..quarters {
        let mut n = Img::new(o.h, o.w);
        for y in 0..o.h {
            for x in 0..o.w {
                n.px[x * n.w + (o.h - 1 - y)] = o.px[y * o.w + x];
            }
        }
        o = n;
    }
    o
}

fn sprite_frame<'a>(proj: &'a Project, name: &str) -> Option<&'a Img> {
    items::pic(proj, name).and_then(|i| proj.sprites.get(i)).and_then(|s| s.frames.first())
}

/// Four small points around a bright one.
fn twinkle(fb: &mut Frame, x: i32, y: i32, k: f32) {
    let r = ((k * std::f32::consts::PI).sin() * 3.0) as i32;
    fb.put(x, y, 0xffffffff);
    for q in 1..=r {
        for (dx, dy) in [(q, 0), (-q, 0), (0, q), (0, -q)] {
            fb.put(x + dx, y + dy, 0xfffbd800 | (250 - q as u32 * 60));
        }
    }
}

/// Hearts and gold lying on the ground (under the characters), and footprints.
pub fn draw_ground(fb: &mut Frame, w: &World, cx: i32, cy: i32) {
    for p in &w.combat.prints {
        let (x, y) = (p.x as i32 - cx, p.y as i32 - cy);
        let a = (90.0 * (1.0 - p.t / 7.0)) as u32;
        fb.fill_rect(x - 1, y - 1, 2, 2, 0x28305000 | a);
        fb.put(x - 1, y + 1, 0xffffff00 | a);
    }
    for d in &w.combat.drops {
        if d.t > 7.0 && !matches!(d.loot, Loot::Item(_)) && ((d.t * 10.0) as i32) % 2 == 0 {
            continue;
        }
        let (gx, gy, z, bounced) = d.now();
        // its shadow is small while it is high up
        let r = (5.0 - z / 26.0).max(1.0) as i32;
        let (sx, sy) = (gx as i32 - cx, gy as i32 - cy + 4);
        fb.fill_rect(sx - r, sy, r * 2, 2, 0x10142048);
        fb.fill_rect(sx - r + 1, sy - 1, r * 2 - 2, 4, 0x10142030);
        // lying still, it floats a little
        let float = if bounced == 3 { ((d.t * 3.0 + d.x).sin() * 1.2 + 1.2) as i32 } else { 0 };
        let (x, y) = (sx, gy as i32 - cy - z as i32 - float);
        if d.sky && bounced == 0 {
            for q in 1..5 {
                fb.fill_rect(x - (q % 2), y - 6 - q * 5, 1, 3, 0xffffff00 | (170 - q as u32 * 34));
            }
        }
        if let Some(img) = sprite_frame(&w.proj, d.name()) {
            fb.blit(img, x - img.w as i32 / 2, y - img.h as i32 / 2 - 2, false);
        } else {
            match d.loot {
                Loot::Heart => gfx::draw_char(fb, x - 3, y - 4, CH_HEART, 0xf04858ff),
                _ => {
                    fb.fill_rect(x - 2, y - 3, 5, 6, 0xf0c040ff);
                    fb.rect(x - 3, y - 4, 7, 8, 0x80501cff);
                    0
                }
            };
        }
        let k = (d.t * 0.8 + d.y * 0.13).fract() * 3.0;
        if bounced == 3 && k < 1.0 && !matches!(d.loot, Loot::Heart) {
            let side = if (d.t * 0.8 + d.y * 0.13) as i32 % 2 == 0 { 4 } else { -4 };
            twinkle(fb, x + side, y - 5, k);
        }
    }
}

/// What the player just got, over the player's head.
fn draw_pops(fb: &mut Frame, w: &World, cx: i32, cy: i32) {
    let p = &w.player;
    for (i, g) in w.combat.pops.iter().enumerate() {
        let t = (w.time - g.at) as f32;
        let next = w.combat.pops.get(i + 1).is_some_and(|n| w.time >= n.at);
        if t < 0.0 || t as f64 > POP_TIME || next {
            continue;
        }
        let head = (p.fx + 8.0, p.fy - 9.0 - p.z);
        let k = (t / 0.32).min(1.0);
        let (x, y) = match g.from {
            Some(f) => (f.0 + (head.0 - f.0) * k, f.1 + (head.1 - f.1) * k - (k * std::f32::consts::PI).sin() * 18.0),
            None => (head.0, head.1 + 8.0 * (1.0 - k)),
        };
        let (x, y) = (x as i32 - cx, y as i32 - cy);
        // the last moment it blinks
        if t > 0.9 && (t * 20.0) as i32 % 2 == 0 {
            continue;
        }
        if k >= 1.0 && g.name != "Gold" && g.name != "Heart" {
            for q in 0..8 {
                let a = q as f32 * 0.785 + t * 2.0;
                let r = 11.0 + (t * 9.0 + q as f32).sin() * 1.5;
                fb.put(x + (a.cos() * r) as i32, y + (a.sin() * r) as i32, if q % 2 == 0 { 0xfff4a0ff } else { 0xffffffc0 });
            }
        }
        if let Some(img) = sprite_frame(&w.proj, &g.name) {
            fb.blit(img, x - img.w as i32 / 2, y - img.h as i32 / 2, false);
        }
        if g.count > 1 {
            gfx::draw_text_outlined(fb, x + 5, y - 4, &format!("+{}", g.count), 0xfff4a0ff, 0x201828ff);
        }
    }
}

/// The sword, the pot over the player's head, flying things and effects.
pub fn draw_top(fb: &mut Frame, w: &World, cx: i32, cy: i32) {
    let p = &w.player;
    if p.visible && w.title.is_none() {
        draw_pops(fb, w, cx, cy);
    }
    // Carried pot.
    if let Some(i) = w.combat.carry {
        if let Some(img) = w.actors.get(i).and_then(|a| a.sprite).and_then(|s| w.proj.sprites.get(s)).and_then(|s| s.frames.first()) {
            fb.blit(img, p.fx as i32 - cx, p.fy as i32 - cy - 12 - p.z as i32, false);
        }
    }
    // Sword.
    if let Some(s) = &w.combat.swing {
        let k = (s.t / s.time).min(1.0);
        let (ox, oy) = (p.fx + 8.0 - cx as f32, p.fy + 10.0 - cy as f32 - p.z);
        // Trail.
        for st in 0..24 {
            let kk = k * st as f32 / 24.0;
            // it fades behind the weapon
            if s.style == Style::Throw || k - kk > 0.6 {
                continue;
            }
            let (a, r) = s.style.at(s.dir, kk);
            let a = a.to_radians();
            fb.put((ox + a.cos() * (r + 9.0)) as i32, (oy + a.sin() * (r + 9.0)) as i32, 0xffffff70);
        }
        let (a, reach) = s.style.at(s.dir, k);
        let a = a.to_radians();
        let (ca, sa) = (a.cos(), a.sin());
        // The weapon in the hand: its own picture. Without one: a plain blade.
        let held = gear::weapon(&w.proj, &w.worn);
        let drawn = s.style == Style::Throw || held.is_some_and(|g| gear::draw_swung(fb, &w.proj, g, ox + ca * reach, oy + sa * reach, a.to_degrees()));
        for r in (3..=16).filter(|_| !drawn) {
            let (x, y) = ((ox + ca * (r as f32 + reach - 5.0)) as i32, (oy + sa * (r as f32 + reach - 5.0)) as i32);
            match r {
                3..=5 => fb.put(x, y, 0x7a4a24ff),
                6 => {
                    for q in -2..=2 {
                        fb.put(x + (-sa * q as f32) as i32, y + (ca * q as f32) as i32, 0xe8b830ff);
                    }
                }
                _ => {
                    fb.put(x, y, 0xe8f0ffff);
                    fb.put(x + 1, y, 0x9aa8c8ff);
                }
            }
        }
    }
    // Shots.
    for s in &w.combat.shots {
        let (x, y) = (s.x as i32 - cx, s.y as i32 - cy);
        match s.kind {
            ShotKind::Rock(Some(p)) | ShotKind::Weapon(Some(p)) => {
                // it tumbles while it flies
                if let Some(img) = w.proj.sprites.get(p).map(|s| s.thumb()) {
                    let quarter = (s.t * 14.0) as i32 % 4;
                    let turned;
                    let img = if quarter == 0 { img } else { turned = turn(img, quarter); &turned };
                    height::draw_shadow(fb, x, y + 9, 8);
                    fb.blit(img, x - img.w as i32 / 2, y - img.h as i32 / 2, false);
                }
            }
            ShotKind::Weapon(None) => fb.fill_rect(x - 2, y - 2, 4, 4, 0xe8f0ffff),
            ShotKind::Rock(None) => {
                fb.fill_rect(x - 2, y - 2, 5, 5, 0x6a5a50ff);
                fb.fill_rect(x - 1, y - 2, 2, 2, 0xb0a090ff);
                fb.rect(x - 3, y - 3, 7, 7, 0x2a1e2e80);
            }
            ShotKind::Pot(sprite, _) => {
                let k = (s.t / s.life).min(1.0);
                let z = 12.0 * (1.0 - k) + (std::f32::consts::PI * k).sin() * 6.0;
                height::draw_shadow(fb, x, y + 3, 10);
                if let Some(img) = sprite.and_then(|si| w.proj.sprites.get(si)).and_then(|s| s.frames.first()) {
                    fb.blit(img, x - 8, y - 12 - z as i32, false);
                }
            }
        }
    }
    // Effects.
    for e in &w.combat.effects {
        let (x, y) = (e.x as i32 - cx, e.y as i32 - cy);
        let k = e.t / 0.5;
        if k < 0.0 {
            continue; // later
        }
        match e.kind {
            FxKind::Dust => {
                let (d, s) = ((3.0 + k * 9.0) as i32, (3.0 * (1.0 - k)).ceil() as i32);
                let c = 0xf4f8ff00 | (200.0 * (1.0 - k)) as u32;
                fb.fill_rect(x - d - s / 2, y - (k * 4.0) as i32, s, s, c);
                fb.fill_rect(x + d - s / 2, y - (k * 4.0) as i32, s, s, c);
            }
            FxKind::Poof => {
                let r = 3.0 + k * 9.0;
                for q in 0..6 {
                    let a = q as f32 * 1.047 + k * 2.0;
                    let (px, py) = (x + (a.cos() * r) as i32, y + (a.sin() * r) as i32);
                    let s = (4.0 * (1.0 - k)).max(1.0) as i32;
                    fb.fill_rect(px - s / 2, py - s / 2, s, s, if q % 2 == 0 { 0xffffffe0 } else { 0xc8c8d8e0 });
                }
            }
            FxKind::Shards | FxKind::Leaves => {
                let col = if e.kind == FxKind::Leaves { [0x58a848ff, 0x3a7a38ff] } else { [0xc88a50ff, 0x8a5430ff] };
                for q in 0..6 {
                    let a = q as f32 * 1.047 + 0.4;
                    let d = 3.0 + k * 12.0;
                    let lift = (std::f32::consts::PI * k).sin() * 6.0;
                    let (px, py) = (x + (a.cos() * d) as i32, y + (a.sin() * d * 0.6 - lift) as i32);
                    fb.fill_rect(px, py, 2, 2, col[q % 2]);
                }
            }
            FxKind::Spark => {
                if k < 0.5 {
                    let r = (2.0 + k * 8.0) as i32;
                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        for q in 1..=r {
                            fb.put(x + dx * q, y + dy * q, 0xfff8c0ff);
                        }
                    }
                }
            }
        }
    }
}

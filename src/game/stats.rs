//! The numbers behind the player and the monsters: attack, defense, levels, effects like
//! poison, and what the screen shows of them (health bars, numbers, the boss bar).
use super::*;
use crate::cards;
use combat::{alive_enemy, prm, FxKind, Hook};

/// An effect on somebody: poison, slow... or any word a script made up.
#[derive(Clone, Debug, PartialEq)]
pub struct Status {
    pub name: String,
    pub left: f32,
    /// Until it does something again.
    tick: f32,
}

/// A number that flies up: how much health something lost or got.
#[derive(Clone, Debug)]
pub struct Number {
    x: f32,
    y: f32,
    t: f32,
    text: String,
    color: u32,
}

impl Actor {
    pub fn has_status(&self, name: &str) -> bool {
        if name == "freeze" {
            return self.frozen > 0.0;
        }
        self.statuses.iter().any(|s| s.name.eq_ignore_ascii_case(name))
    }
    /// How fast it is because of its effects.
    pub fn haste(&self) -> f32 {
        let k = if self.has_status("fast") { 1.6 } else { 1.0 };
        k * if self.has_status("slow") { 0.5 } else { 1.0 }
    }
}

impl World {
    fn num_var(&self, name: &str) -> Option<f64> {
        match self.vars.get(name) {
            Some(Var::Num(n)) => Some(*n),
            _ => None,
        }
    }
    /// A number of the player itself, without weapon and clothes. They are normal memories, so
    /// they are saved, and screens and old scripts can use them.
    pub fn own(&self, stat: &str) -> f64 {
        let s = &self.proj.settings;
        match stat {
            "attack" => self.num_var("sword_power").unwrap_or(s.attack as f64),
            "defense" => self.num_var("defense").unwrap_or(s.defense as f64),
            "speed" => self.num_var("walk_speed").unwrap_or(s.player_speed as f64),
            "level" => self.num_var("level").unwrap_or(1.0),
            "xp" => self.num_var("xp").unwrap_or(0.0),
            _ => 0.0,
        }
    }
    pub fn set_own(&mut self, stat: &str, v: f64) {
        let v = if v.is_finite() { v } else { 0.0 };
        match stat {
            "attack" => self.vars.insert("sword_power".into(), Var::Num(v)),
            "speed" => self.vars.insert("walk_speed".into(), Var::Num(v)),
            _ => self.vars.insert(stat.into(), Var::Num(v)),
        };
    }
    /// What the things the player wears, holds or carries add to a number.
    pub fn bonus(&self, stat: &str) -> f64 {
        let on = |i: &&items::Item| !i.kind.worn() || self.wearing(&i.name);
        self.inventory.iter().filter_map(|s| items::find(&self.proj, &s.name)).filter(on).filter_map(|i| i.bonus.get(stat)).sum()
    }
    /// All the health the player can have now.
    pub fn most_hp(&self) -> i32 {
        (self.max_hp + self.bonus("maxHealth").round() as i32).max(1)
    }
    pub fn xp_needed(&self) -> i64 {
        (self.proj.settings.xp_needed.max(1) as f64 * self.own("level").max(1.0)).round() as i64
    }
    /// The player gets XP. When it is enough, levelUp() in the Player script runs.
    pub fn set_xp(&mut self, v: f64) {
        self.set_own("xp", v.max(0.0));
        if !self.proj.settings.levels {
            return;
        }
        for _ in 0..50 {
            let (xp, need) = (self.own("xp"), self.xp_needed() as f64);
            if xp < need {
                break;
            }
            self.set_own("xp", xp - need);
            let l = self.own("level") + 1.0;
            self.set_own("level", l);
            self.combat.hooks.push(Hook::LevelUp);
        }
    }

    // ---- effects ----

    /// Put an effect on somebody for some seconds (0 = it stops).
    pub fn set_status(&mut self, t: Target, name: &str, secs: f32) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        let secs = secs.clamp(0.0, 3600.0);
        let a = self.actor_mut(t);
        if name.eq_ignore_ascii_case("freeze") {
            a.frozen = secs;
            return;
        }
        a.statuses.retain(|s| !s.name.eq_ignore_ascii_case(name));
        if secs > 0.0 {
            a.statuses.push(Status { name: name.to_lowercase(), left: secs, tick: 0.7 });
        }
    }

    pub(super) fn update_statuses(&mut self, dt: f32) {
        for k in 0..=self.actors.len() {
            let t = if k == self.actors.len() { Target::Player } else { Target::Actor(k) };
            let a = self.actor_mut(t);
            if a.dead || a.statuses.is_empty() && a.frozen <= 0.0 {
                continue;
            }
            if !combat::is_enemy(a) {
                a.frozen -= dt; // (monsters: see monster_ready)
            }
            let mut change: i32 = 0;
            for s in &mut a.statuses {
                s.left -= dt;
                s.tick -= dt;
                let (every, n) = match s.name.as_str() {
                    "poison" => (1.5, -1),
                    "burn" => (0.8, -1),
                    "regen" => (1.5, 1),
                    _ => continue,
                };
                if s.tick <= 0.0 {
                    s.tick = every;
                    change += n;
                }
            }
            a.statuses.retain(|s| s.left > 0.0);
            match t {
                Target::Player if change < 0 && self.hp > 1 => {
                    let n = change.abs().min(self.hp - 1);
                    self.hp -= n;
                    self.sound("hurt");
                    self.number(t, n, false);
                }
                Target::Player if change > 0 && self.hp < self.most_hp() => {
                    self.set_hp(self.hp + change);
                    self.number(t, change, true);
                }
                Target::Actor(i) if change < 0 && self.actors[i].max_hp > 0 => self.lose_health(i, -change),
                Target::Actor(i) if change > 0 => {
                    let a = &mut self.actors[i];
                    a.hp = (a.hp + change).min(a.max_hp);
                }
                _ => {}
            }
        }
        for n in &mut self.combat.numbers {
            n.t += dt;
        }
        self.combat.numbers.retain(|n| n.t < 0.8);
    }

    /// Let a number fly up from somebody.
    pub fn number(&mut self, t: Target, n: i32, good: bool) {
        if !self.proj.settings.hit_numbers || n == 0 || self.in_scene {
            return;
        }
        let a = self.actor(t);
        let (x, y) = (a.fx + 8.0, a.fy - (a.size as f32 - 16.0).max(0.0) * 0.6);
        let color = if good {
            0x90f080ff
        } else if t == Target::Player {
            0xff8080ff
        } else {
            0xffffffff
        };
        let text = if good { format!("+{n}") } else { n.to_string() };
        let side = (self.combat.numbers.len() % 3) as f32 * 5.0 - 5.0;
        self.combat.numbers.push(Number { x: x + side, y, t: 0.0, text, color });
    }

    /// A new thing on this map, like the one with that name (on any map). It is gone when the
    /// player leaves.
    pub fn spawn(&mut self, name: &str, at: Option<(i32, i32)>) -> Result<usize, String> {
        let proj = self.proj.clone();
        let fits = |o: &&Object| o.name.eq_ignore_ascii_case(name.trim());
        let here = &proj.maps[self.map];
        let Some(o) = here.objects.iter().find(fits).or_else(|| proj.maps.iter().flat_map(|m| m.objects.iter()).find(fits)) else {
            return Err(format!("spawn(): there is no \"{name}\" on any map. Put one somewhere (it can be hidden), then it can be copied"));
        };
        if self.actors.len() > 400 {
            return Err("spawn(): there are too many things on this map".into());
        }
        let mut o = o.clone();
        o.id = 1_000_000 + self.actors.len() as u32;
        o.hidden = false;
        o.show_when.clear();
        o.hide_when.clear();
        let me = self.owner_actor().map(|i| (self.actors[i].x, self.actors[i].y)).unwrap_or_else(|| self.player_tile());
        let free = |w: &World, p: (i32, i32)| here.inside(p.0, p.1) && !w.blocked(p.0, p.1, None) && !here.is_hole(p.0, p.1);
        let (x, y) = at.unwrap_or_else(|| {
            let near = |r: i32| (-r..=r).flat_map(move |dy| (-r..=r).map(move |dx| (me.0 + dx, me.1 + dy)));
            (1..4).flat_map(near).find(|p| free(self, *p)).unwrap_or(me)
        });
        (o.x, o.y) = (x.clamp(0, here.w as i32 - 1), y.clamp(0, here.h as i32 - 1));
        let mut a = Actor::new(o, &proj);
        a.level = here.level(a.x, a.y);
        a.visible = true;
        let i = self.actors.len();
        self.combat.effects.push(combat::Effect { x: a.fx + 8.0, y: a.fy + 8.0, t: 0.0, kind: FxKind::Poof });
        self.actors.push(a);
        Ok(i)
    }

    /// The numbers that screens can show: {level}, {attack}...
    pub fn stats(&self) -> Vec<(&'static str, f64)> {
        vec![
            ("health", self.hp as f64),
            ("maxhealth", self.most_hp() as f64),
            ("attack", self.sword_power() as f64),
            ("defense", self.armor() as f64),
            ("speed", self.walk_speed() as f64),
            ("level", self.own("level")),
            ("xp", self.own("xp")),
            ("xpneeded", self.xp_needed() as f64),
        ]
    }
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// The color of somebody with an effect (it comes and goes).
pub fn tint(a: &Actor, time: f64) -> Option<u32> {
    let s = a.statuses.iter().find(|s| cards::EFFECTS.iter().any(|e| e.0 == s.name))?;
    let k = ((time * 6.0).sin() * 0.5 + 0.5) as f32;
    Some(cards::effect_color(&s.name) & 0xffffff00 | (40.0 + k * 90.0) as u32)
}

fn bar(fb: &mut Frame, x: i32, y: i32, w: i32, h: i32, k: f32, color: u32) {
    fb.fill_rect(x - 1, y - 1, w + 2, h + 2, 0x181420ff);
    fb.fill_rect(x, y, w, h, 0x5a3040ff);
    let full = ((w as f32 * k.clamp(0.0, 1.0)).ceil() as i32).min(w);
    if k > 0.0 {
        fb.fill_rect(x, y, full, h, color);
        if h > 2 {
            fb.fill_rect(x, y, full, 1, 0xffffff60);
        }
    }
}

fn health_color(k: f32) -> u32 {
    match k {
        k if k > 0.6 => 0x60d060ff,
        k if k > 0.3 => 0xf0c040ff,
        _ => 0xf04858ff,
    }
}

/// Health bars over the monsters, and the numbers that fly up.
pub fn draw_bars(fb: &mut Frame, w: &World, cx: i32, cy: i32) {
    if w.in_scene {
        return;
    }
    for a in w.actors.iter().filter(|a| a.visible && !a.dead && a.max_hp > 0) {
        let show = match if combat::is_enemy(a) { prm(&a.obj, "bar") } else { "When hurt".into() }.as_str() {
            "Always" => true,
            "Never" | "Boss" => false,
            _ => a.hp < a.max_hp,
        };
        if !show {
            continue;
        }
        let (bw, k) = ((a.size - 4).clamp(12, 30), a.hp as f32 / a.max_hp as f32);
        let tall = a.sprite.and_then(|i| w.proj.sprites.get(i)).map(|s| s.thumb().h as i32).unwrap_or(16);
        let (x, y) = (a.fx.round() as i32 - cx + 8 - bw / 2, a.fy.round() as i32 - cy + 16 - tall - 4 - a.z as i32);
        bar(fb, x, y, bw, 2, k, health_color(k));
    }
    for n in &w.combat.numbers {
        let up = (n.t / 0.25).min(1.0) * 9.0;
        let wide = gfx::text_width(&n.text);
        gfx::draw_text_outlined(fb, (n.x - cx as f32) as i32 - wide / 2, (n.y - cy as f32 - up) as i32 - 4, &n.text, n.color, 0x201828ff);
    }
}

/// The big bar of a boss, at the bottom of the screen.
pub fn draw_boss(fb: &mut Frame, w: &World) {
    if w.in_scene || w.dialog.is_some() || w.title.is_some() {
        return;
    }
    let here = |i: &usize| {
        let a = &w.actors[*i];
        alive_enemy(a) && prm(&a.obj, "bar") == "Boss" && w.player_in_room(*i) && (a.hp < a.max_hp || w.to_player(*i).2 < 110.0)
    };
    for (row, i) in (0..w.actors.len()).filter(here).take(2).enumerate() {
        let a = &w.actors[i];
        let (bw, y) = ((w.vw - 36).min(160), w.vh - 9 - row as i32 * 16);
        let x = (w.vw - bw) / 2;
        gfx::draw_text_outlined(fb, x, y - 10, &a.obj.name, 0xf8f0d8ff, 0x201828ff);
        bar(fb, x, y, bw, 4, a.hp as f32 / a.max_hp.max(1) as f32, 0xf04858ff);
    }
}

/// The player's health as a bar, the level, and the effects on the player.
pub fn draw_player_hud(fb: &mut Frame, w: &World) {
    let s = &w.proj.settings;
    let mut y = 2;
    if s.show_hearts {
        let most = w.most_hp();
        if s.health_as_bar {
            let k = w.hp as f32 / most as f32;
            gfx::draw_char(fb, 3, y, CH_HEART, 0xf04858ff);
            bar(fb, 12, y + 1, 48, 5, k, health_color(k));
            gfx::draw_text_outlined(fb, 64, y, &format!("{}/{}", w.hp, most), 0xffffffff, 0x201828ff);
        } else {
            for h in 0..(most + 1) / 2 {
                let (x, y) = (3 + (h % 10) * 7, y + h / 10 * 8);
                let v = w.hp - h * 2;
                let c = if v >= 2 { CH_HEART } else if v == 1 { CH_HEART_HALF } else { CH_HEART_EMPTY };
                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    gfx::draw_char(fb, x + dx, y + dy, CH_HEART, 0x201828ff);
                }
                gfx::draw_char(fb, x, y, CH_HEART, 0x5a3040ff);
                if c != CH_HEART_EMPTY {
                    gfx::draw_char(fb, x, y, c, 0xf04858ff);
                }
            }
            y += ((most + 1) / 2 - 1).max(0) / 10 * 8;
        }
        y += 11;
        if s.levels {
            let t = format!("Lv {}", w.own("level") as i64);
            gfx::draw_text_outlined(fb, 3, y, &t, 0xf8e070ff, 0x201828ff);
            bar(fb, 7 + gfx::text_width(&t), y + 3, 30, 2, w.own("xp") as f32 / w.xp_needed() as f32, 0x70b0ffff);
            y += 11;
        }
    }
    for st in &w.player.statuses {
        let t = format!("{} {}", st.name, st.left.ceil() as i32);
        gfx::draw_text_outlined(fb, 3, y, &t, cards::effect_color(&st.name), 0x201828ff);
        y += 10;
    }
}

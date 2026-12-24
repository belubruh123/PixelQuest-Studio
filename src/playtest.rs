//! Plays Snowlight Eve from the bedroom to the fireworks, the way a player does it: with the
//! arrow keys and Z, C, V. It finds its way with the map, fights what comes close, and looks at
//! what a player would run into: locked ways, monsters that are too strong, mistakes in scripts.
//!   pixelquest --play-through <folder for pictures>
//! (Items are chosen with the same call the bag makes, not by moving through the bag.)

use crate::game::{Game, Input, Var};
use crate::project::*;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

pub struct Bot {
    pub g: Game,
    pub frames: u64,
    pub wrong: Vec<String>,
    out: Option<String>,
    shots: usize,
    hp: i32,
    lost: i32,
    faints: usize,
    beaten: usize,
    tap: bool,
    /// How long it has been walking against something in a fight.
    still: u32,
    was: (f32, f32),
    /// Films what happens (see film.rs).
    pub reel: Option<crate::film::Film>,
    pub cam: crate::film::Cam,
    pub quiet: bool,
    /// Which song played where, in the order they came.
    heard: Vec<(String, String)>,
}

const DT: f32 = 1.0 / 60.0;

impl Bot {
    pub fn new(proj: Project, out: Option<String>) -> Bot {
        Self::with(Game::new(Rc::new(proj), None, None), out)
    }
    /// Starts on a place of a map, without the title.
    pub fn new_at(proj: Project, at: (usize, i32, i32)) -> Bot {
        Self::with(Game::new(Rc::new(proj), None, Some(at)), None)
    }
    fn with(g: Game, out: Option<String>) -> Bot {
        Bot { g, frames: 0, wrong: vec![], out, shots: 0, hp: 0, lost: 0, faints: 0, beaten: 0, tap: false, still: 0, was: (0.0, 0.0), reel: None, cam: Default::default(), quiet: false, heard: vec![] }
    }

    pub fn film_keys(&mut self, i: Input) {
        self.step(i);
    }
    fn step(&mut self, i: Input) {
        if self.reel.as_ref().is_some_and(|f| f.on && f.count >= f.most) {
            return; // enough filmed: the rest of a fight doesn't matter
        }
        let faint = self.g.world.borrow().faint > 0.0;
        let alive = self.living();
        self.g.update(DT, i);
        self.frames += 1;
        let mut w = self.g.world.borrow_mut();
        w.sounds.clear();
        if let Some(song) = w.music_req.take() {
            let place = w.cur_map().name.clone();
            if self.heard.last().map(|h| &h.1) != Some(&song) {
                self.heard.push((place, song));
            }
        }
        self.lost += (self.hp - w.hp).max(0);
        self.hp = w.hp;
        self.faints += (!faint && w.faint > 0.0) as usize;
        let at = w.cur_map().name.clone();
        for e in w.errors.drain(..) {
            let e = format!("on {at}: {e}");
            if !self.wrong.contains(&e) {
                self.wrong.push(e);
            }
        }
        drop(w);
        let now = self.living();
        if now.0 == alive.0 {
            self.beaten += alive.1.saturating_sub(now.1);
        }
        if self.reel.is_some() {
            self.film_step();
        }
    }
    fn living(&self) -> (u32, usize) {
        let w = self.g.world.borrow();
        (w.gen, w.enemies_left())
    }
    pub fn wait(&mut self, frames: usize) {
        (0..frames).for_each(|_| self.step(Input::default()));
    }
    /// Press the key once (it has to come up in between).
    fn press(&mut self, i: Input) {
        self.step(i);
        self.step(Input::default());
    }

    fn picture(&mut self) -> Img {
        let fb = self.g.render();
        let mut img = Img::new(fb.w, fb.h);
        img.px.copy_from_slice(&fb.px);
        img
    }
    fn save(&mut self, name: &str, img: &Img) {
        if let Some(dir) = self.out.clone() {
            self.shots += 1;
            let _ = std::fs::create_dir_all(&dir);
            let big = crate::media::scale_to(img, img.w * 2);
            if let Ok(b) = crate::exe_build::png_bytes(if img.w == img.h { &big } else { img }) {
                let _ = std::fs::write(format!("{dir}/{:02} {name}.png", self.shots), b);
            }
        }
    }
    pub fn snap(&mut self, name: &str) {
        let p = self.picture();
        self.save(name, &p);
    }
    /// Some pictures next to each other: how something moves.
    pub fn film(&mut self, name: &str, many: usize, every: usize) {
        let mut all: Vec<Img> = vec![];
        for _ in 0..many {
            all.push(self.picture());
            self.wait(every);
        }
        let cols = many.min(6);
        let (w, h) = (all[0].w + 2, all[0].h + 2);
        let mut o = Img::filled(w * cols, h * many.div_ceil(cols), 0x000000ff);
        for (k, p) in all.iter().enumerate() {
            for y in 0..p.h {
                let at = ((k / cols) * h + y) * o.w + (k % cols) * w;
                o.px[at..at + p.w].copy_from_slice(&p.px[y * p.w..(y + 1) * p.w]);
            }
        }
        self.save(name, &o);
    }

    fn busy(&self) -> bool {
        let w = self.g.world.borrow();
        w.dialog.is_some() || w.in_scene || w.warp.is_some() || w.faint > 0.0 || w.fall.is_some() || w.air.is_some() || w.scroll.is_some() || self.g.host.blocking()
    }
    /// Read everything somebody says, and wait until the game goes on.
    pub fn listen(&mut self) {
        for f in 0..60 * 90 {
            if !self.busy() {
                self.wait(2);
                if !self.busy() {
                    return;
                }
            }
            let talk = self.g.world.borrow().dialog.is_some();
            self.step(Input { a: talk && f % 8 == 0, ..Default::default() });
        }
        let at = self.at();
        self.wrong.push(format!("the game never goes on: {at}"));
    }
    fn at(&self) -> String {
        let w = self.g.world.borrow();
        let (x, y) = w.player_tile();
        format!("on {} at {x},{y}, health {}/{}", w.cur_map().name, w.hp, w.most_hp())
    }
    pub fn map(&self) -> String {
        self.g.world.borrow().cur_map().name.clone()
    }
    pub fn has(&self, item: &str) -> bool {
        self.g.world.borrow().count(item) > 0
    }
    pub fn check(&mut self, ok: bool, what: &str) {
        if !ok {
            let at = self.at();
            self.wrong.push(format!("{what} ({at})"));
            let bag: Vec<String> = self.g.world.borrow().inventory.iter().map(|i| format!("{} {}", i.count, i.name)).collect();
            println!("[play] WRONG: {what} ({at}) bag: {}", bag.join(", "));
            self.snap("WRONG");
        }
    }
    pub fn note(&self, what: &str) {
        let w = self.g.world.borrow();
        println!("[play] {:>5.1} min  {what:<46} health {:>2}/{}  gold {:>3}  fainted {}", self.frames as f64 / 3600.0, w.hp, w.most_hp(), w.count("Gold"), self.faints);
    }

    // ---- the way ----

    /// The way to one of the goals. Doors are only stepped on when they are a goal; pots and
    /// bushes are in the way until they are cut.
    fn way(&self, goals: &[(i32, i32)]) -> Option<Vec<(i32, i32)>> {
        let w = self.g.world.borrow();
        let map = w.cur_map();
        let mut bad: HashMap<(i32, i32), bool> = HashMap::new();
        for (i, a) in w.actors.iter().enumerate() {
            if !a.visible || crate::game::combat::is_enemy(a) {
                continue;
            }
            let cut = matches!(a.obj.behavior.as_str(), "pot" | "bush");
            if a.obj.behavior == "door" || (a.solid && !cut) {
                bad.insert((a.x, a.y), true);
            }
            let _ = i;
        }
        let from = w.player_tile();
        let mut came: HashMap<(i32, i32), (i32, i32)> = HashMap::from([(from, from)]);
        let mut next = VecDeque::from([from]);
        while let Some((x, y)) = next.pop_front() {
            if goals.contains(&(x, y)) {
                let mut p = vec![(x, y)];
                while let Some(b) = came.get(p.last()?).filter(|b| *b != p.last().unwrap()) {
                    p.push(*b);
                }
                p.reverse();
                return Some(p);
            }
            for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                let n = (x + dx, y + dy);
                let free = map.inside(n.0, n.1) && !w.proj.cell_solid(map, n.0, n.1) && !map.is_hole(n.0, n.1) && (!bad.contains_key(&n) || goals.contains(&n));
                if free && !came.contains_key(&n) {
                    came.insert(n, (x, y));
                    next.push_back(n);
                }
            }
        }
        None
    }

    /// The keys that bring the player closer to a place (in dots). On ice it looks ahead.
    fn keys_to(&self, x: f32, y: f32, close: f32) -> Input {
        let w = self.g.world.borrow();
        let ahead = if w.on_ice() { w.walk_speed() * 16.0 * 0.8 * 0.45 } else { 0.0 };
        let (dx, dy) = (x - w.player.fx - w.slide.0 * ahead, y - w.player.fy - w.slide.1 * ahead);
        Input { left: dx < -close, right: dx > close, up: dy < -close, down: dy > close, ..Default::default() }
    }

    fn key(d: Dir) -> Input {
        Input { up: d == Dir::Up, down: d == Dir::Down, left: d == Dir::Left, right: d == Dir::Right, ..Default::default() }
    }

    /// The nearest living monster in this room, and how far away it is.
    fn foe(&self) -> Option<(usize, f32)> {
        let w = self.g.world.borrow();
        let rooms = w.camera_mode == CameraMode::Screen;
        let room = |x: i32, y: i32| (x.div_euclid(w.vw / 16), y.div_euclid(w.vh / 16));
        let me = w.player_tile();
        (0..w.actors.len())
            .filter(|i| crate::game::combat::alive_enemy(&w.actors[*i]) && (!rooms || room(w.actors[*i].x, w.actors[*i].y) == room(me.0, me.1)))
            .map(|i| (i, w.to_player(i).2))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Nothing stands between the player and monster i.
    fn close_to(&self, i: usize) -> bool {
        let w = self.g.world.borrow();
        let a = &w.actors[i];
        let at = (((a.fx + 8.0) / 16.0).floor() as i32, ((a.fy + 11.0) / 16.0).floor() as i32);
        drop(w);
        self.way(&[at, (at.0, at.1 - 1), (at.0, at.1 + 1)]).is_some_and(|w| w.len() <= 4)
    }

    /// Eat something when it gets dangerous.
    fn eat(&mut self) {
        let food = {
            let w = self.g.world.borrow();
            let low = w.hp <= 2 && w.hp > 0 && w.dialog.is_none() && !self.g.host.blocking();
            ["Hot Cocoa", "Gingerbread Cookie", "Candy Cane"].into_iter().find(|f| low && w.count(f) > (*f == "Candy Cane" && !w.events.contains("fed")) as i64)
        };
        if let Some(f) = food {
            self.g.world.borrow_mut().choose_item(f);
            self.wait(3);
        }
    }

    /// One moment of a fight with monster i.
    fn hit(&mut self, i: usize) {
        self.eat();
        let (dx, dy, swinging, facing) = {
            let w = self.g.world.borrow();
            let a = &w.actors[i];
            let tall = (a.size as f32 - 16.0).max(0.0) * 0.35;
            (a.fx - w.player.fx, a.fy - tall - w.player.fy, w.combat.swing.is_some(), w.player.facing)
        };
        if std::env::var("PQ_BOT").is_ok() {
            let w = self.g.world.borrow();
            println!("  {} d {dx:.0},{dy:.0} me {:.0},{:.0} faces {facing:?} swing {swinging} hp {} foe {} hp {} hurt {:.1}", self.frames, w.player.fx, w.player.fy, w.hp, w.actors[i].obj.name, w.actors[i].hp, w.hurt_t);
        }
        if swinging {
            return self.step(Input::default());
        }
        let side = dx.abs() > dy.abs();
        let (far, off) = if side { (dx.abs(), dy.abs()) } else { (dy.abs(), dx.abs()) };
        let d = match (side, dx > 0.0, dy > 0.0) {
            (true, true, _) => Dir::Right,
            (true, false, _) => Dir::Left,
            (false, _, true) => Dir::Down,
            _ => Dir::Up,
        };
        if far < 22.0 && off < 11.0 {
            if facing != d {
                return self.step(Self::key(d));
            }
            self.tap = !self.tap;
            return self.step(Input { a: self.tap, ..Default::default() });
        }
        // close in from the side it is on
        let (x, y, now) = {
            let w = self.g.world.borrow();
            let a = &w.actors[i];
            (a.fx, a.fy, (w.player.fx, w.player.fy))
        };
        // something stands between them, like a signpost: swing over it, then walk around it
        self.still = if (now.0 - self.was.0).abs() + (now.1 - self.was.1).abs() < 0.05 { self.still + 1 } else { 0 };
        self.was = now;
        if self.still > 30 {
            if self.still < 60 {
                self.tap = !self.tap;
                return self.step(Input { a: self.tap, ..Default::default() });
            }
            self.still = 0;
            let ways = if side { [Dir::Up, Dir::Down] } else { [Dir::Left, Dir::Right] };
            let k = Self::key(ways[(self.frames / 7 % 2) as usize]);
            for _ in 0..24 {
                self.step(k);
            }
            return;
        }
        let k = self.keys_to(x, y, 4.0);
        self.step(k);
    }

    /// Walk somewhere, and fight what comes close.
    pub fn go(&mut self, goals: &[(i32, i32)]) -> bool {
        let gen = self.g.world.borrow().gen;
        let (mut stuck, mut last) = (0, (0.0, 0.0));
        let mut old: Option<(u64, Vec<(i32, i32)>)> = None;
        for _ in 0..60 * 45 {
            if self.g.world.borrow().gen != gen {
                return true; // through a door
            }
            if self.busy() {
                self.listen();
                continue;
            }
            if let Some((i, far)) = self.foe() {
                if far < 34.0 && self.close_to(i) {
                    self.hit(i);
                    continue;
                }
            }
            // looking for the way takes long: only on a new square, or sometimes
            let me = self.g.world.borrow().player_tile();
            let known = old.take().filter(|(f, w)| self.frames < f + 40 && w[0] == me);
            let Some((when, way)) = known.or_else(|| self.way(goals).map(|w| (self.frames, w))) else {
                // a shut door? Beat everybody in the room
                match self.foe() {
                    Some((i, _)) => {
                        let at = (self.g.world.borrow().actors[i].x, self.g.world.borrow().actors[i].y);
                        match self.way(&[at]) {
                            Some(w) => self.along(&w),
                            None => self.hit(i),
                        }
                        continue;
                    }
                    None => {
                        self.wait(20);
                        if self.way(goals).is_some() {
                            continue;
                        }
                        self.check(false, &format!("there is no way to {goals:?}"));
                        return false;
                    }
                }
            };
            if way.len() == 1 {
                let (x, y) = ((way[0].0 * 16) as f32, (way[0].1 * 16) as f32);
                let k = self.keys_to(x, y, 2.5);
                if !(k.up || k.down || k.left || k.right) {
                    return true;
                }
                self.step(k);
            } else {
                self.along(&way);
            }
            old = Some((when, way));
            let now = (self.g.world.borrow().player.fx, self.g.world.borrow().player.fy);
            stuck = if (now.0 - last.0).abs() + (now.1 - last.1).abs() < 0.05 { stuck + 1 } else { 0 };
            last = now;
            if stuck > 40 && stuck % 40 < 12 {
                // somebody stands in the way: a few steps to the side
                let d = Dir::ALL[(self.frames / 40 % 4) as usize];
                self.step(Self::key(d));
            }
            if stuck > 900 {
                self.check(false, &format!("stuck on the way to {goals:?}"));
                return false;
            }
        }
        self.check(false, &format!("it takes for ever to get to {goals:?}"));
        false
    }
    /// One step along a way. What can be cut is cut.
    fn along(&mut self, way: &[(i32, i32)]) {
        let Some(n) = way.get(1) else { return self.step(Input::default()) };
        let (here, cut, facing) = {
            let w = self.g.world.borrow();
            let cut = w.actors.iter().any(|a| a.visible && !a.dead && (a.x, a.y) == *n && matches!(a.obj.behavior.as_str(), "pot" | "bush"));
            (w.player_tile(), cut, w.player.facing)
        };
        let d = Dir::ALL.into_iter().find(|d| d.delta() == (n.0 - here.0, n.1 - here.1)).unwrap_or(facing);
        if cut {
            if facing != d {
                return self.step(Self::key(d));
            }
            self.tap = !self.tap;
            return self.step(Input { a: self.tap, ..Default::default() });
        }
        let k = self.keys_to((n.0 * 16) as f32, (n.1 * 16) as f32, 1.5);
        self.step(k);
    }

    /// Through the door that leads to this map.
    pub fn door(&mut self, to: &str) {
        let from = self.map();
        if from == to {
            return;
        }
        let all: Vec<(i32, i32)> = {
            let w = self.g.world.borrow();
            w.actors.iter().filter(|a| a.obj.behavior == "door" && a.obj.params.get("map").is_some_and(|m| m == to)).map(|a| (a.x, a.y)).collect()
        };
        for _ in 0..4 {
            self.go(&all);
            self.listen();
            if self.map() == to {
                return;
            }
            // a door in a wall: push against it
            let d = {
                let w = self.g.world.borrow();
                let (x, y) = w.player_tile();
                Dir::ALL.into_iter().find(|d| all.contains(&(x + d.delta().0, y + d.delta().1)))
            };
            for _ in 0..40 {
                if let Some(d) = d {
                    self.step(Self::key(d));
                }
            }
            self.listen();
        }
        self.check(self.map() == to, &format!("the door from {from} to {to}"));
    }

    /// Walk up to a square and press Z.
    pub fn use_at(&mut self, x: i32, y: i32) {
        let mut around = vec![(x, y + 1), (x - 1, y), (x + 1, y), (x, y - 1)];
        around.retain(|a| self.way(&[*a]).is_some());
        if around.is_empty() {
            around = vec![(x, y + 1), (x - 1, y), (x + 1, y), (x, y - 1)];
        }
        if !self.go(&around) {
            return;
        }
        for _ in 0..30 {
            let (d, facing) = {
                let w = self.g.world.borrow();
                let me = w.player_tile();
                (Dir::ALL.into_iter().find(|d| (me.0 + d.delta().0, me.1 + d.delta().1) == (x, y)), w.player.facing)
            };
            match d {
                Some(d) if d == facing => break,
                Some(d) => self.step(Self::key(d)),
                None => break,
            }
        }
        self.wait(2);
        self.press(Input { a: true, ..Default::default() });
        self.wait(3);
    }
    pub fn open(&mut self, x: i32, y: i32) {
        self.use_at(x, y);
        self.listen();
    }
    pub fn talk(&mut self, name: &str) {
        let at = {
            let w = self.g.world.borrow();
            let i = (0..w.actors.len()).find(|i| w.actors[*i].obj.name == name && w.actors[*i].visible);
            i.map(|i| (w.actors[i].x, w.actors[i].y))
        };
        match at {
            Some((x, y)) => {
                self.use_at(x, y);
                self.check(self.g.world.borrow().dialog.is_some() || self.g.host.blocking(), &format!("{name} doesn't answer"));
                self.listen();
            }
            None => self.check(false, &format!("{name} isn't here")),
        }
    }
    /// Pick up what lies around.
    pub fn collect(&mut self) {
        for _ in 0..40 {
            let near = {
                let w = self.g.world.borrow();
                let me = (w.player.fx + 8.0, w.player.fy + 11.0);
                w.combat.drops.iter().map(|d| (d.x, d.y)).filter(|d| (d.0 - me.0).abs() < 100.0 && (d.1 - me.1).abs() < 90.0).min_by(|a, b| ((a.0 - me.0).abs() + (a.1 - me.1).abs()).total_cmp(&((b.0 - me.0).abs() + (b.1 - me.1).abs())))
            };
            let Some((x, y)) = near else { return };
            let goal = ((x / 16.0).floor() as i32, (y / 16.0).floor() as i32);
            if self.way(&[goal]).is_none() {
                return;
            }
            self.go(&[goal]);
            self.wait(12);
        }
    }
    /// Beat somebody.
    pub fn fight(&mut self, name: &str) {
        let Some(i) = (0..self.g.world.borrow().actors.len()).find(|i| self.g.world.borrow().actors[*i].obj.name == name) else {
            return self.check(false, &format!("{name} isn't here"));
        };
        let gen = self.g.world.borrow().gen;
        let mut called = false;
        for f in 0..60 * 180 {
            if self.g.world.borrow().gen != gen || self.g.world.borrow().actors[i].dead {
                break;
            }
            if self.busy() {
                self.listen();
                continue;
            }
            let n = self.living().1;
            if n > 1 && !called {
                called = true;
                self.wait(6);
                self.snap(&format!("{name} calls for help"));
            }
            // the snow globe, whenever it is ready (V)
            if f % 420 == 60 && self.has("Snow Globe") {
                if self.g.world.borrow().handy != "Snow Globe" {
                    self.g.world.borrow_mut().choose_item("Snow Globe");
                    self.wait(3);
                } else {
                    self.press(Input { v: true, ..Default::default() });
                }
                continue;
            }
            let who = self.foe().map(|f| f.0).unwrap_or(i);
            if self.close_to(who) {
                self.hit(who);
            } else {
                let at = (self.g.world.borrow().actors[who].x, self.g.world.borrow().actors[who].y);
                match self.way(&[at]) {
                    Some(w) => self.along(&w),
                    None => self.hit(who),
                }
            }
        }
        let dead = self.g.world.borrow().actors.get(i).is_some_and(|a| a.dead);
        self.check(dead, &format!("{name} can be beaten"));
    }
    /// Jingle's game: run to where the next present comes down.
    pub fn catch(&mut self) -> f64 {
        let on = |b: &Bot| matches!(b.g.world.borrow().vars.get("catching"), Some(Var::Bool(true)));
        let mut filmed = 0;
        for _ in 0..60 * 60 {
            if !on(self) {
                break;
            }
            let goal = {
                let w = self.g.world.borrow();
                let me = (w.player.fx + 8.0, w.player.fy + 11.0);
                w.combat.drops.iter().map(|d| (d.x, d.y)).min_by(|a, b| ((a.0 - me.0).abs() + (a.1 - me.1).abs()).total_cmp(&((b.0 - me.0).abs() + (b.1 - me.1).abs())))
            };
            match goal {
                Some((x, y)) => {
                    let n = self.g.world.borrow().combat.drops.len();
                    if n > 0 && filmed == 0 {
                        filmed = 1;
                        self.film("a present falls out of the sky", 18, 5);
                        continue;
                    }
                    let k = self.keys_to(x - 8.0, y - 11.0, 2.0);
                    self.step(k);
                }
                None => self.step(Input::default()),
            }
        }
        let n = match self.g.world.borrow().vars.get("caught") {
            Some(Var::Num(n)) => *n,
            _ => 0.0,
        };
        self.snap("the sack is empty");
        self.listen();
        n
    }
    /// Choose something in the bag. (What is worn already would be taken off.)
    pub fn choose(&mut self, item: &str) {
        if self.g.world.borrow().wearing(item) {
            return;
        }
        self.g.world.borrow_mut().choose_item(item);
        self.wait(4);
    }
}

/// The whole game. Gives the number of things that went wrong.
pub fn winter(proj: Project, out: Option<String>) -> usize {
    let start = std::time::Instant::now();
    let mut b = Bot::new(proj, out);
    b.wait(90);
    b.snap("title");
    b.press(Input { a: true, ..Default::default() });
    b.wait(30);
    b.listen();
    b.check(b.map() == "Holly's House", "the opening ends at home");
    b.use_at(1, 4);
    b.film("the present opens", 6, 5);
    b.listen();
    b.check(b.has("Bobble Hat"), "the first present");
    b.talk("Granny");
    b.door("Pinebell");
    b.note("out of the house");
    b.open(7, 5);
    b.snap("footprints in the snow");
    b.talk("Jingle");
    let n = b.catch();
    b.note(&format!("caught {n} of 24 presents"));
    b.check(n >= 8.0, "some presents can be caught");
    b.door("Toy Workshop");
    b.talk("Nib");
    b.check(b.has("Candy Cane Sword") && b.has("Round Present"), "Nib gives the sword and the presents");
    b.open(12, 8);
    b.door("Pinebell");
    b.talk("Tilly");
    b.talk("Tilly");
    b.check(b.has("Snowball"), "Tilly gives snowballs");
    b.choose("Candy Cane Sword");
    b.talk("Juniper");
    b.check(b.has("Sleigh Bell"), "Juniper gives her bell");
    b.g.world.borrow_mut().events.insert("fed".into());
    b.door("Carol's House");
    b.talk("Carol");
    b.door("Pinebell");
    b.note("the village is done");
    b.door("Frozen Lake");
    b.talk("Finn");
    b.check(b.has("Ice Skates"), "Finn gives his skates");
    b.talk("Barnaby");
    b.open(33, 2);
    b.open(20, 2);
    b.check(b.has("Top Hat"), "the top hat");
    b.go(&[(33, 24)]);
    b.wait(20);
    b.listen();
    b.check(b.has("Coal Lump"), "the lump of coal");
    b.snap("the frozen lake");
    b.note("hat and coal");
    b.choose("Sleigh Bell");
    b.listen();
    b.check(b.map() == "Pinebell", "the bell brings you home");
    b.door("Holly's House");
    b.talk("Granny");
    b.check(b.has("Wool Scarf"), "Granny knits the scarf");
    b.talk("Granny");
    b.door("Pinebell");
    b.talk("Guard");
    b.door("Frozen Lake");
    b.talk("Barnaby");
    b.check(b.has("Gold Star Light") && b.has("Snow Globe"), "the golden star");
    b.note("the GOLD star");
    b.choose("Sleigh Bell");
    b.listen();
    b.door("Gingerbread Wood");
    b.talk("Crumb");
    b.open(36, 18);
    b.open(29, 5);
    b.collect();
    b.snap("the gingerbread wood");
    b.open(5, 24);
    b.choose("Christmas Pudding");
    b.listen();
    b.door("Witch's Kitchen");
    b.listen();
    b.note("the witch's kitchen");
    b.fight("Candy Witch");
    b.film("the witch is beaten", 12, 5);
    b.collect();
    b.listen();
    b.check(b.has("Red Star Light"), "the red star");
    b.note("the RED star");
    b.choose("Sleigh Bell");
    b.listen();
    b.talk("Father Winter");
    b.door("Holly's House");
    b.talk("Granny");
    b.door("Pinebell");
    b.door("Castle Road");
    b.open(4, 25);
    b.check(b.has("Warm Coat"), "the warm coat");
    b.snap("castle road");
    b.talk("Ice Gate");
    b.door("Ice Castle");
    b.note("into the castle");
    b.open(4, 12);
    b.check(b.has("Key"), "the key");
    b.open(4, 3);
    b.choose("Christmas Pudding");
    b.listen();
    b.collect();
    b.note("the west of the castle");
    b.go(&[(24, 22)]);
    b.choose("Snowball");
    b.press(Dir::Right.into_input());
    b.press(Input { a: true, ..Default::default() });
    b.wait(50);
    b.listen();
    let thrown = b.g.world.borrow().events.contains("lever thrown");
    b.check(thrown, "the snowball throws the lever");
    b.choose("Candy Cane Sword");
    b.open(27, 11);
    b.check(b.has("Icicle Blade"), "the icicle blade");
    b.choose("Icicle Blade");
    b.open(27, 6);
    b.open(25, 3);
    b.note("the east of the castle");
    b.snap("the castle");
    b.open(15, 9);
    b.go(&[(15, 6)]);
    b.listen();
    b.note("the hall of the General");
    b.fight("Nutcracker General");
    b.film("the General is beaten", 12, 5);
    b.collect();
    b.listen();
    b.check(b.has("Blue Star Light"), "the blue star");
    b.note("the BLUE star");
    b.choose("Sleigh Bell");
    b.listen();
    b.check(b.map() == "Pinebell", "home again");
    b.use_at(22, 18);
    // the end: read, and look at the sky
    let mut filmed = false;
    for f in 0..60 * 60 {
        let (talk, ended, sky) = {
            let w = b.g.world.borrow();
            (w.dialog.is_some(), w.ended.is_some(), w.weather == crate::anim::Weather::Fireworks)
        };
        if sky && !filmed {
            filmed = true;
            b.film("fireworks", 12, 9);
        }
        if ended {
            break;
        }
        b.step(Input { a: talk && f % 40 == 0, ..Default::default() });
    }
    b.wait(120);
    b.snap("the end");
    b.check(filmed && b.g.world.borrow().ended.is_some(), "the tree shines, with fireworks");
    b.note("THE END");
    println!(
        "[play] {} monsters beaten, {} health points lost, fainted {} times; {:.1} minutes of playing in {:.0} seconds; {} wrong",
        b.beaten,
        b.lost,
        b.faints,
        b.frames as f64 / 3600.0,
        start.elapsed().as_secs_f32(),
        b.wrong.len()
    );
    // Every song has its moment.
    let all: Vec<String> = b.g.world.borrow().proj.songs.iter().map(|s| s.name.clone()).collect();
    let mut first: Vec<String> = vec![];
    for (place, song) in &b.heard {
        let line = format!("{place}: {song}");
        if first.last() != Some(&line) {
            first.push(line);
        }
    }
    println!("[play] music, in the order it came: {}", first.join(" > "));
    for name in all.iter().filter(|n| !b.heard.iter().any(|h| h.1 == **n)) {
        println!("[play] never heard: {name}");
    }
    for w in &b.wrong {
        println!("[play] WRONG {w}");
    }
    b.wrong.len()
}

trait IntoInput {
    fn into_input(self) -> Input;
}
impl IntoInput for Dir {
    fn into_input(self) -> Input {
        Bot::key(self)
    }
}

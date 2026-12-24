//! The game runtime: player, NPCs, camera, dialog, menus and drawing.

use crate::anim::{Light, Loop, Pose, Weather};
use crate::items;
use crate::gear;
use crate::height::{self, HStep};
pub mod combat;
pub mod stats;
use crate::gfx::{self, Frame, CH_ARROW_DOWN, CH_ARROW_RIGHT, CH_HEART, CH_HEART_EMPTY, CH_HEART_HALF};
use crate::project::*;
use crate::screens::{self, ScreenKind, UiCtx};
use crate::script::ScriptHost;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;

pub const LINES_PER_PAGE: usize = 3;
const NPC_SPEED: f32 = 4.0;
const SCROLL_TIME: f32 = 0.6;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Input {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub a: bool,
    pub b: bool,
    pub start: bool,
    /// Mouse position in game pixels (None = outside the game).
    pub mouse: Option<(i32, i32)>,
    /// Left mouse button held.
    pub click: bool,
    /// The jump / item button (C).
    pub c: bool,
    /// Free buttons for your own moves: press_v() and press_f() in the Player script.
    pub v: bool,
    pub f: bool,
    /// What the buttons come from, so that texts can name the right one.
    pub hand: Hand,
}

/// Keyboard, gamepad, or the buttons on the screen of a phone.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Hand {
    #[default]
    Keys,
    Pad,
    Touch,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Var {
    Bool(bool),
    Num(f64),
    Str(String),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    Player,
    Actor(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Wait {
    None,
    Dialog,
    Choice,
    Time(f32),
    Move(Target),
    Fade,
    Warp,
    Forever,
    /// A camera_to() slide.
    Camera,
    /// A title_card().
    Card,
    /// An open screen (menu), by its serial number.
    Screen(u32),
}

/// Who controls the camera during scenes (and after camera_to()).
#[derive(Clone, Debug, PartialEq)]
pub enum CamCtl {
    /// Sliding to a spot. `release`: give control back afterwards.
    Pan { from: (f32, f32), to: (f32, f32), t: f32, dur: f32, release: bool },
    Follow(Target),
    Hold((f32, f32)),
}

/// Set up when a scene moves to its stage map; applied right after the map loads.
#[derive(Clone, Debug)]
pub struct ScenePending {
    pub hide: bool,
    pub cam: (f32, f32),
    pub place: Option<(i32, i32, Dir)>,
}

/// A menu made in the Screens tab that is open right now.
#[derive(Clone, Debug)]
pub struct OpenScreen {
    pub idx: usize,
    pub sel: Option<u32>,
    pub sid: u32,
}

/// Who a running script belongs to.
#[derive(Clone, Debug, Default)]
pub struct Owner {
    pub actor: Option<usize>,
    pub gen: u32,
    pub key: String,
    pub name: String,
}

pub struct Actor {
    pub obj: Object,
    pub x: i32,
    pub y: i32,
    pub prev: (i32, i32),
    pub fx: f32,
    pub fy: f32,
    pub from: (f32, f32),
    pub move_t: f32,
    pub moving: bool,
    pub facing: Dir,
    pub sprite: Option<usize>,
    pub visible: bool,
    pub solid: bool,
    pub path: VecDeque<Dir>,
    pub path_wait: f32,
    pub speed: f32,
    pub anim: f32,
    pub frame: Option<usize>,
    pub ai_timer: f32,
    pub home: (i32, i32),
    pub patrol_pos: i32,
    pub patrol_back: bool,
    pub emote: Option<(String, f32)>,
    pub hop: f32,
    pub walking: bool,
    /// Walks through walls on its current path (scene walks that have no way around).
    pub ghost: bool,
    /// Height above the ground in pixels (jumping), drawn with a shadow.
    pub z: f32,
    /// 0 = normal size, 1 = gone (falling into a hole).
    pub shrink: f32,
    // ---- fighting (enemies, pots, bushes) ----
    pub hp: i32,
    pub max_hp: i32,
    /// Poison, slow...
    pub statuses: Vec<stats::Status>,
    /// A weapon that flies stops at it: its script has a hit().
    pub hittable: bool,
    /// White flash after being hit.
    pub flash: f32,
    /// Knockback velocity and time left.
    pub kb: (f32, f32, f32),
    /// Beaten / smashed: gone until the map is entered again.
    pub dead: bool,
    pub vel: (f32, f32),
    /// Can't be hit again for this long.
    pub cool: f32,
    /// Flies over walls and holes.
    pub flying: bool,
    /// Its last move was stopped by a wall.
    pub bumped: bool,
    /// Walking around at random (wander).
    pub roaming: bool,
    /// Seconds until touch_player() may run again.
    pub touch_t: f32,
    /// open_door() / close_door() has been used: keep updating it while it is hidden.
    pub door_set: bool,
    /// Pressing Z in front of it does something.
    pub usable: bool,
    /// Picture width (16, or 32 for big monsters).
    pub size: i32,
    /// The height level it stands on.
    pub level: i32,
    /// How it moves all the time, and how fast.
    pub style: Loop,
    pub pace: f32,
    /// Frozen: seconds left.
    pub frozen: f32,
}

impl Actor {
    pub fn new(obj: Object, proj: &Project) -> Actor {
        let sprite = proj.sprite_index(&obj.sprite);
        // an item on the ground moves the way the Items tab says
        let hp = if obj.behavior == "enemy" { combat::prm_num(&obj, "health", 2.0).round().max(1.0) as i32 } else { 0 };
        let item = (obj.behavior == "item" && obj.anim.is_still()).then(|| crate::items::find(proj, &combat::prm(&obj, "item"))).flatten();
        Actor {
            style: item.map(|i| i.anim).unwrap_or(obj.anim),
            pace: obj.pace.speed(),
            frozen: 0.0,
            x: obj.x,
            y: obj.y,
            prev: (obj.x, obj.y),
            fx: (obj.x * TS as i32) as f32,
            fy: (obj.y * TS as i32) as f32,
            from: (0.0, 0.0),
            move_t: 0.0,
            moving: false,
            facing: obj.facing,
            sprite,
            visible: !obj.hidden,
            solid: obj.solid,
            path: VecDeque::new(),
            path_wait: 0.0,
            speed: NPC_SPEED,
            anim: 0.0,
            frame: None,
            ai_timer: 1.0 + (obj.id % 7) as f32 * 0.37,
            home: (obj.x, obj.y),
            patrol_pos: 0,
            patrol_back: false,
            emote: None,
            hop: 0.0,
            walking: false,
            ghost: false,
            z: 0.0,
            shrink: 0.0,
            hp,
            max_hp: hp,
            statuses: vec![],
            hittable: false,
            flash: 0.0,
            kb: (0.0, 0.0, 0.0),
            dead: false,
            vel: (0.0, 0.0),
            cool: 0.0,
            flying: false,
            bumped: false,
            roaming: false,
            touch_t: 0.0,
            door_set: false,
            usable: false,
            size: sprite.and_then(|i| proj.sprites.get(i)).and_then(|s| s.frames.first()).map(body_width).unwrap_or(16),
            level: 0,
            obj,
        }
    }
    pub fn place(&mut self, x: i32, y: i32) {
        self.x = x;
        self.y = y;
        self.prev = (x, y);
        self.fx = (x * TS as i32) as f32;
        self.fy = (y * TS as i32) as f32;
        self.moving = false;
        self.move_t = 0.0;
    }
    fn start_step(&mut self, d: Dir) {
        let (dx, dy) = d.delta();
        self.prev = (self.x, self.y);
        self.from = (self.fx, self.fy);
        self.x += dx;
        self.y += dy;
        self.facing = d;
        self.moving = true;
        self.move_t = 0.0;
    }
    /// Advance a grid step. Returns true when a step finished this frame.
    fn update_step(&mut self, dt: f32) -> bool {
        if !self.moving {
            return false;
        }
        self.move_t += dt * self.speed;
        self.anim += dt;
        let tx = (self.x * TS as i32) as f32;
        let ty = (self.y * TS as i32) as f32;
        if self.move_t >= 1.0 {
            self.fx = tx;
            self.fy = ty;
            self.moving = false;
            self.prev = (self.x, self.y);
            return true;
        }
        self.fx = self.from.0 + (tx - self.from.0) * self.move_t;
        self.fy = self.from.1 + (ty - self.from.1) * self.move_t;
        false
    }
    pub fn busy(&self) -> bool {
        self.moving || !self.path.is_empty()
    }
}

pub struct Dialog {
    pub name: String,
    pub lines: Vec<String>,
    pub page: usize,
    pub shown: f32,
    pub choices: Vec<String>,
    pub choice: usize,
    pub blip: usize,
}

impl Dialog {
    fn page_lines(&self) -> &[String] {
        let end = (self.page + LINES_PER_PAGE).min(self.lines.len());
        &self.lines[self.page..end]
    }
    fn page_len(&self) -> usize {
        self.page_lines().iter().map(|l| l.chars().count()).sum()
    }
    fn last_page(&self) -> bool {
        self.page + LINES_PER_PAGE >= self.lines.len()
    }
}

pub struct Scroll {
    from: (f32, f32),
    to: (f32, f32),
    t: f32,
    pshift: (f32, f32),
}

pub struct Warp {
    pub map: usize,
    pub x: i32,
    pub y: i32,
    pub facing: Option<Dir>,
    pub phase: u8,
}

#[derive(Serialize, Deserialize, Default)]
pub struct SaveData {
    pub map: String,
    pub x: i32,
    pub y: i32,
    pub facing: Dir,
    pub inventory: Vec<ItemStack>,
    pub vars: HashMap<String, Var>,
    pub marks: Vec<String>,
    pub hp: i32,
    pub max_hp: i32,
    #[serde(default)]
    pub events: Vec<String>,
    #[serde(default)]
    pub worn: Vec<String>,
    #[serde(default)]
    pub handy: String,
}

pub struct World {
    pub proj: Rc<Project>,
    pub map: usize,
    pub gen: u32,
    pub actors: Vec<Actor>,
    pub player: Actor,
    pub inventory: Vec<ItemStack>,
    /// The gear the player has on (item names, one for each place).
    pub worn: Vec<String>,
    /// The item that V uses: the last one chosen in the item menu ("" = none).
    pub handy: String,
    /// Functions of items to run next: (item, "got" or "used").
    pub item_calls: Vec<(String, &'static str)>,
    /// The player walks at this speed for some seconds (speed() with a time).
    pub hurry: (f32, f32),
    /// The sky now: from the map, or changed with sky().
    pub weather: Weather,
    pub light: Light,
    pub vars: HashMap<String, Var>,
    pub marks: HashSet<String>,
    pub hp: i32,
    pub max_hp: i32,
    pub dialog: Option<Dialog>,
    pub last_choice: i64,
    pub fade: f32,
    pub fade_target: f32,
    pub fade_speed: f32,
    pub shake: f32,
    /// How the player slides on ice (dots per second), with smooth movement.
    pub slide: (f32, f32),
    pub cam: (f32, f32),
    pub room: (i32, i32),
    pub camera_mode: CameraMode,
    pub scroll: Option<Scroll>,
    pub warp: Option<Warp>,
    pub toasts: Vec<(String, f32)>,
    pub log: Vec<String>,
    pub sounds: Vec<String>,
    pub music_req: Option<String>,
    pub ended: Option<(String, f32)>,
    pub time: f64,
    pub wait_req: Wait,
    pub owner: Owner,
    /// Who was the owner before (a method of a thing runs as if it was in its script).
    pub owners: Vec<Owner>,
    pub vw: i32,
    pub vh: i32,
    pub menu: Option<usize>,
    pub title: Option<usize>,
    pub save_path: Option<std::path::PathBuf>,
    pub save_req: bool,
    pub bump_cd: f32,
    pub push: (Option<Dir>, f32),
    pub reset_req: Option<bool>,
    pub faint: f32,
    pub errors: Vec<String>,
    pub talk_name_default: bool,
    pub rng: u64,
    /// Events that have happened (saved with the game).
    pub events: HashSet<String>,
    /// Events fired this frame: (name, fired=true / undone=false).
    pub event_queue: Vec<(String, bool)>,
    pub cam_ctl: Option<CamCtl>,
    /// Movie bars (0 = none, 1 = fully shown).
    pub bars: f32,
    pub bars_target: f32,
    /// Big title text: (text, time shown, how long).
    pub card: Option<(String, f32, f32)>,
    pub in_scene: bool,
    /// Where to go back to after a scene on another map.
    pub scene_ret: Option<(usize, i32, i32, Dir)>,
    pub scene_pending: Option<ScenePending>,
    /// Open menus (the last one gets the buttons).
    pub screens: Vec<OpenScreen>,
    pub screen_serial: u32,
    /// The HUD screen drawn over the game.
    pub hud: Option<usize>,
    /// Text changed by scripts: screen -> element id -> text.
    pub ui_text: HashMap<usize, HashMap<u32, String>>,
    /// Buttons chosen this frame, for the script host to run: (screen, element).
    pub ui_press: Vec<(usize, u32)>,
    /// to_title() was called.
    pub title_req: bool,
    /// The player is in the air (ledge hop or jump).
    pub air: Option<Air>,
    /// Falling into a hole: time so far.
    pub fall: Option<f32>,
    /// Last solid ground the player stood on (to come back after a fall).
    pub safe: (i32, i32),
    /// The height level the player stands on.
    pub plevel: i32,
    /// Blinking after getting hurt (can't be hurt again meanwhile).
    pub hurt_t: f32,
    /// Arriving by falling from the map above.
    pub drop_in: bool,
    /// Sword, enemies, shots, drops.
    pub combat: combat::Combat,
    /// The direction key held while a button of the Player script runs: jump() goes there.
    pub held: Option<Dir>,
    /// Keyboard, gamepad or phone.
    pub hand: Hand,
}

/// A jump through the air from one place to another.
#[derive(Clone, Debug)]
pub struct Air {
    pub from: (f32, f32),
    pub to: (f32, f32),
    pub t: f32,
    pub dur: f32,
    pub peak: f32,
    /// Fall straight down from high up (arriving through a hole).
    pub drop: bool,
    /// The player keeps steering while in the air (smooth movement).
    pub carry: bool,
}

impl World {
    pub fn new(proj: Rc<Project>) -> World {
        let s = &proj.settings;
        let mut player_obj = Object { name: "player".into(), sprite: s.player_sprite.clone(), solid: true, ..Default::default() };
        player_obj.facing = s.start_facing;
        player_obj.walk = s.walk;
        let mut player = Actor::new(player_obj, &proj);
        player.speed = s.player_speed.clamp(1.0, 20.0);
        let vw = (s.screen_w * TS) as i32;
        let vh = (s.screen_h * TS) as i32;
        let mut inventory = vec![];
        let mut worn = vec![];
        for it in &s.start_items {
            if !it.name.trim().is_empty() && it.count > 0 {
                inventory.push(it.clone());
                if s.auto_wear {
                    gear::put_on(&proj, &mut worn, &it.name);
                }
            }
        }
        World {
            map: proj.map_index(&s.start_map).unwrap_or(0),
            gen: 0,
            actors: vec![],
            player,
            inventory,
            worn,
            handy: String::new(),
            item_calls: vec![],
            hurry: (0.0, 0.0),
            weather: Weather::Clear,
            light: Light::Day,
            vars: HashMap::new(),
            marks: HashSet::new(),
            hp: s.max_hp.max(1),
            max_hp: s.max_hp.max(1),
            dialog: None,
            last_choice: 0,
            fade: 0.0,
            fade_target: 0.0,
            fade_speed: 2.5,
            shake: 0.0,
            slide: (0.0, 0.0),
            cam: (0.0, 0.0),
            room: (0, 0),
            camera_mode: CameraMode::Screen,
            scroll: None,
            warp: None,
            toasts: vec![],
            log: vec![],
            sounds: vec![],
            music_req: None,
            ended: None,
            time: 0.0,
            wait_req: Wait::None,
            owner: Owner::default(),
            owners: vec![],
            vw,
            vh,
            menu: None,
            title: None,
            save_path: None,
            save_req: false,
            bump_cd: 0.0,
            push: (None, 0.0),
            reset_req: None,
            faint: 0.0,
            errors: vec![],
            talk_name_default: s.show_names,
            events: HashSet::new(),
            event_queue: vec![],
            cam_ctl: None,
            bars: 0.0,
            bars_target: 0.0,
            card: None,
            in_scene: false,
            scene_ret: None,
            scene_pending: None,
            screens: vec![],
            screen_serial: 0,
            hud: proj.screen_index(&s.hud_screen),
            ui_text: HashMap::new(),
            ui_press: vec![],
            title_req: false,
            air: None,
            fall: None,
            safe: (0, 0),
            plevel: 0,
            hurt_t: 0.0,
            drop_in: false,
            combat: combat::Combat::default(),
            held: None,
            hand: Hand::Keys,
            rng: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1) | 1,
            proj,
        }
    }

    pub fn cur_map(&self) -> &Map {
        &self.proj.maps[self.map]
    }

    pub fn log(&mut self, s: impl Into<String>) {
        let s = s.into();
        self.log.push(s);
        if self.log.len() > 200 {
            self.log.remove(0);
        }
    }
    pub fn error(&mut self, s: impl Into<String>) {
        let s = s.into();
        self.log(format!("ERROR: {s}"));
        self.errors.push(s);
        if self.errors.len() > 5 {
            self.errors.remove(0);
        }
    }
    pub fn toast(&mut self, s: impl Into<String>) {
        let s = self.name_buttons(&s.into());
        self.toasts.push((s, 2.5));
    }
    /// {Z}, {X}, {C}, {V}, {F} and {walk} in a text: the button the player has for it.
    pub fn name_buttons(&self, text: &str) -> String {
        if !text.contains('{') {
            return text.to_string();
        }
        let mut s = text.to_string();
        let touch = if self.hand == Hand::Touch { self.proj.touch_all() } else { vec![] };
        for (what, key, pad, own) in [("{Z}", "Z", "A", "a"), ("{X}", "X", "B", "b"), ("{C}", "C", "X", "c"), ("{V}", "V", "Y", "v"), ("{F}", "F", "R", "f"), ("{walk}", "Arrows", "Stick", "stick")] {
            if s.contains(what) {
                let name = match self.hand {
                    Hand::Keys => key.to_string(),
                    Hand::Pad => pad.to_string(),
                    Hand::Touch => touch.iter().find(|t| t.key == own).map(|t| if own == "stick" { "Stick".into() } else { t.label.clone() }).unwrap_or_else(|| key.into()),
                };
                s = s.replace(what, &name);
            }
        }
        s
    }
    pub fn sound(&mut self, s: &str) {
        self.sounds.push(s.to_string());
    }

    // ---- items ----
    pub fn count(&self, item: &str) -> i64 {
        self.inventory.iter().filter(|i| i.name.eq_ignore_ascii_case(item)).map(|i| i.count).sum()
    }
    pub fn give(&mut self, item: &str, n: i64) {
        if item.trim().is_empty() || n == 0 {
            return;
        }
        // Special items: a "Heart" heals, a "Heart Container" adds a heart.
        if n > 0 && item.trim().eq_ignore_ascii_case("heart") {
            let v = self.hp + 2 * n as i32;
            self.set_hp(v);
            self.show_got("Heart", n);
            return;
        }
        if n > 0 && item.trim().eq_ignore_ascii_case("heart container") {
            self.max_hp += 2 * n as i32;
            let m = self.most_hp();
            self.set_hp(m);
            self.show_got(item.trim(), n);
            return;
        }
        if let Some(i) = self.inventory.iter_mut().find(|i| i.name.eq_ignore_ascii_case(item)) {
            i.count += n;
        } else {
            self.inventory.push(ItemStack { name: item.to_string(), count: n });
        }
        self.inventory.retain(|i| i.count > 0);
        if n > 0 {
            self.show_got(item.trim(), n);
        }
        // Gear: gone is gone, and new gear goes on when that place is still free.
        if self.count(item) <= 0 {
            self.take_off(item);
        } else if n > 0 && self.proj.settings.auto_wear {
            let free = gear::find(&self.proj, item).is_some_and(|g| !self.worn.iter().any(|w| gear::find(&self.proj, w).is_some_and(|o| o.kind == g.kind)));
            if free {
                self.wear(item);
            }
        }
        if n > 0 && items::find(&self.proj, item).is_some_and(|i| i.has("got")) {
            self.item_calls.push((item.to_string(), "got"));
        }
        if self.handy.eq_ignore_ascii_case(item) && self.count(item) <= 0 {
            self.handy.clear();
        }
    }

    /// How fast the player walks now (tiles per second).
    pub fn walk_speed(&self) -> f32 {
        let s = if self.hurry.1 > 0.0 { self.hurry.0 } else { (self.own("speed") + self.bonus("speed")) as f32 };
        (s * self.player.haste()).clamp(1.0, 20.0)
    }
    // ---- gear ----
    pub fn wearing(&self, item: &str) -> bool {
        self.worn.iter().any(|w| w.eq_ignore_ascii_case(item.trim()))
    }
    /// Put on something the player has. false when it can't be worn.
    pub fn wear(&mut self, item: &str) -> bool {
        let proj = self.proj.clone();
        self.count(item.trim()) > 0 && gear::put_on(&proj, &mut self.worn, item)
    }
    pub fn take_off(&mut self, item: &str) {
        self.worn.retain(|w| !w.eq_ignore_ascii_case(item.trim()));
    }
    /// An item was chosen in an item menu: its interact() runs next. true = the menu stays open.
    pub fn choose_item(&mut self, item: &str) -> bool {
        self.item_calls.push((item.to_string(), "interact"));
        let Some(i) = items::find(&self.proj, item) else { return false };
        let (quiet, handy) = (i.quiet() && (i.kind.worn() || self.hp < self.most_hp()), i.handy());
        if handy {
            self.handy = item.to_string();
        }
        quiet
    }
    /// How many hits out of 100 the gear stops.
    pub fn armor(&self) -> i32 {
        (gear::total(&self.proj, &self.worn, false) + (self.own("defense") + self.bonus("defense")).round() as i32).clamp(0, 90)
    }
    /// What the weapon in the hand adds to a hit.
    pub fn weapon_power(&self) -> i32 {
        gear::total(&self.proj, &self.worn, true)
    }
    pub fn take(&mut self, item: &str, n: i64) -> bool {
        if self.count(item) < n {
            return false;
        }
        self.give(item, -n);
        true
    }

    // ---- dialog ----
    pub fn open_dialog(&mut self, text: &str, name: &str, choices: Vec<String>) {
        let w = self.vw - 4 - 12;
        let lines = gfx::wrap(&self.name_buttons(text), w);
        self.dialog = Some(Dialog { name: name.to_string(), lines, page: 0, shown: 0.0, choices, choice: 0, blip: 0 });
    }

    // ---- targets ----
    pub fn actor_by_name(&self, name: &str) -> Option<usize> {
        self.actors
            .iter()
            .position(|a| a.obj.name == name && a.visible)
            .or_else(|| self.actors.iter().position(|a| a.obj.name.eq_ignore_ascii_case(name)))
    }
    pub fn owner_actor(&self) -> Option<usize> {
        if self.owner.gen == self.gen {
            self.owner.actor
        } else {
            None
        }
    }
    /// How scripts hold on to object i of this map (names are not always unique).
    pub fn make_ref(&self, i: usize) -> String {
        format!("#{}:{i}", self.gen)
    }
    /// None: it was on another map, it is gone.
    pub fn by_ref(&self, r: &str) -> Option<Target> {
        if r == "player" {
            return Some(Target::Player);
        }
        let (gen, i) = r.strip_prefix('#')?.split_once(':')?;
        let i = i.parse::<usize>().ok()?;
        (gen.parse() == Ok(self.gen) && i < self.actors.len()).then_some(Target::Actor(i))
    }
    /// Resolve a "who" argument: nil = the script's object, "player" = the player.
    pub fn target(&mut self, who: Option<&str>) -> Option<Target> {
        match who {
            Some(r) if r.starts_with('#') => self.by_ref(r),
            None | Some("") | Some("self") | Some("me") if self.owner.key == "player" || self.owner.actor.is_none() && self.owner.key.starts_with("item:") => Some(Target::Player),
            None | Some("") | Some("self") | Some("me") => self.owner_actor().map(Target::Actor),
            Some(w) if w.eq_ignore_ascii_case("player") || w.eq_ignore_ascii_case("hero") => Some(Target::Player),
            Some(w) => {
                let r = self.actor_by_name(w).map(Target::Actor);
                if r.is_none() {
                    self.error(format!("No object named \"{w}\" on this map."));
                }
                r
            }
        }
    }
    pub fn actor(&self, t: Target) -> &Actor {
        match t {
            Target::Player => &self.player,
            Target::Actor(i) => &self.actors[i],
        }
    }
    pub fn actor_mut(&mut self, t: Target) -> &mut Actor {
        match t {
            Target::Player => &mut self.player,
            Target::Actor(i) => &mut self.actors[i],
        }
    }

    /// Height rules for one step (cliffs, stairs, ledges).
    pub fn hstep(&self, from: (i32, i32), d: Dir, can_hop: bool) -> HStep {
        height::step(self.cur_map(), from, d, can_hop)
    }
    /// Can a person (not the player) take this step? No cliffs, no holes.
    pub fn npc_step_ok(&self, from: (i32, i32), d: Dir) -> bool {
        let map = self.cur_map();
        if !map.has_heights() {
            return true;
        }
        let (dx, dy) = d.delta();
        self.hstep(from, d, false) == HStep::Walk && !map.is_hole(from.0 + dx, from.1 + dy)
    }
    /// Screen-by-screen camera: slide if the player is now in another screen.
    pub fn follow_room(&mut self) {
        if self.camera_mode != CameraMode::Screen || self.cam_ctl.is_some() || self.scroll.is_some() {
            return;
        }
        let r = self.room_of(self.player.fx + 8.0, self.player.fy + 11.0);
        let map = self.cur_map();
        let in_map = r.0 >= 0 && r.1 >= 0 && (r.0 * self.vw) < (map.w * TS) as i32 && (r.1 * self.vh) < (map.h * TS) as i32;
        if r != self.room && in_map {
            let to = self.cam_for_room(r);
            self.room = r;
            if to != self.cam {
                self.player.from = (self.player.fx, self.player.fy);
                self.player.move_t = 0.0;
                let from = self.cam;
                self.scroll = Some(Scroll { from, to, t: 0.0, pshift: (0.0, 0.0) });
            }
        }
    }
    /// Remember the level the player stands on (stairs keep the old one).
    pub fn update_plevel(&mut self) {
        let (x, y) = self.player_tile();
        let map = self.cur_map();
        if !map.is_stairs(x, y) {
            self.plevel = map.level(x, y);
        }
    }
    /// Lose some health (half hearts) and blink for a moment.
    pub fn hurt(&mut self, n: i32) {
        if n <= 0 {
            return;
        }
        let v = self.hp - n;
        self.sound("hurt");
        self.shake = 0.15;
        self.hurt_t = 1.0;
        self.number(Target::Player, n, false);
        self.set_hp(v);
    }
    /// Start a jump of the player from where it is to tile (x, y).
    pub fn jump_to(&mut self, x: i32, y: i32, dur: f32, peak: f32) {
        let from = (self.player.fx, self.player.fy);
        self.player.prev = (self.player.x, self.player.y);
        self.player.x = x;
        self.player.y = y;
        self.player.moving = false;
        self.player.path.clear();
        self.air = Some(Air { from, to: ((x * 16) as f32, (y * 16) as f32), t: 0.0, dur, peak, drop: false, carry: false });
        self.sound("jump");
    }
    /// The jump button: hop over a hole or gap in front, or jump in place.
    /// `dir`: the direction being walked (None = standing still).
    pub fn start_jump(&mut self, dir: Option<Dir>) {
        if self.air.is_some() || self.fall.is_some() {
            return;
        }
        if self.free_mode() && !self.player.moving && self.player.path.is_empty() {
            let p = (self.player.fx, self.player.fy);
            self.air = Some(Air { from: p, to: p, t: 0.0, dur: 0.5, peak: 10.0, drop: false, carry: true });
            self.sound("jump");
            return;
        }
        let (px, py) = (self.player.x, self.player.y);
        if let Some(d) = dir {
            let map = self.cur_map();
            let (dx, dy) = d.delta();
            let (t1, t2) = ((px + dx, py + dy), (px + dx * 2, py + dy * 2));
            let gap = map.is_hole(t1.0, t1.1) || (map.inside(t1.0, t1.1) && map.level(t1.0, t1.1) < self.plevel && map.face(t1.0, t1.1).is_none());
            let land_ok = |w: &World, t: (i32, i32)| {
                let m = w.cur_map();
                m.inside(t.0, t.1) && m.face(t.0, t.1).is_none() && (m.level(t.0, t.1) == w.plevel || m.is_stairs(t.0, t.1)) && !w.blocked(t.0, t.1, Some(Target::Player))
            };
            if gap && !self.proj.cell_solid(map, t1.0, t1.1) && land_ok(self, t2) {
                self.player.facing = d;
                self.jump_to(t2.0, t2.1, 0.45, 10.0);
                return;
            }
            if self.hstep((px, py), d, false) == HStep::Walk && !self.blocked(t1.0, t1.1, Some(Target::Player)) {
                self.player.facing = d;
                self.jump_to(t1.0, t1.1, 0.38, 9.0);
                return;
            }
        }
        self.jump_to(px, py, 0.34, 9.0);
    }

    pub fn free_mode(&self) -> bool {
        self.proj.settings.movement == MoveStyle::Free
    }

    /// The player stands on slippery ground, and nothing holds on to it.
    pub fn on_ice(&self) -> bool {
        let (x, y) = self.player_tile();
        self.ground_is(x, y, |t| t.slippery) && self.bonus("grip") <= 0.0
    }

    /// The tile the player stands on.
    pub fn player_tile(&self) -> (i32, i32) {
        if self.free_mode() && !self.player.moving {
            (((self.player.fx + 8.0) / TS as f32).floor() as i32, ((self.player.fy + 11.0) / TS as f32).floor() as i32)
        } else {
            (self.player.x, self.player.y)
        }
    }

    /// Can something walk into this tile?
    pub fn blocked(&self, x: i32, y: i32, mover: Option<Target>) -> bool {
        let map = self.cur_map();
        if self.proj.cell_solid(map, x, y) {
            return true;
        }
        for (i, a) in self.actors.iter().enumerate() {
            if mover == Some(Target::Actor(i)) || !a.visible || !a.solid {
                continue;
            }
            if (a.x == x && a.y == y) || (a.moving && a.prev == (x, y)) {
                return true;
            }
        }
        if mover != Some(Target::Player) && self.player.visible {
            if self.free_mode() && !self.player.moving {
                let (x0, y0, x1, y1) = player_box(self.player.fx, self.player.fy);
                let (cx0, cy0) = ((x * TS as i32) as f32, (y * TS as i32) as f32);
                if x0 < cx0 + 16.0 && x1 > cx0 && y0 < cy0 + 16.0 && y1 > cy0 {
                    return true;
                }
            } else if (self.player.x == x && self.player.y == y) || (self.player.moving && self.player.prev == (x, y)) {
                return true;
            }
        }
        false
    }

    /// free_collides() for a spot the player isn't standing on yet.
    fn free_collides_at(&self, fx: f32, fy: f32, tile: (i32, i32)) -> bool {
        let map = self.cur_map();
        let (x0, y0, x1, y1) = player_box(fx, fy);
        let on_stairs = map.is_stairs(tile.0, tile.1);
        for ty in (y0 / 16.0).floor() as i32..=((y1 - 0.01) / 16.0).floor() as i32 {
            for tx in (x0 / 16.0).floor() as i32..=((x1 - 0.01) / 16.0).floor() as i32 {
                if self.proj.cell_solid(map, tx, ty) || height::blocks_free(map, tx, ty, self.plevel, on_stairs) {
                    return true;
                }
            }
        }
        false
    }

    fn free_collides(&self, fx: f32, fy: f32) -> bool {
        let (x0, y0, x1, y1) = player_box(fx, fy);
        let tx0 = (x0 / 16.0).floor() as i32;
        let tx1 = ((x1 - 0.01) / 16.0).floor() as i32;
        let ty0 = (y0 / 16.0).floor() as i32;
        let ty1 = ((y1 - 0.01) / 16.0).floor() as i32;
        let map = self.cur_map();
        let (cx, cy) = (((fx + 8.0) / 16.0).floor() as i32, ((fy + 11.0) / 16.0).floor() as i32);
        let (here_x, here_y) = self.player_tile();
        let on_stairs = map.is_stairs(here_x, here_y) || map.is_stairs(cx, cy);
        for ty in ty0..=ty1 {
            for tx in tx0..=tx1 {
                if self.proj.cell_solid(map, tx, ty) || height::blocks_free(map, tx, ty, self.plevel, on_stairs) {
                    return true;
                }
            }
        }
        for a in &self.actors {
            if !a.visible || !a.solid {
                continue;
            }
            let (ax0, ay0, ax1, ay1) = (a.fx + 1.0, a.fy + 2.0, a.fx + 15.0, a.fy + 15.0);
            if x0 < ax1 && x1 > ax0 && y0 < ay1 && y1 > ay0 {
                return true;
            }
        }
        false
    }

    pub fn visible_actor_at(&self, x: i32, y: i32) -> Option<usize> {
        self.actors.iter().rposition(|a| a.visible && a.x == x && a.y == y)
    }

    /// Breadth-first search for walk_to().
    pub fn find_path(&self, from: (i32, i32), to: (i32, i32), mover: Target) -> Option<Vec<Dir>> {
        if from == to {
            return Some(vec![]);
        }
        let map = self.cur_map();
        let (w, h) = (map.w as i32, map.h as i32);
        let mut prev: HashMap<(i32, i32), ((i32, i32), Dir)> = HashMap::new();
        let mut q = VecDeque::new();
        q.push_back(from);
        let mut visited = HashSet::new();
        visited.insert(from);
        while let Some(c) = q.pop_front() {
            if visited.len() > 6000 {
                break;
            }
            for d in Dir::ALL {
                let (dx, dy) = d.delta();
                let n = (c.0 + dx, c.1 + dy);
                if n.0 < 0 || n.1 < 0 || n.0 >= w || n.1 >= h || visited.contains(&n) {
                    continue;
                }
                if n != to && self.blocked(n.0, n.1, Some(mover)) {
                    continue;
                }
                if map.has_heights() && (height::step(map, c, d, false) != HStep::Walk || map.is_hole(n.0, n.1)) {
                    continue;
                }
                visited.insert(n);
                prev.insert(n, (c, d));
                if n == to {
                    let mut path = vec![];
                    let mut cur = to;
                    while cur != from {
                        let (p, d) = prev[&cur];
                        path.push(d);
                        cur = p;
                    }
                    path.reverse();
                    return Some(path);
                }
                q.push_back(n);
            }
        }
        None
    }

    fn room_of(&self, px: f32, py: f32) -> (i32, i32) {
        ((px / self.vw as f32).floor() as i32, (py / self.vh as f32).floor() as i32)
    }
    fn cam_for_room(&self, r: (i32, i32)) -> (f32, f32) {
        let map = self.cur_map();
        let mw = (map.w * TS) as f32;
        let mh = (map.h * TS) as f32;
        let clamp = |v: f32, size: f32, view: f32| if size <= view { (size - view) / 2.0 } else { v.clamp(0.0, size - view) };
        (clamp((r.0 * self.vw) as f32, mw, self.vw as f32), clamp((r.1 * self.vh) as f32, mh, self.vh as f32))
    }
    fn follow_cam(&self) -> (f32, f32) {
        let map = self.cur_map();
        let mw = (map.w * TS) as f32;
        let mh = (map.h * TS) as f32;
        let (vw, vh) = (self.vw as f32, self.vh as f32);
        let tx = self.player.fx + 8.0 - vw / 2.0;
        let ty = self.player.fy + 8.0 - vh / 2.0;
        let cx = if mw <= vw { (mw - vw) / 2.0 } else { tx.clamp(0.0, mw - vw) };
        let cy = if mh <= vh { (mh - vh) / 2.0 } else { ty.clamp(0.0, mh - vh) };
        (cx, cy)
    }
    pub fn snap_camera(&mut self) {
        self.room = self.room_of(self.player.fx + 8.0, self.player.fy + 8.0);
        self.cam = match self.camera_mode {
            CameraMode::Screen => self.cam_for_room(self.room),
            CameraMode::Follow => self.follow_cam(),
        };
    }

    /// Keep a camera position inside the map (or centered when the map is small).
    pub fn clamp_cam(&self, x: f32, y: f32) -> (f32, f32) {
        let map = self.cur_map();
        let mw = (map.w * TS) as f32;
        let mh = (map.h * TS) as f32;
        let (vw, vh) = (self.vw as f32, self.vh as f32);
        let cx = if mw <= vw { (mw - vw) / 2.0 } else { x.clamp(0.0, mw - vw) };
        let cy = if mh <= vh { (mh - vh) / 2.0 } else { y.clamp(0.0, mh - vh) };
        (cx, cy)
    }
    /// Camera position that centers the view on (x, y) in tiles.
    pub fn cam_centered(&self, x: f32, y: f32) -> (f32, f32) {
        self.clamp_cam(x * TS as f32 - self.vw as f32 / 2.0, y * TS as f32 - self.vh as f32 / 2.0)
    }
    /// Where the camera would be without camera control.
    pub fn normal_cam(&mut self) -> (f32, f32) {
        self.room = self.room_of(self.player.fx + 8.0, self.player.fy + 8.0);
        match self.camera_mode {
            CameraMode::Screen => self.cam_for_room(self.room),
            CameraMode::Follow => self.follow_cam(),
        }
    }
    /// Slide the camera back to normal and give control back.
    pub fn release_camera(&mut self, secs: f32) {
        if self.cam_ctl.is_none() {
            return;
        }
        let to = self.normal_cam();
        if secs <= 0.0 || to == self.cam {
            self.cam_ctl = None;
            self.cam = to;
        } else {
            self.cam_ctl = Some(CamCtl::Pan { from: self.cam, to, t: 0.0, dur: secs, release: true });
        }
    }

    /// A scene starts on this map: hide / place the player, put the camera.
    pub fn apply_scene_setup(&mut self, p: &ScenePending) {
        if let Some((x, y, d)) = p.place {
            let m = self.cur_map();
            let (x, y) = (x.clamp(0, m.w as i32 - 1), y.clamp(0, m.h as i32 - 1));
            self.player.place(x, y);
            self.player.path.clear();
            self.player.facing = d;
        }
        self.player.visible = !p.hide;
        let c = self.cam_centered(p.cam.0, p.cam.1);
        self.cam = c;
        self.cam_ctl = Some(CamCtl::Hold(c));
    }

    // ---- events ----
    pub fn fire_event(&mut self, name: &str) {
        let n = name.trim();
        if n.is_empty() {
            return;
        }
        self.events.insert(n.to_string());
        self.event_queue.push((n.to_string(), true));
        self.log(format!("Event: {n}"));
    }
    pub fn unfire_event(&mut self, name: &str) {
        let n = name.trim();
        if self.events.remove(n) {
            self.event_queue.push((n.to_string(), false));
        }
    }
    /// Objects that wait for events: should this one be visible right now?
    pub fn event_visible(&self, o: &Object) -> bool {
        let mut v = !o.hidden;
        if !o.show_when.trim().is_empty() {
            v = self.events.contains(o.show_when.trim());
        }
        if !o.hide_when.trim().is_empty() && self.events.contains(o.hide_when.trim()) {
            v = false;
        }
        v
    }

    // ---- screens ----
    pub fn open_screen(&mut self, idx: usize) -> u32 {
        let Some(sc) = self.proj.screens.get(idx) else { return 0 };
        if sc.kind == ScreenKind::Hud {
            self.hud = Some(idx);
            return 0;
        }
        self.screen_serial += 1;
        let sid = self.screen_serial;
        self.screens.push(OpenScreen { idx, sel: None, sid });
        sid
    }
    pub fn ui_ctx(&self, screen: Option<usize>) -> UiCtx<'_> {
        UiCtx {
            proj: &self.proj,
            hp: self.hp,
            max_hp: self.most_hp(),
            stats: self.stats(),
            inventory: &self.inventory,
            worn: &self.worn,
            vars: &self.vars,
            events: &self.events,
            map: self.proj.maps.get(self.map).map(|m| m.name.as_str()).unwrap_or(""),
            time: self.time,
            overrides: screen.and_then(|i| self.ui_text.get(&i)),
        }
    }

    pub fn set_hp(&mut self, v: i32) {
        self.hp = v.clamp(0, self.most_hp());
        if self.hp == 0 && self.faint <= 0.0 {
            self.faint = 1.6;
        }
    }

    pub fn save_data(&self) -> SaveData {
        let (x, y) = self.player_tile();
        SaveData {
            map: self.cur_map().name.clone(),
            x,
            y,
            facing: self.player.facing,
            inventory: self.inventory.clone(),
            vars: self.vars.clone(),
            marks: self.marks.iter().cloned().collect(),
            hp: self.hp,
            max_hp: self.max_hp,
            events: self.events.iter().cloned().collect(),
            worn: self.worn.clone(),
            handy: self.handy.clone(),
        }
    }
    pub fn write_save(&mut self) {
        if let Some(p) = &self.save_path {
            let data = serde_json::to_string_pretty(&self.save_data()).unwrap_or_default();
            match std::fs::write(p, data) {
                Ok(_) => {
                    SAVES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    self.toast("Game saved!")
                }
                Err(e) => self.toast(format!("Could not save: {e}")),
            }
        } else {
            self.toast("(Saving works in exported games)");
        }
    }
}

fn player_box(fx: f32, fy: f32) -> (f32, f32, f32, f32) {
    (fx + 3.0, fy + 7.0, fx + 13.0, fy + 15.0)
}

// ---------------------------------------------------------------------------
// Game
// ---------------------------------------------------------------------------

/// How often the game was saved: the website keeps the save file in the browser after that.
pub static SAVES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub struct Game {
    pub world: Rc<RefCell<World>>,
    pub host: ScriptHost,
    pub fb: Frame,
    prev: Input,
    /// C, V and F last frame.
    prev_keys: [bool; 3],
    save_path: Option<std::path::PathBuf>,
    test_start: Option<(usize, i32, i32)>,
    cliff_cache: HashMap<height::Look, Img>,
    blend_cache: HashMap<(usize, usize, u8), Img>,
    /// What shines in each tile: (x, y, radius).
    lamps: Vec<Vec<(i32, i32, i32)>>,
}

impl Game {
    /// Start a game. `test_start` skips the title and starts on a map position.
    pub fn new(proj: Rc<Project>, save_path: Option<std::path::PathBuf>, test_start: Option<(usize, i32, i32)>) -> Game {
        let world = Rc::new(RefCell::new(World::new(proj.clone())));
        let host = ScriptHost::new(world.clone());
        let fb = Frame::new(world.borrow().vw as usize, world.borrow().vh as usize);
        let mut g = Game { world, host, fb, prev: Input::default(), prev_keys: [false; 3], save_path, test_start, cliff_cache: HashMap::new(), blend_cache: HashMap::new(), lamps: proj.tiles.iter().map(|t| crate::pack::lamps(&t.name)).collect() };
        g.world.borrow_mut().save_path = g.save_path.clone();
        if proj.maps.is_empty() {
            g.world.borrow_mut().error("This game has no maps yet. Make one in the Map tab!");
            return g;
        }
        if proj.settings.title_screen && test_start.is_none() {
            g.world.borrow_mut().title = Some(1); // "Continue", if there is a saved game
            g.show_title_place();
        } else {
            g.begin(false);
        }
        g
    }

    fn start_pos(&self) -> (usize, i32, i32) {
        if let Some(t) = self.test_start {
            return t;
        }
        let w = self.world.borrow();
        let s = &w.proj.settings;
        (w.proj.map_index(&s.start_map).unwrap_or(0), s.start_x, s.start_y)
    }

    fn has_save(&self) -> bool {
        self.save_path.as_ref().map(|p| p.exists()).unwrap_or(false)
    }

    /// Reset everything and start playing (new game or continue).
    fn begin(&mut self, load_save: bool) {
        let proj = self.world.borrow().proj.clone();
        let new_world = World::new(proj.clone());
        *self.world.borrow_mut() = new_world;
        self.world.borrow_mut().save_path = self.save_path.clone();
        self.host = ScriptHost::new(self.world.clone());
        if load_save {
            if let Some(Ok(text)) = self.save_path.as_ref().map(std::fs::read_to_string) {
                if let Ok(sd) = serde_json::from_str::<SaveData>(&text) {
                    {
                        let mut w = self.world.borrow_mut();
                        w.inventory = sd.inventory;
                        w.worn = sd.worn;
                        w.handy = sd.handy;
                        w.vars = sd.vars;
                        w.marks = sd.marks.into_iter().collect();
                        w.events = sd.events.into_iter().collect();
                        w.max_hp = sd.max_hp.max(1);
                        w.hp = sd.hp.clamp(1, w.most_hp());
                    }
                    let m = proj.map_index(&sd.map).unwrap_or(0);
                    self.load_map(m, sd.x, sd.y, Some(sd.facing));
                    self.world.borrow_mut().fade = 1.0;
                    return;
                }
            }
        }
        let (m, x, y) = self.start_pos();
        let facing = proj.settings.start_facing;
        self.load_map(m, x, y, Some(facing));
        self.world.borrow_mut().fade = 1.0;
        let intro = proj.settings.intro_scene.clone();
        if !load_save && self.test_start.is_none() && proj.scene_index(&intro).is_some() {
            // The opening scene first, then the game script's start_game().
            self.host.play_intro(&intro);
        } else {
            self.host.start_game();
        }
    }

    /// Back to the title screen (or restart when the game has none).
    fn to_title(&mut self) {
        let proj = self.world.borrow().proj.clone();
        if !proj.settings.title_screen {
            self.begin(false);
            return;
        }
        *self.world.borrow_mut() = World::new(proj.clone());
        self.world.borrow_mut().save_path = self.save_path.clone();
        self.host = ScriptHost::new(self.world.clone());
        self.world.borrow_mut().title = Some(1); // "Continue", if there is a saved game
        self.show_title_place();
    }
    /// What you see behind the title: the place from the Game settings, or where the game starts.
    fn show_title_place(&mut self) {
        let (m, x, y) = self.world.borrow().proj.title_place().unwrap_or_else(|| self.start_pos());
        self.load_map(m, x, y, None);
        let mut w = self.world.borrow_mut();
        w.music_req = Some(w.proj.settings.title_music.clone()).filter(|m| !m.is_empty());
        if w.proj.title_place().is_some() {
            w.cam = w.cam_centered(x as f32, y as f32);
        }
    }

    /// Run a script right away as a cutscene (the editor's Test buttons).
    pub fn run_test_script(&mut self, code: &str) {
        self.host.run_code(code, "Test");
    }

    pub fn load_map(&mut self, map: usize, x: i32, y: i32, facing: Option<Dir>) {
        {
            let mut w = self.world.borrow_mut();
            let proj = w.proj.clone();
            let map = map.min(proj.maps.len().saturating_sub(1));
            w.map = map;
            w.gen += 1;
            let m = &proj.maps[map];
            w.actors = m.objects.iter().map(|o| Actor::new(o.clone(), &proj)).collect();
            for i in 0..w.actors.len() {
                let v = w.event_visible(&w.actors[i].obj);
                w.actors[i].visible = v;
                let (ax, ay) = (w.actors[i].x, w.actors[i].y);
                w.actors[i].level = m.level(ax, ay);
                if w.marks.contains(&combat::defeat_mark(&m.name, w.actors[i].obj.id)) {
                    w.actors[i].visible = false;
                    w.actors[i].dead = true;
                }
            }
            w.combat = combat::Combat::default();
            let x = x.clamp(0, m.w as i32 - 1);
            let y = y.clamp(0, m.h as i32 - 1);
            w.player.place(x, y);
            w.player.path.clear();
            if let Some(f) = facing {
                w.player.facing = f;
            }
            w.camera_mode = m.camera;
            w.weather = m.weather;
            w.light = m.light;
            w.scroll = None;
            w.cam_ctl = None;
            w.player.ghost = false;
            w.air = None;
            w.fall = None;
            w.player.z = 0.0;
            w.player.shrink = 0.0;
            if std::mem::take(&mut w.drop_in) {
                // Fell from the map above: land on free ground near the same spot.
                // A smaller map below (a cave under one screen): the same spot on its screen.
                let (x, y) = if m.inside(x, y) {
                    (x, y)
                } else {
                    let (sw, sh) = (proj.settings.screen_w.max(1) as i32, proj.settings.screen_h.max(1) as i32);
                    (x.rem_euclid(sw).min(m.w as i32 - 1), y.rem_euclid(sh).min(m.h as i32 - 1))
                };
                let (mut bx, mut by) = (x, y);
                'find: for r in 0..8 {
                    for dy in -r..=r {
                        for dx in -r..=r {
                            let (tx, ty) = (x + dx, y + dy);
                            if m.inside(tx, ty) && !proj.cell_solid(m, tx, ty) && !m.is_hole(tx, ty) && m.face(tx, ty).is_none() && !w.blocked(tx, ty, Some(Target::Player)) {
                                bx = tx;
                                by = ty;
                                break 'find;
                            }
                        }
                    }
                }
                w.player.place(bx, by);
                let p = (w.player.fx, w.player.fy);
                w.air = Some(Air { from: p, to: p, t: 0.0, dur: 0.55, peak: 60.0, drop: true, carry: false });
            }
            w.update_plevel();
            w.safe = w.player_tile();
            w.snap_camera();
            w.music_req = Some(m.music.clone());
            if let Some(p) = w.scene_pending.take() {
                w.apply_scene_setup(&p);
            }
        }
        self.host.setup_map();
    }

    pub fn update(&mut self, dt: f32, input: Input) {
        let dt = dt.min(0.05);
        let pressed = |now: bool, before: bool| now && !before;
        let a_pressed = pressed(input.a, self.prev.a);
        let b_pressed = pressed(input.b, self.prev.b) || pressed(input.start, self.prev.start);
        let up_p = pressed(input.up, self.prev.up);
        let down_p = pressed(input.down, self.prev.down);
        let left_p = pressed(input.left, self.prev.left);
        let right_p = pressed(input.right, self.prev.right);
        let click_p = pressed(input.click, self.prev.click);
        let mouse_moved = input.mouse != self.prev.mouse;
        self.prev = input;
        self.world.borrow_mut().hand = input.hand;

        if std::mem::take(&mut self.world.borrow_mut().title_req) {
            self.to_title();
            return;
        }

        // ---- Title screen ----
        let title = self.world.borrow().title;
        if let Some(sel) = title {
            let has_save = self.has_save();
            let n = if has_save { 2 } else { 1 };
            let mut w = self.world.borrow_mut();
            w.time += dt as f64;
            let mut sel = sel.min(n - 1);
            if up_p || down_p {
                sel = (sel + 1) % n;
                w.sound("blip");
            }
            // tapped or clicked on one of them
            if let Some((_, y)) = input.mouse.filter(|_| click_p) {
                let row = (y - (w.vh / 2 + 12)).div_euclid(12);
                if (0..n as i32).contains(&row) {
                    sel = row as usize;
                }
            }
            w.title = Some(sel);
            if a_pressed || click_p {
                w.sound("select");
                drop(w);
                self.begin(sel == 1);
                return;
            }
            return;
        }

        // ---- Ending ----
        let ended = self.world.borrow().ended.is_some();
        if ended {
            let mut w = self.world.borrow_mut();
            w.time += dt as f64; // the sky goes on
            if let Some((_, t)) = &mut w.ended {
                *t += dt;
                if (a_pressed || click_p) && *t > 1.5 {
                    drop(w);
                    let has_title = self.world.borrow().proj.settings.title_screen;
                    if has_title {
                        let mut w = self.world.borrow_mut();
                        w.ended = None;
                        w.title = Some(1); // "Continue", if there is a saved game
                        w.fade = 0.0;
                        w.fade_target = 0.0;
                    } else {
                        self.begin(false);
                    }
                }
            }
            return;
        }

        // ---- Timers & effects ----
        {
            let mut w = self.world.borrow_mut();
            w.time += dt as f64;
            if (w.fade - w.fade_target).abs() > 0.0001 {
                let step = dt * w.fade_speed;
                if w.fade < w.fade_target {
                    w.fade = (w.fade + step).min(w.fade_target);
                } else {
                    w.fade = (w.fade - step).max(w.fade_target);
                }
            }
            w.shake = (w.shake - dt).max(0.0);
            w.bump_cd = (w.bump_cd - dt).max(0.0);
            let bt = w.bars_target;
            if w.bars < bt {
                w.bars = (w.bars + dt * 3.0).min(bt);
            } else if w.bars > bt {
                w.bars = (w.bars - dt * 3.0).max(bt);
            }
            let mut card_done = false;
            if let Some((_, t, d)) = &mut w.card {
                *t += dt;
                card_done = *t >= *d;
            }
            if card_done {
                w.card = None;
            }
            for t in w.toasts.iter_mut() {
                t.1 -= dt;
            }
            w.toasts.retain(|t| t.1 > 0.0);
            let wm = &mut *w;
            for a in wm.actors.iter_mut().chain(std::iter::once(&mut wm.player)) {
                if let Some((_, t)) = &mut a.emote {
                    *t -= dt;
                }
                if a.emote.as_ref().map(|e| e.1 <= 0.0).unwrap_or(false) {
                    a.emote = None;
                }
                a.hop = (a.hop - dt).max(0.0);
            }
        }

        // ---- Fainting (HP reached 0) ----
        let faint = self.world.borrow().faint;
        if faint > 0.0 {
            let mut w = self.world.borrow_mut();
            w.faint -= dt;
            w.fade_target = 1.0;
            w.fade_speed = 1.5;
            if w.faint <= 0.0 {
                w.faint = 0.0;
                let max = w.most_hp();
                w.hp = max;
                w.player.statuses.clear();
                let proj = w.proj.clone();
                let m = proj.map_index(&proj.settings.start_map).unwrap_or(0);
                w.warp = Some(Warp { map: m, x: proj.settings.start_x, y: proj.settings.start_y, facing: Some(Dir::Down), phase: 1 });
                w.toast("You fainted... but you're OK now.");
            }
            return;
        }

        // ---- Warping between maps ----
        let warp = self.world.borrow_mut().warp.take();
        if let Some(mut wp) = warp {
            let (fade, fade_target) = {
                let w = self.world.borrow();
                (w.fade, w.fade_target)
            };
            if wp.phase == 0 {
                let mut w = self.world.borrow_mut();
                w.fade_target = 1.0;
                w.fade_speed = 4.0;
                if fade >= 0.999 {
                    wp.phase = 1;
                }
                w.warp = Some(wp);
            } else if wp.phase == 1 {
                self.host.leave_map();
                self.load_map(wp.map, wp.x, wp.y, wp.facing);
                let mut w = self.world.borrow_mut();
                w.fade = 1.0;
                w.fade_target = 0.0;
                w.fade_speed = 4.0;
                wp.phase = 2;
                w.warp = Some(wp);
            } else if fade > 0.001 || fade_target > 0.0 {
                self.world.borrow_mut().warp = Some(wp);
            }
            // warp finished: leave it as None
            self.host.tick(dt);
            self.flush_requests();
            return;
        }

        // ---- Screen slide transition ----
        let scrolling = self.world.borrow().scroll.is_some();
        if scrolling {
            let mut w = self.world.borrow_mut();
            let free = w.free_mode();
            let speed_t = dt / SCROLL_TIME;
            let mut done = false;
            if let Some(s) = &mut w.scroll {
                s.t = (s.t + speed_t).min(1.0);
                done = s.t >= 1.0;
            }
            let (from, to, t, pshift) = {
                let s = w.scroll.as_ref().unwrap();
                (s.from, s.to, s.t, s.pshift)
            };
            w.cam = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            if free {
                w.player.fx += pshift.0 * speed_t;
                w.player.fy += pshift.1 * speed_t;
                w.player.anim += dt;
            } else {
                let p = &mut w.player;
                p.move_t = t;
                p.anim += dt;
                let tx = (p.x * TS as i32) as f32;
                let ty = (p.y * TS as i32) as f32;
                p.fx = p.from.0 + (tx - p.from.0) * t;
                p.fy = p.from.1 + (ty - p.from.1) * t;
            }
            if done {
                w.scroll = None;
                if !free {
                    let p = &mut w.player;
                    p.moving = false;
                    p.fx = (p.x * TS as i32) as f32;
                    p.fy = (p.y * TS as i32) as f32;
                    p.prev = (p.x, p.y);
                }
                drop(w);
                self.after_player_step();
            }
            return;
        }

        // ---- Dialog ----
        let mut dialog_open = false;
        {
            let mut w = self.world.borrow_mut();
            let speed = w.proj.settings.text_speed.max(5.0);
            let mut close = false;
            let mut snd: Option<&str> = None;
            let mut choice_made = None;
            let (vw, vh) = (w.vw, w.vh);
            let a_pressed = a_pressed || click_p;
            if let Some(d) = &mut w.dialog {
                dialog_open = true;
                if !d.choices.is_empty() && d.last_page() {
                    if let Some((mx, my)) = input.mouse {
                        let (cx, cy, cw, ch) = choice_rect(vw, vh, &d.choices);
                        if (mouse_moved || click_p) && mx >= cx && mx < cx + cw && my >= cy + 3 && my < cy + ch - 3 {
                            let i = ((my - cy - 3) / 10).clamp(0, d.choices.len() as i32 - 1) as usize;
                            if i != d.choice {
                                d.choice = i;
                                snd = Some("blip");
                            }
                        }
                    }
                }
                let len = d.page_len() as f32;
                if d.shown < len {
                    d.shown = (d.shown + dt * speed).min(len);
                    let c = d.shown as usize;
                    if c / 3 != d.blip {
                        d.blip = c / 3;
                        snd = Some("talk");
                    }
                    if a_pressed {
                        d.shown = len;
                    }
                } else if !d.choices.is_empty() && d.last_page() {
                    if up_p && d.choice > 0 {
                        d.choice -= 1;
                        snd = Some("blip");
                    }
                    if down_p && d.choice + 1 < d.choices.len() {
                        d.choice += 1;
                        snd = Some("blip");
                    }
                    if a_pressed {
                        choice_made = Some(d.choice as i64 + 1);
                        close = true;
                        snd = Some("select");
                    }
                } else if a_pressed {
                    if d.last_page() {
                        close = true;
                    } else {
                        d.page += LINES_PER_PAGE;
                        d.shown = 0.0;
                    }
                    snd = Some("blip");
                }
            }
            if let Some(s) = snd {
                w.sound(s);
            }
            if let Some(c) = choice_made {
                w.last_choice = c;
            }
            if close {
                w.dialog = None;
            }
        }

        // ---- Menu ----
        let menu = self.world.borrow().menu;
        if let Some(sel) = menu {
            let mut w = self.world.borrow_mut();
            let mut sel = sel;
            // 0 = Save, 1 = Close, 2 and up = gear to put on or take off
            let order = menu_order(&w);
            let at = order.iter().position(|s| *s == sel).unwrap_or(0);
            if up_p || left_p {
                sel = order[(at + order.len() - 1) % order.len()];
                w.sound("blip");
            } else if down_p || right_p {
                sel = order[(at + 1) % order.len()];
                w.sound("blip");
            }
            w.menu = Some(sel);
            if b_pressed {
                w.menu = None;
                w.sound("blip");
            } else if a_pressed {
                if sel >= 2 {
                    let item = w.inventory[sel - 2].name.clone();
                    if !w.choose_item(&item) {
                        w.menu = None;
                    }
                    drop(w);
                    self.run_items();
                    // the last one may be eaten now
                    let mut w = self.world.borrow_mut();
                    let n = w.inventory.len();
                    w.menu = w.menu.map(|s| if s >= 2 && s - 2 >= n { if n > 0 { n + 1 } else { 0 } } else { s });
                    return;
                }
                if sel == 0 {
                    w.write_save();
                    w.sound("select");
                }
                w.menu = None;
            }
            return;
        }

        // ---- Screens (menus made in the Screens tab) ----
        let top = self.world.borrow().screens.last().map(|s| (s.idx, s.sel, s.sid));
        if let Some((idx, sel, sid)) = top {
            if !dialog_open {
                let mut press: Option<u32> = None;
                let mut close = false;
                {
                    let mut w = self.world.borrow_mut();
                    let proj = w.proj.clone();
                    match proj.screens.get(idx) {
                        Some(sc) => {
                            let new_sel = {
                                let cx = w.ui_ctx(Some(idx));
                                let mut s = sel.filter(|id| screens::buttons(sc, &cx, sel).iter().any(|e| e.id == *id)).or_else(|| screens::first_button(sc, &cx));
                                if up_p {
                                    s = screens::nav(sc, &cx, s, 0, -1);
                                } else if down_p {
                                    s = screens::nav(sc, &cx, s, 0, 1);
                                } else if left_p {
                                    s = screens::nav(sc, &cx, s, -1, 0);
                                } else if right_p {
                                    s = screens::nav(sc, &cx, s, 1, 0);
                                }
                                let mut over = None;
                                if let Some((mx, my)) = input.mouse {
                                    over = screens::button_at(sc, &cx, s, mx, my);
                                    if (mouse_moved || click_p) && over.is_some() {
                                        s = over;
                                    }
                                }
                                if a_pressed || (click_p && over.is_some() && over == s) {
                                    press = s;
                                }
                                s
                            };
                            if new_sel != sel && sel.is_some() {
                                w.sound("blip");
                            }
                            if let Some(t) = w.screens.iter_mut().find(|s| s.sid == sid) {
                                t.sel = new_sel;
                            }
                            if press.is_none() && b_pressed && sc.b_closes {
                                close = true;
                            }
                            let row = press.and_then(|id| screens::item_row(&w.ui_ctx(Some(idx)), id));
                            if let Some(item) = row {
                                if !w.choose_item(&item) {
                                    w.screens.clear();
                                }
                            } else if let Some(id) = press {
                                w.sound("select");
                                if sc.elem(id).map(|e| e.close).unwrap_or(false) {
                                    close = true;
                                }
                                if sc.elem(id).map(|e| !e.acts.is_empty()).unwrap_or(false) {
                                    w.ui_press.push((idx, id));
                                }
                            } else if close {
                                w.sound("blip");
                            }
                        }
                        None => close = true,
                    }
                    if close {
                        w.screens.retain(|s| s.sid != sid);
                    }
                }
                let presses = std::mem::take(&mut self.world.borrow_mut().ui_press);
                for (si, id) in presses {
                    self.host.run_ui(si, id);
                }
            }
            self.host.tick(dt);
            self.flush_requests();
            return;
        }

        // ---- Scripts ----
        self.host.tick(dt);

        // ---- Player ----
        let can_control = {
            let w = self.world.borrow();
            w.dialog.is_none()
                && !dialog_open
                && !self.host.blocking()
                && w.warp.is_none()
                && w.scroll.is_none()
                && w.ended.is_none()
                && !w.in_scene
                && w.screens.is_empty()
                && w.player.frozen <= 0.0
        };
        if can_control && b_pressed {
            let mut w = self.world.borrow_mut();
            let pause = w.proj.screen_index(&w.proj.settings.pause_screen.clone());
            match pause {
                Some(i) => {
                    w.open_screen(i);
                }
                None => w.menu = Some(0),
            }
            w.sound("select");
            return;
        }
        self.update_player(dt, input, can_control, a_pressed);

        // ---- NPCs ----
        self.update_actors(dt);

        // ---- Fighting ----
        self.update_combat(dt, can_control);

        // ---- Camera ----
        {
            let mut w = self.world.borrow_mut();
            if w.scroll.is_none() && w.warp.is_none() {
                match w.cam_ctl.clone() {
                    Some(CamCtl::Pan { from, to, t, dur, release }) => {
                        let t2 = (t + dt).min(dur.max(0.0001));
                        let k = t2 / dur.max(0.0001);
                        let k = k * k * (3.0 - 2.0 * k);
                        w.cam = (from.0 + (to.0 - from.0) * k, from.1 + (to.1 - from.1) * k);
                        w.cam_ctl = if t2 >= dur {
                            if release {
                                None
                            } else {
                                Some(CamCtl::Hold(to))
                            }
                        } else {
                            Some(CamCtl::Pan { from, to, t: t2, dur, release })
                        };
                    }
                    Some(CamCtl::Follow(t)) => {
                        let ok = match t {
                            Target::Player => true,
                            Target::Actor(i) => i < w.actors.len(),
                        };
                        if ok {
                            let a = w.actor(t);
                            let (x, y) = (a.fx + 8.0 - w.vw as f32 / 2.0, a.fy + 8.0 - w.vh as f32 / 2.0);
                            w.cam = w.clamp_cam(x, y);
                        }
                    }
                    Some(CamCtl::Hold(p)) => w.cam = p,
                    None => {
                        if w.camera_mode == CameraMode::Follow {
                            w.cam = w.follow_cam();
                        } else {
                            let r = w.room;
                            w.cam = w.cam_for_room(r);
                        }
                    }
                }
            }
        }
        self.flush_requests();
    }

    /// Run the got() and used() of items, when nothing else is on the screen.
    fn run_items(&mut self) {
        if self.world.borrow().dialog.is_some() || self.host.blocking() {
            return;
        }
        let calls = std::mem::take(&mut self.world.borrow_mut().item_calls);
        for (item, func) in calls {
            self.host.run_item(&item, func, None);
        }
    }

    fn flush_requests(&mut self) {
        self.run_items();
        let save = std::mem::take(&mut self.world.borrow_mut().save_req);
        if save {
            self.world.borrow_mut().write_save();
        }
        // Events: objects waiting for them appear / disappear, on_event() runs.
        for _ in 0..8 {
            let q = std::mem::take(&mut self.world.borrow_mut().event_queue);
            if q.is_empty() {
                break;
            }
            for (name, fired) in q {
                {
                    let mut w = self.world.borrow_mut();
                    let mut poof = false;
                    for a in w.actors.iter_mut() {
                        if a.dead {
                            continue;
                        }
                        if a.obj.show_when.trim() == name {
                            poof |= a.visible != fired;
                            a.visible = fired;
                        }
                        if a.obj.hide_when.trim() == name {
                            poof |= a.visible == fired;
                            a.visible = !fired;
                        }
                    }
                    if poof {
                        w.sound("door");
                    }
                }
                if fired {
                    self.host.on_event(&name);
                }
            }
        }
    }

    /// Jumps and falls. Returns true while they own the player.
    fn update_air(&mut self, dt: f32) -> bool {
        let mut w = self.world.borrow_mut();
        w.hurt_t = (w.hurt_t - dt).max(0.0);
        if let Some(t) = w.fall {
            let t = t + dt;
            w.player.shrink = (t / 0.6).min(1.0);
            w.player.walking = false;
            if t < 0.75 {
                w.fall = Some(t);
                return true;
            }
            w.fall = None;
            w.player.shrink = 0.0;
            let proj = w.proj.clone();
            let below = proj.map_index(w.cur_map().hole_to.trim()).filter(|_| !w.cur_map().hole_to.trim().is_empty());
            let (tx, ty) = w.player_tile();
            if let Some(m) = below {
                w.drop_in = true;
                w.warp = Some(Warp { map: m, x: tx, y: ty, facing: None, phase: 0 });
            } else {
                let (sx, sy) = w.safe;
                w.player.place(sx, sy);
                w.update_plevel();
                w.follow_room();
                let n = proj.settings.hole_damage.max(0);
                w.hurt(n);
                if n == 0 {
                    w.hurt_t = 0.8;
                }
            }
            return true;
        }
        let Some(mut a) = w.air.take() else { return false };
        a.t += dt / a.dur.max(0.05);
        let k = a.t.min(1.0);
        w.player.z = if a.drop { (1.0 - k) * (1.0 - k) * a.peak } else { (std::f32::consts::PI * k).sin() * a.peak };
        if !a.carry {
            w.player.fx = a.from.0 + (a.to.0 - a.from.0) * k;
            w.player.fy = a.from.1 + (a.to.1 - a.from.1) * k;
            w.player.anim += dt;
        }
        if a.t < 1.0 {
            let carry = a.carry;
            w.air = Some(a);
            return !carry;
        }
        // Landed.
        w.player.z = 0.0;
        if !a.carry {
            let (x, y) = (w.player.x, w.player.y);
            if w.free_mode() {
                w.player.fx = a.to.0;
                w.player.fy = a.to.1;
                w.player.prev = (x, y);
            } else {
                w.player.place(x, y);
            }
        }
        if !a.drop {
            w.sound("bump");
        }
        if !a.carry {
            w.follow_room();
        }
        drop(w);
        self.after_player_step();
        !a.carry
    }

    fn update_player(&mut self, dt: f32, input: Input, control: bool, a_pressed: bool) {
        if self.update_air(dt) {
            return;
        }
        let keys = [input.c, input.v, input.f];
        let before = std::mem::replace(&mut self.prev_keys, keys);
        if self.world.borrow().fighting_busy() {
            self.world.borrow_mut().player.walking = false;
            return;
        }
        for (k, name) in ["press_c", "press_v", "press_f"].into_iter().enumerate() {
            let ready = {
                let w = self.world.borrow();
                w.air.is_none() && (w.free_mode() || !w.player.moving)
            };
            if control && ready && keys[k] && !before[k] {
                self.press(name, input);
                let w = self.world.borrow();
                if w.air.is_some() && !w.free_mode() {
                    return;
                }
            }
        }
        let free = self.world.borrow().free_mode();
        // Scripted walking (cutscenes) always uses the grid, and a grid step that
        // has started is finished first, even when it was the last one of the
        // walk (free movement never starts grid steps by itself). Before, the last
        // step of walk_to() was left half done, so a scene waited for it forever.
        let has_path = !self.world.borrow().player.path.is_empty() || self.world.borrow().player.moving;
        if has_path || !free {
            self.update_player_grid(dt, input, control, a_pressed);
        } else {
            self.update_player_free(dt, input, control, a_pressed);
        }
    }

    fn held_dir(input: Input, facing: Dir) -> Option<Dir> {
        let mut dirs = vec![];
        if input.up {
            dirs.push(Dir::Up);
        }
        if input.down {
            dirs.push(Dir::Down);
        }
        if input.left {
            dirs.push(Dir::Left);
        }
        if input.right {
            dirs.push(Dir::Right);
        }
        if dirs.contains(&facing) {
            return Some(facing);
        }
        dirs.first().copied()
    }

    fn update_player_grid(&mut self, dt: f32, input: Input, control: bool, a_pressed: bool) {
        let arrived = {
            let mut w = self.world.borrow_mut();
            let speed = w.walk_speed();
            w.hurry.1 -= dt;
            if w.player.path.is_empty() {
                w.player.speed = speed;
            }
            w.player.update_step(dt)
        };
        if arrived {
            self.after_player_step();
        }
        let (moving, facing) = {
            let w = self.world.borrow();
            (w.player.moving, w.player.facing)
        };
        if moving {
            return;
        }
        // Scripted path
        let next = self.world.borrow_mut().player.path.front().copied();
        if let Some(d) = next {
            let mut w = self.world.borrow_mut();
            // snap to grid first (free mode)
            let (tx, ty) = w.player_tile();
            if w.player.x != tx || w.player.y != ty || w.player.fx != (tx * 16) as f32 || w.player.fy != (ty * 16) as f32 {
                w.player.place(tx, ty);
            }
            let (dx, dy) = d.delta();
            let (px, py) = (w.player.x, w.player.y);
            if w.player.ghost || (!w.blocked(px + dx, py + dy, Some(Target::Player)) && w.npc_step_ok((px, py), d)) {
                w.player.path.pop_front();
                w.player.path_wait = 0.0;
                w.player.start_step(d);
                if w.player.path.is_empty() {
                    w.player.ghost = false;
                }
            } else {
                w.player.facing = d;
                w.player.path_wait += dt;
                if w.player.path_wait > 2.0 {
                    w.player.path.clear();
                }
            }
            return;
        }
        if !control {
            return;
        }
        // On ice the player slides on until something is in the way.
        if arrived {
            let mut w = self.world.borrow_mut();
            let ((x, y), (px, py)) = ((w.player.x, w.player.y), w.player.prev);
            let d = Dir::ALL.into_iter().find(|d| d.delta() == (x - px, y - py));
            if let Some(d) = d.filter(|_| w.on_ice()) {
                let (dx, dy) = d.delta();
                if w.hstep((x, y), d, true) == HStep::Walk && !w.blocked(x + dx, y + dy, Some(Target::Player)) {
                    w.player.start_step(d);
                    return;
                }
            }
        }
        if a_pressed {
            self.press("press_z", input);
            return;
        }
        let Some(d) = Self::held_dir(input, facing) else {
            self.world.borrow_mut().push = (None, 0.0);
            return;
        };
        let mut w = self.world.borrow_mut();
        w.player.facing = d;
        let (dx, dy) = d.delta();
        let (nx, ny) = (w.player.x + dx, w.player.y + dy);
        let hs = w.hstep((w.player.x, w.player.y), d, true);
        if let HStep::Hop(lx, ly) = hs {
            if !w.blocked(lx, ly, Some(Target::Player)) {
                // Off the ledge!
                let dist = ((lx - w.player.x).abs() + (ly - w.player.y).abs()) as f32;
                w.push = (None, 0.0);
                w.jump_to(lx, ly, 0.3 + 0.1 * dist, 6.0 + 3.0 * dist);
                return;
            }
        }
        if hs != HStep::Walk || w.blocked(nx, ny, Some(Target::Player)) {
            // Bumping into something: maybe it reacts to touch (doors in walls, locked gates).
            let touch_target = if hs == HStep::Walk { w.visible_actor_at(nx, ny) } else { None };
            let pushing = if w.push.0 == Some(d) { w.push.1 + dt } else { 0.0 };
            w.push = (Some(d), pushing);
            if let Some(i) = touch_target {
                if pushing > 0.12 && pushing - dt <= 0.12 {
                    drop(w);
                    if self.host.has_event(i, "touch") {
                        self.host.run_event(i, "touch", true);
                    }
                    return;
                }
            }
            if w.bump_cd <= 0.0 && pushing == 0.0 {
                w.sound("bump");
                w.bump_cd = 0.35;
            }
            return;
        }
        w.push = (None, 0.0);
        w.player.start_step(d);
        // Screen-by-screen camera: slide when stepping into the next screen.
        if w.camera_mode == CameraMode::Screen && w.cam_ctl.is_none() {
            let r = w.room_of((nx * 16 + 8) as f32, (ny * 16 + 8) as f32);
            if r != w.room {
                let to = w.cam_for_room(r);
                w.room = r;
                if to != w.cam {
                    let from = w.cam;
                    w.scroll = Some(Scroll { from, to, t: 0.0, pshift: (0.0, 0.0) });
                }
            }
        }
    }

    fn update_player_free(&mut self, dt: f32, input: Input, control: bool, a_pressed: bool) {
        let old_tile = self.world.borrow().player_tile();
        if control && a_pressed {
            self.press("press_z", input);
            return;
        }
        let mut bump_touch: Option<usize> = None;
        {
            let mut w = self.world.borrow_mut();
            if !control {
                w.player.walking = false;
                w.slide = (0.0, 0.0);
                return;
            }
            w.hurry.1 -= dt;
            let speed = w.walk_speed() * 16.0 * 0.8;
            let mut vx = 0.0;
            let mut vy = 0.0;
            if input.left {
                vx -= 1.0;
            }
            if input.right {
                vx += 1.0;
            }
            if input.up {
                vy -= 1.0;
            }
            if input.down {
                vy += 1.0;
            }
            let still = vx == 0.0 && vy == 0.0;
            // On ice it takes a while to get going, and to stop.
            if w.on_ice() {
                let k = (dt * if still { 1.7 } else { 2.6 }).min(1.0);
                let s = w.slide;
                w.slide = (s.0 + (vx - s.0) * k, s.1 + (vy - s.1) * k);
                if still && w.slide.0.abs() + w.slide.1.abs() < 0.12 {
                    w.slide = (0.0, 0.0);
                }
                (vx, vy) = w.slide;
            } else {
                w.slide = (vx, vy);
            }
            w.player.walking = !still;
            if vx == 0.0 && vy == 0.0 {
                w.push = (None, 0.0);
                return;
            }
            let facing = w.player.facing;
            if let Some(d) = Self::held_dir(input, facing) {
                w.player.facing = d;
            }
            w.player.anim += dt;
            let (mut fx, mut fy) = (w.player.fx, w.player.fy);
            let mut blocked_dir = None;
            if vx != 0.0 {
                let nx = fx + vx * speed * dt;
                if !w.free_collides(nx, fy) {
                    fx = nx;
                } else {
                    blocked_dir = Some(if vx < 0.0 { Dir::Left } else { Dir::Right });
                    w.slide.0 = 0.0;
                    if vy == 0.0 {
                        // Slide around corners.
                        for k in 1..=6 {
                            let k = k as f32;
                            if !w.free_collides(nx, fy - k) {
                                fy -= (speed * dt).min(k);
                                break;
                            }
                            if !w.free_collides(nx, fy + k) {
                                fy += (speed * dt).min(k);
                                break;
                            }
                        }
                    }
                }
            }
            if vy != 0.0 {
                let ny = fy + vy * speed * dt;
                if !w.free_collides(fx, ny) {
                    fy = ny;
                } else {
                    blocked_dir = Some(if vy < 0.0 { Dir::Up } else { Dir::Down });
                    w.slide.1 = 0.0;
                    if vx == 0.0 {
                        for k in 1..=6 {
                            let k = k as f32;
                            if !w.free_collides(fx - k, ny) {
                                fx -= (speed * dt).min(k);
                                break;
                            }
                            if !w.free_collides(fx + k, ny) {
                                fx += (speed * dt).min(k);
                                break;
                            }
                        }
                    }
                }
            }
            // Keep inside the map.
            let map = w.cur_map();
            let maxx = (map.w * TS) as f32 - 16.0;
            let maxy = (map.h * TS) as f32 - 16.0;
            fx = fx.clamp(-3.0, maxx + 3.0);
            fy = fy.clamp(-7.0, maxy);
            w.player.fx = fx;
            w.player.fy = fy;
            let (tx, ty) = w.player_tile();
            w.player.x = tx;
            w.player.y = ty;
            w.player.prev = (tx, ty);
            // (sliding against something isn't pushing it)
            if let Some(d) = blocked_dir.filter(|_| !still) {
                let pushing = if w.push.0 == Some(d) { w.push.1 + dt } else { 0.0 };
                w.push = (Some(d), pushing);
                if pushing > 0.06 && w.air.is_none() {
                    let c = w.player_tile();
                    if let HStep::Hop(lx, ly) = w.hstep(c, d, true) {
                        if !w.blocked(lx, ly, Some(Target::Player)) {
                            // Where to land: keep the position along the edge if there's room.
                            let old = w.plevel;
                            w.plevel = w.cur_map().level(lx, ly);
                            let keep = if matches!(d, Dir::Up | Dir::Down) { (fx, (ly * 16) as f32) } else { ((lx * 16) as f32, fy) };
                            let to = if !w.free_collides_at(keep.0, keep.1, (lx, ly)) { keep } else { ((lx * 16) as f32, (ly * 16) as f32) };
                            w.plevel = old;
                            let dist = ((lx - c.0).abs() + (ly - c.1).abs()) as f32;
                            w.player.x = lx;
                            w.player.y = ly;
                            w.air = Some(Air { from: (fx, fy), to, t: 0.0, dur: 0.3 + 0.1 * dist, peak: 6.0 + 3.0 * dist, drop: false, carry: false });
                            w.sound("jump");
                            w.push = (None, 0.0);
                            return;
                        }
                    }
                }
                if pushing > 0.15 && pushing - dt <= 0.15 {
                    let (dx, dy) = d.delta();
                    let (fx2, fy2) = (fx + 8.0 + dx as f32 * 9.0, fy + 11.0 + dy as f32 * 9.0);
                    let (cx, cy) = ((fx2 / 16.0).floor() as i32, (fy2 / 16.0).floor() as i32);
                    bump_touch = w.visible_actor_at(cx, cy);
                }
            } else {
                w.push = (None, 0.0);
            }
            // Screen slide
            if w.camera_mode == CameraMode::Screen && w.cam_ctl.is_none() {
                let r = w.room_of(fx + 8.0, fy + 11.0);
                let map = w.cur_map();
                let in_map = r.0 >= 0 && r.1 >= 0 && (r.0 * w.vw) < (map.w * TS) as i32 && (r.1 * w.vh) < (map.h * TS) as i32;
                if r != w.room && in_map {
                    let to = w.cam_for_room(r);
                    let dir = (r.0 - w.room.0, r.1 - w.room.1);
                    w.room = r;
                    if to != w.cam {
                        let from = w.cam;
                        w.scroll = Some(Scroll { from, to, t: 0.0, pshift: (dir.0 as f32 * 12.0, dir.1 as f32 * 12.0) });
                    }
                }
            }
        }
        if let Some(i) = bump_touch {
            if self.host.has_event(i, "touch") {
                self.host.run_event(i, "touch", true);
                return;
            }
        }
        let new_tile = self.world.borrow().player_tile();
        if new_tile != old_tile {
            self.after_player_step();
        }
    }

    /// Player arrived on a new tile: step triggers.
    fn after_player_step(&mut self) {
        {
            let mut w = self.world.borrow_mut();
            w.update_plevel();
            let (tx, ty) = w.player_tile();
            if w.air.is_none() && w.fall.is_none() {
                if w.cur_map().is_hole(tx, ty) {
                    w.fall = Some(0.0);
                    w.player.moving = false;
                    w.player.path.clear();
                    w.sound("fall");
                    return;
                }
                if w.cur_map().face(tx, ty).is_none() {
                    w.safe = (tx, ty);
                }
            }
        }
        let (tx, ty) = self.world.borrow().player_tile();
        let hit = {
            let w = self.world.borrow();
            w.actors.iter().enumerate().filter(|(_, a)| a.visible && a.x == tx && a.y == ty).map(|(i, _)| i).collect::<Vec<_>>()
        };
        for i in hit {
            let (fires, solid) = {
                let w = self.world.borrow();
                (w.actors[i].obj.fires.trim().to_string(), w.actors[i].obj.solid)
            };
            if self.host.has_event(i, "touch") {
                self.host.run_event_then(i, "touch", true, fires);
                break;
            }
            if !fires.is_empty() && !solid && !self.host.has_event(i, "interact") {
                self.world.borrow_mut().fire_event(&fires);
                break;
            }
        }
    }

    /// A button was pressed: the Player script decides what it does.
    fn press(&mut self, name: &str, input: Input) {
        {
            let mut w = self.world.borrow_mut();
            w.held = Self::held_dir(input, w.player.facing);
        }
        self.host.run_player(name, mlua::Value::Nil, mlua::Value::Nil);
        self.world.borrow_mut().held = None;
        self.run_hooks();
    }

    /// use() in the Player script: talk to, read or open the thing in front.
    fn use_front(&mut self) {
        let front = self.world.borrow().in_front();
        let Some(i) = front else { return };
        let fires = self.world.borrow().actors[i].obj.fires.trim().to_string();
        if self.host.has_event(i, "interact") {
            self.host.run_event_then(i, "interact", true, fires);
        } else if self.host.has_event(i, "touch") {
            self.host.run_event_then(i, "touch", true, fires);
        } else if !fires.is_empty() {
            let mut w = self.world.borrow_mut();
            w.fire_event(&fires);
            w.sound("select");
        }
    }

    fn update_actors(&mut self, dt: f32) {
        let cutscene = {
            let w = self.world.borrow();
            self.host.blocking() || w.dialog.is_some() || w.in_scene
        };
        let mut w = self.world.borrow_mut();
        let n = w.actors.len();
        for i in 0..n {
            if w.actors[i].update_step(dt) {
                // step finished
            }
            if w.actors[i].moving {
                continue;
            }
            // Scripted path
            if let Some(&d) = w.actors[i].path.front() {
                let (dx, dy) = d.delta();
                let (nx, ny) = (w.actors[i].x + dx, w.actors[i].y + dy);
                let from = (w.actors[i].x, w.actors[i].y);
                if w.actors[i].ghost || (w.npc_step_ok(from, d) && (!w.blocked(nx, ny, Some(Target::Actor(i))) || !w.actors[i].solid)) {
                    let a = &mut w.actors[i];
                    a.path.pop_front();
                    a.path_wait = 0.0;
                    a.start_step(d);
                    if a.path.is_empty() {
                        a.ghost = false;
                    }
                } else {
                    let a = &mut w.actors[i];
                    a.facing = d;
                    a.path_wait += dt;
                    if a.path_wait > 2.5 {
                        a.path.clear();
                    }
                }
                continue;
            }
            if cutscene || !w.actors[i].visible {
                continue;
            }
            // AI movement
            let kind = w.actors[i].obj.movement;
            if kind == MoveKind::Still {
                continue;
            }
            w.actors[i].ai_timer -= dt;
            if w.actors[i].ai_timer > 0.0 {
                continue;
            }
            let r = rand_f(&mut w);
            match kind {
                MoveKind::Look => {
                    let d = Dir::ALL[(r * 4.0) as usize % 4];
                    let wait = 1.2 + rand_f(&mut w) * 2.5;
                    let a = &mut w.actors[i];
                    a.facing = d;
                    a.ai_timer = wait;
                }
                MoveKind::Wander => {
                    let d = Dir::ALL[(r * 4.0) as usize % 4];
                    let (dx, dy) = d.delta();
                    let a = &w.actors[i];
                    let (nx, ny) = (a.x + dx, a.y + dy);
                    let range = a.obj.move_range.max(1);
                    let home = a.home;
                    let from = (a.x, a.y);
                    let ok = (nx - home.0).abs() <= range && (ny - home.1).abs() <= range && !w.blocked(nx, ny, Some(Target::Actor(i))) && w.npc_step_ok(from, d);
                    let t = 0.8 + rand_f(&mut w) * 2.0;
                    let a = &mut w.actors[i];
                    if ok {
                        a.speed = NPC_SPEED * 0.6;
                        a.start_step(d);
                    } else {
                        a.facing = d;
                    }
                    a.ai_timer = t;
                }
                MoveKind::Patrol => {
                    let a = &w.actors[i];
                    let range = a.obj.move_range.max(1);
                    let d = if a.patrol_back { a.obj.move_dir.opposite() } else { a.obj.move_dir };
                    let (dx, dy) = d.delta();
                    let (nx, ny) = (a.x + dx, a.y + dy);
                    let from = (a.x, a.y);
                    if !w.blocked(nx, ny, Some(Target::Actor(i))) && w.npc_step_ok(from, d) {
                        let a = &mut w.actors[i];
                        a.speed = NPC_SPEED * 0.6;
                        a.start_step(d);
                        a.patrol_pos += if a.patrol_back { -1 } else { 1 };
                        if a.patrol_pos >= range || a.patrol_pos <= 0 {
                            a.patrol_back = a.patrol_pos >= range;
                            a.ai_timer = 0.8;
                        } else {
                            a.ai_timer = 0.05;
                        }
                    } else {
                        let a = &mut w.actors[i];
                        a.facing = d;
                        a.ai_timer = 0.6;
                    }
                }
                MoveKind::Still => {}
            }
        }
    }

    // -----------------------------------------------------------------------
    // Drawing
    // -----------------------------------------------------------------------

    pub fn render(&mut self) -> &Frame {
        let w = self.world.borrow();
        let fb = &mut self.fb;
        fb.resize(w.vw as usize, w.vh as usize);
        let proj = &w.proj;
        if proj.maps.is_empty() {
            fb.clear(0x101018ff);
            gfx::draw_text(fb, 6, 6, "No maps yet!", 0xffffffff);
            return &self.fb;
        }
        let map = w.cur_map();
        fb.clear(map.bg);
        let mut cx = w.cam.0.round() as i32;
        let mut cy = w.cam.1.round() as i32;
        if w.shake > 0.0 {
            let t = (w.time * 60.0) as i32;
            cx += (t % 3) - 1;
            cy += ((t / 3) % 3) - 1;
        }
        let anim_frame = (w.time * 2.0) as usize;
        let draw_layer = |fb: &mut Frame, layer: &Vec<i32>| {
            let x0 = (cx.div_euclid(16)).max(0);
            let y0 = (cy.div_euclid(16)).max(0);
            let x1 = ((cx + w.vw) / 16 + 1).min(map.w as i32 - 1);
            let y1 = ((cy + w.vh) / 16 + 1).min(map.h as i32 - 1);
            for ty in y0..=y1 {
                for tx in x0..=x1 {
                    let v = layer[map.idx(tx, ty)];
                    if v < 0 {
                        continue;
                    }
                    if let Some(t) = proj.tiles.get(v as usize) {
                        let img = &t.frames[anim_frame % t.frames.len()];
                        let (fx, fy) = if t.vary { crate::blend::flips(tx, ty) } else { (false, false) };
                        fb.blit_xy(img, tx * 16 - cx, ty * 16 - cy, fx, fy);
                    }
                }
            }
        };
        draw_layer(fb, &map.ground);
        {
            let x0 = (cx.div_euclid(16)).max(0);
            let y0 = (cy.div_euclid(16)).max(0);
            let x1 = ((cx + w.vw) / 16 + 1).min(map.w as i32 - 1);
            let y1 = ((cy + w.vh) / 16 + 1).min(map.h as i32 - 1);
            crate::blend::draw(fb, proj, map, &mut self.blend_cache, cx, cy, (x0, y0, x1, y1), anim_frame);
        }
        draw_layer(fb, &map.decor);
        {
            let x0 = (cx.div_euclid(16)).max(0);
            let y0 = (cy.div_euclid(16)).max(0);
            let x1 = ((cx + w.vw) / 16 + 1).min(map.w as i32 - 1);
            let y1 = ((cy + w.vh) / 16 + 1).min(map.h as i32 - 1);
            height::draw(fb, map, &mut self.cliff_cache, cx, cy, (x0, y0, x1, y1));
        }
        combat::draw_ground(fb, &w, cx, cy);

        // Characters sorted by depth.
        let mut order: Vec<(f32, Option<usize>)> = w.actors.iter().enumerate().filter(|(_, a)| a.visible).map(|(i, a)| (a.fy, Some(i))).collect();
        // (The player is hidden behind the title screen.)
        if w.player.visible && w.title.is_none() {
            order.push((w.player.fy + 0.5, None));
        }
        order.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        for (_, who) in &order {
            let a = match who {
                Some(i) => &w.actors[*i],
                None => &w.player,
            };
            if who.is_none() && w.hurt_t > 0.0 && w.fall.is_none() && ((w.time * 16.0) as i64) % 2 == 0 {
                continue;
            }
            draw_actor(fb, proj, a, cx, cy, w.time, who.is_none().then_some(&*w), w.free_mode());
        }
        combat::draw_top(fb, &w, cx, cy);
        draw_layer(fb, &map.above);
        if w.title.is_none() {
            stats::draw_bars(fb, &w, cx, cy);
        }

        // Night, lamps and weather
        if w.light != Light::Day {
            let mut lamps = vec![];
            let room = 4;
            for ty in (cy.div_euclid(16) - room).max(0)..=((cy + w.vh) / 16 + room).min(map.h as i32 - 1) {
                for tx in (cx.div_euclid(16) - room).max(0)..=((cx + w.vw) / 16 + room).min(map.w as i32 - 1) {
                    let i = map.idx(tx, ty);
                    for t in [map.ground[i], map.decor[i], map.above[i]] {
                        for l in self.lamps.get(t.max(-1) as usize).into_iter().flatten().filter(|_| t >= 0) {
                            lamps.push((tx * 16 + l.0 - cx, ty * 16 + l.1 - cy, l.2));
                        }
                    }
                }
            }
            for a in w.actors.iter().filter(|a| a.visible) {
                let Some(s) = a.sprite.and_then(|i| proj.sprites.get(i)) else { continue };
                let (ox, oy) = (a.fx as i32 - cx - (s.thumb().w as i32 - 16) / 2, a.fy as i32 - cy - (s.thumb().h as i32 - 16));
                lamps.extend(crate::pack::sprite_lamps(&s.name).iter().map(|l| (ox + l.0, oy + l.1, l.2)));
                if let Some(Var::Num(n)) = w.vars.get(&format!("glow {}", a.obj.name)) {
                    lamps.push((a.fx as i32 - cx + 8, a.fy as i32 - cy + 6, (*n * 16.0) as i32));
                }
            }
            let mine = match w.vars.get("glow") {
                Some(Var::Num(n)) => (*n * 16.0) as i32,
                _ => 0,
            };
            let mine = mine.max(match w.light {
                Light::Dark => 34,
                Light::Night => 22,
                _ => 0,
            });
            if mine > 0 && w.player.visible && w.title.is_none() {
                lamps.push((w.player.fx as i32 - cx + 8, w.player.fy as i32 - cy + 6, mine));
            }
            crate::anim::draw_light(fb, w.light, &lamps, w.time as f32);
        }
        crate::anim::draw_weather(fb, w.weather, w.time as f32, cx, cy);

        // Emote bubbles
        for (_, who) in &order {
            let a = match who {
                Some(i) => &w.actors[*i],
                None => &w.player,
            };
            if let Some((kind, _)) = &a.emote {
                draw_emote(fb, kind, a.fx as i32 - cx + 8, a.fy as i32 - cy - 4);
            }
        }

        // HUD hearts, level, effects (the built-in ones; a HUD screen can draw its own)
        if w.hud.is_none() && !w.in_scene && w.title.is_none() {
            stats::draw_player_hud(fb, &w);
        }
        stats::draw_boss(fb, &w);

        // The item for V
        if !w.handy.is_empty() && w.title.is_none() && w.ended.is_none() && !w.in_scene && w.dialog.is_none() && w.menu.is_none() && w.screens.is_empty() {
            if let Some(si) = items::pic(proj, &w.handy) {
                let (x, y) = (w.vw - 21, 3);
                fb.fill_rect(x, y, 18, 18, 0x20183090);
                fb.rect(x - 1, y - 1, 20, 20, 0xf8f0d8c0);
                let img = proj.sprites[si].thumb();
                fb.blit(img, x + 9 - img.w as i32 / 2, y + 9 - img.h as i32 / 2, false);
                gfx::draw_text_outlined(fb, x - 1, y + 11, "V", 0xf8e070ff, 0x201830ff);
                let n = w.count(&w.handy);
                if n > 1 {
                    let t = n.to_string();
                    gfx::draw_text_outlined(fb, x + 18 - gfx::text_width(&t), y + 11, &t, 0xffffffff, 0x201830ff);
                }
            }
        }

        // HUD screen
        if let Some(h) = w.hud {
            if w.title.is_none() && w.ended.is_none() && !w.in_scene {
                if let Some(sc) = proj.screens.get(h) {
                    let cx = w.ui_ctx(Some(h));
                    screens::draw_screen(fb, &cx, sc, None, false);
                }
            }
        }

        // Movie bars
        if w.bars > 0.0 {
            let bh = (w.bars * 14.0).round() as i32;
            fb.fill_rect(0, 0, w.vw, bh, 0x000000ff);
            fb.fill_rect(0, w.vh - bh, w.vw, bh, 0x000000ff);
        }

        // Toasts
        let mut below = if w.in_scene || w.title.is_some() { 3 } else { 17 }; // below the hearts and the gold
        for (t, life) in &w.toasts {
            let lines = gfx::wrap(t, w.vw - 14);
            let tw = lines.iter().map(|l| gfx::text_width(l)).max().unwrap_or(0) + 8;
            let th = lines.len() as i32 * 10 + 2;
            let x = (w.vw - tw) / 2;
            let y = below - if *life < 0.3 { ((0.3 - life) * 40.0) as i32 } else { 0 };
            fb.fill_rect(x, y, tw, th, 0x201830e0);
            fb.rect(x, y, tw, th, 0xf8f0d8ff);
            for (k, l) in lines.iter().enumerate() {
                gfx::draw_text(fb, (w.vw - gfx::text_width(l)) / 2, y + 2 + k as i32 * 10, l, 0xffffffff);
            }
            below += th + 1;
        }

        // Menus made in the Screens tab
        let n_open = w.screens.len();
        for (k, os) in w.screens.iter().enumerate() {
            if let Some(sc) = proj.screens.get(os.idx) {
                let cx = w.ui_ctx(Some(os.idx));
                let sel = if k + 1 == n_open && w.dialog.is_none() { os.sel.or_else(|| screens::first_button(sc, &cx)) } else { None };
                screens::draw_screen(fb, &cx, sc, sel, true);
            }
        }

        // Dialog
        if let Some(d) = &w.dialog {
            draw_dialog(fb, &w, d);
        }

        // Fade
        if w.fade > 0.0 {
            fb.overlay(0x000000ff, w.fade);
        }

        // Big title text (shown even on a black screen)
        if let Some((text, t, dur)) = &w.card {
            let a = (*t / 0.35).min(1.0).min(((*dur - *t) / 0.35).max(0.0));
            let lines = gfx::wrap(text, (w.vw - 8) / 2).len().max(1) as i32;
            let bh = lines * 20 + 12;
            let by = (w.vh - bh) / 2;
            let band = ((a * 150.0) as u32).min(255);
            fb.fill_rect(0, by, w.vw, bh, band);
            if a > 0.35 {
                draw_big_text(fb, text, by + 6, 0xf8e070ff, w.vw);
            }
        }

        // Menu
        if let Some(sel) = w.menu {
            draw_menu(fb, &w, sel);
        }

        // Ending
        if let Some((text, t)) = &w.ended {
            fb.overlay(0x000000ff, (t * 1.5).min(1.0));
            if *t > 0.6 {
                let lines = gfx::wrap(text, w.vw - 16);
                let total = lines.len() as i32 * 10 + 24;
                let mut y = (w.vh - total) / 2;
                draw_big_text(fb, "THE END", y, 0xf8d848ff, w.vw);
                y += 22;
                for l in lines {
                    let tw = gfx::text_width(&l);
                    gfx::draw_text(fb, (w.vw - tw) / 2, y, &l, 0xffffffff);
                    y += 10;
                }
                if *t > 1.5 && (w.time * 2.0) as i32 % 2 == 0 {
                    let s = w.name_buttons("Press {Z}");
                    gfx::draw_text(fb, (w.vw - gfx::text_width(&s)) / 2, w.vh - 14, &s, 0xa0a0b0ff);
                }
            }
        }

        // Title screen
        if let Some(sel) = w.title {
            fb.overlay(0x10102aff, if proj.title_place().is_some() { 0.3 } else { 0.5 });
            let title = &proj.settings.title;
            let bob = ((w.time * 2.0).sin() * 2.0) as i32;
            draw_big_text(fb, title, w.vh / 3 - 10 + bob, 0xf8e070ff, w.vw);
            let has_save = self.save_path.as_ref().map(|p| p.exists()).unwrap_or(false);
            let mut opts = vec!["New Game"];
            if has_save {
                opts.push("Continue");
            }
            let sel = sel.min(opts.len() - 1);
            let mut y = w.vh / 2 + 14;
            for (i, o) in opts.iter().enumerate() {
                let tw = gfx::text_width(o);
                let x = (w.vw - tw) / 2;
                gfx::draw_text_outlined(fb, x, y, o, 0xffffffff, 0x101018ff);
                if i == sel {
                    gfx::draw_char(fb, x - 8, y, CH_ARROW_RIGHT, 0xf8e070ff);
                }
                y += 12;
            }
            let hint = w.name_buttons("{walk} + {Z}");
            gfx::draw_text_outlined(fb, (w.vw - gfx::text_width(&hint)) / 2, w.vh - 11, &hint, 0xc0c0d8ff, 0x101018ff);
        }

        // Script errors (only while testing)
        if !w.errors.is_empty() && w.title.is_none() {
            let e = w.errors.last().unwrap();
            let lines = gfx::wrap(&format!("Script error: {e}"), w.vw - 6);
            let h = lines.len().min(4) as i32 * 10 + 3;
            fb.fill_rect(0, 0, w.vw, h, 0xa01828e8);
            for (i, l) in lines.iter().take(4).enumerate() {
                gfx::draw_text(fb, 3, 2 + i as i32 * 10, l, 0xffffffff);
            }
        }
        &self.fb
    }
}

pub fn rand_f(w: &mut World) -> f32 {
    let mut x = w.rng;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    w.rng = x;
    ((x >> 11) % 1_000_000) as f32 / 1_000_000.0
}

/// How wide the body in a picture is, in pixels (16 or more): empty space, see-through shadows
/// and what sticks out above the shoulders (a hat, a spear) don't count.
fn body_width(img: &Img) -> i32 {
    if img.w <= TS {
        return TS as i32;
    }
    let wide = |y: usize| (0..img.w).filter(|&x| crate::project::alpha(img.px[y * img.w + x]) == 255).count() as i32;
    // the low half, where it stands; a single wide row (a wing, a tail) is not the body
    let mut rows: Vec<i32> = (img.h / 2..img.h).map(wide).collect();
    rows.sort_unstable();
    rows[rows.len() * 3 / 4].max(TS as i32)
}

fn draw_actor(fb: &mut Frame, proj: &Project, a: &Actor, cx: i32, cy: i32, time: f64, player: Option<&World>, free: bool) {
    let is_player = player.is_some();
    let Some(s) = a.sprite.and_then(|si| proj.sprites.get(si)) else {
        if is_player {
            let (x, y) = (a.fx.round() as i32 - cx, a.fy.round() as i32 - cy - a.z as i32);
            fb.fill_rect(x + 3, y + 2, 10, 13, 0x3060d0ff);
            fb.rect(x + 3, y + 2, 10, 13, 0x101020ff);
        }
        return;
    };
    // Everything that moves the picture: what it always does, how it walks, a hop.
    let walking = a.frozen <= 0.0 && s.kind == SpriteKind::Character && (a.moving || ((!is_player || free) && a.walking));
    let (step, walk) = if walking { a.obj.walk.step(a.anim) } else { (0, Pose::STILL) };
    let time_now = if a.frozen > 0.0 { 0.0 } else { time };
    let mut pose = a.style.pose(time_now as f32 * a.pace + (a.obj.id % 16) as f32 * 0.43).and(walk);
    let hop = if a.hop > 0.0 { ((a.hop / 0.3) * std::f32::consts::PI).sin() * 6.0 } else { 0.0 } + a.z;
    let up = hop - pose.dy;
    let x = a.fx.round() as i32 - cx;
    let y = a.fy.round() as i32 - cy - hop as i32;
    if hop > 1.0 || a.style.flies() || up > 2.5 {
        height::draw_shadow(fb, x + 8, a.fy.round() as i32 - cy + 14, if up > 20.0 { 8 } else { 12 });
    }
    let dressed;
    let img = match s.kind {
        SpriteKind::Character => {
            let idx = a.facing.frame_base() + step;
            let img = s.frames.get(idx).or(s.frames.first());
            match (player, img) {
                (Some(w), Some(hero)) if !w.worn.is_empty() => {
                    dressed = gear::dress(proj, &w.worn, hero, idx, w.combat.swing.is_some() || w.combat.carry.is_some());
                    Some(&dressed)
                }
                _ => img,
            }
        }
        SpriteKind::Object => s.frames.get(a.frame.unwrap_or_else(|| s.frame_at(time_now)).min(s.frames.len().saturating_sub(1))),
    };
    if let Some(img) = img {
        // Big monsters stand on their cell, centered.
        let (x, y) = (x - (img.w as i32 - 16) / 2, y - (img.h as i32 - 16));
        if a.frozen > 0.0 {
            // frozen: blue, and it rattles before it gets loose
            if a.frozen < 0.5 {
                pose.dx += (time as f32 * 50.0).sin();
            }
            fb.blit_pose(img, x, y, &pose, Some(0x70c8ff90));
        } else if a.shrink > 0.0 {
            fb.blit_scaled(img, x, y, 1.0 - a.shrink);
        } else if a.flash > 0.0 && ((time * 30.0) as i64) % 2 == 0 {
            fb.blit_pose(img, x, y, &pose, Some(0xffffffff));
        } else if let Some(c) = stats::tint(a, time) {
            fb.blit_pose(img, x, y, &pose, Some(c));
        } else if pose == Pose::STILL {
            fb.blit(img, x, y, false);
        } else {
            fb.blit_pose(img, x, y, &pose, None);
        }
    }
}

fn draw_emote(fb: &mut Frame, kind: &str, cx: i32, bottom: i32) {
    let (text, col): (String, u32) = match kind {
        "!" => ("!".into(), 0xd02030ff),
        "?" => ("?".into(), 0x2050c0ff),
        "heart" | "love" => (CH_HEART.to_string(), 0xe83850ff),
        "..." => ("...".into(), 0x303040ff),
        "angry" => ("#".into(), 0xd02030ff),
        "note" | "music" => ("~".into(), 0x208040ff),
        other => (other.chars().take(3).collect(), 0x303040ff),
    };
    let tw = gfx::text_width(&text).max(3);
    let w = tw + 6;
    let h = 11;
    let x = cx - w / 2;
    let y = bottom - h - 2;
    fb.fill_rect(x + 1, y, w - 2, h, 0xffffffff);
    fb.fill_rect(x, y + 1, w, h - 2, 0xffffffff);
    // outline
    for xx in x + 1..x + w - 1 {
        fb.put(xx, y - 1, 0x202030ff);
        fb.put(xx, y + h, 0x202030ff);
    }
    for yy in y + 1..y + h - 1 {
        fb.put(x - 1, yy, 0x202030ff);
        fb.put(x + w, yy, 0x202030ff);
    }
    fb.put(x, y, 0x202030ff);
    fb.put(x + w - 1, y, 0x202030ff);
    fb.put(x, y + h - 1, 0x202030ff);
    fb.put(x + w - 1, y + h - 1, 0x202030ff);
    // tail
    fb.put(cx - 1, y + h, 0xffffffff);
    fb.put(cx, y + h, 0xffffffff);
    fb.put(cx, y + h + 1, 0x202030ff);
    fb.put(cx - 1, y + h + 1, 0x202030ff);
    gfx::draw_text(fb, x + 3, y + 2, &text, col);
}

fn draw_box(fb: &mut Frame, x: i32, y: i32, w: i32, h: i32, bg: u32, border: u32) {
    fb.fill_rect(x + 1, y + 1, w - 2, h - 2, bg);
    for xx in x + 1..x + w - 1 {
        fb.put(xx, y, border);
        fb.put(xx, y + h - 1, border);
    }
    for yy in y + 1..y + h - 1 {
        fb.put(x, yy, border);
        fb.put(x + w - 1, yy, border);
    }
    // inner light line for a Game Boy-ish frame
    let light = gfx::blend(bg, (border & 0xffffff00) | 0x40);
    for xx in x + 2..x + w - 2 {
        fb.put(xx, y + 2, light);
    }
}

fn draw_dialog(fb: &mut Frame, w: &World, d: &Dialog) {
    draw_dialog_box(fb, &w.proj.settings, w.vw, w.vh, w.time, d);
}

/// Draw a message (and its choices, if any) the way the game does. Used by the editor preview.
pub fn draw_dialog_preview(fb: &mut Frame, s: &Settings, vw: i32, vh: i32, name: &str, text: &str, choices: &[String]) {
    let lines = gfx::wrap(text, vw - 4 - 12);
    let mut d = Dialog { name: name.to_string(), lines, page: 0, shown: 0.0, choices: choices.to_vec(), choice: 0, blip: 0 };
    d.shown = d.page_len() as f32;
    draw_dialog_box(fb, s, vw, vh, 0.0, &d);
}

fn draw_dialog_box(fb: &mut Frame, s: &Settings, vw: i32, vh: i32, time: f64, d: &Dialog) {
    let bh = LINES_PER_PAGE as i32 * 10 + 8;
    let bx = 2;
    let bw = vw - 4;
    let by = vh - bh - 2;
    draw_box(fb, bx, by, bw, bh, s.dialog_bg, s.dialog_border);
    if !d.name.is_empty() {
        let nw = gfx::text_width(&d.name) + 8;
        draw_box(fb, bx + 4, by - 11, nw, 12, s.dialog_border, s.dialog_border);
        gfx::draw_text(fb, bx + 8, by - 9, &d.name, s.dialog_bg);
    }
    let mut remaining = d.shown as usize;
    for (i, line) in d.page_lines().iter().enumerate() {
        let n = line.chars().count();
        let shown: String = line.chars().take(remaining).collect();
        remaining = remaining.saturating_sub(n);
        gfx::draw_text(fb, bx + 6, by + 5 + i as i32 * 10, &shown, s.dialog_fg);
    }
    let done = d.shown as usize >= d.page_len();
    if done && !(d.last_page() && !d.choices.is_empty()) && (time * 3.0) as i32 % 2 == 0 {
        gfx::draw_char(fb, bx + bw - 10, by + bh - 9, CH_ARROW_DOWN, s.dialog_fg);
    }
    if done && d.last_page() && !d.choices.is_empty() {
        let (cx, cy, cw, ch) = choice_rect(vw, vh, &d.choices);
        draw_box(fb, cx, cy, cw, ch, s.dialog_bg, s.dialog_border);
        for (i, c) in d.choices.iter().enumerate() {
            let y = cy + 4 + i as i32 * 10;
            gfx::draw_text(fb, cx + 12, y, c, s.dialog_fg);
            if i == d.choice {
                gfx::draw_char(fb, cx + 4, y, CH_ARROW_RIGHT, s.dialog_fg);
            }
        }
    }
}

/// Where the choice box (Pokémon style, above the message box) is drawn.
pub fn choice_rect(vw: i32, vh: i32, choices: &[String]) -> (i32, i32, i32, i32) {
    let bh = LINES_PER_PAGE as i32 * 10 + 8;
    let by = vh - bh - 2;
    let cw = choices.iter().map(|c| gfx::text_width(c)).max().unwrap_or(10) + 18;
    let ch = choices.len() as i32 * 10 + 6;
    (vw - cw - 2, by - ch - 1, cw, ch)
}

/// What can be chosen in the built-in item menu, from top to bottom.
fn menu_order(w: &World) -> Vec<usize> {
    let mut v: Vec<usize> = (0..w.inventory.len()).map(|i| i + 2).collect();
    v.extend([0, 1]);
    v
}

fn draw_menu(fb: &mut Frame, w: &World, sel: usize) {
    let s = &w.proj.settings;
    let mw = (w.vw - 16).min(150);
    let items: Vec<String> = w.inventory.iter().map(|i| if i.count == 1 { i.name.clone() } else { format!("{} x{}", i.name, i.count) }).collect();
    let many = (((w.vh - 50) / screens::ROW).max(2) as usize).min(8);
    let rows = items.len().clamp(1, many) as i32;
    let mh = 16 + rows * screens::ROW + 30;
    let mx = (w.vw - mw) / 2;
    let my = ((w.vh - mh) / 2).max(2);
    draw_box(fb, mx, my, mw, mh, s.dialog_bg, s.dialog_border);
    gfx::draw_text(fb, mx + 6, my + 4, "ITEMS", s.dialog_border);
    let mut y = my + 20;
    if items.is_empty() {
        gfx::draw_text(fb, mx + 8, y, "(nothing yet)", 0x8888a0ff);
    }
    let top = sel.saturating_sub(2).saturating_sub(many / 2).min(items.len().saturating_sub(many));
    for (i, it) in items.iter().enumerate().skip(if sel >= 2 { top } else { 0 }).take(many) {
        let name = &w.inventory[i].name;
        let mut tx = mx + 8;
        let icon = items::pic(&w.proj, name);
        if let Some(si) = icon {
            let img = w.proj.sprites[si].thumb();
            fb.blit(img, mx + 12 - img.w as i32 / 2, y + 4 - img.h as i32 / 2, false);
            tx = mx + 22;
        }
        if sel == i + 2 {
            fb.fill_rect(mx + 3, y - 4, mw - 6, screens::ROW, 0xf8c84070);
        }
        if w.wearing(name) {
            screens::tick(fb, mx + mw - 13, y);
        }
        gfx::draw_text(fb, tx, y, &screens::shorten(it, mx + mw - 16 - tx), s.dialog_fg);
        y += screens::ROW;
    }
    if s.show_hearts {
        let hp = format!("{}{}/{}", CH_HEART, w.hp, w.most_hp());
        gfx::draw_text(fb, mx + mw - gfx::text_width(&hp) - 6, my + 4, &hp, 0xd03040ff);
    }
    let oy = my + mh - 24;
    for (i, o) in ["Save game", "Close"].iter().enumerate() {
        let x = mx + 14 + i as i32 * 64;
        gfx::draw_text(fb, x, oy + 8, o, s.dialog_fg);
        if i == sel {
            gfx::draw_char(fb, x - 8, oy + 8, CH_ARROW_RIGHT, s.dialog_fg);
        }
    }
}

/// 2x scaled text, centered.
pub fn draw_big_text(fb: &mut Frame, text: &str, y: i32, col: u32, vw: i32) {
    let lines = gfx::wrap(text, (vw - 8) / 2);
    let mut yy = y;
    for line in lines {
        let tw = gfx::text_width(&line) * 2;
        let x0 = (vw - tw) / 2;
        let mut tmp = Frame::new((tw / 2 + 2).max(1) as usize, 10);
        tmp.px.fill(0);
        gfx::draw_text(&mut tmp, 0, 0, &line, 0xffffffff);
        for py in 0..tmp.h as i32 {
            for px in 0..tmp.w as i32 {
                if tmp.px[py as usize * tmp.w + px as usize] != 0 {
                    for (ox, oy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (1, 1), (2, 2)] {
                        fb.fill_rect(x0 + px * 2 + ox, yy + py * 2 + oy, 2, 2, 0x181020ff);
                    }
                }
            }
        }
        for py in 0..tmp.h as i32 {
            for px in 0..tmp.w as i32 {
                if tmp.px[py as usize * tmp.w + px as usize] != 0 {
                    fb.fill_rect(x0 + px * 2, yy + py * 2, 2, 2, col);
                }
            }
        }
        yy += 20;
    }
}

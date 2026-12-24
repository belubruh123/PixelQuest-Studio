//! Screens: menus and HUDs you build by dragging parts around (Screens tab).
//! The same drawing code is used by the game and by the editor's preview,
//! so what you see while designing is exactly what the player sees.

use crate::game::Var;
use crate::gfx::{self, Frame, CH_ARROW_RIGHT, CH_HEART, CH_HEART_EMPTY, CH_HEART_HALF};
use crate::project::*;
use crate::story::{Act, ActKind, Cond, CondKind};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ScreenKind {
    /// Pauses the game. Buttons can be chosen with the arrows / mouse.
    #[default]
    Menu,
    /// Always drawn on top of the game (gold counter, hearts...). No buttons.
    Hud,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ElemKind {
    #[default]
    Panel,
    Text,
    Button,
    Picture,
    Bar,
    Hearts,
    Items,
    /// The player with the gear they have on.
    Player,
}

impl ElemKind {
    pub const ALL: [ElemKind; 8] = [ElemKind::Panel, ElemKind::Text, ElemKind::Button, ElemKind::Picture, ElemKind::Bar, ElemKind::Hearts, ElemKind::Items, ElemKind::Player];
    pub fn icon(self) -> &'static str {
        match self {
            ElemKind::Panel => "⬛",
            ElemKind::Text => "🔤",
            ElemKind::Button => "🔘",
            ElemKind::Picture => "🖼",
            ElemKind::Bar => "📊",
            ElemKind::Hearts => "❤",
            ElemKind::Items => "🎒",
            ElemKind::Player => "👤",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            ElemKind::Panel => "Box",
            ElemKind::Text => "Text",
            ElemKind::Button => "Button",
            ElemKind::Picture => "Picture",
            ElemKind::Bar => "Bar",
            ElemKind::Hearts => "Hearts",
            ElemKind::Items => "Item list",
            ElemKind::Player => "Player",
        }
    }
    pub fn help(self) -> &'static str {
        match self {
            ElemKind::Panel => "A box to put things on.",
            ElemKind::Text => "Text. It can show numbers that change, like {item:Gold}.",
            ElemKind::Button => "The player can choose it. Pick what happens below.",
            ElemKind::Picture => "Shows a sprite.",
            ElemKind::Bar => "A bar that fills up, like a health bar.",
            ElemKind::Hearts => "The player's hearts.",
            ElemKind::Items => "Everything the player carries. Armor, shields and weapons can be chosen here to put them on or take them off.",
            ElemKind::Player => "The player, with the armor, shield and weapon they have on.",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiElem {
    pub id: u32,
    pub kind: ElemKind,
    /// Name scripts can use: ui_text("Pause", "Title", "Hello").
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub text: String,
    /// Text color / bar color.
    pub color: Color,
    /// Background (alpha 0 = none).
    pub bg: Color,
    /// Border (alpha 0 = none).
    pub border: Color,
    pub align: Align,
    /// Double-size text.
    pub big: bool,
    pub sprite: String,
    pub frame: usize,
    /// Bar: what fills it ("hp", "item:Gold" or a memory name).
    pub value: String,
    /// Bar: the full amount ("max_hp", a number or a memory name).
    pub max: String,
    /// Button: what happens when it's chosen.
    pub acts: Vec<Act>,
    /// Button: close the screen when chosen.
    pub close: bool,
    pub show_if: Cond,
}

impl Default for UiElem {
    fn default() -> Self {
        UiElem {
            id: 0,
            kind: ElemKind::Panel,
            name: String::new(),
            x: 8,
            y: 8,
            w: 64,
            h: 24,
            text: String::new(),
            color: rgba(32, 28, 40, 255),
            bg: rgba(248, 248, 240, 255),
            border: rgba(40, 36, 56, 255),
            align: Align::Left,
            big: false,
            sprite: String::new(),
            frame: 0,
            value: "hp".into(),
            max: "max_hp".into(),
            acts: vec![],
            close: false,
            show_if: Cond::default(),
        }
    }
}

impl UiElem {
    pub fn new(kind: ElemKind, s: &Settings) -> UiElem {
        let mut e = UiElem { kind, color: s.dialog_fg, bg: s.dialog_bg, border: s.dialog_border, ..Default::default() };
        match kind {
            ElemKind::Panel => {
                e.w = 80;
                e.h = 48;
            }
            ElemKind::Text => {
                e.text = "Text".into();
                e.w = 60;
                e.h = 10;
                e.bg = 0;
                e.border = 0;
                e.color = rgba(255, 255, 255, 255);
            }
            ElemKind::Button => {
                e.text = "Button".into();
                e.w = 56;
                e.h = 14;
                e.close = true;
            }
            ElemKind::Picture => {
                e.sprite = "Gold".into();
                e.w = 16;
                e.h = 16;
                e.bg = 0;
                e.border = 0;
            }
            ElemKind::Bar => {
                e.w = 50;
                e.h = 6;
                e.color = rgba(224, 64, 80, 255);
                e.bg = rgba(40, 30, 50, 255);
                e.border = rgba(16, 12, 24, 255);
            }
            ElemKind::Hearts => {
                e.w = 40;
                e.h = 8;
                e.bg = 0;
                e.border = 0;
            }
            ElemKind::Player => {
                e.w = 32;
                e.h = 32;
                e.bg = 0;
                e.border = 0;
            }
            ElemKind::Items => {
                e.w = 100;
                e.h = 50;
                e.bg = 0;
                e.border = 0;
            }
        }
        e
    }
    pub fn label(&self) -> String {
        let t = self.text.lines().next().unwrap_or("").trim();
        if !self.name.is_empty() {
            format!("{} {}", self.kind.icon(), self.name)
        } else if !t.is_empty() && matches!(self.kind, ElemKind::Text | ElemKind::Button) {
            let t: String = t.chars().take(18).collect();
            format!("{} {}", self.kind.icon(), t)
        } else {
            format!("{} {}", self.kind.icon(), self.kind.name())
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Screen {
    pub name: String,
    pub kind: ScreenKind,
    /// Darken the game behind the menu.
    pub dim: bool,
    /// The B / Esc button closes this menu.
    pub b_closes: bool,
    pub elems: Vec<UiElem>,
    pub next_id: u32,
}

impl Default for Screen {
    fn default() -> Self {
        Screen { name: "New Screen".into(), kind: ScreenKind::Menu, dim: true, b_closes: true, elems: vec![], next_id: 1 }
    }
}

impl Screen {
    pub fn add(&mut self, mut e: UiElem) -> u32 {
        let id = self.next_id.max(self.elems.iter().map(|e| e.id).max().unwrap_or(0) + 1);
        self.next_id = id + 1;
        e.id = id;
        self.elems.push(e);
        id
    }
    pub fn elem(&self, id: u32) -> Option<&UiElem> {
        self.elems.iter().find(|e| e.id == id)
    }
    pub fn fix(&mut self) {
        let max = self.elems.iter().map(|e| e.id).max().unwrap_or(0);
        if self.next_id <= max {
            self.next_id = max + 1;
        }
        // Old files / duplicates: make ids unique.
        let mut seen = HashSet::new();
        for i in 0..self.elems.len() {
            if self.elems[i].id == 0 || !seen.insert(self.elems[i].id) {
                self.elems[i].id = self.next_id;
                self.next_id += 1;
                seen.insert(self.elems[i].id);
            }
        }
    }
}

/// A pause menu that works out of the box: items, Resume, Save, Quit.
pub fn default_pause(s: &Settings) -> Screen {
    let (vw, vh) = ((s.screen_w * TS) as i32, (s.screen_h * TS) as i32);
    let mut sc = Screen { name: "Pause".into(), ..Default::default() };
    let pw = (vw - 12).min(148);
    let ph = (vh - 12).min(130);
    let (px, py) = ((vw - pw) / 2, (vh - ph) / 2);
    sc.add(UiElem { x: px, y: py, w: pw, h: ph, ..UiElem::new(ElemKind::Panel, s) });
    sc.add(UiElem { name: "Title".into(), text: "PAUSED".into(), x: px + 6, y: py + 5, w: pw - 12, h: 10, color: s.dialog_border, align: Align::Left, ..UiElem::new(ElemKind::Text, s) });
    sc.add(UiElem { x: px + pw - 48, y: py + 6, w: 42, h: 8, ..UiElem::new(ElemKind::Hearts, s) });
    sc.add(UiElem { x: px + 4, y: py + 18, w: pw - 8, h: ph - 18 - 56, ..UiElem::new(ElemKind::Items, s) });
    // the player with their gear, next to the buttons
    sc.add(UiElem { x: px + 5, y: py + ph - 50, w: 40, h: 46, ..UiElem::new(ElemKind::Player, s) });
    let bw = pw - 56;
    let bx = px + 50;
    let by = py + ph - 50;
    sc.add(UiElem { text: "Resume".into(), x: bx, y: by, w: bw, h: 14, close: true, ..UiElem::new(ElemKind::Button, s) });
    sc.add(UiElem { text: "Save game".into(), x: bx, y: by + 16, w: bw, h: 14, close: false, acts: vec![Act::new(ActKind::Save, "")], ..UiElem::new(ElemKind::Button, s) });
    sc.add(UiElem { text: "Quit to title".into(), x: bx, y: by + 32, w: bw, h: 14, close: true, acts: vec![Act::new(ActKind::Title, "")], ..UiElem::new(ElemKind::Button, s) });
    sc
}

/// A little gold counter in the corner.
pub fn default_hud(s: &Settings) -> Screen {
    let vw = (s.screen_w * TS) as i32;
    let mut sc = Screen { name: "HUD".into(), kind: ScreenKind::Hud, dim: false, ..Default::default() };
    sc.add(UiElem { x: vw - 46, y: 2, w: 44, h: 14, bg: 0x201830d0, border: 0xf8f0d8ff, ..UiElem::new(ElemKind::Panel, s) });
    sc.add(UiElem { sprite: "Gold".into(), x: vw - 47, y: 1, w: 16, h: 16, ..UiElem::new(ElemKind::Picture, s) });
    sc.add(UiElem { name: "Gold".into(), text: "{item:Gold}".into(), x: vw - 31, y: 5, w: 27, h: 10, align: Align::Right, ..UiElem::new(ElemKind::Text, s) });
    if s.show_hearts {
        let hearts = (s.max_hp + 1) / 2;
        sc.add(UiElem { x: 3, y: 3, w: hearts * 9, h: 8, ..UiElem::new(ElemKind::Hearts, s) });
    }
    sc
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// What the screens can show (the game passes the real values; the editor
/// passes example values).
pub struct UiCtx<'a> {
    pub proj: &'a Project,
    pub hp: i32,
    pub max_hp: i32,
    /// attack, defense, level... (small letters)
    pub stats: Vec<(&'static str, f64)>,
    pub inventory: &'a [ItemStack],
    /// The gear the player has on.
    pub worn: &'a [String],
    pub vars: &'a HashMap<String, Var>,
    pub events: &'a HashSet<String>,
    pub map: &'a str,
    pub time: f64,
    /// Text changed by scripts with ui_text(): (element id) -> text.
    pub overrides: Option<&'a HashMap<u32, String>>,
}

impl UiCtx<'_> {
    fn var_text(&self, name: &str) -> String {
        match self.vars.get(name) {
            Some(Var::Num(n)) => {
                if n.fract() == 0.0 {
                    format!("{}", *n as i64)
                } else {
                    format!("{n:.1}")
                }
            }
            Some(Var::Bool(b)) => if *b { "yes".into() } else { "no".into() },
            Some(Var::Str(s)) => s.clone(),
            None => "0".into(),
        }
    }
    fn count(&self, item: &str) -> i64 {
        self.inventory.iter().filter(|i| i.name.eq_ignore_ascii_case(item)).map(|i| i.count).sum()
    }
    fn stat(&self, key: &str) -> Option<f64> {
        self.stats.iter().find(|s| s.0 == key).map(|s| s.1)
    }
    /// A value word: "hp", "max_hp", "level", "item:Gold", a number, or a memory name.
    pub fn value(&self, key: &str) -> f64 {
        let k = key.trim();
        if let Ok(n) = k.parse::<f64>() {
            return n;
        }
        match k.to_lowercase().as_str() {
            "hp" => return self.hp as f64,
            "max_hp" => return self.max_hp as f64,
            s => {
                if let Some(v) = self.stat(s) {
                    return v;
                }
            }
        }
        if let Some(item) = k.strip_prefix("item:") {
            return self.count(item.trim()) as f64;
        }
        match self.vars.get(k) {
            Some(Var::Num(n)) => *n,
            Some(Var::Bool(b)) => *b as i32 as f64,
            _ => 0.0,
        }
    }
    /// Replace {hp}, {max_hp}, {level}, {attack}..., {map}, {title}, {item:Name} and {memory} in text.
    pub fn fill(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(start) = rest.find('{') {
            out.push_str(&rest[..start]);
            let after = &rest[start + 1..];
            match after.find('}') {
                Some(end) => {
                    let key = after[..end].trim();
                    let v = match key.to_lowercase().as_str() {
                        "hp" => self.hp.to_string(),
                        "max_hp" => self.max_hp.to_string(),
                        "map" => self.map.to_string(),
                        "title" => self.proj.settings.title.clone(),
                        k => {
                            if let Some(v) = self.stat(k) {
                                crate::js::num((v * 10.0).round() / 10.0)
                            } else if let Some(item) = key.strip_prefix("item:") {
                                self.count(item.trim()).to_string()
                            } else {
                                self.var_text(key)
                            }
                        }
                    };
                    out.push_str(&v);
                    rest = &after[end + 1..];
                }
                None => {
                    out.push('{');
                    rest = after;
                }
            }
        }
        out.push_str(rest);
        out
    }
    pub fn cond(&self, c: &Cond) -> bool {
        if c.is_always() {
            return true;
        }
        let n = c.name.trim();
        let truthy = |v: Option<&Var>| match v {
            Some(Var::Bool(b)) => *b,
            Some(Var::Num(x)) => *x != 0.0,
            Some(Var::Str(s)) => !s.is_empty(),
            None => false,
        };
        match c.kind {
            CondKind::Always => true,
            CondKind::Event => self.events.contains(n),
            CondKind::NotEvent => !self.events.contains(n),
            CondKind::HasItem => self.count(n) > 0,
            CondKind::NoItem => self.count(n) <= 0,
            CondKind::Memory => truthy(self.vars.get(n)),
            CondKind::NotMemory => !truthy(self.vars.get(n)),
        }
    }
}

pub fn draw_box(fb: &mut Frame, x: i32, y: i32, w: i32, h: i32, bg: Color, border: Color) {
    if w <= 0 || h <= 0 {
        return;
    }
    let has_border = alpha(border) > 0;
    if alpha(bg) > 0 {
        if has_border {
            fb.fill_rect(x + 1, y + 1, w - 2, h - 2, bg);
        } else {
            fb.fill_rect(x, y, w, h, bg);
        }
    }
    if has_border {
        // Rounded corners: skip the four corner pixels.
        for xx in x + 1..x + w - 1 {
            fb.put(xx, y, border);
            fb.put(xx, y + h - 1, border);
        }
        for yy in y + 1..y + h - 1 {
            fb.put(x, yy, border);
            fb.put(x + w - 1, yy, border);
        }
        if alpha(bg) > 0 && w > 4 && h > 4 {
            let light = gfx::blend(bg, (border & 0xffffff00) | 0x40);
            for xx in x + 2..x + w - 2 {
                fb.put(xx, y + 2, light);
            }
        }
    }
}

/// Text at 1x or 2x size.
pub fn draw_text_scaled(fb: &mut Frame, x: i32, y: i32, text: &str, col: Color, scale: i32) {
    if scale <= 1 {
        gfx::draw_text(fb, x, y, text, col);
        return;
    }
    let tw = gfx::text_width(text).max(1);
    let mut tmp = Frame::new((tw + 2) as usize, 10);
    tmp.px.fill(0);
    gfx::draw_text(&mut tmp, 0, 0, text, 0xffffffff);
    for py in 0..tmp.h as i32 {
        for px in 0..tmp.w as i32 {
            if tmp.px[py as usize * tmp.w + px as usize] != 0 {
                fb.fill_rect(x + px * scale, y + py * scale, scale, scale, col);
            }
        }
    }
}

fn hearts(fb: &mut Frame, x0: i32, y: i32, hp: i32, max_hp: i32) {
    let mut x = x0;
    for h in 0..(max_hp + 1) / 2 {
        let v = hp - h * 2;
        let c = if v >= 2 { CH_HEART } else if v == 1 { CH_HEART_HALF } else { CH_HEART_EMPTY };
        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            gfx::draw_char(fb, x + dx, y + dy, CH_HEART, 0x201828ff);
        }
        gfx::draw_char(fb, x, y, CH_HEART, 0x5a3040ff);
        if c != CH_HEART_EMPTY {
            gfx::draw_char(fb, x, y, c, 0xf04858ff);
        }
        x += 7;
    }
}

fn blit_scaled(fb: &mut Frame, img: &Img, x: i32, y: i32, w: i32, h: i32) {
    if w <= 0 || h <= 0 || img.w == 0 || img.h == 0 {
        return;
    }
    if w as usize == img.w && h as usize == img.h {
        fb.blit(img, x, y, false);
        return;
    }
    for yy in 0..h {
        let sy = (yy as usize * img.h) / h as usize;
        for xx in 0..w {
            let sx = (xx as usize * img.w) / w as usize;
            let c = img.px[sy * img.w + sx];
            if alpha(c) > 0 {
                fb.put(x + xx, y + yy, c);
            }
        }
    }
}

/// Draw one screen. `sel` = the chosen button (drawn with the arrow).
pub fn draw_screen(fb: &mut Frame, cx: &UiCtx, sc: &Screen, sel: Option<u32>, dim: bool) {
    if dim && sc.dim && sc.kind == ScreenKind::Menu {
        fb.overlay(0x000000ff, 0.45);
    }
    for e in &sc.elems {
        if !cx.cond(&e.show_if) {
            continue;
        }
        draw_elem(fb, cx, e, sel);
    }
}

fn draw_elem(fb: &mut Frame, cx: &UiCtx, e: &UiElem, sel: Option<u32>) {
    let selected = sel == Some(e.id);
    let raw = cx.overrides.and_then(|o| o.get(&e.id)).unwrap_or(&e.text);
    match e.kind {
        ElemKind::Panel => draw_box(fb, e.x, e.y, e.w, e.h, e.bg, e.border),
        ElemKind::Text => {
            draw_box(fb, e.x, e.y, e.w, e.h, e.bg, e.border);
            let pad = if alpha(e.bg) > 0 || alpha(e.border) > 0 { 3 } else { 0 };
            text_block(fb, &cx.fill(raw), e.x + pad, e.y + if pad > 0 { 2 } else { 0 }, e.w - pad * 2, e.h, e.align, e.big, e.color);
        }
        ElemKind::Button => {
            let border = if selected { gfx::blend(e.border, 0xf8c84080) } else { e.border };
            draw_box(fb, e.x, e.y, e.w, e.h, e.bg, border);
            let label = cx.fill(raw);
            let scale = if e.big { 2 } else { 1 };
            let th = 8 * scale;
            let ty = e.y + (e.h - th) / 2;
            let arrow = 9;
            let tw = gfx::text_width(&label) * scale;
            let inner_x = e.x + 3 + arrow;
            let inner_w = e.w - 6 - arrow;
            let tx = match e.align {
                Align::Left => inner_x,
                Align::Center => inner_x + (inner_w - tw) / 2,
                Align::Right => inner_x + inner_w - tw,
            };
            draw_text_scaled(fb, tx, ty, &label, e.color, scale);
            if selected {
                gfx::draw_char(fb, e.x + 4, e.y + (e.h - 8) / 2, CH_ARROW_RIGHT, e.color);
            }
        }
        ElemKind::Picture => {
            draw_box(fb, e.x, e.y, e.w, e.h, e.bg, e.border);
            if let Some(si) = cx.proj.sprite_index(&e.sprite) {
                let s = &cx.proj.sprites[si];
                let f = if s.kind == SpriteKind::Object && s.fps > 0.0 && e.frame == 0 {
                    (cx.time * s.fps as f64) as usize % s.frames.len().max(1)
                } else {
                    e.frame.min(s.frames.len().saturating_sub(1))
                };
                if let Some(img) = s.frames.get(f) {
                    blit_scaled(fb, img, e.x, e.y, e.w, e.h);
                }
            }
        }
        ElemKind::Bar => {
            let v = cx.value(&e.value);
            let m = cx.value(&e.max).max(0.0001);
            let frac = (v / m).clamp(0.0, 1.0);
            draw_box(fb, e.x, e.y, e.w, e.h, e.bg, e.border);
            let inset = if alpha(e.border) > 0 { 1 } else { 0 };
            let fw = ((e.w - inset * 2) as f64 * frac).round() as i32;
            fb.fill_rect(e.x + inset, e.y + inset, fw, e.h - inset * 2, e.color);
        }
        ElemKind::Hearts => hearts(fb, e.x + 1, e.y, cx.hp, cx.max_hp),
        ElemKind::Items => {
            draw_box(fb, e.x, e.y, e.w, e.h, e.bg, e.border);
            let rows = (e.h / ROW).max(1) as usize;
            if cx.inventory.is_empty() {
                gfx::draw_text(fb, e.x + 4, e.y + 3, "(nothing yet)", 0x8888a0ff);
            }
            let top = list_top(e, cx, sel);
            for (i, it) in cx.inventory.iter().enumerate().skip(top).take(rows) {
                let y = e.y + 5 + (i - top) as i32 * ROW;
                if sel == Some(row_id(e, i)) {
                    fb.fill_rect(e.x, y - 4, e.w, ROW, 0xf8c84070);
                }
                // games with things to wear have a place for the tick in front
                let x = e.x + if cx.proj.items.iter().any(|i| i.kind.worn()) { 8 } else { 0 };
                if cx.worn.iter().any(|w| w.eq_ignore_ascii_case(&it.name)) {
                    tick(fb, e.x + 1, y);
                }
                let icon = crate::items::pic(cx.proj, &it.name);
                let mut tx = x + 4;
                if let Some(si) = icon {
                    let img = cx.proj.sprites[si].thumb();
                    fb.blit(img, x + 8 - img.w as i32 / 2, y + 4 - img.h as i32 / 2, false);
                    tx = x + 18;
                }
                let t = if it.count == 1 { it.name.clone() } else { format!("{} x{}", it.name, it.count) };
                gfx::draw_text(fb, tx, y, &shorten(&t, e.x + e.w - tx), e.color);
            }
            // more above or below
            if top > 0 {
                more(fb, e.x + e.w / 2, e.y - 1, -1, e.color);
            }
            if top + rows < cx.inventory.len() {
                more(fb, e.x + e.w / 2, e.y + rows as i32 * ROW + 2, 1, e.color);
            }
        }
        ElemKind::Player => {
            draw_box(fb, e.x, e.y, e.w, e.h, e.bg, e.border);
            if let Some(hero) = cx.proj.sprite_index(&cx.proj.settings.player_sprite).and_then(|i| cx.proj.sprites[i].frames.first()) {
                let img = crate::gear::dress(cx.proj, cx.worn, hero, 0, false);
                // whole dots only, feet at the bottom; there is always room for a hat
                let k = (e.w / img.w.max(32) as i32).min(e.h / img.h.max(32) as i32).max(1);
                let (w, h) = (img.w as i32 * k, img.h as i32 * k);
                blit_scaled(fb, &img, e.x + (e.w - w) / 2, e.y + e.h - h - if alpha(e.border) > 0 { 2 } else { 0 }, w, h);
            }
        }
    }
}

/// A small triangle: there is more up (-1) or down (1) there.
fn more(fb: &mut Frame, x: i32, y: i32, way: i32, col: Color) {
    for k in 0..3 {
        fb.fill_rect(x - 2 + k, y + way * k, 5 - 2 * k, 1, col);
    }
}

/// A name that is too long for its place ends with dots.
pub fn shorten(t: &str, w: i32) -> String {
    let mut s = t.to_string();
    while gfx::text_width(&s) > w && s.pop().is_some() {
        if gfx::text_width(&s) + gfx::text_width("..") <= w {
            return s.trim_end().to_string() + "..";
        }
    }
    s
}

/// The green tick of things the player has on.
pub fn tick(fb: &mut Frame, x: i32, y: i32) {
    const DOTS: [(i32, i32); 7] = [(0, 4), (1, 5), (2, 6), (3, 5), (4, 4), (5, 3), (6, 2)];
    for (dx, dy) in DOTS {
        fb.fill_rect(x + dx - 1, y + dy - 1, 3, 4, 0x183820ff);
    }
    for (dx, dy) in DOTS {
        fb.fill_rect(x + dx, y + dy, 1, 2, 0x58d068ff);
    }
}

#[allow(clippy::too_many_arguments)]
fn text_block(fb: &mut Frame, text: &str, x: i32, y: i32, w: i32, h: i32, align: Align, big: bool, col: Color) {
    let scale = if big { 2 } else { 1 };
    let mut lines = vec![];
    for para in text.split('\n') {
        lines.extend(gfx::wrap(para, (w / scale).max(8)));
    }
    let lh = 10 * scale;
    let max_lines = ((h.max(lh) + 2) / lh).max(1) as usize;
    for (i, l) in lines.iter().take(max_lines).enumerate() {
        let tw = gfx::text_width(l) * scale;
        let tx = match align {
            Align::Left => x,
            Align::Center => x + (w - tw) / 2,
            Align::Right => x + w - tw,
        };
        draw_text_scaled(fb, tx, y + i as i32 * lh, l, col, scale);
    }
}

// ---------------------------------------------------------------------------
// Buttons: choosing with the arrows or the mouse
// ---------------------------------------------------------------------------

/// Items in a list can be chosen like buttons. Each gets its own id: the list, and the place in the bag.
fn row_id(list: &UiElem, i: usize) -> u32 {
    (list.id << 16) + i as u32 + 1
}

/// How high a row of an item list is: one item picture.
pub const ROW: i32 = 16;

/// The item of such a row.
pub fn item_row(cx: &UiCtx, id: u32) -> Option<String> {
    let i = (id >> 16 > 0).then(|| (id & 0xffff) as usize)?.checked_sub(1)?;
    cx.inventory.get(i).map(|it| it.name.clone())
}

/// The first item a list shows: it scrolls so that the chosen one is in sight.
fn list_top(e: &UiElem, cx: &UiCtx, sel: Option<u32>) -> usize {
    let rows = (e.h / ROW).max(1) as usize;
    match sel {
        Some(id) if id >> 16 == e.id && id & 0xffff > 0 => ((id & 0xffff) as usize - 1).saturating_sub(rows / 2).min(cx.inventory.len().saturating_sub(rows)),
        _ => 0,
    }
}

/// Everything the player can choose on a screen. `sel` is what is chosen now (lists scroll to it).
pub fn buttons(sc: &Screen, cx: &UiCtx, sel: Option<u32>) -> Vec<UiElem> {
    let mut v = vec![];
    for e in sc.elems.iter().filter(|e| cx.cond(&e.show_if)) {
        match e.kind {
            ElemKind::Button => v.push(e.clone()),
            ElemKind::Items => {
                let top = list_top(e, cx, sel);
                for i in (0..cx.inventory.len()).skip(top).take((e.h / ROW).max(1) as usize) {
                    v.push(UiElem { id: row_id(e, i), y: e.y + 1 + (i - top) as i32 * ROW, h: ROW, ..e.clone() });
                }
            }
            _ => {}
        }
    }
    v
}

pub fn first_button(sc: &Screen, cx: &UiCtx) -> Option<u32> {
    let bs = buttons(sc, cx, None);
    bs.iter().find(|e| e.kind == ElemKind::Button).or(bs.first()).map(|e| e.id)
}

/// The nearest button in a direction (dx, dy).
pub fn nav(sc: &Screen, cx: &UiCtx, cur: Option<u32>, dx: i32, dy: i32) -> Option<u32> {
    // up and down in a list: the next item, also when it is out of sight
    if let Some((list, i)) = cur.filter(|id| id >> 16 > 0 && dy != 0).map(|id| (id >> 16, (id & 0xffff) as i32 - 1)) {
        let k = i + dy;
        if k >= 0 && (k as usize) < cx.inventory.len() {
            return Some((list << 16) + k as u32 + 1);
        }
    }
    let bs = buttons(sc, cx, cur);
    let Some(c) = cur.and_then(|id| bs.iter().find(|e| e.id == id)) else {
        return bs.first().map(|e| e.id);
    };
    let center = |e: &UiElem| (e.x as f32 + e.w as f32 / 2.0, e.y as f32 + e.h as f32 / 2.0);
    let (cx0, cy0) = center(c);
    let mut best: Option<(f32, u32)> = None;
    for b in &bs {
        if b.id == c.id || (b.id >> 16 > 0 && b.id >> 16 == c.id >> 16) {
            continue;
        }
        let (bx, by) = center(b);
        let (ddx, ddy) = (bx - cx0, by - cy0);
        let along = ddx * dx as f32 + ddy * dy as f32;
        if along <= 0.5 {
            continue;
        }
        let side = (ddx * dy as f32).abs() + (ddy * dx as f32).abs();
        let score = along + side * 2.0;
        if best.map(|(s, _)| score < s).unwrap_or(true) {
            best = Some((score, b.id));
        }
    }
    match best {
        Some((_, id)) => Some(id),
        None => {
            // Wrap around in a list: down from the last goes to the first.
            let idx = bs.iter().position(|e| e.id == c.id).unwrap_or(0);
            if dy > 0 && idx + 1 == bs.len() {
                bs.first().map(|e| e.id)
            } else if dy < 0 && idx == 0 {
                bs.last().map(|e| e.id)
            } else {
                Some(c.id)
            }
        }
    }
}

pub fn button_at(sc: &Screen, cx: &UiCtx, sel: Option<u32>, x: i32, y: i32) -> Option<u32> {
    buttons(sc, cx, sel).iter().rev().find(|e| x >= e.x && y >= e.y && x < e.x + e.w && y < e.y + e.h).map(|e| e.id)
}

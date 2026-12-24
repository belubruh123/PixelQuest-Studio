//! Scripts as blocks: colored sentences to drag together. The table of all blocks and the way
//! from code to blocks and back are in blocks.rs; here they are drawn and moved.

use super::{explain, stats_widgets, story_widgets as sw, *};
use crate::blocks::{self, def, sentence, Block, Def, Doc, Head, Shape, Top, Value, COMPARES, DEFS, G, K, MATHS, PROPS, WHENS};
use crate::cards;

/// Where a block is: [which "When", block, body, block, body, ..., block].
type Path = Vec<usize>;

/// What kind of script it is.
#[derive(Clone, PartialEq)]
pub struct Where {
    /// item weapon thing monster pot shutter player map game
    pub kind: &'static str,
    /// The function that lines without a function belong to.
    pub plain: &'static str,
    /// The first "When" of an empty script.
    pub first: &'static str,
    /// How "me" is called: "Slime".
    pub me: String,
    pub map: Option<usize>,
    pub id: egui::Id,
}

impl Where {
    /// Is there somebody the script belongs to?
    fn has_me(&self) -> bool {
        matches!(self.kind, "thing" | "monster" | "pot" | "shutter")
    }
    /// Does this block make sense here?
    fn fits(&self, d: &Def) -> bool {
        match d.id {
            "drop my" | "stay defeated" => self.kind == "monster" || self.kind == "pot" && d.id == "drop my",
            "door open" | "door close" => self.kind == "shutter",
            "smash" => matches!(self.kind, "pot" | "thing"),
            "chase" | "chase wobble" | "wander" | "stay" | "fly" | "circle home" | "sees" | "lined up" | "hit wall" => self.has_me() && !matches!(self.kind, "pot" | "shutter"),
            "in room" | "hurt player" | "hurt player with" | "spawn" | "mark" | "done" | "drop" | "drop list" => self.has_me(),
            _ => d.group != G::Moves || self.kind == "player",
        }
    }
    /// A new block, ready for this kind of script.
    fn new_block(&self, i: usize) -> Block {
        let mut b = Block::new(i);
        b.vals.iter_mut().for_each(|v| self.at_home(v));
        b
    }
    /// Items and the player have no "me".
    fn at_home(&self, v: &mut Value) {
        match v {
            Value::Var(n) if n == "me" && !self.has_me() => *n = "player".into(),
            Value::Part(d, w) => {
                if DEFS[*d].id == "prop" && !self.has_me() && w[0] == Value::Var("me".into()) {
                    *v = Value::Num(3.0);
                } else {
                    w.iter_mut().for_each(|v| self.at_home(v));
                }
            }
            _ => {}
        }
    }
}

enum Drag {
    Move(Path),
    New(Block),
}

enum Op {
    Delete(Path),
    Double(Path),
    Insert(Path, Block),
    Move(Path, Path),
    AddTop(Top),
    DeleteTop(usize),
}

/// A place between two blocks: (where, height, left edge).
type Gap = (Path, f32, f32);

#[derive(Default)]
pub struct BlocksUi {
    id: Option<egui::Id>,
    /// The blocks, and what the text was when they were read.
    doc: Option<(u64, Result<Doc, String>)>,
    pub sel: Option<Path>,
    drag: Option<Drag>,
    gaps: Vec<Gap>,
    op: Option<Op>,
    changed: bool,
    find: String,
    group: Option<G>,
    undo: Vec<String>,
    redo: Vec<String>,
    undo_t: f64,
    /// The toolbox: a block dropped there is thrown away.
    bin: Option<Rect>,
    /// Clicked in the toolbox.
    add: Option<Block>,
    /// The functions of the Game script, and of this one: (name, how many values).
    own: Vec<(String, usize)>,
}

/// What the drawing functions need.
struct Cx<'a> {
    proj: &'a Project,
    sh: &'a mut Shared,
    w: &'a Where,
    /// Only to look at.
    ro: bool,
}

const WHITE: Color32 = Color32::from_rgb(245, 246, 250);
const EMPTY: Color32 = Color32::from_rgb(255, 170, 90);
const HAT: Color32 = Color32::from_rgb(214, 168, 46);

fn hash(s: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

/// Darker, for a sentence inside of a sentence.
fn dark(c: Color32, k: f32) -> Color32 {
    Color32::from_rgb((c.r() as f32 * k) as u8, (c.g() as f32 * k) as u8, (c.b() as f32 * k) as u8)
}

fn list_at<'a>(doc: &'a mut Doc, p: &[usize]) -> Option<&'a mut Vec<Block>> {
    let mut v = &mut doc.tops.get_mut(*p.first()?)?.body;
    let mut r = &p[1..];
    while r.len() >= 2 {
        v = v.get_mut(r[0])?.bodies.get_mut(r[1])?;
        r = &r[2..];
    }
    Some(v)
}
fn block_at<'a>(doc: &'a mut Doc, p: &[usize]) -> Option<&'a mut Block> {
    let (last, list) = p.split_last()?;
    list_at(doc, list)?.get_mut(*last)
}
fn insert(doc: &mut Doc, p: &[usize], b: Block) {
    let Some((at, list)) = p.split_last() else { return };
    if let Some(v) = list_at(doc, list) {
        v.insert((*at).min(v.len()), b);
    }
}
/// Everything that was taken away leaves a hole first, so the other places stay where they are.
const HOLE: usize = usize::MAX;
fn fill_holes(v: &mut Vec<Block>) {
    v.retain(|b| b.def != HOLE);
    v.iter_mut().flat_map(|b| &mut b.bodies).for_each(fill_holes);
}

// ---------------------------------------------------------------------------
// Sentences as plain text
// ---------------------------------------------------------------------------

fn var_word(n: &str, w: &Where) -> String {
    match n {
        "me" => w.me.clone(),
        "player" => "the player".into(),
        "game" => "the game".into(),
        "item" => "this item".into(),
        "null" => "nothing".into(),
        n => n.into(),
    }
}
fn prop_word(p: &str) -> String {
    PROPS.iter().find(|x| x.0 == p).map(|x| x.1.to_string()).unwrap_or_else(|| crate::lua_to_js::snake(p).replace('_', " "))
}

/// A value in words.
fn words_of(v: &Value, w: &Where) -> String {
    match v {
        Value::Num(n) => crate::js::num(*n),
        Value::Text(t) if t.is_empty() => "…".into(),
        Value::Text(t) => t.clone(),
        Value::Mixed(t) => t.clone(),
        Value::Yes(b) => if *b { "yes" } else { "no" }.into(),
        Value::Var(n) => var_word(n, w),
        Value::List(l) => l.iter().map(|v| words_of(v, w)).collect::<Vec<_>>().join(", "),
        Value::Map(m) => m.iter().map(|(k, v)| format!("{k} {}", words_of(v, w))).collect::<Vec<_>>().join(", "),
        Value::Code(c) => c.clone(),
        Value::Part(d, v) => said(&DEFS[*d], v, w),
    }
}
fn said(d: &Def, vals: &[Value], w: &Where) -> String {
    sentence(d)
        .into_iter()
        .map(|(t, s)| match s {
            None => t.to_string(),
            Some(i) => vals.get(i).map(|v| slot_words(d.slots[i].kind, v, w)).unwrap_or_default(),
        })
        .collect()
}
/// The words of a slot: the operators and the parts of somebody have their own.
fn slot_words(k: K, v: &Value, w: &Where) -> String {
    match (k, v) {
        (K::Of, Value::Var(p)) => prop_word(p),
        (K::Math, Value::Var(o)) => MATHS.iter().find(|m| m.0 == o).map_or(o.clone(), |m| m.1.into()),
        (K::Compare, Value::Var(o)) => COMPARES.iter().find(|m| m.0 == o).map_or(o.clone(), |m| m.1.into()),
        (K::Look, Value::Var(n)) if n == "null" => "straight ahead".into(),
        _ => words_of(v, w),
    }
}
/// The whole sentence of a block.
pub fn block_words(b: &Block, w: &Where) -> String {
    match b.id() {
        "call" => format!("Do {}", words_of(&b.vals[0], w)),
        "code" => words_of(&b.vals[0], w),
        _ => said(&DEFS[b.def], &b.vals, w),
    }
}

// ---------------------------------------------------------------------------
// The script
// ---------------------------------------------------------------------------

impl BlocksUi {
    /// Can this script be shown as blocks? If not: why.
    pub fn open(&mut self, w: &Where, text: &str) -> Result<(), String> {
        if self.id != Some(w.id) {
            *self = BlocksUi { id: Some(w.id), find: std::mem::take(&mut self.find), group: self.group, bin: self.bin, ..Default::default() };
        }
        let h = hash(text);
        if self.doc.as_ref().map(|d| d.0) != Some(h) {
            self.doc = Some((h, Doc::open(text)));
            self.sel = None;
        }
        self.doc.as_ref().map_or(Ok(()), |d| d.1.as_ref().map(|_| ()).map_err(|e| e.clone()))
    }

    /// The block that is selected: (what it does, its JavaScript).
    pub fn about(&mut self) -> Option<(String, String)> {
        let p = self.sel.clone()?;
        let (_, Ok(doc)) = self.doc.as_mut()? else { return None };
        let b = block_at(doc, &p)?.clone();
        let help = DEFS[b.def].help.to_string();
        let mut one = b;
        one.note.clear();
        let code = Doc { card: String::new(), tops: vec![Top { note: String::new(), head: Head::Loose, body: vec![one] }] }.write();
        Some((help, code.lines().next().unwrap_or("").to_string()))
    }

    /// Show the script to change it. Gives back the new text. Call `open` first.
    pub fn show(&mut self, ui: &mut egui::Ui, proj: &Project, sh: &mut Shared, w: &Where, text: &str) -> Option<String> {
        let (_, Ok(mut doc)) = self.doc.take()? else { return None };
        self.changed = false;
        self.gaps.clear();
        self.own = own_functions(&doc, w, &proj.game_script);
        let mut cx = Cx { proj, sh, w, ro: false };

        // undo
        let typing = ui.ctx().memory(|m| m.focused().is_some());
        let (mut back, mut again) = (false, false);
        ui.horizontal_wrapped(|ui| {
            back = ui.add_enabled(!self.undo.is_empty(), egui::Button::new("↩ Undo")).on_hover_text(format!("{CTRL}+Z")).clicked();
            again = ui.add_enabled(!self.redo.is_empty(), egui::Button::new("↪ Redo")).on_hover_text(format!("{CTRL}+Y")).clicked();
            self.add_menu(ui, &cx);
            if let Some(b) = self.sel.clone().filter(|p| block_at(&mut doc, p).is_some()) {
                if ui.button("⎘ Copy it").on_hover_text("One more of the selected block").clicked() {
                    self.op = Some(Op::Double(b.clone()));
                }
                if ui.button("🗑 Delete it").on_hover_text("Or press Delete, or drop the block on the toolbox").clicked() {
                    self.op = Some(Op::Delete(b));
                }
            }
        });
        if !typing {
            ui.input(|i| {
                back |= i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::Z);
                again |= i.modifiers.command && (i.key_pressed(egui::Key::Y) || i.modifiers.shift && i.key_pressed(egui::Key::Z));
            });
            if let Some(p) = self.sel.clone().filter(|_| ui.input(super::delete_pressed)) {
                self.op = Some(Op::Delete(p));
            }
        }
        if back || again {
            let (from, to) = if back { (&mut self.undo, &mut self.redo) } else { (&mut self.redo, &mut self.undo) };
            if let Some(t) = from.pop() {
                to.push(text.to_string());
                self.doc = Some((hash(&t), Doc::open(&t)));
                self.sel = None;
                return Some(t);
            }
        }

        ui.add_space(4.0);
        self.tops(ui, &mut cx, &mut doc);
        self.dragging(ui, &cx, &doc);
        if let Some(b) = self.add.take() {
            let at = match self.sel.clone() {
                Some(mut p) if p.len() % 2 == 0 && block_at(&mut doc, &p).is_some() => {
                    if let Some(l) = p.last_mut() {
                        *l += 1;
                    }
                    p
                }
                _ => {
                    if doc.tops.is_empty() {
                        doc.tops.push(blocks::when(w.first, w.kind).map(new_top).unwrap_or(Top { note: String::new(), head: Head::When { name: w.first.into(), params: vec![] }, body: vec![] }));
                    }
                    let t = doc.tops.iter().rposition(|t| t.head != Head::Loose).unwrap_or(0);
                    vec![t, doc.tops[t].body.len()]
                }
            };
            self.op = Some(Op::Insert(at, b));
        }
        if let Some(op) = self.op.take() {
            self.changed = true;
            self.undo_t = 0.0;
            self.do_it(&mut doc, op, w);
        }
        if !self.changed {
            self.doc = Some((hash(text), Ok(doc)));
            return None;
        }
        let new = doc.write();
        let now = ui.input(|i| i.time);
        // letters that are typed one after another are one step
        if now - self.undo_t > 1.0 {
            self.undo.push(text.to_string());
            if self.undo.len() > 100 {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
        self.undo_t = now;
        self.doc = Some((hash(&new), Ok(doc)));
        (new != text).then_some(new)
    }

    /// The same blocks, only to look at.
    pub fn view(ui: &mut egui::Ui, proj: &Project, sh: &mut Shared, w: &Where, code: &str) -> bool {
        let Ok(mut doc) = Doc::open(code) else { return false };
        let mut me = BlocksUi { own: own_functions(&doc, w, &proj.game_script), ..Default::default() };
        let mut cx = Cx { proj, sh, w, ro: true };
        ui.push_id(("look", w.id), |ui| me.tops(ui, &mut cx, &mut doc));
        true
    }

    fn do_it(&mut self, doc: &mut Doc, op: Op, w: &Where) {
        match op {
            Op::Delete(p) => {
                if let Some(b) = block_at(doc, &p) {
                    b.def = HOLE;
                }
                self.sel = None;
            }
            Op::Double(mut p) => {
                if let Some(b) = block_at(doc, &p).cloned() {
                    if let Some(l) = p.last_mut() {
                        *l += 1;
                    }
                    insert(doc, &p, b);
                    self.sel = Some(p);
                }
            }
            Op::Insert(p, b) => {
                insert(doc, &p, b);
                self.sel = Some(p);
            }
            Op::Move(from, to) => {
                if to.starts_with(&from) {
                    return;
                }
                if let Some(b) = block_at(doc, &from) {
                    let mut b = std::mem::replace(b, Block { def: HOLE, ..Default::default() });
                    b.gap = false;
                    insert(doc, &to, b);
                }
                self.sel = None;
            }
            Op::AddTop(t) => {
                doc.sort_out(w.plain);
                doc.tops.push(t);
                self.sel = None;
            }
            Op::DeleteTop(t) => {
                doc.tops.remove(t);
                self.sel = None;
            }
        }
        doc.tops.iter_mut().for_each(|t| fill_holes(&mut t.body));
    }

    fn tops(&mut self, ui: &mut egui::Ui, cx: &mut Cx, doc: &mut Doc) {
        let mut names: Vec<String> = vec![];
        if cx.w.kind == "item" || cx.w.kind == "weapon" {
            names.push("item".into());
        }
        for t in doc.tops.iter().filter(|t| t.head == Head::Loose) {
            names.extend(t.body.iter().filter_map(blocks::names_in));
        }
        let has: Vec<String> = doc.tops.iter().filter_map(|t| if let Head::When { name, .. } = &t.head { Some(name.clone()) } else { None }).collect();
        // what lines outside of the functions mean
        let loose = if doc.tops.iter().any(|t| t.head == Head::Loose) {
            let plain = !has.iter().any(|h| h == cx.w.plain) && crate::js::compile(&doc.write(), crate::js::Mode::Plain(cx.w.plain)).is_ok_and(|c| c.functions.iter().any(|f| f == cx.w.plain));
            if plain { blocks::when(cx.w.plain, cx.w.kind).map_or("When it runs", |w| w.words) } else { "From the start" }
        } else {
            ""
        };
        for (t, top) in doc.tops.iter_mut().enumerate() {
            ui.push_id(("top", t), |ui| self.top(ui, cx, top, t, loose, &names));
            ui.add_space(12.0);
        }
        if cx.ro {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            for w in WHENS.iter().filter(|w| w.on.split(' ').any(|o| o == cx.w.kind) && !has.iter().any(|h| h == w.name)) {
                // only what is used often stands there as a button
                if matches!(w.name, "update" | "onEvent" | "leave") {
                    continue;
                }
                if ui.add(egui::Button::new(RichText::new(format!("+ {}", w.words)).color(Color32::BLACK)).fill(HAT)).on_hover_text("Then put blocks below it").clicked() {
                    self.op = Some(Op::AddTop(new_top(w)));
                }
            }
            ui.menu_button("+ More", |ui| {
                for w in WHENS.iter().filter(|w| w.on.split(' ').any(|o| o == cx.w.kind) && matches!(w.name, "update" | "onEvent" | "leave") && !has.iter().any(|h| h == w.name)) {
                    if ui.button(w.words).clicked() {
                        self.op = Some(Op::AddTop(new_top(w)));
                        ui.close_menu();
                    }
                }
                if ui.button("⭐ My own block").on_hover_text("A few blocks with a name. Then use that name as one block, as often as you like.").clicked() {
                    let mut n = 1;
                    while self.own.iter().any(|o| o.0 == format!("myBlock{n}")) {
                        n += 1;
                    }
                    self.op = Some(Op::AddTop(Top { note: String::new(), head: Head::When { name: format!("myBlock{n}"), params: vec![] }, body: vec![] }));
                    ui.close_menu();
                }
            });
        });
    }

    fn top(&mut self, ui: &mut egui::Ui, cx: &mut Cx, top: &mut Top, t: usize, loose: &str, names: &[String]) {
        let mut names = names.to_vec();
        if !top.note.trim().is_empty() {
            if cx.ro {
                ui.label(RichText::new(&top.note).italics().color(Color32::from_rgb(170, 176, 196)));
            } else {
                self.changed |= ui.add(egui::TextEdit::multiline(&mut top.note).desired_rows(1).desired_width(520.0).frame(false).text_color(Color32::from_rgb(170, 176, 196)).font(egui::FontId::proportional(13.0))).changed();
            }
        }
        let hat = match &top.head {
            Head::When { name, .. } if blocks::when(name, cx.w.kind).is_some() => HAT,
            Head::When { .. } => c32(G::Own.color()),
            Head::Loose => HAT,
        };
        egui::Frame::none().fill(hat).rounding(egui::Rounding { nw: 14.0, ne: 14.0, sw: 4.0, se: 4.0 }).inner_margin(egui::Margin::symmetric(10.0, 5.0)).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let big = |s: &str| RichText::new(s).strong().size(15.0).color(Color32::BLACK);
                match &mut top.head {
                    Head::Loose => {
                        ui.label(big(loose));
                    }
                    Head::When { name, params } => match blocks::when(name, cx.w.kind) {
                        Some(w) => {
                            ui.label(big(w.words));
                            for (k, (p, what)) in w.gives.iter().enumerate() {
                                match params.get(k) {
                                    Some(p) => {
                                        ui.label(RichText::new(format!(" {p} ")).strong().color(WHITE).background_color(c32(G::Memory.color())));
                                        ui.label(RichText::new(format!("= {what}")).size(12.5).color(Color32::BLACK));
                                    }
                                    None if !cx.ro && k == params.len() => {
                                        if ui.small_button(format!("+ {p}")).on_hover_text(format!("You can use {p} in the blocks below: {what}")).clicked() {
                                            params.push(p.to_string());
                                            self.changed = true;
                                        }
                                    }
                                    None => {}
                                }
                            }
                        }
                        None => {
                            ui.label(RichText::new("⭐ My own block:").strong().size(15.0).color(WHITE));
                            if cx.ro {
                                ui.label(RichText::new(name.as_str()).strong().color(WHITE));
                            } else if name_edit(ui, "own name", name) {
                                self.changed = true;
                            }
                            for (k, p) in params.iter_mut().enumerate() {
                                ui.label(RichText::new(if k == 0 { "with" } else { "and" }).color(WHITE));
                                if cx.ro {
                                    ui.label(RichText::new(p.as_str()).strong().color(WHITE));
                                } else if name_edit(ui, ("own value", k), p) {
                                    self.changed = true;
                                }
                            }
                            if !cx.ro && ui.small_button("+ value").on_hover_text("Something you tell it each time: a number, a text...").clicked() {
                                params.push(["a", "b", "c", "d", "e"].iter().find(|n| !params.iter().any(|p| p == **n)).unwrap_or(&"x").to_string());
                                self.changed = true;
                            }
                            if cx.w.kind == "game" {
                                ui.label(RichText::new("every script can use it").size(12.0).color(WHITE));
                            }
                        }
                    },
                }
                if !cx.ro {
                    ui.menu_button(RichText::new("⏷").color(Color32::BLACK), |ui| {
                        if ui.button("📝 Write a note above it").clicked() {
                            top.note = "My note".into();
                            self.changed = true;
                            ui.close_menu();
                        }
                        if ui.button("🗑 Delete all of this").clicked() {
                            self.op = Some(Op::DeleteTop(t));
                            ui.close_menu();
                        }
                    });
                }
            });
        });
        if let Head::When { params, .. } = &top.head {
            names.extend(params.iter().cloned());
        }
        let mut path = vec![t];
        self.inside(ui, cx, &mut top.body, &mut path, &mut names, hat);
    }

    /// The blocks inside of something, with its color on the left.
    fn inside(&mut self, ui: &mut egui::Ui, cx: &mut Cx, v: &mut Vec<Block>, path: &mut Path, names: &mut Vec<String>, col: Color32) {
        let bar = ui.painter().add(egui::Shape::Noop);
        let r = ui
            .horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.add_space(14.0);
                ui.vertical(|ui| self.list(ui, cx, v, path, names)).response.rect
            })
            .inner;
        let r = Rect::from_min_max(egui::pos2(r.left() - 14.0, r.top() - 4.0), egui::pos2(r.left() - 6.0, r.bottom() + 2.0));
        ui.painter().set(bar, egui::Shape::rect_filled(r, 3.0, col));
    }

    fn list(&mut self, ui: &mut egui::Ui, cx: &mut Cx, v: &mut Vec<Block>, path: &mut Path, names: &mut Vec<String>) {
        ui.spacing_mut().item_spacing.y = 3.0;
        let known = names.len();
        let x = ui.cursor().left();
        for (i, b) in v.iter_mut().enumerate() {
            path.push(i);
            if b.gap && i > 0 {
                ui.add_space(7.0);
            }
            self.gaps.push((path.clone(), ui.cursor().top() - 1.0, x));
            ui.push_id(i, |ui| self.block(ui, cx, b, path, names));
            names.extend(blocks::names_in(b));
            path.pop();
        }
        path.push(v.len());
        let y = ui.cursor().top();
        self.gaps.push((path.clone(), y - 1.0, x));
        path.pop();
        if v.is_empty() {
            let (r, _) = ui.allocate_exact_size(vec2(230.0, 24.0), egui::Sense::hover());
            if cx.ro {
                ui.painter().text(r.left_center() + vec2(8.0, 0.0), egui::Align2::LEFT_CENTER, "(nothing)", egui::FontId::proportional(12.5), Color32::from_gray(130));
            } else {
                ui.painter().rect_stroke(r.shrink(1.0), 5.0, egui::Stroke::new(1.0, Color32::from_gray(100)));
                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, "drop blocks here", egui::FontId::proportional(12.5), Color32::from_gray(150));
            }
        }
        names.truncate(known);
    }

    fn block(&mut self, ui: &mut egui::Ui, cx: &mut Cx, b: &mut Block, path: &mut Path, names: &mut Vec<String>) {
        let d = &DEFS[b.def];
        let moved = matches!(&self.drag, Some(Drag::Move(p)) if p == path);
        let sel = self.sel.as_ref() == Some(path);
        let mut col = c32(d.group.color());
        if d.id == "note" {
            col = Color32::from_rgb(92, 88, 60);
        }
        if moved {
            col = dark(col, 0.45);
        }
        let line = if sel { egui::Stroke::new(2.0, Color32::WHITE) } else { egui::Stroke::new(1.0, dark(col, 0.65)) };
        egui::Frame::none().fill(col).stroke(line).rounding(6.0).inner_margin(egui::Margin::symmetric(8.0, 4.0)).show(ui, |ui| {
            slot_style(ui);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                self.words(ui, cx, b, path, names, col);
            });
        });
        let mut inner = names.clone();
        if let ("each monster", Value::Var(n)) | ("count", Value::Var(n)) = (d.id, b.vals.first().unwrap_or(&Value::Yes(true))) {
            inner.push(n.clone());
        }
        if let ("each", Some(Value::Var(n))) = (d.id, b.vals.get(1)) {
            inner.push(n.clone());
        }
        let n = b.bodies.len();
        for k in 0..n {
            if k == 1 {
                if b.bodies[1].is_empty() && (cx.ro || !sel && self.drag.is_none()) {
                    continue; // nothing there, and nobody needs it now
                }
                egui::Frame::none().fill(col).rounding(6.0).inner_margin(egui::Margin::symmetric(8.0, 2.0)).show(ui, |ui| {
                    self.word(ui, cx, "Otherwise", "", path, None);
                });
            }
            path.push(k);
            self.inside(ui, cx, &mut b.bodies[k], path, &mut inner, col);
            path.pop();
        }
        if n > 0 {
            let (r, _) = ui.allocate_exact_size(vec2(90.0, 5.0), egui::Sense::hover());
            ui.painter().rect_filled(r, 3.0, col);
        }
    }

    /// Words of a sentence: here a block is grabbed.
    fn word(&mut self, ui: &mut egui::Ui, cx: &Cx, t: &str, help: &str, path: &Path, bg: Option<Color32>) {
        let mut text = RichText::new(t).color(WHITE);
        if let Some(bg) = bg {
            text = text.background_color(bg);
        }
        if cx.ro {
            let r = ui.add(egui::Label::new(text).selectable(false));
            if !help.is_empty() {
                r.on_hover_text(help);
            }
            return;
        }
        let r = ui.add(egui::Label::new(text).selectable(false).sense(egui::Sense::click_and_drag())).on_hover_cursor(egui::CursorIcon::Grab);
        if r.drag_started() {
            self.drag = Some(Drag::Move(path.clone()));
        }
        if r.clicked() {
            self.sel = Some(path.clone());
        }
        r.context_menu(|ui| {
            if ui.button("⎘ One more of it").clicked() {
                self.op = Some(Op::Double(path.clone()));
                ui.close_menu();
            }
            if ui.button("🗑 Delete").clicked() {
                self.op = Some(Op::Delete(path.clone()));
                ui.close_menu();
            }
        });
        if !help.is_empty() {
            r.on_hover_text(help);
        }
    }

    fn words(&mut self, ui: &mut egui::Ui, cx: &mut Cx, b: &mut Block, path: &Path, names: &[String], col: Color32) {
        let d = &DEFS[b.def];
        match d.id {
            "note" | "code" => {
                let note = d.id == "note";
                self.word(ui, cx, if note { "📝" } else { "{ }" }, if note { d.help } else { "JavaScript. There is no block for this line, so it is shown as it is." }, path, None);
                let Value::Var(t) = &mut b.vals[0] else { return };
                if cx.ro {
                    let mut text = RichText::new(t.as_str()).color(if note { Color32::from_rgb(236, 230, 190) } else { WHITE });
                    if !note {
                        text = text.monospace();
                    }
                    ui.label(text);
                    return;
                }
                let font = if note { egui::FontId::proportional(13.5) } else { egui::FontId::monospace(13.0) };
                let width = text_width(ui, t, font.clone()).clamp(120.0, 460.0);
                self.changed |= ui.add(egui::TextEdit::multiline(t).font(font).desired_rows(1).desired_width(width).text_color(if note { Color32::from_rgb(236, 230, 190) } else { WHITE })).changed();
            }
            "call" => {
                self.word(ui, cx, "Do", d.help, path, None);
                let name = if let Value::Var(n) = &b.vals[0] { n.clone() } else { String::new() };
                if cx.ro {
                    self.word(ui, cx, &name, "", path, Some(dark(col, 0.6)));
                } else {
                    ui.menu_button(RichText::new(format!("{} ⏷", if name.is_empty() { "(choose)" } else { &name })).strong(), |ui| {
                        for (n, k) in self.own.clone() {
                            if ui.button(&n).clicked() {
                                b.vals = std::iter::once(Value::Var(n)).chain((0..k).map(|_| Value::Num(1.0))).collect();
                                self.changed = true;
                                ui.close_menu();
                            }
                        }
                    });
                    // it got one more value since
                    let want = self.own.iter().find(|o| o.0 == name).map_or(0, |o| o.1) + 1;
                    if want > b.vals.len() && !name.is_empty() {
                        b.vals.resize(want, Value::Num(1.0));
                        self.changed = true;
                    }
                }
                for k in 1..b.vals.len() {
                    self.word(ui, cx, if k == 1 { "with" } else { "and" }, "", path, None);
                    ui.push_id(("arg", k), |ui| self.slot(ui, cx, K::Any, &mut b.vals[k], names, path, col, None));
                }
            }
            _ => self.fill(ui, cx, b.def, &mut b.vals, names, path, col, None),
        }
        if !b.note.is_empty() {
            ui.label(RichText::new(format!("📝 {}", b.note)).size(12.0).italics().color(Color32::from_rgb(236, 230, 190)));
        }
    }

    /// The sentence of the table with its places. `bg`: it is inside of another sentence.
    #[allow(clippy::too_many_arguments)]
    fn fill(&mut self, ui: &mut egui::Ui, cx: &mut Cx, di: usize, vals: &mut Vec<Value>, names: &[String], path: &Path, col: Color32, bg: Option<Color32>) {
        let d = &DEFS[di];
        let map = match (d.id, vals.first()) {
            ("go map", Some(Value::Text(m))) => cx.proj.map_index(m),
            _ => cx.w.map,
        };
        let me = matches!(vals.first(), Some(Value::Var(n)) if n == "me");
        for (t, s) in sentence(d) {
            match s {
                None => self.word(ui, cx, t.trim(), d.help, path, bg),
                Some(i) => {
                    if let Some(v) = vals.get_mut(i) {
                        ui.push_id(("slot", i), |ui| self.slot(ui, cx, d.slots[i].kind, v, names, path, bg.unwrap_or(col), map));
                        // what the number means
                        if let Some(t) = meaning(cx, d, d.slots[i].kind, v, me) {
                            ui.label(RichText::new(t).size(12.0).color(Color32::from_rgb(255, 214, 214)));
                        }
                    }
                }
            }
        }
    }

    /// One place of a sentence. `map`: the map its spots and people are on.
    #[allow(clippy::too_many_arguments)]
    fn slot(&mut self, ui: &mut egui::Ui, cx: &mut Cx, k: K, v: &mut Value, names: &[String], path: &Path, col: Color32, map: Option<usize>) {
        if k == K::Hidden {
            return;
        }
        // a sentence inside of the sentence
        if let Value::Part(d, vals) = v {
            let di = *d;
            if DEFS[di].id != "find" {
                let bg = if DEFS[di].group == G::Flow { dark(col, 0.72) } else { dark(c32(DEFS[di].group.color()), 0.72) };
                let wide = matches!(DEFS[di].id, "and" | "or" | "math" | "compare" | "not") && !matches!(k, K::Yes);
                if wide {
                    self.word(ui, cx, "(", "", path, Some(bg));
                }
                self.fill(ui, cx, di, vals, names, path, bg, Some(bg));
                if wide {
                    self.word(ui, cx, ")", "", path, Some(bg));
                }
                self.other(ui, cx, k, v, names, map);
                return;
            }
        }
        if cx.ro {
            let t = slot_words(k, v, cx.w);
            let empty = t.is_empty() || t == "…";
            ui.add(egui::Label::new(RichText::new(format!(" {t} ")).strong().color(if empty { EMPTY } else { WHITE }).background_color(dark(col, 0.55))).selectable(false));
            return;
        }
        let mut changed = false;
        let mut menu = false;
        match k {
            // ---- chosen from a list
            K::Who | K::Place | K::Look | K::List => {
                let empty = matches!(v, Value::Text(t) if t.is_empty()) || matches!(v, Value::Part(_, w) if w[0] == Value::Text(String::new()));
                let t = match &*v {
                    Value::Text(t) if k == K::Place && !empty => format!("📍 {t}"),
                    v => slot_words(k, v, cx.w),
                };
                let t = if empty { RichText::new("choose ⏷").color(EMPTY) } else { RichText::new(format!("{t} ⏷")).strong() };
                ui.menu_button(t, |ui| changed |= who_menu(ui, cx, k, v, names, map));
            }
            K::Var => {
                let t = match &*v {
                    Value::Var(n) if n.is_empty() => RichText::new("choose ⏷").color(EMPTY),
                    v => RichText::new(format!("{} ⏷", words_of(v, cx.w))).strong(),
                };
                ui.menu_button(t, |ui| changed |= var_menu(ui, cx, v, names));
            }
            K::Of | K::Math | K::Compare => {
                let Value::Var(n) = v else { return };
                let all: Vec<(&str, &str)> = match k {
                    K::Math => MATHS.to_vec(),
                    K::Compare => COMPARES.to_vec(),
                    _ => PROPS.iter().map(|p| (p.0, p.1)).collect(),
                };
                let now = slot_words(k, &Value::Var(n.clone()), cx.w);
                egui::ComboBox::from_id_salt("choice").selected_text(now).height(320.0).width(24.0).show_ui(ui, |ui| {
                    for (code, word) in all {
                        if ui.selectable_label(n == code, word).clicked() {
                            *n = code.to_string();
                            changed = true;
                        }
                    }
                });
            }
            K::Name => {
                let Value::Var(n) = v else { return };
                changed |= name_edit(ui, "name", n);
            }
            _ => {
                menu = !matches!(k, K::Effects | K::Drops | K::Items | K::Texts | K::Song | K::Sky | K::Emote | K::Anim | K::Scene | K::Screen | K::Dialog | K::Map);
                changed |= self.plain(ui, cx, k, v, map, &mut menu);
            }
        }
        if menu {
            self.other(ui, cx, k, v, names, map);
        }
        self.changed |= changed;
    }

    /// Something that is typed or picked: a number, a text, an item...
    fn plain(&mut self, ui: &mut egui::Ui, cx: &mut Cx, k: K, v: &mut Value, map: Option<usize>, menu: &mut bool) -> bool {
        let mut changed = false;
        match (k, &mut *v) {
            (_, Value::Num(n)) => {
                let d = egui::DragValue::new(n).custom_formatter(|n, _| crate::js::num(n));
                let d = match k {
                    K::Health => d.range(0.0..=999.0).speed(0.05).max_decimals(0),
                    K::Percent => d.range(0.0..=100.0).speed(0.3).max_decimals(0).suffix(" %"),
                    K::Seconds => d.range(0.0..=999.0).speed(0.03).max_decimals(2),
                    K::Steps => d.range(0.0..=99.0).speed(0.05).max_decimals(0),
                    K::Speed => d.range(0.0..=20.0).speed(0.02).max_decimals(1),
                    _ => d.speed(0.05).max_decimals(3),
                };
                changed |= ui.add(d).on_hover_text("Drag to the left or right, or click and type").changed();
            }
            (_, Value::Yes(b)) => {
                egui::ComboBox::from_id_salt("yes").selected_text(if *b { "yes" } else { "no" }).width(24.0).show_ui(ui, |ui| {
                    changed |= ui.selectable_value(b, true, "yes").changed();
                    changed |= ui.selectable_value(b, false, "no").changed();
                });
            }
            (_, Value::Var(n)) => {
                ui.label(RichText::new(format!(" {} ", var_word(n, cx.w))).strong().color(WHITE).background_color(dark(c32(G::Memory.color()), 0.8)));
                *menu = true;
            }
            (_, Value::Code(c)) => {
                let width = text_width(ui, c, egui::FontId::monospace(13.0)).clamp(40.0, 420.0);
                changed |= ui.add(egui::TextEdit::singleline(c).font(egui::FontId::monospace(13.0)).desired_width(width).hint_text("code")).on_hover_text("JavaScript").changed();
                *menu = true;
            }
            (K::Item, Value::Text(t)) => changed |= item_field(ui, "item", t, cx.proj, &cx.sh.tex),
            (K::Sound, Value::Text(t)) => changed |= sw::sound_picker(ui, "sound", t, cx.sh),
            (K::Song, Value::Text(t)) => changed |= song_picker(ui, "song", t, cx.proj),
            (K::Pic, Value::Text(t)) => changed |= sprite_picker(ui, "pic", t, cx.proj, &cx.sh.tex, false),
            (K::Event, Value::Text(t)) => changed |= sw::event_field(ui, "event", t, cx.proj),
            (K::Dialog, Value::Text(t)) => changed |= sw::dialog_picker(ui, "dialog", t, cx.proj, cx.sh),
            (K::Scene, Value::Text(t)) => changed |= sw::scene_picker(ui, "scene", t, cx.proj, cx.sh),
            (K::Screen, Value::Text(t)) => changed |= sw::screen_picker(ui, "screen", t, cx.proj, cx.sh, "(choose a screen)"),
            (K::Map, Value::Text(t)) => changed |= map_picker(ui, "map", t, cx.proj),
            (K::Spot, Value::Text(t)) => {
                let spots: Vec<String> = map.and_then(|m| cx.proj.maps.get(m)).map(|m| m.spots.iter().map(|s| s.name.clone()).collect()).unwrap_or_default();
                changed |= pick(ui, "spot", t, &spots, "📍 ", "No spots on that map yet. Make one with the Spots tool in the Map tab.");
            }
            (K::Dir, Value::Text(t)) => {
                for d in Dir::ALL {
                    if ui.selectable_label(t == d.name(), d.arrow()).on_hover_text(d.name()).clicked() {
                        *t = d.name().to_string();
                        changed = true;
                    }
                }
            }
            (K::Effect, Value::Text(t)) => {
                egui::ComboBox::from_id_salt("effect").selected_text(RichText::new(t.as_str()).strong()).width(40.0).show_ui(ui, |ui| {
                    for (n, what, c) in cards::EFFECTS {
                        if ui.selectable_label(t == n, RichText::new(n).color(c32(c))).on_hover_text(what).clicked() {
                            *t = n.into();
                            changed = true;
                        }
                    }
                });
            }
            (K::Emote, Value::Text(t)) => changed |= words_combo(ui, "emote", t, &["!", "?", "heart", "music", "angry", "..."]),
            (K::Anim, Value::Text(t)) => {
                let names: Vec<String> = crate::anim::Loop::ALL.iter().map(|l| l.name().to_lowercase()).collect();
                let names: Vec<&str> = names.iter().map(|n| n.as_str()).collect();
                changed |= words_combo(ui, "anim", t, &names);
            }
            (K::Sky, Value::Text(t)) => {
                let mut names: Vec<String> = crate::anim::Weather::ALL.iter().map(|l| l.name().to_lowercase()).collect();
                names.extend(crate::anim::Light::ALL.iter().map(|l| l.name().to_lowercase()));
                let names: Vec<&str> = names.iter().map(|n| n.as_str()).collect();
                changed |= words_combo(ui, "sky", t, &names);
            }
            (K::Monster, Value::Text(t)) => changed |= object_combo(ui, cx, t, None),
            (K::Effects, Value::Map(m)) => {
                let mut s = cards::effects_text(&m.iter().map(|(n, v)| (n.clone(), if let Value::Num(n) = v { *n } else { 3.0 })).collect::<Vec<_>>());
                if stats_widgets::effects(ui, "effects", &mut s) {
                    *m = cards::parse_effects(&s).into_iter().map(|(n, s)| (n, Value::Num(s))).collect();
                    changed = true;
                }
            }
            (K::Drops, Value::Map(m)) => {
                let one = |v: &Value| match v {
                    Value::Num(n) => (*n, 1),
                    Value::List(l) => match &l[..] {
                        [Value::Num(a), Value::Num(b)] => (*a, *b as i64),
                        _ => (100.0, 1),
                    },
                    _ => (100.0, 1),
                };
                let mut s = cards::drops_text(&m.iter().map(|(n, v)| cards::Drop { item: n.clone(), chance: one(v).0, count: one(v).1 }).collect::<Vec<_>>());
                ui.vertical(|ui| {
                    if stats_widgets::drops(ui, "drops", &mut s, cx.proj, &cx.sh.tex) {
                        *m = cards::parse_drops(&s).into_iter().map(|d| (d.item, if d.count > 1 { Value::List(vec![Value::Num(d.chance), Value::Num(d.count as f64)]) } else { Value::Num(d.chance) })).collect();
                        changed = true;
                    }
                });
            }
            (_, Value::List(l)) => {
                let mut gone = None;
                let items = k == K::Items;
                for (i, v) in l.iter_mut().enumerate() {
                    ui.push_id(("list", i), |ui| {
                        let mut no = false;
                        changed |= self.plain(ui, cx, if items { K::Item } else { K::Text }, v, map, &mut no);
                    });
                    if ui.small_button("✖").on_hover_text("Take it off the list").clicked() {
                        gone = Some(i);
                    }
                }
                if let Some(i) = gone {
                    l.remove(i);
                    changed = true;
                }
                if ui.small_button("+").on_hover_text("One more").clicked() {
                    l.push(Value::Text(if items { "Apple".into() } else { "Text".into() }));
                    changed = true;
                }
            }
            (_, Value::Text(t)) => changed |= text_edit(ui, t, false),
            (_, Value::Mixed(t)) => {
                changed |= text_edit(ui, t, true);
                *menu = true;
            }
            (_, v) => {
                ui.label(RichText::new(words_of(v, cx.w)).color(WHITE));
            }
        }
        changed
    }

    /// The small arrow behind a place: put something else there.
    fn other(&mut self, ui: &mut egui::Ui, cx: &mut Cx, k: K, v: &mut Value, names: &[String], map: Option<usize>) {
        if cx.ro {
            return;
        }
        let mut new = None;
        let r = ui.menu_button(RichText::new("…").size(12.0), |ui| {
            egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                ui.set_min_width(250.0);
                let w = cx.w;
                let mut entry = |ui: &mut egui::Ui, t: String, help: &str, x: Value| {
                    let mut r = ui.add(egui::Button::new(t).wrap_mode(egui::TextWrapMode::Extend).frame(false));
                    if !help.is_empty() {
                        r = r.on_hover_text(help);
                    }
                    if r.clicked() {
                        new = Some(x);
                        ui.close_menu();
                    }
                };
                let number = matches!(k, K::Num | K::Health | K::Percent | K::Seconds | K::Steps | K::Speed);
                let part = |id: &str| {
                    let mut v = blocks::part(id);
                    w.at_home(&mut v);
                    v
                };
                if number || k == K::Any {
                    entry(ui, "a number".into(), "", Value::Num(1.0));
                }
                if matches!(k, K::Text | K::Any) {
                    entry(ui, "a text".into(), "", Value::Text("Hello".into()));
                    if let Value::Text(t) | Value::Mixed(t) = &*v {
                        for (what, code) in [("the player's gold", "player.gold"), ("the player's health", "player.health")] {
                            entry(ui, format!("this text + {what}"), "Puts a value into the text", Value::Mixed(format!("{t} ${{{code}}}")));
                        }
                        for n in names.iter().filter(|n| *n != "item") {
                            entry(ui, format!("this text + {n}"), "Puts a value into the text", Value::Mixed(format!("{t} ${{{n}}}")));
                        }
                    }
                }
                if matches!(k, K::Item) {
                    entry(ui, "an item from the list".into(), "", Value::Text("Apple".into()));
                }
                if matches!(k, K::Sound | K::Pic | K::Event | K::Monster | K::Spot | K::Effect | K::Dir) && !matches!(v, Value::Text(_)) {
                    entry(ui, "one from the list".into(), "", blocks::value_of(if k == K::Dir { "\"up\"" } else if k == K::Effect { "\"fast\"" } else { "\"\"" }));
                }
                // own names, and what the "When" gives
                if !names.is_empty() {
                    section(ui, "Values you have here");
                    for n in names {
                        match n.as_str() {
                            "item" if k == K::Item => entry(ui, "this item".into(), "", Value::Var(n.clone())),
                            "item" if matches!(k, K::Text | K::Any) => {
                                entry(ui, "the name of this item".into(), "", blocks::value_of("item.name"));
                                entry(ui, "the text of this item".into(), "", blocks::value_of("item.text"));
                            }
                            "item" if k == K::Health => entry(ui, "how much this item heals".into(), "", blocks::value_of("item.heals")),
                            "item" => {}
                            _ => entry(ui, n.clone(), "", Value::Var(n.clone())),
                        }
                    }
                }
                if k == K::Yes {
                    section(ui, "Is it true?");
                    for (i, d) in DEFS.iter().enumerate().filter(|(_, d)| d.shape == Shape::Yes && w.fits(d) && !matches!(d.id, "and" | "or" | "not")) {
                        let mut p = Value::Part(i, blocks::Block::new(i).vals);
                        w.at_home(&mut p);
                        entry(ui, format!("{}?", words_of(&p, w)), d.help, p);
                    }
                    section(ui, "Put together");
                    let more = part("chance");
                    entry(ui, "this, and also...".into(), "Both have to be true", Value::Part(def("and"), vec![v.clone(), more.clone()]));
                    entry(ui, "this, or...".into(), "One of them is enough", Value::Part(def("or"), vec![v.clone(), more]));
                    match &*v {
                        Value::Part(d, w) if DEFS[*d].id == "not" => entry(ui, "without \"not\"".into(), "", w[0].clone()),
                        Value::Part(d, w) if matches!(DEFS[*d].id, "and" | "or") => {
                            entry(ui, "only the first one".into(), "", w[0].clone());
                            entry(ui, "only the last one".into(), "", w[1].clone());
                        }
                        v => entry(ui, "not this".into(), "Yes becomes no", Value::Part(def("not"), vec![v.clone()])),
                    }
                }
                if number || matches!(k, K::Any | K::Text) {
                    section(ui, "About the player");
                    for (p, word, on) in PROPS.iter().filter(|p| p.2 != "me" && p.0.len() > 1 && p.0 != "length") {
                        let _ = on;
                        entry(ui, format!("the player's {word}"), "", Value::Part(def("prop"), vec![Value::Var("player".into()), Value::Var(p.to_string())]));
                    }
                    entry(ui, "how many of an item the player has".into(), "", part("count of"));
                    if w.has_me() {
                        section(ui, &format!("About {}", w.me));
                        for (p, word, _) in PROPS.iter().filter(|p| p.2 != "player" && p.0.len() > 1 && p.0 != "length" && (p.0 != "name" || k != K::Num)) {
                            entry(ui, format!("{}'s {word}", w.me), "", Value::Part(def("prop"), vec![Value::Var("me".into()), Value::Var(p.to_string())]));
                        }
                    }
                    section(ui, "Counting");
                    entry(ui, "a random number".into(), "Another one each time", part("random"));
                    entry(ui, "this + something".into(), "Plus, minus, times...", Value::Part(def("math"), vec![v.clone(), Value::Var("+".into()), Value::Num(1.0)]));
                }
                if matches!(k, K::Any | K::Text) {
                    entry(ui, "the answer to a question".into(), "The player chooses one", part("ask which"));
                    entry(ui, "a random one of...".into(), "", part("random of"));
                }
                if k == K::Any {
                    section(ui, "Yes or no");
                    entry(ui, "yes".into(), "", Value::Yes(true));
                    entry(ui, "no".into(), "", Value::Yes(false));
                    entry(ui, "is something true?".into(), "Has the player a key? Did something happen?", part("has"));
                    section(ui, "Somebody");
                    entry(ui, "somebody on this map".into(), "", part("find"));
                }
                if cx.sh.advanced || matches!(v, Value::Code(_)) {
                    section(ui, "JavaScript");
                    entry(ui, "write it as code".into(), "", Value::Code(v.code()));
                }
                let _ = map;
            });
        });
        r.response.on_hover_text("Something else here: a value of the player, a memory, a calculation...");
        if let Some(x) = new {
            *v = x;
            self.changed = true;
        }
    }

    // -----------------------------------------------------------------------
    // Dragging
    // -----------------------------------------------------------------------

    fn dragging(&mut self, ui: &mut egui::Ui, cx: &Cx, doc: &Doc) {
        let Some(drag) = &self.drag else { return };
        let (down, released) = ui.input(|i| (i.pointer.any_down(), i.pointer.any_released()));
        let Some(p) = ui.ctx().pointer_latest_pos() else { return };
        let see = ui.clip_rect();
        let from = if let Drag::Move(p) = drag { Some(p.clone()) } else { None };
        // the nearest place between two blocks, not inside of the block itself
        let ok = |g: &&Gap| from.as_ref().map_or(true, |f| !g.0.starts_with(f) || g.0 == *f);
        let far = |g: &Gap| (g.1 - p.y).abs() + if g.2 > p.x + 10.0 { (g.2 - p.x) * 0.6 } else { (p.x - g.2).min(60.0) * 0.02 };
        let best = self.gaps.iter().filter(ok).min_by(|a, b| far(a).total_cmp(&far(b))).cloned().filter(|_| see.expand(20.0).contains(p));
        let bin = self.bin.is_some_and(|b| b.contains(p));
        let words = match drag {
            Drag::Move(p) => {
                let mut d = doc.clone();
                block_at(&mut d, p).map(|b| (block_words(b, cx.w), DEFS[b.def].group.color())).unwrap_or_default()
            }
            Drag::New(b) => (block_words(b, cx.w), DEFS[b.def].group.color()),
        };
        let top = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("block drag")));
        if let (Some(g), false) = (&best, bin) {
            let r = Rect::from_min_size(egui::pos2(g.2, g.1 - 2.0), vec2(260.0, 5.0));
            top.rect_filled(r, 2.0, Color32::WHITE);
            top.circle_filled(r.left_center(), 5.0, Color32::WHITE);
        }
        let text = if bin && from.is_some() { "🗑 Throw it away".to_string() } else { words.0.chars().take(60).collect() };
        let g = top.layout_no_wrap(text, egui::FontId::proportional(14.0), WHITE);
        let r = Rect::from_min_size(p + vec2(12.0, 6.0), g.size() + vec2(18.0, 10.0));
        top.rect(r, 6.0, if bin && from.is_some() { Color32::from_rgb(150, 50, 50) } else { c32(words.1) }, egui::Stroke::new(1.0, Color32::WHITE));
        top.galley(r.min + vec2(9.0, 5.0), g, WHITE);
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        ui.ctx().request_repaint();
        // near the edge the script moves along
        if p.y < see.top() + 30.0 {
            ui.scroll_with_delta(vec2(0.0, 8.0));
        } else if p.y > see.bottom() - 30.0 {
            ui.scroll_with_delta(vec2(0.0, -8.0));
        }
        if released || !down {
            let drag = self.drag.take();
            match (drag, best) {
                (Some(Drag::Move(f)), _) if bin => self.op = Some(Op::Delete(f)),
                (Some(Drag::Move(f)), Some(g)) => {
                    // dropped where it was already
                    let mut next = f.clone();
                    if let Some(l) = next.last_mut() {
                        *l += 1;
                    }
                    if g.0 != f && g.0 != next {
                        self.op = Some(Op::Move(f, g.0));
                    }
                }
                (Some(Drag::New(b)), Some(g)) if !bin => self.op = Some(Op::Insert(g.0, b)),
                (Some(Drag::New(b)), None) if !bin && doc.tops.is_empty() => self.add = Some(b),
                _ => {}
            }
        }
    }

    // -----------------------------------------------------------------------
    // The toolbox
    // -----------------------------------------------------------------------

    /// All blocks for this kind of script that fit what somebody looks for.
    fn tools(&self, w: &Where, group: Option<G>, find: &str) -> Vec<usize> {
        let find = find.trim().to_lowercase();
        let hit = |d: &Def| find.split_whitespace().all(|f| d.words.to_lowercase().contains(f) || d.help.to_lowercase().contains(f) || d.id.contains(f) || d.js.iter().any(|j| j.to_lowercase().contains(f)));
        DEFS.iter()
            .enumerate()
            .filter(|(_, d)| matches!(d.shape, Shape::Do | Shape::Around(_)) && w.fits(d) && group.map_or(true, |g| d.group == g) && (!d.rare || !find.is_empty() || group.is_some()) && (find.is_empty() || hit(d)))
            .map(|(i, _)| i)
            .collect()
    }

    /// The toolbox at the side: drag a block out of it, or click it.
    pub fn toolbox(&mut self, ui: &mut egui::Ui, w: &Where, on: bool) {
        self.bin = Some(ui.max_rect());
        ui.label(RichText::new("▣ Blocks").strong().size(16.0).color(ACCENT));
        ui.add(egui::TextEdit::singleline(&mut self.find).hint_text("🔍 What should happen?  e.g. give item").desired_width(f32::INFINITY));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
            if ui.selectable_label(self.group.is_none(), "All").clicked() {
                self.group = None;
            }
            for g in G::ALL {
                if self.tools(w, Some(g), "").is_empty() {
                    continue;
                }
                let t = RichText::new(g.name()).color(WHITE).background_color(c32(g.color()));
                if ui.selectable_label(self.group == Some(g), t).clicked() {
                    self.group = if self.group == Some(g) { None } else { Some(g) };
                }
            }
        });
        hint(ui, "Drag a block into the script, or click it. Drop a block here to delete it.");
        ui.separator();
        egui::ScrollArea::vertical().id_salt("toolbox").auto_shrink([false, false]).show(ui, |ui| {
            let v = self.tools(w, self.group, &self.find);
            if v.is_empty() {
                hint(ui, "Nothing found. Try other words, like \"move\", \"item\" or \"sound\".");
            }
            let mut last = None;
            for i in v {
                let d = &DEFS[i];
                if last != Some(d.group) {
                    last = Some(d.group);
                    ui.add_space(4.0);
                    ui.label(RichText::new(d.group.name()).strong().color(Color32::from_rgb(190, 196, 214)));
                }
                self.tool(ui, w, i, on);
            }
        });
    }

    fn tool(&mut self, ui: &mut egui::Ui, w: &Where, i: usize, on: bool) {
        let d = &DEFS[i];
        // your own blocks: one for each of them
        let list: Vec<Block> = match d.id {
            "call" => self.own.iter().map(|(n, k)| Block { vals: std::iter::once(Value::Var(n.clone())).chain((0..*k).map(|_| Value::Num(1.0))).collect(), ..Block::new(i) }).collect(),
            _ => vec![w.new_block(i)],
        };
        for b in list {
            let col = c32(d.group.color());
            let r = egui::Frame::none()
                .fill(col)
                .rounding(6.0)
                .inner_margin(egui::Margin::symmetric(8.0, 4.0))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
                        if matches!(d.id, "call" | "code" | "note") {
                            ui.add(egui::Label::new(RichText::new(if d.id == "code" { "JavaScript: a line of code".into() } else { block_words(&b, w) }).color(WHITE)).selectable(false));
                            return;
                        }
                        for (t, s) in sentence(d) {
                            let (t, bg) = match s {
                                None => (t.trim().to_string(), None),
                                Some(k) => (format!(" {} ", slot_words(d.slots[k].kind, &b.vals[k], w)), Some(dark(col, 0.6))),
                            };
                            let mut t = RichText::new(t).color(WHITE);
                            if let Some(bg) = bg {
                                t = t.background_color(bg);
                            }
                            ui.add(egui::Label::new(t).selectable(false));
                        }
                    });
                })
                .response
                .rect;
            let r = ui.interact(r, ui.id().with(("tool", i, b.vals.first().map(|v| v.code()))), egui::Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::Grab);
            if !on {
                continue;
            }
            if r.drag_started() {
                self.drag = Some(Drag::New(b.clone()));
            }
            if r.clicked() {
                self.add = Some(b);
            }
            if !d.help.is_empty() {
                r.on_hover_text(d.help);
            }
        }
    }

    /// The same as a menu, where there is no room for a toolbox.
    fn add_menu(&mut self, ui: &mut egui::Ui, cx: &Cx) {
        ui.menu_button(RichText::new("+ Add a block").strong(), |ui| {
            for g in G::ALL {
                let v = self.tools(cx.w, Some(g), "");
                if v.is_empty() {
                    continue;
                }
                ui.menu_button(RichText::new(g.name()).color(WHITE).background_color(c32(g.color())), |ui| {
                    ui.set_min_width(320.0);
                    egui::ScrollArea::vertical().max_height(480.0).show(ui, |ui| {
                        let n = self.add.is_some();
                        v.into_iter().for_each(|i| self.tool(ui, cx.w, i, true));
                        if self.add.is_some() != n {
                            ui.close_menu();
                        }
                    });
                });
            }
        });
    }
}

fn new_top(w: &blocks::When) -> Top {
    Top { note: String::new(), head: Head::When { name: w.name.into(), params: w.gives.iter().map(|g| g.0.to_string()).collect() }, body: vec![] }
}

/// The functions of this script and of the Game script that the game doesn't call itself.
fn own_functions(doc: &Doc, w: &Where, game: &str) -> Vec<(String, usize)> {
    let of = |d: &Doc, kind: &str| -> Vec<(String, usize)> {
        d.tops.iter().filter_map(|t| if let Head::When { name, params } = &t.head { Some((name.clone(), params.len())) } else { None }).filter(|(n, _)| !crate::script::HOOKS.contains(&n.as_str()) && blocks::when(n, kind).is_none()).collect()
    };
    let mut v = of(doc, w.kind);
    if w.kind != "game" && !game.trim().is_empty() {
        if let Ok(g) = Doc::read(game) {
            v.extend(of(&g, "game").into_iter().filter(|(n, _)| !doc.tops.iter().any(|t| matches!(&t.head, Head::When { name, .. } if name == n))).collect::<Vec<_>>());
        }
    }
    v
}

/// What a number does, in a few words.
fn meaning(cx: &Cx, d: &Def, k: K, v: &Value, me: bool) -> Option<String> {
    let Value::Num(n) = v else { return None };
    Some(match k {
        K::Health if d.id == "hurt" && me && cx.w.kind == "monster" => format!("= {} on its health bar", crate::js::num(*n)),
        K::Health => format!("= {}", explain::hearts(*n)),
        K::Speed => format!("({})", explain::speed(cx.proj, *n)),
        K::Percent => format!("({})", explain::chance(*n)),
        _ => return None,
    })
}

// ---------------------------------------------------------------------------
// Small parts
// ---------------------------------------------------------------------------

/// The fields in a colored block: dark, with light text.
fn slot_style(ui: &mut egui::Ui) {
    let v = ui.visuals_mut();
    v.extreme_bg_color = Color32::from_rgba_unmultiplied(0, 0, 0, 105);
    for (w, a) in [(&mut v.widgets.inactive, 80), (&mut v.widgets.hovered, 130), (&mut v.widgets.active, 160), (&mut v.widgets.open, 130)] {
        w.weak_bg_fill = Color32::from_rgba_unmultiplied(0, 0, 0, a);
        w.bg_fill = w.weak_bg_fill;
        w.fg_stroke.color = WHITE;
    }
    ui.spacing_mut().button_padding = vec2(5.0, 1.0);
}

fn text_width(ui: &egui::Ui, t: &str, font: egui::FontId) -> f32 {
    let long = t.split('\n').max_by_key(|l| l.len()).unwrap_or("").to_string();
    ui.fonts(|f| f.layout_no_wrap(long, font, WHITE)).size().x + 12.0
}

/// A text that gets longer while it is typed.
fn text_edit(ui: &mut egui::Ui, t: &mut String, mixed: bool) -> bool {
    let width = text_width(ui, t, egui::FontId::proportional(14.0)).clamp(70.0, 380.0);
    let r = ui.add(egui::TextEdit::multiline(t).font(egui::FontId::proportional(14.0)).desired_rows(1).desired_width(width).text_color(Color32::from_rgb(255, 240, 200)).hint_text("text"));
    let r = if mixed { r.on_hover_text("${ } stands for a value: \"You have ${player.gold} gold\"") } else { r };
    r.changed()
}

/// A name for something new: only letters and numbers.
fn name_edit(ui: &mut egui::Ui, id: impl std::hash::Hash, n: &mut String) -> bool {
    let id = ui.id().with(id);
    let mut t = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| n.clone());
    let width = text_width(ui, &t, egui::FontId::proportional(14.0)).clamp(50.0, 200.0);
    let r = ui.add(egui::TextEdit::singleline(&mut t).font(egui::FontId::proportional(14.0)).desired_width(width).text_color(Color32::from_rgb(255, 240, 200)));
    let clean: String = t.trim().chars().map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' }).collect();
    let ok = !clean.is_empty() && !clean.starts_with(|c: char| c.is_ascii_digit());
    if r.has_focus() {
        ui.data_mut(|d| d.insert_temp(id, t));
    } else {
        ui.data_mut(|d| d.remove::<String>(id));
    }
    if r.changed() && ok && clean != *n {
        *n = clean;
        return true;
    }
    false
}

fn pick(ui: &mut egui::Ui, id: &str, t: &mut String, all: &[String], icon: &str, none: &str) -> bool {
    let mut changed = false;
    let label = if t.is_empty() { RichText::new("choose").color(EMPTY) } else { RichText::new(format!("{icon}{t}")).strong() };
    egui::ComboBox::from_id_salt(id).selected_text(label).height(320.0).width(60.0).show_ui(ui, |ui| {
        if all.is_empty() {
            hint(ui, none);
        }
        for n in all {
            if ui.selectable_label(t == n, format!("{icon}{n}")).clicked() {
                *t = n.clone();
                changed = true;
            }
        }
    });
    changed
}

fn words_combo(ui: &mut egui::Ui, id: &str, t: &mut String, all: &[&str]) -> bool {
    let mut changed = false;
    egui::ComboBox::from_id_salt(id).selected_text(RichText::new(t.as_str()).strong()).height(320.0).width(50.0).show_ui(ui, |ui| {
        for n in all {
            if ui.selectable_label(t == n, *n).clicked() {
                *t = n.to_string();
                changed = true;
            }
        }
    });
    changed
}

/// The names of all things and monsters: of one map, or of the whole game.
fn objects<'a>(proj: &'a Project, map: Option<usize>) -> Vec<(&'a str, &'a str)> {
    let mut v: Vec<(&str, &str)> = vec![];
    for (i, m) in proj.maps.iter().enumerate() {
        if map.is_some_and(|k| k != i) {
            continue;
        }
        for o in &m.objects {
            if !o.name.trim().is_empty() && !v.iter().any(|x| x.0 == o.name) {
                v.push((&o.name, &o.sprite));
            }
        }
    }
    v.sort();
    v
}

/// Choose a thing or a monster by its picture.
fn object_rows(ui: &mut egui::Ui, cx: &Cx, now: &str, map: Option<usize>) -> Option<String> {
    let mut got = None;
    let id = ui.id().with("find object");
    let mut find = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_default();
    let all = objects(cx.proj, map);
    if all.len() > 12 {
        ui.add(egui::TextEdit::singleline(&mut find).hint_text("🔍 find").desired_width(180.0));
        ui.data_mut(|d| d.insert_temp(id, find.clone()));
    }
    if all.is_empty() {
        hint(ui, "Nobody is on this map yet.");
    }
    let find = find.to_lowercase();
    for (n, pic) in all.into_iter().filter(|o| find.is_empty() || o.0.to_lowercase().contains(&find)) {
        ui.horizontal(|ui| {
            if let Some(i) = cx.proj.sprite_index(pic) {
                sprite_thumb(ui, &cx.sh.tex, i, 0, 20.0);
            }
            if ui.selectable_label(n == now, n).clicked() {
                got = Some(n.to_string());
            }
        });
    }
    got
}

fn object_combo(ui: &mut egui::Ui, cx: &Cx, t: &mut String, map: Option<usize>) -> bool {
    let mut changed = false;
    let label = if t.is_empty() { RichText::new("choose").color(EMPTY) } else { RichText::new(t.as_str()).strong() };
    egui::ComboBox::from_id_salt("object").selected_text(label).height(360.0).width(60.0).show_ui(ui, |ui| {
        if let Some(n) = object_rows(ui, cx, t, map) {
            *t = n;
            changed = true;
        }
    });
    changed
}

/// Somebody, a spot, a direction.
fn who_menu(ui: &mut egui::Ui, cx: &Cx, k: K, v: &mut Value, names: &[String], map: Option<usize>) -> bool {
    let mut new = None;
    egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
        ui.set_min_width(170.0);
        if k == K::Look {
            for d in Dir::ALL {
                if ui.button(format!("{} {}", d.arrow(), d.name())).clicked() {
                    new = Some(Value::Text(d.name().into()));
                }
            }
        }
        if k == K::List {
            if ui.button("all monsters on the screen").clicked() {
                new = Some(blocks::part("monsters"));
            }
        } else {
            if ui.button("👤 the player").clicked() {
                new = Some(Value::Var("player".into()));
            }
            if cx.w.has_me() && ui.button(format!("{} (this one)", cx.w.me)).clicked() {
                new = Some(Value::Var("me".into()));
            }
        }
        for n in names.iter().filter(|n| *n != "item") {
            if ui.button(n).clicked() {
                new = Some(Value::Var(n.clone()));
            }
        }
        let spots = map.and_then(|m| cx.proj.maps.get(m)).map(|m| &m.spots[..]).unwrap_or(&[]);
        if k == K::Place {
            section(ui, "Spots");
            if spots.is_empty() {
                hint(ui, "Make one with the Spots tool in the Map tab.");
            }
            for s in spots {
                if ui.button(format!("📍 {}", s.name)).clicked() {
                    new = Some(Value::Text(s.name.clone()));
                }
            }
        }
        if k != K::List {
            section(ui, if map.is_some() { "On this map" } else { "On the maps" });
            let now = if let Value::Part(_, w) = &*v { w.first().map(|v| words_of(v, cx.w)).unwrap_or_default() } else { String::new() };
            if let Some(n) = object_rows(ui, cx, &now, map) {
                new = Some(Value::Part(def("find"), vec![Value::Text(n)]));
            }
        }
    });
    if let Some(n) = new {
        *v = n;
        ui.close_menu();
        return true;
    }
    false
}

/// Words like game.night that are used somewhere in the game.
fn game_words(p: &Project) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    let mut look = |s: &str| {
        for (i, _) in s.match_indices("game.") {
            let w: String = s[i + 5..].chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            let call = s[i + 5 + w.len()..].starts_with('(');
            if !w.is_empty() && !call && !v.contains(&w) {
                v.push(w);
            }
        }
    };
    look(&p.game_script);
    look(&p.player_script);
    p.items.iter().for_each(|i| look(&i.script));
    for m in &p.maps {
        look(&m.script);
        m.objects.iter().for_each(|o| look(&o.script));
    }
    v.sort();
    v
}

/// Something that can get a value.
fn var_menu(ui: &mut egui::Ui, cx: &Cx, v: &mut Value, names: &[String]) -> bool {
    let mut new = None;
    let prop = |who: &str, p: &str| Value::Part(def("prop"), vec![Value::Var(who.into()), Value::Var(p.into())]);
    egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
        ui.set_min_width(200.0);
        for n in names.iter().filter(|n| *n != "item") {
            if ui.button(n).clicked() {
                new = Some(Value::Var(n.clone()));
            }
        }
        section(ui, "The player");
        for p in ["gold", "health", "maxHealth", "attack", "defense", "speed", "xp", "level"] {
            if ui.button(format!("the player's {}", prop_word(p))).clicked() {
                new = Some(prop("player", p));
            }
        }
        if cx.w.has_me() {
            section(ui, &cx.w.me);
            for p in ["health", "speed"] {
                if ui.button(format!("{}'s {}", cx.w.me, prop_word(p))).clicked() {
                    new = Some(prop("me", p));
                }
            }
        }
        section(ui, "The game remembers (saved)");
        for g in game_words(cx.proj) {
            if ui.button(&g).clicked() {
                new = Some(prop("game", &g));
            }
        }
        let id = ui.id().with("new word");
        let mut t = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_default();
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut t).hint_text("something new").desired_width(110.0));
            let clean: String = t.trim().chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
            if ui.add_enabled(!clean.is_empty() && !clean.starts_with(|c: char| c.is_ascii_digit()), egui::Button::new("+ Add")).clicked() {
                new = Some(prop("game", &clean));
                t.clear();
            }
        });
        ui.data_mut(|d| d.insert_temp(id, t));
    });
    if let Some(n) = new {
        *v = n;
        ui.close_menu();
        return true;
    }
    false
}

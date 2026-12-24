//! The Scripts tab: a code editor with the searchable Function Library. Items, monsters and
//! the player are one text here: first the lines that describe them (cards.rs), then code.

use super::blocks_ui::{BlocksUi, Where};
use super::*;
use crate::actions::{self, is_action};
use crate::api_docs::{self, FnDoc, CATEGORIES};
use crate::behaviors;
use crate::cards;
use crate::game::combat::prm;
use eframe::egui::text::{CCursor, CCursorRange, LayoutJob};
use eframe::egui::{FontId, TextFormat};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum ScriptRef {
    None,
    Object(usize, u32),
    Map(usize),
    Game,
    /// What the player's buttons do.
    Player,
    /// An item: what it is, got(), interact(), hit().
    Item(usize),
}

pub struct ScriptEditor {
    pub sel: ScriptRef,
    search: String,
    cat: Option<&'static str>,
    texts: Texts,
    cursor: Option<usize>,
    expanded: Option<&'static str>,
    font_size: f32,
    /// Type in the list to find a script.
    find: String,
    /// Change everything that has the same code together.
    together: bool,
    /// "Back to the ready-made code" was clicked once.
    confirm_reset: bool,
    last_sel: ScriptRef,
    /// The library shows every function, not only the easy ones.
    show_all: bool,
    pub blocks: BlocksUi,
}

impl Default for ScriptEditor {
    fn default() -> Self {
        ScriptEditor {
            sel: ScriptRef::None,
            search: String::new(),
            cat: None,
            texts: Texts::default(),
            cursor: None,
            expanded: None,
            font_size: 14.0,
            find: String::new(),
            together: true,
            confirm_reset: false,
            last_sel: ScriptRef::None,
            show_all: false,
            blocks: BlocksUi::default(),
        }
    }
}

const MAP_TEMPLATE: &str = "// Runs every time the player enters this map.\nenter() {\n  // notify(\"Welcome!\")\n}\n";
const GAME_TEMPLATE: &str = "// Runs once when a new game starts.\n// Functions you write here can be used by every script.\nstartGame() {\n  // player.give(\"Gold\", 10)\n}\n";

/// Has it lines at the top that say what it is?
fn has_card(proj: &Project, r: ScriptRef) -> bool {
    match r {
        ScriptRef::Player | ScriptRef::Item(_) => true,
        ScriptRef::Object(m, id) => proj.maps.get(m).is_some_and(|m| m.objects.iter().any(|o| o.id == id && is_action(&o.behavior))),
        _ => false,
    }
}

/// The text of a script: what it is, then its code.
fn text_of(proj: &Project, r: ScriptRef) -> String {
    match r {
        ScriptRef::None => String::new(),
        ScriptRef::Object(m, id) => match proj.maps.get(m).and_then(|m| m.objects.iter().find(|o| o.id == id)) {
            Some(o) if is_action(&o.behavior) => cards::object_text(o),
            Some(o) => o.script.clone(),
            None => String::new(),
        },
        ScriptRef::Map(m) => proj.maps.get(m).map(|m| m.script.clone()).unwrap_or_default(),
        ScriptRef::Game => proj.game_script.clone(),
        ScriptRef::Player => cards::player_text(proj),
        ScriptRef::Item(i) => proj.items.get(i).map(cards::item_text).unwrap_or_default(),
    }
}

/// Put a changed text back. `also`: things that get the same code, and the same changes at the top.
fn put_text(proj: &mut Project, r: ScriptRef, text: &str, also: &[(usize, u32)]) -> Result<(), cards::Wrong> {
    match r {
        ScriptRef::Player => cards::set_player_text(proj, text),
        ScriptRef::Item(i) => proj.items.get_mut(i).map_or(Ok(()), |i| cards::set_item_text(i, text)),
        ScriptRef::Object(m, id) if has_card(proj, r) => {
            let Some(o) = proj.maps[m].objects.iter_mut().find(|o| o.id == id) else { return Ok(()) };
            let old = o.params.clone();
            cards::set_object_text(o, text)?;
            let (new, code) = (o.params.clone(), o.script.clone());
            for (m, id) in also {
                if let Some(o) = proj.maps.get_mut(*m).and_then(|m| m.objects.iter_mut().find(|o| o.id == *id)) {
                    o.script = code.clone();
                    o.params.extend(new.iter().filter(|(k, v)| old.get(*k) != Some(v)).map(|(k, v)| (k.clone(), v.clone())));
                }
            }
            Ok(())
        }
        _ => {
            if let Some(c) = code_mut(proj, r) {
                *c = text.to_string();
            }
            Ok(())
        }
    }
}

/// What is being typed. It stays as it was typed, also while there is a mistake at the top;
/// it is only made new when something else changed the item or the monster.
#[derive(Default)]
pub struct Texts(std::collections::HashMap<ScriptRef, Text>);
struct Text {
    text: String,
    /// What the project had when this text was the same.
    seen: u64,
    wrong: Option<cards::Wrong>,
    /// Checked for mistakes: (this text, what was found).
    check: Option<(u64, Result<(), String>)>,
}

impl Texts {
    fn of(&mut self, proj: &Project, r: ScriptRef) -> &mut Text {
        let now = text_of(proj, r);
        let seen = hash_str(&now);
        let t = self.0.entry(r).or_insert_with(|| Text { text: now.clone(), seen, wrong: None, check: None });
        if t.seen != seen {
            *t = Text { text: now, seen, wrong: None, check: None };
        }
        t
    }
    fn put(&mut self, proj: &mut Project, r: ScriptRef, also: &[(usize, u32)]) {
        let Some(t) = self.0.get_mut(&r) else { return };
        t.wrong = put_text(proj, r, &t.text, also).err();
        t.seen = hash_str(&text_of(proj, r));
    }
    /// The first mistake in it.
    fn check(&mut self, proj: &Project, r: ScriptRef) -> Result<(), String> {
        let Some(t) = self.0.get_mut(&r) else { return Ok(()) };
        if let Some((line, what)) = &t.wrong {
            return Err(format!("line {line}: {what}"));
        }
        let h = hash_str(&t.text) ^ hash_str(&proj.game_script).rotate_left(1);
        if t.check.as_ref().map(|c| c.0) != Some(h) {
            // functions of the Game script can be used everywhere
            let known = crate::script::shared_words(&proj.game_script);
            let e = crate::script::check_script(&t.text, "", &known).map_err(|e| e.trim_start_matches(", ").to_string());
            t.check = Some((h, e));
        }
        t.check.as_ref().map(|c| c.1.clone()).unwrap_or(Ok(()))
    }
}

fn code_mut(proj: &mut Project, r: ScriptRef) -> Option<&mut String> {
    match r {
        ScriptRef::None => None,
        ScriptRef::Object(m, id) => proj.maps.get_mut(m)?.objects.iter_mut().find(|o| o.id == id).map(|o| &mut o.script),
        ScriptRef::Map(m) => proj.maps.get_mut(m).map(|m| &mut m.script),
        ScriptRef::Game => Some(&mut proj.game_script),
        ScriptRef::Player => Some(&mut proj.player_script),
        ScriptRef::Item(i) => proj.items.get_mut(i).map(|i| &mut i.script),
    }
}

/// The code the game runs for an object.
fn code_of(o: &Object) -> String {
    if is_own(o) {
        o.script.clone()
    } else {
        behaviors::to_custom_code(&o.behavior, &o.params)
    }
}

/// Do these two run the same code? (Two slimes that move the same way, for example.)
fn same_code(a: &Object, b: &Object) -> bool {
    // The ready-made code depends on these two settings only (see actions::code).
    let same = |k: &str| prm(a, k) == prm(b, k);
    a.behavior == b.behavior && a.sprite == b.sprite && is_action(&a.behavior) && a.script == b.script && (!a.script.trim().is_empty() || same("moves") && same("opens"))
}

/// Is this the user's own code?
fn is_own(o: &Object) -> bool {
    o.behavior == "custom" || is_action(&o.behavior) && !o.script.trim().is_empty()
}

/// All objects in the game that share this object's code, itself included.
fn twins(proj: &Project, m: usize, id: u32) -> Vec<(usize, u32)> {
    let Some(o) = proj.maps.get(m).and_then(|mm| mm.objects.iter().find(|o| o.id == id)) else { return vec![] };
    proj.maps.iter().enumerate().flat_map(|(mi, mm)| mm.objects.iter().filter(move |t| (mi, t.id) == (m, id) || same_code(o, t)).map(move |t| (mi, t.id))).collect()
}

fn set_scripts(proj: &mut Project, who: &[(usize, u32)], code: &str) {
    for (m, id) in who {
        if let Some(o) = proj.maps.get_mut(*m).and_then(|mm| mm.objects.iter_mut().find(|o| o.id == *id)) {
            o.script = code.to_string();
        }
    }
}

fn title_of(proj: &Project, r: ScriptRef) -> String {
    match r {
        ScriptRef::None => String::new(),
        ScriptRef::Object(m, id) => {
            let map = proj.maps.get(m);
            let o = map.and_then(|mm| mm.objects.iter().find(|o| o.id == id));
            format!("{} — on {}", o.map(|o| o.name.as_str()).unwrap_or("?"), map.map(|m| m.name.as_str()).unwrap_or("?"))
        }
        ScriptRef::Map(m) => format!("Map script — {}", proj.maps.get(m).map(|m| m.name.as_str()).unwrap_or("?")),
        ScriptRef::Game => "Game script".into(),
        ScriptRef::Player => "👤 Player — what the buttons do".into(),
        ScriptRef::Item(i) => format!("🎒 {} — an item", proj.items.get(i).map(|i| i.name.as_str()).unwrap_or("?")),
    }
}

fn hash_str(s: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

impl ScriptEditor {
    pub fn show(&mut self, ctx: &egui::Context, proj: &mut Project, sh: &mut Shared) {
        if code_mut(proj, self.sel).is_none() {
            self.sel = ScriptRef::None;
        }
        if self.sel == ScriptRef::None {
            self.sel = ScriptRef::Player;
        }
        if self.sel != self.last_sel {
            self.last_sel = self.sel;
            self.confirm_reset = false;
            self.cursor = None;
        }

        egui::SidePanel::left("scr_left").resizable(true).default_width(210.0).width_range(170.0..=360.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                self.script_list(ui, proj, sh);
            });
        });
        egui::SidePanel::right("scr_right").resizable(true).default_width(340.0).width_range(260.0..=560.0).show(ctx, |ui| {
            self.library(ui, proj, sh);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            self.editor(ui, proj, sh);
        });
    }

    /// Can it be changed here (or is the ready-made code only shown)?
    fn editable(&self, proj: &Project, r: ScriptRef) -> bool {
        match r {
            ScriptRef::None => false,
            ScriptRef::Map(_) | ScriptRef::Game => true,
            ScriptRef::Object(m, id) => has_card(proj, r) || proj.maps.get(m).is_some_and(|mm| mm.objects.iter().any(|o| o.id == id && o.behavior == "custom")),
            _ => true,
        }
    }

    /// Is there code of the user (not only the lines at the top)?
    fn own_code(proj: &Project, r: ScriptRef) -> bool {
        match r {
            ScriptRef::Player => !proj.player_script.trim().is_empty(),
            ScriptRef::Item(i) => proj.items.get(i).is_some_and(|i| !i.script.trim().is_empty()),
            ScriptRef::Object(m, id) => proj.maps.get(m).and_then(|mm| mm.objects.iter().find(|o| o.id == id)).is_some_and(|o| !o.script.trim().is_empty()),
            _ => true,
        }
    }

    fn script_list(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        let yours = Color32::from_rgb(150, 220, 140);
        section(ui, "The player");
        let own = !proj.player_script.trim().is_empty();
        let t = RichText::new(if own { "👤 Player ✏" } else { "👤 Player" }).size(15.0);
        if ui.selectable_label(self.sel == ScriptRef::Player, if own { t.color(yours) } else { t }).on_hover_text("What Z, C, V and F do: sword, lift, throw, talk, jump... and what happens when the player gets hurt").clicked() {
            self.sel = ScriptRef::Player;
        }
        let gl = proj.game_script.lines().count();
        if ui.selectable_label(self.sel == ScriptRef::Game, format!("⚙ Game script ({gl} lines)")).on_hover_text("Runs when a new game starts. Functions here can be used by every script.").clicked() {
            self.sel = ScriptRef::Game;
        }

        ui.add_space(4.0);
        ui.add(egui::TextEdit::singleline(&mut self.find).hint_text("🔍 find: slime, door...").desired_width(f32::INFINITY));
        let find = self.find.trim().to_lowercase();
        let hit = |o: &Object| find.is_empty() || o.name.to_lowercase().contains(&find) || behaviors::get(&o.behavior).name.to_lowercase().contains(&find) || o.sprite.to_lowercase().contains(&find);
        let mut go = None;
        let sel = self.sel;
        // One line: picture, name, how many, and ✏ if the code is yours.
        let line = |ui: &mut egui::Ui, proj: &Project, sh: &Shared, g: &[(usize, &Object)], weak: bool| -> Option<ScriptRef> {
            let (mi, o) = g[0];
            let on = g.iter().any(|(m, o)| sel == ScriptRef::Object(*m, o.id));
            ui.horizontal(|ui| {
                match proj.sprite_index(&o.sprite) {
                    Some(si) => {
                        sprite_thumb(ui, &sh.tex, si, 0, 18.0);
                    }
                    None => {
                        ui.label(behaviors::get(&o.behavior).icon);
                    }
                }
                let count = if g.len() > 1 { format!(" ×{}", g.len()) } else { String::new() };
                let t = RichText::new(format!("{}{count}{}", o.name, if is_own(o) { " ✏" } else { "" }));
                let t = if is_own(o) {
                    t.color(yours)
                } else if weak {
                    t.weak()
                } else {
                    t
                };
                ui.selectable_label(on, t).on_hover_text(behaviors::get(&o.behavior).name).clicked().then_some(ScriptRef::Object(mi, o.id))
            })
            .inner
        };
        // Same code = one line: "Slime ×9".
        let mut monsters: Vec<Vec<(usize, &Object)>> = vec![];
        for (mi, o) in proj.maps.iter().enumerate().flat_map(|(mi, m)| m.objects.iter().map(move |o| (mi, o))).filter(|(_, o)| o.behavior == "enemy" && hit(o)) {
            match monsters.iter_mut().find(|g| same_code(g[0].1, o)) {
                Some(g) => g.push((mi, o)),
                None => monsters.push(vec![(mi, o)]),
            }
        }
        if !monsters.is_empty() {
            section(ui, "Monsters");
            for g in &monsters {
                go = line(ui, proj, sh, g, false).or(go);
            }
        }
        // Items: yours first, the rest on demand.
        let mut own: Vec<usize> = (0..proj.items.len()).filter(|&i| find.is_empty() || proj.items[i].name.to_lowercase().contains(&find)).collect();
        own.sort_by_key(|&i| (proj.items[i].script.trim().is_empty(), proj.items[i].name.to_lowercase()));
        if !own.is_empty() {
            section(ui, "Items");
            let split = own.iter().position(|&i| proj.items[i].script.trim().is_empty()).unwrap_or(own.len());
            let rest = own.split_off(if find.is_empty() { split } else { own.len() });
            let mut row = |ui: &mut egui::Ui, i: usize| {
                let it = &proj.items[i];
                ui.horizontal(|ui| {
                    match crate::items::pic(proj, &it.name) {
                        Some(si) => {
                            sprite_thumb(ui, &sh.tex, si, 0, 18.0);
                        }
                        None => {
                            ui.label(it.kind.icon());
                        }
                    }
                    let mine = !it.script.trim().is_empty();
                    let t = RichText::new(format!("{}{}", it.name, if mine { " ✏" } else { "" }));
                    if ui.selectable_label(sel == ScriptRef::Item(i), if mine { t.color(yours) } else { t }).clicked() {
                        go = Some(ScriptRef::Item(i));
                    }
                });
            };
            own.into_iter().for_each(|i| row(ui, i));
            if !rest.is_empty() {
                let here = matches!(sel, ScriptRef::Item(i) if rest.contains(&i));
                egui::CollapsingHeader::new(format!("🎒 Ready-made ({})", rest.len())).id_salt("scr_items").default_open(here).show(ui, |ui| rest.into_iter().for_each(|i| row(ui, i)));
            }
        }
        section(ui, "On the maps");
        for (mi, m) in proj.maps.iter().enumerate() {
            // Your own code first, then doors and pots, then people and things.
            let mut groups: Vec<(u8, Vec<(usize, &Object)>)> = vec![];
            for o in m.objects.iter().filter(|o| !matches!(o.behavior.as_str(), "none" | "enemy") && hit(o)) {
                match groups.iter_mut().find(|g| same_code(g.1[0].1, o)) {
                    Some(g) => g.1.push((mi, o)),
                    None => groups.push((if is_own(o) { 0 } else { 2 - is_action(&o.behavior) as u8 }, vec![(mi, o)])),
                }
            }
            groups.sort_by_key(|g| g.0);
            let has_map_script = find.is_empty() && (!m.script.trim().is_empty() || sh.advanced);
            if groups.is_empty() && !has_map_script {
                continue;
            }
            let here = match self.sel {
                ScriptRef::Object(sm, _) | ScriptRef::Map(sm) => sm == mi,
                _ => false,
            };
            let n: usize = groups.iter().map(|g| g.1.len()).sum();
            let head = egui::CollapsingHeader::new(format!("🗺 {} ({n})", m.name)).id_salt(("scr_map", mi, !find.is_empty())).default_open(here || !find.is_empty() || proj.maps.len() < 3);
            head.show(ui, |ui| {
                if has_map_script {
                    let n = m.script.lines().count();
                    let label = if n > 0 { format!("📜 Map script ({n} lines)") } else { "📜 Map script (empty)".into() };
                    if ui.selectable_label(self.sel == ScriptRef::Map(mi), label).clicked() {
                        go = Some(ScriptRef::Map(mi));
                    }
                }
                for (rank, g) in &groups {
                    go = line(ui, proj, sh, g, *rank == 2).or(go);
                }
            });
        }
        if let Some(r) = go {
            self.sel = r;
        }
        ui.add_space(6.0);
        hint(ui, "✏ = your own code. Everything else runs ready-made code: click it to read it, and change it if you like.");
    }

    fn editor(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        if self.sel == ScriptRef::None {
            return;
        }
        let title = title_of(proj, self.sel);
        let sel = self.sel;
        let mut test: Option<(usize, i32, i32)> = None;
        ui.horizontal(|ui| {
            ui.label(RichText::new(&title).strong().size(16.0).color(ACCENT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let ScriptRef::Object(m, id) = sel {
                    if ui.button("🗺 Show on map").clicked() {
                        sh.goto = Some(Goto::SelectObject(m, id));
                    }
                    if ui.button("▶ Test").on_hover_text("Play this map, starting next to this object").clicked() {
                        if let Some(o) = proj.maps.get(m).and_then(|mm| mm.objects.iter().find(|o| o.id == id)) {
                            let map = &proj.maps[m];
                            let mut spot = (o.x, o.y + 1);
                            for d in [Dir::Down, Dir::Left, Dir::Right, Dir::Up] {
                                let (dx, dy) = d.delta();
                                if !proj.cell_solid(map, o.x + dx, o.y + dy) && map.object_at(o.x + dx, o.y + dy).is_none() {
                                    spot = (o.x + dx, o.y + dy);
                                    break;
                                }
                            }
                            test = Some((m, spot.0, spot.1));
                        }
                    }
                }
                if let ScriptRef::Item(i) = sel {
                    if ui.button("🎒 Show item").clicked() {
                        sh.goto = Some(Goto::Item(i));
                    }
                    if ui.button("▶ Test").on_hover_text("Play from the start position, and get this item right away").clicked() {
                        sh.test_script = proj.items.get(i).map(|i| format!("player.give({})", crate::js::text(&i.name)));
                    }
                }
                if sel == ScriptRef::Player {
                    if ui.button("▶ Test").on_hover_text("Play from the start position").clicked() {
                        let st = &proj.settings;
                        test = proj.map_index(&st.start_map).map(|m| (m, st.start_x, st.start_y));
                    }
                }
                if ui.small_button("A+").clicked() {
                    self.font_size = (self.font_size + 1.0).min(24.0);
                }
                if ui.small_button("A-").clicked() {
                    self.font_size = (self.font_size - 1.0).max(10.0);
                }
            });
        });
        if test.is_some() {
            sh.test_map = test;
        }

        ui.horizontal_wrapped(|ui| {
            mode_switch(ui, sh);
            hint(ui, if sh.js { "Both show the same script. Change it here or there." } else { "Drag blocks together. JavaScript shows the same script as code." });
        });
        if sh.js {
            self.how(ui, proj);
        }
        self.script(ui, proj, sh);
    }

    fn how(&mut self, ui: &mut egui::Ui, proj: &Project) {
        let sel = self.sel;
        egui::CollapsingHeader::new("How scripts work").default_open(false).show(ui, |ui| {
            let rows = |ui: &mut egui::Ui, v: &[(&str, &str)]| {
                egui::Grid::new("hooks").num_columns(2).spacing([14.0, 3.0]).show(ui, |ui| {
                    for (f, what) in v {
                        ui.label(RichText::new(*f).monospace().color(Color32::from_rgb(255, 220, 140)));
                        ui.label(*what);
                        ui.end_row();
                    }
                });
            };
            match sel {
                ScriptRef::Player => {
                    ui.label("The game runs these functions when something happens to the player:");
                    rows(ui, &[
                        ("pressZ()", "Z, Space or Enter was pressed"),
                        ("pressC()", "C or L was pressed"),
                        ("pressV()", "V was pressed: it uses the last item again"),
                        ("pressF()", "F was pressed. It does nothing until you write it: make your own move!"),
                        ("hurt(amount, effect)", "a monster or a rock hit the player"),
                        ("levelUp()", "enough XP for the next level (levels: true)"),
                        ("update(dt)", "all the time, 60 times a second (optional)"),
                    ]);
                }
                ScriptRef::Object(m, id) => {
                    let beh = proj.maps.get(m).and_then(|mm| mm.objects.iter().find(|o| o.id == id)).map(|o| o.behavior.as_str()).unwrap_or("");
                    ui.label("The game runs these functions when something happens:");
                    match beh {
                        "enemy" => rows(ui, &[
                            ("update(dt)", "all the time while it is on the screen: how it moves"),
                            ("touchPlayer()", "it bumps into the player"),
                            ("hit(strength)", "the sword or a thrown pot hits it"),
                            ("defeated()", "its health is 0"),
                            ("start()", "the map just loaded"),
                        ]),
                        "pot" | "bush" => rows(ui, &[("hit(strength)", "the sword hits it"), ("broken()", "it is in pieces: cut, smashed or thrown")]),
                        "shutter" => rows(ui, &[("update(dt)", "all the time: openDoor() or closeDoor()")]),
                        _ => rows(ui, &[
                            ("interact()", "the player talks to / checks this object"),
                            ("touch()", "the player walks into it"),
                            ("start()", "the map just loaded"),
                            ("hit(strength)", "the sword hits it"),
                            ("update(dt)", "all the time, 60 times a second"),
                            ("onEvent(name)", "an event fired"),
                        ]),
                    }
                    ui.label("Inside, use the words from the Library on the right: say, ask, player.give, me.walk...");
                    ui.label("Words after // are notes for you; the game ignores them.");
                }
                ScriptRef::Map(_) => {
                    ui.label("enter() runs every time the player arrives on this map.");
                }
                ScriptRef::Game => {
                    ui.label("startGame() runs once when a new game begins. Functions you write here can be used in every script.");
                }
                ScriptRef::Item(_) => {
                    rows(ui, &[
                        ("got()", "the player got one"),
                        ("interact()", "the player uses it: in the item menu, or with V"),
                        ("hit(target)", "it is a weapon and it hit something"),
                        ("update(dt)", "all the time while the player wears or carries it"),
                    ]);
                    ui.label("item is the item itself: item.name, item.text, item.damage, item.heals. No function at all? Then your lines run when the player gets it (food and tools: when it is used).");
                }
                ScriptRef::None => {}
            }
        });

    }

    fn script(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        let sel = self.sel;
        let fs = self.font_size;
        let id = egui::Id::new(("code_edit", format!("{:?}", sel)));
        let twins = match sel {
            ScriptRef::Object(m, id) => twins(proj, m, id),
            _ => vec![],
        };
        if !self.editable(proj, sel) {
            self.ready_made(ui, proj, sh);
            return;
        }
        let card = has_card(proj, sel);
        let own = Self::own_code(proj, sel);
        let also: Vec<(usize, u32)> = if self.together && twins.len() > 1 { twins.clone() } else { vec![] };
        let mut idea: Option<String> = None;
        ui.horizontal_wrapped(|ui| {
            if card && own {
                let text = if self.confirm_reset { "↩ Really? Your code will be lost" } else { "↩ Back to the ready-made code" };
                if ui.button(text).clicked() {
                    if self.confirm_reset {
                        if matches!(sel, ScriptRef::Player | ScriptRef::Item(_)) {
                            code_mut(proj, sel).map(|c| c.clear());
                        } else {
                            set_scripts(proj, if also.is_empty() { &twins[..0] } else { &also }, "");
                            code_mut(proj, sel).map(|c| c.clear());
                        }
                        sh.changed();
                    }
                    self.confirm_reset = !self.confirm_reset;
                }
            }
            if !card && text_of(proj, sel).trim().is_empty() {
                hint(ui, "This script is empty.");
                if ui.button("Start from an example").clicked() {
                    idea = Some(match sel {
                        ScriptRef::Map(_) => MAP_TEMPLATE.to_string(),
                        ScriptRef::Game => GAME_TEMPLATE.to_string(),
                        _ => crate::behaviors::CUSTOM_TEMPLATE.to_string(),
                    });
                }
            }
            idea = ideas(ui, recipe_kind(proj, sel)).or(idea.take());
            if twins.len() > 1 {
                ui.checkbox(&mut self.together, format!("Change all {} of them together", twins.len())).on_hover_text("Everything in the game that looks like this and runs this code");
            }
            if card && sh.js {
                hint(ui, "The first lines say what it is. Below them you can write code.");
            }
        });
        let _ = self.texts.of(proj, sel);
        if let Some(code) = idea {
            let t = self.texts.of(proj, sel);
            add_code(&mut t.text, &code);
            self.texts.put(proj, sel, &also);
            sh.changed();
        }

        if !sh.js {
            let w = where_of(proj, sel);
            let text = self.texts.of(proj, sel).text.clone();
            match self.blocks.open(&w, &text) {
                Ok(()) => {
                    self.block_view(ui, proj, sh, &w, &text, &also, own, card);
                    return;
                }
                Err(e) => {
                    ui.label(RichText::new(format!("⚠ Blocks can't show this now: {e}")).color(Color32::from_rgb(255, 170, 110)));
                    hint(ui, "Here is the script as JavaScript. When the mistake is gone, the blocks are back.");
                }
            }
        }

        // Mistakes, and what the word at the cursor means, at the bottom.
        let check = self.texts.check(proj, sel);
        let err_line = check.as_ref().err().and_then(|e| find_line(e));
        let here = doc_at(&self.texts.of(proj, sel).text, self.cursor);
        egui::TopBottomPanel::bottom("code_status").show_inside(ui, |ui| {
            ui.horizontal_wrapped(|ui| match &check {
                Ok(()) => {
                    ui.label(RichText::new("✔ No mistakes found").color(Color32::from_rgb(120, 220, 130)));
                }
                Err(e) => {
                    ui.label(RichText::new(format!("⚠ {e}")).color(Color32::from_rgb(255, 140, 110)));
                }
            });
            if let Some(d) = here {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(d.sig).monospace().color(Color32::from_rgb(255, 220, 140)));
                    ui.label(RichText::new(d.desc).weak());
                });
            }
        });

        let mut layouter = move |ui: &egui::Ui, text: &str, wrap: f32| {
            let mut job = highlight(text, fs, err_line);
            job.wrap.max_width = wrap;
            ui.fonts(|f| f.layout_job(job))
        };
        let mut changed = false;
        let mut make_own = false;
        egui::ScrollArea::vertical().id_salt(("code_scroll", format!("{:?}", sel))).auto_shrink([false, false]).show(ui, |ui| {
            let code = &mut self.texts.of(proj, sel).text;
            let lines = code.lines().count().max(1) + if code.ends_with('\n') { 1 } else { 0 };
            ui.horizontal_top(|ui| {
                // Line numbers
                let nums: String = (1..=lines).map(|n| format!("{n:>3}\n")).collect();
                ui.add(egui::Label::new(RichText::new(nums).font(FontId::monospace(fs)).color(Color32::from_gray(100))).selectable(false));
                let out = egui::TextEdit::multiline(code)
                    .id(id)
                    .code_editor()
                    .font(FontId::monospace(fs))
                    .desired_width(f32::INFINITY)
                    .desired_rows(if card { lines + 1 } else { 28 })
                    .lock_focus(true)
                    .layouter(&mut layouter)
                    .show(ui);
                changed |= out.response.changed();
                if let Some(cr) = out.cursor_range {
                    self.cursor = Some(cr.primary.ccursor.index);
                }
            });
            if card {
                let ready = ready_code(proj, sel);
                ui.add_space(6.0);
                if own {
                    egui::CollapsingHeader::new("The ready-made code (what you don't write yourself still runs)").id_salt("ready_too").show(ui, |ui| code_view(ui, ("ready", sel), &ready, fs));
                } else {
                    egui::Frame::group(ui.style()).fill(Color32::from_rgb(36, 44, 40)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.label("No code needed. This ready-made code runs for it:");
                            if ui.button(RichText::new("✏ Change this code").strong()).on_hover_text("You get a copy of it to change").clicked() {
                                make_own = true;
                            }
                        });
                        code_view(ui, ("ready", sel), &ready, fs);
                    });
                }
            }
        });
        if make_own {
            let ready = ready_code(proj, sel);
            add_code(&mut self.texts.of(proj, sel).text, &ready);
        }
        if changed || make_own {
            self.texts.put(proj, sel, &also);
            sh.changed();
        }
    }

    /// The script as blocks: what it is on top, then what happens when.
    #[allow(clippy::too_many_arguments)]
    fn block_view(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared, w: &Where, text: &str, also: &[(usize, u32)], own: bool, card: bool) {
        let sel = self.sel;
        let check = self.texts.check(proj, sel);
        let about = self.blocks.about();
        egui::TopBottomPanel::bottom("block_status").show_inside(ui, |ui| {
            ui.horizontal_wrapped(|ui| match &check {
                Ok(()) => {
                    ui.label(RichText::new("✔ No mistakes found").color(Color32::from_rgb(120, 220, 130)));
                }
                Err(e) => {
                    ui.label(RichText::new(format!("⚠ {e}")).color(Color32::from_rgb(255, 140, 110)));
                }
            });
            match about {
                Some((help, code)) => {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(help);
                        ui.label(RichText::new("In JavaScript:").weak());
                        ui.label(RichText::new(code).monospace().color(Color32::from_rgb(255, 220, 140)));
                    });
                }
                None => hint(ui, "Click the words of a block to see what it does."),
            }
        });
        let mut new = None;
        let mut make_own = false;
        egui::ScrollArea::both().id_salt(("block_scroll", format!("{sel:?}"))).auto_shrink([false, false]).show(ui, |ui| {
            if card {
                egui::CollapsingHeader::new(RichText::new("What it is").strong().color(ACCENT)).id_salt(("block_card", own, w.kind)).default_open(!own || w.kind == "monster").show(ui, |ui| {
                    ui.set_max_width(720.0);
                    let changed = match sel {
                        ScriptRef::Item(i) => items_editor::numbers(ui, proj, i),
                        ScriptRef::Player => stats_widgets::player_card(ui, proj),
                        ScriptRef::Object(m, id) => {
                            let set = stats_widgets::object_settings(ui, proj, sh, m, id);
                            for (m, id) in std::iter::once((m, id)).chain(also.iter().copied()) {
                                if let Some(o) = proj.maps.get_mut(m).and_then(|m| m.objects.iter_mut().find(|o| o.id == id)) {
                                    o.params.extend(set.iter().cloned());
                                }
                            }
                            !set.is_empty()
                        }
                        _ => false,
                    };
                    if changed {
                        sh.changed();
                    }
                });
                ui.add_space(6.0);
            }
            new = self.blocks.show(ui, proj, sh, w, text);
            if card {
                let ready = ready_code(proj, sel);
                ui.add_space(10.0);
                let title = if own { "The ready-made script (what you don't make yourself still runs)" } else { "The ready-made script that runs for it" };
                egui::CollapsingHeader::new(title).id_salt(("block_ready", own)).default_open(!own).show(ui, |ui| {
                    if !own && ui.button(RichText::new("✏ Change this script").strong()).on_hover_text("You get a copy of it to change").clicked() {
                        make_own = true;
                    }
                    script_view(ui, ("ready blocks", sel), proj, sh, w, &ready, self.font_size);
                });
            }
            ui.add_space(120.0);
        });
        if make_own {
            let mut t = text.to_string();
            add_code(&mut t, &ready_code(proj, sel));
            new = Some(t);
        }
        if let Some(t) = new {
            // (the numbers on top may have changed in the same moment: they win)
            if text_of(proj, sel) == text || !card || make_own {
                self.texts.of(proj, sel).text = t;
                self.texts.put(proj, sel, also);
            }
            sh.changed();
        }
    }

    /// The ready-made script of a door, a chest, a shop...: to read, with a button to make it yours.
    fn ready_made(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        let sel = self.sel;
        let ScriptRef::Object(m, id) = sel else { return };
        let code = proj.maps[m].objects.iter().find(|o| o.id == id).map(code_of).unwrap_or_default();
        egui::Frame::group(ui.style()).fill(Color32::from_rgb(36, 44, 40)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label("This is the ready-made script. The game really runs it, so this is exactly what happens.");
            ui.horizontal_wrapped(|ui| {
                if ui.button(RichText::new("✏ Change this script").strong()).clicked() {
                    if let Some(o) = proj.maps[m].objects.iter_mut().find(|o| o.id == id) {
                        o.behavior = "custom".into();
                        o.script = code.clone();
                    }
                    sh.changed();
                }
                hint(ui, "Its settings (in the Map tab) become the lines at the top.");
            });
        });
        egui::ScrollArea::vertical().id_salt(("ready_scroll", format!("{sel:?}"))).auto_shrink([false, false]).show(ui, |ui| {
            let w = where_of(proj, sel);
            script_view(ui, ("ready", sel), proj, sh, &w, &code, self.font_size);
        });
    }

    fn insert(&mut self, ctx: &egui::Context, proj: &mut Project, sh: &mut Shared, text: &str) {
        let sel = self.sel;
        let twins = match sel {
            ScriptRef::Object(m, id) => twins(proj, m, id),
            _ => vec![],
        };
        let code = &mut self.texts.of(proj, sel).text;
        let char_idx = self.cursor.unwrap_or_else(|| code.chars().count()).min(code.chars().count());
        let byte = code.char_indices().nth(char_idx).map(|(b, _)| b).unwrap_or(code.len());
        // Put multi-line snippets on their own line, indented like the current line.
        let line_start = code[..byte].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let indent: String = code[line_start..].chars().take_while(|c| *c == ' ' || *c == '\t').collect();
        let at_line_start = code[line_start..byte].trim().is_empty();
        let mut snippet = String::new();
        if text.contains('\n') || !at_line_start {
            if !at_line_start {
                snippet.push('\n');
                snippet.push_str(&indent);
            }
        }
        let body: Vec<&str> = text.lines().collect();
        for (k, l) in body.iter().enumerate() {
            if k > 0 {
                snippet.push('\n');
                snippet.push_str(&indent);
            }
            snippet.push_str(l);
        }
        if text.contains('\n') {
            snippet.push('\n');
            snippet.push_str(&indent);
        }
        code.insert_str(byte, &snippet);
        let also = if self.together && twins.len() > 1 { twins } else { vec![] };
        self.texts.put(proj, sel, &also);
        let new_idx = char_idx + snippet.chars().count();
        self.cursor = Some(new_idx);
        let id = egui::Id::new(("code_edit", format!("{:?}", sel)));
        if let Some(mut state) = egui::text_edit::TextEditState::load(ctx, id) {
            state.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(new_idx))));
            state.store(ctx, id);
        }
        ctx.memory_mut(|m| m.request_focus(id));
        sh.changed();
    }

    fn library(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        if !sh.js && self.sel != ScriptRef::None {
            let on = self.editable(proj, self.sel);
            let text = self.texts.of(proj, self.sel).text.clone();
            let w = where_of(proj, self.sel);
            if !on || self.blocks.open(&w, &text).is_ok() {
                self.blocks.toolbox(ui, &w, on);
                return;
            }
        }
        ui.label(RichText::new("📚 Function Library").strong().size(16.0).color(ACCENT));
        ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("🔍 What do you want to do?  e.g. give item").desired_width(f32::INFINITY));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
            if ui.selectable_label(self.cat.is_none(), "All").clicked() {
                self.cat = None;
            }
            for c in CATEGORIES {
                if ui.selectable_label(self.cat == Some(*c), *c).clicked() {
                    self.cat = if self.cat == Some(*c) { None } else { Some(*c) };
                }
            }
        });
        // Only a few are needed for nearly everything. Searching looks through all of them.
        let easy = self.search.trim().is_empty() && self.cat.is_none() && !self.show_all;
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.show_all, false, "⭐ The easy ones").on_hover_text("With these you can make almost everything");
            ui.selectable_value(&mut self.show_all, true, format!("All {}", api_docs::search("", sh.advanced).len()));
        });
        ui.separator();
        let results: Vec<&'static FnDoc> = if easy {
            api_docs::easy()
        } else {
            api_docs::search(&self.search, sh.advanced).into_iter().filter(|d| self.cat.map(|c| d.cat == c).unwrap_or(true)).take(90).collect()
        };
        let can_insert = self.editable(proj, self.sel);
        let mut to_insert: Option<String> = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            if results.is_empty() {
                hint(ui, "Nothing found. Try other words, like \"move\", \"item\", \"sound\" or \"random\".");
            }
            let mut last_cat = "";
            for d in results {
                if self.search.trim().is_empty() && d.cat != last_cat {
                    last_cat = d.cat;
                    ui.add_space(4.0);
                    ui.label(RichText::new(d.cat).strong().color(Color32::from_rgb(140, 180, 255)));
                }
                let open = self.expanded == Some(d.name);
                let frame = egui::Frame::group(ui.style()).fill(if open { Color32::from_rgb(40, 44, 58) } else { Color32::from_rgb(34, 36, 46) });
                frame.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let r1 = ui
                        .horizontal(|ui| {
                            let r = ui.add(egui::Label::new(RichText::new(d.sig).monospace().strong().color(Color32::from_rgb(255, 220, 140))).selectable(false).sense(egui::Sense::click()));
                            if d.advanced {
                                ui.label(RichText::new("advanced").small().weak());
                            }
                            r
                        })
                        .inner;
                    let r2 = ui.add(egui::Label::new(d.desc).selectable(false).sense(egui::Sense::click()));
                    if r1.clicked() || r2.clicked() {
                        self.expanded = if open { None } else { Some(d.name) };
                    }
                    if (r1.double_clicked() || r2.double_clicked()) && can_insert {
                        to_insert = Some(d.example.to_string());
                    }
                    if open {
                        ui.add_space(2.0);
                        ui.label(RichText::new("Example:").weak());
                        egui::Frame::none().fill(Color32::from_rgb(22, 23, 30)).inner_margin(6.0).rounding(4.0).show(ui, |ui| {
                            ui.label(RichText::new(d.example).monospace());
                        });
                        ui.horizontal(|ui| {
                            if ui.add_enabled(can_insert, egui::Button::new("⬅ Insert example")).clicked() {
                                to_insert = Some(d.example.to_string());
                            }
                            if ui.add_enabled(can_insert, egui::Button::new("⬅ Insert")).on_hover_text(d.sig).clicked() {
                                to_insert = Some(d.sig.to_string());
                            }
                        });
                    }
                });
            }
        });
        if let Some(t) = to_insert {
            let ctx = ui.ctx().clone();
            self.insert(&ctx, proj, sh, &t);
        }
    }
}

/// Which ideas fit this script?
fn recipe_kind(proj: &Project, r: ScriptRef) -> &'static [&'static str] {
    match r {
        ScriptRef::Object(m, id) => match proj.maps.get(m).and_then(|m| m.objects.iter().find(|o| o.id == id)).map(|o| o.behavior.as_str()) {
            Some("enemy") => &["monster"],
            Some("custom") => &["thing"],
            _ => &[],
        },
        ScriptRef::Map(_) => &["map"],
        ScriptRef::Game => &["game"],
        ScriptRef::Item(i) if proj.items.get(i).is_some_and(|i| i.kind == crate::items::Kind::Weapon) => &["item", "weapon"],
        ScriptRef::Item(_) => &["item"],
        _ => &[],
    }
}

/// A menu with small finished scripts. Gives back the one that was clicked.
pub fn ideas(ui: &mut egui::Ui, on: &[&str]) -> Option<String> {
    let mut v = api_docs::RECIPES.iter().filter(|r| on.contains(&r.on)).peekable();
    v.peek()?;
    let mut got = None;
    ui.menu_button("💡 Ideas", |ui| {
        ui.set_min_width(260.0);
        for r in v {
            if ui.button(r.title).on_hover_text(r.code).clicked() {
                got = Some(r.code.to_string());
                ui.close_menu();
            }
        }
    });
    got
}

/// Put code below what is there already.
pub fn add_code(text: &mut String, code: &str) {
    if !text.trim().is_empty() {
        *text = format!("{}\n\n", text.trim_end());
    } else {
        text.clear();
    }
    text.push_str(code);
}

/// The code that runs when there is no own code.
fn ready_code(proj: &Project, r: ScriptRef) -> String {
    match r {
        ScriptRef::Player => actions::PLAYER.to_string(),
        ScriptRef::Item(i) => proj.items.get(i).map(|i| i.ready().to_string()).unwrap_or_default(),
        ScriptRef::Object(m, id) => proj.maps.get(m).and_then(|m| m.objects.iter().find(|o| o.id == id)).map(|o| actions::code(&o.behavior, &o.params)).unwrap_or_default(),
        _ => String::new(),
    }
}

/// The function the cursor is in: `give` in `give("Apple", |2)`.
fn doc_at(code: &str, cursor: Option<usize>) -> Option<&'static FnDoc> {
    let at = cursor?;
    let byte = code.char_indices().nth(at).map(|(b, _)| b).unwrap_or(code.len());
    let start = code[..byte].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let end = code[byte..].find('\n').map(|i| i + byte).unwrap_or(code.len());
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '.';
    // the word itself, then the call around it
    let left = code[start..byte].rfind(|c: char| !word(c)).map(|i| start + i + 1).unwrap_or(start);
    let right = code[byte..end].find(|c: char| !word(c)).map(|i| byte + i).unwrap_or(end);
    // player.give, me.walk (also as nell.walk), or a plain word
    let find = |w: &str| {
        let last = w.rsplit('.').next().unwrap_or(w);
        let mine = format!("me.{last}");
        let of = |n: &str| api_docs::DOCS.iter().find(|d| d.name == n);
        of(w).or_else(|| w.contains('.').then(|| of(&mine)).flatten()).or_else(|| of(last)).or_else(|| (w.starts_with("player.") && last.len() > 1).then(|| api_docs::DOCS.iter().find(|d| d.sig.contains(w))).flatten())
    };
    if let Some(d) = find(&code[left.min(right)..right]) {
        return Some(d);
    }
    let mut depth = 0;
    for (i, c) in code[start..byte].char_indices().rev() {
        match c {
            ')' => depth += 1,
            '(' if depth > 0 => depth -= 1,
            '(' => {
                let stop = start + i;
                let from = code[start..stop].rfind(|c: char| !word(c)).map(|i| start + i + 1).unwrap_or(start);
                return find(&code[from..stop]);
            }
            _ => {}
        }
    }
    None
}

/// Code to look at: numbers, colors, no typing.
pub fn code_view(ui: &mut egui::Ui, id: impl std::hash::Hash, code: &str, size: f32) {
    let mut layouter = move |ui: &egui::Ui, text: &str, wrap: f32| {
        let mut job = highlight(text, size, None);
        job.wrap.max_width = wrap;
        ui.fonts(|f| f.layout_job(job))
    };
    let mut view: &str = code.trim_end();
    egui::TextEdit::multiline(&mut view).id(egui::Id::new(("view", id))).code_editor().font(FontId::monospace(size)).desired_rows(2).desired_width(f32::INFINITY).layouter(&mut layouter).show(ui);
}

/// "Blocks | JavaScript": how all scripts are shown.
pub fn mode_switch(ui: &mut egui::Ui, sh: &mut Shared) {
    egui::Frame::none().fill(Color32::from_rgb(28, 30, 40)).rounding(6.0).inner_margin(3.0).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut sh.js, false, RichText::new("▣ Blocks").strong()).on_hover_text("Scripts as sentences you drag together");
            ui.selectable_value(&mut sh.js, true, RichText::new("📝 JavaScript").strong()).on_hover_text("The same scripts as code, for more advanced things");
        });
    });
}

/// What kind of script it is, for the blocks.
pub fn where_of(proj: &Project, r: ScriptRef) -> Where {
    let id = egui::Id::new(("blocks", r));
    let make = |kind, plain, first, me: String, map| Where { kind, plain, first, me, map, id };
    match r {
        ScriptRef::Object(m, oid) => {
            let o = proj.maps.get(m).and_then(|m| m.objects.iter().find(|o| o.id == oid));
            let me = o.map(|o| o.name.trim().to_string()).filter(|n| !n.is_empty()).unwrap_or_else(|| "this one".into());
            let (kind, first) = match o.map(|o| o.behavior.as_str()).unwrap_or("") {
                "enemy" => ("monster", "defeated"),
                "pot" | "bush" => ("pot", "broken"),
                "shutter" => ("shutter", "update"),
                _ => ("thing", "interact"),
            };
            make(kind, "interact", first, me, Some(m))
        }
        ScriptRef::Map(m) => make("map", "enter", "enter", "the map".into(), Some(m)),
        ScriptRef::Player => make("player", "interact", "pressF", "the player".into(), None),
        ScriptRef::Item(i) => {
            let it = proj.items.get(i);
            let weapon = it.is_some_and(|i| i.kind == crate::items::Kind::Weapon);
            let plain = it.map_or("got", |i| i.plain());
            make(if weapon { "weapon" } else { "item" }, plain, if weapon { "hit" } else { plain }, it.map(|i| i.name.clone()).unwrap_or_default(), None)
        }
        _ => make("game", "startGame", "startGame", "the game".into(), None),
    }
}

/// A script to look at: as blocks or as code.
pub fn script_view(ui: &mut egui::Ui, id: impl std::hash::Hash, proj: &Project, sh: &mut Shared, w: &Where, code: &str, size: f32) {
    if sh.js || !BlocksUi::view(ui, proj, sh, w, code) {
        code_view(ui, id, code, size);
    }
}

/// The text of an item in a small box: what it is, and its code. True = it changed.
#[allow(clippy::too_many_arguments)]
pub fn item_box(ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared, texts: &mut Texts, blocks: &mut BlocksUi, i: usize, add: Option<&str>, size: f32) -> bool {
    let r = ScriptRef::Item(i);
    let _ = texts.of(proj, r);
    if !sh.js {
        let w = where_of(proj, r);
        let mut text = texts.of(proj, r).text.clone();
        if let Some(code) = add {
            add_code(&mut text, code);
        }
        if blocks.open(&w, &text).is_ok() {
            let new = blocks.show(ui, proj, sh, &w, &text).or(add.map(|_| text));
            let changed = new.is_some();
            if let Some(t) = new {
                texts.of(proj, r).text = t;
                texts.put(proj, r, &[]);
            }
            match texts.check(proj, r) {
                Ok(()) => ui.label(RichText::new("✔ No mistakes found").color(Color32::from_rgb(120, 220, 130))),
                Err(e) => ui.label(RichText::new(format!("⚠ {e}")).color(Color32::from_rgb(255, 140, 110))),
            };
            return changed;
        }
        hint(ui, "There is a mistake in this script, so here it is as JavaScript. When it is gone, the blocks are back.");
    } else {
        hint(ui, "The first lines are the settings from above, as text: change them here or there. Below them you can write code.");
    }
    let check = texts.check(proj, r);
    let err = check.as_ref().err().and_then(|e| find_line(e));
    let t = texts.of(proj, r);
    if let Some(code) = add {
        add_code(&mut t.text, code);
    }
    let mut layouter = move |ui: &egui::Ui, text: &str, wrap: f32| {
        let mut job = highlight(text, size, err);
        job.wrap.max_width = wrap;
        ui.fonts(|f| f.layout_job(job))
    };
    let out = egui::TextEdit::multiline(&mut t.text).id(egui::Id::new(("box", i))).code_editor().font(FontId::monospace(size)).desired_rows(8).desired_width(f32::INFINITY).lock_focus(true).layouter(&mut layouter).show(ui);
    let here = doc_at(&t.text, out.cursor_range.map(|c| c.primary.ccursor.index));
    let changed = out.response.changed() || add.is_some();
    if changed {
        texts.put(proj, r, &[]);
    }
    ui.horizontal_wrapped(|ui| match &check {
        Ok(()) => {
            ui.label(RichText::new("✔ No mistakes found").color(Color32::from_rgb(120, 220, 130)));
            if let Some(d) = here {
                ui.label(RichText::new(d.sig).monospace().color(Color32::from_rgb(255, 220, 140)));
                ui.label(RichText::new(d.desc).weak());
            }
        }
        Err(e) => {
            ui.label(RichText::new(format!("⚠ {e}")).color(Color32::from_rgb(255, 140, 110)));
        }
    });
    changed
}

/// Find "line N" in an error message.
fn find_line(e: &str) -> Option<usize> {
    let i = e.find("line ")?;
    let digits: String = e[i + 5..].chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

/// Words of the engine: they get their own color.
fn is_api(word: &str) -> bool {
    matches!(word, "player" | "me" | "game" | "item" | "settings" | "console" | "Math") || api_docs::DOCS.iter().any(|d| d.name == word) || crate::script::is_api(&crate::lua_to_js::snake(word))
}

/// Colors for the code.
pub fn highlight(text: &str, size: f32, err_line: Option<usize>) -> LayoutJob {
    use crate::js::Paint;
    let font = FontId::monospace(size);
    let err_bg = Color32::from_rgba_unmultiplied(200, 50, 50, 60);
    let mut job = LayoutJob::default();
    let mut line = 1usize;
    for (from, to, kind) in crate::js::paint(text) {
        let s = &text[from..to];
        let color = match kind {
            Paint::Comment => Color32::from_rgb(110, 118, 140),
            Paint::Text => Color32::from_rgb(170, 225, 120),
            Paint::Number => Color32::from_rgb(255, 190, 110),
            Paint::Keyword => Color32::from_rgb(255, 130, 170),
            Paint::Setting => Color32::from_rgb(255, 220, 140),
            Paint::Name if is_api(s) => Color32::from_rgb(120, 200, 255),
            _ => Color32::from_rgb(220, 222, 230),
        };
        for part in s.split_inclusive('\n') {
            let mut f = TextFormat::simple(font.clone(), color);
            if Some(line) == err_line {
                f.background = err_bg;
            }
            job.append(part, 0.0, f);
            line += part.ends_with('\n') as usize;
        }
    }
    job
}

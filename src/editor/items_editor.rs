//! The Items tab: everything the player can carry, eat, use or wear.
//! One item = a picture, a kind, one number, how it moves, and (if you want) a little script.

use super::*;
use crate::gear;
use crate::items::{self, Item, Kind};

#[derive(Default)]
pub struct ItemsEditor {
    pub sel: Option<usize>,
    find: String,
    /// The shelf of the texture pack is open.
    pub shelf: bool,
    shelf_find: String,
    /// The name while it is being typed.
    name: Option<(usize, String)>,
    /// What the player in the picture wears.
    pub try_on: Vec<String>,
    doll: Option<(Img, TextureHandle)>,
    confirm: bool,
    texts: script_editor::Texts,
    blocks: blocks_ui::BlocksUi,
}

const HOOKS: [(&str, &str, &str); 3] = [
    ("interact", "When the player uses it", "interact() runs when the player chooses it in the item menu, or presses V."),
    ("got", "When the player gets it", "got() runs each time the player gets one, after the message."),
    ("hit", "When it hits something", "hit(target) runs for everything this weapon hits. target is what was hit."),
];

impl ItemsEditor {
    pub fn show(&mut self, ctx: &egui::Context, proj: &mut Project, sh: &mut Shared) {
        items::collect(proj);
        if self.sel.is_some_and(|i| i >= proj.items.len()) {
            self.sel = None;
        }
        egui::SidePanel::left("items_left").resizable(true).default_width(220.0).width_range(170.0..=340.0).show(ctx, |ui| self.list(ui, proj, sh));
        egui::CentralPanel::default().show(ctx, |ui| match self.sel {
            Some(i) if !self.shelf => {
                egui::ScrollArea::vertical().id_salt(("item", i)).auto_shrink([false, false]).show(ui, |ui| {
                    ui.set_max_width(700.0);
                    self.details(ui, proj, sh, i);
                });
            }
            _ => self.pack_shelf(ui, proj, sh),
        });
    }

    pub fn pick(&mut self, i: usize) {
        self.sel = Some(i);
        self.shelf = false;
        self.confirm = false;
        self.name = None;
    }

    fn list(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        ui.add_space(4.0);
        if ui.add_sized(vec2(ui.available_width(), 28.0), egui::Button::new(RichText::new("🎒 From the texture pack").strong())).on_hover_text("Finished items: swords, armor, food, keys... One click and the game has it.").clicked() {
            self.shelf = true;
        }
        if ui.add_sized(vec2(ui.available_width(), 26.0), egui::Button::new("+ New item")).clicked() {
            let name = Project::unique_name(proj.items.iter().map(|i| i.name.clone()), "New Item");
            proj.items.push(Item { name, ..Default::default() });
            self.pick(proj.items.len() - 1);
            sh.changed();
        }
        ui.add(egui::TextEdit::singleline(&mut self.find).hint_text("🔍 find").desired_width(f32::INFINITY));
        let find = self.find.trim().to_lowercase();
        let mut go = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            for kind in [Kind::Weapon, Kind::Shield, Kind::Head, Kind::Body, Kind::Food, Kind::Tool, Kind::Thing] {
                let mut v: Vec<usize> = (0..proj.items.len()).filter(|&i| proj.items[i].kind == kind && proj.items[i].name.to_lowercase().contains(&find)).collect();
                v.sort_by_key(|&i| proj.items[i].name.to_lowercase());
                if v.is_empty() {
                    continue;
                }
                section(ui, &format!("{} {}", kind.icon(), kind.name()));
                for i in v {
                    let it = &proj.items[i];
                    ui.horizontal(|ui| {
                        let a = match items::pic(proj, &it.name) {
                            Some(s) => sprite_thumb(ui, &sh.tex, s, 0, 24.0).clicked(),
                            None => ui.add_sized(vec2(24.0, 24.0), egui::Label::new(kind.icon()).selectable(false).sense(egui::Sense::click())).clicked(),
                        };
                        let t = format!("{}{}", it.name, if it.script.trim().is_empty() { "" } else { " 📜" });
                        if ui.selectable_label(self.sel == Some(i) && !self.shelf, t).clicked() || a {
                            go = Some(i);
                        }
                    });
                }
            }
        });
        if let Some(i) = go {
            self.pick(i);
        }
    }

    fn details(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared, i: usize) {
        let mut changed = false;
        let mut gone = false;
        // ---- picture, name, kind ----
        ui.horizontal_top(|ui| {
            let cur = items::pic(proj, &proj.items[i].name);
            if let Some(p) = style_picker::picture_button(ui, proj, sh, "item_pic", cur, 76.0) {
                proj.items[i].pic = if proj.sprites[p].name == proj.items[i].name { String::new() } else { proj.sprites[p].name.clone() };
                changed = true;
            }
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    let mut name = match &self.name {
                        Some((k, n)) if *k == i => n.clone(),
                        _ => proj.items[i].name.clone(),
                    };
                    let r = ui.add(egui::TextEdit::singleline(&mut name).desired_width(200.0).font(egui::TextStyle::Heading));
                    if r.changed() {
                        self.name = Some((i, name.clone()));
                    }
                    if r.lost_focus() {
                        let new = name.trim().to_string();
                        if !new.is_empty() && items::index(proj, &new).map_or(true, |k| k == i) {
                            changed |= new != proj.items[i].name;
                            items::rename(proj, i, &new);
                        } else if !new.is_empty() {
                            sh.set_status(format!("There is a {new} already."), ui.ctx());
                        }
                        self.name = None;
                    }
                    if let Some(p) = cur {
                        if ui.button("🎨 Draw").on_hover_text("Change its picture in the Sprites tab").clicked() {
                            sh.goto = Some(Goto::EditSprite(p));
                        }
                    }
                    if ui.button("📍 Put it on the map").on_hover_text("Then click on the map. The player picks it up by walking over it.").clicked() {
                        sh.goto = Some(Goto::PlaceItem(proj.items[i].name.clone()));
                    }
                    if ui.button(if self.confirm { "Really delete?" } else { "🗑" }).on_hover_text("Delete this item").clicked() {
                        gone = self.confirm;
                        self.confirm = true;
                    }
                });
                let it = &mut proj.items[i];
                let before = it.kind;
                ui.horizontal_wrapped(|ui| {
                    for k in Kind::ALL {
                        changed |= ui.selectable_value(&mut it.kind, k, format!("{} {}", k.icon(), k.name())).on_hover_text(k.about()).changed();
                    }
                });
                if it.kind != before && it.power == 0 {
                    it.power = match it.kind {
                        Kind::Food => 2,
                        Kind::Weapon => 1,
                        k if k.worn() => 10,
                        _ => 0,
                    };
                }
                hint(ui, it.kind.about());
            });
        });
        if gone {
            let name = proj.items.remove(i).name;
            items::collect(proj);
            if items::index(proj, &name).is_some() {
                sh.set_status(format!("{name} is still used in the game, so it stays as a plain thing."), ui.ctx());
            }
            self.sel = None;
            self.confirm = false;
            sh.changed();
            return;
        }

        // ---- what its numbers do ----
        ui.add_space(4.0);
        changed |= numbers(ui, proj, i);
        ui.horizontal(|ui| {
            ui.label("The player reads:");
            let it = &mut proj.items[i];
            let about = Item { text: String::new(), ..it.clone() }.about();
            changed |= ui.add(egui::TextEdit::singleline(&mut it.text).hint_text(about).desired_width(400.0)).changed();
        });
        let name = proj.items[i].name.clone();
        ui.horizontal(|ui| {
            ui.label("Price in shops:");
            changed |= ui.add(egui::DragValue::new(&mut proj.items[i].price).range(0..=99999).suffix(" Gold")).changed();
            ui.add_space(12.0);
            ui.label("A new game starts with:");
            let mut n = items::start_count(proj, &name);
            if ui.add(egui::DragValue::new(&mut n).range(0..=9999)).changed() {
                items::set_start_count(proj, &name, n);
                changed = true;
            }
        });

        // ---- how it moves ----
        if proj.items[i].kind == Kind::Weapon {
            section(ui, "How the player uses it");
            let it = proj.items[i].clone();
            if let Some((s, p)) = style_picker::swings(ui, sh, proj, &it) {
                (proj.items[i].swing, proj.items[i].pace) = (s, p);
                changed = true;
            }
        }
        if let Some(p) = items::pic(proj, &name) {
            section(ui, "How it moves when it lies on the map");
            let mut anim = proj.items[i].anim;
            changed |= style_picker::loops(ui, sh, "item", &proj.sprites[p], &mut anim, None);
            proj.items[i].anim = anim;
        }
        if proj.items[i].kind.worn() {
            changed |= self.on_the_player(ui, proj, sh, i);
        }

        // ---- script ----
        section(ui, "What it does");
        changed |= self.script(ui, proj, sh, i);
        ui.add_space(20.0);
        if changed {
            sh.changed();
        }
    }

    /// How it looks on the player, with a doll that tries it on.
    fn on_the_player(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared, i: usize) -> bool {
        section(ui, "On the player");
        let mut changed = false;
        let name = proj.items[i].name.clone();
        self.try_on.retain(|t| gear::find(proj, t).is_some());
        gear::put_on(proj, &mut self.try_on, &name);
        self.doll(ui, proj);
        ui.horizontal(|ui| {
            ui.label("Its picture on the player:");
            let mut look = proj.items[i].look.clone();
            if sprite_picker(ui, "item_look", &mut look, proj, &sh.tex, true) {
                proj.items[i].look = look;
                changed = true;
            }
            tip(ui, "A sprite of 8 pictures (like a person), drawn over the player. Copy a \"(worn)\" sprite to make your own.");
            let others: Vec<String> = self.try_on.iter().filter(|t| **t != name).cloned().collect();
            if !others.is_empty() && ui.button("Only this one").on_hover_text(format!("Also on: {}", others.join(", "))).clicked() {
                self.try_on.clear();
            }
        });
        changed |= ui.checkbox(&mut proj.settings.auto_wear, "New clothes and weapons go on right away").on_hover_text("For all items. Only when the player has nothing in that place yet.").changed();
        changed
    }

    fn doll(&mut self, ui: &mut egui::Ui, proj: &Project) {
        let Some(si) = proj.sprite_index(&proj.settings.player_sprite) else { return };
        let mut sheet = Img::new(4 * 34, 36);
        for (k, f) in [0usize, 4, 2, 6].into_iter().enumerate() {
            let s = &proj.sprites[si];
            if let Some(hero) = s.frames.get(f).or(s.frames.first()) {
                let img = gear::dress(proj, &self.try_on, hero, f, false);
                let (ox, oy) = (k * 34 + 17 - (img.w / 2).min(17), 36usize.saturating_sub(img.h + 1));
                for y in 0..img.h.min(36 - oy) {
                    for x in 0..img.w.min(sheet.w - ox) {
                        sheet.px[(y + oy) * sheet.w + x + ox] = img.px[y * img.w + x];
                    }
                }
            }
        }
        if self.doll.as_ref().map(|d| d.0 != sheet).unwrap_or(true) {
            let ci = ColorImage::from_rgba_unmultiplied([sheet.w, sheet.h], &sheet.to_rgba_bytes());
            let tex = ui.ctx().load_texture("item_doll", ci, egui::TextureOptions::NEAREST);
            self.doll = Some((sheet, tex));
        }
        if let Some((img, tex)) = &self.doll {
            let (r, _) = ui.allocate_exact_size(vec2(img.w as f32 * 3.0, img.h as f32 * 3.0), egui::Sense::hover());
            ui.painter().rect_filled(r, 4.0, Color32::from_rgb(98, 150, 84));
            ui.painter().image(tex.id(), r, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
        }
    }

    fn script(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared, i: usize) -> bool {
        let mut add: Option<String> = None;
        let it = &mut proj.items[i];
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            script_editor::mode_switch(ui, sh);
            for (f, label, about) in HOOKS {
                if f == "hit" && it.kind != Kind::Weapon {
                    continue;
                }
                let have = it.has(f);
                if ui.add_enabled(!have, egui::Button::new(format!("{} {label}", if have { "✔" } else { "+" }))).on_hover_text(about).clicked() {
                    let plain = it.plain();
                    add_hook(&mut it.script, plain, f);
                    changed = true;
                }
            }
            add = script_editor::ideas(ui, if it.kind == Kind::Weapon { &["weapon", "item"] } else { &["item"] });
            if ui.button("📜 Open in Scripts").on_hover_text("More room, and the list of all functions").clicked() {
                sh.goto = Some(Goto::ItemScript(i));
            }
        });
        changed |= script_editor::item_box(ui, proj, sh, &mut self.texts, &mut self.blocks, i, add.as_deref(), 13.0);
        let it = &proj.items[i];
        if !it.has_use() {
            let ready = it.ready();
            let w = script_editor::where_of(proj, script_editor::ScriptRef::Item(i));
            egui::CollapsingHeader::new("The ready-made script that runs for it").id_salt("item_ready_head").default_open(proj.items[i].script.trim().is_empty()).show(ui, |ui| {
                script_editor::script_view(ui, "item_ready", proj, sh, &w, ready, 13.0);
            });
        }
        changed
    }

    /// All items of the texture pack. One click: the game has it.
    fn pack_shelf(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("🎒 Items of the texture pack").strong().size(18.0).color(ACCENT));
            ui.add(egui::TextEdit::singleline(&mut self.shelf_find).hint_text("🔍 find").desired_width(140.0));
            if self.sel.is_some() && ui.button("✖ Close").clicked() {
                self.shelf = false;
            }
        });
        hint(ui, "Click one and the game has it, ready to use. Change anything you like after that.");
        let pack = crate::pack::get();
        let tex = sh.pack_texture(ui.ctx());
        let (tw, th) = (pack.img.w as f32, pack.img.h as f32);
        let find = self.shelf_find.trim().to_lowercase();
        let mut groups: Vec<&str> = vec![];
        for p in pack.pieces.iter().filter(|p| p.kind == "item") {
            if !groups.contains(&p.group.as_str()) {
                groups.push(&p.group);
            }
        }
        let mut go = None;
        egui::ScrollArea::vertical().id_salt("shelf").auto_shrink([false, false]).show(ui, |ui| {
            for g in groups {
                let v: Vec<&crate::pack::Piece> = pack.pieces.iter().filter(|p| p.kind == "item" && p.group == g && p.name.to_lowercase().contains(&find)).collect();
                if v.is_empty() {
                    continue;
                }
                section(ui, g);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                    for p in v {
                        let (r, resp) = ui.allocate_exact_size(vec2(52.0, 52.0), egui::Sense::click());
                        ui.painter().rect_filled(r, 4.0, if resp.hovered() { Color32::from_rgb(98, 150, 84) } else { Color32::from_rgb(74, 112, 66) });
                        let (x, y) = (p.at[0].0 as f32 * 16.0, p.at[0].1 as f32 * 16.0);
                        let uv = Rect::from_min_max(egui::pos2(x / tw, y / th), egui::pos2((x + p.w as f32 * 16.0) / tw, (y + p.h as f32 * 16.0) / th));
                        ui.painter().image(tex, r.shrink(2.0), uv, Color32::WHITE);
                        if items::index(proj, &p.name).is_some() {
                            ui.painter().rect_stroke(r, 4.0, egui::Stroke::new(2.0, ACCENT));
                        }
                        if resp.on_hover_text(&p.name).clicked() {
                            go = Some(p.name.clone());
                        }
                    }
                });
            }
        });
        if let Some(n) = go {
            let had = proj.items.len();
            if let Some(i) = items::add_from_pack(proj, &n) {
                if proj.items.len() > had {
                    sh.changed();
                }
                self.pick(i);
            }
        }
    }
}

/// "❤❤ ½" for 5 half hearts.
fn hearts(half: i32) -> String {
    let whole: String = std::iter::repeat('❤').take((half / 2).max(0) as usize).collect();
    if half % 2 == 1 { format!("{whole} ½").trim().to_string() } else { whole }
}

/// Add a new function to the script of an item. `plain`: what its lines are without a function.
pub fn add_hook(code: &mut String, plain: &str, f: &str) {
    use crate::js::{compile, Mode};
    let head = match f {
        "got" => "got() {\n  say(\"Wow! What is this?\")\n}\n",
        "interact" => "interact() {\n  say(item.text)\n}\n",
        _ => "hit(target) {\n  target.emote(\"!\")\n}\n",
    };
    // plain lines become a function of their own first, so both keep working
    let lines_only = compile(code, Mode::Script).is_ok_and(|c| c.functions.is_empty()) && compile(code, Mode::Plain(plain)).is_ok_and(|c| !c.functions.is_empty());
    if lines_only {
        let first = if f == plain { if f == "got" { "interact" } else { "got" } } else { plain };
        let lines: Vec<String> = code.trim_end().lines().map(|l| if l.trim().is_empty() { String::new() } else { format!("  {l}") }).collect();
        *code = format!("{first}() {{\n{}\n}}\n", lines.join("\n"));
    }
    script_editor::add_code(code, head);
}

/// What an item does, in numbers, each with what it means. Also in the block view of the Scripts tab.
pub fn numbers(ui: &mut egui::Ui, proj: &mut Project, i: usize) -> bool {
    let mut changed = false;
    let mut means = None;
    let it = &mut proj.items[i];
    match it.kind {
        Kind::Food => {
            ui.horizontal(|ui| {
                ui.label("It heals");
                changed |= ui.add(egui::Slider::new(&mut it.power, 1..=20).show_value(false)).changed();
                ui.label(RichText::new(hearts(it.power)).color(Color32::from_rgb(240, 90, 100)));
                stats_widgets::means(ui, &format!("{} points: the player gets {} back", it.power, explain::hearts(it.power as f64)));
            });
        }
        Kind::Weapon => {
            ui.horizontal(|ui| {
                ui.label("It hits");
                changed |= ui.add(egui::Slider::new(&mut it.power, 0..=10).show_value(false)).changed();
                ui.label(format!("{} damage", it.damage()));
            });
            means = Some(true);
        }
        k if k.worn() => {
            ui.horizontal(|ui| {
                ui.label("It stops");
                changed |= ui.add(egui::Slider::new(&mut it.power, 0..=90).show_value(false)).changed();
                ui.label(format!("{} of 100 hits", it.power));
            });
            means = Some(false);
        }
        _ => {}
    }
    match means {
        Some(true) => stats_widgets::means(ui, &explain::weapon(proj, &proj.items[i])),
        Some(false) => stats_widgets::means(ui, &explain::armor(proj.items[i].power as f64)),
        None => {}
    }
    let it = &mut proj.items[i];
    ui.horizontal_wrapped(|ui| {
        ui.label(if it.kind == Kind::Food { "It also makes the player:" } else if it.kind == Kind::Weapon { "What it hits also gets:" } else { "Its effect:" });
        changed |= stats_widgets::effects(ui, "item_effect", &mut it.effect);
        if !matches!(it.kind, Kind::Food | Kind::Weapon) && !it.effect.is_empty() {
            hint(ui, "for your code: player.status(item.effect)");
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.label(if it.kind.worn() { "While the player has it on:" } else { "While the player carries it:" });
        changed |= stats_widgets::bonus(ui, &mut it.bonus);
    });
    changed
}

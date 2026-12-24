//! Pixel art editor for tiles, characters and objects.

use super::*;
use eframe::egui::{Key, PointerButton, Pos2, Sense, Stroke};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Asset {
    Tile(usize),
    Sprite(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PTool {
    Pencil,
    Eraser,
    Fill,
    Picker,
    Line,
    Rect,
}

impl PTool {
    const ALL: [PTool; 6] = [PTool::Pencil, PTool::Eraser, PTool::Fill, PTool::Picker, PTool::Line, PTool::Rect];
    fn label(self) -> &'static str {
        match self {
            PTool::Pencil => "✏ Pencil",
            PTool::Eraser => "✖ Eraser",
            PTool::Fill => "💧 Fill",
            PTool::Picker => "🎯 Pick color",
            PTool::Line => "📏 Line",
            PTool::Rect => "⬜ Box",
        }
    }
    fn key(self) -> Key {
        match self {
            PTool::Pencil => Key::B,
            PTool::Eraser => Key::E,
            PTool::Fill => Key::G,
            PTool::Picker => Key::I,
            PTool::Line => Key::L,
            PTool::Rect => Key::R,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ListTab {
    Tiles,
    Characters,
    Things,
}

pub struct SpriteEditor {
    sel: Asset,
    frame: usize,
    tool: PTool,
    color: Color,
    palette: Vec<Color>,
    undo: Vec<(Asset, usize, Img)>,
    redo: Vec<(Asset, usize, Img)>,
    stroke: bool,
    stroke_start: Option<(i32, i32)>,
    last: Option<(i32, i32)>,
    before: Option<Img>,
    stroke_color: Color,
    mirror: bool,
    grid: bool,
    onion: bool,
    list: ListTab,
    filter: String,
    rename: String,
    rename_for: Option<Asset>,
    confirm_delete: bool,
    clipboard: Option<Img>,
    fix_list: bool,
}

impl Default for SpriteEditor {
    fn default() -> Self {
        SpriteEditor {
            sel: Asset::Tile(0),
            frame: 0,
            tool: PTool::Pencil,
            color: rgba(32, 28, 40, 255),
            palette: crate::art::default_palette(),
            undo: vec![],
            redo: vec![],
            stroke: false,
            stroke_start: None,
            last: None,
            before: None,
            stroke_color: 0,
            mirror: false,
            grid: true,
            onion: false,
            list: ListTab::Tiles,
            filter: String::new(),
            rename: String::new(),
            rename_for: None,
            confirm_delete: false,
            clipboard: None,
            fix_list: false,
        }
    }
}

fn frames_of(proj: &Project, a: Asset) -> Option<&Vec<Img>> {
    match a {
        Asset::Tile(i) => proj.tiles.get(i).map(|t| &t.frames),
        Asset::Sprite(i) => proj.sprites.get(i).map(|s| &s.frames),
    }
}
fn frames_mut(proj: &mut Project, a: Asset) -> Option<&mut Vec<Img>> {
    match a {
        Asset::Tile(i) => proj.tiles.get_mut(i).map(|t| &mut t.frames),
        Asset::Sprite(i) => proj.sprites.get_mut(i).map(|s| &mut s.frames),
    }
}

impl SpriteEditor {
    /// Select something to edit and show its list.
    pub fn select(&mut self, a: Asset) {
        self.sel = a;
        self.frame = 0;
        self.rename_for = None;
        self.fix_list = true;
    }

    fn valid(&self, proj: &Project) -> bool {
        frames_of(proj, self.sel).map(|f| !f.is_empty()).unwrap_or(false)
    }

    fn name_of(&self, proj: &Project) -> String {
        match self.sel {
            Asset::Tile(i) => proj.tiles.get(i).map(|t| t.name.clone()),
            Asset::Sprite(i) => proj.sprites.get(i).map(|s| s.name.clone()),
        }
        .unwrap_or_default()
    }

    fn push_undo(&mut self, proj: &Project) {
        if let Some(img) = frames_of(proj, self.sel).and_then(|f| f.get(self.frame)) {
            self.undo.push((self.sel, self.frame, img.clone()));
            if self.undo.len() > 100 {
                self.undo.remove(0);
            }
            self.redo.clear();
        }
    }

    fn swap_history(proj: &mut Project, sh: &mut Shared, from: &mut Vec<(Asset, usize, Img)>, to: &mut Vec<(Asset, usize, Img)>) -> Option<(Asset, usize)> {
        let (a, f, img) = from.pop()?;
        let slot = frames_mut(proj, a)?.get_mut(f)?;
        let old = std::mem::replace(slot, img);
        to.push((a, f, old));
        sh.tex.dirty = true;
        sh.changed();
        Some((a, f))
    }

    fn do_undo(&mut self, proj: &mut Project, sh: &mut Shared) {
        if let Some((a, f)) = Self::swap_history(proj, sh, &mut self.undo, &mut self.redo) {
            self.sel = a;
            self.frame = f;
        }
    }
    fn do_redo(&mut self, proj: &mut Project, sh: &mut Shared) {
        if let Some((a, f)) = Self::swap_history(proj, sh, &mut self.redo, &mut self.undo) {
            self.sel = a;
            self.frame = f;
        }
    }

    /// Apply a whole-image change to the current frame (with undo).
    fn modify(&mut self, proj: &mut Project, sh: &mut Shared, f: impl FnOnce(&Img) -> Img) {
        self.push_undo(proj);
        let frame = self.frame;
        if let Some(img) = frames_mut(proj, self.sel).and_then(|v| v.get_mut(frame)) {
            *img = f(img);
            sh.tex.dirty = true;
            sh.changed();
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, proj: &mut Project, sh: &mut Shared) {
        if !self.valid(proj) {
            self.sel = if !proj.tiles.is_empty() { Asset::Tile(0) } else { Asset::Sprite(0) };
            self.frame = 0;
        }
        if self.fix_list {
            self.fix_list = false;
            self.list = match self.sel {
                Asset::Tile(_) => ListTab::Tiles,
                Asset::Sprite(i) => match proj.sprites.get(i).map(|s| s.kind) {
                    Some(SpriteKind::Character) => ListTab::Characters,
                    _ => ListTab::Things,
                },
            };
        }
        let nframes = frames_of(proj, self.sel).map(|f| f.len()).unwrap_or(0);
        if self.frame >= nframes {
            self.frame = 0;
        }
        if self.rename_for != Some(self.sel) {
            self.rename = self.name_of(proj);
            self.rename_for = Some(self.sel);
        }

        if !ctx.wants_keyboard_input() {
            let (undo, redo, copy, paste) = ctx.input_mut(|i| {
                let redo = i.consume_key(egui::Modifiers::COMMAND, Key::Y) || i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, Key::Z);
                let undo = i.consume_key(egui::Modifiers::COMMAND, Key::Z);
                let copy = i.consume_key(egui::Modifiers::COMMAND, Key::C);
                let paste = i.consume_key(egui::Modifiers::COMMAND, Key::V);
                (undo, redo, copy, paste)
            });
            if undo {
                self.do_undo(proj, sh);
            }
            if redo {
                self.do_redo(proj, sh);
            }
            if copy {
                self.clipboard = frames_of(proj, self.sel).and_then(|f| f.get(self.frame)).cloned();
            }
            if paste {
                if let Some(c) = self.clipboard.clone() {
                    self.modify(proj, sh, |_| c);
                }
            }
            if !ctx.input(|i| i.modifiers.command) {
                for t in PTool::ALL {
                    if ctx.input(|i| i.key_pressed(t.key())) {
                        self.tool = t;
                    }
                }
                if ctx.input(|i| i.key_pressed(Key::M)) {
                    self.mirror = !self.mirror;
                }
            }
        }

        egui::SidePanel::left("spr_left").resizable(true).default_width(230.0).width_range(190.0..=400.0).show(ctx, |ui| {
            self.asset_list(ui, proj, sh);
        });
        egui::SidePanel::right("spr_right").resizable(true).default_width(270.0).width_range(240.0..=400.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                self.tools_panel(ui, proj, sh);
            });
        });
        egui::TopBottomPanel::bottom("spr_frames").resizable(false).show(ctx, |ui| {
            self.frames_strip(ui, proj, sh);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            self.canvas(ui, proj, sh);
        });

        if self.confirm_delete {
            let mut close = false;
            let name = self.name_of(proj);
            let uses = match self.sel {
                Asset::Tile(i) => proj.maps.iter().map(|m| m.ground.iter().chain(m.decor.iter()).chain(m.above.iter()).filter(|v| **v == i as i32).count()).sum::<usize>(),
                Asset::Sprite(_) => proj.maps.iter().map(|m| m.objects.iter().filter(|o| o.sprite == name).count()).sum::<usize>() + (proj.settings.player_sprite == name) as usize,
            };
            egui::Window::new("Delete?").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                ui.label(format!("Delete \"{name}\"?"));
                if uses > 0 {
                    ui.label(RichText::new(format!("It is used {uses} time(s) in your maps. Those spots will become empty.")).color(Color32::from_rgb(255, 160, 110)));
                }
                ui.horizontal(|ui| {
                    if ui.button("🗑 Delete").clicked() {
                        match self.sel {
                            Asset::Tile(i) => proj.delete_tile(i),
                            Asset::Sprite(i) => {
                                if i < proj.sprites.len() {
                                    proj.sprites.remove(i);
                                }
                            }
                        }
                        self.undo.clear();
                        self.redo.clear();
                        self.sel = Asset::Tile(0);
                        sh.tex.dirty = true;
                        sh.changed();
                        close = true;
                    }
                    if ui.button("Cancel").clicked() {
                        close = true;
                    }
                });
            });
            if close {
                self.confirm_delete = false;
            }
        }
    }

    fn asset_list(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.list, ListTab::Tiles, "Tiles");
            ui.selectable_value(&mut self.list, ListTab::Characters, "Characters");
            ui.selectable_value(&mut self.list, ListTab::Things, "Things");
        });
        ui.add(egui::TextEdit::singleline(&mut self.filter).hint_text("🔍 search").desired_width(f32::INFINITY));
        ui.horizontal(|ui| {
            let new_label = match self.list {
                ListTab::Tiles => "+ New tile",
                ListTab::Characters => "+ New character",
                ListTab::Things => "+ New thing",
            };
            if ui.button(new_label).clicked() {
                match self.list {
                    ListTab::Tiles => {
                        let name = Project::unique_name(proj.tiles.iter().map(|t| t.name.clone()), "New Tile");
                        proj.tiles.push(Tile { name, ..Default::default() });
                        self.select(Asset::Tile(proj.tiles.len() - 1));
                    }
                    ListTab::Characters => {
                        let name = Project::unique_name(proj.sprites.iter().map(|s| s.name.clone()), "New Character");
                        // Start from a ready-made person: easier to paint over than a blank page.
                        let mut s = proj.sprite_index("Villager").map(|i| proj.sprites[i].clone()).unwrap_or_else(|| Sprite::new_character(&name));
                        s.name = name;
                        s.kind = SpriteKind::Character;
                        proj.sprites.push(s);
                        self.select(Asset::Sprite(proj.sprites.len() - 1));
                        sh.set_status("New character made from Villager. Paint over it!", ui.ctx());
                    }
                    ListTab::Things => {
                        let name = Project::unique_name(proj.sprites.iter().map(|s| s.name.clone()), "New Thing");
                        proj.sprites.push(Sprite { name, ..Default::default() });
                        self.select(Asset::Sprite(proj.sprites.len() - 1));
                    }
                }
                sh.tex.dirty = true;
                sh.changed();
            }
            if ui.button("📥").on_hover_text("Import a picture (PNG, JPG, BMP)").clicked() {
                use super::import_export::{IoReq, PicMode};
                let mode = match self.list {
                    ListTab::Tiles => PicMode::Tiles,
                    ListTab::Characters => PicMode::Character,
                    ListTab::Things => PicMode::Thing,
                };
                sh.io_req = Some(IoReq::ImportPicture(Some(mode)));
            }
            if ui.button("✂").on_hover_text("Texture sheet: cut one big picture into many textures").clicked() {
                sh.io_req = Some(super::import_export::IoReq::OpenSheet);
            }
            if ui.button("📑 Copy").on_hover_text("Make a copy of the selected one").clicked() {
                match self.sel {
                    Asset::Tile(i) => {
                        if let Some(t) = proj.tiles.get(i).cloned() {
                            let name = Project::unique_name(proj.tiles.iter().map(|t| t.name.clone()), &t.name);
                            proj.tiles.push(Tile { name, ..t });
                            self.select(Asset::Tile(proj.tiles.len() - 1));
                        }
                    }
                    Asset::Sprite(i) => {
                        if let Some(s) = proj.sprites.get(i).cloned() {
                            let name = Project::unique_name(proj.sprites.iter().map(|s| s.name.clone()), &s.name);
                            proj.sprites.push(Sprite { name, ..s });
                            self.select(Asset::Sprite(proj.sprites.len() - 1));
                        }
                    }
                }
                sh.tex.dirty = true;
                sh.changed();
            }
        });
        ui.separator();
        let filter = self.filter.to_lowercase();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            match self.list {
                ListTab::Tiles => {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
                        for (i, t) in proj.tiles.iter().enumerate() {
                            if !filter.is_empty() && !t.name.to_lowercase().contains(&filter) {
                                continue;
                            }
                            let r = tile_thumb(ui, &sh.tex, i, 40.0).on_hover_text(&t.name);
                            if self.sel == Asset::Tile(i) {
                                ui.painter().rect_stroke(r.rect.expand(1.5), 2.0, Stroke::new(2.0, ACCENT));
                            }
                            if r.clicked() {
                                self.select(Asset::Tile(i));
                            }
                        }
                    });
                }
                ListTab::Characters | ListTab::Things => {
                    let want = if self.list == ListTab::Characters { SpriteKind::Character } else { SpriteKind::Object };
                    for (i, s) in proj.sprites.iter().enumerate() {
                        if s.kind != want || (!filter.is_empty() && !s.name.to_lowercase().contains(&filter)) {
                            continue;
                        }
                        let r = ui.horizontal(|ui| {
                            sprite_thumb(ui, &sh.tex, i, 0, 32.0);
                            ui.selectable_label(self.sel == Asset::Sprite(i), &s.name)
                        });
                        if r.inner.clicked() || r.response.clicked() {
                            self.sel = Asset::Sprite(i);
                            self.frame = 0;
                            self.rename_for = None;
                        }
                    }
                }
            }
        });
    }

    fn tools_panel(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        // --- name & properties ---
        section(ui, "Name");
        let r = ui.add(egui::TextEdit::singleline(&mut self.rename).desired_width(f32::INFINITY));
        if r.lost_focus() {
            let new = self.rename.trim().to_string();
            let old = self.name_of(proj);
            if new.is_empty() || new == old {
                self.rename = old;
            } else {
                match self.sel {
                    Asset::Tile(i) => {
                        proj.tiles[i].name = new;
                        sh.changed();
                    }
                    Asset::Sprite(i) => {
                        if proj.sprite_index(&new).is_some() {
                            sh.set_status("Another sprite already has that name.", ui.ctx());
                            self.rename = old;
                        } else {
                            proj.rename_sprite(&old, &new);
                            proj.sprites[i].name = new;
                            sh.changed();
                        }
                    }
                }
            }
        }
        match self.sel {
            Asset::Tile(i) => {
                let t = &mut proj.tiles[i];
                if ui.checkbox(&mut t.solid, "🚧 Solid (can't walk through)").changed() {
                    sh.changed();
                }
                if ui.checkbox(&mut t.above, "⬆ Drawn in front of the player").on_hover_text("For tree tops, roof edges, arches...").changed() {
                    sh.tex.dirty = true;
                    sh.changed();
                }
                ui.horizontal(|ui| {
                    ui.label("〰 Soft edges:");
                    let mut l = t.blend;
                    egui::ComboBox::from_id_salt("tile_blend").selected_text(crate::blend::level_name(l)).show_ui(ui, |ui| {
                        for k in 0..=crate::blend::MAX_LEVEL {
                            ui.selectable_value(&mut l, k, crate::blend::level_name(k));
                        }
                    });
                    if l != t.blend {
                        t.blend = l;
                        sh.changed();
                    }
                    tip(ui, "Ground with a higher level spills over its neighbors with a soft, bumpy edge: grass over dirt, sand over water. Off = hard square edges.");
                });
                if ui.checkbox(&mut t.vary, "🔀 Mix it up (mirror by place)").on_hover_text("Flips the tile by its place on the map, so grass or sand doesn't repeat every square. For textures without a light direction.").changed() {
                    sh.changed();
                }
                ui.horizontal(|ui| {
                    let a = ui.checkbox(&mut t.prints, "👣 Footprints").on_hover_text("Everybody who walks here leaves footprints that fade away: good for snow and sand.").changed();
                    let b = ui.checkbox(&mut t.slippery, "❄ Slippery").on_hover_text("The player slides on it, like on ice. With smooth movement it is hard to stop; with step movement the player slides until something is in the way. An item with the bonus \"grip\" holds on to it.").changed();
                    if a || b {
                        sh.changed();
                    }
                });
            }
            Asset::Sprite(i) => {
                let s = &mut proj.sprites[i];
                if s.kind == SpriteKind::Object && (sh.advanced || s.frames.len() > 1) {
                    ui.horizontal(|ui| {
                        ui.label("Animation speed:");
                        if ui.add(egui::DragValue::new(&mut s.fps).range(0.0..=30.0).speed(0.1).suffix(" fps")).changed() {
                            sh.changed();
                        }
                        tip(ui, "0 = no animation. Scripts can also pick a frame with frame(n).");
                    });
                }
                if sh.advanced {
                    ui.horizontal(|ui| {
                        ui.label("Kind:");
                        let mut k = s.kind;
                        ui.selectable_value(&mut k, SpriteKind::Character, "Character").on_hover_text("8 frames: walking down, up, left, right");
                        ui.selectable_value(&mut k, SpriteKind::Object, "Thing").on_hover_text("Any number of frames");
                        if k != s.kind {
                            s.kind = k;
                            if k == SpriteKind::Character && s.frames.len() < 8 {
                                let f = s.frames[0].clone();
                                s.frames.resize(8, f);
                            }
                            sh.tex.dirty = true;
                            sh.changed();
                        }
                    });
                }
            }
        }
        ui.horizontal(|ui| {
            if ui.button("🗑 Delete").clicked() {
                self.confirm_delete = true;
            }
        });

        // --- tools ---
        ui.separator();
        section(ui, "Tools");
        ui.horizontal_wrapped(|ui| {
            for t in PTool::ALL {
                if ui.selectable_label(self.tool == t, t.label()).on_hover_text(format!("Shortcut: {}", t.key().name())).clicked() {
                    self.tool = t;
                }
            }
        });
        ui.horizontal(|ui| {
            ui.toggle_value(&mut self.mirror, "🔁 Mirror").on_hover_text("Draw on both halves at once (M)");
            ui.toggle_value(&mut self.grid, "# Grid");
            if sh.advanced {
                ui.toggle_value(&mut self.onion, "Onion").on_hover_text("Show the previous frame faintly");
            }
        });
        hint(ui, "Left-click: draw   •   Right-click: erase");

        // --- colors ---
        section(ui, "Color");
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(44.0, 30.0), Sense::hover());
            checker(ui.painter(), r, 6.0);
            ui.painter().rect_filled(r, 3.0, c32(self.color));
            ui.painter().rect_stroke(r, 3.0, Stroke::new(1.0, Color32::GRAY));
            let mut c = c32(self.color);
            if ui.color_edit_button_srgba(&mut c).on_hover_text("Choose any color").changed() {
                self.color = from_c32(c);
            }
            if ui.small_button("+").on_hover_text("Add this color to the palette").clicked() && !self.palette.contains(&self.color) {
                self.palette.push(self.color);
            }
        });
        let sw = 22.0;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(2.0, 2.0);
            let mut remove = None;
            for (pi, &c) in self.palette.iter().enumerate() {
                let (r, resp) = ui.allocate_exact_size(vec2(sw, sw), Sense::click());
                if alpha(c) < 255 {
                    checker(ui.painter(), r, 5.0);
                }
                ui.painter().rect_filled(r, 2.0, c32(c));
                if c == self.color {
                    ui.painter().rect_stroke(r.expand(1.0), 2.0, Stroke::new(2.0, Color32::WHITE));
                }
                if resp.clicked() {
                    self.color = c;
                    if matches!(self.tool, PTool::Eraser | PTool::Picker) {
                        self.tool = PTool::Pencil;
                    }
                }
                if resp.secondary_clicked() && sh.advanced {
                    remove = Some(pi);
                }
            }
            if let Some(pi) = remove {
                self.palette.remove(pi);
            }
        });
        // Colors used in this image (handy for matching shades).
        if let Some(img) = frames_of(proj, self.sel).and_then(|f| f.get(self.frame)) {
            let mut used: Vec<Color> = vec![];
            for &c in &img.px {
                if alpha(c) > 0 && !used.contains(&c) {
                    used.push(c);
                    if used.len() >= 24 {
                        break;
                    }
                }
            }
            if !used.is_empty() {
                hint(ui, "In this picture:");
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(2.0, 2.0);
                    for c in used {
                        let (r, resp) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::click());
                        ui.painter().rect_filled(r, 2.0, c32(c));
                        if c == self.color {
                            ui.painter().rect_stroke(r.expand(1.0), 2.0, Stroke::new(1.5, Color32::WHITE));
                        }
                        if resp.clicked() {
                            self.color = c;
                            if matches!(self.tool, PTool::Eraser | PTool::Picker) {
                                self.tool = PTool::Pencil;
                            }
                        }
                    }
                });
            }
        }

        // --- image actions ---
        section(ui, "Change the picture");
        ui.horizontal_wrapped(|ui| {
            if ui.button("↔ Flip").on_hover_text("Flip left-right").clicked() {
                self.modify(proj, sh, |i| i.flipped_h());
            }
            if ui.button("↕ Flip").on_hover_text("Flip upside down").clicked() {
                self.modify(proj, sh, |i| i.flipped_v());
            }
            if ui.button("⬜ Clear").clicked() {
                self.modify(proj, sh, |i| Img::new(i.w, i.h));
            }
        });
        ui.horizontal(|ui| {
            ui.label("Move:");
            if ui.small_button("⬅").clicked() {
                self.modify(proj, sh, |i| i.shifted(-1, 0));
            }
            if ui.small_button("➡").clicked() {
                self.modify(proj, sh, |i| i.shifted(1, 0));
            }
            if ui.small_button("⬆").clicked() {
                self.modify(proj, sh, |i| i.shifted(0, -1));
            }
            if ui.small_button("⬇").clicked() {
                self.modify(proj, sh, |i| i.shifted(0, 1));
            }
        });
        ui.horizontal(|ui| {
            if ui.button("📋 Copy").on_hover_text(format!("{CTRL}+C")).clicked() {
                self.clipboard = frames_of(proj, self.sel).and_then(|f| f.get(self.frame)).cloned();
            }
            if ui.add_enabled(self.clipboard.is_some(), egui::Button::new("📥 Paste")).on_hover_text(format!("{CTRL}+V")).clicked() {
                if let Some(c) = self.clipboard.clone() {
                    self.modify(proj, sh, |_| c);
                }
            }
        });
        ui.horizontal(|ui| {
            if ui.add_enabled(!self.undo.is_empty(), egui::Button::new("↩ Undo")).clicked() {
                self.do_undo(proj, sh);
            }
            if ui.add_enabled(!self.redo.is_empty(), egui::Button::new("↪ Redo")).clicked() {
                self.do_redo(proj, sh);
            }
        });

        if let Asset::Sprite(i) = self.sel {
            if proj.sprites[i].kind == SpriteKind::Character {
                section(ui, "Character helpers");
                if ui.button("Right = mirrored Left").on_hover_text("Make the 'Right' frames by flipping the 'Left' frames").clicked() {
                    for (src, dst) in [(4usize, 6usize), (5, 7)] {
                        let img = proj.sprites[i].frames[src].flipped_h();
                        self.undo.push((self.sel, dst, proj.sprites[i].frames[dst].clone()));
                        proj.sprites[i].frames[dst] = img;
                    }
                    sh.tex.dirty = true;
                    sh.changed();
                }
                if ui.button("Step 2 = mirrored Step 1").on_hover_text("For down & up: make the second walking frame by flipping the first").clicked() {
                    for (src, dst) in [(0usize, 1usize), (2, 3)] {
                        let img = proj.sprites[i].frames[src].flipped_h();
                        self.undo.push((self.sel, dst, proj.sprites[i].frames[dst].clone()));
                        proj.sprites[i].frames[dst] = img;
                    }
                    sh.tex.dirty = true;
                    sh.changed();
                }
            }
        }

        section(ui, "Pictures");
        ui.horizontal(|ui| {
            if ui.button("📥 Import").on_hover_text("Turn a picture into new tiles, characters or things").clicked() {
                use super::import_export::{IoReq, PicMode};
                let mode = match self.sel {
                    Asset::Tile(_) => PicMode::Tiles,
                    Asset::Sprite(i) if proj.sprites.get(i).map(|s| s.kind) == Some(SpriteKind::Character) => PicMode::Character,
                    _ => PicMode::Thing,
                };
                sh.io_req = Some(IoReq::ImportPicture(Some(mode)));
            }
            if ui.button("💾 Save as picture").on_hover_text("Save all frames side by side as a PNG").clicked() {
                if let Some(fr) = frames_of(proj, self.sel) {
                    let strip = crate::media::strip(fr);
                    let name = format!("{}.png", safe_name(&self.name_of(proj)));
                    sh.io_req = Some(super::import_export::IoReq::SavePicture(strip, name));
                }
            }
        });
        if sh.advanced {
            let b = ui.button("Replace frames from a picture");
            if b.on_hover_text("Load a 16×16 picture (or a strip of 16×16 frames) into this one, starting at the current frame").clicked() {
                self.push_undo(proj);
                sh.io_req = Some(super::import_export::IoReq::ReplaceFrames(self.sel, self.frame));
            }
        }
    }

    fn frames_strip(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        let Some(frames) = frames_of(proj, self.sel) else { return };
        let n = frames.len();
        let is_char = matches!(self.sel, Asset::Sprite(i) if proj.sprites[i].kind == SpriteKind::Character);
        let is_tile = matches!(self.sel, Asset::Tile(_));
        if n <= 1 && is_tile && !sh.advanced {
            ui.horizontal(|ui| {
                hint(ui, "Tip: tiles can be animated (like water) in Advanced mode.");
            });
            return;
        }
        ui.add_space(3.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Frames").strong());
            for f in 0..n {
                ui.vertical(|ui| {
                    let img = &frames_of(proj, self.sel).unwrap()[f];
                    let (r, resp) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::click());
                    checker(ui.painter(), r, 5.0);
                    draw_img(ui.painter(), r, img, 255);
                    if f == self.frame {
                        ui.painter().rect_stroke(r.expand(1.5), 2.0, Stroke::new(2.0, ACCENT));
                    }
                    if resp.clicked() {
                        self.frame = f;
                    }
                    let label = if is_char { CHAR_FRAME_NAMES.get(f).copied().unwrap_or("").to_string() } else { format!("{}", f + 1) };
                    ui.label(RichText::new(label).small());
                });
            }
            if !is_char {
                ui.vertical(|ui| {
                    if ui.button("+ Frame").on_hover_text("Add a frame (copy of this one)").clicked() {
                        let fr = self.frame;
                        if let Some(v) = frames_mut(proj, self.sel) {
                            let c = v[fr].clone();
                            v.insert(fr + 1, c);
                            self.frame = fr + 1;
                        }
                        if let Asset::Sprite(i) = self.sel {
                            if proj.sprites[i].fps == 0.0 {
                                proj.sprites[i].fps = 4.0;
                            }
                        }
                        self.undo.clear();
                        self.redo.clear();
                        sh.tex.dirty = true;
                        sh.changed();
                    }
                    if n > 1 && ui.button("− Frame").on_hover_text("Remove this frame").clicked() {
                        let fr = self.frame;
                        if let Some(v) = frames_mut(proj, self.sel) {
                            v.remove(fr);
                        }
                        self.frame = fr.saturating_sub(1);
                        self.undo.clear();
                        self.redo.clear();
                        sh.tex.dirty = true;
                        sh.changed();
                    }
                });
            }
        });
        ui.add_space(3.0);
    }

    fn canvas(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        let Some(img) = frames_of(proj, self.sel).and_then(|f| f.get(self.frame)).cloned() else {
            ui.label("Nothing selected.");
            return;
        };
        let avail = ui.available_rect_before_wrap();
        // Previews on the right side of the canvas area
        let preview_w = 150.0;
        let area = Rect::from_min_max(avail.min, pos2(avail.max.x - preview_w - 12.0, avail.max.y));
        let px = ((area.width() - 20.0) / img.w as f32).min((area.height() - 20.0) / img.h as f32).floor().clamp(4.0, 40.0);
        let size = vec2(img.w as f32 * px, img.h as f32 * px);
        let rect = Rect::from_center_size(area.center(), size);
        let resp = ui.allocate_rect(rect, Sense::click_and_drag());
        let painter = ui.painter();
        checker(painter, rect, px);

        // Onion skin
        if self.onion && self.frame > 0 {
            if let Some(prev) = frames_of(proj, self.sel).and_then(|f| f.get(self.frame - 1)) {
                draw_img(painter, rect, prev, 70);
            }
        }
        draw_img(painter, rect, &img, 255);

        if self.grid && px >= 8.0 {
            let col = Stroke::new(1.0, Color32::from_rgba_unmultiplied(0, 0, 0, 50));
            for i in 1..img.w {
                let x = rect.min.x + i as f32 * px;
                painter.line_segment([pos2(x, rect.min.y), pos2(x, rect.max.y)], col);
            }
            for i in 1..img.h {
                let y = rect.min.y + i as f32 * px;
                painter.line_segment([pos2(rect.min.x, y), pos2(rect.max.x, y)], col);
            }
            let mid = Stroke::new(1.0, Color32::from_rgba_unmultiplied(80, 160, 255, 70));
            let cx = rect.min.x + (img.w / 2) as f32 * px;
            let cy = rect.min.y + (img.h / 2) as f32 * px;
            painter.line_segment([pos2(cx, rect.min.y), pos2(cx, rect.max.y)], mid);
            painter.line_segment([pos2(rect.min.x, cy), pos2(rect.max.x, cy)], mid);
        }
        painter.rect_stroke(rect, 0.0, Stroke::new(1.0, Color32::GRAY));

        // Input
        let pointer = ui.input(|i| i.pointer.interact_pos());
        let to_px = |p: Pos2| (((p.x - rect.min.x) / px).floor() as i32, ((p.y - rect.min.y) / px).floor() as i32);
        let primary = ui.input(|i| i.pointer.button_down(PointerButton::Primary));
        let secondary = ui.input(|i| i.pointer.button_down(PointerButton::Secondary));
        if let Some(p) = pointer {
            if resp.hovered() {
                let (x, y) = to_px(p);
                if x >= 0 && y >= 0 && (x as usize) < img.w && (y as usize) < img.h {
                    let r = Rect::from_min_size(rect.min + vec2(x as f32 * px, y as f32 * px), vec2(px, px));
                    painter.rect_stroke(r, 0.0, Stroke::new(1.0, Color32::WHITE));
                    if self.mirror {
                        let mx = img.w as i32 - 1 - x;
                        let r = Rect::from_min_size(rect.min + vec2(mx as f32 * px, y as f32 * px), vec2(px, px));
                        painter.rect_stroke(r, 0.0, Stroke::new(1.0, Color32::from_white_alpha(120)));
                    }
                }
            }
        }
        if !(primary || secondary) {
            if self.stroke {
                self.stroke = false;
                self.stroke_start = None;
                self.last = None;
                self.before = None;
            }
        } else if resp.is_pointer_button_down_on() {
            if let Some(p) = pointer {
                let (x, y) = to_px(p);
                self.paint(proj, sh, x, y, secondary);
            }
        }

        // Previews
        let pv = Rect::from_min_size(pos2(avail.max.x - preview_w, avail.min.y + 10.0), vec2(preview_w, avail.height() - 10.0));
        let mut ui2 = ui.new_child(egui::UiBuilder::new().max_rect(pv));
        self.previews(&mut ui2, proj, sh);
    }

    fn previews(&mut self, ui: &mut egui::Ui, proj: &Project, _sh: &mut Shared) {
        let t = ui.input(|i| i.time);
        ui.label(RichText::new("Preview").strong());
        match self.sel {
            Asset::Tile(i) => {
                let tile = &proj.tiles[i];
                let f = if tile.frames.len() > 1 { ((t * 2.0) as usize) % tile.frames.len() } else { 0 };
                let img = &tile.frames[f];
                // 3×3 to check that edges line up
                let s = 2.0 * TS as f32;
                let (r, _) = ui.allocate_exact_size(vec2(s * 3.0, s * 3.0), Sense::hover());
                for yy in 0..3 {
                    for xx in 0..3 {
                        let cell = Rect::from_min_size(r.min + vec2(xx as f32 * s, yy as f32 * s), vec2(s, s));
                        ui.painter().rect_filled(cell, 0.0, Color32::from_rgb(90, 160, 80));
                        draw_img(ui.painter(), cell, img, 255);
                    }
                }
                hint(ui, "Tiled 3×3: check the edges match.");
                if tile.frames.len() > 1 {
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(120));
                }
            }
            Asset::Sprite(i) => {
                let s = &proj.sprites[i];
                let size = 4.0 * TS as f32;
                if s.kind == SpriteKind::Character {
                    // Walk in the direction of the selected frame.
                    let base = (self.frame / 2) * 2;
                    let f = base + ((t * 4.0) as usize % 2);
                    let (r, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
                    ui.painter().rect_filled(r, 4.0, Color32::from_rgb(110, 170, 90));
                    draw_img(ui.painter(), r, &s.frames[f.min(s.frames.len() - 1)], 255);
                    hint(ui, "Walking");
                    ui.add_space(6.0);
                    // All four directions, standing
                    ui.horizontal(|ui| {
                        for d in [0usize, 2, 4, 6] {
                            let (r, _) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::hover());
                            ui.painter().rect_filled(r, 2.0, Color32::from_rgb(110, 170, 90));
                            draw_img(ui.painter(), r, &s.frames[d.min(s.frames.len() - 1)], 255);
                        }
                    });
                    ui.ctx().request_repaint_after(std::time::Duration::from_millis(120));
                } else {
                    let f = if s.frames.len() > 1 && s.fps > 0.0 { ((t * s.fps as f64) as usize) % s.frames.len() } else { self.frame };
                    let (r, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
                    ui.painter().rect_filled(r, 4.0, Color32::from_rgb(110, 170, 90));
                    draw_img(ui.painter(), r, &s.frames[f.min(s.frames.len() - 1)], 255);
                    if s.frames.len() > 1 && s.fps > 0.0 {
                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(80));
                    }
                }
            }
        }
    }

    fn paint(&mut self, proj: &mut Project, sh: &mut Shared, x: i32, y: i32, erase: bool) {
        let first = !self.stroke;
        if !first && self.last == Some((x, y)) && !matches!(self.tool, PTool::Line | PTool::Rect) {
            return;
        }
        let frame = self.frame;
        let Some(cur) = frames_of(proj, self.sel).and_then(|f| f.get(frame)).cloned() else { return };
        let (w, h) = (cur.w as i32, cur.h as i32);
        let inside = x >= 0 && y >= 0 && x < w && y < h;

        if self.tool == PTool::Picker {
            if inside && first {
                let c = cur.get(x, y);
                if alpha(c) > 0 {
                    self.color = c;
                    self.tool = PTool::Pencil;
                }
            }
            self.stroke = true;
            return;
        }
        if first {
            self.push_undo(proj);
            self.stroke = true;
            self.stroke_start = Some((x.clamp(0, w - 1), y.clamp(0, h - 1)));
            self.before = Some(cur.clone());
            self.stroke_color = if erase || self.tool == PTool::Eraser { 0 } else { self.color };
        }
        let color = self.stroke_color;
        let mirror = self.mirror;
        let mut img = cur;
        let plot = |img: &mut Img, px: i32, py: i32| {
            img.set(px, py, color);
            if mirror {
                img.set(w - 1 - px, py, color);
            }
        };
        match self.tool {
            PTool::Pencil | PTool::Eraser => {
                // Connect to the last point so fast strokes have no gaps.
                let from = self.last.unwrap_or((x, y));
                for (lx, ly) in line_points(from, (x, y)) {
                    plot(&mut img, lx, ly);
                }
            }
            PTool::Fill => {
                if first && inside {
                    let target = img.get(x, y);
                    if target != color {
                        let mut stack = vec![(x, y)];
                        while let Some((cx, cy)) = stack.pop() {
                            if cx < 0 || cy < 0 || cx >= w || cy >= h || img.get(cx, cy) != target {
                                continue;
                            }
                            img.set(cx, cy, color);
                            stack.extend_from_slice(&[(cx + 1, cy), (cx - 1, cy), (cx, cy + 1), (cx, cy - 1)]);
                        }
                        if mirror {
                            img = mirror_merge(&img);
                        }
                    }
                }
            }
            PTool::Line | PTool::Rect => {
                let Some(base) = self.before.clone() else { return };
                img = base;
                let s = self.stroke_start.unwrap_or((x, y));
                let e = (x.clamp(0, w - 1), y.clamp(0, h - 1));
                if self.tool == PTool::Line {
                    for (lx, ly) in line_points(s, e) {
                        plot(&mut img, lx, ly);
                    }
                } else {
                    let (x0, x1) = (s.0.min(e.0), s.0.max(e.0));
                    let (y0, y1) = (s.1.min(e.1), s.1.max(e.1));
                    for xx in x0..=x1 {
                        plot(&mut img, xx, y0);
                        plot(&mut img, xx, y1);
                    }
                    for yy in y0..=y1 {
                        plot(&mut img, x0, yy);
                        plot(&mut img, x1, yy);
                    }
                }
            }
            PTool::Picker => {}
        }
        self.last = Some((x, y));
        if let Some(slot) = frames_mut(proj, self.sel).and_then(|f| f.get_mut(frame)) {
            if *slot != img {
                *slot = img;
                sh.tex.dirty = true;
                sh.changed();
            }
        }
    }
}

/// After a mirrored fill: copy the left half's result onto the right half where it changed.
fn mirror_merge(img: &Img) -> Img {
    let mut o = img.clone();
    let w = img.w as i32;
    for y in 0..img.h as i32 {
        for x in 0..w / 2 {
            let l = img.get(x, y);
            let r = img.get(w - 1 - x, y);
            if l != r {
                o.set(w - 1 - x, y, l);
            }
        }
    }
    o
}

pub fn line_points(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    let (mut x0, mut y0) = a;
    let (x1, y1) = b;
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    let mut pts = vec![];
    loop {
        pts.push((x0, y0));
        if (x0 == x1 && y0 == y1) || pts.len() > 256 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
    pts
}

pub fn checker(p: &egui::Painter, r: Rect, cell: f32) {
    p.rect_filled(r, 0.0, Color32::from_gray(200));
    let cell = cell.max(3.0);
    let nx = (r.width() / cell).ceil() as i32;
    let ny = (r.height() / cell).ceil() as i32;
    if nx * ny > 4000 {
        return;
    }
    for y in 0..ny {
        for x in 0..nx {
            if (x + y) % 2 == 0 {
                let c = Rect::from_min_size(r.min + vec2(x as f32 * cell, y as f32 * cell), vec2(cell, cell)).intersect(r);
                p.rect_filled(c, 0.0, Color32::from_gray(160));
            }
        }
    }
}

/// Draw an image pixel by pixel (small images only).
pub fn draw_img(p: &egui::Painter, r: Rect, img: &Img, alpha_mul: u8) {
    let pw = r.width() / img.w as f32;
    let ph = r.height() / img.h as f32;
    for y in 0..img.h {
        for x in 0..img.w {
            let c = img.px[y * img.w + x];
            let a = alpha(c);
            if a == 0 {
                continue;
            }
            let [cr, cg, cb, _] = split(c);
            let a = (a as u16 * alpha_mul as u16 / 255) as u8;
            let rr = Rect::from_min_size(r.min + vec2(x as f32 * pw, y as f32 * ph), vec2(pw + 0.3, ph + 0.3));
            p.rect_filled(rr, 0.0, Color32::from_rgba_unmultiplied(cr, cg, cb, a));
        }
    }
}

pub fn save_png(path: &Path, img: &Img, scale: usize) -> Result<(), String> {
    let scale = scale.max(1);
    let (w, h) = (img.w * scale, img.h * scale);
    let mut data = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            data.extend_from_slice(&split(img.px[(y / scale) * img.w + x / scale]));
        }
    }
    let file = std::fs::File::create(path).map_err(|e| format!("Could not write {}: {e}", path.display()))?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w as u32, h as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut wr = enc.write_header().map_err(|e| e.to_string())?;
    wr.write_image_data(&data).map_err(|e| e.to_string())
}

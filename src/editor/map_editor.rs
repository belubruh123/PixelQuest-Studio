//! Map editor: paint tiles, mark walls, place people & things.

use super::*;
use crate::behaviors::{self, ParamKind, BEHAVIORS};
use super::story_widgets::{event_field, problem, show_parts, tag};
use crate::actions;
use crate::links::{self, LinkKind};
use crate::pack;
use eframe::egui::{Key, PointerButton, Pos2, Sense, Shape, Stroke, Vec2};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Paint,
    Fill,
    Rect,
    Erase,
    Walls,
    Height,
    Objects,
    Start,
    Spots,
    Hand,
}

/// What the Height tool paints.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HBrush {
    Level(u8),
    Stairs,
    Ledge,
    Hole,
    /// Remove stairs, ledges and holes.
    Clear,
}

impl Tool {
    const ALL: [Tool; 10] = [Tool::Paint, Tool::Fill, Tool::Rect, Tool::Erase, Tool::Walls, Tool::Height, Tool::Objects, Tool::Spots, Tool::Start, Tool::Hand];
    fn icon(self) -> &'static str {
        match self {
            Tool::Paint => "🖊",
            Tool::Fill => "💧",
            Tool::Rect => "⬛",
            Tool::Erase => "✖",
            Tool::Walls => "🚧",
            Tool::Height => "🗻",
            Tool::Objects => "👤",
            Tool::Start => "🚩",
            Tool::Spots => "📍",
            Tool::Hand => "✋",
        }
    }
    fn name(self) -> &'static str {
        match self {
            Tool::Paint => "Paint",
            Tool::Fill => "Fill",
            Tool::Rect => "Box",
            Tool::Erase => "Erase",
            Tool::Walls => "Walls",
            Tool::Height => "Height",
            Tool::Objects => "Objects",
            Tool::Start => "Start",
            Tool::Spots => "Spots",
            Tool::Hand => "Move view",
        }
    }
    fn help(self) -> &'static str {
        match self {
            Tool::Paint => "Left-click: paint the chosen tile.  Right-click: erase.  Alt+click: pick the tile under the mouse.",
            Tool::Fill => "Click to fill an area of the same tile.  Right-click: erase.",
            Tool::Rect => "Drag to fill a box with the chosen tile.  Right-click: erase.",
            Tool::Erase => "Click or drag to erase the top tile.",
            Tool::Walls => "Red = can't walk.  Click to switch blocked / walkable (drag to do many).  Right-click: back to automatic.",
            Tool::Height => "Raise ground like Link's Awakening: paint a level and cliffs appear below it.\nStairs go up and down, ledges can be hopped down, holes make you fall.  Right-click: back to flat ground.",
            Tool::Objects => "Choose a kind on the left, then click the map to place it.  Click a thing to edit it, drag to move it.  Del removes it.",
            Tool::Start => "Click where the player starts the game.",
            Tool::Spots => "Click to put a named spot (a pin). Drag it to move it. Right-click or Del removes it.\nScripts and scenes go to spots by name: walk_to(\"Well\"), camera_to(\"Hill\", 2).",
            Tool::Hand => "Drag to move the view.",
        }
    }
    fn key(self) -> Option<Key> {
        match self {
            Tool::Paint => Some(Key::B),
            Tool::Fill => Some(Key::G),
            Tool::Rect => Some(Key::R),
            Tool::Erase => Some(Key::E),
            Tool::Walls => Some(Key::C),
            Tool::Height => Some(Key::L),
            Tool::Objects => Some(Key::O),
            Tool::Start => None,
            Tool::Spots => Some(Key::P),
            Tool::Hand => Some(Key::H),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LayerSel {
    Auto,
    Only(Layer),
}

/// "Pick on map" in progress for a door's arrival spot.
#[derive(Clone, Copy)]
struct Pick {
    src_map: usize,
    obj: u32,
}

pub struct MapEditor {
    pub cur: usize,
    pub tool: Tool,
    tile: usize,
    layer: LayerSel,
    zoom: f32,
    pan: Vec2,
    centered_for: Option<usize>,
    pub sel: Option<u32>,
    place: &'static str,
    /// The item that is placed (for the kind "item").
    place_item: Option<String>,
    stroke: bool,
    stroke_last: Option<(i32, i32)>,
    wall_target: u8,
    rect_start: Option<(i32, i32)>,
    drag_obj: Option<u32>,
    ctx_obj: Option<u32>,
    undo: Vec<(usize, Map)>,
    redo: Vec<(usize, Map)>,
    pick: Option<Pick>,
    show_grid: bool,
    show_walls: bool,
    show_above: bool,
    /// Lines between causes and what they change, for the whole map.
    pub show_links: bool,
    /// Dragging the ⚡ of this object onto something.
    link_drag: Option<u32>,
    /// The ⚡ was dropped: (from, onto, where to show the choices).
    pub link_menu: Option<(u32, u32, Pos2)>,
    rename: String,
    rename_for: Option<usize>,
    new_w: usize,
    new_h: usize,
    confirm_delete: Option<usize>,
    hover: Option<(i32, i32)>,
    pending_focus: Option<(i32, i32)>,
    moved_once: bool,
    spot_sel: Option<usize>,
    drag_spot: Option<usize>,
    pub hbrush: HBrush,
    /// Height tool: drag a box instead of painting cell by cell.
    pub hbox: bool,
    cliff_tex: HashMap<crate::height::Look, egui::TextureHandle>,
    /// Soft-edge pictures: (tile, neighbor bits), made when first needed.
    blend_tex: HashMap<(usize, u8), egui::TextureHandle>,
    blend_gen: u64,
    /// The list shows the texture pack instead of the game's own tiles.
    pub pack_view: bool,
    /// The piece of the texture pack to place (a whole house, tree...).
    pub stamp: Option<usize>,
    pack_find: String,
    pack_group: String,
    pack_tex: Option<egui::TextureHandle>,
}

impl Default for MapEditor {
    fn default() -> Self {
        MapEditor {
            cur: 0,
            tool: Tool::Paint,
            tile: 0,
            layer: LayerSel::Auto,
            zoom: 3.0,
            pan: Vec2::ZERO,
            centered_for: None,
            sel: None,
            place: "talk",
            place_item: None,
            stroke: false,
            stroke_last: None,
            wall_target: 1,
            rect_start: None,
            drag_obj: None,
            ctx_obj: None,
            undo: vec![],
            redo: vec![],
            pick: None,
            show_grid: true,
            show_walls: false,
            show_above: true,
            show_links: false,
            link_drag: None,
            link_menu: None,
            rename: String::new(),
            rename_for: None,
            new_w: 20,
            new_h: 18,
            confirm_delete: None,
            hover: None,
            pending_focus: None,
            moved_once: false,
            spot_sel: None,
            drag_spot: None,
            hbrush: HBrush::Level(1),
            hbox: true,
            cliff_tex: HashMap::new(),
            blend_tex: HashMap::new(),
            blend_gen: 0,
            pack_view: false,
            stamp: None,
            pack_find: String::new(),
            pack_group: String::new(),
            pack_tex: None,
        }
    }
}

const UNDO_LIMIT: usize = 40;

impl MapEditor {
    fn push_undo(&mut self, proj: &Project) {
        if let Some(m) = proj.maps.get(self.cur) {
            self.undo.push((self.cur, m.clone()));
            if self.undo.len() > UNDO_LIMIT {
                self.undo.remove(0);
            }
            self.redo.clear();
        }
    }

    fn do_undo(&mut self, proj: &mut Project, sh: &mut Shared) {
        if let Some((i, m)) = self.undo.pop() {
            if let Some(slot) = proj.maps.get_mut(i) {
                let old = std::mem::replace(slot, m);
                self.redo.push((i, old));
                self.cur = i;
                self.rename_for = None;
                sh.changed();
            }
        }
    }

    fn do_redo(&mut self, proj: &mut Project, sh: &mut Shared) {
        if let Some((i, m)) = self.redo.pop() {
            if let Some(slot) = proj.maps.get_mut(i) {
                let old = std::mem::replace(slot, m);
                self.undo.push((i, old));
                self.cur = i;
                self.rename_for = None;
                sh.changed();
            }
        }
    }

    /// Jump to an object (from another tab).
    pub fn select_object(&mut self, proj: &Project, m: usize, id: u32) {
        if let Some(o) = proj.maps.get(m).and_then(|mm| mm.objects.iter().find(|o| o.id == id)) {
            self.cur = m;
            self.sel = Some(id);
            self.tool = Tool::Objects;
            self.focus_cell(o.x, o.y);
        }
    }

    fn sel_index(&self, map: &Map) -> Option<usize> {
        let id = self.sel?;
        map.objects.iter().position(|o| o.id == id)
    }

    pub fn show(&mut self, ctx: &egui::Context, proj: &mut Project, sh: &mut Shared) {
        if proj.maps.is_empty() {
            let grass = proj.tile_index("Grass").unwrap_or(0) as i32;
            proj.maps.push(Map::new("Town", 20, 18, grass));
            proj.settings.start_map = "Town".into();
        }
        if self.cur >= proj.maps.len() {
            self.cur = 0;
        }
        if self.tile >= proj.tiles.len() {
            self.tile = 0;
        }
        if self.rename_for != Some(self.cur) {
            self.rename = proj.maps[self.cur].name.clone();
            self.rename_for = Some(self.cur);
            self.new_w = proj.maps[self.cur].w;
            self.new_h = proj.maps[self.cur].h;
        }

        if self.pack_tex.is_none() && (self.pack_view || self.stamp.is_some()) {
            let img = &pack::get().img;
            let ci = ColorImage::from_rgba_unmultiplied([img.w, img.h], &img.to_rgba_bytes());
            self.pack_tex = Some(ctx.load_texture("texture_pack", ci, egui::TextureOptions::NEAREST));
        }

        // Keyboard shortcuts (only when not typing).
        if !ctx.wants_keyboard_input() {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.stamp = None;
            }
            let (undo, redo, del, esc) = ctx.input_mut(|i| {
                let redo = i.consume_key(egui::Modifiers::COMMAND, Key::Y) || i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, Key::Z);
                let undo = i.consume_key(egui::Modifiers::COMMAND, Key::Z);
                (undo, redo, delete_pressed(i), i.key_pressed(Key::Escape))
            });
            if undo {
                self.do_undo(proj, sh);
            }
            if redo {
                self.do_redo(proj, sh);
            }
            if del && self.tool == Tool::Spots {
                if let Some(si) = self.spot_sel.filter(|&si| si < proj.maps[self.cur].spots.len()) {
                    self.push_undo(proj);
                    proj.maps[self.cur].spots.remove(si);
                    self.spot_sel = None;
                    sh.changed();
                }
            } else if del {
                if let Some(i) = self.sel_index(&proj.maps[self.cur]) {
                    self.push_undo(proj);
                    proj.maps[self.cur].objects.remove(i);
                    self.sel = None;
                    sh.changed();
                }
            }
            if esc {
                if let Some(p) = self.pick.take() {
                    self.cur = p.src_map;
                } else {
                    self.sel = None;
                }
            }
            let ctrl = ctx.input(|i| i.modifiers.command);
            if !ctrl {
                for t in Tool::ALL {
                    if let Some(k) = t.key() {
                        if ctx.input(|i| i.key_pressed(k)) {
                            self.tool = t;
                        }
                    }
                }
            }
        }

        egui::SidePanel::left("map_left").resizable(true).default_width(236.0).width_range(200.0..=380.0).show(ctx, |ui| {
            self.left_panel(ui, proj, sh);
        });
        egui::SidePanel::right("map_right").resizable(true).default_width(300.0).width_range(250.0..=460.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                self.inspector(ui, proj, sh);
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            self.canvas_toolbar(ui, proj, sh);
            self.canvas(ui, proj, sh);
        });
        self.link_popup(ctx, proj, sh);

        if let Some(i) = self.confirm_delete {
            let mut close = false;
            egui::Window::new("Delete map?").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                let name = proj.maps.get(i).map(|m| m.name.clone()).unwrap_or_default();
                ui.label(format!("Delete the map \"{name}\" and everything on it?"));
                ui.horizontal(|ui| {
                    if ui.button("🗑 Delete").clicked() {
                        if proj.maps.len() > 1 && i < proj.maps.len() {
                            proj.maps.remove(i);
                            self.undo.clear();
                            self.redo.clear();
                            self.cur = 0;
                            self.sel = None;
                            self.rename_for = None;
                            proj.fix();
                            sh.changed();
                        }
                        close = true;
                    }
                    if ui.button("Cancel").clicked() {
                        close = true;
                    }
                });
            });
            if close {
                self.confirm_delete = None;
            }
        }
    }

    // -----------------------------------------------------------------------
    // Left panel: maps, tools, palette
    // -----------------------------------------------------------------------

    fn left_panel(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        section(ui, "Maps");
        egui::ScrollArea::vertical().id_salt("maps_list").max_height(130.0).show(ui, |ui| {
            let mut action: Option<(usize, u8)> = None;
            for (i, m) in proj.maps.iter().enumerate() {
                let start = if m.name == proj.settings.start_map { " 🚩" } else { "" };
                let r = ui.selectable_label(i == self.cur, format!("🗺 {}{}", m.name, start));
                if r.clicked() {
                    if self.pick.is_none() {
                        self.sel = None;
                    }
                    self.cur = i;
                }
                r.context_menu(|ui| {
                    if ui.button("📑 Duplicate").clicked() {
                        action = Some((i, 0));
                        ui.close_menu();
                    }
                    if ui.button("🚩 Start the game here").clicked() {
                        action = Some((i, 2));
                        ui.close_menu();
                    }
                    if ui.add_enabled(proj.maps.len() > 1, egui::Button::new("🗑 Delete")).clicked() {
                        action = Some((i, 1));
                        ui.close_menu();
                    }
                });
            }
            match action {
                Some((i, 0)) => {
                    let mut m = proj.maps[i].clone();
                    m.name = Project::unique_name(proj.maps.iter().map(|m| m.name.clone()), &format!("{} copy", m.name));
                    proj.maps.push(m);
                    self.cur = proj.maps.len() - 1;
                    sh.changed();
                }
                Some((i, 1)) => self.confirm_delete = Some(i),
                Some((i, 2)) => {
                    proj.settings.start_map = proj.maps[i].name.clone();
                    sh.changed();
                }
                _ => {}
            }
        });
        if ui.button("+ New map").on_hover_text("Add another area: a house inside, a forest, a cave...").clicked() {
            let grass = proj.tile_index("Grass").unwrap_or(0) as i32;
            let name = Project::unique_name(proj.maps.iter().map(|m| m.name.clone()), "New Map");
            let mut m = Map::new(&name, proj.settings.screen_w, proj.settings.screen_h, grass);
            m.music = proj.maps.get(self.cur).map(|m| m.music.clone()).unwrap_or_default();
            proj.maps.push(m);
            self.cur = proj.maps.len() - 1;
            self.sel = None;
            sh.changed();
        }
        if ui.button("📥 Map from a picture").on_hover_text("Rebuild a picture (PNG, JPG, BMP) as a new map").clicked() {
            sh.io_req = Some(super::import_export::IoReq::ImportPicture(Some(super::import_export::PicMode::Map)));
        }

        ui.separator();
        section(ui, "Tools");
        ui.horizontal_wrapped(|ui| {
            for t in Tool::ALL {
                if t == Tool::Start || (t == Tool::Rect && !sh.advanced) {
                    continue;
                }
                let key = t.key().map(|k| format!(" ({})", k.name())).unwrap_or_default();
                let r = ui.selectable_label(self.tool == t, format!("{} {}", t.icon(), t.name())).on_hover_text(format!("{}{}\n{}", t.name(), key, t.help()));
                if r.clicked() {
                    self.tool = t;
                }
            }
        });
        if sh.advanced && matches!(self.tool, Tool::Paint | Tool::Fill | Tool::Rect | Tool::Erase) {
            ui.horizontal(|ui| {
                ui.label("Layer:");
                ui.selectable_value(&mut self.layer, LayerSel::Auto, "Auto");
                ui.selectable_value(&mut self.layer, LayerSel::Only(Layer::Ground), "Ground");
                ui.selectable_value(&mut self.layer, LayerSel::Only(Layer::Decor), "Decor");
                ui.selectable_value(&mut self.layer, LayerSel::Only(Layer::Above), "Above");
            });
        }

        ui.separator();
        if self.tool == Tool::Height {
            self.height_panel(ui, proj, sh);
        } else if self.tool == Tool::Objects {
            self.object_palette(ui, proj, sh);
        } else {
            self.tile_palette(ui, proj, sh);
        }
    }

    fn height_panel(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        section(ui, "Ground height");
        hint(ui, "Paint a level and a cliff appears below it, like Link's Awakening. The player can't walk up or down a cliff.");
        ui.horizontal_wrapped(|ui| {
            for l in 0..=crate::height::MAX_LEVEL {
                let label = if l == 0 { "0 (flat)".to_string() } else { format!("{l}") };
                let tip = match l {
                    0 => "Flat ground (the normal level)",
                    1 => "Raised ground: a cliff one tile tall appears below it",
                    2 => "Higher: a cliff two tiles tall",
                    _ => "Highest: a cliff three tiles tall",
                };
                ui.selectable_value(&mut self.hbrush, HBrush::Level(l), format!("🗻 {label}")).on_hover_text(tip);
            }
        });
        section(ui, "Special");
        ui.vertical(|ui| {
            ui.selectable_value(&mut self.hbrush, HBrush::Stairs, "☰ Stairs").on_hover_text("Walk up and down between levels. Paint them in the cliff, right below the raised ground.");
            ui.selectable_value(&mut self.hbrush, HBrush::Ledge, "⤵ Ledge (hop down)").on_hover_text("Paint on the edge of raised ground: the player can hop down from here, but can't climb back up.");
            ui.selectable_value(&mut self.hbrush, HBrush::Hole, "⚫ Hole").on_hover_text("The player falls in: back to solid ground minus half a heart, or down to another map (below).");
            ui.selectable_value(&mut self.hbrush, HBrush::Clear, "✖ Remove stairs / ledge / hole");
        });
        ui.horizontal(|ui| {
            ui.label("Brush:");
            ui.selectable_value(&mut self.hbox, true, "⬛ Box").on_hover_text("Drag a box");
            ui.selectable_value(&mut self.hbox, false, "🖊 Pen").on_hover_text("Paint cell by cell");
        });
        ui.separator();
        section(ui, "This map");
        let cur = self.cur;
        {
            let m = &mut proj.maps[cur];
            if ui.checkbox(&mut m.auto_cliffs, "Draw cliffs, stairs and holes").on_hover_text("Turn off if you draw them yourself with tiles").changed() {
                sh.changed();
            }
            ui.horizontal(|ui| {
                ui.label("Cliff look:");
                for (i, n) in crate::height::STYLE_NAMES.iter().enumerate() {
                    if ui.selectable_label(m.cliff_style == i as u8, *n).clicked() {
                        m.cliff_style = i as u8;
                        sh.changed();
                    }
                }
            });
        }
        ui.horizontal(|ui| {
            ui.label("Holes lead to:");
            let cur_to = proj.maps[cur].hole_to.clone();
            let shown = if cur_to.is_empty() { "(nowhere: lose half a heart)".to_string() } else { cur_to.clone() };
            egui::ComboBox::from_id_salt(("hole_to", cur)).selected_text(shown).show_ui(ui, |ui| {
                if ui.selectable_label(cur_to.is_empty(), "(nowhere: lose half a heart)").clicked() {
                    proj.maps[cur].hole_to.clear();
                    sh.changed();
                }
                let names: Vec<String> = proj.maps.iter().map(|m| m.name.clone()).filter(|n| *n != proj.maps[cur].name).collect();
                for n in names {
                    if ui.selectable_label(cur_to == n, &n).clicked() {
                        proj.maps[cur].hole_to = n;
                        sh.changed();
                    }
                }
            });
        });
        ui.separator();
        section(ui, "Jumping");
        if ui.checkbox(&mut proj.settings.can_jump, "The player can jump (C key)").on_hover_text("Jump over holes and gaps one tile wide").changed() {
            sh.changed();
        }
        if proj.settings.can_jump {
            ui.horizontal(|ui| {
                ui.label("Needs item:");
                if ui.add(egui::TextEdit::singleline(&mut proj.settings.jump_item).hint_text("(nothing)").desired_width(110.0)).changed() {
                    sh.changed();
                }
            });
            hint(ui, "For example \"Feather\": give it to the player in a chest to unlock jumping.");
        }
        if proj.maps[cur].has_heights() && ui.button("🗑 Make this map flat again").clicked() {
            self.push_undo(proj);
            proj.maps[cur].heights.clear();
            proj.maps[cur].marks.clear();
            sh.changed();
        }
    }

    fn apply_hbrush(&self, map: &mut Map, x: i32, y: i32, erase: bool) {
        if erase {
            map.set_level(x, y, 0);
            map.set_mark(x, y, crate::height::MARK_NONE);
            return;
        }
        match self.hbrush {
            HBrush::Level(l) => map.set_level(x, y, l),
            HBrush::Stairs => map.set_mark(x, y, crate::height::MARK_STAIRS),
            HBrush::Ledge => map.set_mark(x, y, crate::height::MARK_LEDGE),
            HBrush::Hole => map.set_mark(x, y, crate::height::MARK_HOLE),
            HBrush::Clear => map.set_mark(x, y, crate::height::MARK_NONE),
        }
    }

    /// The texture pack: whole houses, trees, walls... to place with one click.
    fn pack_palette(&mut self, ui: &mut egui::Ui) {
        let pack = pack::get();
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.pack_find).hint_text("🔍 Search").desired_width(ui.available_width() - 30.0));
            if ui.small_button("✖").on_hover_text("Show everything again").clicked() {
                self.pack_find.clear();
                self.pack_group.clear();
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 2.0);
            for g in pack.groups() {
                let on = self.pack_group == g;
                if ui.selectable_label(on, g).clicked() {
                    self.pack_group = if on { String::new() } else { g.into() };
                }
            }
        });
        match self.stamp.and_then(|i| pack.pieces.get(i)) {
            Some(p) => hint(ui, &format!("{}  •  {} x {}", p.name, p.w, p.h)),
            None => hint(ui, "Pick one, then click on the map."),
        }
        let find = self.pack_find.trim().to_lowercase();
        let Some(tex) = self.pack_tex.as_ref().map(|t| t.id()) else { return };
        let (tw, th) = (pack.img.w as f32, pack.img.h as f32);
        egui::ScrollArea::vertical().id_salt("pack_palette").auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                for (i, p) in pack.pieces.iter().enumerate().filter(|(_, p)| !p.is_worn()) {
                    if !(self.pack_group.is_empty() || self.pack_group == p.group) || !(find.is_empty() || p.name.to_lowercase().contains(&find) || p.group.to_lowercase().contains(&find)) {
                        continue;
                    }
                    let (w, h) = ((p.w * 16) as f32, (p.h * 16) as f32);
                    let cell = if p.w * p.h > 1 { 74.0 } else { 36.0 };
                    let (r, resp) = ui.allocate_exact_size(vec2(cell, cell), Sense::click());
                    if ui.is_rect_visible(r) {
                        let sel = self.stamp == Some(i);
                        ui.painter().rect_filled(r, 3.0, if resp.hovered() || sel { Color32::from_rgb(98, 150, 84) } else { Color32::from_rgb(82, 128, 72) });
                        let k = ((cell - 4.0) / w.max(h)).min(2.0);
                        let pic = Rect::from_center_size(r.center(), vec2(w * k, h * k));
                        ui.painter().image(tex, pic, pack_uv(p, 0, tw, th), Color32::WHITE);
                        if sel {
                            ui.painter().rect_stroke(r, 3.0, Stroke::new(2.0, ACCENT));
                        }
                    }
                    if resp.on_hover_text(&p.name).clicked() {
                        self.stamp = Some(i);
                        self.tool = Tool::Paint;
                    }
                }
            });
        });
    }

    /// Place the chosen piece of the pack with the mouse at (x, y).
    fn place_stamp(&mut self, proj: &mut Project, piece: usize, x: i32, y: i32) {
        let p = &pack::get().pieces[piece];
        if p.is_object() {
            if proj.maps[self.cur].object_at(x, y).is_some() {
                return;
            }
            let sprite = pack::sprite(proj, piece);
            if p.kind == "item" {
                crate::items::add_from_pack(proj, &p.name);
            }
            let name = p.name.to_lowercase();
            let has = |w: &[&str]| w.iter().any(|w| name.contains(w));
            let old = self.place;
            self.place = match () {
                _ if p.kind == "person" => "talk",
                _ if p.kind == "monster" => "enemy",
                _ if p.kind == "item" => "item",
                _ if has(&["chest"]) => "chest",
                _ if has(&["sign"]) => "sign",
                _ if has(&["lever", "switch"]) => "switch",
                _ if has(&["pot", "vase", "barrel", "crate"]) => "pot",
                _ => "none",
            };
            let thing = self.place;
            self.place_object(proj, x, y);
            self.place = old;
            if let Some(i) = self.sel_index(&proj.maps[self.cur]) {
                let unique = Project::unique_name(proj.maps[self.cur].objects.iter().map(|o| o.name.clone()), &p.name);
                let o = &mut proj.maps[self.cur].objects[i];
                o.name = unique;
                o.sprite = sprite;
                if thing == "item" {
                    o.params.insert("item".into(), p.name.clone());
                } else if let Some(f) = &p.fight {
                    for (k, v) in [("moves", f.ai.clone()), ("health", f.hp.to_string()), ("damage", f.damage.to_string()), ("speed", f.speed.to_string()), ("sees", f.sight.to_string()), ("once", f.boss.to_string()), ("effect", f.effect.clone()), ("bar", if f.boss { "Boss" } else { "When hurt" }.to_string()), ("xp", ((f.hp + 1) / 2).to_string())] {
                        o.params.insert(k.into(), v);
                    }
                    if !f.shot.is_empty() {
                        o.params.insert("throws".into(), f.shot.clone());
                        crate::items::add_from_pack(proj, &f.shot);
                    }
                } else {
                    o.solid = true;
                }
            }
            return;
        }
        let (ox, oy) = pack::origin(piece, x, y);
        pack::place(proj, self.cur, piece, ox, oy);
        // a house comes with its door: it only has to be told where it leads
        if let Some((dx, dy)) = p.door {
            let (dx, dy) = (ox + dx, oy + dy);
            if proj.maps[self.cur].inside(dx, dy) && proj.maps[self.cur].object_at(dx, dy).is_none() {
                let old = self.place;
                self.place = "door";
                self.place_object(proj, dx, dy);
                self.place = old;
                if let Some(i) = self.sel_index(&proj.maps[self.cur]) {
                    proj.maps[self.cur].objects[i].sprite.clear();
                }
            }
        }
    }

    fn tile_palette(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        ui.horizontal(|ui| {
            if ui.selectable_label(!self.pack_view, "⬛ My tiles").on_hover_text("The tiles of this game").clicked() {
                self.pack_view = false;
                self.stamp = None;
            }
            if ui.selectable_label(self.pack_view, "🎨 Texture pack").on_hover_text("Houses, trees, rocks, walls, plants and items, ready to place as whole pieces").clicked() {
                self.pack_view = true;
            }
        });
        if self.pack_view {
            self.pack_palette(ui);
            return;
        }
        ui.horizontal(|ui| {
            section(ui, "Tiles");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("+ New").on_hover_text("Draw a new tile").clicked() {
                    let name = Project::unique_name(proj.tiles.iter().map(|t| t.name.clone()), "New Tile");
                    proj.tiles.push(Tile { name, ..Default::default() });
                    sh.tex.dirty = true;
                    sh.changed();
                    sh.goto = Some(Goto::EditTile(proj.tiles.len() - 1));
                }
                if ui.small_button("✏ Edit").on_hover_text("Edit the chosen tile in the Sprites tab").clicked() {
                    sh.goto = Some(Goto::EditTile(self.tile));
                }
            });
        });
        if let Some(t) = proj.tiles.get(self.tile) {
            let mut info = t.name.clone();
            if t.solid {
                info.push_str("  • solid");
            }
            if t.above {
                info.push_str("  • in front");
            }
            hint(ui, &info);
        }
        let size = 34.0;
        egui::ScrollArea::vertical().id_salt("tile_palette").auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(2.0, 2.0);
                for (i, t) in proj.tiles.iter().enumerate() {
                    // a single square of a house is no use alone: those are in the texture pack
                    if pack::get().is_fragment(&t.name) {
                        continue;
                    }
                    let r = tile_thumb(ui, &sh.tex, i, size);
                    if i == self.tile {
                        ui.painter().rect_stroke(r.rect.expand(1.0), 2.0, Stroke::new(2.0, ACCENT));
                    }
                    if t.solid {
                        ui.painter().circle_filled(r.rect.right_top() + vec2(-4.0, 4.0), 2.5, Color32::from_rgb(230, 70, 60));
                    }
                    let r = r.on_hover_text(format!("{}{}", t.name, if t.solid { " (solid)" } else { "" }));
                    if r.clicked() {
                        self.tile = i;
                        self.stamp = None;
                        if !matches!(self.tool, Tool::Paint | Tool::Fill | Tool::Rect) {
                            self.tool = Tool::Paint;
                        }
                    }
                    if r.double_clicked() {
                        sh.goto = Some(Goto::EditTile(i));
                    }
                }
            });
        });
    }

    fn object_palette(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        section(ui, "Place a...");
        hint(ui, "Pick one, then click on the map.");
        egui::ScrollArea::vertical().id_salt("obj_palette").max_height(330.0).show(ui, |ui| {
            for b in BEHAVIORS {
                let label = match b.id {
                    "talk" => "Person (talks)".to_string(),
                    _ => b.name.to_string(),
                };
                let r = ui.horizontal(|ui| {
                    if let Some(si) = proj.sprite_index(b.default_sprite) {
                        sprite_thumb(ui, &sh.tex, si, 0, 22.0);
                    } else {
                        ui.add_space(26.0);
                    }
                    ui.selectable_label(self.place == b.id && self.place_item.is_none(), format!("{} {}", b.icon, label))
                });
                if r.inner.on_hover_text(b.desc).clicked() {
                    self.place = b.id;
                    self.place_item = None;
                }
            }
        });
        // the game's own items, to lie on the map
        ui.horizontal(|ui| {
            section(ui, "...or an item");
            if ui.small_button("🎒 All items").clicked() {
                sh.goto = Some(Goto::Tab(Tab::Items));
            }
        });
        egui::ScrollArea::vertical().id_salt("item_palette").max_height(96.0).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(2.0, 2.0);
                for it in &proj.items {
                    let Some(si) = crate::items::pic(proj, &it.name) else { continue };
                    let r = sprite_thumb(ui, &sh.tex, si, 0, 28.0);
                    if self.place_item.as_deref() == Some(it.name.as_str()) {
                        ui.painter().rect_stroke(r.rect, 3.0, egui::Stroke::new(2.0, ACCENT));
                    }
                    if r.on_hover_text(&it.name).clicked() {
                        self.place = "item";
                        self.place_item = Some(it.name.clone());
                    }
                }
            });
        });
        ui.separator();
        section(ui, "On this map");
        egui::ScrollArea::vertical().id_salt("obj_list").auto_shrink([false, false]).show(ui, |ui| {
            let map = &proj.maps[self.cur];
            for o in &map.objects {
                let b = behaviors::get(&o.behavior);
                let r = ui.horizontal(|ui| {
                    if let Some(si) = proj.sprite_index(&o.sprite) {
                        let f = if proj.sprites[si].kind == SpriteKind::Character { o.facing.frame_base() } else { 0 };
                        sprite_thumb(ui, &sh.tex, si, f, 18.0);
                    } else {
                        ui.add_space(22.0);
                    }
                    ui.selectable_label(self.sel == Some(o.id), format!("{} {}", b.icon, o.name))
                });
                if r.inner.clicked() {
                    self.sel = Some(o.id);
                    self.focus_cell(o.x, o.y);
                }
            }
            if map.objects.is_empty() {
                hint(ui, "Nothing yet.");
            }
        });
    }

    /// Recenter the view on a cell (done on the next frame, when the canvas size is known).
    fn focus_cell(&mut self, x: i32, y: i32) {
        self.pending_focus = Some((x, y));
    }

    // -----------------------------------------------------------------------
    // Canvas
    // -----------------------------------------------------------------------

    fn canvas_toolbar(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        ui.horizontal(|ui| {
            let map = &proj.maps[self.cur];
            ui.label(RichText::new(&map.name).strong().size(16.0));
            ui.label(RichText::new(format!("{}×{}", map.w, map.h)).weak());
            ui.separator();
            if ui.button("➖").on_hover_text("Zoom out (mouse wheel)").clicked() {
                self.zoom = (self.zoom / 1.25).max(0.5);
            }
            ui.label(format!("{:.0}%", self.zoom * 100.0));
            if ui.button("➕").on_hover_text("Zoom in (mouse wheel)").clicked() {
                self.zoom = (self.zoom * 1.25).min(10.0);
            }
            if ui.button("⛶").on_hover_text("Fit the map in view").clicked() {
                self.centered_for = None;
            }
            ui.separator();
            ui.toggle_value(&mut self.show_grid, "# Grid");
            ui.toggle_value(&mut self.show_walls, "🚧 Show walls").on_hover_text("Show where the player can't walk (red)");
            ui.toggle_value(&mut self.show_links, "⚡ Links").on_hover_text("Show what opens each door and what each event changes, as lines on the map");
            if sh.advanced {
                ui.toggle_value(&mut self.show_above, "Top layer");
            }
            ui.separator();
            if ui.add_enabled(!self.undo.is_empty(), egui::Button::new("↩")).on_hover_text(format!("Undo ({CTRL}+Z)")).clicked() {
                self.do_undo(proj, sh);
            }
            if ui.add_enabled(!self.redo.is_empty(), egui::Button::new("↪")).on_hover_text(format!("Redo ({CTRL}+Y)")).clicked() {
                self.do_redo(proj, sh);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("▶ Test this map").on_hover_text("Play starting on this map").clicked() {
                    let (x, y) = self.test_spot(proj);
                    sh.test_map = Some((self.cur, x, y));
                }
            });
        });
        let help = if self.pick.is_some() { "📍 Click where the player should arrive.  (Esc to cancel)" } else { self.tool.help() };
        ui.label(RichText::new(help).color(if self.pick.is_some() { ACCENT } else { Color32::GRAY }));
    }

    /// Where to put the player when testing this map.
    fn test_spot(&self, proj: &Project) -> (i32, i32) {
        let map = &proj.maps[self.cur];
        if map.name == proj.settings.start_map {
            return (proj.settings.start_x, proj.settings.start_y);
        }
        let free = |x: i32, y: i32| !proj.cell_solid(map, x, y) && map.object_at(x, y).is_none();
        // Next to a door/exit if there is one.
        for o in &map.objects {
            if o.behavior == "door" {
                for d in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
                    let (dx, dy) = d.delta();
                    if free(o.x + dx, o.y + dy) {
                        return (o.x + dx, o.y + dy);
                    }
                }
            }
        }
        let (cx, cy) = (map.w as i32 / 2, map.h as i32 / 2);
        for r in 0..(map.w.max(map.h) as i32) {
            for y in (cy - r)..=(cy + r) {
                for x in (cx - r)..=(cx + r) {
                    if map.inside(x, y) && free(x, y) {
                        return (x, y);
                    }
                }
            }
        }
        (cx, cy)
    }

    fn canvas(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        let rect = ui.available_rect_before_wrap();
        let resp = ui.allocate_rect(rect, Sense::click_and_drag());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, Color32::from_rgb(22, 23, 29));

        let (mw, mh) = (proj.maps[self.cur].w, proj.maps[self.cur].h);
        // Fit & center the first time we see this map.
        if self.centered_for != Some(self.cur) {
            let fit = ((rect.width() - 40.0) / (mw * TS) as f32).min((rect.height() - 40.0) / (mh * TS) as f32);
            // Biggest zoom that fits, in whole screen pixels so the pixel art stays crisp.
            let ppp = ui.ctx().pixels_per_point();
            self.zoom = ((fit * ppp).floor().max(1.0) / ppp).min(6.0);
            let size = vec2((mw * TS) as f32, (mh * TS) as f32) * self.zoom;
            self.pan = (rect.size() - size) / 2.0;
            self.centered_for = Some(self.cur);
        }
        let cs = TS as f32 * self.zoom;
        if let Some((fx, fy)) = self.pending_focus.take() {
            self.pan = rect.size() / 2.0 - vec2((fx as f32 + 0.5) * cs, (fy as f32 + 0.5) * cs);
        }

        // --- view controls: zoom & pan ---
        let pointer = ui.input(|i| i.pointer.interact_pos());
        if resp.hovered() {
            let w = wheel(ui);
            self.pan += w.pan;
            if w.zoom != 1.0 {
                let old = self.zoom;
                self.zoom = (self.zoom * w.zoom).clamp(0.5, 10.0);
                // Snap to whole numbers when close (crisper pixels).
                if w.step && (self.zoom - self.zoom.round()).abs() < 0.13 && self.zoom >= 1.0 {
                    self.zoom = self.zoom.round();
                }
                if let Some(p) = pointer {
                    let local = p - rect.min - self.pan;
                    self.pan = p - rect.min - local * (self.zoom / old);
                }
            }
        }
        let cs = TS as f32 * self.zoom;
        let space = ui.input(|i| i.key_down(Key::Space)) && !ui.ctx().wants_keyboard_input();
        let primary = ui.input(|i| i.pointer.button_down(PointerButton::Primary));
        let secondary = ui.input(|i| i.pointer.button_down(PointerButton::Secondary));
        let panning = resp.dragged_by(PointerButton::Middle) || ((space || self.tool == Tool::Hand) && resp.dragged_by(PointerButton::Primary));
        if panning {
            self.pan += resp.drag_delta();
        }
        let origin = rect.min + self.pan;
        let to_cell = |p: Pos2| -> (i32, i32) { (((p.x - origin.x) / cs).floor() as i32, ((p.y - origin.y) / cs).floor() as i32) };
        let cell_rect = |x: i32, y: i32| Rect::from_min_size(origin + vec2(x as f32 * cs, y as f32 * cs), vec2(cs, cs));

        // --- editing ---
        let active = resp.is_pointer_button_down_on() && !panning && !space && self.tool != Tool::Hand;
        // The ⚡ handle of the selected thing: drag it onto what should change.
        let handle = self.link_handle(&proj.maps[self.cur]).map(|(id, x, y)| (id, cell_rect(x, y).right_top() + vec2(10.0, -8.0)));
        if let (Some((id, c)), Some(p)) = (handle, pointer) {
            if active && ui.input(|i| i.pointer.button_pressed(PointerButton::Primary)) && (p - c).length() < 13.0 {
                self.link_drag = Some(id);
            }
        }
        if active && self.link_drag.is_none() {
            self.link_menu = None;
        }
        if let Some(from) = self.link_drag {
            if !primary {
                self.link_drag = None;
                let cell = pointer.map(to_cell).unwrap_or((-1, -1));
                let map = &proj.maps[self.cur];
                match map.object_at(cell.0, cell.1).map(|i| map.objects[i].id) {
                    Some(to) if to != from => self.link_menu = Some((from, to, pointer.unwrap_or_default())),
                    _ => sh.set_status("Drop the ⚡ on a door, person or thing that should change.", ui.ctx()),
                }
            }
        } else if !(primary || secondary) {
            self.finish_stroke(proj, sh);
        } else if active {
            if let Some(p) = pointer {
                let c = to_cell(p);
                self.edit(ui, proj, sh, c, primary, secondary);
            }
        }
        if self.tool == Tool::Objects && self.pick.is_none() {
            if resp.secondary_clicked() {
                if let Some(p) = pointer {
                    let (x, y) = to_cell(p);
                    self.ctx_obj = proj.maps[self.cur].object_at(x, y).map(|i| proj.maps[self.cur].objects[i].id);
                    if self.ctx_obj.is_some() {
                        self.sel = self.ctx_obj;
                    }
                }
            }
            if self.ctx_obj.is_some() {
                resp.context_menu(|ui| self.object_menu(ui, proj, sh));
            }
        }
        if resp.double_clicked() && self.tool != Tool::Objects {
            if let Some((x, y)) = self.hover {
                if let Some(i) = proj.maps[self.cur].object_at(x, y) {
                    self.tool = Tool::Objects;
                    self.sel = Some(proj.maps[self.cur].objects[i].id);
                }
            }
        }

        // --- drawing --- (the map may have changed while editing: re-read its size)
        let (mw, mh) = (proj.maps[self.cur].w, proj.maps[self.cur].h);
        self.hover = if resp.hovered() { pointer.map(to_cell).filter(|(x, y)| proj.maps[self.cur].inside(*x, *y)) } else { None };
        let map = &proj.maps[self.cur];
        let map_rect = Rect::from_min_size(origin, vec2(mw as f32 * cs, mh as f32 * cs));
        painter.rect_filled(map_rect, 0.0, c32(map.bg));
        let x0 = (((rect.min.x - origin.x) / cs).floor() as i32).clamp(0, mw as i32);
        let x1 = (((rect.max.x - origin.x) / cs).ceil() as i32).clamp(0, mw as i32);
        let y0 = (((rect.min.y - origin.y) / cs).floor() as i32).clamp(0, mh as i32);
        let y1 = (((rect.max.y - origin.y) / cs).ceil() as i32).clamp(0, mh as i32);

        if let Some(tt) = sh.tex.tile_tex() {
            // Ground (mirrored where a tile says "mix it up")
            let mut mesh = egui::Mesh::with_texture(tt);
            for y in y0..y1 {
                for x in x0..x1 {
                    let v = map.ground[map.idx(x, y)];
                    if v < 0 {
                        continue;
                    }
                    if let Some(uv) = sh.tex.tile_uv.get(v as usize) {
                        let mut uv = *uv;
                        if proj.tiles.get(v as usize).is_some_and(|t| t.vary) {
                            let (fx, fy) = crate::blend::flips(x, y);
                            if fx {
                                std::mem::swap(&mut uv.min.x, &mut uv.max.x);
                            }
                            if fy {
                                std::mem::swap(&mut uv.min.y, &mut uv.max.y);
                            }
                        }
                        mesh.add_rect_with_uv(cell_rect(x, y), uv, Color32::WHITE);
                    }
                }
            }
            painter.add(Shape::mesh(mesh));
            // Soft edges between ground tiles (the same pictures the game draws)
            if self.blend_gen != sh.tex.gen {
                self.blend_tex.clear();
                self.blend_gen = sh.tex.gen;
            }
            let full = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            for y in y0..y1 {
                for x in x0..x1 {
                    for (t, dirs) in crate::blend::edges(proj, map, x, y) {
                        let tex = self.blend_tex.entry((t, dirs)).or_insert_with(|| {
                            let img = crate::blend::overlay(&proj.tiles[t].frames[0], dirs);
                            let mut px = Vec::with_capacity(16 * 16 * 4);
                            for c in &img.px {
                                px.extend_from_slice(&split(*c));
                            }
                            ui.ctx().load_texture("blend", ColorImage::from_rgba_unmultiplied([16, 16], &px), egui::TextureOptions::NEAREST)
                        });
                        painter.image(tex.id(), cell_rect(x, y), full, Color32::WHITE);
                    }
                }
            }
            // Decor
            let mut mesh = egui::Mesh::with_texture(tt);
            for y in y0..y1 {
                for x in x0..x1 {
                    let v = map.decor[map.idx(x, y)];
                    if v >= 0 {
                        if let Some(uv) = sh.tex.tile_uv.get(v as usize) {
                            mesh.add_rect_with_uv(cell_rect(x, y), *uv, Color32::WHITE);
                        }
                    }
                }
            }
            painter.add(Shape::mesh(mesh));
        }

        // Cliffs, stairs and holes (the same pictures the game draws)
        if map.auto_cliffs && map.has_heights() {
            let full = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            for y in y0..y1 {
                for x in x0..x1 {
                    if let Some(lk) = crate::height::look(map, x, y) {
                        let tex = self.cliff_tex.entry(lk).or_insert_with(|| {
                            let img = crate::height::render_look(&lk);
                            let mut px = Vec::with_capacity(16 * 16 * 4);
                            for c in &img.px {
                                px.extend_from_slice(&split(*c));
                            }
                            ui.ctx().load_texture("cliff", ColorImage::from_rgba_unmultiplied([16, 16], &px), egui::TextureOptions::NEAREST)
                        });
                        painter.image(tex.id(), cell_rect(x, y), full, Color32::WHITE);
                    }
                }
            }
        }

        // Objects
        if let Some(st) = sh.tex.sprite_tex() {
            let mut order: Vec<usize> = (0..map.objects.len()).collect();
            order.sort_by_key(|&i| map.objects[i].y);
            let mut mesh = egui::Mesh::with_texture(st);
            for &i in &order {
                let o = &map.objects[i];
                if o.x < x0 - 1 || o.x > x1 || o.y < y0 - 1 || o.y > y1 {
                    continue;
                }
                let r = cell_rect(o.x, o.y);
                if let Some(si) = proj.sprite_index(&o.sprite) {
                    let s = &proj.sprites[si];
                    let f = if s.kind == SpriteKind::Character { o.facing.frame_base() } else { 0 };
                    if let Some((_, uv)) = sh.tex.sprite(si, f) {
                        let tint = if o.hidden || !o.show_when.trim().is_empty() { Color32::from_white_alpha(110) } else { Color32::WHITE };
                        mesh.add_rect_with_uv(sprite_rect(&s.frames[0], r), uv, tint);
                    }
                }
            }
            // Player start marker
            if map.name == proj.settings.start_map {
                if let Some(si) = proj.sprite_index(&proj.settings.player_sprite) {
                    if let Some((_, uv)) = sh.tex.sprite(si, proj.settings.start_facing.frame_base()) {
                        mesh.add_rect_with_uv(sprite_rect(&proj.sprites[si].frames[0], cell_rect(proj.settings.start_x, proj.settings.start_y)), uv, Color32::from_white_alpha(200));
                    }
                }
            }
            painter.add(Shape::mesh(mesh));
        }

        // Above layer
        if self.show_above {
            if let Some(tt) = sh.tex.tile_tex() {
                let mut mesh = egui::Mesh::with_texture(tt);
                for y in y0..y1 {
                    for x in x0..x1 {
                        let v = map.above[map.idx(x, y)];
                        if v >= 0 {
                            if let Some(uv) = sh.tex.tile_uv.get(v as usize) {
                                mesh.add_rect_with_uv(cell_rect(x, y), *uv, Color32::WHITE);
                            }
                        }
                    }
                }
                painter.add(Shape::mesh(mesh));
            }
        }

        // Walls overlay
        if self.show_walls || self.tool == Tool::Walls {
            for y in y0..y1 {
                for x in x0..x1 {
                    let r = cell_rect(x, y);
                    let w = map.walls[map.idx(x, y)];
                    if proj.cell_solid(map, x, y) {
                        painter.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(230, 40, 40, 90));
                        if w == 1 && cs >= 12.0 {
                            painter.line_segment([r.left_top() + vec2(3.0, 3.0), r.right_bottom() - vec2(3.0, 3.0)], Stroke::new(1.5, Color32::from_rgb(255, 120, 110)));
                            painter.line_segment([r.right_top() + vec2(-3.0, 3.0), r.left_bottom() + vec2(3.0, -3.0)], Stroke::new(1.5, Color32::from_rgb(255, 120, 110)));
                        }
                    } else if w == 2 {
                        painter.rect_stroke(r.shrink(2.0), 0.0, Stroke::new(1.5, Color32::from_rgb(90, 230, 120)));
                    }
                }
            }
            for o in &map.objects {
                if o.solid && !o.hidden {
                    painter.rect_stroke(cell_rect(o.x, o.y).shrink(1.0), 0.0, Stroke::new(1.0, Color32::from_rgb(255, 150, 60)));
                }
            }
        }

        // Height levels (Height tool)
        if self.tool == Tool::Height {
            for y in y0..y1 {
                for x in x0..x1 {
                    let r = cell_rect(x, y);
                    let l = map.level(x, y);
                    if l > 0 {
                        let a = 30 + 25 * l as u8;
                        painter.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(255, 220 - 50 * l as u8, 80, a));
                        if cs >= 14.0 && map.face(x, y).is_none() {
                            painter.text(r.center(), egui::Align2::CENTER_CENTER, l.to_string(), egui::FontId::proportional((cs * 0.45).clamp(9.0, 20.0)), Color32::from_black_alpha(200));
                        }
                    }
                    let tag = match map.mark(x, y) {
                        crate::height::MARK_STAIRS => "☰",
                        crate::height::MARK_LEDGE => "⤵",
                        crate::height::MARK_HOLE => "⚫",
                        _ => "",
                    };
                    if !tag.is_empty() && cs >= 14.0 {
                        painter.text(r.right_top() + vec2(-2.0, 1.0), egui::Align2::RIGHT_TOP, tag, egui::FontId::proportional((cs * 0.3).clamp(8.0, 14.0)), Color32::WHITE);
                    }
                }
            }
        }

        // Grid
        if self.show_grid && cs >= 8.0 {
            let col = Color32::from_rgba_unmultiplied(255, 255, 255, 22);
            for x in x0..=x1 {
                let px = origin.x + x as f32 * cs;
                painter.line_segment([pos2(px, origin.y + y0 as f32 * cs), pos2(px, origin.y + y1 as f32 * cs)], Stroke::new(1.0, col));
            }
            for y in y0..=y1 {
                let py = origin.y + y as f32 * cs;
                painter.line_segment([pos2(origin.x + x0 as f32 * cs, py), pos2(origin.x + x1 as f32 * cs, py)], Stroke::new(1.0, col));
            }
        }

        // Screen borders (for slide mode)
        if map.camera == CameraMode::Screen {
            let (sw, shh) = (proj.settings.screen_w as i32, proj.settings.screen_h as i32);
            let col = Stroke::new(1.5, Color32::from_rgba_unmultiplied(120, 200, 255, 120));
            let mut x = sw;
            while x < mw as i32 {
                let px = origin.x + x as f32 * cs;
                painter.line_segment([pos2(px, map_rect.min.y), pos2(px, map_rect.max.y)], col);
                x += sw;
            }
            let mut y = shh;
            while y < mh as i32 {
                let py = origin.y + y as f32 * cs;
                painter.line_segment([pos2(map_rect.min.x, py), pos2(map_rect.max.x, py)], col);
                y += shh;
            }
        }

        // Object markers: icons for interactive things, dashed box for invisible ones
        let small = egui::FontId::proportional((cs * 0.42).clamp(9.0, 16.0));
        for o in &map.objects {
            if o.x < x0 - 1 || o.x > x1 || o.y < y0 - 1 || o.y > y1 {
                continue;
            }
            let r = cell_rect(o.x, o.y);
            let b = behaviors::get(&o.behavior);
            if o.sprite.is_empty() || proj.sprite_index(&o.sprite).is_none() {
                painter.rect_filled(r.shrink(1.0), 2.0, Color32::from_rgba_unmultiplied(255, 220, 90, 40));
                painter.rect_stroke(r.shrink(1.0), 2.0, Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 220, 90, 160)));
                painter.text(r.center(), egui::Align2::CENTER_CENTER, b.icon, egui::FontId::proportional((cs * 0.5).clamp(9.0, 22.0)), Color32::WHITE);
            } else if o.behavior != "none" && cs >= 20.0 {
                painter.text(r.right_top() + vec2(-1.0, 1.0), egui::Align2::RIGHT_TOP, b.icon, small.clone(), Color32::WHITE);
            }
        }
        // Event badges: ⚡ on things that appear / disappear / fire on events
        if cs >= 20.0 {
            for o in &map.objects {
                if o.show_when.trim().is_empty() && o.hide_when.trim().is_empty() && o.fires.trim().is_empty() {
                    continue;
                }
                if o.x < x0 - 1 || o.x > x1 || o.y < y0 - 1 || o.y > y1 {
                    continue;
                }
                let r = cell_rect(o.x, o.y);
                painter.text(r.left_top() + vec2(1.0, 1.0), egui::Align2::LEFT_TOP, "⚡", small.clone(), Color32::from_rgb(255, 230, 80));
            }
        }
        // Spots (named pins)
        let spot_tool = self.tool == Tool::Spots;
        for (si, sp) in map.spots.iter().enumerate() {
            let r = cell_rect(sp.x, sp.y);
            let selected = spot_tool && self.spot_sel == Some(si);
            let col = if selected { ACCENT } else { Color32::from_rgb(120, 220, 255) };
            let alpha = if spot_tool { 255 } else { 150 };
            let col = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), alpha);
            painter.circle_stroke(r.center(), (cs * 0.36).max(4.0), Stroke::new(if selected { 2.5 } else { 1.5 }, col));
            painter.circle_filled(r.center(), (cs * 0.1).max(2.0), col);
            if cs >= 10.0 && (spot_tool || cs >= 18.0) {
                tag(&painter, r.center_bottom() + vec2(0.0, 7.0), &format!("📍 {}", sp.name), col);
            }
        }
        if map.name == proj.settings.start_map {
            let r = cell_rect(proj.settings.start_x, proj.settings.start_y);
            painter.rect_stroke(r, 2.0, Stroke::new(1.5, Color32::from_rgb(110, 210, 120)));
            if cs >= 16.0 {
                painter.text(r.center_top() - vec2(0.0, 1.0), egui::Align2::CENTER_BOTTOM, "START", egui::FontId::proportional(10.0), Color32::from_rgb(110, 210, 120));
            }
        }

        // What opens / changes what
        let sel_obj = if self.tool == Tool::Objects { self.sel } else { None };
        if self.show_links || sel_obj.is_some() {
            self.draw_links(&painter, proj, sel_obj, &cell_rect);
        }
        if let Some((id, c)) = handle {
            let from = self.link_drag == Some(id);
            let near = pointer.map(|p| (p - c).length() < 13.0).unwrap_or(false);
            if let (true, Some(p)) = (from, pointer) {
                painter.line_segment([c, p], Stroke::new(2.5, Color32::from_rgb(255, 225, 80)));
                if let Some((hx, hy)) = self.hover {
                    if map.object_at(hx, hy).map(|i| map.objects[i].id != id).unwrap_or(false) {
                        painter.rect_stroke(cell_rect(hx, hy).expand(2.0), 3.0, Stroke::new(3.0, Color32::from_rgb(255, 225, 80)));
                    }
                }
            }
            painter.circle_filled(c, 10.0, Color32::from_rgb(60, 52, 20));
            painter.circle_stroke(c, 10.0, Stroke::new(if near || from { 2.5 } else { 1.5 }, Color32::from_rgb(255, 225, 80)));
            painter.text(c, egui::Align2::CENTER_CENTER, "⚡", egui::FontId::proportional(13.0), Color32::from_rgb(255, 235, 120));
            if near && !from && !primary {
                tag(&painter, c + vec2(0.0, -20.0), "Drag me onto a door or thing to link them", Color32::WHITE);
            }
        }

        // Selected object & door arrival marker
        if let Some(i) = self.sel_index(map) {
            let o = &map.objects[i];
            painter.rect_stroke(cell_rect(o.x, o.y).expand(1.0), 2.0, Stroke::new(2.0, ACCENT));
        }
        if let Some(sm) = self.pick.map(|p| p.src_map).or(Some(self.cur)) {
            let src = &proj.maps[sm.min(proj.maps.len() - 1)];
            let sel_id = self.pick.map(|p| p.obj).or(self.sel);
            if let Some(o) = sel_id.and_then(|id| src.objects.iter().find(|o| o.id == id)) {
                if o.params.contains_key("map") && o.param("map") == map.name {
                    let x = behaviors::parse_num(o.param("x")) as i32;
                    let y = behaviors::parse_num(o.param("y")) as i32;
                    let r = cell_rect(x, y);
                    painter.rect_stroke(r.shrink(2.0), 4.0, Stroke::new(2.0, Color32::from_rgb(120, 220, 255)));
                    painter.text(r.center(), egui::Align2::CENTER_CENTER, "📍", egui::FontId::proportional((cs * 0.5).clamp(10.0, 22.0)), Color32::WHITE);
                }
            }
        }

        // Hover preview
        if let Some((hx, hy)) = self.hover {
            let r = cell_rect(hx, hy);
            match self.tool {
                Tool::Paint | Tool::Fill | Tool::Rect if self.pick.is_none() => {
                    if let (Tool::Paint, Some(i), Some(t)) = (self.tool, self.stamp, self.pack_tex.as_ref()) {
                        let (pk, (ox, oy)) = (pack::get(), pack::origin(i, hx, hy));
                        let p = &pk.pieces[i];
                        let area = cell_rect(ox, oy).union(cell_rect(ox + p.w - 1, oy + p.h - 1));
                        let a = if primary { 255 } else { 190 };
                        painter.image(t.id(), area, pack_uv(p, 0, pk.img.w as f32, pk.img.h as f32), Color32::from_white_alpha(a));
                        painter.rect_stroke(area, 0.0, Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 90)));
                    } else if let Some((id, uv)) = sh.tex.tile(self.tile) {
                        let mut m = egui::Mesh::with_texture(id);
                        m.add_rect_with_uv(r, uv, Color32::from_white_alpha(150));
                        painter.add(Shape::mesh(m));
                    }
                }
                _ => {}
            }
            painter.rect_stroke(r, 0.0, Stroke::new(1.5, Color32::WHITE));
            if let (Tool::Rect | Tool::Height, Some((sx, sy))) = (self.tool, self.rect_start) {
                let a = cell_rect(sx.min(hx), sy.min(hy));
                let b = cell_rect(sx.max(hx), sy.max(hy));
                painter.rect_stroke(a.union(b), 0.0, Stroke::new(2.0, ACCENT));
            }
        }
        painter.rect_stroke(map_rect, 0.0, Stroke::new(1.0, Color32::from_gray(90)));

        // Footer info
        let mut info = String::new();
        if let Some((hx, hy)) = self.hover {
            info = format!("x {hx}, y {hy}");
            let i = map.idx(hx, hy);
            let top = [map.above[i], map.decor[i], map.ground[i]].into_iter().find(|v| *v >= 0);
            if let Some(t) = top.and_then(|v| proj.tiles.get(v as usize)) {
                info.push_str(&format!("   •   {}", t.name));
            }
            if proj.cell_solid(map, hx, hy) {
                info.push_str("   •   blocked");
            }
            if map.has_heights() {
                if map.face(hx, hy).is_some() {
                    info.push_str("   •   cliff");
                } else {
                    info.push_str(&format!("   •   height {}", map.level(hx, hy)));
                }
                match map.mark(hx, hy) {
                    crate::height::MARK_STAIRS => info.push_str(", stairs"),
                    crate::height::MARK_LEDGE => info.push_str(", ledge"),
                    crate::height::MARK_HOLE => info.push_str(", hole"),
                    _ => {}
                }
            }
            if let Some(oi) = map.object_at(hx, hy) {
                let o = &map.objects[oi];
                info.push_str(&format!("   •   {} ({})", o.name, behaviors::get(&o.behavior).name));
            }
        }
        if !info.is_empty() {
            let pos = rect.left_bottom() + vec2(8.0, -8.0);
            let galley = painter.layout_no_wrap(info, egui::FontId::proportional(13.0), Color32::WHITE);
            let bg = Rect::from_min_size(pos - vec2(4.0, galley.size().y + 2.0), galley.size() + vec2(8.0, 4.0));
            painter.rect_filled(bg, 3.0, Color32::from_black_alpha(170));
            painter.galley(pos - vec2(0.0, galley.size().y), galley, Color32::WHITE);
        }
    }

    /// Where the ⚡ handle goes: the selected object, if something can happen to it.
    fn link_handle(&self, map: &Map) -> Option<(u32, i32, i32)> {
        if self.tool != Tool::Objects || self.pick.is_some() {
            return None;
        }
        let o = &map.objects[self.sel_index(map)?];
        links::can_fire(o).then_some((o.id, o.x, o.y))
    }

    /// Lines from causes to results: for the selected object, or all of them.
    fn draw_links(&self, painter: &egui::Painter, proj: &Project, sel: Option<u32>, cell_rect: &dyn Fn(i32, i32) -> Rect) {
        let map = &proj.maps[self.cur];
        let find = |id: u32| map.objects.iter().find(|o| o.id == id);
        if let Some(o) = sel.and_then(find) {
            // The room a shutter door watches.
            if o.behavior == "shutter" && o.param("opens") != behaviors::SHUTTER_OPENS[1] && map.camera == CameraMode::Screen {
                let (rx, ry) = links::room_of(proj, map, o.x, o.y);
                let (sw, shh) = (proj.settings.screen_w as i32, proj.settings.screen_h as i32);
                let r = cell_rect(rx * sw, ry * shh).union(cell_rect((rx + 1) * sw - 1, (ry + 1) * shh - 1));
                painter.rect_stroke(r.shrink(2.0), 4.0, Stroke::new(2.5, Color32::from_rgb(255, 130, 90)));
            }
        }
        let mut labels: Vec<(u32, String, Color32)> = vec![];
        for l in links::map_links(proj, self.cur) {
            let mine = sel.map(|id| l.from == id || l.to == id).unwrap_or(false);
            if !self.show_links && !mine {
                continue;
            }
            let (Some(a), Some(b)) = (find(l.from), find(l.to)) else { continue };
            let col = match l.kind {
                LinkKind::Beat => Color32::from_rgb(255, 130, 90),
                LinkKind::Event => Color32::from_rgb(255, 225, 80),
                LinkKind::Key => Color32::from_rgb(120, 200, 255),
            };
            let col = if sel.is_none() || mine { col } else { col.gamma_multiply(0.35) };
            let (p, q) = (cell_rect(a.x, a.y).center(), cell_rect(b.x, b.y).center());
            let d = q - p;
            if d.length() > 1.0 {
                let u = d.normalized();
                let tip = q - u * (cell_rect(b.x, b.y).width() * 0.45);
                let side = vec2(-u.y, u.x) * 5.0;
                painter.line_segment([p, tip], Stroke::new(2.0, col));
                painter.add(Shape::convex_polygon(vec![tip + u * 4.0, tip - u * 8.0 + side, tip - u * 8.0 - side], col, Stroke::NONE));
                painter.circle_filled(p, 3.5, col);
            }
            if (mine || cell_rect(0, 0).width() >= 24.0) && !labels.iter().any(|x| x.0 == l.to && x.1 == l.label) {
                labels.push((l.to, l.label.clone(), col));
            }
        }
        for (k, (to, text, col)) in labels.iter().enumerate() {
            if let Some(o) = find(*to) {
                let row = labels[..k].iter().filter(|x| x.0 == *to).count() as f32;
                tag(painter, cell_rect(o.x, o.y).center_bottom() + vec2(0.0, 9.0 + row * 16.0), text, *col);
            }
        }
    }

    /// The ⚡ was dropped on something: choose what happens.
    fn link_popup(&mut self, ctx: &egui::Context, proj: &mut Project, sh: &mut Shared) {
        let Some((from, to, pos)) = self.link_menu else { return };
        let map = &proj.maps[self.cur];
        let (Some(a), Some(b)) = (map.objects.iter().find(|o| o.id == from), map.objects.iter().find(|o| o.id == to)) else {
            self.link_menu = None;
            return;
        };
        let (when, choices) = (links::trigger(a), links::link_choices(b));
        let mut chosen = None;
        let mut close = ctx.input(|i| i.key_pressed(Key::Escape));
        egui::Window::new("link_popup").title_bar(false).resizable(false).collapsible(false).fixed_pos(pos + vec2(8.0, 8.0)).show(ctx, |ui| {
            ui.label(RichText::new(format!("⚡ When {when}:")).strong().color(ACCENT));
            for (act, text) in &choices {
                if ui.button(RichText::new(text).size(15.0)).clicked() {
                    chosen = Some(*act);
                }
            }
            if ui.small_button("Cancel").clicked() {
                close = true;
            }
        });
        if let Some(act) = chosen {
            self.push_undo(proj);
            if let Some(ev) = links::make_link(proj, self.cur, from, to, act) {
                sh.set_status(format!("Linked with the event ⚡ {ev}. Try it with ▶ Test this map."), ctx);
            }
            sh.changed();
            close = true;
        }
        if close {
            self.link_menu = None;
        }
    }

    fn object_menu(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        let Some(id) = self.ctx_obj else {
            ui.close_menu();
            return;
        };
        let Some(i) = proj.maps[self.cur].objects.iter().position(|o| o.id == id) else {
            ui.close_menu();
            return;
        };
        ui.label(RichText::new(&proj.maps[self.cur].objects[i].name).strong());
        if ui.button("📑 Duplicate").clicked() {
            self.push_undo(proj);
            self.duplicate(proj, i);
            sh.changed();
            ui.close_menu();
        }
        if proj.maps[self.cur].objects[i].behavior != "none" && ui.button("📜 See its script").clicked() {
            sh.goto = Some(Goto::ObjectScript(self.cur, id));
            ui.close_menu();
        }
        if ui.button("🗑 Delete").clicked() {
            self.push_undo(proj);
            proj.maps[self.cur].objects.remove(i);
            self.sel = None;
            sh.changed();
            ui.close_menu();
        }
    }

    fn duplicate(&mut self, proj: &mut Project, i: usize) {
        let map = &mut proj.maps[self.cur];
        let mut o = map.objects[i].clone();
        // Find a free spot nearby.
        let mut spot = (o.x + 1, o.y);
        'find: for r in 1..6 {
            for (dx, dy) in [(r, 0), (0, r), (-r, 0), (0, -r), (r, r), (-r, r)] {
                let (x, y) = (o.x + dx, o.y + dy);
                if map.inside(x, y) && map.object_at(x, y).is_none() {
                    spot = (x, y);
                    break 'find;
                }
            }
        }
        o.x = spot.0.clamp(0, map.w as i32 - 1);
        o.y = spot.1.clamp(0, map.h as i32 - 1);
        o.name = Project::unique_name(map.objects.iter().map(|o| o.name.clone()), &o.name);
        let idx = map.add_object(o);
        self.sel = Some(map.objects[idx].id);
    }

    fn finish_stroke(&mut self, proj: &mut Project, sh: &mut Shared) {
        if !self.stroke {
            return;
        }
        if let (Tool::Height, Some((sx, sy)), Some((ex, ey))) = (self.tool, self.rect_start, self.stroke_last) {
            let erase = self.wall_target == 1;
            let cur = self.cur;
            for y in sy.min(ey)..=sy.max(ey) {
                for x in sx.min(ex)..=sx.max(ex) {
                    self.apply_hbrush(&mut proj.maps[cur], x, y, erase);
                }
            }
            sh.changed();
        }
        if let (Tool::Rect, Some((sx, sy)), Some((ex, ey))) = (self.tool, self.rect_start, self.stroke_last) {
            let layer = self.paint_layer(proj);
            let tile = self.tile as i32;
            let map = &mut proj.maps[self.cur];
            for y in sy.min(ey)..=sy.max(ey) {
                for x in sx.min(ex)..=sx.max(ex) {
                    set_cell(map, x, y, layer, tile, self.layer == LayerSel::Auto && layer == Layer::Ground);
                }
            }
            sh.changed();
        }
        self.stroke = false;
        self.stroke_last = None;
        self.rect_start = None;
        self.drag_obj = None;
        self.drag_spot = None;
        self.moved_once = false;
    }

    fn paint_layer(&self, proj: &Project) -> Layer {
        match self.layer {
            LayerSel::Only(l) => l,
            LayerSel::Auto => proj.tiles.get(self.tile).map(|t| t.auto_layer()).unwrap_or(Layer::Ground),
        }
    }

    fn erase_cell(&self, map: &mut Map, x: i32, y: i32) {
        if !map.inside(x, y) {
            return;
        }
        let i = map.idx(x, y);
        match self.layer {
            LayerSel::Only(l) => map.layer_mut(l)[i] = -1,
            LayerSel::Auto => {
                if map.above[i] >= 0 {
                    map.above[i] = -1;
                } else if map.decor[i] >= 0 {
                    map.decor[i] = -1;
                } else {
                    map.ground[i] = -1;
                }
            }
        }
    }

    fn edit(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared, (x, y): (i32, i32), primary: bool, secondary: bool) {
        let first = !self.stroke;
        let same_cell = self.stroke_last == Some((x, y));
        let inside = proj.maps[self.cur].inside(x, y);

        // Picking a door's arrival spot
        if let Some(p) = self.pick {
            if first && primary && inside {
                let name = proj.maps[self.cur].name.clone();
                if let Some(o) = proj.maps.get_mut(p.src_map).and_then(|m| m.objects.iter_mut().find(|o| o.id == p.obj)) {
                    o.params.insert("map".into(), name);
                    o.params.insert("x".into(), x.to_string());
                    o.params.insert("y".into(), y.to_string());
                    sh.changed();
                }
                self.cur = p.src_map;
                self.sel = Some(p.obj);
                self.pick = None;
                self.stroke = true;
                sh.set_status("Arrival spot set!", ui.ctx());
            }
            self.stroke = true;
            return;
        }

        let alt = ui.input(|i| i.modifiers.alt);
        match self.tool {
            Tool::Paint | Tool::Fill | Tool::Rect | Tool::Erase => {
                if alt && primary && inside {
                    let map = &proj.maps[self.cur];
                    let i = map.idx(x, y);
                    if let Some(v) = [map.above[i], map.decor[i], map.ground[i]].into_iter().find(|v| *v >= 0) {
                        self.tile = v as usize;
                        self.stamp = None;
                    }
                    self.stroke = true;
                    return;
                }
                if !first && same_cell {
                    return;
                }
                let (mw, mh) = (proj.maps[self.cur].w as i32, proj.maps[self.cur].h as i32);
                let clamped = (x.clamp(0, mw - 1), y.clamp(0, mh - 1));
                if first {
                    self.push_undo(proj);
                    self.stroke = true;
                    if self.tool == Tool::Rect && primary {
                        self.rect_start = Some(clamped);
                    }
                }
                self.stroke_last = Some(if self.tool == Tool::Rect { clamped } else { (x, y) });
                if !inside || (self.tool == Tool::Rect && primary) {
                    return;
                }
                let erase = secondary || self.tool == Tool::Erase;
                if erase && self.layer == LayerSel::Auto {
                    // a house or tree goes as a whole, the way it came
                    if let Some(p) = pack::piece_at(proj, self.cur, x, y) {
                        if first || pack::get().pieces[p.0].w * pack::get().pieces[p.0].h == 1 {
                            pack::remove(proj, self.cur, p);
                            sh.tex.dirty = true;
                            sh.changed();
                        }
                        return;
                    }
                }
                if let (false, Tool::Paint, Some(piece)) = (erase, self.tool, self.stamp) {
                    let p = &pack::get().pieces[piece];
                    let (sx, sy) = *self.rect_start.get_or_insert((x, y));
                    // dragging repeats floors, walls and small plants; big things need a click each
                    let repeat = matches!(p.kind.as_str(), "ground" | "wall" | "deco") && (x - sx).rem_euclid(p.w) == 0 && (y - sy).rem_euclid(p.h) == 0;
                    if first || repeat {
                        self.place_stamp(proj, piece, x, y);
                        sh.tex.dirty = true;
                        sh.changed();
                    }
                    return;
                }
                if erase {
                    let map = &mut proj.maps[self.cur];
                    self.erase_cell(map, x, y);
                    sh.changed();
                    return;
                }
                let layer = self.paint_layer(proj);
                let tile = self.tile as i32;
                let clear_decor = self.layer == LayerSel::Auto && layer == Layer::Ground;
                let map = &mut proj.maps[self.cur];
                match self.tool {
                    Tool::Paint => {
                        set_cell(map, x, y, layer, tile, clear_decor);
                        sh.changed();
                    }
                    Tool::Fill if first => {
                        flood_fill(map, x, y, layer, tile);
                        sh.changed();
                    }
                    _ => {}
                }
            }
            Tool::Walls => {
                if !inside || same_cell {
                    return;
                }
                if first {
                    self.push_undo(proj);
                    self.stroke = true;
                    let solid = proj.cell_solid(&proj.maps[self.cur], x, y);
                    // 1 = make blocked, 2 = make walkable, 0 = automatic
                    self.wall_target = if secondary { 0 } else if solid { 2 } else { 1 };
                }
                self.stroke_last = Some((x, y));
                // Store the simplest value that gives the wanted result.
                let target = self.wall_target;
                let cur = self.cur;
                let i = proj.maps[cur].idx(x, y);
                proj.maps[cur].walls[i] = 0;
                let auto_solid = proj.cell_solid(&proj.maps[cur], x, y);
                proj.maps[cur].walls[i] = match (target, auto_solid) {
                    (0, _) | (1, true) | (2, false) => 0,
                    (1, false) => 1,
                    _ => 2,
                };
                sh.changed();
            }
            Tool::Height => {
                let (mw, mh) = (proj.maps[self.cur].w as i32, proj.maps[self.cur].h as i32);
                let clamped = (x.clamp(0, mw - 1), y.clamp(0, mh - 1));
                if first {
                    self.push_undo(proj);
                    self.stroke = true;
                    self.wall_target = secondary as u8;
                    if self.hbox {
                        self.rect_start = Some(clamped);
                    }
                }
                if self.hbox {
                    self.stroke_last = Some(clamped);
                    return;
                }
                if !inside || (!first && same_cell) {
                    return;
                }
                self.stroke_last = Some((x, y));
                let erase = self.wall_target == 1;
                let cur = self.cur;
                self.apply_hbrush(&mut proj.maps[cur], x, y, erase);
                sh.changed();
            }
            Tool::Start => {
                if first && inside && primary {
                    proj.settings.start_map = proj.maps[self.cur].name.clone();
                    proj.settings.start_x = x;
                    proj.settings.start_y = y;
                    sh.changed();
                    sh.set_status("Start position set!", ui.ctx());
                }
                self.stroke = true;
            }
            Tool::Objects => {
                if !primary {
                    self.stroke = true;
                    return;
                }
                if first {
                    self.stroke = true;
                    self.stroke_last = Some((x, y));
                    let map = &proj.maps[self.cur];
                    if let Some(i) = map.object_at(x, y) {
                        let id = map.objects[i].id;
                        self.sel = Some(id);
                        self.drag_obj = Some(id);
                    } else if inside {
                        self.push_undo(proj);
                        self.place_object(proj, x, y);
                        sh.changed();
                    }
                    return;
                }
                // Dragging an object
                if let Some(id) = self.drag_obj {
                    if inside && !same_cell {
                        let map = &proj.maps[self.cur];
                        if map.object_at(x, y).is_none() {
                            if !self.moved_once {
                                self.push_undo(proj);
                                self.moved_once = true;
                            }
                            if let Some(o) = proj.maps[self.cur].objects.iter_mut().find(|o| o.id == id) {
                                o.x = x;
                                o.y = y;
                            }
                            sh.changed();
                        }
                        self.stroke_last = Some((x, y));
                    }
                }
            }
            Tool::Spots => {
                let map = &proj.maps[self.cur];
                if secondary {
                    if first {
                        if let Some(si) = map.spot_at(x, y) {
                            self.push_undo(proj);
                            proj.maps[self.cur].spots.remove(si);
                            self.spot_sel = None;
                            sh.changed();
                        }
                    }
                    self.stroke = true;
                    return;
                }
                if first {
                    self.stroke = true;
                    self.stroke_last = Some((x, y));
                    if let Some(si) = map.spot_at(x, y) {
                        self.spot_sel = Some(si);
                        self.drag_spot = Some(si);
                    } else if inside {
                        self.push_undo(proj);
                        let name = Project::unique_name(map.spots.iter().map(|s| s.name.clone()), "Spot");
                        proj.maps[self.cur].spots.push(Spot { name, x, y });
                        let si = proj.maps[self.cur].spots.len() - 1;
                        self.spot_sel = Some(si);
                        self.drag_spot = Some(si);
                        self.moved_once = true;
                        sh.changed();
                    }
                    return;
                }
                if let Some(si) = self.drag_spot {
                    if inside && !same_cell && si < proj.maps[self.cur].spots.len() {
                        if !self.moved_once {
                            self.push_undo(proj);
                            self.moved_once = true;
                        }
                        let sp = &mut proj.maps[self.cur].spots[si];
                        sp.x = x;
                        sp.y = y;
                        self.stroke_last = Some((x, y));
                        sh.changed();
                    }
                }
            }
            Tool::Hand => {}
        }
    }

    fn place_object(&mut self, proj: &mut Project, x: i32, y: i32) {
        let b = behaviors::get(self.place);
        let map = &proj.maps[self.cur];
        let base = if b.id == "talk" { "Villager" } else { b.default_name };
        let name = Project::unique_name(map.objects.iter().map(|o| o.name.clone()), base);
        let sprite = if proj.sprite_index(b.default_sprite).is_some() { b.default_sprite.to_string() } else { String::new() };
        let mut o = Object {
            name,
            x,
            y,
            sprite,
            solid: b.solid,
            behavior: b.id.to_string(),
            params: behaviors::default_params(b.id),
            ..Default::default()
        };
        if b.id == "custom" {
            o.script = behaviors::CUSTOM_TEMPLATE.to_string();
        }
        if b.id == "door" {
            // Point the new door at another map if there is one.
            if let Some(other) = proj.maps.iter().enumerate().find(|(i, _)| *i != self.cur) {
                o.params.insert("map".into(), other.1.name.clone());
            }
        }
        if let (Some(item), "item") = (&self.place_item, b.id) {
            o.params.insert("item".into(), item.clone());
            o.name = Project::unique_name(proj.maps[self.cur].objects.iter().map(|o| o.name.clone()), item);
            if let Some(si) = crate::items::pic(proj, item) {
                o.sprite = proj.sprites[si].name.clone();
            }
        }
        let map = &mut proj.maps[self.cur];
        let idx = map.add_object(o);
        self.sel = Some(map.objects[idx].id);
    }

    /// The next click on the map puts this item there.
    pub fn place_item(&mut self, name: String) {
        self.tool = Tool::Objects;
        self.place = "item";
        self.place_item = Some(name);
        self.sel = None;
    }

    // -----------------------------------------------------------------------
    // Inspector
    // -----------------------------------------------------------------------

    fn spot_inspector(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        let cur = self.cur;
        ui.label(RichText::new("📍 Spots on this map").strong().size(16.0).color(ACCENT));
        hint(ui, "A spot is a named place, so you never type positions. Click the map to add one, drag it to move it.");
        hint(ui, "Use them in scenes, door arrivals, and code: walk_to(\"Well\"), teleport(\"Gate\"), camera_to(\"Hill\", 2), warp(\"Town\", \"Gate\").");
        ui.add_space(4.0);
        if proj.maps[cur].spots.is_empty() {
            hint(ui, "No spots yet.");
        }
        let mut remove = None;
        for si in 0..proj.maps[cur].spots.len() {
            let sel = self.spot_sel == Some(si);
            let (name, x, y) = {
                let sp = &proj.maps[cur].spots[si];
                (sp.name.clone(), sp.x, sp.y)
            };
            if ui.selectable_label(sel, format!("📍 {name}")).clicked() {
                self.spot_sel = Some(si);
                self.pending_focus = Some((x, y));
            }
            if sel {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    let mut n = name.clone();
                    ui.horizontal(|ui| {
                        ui.label("Name:");
                        if ui.add(egui::TextEdit::singleline(&mut n).desired_width(150.0)).changed() && !n.trim().is_empty() {
                            proj.maps[cur].spots[si].name = n.clone();
                            sh.changed();
                        }
                    });
                    let mname = proj.maps[cur].name.clone();
                    for code in [
                        format!("walk({})", crate::js::text(&n)),
                        format!("teleport({})", crate::js::text(&n)),
                        format!("cameraTo({}, 2)", crate::js::text(&n)),
                        format!("warp({}, {})", crate::js::text(&mname), crate::js::text(&n)),
                    ] {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&code).monospace());
                            if ui.small_button("📋").on_hover_text("Copy").clicked() {
                                ui.ctx().copy_text(code.clone());
                            }
                        });
                    }
                    if ui.button("🗑 Remove this spot").clicked() {
                        remove = Some(si);
                    }
                });
            }
        }
        if let Some(si) = remove {
            self.push_undo(proj);
            proj.maps[cur].spots.remove(si);
            self.spot_sel = None;
            sh.changed();
        }
    }

    fn inspector(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        if self.tool == Tool::Spots {
            self.spot_inspector(ui, proj, sh);
            return;
        }
        if let Some(i) = self.sel_index(&proj.maps[self.cur]) {
            self.object_inspector(ui, proj, sh, i);
        } else {
            self.map_properties(ui, proj, sh);
        }
    }

    fn object_inspector(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared, i: usize) {
        let cur = self.cur;
        let id = proj.maps[cur].objects[i].id;
        ui.horizontal(|ui| {
            let b = behaviors::get(&proj.maps[cur].objects[i].behavior);
            ui.label(RichText::new(format!("{} {}", b.icon, proj.maps[cur].objects[i].name)).strong().size(16.0).color(ACCENT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("✖").on_hover_text("Close (Esc)").clicked() {
                    self.sel = None;
                }
            });
        });
        let mut changed = false;
        let mut start_pick: Option<String> = None;

        // Name
        {
            let old_name = proj.maps[cur].objects[i].name.clone();
            let o = &mut proj.maps[cur].objects[i];
            ui.horizontal(|ui| {
                ui.label("Name:");
                changed |= ui.add(egui::TextEdit::singleline(&mut o.name).desired_width(170.0)).changed();
                tip(ui, "Shown above messages when it talks. Scripts and scenes find it by this name.");
            });
            let new_name = o.name.clone();
            if new_name != old_name && !new_name.trim().is_empty() {
                proj.rename_object(cur, &old_name, &new_name);
            }
        }

        // Behavior
        section(ui, "What does it do?");
        let old_beh = proj.maps[cur].objects[i].behavior.clone();
        let mut new_beh = old_beh.clone();
        egui::ComboBox::from_id_salt(("beh", id)).width(230.0).selected_text(format!("{} {}", behaviors::get(&old_beh).icon, behaviors::get(&old_beh).name)).show_ui(ui, |ui| {
            for b in BEHAVIORS {
                ui.selectable_value(&mut new_beh, b.id.to_string(), format!("{} {}", b.icon, b.name)).on_hover_text(b.desc);
            }
        });
        if new_beh != old_beh {
            self.push_undo(proj);
            let o = &mut proj.maps[cur].objects[i];
            if (actions::is_action(&old_beh) || actions::is_action(&new_beh)) && !o.script.trim().is_empty() {
                // Code written for one kind would do strange things in the other.
                o.script.clear();
                sh.set_status(format!("Its own code was for the old kind, so it is gone now. {CTRL}+Z brings it back."), ui.ctx());
            }
            if new_beh == "custom" && o.script.trim().is_empty() {
                o.script = if actions::is_action(&old_beh) { behaviors::CUSTOM_TEMPLATE.into() } else { behaviors::to_custom_code(&old_beh, &o.params) };
            }
            for (k, v) in behaviors::default_params(&new_beh) {
                o.params.entry(k).or_insert(v);
            }
            o.behavior = new_beh.clone();
            changed = true;
        }
        let b = behaviors::get(&proj.maps[cur].objects[i].behavior);
        hint(ui, b.desc);

        // Behavior settings
        let maps: Vec<String> = proj.maps.iter().map(|m| m.name.clone()).collect();
        let has_xy = b.params.iter().any(|p| p.key == "x") && b.params.iter().any(|p| p.key == "y");
        for pd in b.params {
            if has_xy && (pd.key == "x" || pd.key == "y") {
                continue;
            }
            let o_params = proj.maps[cur].objects[i].params.clone();
            let mut val = o_params.get(pd.key).cloned().unwrap_or_else(|| pd.default.to_string());
            let before = val.clone();
            ui.add_space(2.0);
            match pd.kind {
                ParamKind::Map => {
                    ui.horizontal(|ui| {
                        ui.label(pd.label);
                        map_picker(ui, ("pmap", id, pd.key), &mut val, proj);
                    });
                    if has_xy {
                        let x = o_params.get("x").map(|s| behaviors::parse_num(s) as i32).unwrap_or(0);
                        let y = o_params.get("y").map(|s| behaviors::parse_num(s) as i32).unwrap_or(0);
                        ui.horizontal(|ui| {
                            ui.label(format!("Arrive at x {x}, y {y}"));
                            if ui.button("📍 Pick on map").on_hover_text("Choose the arrival spot by clicking on the other map").clicked() {
                                start_pick = Some(val.clone());
                            }
                        });
                        if !maps.contains(&val) && !val.is_empty() {
                            ui.label(RichText::new("⚠ That map doesn't exist.").color(Color32::from_rgb(255, 140, 100)));
                        }
                        if sh.advanced {
                            let mut xs = o_params.get("x").cloned().unwrap_or_default();
                            let mut ys = o_params.get("y").cloned().unwrap_or_default();
                            let (ox, oy) = (xs.clone(), ys.clone());
                            ui.horizontal(|ui| {
                                ui.label("x");
                                ui.add(egui::TextEdit::singleline(&mut xs).desired_width(36.0));
                                ui.label("y");
                                ui.add(egui::TextEdit::singleline(&mut ys).desired_width(36.0));
                            });
                            if xs != ox || ys != oy {
                                let o = &mut proj.maps[cur].objects[i];
                                o.params.insert("x".into(), xs);
                                o.params.insert("y".into(), ys);
                                changed = true;
                            }
                        }
                    }
                }
                _ => {
                    super::stats_widgets::param_field(ui, id, b.id, pd, &mut val, proj, sh);
                }
            }
            if val != before {
                // another item to pick up: it looks like that item now
                if b.id == "item" && pd.key == "item" {
                    let pic = |n: &str| crate::items::pic(proj, n).map(|i| proj.sprites[i].name.clone());
                    let (old, new) = (pic(&before), pic(&val));
                    let o = &mut proj.maps[cur].objects[i];
                    if let Some(n) = new.filter(|_| o.sprite.is_empty() || old.as_deref() == Some(o.sprite.as_str())) {
                        o.sprite = n;
                    }
                }
                proj.maps[cur].objects[i].params.insert(pd.key.to_string(), val);
                changed = true;
            }
        }

        if b.id != "none" {
            ui.add_space(4.0);
            let own = b.id == "custom" || actions::is_action(b.id) && !proj.maps[cur].objects[i].script.trim().is_empty();
            ui.horizontal(|ui| {
                let text = if b.id == "custom" { "📜 Edit script" } else { "📜 See its script" };
                if ui.button(RichText::new(text).strong()).on_hover_text("The code the game runs for this. You can change it.").clicked() {
                    sh.goto = Some(Goto::ObjectScript(cur, id));
                }
                if own {
                    hint(ui, &format!("its own code, {} lines", proj.maps[cur].objects[i].script.lines().count()));
                } else {
                    hint(ui, "ready-made");
                }
            });
            if own && b.id == "enemy" {
                hint(ui, "\"How it moves\" does nothing now: its own code moves it.");
            }
        }

        // Doors: what opens them. Everything else: what it changes.
        if let Some(d) = links::door_story(proj, cur, &proj.maps[cur].objects[i]) {
            section(ui, "How does it open?");
            ui.label(&d.text);
            show_parts(ui, &d.parts, sh);
            if !d.problem.is_empty() {
                problem(ui, &d.problem);
            }
            if b.id == "shutter" {
                hint(ui, "To open it another way: click a monster, switch or person and drag its ⚡ here.");
            }
        }
        {
            let o = &proj.maps[cur].objects[i];
            let mut then: Vec<links::Part> = vec![];
            for ev in links::events_of(o) {
                then.extend(links::event_story(proj, ev).results);
            }
            for l in links::map_links(proj, cur).iter().filter(|l| l.from == id && l.kind != LinkKind::Event) {
                if let Some(t) = proj.maps[cur].objects.iter().find(|t| t.id == l.to) {
                    let text = if l.kind == LinkKind::Beat { format!("{} opens, if it was the last one in this room", t.name) } else { format!("{} can be opened", t.name) };
                    then.push(links::Part { icon: "🚪", text, place: links::Place::Object(cur, t.id) });
                }
            }
            if !then.is_empty() {
                section(ui, &format!("When {}", links::trigger(o)));
                show_parts(ui, &then, sh);
            }
        }

        // Look
        section(ui, "Look");
        {
            let mut spr = proj.maps[cur].objects[i].sprite.clone();
            if sprite_picker(ui, ("ospr", id), &mut spr, proj, &sh.tex, true) {
                proj.maps[cur].objects[i].sprite = spr;
                changed = true;
            }
            let o = &mut proj.maps[cur].objects[i];
            ui.horizontal(|ui| {
                ui.label("Facing:");
                for d in Dir::ALL {
                    if ui.selectable_label(o.facing == d, d.arrow()).on_hover_text(d.name()).clicked() {
                        o.facing = d;
                        changed = true;
                    }
                }
            });
            changed |= ui.checkbox(&mut o.solid, "Blocks the player").changed();
            if sh.advanced {
                changed |= ui.checkbox(&mut o.hidden, "Starts hidden (use show() in a script)").changed();
            }
            if let Some(si) = proj.sprite_index(&proj.maps[cur].objects[i].sprite) {
                let o = &proj.maps[cur].objects[i];
                let (mut l, mut p, mut w) = (o.anim, o.pace, o.walk);
                let own = if l.is_still() && o.behavior == "item" { crate::items::find(proj, o.param("item")).map(|i| i.anim).filter(|a| !a.is_still()) } else { None };
                let title = if l.is_still() { "🌀 How it moves".to_string() } else { format!("🌀 How it moves: {}", l.name()) };
                egui::CollapsingHeader::new(title).id_salt(("loop", id)).default_open(!l.is_still()).show(ui, |ui| {
                    if let Some(a) = own {
                        hint(ui, &format!("The Items tab says: {}. Pick something else here only for this one.", a.name()));
                    }
                    changed |= style_picker::loops(ui, sh, "object", &proj.sprites[si], &mut l, Some(&mut p));
                });
                if proj.sprites[si].kind == SpriteKind::Character {
                    let title = if w.is_steps() { "🚶 How it walks".to_string() } else { format!("🚶 How it walks: {}", w.name()) };
                    egui::CollapsingHeader::new(title).id_salt(("walk", id)).default_open(!w.is_steps()).show(ui, |ui| {
                        changed |= style_picker::walks(ui, sh, "object", &proj.sprites[si], &mut w);
                    });
                }
                let o = &mut proj.maps[cur].objects[i];
                (o.anim, o.pace, o.walk) = (l, p, w);
            }
        }

        // Movement
        let is_char = proj.sprite_index(&proj.maps[cur].objects[i].sprite).map(|s| proj.sprites[s].kind == SpriteKind::Character).unwrap_or(false);
        if is_char || proj.maps[cur].objects[i].movement != MoveKind::Still {
            section(ui, "Movement");
            let o = &mut proj.maps[cur].objects[i];
            egui::ComboBox::from_id_salt(("move", id)).selected_text(o.movement.label()).show_ui(ui, |ui| {
                for m in MoveKind::ALL {
                    changed |= ui.selectable_value(&mut o.movement, m, m.label()).changed();
                }
            });
            match o.movement {
                MoveKind::Wander => {
                    ui.horizontal(|ui| {
                        ui.label("How far:");
                        changed |= ui.add(egui::DragValue::new(&mut o.move_range).range(1..=20).suffix(" tiles")).changed();
                    });
                }
                MoveKind::Patrol => {
                    ui.horizontal(|ui| {
                        ui.label("Walk");
                        changed |= ui.add(egui::DragValue::new(&mut o.move_range).range(1..=30).suffix(" tiles")).changed();
                        for d in Dir::ALL {
                            if ui.selectable_label(o.move_dir == d, d.arrow()).clicked() {
                                o.move_dir = d;
                                changed = true;
                            }
                        }
                    });
                }
                _ => {}
            }
        }

        // Events
        {
            let o = &proj.maps[cur].objects[i];
            let (mut show_when, mut hide_when, mut fires) = (o.show_when.clone(), o.hide_when.clone(), o.fires.clone());
            let solid = o.solid;
            let beh = o.behavior.clone();
            let n = [&show_when, &hide_when, &fires].iter().filter(|s| !s.trim().is_empty()).count();
            let title = if n == 0 { "⚡ Events".to_string() } else { format!("⚡ Events ({n})") };
            egui::CollapsingHeader::new(RichText::new(title).strong().color(ACCENT)).id_salt(("obj_events", id)).default_open(n > 0).show(ui, |ui| {
                hint(ui, "An event is a signal with a name. Quick way: drag this thing's ⚡ on the map onto what should change.");
                let mut ch = false;
                ui.horizontal(|ui| {
                    ui.label("Appear only after:");
                    ch |= event_field(ui, ("ev_show", id), &mut show_when, proj);
                });
                ui.horizontal(|ui| {
                    ui.label("Disappear after:");
                    ch |= event_field(ui, ("ev_hide", id), &mut hide_when, proj);
                });
                ui.horizontal(|ui| {
                    ui.label(match beh.as_str() {
                        "enemy" => "When beaten, fire:",
                        "pot" => "When smashed, fire:",
                        "bush" => "When cut, fire:",
                        _ if solid => "When used, fire:",
                        _ => "When stepped on, fire:",
                    });
                    ch |= event_field(ui, ("ev_fire", id), &mut fires, proj);
                });
                if ch {
                    let o = &mut proj.maps[cur].objects[i];
                    o.show_when = show_when.trim().to_string();
                    o.hide_when = hide_when.trim().to_string();
                    o.fires = fires.trim().to_string();
                    changed = true;
                }
                if !proj.maps[cur].objects[i].fires.is_empty() {
                    let ev = proj.maps[cur].objects[i].fires.clone();
                    if ui.link("See everything that uses this event").clicked() {
                        sh.goto = Some(Goto::Event(ev));
                    }
                }
            });
        }

        if sh.advanced {
            section(ui, "Position");
            let (mw, mh) = (proj.maps[cur].w as i32, proj.maps[cur].h as i32);
            let o = &mut proj.maps[cur].objects[i];
            ui.horizontal(|ui| {
                ui.label("x");
                changed |= ui.add(egui::DragValue::new(&mut o.x).range(0..=mw - 1)).changed();
                ui.label("y");
                changed |= ui.add(egui::DragValue::new(&mut o.y).range(0..=mh - 1)).changed();
                ui.label(RichText::new(format!("id {}", o.id)).weak());
            });
        }

        ui.add_space(8.0);
        ui.separator();
        let mut delete = false;
        let mut dup = false;
        ui.horizontal(|ui| {
            if ui.button("📑 Duplicate").clicked() {
                dup = true;
            }
            if ui.button("🗑 Delete").clicked() {
                delete = true;
            }
        });

        if changed {
            sh.changed();
        }
        if dup {
            self.push_undo(proj);
            self.duplicate(proj, i);
            sh.changed();
        } else if delete {
            self.push_undo(proj);
            proj.maps[cur].objects.remove(i);
            self.sel = None;
            sh.changed();
        }
        if let Some(target) = start_pick {
            if let Some(ti) = proj.map_index(&target) {
                self.pick = Some(Pick { src_map: cur, obj: id });
                self.cur = ti;
                self.sel = None;
            } else {
                sh.set_status("Choose which map the door goes to first.", ui.ctx());
            }
        }
    }

    fn map_properties(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        let cur = self.cur;
        ui.label(RichText::new("🗺 Map settings").strong().size(16.0).color(ACCENT));
        hint(ui, "Click a person or thing (Objects tool) to edit it.");

        section(ui, "Name");
        let r = ui.add(egui::TextEdit::singleline(&mut self.rename).desired_width(200.0));
        if r.lost_focus() {
            let new = self.rename.trim().to_string();
            let old = proj.maps[cur].name.clone();
            if !new.is_empty() && new != old {
                if proj.map_index(&new).is_some() {
                    sh.set_status("Another map already has that name.", ui.ctx());
                    self.rename = old;
                } else {
                    proj.rename_map(&old, &new);
                    proj.maps[cur].name = new;
                    sh.changed();
                }
            } else {
                self.rename = old;
            }
        }

        section(ui, "Camera");
        {
            let m = &mut proj.maps[cur];
            for c in [CameraMode::Screen, CameraMode::Follow] {
                if ui.radio_value(&mut m.camera, c, c.label()).changed() {
                    sh.changed();
                }
            }
            hint(ui, if m.camera == CameraMode::Screen { "Blue lines show each screen." } else { "The camera stays centered on the player." });
        }

        section(ui, "Music");
        {
            let mut music = proj.maps[cur].music.clone();
            if song_picker(ui, ("map_music", cur), &mut music, proj) {
                proj.maps[cur].music = music;
                sh.changed();
            }
        }

        section(ui, "Sky");
        {
            let m = &mut proj.maps[cur];
            ui.horizontal_wrapped(|ui| {
                for w in crate::anim::Weather::ALL {
                    if ui.selectable_value(&mut m.weather, w, w.name()).changed() {
                        sh.changed();
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                for l in crate::anim::Light::ALL {
                    if ui.selectable_value(&mut m.light, l, l.name()).changed() {
                        sh.changed();
                    }
                }
            });
            if m.light != crate::anim::Light::Day {
                hint(ui, "Lamps, fires and windows of the texture pack shine by themselves.");
            }
        }

        section(ui, "Size");
        ui.horizontal(|ui| {
            ui.label("Width");
            ui.add(egui::DragValue::new(&mut self.new_w).range(4..=256));
            ui.label("Height");
            ui.add(egui::DragValue::new(&mut self.new_h).range(4..=256));
        });
        let (sw, shh) = (proj.settings.screen_w, proj.settings.screen_h);
        ui.horizontal(|ui| {
            if ui.small_button(format!("1 screen ({sw}×{shh})")).clicked() {
                self.new_w = sw;
                self.new_h = shh;
            }
            if ui.small_button("2×2 screens").clicked() {
                self.new_w = sw * 2;
                self.new_h = shh * 2;
            }
            if ui.small_button("3×3").clicked() {
                self.new_w = sw * 3;
                self.new_h = shh * 3;
            }
        });
        let (w, h) = (proj.maps[cur].w, proj.maps[cur].h);
        if (self.new_w, self.new_h) != (w, h) {
            ui.horizontal(|ui| {
                if ui.button("✔ Apply size").clicked() {
                    self.push_undo(proj);
                    let fill = proj.tile_index("Grass").map(|v| v as i32).unwrap_or(-1);
                    proj.maps[cur].resize(self.new_w, self.new_h, fill);
                    sh.changed();
                }
                if ui.button("Cancel").clicked() {
                    self.new_w = w;
                    self.new_h = h;
                }
            });
            if self.new_w < w || self.new_h < h {
                hint(ui, "Making it smaller cuts off the right / bottom.");
            }
        }

        section(ui, "Start");
        if proj.settings.start_map == proj.maps[cur].name {
            ui.label(format!("🚩 The game starts here at x {}, y {}.", proj.settings.start_x, proj.settings.start_y));
        } else {
            ui.label("The game starts on another map.");
        }
        if ui.button("🚩 Choose start position").on_hover_text("Then click on the map").clicked() {
            self.tool = Tool::Start;
        }

        if sh.advanced {
            section(ui, "Advanced");
            ui.horizontal(|ui| {
                ui.label("Background color:");
                let mut c = c32(proj.maps[cur].bg);
                if ui.color_edit_button_srgba(&mut c).changed() {
                    proj.maps[cur].bg = from_c32(c);
                    sh.changed();
                }
            });
            let lines = proj.maps[cur].script.lines().count();
            ui.horizontal(|ui| {
                if ui.button("📜 Map script").on_hover_text("Code that runs when the player enters this map: enter() { ... }").clicked() {
                    sh.goto = Some(Goto::MapScript(cur));
                }
                hint(ui, &format!("{lines} lines"));
            });
        }

        ui.add_space(10.0);
        ui.separator();
        section(ui, "Tips");
        hint(ui, "• Scroll to zoom, middle-drag or hold Space to move around.");
        hint(ui, "• Alt+click picks the tile under the mouse.");
        hint(ui, "• Double-click a person to edit them.");
        hint(ui, "• Trees, water, rocks and walls are solid automatically.");
    }
}

/// Where a piece is in the big picture of the texture pack.
fn pack_uv(p: &pack::Piece, frame: usize, w: f32, h: f32) -> Rect {
    let (x, y) = p.at[frame % p.at.len()];
    let (x, y) = ((x * TS) as f32, (y * TS) as f32);
    Rect::from_min_max(pos2(x / w, y / h), pos2((x + (p.w * 16) as f32) / w, (y + (p.h * 16) as f32) / h))
}

/// Paint one cell. In automatic mode an opaque tile replaces what's on top of it.
fn set_cell(map: &mut Map, x: i32, y: i32, layer: Layer, tile: i32, clear_decor: bool) {
    if !map.inside(x, y) {
        return;
    }
    let i = map.idx(x, y);
    map.layer_mut(layer)[i] = tile;
    if clear_decor {
        map.decor[i] = -1;
    }
}

fn flood_fill(map: &mut Map, x: i32, y: i32, layer: Layer, tile: i32) {
    if !map.inside(x, y) {
        return;
    }
    let (w, h) = (map.w as i32, map.h as i32);
    let target = map.layer(layer)[map.idx(x, y)];
    if target == tile {
        return;
    }
    let mut stack = vec![(x, y)];
    let data = map.layer_mut(layer);
    while let Some((cx, cy)) = stack.pop() {
        if cx < 0 || cy < 0 || cx >= w || cy >= h {
            continue;
        }
        let i = (cy * w + cx) as usize;
        if data[i] != target {
            continue;
        }
        data[i] = tile;
        stack.extend_from_slice(&[(cx + 1, cy), (cx - 1, cy), (cx, cy + 1), (cx, cy - 1)]);
    }
}

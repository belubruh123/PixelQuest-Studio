//! Story tab: Scenes (cutscenes you set up by dragging on a stage), Dialogs
//! (conversations with choices) and Events.

use super::story_widgets::*;
use super::*;
use crate::js::text as code_text;
use crate::story::*;
use eframe::egui::{Key, PointerButton, Pos2, Sense, Stroke, Vec2};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sub {
    Scenes,
    Dialogs,
    Events,
}

#[derive(Clone, PartialEq, Debug)]
enum Drag {
    Camera { grab: Vec2 },
    Actor { name: String },
}

pub struct StoryEditor {
    pub sub: Sub,
    pub scene: usize,
    pub step: Option<usize>,
    zoom: f32,
    pan: Vec2,
    centered_for: Option<(usize, String)>,
    drag: Option<Drag>,
    drag_cell: Option<(i32, i32)>,
    drag_cam: Option<(f32, f32)>,
    show_grid: bool,
    pub dialog: usize,
    pub event: Option<String>,
    new_event: String,
    rename_to: String,
    preview: Option<TextureHandle>,
    preview_rgba: Vec<u8>,
    preview_node: Option<u32>,
    show_code: bool,
}

impl Default for StoryEditor {
    fn default() -> Self {
        StoryEditor {
            sub: Sub::Scenes,
            scene: 0,
            step: None,
            zoom: 2.0,
            pan: Vec2::ZERO,
            centered_for: None,
            drag: None,
            drag_cell: None,
            drag_cam: None,
            show_grid: false,
            dialog: 0,
            event: None,
            new_event: String::new(),
            rename_to: String::new(),
            preview: None,
            preview_rgba: vec![],
            preview_node: None,
            show_code: false,
        }
    }
}

/// The stage map of a scene (or the start map when none is chosen yet).
fn stage_index(proj: &Project, s: &Scene) -> Option<usize> {
    proj.map_index(&s.map).or_else(|| proj.map_index(&proj.settings.start_map)).or(if proj.maps.is_empty() { None } else { Some(0) })
}

fn who_key(who: &str) -> String {
    if who.is_empty() || who.eq_ignore_ascii_case("player") {
        "player".into()
    } else {
        who.to_string()
    }
}

/// Keep a camera center inside the map, like the game does.
fn clamp_center(proj: &Project, map: &Map, x: f32, y: f32) -> (f32, f32) {
    let (vw, vh) = (proj.settings.screen_w as f32, proj.settings.screen_h as f32);
    let (mw, mh) = (map.w as f32, map.h as f32);
    let cx = if mw <= vw { mw / 2.0 } else { x.clamp(vw / 2.0, mw - vw / 2.0) };
    let cy = if mh <= vh { mh / 2.0 } else { y.clamp(vh / 2.0, mh - vh / 2.0) };
    (cx, cy)
}

impl StoryEditor {
    pub fn select_scene(&mut self, i: usize) {
        self.sub = Sub::Scenes;
        if self.scene != i {
            self.step = None;
        }
        self.scene = i;
    }
    pub fn select_dialog(&mut self, i: usize) {
        self.sub = Sub::Dialogs;
        self.dialog = i;
        self.preview_node = None;
    }
    pub fn new_scene(&mut self, proj: &mut Project, sh: &mut Shared) -> usize {
        let name = Project::unique_name(proj.scenes.iter().map(|s| s.name.clone()), "Scene");
        let map = proj.settings.start_map.clone();
        let mut s = Scene { name, map, ..Default::default() };
        if let Some(mi) = proj.map_index(&s.map) {
            let m = &proj.maps[mi];
            let (cx, cy) = clamp_center(proj, m, proj.settings.start_x as f32 + 0.5, proj.settings.start_y as f32 + 0.5);
            s.cam_x = cx;
            s.cam_y = cy;
            s.player_x = proj.settings.start_x;
            s.player_y = proj.settings.start_y;
        }
        proj.scenes.push(s);
        sh.changed();
        let i = proj.scenes.len() - 1;
        self.select_scene(i);
        self.step = None;
        i
    }
    pub fn new_dialog(&mut self, proj: &mut Project, sh: &mut Shared) -> usize {
        let name = Project::unique_name(proj.dialogs.iter().map(|s| s.name.clone()), "Dialog");
        proj.dialogs.push(DialogTree { name, ..Default::default() });
        sh.changed();
        let i = proj.dialogs.len() - 1;
        self.select_dialog(i);
        i
    }

    pub fn show(&mut self, ctx: &egui::Context, proj: &mut Project, sh: &mut Shared) {
        egui::SidePanel::left("story_left").resizable(true).default_width(270.0).width_range(230.0..=420.0).show(ctx, |ui| {
            ui.horizontal(|ui| {
                for (s, label, tipx) in [
                    (Sub::Scenes, "🎬 Scenes", "Cutscenes: the camera moves, people walk and talk"),
                    (Sub::Dialogs, "🔀 Dialogs", "Conversations where the player picks an answer"),
                    (Sub::Events, "⚡ Events", "Signals: when one fires, things appear, disappear or react"),
                ] {
                    if ui.selectable_label(self.sub == s, RichText::new(label).size(15.0)).on_hover_text(tipx).clicked() {
                        self.sub = s;
                    }
                }
            });
            ui.separator();
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match self.sub {
                Sub::Scenes => self.scene_list(ui, proj, sh),
                Sub::Dialogs => self.dialog_list(ui, proj, sh),
                Sub::Events => self.event_list(ui, proj, sh),
            });
        });
        match self.sub {
            Sub::Scenes => self.scenes_main(ctx, proj, sh),
            Sub::Dialogs => self.dialogs_main(ctx, proj, sh),
            Sub::Events => self.events_main(ctx, proj, sh),
        }
    }

    // =======================================================================
    // Scenes
    // =======================================================================

    fn scene_list(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        section(ui, "Scenes");
        if proj.scenes.is_empty() {
            hint(ui, "No scenes yet. A scene is a little movie: the camera moves, people walk and talk. Great for an opening!");
        }
        let intro = proj.settings.intro_scene.clone();
        for i in 0..proj.scenes.len() {
            let mut label = format!("🎬 {}", proj.scenes[i].name);
            if proj.scenes[i].name == intro {
                label.push_str("  (intro)");
            }
            if ui.selectable_label(self.scene == i, label).clicked() {
                self.select_scene(i);
            }
        }
        ui.horizontal(|ui| {
            if ui.button("+ New scene").clicked() {
                self.new_scene(proj, sh);
            }
            if self.scene < proj.scenes.len() {
                if ui.button("📑 Copy").clicked() {
                    let mut s = proj.scenes[self.scene].clone();
                    s.name = Project::unique_name(proj.scenes.iter().map(|s| s.name.clone()), &s.name);
                    proj.scenes.push(s);
                    self.select_scene(proj.scenes.len() - 1);
                    sh.changed();
                }
                if ui.button("🗑").on_hover_text("Delete this scene").clicked() {
                    let name = proj.scenes[self.scene].name.clone();
                    proj.scenes.remove(self.scene);
                    if proj.settings.intro_scene == name {
                        proj.settings.intro_scene.clear();
                    }
                    self.scene = self.scene.saturating_sub(1);
                    self.step = None;
                    sh.changed();
                }
            }
        });
        if self.scene >= proj.scenes.len() {
            return;
        }
        ui.separator();
        section(ui, "This scene");
        let si = self.scene;
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label("Name:");
            let old = proj.scenes[si].name.clone();
            let mut name = old.clone();
            if ui.add(egui::TextEdit::singleline(&mut name).desired_width(150.0)).changed() && !name.trim().is_empty() {
                proj.scenes[si].name = name.clone();
                proj.rename_scene(&old, &name);
                changed = true;
            }
        });
        ui.horizontal(|ui| {
            ui.label("Plays on:");
            let mut m = proj.scenes[si].map.clone();
            if map_picker(ui, ("scmap", si), &mut m, proj) {
                proj.scenes[si].map = m;
                self.centered_for = None;
                changed = true;
            }
        });
        if ui.button("+ Make a big map for this scene").on_hover_text("A tall map the camera can slide down, made just for this scene").clicked() {
            self.make_stage(proj, sh, &ui.ctx().clone());
        }
        let s = &mut proj.scenes[si];
        changed |= ui.checkbox(&mut s.hide_player, "Hide the player").changed();
        changed |= ui.checkbox(&mut s.bars, "Movie bars (black bars top and bottom)").changed();
        changed |= ui.checkbox(&mut s.place_player, "Put the player somewhere first").on_hover_text("Then drag \"Player\" on the stage while Start is selected").changed();
        ui.label("When it ends:");
        changed |= ui.radio_value(&mut s.after, SceneAfter::Return, "Go back to where the player was").changed();
        changed |= ui.radio_value(&mut s.after, SceneAfter::Stay, "Stay on this map").changed();
        ui.add_space(4.0);
        let name = s.name.clone();
        let is_intro = proj.settings.intro_scene == name;
        let mut intro = is_intro;
        if ui.checkbox(&mut intro, "Play this when a new game starts").changed() {
            proj.settings.intro_scene = if intro { name.clone() } else { String::new() };
            changed = true;
        }
        ui.add_space(4.0);
        let b = egui::Button::new(RichText::new("▶ Test this scene").strong().color(Color32::BLACK)).fill(Color32::from_rgb(110, 200, 120));
        if ui.add(b).clicked() {
            sh.test_script = Some(format!("playScene({})", code_text(&name)));
        }
        if sh.advanced {
            ui.checkbox(&mut self.show_code, "Show as code");
            if self.show_code {
                let mut code = proj.scenes[si].code();
                ui.add(egui::TextEdit::multiline(&mut code).code_editor().desired_width(f32::INFINITY).interactive(false));
            }
        }
        if changed {
            sh.changed();
        }
    }

    /// Make a tall map for the selected scene with a camera slide from top to bottom.
    fn make_stage(&mut self, proj: &mut Project, sh: &mut Shared, ctx: &egui::Context) {
        let si = self.scene;
        let base = format!("{} Stage", proj.scenes[si].name);
        let name = Project::unique_name(proj.maps.iter().map(|m| m.name.clone()), &base);
        let (vw, vh) = (proj.settings.screen_w.max(6), proj.settings.screen_h.max(5));
        let m = Map::new(&name, vw, vh * 4, 0);
        let (w, h) = (m.w as f32, m.h as f32);
        proj.maps.push(m);
        let s = &mut proj.scenes[si];
        s.map = name.clone();
        s.cam_x = w / 2.0;
        s.cam_y = vh as f32 / 2.0;
        s.hide_player = true;
        s.steps.push(Step { kind: StepKind::Camera, x: w / 2.0, y: h - vh as f32 / 2.0, secs: 6.0, wait: true, ..Default::default() });
        self.centered_for = None;
        self.step = Some(s.steps.len() - 1);
        sh.tex.dirty = true;
        sh.changed();
        sh.set_status(format!("Made the map \"{name}\" ({}x{}). The camera slides from the top to the bottom. Paint it in the Map tab!", w as i32, h as i32), ctx);
    }

    fn scenes_main(&mut self, ctx: &egui::Context, proj: &mut Project, sh: &mut Shared) {
        if self.scene >= proj.scenes.len() {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add_space(40.0);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("🎬 Scenes").size(26.0).color(ACCENT));
                    ui.add_space(8.0);
                    ui.label("A scene is a little movie for your game: an opening, a boss appearing, a door opening far away...");
                    ui.label("You put a camera frame and characters on a map, then drag them to where they should go.");
                    ui.add_space(12.0);
                    if ui.add(egui::Button::new(RichText::new("+ Make my first scene").size(18.0))).clicked() {
                        self.new_scene(proj, sh);
                    }
                });
            });
            return;
        }
        egui::SidePanel::right("story_steps").resizable(true).default_width(330.0).width_range(280.0..=520.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                self.steps_panel(ui, proj, sh);
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            self.stage_toolbar(ui, proj, sh);
            self.stage(ui, proj, sh);
        });
    }

    fn stage_toolbar(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        ui.horizontal(|ui| {
            let s = &proj.scenes[self.scene];
            let mname = stage_index(proj, s).map(|i| proj.maps[i].name.clone()).unwrap_or_default();
            ui.label(RichText::new(format!("🎬 {}", s.name)).strong().size(17.0));
            ui.label(RichText::new(format!("on {mname}")).weak());
            ui.separator();
            if ui.button("➖").on_hover_text("Zoom out").clicked() {
                self.zoom = (self.zoom * 0.8).max(0.5);
            }
            ui.label(format!("{:.0}%", self.zoom * 100.0 / 2.0));
            if ui.button("➕").on_hover_text("Zoom in").clicked() {
                self.zoom = (self.zoom * 1.25).min(10.0);
            }
            if ui.button("⛶").on_hover_text("Fit the map").clicked() {
                self.centered_for = None;
            }
            ui.toggle_value(&mut self.show_grid, "# Grid");
            if let Some(mi) = proj.map_index(&mname) {
                if ui.button("🗺 Paint this map").clicked() {
                    sh.goto = Some(Goto::Map(mi));
                }
            }
        });
        let help = match self.step.and_then(|i| proj.scenes[self.scene].steps.get(i)) {
            None => "Start: where everyone begins. Drag the yellow camera frame and the characters to set it up.",
            Some(st) => match st.kind {
                StepKind::Camera => "Drag the yellow frame to where the camera should slide to.",
                StepKind::Walk | StepKind::Place => "Drag the character (or click a tile) to choose where they go.",
                _ if st.kind.uses_who() => "Click a character to choose who this step is about. Drag someone to add a Walk step.",
                _ => "Drag someone to add a Walk step after this one. Drag the camera frame to add a camera move.",
            },
        };
        ui.label(RichText::new(help).color(Color32::GRAY));
    }

    fn stage(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        let rect = ui.available_rect_before_wrap();
        let resp = ui.allocate_rect(rect, Sense::click_and_drag());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, Color32::from_rgb(22, 23, 29));
        let si = self.scene;
        let Some(mi) = stage_index(proj, &proj.scenes[si]) else {
            painter.text(rect.center(), egui::Align2::CENTER_CENTER, "Make a map first (Map tab).", egui::FontId::proportional(18.0), Color32::GRAY);
            return;
        };
        if self.step.map(|i| i >= proj.scenes[si].steps.len()).unwrap_or(false) {
            self.step = None;
        }
        let (mw, mh) = (proj.maps[mi].w, proj.maps[mi].h);
        let key = (si, proj.maps[mi].name.clone());
        if self.centered_for.as_ref() != Some(&key) {
            let fit = ((rect.width() - 40.0) / (mw * TS) as f32).min((rect.height() - 40.0) / (mh * TS) as f32);
            let ppp = ui.ctx().pixels_per_point();
            self.zoom = ((fit * ppp).floor().max(1.0) / ppp).clamp(0.5, 6.0);
            let size = vec2((mw * TS) as f32, (mh * TS) as f32) * self.zoom;
            self.pan = (rect.size() - size) / 2.0;
            self.centered_for = Some(key);
        }
        // zoom & pan
        let pointer = ui.input(|i| i.pointer.interact_pos());
        if resp.hovered() {
            let w = wheel(ui);
            self.pan += w.pan;
            if w.zoom != 1.0 {
                let old = self.zoom;
                self.zoom = (self.zoom * w.zoom).clamp(0.5, 10.0);
                if let Some(p) = pointer {
                    let local = p - rect.min - self.pan;
                    self.pan = p - rect.min - local * (self.zoom / old);
                }
            }
        }
        let space = ui.input(|i| i.key_down(Key::Space)) && !ui.ctx().wants_keyboard_input();
        let panning = resp.dragged_by(PointerButton::Middle) || resp.dragged_by(PointerButton::Secondary) || (space && resp.dragged_by(PointerButton::Primary));
        if panning {
            self.pan += resp.drag_delta();
        }
        let cs = TS as f32 * self.zoom;
        let origin = rect.min + self.pan;
        let to_cell = |p: Pos2| (((p.x - origin.x) / cs).floor() as i32, ((p.y - origin.y) / cs).floor() as i32);
        let cell_rect = |x: i32, y: i32| Rect::from_min_size(origin + vec2(x as f32 * cs, y as f32 * cs), vec2(cs, cs));
        let (vw_t, vh_t) = (proj.settings.screen_w as f32, proj.settings.screen_h as f32);
        let cam_rect = |c: (f32, f32)| Rect::from_center_size(origin + vec2(c.0 * cs, c.1 * cs), vec2(vw_t * cs, vh_t * cs));

        let state = stage_state(&proj.scenes[si], &proj.maps[mi], self.step);
        let before = match self.step {
            Some(0) | None => stage_state(&proj.scenes[si], &proj.maps[mi], None),
            Some(i) => stage_state(&proj.scenes[si], &proj.maps[mi], Some(i - 1)),
        };
        let cam_now = clamp_center(proj, &proj.maps[mi], state.cam.0, state.cam.1);

        // Who is under the pointer?
        let actor_at = |c: (i32, i32)| -> Option<String> {
            let mut best: Option<(bool, String)> = None;
            for (n, a) in &state.actors {
                if (a.0, a.1) == c {
                    let better = match &best {
                        None => true,
                        Some((vis, _)) => a.2 && !vis,
                    };
                    if better {
                        best = Some((a.2, n.clone()));
                    }
                }
            }
            best.map(|b| b.1)
        };

        // ---- dragging ----
        if !panning && !space {
            if resp.drag_started_by(PointerButton::Primary) {
                if let Some(p) = ui.input(|i| i.pointer.press_origin()) {
                    let c = to_cell(p);
                    if let Some(name) = actor_at(c) {
                        self.drag = Some(Drag::Actor { name });
                        self.drag_cell = Some(c);
                    } else if cam_rect(cam_now).contains(p) {
                        self.drag = Some(Drag::Camera { grab: p - cam_rect(cam_now).center() });
                        self.drag_cam = Some(cam_now);
                    }
                }
            }
            if resp.dragged_by(PointerButton::Primary) {
                if let Some(p) = pointer {
                    match &self.drag {
                        Some(Drag::Actor { .. }) => {
                            let (x, y) = to_cell(p);
                            self.drag_cell = Some((x.clamp(0, mw as i32 - 1), y.clamp(0, mh as i32 - 1)));
                        }
                        Some(Drag::Camera { grab }) => {
                            let c = p - *grab - origin;
                            let (cx, cy) = ((c.x / cs * 2.0).round() / 2.0, (c.y / cs * 2.0).round() / 2.0);
                            self.drag_cam = Some(clamp_center(proj, &proj.maps[mi], cx, cy));
                        }
                        None => {}
                    }
                }
            }
            if resp.drag_stopped() {
                match self.drag.take() {
                    Some(Drag::Actor { name }) => {
                        if let Some((x, y)) = self.drag_cell.take() {
                            self.commit_actor(proj, sh, &ui.ctx().clone(), mi, &name, x, y);
                        }
                    }
                    Some(Drag::Camera { .. }) => {
                        if let Some((x, y)) = self.drag_cam.take() {
                            self.commit_cam(proj, sh, x, y);
                        }
                    }
                    None => {}
                }
            }
            if resp.clicked() {
                if let Some(p) = pointer {
                    let c = to_cell(p);
                    let inside = c.0 >= 0 && c.1 >= 0 && (c.0 as usize) < mw && (c.1 as usize) < mh;
                    if let Some(i) = self.step {
                        let st = &mut proj.scenes[si].steps[i];
                        if let Some(name) = actor_at(c).filter(|_| st.kind.uses_who() && !matches!(st.kind, StepKind::Walk | StepKind::Place)) {
                            st.who = name;
                            sh.changed();
                        } else if matches!(st.kind, StepKind::Walk | StepKind::Place) && inside {
                            if let Some(name) = actor_at(c).filter(|n| who_key(&st.who) != *n) {
                                st.who = name;
                            } else {
                                st.x = c.0 as f32;
                                st.y = c.1 as f32;
                            }
                            sh.changed();
                        }
                    }
                }
            }
        }

        // ---- drawing ----
        let map = &proj.maps[mi];
        draw_map_tiles(&painter, sh, map, origin, cs, rect, true);
        if self.show_grid && cs >= 8.0 {
            let col = Color32::from_white_alpha(28);
            for x in 0..=mw {
                let px = origin.x + x as f32 * cs;
                painter.line_segment([pos2(px, origin.y), pos2(px, origin.y + mh as f32 * cs)], Stroke::new(1.0, col));
            }
            for y in 0..=mh {
                let py = origin.y + y as f32 * cs;
                painter.line_segment([pos2(origin.x, py), pos2(origin.x + mw as f32 * cs, py)], Stroke::new(1.0, col));
            }
        }
        // Characters
        let mut names: Vec<&String> = state.actors.keys().collect();
        names.sort_by_key(|n| state.actors[*n].1);
        let dragging_actor = match &self.drag {
            Some(Drag::Actor { name }) => Some(name.clone()),
            _ => None,
        };
        for n in names {
            let a = state.actors[n];
            let sprite = if n == "player" { proj.settings.player_sprite.clone() } else { map.objects.iter().find(|o| &o.name == n).map(|o| o.sprite.clone()).unwrap_or_default() };
            let r = cell_rect(a.0, a.1);
            let alpha = if dragging_actor.as_deref() == Some(n.as_str()) { 90 } else if a.2 { 255 } else { 70 };
            draw_sprite_cell(&painter, sh, proj, &sprite, a.3, r, alpha);
            if n == "player" {
                painter.rect_stroke(r, 2.0, Stroke::new(1.5, Color32::from_rgb(90, 170, 255)));
            }
            if cs >= 14.0 && (n == "player" || !sprite.is_empty()) {
                let label = if n == "player" { "Player".to_string() } else if a.2 { n.clone() } else { format!("{n} (hidden)") };
                tag(&painter, r.center_top() - vec2(0.0, 7.0), &label, if n == "player" { Color32::from_rgb(150, 200, 255) } else { Color32::WHITE });
            }
        }
        // The selected step: show what moves
        if let Some(st) = self.step.and_then(|i| proj.scenes[si].steps.get(i)) {
            match st.kind {
                StepKind::Walk | StepKind::Place => {
                    let k = who_key(&st.who);
                    if let Some(a) = before.actors.get(&k) {
                        let from = cell_rect(a.0, a.1).center();
                        let to = cell_rect(st.x as i32, st.y as i32).center();
                        let col = if st.kind == StepKind::Walk { ACCENT } else { Color32::from_rgb(200, 140, 255) };
                        arrow(&painter, from, to, col, 3.0);
                        painter.rect_stroke(cell_rect(st.x as i32, st.y as i32), 3.0, Stroke::new(2.5, col));
                    }
                }
                StepKind::Camera => {
                    let prev = clamp_center(proj, map, before.cam.0, before.cam.1);
                    painter.rect_stroke(cam_rect(prev), 0.0, Stroke::new(1.5, Color32::from_white_alpha(110)));
                    arrow(&painter, cam_rect(prev).center(), cam_rect(cam_now).center(), ACCENT, 3.0);
                }
                _ => {}
            }
        }
        // Drag ghost
        if let (Some(name), Some((x, y))) = (&dragging_actor, self.drag_cell) {
            let face = state.actors.get(name).map(|a| a.3).unwrap_or(Dir::Down);
            let sprite = if name == "player" { proj.settings.player_sprite.clone() } else { map.objects.iter().find(|o| &o.name == name).map(|o| o.sprite.clone()).unwrap_or_default() };
            draw_sprite_cell(&painter, sh, proj, &sprite, face, cell_rect(x, y), 230);
            painter.rect_stroke(cell_rect(x, y), 3.0, Stroke::new(2.5, ACCENT));
            if let Some(a) = state.actors.get(name) {
                arrow(&painter, cell_rect(a.0, a.1).center(), cell_rect(x, y).center(), ACCENT, 2.0);
            }
        }
        // Camera frame
        let cam = self.drag_cam.filter(|_| matches!(self.drag, Some(Drag::Camera { .. }))).unwrap_or(cam_now);
        let cr = cam_rect(cam);
        painter.rect_stroke(cr, 0.0, Stroke::new(3.0, Color32::from_black_alpha(160)));
        painter.rect_stroke(cr, 0.0, Stroke::new(2.0, ACCENT));
        tag(&painter, cr.left_top() + vec2(44.0, 10.0), "🎥 Camera (drag me)", ACCENT);

        // Cursor feedback
        if let Some(p) = pointer.filter(|_| resp.hovered()) {
            if self.drag.is_some() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            } else if actor_at(to_cell(p)).is_some() || cr.contains(p) {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
            }
        }
    }

    fn commit_actor(&mut self, proj: &mut Project, sh: &mut Shared, ctx: &egui::Context, mi: usize, name: &str, x: i32, y: i32) {
        let si = self.scene;
        match self.step {
            Some(i) if matches!(proj.scenes[si].steps[i].kind, StepKind::Walk | StepKind::Place) && who_key(&proj.scenes[si].steps[i].who) == name => {
                let st = &mut proj.scenes[si].steps[i];
                st.x = x as f32;
                st.y = y as f32;
            }
            None => {
                if name == "player" {
                    let s = &mut proj.scenes[si];
                    s.place_player = true;
                    s.player_x = x;
                    s.player_y = y;
                } else if let Some(o) = proj.maps[mi].objects.iter_mut().find(|o| o.name == name) {
                    o.x = x;
                    o.y = y;
                    sh.set_status(format!("Moved {name} on the map."), ctx);
                }
            }
            _ => {
                let at = self.step.map(|i| i + 1).unwrap_or(0);
                let st = Step { kind: StepKind::Walk, who: name.to_string(), x: x as f32, y: y as f32, wait: true, ..Default::default() };
                proj.scenes[si].steps.insert(at, st);
                self.step = Some(at);
            }
        }
        sh.changed();
    }

    fn commit_cam(&mut self, proj: &mut Project, sh: &mut Shared, x: f32, y: f32) {
        let si = self.scene;
        match self.step {
            Some(i) if proj.scenes[si].steps[i].kind == StepKind::Camera => {
                let st = &mut proj.scenes[si].steps[i];
                st.x = x;
                st.y = y;
            }
            None => {
                proj.scenes[si].cam_x = x;
                proj.scenes[si].cam_y = y;
            }
            Some(i) => {
                let st = Step { kind: StepKind::Camera, x, y, secs: 1.5, wait: true, ..Default::default() };
                proj.scenes[si].steps.insert(i + 1, st);
                self.step = Some(i + 1);
            }
        }
        sh.changed();
    }

    fn steps_panel(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        let si = self.scene;
        section(ui, "Steps");
        hint(ui, "They play from top to bottom. Click one to see it on the stage.");
        if ui.selectable_label(self.step.is_none(), "🏁 Start (where everyone begins)").clicked() {
            self.step = None;
        }
        let n = proj.scenes[si].steps.len();
        let mut action: Option<(usize, i32)> = None; // (index, -1 up / 1 down / 0 delete / 2 copy)
        for i in 0..n {
            let selected = self.step == Some(i);
            ui.horizontal(|ui| {
                let text = format!("{}. {}", i + 1, proj.scenes[si].steps[i].summary());
                let r = ui.add(egui::SelectableLabel::new(selected, RichText::new(text).size(14.0)));
                if r.clicked() {
                    self.step = Some(i);
                }
                if selected {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("🗑").on_hover_text("Delete").clicked() {
                            action = Some((i, 0));
                        }
                        if ui.small_button("📑").on_hover_text("Copy").clicked() {
                            action = Some((i, 2));
                        }
                        if i + 1 < n && ui.small_button("⬇").clicked() {
                            action = Some((i, 1));
                        }
                        if i > 0 && ui.small_button("⬆").clicked() {
                            action = Some((i, -1));
                        }
                    });
                }
            });
        }
        if let Some((i, a)) = action {
            let steps = &mut proj.scenes[si].steps;
            match a {
                -1 => {
                    steps.swap(i, i - 1);
                    self.step = Some(i - 1);
                }
                1 => {
                    steps.swap(i, i + 1);
                    self.step = Some(i + 1);
                }
                2 => {
                    let c = steps[i].clone();
                    steps.insert(i + 1, c);
                    self.step = Some(i + 1);
                }
                _ => {
                    steps.remove(i);
                    self.step = if steps.is_empty() { None } else { Some(i.min(steps.len() - 1)) };
                }
            }
            sh.changed();
        }
        ui.add_space(4.0);
        ui.menu_button(RichText::new("+ Add a step").strong(), |ui| {
            ui.set_min_width(220.0);
            for k in StepKind::ALL {
                if ui.button(format!("{} {}", k.icon(), k.name())).on_hover_text(k.help()).clicked() {
                    self.add_step(proj, k);
                    sh.changed();
                    ui.close_menu();
                }
            }
        });
        ui.separator();
        match self.step {
            None => {
                section(ui, "🏁 Start");
                hint(ui, "Drag the yellow camera frame to where the camera starts. Drag characters to move them on the map.");
                let s = &mut proj.scenes[si];
                ui.horizontal(|ui| {
                    ui.label("Camera starts at");
                    let mut ch = ui.add(egui::DragValue::new(&mut s.cam_x).speed(0.1).range(0.0..=512.0)).changed();
                    ch |= ui.add(egui::DragValue::new(&mut s.cam_y).speed(0.1).range(0.0..=512.0)).changed();
                    if ch {
                        sh.changed();
                    }
                });
                if s.place_player {
                    ui.horizontal(|ui| {
                        ui.label("Player faces");
                        for d in Dir::ALL {
                            if ui.selectable_label(s.player_face == d, d.arrow()).clicked() {
                                s.player_face = d;
                                sh.changed();
                            }
                        }
                    });
                }
            }
            Some(i) if i < n => self.step_editor(ui, proj, sh, i),
            _ => {}
        }
    }

    fn add_step(&mut self, proj: &mut Project, k: StepKind) {
        let si = self.scene;
        let at = self.step.map(|i| i + 1).unwrap_or(proj.scenes[si].steps.len());
        let mut st = Step::new(k);
        // Start from where things are now.
        if let Some(mi) = stage_index(proj, &proj.scenes[si]) {
            let state = stage_state(&proj.scenes[si], &proj.maps[mi], self.step);
            match k {
                StepKind::Camera => {
                    st.x = state.cam.0;
                    st.y = state.cam.1;
                }
                StepKind::Walk | StepKind::Place => {
                    let who = proj.maps[mi].objects.iter().find(|o| o.sprite.len() > 0).map(|o| o.name.clone()).unwrap_or_else(|| "player".into());
                    st.who = who.clone();
                    if let Some(a) = state.actors.get(&who) {
                        st.x = (a.0 + 2) as f32;
                        st.y = a.1 as f32;
                    }
                }
                _ if k.uses_who() && st.who.is_empty() => st.who = "player".into(),
                _ => {}
            }
        }
        proj.scenes[si].steps.insert(at, st);
        self.step = Some(at);
    }

    fn step_editor(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared, i: usize) {
        let si = self.scene;
        let mi = stage_index(proj, &proj.scenes[si]);
        let mut st = proj.scenes[si].steps[i].clone();
        let before = st.clone();
        section(ui, &format!("{} {}", st.kind.icon(), st.kind.name()));
        egui::ComboBox::from_id_salt(("stepkind", si, i)).selected_text(format!("{} {}", st.kind.icon(), st.kind.name())).height(420.0).show_ui(ui, |ui| {
            for k in StepKind::ALL {
                ui.selectable_value(&mut st.kind, k, format!("{} {}", k.icon(), k.name()));
            }
        });
        hint(ui, st.kind.help());
        let map = mi.map(|m| &proj.maps[m]);
        if st.kind.uses_who() && st.kind != StepKind::Say {
            ui.horizontal(|ui| {
                ui.label("Who:");
                who_picker(ui, ("stepwho", si, i), &mut st.who, map, false);
            });
        }
        match st.kind {
            StepKind::Camera => {
                ui.horizontal(|ui| {
                    ui.label("Center");
                    ui.add(egui::DragValue::new(&mut st.x).speed(0.1));
                    ui.add(egui::DragValue::new(&mut st.y).speed(0.1));
                });
            }
            StepKind::Walk | StepKind::Place => {
                ui.horizontal(|ui| {
                    ui.label("To tile");
                    ui.add(egui::DragValue::new(&mut st.x).speed(0.2));
                    ui.add(egui::DragValue::new(&mut st.y).speed(0.2));
                });
                if let Some(m) = map {
                    if !m.spots.is_empty() {
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Go to a spot:");
                            for s in &m.spots {
                                if ui.small_button(format!("📍 {}", s.name)).clicked() {
                                    st.x = s.x as f32;
                                    st.y = s.y as f32;
                                }
                            }
                        });
                    }
                }
            }
            StepKind::Face => {
                ui.horizontal(|ui| {
                    ui.label("Look");
                    for d in Dir::ALL {
                        if ui.selectable_label(Dir::parse(&st.name) == Some(d), d.arrow()).on_hover_text(d.name()).clicked() {
                            st.name = d.name().into();
                        }
                    }
                });
            }
            StepKind::Say => {
                ui.horizontal(|ui| {
                    ui.label("Name shown:");
                    who_picker(ui, ("saywho", si, i), &mut st.who, map, true);
                });
                ui.add(egui::TextEdit::multiline(&mut st.text).desired_rows(3).desired_width(f32::INFINITY).hint_text("Each line is one message box"));
            }
            StepKind::Dialog => {
                dialog_picker(ui, ("stepdlg", si, i), &mut st.name, proj, sh);
            }
            StepKind::Emote => {
                ui.horizontal(|ui| {
                    for k in ["!", "?", "heart", "...", "angry", "note"] {
                        if ui.selectable_label(st.name == k, k).clicked() {
                            st.name = k.into();
                        }
                    }
                });
            }
            StepKind::Title => {
                ui.add(egui::TextEdit::singleline(&mut st.text).desired_width(f32::INFINITY));
            }
            StepKind::Music => {
                song_picker(ui, ("stepsong", si, i), &mut st.name, proj);
            }
            StepKind::Sound => {
                sound_picker(ui, ("stepsnd", si, i), &mut st.name, sh);
            }
            StepKind::Fire => {
                event_field(ui, ("stepev", si, i), &mut st.name, proj);
            }
            StepKind::Sprite => {
                sprite_picker(ui, ("stepspr", si, i), &mut st.name, proj, &sh.tex, false);
            }
            StepKind::Code => {
                ui.add(egui::TextEdit::multiline(&mut st.text).code_editor().desired_rows(5).desired_width(f32::INFINITY));
            }
            _ => {}
        }
        if st.kind.uses_secs() {
            ui.horizontal(|ui| {
                ui.label(if st.kind == StepKind::Camera { "Takes" } else { "Time" });
                ui.add(egui::DragValue::new(&mut st.secs).speed(0.05).range(0.0..=60.0).suffix(" s"));
            });
        }
        if st.kind.can_overlap() {
            ui.checkbox(&mut st.wait, "Wait for it to finish").on_hover_text("Untick it to start the next step at the same time (for example: the camera slides while someone walks).");
        }
        if st != before {
            proj.scenes[si].steps[i] = st;
            sh.changed();
        }
    }

    // =======================================================================
    // Dialogs
    // =======================================================================

    fn dialog_list(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        section(ui, "Dialogs");
        if proj.dialogs.is_empty() {
            hint(ui, "No dialogs yet. A dialog is a conversation where the player picks answers, like in Pokémon.");
        }
        for i in 0..proj.dialogs.len() {
            if ui.selectable_label(self.dialog == i, format!("🔀 {}", proj.dialogs[i].name)).clicked() {
                self.select_dialog(i);
            }
        }
        ui.horizontal(|ui| {
            if ui.button("+ New dialog").clicked() {
                self.new_dialog(proj, sh);
            }
            if self.dialog < proj.dialogs.len() {
                if ui.button("📑 Copy").clicked() {
                    let mut d = proj.dialogs[self.dialog].clone();
                    d.name = Project::unique_name(proj.dialogs.iter().map(|s| s.name.clone()), &d.name);
                    proj.dialogs.push(d);
                    self.select_dialog(proj.dialogs.len() - 1);
                    sh.changed();
                }
                if ui.button("🗑").on_hover_text("Delete this dialog").clicked() {
                    proj.dialogs.remove(self.dialog);
                    self.dialog = self.dialog.saturating_sub(1);
                    sh.changed();
                }
            }
        });
        if self.dialog >= proj.dialogs.len() {
            return;
        }
        ui.separator();
        let di = self.dialog;
        ui.horizontal(|ui| {
            ui.label("Name:");
            let old = proj.dialogs[di].name.clone();
            let mut name = old.clone();
            if ui.add(egui::TextEdit::singleline(&mut name).desired_width(150.0)).changed() && !name.trim().is_empty() {
                proj.dialogs[di].name = name.clone();
                proj.rename_dialog(&old, &name);
                sh.changed();
            }
        });
        section(ui, "Who uses it");
        let name = proj.dialogs[di].name.clone();
        let mut any = false;
        for (mi, m) in proj.maps.iter().enumerate() {
            for o in &m.objects {
                if o.behavior == "chat" && o.param("dialog") == name {
                    any = true;
                    if ui.link(format!("👤 {} ({})", o.name, m.name)).clicked() {
                        sh.goto = Some(Goto::SelectObject(mi, o.id));
                    }
                }
            }
        }
        if !any {
            hint(ui, "Nobody yet. In the Map tab, choose a person and set \"What does it do?\" to \"Dialog with choices\". Scripts can use talk(\"name\").");
        }
    }

    fn dialogs_main(&mut self, ctx: &egui::Context, proj: &mut Project, sh: &mut Shared) {
        if self.dialog >= proj.dialogs.len() {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add_space(40.0);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("🔀 Dialogs").size(26.0).color(ACCENT));
                    ui.add_space(8.0);
                    ui.label("A dialog is a conversation with choices. Each choice can give items, fire events, play a scene or run your code.");
                    ui.add_space(12.0);
                    if ui.add(egui::Button::new(RichText::new("+ Make my first dialog").size(18.0))).clicked() {
                        self.new_dialog(proj, sh);
                    }
                });
            });
            return;
        }
        let di = self.dialog;
        egui::SidePanel::right("dlg_preview").resizable(true).default_width(380.0).width_range(300.0..=640.0).show(ctx, |ui| {
            section(ui, "Preview");
            let node = self.preview_node.and_then(|id| proj.dialogs[di].node(id).cloned()).or_else(|| proj.dialogs[di].nodes.first().cloned());
            if let Some(n) = node {
                self.draw_preview(ui, proj, &n);
            }
            let name = proj.dialogs[di].name.clone();
            let b = egui::Button::new(RichText::new("▶ Test this dialog").strong().color(Color32::BLACK)).fill(Color32::from_rgb(110, 200, 120));
            if ui.add(b).clicked() {
                sh.test_script = Some(format!("talk({})", code_text(&name)));
            }
            ui.add_space(8.0);
            hint(ui, "• Each line of text is one message box.");
            hint(ui, "• With choices, the last line is the question and a box of answers pops up (arrows or mouse to pick).");
            hint(ui, "• \"Go to\" jumps to another part of the conversation, so you can make it branch.");
            hint(ui, "• Run a function: write it in the Game script, like  openGate() { ... }");
            if sh.advanced {
                ui.checkbox(&mut self.show_code, "Show as code");
                if self.show_code {
                    let mut code = proj.dialogs[di].code();
                    egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                        ui.add(egui::TextEdit::multiline(&mut code).code_editor().desired_width(f32::INFINITY).interactive(false));
                    });
                }
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                self.dialog_nodes(ui, proj, sh);
            });
        });
    }

    fn draw_preview(&mut self, ui: &mut egui::Ui, proj: &Project, n: &DNode) {
        let s = &proj.settings;
        let (vw, vh) = ((s.screen_w * TS) as i32, (s.screen_h * TS) as i32);
        let mut fb = crate::gfx::Frame::new(vw as usize, vh as usize);
        backdrop(&mut fb, proj);
        let mut lines = n.lines();
        let (text, choices) = if n.choices.is_empty() {
            (lines.first().cloned().unwrap_or_default(), vec![])
        } else {
            (lines.pop().unwrap_or_default(), n.choices.iter().map(|c| c.text.clone()).collect::<Vec<_>>())
        };
        let name = if n.speaker.trim().is_empty() { "Villager".to_string() } else { n.speaker.clone() };
        crate::game::draw_dialog_preview(&mut fb, s, vw, vh, &name, &text, &choices);
        fb.to_rgba(&mut self.preview_rgba);
        let img = ColorImage::from_rgba_unmultiplied([vw as usize, vh as usize], &self.preview_rgba);
        match &mut self.preview {
            Some(t) => t.set(img, TextureOptions::NEAREST),
            None => self.preview = Some(ui.ctx().load_texture("dlg_preview", img, TextureOptions::NEAREST)),
        }
        if let Some(t) = &self.preview {
            let avail = ui.available_width();
            let scale = ((avail / vw as f32).floor()).clamp(1.0, 4.0);
            ui.image((t.id(), vec2(vw as f32 * scale, vh as f32 * scale)));
        }
        hint(ui, &format!("Showing: {}", n.label));
    }

    fn dialog_nodes(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        let di = self.dialog;
        let targets: Vec<(u32, String)> = proj.dialogs[di].nodes.iter().map(|n| (n.id, n.label.clone())).collect();
        let mut new_node_for: Option<(usize, Option<usize>)> = None;
        let mut delete_node: Option<usize> = None;
        let mut changed = false;
        let n_nodes = proj.dialogs[di].nodes.len();
        for ni in 0..n_nodes {
            let mut node = proj.dialogs[di].nodes[ni].clone();
            let before = node.clone();
            let frame = egui::Frame::group(ui.style()).fill(Color32::from_rgb(32, 33, 42)).inner_margin(8.0);
            frame.show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    if ni == 0 {
                        ui.label(RichText::new("🏁 Start").strong().color(ACCENT));
                    } else {
                        ui.label(RichText::new("💬").strong());
                    }
                    ui.add(egui::TextEdit::singleline(&mut node.label).desired_width(150.0).hint_text("part name"));
                    ui.label("Name shown:");
                    ui.add(egui::TextEdit::singleline(&mut node.speaker).desired_width(110.0).hint_text("(who you talk to)"));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ni > 0 && ui.small_button("🗑").on_hover_text("Delete this part").clicked() {
                            delete_node = Some(ni);
                        }
                        if ui.small_button("👁").on_hover_text("Preview this part").clicked() {
                            self.preview_node = Some(node.id);
                        }
                    });
                });
                let r = ui.add(egui::TextEdit::multiline(&mut node.text).desired_rows(2).desired_width(f32::INFINITY).hint_text("What they say. Each line is one message box."));
                if r.has_focus() {
                    self.preview_node = Some(node.id);
                }
                if node.choices.is_empty() {
                    ui.horizontal(|ui| {
                        if ui.button("+ Add choices").on_hover_text("The last line becomes a question with answers").clicked() {
                            node.choices.push(DChoice { text: "Yes".into(), ..Default::default() });
                            node.choices.push(DChoice { text: "No".into(), ..Default::default() });
                            self.preview_node = Some(node.id);
                        }
                    });
                    ui.label(RichText::new("Then:").strong());
                    ui.indent(("then", di, ni), |ui| {
                        changed |= acts_editor(ui, (di, ni, 9999usize), &mut node.acts, proj, sh);
                        ui.horizontal(|ui| {
                            ui.label("Then go to:");
                            if goto_combo(ui, ("next", di, ni), &mut node.next, &targets) {
                                new_node_for = Some((ni, None));
                            }
                        });
                    });
                } else {
                    hint(ui, "The last line is the question. The player picks one answer:");
                    let mut remove = None;
                    let nc = node.choices.len();
                    for ci in 0..nc {
                        let c = &mut node.choices[ci];
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("▶").color(ACCENT));
                            if ui.add(egui::TextEdit::singleline(&mut c.text).desired_width(140.0).hint_text("answer")).has_focus() {
                                self.preview_node = Some(before.id);
                            }
                            ui.label("go to:");
                            if goto_combo(ui, ("cnext", di, ni, ci), &mut c.next, &targets) {
                                new_node_for = Some((ni, Some(ci)));
                            }
                            if ui.small_button("🗑").on_hover_text("Remove this answer").clicked() {
                                remove = Some(ci);
                            }
                        });
                        ui.indent(("cbody", di, ni, ci), |ui| {
                            let n_acts = c.acts.len();
                            egui::CollapsingHeader::new(format!("Then do ({n_acts})")).id_salt(("cacts", di, ni, ci)).default_open(n_acts > 0).show(ui, |ui| {
                                changed |= acts_editor(ui, (di, ni, ci), &mut c.acts, proj, sh);
                            });
                            let label = if c.show_if.is_always() { "Show always".to_string() } else { format!("Show {}", c.show_if.kind.label().to_lowercase()) };
                            egui::CollapsingHeader::new(label).id_salt(("cif", di, ni, ci)).show(ui, |ui| {
                                changed |= cond_editor(ui, (di, ni, ci), &mut c.show_if, proj, &sh.tex);
                            });
                        });
                    }
                    if let Some(ci) = remove {
                        node.choices.remove(ci);
                    }
                    if node.choices.len() < 6 && ui.button("+ Add an answer").clicked() {
                        node.choices.push(DChoice { text: "Maybe".into(), ..Default::default() });
                    }
                }
            });
            ui.add_space(4.0);
            if node != before {
                proj.dialogs[di].nodes[ni] = node;
                changed = true;
            }
        }
        if ui.button("+ Add a part").on_hover_text("Another piece of the conversation that choices can go to").clicked() {
            proj.dialogs[di].add_node("New part");
            changed = true;
        }
        if let Some((ni, ci)) = new_node_for {
            let label = match ci {
                Some(c) => proj.dialogs[di].nodes[ni].choices[c].text.clone(),
                None => format!("After {}", proj.dialogs[di].nodes[ni].label),
            };
            let id = proj.dialogs[di].add_node(&label);
            match ci {
                Some(c) => proj.dialogs[di].nodes[ni].choices[c].next = id,
                None => proj.dialogs[di].nodes[ni].next = id,
            }
            self.preview_node = Some(id);
            changed = true;
        }
        if let Some(ni) = delete_node {
            let id = proj.dialogs[di].nodes[ni].id;
            proj.dialogs[di].nodes.remove(ni);
            for n in &mut proj.dialogs[di].nodes {
                if n.next == id {
                    n.next = 0;
                }
                for c in &mut n.choices {
                    if c.next == id {
                        c.next = 0;
                    }
                }
            }
            changed = true;
        }
        if changed {
            sh.changed();
        }
    }

    // =======================================================================
    // Events
    // =======================================================================

    fn event_list(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        section(ui, "Events");
        hint(ui, "An event is a signal with a name, like \"bridge_built\". When it fires, things that wait for it appear, disappear or react. The game remembers it (it's saved).");
        let evs = all_events(proj);
        if evs.is_empty() {
            hint(ui, "No events yet.");
        }
        for e in &evs {
            if ui.selectable_label(self.event.as_deref() == Some(e.as_str()), format!("⚡ {e}")).clicked() {
                self.event = Some(e.clone());
                self.rename_to = e.clone();
            }
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.new_event).desired_width(140.0).hint_text("new_event_name"));
            let name = self.new_event.trim().to_string();
            if ui.add_enabled(!name.is_empty() && !evs.contains(&name), egui::Button::new("+ Add")).clicked() {
                proj.events.push(name.clone());
                self.event = Some(name.clone());
                self.rename_to = name;
                self.new_event.clear();
                sh.changed();
            }
        });
    }

    fn events_main(&mut self, ctx: &egui::Context, proj: &mut Project, sh: &mut Shared) {
        egui::CentralPanel::default().show(ctx, |ui| {
            let Some(ev) = self.event.clone() else {
                ui.add_space(30.0);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("⚡ Events").size(26.0).color(ACCENT));
                    ui.add_space(8.0);
                    ui.label("Events let one thing change another, without code.");
                });
                ui.add_space(16.0);
                section(ui, "How to use them");
                ui.label("The quick way: in the Map tab, click a monster, switch or thing and drag its ⚡ onto a door (or anything). Pick what should happen. Done!");
                ui.add_space(6.0);
                ui.label("1.  Something FIRES an event:");
                hint(ui, "      a beaten monster, a Switch, any object (its Events section in the Map tab), a dialog answer, a screen button, a scene step, or fire(\"name\") in code.");
                ui.label("2.  Other things WAIT for it:");
                hint(ui, "      a Shutter Door opens after an event. Any object can \"Appear only after\" or \"Disappear after\" one.");
                hint(ui, "      dialog answers and screen parts can show only if an event happened.");
                hint(ui, "      scripts can check happened(\"name\") or write onEvent(name) { ... }");
                ui.add_space(8.0);
                hint(ui, "Example: a Switch fires \"bridge_built\"; the bridge appears and the rock blocking the path disappears.");
                return;
            };
            ui.label(RichText::new(format!("⚡ {ev}")).size(22.0).strong().color(ACCENT));
            ui.add_space(6.0);
            let story = crate::links::event_story(proj, &ev);
            section(ui, "It happens when...");
            super::story_widgets::show_parts(ui, &story.causes, sh);
            if story.causes.is_empty() {
                super::story_widgets::problem(ui, "Nothing fires this event yet, so it never happens.");
                hint(ui, "Easiest way: in the Map tab, click a monster, switch, person or thing and drag its ⚡ onto what should change.");
            }
            ui.add_space(6.0);
            section(ui, "Then...");
            super::story_widgets::show_parts(ui, &story.results, sh);
            if story.results.is_empty() {
                hint(ui, "Nothing waits for it yet. In the Map tab, drag a ⚡ onto a door or thing, or use an object's Events section.");
            }
            let unused = story.causes.is_empty() && story.results.is_empty();
            ui.add_space(10.0);
            section(ui, "Rename");
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.rename_to).desired_width(180.0));
                let new = self.rename_to.trim().to_string();
                if ui.add_enabled(!new.is_empty() && new != ev, egui::Button::new("Rename everywhere")).clicked() {
                    rename_event(proj, &ev, &new);
                    self.event = Some(new);
                    sh.changed();
                }
            });
            hint(ui, "Changes objects, dialogs, scenes and screens. Code in scripts is not changed.");
            if proj.events.contains(&ev) && unused {
                ui.add_space(8.0);
                if ui.button("🗑 Delete this event").clicked() {
                    proj.events.retain(|e| e != &ev);
                    self.event = None;
                    sh.changed();
                }
            }
        });
    }
}

/// A dropdown: end the conversation, or go to another part. Returns true if
/// "+ New part" was chosen.
fn goto_combo(ui: &mut egui::Ui, id: impl std::hash::Hash, next: &mut u32, targets: &[(u32, String)]) -> bool {
    let mut new = false;
    let label = targets.iter().find(|t| t.0 == *next).map(|t| format!("💬 {}", t.1)).unwrap_or_else(|| "🏁 End".to_string());
    egui::ComboBox::from_id_salt(id).selected_text(label).height(320.0).show_ui(ui, |ui| {
        if ui.selectable_label(*next == 0 || !targets.iter().any(|t| t.0 == *next), "🏁 End the conversation").clicked() {
            *next = 0;
        }
        for (tid, l) in targets {
            if ui.selectable_label(*next == *tid, format!("💬 {l}")).clicked() {
                *next = *tid;
            }
        }
        if ui.selectable_label(false, "+ A new part...").clicked() {
            new = true;
        }
    });
    new
}

pub fn rename_event(proj: &mut Project, old: &str, new: &str) {
    let fix = |s: &mut String| {
        if s == old {
            *s = new.to_string();
        }
    };
    for e in proj.events.iter_mut() {
        fix(e);
    }
    for m in &mut proj.maps {
        for o in &mut m.objects {
            fix(&mut o.show_when);
            fix(&mut o.hide_when);
            fix(&mut o.fires);
            if let Some(v) = o.params.get_mut("event") {
                fix(v);
            }
        }
    }
    let fix_acts = |acts: &mut Vec<Act>| {
        for a in acts.iter_mut() {
            if matches!(a.kind, ActKind::Fire | ActKind::Unfire) && a.name == old {
                a.name = new.to_string();
            }
        }
    };
    let fix_cond = |c: &mut Cond| {
        if matches!(c.kind, CondKind::Event | CondKind::NotEvent) && c.name == old {
            c.name = new.to_string();
        }
    };
    for d in &mut proj.dialogs {
        for n in &mut d.nodes {
            fix_acts(&mut n.acts);
            for c in &mut n.choices {
                fix_acts(&mut c.acts);
                fix_cond(&mut c.show_if);
            }
        }
    }
    for s in &mut proj.scenes {
        for st in &mut s.steps {
            if st.kind == StepKind::Fire && st.name == old {
                st.name = new.to_string();
            }
        }
    }
    for sc in &mut proj.screens {
        for e in &mut sc.elems {
            fix_acts(&mut e.acts);
            fix_cond(&mut e.show_if);
        }
    }
}

/// Draw the start map around the start position into a frame (preview backgrounds).
pub fn backdrop(fb: &mut crate::gfx::Frame, proj: &Project) {
    fb.clear(0x303040ff);
    let Some(mi) = proj.map_index(&proj.settings.start_map).or(if proj.maps.is_empty() { None } else { Some(0) }) else { return };
    let m = &proj.maps[mi];
    let (vw, vh) = (fb.w as i32, fb.h as i32);
    let (mw, mh) = ((m.w * TS) as i32, (m.h * TS) as i32);
    let cx = proj.settings.start_x * 16 + 8 - vw / 2;
    let cy = proj.settings.start_y * 16 + 8 - vh / 2;
    let cx = if mw <= vw { (mw - vw) / 2 } else { cx.clamp(0, mw - vw) };
    let cy = if mh <= vh { (mh - vh) / 2 } else { cy.clamp(0, mh - vh) };
    fb.clear(m.bg);
    for layer in [&m.ground, &m.decor] {
        for ty in (cy.div_euclid(16)).max(0)..=((cy + vh) / 16).min(m.h as i32 - 1) {
            for tx in (cx.div_euclid(16)).max(0)..=((cx + vw) / 16).min(m.w as i32 - 1) {
                let v = layer[m.idx(tx, ty)];
                if v >= 0 {
                    if let Some(t) = proj.tiles.get(v as usize) {
                        fb.blit(t.img(), tx * 16 - cx, ty * 16 - cy, false);
                    }
                }
            }
        }
    }
    let mut objs: Vec<&Object> = m.objects.iter().filter(|o| !o.hidden && o.show_when.is_empty()).collect();
    objs.sort_by_key(|o| o.y);
    for o in objs {
        if let Some(si) = proj.sprite_index(&o.sprite) {
            let s = &proj.sprites[si];
            let f = if s.kind == SpriteKind::Character { o.facing.frame_base() } else { 0 };
            if let Some(img) = s.frames.get(f) {
                fb.blit(img, o.x * 16 - cx, o.y * 16 - cy, false);
            }
        }
    }
    if let Some(si) = proj.sprite_index(&proj.settings.player_sprite) {
        fb.blit(proj.sprites[si].thumb(), proj.settings.start_x * 16 - cx, proj.settings.start_y * 16 - cy, false);
    }
    for ty in (cy.div_euclid(16)).max(0)..=((cy + vh) / 16).min(m.h as i32 - 1) {
        for tx in (cx.div_euclid(16)).max(0)..=((cx + vw) / 16).min(m.w as i32 - 1) {
            let v = m.above[m.idx(tx, ty)];
            if v >= 0 {
                if let Some(t) = proj.tiles.get(v as usize) {
                    fb.blit(t.img(), tx * 16 - cx, ty * 16 - cy, false);
                }
            }
        }
    }
}

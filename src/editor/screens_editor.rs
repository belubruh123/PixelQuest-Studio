//! Screens tab: draw menus and HUDs by dragging parts on a game-sized canvas.
//! The canvas uses the game's own renderer, so it looks exactly like the game.

use super::story_widgets::*;
use super::*;
use crate::screens::*;
use crate::js::text as code_text;
use crate::game::Var;
use eframe::egui::{Key, Pos2, Sense, Stroke};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Grab {
    Move,
    /// Resize: which edges move (left, top, right, bottom).
    Size(bool, bool, bool, bool),
}

pub struct ScreensEditor {
    pub cur: usize,
    pub sel: Option<u32>,
    drag: Option<(Grab, Pos2, (i32, i32, i32, i32))>,
    tex: Option<TextureHandle>,
    rgba: Vec<u8>,
    snap: bool,
    backdrop: bool,
    example_hp: i32,
}

impl Default for ScreensEditor {
    fn default() -> Self {
        ScreensEditor { cur: 0, sel: None, drag: None, tex: None, rgba: vec![], snap: true, backdrop: true, example_hp: -1 }
    }
}

const PLACEHOLDERS: [(&str, &str); 6] = [
    ("{hp}", "Hearts the player has now"),
    ("{max_hp}", "Most hearts the player can have"),
    ("{item:Gold}", "How many of an item (change Gold to any item)"),
    ("{map}", "Name of the map"),
    ("{title}", "Name of the game"),
    ("{my_memory}", "A memory value set with set(\"my_memory\", ...)"),
];

impl ScreensEditor {
    pub fn select(&mut self, i: usize) {
        if self.cur != i {
            self.sel = None;
        }
        self.cur = i;
    }

    pub fn show(&mut self, ctx: &egui::Context, proj: &mut Project, sh: &mut Shared) {
        if self.cur >= proj.screens.len() {
            self.cur = proj.screens.len().saturating_sub(1);
            self.sel = None;
        }
        egui::SidePanel::left("screens_left").resizable(true).default_width(250.0).width_range(220.0..=400.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.left(ui, proj, sh));
        });
        if proj.screens.is_empty() {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add_space(40.0);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("🖼 Screens").size(26.0).color(ACCENT));
                    ui.add_space(8.0);
                    ui.label("Draw your own menus: a pause menu for Esc, a gold counter on the screen, a shop board...");
                    ui.label("Drag parts where you want them. Buttons can do things or run your code.");
                    ui.add_space(12.0);
                    if ui.add(egui::Button::new(RichText::new("+ Make a pause menu").size(18.0))).clicked() {
                        self.add_screen(proj, sh, default_pause(&proj.settings), true);
                    }
                    if ui.add(egui::Button::new(RichText::new("+ Make a gold counter (HUD)").size(18.0))).clicked() {
                        self.add_screen(proj, sh, default_hud(&proj.settings), true);
                    }
                });
            });
            return;
        }
        egui::SidePanel::right("screens_right").resizable(true).default_width(320.0).width_range(260.0..=520.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.inspector(ui, proj, sh));
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            self.toolbar(ui, proj, sh);
            self.canvas(ui, proj, sh);
        });
    }

    fn add_screen(&mut self, proj: &mut Project, sh: &mut Shared, mut sc: Screen, hook: bool) {
        sc.name = Project::unique_name(proj.screens.iter().map(|s| s.name.clone()), &sc.name);
        if hook {
            match sc.kind {
                ScreenKind::Menu if proj.settings.pause_screen.is_empty() => proj.settings.pause_screen = sc.name.clone(),
                ScreenKind::Hud if proj.settings.hud_screen.is_empty() => proj.settings.hud_screen = sc.name.clone(),
                _ => {}
            }
        }
        proj.screens.push(sc);
        self.cur = proj.screens.len() - 1;
        self.sel = None;
        sh.changed();
    }

    fn left(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        section(ui, "Screens");
        for i in 0..proj.screens.len() {
            let s = &proj.screens[i];
            let mut label = format!("{} {}", if s.kind == ScreenKind::Hud { "📊" } else { "🖼" }, s.name);
            if proj.settings.pause_screen == s.name {
                label.push_str("  (Esc menu)");
            }
            if proj.settings.hud_screen == s.name {
                label.push_str("  (HUD)");
            }
            if ui.selectable_label(self.cur == i, label).clicked() {
                self.select(i);
            }
        }
        ui.menu_button("+ New screen", |ui| {
            if ui.button("🖼 Empty menu").clicked() {
                let mut sc = Screen { name: "Menu".into(), ..Default::default() };
                let s = &proj.settings;
                let (vw, vh) = ((s.screen_w * TS) as i32, (s.screen_h * TS) as i32);
                sc.add(UiElem { x: vw / 2 - 60, y: vh / 2 - 40, w: 120, h: 80, ..UiElem::new(ElemKind::Panel, s) });
                sc.add(UiElem { text: "Close".into(), x: vw / 2 - 28, y: vh / 2 + 20, w: 56, h: 14, ..UiElem::new(ElemKind::Button, s) });
                self.add_screen(proj, sh, sc, false);
                ui.close_menu();
            }
            if ui.button("⏸ Pause menu (ready to use)").clicked() {
                self.add_screen(proj, sh, default_pause(&proj.settings), true);
                ui.close_menu();
            }
            if ui.button("📊 HUD: gold counter").clicked() {
                self.add_screen(proj, sh, default_hud(&proj.settings), true);
                ui.close_menu();
            }
            if ui.button("📊 Empty HUD").clicked() {
                self.add_screen(proj, sh, Screen { name: "HUD".into(), kind: ScreenKind::Hud, dim: false, ..Default::default() }, false);
                ui.close_menu();
            }
        });
        if self.cur >= proj.screens.len() {
            return;
        }
        let ci = self.cur;
        ui.horizontal(|ui| {
            if ui.button("📑 Copy").clicked() {
                let sc = proj.screens[ci].clone();
                self.add_screen(proj, sh, sc, false);
            }
            if ui.button("🗑 Delete").clicked() {
                let name = proj.screens[ci].name.clone();
                proj.screens.remove(ci);
                if proj.settings.pause_screen == name {
                    proj.settings.pause_screen.clear();
                }
                if proj.settings.hud_screen == name {
                    proj.settings.hud_screen.clear();
                }
                self.cur = ci.saturating_sub(1);
                self.sel = None;
                sh.changed();
            }
        });
        if self.cur >= proj.screens.len() {
            return;
        }
        ui.separator();
        section(ui, "This screen");
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label("Name:");
            let old = proj.screens[ci].name.clone();
            let mut name = old.clone();
            if ui.add(egui::TextEdit::singleline(&mut name).desired_width(140.0)).changed() && !name.trim().is_empty() {
                proj.screens[ci].name = name.clone();
                proj.rename_screen(&old, &name);
                changed = true;
            }
        });
        let name = proj.screens[ci].name.clone();
        let sc = &mut proj.screens[ci];
        ui.horizontal(|ui| {
            changed |= ui.radio_value(&mut sc.kind, ScreenKind::Menu, "🖼 Menu").on_hover_text("Pauses the game. The player picks buttons with arrows or the mouse.").changed();
            changed |= ui.radio_value(&mut sc.kind, ScreenKind::Hud, "📊 HUD").on_hover_text("Always on top of the game while playing (gold, hearts...). No buttons.").changed();
        });
        if sc.kind == ScreenKind::Menu {
            changed |= ui.checkbox(&mut sc.dim, "Darken the game behind it").changed();
            changed |= ui.checkbox(&mut sc.b_closes, "Esc / X closes it").changed();
            let mut is_pause = proj.settings.pause_screen == name;
            if ui.checkbox(&mut is_pause, "Use as the Esc (pause) menu").changed() {
                proj.settings.pause_screen = if is_pause { name.clone() } else { String::new() };
                changed = true;
            }
        } else {
            let mut is_hud = proj.settings.hud_screen == name;
            if ui.checkbox(&mut is_hud, "Show while playing").changed() {
                proj.settings.hud_screen = if is_hud { name.clone() } else { String::new() };
                changed = true;
            }
        }
        ui.add_space(4.0);
        section(ui, "Open it from code");
        let code = if proj.screens[ci].kind == ScreenKind::Hud { format!("showHud({})", code_text(&name)) } else { format!("openScreen({})", code_text(&name)) };
        ui.horizontal(|ui| {
            ui.label(RichText::new(&code).monospace());
            if ui.small_button("📋").on_hover_text("Copy").clicked() {
                ui.ctx().copy_text(code.clone());
            }
        });
        hint(ui, "Or: a dialog answer / button action \"Open a screen\", or an object with \"Open a Screen\".");
        ui.separator();
        section(ui, "Parts (top of list = drawn first)");
        let n = proj.screens[ci].elems.len();
        let mut mv: Option<(usize, usize)> = None;
        for i in 0..n {
            let e = &proj.screens[ci].elems[i];
            let id = e.id;
            ui.horizontal(|ui| {
                if ui.selectable_label(self.sel == Some(id), e.label()).clicked() {
                    self.sel = Some(id);
                }
                if self.sel == Some(id) {
                    if i > 0 && ui.small_button("⬆").on_hover_text("Draw earlier (behind)").clicked() {
                        mv = Some((i, i - 1));
                    }
                    if i + 1 < n && ui.small_button("⬇").on_hover_text("Draw later (in front)").clicked() {
                        mv = Some((i, i + 1));
                    }
                }
            });
        }
        if let Some((a, b)) = mv {
            proj.screens[ci].elems.swap(a, b);
            changed = true;
        }
        if changed {
            sh.changed();
        }
    }

    fn toolbar(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        let ci = self.cur;
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Add:").strong());
            for k in ElemKind::ALL {
                if proj.screens[ci].kind == ScreenKind::Hud && k == ElemKind::Button {
                    continue;
                }
                if ui.button(format!("{} {}", k.icon(), k.name())).on_hover_text(k.help()).clicked() {
                    let s = &proj.settings;
                    let (vw, vh) = ((s.screen_w * TS) as i32, (s.screen_h * TS) as i32);
                    let mut e = UiElem::new(k, s);
                    e.x = (vw - e.w) / 2;
                    e.y = (vh - e.h) / 2;
                    let id = proj.screens[ci].add(e);
                    self.sel = Some(id);
                    sh.changed();
                }
            }
            ui.separator();
            ui.toggle_value(&mut self.snap, "# Snap").on_hover_text("Snap to a 2-pixel grid while dragging");
            ui.toggle_value(&mut self.backdrop, "🗺 Map behind").on_hover_text("Show the start map behind the screen");
            if proj.screens[ci].kind == ScreenKind::Menu {
                let name = proj.screens[ci].name.clone();
                let b = egui::Button::new(RichText::new("▶ Test").strong().color(Color32::BLACK)).fill(Color32::from_rgb(110, 200, 120));
                if ui.add(b).on_hover_text("Play the game with this screen open").clicked() {
                    sh.test_script = Some(format!("openScreen({})", code_text(&name)));
                }
            }
        });
        hint(ui, &format!("Drag parts to move them, drag the little squares to resize. Arrows nudge, Delete removes, {CTRL}+D copies."));
    }

    fn ctx_values<'a>(proj: &'a Project, inv: &'a [ItemStack], vars: &'a HashMap<String, Var>, events: &'a HashSet<String>, hp: i32) -> UiCtx<'a> {
        UiCtx {
            proj,
            hp,
            max_hp: proj.settings.max_hp,
            stats: vec![
                ("attack", proj.settings.attack as f64),
                ("defense", proj.settings.defense as f64),
                ("speed", proj.settings.player_speed as f64),
                ("level", 1.0),
                ("xp", 0.0),
                ("xpneeded", proj.settings.xp_needed as f64),
            ],
            inventory: inv,
            worn: &[],
            vars,
            events,
            map: proj.settings.start_map.as_str(),
            time: 0.0,
            overrides: None,
        }
    }

    fn canvas(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        let ci = self.cur;
        let s = &proj.settings;
        let (vw, vh) = ((s.screen_w * TS) as i32, (s.screen_h * TS) as i32);
        let avail = ui.available_rect_before_wrap();
        let ppp = ui.ctx().pixels_per_point();
        let fit = ((avail.width() - 24.0) / vw as f32).min((avail.height() - 24.0) / vh as f32);
        // Whole physical pixels per game pixel, so it stays crisp.
        let scale = ((fit * ppp).floor().max(1.0)) / ppp;
        let size = vec2(vw as f32 * scale, vh as f32 * scale);
        let rect = Rect::from_center_size(avail.center(), size);
        let resp = ui.allocate_rect(avail, Sense::click_and_drag());
        ui.painter().rect_filled(avail, 0.0, Color32::from_rgb(22, 23, 29));

        // ---- input ----
        let to_game = |p: Pos2| -> (f32, f32) { ((p.x - rect.min.x) / scale, (p.y - rect.min.y) / scale) };
        let pointer = ui.input(|i| i.pointer.interact_pos());
        let handles = |e: &UiElem| -> Vec<(Grab, Pos2)> {
            let r = Rect::from_min_size(rect.min + vec2(e.x as f32, e.y as f32) * scale, vec2(e.w as f32, e.h as f32) * scale);
            vec![
                (Grab::Size(true, true, false, false), r.left_top()),
                (Grab::Size(false, true, true, false), r.right_top()),
                (Grab::Size(true, false, false, true), r.left_bottom()),
                (Grab::Size(false, false, true, true), r.right_bottom()),
                (Grab::Size(false, true, false, false), r.center_top()),
                (Grab::Size(false, false, false, true), r.center_bottom()),
                (Grab::Size(true, false, false, false), r.left_center()),
                (Grab::Size(false, false, true, false), r.right_center()),
            ]
        };
        let pick = |sc: &Screen, p: Pos2| -> Option<u32> {
            let (gx, gy) = to_game(p);
            sc.elems.iter().rev().find(|e| gx >= e.x as f32 && gy >= e.y as f32 && gx < (e.x + e.w) as f32 && gy < (e.y + e.h) as f32).map(|e| e.id)
        };
        let hsize = 9.0;
        if resp.drag_started_by(egui::PointerButton::Primary) {
            if let Some(p) = ui.input(|i| i.pointer.press_origin()) {
                let sc = &proj.screens[ci];
                let mut grab = None;
                if let Some(e) = self.sel.and_then(|id| sc.elem(id)) {
                    for (g, hp) in handles(e) {
                        if Rect::from_center_size(hp, vec2(hsize + 6.0, hsize + 6.0)).contains(p) {
                            grab = Some((g, e.id));
                            break;
                        }
                    }
                }
                if grab.is_none() {
                    if let Some(id) = pick(sc, p) {
                        grab = Some((Grab::Move, id));
                    }
                }
                if let Some((g, id)) = grab {
                    self.sel = Some(id);
                    let e = sc.elem(id).unwrap();
                    self.drag = Some((g, p, (e.x, e.y, e.w, e.h)));
                }
            }
        }
        if let (Some((g, start, orig)), Some(p), Some(id)) = (self.drag, pointer, self.sel) {
            if resp.dragged() {
                let d = (p - start) / scale;
                let snap = |v: f32| -> i32 {
                    if self.snap {
                        ((v / 2.0).round() * 2.0) as i32
                    } else {
                        v.round() as i32
                    }
                };
                let (dx, dy) = (snap(d.x), snap(d.y));
                if let Some(e) = proj.screens[ci].elems.iter_mut().find(|e| e.id == id) {
                    let (ox, oy, ow, oh) = orig;
                    let before = (e.x, e.y, e.w, e.h);
                    match g {
                        Grab::Move => {
                            e.x = (ox + dx).clamp(-e.w + 4, vw - 4);
                            e.y = (oy + dy).clamp(-e.h + 4, vh - 4);
                        }
                        Grab::Size(l, t, r, b) => {
                            let (mut x0, mut y0, mut x1, mut y1) = (ox, oy, ox + ow, oy + oh);
                            if l {
                                x0 = (ox + dx).min(x1 - 4);
                            }
                            if r {
                                x1 = (ox + ow + dx).max(x0 + 4);
                            }
                            if t {
                                y0 = (oy + dy).min(y1 - 4);
                            }
                            if b {
                                y1 = (oy + oh + dy).max(y0 + 4);
                            }
                            e.x = x0;
                            e.y = y0;
                            e.w = x1 - x0;
                            e.h = y1 - y0;
                        }
                    }
                    if (e.x, e.y, e.w, e.h) != before {
                        sh.changed();
                    }
                }
            }
        }
        if resp.drag_stopped() {
            self.drag = None;
        }
        if resp.clicked() {
            self.sel = pointer.and_then(|p| pick(&proj.screens[ci], p));
        }
        // Keys: nudge, delete, duplicate
        if !ui.ctx().wants_keyboard_input() {
            if let Some(id) = self.sel {
                let (dx, dy, del, dup) = ui.input(|i| {
                    let step = if i.modifiers.shift { 8 } else { 1 };
                    let mut dx = 0;
                    let mut dy = 0;
                    if i.key_pressed(Key::ArrowLeft) {
                        dx -= step;
                    }
                    if i.key_pressed(Key::ArrowRight) {
                        dx += step;
                    }
                    if i.key_pressed(Key::ArrowUp) {
                        dy -= step;
                    }
                    if i.key_pressed(Key::ArrowDown) {
                        dy += step;
                    }
                    (dx, dy, delete_pressed(i), i.modifiers.command && i.key_pressed(Key::D))
                });
                let sc = &mut proj.screens[ci];
                if dx != 0 || dy != 0 {
                    if let Some(e) = sc.elems.iter_mut().find(|e| e.id == id) {
                        e.x += dx;
                        e.y += dy;
                        sh.changed();
                    }
                }
                if del {
                    sc.elems.retain(|e| e.id != id);
                    self.sel = None;
                    sh.changed();
                } else if dup {
                    if let Some(mut e) = sc.elem(id).cloned() {
                        e.x += 6;
                        e.y += 6;
                        self.sel = Some(sc.add(e));
                        sh.changed();
                    }
                }
            }
        }

        // ---- render with the game's renderer ----
        let mut fb = crate::gfx::Frame::new(vw as usize, vh as usize);
        let sc = &proj.screens[ci];
        if self.backdrop {
            super::story_editor::backdrop(&mut fb, proj);
        } else {
            fb.clear(0x404050ff);
        }
        if self.example_hp < 0 || self.example_hp > proj.settings.max_hp {
            self.example_hp = proj.settings.max_hp;
        }
        let mut inv: Vec<ItemStack> = proj.settings.start_items.iter().filter(|i| !i.name.trim().is_empty() && i.count > 0).cloned().collect();
        if inv.is_empty() {
            inv = vec![ItemStack { name: "Apple".into(), count: 2 }, ItemStack { name: "Key".into(), count: 1 }];
        }
        if !inv.iter().any(|i| i.name == "Gold") {
            inv.push(ItemStack { name: "Gold".into(), count: 120 });
        }
        let vars = HashMap::new();
        let events = HashSet::new();
        let cx = Self::ctx_values(proj, &inv, &vars, &events, self.example_hp);
        let sel_button = self.sel.filter(|id| sc.elem(*id).map(|e| e.kind == ElemKind::Button).unwrap_or(false));
        draw_screen(&mut fb, &cx, sc, sel_button, true);
        fb.to_rgba(&mut self.rgba);
        let img = ColorImage::from_rgba_unmultiplied([vw as usize, vh as usize], &self.rgba);
        match &mut self.tex {
            Some(t) => t.set(img, TextureOptions::NEAREST),
            None => self.tex = Some(ui.ctx().load_texture("screen_canvas", img, TextureOptions::NEAREST)),
        }
        let painter = ui.painter_at(avail);
        if let Some(t) = &self.tex {
            painter.image(t.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        painter.rect_stroke(rect.expand(1.0), 0.0, Stroke::new(1.0, Color32::from_gray(90)));

        // Outlines: faint for all, bright for the selected one.
        let hovered = pointer.filter(|_| resp.hovered()).and_then(|p| pick(sc, p));
        for e in &sc.elems {
            let r = Rect::from_min_size(rect.min + vec2(e.x as f32, e.y as f32) * scale, vec2(e.w as f32, e.h as f32) * scale);
            if Some(e.id) == self.sel {
                painter.rect_stroke(r, 0.0, Stroke::new(2.0, ACCENT));
                for (_, hp) in handles(e) {
                    let hr = Rect::from_center_size(hp, vec2(hsize, hsize));
                    painter.rect_filled(hr, 1.0, ACCENT);
                    painter.rect_stroke(hr, 1.0, Stroke::new(1.0, Color32::BLACK));
                }
                let label = format!("{}  {}x{}", e.label(), e.w, e.h);
                tag(&painter, r.center_top() - vec2(0.0, 12.0), &label, ACCENT);
            } else if Some(e.id) == hovered {
                painter.rect_stroke(r, 0.0, Stroke::new(1.5, Color32::from_white_alpha(180)));
            } else if !cx.cond(&e.show_if) {
                painter.rect_stroke(r, 0.0, Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 120, 120, 90)));
            }
        }
        // Cursor
        if let Some(p) = pointer.filter(|_| resp.hovered()) {
            let mut icon = None;
            if let Some(e) = self.sel.and_then(|id| sc.elem(id)) {
                for (g, hp) in handles(e) {
                    if Rect::from_center_size(hp, vec2(hsize + 6.0, hsize + 6.0)).contains(p) {
                        icon = Some(match g {
                            Grab::Size(true, true, _, _) | Grab::Size(_, _, true, true) => egui::CursorIcon::ResizeNwSe,
                            Grab::Size(_, true, true, _) | Grab::Size(true, _, _, true) => egui::CursorIcon::ResizeNeSw,
                            Grab::Size(_, true, _, _) | Grab::Size(_, _, _, true) => egui::CursorIcon::ResizeVertical,
                            _ => egui::CursorIcon::ResizeHorizontal,
                        });
                    }
                }
            }
            if icon.is_none() && (self.drag.is_some() || hovered.is_some()) {
                icon = Some(if self.drag.is_some() { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab });
            }
            if let Some(i) = icon {
                ui.ctx().set_cursor_icon(i);
            }
        }
    }

    fn inspector(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) {
        let ci = self.cur;
        let Some(idx) = self.sel.and_then(|id| proj.screens[ci].elems.iter().position(|e| e.id == id)) else {
            section(ui, "Nothing selected");
            hint(ui, "Click a part on the screen to change it, or add one with the buttons above the screen.");
            ui.add_space(8.0);
            section(ui, "Example values");
            ui.horizontal(|ui| {
                ui.label("Hearts in the preview:");
                ui.add(egui::Slider::new(&mut self.example_hp, 0..=proj.settings.max_hp.max(1)));
            });
            return;
        };
        let mut e = proj.screens[ci].elems[idx].clone();
        let before = e.clone();
        let screen_name = proj.screens[ci].name.clone();
        section(ui, &format!("{} {}", e.kind.icon(), e.kind.name()));
        hint(ui, e.kind.help());
        ui.horizontal(|ui| {
            ui.label("Name:");
            ui.add(egui::TextEdit::singleline(&mut e.name).desired_width(130.0).hint_text("(optional)")).on_hover_text("Give it a name to change it from code");
        });
        match e.kind {
            ElemKind::Text | ElemKind::Button => {
                ui.add(egui::TextEdit::multiline(&mut e.text).desired_rows(2).desired_width(f32::INFINITY));
                ui.horizontal(|ui| {
                    ui.menu_button("+ Insert a value", |ui| {
                        for (k, d) in PLACEHOLDERS {
                            if ui.button(k).on_hover_text(d).clicked() {
                                e.text.push_str(k);
                                ui.close_menu();
                            }
                        }
                    });
                    tip(ui, "Words in { } are replaced while playing: {hp}, {item:Gold}, {map}, or any memory like {score}.");
                });
                ui.horizontal(|ui| {
                    ui.label("Align");
                    ui.selectable_value(&mut e.align, Align::Left, "Left");
                    ui.selectable_value(&mut e.align, Align::Center, "Center");
                    ui.selectable_value(&mut e.align, Align::Right, "Right");
                });
                ui.checkbox(&mut e.big, "Big letters");
            }
            ElemKind::Picture => {
                sprite_picker(ui, ("scr_spr", ci, e.id), &mut e.sprite, proj, &sh.tex, false);
                if let Some(si) = proj.sprite_index(&e.sprite) {
                    let n = proj.sprites[si].frames.len();
                    if n > 1 {
                        ui.horizontal(|ui| {
                            ui.label("Picture");
                            ui.add(egui::Slider::new(&mut e.frame, 0..=n - 1));
                        });
                    }
                }
            }
            ElemKind::Bar | ElemKind::Hearts => {
                value_field(ui, ("scr_val", ci, e.id), "Shows", &mut e.value);
                if e.kind == ElemKind::Bar {
                    value_field(ui, ("scr_max", ci, e.id), "Full at", &mut e.max);
                }
            }
            _ => {}
        }
        ui.add_space(4.0);
        section(ui, "Colors");
        ui.horizontal(|ui| {
            match e.kind {
                ElemKind::Text | ElemKind::Button | ElemKind::Items => color_opt(ui, "Text", &mut e.color, false),
                ElemKind::Bar => color_opt(ui, "Fill", &mut e.color, false),
                _ => {}
            }
            if !matches!(e.kind, ElemKind::Picture | ElemKind::Hearts | ElemKind::Player) {
                color_opt(ui, "Back", &mut e.bg, true);
                color_opt(ui, "Edge", &mut e.border, true);
            }
        });
        if e.kind == ElemKind::Button {
            ui.add_space(4.0);
            section(ui, "When clicked");
            acts_editor(ui, ("scr_acts", ci, e.id), &mut e.acts, proj, sh);
            ui.checkbox(&mut e.close, "Then close this screen");
            ui.add_space(2.0);
            hint(ui, "To run your own code: add \"Run a function\" and write it in the Game script.");
        }
        ui.add_space(4.0);
        let label = if e.show_if.is_always() { "Show: always".to_string() } else { format!("Show: {}", e.show_if.kind.label().to_lowercase()) };
        egui::CollapsingHeader::new(label).id_salt(("scr_if", ci, e.id)).show(ui, |ui| {
            cond_editor(ui, (ci as u32, e.id, 1u8), &mut e.show_if, proj, &sh.tex);
        });
        egui::CollapsingHeader::new("Exact position").id_salt(("scr_pos", ci, e.id)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("x");
                ui.add(egui::DragValue::new(&mut e.x));
                ui.label("y");
                ui.add(egui::DragValue::new(&mut e.y));
            });
            ui.horizontal(|ui| {
                ui.label("w");
                ui.add(egui::DragValue::new(&mut e.w).range(4..=2000));
                ui.label("h");
                ui.add(egui::DragValue::new(&mut e.h).range(4..=2000));
            });
        });
        if !e.name.trim().is_empty() && matches!(e.kind, ElemKind::Text | ElemKind::Button) {
            ui.add_space(4.0);
            section(ui, "Change it from code");
            let code = format!("uiText({}, {}, \"new text\")", code_text(&screen_name), code_text(e.name.trim()));
            ui.horizontal(|ui| {
                ui.label(RichText::new(&code).monospace());
                if ui.small_button("📋").on_hover_text("Copy").clicked() {
                    ui.ctx().copy_text(code.clone());
                }
            });
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("📑 Copy").clicked() {
                let mut c = e.clone();
                c.x += 6;
                c.y += 6;
                self.sel = Some(proj.screens[ci].add(c));
                sh.changed();
            }
            if ui.button("🗑 Delete").clicked() {
                let id = e.id;
                proj.screens[ci].elems.retain(|x| x.id != id);
                self.sel = None;
                sh.changed();
            }
        });
        if self.sel.is_some() && e != before {
            if let Some(slot) = proj.screens[ci].elems.iter_mut().find(|x| x.id == e.id) {
                *slot = e;
                sh.changed();
            }
        }
    }
}

fn value_field(ui: &mut egui::Ui, id: impl std::hash::Hash, label: &str, v: &mut String) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.add(egui::TextEdit::singleline(v).desired_width(100.0));
        egui::ComboBox::from_id_salt(id).selected_text("").width(18.0).show_ui(ui, |ui| {
            for (k, d) in [("hp", "Hearts now"), ("max_hp", "Most hearts"), ("item:Gold", "How much gold"), ("xp", "XP of the player"), ("xpNeeded", "XP for the next level"), ("level", "Level"), ("attack", "How hard the player hits"), ("defense", "Hits out of 100 that miss"), ("10", "A fixed number")] {
                if ui.selectable_label(v == k, k).on_hover_text(d).clicked() {
                    *v = k.to_string();
                }
            }
        });
    });
}

/// A color button; with `can_hide`, a checkbox turns it off (transparent).
fn color_opt(ui: &mut egui::Ui, label: &str, c: &mut Color, can_hide: bool) {
    ui.vertical(|ui| {
        ui.label(RichText::new(label).small());
        let on = split(*c)[3] > 0;
        if can_hide {
            let mut show = on;
            if ui.checkbox(&mut show, "").on_hover_text("Untick for none").changed() {
                *c = if show { 0x303040ff } else { *c & 0xffffff00 };
            }
            if !show {
                return;
            }
        }
        let mut col = c32(*c);
        if ui.color_edit_button_srgba(&mut col).changed() {
            *c = from_c32(col);
        }
    });
}

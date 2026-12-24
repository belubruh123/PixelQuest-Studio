//! Widgets shared by the Story and Screens tabs: pickers for events, dialogs,
//! scenes, screens and characters, the "then do this" action list, conditions,
//! and a map renderer for stage views.

use super::*;
use crate::story::*;
use eframe::egui::{Pos2, Shape, Stroke};

/// A text box with a list of existing event names next to it.
pub fn event_field(ui: &mut egui::Ui, id: impl std::hash::Hash, value: &mut String, proj: &Project) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        changed |= ui.add(egui::TextEdit::singleline(value).desired_width(120.0).hint_text("event name")).changed();
        egui::ComboBox::from_id_salt(id).selected_text("").width(18.0).height(320.0).show_ui(ui, |ui| {
            if ui.selectable_label(value.is_empty(), "(none)").clicked() {
                value.clear();
                changed = true;
            }
            for e in all_events(proj) {
                if ui.selectable_label(*value == e, format!("⚡ {e}")).clicked() {
                    *value = e;
                    changed = true;
                }
            }
        });
    });
    changed
}

/// Causes and results in plain words; click one to go there.
pub fn show_parts(ui: &mut egui::Ui, parts: &[crate::links::Part], sh: &mut Shared) {
    use crate::links::Place;
    for p in parts {
        ui.horizontal_wrapped(|ui| {
            ui.add_space(8.0);
            ui.label(p.icon);
            let goto = match p.place {
                Place::None => None,
                Place::Object(m, id) => Some(Goto::SelectObject(m, id)),
                Place::Script(m, id) => Some(Goto::ObjectScript(m, id)),
                Place::Dialog(i) => Some(Goto::Dialog(i)),
                Place::Scene(i) => Some(Goto::Scene(i)),
                Place::Screen(i) => Some(Goto::Screen(i)),
                Place::MapScript(i) => Some(Goto::MapScript(i)),
                Place::GameScript => Some(Goto::GameScript),
                Place::PlayerScript => Some(Goto::PlayerScript),
            };
            match goto {
                Some(g) => {
                    if ui.link(&p.text).on_hover_text("Click to go there").clicked() {
                        sh.goto = Some(g);
                    }
                }
                None => {
                    ui.label(&p.text);
                }
            }
        });
    }
}

/// Something that can't work yet.
pub fn problem(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(format!("⚠ {text}")).color(Color32::from_rgb(255, 170, 90)));
}

fn named_combo(ui: &mut egui::Ui, id: impl std::hash::Hash, value: &mut String, names: &[String], none: &str) -> bool {
    let mut changed = false;
    let label = if value.is_empty() { none.to_string() } else { value.clone() };
    egui::ComboBox::from_id_salt(id).selected_text(label).height(320.0).show_ui(ui, |ui| {
        if ui.selectable_label(value.is_empty(), none).clicked() {
            value.clear();
            changed = true;
        }
        for n in names {
            if ui.selectable_label(value == n, n).clicked() {
                *value = n.clone();
                changed = true;
            }
        }
    });
    changed
}

pub fn dialog_picker(ui: &mut egui::Ui, id: impl std::hash::Hash, value: &mut String, proj: &Project, sh: &mut Shared) -> bool {
    let names: Vec<String> = proj.dialogs.iter().map(|d| d.name.clone()).collect();
    let mut changed = false;
    ui.horizontal(|ui| {
        changed = named_combo(ui, id, value, &names, "(choose a dialog)");
        if let Some(i) = proj.dialog_index(value) {
            if ui.small_button("✏").on_hover_text("Edit this dialog").clicked() {
                sh.goto = Some(Goto::Dialog(i));
            }
        } else if ui.small_button("+ New").on_hover_text("Make a new dialog").clicked() {
            sh.goto = Some(Goto::NewDialog);
        }
    });
    changed
}

pub fn scene_picker(ui: &mut egui::Ui, id: impl std::hash::Hash, value: &mut String, proj: &Project, sh: &mut Shared) -> bool {
    let names: Vec<String> = proj.scenes.iter().map(|d| d.name.clone()).collect();
    let mut changed = false;
    ui.horizontal(|ui| {
        changed = named_combo(ui, id, value, &names, "(choose a scene)");
        if let Some(i) = proj.scene_index(value) {
            if ui.small_button("✏").on_hover_text("Edit this scene").clicked() {
                sh.goto = Some(Goto::Scene(i));
            }
        } else if ui.small_button("+ New").on_hover_text("Make a new scene").clicked() {
            sh.goto = Some(Goto::NewScene);
        }
    });
    changed
}

pub fn screen_picker(ui: &mut egui::Ui, id: impl std::hash::Hash, value: &mut String, proj: &Project, sh: &mut Shared, none: &str) -> bool {
    let names: Vec<String> = proj.screens.iter().map(|d| d.name.clone()).collect();
    let mut changed = false;
    ui.horizontal(|ui| {
        changed = named_combo(ui, id, value, &names, none);
        if let Some(i) = proj.screen_index(value) {
            if ui.small_button("✏").on_hover_text("Edit this screen").clicked() {
                sh.goto = Some(Goto::Screen(i));
            }
        }
    });
    changed
}

pub fn sound_picker(ui: &mut egui::Ui, id: impl std::hash::Hash, value: &mut String, sh: &Shared) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        let label = if value.is_empty() { "(choose a sound)".to_string() } else { value.clone() };
        egui::ComboBox::from_id_salt(id).selected_text(label).height(320.0).show_ui(ui, |ui| {
            for s in crate::audio::SFX_NAMES {
                if ui.selectable_label(value.as_str() == s, s).clicked() {
                    *value = s.to_string();
                    changed = true;
                }
            }
        });
        if !value.is_empty() && ui.small_button("🔊").on_hover_text("Listen").clicked() {
            sh.audio.sfx(value);
        }
    });
    changed
}

/// Choose who: the player or an object on a map.
pub fn who_picker(ui: &mut egui::Ui, id: impl std::hash::Hash, value: &mut String, map: Option<&Map>, allow_nobody: bool) -> bool {
    let mut changed = false;
    let label = if value.is_empty() {
        if allow_nobody {
            "(nobody)".to_string()
        } else {
            "Player".to_string()
        }
    } else if value.eq_ignore_ascii_case("player") {
        "Player".to_string()
    } else {
        value.clone()
    };
    egui::ComboBox::from_id_salt(id).selected_text(label).height(320.0).show_ui(ui, |ui| {
        if allow_nobody && ui.selectable_label(value.is_empty(), "(nobody)").clicked() {
            value.clear();
            changed = true;
        }
        if ui.selectable_label(value.eq_ignore_ascii_case("player"), "👤 Player").clicked() {
            *value = "player".into();
            changed = true;
        }
        if let Some(m) = map {
            let mut seen = std::collections::HashSet::new();
            for o in &m.objects {
                if o.name.trim().is_empty() || !seen.insert(o.name.clone()) {
                    continue;
                }
                if ui.selectable_label(*value == o.name, &o.name).clicked() {
                    *value = o.name.clone();
                    changed = true;
                }
            }
        }
    });
    changed
}

/// "Only if ..." editor.
pub fn cond_editor(ui: &mut egui::Ui, id: impl std::hash::Hash + Copy, c: &mut Cond, proj: &Project, tex: &TexCache) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt(("cond", id)).selected_text(c.kind.label()).show_ui(ui, |ui| {
            for k in CondKind::ALL {
                changed |= ui.selectable_value(&mut c.kind, k, k.label()).changed();
            }
        });
        match c.kind {
            CondKind::Always => {}
            CondKind::Event | CondKind::NotEvent => changed |= event_field(ui, ("condev", id), &mut c.name, proj),
            CondKind::HasItem | CondKind::NoItem => changed |= item_field(ui, ("conditem", id), &mut c.name, proj, tex),
            CondKind::Memory | CondKind::NotMemory => {
                changed |= ui.add(egui::TextEdit::singleline(&mut c.name).desired_width(110.0).hint_text("memory name")).changed();
            }
        }
    });
    changed
}

/// The "then do this" list used by dialogs and buttons.
pub fn acts_editor(ui: &mut egui::Ui, id: impl std::hash::Hash + Copy, acts: &mut Vec<Act>, proj: &mut Project, sh: &mut Shared) -> bool {
    let mut changed = false;
    let mut remove = None;
    let mut swap = None;
    let n = acts.len();
    for (i, a) in acts.iter_mut().enumerate() {
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt(("actk", id, i)).selected_text(a.kind.label()).height(400.0).show_ui(ui, |ui| {
                for k in ActKind::ALL {
                    changed |= ui.selectable_value(&mut a.kind, k, k.label()).changed();
                }
            });
            match a.kind {
                ActKind::Fire | ActKind::Unfire => changed |= event_field(ui, ("actev", id, i), &mut a.name, proj),
                ActKind::Give | ActKind::Take => {
                    changed |= item_field(ui, ("actitem", id, i), &mut a.name, proj, &sh.tex);
                    ui.label("x");
                    changed |= ui.add(egui::DragValue::new(&mut a.amount).range(1.0..=9999.0).speed(0.2)).changed();
                }
                ActKind::SetMemory => {
                    changed |= ui.add(egui::TextEdit::singleline(&mut a.name).desired_width(110.0).hint_text("memory name")).changed();
                }
                ActKind::AddMemory => {
                    changed |= ui.add(egui::TextEdit::singleline(&mut a.name).desired_width(110.0).hint_text("memory name")).changed();
                    ui.label("+");
                    changed |= ui.add(egui::DragValue::new(&mut a.amount).speed(0.2)).changed();
                }
                ActKind::Scene => changed |= scene_picker(ui, ("actscene", id, i), &mut a.name, proj, sh),
                ActKind::Screen => changed |= screen_picker(ui, ("actscreen", id, i), &mut a.name, proj, sh, "(choose a screen)"),
                ActKind::Function => {
                    changed |= ui.add(egui::TextEdit::singleline(&mut a.name).desired_width(120.0).hint_text("function name").font(egui::TextStyle::Monospace)).changed();
                    let fname = a.name.trim().to_string();
                    let valid = !fname.is_empty() && fname.chars().all(|c| c.is_alphanumeric() || c == '_') && !fname.starts_with(|c: char| c.is_ascii_digit());
                    if valid {
                        let exists = crate::script::shared_words(&proj.game_script).contains(&fname);
                        if exists {
                            if ui.small_button("✏").on_hover_text("Open the Game script").clicked() {
                                sh.goto = Some(Goto::GameScript);
                            }
                        } else if ui.small_button("+ Write it").on_hover_text("Add this function to the Game script and open it").clicked() {
                            if !proj.game_script.ends_with('\n') && !proj.game_script.is_empty() {
                                proj.game_script.push('\n');
                            }
                            proj.game_script.push_str(&format!("\n{fname}() {{\n  // Your code here. For example:\n  say(\"{fname} ran!\")\n}}\n"));
                            sh.changed();
                            sh.goto = Some(Goto::GameScript);
                        }
                    }
                }
                ActKind::Sound => changed |= sound_picker(ui, ("actsnd", id, i), &mut a.name, sh),
                ActKind::Music => changed |= song_picker(ui, ("actsong", id, i), &mut a.name, proj),
                ActKind::Warp => {
                    changed |= map_picker(ui, ("actmap", id, i), &mut a.name, proj);
                    if let Some(mi) = proj.map_index(&a.name) {
                        let label = if a.spot.is_empty() { "(middle of the map)".to_string() } else { format!("📍 {}", a.spot) };
                        egui::ComboBox::from_id_salt(("actspot", id, i)).selected_text(label).show_ui(ui, |ui| {
                            if ui.selectable_label(a.spot.is_empty(), "(middle of the map)").clicked() {
                                a.spot.clear();
                                changed = true;
                            }
                            for s in &proj.maps[mi].spots {
                                if ui.selectable_label(a.spot == s.name, format!("📍 {}", s.name)).clicked() {
                                    a.spot = s.name.clone();
                                    changed = true;
                                }
                            }
                        });
                    }
                }
                _ => {}
            }
            if i > 0 && ui.small_button("⬆").on_hover_text("Move up").clicked() {
                swap = Some((i, i - 1));
            }
            if i + 1 < n && ui.small_button("⬇").on_hover_text("Move down").clicked() {
                swap = Some((i, i + 1));
            }
            if ui.small_button("🗑").on_hover_text("Remove").clicked() {
                remove = Some(i);
            }
        });
        if a.kind == ActKind::Code {
            changed |= ui
                .add(egui::TextEdit::multiline(&mut a.code).code_editor().desired_rows(3).desired_width(f32::INFINITY).hint_text("Code, for example:  player.give(\"Apple\")"))
                .changed();
            code_check(ui, &a.code);
        }
    }
    if let Some((a, b)) = swap {
        acts.swap(a, b);
        changed = true;
    }
    if let Some(i) = remove {
        acts.remove(i);
        changed = true;
    }
    ui.menu_button("+ Add an action", |ui| {
        for k in ActKind::ALL {
            if ui.button(k.label()).clicked() {
                let mut a = Act { kind: k, ..Default::default() };
                if k == ActKind::Give || k == ActKind::Take {
                    a.name = "Apple".into();
                }
                acts.push(a);
                changed = true;
                ui.close_menu();
            }
        }
    });
    changed
}

// ---------------------------------------------------------------------------
// Drawing a map in the editor (stage views)
// ---------------------------------------------------------------------------

/// Draw a map's tiles. `origin` = screen position of tile (0, 0), `cs` = size of one tile.
pub fn draw_map_tiles(painter: &egui::Painter, sh: &Shared, map: &Map, origin: Pos2, cs: f32, clip: Rect, above: bool) {
    let (mw, mh) = (map.w as i32, map.h as i32);
    painter.rect_filled(Rect::from_min_size(origin, vec2(mw as f32 * cs, mh as f32 * cs)), 0.0, c32(map.bg));
    let x0 = (((clip.min.x - origin.x) / cs).floor() as i32).clamp(0, mw);
    let x1 = (((clip.max.x - origin.x) / cs).ceil() as i32).clamp(0, mw);
    let y0 = (((clip.min.y - origin.y) / cs).floor() as i32).clamp(0, mh);
    let y1 = (((clip.max.y - origin.y) / cs).ceil() as i32).clamp(0, mh);
    let Some(tt) = sh.tex.tile_tex() else { return };
    let mut mesh = egui::Mesh::with_texture(tt);
    for y in y0..y1 {
        for x in x0..x1 {
            let i = map.idx(x, y);
            let r = Rect::from_min_size(origin + vec2(x as f32 * cs, y as f32 * cs), vec2(cs, cs));
            let layers: &[i32] = if above { &[map.ground[i], map.decor[i], map.above[i]] } else { &[map.ground[i], map.decor[i]] };
            for &v in layers {
                if v >= 0 {
                    if let Some(uv) = sh.tex.tile_uv.get(v as usize) {
                        mesh.add_rect_with_uv(r, *uv, Color32::WHITE);
                    }
                }
            }
        }
    }
    painter.add(Shape::mesh(mesh));
}

/// Draw a sprite frame in a cell (alpha 0..255 for "ghost" drawing).
pub fn draw_sprite_cell(painter: &egui::Painter, sh: &Shared, proj: &Project, sprite: &str, facing: Dir, r: Rect, alpha: u8) {
    let Some(si) = proj.sprite_index(sprite) else {
        painter.rect_stroke(r.shrink(2.0), 2.0, Stroke::new(1.5, Color32::from_rgba_unmultiplied(255, 255, 255, alpha)));
        return;
    };
    let frame = if proj.sprites[si].kind == SpriteKind::Character { facing.frame_base() } else { 0 };
    let Some(st) = sh.tex.sprite_tex() else { return };
    let Some(uv) = sh.tex.sprite_uv.get(si).and_then(|f| f.get(frame).or(f.first())) else { return };
    let mut mesh = egui::Mesh::with_texture(st);
    mesh.add_rect_with_uv(sprite_rect(&proj.sprites[si].frames[0], r), *uv, Color32::from_rgba_unmultiplied(255, 255, 255, alpha));
    painter.add(Shape::mesh(mesh));
}

pub fn arrow(painter: &egui::Painter, from: Pos2, to: Pos2, col: Color32, width: f32) {
    let d = to - from;
    if d.length() < 2.0 {
        return;
    }
    painter.line_segment([from, to], Stroke::new(width, col));
    let dir = d.normalized();
    let side = vec2(-dir.y, dir.x);
    let tip = to;
    let back = tip - dir * (8.0 + width * 2.0);
    painter.add(Shape::convex_polygon(vec![tip, back + side * (4.0 + width), back - side * (4.0 + width)], col, Stroke::NONE));
}

/// Label with a dark background (names over characters, spot names).
pub fn tag(painter: &egui::Painter, pos: Pos2, text: &str, col: Color32) {
    let font = egui::FontId::proportional(12.0);
    let galley = painter.layout_no_wrap(text.to_string(), font, col);
    let r = Rect::from_center_size(pos, galley.size() + vec2(6.0, 2.0));
    painter.rect_filled(r, 3.0, Color32::from_black_alpha(170));
    painter.galley(r.min + vec2(3.0, 1.0), galley, col);
}

/// The first mistake in a few lines of code, right below them.
pub fn code_check(ui: &mut egui::Ui, code: &str) {
    if let Err(e) = crate::js::compile(code, crate::js::Mode::Lines) {
        if !crate::js::looks_old(code) {
            ui.label(RichText::new(format!("⚠ line {}: {}", e.line, e.msg)).color(Color32::from_rgb(255, 140, 110)));
        }
    }
}

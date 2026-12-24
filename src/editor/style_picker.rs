//! Little moving pictures to pick a style from: how something moves, walks or is swung.
//! They are drawn by the same code as the game, so they look exactly like it.

use super::*;
use crate::anim::{Loop, Pace, Swing, Walk};
use crate::gear;
use crate::gfx::Frame;
use crate::items::{self, Item};
use std::collections::HashMap;

#[derive(Default)]
pub struct Previews(HashMap<egui::Id, TextureHandle>);

const GRASS: Color = 0x62965aff;

/// A row of moving pictures with names. Gives the one that was clicked.
fn strip(ui: &mut egui::Ui, sh: &mut Shared, id: egui::Id, names: &[(&str, &str)], sel: usize, size: i32, shown: f32, draw: impl Fn(&mut Frame, usize, i32, f32)) -> Option<usize> {
    let t = ui.input(|i| i.time) as f32;
    let mut fb = Frame::new((size as usize) * names.len(), size as usize);
    fb.clear(GRASS);
    for i in 0..names.len() {
        draw(&mut fb, i, i as i32 * size, t);
    }
    let mut bytes = vec![];
    fb.to_rgba(&mut bytes);
    let ci = ColorImage::from_rgba_unmultiplied([fb.w, fb.h], &bytes);
    let tex = sh.previews.0.entry(id).or_insert_with(|| ui.ctx().load_texture("preview", ci.clone(), egui::TextureOptions::NEAREST));
    tex.set(ci, egui::TextureOptions::NEAREST);
    let tex = tex.id();
    let mut clicked = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        for (i, (name, about)) in names.iter().enumerate() {
            let (r, resp) = ui.allocate_exact_size(vec2(shown, shown + 16.0), egui::Sense::click());
            let pic = Rect::from_min_size(r.min, vec2(shown, shown));
            let n = names.len() as f32;
            let uv = Rect::from_min_max(egui::pos2(i as f32 / n, 0.0), egui::pos2((i + 1) as f32 / n, 1.0));
            ui.painter().image(tex, pic, uv, Color32::WHITE);
            let on = i == sel;
            if on || resp.hovered() {
                ui.painter().rect_stroke(pic, 4.0, egui::Stroke::new(if on { 3.0 } else { 1.0 }, if on { ACCENT } else { Color32::WHITE }));
            }
            ui.painter().text(egui::pos2(r.center().x, r.bottom()), egui::Align2::CENTER_BOTTOM, name, egui::FontId::proportional(13.0), if on { ACCENT } else { Color32::from_gray(210) });
            let resp = if about.is_empty() { resp } else { resp.on_hover_text(*about) };
            if resp.clicked() {
                clicked = Some(i);
            }
        }
    });
    // smooth enough to see it, and easy on the computer
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
    clicked
}

fn paces(ui: &mut egui::Ui, pace: &mut Pace) -> bool {
    let before = *pace;
    ui.horizontal(|ui| {
        ui.label("How fast:");
        for p in Pace::ALL {
            ui.selectable_value(pace, p, p.name());
        }
    });
    *pace != before
}

/// How something moves all the time.
pub fn loops(ui: &mut egui::Ui, sh: &mut Shared, id: impl std::hash::Hash, sprite: &Sprite, value: &mut Loop, pace: Option<&mut Pace>) -> bool {
    let names: Vec<(&str, &str)> = Loop::ALL.iter().map(|l| (l.name(), "")).collect();
    let sel = Loop::ALL.iter().position(|l| l == value).unwrap_or(0);
    let size = (sprite.thumb().w.max(sprite.thumb().h) as i32 + 12).max(32);
    let speed = pace.as_ref().map(|p| p.speed()).unwrap_or(1.0);
    let mut changed = false;
    let picked = strip(ui, sh, egui::Id::new(("loops", id)), &names, sel, size, 64.0, |fb, i, x, t| {
        let img = if sprite.kind == SpriteKind::Object { &sprite.frames[sprite.frame_at(t as f64)] } else { sprite.thumb() };
        if Loop::ALL[i].flies() {
            crate::height::draw_shadow(fb, x + size / 2, size - 4, 12);
        }
        fb.blit_pose(img, x + (size - img.w as i32) / 2, size - 3 - img.h as i32, &Loop::ALL[i].pose(t * speed), None);
    });
    if let Some(i) = picked {
        *value = Loop::ALL[i];
        changed = true;
    }
    if let Some(p) = pace.filter(|_| !value.is_still()) {
        changed |= paces(ui, p);
    }
    changed
}

/// How somebody walks.
pub fn walks(ui: &mut egui::Ui, sh: &mut Shared, id: impl std::hash::Hash, sprite: &Sprite, value: &mut Walk) -> bool {
    let names: Vec<(&str, &str)> = Walk::ALL.iter().map(|l| (l.name(), "")).collect();
    let sel = Walk::ALL.iter().position(|l| l == value).unwrap_or(0);
    let size = (sprite.thumb().w.max(sprite.thumb().h) as i32 + 12).max(32);
    let picked = strip(ui, sh, egui::Id::new(("walks", id)), &names, sel, size, 64.0, |fb, i, x, t| {
        let dir = [Dir::Right, Dir::Down, Dir::Left, Dir::Down][(t / 1.6) as usize % 4];
        let (step, pose) = Walk::ALL[i].step(t);
        let img = sprite.frames.get(dir.frame_base() + step).unwrap_or(sprite.thumb());
        if pose.dy < -2.5 || Walk::ALL[i] == Walk::Glide {
            crate::height::draw_shadow(fb, x + size / 2, size - 4, 12);
        }
        fb.blit_pose(img, x + (size - img.w as i32) / 2, size - 3 - img.h as i32, &pose, None);
    });
    if let Some(i) = picked {
        *value = Walk::ALL[i];
    }
    picked.is_some()
}

/// How a weapon is swung, by the player of this game. Gives the new choice.
pub fn swings(ui: &mut egui::Ui, sh: &mut Shared, proj: &Project, item: &Item) -> Option<(Swing, Pace)> {
    let names: Vec<(&str, &str)> = Swing::ALL.iter().map(|l| (l.name(), l.about())).collect();
    let sel = Swing::ALL.iter().position(|l| *l == item.swing).unwrap_or(0);
    let hero = proj.sprite_index(&proj.settings.player_sprite).map(|i| &proj.sprites[i]);
    let pic = items::pic(proj, &item.name).map(|i| proj.sprites[i].thumb());
    let size = 56;
    let (mut swing, mut pace) = (item.swing, item.pace);
    let picked = strip(ui, sh, egui::Id::new("swings"), &names, sel, size, 112.0, |fb, i, x, t| {
        let s = Swing::ALL[i];
        let time = s.seconds(item.pace);
        let k = t % (time + 0.7);
        let dir = [Dir::Right, Dir::Down, Dir::Left, Dir::Up][(t / (time + 0.7)) as usize % 4];
        // each in its own picture, so nothing sticks out into the next one
        let mut own = Frame::new(size as usize, size as usize);
        own.clear(GRASS);
        let (px, py) = (size / 2 - 8, size / 2 - 5);
        if let Some(img) = hero.and_then(|h| h.frames.get(dir.frame_base())) {
            let dressed = gear::dress(proj, &[item.name.clone()], img, dir.frame_base(), k < time);
            own.blit(&dressed, px + 8 - dressed.w as i32 / 2, py + 16 - dressed.h as i32, false);
        }
        let (ox, oy) = (px as f32 + 8.0, py as f32 + 10.0);
        if s == Swing::Throw {
            if let Some(img) = pic.filter(|_| k < 0.5) {
                let (dx, dy) = dir.delta();
                let far = 8.0 + k * 90.0;
                own.blit(img, (ox + dx as f32 * far) as i32 - img.w as i32 / 2, (oy + dy as f32 * far) as i32 - img.h as i32 / 2 - 2, false);
            }
        } else if k < time {
            let (deg, reach) = s.at(dir, k / time);
            let (sa, ca) = deg.to_radians().sin_cos();
            gear::draw_swung(&mut own, proj, item, ox + ca * reach, oy + sa * reach, deg);
        }
        for y in 0..size {
            for xx in 0..size {
                fb.put(x + xx, y, own.px[(y * size + xx) as usize]);
            }
        }
    });
    if let Some(i) = picked {
        swing = Swing::ALL[i];
    }
    paces(ui, &mut pace);
    (swing != item.swing || pace != item.pace).then_some((swing, pace))
}

/// The picture of something as a button. Click it and choose another one from a grid.
pub fn picture_button(ui: &mut egui::Ui, proj: &Project, sh: &Shared, id: impl std::hash::Hash, cur: Option<usize>, size: f32) -> Option<usize> {
    let (r, resp) = ui.allocate_exact_size(vec2(size, size), egui::Sense::click());
    ui.painter().rect_filled(r, 6.0, if resp.hovered() { Color32::from_rgb(98, 150, 84) } else { Color32::from_rgb(74, 112, 66) });
    match cur.and_then(|i| sh.tex.sprite(i, 0)) {
        Some((tex, uv)) => {
            ui.painter().image(tex, r.shrink(size / 16.0), uv, Color32::WHITE);
        }
        None => {
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, "?", egui::FontId::proportional(size * 0.5), Color32::WHITE);
        }
    }
    let popup = ui.make_persistent_id(("picture", id));
    if resp.clicked() {
        ui.memory_mut(|m| m.toggle_popup(popup));
    }
    let resp = resp.on_hover_text("Click to choose a picture");
    let mut picked = None;
    egui::popup_below_widget(ui, popup, &resp, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
        ui.set_width(330.0);
        let find_id = popup.with("find");
        let mut find: String = ui.data_mut(|d| d.get_temp(find_id)).unwrap_or_default();
        ui.add(egui::TextEdit::singleline(&mut find).hint_text("🔍 find a picture").desired_width(f32::INFINITY));
        let f = find.trim().to_lowercase();
        ui.data_mut(|d| d.insert_temp(find_id, find));
        egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
                for (i, s) in proj.sprites.iter().enumerate().filter(|(_, s)| s.kind == SpriteKind::Object && s.name.to_lowercase().contains(&f)) {
                    let r = sprite_thumb(ui, &sh.tex, i, 0, 36.0);
                    if cur == Some(i) {
                        ui.painter().rect_stroke(r.rect, 3.0, egui::Stroke::new(2.0, ACCENT));
                    }
                    if r.on_hover_text(&s.name).clicked() {
                        picked = Some(i);
                    }
                }
            });
        });
        hint(ui, "Draw more in the Sprites tab, or take items from the texture pack.");
    });
    if picked.is_some() {
        ui.memory_mut(|m| m.close_popup());
    }
    picked
}

/// Choose one of the game's items by its picture. Any other name can be typed, too.
pub fn item_picker(ui: &mut egui::Ui, id: impl std::hash::Hash, value: &mut String, proj: &Project, tex: &TexCache) -> bool {
    let mut changed = false;
    let popup = ui.make_persistent_id(("item_picker", id));
    let resp = ui
        .horizontal(|ui| {
            if let Some(i) = items::pic(proj, value) {
                sprite_thumb(ui, tex, i, 0, 24.0);
            }
            ui.button(if value.trim().is_empty() { "(nothing) ⏷".to_string() } else { format!("{value} ⏷") })
        })
        .inner;
    if resp.clicked() {
        ui.memory_mut(|m| m.toggle_popup(popup));
    }
    let mut close = false;
    egui::popup_below_widget(ui, popup, &resp, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
        ui.set_width(300.0);
        ui.horizontal(|ui| {
            changed |= ui.add(egui::TextEdit::singleline(value).hint_text("a new name").desired_width(190.0)).changed();
            if ui.button("Nothing").clicked() {
                value.clear();
                (changed, close) = (true, true);
            }
        });
        egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
                for it in &proj.items {
                    let (r, resp) = ui.allocate_exact_size(vec2(44.0, 44.0), egui::Sense::click());
                    let on = it.name.eq_ignore_ascii_case(value.trim());
                    ui.painter().rect_filled(r, 4.0, if resp.hovered() { Color32::from_rgb(98, 150, 84) } else { Color32::from_rgb(60, 72, 66) });
                    match items::pic(proj, &it.name).and_then(|i| tex.sprite(i, 0)) {
                        Some((t, uv)) => {
                            ui.painter().image(t, r.shrink(4.0), uv, Color32::WHITE);
                        }
                        None => {
                            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, it.kind.icon(), egui::FontId::proportional(20.0), Color32::WHITE);
                        }
                    }
                    if on {
                        ui.painter().rect_stroke(r, 4.0, egui::Stroke::new(2.0, ACCENT));
                    }
                    if resp.on_hover_text(&it.name).clicked() {
                        *value = it.name.clone();
                        (changed, close) = (true, true);
                    }
                }
            });
        });
        hint(ui, "Make more in the Items tab.");
    });
    if close {
        ui.memory_mut(|m| m.close_popup());
    }
    changed
}

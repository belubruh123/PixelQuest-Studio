//! Forms for what monsters leave behind, for effects like poison, and for the numbers of
//! the player. They change the same settings as the first lines of a script (cards.rs).

use super::{explain, story_widgets::*, *};
use crate::behaviors::{self, ParamDef, ParamKind};
use crate::cards::{self, Drop, EFFECTS};
use crate::project::Settings;

/// What it leaves behind: an item, how often, and how many.
pub fn drops(ui: &mut egui::Ui, id: impl std::hash::Hash + Copy, val: &mut String, proj: &Project, tex: &TexCache) -> bool {
    let mut v = cards::parse_drops(val);
    let mut changed = false;
    let mut gone = None;
    for (k, d) in v.iter_mut().enumerate() {
        ui.horizontal(|ui| {
            if d.item.eq_ignore_ascii_case("heart") {
                ui.label(RichText::new("❤ Heart").color(Color32::from_rgb(240, 90, 100)));
            } else {
                changed |= item_field(ui, (id, "drop", k), &mut d.item, proj, tex);
            }
            changed |= ui.add(egui::Slider::new(&mut d.chance, 1.0..=100.0).step_by(1.0).show_value(false)).on_hover_text("How often, out of 100 times").changed();
            ui.label(if d.chance >= 100.0 { "always".to_string() } else { format!("{}%", d.chance.round()) });
            changed |= ui.add(egui::DragValue::new(&mut d.count).range(1..=999).speed(0.1).prefix("×")).on_hover_text("How many").changed();
            if ui.small_button("🗑").on_hover_text("Take it off the list").clicked() {
                gone = Some(k);
            }
        });
    }
    if let Some(k) = gone {
        v.remove(k);
        changed = true;
    }
    ui.horizontal(|ui| {
        let has = |v: &[Drop], n: &str| v.iter().any(|d| d.item.eq_ignore_ascii_case(n));
        for n in ["Heart", "Gold"] {
            if !has(&v, n) && ui.small_button(format!("+ {n}")).clicked() {
                v.push(Drop { item: n.into(), chance: 25.0, count: 1 });
                changed = true;
            }
        }
        let mut new = String::new();
        ui.label("+ item:");
        if item_field(ui, (id, "new drop"), &mut new, proj, tex) && !new.trim().is_empty() && !has(&v, &new) {
            v.push(Drop { item: new.trim().into(), chance: 100.0, count: 1 });
            changed = true;
        }
        if v.is_empty() {
            hint(ui, "nothing");
        }
    });
    if changed {
        *val = cards::drops_text(&v);
    }
    changed
}

fn color(name: &str) -> Color32 {
    c32(cards::effect_color(name))
}

/// Effects and how many seconds they last.
pub fn effects(ui: &mut egui::Ui, id: impl std::hash::Hash, val: &mut String) -> bool {
    let mut v = cards::parse_effects(val);
    let mut changed = false;
    let mut gone = None;
    ui.horizontal_wrapped(|ui| {
        for (k, (name, secs)) in v.iter_mut().enumerate() {
            ui.label(RichText::new(name.as_str()).strong().color(color(name))).on_hover_text(EFFECTS.iter().find(|e| e.0 == name).map(|e| e.1).unwrap_or("A word of your own: scripts can ask for it"));
            changed |= ui.add(egui::DragValue::new(secs).range(0.5..=600.0).speed(0.1).max_decimals(1).suffix(" s")).on_hover_text("How many seconds").changed();
            if ui.small_button("✖").on_hover_text("Take it off").clicked() {
                gone = Some(k);
            }
            ui.add_space(6.0);
        }
        ui.push_id(id, |ui| {
            ui.menu_button("+ effect", |ui| {
                for (name, what, _) in EFFECTS.iter() {
                    if v.iter().any(|x| x.0 == *name) {
                        continue;
                    }
                    if ui.button(RichText::new(*name).color(color(name))).on_hover_text(*what).clicked() {
                        v.push((name.to_string(), 3.0));
                        changed = true;
                        ui.close_menu();
                    }
                }
            });
        });
    });
    if let Some(k) = gone {
        v.remove(k);
        changed = true;
    }
    if changed {
        *val = cards::effects_text(&v);
    }
    changed
}

/// What an item adds while the player has it.
pub fn bonus(ui: &mut egui::Ui, b: &mut std::collections::BTreeMap<String, f64>) -> bool {
    let mut changed = false;
    let all = [("attack", "Attack", 0.0..=20.0, 1.0), ("defense", "Defense", 0.0..=90.0, 1.0), ("speed", "Speed", 0.0..=8.0, 0.5), ("maxHealth", "Health", 0.0..=20.0, 1.0)];
    ui.horizontal_wrapped(|ui| {
        for (key, label, range, step) in all {
            let mut n = b.get(key).copied().unwrap_or(0.0);
            ui.label(label);
            if ui.add(egui::DragValue::new(&mut n).range(range).speed(step * 0.1).prefix("+").max_decimals((step < 1.0) as usize)).changed() {
                let n = (n / step).round() * step;
                if n == 0.0 {
                    b.remove(key);
                } else {
                    b.insert(key.into(), n);
                }
                changed = true;
            }
            ui.add_space(6.0);
        }
        let mut grip = b.contains_key("grip");
        if ui.checkbox(&mut grip, "No sliding on ice").changed() {
            if grip {
                b.insert("grip".into(), 1.0);
            } else {
                b.remove("grip");
            }
            changed = true;
        }
    });
    changed
}

/// How strong the player is when the game starts, levels, and what the screen shows of it.
pub fn player(ui: &mut egui::Ui, s: &mut Settings) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label("Attack:");
        changed |= ui.add(egui::Slider::new(&mut s.attack, 1..=10)).on_hover_text("How hard the player hits. A weapon counts on top of it.").changed();
        means(ui, &format!("a hit without a weapon takes {} health away", s.attack));
    });
    ui.horizontal(|ui| {
        ui.label("Defense:");
        changed |= ui.add(egui::Slider::new(&mut s.defense, 0..=90).suffix("%")).on_hover_text("How many hits out of 100 miss. Armor counts on top of it.").changed();
        means(ui, &explain::armor(s.defense as f64));
    });
    changed |= ui.checkbox(&mut s.levels, "Levels: monsters give XP, and the player gets stronger").on_hover_text("levelUp() in the Player script says what gets better").changed();
    if s.levels {
        ui.horizontal(|ui| {
            ui.label("    XP for level 2:");
            changed |= ui.add(egui::Slider::new(&mut s.xp_needed, 1..=100)).changed();
            hint(ui, "each level needs more");
        });
    }
    changed |= ui.checkbox(&mut s.hit_numbers, "Numbers fly up when somebody is hit").changed();
    changed
}

/// What a number means, under it.
pub fn means(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(12.5).color(Color32::from_rgb(160, 190, 226)));
}

/// One setting of a thing on the map, with what it means. (Maps are chosen in the Map tab.)
pub fn param_field(ui: &mut egui::Ui, id: impl std::hash::Hash + Copy, behavior: &str, pd: &ParamDef, val: &mut String, proj: &mut Project, sh: &mut Shared) -> bool {
    let before = val.clone();
    match pd.kind {
        ParamKind::Text => {
            ui.label(pd.label);
            ui.add(egui::TextEdit::singleline(val).desired_width(f32::INFINITY));
        }
        ParamKind::Lines => {
            ui.horizontal(|ui| {
                ui.label(pd.label);
                tip(ui, "Each line is one message box. Long lines wrap automatically.");
            });
            ui.add(egui::TextEdit::multiline(val).desired_rows(3).desired_width(f32::INFINITY));
        }
        ParamKind::Number => {
            ui.horizontal(|ui| {
                ui.label(pd.label);
                let mut n = behaviors::parse_num(val);
                let fine = pd.key == "speed";
                if ui.add(egui::DragValue::new(&mut n).speed(if fine { 0.05 } else { 0.2 }).range(0.0..=99999.0).max_decimals(fine as usize)).changed() {
                    *val = crate::js::num(if fine { (n * 10.0).round() / 10.0 } else { n.round() });
                }
            });
        }
        ParamKind::Item => {
            ui.horizontal(|ui| {
                ui.label(pd.label);
                item_field(ui, ("pitem", id, pd.key), val, proj, &sh.tex);
            });
        }
        ParamKind::Dialog => {
            ui.horizontal(|ui| {
                ui.label(pd.label);
                dialog_picker(ui, ("pdlg", id, pd.key), val, proj, sh);
            });
        }
        ParamKind::Scene => {
            ui.horizontal(|ui| {
                ui.label(pd.label);
                scene_picker(ui, ("pscene", id, pd.key), val, proj, sh);
            });
        }
        ParamKind::Screen => {
            ui.horizontal(|ui| {
                ui.label(pd.label);
                screen_picker(ui, ("pscreen", id, pd.key), val, proj, sh, "(choose a screen)");
            });
        }
        ParamKind::Event => {
            ui.horizontal(|ui| {
                ui.label(pd.label);
                event_field(ui, ("pevent", id, pd.key), val, proj);
            });
        }
        ParamKind::Choice(options) => {
            ui.horizontal(|ui| {
                ui.label(pd.label);
                egui::ComboBox::from_id_salt(("pchoice", id, pd.key)).selected_text(val.clone()).show_ui(ui, |ui| {
                    for o in options {
                        if ui.selectable_label(*val == *o, *o).clicked() {
                            *val = o.to_string();
                        }
                    }
                });
            });
        }
        ParamKind::Drops => {
            ui.horizontal(|ui| {
                ui.label(pd.label);
                tip(ui, "Every item has its own chance: a monster can leave several things, or nothing.");
            });
            drops(ui, ("pdrops", id), val, proj, &sh.tex);
        }
        ParamKind::Effect => {
            ui.horizontal(|ui| {
                ui.label(pd.label);
                effects(ui, ("peffect", id, pd.key), val);
            });
        }
        ParamKind::Bool => {
            let mut bv = behaviors::parse_bool(val);
            if ui.checkbox(&mut bv, pd.label).changed() {
                *val = if bv { "true".into() } else { "false".into() };
            }
        }
        ParamKind::Dir => {
            ui.horizontal(|ui| {
                ui.label(pd.label);
                let cur_d = Dir::parse(val);
                for d in Dir::ALL {
                    if ui.selectable_label(cur_d == Some(d), d.arrow()).on_hover_text(d.name()).clicked() {
                        *val = d.name().to_string();
                    }
                }
                if ui.selectable_label(cur_d.is_none(), "keep").on_hover_text("Keep the direction the player was facing").clicked() {
                    *val = String::new();
                }
            });
        }
        ParamKind::Map => {}
    }
    if let Some(t) = explain::setting(proj, behavior, pd.key, val) {
        means(ui, &t);
    }
    *val != before
}

/// The settings of a monster or a pot, away from the map. Gives back what changed.
pub fn object_settings(ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared, m: usize, id: u32) -> Vec<(String, String)> {
    let mut changed = vec![];
    let Some(o) = proj.maps.get(m).and_then(|m| m.objects.iter().find(|o| o.id == id)).cloned() else { return changed };
    let def = behaviors::get(&o.behavior);
    for pd in def.params.iter().filter(|p| p.kind != ParamKind::Map) {
        let mut val = o.params.get(pd.key).cloned().unwrap_or_else(|| pd.default.to_string());
        ui.add_space(2.0);
        if param_field(ui, (id, "blocks"), def.id, pd, &mut val, proj, sh) {
            changed.push((pd.key.to_string(), val));
        }
    }
    changed
}

/// The numbers of the player in the block view: the same as in the Game tab.
pub fn player_card(ui: &mut egui::Ui, proj: &mut Project) -> bool {
    let mut changed = false;
    let s = &mut proj.settings;
    ui.horizontal(|ui| {
        ui.label("Health:");
        changed |= ui.add(egui::Slider::new(&mut s.max_hp, 1..=40)).changed();
        means(ui, &format!("= {}. Everything that hurts or heals counts in these points: 2 points are one heart.", explain::hearts(s.max_hp as f64)));
    });
    ui.horizontal(|ui| {
        ui.label("Speed:");
        changed |= ui.add(egui::Slider::new(&mut s.player_speed, 1.0..=12.0).step_by(0.5)).changed();
        means(ui, "squares per second");
    });
    changed |= player(ui, s);
    ui.horizontal(|ui| {
        changed |= ui.checkbox(&mut s.can_attack, "Can hit with Z").changed();
        ui.add_space(10.0);
        changed |= ui.checkbox(&mut s.can_jump, "Can jump with C").changed();
    });
    changed
}

//! The Game tab: title, start position, player, and sharing your game.

use super::*;

#[derive(Default)]
pub struct GameSettings {}

impl GameSettings {
    pub fn show(&mut self, ctx: &egui::Context, proj: &mut Project, sh: &mut Shared) {
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                ui.set_max_width(640.0);
                let mut changed = false;
                ui.label(RichText::new("⚙ Game settings").strong().size(20.0).color(ACCENT));
                ui.add_space(6.0);

                // --- Title ---
                section(ui, "Title");
                changed |= ui.add(egui::TextEdit::singleline(&mut proj.settings.title).desired_width(300.0).font(egui::TextStyle::Heading)).changed();
                changed |= ui.checkbox(&mut proj.settings.title_screen, "Show a title screen (New Game / Continue)").changed();
                if proj.settings.title_screen {
                    ui.horizontal(|ui| {
                        ui.label("Behind it:");
                        let start = "where the game starts";
                        let cur = if proj.title_place().is_some() { proj.settings.title_place.clone() } else { start.to_string() };
                        egui::ComboBox::from_id_salt("title_place").selected_text(&cur).show_ui(ui, |ui| {
                            for name in std::iter::once(String::new()).chain(proj.places().into_iter().map(|p| p.0)) {
                                let shown = if name.is_empty() { start } else { &name };
                                if ui.selectable_label(cur == shown, shown).clicked() {
                                    proj.settings.title_place = name;
                                    changed = true;
                                }
                            }
                        });
                        tip(ui, "Maps and their spots. Put a spot (Map tab) where the title looks best.");
                    });
                    ui.horizontal(|ui| {
                        ui.label("Music:");
                        let none = "no music";
                        let cur = if proj.settings.title_music.is_empty() { none.to_string() } else { proj.settings.title_music.clone() };
                        egui::ComboBox::from_id_salt("title_music").selected_text(&cur).show_ui(ui, |ui| {
                            for name in std::iter::once(String::new()).chain(proj.songs.iter().map(|s| s.name.clone())) {
                                let shown = if name.is_empty() { none } else { &name };
                                if ui.selectable_label(cur == shown, shown).clicked() {
                                    proj.settings.title_music = name;
                                    changed = true;
                                }
                            }
                        });
                        tip(ui, "Plays while the title is shown. Make songs in the Music tab.");
                    });
                }

                // --- Start ---
                section(ui, "Where the game starts");
                ui.horizontal(|ui| {
                    ui.label("Map:");
                    let mut m = proj.settings.start_map.clone();
                    if map_picker(ui, "start_map", &mut m, proj) {
                        proj.settings.start_map = m;
                        changed = true;
                    }
                    ui.label(format!("at x {}, y {}", proj.settings.start_x, proj.settings.start_y));
                    if ui.button("📍 Pick on map").on_hover_text("Click on the map to choose").clicked() {
                        sh.goto = Some(Goto::PickStart);
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Facing:");
                    for d in Dir::ALL {
                        if ui.selectable_label(proj.settings.start_facing == d, d.arrow()).on_hover_text(d.name()).clicked() {
                            proj.settings.start_facing = d;
                            changed = true;
                        }
                    }
                });

                // --- Story & menus ---
                section(ui, "Opening & menus");
                ui.horizontal(|ui| {
                    ui.label("Opening scene:");
                    let mut v = proj.settings.intro_scene.clone();
                    let names: Vec<String> = proj.scenes.iter().map(|s| s.name.clone()).collect();
                    let label = if v.is_empty() { "(none)".to_string() } else { v.clone() };
                    egui::ComboBox::from_id_salt("intro_scene").selected_text(label).show_ui(ui, |ui| {
                        if ui.selectable_label(v.is_empty(), "(none)").clicked() {
                            v.clear();
                        }
                        for n in &names {
                            if ui.selectable_label(&v == n, format!("🎬 {n}")).clicked() {
                                v = n.clone();
                            }
                        }
                    });
                    if v != proj.settings.intro_scene {
                        proj.settings.intro_scene = v.clone();
                        changed = true;
                    }
                    if let Some(i) = proj.scene_index(&v) {
                        if ui.small_button("✏").on_hover_text("Edit this scene").clicked() {
                            sh.goto = Some(Goto::Scene(i));
                        }
                    } else if ui.small_button("+ New").clicked() {
                        sh.goto = Some(Goto::NewScene);
                    }
                    tip(ui, "Plays when the player starts a new game. Make scenes in the Story tab.");
                });
                ui.horizontal(|ui| {
                    ui.label("Esc menu:");
                    let mut v = proj.settings.pause_screen.clone();
                    if super::story_widgets::screen_picker(ui, "pause_screen", &mut v, proj, sh, "(built-in item menu)") {
                        proj.settings.pause_screen = v;
                        changed = true;
                    }
                    tip(ui, "The menu that opens with Esc / X. Draw your own in the Screens tab.");
                });
                ui.horizontal(|ui| {
                    ui.label("On screen (HUD):");
                    let mut v = proj.settings.hud_screen.clone();
                    if super::story_widgets::screen_picker(ui, "hud_screen", &mut v, proj, sh, "(none)") {
                        proj.settings.hud_screen = v;
                        changed = true;
                    }
                    tip(ui, "Always shown while playing, like a gold counter. Draw it in the Screens tab.");
                });

                // --- Player ---
                section(ui, "Player");
                ui.horizontal(|ui| {
                    ui.label("Looks like:");
                    let mut s = proj.settings.player_sprite.clone();
                    if sprite_picker(ui, "player_sprite", &mut s, proj, &sh.tex, false) {
                        proj.settings.player_sprite = s;
                        changed = true;
                    }
                });
                changed |= self.hero_row(ui, proj, sh);
                ui.label("Walking:");
                changed |= ui.radio_value(&mut proj.settings.movement, MoveStyle::Grid, "Tile by tile (like Pokémon)").changed();
                changed |= ui.radio_value(&mut proj.settings.movement, MoveStyle::Free, "Smooth, any direction (like Zelda)").changed();
                ui.horizontal(|ui| {
                    ui.label("Speed:");
                    changed |= ui.add(egui::Slider::new(&mut proj.settings.player_speed, 2.0..=10.0).step_by(0.5).suffix(" tiles/s")).changed();
                });
                if let Some(si) = proj.sprite_index(&proj.settings.player_sprite) {
                    ui.label("Style:");
                    changed |= style_picker::walks(ui, sh, "player", &proj.sprites[si], &mut proj.settings.walk);
                }
                ui.horizontal(|ui| {
                    if ui.button("🎒 Items").on_hover_text("Swords, armor, food, and what the player starts with").clicked() {
                        sh.goto = Some(Goto::Tab(Tab::Items));
                    }
                    let n: usize = proj.settings.start_items.len();
                    hint(ui, &if n == 0 { "The player starts with nothing.".to_string() } else { format!("The player starts with: {}", proj.settings.start_items.iter().map(|i| if i.count == 1 { i.name.clone() } else { format!("{} {}", i.count, i.name) }).collect::<Vec<_>>().join(", ")) });
                });

                // --- Action ---
                section(ui, "Action (Zelda style)");
                changed |= ui.checkbox(&mut proj.settings.can_attack, "Sword: Z swings it when there's nothing to talk to").on_hover_text("Beat Enemy objects, cut bushes, smash pots").changed();
                if proj.settings.can_attack {
                    ui.horizontal(|ui| {
                        ui.label("    Needs item:");
                        let mut v = proj.settings.attack_item.clone();
                        if item_field(ui, "attack_item", &mut v, proj, &sh.tex) {
                            proj.settings.attack_item = v;
                            changed = true;
                        }
                        tip(ui, "Only for a game without weapons in the Items tab. With a weapon in the hand, Z always swings it.");
                    });
                }
                changed |= ui.checkbox(&mut proj.settings.can_jump, "Jump: C jumps over holes and gaps").changed();
                if proj.settings.can_jump {
                    ui.horizontal(|ui| {
                        ui.label("    Needs item:");
                        let mut v = proj.settings.jump_item.clone();
                        if item_field(ui, "jump_item", &mut v, proj, &sh.tex) {
                            proj.settings.jump_item = v;
                            changed = true;
                        }
                    });
                }
                ui.horizontal(|ui| {
                    if ui.button("📜 Player script").on_hover_text("See and change the code behind the buttons: what Z, C, V and F do, and what happens when the player gets hurt").clicked() {
                        sh.goto = Some(Goto::PlayerScript);
                    }
                    hint(ui, if proj.player_script.trim().is_empty() { "ready-made" } else { "your own code" });
                });
                ui.horizontal(|ui| {
                    ui.label("Falling in a hole costs:");
                    changed |= ui.add(egui::DragValue::new(&mut proj.settings.hole_damage).range(0..=8).suffix(" half hearts")).changed();
                });

                // --- Health ---
                section(ui, "Health");
                changed |= ui.checkbox(&mut proj.settings.show_hearts, "Show the health on the screen").on_hover_text("Scripts can change it: player.health, player.heal(), player.hurt()").changed();
                if proj.settings.show_hearts {
                    ui.horizontal(|ui| {
                        ui.label("    as");
                        changed |= ui.selectable_value(&mut proj.settings.health_as_bar, false, "❤❤❤ hearts").changed();
                        changed |= ui.selectable_value(&mut proj.settings.health_as_bar, true, "a bar").changed();
                    });
                }
                ui.horizontal(|ui| {
                    ui.label("Hearts:");
                    let mut hearts = (proj.settings.max_hp + 1) / 2;
                    if ui.add(egui::DragValue::new(&mut hearts).range(1..=20)).changed() {
                        proj.settings.max_hp = hearts * 2;
                        changed = true;
                    }
                    let s: String = std::iter::repeat('❤').take(hearts.clamp(1, 20) as usize).collect();
                    ui.label(RichText::new(s).color(Color32::from_rgb(240, 80, 90)));
                });

                section(ui, "How strong the player is");
                changed |= super::stats_widgets::player(ui, &mut proj.settings);

                // --- Messages ---
                section(ui, "Messages");
                ui.horizontal(|ui| {
                    ui.label("Text speed:");
                    changed |= ui.add(egui::Slider::new(&mut proj.settings.text_speed, 10.0..=150.0).suffix(" letters/s")).changed();
                });
                changed |= ui.checkbox(&mut proj.settings.show_names, "Show who is talking").changed();

                // --- Advanced ---
                if sh.advanced {
                    section(ui, "Advanced");
                    ui.horizontal(|ui| {
                        ui.label("Screen size (tiles):");
                        changed |= ui.add(egui::DragValue::new(&mut proj.settings.screen_w).range(6..=32)).changed();
                        ui.label("×");
                        changed |= ui.add(egui::DragValue::new(&mut proj.settings.screen_h).range(5..=24)).changed();
                    });
                    ui.horizontal(|ui| {
                        if ui.small_button("Game Boy 10×9").clicked() {
                            proj.settings.screen_w = 10;
                            proj.settings.screen_h = 9;
                            changed = true;
                        }
                        if ui.small_button("Wide 16×9").clicked() {
                            proj.settings.screen_w = 16;
                            proj.settings.screen_h = 9;
                            changed = true;
                        }
                        if ui.small_button("Big 20×15").clicked() {
                            proj.settings.screen_w = 20;
                            proj.settings.screen_h = 15;
                            changed = true;
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label("Message box colors:");
                        for (label, c) in [("Box", &mut proj.settings.dialog_bg), ("Text", &mut proj.settings.dialog_fg), ("Border", &mut proj.settings.dialog_border)] {
                            let mut col = c32(*c);
                            if ui.color_edit_button_srgba(&mut col).on_hover_text(label).changed() {
                                *c = from_c32(col);
                                changed = true;
                            }
                        }
                    });
                    let gl = proj.game_script.lines().count();
                    ui.horizontal(|ui| {
                        if ui.button("📜 Game script").on_hover_text("Code that runs when a new game starts, and functions shared by all scripts").clicked() {
                            sh.goto = Some(Goto::GameScript);
                        }
                        hint(ui, &format!("{gl} lines"));
                    });
                }

                // --- Controls ---
                section(ui, "Controls");
                changed |= controls(ui, proj);

                // --- Share ---
                ui.add_space(8.0);
                ui.separator();
                section(ui, "Share your game");
                hint(ui, "Your whole game in one file. Nobody needs PixelQuest to play it.");
                ui.horizontal(|ui| {
                    ui.label("Icon:");
                    let mut icon = if proj.settings.icon_sprite.is_empty() { proj.settings.player_sprite.clone() } else { proj.settings.icon_sprite.clone() };
                    if sprite_picker(ui, "icon_sprite", &mut icon, proj, &sh.tex, false) {
                        proj.settings.icon_sprite = icon;
                        changed = true;
                    }
                    tip(ui, "The picture shown for your game's file and window.");
                });
                use super::import_export::{IoReq, GAME_EXT};
                egui::Grid::new("share").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                    let rows = [
                        (format!("📦 Program (.{GAME_EXT})"), if cfg!(target_os = "macos") { "For this Mac. Double-click it to play." } else { "For Windows. Double-click it to play." }, IoReq::BuildGame),
                        ("🌐 Website".into(), "Plays in every browser, also on phones. You get the page (double-click it to try) and a zip: upload that to itch.io or any other web space.", IoReq::BuildSite),
                        ("📱 Android app (.apk)".into(), "Copy it to the phone, tap it, and allow \"unknown apps\" once. It is an app like any other, just not from the Play Store.", IoReq::BuildAndroid),
                        ("🍏 iPhone app".into(), "Apple needs a Mac for this: you get an Xcode project with the steps in it. Without a Mac: open the website on the iPhone, then Share, \"Add to Home Screen\".", IoReq::BuildIos),
                    ];
                    for (label, help, req) in rows {
                        if ui.add(egui::Button::new(RichText::new(label).strong().size(15.0)).min_size(egui::vec2(170.0, 28.0))).clicked() {
                            sh.io_req = Some(req);
                        }
                        ui.vertical(|ui| {
                            ui.set_max_width(430.0);
                            hint(ui, help);
                        });
                        ui.end_row();
                    }
                });
                if let Some(b) = &sh.last_build {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("✔ {}  ({:.1} MB)", b.path.display(), b.bytes as f64 / 1_048_576.0)).color(Color32::from_rgb(120, 220, 130)));
                        if ui.small_button("📂 Show in folder").clicked() {
                            crate::filedlg::show_in_folder(&b.path);
                        }
                    });
                    if !b.icon {
                        hint(ui, "(The icon could not be added, but the game works.)");
                    }
                }
                ui.add_space(6.0);
                hint(ui, &format!("Your projects are saved in {}", projects_dir(&sh.base_dir).display()));

                if changed {
                    sh.changed();
                }
            });
        });
    }
}

impl GameSettings {
    /// The people of the texture pack: click one and the player looks like that.
    fn hero_row(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) -> bool {
        let pack = crate::pack::get();
        let tex = sh.pack_texture(ui.ctx());
        let (tw, th) = (pack.img.w as f32, pack.img.h as f32);
        let mut changed = false;
        hint(ui, "Or pick somebody from the texture pack:");
        for group in ["Heroes", "People"] {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
                ui.add_sized(vec2(56.0, 30.0), egui::Label::new(group));
                for (i, p) in pack.pieces.iter().enumerate().filter(|(_, p)| p.kind == "person" && p.group == group) {
                    let (r, resp) = ui.allocate_exact_size(vec2(40.0, 40.0), egui::Sense::click());
                    ui.painter().rect_filled(r, 3.0, if resp.hovered() { Color32::from_rgb(98, 150, 84) } else { Color32::from_rgb(82, 128, 72) });
                    let (x, y, w, h) = (p.at[0].0 as f32 * 16.0, p.at[0].1 as f32 * 16.0, p.w as f32 * 16.0, p.h as f32 * 16.0);
                    let uv = egui::Rect::from_min_max(egui::pos2(x / tw, y / th), egui::pos2((x + w) / tw, (y + h) / th));
                    // everybody in the same scale, standing on the same line
                    let pic = egui::Rect::from_min_max(egui::pos2(r.center().x - w * 0.6, r.bottom() - 1.0 - h * 1.2), egui::pos2(r.center().x + w * 0.6, r.bottom() - 1.0));
                    ui.painter().with_clip_rect(r.intersect(ui.clip_rect())).image(tex, pic, uv, Color32::WHITE);
                    if proj.settings.player_sprite == p.name {
                        ui.painter().rect_stroke(r, 3.0, egui::Stroke::new(2.0, ACCENT));
                    }
                    if resp.on_hover_text(&p.name).clicked() {
                        proj.settings.player_sprite = crate::pack::sprite(proj, i);
                        changed = true;
                    }
                }
            });
        }
        changed
    }
}

/// What the buttons do, and the picture of a phone on which its buttons can be moved.
fn controls(ui: &mut egui::Ui, proj: &mut Project) -> bool {
    let mut changed = false;
    egui::CollapsingHeader::new("Keyboard and gamepad").id_salt("controls_help").default_open(false).show(ui, |ui| {
        hint(ui, "Gamepads work right away: Xbox, PlayStation, Switch and most others, in every kind of finished game.");
        egui::Grid::new("controls").num_columns(3).striped(true).spacing([16.0, 4.0]).show(ui, |ui| {
            for h in ["Gamepad", "Keyboard", ""] {
                ui.label(RichText::new(h).strong());
            }
            ui.end_row();
            for (pad, key, what) in super::gamepad::BUTTONS {
                ui.label(pad);
                ui.label(key);
                ui.label(what);
                ui.end_row();
            }
        });
    });
    ui.label("Buttons on phones and tablets:");
    hint(ui, "Drag the buttons to where they should be. Held upright, they are below the picture of the game.");
    let mut all = proj.touch_all();
    let pick = egui::Id::new("touch_pick");
    let mut sel: usize = ui.data(|d| d.get_temp(pick)).unwrap_or(1);
    let size = egui::vec2(400.0, 190.0);
    let (r, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let u = r.height() / 100.0;
    let p = ui.painter_at(r);
    p.rect(r, 16.0, Color32::from_rgb(30, 32, 44), egui::Stroke::new(3.0, Color32::from_rgb(90, 96, 120)));
    let g = proj.settings.screen_w as f32 / proj.settings.screen_h.max(1) as f32;
    let game = egui::Rect::from_center_size(r.center(), egui::vec2((r.height() - 10.0) * g, r.height() - 10.0));
    p.rect_filled(game, 2.0, Color32::from_rgb(70, 110, 84));
    p.text(game.center(), egui::Align2::CENTER_CENTER, "your game", egui::FontId::proportional(13.0), Color32::from_white_alpha(120));
    for i in 0..all.len() {
        let t = &mut all[i];
        let at = egui::pos2(if t.right { r.right() - t.x * u } else { r.left() + t.x * u }, r.bottom() - t.y * u);
        let half = t.size * u / 2.0;
        let resp = ui.interact(egui::Rect::from_center_size(at, egui::Vec2::splat(half * 2.0)), pick.with(&t.key), egui::Sense::click_and_drag());
        if resp.clicked() || resp.drag_started() {
            sel = i;
        }
        if resp.dragged() {
            let to = at + resp.drag_delta();
            let to = egui::pos2(to.x.clamp(r.left() + half, r.right() - half), to.y.clamp(r.top() + half, r.bottom() - half));
            t.right = to.x > r.center().x;
            t.x = if t.right { r.right() - to.x } else { to.x - r.left() } / u;
            t.y = (r.bottom() - to.y) / u;
            changed = true;
        }
        let a = if t.hidden { 26 } else { 60 };
        let line = if i == sel { egui::Stroke::new(2.0, ACCENT) } else { egui::Stroke::new(1.5, Color32::from_white_alpha(if t.hidden { 50 } else { 130 })) };
        p.circle(at, half, Color32::from_white_alpha(a), line);
        if t.key == "stick" {
            p.circle_filled(at, half * 0.42, Color32::from_white_alpha(a + 40));
        } else {
            p.text(at, egui::Align2::CENTER_CENTER, &t.label, egui::FontId::proportional((half * 0.8).min(half * 2.4 / t.label.chars().count().max(1) as f32)), Color32::from_white_alpha(if t.hidden { 70 } else { 230 }));
        }
    }
    ui.data_mut(|d| d.insert_temp(pick, sel));
    if let Some(t) = all.get_mut(sel) {
        ui.horizontal(|ui| {
            let does = match t.key.as_str() {
                "stick" => "walks",
                "a" => "does what Z does: talk, use, hit",
                "b" => "does what X does: menu, back",
                "c" => "does what C does: jump",
                "v" => "does what V does: use the item again",
                _ => "does what F does: your own move",
            };
            if t.key != "stick" {
                ui.label("Its name:");
                changed |= ui.add(egui::TextEdit::singleline(&mut t.label).desired_width(60.0)).changed();
            }
            ui.label("Size:");
            changed |= ui.add(egui::Slider::new(&mut t.size, 8.0..=50.0).show_value(false)).changed();
            let mut on = !t.hidden;
            if ui.checkbox(&mut on, "Show it").changed() {
                t.hidden = !on;
                changed = true;
            }
            hint(ui, &format!("It {does}."));
        });
    }
    if changed {
        proj.settings.touch = all;
    }
    if !proj.settings.touch.is_empty() && ui.button("↺ The usual buttons").clicked() {
        proj.settings.touch.clear();
        changed = true;
    }
    changed
}

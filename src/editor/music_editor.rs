//! A small FL-Studio-like music maker: tracks + piano roll.

use super::*;
use eframe::egui::{Key, PointerButton, Pos2, Sense, Stroke};

const LOW: u8 = 24; // C1
const HIGH: u8 = 107; // B7
const KEYS_W: f32 = 56.0;
const RULER_H: f32 = 20.0;

const NOTE_NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

pub fn note_name(p: u8) -> String {
    format!("{}{}", NOTE_NAMES[(p % 12) as usize], (p / 12) as i32 - 1)
}
fn is_black(p: u8) -> bool {
    matches!(p % 12, 1 | 3 | 6 | 8 | 10)
}

const TRACK_COLORS: [Color32; 8] = [
    Color32::from_rgb(255, 196, 64),
    Color32::from_rgb(110, 200, 255),
    Color32::from_rgb(140, 230, 120),
    Color32::from_rgb(255, 120, 150),
    Color32::from_rgb(200, 150, 255),
    Color32::from_rgb(255, 160, 90),
    Color32::from_rgb(100, 230, 210),
    Color32::from_rgb(230, 230, 230),
];

#[derive(Clone, Copy)]
enum DragKind {
    Move { grab_step: i32, grab_pitch: i32, orig_step: u32, orig_pitch: u8 },
    Resize { orig_len: u32, grab_step: i32 },
    Erase,
}

pub struct MusicEditor {
    cur: usize,
    track: usize,
    note_len: u32,
    playing: bool,
    cell_w: f32,
    drag: Option<(usize, DragKind)>,
    undo: Vec<(usize, Song)>,
    redo: Vec<(usize, Song)>,
    rename: String,
    rename_for: Option<usize>,
    scroll_to: Option<f32>,
    view_for: Option<(usize, usize)>,
    confirm_delete: bool,
    last_preview: Option<(u32, u8)>,
    /// Waveform of the current song's recorded audio: (which clip, min/max per column).
    peaks: Option<(usize, Vec<(f32, f32)>)>,
}

impl Default for MusicEditor {
    fn default() -> Self {
        MusicEditor {
            cur: 0,
            track: 0,
            note_len: 2,
            playing: false,
            cell_w: 16.0,
            drag: None,
            undo: vec![],
            redo: vec![],
            rename: String::new(),
            rename_for: None,
            scroll_to: None,
            view_for: None,
            confirm_delete: false,
            last_preview: None,
            peaks: None,
        }
    }
}

impl MusicEditor {
    /// Show this song.
    pub fn select(&mut self, i: usize, audio: &Audio) {
        self.stop(audio);
        self.cur = i;
        self.track = 0;
        self.view_for = None;
    }

    pub fn current(&self) -> usize {
        self.cur
    }

    pub fn stop(&mut self, audio: &Audio) {
        if self.playing {
            audio.stop_song();
            self.playing = false;
        }
    }

    fn push_undo(&mut self, proj: &Project) {
        if let Some(s) = proj.songs.get(self.cur) {
            self.undo.push((self.cur, s.clone()));
            if self.undo.len() > 40 {
                self.undo.remove(0);
            }
            self.redo.clear();
        }
    }

    fn swap(proj: &mut Project, from: &mut Vec<(usize, Song)>, to: &mut Vec<(usize, Song)>) -> Option<usize> {
        let (i, s) = from.pop()?;
        let slot = proj.songs.get_mut(i)?;
        let old = std::mem::replace(slot, s);
        to.push((i, old));
        Some(i)
    }

    pub fn show(&mut self, ctx: &egui::Context, proj: &mut Project, sh: &mut Shared) {
        if proj.songs.is_empty() {
            proj.songs.push(Song::default());
        }
        if self.cur >= proj.songs.len() {
            self.cur = 0;
        }
        if self.track >= proj.songs[self.cur].tracks.len() {
            self.track = 0;
        }
        if self.rename_for != Some(self.cur) {
            self.rename = proj.songs[self.cur].name.clone();
            self.rename_for = Some(self.cur);
        }
        let mut changed = false;

        if !ctx.wants_keyboard_input() {
            let (undo, redo, space) = ctx.input_mut(|i| {
                let redo = i.consume_key(egui::Modifiers::COMMAND, Key::Y) || i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, Key::Z);
                let undo = i.consume_key(egui::Modifiers::COMMAND, Key::Z);
                (undo, redo, i.key_pressed(Key::Space))
            });
            if undo {
                if let Some(i) = Self::swap(proj, &mut self.undo, &mut self.redo) {
                    self.cur = i;
                    changed = true;
                }
            }
            if redo {
                if let Some(i) = Self::swap(proj, &mut self.redo, &mut self.undo) {
                    self.cur = i;
                    changed = true;
                }
            }
            if space {
                self.toggle_play(proj, sh);
            }
        }

        egui::SidePanel::left("mus_left").resizable(true).default_width(220.0).width_range(190.0..=340.0).show(ctx, |ui| {
            changed |= self.song_panel(ui, proj, sh);
        });
        egui::TopBottomPanel::top("mus_tracks").resizable(false).show(ctx, |ui| {
            changed |= self.transport(ui, proj, sh);
            ui.separator();
            changed |= self.tracks(ui, proj, sh);
            ui.add_space(2.0);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            changed |= self.piano_roll(ui, proj, sh);
        });

        if changed {
            sh.changed();
            if self.playing {
                sh.audio.update_song(&proj.songs[self.cur]);
            }
        }
        if self.playing {
            ctx.request_repaint();
        }

        if self.confirm_delete {
            let mut close = false;
            egui::Window::new("Delete song?").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                ui.label(format!("Delete \"{}\"?", proj.songs[self.cur].name));
                ui.horizontal(|ui| {
                    if ui.button("🗑 Delete").clicked() {
                        self.stop(&sh.audio);
                        let name = proj.songs[self.cur].name.clone();
                        proj.songs.remove(self.cur);
                        proj.rename_song(&name, "");
                        self.cur = 0;
                        self.undo.clear();
                        self.redo.clear();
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

    fn toggle_play(&mut self, proj: &Project, sh: &mut Shared) {
        if self.playing {
            self.stop(&sh.audio);
        } else {
            sh.audio.play_song(&proj.songs[self.cur], true);
            self.playing = true;
        }
    }

    fn song_panel(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) -> bool {
        let mut changed = false;
        section(ui, "Songs");
        let mut pick = None;
        for (i, s) in proj.songs.iter().enumerate() {
            let used: Vec<&str> = proj.maps.iter().filter(|m| m.music == s.name).map(|m| m.name.as_str()).collect();
            let r = ui.selectable_label(i == self.cur, format!("🎵 {}", s.name));
            let r = if used.is_empty() { r.on_hover_text("Not used on any map yet") } else { r.on_hover_text(format!("Plays on: {}", used.join(", "))) };
            if r.clicked() {
                pick = Some(i);
            }
        }
        if let Some(i) = pick {
            if i != self.cur {
                self.stop(&sh.audio);
                self.cur = i;
                self.track = 0;
            }
        }
        ui.horizontal(|ui| {
            if ui.button("+ New song").clicked() {
                self.stop(&sh.audio);
                let name = Project::unique_name(proj.songs.iter().map(|s| s.name.clone()), "New Song");
                proj.songs.push(Song { name, ..Default::default() });
                self.cur = proj.songs.len() - 1;
                self.track = 0;
                changed = true;
            }
            if ui.button("📑 Copy").clicked() {
                self.stop(&sh.audio);
                let mut s = proj.songs[self.cur].clone();
                s.name = Project::unique_name(proj.songs.iter().map(|s| s.name.clone()), &s.name);
                proj.songs.push(s);
                self.cur = proj.songs.len() - 1;
                changed = true;
            }
        });
        ui.horizontal(|ui| {
            if ui.button("📥 Import").on_hover_text("MIDI files become notes you can edit.\nWAV, MP3, OGG and FLAC play as recorded audio.").clicked() {
                sh.io_req = Some(super::import_export::IoReq::ImportMusic);
            }
            if ui.button("💾 Save as MIDI").on_hover_text("Open your song in other music programs").clicked() {
                sh.io_req = Some(super::import_export::IoReq::ExportSongMidi(self.cur));
            }
        });
        ui.separator();
        section(ui, "Song");
        ui.horizontal(|ui| {
            ui.label("Name:");
            let r = ui.add(egui::TextEdit::singleline(&mut self.rename).desired_width(130.0));
            if r.lost_focus() {
                let new = self.rename.trim().to_string();
                let old = proj.songs[self.cur].name.clone();
                if !new.is_empty() && new != old && proj.song_index(&new).is_none() {
                    proj.rename_song(&old, &new);
                    proj.songs[self.cur].name = new;
                    changed = true;
                } else {
                    self.rename = old;
                }
            }
        });
        let song = &mut proj.songs[self.cur];
        ui.horizontal(|ui| {
            ui.label("Speed:");
            changed |= ui.add(egui::DragValue::new(&mut song.bpm).range(40.0..=260.0).speed(0.5).suffix(" bpm")).changed();
            tip(ui, "Beats per minute. 90 = relaxed, 120 = normal, 150 = exciting.");
        });
        let mut bars = (song.length / 16).max(1);
        ui.horizontal(|ui| {
            ui.label("Length:");
            if ui.add(egui::DragValue::new(&mut bars).range(1..=256).suffix(" bars")).changed() {
                song.length = bars * 16;
                changed = true;
            }
        });
        ui.horizontal(|ui| {
            ui.label("Echo:");
            let room = |v: f64| if v < 0.02 { "none" } else if v < 0.35 { "a room" } else if v < 0.7 { "a hall" } else { "a great hall" };
            changed |= ui.add(egui::Slider::new(&mut song.echo, 0.0..=1.0).custom_formatter(move |v, _| room(v).to_string())).changed();
            tip(ui, "Where the music is played. None sounds like an old console, a great hall like an orchestra in a castle.");
        });
        ui.add_space(6.0);
        if ui.button("🗑 Delete song").clicked() {
            self.confirm_delete = true;
        }
        ui.add_space(10.0);
        ui.separator();
        section(ui, "How to");
        hint(ui, "• Click the grid to add a note.");
        hint(ui, "• Drag a note to move it, drag its right edge to make it longer.");
        hint(ui, "• Right-click (or right-drag) to delete.");
        hint(ui, "• Space plays / stops. Click the keys on the left to hear them.");
        hint(ui, "• Pick a song for each map in the Map tab.");
        changed
    }

    fn transport(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            let (label, col) = if self.playing { ("■ Stop", Color32::from_rgb(230, 110, 100)) } else { ("▶ Play", Color32::from_rgb(110, 210, 120)) };
            if ui.add(egui::Button::new(RichText::new(label).strong().color(Color32::BLACK)).fill(col)).on_hover_text("Space").clicked() {
                self.toggle_play(proj, sh);
            }
            if self.playing {
                if let Some(st) = sh.audio.current_step() {
                    ui.label(RichText::new(format!("bar {}  beat {}", st / 16 + 1, (st % 16) / 4 + 1)).monospace());
                }
            }
            ui.separator();
            ui.label("New notes:");
            for (len, label) in [(1u32, "1/16"), (2, "1/8"), (4, "1/4"), (8, "1/2"), (16, "whole")] {
                ui.selectable_value(&mut self.note_len, len, label);
            }
            ui.separator();
            ui.label("Zoom:");
            ui.add(egui::Slider::new(&mut self.cell_w, 8.0..=32.0).show_value(false));
            ui.separator();
            if ui.add_enabled(!self.undo.is_empty(), egui::Button::new("↩")).on_hover_text(format!("Undo ({CTRL}+Z)")).clicked() {
                if let Some(i) = Self::swap(proj, &mut self.undo, &mut self.redo) {
                    self.cur = i;
                    changed = true;
                }
            }
            if ui.add_enabled(!self.redo.is_empty(), egui::Button::new("↪")).on_hover_text(format!("Redo ({CTRL}+Y)")).clicked() {
                if let Some(i) = Self::swap(proj, &mut self.redo, &mut self.undo) {
                    self.cur = i;
                    changed = true;
                }
            }
        });
        changed
    }

    /// The recorded-audio row: waveform, volume, remove.
    fn audio_row(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) -> bool {
        let mut changed = false;
        let cur = self.cur;
        let Some(clip) = proj.songs[cur].audio.clone() else { return false };
        let id = std::sync::Arc::as_ptr(&clip.samples) as usize;
        if self.peaks.as_ref().map(|p| p.0) != Some(id) {
            let cols = 600;
            let n = clip.samples.len().max(1);
            let mut v = Vec::with_capacity(cols);
            for c in 0..cols {
                let (a, b) = (c * n / cols, ((c + 1) * n / cols).max(c * n / cols + 1).min(n));
                let (mut lo, mut hi) = (0i16, 0i16);
                for &s in &clip.samples[a..b] {
                    lo = lo.min(s);
                    hi = hi.max(s);
                }
                v.push((lo as f32 / 32768.0, hi as f32 / 32768.0));
            }
            self.peaks = Some((id, v));
        }
        ui.horizontal(|ui| {
            let secs = clip.seconds() as u32;
            ui.label(RichText::new(format!("🔊 Recorded audio  {}:{:02}", secs / 60, secs % 60)).strong());
            let (rect, _) = ui.allocate_exact_size(vec2(360.0, 26.0), Sense::hover());
            let p = ui.painter_at(rect);
            p.rect_filled(rect, 3.0, Color32::from_rgb(22, 24, 32));
            if let Some((_, peaks)) = &self.peaks {
                let n = peaks.len() as f32;
                for (i, (lo, hi)) in peaks.iter().enumerate() {
                    let x = rect.min.x + i as f32 / n * rect.width();
                    let y0 = rect.center().y - hi * rect.height() * 0.5;
                    let y1 = rect.center().y - lo * rect.height() * 0.5;
                    p.line_segment([pos2(x, y0), pos2(x, y1.max(y0 + 1.0))], Stroke::new(1.0, Color32::from_rgb(110, 200, 255)));
                }
            }
            if self.playing {
                if let Some(st) = sh.audio.current_step() {
                    let song = &proj.songs[cur];
                    let t = st as f32 * 15.0 / song.bpm.max(1.0);
                    let x = rect.min.x + (t / clip.seconds().max(0.01)).min(1.0) * rect.width();
                    p.line_segment([pos2(x, rect.min.y), pos2(x, rect.max.y)], Stroke::new(2.0, Color32::WHITE));
                }
            }
            ui.label("🔊");
            changed |= ui.add(egui::Slider::new(&mut proj.songs[cur].audio_volume, 0.0..=1.5).show_value(false)).changed();
            if ui.button("🗑 Remove audio").on_hover_text("Keep only the notes").clicked() {
                self.push_undo(proj);
                proj.songs[cur].audio = None;
                changed = true;
            }
        });
        hint(ui, "Notes you add below play on top of the recorded audio.");
        ui.separator();
        changed
    }

    fn tracks(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) -> bool {
        let mut changed = self.audio_row(ui, proj, sh);
        let mut remove = None;
        let adv = sh.advanced;
        let ntracks = proj.songs[self.cur].tracks.len();
        let song = &mut proj.songs[self.cur];
        egui::Grid::new("tracks_grid").num_columns(6).spacing(vec2(8.0, 3.0)).show(ui, |ui| {
            for (ti, t) in song.tracks.iter_mut().enumerate() {
                let col = TRACK_COLORS[ti % TRACK_COLORS.len()];
                let sel = ti == self.track;
                let name = RichText::new(format!("⏺ {}", t.name)).color(if t.muted { Color32::GRAY } else { col });
                if ui.selectable_label(sel, if sel { name.strong() } else { name }).on_hover_text("Edit this track's notes").clicked() {
                    self.track = ti;
                }
                egui::ComboBox::from_id_salt(("inst", ti)).width(165.0).height(420.0).selected_text(t.inst.label()).show_ui(ui, |ui| {
                    for (group, list) in [("Orchestra", &Instrument::ORCHESTRA[..]), ("Old console", &Instrument::RETRO[..])] {
                        ui.label(RichText::new(group).weak());
                        for inst in list {
                            changed |= ui.selectable_value(&mut t.inst, *inst, inst.label()).changed();
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("🔊");
                    changed |= ui.add(egui::Slider::new(&mut t.volume, 0.0..=1.0).show_value(false)).on_hover_text("How loud").changed();
                    ui.spacing_mut().slider_width = 50.0;
                    ui.label("L");
                    let r = ui.add(egui::Slider::new(&mut t.pan, -1.0..=1.0).show_value(false)).on_hover_text("Where it sits: left, in the middle or right.\nDouble-click: in the middle.");
                    changed |= r.changed();
                    if r.double_clicked() {
                        t.pan = 0.0;
                        changed = true;
                    }
                    ui.label("R");
                });
                let mute_label = if t.muted { "🔇 Muted" } else { "Mute" };
                changed |= ui.toggle_value(&mut t.muted, mute_label).changed();
                if adv {
                    ui.horizontal(|ui| {
                        ui.label("Attack");
                        changed |= ui.add(egui::DragValue::new(&mut t.attack).range(0.0..=1.0).speed(0.002).max_decimals(3)).changed();
                        ui.label("Release");
                        changed |= ui.add(egui::DragValue::new(&mut t.release).range(0.0..=2.0).speed(0.005).max_decimals(3)).changed();
                    });
                    ui.horizontal(|ui| {
                        changed |= ui.add(egui::TextEdit::singleline(&mut t.name).desired_width(80.0)).changed();
                        if ntracks > 1 && ui.small_button("🗑").on_hover_text("Remove track").clicked() {
                            remove = Some(ti);
                        }
                    });
                } else {
                    ui.label(RichText::new(format!("{} notes", t.notes.len())).weak());
                    ui.label("");
                }
                ui.end_row();
            }
        });
        if let Some(ti) = remove {
            self.push_undo(proj);
            proj.songs[self.cur].tracks.remove(ti);
            self.track = 0;
            changed = true;
        }
        let song = &mut proj.songs[self.cur];
        if song.tracks.len() < 8 && ui.small_button("+ Add track").clicked() {
            let n = song.tracks.len();
            song.tracks.push(Track { name: format!("Track {}", n + 1), ..Default::default() });
            self.track = n;
            changed = true;
        }
        changed
    }

    fn piano_roll(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) -> bool {
        let mut changed = false;
        let cur = self.cur;
        let ti = self.track;
        let drums = proj.songs[cur].tracks[ti].inst == Instrument::Drums;
        let rows: Vec<u8> = if drums { (0..DRUM_NAMES.len() as u8).collect() } else { (LOW..=HIGH).rev().collect() };
        let row_h = if drums { 26.0 } else { 14.0 };
        let length = proj.songs[cur].length.max(16);
        let cw = self.cell_w;
        let content = vec2(KEYS_W + length as f32 * cw + 20.0, RULER_H + rows.len() as f32 * row_h);

        // When switching songs/tracks, scroll to where the notes are.
        if self.view_for != Some((cur, ti)) {
            self.view_for = Some((cur, ti));
            let t = &proj.songs[cur].tracks[ti];
            let center = if drums || t.notes.is_empty() {
                if drums { 0.0 } else { (HIGH - 67) as f32 }
            } else {
                let avg = t.notes.iter().map(|n| n.pitch as f32).sum::<f32>() / t.notes.len() as f32;
                HIGH as f32 - avg
            };
            self.scroll_to = Some((center * row_h - 150.0).max(0.0));
        }

        let mut area = egui::ScrollArea::both().id_salt(("roll", cur, ti)).auto_shrink([false, false]);
        if let Some(y) = self.scroll_to.take() {
            area = area.vertical_scroll_offset(y);
        }
        let play_step = if self.playing { sh.audio.current_step() } else { None };
        area.show(ui, |ui| {
            let (rect, resp) = ui.allocate_exact_size(content, Sense::click_and_drag());
            let clip = ui.clip_rect();
            let painter = ui.painter_at(clip);
            let grid_min = rect.min + vec2(KEYS_W, RULER_H);
            let row_of = |y: f32| -> Option<usize> {
                let r = ((y - grid_min.y) / row_h).floor();
                if r < 0.0 || r as usize >= rows.len() {
                    None
                } else {
                    Some(r as usize)
                }
            };
            let step_of = |x: f32| -> i32 { ((x - grid_min.x) / cw).floor() as i32 };

            // Visible range
            let r0 = (((clip.min.y - grid_min.y) / row_h).floor().max(0.0)) as usize;
            let r1 = ((((clip.max.y - grid_min.y) / row_h).ceil()).max(0.0) as usize).min(rows.len());
            let s0 = ((clip.min.x - grid_min.x) / cw).floor().max(0.0) as u32;
            let s1 = (((clip.max.x - grid_min.x) / cw).ceil().max(0.0) as u32).min(length);

            // Row backgrounds
            for ri in r0..r1 {
                let y = grid_min.y + ri as f32 * row_h;
                let p = rows[ri];
                let col = if drums {
                    if ri % 2 == 0 { Color32::from_rgb(36, 38, 48) } else { Color32::from_rgb(31, 33, 42) }
                } else if is_black(p) {
                    Color32::from_rgb(28, 30, 38)
                } else {
                    Color32::from_rgb(38, 40, 50)
                };
                painter.rect_filled(Rect::from_min_size(pos2(grid_min.x, y), vec2(length as f32 * cw, row_h)), 0.0, col);
                if !drums && p % 12 == 0 {
                    painter.line_segment([pos2(grid_min.x, y + row_h), pos2(grid_min.x + length as f32 * cw, y + row_h)], Stroke::new(1.0, Color32::from_gray(70)));
                }
            }
            // Step lines
            for s in s0..=s1 {
                let x = grid_min.x + s as f32 * cw;
                let (w, c) = if s % 16 == 0 { (1.5, 110) } else if s % 4 == 0 { (1.0, 70) } else { (1.0, 45) };
                painter.line_segment([pos2(x, grid_min.y), pos2(x, rect.max.y)], Stroke::new(w, Color32::from_gray(c)));
            }

            // Ghost notes from other melodic tracks
            let song = &proj.songs[cur];
            if !drums {
                for (oi, t) in song.tracks.iter().enumerate() {
                    if oi == ti || t.inst == Instrument::Drums {
                        continue;
                    }
                    let col = TRACK_COLORS[oi % TRACK_COLORS.len()].gamma_multiply(0.25);
                    for n in &t.notes {
                        if n.pitch < LOW || n.pitch > HIGH || n.step + n.len < s0 || n.step > s1 {
                            continue;
                        }
                        let ri = (HIGH - n.pitch) as f32;
                        let r = Rect::from_min_size(pos2(grid_min.x + n.step as f32 * cw, grid_min.y + ri * row_h), vec2(n.len as f32 * cw, row_h));
                        painter.rect_stroke(r.shrink(1.0), 2.0, Stroke::new(1.0, col));
                    }
                }
            }
            // This track's notes
            let col = TRACK_COLORS[ti % TRACK_COLORS.len()];
            let track = &song.tracks[ti];
            let note_rect = |n: &Note| -> Option<Rect> {
                let ri = if drums { n.pitch as usize } else { (HIGH as i32 - n.pitch as i32) as usize };
                if !drums && (n.pitch < LOW || n.pitch > HIGH) || ri >= rows.len() {
                    return None;
                }
                Some(Rect::from_min_size(pos2(grid_min.x + n.step as f32 * cw, grid_min.y + ri as f32 * row_h), vec2(n.len.max(1) as f32 * cw, row_h)))
            };
            for n in &track.notes {
                if n.step + n.len < s0 || n.step > s1 {
                    continue;
                }
                if let Some(r) = note_rect(n) {
                    let playing_now = play_step.map(|s| s >= n.step && s < n.step + n.len).unwrap_or(false);
                    let fill = if playing_now { Color32::WHITE } else if track.muted { col.gamma_multiply(0.4) } else { col };
                    painter.rect_filled(r.shrink2(vec2(0.5, 1.0)), 3.0, fill);
                    painter.rect_stroke(r.shrink2(vec2(0.5, 1.0)), 3.0, Stroke::new(1.0, Color32::from_black_alpha(120)));
                    if r.width() > 14.0 {
                        let handle = Rect::from_min_max(pos2(r.max.x - 4.0, r.min.y + 3.0), pos2(r.max.x - 2.0, r.max.y - 3.0));
                        painter.rect_filled(handle, 1.0, Color32::from_black_alpha(90));
                    }
                }
            }
            if song.length < length {
                // nothing: length is at least one bar
            }

            // Playhead
            if let Some(st) = play_step {
                let x = grid_min.x + st as f32 * cw;
                painter.line_segment([pos2(x, rect.min.y), pos2(x, rect.max.y)], Stroke::new(2.0, Color32::from_rgb(255, 255, 255)));
            }

            // Sticky ruler (top)
            let ruler = Rect::from_min_size(pos2(clip.min.x, clip.min.y), vec2(clip.width(), RULER_H));
            painter.rect_filled(ruler, 0.0, Color32::from_rgb(24, 25, 32));
            let bar_from = s0 / 16;
            let bar_to = s1.div_ceil(16);
            for b in bar_from..bar_to {
                let x = grid_min.x + (b * 16) as f32 * cw;
                painter.text(pos2(x + 3.0, clip.min.y + 3.0), egui::Align2::LEFT_TOP, format!("{}", b + 1), egui::FontId::proportional(12.0), Color32::from_gray(170));
                painter.line_segment([pos2(x, clip.min.y), pos2(x, clip.min.y + RULER_H)], Stroke::new(1.0, Color32::from_gray(110)));
            }
            // Sticky keys (left)
            let keys = Rect::from_min_size(pos2(clip.min.x, grid_min.y.max(clip.min.y + RULER_H)), vec2(KEYS_W, clip.height()));
            painter.rect_filled(keys, 0.0, Color32::from_rgb(24, 25, 32));
            for ri in r0..r1 {
                let y = grid_min.y + ri as f32 * row_h;
                if y + row_h < clip.min.y + RULER_H {
                    continue;
                }
                let p = rows[ri];
                let kr = Rect::from_min_size(pos2(clip.min.x, y), vec2(KEYS_W - 2.0, row_h - 1.0));
                if drums {
                    painter.rect_filled(kr, 2.0, Color32::from_rgb(60, 62, 76));
                    painter.text(kr.left_center() + vec2(3.0, 0.0), egui::Align2::LEFT_CENTER, DRUM_NAMES[p as usize], egui::FontId::proportional(if DRUM_NAMES[p as usize].len() > 8 { 9.5 } else { 12.0 }), Color32::WHITE);
                } else {
                    let black = is_black(p);
                    let kr = if black { Rect::from_min_size(kr.min, vec2(kr.width() * 0.62, kr.height())) } else { kr };
                    painter.rect_filled(kr, 1.0, if black { Color32::from_rgb(62, 62, 72) } else { Color32::from_rgb(225, 225, 230) });
                    if p % 12 == 0 || row_h >= 16.0 {
                        let c = if black { Color32::from_gray(200) } else { Color32::from_gray(40) };
                        painter.text(kr.right_center() - vec2(4.0, 0.0), egui::Align2::RIGHT_CENTER, note_name(p), egui::FontId::proportional(10.0), c);
                    }
                }
            }
            painter.rect_filled(Rect::from_min_size(clip.min, vec2(KEYS_W, RULER_H)), 0.0, Color32::from_rgb(24, 25, 32));

            // ---------------- Input ----------------
            let pointer = ui.input(|i| i.pointer.interact_pos());
            let primary_down = ui.input(|i| i.pointer.button_down(PointerButton::Primary));
            let secondary_down = ui.input(|i| i.pointer.button_down(PointerButton::Secondary));
            let pressed = ui.input(|i| i.pointer.any_pressed());
            let inst = track.inst;
            let hover_note = |p: Pos2| -> Option<usize> { track.notes.iter().rposition(|n| note_rect(n).map(|r| r.contains(p)).unwrap_or(false)) };
            let Some(p) = pointer else { return };

            if !(primary_down || secondary_down) {
                self.drag = None;
                self.last_preview = None;
            }
            // Clicking the keys plays a sound.
            if p.x < clip.min.x + KEYS_W && p.y > clip.min.y + RULER_H && resp.is_pointer_button_down_on() {
                if let Some(ri) = row_of(p.y) {
                    let key = (0, rows[ri]);
                    if self.last_preview != Some(key) {
                        sh.audio.note(inst, rows[ri]);
                        self.last_preview = Some(key);
                    }
                }
                return;
            }
            if p.y < clip.min.y + RULER_H || !resp.is_pointer_button_down_on() {
                // Show the resize cursor over note ends.
                if resp.hovered() && p.x > clip.min.x + KEYS_W {
                    if let Some(ni) = hover_note(p) {
                        let r = note_rect(&track.notes[ni]).unwrap();
                        ui.ctx().set_cursor_icon(if p.x > r.max.x - 6.0 { egui::CursorIcon::ResizeHorizontal } else { egui::CursorIcon::Grab });
                    }
                }
                return;
            }
            let step = step_of(p.x);
            let row = row_of(p.y);

            if pressed && self.drag.is_none() {
                if secondary_down {
                    self.push_undo(proj);
                    self.drag = Some((usize::MAX, DragKind::Erase));
                } else if primary_down {
                    let track = &proj.songs[cur].tracks[ti];
                    if let Some(ni) = track.notes.iter().rposition(|n| note_rect(n).map(|r| r.contains(p)).unwrap_or(false)) {
                        let n = track.notes[ni];
                        let r = note_rect(&n).unwrap();
                        self.push_undo(proj);
                        if p.x > r.max.x - 6.0 && !drums {
                            self.drag = Some((ni, DragKind::Resize { orig_len: n.len, grab_step: step }));
                        } else {
                            self.drag = Some((ni, DragKind::Move { grab_step: step, grab_pitch: row.unwrap_or(0) as i32, orig_step: n.step, orig_pitch: n.pitch }));
                        }
                        sh.audio.note(inst, n.pitch);
                    } else if let (Some(ri), true) = (row, step >= 0 && (step as u32) < length) {
                        self.push_undo(proj);
                        let pitch = rows[ri];
                        let len = if drums { 1 } else { self.note_len };
                        let n = Note { step: step as u32, len, pitch };
                        let notes = &mut proj.songs[cur].tracks[ti].notes;
                        notes.push(n);
                        let ni = notes.len() - 1;
                        self.drag = Some((ni, DragKind::Move { grab_step: step, grab_pitch: ri as i32, orig_step: n.step, orig_pitch: pitch }));
                        sh.audio.note(inst, pitch);
                        changed = true;
                    }
                }
            }

            match self.drag {
                Some((_, DragKind::Erase)) => {
                    let notes = &mut proj.songs[cur].tracks[ti].notes;
                    let before = notes.len();
                    let rects: Vec<Option<Rect>> = notes.iter().map(&note_rect).collect();
                    let mut k = 0;
                    notes.retain(|_| {
                        let keep = !rects[k].map(|r| r.contains(p)).unwrap_or(false);
                        k += 1;
                        keep
                    });
                    if notes.len() != before {
                        changed = true;
                    }
                }
                Some((ni, DragKind::Move { grab_step, grab_pitch, orig_step, orig_pitch })) => {
                    let notes = &mut proj.songs[cur].tracks[ti].notes;
                    if let Some(n) = notes.get_mut(ni) {
                        let ds = step - grab_step;
                        let new_step = (orig_step as i32 + ds).clamp(0, length as i32 - 1) as u32;
                        let new_pitch = if let Some(ri) = row {
                            let dr = ri as i32 - grab_pitch;
                            if drums {
                                (orig_pitch as i32 + dr).clamp(0, DRUM_NAMES.len() as i32 - 1) as u8
                            } else {
                                (orig_pitch as i32 - dr).clamp(LOW as i32, HIGH as i32) as u8
                            }
                        } else {
                            n.pitch
                        };
                        if new_step != n.step || new_pitch != n.pitch {
                            if new_pitch != n.pitch {
                                sh.audio.note(inst, new_pitch);
                            }
                            n.step = new_step;
                            n.pitch = new_pitch;
                            changed = true;
                        }
                    }
                }
                Some((ni, DragKind::Resize { orig_len, grab_step })) => {
                    let notes = &mut proj.songs[cur].tracks[ti].notes;
                    if let Some(n) = notes.get_mut(ni) {
                        let new_len = (orig_len as i32 + step - grab_step).clamp(1, 64) as u32;
                        if new_len != n.len {
                            n.len = new_len;
                            changed = true;
                        }
                    }
                }
                None => {}
            }
        });
        changed
    }
}

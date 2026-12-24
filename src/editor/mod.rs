//! The editor app: top bar, tabs, play mode, project files and shared widgets.

pub mod blocks_ui;
pub mod explain;
pub mod game_settings;
pub mod gamepad;
pub mod import_export;
pub mod items_editor;
pub mod map_editor;
pub mod music_editor;
pub mod screens_editor;
pub mod script_editor;
pub mod sheet_slicer;
pub mod sprite_editor;
pub mod stats_widgets;
pub mod story_editor;
pub mod story_widgets;
pub mod style_picker;

use crate::audio::Audio;
use crate::game::{Game, Input};
use crate::project::*;
use eframe::egui::{self, pos2, vec2, Color32, ColorImage, Rect, RichText, TextureHandle, TextureId, TextureOptions};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub const ACCENT: Color32 = Color32::from_rgb(255, 196, 64);
/// The name of the shortcut key on this computer.
pub const CTRL: &str = if cfg!(target_os = "macos") { "Cmd" } else { "Ctrl" };

/// What the mouse wheel or trackpad did this frame.
pub struct Wheel {
    pub zoom: f32,
    pub pan: egui::Vec2,
    /// The zoom came from a wheel click (not from a smooth pinch).
    pub step: bool,
}

/// A mouse wheel zooms. On a trackpad, two fingers move the view and a pinch zooms.
pub fn wheel(ui: &egui::Ui) -> Wheel {
    let mut w = Wheel { zoom: 1.0, pan: vec2(0.0, 0.0), step: false };
    ui.input(|i| {
        for e in &i.events {
            match e {
                egui::Event::Zoom(f) => w.zoom *= f,
                egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta, modifiers } => {
                    if modifiers.command || modifiers.ctrl {
                        w.zoom *= (delta.y / 200.0).exp();
                    } else {
                        w.pan += *delta;
                    }
                }
                egui::Event::MouseWheel { delta, .. } if delta.y != 0.0 => {
                    w.zoom *= if delta.y > 0.0 { 1.25 } else { 0.8 };
                    w.step = true;
                }
                _ => {}
            }
        }
    });
    w
}

/// Delete was pressed. (The "delete" key on a Mac is Backspace for programs.)
pub fn delete_pressed(i: &egui::InputState) -> bool {
    i.key_pressed(egui::Key::Delete) || cfg!(target_os = "macos") && i.key_pressed(egui::Key::Backspace)
}

const WINTER_FILE: &str = "Snowlight Eve (Christmas game).rpgproj";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Map,
    Sprites,
    Items,
    Scripts,
    Story,
    Screens,
    Music,
    Game,
}

/// Requests to jump somewhere else in the editor.
pub enum Goto {
    EditTile(usize),
    EditSprite(usize),
    ObjectScript(usize, u32),
    SelectObject(usize, u32),
    MapScript(usize),
    GameScript,
    /// What the player's buttons do.
    PlayerScript,
    PickStart,
    Tab(Tab),
    /// Show this item in the Items tab.
    Item(usize),
    /// Its code in the Scripts tab.
    ItemScript(usize),
    /// Click on the map to put this item there.
    PlaceItem(String),
    /// Show this song in the Music tab.
    Song(usize),
    /// Show this map in the Map tab.
    Map(usize),
    Scene(usize),
    NewScene,
    Dialog(usize),
    NewDialog,
    Screen(usize),
    Event(String),
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Prefs {
    pub seen_help: bool,
    /// Scripts are shown as JavaScript, not as blocks.
    pub js: bool,
    pub advanced: bool,
    pub last_project: Option<String>,
    /// The app was quit with unsaved changes: they are in this file.
    #[serde(default)]
    pub rescued: Option<String>,
}

/// Things every editor tab can use.
pub struct Shared {
    pub advanced: bool,
    /// Scripts are shown as JavaScript, not as blocks.
    pub js: bool,
    pub tex: TexCache,
    pub audio: Audio,
    pub dirty: bool,
    pub status: Option<(String, f64)>,
    pub goto: Option<Goto>,
    /// Import / export request for the app to run.
    pub io_req: Option<import_export::IoReq>,
    /// The last game .exe that was built.
    pub last_build: Option<crate::exe_build::Built>,
    pub test_map: Option<(usize, i32, i32)>,
    /// Play the game from the start position and run this code (scene / dialog / screen tests).
    pub test_script: Option<String>,
    pub base_dir: PathBuf,
    /// The moving pictures of the style pickers.
    pub previews: style_picker::Previews,
    /// The picture of the whole texture pack, on the graphics card.
    pub pack_tex: Option<TextureHandle>,
}

impl Shared {
    pub fn pack_texture(&mut self, ctx: &egui::Context) -> TextureId {
        let img = &crate::pack::get().img;
        self.pack_tex.get_or_insert_with(|| ctx.load_texture("pack", ColorImage::from_rgba_unmultiplied([img.w, img.h], &img.to_rgba_bytes()), egui::TextureOptions::NEAREST)).id()
    }
    pub fn set_status(&mut self, s: impl Into<String>, ctx: &egui::Context) {
        self.status = Some((s.into(), ctx.input(|i| i.time)));
    }
    pub fn changed(&mut self) {
        self.dirty = true;
    }
}

// ---------------------------------------------------------------------------
// Texture atlas for tiles & sprites
// ---------------------------------------------------------------------------

#[derive(Default)]
pub struct TexCache {
    tiles: Option<TextureHandle>,
    pub tile_uv: Vec<Rect>,
    sprites: Option<TextureHandle>,
    pub sprite_uv: Vec<Vec<Rect>>,
    pub dirty: bool,
    /// Goes up every time the pictures are rebuilt (so other caches know).
    pub gen: u64,
}

/// All pictures in one, each at its own size (bosses and worn gear are bigger than a square).
fn build_atlas(imgs: &[&Img]) -> (ColorImage, Vec<Rect>) {
    let w = imgs.iter().map(|i| i.w).max().unwrap_or(0).max(16 * TS);
    let mut at = Vec::with_capacity(imgs.len());
    let (mut x, mut y, mut row) = (0, 0, 0);
    for img in imgs {
        if x + img.w > w {
            (x, y, row) = (0, y + row, 0);
        }
        at.push((x, y));
        x += img.w;
        row = row.max(img.h);
    }
    let h = (y + row).max(TS);
    let mut px = vec![0u8; w * h * 4];
    let mut uvs = Vec::with_capacity(imgs.len());
    for (img, (ox, oy)) in imgs.iter().zip(at) {
        for y in 0..img.h {
            for x in 0..img.w {
                let o = ((oy + y) * w + ox + x) * 4;
                px[o..o + 4].copy_from_slice(&split(img.px[y * img.w + x]));
            }
        }
        let e = 0.02;
        uvs.push(Rect::from_min_max(
            pos2((ox as f32 + e) / w as f32, (oy as f32 + e) / h as f32),
            pos2(((ox + img.w) as f32 - e) / w as f32, ((oy + img.h) as f32 - e) / h as f32),
        ));
    }
    (ColorImage::from_rgba_unmultiplied([w, h], &px), uvs)
}

/// Where a sprite of any size is drawn when its thing stands on the square `r`: feet at the bottom, centered.
pub fn sprite_rect(img: &Img, r: Rect) -> Rect {
    let k = r.width() / TS as f32;
    let (w, h) = (img.w as f32 * k, img.h as f32 * k);
    Rect::from_min_size(pos2(r.center().x - w / 2.0, r.max.y - h), vec2(w, h))
}

impl TexCache {
    pub fn ensure(&mut self, ctx: &egui::Context, proj: &Project) {
        let need = self.dirty || self.tiles.is_none() || self.tile_uv.len() != proj.tiles.len() || self.sprite_uv.len() != proj.sprites.len();
        if !need {
            return;
        }
        let imgs: Vec<&Img> = proj.tiles.iter().map(|t| &t.frames[0]).collect();
        let (img, uvs) = build_atlas(&imgs);
        self.tile_uv = uvs;
        match &mut self.tiles {
            Some(t) => t.set(img, TextureOptions::NEAREST),
            None => self.tiles = Some(ctx.load_texture("tile_atlas", img, TextureOptions::NEAREST)),
        }
        let mut all: Vec<&Img> = vec![];
        let mut counts = vec![];
        for s in &proj.sprites {
            counts.push(s.frames.len());
            all.extend(s.frames.iter());
        }
        let (img, uvs) = build_atlas(&all);
        let mut k = 0;
        self.sprite_uv = counts
            .iter()
            .map(|n| {
                let v = uvs[k..k + n].to_vec();
                k += n;
                v
            })
            .collect();
        match &mut self.sprites {
            Some(t) => t.set(img, TextureOptions::NEAREST),
            None => self.sprites = Some(ctx.load_texture("sprite_atlas", img, TextureOptions::NEAREST)),
        }
        self.dirty = false;
        self.gen += 1;
    }
    pub fn tile(&self, i: usize) -> Option<(TextureId, Rect)> {
        Some((self.tiles.as_ref()?.id(), *self.tile_uv.get(i)?))
    }
    pub fn sprite(&self, i: usize, frame: usize) -> Option<(TextureId, Rect)> {
        let frames = self.sprite_uv.get(i)?;
        let uv = frames.get(frame).or(frames.first())?;
        Some((self.sprites.as_ref()?.id(), *uv))
    }
    pub fn tile_tex(&self) -> Option<TextureId> {
        self.tiles.as_ref().map(|t| t.id())
    }
    pub fn sprite_tex(&self) -> Option<TextureId> {
        self.sprites.as_ref().map(|t| t.id())
    }
}

// ---------------------------------------------------------------------------
// Shared widgets
// ---------------------------------------------------------------------------

pub fn c32(c: Color) -> Color32 {
    let [r, g, b, a] = split(c);
    Color32::from_rgba_unmultiplied(r, g, b, a)
}
pub fn from_c32(c: Color32) -> Color {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    rgba(r, g, b, a)
}

pub fn tile_thumb(ui: &mut egui::Ui, tex: &TexCache, i: usize, size: f32) -> egui::Response {
    match tex.tile(i) {
        Some((id, uv)) => ui.add(egui::Image::new((id, vec2(size, size))).uv(uv).sense(egui::Sense::click())),
        None => ui.allocate_response(vec2(size, size), egui::Sense::click()),
    }
}

pub fn sprite_thumb(ui: &mut egui::Ui, tex: &TexCache, i: usize, frame: usize, size: f32) -> egui::Response {
    match tex.sprite(i, frame) {
        Some((id, uv)) => ui.add(egui::Image::new((id, vec2(size, size))).uv(uv).sense(egui::Sense::click())),
        None => ui.allocate_response(vec2(size, size), egui::Sense::click()),
    }
}

/// Dropdown with sprite pictures.
pub fn sprite_picker(ui: &mut egui::Ui, id: impl std::hash::Hash, value: &mut String, proj: &Project, tex: &TexCache, allow_none: bool) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        if let Some(i) = proj.sprite_index(value) {
            sprite_thumb(ui, tex, i, 0, 24.0);
        }
        let label = if value.is_empty() { "(invisible)".to_string() } else { value.clone() };
        egui::ComboBox::from_id_salt(id).selected_text(label).height(400.0).show_ui(ui, |ui| {
            if allow_none && ui.selectable_label(value.is_empty(), "(invisible)").clicked() {
                value.clear();
                changed = true;
            }
            for (i, s) in proj.sprites.iter().enumerate() {
                ui.horizontal(|ui| {
                    sprite_thumb(ui, tex, i, 0, 20.0);
                    if ui.selectable_label(*value == s.name, &s.name).clicked() {
                        *value = s.name.clone();
                        changed = true;
                    }
                });
            }
        });
    });
    changed
}

pub fn map_picker(ui: &mut egui::Ui, id: impl std::hash::Hash, value: &mut String, proj: &Project) -> bool {
    let mut changed = false;
    let label = if value.is_empty() { "(choose a map)".to_string() } else { value.clone() };
    egui::ComboBox::from_id_salt(id).selected_text(label).show_ui(ui, |ui| {
        for m in &proj.maps {
            if ui.selectable_label(*value == m.name, &m.name).clicked() {
                *value = m.name.clone();
                changed = true;
            }
        }
    });
    changed
}

pub fn song_picker(ui: &mut egui::Ui, id: impl std::hash::Hash, value: &mut String, proj: &Project) -> bool {
    let mut changed = false;
    let label = if value.is_empty() { "(no music)".to_string() } else { value.clone() };
    egui::ComboBox::from_id_salt(id).selected_text(label).show_ui(ui, |ui| {
        if ui.selectable_label(value.is_empty(), "(no music)").clicked() {
            value.clear();
            changed = true;
        }
        for s in &proj.songs {
            if ui.selectable_label(*value == s.name, &s.name).clicked() {
                *value = s.name.clone();
                changed = true;
            }
        }
    });
    changed
}

/// Choose an item by its picture (or type a new name).
pub fn item_field(ui: &mut egui::Ui, id: impl std::hash::Hash, value: &mut String, proj: &Project, tex: &TexCache) -> bool {
    style_picker::item_picker(ui, id, value, proj, tex)
}

pub fn tip(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new("(?)").weak()).on_hover_text(text);
}

pub fn hint(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).weak().italics());
}

pub fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(4.0);
    ui.label(RichText::new(title).strong().color(ACCENT));
}

// ---------------------------------------------------------------------------
// Play mode
// ---------------------------------------------------------------------------

pub struct PlayState {
    pub game: Game,
    tex: Option<TextureHandle>,
    rgba: Vec<u8>,
    pub console: bool,
    last_rect: Option<(Rect, f32)>,
}

impl PlayState {
    pub fn new(proj: &Project, save: Option<PathBuf>, test: Option<(usize, i32, i32)>) -> PlayState {
        let game = Game::new(Rc::new(proj.clone()), save, test);
        PlayState { game, tex: None, rgba: vec![], console: false, last_rect: None }
    }

    fn input(ctx: &egui::Context) -> Input {
        if ctx.wants_keyboard_input() {
            return Input::default();
        }
        ctx.input(|i| {
            use egui::Key::*;
            // even the shortest tap counts
            let down = |k| i.key_down(k) || i.key_pressed(k);
            Input {
                up: down(ArrowUp) || down(W),
                down: down(ArrowDown) || down(S),
                left: down(ArrowLeft) || down(A),
                right: down(ArrowRight) || down(D),
                a: down(Z) || down(Space) || down(Enter) || down(J),
                b: down(X) || down(Escape) || down(Backspace) || down(K),
                c: down(C) || down(L),
                v: down(V),
                f: down(F),
                start: false,
                ..Default::default()
            }
        })
    }

    /// Run one frame and draw the game into `ui`.
    pub fn frame(&mut self, ui: &mut egui::Ui, audio: &Audio, pads: &mut gamepad::Pads) {
        let ctx = ui.ctx().clone();
        let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.05);
        let mut input = Self::input(&ctx);
        pads.read(&mut input);
        // The mouse, in game pixels (from where the game was drawn last frame).
        if let Some((rect, scale)) = self.last_rect {
            ctx.input(|i| {
                if let Some(p) = i.pointer.latest_pos() {
                    if rect.contains(p) {
                        input.mouse = Some((((p.x - rect.min.x) / scale) as i32, ((p.y - rect.min.y) / scale) as i32));
                        input.click = i.pointer.primary_down();
                    }
                }
            });
        }
        self.game.update(dt, input);
        // sound & music requests
        {
            let mut w = self.game.world.borrow_mut();
            for s in w.sounds.drain(..) {
                audio.sfx(&s);
            }
            if let Some(m) = w.music_req.take() {
                let song = w.proj.song_index(&m).map(|i| &w.proj.songs[i]);
                audio.ensure_song(song);
            }
        }
        let fb = self.game.render();
        let (w, h) = (fb.w, fb.h);
        fb.to_rgba(&mut self.rgba);
        let img = ColorImage::from_rgba_unmultiplied([w, h], &self.rgba);
        match &mut self.tex {
            Some(t) => t.set(img, TextureOptions::NEAREST),
            None => self.tex = Some(ctx.load_texture("game_frame", img, TextureOptions::NEAREST)),
        }
        let avail = ui.available_rect_before_wrap();
        ui.painter().rect_filled(avail, 0.0, Color32::from_rgb(12, 10, 18));
        let scale = ((avail.width() / w as f32).min(avail.height() / h as f32)).floor().max(1.0);
        let size = vec2(w as f32 * scale, h as f32 * scale);
        let rect = Rect::from_center_size(avail.center(), size);
        self.last_rect = Some((rect, scale));
        if let Some(t) = &self.tex {
            ui.painter().image(t.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        ui.allocate_rect(avail, egui::Sense::hover());
        ctx.request_repaint();
    }
}

// ---------------------------------------------------------------------------
// The App
// ---------------------------------------------------------------------------

enum Modal {
    None,
    New { name: String, template: usize },
    Open,
    ConfirmClose,
    ConfirmDiscard(Box<Modal>),
}

pub struct App {
    pub proj: Project,
    pub path: Option<PathBuf>,
    pub tab: Tab,
    pub sh: Shared,
    pub map_ed: map_editor::MapEditor,
    pub sprite_ed: sprite_editor::SpriteEditor,
    pub script_ed: script_editor::ScriptEditor,
    pub music_ed: music_editor::MusicEditor,
    pub game_ed: game_settings::GameSettings,
    pub items_ed: items_editor::ItemsEditor,
    pub story_ed: story_editor::StoryEditor,
    pub screens_ed: screens_editor::ScreensEditor,
    pub play: Option<PlayState>,
    /// Gamepads. They are looked for when a game starts.
    pub pads: Option<gamepad::Pads>,
    pub show_help: bool,
    prefs: Prefs,
    modal: Modal,
    pending_open: Option<PathBuf>,
    allow_close: bool,
    pub player_mode: bool,
    last_test: Option<(usize, i32, i32)>,
    last_script: Option<String>,
    io: import_export::IoState,
}

pub fn base_dir() -> PathBuf {
    let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.to_path_buf()));
    if let Some(d) = &exe_dir {
        // Running from cargo's target folder: use the project folder instead.
        let s = d.to_string_lossy().to_lowercase();
        if s.contains("\\target\\") || s.contains("/target/") {
            if let Ok(cwd) = std::env::current_dir() {
                return cwd;
            }
        }
        // A Mac app: use the folder the app is in if our projects are there, else Documents.
        if d.ends_with("Contents/MacOS") {
            if let Some(home) = d.ancestors().nth(3).filter(|h| h.join("projects").is_dir()) {
                return home.to_path_buf();
            }
            if let Some(h) = std::env::var_os("HOME") {
                return PathBuf::from(h).join("Documents").join("PixelQuest");
            }
        }
        return d.clone();
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

pub fn projects_dir(base: &Path) -> PathBuf {
    base.join("projects")
}

pub fn style(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.selection.bg_fill = Color32::from_rgb(70, 110, 190);
    v.widgets.hovered.bg_fill = Color32::from_rgb(60, 66, 84);
    v.window_rounding = egui::Rounding::same(6.0);
    v.panel_fill = Color32::from_rgb(30, 32, 40);
    v.extreme_bg_color = Color32::from_rgb(20, 21, 27);
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = vec2(6.0, 5.0);
        s.spacing.button_padding = vec2(7.0, 3.0);
        s.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(14.0));
        s.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(14.0));
        s.text_styles.insert(egui::TextStyle::Monospace, egui::FontId::monospace(13.5));
    });
}

impl App {
    /// `player`: an exported game (the project and where to keep its save file).
    pub fn new(cc: &eframe::CreationContext, player: Option<(Project, PathBuf)>) -> App {
        style(&cc.egui_ctx);
        let base = base_dir();
        let prefs_path = base.join("pixelquest_prefs.json");
        let prefs: Prefs = std::fs::read_to_string(&prefs_path).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let sh = Shared {
            advanced: prefs.advanced,
            js: prefs.js,
            tex: TexCache::default(),
            audio: Audio::new(),
            dirty: false,
            status: None,
            goto: None,
            io_req: None,
            last_build: None,
            test_map: None,
            test_script: None,
            base_dir: base.clone(),
            previews: Default::default(),
            pack_tex: None,
        };
        let mut app = App {
            proj: Project::default(),
            path: None,
            tab: Tab::Map,
            sh,
            map_ed: map_editor::MapEditor::default(),
            sprite_ed: sprite_editor::SpriteEditor::default(),
            script_ed: script_editor::ScriptEditor::default(),
            music_ed: music_editor::MusicEditor::default(),
            game_ed: game_settings::GameSettings::default(),
            items_ed: items_editor::ItemsEditor::default(),
            story_ed: story_editor::StoryEditor::default(),
            screens_ed: screens_editor::ScreensEditor::default(),
            play: None,
            pads: None,
            show_help: !prefs.seen_help,
            prefs,
            modal: Modal::None,
            pending_open: None,
            allow_close: false,
            player_mode: false,
            last_test: None,
            last_script: None,
            io: import_export::IoState::default(),
        };

        // Exported game: just play it.
        if let Some((p, save)) = player {
            app.proj = p;
            app.player_mode = true;
            app.show_help = false;
            app.play = Some(PlayState::new(&app.proj, Some(save), None));
            cc.egui_ctx.send_viewport_cmd(egui::ViewportCommand::Title(app.proj.settings.title.clone()));
            return app;
        }
        // Developer flag: open the import window for a file right away.
        let args: Vec<String> = std::env::args().collect();
        if let Some(i) = args.iter().position(|a| a == "--import") {
            if let Some(f) = args.get(i + 1) {
                app.sh.io_req = Some(import_export::IoReq::ImportFile(PathBuf::from(f)));
            }
        }

        // First run: create the projects folder with the sample game and a starter project.
        let pdir = projects_dir(&base);
        let _ = std::fs::create_dir_all(&pdir);
        let sample = pdir.join("Mossbrook (sample game).rpgproj");
        if !sample.exists() {
            let _ = crate::sample::mossbrook().save(&sample);
        } else if std::fs::read_to_string(&sample).map(|t| !t.contains("\"scenes\"")).unwrap_or(false) {
            // Made by an older version (no scenes, dialogs or screens): keep it as a backup and make the new one.
            let _ = std::fs::copy(&sample, pdir.join("Mossbrook (sample game) - old.rpgproj"));
            let _ = crate::sample::mossbrook().save(&sample);
        }
        // The action adventure sample (heights, sword, monsters, dungeons).
        let adv = pdir.join("Ember of Saltmere (adventure sample).rpgproj");
        if !adv.exists() {
            let _ = crate::sample_adv::adventure().save(&adv);
        }
        // The Christmas adventure (items with scripts, easy functions, animations, snow).
        let winter = pdir.join(WINTER_FILE);
        if !winter.exists() {
            let _ = crate::sample_winter::winter().save(&winter);
        } else if std::fs::read_to_string(&winter).is_ok_and(|t| !t.contains("By the Fire")) {
            // Made by an older version, before every region had its own music: it stays as a backup.
            let name = WINTER_FILE.trim_end_matches(".rpgproj");
            let old = (1..).map(|n| pdir.join(if n == 1 { format!("{name} - old.rpgproj") } else { format!("{name} - old {n}.rpgproj") })).find(|p| !p.exists());
            if old.is_some_and(|o| std::fs::copy(&winter, o).is_ok()) {
                let _ = crate::sample_winter::winter().save(&winter);
                app.sh.status = Some(("Snowlight Eve is new! Your older one is still there, with \"old\" in its name (📂 Open).".into(), 0.0));
            }
        }
        let mut opened = false;
        if let Some(last) = app.prefs.last_project.clone() {
            let p = PathBuf::from(&last);
            if p.exists() {
                opened = app.open(&p);
            }
        }
        if !opened {
            let first = pdir.join("My First Game.rpgproj");
            if !first.exists() {
                let _ = crate::sample::starter_project("My First Game").save(&first);
            }
            app.open(&first);
        }
        if let Some(f) = app.prefs.rescued.take() {
            app.save_prefs();
            app.sh.status = Some((format!("Last time you quit without saving. Your changes are in \"{f}\" (📂 Open)."), 0.0));
        }
        app
    }

    fn save_prefs(&self) {
        let path = self.sh.base_dir.join("pixelquest_prefs.json");
        let _ = std::fs::write(path, serde_json::to_string_pretty(&self.prefs).unwrap_or_default());
    }

    pub fn open(&mut self, path: &Path) -> bool {
        match Project::load(path) {
            Ok(p) => {
                self.proj = p;
                self.path = Some(path.to_path_buf());
                self.sh.dirty = false;
                self.sh.tex.dirty = true;
                self.map_ed = map_editor::MapEditor::default();
                self.sprite_ed = sprite_editor::SpriteEditor::default();
                self.script_ed = script_editor::ScriptEditor::default();
                self.music_ed = music_editor::MusicEditor::default();
                self.map_ed.cur = self.proj.map_index(&self.proj.settings.start_map).unwrap_or(0);
                self.prefs.last_project = Some(path.to_string_lossy().to_string());
                self.save_prefs();
                true
            }
            Err(e) => {
                self.sh.status = Some((e, 0.0));
                false
            }
        }
    }

    pub fn save(&mut self, ctx: &egui::Context) {
        let path = match &self.path {
            Some(p) => p.clone(),
            None => projects_dir(&self.sh.base_dir).join(format!("{}.rpgproj", safe_name(&self.proj.settings.title))),
        };
        match self.proj.save(&path) {
            Ok(_) => {
                self.path = Some(path.clone());
                self.sh.dirty = false;
                self.sh.set_status(format!("Saved {}", path.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default()), ctx);
                self.prefs.last_project = Some(path.to_string_lossy().to_string());
                self.save_prefs();
            }
            Err(e) => self.sh.set_status(e, ctx),
        }
    }

    fn start_play(&mut self, test: Option<(usize, i32, i32)>) {
        self.sh.audio.stop_song();
        self.music_ed.stop(&self.sh.audio);
        self.last_test = test;
        self.last_script = None;
        self.play = Some(PlayState::new(&self.proj, None, test));
    }

    /// Play from the start position and run a bit of code (used by the Test buttons).
    fn start_script_test(&mut self, code: String) {
        let s = &self.proj.settings;
        let test = (self.proj.map_index(&s.start_map).unwrap_or(0), s.start_x, s.start_y);
        self.start_play(Some(test));
        if let Some(p) = &mut self.play {
            p.game.run_test_script(&code);
        }
        self.last_script = Some(code);
    }

    fn stop_play(&mut self) {
        self.play = None;
        self.sh.audio.stop_song();
    }

    fn handle_goto(&mut self) {
        let Some(g) = self.sh.goto.take() else { return };
        match g {
            Goto::EditTile(i) => {
                self.tab = Tab::Sprites;
                self.sprite_ed.select(sprite_editor::Asset::Tile(i));
            }
            Goto::EditSprite(i) => {
                self.tab = Tab::Sprites;
                self.sprite_ed.select(sprite_editor::Asset::Sprite(i));
            }
            Goto::ObjectScript(m, id) => {
                self.tab = Tab::Scripts;
                self.script_ed.sel = script_editor::ScriptRef::Object(m, id);
            }
            Goto::SelectObject(m, id) => {
                self.tab = Tab::Map;
                self.map_ed.select_object(&self.proj, m, id);
            }
            Goto::MapScript(m) => {
                self.tab = Tab::Scripts;
                self.script_ed.sel = script_editor::ScriptRef::Map(m);
            }
            Goto::PlayerScript => {
                self.tab = Tab::Scripts;
                self.script_ed.sel = script_editor::ScriptRef::Player;
            }
            Goto::GameScript => {
                self.tab = Tab::Scripts;
                self.script_ed.sel = script_editor::ScriptRef::Game;
            }
            Goto::PickStart => {
                self.tab = Tab::Map;
                self.map_ed.tool = map_editor::Tool::Start;
                if let Some(i) = self.proj.map_index(&self.proj.settings.start_map) {
                    self.map_ed.cur = i;
                }
            }
            Goto::Tab(t) => self.tab = t,
            Goto::Item(i) => {
                self.tab = Tab::Items;
                self.items_ed.pick(i);
            }
            Goto::ItemScript(i) => {
                self.tab = Tab::Scripts;
                self.script_ed.sel = script_editor::ScriptRef::Item(i);
            }
            Goto::PlaceItem(name) => {
                self.tab = Tab::Map;
                self.map_ed.place_item(name);
            }
            Goto::Song(i) => {
                self.tab = Tab::Music;
                self.music_ed.select(i, &self.sh.audio);
            }
            Goto::Map(i) => {
                self.tab = Tab::Map;
                if i < self.proj.maps.len() {
                    self.map_ed.cur = i;
                }
            }
            Goto::Scene(i) => {
                self.tab = Tab::Story;
                self.story_ed.select_scene(i);
            }
            Goto::NewScene => {
                self.tab = Tab::Story;
                self.story_ed.new_scene(&mut self.proj, &mut self.sh);
            }
            Goto::Dialog(i) => {
                self.tab = Tab::Story;
                self.story_ed.select_dialog(i);
            }
            Goto::NewDialog => {
                self.tab = Tab::Story;
                self.story_ed.new_dialog(&mut self.proj, &mut self.sh);
            }
            Goto::Screen(i) => {
                self.tab = Tab::Screens;
                self.screens_ed.select(i);
            }
            Goto::Event(name) => {
                self.tab = Tab::Story;
                self.story_ed.sub = story_editor::Sub::Events;
                self.story_ed.event = Some(name);
            }
        }
    }

    fn top_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.add_space(3.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("PixelQuest").strong().color(ACCENT).size(17.0));
                ui.separator();
                if ui.button("📄 New").on_hover_text("Start a new game project").clicked() {
                    self.ask_modal(Modal::New { name: "My Game".into(), template: 0 });
                }
                if ui.button("📂 Open").on_hover_text("Open a project (including the sample game)").clicked() {
                    self.ask_modal(Modal::Open);
                }
                let save_label = if self.sh.dirty { "💾 Save*" } else { "💾 Save" };
                if ui.button(save_label).on_hover_text(format!("Save ({CTRL}+S)")).clicked() {
                    self.save(ctx);
                }
                use import_export::IoReq;
                ui.menu_button("📥 Import", |ui| {
                    if ui.button("🎨 Picture  (PNG, JPG, BMP)").on_hover_text("Turn a picture into tiles, a character, a thing or a whole map").clicked() {
                        self.sh.io_req = Some(IoReq::ImportPicture(None));
                        ui.close_menu();
                    }
                    if ui.button("✂ Texture sheet  (cut into textures)").on_hover_text("One big picture with many textures on it: drag a box around each one, or cut them all at once").clicked() {
                        self.sh.io_req = Some(IoReq::OpenSheet);
                        ui.close_menu();
                    }
                    if ui.button("🎵 Music  (MIDI, WAV, MP3, OGG, FLAC)").on_hover_text("MIDI becomes notes you can edit. Other files play as recorded audio.").clicked() {
                        self.sh.io_req = Some(IoReq::ImportMusic);
                        ui.close_menu();
                    }
                    if ui.button("📂 From another project").on_hover_text("Copy maps, characters, tiles or songs from another game").clicked() {
                        self.sh.io_req = Some(IoReq::ImportProject);
                        ui.close_menu();
                    }
                    ui.separator();
                    hint(ui, "Tip: you can also drag files onto this window.");
                });
                ui.menu_button("📦 Export", |ui| {
                    if ui.button(RichText::new(format!("▶ Game as a program (.{})", import_export::GAME_EXT)).strong()).on_hover_text("One file anyone can double-click to play").clicked() {
                        self.sh.io_req = Some(IoReq::BuildGame);
                        ui.close_menu();
                    }
                    for (label, tip, req) in [
                        ("🌐 Website  (.html + .zip)", "Plays in every browser, also on phones", IoReq::BuildSite),
                        ("📱 Android app  (.apk)", "An app for phones and tablets with Android", IoReq::BuildAndroid),
                        ("🍏 iPhone app  (Xcode project)", "A project that a Mac with Xcode turns into an app for iPhone and iPad", IoReq::BuildIos),
                    ] {
                        if ui.button(label).on_hover_text(tip).clicked() {
                            self.sh.io_req = Some(req);
                            ui.close_menu();
                        }
                    }
                    ui.separator();
                    if ui.button("🗺 This map as a picture").clicked() {
                        self.sh.io_req = Some(IoReq::ExportMapPicture(self.map_ed.cur));
                        ui.close_menu();
                    }
                    if ui.button("⬛ All tiles as a picture").clicked() {
                        self.sh.io_req = Some(IoReq::ExportTilesPicture);
                        ui.close_menu();
                    }
                    if ui.button("🎵 This song as MIDI").clicked() {
                        self.sh.io_req = Some(IoReq::ExportSongMidi(self.music_ed.current()));
                        ui.close_menu();
                    }
                    if ui.button("💾 A copy of the project").clicked() {
                        self.sh.io_req = Some(IoReq::ExportProjectCopy);
                        ui.close_menu();
                    }
                });
                ui.separator();
                for (t, label, tip) in [
                    (Tab::Map, "🗺 Map", "Paint your world and place people & things"),
                    (Tab::Sprites, "🎨 Sprites", "Draw tiles, characters and items"),
                    (Tab::Items, "🎒 Items", "Swords, food, keys, clothes: what they do, how they move and their scripts"),
                    (Tab::Scripts, "📜 Scripts", "Write code for your objects (optional)"),
                    (Tab::Story, "🎬 Story", "Scenes (cutscenes), dialogs with choices, and events"),
                    (Tab::Screens, "🖼 Screens", "Draw menus and HUDs: pause menu, gold counter..."),
                    (Tab::Music, "🎵 Music", "Make songs, with an orchestra or like an old console"),
                    (Tab::Game, "⚙ Game", "Title, start position, player and more"),
                ] {
                    let sel = self.tab == t;
                    let text = if sel { RichText::new(label).strong().color(ACCENT) } else { RichText::new(label) };
                    if ui.selectable_label(sel, text).on_hover_text(tip).clicked() {
                        self.tab = t;
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let mut adv = self.sh.advanced;
                    if ui.checkbox(&mut adv, "Advanced").on_hover_text("Show extra options for experienced users").changed() {
                        self.sh.advanced = adv;
                        self.prefs.advanced = adv;
                        self.save_prefs();
                    }
                    if self.sh.js != self.prefs.js {
                        self.prefs.js = self.sh.js;
                        self.save_prefs();
                    }
                    if ui.button("❓ Help").clicked() {
                        self.show_help = true;
                    }
                    let play = egui::Button::new(RichText::new("▶ Play").strong().size(16.0).color(Color32::BLACK)).fill(Color32::from_rgb(110, 210, 120));
                    if ui.add(play).on_hover_text(format!("Play your game (F5 or {CTRL}+R)")).clicked() {
                        self.start_play(None);
                    }
                    // The project name, only when there is room for it.
                    let name = self.path.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "Untitled".into());
                    let w = ui.fonts(|f| f.layout_no_wrap(name.clone(), egui::TextStyle::Body.resolve(ui.style()), Color32::WHITE).size().x);
                    if ui.available_width() > w + 24.0 {
                        ui.label(RichText::new(name).weak());
                    }
                });
            });
            ui.add_space(2.0);
        });
    }

    fn ask_modal(&mut self, m: Modal) {
        if self.sh.dirty && matches!(m, Modal::New { .. } | Modal::Open) {
            self.modal = Modal::ConfirmDiscard(Box::new(m));
        } else {
            self.modal = m;
        }
    }

    fn modals(&mut self, ctx: &egui::Context) {
        let mut close = false;
        let mut next: Option<Modal> = None;
        match &mut self.modal {
            Modal::None => {}
            Modal::ConfirmDiscard(after) => {
                egui::Window::new("Unsaved changes").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                    ui.label("You have unsaved changes. Save them first?");
                    ui.horizontal(|ui| {
                        if ui.button("💾 Save").clicked() {
                            next = Some(std::mem::replace(after.as_mut(), Modal::None));
                            close = true;
                            self.pending_open = Some(PathBuf::from("::save"));
                        }
                        if ui.button("Don't save").clicked() {
                            next = Some(std::mem::replace(after.as_mut(), Modal::None));
                            self.sh.dirty = false;
                        }
                        if ui.button("Cancel").clicked() {
                            close = true;
                        }
                    });
                });
            }
            Modal::ConfirmClose => {
                egui::Window::new("Quit?").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                    ui.label("You have unsaved changes.");
                    ui.horizontal(|ui| {
                        if ui.button("💾 Save and quit").clicked() {
                            self.pending_open = Some(PathBuf::from("::save_quit"));
                            close = true;
                        }
                        if ui.button("Quit without saving").clicked() {
                            self.allow_close = true;
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            close = true;
                        }
                        if ui.button("Cancel").clicked() {
                            close = true;
                        }
                    });
                });
            }
            Modal::New { name, template } => {
                let mut create = false;
                egui::Window::new("New project").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Game name:");
                        ui.text_edit_singleline(name);
                    });
                    ui.add_space(4.0);
                    ui.radio_value(template, 0, "Starter: a little town to play with (recommended)");
                    ui.radio_value(template, 1, "Blank: one empty grass map");
                    hint(ui, "Both include ready-made tiles, characters, items and 3 songs.");
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.button("✔ Create").clicked() && !name.trim().is_empty() {
                            create = true;
                        }
                        if ui.button("Cancel").clicked() {
                            close = true;
                        }
                    });
                });
                if create {
                    let n = name.trim().to_string();
                    let proj = if *template == 0 { crate::sample::starter_project(&n) } else { crate::sample::empty_project(&n) };
                    let mut path = projects_dir(&self.sh.base_dir).join(format!("{}.rpgproj", safe_name(&n)));
                    let mut k = 2;
                    while path.exists() {
                        path = projects_dir(&self.sh.base_dir).join(format!("{} {k}.rpgproj", safe_name(&n)));
                        k += 1;
                    }
                    if proj.save(&path).is_ok() {
                        self.open(&path);
                        self.sh.set_status("New project created!", ctx);
                    }
                    close = true;
                }
            }
            Modal::Open => {
                let dir = projects_dir(&self.sh.base_dir);
                let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
                    .map(|rd| rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().map(|x| x == "rpgproj").unwrap_or(false)).collect())
                    .unwrap_or_default();
                files.sort();
                egui::Window::new("Open project").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                    hint(ui, &format!("Projects in {}", dir.display()));
                    egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                        for f in &files {
                            let name = f.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                            if ui.button(format!("📁 {name}")).clicked() {
                                self.pending_open = Some(f.clone());
                                close = true;
                            }
                        }
                        if files.is_empty() {
                            ui.label("No projects yet.");
                        }
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Restore the sample game").on_hover_text("Re-create Mossbrook if you changed or deleted it").clicked() {
                            let p = dir.join("Mossbrook (sample game).rpgproj");
                            let _ = crate::sample::mossbrook().save(&p);
                            self.pending_open = Some(p);
                            close = true;
                        }
                        if ui.button("Restore the adventure").on_hover_text("Re-create Ember of Saltmere, the action adventure sample").clicked() {
                            let p = dir.join("Ember of Saltmere (adventure sample).rpgproj");
                            let _ = crate::sample_adv::adventure().save(&p);
                            self.pending_open = Some(p);
                            close = true;
                        }
                        if ui.button("Restore the winter game").on_hover_text("Re-create Snowlight Eve, the Christmas adventure in the snow").clicked() {
                            let p = dir.join(WINTER_FILE);
                            let _ = crate::sample_winter::winter().save(&p);
                            self.pending_open = Some(p);
                            close = true;
                        }
                        if ui.button("Cancel").clicked() {
                            close = true;
                        }
                    });
                });
            }
        }
        if let Some(n) = next {
            self.modal = n;
        } else if close {
            self.modal = Modal::None;
        }
        if let Some(p) = self.pending_open.take() {
            let s = p.to_string_lossy().to_string();
            if s == "::save" {
                self.save(ctx);
            } else if s == "::save_quit" {
                self.save(ctx);
                self.allow_close = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else {
                self.open(&p);
            }
        }
    }

    fn help_window(&mut self, ctx: &egui::Context) {
        if !self.show_help {
            return;
        }
        let mut open = true;
        egui::Window::new("👋 Quick Start").open(&mut open).default_width(470.0).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).collapsible(false).show(ctx, |ui| {
            ui.label(RichText::new("Make your first game in a few minutes!").strong().size(16.0));
            ui.add_space(4.0);
            let steps = [
                ("▶", "Press the green Play button (top right) to try the little town. Arrows to walk, Z to talk, X for the menu. Press F5 or Stop to come back."),
                ("🖊", "Map tab: pick a tile on the left, then click and drag on the map to paint. Right-click erases. Scroll to zoom, hold the middle mouse button (or Space) to move around. On a trackpad: two fingers move, pinch zooms."),
                ("👤", "Choose the Objects tool, click \"Person (talks)\" in the list, then click on the map to add a person. On the right, type what they say."),
                ("🚪", "Make a second map with \"+ New map\". Add a Door object, choose where it goes, and click \"Pick on map\" to choose the arrival spot."),
                ("🚧", "The Walls tool marks spots the player can't walk through (red). Trees, water and houses are already solid."),
                ("🎨", "Sprites tab: draw your own tiles, characters and items. Music tab: click on the grid to add notes."),
                ("📜", "Want more? In the Scripts tab, the first lines of an item, a monster or the player say what it is: damage: 3. Below them you can write JavaScript. The Function Library on the right explains every function. Try the sample game Mossbrook (Open) to see how it's made."),
                ("🎬", "Story tab: make cutscenes by dragging the camera and people on a map, dialogs where the player picks answers, and events (pull a switch, a bridge appears). Screens tab: draw your own Esc menu and HUD by dragging parts."),
            ];
            for (i, (icon, text)) in steps.iter().enumerate() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(format!("{} {}.", icon, i + 1)).strong().color(ACCENT));
                    ui.label(*text);
                });
                ui.add_space(2.0);
            }
            ui.separator();
            ui.label(RichText::new("Shortcuts").strong());
            ui.label(format!("{CTRL}+S save   •   {CTRL}+Z / {CTRL}+Y undo / redo   •   F5 or {CTRL}+R play / stop"));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button("Got it!").clicked() {
                    self.show_help = false;
                }
                if ui.button("📂 Open the sample game").clicked() {
                    let p = projects_dir(&self.sh.base_dir).join("Mossbrook (sample game).rpgproj");
                    if !p.exists() {
                        let _ = crate::sample::mossbrook().save(&p);
                    }
                    if self.sh.dirty {
                        self.save(ctx);
                    }
                    self.open(&p);
                    self.show_help = false;
                }
            });
        });
        if !open || !self.show_help {
            self.show_help = false;
            if !self.prefs.seen_help {
                self.prefs.seen_help = true;
                self.save_prefs();
            }
        }
    }

    fn status_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let now = ctx.input(|i| i.time);
                if let Some((s, t)) = &self.sh.status {
                    if now - t < 6.0 || *t == 0.0 {
                        ui.label(RichText::new(s).color(ACCENT));
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if self.sh.dirty {
                        ui.label(RichText::new("• unsaved changes").weak());
                    }
                });
            });
        });
    }

    fn play_ui(&mut self, ctx: &egui::Context) {
        let mut stop = false;
        let mut restart = false;
        if !self.player_mode {
            egui::TopBottomPanel::top("play_top").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let b = egui::Button::new(RichText::new("■ Stop").strong().color(Color32::BLACK)).fill(Color32::from_rgb(230, 110, 100));
                    if ui.add(b).on_hover_text(format!("Back to the editor (F5 or {CTRL}+R)")).clicked() {
                        stop = true;
                    }
                    if ui.button("⟲ Restart").clicked() {
                        restart = true;
                    }
                    ui.separator();
                    ui.label(RichText::new("Arrows / WASD: move    Z / Space: talk & confirm    X / Esc: menu").weak());
                    let pads = self.pads.as_ref().map(|p| p.names()).unwrap_or_default();
                    ui.label(RichText::new("🎮").color(if pads.is_empty() { Color32::from_gray(110) } else { ACCENT })).on_hover_ui(|ui| {
                        ui.label(if pads.is_empty() { "No gamepad found. Plug one in: it works right away, also in your finished game.".to_string() } else { pads.join(", ") });
                        egui::Grid::new("pad help").num_columns(3).spacing([14.0, 3.0]).show(ui, |ui| {
                            for (pad, key, what) in gamepad::BUTTONS {
                                ui.label(pad);
                                ui.label(RichText::new(key).strong());
                                ui.label(what);
                                ui.end_row();
                            }
                        });
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(p) = &mut self.play {
                            let n = p.game.world.borrow().errors.len();
                            let label = if n > 0 { format!("Console ({n} errors)") } else { "Console".into() };
                            ui.toggle_value(&mut p.console, label);
                        }
                    });
                });
            });
        }
        if let Some(p) = &mut self.play {
            if p.console {
                egui::TopBottomPanel::bottom("console").resizable(true).default_height(140.0).show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Console").strong());
                        hint(ui, "print() output and script errors appear here.");
                        if ui.button("Clear").clicked() {
                            let mut w = p.game.world.borrow_mut();
                            w.log.clear();
                            w.errors.clear();
                        }
                    });
                    egui::ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
                        let w = p.game.world.borrow();
                        for l in &w.log {
                            let col = if l.starts_with("ERROR") { Color32::from_rgb(255, 120, 110) } else { Color32::LIGHT_GRAY };
                            ui.label(RichText::new(l).monospace().color(col));
                        }
                    });
                });
            }
            egui::CentralPanel::default().frame(egui::Frame::none()).show(ctx, |ui| {
                p.frame(ui, &self.sh.audio, self.pads.get_or_insert_with(Default::default));
            });
        }
        if restart {
            let test = self.last_test;
            match self.last_script.clone() {
                Some(code) => self.start_script_test(code),
                None => self.start_play(test),
            }
        }
        if stop {
            self.stop_play();
        }
    }
}

pub fn safe_name(s: &str) -> String {
    let n: String = s.chars().map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' { c } else { '_' }).collect();
    let n = n.trim().to_string();
    if n.is_empty() {
        "Game".into()
    } else {
        n
    }
}

impl eframe::App for App {
    /// On a Mac, Cmd+Q (or Quit in the Dock) closes the app without asking.
    /// So unsaved work goes into a file of its own.
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if !self.sh.dirty || self.allow_close || self.player_mode {
            return;
        }
        let dir = projects_dir(&self.sh.base_dir);
        let name = self.path.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| safe_name(&self.proj.settings.title));
        let name = format!("{} (not saved)", name.trim_end_matches(" (not saved)"));
        if self.proj.save(&dir.join(format!("{name}.rpgproj"))).is_ok() {
            self.prefs.rescued = Some(name);
            self.save_prefs();
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Ask before closing with unsaved work.
        if ctx.input(|i| i.viewport().close_requested()) && self.sh.dirty && !self.allow_close && !self.player_mode {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.modal = Modal::ConfirmClose;
        }

        let f5 = ctx.input_mut(|i| i.key_pressed(egui::Key::F5) || i.consume_key(egui::Modifiers::COMMAND, egui::Key::R));
        if self.player_mode {
            self.play_ui(ctx);
            return;
        }
        if self.play.is_some() {
            if f5 {
                self.stop_play();
            } else {
                self.play_ui(ctx);
                return;
            }
        } else if f5 {
            self.start_play(None);
            return;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::S)) {
            self.save(ctx);
        }

        // Files dropped on the window.
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect());
        for p in dropped {
            self.io.import_file(&p, None, ctx, &mut self.proj, &mut self.sh);
        }
        if let Some(req) = self.sh.io_req.take() {
            self.music_ed.stop(&self.sh.audio);
            self.io.handle(req, ctx, &mut self.proj, &mut self.sh);
        }

        self.io.take_keys(ctx);
        self.sh.tex.ensure(ctx, &self.proj);
        self.handle_goto();
        self.top_bar(ctx);
        self.status_bar(ctx);
        match self.tab {
            Tab::Map => self.map_ed.show(ctx, &mut self.proj, &mut self.sh),
            Tab::Sprites => self.sprite_ed.show(ctx, &mut self.proj, &mut self.sh),
            Tab::Items => self.items_ed.show(ctx, &mut self.proj, &mut self.sh),
            Tab::Scripts => self.script_ed.show(ctx, &mut self.proj, &mut self.sh),
            Tab::Story => self.story_ed.show(ctx, &mut self.proj, &mut self.sh),
            Tab::Screens => self.screens_ed.show(ctx, &mut self.proj, &mut self.sh),
            Tab::Music => self.music_ed.show(ctx, &mut self.proj, &mut self.sh),
            Tab::Game => self.game_ed.show(ctx, &mut self.proj, &mut self.sh),
        }
        if let Some(t) = self.sh.test_map.take() {
            self.start_play(Some(t));
        }
        if let Some(code) = self.sh.test_script.take() {
            self.start_script_test(code);
        }
        self.io.show(ctx, &mut self.proj, &mut self.sh);
        self.modals(ctx);
        self.help_window(ctx);
        self.drop_hint(ctx);
    }
}

impl App {
    /// While files are dragged over the window, say what dropping them does.
    fn drop_hint(&self, ctx: &egui::Context) {
        let hovered: Vec<PathBuf> = ctx.input(|i| i.raw.hovered_files.iter().filter_map(|f| f.path.clone()).collect());
        let any = ctx.input(|i| !i.raw.hovered_files.is_empty());
        if !any {
            return;
        }
        let ok = hovered.is_empty() || hovered.iter().any(|p| import_export::importable(p));
        let screen = ctx.screen_rect();
        let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("drop_hint")));
        p.rect_filled(screen, 0.0, Color32::from_black_alpha(170));
        let text = if ok { "📥 Drop to import" } else { "Can't import this kind of file" };
        p.text(screen.center(), egui::Align2::CENTER_CENTER, text, egui::FontId::proportional(28.0), Color32::WHITE);
        p.text(
            screen.center() + vec2(0.0, 36.0),
            egui::Align2::CENTER_TOP,
            "Pictures: PNG, JPG, BMP  ·  Music: MIDI, WAV, MP3, OGG, FLAC  ·  Projects: .rpgproj",
            egui::FontId::proportional(15.0),
            Color32::from_gray(200),
        );
    }
}

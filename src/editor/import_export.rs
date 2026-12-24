//! Import & export: pictures, music, other projects, and building the game.

use super::*;
use crate::filedlg::{self, Filter};
use crate::media;
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{channel, Receiver};

pub const PICTURE_FILTER: Filter = ("Pictures", &["png", "jpg", "jpeg", "bmp"]);
pub const PNG_FILTER: Filter = ("PNG picture", &["png"]);
pub const MUSIC_FILTER: Filter = ("Music", &["mid", "midi", "wav", "mp3", "ogg", "flac"]);
pub const MIDI_FILTER: Filter = ("MIDI song", &["mid"]);
pub const PROJECT_FILTER: Filter = ("PixelQuest projects", &["rpgproj"]);
pub const GAME_FILTER: Filter = ("Game program", &[GAME_EXT]);
/// What "Build game" makes on this computer.
pub const GAME_EXT: &str = if cfg!(target_os = "macos") { "app" } else { "exe" };

/// A new map made from a picture can add at most this many tiles.
const MAX_NEW_TILES: usize = 1024;

/// Things any tab can ask for; the app runs them.
pub enum IoReq {
    ImportPicture(Option<PicMode>),
    ImportFile(PathBuf),
    ImportMusic,
    ImportProject,
    BuildGame,
    /// The game as a website, as an Android app, or as a project for iPhone apps.
    BuildSite,
    BuildAndroid,
    BuildIos,
    ExportMapPicture(usize),
    ExportTilesPicture,
    ExportSongMidi(usize),
    ExportProjectCopy,
    /// Cut a big picture into textures.
    OpenSheet,
    /// Save one picture (and its suggested file name).
    SavePicture(Img, String),
    /// Load a strip of frames into this tile or sprite, from this frame on.
    ReplaceFrames(sprite_editor::Asset, usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PicMode {
    Tiles,
    Character,
    Thing,
    Map,
    Shrink,
}

impl PicMode {
    const ALL: [PicMode; 5] = [PicMode::Tiles, PicMode::Character, PicMode::Thing, PicMode::Map, PicMode::Shrink];
    fn label(self) -> &'static str {
        match self {
            PicMode::Tiles => "⬛ Tiles",
            PicMode::Character => "👤 A character",
            PicMode::Thing => "📦 A thing",
            PicMode::Map => "🗺 A whole map",
            PicMode::Shrink => "🔍 Shrink into one sprite",
        }
    }
    fn help(self) -> &'static str {
        match self {
            PicMode::Tiles => "Cuts the picture into 16×16 squares. Each new square becomes a tile you can paint with.",
            PicMode::Character => "A walking sheet: one row per direction (down, up, left, right), 2 or 3 steps in each row.",
            PicMode::Thing => "Each 16×16 square becomes one frame of a thing (chest, sign, item...). Several frames make an animation.",
            PicMode::Map => "Rebuilds the picture as a new map and makes the tiles it needs. Great for maps drawn in another program.",
            PicMode::Shrink => "Shrinks any picture, even a photo, into one 16×16 sprite.",
        }
    }
}

// ---------------------------------------------------------------------------
// Picture import window
// ---------------------------------------------------------------------------

pub struct PicImport {
    pub path: PathBuf,
    src: Img,
    auto_scale: usize,
    scale: usize,
    mode: PicMode,
    name: String,
    key_on: bool,
    key: Color,
    skip_empty: bool,
    skip_repeats: bool,
    solid: bool,
    rpgm: bool,
    fit_w: usize,
    use_palette: bool,
    /// Sheets with a border / space between squares.
    grid_x: usize,
    grid_y: usize,
    gap: usize,
    cache_key: Option<(usize, PicMode, usize, bool, bool, usize, usize, usize)>,
    img: Img,
    tex: Option<TextureHandle>,
    stats: String,
    can_import: bool,
    frames: Vec<Img>,
    /// "Cut out pieces yourself" was clicked: go to the texture sheet window.
    cut_by_hand: bool,
}

fn guess_mode(img: &Img) -> PicMode {
    let (w, h) = (img.w, img.h);
    if w <= TS && h <= TS {
        PicMode::Thing
    } else if h == TS * 4 && (2..=4).contains(&(w / TS)) && w % TS == 0 {
        PicMode::Character
    } else if w > 1024 || h > 1024 {
        PicMode::Shrink
    } else if w >= 160 && h >= 144 {
        PicMode::Map
    } else {
        PicMode::Tiles
    }
}

/// The 8 frames of a character (down, up, left, right × 2 steps) from a sheet.
pub fn character_frames(img: &Img, rpgm: bool) -> Vec<Img> {
    let cols = (img.w / TS).max(1);
    let rows = (img.h / TS).max(1);
    let cell = |c: usize, r: usize| img.crop(c * TS, r * TS, TS, TS);
    if rows == 1 && cols >= 8 {
        // Our own export format: all 8 frames in one row.
        return (0..8).map(|c| cell(c, 0)).collect();
    }
    let (stand, step) = match cols {
        1 => (0, 0),
        2 => (0, 1),
        3 => (1, 0),
        _ => (0, 1),
    };
    let row_for = |d: usize| -> usize {
        if rows < 4 {
            0
        } else if rpgm {
            [0, 3, 1, 2][d]
        } else {
            d
        }
    };
    let mut v = Vec::new();
    for d in 0..4 {
        v.push(cell(stand, row_for(d)));
        v.push(cell(step, row_for(d)));
    }
    v
}

fn tile_key(img: &Img) -> Vec<u32> {
    img.px.clone()
}

impl PicImport {
    pub fn open(path: &Path, mode: Option<PicMode>) -> Result<PicImport, String> {
        let src = media::load_picture(path)?;
        let auto_scale = media::detect_scale(&src);
        let small = media::shrink_by(&src, auto_scale);
        let mode = mode.unwrap_or_else(|| guess_mode(&small));
        let has_alpha = media::has_transparency(&src);
        let cols = small.w / TS;
        Ok(PicImport {
            path: path.to_path_buf(),
            key: src.px[0],
            src,
            auto_scale,
            scale: auto_scale,
            mode,
            name: media::file_stem(path),
            key_on: !has_alpha && matches!(mode, PicMode::Character | PicMode::Thing),
            skip_empty: true,
            skip_repeats: true,
            solid: false,
            rpgm: cols == 3,
            fit_w: if small.w > 64 * TS && mode == PicMode::Map { 40 } else { 0 },
            use_palette: false,
            grid_x: 0,
            grid_y: 0,
            gap: 0,
            cache_key: None,
            img: Img::new(TS, TS),
            tex: None,
            stats: String::new(),
            can_import: false,
            frames: vec![],
            cut_by_hand: false,
        })
    }

    fn prepare(&mut self, ctx: &egui::Context, proj: &Project) {
        let key = (self.scale, self.mode, self.fit_w, self.key_on, self.use_palette, self.grid_x, self.grid_y, self.gap);
        if self.cache_key == Some(key) {
            return;
        }
        self.cache_key = Some(key);
        let mut img = media::shrink_by(&self.src, self.scale);
        if self.key_on {
            let k = self.key;
            media::make_transparent(&mut img, k);
        }
        if self.mode != PicMode::Shrink {
            img = media::regrid(&img, self.grid_x, self.grid_y, self.gap);
        }
        match self.mode {
            PicMode::Map if self.fit_w > 0 && self.fit_w * TS < img.w => {
                let nw = self.fit_w * TS;
                let nh = (img.h * nw / img.w).max(1);
                img = media::resize_area(&img, nw, nh);
            }
            PicMode::Shrink => img = media::fit_into(&img, TS, TS),
            _ => {}
        }
        if self.use_palette {
            media::snap_to_palette(&mut img, &crate::art::default_palette());
        }
        self.img = img;
        let ci = ColorImage::from_rgba_unmultiplied([self.img.w, self.img.h], &self.img.to_rgba_bytes());
        match &mut self.tex {
            Some(t) => t.set(ci, TextureOptions::NEAREST),
            None => self.tex = Some(ctx.load_texture("pic_import", ci, TextureOptions::NEAREST)),
        }
        self.update_stats(proj);
    }

    fn update_stats(&mut self, proj: &Project) {
        let existing: HashSet<Vec<u32>> = proj.tiles.iter().map(|t| tile_key(t.img())).collect();
        let (cols, rows, squares) = media::cut_squares(&self.img);
        self.frames.clear();
        self.can_import = true;
        self.stats = match self.mode {
            PicMode::Tiles => {
                let mut seen = HashSet::new();
                let (mut new, mut blank, mut repeat) = (0, 0, 0);
                for s in &squares {
                    if self.skip_empty && media::is_blank(s) {
                        blank += 1;
                        continue;
                    }
                    let k = tile_key(s);
                    if self.skip_repeats && (existing.contains(&k) || !seen.insert(k)) {
                        repeat += 1;
                        continue;
                    }
                    new += 1;
                }
                self.can_import = new > 0;
                let mut s = format!("Adds {new} new tile{}", if new == 1 { "" } else { "s" });
                if blank + repeat > 0 {
                    s += &format!(" ({blank} empty and {repeat} repeated squares skipped)");
                }
                s
            }
            PicMode::Character => {
                self.frames = character_frames(&self.img, self.rpgm);
                format!("Makes a character from a {cols}×{rows} sheet")
            }
            PicMode::Thing => {
                self.frames = squares.into_iter().filter(|s| !media::is_blank(s)).collect();
                self.can_import = !self.frames.is_empty();
                if self.frames.is_empty() {
                    "The picture is empty.".into()
                } else {
                    format!("Makes a thing with {} frame{}", self.frames.len(), if self.frames.len() == 1 { "" } else { "s" })
                }
            }
            PicMode::Shrink => {
                self.frames = vec![self.img.clone()];
                "Makes one 16×16 thing".into()
            }
            PicMode::Map => {
                let mut uniq = HashSet::new();
                for s in &squares {
                    if !media::is_blank(s) {
                        let k = tile_key(s);
                        if !existing.contains(&k) {
                            uniq.insert(k);
                        }
                    }
                }
                let new = uniq.len();
                if new > MAX_NEW_TILES {
                    self.can_import = false;
                    format!("{cols}×{rows} map, but it needs {new} different tiles (max {MAX_NEW_TILES}). Shrink it, or use pixel art that lines up with a 16×16 grid.")
                } else if cols > 256 || rows > 256 {
                    self.can_import = false;
                    format!("The map would be {cols}×{rows}. The largest is 256×256: shrink it.")
                } else {
                    format!("Makes a {cols}×{rows} map with {new} new tile{}", if new == 1 { "" } else { "s" })
                }
            }
        };
    }

    /// Returns false when the window should close.
    pub fn show(&mut self, ctx: &egui::Context, proj: &mut Project, sh: &mut Shared) -> bool {
        self.prepare(ctx, proj);
        let mut keep = true;
        let mut do_import = false;
        let mut open = true;
        egui::Window::new("📥 Import picture")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .open(&mut open)
            .show(ctx, |ui| {
                ui.horizontal_top(|ui| {
                    // Preview
                    ui.vertical(|ui| {
                        let box_size = vec2(420.0, 340.0);
                        let (rect, _) = ui.allocate_exact_size(box_size, egui::Sense::hover());
                        let p = ui.painter_at(rect);
                        p.rect_filled(rect, 4.0, Color32::from_rgb(20, 21, 27));
                        let (w, h) = (self.img.w as f32, self.img.h as f32);
                        let mut s = ((box_size.x - 12.0) / w).min((box_size.y - 12.0) / h);
                        if s >= 1.0 {
                            s = s.floor().min(16.0);
                        }
                        let r = Rect::from_center_size(rect.center(), vec2(w * s, h * s));
                        sprite_editor::checker(&p, r, 6.0);
                        if let Some(t) = &self.tex {
                            p.image(t.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                        }
                        let cell = TS as f32 * s;
                        if self.mode != PicMode::Shrink && cell >= 5.0 {
                            let stroke = egui::Stroke::new(1.0, Color32::from_rgba_unmultiplied(120, 200, 255, 90));
                            let mut x = r.min.x + cell;
                            while x < r.max.x - 0.5 {
                                p.line_segment([pos2(x, r.min.y), pos2(x, r.max.y)], stroke);
                                x += cell;
                            }
                            let mut y = r.min.y + cell;
                            while y < r.max.y - 0.5 {
                                p.line_segment([pos2(r.min.x, y), pos2(r.max.x, y)], stroke);
                                y += cell;
                            }
                        }
                        let fname = self.path.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
                        hint(ui, &format!("{fname}  ·  {}×{} pixels", self.src.w, self.src.h));
                        if !self.frames.is_empty() && matches!(self.mode, PicMode::Character | PicMode::Thing | PicMode::Shrink) {
                            ui.add_space(4.0);
                            ui.horizontal_wrapped(|ui| {
                                let labels = ["⬇", "⬇", "⬆", "⬆", "⬅", "⬅", "➡", "➡"];
                                for (i, f) in self.frames.iter().take(24).enumerate() {
                                    ui.vertical(|ui| {
                                        let (r, _) = ui.allocate_exact_size(vec2(40.0, 40.0), egui::Sense::hover());
                                        sprite_editor::checker(ui.painter(), r, 5.0);
                                        sprite_editor::draw_img(ui.painter(), r, f, 255);
                                        if self.mode == PicMode::Character {
                                            ui.label(RichText::new(labels[i % 8]).small().weak());
                                        }
                                    });
                                }
                            });
                        }
                    });
                    ui.separator();
                    // Options
                    ui.vertical(|ui| {
                        ui.set_width(330.0);
                        section(ui, "Import as");
                        for m in PicMode::ALL {
                            ui.radio_value(&mut self.mode, m, m.label()).on_hover_text(m.help());
                        }
                        ui.add_space(2.0);
                        hint(ui, self.mode.help());
                        if ui.button("✂ Cut out the pieces yourself...").on_hover_text("For a texture sheet: one big picture with many textures on it. Drag a box around each one.").clicked() {
                            self.cut_by_hand = true;
                        }
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.label(match self.mode {
                                PicMode::Tiles => "Tile names:",
                                PicMode::Map => "Map name:",
                                _ => "Name:",
                            });
                            ui.add(egui::TextEdit::singleline(&mut self.name).desired_width(170.0));
                        });
                        ui.horizontal(|ui| {
                            ui.label("Pixel size:");
                            ui.add(egui::DragValue::new(&mut self.scale).range(1..=8).suffix("×"));
                            if self.auto_scale > 1 {
                                tip(ui, &format!("This picture looks {}× enlarged, so it is shrunk back to real pixels.", self.auto_scale));
                            } else {
                                tip(ui, "If your pixel art was saved bigger (each pixel as 2×2, 3×3...), set how big here.");
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut self.key_on, "Make this color see-through:");
                            let [r, g, b, _] = split(self.key);
                            let (rect, _) = ui.allocate_exact_size(vec2(18.0, 18.0), egui::Sense::hover());
                            ui.painter().rect_filled(rect, 3.0, Color32::from_rgb(r, g, b));
                            ui.painter().rect_stroke(rect, 3.0, egui::Stroke::new(1.0, Color32::GRAY));
                        });
                        hint(ui, "(the color in the top-left corner: for backgrounds)");
                        if self.mode != PicMode::Shrink {
                            ui.horizontal(|ui| {
                                ui.label("Grid starts at x");
                                ui.add(egui::DragValue::new(&mut self.grid_x).range(0..=64));
                                ui.label("y");
                                ui.add(egui::DragValue::new(&mut self.grid_y).range(0..=64));
                                ui.label("gap");
                                ui.add(egui::DragValue::new(&mut self.gap).range(0..=32));
                                tip(ui, "For sheets with a border or space between the squares. Change these until every square in the preview looks right.");
                            });
                        }
                        match self.mode {
                            PicMode::Tiles => {
                                let mut c = false;
                                c |= ui.checkbox(&mut self.skip_empty, "Skip empty squares").changed();
                                c |= ui.checkbox(&mut self.skip_repeats, "Skip squares that are already tiles").changed();
                                ui.checkbox(&mut self.solid, "🚧 New tiles are solid (can't walk through)");
                                if c {
                                    self.stats.clear();
                                    self.update_stats(proj);
                                }
                            }
                            PicMode::Character => {
                                ui.label("Row order:");
                                let mut c = false;
                                c |= ui.radio_value(&mut self.rpgm, false, "Down, Up, Left, Right").changed();
                                c |= ui.radio_value(&mut self.rpgm, true, "Down, Left, Right, Up  (common sheets)").changed();
                                if c {
                                    self.update_stats(proj);
                                }
                            }
                            PicMode::Map => {
                                ui.horizontal(|ui| {
                                    ui.label("Shrink to");
                                    ui.add(egui::DragValue::new(&mut self.fit_w).range(0..=256).suffix(" tiles wide"));
                                    tip(ui, "0 = keep the size. Shrink big pictures so the map doesn't need too many tiles.");
                                });
                            }
                            _ => {}
                        }
                        if sh.advanced || self.mode == PicMode::Shrink {
                            ui.checkbox(&mut self.use_palette, "Use the editor's color palette");
                        }
                        ui.separator();
                        let col = if self.can_import { Color32::from_rgb(140, 220, 150) } else { Color32::from_rgb(240, 140, 120) };
                        ui.label(RichText::new(&self.stats).color(col));
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let b = egui::Button::new(RichText::new("📥 Import").strong());
                            if ui.add_enabled(self.can_import, b).clicked() {
                                do_import = true;
                            }
                            if ui.button("Cancel").clicked() {
                                keep = false;
                            }
                        });
                    });
                });
            });
        if do_import {
            match self.apply(proj, sh) {
                Ok(msg) => {
                    sh.tex.dirty = true;
                    sh.changed();
                    sh.set_status(msg, ctx);
                    keep = false;
                }
                Err(e) => sh.set_status(e, ctx),
            }
        }
        keep && open
    }

    fn apply(&self, proj: &mut Project, sh: &mut Shared) -> Result<String, String> {
        let base = if self.name.trim().is_empty() { "Imported".to_string() } else { self.name.trim().to_string() };
        match self.mode {
            PicMode::Tiles => {
                let mut existing: HashSet<Vec<u32>> = proj.tiles.iter().map(|t| tile_key(t.img())).collect();
                let (_, _, squares) = media::cut_squares(&self.img);
                let mut first = None;
                let mut n = 0;
                for s in squares {
                    if self.skip_empty && media::is_blank(&s) {
                        continue;
                    }
                    if self.skip_repeats && !existing.insert(tile_key(&s)) {
                        continue;
                    }
                    let name = Project::unique_name(proj.tiles.iter().map(|t| t.name.clone()), &format!("{base} {}", n + 1));
                    proj.tiles.push(Tile { name, frames: vec![s], solid: self.solid, ..Default::default() });
                    first.get_or_insert(proj.tiles.len() - 1);
                    n += 1;
                }
                if let Some(i) = first {
                    sh.goto = Some(Goto::EditTile(i));
                }
                Ok(format!("Added {n} tiles."))
            }
            PicMode::Character | PicMode::Thing | PicMode::Shrink => {
                let character = self.mode == PicMode::Character;
                let name = Project::unique_name(proj.sprites.iter().map(|s| s.name.clone()), &base);
                let fps = if !character && self.frames.len() > 1 { 4.0 } else { 0.0 };
                let kind = if character { SpriteKind::Character } else { SpriteKind::Object };
                proj.sprites.push(Sprite { name: name.clone(), kind, frames: self.frames.clone(), fps, back: false });
                sh.goto = Some(Goto::EditSprite(proj.sprites.len() - 1));
                Ok(format!("Added \"{name}\"."))
            }
            PicMode::Map => {
                let (cols, rows, squares) = media::cut_squares(&self.img);
                let mut index: HashMap<Vec<u32>, i32> = HashMap::new();
                for (i, t) in proj.tiles.iter().enumerate() {
                    index.entry(tile_key(t.img())).or_insert(i as i32);
                }
                let mname = Project::unique_name(proj.maps.iter().map(|m| m.name.clone()), &base);
                let mut m = Map::new(&mname, cols, rows, -1);
                let mut added = 0;
                for (i, s) in squares.into_iter().enumerate() {
                    if media::is_blank(&s) {
                        continue;
                    }
                    let k = tile_key(&s);
                    let t = match index.get(&k) {
                        Some(&t) => t,
                        None => {
                            added += 1;
                            let name = Project::unique_name(proj.tiles.iter().map(|t| t.name.clone()), &format!("{mname} {added}"));
                            proj.tiles.push(Tile { name, frames: vec![s], ..Default::default() });
                            let t = proj.tiles.len() as i32 - 1;
                            index.insert(k, t);
                            t
                        }
                    };
                    m.ground[i] = t;
                }
                proj.maps.push(m);
                sh.goto = Some(Goto::Map(proj.maps.len() - 1));
                Ok(format!("Made the map \"{mname}\" ({cols}×{rows}) with {added} new tiles. Use the Walls tool to mark where you can't walk."))
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Import from another project
// ---------------------------------------------------------------------------

#[derive(Default, Clone)]
pub struct MergeSel {
    pub maps: Vec<bool>,
    pub sprites: Vec<bool>,
    pub tiles: Vec<bool>,
    pub songs: Vec<bool>,
}

impl MergeSel {
    #[cfg_attr(not(debug_assertions), allow(dead_code))] // (the tests take everything)
    pub fn all(p: &Project) -> MergeSel {
        MergeSel { maps: vec![true; p.maps.len()], sprites: vec![true; p.sprites.len()], tiles: vec![true; p.tiles.len()], songs: vec![true; p.songs.len()] }
    }
    fn none(p: &Project) -> MergeSel {
        MergeSel { maps: vec![false; p.maps.len()], sprites: vec![false; p.sprites.len()], tiles: vec![false; p.tiles.len()], songs: vec![false; p.songs.len()] }
    }
    fn count(&self) -> usize {
        [&self.maps, &self.sprites, &self.tiles, &self.songs].iter().map(|v| v.iter().filter(|b| **b).count()).sum()
    }
}

fn same_song(a: &Song, b: &Song) -> bool {
    serde_json::to_string(a).ok() == serde_json::to_string(b).ok()
}

/// Copy the chosen parts of `src` into `dst`. Maps bring the tiles, characters and songs they use.
/// Identical things already in `dst` are reused; name clashes get a new name.
pub fn merge_project(dst: &mut Project, src: &Project, sel: &MergeSel) -> String {
    let pick = |v: &Vec<bool>, i: usize| v.get(i).copied().unwrap_or(false);
    let maps: Vec<usize> = (0..src.maps.len()).filter(|&i| pick(&sel.maps, i)).collect();

    // What the chosen maps need.
    let mut need_tiles: Vec<bool> = (0..src.tiles.len()).map(|i| pick(&sel.tiles, i)).collect();
    let mut need_sprites: HashSet<String> = (0..src.sprites.len()).filter(|&i| pick(&sel.sprites, i)).map(|i| src.sprites[i].name.clone()).collect();
    let mut need_songs: HashSet<String> = (0..src.songs.len()).filter(|&i| pick(&sel.songs, i)).map(|i| src.songs[i].name.clone()).collect();
    for &mi in &maps {
        let m = &src.maps[mi];
        for layer in [&m.ground, &m.decor, &m.above] {
            for &v in layer.iter() {
                if v >= 0 && (v as usize) < need_tiles.len() {
                    need_tiles[v as usize] = true;
                }
            }
        }
        for o in &m.objects {
            if !o.sprite.is_empty() {
                need_sprites.insert(o.sprite.clone());
            }
        }
        if !m.music.is_empty() {
            need_songs.insert(m.music.clone());
        }
    }

    // Tiles
    let (mut t_new, mut t_reused) = (0, 0);
    let mut tile_map: HashMap<i32, i32> = HashMap::new();
    for (i, t) in src.tiles.iter().enumerate() {
        if !need_tiles[i] {
            continue;
        }
        let same = dst.tiles.iter().position(|d| d.frames == t.frames && d.solid == t.solid && d.above == t.above);
        let idx = match same {
            Some(j) => {
                t_reused += 1;
                j
            }
            None => {
                let mut nt = t.clone();
                nt.name = Project::unique_name(dst.tiles.iter().map(|x| x.name.clone()), &t.name);
                dst.tiles.push(nt);
                t_new += 1;
                dst.tiles.len() - 1
            }
        };
        tile_map.insert(i as i32, idx as i32);
    }

    // Characters & things
    let mut s_new = 0;
    let mut sprite_names: HashMap<String, String> = HashMap::new();
    for s in &src.sprites {
        if !need_sprites.contains(&s.name) {
            continue;
        }
        match dst.sprite_index(&s.name) {
            Some(j) if dst.sprites[j].frames == s.frames && dst.sprites[j].kind == s.kind => {
                sprite_names.insert(s.name.clone(), s.name.clone());
            }
            _ => {
                let mut ns = s.clone();
                ns.name = Project::unique_name(dst.sprites.iter().map(|x| x.name.clone()), &s.name);
                sprite_names.insert(s.name.clone(), ns.name.clone());
                dst.sprites.push(ns);
                s_new += 1;
            }
        }
    }

    // Songs
    let mut m_new = 0;
    let mut song_names: HashMap<String, String> = HashMap::new();
    for s in &src.songs {
        if !need_songs.contains(&s.name) {
            continue;
        }
        match dst.song_index(&s.name) {
            Some(j) if same_song(&dst.songs[j], s) => {
                song_names.insert(s.name.clone(), s.name.clone());
            }
            _ => {
                let mut ns = s.clone();
                ns.name = Project::unique_name(dst.songs.iter().map(|x| x.name.clone()), &s.name);
                song_names.insert(s.name.clone(), ns.name.clone());
                dst.songs.push(ns);
                m_new += 1;
            }
        }
    }

    // Maps
    let mut map_names: HashMap<String, String> = HashMap::new();
    let mut taken: Vec<String> = dst.maps.iter().map(|m| m.name.clone()).collect();
    for &mi in &maps {
        let n = Project::unique_name(taken.iter().cloned(), &src.maps[mi].name);
        taken.push(n.clone());
        map_names.insert(src.maps[mi].name.clone(), n);
    }
    for &mi in &maps {
        let mut m = src.maps[mi].clone();
        m.name = map_names[&src.maps[mi].name].clone();
        for layer in [&mut m.ground, &mut m.decor, &mut m.above] {
            for v in layer.iter_mut() {
                if *v >= 0 {
                    *v = *tile_map.get(v).unwrap_or(&-1);
                }
            }
        }
        for o in &mut m.objects {
            if let Some(n) = sprite_names.get(&o.sprite) {
                o.sprite = n.clone();
            }
            if let Some(v) = o.params.get_mut("map") {
                if let Some(n) = map_names.get(v.as_str()) {
                    *v = n.clone();
                }
            }
        }
        if let Some(n) = song_names.get(&m.music) {
            m.music = n.clone();
        }
        dst.maps.push(m);
    }
    let mut parts = Vec::new();
    if !maps.is_empty() {
        parts.push(format!("{} map{}", maps.len(), if maps.len() == 1 { "" } else { "s" }));
    }
    if t_new > 0 {
        parts.push(format!("{t_new} tiles"));
    }
    if s_new > 0 {
        parts.push(format!("{s_new} characters & things"));
    }
    if m_new > 0 {
        parts.push(format!("{m_new} songs"));
    }
    let mut msg = if parts.is_empty() { "Nothing new to add: you already have all of it.".to_string() } else { format!("Imported {}.", parts.join(", ")) };
    if t_reused > 0 && !parts.is_empty() {
        msg += &format!(" ({t_reused} tiles were already here.)");
    }
    msg
}

pub struct ProjImport {
    path: PathBuf,
    other: Project,
    sel: MergeSel,
}

impl ProjImport {
    pub fn open(path: &Path) -> Result<ProjImport, String> {
        let other = Project::load(path)?;
        let sel = MergeSel::none(&other);
        Ok(ProjImport { path: path.to_path_buf(), other, sel })
    }

    fn group(ui: &mut egui::Ui, title: &str, names: Vec<String>, sel: &mut Vec<bool>) {
        let n = sel.iter().filter(|b| **b).count();
        egui::CollapsingHeader::new(format!("{title}  ({n}/{})", sel.len())).id_salt(title).default_open(names.len() <= 12).show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.small_button("All").clicked() {
                    sel.iter_mut().for_each(|b| *b = true);
                }
                if ui.small_button("None").clicked() {
                    sel.iter_mut().for_each(|b| *b = false);
                }
            });
            egui::ScrollArea::vertical().id_salt(("pi", title)).max_height(150.0).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (i, name) in names.iter().enumerate() {
                        ui.checkbox(&mut sel[i], name);
                    }
                });
            });
        });
    }

    pub fn show(&mut self, ctx: &egui::Context, proj: &mut Project, sh: &mut Shared) -> bool {
        let mut keep = true;
        let mut open = true;
        egui::Window::new("📥 Import from another project")
            .collapsible(false)
            .resizable(false)
            .default_width(520.0)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .open(&mut open)
            .show(ctx, |ui| {
                ui.set_width(520.0);
                let fname = self.path.file_stem().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
                ui.label(RichText::new(format!("From \"{fname}\": pick what to copy into your game.")).strong());
                hint(ui, "Tiles, characters and songs that a map uses come with it automatically.");
                ui.add_space(4.0);
                let o = &self.other;
                Self::group(ui, "🗺 Maps", o.maps.iter().map(|m| format!("{} ({}×{})", m.name, m.w, m.h)).collect(), &mut self.sel.maps);
                Self::group(ui, "👤 Characters & things", o.sprites.iter().map(|s| s.name.clone()).collect(), &mut self.sel.sprites);
                Self::group(ui, "⬛ Tiles", o.tiles.iter().map(|t| t.name.clone()).collect(), &mut self.sel.tiles);
                Self::group(ui, "🎵 Songs", o.songs.iter().map(|s| s.name.clone()).collect(), &mut self.sel.songs);
                ui.separator();
                ui.horizontal(|ui| {
                    let n = self.sel.count();
                    if ui.add_enabled(n > 0, egui::Button::new(RichText::new("📥 Import").strong())).clicked() {
                        let msg = merge_project(proj, &self.other, &self.sel);
                        sh.tex.dirty = true;
                        sh.changed();
                        sh.set_status(msg, ctx);
                        keep = false;
                    }
                    if ui.button("Cancel").clicked() {
                        keep = false;
                    }
                });
            });
        keep && open
    }
}

// ---------------------------------------------------------------------------
// The app-level import / export state
// ---------------------------------------------------------------------------

struct MusicJob {
    name: String,
    rx: Receiver<Result<(Song, String), String>>,
}

#[derive(Default)]
pub struct IoState {
    pic: Option<PicImport>,
    proj_import: Option<ProjImport>,
    music: Option<MusicJob>,
    /// A file window is open for this request.
    asking: Option<(IoReq, filedlg::Pending)>,
    sheet: Option<sheet_slicer::SheetSlicer>,
}

/// Is this a file we know how to import?
pub fn importable(p: &Path) -> bool {
    let e = media::ext_of(p);
    media::PICTURE_EXTS.contains(&e.as_str()) || media::MIDI_EXTS.contains(&e.as_str()) || media::AUDIO_EXTS.contains(&e.as_str()) || e == "rpgproj"
}

fn export_dir(sh: &Shared) -> PathBuf {
    sh.base_dir.join("export")
}

impl IoState {
    pub fn import_file(&mut self, path: &Path, mode: Option<PicMode>, ctx: &egui::Context, proj: &mut Project, sh: &mut Shared) {
        let e = media::ext_of(path);
        if media::PICTURE_EXTS.contains(&e.as_str()) {
            match PicImport::open(path, mode) {
                Ok(p) => self.pic = Some(p),
                Err(err) => sh.set_status(err, ctx),
            }
        } else if media::MIDI_EXTS.contains(&e.as_str()) || media::AUDIO_EXTS.contains(&e.as_str()) {
            self.start_music(path, ctx, proj, sh);
        } else if e == "rpgproj" {
            match ProjImport::open(path) {
                Ok(p) => self.proj_import = Some(p),
                Err(err) => sh.set_status(err, ctx),
            }
        } else {
            sh.set_status(format!("Can't import .{e} files. Pictures: PNG, JPG, BMP. Music: MIDI, WAV, MP3, OGG, FLAC."), ctx);
        }
    }

    fn start_music(&mut self, path: &Path, ctx: &egui::Context, proj: &mut Project, sh: &mut Shared) {
        let name = media::file_stem(path);
        let p = path.to_path_buf();
        if media::MIDI_EXTS.contains(&media::ext_of(path).as_str()) {
            let r = std::fs::read(&p).map_err(|e| format!("Could not open {}: {e}", p.display())).and_then(|b| media::midi_to_song(&b, &name));
            Self::finish_music(r, ctx, proj, sh);
            return;
        }
        // Recorded audio can take a few seconds to decode: do it in the background.
        let (tx, rx) = channel();
        let n2 = name.clone();
        let _ = std::thread::Builder::new().name("music-import".into()).spawn(move || {
            let r = media::decode_audio(&p).map(|(clip, cut)| {
                let secs = clip.seconds();
                let song = media::song_from_clip(&n2, clip);
                let mut rep = format!("recorded audio, {}:{:02}", secs as u32 / 60, secs as u32 % 60);
                if cut {
                    rep += &format!(" (cut to {} minutes)", media::MAX_CLIP_SECS / 60);
                }
                (song, rep)
            });
            let _ = tx.send(r);
        });
        self.music = Some(MusicJob { name, rx });
    }

    fn finish_music(r: Result<(Song, String), String>, ctx: &egui::Context, proj: &mut Project, sh: &mut Shared) {
        match r {
            Ok((mut song, report)) => {
                song.name = Project::unique_name(proj.songs.iter().map(|s| s.name.clone()), &song.name);
                let msg = format!("Imported \"{}\": {report}.", song.name);
                proj.songs.push(song);
                sh.goto = Some(Goto::Song(proj.songs.len() - 1));
                sh.changed();
                sh.set_status(msg, ctx);
            }
            Err(e) => sh.set_status(e, ctx),
        }
    }

    /// Ask for a file if the request needs one. `show` carries on when it is chosen.
    pub fn handle(&mut self, req: IoReq, ctx: &egui::Context, proj: &mut Project, sh: &mut Shared) {
        let exports = export_dir(sh);
        let save = |title: &str, filter: Filter, name: String| filedlg::save_file(title, &[filter], &name, Some(&exports));
        let title = safe_name(&proj.settings.title);
        let pending = match &req {
            IoReq::ImportFile(p) => {
                let p = p.clone();
                return self.import_file(&p, None, ctx, proj, sh);
            }
            IoReq::ImportPicture(_) => filedlg::open_file("Import a picture", &[PICTURE_FILTER]),
            IoReq::OpenSheet => filedlg::open_file("Open a texture sheet", &[PICTURE_FILTER]),
            IoReq::ReplaceFrames(..) => filedlg::open_file("Replace frames from a picture", &[PICTURE_FILTER]),
            IoReq::ImportMusic => filedlg::open_file("Import music", &[MUSIC_FILTER]),
            IoReq::ImportProject => filedlg::open_file("Import from another project", &[PROJECT_FILTER]),
            IoReq::BuildGame => save("Build your game", GAME_FILTER, format!("{title}.{GAME_EXT}")),
            IoReq::BuildSite => save("Save the website", ("Website", &["html"]), format!("{title}.html")),
            IoReq::BuildAndroid => save("Save the Android app", ("Android app", &["apk"]), format!("{title}.apk")),
            IoReq::BuildIos => save("Save the iPhone project", ("Zip", &["zip"]), format!("{title} for iPhone.zip")),
            IoReq::ExportMapPicture(mi) => {
                let Some(m) = proj.maps.get(*mi) else { return };
                save("Save the map as a picture", PNG_FILTER, format!("{}.png", safe_name(&m.name)))
            }
            IoReq::ExportTilesPicture => save("Save all tiles as a picture", PNG_FILTER, format!("{title} tiles.png")),
            IoReq::ExportSongMidi(si) => {
                let Some(s) = proj.songs.get(*si) else { return };
                save("Save the song as MIDI", MIDI_FILTER, format!("{}.mid", safe_name(&s.name)))
            }
            IoReq::ExportProjectCopy => filedlg::save_file("Save a copy of the project", &[PROJECT_FILTER], &format!("{title} copy.rpgproj"), Some(&projects_dir(&sh.base_dir))),
            IoReq::SavePicture(_, name) => save("Save as picture", PNG_FILTER, name.clone()),
        };
        self.asking = Some((req, pending));
    }

    /// The user chose a file: do the request with it.
    fn finish(&mut self, req: IoReq, p: PathBuf, ctx: &egui::Context, proj: &mut Project, sh: &mut Shared) {
        let saved = |r: Result<(), String>, sh: &mut Shared| match r {
            Ok(_) => sh.set_status(format!("Saved {}", p.display()), ctx),
            Err(e) => sh.set_status(e, ctx),
        };
        match req {
            IoReq::ImportPicture(mode) => self.import_file(&p, mode, ctx, proj, sh),
            IoReq::ImportFile(_) | IoReq::ImportMusic | IoReq::ImportProject => self.import_file(&p, None, ctx, proj, sh),
            IoReq::OpenSheet => self.open_sheet(&p, ctx, sh),
            IoReq::ReplaceFrames(asset, start) => match media::load_picture(&p) {
                Ok(img) => {
                    let img = media::shrink_by(&img, media::detect_scale(&img));
                    let frames = match asset {
                        sprite_editor::Asset::Tile(i) => proj.tiles.get_mut(i).map(|t| &mut t.frames),
                        sprite_editor::Asset::Sprite(i) => proj.sprites.get_mut(i).map(|s| &mut s.frames),
                    };
                    for (k, f) in frames.into_iter().flatten().skip(start).take((img.w / TS).max(1)).enumerate() {
                        *f = img.crop(k * TS, 0, TS, TS);
                    }
                    sh.tex.dirty = true;
                    sh.changed();
                    sh.set_status("Imported!", ctx);
                }
                Err(e) => sh.set_status(e, ctx),
            },
            IoReq::BuildGame => match crate::exe_build::build_game(proj, &p) {
                Ok(b) => {
                    sh.set_status(format!("Built {} ({:.1} MB). Double-click it to play!", b.path.display(), b.bytes as f64 / 1_048_576.0), ctx);
                    sh.last_build = Some(b);
                }
                Err(e) => sh.set_status(e, ctx),
            },
            IoReq::BuildSite | IoReq::BuildAndroid | IoReq::BuildIos => {
                let r = match req {
                    IoReq::BuildSite => crate::web_export::build_site(proj, &p),
                    IoReq::BuildAndroid => crate::web_export::build_android(proj, &p, &sh.base_dir),
                    _ => crate::web_export::build_ios(proj, &p),
                };
                match r {
                    Ok(b) => {
                        sh.set_status(format!("Built {} ({:.1} MB)", b.path.display(), b.bytes as f64 / 1_048_576.0), ctx);
                        sh.last_build = Some(b);
                    }
                    Err(e) => sh.set_status(e, ctx),
                }
            }
            IoReq::ExportMapPicture(mi) if mi < proj.maps.len() => saved(sprite_editor::save_png(&p, &media::render_map(proj, mi), 2), sh),
            IoReq::ExportTilesPicture => saved(sprite_editor::save_png(&p, &media::tiles_sheet(proj), 1), sh),
            IoReq::ExportSongMidi(si) if si < proj.songs.len() => {
                let s = &proj.songs[si];
                match std::fs::write(&p, media::song_to_midi(s)) {
                    Ok(_) => {
                        let extra = if s.audio.is_some() { " (MIDI only keeps the notes, not the recorded audio)" } else { "" };
                        sh.set_status(format!("Saved {}{extra}", p.display()), ctx);
                    }
                    Err(e) => sh.set_status(format!("Could not save: {e}"), ctx),
                }
            }
            IoReq::ExportMapPicture(_) | IoReq::ExportSongMidi(_) => {}
            IoReq::ExportProjectCopy => saved(proj.save(&p), sh),
            IoReq::SavePicture(img, _) => saved(sprite_editor::save_png(&p, &img, 1), sh),
        }
    }

    /// The texture sheet window gets the shortcut keys before the tab behind it.
    pub fn take_keys(&mut self, ctx: &egui::Context) {
        if let Some(s) = &mut self.sheet {
            s.take_keys(ctx);
        }
    }

    pub fn open_sheet(&mut self, p: &Path, ctx: &egui::Context, sh: &mut Shared) {
        match sheet_slicer::SheetSlicer::open(p) {
            Ok(s) => {
                self.pic = None;
                self.sheet = Some(s);
            }
            Err(e) => sh.set_status(e, ctx),
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, proj: &mut Project, sh: &mut Shared) {
        if let Some((req, pending)) = self.asking.take() {
            match pending.poll() {
                Some(Some(p)) => self.finish(req, p, ctx, proj, sh),
                Some(None) => {}
                None => {
                    self.asking = Some((req, pending));
                    egui::Window::new("Choose a file").collapsible(false).resizable(false).title_bar(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label("Choose a file in the window that just opened...");
                        });
                    });
                    ctx.request_repaint_after(std::time::Duration::from_millis(100));
                }
            }
        }
        if let Some(p) = &mut self.pic {
            let keep = p.show(ctx, proj, sh);
            let cut = std::mem::take(&mut p.cut_by_hand).then(|| p.path.clone());
            if !keep {
                self.pic = None;
            }
            if let Some(path) = cut {
                self.open_sheet(&path, ctx, sh);
            }
        }
        if let Some(s) = &mut self.sheet {
            if !s.show(ctx, proj, sh) {
                self.sheet = None;
            }
        }
        if let Some(p) = &mut self.proj_import {
            if !p.show(ctx, proj, sh) {
                self.proj_import = None;
            }
        }
        if let Some(job) = &self.music {
            match job.rx.try_recv() {
                Ok(r) => {
                    self.music = None;
                    Self::finish_music(r, ctx, proj, sh);
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    egui::Window::new("Loading music").collapsible(false).resizable(false).title_bar(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(format!("Loading \"{}\"...", job.name));
                        });
                    });
                    ctx.request_repaint_after(std::time::Duration::from_millis(100));
                }
                Err(_) => {
                    self.music = None;
                    sh.set_status("Loading the music failed.", ctx);
                }
            }
        }
    }
}

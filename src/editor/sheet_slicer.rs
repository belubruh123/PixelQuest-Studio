//! Texture sheets: one big picture with many textures on it.
//! Cut it into pieces (drag boxes, click squares, or cut everything at once) and
//! turn the pieces into tiles, things, an animation or a character.

use super::*;
use crate::media;
use eframe::egui::{Key, Modifiers, Pos2, Sense, Stroke};
use std::collections::{BTreeSet, HashSet};

/// More pieces than this is a photo, not a texture sheet.
const MAX_PIECES: usize = 4096;

/// One piece of the sheet, in sheet pixels.
#[derive(Clone, PartialEq, Debug)]
pub struct Piece {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// A name typed by the user ("" = the sheet's name and a number).
    pub name: String,
    /// Already added to the game.
    pub done: bool,
}

impl Piece {
    fn new(x: i32, y: i32, w: i32, h: i32) -> Piece {
        Piece { x, y, w, h, name: String::new(), done: false }
    }
    fn same_place(&self, o: &Piece) -> bool {
        (self.x, self.y, self.w, self.h) == (o.x, o.y, o.w, o.h)
    }
    fn has(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
    fn touches(&self, o: &Piece, reach: i32) -> bool {
        self.x < o.x + o.w + reach && o.x < self.x + self.w + reach && self.y < o.y + o.h + reach && o.y < self.y + self.h + reach
    }
    fn join(&mut self, o: &Piece) {
        let (r, b) = ((self.x + self.w).max(o.x + o.w), (self.y + self.h).max(o.y + o.h));
        self.x = self.x.min(o.x);
        self.y = self.y.min(o.y);
        self.w = r - self.x;
        self.h = b - self.y;
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CutTool {
    /// Drag a box (or click a square) to cut out a piece.
    Cut,
    /// Click pieces, or drag a box around them, to select.
    Select,
}

enum Drag {
    Box { from: (i32, i32) },
    Move { from: (i32, i32), old: Vec<(usize, i32, i32)> },
    /// Dragging a corner; this opposite corner stays.
    Corner { piece: usize, fixed: (i32, i32) },
}

#[derive(Default)]
struct Keys {
    delete: bool,
    undo: bool,
    all: bool,
}

pub struct SheetSlicer {
    pub path: PathBuf,
    src: Img,
    /// The sheet after "pixel size" and "see-through color".
    img: Img,
    made_for: Option<(usize, bool, Color)>,
    tex: Option<TextureHandle>,
    /// The picture changed since `tex` was made.
    tex_old: bool,
    pub name: String,
    pub pixel: usize,
    pub key_on: bool,
    pub key: Color,
    pick_key: bool,
    /// The size of one texture on the sheet, where the first one starts, and the space between them.
    pub cell: (i32, i32),
    pub start: (i32, i32),
    pub gap: i32,
    pub snap: bool,
    pub tool: CutTool,
    pub pieces: Vec<Piece>,
    pub sel: BTreeSet<usize>,
    undo: Vec<Vec<Piece>>,
    drag: Option<Drag>,
    keys: Keys,
    /// Big pieces: cut into several tiles (every pixel stays) or shrink into one.
    pub keep_pixels: bool,
    pub solid: bool,
    pub skip_repeats: bool,
    /// Character rows are down, left, right, up (not down, up, left, right).
    pub rpgm: bool,
    zoom: f32,
    pan: egui::Vec2,
    placed: bool,
    note: String,
    first_added: Option<Goto>,
}

/// Put a picture on an empty w×h one: in the middle, standing on the bottom. Too big = shrunk.
fn stand_in(img: &Img, w: usize, h: usize) -> Img {
    let s = (w as f32 / img.w as f32).min(h as f32 / img.h as f32);
    let small;
    let img = if s < 1.0 {
        small = media::resize_area(img, ((img.w as f32 * s).round() as usize).clamp(1, w), ((img.h as f32 * s).round() as usize).clamp(1, h));
        &small
    } else {
        img
    };
    let mut o = Img::new(w, h);
    let (ox, oy) = ((w - img.w) / 2, h - img.h);
    for y in 0..img.h {
        for x in 0..img.w {
            o.px[(oy + y) * w + ox + x] = img.px[y * img.w + x];
        }
    }
    o
}

impl SheetSlicer {
    pub fn open(path: &Path) -> Result<SheetSlicer, String> {
        Ok(SheetSlicer::new(media::load_picture(path)?, path))
    }

    pub fn new(src: Img, path: &Path) -> SheetSlicer {
        let pixel = media::detect_scale(&src);
        // One flat color in all four corners of a picture without transparency: that's a background.
        let (r, b) = (src.w as i32 - 1, src.h as i32 - 1);
        let key = src.px[0];
        let flat = [(r, 0), (0, b), (r, b)].iter().all(|&(x, y)| src.get(x, y) == key);
        let mut s = SheetSlicer {
            path: path.to_path_buf(),
            key_on: flat && !media::has_transparency(&src),
            key,
            img: Img::new(1, 1),
            src,
            made_for: None,
            tex: None,
            tex_old: true,
            name: media::file_stem(path),
            pixel,
            pick_key: false,
            cell: (TS as i32, TS as i32),
            start: (0, 0),
            gap: 0,
            snap: true,
            tool: CutTool::Cut,
            pieces: vec![],
            sel: BTreeSet::new(),
            undo: vec![],
            drag: None,
            keys: Keys::default(),
            keep_pixels: true,
            solid: false,
            skip_repeats: true,
            rpgm: true,
            zoom: 1.0,
            pan: vec2(0.0, 0.0),
            placed: false,
            note: String::new(),
            first_added: None,
        };
        s.rebuild();
        s
    }

    /// Make the working picture again if its settings changed.
    fn rebuild(&mut self) {
        let want = (self.pixel, self.key_on, self.key);
        if self.made_for == Some(want) {
            return;
        }
        self.tex_old = true;
        let resized = self.made_for.map(|m| m.0 != self.pixel).unwrap_or(false);
        self.made_for = Some(want);
        self.img = media::shrink_by(&self.src, self.pixel);
        if self.key_on {
            media::make_transparent(&mut self.img, self.key);
        }
        if resized {
            // The boxes were for another size.
            self.pieces.clear();
            self.sel.clear();
            self.undo.clear();
            self.placed = false;
        }
    }

    fn size(&self) -> (i32, i32) {
        (self.img.w as i32, self.img.h as i32)
    }

    pub fn name_of(&self, i: usize) -> String {
        let base = if self.name.trim().is_empty() { "Texture" } else { self.name.trim() };
        match self.pieces.get(i) {
            Some(p) if !p.name.trim().is_empty() => p.name.trim().to_string(),
            _ => format!("{base} {}", i + 1),
        }
    }

    // ---------------------------------------------------------------- cutting

    fn remember(&mut self) {
        self.undo.push(self.pieces.clone());
        if self.undo.len() > 60 {
            self.undo.remove(0);
        }
    }

    pub fn set_cell(&mut self, w: i32, h: i32) {
        self.cell = (w.max(1), h.max(1));
        // A texture bigger than a tile: most people want one tile from it.
        self.keep_pixels = w.max(h) <= TS as i32;
    }

    /// The square of the grid this pixel is in (pixels in a gap belong to the square before it).
    fn square_at(&self, x: i32, y: i32) -> (i32, i32) {
        ((x - self.start.0).div_euclid(self.cell.0 + self.gap), (y - self.start.1).div_euclid(self.cell.1 + self.gap))
    }

    /// The box between two pixels (both inside it), on the grid if snapping is on.
    pub fn box_between(&self, a: (i32, i32), b: (i32, i32)) -> Option<Piece> {
        let (x0, x1, y0, y1) = (a.0.min(b.0), a.0.max(b.0), a.1.min(b.1), a.1.max(b.1));
        let (x0, y0, x1, y1) = if self.snap {
            let ((c0, r0), (c1, r1)) = (self.square_at(x0, y0), self.square_at(x1, y1));
            let (px, py) = (self.cell.0 + self.gap, self.cell.1 + self.gap);
            (self.start.0 + c0 * px, self.start.1 + r0 * py, self.start.0 + c1 * px + self.cell.0, self.start.1 + r1 * py + self.cell.1)
        } else {
            (x0, y0, x1 + 1, y1 + 1)
        };
        let (w, h) = self.size();
        let (x0, y0, x1, y1) = (x0.max(0), y0.max(0), x1.min(w), y1.min(h));
        (x1 > x0 && y1 > y0).then(|| Piece::new(x0, y0, x1 - x0, y1 - y0))
    }

    /// Add a piece (or find the one that is already there) and select it.
    pub fn add_piece(&mut self, p: Piece) {
        self.rebuild();
        let i = match self.pieces.iter().position(|q| q.same_place(&p)) {
            Some(i) => i,
            None => {
                self.remember();
                self.pieces.push(p);
                self.pieces.len() - 1
            }
        };
        self.sel = BTreeSet::from([i]);
    }

    fn blank(&self, p: &Piece) -> bool {
        (p.y..p.y + p.h).all(|y| (p.x..p.x + p.w).all(|x| alpha(self.img.get(x, y)) == 0))
    }

    /// Replace the pieces by new ones. Names and ✔ marks stay on the ones that didn't move.
    fn set_pieces(&mut self, mut new: Vec<Piece>) {
        for p in &mut new {
            if let Some(old) = self.pieces.iter().find(|o| o.same_place(p)) {
                *p = old.clone();
            }
        }
        self.remember();
        self.pieces = new;
        self.sel.clear();
        self.tool = CutTool::Select;
    }

    /// Cut the whole sheet into squares of the same size. Empty squares are left out.
    pub fn cut_all(&mut self) {
        self.rebuild();
        let (w, h) = self.size();
        let (px, py) = (self.cell.0 + self.gap, self.cell.1 + self.gap);
        let cols = ((w - self.start.0 + self.gap) / px).max(0);
        let rows = ((h - self.start.1 + self.gap) / py).max(0);
        if cols as usize * rows as usize > MAX_PIECES {
            self.note = format!("That makes {} pieces. Choose a bigger texture size first.", cols * rows);
            return;
        }
        let mut v = vec![];
        for r in 0..rows {
            for c in 0..cols {
                let p = Piece::new(self.start.0 + c * px, self.start.1 + r * py, self.cell.0, self.cell.1);
                if !self.blank(&p) {
                    v.push(p);
                }
            }
        }
        self.note = match v.len() {
            0 => format!("No whole {}×{} texture found. Choose another size.", self.cell.0, self.cell.1),
            n => format!("Cut into {n} pieces."),
        };
        if !v.is_empty() {
            self.set_pieces(v);
        }
    }

    /// Use one piece as the example: same size everywhere, lined up with it.
    pub fn cut_like(&mut self, i: usize) {
        let Some(p) = self.pieces.get(i).cloned() else { return };
        self.set_cell(p.w, p.h);
        self.start = (p.x % (p.w + self.gap), p.y % (p.h + self.gap));
        self.cut_all();
    }

    /// Find the pieces by themselves: everything with empty space around it.
    pub fn find_pieces(&mut self) {
        self.rebuild();
        if !media::has_transparency(&self.img) {
            self.key_on = true;
            self.rebuild();
        }
        let (w, h) = (self.img.w, self.img.h);
        let mut seen = vec![false; w * h];
        let mut found: Vec<Piece> = vec![];
        let mut todo = vec![];
        for at in 0..w * h {
            if seen[at] || alpha(self.img.px[at]) == 0 {
                continue;
            }
            seen[at] = true;
            todo.push(at);
            let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
            while let Some(k) = todo.pop() {
                let (x, y) = (k % w, k / w);
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
                for ny in y.saturating_sub(1)..=(y + 1).min(h - 1) {
                    for nx in x.saturating_sub(1)..=(x + 1).min(w - 1) {
                        let n = ny * w + nx;
                        if !seen[n] && alpha(self.img.px[n]) != 0 {
                            seen[n] = true;
                            todo.push(n);
                        }
                    }
                }
            }
            found.push(Piece::new(x0 as i32, y0 as i32, (x1 - x0 + 1) as i32, (y1 - y0 + 1) as i32));
            if found.len() > MAX_PIECES {
                self.note = "Too many tiny pieces: this picture has no clear empty space between its textures. Try \"Cut all\".".into();
                return;
            }
        }
        // Boxes that overlap or touch belong together: a face and its floating hat.
        let mut again = true;
        while std::mem::take(&mut again) {
            let mut i = 0;
            while i < found.len() {
                let mut j = i + 1;
                while j < found.len() {
                    if found[i].touches(&found[j], 1) {
                        let o = found.swap_remove(j);
                        found[i].join(&o);
                        again = true;
                    } else {
                        j += 1;
                    }
                }
                i += 1;
            }
        }
        found.retain(|p| p.w * p.h >= 4);
        reading_order(&mut found);
        self.note = match found.as_slice() {
            [] => "The sheet looks empty.".into(),
            [one] if (one.w, one.h) == self.size() => "The textures touch each other, so they can't be told apart. Use \"Cut all\", or drag boxes.".into(),
            v => format!("Found {} pieces.", v.len()),
        };
        if !found.is_empty() {
            self.set_pieces(found);
        }
    }

    fn delete_selected(&mut self) {
        if self.sel.is_empty() {
            return;
        }
        self.remember();
        let sel = std::mem::take(&mut self.sel);
        let mut i = 0;
        self.pieces.retain(|_| {
            i += 1;
            !sel.contains(&(i - 1))
        });
    }

    // ---------------------------------------------------------------- adding to the game

    /// The selected pieces, or all that were not added yet.
    pub fn chosen(&self) -> Vec<usize> {
        if self.sel.is_empty() {
            (0..self.pieces.len()).filter(|&i| !self.pieces[i].done).collect()
        } else {
            self.sel.iter().copied().filter(|&i| i < self.pieces.len()).collect()
        }
    }

    /// The pixels of a piece. Tiny textures (8×8 sheets) are enlarged to fill a tile.
    fn cut(&self, i: usize) -> Img {
        let p = &self.pieces[i];
        let img = self.img.crop(p.x.max(0) as usize, p.y.max(0) as usize, p.w.max(1) as usize, p.h.max(1) as usize);
        let k = TS / self.cell.0.max(self.cell.1).clamp(1, TS as i32) as usize;
        if k > 1 {
            media::scale_nearest(&img, k)
        } else {
            img
        }
    }

    /// The 16×16 tiles one piece becomes (columns, rows, pictures).
    fn tiles_of(&self, i: usize) -> (usize, usize, Vec<Img>) {
        let img = self.cut(i);
        let (c, r) = if self.keep_pixels { (img.w.div_ceil(TS), img.h.div_ceil(TS)) } else { (1, 1) };
        media::cut_squares(&stand_in(&img, c * TS, r * TS))
    }

    fn mark_done(&mut self, v: &[usize]) {
        for &i in v {
            self.pieces[i].done = true;
        }
        self.sel.clear();
    }

    pub fn add_tiles(&mut self, proj: &mut Project) -> usize {
        let chosen = self.chosen();
        let mut existing: HashSet<Vec<u32>> = proj.tiles.iter().map(|t| t.img().px.clone()).collect();
        let mut names: HashSet<String> = proj.tiles.iter().map(|t| t.name.clone()).collect();
        let (mut n, mut repeats) = (0, 0);
        for &i in &chosen {
            let (_, _, imgs) = self.tiles_of(i);
            let name = self.name_of(i);
            let many = imgs.len() > 1;
            for (k, img) in imgs.into_iter().enumerate() {
                if media::is_blank(&img) {
                    continue;
                }
                if !existing.insert(img.px.clone()) && self.skip_repeats {
                    repeats += 1;
                    continue;
                }
                let want = if many { format!("{name} part {}", k + 1) } else { name.clone() };
                let name = if names.contains(&want) { Project::unique_name(proj.tiles.iter().map(|t| t.name.clone()), &want) } else { want };
                names.insert(name.clone());
                proj.tiles.push(Tile { name, frames: vec![img], solid: self.solid, ..Default::default() });
                self.first_added.get_or_insert(Goto::EditTile(proj.tiles.len() - 1));
                n += 1;
            }
        }
        self.mark_done(&chosen);
        self.note = format!("✔ Added {n} tile{}.", if n == 1 { "" } else { "s" });
        if repeats > 0 {
            self.note += &format!(" {repeats} were already in your game.");
        }
        n
    }

    fn add_sprite(&mut self, proj: &mut Project, name: &str, kind: SpriteKind, frames: Vec<Img>) {
        let name = Project::unique_name(proj.sprites.iter().map(|s| s.name.clone()), name);
        let fps = if kind == SpriteKind::Object && frames.len() > 1 { 4.0 } else { 0.0 };
        proj.sprites.push(Sprite { name, kind, frames, fps, back: false });
        self.first_added.get_or_insert(Goto::EditSprite(proj.sprites.len() - 1));
    }

    pub fn add_things(&mut self, proj: &mut Project) -> usize {
        let chosen: Vec<usize> = self.chosen().into_iter().filter(|&i| !self.blank(&self.pieces[i])).collect();
        for &i in &chosen {
            let (name, img) = (self.name_of(i), stand_in(&self.cut(i), TS, TS));
            self.add_sprite(proj, &name, SpriteKind::Object, vec![img]);
        }
        self.mark_done(&chosen);
        self.note = format!("✔ Added {} thing{}.", chosen.len(), if chosen.len() == 1 { "" } else { "s" });
        chosen.len()
    }

    /// All chosen pieces together: one thing that moves.
    pub fn add_animation(&mut self, proj: &mut Project) {
        let chosen = self.chosen();
        let Some(&first) = chosen.first() else { return };
        let name = self.name_of(first);
        let frames: Vec<Img> = chosen.iter().map(|&i| stand_in(&self.cut(i), TS, TS)).collect();
        self.note = format!("✔ Added \"{name}\" with {} frames.", frames.len());
        self.add_sprite(proj, &name, SpriteKind::Object, frames);
        self.mark_done(&chosen);
    }

    /// One piece that is a whole walking sheet: 4 rows (one per direction), 2 to 4 steps in each.
    pub fn add_character(&mut self, proj: &mut Project) {
        let &[i] = self.chosen().as_slice() else { return };
        let p = &self.pieces[i];
        let sheet = self.img.crop(p.x as usize, p.y as usize, p.w as usize, p.h as usize);
        let ch = (sheet.h / 4).max(1);
        // Steps are usually square, or taller than wide (3 in a row).
        let cols = if sheet.w % ch == 0 && (2..=4).contains(&(sheet.w / ch)) { sheet.w / ch } else { 3 };
        let cw = (sheet.w / cols).max(1);
        let mut tidy = Img::new(cols * TS, 4 * TS);
        for r in 0..4 {
            for c in 0..cols {
                let cell = stand_in(&sheet.crop(c * cw, r * ch, cw, ch), TS, TS);
                media::blit_over(&mut tidy, &cell, (c * TS) as i32, (r * TS) as i32);
            }
        }
        let frames = import_export::character_frames(&tidy, self.rpgm);
        let name = self.name_of(i);
        self.note = format!("✔ Added the character \"{name}\".");
        self.add_sprite(proj, &name, SpriteKind::Character, frames);
        self.mark_done(&[i]);
    }

    // ---------------------------------------------------------------- the window

    /// Take the shortcut keys before the tab behind the window sees them.
    pub fn take_keys(&mut self, ctx: &egui::Context) {
        if ctx.wants_keyboard_input() {
            return;
        }
        ctx.input_mut(|i| {
            self.keys.delete |= delete_pressed(i);
            for k in [Key::Delete, Key::Backspace] {
                i.consume_key(Modifiers::NONE, k);
            }
            self.keys.undo |= i.consume_key(Modifiers::COMMAND, Key::Z);
            self.keys.all |= i.consume_key(Modifiers::COMMAND, Key::A);
        });
    }

    /// Returns false when the window should close.
    pub fn show(&mut self, ctx: &egui::Context, proj: &mut Project, sh: &mut Shared) -> bool {
        self.rebuild();
        if std::mem::take(&mut self.tex_old) {
            let ci = ColorImage::from_rgba_unmultiplied([self.img.w, self.img.h], &self.img.to_rgba_bytes());
            match &mut self.tex {
                Some(t) => t.set(ci, TextureOptions::NEAREST),
                None => self.tex = Some(ctx.load_texture("texture_sheet", ci, TextureOptions::NEAREST)),
            }
        }
        let keys = std::mem::take(&mut self.keys);
        if keys.delete {
            self.delete_selected();
        }
        if keys.undo {
            if let Some(v) = self.undo.pop() {
                self.pieces = v;
                self.sel.clear();
            }
        }
        if keys.all {
            self.sel = (0..self.pieces.len()).collect();
        }
        let (mut open, mut close) = (true, false);
        let size = (ctx.screen_rect().size() - vec2(50.0, 110.0)).max(vec2(640.0, 400.0));
        egui::Window::new("✂ Texture sheet").collapsible(false).resizable(false).fixed_size(size).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).open(&mut open).show(ctx, |ui| {
            ui.set_min_size(size);
            self.toolbar(ui);
            ui.add_space(2.0);
            let h = ui.available_height();
            ui.horizontal_top(|ui| {
                let side = 300.0;
                self.canvas(ui, vec2((ui.available_width() - side - 12.0).max(200.0), h));
                ui.allocate_ui_with_layout(vec2(side, h), egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_width(side);
                    close = self.side(ui, proj, sh);
                });
            });
        });
        if !open || close {
            if let Some(g) = self.first_added.take() {
                sh.goto = Some(g);
            }
            return false;
        }
        true
    }

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.tool, CutTool::Cut, "✂ Cut").on_hover_text("Drag a box around a texture. A click cuts out one square.");
            ui.selectable_value(&mut self.tool, CutTool::Select, "☝ Select").on_hover_text("Click a piece, or drag a box around several. Shift adds more.");
            ui.separator();
            ui.label("Texture size:");
            for n in [8, 16, 24, 32, 48, 64] {
                if ui.selectable_label(self.cell == (n, n), format!("{n}")).on_hover_text(format!("One texture on this sheet is {n}×{n} pixels")).clicked() {
                    self.set_cell(n, n);
                }
            }
            ui.checkbox(&mut self.snap, "Snap").on_hover_text("Boxes jump to the squares. Turn it off to cut out any shape of box.");
            ui.separator();
            if ui.button(RichText::new("# Cut all").strong()).on_hover_text("Cut the whole sheet into squares of this size (empty ones are left out)").clicked() {
                self.cut_all();
            }
            if ui.button(RichText::new("✨ Find pieces").strong()).on_hover_text("Finds every texture that has empty space around it, whatever its size").clicked() {
                self.find_pieces();
            }
            let one = if self.sel.len() == 1 { self.sel.first().copied() } else { None };
            let b = ui.add_enabled(one.is_some(), egui::Button::new("📐 Cut all like this one"));
            if b.on_hover_text("Cut out one texture first. Then the whole sheet is cut in the same size, lined up with it.").clicked() {
                self.cut_like(one.unwrap_or(0));
            }
        });
    }

    fn canvas(&mut self, ui: &mut egui::Ui, size: egui::Vec2) {
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let p = ui.painter_at(rect);
        p.rect_filled(rect, 4.0, Color32::from_rgb(20, 21, 27));
        let (iw, ih) = (self.img.w as f32, self.img.h as f32);
        if !self.placed {
            let fit = ((rect.width() - 24.0) / iw).min((rect.height() - 24.0) / ih);
            self.zoom = if fit >= 1.0 { fit.floor().min(8.0) } else { fit };
            self.pan = (rect.size() - vec2(iw, ih) * self.zoom) / 2.0;
            self.placed = true;
        }
        let pointer = ui.input(|i| i.pointer.interact_pos());
        if resp.hovered() {
            let w = wheel(ui);
            self.pan += w.pan;
            if w.zoom != 1.0 {
                let old = self.zoom;
                self.zoom = (self.zoom * w.zoom).clamp(0.05, 40.0);
                if let Some(at) = pointer {
                    let local = at - rect.min - self.pan;
                    self.pan = at - rect.min - local * (self.zoom / old);
                }
            }
        }
        let space = ui.input(|i| i.key_down(Key::Space)) && !ui.ctx().wants_keyboard_input();
        let panning = resp.dragged_by(egui::PointerButton::Middle) || resp.dragged_by(egui::PointerButton::Secondary) || (space && resp.dragged_by(egui::PointerButton::Primary));
        if panning {
            self.pan += resp.drag_delta();
        }
        let z = self.zoom;
        let origin = rect.min + self.pan;
        let to_px = |q: Pos2| (((q.x - origin.x) / z).floor() as i32, ((q.y - origin.y) / z).floor() as i32);
        let on_screen = |a: &Piece| Rect::from_min_size(origin + vec2(a.x as f32, a.y as f32) * z, vec2(a.w as f32, a.h as f32) * z);

        // The sheet and its grid
        let sheet = Rect::from_min_size(origin, vec2(iw, ih) * z);
        sprite_editor::checker(&p, sheet.intersect(rect), 8.0);
        if let Some(t) = &self.tex {
            p.image(t.id(), sheet, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        let (px, py) = ((self.cell.0 + self.gap) as f32 * z, (self.cell.1 + self.gap) as f32 * z);
        if self.snap && self.tool == CutTool::Cut && px >= 6.0 && py >= 6.0 {
            let line = Stroke::new(1.0, Color32::from_rgba_unmultiplied(120, 200, 255, 70));
            let first = origin + vec2(self.start.0 as f32, self.start.1 as f32) * z;
            let visible = sheet.intersect(rect);
            let grid = p.with_clip_rect(visible);
            for (from, to, step, at, vertical) in [(visible.min.x, visible.max.x, px, first.x, true), (visible.min.y, visible.max.y, py, first.y, false)] {
                let mut k = ((from - at) / step).floor().max(0.0);
                while at + k * step <= to {
                    for edge in [at + k * step, at + k * step + step - self.gap as f32 * z] {
                        if vertical {
                            grid.vline(edge, visible.y_range(), line);
                        } else {
                            grid.hline(visible.x_range(), edge, line);
                        }
                    }
                    k += 1.0;
                }
            }
        }

        // Dragging: draw a box, move the selected pieces, or pull a corner
        let corner_at = |s: &SheetSlicer, q: Pos2| -> Option<Drag> {
            let &i = s.sel.first().filter(|_| s.sel.len() == 1)?;
            let a = s.pieces.get(i)?;
            let r = on_screen(a);
            let (l, t, rt, b) = (a.x, a.y, a.x + a.w - 1, a.y + a.h - 1);
            [(r.left_top(), (rt, b)), (r.right_top(), (l, b)), (r.left_bottom(), (rt, t)), (r.right_bottom(), (l, t))]
                .into_iter()
                .find(|(c, _)| (*c - q).length() < 8.0)
                .map(|(_, fixed)| Drag::Corner { piece: i, fixed })
        };
        let primary = resp.drag_started_by(egui::PointerButton::Primary) && !space;
        if let (true, Some(from)) = (primary && !self.pick_key, ui.input(|i| i.pointer.press_origin())) {
            let at = to_px(from);
            let on_sel = self.sel.iter().any(|&i| self.pieces.get(i).map(|a| a.has(at.0, at.1)).unwrap_or(false));
            self.drag = Some(match corner_at(self, from) {
                Some(d) => {
                    self.remember();
                    d
                }
                None if on_sel => {
                    self.remember();
                    Drag::Move { from: at, old: self.sel.iter().map(|&i| (i, self.pieces[i].x, self.pieces[i].y)).collect() }
                }
                None => Drag::Box { from: at },
            });
        }
        let add_more = ui.input(|i| i.modifiers.shift || i.modifiers.command);
        let now = pointer.map(to_px);
        let (w, h) = self.size();
        let inside = |q: (i32, i32)| (q.0.clamp(0, w - 1), q.1.clamp(0, h - 1));
        let drag = self.drag.take();
        if let (Some(d), Some(now)) = (&drag, now) {
            match d {
                Drag::Box { from } => {
                    let cutting = self.tool == CutTool::Cut;
                    let (a, b) = (inside(*from), inside(now));
                    let free = SheetSlicer::plain_box(a, b);
                    let bx = if cutting { self.box_between(a, b) } else { Some(free) };
                    if let Some(bx) = &bx {
                        let col = if cutting { ACCENT } else { Color32::from_rgb(130, 190, 255) };
                        p.rect(on_screen(bx), 0.0, col.gamma_multiply(0.15), Stroke::new(2.0, col));
                        p.text(on_screen(bx).left_top() - vec2(0.0, 3.0), egui::Align2::LEFT_BOTTOM, format!("{} × {}", bx.w, bx.h), egui::FontId::proportional(13.0), Color32::WHITE);
                    }
                    if resp.drag_stopped() {
                        match bx {
                            Some(bx) if cutting => self.add_piece(bx),
                            Some(bx) => {
                                if !add_more {
                                    self.sel.clear();
                                }
                                self.sel.extend(self.pieces.iter().enumerate().filter(|(_, a)| a.touches(&bx, 0)).map(|(i, _)| i));
                            }
                            None => {}
                        }
                    }
                }
                Drag::Move { from, old } => {
                    let (mut dx, mut dy) = (now.0 - from.0, now.1 - from.1);
                    if self.snap {
                        let (px, py) = (self.cell.0 + self.gap, self.cell.1 + self.gap);
                        dx = (dx as f32 / px as f32).round() as i32 * px;
                        dy = (dy as f32 / py as f32).round() as i32 * py;
                    }
                    // Stop at the edges of the sheet, all together.
                    for &(i, x, y) in old {
                        dx = dx.clamp(-x, (w - self.pieces[i].w - x).max(-x));
                        dy = dy.clamp(-y, (h - self.pieces[i].h - y).max(-y));
                    }
                    for &(i, x, y) in old {
                        (self.pieces[i].x, self.pieces[i].y) = (x + dx, y + dy);
                    }
                }
                Drag::Corner { piece, fixed } => {
                    let i = *piece;
                    if let Some(b) = self.box_between(*fixed, inside(now)) {
                        (self.pieces[i].x, self.pieces[i].y, self.pieces[i].w, self.pieces[i].h) = (b.x, b.y, b.w, b.h);
                    }
                }
            }
        }
        if ui.input(|i| i.pointer.primary_down()) {
            self.drag = drag;
        }
        if resp.clicked() && !space {
            if let Some(at) = now {
                let hit = self.pieces.iter().rposition(|a| a.has(at.0, at.1));
                if self.pick_key {
                    if at == inside(at) {
                        self.key = self.src.get(at.0 * self.pixel as i32, at.1 * self.pixel as i32);
                        self.key_on = true;
                    }
                    self.pick_key = false;
                } else if let Some(i) = hit {
                    if !add_more {
                        self.sel = BTreeSet::from([i]);
                    } else if !self.sel.remove(&i) {
                        self.sel.insert(i);
                    }
                } else if self.tool == CutTool::Cut && self.snap && at == inside(at) {
                    if let Some(b) = self.box_between(at, at) {
                        self.add_piece(b);
                    }
                } else {
                    self.sel.clear();
                }
            }
        }

        // The pieces
        for (i, a) in self.pieces.iter().enumerate() {
            let r = on_screen(a);
            if !r.intersects(rect) {
                continue;
            }
            let on = self.sel.contains(&i);
            let col = if on {
                ACCENT
            } else if a.done {
                Color32::from_rgb(110, 220, 130)
            } else {
                Color32::from_rgb(120, 200, 255)
            };
            p.rect(r, 0.0, if on { ACCENT.gamma_multiply(0.18) } else { Color32::TRANSPARENT }, Stroke::new(if on { 2.0 } else { 1.0 }, col));
            if a.done && r.width() > 18.0 {
                p.text(r.right_top() + vec2(-2.0, 0.0), egui::Align2::RIGHT_TOP, "✔", egui::FontId::proportional(13.0), col);
            }
            if on && self.sel.len() == 1 {
                for c in [r.left_top(), r.right_top(), r.left_bottom(), r.right_bottom()] {
                    p.rect(Rect::from_center_size(c, vec2(8.0, 8.0)), 1.0, Color32::WHITE, Stroke::new(1.0, Color32::BLACK));
                }
            }
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(if panning || space { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Crosshair });
        }
        if self.pieces.is_empty() && self.drag.is_none() {
            let text = if self.pick_key { "Click the background color" } else { "Drag a box around a texture, or press \"Cut all\" or \"Find pieces\"" };
            let g = p.layout_no_wrap(text.into(), egui::FontId::proportional(15.0), Color32::WHITE);
            let r = Rect::from_center_size(pos2(rect.center().x, rect.max.y - 22.0), g.size() + vec2(18.0, 8.0));
            p.rect_filled(r, 6.0, Color32::from_black_alpha(190));
            p.galley(r.min + vec2(9.0, 4.0), g, Color32::WHITE);
        }
    }

    fn plain_box(a: (i32, i32), b: (i32, i32)) -> Piece {
        Piece::new(a.0.min(b.0), a.1.min(b.1), (a.0 - b.0).abs() + 1, (a.1 - b.1).abs() + 1)
    }

    /// The column on the right. Returns true when "Done" was clicked.
    fn side(&mut self, ui: &mut egui::Ui, proj: &mut Project, sh: &mut Shared) -> bool {
        let fname = self.path.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
        hint(ui, &format!("{fname}  ·  {}×{} pixels", self.src.w, self.src.h));
        ui.horizontal(|ui| {
            ui.label("Names start with:");
            ui.add(egui::TextEdit::singleline(&mut self.name).desired_width(150.0));
        });
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.key_on, "Background is see-through:");
            let [r, g, b, _] = split(self.key);
            let (sw, resp) = ui.allocate_exact_size(vec2(22.0, 18.0), Sense::click());
            ui.painter().rect(sw, 3.0, Color32::from_rgb(r, g, b), Stroke::new(1.0, Color32::GRAY));
            if resp.on_hover_text("Click, then click the background color on the sheet").clicked() {
                self.pick_key = true;
            }
        });
        egui::CollapsingHeader::new("Border, space and pixel size").id_salt("sheet_more").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("One texture:");
                let (mut w, mut h) = self.cell;
                let cw = ui.add(egui::DragValue::new(&mut w).range(1..=1024)).changed();
                ui.label("×");
                let ch = ui.add(egui::DragValue::new(&mut h).range(1..=1024)).changed();
                if cw || ch {
                    self.set_cell(w, h);
                }
            });
            ui.horizontal(|ui| {
                ui.label("Starts at x");
                ui.add(egui::DragValue::new(&mut self.start.0).range(0..=1024));
                ui.label("y");
                ui.add(egui::DragValue::new(&mut self.start.1).range(0..=1024));
                ui.label("space");
                ui.add(egui::DragValue::new(&mut self.gap).range(0..=64));
            });
            ui.horizontal(|ui| {
                ui.label("Pixel size:");
                ui.add(egui::DragValue::new(&mut self.pixel).range(1..=8).suffix("×"));
                tip(ui, "If the sheet was saved bigger (each pixel as 2×2, 3×3...), set how big here.");
            });
        });
        ui.separator();

        // What the pieces become
        let chosen = self.chosen();
        let n = chosen.len();
        let what = if self.sel.is_empty() { "new" } else { "selected" };
        section(ui, &if n == 0 { "Cut out a texture first".to_string() } else { format!("Add {n} {what} piece{} as...", if n == 1 { "" } else { "s" }) });
        let mut added = false;
        ui.horizontal_wrapped(|ui| {
            let b = |t: &str| egui::Button::new(RichText::new(t).strong());
            if ui.add_enabled(n > 0, b("⬛ Tiles")).on_hover_text("Ground, walls, roofs: things you paint on the map").clicked() {
                added = self.add_tiles(proj) > 0;
            }
            if ui.add_enabled(n > 0, b("📦 Things")).on_hover_text("Items, chests, signs: each piece is one thing").clicked() {
                added = self.add_things(proj) > 0;
            }
            if ui.add_enabled(n > 1, b("🎞 One animation")).on_hover_text("All these pieces are the frames of one moving thing (select at least 2)").clicked() {
                self.add_animation(proj);
                added = true;
            }
            if ui.add_enabled(n == 1, b("👤 A character")).on_hover_text("Cut out one box around a whole walking sheet: 4 rows (one per direction), 2 to 4 steps in each row").clicked() {
                self.add_character(proj);
                added = true;
            }
        });
        if added {
            sh.tex.dirty = true;
            sh.changed();
            sh.audio.sfx("item");
        }
        let big = chosen.iter().filter_map(|&i| self.pieces.get(i)).any(|p| p.w.max(p.h) > TS as i32);
        if big {
            ui.label("Big pieces as tiles:");
            ui.radio_value(&mut self.keep_pixels, false, "Shrink each into one 16×16 tile");
            ui.radio_value(&mut self.keep_pixels, true, "Keep every pixel: several tiles each");
        }
        ui.checkbox(&mut self.solid, "🚧 Tiles are solid (can't walk through)");
        ui.checkbox(&mut self.skip_repeats, "Skip tiles that are already in the game");
        if n == 1 && self.pieces.get(chosen[0]).map(|p| p.h >= 2 * TS as i32).unwrap_or(false) {
            ui.checkbox(&mut self.rpgm, "Character rows: down, left, right, up").on_hover_text("Turn off for down, up, left, right");
        }
        if !self.note.is_empty() {
            ui.label(RichText::new(&self.note).color(Color32::from_rgb(140, 220, 150)));
        }
        ui.separator();

        // The list of pieces
        let row = 30.0;
        let list_h = (ui.available_height() - 40.0).max(60.0);
        let mut remove = None;
        ui.allocate_ui(vec2(ui.available_width(), list_h), |ui| {
            ui.set_min_height(list_h);
            egui::ScrollArea::vertical().id_salt("sheet_list").auto_shrink([false, false]).show_rows(ui, row, self.pieces.len(), |ui, range| {
                for i in range {
                    let hint_name = self.name_of(i);
                    let on = self.sel.contains(&i);
                    ui.horizontal(|ui| {
                        ui.set_height(row - 5.0);
                        let a = &mut self.pieces[i];
                        let (r, resp) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                        sprite_editor::checker(ui.painter(), r, 6.0);
                        if let Some(t) = &self.tex {
                            let (w, h) = (self.img.w as f32, self.img.h as f32);
                            let uv = Rect::from_min_size(pos2(a.x as f32 / w, a.y as f32 / h), vec2(a.w as f32 / w, a.h as f32 / h));
                            let s = 24.0 / a.w.max(a.h) as f32;
                            ui.painter().image(t.id(), Rect::from_center_size(r.center(), vec2(a.w as f32, a.h as f32) * s), uv, Color32::WHITE);
                        }
                        if on {
                            ui.painter().rect_stroke(r, 2.0, Stroke::new(2.0, ACCENT));
                        }
                        let edit = ui.add(egui::TextEdit::singleline(&mut a.name).hint_text(hint_name).desired_width(140.0));
                        if resp.clicked() || edit.gained_focus() {
                            self.sel = BTreeSet::from([i]);
                        }
                        ui.label(RichText::new(format!("{}×{}", a.w, a.h)).weak().small());
                        if a.done {
                            ui.label(RichText::new("✔").color(Color32::from_rgb(110, 220, 130))).on_hover_text("Added to your game");
                        }
                        if ui.small_button("🗑").clicked() {
                            remove = Some(i);
                        }
                    });
                }
            });
        });
        if let Some(i) = remove {
            self.sel = BTreeSet::from([i]);
            self.delete_selected();
        }
        ui.horizontal(|ui| ui.button(RichText::new("✔ Done").strong()).on_hover_text("Close this window and show the new textures").clicked()).inner
    }
}

/// Like reading a page: row by row, left to right.
fn reading_order(v: &mut Vec<Piece>) {
    v.sort_by_key(|p| (p.y, p.x));
    let mut out: Vec<Piece> = Vec::with_capacity(v.len());
    while !v.is_empty() {
        // One row: everything at about the same height as the first piece (half of it or more).
        let (top, h) = (v[0].y, v[0].h);
        let (mut row, rest): (Vec<Piece>, Vec<Piece>) = v.drain(..).partition(|p| ((p.y + p.h).min(top + h) - p.y.max(top)) * 2 >= p.h.min(h));
        row.sort_by_key(|p| p.x);
        out.extend(row);
        *v = rest;
    }
    *v = out;
}

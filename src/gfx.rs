//! Software pixel renderer: a small framebuffer plus a built-in 5x7 pixel font.

use crate::project::{alpha, split, Color, Img};
use std::sync::OnceLock;

pub struct Frame {
    pub w: usize,
    pub h: usize,
    pub px: Vec<Color>,
}

impl Frame {
    pub fn new(w: usize, h: usize) -> Frame {
        Frame { w, h, px: vec![0x000000ff; w * h] }
    }
    pub fn resize(&mut self, w: usize, h: usize) {
        if self.w != w || self.h != h {
            *self = Frame::new(w, h);
        }
    }
    pub fn clear(&mut self, c: Color) {
        self.px.fill(c | 0xff);
    }
    #[inline]
    pub fn put(&mut self, x: i32, y: i32, c: Color) {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            return;
        }
        let a = alpha(c);
        if a == 0 {
            return;
        }
        let i = y as usize * self.w + x as usize;
        if a == 255 {
            self.px[i] = c;
        } else {
            self.px[i] = blend(self.px[i], c);
        }
    }
    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x + w).min(self.w as i32);
        let y1 = (y + h).min(self.h as i32);
        for yy in y0..y1 {
            for xx in x0..x1 {
                self.put(xx, yy, c);
            }
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        for xx in x..x + w {
            self.put(xx, y, c);
            self.put(xx, y + h - 1, c);
        }
        for yy in y..y + h {
            self.put(x, yy, c);
            self.put(x + w - 1, yy, c);
        }
    }
    /// Draw an image with transparency.
    pub fn blit(&mut self, img: &Img, x: i32, y: i32, flip: bool) {
        for iy in 0..img.h as i32 {
            let sy = y + iy;
            if sy < 0 || sy as usize >= self.h {
                continue;
            }
            for ix in 0..img.w as i32 {
                let sx = x + ix;
                if sx < 0 || sx as usize >= self.w {
                    continue;
                }
                let srcx = if flip { img.w as i32 - 1 - ix } else { ix };
                let c = img.px[(iy as usize) * img.w + srcx as usize];
                self.put(sx, sy, c);
            }
        }
    }
    /// Draw an image mirrored left-right and/or up-down.
    pub fn blit_xy(&mut self, img: &Img, x: i32, y: i32, fx: bool, fy: bool) {
        for iy in 0..img.h as i32 {
            let srcy = if fy { img.h as i32 - 1 - iy } else { iy };
            for ix in 0..img.w as i32 {
                let srcx = if fx { img.w as i32 - 1 - ix } else { ix };
                self.put(x + ix, y + iy, img.px[srcy as usize * img.w + srcx as usize]);
            }
        }
    }
    /// Draw the shape of an image in one color (a hit flash).
    pub fn blit_tint(&mut self, img: &Img, x: i32, y: i32, c: Color) {
        for iy in 0..img.h as i32 {
            for ix in 0..img.w as i32 {
                if alpha(img.px[iy as usize * img.w + ix as usize]) > 0 {
                    self.put(x + ix, y + iy, c);
                }
            }
        }
    }
    /// Draw an image scaled around its bottom center (nearest pixel), e.g. falling into a hole.
    pub fn blit_scaled(&mut self, img: &Img, x: i32, y: i32, scale: f32) {
        if scale <= 0.02 {
            return;
        }
        let (w, h) = (img.w as f32 * scale, img.h as f32 * scale);
        let ox = x as f32 + (img.w as f32 - w) / 2.0;
        let oy = y as f32 + (img.h as f32 - h) * 0.75;
        for iy in 0..h.ceil() as i32 {
            for ix in 0..w.ceil() as i32 {
                let sx = ((ix as f32 / scale) as i32).min(img.w as i32 - 1);
                let sy = ((iy as f32 / scale) as i32).min(img.h as i32 - 1);
                let c = img.px[sy as usize * img.w + sx as usize];
                self.put(ox as i32 + ix, oy as i32 + iy, c);
            }
        }
    }
    /// Draw a picture that is moved, stretched or leaned (see anim.rs). (x, y): its top left corner when it stands still.
    pub fn blit_pose(&mut self, img: &Img, x: i32, y: i32, p: &crate::anim::Pose, tint: Option<Color>) {
        let (w, h) = (img.w as f32, img.h as f32);
        let (ox, oy) = (x as f32 + w / 2.0, y as f32 + h);
        let corners = [p.map(-w / 2.0, 0.0), p.map(w / 2.0, 0.0), p.map(-w / 2.0, -h), p.map(w / 2.0, -h)];
        let min = corners.iter().fold((f32::MAX, f32::MAX), |m, c| (m.0.min(c.0), m.1.min(c.1)));
        let max = corners.iter().fold((f32::MIN, f32::MIN), |m, c| (m.0.max(c.0), m.1.max(c.1)));
        let shine = ((p.shine.clamp(0.0, 1.0) * 255.0) as u32) | 0xffffff00;
        for py in (oy + min.1).floor() as i32..=(oy + max.1).ceil() as i32 {
            let v = (py as f32 + 0.5 - oy - p.dy) / p.sy;
            if v >= 0.0 || v < -h {
                continue;
            }
            for px in (ox + min.0).floor() as i32..=(ox + max.0).ceil() as i32 {
                let u = (px as f32 + 0.5 - ox - p.dx + v * p.lean) / p.sx + w / 2.0;
                if u < 0.0 || u >= w {
                    continue;
                }
                let mut c = img.px[((v + h) as usize).min(img.h - 1) * img.w + u as usize];
                if c & 255 == 0 {
                    continue;
                }
                if shine & 255 > 0 && c & 255 == 255 {
                    c = blend(c, shine);
                }
                if let Some(t) = tint {
                    c = if c & 255 == 255 { blend(c, t) | 255 } else { c };
                }
                self.put(px, py, c);
            }
        }
    }
    /// Darken / tint the whole frame toward a color (used for fades).
    pub fn overlay(&mut self, c: Color, amount: f32) {
        let a = (amount.clamp(0.0, 1.0) * 255.0) as u32;
        if a == 0 {
            return;
        }
        let col = (c & 0xffffff00) | a;
        for p in self.px.iter_mut() {
            *p = blend(*p, col);
        }
    }
    pub fn to_rgba(&self, out: &mut Vec<u8>) {
        out.clear();
        out.reserve(self.px.len() * 4);
        for c in &self.px {
            let [r, g, b, _] = split(*c);
            out.extend_from_slice(&[r, g, b, 255]);
        }
    }
}

#[inline]
pub fn blend(dst: Color, src: Color) -> Color {
    let [dr, dg, db, _] = split(dst);
    let [sr, sg, sb, sa] = split(src);
    let a = sa as u32;
    let ia = 255 - a;
    let r = (sr as u32 * a + dr as u32 * ia) / 255;
    let g = (sg as u32 * a + dg as u32 * ia) / 255;
    let b = (sb as u32 * a + db as u32 * ia) / 255;
    (r << 24) | (g << 16) | (b << 8) | 0xff
}

// ---------------------------------------------------------------------------
// Pixel font
// ---------------------------------------------------------------------------

pub const LINE_H: i32 = 10;

/// Special characters usable in text.
pub const CH_HEART: char = '\u{1}';
pub const CH_HEART_EMPTY: char = '\u{2}';
pub const CH_ARROW_DOWN: char = '\u{3}';
pub const CH_ARROW_RIGHT: char = '\u{4}';
pub const CH_HEART_HALF: char = '\u{5}';

struct Glyph {
    rows: [u8; 8], // bit 4 = leftmost column
    left: u8,
    width: u8,
}

static FONT: OnceLock<Vec<Glyph>> = OnceLock::new();

fn font() -> &'static Vec<Glyph> {
    FONT.get_or_init(|| {
        let mut glyphs = Vec::with_capacity(128);
        for code in 0u8..128 {
            let rows = glyph_rows(code as char);
            let mut bits = [0u8; 8];
            let mut minx = 5;
            let mut maxx = 0;
            for (r, row) in rows.iter().enumerate() {
                for (c, ch) in row.bytes().enumerate().take(5) {
                    if ch == b'#' {
                        bits[r] |= 1 << (4 - c);
                        minx = minx.min(c);
                        maxx = maxx.max(c);
                    }
                }
            }
            let (left, width) = if minx > maxx { (0, 3) } else { (minx as u8, (maxx - minx + 1) as u8) };
            glyphs.push(Glyph { rows: bits, left, width });
        }
        glyphs
    })
}

fn map_char(c: char) -> u8 {
    match c {
        '\u{1}'..='\u{5}' => c as u8,
        ' '..='~' => c as u8,
        '’' | '‘' => b'\'',
        '“' | '”' => b'"',
        '…' => b'.',
        'é' | 'è' | 'ê' => b'e',
        'á' | 'à' | 'â' => b'a',
        _ => b'?',
    }
}

pub fn char_width(c: char) -> i32 {
    let g = &font()[map_char(c) as usize];
    g.width as i32 + 1
}

pub fn text_width(s: &str) -> i32 {
    let w: i32 = s.chars().map(char_width).sum();
    (w - 1).max(0)
}

pub fn draw_char(fb: &mut Frame, x: i32, y: i32, c: char, col: Color) -> i32 {
    let g = &font()[map_char(c) as usize];
    for (r, bits) in g.rows.iter().enumerate() {
        if *bits == 0 {
            continue;
        }
        for cx in 0..g.width {
            let bit = 4 - (g.left + cx);
            if bits & (1 << bit) != 0 {
                fb.put(x + cx as i32, y + r as i32, col);
            }
        }
    }
    g.width as i32 + 1
}

pub fn draw_text(fb: &mut Frame, x: i32, y: i32, s: &str, col: Color) {
    let mut cx = x;
    for c in s.chars() {
        cx += draw_char(fb, cx, y, c, col);
    }
}

/// Text with a 1px dark outline (readable on any background).
pub fn draw_text_outlined(fb: &mut Frame, x: i32, y: i32, s: &str, col: Color, outline: Color) {
    for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        draw_text(fb, x + dx, y + dy, s, outline);
    }
    draw_text(fb, x, y, s, col);
}

/// Word-wrap text to a pixel width. Honors '\n'.
pub fn wrap(text: &str, max_w: i32) -> Vec<String> {
    let mut lines = Vec::new();
    for para in text.split('\n') {
        let mut line = String::new();
        for word in para.split(' ') {
            let candidate = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if text_width(&candidate) <= max_w || line.is_empty() {
                // Very long single word: hard-break it.
                if text_width(&candidate) > max_w && line.is_empty() {
                    let mut part = String::new();
                    for ch in word.chars() {
                        let t = format!("{part}{ch}");
                        if text_width(&t) > max_w && !part.is_empty() {
                            lines.push(part.clone());
                            part.clear();
                        }
                        part.push(ch);
                    }
                    line = part;
                } else {
                    line = candidate;
                }
            } else {
                lines.push(line);
                line = word.to_string();
            }
        }
        lines.push(line);
    }
    lines
}

fn glyph_rows(c: char) -> [&'static str; 8] {
    const E: &str = ".....";
    match c {
        '\u{1}' => [E, ".#.#.", "#####", "#####", ".###.", "..#..", E, E],
        '\u{2}' => [E, ".#.#.", "#.#.#", "#...#", ".#.#.", "..#..", E, E],
        '\u{5}' => [E, ".#.#.", "###.#", "###.#", ".##.", "..#..", E, E],
        '\u{3}' => [E, E, "#####", ".###.", "..#..", E, E, E],
        '\u{4}' => [E, ".#...", ".##..", ".###.", ".##..", ".#...", E, E],
        '!' => ["..#..", "..#..", "..#..", "..#..", "..#..", E, "..#..", E],
        '"' => [".#.#.", ".#.#.", E, E, E, E, E, E],
        '#' => [".#.#.", ".#.#.", "#####", ".#.#.", "#####", ".#.#.", ".#.#.", E],
        '$' => ["..#..", ".####", "#.#..", ".###.", "..#.#", "####.", "..#..", E],
        '%' => ["##...", "##..#", "...#.", "..#..", ".#...", "#..##", "...##", E],
        '&' => [".##..", "#..#.", "#.#..", ".#...", "#.#.#", "#..#.", ".##.#", E],
        '\'' => ["..#..", "..#..", E, E, E, E, E, E],
        '(' => ["...#.", "..#..", ".#...", ".#...", ".#...", "..#..", "...#.", E],
        ')' => [".#...", "..#..", "...#.", "...#.", "...#.", "..#..", ".#...", E],
        '*' => [E, "..#..", "#.#.#", ".###.", "#.#.#", "..#..", E, E],
        '+' => [E, "..#..", "..#..", "#####", "..#..", "..#..", E, E],
        ',' => [E, E, E, E, E, "..#..", "..#..", ".#..."],
        '-' => [E, E, E, ".###.", E, E, E, E],
        '.' => [E, E, E, E, E, E, "..#..", E],
        '/' => [E, "....#", "...#.", "..#..", ".#...", "#....", E, E],
        '0' => [".###.", "#...#", "#..##", "#.#.#", "##..#", "#...#", ".###.", E],
        '1' => ["..#..", ".##..", "..#..", "..#..", "..#..", "..#..", ".###.", E],
        '2' => [".###.", "#...#", "....#", "...#.", "..#..", ".#...", "#####", E],
        '3' => ["#####", "...#.", "..#..", "...#.", "....#", "#...#", ".###.", E],
        '4' => ["...#.", "..##.", ".#.#.", "#..#.", "#####", "...#.", "...#.", E],
        '5' => ["#####", "#....", "####.", "....#", "....#", "#...#", ".###.", E],
        '6' => ["..##.", ".#...", "#....", "####.", "#...#", "#...#", ".###.", E],
        '7' => ["#####", "....#", "...#.", "..#..", ".#...", ".#...", ".#...", E],
        '8' => [".###.", "#...#", "#...#", ".###.", "#...#", "#...#", ".###.", E],
        '9' => [".###.", "#...#", "#...#", ".####", "....#", "...#.", ".##..", E],
        ':' => [E, E, "..#..", E, E, "..#..", E, E],
        ';' => [E, E, "..#..", E, E, "..#..", "..#..", ".#..."],
        '<' => ["...#.", "..#..", ".#...", "#....", ".#...", "..#..", "...#.", E],
        '=' => [E, E, "#####", E, "#####", E, E, E],
        '>' => [".#...", "..#..", "...#.", "....#", "...#.", "..#..", ".#...", E],
        '?' => [".###.", "#...#", "....#", "...#.", "..#..", E, "..#..", E],
        '@' => [".###.", "#...#", "#.###", "#.#.#", "#.###", "#....", ".###.", E],
        'A' => [".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#", E],
        'B' => ["####.", "#...#", "#...#", "####.", "#...#", "#...#", "####.", E],
        'C' => [".###.", "#...#", "#....", "#....", "#....", "#...#", ".###.", E],
        'D' => ["###..", "#..#.", "#...#", "#...#", "#...#", "#..#.", "###..", E],
        'E' => ["#####", "#....", "#....", "####.", "#....", "#....", "#####", E],
        'F' => ["#####", "#....", "#....", "####.", "#....", "#....", "#....", E],
        'G' => [".###.", "#...#", "#....", "#.###", "#...#", "#...#", ".####", E],
        'H' => ["#...#", "#...#", "#...#", "#####", "#...#", "#...#", "#...#", E],
        'I' => [".###.", "..#..", "..#..", "..#..", "..#..", "..#..", ".###.", E],
        'J' => ["..###", "...#.", "...#.", "...#.", "...#.", "#..#.", ".##..", E],
        'K' => ["#...#", "#..#.", "#.#..", "##...", "#.#..", "#..#.", "#...#", E],
        'L' => ["#....", "#....", "#....", "#....", "#....", "#....", "#####", E],
        'M' => ["#...#", "##.##", "#.#.#", "#.#.#", "#...#", "#...#", "#...#", E],
        'N' => ["#...#", "#...#", "##..#", "#.#.#", "#..##", "#...#", "#...#", E],
        'O' => [".###.", "#...#", "#...#", "#...#", "#...#", "#...#", ".###.", E],
        'P' => ["####.", "#...#", "#...#", "####.", "#....", "#....", "#....", E],
        'Q' => [".###.", "#...#", "#...#", "#...#", "#.#.#", "#..#.", ".##.#", E],
        'R' => ["####.", "#...#", "#...#", "####.", "#.#..", "#..#.", "#...#", E],
        'S' => [".####", "#....", "#....", ".###.", "....#", "....#", "####.", E],
        'T' => ["#####", "..#..", "..#..", "..#..", "..#..", "..#..", "..#..", E],
        'U' => ["#...#", "#...#", "#...#", "#...#", "#...#", "#...#", ".###.", E],
        'V' => ["#...#", "#...#", "#...#", "#...#", "#...#", ".#.#.", "..#..", E],
        'W' => ["#...#", "#...#", "#...#", "#.#.#", "#.#.#", "#.#.#", ".#.#.", E],
        'X' => ["#...#", "#...#", ".#.#.", "..#..", ".#.#.", "#...#", "#...#", E],
        'Y' => ["#...#", "#...#", ".#.#.", "..#..", "..#..", "..#..", "..#..", E],
        'Z' => ["#####", "....#", "...#.", "..#..", ".#...", "#....", "#####", E],
        '[' => [".###.", ".#...", ".#...", ".#...", ".#...", ".#...", ".###.", E],
        '\\' => [E, "#....", ".#...", "..#..", "...#.", "....#", E, E],
        ']' => [".###.", "...#.", "...#.", "...#.", "...#.", "...#.", ".###.", E],
        '^' => ["..#..", ".#.#.", "#...#", E, E, E, E, E],
        '_' => [E, E, E, E, E, E, E, "#####"],
        '`' => [".#...", "..#..", E, E, E, E, E, E],
        'a' => [E, E, ".###.", "....#", ".####", "#...#", ".####", E],
        'b' => ["#....", "#....", "####.", "#...#", "#...#", "#...#", "####.", E],
        'c' => [E, E, ".###.", "#....", "#....", "#...#", ".###.", E],
        'd' => ["....#", "....#", ".####", "#...#", "#...#", "#...#", ".####", E],
        'e' => [E, E, ".###.", "#...#", "#####", "#....", ".###.", E],
        'f' => ["..##.", ".#..#", ".#...", "###..", ".#...", ".#...", ".#...", E],
        'g' => [E, E, ".####", "#...#", "#...#", ".####", "....#", ".###."],
        'h' => ["#....", "#....", "#.##.", "##..#", "#...#", "#...#", "#...#", E],
        'i' => ["..#..", E, ".##..", "..#..", "..#..", "..#..", ".###.", E],
        'j' => ["...#.", E, "..##.", "...#.", "...#.", "...#.", "#..#.", ".##.."],
        'k' => ["#....", "#....", "#..#.", "#.#..", "##...", "#.#..", "#..#.", E],
        'l' => [".##..", "..#..", "..#..", "..#..", "..#..", "..#..", ".###.", E],
        'm' => [E, E, "##.#.", "#.#.#", "#.#.#", "#.#.#", "#.#.#", E],
        'n' => [E, E, "#.##.", "##..#", "#...#", "#...#", "#...#", E],
        'o' => [E, E, ".###.", "#...#", "#...#", "#...#", ".###.", E],
        'p' => [E, E, "####.", "#...#", "#...#", "####.", "#....", "#...."],
        'q' => [E, E, ".####", "#...#", "#...#", ".####", "....#", "....#"],
        'r' => [E, E, "#.##.", "##..#", "#....", "#....", "#....", E],
        's' => [E, E, ".####", "#....", ".###.", "....#", "####.", E],
        't' => [".#...", ".#...", "###..", ".#...", ".#...", ".#..#", "..##.", E],
        'u' => [E, E, "#...#", "#...#", "#...#", "#..##", ".##.#", E],
        'v' => [E, E, "#...#", "#...#", "#...#", ".#.#.", "..#..", E],
        'w' => [E, E, "#...#", "#...#", "#.#.#", "#.#.#", ".#.#.", E],
        'x' => [E, E, "#...#", ".#.#.", "..#..", ".#.#.", "#...#", E],
        'y' => [E, E, "#...#", "#...#", "#...#", ".####", "....#", ".###."],
        'z' => [E, E, "#####", "...#.", "..#..", ".#...", "#####", E],
        '{' => ["...#.", "..#..", "..#..", ".#...", "..#..", "..#..", "...#.", E],
        '|' => ["..#..", "..#..", "..#..", "..#..", "..#..", "..#..", "..#..", E],
        '}' => [".#...", "..#..", "..#..", "...#.", "..#..", "..#..", ".#...", E],
        '~' => [E, E, ".#...", "#.#.#", "...#.", E, E, E],
        _ => [E; 8],
    }
}

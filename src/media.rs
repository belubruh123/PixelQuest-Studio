//! Reading and writing media files:
//! pictures (PNG / JPG / BMP), MIDI songs, and recorded audio (WAV / MP3 / OGG / FLAC).

use crate::project::*;
use std::collections::HashMap;
use std::path::Path;

pub const PICTURE_EXTS: [&str; 4] = ["png", "jpg", "jpeg", "bmp"];
pub const MIDI_EXTS: [&str; 2] = ["mid", "midi"];
pub const AUDIO_EXTS: [&str; 5] = ["wav", "mp3", "ogg", "flac", "oga"];

/// Recorded audio is stored at this rate (mono, 16-bit): small files, still sounds fine.
pub const CLIP_RATE: u32 = 22050;
/// Longest recorded song we import (seconds).
pub const MAX_CLIP_SECS: usize = 300;

pub fn ext_of(p: &Path) -> String {
    p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

pub fn file_stem(p: &Path) -> String {
    p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "Imported".into())
}

// ===========================================================================
// Pictures
// ===========================================================================

pub fn load_picture(path: &Path) -> Result<Img, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Could not open {}: {e}", path.display()))?;
    decode_picture(&bytes)
}

pub fn decode_picture(b: &[u8]) -> Result<Img, String> {
    let img = if b.starts_with(&[0x89, b'P', b'N', b'G']) {
        decode_png(b)?
    } else if b.starts_with(&[0xFF, 0xD8]) {
        decode_jpeg(b)?
    } else if b.starts_with(b"BM") {
        decode_bmp(b)?
    } else if b.starts_with(b"GIF8") {
        return Err("GIF pictures aren't supported. Save it as PNG first.".into());
    } else {
        return Err("PixelQuest can't read this kind of picture. Use PNG, JPG or BMP.".into());
    };
    if img.w == 0 || img.h == 0 {
        return Err("The picture is empty.".into());
    }
    Ok(img)
}

const MAX_SIDE: usize = 4096;

fn too_big(w: usize, h: usize) -> Result<(), String> {
    if w > MAX_SIDE || h > MAX_SIDE {
        Err(format!("That picture is too big ({w}×{h}). The largest is {MAX_SIDE}×{MAX_SIDE}."))
    } else {
        Ok(())
    }
}

fn decode_png(b: &[u8]) -> Result<Img, String> {
    let mut dec = png::Decoder::new(std::io::Cursor::new(b));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = dec.read_info().map_err(|e| format!("Bad PNG: {e}"))?;
    {
        let info = reader.info();
        too_big(info.width as usize, info.height as usize)?;
    }
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).map_err(|e| format!("Bad PNG: {e}"))?;
    let (w, h) = (info.width as usize, info.height as usize);
    let data = &buf[..info.buffer_size()];
    let ch = match info.color_type {
        png::ColorType::Rgba => 4,
        png::ColorType::Rgb => 3,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Grayscale => 1,
        png::ColorType::Indexed => return Err("Unsupported PNG type.".into()),
    };
    let mut img = Img::new(w, h);
    for i in 0..w * h {
        let p = &data[i * ch..i * ch + ch];
        img.px[i] = match ch {
            4 => rgba(p[0], p[1], p[2], p[3]),
            3 => rgba(p[0], p[1], p[2], 255),
            2 => rgba(p[0], p[0], p[0], p[1]),
            _ => rgba(p[0], p[0], p[0], 255),
        };
    }
    Ok(img)
}

fn decode_jpeg(b: &[u8]) -> Result<Img, String> {
    let mut dec = jpeg_decoder::Decoder::new(std::io::Cursor::new(b));
    dec.read_info().map_err(|e| format!("Bad JPG: {e}"))?;
    let info = dec.info().ok_or("Bad JPG")?;
    let (w, h) = (info.width as usize, info.height as usize);
    too_big(w, h)?;
    let px = dec.decode().map_err(|e| format!("Bad JPG: {e}"))?;
    let mut img = Img::new(w, h);
    use jpeg_decoder::PixelFormat;
    for i in 0..w * h {
        img.px[i] = match info.pixel_format {
            PixelFormat::RGB24 => rgba(px[i * 3], px[i * 3 + 1], px[i * 3 + 2], 255),
            PixelFormat::L8 => rgba(px[i], px[i], px[i], 255),
            PixelFormat::L16 => rgba(px[i * 2], px[i * 2], px[i * 2], 255),
            PixelFormat::CMYK32 => {
                // Adobe-style (inverted) CMYK.
                let (c, m, y, k) = (px[i * 4] as u32, px[i * 4 + 1] as u32, px[i * 4 + 2] as u32, px[i * 4 + 3] as u32);
                rgba((c * k / 255) as u8, (m * k / 255) as u8, (y * k / 255) as u8, 255)
            }
        };
    }
    Ok(img)
}

fn decode_bmp(b: &[u8]) -> Result<Img, String> {
    let bad = || "Bad BMP file.".to_string();
    let u16_at = |o: usize| -> Option<u16> { b.get(o..o + 2).map(|s| u16::from_le_bytes([s[0], s[1]])) };
    let u32_at = |o: usize| -> Option<u32> { b.get(o..o + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]])) };
    let off = u32_at(10).ok_or_else(bad)? as usize;
    let hsize = u32_at(14).ok_or_else(bad)? as usize;
    if hsize < 40 {
        return Err("This old BMP format isn't supported. Save it as PNG.".into());
    }
    let w = u32_at(18).ok_or_else(bad)? as i32;
    let hraw = u32_at(22).ok_or_else(bad)? as i32;
    let bpp = u16_at(28).ok_or_else(bad)? as usize;
    let comp = u32_at(30).ok_or_else(bad)?;
    if w <= 0 || hraw == 0 {
        return Err(bad());
    }
    let (w, h) = (w as usize, hraw.unsigned_abs() as usize);
    let top_down = hraw < 0;
    too_big(w, h)?;
    if comp != 0 && comp != 3 && comp != 6 {
        return Err("Compressed BMP files aren't supported. Save it as PNG.".into());
    }
    let (rm, gm, bm, am) = if comp == 3 || comp == 6 {
        let base = 14 + 40;
        let a = if hsize >= 56 || comp == 6 { u32_at(base + 12).unwrap_or(0) } else { 0 };
        (u32_at(base).ok_or_else(bad)?, u32_at(base + 4).ok_or_else(bad)?, u32_at(base + 8).ok_or_else(bad)?, a)
    } else if bpp == 32 {
        (0x00FF_0000, 0x0000_FF00, 0x0000_00FF, 0xFF00_0000)
    } else {
        (0x7C00, 0x03E0, 0x001F, 0)
    };
    let mut palette = Vec::new();
    if bpp <= 8 {
        let used = u32_at(46).unwrap_or(0) as usize;
        let n = if used == 0 { 1 << bpp } else { used.min(256) };
        let p0 = 14 + hsize;
        for i in 0..n {
            let e = b.get(p0 + i * 4..p0 + i * 4 + 4).ok_or_else(bad)?;
            palette.push(rgba(e[2], e[1], e[0], 255));
        }
    }
    fn chan(v: u32, m: u32) -> u8 {
        if m == 0 {
            return 255;
        }
        let shift = m.trailing_zeros();
        let bits = (m >> shift).count_ones().min(31);
        let x = (v & m) >> shift;
        let max = (1u32 << bits) - 1;
        (x * 255 / max.max(1)) as u8
    }
    let row_size = (bpp * w).div_ceil(32) * 4;
    let mut img = Img::new(w, h);
    for y in 0..h {
        let src_y = if top_down { y } else { h - 1 - y };
        let row = b.get(off + src_y * row_size..off + src_y * row_size + row_size).ok_or_else(bad)?;
        for x in 0..w {
            let c = match bpp {
                32 => {
                    let v = u32::from_le_bytes([row[x * 4], row[x * 4 + 1], row[x * 4 + 2], row[x * 4 + 3]]);
                    rgba(chan(v, rm), chan(v, gm), chan(v, bm), chan(v, am))
                }
                24 => rgba(row[x * 3 + 2], row[x * 3 + 1], row[x * 3], 255),
                16 => {
                    let v = u16::from_le_bytes([row[x * 2], row[x * 2 + 1]]) as u32;
                    rgba(chan(v, rm), chan(v, gm), chan(v, bm), 255)
                }
                8 | 4 | 1 => {
                    let bit = x * bpp;
                    let byte = row[bit / 8];
                    let idx = (byte >> (8 - bpp - bit % 8)) & ((1u16 << bpp) - 1) as u8;
                    *palette.get(idx as usize).unwrap_or(&0)
                }
                _ => return Err(format!("{bpp}-bit BMP files aren't supported.")),
            };
            img.px[y * w + x] = c;
        }
    }
    // Many 32-bit BMPs leave alpha at 0 meaning "opaque".
    if bpp == 32 && img.px.iter().all(|&c| alpha(c) == 0) {
        for c in &mut img.px {
            *c |= 0xff;
        }
    }
    Ok(img)
}

// ---------------------------------------------------------------------------
// Picture processing
// ---------------------------------------------------------------------------

/// Pixel art is often saved enlarged (every pixel drawn as k×k). Find k (1 = not enlarged).
pub fn detect_scale(img: &Img) -> usize {
    'k: for k in (2..=8).rev() {
        if img.w % k != 0 || img.h % k != 0 {
            continue;
        }
        for y in 0..img.h {
            let row0 = (y - y % k) * img.w;
            let row = y * img.w;
            for x in 0..img.w {
                if img.px[row + x] != img.px[row0 + x - x % k] {
                    continue 'k;
                }
            }
        }
        return k;
    }
    1
}

/// Undo an enlargement: one pixel from the middle of every k×k block.
pub fn shrink_by(img: &Img, k: usize) -> Img {
    if k <= 1 {
        return img.clone();
    }
    let (w, h) = ((img.w / k).max(1), (img.h / k).max(1));
    let mut o = Img::new(w, h);
    for y in 0..h {
        for x in 0..w {
            o.px[y * w + x] = img.get((x * k + k / 2) as i32, (y * k + k / 2) as i32);
        }
    }
    o
}

/// Resize by averaging (good for shrinking photos). Alpha ends up fully on or off.
pub fn resize_area(img: &Img, nw: usize, nh: usize) -> Img {
    let (nw, nh) = (nw.max(1), nh.max(1));
    let mut o = Img::new(nw, nh);
    for y in 0..nh {
        let y0 = y * img.h / nh;
        let y1 = ((y + 1) * img.h / nh).max(y0 + 1).min(img.h);
        for x in 0..nw {
            let x0 = x * img.w / nw;
            let x1 = ((x + 1) * img.w / nw).max(x0 + 1).min(img.w);
            let (mut r, mut g, mut b, mut a, mut n) = (0u64, 0u64, 0u64, 0u64, 0u64);
            for sy in y0..y1 {
                for sx in x0..x1 {
                    let [cr, cg, cb, ca] = split(img.px[sy * img.w + sx]);
                    r += cr as u64 * ca as u64;
                    g += cg as u64 * ca as u64;
                    b += cb as u64 * ca as u64;
                    a += ca as u64;
                    n += 1;
                }
            }
            if a * 2 >= n * 255 && a > 0 {
                o.px[y * nw + x] = rgba((r / a) as u8, (g / a) as u8, (b / a) as u8, 255);
            }
        }
    }
    o
}

/// Shrink to fit inside w×h, keeping the shape, centered on a transparent background.
pub fn fit_into(img: &Img, w: usize, h: usize) -> Img {
    let s = (w as f32 / img.w as f32).min(h as f32 / img.h as f32).min(1.0);
    let (nw, nh) = (((img.w as f32 * s).round() as usize).clamp(1, w), ((img.h as f32 * s).round() as usize).clamp(1, h));
    let small = if nw == img.w && nh == img.h { img.clone() } else { resize_area(img, nw, nh) };
    let mut o = Img::new(w, h);
    let (ox, oy) = ((w - nw) / 2, (h - nh) / 2);
    for y in 0..nh {
        for x in 0..nw {
            o.px[(oy + y) * w + ox + x] = small.px[y * nw + x];
        }
    }
    o
}

pub fn has_transparency(img: &Img) -> bool {
    img.px.iter().any(|&c| alpha(c) < 255)
}

pub fn make_transparent(img: &mut Img, key: Color) {
    for c in &mut img.px {
        if *c == key {
            *c = 0;
        }
    }
}

/// Snap every color to the closest palette color.
pub fn snap_to_palette(img: &mut Img, pal: &[Color]) {
    if pal.is_empty() {
        return;
    }
    let mut cache: HashMap<Color, Color> = HashMap::new();
    for c in &mut img.px {
        if alpha(*c) == 0 {
            continue;
        }
        let v = *cache.entry(*c).or_insert_with(|| {
            let [r, g, b, _] = split(*c);
            *pal.iter()
                .min_by_key(|&&p| {
                    let [pr, pg, pb, _] = split(p);
                    let (dr, dg, db) = (r as i32 - pr as i32, g as i32 - pg as i32, b as i32 - pb as i32);
                    2 * dr * dr + 4 * dg * dg + 3 * db * db
                })
                .unwrap()
        });
        *c = v;
    }
}

pub fn is_blank(img: &Img) -> bool {
    img.px.iter().all(|&c| alpha(c) == 0)
}

/// Cut into 16×16 squares (row by row). Returns (columns, rows, squares).
pub fn cut_squares(img: &Img) -> (usize, usize, Vec<Img>) {
    let (cols, rows) = (img.w.div_ceil(TS).max(1), img.h.div_ceil(TS).max(1));
    let mut v = Vec::with_capacity(cols * rows);
    for r in 0..rows {
        for c in 0..cols {
            v.push(img.crop(c * TS, r * TS, TS, TS));
        }
    }
    (cols, rows, v)
}

/// Pull the 16×16 squares out of a sheet that has a border (`ox`, `oy`) and/or
/// `gap` pixels between squares, and pack them tightly.
pub fn regrid(img: &Img, ox: usize, oy: usize, gap: usize) -> Img {
    if ox == 0 && oy == 0 && gap == 0 {
        return img.clone();
    }
    let pitch = TS + gap;
    let cols = ((img.w.saturating_sub(ox) + gap) / pitch).max(1);
    let rows = ((img.h.saturating_sub(oy) + gap) / pitch).max(1);
    let mut o = Img::new(cols * TS, rows * TS);
    for r in 0..rows {
        for c in 0..cols {
            for y in 0..TS {
                for x in 0..TS {
                    o.px[(r * TS + y) * o.w + c * TS + x] = img.get((ox + c * pitch + x) as i32, (oy + r * pitch + y) as i32);
                }
            }
        }
    }
    o
}

pub fn scale_nearest(img: &Img, k: usize) -> Img {
    let k = k.max(1);
    let mut o = Img::new(img.w * k, img.h * k);
    for y in 0..o.h {
        for x in 0..o.w {
            o.px[y * o.w + x] = img.px[(y / k) * img.w + x / k];
        }
    }
    o
}

/// Exactly `size` x `size` pixels, for icons.
pub fn scale_to(img: &Img, size: usize) -> Img {
    let mut o = Img::new(size, size);
    for y in 0..size {
        for x in 0..size {
            o.px[y * size + x] = img.px[(y * img.h / size) * img.w + x * img.w / size];
        }
    }
    o
}

/// The drawn part of a picture in the middle of a square, for icons.
pub fn square(img: &Img) -> Img {
    let on = |x: usize, y: usize| alpha(img.px[y * img.w + x]) == 255;
    let xs: Vec<usize> = (0..img.w).filter(|&x| (0..img.h).any(|y| on(x, y))).collect();
    let ys: Vec<usize> = (0..img.h).filter(|&y| (0..img.w).any(|x| on(x, y))).collect();
    let (Some(x0), Some(x1), Some(y0), Some(y1)) = (xs.first(), xs.last(), ys.first(), ys.last()) else { return img.clone() };
    let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
    let side = [16, 32, 64].into_iter().find(|s| *s >= w.max(h)).unwrap_or(w.max(h));
    let mut o = Img::new(side, side);
    for y in 0..h {
        for x in 0..w {
            o.px[(y + (side - h) / 2) * side + x + (side - w) / 2] = img.px[(y0 + y) * img.w + x0 + x];
        }
    }
    o
}

/// Draw `src` on top of `dst` (respects transparency).
pub fn blit_over(dst: &mut Img, src: &Img, ox: i32, oy: i32) {
    for y in 0..src.h as i32 {
        for x in 0..src.w as i32 {
            let c = src.get(x, y);
            let a = alpha(c) as u32;
            if a == 0 {
                continue;
            }
            if a == 255 || alpha(dst.get(ox + x, oy + y)) == 0 {
                dst.set(ox + x, oy + y, c); // a shadow over nothing keeps its color
            } else {
                let [r, g, b, _] = split(c);
                let [dr, dg, db, da] = split(dst.get(ox + x, oy + y));
                let mix = |s: u8, d: u8| ((s as u32 * a + d as u32 * (255 - a)) / 255) as u8;
                dst.set(ox + x, oy + y, rgba(mix(r, dr), mix(g, dg), mix(b, db), da.max(a as u8)));
            }
        }
    }
}

/// Put frames side by side.
pub fn strip(frames: &[Img]) -> Img {
    let mut o = Img::new(TS * frames.len().max(1), TS);
    for (k, f) in frames.iter().enumerate() {
        blit_over(&mut o, f, (k * TS) as i32, 0);
    }
    o
}

/// All tiles in one picture, 8 per row.
pub fn tiles_sheet(proj: &Project) -> Img {
    let cols = 8;
    let rows = proj.tiles.len().div_ceil(cols).max(1);
    let mut o = Img::new(cols * TS, rows * TS);
    for (i, t) in proj.tiles.iter().enumerate() {
        blit_over(&mut o, t.img(), ((i % cols) * TS) as i32, ((i / cols) * TS) as i32);
    }
    o
}

/// The whole map as one picture (tiles, people & things, roofs).
pub fn render_map(proj: &Project, mi: usize) -> Img {
    let Some(m) = proj.maps.get(mi) else { return Img::new(TS, TS) };
    let mut o = Img::filled(m.w * TS, m.h * TS, m.bg | 0xff);
    let tile = |v: i32| -> Option<&Img> { if v >= 0 { proj.tiles.get(v as usize).map(|t| t.img()) } else { None } };
    for layer in [&m.ground, &m.decor] {
        for y in 0..m.h {
            for x in 0..m.w {
                if let Some(img) = tile(layer[y * m.w + x]) {
                    blit_over(&mut o, img, (x * TS) as i32, (y * TS) as i32);
                }
            }
        }
    }
    let mut objs: Vec<&Object> = m.objects.iter().filter(|o| !o.hidden).collect();
    objs.sort_by_key(|o| o.y);
    for ob in objs {
        if let Some(si) = proj.sprite_index(&ob.sprite) {
            let s = &proj.sprites[si];
            let f = if s.kind == SpriteKind::Character { ob.facing.frame_base() } else { 0 };
            if let Some(img) = s.frames.get(f).or(s.frames.first()) {
                // big sprites stand on their square, like in the game
                blit_over(&mut o, img, ob.x * TS as i32 - (img.w as i32 - TS as i32) / 2, ob.y * TS as i32 - (img.h as i32 - TS as i32));
            }
        }
    }
    for y in 0..m.h {
        for x in 0..m.w {
            if let Some(img) = tile(m.above[y * m.w + x]) {
                blit_over(&mut o, img, (x * TS) as i32, (y * TS) as i32);
            }
        }
    }
    o
}

// ===========================================================================
// MIDI
// ===========================================================================

/// Lowest / highest note the music editor shows.
const LOW: u8 = 24;
const HIGH: u8 = 107;
/// Longest song we import (steps). 16 steps = 1 bar.
pub const MAX_STEPS: u32 = 256 * 16;

fn vlq(d: &[u8]) -> (u64, usize) {
    let mut v = 0u64;
    for (i, &b) in d.iter().enumerate().take(4) {
        v = (v << 7) | (b & 0x7f) as u64;
        if b & 0x80 == 0 {
            return (v, i + 1);
        }
    }
    (v, d.len().min(4))
}

fn push_vlq(out: &mut Vec<u8>, mut v: u32) {
    let mut buf = [0u8; 5];
    let mut n = 0;
    loop {
        buf[n] = (v & 0x7f) as u8;
        n += 1;
        v >>= 7;
        if v == 0 {
            break;
        }
    }
    for i in (0..n).rev() {
        out.push(buf[i] | if i > 0 { 0x80 } else { 0 });
    }
}

struct MidiNote {
    tick: u64,
    end: u64,
    key: u8,
}

struct Part {
    chan: u8,
    name: String,
    notes: Vec<MidiNote>,
}

/// General MIDI drum note → our drum (0 kick, 1 snare, 2 hi-hat, 3 open hat, 4 clap, 5 tom).
fn gm_to_drum(k: u8) -> Option<u8> {
    Some(match k {
        35 | 36 => 0,
        37 | 38 | 40 => 1,
        42 | 44 | 51 | 53 | 59 | 69 | 70 => 2,
        46 => 3,
        39 => 4,
        41 | 43 | 45 | 47 | 48 | 50 => 5,
        86 | 87 => 6,
        25 => 7,
        49 | 52 | 55 | 57 => 8,
        54 | 83 => 9,
        76 | 77 => 10,
        80 | 81 => 11,
        _ => return None,
    })
}

const DRUM_TO_GM: [u8; 12] = [36, 38, 42, 46, 39, 45, 87, 25, 49, 83, 76, 81];

fn parse_track(d: &[u8], parts: &mut Vec<Part>, tempo: &mut Option<u32>, programs: &mut [Option<u8>; 16]) {
    let mut i = 0usize;
    let mut tick = 0u64;
    let mut running = 0u8;
    let mut name = String::new();
    let mut open: HashMap<(u8, u8), Vec<u64>> = HashMap::new();
    let mut notes: Vec<(u8, MidiNote)> = Vec::new();
    while i < d.len() {
        let (delta, n) = vlq(&d[i..]);
        i += n;
        tick += delta;
        if i >= d.len() {
            break;
        }
        let mut st = d[i];
        if st >= 0x80 {
            i += 1;
            if st < 0xF0 {
                running = st;
            }
        } else if running != 0 {
            st = running;
        } else {
            break;
        }
        match st {
            0xFF => {
                let Some(&ty) = d.get(i) else { break };
                i += 1;
                let (len, n) = vlq(&d[i.min(d.len())..]);
                i += n;
                let data = &d[i.min(d.len())..(i + len as usize).min(d.len())];
                i += len as usize;
                match ty {
                    0x51 if data.len() >= 3 => {
                        if tempo.is_none() {
                            *tempo = Some(((data[0] as u32) << 16) | ((data[1] as u32) << 8) | data[2] as u32);
                        }
                    }
                    0x03 => name = String::from_utf8_lossy(data).trim().to_string(),
                    0x2F => break,
                    _ => {}
                }
            }
            0xF0 | 0xF7 => {
                let (len, n) = vlq(&d[i.min(d.len())..]);
                i += n + len as usize;
            }
            _ => {
                let kind = st & 0xF0;
                let ch = st & 0x0F;
                let nbytes = if kind == 0xC0 || kind == 0xD0 { 1 } else { 2 };
                if i + nbytes > d.len() {
                    break;
                }
                let a = d[i];
                let b = if nbytes == 2 { d[i + 1] } else { 0 };
                i += nbytes;
                match kind {
                    0x90 if b > 0 => open.entry((ch, a)).or_default().push(tick),
                    0x80 | 0x90 => {
                        if let Some(v) = open.get_mut(&(ch, a)) {
                            if !v.is_empty() {
                                let t0 = v.remove(0);
                                notes.push((ch, MidiNote { tick: t0, end: tick, key: a }));
                            }
                        }
                    }
                    0xC0 => {
                        if programs[ch as usize].is_none() {
                            programs[ch as usize] = Some(a);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    for ((ch, key), v) in open {
        for t0 in v {
            notes.push((ch, MidiNote { tick: t0, end: tick.max(t0 + 1), key }));
        }
    }
    for ch in 0..16u8 {
        let ns: Vec<MidiNote> = notes.iter().filter(|(c, _)| *c == ch).map(|(_, n)| MidiNote { tick: n.tick, end: n.end, key: n.key }).collect();
        if !ns.is_empty() {
            parts.push(Part { chan: ch, name: name.clone(), notes: ns });
        }
    }
}

fn inst_for_program(p: Option<u8>, avg_pitch: f32) -> (Instrument, &'static str) {
    if let Some(p) = p {
        match p {
            6 | 7 => return (Instrument::Harpsichord, "Harpsichord"),
            0..=5 => return (Instrument::Piano, "Piano"),
            14 => return (Instrument::Bells, "Bells"),
            8..=15 => return (Instrument::MusicBox, "Music box"),
            24..=31 => return (Instrument::Harp, "Guitar"),
            32 => return (Instrument::Plucked, "Bass"),
            33..=39 => return (Instrument::Triangle, "Bass"),
            45 => return (Instrument::Plucked, "Plucked strings"),
            46 => return (Instrument::Harp, "Harp"),
            47 => return (Instrument::Timpani, "Kettledrums"),
            52..=54 => return (Instrument::Choir, "Choir"),
            40..=51 | 55 => return (Instrument::Strings, "Strings"),
            56..=63 => return (Instrument::Horns, "Horns"),
            79 => return (Instrument::Sine, "Flute"),
            64..=78 => return (Instrument::Flute, "Flute"),
            81 => return (Instrument::Saw, "Lead"),
            80 | 82..=87 => return (Instrument::Square, "Lead"),
            _ => {}
        }
    }
    if avg_pitch < 50.0 {
        (Instrument::Triangle, "Bass")
    } else {
        (Instrument::Square, "Part")
    }
}

/// Turn a MIDI file into a song. Returns the song and a short report.
pub fn midi_to_song(b: &[u8], name: &str) -> Result<(Song, String), String> {
    let be16 = |o: usize| -> Option<u16> { b.get(o..o + 2).map(|s| u16::from_be_bytes([s[0], s[1]])) };
    let be32 = |o: usize| -> Option<u32> { b.get(o..o + 4).map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]])) };
    if b.len() < 14 || &b[0..4] != b"MThd" {
        return Err("This isn't a MIDI file.".into());
    }
    let hlen = be32(4).unwrap_or(6) as usize;
    let div = be16(12).unwrap_or(96);
    if div & 0x8000 != 0 {
        return Err("This MIDI file uses SMPTE timing, which isn't supported.".into());
    }
    let ppq = div.max(1) as f64;
    let mut p = 8 + hlen;
    let mut tempo = None;
    let mut parts = Vec::new();
    let mut programs = [None; 16];
    while p + 8 <= b.len() {
        let len = be32(p + 4).unwrap_or(0) as usize;
        let start = p + 8;
        let end = (start + len).min(b.len());
        if &b[p..p + 4] == b"MTrk" {
            parse_track(&b[start..end], &mut parts, &mut tempo, &mut programs);
        }
        p = end;
    }
    if parts.is_empty() {
        return Err("This MIDI file has no notes.".into());
    }
    let bpm = (60_000_000.0 / tempo.unwrap_or(500_000).max(1) as f64).clamp(40.0, 260.0) as f32;
    let to_step = |t: u64| -> u32 { (t as f64 * 4.0 / ppq).round() as u32 };

    let mut drums: Vec<Note> = Vec::new();
    let mut melodic: Vec<(Part, Vec<Note>)> = Vec::new();
    let mut truncated = false;
    for part in parts {
        if part.chan == 9 {
            for n in &part.notes {
                if let Some(d) = gm_to_drum(n.key) {
                    drums.push(Note { step: to_step(n.tick), len: 1, pitch: d });
                }
            }
        } else {
            let notes = part
                .notes
                .iter()
                .map(|n| {
                    let (s, e) = (to_step(n.tick), to_step(n.end));
                    let mut k = n.key;
                    while k < LOW {
                        k += 12;
                    }
                    while k > HIGH {
                        k -= 12;
                    }
                    Note { step: s, len: e.saturating_sub(s).clamp(1, 64), pitch: k }
                })
                .collect();
            melodic.push((part, notes));
        }
    }
    let tidy = |v: &mut Vec<Note>, truncated: &mut bool| {
        if v.iter().any(|n| n.step >= MAX_STEPS) {
            *truncated = true;
        }
        v.retain(|n| n.step < MAX_STEPS);
        for n in v.iter_mut() {
            n.len = n.len.min(MAX_STEPS - n.step);
        }
        v.sort_by_key(|n| (n.step, n.pitch, u32::MAX - n.len));
        v.dedup_by_key(|n| (n.step, n.pitch));
    };
    tidy(&mut drums, &mut truncated);
    for (_, v) in &mut melodic {
        tidy(v, &mut truncated);
    }
    melodic.retain(|(_, v)| !v.is_empty());
    melodic.sort_by_key(|(_, v)| std::cmp::Reverse(v.len()));
    let max_mel = if drums.is_empty() { 8 } else { 7 };
    let skipped = melodic.len().saturating_sub(max_mel);
    melodic.truncate(max_mel);
    // Highest parts on top, bass at the bottom.
    let avg = |v: &Vec<Note>| v.iter().map(|n| n.pitch as f32).sum::<f32>() / v.len().max(1) as f32;
    melodic.sort_by(|a, b| avg(&b.1).partial_cmp(&avg(&a.1)).unwrap_or(std::cmp::Ordering::Equal));

    let n_mel = melodic.len().max(1) as f32;
    let fallback = [Instrument::Square, Instrument::Pulse, Instrument::Thin, Instrument::Sine, Instrument::Saw, Instrument::Pulse, Instrument::Square, Instrument::Thin];
    let mut tracks = Vec::new();
    for (i, (part, notes)) in melodic.into_iter().enumerate() {
        let a = avg(&notes);
        let (mut inst, family) = inst_for_program(programs[part.chan as usize], a);
        if family == "Part" {
            inst = fallback[i % fallback.len()];
        }
        let label = if !part.name.is_empty() && part.name.chars().count() <= 24 {
            part.name.clone()
        } else if family == "Part" {
            format!("Part {}", i + 1)
        } else {
            family.to_string()
        };
        let vol = if inst == Instrument::Triangle { 0.75 } else { 0.5 * (3.0 / n_mel).sqrt().min(1.0) };
        tracks.push(Track { name: label, inst, volume: vol, notes, ..Default::default() });
    }
    if !drums.is_empty() {
        tracks.push(Track { name: "Drums".into(), inst: Instrument::Drums, volume: 0.6, notes: drums, ..Default::default() });
    }
    let end = tracks.iter().flat_map(|t| t.notes.iter()).map(|n| n.step + n.len).max().unwrap_or(16);
    let length = end.div_ceil(16).max(1) * 16;
    let mut report = format!("{} tracks, {} bars, {:.0} bpm", tracks.len(), length / 16, bpm);
    if skipped > 0 {
        report += &format!(", {skipped} small parts left out (8 tracks max)");
    }
    if truncated {
        report += ", cut to 256 bars";
    }
    // an orchestra wants a hall
    let echo = if tracks.iter().any(|t| t.inst.is_orchestra()) { 0.4 } else { 0.0 };
    Ok((Song { name: name.to_string(), bpm, length, echo, tracks, audio: None, audio_volume: 0.8 }, report))
}

/// Save a song as a standard MIDI file (format 1).
pub fn song_to_midi(song: &Song) -> Vec<u8> {
    const PPQ: u16 = 96;
    const TPS: u32 = 24; // ticks per 16th-note step
    fn chunk(out: &mut Vec<u8>, data: &[u8]) {
        out.extend_from_slice(b"MTrk");
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        out.extend_from_slice(data);
    }
    fn meta_text(d: &mut Vec<u8>, ty: u8, s: &str) {
        let b = s.as_bytes();
        d.extend_from_slice(&[0, 0xFF, ty]);
        push_vlq(d, b.len() as u32);
        d.extend_from_slice(b);
    }
    let mut out = Vec::new();
    out.extend_from_slice(b"MThd");
    out.extend_from_slice(&6u32.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&(1 + song.tracks.len() as u16).to_be_bytes());
    out.extend_from_slice(&PPQ.to_be_bytes());

    let mut t0 = Vec::new();
    meta_text(&mut t0, 0x03, &song.name);
    let us = (60_000_000.0 / song.bpm.clamp(30.0, 300.0)) as u32;
    t0.extend_from_slice(&[0, 0xFF, 0x51, 3, (us >> 16) as u8, (us >> 8) as u8, us as u8]);
    t0.extend_from_slice(&[0, 0xFF, 0x58, 4, 4, 2, 24, 8]);
    t0.extend_from_slice(&[0, 0xFF, 0x2F, 0]);
    chunk(&mut out, &t0);

    let mut next_ch = 0u8;
    for t in &song.tracks {
        let drums = t.inst == Instrument::Drums;
        let ch = if drums {
            9
        } else {
            let c = next_ch.min(15);
            next_ch += 1;
            if next_ch == 9 {
                next_ch = 10;
            }
            c
        };
        let program = match t.inst {
            Instrument::Square | Instrument::Pulse | Instrument::Thin => 80,
            Instrument::Saw => 81,
            Instrument::Triangle => 38,
            Instrument::Sine => 79,
            Instrument::Drums | Instrument::Piano => 0,
            Instrument::MusicBox => 10,
            Instrument::Harp => 46,
            Instrument::Harpsichord => 6,
            Instrument::Strings => 48,
            Instrument::Plucked => 45,
            Instrument::Horns => 60,
            Instrument::Flute => 73,
            Instrument::Choir => 52,
            Instrument::Bells => 14,
            Instrument::Timpani => 47,
        };
        let vel = ((t.volume * 140.0) as i32).clamp(40, 127) as u8;
        let mut ev: Vec<(u32, u8, [u8; 3])> = Vec::new();
        for n in &t.notes {
            let key = if drums { DRUM_TO_GM[(n.pitch as usize).min(11)] } else { n.pitch.min(127) };
            let len = if drums { 1 } else { n.len.max(1) };
            ev.push((n.step * TPS, 1, [0x90 | ch, key, vel]));
            ev.push(((n.step + len) * TPS, 0, [0x80 | ch, key, 0]));
        }
        ev.sort_by_key(|e| (e.0, e.1));
        let mut d = Vec::new();
        meta_text(&mut d, 0x03, &t.name);
        if !drums {
            d.extend_from_slice(&[0, 0xC0 | ch, program]);
        }
        let mut last = 0u32;
        for (tick, _, m) in ev {
            push_vlq(&mut d, tick - last);
            d.extend_from_slice(&m);
            last = tick;
        }
        let end = (song.length * TPS).max(last);
        push_vlq(&mut d, end - last);
        d.extend_from_slice(&[0xFF, 0x2F, 0]);
        chunk(&mut out, &d);
    }
    out
}

// ===========================================================================
// Recorded audio
// ===========================================================================

/// Decode WAV / MP3 / OGG / FLAC into a mono clip at CLIP_RATE. Also says if it was cut short.
pub fn decode_audio(path: &Path) -> Result<(AudioClip, bool), String> {
    use symphonia::core::audio::SampleBuffer;
    use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
    use symphonia::core::errors::Error;
    use symphonia::core::formats::FormatOptions;
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::MetadataOptions;
    use symphonia::core::probe::Hint;

    let file = std::fs::File::open(path).map_err(|e| format!("Could not open {}: {e}", path.display()))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    let ext = ext_of(path);
    if !ext.is_empty() {
        hint.with_extension(&ext);
    }
    let probed = symphonia::default::get_probe()
        .format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default())
        .map_err(|_| "PixelQuest can't read this sound file. Use WAV, MP3, OGG or FLAC.".to_string())?;
    let mut format = probed.format;
    let track = format.tracks().iter().find(|t| t.codec_params.codec != CODEC_TYPE_NULL).ok_or("This file has no sound in it.")?;
    let track_id = track.id;
    let rate = track.codec_params.sample_rate.unwrap_or(44100).max(1);
    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|_| "This sound format isn't supported.".to_string())?;

    // Downmix to mono and resample on the fly, so long songs don't need much memory.
    let step = rate as f64 / CLIP_RATE as f64;
    let max_out = CLIP_RATE as usize * MAX_CLIP_SECS;
    let mut out: Vec<i16> = Vec::new();
    let mut acc = 0.0f64;
    let mut acc_n = 0u32;
    let mut next_at = step; // input position (in samples) where the next output sample ends
    let mut pos = 0f64;
    let mut prev = 0.0f32;
    let mut sbuf: Option<SampleBuffer<f32>> = None;
    let mut truncated = false;
    'outer: loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(Error::IoError(_)) | Err(Error::ResetRequired) => break,
            Err(e) => return Err(format!("Could not read the sound: {e}")),
        };
        if packet.track_id() != track_id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(d) => d,
            Err(Error::DecodeError(_)) => continue,
            Err(Error::IoError(_)) => break,
            Err(e) => return Err(format!("Could not read the sound: {e}")),
        };
        let spec = *decoded.spec();
        let ch = spec.channels.count().max(1);
        if sbuf.as_ref().map(|b| b.capacity() < decoded.capacity() * ch).unwrap_or(true) {
            sbuf = Some(SampleBuffer::new(decoded.capacity() as u64, spec));
        }
        let sb = sbuf.as_mut().unwrap();
        sb.copy_interleaved_ref(decoded);
        for frame in sb.samples().chunks(ch) {
            let v = frame.iter().sum::<f32>() / ch as f32;
            if step > 1.0 {
                // Average the input samples that fall into each output sample (simple anti-alias).
                acc += v as f64;
                acc_n += 1;
                pos += 1.0;
                if pos >= next_at {
                    out.push(((acc / acc_n.max(1) as f64).clamp(-1.0, 1.0) * 32767.0) as i16);
                    acc = 0.0;
                    acc_n = 0;
                    next_at += step;
                }
            } else {
                // Upsample: linear steps between this sample and the previous one.
                while next_at <= pos + 1.0 {
                    let k = (next_at - pos) as f32;
                    out.push(((prev + (v - prev) * k).clamp(-1.0, 1.0) * 32767.0) as i16);
                    next_at += step;
                }
                pos += 1.0;
                prev = v;
            }
            if out.len() >= max_out {
                truncated = true;
                break 'outer;
            }
        }
    }
    if out.is_empty() {
        return Err("The sound file is empty.".into());
    }
    Ok((AudioClip { rate: CLIP_RATE, samples: std::sync::Arc::new(out) }, truncated))
}

/// A song that plays a recorded clip (notes can still be added on top).
pub fn song_from_clip(name: &str, clip: AudioClip) -> Song {
    let bpm = 120.0;
    let steps = (clip.seconds() * bpm / 15.0).ceil() as u32;
    let mut s = Song { name: name.to_string(), bpm, length: steps.max(16), ..Default::default() };
    for t in &mut s.tracks {
        t.notes.clear();
    }
    s.audio = Some(clip);
    s
}

/// Write a simple 16-bit mono WAV file (used by the self test).
pub fn write_wav(path: &Path, rate: u32, samples: &[i16]) -> std::io::Result<()> {
    let mut b = Vec::with_capacity(44 + samples.len() * 2);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + samples.len() as u32 * 2).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&rate.to_le_bytes());
    b.extend_from_slice(&(rate * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&(samples.len() as u32 * 2).to_le_bytes());
    for s in samples {
        b.extend_from_slice(&s.to_le_bytes());
    }
    std::fs::write(path, b)
}

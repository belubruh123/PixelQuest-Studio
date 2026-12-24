//! "Build game": one double-clickable .exe that contains the engine and the game.
//!
//! The game is appended to a copy of this program:
//!   [engine .exe][game JSON][JSON length: u64 LE]["PQGAME01"]
//! When the program starts and finds that ending, it just plays the game.
//!
//! On macOS the game is an app (a folder that looks like one file):
//!   Game.app/Contents/MacOS/pixelquest        the engine
//!   Game.app/Contents/Resources/game.rpgdata  the game

use crate::project::*;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

const MAGIC: &[u8; 8] = b"PQGAME01";

/// The game packed into this program, if it is an exported game.
pub fn embedded_game() -> Option<Project> {
    let exe = std::env::current_exe().ok()?;
    let text = read_payload(&exe)?;
    Project::from_json(&text).ok()
}

/// Read the game packed at the end of an .exe.
pub fn read_payload(path: &Path) -> Option<String> {
    let mut f = std::fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    if len < 16 {
        return None;
    }
    f.seek(SeekFrom::End(-16)).ok()?;
    let mut tail = [0u8; 16];
    f.read_exact(&mut tail).ok()?;
    if &tail[8..16] != MAGIC {
        return None;
    }
    let n = u64::from_le_bytes(tail[0..8].try_into().ok()?);
    if n == 0 || n + 16 > len {
        return None;
    }
    f.seek(SeekFrom::End(-(16 + n as i64))).ok()?;
    let mut buf = vec![0u8; n as usize];
    f.read_exact(&mut buf).ok()?;
    String::from_utf8(buf).ok()
}

/// Where the engine ends (= file length, unless a game is already packed in).
fn engine_len(bytes: &[u8]) -> usize {
    let len = bytes.len();
    if len >= 16 && &bytes[len - 8..] == MAGIC {
        let n = u64::from_le_bytes(bytes[len - 16..len - 8].try_into().unwrap()) as usize;
        if n + 16 <= len {
            return len - 16 - n;
        }
    }
    len
}

/// Make the program a "window" app so no black console window opens with the game.
fn patch_gui_subsystem(b: &mut [u8]) {
    if b.len() < 0x40 || &b[0..2] != b"MZ" {
        return;
    }
    let pe = u32::from_le_bytes([b[0x3C], b[0x3D], b[0x3E], b[0x3F]]) as usize;
    let sub = pe + 24 + 68;
    if sub + 2 > b.len() || &b[pe..pe + 4] != b"PE\0\0" {
        return;
    }
    if b[sub] == 3 {
        b[sub] = 2;
        b[sub + 1] = 0;
    }
}

pub struct Built {
    pub path: PathBuf,
    pub bytes: u64,
    pub icon: bool,
}

/// The picture used for the game's icon.
pub fn icon_image(proj: &Project) -> Option<Img> {
    let name = if proj.sprite_index(&proj.settings.icon_sprite).is_some() { &proj.settings.icon_sprite } else { &proj.settings.player_sprite };
    let i = proj.sprite_index(name).or(if proj.sprites.is_empty() { None } else { Some(0) })?;
    proj.sprites[i].frames.first().map(crate::media::square)
}

/// Square icon pixels (RGBA) at `size`×`size`, for the window icon.
pub fn icon_rgba(img: &Img, size: usize) -> Vec<u8> {
    crate::media::scale_to(img, size).to_rgba_bytes()
}

/// Build the game for this computer: an .exe on Windows, an .app on a Mac.
pub fn build_game(proj: &Project, out: &Path) -> Result<Built, String> {
    if cfg!(target_os = "macos") {
        let exe = std::env::current_exe().map_err(|e| format!("Could not find the engine program: {e}"))?;
        make_app(&exe, out, &proj.settings.title, icon_image(proj).as_ref(), Some(proj))
    } else {
        build_game_exe(proj, out)
    }
}

/// The game inside a Mac app, next to the program that is running.
pub fn app_resource(exe_dir: &Path, name: &str) -> Option<PathBuf> {
    let f = exe_dir.parent()?.join("Resources").join(name);
    f.is_file().then_some(f)
}

/// Make a Mac app from the engine program. With a `game` it just plays that game.
pub fn make_app(exe: &Path, out: &Path, title: &str, icon: Option<&Img>, game: Option<&Project>) -> Result<Built, String> {
    let err = |what: &str, e: std::io::Error| format!("Could not {what}: {e}");
    let real = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    if real(exe).starts_with(real(out)) {
        return Err("Choose a different file name: that's the app you are using now.".into());
    }
    // Only ever replace something that is an app made by this engine.
    if out.exists() && !out.join("Contents/MacOS/pixelquest").is_file() {
        return Err(format!("{} already exists and is not a PixelQuest game. Choose a different name.", out.display()));
    }
    let stem = out.file_stem().unwrap_or_default().to_string_lossy().to_string();
    let tmp = out.with_file_name(format!("{stem} (building).app"));
    let _ = std::fs::remove_dir_all(&tmp);
    let contents = tmp.join("Contents");
    let (bin, res) = (contents.join("MacOS"), contents.join("Resources"));
    std::fs::create_dir_all(&bin).map_err(|e| err("make the app", e))?;
    std::fs::create_dir_all(&res).map_err(|e| err("make the app", e))?;
    std::fs::copy(exe, bin.join("pixelquest")).map_err(|e| err("copy the engine program", e))?;
    let has_icon = match icon.map(icns_bytes) {
        Some(Ok(b)) => std::fs::write(res.join("icon.icns"), b).is_ok(),
        _ => false,
    };
    if let Some(p) = game {
        let json = serde_json::to_string(p).map_err(|e| e.to_string())?;
        std::fs::write(res.join("game.rpgdata"), json).map_err(|e| err("write the game", e))?;
    }
    std::fs::write(contents.join("Info.plist"), info_plist(title, game.is_some())).map_err(|e| err("write the app", e))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(bin.join("pixelquest"), std::fs::Permissions::from_mode(0o755)).map_err(|e| err("make the app", e))?;
    }
    // Sign it for this Mac (no account needed). Without it, Apple chips may refuse a copied program.
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("/usr/bin/codesign").args(["--force", "--sign", "-"]).arg(&tmp).output();
    }
    // A virus scanner can hold a new file for a moment: try a few times.
    let patient = |f: &dyn Fn() -> std::io::Result<()>| -> std::io::Result<()> {
        for _ in 0..20 {
            if f().is_ok() {
                return Ok(());
            }
            std::thread::sleep(std::time::Duration::from_millis(150));
        }
        f()
    };
    if out.exists() {
        patient(&|| if out.exists() { std::fs::remove_dir_all(out) } else { Ok(()) }).map_err(|e| err("replace the old app (is it still running?)", e))?;
    }
    patient(&|| std::fs::rename(&tmp, out)).map_err(|e| err("save the app", e))?;
    let size = |p: PathBuf| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
    let bytes = size(out.join("Contents/MacOS/pixelquest")) + size(out.join("Contents/Resources/game.rpgdata"));
    Ok(Built { path: out.to_path_buf(), bytes, icon: has_icon })
}

fn info_plist(title: &str, game: bool) -> String {
    let name = title.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    // A name for the system: letters, numbers and dashes only.
    let id: String = title.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
    let id = if game { format!("pixelquest.game.{id}") } else { "pixelquest.studio".to_string() };
    let pairs = [
        ("CFBundleName", name.as_str()),
        ("CFBundleDisplayName", name.as_str()),
        ("CFBundleIdentifier", id.as_str()),
        ("CFBundleExecutable", "pixelquest"),
        ("CFBundleIconFile", "icon"),
        ("CFBundlePackageType", "APPL"),
        ("CFBundleInfoDictionaryVersion", "6.0"),
        ("CFBundleShortVersionString", env!("CARGO_PKG_VERSION")),
        ("CFBundleVersion", env!("CARGO_PKG_VERSION")),
        ("LSMinimumSystemVersion", "11.0"),
    ];
    let rows: String = pairs.iter().map(|(k, v)| format!("  <key>{k}</key><string>{v}</string>\n")).collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n{rows}  <key>NSHighResolutionCapable</key><true/>\n</dict>\n</plist>\n"
    )
}

/// A Mac icon file: PNG pictures in a few sizes.
fn icns_bytes(img: &Img) -> Result<Vec<u8>, String> {
    let mut body = Vec::new();
    for (kind, size) in [(b"ic07", 128usize), (b"ic08", 256), (b"ic09", 512)] {
        let png = png_bytes(&crate::media::scale_to(img, size))?;
        body.extend_from_slice(kind);
        body.extend_from_slice(&(png.len() as u32 + 8).to_be_bytes());
        body.extend_from_slice(&png);
    }
    let mut v = b"icns".to_vec();
    v.extend_from_slice(&(body.len() as u32 + 8).to_be_bytes());
    v.extend_from_slice(&body);
    Ok(v)
}

pub fn build_game_exe(proj: &Project, out: &Path) -> Result<Built, String> {
    let exe = std::env::current_exe().map_err(|e| format!("Could not find the engine program: {e}"))?;
    if let (Ok(a), Ok(b)) = (exe.canonicalize(), out.canonicalize()) {
        if a == b {
            return Err("Choose a different file name: that's the editor itself.".into());
        }
    }
    let mut bytes = std::fs::read(&exe).map_err(|e| format!("Could not read the engine program: {e}"))?;
    let n = engine_len(&bytes);
    bytes.truncate(n);
    patch_gui_subsystem(&mut bytes);
    if let Some(dir) = out.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let tmp = out.with_extension("exe.part");
    std::fs::write(&tmp, &bytes).map_err(|e| format!("Could not write {}: {e}", tmp.display()))?;
    drop(bytes);

    let icon = match icon_image(proj) {
        Some(img) => set_icon(&tmp, &img).is_ok(),
        None => false,
    };

    let json = serde_json::to_string(proj).map_err(|e| e.to_string())?;
    let write = || -> std::io::Result<()> {
        let mut f = std::fs::OpenOptions::new().append(true).open(&tmp)?;
        f.write_all(json.as_bytes())?;
        f.write_all(&(json.len() as u64).to_le_bytes())?;
        f.write_all(MAGIC)?;
        f.flush()
    };
    if let Err(e) = write() {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("Could not write the game: {e}"));
    }
    if out.exists() {
        if let Err(e) = std::fs::remove_file(out) {
            let _ = std::fs::remove_file(&tmp);
            return Err(format!("Could not replace {} (is the game still running?): {e}", out.display()));
        }
    }
    std::fs::rename(&tmp, out).map_err(|e| format!("Could not save {}: {e}", out.display()))?;
    let size = std::fs::metadata(out).map(|m| m.len()).unwrap_or(0);
    Ok(Built { path: out.to_path_buf(), bytes: size, icon })
}

// ---------------------------------------------------------------------------
// Icon resources
// ---------------------------------------------------------------------------

/// Icon image in the classic format (BITMAPINFOHEADER + colors + transparency mask).
fn dib_bytes(img: &Img) -> Vec<u8> {
    let (w, h) = (img.w, img.h);
    let mask_row = w.div_ceil(32) * 4;
    let mut v = Vec::new();
    v.extend_from_slice(&40u32.to_le_bytes());
    v.extend_from_slice(&(w as i32).to_le_bytes());
    v.extend_from_slice(&(h as i32 * 2).to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&32u16.to_le_bytes());
    v.extend_from_slice(&0u32.to_le_bytes());
    v.extend_from_slice(&((w * h * 4 + mask_row * h) as u32).to_le_bytes());
    v.extend_from_slice(&[0u8; 16]);
    for y in (0..h).rev() {
        for x in 0..w {
            let [r, g, b, a] = split(img.get(x as i32, y as i32));
            v.extend_from_slice(&[b, g, r, a]);
        }
    }
    for y in (0..h).rev() {
        let mut row = vec![0u8; mask_row];
        for x in 0..w {
            if alpha(img.get(x as i32, y as i32)) == 0 {
                row[x / 8] |= 0x80 >> (x % 8);
            }
        }
        v.extend_from_slice(&row);
    }
    v
}

pub fn png_bytes(img: &Img) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, img.w as u32, img.h as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut wr = enc.write_header().map_err(|e| e.to_string())?;
        wr.write_image_data(&img.to_rgba_bytes()).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

#[cfg(windows)]
fn set_icon(path: &Path, img: &Img) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    extern "system" {
        fn BeginUpdateResourceW(file: *const u16, delete_existing: i32) -> isize;
        fn UpdateResourceW(h: isize, ty: *const u16, name: *const u16, lang: u16, data: *const u8, size: u32) -> i32;
        fn EndUpdateResourceW(h: isize, discard: i32) -> i32;
    }
    const RT_ICON: usize = 3;
    const RT_GROUP_ICON: usize = 14;

    let sizes = [16usize, 32, 48, 256];
    let mut images = Vec::new();
    for &s in &sizes {
        let big = crate::media::scale_to(img, s);
        images.push(if s >= 256 { png_bytes(&big)? } else { dib_bytes(&big) });
    }
    let mut group = Vec::new();
    group.extend_from_slice(&0u16.to_le_bytes());
    group.extend_from_slice(&1u16.to_le_bytes());
    group.extend_from_slice(&(sizes.len() as u16).to_le_bytes());
    for (i, (&s, data)) in sizes.iter().zip(&images).enumerate() {
        let b = if s >= 256 { 0 } else { s as u8 };
        group.extend_from_slice(&[b, b, 0, 0]);
        group.extend_from_slice(&1u16.to_le_bytes());
        group.extend_from_slice(&32u16.to_le_bytes());
        group.extend_from_slice(&(data.len() as u32).to_le_bytes());
        group.extend_from_slice(&(i as u16 + 1).to_le_bytes());
    }
    let wpath: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    unsafe {
        let h = BeginUpdateResourceW(wpath.as_ptr(), 0);
        if h == 0 {
            return Err("could not open the program for the icon".into());
        }
        let mut ok = true;
        for (i, data) in images.iter().enumerate() {
            ok &= UpdateResourceW(h, RT_ICON as *const u16, (i + 1) as *const u16, 0, data.as_ptr(), data.len() as u32) != 0;
        }
        ok &= UpdateResourceW(h, RT_GROUP_ICON as *const u16, 1usize as *const u16, 0, group.as_ptr(), group.len() as u32) != 0;
        let done = EndUpdateResourceW(h, if ok { 0 } else { 1 }) != 0;
        if !ok || !done {
            return Err("could not add the icon".into());
        }
    }
    Ok(())
}

#[cfg(not(windows))]
fn set_icon(_path: &Path, img: &Img) -> Result<(), String> {
    let _ = dib_bytes(img);
    Err("icons are only supported on Windows".into())
}

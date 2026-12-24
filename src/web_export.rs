//! A game as a website, as an Android app, and as a project for iPhone apps.
//!
//! All three are one page: assets/web/player.html with the engine (compiled for browsers, see
//! web/) and the game packed into it. No server and no other files are needed, so the page also
//! works by double-clicking it.

use crate::apk;
use crate::exe_build::{icon_image, png_bytes, Built};
use crate::project::*;
use crate::sign;
use std::io::Write;
use std::path::Path;

const PAGE: &str = include_str!("../web/player.html");
const GLUE: &str = include_str!("../assets/web/player.js");
/// The engine for browsers, already packed (raw deflate).
const ENGINE: &[u8] = include_bytes!("../assets/web/player.wasm.z");
const DEX: &[u8] = include_bytes!("../assets/android/classes.dex");

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum For {
    /// One file to double-click or to send.
    File,
    /// In the zip for a web server: can be put on the home screen, and works offline there.
    Web,
    /// Inside an app.
    App,
}

pub fn deflate(data: &[u8]) -> Vec<u8> {
    let mut e = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::new(8));
    e.write_all(data).and_then(|_| e.finish()).unwrap_or_default()
}

fn base64(data: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::with_capacity(data.len() * 4 / 3 + 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (c.get(1).copied().unwrap_or(0) as u32) << 8 | c.get(2).copied().unwrap_or(0) as u32;
        for i in 0..4 {
            o.push(if i <= c.len() { ABC[(n >> (18 - 6 * i)) as usize & 63] as char } else { '=' });
        }
    }
    o
}

fn html_text(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
/// A text as a JavaScript or JSON value that can also stand inside a page.
fn js_text(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".into()).replace('<', "\\u003c")
}

/// The icon as a PNG of this size, on a colored ground when `full`.
fn icon(proj: &Project, size: usize, full: bool) -> Result<Vec<u8>, String> {
    let img = icon_image(proj).unwrap_or_else(|| Img::filled(16, 16, 0x6ed27aff));
    let inner = if full { size * 3 / 4 / img.w.max(1) * img.w.max(1) } else { size };
    let pic = crate::media::scale_to(&img, inner.max(img.w.max(1)));
    if !full {
        return png_bytes(&pic);
    }
    let mut o = Img::filled(size, size, 0x2a3350ff);
    // a soft light from above
    for y in 0..size {
        for x in 0..size {
            let k = (size - y) * 60 / size;
            o.px[y * size + x] = crate::gfx::blend(0x232b46ff, 0x7c9ad800 | k as u32 * 2);
        }
    }
    let at = (size - pic.w.min(size)) / 2;
    for y in 0..pic.h.min(size - at) {
        for x in 0..pic.w.min(size - at) {
            let c = pic.px[y * pic.w + x];
            if c & 255 != 0 {
                let i = (y + at) * size + x + at;
                o.px[i] = crate::gfx::blend(o.px[i], c);
            }
        }
    }
    png_bytes(&o)
}

/// The whole game as one page.
pub fn page(proj: &Project, kind: For) -> Result<String, String> {
    if ENGINE.len() < 1000 {
        return Err("This PixelQuest was built without the player for websites (run web/build.ps1 first).".into());
    }
    let json = serde_json::to_string(proj).map_err(|e| e.to_string())?;
    let title = proj.settings.title.trim();
    let touch: Vec<String> = proj
        .touch_keys()
        .iter()
        .map(|t| format!("{{key:{},label:{},side:{},x:{:.1},y:{:.1},size:{:.1}}}", js_text(&t.key), js_text(&t.label), js_text(if t.right { "right" } else { "left" }), t.x, t.y, t.size))
        .collect();
    let head = match kind {
        For::File => String::new(),
        For::Web => "<link rel=\"manifest\" href=\"manifest.webmanifest\">".into(),
        For::App => "<script>window.PQAPP = true;</script>".into(),
    };
    let icon = format!("data:image/png;base64,{}", base64(&icon(proj, 192, true)?));
    // Every {{NAME}} once, from the front to the back: what is put in is never read again.
    let mut out = String::with_capacity(PAGE.len() + GLUE.len() + (ENGINE.len() + json.len()) * 3 / 2);
    let mut rest = PAGE;
    while let Some(i) = rest.find("{{") {
        out.push_str(&rest[..i]);
        let Some(end) = rest[i..].find("}}") else { break };
        match &rest[i + 2..i + end] {
            "TITLE" => out.push_str(&html_text(title)),
            "ICON" => out.push_str(&icon),
            "HEAD" => out.push_str(&head),
            "GLUE" => out.push_str(&GLUE.replace("</script", "<\\/script")),
            "GAME" => out.push_str(&base64(&deflate(json.as_bytes()))),
            "ENGINE" => out.push_str(&base64(ENGINE)),
            "NAME" => out.push_str(&js_text(title)),
            "TOUCH" => out.push_str(&format!("[{}]", touch.join(","))),
            other => return Err(format!("player.html: nobody knows {{{{{other}}}}}")),
        }
        rest = &rest[i + end + 2..];
    }
    out.push_str(rest);
    Ok(out)
}

fn write(path: &Path, data: &[u8]) -> Result<Built, String> {
    std::fs::write(path, data).map_err(|e| format!("Could not save {}: {e}", path.display()))?;
    Ok(Built { path: path.to_path_buf(), bytes: data.len() as u64, icon: true })
}

/// The website: one page to double-click, and next to it a zip to upload.
pub fn build_site(proj: &Project, out: &Path) -> Result<Built, String> {
    let title = proj.settings.title.trim();
    let web = page(proj, For::Web)?;
    let hash = sign::sha256(web.as_bytes())[..6].iter().map(|b| format!("{b:02x}")).collect::<String>();
    let name = js_text(title);
    let manifest = format!(
        "{{\"name\":{name},\"short_name\":{name},\"start_url\":\"./index.html\",\"scope\":\"./\",\"display\":\"fullscreen\",\"background_color\":\"#0c0a12\",\"theme_color\":\"#0c0a12\",\"icons\":[{{\"src\":\"icon-192.png\",\"sizes\":\"192x192\",\"type\":\"image/png\",\"purpose\":\"any maskable\"}},{{\"src\":\"icon-512.png\",\"sizes\":\"512x512\",\"type\":\"image/png\",\"purpose\":\"any maskable\"}}]}}"
    );
    // The newest game when there is internet, the last one without.
    let worker = format!(
        "const CACHE = \"pixelquest-{hash}\";\nconst FILES = [\"./index.html\", \"./manifest.webmanifest\", \"./icon-192.png\"];\nself.addEventListener(\"install\", e => {{ self.skipWaiting(); e.waitUntil(caches.open(CACHE).then(c => c.addAll(FILES))); }});\nself.addEventListener(\"activate\", e => e.waitUntil(caches.keys().then(k => Promise.all(k.filter(n => n.startsWith(\"pixelquest-\") && n !== CACHE).map(n => caches.delete(n)))).then(() => clients.claim())));\nself.addEventListener(\"fetch\", e => {{ if (e.request.method === \"GET\") e.respondWith(fetch(e.request).catch(() => caches.match(e.request, {{ ignoreSearch: true }}).then(r => r || caches.match(\"./index.html\")))); }});\n"
    );
    let (small, big) = (icon(proj, 192, true)?, icon(proj, 512, true)?);
    let zip = apk::plain_zip(&[("index.html", web.as_bytes()), ("manifest.webmanifest", manifest.as_bytes()), ("sw.js", worker.as_bytes()), ("icon-192.png", &small), ("icon-512.png", &big)], &deflate);
    let stem = out.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Game".into());
    write(&out.with_file_name(format!("{stem} website.zip")), &zip)?;
    write(&out.with_extension("html"), page(proj, For::File)?.as_bytes())
}

/// The key every Android app of this computer is signed with. It is made once: with another key,
/// phones don't take an update of an app they already have.
fn android_key(keys: &Path) -> Result<sign::Key, String> {
    let f = keys.join("android-key.bin");
    if let Some(k) = std::fs::read(&f).ok().and_then(|b| <[u8; 32]>::try_from(b).ok()).and_then(|b| sign::Key::new(&b)) {
        return Ok(k);
    }
    if f.exists() {
        return Err(format!("The key for Android apps is damaged: {}. Put your copy of it back, or move it away to get a new one.", f.display()));
    }
    loop {
        let mut b = [0u8; 32];
        getrandom::getrandom(&mut b).map_err(|e| format!("No random numbers for the key: {e}"))?;
        if let Some(k) = sign::Key::new(&b) {
            std::fs::create_dir_all(keys).and_then(|_| std::fs::write(&f, b)).map_err(|e| format!("Could not keep the key for Android apps: {e}"))?;
            return Ok(k);
        }
    }
}

/// An Android app: copy the .apk to a phone and tap it.
pub fn build_android(proj: &Project, out: &Path, keys: &Path) -> Result<Built, String> {
    if DEX.len() < 100 {
        return Err("This PixelQuest was built without the program for Android (run tools/android/build.ps1 first).".into());
    }
    let page = page(proj, For::App)?;
    let title = proj.settings.title.trim();
    // Minutes since 2024: always more than last time.
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let version = (now.saturating_sub(1_704_067_200) / 60).max(1) as u32;
    let key = android_key(keys)?;
    let app = apk::App { title: if title.is_empty() { "Game" } else { title }, id: &apk::id_of(title), version, icon: &icon(proj, 192, true)?, page: page.as_bytes(), dex: DEX };
    write(out, &apk::build(&app, &key, &key.certificate("PixelQuest Studio"), &deflate))
}

const SWIFT: &str = include_str!("../tools/ios/GameApp.swift");
const XCODE: &str = include_str!("../tools/ios/project.pbxproj");
const IOS_HELP: &str = include_str!("../tools/ios/START HERE.txt");

/// An iPhone and iPad app as an Xcode project: Apple only lets a Mac finish it.
pub fn build_ios(proj: &Project, out: &Path) -> Result<Built, String> {
    let page = page(proj, For::App)?;
    let title = proj.settings.title.trim();
    let title = if title.is_empty() { "Game" } else { title };
    let name: String = title.chars().filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-').collect::<String>().trim().to_string();
    let name = if name.is_empty() { "Game".into() } else { name };
    let quoted = title.replace('\\', "\\\\").replace('"', "\\\"");
    let project = XCODE.replace("__TITLE__", &quoted).replace("__ID__", &apk::id_of(title));
    let catalog = "{\"info\":{\"author\":\"xcode\",\"version\":1}}";
    let icons = "{\"images\":[{\"filename\":\"icon.png\",\"idiom\":\"universal\",\"platform\":\"ios\",\"size\":\"1024x1024\"}],\"info\":{\"author\":\"xcode\",\"version\":1}}";
    let picture = icon(proj, 1024, true)?;
    let help = IOS_HELP.replace("__TITLE__", title).replace("__NAME__", &name);
    let at = |f: &str| format!("{name}/{f}");
    let files = [
        (at("START HERE.txt"), help.as_bytes()),
        (at(&format!("{name}.xcodeproj/project.pbxproj")), project.as_bytes()),
        (at("Game/GameApp.swift"), SWIFT.as_bytes()),
        (at("Game/index.html"), page.as_bytes()),
        (at("Game/Assets.xcassets/Contents.json"), catalog.as_bytes()),
        (at("Game/Assets.xcassets/AppIcon.appiconset/Contents.json"), icons.as_bytes()),
        (at("Game/Assets.xcassets/AppIcon.appiconset/icon.png"), &picture),
    ];
    let list: Vec<(&str, &[u8])> = files.iter().map(|(n, d)| (n.as_str(), *d)).collect();
    write(out, &apk::plain_zip(&list, &deflate))
}

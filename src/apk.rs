//! An Android app (.apk) without Android Studio: a small zip with the page of the website export,
//! a finished little program that shows it (tools/android), an icon, and a signature.

use crate::sign::{sha256, Key};

pub struct App<'a> {
    pub title: &'a str,
    /// Like "pixelquest.game.snowlight": says which app it is. Two apps with the same one replace each other.
    pub id: &'a str,
    /// Has to go up with every update.
    pub version: u32,
    /// 192x192 PNG.
    pub icon: &'a [u8],
    pub page: &'a [u8],
    /// The program (tools/android/MainActivity.java, compiled).
    pub dex: &'a [u8],
}

/// "Snowlight Eve" -> "pixelquest.game.snowlighteve"
pub fn id_of(title: &str) -> String {
    let mut s: String = title.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_lowercase()).take(40).collect();
    if s.is_empty() || s.starts_with(|c: char| c.is_ascii_digit()) {
        let n = title.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
        s = format!("g{s}{n}");
    }
    format!("pixelquest.game.{s}")
}

fn w16(o: &mut Vec<u8>, n: usize) {
    o.extend_from_slice(&(n as u16).to_le_bytes());
}
fn w32(o: &mut Vec<u8>, n: usize) {
    o.extend_from_slice(&(n as u32).to_le_bytes());
}

// ---------------------------------------------------------------------------
// The manifest and the icon list, in Android's own binary format
// ---------------------------------------------------------------------------

/// All texts of a file in one block.
fn string_pool(all: &[String]) -> Vec<u8> {
    let (mut offs, mut text) = (vec![], vec![]);
    for s in all {
        w32(&mut offs, text.len());
        let u: Vec<u16> = s.encode_utf16().collect();
        w16(&mut text, u.len());
        u.iter().for_each(|c| w16(&mut text, *c as usize));
        w16(&mut text, 0);
    }
    while text.len() % 4 != 0 {
        text.push(0);
    }
    let start = 28 + offs.len();
    let mut o = vec![];
    w16(&mut o, 1);
    w16(&mut o, 28);
    w32(&mut o, start + text.len());
    w32(&mut o, all.len());
    [0, 0, start, 0].into_iter().for_each(|n| w32(&mut o, n));
    [o, offs, text].concat()
}

#[derive(Clone)]
enum Val {
    Text(String),
    Num(u32),
    Hex(u32),
    Yes(bool),
    Ref(u32),
}

/// One tag: its attributes (name, number of the name, value), and the tags inside.
struct Tag {
    name: &'static str,
    attrs: Vec<(&'static str, u32, Val)>,
    inside: Vec<Tag>,
}
fn tag(name: &'static str, attrs: Vec<(&'static str, u32, Val)>, inside: Vec<Tag>) -> Tag {
    Tag { name, attrs, inside }
}

const NONE: usize = 0xffff_ffff;
const NS: &str = "http://schemas.android.com/apk/res/android";

fn manifest(app: &App) -> Vec<u8> {
    let text = |s: &str| Val::Text(s.into());
    let main = tag("intent-filter", vec![], vec![
        tag("action", vec![("name", 0x0101_0003, text("android.intent.action.MAIN"))], vec![]),
        tag("category", vec![("name", 0x0101_0003, text("android.intent.category.LAUNCHER"))], vec![]),
    ]);
    // turning the phone doesn't start the game again
    let activity = tag("activity", vec![("name", 0x0101_0003, text("pixelquest.player.MainActivity")), ("exported", 0x0101_0010, Val::Yes(true)), ("launchMode", 0x0101_001d, Val::Num(1)), ("configChanges", 0x0101_001f, Val::Hex(0x1ff0))], vec![main]);
    let application = tag(
        "application",
        vec![("theme", 0x0101_0000, Val::Ref(0x0103_0007)), ("label", 0x0101_0001, text(app.title)), ("icon", 0x0101_0002, Val::Ref(0x7f01_0000)), ("allowBackup", 0x0101_0280, Val::Yes(true)), ("hardwareAccelerated", 0x0101_02d3, Val::Yes(true)), ("isGame", 0x0101_03f4, Val::Yes(true))],
        vec![activity],
    );
    let feature = |n: &str| tag("uses-feature", vec![("name", 0x0101_0003, text(n)), ("required", 0x0101_028e, Val::Yes(false))], vec![]);
    let root = tag(
        "manifest",
        vec![("versionCode", 0x0101_021b, Val::Num(app.version)), ("versionName", 0x0101_021c, text(&format!("1.{}", app.version))), ("package", 0, text(app.id))],
        vec![tag("uses-sdk", vec![("minSdkVersion", 0x0101_020c, Val::Num(24)), ("targetSdkVersion", 0x0101_0270, Val::Num(34))], vec![]), feature("android.hardware.touchscreen"), feature("android.hardware.gamepad"), application],
    );

    // the names with a number come first in the list of texts
    let mut names: Vec<(&str, u32)> = vec![];
    fn collect(t: &Tag, names: &mut Vec<(&'static str, u32)>) {
        for a in &t.attrs {
            if a.1 != 0 && !names.contains(&(a.0, a.1)) {
                names.push((a.0, a.1));
            }
        }
        t.inside.iter().for_each(|t| collect(t, names));
    }
    collect(&root, &mut names);
    names.sort_by_key(|n| n.1);
    let mut pool: Vec<String> = names.iter().map(|n| n.0.to_string()).collect();
    let mut put = |s: &str| -> usize {
        // (after the names, so that no other text gets the place of a name)
        match pool.iter().skip(names.len()).position(|p| p == s) {
            Some(i) => i + names.len(),
            None => {
                pool.push(s.to_string());
                pool.len() - 1
            }
        }
    };
    let (ns, prefix) = (put(NS), put("android"));
    let mut body = vec![];
    let node = |o: &mut Vec<u8>, kind: usize, size: usize| {
        w16(o, kind);
        w16(o, 16);
        w32(o, size);
        w32(o, 1);
        w32(o, NONE);
    };
    node(&mut body, 0x0100, 24);
    w32(&mut body, prefix);
    w32(&mut body, ns);
    fn write(t: &Tag, o: &mut Vec<u8>, ns: usize, names: &[(&str, u32)], put: &mut dyn FnMut(&str) -> usize, node: &dyn Fn(&mut Vec<u8>, usize, usize)) {
        let name = put(t.name);
        node(o, 0x0102, 36 + 20 * t.attrs.len());
        w32(o, NONE);
        w32(o, name);
        [20, 20, t.attrs.len(), 0, 0, 0].into_iter().for_each(|n| w16(o, n));
        let mut attrs: Vec<_> = t.attrs.iter().collect();
        attrs.sort_by_key(|a| if a.1 == 0 { u32::MAX } else { a.1 });
        for (n, id, v) in attrs {
            w32(o, if *id == 0 { NONE } else { ns });
            let at = if *id == 0 { put(n) } else { names.iter().position(|x| x == &(*n, *id)).unwrap_or(0) };
            w32(o, at);
            let (raw, kind, data) = match v {
                Val::Text(s) => {
                    let i = put(s);
                    (i, 0x03, i)
                }
                Val::Num(n) => (NONE, 0x10, *n as usize),
                Val::Hex(n) => (NONE, 0x11, *n as usize),
                Val::Yes(b) => (NONE, 0x12, if *b { NONE } else { 0 }),
                Val::Ref(n) => (NONE, 0x01, *n as usize),
            };
            w32(o, raw);
            w16(o, 8);
            o.extend([0, kind]);
            w32(o, data);
        }
        t.inside.iter().for_each(|t| write(t, o, ns, names, put, node));
        node(o, 0x0103, 24);
        w32(o, NONE);
        w32(o, name);
    }
    write(&root, &mut body, ns, &names, &mut put, &node);
    node(&mut body, 0x0101, 24);
    w32(&mut body, prefix);
    w32(&mut body, ns);

    let texts = string_pool(&pool);
    let mut ids = vec![];
    w16(&mut ids, 0x0180);
    w16(&mut ids, 8);
    w32(&mut ids, 8 + 4 * names.len());
    names.iter().for_each(|n| w32(&mut ids, n.1 as usize));
    let mut o = vec![];
    w16(&mut o, 3);
    w16(&mut o, 8);
    w32(&mut o, 8 + texts.len() + ids.len() + body.len());
    [o, texts, ids, body].concat()
}

/// The list of pictures: only the icon, number 0x7f010000.
fn resources(id: &str) -> Vec<u8> {
    let values = string_pool(&["res/icon.png".into()]);
    let (types, keys) = (string_pool(&["mipmap".into()]), string_pool(&["icon".into()]));
    let mut spec = vec![];
    w16(&mut spec, 0x0202);
    w16(&mut spec, 16);
    w32(&mut spec, 20);
    [1, 1, 0].into_iter().for_each(|n| w32(&mut spec, n));
    let mut kind = vec![];
    w16(&mut kind, 0x0201);
    w16(&mut kind, 84);
    w32(&mut kind, 84 + 4 + 16);
    [1, 1, 88].into_iter().for_each(|n| w32(&mut kind, n));
    let mut config = vec![0u8; 64];
    config[0] = 64;
    config[14..16].copy_from_slice(&640u16.to_le_bytes()); // made for sharp screens
    kind.extend(config);
    w32(&mut kind, 0);
    w16(&mut kind, 8);
    w16(&mut kind, 0);
    w32(&mut kind, 0);
    w16(&mut kind, 8);
    kind.extend([0, 3]);
    w32(&mut kind, 0);

    let mut pack = vec![];
    w16(&mut pack, 0x0200);
    w16(&mut pack, 288);
    w32(&mut pack, 288 + types.len() + keys.len() + spec.len() + kind.len());
    w32(&mut pack, 0x7f);
    let mut name: Vec<u16> = id.encode_utf16().take(127).collect();
    name.resize(128, 0);
    name.iter().for_each(|c| w16(&mut pack, *c as usize));
    [288, 1, 288 + types.len(), 1, 0].into_iter().for_each(|n| w32(&mut pack, n));
    let pack = [pack, types, keys, spec, kind].concat();
    let mut o = vec![];
    w16(&mut o, 2);
    w16(&mut o, 12);
    w32(&mut o, 12 + values.len() + pack.len());
    w32(&mut o, 1);
    [o, values, pack].concat()
}

// ---------------------------------------------------------------------------
// The zip and its signature
// ---------------------------------------------------------------------------

fn crc32(data: &[u8]) -> u32 {
    let table: Vec<u32> = (0..256u32).map(|n| (0..8).fold(n, |c, _| if c & 1 == 1 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 })).collect();
    !data.iter().fold(!0u32, |c, b| table[((c ^ *b as u32) & 255) as usize] ^ (c >> 8))
}

/// The files, one after another, and the list of them (the zip's ending comes later).
fn zip(files: &[(&str, &[u8], bool)], deflate: &dyn Fn(&[u8]) -> Vec<u8>) -> (Vec<u8>, Vec<u8>) {
    let (mut o, mut list) = (vec![], vec![]);
    for (name, data, small) in files {
        let packed = small.then(|| deflate(data));
        let body: &[u8] = packed.as_deref().unwrap_or(data);
        let head = |o: &mut Vec<u8>, extra: usize| {
            [20, 0x0800, if *small { 8 } else { 0 }, 0, 0x5821].into_iter().for_each(|n| w16(o, n)); // 1 January 2024
            w32(o, crc32(data) as usize);
            w32(o, body.len());
            w32(o, data.len());
            w16(o, name.len());
            w16(o, extra);
        };
        let at = o.len();
        // files that aren't packed start at a multiple of 4: Android reads them right out of the zip
        let pad = if *small { 0 } else { (4 - (at + 30 + name.len()) % 4) % 4 };
        w32(&mut o, 0x0403_4b50);
        head(&mut o, pad);
        o.extend(name.as_bytes());
        o.resize(o.len() + pad, 0);
        o.extend(body);
        w32(&mut list, 0x0201_4b50);
        w16(&mut list, 20);
        head(&mut list, 0);
        [0, 0, 0].into_iter().for_each(|n| w16(&mut list, n));
        w32(&mut list, 0);
        w32(&mut list, at);
        list.extend(name.as_bytes());
    }
    (o, list)
}

/// An ordinary zip.
pub fn plain_zip(files: &[(&str, &[u8])], deflate: &dyn Fn(&[u8]) -> Vec<u8>) -> Vec<u8> {
    let all: Vec<(&str, &[u8], bool)> = files.iter().map(|(n, d)| (*n, *d, !n.ends_with(".png"))).collect();
    let (body, list) = zip(&all, deflate);
    let end = zip_end(all.len(), list.len(), body.len());
    [body, list, end].concat()
}

fn zip_end(files: usize, list: usize, at: usize) -> Vec<u8> {
    let mut o = vec![];
    w32(&mut o, 0x0605_4b50);
    [0, 0, files, files].into_iter().for_each(|n| w16(&mut o, n));
    w32(&mut o, list);
    w32(&mut o, at);
    w16(&mut o, 0);
    o
}

fn sized(parts: &[&[u8]]) -> Vec<u8> {
    let mut o = vec![];
    w32(&mut o, parts.iter().map(|p| p.len()).sum());
    parts.iter().for_each(|p| o.extend_from_slice(p));
    o
}

/// The whole app.
pub fn build(app: &App, key: &Key, certificate: &[u8], deflate: &dyn Fn(&[u8]) -> Vec<u8>) -> Vec<u8> {
    let (man, res) = (manifest(app), resources(app.id));
    let files: [(&str, &[u8], bool); 5] = [("AndroidManifest.xml", &man, true), ("resources.arsc", &res, false), ("classes.dex", app.dex, true), ("res/icon.png", app.icon, false), ("assets/index.html", app.page, true)];
    let (body, list) = zip(&files, deflate);
    let end = |at: usize| zip_end(files.len(), list.len(), at);
    // Signature scheme 2: a check number over everything, 1 MB at a time.
    let first_end = end(body.len());
    let mut sums = vec![];
    for part in [&body[..], &list, &first_end] {
        for c in part.chunks(1 << 20) {
            sums.push(sha256(&[&[0xa5][..], &(c.len() as u32).to_le_bytes(), c].concat()));
        }
    }
    let all = sha256(&[&[0x5a][..], &(sums.len() as u32).to_le_bytes(), &sums.concat()].concat());
    const WAY: [u8; 4] = 0x0201u32.to_le_bytes(); // ECDSA with SHA-256
    let digests = sized(&[&sized(&[&WAY, &sized(&[&all])])]);
    let data = [digests, sized(&[&sized(&[certificate])]), sized(&[])].concat();
    let sig = sized(&[&sized(&[&WAY, &sized(&[&key.sign(&data)])])]);
    let signer = sized(&[&sized(&[&sized(&[&data]), &sig, &sized(&[&key.public()])])]);
    let mut block = vec![];
    block.extend_from_slice(&(signer.len() as u64 + 4).to_le_bytes());
    w32(&mut block, 0x7109_871a);
    block.extend(signer);
    let size = (block.len() as u64 + 24).to_le_bytes();
    let block = [&size[..], &block, &size, b"APK Sig Block 42"].concat();
    let end = end(body.len() + block.len());
    [body, block, list, end].concat()
}

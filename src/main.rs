//! PixelQuest Studio: a simple engine + editor for Game Boy style pixel art RPGs.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod editor;
#[cfg(debug_assertions)]
mod film;
#[cfg(debug_assertions)]
mod playtest;

// The engine is a part of its own (lib.rs): games, scripts, art and the sample games. The editor is here.
use pq_core::{actions, anim, api_docs, art, art_adv, audio, behaviors, blend, blocks, cards, exe_build, filedlg, game, gear, gfx, height, items, js, links, lua_to_js, media, pack, project, sample, sample_adv, sample_winter, screens, script, story, web_export};

use eframe::egui;
use std::path::PathBuf;
#[cfg(debug_assertions)]
use std::rc::Rc;
use std::sync::Arc;

/// Where an exported game keeps its save file: %APPDATA%\PixelQuest Games\<title>,
/// or Library/Application Support/PixelQuest Games/<title> on a Mac.
fn save_path_for(title: &str, fallback_dir: Option<PathBuf>) -> PathBuf {
    let name = editor::safe_name(title);
    let saves = if cfg!(target_os = "macos") { std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support")) } else { std::env::var_os("APPDATA").map(PathBuf::from) };
    if let Some(saves) = saves {
        let dir = saves.join("PixelQuest Games").join(&name);
        if std::fs::create_dir_all(&dir).is_ok() {
            return dir.join("savegame.json");
        }
    }
    fallback_dir.unwrap_or_else(|| PathBuf::from(".")).join("savegame.json")
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // Developer tools (no window).
    if let Some(i) = args.iter().position(|a| a == "--export-art" || a == "--export-adv-art") {
        let out = args.get(i + 1).cloned().unwrap_or_else(|| "art_preview.png".into());
        let sheet = if args[i] == "--export-adv-art" {
            println!("{} pictures", art_adv::count());
            art::preview_sheet(&art_adv::adventure_tiles(), &art_adv::adventure_sprites(), 1)
        } else {
            art::preview_sheet(&art::default_tiles(), &art::default_sprites(), 1)
        };
        match editor::sprite_editor::save_png(std::path::Path::new(&out), &sheet, 3) {
            Ok(_) => println!("wrote {out}"),
            Err(e) => println!("error: {e}"),
        }
        return;
    }
    if let Some(i) = args.iter().position(|a| a == "--map-shot") {
        // --map-shot out.png project-or-"sample"/"adventure" "map name": the whole map in one picture.
        let out = args.get(i + 1).cloned().unwrap_or_else(|| "map.png".into());
        let which = args.get(i + 2).cloned().unwrap_or_else(|| "sample".into());
        let map = args.get(i + 3).cloned();
        std::process::exit(dev::map_shot(&out, &which, map.as_deref()));
    }
    if let Some(i) = args.iter().position(|a| a == "--pack-shot") {
        // --pack-shot folder: the whole texture pack on maps of the engine, with the hero next to each piece.
        let out = args.get(i + 1).cloned().unwrap_or_else(|| ".".into());
        std::process::exit(dev::pack_shot(&out));
    }
    if let Some(i) = args.iter().position(|a| a == "--gear-shot") {
        // --gear-shot folder: the hero in full outfits, swinging, and the item menu.
        let out = args.get(i + 1).cloned().unwrap_or_else(|| ".".into());
        std::process::exit(dev::gear_shot(&out));
    }
    if let Some(i) = args.iter().position(|a| a == "--shot") {
        // --shot out.png [project-or-"sample"] [map name] [frames]
        let out = args.get(i + 1).cloned().unwrap_or_else(|| "shot.png".into());
        let which = args.get(i + 2).cloned().unwrap_or_else(|| "sample".into());
        let map = args.get(i + 3).cloned();
        let frames: usize = args.get(i + 4).and_then(|s| s.parse().ok()).unwrap_or(30);
        std::process::exit(dev::shot(&out, &which, map.as_deref(), frames));
    }
    if let Some(i) = args.iter().position(|a| a == "--play-shot") {
        // --play-shot folder which list.txt: pictures of moments in a game (see dev::play_shot).
        let get = |k: usize| args.get(i + k).cloned().unwrap_or_default();
        std::process::exit(dev::play_shot(&get(1), &get(2), &get(3)));
    }
    if let Some(i) = args.iter().position(|a| a == "--film") {
        // --film shots.txt folder [shot ...]: moments of Snowlight Eve in widescreen, for the trailer.
        std::process::exit(dev::film(&args[i + 1..]));
    }
    if let Some(i) = args.iter().position(|a| a == "--play-through") {
        // --play-through folder: Snowlight Eve from the start to the end with the keys, with pictures.
        std::process::exit(dev::play_through(args.get(i + 1).cloned()));
    }
    if let Some(i) = args.iter().position(|a| a == "--export") {
        // --export site|android|ios game.rpgproj out: what the buttons in the Game tab do.
        let get = |k: usize| args.get(i + k).cloned().unwrap_or_default();
        let out = PathBuf::from(get(3));
        let game = match get(2).as_str() {
            "winter" => Ok(sample_winter::winter()),
            "adventure" => Ok(sample_adv::adventure()),
            "sample" => Ok(sample::mossbrook()),
            file => project::Project::load(std::path::Path::new(file)),
        };
        let made = game.and_then(|p| match get(1).as_str() {
            "site" => web_export::build_site(&p, &out),
            "android" => web_export::build_android(&p, &out, &editor::base_dir()),
            "ios" => web_export::build_ios(&p, &out),
            "game" => exe_build::build_game(&p, &out),
            what => Err(format!("--export site, android, ios or game, not \"{what}\"")),
        });
        match made {
            Ok(b) => println!("made {} ({:.1} MB)", b.path.display(), b.bytes as f64 / 1_048_576.0),
            Err(e) => {
                println!("{e}");
                std::process::exit(1);
            }
        }
        return;
    }
    if let Some(i) = args.iter().position(|a| a == "--glyphs") {
        // Report characters (from a UTF-8 text file) that egui's fonts can't draw.
        let text = std::fs::read_to_string(args.get(i + 1).map(|s| s.as_str()).unwrap_or("glyphs.txt")).unwrap_or_default();
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            ctx.fonts(|f| {
                let font = egui::FontId::proportional(14.0);
                let missing: Vec<String> = text.chars().filter(|c| !c.is_whitespace() && !f.has_glyph(&font, *c)).map(|c| format!("U+{:04X}", c as u32)).collect();
                println!("missing: {}", missing.join(" "));
            });
        });
        return;
    }
    if let Some(i) = args.iter().position(|a| a == "--ui-shot") {
        std::process::exit(dev::ui_shot(args.get(i + 1).map(|s| s.as_str()).unwrap_or(".")));
    }
    if args.iter().any(|a| a == "--ui-smoke") {
        std::process::exit(dev::ui_smoke());
    }
    if let Some(i) = args.iter().position(|a| a == "--js" || a == "--to-js" || a == "--js-lua") {
        // --js files...: run scripts that need no game. --to-js files...: old Lua as JavaScript. --js-lua: what they compile to.
        for f in &args[i + 1..] {
            let src = std::fs::read_to_string(f).unwrap_or_default();
            match args[i].as_str() {
                "--js" => match pq_core::js::try_out(&src) {
                    Ok(s) => print!("{s}"),
                    Err(e) => println!("MISTAKE {e}"),
                },
                "--js-lua" => match pq_core::js::compile(&src, pq_core::js::Mode::Script) {
                    Ok(c) => println!("{}", c.lua),
                    Err(e) => println!("MISTAKE line {}: {}", e.line, e.msg),
                },
                _ => match pq_core::lua_to_js::convert(&src, pq_core::lua_to_js::From::Thing) {
                    Some(s) => print!("{s}"),
                    None => println!("CAN'T"),
                },
            }
            if args.len() > i + 2 {
                println!("=====");
            }
        }
        return;
    }
    if let Some(i) = args.iter().position(|a| a == "--check") {
        // --check game.rpgproj...: open projects (without changing them), read every script, play every map.
        std::process::exit(dev::check_projects(&args[i + 1..]));
    }
    if let Some(i) = args.iter().position(|a| a == "--selftest") {
        std::process::exit(dev::selftest(&args[i + 1..]));
    }

    if let Some(i) = args.iter().position(|a| a == "--make-app") {
        // --make-app "PixelQuest Studio.app": the editor as a Mac app (used by the Mac start file).
        let out = PathBuf::from(args.get(i + 1).cloned().unwrap_or_else(|| "PixelQuest Studio.app".into()));
        let hero = pack::get().find("Brave Hero").map(|i| media::square(&pack::get().picture(i, 0)));
        let made = std::env::current_exe().map_err(|e| e.to_string()).and_then(|exe| exe_build::make_app(&exe, &out, "PixelQuest Studio", hero.as_ref(), None));
        match made {
            Ok(b) => println!("made {}", b.path.display()),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        return;
    }

    // An exported game: packed inside this program, or game.rpgdata next to it (older exports).
    let exe_dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf()));
    let player: Option<(project::Project, PathBuf)> = exe_build::embedded_game()
        .map(|p| {
            let save = save_path_for(&p.settings.title, exe_dir.clone());
            (p, save)
        })
        .or_else(|| {
            let f = exe_build::app_resource(exe_dir.as_ref()?, "game.rpgdata")?;
            let p = project::Project::load(&f).ok()?;
            let save = save_path_for(&p.settings.title, exe_dir.clone());
            Some((p, save))
        })
        .or_else(|| {
            let f = exe_dir.as_ref()?.join("game.rpgdata");
            let p = project::Project::load(&f).ok()?;
            Some((p, f.with_file_name("savegame.json")))
        });

    let (title, size, min, icon) = if let Some((p, _)) = &player {
        let s = (p.settings.screen_w as f32, p.settings.screen_h as f32);
        (p.settings.title.clone(), [s.0 * 16.0 * 4.0, s.1 * 16.0 * 4.0 + 8.0], [s.0 * 16.0, s.1 * 16.0], exe_build::icon_image(p))
    } else {
        let hero = pack::get().find("Brave Hero").map(|i| media::square(&pack::get().picture(i, 0)));
        ("PixelQuest Studio".to_string(), [1280.0, 800.0], [900.0, 600.0], hero)
    };
    let mut viewport = egui::ViewportBuilder::default().with_inner_size(size).with_min_inner_size(min).with_title(title.clone());
    if let Some(img) = icon {
        viewport = viewport.with_icon(Arc::new(egui::IconData { rgba: exe_build::icon_rgba(&img, 64), width: 64, height: 64 }));
    }
    let options = eframe::NativeOptions { viewport, renderer: eframe::Renderer::Glow, vsync: true, ..Default::default() };
    let result = eframe::run_native(&title, options, Box::new(move |cc| Ok(Box::new(editor::App::new(cc, player)))));
    if let Err(e) = result {
        eprintln!("Could not start: {e}");
    }
}

/// In the finished app the checks are left out: it builds faster and with less memory.
#[cfg(not(debug_assertions))]
mod dev {
    fn only_in_debug() -> i32 {
        eprintln!("The checks and pictures are in the debug build only: cargo run -- --selftest");
        2
    }
    pub fn map_shot(_: &str, _: &str, _: Option<&str>) -> i32 {
        only_in_debug()
    }
    pub fn pack_shot(_: &str) -> i32 {
        only_in_debug()
    }
    pub fn gear_shot(_: &str) -> i32 {
        only_in_debug()
    }
    pub fn shot(_: &str, _: &str, _: Option<&str>, _: usize) -> i32 {
        only_in_debug()
    }
    pub fn play_shot(_: &str, _: &str, _: &str) -> i32 {
        only_in_debug()
    }
    pub fn ui_shot(_: &str) -> i32 {
        only_in_debug()
    }
    pub fn play_through(_: Option<String>) -> i32 {
        only_in_debug()
    }
    pub fn film(_: &[String]) -> i32 {
        only_in_debug()
    }
    pub fn ui_smoke() -> i32 {
        only_in_debug()
    }
    pub fn check_projects(_: &[String]) -> i32 {
        only_in_debug()
    }
    pub fn selftest(_: &[String]) -> i32 {
        only_in_debug()
    }
}

/// Headless checks used during development.
#[cfg(debug_assertions)]
mod dev {
    use super::*;
    use crate::game::{Game, Input};
    use crate::project::{Map, Project};

    fn free_spot(proj: &Project, m: &Map) -> (i32, i32) {
        if m.name == proj.settings.start_map {
            return (proj.settings.start_x, proj.settings.start_y);
        }
        let (cx, cy) = (m.w as i32 / 2, m.h as i32 / 2);
        for r in 0..(m.w.max(m.h) as i32) {
            for y in (cy - r)..=(cy + r) {
                for x in (cx - r)..=(cx + r) {
                    if m.inside(x, y) && !proj.cell_solid(m, x, y) && m.object_at(x, y).is_none() {
                        return (x, y);
                    }
                }
            }
        }
        (cx, cy)
    }

    fn load(which: &str) -> Project {
        match which {
            "sample" => sample::mossbrook(),
            "adventure" => sample_adv::adventure(),
            "winter" => sample_winter::winter(),
            "starter" => sample::starter_project("Starter"),
            "empty" => sample::empty_project("Empty"),
            path => Project::load(std::path::Path::new(path)).unwrap_or_else(|e| {
                println!("{e}");
                std::process::exit(2)
            }),
        }
    }

    /// The whole map in one picture (the view made as big as the map), with the player hidden.
    pub fn map_shot(out: &str, which: &str, map: Option<&str>) -> i32 {
        let proj = load(which);
        let mi = map.and_then(|n| proj.map_index(n)).unwrap_or(0);
        snap(proj, mi, out)
    }

    /// The whole texture pack on maps of the real game, with the hero next to each piece.
    pub fn pack_shot(folder: &str) -> i32 {
        let mut p = sample::mossbrook();
        let hero = p.settings.player_sprite.clone();
        let maps = pack::size_maps(&mut p, &hero);
        maps.iter().enumerate().map(|(k, &m)| snap(p.clone(), m, &std::path::Path::new(folder).join(format!("pack_{}.png", k + 1)).to_string_lossy())).sum()
    }

    const OUTFITS: [&[&str]; 8] = [
        &["Leather Cap", "Leather Tunic", "Wooden Shield", "Short Sword"],
        &["Iron Helmet", "Chest Plate", "Knight Shield", "Notched Broadsword"],
        &["Horned Helmet", "Dragon Scale", "Round Iron Shield", "Double Axe"],
        &["Crown", "Royal Armor", "Sun Shield", "Rapier"],
        &["Wizard Hat", "Wizard Robe", "Crystal Staff"],
        &["Fox Hood", "Fox Cloak", "Spear"],
        &["Leather Cap", "Fox Cloak", "Shell Shield", "Trident"],
        &["Iron Helmet", "Royal Armor", "Tower Shield", "Halberd"],
    ];

    /// The adventure with all gear known and these things on.
    fn geared(items: &[&str]) -> Game {
        let mut p = sample_adv::adventure();
        for (name, _) in items::wearable_in_pack() {
            items::add_from_pack(&mut p, &name);
        }
        p.settings.title_screen = false;
        p.settings.intro_scene = String::new();
        p.game_script = String::new();
        let mi = p.map_index("Saltmere").unwrap();
        let (x, y) = (24, 30);
        let g = Game::new(Rc::new(p), None, Some((mi, x, y)));
        for i in items {
            let mut w = g.world.borrow_mut();
            w.give(i, 1);
            w.wear(i);
        }
        g
    }

    pub fn gear_shot(folder: &str) -> i32 {
        let (cw, ch, k) = (44usize, 46usize, 4usize);
        let mut sheet = project::Img::new(cw * k * 8, ch * k * 8);
        for (row, items) in OUTFITS.iter().enumerate() {
            let mut g = geared(items);
            for _ in 0..60 {
                g.update(1.0 / 60.0, Input::default());
            }
            for col in 0..8usize {
                // four ways standing, then four ways in the middle of a swing
                g.world.borrow_mut().player.facing = [project::Dir::Down, project::Dir::Left, project::Dir::Right, project::Dir::Up][col % 4];
                if col >= 4 {
                    g.world.borrow_mut().start_swing(1, None);
                    for _ in 0..6 {
                        g.update(1.0 / 60.0, Input::default());
                    }
                }
                let (px, py) = {
                    let w = g.world.borrow();
                    (w.player.fx as i32 + 8 - w.cam.0.round() as i32, w.player.fy as i32 + 4 - w.cam.1.round() as i32)
                };
                let fb = g.render();
                for y in 0..ch * k {
                    for x in 0..cw * k {
                        let (sx, sy) = (px - cw as i32 / 2 + (x / k) as i32, py - ch as i32 / 2 + (y / k) as i32);
                        if sx >= 0 && sy >= 0 && (sx as usize) < fb.w && (sy as usize) < fb.h {
                            sheet.px[(row * ch * k + y) * sheet.w + col * cw * k + x] = fb.px[sy as usize * fb.w + sx as usize];
                        }
                    }
                }
                for _ in 0..30 {
                    g.update(1.0 / 60.0, Input::default());
                }
            }
        }
        // the item menu
        let mut g = geared(OUTFITS[1]);
        g.world.borrow_mut().give("Wizard Hat", 1);
        g.update(1.0 / 60.0, Input { b: true, ..Default::default() });
        for f in 0..40 {
            g.update(1.0 / 60.0, Input { up: f % 10 == 5 && f < 20, ..Default::default() });
        }
        let fb = g.render();
        let mut menu = project::Img::new(fb.w, fb.h);
        menu.px.copy_from_slice(&fb.px);
        let dir = std::path::Path::new(folder);
        let a = editor::sprite_editor::save_png(&dir.join("gear.png"), &sheet, 1);
        let b = editor::sprite_editor::save_png(&dir.join("menu.png"), &menu, 4);
        println!("{a:?} {b:?}");
        (a.is_err() || b.is_err()) as i32
    }

    /// Gear: putting on, taking off, what it does, and the menus.
    fn gear_tests() -> usize {
        let mut bad = 0;
        let mut check = |ok: bool, what: &str| {
            if !ok {
                bad += 1;
                println!("[gear] WRONG: {what}");
            }
        };
        let names = items::wearable_in_pack();
        check(names.len() >= 34, "the pack has gear");
        let mut p = sample::empty_project("Gear");
        for (n, slot) in &names {
            check(items::add_from_pack(&mut p, n).is_some(), &format!("{n} can be worn"));
            let g = gear::find(&p, n).unwrap().clone();
            check(g.kind == *slot && p.sprite_index(&g.name).is_some(), &format!("{n} has an item picture"));
            let look = p.sprite_index(&g.look).map(|i| &p.sprites[i]);
            check(look.is_some_and(|s| s.frames.len() == 8 && s.kind == project::SpriteKind::Character), &format!("{n} has 8 pictures"));
            let hero = p.sprites[p.sprite_index("Hero").unwrap()].frames.clone();
            let shown = (0..8).filter(|&f| {
                let d = gear::dress(&p, &[n.clone()], &hero[f], f, false);
                let plain = gear::dress(&p, &[], &hero[f], f, false);
                d.w != plain.w || d.px != plain.px
            }).count();
            check(shown >= 7, &format!("{n} shows from every side ({shown} of 8)"));
        }
        let mut g = geared(&[]);
        {
            let mut w = g.world.borrow_mut();
            let before = w.inventory.len();
            w.give("Iron Helmet", 1);
            check(w.wearing("iron helmet") && w.armor() == 12, "new gear goes on right away");
            w.give("Crown", 1);
            check(w.wearing("Iron Helmet") && !w.wearing("Crown"), "but not when that place is taken");
            check(w.wear("Crown") && !w.wearing("Iron Helmet") && w.armor() == 8, "one helmet at a time");
            check(!w.wear("Fox Hood"), "you can't wear what you don't have");
            w.give("War Hammer", 1);
            w.wear("War Hammer");
            check(w.weapon_power() == 2, "a weapon makes hits stronger");
            let save = w.save_data();
            check(save.worn.len() == 2 && serde_json::to_string(&save).is_ok(), "the save remembers what is on");
            w.take("Crown", 1);
            check(!w.wearing("Crown") && w.armor() == 0, "gone is gone");
            check(w.inventory.len() == before + 2, "the bag has the rest");
        }
        // the pause screen: up from the first button to the list, Z puts the helmet on
        let press = |g: &mut Game, i: Input| {
            g.update(1.0 / 60.0, i);
            g.update(1.0 / 60.0, Input::default());
        };
        for screen in [true, false] {
            if !screen {
                let mut p = (*g.world.borrow().proj).clone();
                p.settings.pause_screen = String::new();
                let mi = p.map_index("Saltmere").unwrap();
                g = Game::new(Rc::new(p), None, Some((mi, 24, 30)));
                for i in ["Iron Helmet", "War Hammer"] {
                    g.world.borrow_mut().give(i, 1);
                }
                g.world.borrow_mut().take_off("Iron Helmet");
            }
            for _ in 0..60 {
                press(&mut g, Input::default());
            }
            press(&mut g, Input { b: true, ..Default::default() });
            for _ in 0..8 {
                press(&mut g, Input { up: true, ..Default::default() });
                press(&mut g, Input { a: true, ..Default::default() });
                let w = g.world.borrow();
                if w.wearing("Iron Helmet") || (w.screens.is_empty() && w.menu.is_none()) {
                    break;
                }
            }
            check(g.world.borrow().wearing("Iron Helmet"), &format!("the {} puts gear on", if screen { "pause screen" } else { "built-in menu" }));
        }
        if bad == 0 {
            println!("[gear] {} pieces: on, off, menus, armor and saving OK", names.len());
        }
        bad
    }

    /// One whole map, drawn by the game itself.
    fn snap(mut proj: Project, mi: usize, out: &str) -> i32 {
        proj.settings.screen_w = proj.maps[mi].w;
        proj.settings.screen_h = proj.maps[mi].h;
        proj.settings.title_screen = false;
        proj.settings.intro_scene = String::new();
        proj.settings.hud_screen = String::new();
        proj.game_script = String::new();
        let (x, y) = free_spot(&proj, &proj.maps[mi]);
        let mut g = Game::new(Rc::new(proj), None, Some((mi, x, y)));
        for _ in 0..90 {
            g.update(1.0 / 60.0, Input::default());
        }
        g.world.borrow_mut().player.visible = false;
        let fb = g.render();
        let mut img = project::Img::new(fb.w, fb.h);
        img.px.copy_from_slice(&fb.px);
        match editor::sprite_editor::save_png(std::path::Path::new(out), &img, 1) {
            Ok(_) => {
                println!("wrote {out}");
                0
            }
            Err(e) => {
                println!("{e}");
                1
            }
        }
    }

    pub fn shot(out: &str, which: &str, map: Option<&str>, frames: usize) -> i32 {
        let proj = load(which);
        let mi = map.and_then(|n| proj.map_index(n)).unwrap_or_else(|| proj.map_index(&proj.settings.start_map).unwrap_or(0));
        let (x, y) = free_spot(&proj, &proj.maps[mi]);
        let mut g = Game::new(Rc::new(proj), None, Some((mi, x, y)));
        for _ in 0..frames {
            g.update(1.0 / 60.0, Input::default());
        }
        let fb = g.render();
        let mut img = project::Img::new(fb.w, fb.h);
        img.px.copy_from_slice(&fb.px);
        for e in &g.world.borrow().errors {
            println!("error: {e}");
        }
        match editor::sprite_editor::save_png(std::path::Path::new(out), &img, 3) {
            Ok(_) => {
                println!("wrote {out}");
                0
            }
            Err(e) => {
                println!("{e}");
                1
            }
        }
    }

    /// Pictures of moments. Each line of the list:
    /// name | map (empty: from the title screen) | x | y | facing | code to run | frames with Z pressed often | calm frames | keys | frames after the keys
    pub fn play_shot(dir: &str, which: &str, list: &str) -> i32 {
        let proj = load(which);
        let mut quiet = proj.clone();
        quiet.settings.intro_scene.clear();
        quiet.game_script.clear();
        let (proj, quiet) = (Rc::new(proj), Rc::new(quiet));
        for line in std::fs::read_to_string(list).unwrap_or_default().lines().filter(|l| l.contains('|')) {
            let f: Vec<&str> = line.split('|').map(|s| s.trim()).collect();
            let num = |k: usize| f.get(k).and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
            let map = quiet.map_index(f[1]);
            let mut g = match map {
                Some(m) => Game::new(quiet.clone(), None, Some((m, num(2), num(3)))),
                None => Game::new(proj.clone(), None, None),
            };
            if let Some(d) = f.get(4).and_then(|d| project::Dir::parse(d)) {
                g.world.borrow_mut().player.facing = d;
            }
            let a = Input { a: true, ..Default::default() };
            g.update(1.0 / 60.0, Input::default());
            if let Some(code) = f.get(5).filter(|c| !c.is_empty()) {
                g.host.run_code(code, "picture");
            }
            for k in 0..num(6) {
                g.update(1.0 / 60.0, if k % 12 == 0 { a } else { Input::default() });
            }
            for _ in 0..num(7) {
                g.update(1.0 / 60.0, Input::default());
            }
            let keys = f.get(8).copied().unwrap_or("");
            let has = |c: &str| keys.contains(c);
            let held = Input { up: has("U"), down: has("D"), left: has("L"), right: has("R"), ..Default::default() };
            if !keys.is_empty() {
                g.update(1.0 / 60.0, Input { a: has("z"), b: has("x"), c: has("c"), v: has("v"), start: has("e"), ..held.clone() });
            }
            for _ in 0..num(9) {
                g.update(1.0 / 60.0, held.clone());
            }
            let fb = g.render();
            let mut img = project::Img::new(fb.w, fb.h);
            img.px.copy_from_slice(&fb.px);
            for e in &g.world.borrow().errors {
                println!("{}: {e}", f[0]);
            }
            let _ = editor::sprite_editor::save_png(&std::path::Path::new(dir).join(format!("{}.png", f[0])), &img, 3);
        }
        0
    }

    fn check_scripts(proj: &Project, label: &str) -> usize {
        let mut fails = 0;
        let mut check = |code: &str, name: &str| {
            if let Err(e) = script::check_syntax(code, name) {
                println!("[{label}] SYNTAX {name}: {e}");
                fails += 1;
            }
            if let (Err(e), false) = (js::compile(code, js::Mode::Script), code.trim().is_empty()) {
                println!("[{label}] {name} is still in the old language ({})", e.msg);
                fails += 1;
            }
        };
        check(&proj.game_script, "game script");
        check(&proj.player_script, "player script");
        check(actions::PLAYER, "ready-made player script");
        for m in &proj.maps {
            check(&m.script, &format!("map {}", m.name));
            for o in &m.objects {
                if o.behavior == "custom" {
                    check(&o.script, &o.name);
                } else {
                    let code = behaviors::to_custom_code(&o.behavior, &o.params);
                    check(&code, &format!("{} (as code)", o.name));
                    if actions::is_action(&o.behavior) {
                        check(&o.script, &format!("{} (its own code)", o.name));
                    }
                    let b = behaviors::get(&o.behavior);
                    if !b.code.is_empty() {
                        check(b.code, &format!("behavior {}", b.id));
                    }
                }
            }
        }
        // Scenes, dialogs and screen buttons are turned into code when the game starts.
        for d in &proj.dialogs {
            check(&d.code(), &format!("dialog {}", d.name));
        }
        for sc in &proj.scenes {
            check(&sc.code(), &format!("scene {}", sc.name));
        }
        for sc in &proj.screens {
            for e in &sc.elems {
                check(&story::button_code(&e.acts), &format!("screen {} {}", sc.name, e.label()));
            }
        }
        // Every behavior turned into code must compile with its defaults.
        for b in behaviors::BEHAVIORS {
            let code = behaviors::to_custom_code(b.id, &behaviors::default_params(b.id));
            check(&code, &format!("behavior {} default code", b.id));
        }
        fails
    }

    /// Walk around randomly, pressing buttons, on every map; report script errors.
    pub fn film(args: &[String]) -> i32 {
        crate::film::film(sample_winter::winter(), &args[0], &args[1], &args[2..])
    }

    /// Snowlight Eve from the start to the end, with the keys.
    pub fn play_through(out: Option<String>) -> i32 {
        crate::playtest::winter(maybe_blocks(sample_winter::winter()), out) as i32
    }

    /// The website, the Android app and the iPhone project.
    fn export_tests() -> usize {
        let mut bad = 0;
        let mut check = |ok: bool, what: &str| {
            if !ok {
                println!("[export] FAILED: {what}");
                bad += 1;
            }
        };
        if let Err(e) = pq_core::sign::check() {
            check(false, &e);
        }
        let mut p = sample_winter::winter();
        p.settings.title = "Tom & \"Jerry\" </script> {{GAME}}".into();
        let keys: Vec<String> = p.touch_keys().iter().map(|t| t.key.clone()).collect();
        check(keys == ["stick", "a", "b", "v"], &format!("the phone buttons this game needs ({keys:?})"));
        p.settings.touch = p.touch_all();
        p.settings.touch[1].label = "Hit".into();
        check(p.touch_keys()[1].label == "Hit" && p.touch_keys().len() == 4, "own phone buttons");
        match web_export::page(&p, web_export::For::File) {
            Ok(page) => {
                check(["{{TITLE", "{{ICON", "{{HEAD", "{{GLUE", "{{ENGINE", "{{NAME", "{{TOUCH"].iter().all(|n| !page.contains(n)), "the page is filled in");
                check(!page.contains("\"Jerry\" </script>") && page.contains("&lt;/script&gt;"), "the title can't break the page");
                check(page.contains("label:\"Hit\""), "the buttons are in the page");
            }
            Err(e) => check(false, &e),
        }
        let dir = std::env::temp_dir().join(format!("pixelquest-test-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let apk = dir.join("game.apk");
        let made = web_export::build_android(&p, &apk, &dir).and_then(|_| web_export::build_android(&p, &dir.join("again.apk"), &dir));
        check(made.is_ok(), &format!("an Android app: {:?}", made.err()));
        let b = std::fs::read(&apk).unwrap_or_default();
        check(b.starts_with(b"PK\x03\x04") && b.windows(16).any(|w| w == b"APK Sig Block 42"), "the app is a signed zip");
        check(std::fs::read(dir.join("android-key.bin")).is_ok_and(|k| k.len() == 32), "the key is kept");
        let ios = web_export::build_ios(&p, &dir.join("ios.zip"));
        check(ios.is_ok_and(|b| b.bytes > 100_000), "an iPhone project");
        check(web_export::build_site(&p, &dir.join("site.html")).is_ok() && dir.join("site website.zip").is_file(), "a website and its zip");
        let _ = std::fs::remove_dir_all(&dir);
        if bad == 0 {
            println!("[export] website, Android app and iPhone project OK");
        }
        bad
    }

    fn play_all(proj: &Project, label: &str, frames: usize) -> usize {
        let rc = Rc::new(proj.clone());
        let mut errors = 0;
        for (mi, m) in proj.maps.iter().enumerate() {
            let (x, y) = free_spot(proj, m);
            let mut g = Game::new(rc.clone(), None, Some((mi, x, y)));
            let mut rng: u64 = 0x9E3779B97F4A7C15 ^ (mi as u64 + 1);
            let mut dir = 0u64;
            for f in 0..frames {
                rng ^= rng << 13;
                rng ^= rng >> 7;
                rng ^= rng << 17;
                if f % 24 == 0 {
                    dir = rng % 5;
                }
                let input = Input {
                    up: dir == 0,
                    down: dir == 1,
                    left: dir == 2,
                    right: dir == 3,
                    a: f % 9 < 2,
                    b: false,
                    start: false,
                    ..Default::default()
                };
                g.update(1.0 / 60.0, input);
                if f % 15 == 0 {
                    g.render();
                }
            }
            let w = g.world.borrow();
            for e in &w.errors {
                println!("[{label}] RUNTIME on {} (ended on {}): {e}", m.name, w.proj.maps.get(w.map).map(|m| m.name.as_str()).unwrap_or("?"));
                errors += 1;
            }
        }
        errors
    }

    /// A texture sheet with a border, space between the textures and a flat background:
    /// `cols` solid-looking tiles per row, 3 rows.
    fn test_sheet(proj: &Project, cols: usize, border: usize, gap: usize, back: u32) -> (project::Img, Vec<project::Img>) {
        let mut tiles: Vec<project::Img> = vec![];
        for t in &proj.tiles {
            if !t.img().has_transparency() && !tiles.contains(t.img()) {
                tiles.push(t.img().clone());
            }
        }
        tiles.truncate(cols * 3 - 1); // the last square stays empty
        let pitch = 16 + gap;
        let mut sheet = project::Img::filled(border * 2 + cols * pitch - gap, border * 2 + 3 * pitch - gap, back);
        for (i, t) in tiles.iter().enumerate() {
            media::blit_over(&mut sheet, t, (border + (i % cols) * pitch) as i32, (border + (i / cols) * pitch) as i32);
        }
        (sheet, tiles)
    }

    /// The texture pack: whole pieces on a map, overlapping, and taken away again.
    fn pack_tests() -> usize {
        let mut bad = 0;
        let mut check = |ok: bool, what: &str| {
            if !ok {
                bad += 1;
                println!("[pack] WRONG: {what}");
            }
        };
        let pack = pack::get();
        check(pack.pieces.len() >= 14, "the texture pack is there");
        for (i, p) in pack.pieces.iter().enumerate() {
            let img = pack.picture(i, 0);
            check(img.w as i32 == p.w * 16 && img.h as i32 == p.h * 16 && !media::is_blank(&img), &format!("{} has a picture", p.name));
            check(pack.find(&p.name) == Some(i), &format!("only one piece is called {}", p.name));
            check(!p.is_walker() || p.at.len() == 8, &format!("{} has two steps in four directions", p.name));
            check((p.kind == "monster") == p.fight.is_some(), &format!("{} knows how to fight", p.name));
        }
        let mut p = sample::empty_project("Test");
        p.maps = vec![project::Map::new("Test", 20, 18, 0)];
        let before = p.maps[0].clone();
        let (house, oak) = (pack.find("Cottage").unwrap(), pack.find("Oak").unwrap());
        let solid = |p: &project::Project, x: i32, y: i32| p.cell_solid(&p.maps[0], x, y);
        pack::place(&mut p, 0, house, 4, 4);
        check(solid(&p, 5, 8) && solid(&p, 5, 6) && !solid(&p, 5, 4), "walls and roof of a house are solid, behind the ridge you can walk");
        let (dx, dy) = pack.pieces[house].door.unwrap();
        check(!solid(&p, 4 + dx, 4 + dy), "you can walk into the door");
        let alone = p.maps[0].clone();
        // an oak in front of the house, and one behind it
        pack::place(&mut p, 0, oak, 8, 7);
        pack::place(&mut p, 0, oak, 2, 2);
        let name = |p: &project::Project, l: &[i32], x: i32, y: i32| usize::try_from(l[p.maps[0].idx(x, y)]).map(|i| p.tiles[i].name.clone()).unwrap_or_default();
        check(name(&p, &p.maps[0].above, 8, 8).starts_with("Oak") && name(&p, &p.maps[0].decor, 8, 8).starts_with("Cottage"), "the tree in front covers the wall");
        check(name(&p, &p.maps[0].decor, 4, 5) == "Oak 3,4 + Cottage 1,2" || name(&p, &p.maps[0].decor, 4, 5).ends_with("Cottage 1,2"), "the tree behind is under the roof");
        check(solid(&p, 9, 10) && !solid(&p, 10, 8), "only the trunk of a tree stops you");
        check(pack::piece_at(&p, 0, 9, 9) == Some((oak, 8, 7)), "the piece under the mouse");
        pack::remove(&mut p, 0, (oak, 8, 7));
        pack::remove(&mut p, 0, (oak, 2, 2));
        check(p.maps[0].decor == alone.decor && p.maps[0].above == alone.above, "taking the trees away leaves the house as it was");
        pack::remove(&mut p, 0, (house, 4, 4));
        check(p.maps[0].decor == before.decor && p.maps[0].above == before.above, "and the house can go as a whole");
        let tiles = p.tiles.len();
        check(pack::tidy(&mut p) > 30 && p.tiles.len() < tiles, "unused squares are cleaned up");
        if bad == 0 {
            println!("[pack] {} pieces, {} groups: placing, overlapping and removing OK", pack.pieces.len(), pack.pieces.iter().map(|p| &p.group).collect::<std::collections::HashSet<_>>().len());
        }
        bad
    }

    /// Cutting a texture sheet into pieces, and what the pieces become.
    fn sheet_tests() -> usize {
        use crate::editor::sheet_slicer::SheetSlicer;
        let mut bad = 0;
        let mut check = |ok: bool, what: &str| {
            if !ok {
                println!("[sheet] FAILED: {what}");
                bad += 1;
            }
        };
        let path = std::path::Path::new("My Sheet.png");
        let sample = sample::mossbrook();
        let blank = || {
            let mut p = sample::empty_project("Sheet");
            p.tiles.truncate(1);
            p.tiles[0].frames = vec![project::Img::filled(16, 16, 0x010203ff)];
            p
        };
        let added = |p: &Project| p.tiles.iter().skip(1).map(|t| t.img().clone()).collect::<Vec<_>>();
        // "Cut all like this one": one box shows the size and the border.
        let (sheet, tiles) = test_sheet(&sample, 6, 3, 2, 0xff00ffff);
        let mut s = SheetSlicer::new(sheet.clone(), path);
        check(s.key_on && s.key == 0xff00ffff, "the flat background color is see-through");
        s.gap = 2;
        s.snap = false;
        let b = s.box_between((3 + 18, 3 + 18), (3 + 18 + 15, 3 + 18 + 15)).unwrap();
        s.add_piece(b);
        s.cut_like(0);
        check(s.start == (3, 3) && s.pieces.len() == tiles.len(), &format!("cut like one: {} pieces for {} textures, start {:?}", s.pieces.len(), tiles.len(), s.start));
        let mut p = blank();
        s.add_tiles(&mut p);
        check(added(&p) == tiles, "every texture becomes exactly its own tile");
        check(p.tiles[1].name == "My Sheet 1" && s.pieces.iter().all(|x| x.done), "names and ✔ marks");
        check(s.chosen().is_empty(), "added pieces are not added twice");
        s.sel = (0..3).collect();
        check(s.add_tiles(&mut p) == 0, "repeated tiles are skipped");
        // Find pieces: same textures, no settings at all.
        let mut s = SheetSlicer::new(sheet, path);
        s.find_pieces();
        let mut p = blank();
        s.add_tiles(&mut p);
        check(added(&p) == tiles, &format!("find pieces: {} pieces for {} textures", s.pieces.len(), tiles.len()));
        // Saved 3 times bigger.
        let (sheet, tiles) = test_sheet(&sample, 5, 0, 0, 0);
        let mut s = SheetSlicer::new(media::scale_nearest(&sheet, 3), path);
        s.cut_all();
        let mut p = blank();
        s.add_tiles(&mut p);
        check(s.pixel == 3 && added(&p) == tiles, "a sheet saved 3 times bigger");
        // One click = one square; a drag over squares = one big piece = several tiles.
        let mut s = SheetSlicer::new(sheet.clone(), path);
        let one = s.box_between((20, 20), (20, 20)).unwrap();
        check((one.x, one.y, one.w, one.h) == (16, 16, 16, 16), "a click cuts out one square");
        let big = s.box_between((5, 5), (40, 20)).unwrap();
        check((big.x, big.y, big.w, big.h) == (0, 0, 48, 32), "a box snaps to the squares");
        s.add_piece(big);
        let mut p = blank();
        check(s.add_tiles(&mut p) == 6 && p.tiles[1].img() == &tiles[0] && p.tiles[4].img() == &tiles[5], "a big piece becomes 3×2 tiles");
        s.sel = [0].into();
        s.keep_pixels = false;
        let mut p = blank();
        check(s.add_tiles(&mut p) == 1, "or it shrinks into one tile");
        // 32×32 textures become one tile each; 8×8 ones fill the tile.
        let mut s = SheetSlicer::new(media::scale_nearest(&sheet, 2), path);
        s.pixel = 1;
        let mut s32 = SheetSlicer::new(media::scale_nearest(&sheet, 2), path);
        check(s32.pixel == 2, "a doubled sheet is recognized");
        s32.cut_all();
        let mut p = blank();
        s32.add_tiles(&mut p);
        check(added(&p) == tiles, "a 32×32 sheet of doubled pixels");
        s.set_cell(32, 32);
        check(!s.keep_pixels, "bigger textures shrink to one tile by default");
        let tiny = media::shrink_by(&sheet, 2);
        let mut s = SheetSlicer::new(tiny.clone(), path);
        s.pixel = 1;
        s.set_cell(8, 8);
        s.cut_all();
        let mut p = blank();
        s.skip_repeats = false;
        s.add_tiles(&mut p);
        check(p.tiles.len() > 1 && p.tiles[1].img() == &media::scale_nearest(&tiny.crop(0, 0, 8, 8), 2), "8×8 textures are enlarged to fill a tile");
        // Things of any size, found on their own, standing on the bottom of their square.
        let mut sheet = project::Img::new(80, 60);
        for (x, y, w, h) in [(4, 3, 10, 12), (30, 5, 7, 7), (60, 2, 14, 20), (5, 40, 16, 16), (40, 38, 5, 9)] {
            for dy in 0..h {
                for dx in 0..w {
                    sheet.set(x + dx, y + dy, 0x2040a0ff + ((x as u32) << 8));
                }
            }
        }
        let mut s = SheetSlicer::new(sheet, path);
        s.pixel = 1;
        s.find_pieces();
        let at: Vec<_> = s.pieces.iter().map(|p| (p.x, p.y, p.w, p.h)).collect();
        check(at == [(4, 3, 10, 12), (30, 5, 7, 7), (60, 2, 14, 20), (5, 40, 16, 16), (40, 38, 5, 9)], &format!("pieces of any size, in reading order: {at:?}"));
        let mut p = blank();
        let before = p.sprites.len();
        s.pieces[1].name = "Coin".into();
        s.add_things(&mut p);
        let coin = p.sprites.iter().find(|x| x.name.starts_with("Coin")).map(|x| x.frames[0].clone()).unwrap_or_default();
        check(p.sprites.len() == before + 5 && coin.get(4, 15) != 0 && coin.get(4, 8) == 0 && coin.get(3, 15) == 0, "things keep their size and stand on the ground");
        s.sel = [0, 1, 2].into();
        s.add_animation(&mut p);
        check(p.sprites.last().map(|x| x.frames.len() == 3 && x.fps > 0.0) == Some(true), "three pieces become one animation");
        // A walking sheet next to other things.
        let hero = &sample.sprites[sample.sprite_index("Kid").unwrap()];
        let mut sheet = project::Img::new(100, 80);
        for (d, row) in [0usize, 3, 1, 2].into_iter().enumerate() {
            for k in 0..2 {
                media::blit_over(&mut sheet, &hero.frames[d * 2 + k], 40 + k as i32 * 16, 8 + row as i32 * 16);
            }
        }
        let mut s = SheetSlicer::new(sheet, path);
        s.pixel = 1;
        s.snap = false;
        let b = s.box_between((40, 8), (71, 71)).unwrap();
        s.add_piece(b);
        s.add_character(&mut p);
        check(p.sprites.last().map(|x| x.kind == project::SpriteKind::Character && x.frames == hero.frames) == Some(true), "a walking sheet becomes a character");
        // Odd inputs must not crash.
        for (w, h) in [(1, 1), (3, 200), (257, 17)] {
            let mut s = SheetSlicer::new(project::Img::filled(w, h, 0x112233ff), path);
            s.cut_all();
            s.find_pieces();
            s.cut_like(0);
            s.add_tiles(&mut p);
            s.add_character(&mut p);
        }
        if bad == 0 {
            println!("[sheet] texture sheets: squares, boxes, finding pieces, animations and characters OK");
        }
        bad
    }

    /// Import / export round trips: pictures, MIDI, audio, other projects, game .exe.
    fn media_tests() -> usize {
        use crate::editor::import_export::{merge_project, MergeSel};
        use crate::media;
        let mut bad = 0;
        let tmp = std::env::temp_dir().join(format!("pixelquest_selftest_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&tmp);
        let sample = sample::mossbrook();

        // Tiles sheet -> PNG -> back: every distinct tile comes back exactly once.
        let sheet = tmp.join("tiles.png");
        let _ = editor::sprite_editor::save_png(&sheet, &media::tiles_sheet(&sample), 3);
        match media::load_picture(&sheet) {
            Ok(img) => {
                let k = media::detect_scale(&img);
                let img = media::shrink_by(&img, k);
                let (_, _, sq) = media::cut_squares(&img);
                let mut uniq: Vec<Vec<u32>> = sample.tiles.iter().map(|t| t.img().px.clone()).filter(|p| p.iter().any(|&c| c & 0xff != 0)).collect();
                uniq.sort();
                uniq.dedup();
                let mut got: Vec<Vec<u32>> = sq.iter().filter(|s| !media::is_blank(s)).map(|s| s.px.clone()).collect();
                got.sort();
                got.dedup();
                // what can't be seen has no color
                for px in uniq.iter_mut().chain(got.iter_mut()).flatten().filter(|c| **c & 0xff == 0) {
                    *px = 0;
                }
                uniq.sort();
                got.sort();
                if k != 3 || got != uniq {
                    for a in got.iter().filter(|a| !uniq.contains(a)).take(3) {
                        // the tile that is most like it
                        if let Some(b) = uniq.iter().min_by_key(|b| a.iter().zip(b.iter()).filter(|(a, b)| a != b).count()) {
                            let d: Vec<String> = a.iter().zip(b).filter(|(a, b)| a != b).take(4).map(|(a, b)| format!("{a:08x} was {b:08x}")).collect();
                            println!("[media] changed: {}", d.join(", "));
                        }
                    }
                    println!("[media] tiles sheet round trip: scale {k}, {} squares vs {} tiles", got.len(), uniq.len());
                    bad += 1;
                }
            }
            Err(e) => {
                println!("[media] PNG load failed: {e}");
                bad += 1;
            }
        }
        // A sheet with a 1 px border and 2 px gaps: the grid settings pull the tiles back out.
        {
            let sheet = art::preview_sheet(&sample.tiles, &[], 1);
            let packed = media::regrid(&sheet, 1, 1, 2);
            let (_, _, sq) = media::cut_squares(&packed);
            let mut checked = 0;
            for (i, t) in sample.tiles.iter().enumerate() {
                if !media::has_transparency(t.img()) {
                    checked += 1;
                    if sq.get(i) != Some(t.img()) {
                        println!("[media] grid start/gap: tile {i} ({}) came out wrong", t.name);
                        bad += 1;
                        break;
                    }
                }
            }
            if checked < 10 {
                println!("[media] grid start/gap: only {checked} tiles checked");
                bad += 1;
            }
        }
        // Map picture at 2x -> rebuild: same size, same look.
        let town = sample.map_index("Town").unwrap_or(0);
        let pic = media::render_map(&sample, town);
        let big = media::scale_nearest(&pic, 2);
        if media::detect_scale(&big) != 2 || media::shrink_by(&big, 2) != pic {
            println!("[media] map picture scale detection failed");
            bad += 1;
        }
        // BMP decode (24-bit, bottom-up) of a known picture.
        {
            let (w, h) = (5usize, 3usize);
            let row = (w * 3).div_ceil(4) * 4;
            let mut b = vec![0u8; 54 + row * h];
            b[0] = b'B';
            b[1] = b'M';
            b[10..14].copy_from_slice(&54u32.to_le_bytes());
            b[14..18].copy_from_slice(&40u32.to_le_bytes());
            b[18..22].copy_from_slice(&(w as u32).to_le_bytes());
            b[22..26].copy_from_slice(&(h as u32).to_le_bytes());
            b[26..28].copy_from_slice(&1u16.to_le_bytes());
            b[28..30].copy_from_slice(&24u16.to_le_bytes());
            for y in 0..h {
                for x in 0..w {
                    let o = 54 + (h - 1 - y) * row + x * 3;
                    b[o..o + 3].copy_from_slice(&[(x * 40) as u8, (y * 80) as u8, 200]);
                }
            }
            match media::decode_picture(&b) {
                Ok(img) if img.w == w && img.h == h && img.get(4, 2) == project::rgba(200, 160, 160, 255) => {}
                Ok(img) => {
                    println!("[media] BMP decoded wrong: {}x{} {:08x}", img.w, img.h, img.get(4, 2));
                    bad += 1;
                }
                Err(e) => {
                    println!("[media] BMP failed: {e}");
                    bad += 1;
                }
            }
        }
        // MIDI: every sample song survives a save + load with the same notes.
        for s in &sample.songs {
            let bytes = media::song_to_midi(s);
            match media::midi_to_song(&bytes, &s.name) {
                Ok((back, _)) => {
                    let count = |song: &project::Song| -> Vec<usize> {
                        let mut v: Vec<usize> = song.tracks.iter().map(|t| t.notes.len()).collect();
                        v.sort();
                        v
                    };
                    let mut a: Vec<(u32, u8)> = s.tracks.iter().flat_map(|t| t.notes.iter().map(|n| (n.step, n.pitch))).collect();
                    let mut b: Vec<(u32, u8)> = back.tracks.iter().flat_map(|t| t.notes.iter().map(|n| (n.step, n.pitch))).collect();
                    a.sort();
                    b.sort();
                    let bpm_ok = (back.bpm - s.bpm).abs() < 0.6;
                    if count(s) != count(&back) || a != b || !bpm_ok || back.length != s.length {
                        println!("[media] MIDI round trip changed \"{}\" ({:?} vs {:?}, bpm {} vs {})", s.name, count(s), count(&back), s.bpm, back.bpm);
                        bad += 1;
                    }
                }
                Err(e) => {
                    println!("[media] MIDI load failed: {e}");
                    bad += 1;
                }
            }
        }
        // Audio: a 1.5 s, 44.1 kHz stereo-ish WAV decodes to ~1.5 s at 22 kHz.
        {
            let rate = 44100;
            let samples: Vec<i16> = (0..rate * 3 / 2).map(|i| ((i as f32 * 440.0 * 6.2832 / rate as f32).sin() * 12000.0) as i16).collect();
            let wav = tmp.join("tone.wav");
            let _ = media::write_wav(&wav, rate, &samples);
            match media::decode_audio(&wav) {
                Ok((clip, _)) => {
                    let peak = clip.samples.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
                    if (clip.seconds() - 1.5).abs() > 0.02 || clip.rate != media::CLIP_RATE || !(9000..=13000).contains(&peak) {
                        println!("[media] WAV decoded wrong: {:.3} s, {} Hz, peak {peak}", clip.seconds(), clip.rate);
                        bad += 1;
                    }
                    // Save + load keeps the samples.
                    let mut p = sample::empty_project("Audio");
                    p.songs.push(media::song_from_clip("Tone", clip.clone()));
                    match project::Project::from_json(&p.to_json()) {
                        Ok(back) => {
                            let c2 = back.songs.last().and_then(|s| s.audio.clone());
                            if c2.map(|c| c.samples.as_slice() == clip.samples.as_slice()) != Some(true) {
                                println!("[media] recorded audio didn't survive save/load");
                                bad += 1;
                            }
                        }
                        Err(e) => {
                            println!("[media] audio project load failed: {e}");
                            bad += 1;
                        }
                    }
                }
                Err(e) => {
                    println!("[media] WAV decode failed: {e}");
                    bad += 1;
                }
            }
        }
        // Import everything from the sample into the starter: maps keep valid tiles & sprites.
        {
            let mut dst = sample::starter_project("Starter");
            let before = dst.maps.len();
            let msg = merge_project(&mut dst, &sample, &MergeSel::all(&sample));
            let mut ok = dst.maps.len() == before + sample.maps.len();
            for m in &dst.maps {
                for layer in [&m.ground, &m.decor, &m.above] {
                    ok &= layer.iter().all(|&v| v < dst.tiles.len() as i32);
                }
                for o in &m.objects {
                    ok &= o.sprite.is_empty() || dst.sprite_index(&o.sprite).is_some();
                }
                ok &= m.music.is_empty() || dst.song_index(&m.music).is_some();
            }
            // The imported town must look exactly like the original.
            let ti = dst.maps.iter().rposition(|m| m.name.starts_with("Town")).unwrap_or(0);
            ok &= media::render_map(&dst, ti) == media::render_map(&sample, town);
            if !ok {
                println!("[media] project import broke something ({msg})");
                bad += 1;
            }
            bad += play_all(&dst, "merged", 600);
        }
        // Game .exe: the packed game reads back.
        {
            let exe = tmp.join("Test Game.exe");
            match exe_build::build_game_exe(&sample, &exe) {
                Ok(b) => {
                    let back = exe_build::read_payload(&exe).and_then(|t| project::Project::from_json(&t).ok());
                    if back.map(|p| p.to_json() == sample.to_json()) != Some(true) {
                        println!("[exe] packed game didn't read back");
                        bad += 1;
                    }
                    if !b.icon {
                        println!("[exe] icon was not added");
                        bad += 1;
                    }
                    println!("[exe] built {:.1} MB", b.bytes as f64 / 1_048_576.0);
                }
                Err(e) => {
                    println!("[exe] build failed: {e}");
                    bad += 1;
                }
            }
        }
        // The Mac app: the right files in the right places, and the game reads back.
        {
            let app = tmp.join("Tom & Jo.app");
            let mut p = sample.clone();
            p.settings.title = "Tom & Jo".into();
            let exe = std::env::current_exe().unwrap_or_default();
            let made = (0..2).map(|_| exe_build::make_app(&exe, &app, &p.settings.title, exe_build::icon_image(&p).as_ref(), Some(&p))).last().unwrap();
            let said = made.as_ref().err().cloned().unwrap_or_default();
            let plist = std::fs::read_to_string(app.join("Contents/Info.plist")).unwrap_or_default();
            let icon = std::fs::read(app.join("Contents/Resources/icon.icns")).unwrap_or_default();
            let game = exe_build::app_resource(&app.join("Contents/MacOS"), "game.rpgdata").and_then(|f| Project::load(&f).ok());
            let icon_ok = icon.starts_with(b"icns") && icon.len() == u32::from_be_bytes(icon[4..8].try_into().unwrap_or_default()) as usize && media::decode_picture(&icon[16..]).map(|i| i.w == 128).unwrap_or(false);
            if made.map(|b| b.icon) != Ok(true) || !plist.contains("<string>Tom &amp; Jo</string>") || !icon_ok || game.map(|g| g.to_json() == p.to_json()) != Some(true) {
                println!("[exe] the Mac app is not right: {said}");
                bad += 1;
            }
            // Never replace a folder that isn't one of our apps.
            let other = tmp.join("Photos.app");
            let _ = std::fs::create_dir_all(other.join("Contents"));
            if exe_build::make_app(&exe, &other, "x", None, None).is_ok() {
                println!("[exe] replaced a folder that isn't a game");
                bad += 1;
            }
        }
        let _ = std::fs::remove_dir_all(&tmp);
        if bad == 0 {
            println!("[media] pictures, MIDI, audio, project import and .exe build OK");
        }
        bad
    }

    fn press(g: &mut Game, input: Input) {
        g.update(1.0 / 60.0, input);
        g.update(1.0 / 60.0, Input::default());
    }

    fn run(g: &mut Game, frames: usize, a_every: usize) {
        for f in 0..frames {
            let a = a_every > 0 && f % a_every < 1;
            g.update(1.0 / 60.0, Input { a, ..Default::default() });
        }
    }

    fn errors(g: &Game, label: &str) -> usize {
        let w = g.world.borrow();
        for e in &w.errors {
            println!("[{label}] RUNTIME: {e}");
        }
        w.errors.len()
    }

    /// A small map with raised ground, a ledge, stairs and a hole.
    ///   y 0..=3: level 1 (ledge at (3, 3)),  y 4: cliff face (stairs at (8, 4)),  y 5..: level 0, hole at (5, 8).
    fn height_project(free: bool) -> Project {
        let mut p = sample::empty_project("Heights");
        p.settings.movement = if free { project::MoveStyle::Free } else { project::MoveStyle::Grid };
        p.settings.title_screen = false;
        p.settings.show_hearts = true;
        let grass = p.tile_index("Grass").map(|v| v as i32).unwrap_or(0);
        let mut m = project::Map::new("Hills", 12, 12, grass);
        m.camera = project::CameraMode::Follow;
        for y in 0..=3 {
            for x in 0..12 {
                m.set_level(x, y, 1);
            }
        }
        m.set_mark(3, 3, height::MARK_LEDGE);
        m.set_mark(8, 4, height::MARK_STAIRS);
        m.set_mark(5, 8, height::MARK_HOLE);
        let mut below = project::Map::new("Cave", 12, 12, grass);
        below.camera = project::CameraMode::Follow;
        p.maps = vec![m, below];
        p.settings.start_map = "Hills".into();
        p
    }

    fn hold(g: &mut Game, input: Input, frames: usize) {
        for _ in 0..frames {
            g.update(1.0 / 60.0, input);
        }
        for _ in 0..40 {
            g.update(1.0 / 60.0, Input::default());
        }
    }

    /// Heights: cliffs block, ledges hop down, stairs go up, holes make you fall, jumping clears a hole.
    fn height_tests() -> usize {
        let mut bad = 0;
        let mut check = |ok: bool, what: &str| {
            if !ok {
                println!("[height] FAILED: {what}");
                bad += 1;
            }
        };
        {
            let m = &height_project(false).maps[0];
            check(m.face(5, 4) == Some((1, 1)), "the row below raised ground is a cliff face");
            check(m.face(8, 4).is_none(), "stairs are not a cliff");
            check(height::step(m, (3, 3), project::Dir::Down, true) == height::HStep::Hop(3, 5), "a ledge hops over the cliff");
            check(height::step(m, (4, 3), project::Dir::Down, true) == height::HStep::Blocked, "no hopping without a ledge");
            check(height::step(m, (8, 5), project::Dir::Up, false) == height::HStep::Walk, "stairs can be climbed");
        }
        let tile = |g: &Game| g.world.borrow().player_tile();
        let input = |d: project::Dir| match d {
            project::Dir::Up => Input { up: true, ..Default::default() },
            project::Dir::Down => Input { down: true, ..Default::default() },
            project::Dir::Left => Input { left: true, ..Default::default() },
            project::Dir::Right => Input { right: true, ..Default::default() },
        };
        for free in [false, true] {
            let mode = if free { "smooth" } else { "grid" };
            let proj = Rc::new(height_project(free));
            // A cliff blocks.
            let mut g = Game::new(proj.clone(), None, Some((0, 5, 3)));
            hold(&mut g, input(project::Dir::Down), 50);
            check(tile(&g) == (5, 3), &format!("{mode}: walking off a cliff should be blocked (at {:?})", tile(&g)));
            // A ledge: hop down over the cliff, land two tiles lower.
            let mut g = Game::new(proj.clone(), None, Some((0, 3, 3)));
            hold(&mut g, input(project::Dir::Down), 40);
            check(tile(&g).1 >= 5 && g.world.borrow().plevel == 0, &format!("{mode}: hopping down the ledge (at {:?})", tile(&g)));
            // Can't climb back up.
            let mut g = Game::new(proj.clone(), None, Some((0, 5, 5)));
            hold(&mut g, input(project::Dir::Up), 50);
            check(tile(&g).1 == 5, &format!("{mode}: climbing a cliff should be blocked (at {:?})", tile(&g)));
            // Stairs go up.
            let mut g = Game::new(proj.clone(), None, Some((0, 8, 6)));
            hold(&mut g, input(project::Dir::Up), 90);
            check(tile(&g).1 <= 3 && g.world.borrow().plevel == 1, &format!("{mode}: going up the stairs (at {:?}, level {})", tile(&g), g.world.borrow().plevel));
            // A hole: fall, come back next to it, lose half a heart.
            let mut g = Game::new(proj.clone(), None, Some((0, 5, 6)));
            let hp = g.world.borrow().hp;
            hold(&mut g, input(project::Dir::Down), 40);
            for _ in 0..90 {
                g.update(1.0 / 60.0, Input::default());
            }
            let (t, hp2) = (tile(&g), g.world.borrow().hp);
            check(hp2 == hp - 1 && t != (5, 8) && g.world.borrow().fall.is_none(), &format!("{mode}: falling into the hole (at {t:?}, hp {hp} -> {hp2})"));
            let e = errors(&g, "height");
            check(e == 0, "no script errors");
        }
        // Jumping over the hole (grid): needs the setting.
        {
            let mut p = height_project(false);
            p.settings.can_jump = true;
            let proj = Rc::new(p);
            let mut g = Game::new(proj, None, Some((0, 4, 8)));
            g.world.borrow_mut().player.facing = project::Dir::Right;
            let hp = g.world.borrow().hp;
            for f in 0..60 {
                g.update(1.0 / 60.0, Input { right: f < 3, c: f < 3, ..Default::default() });
            }
            check(tile(&g) == (6, 8) && g.world.borrow().hp == hp, &format!("jumping over the hole (at {:?})", tile(&g)));
        }
        // A hole that leads to the map below.
        {
            let mut p = height_project(false);
            p.maps[0].hole_to = "Cave".into();
            let mut g = Game::new(Rc::new(p), None, Some((0, 5, 7)));
            hold(&mut g, input(project::Dir::Down), 20);
            for _ in 0..200 {
                g.update(1.0 / 60.0, Input::default());
            }
            check(g.world.borrow().map == 1, "falling down the hole to the Cave map");
        }
        // People stay on their level.
        {
            let mut p = height_project(false);
            let mut o = project::Object { name: "Goat".into(), sprite: "Villager".into(), x: 6, y: 1, solid: true, ..Default::default() };
            o.movement = project::MoveKind::Wander;
            o.move_range = 6;
            p.maps[0].add_object(o);
            // (no stairs: the only ways down would be off the cliff)
            p.maps[0].set_mark(8, 4, height::MARK_NONE);
            let mut g = Game::new(Rc::new(p), None, Some((0, 1, 8)));
            let mut left = false;
            for _ in 0..3000 {
                g.update(1.0 / 60.0, Input::default());
                let w = g.world.borrow();
                let a = &w.actors[0];
                left |= a.y > 3;
            }
            check(!left, "a wandering person must not walk off the raised ground");
        }
        if bad == 0 {
            println!("[height] cliffs, ledges, stairs, holes, jumping and wandering OK (grid and smooth)");
        }
        bad
    }

    fn fight_project(free: bool, things: &[(&str, &str, i32, i32, &[(&str, &str)])]) -> Project {
        let mut p = sample::empty_project("Fight");
        p.settings.movement = if free { project::MoveStyle::Free } else { project::MoveStyle::Grid };
        p.settings.title_screen = false;
        p.settings.show_hearts = true;
        p.settings.can_attack = true;
        p.settings.max_hp = 6;
        let grass = p.tile_index("Grass").map(|v| v as i32).unwrap_or(0);
        let mut m = project::Map::new("Field", 14, 10, grass);
        m.camera = project::CameraMode::Follow;
        for (beh, name, x, y, params) in things {
            let mut o = project::Object { name: name.to_string(), behavior: beh.to_string(), sprite: "Pot".into(), x: *x, y: *y, solid: true, ..Default::default() };
            for (k, v) in params.iter() {
                o.params.insert(k.to_string(), v.to_string());
            }
            m.add_object(o);
        }
        p.maps = vec![m];
        p.settings.start_map = "Field".into();
        p
    }

    /// Where the player can walk on a map, by the height rules. `blocks` says which
    /// objects stand in the way; with the feather the player can jump over one hole.
    fn reach(proj: &Project, map: &project::Map, start: (i32, i32), blocks: &dyn Fn(&project::Object) -> bool, feather: bool) -> std::collections::HashSet<(i32, i32)> {
        use project::Dir;
        let solid: std::collections::HashSet<(i32, i32)> = map.objects.iter().filter(|o| blocks(o)).map(|o| (o.x, o.y)).collect();
        let free = |x: i32, y: i32| map.inside(x, y) && !proj.cell_solid(map, x, y) && !map.is_hole(x, y) && map.face(x, y).is_none() && !solid.contains(&(x, y));
        let mut seen = std::collections::HashSet::new();
        let mut todo = vec![start];
        seen.insert(start);
        while let Some((x, y)) = todo.pop() {
            for (d, dx, dy) in [(Dir::Up, 0, -1), (Dir::Down, 0, 1), (Dir::Left, -1, 0), (Dir::Right, 1, 0)] {
                let mut next = vec![];
                match height::step(map, (x, y), d, true) {
                    height::HStep::Walk => next.push((x + dx, y + dy)),
                    height::HStep::Hop(hx, hy) => next.push((hx, hy)),
                    height::HStep::Blocked => {}
                }
                if feather && map.is_hole(x + dx, y + dy) && map.level(x + 2 * dx, y + 2 * dy) == map.level(x, y) {
                    next.push((x + 2 * dx, y + 2 * dy));
                }
                for n in next {
                    if free(n.0, n.1) && seen.insert(n) {
                        todo.push(n);
                    }
                }
            }
        }
        seen
    }

    /// The adventure sample: everything stands where it can be reached, the story can be
    /// played in order, and the engine pieces it relies on work.
    /// Soft edges: grass spills over dirt, nothing spills over a wall, and an old
    /// project gets soft edges when it is opened.
    fn blend_tests() -> usize {
        let mut bad = 0;
        let mut check = |ok: bool, what: &str| {
            if !ok {
                println!("[blend] FAILED: {what}");
                bad += 1;
            }
        };
        let mut proj = sample::mossbrook();
        let grass = proj.tile_index("Grass").unwrap_or(0) as i32;
        let path = proj.tile_index("Path").unwrap_or(0) as i32;
        let water = proj.tile_index("Water").unwrap_or(0) as i32;
        let mut m = Map::new("Blend test", 5, 5, grass);
        let c = m.idx(2, 2);
        m.ground[c] = path;
        let e = blend::edges(&proj, &m, 2, 2);
        check(e.len() == 1 && e[0].0 == grass as usize && e[0].1 == 0b1111, "a path square surrounded by grass gets grass edges on all 4 sides");
        check(blend::edges(&proj, &m, 1, 2).is_empty(), "grass next to a path gets no edge (the path is lower)");
        let i = m.idx(2, 1);
        m.ground[i] = water;
        let e = blend::edges(&proj, &m, 2, 1);
        check(e.len() == 2 && proj.tiles[e[0].0].blend < proj.tiles[e[1].0].blend, "edges are drawn lowest first (path, then grass, over water)");
        let ov = blend::overlay(&proj.tiles[grass as usize].frames[0], 0b0001);
        let top_covered = (0..16).all(|x| ov.get(x, 0) & 0xff == 0xff);
        let middle_clear = (0..16).all(|x| ov.get(x, 9) & 0xff == 0);
        check(top_covered && middle_clear, "an edge from the north covers the top rows and leaves the middle alone");
        let wall = proj.tiles.iter().position(|t| t.blend == 0 && t.solid).unwrap_or(0) as i32;
        m.ground[c] = wall;
        check(blend::edges(&proj, &m, 2, 2).is_empty(), "nothing spills over a tile with soft edges off");
        // An old project (version 1) gets soft edges on its built-in ground tiles.
        proj.version = 1;
        for t in &mut proj.tiles {
            t.blend = 0;
            t.vary = false;
        }
        let old = Project::from_json(&proj.to_json()).unwrap();
        let g = &old.tiles[grass as usize];
        check(old.version >= 2 && g.blend > 0 && g.vary, "an old project gets soft edges when opened");
        if bad == 0 {
            println!("[blend] soft edges between ground tiles OK");
        }
        bad
    }

    fn adventure_tests() -> usize {
        let mut bad = 0;
        let mut check = |ok: bool, what: &str| {
            if !ok {
                println!("[adventure] FAILED: {what}");
                bad += 1;
            }
        };
        let proj = sample_adv::adventure();
        check(check_scripts(&proj, "adventure") == 0, "all scripts compile");
        let n_tiles = proj.tiles.len();
        let n_pics: usize = proj.tiles.iter().map(|t| t.frames.len()).sum::<usize>() + proj.sprites.iter().map(|s| s.frames.len()).sum::<usize>();
        check(n_tiles >= 150, &format!("lots of tiles ({n_tiles})"));
        // Nothing stands inside a wall, a cliff or a hole; every door leads somewhere walkable.
        for m in &proj.maps {
            for o in &m.objects {
                let decoration = o.sprite.is_empty() || o.name == "Beacon Flame" || o.name == "Wraith";
                if !decoration && (proj.cell_solid(m, o.x, o.y) || m.face(o.x, o.y).is_some() || m.is_hole(o.x, o.y)) {
                    check(false, &format!("{} on {} stands in a wall at {},{}", o.name, m.name, o.x, o.y));
                }
                if o.behavior == "door" {
                    let to = o.params.get("map").cloned().unwrap_or_default();
                    let tx: i32 = o.params.get("x").and_then(|v| v.parse().ok()).unwrap_or(-1);
                    let ty: i32 = o.params.get("y").and_then(|v| v.parse().ok()).unwrap_or(-1);
                    match proj.map_index(&to) {
                        Some(ti) => {
                            let t = &proj.maps[ti];
                            check(t.inside(tx, ty) && !proj.cell_solid(t, tx, ty) && t.face(tx, ty).is_none(), &format!("door on {} at {},{} leads to free ground ({to} {tx},{ty})", m.name, o.x, o.y));
                        }
                        None => check(false, &format!("door on {} leads to a map that exists ({to})", m.name)),
                    }
                }
            }
        }
        // The overworld, in story order.
        let w = &proj.maps[proj.map_index("Saltmere").unwrap()];
        let blocks = |sword: bool| {
            move |o: &project::Object| -> bool {
                if o.behavior == "enemy" || o.behavior == "door" || o.hidden || !o.show_when.is_empty() || !o.solid {
                    return false;
                }
                !(sword && o.behavior == "bush")
            }
        };
        let near = |r: &std::collections::HashSet<(i32, i32)>, x: i32, y: i32| [(0, 0), (0, 1), (0, -1), (1, 0), (-1, 0)].iter().any(|(dx, dy)| r.contains(&(x + dx, y + dy)));
        let start = (24, 31);
        let r = reach(&proj, w, start, &blocks(false), false);
        check(near(&r, 56, 38), "without the sword you can reach the sword chest on Gull Beach");
        check(!r.contains(&(29, 25)), "without the sword the bushes keep you out of the fields");
        check(!r.contains(&(47, 22)), "without the sword the bush keeps you off the Misty Hills");
        check(!r.contains(&(9, 24)), "without the sword you can't reach the crypt");
        let r = reach(&proj, w, start, &blocks(true), false);
        check(r.contains(&(9, 24)), "with the sword you can reach the crypt");
        check(r.contains(&(47, 20)) && r.contains(&(30, 15)), "with the sword you can reach the hills and the Misty Pass");
        check(!r.contains(&(29, 10)) && !r.contains(&(29, 8)), "without the feather the chasm stops you");
        let r = reach(&proj, w, start, &blocks(true), true);
        check(r.contains(&(29, 8)), "with the feather you can reach the Beacon Tower");
        for o in &w.objects {
            if matches!(o.behavior.as_str(), "chest" | "talk" | "chat" | "custom" | "sign" | "gift") && o.show_when.is_empty() && !o.hidden && !o.sprite.is_empty() {
                check(near(&r, o.x, o.y), &format!("{} at {},{} can be reached", o.name, o.x, o.y));
            }
        }
        // The crypt: key, feather, then the boss.
        let c = &proj.maps[proj.map_index("Mossy Crypt").unwrap()];
        let cblocks = |key: bool, beaten: bool| {
            move |o: &project::Object| -> bool {
                match o.behavior.as_str() {
                    "locked" => !key,
                    "shutter" => !beaten && o.params.get("event").map(|e| !e.is_empty()).unwrap_or(false),
                    "enemy" | "door" => false,
                    _ => o.solid,
                }
            }
        };
        let s0 = (14, 15);
        let r = reach(&proj, c, s0, &cblocks(false, false), false);
        check(near(&r, 4, 4) && near(&r, 25, 3), "crypt: the key and the feather can be reached");
        check(!r.contains(&(21, 4)), "crypt: the pit blocks the boss door without the feather");
        let r = reach(&proj, c, s0, &cblocks(false, false), true);
        check(r.contains(&(21, 4)) && !r.contains(&(17, 4)), "crypt: the feather crosses the pit, the locked door still holds");
        let r = reach(&proj, c, s0, &cblocks(true, false), true);
        check(r.contains(&(15, 5)) && !r.contains(&(14, 1)), "crypt: the key opens the boss room; the way out waits for the boss");
        let r = reach(&proj, c, s0, &cblocks(true, true), true);
        check(r.contains(&(14, 1)), "crypt: beating the boss opens the way out");
        // The tower: big key on an island, then the Wraith, then the lens.
        let t = &proj.maps[proj.map_index("Beacon Tower").unwrap()];
        let r = reach(&proj, t, s0, &cblocks(false, false), false);
        check(!near(&r, 4, 13) && !r.contains(&(14, 4)), "tower: the big key needs the feather; the boss door is locked");
        let r = reach(&proj, t, s0, &cblocks(false, false), true);
        check(near(&r, 4, 13), "tower: the feather reaches the big key");
        let r = reach(&proj, t, s0, &cblocks(true, false), true);
        check(r.contains(&(14, 4)) && !r.contains(&(24, 3)), "tower: the big key opens the boss room; the lens waits for the boss");
        let r = reach(&proj, t, s0, &cblocks(true, true), true);
        check(r.contains(&(24, 3)), "tower: beating the Wraith opens the way to the lens");

        // Play it: the opening scene, then Wren's hut with control back.
        let mut p2 = proj.clone();
        p2.settings.title_screen = false;
        let mut g = Game::new(Rc::new(p2), None, None);
        let a = Input { a: true, ..Default::default() };
        for f in 0..4000 {
            g.update(1.0 / 60.0, if f % 10 == 0 { a } else { Input::default() });
        }
        check(g.world.borrow().cur_map().name == "Wren's Hut", "after the opening you are in Wren's hut");
        let before = g.world.borrow().player.fx + g.world.borrow().player.fy;
        for _ in 0..30 {
            g.update(1.0 / 60.0, Input { down: true, ..Default::default() });
        }
        let after = g.world.borrow().player.fx + g.world.borrow().player.fy;
        check((after - before).abs() > 4.0, "after the opening you can walk");
        check(errors(&g, "adventure") == 0, "no script errors in the opening");

        // The rest starts in the middle of the game: no opening scene or wake-up talk.
        let mut proj = proj;
        proj.settings.intro_scene.clear();
        proj.game_script = proj.game_script.replace("startGame()", "startGameOff()");
        let proj = Rc::new(proj);
        let wi = proj.map_index("Saltmere").unwrap();
        // The sword chest.
        let settle = |g: &mut Game| {
            for _ in 0..90 {
                g.update(1.0 / 60.0, Input::default());
            }
        };
        // Keep the monsters around a test from walking over and knocking the player about.
        let calm = |map: usize, x0: i32, y0: i32, x1: i32, y1: i32| -> Project {
            let mut p = (*proj).clone();
            for o in &mut p.maps[map].objects {
                if o.behavior == "enemy" && (x0..=x1).contains(&o.x) && (y0..=y1).contains(&o.y) {
                    o.params.insert("moves".into(), "Stand still".into());
                }
            }
            p
        };
        let mut g = Game::new(Rc::new(calm(wi, 40, 36, 59, 44)), None, Some((wi, 56, 39)));
        settle(&mut g);
        g.world.borrow_mut().player.facing = project::Dir::Up;
        for f in 0..300 {
            g.update(1.0 / 60.0, if f % 10 == 0 { a } else { Input::default() });
        }
        check(g.world.borrow().count("Sword") == 1, "the chest on Gull Beach gives the sword");
        check(errors(&g, "adventure") == 0, "no script errors at the sword chest");
        // Monsters on other screens wait; on your screen they move.
        let mut g = Game::new(proj.clone(), None, Some((wi, 24, 31)));
        settle(&mut g);
        let slime = g.world.borrow().actors.iter().position(|a| a.obj.behavior == "enemy" && a.obj.x == 27 && a.obj.y == 21).unwrap();
        let p0 = (g.world.borrow().actors[slime].fx, g.world.borrow().actors[slime].fy);
        for _ in 0..180 {
            g.update(1.0 / 60.0, Input::default());
        }
        let p1 = (g.world.borrow().actors[slime].fx, g.world.borrow().actors[slime].fy);
        check(p0 == p1, "a monster on another screen waits");
        let mut pc = calm(wi, 20, 18, 29, 26);
        pc.maps[wi].objects[slime].params.insert("moves".into(), "Wander".into());
        let mut g = Game::new(Rc::new(pc), None, Some((wi, 26, 25)));
        let mut moved = false;
        for _ in 0..600 {
            g.update(1.0 / 60.0, Input::default());
            moved |= (g.world.borrow().actors[slime].fx, g.world.borrow().actors[slime].fy) != p0;
        }
        check(moved, "a monster on your screen moves");
        // Shutter doors close behind you and open when the room is beaten.
        let ci = proj.map_index("Mossy Crypt").unwrap();
        let mut g = Game::new(Rc::new(calm(ci, 0, 9, 9, 17)), None, Some((ci, 12, 13)));
        let shut = |g: &Game, x: i32, y: i32| g.world.borrow().actors.iter().any(|a| a.obj.behavior == "shutter" && a.obj.x == x && a.obj.y == y && a.visible);
        settle(&mut g);
        check(!shut(&g, 9, 13), "a shutter is open while you are outside its room");
        // Walk in (the screen slides on the way) until well inside the room.
        for _ in 0..300 {
            if g.world.borrow().player_tile().0 <= 7 {
                break;
            }
            g.update(1.0 / 60.0, Input { left: true, ..Default::default() });
        }
        for _ in 0..10 {
            g.update(1.0 / 60.0, Input::default());
        }
        check(g.world.borrow().player_tile().0 < 9, "you can walk through the open shutter");
        check(shut(&g, 9, 13) && shut(&g, 4, 9), "the shutters slam shut once you are in a room with monsters");
        {
            let mut w = g.world.borrow_mut();
            for a in w.actors.iter_mut() {
                if a.obj.behavior == "enemy" && a.obj.x < 10 && a.obj.y >= 9 {
                    a.dead = true;
                    a.visible = false;
                }
            }
        }
        for _ in 0..5 {
            g.update(1.0 / 60.0, Input::default());
        }
        check(!shut(&g, 9, 13) && !shut(&g, 4, 9), "the shutters open when the room's monsters are beaten");
        // Falling into the chasm drops you into the grotto below (a smaller map).
        let mut g = Game::new(Rc::new(calm(wi, 20, 9, 39, 17)), None, Some((wi, 25, 14)));
        settle(&mut g);
        for _ in 0..40 {
            g.update(1.0 / 60.0, Input { up: true, ..Default::default() });
        }
        for _ in 0..150 {
            g.update(1.0 / 60.0, Input::default());
        }
        {
            let w = g.world.borrow();
            let (x, y) = w.player_tile();
            let m = w.cur_map();
            check(m.name == "Hidden Grotto" && m.inside(x, y) && !proj.cell_solid(m, x, y), &format!("falling into the chasm lands you inside the grotto ({} {x},{y})", m.name));
        }
        check(errors(&g, "adventure") == 0, "no script errors");
        if bad == 0 {
            println!("[adventure] Ember of Saltmere: {} maps, {} tiles, {} pictures; reachable in story order, opening, sword, rooms, shutters, chasm OK", proj.maps.len(), n_tiles, n_pics);
        }
        bad
    }

    /// The scripts you can write: the player's buttons, monsters, doors. And the words
    /// and lines that explain what opens a door.
    fn action_script_tests() -> usize {
        let mut bad = 0;
        let mut check = |ok: bool, what: &str| {
            if !ok {
                println!("[scripts] FAILED: {what}");
                bad += 1;
            }
        };
        let run = |g: &mut Game, input: Input, frames: usize| {
            g.update(1.0 / 60.0, input);
            for _ in 0..frames {
                g.update(1.0 / 60.0, Input::default());
            }
        };
        let z = Input { a: true, ..Default::default() };
        let v = Input { v: true, ..Default::default() };
        let still = [("moves", "Stand still"), ("health", "2")];
        let game = |p: Project| {
            let g = Game::new(Rc::new(p), None, Some((0, 5, 4)));
            g.world.borrow_mut().player.facing = project::Dir::Right;
            g
        };
        // My own move on V, while Z keeps its ready-made code.
        let mut p = fight_project(true, &[("enemy", "Slime", 6, 4, &still)]);
        p.player_script = "pressV() {\n  player.spun = (player.spun || 0) + 1\n  swing(5)\n}\n".into();
        let mut g = game(p.clone());
        run(&mut g, v, 30);
        check(g.world.borrow().actors[0].dead, "press_v() with swing(5) beats a 2-health monster in one hit");
        let mut g = game(p.clone());
        run(&mut g, z, 30);
        check(g.world.borrow().actors[0].hp == 1, "Z still runs the ready-made code when only press_v() is written");
        check(errors(&g, "scripts") == 0, "no errors with an own move");
        // Z does something else: the sword is really gone.
        p.player_script = "pressZ() {\n  notify(\"no sword today\")\n}\n".into();
        let mut g = game(p.clone());
        run(&mut g, z, 30);
        check(g.world.borrow().actors[0].hp == 2 && g.world.borrow().combat.swing.is_none(), "an own press_z() replaces the sword");
        // A mistake in the script: it is reported and the ready-made code still works.
        p.player_script = "pressZ( {\n  oops\n".into();
        let mut g = game(p.clone());
        run(&mut g, z, 30);
        check(g.world.borrow().errors.len() == 1 && g.world.borrow().actors[0].hp == 1, "a mistake in the Player script is reported and the sword still works");
        // A function with the same name in the Game script can't break the buttons.
        p.player_script.clear();
        p.game_script = "swing() {}\nloseHealth() {}\ninFront() { return \"thing\" }\nconst chance = 3\n".into();
        let mut g = game(p.clone());
        run(&mut g, z, 30);
        check(g.world.borrow().actors[0].hp == 1, "functions in the Game script don't break the sword");
        // A shield.
        for free in [false, true] {
            let mut p = fight_project(free, &[("enemy", "Bat", 8, 4, &[("moves", "Chase"), ("speed", "3"), ("sees", "8")])]);
            p.player_script = "hurt(amount) {\n  add(\"blocked\")\n}\n".into();
            let mut g = game(p);
            run(&mut g, Input::default(), 240);
            let w = g.world.borrow();
            check(w.hp == 6 && matches!(w.vars.get("blocked"), Some(crate::game::Var::Num(n)) if *n >= 1.0), "an own hurt() can block the damage");
        }
        // A monster with its own code: armor, then a last phase; a key and an event at the end.
        let mut p = fight_project(true, &[("enemy", "Knight", 6, 4, &[("moves", "Stand still"), ("health", "3")])]);
        p.maps[0].objects[0].script = "let armor = 2\nhit(strength) {\n  if (armor > 0) {\n    armor--\n    sound(\"bump\")\n  } else {\n    me.hurt(strength)\n  }\n}\ndefeated() {\n  drop(\"Ruby\")\n  drop(\"Gold\", 7)\n  fire(\"knight_down\")\n}\n".into();
        let mut g = game(p);
        let mut hps = vec![];
        for _ in 0..5 {
            g.world.borrow_mut().actors[0].place(6, 4);
            run(&mut g, z, 40);
            hps.push(g.world.borrow().actors[0].hp);
        }
        check(hps == [3, 3, 2, 1, 0], &format!("a monster's own hit(): 2 hits of armor, then damage ({hps:?})"));
        {
            let w = g.world.borrow();
            let has = |l: crate::game::combat::Loot| w.combat.drops.iter().any(|d| d.loot == l);
            let coins: i64 = w.combat.drops.iter().map(|d| if let crate::game::combat::Loot::Gold(n) = d.loot { n as i64 } else { 0 }).sum();
            let (ruby, gold) = (has(crate::game::combat::Loot::Item("Ruby".into())) || w.count("Ruby") == 1, coins + w.count("Gold") == 7);
            check(w.events.contains("knight_down") && ruby && gold, "its own defeated() fires an event and drops things (the player may have picked them up already)");
        }
        check(errors(&g, "scripts") == 0, "no errors with an own monster");
        // A thing that the sword can hit, and a door with its own rule.
        let mut p = fight_project(true, &[("custom", "Bell", 6, 4, &[]), ("shutter", "Gate", 10, 2, &[])]);
        p.maps[0].objects[0].script = "hit(strength) {\n  give(\"Crystal\", 1, true)\n}\n".into();
        p.maps[0].objects[1].script = "update(dt) {\n  if (player.has(\"Crystal\", 2)) openDoor()\n  else closeDoor()\n}\n".into();
        let mut g = game(p);
        run(&mut g, z, 40);
        check(g.world.borrow().count("Crystal") == 1 && g.world.borrow().actors[1].visible, "the sword can ring a bell (hit on any object), the gate waits");
        run(&mut g, z, 40);
        check(!g.world.borrow().actors[1].visible, "a shutter door with its own rule opens");
        check(errors(&g, "scripts") == 0, "no errors with an own door");
        // Every ready-made monster code runs for a while next to the player.
        for free in [false, true] {
            for ai in behaviors::ENEMY_AIS {
                let mut p = fight_project(free, &[("enemy", "Foe", 9, 6, &[("moves", ai), ("sees", "9"), ("speed", "3")])]);
                p.settings.max_hp = 40;
                let mut g = game(p);
                let mut far = 0.0f32;
                for f in 0..900 {
                    g.update(1.0 / 60.0, Input { left: f % 200 < 60, right: f % 200 >= 100 && f % 200 < 160, a: f % 50 == 0, ..Default::default() });
                    let w = g.world.borrow();
                    far = far.max((w.actors[0].fx - 9.0 * 16.0).abs() + (w.actors[0].fy - 6.0 * 16.0).abs());
                }
                check(errors(&g, "scripts") == 0, &format!("the code of \"{ai}\" runs without errors"));
                check((far > 12.0) != (*ai == "Stand still") || g.world.borrow().actors[0].dead, &format!("\"{ai}\" moves the way it says (went {far:.0} pixels)"));
            }
        }
        // What opens the doors of the adventure, in words.
        let adv = sample_adv::adventure();
        // The last boss (it has its own code): angry at half health, it shoots all around.
        {
            let ti = adv.map_index("Beacon Tower").unwrap();
            let mut g = Game::new(Rc::new(adv.clone()), None, Some((ti, 14, 6)));
            let boss = adv.maps[ti].objects.iter().position(|o| o.name == "Fog Wraith").unwrap();
            let mut most = [0, 0];
            for f in 0..900 {
                {
                    let mut w = g.world.borrow_mut();
                    w.hp = w.max_hp;
                    w.dialog = None;
                    if f == 450 {
                        w.actors[boss].hp = 6;
                    }
                }
                g.update(1.0 / 60.0, Input::default());
                let k = (f > 450) as usize;
                most[k] = g.world.borrow().combat.shots.len().max(most[k]);
            }
            check(most[0] >= 1 && most[0] <= 2 && most[1] >= 5, &format!("the Fog Wraith shoots, and all around when angry ({most:?})"));
            check(errors(&g, "scripts") == 0, "the Fog Wraith's code runs without errors");
        }
        let ci = adv.map_index("Mossy Crypt").unwrap();
        let s = links::event_story(&adv, "toad_beaten");
        check(s.causes.len() == 1 && s.causes[0].text.contains("Bog Toad is beaten") && s.results.iter().any(|r| r.text.contains("opens")), &format!("the words of the event toad_beaten: {s:?}"));
        let mut doors = 0;
        for (mi, m) in adv.maps.iter().enumerate() {
            for o in &m.objects {
                if let Some(d) = links::door_story(&adv, mi, o) {
                    doors += 1;
                    check(d.problem.is_empty(), &format!("{} on {}: {} {}", o.name, m.name, d.text, d.problem));
                    check(o.behavior == "door" || !d.parts.is_empty(), &format!("{} on {} says what opens it", o.name, m.name));
                }
            }
        }
        check(doors > 15 && links::map_links(&adv, ci).len() > 8, "the adventure's doors have explanations and lines");
        for e in crate::story::all_events(&adv) {
            let s = links::event_story(&adv, &e);
            check(!s.causes.is_empty(), &format!("something fires the event {e}"));
        }
        // Dragging the ⚡ of a monster onto a door: beat it and the door opens.
        let mut p = fight_project(true, &[("enemy", "Slime", 6, 4, &still), ("shutter", "Gate", 10, 2, &[]), ("custom", "Bridge", 8, 8, &[])]);
        let ids: Vec<u32> = p.maps[0].objects.iter().map(|o| o.id).collect();
        let ev = links::make_link(&mut p, 0, ids[0], ids[1], links::LinkAct::Open);
        let ev2 = links::make_link(&mut p, 0, ids[0], ids[2], links::LinkAct::Appear);
        check(ev.is_some() && ev == ev2, "a second link uses the same event");
        let d = links::door_story(&p, 0, &p.maps[0].objects[1]).unwrap_or_default();
        check(d.problem.is_empty() && d.parts.iter().any(|x| x.text.contains("Slime is beaten")), "the door says the monster opens it");
        let mut g = game(p);
        run(&mut g, Input::default(), 5);
        check(g.world.borrow().actors[1].visible && !g.world.borrow().actors[2].visible, "before: the door is shut and the bridge hidden");
        for _ in 0..2 {
            g.world.borrow_mut().actors[0].place(6, 4);
            run(&mut g, z, 40);
        }
        check(!g.world.borrow().actors[1].visible && g.world.borrow().actors[2].visible, "beating the monster opens the door and shows the bridge");
        // An old project: a script left over on a monster (it never ran) must not run now.
        let mut p = fight_project(true, &[("enemy", "Slime", 6, 4, &still)]);
        p.version = 2;
        p.maps[0].objects[0].script = "function interact()\n  say(\"I was a villager\")\nend\n".into();
        let old = Project::from_json(&p.to_json()).unwrap();
        check(old.maps[0].objects[0].script.lines().all(|l| l.trim().is_empty() || l.starts_with("//")), "a left-over script on an old monster becomes a note");
        // The Function Library knows every new function, and its examples are right.
        for f in script::ACTION_API {
            check({
                let word = match *f {
                    "throw" => "toss",
                    "lose_health" => "hurt",
                    "my_health" | "set_health" => "health",
                    "close_door" => "open_door",
                    f => f,
                };
                api_docs::DOCS.iter().any(|d| lua_to_js::snake(d.name.trim_start_matches("me.").trim_start_matches("player.")) == word || d.sig.contains(&lua_to_js::camel(word)))
            }, &format!("{f}() is in the Function Library"));
        }
        for d in api_docs::DOCS.iter() {
            if let Err(e) = script::check_syntax(d.example, d.name) {
                check(false, &format!("the example of {} is wrong: {e}", d.name));
            }
        }
        if bad == 0 {
            println!("[scripts] Player script, monster scripts, door scripts, links and explanations OK");
        }
        bad
    }

    /// Fighting: the sword beats monsters, monsters hurt, pots lift and break, bushes get cut.
    fn combat_tests() -> usize {
        let mut bad = 0;
        let mut check = |ok: bool, what: &str| {
            if !ok {
                println!("[combat] FAILED: {what}");
                bad += 1;
            }
        };
        let tap = |g: &mut Game, input: Input, rest: usize| {
            g.update(1.0 / 60.0, input);
            for _ in 0..rest {
                g.update(1.0 / 60.0, Input::default());
            }
        };
        let a = Input { a: true, ..Default::default() };
        for free in [false, true] {
            let mode = if free { "smooth" } else { "grid" };
            // The sword beats a monster (2 hits); the map is then "cleared".
            let proj = Rc::new(fight_project(free, &[("enemy", "Slime", 6, 4, &[("moves", "Stand still"), ("health", "2"), ("drops", "Heart")])]));
            let mut g = Game::new(proj, None, Some((0, 5, 4)));
            g.world.borrow_mut().player.facing = project::Dir::Right;
            g.world.borrow_mut().hp = 2;
            // Swing, then step after it (each hit knocks it back like in Zelda).
            let right = Input { right: true, ..Default::default() };
            for _ in 0..5 {
                tap(&mut g, a, 25);
                for _ in 0..8 {
                    g.update(1.0 / 60.0, right);
                }
                tap(&mut g, Input::default(), 10);
            }
            let (dead, cleared) = {
                let w = g.world.borrow();
                (w.actors[0].dead, w.events.contains("Field cleared"))
            };
            check(dead, &format!("{mode}: two sword hits beat a 2-health monster"));
            check(cleared, &format!("{mode}: beating the last monster fires \"Field cleared\""));
            // Walk over the heart it left.
            for _ in 0..70 {
                g.update(1.0 / 60.0, right);
            }
            for _ in 0..20 {
                g.update(1.0 / 60.0, Input::default());
            }
            check(g.world.borrow().hp == 4, &format!("{mode}: picking up the heart heals (hp {})", g.world.borrow().hp));
            let e = errors(&g, "combat");
            check(e == 0, "no script errors");

            // A chasing monster hurts and knocks back.
            let proj = Rc::new(fight_project(free, &[("enemy", "Bat", 9, 4, &[("moves", "Chase"), ("speed", "3"), ("sees", "8")])]));
            let mut g = Game::new(proj, None, Some((0, 5, 4)));
            let mut hurt = false;
            for _ in 0..180 {
                g.update(1.0 / 60.0, Input::default());
                hurt |= g.world.borrow().hurt_t > 0.0;
            }
            check(hurt && g.world.borrow().hp < 6, &format!("{mode}: a chasing monster hurts the player"));

            // Rocks from a shooter hurt.
            let proj = Rc::new(fight_project(free, &[("enemy", "Spitter", 11, 4, &[("moves", "Shoot rocks"), ("sees", "9"), ("speed", "0.2")])]));
            let mut g = Game::new(proj, None, Some((0, 5, 4)));
            for _ in 0..360 {
                g.update(1.0 / 60.0, Input::default());
            }
            check(g.world.borrow().hp < 6, &format!("{mode}: a shooting monster's rocks hurt"));
        }
        // Pots: lift, throw, break. Bushes: cut.
        {
            let proj = Rc::new(fight_project(false, &[("pot", "Pot", 5, 5, &[]), ("bush", "Bush", 6, 4, &[])]));
            let mut g = Game::new(proj, None, Some((0, 5, 4)));
            g.world.borrow_mut().player.facing = project::Dir::Down;
            tap(&mut g, a, 10);
            check(g.world.borrow().combat.carry == Some(0), "Z lifts the pot");
            g.world.borrow_mut().player.facing = project::Dir::Up;
            tap(&mut g, a, 60);
            let w = g.world.borrow();
            check(w.combat.carry.is_none() && w.combat.shots.is_empty() && w.actors[0].dead, "Z throws the pot and it breaks");
            drop(w);
            g.world.borrow_mut().player.facing = project::Dir::Right;
            tap(&mut g, a, 30);
            check(g.world.borrow().actors[1].dead, "the sword cuts the bush");
        }
        // A boss that stays defeated.
        {
            let proj = Rc::new(fight_project(false, &[("enemy", "Boss", 6, 4, &[("moves", "Stand still"), ("health", "1"), ("once", "true")])]));
            let mut g = Game::new(proj, None, Some((0, 5, 4)));
            g.world.borrow_mut().player.facing = project::Dir::Right;
            tap(&mut g, a, 30);
            g.load_map(0, 2, 2, None);
            g.update(1.0 / 60.0, Input::default());
            let w = g.world.borrow();
            check(!w.actors[0].visible, "a beaten boss stays beaten after coming back");
        }
        // A Heart Container adds a heart.
        {
            let proj = Rc::new(fight_project(false, &[]));
            let g = Game::new(proj, None, Some((0, 5, 4)));
            g.world.borrow_mut().give("Heart Container", 1);
            let w = g.world.borrow();
            check(w.max_hp == 8 && w.hp == 8 && w.count("Heart Container") == 0, "a Heart Container adds a heart");
        }
        if bad == 0 {
            println!("[combat] sword, monsters, rocks, pots, bushes, drops, bosses OK (grid and smooth)");
        }
        bad
    }

    /// Scenes, events, dialogs with choices and screens, played for real.
    /// A scene that walks the player somewhere must go on with the next steps,
    /// whatever the movement style, camera, or where the walk goes.
    fn scene_walk_tests() -> usize {
        let mut bad = 0;
        // (label, project, map, start, walk to, free movement, follow camera)
        let cases: Vec<(&str, Project, &str, (i32, i32), (i32, i32), bool, bool)> = vec![
            ("grid, short walk", sample::mossbrook(), "Town", (14, 14), (16, 15), false, true),
            ("grid, screen camera, across a screen edge", sample::mossbrook(), "Town", (8, 12), (12, 12), false, false),
            ("grid, onto a wall", sample::mossbrook(), "Town", (14, 14), (14, 3), false, true),
            ("grid, where you already are", sample::mossbrook(), "Town", (14, 14), (14, 14), false, true),
            ("free, short walk", sample::mossbrook(), "Town", (14, 14), (16, 15), true, true),
            ("free, screen camera, across a screen edge", sample::mossbrook(), "Town", (8, 12), (12, 12), true, false),
            ("adventure, same screen", sample_adv::adventure(), "Saltmere", (26, 32), (28, 32), true, false),
            ("adventure, across a screen edge", sample_adv::adventure(), "Saltmere", (28, 32), (31, 32), true, false),
            ("adventure, up a long way", sample_adv::adventure(), "Saltmere", (26, 32), (26, 25), true, false),
            ("adventure, into the sea", sample_adv::adventure(), "Saltmere", (26, 38), (26, 43), true, false),
        ];
        for (label, mut proj, map, start, to, free, follow) in cases {
            let mi = proj.map_index(map).unwrap();
            proj.settings.start_map = map.into();
            (proj.settings.start_x, proj.settings.start_y) = start;
            proj.settings.movement = if free { project::MoveStyle::Free } else { project::MoveStyle::Grid };
            proj.settings.title_screen = false;
            proj.game_script = String::new();
            proj.maps[mi].camera = if follow { project::CameraMode::Follow } else { project::CameraMode::Screen };
            for o in &mut proj.maps[mi].objects {
                if o.behavior == "enemy" {
                    o.params.insert("moves".into(), "Stand still".into());
                }
            }
            let mut sc = story::Scene { name: "Walk test".into(), bars: false, ..Default::default() };
            sc.steps.push(story::Step { who: "player".into(), x: to.0 as f32, y: to.1 as f32, ..story::Step::new(story::StepKind::Walk) });
            sc.steps.push(story::Step { name: "walked".into(), ..story::Step::new(story::StepKind::Fire) });
            sc.steps.push(story::Step { text: "Made it!".into(), ..story::Step::new(story::StepKind::Say) });
            proj.scenes.push(sc);
            proj.settings.intro_scene = "Walk test".into();
            let mut g = Game::new(Rc::new(proj), None, None);
            let mut fired_at = None;
            for f in 0..1500 {
                let a = fired_at.is_some() && f % 20 == 0;
                g.update(1.0 / 60.0, Input { a, ..Default::default() });
                if fired_at.is_none() && g.world.borrow().events.contains("walked") {
                    fired_at = Some(f);
                }
                if fired_at.is_some() && !g.world.borrow().in_scene && g.world.borrow().dialog.is_none() {
                    break;
                }
            }
            let w = g.world.borrow();
            let ok = fired_at.is_some() && !w.in_scene;
            if !ok {
                let p = &w.player;
                println!(
                    "[story] scene walk \"{label}\": the steps after the walk {}; player at {:?} ({:.1}, {:.1}) moving {} path {} scroll {}",
                    if fired_at.is_none() { "never ran" } else { "ran but the scene never ended" },
                    w.player_tile(), p.fx / 16.0, p.fy / 16.0, p.moving, p.path.len(), w.scroll.is_some()
                );
                bad += 1;
            }
            drop(w);
            bad += errors(&g, label);
        }
        bad
    }

    fn story_tests() -> usize {
        let mut bad = 0;
        // Every step / action / condition kind must turn into valid code.
        {
            let mut sc = story::Scene { name: "all".into(), ..Default::default() };
            for k in story::StepKind::ALL {
                sc.steps.push(story::Step::new(k));
                sc.steps.push(story::Step { wait: false, ..story::Step::new(k) });
            }
            let acts: Vec<story::Act> = story::ActKind::ALL.iter().map(|k| story::Act { kind: *k, name: "x".into(), code: "let a = 1".into(), ..Default::default() }).collect();
            let mut d = story::DialogTree::default();
            for k in story::CondKind::ALL {
                d.nodes[0].choices.push(story::DChoice { text: "c".into(), show_if: story::Cond { kind: k, name: "x".into() }, acts: acts.clone(), ..Default::default() });
            }
            for (code, name) in [(sc.code(), "all steps"), (d.code(), "all choices"), (story::button_code(&acts), "all actions")] {
                if let Err(e) = script::check_syntax(&code, name) {
                    println!("[story] SYNTAX {name}: {e}\n{code}");
                    bad += 1;
                }
            }
        }
        bad += scene_walk_tests();
        let proj = Rc::new(sample::mossbrook());
        let town = proj.map_index("Town").unwrap();
        let stage = proj.map_index("Opening").unwrap();
        let home = proj.map_index("Home").unwrap();

        // 1. New Game plays the opening: the camera slides down the tall stage map, then we are home.
        {
            let mut g = Game::new(proj.clone(), None, None);
            let (mut saw_stage, mut top, mut bottom, mut done) = (false, f32::MAX, f32::MIN, false);
            for f in 0..4000 {
                let a = f > 60 && f % 20 < 1;
                g.update(1.0 / 60.0, Input { a, ..Default::default() });
                let w = g.world.borrow();
                if w.map == stage {
                    saw_stage = true;
                    top = top.min(w.cam.1);
                    bottom = bottom.max(w.cam.1);
                }
                if saw_stage && w.map == home && !w.in_scene && w.dialog.is_none() && f > 900 {
                    done = true;
                    break;
                }
            }
            if !saw_stage || bottom - top < 200.0 || !done {
                println!("[story] opening: saw stage {saw_stage}, camera moved {:.0} px, back home {done}", bottom - top);
                bad += 1;
            }
            bad += errors(&g, "opening");
        }

        // 2. A switch fires an event and the hidden chest appears.
        {
            let mut g = Game::new(proj.clone(), None, Some((town, 5, 21)));
            run(&mut g, 30, 0);
            let vis = |g: &Game| g.world.borrow().actors.iter().find(|a| a.obj.name == "Secret Chest").map(|a| a.visible);
            if vis(&g) != Some(false) {
                println!("[story] the secret chest should start hidden: {:?}", vis(&g));
                bad += 1;
            }
            g.world.borrow_mut().player.facing = crate::project::Dir::Left;
            press(&mut g, Input { a: true, ..Default::default() });
            run(&mut g, 300, 15);
            let w = g.world.borrow();
            let lever_frame = w.actors.iter().find(|a| a.obj.name == "Old Lever").and_then(|a| a.frame);
            drop(w);
            if vis(&g) != Some(true) || !g.world.borrow().events.contains("lever_pulled") {
                println!("[story] after the lever: chest visible {:?}, lever frame {lever_frame:?}", vis(&g));
                bad += 1;
            }
            bad += errors(&g, "event");
        }

        // 3. A dialog with choices: pick the third answer, which gives an Apple.
        {
            let mut g = Game::new(proj.clone(), None, Some((town, 19, 10)));
            run(&mut g, 10, 0);
            let apples = |g: &Game| g.world.borrow().inventory.iter().filter(|i| i.name == "Apple").map(|i| i.count).sum::<i64>();
            let before = apples(&g);
            g.run_test_script("talk(\"Zola\")");
            let mut asked = false;
            for _ in 0..200 {
                let has_choices = g.world.borrow().dialog.as_ref().map(|d| !d.choices.is_empty()).unwrap_or(false);
                if has_choices {
                    asked = true;
                    break;
                }
                press(&mut g, Input { a: true, ..Default::default() });
                run(&mut g, 8, 0);
            }
            run(&mut g, 150, 0);
            press(&mut g, Input { down: true, ..Default::default() });
            press(&mut g, Input { down: true, ..Default::default() });
            let choice = g.world.borrow().dialog.as_ref().map(|d| d.choice);
            press(&mut g, Input { a: true, ..Default::default() });
            run(&mut g, 400, 12);
            let after = apples(&g);
            if !asked || choice != Some(2) || after != before + 1 {
                println!("[story] dialog: asked {asked}, choice {choice:?}, apples {before} -> {after}");
                bad += 1;
            }
            bad += errors(&g, "dialog");
        }

        // 4. Esc opens the pause screen; A on "Resume" closes it.
        {
            let mut g = Game::new(proj.clone(), None, Some((town, 15, 15)));
            // Close the game script's opening message first.
            for _ in 0..40 {
                if g.world.borrow().dialog.is_none() {
                    break;
                }
                press(&mut g, Input { a: true, ..Default::default() });
                run(&mut g, 10, 0);
            }
            run(&mut g, 10, 0);
            press(&mut g, Input { b: true, ..Default::default() });
            run(&mut g, 5, 0);
            let open = g.world.borrow().screens.len();
            press(&mut g, Input { a: true, ..Default::default() });
            run(&mut g, 10, 0);
            let after = g.world.borrow().screens.len();
            if open != 1 || after != 0 {
                println!("[story] pause screen: open {open}, after Resume {after}");
                bad += 1;
            }
            let mut fb_ok = true;
            press(&mut g, Input { b: true, ..Default::default() });
            let fb = g.render();
            if fb.w == 0 {
                fb_ok = false;
            }
            if !fb_ok {
                bad += 1;
            }
            bad += errors(&g, "screens");
        }

        // 5. A scene on the same map: the camera pans away and comes back.
        {
            let mut g = Game::new(proj.clone(), None, Some((town, 19, 10)));
            run(&mut g, 10, 0);
            let start_cam = g.world.borrow().cam;
            g.run_test_script("playScene(\"Town Tour\")");
            let mut far = 0.0f32;
            let mut ended = false;
            for f in 0..2400 {
                let a = f % 20 < 1;
                g.update(1.0 / 60.0, Input { a, ..Default::default() });
                if f % 30 == 0 {
                    g.render();
                }
                let w = g.world.borrow();
                far = far.max((w.cam.0 - start_cam.0).abs() + (w.cam.1 - start_cam.1).abs());
                if f > 120 && !w.in_scene && w.dialog.is_none() {
                    ended = true;
                    break;
                }
            }
            let w = g.world.borrow();
            if !ended || far < 60.0 || w.map != town {
                println!("[story] town tour: ended {ended}, camera moved {far:.0} px, map {}", w.map);
                bad += 1;
            }
            drop(w);
            bad += errors(&g, "tour");
        }
        if bad == 0 {
            println!("[story] opening scene, events, choice dialog, pause screen and camera pans OK");
        }
        bad
    }

    /// Run the editor tabs headless (no window) with fake mouse drags: they must not crash.
    /// Draws egui output into a picture without opening a window (--ui-shot).
    #[derive(Default)]
    struct Painter {
        tex: std::collections::HashMap<egui::TextureId, ([usize; 2], Vec<egui::Color32>)>,
    }
    impl Painter {
        fn load(&mut self, d: &egui::TexturesDelta) {
            for (id, d) in &d.set {
                let (size, px) = match &d.image {
                    egui::ImageData::Color(c) => (c.size, c.pixels.clone()),
                    egui::ImageData::Font(f) => (f.size, f.srgba_pixels(None).collect()),
                };
                match d.pos {
                    None => {
                        self.tex.insert(*id, (size, px));
                    }
                    Some([x, y]) => {
                        if let Some((ts, tp)) = self.tex.get_mut(id) {
                            for r in 0..size[1] {
                                tp[(y + r) * ts[0] + x..][..size[0]].copy_from_slice(&px[r * size[0]..][..size[0]]);
                            }
                        }
                    }
                }
            }
        }
        fn paint(&self, prims: &[egui::ClippedPrimitive], w: usize, h: usize) -> project::Img {
            let mut buf = vec![[0f32; 3]; w * h];
            for p in prims {
                let egui::epaint::Primitive::Mesh(m) = &p.primitive else { continue };
                let Some((ts, tp)) = self.tex.get(&m.texture_id) else { continue };
                let c = p.clip_rect;
                for t in m.indices.chunks_exact(3) {
                    let v = [m.vertices[t[0] as usize], m.vertices[t[1] as usize], m.vertices[t[2] as usize]];
                    let edge = |a: egui::Pos2, b: egui::Pos2, x: f32, y: f32| (b.x - a.x) * (y - a.y) - (b.y - a.y) * (x - a.x);
                    let area = edge(v[0].pos, v[1].pos, v[2].pos.x, v[2].pos.y);
                    if area.abs() < 1e-6 {
                        continue;
                    }
                    let xs = v.map(|v| v.pos.x);
                    let ys = v.map(|v| v.pos.y);
                    let lo = |a: [f32; 3], b: f32| a.iter().fold(f32::MAX, |m, v| m.min(*v)).max(b).max(0.0).floor() as usize;
                    let hi = |a: [f32; 3], b: f32, n: usize| (a.iter().fold(f32::MIN, |m, v| m.max(*v)).min(b).max(0.0).ceil() as usize).min(n);
                    for y in lo(ys, c.min.y)..hi(ys, c.max.y, h) {
                        for x in lo(xs, c.min.x)..hi(xs, c.max.x, w) {
                            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                            if !c.contains(egui::pos2(fx, fy)) {
                                continue;
                            }
                            let k = [edge(v[1].pos, v[2].pos, fx, fy) / area, edge(v[2].pos, v[0].pos, fx, fy) / area, edge(v[0].pos, v[1].pos, fx, fy) / area];
                            if k.iter().any(|k| *k < 0.0) {
                                continue;
                            }
                            let uv = (0..3).fold((0.0, 0.0), |s, i| (s.0 + k[i] * v[i].uv.x, s.1 + k[i] * v[i].uv.y));
                            let tx = ((uv.0 * ts[0] as f32) as usize).min(ts[0] - 1);
                            let ty = ((uv.1 * ts[1] as f32) as usize).min(ts[1] - 1);
                            let tc = tp[ty * ts[0] + tx].to_array();
                            let vc: [f32; 4] = std::array::from_fn(|n| (0..3).map(|i| k[i] * v[i].color.to_array()[n] as f32).sum());
                            let s: [f32; 4] = std::array::from_fn(|n| vc[n] * tc[n] as f32 / 255.0);
                            let d = &mut buf[y * w + x];
                            for n in 0..3 {
                                d[n] = s[n] + d[n] * (1.0 - s[3] / 255.0);
                            }
                        }
                    }
                }
            }
            let mut img = project::Img::new(w, h);
            for (o, p) in img.px.iter_mut().zip(&buf) {
                let b = |v: f32| v.round().clamp(0.0, 255.0) as u32;
                *o = b(p[0]) << 24 | b(p[1]) << 16 | b(p[2]) << 8 | 0xff;
            }
            img
        }
    }

    /// Pictures of editor screens, to look at without opening a window.
    pub fn ui_shot(dir: &str) -> i32 {
        use editor::script_editor::{ScriptEditor, ScriptRef};
        use egui::{pos2, vec2, Event, Modifiers, PointerButton, RawInput, Rect};
        let mut proj = maybe_blocks(sample_adv::adventure());
        let ctx = egui::Context::default();
        editor::style(&ctx);
        let mut sh = editor::Shared {
            advanced: false,
            js: true,
            tex: editor::TexCache::default(),
            audio: crate::audio::Audio::new(),
            dirty: false,
            status: None,
            goto: None,
            io_req: None,
            last_build: None,
            test_map: None,
            test_script: None,
            base_dir: std::env::temp_dir(),
            previews: Default::default(),
            pack_tex: None,
        };
        let (w, h) = (1500usize, 900usize);
        let mut painter = Painter::default();
        let mut scripts = ScriptEditor::default();
        let mut map_ed = editor::map_editor::MapEditor::default();
        let mut story = editor::story_editor::StoryEditor::default();
        let mut game_ed = editor::game_settings::GameSettings::default();
        let (mut music_ed, mut winter) = (editor::music_editor::MusicEditor::default(), sample_winter::winter());
        music_ed.select(1, &sh.audio);
        let mut items_ed = editor::items_editor::ItemsEditor::default();
        let ci = proj.map_index("Mossy Crypt").unwrap_or(0);
        let wi = proj.map_index("Saltmere").unwrap_or(0);
        let find = |p: &Project, m: usize, f: &dyn Fn(&project::Object) -> bool| p.maps[m].objects.iter().find(|o| f(o)).map(|o| o.id).unwrap_or(0);
        let slime = find(&proj, wi, &|o| o.sprite == "Slime");
        let toad = find(&proj, ci, &|o| o.name == "Bog Toad");
        let room_door = find(&proj, ci, &|o| o.behavior == "shutter" && o.param("opens") != behaviors::SHUTTER_OPENS[1]);
        let boss_door = find(&proj, ci, &|o| o.param("event") == "toad_beaten");
        story.sub = editor::story_editor::Sub::Events;
        story.event = Some("toad_beaten".into());
        for name in ["scripts_player", "scripts_slime", "map_toad", "map_room_door", "map_boss_door", "map_links", "map_popup", "event", "map_pack", "game_hero", "items_sword", "items_food", "items_shelf", "items_worn", "scripts_item", "map_sky", "game_stats", "scripts_wrong", "scripts_blocks_item", "scripts_blocks_slime", "scripts_blocks_player", "scripts_blocks_new", "scripts_blocks_find", "items_blocks", "game_touch", "music_song", "music_list"] {
            if std::env::var("PQ_SHOTS").is_ok_and(|o| !name.contains(&o)) {
                continue;
            }
            sh.js = !name.contains("blocks");
            let mut evs: Vec<Vec<Event>> = vec![vec![]; 4];
            map_ed.show_links = name == "map_links";
            map_ed.link_menu = None;
            match name {
                "scripts_player" => scripts.sel = ScriptRef::Player,
                "scripts_slime" => scripts.sel = ScriptRef::Object(wi, slime),
                "map_toad" | "map_links" => map_ed.select_object(&proj, ci, toad),
                "map_pack" => {
                    map_ed.cur = wi;
                    map_ed.link_menu = None;
                    map_ed.show_links = false;
                    map_ed.tool = editor::map_editor::Tool::Paint;
                    map_ed.pack_view = true;
                    map_ed.stamp = pack::get().find("Red Barn");
                    evs.push(vec![Event::PointerMoved(pos2(760.0, 560.0))]);
                    evs.push(vec![]);
                }
                "scripts_blocks_item" | "items_blocks" => {
                    let i = items::add_from_pack(&mut proj, "Lantern").unwrap_or(0);
                    proj.items[i].script = "// Finds its way in the dark.\ninteract() {\n  if (player.has(\"Matches\")) {\n    player.take(\"Matches\")\n    player.glow(6)\n    sound(\"secret\")\n    say(\"Now I can see!\")\n  } else {\n    say(\"I need matches.\")\n  }\n}\n\ngot() {\n  player.status(\"shield\", 10)\n}\n".into();
                    scripts.sel = ScriptRef::Item(i);
                    items_ed.shelf = false;
                    items_ed.sel = Some(i);
                    evs.push(vec![Event::PointerMoved(pos2(500.0, 600.0))]);
                    if name == "items_blocks" {
                        evs.extend((0..12).map(|_| vec![Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, -100.0), modifiers: Modifiers::NONE }]));
                    }
                    evs.extend(vec![vec![]; 10]);
                }
                "scripts_blocks_slime" => scripts.sel = ScriptRef::Object(wi, slime),
                "music_list" => {
                    let at = pos2(420.0, 60.0);
                    evs.push(vec![Event::PointerMoved(at)]);
                    evs.push(vec![Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }]);
                    evs.push(vec![Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }]);
                    evs.extend(vec![vec![]; 6]);
                }
                "scripts_blocks_player" => scripts.sel = ScriptRef::Player,
                "scripts_blocks_new" => {
                    scripts.sel = ScriptRef::Object(ci, find(&proj, ci, &|o| o.name == "Bog Toad"));
                    // a block on its way out of the toolbox
                    let from = pos2(1320.0, 330.0);
                    evs.push(vec![Event::PointerMoved(from)]);
                    evs.push(vec![Event::PointerButton { pos: from, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }]);
                    evs.push(vec![Event::PointerMoved(pos2(1000.0, 380.0))]);
                    evs.push(vec![Event::PointerMoved(pos2(760.0, 420.0))]);
                    evs.push(vec![Event::PointerMoved(pos2(740.0, 430.0))]);
                }
                "game_touch" => {
                    evs.push(vec![Event::PointerButton { pos: pos2(740.0, 430.0), button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }]);
                    evs.push(vec![Event::PointerMoved(pos2(750.0, 500.0))]);
                    evs.extend((0..60).map(|_| vec![Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, -100.0), modifiers: Modifiers::NONE }]));
                    evs.extend(vec![vec![]; 10]);
                }
                "game_stats" => {
                    evs.push(vec![Event::PointerMoved(pos2(750.0, 500.0))]);
                    evs.extend((0..14).map(|_| vec![Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, -100.0), modifiers: Modifiers::NONE }]));
                    evs.extend(vec![vec![]; 10]);
                }
                "scripts_wrong" => {
                    let i = items::add_from_pack(&mut proj, "Candle").or(items::index(&proj, "Lantern")).unwrap_or(0);
                    proj.items[i].script = "interact() {\n  if (player.has(\"Matches\")) {\n    player.tkae(\"Matches\")\n    plyer.glow(4)\n  }\n}\n".into();
                    scripts.sel = ScriptRef::Item(i);
                }
                "game_hero" => evs.push(vec![Event::PointerMoved(pos2(1200.0, 700.0))]),
                "items_sword" => {
                    items_ed.sel = items::add_from_pack(&mut proj, "Halberd");
                    evs.extend(vec![vec![]; 2]);
                }
                "items_food" => {
                    let i = items::add_from_pack(&mut proj, "Red Mushroom").or(items::add_from_pack(&mut proj, "Apple")).unwrap_or(0);
                    proj.items[i].script = "interact() {\n  player.take(item)\n  player.heal(item.heals)\n  player.status(\"fast\", 10)\n  say(\"Whoa! So fast!\")\n}\n".into();
                    proj.items[i].anim = crate::anim::Loop::Bounce;
                    items_ed.sel = Some(i);
                }
                "items_shelf" => items_ed.shelf = true,
                "scripts_item" => {
                    let i = items::add_from_pack(&mut proj, "Lantern").unwrap_or(0);
                    scripts.sel = ScriptRef::Item(i);
                    evs.push(vec![Event::PointerMoved(pos2(600.0, 250.0)), Event::PointerButton { pos: pos2(600.0, 250.0), button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }]);
                    evs.push(vec![Event::PointerButton { pos: pos2(600.0, 250.0), button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }]);
                    evs.push(vec![]);
                }
                "map_sky" => {
                    map_ed.cur = wi;
                    map_ed.sel = None;
                    map_ed.link_menu = None;
                    proj.maps[wi].light = crate::anim::Light::Night;
                    proj.maps[wi].weather = crate::anim::Weather::Snow;
                }
                "items_worn" => {
                    items_ed.shelf = false;
                    for (n, _) in items::wearable_in_pack().iter().filter(|n| ["Iron Helmet", "Royal Armor", "Tower Shield", "Halberd"].contains(&n.0.as_str())) {
                        items::add_from_pack(&mut proj, n);
                        items_ed.try_on.push(n.clone());
                        items_ed.sel = items::index(&proj, n);
                    }
                    evs.push(vec![Event::PointerMoved(pos2(300.0, 500.0))]);
                    for _ in 0..40 {
                        evs.push(vec![Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, -100.0), modifiers: Modifiers::NONE }]);
                    }
                    evs.extend(vec![vec![]; 10]);
                }
                "map_room_door" => map_ed.select_object(&proj, ci, room_door),
                "map_boss_door" => map_ed.select_object(&proj, ci, boss_door),
                "map_popup" => {
                    map_ed.select_object(&proj, ci, toad);
                    map_ed.link_menu = Some((toad, room_door, pos2(760.0, 420.0)));
                }
                _ => {}
            }
            if name == "map_links" {
                // A click on empty ground would place something: just look.
                evs.push(vec![Event::PointerMoved(pos2(700.0, 500.0)), Event::PointerButton { pos: pos2(700.0, 500.0), button: PointerButton::Middle, pressed: false, modifiers: Modifiers::NONE }]);
            }
            let mut img = project::Img::new(1, 1);
            let n = evs.len();
            for (k, ev) in evs.into_iter().enumerate() {
                let raw = RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(w as f32, h as f32))), events: ev, ..Default::default() };
                let out = ctx.run(raw, |ctx| {
                    sh.tex.ensure(ctx, &proj);
                    match &name[..3] {
                        "scr" => scripts.show(ctx, &mut proj, &mut sh),
                        "map" => map_ed.show(ctx, &mut proj, &mut sh),
                        "gam" => game_ed.show(ctx, &mut proj, &mut sh),
                        "mus" => music_ed.show(ctx, &mut winter, &mut sh),
                        "ite" => items_ed.show(ctx, &mut proj, &mut sh),
                        _ => story.show(ctx, &mut proj, &mut sh),
                    }
                });
                painter.load(&out.textures_delta);
                if k + 1 == n {
                    img = painter.paint(&ctx.tessellate(out.shapes, 1.0), w, h);
                }
            }
            let path = std::path::Path::new(dir).join(format!("ui_{name}.png"));
            match editor::sprite_editor::save_png(&path, &img, 1) {
                Ok(_) => println!("wrote {}", path.display()),
                Err(e) => {
                    println!("{e}");
                    return 1;
                }
            }
        }
        // The texture sheet window, with the adventure's own tiles as the sheet.
        let sheet = media::tiles_sheet(&proj);
        for name in ["sheet_open", "sheet_cut"] {
            let mut s = editor::sheet_slicer::SheetSlicer::new(sheet.clone(), std::path::Path::new("Saltmere tiles.png"));
            if name == "sheet_cut" {
                s.cut_all();
                s.sel = (4..9).collect();
                s.add_tiles(&mut proj);
                s.sel = [20, 21, 22].into();
            }
            let mut img = project::Img::new(1, 1);
            for k in 0..4 {
                let raw = RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(w as f32, h as f32))), ..Default::default() };
                let out = ctx.run(raw, |ctx| {
                    sh.tex.ensure(ctx, &proj);
                    map_ed.show(ctx, &mut proj, &mut sh);
                    s.show(ctx, &mut proj, &mut sh);
                });
                painter.load(&out.textures_delta);
                if k == 3 {
                    img = painter.paint(&ctx.tessellate(out.shapes, 1.0), w, h);
                }
            }
            let path = std::path::Path::new(dir).join(format!("ui_{name}.png"));
            if let Err(e) = editor::sprite_editor::save_png(&path, &img, 1) {
                println!("{e}");
                return 1;
            }
            println!("wrote {}", path.display());
        }
        0
    }

    pub fn ui_smoke() -> i32 {
        use editor::{screens_editor::ScreensEditor, story_editor::{StoryEditor, Sub}};
        use egui::{pos2, vec2, Event, Modifiers, PointerButton, RawInput, Rect};
        let ctx = egui::Context::default();
        let mut proj = sample::mossbrook();
        let mut sh = editor::Shared {
            advanced: true,
            js: true,
            tex: editor::TexCache::default(),
            audio: crate::audio::Audio::new(),
            dirty: false,
            status: None,
            goto: None,
            io_req: None,
            last_build: None,
            test_map: None,
            test_script: None,
            base_dir: std::env::temp_dir(),
            previews: Default::default(),
            pack_tex: None,
        };
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(1600.0, 1000.0));
        let mut frames = 0usize;
        fn frame(ctx: &egui::Context, proj: &mut Project, sh: &mut editor::Shared, screen: Rect, events: Vec<Event>, f: &mut dyn FnMut(&egui::Context, &mut Project, &mut editor::Shared)) {
            let raw = RawInput { screen_rect: Some(screen), events, ..Default::default() };
            let _ = ctx.run(raw, |ctx| {
                sh.tex.ensure(ctx, proj);
                f(ctx, proj, sh);
            });
        }
        macro_rules! fr {
            ($ev:expr, $f:expr) => {{
                frame(&ctx, &mut proj, &mut sh, screen, $ev, &mut $f);
                frames += 1;
            }};
        }
        let drag = |from: egui::Pos2, to: egui::Pos2| -> Vec<Vec<Event>> {
            let b = |pos, pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
            vec![
                vec![Event::PointerMoved(from)],
                vec![b(from, true)],
                vec![Event::PointerMoved(from + (to - from) * 0.5)],
                vec![Event::PointerMoved(to)],
                vec![b(to, false)],
                vec![],
            ]
        };
        let spots = [(pos2(800.0, 500.0), pos2(860.0, 420.0)), (pos2(700.0, 300.0), pos2(720.0, 650.0)), (pos2(950.0, 600.0), pos2(600.0, 600.0))];

        // Story: scenes (each step selected), with drags on the stage.
        let scenes_before = proj.scenes.clone();
        let screens_before = proj.screens.clone();
        let mut story = StoryEditor::default();
        for si in 0..proj.scenes.len() {
            story.select_scene(si);
            let n = proj.scenes[si].steps.len();
            for step in std::iter::once(None).chain((0..n).map(Some)) {
                story.step = step;
                for (a, b) in spots {
                    for ev in drag(a, b) {
                        fr!(ev, |ctx: &egui::Context, p: &mut Project, sh: &mut editor::Shared| story.show(ctx, p, sh));
                    }
                }
            }
        }
        let scenes_moved = proj.scenes != scenes_before;
        // A new scene, a new stage map, dialogs and events.
        story.new_scene(&mut proj, &mut sh);
        for _ in 0..3 {
            fr!(vec![], |ctx: &egui::Context, p: &mut Project, sh: &mut editor::Shared| story.show(ctx, p, sh));
        }
        for di in 0..proj.dialogs.len() {
            story.select_dialog(di);
            for _ in 0..3 {
                fr!(vec![], |ctx: &egui::Context, p: &mut Project, sh: &mut editor::Shared| story.show(ctx, p, sh));
            }
        }
        story.sub = Sub::Events;
        for ev in [None, Some("lever_pulled".to_string())] {
            story.event = ev;
            for _ in 0..3 {
                fr!(vec![], |ctx: &egui::Context, p: &mut Project, sh: &mut editor::Shared| story.show(ctx, p, sh));
            }
        }

        // Screens: every part selected, drags to move and resize.
        let mut scr = ScreensEditor::default();
        for ci in 0..proj.screens.len() {
            scr.select(ci);
            let ids: Vec<u32> = proj.screens[ci].elems.iter().map(|e| e.id).collect();
            for id in std::iter::once(None).chain(ids.into_iter().map(Some)) {
                scr.sel = id;
                for (a, b) in spots {
                    for ev in drag(a, b) {
                        fr!(ev, |ctx: &egui::Context, p: &mut Project, sh: &mut editor::Shared| scr.show(ctx, p, sh));
                    }
                }
            }
        }

        let screens_moved = proj.screens != screens_before;
        // Map editor: the Spots tool (click to add, drag) and an object with events.
        let mut map_ed = editor::map_editor::MapEditor::default();
        map_ed.cur = proj.map_index("Town").unwrap_or(0);
        map_ed.tool = editor::map_editor::Tool::Spots;
        let spots_before = proj.maps[map_ed.cur].spots.len();
        for (a, b) in spots {
            for ev in drag(a, b) {
                fr!(ev, |ctx: &egui::Context, p: &mut Project, sh: &mut editor::Shared| map_ed.show(ctx, p, sh));
            }
        }
        let spots_after = proj.maps[map_ed.cur].spots.len();
        let cur = map_ed.cur;
        let chest = proj.maps[cur].objects.iter().find(|o| o.name == "Secret Chest").map(|o| o.id).unwrap_or(0);
        map_ed.tool = editor::map_editor::Tool::Objects;
        map_ed.select_object(&proj, cur, chest);
        for _ in 0..3 {
            fr!(vec![], |ctx: &egui::Context, p: &mut Project, sh: &mut editor::Shared| map_ed.show(ctx, p, sh));
        }
        // The Height tool on the adventure's big overworld: drag a box to raise the ground.
        proj = sample_adv::adventure();
        sh.tex = editor::TexCache::default();
        map_ed.cur = proj.map_index("Saltmere").unwrap_or(0);
        map_ed.tool = editor::map_editor::Tool::Height;
        map_ed.hbrush = editor::map_editor::HBrush::Level(3);
        let heights_before = proj.maps[map_ed.cur].heights.clone();
        for _ in 0..2 {
            fr!(vec![], |ctx: &egui::Context, p: &mut Project, sh: &mut editor::Shared| map_ed.show(ctx, p, sh));
        }
        for ev in drag(pos2(760.0, 520.0), pos2(840.0, 580.0)) {
            fr!(ev, |ctx: &egui::Context, p: &mut Project, sh: &mut editor::Shared| map_ed.show(ctx, p, sh));
        }
        let heights_changed = proj.maps[map_ed.cur].heights != heights_before;
        let mut bad = 0;

        // The texture pack: pick a house and a crown, and put them on the map with one click each.
        let home = proj.maps[map_ed.cur].clone();
        map_ed.tool = editor::map_editor::Tool::Paint;
        map_ed.pack_view = true;
        for (piece, at) in [("Red Barn", pos2(820.0, 560.0)), ("Crown", pos2(700.0, 420.0)), ("Master Blacksmith", pos2(800.0, 340.0)), ("Bull Warrior", pos2(900.0, 340.0))] {
            map_ed.stamp = pack::get().find(piece);
            for ev in drag(at, at) {
                fr!(ev, |ctx: &egui::Context, p: &mut Project, sh: &mut editor::Shared| map_ed.show(ctx, p, sh));
            }
        }
        map_ed.stamp = None;
        let now = &proj.maps[map_ed.cur];
        let barn = now.decor.iter().filter(|&&t| t >= 0 && proj.tiles[t as usize].name.contains("Red Barn")).count();
        if barn < 20 || now.objects.len() < home.objects.len() + 1 || gear::find(&proj, "Crown").is_none() {
            println!("[ui] WRONG: the texture pack did not place a barn ({barn} squares) and a crown");
            bad += 1;
        }
        let who = |sprite: &str, does: &str| now.objects.iter().any(|o| o.sprite == sprite && o.behavior == does);
        if !who("Master Blacksmith", "talk") || !who("Bull Warrior", "enemy") {
            println!("[ui] WRONG: a person of the pack should talk and a monster should fight");
            for o in now.objects.iter().filter(|o| !home.objects.iter().any(|h| h.id == o.id)) {
                println!("     new: {} = {} ({}) at {},{}", o.name, o.sprite, o.behavior, o.x, o.y);
            }
            bad += 1;
        }
        // The Game tab: scroll all the way through it and click around, gear included.
        let mut game_ed = editor::game_settings::GameSettings::default();
        for k in 0..160 {
            let at = pos2(20.0 + (k * 37 % 560) as f32, 120.0 + (k * 83 % 800) as f32);
            let mut evs = vec![vec![Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, if k < 120 { -40.0 } else { 40.0 }), modifiers: Modifiers::NONE }]];
            evs.extend(drag(at, at));
            for ev in evs {
                fr!(ev, |ctx: &egui::Context, p: &mut Project, sh: &mut editor::Shared| game_ed.show(ctx, p, sh));
            }
        }
        // The Items tab: every item once, the shelf, and clicking around in all of it.
        let mut items_ed = editor::items_editor::ItemsEditor::default();
        let had = proj.items.len();
        for k in 0..260 {
            if k % 20 == 0 {
                items_ed.sel = Some(k / 20 * 3 % proj.items.len().max(1));
                items_ed.shelf = k % 60 == 40;
            }
            let at = pos2(20.0 + (k * 37 % 900) as f32, 20.0 + (k * 83 % 800) as f32);
            let mut evs = vec![vec![Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, if k % 20 < 12 { -60.0 } else { 60.0 }), modifiers: Modifiers::NONE }]];
            evs.extend(drag(at, at));
            evs.push(vec![Event::Text("a".into())]);
            for ev in evs {
                fr!(ev, |ctx: &egui::Context, p: &mut Project, sh: &mut editor::Shared| items_ed.show(ctx, p, sh));
            }
        }
        println!("[ui] Items tab: {had} items before clicking around, {} after", proj.items.len());
        if Project::from_json(&proj.to_json()).map(|p| p.items != proj.items).unwrap_or(true) {
            println!("[ui] WRONG: the items are not the same after saving and loading");
            bad += 1;
        }
        sh.io_req = None;
        sh.goto = None;
        proj = sample_adv::adventure();
        sh.tex = editor::TexCache::default();

        // Where a text was drawn in the last frame (to click on it).
        fn find_text(shapes: &[egui::epaint::ClippedShape], test: &dyn Fn(&str, egui::Color32) -> bool) -> Option<egui::Pos2> {
            fn look(s: &egui::Shape, test: &dyn Fn(&str, egui::Color32) -> bool) -> Option<egui::Pos2> {
                match s {
                    egui::Shape::Text(t) => {
                        let col = t.override_text_color.or(t.galley.job.sections.first().map(|s| s.format.color)).unwrap_or(t.fallback_color);
                        test(t.galley.text(), col).then(|| t.pos + t.galley.size() / 2.0)
                    }
                    egui::Shape::Vec(v) => v.iter().find_map(|s| look(s, test)),
                    _ => None,
                }
            }
            shapes.iter().find_map(|s| look(&s.shape, test).filter(|p| s.clip_rect.contains(*p)))
        }
        let mut show = |proj: &mut Project, sh: &mut editor::Shared, events: Vec<Event>, f: &mut dyn FnMut(&egui::Context, &mut Project, &mut editor::Shared)| {
            let raw = RawInput { screen_rect: Some(screen), events, ..Default::default() };
            frames += 1;
            ctx.run(raw, |ctx| {
                sh.tex.ensure(ctx, proj);
                f(ctx, proj, sh);
            })
            .shapes
        };
        let click = |p: egui::Pos2| drag(p, p);
        // The Scripts tab: every script of the adventure can be opened and read.
        use editor::script_editor::{ScriptEditor, ScriptRef};
        let mut scripts = ScriptEditor::default();
        let mut all = vec![ScriptRef::Player, ScriptRef::Game];
        for (mi, m) in proj.maps.iter().enumerate() {
            all.push(ScriptRef::Map(mi));
            let mut seen = std::collections::HashSet::new();
            all.extend(m.objects.iter().filter(|o| o.behavior != "none" && seen.insert((o.behavior.clone(), o.sprite.clone()))).map(|o| ScriptRef::Object(mi, o.id)));
        }
        let n_scripts = all.len();
        for r in all {
            scripts.sel = r;
            for _ in 0..2 {
                show(&mut proj, &mut sh, vec![], &mut |ctx, p, sh| scripts.show(ctx, p, sh));
            }
            if scripts.sel != r {
                println!("[ui] the Scripts tab could not open {r:?}");
                bad += 1;
            }
        }
        // Press "Change this code" for the player and for all slimes.
        let wi = proj.map_index("Saltmere").unwrap_or(0);
        let slime = proj.maps[wi].objects.iter().find(|o| o.sprite == "Slime").map(|o| o.id).unwrap_or(0);
        for (r, button) in [(ScriptRef::Player, "✏ Change this code"), (ScriptRef::Object(wi, slime), "✏ Change this code")] {
            scripts.sel = r;
            let mut shapes = vec![];
            for _ in 0..3 {
                shapes = show(&mut proj, &mut sh, vec![], &mut |ctx, p, sh| scripts.show(ctx, p, sh));
            }
            match find_text(&shapes, &|t, _| t.starts_with(button)) {
                Some(p) => {
                    for ev in click(p) {
                        show(&mut proj, &mut sh, ev, &mut |ctx, p, sh| scripts.show(ctx, p, sh));
                    }
                }
                None => {
                    println!("[ui] no button \"{button}\" for {r:?}");
                    bad += 1;
                }
            }
        }
        let slimes: Vec<bool> = proj.maps.iter().flat_map(|m| m.objects.iter()).filter(|o| o.sprite == "Slime" && o.behavior == "enemy").map(|o| !o.script.is_empty()).collect();
        if proj.player_script.trim() != actions::PLAYER.trim() || slimes.len() < 2 || !slimes.iter().all(|s| *s) {
            println!("[ui] \"Change this code\" did not make the code yours (player {}, slimes {slimes:?})", proj.player_script.len());
            bad += 1;
        }
        // Type in the text of an item: the item changes. A mistake at the top changes nothing,
        // and what was typed stays there. A change in a form shows up in the text.
        {
            let i = items::add_from_pack(&mut proj, "Spear").unwrap_or(0);
            scripts.sel = ScriptRef::Item(i);
            let key = |key, modifiers| Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers };
            let mut say = |ok: bool, what: String| {
                if !ok {
                    println!("[ui] typing in a script: {what}");
                    bad += 1;
                }
            };
            let mut write = |scripts: &mut ScriptEditor, proj: &mut Project, sh: &mut editor::Shared, text: &str| {
                let mut shapes = vec![];
                for _ in 0..3 {
                    shapes = show(proj, sh, vec![], &mut |ctx, p, sh| scripts.show(ctx, p, sh));
                }
                if let Some(at) = find_text(&shapes, &|t, _| t.starts_with("type:") && t.contains('\n')) {
                    for ev in click(at) {
                        show(proj, sh, ev, &mut |ctx, p, sh| scripts.show(ctx, p, sh));
                    }
                }
                show(proj, sh, vec![key(egui::Key::A, Modifiers::COMMAND), Event::Text(text.into())], &mut |ctx, p, sh| scripts.show(ctx, p, sh));
                show(proj, sh, vec![], &mut |ctx, p, sh| scripts.show(ctx, p, sh))
            };
            write(&mut scripts, &mut proj, &mut sh, "type: \"weapon\"\ndamage: 9\neffect: { poison: 4 }\n\ngot() {\n  say(\"Ha!\")\n}\n");
            let it = &proj.items[i];
            say(it.damage() == 9 && it.effect == "poison 4" && it.script.contains("Ha!"), format!("the item has what was typed ({}, {}, {:?})", it.damage(), it.effect, it.script));
            let shapes = write(&mut scripts, &mut proj, &mut sh, "type: \"weapon\"\ndamge: 5\n");
            say(proj.items[i].damage() == 9 && proj.items[i].script.contains("Ha!"), "a mistake changes nothing".into());
            say(find_text(&shapes, &|t, _| t.contains("damge: 5")).is_some() && find_text(&shapes, &|t, _| t.contains("line 2") && t.contains("\"damage\"")).is_some(), "the mistake is explained, and the text stays".into());
            proj.items[i].price = 1234;
            for _ in 0..2 {
                let shapes = show(&mut proj, &mut sh, vec![], &mut |ctx, p, sh| scripts.show(ctx, p, sh));
                say(find_text(&shapes, &|t, _| t.contains("price: 1234")).is_some(), "a new price in the Items tab is in the text".into());
            }
        }
        // The same item with blocks: one from the toolbox, a number changed, one thrown away.
        {
            fn places(shapes: &[egui::epaint::ClippedShape], what: &str) -> Vec<egui::Pos2> {
                fn look(s: &egui::Shape, what: &str, out: &mut Vec<egui::Pos2>) {
                    match s {
                        egui::Shape::Text(t) if t.galley.text().trim() == what => out.push(t.pos + t.galley.size() / 2.0),
                        egui::Shape::Vec(v) => v.iter().for_each(|s| look(s, what, out)),
                        _ => {}
                    }
                }
                let mut all = vec![];
                for s in shapes {
                    let mut v = vec![];
                    look(&s.shape, what, &mut v);
                    all.extend(v.into_iter().filter(|p| s.clip_rect.contains(*p)));
                }
                all
            }
            sh.js = false;
            let i = items::index(&proj, "Spear").unwrap_or(0);
            scripts.sel = ScriptRef::Item(i);
            let mut say = |ok: bool, what: String| {
                if !ok {
                    println!("[ui] blocks: {what}");
                    bad += 1;
                }
            };
            let mut look = |scripts: &mut ScriptEditor, proj: &mut Project, sh: &mut editor::Shared, evs: Vec<Vec<Event>>| {
                let mut shapes = vec![];
                for ev in evs.into_iter().chain([vec![], vec![], vec![]]) {
                    shapes = show(proj, sh, ev, &mut |ctx, p, sh| scripts.show(ctx, p, sh));
                }
                shapes
            };
            let shapes = look(&mut scripts, &mut proj, &mut sh, vec![]);
            let (ha, tool) = (places(&shapes, "Ha!"), places(&shapes, "The player gets"));
            say(ha.len() == 1 && tool.len() == 1, format!("the block with \"Ha!\" ({ha:?}) and the block to take ({tool:?})"));
            if let (Some(h), Some(t)) = (ha.first(), tool.first()) {
                let shapes = look(&mut scripts, &mut proj, &mut sh, drag(*t, *h + vec2(0.0, 18.0)));
                let now = proj.items[i].script.clone();
                say(now.contains("say(\"Ha!\")") && now.find("player.give(").is_some_and(|g| g > now.find("say(").unwrap_or(0)), format!("dragged into the script, below the first: {now:?}"));
                // the number of what it gives: click it, type 5
                let mine = places(&shapes, "The player gets").into_iter().find(|p| (p.x - h.x).abs() < 200.0 && *p != *t);
                let n = mine.and_then(|m| places(&shapes, "1").into_iter().find(|p| p.x > m.x && p.x < m.x + 160.0 && (p.y - m.y).abs() < 12.0));
                say(n.is_some(), format!("the number in the new block ({mine:?})"));
                if let (Some(m), Some(n)) = (mine, n) {
                    let key = |key, modifiers| Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers };
                    look(&mut scripts, &mut proj, &mut sh, click(n));
                    look(&mut scripts, &mut proj, &mut sh, vec![vec![key(egui::Key::A, Modifiers::COMMAND), Event::Text("5".into())], vec![key(egui::Key::Enter, Modifiers::NONE)]]);
                    let now = proj.items[i].script.clone();
                    say(now.contains(", 5)"), format!("the number is 5 now: {now:?}"));
                    // back into the toolbox: gone
                    look(&mut scripts, &mut proj, &mut sh, drag(m, *t + vec2(0.0, 60.0)));
                    let now = proj.items[i].script.clone();
                    say(now.contains("Ha!") && !now.contains("give"), format!("thrown away: {now:?}"));
                }
            }
            // Looking at scripts as blocks changes none of them.
            for game in [sample_adv::adventure(), sample_winter::winter()] {
                proj = game;
                sh.tex = editor::TexCache::default();
                let before = proj.to_json();
                let mut all = vec![ScriptRef::Player, ScriptRef::Game];
                all.extend((0..proj.items.len()).map(ScriptRef::Item));
                for (mi, m) in proj.maps.iter().enumerate() {
                    all.push(ScriptRef::Map(mi));
                    let mut seen = std::collections::HashSet::new();
                    all.extend(m.objects.iter().filter(|o| o.behavior != "none" && seen.insert((o.behavior.clone(), o.sprite.clone()))).map(|o| ScriptRef::Object(mi, o.id)));
                }
                for r in all {
                    scripts.sel = r;
                    look(&mut scripts, &mut proj, &mut sh, vec![]);
                }
                say(proj.to_json() == before, format!("looking at the blocks of {} changed the game", proj.settings.title));
            }
            sh.js = true;
            proj = sample_adv::adventure();
            sh.tex = editor::TexCache::default();
        }
        // The Map tab: drag the ⚡ of a monster onto a door, then choose "opens".
        let mut p2 = fight_project(true, &[("enemy", "Slime", 3, 5, &[]), ("shutter", "Gate", 10, 2, &[])]);
        for o in &mut p2.maps[0].objects {
            o.sprite.clear();
        }
        sh.tex = editor::TexCache::default();
        let mut map_ed = editor::map_editor::MapEditor::default();
        map_ed.show_links = true;
        let ids: Vec<u32> = p2.maps[0].objects.iter().map(|o| o.id).collect();
        map_ed.tool = editor::map_editor::Tool::Objects;
        let mut shapes = vec![];
        for k in 0..4 {
            if k == 1 {
                map_ed.select_object(&p2, 0, ids[0]);
            }
            shapes = show(&mut p2, &mut sh, vec![], &mut |ctx, p, sh| map_ed.show(ctx, p, sh));
        }
        let bolt = find_text(&shapes, &|t, c| t == "⚡" && c == egui::Color32::from_rgb(255, 235, 120));
        let door = find_text(&shapes, &|t, c| t == "⬛" && c == egui::Color32::WHITE);
        if let (Some(a), Some(b)) = (bolt, door) {
            for ev in drag(a, b) {
                shapes = show(&mut p2, &mut sh, ev, &mut |ctx, p, sh| map_ed.show(ctx, p, sh));
            }
            for _ in 0..3 {
                shapes = show(&mut p2, &mut sh, vec![], &mut |ctx, p, sh| map_ed.show(ctx, p, sh));
            }
            if let Some(c) = find_text(&shapes, &|t, _| t == "🚪 Gate opens") {
                for ev in click(c) {
                    show(&mut p2, &mut sh, ev, &mut |ctx, p, sh| map_ed.show(ctx, p, sh));
                }
            }
        }
        let (slime, gate) = (&p2.maps[0].objects[0], &p2.maps[0].objects[1]);
        if slime.fires != "Slime beaten" || gate.param("event") != "Slime beaten" || (slime.x, slime.y) != (3, 5) {
            println!("[ui] dragging the ⚡ onto a door did not link them: bolt {bolt:?}, door {door:?}, menu {:?}, fires {:?}, door event {:?}", map_ed.link_menu, slime.fires, gate.param("event"));
            bad += 1;
        }
        if !heights_changed {
            println!("[ui] the Height tool changed nothing on the adventure overworld");
            bad += 1;
        }
        if !scenes_moved || !screens_moved {
            println!("[ui] dragging changed nothing: scenes {scenes_moved}, screens {screens_moved}");
            bad += 1;
        }
        if spots_after <= spots_before {
            println!("[ui] the Spots tool did not add a spot ({spots_before} -> {spots_after})");
            bad += 1;
        }
        // The texture sheet window: drag a box, click a square, cut all, add tiles.
        {
            use editor::sheet_slicer::SheetSlicer;
            let (sheet, tiles) = test_sheet(&sample::mossbrook(), 6, 0, 0, 0);
            let mut p3 = sample::empty_project("Sheet");
            p3.tiles.truncate(1);
            p3.tiles[0].frames = vec![project::Img::filled(16, 16, 0x010203ff)];
            sh.tex = editor::TexCache::default();
            let mut s = SheetSlicer::new(sheet.clone(), std::path::Path::new("Sheet.png"));
            let mut shapes = vec![];
            for _ in 0..3 {
                shapes = show(&mut p3, &mut sh, vec![], &mut |ctx, p, sh| {
                    s.show(ctx, p, sh);
                });
            }
            // Where the sheet is drawn: the biggest picture on the screen.
            fn pictures(s: &egui::Shape, out: &mut Vec<Rect>) {
                match s {
                    egui::Shape::Mesh(m) if m.texture_id != egui::TextureId::default() => out.push(m.calc_bounds()),
                    egui::Shape::Rect(r) if r.fill_texture_id != egui::TextureId::default() => out.push(r.rect),
                    egui::Shape::Vec(v) => v.iter().for_each(|s| pictures(s, out)),
                    _ => {}
                }
            }
            let mut all = vec![];
            shapes.iter().for_each(|s| pictures(&s.shape, &mut all));
            let at = all.into_iter().max_by(|a, b| a.area().total_cmp(&b.area())).unwrap_or(Rect::NOTHING);
            let z = at.width() / sheet.w as f32;
            let px = |x: f32, y: f32| at.min + vec2(x, y) * z;
            let mut play = |s: &mut SheetSlicer, p3: &mut Project, evs: Vec<Vec<Event>>| {
                let mut last = vec![];
                for ev in evs {
                    last = show(p3, &mut sh, ev, &mut |ctx, p, sh| {
                        s.take_keys(ctx);
                        s.show(ctx, p, sh);
                    });
                }
                last
            };
            play(&mut s, &mut p3, drag(px(4.0, 4.0), px(28.0, 12.0)));
            play(&mut s, &mut p3, click(px(40.0, 24.0)));
            let boxes: Vec<_> = s.pieces.iter().map(|a| (a.x, a.y, a.w, a.h)).collect();
            if boxes != [(0, 0, 32, 16), (32, 16, 16, 16)] {
                println!("[ui] texture sheet: dragging and clicking made {boxes:?} (sheet drawn at {at:?}, zoom {z})");
                bad += 1;
            }
            // Pull the corner of the selected piece, then delete it with the keyboard.
            play(&mut s, &mut p3, drag(px(48.0, 32.0), px(60.0, 40.0)));
            let grown = s.pieces.get(1).map(|a| (a.x, a.y, a.w, a.h));
            let key = |k| vec![Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }];
            play(&mut s, &mut p3, vec![key(egui::Key::Delete), vec![]]);
            if grown != Some((32, 16, 32, 32)) || s.pieces.len() != 1 {
                println!("[ui] texture sheet: corner {grown:?}, {} pieces after Delete", s.pieces.len());
                bad += 1;
            }
            for button in ["# Cut all", "⬛ Tiles"] {
                let shapes = play(&mut s, &mut p3, vec![vec![], vec![]]);
                match find_text(&shapes, &|t, _| t == button) {
                    Some(b) => {
                        play(&mut s, &mut p3, click(b));
                    }
                    None => println!("[ui] texture sheet: no button {button}"),
                }
            }
            if p3.tiles.iter().skip(1).map(|t| t.img().clone()).collect::<Vec<_>>() != tiles {
                println!("[ui] texture sheet: {} tiles from {} textures", p3.tiles.len() - 1, tiles.len());
                bad += 1;
            }
            // On a trackpad two fingers move the sheet and a pinch zooms. Then a box drawn there is still right.
            let wheel = |d| Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: d, modifiers: Modifiers::NONE };
            play(&mut s, &mut p3, vec![vec![Event::PointerMoved(at.center())], vec![wheel(vec2(30.0, -20.0))], vec![]]);
            s.pieces.clear();
            s.sel.clear();
            s.tool = editor::sheet_slicer::CutTool::Cut;
            play(&mut s, &mut p3, click(px(40.0, 24.0) + vec2(30.0, -20.0)));
            if s.pieces.first().map(|a| (a.x, a.y)) != Some((32, 16)) {
                println!("[ui] texture sheet: after moving the view a click made {:?}", s.pieces);
                bad += 1;
            }
        }
        // The project must still save and load after all that dragging.
        if let Err(e) = Project::from_json(&proj.to_json()) {
            println!("[ui] project broken after editing: {e}");
            bad += 1;
        }
        println!("[ui] {frames} editor frames ran: Story (scenes, dialogs, events), Screens, Map spots and events, Height tool on the adventure, {n_scripts} scripts, dragging a link, cutting a texture sheet");
        if bad == 0 {
            println!("UI SMOKE OK");
            0
        } else {
            1
        }
    }

    /// Snowlight Eve: everything stands where it can be reached, and the whole story can be played.
    fn winter_tests() -> usize {
        let mut bad = 0;
        let mut check = |ok: bool, what: &str| {
            if !ok {
                println!("[winter] FAILED: {what}");
                bad += 1;
            }
        };
        let proj = maybe_blocks(sample_winter::winter());
        check(check_scripts(&proj, "winter") == 0, "all scripts compile");
        let at = |n: &str| proj.map_index(n).unwrap_or_else(|| panic!("no map {n}"));
        for m in &proj.maps {
            for o in &m.objects {
                let decoration = o.sprite.is_empty() || o.sprite.starts_with("Dark Tree") || o.sprite.starts_with("Great Snowlight");
                if !decoration && (proj.cell_solid(m, o.x, o.y) || m.is_hole(o.x, o.y)) {
                    check(false, &format!("{} on {} stands in a wall at {},{}", o.name, m.name, o.x, o.y));
                }
                if !o.sprite.is_empty() && proj.sprite_index(&o.sprite).is_none() {
                    check(false, &format!("{} on {} has a look that exists ({})", o.name, m.name, o.sprite));
                }
                if m.objects.iter().any(|b| b.id != o.id && (b.x, b.y) == (o.x, o.y) && b.show_when == o.show_when && b.hide_when == o.hide_when) {
                    check(false, &format!("{} on {} has the square {},{} for itself", o.name, m.name, o.x, o.y));
                }
                if o.behavior == "door" {
                    let get = |k: &str| o.params.get(k).cloned().unwrap_or_default();
                    let (tx, ty) = (get("x").parse().unwrap_or(-1), get("y").parse().unwrap_or(-1));
                    let t = &proj.maps[at(&get("map"))];
                    let taken = t.objects.iter().any(|b| b.solid && (b.x, b.y) == (tx, ty));
                    check(t.inside(tx, ty) && !proj.cell_solid(t, tx, ty) && !taken, &format!("the door on {} at {},{} leads to free ground ({} {tx},{ty})", m.name, o.x, o.y, t.name));
                    check(!t.objects.iter().any(|b| b.behavior == "door" && (b.x, b.y) == (tx, ty)), &format!("the door on {} at {},{} doesn't lead onto a door", m.name, o.x, o.y));
                }
            }
        }
        // What is in the way: `open` are the events and things that happened already.
        let reached = |map: &str, start: (i32, i32), open: &[&str]| {
            let m = &proj.maps[at(map)];
            let blocks = |o: &project::Object| -> bool {
                if o.hidden || !o.show_when.is_empty() || !o.solid || matches!(o.behavior.as_str(), "enemy" | "door") {
                    return false;
                }
                match o.behavior.as_str() {
                    "bush" => !open.contains(&"sword"),
                    "pot" => false,
                    "locked" => !open.contains(&"key"),
                    "shutter" => o.params.get("event").is_some_and(|e| !e.is_empty() && !open.contains(&e.as_str())),
                    _ => o.hide_when.is_empty() || !open.contains(&o.hide_when.as_str()),
                }
            };
            reach(&proj, m, start, &blocks, false)
        };
        type Cells = std::collections::HashSet<(i32, i32)>;
        let near = |r: &Cells, x: i32, y: i32| [(0, 0), (0, 1), (0, -1), (1, 0), (-1, 0)].iter().any(|(dx, dy)| r.contains(&(x + dx, y + dy)));
        // Everything there is to do on a map can be reached in the end.
        let all = ["sword", "key", "wood open", "castle open", "lever thrown"];
        for (map, start) in [
            ("Holly's House", (4, 7)),
            ("Bakery", (4, 7)),
            ("Carol's House", (4, 7)),
            ("Toy Workshop", (6, 8)),
            ("Igloo", (4, 7)),
            ("Witch's Kitchen", (6, 8)),
            ("Pinebell", (6, 14)),
            ("Gingerbread Wood", (38, 14)),
            ("Frozen Lake", (1, 13)),
            ("Castle Road", (12, 34)),
            ("Ice Castle", (14, 25)),
        ] {
            let r = reached(map, start, &all);
            let m = &proj.maps[at(map)];
            let mut names = vec![];
            for o in m.objects.iter().filter(|o| o.show_when.is_empty() && o.behavior != "none" && o.behavior != "switch") {
                // over a counter
                let counter = o.name == "Pim" && near(&r, o.x, o.y + 2);
                if !near(&r, o.x, o.y) && !counter {
                    names.push(format!("{} at {},{}", o.name, o.x, o.y));
                }
            }
            check(names.is_empty(), &format!("{map}: can't be reached: {}", names.join("; ")));
        }
        let r = reached("Pinebell", (6, 14), &[]);
        check(near(&r, 3, 17) && !r.contains(&(1, 17)), "the guard keeps you out of the wood without a sword");
        check(near(&r, 34, 27) && near(&r, 43, 17) && near(&r, 22, 0), "the workshop, the lake and the castle road are open");
        check(reached("Pinebell", (6, 14), &["wood open"]).contains(&(1, 17)), "with the sword the guard lets you through");
        let r = reached("Gingerbread Wood", (38, 14), &[]);
        check(!near(&r, 7, 9), "bushes have to be cut on the way to the witch");
        let r = reached("Castle Road", (12, 34), &[]);
        check(near(&r, 12, 12) && !near(&r, 12, 11), "the gate of the castle is frozen");
        let r = reached("Ice Castle", (14, 25), &[]);
        check(near(&r, 4, 12) && near(&r, 4, 3) && !r.contains(&(15, 7)), "the key can be found; the hall is locked");
        check(!near(&r, 27, 22) && !near(&r, 27, 11), "the lever is too far away");
        check(reached("Ice Castle", (14, 25), &["key"]).contains(&(14, 5)), "the key opens the hall of the General");

        // Play it: the opening, then Holly wakes up and can walk.
        let a = Input { a: true, ..Default::default() };
        let press = |g: &mut Game, frames: usize| {
            for f in 0..frames {
                g.update(1.0 / 60.0, if f % 12 == 0 { a } else { Input::default() });
            }
        };
        let calm = |g: &mut Game, frames: usize| {
            for _ in 0..frames {
                g.update(1.0 / 60.0, Input::default());
            }
        };
        let mut p2 = proj.clone();
        p2.settings.title_screen = false;
        let mut g = Game::new(Rc::new(p2), None, None);
        press(&mut g, 3600);
        calm(&mut g, 120);
        check(g.world.borrow().cur_map().name == "Holly's House", "after the opening you are at home");
        let before = g.world.borrow().player.fy;
        for _ in 0..30 {
            g.update(1.0 / 60.0, Input { down: true, ..Default::default() });
        }
        check((g.world.borrow().player.fy - before).abs() > 4.0, "after the opening you can walk");
        check(errors(&g, "winter") == 0, "no script errors in the opening");

        // The rest starts in the middle: no opening.
        let mut p3 = proj.clone();
        p3.settings.intro_scene.clear();
        p3.game_script.clear();
        // Only the bosses: the others would push the hero around while the test stands still.
        for m in &mut p3.maps {
            for o in m.objects.iter_mut().filter(|o| o.behavior == "enemy" && !o.params.get("once").is_some_and(|v| v == "true")) {
                o.show_when = "never".into(); // still there for spawn()
            }
        }
        let p3 = Rc::new(p3);
        let start = |map: &str, x: i32, y: i32| Game::new(p3.clone(), None, Some((at(map), x, y)));
        // Talk to somebody until they have nothing more to say.
        let talk = |g: &mut Game, name: &str| {
            let i = g.world.borrow().actor_by_name(name).unwrap_or_else(|| panic!("nobody is called {name}"));
            g.host.run_event(i, "interact", true);
            press(g, 1500);
            calm(g, 60);
        };
        let has = |g: &Game, n: &str| g.world.borrow().count(n) > 0;
        let happened = |g: &Game, e: &str| g.world.borrow().events.contains(e);
        let run = |g: &mut Game, code: &str| {
            g.host.run_code(code, "test");
            press(g, 400);
            calm(g, 30);
        };

        let mut g = start("Toy Workshop", 7, 6);
        run(&mut g, "player.maxHealth = 80; player.heal()"); // the test stands around a lot
        talk(&mut g, "Nib");
        check(has(&g, "Candy Cane Sword") && has(&g, "Round Present") && g.world.borrow().wearing("Candy Cane Sword"), "Nib gives the sword and the presents");
        run(&mut g, "go(\"Pinebell\", 26, 24)");
        talk(&mut g, "Tilly");
        talk(&mut g, "Tilly");
        check(has(&g, "Snowball") && !has(&g, "Red Present"), "Tilly gets her present and gives snowballs");
        let gold = g.world.borrow().count("Gold");
        g.world.borrow_mut().choose_item("Snowball");
        calm(&mut g, 10);
        {
            let mut w = g.world.borrow_mut();
            check(w.wearing("Snowball"), "snowballs are held like a sword");
            w.player.place(23, 22);
            let t = w.actor_by_name("Tilly").unwrap();
            w.actors[t].place(27, 22);
            w.player.facing = project::Dir::Right;
        }
        g.update(1.0 / 60.0, a);
        calm(&mut g, 60);
        press(&mut g, 300);
        check(g.world.borrow().count("Gold") == gold + 10, "a snowball on Tilly's nose");
        g.world.borrow_mut().choose_item("Candy Cane Sword");
        talk(&mut g, "Guard");
        check(happened(&g, "wood open"), "the guard lets you into the wood");
        run(&mut g, "give(\"Candy Cane\", 1, true)");
        talk(&mut g, "Juniper");
        check(has(&g, "Sleigh Bell"), "Juniper gives a bell for a candy cane");
        run(&mut g, "go(\"Carol's House\", 4, 6)");
        talk(&mut g, "Carol");
        run(&mut g, "go(\"Frozen Lake\", 20, 15)");
        talk(&mut g, "Finn");
        check(has(&g, "Ice Skates") && g.world.borrow().walk_speed() > 6.0, "Finn's skates make you faster");
        talk(&mut g, "Barnaby");
        check(happened(&g, "snowman met") && !has(&g, "Gold Star Light"), "the snowman says what he needs");
        run(&mut g, "go(\"Holly's House\", 4, 6)");
        talk(&mut g, "Granny");
        talk(&mut g, "Granny");
        check(has(&g, "Wool Scarf"), "Granny knits a scarf");
        run(&mut g, "give(\"Top Hat\", 1, true); give(\"Coal Lump\", 1, true); go(\"Frozen Lake\", 20, 15)");
        talk(&mut g, "Barnaby");
        check(has(&g, "Gold Star Light") && has(&g, "Snow Globe") && !has(&g, "Top Hat"), "the snowman is whole and gives the gold star");
        // The boss leaves the red star; the snow globe holds it still.
        let beat = |g: &mut Game, name: &str| {
            calm(g, 60);
            press(g, 400);
            g.world.borrow_mut().choose_item("Snow Globe");
            calm(g, 10);
            let Some(i) = g.world.borrow().actor_by_name(name) else {
                let w = g.world.borrow();
                println!("[winter] {name} is not here: on {} at {:?}, health {}", w.cur_map().name, w.player_tile(), w.hp);
                return false;
            };
            let frozen = g.world.borrow().actors[i].frozen > 1.0;
            for _ in 0..6 {
                {
                    let mut w = g.world.borrow_mut();
                    if w.actors[i].dead {
                        break;
                    }
                    w.actors[i].hp = 1;
                    let (x, y, fx, fy) = (w.actors[i].x, w.actors[i].y, w.actors[i].fx, w.actors[i].fy);
                    w.player.place(x, y + 1);
                    (w.player.fx, w.player.fy) = (fx, fy + 14.0); // right below it
                    w.player.facing = project::Dir::Up;
                }
                g.update(1.0 / 60.0, a);
                calm(g, 30);
            }
            calm(g, 40);
            let drop = g.world.borrow().drop_at();
            if let Some(d) = drop {
                let mut w = g.world.borrow_mut();
                w.player.place((d.0 / 16.0) as i32, (d.1 / 16.0) as i32);
                (w.player.fx, w.player.fy) = (d.0 - 8.0, d.1 - 11.0);
            }
            calm(g, 60);
            press(g, 300);
            if drop.is_none() {
                let w = g.world.borrow();
                println!("[winter] {name} left nothing: {} at {:?}, health {}, monster health {:?}", w.cur_map().name, w.player_tile(), w.hp, w.actors.get(i).map(|a| (a.obj.name.clone(), a.hp)));
            }
            frozen
        };
        run(&mut g, "go(\"Witch's Kitchen\", 6, 6)");
        check(beat(&mut g, "Candy Witch"), "the snow globe freezes the witch");
        check(has(&g, "Red Star Light") && happened(&g, "witch beaten"), "the witch leaves the red star");
        run(&mut g, "go(\"Castle Road\", 12, 13)");
        talk(&mut g, "Ice Gate");
        check(happened(&g, "castle open"), "two star lights melt the gate");
        run(&mut g, "go(\"Ice Castle\", 23, 22)");
        g.world.borrow_mut().choose_item("Snowball");
        calm(&mut g, 10);
        g.world.borrow_mut().player.facing = project::Dir::Right;
        g.update(1.0 / 60.0, a);
        calm(&mut g, 60);
        press(&mut g, 120);
        check(happened(&g, "lever thrown"), "a snowball hits the lever behind the gap");
        g.world.borrow_mut().choose_item("Candy Cane Sword");
        run(&mut g, "player.heal(); go(\"Ice Castle\", 15, 6)");
        beat(&mut g, "Nutcracker General");
        check(has(&g, "Blue Star Light"), "the General leaves the blue star");
        g.world.borrow_mut().choose_item("Sleigh Bell");
        press(&mut g, 400);
        check(g.world.borrow().cur_map().name == "Pinebell", "the bell brings you home");
        talk(&mut g, "Father Winter");
        let tree = g.world.borrow().actor_by_name("Great Tree").unwrap();
        g.host.run_event(tree, "interact", true);
        let mut end = false;
        for f in 0..3000 {
            g.update(1.0 / 60.0, if f % 12 == 0 { a } else { Input::default() });
            end |= g.world.borrow().ended.is_some();
            if end {
                break;
            }
        }
        check(happened(&g, "tree lit") && end, "the tree shines again: the end");
        check(g.world.borrow().light == crate::anim::Light::Night && g.world.borrow().actor_by_name("Shining Tree").is_some_and(|i| g.world.borrow().actors[i].visible), "the shining tree is there");
        g.render();
        check(errors(&g, "winter") == 0, "no script errors in the whole story");
        bad += play_all(&proj, "winter", 600);
        if bad == 0 {
            let lines: usize = proj.maps.iter().flat_map(|m| m.objects.iter().map(|o| o.script.lines().count()).chain([m.script.lines().count()])).sum::<usize>() + proj.items.iter().map(|i| i.script.lines().count()).sum::<usize>();
            println!("[winter] Snowlight Eve: {} maps, {} items, {} people and things, {lines} lines of script; played from the storm to the shining tree OK", proj.maps.len(), proj.items.len(), proj.maps.iter().map(|m| m.objects.len()).sum::<usize>());
        }
        bad
    }

    /// Items with scripts, easy functions, animation and the sky.
    fn item_tests() -> usize {
        let mut bad = 0;
        let mut check = |ok: bool, what: &str| {
            if !ok {
                println!("[items] WRONG: {what}");
                bad += 1;
            }
        };
        let run = |g: &mut Game, input: Input, frames: usize| {
            g.update(1.0 / 60.0, input);
            for _ in 0..frames {
                g.update(1.0 / 60.0, Input::default());
            }
        };
        let z = Input { a: true, ..Default::default() };
        let v = Input { v: true, ..Default::default() };
        let game = |p: &Project| {
            let g = Game::new(Rc::new(p.clone()), None, Some((0, 5, 4)));
            g.world.borrow_mut().player.facing = project::Dir::Right;
            g
        };
        let num = |g: &Game, k: &str| match g.world.borrow().vars.get(k) {
            Some(crate::game::Var::Num(n)) => *n as i32,
            _ => 0,
        };
        // An old project: gear becomes items, everything that is used is in the list.
        let mut p = fight_project(true, &[("chest", "Box", 8, 4, &[("item", "Blue Gem")])]);
        p.settings.start_items = vec![project::ItemStack { name: "Apple".into(), count: 3 }];
        let mut json: serde_json::Value = serde_json::from_str(&p.to_json()).unwrap();
        json["version"] = 3.into();
        json.as_object_mut().unwrap().remove("items");
        json["gear"] = serde_json::json!([{"item": "Old Axe", "slot": "weapon", "look": "Hero", "power": 2}, {"item": "Old Hat", "slot": "head", "look": "", "power": 7}]);
        let old = Project::from_json(&json.to_string()).unwrap();
        let is = |n: &str, k: items::Kind, pow: i32| items::find(&old, n).is_some_and(|i| i.kind == k && i.power == pow);
        check(is("Old Axe", items::Kind::Weapon, 2) && is("Old Hat", items::Kind::Head, 7), "gear of an old project becomes items");
        check(is("Blue Gem", items::Kind::Thing, 0) && is("Apple", items::Kind::Thing, 0) && old.gear.is_empty(), "items that are used somewhere are in the list, and stay plain things");
        check(!old.to_json().contains("\"gear\""), "the old list is not saved any more");

        // got() runs when the player gets it, interact() from the menu and with V; plain lines work, too.
        let mut p = fight_project(true, &[]);
        let add = |p: &mut Project, name: &str, kind: items::Kind, power: i32, script: &str| {
            p.items.push(items::Item { name: name.into(), kind, power, script: script.into(), ..Default::default() });
        };
        add(&mut p, "Amulet", items::Kind::Thing, 0, "add(\"got it\")\nsay(\"Warm!\")");
        add(&mut p, "Flute", items::Kind::Tool, 0, "// a song\nadd(\"songs\")");
        add(&mut p, "Pie", items::Kind::Food, 3, "");
        add(&mut p, "Map", items::Kind::Thing, 0, "got() {\n  add(item.name)\n}\ninteract() {\n  add(\"looked\")\n}");
        add(&mut p, "Cap", items::Kind::Head, 9, "");
        let mut g = game(&p);
        g.host.run_code("give(\"Amulet\", 1, true)", "test");
        run(&mut g, Input::default(), 30);
        check(num(&g, "got it") == 1 && g.world.borrow().dialog.is_some(), "an item with plain lines: they run when the player gets it");
        run(&mut g, z, 60);
        run(&mut g, z, 60);
        g.host.run_code("give(\"Map\", 1, true)\ngive(\"Flute\", 1, true)\ngive(\"Pie\", 2, true)\ngive(\"Cap\", 1, true)", "test");
        run(&mut g, Input::default(), 20);
        check(num(&g, "Map") == 1 && num(&g, "songs") == 0, "got() knows its item, a tool waits until it is used");
        g.world.borrow_mut().choose_item("Flute");
        run(&mut g, Input::default(), 10);
        run(&mut g, v, 10);
        run(&mut g, v, 10);
        check(num(&g, "songs") == 3, &format!("a tool from the menu, then two times with V ({})", num(&g, "songs")));
        g.world.borrow_mut().choose_item("Map");
        run(&mut g, Input::default(), 10);
        check(num(&g, "looked") == 1 && g.world.borrow().handy == "Map", "a thing with its own interact() can be used");
        g.world.borrow_mut().choose_item("Pie");
        run(&mut g, Input::default(), 10);
        check(g.world.borrow().count("Pie") == 2, "food is not eaten when nothing hurts");
        run(&mut g, z, 60);
        run(&mut g, z, 60);
        g.world.borrow_mut().set_hp(1);
        check(g.world.borrow_mut().choose_item("Pie"), "food keeps the menu open");
        run(&mut g, Input::default(), 10);
        check(g.world.borrow().hp == 4 && g.world.borrow().count("Pie") == 1, "food heals and is used up");
        check(g.world.borrow().wearing("Cap") && g.world.borrow().armor() == 9, "a hat goes on");
        g.world.borrow_mut().choose_item("Cap");
        run(&mut g, Input::default(), 10);
        check(!g.world.borrow().wearing("Cap"), "and off");
        check(errors(&g, "items") == 0, "no errors with items");

        // Weapons: every style beats a monster next to the player, a throw reaches far, hit() is about the monster.
        for free in [true, false] {
            for style in crate::anim::Swing::ALL {
                for pace in crate::anim::Pace::ALL {
                    let at = if style == crate::anim::Swing::Throw { 8 } else { 6 };
                    let mut p = fight_project(free, &[("enemy", "Slime", at, 4, &[("moves", "Stand still"), ("health", "9")])]);
                    p.settings.can_attack = false; // a weapon in the hand is enough
                    p.items.push(items::Item { name: "Thing".into(), kind: items::Kind::Weapon, power: 2, swing: style, pace, script: "hit(target) {\n  add(\"hits\")\n  target.freeze(1)\n}".into(), ..Default::default() });
                    p.settings.start_items = vec![project::ItemStack { name: "Thing".into(), count: 1 }];
                    let mut g = game(&p);
                    run(&mut g, z, 50);
                    let w = g.world.borrow();
                    check(w.actors[0].hp == 6 && w.actors[0].frozen > 0.0, &format!("{} ({}): hits once with 3 and freezes it (health {}, frozen {:.2})", style.name(), pace.name(), w.actors[0].hp, w.actors[0].frozen));
                    drop(w);
                    check(num(&g, "hits") == 1, "hit() runs once for each hit");
                    errors(&g, "items");
                }
            }
        }
        // A hit never knocks the player out of the room.
        for free in [true, false] {
            let mut p = fight_project(free, &[("enemy", "Slime", 7, 4, &[("moves", "Chase"), ("speed", "5"), ("sees", "9"), ("damage", "1")]), ("door", "Door", 4, 4, &[("map", "Other"), ("x", "2"), ("y", "2")])]);
            p.settings.max_hp = 40;
            p.maps.push(Map::new("Other", 10, 9, 0));
            let mut g = game(&p);
            run(&mut g, Input::default(), 240);
            let w = g.world.borrow();
            check(w.map == 0 && w.hp < 40, &format!("a hit doesn't knock the player through a door (map {}, health {})", w.map, w.hp));
        }
        // A frozen monster doesn't move or hurt; then it does again.
        let mut g = game(&fight_project(true, &[("enemy", "Bat", 8, 4, &[("moves", "Chase"), ("speed", "4"), ("sees", "9")])]));
        g.host.run_code("freeze(2, \"Bat\")", "test");
        run(&mut g, Input::default(), 100);
        check(g.world.borrow().hp == 6 && g.world.borrow().actors[0].x == 8, "a frozen monster stands still");
        run(&mut g, Input::default(), 200);
        check(g.world.borrow().hp < 6, "and comes loose again");

        // The easy functions.
        let mut p = fight_project(false, &[("custom", "Bob", 10, 7, &[]), ("none", "Well", 12, 4, &[])]);
        p.maps[0].objects[0].script = "if (once()) {\n  me.walk(\"Well\")\n  add(\"walks\")\n} else {\n  add(\"again\")\n}".into();
        p.maps[0].spots.push(project::Spot { name: "Gate".into(), x: 3, y: 6 });
        p.items.push(items::Item { name: "Bread".into(), price: 4, ..Default::default() });
        let mut g = game(&p);
        for _ in 0..2 {
            let i = g.world.borrow().actor_by_name("Bob").unwrap();
            g.host.run_event(i, "interact", true);
            run(&mut g, Input::default(), 300);
        }
        {
            let w = g.world.borrow();
            let b = w.actor_by_name("Bob").unwrap();
            let d = (w.actors[b].x - 12).abs() + (w.actors[b].y - 4).abs();
            check(d == 1, &format!("walk(\"Well\") stops next to it ({d} away)"));
        }
        check(num(&g, "walks") == 1 && num(&g, "again") == 1, "once() is true only the first time, and plain lines run on talking");
        g.host.run_code("go(\"Gate\")\nsky(\"snow\")\nsky(\"night\")\nglow(5)\nanim(\"spin\", \"Well\")\nanim(\"hop\", \"Bob\")\nface(\"player\", \"Bob\")\nspeed(9, \"player\", 1)\ngive(\"Gold\", 10, true)\nshop(\"Bread\")", "test");
        run(&mut g, Input::default(), 30);
        {
            let w = g.world.borrow();
            check(w.player_tile() == (3, 6), &format!("go(spot) moves the player ({:?})", w.player_tile()));
            check(w.weather == crate::anim::Weather::Snow && w.light == crate::anim::Light::Night, "sky() changes the weather and the light");
            let well = w.actor_by_name("Well").unwrap();
            check(w.actors[well].style == crate::anim::Loop::Spin && w.actors[w.actor_by_name("Bob").unwrap()].obj.walk == crate::anim::Walk::Hop, "anim() changes how things move and walk");
            check(w.dialog.is_some(), "a shop asks what to buy");
        }
        run(&mut g, z, 90);
        run(&mut g, z, 90);
        check(g.world.borrow().count("Bread") == 1 && g.world.borrow().count("Gold") == 6, &format!("shop() sells for the price of the item (Gold {})", g.world.borrow().count("Gold")));
        check(g.world.borrow().walk_speed() == g.world.borrow().proj.settings.player_speed, "speed() with a time ends");
        g.render();
        check(errors(&g, "items") == 0, "no errors with the easy functions");

        // Another name for an item, everywhere.
        let i = items::index(&p, "Bread").unwrap();
        p.maps[0].objects[0].script = "give(\"Bread\")".into();
        p.settings.start_items = vec![project::ItemStack { name: "Bread".into(), count: 1 }];
        items::rename(&mut p, i, "Loaf");
        check(p.maps[0].objects[0].script == "give(\"Loaf\")" && p.settings.start_items[0].name == "Loaf" && items::find(&p, "Bread").is_none(), "a new name for an item is changed everywhere");
        // All ready-made ideas are right, and everything in the pack makes an item that can be used.
        for r in api_docs::RECIPES {
            if let Err(e) = script::check_syntax(r.code, r.title) {
                check(false, &format!("the idea {}: {e}", r.title));
            }
        }
        for d in api_docs::easy() {
            check(script::check_syntax(d.example, d.name).is_ok(), &format!("the example of {}", d.name));
        }
        let mut p = fight_project(true, &[]);
        let names: Vec<String> = pack::get().pieces.iter().filter(|x| x.kind == "item").map(|x| x.name.clone()).collect();
        for n in &names {
            check(items::add_from_pack(&mut p, n).is_some(), &format!("{n} from the pack"));
        }
        let n_items = p.items.len();
        let mut g = game(&p);
        for it in p.items.iter().filter(|i| i.name != "Gold") {
            {
                let mut w = g.world.borrow_mut();
                w.set_hp(3);
                w.give(&it.name, 1);
                w.choose_item(&it.name);
            }
            run(&mut g, Input::default(), 6);
            for _ in 0..3 {
                run(&mut g, z, 30);
            }
        }
        let e = errors(&g, "items");
        check(e == 0, &format!("using everything in the pack: {e} errors"));
        if bad == 0 {
            println!("[items] scripts, food, tools, 5 swings at 3 speeds, freezing, shop, sky, names and {n_items} items of the pack OK");
        }
        bad
    }

    /// The JavaScript compiler: what it prints is what Node.js prints (tests/js/*.txt), and
    /// mistakes are found, in the right line and in words that help.
    fn js_tests() -> usize {
        let mut bad = 0;
        let mut check = |ok: bool, what: &str| {
            if !ok {
                println!("[js] WRONG: {what}");
                bad += 1;
            }
        };
        let mut lines = 0;
        for (name, code, node) in [
            ("language", include_str!("../tests/js/language.js"), include_str!("../tests/js/language.txt")),
            ("more", include_str!("../tests/js/more.js"), include_str!("../tests/js/more.txt")),
        ] {
            let clean = |s: &str| s.replace('\r', "").trim_end().to_string();
            match js::try_out(&clean(code)) {
                Ok(out) => {
                    let (a, b) = (clean(&out), clean(node));
                    for (k, (x, y)) in a.lines().zip(b.lines()).enumerate() {
                        check(x == y, &format!("{name}, line {}: \"{x}\", but Node.js says \"{y}\"", k + 1));
                        lines += 1;
                    }
                    check(a.lines().count() == b.lines().count(), &format!("{name} prints everything"));
                }
                Err(e) => check(false, &format!("{name}: {e}")),
            }
        }
        // Mistakes: (code, the line, a word that must be in the message)
        for (code, line, word) in [
            ("interact() {\n  sya(\"hi\")\n}", 2, "say"),
            ("interact() {\n  say(\"hi\"\n}", 2, ")"),
            ("interact() {\n  if (player.has(\"Key\") {\n    say(\"yes\")\n  }\n}", 2, ")"),
            ("let a = 1\nb = 2", 2, "let b"),
            ("interact() {\n  player.tkae(\"Key\")\n}", 2, "player.take"),
            ("interact() {\n  me.wlak(\"up\", 2)\n}", 2, "me.walk"),
            ("const a = 1\na = 2", 2, "const"),
            ("interact() {\n  say(\"hi)\n}", 2, "\""),
            ("interact() {\n  say(\"a\")", 1, "}"),
        ] {
            match script::check_syntax(code, "test") {
                Ok(()) => check(false, &format!("this mistake is not found: {code:?}")),
                Err(e) => check(e.contains(&format!("line {line}")) && e.contains(word), &format!("the message for {code:?} is \"{e}\" (line {line}, {word:?})")),
            }
        }
        // Old Lua code becomes JavaScript that does the same.
        for (lua, want) in [
            ("function interact()\n  if has(\"Key\") and not marked() then\n    say(\"Hi \" .. get(\"name\"))\n  end\nend\n", "has(\"Key\") && !marked()"),
            ("local n = 0\nfunction update(dt)\n  n = n + dt\n  if n ~= 3 then hop() else sound(\"bump\") end\nend\n", "n += dt"),
        ] {
            match lua_to_js::convert(lua, lua_to_js::From::Thing) {
                Some(c) => {
                    check(script::check_syntax(&c, "old").is_ok(), &format!("old code becomes right code: {c}"));
                    check(c.contains(want) || want == "n += dt" && c.contains("n = n + dt"), &format!("{want} is in {c}"));
                }
                None => check(false, &format!("can't turn into JavaScript: {lua}")),
            }
        }
        // Code outside of the functions, when it talks: it is what happens on interact().
        for (code, inside, outside) in [
            ("say(\"Hi\")\nfunction cheer() { me.hop() }", vec!["interact", "cheer"], vec![]),
            ("function cheer() { me.hop() }\ncheer()", vec!["interact", "cheer"], vec![]),
            ("let n = 0\nconst a = ask(\"A?\", \"B\")\nfunction add() { n += 1 }\nadd()\nsay(a + n)", vec!["interact"], vec!["n"]),
            ("hit() { sound(\"hurt\") }\nsay(\"Hi\")", vec!["interact", "hit"], vec![]),
            // these stay as they are: they run when the map opens
            ("me.anim(\"hop\")\nhit() { sound(\"hurt\") }", vec!["hit"], vec!["!interact"]),
            ("after(2, () => say(\"x\"))\nhit() { sound(\"hurt\") }", vec!["hit"], vec!["!interact"]),
            ("me.glow(3)\ninteract() { say(\"Hi\") }", vec!["interact"], vec![]),
        ] {
            match js::compile(code, js::Mode::Plain("interact")) {
                Err(e) => check(false, &format!("loose code: {}\n{code}", e.msg)),
                Ok(c) => {
                    check(inside.iter().all(|f| c.functions.iter().any(|x| x == f)), &format!("loose code has {inside:?}: {:?}\n{code}", c.functions));
                    check(outside.iter().all(|n| if let Some(n) = n.strip_prefix('!') { !c.functions.iter().any(|x| x == n) } else { c.names.iter().any(|x| x == n) }), &format!("loose code keeps {outside:?} outside\n{code}"));
                    check(c.functions.iter().filter(|f| *f == "interact").count() < 2, &format!("one interact\n{code}"));
                }
            }
        }
        // Every example in the README is right.
        let mut n = 0;
        for (k, part) in include_str!("../README.md").replace('\r', "").split("```js\n").enumerate().skip(1) {
            let code = part.split("```").next().unwrap_or("");
            n += 1;
            if let Err(e) = script::check_syntax(code, "README") {
                check(false, &format!("example {k}: {e}\n{code}"));
            }
        }
        check(n >= 8, &format!("the README has examples ({n})"));
        // Coloring never loses a letter, also not with a mistake in the code.
        for code in ["say(\"héllo\") // ☃ snow", "`a ${b} ☃", "/* never closed", "type: \"weapon\"\n\"open", "é ☃ x.y"] {
            let mut at = 0;
            for (from, to, _) in js::paint(code) {
                check(from == at && code.is_char_boundary(to), &format!("the colors of {code:?}"));
                at = to;
            }
            check(at == code.len(), &format!("the colors of {code:?} end at {at}"));
        }
        if bad == 0 {
            println!("[js] {lines} lines printed exactly like Node.js, mistakes found, old Lua turned into JavaScript OK");
        }
        bad
    }

    /// Every script there is: (what, code).
    fn all_scripts() -> Vec<(String, String)> {
        let mut v: Vec<(String, String)> = vec![];
        v.extend(api_docs::DOCS.iter().map(|d| (format!("doc {}", d.name), d.example.to_string())));
        v.extend(api_docs::RECIPES.iter().map(|r| (format!("idea {}", r.title), r.code.to_string())));
        v.push(("player".into(), actions::PLAYER.to_string()));
        for ai in behaviors::ENEMY_AIS {
            let p = [("moves".to_string(), ai.to_string())].into_iter().collect();
            v.push((format!("monster {ai}"), actions::code("enemy", &p)));
        }
        for b in behaviors::BEHAVIORS.iter() {
            v.push((format!("ready {}", b.id), behaviors::to_custom_code(b.id, &Default::default())));
        }
        for (n, p) in [("mossbrook", sample::mossbrook()), ("ember", sample_adv::adventure()), ("winter", sample_winter::winter())] {
            v.push((format!("{n} game"), p.game_script.clone()));
            v.push((format!("{n} player"), p.player_script.clone()));
            v.extend(p.items.iter().map(|i| (format!("{n} item {}", i.name), cards::item_text(i))));
            for m in &p.maps {
                v.push((format!("{n} map {}", m.name), m.script.clone()));
                v.extend(m.objects.iter().map(|o| (format!("{n} {} {}", m.name, o.name), if actions::is_action(&o.behavior) { cards::object_text(o) } else { o.script.clone() })));
            }
        }
        for (k, part) in include_str!("../README.md").replace('\r', "").split("```js\n").enumerate().skip(1) {
            v.push((format!("README {k}"), part.split("```").next().unwrap_or("").to_string()));
        }
        v.retain(|s| !s.1.trim().is_empty());
        v
    }

    /// Scripts as blocks: from code to blocks and back, nothing may get lost or change.
    fn blocks_tests() -> usize {
        use pq_core::blocks::{self, Block, Doc, Head, Shape, Top, DEFS};
        let mut bad = 0;
        let mut check = |ok: bool, what: &str| {
            if !ok {
                println!("[blocks] WRONG: {what}");
                bad += 1;
            }
        };
        // A new block of every kind becomes code, and that code the same block.
        for (i, d) in DEFS.iter().enumerate() {
            if DEFS.iter().filter(|e| e.id == d.id).count() > 1 {
                check(false, &format!("two blocks are called {}", d.id));
            }
            for sl in d.slots {
                check(sl.kind == blocks::K::Hidden || d.words.contains(&format!("{{{}}}", sl.name)), &format!("{}: {} is not in the sentence", d.id, sl.name));
            }
            let b = match d.shape {
                Shape::Do | Shape::Around(_) => Block::new(i),
                Shape::Yes => Block { vals: vec![blocks::part(d.id)], ..Block::new(blocks::def("if")) },
                Shape::Val => Block { vals: vec![blocks::part(d.id), blocks::Value::Var("x".into()), blocks::Value::Var("let".into())], ..Block::new(blocks::def("let")) },
            };
            if d.id == "code" || d.id == "call" {
                continue;
            }
            let mut b = b;
            if d.id == "count" {
                b.bodies[0].push(Block { vals: vec![blocks::Value::Var("i".into())], ..Block::new(blocks::def("say")) });
            }
            let doc = Doc { card: String::new(), tops: vec![Top { note: String::new(), head: Head::When { name: "interact".into(), params: vec![] }, body: vec![b] }] };
            let code = doc.write();
            match Doc::read(&code) {
                Ok(back) => check(back == doc, &format!("{}: is not the same after reading\n{code}\n{:?}\n{:?}", d.id, doc.tops, back.tops)),
                Err(e) => check(false, &format!("{}: {}\n{code}", d.id, e.msg)),
            }
        }
        // All scripts.
        let all = all_scripts();
        let (mut raw, mut blocks_n) = (0, 0);
        let show = std::env::var("PQ_SHOW").unwrap_or_default();
        for (name, code) in &all {
            let doc = match Doc::read(code) {
                Ok(d) => d,
                Err(e) => {
                    check(js::compile(code, js::Mode::Script).is_err(), &format!("{name}: {}\n{code}", e.msg));
                    continue;
                }
            };
            let again = doc.write();
            if !show.is_empty() && name.contains(&show) {
                println!("=== {name}\n{code}\n--- blocks\n{again}");
            }
            match Doc::read(&again) {
                Ok(d) => check(d == doc, &format!("{name}: not the same after writing it twice\n{code}\n---\n{again}\n---\n{}", d.write())),
                Err(e) => check(false, &format!("{name}: line {}: {}\n{again}", e.line, e.msg)),
            }
            // the same functions, variables and comments
            let words = |c: &str, k: js::Paint| {
                let mut v: Vec<String> = js::paint(c).into_iter().filter(|p| p.2 == k).flat_map(|p| c[p.0..p.1].split(|c: char| !c.is_alphanumeric()).map(|w| w.to_string()).collect::<Vec<_>>()).filter(|w| !w.is_empty()).collect();
                v.sort();
                v
            };
            check(words(code, js::Paint::Comment) == words(&again, js::Paint::Comment), &format!("{name}: comments got lost\n{code}\n---\n{again}"));
            check(words(code, js::Paint::Text) == words(&again, js::Paint::Text) || code.contains("facePlayer") || code.contains("emote()") || code.contains("theEnd()") || code.contains('\''), &format!("{name}: texts changed\n{code}\n---\n{again}"));
            match (js::compile(code, js::Mode::Script), js::compile(&again, js::Mode::Script)) {
                (Ok(a), Ok(b)) => check(a.functions == b.functions && a.names == b.names, &format!("{name}: other names")),
                (Err(_), _) => {}
                (Ok(_), Err(e)) => check(false, &format!("{name}: the blocks make a mistake: {}\n{again}", e.msg)),
            }
            for t in &doc.tops {
                let (a, n) = blocks::count(&t.body);
                raw += a;
                blocks_n += n;
                if show == "raw" && a > 0 {
                    println!("[raw] {name}: {}", again.replace('\n', "\n    "));
                }
            }
        }
        println!("[blocks] {} scripts, {blocks_n} blocks, {raw} of them show code", all.len());
        bad
    }

    /// With PQ_BLOCKS=1 the tests play the sample games with scripts that were made into blocks and back.
    fn maybe_blocks(mut p: Project) -> Project {
        if std::env::var("PQ_BLOCKS").is_ok() {
            through_blocks(&mut p);
        }
        p
    }

    /// The scripts of a game, taken apart into blocks and put together again.
    fn through_blocks(p: &mut Project) {
        let go = |s: &mut String| {
            if let Ok(d) = pq_core::blocks::Doc::read(s) {
                *s = d.write();
            }
        };
        go(&mut p.game_script);
        go(&mut p.player_script);
        p.items.iter_mut().for_each(|i| go(&mut i.script));
        for m in &mut p.maps {
            go(&mut m.script);
            m.objects.iter_mut().for_each(|o| go(&mut o.script));
        }
    }

    /// Every example of the Function Library and every ready-made idea runs in a real game:
    /// what the library says must work.
    fn library_tests() -> usize {
        let mut bad = 0;
        let mut p = fight_project(true, &[("custom", "Bob", 6, 4, &[]), ("custom", "Nell", 8, 6, &[]), ("custom", "Well", 11, 7, &[]), ("enemy", "Bat", 11, 2, &[("moves", "Stand still"), ("health", "9")])]);
        for n in ["Bob", "Nell"] {
            let sprite = p.settings.player_sprite.clone();
            p.maps[0].objects.iter_mut().filter(|o| o.name == n).for_each(|o| o.sprite = sprite.clone());
        }
        p.maps.push(Map::new("Town", 12, 10, 0));
        for (m, name, x, y) in [(0, "Gate", 3, 6), (0, "Hill", 9, 3), (1, "Gate", 4, 4), (0, "Pond", 2, 2)] {
            p.maps[m].spots.push(project::Spot { name: name.into(), x, y });
        }
        for n in ["Apple", "Key", "Sword", "Gold", "Iron Helmet"] {
            items::add_from_pack(&mut p, n);
        }
        p.settings.start_items = vec![project::ItemStack { name: "Gold".into(), count: 50 }];
        // Words that only say: there is no such thing in this little test game.
        let missing = |e: &str| ["there is no", "nobody", "no screen", "no dialog", "no scene", "no part", "there is nobody", "no song", "no map", "no spot"].iter().any(|w| e.to_lowercase().contains(w));
        let mut ran = 0;
        let monster: String = "Bat".into();
        let examples = api_docs::DOCS.iter().map(|d| (d.name, d.example, if d.example.starts_with("// In a weapon") { "weapon" } else if d.cat == "Monsters" || d.example.starts_with("// In a monster") { "monster" } else { "thing" })).chain(api_docs::RECIPES.iter().map(|r| (r.title, r.code, r.on)));
        // and what the README shows (the code below the descriptions)
        let readme = include_str!("../README.md").replace('\r', "");
        let shown: Vec<(String, String, &str)> = readme
            .split("```js\n")
            .enumerate()
            .skip(1)
            .filter_map(|(k, part)| {
                let code = part.split("```").next()?;
                let on = if code.starts_with("type:") { "item" } else if code.contains("pressV()") { "player" } else { "thing" };
                let code = js::settings(code).map(|(_, rest)| rest).unwrap_or(code.to_string());
                (!code.trim().is_empty()).then(|| (format!("README example {k}"), code, on))
            })
            .collect();
        if shown.len() < 5 {
            println!("[library] WRONG: only {} README examples found", shown.len());
            bad += 1;
        }
        let examples = examples.chain(shown.iter().map(|(a, b, c)| (a.as_str(), b.as_str(), *c)));
        for (name, code, on) in examples {
            if name.ends_with(" card") {
                continue;
            }
            let mut p = p.clone();
            let mut it = items::Item { name: "Test Item".into(), kind: items::Kind::Weapon, power: 1, text: "A test.".into(), ..Default::default() };
            let who = if on == "monster" { monster.as_str() } else { "Bob" };
            match on {
                "item" | "weapon" => it.script = code.into(),
                "map" => p.maps[0].script = code.into(),
                "game" => p.game_script = code.into(),
                "player" => p.player_script = code.into(),
                _ => p.maps[0].objects.iter_mut().filter(|o| o.name == who).for_each(|o| o.script = code.into()),
            }
            p.items.push(it);
            // everybody the example talks about is there
            for (k, part) in code.split("find(\"").skip(1).enumerate() {
                let n = part.split('"').next().unwrap_or("");
                if !p.maps[0].objects.iter().any(|o| o.name == n) {
                    let mut o = p.maps[0].objects[0].clone();
                    (o.name, o.script, o.x, o.y) = (n.into(), String::new(), 3 + k as i32, 8);
                    p.maps[0].objects.push(o);
                }
            }
            let rc = Rc::new(p);
            let mut g = Game::new(rc.clone(), None, Some((0, 5, 4)));
            g.world.borrow_mut().player.facing = project::Dir::Right;
            g.update(1.0 / 60.0, Input::default());
            if on == "game" {
                g.host.start_game();
            }
            // (functions of its own run when the example uses them)
            let funcs: Vec<String> = js::compile(code, js::Mode::Plain("interact")).map(|c| c.functions).unwrap_or_default().into_iter().filter(|f| script::HOOKS.contains(&f.as_str())).collect();
            if matches!(on, "item" | "weapon") {
                g.world.borrow_mut().give("Test Item", 1);
                let bat = g.world.borrow().actor_by_name("Bat");
                for f in ["got", "interact", "hit"] {
                    g.host.run_item("Test Item", f, if f == "hit" { bat } else { None });
                }
            } else {
                let i = g.world.borrow().actor_by_name(who);
                for f in funcs.iter().filter(|f| *f != "update") {
                    if let Some(i) = i {
                        g.host.run_event(i, &lua_to_js::snake(f), true);
                    }
                }
            }
            for f in 0..240 {
                g.update(1.0 / 60.0, Input { a: f % 12 < 2, ..Default::default() });
            }
            ran += 1;
            if let Some(e) = g.world.borrow().errors.iter().find(|e| missing(e)) {
                println!("[library] (not in this test game) {name}: {e}");
            }
            for e in g.world.borrow().errors.iter().filter(|e| !missing(e)) {
                println!("[library] WRONG: {name} ({on}): {e}");
                bad += 1;
            }
        }
        if bad == 0 {
            println!("[library] {ran} examples and ideas ran in a game OK");
        }
        bad
    }

    /// Descriptions instead of code, and what they do: damage, effects, drops, levels, bars.
    fn describe_tests() -> usize {
        let mut bad = 0;
        let mut check = |ok: bool, what: &str| {
            if !ok {
                println!("[describe] WRONG: {what}");
                bad += 1;
            }
        };
        let run = |g: &mut Game, input: Input, frames: usize| {
            g.update(1.0 / 60.0, input);
            for _ in 0..frames {
                g.update(1.0 / 60.0, Input::default());
            }
        };
        let z = Input { a: true, ..Default::default() };
        let game = |p: &Project| {
            let g = Game::new(Rc::new(p.clone()), None, Some((0, 5, 4)));
            g.world.borrow_mut().player.facing = project::Dir::Right;
            g
        };
        let still = |more: &[(&'static str, &'static str)]| -> Vec<(&'static str, &'static str)> { [("moves", "Stand still"), ("drops", "")].into_iter().chain(more.iter().copied()).collect() };

        // ---- an item in a few words ----
        let mut it = items::Item { name: "Frost Axe".into(), ..Default::default() };
        let text = "type: \"weapon\"\ndamage: 4\nswing: \"chop\"\neffect: { freeze: 2, poison: 5 }\nbonus: { speed: 1 }\nprice: 50\ntext: \"Brrr.\"\n\ngot() {\n  say(\"Cold!\")\n}\n";
        let r = cards::set_item_text(&mut it, text);
        check(r.is_ok() && it.kind == items::Kind::Weapon && it.damage() == 4 && it.swing == anim::Swing::Chop && it.effect == "freeze 2, poison 5" && it.bonus.get("speed") == Some(&1.0) && it.price == 50 && it.text == "Brrr.", &format!("the lines at the top make the item: {r:?} {it:?}"));
        check(it.script.trim() == "got() {\n  say(\"Cold!\")\n}", &format!("the code stays below: {:?}", it.script));
        let mut again = items::Item { name: it.name.clone(), ..Default::default() };
        check(cards::set_item_text(&mut again, &cards::item_text(&it)).is_ok() && cards::item_text(&again) == cards::item_text(&it), "reading and writing it gives the same item");
        for (text, line, word) in [("type: \"weapon\"\ndamge: 4\n", 2, "damage"), ("type: \"wepon\"\n", 1, "weapon"), ("type: \"food\"\nheals: \"lots\"\n", 2, "number"), ("type: \"weapon\"\nbonus: { sped: 1 }", 2, "speed")] {
            let before = it.clone();
            match cards::set_item_text(&mut it, text) {
                Err((l, what)) => check(l == line && what.contains(word), &format!("{text:?}: line {l}, {what}")),
                Ok(()) => check(false, &format!("nobody saw the mistake in {text:?}")),
            }
            check(cards::item_text(&it) == cards::item_text(&before), "a mistake at the top changes nothing");
        }
        // Everything in the samples can be written down and read again.
        let mut n_cards = 0;
        for p in [sample::mossbrook(), sample_adv::adventure(), sample_winter::winter()] {
            for i in &p.items {
                let mut j = i.clone();
                let r = cards::set_item_text(&mut j, &cards::item_text(i));
                check(r.is_ok() && serde_json::to_string(&j).ok() == serde_json::to_string(i).ok(), &format!("the card of {} ({r:?})", i.name));
                n_cards += 1;
            }
            for o in p.maps.iter().flat_map(|m| m.objects.iter()).filter(|o| actions::is_action(&o.behavior)) {
                let mut j = o.clone();
                let r = cards::set_object_text(&mut j, &cards::object_text(o));
                check(r.is_ok() && cards::object_text(&j) == cards::object_text(o) && j.script == o.script, &format!("the card of {} ({r:?})", o.name));
                n_cards += 1;
            }
            let mut q = p.clone();
            let r = cards::set_player_text(&mut q, &cards::player_text(&p));
            check(r.is_ok() && serde_json::to_string(&q.settings).ok() == serde_json::to_string(&p.settings).ok() && q.player_script == p.player_script, &format!("the card of the player in {} ({r:?})", p.settings.title));
        }

        // The first save of an old project keeps the old file.
        {
            let dir = std::env::temp_dir().join("pq_keep_old_test");
            let _ = std::fs::remove_dir_all(&dir);
            let file = dir.join("Old.rpgproj");
            let mut p = sample::empty_project("Old");
            p.game_script = "function start_game()\n  give(\"Gold\", 3)\nend\n".into();
            p.version = 3;
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(&file, p.to_json());
            let q = Project::load(&file).unwrap();
            check(q.game_script.contains("startGame() {") && q.save(&file).is_ok() && q.save(&file).is_ok(), &format!("an old project becomes JavaScript: {}", q.game_script));
            let old = std::fs::read_to_string(dir.join("Old - before JavaScript.rpgproj")).unwrap_or_default();
            check(old.contains("function start_game()") && std::fs::read_dir(&dir).map(|d| d.count()).unwrap_or(0) == 2, "and the old file is kept");
            let _ = std::fs::remove_dir_all(&dir);
        }

        // ---- a weapon with an effect, and a health bar ----
        let mut p = fight_project(true, &[("enemy", "Slime", 6, 4, &still(&[("health", "20"), ("bar", "Always")]))]);
        it.bonus.insert("attack".into(), 1.0);
        p.items.push(it.clone());
        p.settings.start_items = vec![project::ItemStack { name: it.name.clone(), count: 1 }];
        let mut g = game(&p);
        check(g.world.borrow().walk_speed() == p.settings.player_speed + 1.0, "bonus: { speed: 1 } makes the player faster");
        run(&mut g, z, 50);
        check((14..=15).contains(&g.world.borrow().actors[0].hp) && g.world.borrow().actors[0].frozen > 0.5 && g.world.borrow().actors[0].has_status("poison"), &format!("4 damage and 1 of the bonus, and the effects ({}, {:?})", g.world.borrow().actors[0].hp, g.world.borrow().actors[0].statuses.len()));
        run(&mut g, Input::default(), 260);
        let hp = g.world.borrow().actors[0].hp;
        check((11..15).contains(&hp) && !g.world.borrow().actors[0].has_status("poison"), &format!("poison takes health, then it is over ({hp})"));
        g.render();
        check(errors(&g, "describe") == 0, "no errors with a described weapon");

        // ---- drops: every item with its own chance ----
        let drops = "Heart 50%, Gold 100% x5, Ruby 0%, Small Key 25%";
        let v = cards::parse_drops(drops);
        check(v.len() == 4 && v[1].count == 5 && v[3].item == "Small Key" && v[3].chance == 25.0, "a list of drops");
        let mut count = std::collections::BTreeMap::<String, i32>::new();
        let mut p = fight_project(true, &[("enemy", "Slime", 6, 4, &[("moves", "Stand still"), ("drops", drops), ("health", "1")])]);
        let o = p.maps[0].objects[0].clone();
        p.maps[0].objects.clear();
        for k in 0..120 {
            let mut o = o.clone();
            (o.x, o.y) = (k % 12 + 1, k / 12);
            p.maps[0].add_object(o);
        }
        let mut g = game(&p);
        g.host.run_code("for (const m of monsters()) m.hurt(9)", "test");
        run(&mut g, Input::default(), 8);
        for d in &g.world.borrow().combat.drops {
            *count.entry(format!("{:?}", d.loot)).or_default() += 1;
        }
        let of = |w: &str| count.iter().filter(|(k, _)| k.contains(w)).map(|(_, n)| *n).sum::<i32>();
        check(of("Gold") >= 120 && of("Ruby") == 0 && (35..86).contains(&of("Heart")) && (12..51).contains(&of("Small Key")), &format!("120 monsters leave things behind by chance: {count:?}"));
        check(errors(&g, "describe") == 0, "no errors with drops");

        // ---- monsters that poison, XP and levels ----
        let mut p = fight_project(true, &[("enemy", "Snake", 7, 4, &[("moves", "Chase"), ("speed", "4"), ("sees", "9"), ("effect", "poison 6, slow 6"), ("health", "2"), ("xp", "12"), ("drops", "")])]);
        p.settings.levels = true;
        p.settings.xp_needed = 10;
        let r = cards::set_player_text(&mut p, "maxHealth: 8\nattack: 2\nlevels: true\nxpNeeded: 10\nsword: true\n");
        check(r.is_ok() && p.settings.max_hp == 8 && p.settings.attack == 2 && p.settings.levels, &format!("the player in a few words: {r:?}"));
        let mut g = game(&p);
        run(&mut g, Input::default(), 60);
        {
            let w = g.world.borrow();
            check(w.player.has_status("poison") && w.player.has_status("slow") && w.walk_speed() < p.settings.player_speed, "the bite of a monster has its effects");
        }
        g.host.run_code("find(\"Snake\").hurt(5)", "test");
        run(&mut g, Input::default(), 90);
        {
            let w = g.world.borrow();
            check(w.own("level") == 2.0 && w.most_hp() == 10 && w.hp >= 9 && w.own("attack") == 3.0, &format!("XP for a new level: level {}, health {} of {}, attack {}", w.own("level"), w.hp, w.most_hp(), w.own("attack")));
        }
        check(errors(&g, "describe") == 0, "no errors with levels");

        // ---- the few powerful functions ----
        let mut p = fight_project(true, &[("custom", "Bell", 6, 4, &[]), ("enemy", "Bat", 12, 8, &still(&[]))]);
        p.settings.start_items = vec![project::ItemStack { name: "Bell Key".into(), count: 1 }];
        p.maps[0].objects[0].script = "\
interact() {
  if (!player.has(\"Bell Key\")) return say(\"Locked.\")
  player.take(\"Bell Key\")
  player.rings = (player.rings || 0) + 1
  const bat = spawn(\"Bat\", 9, 2)
  bat.health = 7
  after(0.5, () => { player.give(\"Gold\", monsters().length, true) })
  player.status({ strong: 5, shield: 5 })
  me.hide()
}
"
        .into();
        let mut g = game(&p);
        run(&mut g, z, 60);
        {
            let w = g.world.borrow();
            let num = |k: &str| match w.vars.get(k) {
                Some(crate::game::Var::Num(n)) => *n as i32,
                _ => 0,
            };
            check(num("rings") == 1 && w.count("Bell Key") == 0 && !w.actors[0].visible, "if the player has the item, it does this");
            check(w.actors.len() == 3 && w.actors[2].hp == 7 && (w.actors[2].x, w.actors[2].y) == (9, 2), "spawn() makes a new monster");
            check(w.count("Gold") == 2, &format!("after() runs later, monsters() are both bats ({})", w.count("Gold")));
            check(w.player.has_status("strong") && w.player.has_status("shield"), "effects from a script");
        }
        let hp = g.world.borrow().hp;
        g.world.borrow_mut().hurt_player_by(1, 2, "");
        run(&mut g, Input::default(), 10);
        check(g.world.borrow().hp == hp, "nothing hurts with a shield");
        g.render();
        check(errors(&g, "describe") == 0, "no errors with the powerful functions");
        if bad == 0 {
            println!("[describe] {n_cards} cards written and read again; weapons, effects, drops, levels, spawn() and after() OK");
        }
        bad
    }

    /// Say which test found something, so that no problem is silent.
    fn named(what: &str, bad: usize) -> usize {
        if bad > 0 {
            println!("--> {what}: {bad} problem(s)");
        }
        bad
    }

    fn sample_tests() -> usize {
        let mut bad = 0;
        for (label, proj) in [("sample", sample::mossbrook()), ("starter", sample::starter_project("Starter")), ("empty", sample::empty_project("Empty"))] {
            // Save / load round trip.
            let json = proj.to_json();
            let back = match Project::from_json(&json) {
                Ok(p) => p,
                Err(e) => {
                    println!("[{label}] LOAD FAILED: {e}");
                    bad += 1;
                    continue;
                }
            };
            if back.to_json() != json {
                println!("[{label}] round trip changed the project");
                bad += 1;
            }
            println!("[{label}] {} maps, {} tiles, {} sprites, {} songs, {} KB", proj.maps.len(), proj.tiles.len(), proj.sprites.len(), proj.songs.len(), json.len() / 1024);
            bad += named("check_scripts", check_scripts(&proj, label));
            bad += named("play_all", play_all(&proj, label, 2400));
        }
        // The full game from the title screen: New Game and walk around.
        {
            let proj = Rc::new(sample::mossbrook());
            let mut g = Game::new(proj, None, None);
            for f in 0..600 {
                let a = f > 60 && f % 20 < 2;
                g.update(1.0 / 60.0, Input { a, ..Default::default() });
            }
            let w = g.world.borrow();
            if w.title.is_some() {
                println!("[title] still on the title screen after pressing A");
                bad += 1;
            }
            for e in &w.errors {
                println!("[title] RUNTIME: {e}");
                bad += 1;
            }
        }
        bad
    }

    pub fn check_projects(files: &[String]) -> i32 {
        let mut bad = 0;
        for f in files {
            let p = load(f);
            let n = check_scripts(&p, "check") + play_all(&p, "check", 400);
            let own = p.maps.iter().flat_map(|m| m.objects.iter()).filter(|o| !o.script.trim().is_empty()).count() + p.items.iter().filter(|i| !i.script.trim().is_empty()).count();
            println!("{} {f}: {} maps, {own} scripts of its own, {n} problem(s)", if n == 0 { "OK " } else { "BAD" }, p.maps.len());
            bad += n;
        }
        (bad > 0) as i32
    }

    /// The songs of Snowlight Eve: each one can be heard in the game, plays without clipping, and is not too loud or quiet next to the others.
    fn music_tests() -> usize {
        let (proj, mut bad) = (sample_winter::winter(), 0);
        let text = serde_json::to_string(&proj).unwrap_or_default();
        let mut outside = std::collections::HashMap::new();
        for m in proj.maps.iter() {
            if !m.music.is_empty() && !proj.songs.iter().any(|s| s.name == m.music) {
                println!("[music] {}: there is no song \"{}\"", m.name, m.music);
                bad += 1;
            }
            *outside.entry(m.music.clone()).or_insert(0) += 1;
        }
        if !proj.songs.iter().any(|s| s.name == proj.settings.title_music) {
            println!("[music] the title is silent");
            bad += 1;
        }
        for name in text.split("music(\\\"").skip(1).filter_map(|t| t.split("\\\"").next()) {
            if !proj.songs.iter().any(|s| s.name == name) {
                println!("[music] a script plays \"{name}\", which is not there");
                bad += 1;
            }
        }
        for s in &proj.songs {
            let used = outside.contains_key(&s.name) || proj.settings.title_music == s.name || text.contains(&format!("music(\\\"{}\\\")", s.name));
            let secs = (s.length as f32 * 15.0 / s.bpm).min(12.0);
            let v = audio::render(s, secs);
            let peak = v.iter().fold(0.0f32, |a, b| a.max(b.abs()));
            let loud = (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt();
            let notes = s.tracks.iter().flat_map(|t| &t.notes).all(|n| n.step + n.len <= s.length && n.len > 0);
            if !used || !notes || !peak.is_finite() || peak > 0.98 || !(0.03..0.3).contains(&loud) || s.tracks.len() > 8 {
                println!("[music] \"{}\": used {used}, notes inside {notes}, peak {peak:.2}, loudness {loud:.3}, {} tracks", s.name, s.tracks.len());
                bad += 1;
            }
        }
        // A song without echo or left and right is saved as before, and comes back the same.
        let old = serde_json::to_string(&sample::mossbrook().songs).unwrap_or_default();
        if old.contains("\"echo\"") || old.contains("\"pan\"") {
            println!("[music] old songs got new settings");
            bad += 1;
        }
        match serde_json::from_str::<Vec<project::Song>>(&serde_json::to_string(&proj.songs).unwrap_or_default()) {
            Ok(back) if back.iter().zip(&proj.songs).all(|(a, b)| a.echo == b.echo && a.tracks.iter().zip(&b.tracks).all(|(a, b)| a.pan == b.pan && a.inst == b.inst)) => {}
            _ => {
                println!("[music] songs change when they are saved");
                bad += 1;
            }
        }
        bad
    }

    /// All tests, or only those with these names (several can run next to each other).
    pub fn selftest(only: &[String]) -> i32 {
        let all: [(&str, fn() -> usize); 21] = [
            ("samples", sample_tests),
            ("story", story_tests),
            ("height", height_tests),
            ("combat", combat_tests),
            ("scripts", action_script_tests),
            ("play-adventure", || play_all(&maybe_blocks(sample_adv::adventure()), "adventure", 600)),
            ("adventure", adventure_tests),
            ("blend", blend_tests),
            ("media", media_tests),
            ("sheet", sheet_tests),
            ("pack", pack_tests),
            ("gear", gear_tests),
            ("js", js_tests),
            ("describe", describe_tests),
            ("library", library_tests),
            ("blocks", blocks_tests),
            ("items", item_tests),
            ("winter", winter_tests),
            ("play-winter", || play_through(None) as usize),
            ("music", music_tests),
            ("export", export_tests),
        ];
        for o in only.iter().filter(|o| !all.iter().any(|t| t.0 == o.as_str())) {
            println!("there is no test \"{o}\"; there are: {}", all.map(|t| t.0).join(" "));
            return 1;
        }
        let (mut bad, mut ran, mut times) = (0, 0, String::new());
        for (name, test) in all.iter().filter(|t| only.is_empty() || only.iter().any(|o| o == t.0)) {
            let t = std::time::Instant::now();
            bad += named(name, test());
            ran += 1;
            times += &format!(" {name} {:.1}s", t.elapsed().as_secs_f32());
        }
        println!("time:{times}");
        if bad == 0 {
            println!("SELFTEST OK ({ran} of {})", all.len());
            0
        } else {
            println!("SELFTEST: {bad} problem(s)");
            1
        }
    }
}

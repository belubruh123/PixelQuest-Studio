//! Films moments of a game in widescreen, for the trailer (tools/trailer).
//!   pixelquest --film shots.txt folder [shot ...]
//! Each shot plays by itself from a clean start and writes folder/<shot>.rgb (one picture after
//! the other, 3 bytes a dot) and folder/<shot>.txt (size, then the camera and the player in each).
//! One command per line:
//!   shot <name> <tiles wide> <tiles high>      begins a shot (the view is that big)
//!   at <x> <y> <up|down|left|right> <map>      where the player stands
//!   event <name> / give <n> <item> / use <item> / js <code> / run <seconds of js with waiting>
//!   tough <hits> <who> / quiet (nobody talks)
//!   light day|evening|night|dark    put <x> <y> <dir> <who>    gone <who>    hide
//!   cam <x> <y> / pan <x> <y> <pictures> / follow
//!   rec [most pictures] / cut / wait <n> / hold <keys> <n> / tap <keys> [n] / go <x> <y>
//!   fight <who> / catch / pic <name>

use crate::anim::Light;
use crate::playtest::Bot;
use crate::project::*;
use std::io::Write;

pub struct Film {
    out: std::io::BufWriter<std::fs::File>,
    list: String,
    pub on: bool,
    pub most: usize,
    pub count: usize,
}

/// Where the camera looks (in dots), and where it is going.
#[derive(Default)]
pub struct Cam {
    pub at: Option<(f32, f32)>,
    pub to: Option<((f32, f32), (f32, f32), usize, usize)>,
}

fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

impl Bot {
    /// After each step: put the camera, take a picture.
    pub fn film_step(&mut self) {
        if let Some((a, b, n, of)) = &mut self.cam.to {
            *n += 1;
            let k = ease((*n as f32 / *of as f32).min(1.0));
            self.cam.at = Some((a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k));
            if n >= of {
                self.cam.to = None;
            }
        }
        let mut w = self.g.world.borrow_mut();
        w.hp = w.hp.max(w.max_hp);
        w.toasts.clear();
        if self.quiet {
            w.dialog = None;
        }
        if let Some((x, y)) = self.cam.at {
            w.cam = w.clamp_cam(x, y);
        }
        let Some(f) = self.reel.as_mut().filter(|f| f.on && f.count < f.most) else { return };
        let was = std::mem::replace(&mut w.in_scene, true);
        let (cam, me) = (w.cam, (w.player.fx, w.player.fy));
        drop(w);
        let fb = self.g.render();
        let bytes: Vec<u8> = fb.px.iter().flat_map(|c| [(c >> 24) as u8, (c >> 16) as u8, (c >> 8) as u8]).collect();
        let _ = f.out.write_all(&bytes);
        f.count += 1;
        f.list += &format!("{:.2} {:.2} {:.2} {:.2}\n", cam.0, cam.1, me.0 - cam.0 + 8.0, me.1 - cam.1 + 8.0);
        self.g.world.borrow_mut().in_scene = was;
    }
}

fn dir(s: &str) -> Dir {
    match s {
        "up" => Dir::Up,
        "left" => Dir::Left,
        "right" => Dir::Right,
        _ => Dir::Down,
    }
}

fn keys(s: &str) -> crate::game::Input {
    let mut i = crate::game::Input::default();
    for k in s.split('+') {
        match k {
            "up" => i.up = true,
            "down" => i.down = true,
            "left" => i.left = true,
            "right" => i.right = true,
            "a" => i.a = true,
            "c" => i.c = true,
            "v" => i.v = true,
            "f" => i.f = true,
            _ => {}
        }
    }
    i
}

pub fn film(proj: Project, list: &str, out: &str, only: &[String]) -> i32 {
    let text = std::fs::read_to_string(list).expect("the list of shots");
    let _ = std::fs::create_dir_all(out);
    let (mut bad, start) = (0, std::time::Instant::now());
    for shot in text.split("\nshot ").skip(1) {
        let mut lines = shot.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
        let head: Vec<&str> = lines.next().unwrap_or("").split_whitespace().collect();
        if !only.is_empty() && !only.iter().any(|o| o == head[0]) {
            continue;
        }
        let mut p = proj.clone();
        (p.settings.screen_w, p.settings.screen_h) = (head[1].parse().unwrap(), head[2].parse().unwrap());
        p.settings.title_screen = false;
        p.settings.intro_scene.clear();
        p.game_script.clear();
        let rest: Vec<&str> = lines.collect();
        let at = rest.iter().find_map(|l| l.strip_prefix("at ")).expect("at");
        let a: Vec<&str> = at.splitn(4, ' ').collect();
        let (x, y) = (a[0].parse().unwrap(), a[1].parse().unwrap());
        let m = p.map_index(a[3]).expect("the map");
        let name = head[0];
        let mut b = Bot::new_at(p, (m, x, y));
        let reel = Film { out: std::io::BufWriter::new(std::fs::File::create(format!("{out}/{name}.rgb")).unwrap()), list: String::new(), on: false, most: usize::MAX, count: 0 };
        b.reel = Some(reel);
        {
            let mut w = b.g.world.borrow_mut();
            w.player.facing = dir(a[2]);
            w.fade = 0.0;
            w.fade_target = 0.0;
        }
        for l in rest {
            let (cmd, arg) = l.split_once(' ').unwrap_or((l, ""));
            let n: Vec<f32> = arg.split_whitespace().map_while(|s| s.parse().ok()).collect();
            let num = |i: usize| n.get(i).copied().unwrap_or(0.0);
            let find = |b: &Bot, who: &str| b.g.world.borrow().actors.iter().position(|a| a.obj.name == who);
            let half = (head[1].parse::<f32>().unwrap() * 8.0, head[2].parse::<f32>().unwrap() * 8.0);
            let look = |x: f32, y: f32| (x * 16.0 - half.0, y * 16.0 - half.1);
            match cmd {
                "at" => {}
                "event" => {
                    b.g.world.borrow_mut().events.insert(arg.into());
                }
                "give" => {
                    let (k, item) = arg.split_once(' ').unwrap();
                    b.g.world.borrow_mut().give(item, k.parse().unwrap());
                    b.g.world.borrow_mut().item_calls.clear();
                }
                "use" => b.choose(arg),
                "js" => b.g.run_test_script(arg),
                "light" => {
                    b.g.world.borrow_mut().light = match arg {
                        "evening" => Light::Evening,
                        "night" => Light::Night,
                        "dark" => Light::Dark,
                        _ => Light::Day,
                    }
                }
                "put" | "gone" => {
                    let who = if cmd == "put" { arg.splitn(4, ' ').nth(3).unwrap() } else { arg };
                    match find(&b, who) {
                        Some(i) => {
                            let mut w = b.g.world.borrow_mut();
                            if cmd == "put" {
                                w.actors[i].place(num(0) as i32, num(1) as i32);
                                w.actors[i].facing = dir(arg.split(' ').nth(2).unwrap());
                            } else {
                                w.actors[i].obj.name += " (gone)";
                                w.actors[i].visible = false;
                                w.actors[i].dead = true;
                                w.actors[i].place(0, 0);
                            }
                        }
                        None => {
                            println!("[film] {name}: nobody is called {who}");
                            bad += 1;
                        }
                    }
                }
                "tough" => {
                    // tough 40 Candy Witch: everybody of that name takes that many hits
                    let who = arg.split_once(' ').unwrap().1;
                    for a in b.g.world.borrow_mut().actors.iter_mut().filter(|a| a.obj.name == who) {
                        (a.hp, a.max_hp) = (num(0) as i32, num(0) as i32);
                    }
                }
                "quiet" => b.quiet = true,
                "hide" => b.g.world.borrow_mut().player.visible = false,
                "cam" => (b.cam.at, b.cam.to) = (Some(look(num(0), num(1))), None),
                "pan" => {
                    let from = b.cam.at.unwrap_or(b.g.world.borrow().cam);
                    b.cam.to = Some((from, look(num(0), num(1)), 0, num(2) as usize));
                }
                "follow" => (b.cam.at, b.cam.to) = (None, None),
                "rec" => {
                    let f = b.reel.as_mut().unwrap();
                    f.on = true;
                    f.most = if n.is_empty() { usize::MAX } else { f.count + num(0) as usize };
                }
                "cut" => b.reel.as_mut().unwrap().on = false,
                "wait" => b.wait(num(0) as usize),
                "hold" | "tap" => {
                    let (k, t) = arg.split_once(' ').unwrap_or((arg, "1"));
                    let many = t.trim().parse::<usize>().unwrap_or(1);
                    for _ in 0..many {
                        b.film_keys(keys(k));
                        if cmd == "tap" {
                            b.wait(1);
                        }
                    }
                }
                "go" => {
                    b.go(&[(num(0) as i32, num(1) as i32)]);
                }
                "fight" => b.fight(arg),
                "catch" => {
                    b.catch();
                }
                "listen" => b.listen(),
                "pic" => {
                    let fb = b.g.render();
                    let mut img = Img::new(fb.w, fb.h);
                    img.px.copy_from_slice(&fb.px);
                    let _ = std::fs::write(format!("{out}/{arg}.png"), crate::exe_build::png_bytes(&img).unwrap_or_default());
                }
                _ => {
                    println!("[film] {name}: what is \"{l}\"?");
                    bad += 1;
                }
            }
        }
        let f = b.reel.take().unwrap();
        let _ = std::fs::write(format!("{out}/{name}.txt"), format!("{} {}\n{}", b.g.fb.w, b.g.fb.h, f.list));
        println!("[film] {name}: {} pictures, {:.0} s so far {}", f.count, start.elapsed().as_secs_f32(), b.wrong.join(" | "));
    }
    bad
}

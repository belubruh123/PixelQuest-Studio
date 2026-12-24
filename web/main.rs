//! The player for websites and phones. The page (player.html) calls these functions: it hands
//! over the game once, then the buttons for every picture, and gets the picture and the sound.

use pq_core::audio::Audio;
use pq_core::game::{Game, Hand, Input, SAVES};
use pq_core::project::Project;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::Ordering;

const SAVE: &str = "/savegame.json";

struct Web {
    game: Game,
    audio: Audio,
    rgba: Vec<u8>,
    sound: Vec<f32>,
    text: Vec<u8>,
}

thread_local! {
    static WEB: RefCell<Option<Web>> = const { RefCell::new(None) };
}

fn main() {}

fn with<T>(none: T, f: impl FnOnce(&mut Web) -> T) -> T {
    WEB.with(|w| w.borrow_mut().as_mut().map(f).unwrap_or(none))
}

/// Room for `n` bytes that the page fills. pq_start takes it back.
#[no_mangle]
pub extern "C" fn pq_alloc(n: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; n.max(1)].into_boxed_slice()) as *mut u8
}

unsafe fn take(p: *mut u8, n: usize) -> Vec<u8> {
    Vec::from(Box::from_raw(std::ptr::slice_from_raw_parts_mut(p, n.max(1))))
}

/// Start the game. 0 = it runs, 1 = the game can't be read.
/// # Safety
/// Both places come from pq_alloc with the same lengths.
#[no_mangle]
pub unsafe extern "C" fn pq_start(game: *mut u8, n: usize, save: *mut u8, m: usize) -> i32 {
    let (game, save) = (take(game, n), take(save, m));
    if m > 0 {
        let _ = std::fs::write(SAVE, &save[..m]);
    }
    let Ok(text) = String::from_utf8(game) else { return 1 };
    let Ok(proj) = Project::from_json(&text) else { return 1 };
    drop(text);
    let game = Game::new(Rc::new(proj), Some(SAVE.into()), None);
    WEB.with(|w| *w.borrow_mut() = Some(Web { game, audio: Audio::new(), rgba: vec![], sound: vec![], text: vec![] }));
    0
}

/// One picture. keys: 1 up, 2 down, 4 left, 8 right, 16 A, 32 B, 64 C, 128 V, 256 F, 512 the
/// finger or mouse is down,
/// 1024 the buttons on the screen are used, 2048 a gamepad. (mx, my): where it is, in dots of the game (-1 = nowhere).
#[no_mangle]
pub extern "C" fn pq_frame(dt: f32, keys: u32, mx: i32, my: i32) -> *const u8 {
    let on = |k: u32| keys & k != 0;
    let input = Input {
        up: on(1),
        down: on(2),
        left: on(4),
        right: on(8),
        a: on(16),
        b: on(32),
        c: on(64),
        v: on(128),
        f: on(256),
        click: on(512) && mx >= 0,
        hand: if on(1024) { Hand::Touch } else if on(2048) { Hand::Pad } else { Hand::Keys },
        mouse: (mx >= 0 && my >= 0).then_some((mx, my)),
        ..Default::default()
    };
    with(std::ptr::null(), |w| {
        w.game.update(dt.clamp(0.001, 0.05), input);
        {
            let mut g = w.game.world.borrow_mut();
            for s in g.sounds.drain(..) {
                w.audio.sfx(&s);
            }
            if let Some(m) = g.music_req.take() {
                let song = g.proj.song_index(&m).map(|i| &g.proj.songs[i]);
                w.audio.ensure_song(song);
            }
        }
        w.game.render().to_rgba(&mut w.rgba);
        w.rgba.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn pq_width() -> usize {
    with(0, |w| w.game.fb.w)
}
#[no_mangle]
pub extern "C" fn pq_height() -> usize {
    with(0, |w| w.game.fb.h)
}

/// The next bit of sound, 44100 numbers per second: `n` for the left ear, then `n` for the right one.
#[no_mangle]
pub extern "C" fn pq_sound(n: usize) -> *const f32 {
    with(std::ptr::null(), |w| {
        w.sound.resize(n * 2, 0.0);
        w.audio.fill(&mut w.sound);
        w.sound.as_ptr()
    })
}

/// How often the game was saved. When it goes up, the page keeps the save file.
#[no_mangle]
pub extern "C" fn pq_saves() -> u32 {
    SAVES.load(Ordering::Relaxed)
}
/// The save file: its length. pq_save_text says where it is.
#[no_mangle]
pub extern "C" fn pq_save_len() -> usize {
    with(0, |w| {
        w.text = std::fs::read(SAVE).unwrap_or_default();
        w.text.len()
    })
}
#[no_mangle]
pub extern "C" fn pq_save_text() -> *const u8 {
    with(std::ptr::null(), |w| w.text.as_ptr())
}

/// Mistakes in the scripts, for the page to show in the console: like pq_save_len.
#[no_mangle]
pub extern "C" fn pq_errors_len() -> usize {
    with(0, |w| {
        w.text = w.game.world.borrow_mut().errors.drain(..).collect::<Vec<_>>().join("\n").into_bytes();
        w.text.len()
    })
}

/// For the tests: what is going on, as JSON. Like pq_save_len.
#[no_mangle]
pub extern "C" fn pq_state_len() -> usize {
    with(0, |w| {
        let g = w.game.world.borrow();
        let (x, y) = g.player_tile();
        w.text = format!("{{\"map\":{:?},\"x\":{x},\"y\":{y},\"hp\":{},\"title\":{}}}", if g.title.is_some() { "" } else { g.cur_map().name.as_str() }, g.hp, g.title.is_some()).into_bytes();
        w.text.len()
    })
}

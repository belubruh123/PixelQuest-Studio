//! Weapons, shields, clothes and hats on the player (the items are in items.rs).
//!
//! What is worn has a second picture: how it looks on the player. That picture is a
//! normal sprite of 8 frames (like a character: down, up, left, right, two steps each)
//! that is drawn over or under the player, 32x32 with the player standing at the bottom
//! in the middle, so horns and hats can stick out.

use crate::gfx;
use crate::items::{self, Item, Kind};
use crate::project::{alpha, Img, Project, SpriteKind};

/// An item that can be worn.
pub fn find<'a>(proj: &'a Project, item: &str) -> Option<&'a Item> {
    items::find(proj, item).filter(|i| i.kind.worn())
}

/// The weapon in the hand.
pub fn weapon<'a>(proj: &'a Project, worn: &[String]) -> Option<&'a Item> {
    worn.iter().filter_map(|w| find(proj, w)).find(|i| i.kind == Kind::Weapon)
}

/// Put `item` on: whatever was in its place goes off.
pub fn put_on(proj: &Project, worn: &mut Vec<String>, item: &str) -> bool {
    let Some(g) = find(proj, item) else { return false };
    let (slot, name) = (g.kind, g.name.clone());
    worn.retain(|w| find(proj, w).is_some_and(|o| o.kind != slot));
    worn.push(name);
    true
}

/// Added up: what the weapon adds to a hit (`weapon`), or how many hits out of 100 the rest stops.
pub fn total(proj: &Project, worn: &[String], weapon: bool) -> i32 {
    let sum: i32 = worn.iter().filter_map(|w| find(proj, w)).filter(|g| (g.kind == Kind::Weapon) == weapon).map(|g| g.power).sum();
    if weapon { sum } else { sum.clamp(0, 90) }
}

/// The player's picture with everything that is worn. `frame` is 0..8 (down, up, left, right).
/// The result stands like `hero`: at the bottom in the middle. `busy`: the weapon is being swung, so it's not in the hand.
pub fn dress(proj: &Project, worn: &[String], hero: &Img, frame: usize, busy: bool) -> Img {
    let look = |slot: Kind| -> Option<&Img> {
        let g = worn.iter().filter_map(|w| find(proj, w)).find(|g| g.kind == slot)?;
        let s = &proj.sprites[proj.sprite_index(&g.look)?];
        if s.kind == SpriteKind::Character { s.frames.get(frame) } else { None }.or(s.frames.first())
    };
    let (weapon, shield, body, head) = (if busy { None } else { look(Kind::Weapon) }, look(Kind::Shield), look(Kind::Body), look(Kind::Head));
    let me = Some(hero);
    // from back to front
    let order = match frame / 2 {
        0 => [me, body, head, weapon, shield],
        1 => [weapon, shield, me, body, head],
        2 => [weapon, me, body, head, shield],
        _ => [shield, me, body, head, weapon],
    };
    let w = order.iter().flatten().map(|i| i.w).max().unwrap_or(16);
    let h = order.iter().flatten().map(|i| i.h).max().unwrap_or(16);
    let mut out = Img::new(w, h);
    for img in order.into_iter().flatten() {
        let (ox, oy) = ((w - img.w) / 2, h - img.h);
        for y in 0..img.h {
            for x in 0..img.w {
                let c = img.px[y * img.w + x];
                if alpha(c) > 0 {
                    let o = &mut out.px[(y + oy) * w + x + ox];
                    *o = if alpha(c) == 255 || alpha(*o) == 0 { c } else { gfx::blend(*o, c) | 0xff };
                }
            }
        }
    }
    out
}

/// The weapon while it is swung: it points to `deg` (0 = right, 90 = down), held at (ox, oy).
/// Two pictures are used so that no dot gets bent: the look (drawn upright) for straight, the item
/// picture (handle at the bottom left, tip at the top right) for slanted.
pub fn draw_swung(fb: &mut gfx::Frame, proj: &Project, g: &Item, ox: f32, oy: f32, deg: f32) -> bool {
    let quarter = (deg / 45.0).round() as i32;
    let pic = |name: &str| proj.sprite_index(name).map(|i| proj.sprites[i].thumb());
    let (img, turn, hand) = match (pic(&g.look), items::pic(proj, &g.name).map(|i| proj.sprites[i].thumb())) {
        // the hand of the player in the first picture of a look, standing at the bottom in the middle
        (Some(i), _) if quarter % 2 == 0 => (i, quarter * 45 + 90, (i.w as i32 / 2 - 5, i.h as i32 - 4)),
        (_, Some(i)) => (i, quarter * 45 + 45, ((i.w as f32 * 0.18) as i32, (i.h as f32 * 0.82) as i32)),
        (Some(i), None) => (i, quarter * 45 + 90, (i.w as i32 / 2 - 5, i.h as i32 - 4)),
        _ => return false,
    };
    let (s, c) = (turn as f32).to_radians().sin_cos();
    let reach = (img.w + img.h) as i32;
    for dy in -reach..=reach {
        for dx in -reach..=reach {
            let (x, y) = (dx as f32, dy as f32);
            let (u, v) = ((x * c + y * s).round() as i32 + hand.0, (y * c - x * s).round() as i32 + hand.1);
            if u >= 0 && v >= 0 && (u as usize) < img.w && (v as usize) < img.h {
                let col = img.px[v as usize * img.w + u as usize];
                if alpha(col) > 0 {
                    fb.put(ox as i32 + dx, oy as i32 + dy, col);
                }
            }
        }
    }
    true
}

//! What the numbers mean, in plain words. Everything that hurts or heals counts in health
//! points: one point is half a heart of the player, or one point on the health bar of a monster.

use crate::items::{self, Item, Kind};
use crate::project::{Object, Project};

/// "1½ hearts" for 3 points.
pub fn hearts(n: f64) -> String {
    let half = n.abs().round() as i64;
    match (half / 2, half % 2) {
        (0, 0) => "nothing".into(),
        (0, _) => "½ heart".into(),
        (1, 0) => "1 heart".into(),
        (w, 0) => format!("{w} hearts"),
        (w, _) => format!("{w}½ hearts"),
    }
}

fn times(n: i64, one: &str, more: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {more}") }
}

fn param(o: &Object, key: &str) -> f64 {
    crate::behaviors::parse_num(&o.param(key))
}

/// The monsters of the game, each kind once: (name, health), the weak ones first.
fn monsters(p: &Project) -> Vec<(&str, i64)> {
    let mut v: Vec<(&str, i64)> = vec![];
    for o in p.maps.iter().flat_map(|m| &m.objects).filter(|o| o.behavior == "enemy") {
        let hp = param(o, "health").round().max(1.0) as i64;
        if !v.iter().any(|x| x.0 == o.name) {
            v.push((&o.name, hp));
        }
    }
    v.sort_by_key(|x| x.1);
    v
}

/// How hard the player hits with this weapon.
pub fn hit(p: &Project, w: Option<&Item>) -> i64 {
    let own = p.settings.attack.max(1) as f64;
    let more = w.map_or(0.0, |w| w.power as f64 + w.bonus.get("attack").copied().unwrap_or(0.0));
    ((own + more).round() as i64).max(1)
}

/// The best weapon the player could have, to compare with.
fn some_weapon(p: &Project) -> Option<&Item> {
    let start = p.items.iter().filter(|i| i.kind == Kind::Weapon && items::start_count(p, &i.name) > 0).max_by_key(|i| i.power);
    start.or(p.items.iter().filter(|i| i.kind == Kind::Weapon).min_by_key(|i| i.power))
}

/// Under the damage of a weapon.
pub fn weapon(p: &Project, w: &Item) -> String {
    let n = hit(p, Some(w));
    let own = p.settings.attack.max(1);
    let mut o = format!("One hit takes {n} health away");
    if own > 1 || w.bonus.contains_key("attack") {
        o += &format!(" (the player's own attack of {own} is counted in)");
    }
    o.push('.');
    let all = monsters(p);
    let some: Vec<String> = pick(&all).into_iter().map(|(name, hp)| format!("{name} ({hp} health): {}", times((hp + n - 1) / n, "hit", "hits"))).collect();
    if !some.is_empty() {
        o += &format!(" Your monsters fall after: {}.", some.join(", "));
    }
    o
}

/// The weakest, one in the middle and the strongest.
fn pick<'a>(v: &[(&'a str, i64)]) -> Vec<(&'a str, i64)> {
    let mut o: Vec<(&str, i64)> = vec![];
    for k in [0, v.len() / 2, v.len().saturating_sub(1)] {
        if let Some(x) = v.get(k).filter(|x| !o.iter().any(|y| y.1 == x.1)) {
            o.push(*x);
        }
    }
    o
}

/// Under the damage of a monster: what its touch does to the player.
pub fn touch(p: &Project, n: f64) -> String {
    if n <= 0.0 {
        return "It can't hurt the player.".into();
    }
    let hp = p.settings.max_hp.max(1) as i64;
    let k = (hp as f64 / n.round().max(1.0)).ceil() as i64;
    format!("Each hit takes {}. The player has {} and falls after {}.", hearts(n), hearts(hp as f64), times(k, "hit", "hits"))
}

/// Under the health of a monster: how long the fight takes.
pub fn health(p: &Project, hp: f64) -> String {
    let hp = hp.round().max(1.0) as i64;
    let w = some_weapon(p);
    let n = hit(p, w);
    let with = w.map_or("the bare sword".to_string(), |w| w.name.clone());
    format!("Falls after {} with {with} (it takes {n} each time).", times((hp + n - 1) / n, "hit", "hits"))
}

/// Under the armor of clothes and shields, and the defense of the player.
pub fn armor(n: f64) -> String {
    let n = n.round().clamp(0.0, 90.0) as i64;
    match n {
        0 => "It stops nothing.".into(),
        _ => format!("{n} of 100 hits do nothing at all. The others hurt as usual."),
    }
}

pub fn speed(p: &Project, n: f64) -> &'static str {
    let k = n / p.settings.player_speed.max(0.1) as f64;
    match k {
        k if k <= 0.0 => "stands still",
        k if k < 0.3 => "very slow",
        k if k < 0.65 => "slow",
        k if k < 0.95 => "a bit slower than the player",
        k if k < 1.05 => "as fast as the player",
        _ => "faster than the player",
    }
}

pub fn chance(n: f64) -> String {
    match n.round() as i64 {
        i64::MIN..=0 => "never".into(),
        100.. => "always".into(),
        n if 100 % n == 0 => format!("1 time out of {}", 100 / n),
        n if n % 10 == 0 => format!("{} times out of 10", n / 10),
        n => format!("{n} times out of 100"),
    }
}

/// The words under a setting of a thing on the map.
pub fn setting(p: &Project, behavior: &str, key: &str, val: &str) -> Option<String> {
    let n = crate::behaviors::parse_num(val);
    Some(match (behavior, key) {
        ("enemy", "health") => health(p, n),
        ("enemy", "damage") => touch(p, n),
        ("enemy", "speed") => format!("{} squares per second: {}.", crate::js::num(n), speed(p, n)),
        ("enemy", "sees") => format!("It notices the player {} away.", times(n.round() as i64, "square", "squares")),
        ("enemy", "xp") if !p.settings.levels => "Does nothing now: levels are off (Game tab).".into(),
        ("enemy", "xp") => format!("The first new level needs {} XP: {} like this one.", p.settings.xp_needed, times((p.settings.xp_needed as f64 / n.max(1.0)).ceil() as i64, "monster", "monsters")),
        _ => return None,
    })
}

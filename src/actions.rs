//! The code behind the action parts: the player's buttons, monsters, pots, bushes and
//! shutter doors. The game really runs this code (it is not a description of it), the
//! Scripts tab shows it, and "Change this code" gives you a copy to edit.

use crate::behaviors::{ENEMY_AIS, SHUTTER_OPENS};
use std::collections::BTreeMap;

/// What the player does. `settings`: what was chosen in Game > Action.
pub const PLAYER: &str = r#"// THE PLAYER. This is the real code behind your buttons. Change anything!

// May I do this move? It must be switched on (Game > Action), and it may need an item first.
canUse(on, item) {
  return on && (!item || player.has(item))
}

// The Z button
pressZ() {
  const front = inFront()        // "monster", "pot", "bush", "thing" or nothing
  if (player.carrying) {
    toss()                       // throw the pot I'm holding
  } else if (front == "pot") {
    lift()                       // pick the pot up
  } else if (front == "thing") {
    use()                        // talk to it, read it, open it...
  } else if (player.weapon || canUse(settings.sword, settings.swordItem)) {
    swing()                      // the way the weapon says (Items tab)
  }
}

// The V button: the item you chose last in the item menu
pressV() {
  useItem()
}

// The C button
pressC() {
  if (canUse(settings.jump, settings.jumpItem)) jump()
}

// A monster or a rock hits me. amount is in half hearts, effect is poison, burn... if it has one.
hurt(amount, effect) {
  if (chance(armor())) {         // armor() = how many hits out of 100 my gear stops
    sound("bump")                // stopped!
    player.emote("!")
  } else {
    player.hurt(amount)
    player.status(effect)
  }
}

// I have enough XP for the next level (when levels are switched on in Game > Action).
levelUp() {
  player.maxHealth += 2
  player.health = player.maxHealth
  if (player.level % 2 == 0) player.attack += 1
  sound("secret")
  notify(`Level ${player.level}!`)
}
"#;

const FIGHT: &str = r#"
// The player and I bump into each other.
touchPlayer() {
  hurtPlayer(me.damage, me.effect)
}

// The sword (or a thrown pot) hits me.
hit(strength) {
  me.hurt(strength)          // at 0 health, defeated() runs
}

// I ran out of health.
defeated() {
  drop(me.drops)
  player.xp += me.xp
  if (me.once) stayDefeated()   // don't come back (for bosses)
}
"#;

const MOVES: [&str; 7] = [
    // Wander and chase
    r#"// Runs all the time (60 times a second) while I'm on the screen.
update(dt) {
  if (seesPlayer(me.sees)) {
    chase(me.speed)
  } else {
    wander(me.speed / 2)
  }
}
"#,
    // Chase
    r#"// Runs all the time (60 times a second) while I'm on the screen.
update(dt) {
  if (seesPlayer(me.sees * 1.6)) {
    chase(me.speed)
  } else {
    stay()
  }
}
"#,
    // Wander
    r#"// Runs all the time (60 times a second) while I'm on the screen.
update(dt) {
  wander(me.speed / 2)
}
"#,
    // Shoot rocks
    r#"let rest = 1                 // seconds until I may shoot again

// Runs all the time (60 times a second) while I'm on the screen.
update(dt) {
  rest -= dt
  if (rest <= 0 && seesPlayer(me.sees) && linedUp()) {
    stay()
    shoot()                  // it flies at the player: "It throws" in the Map tab, or a rock
    rest = 1.6 + Math.random() * 0.8
  } else if (rest > 1.2) {
    stay()                   // catch my breath after a shot
  } else {
    wander(me.speed * 0.4)
  }
}
"#,
    // Fly (bat)
    r#"start() {
  fly()                      // fly over walls and holes
}

// Runs all the time (60 times a second) while I'm on the screen.
update(dt) {
  if (seesPlayer(me.sees)) {
    chase(me.speed, 0.7)     // 0.7 = how much I wobble on the way
  } else {
    circleHome(me.speed / 2)
  }
}
"#,
    // Charge (boss)
    r#"let doing = "look"           // "look", then "aim", then "charge"
let timer = 1                // seconds left of what I'm doing

// Runs all the time (60 times a second) while I'm on the screen.
update(dt) {
  timer -= dt
  if (doing == "look") {
    if (seesPlayer(me.sees)) {
      chase(me.speed * 0.35) // creep closer
      if (timer <= 0) next("aim", 0.5)
    } else {
      stay()
    }
  } else if (doing == "aim") {
    stay()                   // hold still: a warning before the charge!
    if (timer <= 0) {
      next("charge", 0.9)
      sound("shoot")
      chase(me.speed * 3.2)  // run this way until I do something else
    }
  } else if (hitWall()) {
    shake(0.25)
    sound("bump")
    stay()
    next("look", 1.4)
  } else if (timer <= 0) {
    stay()
    next("look", 1.2)
  }
}

next(what, seconds) {
  doing = what
  timer = seconds
}
"#,
    // Stand still
    r#"// Runs all the time (60 times a second) while I'm on the screen.
update(dt) {
  stay()
}
"#,
];

pub const POT: &str = r#"// Pot: the player lifts and throws it (see lift and toss in the Player script).

// The sword hits me.
hit(strength) {
  smash()
}

// I'm in pieces: hit by the sword, or thrown.
broken() {
  drop(me.drops)
}
"#;

pub const BUSH: &str = r#"// Bush: blocks the way until the sword cuts it.

// The sword hits me.
hit(strength) {
  smash()
}

// I'm cut.
broken() {
  drop(me.drops)
}
"#;

const SHUTTER_ROOM: &str = r#"// Shutter door: shut while the player is in this room with monsters.
// Beat them all and it opens.
update(dt) {
  if (playerInRoom() && monstersInRoom() > 0) {
    closeDoor()
  } else {
    openDoor()
  }
}
"#;

const SHUTTER_EVENT: &str = r#"// Shutter door: shut until an event happens. me.event is the event's name.
// Something has to fire it: a beaten monster, a switch, or fire("name") in a script.
update(dt) {
  if (happened(me.event)) {
    openDoor()
  } else {
    closeDoor()
  }
}
"#;

/// Objects whose moves are part of the action (fighting, lifting, shutting).
/// Their own code goes on top of the ready-made code: what you don't write keeps working.
pub fn is_action(behavior: &str) -> bool {
    matches!(behavior, "enemy" | "pot" | "bush" | "shutter")
}

/// The ready-made code of an action object with these settings.
pub fn code(behavior: &str, params: &BTreeMap<String, String>) -> String {
    let v = |k: &str| params.get(k).map(|s| s.as_str()).unwrap_or("");
    match behavior {
        "enemy" => {
            let ai = ENEMY_AIS.iter().position(|a| *a == v("moves")).unwrap_or(0);
            format!("// Monster: {}\n// Its settings from the Map tab: me.speed, me.sees, me.damage...\n\n{}{FIGHT}", ENEMY_AIS[ai], MOVES[ai])
        }
        "pot" => POT.into(),
        "bush" => BUSH.into(),
        "shutter" if v("opens") == SHUTTER_OPENS[1] => SHUTTER_EVENT.into(),
        "shutter" => SHUTTER_ROOM.into(),
        _ => String::new(),
    }
}

//! Blocks: a script as sentences you drag together. "If the player has [Key]".
//!
//! There is only one script: the JavaScript text. Blocks are read from it (`Doc::read`) and
//! written back to it (`Doc::write`), so you can switch between blocks and code at any time.
//! One table (`DEFS`) says for every block how the sentence goes and what its code looks like;
//! reading and writing both use it. Code there is no sentence for stays as it is, in a block
//! that shows the code.

use super::*;

// ---------------------------------------------------------------------------
// The table
// ---------------------------------------------------------------------------

/// What can stand in the empty place of a sentence.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum K {
    Num,
    /// Health points: 2 of them are one heart.
    Health,
    Percent,
    Seconds,
    Steps,
    /// Tiles per second.
    Speed,
    Text,
    Item,
    /// Somebody: me, the player, somebody on the map.
    Who,
    /// A thing or a monster that is on one of the maps.
    Monster,
    /// Somebody, or a spot.
    Place,
    Spot,
    Map,
    Dir,
    /// A direction, or somebody to look at.
    Look,
    Effect,
    /// Several effects: { poison: 4 }
    Effects,
    Drops,
    Sound,
    Song,
    Pic,
    Event,
    Dialog,
    Scene,
    Screen,
    Anim,
    Emote,
    Sky,
    Yes,
    Any,
    /// Something that can change: gold, health, your own values.
    Var,
    /// A new name.
    Name,
    /// The part of somebody: health, speed...
    Of,
    Math,
    Compare,
    /// A list of items, answers...
    Items,
    Texts,
    /// Somebodies: monsters().
    List,
    /// let or const: not shown.
    Hidden,
}

/// The colors and the drawers of the toolbox.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum G {
    Talk,
    Player,
    Move,
    Fight,
    Look,
    Story,
    Flow,
    Memory,
    Moves,
    Own,
}

impl G {
    pub const ALL: [G; 10] = [G::Talk, G::Player, G::Move, G::Look, G::Fight, G::Story, G::Flow, G::Memory, G::Moves, G::Own];
    pub fn name(self) -> &'static str {
        match self {
            G::Talk => "💬 Talk",
            G::Player => "🎒 Give, take, change",
            G::Move => "🚶 Move",
            G::Fight => "⚔ Fight",
            G::Look => "✨ Look and sound",
            G::Story => "🎬 Story",
            G::Flow => "🔀 If and repeat",
            G::Memory => "🔖 Remember",
            G::Moves => "🎮 Player's moves",
            G::Own => "⭐ My own blocks",
        }
    }
    pub fn color(self) -> u32 {
        match self {
            G::Talk => 0x2f7f86ff,
            G::Player => 0x3f8a4eff,
            G::Move => 0x3f6fb5ff,
            G::Fight => 0xa8434cff,
            G::Look => 0x7a55a8ff,
            G::Story => 0x9a4f86ff,
            G::Flow => 0xb3742cff,
            G::Memory => 0x92832aff,
            G::Moves => 0x4a7a70ff,
            G::Own => 0x66677aff,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    /// Does something.
    Do,
    /// Has other blocks inside; with `true` also an "otherwise".
    Around(bool),
    /// Is a number, a text or somebody.
    Val,
    /// Is yes or no.
    Yes,
}

pub struct Slot {
    pub name: &'static str,
    pub kind: K,
    /// What a new block has here, as code.
    pub new: &'static str,
}

pub struct Def {
    pub id: &'static str,
    pub group: G,
    pub shape: Shape,
    /// The sentence. {name} is a place to fill.
    pub words: &'static str,
    /// The code. The first one that fits is written; all of them are read.
    /// Behind ;; stands what a place is when the code doesn't have it.
    pub js: &'static [&'static str],
    pub slots: &'static [Slot],
    pub help: &'static str,
    /// Only shown when somebody looks for it.
    pub rare: bool,
}

const fn s(name: &'static str, kind: K, new: &'static str) -> Slot {
    Slot { name, kind, new }
}
const fn b(id: &'static str, group: G, words: &'static str, js: &'static [&'static str], slots: &'static [Slot], help: &'static str) -> Def {
    Def { id, group, shape: Shape::Do, words, js, slots, help, rare: false }
}
const fn r(id: &'static str, group: G, words: &'static str, js: &'static [&'static str], slots: &'static [Slot], help: &'static str) -> Def {
    Def { id, group, shape: Shape::Do, words, js, slots, help, rare: true }
}
const fn a(id: &'static str, group: G, other: bool, words: &'static str, slots: &'static [Slot], help: &'static str) -> Def {
    Def { id, group, shape: Shape::Around(other), words, js: &[], slots, help, rare: false }
}
const fn v(id: &'static str, group: G, words: &'static str, js: &'static [&'static str], slots: &'static [Slot], help: &'static str) -> Def {
    Def { id, group, shape: Shape::Val, words, js, slots, help, rare: false }
}
const fn y(id: &'static str, group: G, words: &'static str, js: &'static [&'static str], slots: &'static [Slot], help: &'static str) -> Def {
    Def { id, group, shape: Shape::Yes, words, js, slots, help, rare: false }
}

use K::*;
const WHO: Slot = s("who", K::Who, "me");

pub static DEFS: &[Def] = &[
    // ---------------------------------------------------------------- talk
    b("say", G::Talk, "Say {text}", &["say($text)"], &[s("text", Text, "\"Hello!\"")], "Shows a text box. The game waits until it is read."),
    b("who says", G::Talk, "{who} says {text}", &["$who.say($text)"], &[s("who", Who, "find(\"\")"), s("text", Text, "\"Hello!\"")], "Somebody else says it: the name stands above the text."),
    b("say as", G::Talk, "Say {text} with the name {name}", &["say($text, $name)"], &[s("text", Text, "\"Hello!\""), s("name", Text, "\"???\"")], "Another name stands above the text. Leave it empty for a text without a name."),
    r("say lines", G::Talk, "Say {text}, line by line", &["sayLines($text)"], &[s("text", Any, "[\"Hello!\", \"Nice to see you.\"]")], "Every line gets its own text box."),
    b("notify", G::Talk, "Show {text} for a moment", &["notify($text)"], &[s("text", Text, "\"A door opened\"")], "A small text at the top. The game doesn't wait."),
    b("shop", G::Talk, "Open a shop with {items}", &["shop(...$items)", "shop($items)"], &[s("items", Items, "[\"Apple\"]")], "The player can buy these. The price is in the Items tab."),
    b("talk", G::Talk, "Play the dialog {dialog}", &["talk($dialog)"], &[s("dialog", Dialog, "\"\"")], "A talk with choices, made in Story > Dialogs."),
    // ---------------------------------------------------------------- give, take, change
    b("give", G::Player, "The player gets {n} × {item}", &["player.give($item) ;;n=1", "player.give($item, $n)", "give($item) ;;n=1", "give($item, $n)"], &[s("n", Num, "1"), s("item", Item, "\"Apple\"")], "Puts it in the bag, and shows it above the player's head."),
    b("take", G::Player, "The player loses {n} × {item}", &["player.take($item) ;;n=1", "player.take($item, $n)", "take($item) ;;n=1", "take($item, $n)"], &[s("n", Num, "1"), s("item", Item, "\"Apple\"")], "Takes it out of the bag."),
    b("heal", G::Player, "{who} gets {n} health back", &["$who.heal($n)", "heal($n) ;;who=player"], &[s("who", Who, "player"), s("n", Health, "2")], "Never more than the full health."),
    b("heal all", G::Player, "{who} gets all health back", &["$who.heal()", "heal() ;;who=player"], &[s("who", Who, "player")], "Full health again."),
    b("hurt", G::Player, "{who} loses {n} health", &["$who.hurt($n)"], &[s("who", Who, "player"), s("n", Health, "1")], "Takes health away. A monster (or a thing with health) is beaten at 0; at 0 the player falls."),
    b("status", G::Player, "{who} gets {effect} for {sec} seconds", &["$who.status($effect, $sec)", "status($effect, $sec) ;;who=player"], &[s("who", Who, "player"), s("effect", Effect, "\"fast\""), s("sec", Seconds, "10")], "poison and burn take health, freeze and slow stop, fast, strong, shield and regen help."),
    r("statuses", G::Player, "{who} gets these effects: {effects}", &["$who.status($effects)"], &[s("who", Who, "player"), s("effects", Effects, "{ poison: 4 }")], "Several effects at the same time."),
    b("wear", G::Player, "The player puts on {item}", &["player.wear($item)", "wear($item)"], &[s("item", Item, "\"\"")], "A weapon, a shield, clothes or a hat that is in the bag."),
    r("take off", G::Player, "The player takes off {item}", &["player.takeOff($item)"], &[s("item", Item, "\"\"")], "It goes back into the bag."),
    // ---------------------------------------------------------------- move
    b("walk", G::Move, "{who} walks {dir} {n} steps", &["$who.walk($dir, $n)", "$who.walk($dir) ;;n=1", "walk($dir, $n) ;;who=me", "walk($dir) ;;who=me;;n=1"], &[WHO, s("dir", Dir, "\"up\""), s("n", Steps, "3")], "One step is one square. The rest of the script waits until it is there."),
    b("walk to", G::Move, "{who} walks to {to}", &["$who.walk($to)", "walk($to) ;;who=me"], &[WHO, s("to", Place, "player")], "Walks there, around walls: to somebody, or to a spot (Map tab > Spots)."),
    b("face", G::Move, "{who} looks at {to}", &["$who.face($to)", "facePlayer() ;;who=me;;to=player", "face($to) ;;who=me"], &[WHO, s("to", Look, "player")], "Turns around: to somebody, or up, down, left, right."),
    b("place", G::Move, "{who} is suddenly at {to}", &["$who.go($to)"], &[s("who", Who, "me"), s("to", Place, "\"\"")], "Without walking. Takes a spot or somebody."),
    b("go map", G::Move, "The player goes to the map {map}, to the spot {spot}", &["player.go($map, $spot)", "go($map, $spot)"], &[s("map", Map, "\"\""), s("spot", Spot, "\"\"")], "Another map. Make spots with the Spots tool in the Map tab."),
    r("go map xy", G::Move, "The player goes to the map {map}, to the square {x} {y}", &["player.go($map, $x, $y)", "go($map, $x, $y)"], &[s("map", Map, "\"\""), s("x", Num, "5"), s("y", Num, "5")], "Squares are counted from the top left corner. A spot is easier: you put it on the map with the mouse."),
    b("hop", G::Move, "{who} hops", &["$who.hop()", "hop() ;;who=me"], &[WHO], "A small jump of joy."),
    r("movebyset", G::Move, "{who} jumps to the square {x} {y} at once", &["$who.go($x, $y)"], &[WHO, s("x", Num, "5"), s("y", Num, "5")], "Squares are counted from the top left corner."),
    // ---------------------------------------------------------------- look and sound
    b("hide", G::Look, "{who} disappears", &["$who.hide()", "hide() ;;who=me"], &[WHO], "Nobody can see it, touch it or talk to it."),
    b("show", G::Look, "{who} appears again", &["$who.show()", "show() ;;who=me"], &[WHO], "Brings back what disappeared."),
    b("spawn", G::Look, "A new {name} appears here", &["spawn($name)"], &[s("name", Monster, "\"\"")], "One more, like the monster or the thing that is on one of the maps."),
    r("spawn at", G::Look, "A new {name} appears at the square {x} {y}", &["spawn($name, $x, $y)"], &[s("name", Monster, "\"\""), s("x", Num, "5"), s("y", Num, "5")], "One more, like the monster or the thing that is on one of the maps."),
    b("emote", G::Look, "{who} shows {emote} above the head", &["$who.emote($emote)", "emote($emote) ;;who=me", "emote() ;;who=me;;emote=\"!\""], &[WHO, s("emote", Emote, "\"heart\"")], "! ? heart, music, sleep, ..."),
    b("anim", G::Look, "{who} moves like this: {style}", &["$who.anim($style)", "anim($style) ;;who=me"], &[WHO, s("style", Anim, "\"bounce\"")], "Over and over, until it gets the style \"stop\"."),
    b("sprite", G::Look, "{who} looks like {pic}", &["$who.sprite = $pic", "$who.sprite($pic)", "sprite($pic) ;;who=me"], &[WHO, s("pic", Pic, "\"\"")], "Another picture."),
    r("frame", G::Look, "{who} shows its picture number {n}", &["$who.frame = $n", "frame($n) ;;who=me"], &[WHO, s("n", Num, "2")], "A lever has two pictures, for example: 1 and 2."),
    b("glow", G::Look, "{who} shines {n} squares far", &["$who.glow($n)", "glow($n) ;;who=me"], &[s("who", Who, "player"), s("n", Num, "5")], "Light in the dark. 0 switches it off."),
    b("sound", G::Look, "Play the sound {sound}", &["sound($sound)"], &[s("sound", Sound, "\"secret\"")], ""),
    b("music", G::Look, "Play the song {song}", &["music($song)"], &[s("song", Song, "\"\"")], "Over and over. Songs are made in the Music tab."),
    b("music stop", G::Look, "Stop the music", &["music()"], &[], ""),
    b("sky", G::Look, "The weather or light becomes {sky}", &["sky($sky)"], &[s("sky", Sky, "\"snow\"")], "Snow, rain, leaves... or day, evening, night, dark."),
    b("sky back", G::Look, "The weather and light are normal again", &["sky()"], &[], "As it is set in the Map tab."),
    b("shake", G::Look, "The screen shakes for {sec} seconds", &["shake($sec)"], &[s("sec", Seconds, "0.5")], ""),
    r("fade out", G::Look, "The screen gets dark", &["fadeOut()"], &[], "Don't forget to make it light again."),
    r("fade in", G::Look, "The screen gets light again", &["fadeIn()"], &[], ""),
    // ---------------------------------------------------------------- fight
    b("chase", G::Fight, "{who} runs after the player, speed {speed}", &["$who.chase($speed)", "chase($speed) ;;who=me"], &[WHO, s("speed", Speed, "me.speed")], "Speed is in squares per second. The player walks 5."),
    r("chase wobble", G::Fight, "{who} flies after the player, speed {speed}, wobbling {wobble}", &["$who.chase($speed, $wobble)", "chase($speed, $wobble) ;;who=me"], &[WHO, s("speed", Speed, "me.speed"), s("wobble", Num, "0.7")], "0 flies straight, 1 wobbles a lot."),
    b("wander", G::Fight, "{who} walks around, speed {speed}", &["$who.wander($speed)", "wander($speed) ;;who=me"], &[WHO, s("speed", Speed, "me.speed")], "Here and there, without a goal."),
    b("stay", G::Fight, "{who} stands still", &["$who.stay()", "stay() ;;who=me"], &[WHO], ""),
    r("fly", G::Fight, "{who} flies over walls and holes", &["$who.fly()", "fly() ;;who=me"], &[WHO], ""),
    r("circle home", G::Fight, "{who} circles around its home, speed {speed}", &["$who.circleHome($speed)", "circleHome($speed) ;;who=me"], &[WHO, s("speed", Speed, "me.speed")], ""),
    b("shoot", G::Fight, "{who} throws something at the player", &["$who.shoot()", "shoot() ;;who=me"], &[WHO], "What it throws is set in the Map tab. Without a setting it is a rock."),
    r("shoot pic", G::Fight, "Throw {pic} {dir}, it takes {n} health", &["shoot($dir, $n, $pic)", "$who.shoot($dir, $n, $pic)"], &[s("pic", Pic, "\"Red Heart\""), s("dir", Look, "null"), s("n", Health, "2")], "Straight ahead when no direction is chosen."),
    b("freeze", G::Fight, "{who} is frozen for {sec} seconds", &["$who.freeze($sec)", "freeze($sec) ;;who=me"], &[s("who", Who, "me"), s("sec", Seconds, "2")], "It can't move, and it can't hurt anybody."),
    b("hurt player", G::Fight, "Hit the player: takes {n} health", &["$who.hurtPlayer($n)", "hurtPlayer($n)"], &[s("n", Health, "1")], "Like a hit of a monster: armor can stop it, and the player is pushed back."),
    b("hurt player with", G::Fight, "Hit the player: takes {n} health and gives {effects}", &["$who.hurtPlayer($n, $effects)", "hurtPlayer($n, $effects)"], &[s("n", Health, "1"), s("effects", Effects, "{ poison: 4 }")], "Like a hit of a monster, and the player also gets an effect."),
    b("drop my", G::Fight, "Leave behind what is set in \"It leaves\"", &["drop(me.drops)"], &[], "The list with the chances, in the Map tab or at the top of the script."),
    b("drop", G::Fight, "{n} × {item} falls on the ground", &["drop($item) ;;n=1", "drop($item, $n)", "$who.drop($item) ;;n=1"], &[s("n", Num, "1"), s("item", Item, "\"Gold\"")], "It pops out and lies there until the player picks it up."),
    b("drop sky", G::Fight, "{n} × {item} falls out of the sky at {place}", &["drop($item, $n, $place)"], &[s("n", Num, "1"), s("item", Item, "\"Gold\""), s("place", Place, "player")], "It comes down from high up, bounces, and lies there until the player picks it up."),
    r("drop list", G::Fight, "Leave behind {drops}", &["drop($drops)"], &[s("drops", Drops, "{ Heart: 25, Gold: [50, 3] }")], "Each with its own chance."),
    b("smash", G::Fight, "{who} breaks into pieces", &["$who.smash()", "smash() ;;who=me"], &[WHO], ""),
    r("open", G::Look, "{who} opens", &["$who.open()"], &[WHO], "Doors, chests and gates show their open picture, and nothing is in the way any more."),
    r("close", G::Look, "{who} shuts", &["$who.close()"], &[WHO], ""),
    b("stay defeated", G::Fight, "{who} never comes back", &["$who.stayDefeated()", "stayDefeated() ;;who=me"], &[WHO], "Other monsters are back when the player returns to the map."),
    r("door open", G::Fight, "Open this door", &["openDoor()"], &[], ""),
    r("door close", G::Fight, "Shut this door", &["closeDoor()"], &[], ""),
    // ---------------------------------------------------------------- story
    b("fire", G::Story, "The event {event} happens", &["fire($event)"], &[s("event", Event, "\"\"")], "Doors, people and scenes can wait for an event. The game remembers it."),
    r("unfire", G::Story, "Forget that the event {event} happened", &["unfire($event)"], &[s("event", Event, "\"\"")], ""),
    b("scene", G::Story, "Play the scene {scene}", &["playScene($scene)"], &[s("scene", Scene, "\"\"")], "A little film, made in Story > Scenes."),
    b("camera", G::Story, "The camera moves to {to} in {sec} seconds", &["cameraTo($to, $sec)"], &[s("to", Place, "\"\""), s("sec", Seconds, "2")], ""),
    b("camera back", G::Story, "The camera follows {who} again", &["cameraFollow($who)", "cameraFollow() ;;who=player"], &[s("who", Who, "player")], ""),
    b("card", G::Story, "Show the big title {text} for {sec} seconds", &["titleCard($text, $sec)", "titleCard($text) ;;sec=2"], &[s("text", Text, "\"Chapter 1\""), s("sec", Seconds, "2")], ""),
    b("open screen", G::Story, "Open the screen {screen}", &["game.open($screen)", "openScreen($screen)"], &[s("screen", Screen, "\"\"")], "A menu or a picture, made in the Screens tab."),
    r("close screen", G::Story, "Close the screen", &["game.close()"], &[], ""),
    r("screen text", G::Story, "On the screen {screen}, the part {part} says {text}", &["game.text($screen, $part, $text)"], &[s("screen", Screen, "\"\""), s("part", Text, "\"\""), s("text", Text, "\"\"")], ""),
    b("save", G::Story, "Save the game", &["game.save()"], &[], ""),
    b("the end", G::Story, "The end of the game: {text}", &["theEnd($text)", "game.end($text)", "theEnd() ;;text=\"Thanks for playing!\""], &[s("text", Text, "\"Thanks for playing!\"")], ""),
    // ---------------------------------------------------------------- if and repeat
    a("if", G::Flow, true, "If {yes}", &[s("yes", Yes, "player.has(\"Key\")")], "The blocks inside only run when it is true. The ones below \"otherwise\" run when it isn't."),
    b("wait", G::Flow, "Wait {sec} seconds", &["wait($sec)", "wait() ;;sec=1"], &[s("sec", Seconds, "1")], ""),
    a("after", G::Flow, false, "{sec} seconds later (the rest goes on)", &[s("sec", Seconds, "2")], "Doesn't stop the script: the blocks below run right away, the ones inside later."),
    a("repeat", G::Flow, false, "Repeat {n} times", &[s("n", Num, "3")], ""),
    a("each monster", G::Flow, false, "For every monster on the screen, called {name}", &[s("name", Name, "monster")], "The blocks inside run once for each of them."),
    a("each", G::Flow, false, "For everything in {list}, called {name}", &[s("list", List, "[\"Apple\", \"Bread\"]"), s("name", Name, "one")], "The blocks inside run once for each part of a list."),
    a("forever", G::Flow, false, "Again and again, forever", &[], "Put a wait or a walk inside."),
    a("while", G::Flow, false, "As long as {yes}", &[s("yes", Yes, "chance(50)")], "Again and again while it is true."),
    a("count", G::Flow, false, "Count {name} from 0, {n} times", &[s("name", Name, "i"), s("n", Num, "3")], "Like repeat, but you know which round it is."),
    b("stop", G::Flow, "Stop this script here", &[], &[], "Nothing below runs."),
    r("answer", G::Flow, "The answer is {value}", &[], &[s("value", Any, "1")], "For your own blocks: what it gives back."),
    r("break", G::Flow, "Leave the repeating", &[], &[], ""),
    r("continue", G::Flow, "Go on with the next round", &[], &[], ""),
    // ---------------------------------------------------------------- remember
    b("let", G::Memory, "Remember {value} as {name}", &[], &[s("value", Any, "1"), s("name", Name, "number"), s("how", Hidden, "let")], "Only for this script, until it ends. At the very top it stays as long as the player is on this map."),
    b("set", G::Memory, "{var} becomes {value}", &[], &[s("var", Var, "game.night"), s("value", Any, "true")], "Values of the game and of the player are saved with the game."),
    b("change", G::Memory, "{var} goes up by {n}", &[], &[s("var", Var, "player.gold"), s("n", Num, "1")], ""),
    b("less", G::Memory, "{var} goes down by {n}", &[], &[s("var", Var, "player.gold"), s("n", Num, "1")], ""),
    r("multiply", G::Memory, "{var} times {n}", &[], &[s("var", Var, "player.gold"), s("n", Num, "2")], ""),
    b("mark", G::Memory, "Remember forever that this is done", &["mark()"], &[], "Then ask: is this done already?"),
    r("memory set", G::Memory, "The game remembers {value} under the name {name}", &["set($name, $value)"], &[s("value", Any, "true"), s("name", Text, "\"met the king\"")], "Saved with the game."),
    r("memory add", G::Memory, "The memory {name} goes up by {n}", &["add($name) ;;n=1", "add($name, $n)"], &[s("name", Text, "\"gifts\""), s("n", Num, "1")], "Saved with the game."),
    // ---------------------------------------------------------------- the player's moves
    b("swing", G::Moves, "Swing the weapon", &["swing()", "player.swing()"], &[], "The way the weapon says it in the Items tab."),
    b("swing hard", G::Moves, "Swing the weapon, {n} times as hard", &["swing($n)", "player.swing($n)"], &[s("n", Num, "2")], ""),
    b("jump", G::Moves, "Jump", &["jump()", "player.jump()"], &[], ""),
    b("use front", G::Moves, "Talk to or use what is in front", &["use()"], &[], ""),
    b("lift", G::Moves, "Lift the pot in front", &["lift()"], &[], ""),
    b("toss", G::Moves, "Throw what I carry", &["toss()"], &[], ""),
    b("use item", G::Moves, "Use the item I chose last", &["useItem()"], &[], ""),
    b("use this", G::Moves, "Use the item {item}", &["player.use($item)", "useItem($item)"], &[s("item", Item, "\"\"")], ""),
    // ---------------------------------------------------------------- your own
    b("call", G::Own, "Do {name}", &[], &[s("name", Name, "")], "Runs one of your own blocks."),
    b("note", G::Own, "📝 {text}", &[], &[s("text", Hidden, "A note for myself")], "A note for you. The game doesn't read it."),
    b("code", G::Own, "JavaScript {code}", &[], &[s("code", Hidden, "")], "A line of code there is no block for."),
    // ================================================================ yes or no
    y("has", G::Player, "the player has {item}", &["player.has($item)", "has($item)"], &[s("item", Item, "\"Key\"")], ""),
    y("has n", G::Player, "the player has at least {n} × {item}", &["player.has($item, $n)", "has($item, $n)"], &[s("n", Num, "3"), s("item", Item, "\"Gold\"")], ""),
    y("can pay", G::Player, "the player can give {n} × {item} (and gives it)", &["player.take($item) ;;n=1", "player.take($item, $n)", "take($item) ;;n=1", "take($item, $n)"], &[s("n", Num, "1"), s("item", Item, "\"Gold\"")], "It is taken out of the bag right away. If there isn't enough, nothing happens and the answer is no."),
    y("once", G::Memory, "it is the first time", &["once()"], &[], "Yes the first time, and no ever after."),
    y("once for", G::Memory, "it is the first time for {name}", &["once($name)"], &[s("name", Text, "\"gift\"")], "Several first times in one script: each has its own name."),
    y("ask", G::Talk, "the player says yes to {text}", &["ask($text)"], &[s("text", Text, "\"Do you want it?\"")], "Shows the question with Yes and No."),
    y("chance", G::Flow, "luck says yes, {n} out of 100 times", &["chance($n)"], &[s("n", Percent, "50")], ""),
    y("compare", G::Flow, "{a} {op} {b}", &[], &[s("a", Any, "player.gold"), s("op", Compare, ">="), s("b", Any, "10")], ""),
    y("happened", G::Story, "the event {event} has happened", &["happened($event)"], &[s("event", Event, "\"\"")], ""),
    y("sees", G::Fight, "{who} sees the player (up to {n} squares)", &["$who.seesPlayer($n)", "seesPlayer($n) ;;who=me"], &[WHO, s("n", Num, "me.sees")], "No wall in between."),
    y("is", G::Player, "{who} has the effect {effect}", &["$who.is($effect)", "$who.hasStatus($effect)"], &[s("who", Who, "player"), s("effect", Effect, "\"poison\"")], ""),
    y("wearing", G::Player, "the player wears {item}", &["player.wearing($item)"], &[s("item", Item, "\"\"")], ""),
    y("done", G::Memory, "this is done already", &["marked()"], &[], "See: Remember forever that this is done."),
    y("exists", G::Move, "{name} is on this map", &["exists($name)"], &[s("name", Monster, "\"\"")], ""),
    y("lined up", G::Fight, "{who} stands in one line with the player", &["$who.linedUp()", "linedUp() ;;who=me"], &[WHO], ""),
    y("hit wall", G::Fight, "{who} ran into a wall", &["$who.hitWall()", "hitWall() ;;who=me"], &[WHO], ""),
    y("in room", G::Fight, "the player is in this room", &["playerInRoom()", "me.inRoom()"], &[], ""),
    y("and", G::Flow, "{a} and {b}", &["$a && $b"], &[s("a", Yes, "once()"), s("b", Yes, "chance(50)")], "Both have to be true."),
    y("or", G::Flow, "{a} or {b}", &["$a || $b"], &[s("a", Yes, "once()"), s("b", Yes, "chance(50)")], "One of them is enough."),
    y("not", G::Flow, "not {a}", &["!$a"], &[s("a", Yes, "once()")], "Turns yes into no."),
    // ================================================================ values
    v("prop", G::Memory, "{who}'s {prop}", &[], &[s("who", Who, "player"), s("prop", Of, "health")], ""),
    v("count of", G::Player, "how many {item} the player has", &["player.count($item)", "count($item)"], &[s("item", Item, "\"Gold\"")], ""),
    v("memory", G::Memory, "the memory {name}", &["get($name)"], &[s("name", Text, "\"gifts\"")], "What the game remembers under this name."),
    v("in room n", G::Fight, "how many monsters are in this room", &["monstersInRoom()"], &[], ""),
    v("armor", G::Player, "the player's armor", &["armor()"], &[], "Out of 100 hits, how many do nothing. Clothes and shields are counted in."),
    v("math", G::Memory, "{a} {op} {b}", &[], &[s("a", Num, "1"), s("op", Math, "+"), s("b", Num, "1")], ""),
    v("random", G::Flow, "a random number from {a} to {b}", &["random($a, $b)"], &[s("a", Num, "1"), s("b", Num, "6")], ""),
    v("random of", G::Flow, "one of {list}", &["random($list)"], &[s("list", Texts, "[\"Apple\", \"Bread\"]")], "A random one."),
    v("monsters", G::Fight, "all monsters on the screen", &["monsters()"], &[], ""),
    v("find", G::Move, "{name}", &["find($name)"], &[s("name", Monster, "\"\"")], "Somebody or something on this map."),
    v("front", G::Moves, "what is in front of the player", &["inFront()"], &[], "\"monster\", \"pot\", \"bush\", \"thing\" or nothing."),
    v("ask which", G::Talk, "the answer to {text}: {answers}", &["ask($text, ...$answers)"], &[s("text", Text, "\"Which one?\""), s("answers", Texts, "[\"Red\", \"Blue\"]")], "The player chooses. You get the text of the answer."),
    v("round", G::Memory, "{n} without the part behind the dot", &["Math.floor($n)"], &[s("n", Num, "1.5")], ""),
    v("rounded", G::Memory, "{n} rounded", &["Math.round($n)"], &[s("n", Num, "1.5")], ""),
];

/// Where a block stands in the table.
pub fn def(id: &str) -> usize {
    DEFS.iter().position(|d| d.id == id).unwrap_or_else(|| panic!("no block {id}"))
}

/// The parts of somebody, for the menus: name, words, for whom ("player", "me", "" = both).
pub const PROPS: [(&str, &str, &str); 14] = [
    ("health", "health", ""),
    ("maxHealth", "full health", ""),
    ("gold", "gold", "player"),
    ("attack", "attack", "player"),
    ("defense", "defense", "player"),
    ("speed", "speed", ""),
    ("level", "level", "player"),
    ("xp", "XP", "player"),
    ("name", "name", "me"),
    ("damage", "damage", "me"),
    ("sees", "sight (squares)", "me"),
    ("length", "number of parts", ""),
    ("x", "square from the left", ""),
    ("y", "square from the top", ""),
];

pub const COMPARES: [(&str, &str); 6] = [("==", "is"), ("!=", "is not"), (">", "is more than"), (">=", "is at least"), ("<", "is less than"), ("<=", "is at most")];
pub const MATHS: [(&str, &str); 5] = [("+", "+"), ("-", "−"), ("*", "×"), ("/", "÷"), ("%", "rest of ÷")];

/// What the game calls, in words, for the kind of script: (function, scripts, words, its values).
/// Scripts: item weapon thing monster pot shutter player map game.
pub struct When {
    pub name: &'static str,
    pub on: &'static str,
    pub words: &'static str,
    pub gives: &'static [(&'static str, &'static str)],
}
const fn w(name: &'static str, on: &'static str, words: &'static str, gives: &'static [(&'static str, &'static str)]) -> When {
    When { name, on, words, gives }
}
pub static WHENS: &[When] = &[
    w("interact", "thing", "When the player talks to it or uses it (Z)", &[]),
    w("interact", "item weapon", "When the player uses it (V, or in the bag)", &[]),
    w("got", "item weapon", "When the player gets it", &[]),
    w("hit", "weapon", "When this weapon hits somebody", &[("target", "who was hit")]),
    w("hit", "thing monster pot", "When something hits it", &[("strength", "how much health the hit takes: a sword with damage 3 takes 3")]),
    w("touch", "thing", "When the player walks into it", &[]),
    w("touchPlayer", "monster", "When it bumps into the player", &[]),
    w("defeated", "monster thing", "When it has no health left", &[]),
    w("broken", "pot", "When it breaks", &[]),
    w("start", "thing monster", "When the map opens", &[]),
    w("enter", "map", "When the player comes to this map", &[]),
    w("start", "map", "When the map opens (and the player can walk on)", &[]),
    w("startGame", "game", "When a new game starts", &[]),
    w("update", "monster thing shutter item weapon player map", "All the time (60 times a second)", &[("dt", "the seconds since the last time: about 0.017")]),
    w("onEvent", "thing map game", "When any event happens", &[("name", "the name of the event")]),
    w("pressZ", "player", "When Z is pressed (A on a gamepad)", &[]),
    w("pressC", "player", "When C is pressed (X on a gamepad)", &[]),
    w("pressV", "player", "When V is pressed (Y on a gamepad)", &[]),
    w("pressF", "player", "When F is pressed (R on a gamepad): your own move", &[]),
    w("hurt", "player", "When a monster hits the player", &[("amount", "how much health the hit takes: 2 is one heart"), ("effect", "poison, burn... if the hit has one")]),
    w("levelUp", "player", "When the player reaches a new level", &[]),
    w("leave", "map", "When the player leaves this map", &[]),
];

pub fn when(name: &str, on: &str) -> Option<&'static When> {
    WHENS.iter().find(|w| w.name == name && w.on.split(' ').any(|o| o == on))
}

// ---------------------------------------------------------------------------
// A script in blocks
// ---------------------------------------------------------------------------

#[derive(Clone, PartialEq, Debug)]
pub enum Value {
    Num(f64),
    Text(String),
    /// `Hello ${player.name}`: what stands between the marks.
    Mixed(String),
    Yes(bool),
    /// me, player, or a name from "remember" and from the "When" above.
    Var(String),
    List(Vec<Value>),
    /// { poison: 4 }
    Map(Vec<(String, Value)>),
    /// Another block from the table.
    Part(usize, Vec<Value>),
    /// Code there is no block for.
    Code(String),
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Block {
    pub def: usize,
    pub vals: Vec<Value>,
    pub bodies: Vec<Vec<Block>>,
    /// A comment behind it.
    pub note: String,
    /// An empty line before it.
    pub gap: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Head {
    /// interact() { }, or a block of your own
    When { name: String, params: Vec<String> },
    /// Lines outside of all functions.
    Loose,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Top {
    pub note: String,
    pub head: Head,
    pub body: Vec<Block>,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Doc {
    /// The lines that say what it is (cards.rs), as text.
    pub card: String,
    pub tops: Vec<Top>,
}

impl Block {
    /// A new one, as it comes out of the toolbox.
    pub fn new(def: usize) -> Block {
        let d = &DEFS[def];
        let bodies = match d.shape {
            Shape::Around(other) => vec![vec![]; if other { 2 } else { 1 }],
            _ => vec![],
        };
        Block { def, vals: new_vals(d), bodies, ..Default::default() }
    }
    pub fn id(&self) -> &'static str {
        DEFS[self.def].id
    }
}

fn new_vals(d: &Def) -> Vec<Value> {
    d.slots.iter().map(|s| if matches!(s.kind, Name | Hidden | Of | Math | Compare) { Value::Var(s.new.into()) } else { value_of(s.new) }).collect()
}

/// A value from a piece of code.
pub fn value_of(code: &str) -> Value {
    let e = lex(code).and_then(|v| Parser { v, i: 0, depth: 0, ends: false }.expr());
    e.ok().and_then(|e| value(&e)).unwrap_or_else(|| Value::Code(code.into()))
}
/// A new value from the table, like "the player has [Key]".
pub fn part(id: &str) -> Value {
    let d = def(id);
    Value::Part(d, new_vals(&DEFS[d]))
}

// ---------------------------------------------------------------------------
// Reading
// ---------------------------------------------------------------------------

fn plain(e: &Ex) -> &Ex {
    let mut e = e;
    while let E::Par(x) = &e.e {
        e = x;
    }
    e
}

type Found = Vec<(String, Ex)>;

/// Does this code look like the pattern? What stands at $places is collected.
fn fits(p: &Ex, e: &Ex, o: &mut Found) -> bool {
    let e = plain(e);
    if let E::Id(n) = &p.e {
        if let Some(n) = n.strip_prefix('$') {
            o.push((n.to_string(), e.clone()));
            return true;
        }
    }
    match (&p.e, &e.e) {
        (E::Id(a), E::Id(b)) => a == b,
        (E::Num(a), E::Num(b)) => a == b,
        (E::Str(a), E::Str(b)) => a == b,
        (E::Bool(a), E::Bool(b)) => a == b,
        (E::Nil, E::Nil) => true,
        (E::Get(a, n, false), E::Get(b, m, false)) => n == m && fits(a, b, o),
        (E::Un(k, a), E::Un(l, b)) => k == l && fits(a, b, o),
        (E::Logic(k, a, c), E::Logic(l, b, d)) | (E::Bin(k, a, c), E::Bin(l, b, d)) => k == l && fits(a, b, o) && fits(c, d, o),
        (E::Set(k, a, c), E::Set(l, b, d)) => k == l && matches!((&**a, &**b), (Pat::Member(a), Pat::Member(b)) if fits(a, b, o)) && fits(c, d, o),
        (E::Call(f, x, false), E::Call(g, y, false)) => {
            if !fits(f, g, o) {
                return false;
            }
            // shop(...$items): all the rest as a list
            if let Some(Ex { e: E::Spread(r), .. }) = x.last() {
                let k = x.len() - 1;
                if y.len() <= k || y.iter().any(|y| matches!(y.e, E::Spread(_))) || y[k..].iter().any(|y| matches!(plain(y).e, E::Arr(_) | E::Obj(_))) {
                    return false;
                }
                let rest = Ex { e: E::Arr(y[k..].to_vec()), line: e.line };
                return x[..k].iter().zip(y).all(|(p, e)| fits(p, e, o)) && fits(r, &rest, o);
            }
            x.len() == y.len() && x.iter().zip(y).all(|(p, e)| fits(p, e, o))
        }
        _ => false,
    }
}

/// One way to write a block: the pattern, and what places are that it doesn't have.
struct Form {
    text: &'static str,
    p: Ex,
    given: Vec<(&'static str, Value)>,
}

thread_local! {
    static FORMS: Vec<Vec<Form>> = DEFS.iter().map(|d| d.js.iter().map(|t| form(t)).collect()).collect();
}
fn form(t: &'static str) -> Form {
    let mut parts = t.split(";;");
    let text = parts.next().unwrap_or("").trim();
    let p = lex(text).and_then(|v| Parser { v, i: 0, depth: 0, ends: false }.expr()).unwrap_or(Ex { e: E::Nil, line: 0 });
    Form { text, p, given: parts.filter_map(|g| g.trim().split_once('=')).map(|(n, v)| (n, value_simple(v))).collect() }
}
/// (The table can't be used while it is made.)
fn value_simple(code: &str) -> Value {
    match code {
        "me" | "player" => Value::Var(code.into()),
        c if c.starts_with('"') => Value::Text(c.trim_matches('"').into()),
        c => c.parse().map(Value::Num).unwrap_or_else(|_| Value::Code(c.into())),
    }
}

/// Can this stand there? Only what decides between two blocks is checked.
fn right_kind(k: K, v: &Value) -> bool {
    let dir = |v: &Value| matches!(v, Value::Text(t) if matches!(t.as_str(), "up" | "down" | "left" | "right"));
    match k {
        Dir => dir(v),
        Place => !dir(v) && !matches!(v, Value::Num(_)),
        Who if matches!(v, Value::Var(n) if matches!(n.as_str(), "game" | "console" | "Math" | "JSON" | "Object" | "null")) => false,
        Who => matches!(v, Value::Var(_) | Value::Code(_)) || matches!(v, Value::Part(d, _) if matches!(DEFS[*d].id, "find" | "prop" | "random of")),
        Effects | Drops => matches!(v, Value::Map(_) | Value::Var(_)) || matches!(v, Value::Part(d, _) if DEFS[*d].id == "prop"),
        Effect => !matches!(v, Value::Map(_)),
        Items | Texts => matches!(v, Value::List(_)),
        Item => !matches!(v, Value::Map(_) | Value::List(_)),
        _ => true,
    }
}

/// Find the block for this code.
fn from_table(e: &Ex, shapes: &[Shape]) -> Option<(usize, Vec<Value>)> {
    FORMS.with(|all| {
        for (di, d) in DEFS.iter().enumerate().filter(|(_, d)| shapes.contains(&d.shape)) {
            for f in &all[di] {
                let mut found = vec![];
                if !fits(&f.p, e, &mut found) {
                    continue;
                }
                let mut vals = vec![];
                for s in d.slots {
                    let v = match f.given.iter().find(|g| g.0 == s.name) {
                        Some((_, v)) => v.clone(),
                        None => value(&found.iter().find(|x| x.0 == s.name)?.1)?,
                    };
                    if !right_kind(s.kind, &v) {
                        break;
                    }
                    vals.push(v);
                }
                // a name in the code that has no place in the sentence: only me (it is about me anyway)
                let lost = found.iter().any(|(n, e)| !d.slots.iter().any(|s| s.name == n) && !matches!(&e.e, E::Id(w) if w == "me"));
                if vals.len() == d.slots.len() && !lost {
                    return Some((di, vals));
                }
            }
        }
        None
    })
}

/// A value: from the table, or plain, or as code. None = it has whole functions inside.
fn value(e: &Ex) -> Option<Value> {
    let e = plain(e);
    Some(match &e.e {
        E::Num(n) => Value::Num(n.parse().ok()?),
        E::Un("-", x) if matches!(x.e, E::Num(_)) => match value(x)? {
            Value::Num(n) => Value::Num(-n),
            v => v,
        },
        E::Str(s) => Value::Text(s.clone()),
        E::Bool(b) => Value::Yes(*b),
        E::Id(n) => Value::Var(n.clone()),
        E::Nil => Value::Var("null".into()),
        E::Tpl(_) => {
            let t = code_of(e)?;
            Value::Mixed(t[1..t.len() - 1].to_string())
        }
        E::Arr(v) if !v.iter().any(|x| matches!(x.e, E::Spread(_))) => Value::List(v.iter().map(value).collect::<Option<_>>()?),
        E::Obj(v) if v.iter().all(|p| matches!(p, Prop::Key(_, x) if !matches!(x.e, E::Fn(_)))) => {
            let one = |p: &Prop| if let Prop::Key(k, x) = p { Some((k.clone(), value(x)?)) } else { None };
            Value::Map(v.iter().map(one).collect::<Option<_>>()?)
        }
        E::Bin(op, a, b) => {
            let op = js_op(op);
            let id = if COMPARES.iter().any(|c| c.0 == op) { "compare" } else if MATHS.iter().any(|c| c.0 == op) { "math" } else { return code_of(e).map(Value::Code) };
            Value::Part(def(id), vec![value(a)?, Value::Var(op.into()), value(b)?])
        }
        _ => {
            if let Some((d, v)) = from_table(e, &[Shape::Yes, Shape::Val]) {
                return Some(Value::Part(d, v));
            }
            if let E::Get(who, n, false) = &e.e {
                let w = value(who)?;
                if !matches!(&w, Value::Var(v) if matches!(v.as_str(), "Math" | "JSON" | "Object")) {
                    return Some(Value::Part(def("prop"), vec![w, Value::Var(n.clone())]));
                }
            }
            Value::Code(code_of(e)?)
        }
    })
}

/// The operator as it is written in JavaScript.
fn js_op(op: &'static str) -> &'static str {
    match op {
        "~=" => "!=",
        "^^" => "**",
        o => o,
    }
}

/// An expression as text. None: it has a function with its own lines inside.
fn code_of(e: &Ex) -> Option<String> {
    let list = |v: &[Ex]| v.iter().map(code_of).collect::<Option<Vec<_>>>().map(|v| v.join(", "));
    Some(match &e.e {
        E::Num(n) => n.clone(),
        E::Str(s) => text(s),
        E::Tpl(v) => {
            let mut o = String::from("`");
            for (s, e) in v {
                o.push_str(&s.replace('\\', "\\\\").replace('`', "\\`").replace("${", "\\${"));
                if let Some(e) = e {
                    let _ = write!(o, "${{{}}}", code_of(e)?);
                }
            }
            o + "`"
        }
        E::Bool(b) => b.to_string(),
        E::Nil => "null".into(),
        E::This => "this".into(),
        E::Id(n) => n.clone(),
        E::Arr(v) => format!("[{}]", list(v)?),
        E::Obj(v) => {
            let mut p = vec![];
            for x in v {
                p.push(match x {
                    Prop::Key(k, x) => match &x.e {
                        E::Id(n) if n == k => k.clone(),
                        _ => format!("{}: {}", key(k), code_of(x)?),
                    },
                    Prop::Computed(k, x) => format!("[{}]: {}", code_of(k)?, code_of(x)?),
                    Prop::Spread(x) => format!("...{}", code_of(x)?),
                });
            }
            if p.is_empty() { "{}".into() } else { format!("{{ {} }}", p.join(", ")) }
        }
        E::Fn(f) => match (&f.body[..], &f.rest) {
            ([St { s: S::Return(Some(x)), at: (0, 0, 0), .. }], None) if f.arrow => {
                let names = f.params.iter().map(|p| if let (Pat::Id(n, _), None) = p { Some(n.clone()) } else { None }).collect::<Option<Vec<_>>>()?;
                let names = if names.len() == 1 { names[0].clone() } else { format!("({})", names.join(", ")) };
                let x = if matches!(x.e, E::Obj(_)) { format!("({})", code_of(x)?) } else { code_of(x)? };
                format!("{names} => {x}")
            }
            _ => return None,
        },
        E::Un(op, x) => format!("{op}{}{}", if op.len() > 1 { " " } else { "" }, code_of(x)?),
        E::Bin(op, a, b) | E::Logic(op, a, b) => format!("{} {} {}", code_of(a)?, js_op(op), code_of(b)?),
        E::If(c, a, b) => format!("{} ? {} : {}", code_of(c)?, code_of(a)?, code_of(b)?),
        E::Set(op, p, x) => format!("{} {}= {}", pat_code(p)?, if *op == "=" { "" } else { js_op(op) }, code_of(x)?),
        E::Step(k, front, p) => {
            let (s, p) = (if *k > 0 { "++" } else { "--" }, pat_code(p)?);
            if *front { format!("{s}{p}") } else { format!("{p}{s}") }
        }
        E::Get(a, n, q) => format!("{}{}{n}", code_of(a)?, if *q { "?." } else { "." }),
        E::At(a, k, q) => format!("{}{}[{}]", code_of(a)?, if *q { "?." } else { "" }, code_of(k)?),
        E::Call(f, args, q) => format!("{}{}({})", code_of(f)?, if *q { "?." } else { "" }, list(args)?),
        E::New(n, args) => format!("new {n}({})", list(args)?),
        E::Spread(x) => format!("...{}", code_of(x)?),
        E::Seq(v) => list(v)?,
        E::Par(x) => format!("({})", code_of(x)?),
    })
}
fn pat_code(p: &Pat) -> Option<String> {
    match p {
        Pat::Id(n, _) => Some(n.clone()),
        Pat::Member(e) => code_of(e),
        _ => None,
    }
}
/// A variable or a part of something: what can get a value.
fn pat_value(p: &Pat) -> Option<Value> {
    match p {
        Pat::Id(n, _) => Some(Value::Var(n.clone())),
        Pat::Member(e) => value(e),
        _ => None,
    }
}

struct Reader<'a> {
    src: &'a str,
    /// Functions of this script: calling one is a block, too.
    own: Vec<String>,
}

/// The comments in a piece between two statements: (on the first line, the ones below, is there an empty line).
/// `top`: nothing stands before it, so the first line is a line like the others.
fn comments(gap: &str, top: bool) -> (String, Vec<String>, bool) {
    let (mut first, mut below, mut empty) = (String::new(), vec![], false);
    let mut long: Option<String> = None;
    let mut open = false; // the comment goes on in the next line
    for (k, l) in gap.split('\n').enumerate() {
        let mut l = l.trim();
        if let Some(t) = &mut long {
            let end = l.find("*/");
            let _ = write!(t, "\n{}", l[..end.unwrap_or(l.len())].trim_start_matches('*').trim());
            if end.is_some() {
                below.push(long.take().unwrap_or_default().trim().to_string());
            }
            continue;
        }
        if let Some(t) = l.strip_prefix("/*") {
            match t.find("*/") {
                Some(e) => l = t[..e].trim(),
                None => {
                    long = Some(t.trim().to_string());
                    continue;
                }
            }
        } else if let Some(i) = l.find("//") {
            l = l[i + 2..].trim();
        } else {
            empty |= l.is_empty() && k > 0 && k + 1 < gap.split('\n').count();
            open = false;
            continue;
        }
        if k == 0 && !top {
            first = l.to_string();
        } else if open {
            if let Some(b) = below.last_mut() {
                let _ = write!(b, "\n{l}");
            }
        } else {
            below.push(l.to_string());
        }
        open = k > 0 || top;
    }
    (first, below, empty)
}

impl Reader<'_> {
    fn raw(&self, s: &St) -> Block {
        let t = &self.src[s.at.1..s.at.2.max(s.at.1)];
        // the lines below the first one lose what they are all moved in
        let start = self.src[..s.at.1].rfind('\n').map_or(0, |i| i + 1);
        let pad = self.src[start..s.at.1].chars().take_while(|c| *c == ' ' || *c == '\t').count();
        let t: Vec<&str> = t.lines().enumerate().map(|(k, l)| if k == 0 { l } else { &l[l.chars().take(pad).take_while(|c| *c == ' ' || *c == '\t').count()..] }).collect();
        Block { def: def("code"), vals: vec![Value::Var(t.join("\n").trim_end_matches(';').to_string())], ..Default::default() }
    }

    fn list(&self, v: &[St]) -> Option<Vec<Block>> {
        let mut o: Vec<Block> = vec![];
        for s in v {
            let (first, below, gap) = comments(self.src.get(s.at.0..s.at.1).unwrap_or(""), s.at.0 == 0);
            if !first.is_empty() {
                match o.last_mut() {
                    Some(b) if b.note.is_empty() && b.bodies.is_empty() => b.note = first,
                    _ => o.push(note(&first)),
                }
            }
            let mut gap = gap && !o.is_empty();
            for t in below {
                o.push(Block { gap: std::mem::take(&mut gap), ..note(&t) });
            }
            if matches!(s.s, S::Empty) {
                continue;
            }
            let mut b = self.one(s).unwrap_or_else(|| self.raw(s));
            b.gap = gap;
            o.push(b);
        }
        Some(o)
    }

    fn one(&self, s: &St) -> Option<Block> {
        let mk = |id: &str, vals: Vec<Value>, bodies: Vec<Vec<Block>>| Some(Block { def: def(id), vals, bodies, ..Default::default() });
        match &s.s {
            S::Ex(e) => {
                let has_comment = || paint(&self.src[s.at.1..s.at.2.max(s.at.1)]).iter().any(|p| p.2 == Paint::Comment);
                let e = plain(e);
                match &e.e {
                    // after(2, () => { ... })
                    E::Call(f, args, false) if matches!(&f.e, E::Id(n) if n == "after") && args.len() == 2 => {
                        let E::Fn(g) = &args[1].e else { return None };
                        if !g.params.is_empty() || g.rest.is_some() {
                            return None;
                        }
                        let body = match &g.body[..] {
                            [St { s: S::Return(Some(x)), at: (0, 0, 0), .. }] if g.arrow => vec![self.one(&St { s: S::Ex(x.clone()), line: x.line, at: s.at })?],
                            b => self.list(b)?,
                        };
                        return mk("after", vec![value(&args[0])?], vec![body]);
                    }
                    _ if has_comment() => return None,
                    E::Step(k, _, p) => return mk(if *k > 0 { "change" } else { "less" }, vec![pat_value(p)?, Value::Num(1.0)], vec![]),
                    _ => {}
                }
                if let Some((d, vals)) = from_table(e, &[Shape::Do]) {
                    return Some(Block { def: d, vals, ..Default::default() });
                }
                match &e.e {
                    E::Set(op, p, x) => {
                        let id = match *op {
                            "=" => "set",
                            "+" => "change",
                            "-" => "less",
                            "*" => "multiply",
                            _ => return None,
                        };
                        mk(id, vec![pat_value(p)?, value(x)?], vec![])
                    }
                    E::Call(f, args, false) => {
                        let E::Id(n) = &f.e else { return None };
                        if !self.own.contains(n) {
                            return None;
                        }
                        let mut v = vec![Value::Var(n.clone())];
                        for a in args {
                            v.push(value(a)?);
                        }
                        mk("call", v, vec![])
                    }
                    _ => None,
                }
            }
            S::Let(how, v) => match &v[..] {
                [(Pat::Id(n, _), Some(e))] if !paint(&self.src[s.at.1..s.at.2.max(s.at.1)]).iter().any(|p| p.2 == Paint::Comment) => mk("let", vec![value(e)?, Value::Var(n.clone()), Value::Var(how.to_string())], vec![]),
                _ => None,
            },
            S::If(c, a, b) => mk("if", vec![value(c)?], vec![self.list(a)?, self.list(b.as_deref().unwrap_or(&[]))?]),
            S::While(c, b) if matches!(plain(c).e, E::Bool(true)) => mk("forever", vec![], vec![self.list(b)?]),
            S::While(c, b) => mk("while", vec![value(c)?], vec![self.list(b)?]),
            // for (let i = 0; i < n; i++)
            S::For(Some(i), Some(c), Some(u), b) => {
                let S::Let("let", v) = &i.s else { return None };
                let [(Pat::Id(n, _), Some(Ex { e: E::Num(z), .. }))] = &v[..] else { return None };
                let E::Bin("<", x, max) = &c.e else { return None };
                let up = matches!(&u.e, E::Step(1, _, p) if matches!(&**p, Pat::Id(m, _) if m == n));
                if z != "0" || !up || !matches!(&x.e, E::Id(m) if m == n) {
                    return None;
                }
                let body = self.list(b)?;
                if uses(&body, n) {
                    mk("count", vec![Value::Var(n.clone()), value(max)?], vec![body])
                } else {
                    mk("repeat", vec![value(max)?], vec![body])
                }
            }
            S::Each(true, _, Pat::Id(n, _), l, b) => {
                let body = self.list(b)?;
                let l = value(l)?;
                if l == Value::Part(def("monsters"), vec![]) {
                    return mk("each monster", vec![Value::Var(n.clone())], vec![body]);
                }
                mk("each", vec![l, Value::Var(n.clone())], vec![body])
            }
            S::Return(None) => mk("stop", vec![], vec![]),
            S::Return(Some(e)) => mk("answer", vec![value(e)?], vec![]),
            S::Break => mk("break", vec![], vec![]),
            S::Continue => mk("continue", vec![], vec![]),
            _ => None,
        }
    }
}

fn note(t: &str) -> Block {
    Block { def: def("note"), vals: vec![Value::Var(t.to_string())], ..Default::default() }
}

/// Is this name used in there?
fn uses(v: &[Block], name: &str) -> bool {
    let code = write_list(v, 0);
    paint(&code).iter().any(|(a, b, k)| match k {
        Paint::Name => &code[*a..*b] == name,
        Paint::Text => code[*a..*b].starts_with('`') && code[*a..*b].contains(name),
        _ => false,
    })
}

impl Doc {
    /// The blocks of a script, when they say exactly the same as the code.
    pub fn open(src: &str) -> Result<Doc, String> {
        let d = Doc::read(src).map_err(|e| format!("line {}: {}", e.line, e.msg))?;
        let same = Doc::read(&d.write()).is_ok_and(|b| b == d);
        same.then_some(d).ok_or_else(|| "This script is written in a way that blocks can't show.".to_string())
    }

    /// The blocks of a script. A mistake in the code comes back in words.
    pub fn read(src: &str) -> Result<Doc, JsError> {
        // (the card can have mistakes of its own; it stays text)
        let end = head_end(src);
        let head = &src[..end];
        // comments right above the first function belong to the function
        let keep = head.trim_end().lines().rev().take_while(|l| l.trim_start().starts_with("//")).map(|l| l.len() + 1).sum::<usize>();
        let end = if head.trim().is_empty() { 0 } else { head.trim_end().len().saturating_sub(keep).min(end) };
        let lines = src[..end].matches('\n').count() as u32;
        let (card, code) = (src[..end].trim().to_string(), src[end..].replace('\r', ""));
        let mut p = Parser { v: lex(&code).map_err(|e| JsError { line: e.line + lines, ..e })?, i: 0, depth: 0, ends: true };
        let mut tree = p.all().map_err(|e| JsError { line: e.line + lines, ..e })?;
        let eof = p.tok().start.max(p.v.last().map_or(0, |t| t.start));
        tree.push(St { s: S::Empty, line: 0, at: (tree.last().map_or(0, |s| s.at.2), eof.max(code.trim_end().len()), code.len()) });
        let own = tree.iter().filter_map(|s| if let S::Fn(f) = &s.s { Some(f.name.clone()) } else { None }).collect();
        let rd = Reader { src: &code, own };
        let mut tops: Vec<Top> = vec![];
        for s in &tree {
            let (first, below, _) = comments(code.get(s.at.0..s.at.1).unwrap_or(""), s.at.0 == 0);
            let simple = |f: &Func| f.rest.is_none() && f.params.iter().all(|p| matches!(p, (Pat::Id(..), None)));
            match &s.s {
                S::Fn(f) if simple(f) => {
                    let mut notes = below;
                    if !first.is_empty() {
                        notes.insert(0, first);
                    }
                    let params = f.params.iter().filter_map(|p| if let Pat::Id(n, _) = &p.0 { Some(n.clone()) } else { None }).collect();
                    tops.push(Top { note: notes.join("\n\n"), head: Head::When { name: f.name.clone(), params }, body: rd.list(&f.body).unwrap_or_default() });
                }
                _ => {
                    let v = rd.list(std::slice::from_ref(s)).unwrap_or_default();
                    if v.is_empty() {
                        continue;
                    }
                    match tops.last_mut() {
                        Some(Top { head: Head::Loose, body, .. }) => {
                            // a comment behind the statement before it
                            let mut v = v;
                            if !first.is_empty() && body.last().is_some_and(|b| b.note.is_empty() && b.bodies.is_empty()) {
                                v.remove(0);
                                if let Some(b) = body.last_mut() {
                                    b.note = first;
                                }
                            }
                            body.extend(v);
                        }
                        _ => tops.push(Top { note: String::new(), head: Head::Loose, body: v }),
                    }
                }
            }
        }
        Ok(Doc { card, tops })
    }

    /// The JavaScript of the blocks.
    pub fn write(&self) -> String {
        let mut parts: Vec<String> = vec![];
        if !self.card.trim().is_empty() {
            parts.push(self.card.trim_end().to_string() + "\n");
        }
        for t in &self.tops {
            let mut o = String::new();
            if !t.note.trim().is_empty() {
                for l in t.note.split('\n') {
                    let _ = writeln!(o, "{}", if l.trim().is_empty() { String::new() } else { format!("// {}", l.trim_end()) });
                }
            }
            match &t.head {
                Head::Loose if t.body.is_empty() => continue,
                Head::Loose => o.push_str(&write_list(&t.body, 0)),
                Head::When { name, params } => {
                    let _ = write!(o, "{name}({}) {{\n{}}}\n", params.join(", "), write_list(&t.body, 1));
                }
            }
            parts.push(o);
        }
        parts.join("\n")
    }

    /// What `plain` says happens in this kind of script when there are no functions.
    pub fn when_mut(&mut self, name: &str) -> Option<&mut Top> {
        self.tops.iter_mut().find(|t| matches!(&t.head, Head::When { name: n, .. } if n == name))
    }

    /// Lines outside of the functions that do something become a real "When": then it is
    /// clear what they are, and a second "When" can't change what they mean.
    pub fn sort_out(&mut self, plain: &str) {
        if self.tops.len() < 2 || self.when_mut(plain).is_some() {
            return;
        }
        let makes = |b: &Block| matches!(b.id(), "let" | "note");
        if !self.tops.iter().any(|t| t.head == Head::Loose && t.body.iter().any(|b| !makes(b))) {
            return;
        }
        let rest: String = self.tops.iter().filter(|t| t.head != Head::Loose).map(|t| write_list(&t.body, 0)).collect();
        let used = |n: &str| paint(&rest).iter().any(|(a, b, _)| &rest[*a..*b] == n);
        let mut body = vec![];
        let mut at = None;
        for (k, t) in self.tops.iter_mut().enumerate().filter(|(_, t)| t.head == Head::Loose) {
            at.get_or_insert(k);
            let (stay, go): (Vec<Block>, Vec<Block>) = t.body.drain(..).partition(|b| b.id() == "let" && matches!(&b.vals[1], Value::Var(n) if used(n)));
            t.body = stay;
            body.extend(go);
        }
        let top = Top { note: String::new(), head: Head::When { name: plain.into(), params: vec![] }, body };
        self.tops.insert(at.map_or(0, |k| k + 1), top);
        self.tops.retain(|t| t.head != Head::Loose || !t.body.is_empty());
    }
}

// ---------------------------------------------------------------------------
// Writing
// ---------------------------------------------------------------------------

/// Two parts with something in between: needs ( ) inside of another one.
fn wide(v: &Value) -> bool {
    match v {
        Value::Part(d, _) => matches!(DEFS[*d].id, "compare" | "math" | "and" | "or"),
        Value::Code(c) => c.contains(' ') && value_words(c),
        Value::Num(n) => *n < 0.0,
        _ => false,
    }
}
/// Has this code an operator outside of brackets?
fn value_words(c: &str) -> bool {
    let e = lex(c).and_then(|v| Parser { v, i: 0, depth: 0, ends: false }.expr());
    e.map_or(true, |e| matches!(e.e, E::Bin(..) | E::Logic(..) | E::If(..) | E::Set(..) | E::Fn(_) | E::Seq(_)))
}
fn in_par(v: &Value) -> String {
    if wide(v) { format!("({})", v.code()) } else { v.code() }
}

impl Value {
    pub fn code(&self) -> String {
        match self {
            Value::Num(n) => num(*n),
            Value::Text(t) => text(t),
            Value::Mixed(t) => format!("`{t}`"),
            Value::Yes(b) => b.to_string(),
            Value::Var(n) => n.clone(),
            Value::Code(c) => if c.trim().is_empty() { "null".into() } else { c.clone() },
            Value::List(v) => format!("[{}]", v.iter().map(|v| v.code()).collect::<Vec<_>>().join(", ")),
            Value::Map(v) if v.is_empty() => "{}".into(),
            Value::Map(v) => format!("{{ {} }}", v.iter().map(|(k, v)| format!("{}: {}", key(k), v.code())).collect::<Vec<_>>().join(", ")),
            Value::Part(d, v) => match DEFS[*d].id {
                "compare" | "math" => {
                    let op = v[1].code();
                    // 1 + 2 + 3 needs no ( )
                    let left = if matches!(&v[0], Value::Part(e, w) if e == d && DEFS[*e].id == "math" && w[1].code() == op) { v[0].code() } else { in_par(&v[0]) };
                    format!("{left} {op} {}", in_par(&v[2]))
                }
                "prop" => format!("{}.{}", in_par(&v[0]), v[1].code()),
                _ => fill(*d, v),
            },
        }
    }
}

/// Write a block of the table: the first way that fits its values.
fn fill(d: usize, vals: &[Value]) -> String {
    let slots = DEFS[d].slots;
    FORMS.with(|all| {
        let Some(f) = all[d].iter().find(|f| f.given.iter().all(|(n, v)| slots.iter().position(|s| s.name == *n).and_then(|i| vals.get(i)) == Some(v))) else { return String::new() };
        let mut o = String::new();
        let mut rest = f.text;
        while let Some(i) = rest.find('$') {
            let many = rest[..i].ends_with("...");
            o.push_str(rest[..i].trim_end_matches("..."));
            let n = rest[i + 1..].find(|c: char| !c.is_ascii_alphanumeric()).map_or(rest.len(), |k| i + 1 + k);
            let name = &rest[i + 1..n];
            let before = o.trim_end().chars().last();
            rest = &rest[n..];
            let Some(v) = slots.iter().position(|s| s.name == name).and_then(|k| vals.get(k)) else {
                // a name that isn't in the sentence is about me
                o.push_str("me");
                continue;
            };
            match v {
                Value::List(l) if many => o.push_str(&l.iter().map(|v| v.code()).collect::<Vec<_>>().join(", ")),
                v => {
                    let tight = rest.starts_with('.') || rest.starts_with(" &&") || rest.starts_with(" ||") || matches!(before, Some('&' | '|' | '!'));
                    // a && b && c
                    let same = matches!(v, Value::Part(e, _) if *e == d && !rest.is_empty() && !rest.starts_with('.'));
                    // a > 1 && b: comparing comes first anyway
                    let cmp = matches!(v, Value::Part(e, _) if DEFS[*e].id == "compare") && before != Some('!') && !rest.starts_with('.');
                    o.push_str(&if tight && !same && !cmp { in_par(v) } else { v.code() });
                }
            }
        }
        o.push_str(rest);
        o
    })
}

fn write_list(v: &[Block], depth: usize) -> String {
    let pad = "  ".repeat(depth);
    let mut o = String::new();
    for (k, b) in v.iter().enumerate() {
        if b.gap && k > 0 {
            o.push('\n');
        }
        let t = write_one(b, depth);
        let _ = write!(o, "{pad}{t}");
        if !b.note.is_empty() {
            let _ = write!(o, "   // {}", b.note.replace('\n', " "));
        }
        o.push('\n');
    }
    o
}

fn write_one(b: &Block, depth: usize) -> String {
    let pad = "  ".repeat(depth);
    let val = |i: usize| b.vals.get(i).map(|v| v.code()).unwrap_or_default();
    let body = |i: usize| format!("{{\n{}{pad}}}", b.bodies.get(i).map(|v| write_list(v, depth + 1)).unwrap_or_default());
    match b.id() {
        "if" => {
            let mut o = format!("if ({}) {}", val(0), body(0));
            match b.bodies.get(1).map(|v| &v[..]) {
                None | Some([]) => {}
                // else if
                Some([one]) if one.id() == "if" && one.note.is_empty() => {
                    let _ = write!(o, " else {}", write_one(one, depth));
                }
                _ => {
                    let _ = write!(o, " else {}", body(1));
                }
            }
            o
        }
        "after" => format!("after({}, () => {})", val(0), body(0)),
        "repeat" => format!("for (let i = 0; i < {}; i++) {}", b.vals.first().map(in_par).unwrap_or_default(), body(0)),
        "count" => format!("for (let {0} = 0; {0} < {1}; {0}++) {2}", val(0), b.vals.get(1).map(in_par).unwrap_or_default(), body(0)),
        "each monster" => format!("for (const {} of monsters()) {}", val(0), body(0)),
        "each" => format!("for (const {} of {}) {}", val(1), val(0), body(0)),
        "forever" => format!("while (true) {}", body(0)),
        "while" => format!("while ({}) {}", val(0), body(0)),
        "stop" => "return".into(),
        "answer" => format!("return {}", val(0)),
        "break" => "break".into(),
        "continue" => "continue".into(),
        "let" => format!("{} {} = {}", val(2), val(1), val(0)),
        "set" => format!("{} = {}", val(0), val(1)),
        "change" => format!("{} += {}", val(0), val(1)),
        "less" => format!("{} -= {}", val(0), val(1)),
        "multiply" => format!("{} *= {}", val(0), val(1)),
        "call" => format!("{}({})", val(0), b.vals[1..].iter().map(|v| v.code()).collect::<Vec<_>>().join(", ")),
        "note" => raw(&b.vals[0]).split('\n').map(|l| format!("// {l}")).collect::<Vec<_>>().join(&format!("\n{pad}")),
        "code" => raw(&b.vals[0]).split('\n').collect::<Vec<_>>().join(&format!("\n{pad}")),
        _ => fill(b.def, &b.vals),
    }
}

fn raw(v: &Value) -> &str {
    match v {
        Value::Var(t) | Value::Text(t) | Value::Code(t) | Value::Mixed(t) => t,
        _ => "",
    }
}

/// The sentence of a block, cut up: (words, None) or ("", place).
pub fn sentence(d: &Def) -> Vec<(&'static str, Option<usize>)> {
    let mut o = vec![];
    let mut rest = d.words;
    while let Some(i) = rest.find('{') {
        let e = rest[i..].find('}').map_or(rest.len(), |e| i + e);
        if i > 0 {
            o.push((&rest[..i], None));
        }
        o.push(("", d.slots.iter().position(|s| s.name == &rest[i + 1..e])));
        rest = rest.get(e + 1..).unwrap_or("");
    }
    if !rest.is_empty() {
        o.push((rest, None));
    }
    o
}

/// The names a list of blocks makes, for the menus: "remember ... as".
pub fn names_in(b: &Block) -> Option<String> {
    match (b.id(), &b.vals[..]) {
        ("let", [_, Value::Var(n), _]) => Some(n.clone()),
        _ => None,
    }
}

/// How many blocks show code, and how many there are.
pub fn count(v: &[Block]) -> (usize, usize) {
    fn val(v: &Value) -> usize {
        match v {
            Value::Code(_) => 1,
            Value::Part(_, v) | Value::List(v) => v.iter().map(val).sum(),
            Value::Map(v) => v.iter().map(|v| val(&v.1)).sum(),
            _ => 0,
        }
    }
    v.iter().fold((0, 0), |(a, n), b| {
        let own = (b.id() == "code") as usize + b.vals.iter().map(val).sum::<usize>().min(1);
        let (x, y) = b.bodies.iter().map(|b| count(b)).fold((0, 0), |p, q| (p.0 + q.0, p.1 + q.1));
        (a + own + x, n + 1 + y)
    })
}

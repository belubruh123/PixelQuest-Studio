//! Built-in behaviors: ready-made scripts you configure with simple settings.
//! Each one can be turned into a custom script to learn from or tweak.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ParamKind {
    Text,
    Lines,
    Number,
    Map,
    Item,
    Bool,
    Dir,
    Dialog,
    Scene,
    Screen,
    Event,
    /// What a monster leaves behind: "Heart 25%, Gold 25% x3" (cards::parse_drops).
    Drops,
    /// What happens to who is hit: "poison 4" (cards::parse_effects).
    Effect,
    /// One of a fixed list.
    Choice(&'static [&'static str]),
}

/// How an Enemy moves. The code of each one is in actions.rs.
pub const ENEMY_AIS: &[&str] = &["Wander and chase", "Chase", "Wander", "Shoot rocks", "Fly (bat)", "Charge (boss)", "Stand still"];
/// When a shutter door opens.
pub const SHUTTER_OPENS: &[&str] = &["When the room's monsters are beaten", "When an event fires"];
/// The health bar of a monster.
pub const BARS: &[&str] = &["When hurt", "Always", "Never", "Boss"];
/// What monsters, pots and bushes leave behind when nobody says something else.
pub const DROPS: &str = "Heart 25%, Gold 25%";

pub struct ParamDef {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: ParamKind,
    pub default: &'static str,
}

pub struct BehaviorDef {
    pub id: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    pub desc: &'static str,
    pub params: &'static [ParamDef],
    /// Its script.
    pub code: &'static str,
    pub default_sprite: &'static str,
    pub default_name: &'static str,
    pub solid: bool,
}

const fn p(key: &'static str, label: &'static str, kind: ParamKind, default: &'static str) -> ParamDef {
    ParamDef { key, label, kind, default }
}

use ParamKind::*;

pub static BEHAVIORS: &[BehaviorDef] = &[
    BehaviorDef {
        id: "none",
        name: "Nothing (decoration)",
        icon: "🌷",
        desc: "Just sits there. Good for decorations.",
        params: &[],
        code: "",
        default_sprite: "Pot",
        default_name: "Decoration",
        solid: true,
    },
    BehaviorDef {
        id: "talk",
        name: "Talk",
        icon: "💬",
        desc: "Says some lines when the player talks to it. Each line is one message box.",
        params: &[
            p("lines", "What to say", Lines, "Hello there!\nNice day, isn't it?"),
            p("after", "After the first talk, say (optional)", Lines, ""),
        ],
        code: r#"// Talk: say some lines when the player talks to me.
interact() {
  facePlayer()
  if (marked() && me.after.length > 0) {
    sayLines(me.after)
  } else {
    sayLines(me.lines)
    mark()
  }
}
"#,
        default_sprite: "Villager",
        default_name: "Villager",
        solid: true,
    },
    BehaviorDef {
        id: "sign",
        name: "Sign",
        icon: "📝",
        desc: "Shows text when the player reads it.",
        params: &[p("text", "Text", Lines, "Welcome to our town!")],
        code: r#"// Sign: show some text when read.
interact() {
  sayLines(me.text, "")
}
"#,
        default_sprite: "Sign",
        default_name: "Sign",
        solid: true,
    },
    BehaviorDef {
        id: "door",
        name: "Door / Warp",
        icon: "🚪",
        desc: "Takes the player to another place when they walk into it.",
        params: &[
            p("map", "Go to map", Map, ""),
            p("x", "Arrive at X", Number, "2"),
            p("y", "Arrive at Y", Number, "2"),
            p("face", "Then face", Dir, ""),
        ],
        code: r#"// Door: take the player to another place.
touch() {
  sound("door")
  warp(settings.map, settings.x, settings.y, settings.face)
}

interact() {
  touch()
}
"#,
        default_sprite: "",
        default_name: "Door",
        solid: false,
    },
    BehaviorDef {
        id: "chest",
        name: "Treasure Chest",
        icon: "📦",
        desc: "Gives an item the first time it's opened. Stays open after.",
        params: &[p("item", "Item inside", Item, "Gold"), p("amount", "How many", Number, "10")],
        code: r#"// Treasure chest: gives an item once.
start() {
  if (marked()) {
    frame(2)
  }
}

interact() {
  if (marked()) {
    say("It's empty.", "")
    return
  }
  sound("chest")
  frame(2)
  mark()
  give(me.item, me.amount)
}
"#,
        default_sprite: "Chest",
        default_name: "Chest",
        solid: true,
    },
    BehaviorDef {
        id: "bed",
        name: "Bed",
        icon: "💤",
        desc: "Asks to rest. Resting heals the player.",
        params: &[
            p("question", "Question", Text, "Take a rest?"),
            p("after", "After resting", Text, "You feel rested!"),
        ],
        code: r#"// Bed: rest to recover health.
interact() {
  if (ask(me.question)) {
    fadeOut()
    heal()
    wait(0.6)
    sound("heal")
    fadeIn()
    say(me.after, "")
  }
}
"#,
        default_sprite: "Bed",
        default_name: "Bed",
        solid: true,
    },
    BehaviorDef {
        id: "item",
        name: "Item Pickup",
        icon: "🍎",
        desc: "An item lying around. The player picks it up by walking over it.",
        params: &[p("item", "Item", Item, "Apple"), p("amount", "How many", Number, "1")],
        code: r#"// Item on the ground: pick it up.
start() {
  if (marked()) {
    hide()
  }
}

touch() {
  mark()
  hide()
  give(me.item, me.amount)
}

interact() {
  touch()
}
"#,
        default_sprite: "Apple",
        default_name: "Apple",
        solid: false,
    },
    BehaviorDef {
        id: "shop",
        name: "Shopkeeper",
        icon: "💰",
        desc: "Sells up to 3 items for Gold.",
        params: &[
            p("greeting", "Greeting", Text, "Welcome! What would you like?"),
            p("item1", "Item 1", Item, "Apple"),
            p("price1", "Price 1", Number, "5"),
            p("item2", "Item 2 (optional)", Item, "Potion"),
            p("price2", "Price 2", Number, "15"),
            p("item3", "Item 3 (optional)", Item, ""),
            p("price3", "Price 3", Number, "30"),
            p("thanks", "After buying", Text, "Thank you! Come again!"),
        ],
        code: r#"// Shopkeeper: sells items for Gold.
interact() {
  facePlayer()
  const goods = []
  for (const n of [1, 2, 3]) {
    if (me["item" + n]) goods.push({ item: me["item" + n], price: me["price" + n] })
  }
  const pick = ask(me.greeting, goods.map(g => g.item + " " + g.price + "G"), "Nothing")
  const good = goods.find(g => g.item + " " + g.price + "G" == pick)
  if (!good) {
    say("See you later!")
  } else if (take("Gold", good.price)) {
    sound("coin")
    give(good.item, 1, true)
    say(me.thanks)
  } else {
    sound("error")
    say(`Sorry, you need ${good.price} Gold for that.`)
  }
}
"#,
        default_sprite: "Shopkeeper",
        default_name: "Shopkeeper",
        solid: true,
    },
    BehaviorDef {
        id: "quest",
        name: "Quest Giver",
        icon: "❗",
        desc: "Asks for an item. When the player brings it, gives a reward.",
        params: &[
            p("want", "Wants item", Item, "Apple"),
            p("ask", "Asking lines", Lines, "I'm so hungry...\nCould you bring me an Apple?"),
            p("thanks", "Thank-you lines", Lines, "An Apple! Thank you so much!\nPlease take this."),
            p("reward", "Reward item", Item, "Gold"),
            p("amount", "Reward amount", Number, "10"),
            p("done", "Lines after the quest", Lines, "Thanks again for the apple!"),
        ],
        code: r#"// Quest giver: asks for an item and gives a reward.
interact() {
  facePlayer()
  if (marked()) {
    sayLines(me.done)
  } else if (has(me.want)) {
    take(me.want, 1)
    sayLines(me.thanks)
    if (me.reward != "") {
      give(me.reward, me.amount)
    }
    mark()
  } else {
    sayLines(me.ask)
  }
}
"#,
        default_sprite: "Villager",
        default_name: "Quest Giver",
        solid: true,
    },
    BehaviorDef {
        id: "gift",
        name: "Gift Giver",
        icon: "🎁",
        desc: "Gives the player an item the first time you talk.",
        params: &[
            p("lines", "What to say", Lines, "You look like an adventurer.\nHere, take this!"),
            p("item", "Gift item", Item, "Potion"),
            p("amount", "How many", Number, "1"),
            p("after", "Lines after", Lines, "Use it well!"),
        ],
        code: r#"// Gift giver: gives an item once.
interact() {
  facePlayer()
  if (marked()) {
    sayLines(me.after)
    return
  }
  sayLines(me.lines)
  give(me.item, me.amount)
  mark()
}
"#,
        default_sprite: "Villager",
        default_name: "Kind Stranger",
        solid: true,
    },
    BehaviorDef {
        id: "locked",
        name: "Locked Door / Gate",
        icon: "🔒",
        desc: "Blocks the way until the player has the right key item.",
        params: &[
            p("key", "Key item needed", Item, "Key"),
            p("use_up", "Key is used up", Bool, "true"),
            p("locked", "Message when locked", Text, "It's locked. Maybe a Key would open it."),
        ],
        code: r#"// Locked gate: opens with a key item, then stays open.
start() {
  if (marked()) {
    hide()
  }
}

interact() {
  if (has(me.key)) {
    if (me.useUp) {
      take(me.key, 1)
    }
    sound("secret")
    say("You opened it with the " + me.key + "!", "")
    mark()
    hide()
  } else {
    sound("error")
    say(me.locked, "")
  }
}
"#,
        default_sprite: "Gate",
        default_name: "Locked Gate",
        solid: true,
    },
    BehaviorDef {
        id: "trigger",
        name: "Step Trigger",
        icon: "✨",
        desc: "Invisible. Shows a message when the player steps here.",
        params: &[p("lines", "Message", Lines, "You hear birds singing."), p("once", "Only once", Bool, "true")],
        code: r#"// Trigger: show a message when the player steps here.
start() {
  if (me.once && marked()) {
    hide()
  }
}

touch() {
  if (me.once) {
    mark()
    hide()
  }
  sayLines(me.lines, "")
}
"#,
        default_sprite: "",
        default_name: "Trigger",
        solid: false,
    },
    BehaviorDef {
        id: "chat",
        name: "Dialog with choices",
        icon: "🔀",
        desc: "Plays a dialog when the player talks to it. Make dialogs (with choices) in Story > Dialogs.",
        params: &[p("dialog", "Dialog", Dialog, "")],
        code: r#"// Dialog: talk with choices (made in Story > Dialogs).
interact() {
  facePlayer()
  talk(me.dialog)
}
"#,
        default_sprite: "Villager",
        default_name: "Talker",
        solid: true,
    },
    BehaviorDef {
        id: "switch",
        name: "Switch (fires an event)",
        icon: "⚡",
        desc: "When the player uses it, it flips and fires an event. Things that wait for the event appear or disappear.",
        params: &[
            p("event", "Event to fire", Event, "switch_on"),
            p("message", "Message (optional)", Lines, "Click!"),
            p("once", "Only once", Bool, "true"),
        ],
        code: r#"// Switch: fire an event when used.
start() {
  if (happened(me.event)) { frame(2) }
}

interact() {
  if (me.once && happened(me.event)) {
    say("It won't move any more.", "")
    return
  }
  sound("select")
  if (happened(me.event)) {
    frame(1)
    unfire(me.event)
  } else {
    frame(2)
    fire(me.event)
  }
  sayLines(me.message, "")
}
"#,
        default_sprite: "Lever",
        default_name: "Switch",
        solid: true,
    },
    BehaviorDef {
        id: "cutscene",
        name: "Cutscene Trigger",
        icon: "🎬",
        desc: "Invisible. Plays a scene when the player steps here. Make scenes in Story > Scenes.",
        params: &[p("scene", "Scene", Scene, ""), p("once", "Only once", Bool, "true")],
        code: r#"// Cutscene trigger: play a scene when the player steps here.
start() {
  if (me.once && marked()) {
    hide()
  }
}

touch() {
  if (me.once) {
    if (marked()) { return }
    mark()
    hide()
  }
  playScene(me.scene)
}
"#,
        default_sprite: "",
        default_name: "Cutscene",
        solid: false,
    },
    BehaviorDef {
        id: "screen",
        name: "Open a Screen",
        icon: "🖼",
        desc: "Opens a screen (a menu you drew in the Screens tab) when the player checks it. Good for notice boards, shops, maps...",
        params: &[p("screen", "Screen", Screen, "")],
        code: r#"// Open a screen made in the Screens tab.
interact() {
  openScreen(me.screen)
}
"#,
        default_sprite: "Sign",
        default_name: "Notice Board",
        solid: true,
    },
    BehaviorDef {
        id: "enemy",
        name: "Enemy (monster)",
        icon: "👾",
        desc: "A monster that fights the player. Pick how it moves in the settings, or write its script. Beat it with the sword (Z). Touching it hurts.",
        params: &[
            p("moves", "How it moves", Choice(ENEMY_AIS), "Wander and chase"),
            p("health", "Health", Number, "2"),
            p("damage", "Damage (half hearts)", Number, "1"),
            p("speed", "Speed (tiles per second)", Number, "2"),
            p("sees", "Sees the player from (tiles)", Number, "5"),
            p("throws", "It throws (a picture)", Item, ""),
            p("effect", "Its hit also does", Effect, ""),
            p("drops", "Leaves behind", Drops, DROPS),
            p("xp", "Gives XP", Number, "1"),
            p("bar", "Health bar", Choice(BARS), "When hurt"),
            p("once", "Stays defeated (for bosses)", Bool, "false"),
        ],
        code: "",
        default_sprite: "Slime",
        default_name: "Slime",
        solid: true,
    },
    BehaviorDef {
        id: "pot",
        name: "Pot (lift, throw, smash)",
        icon: "🍯",
        desc: "Press Z next to it to lift it, Z again to throw it. The sword smashes it too. It may hide a heart or gold. Pots come back when you return to the map.",
        params: &[
            p("drops", "Hides", Drops, DROPS),
        ],
        code: "",
        default_sprite: "Pot",
        default_name: "Pot",
        solid: true,
    },
    BehaviorDef {
        id: "bush",
        name: "Bush (cut it)",
        icon: "🌿",
        desc: "Blocks the way until the player cuts it with the sword. Bushes grow back when you return to the map.",
        params: &[
            p("drops", "Hides", Drops, DROPS),
        ],
        code: "",
        default_sprite: "Bush",
        default_name: "Bush",
        solid: true,
    },
    BehaviorDef {
        id: "shutter",
        name: "Shutter Door",
        icon: "⬛",
        desc: "A dungeon door that slams shut while you are in a room with monsters, and opens by itself when they are all beaten (or when an event fires). With the sliding-screen camera every screen is its own room. Put it in a doorway of the room it guards.",
        params: &[
            p("opens", "Opens", Choice(SHUTTER_OPENS), "When the room's monsters are beaten"),
            p("event", "Event (for \"When an event fires\")", Event, ""),
        ],
        code: "",
        default_sprite: "Shutter",
        default_name: "Shutter",
        solid: true,
    },
    BehaviorDef {
        id: "custom",
        name: "Custom Script (code)",
        icon: "📜",
        desc: "Write your own code (JavaScript). Use the Function Library to find functions.",
        params: &[],
        code: "",
        default_sprite: "Villager",
        default_name: "Scripted",
        solid: true,
    },
];

pub const CUSTOM_TEMPLATE: &str = r#"// My script! These functions run when things happen:
//   interact()  the player talks to me / checks me
//   touch()     the player walks into me
//   start()     the map just loaded

interact() {
  facePlayer()
  say("Hi! Edit my script to change what I say.")
  if (ask("Do you like coding?", "Yes!", "Not yet") == "Yes!") {
    emote("heart")
    say("Me too!")
  } else {
    say("Don't worry, it's easy. Try the Function Library!")
  }
}
"#;

pub fn get(id: &str) -> &'static BehaviorDef {
    BEHAVIORS.iter().find(|b| b.id == id).unwrap_or(&BEHAVIORS[0])
}

pub fn default_params(id: &str) -> std::collections::BTreeMap<String, String> {
    get(id).params.iter().map(|p| (p.key.to_string(), p.default.to_string())).collect()
}

pub fn split_lines(s: &str) -> Vec<String> {
    s.lines().map(|l| l.trim_end().to_string()).filter(|l| !l.trim().is_empty()).collect()
}

pub fn parse_num(s: &str) -> f64 {
    s.trim().parse::<f64>().unwrap_or(0.0)
}

pub fn parse_bool(s: &str) -> bool {
    matches!(s.trim().to_lowercase().as_str(), "true" | "yes" | "1" | "on")
}

/// Turn a behavior + its settings into an editable custom script.
pub fn to_custom_code(id: &str, params: &std::collections::BTreeMap<String, String>) -> String {
    if crate::actions::is_action(id) {
        return crate::actions::code(id, params);
    }
    let b = get(id);
    if b.code.is_empty() {
        return CUSTOM_TEMPLATE.to_string();
    }
    let o = crate::project::Object { behavior: id.into(), params: params.clone(), ..Default::default() };
    let card = crate::cards::object_card(&o, true);
    if card.is_empty() {
        return b.code.to_string();
    }
    format!("// These are the settings. In the script they are me.something\n{card}\n{}", b.code)
}

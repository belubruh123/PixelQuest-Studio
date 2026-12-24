//! "Snowlight Eve": a Christmas adventure in the snow, made to show how little code a game needs.
//! Items have their own short scripts, people are a few lines each, and how everything
//! moves (walking, swinging, floating, snow, night) is picked from a list.
//!
//! The story: a storm blew the three Star Lights off the Great Snowlight Tree of Pinebell.
//! Holly gets a candy cane sword, beats the Candy Witch in the Gingerbread Wood (red), puts a
//! snowman together on the Frozen Lake (gold), melts the gate of the Ice Castle, beats the
//! Nutcracker General (blue) and lights the tree again.

use crate::anim::{Light, Loop, Pace, Swing, Walk, Weather};
use crate::build::{self, HUT};
use crate::items::{self, Item, Kind};
use crate::pack;
use crate::project::*;
use crate::sample::{base_project, place};
use crate::sample_adv::{chest, door, event_shutter, holes, person, scripted, shutter, sign};
use crate::screens::{self, Align, ElemKind, UiElem};
use crate::story::*;

// ---------------------------------------------------------------------------
// The plans of the maps: every letter is one square. T trees, = path, c cobbles, ~ ice,
// . snow, , sparkling snow, o and f small plants, s sugar, B a bush to cut.
// ---------------------------------------------------------------------------

#[rustfmt::skip]
const PINEBELL: [&str; 36] = [
    "TTTTTTTTTTTTTTTTTTTTT==TTTTTTTTTTTTTTTTTTTTT",
    "TTTTTTTTTTTTTTTTTTTTT==TTTTTTTTTTTTTTTTTTTTT",
    "TTTTTTTTTTTTTTTTTTTTT==TTTTTTTTTTTTTTTTTTTTT",
    "TTTTTTTTTTTTTTTTTTTTT==TTTTTTTTTTTTTTTTTTTTT",
    "TTTTTT.,.,.,..TTT....==o,..TTT......,oTTTTTT",
    "TTTTTT....o,..TTT....==....TTT......f....TTT",
    "TTTTTT..,o....TTT....==..o,......,..o....TTT",
    "TTT..................==.....,....f.....,.TTT",
    "TTT..........f.,.===========..o.,......,.TTT",
    "TTT.....,........===========..,..,.....,,TTT",
    "TTT..............==.,.....==........o,.,.TTT",
    "TTT..o.,..o.,....==.,,....==.o...........TTT",
    "TTT...........f.,==..,....==.,........,..TTT",
    "TTT........o....ccccccccccccc,......=o..,TTT",
    "TTT...=.f...,..,ccccccccccccc.......=....TTT",
    "TTT.,.=.........ccccccccccccc.......=,...TTT",
    "TTT=..=....o..foccccccccccccc.....o.=....TTT",
    "================ccccccccccccc===============",
    "TTTTT===========ccccccccccccc===============",
    "TTT..,.,........ccccccccccccc..,....o...,TTT",
    "TTT..,o....,....ccccccccccccc..o..o.f....TTT",
    "TTT.o,......,...ccccccccccccc.o..........TTT",
    "TTT..f..........ccccccccccccc..,..o......TTT",
    "TTT........o~~~~~~..,==...,..............TTT",
    "TTT.........~~~~~~...==...o....f....o....TTT",
    "TTT.....o...~~~~~~...==..o..,......f..,..TTT",
    "TTT.,.........~~.....==...o............,oTTT",
    "TTT...........,......==f......o..,.......TTT",
    "TTT.....===========================..,.TTTTT",
    "TTT...,.===========================.,..TTTTT",
    "TTTTT.....o...............,..,o........TTTTT",
    "TTTTT.................,f.o.........,...TTTTT",
    "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
    "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
    "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
    "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
];

#[rustfmt::skip]
const WOOD: [&str; 30] = [
    "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
    "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
    "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
    "TTTT.......TTTTTTTTTTTTTTTT....TTTTTTTTT",
    "TTTT.....s.TTTTTTTTTTTTTT......s.TTTTTTT",
    "TTTT.......TTTTTTTTTTTTT.......ss.TTTTTT",
    "TTTT....s..TTTTTTTTTTTT............TTTTT",
    "TTTT.......TTTTTTTTTTTTT......ss..TTTTTT",
    "TTTT...s...TTTT.TTTTTTTTT...s....TTTTTTT",
    "TT.................TTTTTTTT....TTTTTTTTT",
    "TT.....==s......s...TTTTTTTTBBTTTTTTTTTT",
    "TT.....==..s.........TTTTTTT..TT...TTTTT",
    "TTs.ss.===========.s.TTTTTTT.........TTT",
    "TT.s.s.===========...TTTTTTTT....s....TT",
    "TT..............==..TTTTTTTTT.==========",
    "TTs.............==.TTTTTTTTT..==========",
    "TTTTTTTTTTTTTTTT==TTTTTTTTTTT.==......TT",
    "TTTTTTTTTTTTTTTTBBTTTTTTTT.TT.==......TT",
    "TTTTTTTTTTT..s..==..TTT.......==.....TTT",
    "TTTTTTTTTT......==...Ts.....s.==...TTTTT",
    "TTTT....T.......==.........s..==TTTTTTTT",
    "TTTs....s.......================TTTTTTTT",
    "TTTs.....B......================TTTTTTTT",
    "TT.......B..........ss......s...TTTTTTTT",
    "TTT.....sTTs........TT.s.......TTTTTTTTT",
    "TTT......TTT.......TTTT.......TTTTTTTTTT",
    "TTTT.s..TTTTTTTTTTTTTTTTTT.TTTTTTTTTTTTT",
    "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
    "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
    "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
];

#[rustfmt::skip]
const LAKE: [&str; 28] = [
    "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
    "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
    "TTTTTT......TTT.....,.....TTT......TTTTT",
    "TTTTTT......TTT....,.,....TTT...o..TTTTT",
    "TTTTTT...........,..,...,..........TTTTT",
    "TTTTTT...o............,o.o............TT",
    "TT.o,.....,.................,.,.......TT",
    "TT.,....,,.,.....fo............,,..,.fTT",
    "TT...,,,.......~~~~~~~~~~~o...........TT",
    "TT..oo....,..~~~~~~~~~~~~~~~..........TT",
    "TT.........~~~~~~~~~~~~~~~~~~~.o......TT",
    "TT.....f..~~~~~~~~~~~~~~~~~~~~~..o...,TT",
    "TT........~~~~~~~~..o..~~~~~~~~.,.....TT",
    "=======.,~~~~~~~~.,.....~~~~~~~~.,...oTT",
    "=======o.~~~~~~~~.,..,.,~~~~~~~~,o....TT",
    "TT......,~~~~~~~~~.....~~~~~~~~~......TT",
    "TT,....o.f~~~~~~~~~~~~~~~~~~~~~,......TT",
    "TT..,...,.~~~~~~~~~~~~~~~~~~~~~,...o,.TT",
    "TT.,.,.....~~~~~~~~~~~~~~~~~~~,,...,..TT",
    "TT,.......f,.~~~~~~~~~~~~~~~...,..of..TT",
    "TT.....o.o.....~~~~~~~~~~~f......,.o..TT",
    "TT,..o.,......,,.........f..,......o..TT",
    "TTTTTTT..........,.,......f,......,.TTTT",
    "TTTTTTT.o,....,....o.,.,...,o,.o...,TTTT",
    "TTTTTTT,.,............,......,..f...TTTT",
    "TTTTTTT...,..o.........o..,,.......oTTTT",
    "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
    "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT",
];

#[rustfmt::skip]
const ROAD: [&str; 36] = [
    "TTTTTTTTTTTTTTTTTTTTTTTTTT",
    "TTTTTTTTo.........TTTTTTTT",
    "TTTTTTTT....,...,.TTTTTTTT",
    "TTTTTTTTo,.....,..TTTTTTTT",
    "TTTTTTTT......,...TTTTTTTT",
    "TTTTTTTT..........TTTTTTTT",
    "TTTTTTTT...o..,...TTTTTTTT",
    "TTTTTTTT....o...,.TTTTTTTT",
    "TTTTTTTT...o......TTTTTTTT",
    "TTTTTTTT.,..,.....TTTTTTTT",
    "TTTTTTTT..,......,TTTTTTTT",
    "TTTTTTTT,...,.....TTTTTTTT",
    "TTT..cccccc====cccccc,.TTT",
    "TTT.,cccccc====cccccc..TTT",
    "TTT..cccccc====cccccc.,TTT",
    "TTT..cccccc====cccccc..TTT",
    "TTT..cccccc====cccccc..TTT",
    "TTT..cccccc====cccccc..TTT",
    "TTTTTTTT....==.....TTTTTTT",
    "TTTTTTTT....==.....TTTTTTT",
    "TTTTTTTT....==..o..TTTTTTT",
    "TTTTT.,....o=======TTTTTTT",
    "TTTo..o.....=======..TTTTT",
    "TTT,.......TT....==,o.TTTT",
    "TT,....oo..T.....==...oTTT",
    "TTT,......TT.....==.,..TTT",
    "TTT.o.o...TT.o.,.==.,..TTT",
    "TTTTT...TTTTT,...==...TTTT",
    "TTTTTTTTTTTTTT...==..TTTTT",
    "TTTTTTTTT...=======TTTTTTT",
    "TTTTTTTT....=======TTTTTTT",
    "TTTTTTTT....==....TTTTTTTT",
    "TTTTTTTT....==..,.TTTTTTTT",
    "TTTTTTTTT...==...TTTTTTTTT",
    "TTTTTTTTTTTT==TTTTTTTTTTTT",
    "TTTTTTTTTTTT==TTTTTTTTTTTT",
];

#[rustfmt::skip]
const CASTLE: [&str; 27] = [
    "WDTWWNWTWWWTWWDDWWTWWWTWNWWTDW",
    "#........##........##........#",
    "#..M..M..##........##..M..M..#",
    "#........##c......c##........#",
    "#...,....##....,...##....,...#",
    "#..M..M..##........##..M..M..#",
    "#........##c......c##........#",
    "#........##........##........#",
    "####s##########s#########s####",
    "WDWWnWWTWWWTWWWnDWTWWNWWTnWTWW",
    "#........##........##........#",
    "#.P....P.##.S....S.##........#",
    "#....,...##........##..P..P..#",
    "#........##...,....##........#",
    "#.P....P.##.S....S.##....,...#",
    "#........##.,......##..P..P..#",
    "#........##........##........#",
    "####s#########ss#######s######",
    "WDWWnWNWTWWTWWnnWWTWWNWnWTWNWW",
    "#........##........##........#",
    "#..K..K..##.S....S.##........#",
    "#........##........##........#",
    "#...,....ew........ew........#",
    "#........##....,...##.,......#",
    "#..K..K..##.S....S.##........#",
    "#........##........##........#",
    "##############ss##############",
];

// ---------------------------------------------------------------------------
// People and things: short scripts in the easy functions
// ---------------------------------------------------------------------------

const GRANNY: &str = r#"// Granny wakes Holly up, knits the scarf and has warm soup.
face("player")
if (once()) {
  say(["Good morning, Holly dear! Did the storm wake you, too?", "Our Snowlight Tree is dark. On Christmas Eve!"])
  say(["Father Winter is down at the tree. Go and see if you can help him.", "And open your present first. It is cold outside!"])
} else if (happened("snowman met") && once("scarf")) {
  say(["A snowman without a scarf? The poor thing!", "I just finished this one. Take it to him."])
  give("Wool Scarf")
} else if (hp() < maxHp()) {
  say("You look frozen, dear. Have some soup.")
  heal()
  sound("heal")
} else {
  say("Take care out there, dear. And keep your hat on!")
}
"#;

const FATHER_WINTER: &str = r#"// Father Winter tells where the three Star Lights are.
face("player")
let stars = count("Red Star Light") + count("Gold Star Light") + count("Blue Star Light")
if (happened("tree lit")) {
  say("Merry Christmas, Holly!")
} else if (once()) {
  say(["Holly! Look at our tree...", "Last night the storm blew its three STAR LIGHTS away.", "Without them the snow never stops, and Christmas can't find us."])
  say(["The RED one fell into the Gingerbread Wood, in the west.", "The GOLD one fell on the Frozen Lake, in the east.", "And the BLUE one is in the Ice Castle, in the north."])
  say("Don't go with empty hands! See Nib in the Toy Workshop first. It is the big red house in the south.")
} else if (stars == 3) {
  say("You have all three! Quick, put them up in the tree!")
} else if (!has("Candy Cane Sword")) {
  say("Nib the elf has something for you, in the Toy Workshop in the south.")
} else {
  say("You found " + stars + " of the 3 Star Lights.")
  if (!has("Red Star Light")) { say("The red one is in the Gingerbread Wood, in the west.") }
  if (!has("Gold Star Light")) { say("The gold one is on the Frozen Lake, in the east.") }
  if (!has("Blue Star Light")) { say("The blue one is in the Ice Castle, up north. Only the warm light of the other two can melt its gate.") }
}
"#;

const TREE: &str = r#"// The Great Snowlight Tree. With all three Star Lights the game is won.
let stars = count("Red Star Light") + count("Gold Star Light") + count("Blue Star Light")
if (stars < 3) {
  say(["The Great Snowlight Tree is dark and cold.", "Star Lights found: " + stars + " of 3"], "")
} else {
  say("You lift the Star Lights up, one after the other...", "")
  take("Red Star Light")
  take("Gold Star Light")
  take("Blue Star Light")
  music()
  sound("warp")
  shake(0.8)
  wait(0.8)
  fire("tree lit")
  sound("secret")
  sky("night")
  sky("sparkles")
  hop("player")
  music("Merry Christmas")
  wait(1.5)
  sky("fireworks")
  anim("bounce", "Father Winter")
  anim("bounce", "Tilly")
  say(["It shines! Holly, it SHINES!", "The storm is over. Christmas has found Pinebell after all."], "Father Winter")
  if (get("gifts") == 3) {
    say("And every present is where it belongs. You thought of everybody.", "Father Winter")
  }
  say("Merry Christmas, Holly!", "Tilly")
  theEnd("Merry Christmas from Pinebell!\nThanks for playing SNOWLIGHT EVE.")
}
"#;

const NIB: &str = r#"// Nib the elf: the first weapon, and three presents to deliver.
face("player")
if (once()) {
  say(["Holly! You want to find the Star Lights? All alone?", "Then take this. I made it this morning. It is sweet, but VERY hard."])
  give("Candy Cane Sword")
  say(["Press {Z} to swing it.", "Could you help me, too? My sleigh is stuck in the snow, and three presents are not delivered yet!"])
  give("Red Present")
  give("Striped Present")
  give("Round Present")
  say(["The red one is for little Tilly, on the plaza.", "The striped one is for Carol, who sings all day.", "And the round one is for old Finn, out on the ice."])
} else if (get("gifts") == 3 && once("thanks")) {
  say(["All three delivered? You are faster than my sleigh!", "This one has no name on it. I think it is for you."])
  give("Snowflake Shield")
} else if (get("gifts") == 3) {
  say("Only one day until Christmas. Back to work!")
} else {
  say("Presents delivered: " + (get("gifts") || 0) + " of 3. Tilly is on the plaza, Carol sings at home, Finn fishes on the lake.")
}
"#;

const TILLY: &str = r#"// Tilly wants a snowball fight. interact() is talking, hit() is a snowball on the nose.
interact() {
  face("player")
  if (take("Red Present")) {
    say(["For me? A little wooden train!", "Thank you, thank you, thank you!"])
    add("gifts")
    give("Gold", 15)
  } else if (once("snowballs")) {
    say(["Snowball fight!", "Here, these are for you. Bet you can't hit me!"])
    give("Snowball")
    say("Choose them in your bag ({X}), stand back, and press {Z}.")
  } else {
    say("Na na na, you can't hit me!")
  }
}

hit() {
  hop()
  sound("jump")
  emote("heart")
  if (once("hit")) {
    say(["Ha ha! Right on the nose!", "You win! Here, I found this in the snow."])
    give("Gold", 10)
  }
}
"#;

const CAROL: &str = r#"// Carol sings. A good song makes every heart full.
face("player")
if (take("Striped Present")) {
  say(["For me? Oh! A new song book!", "Now I can sing something else. Everybody will be so happy."])
  add("gifts")
  give("Gold", 15)
} else {
  emote("note")
  say(["Snow on the roof, snow on the lake,", "a light in the window for everyone's sake!"])
  heal()
  sound("heal")
  say("A song warms you up, doesn't it?")
}
"#;

const FINN: &str = r#"// Old Finn fishes. For his present he gives you his fast skates.
face("player")
if (take("Round Present")) {
  say(["A present? For an old fisher like me?", "A new bobber! Shiny and round. Ha!"])
  add("gifts")
  say("Take my old skates. With them you never slip!")
  give("Ice Skates")
} else {
  say(["Psst. The fish are asleep.", "Did you see the poor snowman, out there in the middle of the lake?"])
}
"#;

const BAKER: &str = r#"// The bakery. What it costs is in the Items tab.
say("Welcome! Everything is still warm.")
shop("Hot Cocoa", "Gingerbread Cookie", "Candy Cane", "Christmas Pudding")
say("Come back soon, dear!")
"#;

const GUARD: &str = r#"// He lets nobody into the wood who can't defend themselves.
face("player")
if (has("Candy Cane Sword")) {
  say(["Is that one of Nib's candy cane swords?", "Then you may pass. Watch out for the gingerbread men. They bite back!"])
  walk("up")
  face("down")
  fire("wood open")
} else {
  say(["Stop! The Gingerbread Wood is full of naughty cookies.", "You need something to defend yourself. Ask Nib in the Toy Workshop."])
}
"#;

const REINDEER: &str = r#"// A reindeer with a sweet tooth.
face("player")
if (take("Candy Cane")) {
  sound("heal")
  hop()
  emote("heart")
  say("(Juniper munches the candy cane and shakes her head. A little bell falls off!)", "")
  give("Sleigh Bell")
} else if (has("Sleigh Bell")) {
  emote("heart")
} else {
  say("(Juniper sniffs your pockets. She would love a Candy Cane. The bakery has them.)", "")
}
"#;

const CRUMB: &str = r#"// The only friendly gingerbread man.
face("player")
if (has("Red Star Light")) {
  say("You beat the Candy Witch! The whole wood smells of cinnamon again!")
} else {
  say(["Don't hit me! I am one of the good ones!", "The Candy Witch took the red star. It bakes her cookies now."])
  say(["Her house is at the end of the cookie path.", "She throws candy canes, then she takes a rest. That is your chance!"])
}
"#;

const BARNABY: &str = r#"// A snowman in pieces. With a hat, a scarf and a nose he is happy again.
if (once()) {
  say(["Brrr... oh! Somebody is here!", "The storm blew me to pieces. My top hat, my scarf, my nose of coal... all gone!"])
  say("Bring them back to me, and I will show you something GOLDEN that fell out of the sky.")
  fire("snowman met")
} else if (has("Top Hat") && has("Wool Scarf") && has("Coal Lump")) {
  say("My hat! My scarf! My nose! Stand back...")
  take("Top Hat")
  take("Wool Scarf")
  take("Coal Lump")
  anim("shake")
  wait(1)
  sound("secret")
  fire("snowman whole")
  wait(0.5)
  say(["I can smell again! And I look wonderful!", "A promise is a promise. This fell right on my head."])
  give("Gold Star Light")
  say("And take this. Shake it when there is too much trouble around you.")
  give("Snow Globe")
} else {
  if (!has("Top Hat")) { say("My hat blew up north, where the wolves are.") }
  if (!has("Wool Scarf")) { say("A scarf... does somebody in Pinebell knit?") }
  if (!has("Coal Lump")) { say("A lump of coal would be a fine nose. Somebody made a fire, south of the lake.") }
}
"#;

const ICE_GATE: &str = r#"// The gate of the castle is frozen shut. Only warm star light melts it.
if (has("Red Star Light") && has("Gold Star Light")) {
  say("The Star Lights in your bag begin to glow...", "")
  anim("shake")
  sound("warp")
  wait(0.8)
  anim("stop")
  fire("castle open")
  sound("secret")
} else {
  say(["A wall of ice, as cold as the stars.", "Something very warm could melt it. Two Star Lights, maybe?"], "")
}
"#;

const GENERAL_HALL: &str = r#"// The General speaks when you come into his hall.
touch() {
  if (happened("general beaten")) return
  music("The Nutcracker General")
  if (once()) {
    say(["HALT! Who marches into MY hall?", "The blue star keeps my castle cold. You will never have it!"], "Nutcracker General")
  }
}
"#;

const KITCHEN: &str = r#"// The Candy Witch is at home. When she is beaten, her kitchen is a cozy place.
if (happened("witch beaten")) {
  music("By the Fire")
} else if (once()) {
  say(["Who is that in MY kitchen?", "The star is mine! Nothing bakes cookies like a star!"], "Candy Witch")
}
"#;

const JINGLE: &str = r#"// Jingle and the hole in the sack: catch the presents that fall out of the sky.
const ALL = 24               // so many fall

start() {
  set("catching", false)
}

interact() {
  face("player")
  if (get("catching")) return
  if (once()) {
    say(["Oh no, oh no, oh no! There is a HOLE in Father Winter's sack!", "Now the presents are falling out of the sky, all over the field!"])
  }
  if (!ask("Will you help me catch them?")) {
    say("I'll wait here and look at the sky...")
    return
  }
  set("caught", 0)
  set("falling", ALL)
  set("catching", true)
  music("Catch the Presents")
  notify("Catch the presents!")
  after(1, nextOne)
}

// A present falls close to the player, again and again, until the sack is empty.
nextOne() {
  add("falling", -1)
  let x = player.x + random(-3, 3)
  let y = player.y + random(-2, 3)
  if (x < 31) x = 34           // only on the field in front of Jingle
  if (x > 40) x = 37
  if (y < 17) y = 19
  if (y > 27) y = 24
  drop("Lost Present", 1, { x: x, y: y })
  if (get("falling") > 0) after(0.85, nextOne)
  else after(4, theCount)
}

theCount() {
  const n = get("caught")
  const best = get("best catch") || 0
  set("catching", false)
  music("Snowlight Waltz")
  sound("secret")
  say(`The sack is empty! You caught ${n} of ${ALL} presents.`, "Jingle")
  if (n > best) set("best catch", n)
  if (n >= 16 && once("champion")) {
    say(["That was AMAZING! You should fly with us next year!", "This is for you. It is big and warm."], "Jingle")
    give("Heart Container")
  } else if (n >= 8) {
    say("Well caught! Here is something for your help.", "Jingle")
    give("Gold", n)
  } else {
    say("Watch their shadows on the snow. That is where they land!", "Jingle")
  }
}
"#;

const WITCH: &str = r#"// The Candy Witch calls her cookies when she has lost half of her health.
hit(strength) {
  me.hurt(strength)
  if (me.health > 0 && me.health <= me.maxHealth / 2 && once("angry")) {
    me.emote("!")
    sound("warp")
    shake(0.4)
    notify("Cookies! Help me!")
    spawn("Naughty Gingerbread", me.x - 2, me.y)
    spawn("Naughty Gingerbread", me.x + 2, me.y)
  }
  if (me.health <= 0) music("By the Fire")
}
"#;

const GENERAL: &str = r#"// The General calls his guards when he has lost half of his health.
hit(strength) {
  me.hurt(strength)
  if (me.health > 0 && me.health <= me.maxHealth / 2 && once("angry")) {
    me.emote("!")
    sound("warp")
    shake(0.6)
    sky("blizzard")
    notify("GUARDS! TO ME!")
    spawn("Windup Nutcracker", 12, 3)
    spawn("Windup Nutcracker", 17, 3)
    drop("Heart", 1, { x: 14, y: 6 })        // somebody up there likes you
  }
  if (me.health <= 0) music("Frozen Halls")
}
"#;

// ---------------------------------------------------------------------------
// Items: what they do is in their own script
// ---------------------------------------------------------------------------

fn items(p: &mut Project) {
    let mut item = |name: &str, text: &str, change: &dyn Fn(&mut Item)| {
        if let Some(i) = items::add_from_pack(p, name) {
            p.items[i].text = text.into();
            change(&mut p.items[i]);
        } else {
            debug_assert!(false, "the pack has no item {name}");
        }
    };
    let keep = |_: &mut Item| {};
    for (name, color) in [("Red Star Light", "red"), ("Gold Star Light", "gold"), ("Blue Star Light", "blue")] {
        item(name, "One of the three lights of the Great Snowlight Tree.", &|i| {
            i.anim = Loop::Float;
            i.script = format!("// A light for the tree. It shines in your hands, too.\ngot() {{\n  sound(\"secret\")\n  player.glow(4)\n  say([\"The {color} STAR LIGHT!\", \"It is as warm as a fireplace.\"], \"\")\n}}\n");
        });
    }
    item("Candy Cane Sword", "Sweet, and very hard. Made by Nib.", &keep);
    item("Snowball", "It never melts. Flies far and can hit things you can't reach.", &|i| i.swing = Swing::Throw);
    item("Icicle Blade", "So cold that it freezes what it hits.", &|i| {
        i.effect = "freeze 1.5".into();
    });
    item("Snowflake Shield", "Light as snow, hard as ice.", &keep);
    item("Bobble Hat", "Granny made it. It keeps your ears warm.", &keep);
    item("Warm Coat", "Even a yeti could not bite through it.", &keep);
    item("Snow Globe", "Shake it (V), and everything around you freezes.", &|i| {
        i.kind = Kind::Tool;
        i.script = r#"// All monsters around you freeze for 4 seconds.
interact() {
  sound("secret")
  sky("blizzard")
  for (const m of monsters()) m.freeze(4)
  wait(4)
  sky()                      // the weather of this map again
}
"#
        .into();
    });
    item("Sleigh Bell", "Ring it (V), and Juniper brings you home to Pinebell.", &|i| {
        i.kind = Kind::Tool;
        i.script = r#"// Ring the bell, and the reindeer brings you home.
interact() {
  sound("coin")
  say("Ding-a-ling! You hear hooves in the snow...", "")
  player.go("Pinebell", "Sleigh")
}
"#
        .into();
    });
    item("Magic Mittens", "They make snowballs out of nothing (V).", &|i| {
        i.kind = Kind::Tool;
        i.script = r#"// A snowball out of nothing. The sword can stay in your hand.
interact() {
  shoot(null, 1, "Snowball")
}
"#
        .into();
    });
    item("Ice Skates", "With them you are faster, and you never slip on ice.", &|i| {
        i.bonus.insert("speed".into(), 1.5);
        i.bonus.insert("grip".into(), 1.0);
        i.script = "got() {\n  say([\"Whoosh! You are much faster now!\", \"And the ice isn't slippery any more.\"], \"\")\n}\n".into();
    });
    item("Hot Cocoa", "Warms you up and makes you fast for a while.", &|i| {
        i.price = 8;
        i.effect = "fast 8".into();
    });
    item("Gingerbread Cookie", "Crunchy. This one doesn't bite.", &|i| i.price = 4);
    item("Candy Cane", "Red and white. Reindeer love it.", &|i| i.price = 5);
    item("Christmas Pudding", "So good that your heart grows.", &|i| {
        i.price = 60;
        i.script = r#"// One more heart, for ever.
interact() {
  player.take(item)
  player.maxHealth += 2
  player.heal()
  sound("secret")
  say("You feel warm all over. One more heart!", "")
}
"#
        .into();
    });
    // Two presents that never stay in the bag.
    let gift = p.sprites.iter().find(|s| s.name == "Present").and_then(|s| s.frames.first()).cloned();
    if let Some(f) = gift {
        p.sprites.push(Sprite { name: "Lost Present".into(), kind: SpriteKind::Object, frames: vec![f], fps: 0.0, back: false });
    }
    items::add_new(p, "Lost Present", "Lost Present", "It fell out of Father Winter's sack.", r#"// Caught! One that somebody finds later has a coin in it.
got() {
  player.take(item)
  if (get("catching")) add("caught")
  else give("Gold", 1)
}
"#);
    p.sprites.push(Sprite { name: "Little Gift".into(), kind: SpriteKind::Object, frames: vec![little_gift()], fps: 0.0, back: false });
    items::add_new(p, "Little Gift", "Little Gift", "What is in it?", r#"// It opens as soon as you have it. Something nice is always in it.
got() {
  player.take(item)
  sound("chest")
  const luck = random(1, 10)
  if (luck <= 5) give("Gold", random(4, 9))
  else if (luck <= 7) give("Heart", 2)
  else if (luck <= 9) give("Gingerbread Cookie")
  else give("Hot Cocoa")
}
"#);
    let mut item = |name: &str, text: &str, change: &dyn Fn(&mut Item)| {
        if let Some(i) = items::add_from_pack(p, name) {
            p.items[i].text = text.into();
            change(&mut p.items[i]);
        } else {
            debug_assert!(false, "the pack has no item {name}");
        }
    };
    item("Red Present", "A name is on it: TILLY.", &keep);
    item("Striped Present", "A name is on it: CAROL.", &keep);
    item("Round Present", "A name is on it: FINN.", &keep);
    item("Top Hat", "Very elegant. It smells of carrots.", &|i| i.kind = Kind::Thing);
    item("Wool Scarf", "Long enough for a snowman.", &keep);
    item("Coal Lump", "Black and round. Like a nose.", &|i| i.anim = Loop::Twinkle);
}

/// A small green box with a golden bow, light from the upper left like everything else.
fn little_gift() -> Img {
    const ROWS: [&str; 11] = [
        "..oo...oo..",
        ".oGYo.oYGo.",
        ".oYgGoGgYo.",
        "ooooYYYoooo",
        "oLLLYGgeeeo",
        "oleeYGgeedo",
        "ooooYGgoooo",
        "oLeeYGgeddo",
        "oLeeYGgeddo",
        "oeeeYGgeddo",
        "ooooooooooo",
    ];
    let color = |c: char| match c {
        'o' => 0x1c2830ff,
        'L' => 0x8ce090ff,
        'l' => 0x64c878ff,
        'e' => 0x3c9c5cff,
        'd' => 0x286c48ff,
        'Y' => 0xfff0a0ff,
        'G' => 0xf0c040ff,
        'g' => 0xb87c20ff,
        _ => 0,
    };
    let mut img = Img::new(TS, TS);
    for (y, r) in ROWS.iter().enumerate() {
        for (x, c) in r.chars().enumerate() {
            img.px[(y + 4) * TS + x + 2] = color(c);
        }
    }
    img
}

// ---------------------------------------------------------------------------
// Building blocks
// ---------------------------------------------------------------------------

/// A monster of the pack with its own settings.
fn foe(p: &mut Project, m: usize, kind: &str, x: i32, y: i32) -> usize {
    let Some(i) = pack::get().find(kind) else { return 0 };
    let sprite = pack::sprite(p, i);
    let f = pack::get().pieces[i].fight.clone().unwrap_or_default();
    let o = place(
        &mut p.maps[m],
        "enemy",
        kind,
        x,
        y,
        &[("moves", &f.ai), ("health", &f.hp.to_string()), ("damage", &f.damage.to_string()), ("speed", &f.speed.to_string()), ("sees", &f.sight.to_string()), ("throws", &f.shot), ("effect", &f.effect)],
    );
    p.maps[m].objects[o].sprite = sprite;
    let drops = if kind == "Living Present" { "Little Gift, Gold 60% x5" } else { "Heart 25%, Gold 40% x3, Little Gift 15%" };
    p.maps[m].objects[o].params.insert("drops".into(), drops.into());
    o
}

/// A boss stays beaten and leaves an item.
fn boss(p: &mut Project, m: usize, kind: &str, x: i32, y: i32, drop: &str, event: &str, script: &str) {
    let i = foe(p, m, kind, x, y);
    let o = &mut p.maps[m].objects[i];
    let drops = format!("{drop}, Gold x18, Heart x3");
    for (k, v) in [("once", "true"), ("drops", drops.as_str()), ("bar", "Boss"), ("xp", "10")] {
        o.params.insert(k.into(), v.into());
    }
    o.script = script.into();
    o.fires = event.into();
}

/// Somebody to talk to, with the look of a piece of the pack.
fn npc(p: &mut Project, m: usize, name: &str, piece: &str, (x, y): (i32, i32), script: &str) -> usize {
    build::cast(p, piece, piece);
    scripted(&mut p.maps[m], name, piece, x, y, Dir::Down, script)
}

fn present(p: &mut Project, m: usize, x: i32, y: i32, item: &str, amount: i32) {
    let i = chest(&mut p.maps[m], x, y, item, amount);
    p.maps[m].objects[i].sprite = "Present".into();
    p.maps[m].objects[i].name = "Present".into();
}

fn walls(p: &mut Project, m: usize, x0: i32, y0: i32, x1: i32, y1: i32) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            let i = p.maps[m].idx(x, y);
            p.maps[m].walls[i] = 1;
        }
    }
}

/// A map outside: its plan, snow on the ground (or frosting), small plants and the wood around it.
fn outside(p: &mut Project, name: &str, rows: &[&str], candy: bool) -> usize {
    let m = p.maps.len();
    p.maps.push(Map::new(name, rows[0].len(), rows.len(), -1));
    p.maps[m].camera = CameraMode::Follow;
    if candy {
        build::ground(p, m, rows, &[('T', "Frosting Ground"), ('.', "Frosting Ground"), ('s', "Frosting Ground"), ('B', "Frosting Ground"), ('=', "Cookie Path")]);
        build::scatter(p, m, rows, 's', &["Sugar Crystals"]);
        build::forest(p, m, rows, 'T', &["Candy Tree", "Candy Tree", "Frosted Mushroom Tree"], &["Candy Cane Post", "Gumdrop Bush"]);
    } else {
        build::ground(
            p,
            m,
            rows,
            &[('T', "Fresh Snow"), ('.', "Fresh Snow"), ('o', "Fresh Snow"), ('f', "Fresh Snow"), (',', "Snow Sparkle"), ('=', "Trodden Snow"), ('c', "Snowy Cobbles"), ('~', "Frozen Lake")],
        );
        build::scatter(p, m, rows, 'o', &["Snow Tufts", "Footprints", "Snow Tufts"]);
        build::scatter(p, m, rows, 'f', &["Snowdrops", "Winter Berries"]);
        build::forest(p, m, rows, 'T', &["Snowy Pine Tall", "Snowy Pine Tall", "Snowy Oak"], &["Frosted Birch", "Snowy Pine Small"]);
    }
    m
}

/// A room inside a house.
fn inside(p: &mut Project, name: &str, kind: &str, rows: &[&str], things: &[(&str, i32, i32)], out: (&str, i32, i32)) -> usize {
    let m = p.maps.len();
    let mut map = Map::new(name, rows[0].len(), rows.len(), -1);
    map.music = "By the Fire".into();
    map.light = Light::Evening;
    if let Some(x) = rows[rows.len() - 1].find('.') {
        door(&mut map, x as i32, rows.len() as i32 - 1, out.0, out.1, out.2, "down");
    }
    p.maps.push(map);
    build::room(p, m, kind, rows, things);
    m
}

const HALL: [&str; 10] = [
    "##############",
    "#WNWWDWWWNWWW#",
    "#............#",
    "#............#",
    "#............#",
    "#............#",
    "#............#",
    "#............#",
    "#............#",
    "######.#######",
];

// ---------------------------------------------------------------------------
// The whole game
// ---------------------------------------------------------------------------

pub fn winter() -> Project {
    let mut p = base_project("Snowlight Eve");
    // Only what this game needs of the things every new game starts with.
    p.sprites.retain(|s| ["Sign", "Chest", "Door", "Gate", "Shutter", "Key", "Gold", "Heart", "Heart Container", "Invisible"].contains(&s.name.as_str()));
    for (name, piece) in [("Holly", "Holly the Brave"), ("Pot", "Frozen Pot"), ("Bush", "Holly Bush"), ("Lever", "Snow Lever"), ("Present", "Wrapped Present+Opened Present"), ("Dark Tree", "Great Snowlight Tree"), ("Great Snowlight Tree Lit", "Great Snowlight Tree Lit"), ("Half Snowman", "Half Snowman"), ("Happy Snowman", "Happy Snowman"), ("Ice Wall", "Ice Block")] {
        build::cast(&mut p, name, piece);
    }
    if let Some(i) = p.sprite_index("Lever") {
        let on = p.sprites[i].frames[0].flipped_h(); // the lever tips over
        p.sprites[i].frames.push(on);
    }
    p.songs = crate::winter_music::songs();
    items(&mut p);

    let s = &mut p.settings;
    s.player_sprite = "Holly".into();
    s.movement = MoveStyle::Free;
    s.player_speed = 5.0;
    s.show_hearts = true;
    s.max_hp = 6;
    s.can_attack = false; // what you can do is what you hold
    s.walk = Walk::Bouncy;
    s.start_map = "Holly's House".into();
    (s.start_x, s.start_y, s.start_facing) = (6, 4, Dir::Down);

    p.maps.clear();
    homes(&mut p);
    village(&mut p);
    wood(&mut p);
    lake(&mut p);
    road(&mut p);
    castle(&mut p);
    pack::drop_tiles(&mut p, |_| true);
    story(&mut p);

    // ---- Screens: the hearts, the gold, and a place for every Star Light ----
    p.screens.push(screens::default_pause(&p.settings));
    let mut hud = screens::default_hud(&p.settings);
    for e in hud.elems.iter_mut().filter(|e| e.kind == ElemKind::Hearts) {
        e.w = 9 * 9;
    }
    for (i, star) in ["Red Star Light", "Gold Star Light", "Blue Star Light"].iter().enumerate() {
        let show_if = Cond { kind: CondKind::HasItem, name: star.to_string() };
        hud.add(UiElem { name: star.to_string(), sprite: star.to_string(), x: 1 + 14 * i as i32, y: 11, w: 16, h: 16, show_if, ..UiElem::new(ElemKind::Picture, &p.settings) });
    }
    // How it goes while presents fall out of the sky.
    let (vw, white) = ((p.settings.screen_w * 16) as i32, 0xfff4a0ff);
    hud.add(UiElem {
        name: "Presents".into(),
        text: "Caught {caught}    Left {falling}".into(),
        x: 0,
        y: 128,
        w: vw,
        h: 12,
        align: Align::Center,
        color: white,
        bg: 0x181428a0,
        show_if: Cond { kind: CondKind::Memory, name: "catching".into() },
        ..UiElem::new(ElemKind::Text, &p.settings)
    });
    p.screens.push(hud);
    p.settings.pause_screen = "Pause".into();
    p.settings.hud_screen = "HUD".into();
    p.settings.icon_sprite = "Holly".into();
    items::collect(&mut p);
    p
}

fn homes(p: &mut Project) {
    let mut hut = HUT;
    hut[1] = "#WNWWWWNW#";
    let m = inside(
        p,
        "Holly's House",
        "Home",
        &hut,
        &[("Parlor Christmas Tree", 1, 1), ("Stocking Fireplace", 3, 0), ("Cozy Bed", 7, 2), ("Round Rug", 3, 4), ("Cookie Table", 1, 6), ("Woven Doormat", 4, 8)],
        ("Pinebell", 6, 14),
    );
    for y in [3, 4] {
        let bed = place(&mut p.maps[m], "bed", "Bed", 7, y, &[]);
        p.maps[m].objects[bed].sprite = String::new();
    }
    let g = npc(p, m, "Granny", "Mitten Granny", (4, 4), GRANNY);
    p.maps[m].objects[g].walk = Walk::Waddle;
    present(p, m, 1, 4, "Bobble Hat", 1);

    let m = inside(p, "Bakery", "Home", &hut, &[("Shop Counter", 1, 3), ("Cookie Table", 7, 2), ("Bookshelf", 4, 1), ("Round Table with Meal", 6, 5), ("Potted Fern", 8, 6), ("Woven Doormat", 4, 8)], ("Pinebell", 36, 13));
    npc(p, m, "Pim", "Elf Baker", (2, 2), BAKER);

    let m = inside(p, "Carol's House", "Home", &hut, &[("Parlor Christmas Tree", 7, 1), ("Bookshelf", 1, 1), ("Wide Rug", 3, 4), ("Desk with Papers", 1, 5), ("Woven Doormat", 4, 8)], ("Pinebell", 8, 28));
    let c = npc(p, m, "Carol", "Choir Singer", (5, 4), CAROL);
    (p.maps[m].objects[c].anim, p.maps[m].objects[c].pace) = (Loop::Sway, Pace::Slow);
    p.maps[m].music = "Carol's Song".into(); // you can hear her sing

    let m = inside(
        p,
        "Toy Workshop",
        "Home",
        &HALL,
        &[("Toy Workbench", 2, 3), ("Toy Shelf", 1, 1), ("Toy Shelf", 6, 1), ("Toy Shelf", 10, 1), ("Stocking Fireplace", 7, 0), ("Rocking Horse", 11, 4), ("Toy Workbench", 9, 6), ("Present Pile", 1, 7), ("Woven Doormat", 6, 9)],
        ("Pinebell", 34, 28),
    );
    p.maps[m].music = "Toy Workshop".into();
    npc(p, m, "Nib", "Elf Tinker", (5, 4), NIB);
    present(p, m, 12, 8, "Gold", 10);

    let m = inside(p, "Igloo", "Frost", &["##########", "#WTWWNWTW#", "#........#", "#...,....#", "#........#", "#......,.#", "#........#", "#........#", "####.#####"], &[("Cozy Bed", 1, 2), ("Round Rug", 4, 4), ("Cookie Table", 7, 2)], ("Frozen Lake", 33, 9));
    present(p, m, 8, 6, "Hot Cocoa", 2);
    for y in [3, 4] {
        let bed = place(&mut p.maps[m], "bed", "Bed", 2, y, &[]);
        p.maps[m].objects[bed].sprite = String::new();
    }
}

fn village(p: &mut Project) {
    let m = outside(p, "Pinebell", &PINEBELL, false);
    (p.maps[m].music, p.maps[m].weather, p.maps[m].light) = ("Snowlight Waltz".into(), Weather::Snow, Light::Evening);
    p.maps[m].script = "// Going away ends Jingle's game.\nleave() {\n  set(\"catching\", false)\n}\n".into();
    build::put_all(
        p,
        m,
        &[
            ("Snowy Cottage", 4, 8),
            ("Snowy Town House", 33, 5),
            ("Snowy Cottage", 6, 22),
            ("Toy Workshop", 30, 20),
            ("Bell Arch", 20, 3),
            ("Fairy Lights", 5, 13),
            ("Fairy Lights", 35, 13),
            ("Snowy Street Lamp", 14, 10),
            ("Snowy Street Lamp", 29, 10),
            ("Snowy Street Lamp", 14, 19),
            ("Snowy Street Lamp", 29, 19),
            ("Present Pile", 17, 18),
            ("Present Pile", 25, 18),
            ("Red Sleigh", 31, 14),
            ("Snowy Well", 10, 9),
            ("Happy Snowman", 24, 24),
            ("Little Christmas Tree", 19, 25),
            ("Little Christmas Tree", 24, 30),
            ("Little Christmas Tree", 12, 5),
            ("Snowy Picket Fence", 1, 12),
            ("Snowy Picket Fence", 3, 25),
            ("Snowy Picket Fence", 12, 27),
            ("Snow Pile", 9, 14),
            ("Holly Bush", 12, 13),
            ("Candy Cane Post", 33, 27),
            ("Candy Cane Post", 35, 27),
            ("Snowy Stump", 37, 24),
            ("Snowy Bush", 30, 6),
            ("Bonfire", 10, 19),
            ("Log", 7, 19),
        ],
    );
    walls(p, m, 19, 16, 25, 18);
    // The tree: dark, until the three lights are back.
    for x in 21..=23 {
        let i = scripted(&mut p.maps[m], "Great Tree", if x == 22 { "Dark Tree" } else { "" }, x, 18, Dir::Down, TREE);
        p.maps[m].objects[i].hide_when = "tree lit".into();
    }
    let i = place(&mut p.maps[m], "none", "Shining Tree", 22, 18, &[]);
    p.maps[m].objects[i].sprite = "Great Snowlight Tree Lit".into();
    p.maps[m].objects[i].show_when = "tree lit".into();
    for (x, y, to) in [(6, 13, "Holly's House"), (36, 12, "Bakery"), (8, 27, "Carol's House")] {
        door(&mut p.maps[m], x, y, to, 4, 7, "up");
    }
    door(&mut p.maps[m], 34, 27, "Toy Workshop", 6, 8, "up");
    door(&mut p.maps[m], 0, 17, "Gingerbread Wood", 38, 14, "left");
    for y in [17, 18] {
        door(&mut p.maps[m], 43, y, "Frozen Lake", 1, y - 4, "right");
    }
    for x in [21, 22] {
        door(&mut p.maps[m], x, 0, "Castle Road", x - 9, 34, "up");
    }
    for (x, y, text) in [
        (8, 15, "HOLLY & GRANNY"),
        (34, 14, "PIM'S BAKERY\nCocoa, cookies and candy canes"),
        (32, 28, "TOY WORKSHOP"),
        (10, 28, "Carol lives here. You can hear her sing."),
        (5, 16, "West: Gingerbread Wood"),
        (40, 16, "East: Frozen Lake"),
        (24, 6, "North: Ice Castle\nClosed all winter!"),
    ] {
        sign(&mut p.maps[m], x, y, text);
    }
    p.maps[m].spots.push(Spot { name: "Sleigh".into(), x: 33, y: 17 });
    p.maps[m].spots.push(Spot { name: "Tree".into(), x: 22, y: 15 });
    p.settings.title_place = "Pinebell: Tree".into();
    p.settings.title_music = "Snowlight Eve".into();

    let w = npc(p, m, "Father Winter", "Father Winter", (24, 20), FATHER_WINTER);
    p.maps[m].objects[w].movement = MoveKind::Look;
    let t = npc(p, m, "Tilly", "Scarf Kid", (27, 24), TILLY);
    p.maps[m].objects[t].walk = Walk::Hop;
    let r = npc(p, m, "Juniper", "Reindeer", (29, 16), REINDEER);
    p.maps[m].objects[r].walk = Walk::Bouncy;
    // The guard steps aside: the same guard, one step up, once the way is open.
    let g = npc(p, m, "Guard", "Snow Guard", (3, 17), GUARD);
    p.maps[m].objects[g].hide_when = "wood open".into();
    let g = person(&mut p.maps[m], "talk", "Guard", "Snow Guard", 3, 16, Dir::Down, &[("lines", "Good luck in the wood, Holly!")]);
    p.maps[m].objects[g].show_when = "wood open".into();
    let e = npc(p, m, "Pepper", "Elf Tinker", (9, 21), "me.face(player)\nsay([\"I should be in the workshop. But the fire is SO warm.\", \"Tip: {X} opens your bag. What you use there, you can use again with {V}!\"])\n");
    p.maps[m].objects[e].facing = Dir::Up;
    npc(p, m, "Jingle", "Elf Baker", (37, 16), JINGLE);
    for (x, y) in [(15, 24), (13, 25)] {
        let i = penguin(p, m, x, y);
        p.maps[m].objects[i].move_range = 2;
    }
    present(p, m, 38, 30, "Gold", 15);
    present(p, m, 7, 5, "Candy Cane", 2);
}

fn penguin(p: &mut Project, m: usize, x: i32, y: i32) -> usize {
    let i = npc(p, m, "Penguin", "Penguin", (x, y), "emote(\"heart\")\nsay(\"Honk!\")\n");
    let o = &mut p.maps[m].objects[i];
    (o.walk, o.movement, o.move_range) = (Walk::Waddle, MoveKind::Wander, 4);
    i
}

fn wood(p: &mut Project) {
    let m = outside(p, "Gingerbread Wood", &WOOD, true);
    (p.maps[m].music, p.maps[m].weather) = ("Gingerbread March".into(), Weather::Sparkles);
    build::put_all(
        p,
        m,
        &[
            ("Gingerbread House", 4, 3),
            ("Gumdrop Bush", 12, 13),
            ("Gumdrop Bush", 33, 17),
            ("Gumdrop Bush", 22, 23),
            ("Candy Cane Post", 5, 9),
            ("Candy Cane Post", 9, 9),
            ("Candy Cane Post", 31, 11),
            ("Frosted Mushroom Tree", 12, 7),
            ("Candy Tree", 32, 16),
            ("Gumdrop Bush", 25, 4),
            ("Candy Cane Post", 15, 22),
            ("Candy Cane Post", 24, 18),
        ],
    );
    door(&mut p.maps[m], 7, 9, "Witch's Kitchen", 6, 8, "up");
    for y in [14, 15] {
        door(&mut p.maps[m], 39, y, "Pinebell", 1, 17, "right");
    }
    for (y, r) in WOOD.iter().enumerate() {
        for (x, _) in r.chars().enumerate().filter(|(_, c)| *c == 'B') {
            place(&mut p.maps[m], "bush", "Holly Bush", x as i32, y as i32, &[]);
        }
    }
    npc(p, m, "Crumb", "Gingerbread Friend", (35, 12), CRUMB);
    sign(&mut p.maps[m], 29, 17, "Follow the cookie path to the WITCH'S KITCHEN.\n(Please don't eat the path.)");
    sign(&mut p.maps[m], 10, 11, "KEEP OUT! MY cookies!\n- the Candy Witch");
    for (k, x, y) in [
        ("Naughty Gingerbread", 31, 20),
        ("Naughty Gingerbread", 24, 20),
        ("Naughty Gingerbread", 13, 20),
        ("Naughty Gingerbread", 14, 11),
        ("Living Present", 20, 22),
        ("Ice Slime", 26, 23),
        ("Ice Slime", 17, 24),
        ("Living Present", 18, 10),
        ("Naughty Gingerbread", 5, 12),
        ("Ice Slime", 5, 21),
    ] {
        foe(p, m, k, x, y);
    }
    present(p, m, 29, 5, "Christmas Pudding", 1);
    present(p, m, 5, 24, "Magic Mittens", 1);
    present(p, m, 36, 18, "Gingerbread Cookie", 2);

    let mut rows = HALL;
    rows[1] = "#WNWWWWWWWWNW#";
    let m = inside(
        p,
        "Witch's Kitchen",
        "Home",
        &rows,
        &[("Forge", 5, 0), ("Cookie Table", 2, 2), ("Cookie Table", 10, 2), ("Bookshelf", 8, 1), ("Candy Cane Post", 1, 5), ("Candy Cane Post", 12, 5), ("Woven Doormat", 6, 9)],
        ("Gingerbread Wood", 7, 10),
    );
    p.maps[m].music = "The Candy Witch".into();
    p.maps[m].script = KITCHEN.into();
    boss(p, m, "Candy Witch", 7, 4, "Red Star Light", "witch beaten", WITCH);
}

fn lake(p: &mut Project) {
    let m = outside(p, "Frozen Lake", &LAKE, false);
    (p.maps[m].music, p.maps[m].weather) = ("Skating on the Lake".into(), Weather::Snow);
    build::put_all(
        p,
        m,
        &[
            ("Igloo", 32, 6),
            ("Ice Fishing Hole", 26, 12),
            ("Big Ice Crystals", 13, 9),
            ("Big Ice Crystals", 30, 15),
            ("Icicle Rocks", 10, 17),
            ("Icicle Rocks", 25, 18),
            ("Bonfire", 31, 22),
            ("Log", 34, 22),
            ("Snowy Boulder", 8, 4),
            ("Snowy Boulder", 24, 5),
            ("Snowy Stump", 30, 24),
            ("Snowy Bush", 10, 22),
            ("Snowy Pine Small", 9, 9),
            ("Snowy Pine Small", 18, 22),
            ("Snowy Pine Small", 34, 11),
            ("Snowy Pine Small", 4, 8),
            ("Snowy Pine Small", 22, 10),
            ("Holly Bush", 16, 13),
        ],
    );
    for y in [13, 14] {
        door(&mut p.maps[m], 0, y, "Pinebell", 42, y + 4, "left");
    }
    door(&mut p.maps[m], 33, 8, "Igloo", 4, 7, "up");
    sign(&mut p.maps[m], 7, 12, "FROZEN LAKE\nThe ice is thick, and SLIPPERY! Penguins have the right of way.");
    // Barnaby, before and after.
    let i = scripted(&mut p.maps[m], "Barnaby", "Half Snowman", 20, 13, Dir::Down, BARNABY);
    p.maps[m].objects[i].hide_when = "snowman whole".into();
    let i = person(&mut p.maps[m], "talk", "Barnaby", "Happy Snowman", 20, 13, Dir::Down, &[("lines", "What a wonderful nose!\nMerry Christmas, Holly!")]);
    let o = &mut p.maps[m].objects[i];
    (o.show_when, o.anim, o.pace) = ("snowman whole".into(), Loop::Sway, Pace::Slow);
    npc(p, m, "Finn", "Ice Fisher", (28, 13), FINN);
    for (x, y) in [(13, 13), (15, 17), (25, 10), (28, 16)] {
        penguin(p, m, x, y);
    }
    for (k, x, y) in [("Snow Wolf", 17, 4), ("Snow Wolf", 23, 3), ("Grumpy Snowman", 10, 6), ("Grumpy Snowman", 31, 4), ("Ice Slime", 12, 23), ("Ice Slime", 22, 24), ("Frost Bat", 27, 21), ("Ice Slime", 6, 17)] {
        foe(p, m, k, x, y);
    }
    let i = place(&mut p.maps[m], "item", "Coal Lump", 33, 24, &[("item", "Coal Lump"), ("amount", "1")]);
    (p.maps[m].objects[i].sprite, p.maps[m].objects[i].anim) = ("Coal Lump".into(), Loop::Twinkle);
    present(p, m, 20, 2, "Top Hat", 1);
    present(p, m, 33, 2, "Gold", 20);
    present(p, m, 9, 24, "Hot Cocoa", 1);
}

fn road(p: &mut Project) {
    let m = outside(p, "Castle Road", &ROAD, false);
    (p.maps[m].music, p.maps[m].weather, p.maps[m].light) = ("The Castle Road".into(), Weather::Blizzard, Light::Evening);
    build::put_all(
        p,
        m,
        &[
            ("Ice Castle", 8, 1),
            ("Snowy Street Lamp", 9, 11),
            ("Snowy Street Lamp", 15, 11),
            ("Big Ice Crystals", 5, 13),
            ("Big Ice Crystals", 19, 13),
            ("Icicle Rocks", 15, 24),
            ("Snowy Boulder", 5, 22),
            ("Icicle Rocks", 8, 29),
            ("Snowy Boulder", 20, 24),
            ("Snowy Stump", 9, 19),
            ("Big Ice Crystals", 15, 31),
        ],
    );
    for x in [12, 13] {
        door(&mut p.maps[m], x, 35, "Pinebell", x + 9, 1, "down");
        door(&mut p.maps[m], x, 11, "Ice Castle", x + 2, 25, "up");
        // The gate melts for two Star Lights.
        let i = scripted(&mut p.maps[m], "Ice Gate", "Ice Wall", x, 12, Dir::Down, ICE_GATE);
        p.maps[m].objects[i].hide_when = "castle open".into();
    }
    sign(&mut p.maps[m], 10, 33, "CASTLE ROAD\nMind the wolves. Mind the wind. Mind everything.");
    sign(&mut p.maps[m], 15, 15, "ICE CASTLE\nVisitors: never.\nBy order of the General");
    for (k, x, y) in [("Snow Wolf", 15, 29), ("Grumpy Snowman", 15, 26), ("Frost Bat", 18, 22), ("Snow Wolf", 11, 20), ("Grumpy Snowman", 7, 16), ("Frost Bat", 17, 14), ("Snow Yeti", 6, 25)] {
        foe(p, m, k, x, y);
    }
    present(p, m, 4, 25, "Warm Coat", 1);
}

fn castle(p: &mut Project) {
    let m = p.maps.len();
    let mut map = Map::new("Ice Castle", 30, 27, -1);
    (map.camera, map.music, map.light) = (CameraMode::Screen, "Frozen Halls".into(), Light::Evening);
    p.maps.push(map);
    build::room(
        p,
        m,
        "Frost",
        &CASTLE,
        &[("Red Carpet Middle", 14, 19), ("Red Carpet Middle", 14, 20), ("Red Carpet Middle", 14, 21), ("Red Carpet Middle", 14, 22), ("Red Carpet Middle", 14, 23), ("Red Carpet Middle", 14, 24), ("Red Carpet End", 14, 25), ("Frozen Throne", 14, 0), ("Wide Rug", 13, 4)],
    );
    let map = &mut p.maps[m];
    for x in [14, 15] {
        door(map, x, 26, "Castle Road", x - 2, 13, "down");
    }
    sign(map, 13, 21, "Carved in the ice:\n\"Beat every guard in a room, and its doors will open.\"");
    // West: the guards, then the key.
    shutter(map, 9, 22);
    shutter(map, 4, 18);
    chest(map, 4, 12, "Key", 1);
    chest(map, 4, 3, "Christmas Pudding", 1);
    // East: a lever behind a gap. A sword is too short; a snowball is not.
    let lever = place(map, "switch", "Lever", 27, 22, &[("event", "lever thrown"), ("message", "Click! Something opened.")]);
    map.objects[lever].sprite = "Lever".into();
    holes(map, &[(25, 19), (25, 20), (25, 21), (25, 22), (25, 23), (25, 24), (25, 25), (26, 19), (26, 20), (26, 21), (26, 22), (26, 23), (26, 24), (26, 25)]);
    event_shutter(map, 23, 18, "lever thrown");
    sign(map, 22, 20, "\"The sword is too short.\nThe snow flies far.\"");
    shutter(map, 25, 9);
    chest(map, 27, 11, "Icicle Blade", 1);
    chest(map, 25, 3, "Gold", 40);
    chest(map, 27, 6, "Hot Cocoa", 2);
    // The hall of the General.
    place(map, "locked", "Hall Door", 15, 9, &[("key", "Key"), ("use_up", "true"), ("locked", "The door to the great hall. It needs a key.")]);
    shutter(map, 15, 8);
    let i = scripted(map, "Hall", "", 15, 7, Dir::Down, GENERAL_HALL);
    map.objects[i].solid = false;
    for (x, y) in [(11, 10), (18, 10), (11, 16), (18, 16), (21, 19), (21, 25), (24, 19), (1, 19), (8, 25), (1, 1), (8, 1), (21, 1), (28, 1), (11, 1), (18, 1), (11, 7), (18, 7)] {
        place(map, "pot", "Pot", x, y, &[]);
    }
    for (k, x, y) in [
        ("Ice Slime", 3, 21),
        ("Ice Slime", 6, 23),
        ("Icicle Imp", 5, 20),
        ("Frozen Ghost", 3, 15),
        ("Frozen Ghost", 5, 11),
        ("Windup Nutcracker", 13, 12),
        ("Windup Nutcracker", 17, 13),
        ("Windup Nutcracker", 24, 13),
        ("Icicle Imp", 22, 12),
        ("Frost Bat", 27, 15),
        ("Frost Bat", 24, 5),
    ] {
        foe(p, m, k, x, y);
    }
    boss(p, m, "Nutcracker General", 14, 4, "Blue Star Light", "general beaten", GENERAL);
}

fn story(p: &mut Project) {
    let say = |who: &str, text: &str| Step { kind: StepKind::Say, who: who.into(), text: text.into(), ..Default::default() };
    let who = |kind: StepKind, who: &str| Step { kind, who: who.into(), ..Default::default() };
    let code = |text: &str| Step { kind: StepKind::Code, text: text.into(), ..Default::default() };
    p.scenes.push(Scene {
        name: "The storm".into(),
        map: "Pinebell".into(),
        hide_player: true,
        bars: true,
        cam_x: 22.5,
        cam_y: 15.5,
        after: SceneAfter::Return,
        steps: vec![
            who(StepKind::Hide, "Great Tree"),
            who(StepKind::Show, "Shining Tree"),
            Step { kind: StepKind::Title, text: "SNOWLIGHT EVE".into(), secs: 2.5, ..Default::default() },
            say("", "Pinebell is a small village where it always snows.\nEvery Christmas Eve, three Star Lights shine on the Great Snowlight Tree."),
            say("", "Their light shows Christmas the way through the snow."),
            code("music(\"The Storm\")\nsky(\"blizzard\")\nsky(\"night\")\nsound(\"warp\")\n"),
            Step { kind: StepKind::Shake, secs: 1.2, ..Default::default() },
            say("", "But this year, a storm came in the middle of the night..."),
            who(StepKind::Hide, "Shining Tree"),
            who(StepKind::Show, "Great Tree"),
            Step { kind: StepKind::Sound, name: "defeat".into(), wait: false, ..Default::default() },
            Step { kind: StepKind::Wait, secs: 1.0, ..Default::default() },
            say("", "...and the Star Lights were gone."),
            Step { kind: StepKind::FadeOut, secs: 0.8, ..Default::default() },
        ],
        ..Default::default()
    });
    p.settings.intro_scene = "The storm".into();
    p.game_script = "// Snowlight Eve: what happens right at the start of the game.\nsay(\"Christmas Eve. It smells of cookies.\", \"\")\n".into();
}

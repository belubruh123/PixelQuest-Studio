//! "Ember of Saltmere": an original top-down action adventure, built with the same
//! pieces the editor gives you (tiles, heights, objects, events, scenes). Nothing in
//! here is special engine code: open it in the editor and change anything.
//!
//! The story: the Fog Wraith stole the Sun Ember from the Beacon of Saltmere. Wren
//! finds a sword on the beach, a feather in the Mossy Crypt, leaps the Misty Pass
//! chasm, beats the Wraith at the top of the Beacon Tower and lights the Beacon again.

use crate::art;
use crate::art_adv;
use crate::build::{self, HUT};
use crate::items::{self, Item, Kind};
use crate::height::{MARK_HOLE, MARK_LEDGE, MARK_STAIRS};
use crate::pack;
use crate::project::*;
use crate::sample::{base_project, paint, place};
use crate::screens;
use crate::story::*;

// ---------------------------------------------------------------------------
// The overworld: Saltmere (6 x 5 screens), written by tools/gen_world.py.
// Every character is one tile; the second picture is the heights.
// ---------------------------------------------------------------------------

#[rustfmt::skip]
const WORLD: [&str; 45] = [
        "~~~~~~~~~~~~.......*.,*............,......*.....~~~~~~~~~~~~",
        "~~~~~~~~~~~~PP.kk.,.*..............,.*..*...,.PP~~~~~~~~~~~~",
        "~~~~~~~~~~~~......................*.....RR.*..,,~~~~~~~~~~~~",
        "~~~~~~~~~~~~PP,.K......,................RR....PP~~~~~~~~~~~~",
        "~~~~~~~~~~~~..,...................,....,....,...~~~~~~~~~~~~",
        "~~~~~~~~~~~~PP....RR........====.,..x....,..*.PP~~~~~~~~~~~~",
        "~~~~~~~~~~~~,.....RR....*...====,.,..........,..~~~~~~~~~~~~",
        "~~~~~~~~~~~~PP...,..........====....*.,.,.,...PP~~~~~~~~~~~~",
        "~~~~~~~~~~~~....................................~~~~~~~~~~~~",
        "DDDDDDDDDDDDmmmmmmmm.P.....,====...*.*P,RR....*.*........,,,",
        "DDDDDDDDDDDDmmmmmmmm..*.,.,.====....P*..RR*.RR..P..P..P..P..",
        "DDDDmmDDmXmmmmDDmmDD.x....,.====..*,....KK..RR.*...+*+..,...",
        "DDDDmmDDmmm+mmDDmmDD..,..*...,*.......,.....**.....*+*...RR.",
        "DDmmm+m%mm+mm%mmmmDD.,.,========..,....,.....,.,,,.......RR.",
        "DD+mmmmmmmmmDDmmmmDD.,..========.*.............,.........*..",
        "DDmX+mym==mmDD+mDDDD,kK.==,..,,...RR,.......,,......=.......",
        "DD%mmmmm==mmm%mmDDDD....==..,.....RR,..,....,.....*.=..,*...",
        "DD+mX+mm==mm%mmmmmDD....==.........*..*.........======,.,..,",
        "TTTTTTTT==TTTTTTTTTTmmmm==mmmmmmmmmmmmmm......========....*.",
        "TTTT....==..........mmm+==mmmmmmm+mmm+mm..,.,.==*....,.RR.,.",
        "TT..uuuuuuuuuuuug...+ymm==m+mmmmmmrmmmmm..,..*==..,.,,.RR,,,",
        "TTg.uIuUUUUUuIuu.i..+mmm==mmmm+mmmmmmm+m.....*==............",
        "TT..uuuUIvIUuuuug...m+mm==m+mmmm+mmmr+mm..k...==.,.......P..",
        "TTg.uiuuu=uuuiuu....+mm+========m+mmmmm+....,.==.....,......",
        "TT..uuuuu=======================m+mmmmmm....P.==.........P..",
        "TTTTTTTTTTTTTTTTTTTT+m+mm+mmm===mmmm+mTT......==............",
        "TTTTTTTTTTTTTTTTTTTTmmmmmmmmm==mmmmmmmTT......==............",
        "~~DDDDDDDDDDDDDDDDDDhhhhhhhhhBBhhhhhhhhh...RR.==...,.c.c....",
        "~~DDDDDDDDDDDDDDDDDD*......+*==...........,RR.==*.c.c.www...",
        "~~ww%%mmm%%ww%mmmmmm.......*+==...............==,..c..wwww,.",
        "~~wjwL%%mmmwwwjmm%mm*...=....==....=......c...==.......ww...",
        "~~wwwwmmXm%%========================================...c....",
        "~~%wjm%mmmmm========================================,*..,...",
        "~~mm%mmwwwmmmmmmoomm.fffffe..==..o.......c.*......==....TT..",
        "~~mXmmwLwjw%mm%mmmmm...**....==............,Kc...,==....TT..",
        "~~mmm%mwwwmmmXmm%%mm.f...f...==...=.........*.....==........",
        "~~jj________________Y__________________________Y_________Y__",
        "~~j___________Y_______l____________________Y________________",
        "~~__l___l_______________________________________Y____l___YK_",
        "~~__________________________________________________________",
        "~~_________________________dd_______________l__________Y____",
        "~~SSSSSSSSSSSSSSSSSSSSSSSSSddSSSSSSSSSSSSSSSSSSSSSSSSSSSSSSS",
        "~~~~~~~~~~~~~~~~~~~~~~~~~~pddp~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~~~~dd~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
        "~~~~~~~~~~~~~~~~~~~~~~~~~~pddp~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~",
    ];

/// '.' ground, '1'/'2' raised ground, 's'/'t' stairs (level 0/1), 'l' ledge, 'O' hole.
#[rustfmt::skip]
const WORLD_HEIGHTS: [&str; 45] = [
        "............222222222222222222222222222222222222............",
        "............222222222222222222222222222222222222............",
        "............222222222222222222222222222222222222............",
        "............222222222222222222222222222222222222............",
        "............222222222222222222222222222222222222............",
        "............222222222222222222222222222222222222............",
        "............222222222222222222222222222222222222............",
        "............222222222222222222222222222222222222............",
        "....................111111111tt11111111111111111............",
        "....................1111111111111111111111111111111111111111",
        "....................1111111111111111111111111111111111111111",
        "....................1111111111111111111111111111112222221111",
        "....................OOOOOOOOOOOOOOOOOOOO11111111112222221111",
        "....................1111111111111111111111111111112222221111",
        "....................1111111111111111111111111111112222221111",
        "....................11111111111111111111111111111111t1111111",
        "....................1111111111111111111111111111111111111111",
        "....................1111111111111111111111111111111111111111",
        "........................ss..............11111111111111111111",
        "........................................11111111111111111111",
        "........................................l1111111111111111111",
        "........................................l1111111111111111111",
        "........................................l1111111111111111111",
        "........................................11111111111111111111",
        "........................................11111111111111111111",
        "...............................................s............",
        "............................................................",
        "............................................................",
        "............................................................",
        "............................................................",
        "............................................................",
        "............................................................",
        "............................................................",
        "............................................................",
        "............................................................",
        "............................................................",
        "............................................................",
        "............................................................",
        "............................................................",
        "............................................................",
        "............................................................",
        "............................................................",
        "............................................................",
        "............................................................",
        "............................................................",
    ];

const WORLD_LEGEND: &[(char, &[&str])] = &[
    ('.', &["Grass"]),
    (',', &["Grass Tufts"]),
    ('c', &["Clover"]),
    ('m', &["Meadow"]),
    ('+', &["Meadow Flowers"]),
    ('*', &["Red Flowers"]),
    ('"', &["Tall Grass"]),
    ('=', &["Dirt"]),
    ('%', &["Mud"]),
    ('_', &["Beach Sand"]),
    ('S', &["Wet Sand"]),
    ('l', &["Shells"]),
    ('~', &["Sea"]),
    ('w', &["Shallows"]),
    ('j', &["Reeds"]),
    ('L', &["Lily Pad"]),
    ('!', &["Pebbles"]),
    ('T', &["Forest Floor"]),
    ('D', &["Forest Floor"]),
    ('P', &["Grass", "Pine Bottom"]),
    ('Y', &["Beach Sand", "Palm Bottom"]),
    ('R', &["Grass"]),
    ('k', &["Grass", "Mossy Rock"]),
    ('K', &["Grass", "Gray Rock"]),
    ('x', &["Grass", "Stump"]),
    ('y', &["Meadow", "Stump"]),
    ('r', &["Meadow", "Mossy Rock"]),
    ('X', &["Meadow", "Dead Tree"]),
    ('h', &["Hedge"]),
    ('f', &["Grass", "Picket Fence"]),
    ('u', &["Ruin Floor"]),
    ('I', &["Ruin Floor", "Ruin Pillar"]),
    ('i', &["Ruin Floor", "Broken Pillar"]),
    ('U', &["Ruin Wall"]),
    ('g', &["Grass", "Grave"]),
    ('e', &["Grass", "Well"]),
    ('v', &["Ruin Floor", "Dungeon Stairs"]),
    ('d', &["Dock"]),
    ('p', &["Dock Post"]),
    ('b', &["Rope Bridge"]),
    ('q', &["Thatch Left"]),
    ('Q', &["Thatch"]),
    ('E', &["Thatch Right"]),
    ('a', &["Grass", "Thatch Eave Left"]),
    ('A', &["Grass", "Thatch Eave"]),
    ('z', &["Grass", "Thatch Eave Right"]),
    ('H', &["Hut Wall"]),
    ('N', &["Hut Window"]),
    ('n', &["Hut Door"]),
    ('#', &["Tower Wall Top"]),
    ('|', &["Tower Wall"]),
    ('W', &["Tower Window"]),
    ('^', &["Tower Door N"]),
    ('B', &["Grass"]),
    ('o', &["Grass"]),
];


// The rooms. '#' is the thick wall from above and the capital letters are its front: W plain, D with a
// detail, N window, T light. n s e w are ways through a wall, '.' is floor, ',' worn floor, '*' the sky.
// The other letters are things that stand on the floor (see `dress_rooms`).
const CRYPT: [&str; 18] = [
    "WDTWWNWTWWWWTWDWWTWWNWWWTWWDWW",
    "#.......,##.......,##,,......#",
    "#..B..B..##.S....S.##,.......#",
    "#........##........##........#",
    "#........##........ew...,....#",
    "#,.B..B..##........##.......,#",
    "#........##.S....S.##........#",
    "#........##,.......##.......,#",
    "####s####################s####",
    "WDWWnWWNWWWDTWWWWTWDWWNWWnWWDW",
    "#........##........##........#",
    "#.P....P.##.S....S.##..K..K..#",
    "#..,.....##........##......,.#",
    "#........ew........ew........#",
    "#........##.,......##........#",
    "#.P....P.##.S....S.##..K..K..#",
    "#......,.##........##.,......#",
    "##############ss##############",
];

const TOWER: [&str; 18] = [
    "**********WDNWWTWNWWWDNWWWWNDW",
    "**********#........##........#",
    "**********#.c....c.##........#",
    "**********#........##c......c#",
    "**********#...,....ew........#",
    "**********#...,,...##........#",
    "**********#.c....c.##c......c#",
    "**********#........##........#",
    "**********#####s##############",
    "WDWWTWWWDWWWTDWnWWTWWDNWWTWNWW",
    "#........##c......c##........#",
    "#........##........##........#",
    "#........##........##..M..M..#",
    "#........ew........ew,.......#",
    "#........##........##........#",
    "#........##........##..b..b..#",
    "#........##c......c##........#",
    "##############ss##############",
];

const GROTTO: [&str; 9] = [
    "##########",
    "#WWWNWWDW#",
    "#......,.#",
    "#........#",
    "#...,....#",
    "#........#",
    "#......,.#",
    "#........#",
    "##########",
];


// ---------------------------------------------------------------------------
// Map helpers
// ---------------------------------------------------------------------------

fn set_tile(proj: &Project, map: &mut Map, x: i32, y: i32, name: &str) {
    if !map.inside(x, y) {
        return;
    }
    if let Some(t) = proj.tile_index(name) {
        let i = y as usize * map.w + x as usize;
        map.layer_mut(proj.tiles[t].auto_layer())[i] = t as i32;
    }
}

fn ch(rows: &[&str], x: i32, y: i32) -> char {
    if x < 0 || y < 0 || y as usize >= rows.len() {
        return '\0';
    }
    rows[y as usize].as_bytes().get(x as usize).map(|b| *b as char).unwrap_or('\0')
}

/// Big things drawn on 2x2 tiles (oaks, boulders): fill every 2x2 block of `c`,
/// and put `single` where only one cell is left.
fn big_things(proj: &Project, map: &mut Map, rows: &[&str], c: char, names: [&str; 4], single: &str) {
    let (w, h) = (rows[0].len() as i32, rows.len() as i32);
    let mut used = vec![false; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            if ch(rows, x, y) != c || used[(y * w + x) as usize] {
                continue;
            }
            let fits = [(0, 0), (1, 0), (0, 1), (1, 1)].iter().all(|(dx, dy)| ch(rows, x + dx, y + dy) == c && !used[((y + dy) * w + x + dx).clamp(0, w * h - 1) as usize]);
            if fits {
                for (k, (dx, dy)) in [(0, 0), (1, 0), (0, 1), (1, 1)].iter().enumerate() {
                    used[((y + dy) * w + x + dx) as usize] = true;
                    set_tile(proj, map, x + dx, y + dy, names[k]);
                }
            } else {
                used[(y * w + x) as usize] = true;
                set_tile(proj, map, x, y, single);
            }
        }
    }
}

/// Tall things (pines, palms): the top goes on the cell above.
fn tall_tops(proj: &Project, map: &mut Map, rows: &[&str], c: char, top: &str) {
    for y in 0..rows.len() as i32 {
        for x in 0..rows[0].len() as i32 {
            if ch(rows, x, y) == c {
                set_tile(proj, map, x, y - 1, top);
            }
        }
    }
}

/// Soft edges where one ground meets another ("Path N", "Shore Inner SE"...).
/// Things like pots, rocks and stumps stand on whatever ground is around them
/// (meadow, sand...), not on a square of grass of their own.
fn match_ground(proj: &Project, map: &mut Map, rows: &[&str], on: &str) {
    let grid: Vec<Vec<char>> = rows.iter().map(|r| r.chars().collect()).collect();
    let natural = |t: i32| t >= 0 && proj.tiles.get(t as usize).is_some_and(|t| t.blend > 0);
    let before = map.ground.clone();
    for (y, row) in grid.iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {
            let (x, y) = (x as i32, y as i32);
            if !on.contains(c) || !map.inside(x, y) || !natural(before[map.idx(x, y)]) {
                continue;
            }
            let mut counts: Vec<(i32, usize)> = vec![];
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if !map.inside(nx, ny) || on.contains(grid[ny as usize].get(nx as usize).copied().unwrap_or(' ')) {
                    continue;
                }
                let t = before[map.idx(nx, ny)];
                if !natural(t) {
                    continue;
                }
                match counts.iter_mut().find(|e| e.0 == t) {
                    Some(e) => e.1 += 1,
                    None => counts.push((t, 1)),
                }
            }
            if let Some(&(t, _)) = counts.iter().max_by_key(|e| e.1) {
                let i = map.idx(x, y);
                map.ground[i] = t;
            }
        }
    }
}

fn heights(map: &mut Map, rows: &[&str]) {
    for (y, row) in rows.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            let (x, y) = (x as i32, y as i32);
            let (level, mark) = match c {
                '1' => (1, 0),
                '2' => (2, 0),
                's' => (0, MARK_STAIRS),
                't' => (1, MARK_STAIRS),
                'l' => (1, MARK_LEDGE),
                'o' => (0, MARK_HOLE),
                'O' => (1, MARK_HOLE),
                _ => (0, 0),
            };
            if level > 0 {
                map.set_level(x, y, level);
            }
            if mark > 0 {
                map.set_mark(x, y, mark);
            }
        }
    }
}

pub fn holes(map: &mut Map, cells: &[(i32, i32)]) {
    for &(x, y) in cells {
        map.set_mark(x, y, MARK_HOLE);
    }
}

pub fn door(map: &mut Map, x: i32, y: i32, to: &str, tx: i32, ty: i32, face: &str) -> usize {
    let (tx, ty) = (tx.to_string(), ty.to_string());
    place(map, "door", "Door", x, y, &[("map", to), ("x", &tx), ("y", &ty), ("face", face)])
}

pub fn sign(map: &mut Map, x: i32, y: i32, text: &str) -> usize {
    place(map, "sign", "Sign", x, y, &[("text", text)])
}

/// A monster. `kind` is the sprite; the numbers are health, damage, speed and sight.
fn monster(map: &mut Map, kind: &str, x: i32, y: i32, ai: &str, hp: i32, dmg: i32, speed: f32, sight: f32) -> usize {
    let (hp, dmg, speed, sight) = (hp.to_string(), dmg.to_string(), speed.to_string(), sight.to_string());
    let i = place(map, "enemy", kind, x, y, &[("moves", ai), ("health", &hp), ("damage", &dmg), ("speed", &speed), ("sees", &sight)]);
    map.objects[i].sprite = kind.into();
    i
}

fn slime(map: &mut Map, x: i32, y: i32) -> usize {
    monster(map, "Slime", x, y, "Wander and chase", 2, 1, 1.8, 4.0)
}
fn red_slime(map: &mut Map, x: i32, y: i32) -> usize {
    monster(map, "Red Slime", x, y, "Wander and chase", 3, 1, 2.6, 5.0)
}
fn crab(map: &mut Map, x: i32, y: i32) -> usize {
    monster(map, "Crab", x, y, "Wander and chase", 2, 1, 2.2, 3.5)
}
fn bat(map: &mut Map, x: i32, y: i32) -> usize {
    monster(map, "Bat", x, y, "Fly (bat)", 1, 1, 3.0, 5.0)
}
fn wisp(map: &mut Map, x: i32, y: i32) -> usize {
    let i = monster(map, "Wisp", x, y, "Fly (bat)", 2, 1, 2.2, 6.0);
    map.objects[i].params.insert("effect".into(), "slow 2".into()); // its cold touch
    i
}
fn spitter(map: &mut Map, x: i32, y: i32) -> usize {
    monster(map, "Seedspitter", x, y, "Shoot rocks", 2, 1, 1.0, 6.0)
}
fn bones(map: &mut Map, x: i32, y: i32) -> usize {
    monster(map, "Bonewalker", x, y, "Wander and chase", 4, 2, 2.0, 5.0)
}

fn pots(map: &mut Map, rows: &[&str]) {
    for (y, row) in rows.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            match c {
                'o' => {
                    place(map, "pot", "Pot", x as i32, y as i32, &[]);
                }
                'B' => {
                    place(map, "bush", "Bush", x as i32, y as i32, &[]);
                }
                _ => {}
            }
        }
    }
}

pub fn person(map: &mut Map, behavior: &str, name: &str, sprite: &str, x: i32, y: i32, face: Dir, params: &[(&str, &str)]) -> usize {
    let i = place(map, behavior, name, x, y, params);
    map.objects[i].sprite = sprite.into();
    map.objects[i].facing = face;
    i
}

pub fn scripted(map: &mut Map, name: &str, sprite: &str, x: i32, y: i32, face: Dir, script: &str) -> usize {
    let i = person(map, "custom", name, sprite, x, y, face, &[]);
    map.objects[i].script = script.into();
    i
}

pub fn chest(map: &mut Map, x: i32, y: i32, item: &str, amount: i32) -> usize {
    let a = amount.to_string();
    place(map, "chest", "Chest", x, y, &[("item", item), ("amount", &a)])
}

/// A chest that also explains what you found.
fn treasure(map: &mut Map, x: i32, y: i32, item: &str, text: &str) -> usize {
    let lines: String = text.lines().map(|l| format!("  say({}, \"\")\n", crate::js::text(l))).collect();
    let script = format!(
        r#"// A treasure chest with a big find inside.
start() {{
  if (marked()) frame(2)
}}

interact() {{
  if (marked()) {{
    say("It's empty.", "")
    return
  }}
  sound("chest")
  frame(2)
  mark()                     // remember that it is open
  player.give({})
{lines}}}
"#,
        crate::js::text(item)
    );
    let i = place(map, "custom", "Treasure", x, y, &[]);
    map.objects[i].sprite = "Chest".into();
    map.objects[i].solid = true;
    map.objects[i].script = script;
    i
}

pub fn shutter(map: &mut Map, x: i32, y: i32) -> usize {
    place(map, "shutter", "Shutter", x, y, &[])
}

pub fn event_shutter(map: &mut Map, x: i32, y: i32, event: &str) -> usize {
    place(map, "shutter", "Shutter", x, y, &[("opens", crate::behaviors::SHUTTER_OPENS[1]), ("event", event)])
}

// ---------------------------------------------------------------------------
// Maps
// ---------------------------------------------------------------------------

fn saltmere(p: &Project) -> Map {
    let mut m = Map::new("Saltmere", 60, 45, 0);
    m.camera = CameraMode::Screen;
    m.music = "Forest".into();
    m.hole_to = "Hidden Grotto".into();
    paint(p, &mut m, &WORLD, WORLD_LEGEND);
    match_ground(p, &mut m, &WORLD, "oBkKxyrfgeRPXY");
    big_things(p, &mut m, &WORLD, 'T', ["Oak TL", "Oak TR", "Oak BL", "Oak BR"], "Tree");
    big_things(p, &mut m, &WORLD, 'D', ["Dark Oak TL", "Dark Oak TR", "Dark Oak BL", "Dark Oak BR"], "Tree");
    big_things(p, &mut m, &WORLD, 'R', ["Boulder TL", "Boulder TR", "Boulder BL", "Boulder BR"], "Gray Rock");
    tall_tops(p, &mut m, &WORLD, 'P', "Pine Top");
    tall_tops(p, &mut m, &WORLD, 'Y', "Palm Top");
    heights(&mut m, &WORLD_HEIGHTS);
    m.cliff_style = 0;
    pots(&mut m, &WORLD);
    // A bush grows on the stairs up to the Misty Hills: the sword opens the way.
    place(&mut m, "bush", "Bush", 47, 25, &[("drops", "")]);
    for (x, y) in [(33, 21), (36, 19), (22, 21), (43, 29)] {
        place(&mut m, "bush", "Bush", x, y, &[]);
    }

    // ---- Doors ----
    door(&mut m, 24, 30, "Wren's Hut", 4, 7, "up");
    door(&mut m, 35, 30, "Elder's Hut", 4, 7, "up");
    door(&mut m, 36, 38, "Smithy", 4, 7, "up");
    door(&mut m, 9, 23, "Mossy Crypt", 14, 15, "up");
    door(&mut m, 29, 7, "Beacon Tower", 14, 15, "up");

    // ---- Signs ----
    sign(&mut m, 31, 28, "NORTH: the Fields.\nThe bushes have grown wild since the fog came.\nOnly a blade could cut through them.");
    sign(&mut m, 14, 23, "THE WHISPERING RUINS\nThe old crypt sleeps below. Keep out!");
    sign(&mut m, 26, 19, "MISTY PASS - up the stairs.\nBeware the chasm!\nMany fell in... and came back by another way.");
    sign(&mut m, 49, 30, "WEST: Driftwood village\nSOUTH: Gull Beach");
    sign(&mut m, 45, 28, "MISTY HILLS\n(The stairs are overgrown.)");
    sign(&mut m, 27, 9, "BEACON CAPE\nThe tower of the Beacon stands at the top.");
    sign(&mut m, 23, 36, "DRIFTWOOD BEACH");

    // ---- People ----
    person(
        &mut m,
        "talk",
        "Lio",
        "Lio",
        36,
        32,
        Dir::Down,
        &[
            ("lines", "Did you know? If you fall into the chasm up in the Misty Pass...\n...you land in a cave under the hill!\nMy brother found treasure down there. True story!"),
            ("after", "The chasm is north of the fields, up the stairs."),
        ],
    );
    let lio = m.objects.len() - 1;
    m.objects[lio].movement = MoveKind::Wander;
    m.objects[lio].move_range = 2;
    let nell = scripted(&mut m, "Nell", "Nell", 28, 30, Dir::Down, NELL);
    m.objects[nell].movement = MoveKind::Look;
    person(
        &mut m,
        "talk",
        "Fisher Tam",
        "Fisher Tam",
        27,
        43,
        Dir::Down,
        &[
            ("lines", "The fog's been thick since the Beacon went dark.\nEven the fish are hiding.\nThey say the Wraith hates two things: light... and sharp swords."),
            ("after", "Strike when the Wraith stops to throw its fog bolts. That's when it's open."),
        ],
    );
    let pip_home = scripted(&mut m, "Pip", "Pip", 25, 32, Dir::Down, "// Pip, home again.\ninteract() {\n  me.face(player)\n  me.emote(\"heart\")\n  me.say(\"Meow!\")\n}\n");
    m.objects[pip_home].show_when = "pip_home".into();
    m.objects[pip_home].movement = MoveKind::Wander;
    m.objects[pip_home].move_range = 2;
    let pip_lost = scripted(&mut m, "Pip", "Pip", 5, 33, Dir::Down, PIP_LOST);
    m.objects[pip_lost].hide_when = "pip_home".into();
    person(&mut m, "chat", "Hermit Ysa", "Hermit Ysa", 10, 13, Dir::Down, &[("dialog", "Hermit Ysa")]);

    // ---- Treasure ----
    treasure(&mut m, 56, 38, "Sword", "You found Bo's SWORD!\nPress {Z} to swing it.\nCut bushes, smash pots and beat monsters!");
    treasure(&mut m, 53, 12, "Iron Helmet", "An IRON HELMET with a red plume!\nIt stops some of the hits.");
    chest(&mut m, 16, 10, "Gold", 20);

    // ---- Monsters ----
    slime(&mut m, 27, 21);
    slime(&mut m, 35, 24);
    red_slime(&mut m, 22, 24);
    slime(&mut m, 7, 31);
    slime(&mut m, 14, 34);
    red_slime(&mut m, 10, 30);
    slime(&mut m, 55, 32);
    slime(&mut m, 44, 30);
    crab(&mut m, 45, 39);
    crab(&mut m, 52, 40);
    crab(&mut m, 55, 37);
    bones(&mut m, 5, 19);
    bones(&mut m, 18, 22);
    bat(&mut m, 9, 13);
    bat(&mut m, 14, 16);
    spitter(&mut m, 5, 16);
    wisp(&mut m, 12, 12);
    red_slime(&mut m, 28, 15);
    spitter(&mut m, 37, 13);
    bones(&mut m, 22, 16);
    bat(&mut m, 25, 10);
    spitter(&mut m, 49, 20);
    red_slime(&mut m, 54, 22);
    slime(&mut m, 44, 13);
    bat(&mut m, 57, 15);
    wisp(&mut m, 20, 3);
    bones(&mut m, 38, 4);
    wisp(&mut m, 35, 2);

    // ---- For the scenes: the Beacon's flame and the Wraith (hidden in play) ----
    let flame = place(&mut m, "none", "Beacon Flame", 29, 2, &[]);
    m.objects[flame].sprite = "Big Flame".into();
    m.objects[flame].solid = false;
    m.objects[flame].hidden = true;
    m.objects[flame].show_when = "beacon_lit".into();
    let wr = place(&mut m, "none", "Wraith", 29, 7, &[]);
    m.objects[wr].sprite = "Fog Wraith".into();
    m.objects[wr].solid = false;
    m.objects[wr].hidden = true;

    m.spots.push(Spot { name: "Beacon".into(), x: 29, y: 4 });
    m.spots.push(Spot { name: "Village".into(), x: 29, y: 31 });
    m.spots.push(Spot { name: "Chasm".into(), x: 29, y: 12 });
    m
}

fn hut(name: &str, back_x: i32, back_y: i32) -> Map {
    let mut m = Map::new(name, 10, 9, 0);
    m.music = "Home".into();
    door(&mut m, 4, 8, "Saltmere", back_x, back_y, "down");
    m
}

fn crypt() -> Map {
    let mut m = Map::new("Mossy Crypt", 30, 18, 0);
    m.camera = CameraMode::Screen;
    m.music = "Forest".into();
    // The feather room: a pit cuts off the door to the boss.
    holes(&mut m, &[(22, 1), (22, 2), (22, 3), (22, 4), (22, 5), (22, 6), (22, 7)]);
    for (x, y) in [(1, 1), (8, 1), (1, 7), (8, 7), (21, 10), (28, 10), (21, 16), (28, 16)] {
        place(&mut m, "pot", "Pot", x, y, &[]);
    }
    // Entrance (middle bottom).
    door(&mut m, 14, 17, "Saltmere", 9, 24, "down");
    door(&mut m, 15, 17, "Saltmere", 9, 24, "down");
    sign(&mut m, 13, 12, "Carved in the stone:\n\"Beat every monster in a room and its doors will open.\"");
    // West hall: slimes; the doors shut until they are beaten.
    shutter(&mut m, 9, 13);
    shutter(&mut m, 4, 9);
    slime(&mut m, 3, 12);
    slime(&mut m, 6, 14);
    red_slime(&mut m, 4, 16);
    // Key room.
    chest(&mut m, 4, 4, "Key", 1);
    treasure(&mut m, 1, 10, "Leather Tunic", "A LEATHER TUNIC!\nLighter than it looks, and it stops some hits.");
    bat(&mut m, 2, 3);
    bat(&mut m, 7, 5);
    // East hall: bonewalkers.
    shutter(&mut m, 20, 13);
    shutter(&mut m, 25, 9);
    bones(&mut m, 23, 12);
    bones(&mut m, 26, 14);
    red_slime(&mut m, 24, 15);
    // Feather room.
    treasure(&mut m, 25, 3, "Feather", "You found the GULL FEATHER!\nPress C (or L) to jump.\nJump over holes and gaps!");
    bat(&mut m, 27, 2);
    bat(&mut m, 26, 6);
    place(&mut m, "locked", "Locked Door", 20, 4, &[("key", "Key"), ("use_up", "true"), ("locked", "A locked door. There must be a key somewhere in the crypt.")]);
    // Boss room: the door shuts behind you until the Bog Toad is beaten.
    shutter(&mut m, 19, 4);
    let toad = monster(&mut m, "Bog Toad", 14, 4, "Charge (boss)", 10, 2, 4.5, 8.0);
    m.objects[toad].params.insert("once".into(), "true".into());
    m.objects[toad].params.insert("drops".into(), "Heart Container".into());
    m.objects[toad].params.insert("bar".into(), "Boss".into());
    m.objects[toad].fires = "toad_beaten".into();
    // Way out, once it is beaten.
    event_shutter(&mut m, 14, 1, "toad_beaten");
    door(&mut m, 14, 1, "Saltmere", 9, 24, "down");
    m
}

fn tower() -> Map {
    let mut m = Map::new("Beacon Tower", 30, 18, 0);
    m.camera = CameraMode::Screen;
    m.music = "Forest".into();
    // West room: the Big Key waits on an island in a pit.
    holes(&mut m, &[(3, 12), (4, 12), (5, 12), (6, 12), (3, 13), (6, 13), (3, 14), (4, 14), (5, 14), (6, 14)]);
    chest(&mut m, 4, 13, "Big Key", 1);
    wisp(&mut m, 2, 10);
    wisp(&mut m, 7, 16);
    bat(&mut m, 2, 16);
    // Entrance.
    door(&mut m, 14, 17, "Saltmere", 29, 8, "down");
    door(&mut m, 15, 17, "Saltmere", 29, 8, "down");
    let sun = place(&mut m, "locked", "Boss Door", 15, 9, &[("key", "Big Key"), ("use_up", "true"), ("locked", "A great door, sealed tight. It needs the Big Key.")]);
    m.objects[sun].sprite = "Great Sun Door".into();
    sign(&mut m, 12, 12, "Carved in the stone:\n\"Take the Ember to the lens at the very top.\"");
    // East room.
    shutter(&mut m, 20, 13);
    bones(&mut m, 24, 11);
    bones(&mut m, 25, 14);
    red_slime(&mut m, 27, 12);
    for (x, y) in [(21, 10), (28, 10), (21, 16), (28, 16)] {
        place(&mut m, "pot", "Pot", x, y, &[]);
    }
    treasure(&mut m, 24, 16, "Chest Plate", "A CHEST PLATE, still shining!\nPress Esc to choose what you wear.");
    // Boss room: the Fog Wraith.
    shutter(&mut m, 15, 8);
    let wraith = monster(&mut m, "Fog Wraith", 14, 3, "Shoot rocks", 12, 2, 2.6, 9.0);
    m.objects[wraith].params.insert("once".into(), "true".into());
    m.objects[wraith].params.insert("drops".into(), "Sun Ember".into());
    m.objects[wraith].params.insert("bar".into(), "Boss".into());
    m.objects[wraith].fires = "wraith_beaten".into();
    m.objects[wraith].script = WRAITH.into();
    wisp(&mut m, 13, 6);
    wisp(&mut m, 16, 6);
    event_shutter(&mut m, 19, 4, "wraith_beaten");
    // The Beacon.
    let lens = scripted(&mut m, "Beacon Lens", "", 24, 2, Dir::Down, LENS);
    m.objects[lens].solid = true;
    let lens2 = scripted(&mut m, "Beacon Lens", "", 25, 2, Dir::Down, LENS);
    m.objects[lens2].solid = true;
    m
}

fn grotto() -> Map {
    let mut m = Map::new("Hidden Grotto", 10, 9, 0);
    m.camera = CameraMode::Screen;
    m.music = "Forest".into();
    treasure(&mut m, 4, 5, "Heart Container", "You found a HEART CONTAINER!\nYour hearts grow by one.");
    // A ladder leads up and out.
    door(&mut m, 3, 2, "Saltmere", 26, 21, "down");
    sign(&mut m, 6, 2, "Someone scratched on the wall:\n\"Fell in. Found this. Not bad! - Lio's brother\"");
    m
}

// ---------------------------------------------------------------------------
// Scripts
// ---------------------------------------------------------------------------

const ELDER: &str = r#"// Elder Maro guides Wren through the story.
// Each part of the story is a simple check: what does the player have now?
interact() {
  facePlayer()
  if (happened("beacon_lit")) {
    say("You did it, Wren. The Beacon shines again.")
    say("Saltmere will tell this story for a hundred years.")
    return
  }
  if (!get("met_elder")) {
    say("Wren! Thank the tides you're awake.")
    say("Last night the Fog Wraith stole the Sun Ember from the Beacon.")
    say("Without its light the fog spreads... and monsters crawl out of it.")
    say("You'll need a blade. Old Bo the smith lost his best sword in the storm.")
    say("Ask him about it. His smithy is by the beach.")
    set("met_elder", true)
    notify("New quest: find a sword")
  } else if (!has("Sword")) {
    say("Find a blade first, Wren. Bo the smith may know where to look.")
  } else if (!has("Feather")) {
    say("A sword! Now you can cut the bushes north of the village.")
    say("West of the fields lie the Whispering Ruins.")
    say("They say a Gull Feather rests in the crypt there. With it, you could leap like a bird.")
    if (!get("quest_feather")) {
      set("quest_feather", true)
      notify("New quest: find the Gull Feather")
    }
  } else if (!has("Sun Ember")) {
    say("The Feather! Leap the chasm in the Misty Pass and climb to the Beacon.")
    say("The Wraith is waiting at the top of the tower. Be brave.")
  } else {
    say("The Sun Ember! Quickly, put it back in the Beacon's lens!")
  }
}
"#;

const SMITH: &str = r#"// Smith Bo: tells you where the sword is, then sells hearts.
interact() {
  facePlayer()
  if (!has("Sword")) {
    say("The Elder sent you? Hm. My best blade...")
    say("The storm tore the roof off my shed and the sword went flying.")
    say("I saw it glint on Gull Beach, east of the village. In an old chest, I think.")
    say("Mind the crabs. They pinch!")
    return
  }
  let pick = askNumber("That's my sword! Keep it sharp. Need something for the road?", "1 Heart  10G", "3 Hearts  25G", "Shield  40G", "No thanks")
  let prices = [10, 25, 40]
  let counts = [1, 3]
  if (pick == 3 && has("Knight Shield")) {
    say("You already carry my best shield!")
    return
  }
  if (pick > 3) {
    say("Come back any time.")
    return
  }
  if (take("Gold", prices[pick - 1])) {
    sound("coin")
    if (pick == 3) {
      give("Knight Shield")
      wear("Knight Shield")
      say("My finest work! It stops one hit out of five.")
      return
    }
    give("Heart", counts[pick - 1])
    say("There you go. Feeling better?")
  } else {
    sound("error")
    say("You need " + prices[pick - 1] + " Gold for that. Pots and bushes often hide some!")
  }
}
"#;

/// The last boss has its own code: an example of changing a monster.
const WRAITH: &str = r#"// The Fog Wraith's own code. Only update() is written here:
// touching, getting hit and being beaten still run the ready-made code.
let rest = 1.5            // seconds until the next shot

update(dt) {
  let angry = myHealth() <= 6
  rest -= dt
  if (rest <= 0 && seesPlayer(me.sees)) {
    shoot("player")         // straight at the player, at any angle
    if (angry) {           // half its health is gone: rocks everywhere!
      for (const way of ["up", "down", "left", "right"]) {
        shoot(way)
      }
    }
    rest = 1.7
  } else if (angry) {
    circleHome(me.speed)
  } else {
    wander(me.speed / 2)
  }
}
"#;

const NELL: &str = r#"// Nell's lost cat. The cat in the marsh fires "pip_home".
interact() {
  facePlayer()
  if (happened("pip_home")) {
    if (!marked()) {
      say("Pip came home! Oh, thank you, Wren!")
      say("Here, take this. Grandma said it holds the strength of the sea.")
      give("Heart Container")
      mark()
    } else {
      say("Pip hasn't left my side since. Silly cat.")
    }
  } else {
    say("Have you seen Pip? My cat ran off into the Bogmire when the fog came...")
    say("The Bogmire is the marsh west of the village. Please find Pip!")
  }
}
"#;

const PIP_LOST: &str = r#"// Found you! Firing the event makes this Pip vanish and the one in the village appear.
interact() {
  facePlayer()
  emote("heart")
  say("Mrrrow!", "Pip")
  say("Pip purrs, then trots off toward the village.", "")
  fire("pip_home")
}
"#;

const LENS: &str = r#"// The Beacon's lens. Bring the Sun Ember here to win.
interact() {
  if (happened("beacon_lit")) {
    say("The Beacon shines out over the sea.", "")
    return
  }
  if (has("Sun Ember")) {
    take("Sun Ember")
    sound("secret")
    say("You set the Sun Ember into the great lens...", "")
    fire("beacon_lit")
    playScene("Ending")
  } else {
    say("A great glass lens, cold and dark.", "")
    say("The Beacon's flame belongs here.", "")
  }
}
"#;

const GAME_SCRIPT: &str = r#"// Ember of Saltmere: the game script runs first. Functions here work everywhere.
startGame() {
  say("...Wren slept right through the storm.", "")
  say("Elder Maro's hut is just east of yours. Better go see the Elder!", "")
}

// The Hermit's dialog (Story > Dialogs) calls this.
function hermitGift() {
  if (!get("hermit_gift")) {
    set("hermit_gift", true)
    give("Gold", 30)
  } else {
    say("I have nothing more to give, child. Only advice.", "Hermit Ysa")
  }
}
"#;

// ---------------------------------------------------------------------------
// The whole game
// ---------------------------------------------------------------------------

/// Dress the island in the texture pack: real houses, big trees, rocks and plants.
/// The walkable ways stay the same: what was blocked before stays blocked.
fn dress(p: &mut Project) {
    let Some(w) = p.map_index("Saltmere") else { return };
    for (tile, piece) in [
        ("Grass", "Grass 4"),
        ("Grass Tufts", "Grass 3"),
        ("Meadow", "Deep Meadow"),
        ("Dirt", "Dirt Ground"),
        ("Beach Sand", "Rippled Sand"),
        ("Mud", "Forest Floor"),
        ("Sea", "Open Water"),
        ("Ruin Floor", "Flagstones"),
        ("Wood Floor", "Wooden Floor"),
    ] {
        pack::redraw(p, tile, piece);
    }
    // The ruins: the flat stone block makes room for a broken house with the crypt below it.
    let floor = p.tile_index("Ruin Floor").map(|i| i as i32).unwrap_or(-1);
    let gone = ["Ruin Wall", "Ruin Pillar", "Broken Pillar", "Dungeon Stairs", "Picket Fence", "Well"].map(|n| p.tile_index(n).map(|i| i as i32).unwrap_or(-2));
    let m = &mut p.maps[w];
    for i in 0..m.ground.len() {
        let (x, y) = ((i % m.w) as i32, (i / m.w) as i32);
        if m.ground[i] == gone[0] {
            m.ground[i] = floor;
        }
        if m.decor[i] == gone[3] || gone[4..].contains(&m.decor[i]) || ((7..14).contains(&x) && (18..25).contains(&y) && gone.contains(&m.decor[i])) {
            m.decor[i] = -1;
        }
        // These trees would hide the way along the ruins: the ones behind them are enough.
        if (0..20).contains(&x) && (25..27).contains(&y) {
            m.decor[i] = -1;
            m.above[i] = -1;
            m.walls[i] = 1;
        }
    }
    pack::plant(p, w, "Meadow Flowers", "Meadow", &["Daisies", "Bluebells"]);
    pack::plant(p, w, "Red Flowers", "Grass", &["Poppies", "Tulips"]);
    pack::plant(p, w, "Pebbles", "Grass", &["Pebbles"]);
    pack::plant(p, w, "Reeds", "Shallows", &["Reeds", "Cattails"]);
    pack::plant(p, w, "Shells", "Beach Sand", &["Seashells"]);
    pack::plant(p, w, "Dock Post", "Sea", &["Dock Post"]);
    pack::plant(p, w, "Hedge", "Meadow", &["Hedge Middle"]);
    pack::plant(p, w, "Clover", "Grass", &["Tall Grass"]);

    pack::swap(p, w, &["Oak TL", "Oak TR", "Oak BL", "Oak BR"], (2, 2), &["Great Oak", "Great Oak", "Apple Tree"]);
    pack::swap(p, w, &["Dark Oak TL", "Dark Oak TR", "Dark Oak BL", "Dark Oak BR"], (2, 2), &["Great Oak", "Great Oak", "Great Oak", "Weeping Willow", "Great Oak", "Birch", "Great Oak", "Great Oak", "Oak", "Hollow Face Tree"]);
    pack::swap(p, w, &["Boulder TL", "Boulder TR", "Boulder BL", "Boulder BR"], (2, 2), &["Mossy Boulder"]);
    pack::swap(p, w, &["Pine Top", "Pine Bottom"], (1, 2), &["Pine"]);
    pack::swap(p, w, &["Palm Top", "Palm Bottom"], (1, 2), &["Coconut Palm"]);
    pack::swap(p, w, &["Tree"], (1, 1), &["Hedge Middle"]);
    pack::swap(p, w, &["Dead Tree"], (1, 1), &["Bare Dead Tree"]);
    pack::swap(p, w, &["Stump"], (1, 1), &["Chopped Stump"]);
    pack::swap(p, w, &["Mossy Rock"], (1, 1), &["Mossy Stone"]);
    pack::swap(p, w, &["Gray Rock"], (1, 1), &["Field Stone"]);
    pack::swap(p, w, &["Grave"], (1, 1), &["Grave Stone"]);
    pack::swap(p, w, &["Ruin Pillar"], (1, 1), &["Guardian Statue"]);
    pack::swap(p, w, &["Broken Pillar"], (1, 1), &["Standing Torch"]);

    // (piece, its top left square): the doors are at the squares where `saltmere` puts them
    for (piece, x, y) in [("Cottage", 22, 25), ("Town House", 32, 23), ("Smithy", 32, 33), ("Round Watchtower", 27, -1), ("Windmill", 41, 9),
        ("Ruined House", 7, 18), ("Picket Fence", 20, 32), ("Picket Fence", 22, 32), ("Picket Fence", 24, 32),
        ("Roofed Well", 26, 32), ("Market Stall", 40, 33), ("Laundry Line", 39, 26), ("Street Lamp", 37, 27), ("Street Lamp", 20, 27), ("Street Lamp", 25, 37), ("Hand Cart", 36, 15), ("Little Rowboat", 29, 43)] {
        if let Some(i) = pack::get().find(piece) {
            pack::place(p, w, i, x, y);
        }
    }
    // Nobody walks behind the Beacon tower (its top is at the edge of the map), and the flame burns in front of it.
    let m = &mut p.maps[w];
    for y in 0..6 {
        for x in 27..32 {
            let i = m.idx(x, y);
            if m.above[i] >= 0 && m.decor[i] < 0 {
                m.decor[i] = std::mem::replace(&mut m.above[i], -1);
                m.walls[i] = 1;
            }
        }
    }
    pack::tidy(p);

    // The people of the island.
    for (sprite, piece) in [
        ("Wren", "Young Adventurer"), ("Elder Maro", "Village Elder"), ("Smith Bo", "Master Blacksmith"), ("Nell", "Pigtail Girl"), ("Lio", "Messy Boy"), ("Fisher Tam", "Fisherman"), ("Hermit Ysa", "Hermit"), ("Pip", "Ginger Cat"),
    ] {
        build::cast(p, sprite, piece);
    }
    if let Some(i) = pack::get().find("Great Sun Door") {
        pack::sprite(p, i);
    }
    // What Wren can wear and hold.
    for item in ["Wooden Shield", "Knight Shield", "Iron Helmet", "Leather Tunic", "Chest Plate"] {
        items::add_from_pack(p, item);
    }
    if let Some(i) = pack::get().find("Short Sword (worn)") {
        let look = pack::sprite(p, i);
        p.items.push(Item { name: "Sword".into(), kind: Kind::Weapon, look, text: "The old sword of the lighthouse keepers.".into(), price: 30, ..Default::default() });
    }
}

/// Build the rooms from their plans.
fn dress_rooms(p: &mut Project) {
    let hut = |windows: &str| -> Vec<String> { HUT.iter().enumerate().map(|(y, r)| if y == 1 { windows.into() } else { r.to_string() }).collect() };
    let plan = |rows: &[&str]| -> Vec<String> { rows.iter().map(|r| r.to_string()).collect() };
    // map, its kind of walls, the plan, and things with the place of their top left square
    let rooms: [(&str, &str, Vec<String>, &[(&str, i32, i32)]); 6] = [
        ("Wren's Hut", "Home", hut("#WNWWWWNW#"), &[("Wide Rug", 3, 4), ("Cozy Bed", 1, 2), ("Bookshelf", 4, 1), ("Round Table with Meal", 7, 4), ("Potted Fern", 8, 6), ("Woven Doormat", 4, 8)]),
        ("Elder's Hut", "Home", hut("#WWWWWWWW#"), &[("Round Rug", 3, 4), ("Bookshelf", 1, 1), ("Grandfather Clock", 3, 0), ("Wall Map", 4, 1), ("Fireplace", 6, 0), ("Desk with Papers", 6, 5), ("Potted Fern", 1, 6), ("Woven Doormat", 4, 8)]),
        ("Smithy", "Home", hut("#WWWNWWWW#"), &[("Armor Stand", 1, 1), ("Shop Counter", 1, 3), ("Forge", 6, 0), ("Anvil", 6, 4), ("Weapon Rack", 7, 5), ("Grindstone", 1, 6), ("Woven Doormat", 4, 8)]),
        ("Mossy Crypt", "Crypt", plan(&CRYPT), &[("Ladder Up", 14, 0), ("Wide Rug", 13, 3), ("Red Carpet Middle", 14, 12), ("Red Carpet Middle", 14, 13), ("Red Carpet Middle", 14, 14), ("Red Carpet Middle", 14, 15), ("Red Carpet End", 14, 16), ("Bone Pile", 6, 7), ("Bone Pile", 26, 16), ("Cobweb Corner", 21, 1)]),
        ("Beacon Tower", "Tower", plan(&TOWER), &[("Great Beacon Lens", 24, 0), ("Red Carpet Middle", 14, 11), ("Red Carpet Middle", 14, 12), ("Red Carpet Middle", 14, 13), ("Red Carpet Middle", 14, 14), ("Red Carpet Middle", 14, 15), ("Red Carpet End", 14, 16), ("Telescope", 25, 5), ("Bookshelf", 22, 0)]),
        ("Hidden Grotto", "Grotto", plan(&GROTTO), &[("Ladder Up", 3, 1), ("Cave Stalagmites", 1, 2), ("Cave Stalagmites", 7, 3), ("Glowing Mushrooms", 1, 5), ("Cave Stalagmites", 7, 6), ("Mine Cart", 5, 6)]),
    ];
    for (map, kind, rows, things) in rooms {
        let Some(m) = p.map_index(map) else { continue };
        build::room(p, m, kind, &rows.iter().map(|r| r.as_str()).collect::<Vec<_>>(), things);
    }
    pack::tidy(p);
}

pub fn adventure() -> Project {
    let mut p = base_project("Ember of Saltmere");
    // The plans are painted with the plain tiles of the first version; `dress` puts the texture pack in their place.
    p.tiles = art::default_tiles();
    p.tiles.extend(art_adv::adventure_tiles());
    p.sprites.extend(art_adv::adventure_sprites().into_iter().filter(|s| s.name == "Big Flame"));
    p.settings.player_sprite = "Wren".into();
    p.settings.movement = MoveStyle::Free;
    p.settings.player_speed = 5.0;
    p.settings.show_hearts = true;
    p.settings.max_hp = 6;
    p.settings.can_attack = true;
    p.settings.attack_item = "Sword".into();
    p.settings.can_jump = true;
    p.settings.jump_item = "Feather".into();
    p.settings.hole_damage = 1;

    let world = saltmere(&p);

    let mut wren = hut("Wren's Hut", 24, 31);
    // The bed covers 2 x 3 squares: you can lie down from the side.
    for y in [3, 4] {
        let bed = place(&mut wren, "bed", "Bed", 2, y, &[]);
        wren.objects[bed].sprite = String::new();
    }
    treasure(&mut wren, 8, 2, "Wooden Shield", "Your old WOODEN SHIELD!\nWhat you wear stops some of the hits.\nPress {X} to see it, and {Z} to take it off or put it on.");
    place(&mut wren, "pot", "Pot", 1, 7, &[("drops", "Heart")]);
    let note = sign(&mut wren, 5, 2, "Your shell collection. 41 shells... one day, 100!");
    wren.objects[note].sprite = String::new();

    let mut elder = hut("Elder's Hut", 35, 31);
    scripted(&mut elder, "Elder Maro", "Elder Maro", 4, 3, Dir::Down, ELDER);
    let book = sign(&mut elder, 2, 2, "An old book:\n\"The Beacon of Saltmere burns with an ember of the sun itself.\"\n\"While it shines, the sea-fog cannot reach the island.\"");
    elder.objects[book].sprite = String::new();
    let book2 = sign(&mut elder, 5, 1, "A map of the island, drawn by hand.\nThe Beacon Tower stands on the northern cape, past the Misty Pass.");
    elder.objects[book2].sprite = String::new();

    let mut smithy = hut("Smithy", 36, 39);
    scripted(&mut smithy, "Smith Bo", "Smith Bo", 2, 2, Dir::Down, SMITH);
    place(&mut smithy, "pot", "Pot", 8, 7, &[]);

    p.maps = vec![wren, world, elder, smithy, crypt(), tower(), grotto()];
    dress(&mut p);
    dress_rooms(&mut p);
    build::drop_old_tiles(&mut p, &["Grass", "Grass Tufts", "Meadow", "Dirt", "Beach Sand", "Mud", "Sea", "Shallows"]);

    // ---- Dialogs ----
    p.dialogs.push(DialogTree {
        name: "Hermit Ysa".into(),
        nodes: vec![
            DNode {
                id: 1,
                label: "Start".into(),
                speaker: "Hermit Ysa".into(),
                text: "Few walk the Fogwood these days...\nWhat brings you, child?".into(),
                choices: vec![
                    DChoice { text: "Who are you?".into(), next: 2, ..Default::default() },
                    DChoice { text: "The Fog Wraith".into(), next: 3, ..Default::default() },
                    DChoice { text: "Any tips?".into(), acts: vec![Act::new(ActKind::Function, "hermit_gift")], next: 4, ..Default::default() },
                    DChoice { text: "Goodbye".into(), next: 0, ..Default::default() },
                ],
                ..Default::default()
            },
            DNode { id: 2, label: "Who".into(), speaker: "Hermit Ysa".into(), text: "Once I kept the Beacon's flame.\nNow I keep the mushrooms company.".into(), next: 1, ..Default::default() },
            DNode {
                id: 3,
                label: "Wraith".into(),
                speaker: "Hermit Ysa".into(),
                text: "It hungers for warmth, so it stole the warmest thing on the island.\nIt throws bolts of fog, then stops to rest. Strike it then!".into(),
                next: 1,
                ..Default::default()
            },
            DNode { id: 4, label: "Tips".into(), speaker: "Hermit Ysa".into(), text: "Pots and bushes hide hearts and gold.\nAnd a jump can save your life.".into(), next: 1, ..Default::default() },
        ],
        next_id: 5,
    });

    // ---- Scenes ----
    p.scenes.push(Scene {
        name: "Prologue".into(),
        map: "Saltmere".into(),
        hide_player: true,
        bars: true,
        cam_x: 29.5,
        cam_y: 4.5,
        after: SceneAfter::Return,
        steps: vec![
            Step { kind: StepKind::Show, who: "Beacon Flame".into(), wait: true, ..Default::default() },
            Step { kind: StepKind::Title, text: "EMBER OF SALTMERE".into(), secs: 2.5, wait: true, ..Default::default() },
            Step { kind: StepKind::Say, text: "Saltmere, a small island at the edge of the sea.\nFor a hundred years, the Beacon kept the sea-fog away.".into(), wait: true, ..Default::default() },
            Step { kind: StepKind::Show, who: "Wraith".into(), wait: true, ..Default::default() },
            Step { kind: StepKind::Shake, secs: 0.6, wait: true, ..Default::default() },
            Step { kind: StepKind::Say, who: "Wraith".into(), text: "Ssso warm... ssso bright...\nMINE.".into(), wait: true, ..Default::default() },
            Step { kind: StepKind::Hide, who: "Beacon Flame".into(), wait: true, ..Default::default() },
            Step { kind: StepKind::Sound, name: "defeat".into(), wait: false, ..Default::default() },
            Step { kind: StepKind::Hide, who: "Wraith".into(), wait: true, ..Default::default() },
            Step { kind: StepKind::Say, text: "That night, the Beacon went dark.".into(), wait: true, ..Default::default() },
            Step { kind: StepKind::Camera, x: 29.5, y: 31.5, secs: 5.0, wait: true, ..Default::default() },
            Step { kind: StepKind::Say, text: "And the fog crept toward the village of Driftwood...".into(), wait: true, ..Default::default() },
            Step { kind: StepKind::FadeOut, secs: 0.8, wait: true, ..Default::default() },
        ],
        ..Default::default()
    });
    p.scenes.push(Scene {
        name: "Ending".into(),
        map: "Saltmere".into(),
        hide_player: true,
        bars: true,
        cam_x: 29.5,
        cam_y: 4.5,
        after: SceneAfter::Return,
        steps: vec![
            Step { kind: StepKind::Show, who: "Beacon Flame".into(), wait: true, ..Default::default() },
            Step { kind: StepKind::Shake, secs: 0.8, wait: true, ..Default::default() },
            Step { kind: StepKind::Sound, name: "secret".into(), wait: false, ..Default::default() },
            Step { kind: StepKind::Say, text: "Light poured from the Beacon once more.\nThe fog fled back into the sea.".into(), wait: true, ..Default::default() },
            Step { kind: StepKind::Camera, x: 29.5, y: 31.5, secs: 5.0, wait: true, ..Default::default() },
            Step { kind: StepKind::Say, text: "In Driftwood, everyone came out to see the light.".into(), wait: true, ..Default::default() },
            Step { kind: StepKind::Title, text: "THE END".into(), secs: 3.0, wait: true, ..Default::default() },
            Step { kind: StepKind::Code, text: "the_end(\"Thanks for playing Ember of Saltmere!\")".into(), wait: true, ..Default::default() },
        ],
        ..Default::default()
    });
    p.settings.intro_scene = "Prologue".into();

    p.settings.start_map = "Wren's Hut".into();
    p.settings.start_x = 3;
    p.settings.start_y = 3;
    p.settings.start_facing = Dir::Down;
    p.screens.push(screens::default_pause(&p.settings));
    let mut hud = screens::default_hud(&p.settings);
    for e in hud.elems.iter_mut() {
        if e.kind == screens::ElemKind::Hearts {
            e.w = 10 * 9; // room for up to 10 hearts as Heart Containers add more
        }
    }
    p.screens.push(hud);
    p.settings.pause_screen = "Pause".into();
    p.settings.title_place = "Saltmere: Village".into();
    p.settings.hud_screen = "HUD".into();
    p.game_script = GAME_SCRIPT.into();
    items::collect(&mut p);
    p
}

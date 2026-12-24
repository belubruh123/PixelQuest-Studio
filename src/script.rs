//! Scripting. Scripts are JavaScript; js.rs compiles them to code for the small virtual
//! machine of Lua, which is built into every game. (Scripts of old projects are Lua and still
//! run.) Every script runs inside its own environment, and interact()/touch()/start() run as
//! coroutines so `say()`, `walk()` and `wait()` simply pause the script until they're done.

use crate::behaviors::{self, ParamKind};
use crate::game::*;
use crate::js::{self, Mode};
use crate::lua_to_js::{camel, snake};
use crate::project::*;
use mlua::{FromLua, Function, IntoLua, Lua, LuaOptions, MultiValue, StdLib, Table, Thread, ThreadStatus, Value, Variadic};
use std::cell::RefCell;
use std::rc::Rc;

const PRELUDE: &str = r#"
local function block()
  if not coroutine.isyieldable() then
    error("this can only be used inside interact(), touch(), start() or enter()", 3)
  end
  return coroutine.yield()
end
function say(text, name)
  -- a list is said one after the other
  if type(text) == "table" then
    for _, line in ipairs(text) do say(line, name) end
    return
  end
  __say(tostring(text), name)
  return block()
end
function say_lines(list, name)
  if type(list) ~= "table" then list = {list} end
  for _, line in ipairs(list) do say(line, name) end
end
local function opts_of(opts)
  if type(opts[1]) == "table" then opts = opts[1] end
  if #opts == 0 then opts = {"Yes", "No"} end
  local o = {}
  for i, v in ipairs(opts) do o[i] = tostring(v) end
  return o
end
function ask(question, ...)
  __ask(tostring(question), opts_of({...}), nil)
  return block()
end
function ask_as(name, question, ...)
  __ask(tostring(question), opts_of({...}), name)
  return block()
end
-- A spot name can be used instead of x, y: walk_to("Well"), teleport("Gate", "Bob")
local function xy(x, y, who)
  if type(x) == "table" then   -- a thing, or { x: 1, y: 2 }
    if x.__ref then
      local px, py = pos(x)
      return px, py, y
    end
    return x.x, x.y, y
  end
  if type(x) == "string" then
    local sx, sy = spot(x)
    return sx, sy, y
  end
  return x, y, who
end
function wait(sec) __wait(sec or 1) block() end
-- walk("up", 3)  walk("Well")  walk(5, 8)  walk("Nell")   and who at the end: walk("up", 3, "Bob")
function walk(to, steps, who)
  if type(to) == "number" or type(to) == "table" and not to.__ref then return walk_to(to, steps, who) end
  if type(to) == "string" and __is_dir(to) then
    if type(steps) == "string" or type(steps) == "table" then who, steps = steps, 1 end
    if __walk(to, steps or 1, who) then block() end
    return
  end
  if type(steps) == "string" or type(steps) == "table" then who = steps end
  local x, y = __near(to, who)
  if __walk_to(x, y, who) then block() end
end
function face(dir, who)
  if type(dir) == "string" and __is_dir(dir) then return __face(dir, who) end
  return __face_to(dir, who)
end
function walk_to(x, y, who) x, y, who = xy(x, y, who) if __walk_to(x, y, who) then block() end end
function teleport(x, y, who) x, y, who = xy(x, y, who) __teleport(x, y, who) end
-- go("Town", "Gate")  go("Town", 5, 8)  go("Gate")  go(5, 8)
function go(map, x, y, dir)
  if type(map) == "number" then return teleport(map, x, "player") end
  if __is_map(map) then return warp(map, x, y, dir) end
  return teleport(map, "player")
end
function shop(...)
  local goods = {...}
  if type(goods[1]) == "table" then goods = goods[1] end
  local list = {}
  for i, name in ipairs(goods) do list[i] = name .. " " .. price(name) .. "G" end
  list[#list + 1] = "Nothing"
  while true do
    local pick = ask("You have " .. count("Gold") .. " Gold. What would you like?", list)
    local name = goods[pick]
    if not name then return end
    if take("Gold", price(name)) then
      sound("coin")
      give(name)
    else
      sound("error")
      say("That costs " .. price(name) .. " Gold.")
    end
  end
end
function fade_out(sec) __fade(1, sec or 0.4) block() end
function fade_in(sec) __fade(0, sec or 0.4) block() end
function warp(map, x, y, dir)
  if type(x) == "string" then
    local sx, sy = __spot_on(map, x)
    dir = y
    x, y = sx, sy
  end
  if __warp(map, x, y, dir) then block() end
end
function camera_to(x, y, sec)
  if type(x) == "string" or type(x) == "table" then
    local sx, sy = xy(x)
    sec = y
    x, y = sx + 0.5, sy + 0.5
  end
  if __camera_to(x, y, sec or 1) then block() end
end
function title_card(text, sec) __title_card(tostring(text), sec or 2) block() end
function open_screen(name) if __open_screen(name) then block() end end
function __scene_begin(...) if __scene_start(...) then block() end end
function __scene_end(back) if __scene_finish(back) then block() end end
function __truthy(v) return v ~= nil and v ~= false and v ~= 0 and v ~= "" end
__dialogs = {}
__scenes = {}
function __run_dialog(name, env)
  local d = __dialogs[name]
  if not d then error('there is no dialog called "' .. tostring(name) .. '" (make it in Story > Dialogs)', 3) end
  return d(env)
end
function talk(name) return __run_dialog(name, nil) end
function __bind_env(env) return function(name) return __run_dialog(name, env) end end
function __ask_for(question, answers, name)
  __ask(question, answers, name)
  return block()
end
function __lua(code) return assert(load(code, "code"))() end
function __callf(name, env)
  local f = env and env[name]
  if type(f) ~= "function" then f = __shared[name] end
  if type(f) ~= "function" then
    error('there is no function called "' .. tostring(name) .. '". Write it in the Game script (or in this object\'s script).', 2)
  end
  return f()
end
function play_scene(name)
  local f = __scenes[name]
  if not f then error('there is no scene called "' .. tostring(name) .. '" (make it in Story > Scenes)', 2) end
  return f()
end
function give(item, n, quiet) if __give(item, n or 1, quiet) then block() end end
function emote(kind, who) if __emote(kind or "!", who) then block() end end
function hop(who) if __hop(who) then block() end end
function jump(dir) if __jump(dir) then block() end end
function the_end(text) __the_end(text or "Thanks for playing!") while true do block() end end
dofile = nil
loadfile = nil
"#;

/// The functions of actions.rs. The Player script and monsters always get these, even
/// if the Game script has a function of its own with the same name.
pub const ACTION_API: &[&str] = &[
    "in_front", "carrying", "lift", "throw", "use", "swing", "jump", "sees_player", "chase", "wander", "stay", "fly", "circle_home", "lined_up", "hit_wall", "shoot",
    "hurt_player", "lose_health", "my_health", "set_health", "status", "drop", "smash", "stay_defeated", "monsters_in_room", "player_in_room", "open_door", "close_door", "freeze", "use_item", "weapon",
];

impl IntoLua for Var {
    fn into_lua(self, lua: &Lua) -> mlua::Result<Value> {
        Ok(match self {
            Var::Bool(b) => Value::Boolean(b),
            Var::Num(n) => num_value(n),
            Var::Str(s) => Value::String(lua.create_string(&s)?),
        })
    }
}

fn num_value(n: f64) -> Value {
    if n.fract() == 0.0 && n.abs() < 9.0e15 {
        Value::Integer(n as i64)
    } else {
        Value::Number(n)
    }
}

/// Who an action is about: nothing (me), a name, or a thing (`find("Nell")`, `player`).
struct Who(Option<String>);
impl FromLua for Who {
    fn from_lua(v: Value, _: &Lua) -> mlua::Result<Self> {
        Ok(Who(match v {
            Value::Nil => None,
            Value::String(s) => Some(s.to_string_lossy()),
            Value::Table(t) => match t.raw_get::<Option<String>>("__ref")? {
                Some(r) => Some(r),
                None => return Err(mlua::Error::runtime("this needs somebody: a name like \"Nell\", player, or me")),
            },
            _ => return Err(mlua::Error::runtime("this needs somebody: a name like \"Nell\", player, or me")),
        }))
    }
}
/// The name of an item: a text, or the item itself.
struct Word(String);
impl FromLua for Word {
    fn from_lua(v: Value, _: &Lua) -> mlua::Result<Self> {
        Ok(Word(match v {
            Value::String(s) => s.to_string_lossy(),
            Value::Table(t) => t.raw_get::<Option<String>>("name")?.ok_or_else(|| mlua::Error::runtime("this needs the name of an item"))?,
            Value::Nil => return Err(mlua::Error::runtime("this needs the name of an item, like \"Apple\"")),
            v => value_to_string(&v),
        }))
    }
}

/// Something that after() or setTimeout() runs later.
struct Later {
    f: Function,
    left: f32,
    owner: Owner,
    gen: u32,
}
type Laters = Rc<RefCell<Vec<Later>>>;

struct ObjEnv {
    #[allow(dead_code)]
    env: Table,
    interact: Option<Function>,
    touch: Option<Function>,
    start: Option<Function>,
    update: Option<Function>,
    on_event: Option<Function>,
}

struct Co {
    thread: Thread,
    owner: Owner,
    wait: Wait,
    blocking: bool,
    gen: u32,
    label: String,
    done: bool,
    /// Event to fire when this script finishes (objects with "fires").
    fire_after: Option<String>,
}

pub struct ScriptHost {
    lua: Lua,
    world: Rc<RefCell<World>>,
    cos: Vec<Co>,
    envs: Vec<Option<ObjEnv>>,
    map_env: Option<Table>,
    /// The Player script: press_z(), press_c(), hurt()...
    player_env: Option<Table>,
    action_api: Vec<(&'static str, Function)>,
    /// What the Game script makes, for all scripts. The engine's own functions stay as they
    /// are below it: a function called heal() in the Game script can't break player.heal().
    shared: Table,
    /// The scripts of the items, made when they are first needed.
    items: std::collections::HashMap<String, Table>,
    /// Button actions made in the Screens tab: (screen, element) -> function.
    ui: std::collections::HashMap<(usize, u32), Function>,
    later: Laters,
}

/// Make error messages friendlier for beginners.
pub fn friendly_error(e: &mlua::Error) -> String {
    let full = e.to_string();
    // [string "Bob (Town)"]:5: in a message -> the line of the script it was made from
    let mut msg = full
        .lines()
        .find(|l| !l.trim().is_empty() && !l.contains("callback error") && !l.starts_with("stack traceback"))
        .unwrap_or(&full)
        .trim()
        .to_string();
    for prefix in ["runtime error: ", "syntax error: ", "error converting Lua"] {
        if let Some(rest) = msg.strip_prefix(prefix) {
            msg = rest.to_string();
        }
    }
    // [string "Bob (Town)"]:5: message  ->  Bob (Town), line 5: message
    if let Some(start) = msg.find("[string \"") {
        if let Some(end) = msg[start + 9..].find("\"]:") {
            let name = msg[start + 9..start + 9 + end].to_string();
            let rest = &msg[start + 9 + end + 3..];
            if let Some(colon) = rest.find(':') {
                let line = rest[..colon].parse::<u32>().map(|l| js::script_line(&name, l).to_string()).unwrap_or(rest[..colon].to_string());
                let text = rest[colon + 1..].trim();
                msg = format!("{}{}, line {}: {}", &msg[..start], name, line, text);
            }
        }
    }
    // the machine's words -> the words of the script
    if let Some(pos) = msg.find("attempt to ") {
        let what = msg[pos..].split('\'').nth(1).map(|s| s.to_string());
        let named = |s: &str| what.as_ref().map(|w| format!("\"{w}\" {s}"));
        let tail = &msg[pos + 11..];
        let new = if tail.starts_with("call a nil value (global") {
            let near = what.as_deref().and_then(near_word).map(|n| format!("Did you mean {n}()?")).unwrap_or("Check the spelling, or search the Function Library.".into());
            named(&format!("is not a known function. {near}"))
        } else if tail.starts_with("call a ") {
            named("is not a function").or(Some("this is not a function".into()))
        } else if tail.starts_with("perform arithmetic on a nil") {
            named("has no value yet (undefined), so it can't be used to count").or(Some("something here has no value (undefined), so it can't be used to count".into()))
        } else if tail.starts_with("perform arithmetic") {
            named("is not a number").or(Some("something here is not a number".into()))
        } else if tail.starts_with("compare") {
            Some("< and > need two numbers, and one of these has no value or is something else".into())
        } else {
            None
        };
        if let Some(n) = new {
            msg = format!("{}{n}", &msg[..pos]);
        }
    }
    msg
}

/// Names that every script can use and that are not functions of the engine.
const WORDS: [&str; 34] = [
    "player", "me", "game", "settings", "item", "find", "monsters", "spawn", "after", "setTimeout", "status", "ask", "say", "notify", "spot", "pos", "toss", "askNumber", "console", "Math", "JSON", "Object", "Array", "String",
    "Number", "Boolean", "Error", "parseInt", "parseFloat", "isNaN", "undefined", "Infinity", "NaN", "drop",
];
/// Names a script can write itself: the game calls them.
pub const HOOKS: [&str; 20] = [
    "interact", "touch", "start", "update", "hit", "defeated", "broken", "touchPlayer", "got", "used", "hurt", "pressZ", "pressC", "pressV", "pressF", "enter", "startGame", "levelUp", "onEvent", "leave",
];

/// The function that was probably meant.
fn near_word(word: &str) -> Option<String> {
    let mut all: Vec<String> = api_names();
    all.extend(WORDS.iter().map(|w| w.to_string()));
    js::nearest(word, all.iter().map(|s| s.as_str())).filter(|n| *n != word).map(|n| n.to_string())
}

/// Read a script without running it: mistakes, and names nobody knows. `known`: what is
/// written somewhere else (functions of the Game script).
pub fn check_script(code: &str, name: &str, known: &[String]) -> Result<(), String> {
    let c = match js::compile(code, Mode::Script) {
        Ok(c) => c,
        Err(e) => {
            if js::looks_old(code) && lua_ok(code) {
                return Ok(());
            }
            return Err(format!("{name}, line {}: {}", e.line, e.msg));
        }
    };
    for (word, line) in &c.free {
        let (sets, word) = (word.starts_with('='), word.trim_start_matches('='));
        if let Some((of, what)) = word.split_once('.') {
            use crate::api_docs::{GAME_WORDS, ME_WORDS, PLAYER_WORDS};
            let all: Vec<&str> = match of {
                "player" => PLAYER_WORDS.to_vec(),
                "game" => GAME_WORDS.to_vec(),
                _ => [ME_WORDS, PLAYER_WORDS].concat(), // (in an item, me is the player)
            };
            // player.dance = () => { ... } makes a new one
            if !all.contains(&what) && !code.contains(&format!("{word} =")) && !known.iter().any(|k| k == word) {
                let hint = js::nearest(what, all.into_iter()).map(|n| format!(" Did you mean {of}.{n}()?")).unwrap_or_default();
                return Err(format!("{name}, line {line}: {of} has no function called \"{what}\".{hint}"));
            }
            continue;
        }
        let old = word.starts_with("__") || word == "p" || word == "self";
        if old || is_api(word) || is_api(&snake(word)) || WORDS.contains(&word) || c.names.iter().any(|n| n == word) || known.iter().any(|k| k == word) || HOOKS.contains(&word) {
            continue;
        }
        if sets {
            return Err(format!("{name}, line {line}: \"{word}\" is new. Write let {word} = ... the first time"));
        }
        let hint = near_word(word).map(|n| format!(" Did you mean \"{n}\"?")).unwrap_or(" Check the spelling, or make it with let.".into());
        return Err(format!("{name}, line {line}: nobody knows \"{word}\".{hint}"));
    }
    Ok(())
}

/// What the Game script gives to all other scripts: its functions and variables, and new
/// functions like `player.dance = () => { ... }`.
pub fn shared_words(game_script: &str) -> Vec<String> {
    let mut v = js::compile(game_script, Mode::Script).map(|c| c.names).unwrap_or_default();
    for of in ["player.", "game."] {
        for (i, _) in game_script.match_indices(of) {
            let rest = &game_script[i + of.len()..];
            let n = rest.find(|c: char| !(c.is_alphanumeric() || c == '_')).unwrap_or(rest.len());
            let after = rest[n..].trim_start();
            if n > 0 && after.starts_with('=') && !after.starts_with("==") {
                v.push(format!("{of}{}", &rest[..n]));
            }
        }
    }
    v
}

fn lua_ok(code: &str) -> bool {
    thread_local! {
        static CHECKER: Lua = Lua::new_with(StdLib::NONE, LuaOptions::default()).unwrap_or_else(|_| Lua::new());
    }
    CHECKER.with(|lua| lua.load(code).into_function().is_ok())
}

/// Like check_script, for code that knows only itself.
pub fn check_syntax(code: &str, name: &str) -> Result<(), String> {
    check_script(code, name, &[])
}

/// The functions of the engine, the way scripts write them.
pub fn api_names() -> Vec<String> {
    crate::api_docs::DOCS.iter().map(|d| d.name.to_string()).filter(|n| is_api(&snake(n))).collect()
}

/// Is this a function that every script has?
pub fn is_api(name: &str) -> bool {
    thread_local! {
        static NAMES: std::collections::HashSet<String> = {
            let lua = Lua::new_with(StdLib::NONE, LuaOptions::default()).unwrap_or_else(|_| Lua::new());
            let world = Rc::new(RefCell::new(World::new(Rc::new(Project::default()))));
            let _ = register(&lua, &world, &Default::default());
            let mut v: std::collections::HashSet<String> = lua.globals().pairs::<String, Value>().flatten().map(|(k, _)| k).filter(|k| !k.starts_with("__")).collect();
            v.extend(PRELUDE.lines().filter_map(|l| l.strip_prefix("function ")).filter_map(|l| l.split('(').next()).filter(|n| !n.starts_with("__")).map(|n| n.to_string()));
            v
        };
    }
    NAMES.with(|n| n.contains(name))
}

macro_rules! api {
    ($lua:expr, $world:expr, $name:expr, |$w:ident, $args:tt : $ty:ty| $body:block) => {{
        let wr = $world.clone();
        $lua.globals().set(
            $name,
            $lua.create_function(move |_lua, $args: $ty| {
                #[allow(unused_mut)]
                let mut $w = wr.try_borrow_mut().map_err(|_| mlua::Error::runtime("engine busy"))?;
                let r = { $body };
                r
            })?,
        )?;
    }};
}

/// The object whose script is running.
fn me(w: &World, f: &str) -> mlua::Result<usize> {
    w.owner_actor().ok_or_else(|| mlua::Error::runtime(format!("{f}() only works in the script of a monster or a thing on the map")))
}
/// The monster whose script is running.
fn monster(w: &World, f: &str) -> mlua::Result<usize> {
    let i = me(w, f)?;
    if w.actors[i].obj.behavior != "enemy" {
        return Err(mlua::Error::runtime(format!("{f}() only works for monsters. In the Map tab, set \"What does it do?\" to Enemy (monster).")));
    }
    Ok(i)
}
/// Tiles (per second) to pixels (per second).
fn px(tiles: Option<f64>, def: f64) -> f32 {
    (tiles.unwrap_or(def) as f32).clamp(0.0, 60.0) * 16.0
}

/// A word for what a thing on the map is.
fn kind_word(b: &str) -> &str {
    if b == "enemy" {
        "monster"
    } else {
        b
    }
}

/// A property of the thing `r`: me.health, find("Nell").x
fn thing_get(w: &World, r: &str, k: &str) -> Value2 {
    let Some(Target::Actor(i)) = w.by_ref(r) else { return Value2::Nil };
    let a = &w.actors[i];
    match k {
        "name" => Value2::Text(a.obj.name.clone()),
        "kind" => Value2::Text(kind_word(&a.obj.behavior).into()),
        "health" | "hp" => Value2::Num(a.hp.max(0) as f64),
        "maxHealth" | "maxHp" => Value2::Num(a.max_hp as f64),
        "x" => Value2::Num(a.x as f64),
        "y" => Value2::Num(a.y as f64),
        "facing" => Value2::Text(a.facing.name().into()),
        "visible" => Value2::Yes(a.visible),
        "solid" => Value2::Yes(a.solid),
        "frozen" => Value2::Yes(a.frozen > 0.0),
        "speed" => Value2::Num(a.speed as f64),
        "sprite" => Value2::Text(a.sprite.and_then(|s| w.proj.sprites.get(s)).map(|s| s.name.clone()).unwrap_or_default()),
        "frame" => Value2::Num(a.frame.unwrap_or(0) as f64 + 1.0),
        _ => Value2::Nil,
    }
}
/// A plain value on its way into a script.
enum Value2 {
    Nil,
    Num(f64),
    Yes(bool),
    Text(String),
}
impl IntoLua for Value2 {
    fn into_lua(self, lua: &Lua) -> mlua::Result<Value> {
        Ok(match self {
            Value2::Nil => Value::Nil,
            Value2::Num(n) => num_value(n),
            Value2::Yes(b) => Value::Boolean(b),
            Value2::Text(s) => Value::String(lua.create_string(&s)?),
        })
    }
}
fn number(v: &Value, k: &str) -> mlua::Result<f64> {
    match v {
        Value::Integer(n) => Ok(*n as f64),
        Value::Number(n) if n.is_finite() => Ok(*n),
        Value::Boolean(b) => Ok(*b as i32 as f64),
        _ => Err(mlua::Error::runtime(format!("{k} needs a number"))),
    }
}
fn yes(v: &Value) -> bool {
    !matches!(v, Value::Nil | Value::Boolean(false) | Value::Integer(0))
}
/// Changes that work the same for the player and for things.
fn set_common(w: &mut World, t: Target, k: &str, v: &Value) -> mlua::Result<()> {
    match k {
        "x" | "y" => {
            let n = number(v, k)?.round() as i32;
            let (x, y) = if t == Target::Player { w.player_tile() } else { (w.actor(t).x, w.actor(t).y) };
            let a = w.actor_mut(t);
            a.path.clear();
            if k == "x" { a.place(n, y) } else { a.place(x, n) }
            if t == Target::Player {
                w.snap_camera();
            }
        }
        "facing" => {
            let s = value_to_string(v);
            w.actor_mut(t).facing = Dir::parse(&s).ok_or_else(|| mlua::Error::runtime(format!("facing: \"{s}\" is not a direction. Use \"up\", \"down\", \"left\" or \"right\"")))?;
        }
        "visible" => w.actor_mut(t).visible = yes(v),
        "solid" => w.actor_mut(t).solid = yes(v),
        "frozen" => w.actor_mut(t).frozen = if yes(v) { 3600.0 } else { 0.0 },
        "sprite" => {
            let s = value_to_string(v);
            let i = w.proj.sprite_index(&s).ok_or_else(|| mlua::Error::runtime(format!("sprite: there is no sprite called \"{s}\"")))?;
            let a = w.actor_mut(t);
            (a.sprite, a.frame) = (Some(i), None);
        }
        "frame" => w.actor_mut(t).frame = Some((number(v, k)?.round() as i64 - 1).max(0) as usize),
        _ => return Err(mlua::Error::runtime(format!("{k} can be read, but not changed"))),
    }
    Ok(())
}

fn register(lua: &Lua, world: &Rc<RefCell<World>>, later: &Laters) -> mlua::Result<()> {
    // ---------------- me, player, find(): see js_runtime.lua ----------------
    api!(lua, world, "__tget", |w, (r, k): (String, String)| { Ok(thing_get(&w, &r, &k)) });
    api!(lua, world, "__tset", |w, (r, k, v): (String, String, Value)| {
        let Some(t) = w.by_ref(&r) else { return Ok(()) };
        let Target::Actor(i) = t else { return Ok(()) };
        match k.as_str() {
            "health" | "hp" => {
                let n = number(&v, &k)?.round() as i32;
                let a = &mut w.actors[i];
                if a.dead {
                    return Ok(());
                }
                if n <= 0 && a.max_hp > 0 {
                    let n = a.hp.max(1);
                    w.lose_health(i, n);
                } else {
                    // more than it can have: then it can have more
                    a.hp = n.max(1);
                    a.max_hp = a.max_hp.max(a.hp);
                }
            }
            "maxHealth" | "maxHp" => {
                let n = (number(&v, &k)?.round() as i32).max(1);
                let a = &mut w.actors[i];
                a.max_hp = n;
                a.hp = if a.hp <= 0 { n } else { a.hp.min(n) };
            }
            "speed" => w.actors[i].speed = (number(&v, &k)? as f32).clamp(0.5, 30.0),
            _ => set_common(&mut w, t, &k, &v)?,
        }
        Ok(())
    });
    api!(lua, world, "__pget", |w, k: String| {
        let (x, y) = w.player_tile();
        Ok(match k.as_str() {
            "health" | "hp" => Value2::Num(w.hp as f64),
            "maxHealth" | "maxHp" => Value2::Num(w.most_hp() as f64),
            "gold" => Value2::Num(w.count("Gold") as f64),
            "attack" | "defense" | "speed" | "level" | "xp" => Value2::Num(w.own(&k)),
            "xpNeeded" => Value2::Num(w.xp_needed() as f64),
            "x" => Value2::Num(x as f64),
            "y" => Value2::Num(y as f64),
            "facing" => Value2::Text(w.player.facing.name().into()),
            "weapon" => crate::gear::weapon(&w.proj, &w.worn).map(|i| Value2::Text(i.name.clone())).unwrap_or(Value2::Nil),
            "item" if w.handy.is_empty() => Value2::Nil,
            "item" => Value2::Text(w.handy.clone()),
            "visible" => Value2::Yes(w.player.visible),
            "carrying" => Value2::Yes(w.combat.carry.is_some()),
            "frozen" => Value2::Yes(w.player.frozen > 0.0),
            "sprite" => Value2::Text(w.player.sprite.and_then(|s| w.proj.sprites.get(s)).map(|s| s.name.clone()).unwrap_or_default()),
            "name" => match w.vars.get("name") {
                Some(Var::Str(s)) => Value2::Text(s.clone()),
                _ => Value2::Text("player".into()),
            },
            _ => Value2::Nil,
        })
    });
    api!(lua, world, "__pset", |w, (k, v): (String, Value)| {
        match k.as_str() {
            "health" | "hp" => {
                let n = number(&v, &k)?.round() as i32;
                w.set_hp(n);
            }
            "maxHealth" | "maxHp" => {
                // (what clothes add stays on top of it)
                let extra = w.most_hp() - w.max_hp;
                w.max_hp = (number(&v, &k)?.round() as i32 - extra).max(1);
                let hp = w.hp;
                w.set_hp(hp);
            }
            "gold" => {
                let n = number(&v, &k)?.round() as i64 - w.count("Gold");
                w.give("Gold", n);
            }
            "xp" => {
                let n = number(&v, &k)?;
                w.set_xp(n);
            }
            "attack" | "defense" | "speed" | "level" => {
                let n = number(&v, &k)?;
                w.set_own(&k, n);
            }
            "name" => {
                w.vars.insert("name".into(), Var::Str(value_to_string(&v)));
            }
            "xpNeeded" | "weapon" | "item" | "carrying" => return Err(mlua::Error::runtime(format!("player.{k} can be read, but not changed"))),
            _ => set_common(&mut w, Target::Player, &k, &v)?,
        }
        Ok(())
    });
    api!(lua, world, "__gget", |w, k: String| {
        Ok(match k.as_str() {
            "time" => Value2::Num(w.time),
            "map" => Value2::Text(w.cur_map().name.clone()),
            "monsters" => Value2::Num(w.enemies_left() as f64),
            _ => Value2::Nil,
        })
    });
    api!(lua, world, "__find", |w, name: String| { Ok(w.actor_by_name(&name).map(|i| w.make_ref(i))) });
    api!(lua, world, "__monsters", |w, name: Option<String>| {
        let room = w.player_room();
        let fits = |a: &Actor| name.as_ref().map_or(true, |n| a.obj.name.eq_ignore_ascii_case(n));
        let v: Vec<String> = (0..w.actors.len()).filter(|i| combat::alive_enemy(&w.actors[*i]) && fits(&w.actors[*i]) && w.room_at(w.actors[*i].obj.x, w.actors[*i].obj.y) == room).map(|i| w.make_ref(i)).collect();
        Ok(v)
    });
    api!(lua, world, "__spawn", |w, (name, x, y): (String, Option<f64>, Option<f64>)| {
        let at = x.zip(y).map(|(x, y)| (x.round() as i32, y.round() as i32));
        let i = w.spawn(&name, at).map_err(mlua::Error::runtime)?;
        Ok(w.make_ref(i))
    });
    // The next functions are about that thing (as if they were in its script).
    api!(lua, world, "__become", |w, r: String| {
        let old = w.owner.clone();
        if let Some(Target::Actor(i)) = w.by_ref(&r) {
            let o = &w.actors[i].obj;
            w.owner = Owner { actor: Some(i), gen: w.gen, key: format!("{}#{}", w.cur_map().name, o.id), name: o.name.clone() };
        }
        w.owners.push(old);
        Ok(())
    });
    api!(lua, world, "__become_again", |w, (): ()| {
        if let Some(o) = w.owners.pop() {
            w.owner = o;
        }
        Ok(())
    });
    api!(lua, world, "__random", |w, (): ()| { Ok(rand_f(&mut w) as f64) });
    {
        let (wr, later) = (world.clone(), later.clone());
        let f = lua.create_function(move |_, (f, secs): (Function, Option<f64>)| {
            let w = wr.borrow();
            later.borrow_mut().push(Later { f, left: secs.unwrap_or(0.0).max(0.0) as f32, owner: w.owner.clone(), gen: w.gen });
            Ok(())
        })?;
        lua.globals().set("__later", f)?;
    }
    lua.globals().set("__near_word", lua.create_function(|_, (word, of): (String, String)| {
        let (player, me) = (crate::api_docs::PLAYER_WORDS, crate::api_docs::ME_WORDS);
        let all = player.iter().filter(|_| of != "me").chain(me.iter().filter(|_| of != "player"));
        Ok(js::nearest(&word, all.copied()).map(|s| s.to_string()))
    })?)?;
    api!(lua, world, "__status", |w, (name, secs, Who(who)): (String, Option<f64>, Who)| {
        if let Some(t) = w.target(who.as_deref()) {
            w.set_status(t, &name, secs.unwrap_or(3.0) as f32);
        }
        Ok(())
    });
    api!(lua, world, "has_status", |w, (name, Who(who)): (String, Who)| {
        let t = w.target(who.as_deref());
        Ok(t.is_some_and(|t| w.actor(t).has_status(name.trim())))
    });
    api!(lua, world, "__face_to", |w, (Who(to), Who(who)): (Who, Who)| {
        let (Some(to), Some(t)) = (w.target(to.as_deref()), w.target(who.as_deref())) else { return Ok(()) };
        let at = |t: Target| if t == Target::Player { w.player_tile() } else { (w.actor(t).x, w.actor(t).y) };
        let (a, b) = (at(t), at(to));
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        if (dx, dy) != (0, 0) {
            w.actor_mut(t).facing = match () {
                _ if dx.abs() > dy.abs() && dx > 0 => Dir::Right,
                _ if dx.abs() > dy.abs() => Dir::Left,
                _ if dy > 0 => Dir::Down,
                _ => Dir::Up,
            };
        }
        Ok(())
    });
    // ---------------- Talking ----------------
    api!(lua, world, "__say", |w, (text, name): (String, Option<String>)| {
        let name = match name {
            Some(n) => n,
            None => {
                if w.talk_name_default {
                    w.owner.name.clone()
                } else {
                    String::new()
                }
            }
        };
        w.open_dialog(&text, &name, vec![]);
        w.wait_req = Wait::Dialog;
        Ok(())
    });
    api!(lua, world, "__ask", |w, (q, opts, Who(who)): (String, Vec<String>, Who)| {
        let name = match who {
            Some(n) => n,
            None => {
                if w.talk_name_default {
                    w.owner.name.clone()
                } else {
                    String::new()
                }
            }
        };
        let opts = if opts.is_empty() { vec!["Yes".into(), "No".into()] } else { opts };
        w.open_dialog(&q, &name, opts);
        w.last_choice = 0;
        w.wait_req = Wait::Choice;
        Ok(())
    });
    api!(lua, world, "notify", |w, text: String| {
        w.toast(text);
        Ok(())
    });
    api!(lua, world, "__emote", |w, (kind, Who(who)): (String, Who)| {
        if let Some(t) = w.target(who.as_deref()) {
            w.actor_mut(t).emote = Some((kind, 0.9));
            w.wait_req = Wait::Time(0.9);
            return Ok(true);
        }
        Ok(false)
    });

    // ---------------- Items ----------------
    api!(lua, world, "__give", |w, (Word(item), n, quiet): (Word, Option<f64>, Option<bool>)| {
        let n = n.unwrap_or(1.0).round() as i64;
        if n < 0 {
            w.take(&item, -n);
            return Ok(false);
        }
        w.give(&item, n);
        if quiet.unwrap_or(false) || n == 0 {
            return Ok(false);
        }
        w.sound("item");
        let text = if n == 1 {
            let first = item.chars().next().unwrap_or('x').to_ascii_lowercase();
            let article = if "aeiou".contains(first) { "an" } else { "a" };
            if item.eq_ignore_ascii_case("gold") {
                "You got 1 Gold!".to_string()
            } else {
                format!("You got {article} {item}!")
            }
        } else {
            format!("You got {n} {item}!")
        };
        w.open_dialog(&text, "", vec![]);
        w.wait_req = Wait::Dialog;
        Ok(true)
    });
    api!(lua, world, "take", |w, (Word(item), n): (Word, Option<f64>)| {
        Ok(w.take(&item, n.unwrap_or(1.0).round() as i64))
    });
    api!(lua, world, "has", |w, (Word(item), n): (Word, Option<f64>)| {
        let n = n.unwrap_or(1.0).round() as i64;
        Ok(w.count(&item) >= n.max(1))
    });
    api!(lua, world, "count", |w, (Word(item),): (Word,)| { Ok(w.count(&item)) });

    // ---------------- Gear ----------------
    api!(lua, world, "wear", |w, (Word(item),): (Word,)| { Ok(w.wear(&item)) });
    api!(lua, world, "take_off", |w, (Word(item),): (Word,)| {
        w.take_off(&item);
        Ok(())
    });
    api!(lua, world, "wearing", |w, (Word(item),): (Word,)| { Ok(w.wearing(&item)) });
    api!(lua, world, "armor", |w, (): ()| { Ok(w.armor()) });
    api!(lua, world, "weapon_power", |w, (): ()| { Ok(w.weapon_power()) });
    api!(lua, world, "weapon", |w, (): ()| { Ok(crate::gear::weapon(&w.proj, &w.worn).map(|i| i.name.clone())) });
    api!(lua, world, "price", |w, (Word(item),): (Word,)| { Ok(crate::items::find(&w.proj, &item).map(|i| i.price).unwrap_or(0)) });
    // V: the item chosen last in the item menu (or any item).
    api!(lua, world, "use_item", |w, item: Option<Word>| {
        let item = item.map(|i| i.0).unwrap_or_else(|| w.handy.clone());
        if item.trim().is_empty() || w.count(&item) <= 0 {
            return Ok(false);
        }
        w.choose_item(&item);
        Ok(true)
    });

    // ---------------- Memory ----------------
    api!(lua, world, "set", |w, (name, v): (String, Value)| {
        let var = match v {
            Value::Nil => {
                w.vars.remove(&name);
                return Ok(());
            }
            Value::Boolean(b) => Var::Bool(b),
            Value::Integer(i) => Var::Num(i as f64),
            Value::Number(n) => Var::Num(n),
            Value::String(s) => Var::Str(s.to_str().map(|s| s.to_string()).unwrap_or_default()),
            _ => return Err(mlua::Error::runtime("set() can only remember true/false, numbers and text")),
        };
        w.vars.insert(name, var);
        Ok(())
    });
    api!(lua, world, "get", |w, name: String| { Ok(w.vars.get(&name).cloned()) });
    api!(lua, world, "add", |w, (name, n): (String, Option<f64>)| {
        let cur = match w.vars.get(&name) {
            Some(Var::Num(x)) => *x,
            _ => 0.0,
        };
        let v = cur + n.unwrap_or(1.0);
        w.vars.insert(name, Var::Num(v));
        Ok(num_value(v))
    });
    api!(lua, world, "mark", |w, (): ()| {
        if w.owner.key.is_empty() {
            return Err(mlua::Error::runtime("mark() only works in an object's script"));
        }
        let k = w.owner.key.clone();
        w.marks.insert(k);
        Ok(())
    });
    api!(lua, world, "unmark", |w, (): ()| {
        let k = w.owner.key.clone();
        w.marks.remove(&k);
        Ok(())
    });
    api!(lua, world, "marked", |w, (): ()| { Ok(w.marks.contains(&w.owner.key)) });
    // true the first time, false ever after
    api!(lua, world, "once", |w, name: Option<String>| {
        let k = format!("once {} {}", w.owner.key, name.unwrap_or_default());
        Ok(w.marks.insert(k))
    });

    // ---------------- Moving ----------------
    api!(lua, world, "__is_dir", |_w, s: String| { Ok(Dir::parse(&s).is_some()) });
    api!(lua, world, "__is_map", |w, s: String| { Ok(w.proj.map_index(&s).is_some()) });
    // A spot, or the free place next to somebody that is nearest to who walks.
    api!(lua, world, "__near", |w, (Who(to), Who(who)): (Who, Who)| {
        let to = to.unwrap_or_default();
        if let Some(s) = w.cur_map().spot(&to) {
            return Ok((s.x, s.y));
        }
        let t = if to.eq_ignore_ascii_case("player") { Some(Target::Player) } else { w.by_ref(&to).or_else(|| w.actor_by_name(&to).map(Target::Actor)) };
        let Some(t) = t else {
            return Err(mlua::Error::runtime(format!("walk(): \"{to}\" is not a direction, a spot or somebody on this map")));
        };
        let at = |w: &World, t: Target| if t == Target::Player { w.player_tile() } else { (w.actor(t).x, w.actor(t).y) };
        let (x, y) = at(&w, t);
        let me = w.target(who.as_deref()).map(|m| (m, at(&w, m)));
        let mut best = (x, y + 1);
        let mut dist = i32::MAX;
        for d in Dir::ALL {
            let (dx, dy) = d.delta();
            let p = (x + dx, y + dy);
            let free = !w.blocked(p.0, p.1, me.map(|m| m.0)) || me.is_some_and(|m| m.1 == p);
            let far = me.map(|m| (m.1 .0 - p.0).abs() + (m.1 .1 - p.1).abs()).unwrap_or(0);
            if free && far < dist {
                (best, dist) = (p, far);
            }
        }
        Ok(best)
    });
    // How somebody moves all the time: anim("spin"), anim("float", "Crystal"), anim("stop")
    api!(lua, world, "anim", |w, (style, Who(who), speed): (String, Who, Option<f64>)| {
        use crate::anim::{Loop, Walk};
        let (l, k) = (Loop::parse(&style), Walk::parse(&style));
        if l.is_none() && k.is_none() {
            let all: Vec<String> = Loop::ALL.iter().map(|l| l.name().to_lowercase()).chain(Walk::ALL.iter().map(|w| w.name().to_lowercase())).collect();
            return Err(mlua::Error::runtime(format!("anim(): there is no \"{style}\". Try: {}", all.join(", "))));
        }
        if let Some(t) = w.target(who.as_deref()) {
            let a = w.actor_mut(t);
            if let Some(l) = l {
                a.style = l;
                a.pace = speed.unwrap_or(1.0).clamp(0.1, 5.0) as f32;
            } else if let Some(k) = k {
                a.obj.walk = k;
            }
        }
        Ok(())
    });
    api!(lua, world, "freeze", |w, (secs, Who(who)): (Option<f64>, Who)| {
        let secs = secs.unwrap_or(2.0).clamp(0.0, 600.0) as f32;
        if who.as_deref() == Some("all") {
            w.freeze_all(secs);
            return Ok(());
        }
        match w.target(who.as_deref()) {
            Some(Target::Player) if who.is_none() => w.freeze_all(secs), // in an item: every monster around
            Some(t) => w.actor_mut(t).frozen = secs,
            None => {}
        }
        Ok(())
    });
    // ---------------- The sky ----------------
    api!(lua, world, "sky", |w, what: Option<String>| {
        use crate::anim::{Light, Weather};
        let Some(what) = what else {
            (w.light, w.weather) = (w.cur_map().light, w.cur_map().weather);
            return Ok(());
        };
        if let Some(l) = Light::parse(&what) {
            w.light = l;
        } else if let Some(x) = Weather::parse(&what) {
            w.weather = x;
        } else {
            let all: Vec<String> = Light::ALL.iter().map(|l| l.name().to_lowercase()).chain(Weather::ALL.iter().map(|w| w.name().to_lowercase())).collect();
            return Err(mlua::Error::runtime(format!("sky(): there is no \"{what}\". Try: {}", all.join(", "))));
        }
        Ok(())
    });
    api!(lua, world, "glow", |w, (tiles, Who(who)): (Option<f64>, Who)| {
        let t = w.target(who.as_deref());
        let key = match t {
            Some(Target::Actor(i)) => format!("glow {}", w.actors[i].obj.name),
            _ => "glow".to_string(),
        };
        w.vars.insert(key, Var::Num(tiles.unwrap_or(4.0).clamp(0.0, 30.0)));
        Ok(())
    });
    api!(lua, world, "__walk", |w, (dir, steps, Who(who)): (String, Option<f64>, Who)| {
        let Some(d) = Dir::parse(&dir) else {
            return Err(mlua::Error::runtime(format!("walk(): \"{dir}\" is not a direction. Use \"up\", \"down\", \"left\" or \"right\".")));
        };
        let Some(t) = w.target(who.as_deref()) else { return Ok(false) };
        let steps = steps.unwrap_or(1.0).round().max(0.0) as usize;
        let a = w.actor_mut(t);
        for _ in 0..steps.min(200) {
            a.path.push_back(d);
        }
        if t != Target::Player {
            a.speed = 4.0_f32.max(a.speed.min(12.0));
        }
        w.wait_req = Wait::Move(t);
        Ok(true)
    });
    api!(lua, world, "__walk_to", |w, (x, y, Who(who)): (f64, f64, Who)| {
        let Some(t) = w.target(who.as_deref()) else { return Ok(false) };
        let from = if t == Target::Player { w.player_tile() } else { (w.actor(t).x, w.actor(t).y) };
        let to = (x.round() as i32, y.round() as i32);
        match w.find_path(from, to, t) {
            Some(path) => {
                let a = w.actor_mut(t);
                a.path.extend(path);
                w.wait_req = Wait::Move(t);
                Ok(true)
            }
            None if w.in_scene => {
                // Scenes always get there: walk straight, through anything in the way.
                let mut path = vec![];
                let (dx, dy) = (to.0 - from.0, to.1 - from.1);
                let hd = if dx > 0 { Dir::Right } else { Dir::Left };
                let vd = if dy > 0 { Dir::Down } else { Dir::Up };
                path.extend(std::iter::repeat(hd).take(dx.unsigned_abs().min(300) as usize));
                path.extend(std::iter::repeat(vd).take(dy.unsigned_abs().min(300) as usize));
                let a = w.actor_mut(t);
                a.path.extend(path);
                a.ghost = true;
                w.wait_req = Wait::Move(t);
                Ok(true)
            }
            None => {
                w.log(format!("walk(): no way to reach {}, {}", to.0, to.1));
                Ok(false)
            }
        }
    });
    api!(lua, world, "__face", |w, (dir, Who(who)): (String, Who)| {
        let Some(d) = Dir::parse(&dir) else {
            return Err(mlua::Error::runtime(format!("face(): \"{dir}\" is not a direction")));
        };
        if let Some(t) = w.target(who.as_deref()) {
            w.actor_mut(t).facing = d;
        }
        Ok(())
    });
    api!(lua, world, "face_player", |w, (Who(who),): (Who,)| {
        if let Some(t) = w.target(who.as_deref()) {
            let (px, py) = w.player_tile();
            let a = w.actor_mut(t);
            let dx = px - a.x;
            let dy = py - a.y;
            if dx != 0 || dy != 0 {
                a.facing = if dx.abs() > dy.abs() {
                    if dx > 0 {
                        Dir::Right
                    } else {
                        Dir::Left
                    }
                } else if dy > 0 {
                    Dir::Down
                } else {
                    Dir::Up
                };
            }
        }
        Ok(())
    });
    api!(lua, world, "__warp", |w, (map, x, y, dir): (Option<String>, Option<f64>, Option<f64>, Option<String>)| {
        let proj = w.proj.clone();
        let idx = match map.as_deref() {
            None | Some("") => w.map,
            Some(name) => match proj.map_index(name) {
                Some(i) => i,
                None => return Err(mlua::Error::runtime(format!("warp(): there is no map called \"{name}\""))),
            },
        };
        let m = &proj.maps[idx];
        let (dx, dy) = if idx == proj.map_index(&proj.settings.start_map).unwrap_or(usize::MAX) {
            (proj.settings.start_x, proj.settings.start_y)
        } else {
            (m.w as i32 / 2, m.h as i32 / 2)
        };
        let x = x.map(|v| v.round() as i32).unwrap_or(dx);
        let y = y.map(|v| v.round() as i32).unwrap_or(dy);
        let facing = dir.as_deref().and_then(Dir::parse);
        w.warp = Some(Warp { map: idx, x, y, facing, phase: 0 });
        w.wait_req = Wait::Warp;
        Ok(true)
    });
    api!(lua, world, "__teleport", |w, (x, y, Who(who)): (f64, f64, Who)| {
        if let Some(t) = w.target(who.as_deref()) {
            let a = w.actor_mut(t);
            a.path.clear();
            a.place(x.round() as i32, y.round() as i32);
            if t == Target::Player {
                w.snap_camera();
            }
        }
        Ok(())
    });
    api!(lua, world, "pos", |w, (Who(who),): (Who,)| {
        match w.target(who.as_deref()) {
            Some(Target::Player) => Ok(w.player_tile()),
            Some(t) => {
                let a = w.actor(t);
                Ok((a.x, a.y))
            }
            None => Ok((0, 0)),
        }
    });
    api!(lua, world, "hide", |w, (Who(who),): (Who,)| {
        if let Some(t) = w.target(who.as_deref()) {
            w.actor_mut(t).visible = false;
        }
        Ok(())
    });
    api!(lua, world, "show", |w, (Who(who),): (Who,)| {
        let t = match who.as_deref() {
            Some(n) if !n.eq_ignore_ascii_case("player") && !n.starts_with('#') => w.actors.iter().position(|a| a.obj.name == n).map(Target::Actor),
            _ => w.target(who.as_deref()),
        };
        if let Some(t) = t {
            w.actor_mut(t).visible = true;
        }
        Ok(())
    });
    api!(lua, world, "__hop", |w, (Who(who),): (Who,)| {
        if let Some(t) = w.target(who.as_deref()) {
            w.actor_mut(t).hop = 0.3;
            w.sound("jump");
            w.wait_req = Wait::Time(0.3);
            return Ok(true);
        }
        Ok(false)
    });
    api!(lua, world, "__jump", |w, dir: Option<String>| {
        let d = match dir.as_deref() {
            Some(s) => Some(Dir::parse(s).ok_or_else(|| mlua::Error::runtime(format!("jump(): \"{s}\" is not a direction")))?),
            None => None,
        };
        let d = d.or(w.held);
        w.start_jump(d);
        w.wait_req = Wait::Time(0.5);
        Ok(true)
    });
    api!(lua, world, "enemies_left", |w, (): ()| { Ok(w.enemies_left()) });
    // ---------------- The player's moves (Player script) ----------------
    api!(lua, world, "in_front", |w, (): ()| {
        let i = w.in_front();
        let kind = i.map(|i| w.front_kind(i)).unwrap_or("");
        Ok(if kind.is_empty() { (None, None) } else { (Some(kind.to_string()), i.map(|i| w.actors[i].obj.name.clone())) })
    });
    api!(lua, world, "carrying", |w, (): ()| { Ok(w.combat.carry.is_some()) });
    api!(lua, world, "lift", |w, (): ()| {
        match w.in_front() {
            Some(i) if w.actors[i].obj.behavior == "pot" => {
                w.lift(i);
                Ok(true)
            }
            _ => Ok(false),
        }
    });
    api!(lua, world, "throw", |w, (): ()| {
        w.throw_carried();
        Ok(())
    });
    api!(lua, world, "use", |w, (): ()| {
        w.combat.hooks.push(combat::Hook::Use);
        Ok(())
    });
    api!(lua, world, "swing", |w, (power, style): (Value, Option<String>)| {
        // swing()  swing(3)  swing("spin")  swing(3, "spin")
        let (power, style) = match power {
            Value::String(s) => (None, Some(s.to_str().map(|s| s.to_string()).unwrap_or_default())),
            Value::Integer(n) => (Some(n as i32), style),
            Value::Number(n) => (Some(n.round() as i32), style),
            _ => (None, style),
        };
        let style = match style {
            Some(s) => Some(crate::anim::Swing::parse(&s).ok_or_else(|| mlua::Error::runtime(format!("swing(): there is no \"{s}\". Try: slash, stab, chop, spin, throw")))?),
            None => None,
        };
        let n = power.unwrap_or_else(|| w.sword_power());
        w.start_swing(n, style);
        Ok(())
    });

    // ---------------- Monsters, pots, bushes, shutter doors ----------------
    api!(lua, world, "sees_player", |w, tiles: Option<f64>| {
        let i = me(&w, "sees_player")?;
        Ok(w.sees_player(i, px(tiles, 5.0)))
    });
    api!(lua, world, "chase", |w, (speed, wobble): (Option<f64>, Option<f64>)| {
        let i = monster(&w, "chase")?;
        w.chase(i, px(speed, 2.0), wobble.unwrap_or(0.0) as f32);
        Ok(())
    });
    api!(lua, world, "wander", |w, speed: Option<f64>| {
        let i = monster(&w, "wander")?;
        w.wander(i, px(speed, 1.0));
        Ok(())
    });
    api!(lua, world, "stay", |w, (): ()| {
        let i = monster(&w, "stay")?;
        w.stay(i);
        Ok(())
    });
    api!(lua, world, "fly", |w, on: Option<bool>| {
        let i = monster(&w, "fly")?;
        w.actors[i].flying = on.unwrap_or(true);
        Ok(())
    });
    api!(lua, world, "circle_home", |w, speed: Option<f64>| {
        let i = monster(&w, "circle_home")?;
        w.circle_home(i, px(speed, 1.0));
        Ok(())
    });
    api!(lua, world, "lined_up", |w, (): ()| {
        let i = me(&w, "lined_up")?;
        Ok(w.lined_up(i))
    });
    api!(lua, world, "hit_wall", |w, (): ()| {
        let i = monster(&w, "hit_wall")?;
        Ok(w.actors[i].bumped)
    });
    api!(lua, world, "shoot", |w, (dir, strength, pic): (Option<String>, Option<f64>, Option<String>)| {
        let aim = dir.as_deref() == Some("player");
        let d = match dir.as_deref() {
            None | Some("") | Some("player") => None,
            Some(s) => Some(Dir::parse(s).ok_or_else(|| mlua::Error::runtime(format!("shoot(): \"{s}\" is not a direction. Use \"up\", \"down\", \"left\", \"right\" or \"player\".")))?),
        };
        if w.owner_actor().is_none() && (w.owner.key == "player" || w.owner.key.starts_with("item:")) {
            // In an item or the player's script it is the player who throws.
            let (power, dir) = (strength.unwrap_or(1.0).round().max(1.0) as i32, d.unwrap_or(w.player.facing));
            let pic = pic.unwrap_or_else(|| w.owner.key.strip_prefix("item:").unwrap_or("").to_string());
            w.throw(power, dir, crate::anim::Pace::Normal, &pic);
            return Ok(());
        }
        let i = me(&w, "shoot")?;
        w.shoot(i, strength.unwrap_or(1.0).round().max(1.0) as i32, d, aim, pic.as_deref().unwrap_or(""));
        Ok(())
    });
    // hurt_player(2)   hurt_player(2, { poison: 4 })
    api!(lua, world, "hurt_player", |w, (n, effect): (Option<f64>, Value)| {
        let i = me(&w, "hurt_player")?;
        let effect = match effect {
            Value::String(s) => s.to_string_lossy(),
            Value::Table(t) => crate::cards::effects_text(&t.pairs::<String, f64>().flatten().collect::<Vec<_>>()),
            _ => String::new(),
        };
        w.hurt_player_by(i, n.unwrap_or(1.0).round() as i32, &effect);
        Ok(())
    });
    api!(lua, world, "lose_health", |w, n: Option<f64>| {
        let i = me(&w, "lose_health")?;
        w.lose_health(i, n.unwrap_or(1.0).round() as i32);
        Ok(())
    });
    api!(lua, world, "my_health", |w, (): ()| {
        let i = me(&w, "my_health")?;
        Ok(w.actors[i].hp)
    });
    api!(lua, world, "set_health", |w, n: f64| {
        let i = me(&w, "set_health")?;
        let n = (n.round() as i32).max(1);
        (w.actors[i].hp, w.actors[i].max_hp) = (n, n);
        Ok(())
    });
    api!(lua, world, "drop", |w, (what, more, x, y): (Option<String>, Value, Option<f32>, Option<f32>)| {
        let n = match &more {
            Value::Integer(n) => *n,
            Value::Number(n) => n.round() as i64,
            _ => 1,
        };
        if let (Some(x), Some(y)) = (x, y) {
            w.drop_sky(x, y, what.as_deref().unwrap_or("Heart"), n);
            return Ok(());
        }
        let i = me(&w, "drop")?;
        match what.as_deref().unwrap_or("Sometimes a heart or gold") {
            "Sometimes a heart or gold" => {
                let r = rand_f(&mut w);
                w.drop_loot(i, if r < 0.28 { "Heart" } else if r < 0.55 { "Gold" } else { "" }, 1);
            }
            "Nothing" => {}
            // (how old scripts said it)
            "Item" => {
                if let Value::String(s) = &more {
                    w.drop_loot(i, &s.to_string_lossy(), 1);
                }
            }
            what => w.drop_loot(i, what, n),
        }
        Ok(())
    });
    api!(lua, world, "smash", |w, (): ()| {
        let i = me(&w, "smash")?;
        w.smash(i);
        Ok(())
    });
    api!(lua, world, "stay_defeated", |w, (): ()| {
        let i = me(&w, "stay_defeated")?;
        let m = combat::defeat_mark(&w.cur_map().name, w.actors[i].obj.id);
        w.marks.insert(m);
        Ok(())
    });
    api!(lua, world, "monsters_in_room", |w, (): ()| {
        // The room of the object, or the player's room for other scripts.
        let room = match w.owner_actor() {
            Some(i) => w.room_at(w.actors[i].obj.x, w.actors[i].obj.y),
            None => w.player_room(),
        };
        Ok(w.monsters_in(room))
    });
    api!(lua, world, "player_in_room", |w, (): ()| {
        let i = me(&w, "player_in_room")?;
        Ok(w.player_in_room(i))
    });
    api!(lua, world, "open_door", |w, (): ()| {
        let i = me(&w, "open_door")?;
        w.set_door(i, false);
        Ok(())
    });
    api!(lua, world, "close_door", |w, (): ()| {
        let i = me(&w, "close_door")?;
        w.set_door(i, true);
        Ok(())
    });
    api!(lua, world, "height_at", |w, (x, y): (f64, f64)| { Ok(w.cur_map().level(x.round() as i32, y.round() as i32)) });
    // speed(3)  speed(8, "player")  speed(8, "player", 10)   the last number: only for 10 seconds
    api!(lua, world, "speed", |w, (s, who, secs): (Option<f64>, Value, Option<f64>)| {
        let (who, secs) = match who {
            Value::String(n) => (Some(n.to_string_lossy()), secs),
            Value::Table(t) => (t.raw_get::<Option<String>>("__ref")?, secs),
            Value::Integer(n) => (None, Some(n as f64)),
            Value::Number(n) => (None, Some(n)),
            _ => (None, secs),
        };
        let s = s.unwrap_or(0.0);
        match w.target(who.as_deref()) {
            Some(Target::Player) if secs.is_some() => w.hurry = ((s as f32).clamp(1.0, 20.0), secs.unwrap_or(0.0) as f32),
            Some(Target::Player) if s <= 0.0 => {
                w.vars.remove("walk_speed");
                w.hurry.1 = 0.0;
            }
            Some(Target::Player) => {
                w.vars.insert("walk_speed".into(), Var::Num(s));
            }
            Some(t) => w.actor_mut(t).speed = (s as f32).clamp(0.5, 30.0),
            None => {}
        }
        Ok(())
    });
    api!(lua, world, "exists", |w, name: String| { Ok(w.actors.iter().any(|a| a.obj.name == name && a.visible)) });

    // ---------------- Effects ----------------
    api!(lua, world, "__wait", |w, sec: f64| {
        w.wait_req = Wait::Time(sec.max(0.0) as f32);
        Ok(())
    });
    api!(lua, world, "__fade", |w, (target, sec): (f64, f64)| {
        w.fade_target = target.clamp(0.0, 1.0) as f32;
        w.fade_speed = 1.0 / (sec.max(0.05) as f32);
        w.wait_req = Wait::Fade;
        Ok(())
    });
    api!(lua, world, "shake", |w, sec: Option<f64>| {
        w.shake = sec.unwrap_or(0.4) as f32;
        Ok(())
    });
    api!(lua, world, "frame", |w, (n, Who(who)): (f64, Who)| {
        if let Some(t) = w.target(who.as_deref()) {
            w.actor_mut(t).frame = Some((n.round() as i64 - 1).max(0) as usize);
        }
        Ok(())
    });
    api!(lua, world, "sprite", |w, (name, Who(who)): (String, Who)| {
        let idx = w.proj.sprite_index(&name);
        if idx.is_none() {
            return Err(mlua::Error::runtime(format!("sprite(): there is no sprite called \"{name}\"")));
        }
        if let Some(t) = w.target(who.as_deref()) {
            let a = w.actor_mut(t);
            a.sprite = idx;
            a.frame = None;
        }
        Ok(())
    });

    // ---------------- Sound ----------------
    api!(lua, world, "sound", |w, name: String| {
        if !crate::audio::SFX_NAMES.contains(&name.as_str()) {
            return Err(mlua::Error::runtime(format!(
                "sound(): unknown sound \"{name}\". Try: {}",
                crate::audio::SFX_NAMES.join(", ")
            )));
        }
        w.sound(&name);
        Ok(())
    });
    api!(lua, world, "music", |w, name: Option<String>| {
        let name = name.unwrap_or_default();
        if !name.is_empty() && w.proj.song_index(&name).is_none() {
            return Err(mlua::Error::runtime(format!("music(): there is no song called \"{name}\"")));
        }
        w.music_req = Some(name);
        Ok(())
    });
    api!(lua, world, "stop_music", |w, (): ()| {
        w.music_req = Some(String::new());
        Ok(())
    });

    // ---------------- Player ----------------
    api!(lua, world, "heal", |w, n: Option<f64>| {
        let v = match n {
            Some(n) => w.hp + n.round() as i32,
            None => w.most_hp(),
        };
        w.set_hp(v);
        Ok(())
    });
    api!(lua, world, "damage", |w, n: Option<f64>| {
        let n = n.unwrap_or(1.0).round() as i32;
        let v = w.hp - n;
        w.number(Target::Player, n, false);
        w.sound("hurt");
        w.shake = 0.2;
        w.set_hp(v);
        Ok(())
    });
    api!(lua, world, "hp", |w, (): ()| { Ok(w.hp) });
    api!(lua, world, "max_hp", |w, (): ()| { Ok(w.most_hp()) });
    api!(lua, world, "set_max_hp", |w, n: f64| {
        w.max_hp = (n.round() as i32).max(1);
        let hp = w.hp;
        w.set_hp(hp);
        Ok(())
    });

    // ---------------- Random ----------------
    api!(lua, world, "random", |w, (a, b): (Option<f64>, Option<f64>)| {
        let (lo, hi) = match (a, b) {
            (Some(a), Some(b)) => (a.round() as i64, b.round() as i64),
            (Some(a), None) => (1, a.round() as i64),
            _ => (1, 100),
        };
        let (lo, hi) = if lo <= hi { (lo, hi) } else { (hi, lo) };
        let r = rand_f(&mut w);
        Ok(lo + ((r as f64 * (hi - lo + 1) as f64) as i64).min(hi - lo))
    });
    api!(lua, world, "chance", |w, pct: f64| { Ok((rand_f(&mut w) as f64) * 100.0 < pct) });

    // ---------------- Game ----------------
    api!(lua, world, "__the_end", |w, text: String| {
        w.ended = Some((text, 0.0));
        w.dialog = None;
        w.wait_req = Wait::Forever;
        w.music_req = None;
        Ok(())
    });
    api!(lua, world, "print", |w, args: Variadic<Value>| {
        let parts: Vec<String> = args.iter().map(value_to_string).collect();
        w.log(parts.join(" "));
        Ok(())
    });
    api!(lua, world, "time", |w, (): ()| { Ok(w.time) });
    api!(lua, world, "map_name", |w, (): ()| { Ok(w.cur_map().name.clone()) });
    api!(lua, world, "save_game", |w, (): ()| {
        w.save_req = true;
        Ok(())
    });
    // ---------------- Events ----------------
    api!(lua, world, "fire", |w, name: String| {
        w.fire_event(&name);
        Ok(())
    });
    api!(lua, world, "unfire", |w, name: String| {
        w.unfire_event(&name);
        Ok(())
    });
    api!(lua, world, "happened", |w, name: String| { Ok(w.events.contains(name.trim())) });

    // ---------------- Spots ----------------
    api!(lua, world, "spot", |w, name: String| {
        match w.cur_map().spot(&name) {
            Some(s) => Ok((s.x, s.y)),
            None => Err(mlua::Error::runtime(format!(
                "there is no spot called \"{name}\" on this map (add one with the Spots tool in the Map tab)"
            ))),
        }
    });
    api!(lua, world, "__spot_on", |w, (map, name): (Option<String>, String)| {
        let proj = w.proj.clone();
        let m = match map.as_deref() {
            None | Some("") => w.map,
            Some(n) => proj.map_index(n).ok_or_else(|| mlua::Error::runtime(format!("warp(): there is no map called \"{n}\"")))?,
        };
        match proj.maps[m].spot(&name) {
            Some(s) => Ok((s.x, s.y)),
            None => Err(mlua::Error::runtime(format!("there is no spot called \"{name}\" on the map {}", proj.maps[m].name))),
        }
    });

    // ---------------- Camera & scenes ----------------
    api!(lua, world, "__camera_to", |w, (x, y, sec): (f64, f64, Option<f64>)| {
        let to = w.cam_centered(x as f32, y as f32);
        let secs = sec.unwrap_or(1.0).max(0.0) as f32;
        if secs <= 0.0 || to == w.cam {
            w.cam = to;
            w.cam_ctl = Some(CamCtl::Hold(to));
            return Ok(false);
        }
        w.cam_ctl = Some(CamCtl::Pan { from: w.cam, to, t: 0.0, dur: secs, release: false });
        w.wait_req = Wait::Camera;
        Ok(true)
    });
    api!(lua, world, "camera_follow", |w, (Who(who),): (Who,)| {
        match who.as_deref() {
            None | Some("") => w.release_camera(0.4),
            Some(n) if n.eq_ignore_ascii_case("player") => w.release_camera(0.4),
            Some(n) => {
                if let Some(t) = w.target(Some(n)) {
                    w.cam_ctl = Some(CamCtl::Follow(t));
                }
            }
        }
        Ok(())
    });
    api!(lua, world, "__title_card", |w, (text, sec): (String, f64)| {
        w.card = Some((text, 0.0, (sec as f32).max(0.3)));
        w.wait_req = Wait::Card;
        Ok(())
    });
    api!(lua, world, "movie_bars", |w, on: Option<bool>| {
        w.bars_target = if on.unwrap_or(true) { 1.0 } else { 0.0 };
        Ok(())
    });
    api!(lua, world, "__scene_start", |w, (map, hide, bars, cx, cy, place, px, py, face): (String, bool, bool, f64, f64, bool, i64, i64, String)| {
        let proj = w.proj.clone();
        let stage = if map.is_empty() {
            w.map
        } else {
            proj.map_index(&map).ok_or_else(|| mlua::Error::runtime(format!("the scene's map \"{map}\" doesn't exist any more")))?
        };
        w.in_scene = true;
        w.bars_target = if bars { 1.0 } else { 0.0 };
        w.dialog = None;
        let facing = Dir::parse(&face).unwrap_or(Dir::Down);
        let pending = ScenePending { hide, cam: (cx as f32, cy as f32), place: if place { Some((px as i32, py as i32, facing)) } else { None } };
        if stage != w.map {
            let (tx, ty) = w.player_tile();
            w.scene_ret = Some((w.map, tx, ty, w.player.facing));
            let (wx, wy) = if place { (px as i32, py as i32) } else { (proj.maps[stage].w as i32 / 2, proj.maps[stage].h as i32 / 2) };
            w.scene_pending = Some(pending);
            w.warp = Some(Warp { map: stage, x: wx, y: wy, facing: Some(facing), phase: 0 });
            w.wait_req = Wait::Warp;
            return Ok(true);
        }
        w.scene_ret = None;
        w.apply_scene_setup(&pending);
        Ok(false)
    });
    api!(lua, world, "__scene_finish", |w, back: bool| {
        w.in_scene = false;
        w.bars_target = 0.0;
        w.player.visible = true;
        w.player.ghost = false;
        w.card = None;
        let ret = w.scene_ret.take();
        if let (true, Some((m, x, y, d))) = (back, ret) {
            w.warp = Some(Warp { map: m, x, y, facing: Some(d), phase: 0 });
            w.wait_req = Wait::Warp;
            return Ok(true);
        }
        w.release_camera(0.5);
        Ok(false)
    });

    // ---------------- Screens ----------------
    api!(lua, world, "__open_screen", |w, name: String| {
        let Some(i) = w.proj.screen_index(&name) else {
            return Err(mlua::Error::runtime(format!("there is no screen called \"{name}\" (make it in the Screens tab)")));
        };
        let sid = w.open_screen(i);
        if sid == 0 {
            return Ok(false);
        }
        w.sound("select");
        w.wait_req = Wait::Screen(sid);
        Ok(true)
    });
    api!(lua, world, "close_screen", |w, name: Option<String>| {
        match name {
            Some(n) => {
                if let Some(i) = w.proj.screen_index(&n) {
                    w.screens.retain(|s| s.idx != i);
                    if w.hud == Some(i) {
                        w.hud = None;
                    }
                }
            }
            None => {
                w.screens.pop();
            }
        }
        Ok(())
    });
    api!(lua, world, "screen_open", |w, name: String| {
        let i = w.proj.screen_index(&name);
        Ok(i.is_some() && (w.screens.iter().any(|s| Some(s.idx) == i) || w.hud == i))
    });
    api!(lua, world, "show_hud", |w, name: String| {
        match w.proj.screen_index(&name) {
            Some(i) => {
                w.hud = Some(i);
                Ok(())
            }
            None => Err(mlua::Error::runtime(format!("there is no screen called \"{name}\""))),
        }
    });
    api!(lua, world, "hide_hud", |w, (): ()| {
        w.hud = None;
        Ok(())
    });
    api!(lua, world, "ui_text", |w, (screen, part, text): (String, String, Value)| {
        let Some(i) = w.proj.screen_index(&screen) else {
            return Err(mlua::Error::runtime(format!("game.text(): there is no screen called \"{screen}\"")));
        };
        let id = w.proj.screens[i].elems.iter().find(|e| e.name.eq_ignore_ascii_case(part.trim())).map(|e| e.id);
        let Some(id) = id else {
            return Err(mlua::Error::runtime(format!("game.text(): the screen \"{screen}\" has no part named \"{part}\" (give it a name in the Screens tab)")));
        };
        match text {
            Value::Nil => {
                if let Some(m) = w.ui_text.get_mut(&i) {
                    m.remove(&id);
                }
            }
            v => {
                w.ui_text.entry(i).or_default().insert(id, value_to_string(&v));
            }
        }
        Ok(())
    });
    api!(lua, world, "to_title", |w, (): ()| {
        w.title_req = true;
        w.wait_req = Wait::Forever;
        Ok(())
    });

    api!(lua, world, "camera", |w, mode: String| {
        w.camera_mode = if mode.to_lowercase().starts_with('f') { CameraMode::Follow } else { CameraMode::Screen };
        w.snap_camera();
        Ok(())
    });
    Ok(())
}

pub fn value_to_string(v: &Value) -> String {
    match v {
        Value::Nil => "nil".into(),
        Value::Boolean(b) => b.to_string(),
        Value::Integer(i) => i.to_string(),
        Value::Number(n) => {
            if n.fract() == 0.0 {
                format!("{}", *n as i64)
            } else {
                format!("{n}")
            }
        }
        Value::String(s) => s.to_str().map(|s| s.to_string()).unwrap_or_default(),
        Value::Table(_) => "(table)".into(),
        Value::Function(_) => "(function)".into(),
        _ => "(value)".into(),
    }
}

/// A Lua script without any function is the inside of `func`.
fn plain_lua(code: &str, func: &str) -> String {
    let body = |l: &str| l.split("--").next().unwrap_or("").trim().to_string();
    if code.lines().all(|l| body(l).is_empty()) || code.lines().any(|l| body(l).split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == "function")) {
        return code.to_string();
    }
    format!("function {func}() {}\nend", code.trim_end())
}

fn args(v: impl IntoIterator<Item = Value>) -> MultiValue {
    v.into_iter().collect()
}

impl ScriptHost {
    pub fn new(world: Rc<RefCell<World>>) -> ScriptHost {
        let lua = Lua::new_with(
            StdLib::COROUTINE | StdLib::TABLE | StdLib::STRING | StdLib::MATH | StdLib::UTF8,
            LuaOptions::default(),
        )
        .unwrap_or_else(|_| Lua::new());
        let later = Laters::default();
        let setup = || -> mlua::Result<()> {
            register(&lua, &world, &later)?;
            lua.load(PRELUDE).set_name("prelude").exec()?;
            lua.load(js::RUNTIME).set_name("runtime").exec()
        };
        if let Err(e) = setup() {
            world.borrow_mut().error(format!("Script setup failed: {e}"));
        }
        let action_api = ACTION_API.iter().filter_map(|n| lua.globals().raw_get::<Function>(*n).ok().map(|f| (*n, f))).collect();
        let shared = || -> mlua::Result<Table> {
            let t = lua.create_table()?;
            let meta = lua.create_table()?;
            meta.set("__index", lua.globals())?;
            t.set_metatable(Some(meta));
            lua.globals().set("__shared", t.clone())?;
            Ok(t)
        };
        let shared = shared().unwrap_or_else(|_| lua.globals());
        let mut host = ScriptHost { lua, world, cos: vec![], envs: vec![], map_env: None, player_env: None, action_api, shared, items: Default::default(), ui: Default::default(), later };
        let game_script = host.world.borrow().proj.game_script.clone();
        host.report(host.load("Game script", &game_script, Mode::Plain("start_game"), None));
        host.compile_story();
        host.load_player();
        host
    }

    /// Show a mistake. True = there was none.
    fn report<T>(&self, r: mlua::Result<T>) -> bool {
        if let Err(e) = &r {
            self.world.borrow_mut().error(friendly_error(e));
        }
        r.is_ok()
    }

    /// Read a script: its functions end up in `env` (None = every script can use them).
    fn load(&self, name: &str, src: &str, mode: Mode, env: Option<&Table>) -> mlua::Result<()> {
        if src.trim().is_empty() {
            return Ok(());
        }
        let env = env.cloned().unwrap_or_else(|| self.shared.clone());
        match js::compile(src, mode) {
            Ok(c) => {
                js::remember_lines(name, c.lines);
                self.lua.load(&c.lua).set_name(name).set_environment(env.clone()).exec()?;
                // the engine looks for touch_player, scripts say touchPlayer
                for f in &c.functions {
                    let old = snake(f);
                    if old != *f {
                        if let Some(v) = env.raw_get::<Option<Function>>(f.as_str())? {
                            env.raw_set(old, v)?;
                        }
                    }
                }
                Ok(())
            }
            // a script of an old project
            Err(_) if js::looks_old(src) && lua_ok(src) => {
                js::remember_lines(name, vec![]);
                let code = if let Mode::Plain(f) = mode { plain_lua(src, f) } else { src.to_string() };
                self.lua.load(code).set_name(name).set_environment(env).exec()
            }
            Err(e) => Err(mlua::Error::runtime(format!("{name}, line {}: {}", e.line, e.msg))),
        }
    }

    /// Lines to run once, as a function.
    fn lines(&self, name: &str, src: &str) -> mlua::Result<Function> {
        match js::compile(src, Mode::Lines) {
            Ok(c) => {
                js::remember_lines(name, c.lines);
                self.lua.load(&c.lua).set_name(name).set_environment(self.shared.clone()).into_function()
            }
            Err(_) if lua_ok(src) => {
                js::remember_lines(name, vec![]);
                self.lua.load(src).set_name(name).set_environment(self.shared.clone()).into_function()
            }
            Err(e) => Err(mlua::Error::runtime(format!("{name}, line {}: {}", e.line, e.msg))),
        }
    }

    /// An environment of its own for a script: what it doesn't have comes from the Game script.
    fn new_env(&self) -> mlua::Result<Table> {
        let env = self.lua.create_table()?;
        let meta = self.lua.create_table()?;
        meta.set("__index", self.shared.clone())?;
        env.set_metatable(Some(meta));
        Ok(env)
    }

    /// An environment for the action parts: the ready-made code, then your own code on
    /// top of it. What your code doesn't have (or if it has a mistake) keeps working.
    fn layer(&self, env: &Table, name: &str, ready: &str, own: &str, plain: &str) -> mlua::Result<()> {
        for (n, f) in &self.action_api {
            env.raw_set(*n, f)?;
        }
        // Engine words in the ready-made code always mean the engine's.
        if let Ok(c) = js::compile(ready, Mode::Script) {
            for (word, _) in &c.free {
                for w in [word.clone(), snake(word)] {
                    if let Ok(Value::Function(f)) = self.lua.globals().get::<Value>(w.as_str()) {
                        env.raw_set(w, f)?;
                    }
                }
            }
        }
        self.load(&format!("{name}, ready-made code"), ready, Mode::Script, Some(env))?;
        self.report(self.load(name, own, Mode::Plain(plain), Some(env)));
        Ok(())
    }

    /// `{ poison: 4 }` from "poison 4".
    pub fn effects(&self, text: &str) -> Value {
        let all: Vec<(String, Value)> = crate::cards::parse_effects(text).into_iter().map(|(n, s)| (n, num_value(s))).collect();
        if all.is_empty() {
            return Value::Nil;
        }
        self.object(all).map(Value::Table).unwrap_or(Value::Nil)
    }
    /// { name: value, ... } for a script.
    fn object(&self, v: Vec<(String, Value)>) -> mlua::Result<Table> {
        let mut flat = vec![];
        for (k, x) in v {
            flat.push(Value::String(self.lua.create_string(k)?));
            flat.push(x);
        }
        self.lua.globals().get::<Function>("__obj")?.call(args(flat))
    }

    /// The Player script: what the buttons do.
    fn load_player(&mut self) {
        let proj = self.world.borrow().proj.clone();
        self.world.borrow_mut().owner = Self::player_owner();
        let s = &proj.settings;
        let build = || -> mlua::Result<Table> {
            let env = self.new_env()?;
            let p = self.lua.create_table()?;
            p.set("sword", s.can_attack)?;
            p.set("jump", s.can_jump)?;
            for k in ["sword_item", "swordItem"] {
                p.set(k, s.attack_item.trim())?;
            }
            for k in ["jump_item", "jumpItem"] {
                p.set(k, s.jump_item.trim())?;
            }
            env.set("p", p.clone())?;
            env.set("settings", p)?;
            self.layer(&env, "Player script", crate::actions::PLAYER, &proj.player_script, "press_f")?;
            Ok(env)
        };
        match build() {
            Ok(env) => self.player_env = Some(env),
            Err(e) => self.world.borrow_mut().error(friendly_error(&e)),
        }
    }

    fn player_owner() -> Owner {
        Owner { key: "player".into(), ..Default::default() }
    }

    /// The script of an item: the ready-made code for its kind, its own code on top.
    fn item_env(&mut self, name: &str) -> Option<(Table, crate::items::Item)> {
        let proj = self.world.borrow().proj.clone();
        let item = crate::items::find(&proj, name).cloned().unwrap_or_else(|| crate::items::Item { name: name.trim().to_string(), ..Default::default() });
        let key = item.name.to_lowercase();
        if let Some(e) = self.items.get(&key) {
            return Some((e.clone(), item));
        }
        let build = || -> mlua::Result<Table> {
            let env = self.new_env()?;
            let text = |s: &str| -> mlua::Result<Value> { Ok(Value::String(self.lua.create_string(s)?)) };
            let num = |n: i32| Value::Integer(n as _);
            let it = self.object(vec![
                ("name".into(), text(&item.name)?),
                ("type".into(), text(crate::cards::kind_word(item.kind))?),
                ("text".into(), text(&item.about())?),
                ("power".into(), num(item.power)),
                ("damage".into(), num(item.damage())),
                ("heals".into(), num(item.power)),
                ("armor".into(), num(item.power)),
                ("price".into(), num(item.price as i32)),
                ("effect".into(), self.effects(&item.effect)),
            ])?;
            env.set("item", self.lua.globals().get::<Function>("__item_object")?.call::<Table>(it)?)?;
            env.set("about", item.about())?;
            env.set("power", item.power)?;
            self.world.borrow_mut().owner = Owner { key: format!("item:{}", item.name), ..Default::default() };
            self.layer(&env, &item.name, item.ready(), &item.script, item.plain())?;
            Ok(env)
        };
        match build() {
            Ok(env) => {
                self.items.insert(key, env.clone());
                Some((env, item))
            }
            Err(e) => {
                self.world.borrow_mut().error(friendly_error(&e));
                None
            }
        }
    }

    /// Run got(), interact() or hit(target) of an item. `on`: the thing that was hit; functions
    /// without a name are about it. Without it they are about the player.
    pub fn run_item(&mut self, name: &str, func: &str, on: Option<usize>) {
        let Some((env, item)) = self.item_env(name) else { return };
        let get = |n: &str| env.raw_get::<Option<Function>>(n).ok().flatten();
        // (interact() was called used() before)
        let f = if func == "interact" { get("used").or_else(|| get(func)) } else { get(func) };
        if let Some(f) = f {
            let gen = self.world.borrow().gen;
            let owner = Owner { actor: on, gen, key: format!("item:{}", item.name), name: String::new() };
            let arg = on.map(|i| self.thing(i)).unwrap_or(Value::Nil);
            // The player can go on while an item works (a spell of 5 seconds), but not start it twice.
            let label = format!("{} {func}()", item.name);
            if func == "interact" && self.cos.iter().any(|c| !c.done && c.gen == gen && c.label == label) {
                return;
            }
            self.spawn_with(f, owner, func == "got", label, args([arg]), None);
        }
    }

    /// Object i as scripts see it.
    fn thing(&self, i: usize) -> Value {
        let r = self.world.borrow().make_ref(i);
        self.lua.globals().get::<Function>("__thing").and_then(|f| f.call(r)).unwrap_or(Value::Nil)
    }

    /// update(dt) of the items the player wears (or carries, when they can't be worn).
    pub fn items_update(&mut self, dt: f32) {
        let with: Vec<String> = {
            let w = self.world.borrow();
            let on = |i: &&crate::items::Item| !i.script.trim().is_empty() && (!i.kind.worn() || w.wearing(&i.name));
            w.inventory.iter().filter_map(|s| crate::items::find(&w.proj, &s.name)).filter(on).map(|i| i.name.clone()).collect()
        };
        for name in with {
            let Some((env, _)) = self.item_env(&name) else { continue };
            let Ok(Some(f)) = env.raw_get::<Option<Function>>("update") else { continue };
            self.world.borrow_mut().owner = Owner { key: format!("item:{name}"), ..Default::default() };
            if !self.report(f.call::<()>(dt)) {
                let _ = env.raw_set("update", Value::Nil);
            }
        }
    }

    /// Run a function of the Player script, if it has it.
    pub fn run_player(&mut self, name: &str, a: Value, b: Value) {
        let f = self.player_env.as_ref().and_then(|e| e.raw_get::<Option<Function>>(name).ok().flatten());
        if let Some(f) = f {
            self.spawn_with(f, Self::player_owner(), false, format!("Player {}()", camel(name)), args([a, b]), None);
        }
    }

    /// update(dt) in the Player script (optional).
    pub fn player_update(&mut self, dt: f32) {
        let Some(env) = self.player_env.clone() else { return };
        let Ok(Some(f)) = env.raw_get::<Option<Function>>("update") else { return };
        self.world.borrow_mut().owner = Self::player_owner();
        if let Err(e) = f.call::<()>(dt) {
            self.world.borrow_mut().error(friendly_error(&e));
            let _ = env.raw_set("update", Value::Nil);
        }
    }

    /// Turn every dialog, scene and screen button into functions.
    fn compile_story(&mut self) {
        let proj = self.world.borrow().proj.clone();
        let g = self.lua.globals();
        // the script makes one function with that name
        let made = |name: String, code: String, func: &str| -> Option<Function> {
            let env = self.new_env().ok()?;
            self.report(self.load(&name, &code, Mode::Script, Some(&env))).then(|| env.raw_get::<Option<Function>>(func).ok().flatten())?
        };
        if let Ok(t) = g.get::<Table>("__dialogs") {
            for d in &proj.dialogs {
                if let Some(f) = made(format!("Dialog \"{}\"", d.name), d.code(), "dialog") {
                    let _ = t.set(d.name.as_str(), f);
                }
            }
        }
        if let Ok(t) = g.get::<Table>("__scenes") {
            for s in &proj.scenes {
                if let Some(f) = made(format!("Scene \"{}\"", s.name), s.code(), "scene") {
                    let _ = t.set(s.name.as_str(), f);
                }
            }
        }
        let mut ui = std::collections::HashMap::new();
        for (si, sc) in proj.screens.iter().enumerate() {
            for e in sc.elems.iter().filter(|e| !e.acts.is_empty()) {
                let code = crate::story::button_code(&e.acts);
                if let Some(f) = made(format!("Screen \"{}\" button {}", sc.name, e.label()), code, "pressed") {
                    ui.insert((si, e.id), f);
                }
            }
        }
        self.ui = ui;
    }

    /// Play a scene as a cutscene (the game's intro).
    /// New game with an opening scene: play it, then run start_game().
    pub fn play_intro(&mut self, name: &str) {
        let code = format!("play_scene({}) if type(start_game) == \"function\" then start_game() end", js::quote(name));
        match self.lua.load(code).set_name("Opening scene").set_environment(self.shared.clone()).into_function() {
            Ok(f) => self.spawn(f, Owner { key: "game".into(), ..Default::default() }, true, "Opening scene".into()),
            Err(e) => self.world.borrow_mut().error(friendly_error(&e)),
        }
    }

    pub fn play_scene_now(&mut self, name: &str) {
        let code = format!("playScene({})", js::text(name));
        self.run_code(&code, &format!("Scene {name}"));
    }

    /// Run some lines as a blocking cutscene.
    pub fn run_code(&mut self, code: &str, label: &str) {
        match self.lines(label, code) {
            Ok(f) => self.spawn(f, Owner { key: "test".into(), ..Default::default() }, true, label.to_string()),
            Err(e) => self.world.borrow_mut().error(friendly_error(&e)),
        }
    }

    /// A button on a screen was chosen.
    pub fn run_ui(&mut self, screen: usize, id: u32) {
        if let Some(f) = self.ui.get(&(screen, id)).cloned() {
            self.spawn(f, Owner { key: format!("screen:{screen}"), ..Default::default() }, true, "Screen button".into());
        }
    }

    /// An event happened: run every on_event(name) on this map and in the game script.
    pub fn on_event(&mut self, name: &str) {
        let arg = match self.lua.create_string(name) {
            Ok(s) => Value::String(s),
            Err(_) => return,
        };
        for i in 0..self.envs.len() {
            if let Some(f) = self.envs[i].as_ref().and_then(|e| e.on_event.clone()) {
                let owner = self.owner_for(i);
                let label = format!("{} onEvent()", owner.name);
                self.spawn_with(f, owner, false, label, args([arg.clone()]), None);
            }
        }
        if let Some(env) = &self.map_env {
            if let Ok(Some(f)) = env.raw_get::<Option<Function>>("on_event") {
                let key = format!("map:{}", self.world.borrow().cur_map().name);
                self.spawn_with(f, Owner { key, ..Default::default() }, false, "map onEvent()".into(), args([arg.clone()]), None);
            }
        }
        if let Ok(Some(f)) = self.shared.raw_get::<Option<Function>>("on_event") {
            self.spawn_with(f, Owner { key: "game".into(), ..Default::default() }, false, "Game onEvent()".into(), args([arg]), None);
        }
    }

    pub fn start_game(&mut self) {
        if let Ok(Some(f)) = self.shared.raw_get::<Option<Function>>("start_game") {
            self.spawn(f, Owner { key: "game".into(), ..Default::default() }, true, "Game script".into());
        }
    }

    fn owner_for(&self, i: usize) -> Owner {
        let w = self.world.borrow();
        let o = &w.actors[i].obj;
        Owner { actor: Some(i), gen: w.gen, key: format!("{}#{}", w.cur_map().name, o.id), name: o.name.clone() }
    }

    /// The settings of a thing for its script, by the names of a card (useUp) and of old scripts (use_up).
    fn params(&self, o: &Object) -> mlua::Result<Vec<(String, Value)>> {
        let g = self.lua.globals();
        let text = |s: &str| -> mlua::Result<Value> { Ok(Value::String(self.lua.create_string(s)?)) };
        let list = |v: Vec<Value>| -> mlua::Result<Value> {
            let n = v.len();
            Ok(Value::Table(g.get::<Function>("__arr")?.call((v, n))?))
        };
        let mut all = vec![];
        for pd in behaviors::get(&o.behavior).params {
            let v = o.params.get(pd.key).map(|s| s.as_str()).unwrap_or(pd.default);
            let val = match pd.kind {
                ParamKind::Lines => list(behaviors::split_lines(v).iter().map(|l| text(l)).collect::<mlua::Result<_>>()?)?,
                ParamKind::Number => num_value(behaviors::parse_num(v)),
                ParamKind::Bool => Value::Boolean(behaviors::parse_bool(v)),
                ParamKind::Dir if v.trim().is_empty() => continue,
                ParamKind::Effect => self.effects(v),
                ParamKind::Drops => {
                    let mut d = vec![];
                    for x in crate::cards::parse_drops(v) {
                        d.push((x.item, list(vec![num_value(x.chance), Value::Integer(x.count as _)])?));
                    }
                    Value::Table(self.object(d)?)
                }
                _ => text(v.trim())?,
            };
            all.push((pd.key.to_string(), val));
        }
        Ok(all)
    }

    fn make_env(&mut self, i: usize, o: &Object, map_name: &str) -> Option<ObjEnv> {
        let action = crate::actions::is_action(&o.behavior);
        let code: String = if action {
            crate::actions::code(&o.behavior, &o.params)
        } else if o.behavior == "custom" {
            o.script.clone()
        } else {
            behaviors::get(&o.behavior).code.to_string()
        };
        if code.trim().is_empty() {
            return None;
        }
        let g = self.lua.globals();
        let build = || -> mlua::Result<Table> {
            let env = self.new_env()?;
            let old = self.lua.create_table()?;
            old.set("name", o.name.clone())?;
            old.set("id", o.id)?;
            env.set("self", old)?;
            let settings = self.lua.create_table()?;
            let me = self.thing(i);
            for (k, v) in self.params(o)? {
                let word = camel(&k);
                if let Some(old) = crate::lua_to_js::RENAMED.iter().find(|r| r.1 == k) {
                    settings.set(old.0, v.clone())?;
                }
                if let Value::Table(me) = &me {
                    me.raw_set(word.clone(), v.clone())?;
                }
                settings.set(word, v.clone())?;
                settings.set(k, v)?;
            }
            env.set("__setting", g.get::<Function>("__bind_setting")?.call::<Function>((me.clone(), settings.clone()))?)?;
            env.set("me", me)?;
            env.set("p", settings.clone())?;
            env.set("settings", settings)?;
            // talk() inside an object's script finds functions written in that script.
            env.set("talk", g.get::<Function>("__bind_env")?.call::<Function>(env.clone())?)?;
            Ok(env)
        };
        let env = match build() {
            Ok(e) => e,
            Err(e) => {
                self.world.borrow_mut().error(format!("{}: {e}", o.name));
                return None;
            }
        };
        let owner = self.owner_for(i);
        self.world.borrow_mut().owner = owner;
        let chunk = format!("{} ({})", o.name, map_name);
        let ran = if action { self.layer(&env, &chunk, &code, &o.script, "interact") } else { self.load(&chunk, &code, Mode::Plain("interact"), Some(&env)) };
        if !self.report(ran) {
            return None;
        }
        // "health: 3" in a script of your own is enough: then it can be hit.
        if o.behavior == "custom" && self.world.borrow().actors[i].max_hp > 0 && matches!(env.raw_get::<Value>("hit"), Ok(Value::Nil)) {
            let _ = g.get::<Function>("__plain_hit").and_then(|f| f.call::<Function>(self.thing(i))).and_then(|f| env.raw_set("hit", f));
        }
        let get = |n: &str| env.raw_get::<Option<Function>>(n).ok().flatten();
        Some(ObjEnv { interact: get("interact"), touch: get("touch"), start: get("start"), update: get("update"), on_event: get("on_event"), env })
    }

    /// Object i gets its script. (New ones can come while the game runs: spawn().)
    fn add_thing(&mut self, i: usize) {
        let (o, map) = {
            let w = self.world.borrow();
            (w.actors[i].obj.clone(), w.cur_map().name.clone())
        };
        let e = self.make_env(i, &o, &map);
        self.envs.push(e);
        let usable = self.has_event(i, "interact") || self.has_event(i, "touch") || !o.fires.trim().is_empty();
        let hittable = self.has_event(i, "hit");
        let mut w = self.world.borrow_mut();
        (w.actors[i].usable, w.actors[i].hittable) = (usable, hittable);
    }
    fn start_thing(&mut self, i: usize) {
        if let Some(f) = self.envs[i].as_ref().and_then(|e| e.start.clone()) {
            let owner = self.owner_for(i);
            let label = format!("{} start()", owner.name);
            self.spawn(f, owner, false, label);
        }
    }

    /// Called after the world loaded a new map.
    pub fn setup_map(&mut self) {
        // Background scripts of the old map stop. A cutscene that warped keeps running.
        self.cos.retain(|c| c.blocking && !c.done);
        for c in &mut self.cos {
            c.owner.actor = None;
        }
        let (n, map_name, map_script) = {
            let w = self.world.borrow();
            (w.actors.len(), w.cur_map().name.clone(), w.cur_map().script.clone())
        };
        self.envs.clear();
        self.map_env = None;
        let _ = self.lua.globals().get::<Function>("__new_map").and_then(|f| f.call::<()>(()));
        (0..n).for_each(|i| self.add_thing(i));
        (0..n).for_each(|i| self.start_thing(i));
        if map_script.trim().is_empty() {
            return;
        }
        if let Ok(env) = self.new_env() {
            let owner = Owner { key: format!("map:{map_name}"), name: String::new(), ..Default::default() };
            self.world.borrow_mut().owner = owner.clone();
            if self.report(self.load(&format!("Map script ({map_name})"), &map_script, Mode::Plain("enter"), Some(&env))) {
                self.map_env = Some(env.clone());
                if let Ok(Some(f)) = env.raw_get::<Option<Function>>("start") {
                    self.spawn(f, owner.clone(), false, format!("{map_name} start()"));
                }
                if let Ok(Some(f)) = env.raw_get::<Option<Function>>("enter") {
                    self.spawn(f, owner, true, format!("{map_name} enter()"));
                }
            }
        }
    }

    /// The player goes to another map: leave() in the script of this one. What takes time
    /// (say, wait) is cut off by the new map.
    pub fn leave_map(&mut self) {
        let Some(f) = self.map_env.as_ref().and_then(|e| e.raw_get::<Option<Function>>("leave").ok().flatten()) else { return };
        let name = self.world.borrow().cur_map().name.clone();
        let owner = Owner { key: format!("map:{name}"), name: String::new(), ..Default::default() };
        self.spawn(f, owner, false, format!("{name} leave()"));
    }

    /// The function `name` that object i's script has.
    fn func(&self, i: usize, name: &str) -> Option<Function> {
        let e = self.envs.get(i)?.as_ref()?;
        match name {
            "interact" => e.interact.clone(),
            "touch" => e.touch.clone(),
            "start" => e.start.clone(),
            _ => e.env.raw_get::<Option<Function>>(name).ok().flatten(),
        }
    }
    pub fn has_event(&self, i: usize, name: &str) -> bool {
        self.func(i, name).is_some()
    }

    /// Like run_event, then fire an event when the script finishes ("" = none).
    pub fn run_event_then(&mut self, i: usize, name: &str, blocking: bool, fire: String) {
        self.run_func(i, name, blocking, Value::Nil, fire);
    }

    pub fn run_event(&mut self, i: usize, name: &str, blocking: bool) {
        self.run_func(i, name, blocking, Value::Nil, String::new());
    }

    /// Something happened to object i in a fight: hit(strength), defeated(), broken()...
    /// The game goes on while it runs.
    pub fn run_hook(&mut self, i: usize, name: &str, arg: Value, fire: String) {
        self.run_func(i, name, false, arg, fire);
    }

    fn run_func(&mut self, i: usize, name: &str, blocking: bool, arg: Value, fire: String) {
        if let Some(f) = self.func(i, name) {
            let owner = self.owner_for(i);
            let label = format!("{} {name}()", owner.name);
            let fire = if fire.trim().is_empty() { None } else { Some(fire) };
            self.spawn_with(f, owner, blocking, label, args([arg]), fire);
        }
    }

    /// Run object i's update(dt) now. After a mistake it stops, so the message shows once.
    pub fn run_update(&mut self, i: usize, dt: f32) {
        let Some(f) = self.envs.get(i).and_then(|e| e.as_ref()).and_then(|e| e.update.clone()) else { return };
        let owner = self.owner_for(i);
        self.world.borrow_mut().owner = owner;
        if let Err(e) = f.call::<()>(dt) {
            self.world.borrow_mut().error(friendly_error(&e));
            if let Some(env) = self.envs[i].as_mut() {
                env.update = None;
            }
        }
    }

    fn spawn(&mut self, f: Function, owner: Owner, blocking: bool, label: String) {
        self.spawn_with(f, owner, blocking, label, args([]), None);
    }

    fn spawn_with(&mut self, f: Function, owner: Owner, blocking: bool, label: String, arg: MultiValue, fire_after: Option<String>) {
        match self.lua.create_thread(f) {
            Ok(thread) => {
                let gen = self.world.borrow().gen;
                self.cos.push(Co { thread, owner, wait: Wait::None, blocking, gen, label, done: false, fire_after });
                let i = self.cos.len() - 1;
                self.resume(i, arg);
            }
            Err(e) => self.world.borrow_mut().error(e.to_string()),
        }
    }

    fn resume(&mut self, i: usize, val: MultiValue) {
        let thread = self.cos[i].thread.clone();
        {
            let mut w = self.world.borrow_mut();
            w.owner = self.cos[i].owner.clone();
            w.owners.clear();
            w.wait_req = Wait::None;
        }
        let r = thread.resume::<MultiValue>(val);
        let mut w = self.world.borrow_mut();
        match r {
            Ok(_) => {
                if thread.status() == ThreadStatus::Resumable {
                    let wait = std::mem::replace(&mut w.wait_req, Wait::None);
                    self.cos[i].wait = if wait == Wait::None { Wait::Time(0.0) } else { wait };
                } else {
                    self.cos[i].done = true;
                    if let Some(e) = self.cos[i].fire_after.take() {
                        w.fire_event(&e);
                    }
                }
            }
            Err(e) => {
                let msg = friendly_error(&e);
                w.error(msg);
                self.cos[i].done = true;
                w.dialog = None;
            }
        }
    }

    pub fn blocking(&self) -> bool {
        self.cos.iter().any(|c| c.blocking && !c.done)
    }

    pub fn tick(&mut self, dt: f32) {
        // things made by spawn()
        while self.envs.len() < self.world.borrow().actors.len() {
            let i = self.envs.len();
            self.add_thing(i);
            self.start_thing(i);
        }
        // after(2, () => { ... })
        let mut now = vec![];
        self.later.borrow_mut().retain_mut(|l| {
            l.left -= dt;
            if l.left <= 0.0 {
                now.push((l.f.clone(), l.owner.clone(), l.gen));
            }
            l.left > 0.0
        });
        let gen = self.world.borrow().gen;
        for (f, owner, g) in now {
            // what a thing on another map wanted to do later is over
            if owner.actor.is_none() || g == gen {
                self.spawn(f, owner, false, "after()".into());
            }
        }
        let n = self.cos.len();
        for i in 0..n {
            if self.cos[i].done {
                continue;
            }
            let ready: Option<Value> = {
                let w = self.world.borrow();
                let gen = self.cos[i].gen;
                match &mut self.cos[i].wait {
                    Wait::None => Some(Value::Nil),
                    Wait::Dialog => w.dialog.is_none().then_some(Value::Nil),
                    Wait::Choice => w.dialog.is_none().then_some(Value::Integer(w.last_choice)),
                    Wait::Time(t) => {
                        *t -= dt;
                        (*t <= 0.0).then_some(Value::Nil)
                    }
                    Wait::Move(t) => {
                        let done = match *t {
                            _ if gen != w.gen => true,
                            Target::Player => !w.player.busy(),
                            Target::Actor(a) => w.actors.get(a).map(|a| !a.busy()).unwrap_or(true),
                        };
                        done.then_some(Value::Nil)
                    }
                    Wait::Fade => ((w.fade - w.fade_target).abs() < 0.001).then_some(Value::Nil),
                    Wait::Warp => w.warp.is_none().then_some(Value::Nil),
                    Wait::Forever => None,
                    Wait::Camera => (!matches!(w.cam_ctl, Some(CamCtl::Pan { release: false, .. }))).then_some(Value::Nil),
                    Wait::Card => w.card.is_none().then_some(Value::Nil),
                    Wait::Screen(sid) => (!w.screens.iter().any(|s| s.sid == *sid)).then_some(Value::Nil),
                }
            };
            if let Some(v) = ready {
                // After a warp the coroutine belongs to the new map generation.
                if self.cos[i].wait == Wait::Warp {
                    self.cos[i].gen = self.world.borrow().gen;
                }
                self.resume(i, args([v]));
            }
        }
        self.cos.retain(|c| !c.done);

        // update(dt) functions (monsters and shutter doors get theirs while fighting goes on)
        for i in 0..self.envs.len() {
            if self.envs[i].as_ref().map(|e| e.update.is_none()).unwrap_or(true) {
                continue;
            }
            let run = self.world.borrow().actors.get(i).map(|a| (a.visible || a.door_set && !a.dead) && !crate::actions::is_action(&a.obj.behavior)).unwrap_or(false);
            if run {
                self.run_update(i, dt);
            }
        }
    }
}

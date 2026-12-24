//! Projects from before the scripts were JavaScript. When one is opened, its Lua scripts are
//! turned into JavaScript and settings that got a clearer name are renamed. A script that
//! can't be turned stays Lua; the engine still runs it (script.rs, `load`).

use crate::js::{self, Mode};
use crate::lua_to_js::{convert, From, RENAMED};
use crate::project::{Object, Project};
use crate::story::StepKind;

fn script(s: &mut String, from: From) {
    if s.trim().is_empty() || js::compile(s, Mode::Script).is_ok() || !js::looks_old(s) {
        return;
    }
    if let Some(new) = convert(s, from) {
        *s = new;
    }
}

/// "Leaves behind: Item" + "Item: Small Key" -> "Small Key"
fn old_drop(what: &str, item: &str) -> String {
    match what.trim() {
        "Heart" => "Heart".into(),
        "Gold" => "Gold".into(),
        "Nothing" => String::new(),
        "Item" => item.trim().replace(',', " "),
        _ => crate::behaviors::DROPS.into(),
    }
}

/// Settings with the names of before.
fn settings(o: &mut Object) {
    if !matches!(o.behavior.as_str(), "enemy" | "pot" | "bush") {
        return;
    }
    let item = o.params.remove("drop_item").unwrap_or_default();
    if let Some(d) = o.params.remove("drop") {
        o.params.entry("drops".into()).or_insert(old_drop(&d, &item));
    }
    if o.behavior == "enemy" {
        for (old, new) in RENAMED.iter().filter(|r| r.0 != "drop") {
            if let Some(v) = o.params.remove(*old) {
                o.params.entry(new.to_string()).or_insert(v);
            }
        }
    }
}

pub fn to_javascript(proj: &mut Project) {
    for m in &mut proj.maps {
        script(&mut m.script, From::Other);
        for o in &mut m.objects {
            settings(o);
            script(&mut o.script, if crate::actions::is_action(&o.behavior) { From::Thing } else { From::Other });
        }
    }
    script(&mut proj.game_script, From::Other);
    script(&mut proj.player_script, From::Thing);
    for i in &mut proj.items {
        script(&mut i.script, From::Item);
    }
    let acts = proj.dialogs.iter_mut().flat_map(|d| d.nodes.iter_mut()).flat_map(|n| n.acts.iter_mut().chain(n.choices.iter_mut().flat_map(|c| c.acts.iter_mut())));
    let more = proj.screens.iter_mut().flat_map(|s| s.elems.iter_mut()).flat_map(|e| e.acts.iter_mut());
    acts.chain(more).for_each(|a| script(&mut a.code, From::Other));
    proj.scenes.iter_mut().flat_map(|s| s.steps.iter_mut()).filter(|s| s.kind == StepKind::Code).for_each(|s| script(&mut s.text, From::Other));
}

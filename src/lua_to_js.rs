//! Scripts of projects made before the script engine spoke JavaScript: turns their Lua into
//! JavaScript when such a project is opened. Layout and comments stay. What can't be turned
//! (goto, metatables...) gives None: such a script stays as it is and still runs.

use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq)]
enum K {
    Id,
    Num,
    Str,
    Op,
    End,
}

#[derive(Clone, Debug)]
struct Tok {
    k: K,
    s: String,
    /// Spaces and comments in front of it (as JavaScript).
    pre: String,
}

/// Functions of a script that the game calls: they are written without "function".
pub const HOOKS: [&str; 27] = [
    "interact", "touch", "start", "update", "on_event", "hit", "defeated", "broken", "touch_player", "got", "used", "hurt", "press_z", "press_x", "press_c", "press_v", "press_f", "use", "enter", "start_game", "level_up", "has", "hold", "equip",
    "unequip", "leave", "tick",
];
/// Settings of monsters, pots and bushes have clearer names now.
pub const RENAMED: [(&str, &str); 5] = [("hp", "health"), ("ai", "moves"), ("sight", "sees"), ("shot", "throws"), ("drop", "drops")];

/// face_player -> facePlayer
pub fn camel(s: &str) -> String {
    let mut o = String::new();
    let mut up = false;
    for (i, c) in s.char_indices() {
        if c == '_' && i > 0 {
            up = true;
        } else if up {
            o.extend(c.to_uppercase());
            up = false;
        } else {
            o.push(c);
        }
    }
    o
}
/// facePlayer -> face_player
pub fn snake(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        if c.is_ascii_uppercase() {
            o.push('_');
            o.push(c.to_ascii_lowercase());
        } else {
            o.push(c);
        }
    }
    o
}

fn lex(src: &str) -> Option<Vec<Tok>> {
    let b = src.as_bytes();
    let mut v = vec![];
    let mut i = 0;
    let long = |i: usize| -> Option<(usize, usize)> {
        // [[ or [==[ : (start of the text, how many =)
        let mut k = i + 1;
        while b.get(k) == Some(&b'=') {
            k += 1;
        }
        (b.get(k) == Some(&b'[')).then_some((k + 1, k - i - 1))
    };
    loop {
        let mut pre = String::new();
        while i < b.len() {
            if b[i].is_ascii_whitespace() {
                if b[i] != b'\r' {
                    pre.push(b[i] as char);
                }
                i += 1;
            } else if src[i..].starts_with("--") {
                if let Some((from, n)) = (b.get(i + 2) == Some(&b'[')).then(|| long(i + 2)).flatten() {
                    let close = format!("]{}]", "=".repeat(n));
                    let to = from + src[from..].find(&close)?;
                    pre.push_str(&format!("/*{}*/", src[from..to].replace("*/", "* /")));
                    i = to + close.len();
                } else {
                    let to = src[i..].find('\n').map(|k| i + k).unwrap_or(b.len());
                    let text = src[i + 2..to].trim_end();
                    pre.push_str("//");
                    pre.push_str(text);
                    i = to;
                }
            } else {
                break;
            }
        }
        if i >= b.len() {
            v.push(Tok { k: K::End, s: String::new(), pre });
            return Some(v);
        }
        let start = i;
        let c = b[i];
        let (k, s) = if c.is_ascii_alphabetic() || c == b'_' {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            (K::Id, src[start..i].to_string())
        } else if c.is_ascii_digit() || c == b'.' && b.get(i + 1).is_some_and(|d| d.is_ascii_digit()) {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'.' && b.get(i + 1) != Some(&b'.')) {
                i += 1;
            }
            (K::Num, src[start..i].to_string())
        } else if c == b'"' || c == b'\'' {
            i += 1;
            while *b.get(i)? != c {
                if b[i] == b'\n' {
                    return None;
                }
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i += 1;
            let text = src.get(start..i)?;
            if text.contains("\\z") || text.as_bytes().windows(2).any(|w| w[0] == b'\\' && w[1].is_ascii_digit()) {
                return None;
            }
            (K::Str, text.to_string())
        } else if let Some((from, n)) = (c == b'[').then(|| long(i)).flatten() {
            let close = format!("]{}]", "=".repeat(n));
            let to = from + src[from..].find(&close)?;
            i = to + close.len();
            let text = src[from..to].strip_prefix('\n').unwrap_or(&src[from..to]);
            (K::Str, format!("`{}`", text.replace('\\', "\\\\").replace('`', "\\`").replace("${", "\\${")))
        } else {
            let op = ["...", "..", "==", "~=", "<=", ">=", "//", "::", "<<", ">>"].into_iter().find(|o| src[i..].starts_with(o));
            let n = op.map(|o| o.len()).unwrap_or(1);
            if op.is_none() && !"+-*/%^#&~|<>=(){}[];:,.".contains(c as char) {
                return None;
            }
            i += n;
            (K::Op, src[start..i].to_string())
        };
        v.push(Tok { k, s, pre });
    }
}

/// A piece of JavaScript and how tightly it holds together.
struct Ex {
    s: String,
    p: u8,
    /// It is surely text.
    text: bool,
    /// It is surely not empty, 0 or false.
    solid: bool,
}
fn ex(s: impl Into<String>, p: u8) -> Ex {
    Ex { s: s.into(), p, text: false, solid: false }
}
fn hold(e: &Ex, p: u8) -> String {
    if e.p < p {
        format!("({})", e.s)
    } else {
        e.s.clone()
    }
}

struct Conv {
    v: Vec<Tok>,
    i: usize,
    /// Names that count from 1.
    counters: HashSet<String>,
    /// Names made in this script.
    own: HashSet<String>,
    /// c = ask(...): the answers of c.
    answers: HashMap<String, Vec<String>>,
    /// Where the script is from.
    from: From,
    depth: u32,
}

const WORDS: [&str; 22] = ["and", "break", "do", "else", "elseif", "end", "false", "for", "function", "goto", "if", "in", "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while"];

impl Conv {
    fn is(&self, s: &str) -> bool {
        self.v[self.i].s == s && self.v[self.i].k != K::Str
    }
    fn at(&self, k: usize) -> &str {
        let t = &self.v[(self.i + k).min(self.v.len() - 1)];
        if t.k == K::Str {
            "\""
        } else {
            &t.s
        }
    }
    fn next(&mut self) -> Tok {
        let t = self.v[self.i].clone();
        if self.i + 1 < self.v.len() {
            self.i += 1;
        }
        t
    }
    fn want(&mut self, s: &str) -> Option<Tok> {
        self.is(s).then(|| self.next())
    }
    fn name(&mut self) -> Option<String> {
        (self.v[self.i].k == K::Id && !WORDS.contains(&self.at(0))).then(|| self.next().s)
    }
    /// The space in front of the token that comes, only when it means something.
    fn gap(&self) -> String {
        let p = &self.v[self.i].pre;
        if p.contains('\n') || p.contains("//") || p.contains("/*") {
            p.clone()
        } else {
            String::new()
        }
    }

    // ---- expressions ----

    fn expr(&mut self) -> Option<Ex> {
        self.depth += 1;
        if self.depth > 120 {
            return None;
        }
        let e = self.or();
        self.depth -= 1;
        e
    }
    fn or(&mut self) -> Option<Ex> {
        let mut a = self.and()?;
        while self.is("or") {
            let g = self.gap();
            self.next();
            let g2 = self.gap();
            let b = self.and()?;
            // x and "a" or "b"
            a = match a.solid.then(|| split_and(&a.s)).flatten() {
                Some((c, t)) => ex(format!("{c} ? {t} : {}", hold(&b, 3)), 2),
                None => ex(format!("{}{} ||{}{}", hold(&a, 3), g, sp(&g2), hold(&b, 4)), 3),
            };
        }
        Some(a)
    }
    fn and(&mut self) -> Option<Ex> {
        let mut a = self.compare()?;
        while self.is("and") {
            let g = self.gap();
            self.next();
            let g2 = self.gap();
            let b = self.compare()?;
            let (left, right) = (hold(&a, 4), hold(&b, 5));
            a = Ex { s: format!("{left}{g} &&{}{right}", sp(&g2)), p: 4, text: false, solid: b.solid };
            if a.solid {
                a.s = format!("{left}{g}\u{1} &&{}{right}", sp(&g2));
            }
        }
        if a.p != 4 {
            return Some(a);
        }
        if !self.is("or") {
            a.s = a.s.replace('\u{1}', "");
        }
        Some(a)
    }
    fn compare(&mut self) -> Option<Ex> {
        let mut a = self.concat()?;
        while matches!(self.at(0), "==" | "~=" | "<" | ">" | "<=" | ">=") {
            let op = self.next().s;
            // ask("...", "A", "B") == 1, c == 1
            if let (true, Some(list)) = (matches!(op.as_str(), "==" | "~="), self.answers_of(&a.s)) {
                if let Some(t) = (self.v[self.i].k == K::Num).then(|| self.at(0).parse::<usize>().ok()).flatten().and_then(|n| list.get(n.wrapping_sub(1)).cloned()) {
                    self.next();
                    let yes = ["\"Yes\"", "\"No\""];
                    let e = a.s.replace("\u{2}", "");
                    a = if list == yes && e.starts_with("ask(") {
                        let q = e.trim_end_matches(", \"Yes\", \"No\")");
                        let q = if q.len() < e.len() { format!("{q})") } else { e.clone() };
                        if (t == yes[0]) == (op == "==") {
                            ex(q, 15)
                        } else {
                            ex(format!("!{q}"), 14)
                        }
                    } else if list == yes {
                        if (t == yes[0]) == (op == "==") {
                            ex(e, 15)
                        } else {
                            ex(format!("!{e}"), 14)
                        }
                    } else {
                        ex(format!("{e} {} {t}", if op == "==" { "==" } else { "!=" }), 8)
                    };
                    continue;
                }
            }
            let b = self.concat()?;
            let (js, p) = match op.as_str() {
                "==" => ("==", 8),
                "~=" => ("!=", 8),
                o => (o, 9),
            };
            a = ex(format!("{} {js} {}", hold(&a, p), hold(&b, p + 1)), p);
        }
        Some(a)
    }
    fn answers_of(&self, e: &str) -> Option<Vec<String>> {
        if let Some(l) = self.answers.get(e) {
            return Some(l.clone());
        }
        // ask(...) marks its answers behind \u{2}
        let i = e.find('\u{2}')?;
        if !e.starts_with("ask(") {
            return None;
        }
        let list: Vec<String> = e[i..].trim_matches(|c| c == '\u{2}' || c == ')').split("\u{2}, \u{2}").map(|s| s.trim_matches('\u{2}').to_string()).collect();
        Some(list)
    }
    fn concat(&mut self) -> Option<Ex> {
        let first = self.math(0)?;
        if !self.is("..") {
            return Some(first);
        }
        let mut parts = vec![(String::new(), first)];
        while self.is("..") {
            let g = self.gap();
            self.next();
            let g = g + &self.gap();
            parts.push((g, self.math(0)?));
        }
        let text = parts[0].1.text || parts[1].1.text;
        let mut o = if text { String::new() } else { "\"\" + ".into() };
        for (i, (g, e)) in parts.iter().enumerate() {
            if i > 0 {
                o.push_str(if g.is_empty() { " + " } else { " +" });
                o.push_str(g);
            }
            o.push_str(&hold(e, 12));
        }
        Some(Ex { s: o, p: 11, text: true, solid: true })
    }
    /// + -   * / % //   (and the signs for bits)
    fn math(&mut self, level: u8) -> Option<Ex> {
        if level == 3 {
            return self.unary();
        }
        let mut a = self.math(level + 1)?;
        loop {
            let ok = match level {
                0 => matches!(self.at(0), "&" | "|" | "~" | "<<" | ">>"),
                1 => matches!(self.at(0), "+" | "-"),
                _ => matches!(self.at(0), "*" | "/" | "%" | "//"),
            };
            if !ok {
                return Some(a);
            }
            let op = self.next().s;
            let b = self.math(level + 1)?;
            a = match op.as_str() {
                "//" => ex(format!("Math.floor({} / {})", hold(&a, 12), hold(&b, 13)), 15),
                "~" | "&" | "|" | "<<" | ">>" => ex(format!("({} {} {})", hold(&a, 12), if op == "~" { "^" } else { &op }, hold(&b, 12)), 16),
                "+" | "-" => ex(format!("{} {op} {}", hold(&a, 11), hold(&b, 12)), 11),
                _ => ex(format!("{} {op} {}", hold(&a, 12), hold(&b, 13)), 12),
            };
        }
    }
    fn unary(&mut self) -> Option<Ex> {
        if self.is("not") {
            self.next();
            let e = self.unary()?;
            return Some(ex(format!("!{}", hold(&e, 14)), 14));
        }
        if self.is("-") {
            self.next();
            let e = self.unary()?;
            return Some(ex(format!("-{}", hold(&e, 14)), 14));
        }
        if self.is("#") {
            self.next();
            let e = self.unary()?;
            return Some(ex(format!("{}.length", hold(&e, 15)), 15));
        }
        if self.is("~") {
            return None;
        }
        let a = self.suffixed()?;
        if self.is("^") {
            self.next();
            let b = self.unary()?;
            return Some(ex(format!("{} ** {}", hold(&a, 14), hold(&b, 13)), 13));
        }
        Some(a)
    }
    fn args(&mut self) -> Option<(Vec<Ex>, String)> {
        // after "("
        let mut l = vec![];
        let mut o = String::new();
        while !self.is(")") {
            let g = self.gap();
            let e = self.expr()?;
            if !l.is_empty() && g.is_empty() {
                o.push(' ');
            }
            o.push_str(&g);
            o.push_str(&e.s);
            l.push(e);
            if self.is(",") {
                o.push_str(&self.gap());
                self.next();
                o.push(',');
            } else if !self.is(")") {
                return None;
            }
        }
        let g = self.gap();
        o.push_str(&g);
        self.next();
        Some((l, o))
    }
    fn global(&self, n: &str) -> String {
        if self.own.contains(n) {
            return fix_word(n);
        }
        match n {
            "self" => "me".into(),
            "tostring" => "String".into(),
            "tonumber" => "Number".into(),
            "p" if self.from == From::Thing => "me".into(),
            "item" if self.from == From::Item => "item.name".into(),
            "about" if self.from == From::Item => "item.text".into(),
            "power" if self.from == From::Item => "item.power".into(),
            "throw" => "toss".into(),
            "print" => "console.log".into(),
            "ask" => "askNumber".into(),
            _ => fix_word(n),
        }
    }
    fn suffixed(&mut self) -> Option<Ex> {
        let t = self.v[self.i].clone();
        let mut root = String::new();
        let mut e = match t.k {
            K::Num => {
                self.next();
                return Some(Ex { s: t.s.clone(), p: 16, text: false, solid: t.s.parse::<f64>().map(|n| n != 0.0).unwrap_or(true) });
            }
            K::Str => {
                self.next();
                Ex { s: t.s.clone(), p: 16, text: true, solid: t.s.len() > 2 }
            }
            K::Id => match t.s.as_str() {
                "nil" => {
                    self.next();
                    return Some(ex("null", 16));
                }
                "true" | "false" => {
                    self.next();
                    return Some(Ex { s: t.s.clone(), p: 16, text: false, solid: t.s == "true" });
                }
                "function" => {
                    self.next();
                    let (params, body) = self.function()?;
                    return Some(Ex { s: format!("({params}) => {{{body}}}"), p: 2, text: false, solid: true });
                }
                w if WORDS.contains(&w) => return None,
                _ => {
                    self.next();
                    root = t.s.clone();
                    if matches!(root.as_str(), "string" | "table" | "math") && self.is(".") && !self.own.contains(&root) {
                        return self.library(&root);
                    }
                    if root == "ask" && self.is("(") && !self.own.contains("ask") {
                        self.next();
                        let (l, text) = self.args()?;
                        return Some(ask(&l, &text));
                    }
                    if root == "type" && self.is("(") && !self.own.contains("type") {
                        self.next();
                        let (l, _) = self.args()?;
                        return Some(ex(format!("typeof {}", hold(l.first()?, 15)), 14));
                    }
                    ex(self.global(&root), 16)
                }
            },
            K::Op => match t.s.as_str() {
                "(" => {
                    self.next();
                    let e = self.expr()?;
                    self.want(")")?;
                    Ex { s: format!("({})", e.s), p: 16, text: e.text, solid: false }
                }
                "{" => return self.table(),
                "..." => {
                    self.next();
                    return Some(ex("...args", 16));
                }
                _ => return None,
            },
            K::End => return None,
        };
        loop {
            let here = self.v[self.i].k.clone();
            if self.is(".") {
                self.next();
                let n = self.next().s;
                let n = if e.s == "me" && root == "p" {
                    if matches!(n.as_str(), "x" | "y" | "map" | "face") {
                        e.s = "settings".into(); // where a door leads: not where I am
                    }
                    RENAMED.iter().find(|r| r.0 == n).map(|r| r.1.to_string()).unwrap_or(camel(&n))
                } else {
                    n
                };
                e = ex(format!("{}.{n}", e.s), 15);
            } else if self.is("[") {
                self.next();
                let counts = self.v[self.i].k == K::Num || self.counters.contains(self.at(0)) || self.is("#") || self.at(1) == "(" && matches!(self.at(0), "random" | "ask");
                let k = self.expr()?;
                self.want("]")?;
                let k = match k.s.parse::<i64>() {
                    Ok(n) => (n - 1).to_string(),
                    _ if counts => format!("{} - 1", k.s),
                    _ => k.s,
                };
                e = ex(format!("{}[{k}]", e.s), 15);
            } else if self.is(":") {
                self.next();
                let n = self.name()?;
                let n = match n.as_str() {
                    "upper" => "toUpperCase",
                    "lower" => "toLowerCase",
                    "sub" | "gsub" | "find" | "match" | "gmatch" | "format" | "byte" | "len" | "reverse" => return None,
                    "rep" => "repeat",
                    n => n,
                }
                .to_string();
                self.want("(")?;
                let (_, a) = self.args()?;
                e = ex(format!("{}.{n}({a})", e.s), 15);
            } else if self.is("(") {
                self.next();
                let (l, a) = self.args()?;
                if e.s == "drop" && l.len() == 2 && l[0].s == "me.drops" {
                    e = ex("drop(me.drops)", 15);
                } else {
                    e = ex(format!("{}({a})", e.s), 15);
                }
            } else if here == K::Str && e.p >= 15 && !e.text {
                let a = self.next().s;
                e = ex(format!("{}({a})", e.s), 15);
            } else if self.is("{") && e.p >= 15 && !e.text {
                let a = self.table()?;
                e = ex(format!("{}({})", e.s, a.s), 15);
            } else {
                return Some(e);
            }
        }
    }
    fn library(&mut self, lib: &str) -> Option<Ex> {
        self.next();
        let f = self.name()?;
        if lib == "math" {
            if f == "huge" {
                return Some(ex("Infinity", 16));
            }
            if f == "pi" {
                return Some(ex("Math.PI", 15));
            }
            self.want("(")?;
            let (l, a) = self.args()?;
            return match f.as_str() {
                "random" if !l.is_empty() => Some(ex(format!("random({a})"), 15)),
                "fmod" if l.len() == 2 => Some(ex(format!("{} % {}", hold(&l[0], 12), hold(&l[1], 13)), 12)),
                "floor" | "ceil" | "abs" | "max" | "min" | "sin" | "cos" | "tan" | "sqrt" | "random" | "exp" | "log" => Some(ex(format!("Math.{f}({a})"), 15)),
                _ => None,
            };
        }
        self.want("(")?;
        let (l, _) = self.args()?;
        let a = |k: usize| l.get(k).map(|e| e.s.clone());
        let o = hold(l.first()?, 15);
        Some(match (lib, f.as_str()) {
            ("table", "insert") if l.len() == 2 => ex(format!("{o}.push({})", a(1)?), 15),
            ("table", "insert") if l.len() == 3 => ex(format!("{o}.splice({} - 1, 0, {})", hold(&l[1], 11), a(2)?), 15),
            ("table", "remove") if l.len() == 1 => ex(format!("{o}.pop()"), 15),
            ("table", "remove") => ex(format!("{o}.splice({} - 1, 1)[0]", hold(&l[1], 11)), 15),
            ("table", "concat") => ex(format!("{o}.join({})", a(1).unwrap_or("\"\"".into())), 15),
            ("table", "sort") if l.len() == 1 => ex(format!("{o}.sort()"), 15),
            ("string", "upper") => ex(format!("{o}.toUpperCase()"), 15),
            ("string", "lower") => ex(format!("{o}.toLowerCase()"), 15),
            ("string", "rep") if l.len() == 2 => ex(format!("{o}.repeat({})", a(1)?), 15),
            ("string", "len") => ex(format!("{o}.length"), 15),
            _ => return None,
        })
    }
    fn table(&mut self) -> Option<Ex> {
        self.want("{")?;
        // a list, or names with values?
        let named = self.at(1) == "=" && self.v[self.i].k == K::Id || self.is("[");
        let mut o = String::from(if named { "{" } else { "[" });
        let mut n = 0;
        let mut lines = false;
        while !self.is("}") {
            let g = self.gap();
            lines |= g.contains('\n');
            if !g.is_empty() {
                o.push_str(&g);
            } else if n > 0 || named {
                o.push(' ');
            }
            if named {
                let k = if self.is("[") {
                    self.next();
                    let k = self.expr()?;
                    self.want("]")?;
                    if k.text && k.p == 16 {
                        k.s
                    } else {
                        format!("[{}]", k.s)
                    }
                } else {
                    self.name()?
                };
                self.want("=")?;
                let v = self.expr()?;
                o.push_str(&format!("{k}: {}", v.s));
            } else {
                if self.at(1) == "=" && self.v[self.i].k == K::Id || self.is("[") {
                    return None; // both kinds in one
                }
                let e = self.expr()?;
                if e.s == "...args" && n == 0 && self.is("}") {
                    self.next();
                    return Some(ex("args", 16));
                }
                o.push_str(&e.s);
            }
            n += 1;
            if self.is(",") || self.is(";") {
                o.push_str(&self.gap());
                self.next();
                if !self.is("}") || self.gap().contains('\n') {
                    o.push(',');
                }
            } else if !self.is("}") {
                return None;
            }
        }
        let g = self.gap();
        o.push_str(if g.is_empty() && named && n > 0 && !lines { " " } else { &g });
        self.next();
        o.push(if named { '}' } else { ']' });
        Some(Ex { s: o, p: 16, text: false, solid: true })
    }

    /// From "(" to "end": the names, and what is between { and }.
    fn function(&mut self) -> Option<(String, String)> {
        self.want("(")?;
        let mut names = vec![];
        while !self.is(")") {
            if self.is("...") {
                self.next();
                names.push("...args".into());
            } else {
                let n = self.name()?;
                self.own.insert(n.clone());
                names.push(fix_word(&n));
            }
            if self.is(",") {
                self.next();
            }
        }
        self.next();
        let b = self.block(&["end"])?;
        self.next();
        Some((names.join(", "), b))
    }

    // ---- statements ----

    /// Statements up to one of these words (which stays), with the space before that word.
    fn block(&mut self, stop: &[&str]) -> Option<String> {
        self.depth += 1;
        if self.depth > 120 {
            return None;
        }
        let mut o = String::new();
        let mut first = true;
        loop {
            let pre = self.v[self.i].pre.clone();
            if stop.iter().any(|s| self.is(s)) || self.v[self.i].k == K::End {
                if self.v[self.i].k == K::End && !stop.is_empty() {
                    return None;
                }
                o.push_str(if pre.is_empty() && !first { " " } else { &pre });
                self.depth -= 1;
                return Some(o);
            }
            if self.is(";") {
                self.next();
                continue;
            }
            if !first && !pre.contains('\n') {
                o.push(';');
            }
            o.push_str(if pre.is_empty() && !stop.is_empty() { " " } else { &pre });
            first = false;
            let s = self.statement(stop.is_empty())?;
            o.push_str(&s);
        }
    }
    fn exprs(&mut self) -> Option<Vec<Ex>> {
        let mut v = vec![self.expr()?];
        while self.is(",") {
            self.next();
            v.push(self.expr()?);
        }
        Some(v)
    }
    fn statement(&mut self, top: bool) -> Option<String> {
        let w = self.at(0).to_string();
        match w.as_str() {
            "local" => {
                self.next();
                if self.is("function") {
                    self.next();
                    let n = self.name()?;
                    self.own.insert(n.clone());
                    let (p, b) = self.function()?;
                    return Some(format!("function {}({p}) {{{b}}}", fix_word(&n)));
                }
                let mut names = vec![self.name()?];
                while self.is(",") {
                    self.next();
                    names.push(self.name()?);
                }
                if self.is("<") {
                    return None;
                }
                let mut vals = vec![];
                let ask = self.at(1) == "ask" && self.at(2) == "(";
                if self.is("=") {
                    self.next();
                    vals = self.exprs()?;
                }
                if names.len() == 1 && ask && vals.len() == 1 && self.answers_of(&vals[0].s).is_some() && self.only_compared(&names[0]) {
                    let list = self.answers_of(&vals[0].s)?;
                    self.answers.insert(names[0].clone(), list);
                    let mut v = vals[0].s.replace('\u{2}', "");
                    if let Some(q) = v.strip_suffix(", \"Yes\", \"No\")") {
                        v = format!("{q})");
                    }
                    self.own.insert(names[0].clone());
                    return Some(format!("let {} = {v}", fix_word(&names[0])));
                }
                names.iter().for_each(|n| {
                    self.own.insert(n.clone());
                    self.answers.remove(n);
                });
                if ask {
                    self.counters.insert(names[0].clone()); // its answer counts from 1
                }
                let names: Vec<String> = names.iter().map(|n| fix_word(n)).collect();
                if vals.is_empty() {
                    return Some(format!("let {}", names.join(", ")));
                }
                if names.len() == vals.len() {
                    return Some(format!("let {}", names.iter().zip(&vals).map(|(n, v)| format!("{n} = {}", clean(&v.s))).collect::<Vec<_>>().join(", ")));
                }
                if vals.len() == 1 && names.len() == 2 {
                    let v = &vals[0].s;
                    if v.starts_with("pos(") || v.starts_with("spot(") {
                        let part = |n: &str, k: &str| if n == k { k.to_string() } else { format!("{k}: {n}") };
                        return Some(format!("let {{ {}, {} }} = {v}", part(&names[0], "x"), part(&names[1], "y")));
                    }
                    return Some(format!("let [{}] = {v}", names.join(", ")));
                }
                None
            }
            "function" => {
                self.next();
                let mut n = self.name()?;
                let mut path = false;
                while self.is(".") {
                    self.next();
                    n = format!("{n}.{}", self.name()?);
                    path = true;
                }
                if self.is(":") {
                    return None;
                }
                let hook = HOOKS.contains(&n.as_str());
                let (p, b) = self.function()?;
                if path {
                    return Some(format!("{n} = function({p}) {{{b}}}"));
                }
                if top && hook {
                    if n == "used" && self.from == From::Item {
                        n = "interact".into();
                    }
                    return Some(format!("{}({p}) {{{b}}}", camel(&n)));
                }
                Some(format!("function {}({p}) {{{b}}}", self.global(&n)))
            }
            "if" => {
                self.next();
                let c = self.expr()?;
                self.want("then")?;
                let b = self.block(&["elseif", "else", "end"])?;
                let mut o = format!("if ({}) {{{b}}}", clean(&c.s));
                loop {
                    let w = self.next().s;
                    match w.as_str() {
                        "elseif" => {
                            let c = self.expr()?;
                            self.want("then")?;
                            let b = self.block(&["elseif", "else", "end"])?;
                            o.push_str(&format!(" else if ({}) {{{b}}}", clean(&c.s)));
                        }
                        "else" => {
                            let b = self.block(&["end"])?;
                            o.push_str(&format!(" else {{{b}}}"));
                        }
                        _ => return Some(o),
                    }
                }
            }
            "while" => {
                self.next();
                let c = self.expr()?;
                self.want("do")?;
                let b = self.block(&["end"])?;
                self.next();
                Some(format!("while ({}) {{{b}}}", clean(&c.s)))
            }
            "repeat" => {
                self.next();
                let b = self.block(&["until"])?;
                self.next();
                let c = self.expr()?;
                Some(format!("do {{{b}}} while (!{})", hold(&c, 14)))
            }
            "do" => {
                self.next();
                let b = self.block(&["end"])?;
                self.next();
                Some(format!("{{{b}}}"))
            }
            "for" => {
                self.next();
                let mut names = vec![self.name()?];
                while self.is(",") {
                    self.next();
                    names.push(self.name()?);
                }
                names.iter().for_each(|n| {
                    self.own.insert(n.clone());
                });
                let n: Vec<String> = names.iter().map(|n| fix_word(n)).collect();
                let head;
                let mut inside = String::new();
                if self.is("=") {
                    self.next();
                    let l = self.exprs()?;
                    self.counters.insert(names[0].clone());
                    let step = l.get(2).map(|s| s.s.clone()).unwrap_or("1".into());
                    let down = step.starts_with('-');
                    let add = match step.as_str() {
                        "1" => format!("{}++", n[0]),
                        "-1" => format!("{}--", n[0]),
                        s if down => format!("{} -= {}", n[0], &s[1..]),
                        s => format!("{} += {s}", n[0]),
                    };
                    head = format!("let {} = {}; {} {} {}; {add}", n[0], l[0].s, n[0], if down { ">=" } else { "<=" }, hold(l.get(1)?, 10));
                } else {
                    self.want("in")?;
                    let f = self.name()?;
                    self.want("(")?;
                    let (l, _) = self.args()?;
                    let t = hold(l.first()?, 15);
                    head = match (f.as_str(), n.len()) {
                        ("ipairs", 2) if n[0] == "_" => format!("const {} of {t}", n[1]),
                        ("ipairs", 2) => {
                            self.counters.insert(names[0].clone());
                            inside = format!(" let {} = {t}[{} - 1];", n[1], n[0]);
                            format!("let {} = 1; {} <= {t}.length; {}++", n[0], n[0], n[0])
                        }
                        ("pairs", 1) => format!("const {} in {t}", n[0]),
                        ("pairs", 2) if n[0] == "_" => format!("const {} of Object.values({t})", n[1]),
                        ("pairs", 2) => format!("const [{}] of Object.entries({t})", n.join(", ")),
                        _ => return None,
                    };
                }
                self.want("do")?;
                let b = self.block(&["end"])?;
                self.next();
                Some(format!("for ({head}) {{{inside}{b}}}"))
            }
            "return" => {
                self.next();
                if self.is("end") || self.is("else") || self.is("elseif") || self.is("until") || self.is(";") || self.v[self.i].k == K::End {
                    return Some("return".into());
                }
                let l = self.exprs()?;
                Some(if l.len() == 1 { format!("return {}", clean(&l[0].s)) } else { format!("return [{}]", l.iter().map(|e| clean(&e.s)).collect::<Vec<_>>().join(", ")) })
            }
            "break" => {
                self.next();
                Some(w)
            }
            "goto" | "::" => None,
            _ => {
                let first = self.suffixed()?;
                if !self.is("=") && !self.is(",") {
                    return (first.p == 15 && first.s.ends_with(')')).then(|| clean(&first.s));
                }
                let mut to = vec![first.s];
                while self.is(",") {
                    self.next();
                    to.push(self.suffixed()?.s);
                }
                self.want("=")?;
                let l = self.exprs()?;
                to.iter().for_each(|n| {
                    self.answers.remove(n);
                });
                if to.len() == 1 && l.len() == 1 {
                    let (n, v) = (&to[0], clean(&l[0].s));
                    // x = x + 1  ->  x += 1
                    for op in ["+", "-", "*", "/"] {
                        if let Some(r) = v.strip_prefix(&format!("{n} {op} ")) {
                            let plain = r.chars().all(|c| c.is_alphanumeric() || "._\"".contains(c));
                            if plain {
                                return Some(if r == "1" && op == "+" {
                                    format!("{n}++")
                                } else if r == "1" && op == "-" {
                                    format!("{n}--")
                                } else {
                                    format!("{n} {op}= {r}")
                                });
                            }
                        }
                    }
                    return Some(format!("{n} = {v}"));
                }
                if to.len() == l.len() {
                    let mixed = l.iter().any(|v| to.iter().any(|n| v.s.contains(n.as_str())));
                    if !mixed {
                        return Some(to.iter().zip(&l).map(|(n, v)| format!("{n} = {}", clean(&v.s))).collect::<Vec<_>>().join("; "));
                    }
                    return Some(format!("[{}] = [{}]", to.join(", "), l.iter().map(|v| clean(&v.s)).collect::<Vec<_>>().join(", ")));
                }
                if l.len() == 1 {
                    return Some(format!("[{}] = {}", to.join(", "), clean(&l[0].s)));
                }
                None
            }
        }
    }
    /// From here on, is this name only used like "name == 2"?
    fn only_compared(&self, n: &str) -> bool {
        (self.i..self.v.len()).filter(|i| self.v[*i].k == K::Id && self.v[*i].s == n && self.v[i - 1].s != ".").all(|i| {
            let a = |k: usize| self.v.get(i + k).map(|t| t.s.as_str()).unwrap_or("");
            matches!(a(1), "==" | "~=") && self.v.get(i + 2).is_some_and(|t| t.k == K::Num) || a(1) == "=" && a(2) == "ask" || self.v[i - 1].s == "local"
        })
    }
}

/// The two halves of "c && t", when they were marked.
fn split_and(s: &str) -> Option<(String, String)> {
    let i = s.rfind('\u{1}')?;
    let c = s[..i].replace('\u{1}', "");
    let t = s[i..].trim_start_matches('\u{1}').trim_start().strip_prefix("&&")?.trim_start().to_string();
    Some((c, t))
}
fn sp(g: &str) -> String {
    if g.is_empty() {
        " ".into()
    } else {
        g.into()
    }
}
/// Take out the marks. An ask() whose answers are not compared gives a number, as before.
fn clean(s: &str) -> String {
    let mut s = s.replace('\u{1}', "");
    if s.contains('\u{2}') {
        // asks that were not turned into texts
        s = s.replace('\u{2}', "").replace("ask(", "askNumber(");
    }
    s
}
fn fix_word(n: &str) -> String {
    if crate::js::is_keyword(n) {
        format!("{n}_")
    } else if n.starts_with('_') {
        n.into()
    } else {
        camel(n)
    }
}
/// ask("...", "A", "B"): with its answers marked, when they are plain texts.
fn ask(l: &[Ex], text: &str) -> Ex {
    let plain = |e: &Ex| e.text && e.p == 16 && !e.s.starts_with('(');
    let answers: Vec<String> = match l.len() {
        1 => vec!["\"Yes\"".into(), "\"No\"".into()],
        2 if l[1].s.starts_with('[') => l[1].s.trim_matches(|c| c == '[' || c == ']').split(", ").map(|s| s.to_string()).collect(),
        _ => l[1..].iter().map(|e| e.s.clone()).collect(),
    };
    let ok = !l.is_empty() && (l.len() == 1 || l.len() == 2 && l[1].s.starts_with("[\"") && !l[1].s.contains('\n') || l[1..].iter().all(plain));
    if !ok || text.contains('\n') {
        return ex(format!("askNumber({text})"), 15);
    }
    let q = &l[0].s;
    let marked: Vec<String> = answers.iter().map(|a| format!("\u{2}{a}\u{2}")).collect();
    ex(format!("ask({q}, {})", marked.join(", ")), 15)
}

/// Where a script is from: some names mean something else there.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum From {
    /// Something on a map with settings: `p` was the settings.
    Thing,
    /// An item: `item` was its name.
    Item,
    Other,
}

/// Turn a Lua script into JavaScript. None = it can't be done.
pub fn convert(src: &str, from: From) -> Option<String> {
    let v = lex(src)?;
    let mut c = Conv { v, i: 0, counters: HashSet::new(), own: HashSet::new(), answers: HashMap::new(), from, depth: 0 };
    let mut o = c.block(&[])?;
    o = clean(&o);
    if from == From::Item {
        // these take the item itself, too
        for f in ["take", "give", "has", "count", "wear", "takeOff", "wearing", "useItem", "price"] {
            o = o.replace(&format!("{f}(item.name"), &format!("{f}(item"));
        }
    }
    if src.ends_with('\n') && !o.ends_with('\n') {
        o.push('\n');
    }
    crate::js::compile(&o, crate::js::Mode::Script).is_ok().then_some(o)
}

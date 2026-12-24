//! JavaScript for the scripts of a game.
//!
//! Scripts are written in JavaScript. When a game starts they are compiled to the small
//! virtual machine inside the engine (Lua), which can pause a script anywhere: that is why
//! `say()`, `walk()` and `wait()` simply wait, without `await` or callbacks.
//!
//! Three things are easier than in a browser:
//! - `interact() { ... }` is a function, just like in an object or a class.
//! - `damage: 3` at the top of a script is a setting of the thing it belongs to (see card.rs).
//! - a line that starts with `(` or `[` never belongs to the line before it.

/// Scripts as pictures: sentences you drag together.
#[path = "blocks.rs"]
pub mod blocks;

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Write;
use std::rc::Rc;

/// The helpers that compiled code calls, and the built-in objects (Math, arrays, text...).
pub const RUNTIME: &str = include_str!("js_runtime.lua");

#[derive(Clone, Debug, PartialEq)]
pub struct JsError {
    pub line: u32,
    pub msg: String,
}

type R<T> = Result<T, JsError>;

fn err<T>(line: u32, msg: impl Into<String>) -> R<T> {
    Err(JsError { line, msg: msg.into() })
}

// ---------------------------------------------------------------------------
// Words
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
enum T {
    Num(String),
    Str(String),
    /// Text, then the tokens of a ${...} (none after the last piece).
    Tpl(Vec<(String, Option<Vec<Tok>>)>),
    Id(String),
    P(&'static str),
    Eof,
}

#[derive(Clone, Debug, PartialEq)]
struct Tok {
    t: T,
    line: u32,
    start: usize,
    end: usize,
    /// It is the first one on its line.
    nl: bool,
}

/// Longest first.
const PUNCT: [&str; 55] = [
    ">>>=", "...", "===", "!==", "**=", "<<=", ">>=", ">>>", "&&=", "||=", "??=", "=>", "==", "!=", "<=", ">=", "&&", "||", "??", "?.", "++", "--", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "<<", ">>", "**", "{", "}", "(", ")", "[", "]", ";", ",", "<",
    ">", "+", "-", "*", "/", "%", "&", "|", "^", "!", "~", "?", ":",
];

const KEYWORDS: [&str; 33] = [
    "let", "const", "var", "function", "if", "else", "for", "while", "do", "return", "break", "continue", "switch", "case", "default", "true", "false", "null", "undefined", "this", "new", "typeof", "in", "of", "try", "catch", "finally", "throw", "delete", "void", "class", "async", "await",
];
pub fn is_keyword(w: &str) -> bool {
    KEYWORDS.contains(&w)
}

struct Lexer<'a> {
    s: &'a [u8],
    src: &'a str,
    i: usize,
    line: u32,
}

impl<'a> Lexer<'a> {
    fn at(&self, k: usize) -> u8 {
        *self.s.get(self.i + k).unwrap_or(&0)
    }

    /// All tokens up to the end, or up to the `}` that closes a ${...}.
    fn run(&mut self, inside: bool) -> R<Vec<Tok>> {
        let mut v: Vec<Tok> = vec![];
        let mut depth = 0;
        let mut nl = true;
        loop {
            // spaces and comments
            loop {
                match self.at(0) {
                    b'\n' => {
                        self.line += 1;
                        self.i += 1;
                        nl = true;
                    }
                    b' ' | b'\t' | b'\r' => self.i += 1,
                    b'/' if self.at(1) == b'/' => {
                        while self.i < self.s.len() && self.at(0) != b'\n' {
                            self.i += 1;
                        }
                    }
                    b'/' if self.at(1) == b'*' => {
                        let from = self.line;
                        self.i += 2;
                        while !(self.at(0) == b'*' && self.at(1) == b'/') {
                            if self.i >= self.s.len() {
                                return err(from, "this /* comment never ends. Close it with */");
                            }
                            if self.at(0) == b'\n' {
                                self.line += 1;
                                nl = true;
                            }
                            self.i += 1;
                        }
                        self.i += 2;
                    }
                    0xC2 if self.at(1) == 0xA0 => self.i += 2, // a hard space from a web page
                    0xEF if self.at(1) == 0xBB && self.at(2) == 0xBF => self.i += 3,
                    _ => break,
                }
            }
            let (start, line) = (self.i, self.line);
            if self.i >= self.s.len() {
                if inside {
                    return err(line, "a ${ in this text is never closed with }");
                }
                v.push(Tok { t: T::Eof, line, start, end: start, nl: true });
                return Ok(v);
            }
            let c = self.at(0);
            let t = if c.is_ascii_digit() || c == b'.' && self.at(1).is_ascii_digit() {
                self.number()?
            } else if c == b'"' || c == b'\'' {
                self.text(c)?
            } else if c == b'`' {
                self.template()?
            } else if c.is_ascii_alphabetic() || c == b'_' || c == b'$' || c >= 0x80 {
                let mut it = self.src[self.i..].char_indices();
                let mut n = self.src.len() - self.i;
                for (k, ch) in it.by_ref() {
                    if !(ch.is_alphanumeric() || ch == '_' || ch == '$') {
                        n = k;
                        break;
                    }
                }
                if n == 0 {
                    let ch = self.src[self.i..].chars().next().unwrap_or(' ');
                    let hint = if "“”„".contains(ch) { " Use plain quotes: \"" } else if "‘’".contains(ch) { " Use plain quotes: '" } else { "" };
                    return err(line, format!("I can't read this character: {ch}.{hint}"));
                }
                self.i += n;
                T::Id(self.src[start..self.i].to_string())
            } else {
                let Some(p) = PUNCT.iter().find(|p| self.s[self.i..].starts_with(p.as_bytes())).or_else(|| [".", "="].iter().find(|p| self.s[self.i..].starts_with(p.as_bytes()))) else {
                    return err(line, format!("I can't read this character: {}", c as char));
                };
                // "a ?.5 : 1" is not optional chaining
                let p = if *p == "?." && self.at(2).is_ascii_digit() { "?" } else { *p };
                if inside {
                    if p == "{" {
                        depth += 1;
                    } else if p == "}" {
                        if depth == 0 {
                            self.i += 1;
                            v.push(Tok { t: T::Eof, line, start, end: start, nl: true });
                            return Ok(v);
                        }
                        depth -= 1;
                    }
                }
                self.i += p.len();
                T::P(p)
            };
            v.push(Tok { t, line, start, end: self.i, nl });
            nl = false;
        }
    }

    fn number(&mut self) -> R<T> {
        let start = self.i;
        if self.at(0) == b'0' && matches!(self.at(1), b'x' | b'X' | b'b' | b'B' | b'o' | b'O') {
            let base = match self.at(1) {
                b'x' | b'X' => 16,
                b'b' | b'B' => 2,
                _ => 8,
            };
            self.i += 2;
            let from = self.i;
            while self.at(0).is_ascii_alphanumeric() || self.at(0) == b'_' {
                self.i += 1;
            }
            let digits = self.src[from..self.i].replace('_', "");
            return match u64::from_str_radix(&digits, base) {
                Ok(n) => Ok(T::Num(n.to_string())),
                Err(_) => err(self.line, format!("{} is not a number", &self.src[start..self.i])),
            };
        }
        while self.at(0).is_ascii_digit() || self.at(0) == b'_' {
            self.i += 1;
        }
        if self.at(0) == b'.' {
            self.i += 1;
            while self.at(0).is_ascii_digit() || self.at(0) == b'_' {
                self.i += 1;
            }
        }
        if matches!(self.at(0), b'e' | b'E') && (self.at(1).is_ascii_digit() || matches!(self.at(1), b'+' | b'-') && self.at(2).is_ascii_digit()) {
            self.i += 2;
            while self.at(0).is_ascii_digit() {
                self.i += 1;
            }
        }
        if self.at(0).is_ascii_alphabetic() || self.at(0) == b'_' {
            return err(self.line, "a name can't start with a number");
        }
        Ok(T::Num(self.src[start..self.i].replace('_', "")))
    }

    fn escape(&mut self, out: &mut Vec<u8>) -> R<()> {
        // after the backslash
        let c = self.at(0);
        self.i += 1;
        let mut push = |ch: char| out.extend(ch.to_string().as_bytes());
        match c {
            b'n' => push('\n'),
            b't' => push('\t'),
            b'r' => {}
            b'0' => push('\0'),
            b'b' | b'f' | b'v' => {}
            b'\n' => self.line += 1, // the text goes on in the next line
            b'\r' => {}
            b'u' | b'x' => {
                let (from, to) = if c == b'u' && self.at(0) == b'{' {
                    let from = self.i + 1;
                    while self.at(0) != b'}' && self.i < self.s.len() {
                        self.i += 1;
                    }
                    self.i += 1;
                    (from, self.i - 1)
                } else {
                    let n = if c == b'u' { 4 } else { 2 };
                    let from = self.i;
                    self.i = (self.i + n).min(self.s.len());
                    (from, self.i)
                };
                match self.src.get(from..to).and_then(|h| u32::from_str_radix(h, 16).ok()).and_then(char::from_u32) {
                    Some(ch) => push(ch),
                    None => return err(self.line, "I don't know this \\u character"),
                }
            }
            _ => out.push(c),
        }
        Ok(())
    }

    fn text(&mut self, q: u8) -> R<T> {
        let line = self.line;
        self.i += 1;
        let mut o = vec![];
        loop {
            let c = self.at(0);
            if self.i >= self.s.len() || c == b'\n' {
                return err(line, format!("this text is never closed. Put a {} at the end of it", q as char));
            }
            self.i += 1;
            if c == q {
                break;
            }
            if c == b'\\' {
                self.escape(&mut o)?;
            } else {
                o.push(c);
            }
        }
        Ok(T::Str(String::from_utf8_lossy(&o).into_owned()))
    }

    fn template(&mut self) -> R<T> {
        let line = self.line;
        self.i += 1;
        let mut parts = vec![];
        let mut o = vec![];
        loop {
            let c = self.at(0);
            if self.i >= self.s.len() {
                return err(line, "this text is never closed. Put a ` at the end of it");
            }
            self.i += 1;
            match c {
                b'`' => break,
                b'\\' => self.escape(&mut o)?,
                b'$' if self.at(0) == b'{' => {
                    self.i += 1;
                    let toks = self.run(true)?;
                    parts.push((String::from_utf8_lossy(&std::mem::take(&mut o)).into_owned(), Some(toks)));
                }
                b'\r' => {}
                _ => {
                    if c == b'\n' {
                        self.line += 1;
                    }
                    o.push(c);
                }
            }
        }
        parts.push((String::from_utf8_lossy(&o).into_owned(), None));
        Ok(T::Tpl(parts))
    }
}

fn lex(src: &str) -> R<Vec<Tok>> {
    Lexer { s: src.as_bytes(), src, i: 0, line: 1 }.run(false)
}

// ---------------------------------------------------------------------------
// The tree
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct Ex {
    e: E,
    line: u32,
}

#[derive(Clone, Debug)]
enum E {
    Num(String),
    Str(String),
    Tpl(Vec<(String, Option<Ex>)>),
    Bool(bool),
    Nil,
    This,
    Id(String),
    Arr(Vec<Ex>),
    Obj(Vec<Prop>),
    Fn(Rc<Func>),
    Un(&'static str, Box<Ex>),
    Bin(&'static str, Box<Ex>, Box<Ex>),
    /// && || ??
    Logic(&'static str, Box<Ex>, Box<Ex>),
    If(Box<Ex>, Box<Ex>, Box<Ex>),
    /// "=" or the operator of "+=".
    Set(&'static str, Box<Pat>, Box<Ex>),
    /// ++ and --: (+1 / -1, in front?)
    Step(i32, bool, Box<Pat>),
    Get(Box<Ex>, String, bool),
    At(Box<Ex>, Box<Ex>, bool),
    Call(Box<Ex>, Vec<Ex>, bool),
    New(String, Vec<Ex>),
    Spread(Box<Ex>),
    /// a, b, c
    Seq(Vec<Ex>),
    /// (inside parentheses)
    Par(Box<Ex>),
}

#[derive(Clone, Debug)]
enum Prop {
    Key(String, Ex),
    Computed(Ex, Ex),
    Spread(Ex),
}

/// Something that gets a value.
#[derive(Clone, Debug)]
enum Pat {
    Id(String, u32),
    Member(Ex),
    /// [a, b = 1, , ...rest]
    Arr(Vec<Option<(Pat, Option<Ex>)>>, Option<Box<Pat>>),
    /// {a, b: c = 1, ...rest}
    Obj(Vec<(String, Pat, Option<Ex>)>, Option<Box<Pat>>),
}

#[derive(Clone, Debug)]
struct Func {
    name: String,
    params: Vec<(Pat, Option<Ex>)>,
    rest: Option<Pat>,
    body: Vec<St>,
    arrow: bool,
    /// A function inside an object: `this` is the object.
    method: bool,
}

#[derive(Clone, Debug)]
struct St {
    s: S,
    line: u32,
    /// Where it is in the text: the end of what is before it, its start and its end.
    at: (usize, usize, usize),
}

#[derive(Clone, Debug)]
enum S {
    Let(&'static str, Vec<(Pat, Option<Ex>)>),
    Ex(Ex),
    If(Ex, Vec<St>, Option<Vec<St>>),
    While(Ex, Vec<St>),
    Do(Vec<St>, Ex),
    For(Option<Box<St>>, Option<Ex>, Option<Ex>, Vec<St>),
    /// for (const x of list) / for (const k in thing); kind "" = no let
    Each(bool, &'static str, Pat, Ex, Vec<St>),
    Return(Option<Ex>),
    Break,
    Continue,
    Block(Vec<St>),
    Fn(Rc<Func>),
    Switch(Ex, Vec<(Option<Ex>, Vec<St>)>),
    Try(Vec<St>, Option<(Option<Pat>, Vec<St>)>, Option<Vec<St>>),
    Throw(Ex),
    /// damage: 3 (where it is in the text)
    Setting(String, Ex, (usize, usize)),
    Empty,
}

// ---------------------------------------------------------------------------
// Reading
// ---------------------------------------------------------------------------

struct Parser {
    v: Vec<Tok>,
    i: usize,
    depth: u32,
    /// Put an empty statement at the end of every { }: comments can stand before it (for the blocks).
    ends: bool,
}

fn binary(p: &str) -> Option<(u8, &'static str)> {
    Some(match p {
        "??" => (1, "??"),
        "||" => (2, "||"),
        "&&" => (3, "&&"),
        "|" => (4, "|"),
        "^" => (5, "^"),
        "&" => (6, "&"),
        "==" | "===" => (7, "=="),
        "!=" | "!==" => (7, "~="),
        "<" => (8, "<"),
        ">" => (8, ">"),
        "<=" => (8, "<="),
        ">=" => (8, ">="),
        "in" => (8, "in"),
        "<<" => (9, "<<"),
        ">>" => (9, ">>"),
        ">>>" => (9, ">>>"),
        "+" => (10, "+"),
        "-" => (10, "-"),
        "*" => (11, "*"),
        "/" => (11, "/"),
        "%" => (11, "%"),
        "**" => (12, "^^"),
        _ => return None,
    })
}

impl Parser {
    fn t(&self) -> &T {
        &self.v[self.i].t
    }
    fn tok(&self) -> &Tok {
        &self.v[self.i]
    }
    fn line(&self) -> u32 {
        self.v[self.i].line
    }
    fn peek(&self, k: usize) -> &T {
        &self.v[(self.i + k).min(self.v.len() - 1)].t
    }
    fn next(&mut self) -> Tok {
        let t = self.v[self.i].clone();
        if self.i + 1 < self.v.len() {
            self.i += 1;
        }
        t
    }
    fn is(&self, p: &str) -> bool {
        matches!(self.t(), T::P(q) if *q == p)
    }
    fn is_id(&self, w: &str) -> bool {
        matches!(self.t(), T::Id(q) if q == w)
    }
    fn eat(&mut self, p: &str) -> bool {
        let y = self.is(p);
        if y {
            self.next();
        }
        y
    }
    fn eat_id(&mut self, w: &str) -> bool {
        let y = self.is_id(w);
        if y {
            self.next();
        }
        y
    }
    fn show(&self) -> String {
        match self.t() {
            T::Num(n) => n.clone(),
            T::Str(s) => format!("\"{}\"", s.chars().take(20).collect::<String>()),
            T::Tpl(_) => "a `text`".into(),
            T::Id(s) => s.clone(),
            T::P(p) => p.to_string(),
            T::Eof => "the end of the script".into(),
        }
    }
    /// Words of the old language: say what to write instead.
    fn lua_hint(&self) -> Option<&'static str> {
        Some(match self.t() {
            T::Id(w) => match w.as_str() {
                "then" => "JavaScript has no \"then\". Write: if (...) { ... }",
                "end" => "JavaScript has no \"end\". Blocks go from { to }",
                "local" => "JavaScript has no \"local\". Write: let name = ...",
                "elseif" => "In JavaScript it is: } else if (...) {",
                "not" => "In JavaScript \"not\" is an exclamation mark: !",
                "and" => "In JavaScript \"and\" is &&",
                "or" => "In JavaScript \"or\" is ||",
                "nil" => "In JavaScript it is: null",
                _ => return None,
            },
            T::P("~") => "In JavaScript \"is not\" is !=",
            _ => return None,
        })
    }
    fn need(&mut self, p: &str, what: &str) -> R<()> {
        if self.eat(p) {
            return Ok(());
        }
        if let Some(h) = self.lua_hint() {
            return err(self.line(), h);
        }
        let line = if self.tok().nl && self.i > 0 { self.v[self.i - 1].line } else { self.line() };
        err(line, format!("I expected {p} {what}, but found {}", self.show()))
    }
    fn enter(&mut self) -> R<()> {
        self.depth += 1;
        if self.depth > 180 {
            return err(self.line(), "this is nested too deeply");
        }
        Ok(())
    }

    fn name(&mut self, what: &str) -> R<String> {
        match self.t().clone() {
            T::Id(w) if !is_keyword(&w) || w == "of" || w == "async" => {
                self.next();
                Ok(w)
            }
            T::Id(w) => err(self.line(), format!("\"{w}\" is a word of the language, so it can't be the name of {what}")),
            _ => err(self.line(), format!("I expected the name of {what}, but found {}", self.show())),
        }
    }

    // ---- statements ----

    fn all(&mut self) -> R<Vec<St>> {
        let mut v = vec![];
        while *self.t() != T::Eof {
            if self.is("}") {
                return err(self.line(), "there is one } too many");
            }
            v.push(self.statement(true)?);
            if v.last().is_some_and(|s| matches!(s.s, S::Setting(..))) {
                self.eat(",");
            }
        }
        Ok(v)
    }

    fn block(&mut self, what: &str) -> R<Vec<St>> {
        let from = self.line();
        self.need("{", what)?;
        let mut v = vec![];
        while !self.is("}") {
            if *self.t() == T::Eof {
                return err(from, "this { is never closed. Put a } where it ends");
            }
            v.push(self.statement(false)?);
        }
        if self.ends {
            v.push(St { s: S::Empty, line: self.line(), at: (self.v[self.i - 1].end, self.tok().start, self.tok().start) });
        }
        self.next();
        Ok(v)
    }

    /// A block, or one statement without { }.
    fn body(&mut self) -> R<Vec<St>> {
        if self.is("{") {
            return self.block("");
        }
        if let Some(h) = self.lua_hint() {
            return err(self.line(), h);
        }
        Ok(vec![self.statement(false)?])
    }

    fn end(&mut self) -> R<()> {
        if self.eat(";") || self.is("}") || self.tok().nl || *self.t() == T::Eof {
            return Ok(());
        }
        if let Some(h) = self.lua_hint() {
            return err(self.line(), h);
        }
        err(self.line(), format!("I don't understand \"{}\" here. Is something missing before it?", self.show()))
    }

    /// From `(`: the place of the token after the `)` that closes it.
    fn after_paren(&self, mut i: usize) -> usize {
        let mut d = 0;
        while i < self.v.len() {
            match self.v[i].t {
                T::P("(" | "[" | "{") => d += 1,
                T::P(")" | "]" | "}") => {
                    d -= 1;
                    if d == 0 {
                        return (i + 1).min(self.v.len() - 1);
                    }
                }
                _ => {}
            }
            i += 1;
        }
        self.v.len() - 1
    }

    /// interact() { ... } : a function without the word "function"
    fn is_short_function(&self, top: bool) -> bool {
        let T::Id(w) = self.t() else { return false };
        if is_keyword(w) || *self.peek(1) != T::P("(") {
            return false;
        }
        let k = self.after_paren(self.i + 1);
        self.v[k].t == T::P("{") && (top || !self.v[k].nl)
    }

    fn statement(&mut self, top: bool) -> R<St> {
        self.enter()?;
        let line = self.line();
        let (before, from) = (if self.i > 0 { self.v[self.i - 1].end } else { 0 }, self.tok().start);
        let s = self.statement_in(top)?;
        self.depth -= 1;
        Ok(St { s, line, at: (before, from, self.v[self.i.max(1) - 1].end) })
    }

    fn statement_in(&mut self, top: bool) -> R<S> {
        let line = self.line();
        if self.eat(";") {
            return Ok(S::Empty);
        }
        if self.is("{") {
            return Ok(S::Block(self.block("")?));
        }
        if let T::Id(w) = self.t().clone() {
            let next_paren = *self.peek(1) == T::P("(");
            match w.as_str() {
                "let" | "const" | "var" => {
                    let k = if w == "let" { "let" } else if w == "const" { "const" } else { "var" };
                    self.next();
                    let v = self.declarations(k)?;
                    self.end()?;
                    return Ok(S::Let(k, v));
                }
                "async" if matches!(self.peek(1), T::Id(_)) => {
                    self.next();
                    return self.statement_in(top);
                }
                "function" => {
                    self.next();
                    if self.is("*") {
                        return err(line, "function* is not supported. Scripts can wait by themselves: use wait(1)");
                    }
                    let name = self.name("a function")?;
                    return Ok(S::Fn(Rc::new(self.function(name, false)?)));
                }
                "class" => return err(line, "\"class\" is not supported. Use functions and objects: const cat = { name: \"Tom\", meow() { say(this.name) } }"),
                "import" | "export" if !next_paren => return err(line, "\"import\" and \"export\" are not needed here: functions of the Game script work in every script"),
                "if" => {
                    self.next();
                    let c = self.condition("if")?;
                    let a = self.body()?;
                    let b = if self.eat_id("else") { Some(self.body()?) } else { None };
                    return Ok(S::If(c, a, b));
                }
                "while" => {
                    self.next();
                    let c = self.condition("while")?;
                    return Ok(S::While(c, self.body()?));
                }
                "do" => {
                    self.next();
                    let b = self.body()?;
                    if !self.eat_id("while") {
                        return err(self.line(), "after do { ... } comes: while (...)");
                    }
                    let c = self.condition("while")?;
                    self.eat(";");
                    return Ok(S::Do(b, c));
                }
                "for" => return self.for_loop(),
                "return" => {
                    self.next();
                    let e = if self.is(";") || self.is("}") || self.tok().nl || *self.t() == T::Eof { None } else { Some(self.expr()?) };
                    self.end()?;
                    return Ok(S::Return(e));
                }
                "break" | "continue" => {
                    self.next();
                    self.end()?;
                    return Ok(if w == "break" { S::Break } else { S::Continue });
                }
                "throw" => {
                    self.next();
                    let e = self.expr()?;
                    self.end()?;
                    return Ok(S::Throw(e));
                }
                "try" => {
                    self.next();
                    let b = self.block("after try")?;
                    let mut c = None;
                    if self.eat_id("catch") {
                        let mut p = None;
                        if self.eat("(") {
                            p = Some(self.pattern("the mistake")?);
                            self.need(")", "after the name")?;
                        }
                        c = Some((p, self.block("after catch")?));
                    }
                    let f = if self.eat_id("finally") { Some(self.block("after finally")?) } else { None };
                    if c.is_none() && f.is_none() {
                        return err(line, "after try { ... } comes: catch (e) { ... }");
                    }
                    return Ok(S::Try(b, c, f));
                }
                "switch" => return self.switch(),
                "else" => return err(line, "this else has no if before it"),
                "case" | "default" if *self.peek(1) != T::P("(") => return err(line, format!("\"{w}\" belongs inside switch (...) {{ ... }}")),
                "local" | "elseif" | "end" | "then" if !next_paren => {
                    if let Some(h) = self.lua_hint() {
                        return err(line, h);
                    }
                }
                _ => {}
            }
            // damage: 3
            if *self.peek(1) == T::P(":") {
                if !top {
                    return err(line, format!("\"{w}: ...\" is a setting. Settings stand at the top of the script, outside of the functions"));
                }
                let start = self.tok().start;
                self.next();
                self.next();
                let e = self.assign()?;
                let end = self.v[self.i - 1].end;
                if !self.is(",") {
                    self.end()?;
                }
                return Ok(S::Setting(w, e, (start, end)));
            }
            if self.is_short_function(top) {
                self.next();
                return Ok(S::Fn(Rc::new(self.function(w, false)?)));
            }
        }
        let e = self.expr()?;
        self.end()?;
        Ok(S::Ex(e))
    }

    fn condition(&mut self, word: &str) -> R<Ex> {
        if !self.is("(") {
            return err(self.line(), format!("write {word} with round brackets: {word} (...) {{ ... }}"));
        }
        self.next();
        let e = self.expr()?;
        if let E::Set("=", ..) = e.e {
            return err(e.line, "one = sets a value. To compare, use == (two of them)");
        }
        self.need(")", &format!("at the end of {word} (...)"))?;
        Ok(e)
    }

    fn declarations(&mut self, kind: &str) -> R<Vec<(Pat, Option<Ex>)>> {
        let mut v = vec![];
        loop {
            let p = self.pattern("a variable")?;
            let e = if self.eat("=") { Some(self.assign()?) } else { None };
            if e.is_none() && (kind == "const" || !matches!(p, Pat::Id(..))) && !self.is_id("of") && !self.is_id("in") {
                return err(self.line(), "it needs a value: write = and the value after the name");
            }
            v.push((p, e));
            if !self.eat(",") {
                return Ok(v);
            }
        }
    }

    fn pattern(&mut self, what: &str) -> R<Pat> {
        let line = self.line();
        if self.eat("[") {
            let mut v = vec![];
            let mut rest = None;
            while !self.eat("]") {
                if self.eat(",") {
                    v.push(None);
                    continue;
                }
                if self.eat("...") {
                    rest = Some(Box::new(self.pattern(what)?));
                } else {
                    let p = self.pattern(what)?;
                    let d = if self.eat("=") { Some(self.assign()?) } else { None };
                    v.push(Some((p, d)));
                }
                if !self.eat(",") && !self.is("]") {
                    return err(self.line(), "I expected , or ] here");
                }
            }
            return Ok(Pat::Arr(v, rest));
        }
        if self.eat("{") {
            let mut v = vec![];
            let mut rest = None;
            while !self.eat("}") {
                if self.eat("...") {
                    rest = Some(Box::new(self.pattern(what)?));
                } else {
                    let key = match self.next().t {
                        T::Id(w) | T::Str(w) | T::Num(w) => w,
                        _ => return err(line, "I expected a name here"),
                    };
                    let p = if self.eat(":") { self.pattern(what)? } else { Pat::Id(key.clone(), line) };
                    let d = if self.eat("=") { Some(self.assign()?) } else { None };
                    v.push((key, p, d));
                }
                if !self.eat(",") && !self.is("}") {
                    return err(self.line(), "I expected , or } here");
                }
            }
            return Ok(Pat::Obj(v, rest));
        }
        Ok(Pat::Id(self.name(what)?, line))
    }

    fn for_loop(&mut self) -> R<S> {
        self.next();
        self.eat_id("await");
        if !self.eat("(") {
            return err(self.line(), "write for with round brackets: for (let i = 0; i < 3; i++) { ... }");
        }
        let line = self.line();
        let mut init = None;
        if self.eat(";") {
        } else if let Some(k) = ["let", "const", "var"].iter().find(|k| self.is_id(k)) {
            self.next();
            let v = self.declarations(k)?;
            for (word, of) in [("of", true), ("in", false)] {
                if v.len() == 1 && v[0].1.is_none() && self.eat_id(word) {
                    let list = self.expr()?;
                    self.need(")", "at the end of for (...)")?;
                    let p = v.into_iter().next().map(|x| x.0).unwrap_or(Pat::Id("_".into(), line));
                    return Ok(S::Each(of, k, p, list, self.body()?));
                }
            }
            init = Some(Box::new(St { s: S::Let(k, v), line, at: (0, 0, 0) }));
            self.need(";", "after the first part of for (...)")?;
        } else {
            // for (x of list) without let
            if let (T::Id(n), T::Id(w)) = (self.t().clone(), self.peek(1).clone()) {
                if w == "of" || w == "in" {
                    self.next();
                    self.next();
                    let list = self.expr()?;
                    self.need(")", "at the end of for (...)")?;
                    return Ok(S::Each(w == "of", "let", Pat::Id(n, line), list, self.body()?));
                }
            }
            init = Some(Box::new(St { s: S::Ex(self.expr()?), line, at: (0, 0, 0) }));
            self.need(";", "after the first part of for (...)")?;
        }
        let c = if self.is(";") { None } else { Some(self.expr()?) };
        self.need(";", "after the second part of for (...)")?;
        let u = if self.is(")") { None } else { Some(self.expr()?) };
        self.need(")", "at the end of for (...)")?;
        Ok(S::For(init, c, u, self.body()?))
    }

    fn switch(&mut self) -> R<S> {
        self.next();
        let e = self.condition("switch")?;
        self.need("{", "after switch (...)")?;
        let mut cases = vec![];
        while !self.eat("}") {
            let test = if self.eat_id("case") {
                Some(self.expr()?)
            } else if self.eat_id("default") {
                None
            } else {
                return err(self.line(), "inside switch comes: case \"something\":");
            };
            self.need(":", "after case")?;
            let mut body = vec![];
            while !self.is("}") && !self.is_id("case") && !(self.is_id("default") && *self.peek(1) == T::P(":")) {
                if *self.t() == T::Eof {
                    return err(self.line(), "this switch is never closed. Put a } where it ends");
                }
                body.push(self.statement(false)?);
            }
            cases.push((test, body));
        }
        Ok(S::Switch(e, cases))
    }

    /// From the `(` of a function to the end of its body.
    fn function(&mut self, name: String, method: bool) -> R<Func> {
        self.need("(", "after the name of the function")?;
        let (params, rest) = self.params()?;
        let body = self.block(&format!("where the function {name} begins"))?;
        Ok(Func { name, params, rest, body, arrow: false, method })
    }

    fn params(&mut self) -> R<(Vec<(Pat, Option<Ex>)>, Option<Pat>)> {
        let mut v = vec![];
        let mut rest = None;
        while !self.eat(")") {
            if self.eat("...") {
                rest = Some(self.pattern("a value")?);
            } else {
                let p = self.pattern("a value")?;
                let d = if self.eat("=") { Some(self.assign()?) } else { None };
                v.push((p, d));
            }
            if !self.eat(",") && !self.is(")") {
                return err(self.line(), "I expected , or ) between the names of a function");
            }
        }
        Ok((v, rest))
    }

    // ---- expressions ----

    fn expr(&mut self) -> R<Ex> {
        let e = self.assign()?;
        if !self.is(",") {
            return Ok(e);
        }
        let line = e.line;
        let mut v = vec![e];
        while self.eat(",") {
            v.push(self.assign()?);
        }
        Ok(Ex { e: E::Seq(v), line })
    }

    fn is_arrow(&self) -> bool {
        match self.t() {
            T::Id(w) if !is_keyword(w) => *self.peek(1) == T::P("=>"),
            T::P("(") => self.v[self.after_paren(self.i)].t == T::P("=>"),
            _ => false,
        }
    }

    fn assign(&mut self) -> R<Ex> {
        self.enter()?;
        let r = self.assign_in();
        self.depth -= 1;
        r
    }

    fn assign_in(&mut self) -> R<Ex> {
        let line = self.line();
        if self.is_id("async") && (matches!(self.peek(1), T::Id(_)) || *self.peek(1) == T::P("(")) {
            self.next();
        }
        if self.is_arrow() {
            let (params, rest) = if self.eat("(") { self.params()? } else { (vec![(Pat::Id(self.name("a value")?, line), None)], None) };
            self.need("=>", "after the names")?;
            let body = if self.is("{") {
                self.block("")?
            } else {
                let l = self.line();
                vec![St { s: S::Return(Some(self.assign()?)), line: l, at: (0, 0, 0) }]
            };
            return Ok(Ex { e: E::Fn(Rc::new(Func { name: String::new(), params, rest, body, arrow: true, method: false })), line });
        }
        let left = self.ternary()?;
        let op = match self.t() {
            T::P(p) => match *p {
                "=" => "=",
                "+=" => "+",
                "-=" => "-",
                "*=" => "*",
                "/=" => "/",
                "%=" => "%",
                "**=" => "^^",
                "&=" => "&",
                "|=" => "|",
                "^=" => "^",
                "<<=" => "<<",
                ">>=" => ">>",
                ">>>=" => ">>>",
                "&&=" => "&&",
                "||=" => "||",
                "??=" => "??",
                _ => return Ok(left),
            },
            _ => return Ok(left),
        };
        let l = self.line();
        self.next();
        let to = self.to_pattern(left, op == "=", l)?;
        let v = self.assign()?;
        Ok(Ex { e: E::Set(op, Box::new(to), Box::new(v)), line })
    }

    fn to_pattern(&self, e: Ex, plain: bool, line: u32) -> R<Pat> {
        match e.e {
            E::Id(n) => Ok(Pat::Id(n, e.line)),
            E::Get(_, _, false) | E::At(_, _, false) => Ok(Pat::Member(e)),
            E::Arr(v) if plain => {
                let mut o = vec![];
                let mut rest = None;
                for x in v {
                    match x.e {
                        E::Spread(r) => rest = Some(Box::new(self.to_pattern(*r, true, line)?)),
                        E::Nil => o.push(None),
                        E::Set("=", p, d) => o.push(Some((*p, Some(*d)))),
                        _ => o.push(Some((self.to_pattern(x, true, line)?, None))),
                    }
                }
                Ok(Pat::Arr(o, rest))
            }
            E::Obj(v) if plain => {
                let mut o = vec![];
                let mut rest = None;
                for x in v {
                    match x {
                        Prop::Spread(r) => rest = Some(Box::new(self.to_pattern(r, true, line)?)),
                        Prop::Key(k, Ex { e: E::Set("=", p, d), .. }) => o.push((k, *p, Some(*d))),
                        Prop::Key(k, x) => o.push((k, self.to_pattern(x, true, line)?, None)),
                        Prop::Computed(k, _) => return err(k.line, "only plain names work here"),
                    }
                }
                Ok(Pat::Obj(o, rest))
            }
            _ => err(line, "only a variable (or a part of something, like player.gold) can get a value with ="),
        }
    }

    fn ternary(&mut self) -> R<Ex> {
        let line = self.line();
        let c = self.binary(1)?;
        if !self.eat("?") {
            return Ok(c);
        }
        let a = self.assign()?;
        self.need(":", "in condition ? this : that")?;
        let b = self.assign()?;
        Ok(Ex { e: E::If(Box::new(c), Box::new(a), Box::new(b)), line })
    }

    fn binary(&mut self, min: u8) -> R<Ex> {
        let mut left = self.unary()?;
        loop {
            let op = match self.t() {
                T::P(p) => binary(p),
                T::Id(w) if w == "in" => binary("in"),
                T::Id(w) if w == "instanceof" => return err(self.line(), "\"instanceof\" is not supported"),
                T::Id(w) if matches!(w.as_str(), "and" | "or" | "not") && !self.tok().nl => {
                    return err(self.line(), self.lua_hint().unwrap_or_default());
                }
                _ => None,
            };
            let Some((p, op)) = op.filter(|o| o.0 >= min) else { return Ok(left) };
            // "for (const k in ...)" never gets here: declarations stop before "in"
            let line = self.line();
            self.next();
            let right = self.binary(if op == "^^" { p } else { p + 1 })?;
            let (l, r) = (Box::new(left), Box::new(right));
            left = Ex { e: if p <= 3 { E::Logic(op, l, r) } else { E::Bin(op, l, r) }, line };
        }
    }

    fn unary(&mut self) -> R<Ex> {
        self.enter()?;
        let r = self.unary_in();
        self.depth -= 1;
        r
    }

    fn unary_in(&mut self) -> R<Ex> {
        let line = self.line();
        let op = match self.t() {
            T::P("!") => "!",
            T::P("-") => "-",
            T::P("+") => "+",
            T::P("~") => "~",
            T::P("++") => "++",
            T::P("--") => "--",
            T::Id(w) if w == "typeof" => "typeof",
            T::Id(w) if w == "delete" => "delete",
            T::Id(w) if w == "void" => "void",
            T::Id(w) if w == "await" => "await",
            _ => return self.postfix(),
        };
        self.next();
        if op == "~" && self.is("=") {
            return err(line, "In JavaScript \"is not\" is !=");
        }
        let e = self.unary()?;
        if op == "await" {
            return Ok(e); // everything waits by itself
        }
        if op == "++" || op == "--" {
            let p = self.to_pattern(e, false, line)?;
            return Ok(Ex { e: E::Step(if op == "++" { 1 } else { -1 }, true, Box::new(p)), line });
        }
        Ok(Ex { e: E::Un(op, Box::new(e)), line })
    }

    fn postfix(&mut self) -> R<Ex> {
        let e = self.chain()?;
        if (self.is("++") || self.is("--")) && !self.tok().nl {
            let line = self.line();
            let k = if self.is("++") { 1 } else { -1 };
            self.next();
            let p = self.to_pattern(e, false, line)?;
            return Ok(Ex { e: E::Step(k, false, Box::new(p)), line });
        }
        Ok(e)
    }

    fn args(&mut self) -> R<Vec<Ex>> {
        let from = self.line();
        let mut v = vec![];
        while !self.eat(")") {
            if *self.t() == T::Eof {
                return err(from, "this ( is never closed. Put a ) where it ends");
            }
            let line = self.line();
            v.push(if self.eat("...") { Ex { e: E::Spread(Box::new(self.assign()?)), line } } else { self.assign()? });
            if !self.eat(",") && !self.is(")") {
                if let Some(h) = self.lua_hint() {
                    return err(self.line(), h);
                }
                if self.tok().nl {
                    return err(from, "this ( is never closed. Put a ) where it ends");
                }
                return err(self.line(), format!("I expected , or ) but found {}", self.show()));
            }
        }
        Ok(v)
    }

    fn chain(&mut self) -> R<Ex> {
        let mut e = self.primary()?;
        loop {
            let line = self.line();
            let nl = self.tok().nl;
            if self.eat(".") {
                let T::Id(w) = self.next().t else { return err(line, "after a dot comes a name, like player.health") };
                e = Ex { e: E::Get(Box::new(e), w, false), line };
            } else if self.eat("?.") {
                if self.eat("(") {
                    e = Ex { e: E::Call(Box::new(e), self.args()?, true), line };
                } else if self.eat("[") {
                    let k = self.expr()?;
                    self.need("]", "after the place in the list")?;
                    e = Ex { e: E::At(Box::new(e), Box::new(k), true), line };
                } else {
                    let T::Id(w) = self.next().t else { return err(line, "after ?. comes a name") };
                    e = Ex { e: E::Get(Box::new(e), w, true), line };
                }
            } else if self.is("(") && !nl {
                self.next();
                e = Ex { e: E::Call(Box::new(e), self.args()?, false), line };
            } else if self.is("[") && !nl {
                self.next();
                let k = self.expr()?;
                self.need("]", "after the place in the list")?;
                e = Ex { e: E::At(Box::new(e), Box::new(k), false), line };
            } else {
                return Ok(e);
            }
        }
    }

    fn primary(&mut self) -> R<Ex> {
        let line = self.line();
        let ok = |e| Ok(Ex { e, line });
        if self.is_id("function") {
            self.next();
            let name = if let T::Id(_) = self.t() { self.name("a function")? } else { String::new() };
            let mut f = self.function(name, true)?;
            f.name = String::new();
            return ok(E::Fn(Rc::new(f)));
        }
        if self.is_id("new") {
            self.next();
            let name = match self.next().t {
                T::Id(w) => w,
                _ => return err(line, "after new comes a name"),
            };
            let args = if self.eat("(") { self.args()? } else { vec![] };
            if !matches!(name.as_str(), "Array" | "Error" | "Object" | "Map" | "Set") {
                return err(line, format!("\"new {name}\" is not supported. Make an object like this: {{ name: \"Tom\", health: 3 }}"));
            }
            if name == "Map" || name == "Set" {
                return err(line, format!("\"new {name}\" is not supported. An object {{ }} or a list [ ] does the same"));
            }
            return ok(E::New(name, args));
        }
        if let Some(h) = self.lua_hint() {
            if *self.peek(1) != T::P("(") && *self.peek(1) != T::P(".") {
                return err(line, h);
            }
        }
        let t = self.next();
        match t.t {
            T::Num(n) => ok(E::Num(n)),
            T::Str(s) => ok(E::Str(s)),
            T::Tpl(parts) => {
                let mut v = vec![];
                for (s, toks) in parts {
                    let e = match toks {
                        Some(toks) => {
                            let mut p = Parser { v: toks, i: 0, depth: self.depth, ends: self.ends };
                            if *p.t() == T::Eof {
                                return err(line, "there is nothing in ${ }");
                            }
                            let e = p.expr()?;
                            if *p.t() != T::Eof {
                                return err(p.line(), format!("I don't understand \"{}\" in ${{ }}", p.show()));
                            }
                            Some(e)
                        }
                        None => None,
                    };
                    v.push((s, e));
                }
                ok(E::Tpl(v))
            }
            T::Id(w) => match w.as_str() {
                "true" => ok(E::Bool(true)),
                "false" => ok(E::Bool(false)),
                "null" | "undefined" => ok(E::Nil),
                "this" => ok(E::This),
                _ if is_keyword(&w) && w != "of" && w != "async" => err(line, format!("I didn't expect \"{w}\" here")),
                _ => ok(E::Id(w)),
            },
            T::P("(") => {
                let e = self.expr()?;
                self.need(")", "to close the (")?;
                ok(E::Par(Box::new(e)))
            }
            T::P("[") => {
                let mut v = vec![];
                while !self.eat("]") {
                    if *self.t() == T::Eof {
                        return err(line, "this [ is never closed. Put a ] where the list ends");
                    }
                    let l = self.line();
                    if self.eat(",") {
                        v.push(Ex { e: E::Nil, line: l });
                        continue;
                    }
                    v.push(if self.eat("...") { Ex { e: E::Spread(Box::new(self.assign()?)), line: l } } else { self.assign()? });
                    if !self.eat(",") && !self.is("]") {
                        return err(self.line(), format!("I expected , or ] in this list, but found {}", self.show()));
                    }
                }
                ok(E::Arr(v))
            }
            T::P("{") => self.object(line),
            T::P("/") | T::P("/=") => err(line, "/search patterns/ are not supported. Use text.includes(\"...\")"),
            T::Eof => {
                let l = if self.i > 0 { self.v[self.i - 1].line } else { line };
                err(l, "the script ends too early: something is missing here")
            }
            T::P(p) => err(line, format!("I didn't expect {p} here")),
        }
    }

    fn object(&mut self, from: u32) -> R<Ex> {
        let mut v = vec![];
        while !self.eat("}") {
            let line = self.line();
            if *self.t() == T::Eof {
                return err(from, "this { is never closed. Put a } where it ends");
            }
            if self.eat("...") {
                v.push(Prop::Spread(self.assign()?));
            } else if self.eat("[") {
                let k = self.expr()?;
                self.need("]", "after the name")?;
                self.need(":", "after the name")?;
                v.push(Prop::Computed(k, self.assign()?));
            } else {
                if self.is_id("async") && matches!(self.peek(1), T::Id(_)) {
                    self.next();
                }
                let (key, id) = match self.next().t {
                    T::Id(w) => (w.clone(), Some(w)),
                    T::Str(w) => (w, None),
                    T::Num(w) => (w, None),
                    _ => return err(line, "I expected a name here, like { health: 3 }"),
                };
                if self.is("(") {
                    let f = self.function(key.clone(), true)?;
                    v.push(Prop::Key(key, Ex { e: E::Fn(Rc::new(f)), line }));
                } else if self.eat(":") {
                    v.push(Prop::Key(key, self.assign()?));
                } else if let (Some(w), true) = (id, self.is(",") || self.is("}")) {
                    v.push(Prop::Key(key, Ex { e: E::Id(w), line }));
                } else {
                    return err(line, format!("I expected : after \"{key}\", like {{ {key}: 3 }}"));
                }
            }
            if !self.eat(",") && !self.is("}") {
                return err(self.line(), format!("I expected , or }} but found {}", self.show()));
            }
        }
        Ok(Ex { e: E::Obj(v), line: from })
    }
}

fn parse(src: &str) -> R<Vec<St>> {
    Parser { v: lex(src)?, i: 0, depth: 0, ends: false }.all()
}

// ---------------------------------------------------------------------------
// Writing
// ---------------------------------------------------------------------------

/// Words that mean something else in the machine below.
const RESERVED: [&str; 14] = ["and", "elseif", "end", "goto", "local", "nil", "not", "or", "repeat", "then", "until", "_ENV", "self", "__me"];
/// API functions that work a little differently in JavaScript.
const OTHER: [(&str, &str); 7] = [("ask", "__js_ask"), ("say", "__js_say"), ("notify", "__js_notify"), ("spot", "__js_spot"), ("pos", "__js_pos"), ("toss", "__js_toss"), ("askNumber", "ask")];

fn safe_name(n: &str) -> String {
    let mut o = String::new();
    for c in n.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            o.push(c);
        } else {
            let _ = write!(o, "_{:x}_", c as u32);
        }
    }
    if RESERVED.contains(&n) {
        o.push_str("_js");
    }
    o
}

/// A text for the machine below.
pub fn quote(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c if (c as u32) < 32 || c == '\u{7f}' => {
                let _ = write!(o, "\\{:03}", c as u32);
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

#[derive(Clone)]
struct Name {
    constant: bool,
}

struct Gen {
    scopes: Vec<HashMap<String, Name>>,
    /// Names that this script doesn't have itself: (name, line).
    free: Vec<(String, u32)>,
    next: u32,
    /// Where break and continue go: (number, is it a switch?). None = a new function starts here.
    loops: Vec<Option<(u32, bool)>>,
    /// How many try blocks deep inside this function (return has to carry on through them).
    tries: Vec<u32>,
    /// Does `this` mean the object of a method (true) or the thing the script belongs to?
    this: Vec<bool>,
}

fn simple(e: &Ex) -> bool {
    match &e.e {
        E::Num(_) | E::Str(_) | E::Bool(_) | E::Nil | E::Id(_) | E::This => true,
        E::Un("-", a) => matches!(a.e, E::Num(_)),
        E::Par(a) => simple(a),
        _ => false,
    }
}
fn is_bool(e: &Ex) -> bool {
    match &e.e {
        E::Bool(_) | E::Un("!" | "delete", _) => true,
        E::Bin(op, ..) => matches!(*op, "==" | "~=" | "<" | ">" | "<=" | ">=" | "in"),
        E::Logic(op, a, b) => *op != "??" && is_bool(a) && is_bool(b),
        E::Par(a) => is_bool(a),
        _ => false,
    }
}
fn is_num(e: &Ex) -> bool {
    match &e.e {
        E::Num(_) | E::Step(..) => true,
        E::Un(op, _) => matches!(*op, "-" | "+" | "~"),
        E::Bin(op, a, b) => matches!(*op, "-" | "*" | "/" | "%" | "^^" | "&" | "|" | "^" | "<<" | ">>" | ">>>") || *op == "+" && is_num(a) && is_num(b),
        E::Par(a) => is_num(a),
        _ => false,
    }
}
/// Has it a ?. in its chain?
fn optional(e: &Ex) -> bool {
    match &e.e {
        E::Get(a, _, o) | E::At(a, _, o) | E::Call(a, _, o) => *o || optional(a),
        _ => false,
    }
}
/// Does a function use `this` itself (not in a function inside it that has its own)?
fn uses_this(body: &[St]) -> bool {
    // the text of the tree is enough: a `this` too many costs nothing
    format!("{body:?}").contains("This")
}

fn var_names(b: &[St], out: &mut Vec<String>) {
    for s in b {
        match &s.s {
            S::Let("var", v) => v.iter().for_each(|(p, _)| pat_names(p, out)),
            S::If(_, a, b) => {
                var_names(a, out);
                if let Some(b) = b {
                    var_names(b, out);
                }
            }
            S::While(_, b) | S::Do(b, _) | S::Block(b) => var_names(b, out),
            S::For(i, _, _, b) => {
                if let Some(i) = i {
                    var_names(std::slice::from_ref(i), out);
                }
                var_names(b, out);
            }
            S::Each(_, k, p, _, b) => {
                if *k == "var" {
                    pat_names(p, out);
                }
                var_names(b, out);
            }
            S::Switch(_, c) => c.iter().for_each(|c| var_names(&c.1, out)),
            S::Try(a, b, c) => {
                var_names(a, out);
                if let Some((_, b)) = b {
                    var_names(b, out);
                }
                if let Some(c) = c {
                    var_names(c, out);
                }
            }
            _ => {}
        }
    }
}
fn pat_names(p: &Pat, out: &mut Vec<String>) {
    match p {
        Pat::Id(n, _) => out.push(n.clone()),
        Pat::Member(_) => {}
        Pat::Arr(v, r) => {
            v.iter().flatten().for_each(|x| pat_names(&x.0, out));
            if let Some(r) = r {
                pat_names(r, out);
            }
        }
        Pat::Obj(v, r) => {
            v.iter().for_each(|x| pat_names(&x.1, out));
            if let Some(r) = r {
                pat_names(r, out);
            }
        }
    }
}

impl Gen {
    fn fresh(&mut self) -> u32 {
        self.next += 1;
        self.next
    }
    fn find(&self, n: &str) -> Option<&Name> {
        self.scopes.iter().rev().find_map(|s| s.get(n))
    }
    fn declare(&mut self, n: &str, constant: bool) {
        if let Some(s) = self.scopes.last_mut() {
            s.insert(n.to_string(), Name { constant });
        }
    }
    fn id(&mut self, n: &str, line: u32) -> String {
        if self.find(n).is_none() {
            self.free.push((n.to_string(), line));
            if let Some((_, o)) = OTHER.iter().find(|o| o.0 == n) {
                return o.to_string();
            }
            if n == "NaN" {
                return "(0/0)".into();
            }
            if n.chars().any(|c| c.is_ascii_uppercase()) {
                let old = crate::lua_to_js::snake(n);
                if crate::script::is_api(&old) {
                    return old;
                }
            }
            if n == "Infinity" {
                return "(1/0)".into();
            }
        }
        safe_name(n)
    }

    /// Statements in a scope of their own. `extra`: names that are already there (parameters).
    fn stmts(&mut self, b: &[St], o: &mut String, extra: &[(String, bool)], function: bool, top: bool) -> R<()> {
        self.scopes.push(HashMap::new());
        for (n, c) in extra {
            self.declare(n, *c);
        }
        let mut names: Vec<String> = vec![];
        if function {
            let mut vars = vec![];
            var_names(b, &mut vars);
            for n in vars {
                if self.scopes.last().is_some_and(|s| !s.contains_key(&n)) {
                    self.declare(&n, false);
                    names.push(n);
                }
            }
        }
        for s in b {
            match &s.s {
                S::Let(k, v) if *k != "var" => {
                    for (p, _) in v {
                        let mut ns = vec![];
                        pat_names(p, &mut ns);
                        for n in ns {
                            if self.scopes.last().is_some_and(|s| s.contains_key(&n)) && !extra.iter().any(|e| e.0 == n) {
                                return err(s.line, format!("there are two things called \"{n}\" here. Give one of them another name, or leave out the second {k}"));
                            }
                            self.declare(&n, *k == "const");
                            names.push(n);
                        }
                    }
                }
                S::Fn(f) => {
                    self.declare(&f.name, false);
                    names.push(f.name.clone());
                }
                _ => {}
            }
        }
        if !top && !names.is_empty() {
            names.sort();
            names.dedup();
            let l: Vec<String> = names.iter().map(|n| safe_name(n)).collect();
            for c in l.chunks(100) {
                let _ = write!(o, "local {} ", c.join(","));
            }
        }
        // functions first: they can be called before the line where they stand
        for s in b {
            if let S::Fn(f) = &s.s {
                let code = self.func(f)?;
                let _ = write!(o, "\x01{}\n{}={code}; ", s.line, safe_name(&f.name));
            }
        }
        for s in b {
            if !matches!(s.s, S::Fn(_) | S::Empty) {
                let _ = write!(o, "\x01{}\n", s.line);
                self.stmt(s, o)?;
                o.push_str("; ");
            }
        }
        self.scopes.pop();
        Ok(())
    }

    fn block(&mut self, b: &[St], o: &mut String) -> R<()> {
        self.stmts(b, o, &[], false, false)
    }

    fn func(&mut self, f: &Func) -> R<String> {
        let mut o = String::from("function(");
        let mut names: Vec<(String, bool)> = vec![];
        let mut head = String::new();
        let mut unpack: Vec<(String, &Pat)> = vec![];
        let mut params = vec![];
        for (p, d) in &f.params {
            let n = match p {
                Pat::Id(n, _) => {
                    names.push((n.clone(), false));
                    safe_name(n)
                }
                _ => {
                    let n = format!("_p{}", self.fresh());
                    unpack.push((n.clone(), p));
                    let mut ns = vec![];
                    pat_names(p, &mut ns);
                    names.extend(ns.into_iter().map(|n| (n, false)));
                    n
                }
            };
            params.push((n, d));
        }
        if let Some(r) = &f.rest {
            pat_names(r, &mut Vec::new());
            let mut ns = vec![];
            pat_names(r, &mut ns);
            names.extend(ns.into_iter().map(|n| (n, false)));
        }
        let mut list: Vec<String> = params.iter().map(|p| p.0.clone()).collect();
        if f.rest.is_some() {
            list.push("...".into());
        }
        o.push_str(&list.join(","));
        o.push(')');
        // default values and { a, b } parameters see the parameters before them
        self.scopes.push(names.iter().map(|(n, c)| (n.clone(), Name { constant: *c })).collect());
        self.loops.push(None);
        self.tries.push(0);
        let own = !f.arrow && f.method;
        if own {
            self.this.push(true);
            if uses_this(&f.body) {
                head.push_str("local this=__take_this() ");
            }
        } else if !f.arrow {
            self.this.push(false);
        }
        for (n, d) in &params {
            if let Some(d) = d {
                let v = self.ex(d)?;
                let _ = write!(head, "if {n}==nil then {n}={v} end ");
            }
        }
        let locals: Vec<String> = {
            let mut ns = vec![];
            unpack.iter().for_each(|(_, p)| pat_names(p, &mut ns));
            if let Some(r) = &f.rest {
                pat_names(r, &mut ns);
            }
            ns.iter().map(|n| safe_name(n)).collect()
        };
        if !locals.is_empty() {
            let _ = write!(head, "local {} ", locals.join(","));
        }
        for (n, p) in unpack {
            self.give(p, &n, &mut head, true)?;
        }
        if let Some(r) = &f.rest {
            let t = format!("_r{}", self.fresh());
            let _ = write!(head, "local {t}=__arr({{...}},select('#',...)) ");
            self.give(r, &t, &mut head, true)?;
        }
        o.push(' ');
        o.push_str(&head);
        self.scopes.pop();
        self.stmts(&f.body, &mut o, &names, true, false)?;
        if !f.arrow {
            self.this.pop();
        }
        self.tries.pop();
        self.loops.pop();
        o.push_str("end");
        Ok(o)
    }

    /// Put the value `v` (a name of the machine) into a pattern.
    fn give(&mut self, p: &Pat, v: &str, o: &mut String, first: bool) -> R<()> {
        match p {
            Pat::Id(n, line) => {
                if !first && self.find(n).is_some_and(|x| x.constant) {
                    return err(*line, format!("\"{n}\" is a const: it can't change. Write \"let {n}\" where it is made"));
                }
                let id = if self.find(n).is_some() { safe_name(n) } else { self.id(n, *line) };
                let _ = write!(o, "{id}={v} ");
            }
            Pat::Member(e) => {
                let (a, k) = self.member(e)?;
                let _ = write!(o, "__set({a},{k},{v}) ");
            }
            Pat::Arr(list, rest) => {
                for (i, x) in list.iter().enumerate() {
                    if let Some((p, d)) = x {
                        self.part(p, d, &format!("__get({v},{i})"), o, first)?;
                    }
                }
                if let Some(r) = rest {
                    let t = format!("__call({v},\"slice\",{})", list.len());
                    self.give(r, &t, o, first)?;
                }
            }
            Pat::Obj(list, rest) => {
                for (key, p, d) in list {
                    self.part(p, d, &format!("__get({v},{})", quote(key)), o, first)?;
                }
                if let Some(r) = rest {
                    let ks: Vec<String> = list.iter().map(|x| quote(&x.0)).collect();
                    let t = format!("__without({v},{{{}}})", ks.join(","));
                    self.give(r, &t, o, first)?;
                }
            }
        }
        Ok(())
    }
    fn part(&mut self, p: &Pat, d: &Option<Ex>, v: &str, o: &mut String, first: bool) -> R<()> {
        let t = format!("_v{}", self.fresh());
        let _ = write!(o, "do local {t}={v} ");
        if let Some(d) = d {
            let d = self.ex(d)?;
            let _ = write!(o, "if {t}==nil then {t}={d} end ");
        }
        self.give(p, &t, o, first)?;
        o.push_str("end ");
        Ok(())
    }

    /// The owner and the key of player.gold or list[i].
    fn member(&mut self, e: &Ex) -> R<(String, String)> {
        match &e.e {
            E::Get(a, n, _) => Ok((self.ex(a)?, quote(n))),
            E::At(a, k, _) => Ok((self.ex(a)?, self.ex(k)?)),
            _ => err(e.line, "this can't get a value"),
        }
    }

    fn math(&self, op: &str, a: &str, b: &str, nums: bool) -> String {
        match op {
            "+" if !nums => format!("__add({a},{b})"),
            "+n" => format!("({a}+{b})"),
            "%" => format!("__mod({a},{b})"),
            "^^" => format!("({a}^{b})"),
            "&" | "|" | "^" | "<<" | ">>" | ">>>" => format!("__bits(\"{op}\",{a},{b})"),
            "/" => format!("({a}/{b})"),
            _ => format!("({a}{op}{b})"),
        }
    }

    /// A value with += and friends.
    fn combined(&mut self, op: &str, old: &str, v: &Ex) -> R<String> {
        Ok(match op {
            "&&" => {
                let v = self.ex(v)?;
                format!("__and({old},function() return {v} end)")
            }
            "||" => {
                let v = self.ex(v)?;
                format!("__or({old},function() return {v} end)")
            }
            "??" => {
                let v = self.ex(v)?;
                format!("__nn({old},function() return {v} end)")
            }
            _ => {
                let v = self.ex(v)?;
                self.math(op, old, &v, false)
            }
        })
    }

    /// x = v, x += v, x++ as a statement. `last`: the name that keeps the value afterwards.
    fn assign(&mut self, op: &str, p: &Pat, v: &Ex, o: &mut String, keep: Option<(&str, bool)>) -> R<()> {
        // keep = (name, the old value instead of the new one)
        match p {
            Pat::Id(n, line) => {
                if self.find(n).is_some_and(|x| x.constant) {
                    return err(*line, format!("\"{n}\" is a const: it can't change. Write \"let {n}\" where it is made"));
                }
                if self.find(n).is_none() {
                    self.free.push((format!("={n}"), *line));
                }
                let id = safe_name(n);
                let val = if op == "=" { self.ex(v)? } else { self.combined(op, &id, v)? };
                if let Some((k, true)) = keep {
                    let _ = write!(o, "{k}={id} ");
                }
                let _ = write!(o, "{id}={val} ");
                if let Some((k, false)) = keep {
                    let _ = write!(o, "{k}={id} ");
                }
            }
            Pat::Member(e) => {
                let (a, k) = self.member(e)?;
                if op == "=" && keep.is_none() {
                    let val = self.ex(v)?;
                    let _ = write!(o, "__set({a},{k},{val}) ");
                    return Ok(());
                }
                let n = self.fresh();
                let _ = write!(o, "do local o{n},k{n}={a},{k} ");
                let old = format!("__get(o{n},k{n})");
                if let Some((k, true)) = keep {
                    let _ = write!(o, "{k}={old} ");
                }
                let val = if op == "=" { self.ex(v)? } else { self.combined(op, &old, v)? };
                let _ = write!(o, "local v{n}={val} __set(o{n},k{n},v{n}) ");
                if let Some((k, false)) = keep {
                    let _ = write!(o, "{k}=v{n} ");
                }
                o.push_str("end ");
            }
            _ => {
                let t = format!("_v{}", self.fresh());
                let val = self.ex(v)?;
                let _ = write!(o, "do local {t}={val} ");
                self.give(p, &t, o, false)?;
                if let Some((k, _)) = keep {
                    let _ = write!(o, "{k}={t} ");
                }
                o.push_str("end ");
            }
        }
        Ok(())
    }

    fn jump(&mut self, brk: bool, line: u32, o: &mut String) -> R<()> {
        for l in self.loops.iter().rev() {
            match l {
                None => break,
                Some((n, sw)) if brk || !sw => {
                    let _ = write!(o, "goto {}{n} ", if brk { "brk" } else { "cont" });
                    return Ok(());
                }
                _ => {}
            }
        }
        if self.tries.last().is_some_and(|t| *t > 0) {
            return err(line, "break and continue can't leave a try { } block");
        }
        err(line, if brk { "break only works inside a loop or a switch" } else { "continue only works inside a loop" })
    }

    fn loop_body(&mut self, n: u32, b: &[St], o: &mut String) -> R<()> {
        self.loops.push(Some((n, false)));
        o.push_str("do ");
        self.block(b, o)?;
        let _ = write!(o, "end ::cont{n}:: ");
        self.loops.pop();
        Ok(())
    }

    fn stmt(&mut self, s: &St, o: &mut String) -> R<()> {
        match &s.s {
            S::Empty | S::Fn(_) => {}
            S::Setting(k, v, _) => {
                let v = self.ex(v)?;
                let _ = write!(o, "__setting({},{v})", quote(k));
            }
            S::Let(_, v) => {
                for (p, e) in v {
                    match (p, e) {
                        (Pat::Id(n, _), None) => {
                            // "let x" in a loop starts empty again
                            let _ = write!(o, "{}=nil ", safe_name(n));
                        }
                        (Pat::Id(n, _), Some(e)) => {
                            let v = self.ex(e)?;
                            let _ = write!(o, "{}={v} ", safe_name(n));
                        }
                        (p, Some(e)) => {
                            let t = format!("_v{}", self.fresh());
                            let v = self.ex(e)?;
                            let _ = write!(o, "do local {t}={v} ");
                            self.give(p, &t, o, true)?;
                            o.push_str("end ");
                        }
                        _ => {}
                    }
                }
            }
            S::Ex(e) => self.ex_stmt(e, o)?,
            S::If(c, a, b) => {
                let c = self.cond(c)?;
                let _ = write!(o, "if {c} then ");
                self.block(a, o)?;
                if let Some(b) = b {
                    o.push_str("else ");
                    self.block(b, o)?;
                }
                o.push_str("end");
            }
            S::While(c, b) => {
                let n = self.fresh();
                let c = self.cond(c)?;
                let _ = write!(o, "do while {c} do ");
                self.loop_body(n, b, o)?;
                let _ = write!(o, "end ::brk{n}:: end");
            }
            S::Do(b, c) => {
                let n = self.fresh();
                o.push_str("do repeat ");
                self.loop_body(n, b, o)?;
                let c = self.cond(c)?;
                let _ = write!(o, "until not ({c}) ::brk{n}:: end");
            }
            S::For(init, c, u, b) => {
                let n = self.fresh();
                self.scopes.push(HashMap::new());
                o.push_str("do ");
                let mut own = vec![];
                if let Some(i) = init {
                    if let S::Let(k, v) = &i.s {
                        if *k != "var" {
                            v.iter().for_each(|(p, _)| pat_names(p, &mut own));
                            for x in &own {
                                self.declare(x, *k == "const");
                                let _ = write!(o, "local {} ", safe_name(x));
                            }
                        }
                    }
                    self.stmt(i, o)?;
                }
                let c = match c {
                    Some(c) => self.cond(c)?,
                    None => "true".into(),
                };
                let _ = write!(o, "while {c} do ");
                // functions made in the loop remember the value of their own round
                let copies = !own.is_empty() && format!("{b:?}").contains("Fn(");
                if copies {
                    for x in &own {
                        let x = safe_name(x);
                        let _ = write!(o, "local {x}_c={x} do local {x}={x}_c ");
                    }
                    self.loop_body(n, b, o)?;
                    for x in own.iter().rev() {
                        let x = safe_name(x);
                        let _ = write!(o, "{x}_c={x} end {x}={x}_c ");
                    }
                } else {
                    self.loop_body(n, b, o)?;
                }
                if let Some(u) = u {
                    self.ex_stmt(u, o)?;
                }
                let _ = write!(o, " end ::brk{n}:: end");
                self.scopes.pop();
            }
            S::Each(of, k, p, list, b) => {
                let n = self.fresh();
                let list = self.ex(list)?;
                let _ = write!(o, "do for _,x{n} in __{}({list}) do ", if *of { "of" } else { "keys" });
                self.scopes.push(HashMap::new());
                if *k != "var" {
                    let mut ns = vec![];
                    pat_names(p, &mut ns);
                    for x in &ns {
                        self.declare(x, *k == "const");
                        let _ = write!(o, "local {} ", safe_name(x));
                    }
                }
                self.give(p, &format!("x{n}"), o, true)?;
                self.loop_body(n, b, o)?;
                self.scopes.pop();
                let _ = write!(o, "end ::brk{n}:: end");
            }
            S::Return(e) => {
                let v = match e {
                    Some(e) => self.ex1(e)?,
                    None => "nil".into(),
                };
                if self.tries.last().is_some_and(|t| *t > 0) {
                    let _ = write!(o, "do return true,{v} end");
                } else {
                    let _ = write!(o, "do return {v} end");
                }
            }
            S::Break => self.jump(true, s.line, o)?,
            S::Continue => self.jump(false, s.line, o)?,
            S::Block(b) => {
                o.push_str("do ");
                self.block(b, o)?;
                o.push_str("end");
            }
            S::Switch(e, cases) => {
                let n = self.fresh();
                let v = self.ex(e)?;
                let _ = write!(o, "do local s{n}={v} local c{n}=");
                let mut def = cases.len() + 1;
                for (i, (t, _)) in cases.iter().enumerate() {
                    match t {
                        Some(t) => {
                            let t = self.ex(t)?;
                            let _ = write!(o, "s{n}=={t} and {} or ", i + 1);
                        }
                        None => def = i + 1,
                    }
                }
                let _ = write!(o, "{def} ");
                self.loops.push(Some((n, true)));
                for (i, (_, b)) in cases.iter().enumerate() {
                    if !b.is_empty() {
                        let _ = write!(o, "if c{n}<={} then ", i + 1);
                        self.block(b, o)?;
                        o.push_str("end ");
                    }
                }
                self.loops.pop();
                let _ = write!(o, "::brk{n}:: end");
            }
            S::Try(b, c, f) => {
                let n = self.fresh();
                let run = |g: &mut Gen, b: &[St], o: &mut String, extra: Option<&Pat>| -> R<()> {
                    g.loops.push(None);
                    if let Some(t) = g.tries.last_mut() {
                        *t += 1;
                    }
                    let mut names = vec![];
                    if let Some(p) = extra {
                        pat_names(p, &mut names);
                        g.scopes.push(names.iter().map(|x| (x.clone(), Name { constant: false })).collect());
                        for x in &names {
                            let _ = write!(o, "local {} ", safe_name(x));
                        }
                        g.give(p, "_e", o, true)?;
                    }
                    g.block(b, o)?;
                    if extra.is_some() {
                        g.scopes.pop();
                    }
                    if let Some(t) = g.tries.last_mut() {
                        *t -= 1;
                    }
                    g.loops.pop();
                    Ok(())
                };
                let _ = write!(o, "do local ok{n},r{n},v{n}=pcall(function() ");
                run(self, b, o, None)?;
                o.push_str("end) ");
                if let Some((p, c)) = c {
                    let _ = write!(o, "if not ok{n} then local _e=__caught(r{n}) ok{n},r{n},v{n}=pcall(function() ");
                    run(self, c, o, p.as_ref())?;
                    o.push_str("end) end ");
                }
                if let Some(f) = f {
                    o.push_str("do ");
                    self.block(f, o)?;
                    o.push_str("end ");
                }
                let back = if self.tries.last().is_some_and(|t| *t > 0) { "true," } else { "" };
                let _ = write!(o, "if not ok{n} then error(r{n},0) end if r{n} then return {back}v{n} end end");
            }
            S::Throw(e) => {
                let v = self.ex(e)?;
                let _ = write!(o, "__throw({v})");
            }
        }
        Ok(())
    }

    fn ex_stmt(&mut self, e: &Ex, o: &mut String) -> R<()> {
        match &e.e {
            E::Par(a) => self.ex_stmt(a, o),
            E::Seq(v) => {
                for x in v {
                    self.ex_stmt(x, o)?;
                    o.push(' ');
                }
                Ok(())
            }
            E::Set(op, p, v) => self.assign(op, p, v, o, None),
            E::Step(k, _, p) => {
                let one = Ex { e: E::Num("1".into()), line: e.line };
                self.step(*k, p, &one, o, None)
            }
            E::Call(..) if !optional(e) => {
                let c = self.ex(e)?;
                o.push_str(&c);
                Ok(())
            }
            E::Logic(op, a, b) if *op != "??" => {
                // a && b()  ->  if a then b() end
                let c = self.cond(a)?;
                let _ = write!(o, "if {}({c}) then ", if *op == "&&" { "" } else { "not " });
                self.ex_stmt(b, o)?;
                o.push_str(" end");
                Ok(())
            }
            E::If(c, a, b) => {
                let c = self.cond(c)?;
                let _ = write!(o, "if {c} then ");
                self.ex_stmt(a, o)?;
                o.push_str(" else ");
                self.ex_stmt(b, o)?;
                o.push_str(" end");
                Ok(())
            }
            E::Id(n) if self.find(n).is_none() && !matches!(n.as_str(), "Math" | "player" | "me" | "game") => {
                self.free.push((n.clone(), e.line));
                let v = safe_name(n);
                let _ = write!(o, "__nothing({v},{})", quote(n));
                Ok(())
            }
            _ => {
                let v = self.ex(e)?;
                let _ = write!(o, "do local _={v} end");
                Ok(())
            }
        }
    }

    fn step(&mut self, k: i32, p: &Pat, one: &Ex, o: &mut String, keep: Option<(&str, bool)>) -> R<()> {
        self.assign(if k > 0 { "+n" } else { "-" }, p, one, o, keep)
    }

    fn cond(&mut self, e: &Ex) -> R<String> {
        Ok(match &e.e {
            E::Par(a) => self.cond(a)?,
            E::Logic(op, a, b) if *op != "??" => format!("({} {} {})", self.cond(a)?, if *op == "&&" { "and" } else { "or" }, self.cond(b)?),
            E::Un("!", a) => format!("(not {})", self.cond(a)?),
            _ if is_bool(e) => self.ex(e)?,
            _ => format!("__t({})", self.ex(e)?),
        })
    }

    /// One value, never several.
    fn ex1(&mut self, e: &Ex) -> R<String> {
        let s = self.ex(e)?;
        Ok(if matches!(e.e, E::Call(..)) { format!("({s})") } else { s })
    }
    fn list(&mut self, v: &[Ex]) -> R<String> {
        if v.iter().any(|x| matches!(x.e, E::Spread(_))) {
            let mut parts = vec![];
            for x in v {
                parts.push(match &x.e {
                    E::Spread(a) => format!("__of_list({})", self.ex(a)?),
                    _ => format!("__arr({{{}}},1)", self.ex1(x)?),
                });
            }
            return Ok(format!("__flat({{{}}})", parts.join(",")));
        }
        let mut o = vec![];
        for x in v {
            o.push(self.ex1(x)?);
        }
        Ok(o.join(","))
    }
    fn call_args(&mut self, v: &[Ex]) -> R<String> {
        let spread = v.iter().any(|x| matches!(x.e, E::Spread(_)));
        let l = self.list(v)?;
        Ok(if spread { format!("__unpack({l})") } else { l })
    }

    /// a?.b.c : nothing after the ?. happens when a is empty.
    fn chain(&mut self, e: &Ex, o: &mut String) -> R<String> {
        // leaves the value so far in a name, and gives that name
        if !optional(e) {
            let v = self.ex1(e)?;
            let t = format!("_q{}", self.fresh());
            let _ = write!(o, "local {t}={v} ");
            return Ok(t);
        }
        let t = format!("_q{}", self.fresh());
        match &e.e {
            E::Get(a, n, opt) => {
                let v = self.chain(a, o)?;
                if *opt {
                    let _ = write!(o, "if {v}==nil then return nil end ");
                }
                let _ = write!(o, "local {t}=__get({v},{}) ", quote(n));
            }
            E::At(a, k, opt) => {
                let v = self.chain(a, o)?;
                if *opt {
                    let _ = write!(o, "if {v}==nil then return nil end ");
                }
                let k = self.ex(k)?;
                let _ = write!(o, "local {t}=__get({v},{k}) ");
            }
            E::Call(f, args, opt) => match &f.e {
                E::Get(a, n, o2) if !*opt => {
                    let v = self.chain(a, o)?;
                    if *o2 {
                        let _ = write!(o, "if {v}==nil then return nil end ");
                    }
                    let l = self.call_args(args)?;
                    let _ = write!(o, "local {t}=__call({v},{}{}{l}) ", quote(n), if l.is_empty() { "" } else { "," });
                }
                _ => {
                    let v = self.chain(f, o)?;
                    if *opt {
                        let _ = write!(o, "if {v}==nil then return nil end ");
                    }
                    let l = self.call_args(args)?;
                    let _ = write!(o, "local {t}={v}({l}) ");
                }
            },
            _ => {}
        }
        Ok(t)
    }

    fn ex(&mut self, e: &Ex) -> R<String> {
        Ok(match &e.e {
            E::Num(n) => n.clone(),
            E::Str(s) => quote(s),
            E::Bool(b) => b.to_string(),
            E::Nil => "nil".into(),
            E::This => if self.this.last().copied().unwrap_or(false) { "this".into() } else { "me".into() },
            E::Id(n) => self.id(n, e.line),
            E::Par(a) => format!("({})", self.ex(a)?),
            E::Tpl(parts) => {
                let mut v = vec![];
                for (s, x) in parts {
                    if !s.is_empty() {
                        v.push(quote(s));
                    }
                    if let Some(x) = x {
                        v.push(format!("__str({})", self.ex1(x)?));
                    }
                }
                if v.is_empty() {
                    "\"\"".into()
                } else {
                    format!("({})", v.join(".."))
                }
            }
            E::Arr(v) => {
                let spread = v.iter().any(|x| matches!(x.e, E::Spread(_)));
                let l = self.list(v)?;
                if spread {
                    l
                } else {
                    format!("__arr({{{l}}},{})", v.len())
                }
            }
            E::Obj(v) => {
                let mut o = vec![];
                for p in v {
                    match p {
                        Prop::Key(k, x) => o.push(format!("{},{}", quote(k), self.ex1(x)?)),
                        Prop::Computed(k, x) => o.push(format!("{},{}", self.ex1(k)?, self.ex1(x)?)),
                        Prop::Spread(x) => o.push(format!("__SPREAD,{}", self.ex1(x)?)),
                    }
                }
                if o.is_empty() {
                    "__obj()".into()
                } else {
                    format!("__obj({})", o.join(","))
                }
            }
            E::Fn(f) => format!("({})", self.func(f)?),
            E::Un(op, a) => match *op {
                "!" => format!("(not {})", self.cond(a)?),
                "-" => format!("(-{})", self.ex(a)?),
                "+" => format!("__num({})", self.ex(a)?),
                "~" => format!("__bits(\"~\",{},0)", self.ex(a)?),
                "typeof" => format!("__typeof({})", self.ex(a)?),
                "void" => format!("__void({})", self.ex(a)?),
                "delete" => {
                    let a = match &a.e {
                        E::Par(b) => b,
                        _ => a,
                    };
                    let (o, k) = self.member(a).map_err(|_| JsError { line: e.line, msg: "delete works like this: delete thing.name".into() })?;
                    format!("__delete({o},{k})")
                }
                _ => return err(e.line, "I don't know this sign"),
            },
            E::Bin(op, a, b) => {
                let nums = is_num(a) && is_num(b);
                let (x, y) = (self.ex1(a)?, self.ex1(b)?);
                match *op {
                    "==" | "~=" => format!("({x}{op}{y})"),
                    "in" => format!("__in({x},{y})"),
                    _ => self.math(op, &x, &y, nums),
                }
            }
            E::Logic(op, a, b) => {
                let bool_a = is_bool(a);
                let (x, y) = (self.ex1(a)?, self.ex1(b)?);
                match *op {
                    "&&" if bool_a => format!("({x} and {y})"),
                    "||" if bool_a => format!("({x} or {y})"),
                    _ => {
                        let f = match *op {
                            "&&" => "__and",
                            "||" => "__or",
                            _ => "__nn",
                        };
                        format!("{f}({x},function() return {y} end)")
                    }
                }
            }
            E::If(c, a, b) => {
                let c = self.cond(c)?;
                let (s, sure) = (simple(a) && simple(b), matches!(a.e, E::Num(_) | E::Str(_) | E::Tpl(_) | E::Arr(_) | E::Obj(_)));
                let (x, y) = (self.ex1(a)?, self.ex1(b)?);
                if sure {
                    format!("({c} and {x} or {y})")
                } else if s {
                    format!("__pick({c},{x},{y})")
                } else {
                    format!("__if({c},function() return {x} end,function() return {y} end)")
                }
            }
            E::Set(op, p, v) => {
                let t = format!("_s{}", self.fresh());
                let mut o = format!("(function() local {t} ");
                self.assign(op, p, v, &mut o, Some((&t, false)))?;
                let _ = write!(o, "return {t} end)()");
                o
            }
            E::Step(k, front, p) => {
                let t = format!("_s{}", self.fresh());
                let mut o = format!("(function() local {t} ");
                let one = Ex { e: E::Num("1".into()), line: e.line };
                self.step(*k, p, &one, &mut o, Some((&t, !front)))?;
                let _ = write!(o, "return {t} end)()");
                o
            }
            E::Get(..) | E::At(..) | E::Call(..) if optional(e) => {
                let mut o = String::from("(function() ");
                let t = self.chain(e, &mut o)?;
                let _ = write!(o, "return {t} end)()");
                o
            }
            E::Get(a, n, _) => format!("__get({},{})", self.ex1(a)?, quote(n)),
            E::At(a, k, _) => format!("__get({},{})", self.ex1(a)?, self.ex1(k)?),
            E::Call(f, args, _) => {
                let l = self.call_args(args)?;
                match &f.e {
                    E::Get(a, n, _) => {
                        // player.tkae(): the check knows what the player, me and game can do
                        if let E::Id(of) = &a.e {
                            if matches!(of.as_str(), "player" | "me" | "game") && self.find(of).is_none() {
                                self.free.push((format!("{of}.{n}"), e.line));
                            }
                        }
                        format!("__call({},{}{}{l})", self.ex1(a)?, quote(n), if l.is_empty() { "" } else { "," })
                    }
                    E::At(a, k, _) => format!("__call({},{}{}{l})", self.ex1(a)?, self.ex1(k)?, if l.is_empty() { "" } else { "," }),
                    E::Id(_) => format!("{}({l})", self.ex(f)?),
                    _ => format!("({})({l})", self.ex(f)?),
                }
            }
            E::New(n, args) => {
                let l = self.call_args(args)?;
                match n.as_str() {
                    "Array" => format!("__new_array({l})"),
                    "Error" => format!("Error({l})"),
                    _ => "__obj()".into(),
                }
            }
            E::Seq(v) => {
                let mut o = String::from("(function() ");
                for x in &v[..v.len() - 1] {
                    self.ex_stmt(x, &mut o)?;
                    o.push(' ');
                }
                let _ = write!(o, "return {} end)()", self.ex1(&v[v.len() - 1])?);
                o
            }
            E::Spread(_) => return err(e.line, "... only works in a list, an object or the brackets of a function"),
        })
    }
}

/// Take the line numbers out of the text: gives the code, and for each of its lines the line
/// of the script it was made from.
fn finish(s: &str) -> (String, Vec<u32>) {
    let mut o = String::with_capacity(s.len());
    let mut map = vec![1];
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\x01' {
            let mut n = 0;
            for d in it.by_ref() {
                match d.to_digit(10) {
                    Some(d) => n = n * 10 + d,
                    None => break,
                }
            }
            o.push('\n');
            map.push(n);
        } else {
            o.push(c);
        }
    }
    (o, map)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode<'a> {
    /// A script: its functions can be called from outside.
    Script,
    /// The same. Without any function in it, it is the inside of this one: "just write what happens".
    Plain(&'a str),
    /// A few lines inside something else (the code of a dialog answer).
    Lines,
}

thread_local! {
    /// Scripts that were compiled already. Twenty slimes have the same code.
    static DONE: RefCell<HashMap<(String, String), Compiled>> = RefCell::new(HashMap::new());
}

/// Compile a script. Mistakes come back in words.
pub fn compile(src: &str, mode: Mode) -> Result<Compiled, JsError> {
    let key = (
        match mode {
            Mode::Script => ".script".to_string(),
            Mode::Lines => ".lines".to_string(),
            Mode::Plain(f) => f.to_string(),
        },
        src.to_string(),
    );
    if let Some(c) = DONE.with(|d| d.borrow().get(&key).cloned()) {
        return Ok(c);
    }
    let c = compile_new(src, mode)?;
    DONE.with(|d| {
        let mut d = d.borrow_mut();
        if d.len() > 400 {
            d.clear(); // (while typing, every letter makes a new script)
        }
        d.insert(key, c.clone());
    });
    Ok(c)
}

/// Words that wait until something is done: they only work in interact() and the like.
const WAITS: [&str; 25] = [
    "say", "ask", "askNumber", "askAs", "wait", "walk", "walkTo", "give", "go", "warp", "shop", "talk", "hop", "jump", "emote", "playScene", "cameraTo", "titleCard", "openScreen", "fadeOut", "fadeIn", "theEnd", "end", "open", "fade",
];

/// A script with functions and also code outside of them:
/// `say("Hi")` and below it `function cheer() { ... }`. When that code talks or uses the
/// script's own functions, it is what happens on interact(), like in a script without functions.
fn loose_code(tree: Vec<St>, f: &str) -> Result<Vec<St>, JsError> {
    let fns: Vec<Rc<Func>> = tree.iter().filter_map(|s| if let S::Fn(f) = &s.s { Some(f.clone()) } else { None }).collect();
    if fns.iter().any(|x| crate::lua_to_js::snake(&x.name) == f) {
        return Ok(tree);
    }
    let game_calls = fns.iter().any(|x| crate::script::HOOKS.contains(&x.name.as_str()));
    // the own functions that wait, or use one that waits
    let mut waits: Vec<String> = WAITS.iter().map(|s| s.to_string()).collect();
    loop {
        let n = waits.len();
        for x in &fns {
            if !waits.contains(&x.name) && called(&x.body).iter().any(|c| waits.contains(c)) {
                waits.push(x.name.clone());
            }
        }
        if waits.len() == n {
            break;
        }
    }
    if !game_calls {
        waits.extend(fns.iter().map(|x| x.name.clone()));
    }
    let now = |s: &St| called(std::slice::from_ref(s)).iter().any(|c| waits.contains(c));
    if !tree.iter().any(|s| !matches!(s.s, S::Fn(_) | S::Setting(..)) && now(s)) {
        return Ok(tree);
    }
    // variables that the functions use too stay outside
    let mut g = Gen { scopes: vec![], free: vec![], next: 0, loops: vec![], tries: vec![0], this: vec![] };
    let only: Vec<St> = tree.iter().filter(|s| matches!(s.s, S::Fn(_))).cloned().collect();
    g.stmts(&only, &mut String::new(), &[], true, true)?;
    let used: Vec<String> = g.free.iter().map(|(n, _)| n.trim_start_matches('=').to_string()).collect();
    let (mut keep, mut body) = (vec![], vec![]);
    for s in tree {
        let stays = match &s.s {
            S::Fn(_) | S::Setting(..) => true,
            S::Let(_, v) => {
                let mut names = vec![];
                v.iter().for_each(|(p, _)| pat_names(p, &mut names));
                names.iter().any(|n| used.contains(n)) && !now(&s)
            }
            _ => false,
        };
        if stays { keep.push(s) } else { body.push(s) }
    }
    let line = body.first().map(|s| s.line).unwrap_or(1);
    keep.push(St { s: S::Fn(Rc::new(Func { name: f.into(), params: vec![], rest: None, body, arrow: false, method: false })), line, at: (0, 0, 0) });
    Ok(keep)
}

/// The names of all functions that run in these lines (not what is inside other functions).
fn called(body: &[St]) -> Vec<String> {
    fn pat(p: &Pat, o: &mut Vec<String>) {
        if let Pat::Member(e) = p {
            ex(e, o);
        }
    }
    fn ex(e: &Ex, o: &mut Vec<String>) {
        match &e.e {
            E::Num(_) | E::Str(_) | E::Bool(_) | E::Nil | E::This | E::Id(_) | E::Fn(_) => {}
            E::Tpl(v) => v.iter().filter_map(|(_, e)| e.as_ref()).for_each(|e| ex(e, o)),
            E::Arr(v) | E::Seq(v) | E::New(_, v) => v.iter().for_each(|e| ex(e, o)),
            E::Obj(v) => v.iter().for_each(|p| match p {
                Prop::Key(_, e) | Prop::Spread(e) => ex(e, o),
                Prop::Computed(a, b) => {
                    ex(a, o);
                    ex(b, o);
                }
            }),
            E::Un(_, a) | E::Spread(a) | E::Par(a) | E::Get(a, ..) => ex(a, o),
            E::Bin(_, a, b) | E::Logic(_, a, b) | E::At(a, b, _) => {
                ex(a, o);
                ex(b, o);
            }
            E::If(a, b, c) => [a, b, c].iter().for_each(|e| ex(e, o)),
            E::Set(_, p, e) => {
                pat(p, o);
                ex(e, o);
            }
            E::Step(_, _, p) => pat(p, o),
            E::Call(f, args, _) => {
                match &f.e {
                    E::Id(n) | E::Get(_, n, _) => o.push(n.clone()),
                    _ => {}
                }
                ex(f, o);
                args.iter().for_each(|e| ex(e, o));
            }
        }
    }
    fn st(s: &St, o: &mut Vec<String>) {
        let all = |b: &[St], o: &mut Vec<String>| b.iter().for_each(|s| st(s, o));
        match &s.s {
            S::Let(_, v) => v.iter().filter_map(|(_, e)| e.as_ref()).for_each(|e| ex(e, o)),
            S::Ex(e) | S::Throw(e) | S::Return(Some(e)) => ex(e, o),
            S::If(e, a, b) => {
                ex(e, o);
                all(a, o);
                all(b.as_deref().unwrap_or(&[]), o);
            }
            S::While(e, b) | S::Do(b, e) | S::Each(_, _, _, e, b) => {
                ex(e, o);
                all(b, o);
            }
            S::For(a, b, c, d) => {
                if let Some(a) = a {
                    st(a, o);
                }
                [b, c].into_iter().flatten().for_each(|e| ex(e, o));
                all(d, o);
            }
            S::Block(b) => all(b, o),
            S::Switch(e, v) => {
                ex(e, o);
                for (c, b) in v {
                    if let Some(c) = c {
                        ex(c, o);
                    }
                    all(b, o);
                }
            }
            S::Try(a, b, c) => {
                all(a, o);
                if let Some((_, b)) = b {
                    all(b, o);
                }
                all(c.as_deref().unwrap_or(&[]), o);
            }
            S::Break | S::Continue | S::Return(None) | S::Fn(_) | S::Setting(..) | S::Empty => {}
        }
    }
    let mut o = vec![];
    body.iter().for_each(|s| st(s, &mut o));
    o
}

fn compile_new(src: &str, mode: Mode) -> Result<Compiled, JsError> {
    let mut tree = parse(src)?;
    if let Mode::Plain(f) = mode {
        let has = tree.iter().any(|s| matches!(s.s, S::Fn(_)));
        let does = tree.iter().any(|s| !matches!(s.s, S::Setting(..) | S::Empty));
        if has {
            tree = loose_code(tree, f)?;
        } else if does {
            let (keep, body): (Vec<St>, Vec<St>) = tree.into_iter().partition(|s| matches!(s.s, S::Setting(..)));
            tree = keep;
            let line = body.first().map(|s| s.line).unwrap_or(1);
            tree.push(St { s: S::Fn(Rc::new(Func { name: f.into(), params: vec![], rest: None, body, arrow: false, method: false })), line, at: (0, 0, 0) });
        }
    }
    let mut g = Gen { scopes: vec![], free: vec![], next: 0, loops: vec![], tries: vec![0], this: vec![] };
    let mut o = String::new();
    let functions = tree.iter().filter_map(|s| if let S::Fn(f) = &s.s { Some(f.name.clone()) } else { None }).collect();
    let mut names: Vec<String> = vec![];
    for s in &tree {
        match &s.s {
            S::Fn(f) => names.push(f.name.clone()),
            S::Let(_, v) => v.iter().for_each(|(p, _)| pat_names(p, &mut names)),
            _ => {}
        }
    }
    g.stmts(&tree, &mut o, &[], true, mode != Mode::Lines)?;
    let (lua, lines) = finish(&o);
    Ok(Compiled { lua, lines, functions, names, free: g.free })
}

#[derive(Clone)]
pub struct Compiled {
    pub lua: String,
    /// Line of `lua` (from 0) -> line of the script.
    pub lines: Vec<u32>,
    /// The functions the script has.
    pub functions: Vec<String>,
    /// Everything the script makes at the top: functions and variables.
    pub names: Vec<String>,
    /// Names that come from somewhere else. "=x": x gets a value but nobody made it.
    /// "player.take": a function of the player, me or the game that is used.
    pub free: Vec<(String, u32)>,
}

thread_local! {
    /// Which line of the script each compiled line is, by the name of the script.
    static LINES: RefCell<HashMap<String, Vec<u32>>> = RefCell::new(HashMap::new());
}

pub fn remember_lines(name: &str, lines: Vec<u32>) {
    LINES.with(|l| l.borrow_mut().insert(name.to_string(), lines));
}
/// The line of the script for a line of the compiled code.
pub fn script_line(name: &str, line: u32) -> u32 {
    LINES.with(|l| l.borrow().get(name).and_then(|m| m.get((line as usize).saturating_sub(1)).copied()).unwrap_or(line))
}

// ---------------------------------------------------------------------------
// Settings at the top of a script: damage: 3
// ---------------------------------------------------------------------------

/// A plain value in a setting.
#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    Nil,
    Num(f64),
    Bool(bool),
    Str(String),
    List(Vec<Val>),
    Map(Vec<(String, Val)>),
}

/// How a number looks in a script: 3, 0.5
pub fn num(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1.0e15 {
        format!("{}", n as i64)
    } else {
        format!("{}", (n * 1000.0).round() / 1000.0)
    }
}
/// A text in a script, with quotes.
pub fn text(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => {}
            '\t' => o.push_str("\\t"),
            _ => o.push(c),
        }
    }
    o.push('"');
    o
}
/// A name in { name: value }: with quotes when it needs them.
pub fn key(s: &str) -> String {
    let plain = s.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !is_keyword(s);
    if plain {
        s.to_string()
    } else {
        text(s)
    }
}

impl Val {
    pub fn num(&self) -> Option<f64> {
        match self {
            Val::Num(n) => Some(*n),
            Val::Bool(b) => Some(*b as i32 as f64),
            Val::Str(s) => s.trim().parse().ok(),
            _ => None,
        }
    }
    pub fn str(&self) -> Option<String> {
        match self {
            Val::Str(s) => Some(s.clone()),
            Val::Num(n) => Some(num(*n)),
            Val::Bool(b) => Some(b.to_string()),
            Val::Nil => Some(String::new()),
            _ => None,
        }
    }
    pub fn yes(&self) -> bool {
        match self {
            Val::Nil => false,
            Val::Num(n) => *n != 0.0,
            Val::Bool(b) => *b,
            Val::Str(s) => !s.is_empty(),
            _ => true,
        }
    }
    /// The value as it is written in a script.
    pub fn code(&self) -> String {
        match self {
            Val::Nil => "null".into(),
            Val::Num(n) => num(*n),
            Val::Bool(b) => b.to_string(),
            Val::Str(s) => text(s),
            Val::List(v) => format!("[{}]", v.iter().map(|x| x.code()).collect::<Vec<_>>().join(", ")),
            Val::Map(v) if v.is_empty() => "{}".into(),
            Val::Map(v) => format!("{{ {} }}", v.iter().map(|(k, x)| format!("{}: {}", key(k), x.code())).collect::<Vec<_>>().join(", ")),
        }
    }
}

fn value(e: &Ex) -> R<Val> {
    Ok(match &e.e {
        E::Num(n) => Val::Num(n.parse().unwrap_or(0.0)),
        E::Str(s) => Val::Str(s.clone()),
        E::Tpl(p) if p.len() == 1 => Val::Str(p[0].0.clone()),
        E::Bool(b) => Val::Bool(*b),
        E::Nil => Val::Nil,
        E::Par(a) => value(a)?,
        E::Un("-", a) => match value(a)? {
            Val::Num(n) => Val::Num(-n),
            _ => return err(e.line, "a setting needs a plain value here"),
        },
        E::Arr(v) => Val::List(v.iter().map(value).collect::<R<_>>()?),
        E::Obj(v) => {
            let mut o = vec![];
            for p in v {
                match p {
                    Prop::Key(k, x) => o.push((k.clone(), value(x)?)),
                    _ => return err(e.line, "a setting needs plain values, like { Gold: 50 }"),
                }
            }
            Val::Map(o)
        }
        _ => return err(e.line, "a setting needs a plain value: a number, \"text\", true, false, [a list] or { names: values }"),
    })
}

pub struct Setting {
    pub key: String,
    pub val: Val,
    pub line: u32,
}

/// Where the settings at the top end and the code begins.
fn head_end(src: &str) -> usize {
    let mut at = 0;
    for l in src.split_inclusive('\n') {
        let word = l.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '$')).unwrap_or(l.len());
        let goes_on = l.trim().is_empty() || l.starts_with([' ', '\t', '}', ']', ')', '"', '\'']) || l.starts_with("//") || l.starts_with("/*");
        if !goes_on && !l[word..].trim_start().starts_with(':') {
            break;
        }
        at += l.len();
    }
    at
}

/// The settings of a script, and the script without them. A mistake in the code below the
/// settings doesn't matter here.
pub fn settings(src: &str) -> Result<(Vec<Setting>, String), JsError> {
    let tree = match parse(src) {
        Ok(t) => t,
        Err(e) => {
            let end = head_end(src);
            if end == 0 || end == src.len() {
                return if end == 0 { Ok((vec![], src.to_string())) } else { Err(e) };
            }
            let (set, rest) = settings(&src[..end])?;
            return Ok((set, rest + &src[end..]));
        }
    };
    let mut v = vec![];
    let mut cut: Vec<(usize, usize)> = vec![];
    let b = src.as_bytes();
    for s in &tree {
        if let S::Setting(k, e, (from, to)) = &s.s {
            v.push(Setting { key: k.clone(), val: value(e)?, line: s.line });
            // the comma, the comment behind it and the end of the line go, too
            let mut to = *to;
            while to < b.len() && matches!(b[to], b' ' | b'\t' | b',' | b';' | b'\r') {
                to += 1;
            }
            if src[to..].starts_with("//") {
                while to < b.len() && b[to] != b'\n' {
                    to += 1;
                }
            }
            let mut from = *from;
            while from > 0 && matches!(b[from - 1], b' ' | b'\t') {
                from -= 1;
            }
            if to < b.len() && b[to] == b'\n' && (from == 0 || b[from - 1] == b'\n') {
                to += 1;
            }
            cut.push((from, to));
        }
    }
    let mut o = String::new();
    let mut at = 0;
    for (from, to) in cut {
        if from > at {
            o.push_str(&src[at..from]);
        }
        at = at.max(to);
    }
    o.push_str(&src[at..]);
    Ok((v, o))
}

// ---------------------------------------------------------------------------
// For the editor
// ---------------------------------------------------------------------------

/// How different two words are (letters to change, add, leave out or swap).
fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.to_lowercase().chars().collect(), b.to_lowercase().chars().collect());
    let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for i in 0..=a.len() {
        for j in 0..=b.len() {
            d[i][j] = if i == 0 || j == 0 {
                i + j
            } else {
                let mut v = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + (a[i - 1] != b[j - 1]) as usize);
                if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                    v = v.min(d[i - 2][j - 2] + 1);
                }
                v
            };
        }
    }
    d[a.len()][b.len()]
}

/// The word that was probably meant.
pub fn nearest<'a>(word: &str, all: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let max = if word.chars().count() <= 3 { 1 } else { 2 };
    all.map(|w| (distance(word, w), w)).filter(|(d, _)| *d <= max).min_by_key(|x| x.0).map(|x| x.1)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Paint {
    Plain,
    Comment,
    Text,
    Number,
    Keyword,
    Name,
    /// The name of a setting at the start of a line.
    Setting,
}

/// The pieces of a script for coloring. Works on code with mistakes, too.
pub fn paint(src: &str) -> Vec<(usize, usize, Paint)> {
    let b = src.as_bytes();
    let mut v = vec![];
    let mut i = 0;
    let mut line_start = true;
    while i < b.len() {
        let start = i;
        let c = b[i];
        let kind = if src[i..].starts_with("//") {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
            Paint::Comment
        } else if src[i..].starts_with("/*") {
            i = src[i + 2..].find("*/").map(|k| i + k + 4).unwrap_or(b.len());
            Paint::Comment
        } else if matches!(c, b'"' | b'\'' | b'`') {
            i += 1;
            while i < b.len() && b[i] != c && (c == b'`' || b[i] != b'\n') {
                i += if b[i] == b'\\' { 2 } else { 1 };
            }
            i = (i + 1).min(b.len());
            while !src.is_char_boundary(i) {
                i += 1;
            }
            Paint::Text
        } else if c.is_ascii_digit() {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'.' || b[i] == b'_') {
                i += 1;
            }
            Paint::Number
        } else if c.is_ascii_alphabetic() || c == b'_' || c == b'$' {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || b[i] == b'$') {
                i += 1;
            }
            let after = src[i..].trim_start_matches([' ', '\t']);
            if is_keyword(&src[start..i]) {
                Paint::Keyword
            } else if line_start && after.starts_with(':') {
                Paint::Setting
            } else {
                Paint::Name
            }
        } else {
            i += 1;
            while i < b.len() && !src.is_char_boundary(i) {
                i += 1;
            }
            Paint::Plain
        };
        line_start = c == b'\n';
        v.push((start, i, kind));
    }
    v
}

/// Does it look like a script in the old language? (Only for scripts JavaScript can't read.)
pub fn looks_old(src: &str) -> bool {
    src.lines().map(|l| l.split("--").next().unwrap_or("").trim()).any(|l| {
        l == "end" || l.ends_with(" then") || l.starts_with("local ") || l.starts_with("function ") && !l.contains('{') || l.ends_with(" end") || l.ends_with(" do")
    }) || src.lines().any(|l| l.trim_start().starts_with("--"))
}

/// Run a script that needs no game, and give back what it prints (for the tests).
pub fn try_out(src: &str) -> Result<String, String> {
    use mlua::{Lua, LuaOptions, StdLib, Variadic};
    let say = |e: JsError| format!("line {}: {}", e.line, e.msg);
    let c = compile(src, Mode::Script).map_err(say)?;
    let lua = Lua::new_with(StdLib::COROUTINE | StdLib::TABLE | StdLib::STRING | StdLib::MATH | StdLib::UTF8, LuaOptions::default()).map_err(|e| e.to_string())?;
    let out = Rc::new(RefCell::new(String::new()));
    let o = out.clone();
    let print = lua
        .create_function(move |_, v: Variadic<String>| {
            o.borrow_mut().push_str(&(v.join(" ") + "\n"));
            Ok(())
        })
        .map_err(|e| e.to_string())?;
    let run = || -> mlua::Result<()> {
        lua.globals().set("print", print)?;
        lua.globals().set("__random", lua.create_function(|_, ()| Ok(0.5))?)?;
        lua.globals().set("__near_word", lua.create_function(|_, ()| Ok(()))?)?;
        lua.load(RUNTIME).set_name("js_runtime").exec()?;
        remember_lines("test", c.lines.clone());
        lua.load(&c.lua).set_name("test").exec()
    };
    let r = run().map_err(|e| crate::script::friendly_error(&e));
    let text = out.borrow().clone();
    r.map(|_| text.clone()).map_err(|e| format!("{text}{e}"))
}

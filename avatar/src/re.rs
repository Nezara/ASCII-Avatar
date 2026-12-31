//! A small pattern matcher with JavaScript's rules, so her speech rules can stay word for word what they are in the original.
//! Covers what those rules use: sets, classes, \b, groups, lookahead, greedy and lazy repeats, ^ and $ by line, and ignoring case.
use std::{cell::RefCell, collections::HashMap, rc::Rc};

enum Item { One(char), Span(char, char), Class(char, bool), Prop(String) }
enum Node { Set(Vec<Item>, bool), Start, End, Edge, Group(Option<usize>, Box<Node>), Look(bool, Box<Node>), Cat(Vec<Node>), Alt(Vec<Node>), Rep(Box<Node>, usize, usize, bool), Back(usize) }
pub struct Re { node: Node, groups: usize, i: bool, m: bool }
type Spans = Vec<Option<(usize, usize)>>;
pub struct Caps<'a> { s: &'a [char], g: Spans }
impl Caps<'_> {
    pub fn has(&self, n: usize) -> bool { self.g.get(n).is_some_and(Option::is_some) }
    pub fn get(&self, n: usize) -> String { self.g.get(n).copied().flatten().map_or(String::new(), |(a, b)| self.s[a..b].iter().collect()) }
    pub fn span(&self) -> (usize, usize) { self.g[0].unwrap() }
}

fn word(c: char) -> bool { c.is_ascii_alphanumeric() || c == '_' }
fn picture(c: char) -> bool { let c = c as u32; matches!(c, 0xA9 | 0xAE | 0x203C | 0x2049 | 0x2122 | 0x2139 | 0x2194..=0x2199 | 0x21A9 | 0x21AA | 0x231A | 0x231B | 0x2328 | 0x2388 | 0x23CF | 0x23E9..=0x23F3 | 0x23F8..=0x23FA | 0x24C2 | 0x25AA | 0x25AB | 0x25B6 | 0x25C0 | 0x25FB..=0x25FE | 0x2600..=0x2605 | 0x2607..=0x2612 | 0x2614..=0x2685 | 0x2690..=0x2705 | 0x2708..=0x2712 | 0x2714 | 0x2716 | 0x271D | 0x2721 | 0x2728 | 0x2733 | 0x2734 | 0x2744 | 0x2747 | 0x274C | 0x274E | 0x2753..=0x2755 | 0x2757 | 0x2763..=0x2767 | 0x2795..=0x2797 | 0x27A1 | 0x27B0 | 0x27BF | 0x2934 | 0x2935 | 0x2B05..=0x2B07 | 0x2B1B | 0x2B1C | 0x2B50 | 0x2B55 | 0x3030 | 0x303D | 0x3297 | 0x3299 | 0x1F000..=0x1F0FF | 0x1F10D..=0x1F10F | 0x1F12F | 0x1F16C..=0x1F171 | 0x1F17E | 0x1F17F | 0x1F18E | 0x1F191..=0x1F19A | 0x1F1AD..=0x1F1E5 | 0x1F201..=0x1F20F | 0x1F21A | 0x1F22F | 0x1F232..=0x1F23A | 0x1F23C..=0x1F23F | 0x1F249..=0x1F3FA | 0x1F400..=0x1F53D | 0x1F546..=0x1F64F | 0x1F680..=0x1F6FF | 0x1F774..=0x1F77F | 0x1F7D5..=0x1F7FF | 0x1F80C..=0x1F80F | 0x1F848..=0x1F84F | 0x1F85A..=0x1F85F | 0x1F888..=0x1F88F | 0x1F8AE..=0x1F8FF | 0x1F90C..=0x1F93A | 0x1F93C..=0x1F945 | 0x1F947..=0x1FAFF | 0x1FC00..=0x1FFFD) }
impl Item {
    fn is(&self, c: char) -> bool { match self {
        Item::One(x) => c == *x, Item::Span(a, b) => (*a..=*b).contains(&c),
        Item::Class(k, yes) => *yes == match k { 'd' => c.is_ascii_digit(), 'w' => word(c), _ => c.is_whitespace() || c == '\u{feff}' },
        Item::Prop(p) => match p.as_str() { "L" => c.is_alphabetic(), "Lu" => c.is_uppercase(), "Ll" => c.is_lowercase(), _ => picture(c) },
    } }
}
fn flip(c: char) -> char { if c.is_lowercase() { let mut u = c.to_uppercase(); if u.len() == 1 { u.next().unwrap() } else { c } } else { let mut l = c.to_lowercase(); if l.len() == 1 { l.next().unwrap() } else { c } } }

struct Read<'a> { p: Vec<char>, at: usize, groups: usize, src: &'a str }
impl Read<'_> {
    fn peek(&self) -> Option<char> { self.p.get(self.at).copied() }
    fn eat(&mut self, c: char) -> bool { if self.peek() == Some(c) { self.at += 1; true } else { false } }
    fn next(&mut self) -> char { self.at += 1; *self.p.get(self.at - 1).unwrap_or_else(|| panic!("pattern ends early: {}", self.src)) }
    fn alt(&mut self) -> Node { let mut v = vec![self.cat()]; while self.eat('|') { v.push(self.cat()); } if v.len() == 1 { v.pop().unwrap() } else { Node::Alt(v) } }
    fn cat(&mut self) -> Node { let mut v = vec![]; while let Some(c) = self.peek() { if c == '|' || c == ')' { break; } let a = self.atom(); v.push(self.many(a)); } Node::Cat(v) }
    fn num(&mut self) -> Option<usize> { let mut n = None; while let Some(d) = self.peek().and_then(|c| c.to_digit(10)) { n = Some(n.unwrap_or(0) * 10 + d as usize); self.at += 1; } n }
    fn many(&mut self, a: Node) -> Node {
        let (lo, hi) = match self.peek() { Some('*') => { self.at += 1; (0, usize::MAX) } Some('+') => { self.at += 1; (1, usize::MAX) } Some('?') => { self.at += 1; (0, 1) }
            Some('{') => { self.at += 1; let lo = self.num().unwrap_or(0); let hi = if self.eat(',') { self.num().unwrap_or(usize::MAX) } else { lo }; assert!(self.eat('}'), "{}", self.src); (lo, hi) } _ => return a };
        let lazy = self.eat('?'); Node::Rep(Box::new(a), lo, hi, lazy)
    }
    fn escape(&mut self) -> Item { match self.next() { c @ ('d' | 'w' | 's') => Item::Class(c, true), 'D' => Item::Class('d', false), 'W' => Item::Class('w', false), 'S' => Item::Class('s', false), 'n' => Item::One('\n'), 't' => Item::One('\t'),
        'p' => { assert!(self.eat('{')); let mut n = String::new(); loop { let c = self.next(); if c == '}' { break; } n.push(c); } Item::Prop(n) }
        'u' => { let h: String = (0..4).map(|_| self.next()).collect(); Item::One(char::from_u32(u32::from_str_radix(&h, 16).unwrap()).unwrap()) } c => Item::One(c) } }
    fn atom(&mut self) -> Node { match self.next() {
        '^' => Node::Start, '$' => Node::End, '.' => Node::Set(vec![Item::One('\n'), Item::One('\r')], true),
        '(' => { let n = if self.eat('?') { match self.next() { ':' => { let a = self.alt(); Node::Group(None, Box::new(a)) } c @ ('=' | '!') => { let a = self.alt(); Node::Look(c == '=', Box::new(a)) } c => panic!("(?{c} in {}", self.src) } } else { self.groups += 1; let g = self.groups; let a = self.alt(); Node::Group(Some(g), Box::new(a)) }; assert!(self.eat(')'), "{}", self.src); n }
        '[' => { let not = self.eat('^'); let mut v = vec![]; loop { let c = self.next(); if c == ']' { break; } let a = if c == '\\' { self.escape() } else { Item::One(c) };
            if let Item::One(x) = a { if self.peek() == Some('-') && self.p.get(self.at + 1).is_some_and(|c| *c != ']') { self.at += 1; let c = self.next(); let y = if c == '\\' { let Item::One(y) = self.escape() else { panic!("{}", self.src) }; y } else { c }; v.push(Item::Span(x, y)); continue; } } v.push(a); } Node::Set(v, not) }
        '\\' => match self.peek() { Some('b') => { self.at += 1; Node::Edge } Some(d @ '1'..='9') => { self.at += 1; Node::Back(d as usize - 48) } _ => Node::Set(vec![self.escape()], false) },
        c => Node::Set(vec![Item::One(c)], false),
    } }
}

struct Run<'a> { s: &'a [char], i: bool, m: bool }
type Then<'t> = &'t mut dyn FnMut(usize, &mut Spans) -> bool;
impl Run<'_> {
    fn hit(&self, v: &[Item], not: bool, at: usize) -> bool { self.s.get(at).is_some_and(|c| (v.iter().any(|x| x.is(*c)) || self.i && { let f = flip(*c); v.iter().any(|x| x.is(f)) }) != not) }
    fn go(&self, n: &Node, at: usize, g: &mut Spans, then: Then) -> bool { match n {
        Node::Set(v, not) => self.hit(v, *not, at) && then(at + 1, g),
        Node::Start => (at == 0 || self.m && self.s[at - 1] == '\n') && then(at, g), Node::End => (at == self.s.len() || self.m && self.s[at] == '\n') && then(at, g),
        Node::Edge => (at > 0 && word(self.s[at - 1])) != self.s.get(at).is_some_and(|c| word(*c)) && then(at, g),
        Node::Group(None, a) => self.go(a, at, g, then),
        Node::Group(Some(k), a) => { let old = g[*k]; if self.go(a, at, g, &mut |e, g| { let was = g[*k]; g[*k] = Some((at, e)); then(e, g) || { g[*k] = was; false } }) { true } else { g[*k] = old; false } }
        Node::Look(yes, a) => { let mut h = g.clone(); let ok = self.go(a, at, &mut h, &mut |_, _| true); ok == *yes && { if ok { *g = h; } then(at, g) } }
        Node::Cat(v) => self.cat(v, at, g, then), Node::Alt(v) => v.iter().any(|a| self.go(a, at, g, then)),
        Node::Back(k) => { let (a, b) = g[*k].unwrap_or((0, 0)); let n = b - a; at + n <= self.s.len() && self.s[a..b] == self.s[at..at + n] && then(at + n, g) }
        Node::Rep(a, lo, hi, lazy) => if let Node::Set(v, not) = &**a {      // one character at a time needs no recursion
            let mut n = 0; while n < *lo { if !self.hit(v, *not, at + n) { return false; } n += 1; }
            if *lazy { loop { if then(at + n, g) { return true; } if n >= *hi || !self.hit(v, *not, at + n) { return false; } n += 1; } }
            while n < *hi && self.hit(v, *not, at + n) { n += 1; } loop { if then(at + n, g) { return true; } if n == *lo { return false; } n -= 1; }
        } else { self.rep(a, *lo, *hi, *lazy, 0, at, g, then) },
    } }
    fn cat(&self, v: &[Node], at: usize, g: &mut Spans, then: Then) -> bool { match v.split_first() { None => then(at, g), Some((a, rest)) => self.go(a, at, g, &mut |e, g| self.cat(rest, e, g, then)) } }
    #[allow(clippy::too_many_arguments)]
    fn rep(&self, a: &Node, lo: usize, hi: usize, lazy: bool, n: usize, at: usize, g: &mut Spans, then: Then) -> bool {
        if n >= lo && lazy && then(at, g) { return true; }
        if n < hi && self.go(a, at, g, &mut |e, g| (e > at || n < lo) && self.rep(a, lo, hi, lazy, n + 1, e, g, then)) { return true; }
        n >= lo && !lazy && then(at, g)
    }
}

impl Re {
    pub fn new(p: &str, flags: &str) -> Re { let mut r = Read { p: p.chars().collect(), at: 0, groups: 0, src: p }; let node = r.alt(); assert!(r.at == r.p.len(), "left over in {p}"); Re { node, groups: r.groups, i: flags.contains('i'), m: flags.contains('m') } }
    pub fn find<'a>(&self, s: &'a [char], from: usize) -> Option<Caps<'a>> {
        let r = Run { s, i: self.i, m: self.m }; for at in from..=s.len() { let mut g: Spans = vec![None; self.groups + 1]; let mut end = 0; if r.go(&self.node, at, &mut g, &mut |e, _| { end = e; true }) { g[0] = Some((at, end)); return Some(Caps { s, g }); } } None
    }
    pub fn test(&self, s: &str) -> bool { let v: Vec<char> = s.chars().collect(); self.find(&v, 0).is_some() }
    pub fn all(&self, s: &str) -> Vec<String> { let v: Vec<char> = s.chars().collect(); let (mut o, mut at) = (vec![], 0); while let Some(c) = self.find(&v, at) { let (a, b) = c.span(); o.push(c.get(0)); at = if b > a { b } else { b + 1 }; if at > v.len() { break; } } o }
    pub fn sub(&self, s: &str, f: impl Fn(&Caps) -> String) -> String {
        let v: Vec<char> = s.chars().collect(); let (mut o, mut at, mut done) = (String::with_capacity(s.len() + 16), 0, 0);
        while at <= v.len() { let Some(c) = self.find(&v, at) else { break }; let (a, b) = c.span(); o.extend(&v[done..a]); o.push_str(&f(&c)); done = b; at = if b > a { b } else { b + 1 }; }
        o.extend(&v[done..]); o
    }
}
/// each pattern is read once per thread
pub fn re(p: &str, flags: &str) -> Rc<Re> { thread_local!(static KEPT: RefCell<HashMap<String, Rc<Re>>> = RefCell::default()); KEPT.with(|k| k.borrow_mut().entry(format!("{flags}/{p}")).or_insert_with(|| Rc::new(Re::new(p, flags))).clone()) }
/// replace every match; $1..$9 in `to` stand for the groups
pub fn swap(s: &str, p: &str, flags: &str, to: &str) -> String {
    re(p, flags).sub(s, |c| { if !to.contains('$') { return to.into(); } let mut o = String::new(); let mut t = to.chars().peekable(); while let Some(x) = t.next() { match (x, t.peek().and_then(|d| d.to_digit(10))) { ('$', Some(d)) => { t.next(); o.push_str(&c.get(d as usize)); } _ => o.push(x) } } o })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn follows_javascript() {
        assert_eq!(swap("a **b** _c_", r"(\*\*|_)", "", ""), "a b c"); assert_eq!(swap("x1 X2", r"\bx(\d)", "i", "<$1>"), "<1> <2>");
        assert_eq!(re(r"([a-z])\1ing$", "").test("running"), true); assert_eq!(re(r"(\d+)(?!\d|:)", "").all("12:30 45"), ["30", "45"]);
        assert_eq!(swap("one\n\ntwo", r"^\s*(\w)", "m", "[$1]"), "[o]ne\n[t]wo"); assert_eq!(swap("a```x```b```y", r"```[\s\S]*?(```|$)", "", "-"), "a-b-"); assert_eq!(swap("abc", "", "", "."), ".a.b.c.");
    }
}

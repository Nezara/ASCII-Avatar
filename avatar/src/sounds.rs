//! Words in, sounds out. A port of misaki_lite.js and plx2.js: misaki's American English dictionaries, its rules for endings, stress and
//! numbers, and mesm-tts's small network that guesses words no dictionary has. (Both Apache-2.0: see voice/LICENSES.txt.)
use crate::{re::re, words::plain};
use std::collections::HashMap;

const HI: char = 'ˈ'; const LO: char = 'ˌ';
fn vowel(c: char) -> bool { "AIOQWYaiuæɑɒɔəɛɜɪʊʌᵻ".contains(c) } fn consonant(c: char) -> bool { "bdfhjklmnpstvwzðŋɡɹɾʃʒʤʧθ".contains(c) } fn tau(c: char) -> bool { "AIOWYiuæɑəɛɪɹʊʌ".contains(c) } fn stop(c: char) -> bool { ";:,.!?—…".contains(c) } fn junk(c: char) -> bool { "',-._‘’/".contains(c) }
const ABBREVS: &str = " Adm Ala Apr Ariz Ark Aug Bros Calif Capt Cmdr Co Col Colo Conn Corp Dec Del Dr Feb Fla Ft Ga Gen Gov Ill Inc Ind Jan Jr Jul Jun Kan Kans Ky La Lt Ltd Mar Mass Md Messrs Mfg Mich Minn Miss Mo Mont Mr Mrs Ms Mt Neb Nebr Nev Nov Oct Okla Ore Pa Ph Prof Rep Rev Sen Sep Sept Sgt Sr St Tenn Va Wash Wis co vs etc ";
const SUBTOKEN: &str = r"^['‘’]+|\p{Lu}(?=\p{Lu}\p{Ll})|(?:^-)?(?:\d?[,.]?\d)+|[-_]+|['‘’]{2,}|\p{L}*?(?:['‘’]\p{L})*?\p{Ll}(?=\p{Lu})|\p{L}+(?:['‘’]\p{L})*|[^-_\p{L}'‘’\d]|['‘’]+$";
const OWN: &[(&str, &str)] = &[("plugin", "plˈʌɡɪn"), ("plugins", "plˈʌɡɪnz"), ("github", "ɡˈɪthˌʌb"), ("javascript", "ʤˈɑvəskɹˌɪpt"), ("typescript", "tˈIpskɹˌɪpt"), ("firefox", "fˈIəɹfˌɑks"), ("gmail", "ʤˈimˌAl"), ("wikipedia", "wˌɪkəpˈidiə"), ("timezone", "tˈImzˌOn"), ("multiline", "mˌʌltilˈIn"), ("standalone", "stˈændəlˌOn"), ("overwritten", "ˌOvəɹɹˈɪtᵊn"), ("liv", "lˈɪv"), ("hmm", "hˈəm"), ("diego", "diˈAɡO"), ("anthropic", "ænθɹˈɑpɪk"), ("shader", "ʃˈAdəɹ"), ("shaders", "ʃˈAdəɹz"), ("async", "ˈAsˌɪŋk"), ("regex", "ɹˈɛɡˌɛks"), ("emoji", "ɪmˈOʤi"), ("okay", "ˌOkˈA")];

fn cut(s: &str, n: usize) -> String { let k = s.chars().count(); s.chars().take(k.saturating_sub(n)).collect() }
fn from(s: &str, n: usize) -> String { s.chars().skip(n).collect() }
fn len(s: &str) -> usize { s.chars().count() }
fn cap(w: &str) -> String { let mut c = w.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase()) }
fn alpha(w: &str) -> bool { !w.is_empty() && w.chars().all(char::is_alphabetic) }
fn back(s: &str, n: usize) -> Option<char> { s.chars().rev().nth(n) }

/// a word's sounds, or several by part of speech
#[derive(Clone, Debug)] enum Val { One(String), By(Vec<(String, Option<String>)>) }
fn val(s: &str) -> Val { if s.starts_with('{') { if let Ok(serde_json::Value::Object(o)) = serde_json::from_str(s) { return Val::By(o.into_iter().map(|(k, v)| (k, v.as_str().map(String::from))).collect()); } } Val::One(s.into()) }
impl Val { fn by(&self, k: &str) -> Option<Option<String>> { match self { Val::By(v) => v.iter().find(|x| x.0 == k).map(|x| x.1.clone()), _ => None } } fn usual(&self) -> Option<String> { match self { Val::One(s) => Some(s.clone()), Val::By(_) => self.by("DEFAULT").flatten() } } }

/// a sorted, front-coded word list, searched by halving
struct Lex { keys: String, k: Vec<u32>, v: Vec<(u32, u32)>, text: &'static str }
impl Lex {
    fn new(text: &'static str) -> Lex {
        let (mut keys, mut k, mut v, mut prev, mut at) = (String::with_capacity(text.len()), vec![0], vec![], String::new(), 0); for line in text.split('\n') { if let Some(t) = line.find('\t') { let p = (line.as_bytes()[0] - 48) as usize; let mut w: String = prev.chars().take(p).collect(); w += &line[1..t]; keys += &w; k.push(keys.len() as u32); v.push(((at + t + 1) as u32, (at + line.len()) as u32)); prev = w; } at += line.len() + 1; } Lex { keys, k, v, text }
    }
    fn raw(&self, w: &str) -> Option<Val> { let (mut lo, mut hi) = (0, self.v.len()); while lo < hi { let m = (lo + hi) / 2; let x = &self.keys[self.k[m] as usize..self.k[m + 1] as usize]; match x.cmp(w) { std::cmp::Ordering::Equal => { let (a, b) = self.v[m]; return Some(val(&self.text[a as usize..b as usize])); } std::cmp::Ordering::Less => lo = m + 1, _ => hi = m } } None }
    fn get(&self, w: &str) -> Option<Val> { let v = self.raw(w); if v.is_some() || len(w) < 2 { return v; } let (lo, up) = (w.to_lowercase(), cap(w)); if w == up && w != lo { self.raw(&lo) } else if w == lo && w != up { self.raw(&up) } else { None } }
}

fn restress(ps: &str) -> String { let c: Vec<char> = ps.chars().collect(); let mut v: Vec<(f64, char)> = c.iter().enumerate().map(|(i, p)| { let at = if *p == HI || *p == LO { c[i..].iter().position(|x| vowel(*x)).map_or(i as f64, |j| (i + j) as f64 - 0.5) } else { i as f64 }; (at, *p) }).collect(); v.sort_by(|a, b| a.0.total_cmp(&b.0)); v.into_iter().map(|x| x.1).collect() }
fn stress(ps: &str, s: Option<f64>) -> String {
    let Some(s) = s else { return ps.into() }; let (hi, lo) = (ps.contains(HI), ps.contains(LO)); let live = ps.chars().any(vowel);
    if s < -1. { return ps.replace([HI, LO], ""); } if s == -1. || (s == 0. || s == -0.5) && hi { return ps.replace(LO, "").replace(HI, "ˌ"); }
    if (s == 0. || s == 0.5 || s == 1.) && !hi && !lo { return if live { restress(&format!("{LO}{ps}")) } else { ps.into() }; }
    if s >= 1. && !hi && lo { return ps.replace(LO, "ˈ"); } if s > 1. && !hi && !lo { return if live { restress(&format!("{HI}{ps}")) } else { ps.into() }; } ps.into()
}
fn weight(p: &str) -> usize { p.chars().map(|c| if "AIOQWYʤʧ".contains(c) { 2 } else { 1 }).sum() }

fn add_s(st: Option<String>) -> Option<String> { let st = st.filter(|s| !s.is_empty())?; let c = back(&st, 0)?; Some(if "ptkfθ".contains(c) { st + "s" } else if "szʃʒʧʤ".contains(c) { st + "ᵻz" } else { st + "z" }) }
fn add_ed(st: Option<String>) -> Option<String> { let st = st.filter(|s| !s.is_empty())?; let c = back(&st, 0)?; Some(if "pkfθʃsʧ".contains(c) { st + "t" } else if c == 'd' { st + "ᵻd" } else if c != 't' { st + "d" } else { match back(&st, 1) { None => st + "ɪd", Some(b) if tau(b) => cut(&st, 1) + "ɾᵻd", _ => st + "ᵻd" } }) }
fn add_ing(st: Option<String>) -> Option<String> { let st = st.filter(|s| !s.is_empty())?; Some(if back(&st, 0) == Some('t') && back(&st, 1).is_some_and(tau) { cut(&st, 1) + "ɾɪŋ" } else { st + "ɪŋ" }) }

#[derive(Clone, Copy, Default)] struct Ctx { vowel: Option<bool>, word: bool }
fn follow(c: Ctx, ps: &str) -> Ctx { Ctx { vowel: ps.chars().find(|c| vowel(*c) || consonant(*c) || stop(*c)).map_or(c.vowel, |c| if stop(c) { None } else { Some(vowel(c)) }), word: false } }

// numbers as words
const ONES: [&str; 20] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"];
const TENS: [&str; 10] = ["", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
fn cardinal(n: u64) -> Vec<String> {
    if n < 20 { return vec![ONES[n as usize].into()]; } if n < 100 { let mut v = vec![TENS[n as usize / 10].to_string()]; if n % 10 > 0 { v.push(ONES[n as usize % 10].into()); } return v; } if n < 1000 { let mut v = vec![ONES[n as usize / 100].into(), "hundred".into()]; if n % 100 > 0 { v.extend(cardinal(n % 100)); } return v; }
    if n < 1_000_000_000_000_000 { for (k, w) in [(1_000_000_000_000, "trillion"), (1_000_000_000, "billion"), (1_000_000, "million"), (1000, "thousand")] { if n >= k { let mut v = cardinal(n / k); v.push(w.into()); if n % k > 0 { v.extend(cardinal(n % k)); } return v; } } } n.to_string().bytes().map(|d| ONES[(d - 48) as usize].into()).collect()
}
fn ordinal(n: u64) -> Vec<String> { let mut v = cardinal(n); let l = v.pop().unwrap(); v.push(match l.as_str() { "one" => "first".into(), "two" => "second".into(), "three" => "third".into(), "five" => "fifth".into(), "eight" => "eighth".into(), "nine" => "ninth".into(), "twelve" => "twelfth".into(), _ => if let Some(s) = l.strip_suffix('y') { format!("{s}ieth") } else { l + "th" } }); v }
fn year(n: u64) -> Vec<String> { let (hi, lo) = (n / 100, n % 100); if hi == 0 || hi % 10 == 0 && lo < 10 || hi >= 100 { return cardinal(n); } let mut v = cardinal(hi); if lo == 0 { v.push("hundred".into()); } else { if lo < 10 { v.push("oh".into()); } v.extend(cardinal(lo)); } v }
fn int(s: &str) -> u64 { s.parse().unwrap_or(0) } fn numeric(s: &str) -> bool { !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) }
fn money(c: Option<char>) -> Option<[&'static str; 2]> { match c { Some('$') => Some(["dollar", "cent"]), Some('£') => Some(["pound", "pence"]), Some('€') => Some(["euro", "cent"]), _ => None } }
fn symbol(w: &str) -> Option<&'static str> { match w { "%" => Some("percent"), "&" => Some("and"), "+" => Some("plus"), "@" => Some("at"), _ => None } }
fn is_number(w: &str, head: bool) -> bool { if !w.bytes().any(|c| c.is_ascii_digit()) { return false; } let w = ["ing", "'d", "ed", "'s", "st", "nd", "rd", "th", "s"].iter().find_map(|s| w.strip_suffix(s)).unwrap_or(w); w.chars().enumerate().all(|(i, c)| c.is_ascii_digit() || c == ',' || c == '.' || head && i == 0 && c == '-') }

#[derive(Default)] struct Tok { punct: bool, subs: Vec<String>, ps: Option<String>, ws: bool, currency: Option<char> }
fn tokenize(text: &str) -> Vec<Tok> {
    let mut toks: Vec<Tok> = vec![]; let mut open = false; let punct = |t: &mut Vec<Tok>, ps: &str| t.push(Tok { punct: true, ps: Some(ps.into()), ..Tok::default() });
    let mut rest = text.trim_start(); while !rest.is_empty() {
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len()); let mut c: String = rest[..end].into(); let after = &rest[end..]; rest = after.trim_start(); let space = !after.is_empty(); let mut tail: Vec<Option<&str>> = vec![];
        while let Some(f) = c.chars().next().filter(|f| "\"“‘([{$£€".contains(*f)) {
            if money(Some(f)).is_some() { toks.push(Tok { punct: true, ps: Some(String::new()), currency: Some(f), ..Tok::default() }); } else { let ps = match f { '"' => { open = !(open && re(r#"^"[^\p{L}\d]*$"#, "").test(&c)); if open { "“" } else { "”" } } '“' | '‘' => { open = true; "“" } _ => "(" }; punct(&mut toks, ps); } c = from(&c, 1);
        }
        while let Some(l) = c.chars().last().filter(|l| "\"”)]}.,;:!?…".contains(*l)) {
            let head = cut(&c, 1); if l == '.' && (re(r"^(?:[A-Za-z]{1,2}\.)+[A-Za-z]{1,2}$", "").test(&head) || re("^[A-Za-z]$", "").test(&head) || !head.is_empty() && ABBREVS.contains(&format!(" {head} "))) { break; }
            if l == '.' && c.ends_with("...") { tail.insert(0, Some("...")); c = cut(&c, 3); continue; } tail.insert(0, match l { '"' | '”' => None, ')' | ']' | '}' => Some(")"), '.' => Some("."), ',' => Some(","), ';' => Some(";"), ':' => Some(":"), '!' => Some("!"), '?' => Some("?"), _ => Some("…") }); c = head;
        }
        let v: Vec<char> = c.chars().collect(); let dash = re("(—|–|…|--)", ""); let (mut at, mut parts) = (0, vec![]); while let Some(m) = dash.find(&v, at) { let (a, b) = m.span(); parts.push(v[at..a].iter().collect::<String>()); parts.push(m.get(0)); at = b; } parts.push(v[at..].iter().collect());
        for p in parts { match p.as_str() { "" => {} "…" => punct(&mut toks, "…"), "—" | "–" | "--" | "-" => punct(&mut toks, "—"), _ => { if !toks.last().is_some_and(|t| !t.punct && !t.ws) { toks.push(Tok::default()); } toks.last_mut().unwrap().subs.extend(re(SUBTOKEN, "").all(&p)); } } }
        for t in tail { match t { Some(p) => punct(&mut toks, p), None => { open = false; punct(&mut toks, "”"); } } } if space { if let Some(t) = toks.last_mut() { t.ws = true; } }
    }
    let num = |t: Option<&Tok>| t.is_some_and(|t| !t.punct && (t.subs.first().is_some_and(|s| s.bytes().any(|b| b.is_ascii_digit())) || ["hundred", "thousand", "million", "billion", "trillion"].contains(&t.subs.concat().to_lowercase().as_str())));
    for i in 0..toks.len() { if toks[i].punct && toks[i].currency.is_some() { let mut j = i + 1; while num(toks.get(j + 1)) { j += 1; } if num(toks.get(j)) { toks[j].currency = toks[i].currency; } } } toks
}

pub struct Sounds { gold: Lex, silver: Lex, guess: Guess }
impl Sounds {
    pub fn new(gold: &'static str, silver: &'static str, guess: Vec<u8>) -> Result<Sounds, String> { Ok(Sounds { gold: Lex::new(gold), silver: Lex::new(silver), guess: Guess::new(guess).ok_or("the word guesser is damaged")? }) }
    fn own(w: &str) -> Option<Val> { let l = w.to_lowercase(); OWN.iter().find(|x| x.0 == w || x.0 == l).map(|x| Val::One(x.1.into())) }
    fn gold(&self, w: &str) -> Option<Val> { Sounds::own(w).or_else(|| self.gold.get(w)) }
    fn named(&self, w: &str) -> Option<String> { self.gold(w).and_then(|v| v.usual()) }
    fn spelled(&self, w: &str) -> Option<String> { let mut o = String::new(); for c in w.chars().filter(|c| c.is_alphabetic()) { match self.gold(&c.to_uppercase().collect::<String>()) { Some(Val::One(s)) => o += &s, _ => return None } } let s = stress(&o, Some(0.)); Some(match s.rfind(LO) { None => s, Some(k) => format!("{}{HI}{}", &s[..k], &s[k + LO.len_utf8()..]) }) }
    fn lookup(&self, w: &str, st: Option<f64>, x: Option<Ctx>) -> Option<String> {
        let mut w = w.to_string(); if w == w.to_uppercase() && self.gold(&w).is_none() { w = w.to_lowercase(); }
        let ps = match self.gold(&w).or_else(|| self.silver.get(&w)) { None => None, Some(Val::One(s)) => Some(s), Some(v) => if w == w.to_uppercase() && len(&w) > 1 && v.by("NOUN") == Some(None) { None } else if x.is_some_and(|x| x.vowel.is_none()) && v.by("None").is_some() { v.by("None").flatten() } else { v.by("DEFAULT").flatten() } };
        match ps { None => self.spelled(&w), Some(p) => Some(stress(&p, st)) }
    }
    fn known(&self, w: &str) -> bool { if self.gold(w).is_some() || symbol(w).is_some() || self.silver.get(w).is_some() { return true; } if w.is_empty() || !w.bytes().all(|b| b.is_ascii_alphabetic()) { return false; } w.len() == 1 || w == w.to_uppercase() && self.gold(&w.to_lowercase()).is_some() || w[1..] == w[1..].to_uppercase() }
    fn stem_s(&self, w: &str, st: Option<f64>, x: Option<Ctx>) -> Option<String> { let n = len(w); if n < 3 || !w.ends_with('s') { return None; } let b = if !w.ends_with("ss") && self.known(&cut(w, 1)) { cut(w, 1) } else if (w.ends_with("'s") || n > 4 && w.ends_with("es") && !w.ends_with("ies")) && self.known(&cut(w, 2)) { cut(w, 2) } else if n > 4 && w.ends_with("ies") && self.known(&(cut(w, 3) + "y")) { cut(w, 3) + "y" } else { return None }; add_s(self.lookup(&b, st, x)) }
    fn stem_ed(&self, w: &str, st: Option<f64>, x: Option<Ctx>) -> Option<String> { let n = len(w); if n < 4 || !w.ends_with('d') { return None; } let b = if !w.ends_with("dd") && self.known(&cut(w, 1)) { cut(w, 1) } else if n > 4 && w.ends_with("ed") && !w.ends_with("eed") && self.known(&cut(w, 2)) { cut(w, 2) } else { return None }; add_ed(self.lookup(&b, st, x)) }
    fn stem_ing(&self, w: &str, st: Option<f64>, x: Option<Ctx>) -> Option<String> { let n = len(w); if n < 5 || !w.ends_with("ing") { return None; } let b = if n > 5 && self.known(&cut(w, 3)) { cut(w, 3) } else if self.known(&(cut(w, 3) + "e")) { cut(w, 3) + "e" } else if n > 5 && re(r"([bcdgklmnprstvxz])\1ing$|cking$", "").test(w) && self.known(&cut(w, 4)) { cut(w, 4) } else { return None }; add_ing(self.lookup(&b, st, x)) }
    fn special(&self, w: &str, x: Ctx) -> Option<String> {
        if let Some(s) = symbol(w) { return self.lookup(s, None, Some(x)); } if w.trim_matches('.').contains('.') && alpha(&w.replace('.', "")) && w.split('.').map(len).max().unwrap_or(0) < 3 { return self.spelled(w); }
        match w { "a" | "A" => Some(if x.word { "ɐ" } else { "ˈA" }.into()), "am" | "Am" | "AM" => if x.vowel.is_none() || w != "am" { self.named("am") } else { Some("ɐm".into()) }, "an" | "An" | "AN" => Some("ɐn".into()), "I" => Some("ˌI".into()), "to" | "To" => match x.vowel { None => self.named("to"), Some(v) => Some(if v { "tʊ" } else { "tə" }.into()) },
            "in" | "In" | "IN" => Some(if x.vowel.is_none() { "ˈɪn" } else { "ɪn" }.into()), "the" | "The" | "THE" => Some(if x.vowel == Some(true) { "ði" } else { "ðə" }.into()), "used" | "Used" | "USED" => self.named("used"), _ => if w.eq_ignore_ascii_case("vs") || w.eq_ignore_ascii_case("vs.") { self.lookup("versus", None, Some(x)) } else { None } }
    }
    fn word(&self, w: &str, st: Option<f64>, x: Ctx) -> Option<String> {
        if let Some(s) = self.special(w, x) { return Some(s); } let c = Some(x); let lo = w.to_lowercase(); let mut w = w.to_string(); let tail = from(&w, 1); let bare = w.replace('\'', "");
        if len(&w) > 1 && alpha(&bare) && w != lo && self.gold(&w).is_none() && self.silver.get(&w).is_none() && (w == w.to_uppercase() || tail == tail.to_lowercase()) && (self.gold(&lo).is_some() || self.silver.get(&lo).is_some() || self.stem_s(&lo, st, c).is_some() || self.stem_ed(&lo, st, c).is_some() || self.stem_ing(&lo, st, c).is_some()) { w = lo; }
        if self.known(&w) { return self.lookup(&w, st, c); } if w.ends_with("s'") && self.known(&(cut(&w, 2) + "'s")) { return self.lookup(&(cut(&w, 2) + "'s"), st, c); } if w.ends_with('\'') && self.known(&cut(&w, 1)) { return self.lookup(&cut(&w, 1), st, c); }
        self.stem_s(&w, st, c).or_else(|| self.stem_ed(&w, st, c)).or_else(|| self.stem_ing(&w, st.or(Some(0.5)), c))
    }
    fn number(&self, w: &str, cur: Option<char>, head: bool) -> Option<String> {
        let k = w.rfind(|c: char| !(c.is_ascii_lowercase() || c == '\'')).map_or(0, |i| i + w[i..].chars().next().unwrap().len_utf8()); let (mut w, suf) = (w[..k].to_string(), w[k..].to_string()); let th = ["st", "nd", "rd", "th"].contains(&suf.as_str()); let mut res: Vec<Option<String>> = vec![];
        if let Some(r) = w.strip_prefix('-') { res.push(self.lookup("minus", None, None)); w = r.into(); } let say = |res: &mut Vec<Option<String>>, v: Vec<String>| for x in v { res.push(self.lookup(&x, if x == "point" { Some(-2.) } else { None }, None)); }; let digits = |res: &mut Vec<Option<String>>, s: &str| for d in s.bytes() { say(res, cardinal((d - 48) as u64)); }; let clean = w.replace(',', "");
        if numeric(&w) && th { say(&mut res, ordinal(int(&w))); } else if res.is_empty() && w.len() == 4 && money(cur).is_none() && numeric(&w) { say(&mut res, year(int(&w))); }
        else if !head && !w.contains('.') { let n = clean.as_str(); if n.starts_with('0') || n.len() > 3 { digits(&mut res, n); } else if n.len() == 3 && !n.ends_with("00") { say(&mut res, cardinal(int(&n[..1]))); if &n[1..2] == "0" { res.push(self.lookup("O", Some(-2.), None)); say(&mut res, cardinal(int(&n[2..]))); } else { say(&mut res, cardinal(int(&n[1..]))); } } else { say(&mut res, cardinal(int(n))); } }
        else if w.matches('.').count() > 1 || !head { for n in clean.split('.').filter(|n| !n.is_empty()) { if n.starts_with('0') || n.len() != 2 && n[1..].bytes().any(|d| d != b'0') { digits(&mut res, n); } else { say(&mut res, cardinal(int(n))); } } }
        else if let Some(u) = money(cur).filter(|_| w.split_once('.').is_none_or(|x| x.1.len() < 3)) { let mut p: Vec<(u64, &str)> = clean.split('.').map(int).zip(u).collect(); if p.len() > 1 { if p[1].0 == 0 { p.truncate(1); } else if p[0].0 == 0 { p.remove(0); } } for (i, (n, u)) in p.into_iter().enumerate() { if i > 0 { res.push(self.lookup("and", None, None)); } say(&mut res, cardinal(n)); res.push(if n != 1 && u != "pence" { self.stem_s(&format!("{u}s"), None, None) } else { self.lookup(u, None, None) }); } }
        else if !w.contains('.') { say(&mut res, if th { ordinal(int(&clean)) } else { cardinal(int(&clean)) }); }
        else { let (a, b) = clean.split_once('.').unwrap(); if !w.starts_with('.') { say(&mut res, cardinal(int(a))); } let b = if w.starts_with('.') { b } else { b.trim_end_matches('0') }; say(&mut res, vec!["point".into()]); digits(&mut res, if b.is_empty() { "0" } else { b }); }
        if res.is_empty() { return None; } let ps = res.into_iter().collect::<Option<Vec<_>>>()?.join(" "); match suf.as_str() { "s" | "'s" => add_s(Some(ps)), "ed" | "'d" => add_ed(Some(ps)), "ing" => add_ing(Some(ps)), _ => Some(ps) }
    }
    fn lexicon(&self, t: &str, head: bool, cur: Option<char>, x: Ctx) -> Option<String> {
        let w = plain(&t.replace(['‘', '’'], "'")); let st = if w == w.to_lowercase() { None } else if w == w.to_uppercase() { Some(2.) } else { Some(0.5) };
        if let Some(p) = self.word(&w, st, x) { return Some(match money(cur) { Some(u) => format!("{p} {}", self.stem_s(&format!("{}s", u[0]), None, None).unwrap_or_default()), None => p }); } if is_number(&w, head) { self.number(&w, cur, head) } else { None }
    }
    fn unknown(&self, t: &str) -> String { let v: Vec<char> = t.chars().collect(); v.split(|c| !(c.is_alphabetic() || *c == '\'')).filter(|p| p.iter().any(|c| c.is_alphabetic())).map(|p| self.guess.get(&p.iter().collect::<String>()).unwrap_or_default()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ").replace('ɾ', "T").trim().into() }
    pub fn of(&self, text: &str) -> String {
        let mut toks = tokenize(&text.split_whitespace().collect::<Vec<_>>().join(" ")); let mut x = Ctx::default();
        for i in (0..toks.len()).rev() {
            if toks[i].punct { x = follow(x, toks[i].ps.as_deref().unwrap_or("")); continue; }
            let w = toks[i].subs.clone(); let n = w.len(); let mut ps: Vec<Option<String>> = vec![None; n]; let (mut l, mut r, mut lost) = (0, n, false);
            while l < r {      // longest ending first, right to left
                let m = w[l..r].concat(); if let Some(p) = self.lexicon(&m, l == 0, if r == n { toks[i].currency } else { None }, x) { x = Ctx { word: true, ..follow(x, &p) }; ps[l] = Some(p); ps[l + 1..r].iter_mut().for_each(|q| *q = Some(String::new())); r = l; l = 0; }
                else if l + 1 < r { l += 1; } else { r -= 1; if ps[r].is_none() { if w[r].chars().all(junk) { ps[r] = Some(String::new()); } else { lost = true; break; } } l = 0; }
            }
            toks[i].ps = Some(if lost { let all = w.concat(); let p = self.unknown(&all); x = Ctx { word: true, ..follow(x, &p) }; p } else if n == 1 { ps.remove(0).unwrap_or_default() } else { group(&w, ps.into_iter().map(Option::unwrap_or_default).collect()) });
        }
        let s: String = toks.iter().map(|t| format!("{}{}", t.ps.as_deref().unwrap_or(""), if t.ws { " " } else { "" })).collect(); s.trim().replace('ɾ', "T").replace('ʔ', "t").replace("jˈuzd tə", "jˈust tə").replace("dᵊlˈəTᵻd", "dəlˈiTᵻd")
    }
}
/// the parts of one written word, such as well-known or 1990s, said together
fn group(subs: &[String], mut ps: Vec<String>) -> String {
    let text = subs.concat(); let mut kinds: Vec<u8> = text.chars().filter(|c| !junk(*c)).map(|c| if c.is_alphabetic() { 0 } else if c.is_ascii_digit() { 1 } else { 2 }).collect(); kinds.sort(); kinds.dedup(); let apart = text.contains('/') || kinds.len() > 1;
    if !apart { let mut v: Vec<(usize, usize, usize)> = ps.iter().enumerate().filter(|(_, p)| !p.is_empty()).map(|(i, p)| (p.contains(HI) as usize, weight(p), i)).collect(); if v.len() == 2 && len(&subs[v[0].2]) == 1 { let i = v[1].2; ps[i] = stress(&ps[i], Some(-0.5)); } else if v.len() >= 2 && v.iter().map(|x| x.0).sum::<usize>() > v.len().div_ceil(2) { v.sort(); for (_, _, i) in &v[..v.len() / 2] { ps[*i] = stress(&ps[*i], Some(-0.5)); } } }
    let mut o = String::new(); for (i, p) in ps.iter().enumerate() { if i > 0 && apart && !o.is_empty() && !o.ends_with(char::is_whitespace) && !p.is_empty() { o.push(' '); } o += p; } o
}

const SUFFIX: &[(&str, &str)] = &[("ness", "nəs"), ("less", "ləs"), ("ment", "mənt"), ("ly", "li"), ("ful", "fəl"), ("ship", "ʃɪp"), ("like", "lIk"), ("hood", "hʊd"), ("ward", "wəɹd"), ("wards", "wəɹdz"), ("wise", "wIz"), ("able", "əbəl"), ("ist", "ɪst"), ("ism", "ɪzəm"), ("est", "əst"), ("er", "əɹ"), ("ers", "əɹz"), ("ing", "ɪŋ"), ("ings", "ɪŋz"), ("ed", "d")];
const PREFIX: &[(&str, &str)] = &[("un", "ʌn"), ("non", "nɑn"), ("re", "ɹi"), ("pre", "pɹi"), ("dis", "dɪs"), ("mis", "mɪs"), ("over", "ˌOvəɹ"), ("under", "ˌʌndəɹ"), ("out", "ˌWt"), ("sub", "sʌb"), ("anti", "ˌænti"), ("semi", "sˌɛmi"), ("super", "sˌupəɹ"), ("inter", "ˌɪntəɹ"), ("multi", "mˌʌlti"), ("post", "pˌOst"), ("auto", "ˌɔtO")];
struct Block { dww: Vec<f32>, dwb: Vec<f32>, lng: Vec<f32>, lnb: Vec<f32>, w1: Vec<f32>, b1: Vec<f32>, w2: Vec<f32>, b2: Vec<f32> }
/// the guesser: a compact word list, and a small network for everything else
struct Guess { b: Vec<u8>, d: usize, chars: HashMap<char, usize>, phons: Vec<char>, alpha: Vec<char>, low_cap: bool, wide: bool, emb: Vec<f32>, up_w: Vec<f32>, up_b: Vec<f32>, blocks: Vec<Block>, ng: Vec<f32>, nb: Vec<f32>, out_w: Vec<f32>, out_b: Vec<f32>, n: usize, plens: usize, modes: usize, pres: usize, sufs: usize, mids: usize, jsons: Vec<String>, heads: Vec<(String, String, usize, usize, usize)> }
fn half(h: u16) -> f32 { let (s, e, f) = (if h & 0x8000 > 0 { -1f32 } else { 1. }, (h >> 10 & 31) as i32, (h & 1023) as f32 / 1024.); match e { 0 => s * f * 6.103_515_6e-5, 31 => if f > 0. { f32::NAN } else { s * f32::INFINITY }, _ => s * (1. + f) * 2f32.powi(e - 15) } }
fn gelu(x: f32) -> f32 { let y = x as f64 * std::f64::consts::FRAC_1_SQRT_2; let a = y.abs(); let t = 1. / (1. + 0.3275911 * a); let e = 1. - ((((1.061405429 * t - 1.453152027) * t + 1.421413741) * t - 0.284496736) * t + 0.254829592) * t * (-a * a).exp(); (0.5 * x as f64 * (1. + e * y.signum())) as f32 }
fn dot(a: &[f32], b: &[f32]) -> f32 { a.iter().zip(b).map(|(x, y)| x * y).sum() }
fn norm(v: &mut [f32], g: &[f32], b: &[f32]) { let n = v.len() as f32; let mu = v.iter().sum::<f32>() / n; let va = v.iter().map(|x| (x - mu) * (x - mu)).sum::<f32>() / n; let r = 1. / (va + 1e-5).sqrt(); for (i, x) in v.iter_mut().enumerate() { *x = (*x - mu) * r * g[i] + b[i]; } }
impl Guess {
    fn new(b: Vec<u8>) -> Option<Guess> {
        if b.get(..4)? != b"PLX2" { return None; } let u = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap()) as usize; let flags = u(4); if flags >> 8 & 255 != 2 { return None; } let (d, blocks, nc, np, n) = (u(8), u(12), u(16), u(20), u(24)); let mut at = 60; let mut text = |l: usize| { let s = String::from_utf8_lossy(&b[at..at + l]).into_owned(); at += l; s.chars().collect::<Vec<_>>() }; let chars = text(u(28)); let phons = text(u(32)); let alpha = text(u(36)); let start = at; let mut p = at;
        let f16s = |p: &mut usize, n: usize| -> Vec<f32> { let v = b[*p..*p + 2 * n].chunks_exact(2).map(|c| half(u16::from_le_bytes([c[0], c[1]]))).collect(); *p += 2 * n; v }; let i8s = |p: &mut usize, r: usize, c: usize| -> Vec<f32> { let s = f16s(p, r); let v = (0..r * c).map(|i| b[*p + i] as i8 as f32 * s[i / c]).collect(); *p += r * c; v };
        let emb = if flags & 1 > 0 { i8s(&mut p, nc + 3, d) } else { f16s(&mut p, (nc + 3) * d) }; let up_w = i8s(&mut p, 2 * d, 3 * d); let up_b = f16s(&mut p, 2 * d);
        let blocks = (0..blocks).map(|_| Block { dww: f16s(&mut p, d * 5), dwb: f16s(&mut p, d), lng: f16s(&mut p, d), lnb: f16s(&mut p, d), w1: i8s(&mut p, 2 * d, d), b1: f16s(&mut p, 2 * d), w2: i8s(&mut p, d, 2 * d), b2: f16s(&mut p, d) }).collect(); let ng = f16s(&mut p, d); let nb = f16s(&mut p, d); let out_w = i8s(&mut p, np + 1, d); let out_b = f16s(&mut p, np + 1);
        let plens = start + u(40); let ksufs = plens + n; let modes = ksufs + u(44); let pres = modes + n; let sufs = pres + u(48); let mids = sufs + u(48); let j = mids + u(52); let jsons = if u(56) > 0 { String::from_utf8_lossy(&b[j..j + u(56)]).split('\n').map(String::from).collect() } else { vec![] };
        let (mut heads, mut kp, mut mp, mut pi) = (vec![], ksufs, mids, 0); for i in 0..n { let e = kp + b[kp..].iter().position(|x| *x == 0)?; if i & 31 == 0 { let k = String::from_utf8_lossy(&b[kp..e]).into_owned(); heads.push((k.to_lowercase(), k, kp, mp, pi)); } kp = e + 1; match b[modes + i] { 255 => mp += 2, 254 => { mp += b[mp..].iter().position(|x| *x == 0)? + 1; } m => { pi += 1; mp += m as usize; } } }
        let chars = chars.into_iter().enumerate().map(|(i, c)| (c, i + 3)).collect(); Some(Guess { d, chars, phons, alpha, low_cap: flags & 2 > 0, wide: flags & 4 > 0, emb, up_w, up_b, blocks, ng, nb, out_w, out_b, n, plens, modes, pres, sufs, mids: 0, jsons, heads, b })
    }
    fn exact(&self, w: &str) -> Option<Val> {
        let lo = w.to_lowercase(); let bi = self.heads.partition_point(|h| h.0 < lo || h.0 == lo && h.1.as_str() <= w).checked_sub(1)?; let (_, _, mut kp, mut mp, mut pi) = self.heads[bi].clone(); let mut prev: Vec<char> = vec![]; let want: Vec<char> = w.chars().collect(); let _ = self.mids;
        for i in bi * 32..(bi * 32 + 32).min(self.n) {
            let e = kp + self.b[kp..].iter().position(|x| *x == 0)?; let mut k = prev.clone(); k.truncate(if i % 32 == 0 { 0 } else { self.b[self.plens + i] as usize }); k.extend(String::from_utf8_lossy(&self.b[kp..e]).chars()); kp = e + 1; let hit = k == want; prev = k;
            let sound = |r: &[u8]| -> String { r.iter().map(|x| self.alpha[*x as usize - 1]).collect() };
            match self.b[self.modes + i] {
                255 => { if hit { return self.jsons.get(self.b[mp] as usize | (self.b[mp + 1] as usize) << 8).map(|s| match serde_json::from_str::<serde_json::Value>(s) { Ok(serde_json::Value::String(s)) => Val::One(s), _ => val(s) }); } mp += 2; }
                254 => { let e = mp + self.b[mp..].iter().position(|x| *x == 0)?; if hit { return Some(Val::One(sound(&self.b[mp..e]))); } mp = e + 1; }
                m => { if hit { let (a, z) = (self.b[self.pres + pi] as usize, self.b[self.sufs + pi] as usize); let pr: Vec<char> = self.predict(&self.key(w)).unwrap_or_default().chars().collect(); let mut o: String = pr[..a.min(pr.len())].iter().collect(); o += &sound(&self.b[mp..mp + m as usize]); o.extend(&pr[pr.len().saturating_sub(z)..]); return Some(Val::One(o)); } pi += 1; mp += m as usize; }
            }
        } None
    }
    fn key(&self, w: &str) -> String { let lo = w.to_lowercase(); if self.low_cap && len(w) >= 2 && w == cap(w) && w != lo { lo } else { w.into() } }
    fn base(&self, w: &str) -> Option<String> { match self.exact(w) { Some(Val::One(s)) if !s.is_empty() => Some(s), _ => None } }
    fn morph(&self, w: &str) -> Option<String> {
        let n = len(w); if n >= 3 && w.ends_with('s') { if !w.ends_with("ss") { if let Some(b) = self.base(&cut(w, 1)) { return add_s(Some(b)); } } if w.ends_with("'s") || n > 4 && w.ends_with("es") && !w.ends_with("ies") { if let Some(b) = self.base(&cut(w, 2)) { return add_s(Some(b)); } } if n > 4 && w.ends_with("ies") { if let Some(b) = self.base(&(cut(w, 3) + "y")) { return add_s(Some(b)); } } }
        if n >= 4 && w.ends_with('d') { if !w.ends_with("dd") { if let Some(b) = self.base(&cut(w, 1)) { return add_ed(Some(b)); } } if n > 4 && w.ends_with("ed") && !w.ends_with("eed") { if let Some(b) = self.base(&cut(w, 2)) { return add_ed(Some(b)); } } if n > 5 && w.ends_with("ied") { if let Some(b) = self.base(&(cut(w, 3) + "y")) { return add_ed(Some(b)); } } }
        if n >= 5 && w.ends_with("ing") { if n > 5 { if let Some(b) = self.base(&cut(w, 3)) { return add_ing(Some(b)); } } if let Some(b) = self.base(&(cut(w, 3) + "e")) { return add_ing(Some(b)); } if n > 6 && back(w, 3) == back(w, 4) { if let Some(b) = self.base(&cut(w, 4)) { return add_ing(Some(b)); } } }
        for (s, p) in SUFFIX { if n > s.len() + 2 { if let Some(k) = w.strip_suffix(s) { if let Some(b) = self.base(k) { return Some(b + p); } if k.ends_with('i') && ["ness", "ly", "less", "ful", "ment", "est", "er"].contains(s) { if let Some(b) = self.base(&(cut(k, 1) + "y")) { return Some(b + p); } } } } }
        for (s, p) in PREFIX { if n > s.len() + 2 { if let Some(k) = w.strip_prefix(s) { if let Some(b) = self.base(k) { return Some(format!("{p}{b}")); } } } } None
    }
    fn get(&self, w: &str) -> Option<String> {
        if let Some(v) = self.exact(w) { return v.usual(); } let (lo, up) = (w.to_lowercase(), cap(w)); let twin = if len(w) < 2 { None } else if w == up && w != lo { Some(lo) } else if w == lo && w != up { Some(up) } else { None }; if let Some(v) = twin.as_ref().and_then(|t| self.exact(t)) { return v.usual(); }
        let first = w.chars().next()?; let v = match &twin { Some(t) if first.is_uppercase() => self.morph(t).or_else(|| self.morph(w)), Some(t) => self.morph(w).or_else(|| self.morph(t)), None => self.morph(w) }; v.or_else(|| self.predict(&self.key(w)))
    }
    fn predict(&self, w: &str) -> Option<String> {
        if len(w) < 2 || !w.to_lowercase().contains(['a', 'e', 'i', 'o', 'u', 'y']) { return None; } let mut ids = vec![1]; for c in w.chars() { ids.push(*self.chars.get(&c)?); } ids.push(2); let (l, d) = (ids.len(), self.d); let t2 = 2 * l; let mut h = vec![0f32; t2 * d]; let e = |t: usize| &self.emb[ids[t] * d..(ids[t] + 1) * d];
        for t in 0..l { for o in 0..2 * d { let row = &self.up_w[o * 3 * d..(o + 1) * 3 * d]; let mut s = self.up_b[o]; for k in 0..3 { if t + k >= 1 && t + k - 1 < l { s += e(t + k - 1).iter().enumerate().map(|(i, x)| x * row[i * 3 + k]).sum::<f32>(); } } h[(2 * t + (o & 1)) * d + (o >> 1)] = gelu(s); } }
        for (bi, b) in self.blocks.iter().enumerate() { let dil = if self.wide { 1isize << (bi % 3) } else if bi & 1 > 0 { 2 } else { 1 }; let mut o = vec![0f32; t2 * d]; for t in 0..t2 { for c in 0..d { let mut s = b.dwb[c]; for k in 0..5 { let i = t as isize + (k as isize - 2) * dil; if i >= 0 && i < t2 as isize { s += h[i as usize * d + c] * b.dww[c * 5 + k]; } } o[t * d + c] = s; } }
            for t in 0..t2 { let r = &mut o[t * d..(t + 1) * d]; norm(r, &b.lng, &b.lnb); let mid: Vec<f32> = (0..2 * d).map(|i| gelu(b.b1[i] + dot(r, &b.w1[i * d..(i + 1) * d]))).collect(); for i in 0..d { h[t * d + i] += b.b2[i] + dot(&mid, &b.w2[i * 2 * d..(i + 1) * 2 * d]); } } }
        let (mut o, mut prev) = (String::new(), 0); for t in 0..t2 { let r = &mut h[t * d..(t + 1) * d]; norm(r, &self.ng, &self.nb); let (mut bi, mut bv) = (0, f32::MIN); for v in 0..=self.phons.len() { let s = self.out_b[v] + dot(r, &self.out_w[v * d..(v + 1) * d]); if s > bv { bv = s; bi = v; } } if bi != 0 && bi != prev { o.push(self.phons[bi - 1]); } prev = bi; } Some(o)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stress_moves_to_the_vowel() { assert_eq!(stress("kæt", Some(0.)), "kˌæt"); assert_eq!(stress("kˈæt", Some(-0.5)), "kˌæt"); assert_eq!(add_s(Some("kˈæt".into())).unwrap(), "kˈæts"); assert_eq!(add_ed(Some("stˈɑɹt".into())).unwrap(), "stˈɑɹɾᵻd"); }
}

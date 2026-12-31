//! Sits between a busy AI and her face. It hears every event, but acts at a human pace. Runs on this PC and uses no tokens.
use crate::mind::{Mood, Tone};

pub const HOLD: f64 = 4.;        // seconds a mood stays before another may replace it
const FEW: usize = 3; const SPAN: f64 = 15.;      // this many failures within this many seconds earn a grimace
const REST: f64 = 10.;           // seconds before she grimaces again
const STUCK: f64 = 4.;           // seconds at a restriction before she says so
pub const QUICK: f64 = 10.;          // turns shorter than this end with a nod and no words
const PLAN_KEEPS: f64 = 30.;     // seconds a plan may wait for her to finish a sentence before it is old news
const NEWS_KEEPS: f64 = 60.;     // seconds that word of another session may wait for a gap
const CHECK_IN: f64 = 60.;       // seconds of quiet before she repeats the AI's latest sentence

#[derive(Clone, Copy, PartialEq, Debug)] pub enum Kind { Prompt, Text, Plan, Tool, Ok, Fail, Blocked, Needs, Resume, Stop, GaveUp, Halt, OtherDone, OtherFailed }
#[derive(Clone, Debug, PartialEq)] pub struct Event { pub kind: Kind, pub name: String, pub text: String }
impl Event {
    pub fn new(kind: Kind, name: &str, text: &str) -> Event { Event { kind, name: name.into(), text: text.into() } }
    /// one event a line: kind, tab, name, tab, text
    pub fn line(&self) -> String { let c = |s: &str| s.replace(['\t', '\n', '\r'], " "); format!("{:?}\t{}\t{}", self.kind, c(&self.name), c(&self.text)) }
    pub fn parse(s: &str) -> Option<Event> { let mut p = s.splitn(3, '\t'); let k = p.next()?.trim(); let kind = [Kind::Prompt, Kind::Text, Kind::Plan, Kind::Tool, Kind::Ok, Kind::Fail, Kind::Blocked, Kind::Needs, Kind::Resume, Kind::Stop, Kind::GaveUp, Kind::Halt].into_iter().find(|q| format!("{q:?}").eq_ignore_ascii_case(k))?; Some(Event { kind, name: p.next().unwrap_or("").into(), text: p.next().unwrap_or("").into() }) }
}
/// what the director asks of her, in order
#[derive(Clone, Debug, PartialEq)] pub enum Do { Mood(Mood), React(&'static str), Say(String, Tone) }
impl std::fmt::Debug for Tone { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str(match self { Tone::Plain => "plain", Tone::Happy => "happy", Tone::Worried => "worried", Tone::Stern => "stern" }) } }

fn restricted(t: &str) -> bool { let t = t.to_lowercase(); ["not allowed", "not permitted", "not authorized", "not authorised", "permission denied", "permission was denied", "permission has been denied", "denied by", "blocked by", "forbidden", "rate limit", "usage limit", "spending limit", "limit reached", "limit was reached", "limit exceeded", "quota"].iter().any(|w| t.contains(w)) }

/// the first thing worth saying aloud in a reply: no code, headings, lists or tables, and not too long
pub fn opening(text: &str) -> String {
    let mut code = false; let mut line = "";
    for l in text.lines() { let l = l.trim(); if l.starts_with("```") { code = !code; continue; } let list = l.starts_with(['#', '|', '>']) || l.starts_with("- ") || l.starts_with("* ") || l.starts_with("+ ") || l.starts_with("• ") || l.split_once(['.', ')']).is_some_and(|(n, r)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) && r.starts_with(' ')); if !code && !list && l.chars().filter(|c| c.is_alphabetic()).count() > 1 { line = l; break; } }
    let clean: String = line.replace("**", "").replace('`', ""); let words: Vec<&str> = clean.split_whitespace().collect(); let mut n = words.len();
    for (i, w) in words.iter().enumerate() { let e = w.trim_end_matches(['"', '\'', ')']); if i >= 2 && e.ends_with(['.', '!', '?', '…']) && !["e.g.", "i.e.", "vs.", "etc."].contains(&e) { n = i + 1; break; } }
    if n <= 26 { let s = words[..n].join(" "); return s.strip_suffix(':').map(|s| format!("{s}.")).unwrap_or(s); }
    let cut = words[..26].join(" "); let k = [", ", "; ", " — "].iter().filter_map(|p| cut.rfind(p)).max().unwrap_or(0); format!("{}.", if k > 24 { &cut[..k] } else { &cut }.trim())
}

#[derive(Default)]
pub struct Director { pub on: bool, turn: usize, t0: f64, open: i32, tool_at: f64, beats: Vec<f64>, fails: Vec<f64>, winced: f64, grimaced: f64, opened: bool, pub blocked: bool, told: bool, pub waiting: bool, pub over: bool, gave_up: bool, bowed: bool, latest: Option<(String, f64)>, plan: Option<(String, f64)>, planned: String, news: Vec<(bool, f64)>, telling: Option<(bool, f64)>, work_at: Option<f64>, spoke_at: f64, shown_at: f64, blocked_at: f64, pub effort: f64, given: usize, pub events: usize, pub reactions: usize }
impl Director {
    /// a line of hers has started: whatever word of another session she was about to give has been given
    pub fn heard(&mut self) { self.telling = None; }
    /// cut off before she could start: that word goes back to the front of the queue
    fn again(&mut self) { if let Some(n) = self.telling.take() { self.news.insert(0, n); } }
    fn begin(&mut self, t: f64) { self.again(); *self = Director { news: std::mem::take(&mut self.news), on: true, turn: self.turn + 1, t0: t, tool_at: -99., winced: -99., grimaced: -99., spoke_at: t, shown_at: -99., events: self.events, reactions: self.reactions, given: self.given, ..Default::default() }; }
    fn line(&self, l: &[&str]) -> String { l[self.turn % l.len()].to_string() }
    fn say(&mut self, t: f64, s: String, tone: Tone, talking: bool, cut: bool, out: &mut Vec<Do>) { if s.is_empty() || (talking && !cut) { return; } self.again(); self.spoke_at = t; out.push(Do::Say(s, tone)); }
    /// now: her mood. talking: a line of hers is still up
    pub fn feed(&mut self, t: f64, e: &Event, now: Mood, talking: bool) -> Vec<Do> {
        if matches!(e.kind, Kind::OtherDone | Kind::OtherFailed) { self.news.push((e.kind == Kind::OtherDone, t)); return self.tick(t, now, talking); }      // no part of the turn she is following
        let mut out = vec![]; let mut kind = e.kind; if kind == Kind::Fail && restricted(&e.text) { kind = Kind::Blocked; } self.events += 1;
        if kind == Kind::Halt { self.again(); let was = self.on; self.on = false; self.over = true; self.effort = 0.; self.work_at = None; return if was && now != Mood::Idle { vec![Do::Mood(Mood::Idle)] } else { vec![] }; } if (!self.on || self.over) && matches!(kind, Kind::Resume | Kind::Ok | Kind::Fail | Kind::Blocked | Kind::Text | Kind::Plan) { return vec![]; }      // the tail of a turn that is already over
        if kind == Kind::Prompt || !self.on || self.over { self.begin(t); } if kind != Kind::Fail && kind != Kind::Ok { self.waiting = false; }
        match kind {
            Kind::Prompt | Kind::Resume | Kind::Halt | Kind::OtherDone | Kind::OtherFailed => {}
            Kind::Text => { self.blocked = false; let s = opening(&e.text); if !s.is_empty() { if !self.opened { self.opened = true; self.say(t, s, Tone::Plain, talking, false, &mut out); } else { self.latest = Some((s, t)); } } }
            Kind::Plan => { let s = opening(&e.text); if !s.is_empty() && s != self.planned { self.planned = s.clone(); self.plan = Some((s, t)); } }      // said in tick, once she has finished what she is saying
            Kind::Tool => { self.open += 1; self.tool_at = t; self.beats.push(t); self.blocked = false; }
            Kind::Ok => self.open = (self.open - 1).max(0),
            Kind::Fail => { self.open = (self.open - 1).max(0); self.fails.push(t); self.fails.retain(|x| t - x < SPAN); self.wince(t, talking, &mut out); }
            Kind::Blocked => { self.open = (self.open - 1).max(0); self.blocked = true; self.work_at = None; self.told = false; self.blocked_at = t; }
            Kind::Needs => { self.waiting = true; let s = self.line(&["I need your okay on something.", "Over to you for a second."]); self.say(t, s, Tone::Plain, talking, true, &mut out); }
            Kind::Stop | Kind::GaveUp => { self.over = true; self.gave_up = kind == Kind::GaveUp; self.blocked = false; if self.gave_up { self.say(t, "I couldn't get that to work.".into(), Tone::Worried, talking, true, &mut out); } else if t - self.t0 >= QUICK { let s = self.line(&["All done.", "That's finished.", "Done. Have a look."]); self.say(t, s, Tone::Happy, talking, false, &mut out); } }
        }
        let talking = talking || out.iter().any(|d| matches!(d, Do::Say(..))); out.extend(self.tick(t, now, talking)); out
    }
    fn wince(&mut self, t: f64, talking: bool, out: &mut Vec<Do>) {      // one failure is nothing much; a few of them get a grimace. Neither changes her mood
        if talking || self.blocked { return; }
        if self.fails.len() >= FEW { if t - self.grimaced >= REST { self.grimaced = t; self.winced = t; self.fails.clear(); self.reactions += 1; out.push(Do::React("grimace")); } } else if self.fails.len() == 1 && t - self.winced >= REST { self.winced = t; self.reactions += 1; out.push(Do::React("wince")); }
    }
    fn want(&self, t: f64) -> Mood { if self.over { if self.gave_up { Mood::Error } else { Mood::Done } } else if self.blocked { Mood::Blocked } else if self.waiting { Mood::Idle } else if self.open > 0 || t - self.tool_at < 5. { Mood::Coding } else { Mood::Thinking } }
    /// seconds of unbroken work, for deciding whether it is worth stepping back into the dome
    pub fn working(&self, t: f64) -> f64 { self.work_at.filter(|_| self.on).map_or(0., |w| t - w) }
    /// seconds since she ran into a restriction
    pub fn stuck(&self, t: f64) -> f64 { t - self.blocked_at }
    pub fn tick(&mut self, t: f64, now: Mood, talking: bool) -> Vec<Do> {
        let mut out = vec![]; self.news.retain(|n| t - n.1 < NEWS_KEEPS);
        if !talking && (self.plan.is_none() || !self.on || self.over || self.waiting) && !self.news.is_empty() { let n = self.news.remove(0); let well = n.0; self.given += 1; let s = if well { ["Your other session has finished.", "The other session is done."] } else { ["Your other session ran into a problem.", "The other session couldn't finish."] }[self.given % 2].to_string(); self.say(t, s, if well { Tone::Happy } else { Tone::Worried }, talking, false, &mut out); self.telling = Some(n); return out; }
        if !self.on { return out; }
        if self.over || self.waiting { self.work_at = None; } else if !self.blocked && (self.open > 0 || t - self.tool_at < 6.) { self.work_at.get_or_insert(t); } else { self.work_at = None; } self.beats.retain(|x| t - x < 5.); self.effort = (self.beats.len() as f64 / 7.).min(1.);
        if self.blocked && !self.told && t - self.blocked_at >= STUCK { self.told = true; let s = self.line(&["I've hit a restriction.", "I'm not allowed to do that one."]); self.say(t, s, Tone::Stern, talking, true, &mut out); return out; }
        if !self.over && !self.waiting && !talking { if let Some((s, at)) = self.plan.take() { if t - at < PLAN_KEEPS { self.latest = None; self.say(t, s, Tone::Plain, talking, false, &mut out); return out; } } }
        if !self.over && self.latest.is_some() && t - self.spoke_at >= CHECK_IN { let (s, at) = self.latest.take().unwrap(); if t - at < 20. { self.say(t, s, Tone::Plain, talking, false, &mut out); } }
        if talking || !out.is_empty() { return out; } let want = self.want(t);
        if self.over && self.bowed && (now == Mood::Talking || t - self.shown_at > 3.4) { out.push(Do::Mood(Mood::Idle)); self.on = false; self.effort = 0.; return out; }
        if now == want { if self.over { self.bow(t); } return out; } let urgent = self.over || want == Mood::Blocked || now == Mood::Talking || now == Mood::Idle;
        if urgent || t - self.shown_at >= HOLD { out.push(Do::Mood(want)); self.shown_at = t; self.reactions += 1; if self.over { self.bow(t); } } out
    }
    fn bow(&mut self, t: f64) { if !self.bowed { self.bowed = true; self.shown_at = t; } }
}

/// about 40 seconds of a hectic job, for tuning by eye and for the performance test: seconds to wait, then the event
pub fn hectic() -> Vec<(f64, Event)> {
    let e = Event::new; let mut v = vec![(0., e(Kind::Prompt, "", "")), (1.2, e(Kind::Text, "", "Okay, I'll check the files, fix the layout, then run the tests."))];
    let mut t = |gap: f64, what: &str, end: Kind, why: &str| { v.push((gap, e(Kind::Tool, what, ""))); v.push((0.35, e(end, what, why))); };
    for w in ["Read index.html", "Read styles.css", "Search project", "Read layout.js", "Edit layout.js", "Edit styles.css", "Search project", "Edit layout.js", "Read tests.js", "Check types"] { t(0.6, w, Kind::Ok, ""); }
    t(0.6, "Run tests", Kind::Fail, ""); for w in ["Read test log", "Edit layout.js", "Search project", "Edit tests.js"] { t(0.55, w, Kind::Ok, ""); } t(0.5, "Run tests", Kind::Fail, ""); t(0.5, "Edit tests.js", Kind::Fail, ""); t(0.5, "Run tests", Kind::Fail, "");
    for w in ["Read test log", "Edit layout.js", "Run tests", "Check types"] { t(0.8, w, Kind::Ok, ""); } t(0.8, "Install package", Kind::Blocked, "Permission denied"); t(8.5, "Use built-in version", Kind::Ok, ""); t(0.8, "Edit layout.js", Kind::Ok, ""); t(0.9, "Run tests", Kind::Ok, ""); t(0.9, "Final check", Kind::Ok, ""); v.push((0.9, e(Kind::Stop, "", ""))); v
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opening_skips_what_is_not_speech() { assert_eq!(opening("# Plan\n- one\n```\ncode here\n```\nI'll fix the layout first. Then tests."), "I'll fix the layout first."); assert_eq!(opening("1. no\n| a | b |"), ""); assert_eq!(opening("Here is **the** plan:"), "Here is the plan."); assert!(opening(&"word ".repeat(80)).split(' ').count() <= 26); }
    #[test]
    fn events_survive_the_trip() { let e = Event::new(Kind::Fail, "Run tests", "a\tb\nc"); assert_eq!(Event::parse(&e.line()), Some(Event::new(Kind::Fail, "Run tests", "a b c"))); assert_eq!(Event::parse("nonsense"), None); }
    #[test]
    fn stopping_her_is_not_finishing() { let mut d = Director::default(); d.feed(0., &Event::new(Kind::Prompt, "", ""), Mood::Idle, false); d.feed(1., &Event::new(Kind::Needs, "", ""), Mood::Thinking, false); assert!(d.waiting); d.feed(2., &Event::new(Kind::Resume, "", ""), Mood::Idle, false); assert!(!d.waiting); assert_eq!(d.feed(30., &Event::new(Kind::Halt, "", ""), Mood::Coding, false), vec![Do::Mood(Mood::Idle)]); assert!(!d.on && d.tick(31., Mood::Idle, false).is_empty()); }
    #[test]
    fn the_plan_waits_its_turn_and_is_said_once() {
        let mut d = Director::default(); let plan = Event::new(Kind::Plan, "", "I'll fix the layout, then test it."); let said = |v: Vec<Do>| v.into_iter().filter_map(|x| if let Do::Say(s, _) = x { Some(s) } else { None }).collect::<Vec<_>>(); let none: Vec<String> = vec![];
        d.feed(0., &Event::new(Kind::Prompt, "", ""), Mood::Idle, false); assert_eq!(said(d.feed(1., &Event::new(Kind::Text, "", "Right, on it."), Mood::Thinking, false)), ["Right, on it."]);
        assert_eq!(said(d.feed(1.1, &plan, Mood::Talking, true)), none); assert_eq!(said(d.tick(3., Mood::Talking, true)), none); assert_eq!(said(d.tick(4., Mood::Talking, false)), ["I'll fix the layout, then test it."]);
        assert_eq!(said(d.feed(9., &plan, Mood::Coding, false)), none); assert_eq!(said(d.tick(12., Mood::Coding, false)), none);      // the same plan sent again
        d.feed(20., &Event::new(Kind::Plan, "", "I'll start over."), Mood::Talking, true); assert_eq!(said(d.tick(60., Mood::Coding, false)), none);      // too late to say
    }
    #[test]
    fn word_of_another_session_waits_for_a_gap() {
        let mut d = Director::default(); let said = |v: Vec<Do>| v.into_iter().filter_map(|x| if let Do::Say(s, _) = x { Some(s) } else { None }).collect::<Vec<_>>(); let (done, failed) = (Event::new(Kind::OtherDone, "", ""), Event::new(Kind::OtherFailed, "", ""));
        let s = said(d.feed(0., &done, Mood::Idle, false)); assert_eq!(s.len(), 1); assert!(s[0].contains("done") || s[0].contains("finished")); assert!(!d.on); d.heard();      // even with nothing else going on, and it starts no turn of its own
        d.feed(5., &Event::new(Kind::Prompt, "", ""), Mood::Idle, false); assert!(said(d.feed(6., &failed, Mood::Talking, true)).is_empty()); d.feed(7., &Event::new(Kind::Prompt, "", ""), Mood::Talking, true); let s = said(d.tick(9., Mood::Talking, false)); assert_eq!(s.len(), 1); assert!(s[0].contains("problem") || s[0].contains("couldn't")); assert!(d.on && !d.over);
        let s = said(d.feed(9.5, &Event::new(Kind::Prompt, "", ""), Mood::Thinking, false)); assert_eq!(s.len(), 1); d.heard();      // a new prompt hushed her before she could start: she says it again
        assert!(said(d.tick(10., Mood::Thinking, false)).is_empty()); d.plan = Some(("A plan.".into(), 11.)); d.over = true; assert_eq!(said(d.feed(12., &done, Mood::Done, false)).len(), 1); d.heard();      // a plan left over from a finished turn is not in the way
        d.feed(20., &done, Mood::Talking, true); assert!(said(d.tick(90., Mood::Thinking, false)).is_empty());      // said once, and not when it is old
    }
    #[test]
    fn a_flood_becomes_a_few_reactions() {
        let mut d = Director::default(); let (mut now, mut quiet, mut t) = (Mood::Idle, 0f64, 0f64); let (mut moods, mut said) = (vec![], vec![]); let mut q: Vec<(f64, Event)> = vec![]; let mut at = 0.; for (g, e) in hectic() { at += g; q.push((at, e)); } let n = q.len();
        while t < at + 12. { let mut todo = vec![]; while q.first().is_some_and(|e| e.0 <= t) { let (_, e) = q.remove(0); todo.extend(d.feed(t, &e, now, t < quiet)); } todo.extend(d.tick(t, now, t < quiet)); for x in todo { match x { Do::Mood(m) => { now = m; moods.push(m); } Do::Say(s, _) => { quiet = t + 2.5; now = Mood::Talking; said.push(s); } Do::React(_) => {} } } t += 1. / 30.; }
        assert!(n > 50 && d.reactions < 16, "{n} events, {} reactions", d.reactions); assert!(moods.contains(&Mood::Blocked) && moods.contains(&Mood::Done) && moods.last() == Some(&Mood::Idle), "{moods:?}"); assert!(said.len() >= 3 && said.len() <= 5, "{said:?}"); assert!(!d.on);
    }
}

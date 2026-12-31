//! Puts her together: events in, director, dome and mind in step, one frame out. The widget and the terminal both run this.
use crate::{body::Avatar, director::*, dome::Dome, mind::*, voice::{Lips, Voice}};

const FRESH: f64 = 8.;      // a line she can't start within this many seconds is old news
const QUIET: f64 = 30.;      // seconds of nothing at all before she is drawn less often
const STEADY: f64 = 5.;      // seconds of unbroken work before it is worth stepping back into the dome

pub struct Stage { pub av: Avatar, pub mind: Mind, pub dome: Dome, dir: Director, pub t: f64, pub line: Option<Line>, lines: usize, demo: Vec<(f64, Event)>,
    pub voice: Option<Voice>, pub aloud: bool, soon: Option<(String, Tone)>, tone: Tone, voiced: bool, pub trouble: Option<String>, quiet: f64 }
pub struct Line { pub text: String, pub from: f64, pub until: f64, pub id: usize }

impl Stage {
    pub fn new(enter: bool) -> Result<Stage, String> { let mut av = Avatar::new()?; let mut mind = Mind::new(&mut av); if enter { mind.walk_in(); } let dome = Dome::new(av.floor); Ok(Stage { av, mind, dome, dir: Director::default(), t: 0., line: None, lines: 0, demo: vec![], voice: None, aloud: false, soon: None, tone: Tone::Plain, voiced: false, trouble: None, quiet: 0. }) }
    fn talking(&self) -> bool { self.soon.is_some() || self.line.as_ref().is_some_and(|l| self.t < l.until) }
    /// a line for her to say. Aloud, the caption waits for the sound and stays until she has finished; silent, it stays long enough to read
    pub fn say(&mut self, text: &str, tone: Tone) {
        if text.trim().is_empty() { return; } if self.aloud { if let Some(v) = &mut self.voice { v.say(text, match tone { Tone::Happy => "happy", Tone::Worried => "worried", Tone::Stern => "stern", Tone::Plain => "auto" }, FRESH); self.soon = Some((text.into(), tone)); self.line = None; return; } }
        if let Some(v) = &self.voice { v.chirp(); } let read = 1.4 + text.chars().count() as f64 * 0.055; self.show(text.into(), tone, self.t + read.min(7.)); self.voiced = false;
    }
    fn show(&mut self, text: String, tone: Tone, until: f64) { self.dir.heard(); self.lines += 1; self.line = Some(Line { text, from: self.t, until, id: self.lines }); if self.mind.name != Mood::Talking { self.mind.set(&mut self.av, Mood::Talking); } self.mind.set_tone(tone); self.tone = tone; }
    pub fn hush(&mut self) { if let Some(v) = &mut self.voice { v.stop(); } self.soon = None; self.line = None; }
    /// her voice was turned on or off: she shows it
    pub fn show_voice(&mut self, on: bool) { self.stir(); if on { self.mind.unsign(); } else { self.hush(); self.mind.sign("shush"); } }
    /// keeps the caption, the face and the mouth with the sound
    fn listen(&mut self) {
        let Some(v) = &self.voice else { return }; let (busy, speaking, mouth) = (v.busy(), v.speaking(), v.mouth()); if let Some(e) = v.error() { self.trouble = Some(e); }
        if let Some((text, tone)) = self.soon.take() { if speaking { self.show(text, tone, f64::INFINITY); self.voiced = true; } else if busy { self.soon = Some((text, tone)); } else if self.trouble.is_some() || tone != Tone::Plain { let read = 1.4 + text.chars().count() as f64 * 0.055; self.show(text, tone, self.t + read.min(7.)); self.voiced = false; } }      // no sound, or too late for it: the caption still says it, unless it was only chat
        if !busy { if let Some(l) = &mut self.line { if l.until == f64::INFINITY { l.until = self.t + 0.25; } } }
        if let Some((_, t)) = &mouth { if self.tone == Tone::Plain { self.mind.set_tone(match *t { "happy" => Tone::Happy, "worried" => Tone::Worried, _ => Tone::Plain }); } }
        if self.voiced && !busy && self.mind.name != Mood::Talking { self.voiced = false; } self.mind.speak(if self.voiced { Some(mouth.map_or(Lips::default(), |m| m.0)) } else { None });
    }
    pub fn event(&mut self, e: &Event) {
        match e.kind { Kind::Prompt => { self.dome.clear(); self.hush(); } Kind::Halt => self.hush(), Kind::Tool | Kind::Ok | Kind::Fail | Kind::Blocked => self.dome.tool(e.kind, &e.name), _ => {} }
        let d = self.dir.feed(self.t, e, self.mind.name, self.talking()); self.act(d);
    }
    fn act(&mut self, list: Vec<Do>) { for d in list { match d { Do::Mood(m) => self.mind.set(&mut self.av, m), Do::React(n) => { self.mind.react(n); self.dome.react(n); } Do::Say(s, t) => self.say(&s, t) } } }
    pub fn mood(&mut self, m: Mood) { self.mind.set(&mut self.av, m); }
    pub fn demo(&mut self) { let mut at = self.t + 1.; self.demo = hectic().into_iter().map(|(g, e)| { at += g; (at, e) }).collect(); }
    pub fn demo_left(&self) -> usize { self.demo.len() }
    /// one step of time. print: draw the characters as a picture, dome included
    pub fn frame(&mut self, dt: f64, print: bool) {
        self.t += dt; self.quiet = if self.mind.name == Mood::Idle && !self.mind.moving() && !self.dome.showing() && self.line.is_none() && self.soon.is_none() { self.quiet + dt } else { 0. }; while self.demo.first().is_some_and(|e| e.0 <= self.t) { let (_, e) = self.demo.remove(0); self.event(&e); } self.listen();
        let talking = self.talking(); let d = self.dir.tick(self.t, self.mind.name, talking); self.act(d); if self.line.as_ref().is_some_and(|l| self.t > l.until + 0.4) { self.line = None; } if self.mind.name == Mood::Talking && !self.talking() && !self.dir.on { self.mood(Mood::Idle); }
        let working = self.dir.working(self.t) > STEADY && !self.dir.over; let m = self.mind.name; self.dome.set(self.mind.is_near() && if self.dome.on { working && m != Mood::Thinking || m == Mood::Blocked && self.dir.blocked && self.dir.stuck(self.t) < 2. } else { working && m == Mood::Coding });
        self.mind.effort = self.dir.effort; self.mind.work = self.dome.tick(dt, self.dir.effort, self.mind.calm); self.mind.tick(&mut self.av, dt); self.av.render(print); if print { self.dome.draw(&mut self.av, &self.mind); }
    }
    /// something happened that she can't see for herself: a word from outside, the mouse beside her, a hand on her
    pub fn stir(&mut self) { self.quiet = 0.; }
    /// frames a second worth drawing right now, given the most the screen can use
    pub fn rate(&self, full: f64) -> f64 { if self.quiet > QUIET { 12. } else { full } }
}

#[cfg(test)] mod tests {
    use super::*;
    /// needs a graphics card
    #[test] #[ignore]
    fn slows_only_after_thirty_quiet_seconds() {
        let mut s = Stage::new(false).unwrap(); s.av.size(120, 160, 40, 40); let run = |s: &mut Stage, secs: f64| for _ in 0..(secs * 20.) as i32 { s.frame(0.05, false); };
        s.mood(Mood::Idle); s.stir(); run(&mut s, 29.); assert_eq!(s.rate(72.), 72.); run(&mut s, 2.); assert_eq!(s.rate(72.), 12.);
        s.stir(); assert_eq!(s.rate(72.), 72.); run(&mut s, 31.); assert_eq!(s.rate(72.), 12.);
        s.say("Hello.", Tone::Plain); s.frame(0.05, false); assert_eq!(s.rate(72.), 72.); run(&mut s, 12.); assert_eq!(s.rate(72.), 72.); run(&mut s, 40.); assert_eq!(s.rate(72.), 12.);
    }
}

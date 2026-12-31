//! What she does on her own. Eyes move first, then the head, then the body; hair follows because it is simulated.
//! Ported from the studio version. She walks towards you, or across: then she stays in the middle of the picture and it is the window that travels.
use crate::voice::Lips;
use crate::{body::*, gait::*, math::*};
use std::{collections::HashMap, f64::consts::{PI, TAU}};

/// a critically damped (or looser) spring; implicit, so stiff eyes stay stable at any frame rate
#[derive(Clone, Copy, Default)] pub struct S { pub x: f64, pub v: f64, pub to: f64, w: f64, z: f64 }
const fn s(w: f64, z: f64) -> S { S { x: 0., v: 0., to: 0., w, z } }
const fn s0(w: f64, z: f64, x: f64) -> S { S { x, v: 0., to: x, w, z } }
impl S { fn run(&mut self, dt: f64) { let k = self.w * self.w * dt; self.v = (self.v + k * (self.to - self.x)) / (1. + 2. * self.z * self.w * dt + k * dt); self.x += self.v * dt; } }
fn wave(t: f64, k: f64) -> f64 { ((t * 0.73 + k).sin() + 0.6 * (t * 1.31 + k * 2.1).sin() + 0.35 * (t * 2.17 + k * 3.7).sin()) / 1.95 }
fn wrap(a: f64) -> f64 { a - TAU * (a / TAU).round() }

#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Mood { Idle, Thinking, Coding, Talking, Error, Blocked, Done }
#[derive(Clone, Copy, PartialEq)] enum Gaze { Wander, Up, Read, You, Down }
/// single muscles: nose, sneer, lower lip, sad corners, stretch, press, chin, puff
const FX: [&str; 8] = ["nose", "sneer", "lower", "sad", "stretch", "press", "chin", "puff"]; const LOWER: usize = 2; const STRETCH: usize = 4; const PRESS: usize = 5;
#[derive(Clone, Copy)] struct Look { gaze: Gaze, head: [f64; 3], lid: f64, smile: f64, brow: [f64; 2], down: f64, worry: f64, oo: f64, breath: [f64; 2], blink: f64, lean: f64, wind: f64, flow: f64, pulse: f64, rain: f64, talk: bool, low: f64, fx: [f64; 8] }
const L0: Look = Look { gaze: Gaze::Wander, head: [0., 0.07, 0.], lid: -0.02, smile: 0.36, brow: [0., 0.], down: 0., worry: 0., oo: 0., breath: [0.30, 1.0], blink: 4.0, lean: 0., wind: 0.35, flow: 0.10, pulse: 0.35, rain: 0., talk: false, low: 0., fx: [0.; 8] };
fn look(m: Mood) -> Look {
    match m {
        Mood::Idle => L0,
        Mood::Thinking => Look { gaze: Gaze::Up, head: [0.05, -0.07, 0.11], lid: -0.04, smile: 0.10, brow: [0.75, 0.05], down: 0.25, oo: 0.38, breath: [0.24, 0.9], blink: 5.2, lean: -1., flow: 0.45, pulse: 0.9, ..L0 },
        Mood::Coding => Look { gaze: Gaze::Read, head: [-0.05, 0.13, -0.02], smile: 0.12, down: 0.55, breath: [0.34, 0.8], blink: 2.7, lean: 4., wind: 0.30, flow: 0.95, pulse: 1.6, rain: 1., ..L0 },
        Mood::Talking => Look { gaze: Gaze::You, head: [0., 0.05, 0.03], lid: -0.08, smile: 0.42, brow: [0.15, 0.15], breath: [0.36, 0.9], blink: 3.4, lean: 2., flow: 0.20, pulse: 0.8, talk: true, ..L0 },
        Mood::Error => Look { gaze: Gaze::Down, head: [0.03, 0.10, -0.12], lid: -0.08, smile: -0.45, down: 0.15, worry: 1., oo: 0.12, breath: [0.55, 1.3], blink: 2.2, lean: -2., wind: 0.9, flow: 1.6, pulse: 0.1, ..L0 },
        Mood::Blocked => Look { gaze: Gaze::You, head: [0., 0.12, -0.05], lid: 0.02, smile: -0.55, down: 1.3, breath: [0.40, 1.2], blink: 4.6, lean: 1., wind: 0.4, flow: 0.15, pulse: 0.2, low: 0.35, fx: [0.30, 0., 0., 0.35, 0., 0.40, 0.45, 0.], ..L0 },
        Mood::Done => Look { gaze: Gaze::You, head: [0., -0.01, 0.08], lid: 0.10, smile: 0.64, brow: [0.45, 0.45], breath: [0.34, 1.2], blink: 3.6, lean: 2., wind: 0.5, flow: 0.25, pulse: 1.2, ..L0 },
    }
}
#[derive(Clone, Copy, PartialEq)] pub enum Tone { Plain, Happy, Worried, Stern }

/* ---- scenes: read from the studio's own table. Each line is one moment: seconds, then what it changes against her mood ---- */
#[derive(Clone, Default)] struct Moment { v: HashMap<&'static str, f64>, arms: Option<Arm> }
#[derive(Clone, Copy, PartialEq)] enum Arm { Wave, Heart, Hand, Back, Shrug, Lips, Lower }
impl Moment { fn g(&self, k: &str) -> Option<f64> { self.v.get(k).copied() } fn n(&self, k: &str) -> f64 { self.g(k).unwrap_or(0.) } fn on(&self, k: &str) -> bool { self.n(k) != 0. } }
fn scenes() -> HashMap<&'static str, Vec<Moment>> {
    let t = include_str!("../assets/scenes.txt"); let mut out = HashMap::new();
    for part in t.split(']') {
        let Some((name, body)) = part.split_once('[') else { continue }; let name = name.trim_matches(|c: char| !c.is_alphanumeric()); let mut l = vec![];
        for m in body.split('{').skip(1) {
            let mut q = Moment::default();
            for f in m.split('}').next().unwrap().split(',') { let f = f.trim(); if f == "...YOU" { q.v.insert("gx", 0.); q.v.insert("gy", 0.); } else if let Some((k, v)) = f.split_once(':') { let (k, v) = (k.trim(), v.trim()); if k == "arms" { q.arms = Some(match v.trim_matches('\'') { "wave" => Arm::Wave, "heart" => Arm::Heart, "hand" => Arm::Hand, "back" => Arm::Back, "lips" => Arm::Lips, "lower" => Arm::Lower, _ => Arm::Shrug }); } else { q.v.insert(k, v.parse().unwrap_or_else(|_| panic!("scene {name}: {k} {v}"))); } } }
            l.push(q);
        }
        out.insert(name, l);
    }
    out
}
const DECK: [&str; 21] = ["shoulder", "trace", "tilt", "away", "sigh", "hello", "curious", "nod", "shake", "idea", "delight", "listen", "follow", "stretch", "wink", "tease", "dream", "wave", "heart", "hand", "shrug"];

/* ---- poses, solved for her body: five arm angles, three for the wrist; fingers thumb to little ---- */
const EASE_HIP: [f64; 5] = [0.941, 0.85, 0.272, -1.83, 0.199]; const EASE_HIP_W: [f64; 3] = [-0.086, -0.205, 0.57]; const EASE_NEAR: [f64; 5] = [0.03, 0.10, 0.135, -0.30, 0.06]; const EASE_FREE: [f64; 5] = [0.03, 0.16, 0.066, -0.4, 0.1]; const EASE_FREE_W: [f64; 3] = [0.15, 0.20, -0.05];
const REST: [f64; 5] = [0.03, 0., 0.084, -0.2, 0.]; const OUT: f64 = 0.04; const PUSH: f64 = 0.08;
const WRIST_REST: [f64; 3] = [0.10, 0.22, -0.06]; const CURL_REST: [f64; 5] = [0.12, 0.26, 0.34, 0.42, 0.48]; const CURL_HIP: [f64; 5] = [-0.28, 0.22, 0.25, 0.18, 0.06];
fn arm(a: Arm) -> ([f64; 8], [f64; 5]) {
    match a {
        Arm::Wave => ([-0.538, 0.264, 0.452, -2.026, -0.211, 0.144, 1.204, 0.452], [-0.05, 0.02, 0.02, 0.05, 0.10]), Arm::Back => ([-0.538, 0.264, 0.452, -2.026, -0.211, 0.144, 1.204, 0.452], [0.10, 0.24, 0.32, 0.42, 0.50]),
        Arm::Heart => ([-0.11, 0.668, 0.679, -2.335, 0.254, -0.336, -0.318, -0.479], [-0.34, 0.06, 0.10, 0.16, 0.24]), Arm::Hand => ([-0.689, 0.351, 0.311, -1.965, -0.372, 0.01, -1.059, -0.399], [0.02, 0.12, 0.22, 0.32, 0.42]),
        Arm::Lips => ([-0.691, 0.494, 0.274, -2.062, 0.702, -0.565, -0.012, 0.488], [0.62, -0.17, 1.32, 1.36, 1.38]), Arm::Lower => ([0.05, 0.10, 0.18, -1.90, 0.20, -0.05, 0.10, 0.20], [0.30, 0.25, 0.60, 0.70, 0.75]),
        Arm::Shrug => ([0.10, -0.222, 0.06, -1.92, 0.13, -0.40, -1.111, 0.30], [-0.05, 0.08, 0.13, 0.20, 0.28]),
    }
}
/// where her finger goes when she hushes: the tip of her right forefinger, held straight, and where that is against her head: across her lips, ending just above the upper one, clear of her nose
const KNUCKLE: V3 = v3(-21.36, -85., -5.5); const TIP: V3 = v3(-21.76, -91.33, -5.89); const HUSH: V3 = v3(0.75, -4.1, 9.0);
/// what her arms do in a mood: right (0) or left (1)
fn gesture(m: Mood, side: usize) -> Option<[f64; 5]> { Some(match (m, side) { (Mood::Thinking, 0) => [-0.57, 0.363, 0.34, -2.112, 0.615], (Mood::Thinking, _) => [-0.094, 0.998, 0.431, -1.424, 0.391], (Mood::Coding, _) => [0.05, 0.24, 0.10, -1.39, 0.25], (Mood::Talking, 0) => [-0.10, 0.06, 0.11, -1.53, 0.07], (Mood::Talking, _) => [-0.03, 0.06, 0.10, -1.30, 0.06], (Mood::Error, _) => [0., -0.31, 0.02, -1.86, -0.27], (Mood::Done, 0) => [0.02, 0., 0.056, -0.35, 0.], (Mood::Done, _) => [-0.63, -0.21, 0.43, -2.22, -0.14], _ => return None }) }
fn wrist(m: Mood, side: usize) -> [f64; 3] { match (m, side) { (Mood::Thinking, 0) => [-0.733, -0.432, -0.234], (Mood::Thinking, _) => [0.111, -1.238, -0.266], (Mood::Coding, _) => [0.15, 1.28, 0.13], (Mood::Talking, 0) => [-0.07, -0.81, -0.27], (Mood::Talking, _) => [-0.15, -0.83, -0.24], (Mood::Error, _) => [-0.38, -1.20, 0.], (Mood::Done, 1) => [0.06, 0.79, 0.30], _ => WRIST_REST } }
fn curl(m: Mood, side: usize) -> [f64; 5] { match (m, side) { (Mood::Thinking, 0) => [0.25, 0.30, 0.85, 0.98, 1.02], (Mood::Thinking, _) => [0.15, 0.40, 0.46, 0.52, 0.55], (Mood::Coding, _) => [0.08, 0.38, 0.40, 0.44, 0.50], (Mood::Talking, _) => [0.05, 0.14, 0.24, 0.34, 0.44], (Mood::Error, _) => [0.05, 0.16, 0.22, 0.30, 0.38], (Mood::Done, 1) => [-0.05, 0.02, 0.02, 0.05, 0.10], _ => CURL_REST } }

/// what the dome asks of her body for this moment, see dome.rs. Arms and fingers: right, left
#[derive(Clone, Copy)] pub struct Work { pub wide: bool, pub arms: [[f64; 8]; 2], pub curl: [[f64; 5]; 2], pub speed: f64, pub turn: f64, pub pelvis: f64, pub hip: f64, pub gaze: [f64; 2], pub bow: f64 }

// the walk itself is a recording, see gait.rs. LENS: degrees. STAND: how far each foot is from the middle when she stands. ASIDE: how far she turns to walk across. PACE: how much of the walker's speed she takes. TOES: how far they curl up as the heel lands. SLOW: her speed at the last step, a part of her full one
const LENS: f64 = 22.; const STAND: f64 = 6.4; const ASIDE: f64 = 1.45; const PACE: f64 = 1.; const TOES: f64 = 0.36; const SLOW: f64 = 0.62;

struct Springs { ex: S, ey: S, yaw: S, pit: S, rol: S, body: S, y: S, z: S, tilt: S, wink: S, lift: S, sm_l: S, sm_r: S, br_l: S, br_r: S, down: S, worry: S, oo: S, jaw: S, lid: S, rain: S, pulse: S, turn: S, dolly: S, pelvis: S, face: S, sway: S, arm: [[S; 5]; 2], wrist: [[S; 3]; 2], fx: [S; 8], low: S, cov: S, own: S, post: S, hip: S, push: S, bow: S, still: S, pan: S, seal: S }
struct Jump { t: f64, done: bool, walk: bool }

pub struct Mind {
    s: Springs, t: f64, pub name: Mood, m: Look, tone: Tone, pub calm: bool, lips: Option<Lips>, beats: i32, stress: f64, flow: f64, breath_t: f64, breath: f64, pub work: Option<Work>, cam_z: f64, near: f64, pub close: bool, pos: V3, goal: V3, speed: f64, step: f64, stride: f64, pivot: f64, going: bool, old: Option<V3>, old_v: Option<V3>, acc: V3, skip: bool,
    gait: Gait, pub went: f64, side: f64, way: f64, off: bool, down: [Option<(f64, f64)>; 2], pub glance: f64,      // across: cm gone to the right so far, which way (0: not walking), cm to go, whether she still means to, where each planted foot is
    gx: f64, gy: f64, mx: f64, my: f64, next: f64, micro: f64, look_side: f64, read: i64, point: Option<[f64; 2]>, point_age: f64, blink_in: f64, blink_t: f64, blink_d: f64, again: bool, quirk_in: f64, extra: Option<Moment>, plan: Vec<Moment>, deck: Vec<&'static str>, scene: &'static str, sign: Option<&'static str>, sd: f64, lead: f64, side_in: f64, hip_arm: bool, arm_in: f64, poise: f64, unwind: f64,
    pub dis: f64, jump: Option<Jump>, heel: [f64; 2], fin: [S; 10], shake_t: f64, shakes: i32, shake_n: f64, nod: i32, nod_in: f64, brow_hit: f64, syl: f64, word: i32, shut: bool, since: f64, glitch_in: f64, pub effort: f64, level: [f64; 3], wside: f64, scenes: HashMap<&'static str, Vec<Moment>>, rng: Rng,
}

impl Mind {
    pub fn new(av: &mut Avatar) -> Mind {
        let near = 112.; let a = s(6., 0.82); let w = [s(10., 0.5), s(6., 0.8), s(10., 0.5)]; let mut fin = [s(7., 0.9); 10]; for (i, f) in fin.iter_mut().enumerate() { f.x = CURL_REST[i % 5]; f.to = f.x; } let pos = v3(0., 0., 570. - near);
        let mut m = Mind { s: Springs { ex: s(60., 0.95), ey: s(60., 0.95), yaw: s(5.6, 0.7), pit: s(5.6, 0.74), rol: s(4.2, 0.78), body: s(2.5, 0.82), y: s(4.2, 0.55), z: s(3., 0.85), tilt: s(5., 0.7), wink: s(22., 1.), lift: s(4.5, 0.9), sm_l: s(9., 0.9), sm_r: s(7.5, 0.9), br_l: s(13., 0.8), br_r: s(11., 0.8), down: s(9., 0.9), worry: s(8., 0.9), oo: s(17., 0.9), jaw: s(26., 0.85), lid: s(9., 1.), rain: s(2., 1.), pulse: s(3., 1.), turn: s(7., 0.75), dolly: s(2.3, 1.), pelvis: s(3.6, 0.9), face: s(4.2, 0.85), sway: s(1.6, 1.), arm: [[a; 5]; 2], wrist: [w; 2], fx: [s(5., 1.); 8], low: s(5., 1.), cov: s0(3.2, 1., 0.21), own: s(4., 1.), post: s(1.7, 1.), hip: s(1.3, 1.), push: s(1.25, 1.), bow: s(1.5, 1.), still: s(3., 1.), pan: s(1.6, 1.), seal: s(7., 1.) },
            t: 0., name: Mood::Idle, m: L0, tone: Tone::Plain, calm: false, lips: None, beats: 2, stress: 0., flow: 0., breath_t: 0., breath: 0., work: None, cam_z: 570., near, close: true, pos, goal: pos, speed: 0., step: 0., stride: 30., pivot: 0., going: false, old: None, old_v: None, acc: V3::default(), skip: false, gait: Gait::new(&std::env::var("AVATAR_WALK").ok().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_else(|| include_str!("../assets/walk.txt").into())), went: 0., side: 0., way: 0., off: false, down: [None; 2], glance: 3.,
            gx: 0., gy: 0., mx: 0., my: 0., next: 0., micro: 0., look_side: 1., read: 0, point: None, point_age: 99., blink_in: 1.5, blink_t: -1., blink_d: 1., again: false, quirk_in: 3.2, extra: None, plan: vec![], deck: vec!["hello", "tilt"], scene: "", sign: None, sd: 1., lead: -1., side_in: 12., hip_arm: false, arm_in: 1.5, poise: 0., unwind: 0.,
            dis: 0., jump: None, heel: [0.; 2], fin, shake_t: 0., shakes: 0, shake_n: 0., nod: 0, nod_in: 0., brow_hit: 0., syl: 0., word: 6, shut: false, since: 0., glitch_in: 4., effort: 0., level: [0.; 3], wside: 1., scenes: scenes(), rng: Rng::new() };
        for _ in 0..90 { m.sub(av, 1. / 60.); } m.dis = 1.; m.jump = Some(Jump { t: 0.42, done: true, walk: false }); m.apply(av); m
    }
    pub fn set(&mut self, av: &mut Avatar, name: Mood) {
        let was = self.name; self.name = name; self.m = look(name); self.tone = Tone::Plain; self.next = 0.; if !self.signing() { self.extra = None; self.plan.clear(); self.quirk_in = if name == Mood::Idle { self.rng.r(1.8, 3.4) } else { self.rng.r(6., 11.) }; } let k = if self.calm { 0.35 } else { 1. };
        if name != was { self.since = 0.; self.blink(1, 1.); }      // people blink when their attention shifts
        match name {
            Mood::Error => { self.stress = (self.stress + 1.).min(3.); av.glitch = if self.calm { 0. } else { 0.55 + 0.15 * self.stress }; self.s.pit.v -= 1.5 * k; self.s.z.v -= 22. * k; self.shake_t = 0.15; }
            Mood::Done => { self.stress = 0.; self.s.y.v += 30. * k; self.s.pit.v += 1.2 * k; self.nod = 2; self.nod_in = 0.55; }
            Mood::Talking => { self.nod = 1; self.nod_in = 0.35; } Mood::Coding => self.s.pit.v += 0.5, _ => {}
        }
    }
    pub fn set_tone(&mut self, t: Tone) {
        if t == self.tone || self.name != Mood::Talking { return; } self.tone = t; let b = look(Mood::Talking);
        self.m = match t { Tone::Plain => b, Tone::Happy => Look { smile: 0.58, brow: [0.35, 0.35], lid: 0.02, ..b }, Tone::Worried => Look { smile: -0.12, brow: [0., 0.], worry: 0.8, head: [0.02, 0.08, -0.08], ..b }, Tone::Stern => Look { smile: -0.40, brow: [0., 0.], down: 1.2, low: 0.30, lid: 0., head: [0., 0.10, -0.05], fx: [0.25, 0., 0., 0.30, 0., 0., 0.30, 0.], ..b } };
    }
    /// her real voice moves the mouth; without one (none) it is made up
    pub fn speak(&mut self, l: Option<Lips>) { self.lips = l; if l.is_some_and(|l| l.beat) { self.beats -= 1; if self.beats <= 0 { self.beats = 1 + self.rng.below(3) as i32; self.s.pit.v += self.rng.r(0.2, 0.5); if self.rng.chance(0.35) { self.brow_hit = 0.25; } } } }
    pub fn react(&mut self, name: &str) { if !self.going && self.side == 0. && !self.signing() { self.play(name); } }      // a passing expression on top of whatever she is doing
    /// a sign to you that comes before everything else, whatever her mood: "shush". If she is walking she stops first
    pub fn sign(&mut self, name: &'static str) { self.sign = Some(name); self.halt(); }
    /// no longer meant: one she has not begun is dropped, and a finger on her lips comes down now
    pub fn unsign(&mut self) { self.sign = None; while self.signing() && self.extra.as_ref().is_some_and(|x| x.arms == Some(Arm::Lips)) { self.cue(); } }
    pub fn signing(&self) -> bool { self.extra.as_ref().is_some_and(|x| x.on("sign")) }
    fn blink(&mut self, n: i32, slow: f64) { if self.blink_t < 0. { self.blink_t = 0.; self.blink_d = slow; } self.again = n > 1; }
    fn play(&mut self, name: &str) { let Some(p) = self.scenes.get(name).cloned() else { return }; self.sd = if name == "shoulder" { self.lead } else if p.iter().any(|m| m.arms.is_some()) { -self.lead } else { self.rng.side() }; self.quirk_in = p.iter().map(|m| m.n("d")).sum::<f64>() + self.rng.r(2.4, 6.); self.plan = p; self.cue(); }
    fn cue(&mut self) { if self.plan.is_empty() { self.extra = None; return; } let mut m = self.plan.remove(0); let d = m.n("d") * self.rng.r(0.88, 1.14); m.v.insert("d", d); if let Some(b) = m.g("blink") { self.blink(1, b); } if m.on("nod") { self.nod = m.n("nod") as i32; self.nod_in = 0.1; } self.extra = Some(m); }
    fn next_scene(&mut self) {
        if self.deck.is_empty() { let mut d = DECK.to_vec(); for i in (1..d.len()).rev() { let j = self.rng.below(i + 1); d.swap(i, j); } if d[0] == self.scene { d.rotate_left(1); } self.deck = d; }
        self.scene = self.deck.remove(0); if self.scene == "shrug" && self.range() < 200. { self.scene = "nod"; } let n = self.scene; self.play(n);
    }
    /// a point on the stage in cm, such as the mouse
    pub fn look_at(&mut self, x: f64, y: f64) { self.point = Some([x, y]); self.point_age = 0.; }
    fn near_z(&self) -> f64 { 570. - self.near }
    fn range(&self) -> f64 { self.cam_z - self.pos.z }
    pub fn view(&self) -> f64 { self.range() - self.s.push.x }
    pub fn at(&self) -> V3 { self.pos }
    pub fn walk_in(&mut self) { self.close = true; self.pos = v3(0., 0., -420.); self.goal = self.pos; self.speed = 0.; self.skip = true; self.dis = 1.; self.jump = Some(Jump { t: 0.42, done: true, walk: true }); }
    /// breaks into characters and re-forms
    pub fn reform(&mut self) { self.jump = Some(Jump { t: -0.18, done: false, walk: false }); }

    /// across the screen, in cm; to the left if negative. False if she is busy with something else
    pub fn stroll(&mut self, cm: f64) -> bool { if self.name != Mood::Idle || self.moving() || self.work.is_some() || !self.close || cm.abs() < 20. { return false; } self.side = cm.signum(); self.way = cm.abs(); self.off = true; self.glance = self.rng.r(1.5, 4.); self.blink(1, 1.); true }
    /// comes to a stop within a step or two and turns back to you
    pub fn halt(&mut self) { if self.speed > 0. { self.way = self.way.min(self.speed * self.speed / 160.); } else { self.off = false; } }
    /// her full speed, cm a second
    fn full(&self) -> f64 { self.gait.stride / self.gait.secs * PACE }
    /// how much of a full step she takes at this speed, and the ground one step covers
    fn reach(&self) -> f64 { 0.45 + 0.55 * clamp(self.speed / self.full(), 0., 1.) }
    fn phase(&self) -> f64 { self.step / TAU }
    /// time to brake: from here she comes to rest just as her feet are side by side
    fn last_step(&self, brake: f64) -> bool { let left = self.gait.to_pass(self.phase()) * 2. * self.stride; let need = self.speed * self.speed / (2. * brake); left > 0.3 * need && left <= need }
    pub fn strolling(&self) -> bool { self.side != 0. }
    fn across(&mut self, dt: f64) {      // steps back until all of her shows, turns, walks, turns to you again
        // she sets off and stops as her feet pass each other: then neither has to slide to where it should be
        const BRAKE: f64 = 260.; let full = self.full(); let slow = full * SLOW; let to = ASIDE * self.side; let set = (self.s.face.x - to).abs() < 0.12 && self.s.face.v.abs() < 0.25 && self.s.dolly.x > 0.88 * (570. - self.near); if self.off && set && !self.going { self.step = self.gait.pass[0] * TAU; }
        if self.off && self.going && self.way < 0.6 * self.stride + 4. && self.speed < slow * 1.12 && self.last_step(BRAKE) { self.off = false; } let on = self.off; let far = on && (self.going || set); self.going = far; let want = if far { (2. * 90. * (self.way - 0.5 * self.stride).max(0.)).sqrt().clamp(slow, full) } else { 0. };
        let gather = self.gather(); self.speed += clamp(want - self.speed, if on { -110. } else { -BRAKE } * dt, 110. * dt * gather); if self.speed < 0.01 { self.speed = 0.; } self.s.face.to = if on || self.speed > 2. { to } else { 0. }; self.s.face.run(dt); self.pivot = if far { 0. } else { clamp(self.s.face.v.abs() / 1.5, 0., 1.) }; self.stride = self.gait.stride * 0.5 * self.reach(); self.step += self.speed * dt / self.stride * PI + self.pivot * dt * 6.;
        if !on && self.speed == 0. && self.s.face.x.abs() < 0.25 { self.side = 0.; }
    }
    /// how far the ground went by under the foot that is down; she moves by exactly this, so the foot cannot slide
    fn ground(&mut self, w: f64) {
        let (u, a) = (self.phase(), w * self.reach()); let g = self.gait.at(u); let now = [0, 1].map(|q| self.gait.load(q, u).map(|x| (a * g.foot[q][1], (PI * x).sin().powi(2) + 1e-6))); let (mut a, mut b) = (0., 0.);
        for (p, q) in self.down.iter().zip(&now) { if let (Some(p), Some(q)) = (p, q) { if q.0 - p.0 < 20. { a += q.1 * (p.0 - q.0); b += q.1; } } } self.down = now; if b == 0. { return; } let d = clamp(a / b, 0., 8.); if self.side != 0. { self.way -= d; self.went += self.side * d * self.s.face.x.sin().abs(); } else { self.pos.z += d; }
    }

    fn travel(&mut self, dt: f64) {      // towards you
        if self.side != 0. { return self.across(dt); }
        const BRAKE: f64 = 260.; let r = self.goal.z - self.pos.z; let full = self.full(); let slow = full * SLOW; if r > 40. && !self.going && self.speed == 0. { self.going = true; self.step = self.gait.pass[0] * TAU; }
        if self.going && r < 0.6 * self.stride + 4. && (self.speed < slow * 1.12 && self.last_step(BRAKE) || r < -20.) { self.going = false; } let far = self.going; let want = if far { (2. * 90. * (r - 0.5 * self.stride).max(0.)).sqrt().clamp(slow, full) } else { 0. };
        let gather = self.gather(); self.speed += clamp(want - self.speed, if far { -110. } else { -BRAKE } * dt, 110. * dt * gather); if self.speed < 0.01 { self.speed = 0.; } self.s.face.to = 0.; self.s.face.run(dt); self.pivot = if far { 0. } else { clamp(self.s.face.v.abs() / 1.5, 0., 1.) }; self.stride = self.gait.stride * 0.5 * self.reach(); self.step += self.speed * dt / self.stride * PI + self.pivot * dt * 6.;
        if !far { self.pos.z += r * (1. - (-3. * dt).exp()); }      // the last few cm: only her face shows by now
    }
    fn gather(&self) -> f64 { let s = &self.s; if self.speed > 12. { return 1.; } let r = ((s.body.x.abs() - 0.08) / 0.24).max((s.sway.x.abs() - 0.5) / 1.3).max(self.heel[0] / 0.34).max(self.heel[1] / 0.34); 1. - 0.94 * smooth(r * 1.25 - 0.15) }      // she comes out of her pose before the first step
    /// one foot: where the recording has it, made shorter for a slower step, with the sole exactly on the floor whenever it is down
    fn foot(&self, av: &Avatar, q: usize, g: &Step, w: f64, relax: f64) -> Foot {
        let sd = q as f64 * 2. - 1.; let j = av.joints[11 + 3 * q]; let up = j.y - av.floor; let [x, z, clear, pitch, yaw, knee] = g.foot[q]; let u = self.phase(); let load = self.gait.load(q, u); let pit = pitch * w + relax; let (s, c) = pit.sin_cos();
        let air = if load.is_some() { 0. } else { self.gait.air(q, u) }; let step = 5.3 * self.pivot * (1. - w) * (PI * air).sin().powi(2);      // turning on the spot, she picks her feet up
        let (heel, ball) = (up * c + av.heel * s, (up - av.toe_h) * c + av.ball * s + av.toe_h); let y = heel.max(ball); let t = smooth((ball - heel) / 2. + 0.5); let (hz, bz) = (av.heel * c - up * s - av.heel, av.ball * c - (up - av.toe_h) * s - av.ball);
        let flat = if load.is_some() { 1. } else { 1. - smooth(air / 0.55) };
        Foot { at: v3(lerp(sd * STAND, x, w), av.floor + y + clear.max(0.) * w + step, z * w * self.reach() - lerp(hz, bz, t) + j.z), pitch: pit, toe: -pit.max(0.) * flat - TOES * smooth(-pit / 0.12), yaw: lerp(sd * 0.13, yaw, w), knee: knee * w - sd * 1.1 * relax }
    }
    fn skeleton(&mut self, av: &mut Avatar, dt: f64) {
        let busy_now = self.going || self.speed > 1. || self.side != 0. && self.off; let t = self.t; let signing = self.signing(); let k = if self.calm { 0.4 } else { 1. }; let w = smooth(self.speed / (0.5 * self.full())); self.ground(w); let rec = self.gait.at(self.phase()); let away = w * self.reach(); let br = self.breath; let s = &mut self.s;
        s.sway.to = k * (0.85 * (1. - 0.5 * s.hip.x.abs()) * wave(t * 0.16, 21.) + s.hip.x) * (1. - w) * (1. - self.pivot); s.sway.run(dt); let sw = s.sway.x;
        for (i, h) in self.heel.iter_mut().enumerate() { let sd = i as f64 * 2. - 1.; let to = if busy_now { 0. } else { 0.34 * smooth((sd * sw - 0.55) / 0.9) }; *h += clamp(to - *h, -2.2 * dt, 0.55 * dt); if *h < 0.002 && to == 0. { *h = 0.; } }
        // standing: her weight over one hip. Walking: the recording. In between: some of each. The head stays level
        let still = 1. - w; let bow = s.bow.x; let mut r = av.rot.clone(); let [g0, g1, g2] = rec.spine.map(|v| v * w); let chest = g0 + g1 + g2;
        r[0] = v3(0.05 * still, s.pelvis.x, -0.050 * sw) + g0; r[1] = v3(-0.0625 * still + 0.012 * br + 0.55 * bow, s.body.x * 0.4, 0.0475 * sw) + g1; r[2] = v3(-0.025 * still - 0.015 * br + 0.45 * bow, s.body.x * 0.6, 0.040 * sw + s.tilt.x) + g2; self.level = [-0.88 * chest.y, -0.032 * sw - 0.85 * chest.z, -0.90 * chest.x];
        let hip = v3(-2.4 * sw + rec.hip.x * w, (0.35 - 0.5 * sw.abs()) * still + rec.hip.y * w, rec.hip.z * away); self.since += dt;
        let name = self.name; let ease = self.poise > 0.9 && w < 0.05; let busy = w > 0.25; let waved = name == Mood::Done && self.since > 3.2; let hi = if name == Mood::Done && !busy && !waved { clamp(self.since / 0.6 - 0.5, 0., 1.) * (t * 7.5).sin() * k } else { 0. }; let talk = self.m.talk && !busy && !signing; let x = self.extra.as_ref(); let wk = self.work.filter(|_| w < 0.05 && !signing);
        for q in 0..2usize {
            let (b, sd) = if q == 0 { (3, -1.) } else { (6, 1.) }; let under = ease && sd * sw < -0.3;
            let scene = x.filter(|x| wk.is_none() && x.arms.is_some() && if signing { q == 0 } else { ease && (x.on("both") || sd == -self.lead) }); let act: Option<([f64; 8], [f64; 5])> = wk.map(|w| (w.arms[q], w.curl[q])).or_else(|| scene.map(|x| arm(x.arms.unwrap()))); let waving = scene.is_some_and(|x| x.on("wave")); let akimbo = act.is_none() && under && self.hip_arm;
            let g: [f64; 5] = if let Some((a, _)) = act { [a[0], a[1], a[2], a[3], a[4]] } else if ease { if akimbo { EASE_HIP } else if under { EASE_NEAR } else { EASE_FREE } } else if !busy && !waved { gesture(name, q).unwrap_or(REST) } else { REST };
            let wq = if let Some(w) = wk { w.speed } else if act.is_some() { if signing { 6. } else { 4.2 } } else if signing { 2.6 } else if ease { 3.2 } else if w < 0.6 { 8. } else { 6. }; let n = if wk.is_some() { 0. } else if talk { 0.16 * wave(t * 2.1, sd * 5.) } else if name == Mood::Coding && !busy { 0.035 * wave(t * 9., sd * 3.) } else { 0. };
            for i in 0..5 { let v = &mut s.arm[q][i]; v.w = wq; v.to = g[i] + match i { 0 => n, 3 => n + if wk.is_none() && talk { 0.22 * wave(t * 1.7, sd * 9.) } else { 0. }, 4 => (if q == 1 { 0.30 * hi } else { 0. }) + if waving { 0.30 * (t * 7.5).sin() * k } else { 0. }, _ => 0. }; v.run(dt); }
            let a = &s.arm[q]; let [ga, ge, gw] = rec.arm[q].map(|v| v * w);
            r[b] = v3(a[0].x - bow + 0.012 * wave(t * 0.5, sd), -a[1].x * sd, sd * (a[2].x + if ease { PUSH * a[3].v.abs().min(2.4) } else { 0. } - 0.012 * br + (if self.unwind > 0. && self.unwind < 0.9 { 0.030 } else { 0.013 }) * f64::max(0., sd * hip.x))) * still + ga + v3(0., 0., sd * OUT * w);
            r[b + 1] = v3(a[3].x, -a[4].x * sd, 0.) * still + ge;
            let h = if let Some((a, _)) = act { [a[5], a[6], a[7] + if waving { 0.16 * (t * 7.5 - 0.6).sin() * k } else { 0. }] } else if ease { if akimbo { EASE_HIP_W } else { EASE_FREE_W } } else if !busy && !waved { wrist(name, q) } else { WRIST_REST };
            let idle = (if akimbo { 0.015 } else { 0.05 }) * wave(t * 0.45, sd * 13.); let live = if busy || wk.is_some() || signing { 0. } else if self.m.talk { 0.26 * wave(t * 1.9, sd * 17.) } else if name == Mood::Coding { 0.13 * wave(t * 11., sd * 19.) } else { 0. };
            let v = &mut s.wrist[q]; v[0].to = h[0] + live + idle; v[1].to = h[1]; v[2].to = h[2] + (if q == 1 { 0.22 * hi } else { 0. }) + if talk && wk.is_none() { 0.22 * wave(t * 1.4, sd * 23.) } else { idle }; for v in v.iter_mut() { v.run(dt); } r[b + 2] = v3(v[0].x, -sd * v[1].x, sd * v[2].x) * still + gw;
            let cu = if let Some((_, c)) = act { c } else if ease { if akimbo { CURL_HIP } else { CURL_REST } } else if !busy && !waved { curl(name, q) } else { CURL_REST };      // fingers close and open one after another
            for i in 0..5 { let fi = i as f64; let f = &mut self.fin[q * 5 + i]; f.to = cu[i] * (1. - 0.10 * w) + (if scene.is_some_and(|x| x.on("fan")) { (0.10 + 0.55 * f64::max(0., (t * 2.6 - fi * 0.55).sin())) * k } else { 0. }) - (if i > 0 { 0. } else { 0.08 * w }) + if busy || akimbo || wk.is_some() || signing { 0. } else if name == Mood::Coding { 0.24 * wave(t * 8., sd * 7. + fi * 11.) } else if self.m.talk { 0.10 * wave(t * 1.3, sd * 5. + fi * 0.4) } else { 0.045 * wave(t * 0.3, sd * 3. + fi * 0.5) }; f.w = if wk.is_some() { 14. - fi } else if name == Mood::Coding { 22. } else { 7.5 - fi * 0.5 }; f.run(dt); }
        }
        self.s.seal.to = if signing && x.is_some_and(|x| x.arms == Some(Arm::Lips)) { 1. } else { 0. }; self.s.seal.w = if self.s.seal.to > 0. { 7. } else { 16. }; self.s.seal.run(dt); if self.s.seal.x > 0.01 { av.touch(&mut r, 3, TIP, av.head.point(HUSH), self.s.seal.x); }      // her finger stays on her lips however her head moves
        av.rot = r; av.shrug = self.s.lift.x; let feet = [self.foot(av, 0, &rec, w, self.heel[0]), self.foot(av, 1, &rec, w, self.heel[1])]; av.pose(hip, Some(&feet));
        let e = &av.bones[2].0; self.s.pan.to = clamp((220. - self.range()) / 80., 0., 1.) * (e[4] * -7.5 + e[8] * -5.6 + e[12]); if self.skip { self.s.pan.x = self.s.pan.to; } self.s.pan.run(dt);      // up close the view follows her face when her weight shifts
    }
    fn gaze_step(&mut self, dt: f64) {
        self.next -= dt; if self.signing() { self.gx = 0.; self.gy = 0.; self.next = 0.3; return; } let g = self.m.gaze; if let (Some(w), true) = (self.work, g != Gaze::You) { [self.gx, self.gy] = w.gaze; return; }
        self.point_age += dt; if let (Some(p), true) = (self.point, self.point_age < 2.2 && g != Gaze::Read && g != Gaze::Up) { let r = self.range(); self.gx = clamp((p[0] - self.pos.x) * 0.022 * 96. / r, -0.62, 0.62); self.gy = clamp((p[1] - 1.) * 0.022 * 96. / r, -0.38, 0.38); self.next = 0.6; return; }
        if self.next > 0. { return; } let px = self.gx; let r = &mut self.rng; let mut to = |x: f64, y: f64, n: f64| { self.gx = x; self.gy = y; self.next = n; };
        match g {
            Gaze::Wander => if r.chance(0.70) { to(0., 0., r.r(2., 4.6)) } else { to(r.r(0.12, 0.42) * r.side(), r.r(-0.20, 0.10), r.r(0.7, 1.7)) },
            Gaze::Up => { let q = r.f(); if q < 0.14 { to(0., 0., r.r(0.6, 1.1)) } else if q < 0.26 { to(r.r(-0.2, 0.2), -0.2, r.r(0.6, 1.2)) } else { if r.chance(0.3) { self.look_side = -self.look_side; } to(self.look_side * r.r(0.24, 0.44), r.r(0.20, 0.32), r.r(1.1, 2.8)) } }
            Gaze::Read => { self.read += 1; let c = self.read % 5; let row = (self.read / 5 % 5) as f64; to(-0.21 + 0.42 * c as f64 / 4. + r.r(-0.02, 0.02), -0.10 - 0.035 * row, (if c == 4 { r.r(0.22, 0.34) } else { r.r(0.13, 0.26) }) * (1.25 - 0.55 * self.effort)); if r.chance(0.015) { to(0., 0., 0.7); } }
            Gaze::You => if r.chance(0.82) { to(0., 0., r.r(1.4, 3.2)) } else { to(r.r(-0.28, 0.28), r.r(-0.08, 0.14), r.r(0.4, 0.9)) },
            Gaze::Down => if r.chance(0.4) { to(0., 0.02, r.r(0.7, 1.4)) } else { to(r.r(-0.25, 0.25), r.r(-0.30, -0.18), r.r(0.8, 1.8)) },
        }
        if (self.gx - px).abs() > 0.30 && self.rng.chance(0.6) { self.blink(1, 1.); }
    }
    /// something small of her own; true if it set its own timer
    fn quirk(&mut self) -> bool {
        let k = if self.calm { 0.4 } else { 1. }; let one = |l: &[(&'static str, f64)]| Some(Moment { v: l.iter().copied().collect(), arms: None }); let i = self.rng.below(3);
        match self.name {
            Mood::Idle => { self.next_scene(); return true; }
            Mood::Talking => { self.sd = self.rng.side(); let a = &self.scenes["aside"]; let j = self.rng.below(a.len()); self.extra = Some(a[j].clone()); }
            Mood::Coding => { self.extra = [one(&[("d", 0.9), ("brow", 0.7)]), one(&[("d", 1.2), ("rol", 0.10), ("down", 0.4)]), one(&[("d", 0.5)])][i].clone(); if i == 2 { self.s.pit.v += 1.1 * k; } }
            Mood::Thinking => self.extra = [one(&[("d", 1.4), ("rol", -0.16), ("down", 0.5)]), one(&[("d", 1.2), ("brow", 0.9), ("pit", -0.05)]), one(&[("d", 1.3), ("oo", 0.5)])][i].clone(),
            Mood::Error => { self.extra = one(&[("d", 0.8)]); self.s.yaw.v += 5.2 * k * 0.7 * self.rng.side(); } _ => {}
        }
        false
    }
    fn talk(&mut self, dt: f64) {      // syllables, words, breaths
        self.syl -= dt; if self.syl > 0. { return; } let r = &mut self.rng; let s = &mut self.s; self.word -= 1;
        if self.word <= 0 { self.word = 3 + r.below(9) as i32; s.jaw.to = 0.; s.oo.to = 0.; self.syl = r.r(0.18, 0.55); if r.chance(0.5) { s.pit.v += 0.55; } if r.chance(0.3) { self.brow_hit = 0.3; } return; }
        self.shut = !self.shut && r.chance(0.55); s.jaw.to = if self.shut { 0.015 } else { r.r(0.05, 0.17) }; s.oo.to = if r.chance(0.3) { r.r(0.3, 0.8) } else { 0. }; self.syl = r.r(0.07, 0.14);
    }
    pub fn tick(&mut self, av: &mut Avatar, dt: f64) { let dt = dt.min(0.1); let n = (dt * 60. - 0.01).ceil().max(1.); for _ in 0..n as i32 { self.sub(av, dt / n); } self.apply(av); }
    fn sub(&mut self, av: &mut Avatar, dt: f64) {
        self.t += dt; let t = self.t; if self.sign.is_some() && !self.moving() { let n = self.sign.take().unwrap(); self.play(n); } let signing = self.signing(); let m = if signing { Look { gaze: Gaze::You, ..L0 } } else { self.m }; let x = self.extra.clone().unwrap_or_default(); let mut k = if self.calm { 0.4 } else { 1. }; self.gaze_step(dt);
        // walking, she looks where she is going, and now and then at you
        self.micro -= dt; if self.micro < 0. { self.mx = self.rng.r(-0.014, 0.014); self.my = self.rng.r(-0.010, 0.010); self.micro = self.rng.r(0.25, 0.95); }
        if self.side != 0. && self.name != Mood::Idle { self.halt(); } let ahead = self.side != 0. && self.off; if ahead { self.glance -= dt; if self.glance < -1.3 { self.glance = self.rng.r(2.5, 6.); } } let moving = self.going || ahead; let busy = moving || self.jump.is_some(); if busy && !self.plan.is_empty() { self.plan.clear(); self.extra = None; self.quirk_in = self.rng.r(1.5, 3.); }
        if let Some(e) = &mut self.extra { let d = e.n("d") - dt; e.v.insert("d", d); if d < 0. { self.cue(); } }
        self.quirk_in -= dt; if self.quirk_in < 0. { if busy { self.quirk_in = 1.; } else if !self.quirk() { self.quirk_in = if self.name == Mood::Talking { self.rng.r(3., 6.) } else { self.rng.r(7., 15.) }; } }
        if x.on("stare") && self.blink_in < 0.3 { self.blink_in = 0.3; } self.blink_in -= dt; if self.blink_in < 0. { let n = if self.rng.chance(0.16) { 2 } else { 1 }; self.blink(n, 1.); self.blink_in = m.blink * self.rng.r(0.45, 1.6); } if self.blink_t >= 0. { self.blink_t += dt / self.blink_d; if self.blink_t > 0.27 { self.blink_t = if self.again { 0. } else { -1. }; self.again = false; } }
        let s = &mut self.s;
        if self.shake_t > 0. { self.shake_t -= dt; if self.shake_t <= 0. { s.yaw.v += 3.4 * k; self.shakes = 3; self.shake_n = 0.14; } } if self.shakes > 0 { self.shake_n -= dt; if self.shake_n < 0. { s.yaw.v += (if self.shakes % 2 == 1 { -5.4 } else { 5.4 }) * k; self.shakes -= 1; self.shake_n = 0.15; } }
        if self.nod > 0 { self.nod_in -= dt; if self.nod_in < 0. { s.pit.v += (if !self.plan.is_empty() || self.extra.is_some() { 0.8 } else { 1.5 }) * k; self.nod -= 1; self.nod_in = 0.42; } }
        let sd = self.sd; let free = (self.point_age > 2.2 || signing) && !busy; let gx = x.g("gx").filter(|_| free).map_or(self.gx, |g| g * sd); let gy = x.g("gy").filter(|_| free).unwrap_or(self.gy); let off = clamp(wrap(s.face.x + s.turn.x), -1.15, 1.15); s.ex.to = self.mx + if ahead && self.glance > 0. { clamp(ASIDE * self.side - s.face.x, -0.9, 0.9) } else { gx - off }; s.ey.to = gy + self.my; s.ex.run(dt); s.ey.run(dt);
        let nerve = 0.02 * self.stress; let soft = if !busy && matches!(self.name, Mood::Idle | Mood::Talking) { if x.on("quick") { 1. } else if x.g("d").is_some() { 0.62 } else { 0.8 } } else { 1. };
        // how she holds herself while she stands: one shoulder towards you, her weight over one hip. It changes sides now and then, and it is gone before she walks
        let poise = if !moving && self.speed < 2. { (match self.name { Mood::Idle => 1., Mood::Talking => 0.6, _ => 0. }) * if self.calm { 0.5 } else { 1. } } else { 0. }; self.side_in -= dt; let mut flip = false; if self.side_in < 0. && self.extra.is_none() { self.lead = -self.lead; self.side_in = self.rng.r(10., 22.); self.hip_arm = false; self.arm_in = self.rng.r(1.8, 3.); flip = poise > 0.; } let l = self.lead;
        self.poise = if self.name == Mood::Idle { poise } else { 0. }; let range = self.cam_z - self.pos.z; if poise == 0. || range < 200. { self.hip_arm = false; self.arm_in = self.arm_in.max(1.2); } else if !self.hip_arm { self.arm_in -= dt; if self.arm_in < 0. { self.hip_arm = self.rng.chance(0.7); self.arm_in = 9.; } }
        if poise > 0. { self.unwind = 0.9; } else if self.unwind > 0. { self.unwind -= dt; } let out = if poise > 0. || self.unwind <= 0. { 0. } else if moving { 8. } else { 3. }; let or = |a: f64, b: f64| if a > 0. { a } else { b };
        s.post.w = if poise > 0. { 1.7 } else { or(out, 8.) }; s.hip.w = if poise > 0. { 1.3 } else { or(out, 8.) }; s.body.w = or(out, 2.5); s.sway.w = or(out, 1.6); s.post.to = poise * if let Some(q) = x.g("turn") { l * q * if l > 0. { 0.7 } else { 1. } * if self.hip_arm { 0.6 } else { 1. } } else if l > 0. { 0.20 } else { -0.27 }; s.hip.to = -poise * 1.75 * l;
        s.push.to = if self.close && !busy && !self.calm { x.n("near") } else { 0. }; s.push.w = if s.push.to < 0. { 2.2 } else { 1.25 }; s.bow.to = if busy { 0. } else { x.n("bow") * k }; s.still.to = x.n("still"); let w = self.work.filter(|_| !moving && !signing); let facing = if m.gaze == Gaze::You { 0.35 } else { 1. }; s.pelvis.to = 0.;
        if let Some(w) = w { s.pelvis.to = w.pelvis * facing; s.post.w = 3.6; s.hip.w = 2.6; s.body.w = 4.5; s.post.to = w.turn * facing; s.hip.to = w.hip * k; s.bow.to = w.bow; s.push.to = 0.; } s.dolly.to = if self.close && (self.work.is_some_and(|w| w.wide) || self.side != 0. && (ahead || self.speed > 2.)) { 570. - self.near } else { 0. }; for q in [&mut s.pelvis, &mut s.dolly, &mut s.post, &mut s.hip, &mut s.push, &mut s.bow, &mut s.still] { q.run(dt); } self.cam_z = 570. + s.dolly.x; let p = s.post.x; k *= 1. - 0.75 * s.still.x;
        s.yaw.w = 5.6 * soft; s.pit.w = 5.6 * soft; s.rol.w = 4.2 * soft; let damp = soft < 1.; s.yaw.z = if damp { 0.9 } else { 0.70 }; s.pit.z = if damp { 0.9 } else { 0.74 }; s.rol.z = if damp { 0.9 } else { 0.78 };
        s.yaw.to = s.ex.x * (0.56 + 0.30 * off.abs().min(1.)) + m.head[0] * self.look_side + (0.045 + nerve) * k * wave(t * 0.8, 1.) - 0.88 * p + x.n("yaw") * sd + if w.is_some() { 0.22 * s.ex.x } else { 0. }; s.pit.to = -s.ey.x * 0.50 + m.head[1] + x.n("pit") + 0.024 * k * wave(t * 0.7, 5.) + if !busy { 0.07 * s.yaw.v.abs() } else { 0. }; s.rol.to = m.head[2] * (if m.gaze == Gaze::Up { self.look_side } else { 1. }) + x.n("rol") * sd + 0.05 * l * poise - s.ex.x * 0.10 + 0.032 * k * wave(t * 0.55, 9.);
        s.yaw.run(dt); s.pit.run(dt); s.rol.run(dt); s.body.to = (s.yaw.x + 0.88 * p) * (if self.hip_arm { 0.10 } else { 0.30 }) + p + 0.03 * k * wave(t * 0.35, 3.); s.body.run(dt); s.turn.run(dt);
        if let Some(j) = &mut self.jump { j.t += dt; if j.t > 0. && j.t < 0.42 { self.dis = j.t / 0.42; } else if j.t >= 0.42 { if !j.done { j.done = true; self.skip = true; let a = self.rng.f() * TAU; av.strands.kick(18., a); } self.dis = 1. - (j.t - 0.42) / 0.62; if self.dis <= 0. { self.dis = 0.; if j.walk { self.goal = v3(0., 0., 570. - self.near); } self.jump = None; } } }
        s.z.to = if self.close { m.lean } else { 0. }; s.y.to = 0.; s.y.run(dt); s.z.run(dt); if flip { self.blink(1, 1.); } self.travel(dt); self.skeleton(av, dt);
        // whatever the chest does, the hair feels
        let s = &mut self.s; let a = s.face.x + s.turn.x; let e = av.bones[2].pos().around_y(a); let now = v3(self.pos.x + self.went + e.x, s.y.x.max(0.) + e.y, self.pos.z + e.z); let vel = match self.old { Some(o) if !self.skip => (now - o) * (1. / dt), _ => V3::default() }; let lim = |v: f64| clamp(v, -700., 700.); let acc = match self.old_v { Some(o) if !self.skip => { let d = (vel - o) * (1. / dt); v3(lim(d.x), lim(d.y), lim(d.z)) } _ => V3::default() }; self.old = Some(now); self.old_v = Some(vel); self.skip = false; self.acc = self.acc + (acc - self.acc) * 0.35; let own = self.acc.around_y(-a);
        s.tilt.to = clamp(-own.x * 0.0003, -0.10, 0.10) * k - 0.03 * l * poise; s.tilt.run(dt); if let Some(l) = self.lips { self.s.jaw.to = if l.shut { -0.01 } else { l.jaw }; self.s.oo.to = l.round; } else if m.talk { self.talk(dt); } else { self.s.jaw.to = x.n("jaw"); self.s.oo.to = m.oo + x.n("oo"); }
        let s = &mut self.s; self.brow_hit = (self.brow_hit - dt).max(0.); let bh = x.n("brow") + if self.brow_hit > 0. { 0.8 } else { 0. }; let (lf, rt) = if sd > 0. { (1., 0.) } else { (0., 1.) };
        s.sm_l.to = m.smile + x.n("smile") + lf * x.n("side"); s.sm_r.to = m.smile * 0.92 + x.n("smile") * 0.95 + rt * x.n("side"); s.br_l.to = m.brow[0] + bh + lf * x.n("arch"); s.br_r.to = m.brow[1] + bh * 0.8 + rt * x.n("arch"); s.wink.to = x.n("wink"); self.wside = sd; s.lift.to = x.n("lift"); s.wink.run(dt); s.lift.run(dt); s.down.to = m.down + x.n("down"); s.worry.to = m.worry + x.n("worry"); s.low.to = if poise > 0. { 0.12 } else { 0. } + x.n("low") + m.low; s.own.to = 0.; if let Some(c) = x.g("cover") { s.own.to = 1.; s.cov.to = c; }
        s.sm_l.w = if damp { 2.8 } else { 9. }; s.sm_r.w = if damp { 2.5 } else { 7.5 }; s.br_l.w = if damp { 5. } else { 13. }; s.br_r.w = if damp { 4.6 } else { 11. }; s.down.w = if damp { 3.6 } else { 9. }; s.lid.to = m.lid + 0.05 + x.n("lid"); s.rain.to = if self.work.is_some() { 0. } else { m.rain }; s.pulse.to = m.pulse;
        for q in [&mut s.sm_l, &mut s.sm_r, &mut s.br_l, &mut s.br_r, &mut s.down, &mut s.worry, &mut s.oo, &mut s.jaw, &mut s.lid, &mut s.rain, &mut s.pulse, &mut s.low, &mut s.cov, &mut s.own] { q.run(dt); }
        for (i, q) in FX.iter().enumerate() { let f = &mut s.fx[i]; f.to = or(x.n(q), m.fx[i]); if m.talk { match i { PRESS => f.to = if self.shut { 0.35 } else { 0. }, LOWER => f.to = clamp((s.jaw.to - 0.03) * 3.2, 0., 0.45), STRETCH => f.to = if self.shut || s.oo.to > 0.25 { 0. } else { clamp(s.jaw.to * 1.6, 0., 0.22) }, _ => {} } } f.w = if m.talk { 20. } else { 5. }; f.run(dt); }
        self.breath_t += dt * m.breath[0] * (1. + 0.25 * self.stress) * TAU; self.breath = ((self.breath_t - 0.45 * self.breath_t.sin()).sin() * 0.5 + 0.5) * (m.breath[1] + if x.on("sigh") { 1.3 } else { 0. }); self.flow += dt * m.flow * (1. + 0.9 * self.effort); self.stress = (self.stress - dt * 0.02).max(0.);
        self.glitch_in -= dt; if self.glitch_in < 0. { if !self.calm { av.glitch = av.glitch.max(self.rng.r(0.18, 0.42)); } self.glitch_in = self.rng.r(3.5, 9.); } av.glitch = (av.glitch - dt * if av.glitch > 0.5 { 0.5 } else { 1.1 }).max(0.);
        let s = &self.s; av.set_head(s.yaw.x + self.level[0], s.pit.x + 0.02 - 0.9 * s.bow.x + self.level[2], s.rol.x + self.level[1]); let h = av.head; av.strands.step(dt, &h, own, m.wind + 0.5 * self.stress);
    }
    fn apply(&mut self, av: &mut Avatar) {
        let s = &self.s; let b = self.blink_t; let b = if b < 0. { 0. } else if b < 0.075 { b / 0.075 } else if b < 0.11 { 1. } else { (1. - (b - 0.11) / 0.15).max(0.) }; let e = b * b * (3. - 2. * b);
        let rx = clamp((s.ex.x - s.yaw.x - s.body.x).sin() * 0.95, -0.34, 0.34); let ry = clamp((s.ey.x + s.pit.x).sin() * 0.95, -0.34, 0.24); av.u.set("uGaze", &[(rx + 0.10) as f32, ry as f32, (rx - 0.10) as f32, ry as f32]); let pupil = av.pupil * (0.36 + 0.10 * clamp(s.low.x, 0., 1.) + 0.03 * (self.t * 0.9).sin() + if self.name == Mood::Done { 0.06 } else { 0. }); av.u.f("uPupil", pupil);
        // the lids follow the eyes: they drop as she looks down
        let low = clamp((-ry - 0.13) / 0.21, 0., 1.); let lid = clamp(s.lid.x - ry * 0.75 + low * low * (3. - 2. * low), -0.30, 1.); let sq = s.sm_l.x.max(0.) * 0.10; let [up, ek, er, ec] = av.eye_lids; let mine = clamp((up + 2. * er * s.cov.x - er - ec - ry) / ek, -0.25, 1.); let rest = lid + sq + (mine - lid - sq) * s.own.x; let l = (rest + e * (1.02 - rest)).min(1.); let w = l + (1.01 - l) * clamp(s.wink.x, 0., 1.);
        av.u.set("uLid", &if self.wside < 0. { [w as f32, l as f32] } else { [l as f32, w as f32] }); av.u.f("uLow", clamp(s.low.x, 0., 1.)); let [k, k0] = av.smile; let (r, lf) = (muscles(s, s.sm_r.x * k + k0, s.br_r.x), muscles(s, s.sm_l.x * k + k0, s.br_l.x));
        let f: Vec<f32> = av.faces.iter().flat_map(|n| [r.iter().find(|q| q.0 == n).map_or(0., |q| q.1 as f32), lf.iter().find(|q| q.0 == n).map_or(0., |q| q.1 as f32)]).collect(); av.u.set("uFace", &f); av.u.f("uJaw", s.jaw.x.max(0.)); av.u.f("uBreath", self.breath - 0.5); let c: Vec<f32> = self.fin.iter().map(|f| f.x as f32).collect(); av.u.set("uCurl", &c);
        av.root = v3(self.pos.x, s.y.x.max(0.), self.pos.z + s.z.x); av.root_yaw = s.face.x + s.turn.x; let hand = av.root_matrix().mul(&av.bones[5]); av.u.f("uHush", clamp(s.seal.x, 0., 1.)); av.u.set("uHushA", &hand.point(KNUCKLE).f()); av.u.set("uHushB", &hand.point(TIP).f());
        // the lens stays put. As she comes closer it tilts up from her whole figure to her eyes; up close, step back and zoom in: a portrait lens keeps the face's true proportions
        let d = self.view(); let h = (LENS * PI / 360.).tan() * d; let mix = smooth((h - 21.) / 98.); let cy = 1.9 + (-77. - 1.9) * mix; let back = 105. * smooth((330. - d) / 200.); av.cam.fov = 360. / PI * (h / (d + back)).atan(); av.cam.pos = v3(self.pos.x * s.push.x / self.range() + s.pan.x, cy, self.cam_z - s.push.x + back);
        av.time = self.t; av.route = self.flow; av.rain = s.rain.x.max(0.); av.pulse = s.pulse.x.max(0.); av.dis = self.dis;
    }
    /// half the height of what the lens sees where she stands, cm
    pub fn half_height(&self) -> f64 { (LENS * PI / 360.).tan() * self.view() }
    pub fn eye_line(&self) -> f64 { 1.9 + (-77. - 1.9) * smooth((self.half_height() - 21.) / 98.) }
    pub fn moving(&self) -> bool { self.going || self.speed > 1. || self.jump.is_some() || self.side != 0. }
    pub fn is_near(&self) -> bool { (self.pos.z - self.near_z()).abs() < 5. && self.side == 0. }
}
/// what her moods mean in single muscles, for one side of the face. Cheeks and lower lids join in as a smile grows, which is what makes it look meant
fn muscles(s: &Springs, sm: f64, br: f64) -> [(&'static str, f64); 18] {
    let (g, d, w, o, l) = (sm.max(0.), s.down.x.max(0.), s.worry.x.max(0.), s.oo.x.max(0.), s.low.x.max(0.)); let f = |i: usize| s.fx[i].x;
    [("smile", 1.02 * g), ("cheek", (0.70 * g * g + 0.15 * g + 0.15 * l).min(1.)), ("dimple", 0.22 * g), ("squint", (0.30 * g * g + 0.35 * l).min(0.8)), ("wide", (0.5 * br - 0.3 * l).max(0.)), ("inner", 0.70 * br + 0.85 * w), ("outer", 0.85 * br), ("brow", 0.75 * d + 0.30 * w), ("nose", f(0) + 0.10 * d), ("sneer", f(1) + 0.30 * g * (s.jaw.x.max(0.) * 9.).min(1.)), ("lower", f(2)), ("sad", f(3) + 0.6 * (-sm).max(0.)), ("stretch", f(4)), ("pucker", 0.55 * o), ("funnel", 0.35 * o), ("press", f(5)), ("chin", f(6)), ("puff", f(7))]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_scene_is_there() { let s = scenes(); for n in DECK.iter().chain(["wince", "grimace", "aside", "shush"].iter()) { assert!(s.get(n).is_some_and(|m| !m.is_empty() && m.iter().all(|q| q.n("d") > 0.)), "{n}"); } assert_eq!(s["wave"][1].arms.map(|a| a as u8), Some(Arm::Wave as u8)); assert_eq!(s["trace"].len(), 6); }
    /// needs a graphics card: cargo test --release -- --ignored feet
    #[test] #[ignore]
    fn feet_stay_put_across() {
        let mut av = Avatar::new().unwrap(); av.size(300, 400, 100, 100); let mut m = Mind::new(&mut av); m.set(&mut av, Mood::Idle); for _ in 0..60 { m.tick(&mut av, 1. / 30.); }
        for way in [300., -300., 170., -260., 455.] {
            let from = m.went; assert!(m.stroll(way)); let (mut last, mut slid, mut walking, mut worst, mut top, mut secs, mut back) = ([None::<V3>; 2], [0f64; 2], 0., 0f64, 0f64, 0., 0f64);
            while m.strolling() && secs < 30. {
                let (was, before) = (m.went, m.down); m.tick(&mut av, 1. / 30.); secs += 1. / 30.; top = top.max(m.speed); back = back.max((was - m.went) * way.signum());
                for (i, b) in [15usize, 16].into_iter().enumerate() {
                    let mut p = av.bones[b].point(av.joints[b]).around_y(av.root_yaw); p.x += m.went; let flat = before[i].is_some() && m.down[i].is_some() && m.speed > 0. && m.down[i].unwrap().0 <= before[i].unwrap().0 + 5.;
                    if let (Some(q), true) = (last[i], flat) { let s = (p.x - q.x).abs(); worst = worst.max(s); slid[i] += s; walking += 1.; } last[i] = Some(p);
                }
            }
            println!("asked {way}, went {:.1} cm in {secs:.1} s, top speed {top:.0} cm/s; planted feet slid {:.1} and {:.1} cm in all, {worst:.2} at worst in a frame, over {walking}", m.went - from, slid[0], slid[1]); assert!(((m.went - from) - way).abs() < 40. && worst < 1.6 && back < 1e-9); for _ in 0..90 { m.tick(&mut av, 1. / 30.); } assert!(m.is_near() && !m.moving());
        }
    }
    /// needs a graphics card
    #[test] #[ignore]
    fn her_finger_finds_her_lips() {
        let mut av = Avatar::new().unwrap(); av.size(300, 400, 100, 100); let arm = [0.1, 0.1, 0.1, -1.4, 0., 0., 0., 0.]; let work = Work { wide: true, arms: [arm; 2], curl: [CURL_REST; 2], speed: 6., turn: 0.4, pelvis: 0.2, hip: 1., gaze: [0.5, 0.], bow: 0. };
        for (name, dome, walk) in [(Mood::Idle, false, false), (Mood::Talking, false, false), (Mood::Thinking, false, false), (Mood::Coding, true, false), (Mood::Blocked, false, false), (Mood::Idle, false, true)] {
            let mut m = Mind::new(&mut av); let run = |m: &mut Mind, av: &mut Avatar, secs: f64| for _ in 0..(secs * 30.) as i32 { m.work = dome.then_some(work); m.tick(av, 1. / 30.); }; m.set(&mut av, name); run(&mut m, &mut av, 3.); if walk { assert!(m.stroll(300.)); run(&mut m, &mut av, 2.5); assert!(m.moving()); }
            m.sign("shush"); let mut waited = 0.; while !m.signing() { run(&mut m, &mut av, 0.1); waited += 0.1; assert!(waited < 6.); } run(&mut m, &mut av, 1.); m.set(&mut av, if name == Mood::Talking { Mood::Idle } else { name });      // hushing her ends the sentence, which must not end the sign
            let mut worst = 0f64; for _ in 0..45 { run(&mut m, &mut av, 0.034); let tip = av.bones[2].rigid_inverse().point(av.bones[5].point(TIP)); worst = worst.max((tip - av.head.point(HUSH)).len()); } println!("{name:?}, dome {dome}, walking {walk}: waited {waited:.1} s, finger at most {worst:.2} cm off"); assert!(worst < 0.5);
            run(&mut m, &mut av, 4.); assert!(!m.signing() && m.s.seal.x < 0.01); m.sign("shush"); run(&mut m, &mut av, 1.); assert!(m.signing() && m.s.seal.x > 0.9); m.unsign(); run(&mut m, &mut av, 0.5); assert!(m.s.seal.x < 0.05); run(&mut m, &mut av, 1.5); assert!(!m.signing()); m.sign("shush"); m.unsign(); run(&mut m, &mut av, 1.); assert!(!m.signing());      // unmuted early
        }
    }
    #[test]
    fn springs_settle() { let mut q = s(60., 0.95); q.to = 1.; for _ in 0..60 { q.run(1. / 24.); } assert!((q.x - 1.).abs() < 1e-3); }
}

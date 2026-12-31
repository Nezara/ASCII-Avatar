//! Where she works: a dome of faint characters with walls of code running past on both sides. Every file, program or script is a point on the dome,
//! tethered to her hands while it is in use. She takes the latest job at a human pace; the others just flicker. Ported from the studio version.
use crate::{behind::*, body::Avatar, director::Kind, gl::*, ink::Ink, math::*, mind::{Mind, Work}};
use std::{f64::consts::{PI, TAU}, ptr::null_mut};

type Arm = [f64; 8]; type Col = [f64; 3];
// her loose arm in the chest frame: five arm angles, three for the wrist; solved so the palm faces the work
const REACH: Arm = [-1., -0.103, 0.342, -1.041, 0.033, 0.195, 1.403, 0.468]; const LOW: Arm = [-0.529, -0.163, 0.201, -1.047, -0.002, 0.223, 1.405, 0.472]; const HIGH: Arm = [-1.549, -0.132, 0.363, -1.109, 0.198, 0.2, 1.402, 0.459]; const GRAB: Arm = [-0.925, -0.218, 0.33, -1.08, -0.1, 0.341, 0.782, -0.376];
const DRAW: Arm = [-0.016, -0.02, -0.039, -1.713, 0.157, 0.366, -1.322, -0.103]; const PRESS: Arm = [-0.29, 0.169, 0.184, -1.586, 0.36, -0.288, -0.112, 0.397]; const HOLD: Arm = [0.13, -0.136, 0.127, -1.434, 0.031, -0.179, -1.372, -0.276]; const COCK: Arm = [-0.257, -0.2, 0.214, -2.32, 0.219, 0.315, 1.403, 0.456]; const GUARD: Arm = [-0.796, 0.089, 0.464, -2.069, 0.604, 0.601, 1.405, 0.452]; const BROW: Arm = [-1.106, 0.202, 0.197, -2.046, 0.233, 0.53, -0.958, -0.125];
const OPEN: [f64; 5] = [-0.05, 0.04, 0.03, 0.06, 0.12]; const SOFT: [f64; 5] = [0.10, 0.22, 0.30, 0.36, 0.42]; const GRIP: [f64; 5] = [0.45, 0.85, 0.95, 1.0, 1.0]; const FLAT: [f64; 5] = [0.05, 0.06, 0.06, 0.08, 0.12];
/// degrees round the dome, share of its height
const SLOTS: [(f64, f64); 18] = [(-52., 0.56), (56., 0.62), (-70., 0.74), (72., 0.42), (-44., 0.34), (44., 0.80), (-84., 0.50), (86., 0.66), (-104., 0.78), (106., 0.52), (-122., 0.40), (126., 0.72), (-146., 0.64), (150., 0.44), (176., 0.70), (-24., 0.90), (22., 0.93), (-166., 0.36)];
const COOL: Col = [0.42, 0.80, 1.]; const WARM: Col = [1., 0.56, 0.26]; const PALE: Col = [0.80, 0.95, 1.]; const MAX: usize = 900; const LINES: f64 = 32.; const HIGHT: f64 = 190.;
const LINE: f64 = 0.; const CODE: f64 = 1.; const LABEL: f64 = 2.; const BOX: f64 = 3.; const FULL: f64 = 4.; const SHUT: f64 = 5.; const GLOW: f64 = 6.; const PULSE: f64 = 7.;

#[derive(Clone, Copy, PartialEq, Debug)] enum Job { Read, Edit, Run, Lock, Flinch, Brow }
impl Job { fn time(self) -> f64 { match self { Job::Read => 2.7, Job::Edit => 3.1, Job::Run => 2.2, Job::Lock => 1.6, Job::Flinch => 0.8, Job::Brow => 1.7 } } fn work(self) -> bool { matches!(self, Job::Read | Job::Edit | Job::Run) } }
fn job(w: &str) -> Job { let w = w.to_lowercase(); let has = |l: &[&str]| l.iter().any(|p| w.starts_with(p)); if has(&["edit", "write", "create", "patch", "fix", "merge", "update", "delete"]) { Job::Edit } else if has(&["read", "search", "grep", "glob", "open", "fetch", "find", "list", "look", "view", "web"]) { Job::Read } else { Job::Run } }
#[derive(Clone)] struct Node { id: u32, name: String, slot: usize, open: i32, lit: f64, glow: f64, snap: f64, shut: bool, birth: f64, seen: f64, pulse: f64, w: f64, written: bool, kind: Job }
#[derive(Clone, Copy)] struct Act { kind: Job, node: Option<u32>, side: f64, t: f64, hit: bool }

struct Art { quads: Prog, dots: Prog, vao: u32, vbo: u32, points: u32, count: i32, label: Ink, label_tex: u32, behind: u32 }
#[derive(Default)] struct Sketch { v: Vec<f32>, o: V3 }

pub struct Dome { t: f64, pub on: bool, amt: f64, walls: f64, yaw: f64, yaw_to: f64, yaw_v: f64, slide: f64, slide_to: f64, run: f64, nodes: Vec<Node>, act: Option<Act>, want: Option<(u32, Job)>, last: Option<u32>, other: Option<u32>, newest: Option<u32>, rest: f64, effort: f64, seed: u64, ids: u32, aspect: f64, floor: f64, art: Option<Art>, pub scale: f64, pub contrast: Contrast, sk: Sketch }

/// The code on the walls is her own: the source she is built from.
fn source() -> Vec<String> {
    let mut s = String::new(); for f in [include_str!("director.rs"), include_str!("dome.rs"), include_str!("mind.rs")] { for l in f.lines() { let l = l.split("//").next().unwrap(); s.extend(l.chars().filter(|c| (' '..='~').contains(c))); s.push(' '); } }
    let s = s.split_whitespace().collect::<Vec<_>>().join(" "); let mut bits = vec![]; let mut from = 0; for (i, _) in s.match_indices(' ') { if i > 0 && matches!(s.as_bytes()[i - 1], b';' | b'{' | b'}') { let b = &s[from..i]; if b.len() > 8 && b.len() < 90 { bits.push(b); } from = i + 1; } }
    let mut i = 0; (0..LINES as usize).map(|r| { let mut l = String::new(); while l.len() < 70 { l += bits[(i * 37 + r * 11) % bits.len()]; l += "   "; i += 1; } l.truncate(84); l }).collect()
}
fn code_sheet() -> Ink {
    let mut k = Ink::new(1024, 1024); k.font("Consolas", 20, 500); let cw = 1024. / 84.;
    for (r, l) in source().iter().enumerate() { let y = ((r as f64 + 0.5) * 32.) as i32 - k.line / 2; let b = l.as_bytes(); let mut i = 0; while i < b.len() { let mut e = i + 1; let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_'; if word(b[i]) { while e < b.len() && word(b[e]) { e += 1; } } let w = &l[i..e]; k.grey(if ["const", "let", "if", "return", "for", "else", "fn", "while", "match", "pub", "impl", "struct", "enum"].contains(&w) { 255 } else if w.as_bytes()[0].is_ascii_digit() || w == "\"" { 216 } else { 150 }); for (j, c) in w.char_indices() { k.put(((i + j) as f64 * cw) as i32, y, &c.to_string()); } i = e; } }
    k
}
fn glyph_sheet() -> Ink { let mut k = Ink::new(512, 256); k.font("Consolas", 46, 600); k.grey(255); for (i, c) in "01{}()<>=+*/;:.#&|!?$%[]xif_~^-".chars().enumerate() { let s = c.to_string(); k.put((i as i32 % 8) * 64 + 32 - k.width(&s) / 2, (i as i32 / 8) * 64 + 32 - k.line / 2, &s); } k }

impl Dome {
    pub fn new(floor: f64) -> Dome { Dome { t: 0., on: false, amt: 0., walls: 0., yaw: 0., yaw_to: 0., yaw_v: 0., slide: 0., slide_to: 0., run: 0., nodes: vec![], act: None, want: None, last: None, other: None, newest: None, rest: 0., effort: 0., seed: 5, ids: 0, aspect: 0.75, floor, art: None, scale: 1., contrast: Contrast::default(), sk: Sketch::default() } }
    fn rnd(&mut self) -> f64 { self.seed = self.seed * 16807 % 2147483647; self.seed as f64 / 2147483647. }
    fn find(&self, id: Option<u32>) -> Option<&Node> { id.and_then(|i| self.nodes.iter().find(|n| n.id == i)) }
    fn at(&mut self, id: u32) -> Option<&mut Node> { self.nodes.iter_mut().find(|n| n.id == id) }

    /* ---- what the work is ---- */
    pub fn clear(&mut self) { self.nodes.clear(); self.act = None; self.want = None; self.last = None; self.other = None; self.newest = None; self.yaw = 0.; self.yaw_to = 0.; self.yaw_v = 0.; }
    fn node(&mut self, name: &str) -> u32 {
        if let Some(n) = self.nodes.iter().find(|n| n.name == name) { return n.id; }
        let slot = (0..SLOTS.len()).find(|s| self.nodes.iter().all(|n| n.slot != *s)).unwrap_or_else(|| { let busy = self.act.and_then(|a| a.node); let old = (0..self.nodes.len()).filter(|&i| { let n = &self.nodes[i]; n.open == 0 && Some(n.id) != busy && Some(n.id) != self.last }).min_by(|&a, &b| self.nodes[a].seen.total_cmp(&self.nodes[b].seen)).unwrap_or(0); self.nodes.remove(old).slot });
        self.ids += 1; self.nodes.push(Node { id: self.ids, name: name.into(), slot, open: 0, lit: 0., glow: 0., snap: 0., shut: false, birth: self.t, seen: self.t, pulse: 9., w: 0., written: false, kind: Job::Read }); self.ids
    }
    pub fn tool(&mut self, kind: Kind, text: &str) {
        let text = text.lines().next().unwrap_or("").trim(); let word = text.split_whitespace().next().unwrap_or(""); let rest = text[word.len()..].trim(); let name = if !rest.is_empty() { rest } else if !text.is_empty() { text } else { "tool" };
        let id = if kind == Kind::Tool || !text.is_empty() { self.node(name) } else { match self.find(self.newest) { Some(n) => n.id, None => self.node("tool") } }; let t = self.t; self.newest = Some(id); let on = self.on; let n = self.at(id).unwrap(); n.seen = t;
        match kind {
            Kind::Tool => { n.open += 1; n.shut = false; n.kind = job(word); n.glow = 1.; self.want = Some((id, job(word))); }
            Kind::Ok => { n.open = (n.open - 1).max(0); n.lit = 1.; n.glow = 1.; } Kind::Fail => { n.open = (n.open - 1).max(0); n.snap = 1.; n.lit = 0.25; }
            Kind::Blocked => { n.open = (n.open - 1).max(0); n.shut = true; n.lit = 0.; self.want = None; if on { self.start(Job::Lock, Some(id)); } } _ => {}
        }
    }
    pub fn react(&mut self, name: &str) { if self.on { let n = self.act.and_then(|a| a.node).or(self.last); self.start(if name == "grimace" { Job::Brow } else { Job::Flinch }, n); } }

    /* ---- what she does about it ---- */
    pub fn set(&mut self, on: bool) { if on == self.on { return; } self.on = on; self.act = None; self.rest = 0.5; if on { if let Some(n) = self.nodes.iter().rev().find(|n| n.open > 0).or_else(|| self.find(self.newest)) { self.want = Some((n.id, n.kind)); } } }
    fn az(&self, n: &Node) -> f64 { let a = SLOTS[n.slot].0.to_radians() + self.yaw; a - TAU * (a / TAU).round() }
    fn start(&mut self, kind: Job, node: Option<u32>) {
        if let Some(a) = self.act { if a.node.is_some() && a.node != node { self.other = a.node; } } let found = self.find(node).cloned(); let mut a = found.as_ref().map_or(0.9, |n| self.az(n) + self.yaw_to - self.yaw); a -= TAU * (a / TAU).round(); let side = if a < 0. { -1. } else { 1. }; let good = clamp(a.abs(), 42f64.to_radians(), 74f64.to_radians());
        if found.is_some() && kind.work() { self.yaw_to += side * good - a; if node != self.last { let s = if self.rnd() < 0.5 { -1. } else { 1. }; self.slide_to += s * (2. + (self.rnd() * 3.).floor()); } }      // the dome turns until the point is within her reach, and the walls scroll to another part
        self.act = Some(Act { kind, node: found.as_ref().map(|n| n.id), side: if found.is_some() { side } else { self.act.map_or(1., |a| a.side) }, t: 0., hit: false }); if found.is_some() { self.last = node; }
    }
    pub fn showing(&self) -> bool { self.on || self.walls > 0. }
    pub fn tick(&mut self, dt: f64, effort: f64, calm: bool) -> Option<Work> {
        self.contrast.tick(dt, self.showing()); self.t += dt; self.effort += (effort - self.effort) * (dt * 2.).min(1.); let on = if self.on { 1. } else { 0. }; self.amt += (on - self.amt) * (1. - (-dt * 2.6).exp()); self.walls += (on - self.walls) * (1. - (-dt * 2.2).exp()); if self.walls < 0.004 && !self.on { self.walls = 0.; self.amt = 0.; }
        const W: f64 = 3.1; self.yaw_v += (W * W * (self.yaw_to - self.yaw) - 2. * W * self.yaw_v) * dt; self.yaw += self.yaw_v * dt; self.slide += (self.slide_to - self.slide) * (1. - (-dt * 4.).exp()); self.run += dt * if calm { 0.15 } else { 0.55 + 1.1 * self.effort };
        for n in &mut self.nodes { n.glow = (n.glow - dt * 1.4).max(0.); n.snap = (n.snap - dt * 1.3).max(0.); n.pulse += dt; } if !self.on { return None; }
        if let Some(a) = &mut self.act { a.t += dt * if a.kind.work() { 1. + 0.35 * self.effort } else { 1. }; if a.t > a.kind.time() { self.act = None; self.rest = 0.25; } }
        if self.act.is_none() { self.rest -= dt; if self.want.is_some() && self.rest < 0. { let (n, k) = self.want.take().unwrap(); self.start(k, Some(n)); } else if self.want.is_none() && self.rest < -1.1 && self.find(self.last).is_some_and(|n| n.open > 0) { self.start(Job::Read, self.last); } }
        Some(self.body(calm))
    }
    fn body(&self, calm: bool) -> Work {      // arms, trunk and eyes for this moment
        let a = self.act; let n = self.find(a.and_then(|a| a.node)).or_else(|| self.find(self.last)); let sd = a.map_or_else(|| n.map_or(1., |n| if self.az(n) < 0. { -1. } else { 1. }), |a| a.side); let u = a.map_or(0., |a| a.t); let z = n.map_or(0.9 * sd, |n| self.az(n)); let p = n.map_or(v3(60. * sd, -20., 40.), |n| self.spot(n)); let el = (p.y + 24.).atan2(p.x.hypot(p.z));
        let to = |y: Arm, t: f64| { let mut r = REACH; for i in 0..8 { r[i] = lerp(r[i], y[i], t); } r }; let reach = if el < 0. { to(LOW, clamp(-el / 0.49, 0., 1.)) } else { to(HIGH, clamp(el / 0.56, 0., 1.)) };
        let (mut pa, mut pb, mut ca, mut cb, mut turn, mut speed, mut gaze, mut bow, mut hip) = (HOLD, HOLD, SOFT, SOFT, 0.45, 6., [clamp(z * 0.9, -1., 1.), clamp(el * 0.8, -0.35, 0.4)], 0., 0.5);
        match a.map(|a| a.kind) {
            Some(Job::Read) => if u < 1. { pa = reach; ca = OPEN; turn = 1.; hip = 1.; } else { pa = DRAW; ca = if u < 1.25 { GRIP } else { SOFT }; turn = 0.5; speed = 4.6; gaze = [sd * (0.34 + 0.10 * (u * 7.).sin()), -0.20 - 0.05 * ((u - 1.) * 3.).floor()]; },
            Some(Job::Edit) => if u < 0.95 { pa = GRAB; pb = GRAB; ca = if u < 0.65 { OPEN } else { GRIP }; cb = ca; turn = 0.55; speed = 7.; if u > 0.5 { gaze = [-sd * 0.5, -0.05]; } } else if u < 1.95 { pa = PRESS; pb = PRESS; ca = FLAT; cb = FLAT; turn = 0.15; gaze = [sd * 0.04, -0.34]; bow = 0.05; } else { pa = reach; ca = OPEN; turn = 1.; speed = 9.; hip = 1.; bow = 0.03; },
            Some(Job::Run) => if u < 0.55 { pa = COCK; ca = FLAT; turn = 0.55; hip = -0.4; speed = 7.; } else { pa = reach; ca = OPEN; turn = 1.; hip = 1.2; speed = 10.; bow = 0.04; },
            Some(Job::Lock) => if u < 0.95 { pa = reach; if u > 0.5 { pa[3] -= 0.10 * (u * 30.).sin().abs(); } ca = FLAT; turn = 1.; hip = 1.1; speed = 9.; bow = 0.05; } else { pa = GUARD; ca = OPEN; turn = 0.5; hip = -0.6; speed = 9.; },
            Some(Job::Flinch) => { pa = GUARD; pb = GUARD; turn = 0.25; hip = -0.8; speed = 12.; bow = -0.05; } Some(Job::Brow) => { pa = BROW; turn = 0.1; bow = 0.05; gaze = [0., -0.30]; } None => {}
        }
        let all = clamp(z.abs() - 24f64.to_radians(), 0., 0.92) * sd * turn; let (arms, curl) = if sd > 0. { ([pb, pa], [cb, ca]) } else { ([pa, pb], [ca, cb]) }; Work { wide: true, arms, curl, speed, turn: all * 0.52, pelvis: all * 0.34, hip: hip * sd, gaze, bow: if calm { 0. } else { bow } }
    }

    /* ---- how it looks ---- */
    fn r(&self) -> f64 { clamp(11f64.to_radians().tan() * 570. * self.aspect * 0.88, 74., 128.) }
    fn spot(&self, n: &Node) -> V3 { let h = SLOTS[n.slot].1; let a = self.az(n); let g = 1. - smooth((self.t - n.birth) / 0.5); let r = self.r() * (1. - h * h).powf(0.32).max(0.72) * (1. + 0.5 * g); v3(a.sin() * r, self.floor + HIGHT * h, a.cos() * r) }      // from her middle, cm
    fn build(g: &Gl) -> Result<Art, String> {
        let part = |s: &str| s.replace("//#include MASK", include_str!("../shaders/MASK.glsl")); let quads = Prog::new(g, "dome", include_str!("../shaders/DOME_VERT.glsl"), &part(include_str!("../shaders/DOME_FRAG.glsl")))?; let dots = Prog::new(g, "dome dots", include_str!("../shaders/DOTS_V.glsl"), &part(include_str!("../shaders/DOTS_F.glsl")))?;
        let (mut vao, mut vbo, mut ibo) = (0, 0, 0); g.GenVertexArrays(1, &mut vao); g.BindVertexArray(vao); g.GenBuffers(1, &mut vbo); g.BindBuffer(ARRAY, vbo); for (n, k, at) in [("position\0", 3, 0usize), ("uv\0", 2, 12), ("col\0", 4, 20), ("kind\0", 2, 36)] { let i = g.GetAttribLocation(quads.id, n.as_ptr()); if i >= 0 { g.EnableVertexAttribArray(i as u32); g.VertexAttribPointer(i as u32, k, FLOAT, 0, 44, at as _); } }
        let ix: Vec<u32> = (0..MAX as u32).flat_map(|i| [0, 1, 2, 2, 1, 3].map(|k| k + i * 4)).collect(); g.GenBuffers(1, &mut ibo); g.BindBuffer(ELEMENTS, ibo); g.BufferData(ELEMENTS, (ix.len() * 4) as isize, ix.as_ptr().cast(), STATIC); g.BindVertexArray(0);
        let mut r = Rng::new(); let mut pts = vec![]; for i in 1..13 { let y = 0.02 + 0.96 * (i as f64 / 12. * 1.45).sin(); let n = (58. * (1. - y * y).powf(0.32)).round().max(5.) as i32; for j in 0..n { pts.extend([((j as f64 + (i % 2) as f64 / 2.) / n as f64 * TAU) as f32, y as f32, r.f() as f32]); } } let m = mesh(g, &dots, &[("at", 3, &pts)], &[]);
        Ok(Art { quads, dots, behind: 0, vao, vbo, points: m.vao, count: pts.len() as i32 / 3, label: Ink::new(512, 1024), label_tex: 0 })
    }
    pub fn draw(&mut self, av: &mut Avatar, m: &Mind) {
        self.aspect = av.cam.aspect; if self.walls <= 0. && self.amt <= 0. { return; } let fade = 1. - m.dis; if fade <= 0. { return; }
        if self.art.is_none() {
            match Self::build(&av.g) { Ok(a) => self.art = Some(a), Err(e) => { eprintln!("{e}"); self.walls = 0.; self.amt = 0.; self.on = false; return; } } let g = &av.g;
            for (name, mut k) in [("tCode", code_sheet()), ("tGlyph", glyph_sheet())] { let px = k.red(); let t = texture(g, k.w, k.h, R8, RED, UBYTE, px.as_ptr().cast(), MIPS, LINEAR, REPEAT); g.TexParameteri(TEX2, 0x84FE, 4); av.u.tex(name, TEX2, t); }
            let a = self.art.as_mut().unwrap(); a.label_tex = texture(g, 512, 1024, R8, RED, UBYTE, null_mut(), LINEAR, LINEAR, CLAMP); a.label.font("Segoe UI", 34, 600); a.label.grey(255); av.u.tex("tLabel", TEX2, a.label_tex); a.behind = texture(g, COLS as i32, ROWS as i32, R8, RED, UBYTE, null_mut(), LINEAR, LINEAR, CLAMP); av.u.tex("tBehind", TEX2, a.behind);
        }
        { let a = self.art.as_mut().unwrap(); let mut new = false; for n in self.nodes.iter_mut().filter(|n| !n.written) { let y = n.slot as i32 * 56; a.label.blank(0, y, 512, 56); let s = if n.name.chars().count() > 24 { n.name.chars().take(23).chain(['…']).collect() } else { n.name.clone() }; a.label.put(6, y + 28 - a.label.line / 2, &s); n.w = (a.label.width(&s) + 12).min(506) as f64; n.written = true; new = true; }
          if new { let px = a.label.red(); av.g.BindTexture(TEX2, a.label_tex); av.g.PixelStorei(0x0CF5, 1); av.g.TexSubImage2D(TEX2, 0, 0, 0, 512, 1024, RED, UBYTE, px.as_ptr().cast()); } }
        { let px = self.contrast.picture(); av.g.BindTexture(TEX2, self.art.as_ref().unwrap().behind); av.g.PixelStorei(0x0CF5, 1); av.g.TexSubImage2D(TEX2, 0, 0, 0, COLS as i32, ROWS as i32, RED, UBYTE, px.as_ptr().cast()); }
        let (w, d, t) = (self.walls * fade, self.amt * fade, self.t); let o = v3(m.at().x, 0., m.at().z); let mut s = std::mem::take(&mut self.sk); s.v.clear(); s.o = o; let root = av.root_matrix(); let hands = [(5usize, -1.), (8, 1.)].map(|(b, x)| root.point(av.bones[b].point(v3(21. * x, -84., -5.))) - o); let hand = |s: f64| hands[if s > 0. { 1 } else { 0 }];

        // walls of code, running from far behind her to past the lens
        let act = self.act; let side = act.map_or(0., |a| a.side); let u = act.map_or(0., |a| a.t); const N: f64 = 17.; let r = self.r();
        for sd in [-1., 1.] { for i in 0..17 { let f = i as f64; let q = (f + self.slide * sd).rem_euclid(N); let y = self.floor + 2. + q * 13.5; let edge = q.min(N - q).min(1.); let x = sd * (r * 1.12 + 34. * ((i * 7) % 5) as f64 / 4.); let h = 8.2; let v = 1. - (((i * 5 + if sd > 0. { 3 } else { 0 }) % 32) as f64 + 1.) / LINES; let way = if i % 3 > 0 { 1. } else { -1. }; let sp = self.run * (0.55 + 0.5 * ((i * 13) % 7) as f64 / 7.) * way; let k = w * edge * if side == sd { 0.95 } else { 0.55 };
            let uu = |z: f64| sd * -z / (h * LINES) + sp + f * 0.37; for (z0, z1, a0, a1) in [(-900., -170., 0., k), (-170., 60., k, k * 0.25)] { s.quad([v3(x, y, z0), v3(x, y + h, z0), v3(x, y, z1), v3(x, y + h, z1)], [uu(z0), v, uu(z1), v + 1. / LINES], if i % 4 > 0 { COOL } else { PALE }, a0, a1, CODE); } } }
        let mut hit = None; let mut dots = [0f32; 72];
        if d > 0.003 {
            let busy = act.filter(|a| !matches!(a.kind, Job::Flinch | Job::Brow)).and_then(|a| self.find(a.node)); let second = self.find(self.other); let reachable = |n: &Node| self.az(n).abs() < 1.75; let hh = 11f64.to_radians().tan(); let css = av.h as f64 / self.scale; let px = 2. * hh * m.view() / css;      // one screen pixel, in cm at her distance
            for n in &self.nodes {
                let p = self.spot(n); let front = if p.z > 0. { 1. } else { 0.55 }; let on = busy.is_some_and(|b| b.id == n.id); let warm = n.snap > 0. || n.shut; let col = if warm { WARM } else if on { PALE } else { COOL }; let z = (7.5 * px).max(4.6) * if on { 1.5 } else { 1. } * (1. + 0.35 * n.glow); let k = d * front * if warm { 1. } else { 0.35 + 0.45 * n.lit + if n.open > 0 || on { 0.35 + 0.2 * (t * 7. + n.slot as f64).sin() } else { 0. } };
                s.card(p, z * 2.6, col, k * (0.18 + 0.4 * n.glow + if on { 0.2 } else { 0. }), GLOW); s.card(p, z, col, k, if n.shut { SHUT } else if n.lit > 0.5 { FULL } else { BOX }); if n.pulse < 0.9 { s.card(p, z * (1. + n.pulse * 5.), PALE, d * (1. - n.pulse / 0.9) * 0.9, PULSE); }
                if n.open > 0 && !on && reachable(n) { s.line(p, hand(if p.x < 0. { -1. } else { 1. }), 1.2, COOL, 0.28 * d, 0.08 * d); }
                let fresh = if on { 1. } else if av.w as f64 / self.scale > 700. { 0.55 } else if t - n.seen < 2.2 { 0.6 } else { 0. };
                if fresh > 0. && n.w > 0. { let h = (if on { 15. } else { 13. }) * px * 1.25; let w = h * n.w / 56.; let half = hh * (m.view() - p.z) * av.cam.aspect - 5. * px; let cx = av.cam.pos.x - o.x; let x = clamp(p.x - w / 2., cx - half, (cx + half - w).max(cx - half)); let y = p.y - z - h * 0.75; let v = 1. - (n.slot as f64 * 56. + 56.) / 1024.; s.quad([v3(x, y - h / 2., p.z), v3(x, y + h / 2., p.z), v3(x + w, y - h / 2., p.z), v3(x + w, y + h / 2., p.z)], [0., v, n.w / 512., v + 56. / 1024.], if warm { WARM } else { PALE }, d * fresh * front, d * fresh * front, LABEL); }
            }
            // the hands: what they hold and where it goes
            for q in [-1., 1.] { s.card(hand(q), 11., COOL, d * if act.is_some() && q == side { 0.55 } else { 0.32 }, GLOW); }
            if let (Some(n), Some(a)) = (busy, act) {
                let (ha, hb) = (hand(a.side), hand(-a.side)); let c = (ha + hb) * 0.5; let p = self.spot(n); let at = |v: V3, y: f64, z: f64| v + v3(0., y, z); let sl = n.slot;
                match a.kind {
                    Job::Read => { let (on, c) = (smooth(u / 0.5), smooth((u - 0.7) / 0.5) * smooth((2.7 - u) / 0.4)); self.tether(&mut s, n, ha, d * on, c, -1.); let f = smooth((u - 1.25) / 0.3) * smooth((2.7 - u) / 0.3); if f > 0. { let w = (r * 0.5).min(44.); let rows = (((u - 1.25) * 7.) as usize + 1).min(6); let q = ha + v3(a.side * w * 0.42, 25., 6.); s.flat(q, w * 0.9, 30., COOL, 0.20 * d, GLOW); for i in 0..rows { let last = i == rows - 1; s.words(q + v3(-w / 2., 15. - i as f64 * 6., 0.), w * (0.5 + 0.5 * ((i * 5 + sl) % 7) as f64 / 6.), 6., sl + i * 3, i as f64 * 0.13, if last { PALE } else { COOL }, d * f * if last { 1. } else { 0.75 }); } } }
                    Job::Edit => {
                        let o2 = second.filter(|q| q.id != n.id && reachable(q)); let (pull, out) = (smooth((u - 0.35) / 0.5), smooth((1.35 - u) / 0.3));
                        if u < 1.35 { let k = d * smooth(u / 0.4) * out; self.tether(&mut s, n, ha, k, pull, -1.); if let Some(q) = o2 { self.tether(&mut s, q, hb, k * 0.8, pull * 0.8, -1.); } else if pull > 0. { let e = v3(-a.side * r * 1.25, hb.y + 22., -40.); let (a0, b0) = if a.side > 0. { (e, hb) } else { (hb, e) }; s.strip(&curve(a0, b0, v3(0., 8., 0.)), 12, 0., 6.4, CODE, COOL, |_| d * pull * out * 0.8, Some((-self.run * a.side, 1. - 9. / LINES))); } }
                        if u > 0.6 && u < 1.5 { let f = smooth((u - 0.6) / 0.2) * smooth((1.5 - u) / 0.12); s.scrap(at(ha, 6., 0.), 17., 2, sl + 2, d * f, PALE); s.scrap(at(hb, 6., 0.), 17., 2, sl + 9, d * f, COOL); }
                        if u > 1.4 { let go = smooth((u - 2.) / 0.55); let end = u > 2.55; let q = if go > 0. { let h = c + (ha - c) * (go * 3.).min(1.); h + (p - h) * go } else { c }; let f = if end { 0. } else { smooth((u - 1.4) / 0.12) }; let z = lerp(1., 0.35, go); if f > 0. { let q = at(q, 4., 3.); s.card(q, 17. * z, PALE, d * f, PULSE); s.card(q, 26. * z, COOL, d * f * (0.35 + 0.8 * smooth((1.75 - u) / 0.3)), GLOW); if go < 0.6 { s.scrap(q, 25. * z, 4, sl + 2, d * f * (1. - go), PALE); } } if u > 1.95 { self.tether(&mut s, n, ha, d * smooth((u - 1.95) / 0.2) * 0.9, 0., 1.); } if end && !a.hit { hit = Some(n.id); } }
                    }
                    Job::Run => { self.tether(&mut s, n, ha, d * smooth(u / 0.4), 0., 1.); let k = (u - 0.62) / 0.5; if k > 0. && k < 1. { let q = curve(ha, p, v3(0., 9., 8.))(k); s.card(q, 13., PALE, d, GLOW); s.card(q, 6. + 4. * k, PALE, d, PULSE); } else if k >= 1. && !a.hit { hit = Some(n.id); } if k < 0. { s.card(ha, 9. + 9. * u, COOL, d * 0.8, GLOW); } }
                    _ => { let q = ha + (p - ha) * 0.22; let f = clamp((u - 0.45) * 3., 0., 1.) * smooth((1.6 - u) / 0.3); self.tether(&mut s, n, ha, d * smooth(u / 0.3) * 0.7, 0., 1.); for g in [1., 0.72, 0.44] { s.card(q, 21. * g, WARM, d * f * (0.5 + 0.5 * (u * 22.).sin().abs()), PULSE); } s.card(q, 30., WARM, d * f * 0.4, GLOW); }
                }
            } else if let Some(n) = self.find(self.last).filter(|n| reachable(n)) { self.tether(&mut s, n, hand(if self.az(n) < 0. { -1. } else { 1. }), d * 0.45, 0., -1.); }
            for (i, n) in self.nodes.iter().take(18).enumerate() { let p = self.spot(n); dots[i * 4..i * 4 + 4].copy_from_slice(&[p.x as f32, p.y as f32, p.z as f32, (0.35 * n.lit + 0.5 * n.glow + if busy.is_some_and(|b| b.id == n.id) { 0.4 } else { 0. }) as f32]); }
        }
        if let Some(id) = hit { if let Some(a) = &mut self.act { a.hit = true; } if let Some(n) = self.at(id) { n.glow = 1.; n.pulse = 0.; } }
        let u = &mut av.u; u.set("uN", &dots); u.f("uAmt", d); u.set("uC", &o.f()); u.set("uD", &[r as f32, self.floor as f32, HIGHT as f32, self.yaw as f32]); u.f("uPx", av.h as f64 / (2. * (av.cam.fov * PI / 360.).tan()));
        let (g, a) = (&av.g, self.art.as_ref().unwrap()); av.out.on(g); g.Enable(BLEND); g.BlendFunc(1, 0x0303); let was = std::mem::replace(&mut av.time, t); av.u.f("uTime", t); a.quads.go(g, &av.u); g.BindVertexArray(a.vao); g.BindBuffer(ARRAY, a.vbo); g.BufferData(ARRAY, (s.v.len() * 4) as isize, s.v.as_ptr().cast(), STREAM); g.DrawElements(TRIS, (s.v.len() / 44 * 6) as i32, 0x1405, null_mut());
        if d > 0.003 { g.Enable(0x8642); a.dots.go(g, &av.u); g.BindVertexArray(a.points); g.DrawArrays(POINTS, 0, a.count); } g.Disable(BLEND); av.time = was; self.sk = s;
    }
    fn tether(&self, s: &mut Sketch, n: &Node, hand: V3, k: f64, code: f64, flow: f64) {      // the point to her hand, reading left to right whichever side it is on
        let p = self.spot(n); let t = self.t; let sl = n.slot as f64; let right = hand.x <= p.x; let (a, b, inward) = if right { (hand, p, 1.) } else { (p, hand, -1.) }; let f = curve(a, b, v3(3. * (t * 0.9 + sl).sin(), 9. + 4. * (t * 0.7 + sl * 2.).sin(), 8.)); let snap = n.snap; let g = if snap > 0. { 0.5 * smooth((1. - snap) * 1.8) } else { 0. };
        s.strip(&f, 14, if snap > 0. { 5. * (t * 50.).sin() * snap } else { 0. }, 2.6, LINE, if snap > 0. || n.shut { WARM } else { COOL }, |q| if snap > 0. && (q - 0.5).abs() < g { 0. } else { k * (0.55 + 0.45 * (q * 30. + inward * flow * t * 9.).sin()) * if snap > 0. { snap } else { 1. } }, None); if code <= 0. || snap > 0. || n.shut { return; }
        for i in 0..4 { let row = (n.slot * 5 + i * 3) % 32; let fi = i as f64; s.strip(&f, 12, (fi - 1.5) * 9., 6.2, CODE, if i % 2 > 0 { COOL } else { PALE }, |q| k * code * 0.85 * (PI * clamp(q, 0.03, 0.97)).sin(), Some((inward * flow * self.run * (0.5 + fi * 0.07) + fi * 0.3, 1. - (row as f64 + 1.) / LINES))); }
    }
}
fn curve(a: V3, b: V3, sway: V3) -> impl Fn(f64) -> V3 { let c = (a + b) * 0.5 + sway; move |s| { let q = 1. - s; a * (q * q) + c * (2. * q * s) + b * (s * s) } }

impl Sketch {
    /// p: one end (lower, upper), then the other. uv: u0 v0 u1 v1. al, ar: brightness at each end
    fn quad(&mut self, p: [V3; 4], uv: [f64; 4], c: Col, al: f64, ar: f64, kind: f64) { if self.v.len() >= MAX * 44 { return; } for (j, q) in p.iter().enumerate() { let w = *q + self.o; let first = j < 2; self.v.extend([w.x, w.y, w.z, if first { uv[0] } else { uv[2] }, if j % 2 > 0 { uv[3] } else { uv[1] }, c[0], c[1], c[2], if first { al } else { ar }, kind, clamp((-2. - q.z) / 8., 0., 1.)].map(|x| x as f32)); } }
    fn flat(&mut self, p: V3, w: f64, h: f64, c: Col, a: f64, kind: f64) { let q = |x: f64, y: f64| p + v3(x, y, 0.); self.quad([q(-w, -h), q(-w, h), q(w, -h), q(w, h)], [0., 0., 1., 1.], c, a, a, kind); }
    fn card(&mut self, p: V3, w: f64, c: Col, a: f64, kind: f64) { self.flat(p, w, w, c, a, kind); }
    fn line(&mut self, p: V3, q: V3, w: f64, c: Col, a: f64, b: f64) { let d = q - p; let l = d.x.hypot(d.y).max(1e-9); let n = v3(-d.y / l * w / 2., d.x / l * w / 2., 0.); self.quad([p - n, p + n, q - n, q + n], [0., 0., 1., 1.], c, a, b, LINE); }
    #[allow(clippy::too_many_arguments)] fn words(&mut self, p: V3, w: f64, h: f64, row: usize, from: f64, c: Col, a: f64) { let v = 1. - ((row % 32) as f64 + 1.) / LINES; let q = |x: f64, y: f64| p + v3(x, y, 0.); self.quad([q(0., -h / 2.), q(0., h / 2.), q(w, -h / 2.), q(w, h / 2.)], [from, v, from + w / (h * LINES), v + 1. / LINES], c, a, a, CODE); }
    fn scrap(&mut self, c: V3, w: f64, rows: usize, seed: usize, k: f64, col: Col) { for i in 0..rows { self.words(c + v3(-w / 2., (rows as f64 / 2. - i as f64 - 0.5) * 5.6, 2.), w * (0.55 + 0.45 * ((seed + i * 5) % 7) as f64 / 6.), 5.6, seed + i * 3, ((seed * 7 + i * 11) % 20) as f64 / 24., col, k); } }
    /// a ribbon along a curve, always facing the lens. tex: where in the code sheet it starts, and the row
    #[allow(clippy::too_many_arguments)] fn strip(&mut self, f: &impl Fn(f64) -> V3, n: usize, off: f64, h: f64, kind: f64, c: Col, bright: impl Fn(f64) -> f64, tex: Option<(f64, f64)>) {
        let len = (f(1.) - f(0.)).len() * 1.08; let mut last: Option<(V3, V3, f64, f64)> = None;
        for i in 0..=n { let s = i as f64 / n as f64; let p = f(s); let d = f((s + 0.01).min(1.)) - f((s - 0.01).max(0.)); let l = d.x.hypot(d.y).max(1e-9); let m = v3(-d.y / l, d.x / l, 0.); let p = p + m * if off != 0. { off * (PI * clamp(s, 0.06, 0.94)).sin() } else { 0. }; let b = (p - m * (h / 2.), p + m * (h / 2.), bright(s), tex.map_or(s, |t| t.0 + s * len / (h * LINES))); if let Some(a) = last { let (v0, v1) = tex.map_or((0., 1.), |t| (t.1, t.1 + 1. / LINES)); self.quad([a.0, a.1, b.0, b.1], [a.3, v0, b.3, v1], c, a.2, b.2, kind); } last = Some(b); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn never_runs_out_of_places() { let mut d = Dome::new(-168.); d.set(true); for i in 0..60 { d.tool(Kind::Tool, &format!("Edit file{i}.rs")); for _ in 0..12 { d.tick(0.04, 0.5, false); } d.tool(if i % 9 == 0 { Kind::Fail } else { Kind::Ok }, &format!("Edit file{i}.rs")); } assert_eq!(d.nodes.len(), 18); let mut s: Vec<_> = d.nodes.iter().map(|n| n.slot).collect(); s.sort(); s.dedup(); assert_eq!(s.len(), 18); }
    #[test]
    fn walls_are_her_own_code() { let s = source(); assert_eq!(s.len(), 32); assert!(s.iter().all(|l| l.len() >= 60 && l.is_ascii())); }
}

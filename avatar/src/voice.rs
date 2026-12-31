//! Her voice: Kitten TTS 2 Nano with her own tuned voice pack, then the effects that make it hers. A port of worker.js and voice.js.
//! One thread turns words into sound, a second plays it. Both sleep, the sound device is closed and the model is put away when she is quiet.
use crate::{net::{Net, T}, sounds::Sounds, words::{cut, spoken}};
use std::{collections::HashMap, sync::{atomic::{AtomicBool, AtomicU64, Ordering::SeqCst}, mpsc::{channel, Receiver, RecvTimeoutError, Sender}, Arc, Mutex}, time::{Duration, Instant}};

pub const OUT: usize = 48000; const RATE: f64 = 24000.; const DEPTH: f64 = 1.5; const ECHO: f64 = 0.5;      // DEPTH: semitones deeper. ECHO: how much of the character is mixed in
const REST: Duration = Duration::from_secs(90);      // quiet for this long, and the model leaves memory

#[derive(Clone, Copy, Debug, Default, PartialEq)] pub struct Lips { pub jaw: f64, pub round: f64, pub shut: bool, pub beat: bool }
struct Mark { t: f64, lips: Lips }
pub struct Piece { pub audio: Vec<f32>, marks: Vec<Mark>, pub tone: &'static str, gap: f64, alert: bool }

/// how far the jaw drops and how round the lips are for each sound; true where the lips must touch
fn shape(c: char) -> Option<(f64, f64, bool)> { Some(match c {
    'ɑ' => (0.17, 0., false), 'æ' | 'a' => (0.16, 0., false), 'ɐ' => (0.09, 0., false), 'ʌ' | 'ɛ' => (0.11, 0., false), 'ɔ' => (0.14, 0.45, false), 'ɒ' => (0.15, 0.3, false), 'O' => (0.11, 0.75, false), 'W' => (0.14, 0.5, false), 'Q' => (0.11, 0.6, false), 'I' => (0.15, 0., false), 'A' => (0.10, 0., false), 'Y' => (0.12, 0.5, false),
    'ə' | 'ɪ' | 'h' => (0.07, 0., false), 'ᵊ' | 'i' => (0.05, 0., false), 'ɜ' => (0.07, 0.35, false), 'ᵻ' | 'l' => (0.06, 0., false), 'ʊ' => (0.06, 0.6, false), 'u' => (0.045, 0.85, false), 'm' | 'b' | 'p' => (0., 0., true), 'f' | 'v' => (0.015, 0., false), 'w' => (0.03, 0.9, false), 'ɹ' => (0.04, 0.4, false), 'ʃ' | 'ʒ' => (0.03, 0.55, false), 'ʧ' | 'ʤ' => (0.03, 0.5, false),
    'θ' | 'ð' | 'j' => (0.04, 0., false), 's' | 'z' => (0.02, 0., false), 't' | 'd' | 'n' => (0.03, 0., false), 'T' => (0.035, 0., false), 'k' | 'ɡ' | 'ŋ' => (0.045, 0., false), _ => return None }) }
fn feel(t: &str) -> &'static str { use crate::re::re; for (p, m) in [(r"\b(sorry|unfortunately|afraid|couldn['’]t|can['’]t|cannot|failed|fails|broke|broken|wrong|error|lost|missing|sadly|problem)\b", "worried"), (r"!|\b(done|finished|works|worked|lovely|beautiful|great|perfect|glad|happy|congratulations)\b", "happy"), (r"…|\b(hmm|perhaps|maybe|let me think|thinking|wonder|might)\b", "soft")] { if re(p, "i").test(t) { return m; } } "plain" }
fn alert(t: &str) -> bool { crate::re::re(r"\b(warning|error|errors|failed|failure|critical|danger|dangerous|alert|crash|crashed|emergency|urgent|breach)\b", "i").test(t) }

/// everything needed to speak, about 60 MB once unpacked
pub struct Her { pub net: Net, pub sounds: Sounds, scale: f32, pack: Vec<i16>, vocab: HashMap<char, i64>, tones: HashMap<String, Vec<f32>>, sinc: Vec<f32> }
const TAPS: usize = 16; const STEPS: usize = 256;
impl Her {
    pub fn new() -> Result<Her, String> {
        let net = Net::new(include_bytes!("../voice/kitten_tts_2_nano_en_int4.onnx"))?; let sounds = Sounds::new(include_str!("../voice/gold.txt"), include_str!("../voice/silver.txt"), include_bytes!("../voice/guess.bin").to_vec())?; let j: serde_json::Value = serde_json::from_str(include_str!("../voice/her.json")).map_err(|e| e.to_string())?;
        let vocab = j["vocab"].as_object().ok_or("no sound list")?.iter().filter_map(|(k, v)| Some((k.chars().next()?, v.as_i64()?))).collect(); let tones = j["tones"].as_object().ok_or("no tones")?.iter().map(|(k, v)| (k.clone(), v.as_array().map_or(vec![], |a| a.iter().filter_map(|x| x.as_f64()).map(|x| x as f32).collect()))).collect(); let pack = include_bytes!("../voice/pack.bin").chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
        let w = 2 * TAPS; let mut sinc = vec![0f32; (STEPS + 1) * w]; for s in 0..=STEPS { let row = &mut sinc[s * w..(s + 1) * w]; let mut sum = 0.; for (k, r) in row.iter_mut().enumerate() { let x = k as f64 - TAPS as f64 + 1. - s as f64 / STEPS as f64; let a = std::f64::consts::PI * x; let win = if x.abs() < TAPS as f64 { 0.42 + 0.5 * (a / TAPS as f64).cos() + 0.08 * (2. * a / TAPS as f64).cos() } else { 0. }; let v = if x != 0. { (0.94 * a).sin() / a } else { 0.94 } * win; sum += v; *r = v as f32; } row.iter_mut().for_each(|r| *r /= sum as f32); }
        Ok(Her { net, sounds, scale: j["scale"].as_f64().ok_or("no scale")? as f32, pack, vocab, tones, sinc })
    }
    fn known(&self, ps: &str) -> Vec<char> { ps.chars().map(|c| if c == '(' || c == ')' { ',' } else { c }).filter(|c| self.vocab.contains_key(c)).collect() }
    /// what the model is given: the numbers of the sounds, and her voice as it is for a line this long in this tone
    pub fn feed(&self, ps: &str, tone: &str) -> (Vec<i64>, Vec<f32>) { let mut ids = vec![0]; ids.extend(self.known(ps).iter().map(|c| self.vocab[c])); ids.extend([10, 0]); let row = (ids.len() - 1).min(509) * 256; let bend = self.tones.get(tone); let style = (0..256).map(|k| self.pack[row + k] as f32 * self.scale + if k > 127 { bend.map_or(0., |b| b[k - 128]) } else { 0. }).collect(); (ids, style) }
    /// the model alone: sounds in, a 24 kHz wave and how long each sound lasts out
    pub fn wave(&mut self, ps: &str, tone: &str, speed: f32) -> Result<(Vec<char>, Vec<f32>, Vec<f64>), String> {
        let ch = self.known(ps); let (ids, style) = self.feed(ps, tone); let r =self.net.run(vec![("input_ids", T::i(vec![1, ids.len()], ids)), ("style", T::f(vec![1, 256], style)), ("speed", T::f(vec![1], vec![speed]))])?; let dur = match r[1].is() { Ok(v) => v.iter().map(|x| *x as f64).collect(), _ => r[1].fs()?.iter().map(|x| *x as f64).collect() }; Ok((ch, r[0].fs()?.to_vec(), dur))
    }
    /// 24 kHz to 48 kHz with a proper filter; rate below 1 also makes her deeper
    fn upsample(&self, x: &[f32], rate: f64) -> Vec<f32> { let step = rate / 2.; let w = 2 * TAPS; (0..(x.len() as f64 / step) as usize).map(|i| { let p = i as f64 * step; let j = p.floor(); let o = ((p - j) * STEPS as f64).round() as usize * w; let a = j as isize - TAPS as isize + 1; let (k, e) = ((-a).max(0) as usize, (x.len() as isize - a).clamp(0, w as isize) as usize); (k..e).map(|k| x[(a + k as isize) as usize] * self.sinc[o + k]).sum() }).collect() }
    /// says one line, a piece at a time; `go` returns false to stop early
    pub fn speak(&mut self, words: &str, tone: &str, pace: f64, mut go: impl FnMut(Option<Piece>) -> bool) -> Result<(), String> {
        let said = spoken(words); let list = cut(&said); let mut breaks = vec![]; { let mut k = 0; for p in said.split('\n') { breaks.push(k); k += cut(p).len(); } } let rate = 2f64.powf(-DEPTH / 12.); let mut first = true;
        for (i, text) in list.iter().enumerate() {
            let mood = match tone { "auto" => feel(text), "happy" => "happy", "worried" => "worried", "soft" => "soft", _ => "plain" }; let mut warn = alert(text); let mut ps: Vec<char> = self.sounds.of(text).chars().collect(); let mut parts = vec![]; while ps.len() > 340 { let k = ps[..=300].iter().rposition(|c| *c == ' ').filter(|k| *k > 0).unwrap_or(300); parts.push(ps[..k].iter().collect::<String>()); ps.drain(..=k); } if !ps.is_empty() { parts.push(ps.into_iter().collect()); }
            for ps in parts {
                if !go(None) { return Ok(()); } if !ps.chars().any(|c| shape(c).is_some() && self.vocab.contains_key(&c)) { continue; }
                let (ch, wave, dur) = self.wave(&ps, mood, (pace / rate * match mood { "happy" => 1.03, "worried" | "soft" => 0.95, _ => 1. }) as f32)?; let hop = (wave.len() as f64 / dur.iter().sum::<f64>()).round().max(1.); let lead = ((dur[0] - if first { 3. } else { 1. }).max(0.) * hop) as usize; let trail = ((dur[dur.len() - 1] - 1.).max(0.) * hop) as usize; first = false;
                let mut a = wave[lead.min(wave.len())..(lead + hop as usize).max(wave.len().saturating_sub(trail)).min(wave.len())].to_vec(); let n = a.len(); let f = (n >> 3).min(120) as f32; for (k, v) in a.iter_mut().enumerate() { *v *= (k as f32 / f).min((n - 1 - k) as f32 / f).min(1.); } let mut y = self.upsample(&a, rate); soften(&mut y); level(&mut y);
                let s = RATE * rate; let mut at = dur[0] * hop - lead as f64; let mut hit = false; let mut marks = vec![]; for (k, c) in ch.iter().enumerate() { if *c == 'ˈ' { hit = true; } if let Some((jaw, round, shut)) = shape(*c) { marks.push(Mark { t: at / s, lips: Lips { jaw, round, shut, beat: jaw > 0.06 && hit } }); if jaw > 0.06 { hit = false; } } else if !"ˈˌː".contains(*c) { marks.push(Mark { t: at / s, lips: Lips::default() }); } at += dur[k + 1] * hop; } marks.push(Mark { t: at / s, lips: Lips::default() });
                if !go(Some(Piece { audio: y, marks, tone: mood, gap: if text.ends_with(',') { 0.08 } else if i > 0 && breaks.contains(&i) { 0.42 } else { 0.24 }, alert: std::mem::take(&mut warn) })) { return Ok(()); }
            }
        } Ok(())
    }
}
/// takes the edge off S and T: only where the top end jumps out is it turned down
fn soften(y: &mut [f32]) { let ex = |x: f64| 1. - (-x).exp(); let (k, up, dn, avg) = (ex(6.2832 * 4800. / 48000.), ex(1. / 48.), ex(1. / 1900.), ex(1. / 4800.)); let (mut l1, mut l2, mut eh, mut ea, mut g) = (0f64, 0f64, 0f64, 0f64, 1f64); for y in y { let v = *y as f64; l1 += (v - l1) * k; l2 += (l1 - l2) * k; let h = v - l2; let p = h * h; eh += (p - eh) * if p > eh { up } else { dn }; ea += (l2 * l2 - ea) * avg; let want = ((ea * 0.018 + 2e-6) / (eh + 1e-9)).sqrt().clamp(0.16, 1.); g += (want - g) * 0.02; *y = (l2 + h * g) as f32; } }
/// every sentence arrives at the same loudness
fn level(y: &mut [f32]) { let (mut e, mut n) = (0f32, 0); for c in y.chunks(480) { let p = c.iter().map(|v| v * v).sum::<f32>() / 480.; if p > 1e-4 { e += p; n += 1; } } let g = if n > 0 { (0.12 / (e / n as f32).sqrt()).min(3.) } else { 1. }; y.iter_mut().for_each(|v| *v = (*v * g).clamp(-1., 1.)); }

// ---- her character: even out, comms EQ, a light double, chorus and a small metallic room ----
#[derive(Clone, Copy, Default)] struct Biquad { c: [f64; 5], z: [f64; 2] }
impl Biquad {
    fn new(kind: &str, f: f64, q: f64, gain: f64) -> Biquad { let w = std::f64::consts::TAU * f / OUT as f64; let (s, c) = w.sin_cos(); let a = 10f64.powf(gain / 40.); let (b0, b1, b2, a0, a1, a2) = match kind {
        "low" => { let al = s / (2. * 10f64.powf(q / 20.)); ((1. - c) / 2., 1. - c, (1. - c) / 2., 1. + al, -2. * c, 1. - al) } "high" => { let al = s / (2. * 10f64.powf(q / 20.)); ((1. + c) / 2., -1. - c, (1. + c) / 2., 1. + al, -2. * c, 1. - al) }
        "shelf" => { let r = 2. * a.sqrt() * s / 2. * 2f64.sqrt(); (a * ((a + 1.) + (a - 1.) * c + r), -2. * a * ((a - 1.) + (a + 1.) * c), a * ((a + 1.) + (a - 1.) * c - r), (a + 1.) - (a - 1.) * c + r, 2. * ((a - 1.) - (a + 1.) * c), (a + 1.) - (a - 1.) * c - r) } _ => { let al = s / (2. * q); (1. + al * a, -2. * c, 1. - al * a, 1. + al / a, -2. * c, 1. - al / a) } }; Biquad { c: [b0 / a0, b1 / a0, b2 / a0, a1 / a0, a2 / a0], z: [0.; 2] } }
    fn go(&mut self, x: f64) -> f64 { let c = &self.c; let y = c[0] * x + self.z[0]; self.z[0] = c[1] * x - c[3] * y + self.z[1]; self.z[1] = c[2] * x - c[4] * y; y }
}
/// brings quiet and loud together, as a browser's compressor set to -26 dB, knee 10, ratio 3 does
struct Even { ahead: Vec<f64>, at: usize, sense: f64, gain: f64, makeup: f64 }
impl Even {
    fn curve(x: f64) -> f64 { let d = 20. * x.max(1e-9).log10(); let over = d + 26.; if over <= 0. { d } else if over < 10. { d - 2. / 3. * over * over / 20. } else { d - 2. / 3. * (over - 5.) } } fn new() -> Even { Even { ahead: vec![0.; OUT * 6 / 1000], at: 0, sense: 1., gain: 1., makeup: 10f64.powf(-0.6 * Even::curve(1.) / 20.) } }
    fn go(&mut self, x: f64) -> f64 { let a = x.abs(); let want = if a < 0.05 { 1. } else { 10f64.powf((Even::curve(a) - 20. * a.log10()) / 20.) }; self.sense = if want < self.sense { want } else { self.sense + (want - self.sense) * 0.0083 }; let k = if self.sense < self.gain { 1. / (0.004 * OUT as f64) } else { 1. / (0.160 * OUT as f64) }; self.gain += (self.sense - self.gain) * k; let y = std::mem::replace(&mut self.ahead[self.at], x); self.at = (self.at + 1) % self.ahead.len(); y * self.gain * self.makeup }
}
/// a few hundred ringing tones that do not line up as a chord, gone in about 0.3 s
struct Plate { k: Vec<[f64; 2]>, b: [Vec<[f64; 2]>; 2], z: [Vec<[f64; 2]>; 2] }
impl Plate {
    fn new() -> Plate {
        let mut seed = 11u64; let mut rnd = || { seed = seed * 16807 % 2147483647; seed as f64 / 2147483647. }; let modes: Vec<f64> = (0..170).map(|i| 260. * 30f64.powf((i as f64 + rnd()) / 170.)).collect(); let r = OUT as f64; let n = (r * 0.3 * 1.15f64).round() as usize; let mut k = vec![]; for f in &modes { let fall = 10f64.powf(-3. / (r * 0.3 * (1.15 - 0.5 * (f / 7000.).min(1.)))); k.push([2. * (6.28318 * f / r).cos() * fall, fall * fall]); }
        let b = [0, 1].map(|_| { let mut ir = vec![0f64; n]; let mut b = vec![]; for (f, [k, q]) in modes.iter().zip(&k) { let g = 1. / (1. + f / 2600.); let (mut y1, mut y2) = (g * (rnd() * 6.283).sin(), g * (rnd() * 6.283).sin()); b.push([k * y1 - q * y2, -q * y1]); for v in &mut ir { let y = k * y1 - q * y2; y2 = y1; y1 = y; *v += y; } } let e = 1. / ir.iter().map(|v| v * v).sum::<f64>().sqrt(); b.iter_mut().for_each(|b| { b[0] *= e; b[1] *= e; }); b }); Plate { z: [vec![[0.; 2]; k.len()], vec![[0.; 2]; k.len()]], k, b }
    }
    fn go(&mut self, side: usize, x: f64) -> f64 { let mut o = 0.; for ((z, b), k) in self.z[side].iter_mut().zip(&self.b[side]).zip(&self.k) { let y = b[0] * x + z[0]; z[0] = b[1] * x + k[0] * y + z[1]; z[1] = -k[1] * y; o += y; } o }
}
const LINE: usize = 2048;
struct Swirl { base: f64, hz: f64, deep: f64, pan: [f64; 2], wide: bool, cut: Biquad }
pub struct Character { even: Even, eq: [Biquad; 5], line: Vec<f64>, at: usize, t: u64, swirl: Vec<Swirl>, room: Plate, wide: f64, warn: Option<u64> }
impl Character {
    pub fn new() -> Character { let mut swirl = vec![]; for s in [-1f64, 1.] { for (d, r, m, p, wide) in [(0.0065, 0.55, 0.0014, 0.5, false), (0.0032, 0.9, 0.0022, 1., true)] { let a = (p * s + 1.) * std::f64::consts::FRAC_PI_4; swirl.push(Swirl { base: d, hz: r * if s > 0. { 1.13 } else { 1. }, deep: m * s, pan: [a.cos(), a.sin()], wide, cut: Biquad::new("high", 700., 1., 0.) }); } }
        Character { even: Even::new(), eq: [Biquad::new("low", 10500., 0.6, 0.), Biquad::new("shelf", 6000., 1., -10.), Biquad::new("high", 150., 0.75, 0.), Biquad::new("peak", 210., 0.9, 2.5), Biquad::new("peak", 2900., 0.8, 2.5)], line: vec![0.; LINE], at: 0, t: 0, swirl, room: Plate::new(), wide: 0., warn: None } }
    /// the chorus opens up for a moment when the line is a warning
    fn warn(&mut self, at: u64) { self.warn = Some(at); }
    pub fn go(&mut self, voice: f32, cue: f32) -> [f32; 2] {
        let mut x = self.even.go(voice as f64); for q in &mut self.eq { x = q.go(x); } self.line[self.at] = x; let at = self.at; let line = &self.line; let tap = |secs: f64| { let d = secs * OUT as f64; let i = d as usize; let f = d - i as f64; line[(at + LINE - i) % LINE] * (1. - f) + line[(at + LINE - i - 1) % LINE] * f };
        let mid = x + 0.36 * ECHO * tap(0.016) + cue as f64; let mut o = [mid; 2]; let time = self.t as f64 / OUT as f64;
        if let Some(w) = self.warn { if self.t >= w { let u = (self.t - w) as f64 / OUT as f64; let (to, c) = [(0.75, 0., 0.15), (0.30, 0.5, 0.012), (0.15, 0.8, 0.012), (0.09, 0.25, 0.012), (0., 0.9, 0.012)].iter().find(|x| u >= x.0).map(|x| (x.1, x.2)).unwrap(); self.wide += (to - self.wide) / (c * OUT as f64); if u > 2.5 { self.warn = None; self.wide = 0.; } } }
        for s in &mut self.swirl { if s.wide && self.wide == 0. { continue; } let v = tap(s.base + s.deep * (std::f64::consts::TAU * s.hz * time).sin()); let v = if s.wide { s.cut.go(v) * self.wide } else { v * 0.125 * ECHO }; o[0] += v * s.pan[0]; o[1] += v * s.pan[1]; }
        self.at = (self.at + 1) % LINE; self.t += 1; [0, 1].map(|i| (0.68 * (o[i] + 0.095 * ECHO * self.room.go(i, o[i]))) as f32)
    }
}
/// a tiny link-open or link-close sound of her own
pub fn chirp(open: bool) -> Vec<f32> { let r = OUT as f64; let mut o = vec![0f32; OUT / 10]; for (d, a, b) in if open { [(0., 1480., 1760.), (0.036, 2350., 2350.)] } else { [(0., 1760., 1480.), (0.034, 1108., 1040.)] } { let mut ph = 0f64; for i in 0..(0.036 * r) as usize { let t = i as f64 / r; let f = a + (b - a) * (t / 0.03).min(1.); let env = (t / 0.004).min(1.).min((0.036 - t) / 0.014).max(0.); let tri = 1. - 4. * ((ph + 0.25).fract() - 0.5).abs(); o[(d * r) as usize + i] += (0.075 * env * tri) as f32; ph += f / r; } } o }

// ---- playing it ----
enum Play { Begin(u64), Piece(u64, Piece), End(u64), Chirp }
struct Said { at: f64, end: f64, marks: Vec<Mark>, tone: &'static str, k: usize }
#[derive(Default)] struct Now { id: u64, line: Vec<Said>, spoke: bool, busy: bool, clock: Option<(f64, Instant)>, tone: &'static str }
struct Shared { job: AtomicU64, now: Mutex<Now>, loaded: AtomicBool, chirps: AtomicBool, error: Mutex<Option<String>> }
struct Ask { id: u64, text: String, tone: &'static str, by: Instant }
pub struct Voice { ask: Sender<Ask>, play: Sender<Play>, sh: Arc<Shared>, id: u64 }

impl Voice {
    pub fn new() -> Voice {
        let sh = Arc::new(Shared { job: AtomicU64::new(0), now: Mutex::default(), loaded: AtomicBool::new(false), chirps: AtomicBool::new(true), error: Mutex::default() }); let (ask, asks) = channel(); let (play, plays) = channel(); let (a, b, p) = (sh.clone(), sh.clone(), play.clone());
        let big = || std::thread::Builder::new().stack_size(16 << 20); let _ = big().spawn(move || think(asks, p, a)); let _ = big().spawn(move || sing(plays, b)); Voice { ask, play, sh, id: 0 }
    }
    /// by: if she can't start within this many seconds, the line is dropped rather than said late
    pub fn say(&mut self, text: &str, tone: &'static str, by: f64) { self.id += 1; self.sh.job.store(self.id, SeqCst); { let mut n = self.sh.now.lock().unwrap(); n.id = self.id; n.busy = true; n.spoke = false; n.line.clear(); } let _ = self.play.send(Play::Begin(self.id)); let _ = self.ask.send(Ask { id: self.id, text: text.into(), tone, by: Instant::now() + Duration::from_secs_f64(by) }); }
    pub fn stop(&mut self) { self.id += 1; self.sh.job.store(self.id, SeqCst); let mut n = self.sh.now.lock().unwrap(); n.id = self.id; n.busy = false; n.spoke = false; n.line.clear(); }
    pub fn chirp(&self) { if self.sh.chirps.load(SeqCst) { let _ = self.play.send(Play::Chirp); } } pub fn chirps(&self, on: bool) { self.sh.chirps.store(on, SeqCst); }
    pub fn busy(&self) -> bool { self.sh.now.lock().unwrap().busy }
    pub fn speaking(&self) -> bool { let n = self.sh.now.lock().unwrap(); n.busy && n.spoke }
    pub fn loaded(&self) -> bool { self.sh.loaded.load(SeqCst) }
    pub fn error(&self) -> Option<String> { self.sh.error.lock().unwrap().take() }
    /// what the mouth should be doing right now, and the tone; none when she is not speaking
    pub fn mouth(&self) -> Option<(Lips, &'static str)> {
        let mut n = self.sh.now.lock().unwrap(); if !n.busy || !n.spoke { return None; } let (c, when) = n.clock?; let t = c + when.elapsed().as_secs_f64().min(0.2) + 0.045; while n.line.len() > 1 && t > n.line[0].end && t > n.line[1].at { n.line.remove(0); }      // lips lead the sound a little, as they do in life
        let tone = n.tone; let Some(l) = n.line.first_mut() else { return Some((Lips::default(), tone)) }; let u = t - l.at; if u < -0.1 || t > l.end + 0.1 { return Some((Lips::default(), tone)); } let mut beat = false; while l.k + 1 < l.marks.len() && l.marks[l.k + 1].t <= u { l.k += 1; beat |= l.marks[l.k].lips.beat; } let r = Lips { beat, ..l.marks[l.k].lips }; let tone = l.tone; n.tone = tone; Some((r, tone))
    }
}
/// Windows slows down programs that are not in front, and when every core is taken she would find her words too late to say them.
/// She asks for more, only for as long as she is finding them. The whole program, not one thread: helpers start at the program's rank.
struct Brisk;
impl Brisk { fn new() -> Brisk { Brisk::ask(1); Brisk::rank(true); Brisk } fn rank(up: bool) { use windows_sys::Win32::System::Threading::*; unsafe { SetPriorityClass(GetCurrentProcess(), if up { ABOVE_NORMAL_PRIORITY_CLASS } else { NORMAL_PRIORITY_CLASS }); } } fn ask(mask: u32) { use windows_sys::Win32::System::Threading::*; let s = PROCESS_POWER_THROTTLING_STATE { Version: 1, ControlMask: mask, StateMask: 0 }; unsafe { SetProcessInformation(GetCurrentProcess(), ProcessPowerThrottling, &s as *const _ as _, std::mem::size_of_val(&s) as u32); } } }
impl Drop for Brisk { fn drop(&mut self) { Brisk::ask(0); Brisk::rank(false); } }
/// words to sound
fn think(asks: Receiver<Ask>, play: Sender<Play>, sh: Arc<Shared>) {
    let mut her: Option<Her> = None;
    loop {
        let a = match asks.recv_timeout(REST) { Ok(a) => a, Err(RecvTimeoutError::Timeout) => { if her.take().is_some() { sh.loaded.store(false, SeqCst); } match asks.recv() { Ok(a) => a, _ => return } } Err(_) => return };
        let live = || sh.job.load(SeqCst) == a.id; if !live() { continue; } let _brisk = Brisk::new();
        let r = (|| { if her.is_none() { her = Some(Her::new()?); sh.loaded.store(true, SeqCst); } let mut begun = false; her.as_mut().unwrap().speak(&a.text, a.tone, 1., |p| { if !begun && Instant::now() > a.by || !live() { return false; } if let Some(p) = p { begun = true; let _ = play.send(Play::Piece(a.id, p)); } true }) })();
        if let Err(e) = r { *sh.error.lock().unwrap() = Some(e); } let _ = play.send(Play::End(a.id));
    }
}
fn fade(q: &mut Vec<(u64, Vec<f32>)>, n: u64) { q.retain(|v| v.0 <= n); for (at, v) in q { let k = (n - *at) as usize; v.truncate(k + 480); for (i, v) in v.iter_mut().skip(k).enumerate() { *v *= 1. - i as f32 / 480.; } } }
/// sound to the speakers
fn sing(plays: Receiver<Play>, sh: Arc<Shared>) {
    const RUN: usize = 480; let mut fx: Option<Character> = None;
    'idle: loop {
        sh.now.lock().unwrap().clock = None;
        let Ok(mut msg) = plays.recv().map(Some) else { return }; let mut out: Option<Speaker> = None; let (mut n, mut end, mut id, mut spoke, mut done) = (0u64, 0u64, 0u64, false, true); let mut voice: Vec<(u64, Vec<f32>)> = vec![]; let mut cue: Vec<(u64, Vec<f32>)> = vec![]; let secs = |t: f64| (t * OUT as f64) as u64; let mut quiet = 0u64;
        loop {
            while let Some(m) = msg.take().or_else(|| plays.try_recv().ok()) { match m {
                Play::Begin(i) => { id = i; done = false; spoke = false; fade(&mut voice, n); cue.clear(); end = n; quiet = n; } Play::Chirp => { cue.push((n + secs(0.02), chirp(true))); end = end.max(n + secs(0.1)); }
                Play::Piece(i, p) if i == id && sh.job.load(SeqCst) == i => { let mut at = (n + secs(0.02)).max(end + secs(if p.gap > 0. { p.gap } else { 0.2 })); if !spoke { at = n + secs(0.02); spoke = true; if sh.chirps.load(SeqCst) { cue.push((at, chirp(true))); at += secs(0.13); } } let f = fx.get_or_insert_with(Character::new); if p.alert { let t = f.t + (at - n); f.warn(t); } end = at + p.audio.len() as u64; let mut s = sh.now.lock().unwrap(); if s.id == i { s.spoke = true; s.line.push(Said { at: at as f64 / OUT as f64, end: end as f64 / OUT as f64, marks: p.marks, tone: p.tone, k: 0 }); } voice.push((at, p.audio)); }
                Play::End(i) if i == id => { done = true; if spoke && sh.chirps.load(SeqCst) { let at = end.max(n) + secs(0.07); cue.push((at, chirp(false))); } } _ => {} } }
            if id != 0 && sh.job.load(SeqCst) != id { id = 0; done = true; fade(&mut voice, n); cue.clear(); end = n; }      // cut short: gone in a hundredth of a second, without a click
            if voice.is_empty() && cue.is_empty() && out.is_none() && done { { let mut s = sh.now.lock().unwrap(); if s.id == id { s.busy = false; } } continue 'idle; }      // otherwise wake the sound device now: that can take a second, as long as finding the words
            if out.is_none() { match Speaker::open() { Ok(o) => out = Some(o), Err(e) => { *sh.error.lock().unwrap() = Some(e); let mut s = sh.now.lock().unwrap(); if s.id == id { s.busy = false; } continue 'idle; } } }
            let f = fx.get_or_insert_with(Character::new); let mut pcm = [0i16; RUN * 2]; let pull = |q: &[(u64, Vec<f32>)], t: u64| q.iter().map(|(at, v)| if t >= *at { v.get((t - at) as usize).copied().unwrap_or(0.) } else { 0. }).sum::<f32>();
            for i in 0..RUN { let t = n + i as u64; let o = f.go(pull(&voice, t), pull(&cue, t)); for c in 0..2 { pcm[i * 2 + c] = (o[c].clamp(-1., 1.) * 32767.) as i16; } } n += RUN as u64; voice.retain(|(at, v)| at + v.len() as u64 > n); cue.retain(|(at, v)| at + v.len() as u64 > n); if !voice.is_empty() || !cue.is_empty() { quiet = n; }
            let o = out.as_mut().unwrap(); if !o.put(&pcm) { out = None; } else { let heard = (n as f64 / OUT as f64) - o.queued() as f64 / OUT as f64; let mut s = sh.now.lock().unwrap(); s.clock = Some((heard, Instant::now())); if s.id == id && done && s.busy && heard * OUT as f64 >= end as f64 { s.busy = false; } }
            if done && voice.is_empty() && cue.is_empty() && n > quiet + secs(0.9) { if let Some(o) = out.take() { o.finish(); } let mut s = sh.now.lock().unwrap(); if s.id == id { s.busy = false; } fx = None; continue 'idle; }
        }
    }
}

use windows_sys::Win32::{Foundation::{CloseHandle, HANDLE}, Media::{Audio::*, MMTIME, TIME_SAMPLES}, System::Threading::{CreateEventW, WaitForSingleObject}};
/// the default sound device, fed ten milliseconds at a time and kept about 80 ms ahead
struct Speaker { h: HWAVEOUT, wake: HANDLE, bufs: Vec<(Box<WAVEHDR>, Box<[i16; 960]>)>, at: usize, sent: u64 }
impl Speaker {
    fn open() -> Result<Speaker, String> { unsafe {
        let f = WAVEFORMATEX { wFormatTag: 1, nChannels: 2, nSamplesPerSec: OUT as u32, nAvgBytesPerSec: OUT as u32 * 4, nBlockAlign: 4, wBitsPerSample: 16, cbSize: 0 }; let wake = CreateEventW(std::ptr::null(), 0, 0, std::ptr::null()); let mut h: HWAVEOUT = std::mem::zeroed(); let r = waveOutOpen(&mut h, WAVE_MAPPER, &f, wake as usize, 0, CALLBACK_EVENT); if r != 0 { CloseHandle(wake); return Err(format!("no sound device ({r})")); }
        let mut s = Speaker { h, wake, bufs: vec![], at: 0, sent: 0 }; for _ in 0..8 { let mut d = Box::new([0i16; 960]); let mut b: Box<WAVEHDR> = Box::new(std::mem::zeroed()); b.lpData = d.as_mut_ptr() as _; b.dwBufferLength = 1920; waveOutPrepareHeader(h, &mut *b, std::mem::size_of::<WAVEHDR>() as u32); b.dwFlags |= WHDR_DONE; s.bufs.push((b, d)); } Ok(s)
    } }
    /// waits for room, then queues ten milliseconds; false if the device has gone
    fn put(&mut self, pcm: &[i16; 960]) -> bool { unsafe { let many = self.bufs.len(); let (b, d) = &mut self.bufs[self.at]; let mut tries = 0; while std::ptr::addr_of!(b.dwFlags).read_unaligned() & WHDR_DONE == 0 { WaitForSingleObject(self.wake, 50); tries += 1; if tries > 40 { return false; } } d.copy_from_slice(pcm); b.dwFlags &= !WHDR_DONE; self.at = (self.at + 1) % many; self.sent += 480; waveOutWrite(self.h, &mut **b, std::mem::size_of::<WAVEHDR>() as u32) == 0 } }
    fn queued(&self) -> u64 { unsafe { let mut t: MMTIME = std::mem::zeroed(); t.wType = TIME_SAMPLES; if waveOutGetPosition(self.h, &mut t, std::mem::size_of::<MMTIME>() as u32) != 0 || t.wType != TIME_SAMPLES { return 3840.min(self.sent); } (self.sent as u32).wrapping_sub(t.u.sample).min(9600) as u64 } }
    fn finish(self) { unsafe { for (b, _) in &self.bufs { let mut k = 0; while std::ptr::addr_of!(b.dwFlags).read_unaligned() & WHDR_DONE == 0 && k < 10 { WaitForSingleObject(self.wake, 50); k += 1; } } } }
}
impl Drop for Speaker { fn drop(&mut self) { unsafe { waveOutReset(self.h); for (b, _) in &mut self.bufs { waveOutUnprepareHeader(self.h, &mut **b, std::mem::size_of::<WAVEHDR>() as u32); } waveOutClose(self.h); CloseHandle(self.wake); } } }

/// one line, effects and chirps included, as a .wav: for hearing or measuring her without the speakers
pub fn wav(path: &str, words: &str) -> Result<String, String> {
    let _brisk = Brisk::new(); let t = Instant::now(); let mut her = Her::new()?; let load = t.elapsed().as_secs_f64(); let mut fx = Character::new(); let (mut voice, mut first, mut pieces) = (vec![0f32; OUT * 15 / 100], 0., 0); let t = Instant::now(); her.speak(words, "auto", 1., |p| { if let Some(p) = p { if pieces == 0 { first = t.elapsed().as_secs_f64(); } else { voice.resize(voice.len() + (p.gap * OUT as f64) as usize, 0.); } pieces += 1; if p.alert { fx.warn(voice.len() as u64); } voice.extend(p.audio); } true })?; let make = t.elapsed().as_secs_f64(); let long = voice.len() as f64 / OUT as f64 - 0.15;
    let mut cue = chirp(true); cue.resize(voice.len() + OUT * 7 / 100, 0.); cue.extend(chirp(false)); let n = cue.len() + OUT / 2; let t = Instant::now(); let mut o: Vec<u8> = vec![]; for i in 0..n { for v in fx.go(voice.get(i).copied().unwrap_or(0.), cue.get(i).copied().unwrap_or(0.)) { o.extend(((v.clamp(-1., 1.) * 32767.) as i16).to_le_bytes()); } } let chain = t.elapsed().as_secs_f64();
    let mut f = vec![]; f.extend(b"RIFF"); f.extend((36 + o.len() as u32).to_le_bytes()); f.extend(b"WAVEfmt "); f.extend(16u32.to_le_bytes()); f.extend([1, 0, 2, 0]); f.extend((OUT as u32).to_le_bytes()); f.extend((OUT as u32 * 4).to_le_bytes()); f.extend([4, 0, 16, 0]); f.extend(b"data"); f.extend((o.len() as u32).to_le_bytes()); f.extend(o); std::fs::write(path, f).map_err(|e| e.to_string())?;
    Ok(format!("load {load:.2}s, first piece after {first:.2}s, {long:.2}s of speech in {make:.2}s, effects {chain:.2}s, weights {:.0} MB", her.net.weight() as f64 / 1e6))
}

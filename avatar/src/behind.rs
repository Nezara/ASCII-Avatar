//! What is behind her: how bright the desktop is in each part of her window, so that the dome can stand out from it.
//! Looked at only while the dome shows, on a thread of its own. Nothing but a few brightness figures is kept, and nothing is stored or sent.
use crate::ink::Ink;
use std::{ptr::null_mut, sync::mpsc::*, time::*};
use windows_sys::Win32::Graphics::Gdi::*;

pub const COLS: usize = 12; pub const ROWS: usize = 16; pub const PARTS: usize = COLS * ROWS;
/// brightness, 0 to 255, of each part, bottom row first; none where she herself covers too much to tell
pub type Seen = [Option<u8>; PARTS];
const EVERY: Duration = Duration::from_millis(400); const BLOCK: usize = 4; const THIN: u8 = 26;      // THIN: her picture lets the desktop through unchanged, near enough

struct Ask { at: (i32, i32), w: usize, h: usize, hers: Vec<u8> }
pub struct Behind { ask: Sender<Ask>, got: Receiver<Seen>, last: Option<Instant> }
impl Behind {
    pub fn new() -> Behind {
        let (ask, asked) = channel::<Ask>(); let (tell, got) = channel(); std::thread::spawn(move || while let Ok(a) = asked.recv() { if let Some(p) = grab(&a) { if tell.send(brightness(&p, &a.hers, a.w, a.h)).is_err() { return; } } }); Behind { ask, got, last: None }
    }
    /// at: the window's corner. px: her picture as it is on the screen now
    pub fn look(&mut self, at: (i32, i32), w: i32, h: i32, px: &[u8]) -> Option<Seen> {
        if self.last.is_none_or(|t| t.elapsed() >= EVERY) { self.last = Some(Instant::now()); let (w, h) = (w as usize, h as usize); let _ = self.ask.send(Ask { at, w, h, hers: cover(px, w, h) }); } self.got.try_iter().last()
    }
}
/// the most opaque pixel in each small block of her picture
fn cover(px: &[u8], w: usize, h: usize) -> Vec<u8> { let n = w.div_ceil(BLOCK); let mut c = vec![0u8; n * h.div_ceil(BLOCK)]; for y in 0..h { for x in 0..w { let q = &mut c[y / BLOCK * n + x / BLOCK]; *q = (*q).max(px[(y * w + x) * 4 + 3]); } } c }
fn grab(a: &Ask) -> Option<Vec<u8>> { unsafe { let mut k = Ink::new(a.w as i32, a.h as i32); let s = GetDC(null_mut()); let ok = BitBlt(k.dc, 0, 0, a.w as i32, a.h as i32, s, a.at.0, a.at.1, SRCCOPY); ReleaseDC(null_mut(), s); if ok == 0 { return None; } GdiFlush(); Some(k.pixels().to_vec()) } }
/// the middle value of the pixels she leaves free, so a line of text on a page does not count
fn brightness(px: &[u8], hers: &[u8], w: usize, h: usize) -> Seen {
    let n = w.div_ceil(BLOCK); let mut l: Vec<Vec<u8>> = vec![vec![]; PARTS];
    for y in 0..h { for x in 0..w { if hers[y / BLOCK * n + x / BLOCK] < THIN { let i = (y * w + x) * 4; l[y * ROWS / h * COLS + x * COLS / w].push(((px[i] as u32 * 18 + px[i + 1] as u32 * 183 + px[i + 2] as u32 * 55) >> 8) as u8); } } }
    std::array::from_fn(|i| { let v = &mut l[i]; if v.len() < 24 { return None; } let m = v.len() / 2; Some(*v.select_nth_unstable(m).1) })
}

/// what the dome makes of it: 0 for light characters, 1 for dark ones, part by part
pub struct Contrast { now: [f64; PARTS], to: [f64; PARTS], fresh: bool }
impl Default for Contrast { fn default() -> Contrast { Contrast { now: [0.; PARTS], to: [0.; PARTS], fresh: true } } }
impl Contrast {
    pub fn see(&mut self, seen: &Seen) {
        let mut v = *seen; if v.iter().all(Option::is_none) { return; }
        while v.iter().any(Option::is_none) { let was = v; for i in 0..PARTS { if was[i].is_none() { let (x, y) = (i % COLS, i / COLS); let (mut s, mut n) = (0u32, 0); for (ok, j) in [(x > 0, i.wrapping_sub(1)), (x + 1 < COLS, i + 1), (y > 0, i.wrapping_sub(COLS)), (y + 1 < ROWS, i + COLS)] { if ok { if let Some(b) = was[j] { s += b as u32; n += 1; } } } if n > 0 { v[i] = Some((s / n) as u8); } } } }      // behind her: as beside her
        for i in 0..PARTS { let b = v[i].unwrap(); if b > 140 { self.to[i] = 1.; } else if b < 110 { self.to[i] = 0.; } else if self.fresh { self.to[i] = if b >= 125 { 1. } else { 0. }; } } if self.fresh { self.fresh = false; self.now = self.to; }      // in between it stays as it was, so it does not flicker
    }
    /// showing: once the dome has gone, the next look counts at once
    pub fn tick(&mut self, dt: f64, showing: bool) { if !showing { self.fresh = true; } let k = 1. - (-dt * 6.).exp(); for (n, t) in self.now.iter_mut().zip(&self.to) { *n += (t - *n) * k; } }
    pub fn picture(&self) -> [u8; PARTS] { self.now.map(|v| (v * 255.).round() as u8) }
}

#[cfg(test)] mod tests {
    use super::*;
    #[test]
    fn sees_past_her() {
        let (w, h) = (120, 160); let mut px = vec![0u8; w * h * 4]; let mut hers = px.clone(); for y in 0..h { for x in 0..w { let i = (y * w + x) * 4; let on = (40..80).contains(&x); let b = if on { 90 } else if x < 60 { 250 } else { 20 }; px[i..i + 3].fill(b); hers[i + 3] = if on { 255 } else { 0 }; } }
        let s = brightness(&px, &cover(&hers, w, h), w, h); assert_eq!((s[0], s[5], s[11]), (Some(250), None, Some(20))); let mut c = Contrast::default(); c.see(&s); let p = c.picture(); assert_eq!((p[0], p[4], p[7], p[11]), (255, 255, 0, 0));      // bright on her left, dark on her right
        c.see(&[Some(125); PARTS]); c.tick(9., true); assert_eq!(c.picture(), p); c.see(&[Some(250); PARTS]); c.tick(9., true); assert!(c.picture().iter().all(|&v| v == 255));
    }
}

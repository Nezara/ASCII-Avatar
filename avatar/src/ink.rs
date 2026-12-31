//! Words drawn by Windows itself into a picture in memory: the code on the walls, the names of files, her captions.
use crate::gl::wide;
use std::ptr::null_mut;
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*};

pub struct Ink { pub dc: HDC, bmp: HBITMAP, font: HFONT, bits: *mut u8, pub w: i32, pub h: i32, pub line: i32 }
impl Ink {
    /// a bottom-up 32-bit picture, the same way up as OpenGL's
    pub fn new(w: i32, h: i32) -> Ink {
        unsafe {
            let dc = CreateCompatibleDC(null_mut()); let mut i: BITMAPINFO = std::mem::zeroed(); i.bmiHeader = BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: h, biPlanes: 1, biBitCount: 32, ..std::mem::zeroed() };
            let mut bits = null_mut(); let bmp = CreateDIBSection(dc, &i, DIB_RGB_COLORS, &mut bits, null_mut(), 0); assert!(!bmp.is_null(), "no memory for a picture"); SelectObject(dc, bmp); SetBkMode(dc, TRANSPARENT as _); Ink { dc, bmp, font: null_mut(), bits: bits.cast(), w, h, line: 0 }
        }
    }
    pub fn pixels(&mut self) -> &mut [u8] { unsafe { GdiFlush(); std::slice::from_raw_parts_mut(self.bits, (self.w * self.h * 4) as usize) } }
    pub fn red(&mut self) -> Vec<u8> { self.pixels().iter().skip(2).step_by(4).copied().collect() }
    pub fn font(&mut self, face: &str, px: i32, weight: i32) { unsafe { let f = CreateFontW(-px, 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET as _, 0, 0, ANTIALIASED_QUALITY as _, 0, wide(face).as_ptr()); SelectObject(self.dc, f); if !self.font.is_null() { DeleteObject(self.font); } self.font = f; let mut m: TEXTMETRICW = std::mem::zeroed(); GetTextMetricsW(self.dc, &mut m); self.line = m.tmHeight; } }
    pub fn grey(&self, g: u8) { unsafe { SetTextColor(self.dc, g as u32 * 0x010101); } }
    pub fn put(&self, x: i32, y: i32, s: &str) { let t: Vec<u16> = s.encode_utf16().collect(); unsafe { TextOutW(self.dc, x, y, t.as_ptr(), t.len() as i32); } }
    pub fn width(&self, s: &str) -> i32 { let t: Vec<u16> = s.encode_utf16().collect(); let mut z = SIZE { cx: 0, cy: 0 }; unsafe { GetTextExtentPoint32W(self.dc, t.as_ptr(), t.len() as i32, &mut z); } z.cx }
    pub fn blank(&self, x: i32, y: i32, w: i32, h: i32) { unsafe { PatBlt(self.dc, x, y, w, h, BLACKNESS); } }
}
impl Drop for Ink { fn drop(&mut self) { unsafe { DeleteDC(self.dc); DeleteObject(self.bmp); if !self.font.is_null() { DeleteObject(self.font); } } } }

/// what she is saying, as a small dark plate with light words. Drawn once per line, then laid over each frame
pub struct Caption { cover: Vec<u8>, w: i32, h: i32, r: f32 }
impl Caption {
    pub fn new(text: &str, wide: i32, scale: f64) -> Caption {
        let px = |v: f64| (v * scale).round() as i32; let (pad, gap) = (px(10.), px(7.)); let mut ink = Ink::new(wide, px(120.)); ink.font("Segoe UI Semibold", px(13.), 400); let mut lines: Vec<String> = vec![String::new()];
        for w in text.split_whitespace() { let l = lines.last_mut().unwrap(); let t = if l.is_empty() { w.to_string() } else { format!("{l} {w}") }; if ink.width(&t) <= wide - 2 * pad || l.is_empty() { *l = t; } else { lines.push(w.to_string()); } }
        if lines.len() > 4 { lines.truncate(4); lines[3].push('…'); } ink.grey(255); let most = lines.iter().map(|l| ink.width(l)).max().unwrap_or(0); let (w, h) = ((most + 2 * pad).min(wide), ink.line * lines.len() as i32 + 2 * gap); for (i, l) in lines.iter().enumerate() { let x = (w - ink.width(l)) / 2; ink.put(x, gap + ink.line * i as i32, l); }
        let (iw, ih) = (ink.w, ink.h); let all = ink.red(); let mut cover = vec![0; (w * h) as usize]; for y in 0..h.min(ih) { for x in 0..w { cover[((h - 1 - y) * w + x) as usize] = all[((ih - 1 - y) * iw + x) as usize]; } } Caption { cover, w, h, r: 9. * scale as f32 }
    }
    /// lays it over a bottom-up picture, k: how far it has faded in
    pub fn over(&self, px: &mut [u8], w: i32, h: i32, up: i32, k: f32) {
        let x0 = (w - self.w) / 2; for y in 0..self.h.min(h - up) { for x in 0..self.w {
            let (dx, dy) = ((self.r - (x.min(self.w - 1 - x)) as f32 - 0.5).max(0.), (self.r - (y.min(self.h - 1 - y)) as f32 - 0.5).max(0.)); let a = 0.84 * k * (self.r - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0., 1.); let t = self.cover[(y * self.w + x) as usize] as f32 / 255. * k;
            let i = (((y + up) * w + x + x0) * 4) as usize; for (c, (b, f)) in [(26., 255.), (15., 242.), (9., 226.)].into_iter().enumerate() { let v = px[i + c] as f32 * (1. - a) + b * a; px[i + c] = (v + (f - v) * t) as u8; } let v = px[i + 3] as f32 / 255.; let v = v + (1. - v) * a; px[i + 3] = ((v + (1. - v) * t) * 255.) as u8;
        } }
    }
}

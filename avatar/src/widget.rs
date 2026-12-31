//! Her on the desktop: a see-through window that stays on top, never takes the keyboard, and lets clicks through wherever she isn't.
//! Drag her to move her. Right-click for backing, calm, walks, voice and goodbye; size and resolution are set from the plugin.
//! When she walks, the window travels with her: it stays small, and Windows moves a finished picture for next to nothing.
use crate::{behind::Behind, gl::wide, ink::*, link::*, math::Rng, mind::Mood, stage::*, stats::Stats};
use std::{cell::RefCell, ptr::null_mut, time::*};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, System::{LibraryLoader::GetModuleHandleW, Threading::*}, UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*}};

#[derive(Default)] struct Hands { grab: Option<POINT>, moved: bool, menu: bool, dpi: bool, quit: bool }
thread_local! { static HANDS: RefCell<Hands> = RefCell::default(); }
unsafe extern "system" fn proc(w: HWND, m: u32, a: WPARAM, l: LPARAM) -> LRESULT {
    let h = |f: &mut dyn FnMut(&mut Hands)| HANDS.with(|h| f(&mut h.borrow_mut()));
    match m {
        WM_COPYDATA => take(l), WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        WM_LBUTTONDOWN => { let mut c = POINT { x: 0, y: 0 }; let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 }; GetCursorPos(&mut c); GetWindowRect(w, &mut r); SetCapture(w); h(&mut |h| h.grab = Some(POINT { x: c.x - r.left, y: c.y - r.top })); 0 }
        WM_MOUSEMOVE => { let mut g = None; h(&mut |h| g = h.grab); if let Some(g) = g { let mut c = POINT { x: 0, y: 0 }; GetCursorPos(&mut c); SetWindowPos(w, null_mut(), c.x - g.x, c.y - g.y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE); h(&mut |h| h.moved = true); } 0 }
        WM_LBUTTONUP => { h(&mut |h| h.grab = None); ReleaseCapture(); 0 } WM_CAPTURECHANGED => { h(&mut |h| h.grab = None); 0 }
        WM_RBUTTONUP => { h(&mut |h| h.menu = true); 0 } WM_DPICHANGED => { h(&mut |h| h.dpi = true); 0 } WM_CLOSE | WM_ENDSESSION => { h(&mut |h| h.quit = true); 0 }
        _ => DefWindowProcW(w, m, a, l),
    }
}

/// what she remembers between visits: where she stands, how big she is
struct Memory { x: i32, y: i32, size: f64, res: f64, back: bool, calm: bool, voice: bool, chirp: bool, walk: bool, known: bool }
fn memory_file() -> Option<std::path::PathBuf> { Some(std::path::PathBuf::from(std::env::var_os("USERPROFILE")?).join(".claude").join("ascii-avatar.txt")) }
impl Memory {
    fn load() -> Memory { let mut m = Memory { x: 0, y: 0, size: 1., res: 71., back: true, calm: false, voice: true, chirp: true, walk: false, known: false }; if let Some(t) = memory_file().and_then(|p| std::fs::read_to_string(p).ok()) { for l in t.lines() { let Some((k, v)) = l.split_once('=') else { continue }; match k { "x" => { m.x = v.parse().unwrap_or(0); m.known = true; } "y" => m.y = v.parse().unwrap_or(0), "size" => m.grow(v.parse().unwrap_or(1.)), "resolution" => m.sharpen(v.parse().unwrap_or(71.)), "back" => m.back = v == "1", "calm" => m.calm = v == "1", "voice" => m.voice = v == "1", "chirp" => m.chirp = v == "1", "walk" => m.walk = v == "1", _ => {} } } } m }
    fn grow(&mut self, v: f64) { if v.is_finite() { self.size = (v.clamp(0.5, 2.5) * 100.).round() / 100.; } } fn sharpen(&mut self, v: f64) { if v.is_finite() { self.res = v.clamp(0., 100.).round(); } }
    /// how wide one character is, in pixels: 8 at the coarsest, 2 at the finest, a little more on a dense screen
    fn cell(&self, scale: f64) -> f64 { let fine = (3.6 / scale).clamp(1.2, 2.); 8. * (fine / 8.).powf(self.res / 100.) * scale }
    fn save(&self) { if let Some(p) = memory_file() { if p.parent().is_some_and(|d| std::fs::create_dir_all(d).is_ok()) { let _ = std::fs::write(p, format!("{}size={}\nresolution={}\nback={}\ncalm={}\nvoice={}\nchirp={}\nwalk={}\n", if self.known { format!("x={}\ny={}\n", self.x, self.y) } else { String::new() }, self.size, self.res, self.back as u8, self.calm as u8, self.voice as u8, self.chirp as u8, self.walk as u8)); } } }
}

/// where to walk: how far to the right, in pixels. She keeps to the screen she is on and does not stop where the mouse is
fn somewhere(rng: &mut Rng, now: &RECT, room: &RECT, mouse: POINT) -> Option<f64> {
    let w = now.right - now.left; let (lo, hi) = ((room.left + EDGE) as f64, (room.right - w - EDGE) as f64); if hi <= lo { return None; }
    (0..12).map(|_| rng.r(lo, hi)).find(|&x| { let d = (x - now.left as f64).abs(); d > 0.6 * w as f64 && d < 3. * w as f64 && !(mouse.y >= now.top && mouse.y < now.bottom && mouse.x as f64 > x - 20. && (mouse.x as f64) < x + w as f64 + 20.) }).map(|x| x - now.left as f64)
}
/// frames a second at her smoothest: an even share of the screen's own rate, near 60, so that every frame stays up equally long. 144 gives 72
fn smooth(hz: u32) -> f64 { if hz < 50 { return 60.; } let hz = hz as f64; hz / (hz / 60.).round().max(1.) }
fn screen_rate(win: HWND) -> f64 { unsafe { let mut m: MONITORINFOEXW = std::mem::zeroed(); m.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32; GetMonitorInfoW(MonitorFromWindow(win, MONITOR_DEFAULTTONEAREST), &mut m as *mut _ as _); let mut d: DEVMODEW = std::mem::zeroed(); d.dmSize = std::mem::size_of::<DEVMODEW>() as u16; smooth(if EnumDisplaySettingsW(m.szDevice.as_ptr(), ENUM_CURRENT_SETTINGS, &mut d) != 0 { d.dmDisplayFrequency } else { 0 }) } }
const EDGE: i32 = 40; const WHOLE: f64 = 221.6;      // cm from top to bottom of the picture when all of her shows

/// the size and resolution she has now, for the plugin's sliders
pub fn look() -> String { let m = Memory::load(); format!("size={}\nresolution={}", m.size, m.res) }

pub fn run(demo: bool, plain: bool, deaf: bool, stats: Option<String>) -> Result<(), String> {
    if widget_running() { return Ok(()); }
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2); let hi = GetModuleHandleW(null_mut()); let class = wide(CLASS); RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: hi, hCursor: LoadCursorW(null_mut(), IDC_ARROW), lpszClassName: class.as_ptr(), ..std::mem::zeroed() });
        let win = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, class.as_ptr(), wide(WIDGET).as_ptr(), WS_POPUP, 0, 0, 1, 1, null_mut(), null_mut(), hi, null_mut()); if win.is_null() { return Err("no window".into()); }
        let mut mem = Memory::load(); if mem.known { let at = POINT { x: mem.x + 60, y: mem.y + 60 }; if MonitorFromPoint(at, MONITOR_DEFAULTTONULL).is_null() { mem.known = false; } else { SetWindowPos(win, null_mut(), mem.x, mem.y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE); } }
        let mut st = Stage::new(!plain)?; st.voice = Some(crate::voice::Voice::new()); let mut behind = Behind::new(); let mut link = Link::default(); if demo { st.demo(); } let mut ink: Option<Ink> = None; let mut cap: Option<(usize, Caption)> = None; let (mut shown, mut mouse, mut gone) = (false, POINT { x: 0, y: 0 }, 0.); let mut stat = Stats::new(stats); let (mut last, mut next) = (Instant::now(), Instant::now()); let mut fit = true; let mut save: Option<Instant> = None; let mut home: Option<(i32, i32)> = None; let mut scale = 1.;
        let mut rng = Rng::new(); let mut rest = rng.r(35., 70.); let mut asked: Option<Option<f64>> = None; let (mut at, mut step, mut went) = (None::<f64>, 0., 0.);      // rest: seconds until her next walk. at: the window's left edge, finer than a pixel. step: how far the frame still on its way moves it
        let clock = CreateWaitableTimerExW(null_mut(), null_mut(), CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS); let (mut full, mut asked_at) = (screen_rate(win), Instant::now());      // the ordinary wait is only good to 16 ms, longer than one of her frames
        loop {
            let wait = next.saturating_duration_since(Instant::now()); if !wait.is_zero() { let due = -((wait.as_nanos() / 100).max(1) as i64); if !clock.is_null() && SetWaitableTimer(clock, &due, 0, None, null_mut(), 0) != 0 { MsgWaitForMultipleObjects(1, &clock, 0, INFINITE, QS_ALLINPUT); } else { MsgWaitForMultipleObjects(0, null_mut(), 0, wait.as_millis() as u32 + 1, QS_ALLINPUT); } } pump(); if asked_at.elapsed().as_secs() >= 2 { full = screen_rate(win); asked_at = Instant::now(); }
            for w in link.read() { st.stir(); match w { Word::Event(e) => if !deaf { st.event(&e); }, Word::Say(s) => st.say(&s, crate::mind::Tone::Plain), Word::Mood(m) => if let Some(m) = crate::mood(&m) { st.mood(m); }, Word::Voice(on) => if on != mem.voice { mem.voice = on; st.show_voice(on); mem.save(); }, Word::Size(v) => { mem.grow(v); fit = true; save = Some(Instant::now()); } Word::Res(v) => { mem.sharpen(v); fit = true; save = Some(Instant::now()); } Word::Walk(d) => asked = Some(d), Word::Demo => st.demo(), Word::Quit => { mem.save(); return Ok(()); } } }
            let (menu, moved, dpi, quit) = HANDS.with(|h| { let mut h = h.borrow_mut(); let moved = h.moved && h.grab.is_none(); if moved { h.moved = false; } (std::mem::take(&mut h.menu), moved, std::mem::take(&mut h.dpi), h.quit) }); if quit { mem.save(); return Ok(()); } if dpi { fit = true; }
            if save.is_some_and(|t| t.elapsed().as_millis() > 400) { save = None; mem.save(); }      // once the slider rests
            if moved { let mut r: RECT = std::mem::zeroed(); GetWindowRect(win, &mut r); mem.x = r.left; mem.y = r.top; mem.known = true; home = None; at = None; mem.save(); }
            if menu || moved { st.stir(); } if menu { let m = CreatePopupMenu(); let tick = |b: bool| if b { MF_CHECKED } else { 0 }; for (id, t, f) in [(3, "Dark backing", tick(mem.back)), (4, "Calm", tick(mem.calm)), (8, "Walk around", tick(mem.walk)), (0, "", MF_SEPARATOR), (6, "Voice", tick(mem.voice)), (7, "Chirps", tick(mem.chirp)), (0, "", MF_SEPARATOR), (5, "Goodbye", 0)] { AppendMenuW(m, f, id, wide(t).as_ptr()); } let mut c = POINT { x: 0, y: 0 }; GetCursorPos(&mut c); SetForegroundWindow(win); let k = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, c.x, c.y, 0, win, null_mut()); DestroyMenu(m);
                match k { 3 => mem.back = !mem.back, 4 => mem.calm = !mem.calm, 8 => { mem.walk = !mem.walk; if !mem.walk { st.mind.halt(); } } 6 => { mem.voice = !mem.voice; st.show_voice(mem.voice); } 7 => mem.chirp = !mem.chirp, 5 => { mem.save(); return Ok(()); } _ => {} } mem.save(); last = Instant::now(); }
            if Instant::now() < next { continue; }
            if fit {      // home is where her feet were put: she grows from there, but not off the screen
                fit = false; scale = GetDpiForWindow(win) as f64 / 96.; let mut m: MONITORINFO = std::mem::zeroed(); m.cbSize = std::mem::size_of::<MONITORINFO>() as u32; GetMonitorInfoW(MonitorFromWindow(win, MONITOR_DEFAULTTONEAREST), &mut m); let tall = (m.rcWork.bottom - m.rcWork.top) as f64; let k = (scale * mem.size).min(if tall > 200. { tall / 400. } else { 99. }); let (w, h) = (((300. * k) as i32) & !3, ((400. * k) as i32) & !3); let cw = mem.cell(scale); st.av.size(w, h, (w as f64 / cw).round() as i32, (h as f64 / cw / 1.3333).round() as i32); st.dome.scale = k; let old = ink.as_ref().map(|i| (i.w, i.h)); ink = Some(Ink::new(w, h)); cap = None;
                let (x, y) = if let Some((ow, oh)) = old { let mut r: RECT = std::mem::zeroed(); GetWindowRect(win, &mut r); let (cx, feet) = *home.get_or_insert((r.left + ow / 2, r.top + oh)); let mut m: MONITORINFO = std::mem::zeroed(); m.cbSize = std::mem::size_of::<MONITORINFO>() as u32; GetMonitorInfoW(MonitorFromPoint(POINT { x: cx, y: feet - 1 }, MONITOR_DEFAULTTONEAREST), &mut m); let a = m.rcWork; ((cx - w / 2).min(a.right - w).max(a.left), (feet - h).max(a.top)) } else if mem.known { (mem.x, mem.y) } else { let mut a: RECT = std::mem::zeroed(); SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut a as *mut _ as _, 0); (a.right - w - (8. * scale) as i32, a.bottom - h) }; SetWindowPos(win, null_mut(), x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE); at = None; if old.is_some() { mem.x = x; mem.y = y; }
            }
            let now = Instant::now(); let dt = (now - last).as_secs_f64().min(0.12); last = now; st.mind.calm = mem.calm; st.aloud = mem.voice; if let Some(v) = &st.voice { v.chirps(mem.chirp); } st.av.backing = if mem.back { 0.62 } else { 0. };
            { let mut c = POINT { x: 0, y: 0 }; let mut r: RECT = std::mem::zeroed(); GetCursorPos(&mut c); GetWindowRect(win, &mut r); let (w, h) = ((r.right - r.left) as f64, (r.bottom - r.top) as f64); if (c.x, c.y) != (mouse.x, mouse.y) && w > 1. { mouse = c; let (x, y) = (c.x as f64 - r.left as f64 - w / 2., r.top as f64 + h / 2. - c.y as f64); if x.hypot(y) < 1.3 * h { st.stir(); let cm = 2. * st.mind.half_height() / h; st.mind.look_at(st.mind.at().x + x * cm, st.mind.eye_line() + y * cm); } } }      // she glances at the mouse when it comes near
            // a walk now and then, when she has nothing to do and the mouse is not on her
            let held = HANDS.with(|h| h.borrow().grab.is_some()); if held { st.stir(); st.mind.halt(); at = None; step = 0.; } let free = st.mind.name == Mood::Idle && !st.mind.moving() && !st.dome.showing() && !held && shown; let mut r: RECT = std::mem::zeroed(); GetWindowRect(win, &mut r); if free && mem.walk && !mem.calm { rest -= dt; }
            let over = mouse.x >= r.left && mouse.x < r.right && mouse.y >= r.top && mouse.y < r.bottom; if free && (asked.is_some() || rest < 0. && !over) { let mut m: MONITORINFO = std::mem::zeroed(); m.cbSize = std::mem::size_of::<MONITORINFO>() as u32; GetMonitorInfoW(MonitorFromWindow(win, MONITOR_DEFAULTTONEAREST), &mut m); let a = m.rcWork; let to = match asked.take() { Some(Some(d)) => Some(d.clamp((a.left + EDGE - r.left).min(0) as f64, (a.right - EDGE - r.right).max(0) as f64)), _ => somewhere(&mut rng, &r, &a, mouse) }; if let Some(d) = to { st.mind.stroll(d * WHOLE / (r.bottom - r.top) as f64); } rest = rng.r(45., 120.); }
            st.frame(dt, true); let drawn = Instant::now(); let (w, h) = (st.av.w, st.av.h); let pic = ink.as_mut().unwrap(); let mut ready = false; { let px = pic.pixels(); st.av.read(true, |b| { px.copy_from_slice(b); ready = true; }); }
            if ready && st.dome.showing() { if let Some(s) = behind.look((r.left, r.top), w, h, pic.pixels()) { st.dome.contrast.see(&s); } }
            if ready {
                if let Some(l) = &st.line { if cap.as_ref().is_none_or(|c| c.0 != l.id) { cap = Some((l.id, Caption::new(&l.text, w - (16. * scale) as i32, scale * mem.size.max(0.9)))); } let k = ((st.t - l.from) * 5.).min((l.until + 0.4 - st.t) * 3.).clamp(0., 1.) as f32; cap.as_ref().unwrap().1.over(pic.pixels(), w, h, (6. * scale) as i32, k); } else { cap = None; }
                let (size, from) = (SIZE { cx: w, cy: h }, POINT { x: 0, y: 0 }); let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 }; let to = if st.mind.strolling() && !held { let x = at.unwrap_or(r.left as f64) + step; at = Some(x); home = None; Some(POINT { x: x.round() as i32, y: r.top }) } else { at = None; None }; UpdateLayeredWindow(win, null_mut(), to.as_ref().map_or(null_mut(), |p| p as *const _), &size, pic.dc, &from, 0, &blend, ULW_ALPHA); if !shown { shown = true; ShowWindow(win, SW_SHOWNOACTIVATE); }
            }
            step = (st.mind.went - went) * h as f64 / (2. * st.mind.half_height()); went = st.mind.went;      // the picture arrives a frame late, so the window waits for it
            stat.frame(st.t, dt, (drawn - now).as_secs_f64(), drawn.elapsed().as_secs_f64(), &st); if link.alone(st.t) { if gone == 0. { gone = st.t; } if st.t - gone > 6. { mem.save(); return Ok(()); } } else { gone = 0.; }
            next += Duration::from_secs_f64(1. / st.rate(full)); if next < Instant::now() { next = Instant::now(); }
        }
    }
}

#[cfg(test)] mod tests {
    use super::*;
    #[test]
    fn frames_share_the_screen_evenly() { for (hz, want) in [(60, 60.), (120, 60.), (144, 72.), (75, 75.), (240, 60.), (0, 60.), (1, 60.)] { assert_eq!(smooth(hz), want); } }
}

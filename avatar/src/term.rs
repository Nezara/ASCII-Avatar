//! Her in a terminal: the same grid of characters, sent as real text. Only the cells that changed are written.
use crate::{link::*, math::*, stage::*, stats::Stats};
use std::{io::Write, ptr::null_mut, sync::atomic::*, time::*};
use windows_sys::Win32::{Foundation::*, System::Console::*};

const TEXT: [char; 20] = [' ', '─', '│', '└', '─', '─', '┘', '┴', '│', '┌', '│', '├', '┐', '┬', '┤', '┼', '┼', '○', '●', '▯'];
static STOP: AtomicBool = AtomicBool::new(false);
unsafe extern "system" fn stop(_: u32) -> BOOL { STOP.store(true, Ordering::Relaxed); 1 }

type Cell = (char, [u8; 3]);
/// the escape codes that turn one screen into the next. Colours are rounded a little, so a flicker nobody can see costs nothing
fn paint(old: &mut [Cell], new: &[Cell], cols: usize, out: &mut String) {
    use std::fmt::Write; out.clear(); let (mut at, mut ink) = (usize::MAX, None);
    for (i, n) in new.iter().enumerate() { let o = &mut old[i]; if o == n || (o.0 == ' ' && n.0 == ' ') { continue; } if at != i || i % cols == 0 { let _ = write!(out, "\x1b[{};{}H", i / cols + 1, i % cols + 1); } if n.0 != ' ' && ink != Some(n.1) { let [r, g, b] = n.1; let _ = write!(out, "\x1b[38;2;{r};{g};{b}m"); ink = Some(n.1); } out.push(n.0); at = i + 1; *o = *n; }
}
/// one frame's grid, top row first, with her caption laid over the bottom
fn compose(px: &[u8], cols: usize, rows: usize, dis: f64, tick: f64, line: Option<&str>, to: &mut Vec<Cell>) {
    to.clear(); for y in (0..rows).rev() { for x in 0..cols { let i = (y * cols + x) * 4; let c = TEXT[(px[i + 3] % 32).min(19) as usize]; let r = ((x * 73 + y * 151 + (x * y) % 97) % 100) as f64 / 100.; let c = if dis > 0. && r < dis * 1.1 && (tick * 8. + r * 7.) % 1. > 0.12 { ' ' } else { c }; to.push((c, [0, 1, 2].map(|k| (px[i + k] as f64 * 1.25).min(255.) as u8 & 0xF0))); } }
    if let Some(s) = line { let mut l = vec![String::new()]; for w in s.split_whitespace() { let q = l.last_mut().unwrap(); if q.chars().count() + w.chars().count() + 5 > cols && !q.is_empty() { l.push(w.into()); } else { if !q.is_empty() { q.push(' '); } q.push_str(w); } } let n = l.len().min(rows); for (i, q) in l.iter().take(n).enumerate() { let q: Vec<char> = format!(" {q} ").chars().take(cols).collect(); let from = (rows - n + i) * cols + (cols - q.len()) / 2; for (j, c) in q.into_iter().enumerate() { to[from + j] = (c, [224, 240, 255]); } } }
}

pub fn run(demo: bool, plain: bool, stats: Option<String>, secs: f64, voice: bool) -> Result<(), String> {
    unsafe {
        let (o, i) = (GetStdHandle(STD_OUTPUT_HANDLE), GetStdHandle(STD_INPUT_HANDLE)); let (mut mo, mut mi) = (0, 0); if GetConsoleMode(o, &mut mo) == 0 { return Err("this mode needs a terminal window".into()); } let keys = GetConsoleMode(i, &mut mi) != 0; let cp = GetConsoleOutputCP(); SetConsoleOutputCP(65001); SetConsoleMode(o, mo | ENABLE_VIRTUAL_TERMINAL_PROCESSING | ENABLE_PROCESSED_OUTPUT); SetConsoleCtrlHandler(Some(stop), 1);
        let mut st = Stage::new(!plain)?; if voice { st.voice = Some(crate::voice::Voice::new()); st.aloud = true; } listen(); let mut link = Link::default(); if demo { st.demo(); } let mut stat = Stats::new(stats); let mut out = std::io::stdout().lock(); let _ = out.write_all(b"\x1b[?1049h\x1b[?25l\x1b[2J"); let (mut old, mut new, mut text, mut size, mut raw): (Vec<Cell>, Vec<Cell>, String, (usize, usize), Vec<u8>) = (vec![], vec![], String::new(), (0, 0), vec![]); let mut last = Instant::now(); let mut next = last;
        while !STOP.load(Ordering::Relaxed) && (secs <= 0. || st.t < secs) {
            pump(); for w in link.read() { st.stir(); match w { Word::Event(e) => st.event(&e), Word::Say(s) => st.say(&s, crate::mind::Tone::Plain), Word::Mood(m) => if let Some(m) = crate::mood(&m) { st.mood(m); }, Word::Voice(on) => { let on = on && voice; if on != st.aloud { st.aloud = on; st.show_voice(on); } } Word::Walk(_) | Word::Size(_) | Word::Res(_) => {} Word::Demo => st.demo(), Word::Quit => STOP.store(true, Ordering::Relaxed) } }
            if keys { let mut n = 0; while GetNumberOfConsoleInputEvents(i, &mut n) != 0 && n > 0 { let mut r: INPUT_RECORD = std::mem::zeroed(); if ReadConsoleInputW(i, &mut r, 1, &mut n) == 0 { break; } if r.EventType == KEY_EVENT as u16 { let k = r.Event.KeyEvent; if k.bKeyDown != 0 && (k.wVirtualKeyCode == 0x1B || k.wVirtualKeyCode == 0x51) { STOP.store(true, Ordering::Relaxed); } } } }
            let mut b: CONSOLE_SCREEN_BUFFER_INFO = std::mem::zeroed(); GetConsoleScreenBufferInfo(o, &mut b); let now_size = ((b.srWindow.Right - b.srWindow.Left + 1).clamp(20, 400) as usize, (b.srWindow.Bottom - b.srWindow.Top + 1).clamp(8, 200) as usize);
            if now_size != size { size = now_size; let (c, r) = (size.0 as i32, size.1 as i32); st.av.size(c, r * 2, c, r); old = vec![('\0', [0; 3]); size.0 * size.1]; let _ = out.write_all(b"\x1b[2J"); }      // a terminal cell is twice as tall as it is wide
            let now = Instant::now(); let dt = (now - last).as_secs_f64().min(0.12); last = now; st.frame(dt, false); let drawn = Instant::now(); let mut ready = false; st.av.read(false, |p| { raw.clear(); raw.extend_from_slice(p); ready = true; });
            if ready { let s = st.line.as_ref().filter(|l| st.t < l.until).map(|l| l.text.as_str()); compose(&raw, size.0, size.1, clamp(st.mind.dis, 0., 1.), st.t, s, &mut new); paint(&mut old, &new, size.0, &mut text); if !text.is_empty() { let _ = out.write_all(text.as_bytes()); let _ = out.flush(); } }
            stat.frame(st.t, dt, (drawn - now).as_secs_f64(), drawn.elapsed().as_secs_f64(), &st); stat.bytes += text.len();
            next += Duration::from_secs_f64(1. / st.rate(24.)); let t = Instant::now(); if next > t { std::thread::sleep(next - t); } else { next = t; }
        }
        let _ = out.write_all(b"\x1b[0m\x1b[?25h\x1b[?1049l"); let _ = out.flush(); SetConsoleMode(o, mo); SetConsoleOutputCP(cp); let _ = null_mut::<u8>(); Ok(())
    }
}

/// one frame as plain text, for a look without a terminal
pub fn still(cols: usize, rows: usize, m: crate::mind::Mood) -> Result<String, String> { let mut st = Stage::new(false)?; st.mood(m); st.av.size(cols as i32, rows as i32 * 2, cols as i32, rows as i32); let mut raw = vec![]; for _ in 0..90 { st.frame(1. / 24., false); st.av.read(false, |p| raw = p.to_vec()); } let mut c = vec![]; compose(&raw, cols, rows, 0., 0., None, &mut c); Ok(c.chunks(cols).map(|r| r.iter().map(|q| q.0).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_changes_are_written() { let a: Vec<Cell> = vec![('─', [16, 32, 48]); 40]; let mut old = vec![('\0', [0; 3]); 40]; let mut s = String::new(); paint(&mut old, &a, 10, &mut s); assert_eq!(s.matches('─').count(), 40); paint(&mut old, &a, 10, &mut s); assert!(s.is_empty()); let mut b = a.clone(); b[13].0 = '●'; paint(&mut old, &b, 10, &mut s); assert_eq!(s, "\x1b[2;4H\x1b[38;2;16;32;48m●"); }
    #[test]
    fn captions_fit() { let px = vec![0u8; 24 * 8 * 4]; let mut c = vec![]; compose(&px, 24, 8, 0., 0., Some("I'll check the files, fix the layout, then run the tests."), &mut c); assert_eq!(c.len(), 24 * 8); let t: String = c.iter().map(|q| q.0).collect(); assert!(t.contains("tests.")); }
}

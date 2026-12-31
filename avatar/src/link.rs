//! How Claude's events reach her. Nothing leaves this PC: one process hands a line of text to another window of the same user.
//! `avatar link` is started once per Claude session, reads events from its input, and says goodbye for the session when that input closes.
use crate::{director::Event, gl::wide};
use std::{cell::RefCell, collections::HashMap, io::BufRead, ptr::null_mut, time::Instant};
use windows_sys::Win32::{Foundation::*, System::{DataExchange::COPYDATASTRUCT, LibraryLoader::GetModuleHandleW, Threading::*}, UI::WindowsAndMessaging::*};

pub const CLASS: &str = "AsciiAvatarWindow"; pub const WIDGET: &str = "ASCII avatar"; const TERM: &str = "ASCII avatar terminal"; const MAGIC: usize = 0x4156_5441;
thread_local! { static IN: RefCell<Vec<String>> = const { RefCell::new(vec![]) }; }

fn windows() -> Vec<HWND> { let c = wide(CLASS); let mut v = vec![]; let mut w = null_mut(); loop { w = unsafe { FindWindowExW(null_mut(), w, c.as_ptr(), null_mut()) }; if w.is_null() { return v; } v.push(w); } }
pub fn widget_running() -> bool { unsafe { !FindWindowW(wide(CLASS).as_ptr(), wide(WIDGET).as_ptr()).is_null() } }
/// hands one line to every avatar on screen; returns how many took it
pub fn post(line: &str) -> usize { let d = COPYDATASTRUCT { dwData: MAGIC, cbData: line.len() as u32, lpData: line.as_ptr() as *mut _ }; windows().into_iter().filter(|w| unsafe { let mut r = 0; SendMessageTimeoutW(*w, WM_COPYDATA, 0, &d as *const _ as LPARAM, SMTO_ABORTIFHUNG, 300, &mut r) != 0 }).count() }
/// call from a window procedure on WM_COPYDATA
pub fn take(l: LPARAM) -> LRESULT { let d = unsafe { &*(l as *const COPYDATASTRUCT) }; if d.dwData != MAGIC || d.cbData > 65536 || d.lpData.is_null() { return 0; } let b = unsafe { std::slice::from_raw_parts(d.lpData as *const u8, d.cbData as usize) }; IN.with(|q| q.borrow_mut().push(String::from_utf8_lossy(b).into_owned())); 1 }

pub enum Word { Event(Event), Say(String), Mood(String), Voice(bool), Size(f64), Res(f64), Walk(Option<f64>), Demo, Quit }
/// who is connected, and whose events count: the session that was prompted last. Of the others she hears only that they need someone, finished or failed
#[derive(Default)] pub struct Link { live: Vec<u32>, lead: u32, pub met: bool, checked: f64, began: HashMap<u32, Instant> }
impl Link {
    pub fn read(&mut self) -> Vec<Word> { IN.with(|q| std::mem::take(&mut *q.borrow_mut())).iter().filter_map(|l| self.word(l)).collect() }
    fn word(&mut self, l: &str) -> Option<Word> {
        let (id, rest) = l.split_once('\t')?; let id: u32 = id.parse().ok()?; let (w, text) = rest.split_once('\t').unwrap_or((rest, ""));
        match w {
            "hello" => { if !self.live.contains(&id) { self.live.push(id); } self.met = true; None } "bye" => { self.live.retain(|x| *x != id); self.began.remove(&id); if id == self.lead { Some(Word::Event(Event::new(crate::director::Kind::Halt, "", ""))) } else { None } }
            "say" => Some(Word::Say(text.into())), "mood" => Some(Word::Mood(text.into())), "voice" => Some(Word::Voice(text != "off")), "size" => text.parse().ok().map(Word::Size), "resolution" => text.parse().ok().map(Word::Res), "walk" => Some(Word::Walk(match text { "left" => Some(-400.), "right" => Some(400.), _ => text.parse().ok() })), "demo" => Some(Word::Demo), "quit" => Some(Word::Quit),
            _ => { let mut e = Event::parse(rest)?; e.text = e.text.replace('\u{2028}', "\n"); use crate::director::Kind::*; if !self.live.contains(&id) { self.live.push(id); self.met = true; }      // open since before she was: it won't say hello again
                if e.kind == Prompt { self.began.insert(id, Instant::now()); } if e.kind == Prompt || !self.live.contains(&self.lead) { self.lead = id; } let end = matches!(e.kind, Stop | GaveUp | Halt); let long = !end || self.began.remove(&id).is_none_or(|t| t.elapsed().as_secs_f64() >= crate::director::QUICK);
                if id == self.lead || e.kind == Needs { return Some(Word::Event(e)); } match e.kind { Stop if long => Some(Word::Event(Event::new(OtherDone, "", ""))), GaveUp => Some(Word::Event(Event::new(OtherFailed, "", ""))), _ => None } }
        }
    }
    /// true once every session she knew has gone, even ones that ended without a goodbye
    pub fn alone(&mut self, t: f64) -> bool { if t - self.checked > 3. { self.checked = t; self.live.retain(|p| unsafe { let h = OpenProcess(PROCESS_SYNCHRONIZE, 0, *p); if h.is_null() { false } else { let r = WaitForSingleObject(h, 0); CloseHandle(h); r != WAIT_OBJECT_0 } }); } self.met && self.live.is_empty() }
}

unsafe extern "system" fn ear(w: HWND, m: u32, a: WPARAM, l: LPARAM) -> LRESULT { if m == WM_COPYDATA { take(l) } else { DefWindowProcW(w, m, a, l) } }
/// an invisible window that only listens, for the terminal
pub fn listen() { unsafe { let hi = GetModuleHandleW(null_mut()); let c = wide(CLASS); RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(ear), hInstance: hi, lpszClassName: c.as_ptr(), ..std::mem::zeroed() }); CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, c.as_ptr(), wide(TERM).as_ptr(), WS_POPUP, 0, 0, 0, 0, null_mut(), null_mut(), hi, null_mut()); } }
pub fn pump() { unsafe { let mut m: MSG = std::mem::zeroed(); while PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE) != 0 { TranslateMessage(&m); DispatchMessageW(&m); } } }

fn child(what: &str, more: u32) -> std::io::Result<std::process::Child> { use std::{os::windows::process::CommandExt, process::*}; let me = std::env::current_exe()?; let go = |f: u32| Command::new(&me).arg(what).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).creation_flags(CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP | f).spawn(); go(more).or_else(|_| go(0)) }
/// opened with a double click, not from a terminal: the console window is this program's own
pub fn alone() -> bool { let mut l = [0u32; 2]; unsafe { windows_sys::Win32::System::Console::GetConsoleProcessList(l.as_mut_ptr(), 2) == 1 } }
/// the step in between: starts the widget and leaves, so she belongs to no session and one session's end does not take her from another
pub fn hatch() { let _ = child("widget", CREATE_BREAKAWAY_FROM_JOB); }
/// starts the widget, if there is none, and waits until it can hear
pub fn wake() { if widget_running() { return; } if let Ok(mut c) = child("hatch", CREATE_BREAKAWAY_FROM_JOB) { let _ = c.wait(); { for _ in 0..100 { std::thread::sleep(std::time::Duration::from_millis(50)); if widget_running() { return; } } } } }
/// events in, one a line, until the session that started this ends. start: bring the widget up too
pub fn run(start: bool) {
    let id = std::process::id(); if start { wake(); } post(&format!("{id}\thello"));
    for l in std::io::stdin().lock().split(b'\n') { let Ok(l) = l else { break }; let l = String::from_utf8_lossy(&l); let l = l.trim_end_matches('\r'); if l.is_empty() { continue; } if l == "show" { wake(); post(&format!("{id}\thello")); } else { post(&format!("{id}\t{l}")); } }
    post(&format!("{id}\tbye"));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn follows_the_session_prompted_last() {
        let mut l = Link::default(); for s in ["1\thello", "2\thello"] { assert!(l.word(s).is_none()); } assert!(matches!(l.word("1\tPrompt\t\t"), Some(Word::Event(_)))); assert!(l.word("2\tTool\tRead a\t").is_none()); assert!(l.word("2\tNeeds\t\t").is_some());
        l.word("2\tPrompt\t\t"); assert!(l.word("1\tTool\tRead a\t").is_none()); assert!(l.word("2\tTool\tRead a\t").is_some()); l.word("2\tbye"); assert!(l.word("1\tTool\tRead a\t").is_some()); assert!(!l.live.is_empty()); assert!(l.word("rubbish").is_none());
    }
    #[test]
    fn hears_how_the_others_ended() {
        use crate::director::Kind::*; let mut l = Link::default(); let mut kind = |s: &str, long: bool| { if long { l.began.clear(); } match l.word(s) { Some(Word::Event(e)) => Some(e.kind), _ => None } }; for s in ["1\thello", "2\thello", "1\tPrompt\t\t", "2\tPrompt\t\t"] { kind(s, false); }
        for s in ["1\tTool\tRead a\t", "1\tFail\tRead a\t", "1\tText\t\tHello.", "1\tPlan\t\tHello.", "1\tHalt\t\t"] { assert_eq!(kind(s, true), None, "{s}"); }
        assert_eq!(kind("1\tStop\t\t", true), Some(OtherDone)); assert_eq!(kind("1\tGaveUp\t\t", true), Some(OtherFailed)); assert_eq!(kind("2\tStop\t\t", true), Some(Stop));
        kind("1\tPrompt\t\t", false); kind("2\tPrompt\t\t", false); assert_eq!(kind("1\tStop\t\t", false), None);      // a quick answer is not news
        let mut l = Link::default(); assert!(l.word("7\tPrompt\t\t").is_some()); assert!(l.word("8\tTool\tRead a\t").is_none()); assert!(matches!(l.word("8\tStop\t\t"), Some(Word::Event(e)) if e.kind == OtherDone));      // neither said hello to her
    }
}

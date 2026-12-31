//! What she costs, measured from the inside. Only runs when asked for with --stats <file>.
use crate::stage::Stage;
use std::io::Write;
use windows_sys::Win32::{Foundation::FILETIME, System::{ProcessStatus::*, Threading::*}};

pub struct Stats { file: Option<std::fs::File>, from: f64, n: usize, draw: f64, show: f64, worst: f64, cpu: f64, pub bytes: usize }
fn cpu_seconds() -> f64 { unsafe { let mut t: [FILETIME; 4] = std::mem::zeroed(); let [a, b, c, d] = &mut t; GetProcessTimes(GetCurrentProcess(), a, b, c, d); [t[2], t[3]].iter().map(|f| ((f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64) as f64 / 1e7).sum() } }
impl Stats {
    pub fn new(path: Option<String>) -> Stats { let mut file = path.and_then(|p| std::fs::File::create(p).ok()); if let Some(f) = &mut file { let _ = writeln!(f, "second,frames_per_s,draw_ms,show_ms,worst_ms,cpu_percent_of_one_core,ram_mb,private_mb,kb_per_s,mood,dome"); } Stats { file, from: 0., n: 0, draw: 0., show: 0., worst: 0., cpu: cpu_seconds(), bytes: 0 } }
    pub fn frame(&mut self, t: f64, _dt: f64, draw: f64, show: f64, st: &Stage) {
        let Some(f) = &mut self.file else { return }; self.n += 1; self.draw += draw; self.show += show; self.worst = self.worst.max(draw + show); let d = t - self.from; if d < 2. { return; }
        let c = cpu_seconds(); let mut m: PROCESS_MEMORY_COUNTERS_EX = unsafe { std::mem::zeroed() }; unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut m as *mut _ as _, std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32); } let k = 1000. / self.n as f64;
        let _ = writeln!(f, "{:.1},{:.1},{:.2},{:.2},{:.1},{:.1},{:.0},{:.0},{:.0},{:?},{}", t, self.n as f64 / d, self.draw * k, self.show * k, self.worst * 1000., (c - self.cpu) / d * 100., m.WorkingSetSize as f64 / 1048576., m.PrivateUsage as f64 / 1048576., self.bytes as f64 / d / 1024., st.mind.name, st.dome.showing() as u8);
        let file = self.file.take(); *self = Stats { file, from: t, n: 0, draw: 0., show: 0., worst: 0., cpu: c, bytes: 0 };
    }
}

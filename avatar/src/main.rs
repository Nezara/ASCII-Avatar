//! A live ASCII avatar for Claude Code. One small program: a desktop widget, a terminal view, and the link that feeds them.
mod behind; mod body; mod director; mod dome; mod gait; mod gl; mod hair; mod ink; mod link; mod math; mod mind; mod net; mod re; mod sounds; mod stage; mod stats; mod term; mod voice; mod widget; mod words;

const HELP: &str = "avatar widget            her on the desktop, see-through and always on top
avatar term              her in this terminal (q or Esc to leave)
avatar link [--start]    reads events from its input and passes them to her; --start brings the widget up too
avatar say <words>       a line for her to say
avatar mood <name>       idle, thinking, coding, talking, error, blocked or done
avatar voice on|off      out loud, or captions only
avatar size <0.5-2.5>    how big she is, 1 being 300 by 400
avatar resolution <0-100>   how fine her characters are
avatar look              prints both
avatar walk [left|right|<pixels>]   a stroll across the screen
avatar demo              about 40 seconds of a busy job, for whichever is running
avatar quit              sends her away
avatar text [mood] [columns] [rows]   one frame as plain text
avatar snap <file.bmp> [mood|busy] [seconds] [--under] [--light]   one frame as a picture
avatar film <folder> <across|towards|mute|busy> <from> <to> [size] [--ink] [--light]   how she moves, 25 pictures a second; --ink in characters, as she looks on the desktop
avatar wav <file.wav> <words>          her voice into a sound file
widget and term also take --demo, --plain (no entrance) and --stats <file.csv>; widget --deaf ignores what Claude does; term is silent unless --voice";

pub fn mood(s: &str) -> Option<mind::Mood> { use mind::Mood::*; [Idle, Thinking, Coding, Talking, Error, Blocked, Done].into_iter().find(|m| format!("{m:?}").eq_ignore_ascii_case(s.trim())) }

/// a bottom-up BGRA picture as a .bmp over a flat colour, for looking at a frame by eye
fn bmp(path: &str, w: i32, h: i32, px: &[u8], back: [f32; 3]) -> std::io::Result<()> {
    let mut o = vec![]; o.extend(b"BM"); o.extend((54 + w * h * 4).to_le_bytes()); o.extend([0; 4]); o.extend(54i32.to_le_bytes()); o.extend(40i32.to_le_bytes()); o.extend(w.to_le_bytes()); o.extend(h.to_le_bytes()); o.extend(1i16.to_le_bytes()); o.extend(32i16.to_le_bytes()); o.extend([0; 24]);
    for p in px.chunks_exact(4) { let a = 1. - p[3] as f32 / 255.; for k in 0..3 { o.push((p[k] as f32 + back[k] * a).min(255.) as u8); } o.push(255); } std::fs::write(path, o)
}
fn snap(a: &[String]) -> Result<(), String> {
    let path = a.first().ok_or("snap needs a file name")?; let mut st = stage::Stage::new(false)?; let m = a.get(1).map_or("idle", String::as_str); let secs: f64 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(4.); let (w, h) = (600, 800); st.av.size(w, h, 200, 200); st.av.backing = 0.62; st.dome.scale = 2.; if a.iter().any(|x| x == "--light") { st.dome.contrast.see(&[Some(240); behind::PARTS]); } if m == "busy" { st.demo(); } else if m == "walk" { st.mood(mind::Mood::Idle); } else { st.mood(mood(m).ok_or("no such mood")?); }
    let mut px = vec![]; while st.t < secs { if m == "walk" && st.t < 1.5 { st.mind.stroll(if a.iter().any(|x| x == "--left") { -350. } else { 350. }); } st.frame(1. / 24., true); st.av.read(true, |b| px = b.to_vec()); } if let Some(l) = &st.line { ink::Caption::new(&l.text, w - 32, 2.).over(&mut px, w, h, 12, 1.); } let back = if a.iter().any(|x| x == "--light") { [240.; 3] } else { [30., 20., 12.] }; let e = st.av.g.GetError(); println!("{:?}, dome {}, unset {:?}, graphics error {e:#x}", st.mind.name, st.dome.showing(), st.av.missing());
    if a.iter().any(|x| x == "--under") { let (w, h, p) = st.av.scene_pixels(); bmp(path, w, h, &p, [0.; 3]) } else { bmp(path, w, h, &px, back) }.map_err(|e| e.to_string())
}
/// a run of frames for looking at how she moves: <folder> <across|towards|mute|busy> <from> <to> seconds, 25 a second
fn film(a: &[String]) -> Result<(), String> {
    let n = |i: usize| a[i].parse::<f64>().unwrap(); let mut st = stage::Stage::new(a[1] == "towards")?; let ink = a.iter().any(|x| x == "--ink"); let mut inked = vec![]; let big = a.get(4).and_then(|x| x.parse::<i32>().ok()).unwrap_or(1); let cells = if ink { 100 } else { 150 * big }; st.av.size(300 * big, 400 * big, cells, cells); let (mut k, mut log) = (0, String::new()); if a[1] != "towards" { st.mood(mind::Mood::Idle); } let mut sign = (a[1] == "mute").then_some(false); if ink { st.av.backing = 0.62; st.dome.scale = big as f64; } if a[1] == "busy" { st.demo(); } if a.iter().any(|x| x == "--light") { st.dome.contrast.see(&[Some(240); behind::PARTS]); } let back = if a.iter().any(|x| x == "--light") { [240.; 3] } else if ink { [30., 20., 12.] } else { [0.; 3] };
    while st.t < n(3) { if a[1] == "across" && st.t < 1.5 { st.mind.stroll(2000.); } if a[1] == "across" { st.mind.glance = 5.; } let shown = st.t >= n(2); if st.t >= n(2) + 0.6 { if let Some(on) = sign.take() { st.show_voice(on); } } st.frame(1. / 25., shown || ink); if ink { st.av.read(true, |b| inked = b.to_vec()); } if shown { let (w, h, p) = if ink { (300 * big, 400 * big, inked.clone()) } else { st.av.scene_pixels() }; bmp(&format!("{}/{k:03}.bmp", a[0]), w, h, &p, back).map_err(|e| e.to_string())?; log += &format!("{:.2} {:.2}\n", st.mind.went, st.mind.half_height()); k += 1; } } std::fs::write(format!("{}/went.txt", a[0]), log).map_err(|e| e.to_string())
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let has = |f: &str| a.iter().any(|x| x == f); let after = |f: &str| a.iter().position(|x| x == f).and_then(|i| a.get(i + 1)).cloned(); let me = std::process::id(); let send = |l: String| if link::post(&format!("{me}\t{l}")) == 0 { Err("she isn't on screen: start 'avatar widget' or 'avatar term' first".to_string()) } else { Ok(()) };
    let r = match a.first().map(String::as_str) {
        Some("widget") => widget::run(has("--demo"), has("--plain"), has("--deaf"), after("--stats")), Some("term") => term::run(has("--demo"), has("--plain"), after("--stats"), after("--seconds").and_then(|s| s.parse().ok()).unwrap_or(0.), has("--voice")), Some("link") => { link::run(has("--start")); Ok(()) }
        Some("hatch") => { link::hatch(); Ok(()) } Some("say") => send(format!("say\t{}", a[1..].join(" "))), Some("mood") => send(format!("mood\t{}", a.get(1).map_or("idle", String::as_str))), Some("voice") => send(format!("voice\t{}", a.get(1).map_or("on", String::as_str))), Some(w @ ("size" | "resolution" | "walk")) => send(format!("{w}\t{}", a.get(1).map_or("", String::as_str))), Some("look") => { println!("{}", widget::look()); Ok(()) } Some("demo") => send("demo".into()), Some("quit") => send("quit".into()),
        Some("text") => { let n = |i: usize, d: usize| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d); term::still(n(2, 100), n(3, 50), a.get(1).and_then(|m| mood(m)).unwrap_or(mind::Mood::Idle)).map(|s| println!("{s}")) }
        Some("snap") => snap(&a[1..]), Some("film") => film(&a[1..]), Some("wav") => voice::wav(a.get(1).map_or("her.wav", String::as_str), &a[2.min(a.len())..].join(" ")).map(|s| println!("{s}")),
        Some("sounds") => (|| { let h = voice::Her::new()?; let f = std::fs::read_to_string(a.get(1).ok_or("which file?")?).map_err(|e| e.to_string())?; for l in f.lines() { for p in words::pieces(l) { println!("{p}\t{}", h.sounds.of(&p)); } } Ok(()) })(), None if link::alone() => { link::wake(); Ok(()) } _ => { println!("{HELP}"); Ok(()) }
    };
    if let Err(e) = r { eprintln!("avatar: {e}"); std::process::exit(1); }
}

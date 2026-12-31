//! Turns a recorded walk (.bvh) into one clean cycle that fits her body.
//!   fit info <file.bvh>                 what is in it
//!   fit walk <file.bvh> <out.txt>       finds the straight, steady strides, averages them, fits them to her
#[allow(dead_code)] #[path = "../../src/math.rs"] mod math;
use math::*;
use std::f64::consts::{PI, TAU};

const N: usize = 48;      // moments in one cycle (two steps)

/* ---- the recording ---- */
#[derive(Clone, Copy, PartialEq, Debug)] enum Ch { Px, Py, Pz, Rx, Ry, Rz }
struct Joint { name: String, parent: usize, off: V3, ch: Vec<Ch> }
struct Bvh { j: Vec<Joint>, dt: f64, frames: Vec<Vec<f64>> }
impl Bvh {
    fn read(path: &str) -> Bvh {
        let t = std::fs::read_to_string(path).expect("can't read the recording"); let (head, motion) = t.split_once("MOTION").expect("not a .bvh"); let mut j: Vec<Joint> = vec![]; let mut stack: Vec<usize> = vec![]; let mut last = usize::MAX; let mut w = head.split_whitespace();
        while let Some(k) = w.next() {
            match k {
                "ROOT" | "JOINT" => { let name = w.next().unwrap().rsplit(':').next().unwrap().to_string(); j.push(Joint { name, parent: stack.last().copied().unwrap_or(usize::MAX), off: V3::default(), ch: vec![] }); last = j.len() - 1; }
                "End" => { w.next(); let name = format!("{}End", j[*stack.last().unwrap()].name); j.push(Joint { name, parent: *stack.last().unwrap(), off: V3::default(), ch: vec![] }); last = j.len() - 1; }
                "{" => stack.push(last), "}" => { stack.pop(); }
                "OFFSET" => { let mut f = || w.next().unwrap().parse::<f64>().unwrap(); j[last].off = v3(f(), f(), f()); }
                "CHANNELS" => { let n: usize = w.next().unwrap().parse().unwrap(); for _ in 0..n { j[last].ch.push(match w.next().unwrap() { "Xposition" => Ch::Px, "Yposition" => Ch::Py, "Zposition" => Ch::Pz, "Xrotation" => Ch::Rx, "Yrotation" => Ch::Ry, "Zrotation" => Ch::Rz, c => panic!("channel {c}") }); } }
                _ => {}
            }
        }
        let mut l = motion.lines().filter(|l| !l.trim().is_empty()); let after = |s: &str| s.split(':').nth(1).unwrap().trim().parse::<f64>().unwrap(); let _ = l.next().map(after); let dt = l.next().map(after).unwrap(); Bvh { j, dt, frames: l.map(|l| l.split_whitespace().map(|v| v.parse().unwrap()).collect()).collect() }
    }
    /// where every joint is and how it is turned, against its stance of reference
    fn pose(&self, f: usize) -> Vec<M4> {
        let v = &self.frames[f]; let mut k = 0; let mut out: Vec<M4> = Vec::with_capacity(self.j.len());
        for q in &self.j {
            let mut p = q.off; let mut r = M4::id(); let mut own = [None; 3];
            for c in &q.ch { let x = v[k]; k += 1; let a = x.to_radians(); match c { Ch::Px => own[0] = Some(x), Ch::Py => own[1] = Some(x), Ch::Pz => own[2] = Some(x), Ch::Rx => r = r.mul(&M4::euler(a, 0., 0.)), Ch::Ry => r = r.mul(&M4::euler(0., a, 0.)), Ch::Rz => r = r.mul(&M4::euler(0., 0., a)) } }
            if let [Some(x), Some(y), Some(z)] = own { p = v3(x, y, z); } let m = r.at(p); out.push(if q.parent == usize::MAX { m } else { out[q.parent].mul(&m) });
        }
        out
    }
    fn rest(&self) -> Vec<V3> { let mut o: Vec<V3> = vec![]; for q in &self.j { o.push(if q.parent == usize::MAX { V3::default() } else { o[q.parent] + q.off }); } o }
    fn id(&self, n: &str) -> usize { self.j.iter().position(|q| q.name.eq_ignore_ascii_case(n)).unwrap_or_else(|| panic!("no joint called {n}: there are {}", self.j.iter().map(|q| q.name.as_str()).collect::<Vec<_>>().join(", "))) }
}

/* ---- her ---- */
fn her() -> Vec<V3> { [[0.0, -61.5, -8.1], [0.0, -48.3, -9.0], [0.0, -36.2, -9.0], [-16.0, -22.1, -10.1], [-18.0, -50.1, -9.9], [-21.3, -75.2, -8.0], [16.0, -22.1, -10.1], [18.0, -50.1, -9.9], [21.3, -75.2, -8.0], [-9.4, -70.8, -7.0], [-10.8, -115.1, -6.1], [-11.3, -160.1, -7.5], [9.4, -70.8, -7.0], [10.8, -115.1, -6.1], [11.3, -160.1, -7.5], [-11.3, -166.5, 6.5], [11.3, -166.5, 6.5]].iter().map(|q| v3(q[0], q[1], q[2])).collect() }
const FLOOR: f64 = -168.199; const HEEL: f64 = -4.4; const SETTLE: f64 = 0.3; const SPARE: f64 = 0.4;      // SETTLE: how much lower her hips ride than the walker's, so her knees never lock. SPARE: what each leg keeps in hand; cm

/// the smallest turn that takes one direction to another
fn swing(a: V3, b: V3) -> M4 { let (a, b) = (a.norm(), b.norm()); let v = a.cross(b); let c = a.dot(b); if c < -0.9999 { return M4::euler(0., 0., PI); } let k = 1. / (1. + c); M4([v.x * v.x * k + c, v.y * v.x * k + v.z, v.z * v.x * k - v.y, 0., v.x * v.y * k - v.z, v.y * v.y * k + c, v.z * v.y * k + v.x, 0., v.x * v.z * k + v.y, v.y * v.z * k - v.x, v.z * v.z * k + c, 0., 0., 0., 0., 1.]) }
/// angles that give this turn back: applied Y, then X, then Z
fn angles(m: &M4) -> V3 { let e = &m.0; let x = (-e[9]).clamp(-1., 1.).asin(); v3(x, e[8].atan2(e[10]), e[1].atan2(e[5])) }
fn turn_only(m: &M4) -> M4 { m.at(V3::default()) }
fn inv(m: &M4) -> M4 { turn_only(m).transpose() }

/* ---- strides ---- */
struct Stride { a: usize, b: usize, speed: f64, bend: f64, len: f64, secs: f64 }
fn flat(v: V3) -> V3 { v3(v.x, 0., v.z) }

/// one moment of the walk, in the walker's own frame: forward is +z, the path runs through the middle
#[derive(Clone)] struct Moment { p: Vec<V3>, x: Vec<V3>, z: Vec<V3> }

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let b = Bvh::read(&a[1]); let n = b.frames.len(); let rest = b.rest(); let low = rest.iter().map(|p| p.y).fold(f64::MAX, f64::min);
    println!("{}: {n} frames at {:.0} a second, {:.0} s", a[1].rsplit(['\\', '/']).next().unwrap(), 1. / b.dt, n as f64 * b.dt);
    if a[0] == "info" { for (i, q) in b.j.iter().enumerate() { let p = rest[i]; println!("{i:2} {:<16} under {:<14} at {:7.1} {:7.1} {:7.1}  {:?}", q.name, if q.parent == usize::MAX { "-" } else { &b.j[q.parent].name }, p.x, p.y - low, p.z, q.ch); } return; }

    let [hips, waist, ribs] = [b.id("Hips"), b.id("Chest"), b.id("Chest4")]; let side = |s: &str, k: &str| b.id(&format!("{s}{k}")); let s2 = ["Right", "Left"];
    let hip = s2.map(|s| side(s, "Hip")); let knee = s2.map(|s| side(s, "Knee")); let ankle = s2.map(|s| side(s, "Ankle")); let toe = s2.map(|s| side(s, "Toe")); let shoulder = s2.map(|s| side(s, "Shoulder")); let elbow = s2.map(|s| side(s, "Elbow")); let wrist = s2.map(|s| side(s, "Wrist"));
    let all: Vec<Vec<M4>> = (0..n).map(|f| b.pose(f)).collect(); let at = |f: usize, i: usize| all[f][i].pos();

    // the way she faces as she goes: where the hips went over about a second
    let half = (0.5 / b.dt) as usize; let head = |f: usize| flat(at((f + half).min(n - 1), hips) - at(f.saturating_sub(half), hips)); let reach: Vec<f64> = (0..n).map(|f| { let d = head(f); if d.len() < 1e-6 { 0. } else { (at(f, ankle[0]) - at(f, hips)).dot(d.norm()) } }).collect();
    let w = (0.25 / b.dt) as usize; let strikes: Vec<usize> = (w..n - w).filter(|&f| reach[f] > 5. && (f - w..=f + w).all(|g| reach[g] <= reach[f]) && (f - w..f).all(|g| reach[g] < reach[f])).collect();
    let mut st: Vec<Stride> = strikes.windows(2).filter(|q| { let s = (q[1] - q[0]) as f64 * b.dt; s > 0.7 && s < 1.7 }).map(|q| { let (d0, d1) = (head(q[0]).norm(), head(q[1]).norm()); let len = flat(at(q[1], hips) - at(q[0], hips)).len(); let secs = (q[1] - q[0]) as f64 * b.dt; Stride { a: q[0], b: q[1], speed: len / secs, bend: d0.dot(d1).clamp(-1., 1.).acos().to_degrees(), len, secs } }).collect();
    println!("{} strides found", st.len()); st.retain(|s| s.bend < 16. && s.speed > 40.); let mid = |mut v: Vec<f64>| { v.sort_by(|a, b| a.total_cmp(b)); v[v.len() / 2] }; if st.is_empty() { println!("no straight strides"); return; }
    let (ms, ml) = (mid(st.iter().map(|s| s.secs).collect()), mid(st.iter().map(|s| s.len).collect())); println!("{} straight ones; the middle one takes {ms:.2} s and covers {ml:.0} cm ({:.0} cm/s)", st.len(), ml / ms); st.retain(|s| (s.secs / ms - 1.).abs() < 0.08 && (s.len / ml - 1.).abs() < 0.10); println!("{} steady ones used", st.len());

    // every stride on the same clock and the same path, then the middle of them
    let joints = [hips, waist, ribs, hip[0], hip[1], knee[0], knee[1], ankle[0], ankle[1], toe[0], toe[1], shoulder[0], shoulder[1], elbow[0], elbow[1], wrist[0], wrist[1]];
    let clips: Vec<Vec<Moment>> = st.iter().map(|s| {
        let d = flat(at(s.b, hips) - at(s.a, hips)).norm(); let to = M4::euler(0., -d.x.atan2(d.z), 0.); let (h0, h1) = (to.dir(head(s.a).norm()), to.dir(head(s.b).norm())); let (h0, h1) = (h0.x.atan2(h0.z), h1.x.atan2(h1.z)); let mid_turn = (h0 + h1) * 0.5; let _ = mid_turn; let turned = |f: usize, i: usize| (to.dir(at(f, i)), to.dir(all[f][i].dir(v3(1., 0., 0.))), to.dir(all[f][i].dir(v3(0., 0., 1.))));
        // the path: the hips' mean place, moving at an even pace
        let k = s.b - s.a; let mean = (s.a..s.b).map(|f| to.dir(at(f, hips))).fold(V3::default(), |a, b| a + b) * (1. / k as f64); let (z0, z1) = (to.dir(at(s.a, hips)).z, to.dir(at(s.b, hips)).z); let drift = (0..k).map(|i| to.dir(at(s.a + i, hips)).z - lerp(z0, z1, i as f64 / k as f64)).sum::<f64>() / k as f64; let _ = mean; let side_mean = { let (x0, x1) = (to.dir(at(s.a, hips)).x, to.dir(at(s.b, hips)).x); (0..k).map(|i| { let q = i as f64 / k as f64; to.dir(at(s.a + i, hips)).x - lerp(x0, x1, q) - (h1 - h0) * 0.5 * (z1 - z0) * (q * q - q) }).sum::<f64>() / k as f64 };
        (0..N).map(|i| { let t = i as f64 / N as f64 * k as f64; let f = s.a + t as usize; let u = t.fract(); let q = t / k as f64; let back = M4::euler(0., -lerp(h0, h1, q), 0.); let (x0, x1) = (to.dir(at(s.a, hips)).x, to.dir(at(s.b, hips)).x); let bow = (h1 - h0) * 0.5 * (z1 - z0) * (q * q - q); let path = v3(lerp(x0, x1, q) + bow + side_mean, 0., lerp(z0, z1, q) + drift); let mut m = Moment { p: vec![], x: vec![], z: vec![] }; for &q in &joints { let (a, c) = (turned(f, q), turned((f + 1).min(n - 1), q)); m.p.push(back.dir(a.0 + (c.0 - a.0) * u - path)); m.x.push(back.dir(a.1 + (c.1 - a.1) * u).norm()); m.z.push(back.dir(a.2 + (c.2 - a.2) * u).norm()); } m }).collect()
    }).collect();
    let middle = |v: Vec<V3>| { let f = |g: fn(&V3) -> f64| { let mut q: Vec<f64> = v.iter().map(g).collect(); q.sort_by(|a, b| a.total_cmp(b)); let c = q.len() / 4; let s = &q[c..q.len() - c]; s.iter().sum::<f64>() / s.len() as f64 }; v3(f(|q| q.x), f(|q| q.y), f(|q| q.z)) };
    let mut cyc: Vec<Moment> = (0..N).map(|i| Moment { p: (0..joints.len()).map(|q| middle(clips.iter().map(|c| c[i].p[q]).collect())).collect(), x: (0..joints.len()).map(|q| middle(clips.iter().map(|c| c[i].x[q]).collect())).collect(), z: (0..joints.len()).map(|q| middle(clips.iter().map(|c| c[i].z[q]).collect())).collect() }).collect();
    // nobody walks quite straight or quite evenly: half of the picture is the other half in a mirror, half a cycle on
    { let pair = [0, 1, 2, 4, 3, 6, 5, 8, 7, 10, 9, 12, 11, 14, 13, 16, 15]; let was = cyc.clone(); for i in 0..N { let o = &was[(i + N / 2) % N]; for q in 0..joints.len() { let r = pair[q]; let (p, x, z) = (o.p[r], o.x[r], o.z[r]); let m = &mut cyc[i]; m.p[q] = (m.p[q] + v3(-p.x, p.y, p.z)) * 0.5; m.x[q] = (m.x[q] + v3(x.x, -x.y, -x.z)) * 0.5; m.z[q] = (m.z[q] + v3(-z.x, z.y, z.z)) * 0.5; } } }
    // the ends of a stride never meet exactly: spread what is left over the whole of it. A few waves are enough to describe a walk
    for q in 0..joints.len() { for part in 0..3 { let get = |m: &Moment| match part { 0 => m.p[q], 1 => m.x[q], _ => m.z[q] }; let v: Vec<V3> = cyc.iter().map(get).collect(); let s = waves(&v, 8); for (m, s) in cyc.iter_mut().zip(s) { match part { 0 => m.p[q] = s, 1 => m.x[q] = s, _ => m.z[q] = s } } } }
    let turn = |m: &Moment, q: usize| { let z = m.z[q].norm(); let y = z.cross(m.x[q]).norm(); M4::basis(y.cross(z), y, z) };

    /* fitted to her */
    let h = her(); let ground = cyc.iter().flat_map(|m| [m.p[9].y, m.p[10].y]).fold(f64::MAX, f64::min) - (rest[toe[0]].y - low); let tall = rest[hip[0]].y - low; let k = (h[9].y - FLOOR) / tall; println!("hip height {tall:.1} cm against her {:.1}: scaled by {k:.3}. The floor is at {ground:.1}", h[9].y - FLOOR);
    let stride = ml * k; let arm_dir = |q: usize| (rest[elbow[q]] - rest[shoulder[q]]).norm(); let fore_dir = |q: usize| (rest[wrist[q]] - rest[elbow[q]]).norm(); let (ball, toe_h) = (h[15].z - h[11].z, h[15].y - FLOOR); let up = h[11].y - FLOOR;
    let mut out: Vec<(String, Vec<f64>)> = vec![]; let mut put = |n: &str, i: usize, v: f64| { if let Some(q) = out.iter_mut().find(|q| q.0 == n) { q.1[i] = v; } else { let mut c = vec![0.; N]; c[i] = v; out.push((n.into(), c)); } }; let mut foot = [vec![[0f64; 7]; N], vec![[0f64; 7]; N]];
    // the walker carries the chest a little bowed: hers is as upright as when she stands, and only the movement is taken over
    let bowed = [1, 2].map(|q| cyc.iter().map(|m| angles(&turn(m, q)).x).sum::<f64>() / N as f64); println!("chest bowed by {:.1} and {:.1} degrees: straightened", bowed[0].to_degrees(), bowed[1].to_degrees()); let upright = |m: M4, q: usize| m.mul(&M4::euler([-0.01, -0.035][q] - bowed[q], 0., 0.));
    for (i, m) in cyc.iter().enumerate() {
        let g = [turn(m, 0), upright(turn(m, 1), 0), upright(turn(m, 2), 1)]; let r = [angles(&g[0]), angles(&inv(&g[0]).mul(&g[1])), angles(&inv(&g[1]).mul(&g[2]))]; for (q, r) in r.iter().enumerate() { for (c, v) in ["x", "y", "z"].iter().zip(r.a()) { put(&format!("spine{q}{c}"), i, v); } }
        // the middle of her hip joints goes where the walker's went
        let c0 = (h[9] + h[12]) * 0.5; let c = (m.p[3] + m.p[4]) * 0.5; let want = v3(c.x * k, FLOOR + (c.y - ground) * k, c.z * k + c0.z); let have = h[0] + g[0].dir(c0 - h[0]); let d = want - have; for (c, v) in ["x", "y", "z"].iter().zip(d.a()) { put(&format!("hip{c}"), i, v); }
        for q in 0..2 {
            // arms: her rest pose hangs, the recording's reaches out sideways; the smallest turn takes one to the other
            let b0 = 3 + q * 3; let ga = turn(m, 11 + q).mul(&swing(h[b0 + 1] - h[b0], arm_dir(q))); let gf = turn(m, 13 + q).mul(&swing(h[b0 + 2] - h[b0 + 1], fore_dir(q))); let gh = turn(m, 15 + q).mul(&swing(v3(0., -1., 0.), fore_dir(q)));
            let r = [angles(&inv(&g[2]).mul(&ga)), angles(&inv(&ga).mul(&gf)), angles(&inv(&gf).mul(&gh))]; for (n, r) in ["arm", "elbow", "wrist"].iter().zip(r) { for (c, v) in ["x", "y", "z"].iter().zip(r.a()) { put(&format!("{n}{q}{c}"), i, v); } }
            let gt = turn(m, 7 + q); let f = gt.dir(v3(0., 0., 1.)); let t = turn(m, 9 + q).dir(v3(0., 0., 1.)); let th = (turn(m, 3 + q)).dir(v3(0., 0., 1.)); let yaw = f.x.atan2(f.z); let pitch = -f.y.clamp(-1., 1.).asin(); let tp = -t.y.clamp(-1., 1.).asin();
            foot[q][i] = [m.p[7 + q].x * k, (m.p[7 + q].y - ground - (rest[ankle[q]].y - low)) * k + up, m.p[7 + q].z * k, pitch, tp - pitch, yaw, wrap(th.x.atan2(th.z) - yaw)];
        }
    }
    // feet: down while the walker's were down, and then exactly on the floor and exactly still
    let even = stride / N as f64; let mut lands = String::new();
    for q in 0..2 {
        let f = &mut foot[q]; let flat_pitch = { let mut v: Vec<[f64; 7]> = f.clone(); v.sort_by(|a, b| a[1].total_cmp(&b[1])); mid(v[..N / 4].iter().map(|x| x[3]).collect()) }; for x in f.iter_mut() { x[3] -= flat_pitch; }
        let lows = |x: &[f64; 7]| { let (s, c) = x[3].sin_cos(); let heel = x[1] - up * c - HEEL * s; let ball_y = x[1] - (up - toe_h) * c - ball * s - toe_h; (heel, ball_y) };      // height of the heel and of the ball of the foot, above the floor
        let speed: Vec<f64> = (0..N).map(|i| { let (a, b) = (&f[(i + N - 1) % N], &f[(i + 1) % N]); let s = |x: &[f64; 7]| x[2] + ball * x[3].cos() * 0.5; let mut d = s(b) - s(a); if d.abs() > stride * 0.6 { d -= d.signum() * stride; } d / (2. * even) }).collect();      // -1: standing on the ground going by
        let base = { let mut v: Vec<f64> = (0..N).map(|i| { let l = lows(&f[i]); l.0.min(l.1) }).collect(); v.sort_by(|a, b| a.total_cmp(b)); v[N / 6] }; let mut down: Vec<bool> = (0..N).map(|i| { let l = lows(&f[i]); l.0.min(l.1) - base < 3.2 && speed[i] < -0.30 }).collect(); for i in 0..N { if !down[i] && down[(i + N - 1) % N] && down[(i + 1) % N] { down[i] = true; } }
        let start = (0..N).find(|&i| down[i] && !down[(i + N - 1) % N]).expect("the foot never lands"); let long = (0..N).take_while(|&i| down[(start + i) % N]).count(); println!("{} foot: down from {:.2} for {:.2} of the cycle, sole level at {:.1} degrees, floor out by {base:.1} cm", s2[q], start as f64 / N as f64, long as f64 / N as f64, flat_pitch.to_degrees());
        // sideways and forward: the point under load holds still
        let hold: Vec<f64> = (0..long).map(|i| { let x = &f[(start + i) % N]; let l = lows(x); let (s, c) = x[3].sin_cos(); let (hz, bz) = (HEEL * c - up * s - HEEL, ball * c - (up - toe_h) * s - ball); let t = smooth((l.0 - l.1) / 2. + 0.5); x[2] + lerp(hz, bz, t) + even * i as f64 }).collect(); let place = hold[long / 5..(long * 4 / 5).max(long / 5 + 1)].iter().sum::<f64>() / ((long * 4 / 5).max(long / 5 + 1) - long / 5) as f64;
        let side = (0..long).map(|i| f[(start + i) % N][0]).sum::<f64>() / long as f64; let aside: Vec<f64> = (0..long).map(|i| side - f[(start + i) % N][0]).collect(); for i in 0..N { let j = (start + i) % N; f[j][0] += if i < long { aside[i] } else { lerp(aside[long - 1], aside[0], smooth((i - long + 1) as f64 / (N - long + 1) as f64)) }; }      // nor does it wander sideways
        let mut fix = vec![(0f64, 0f64); N]; for i in 0..long { let j = (start + i) % N; let l = lows(&f[j]); fix[j] = (-l.0.min(l.1), place - hold[i]); }
        for i in 0..N - long { let j = (start + long + i) % N; let t = smooth((i + 1) as f64 / (N - long + 1) as f64); let (a, b) = (fix[(start + long - 1) % N], fix[start]); fix[j] = (lerp(a.0, b.0, t), lerp(a.1, b.1, t)); }
        for (x, d) in f.iter_mut().zip(&fix) { x[1] += d.0; x[2] += d.1; } for i in 0..N { let l = lows(&f[i]); let m = l.0.min(l.1); if m < 0. { f[i][1] -= m; } }
        // kept as where the sole meets the ground and how far it is above it, so that it still holds when the step is made shorter
        for i in 0..N { let x = &f[i]; let l = lows(x); let (s, c) = x[3].sin_cos(); let (hz, bz) = (HEEL * c - up * s - HEEL, ball * c - (up - toe_h) * s - ball); let z = x[2] + lerp(hz, bz, smooth((l.0 - l.1) / 2. + 0.5)); for (n, v) in ["x", "z", "clear", "pitch", "yaw", "knee"].iter().zip([x[0], z, l.0.min(l.1), x[3], x[5], x[6]]) { put(&format!("foot{q}{n}"), i, v); } } lands += &format!("land{q} {:.4} {:.4}\n", start as f64 / N as f64, (long - 1) as f64 / N as f64);
    }
    // everything is measured from where her feet pass each other: she stops there, and her weight settles over the foot instead of dragging it
    { let of = |n: &str| out.iter().find(|q| q.0 == n).unwrap().1.clone(); let (a, b) = (of("foot0z"), of("foot1z")); let mut at = vec![]; for i in 0..N { let j = (i + 1) % N; let (x, y) = (a[i] - b[i], a[j] - b[j]); if x * y <= 0. && x != y { at.push(lerp(a[i], a[j], x / (x - y))); } } let mid = at.iter().sum::<f64>() / at.len().max(1) as f64; println!("her feet pass {:.1} cm behind her middle", -mid); for v in out.iter_mut().filter(|v| ["foot0z", "foot1z", "hipz"].contains(&v.0.as_str())) { for x in v.1.iter_mut() { *x -= mid; } } }
    // a leg that can't reach would pull all of her down, twice a stride, and that shows as a shake: the heel comes up instead, as it does on people
    let row = |out: &Vec<(String, Vec<f64>)>, n: &str| out.iter().find(|q| q.0 == n).unwrap().1.clone(); for v in out.iter_mut().filter(|q| q.0 == "hipy") { for x in v.1.iter_mut() { *x -= SETTLE; } }
    let (hip, turned) = (["x", "y", "z"].map(|c| row(&out, &format!("hip{c}"))), ["x", "y", "z"].map(|c| row(&out, &format!("spine0{c}"))));
    for q in 0..2 {
        let [x, z, clear, pitch] = ["x", "z", "clear", "pitch"].map(|c| row(&out, &format!("foot{q}{c}"))); let b = 9 + 3 * q; let leg = ((h[b] - h[b + 1]).len() + (h[b + 1] - h[b + 2]).len()) * 0.998;
        let short = |i: usize, p: f64| { let at = h[0] + M4::euler(turned[0][i], turned[1][i], turned[2][i]).dir(h[b] - h[0]) + v3(hip[0][i], hip[1][i], hip[2][i]); let (s, c) = p.sin_cos(); let (heel, bl) = (up * c + HEEL * s, (up - toe_h) * c + ball * s + toe_h); let t = smooth((bl - heel) / 2. + 0.5); let (hz, bz) = (HEEL * c - up * s - HEEL, ball * c - (up - toe_h) * s - ball); let a = v3(x[i], FLOOR + heel.max(bl) + clear[i].max(0.), z[i] - lerp(hz, bz, t) + h[b + 2].z); at.y - a.y - (leg * leg - (at.x - a.x).powi(2) - (at.z - a.z).powi(2)).max(0.).sqrt() };
        let need: Vec<f64> = (0..N).map(|i| { let mut d = 0.; while d < 0.6 && pitch[i] > -0.02 && short(i, pitch[i] + d) > -SPARE { d += 0.005; } d }).collect(); let wide: Vec<f64> = (0..N).map(|i| (0..5).map(|k| need[(i + N + k - 2) % N]).fold(0., f64::max)).collect(); let lift: Vec<f64> = (0..N).map(|i| (0..5).map(|k| wide[(i + N + k - 2) % N]).sum::<f64>() / 5.).collect();
        println!("{} heel: up to {:.0} degrees higher; the leg is {:.1} cm short at worst", s2[q], lift.iter().fold(0f64, |a, b| a.max(*b)).to_degrees(), (0..N).map(|i| short(i, pitch[i] + lift[i])).fold(f64::MIN, f64::max)); for v in out.iter_mut().filter(|v| v.0 == format!("foot{q}pitch")) { for (x, d) in v.1.iter_mut().zip(&lift) { *x += d; } }
    }
    let mut t = format!("stride {stride:.2}\nseconds {ms:.4}\n{lands}"); for (n, v) in &out { t += n; for x in v { t += &format!(" {x:.4}"); } t.push('\n'); } if let Some(p) = a.get(2) { std::fs::write(p, &t).unwrap(); println!("written: {} lines, {} bytes; she goes {:.0} cm/s", t.lines().count(), t.len(), stride / ms); }
}
fn wrap(a: f64) -> f64 { a - TAU * (a / TAU).round() }

/// the same curve from its first few waves, so that it closes on itself and carries no shake
fn waves(v: &[V3], most: usize) -> Vec<V3> {
    let n = v.len(); let nf = n as f64; let gap = v[0] - (v[n - 1] * 2. - v[n - 2]); let v: Vec<V3> = v.iter().enumerate().map(|(i, p)| *p + gap * (i as f64 / nf - 0.5)).collect(); let mean = v.iter().fold(V3::default(), |a, b| a + *b) * (1. / nf);
    let co: Vec<(V3, V3)> = (1..=most).map(|h| { let (mut a, mut b) = (V3::default(), V3::default()); for (i, p) in v.iter().enumerate() { let t = TAU * h as f64 * i as f64 / nf; a = a + *p * (t.cos() * 2. / nf); b = b + *p * (t.sin() * 2. / nf); } (a, b) }).collect();
    (0..n).map(|i| co.iter().enumerate().fold(mean, |s, (h, (a, b))| { let t = TAU * (h + 1) as f64 * i as f64 / nf; s + *a * t.cos() + *b * t.sin() })).collect()
}

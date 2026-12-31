//! A recorded walk: one clean cycle, taken from a video by `fit/from_video.py` and fitted to her by `fit`. This only plays it back.
//! Two steps are one cycle; `u` runs from 0 to 1 over it. AVATAR_WALK, the path of another such file, tries out another walk.
use crate::math::*;
use std::collections::HashMap;

pub struct Gait { pub stride: f64, pub secs: f64, ch: HashMap<String, Vec<f64>>, land: [[f64; 2]; 2], pub pass: [f64; 2] }
/// one moment. foot: sideways, forward (of the point it stands on), height of the sole, pitch, yaw, knee
pub struct Step { pub hip: V3, pub spine: [V3; 3], pub arm: [[V3; 3]; 2], pub foot: [[f64; 6]; 2] }

impl Gait {
    pub fn new(text: &str) -> Gait {
        let mut g = Gait { stride: 1., secs: 1., ch: HashMap::new(), land: [[0.; 2]; 2], pass: [0.25, 0.75] };
        for l in text.lines() { let mut w = l.split_whitespace(); let Some(n) = w.next() else { continue }; let v: Vec<f64> = w.map(|x| x.parse().expect("a number")).collect(); match n { "stride" => g.stride = v[0], "seconds" => g.secs = v[0], "land0" => g.land[0] = [v[0], v[1]], "land1" => g.land[1] = [v[0], v[1]], _ => { g.ch.insert(n.into(), v); } } }
        // the two moments at which her feet are side by side
        let gap = |u: f64| g.get("foot0z", u) - g.get("foot1z", u); let mut p = vec![]; for i in 0..960 { let (a, b) = (i as f64 / 960., (i + 1) as f64 / 960.); let (x, y) = (gap(a), gap(b)); if x * y <= 0. && x != y { p.push(a + (b - a) * x / (x - y)); } } if p.len() >= 2 { g.pass = [p[0], p[1]]; } g
    }
    fn get(&self, n: &str, u: f64) -> f64 { let v = &self.ch[n]; let k = v.len(); let t = u.rem_euclid(1.) * k as f64; let i = t as usize % k; let f = t.fract(); let [a, b, c, d] = [v[(i + k - 1) % k], v[i], v[(i + 1) % k], v[(i + 2) % k]]; b + 0.5 * f * (c - a + f * (2. * a - 5. * b + 4. * c - d + f * (3. * (b - c) + d - a))) }
    fn v3(&self, n: &str, u: f64) -> V3 { v3(self.get(&format!("{n}x"), u), self.get(&format!("{n}y"), u), self.get(&format!("{n}z"), u)) }
    pub fn at(&self, u: f64) -> Step {
        let foot = |q: usize| ["x", "z", "clear", "pitch", "yaw", "knee"].map(|c| self.get(&format!("foot{q}{c}"), u));
        Step { hip: self.v3("hip", u), spine: [0, 1, 2].map(|q| self.v3(&format!("spine{q}"), u)), arm: [0, 1].map(|q| ["arm", "elbow", "wrist"].map(|n| self.v3(&format!("{n}{q}"), u))), foot: [foot(0), foot(1)] }
    }
    /// how far a foot is through its time on the ground, 0 to 1; none while it swings
    pub fn load(&self, q: usize, u: f64) -> Option<f64> { let [from, long] = self.land[q]; let x = (u - from).rem_euclid(1.) / long; (x < 1.).then_some(x) }
    /// how far it is through its swing, 0 to 1
    pub fn air(&self, q: usize, u: f64) -> f64 { let [from, long] = self.land[q]; ((u - from).rem_euclid(1.) - long).max(0.) / (1. - long) }
    /// how much of the cycle is left until her feet pass each other
    pub fn to_pass(&self, u: f64) -> f64 { self.pass.iter().map(|p| (p - u).rem_euclid(1.)).fold(1., f64::min) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_planted_foot_keeps_pace_with_the_ground() {
        let g = Gait::new(include_str!("../assets/walk.txt")); let n = 400; assert!(g.stride > 60. && g.secs > 0.7);
        for q in 0..2 { for i in 0..n { let (u, v) = (i as f64 / n as f64, (i + 1) as f64 / n as f64); if let (Some(a), Some(b)) = (g.load(q, u), g.load(q, v)) { if a > 0.06 && b < 0.94 && b > a { let d = g.at(v).foot[q][1] - g.at(u).foot[q][1]; assert!((d * n as f64 + g.stride).abs() < 0.12 * g.stride, "foot {q} at {u}: {d}"); assert!(g.at(u).foot[q][2].abs() < 0.4); } } } }
        assert!(((g.pass[1] - g.pass[0]) - 0.5).abs() < 0.06);
    }
}

//! A small strand solver: nodes pulled to their styled shape, kept at length, kept out of her body. Ported from the studio version.
use crate::math::*;

pub struct Sdf { pub o: [f64; 3], pub n: [usize; 3], pub s: f64, pub k: f64, pub d: Vec<i8> }
impl Sdf {
    /// clearance from neck, shoulders, chest and back, and the way out
    fn body(&self, x: f64, y: f64, z: f64) -> [f64; 4] {
        let [nx, ny, nz] = self.n; let m = if x < 0. { -1. } else { 1. }; let (u, v, w) = ((x * m - self.o[0]) / self.s, (y - self.o[1]) / self.s, (z - self.o[2]) / self.s);
        if u < 0. || u >= nx as f64 - 1.001 || v < 0. || v >= ny as f64 - 1.001 || w < 0. || w >= nz as f64 - 1.001 { return [9., 0., 1., 0.]; }
        let (i, j, k) = (u as usize, v as usize, w as usize); let (u, v, w) = (u - i as f64, v - j as f64, w - k as f64); let q = (i * ny + j) * nz + k; let big = ny * nz; let d = |q: usize| self.d[q] as f64;
        let (a, b, c, e, f, g, h, l) = (d(q), d(q + 1), d(q + nz), d(q + nz + 1), d(q + big), d(q + big + 1), d(q + big + nz), d(q + big + nz + 1));
        let (a0, a1, b0, b1) = (a + (b - a) * w, c + (e - c) * w, f + (g - f) * w, h + (l - h) * w); let (c0, c1) = (a0 + (a1 - a0) * v, b0 + (b1 - b0) * v);
        let g3 = v3((c1 - c0) * m, (a1 - a0) * (1. - u) + (b1 - b0) * u, ((b - a) * (1. - v) + (e - c) * v) * (1. - u) + ((g - f) * (1. - v) + (l - h) * v) * u); let n = g3.len(); let n = if n > 0. { n } else { 1. };
        [(c0 + (c1 - c0) * u) / self.k, g3.x / n, g3.y / n, g3.z / n]
    }
}

pub struct Strands { pub nodes: usize, pub guides: usize, pub rest: Vec<f64>, pub p: Vec<f64>, o: Vec<f64>, len: Vec<f64>, k: Vec<f64>, own: Vec<f64>, cl: Vec<f64>, drag: Vec<f64>, sdf: Sdf, skull: [f64; 5], face: [f64; 5], t: f64 }
impl Strands {
    #[allow(clippy::too_many_arguments)]
    pub fn new(nodes: usize, guides: usize, rest: Vec<f64>, stiff: &[f64], drag: Vec<f64>, sdf: Sdf, skull: [f64; 5], face: [f64; 5]) -> Strands {
        let n = nodes * guides; let mut s = Strands { nodes, guides, p: rest.clone(), o: rest.clone(), rest, len: vec![0.; n], k: vec![0.; n], own: vec![0.; n], cl: vec![0.; n * 3], drag, sdf, skull, face, t: 0. };
        for g in 0..guides { for j in 0..nodes {
            let i = g * nodes + j; let t = j as f64 / (nodes - 1) as f64; let a = i * 3; let st = stiff[g]; let hang = s.drag[g] >= 0.; let r = &s.rest;
            if j > 0 { s.len[i] = (v3(r[a], r[a + 1], r[a + 2]) - v3(r[a - 3], r[a - 2], r[a - 1])).len(); }
            s.k[i] = if j < 2 { 1. } else { clamp((-6.4 * (t - 0.06).max(0.) / st.sqrt()).exp() * 1.05 * (st * 1.1).min(1.) + if hang { 0.022 } else { 0.006 }, 0., 1.) };
            s.own[i] = ((if hang { 0.46 } else { 0.16 }) * st.sqrt() * (1. - 0.55 * t)).min(0.9);
            let (x, y, z) = (r[a], r[a + 1], r[a + 2]); let e = |b: &[f64; 5]| (((x / b[2]).powi(2) + ((y - b[0]) / b[3]).powi(2) + ((z - b[1]) / b[4]).powi(2)).sqrt() - 1.) * (b[2] + b[3] + b[4]) / 3.;
            let c = [e(&s.skull), e(&s.face), s.sdf.body(x, y, z)[0]]; for q in 0..3 { s.cl[a + q] = c[q].min(0.15); }
        } }
        s
    }
    pub fn kick(&mut self, v: f64, a0: f64) {
        let v = v * 0.45; for g in 0..self.guides { let a = a0 + 0.7 * (g as f64 * 0.55 + a0).sin(); for j in 3..self.nodes { let i = (g * self.nodes + j) * 3; let f = v * (j as f64 / self.nodes as f64) / 60.; self.o[i] = self.p[i] - a.cos() * f; self.o[i + 1] = self.p[i + 1] - 0.6 * f; self.o[i + 2] = self.p[i + 2] - a.sin() * f; } }
    }
    /// head: her head matrix. acc: how hard the whole figure is being accelerated
    pub fn step(&mut self, dt: f64, head: &M4, acc: V3, wind: f64) {
        let e = &head.0; let n = self.nodes; let damp = 0.905f64.powf(dt * 60.); let h2 = dt * dt; self.t += dt; let t = self.t; let wind = wind * 0.45;
        let grav = v3(620. * e[4], -620. + 620. * e[5], 620. * e[6]); let yaw = e[8].atan2(e[10]); let (sy, cy) = yaw.sin_cos();
        for s in 0..self.guides {
            let (mut last, mut last_to) = (V3::default(), V3::default()); let tip = (s * n + n - 1) * 3; let q0 = 0.10 * self.rest[tip] + 0.07 * self.rest[tip + 2];
            let w1 = (t * 1.13 + q0).sin() + 0.6 * (t * 2.3 + q0 * 2.4).sin(); let w2 = (t * 0.9 + q0 * 0.8 + 2.).sin(); let drag = self.drag[s];
            for j in 0..n {
                let i = s * n + j; let a = i * 3; let r = v3(self.rest[a], self.rest[a + 1], self.rest[a + 2]); let u = j as f64 / (n - 1) as f64; let mut to = head.point(r); let p = v3(self.p[a], self.p[a + 1], self.p[a + 2]);
                if drag >= 0. { let m = ss(0.22, 0.72, u); let z0 = r.z + 5.6; let (hx, hz) = (r.x * cy + z0 * sy, z0 * cy - r.x * sy - 5.6); to = to + (v3(hx + (r.x - hx) * drag, r.y, hz + (r.z - hz) * drag) - to) * m; }
                let mut q;
                if j < 2 { q = to; self.o[a] = p.x; self.o[a + 1] = p.y; self.o[a + 2] = p.z; }
                else {
                    let f = u * u; let v = (p - v3(self.o[a], self.o[a + 1], self.o[a + 2])) * damp; self.o[a] = p.x; self.o[a + 1] = p.y; self.o[a + 2] = p.z;
                    q = p + v + (grav - acc + v3(wind * f * (18. + 26. * w1), wind * f * 9. * w2, wind * f * (10. + 16. * w2))) * h2;
                    q = q + (to - q) * self.k[i]; q = q + (last + to - last_to - q) * self.own[i];
                    let h = q - head.pos(); let mut l = v3(e[0] * h.x + e[1] * h.y + e[2] * h.z, e[4] * h.x + e[5] * h.y + e[6] * h.z, e[8] * h.x + e[9] * h.y + e[10] * h.z); let mut hit = false;
                    for (c, b) in [self.skull, self.face].iter().enumerate() {
                        let d = v3(l.x / b[2], (l.y - b[0]) / b[3], (l.z - b[1]) / b[4]); let dl = d.len(); let m = (dl - 1.) * (b[2] + b[3] + b[4]) / 3. - self.cl[a + c];
                        if m < 0. && dl > 0.2 { l = l - v3(d.x / b[2], d.y / b[3], d.z / b[4]).norm() * m; hit = true; }
                    }
                    if hit { q = head.point(l); }
                    if q.y < -5. { let b = self.sdf.body(q.x, q.y, q.z); let m = b[0] - self.cl[a + 2]; if m < 0. { q = q - v3(b[1], b[2], b[3]) * m; for (c, v) in q.a().iter().enumerate() { self.o[a + c] += (v - self.o[a + c]) * 0.25; } } }
                    let d = q - last; let l = d.len().max(1e-6); q = last + d * (self.len[i] / l);
                }
                self.p[a] = q.x; self.p[a + 1] = q.y; self.p[a + 2] = q.z; last = q; last_to = to;
            }
        }
    }
}

/// eight clumps of painted strands: tone, height, nothing, coverage
pub fn painted(w: usize, h: usize) -> Vec<u8> {
    let n = 8usize; let cw = (w / n) as f64; let hh = h as f64; let mut seed = 7u64; let mut r = move || { seed = seed * 16807 % 2147483647; seed as f64 / 2147483647. };
    let mut cover = vec![0f32; w * h]; let mut tone = vec![[120f32 / 255.; 2]; w * h];
    for v in 0..n {
        let thin = v > 5; let m = if thin { 17 } else { 215 - 26 * v }; let x0 = v as f64 * cw;
        for i in 0..m {
            let z = i as f64 / m as f64; let sp = if thin { 0.95 } else { 1. }; let c = (r() + r() + r()) / 3. * 0.5 + r() * 0.5; let x = x0 + cw * (0.5 + (c - 0.5) * 0.90 * sp); let k = (r() - 0.5) * cw * 0.16; let k2 = (r() - 0.5) * cw * 0.12;
            let end = hh * (if thin { 0.75 + 0.25 * r() } else { lerp(0.66, 1., r().sqrt()) }) - 4.; let lw = if thin { 1.5 + r() * 1.3 } else { 0.9 + r() * 1.5 }; let tn = clamp(0.5 + (r() + r() - 1.) * 0.52, 0., 1.); let xe = x0 + cw * 0.5 + (x - x0 - cw * 0.5) * 0.72 + k;
            let bez = |t: f64, a: f64, b: f64, c: f64, d: f64| { let q = 1. - t; q * q * q * a + 3. * q * q * t * b + 3. * q * t * t * c + t * t * t * d }; let mut t = 0.;
            for y in 0..(end.ceil() as usize).min(h) {
                let yy = y as f64 + 0.5; for _ in 0..4 { let e = bez(t, -4., end * 0.35, end * 0.7, end) - yy; let q = 1. - t; let d = 3. * q * q * (end * 0.35 + 4.) + 6. * q * t * end * 0.35 + 3. * t * t * end * 0.3; t = clamp(t - e / d.max(1.), 0., 1.); }
                let cx = bez(t, x, x + k * 0.3, x + k2, xe); let fade = 1. - clamp((yy / end - 0.72) / 0.28, 0., 1.);
                for (wide, is_tone) in [(lw + 2.2, true), (lw, false)] {
                    let (a, b) = ((cx - wide / 2.).max(x0), (cx + wide / 2.).min(x0 + cw)); if b <= a { continue; }
                    for px in a.floor() as usize..(b.ceil() as usize).min(w) { let cov = ((b.min(px as f64 + 1.) - a.max(px as f64)).max(0.)) as f32; let at = y * w + px; if is_tone { tone[at][0] += (tn as f32 - tone[at][0]) * cov; tone[at][1] += ((0.25 + 0.75 * z) as f32 - tone[at][1]) * cov; } else { cover[at] += (1. - cover[at]) * cov * fade as f32; } }
                }
            }
        }
    }
    let mut out = vec![0u8; w * h * 4];
    for i in 0..w * h { let e = (i % w) as f64 % cw / cw; let f = e.min(1. - e) * 5.5 - 0.12 * ((i % 7) as f64) / 7.; out[i * 4] = (tone[i][0] * 255.) as u8; out[i * 4 + 1] = (tone[i][1] * 255.) as u8; out[i * 4 + 3] = (cover[i] as f64 * clamp(f, 0., 1.) * 255.) as u8; }
    out
}

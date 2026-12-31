//! Just enough vectors and matrices. Same conventions as the studio version: column-major, right-handed, angles applied Y then X then Z.
use std::ops::{Add, Mul, Sub};

pub fn clamp(x: f64, a: f64, b: f64) -> f64 { x.max(a).min(b) }
pub fn lerp(a: f64, b: f64, t: f64) -> f64 { a + (b - a) * t }
pub fn ss(a: f64, b: f64, x: f64) -> f64 { let t = clamp((x - a) / (b - a), 0., 1.); t * t * (3. - 2. * t) }
pub fn smooth(x: f64) -> f64 { ss(0., 1., x) }

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct V3 { pub x: f64, pub y: f64, pub z: f64 }
pub const fn v3(x: f64, y: f64, z: f64) -> V3 { V3 { x, y, z } }
impl V3 {
    pub fn dot(self, o: V3) -> f64 { self.x * o.x + self.y * o.y + self.z * o.z }
    pub fn cross(self, o: V3) -> V3 { v3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x) }
    pub fn len(self) -> f64 { self.dot(self).sqrt() }
    pub fn norm(self) -> V3 { let l = self.len(); if l > 0. { self * (1. / l) } else { self } }
    pub fn around_y(self, a: f64) -> V3 { let (s, c) = a.sin_cos(); v3(c * self.x + s * self.z, self.y, c * self.z - s * self.x) }
    pub fn f(self) -> [f32; 3] { [self.x as f32, self.y as f32, self.z as f32] }
    pub fn a(self) -> [f64; 3] { [self.x, self.y, self.z] }
}
impl Add for V3 { type Output = V3; fn add(self, o: V3) -> V3 { v3(self.x + o.x, self.y + o.y, self.z + o.z) } }
impl Sub for V3 { type Output = V3; fn sub(self, o: V3) -> V3 { v3(self.x - o.x, self.y - o.y, self.z - o.z) } }
impl Mul<f64> for V3 { type Output = V3; fn mul(self, k: f64) -> V3 { v3(self.x * k, self.y * k, self.z * k) } }

#[derive(Clone, Copy, Debug)]
pub struct M4(pub [f64; 16]);
impl Default for M4 { fn default() -> M4 { M4::id() } }
impl M4 {
    pub fn id() -> M4 { let mut m = [0.; 16]; for i in 0..4 { m[i * 5] = 1.; } M4(m) }
    pub fn euler(x: f64, y: f64, z: f64) -> M4 {
        let ((b, a), (d, c), (f, e)) = (x.sin_cos(), y.sin_cos(), z.sin_cos());
        let (ce, cf, de, df) = (c * e, c * f, d * e, d * f);
        M4([ce + df * b, a * f, cf * b - de, 0., de * b - cf, a * e, df + ce * b, 0., a * d, -b, a * c, 0., 0., 0., 0., 1.])
    }
    pub fn basis(x: V3, y: V3, z: V3) -> M4 { M4([x.x, x.y, x.z, 0., y.x, y.y, y.z, 0., z.x, z.y, z.z, 0., 0., 0., 0., 1.]) }
    pub fn mul(&self, o: &M4) -> M4 {
        let (a, b) = (&self.0, &o.0); let mut r = [0.; 16];
        for c in 0..4 { for w in 0..4 { r[c * 4 + w] = (0..4).map(|k| a[k * 4 + w] * b[c * 4 + k]).sum(); } }
        M4(r)
    }
    pub fn transpose(&self) -> M4 { let mut r = [0.; 16]; for i in 0..4 { for j in 0..4 { r[i * 4 + j] = self.0[j * 4 + i]; } } M4(r) }
    pub fn point(&self, p: V3) -> V3 { self.dir(p) + self.pos() }
    pub fn dir(&self, p: V3) -> V3 { let e = &self.0; v3(e[0] * p.x + e[4] * p.y + e[8] * p.z, e[1] * p.x + e[5] * p.y + e[9] * p.z, e[2] * p.x + e[6] * p.y + e[10] * p.z) }
    pub fn pos(&self) -> V3 { v3(self.0[12], self.0[13], self.0[14]) }
    pub fn at(mut self, p: V3) -> M4 { self.0[12] = p.x; self.0[13] = p.y; self.0[14] = p.z; self }
    /// inverse of a rotation plus a move, which is all that is ever inverted here
    pub fn rigid_inverse(&self) -> M4 { let mut r = self.at(V3::default()).transpose(); let p = r.dir(self.pos()); r.0[12] = -p.x; r.0[13] = -p.y; r.0[14] = -p.z; r }
    pub fn perspective(fov_deg: f64, aspect: f64, near: f64, far: f64) -> M4 {
        let f = 1. / (fov_deg.to_radians() / 2.).tan(); let mut m = [0.; 16];
        m[0] = f / aspect; m[5] = f; m[10] = (far + near) / (near - far); m[11] = -1.; m[14] = 2. * far * near / (near - far); M4(m)
    }
    pub fn f(&self) -> [f32; 16] { let mut r = [0f32; 16]; for i in 0..16 { r[i] = self.0[i] as f32; } r }
}

/// small fast random numbers; nothing here needs better
pub struct Rng(pub u64);
impl Rng {
    pub fn new() -> Rng { Rng(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1) | 1) }
    pub fn f(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    pub fn r(&mut self, a: f64, b: f64) -> f64 { a + self.f() * (b - a) }
    pub fn chance(&mut self, p: f64) -> bool { self.f() < p }
    pub fn side(&mut self) -> f64 { if self.f() < 0.5 { -1. } else { 1. } }
    pub fn below(&mut self, n: usize) -> usize { ((self.f() * n as f64) as usize).min(n - 1) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inverse_undoes() { let m = M4::euler(0.3, -0.7, 0.2).at(v3(4., -2., 9.)); let p = v3(1., 2., 3.); assert!((m.rigid_inverse().point(m.point(p)) - p).len() < 1e-9); }
    #[test]
    fn euler_matches_axes() { let p = M4::euler(0., std::f64::consts::FRAC_PI_2, 0.).dir(v3(0., 0., 1.)); assert!((p - v3(1., 0., 0.)).len() < 1e-9); assert!((v3(0., 0., 1.).around_y(std::f64::consts::FRAC_PI_2) - p).len() < 1e-9); }
}

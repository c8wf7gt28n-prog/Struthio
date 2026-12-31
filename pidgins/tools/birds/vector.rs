//! Right-handed object-space geometry for the orthographic character studio.
//! Y increases toward the ground. Positive Z points toward the camera.

use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct V {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

pub(super) const fn v3(x: f64, y: f64, z: f64) -> V {
    V { x, y, z }
}

pub(super) const X: V = v3(1.0, 0.0, 0.0);
pub(super) const Y: V = v3(0.0, 1.0, 0.0);
pub(super) const Z: V = v3(0.0, 0.0, 1.0);

impl Add for V {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        v3(self.x + b.x, self.y + b.y, self.z + b.z)
    }
}
impl Sub for V {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        v3(self.x - b.x, self.y - b.y, self.z - b.z)
    }
}
impl Mul<f64> for V {
    type Output = Self;
    fn mul(self, b: f64) -> Self {
        v3(self.x * b, self.y * b, self.z * b)
    }
}
impl Mul for V {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        v3(self.x * b.x, self.y * b.y, self.z * b.z)
    }
}

impl V {
    pub fn dot(self, b: Self) -> f64 {
        self.x * b.x + self.y * b.y + self.z * b.z
    }
    pub fn cross(self, b: Self) -> Self {
        v3(
            self.y * b.z - self.z * b.y,
            self.z * b.x - self.x * b.z,
            self.x * b.y - self.y * b.x,
        )
    }
    pub fn norm(self) -> f64 {
        self.dot(self).sqrt()
    }
    pub fn unit(self) -> Self {
        self * (1.0 / self.norm().max(1e-12))
    }
    pub fn yaw(self, a: f64) -> Self {
        let (s, c) = a.sin_cos();
        v3(self.x * c - self.z * s, self.y, self.x * s + self.z * c)
    }
    pub fn pitch(self, a: f64) -> Self {
        let (s, c) = a.sin_cos();
        v3(self.x * c - self.y * s, self.y * c + self.x * s, self.z)
    }
    pub fn roll(self, a: f64) -> Self {
        let (s, c) = a.sin_cos();
        v3(self.x, self.y * c - self.z * s, self.y * s + self.z * c)
    }
}
pub(super) fn mix(a: V, b: V, t: f64) -> V {
    a * (1.0 - t) + b * t
}
pub(super) fn sat(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}
pub(super) fn rgb(hex: i32) -> V {
    let [_, r, g, b] = hex.to_be_bytes();
    v3(r.into(), g.into(), b.into())
}

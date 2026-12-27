//! Points and rotations. Millimeters, Z up; figures face -Y, x > 0 is their left side.
use std::ops::{Add, AddAssign, Div, Index, IndexMut, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3(pub [f64; 3]);

pub const UP: V3 = V3([0.0, 0.0, 1.0]);

pub const fn v(x: f64, y: f64, z: f64) -> V3 {
    V3([x, y, z])
}

impl V3 {
    pub fn splat(a: f64) -> V3 {
        V3([a; 3])
    }
    pub fn zip(self, o: V3, f: impl Fn(f64, f64) -> f64) -> V3 {
        V3(std::array::from_fn(|i| f(self.0[i], o.0[i])))
    }
    pub fn dot(self, o: V3) -> f64 {
        self.0[0] * o.0[0] + self.0[1] * o.0[1] + self.0[2] * o.0[2]
    }
    pub fn cross(self, o: V3) -> V3 {
        let (a, b) = (self.0, o.0);
        v(a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])
    }
    pub fn len(self) -> f64 {
        self.dot(self).sqrt()
    }
    /// Unit vector (`_n` in the Python sources).
    pub fn unit(self) -> V3 {
        self / self.len()
    }
    pub fn min(self, o: V3) -> V3 {
        self.zip(o, f64::min)
    }
    pub fn max(self, o: V3) -> V3 {
        self.zip(o, f64::max)
    }
}

impl Index<usize> for V3 {
    type Output = f64;
    fn index(&self, i: usize) -> &f64 {
        &self.0[i]
    }
}
impl IndexMut<usize> for V3 {
    fn index_mut(&mut self, i: usize) -> &mut f64 {
        &mut self.0[i]
    }
}
impl Add for V3 {
    type Output = V3;
    fn add(self, o: V3) -> V3 {
        self.zip(o, |a, b| a + b)
    }
}
impl AddAssign for V3 {
    fn add_assign(&mut self, o: V3) {
        *self = *self + o
    }
}
impl Sub for V3 {
    type Output = V3;
    fn sub(self, o: V3) -> V3 {
        self.zip(o, |a, b| a - b)
    }
}
impl Mul<f64> for V3 {
    type Output = V3;
    fn mul(self, k: f64) -> V3 {
        V3(self.0.map(|a| a * k))
    }
}
impl Div<f64> for V3 {
    type Output = V3;
    fn div(self, k: f64) -> V3 {
        V3(self.0.map(|a| a / k))
    }
}
impl Neg for V3 {
    type Output = V3;
    fn neg(self) -> V3 {
        self * -1.0
    }
}

/// Rotation, local to world: three columns, the local axes in world coordinates (`R[:, i]` in Python).
#[derive(Clone, Copy, Debug)]
pub struct M3(pub [V3; 3]);

impl M3 {
    pub const ID: M3 = M3([v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)]);

    /// World to local (`R.T @ p`).
    pub fn inv(&self, p: V3) -> V3 {
        v(self.0[0].dot(p), self.0[1].dot(p), self.0[2].dot(p))
    }
    /// Half extents of the box around a rotated box or ellipsoid (`abs(R) @ e`).
    pub fn extent(&self, e: V3) -> V3 {
        V3(std::array::from_fn(|i| (0..3).map(|j| self.0[j][i].abs() * e[j]).sum()))
    }
}
impl Mul<V3> for M3 {
    type Output = V3;
    fn mul(self, p: V3) -> V3 {
        self.0[0] * p[0] + self.0[1] * p[1] + self.0[2] * p[2]
    }
}
impl Mul for M3 {
    type Output = M3;
    fn mul(self, o: M3) -> M3 {
        M3(o.0.map(|c| self * c))
    }
}

/// Rotation about X, then Y, then Z, in degrees (`rot_matrix`).
pub fn rot(rx: f64, ry: f64, rz: f64) -> M3 {
    let [(sx, cx), (sy, cy), (sz, cz)] = [rx, ry, rz].map(|a| a.to_radians().sin_cos());
    M3([v(cz, sz, 0.0), v(-sz, cz, 0.0), UP]) * M3([v(cy, 0.0, -sy), v(0.0, 1.0, 0.0), v(sy, 0.0, cy)]) * M3([v(1.0, 0.0, 0.0), v(0.0, cx, sx), v(0.0, -sx, cx)])
}

/// Right-handed columns (a, b, c): c along `axis`, b as close to `hint` as possible (`_basis`).
pub fn basis(axis: V3, hint: V3) -> M3 {
    let c = axis.unit();
    let b = (hint - c * hint.dot(c)).unit();
    M3([b.cross(c), b, c])
}

/// n values from a to b, both included.
pub fn linspace(a: f64, b: f64, n: usize) -> impl Iterator<Item = f64> + Clone {
    (0..n).map(move |i| a + (b - a) * i as f64 / (n.max(2) - 1) as f64)
}

/// Piecewise linear value at x through (xs, ys), xs ascending; constant beyond the ends (`np.interp`).
pub fn interp(x: f64, xs: &[f64], ys: &[f64]) -> f64 {
    let i = xs.partition_point(|&a| a <= x);
    if i == 0 {
        ys[0]
    } else if i == xs.len() {
        ys[i - 1]
    } else {
        ys[i - 1] + (ys[i] - ys[i - 1]) * (x - xs[i - 1]) / (xs[i] - xs[i - 1])
    }
}

/// Remainder with the sign of the divisor (`%` in Python).
pub fn modulo(a: f64, m: f64) -> f64 {
    a - m * (a / m).floor()
}

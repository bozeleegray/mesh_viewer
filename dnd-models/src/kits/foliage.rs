//! Leaves, and scattering things over a sculpted surface.
use crate::geom::{v, M3, UP, V3};
use crate::kits::parts::bezier_tube_ops;
use crate::rng::Rng;
use crate::sdf::{smax, Field, Op, Prim};
use std::collections::HashMap;
use std::f64::consts::PI;

/// Pointed leaf with a midrib. It starts at `at` and grows along its frame's y axis; x is across, z is its upper side.
pub struct Leaf {
    pub at: V3,
    pub frame: M3,
    pub len: f64,
    /// Half width at the widest point.
    pub half: f64,
    /// Half thickness.
    pub t: f64,
    /// How far the point bends to the underside (mm).
    pub curl: f64,
}

impl Leaf {
    /// Leaf growing along `dir`, its upper side facing `up` as far as possible.
    pub fn new(at: V3, dir: V3, up: V3, len: f64, half: f64, t: f64, curl: f64) -> Leaf {
        let y = dir.unit();
        let z = (up - y * up.dot(y)).unit();
        Leaf { at, frame: M3([y.cross(z), y, z]), len, half, t, curl }
    }
}

impl Prim for Leaf {
    fn bbox(&self) -> (V3, V3) {
        let c = self.at + self.frame * v(0.0, self.len / 2.0, -self.curl / 2.0);
        let e = self.frame.extent(v(self.half + 0.1, self.len / 2.0 + 0.1, self.t * 1.5 + self.half * 0.3 + self.curl.abs() / 2.0));
        (c - e, c + e)
    }
    fn at(&self, p: V3) -> f64 {
        let q = self.frame.inv(p - self.at);
        let s = (q[1] / self.len).clamp(0.0, 1.0);
        // widest at 40 % of the length, blunt at the stalk; the point is about as wide as it is thick
        let tip = 0.8 * self.t;
        let w = tip + (self.half - tip) * (0.25 * (1.0 - s) + 0.75 * (PI * s.powf(0.75)).sin().max(0.0)) + 0.12 * (1.0 - s);
        let across = q[0].abs().min(self.half * 1.5);
        let z = q[2] + self.curl * s * s - 0.3 * across; // the halves fold up from the midrib
        let rib = 0.35 * self.t * (1.0 - 0.7 * s) * (1.0 - across / (0.3 * self.half)).max(0.0);
        let side = (q[0].abs() - w) * 0.8;
        let ends = (q[1] - self.len).max(-q[1]);
        smax(smax(side, z.abs() - self.t - rib, 0.6 * self.t), ends, 0.8 * self.t)
    }
}

/// Points spread over a field's surface at least `gap` apart, each with its outward normal, where `keep` holds.
pub fn scatter(f: &Field, gap: f64, rng: &mut Rng, keep: impl Fn(V3) -> bool) -> Vec<(V3, V3)> {
    let [_, ny, nz] = f.n;
    let node = |i: usize| f.lo + v((i / (ny * nz)) as f64, (i / nz % ny) as f64, (i % nz) as f64) * f.h;
    let mut near: Vec<usize> = (0..f.d.len()).filter(|&i| f64::from(f.d[i].abs()) < 0.6 * f.h && keep(node(i))).collect();
    for i in (1..near.len()).rev() {
        near.swap(i, (rng.unit() * (i + 1) as f64) as usize);
    }
    let cell = |p: V3| p.0.map(|a| (a / gap).floor() as i64);
    let mut grid: HashMap<[i64; 3], Vec<V3>> = HashMap::new();
    let mut out = Vec::new();
    for i in near {
        let p = node(i);
        let [x, y, z] = cell(p);
        let close = (0..27).any(|k| {
            let c = [x + k / 9 - 1, y + k / 3 % 3 - 1, z + k % 3 - 1];
            grid.get(&c).is_some_and(|g| g.iter().any(|&q| (p - q).len() < gap))
        });
        if close {
            continue;
        }
        let e = f.h * 1.5;
        let g = V3(std::array::from_fn(|a| {
            let mut d = V3::default();
            d.0[a] = e;
            f.sample(p + d) - f.sample(p - d)
        }));
        if g.len() < 1e-9 {
            continue;
        }
        let n = g.unit();
        grid.entry([x, y, z]).or_default().push(p);
        out.push((p - n * f64::from(f.d[i]), n));
    }
    out
}

/// Tapered limb of a tree along a quadratic curve (`limb` in `treant.py`): n points, the first joint blended by k.
pub fn bough(ops: &mut Vec<Op>, [a, b, c]: [V3; 3], (r0, r1): (f64, f64), n: usize, k: f64) {
    let limb = bezier_tube_ops(a, b, c, r0, r1, n, 0.12);
    ops.extend(limb.into_iter().enumerate().map(|(i, op)| if i == 0 { Op { k, ..op } } else { op }));
}

/// Branch that forks `depth` times into smaller twigs (`branch` in `treant.py`); collects the ends of the last ones.
#[allow(clippy::too_many_arguments)]
pub fn branch(ops: &mut Vec<Op>, from: V3, d: V3, length: f64, r: f64, rng: &mut Rng, depth: usize, tips: &mut Vec<V3>) {
    let d = d.unit();
    let side = d.cross(UP);
    let side = if side.len() > 1e-3 { side.unit() } else { v(1.0, 0.0, 0.0) };
    let bend = (d + UP * 0.3 + side * rng.uniform(-0.3, 0.3)).unit();
    let end = from + bend * length;
    bough(ops, [from, from + d * length * 0.5, end], (r, r * 0.6), 10, 0.3);
    if depth == 0 {
        tips.push(end);
        return;
    }
    for sg in [-1.0, 1.0] {
        let turned = (bend + side * sg * rng.uniform(0.5, 0.9) + UP * rng.uniform(-0.1, 0.4)).unit();
        let shorter = length * rng.uniform(0.55, 0.7);
        branch(ops, end, turned, shorter, r * 0.6, rng, depth - 1, tips);
    }
}

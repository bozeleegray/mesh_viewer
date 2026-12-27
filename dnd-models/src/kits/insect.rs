//! Parts of winged insects: veined wings, jointed legs, honeycomb.
use crate::geom::{linspace, modulo, v, M3, UP, V3};
use crate::sdf::{Prim, Tube};

/// Distance from (x, y) to the segment a-b.
fn seg2([x, y]: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (dx, dy, px, py) = (b[0] - a[0], b[1] - a[1], x - a[0], y - a[1]);
    let t = ((px * dx + py * dy) / (dx * dx + dy * dy + 1e-12)).clamp(0.0, 1.0);
    (px - dx * t).hypot(py - dy * t)
}

/// Signed distance to a closed polygon, negative inside.
pub fn polygon(p: [f64; 2], poly: &[[f64; 2]]) -> f64 {
    let (mut d, mut inside) = (f64::INFINITY, false);
    for (i, &b) in poly.iter().enumerate() {
        let a = poly[(i + poly.len() - 1) % poly.len()];
        d = d.min(seg2(p, a, b));
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) {
            inside = !inside;
        }
    }
    if inside { -d } else { d }
}

/// A wing: a membrane of constant thickness with round edges and raised veins on both faces. Vein points are (share of
/// the length, share of the width there: 0 leading edge, 1 trailing edge).
pub struct Wing {
    root: V3,
    /// columns: along the wing, across it (leading to trailing edge), normal
    frame: M3,
    len: f64,
    half: f64,
    camber: f64,
    outline: Vec<[f64; 2]>,
    veins: Vec<([f64; 2], [f64; 2])>,
    vein: (f64, f64),
}

pub struct WingShape {
    pub len: f64,
    pub width: f64,
    /// half the thickness of the membrane
    pub half: f64,
    /// rise of the tip out of the plane
    pub camber: f64,
    /// (half width, height) of the veins
    pub vein: (f64, f64),
}

/// Leading and trailing edge at share u of the length, for a wing of width 1: narrow root, broad outer half, round tip.
fn edges(u: f64) -> (f64, f64) {
    let round = |from: f64| (1.0 - ((u - from).max(0.0) / (1.0 - from)).powi(2)).max(0.0).sqrt();
    let t = (u / 0.72).min(1.0);
    let trail = 0.42 + (0.73 * t * t * (3.0 - 2.0 * t) - 0.15) * round(0.72);
    (0.42 * (1.0 - round(0.78)) - 0.07 * (std::f64::consts::PI * u).sin(), trail)
}

/// Share of the length at outline point i of 28: closer together toward the round tip.
fn station(i: usize) -> f64 {
    (std::f64::consts::FRAC_PI_2 * i as f64 / 27.0).sin()
}

impl Wing {
    /// `along`: direction of the leading edge; `normal`: the way the upper face looks.
    pub fn new(root: V3, along: V3, normal: V3, s: &WingShape, veins: &[&[(f64, f64)]]) -> Wing {
        let a = along.unit();
        let n = (normal - a * normal.dot(a)).unit();
        let mut across = n.cross(a);
        if across.dot(v(0.0, 1.0, -0.3)) < 0.0 {
            across = -across;
        }
        let at = |u: f64, w: f64| {
            let (l, t) = edges(u);
            [u * s.len, (l + (t - l) * w) * s.width]
        };
        let outline = (0..28).map(|i| at(station(i), 0.0)).chain((0..28).rev().map(|i| at(station(i), 1.0))).collect();
        let veins = veins.iter().flat_map(|l| l.windows(2).map(|p| (at(p[0].0, p[0].1), at(p[1].0, p[1].1)))).collect();
        Wing { root, frame: M3([a, across, n]), len: s.len, half: s.half, camber: s.camber, outline, veins, vein: s.vein }
    }
    /// The point of the middle surface at the same (u, w) as a vein point.
    pub fn point(&self, u: f64, w: f64) -> V3 {
        let i = (0..28).min_by(|&a, &b| (station(a) - u).abs().total_cmp(&(station(b) - u).abs())).unwrap();
        let (a, b) = (self.outline[i], self.outline[55 - i]);
        self.root + self.frame * v(a[0], a[1] + (b[1] - a[1]) * w, self.camber * u * u)
    }
    pub fn frame(&self) -> M3 {
        self.frame
    }
}

impl Prim for Wing {
    fn bbox(&self) -> (V3, V3) {
        let m = V3::splat(self.half + self.vein.1 + 0.1);
        let w = |q: &[f64; 2], n: f64| self.root + self.frame * v(q[0], q[1], n);
        let all = self.outline.iter().flat_map(|q| [w(q, 0.0), w(q, self.camber)]);
        let (lo, hi) = all.fold((V3::splat(1e9), V3::splat(-1e9)), |(l, h), p| (l.min(p), h.max(p)));
        (lo - m, hi + m)
    }
    fn at(&self, p: V3) -> f64 {
        let q = self.frame.inv(p - self.root);
        let u = (q[0] / self.len).clamp(0.0, 1.0);
        let (n, c) = (q[2] - self.camber * u * u, [q[0], q[1]]);
        let mut half = self.half;
        if n.abs() < 3.0 * self.half {
            let d = self.veins.iter().map(|s| seg2(c, s.0, s.1)).fold(f64::INFINITY, f64::min);
            half += self.vein.1 * (1.0 - (d / self.vein.0).powi(2)).max(0.0);
        }
        (polygon(c, &self.outline) + half).max(0.0).hypot(n) - half
    }
}

/// Middle joint of a two-part limb from `a` to `b` with bones l1, l2, bent toward `pole`. Bones too short to reach are
/// stretched together.
pub fn knee(a: V3, b: V3, l1: f64, l2: f64, pole: V3) -> V3 {
    let (d, dir) = ((b - a).len(), (b - a).unit());
    let k = (d * 1.03 / (l1 + l2)).max(1.0);
    let (l1, l2) = (l1 * k, l2 * k);
    let x = (d * d + l1 * l1 - l2 * l2) / (2.0 * d);
    a + dir * x + (pole - dir * pole.dot(dir)).unit() * (l1 * l1 - x * x).max(0.0).sqrt()
}

/// One leg segment: radii at evenly spaced stations from a to b.
pub fn segment(a: V3, b: V3, radii: &[f64]) -> Tube {
    let pts: Vec<V3> = linspace(0.0, 1.0, radii.len()).map(|t| a + (b - a) * t).collect();
    Tube::new(&pts, radii, true)
}

/// Nearest cell of a hexagonal comb with the given spacing: its row and column, and the distance from (x, y) to its
/// center in the hexagonal measure (spacing / 2 on the wall between two cells).
pub fn hex_cell(x: f64, y: f64, spacing: f64) -> ((i64, i64), f64) {
    let dy = spacing * 0.75f64.sqrt();
    let near = |j: i64| {
        let off = 0.5 * modulo(j as f64, 2.0);
        let i = (x / spacing - off).round();
        let (u, w) = ((x - (i + off) * spacing).abs(), (y - j as f64 * dy).abs());
        ((j, i as i64), u.max(0.5 * u + 0.75f64.sqrt() * w))
    };
    let j = (y / dy).floor() as i64;
    let (a, b) = (near(j), near(j + 1));
    if a.1 <= b.1 { a } else { b }
}

/// Side of a leg's plane, level.
pub fn level_side(d: V3) -> V3 {
    d.cross(UP).unit()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combs_wings_and_knees() {
        assert_eq!(hex_cell(0.1, 0.1, 1.5).0, (0, 0));
        assert!((hex_cell(0.75, 0.0, 1.5).1 - 0.75).abs() < 1e-9); // on the wall
        let sq = [[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]];
        assert!((polygon([1.0, 0.5], &sq) + 0.5).abs() < 1e-9 && (polygon([3.0, 1.0], &sq) - 1.0).abs() < 1e-9);
        let (a, b) = (v(0.0, 0.0, 0.0), v(3.0, 0.0, 0.0));
        let k = knee(a, b, 2.0, 2.5, UP);
        assert!(((k - a).len() - 2.0).abs() < 1e-9 && ((k - b).len() - 2.5).abs() < 1e-9 && k[2] > 0.0);
        let s = WingShape { len: 10.0, width: 3.0, half: 0.35, camber: 0.5, vein: (0.2, 0.1) };
        let w = Wing::new(a, v(1.0, 0.0, 0.0), UP, &s, &[]);
        assert!((w.at(w.point(0.6, 0.5)) + 0.35).abs() < 0.03);
    }
}

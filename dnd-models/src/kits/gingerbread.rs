//! Gingerbread folk: a flat biscuit cut from an outline, with piped icing (`Cookie` of `detailed/candy.py`), and the parts
//! the Guard and the Scout share (`detailed/candy_gingerbread_guard.py`).
use crate::geom::{basis, linspace, v, M3, UP, V3};
use crate::kits::candy::sugar;
use crate::kits::prims::round_edge;
use crate::kits::undead::even;
use crate::noise::{bubbles, Noise3};
use crate::sdf::{add, smax, smin, sub, Cone, Cuboid, Displace, Ellipsoid, Func, Op, Prim, Sphere, Tube};
use crate::Cfg;
use std::sync::Arc;

/// Point (x, z) in the plane of the biscuit.
pub type P2 = (f64, f64);
/// Stroke of an outline: its ends and the radius at each.
pub type Stroke = (P2, P2, f64, f64);

/// Half thickness of a biscuit.
const T: f64 = 1.5;

/// Flat biscuit in the local x-z plane through c (r: local to world) with rounded edges. Its faces have puffed up in the
/// oven, with burst bubbles, crumbs and hairline cracks.
pub struct Cookie {
    pub c: V3,
    pub r: M3,
    strokes: Vec<Stroke>,
    /// Pieces bitten out: center and radius.
    bites: Vec<(P2, f64)>,
    /// How far the legs are bent out of the sheet: the right one forward, the left one back.
    stride: f64,
    crumb: Noise3,
    seed: u64,
    lo: V3,
    hi: V3,
}

impl Cookie {
    pub fn new(c: V3, r: M3, strokes: Vec<Stroke>, stride: f64, bites: &[(P2, f64)], seed: u64) -> Arc<Cookie> {
        let mut k = Cookie { c, r, strokes, bites: bites.to_vec(), stride, crumb: Noise3::new(0.55, seed), seed, lo: c, hi: c };
        let ends = || k.strokes.iter().flat_map(|&(a, b, ra, rb)| [(a, ra), (b, rb)]);
        let x = ends().fold((f64::MAX, f64::MIN), |m, ((x, _), r)| (m.0.min(x - r), m.1.max(x + r)));
        let z = ends().fold((f64::MAX, f64::MIN), |m, ((_, z), r)| (m.0.min(z - r), m.1.max(z + r)));
        let bend = linspace(x.0, x.1, 25).flat_map(|a| linspace(z.0, z.1, 25).map(move |b| (a, b))).map(|(a, b)| k.warp(a, b));
        let y = bend.fold((f64::MAX, f64::MIN), |m, w| (m.0.min(w), m.1.max(w)));
        let corner = |i: usize| {
            let pick = |bit: usize, m: P2| if i >> bit & 1 == 0 { m.0 } else { m.1 };
            c + r * v(pick(0, x), pick(1, (y.0 - T - 0.7, y.1 + T + 0.7)), pick(2, z))
        };
        let (lo, hi) = (1..8).map(corner).fold((corner(0), corner(0)), |b, p| (b.0.min(p), b.1.max(p)));
        (k.lo, k.hi) = (lo - V3::splat(0.4), hi + V3::splat(0.4));
        Arc::new(k)
    }
    fn warp(&self, x: f64, z: f64) -> f64 {
        self.stride * (x / 1.5).tanh() * ((9.5 - z) / 9.5).clamp(0.0, 1.0).powf(1.2)
    }
    fn local(&self, p: V3) -> V3 {
        let q = self.r.inv(p - self.c);
        v(q[0], q[1] - self.warp(q[0], q[2]), q[2])
    }
    /// Distance from the outline in the plane.
    fn outline(&self, x: f64, z: f64) -> f64 {
        let stroke = |&(a, b, ra, rb): &Stroke| {
            let (ux, uz) = (b.0 - a.0, b.1 - a.1);
            let t = (((x - a.0) * ux + (z - a.1) * uz) / (ux * ux + uz * uz + 1e-9)).clamp(0.0, 1.0);
            (x - a.0 - ux * t).hypot(z - a.1 - uz * t) - (ra + (rb - ra) * t)
        };
        let d = self.strokes[1..].iter().fold(stroke(&self.strokes[0]), |d, s| smin(d, stroke(s), 1.2));
        self.bites.iter().fold(d, |d, &((bx, bz), r)| smax(d, r - (x - bx).hypot(z - bz), 0.15))
    }
    /// Point `out` above the front (face -1) or the back (face 1).
    pub fn pt(&self, x: f64, z: f64, out: f64, face: f64) -> V3 {
        self.c + self.r * v(x, self.warp(x, z) + face * (T + out), z)
    }
    /// Bead of icing along the outline, 1 mm inside it.
    pub fn icing(self: &Arc<Cookie>, r: f64, face: f64) -> impl Prim + 'static {
        let k = Arc::clone(self);
        let (lo, hi) = (self.lo, self.hi);
        let bead = move |p: V3| {
            let q = k.local(p);
            // an unsteady hand: the bead swells, thins and wanders
            let hand = k.crumb.at(q * 0.3 + V3::splat(face));
            (k.outline(q[0], q[2]) + 1.0 + 0.16 * hand).hypot(q[1] - face * T) - r * (1.0 + 0.24 * hand)
        };
        Func(bead, lo, hi)
    }
    /// Bead of icing along any path on a face.
    pub fn pipe(&self, cfg: &Cfg, path: &[P2], r: f64, face: f64) -> Tube {
        let line: Vec<V3> = path.iter().map(|&(x, z)| self.pt(x, z, 0.05, face)).collect();
        even(&line, cfg.r_feature(r))
    }
}

impl Prim for Arc<Cookie> {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let q = self.local(p);
        let edge = self.outline(q[0], q[2]);
        let d = round_edge(edge + 0.8, q[1].abs() - T + 0.8, 0.8);
        if d.abs() > 0.6 {
            return 0.9 * d;
        }
        let puff = 0.09 * (self.crumb.at(q * 0.14) + 0.4 * (-edge / 2.5).clamp(0.0, 1.0));
        let crack = (1.0 - self.crumb.at(q * 0.21 + V3::splat(5.0)).abs() / 0.055).max(0.0);
        let crack = crack * (2.5 * self.crumb.at(q * 0.1 + V3::splat(9.0)) + 0.3).clamp(0.0, 1.0);
        let burst = bubbles(1.5, 0.3, (0.2, 0.42), self.seed)(q);
        0.9 * d - puff + 0.05 * self.crumb.at(p) + 0.13 * burst.max(crack)
    }
}

/// Outline of a gingerbread figure, feet at z = 0; the arms by elbow and hand.
pub fn strokes(right: (P2, P2), left: (P2, P2), head: P2) -> Vec<Stroke> {
    let mut out = vec![((0.0, 9.6), (0.0, 14.4), 4.0, 3.5), ((0.0, 14.0), head, 2.0, 2.0), (head, (head.0, head.1 + 0.1), 4.4, 4.4)];
    out.extend([-1.0, 1.0].map(|sx| ((sx * 1.9, 9.0), (sx * 3.1, 2.2), 2.35, 2.2)));
    for (sx, (elbow, hand)) in [(-1.0, right), (1.0, left)] {
        out.extend([((sx * 2.2, 15.2), elbow, 1.9, 1.75), (elbow, hand, 1.75, 1.85)]);
    }
    out
}

/// Candy eye with its pupil at (x, z).
pub fn eye(ck: &Cookie, x: f64, z: f64) -> [Op; 2] {
    let p = ck.pt(x, z, 0.1, -1.0);
    [add(Sphere(p, 0.72), 0.04), sub(Sphere(p + ck.r * v(0.0, -0.75, 0.1), 0.3), 0.05)]
}

/// Icing round the outline, gumdrop buttons, and wavy cuffs between two points on both faces.
pub fn trim(cfg: &Cfg, ck: &Arc<Cookie>, buttons: &[P2], cuffs: &[(P2, P2)]) -> Vec<Op> {
    let mut ops = vec![add(ck.icing(0.36, -1.0), 0.05), add(ck.icing(0.36, 1.0), 0.05)];
    for (i, &(x, z)) in buttons.iter().enumerate() {
        let p = ck.pt(x, z, -0.2, -1.0);
        ops.push(add(sugar(Cone(p, p + ck.r * v(0.0, -0.75, 0.0), 0.95, 0.62), i as u64, 0.06), 0.05));
    }
    for &(a, b) in cuffs {
        for face in [-1.0, 1.0] {
            ops.push(add(ck.pipe(cfg, &zigzag(a, b, 0.4, 4), 0.32, face), 0.04));
        }
    }
    ops
}

/// Icing wrapped over a haft: the biscuit hand grips it.
pub fn mitt(c: V3, r: f64) -> Op {
    add(Ellipsoid(c, v(r, r, 1.15 * r), M3::ID), 0.35)
}

/// Fruit-leather vanes on an arrow, centered on p and pointing along a, at the given parts of a turn from upright.
pub fn vanes(cfg: &Cfg, p: V3, a: V3, half: f64, turns: [f64; 3]) -> [Op; 3] {
    let a = a.unit();
    let m = basis(a, UP);
    let t = cfg.fdm_min(cfg.r_feature(0.25), 0.5);
    turns.map(|u| {
        let (s, c) = (u * std::f64::consts::TAU).sin_cos();
        let out = m.0[0] * s + m.0[1] * c;
        add(Cuboid(p + out * 0.55, v(t, 0.6, half), 0.15, M3([out.cross(a), out, a])), 0.05)
    })
}

/// Pretzel stick from a to b: a baked crust with a few splits and grains of salt.
pub fn pretzel(cfg: &Cfg, a: V3, b: V3, r: f64, seed: u64) -> Vec<Op> {
    let r = cfg.r_haft(r);
    let n = Noise3::with_size(0.9, seed, 24);
    let mut ops = vec![add(Displace(Cone(a, b, r, r), move |p: V3| 0.06 * n.at(p), 0.08), 0.05)];
    if !cfg.fdm {
        let (m, len) = (basis(b - a, UP), (b - a).len());
        for i in 0..(len / 0.8) as usize {
            let (z, t) = (0.5 + 0.8 * i as f64, 2.4 * i as f64 + seed as f64);
            let out = m.0[0] * t.cos() + m.0[1] * t.sin();
            ops.push(add(Cuboid(a + m.0[2] * z + out * r, v(0.2, 0.2, 0.2), 0.05, basis(out, m.0[2] + m.0[0] * 0.6)), 0.02));
        }
    }
    ops
}

/// n points on a circle, angles in degrees.
pub fn arc(c: P2, r: f64, a0: f64, a1: f64, n: usize) -> Vec<P2> {
    linspace(a0, a1, n).map(|a| (c.0 + r * a.to_radians().cos(), c.1 + r * a.to_radians().sin())).collect()
}

/// Wavy line of n half waves from a to b.
fn zigzag(a: P2, b: P2, amp: f64, n: usize) -> Vec<P2> {
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    let l = dx.hypot(dz);
    let wave = |t: f64| amp * (t * n as f64 * std::f64::consts::PI).sin();
    linspace(0.0, 1.0, 6 * n + 1).map(|t| (a.0 + dx * t - dz / l * wave(t), a.1 + dz * t + dx / l * wave(t))).collect()
}

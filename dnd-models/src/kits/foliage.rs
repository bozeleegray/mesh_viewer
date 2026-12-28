//! Leaves, branches in bark, and scattering things over a sculpted surface.
use crate::Cfg;
use crate::geom::{M3, UP, V3, interp, linspace, modulo, v};
use crate::kits::common::{arclen, gradient};
use crate::kits::monster::num::{Cells, interp3};
use crate::kits::parts::bezier_tube_ops;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Field, Func, Op, Prim, smax};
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

/// Pointed leaf blade from p along d (its upper face towards up): bowed, cupped along the midrib, with a raised rib and
/// side veins cut into the blade.
pub fn bowed_leaf(cfg: &Cfg, p: V3, d: V3, up: V3, ln: f64) -> impl Prim + 'static {
    let d = d.unit();
    let n = up.perp(d);
    let m = M3([d.cross(n), n, d]);
    let th = cfg.pick(0.36, 0.56);
    let at = move |q: V3| {
        let V3([a, b, t]) = m.inv(q - p);
        let u = (t / ln).clamp(0.0, 1.0);
        let w = ln * 0.3 * ((PI * u.powf(0.8)).sin().max(0.0).powf(0.8) + 0.12 * (1.0 - u));
        let aa = a.abs();
        let mid = ln * (0.05 * (PI * u).sin() - 0.09 * u * u) + 0.22 * aa;
        let vein = (1.0 - ((t - 0.9 * aa) * 4.6 / ln.sqrt()).sin().abs() / 0.35).clamp(0.0, 1.0);
        let relief = (if aa > 0.12 { 0.07 * vein } else { 0.0 }) - 0.13 * (-(aa / 0.14).powi(2)).exp();
        let face = (b - mid).abs() - th + if b > mid { relief } else { 0.0 };
        smax(face, (aa - w).max((-t - 0.3).max(t - ln)), 0.12) * 0.8
    };
    let e = V3::splat(ln * 0.45 + 0.5);
    Func(at, p.min(p + d * ln) - e, p.max(p + d * ln) + e)
}

/// A branch in furrowed bark (`Bark` of `detailed/twig_blight.py`): ridges that run along it, twist, wander, and are broken
/// by cross cracks.
pub struct Bark {
    p: Vec<V3>,
    t: Vec<V3>,
    u: Vec<V3>,
    s: Vec<f64>,
    r: Vec<f64>,
    cells: Cells,
    ridges: f64,
    twist: f64,
    amp: f64,
    noise: [Noise3; 2],
    knots: Vec<(f64, f64, f64)>,
    lo: V3,
    hi: V3,
}

impl Bark {
    /// Branch through `pts` with the radii `rs`, `ridges` of them round it, their relief `amp` deep.
    pub fn new(cfg: &Cfg, pts: &[V3], rs: &[f64], seed: u64, ridges: usize, amp: f64) -> Bark {
        let raw = spline(pts, 12);
        let along = arclen(&raw);
        let len = along[along.len() - 1];
        let s: Vec<f64> = linspace(0.0, len, ((len / 0.12) as usize).max(8)).collect();
        let p: Vec<V3> = s.iter().map(|&x| interp3(x, &along, &raw)).collect();
        let knots: Vec<f64> = linspace(0.0, 1.0, rs.len()).collect();
        let radii: Vec<f64> = linspace(0.0, 1.0, raw.len()).map(|k| interp(k, &knots, rs)).collect();
        let sharp: Vec<f64> = s.iter().map(|&x| interp(x, &along, &radii)).collect();
        // the radius eased over 9 points
        let weight = |k: usize| (0.5 - 0.5 * (2.0 * PI * k as f64 / 8.0).cos()) / 4.0;
        let near = |i: usize, k: usize| sharp[(i + k).saturating_sub(4).min(sharp.len() - 1)];
        let r: Vec<f64> = (0..sharp.len()).map(|i| (0..9).map(|k| weight(k) * near(i, k)).sum()).collect();
        let t: Vec<V3> = gradient(&p).into_iter().map(V3::unit).collect();
        let mut u = vec![t[0].cross(v(0.31, 0.95, 0.02)).unit()];
        for &t in &t[1..] {
            u.push(u[u.len() - 1].perp(t));
        }
        let m = V3::splat(r.iter().copied().fold(0.0, f64::max) + amp + 0.45);
        let (lo, hi) = p.iter().fold((p[0], p[0]), |(a, b), &q| (a.min(q), b.max(q)));
        let noise = [Noise3::new(1.3, seed), Noise3::new(0.55, seed + 1)];
        let (ridges, amp, cells) = (ridges as f64, amp * cfg.pick(1.0, 0.8), Cells::new(&p, 0.5));
        Bark { p, t, u, s, r, cells, ridges, twist: 0.12, amp, noise, knots: Vec::new(), lo: lo - m, hi: hi + m }
    }
    /// The ridges twist by this many radians a millimeter instead of 0.12.
    pub fn twisted(self, twist: f64) -> Bark {
        Bark { twist, ..self }
    }
    /// With knots, each a raised ring round a sunken heart: (place 0..1, angle, size).
    pub fn knots(self, knots: &[(f64, f64, f64)]) -> Bark {
        Bark { knots: knots.to_vec(), ..self }
    }
}

impl Prim for Bark {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, q: V3) -> f64 {
        let [(i, dist)] = self.cells.nearest::<1>(q);
        let (s, r) = (self.s[i], self.r[i]);
        let d = dist - r;
        if d.abs() >= 1.0 {
            return d * 0.8;
        }
        let w = q - self.p[i];
        let phi = w.dot(self.t[i].cross(self.u[i])).atan2(w.dot(self.u[i]));
        let (a, b) = (self.noise[0].at(q), self.noise[1].at(q));
        let th = 0.5 * self.ridges * (phi + self.twist * s) + 1.1 * a;
        let furrow = 1.0 - th.sin().abs(); // 1 in a furrow
        // cross cracks, staggered from ridge to ridge
        let crack = (1.0 - (1.5 * s + 2.4 * (th / PI).floor() + 1.2 * b).sin().abs() / 0.16).clamp(0.0, 1.0);
        let am = self.amp * (r / 0.9).clamp(0.35, 1.25);
        let mut x = d + am * (furrow.powf(1.6) * 1.15 - 0.3) + 0.35 * am * crack * (1.0 - furrow) + 0.1 * am * b;
        for &(t, angle, size) in &self.knots {
            let dp = modulo(phi - angle + PI, 2.0 * PI) - PI;
            let e = ((s - t * self.s[self.s.len() - 1]) * 0.8).hypot(dp * r) / size;
            x -= 0.34 * size * (-((e - 0.85) / 0.33).powi(2)).exp() - 0.35 * size * (-(e / 0.42).powi(2)).exp();
        }
        x * 0.8
    }
}

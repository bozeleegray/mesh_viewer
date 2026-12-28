//! Parts shared by the Knight, the Berserker and their neighbors: arrows and dressed stones (`knight.py`), dense sheets of
//! cloth and the light crossbow (`assassin.py`), turned cylinders, rings and fists (`beacon_keeper.py`).
use crate::Cfg;
use crate::geom::{M3, UP, V3, interp, linspace, rot, v};
use crate::kits::common::{Blade, Cloud};
use crate::kits::undead::spline;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Op, Prim, Sphere, Tube, add, smax, sub};
use std::f64::consts::PI;

/// Arrow standing in something at p, its shaft running out along d: shaft, nock, three vanes.
pub fn arrow(cfg: &Cfg, f: &mut Field, p: V3, d: V3, ln: f64) {
    let d = d.unit();
    let r = cfg.pick(0.34, 0.54);
    f.add(Cone(p - d * 0.9, p + d * ln, r, r), 0.05);
    let u = d.cross(if d[2].abs() < 0.9 { v(0.3, 0.2, 1.0) } else { v(1.0, 0.3, 0.0) }).unit();
    let w = d.cross(u);
    let cfg = *cfg;
    for i in 0..3 {
        let a = 2.0 * PI * i as f64 / 3.0 + 0.4;
        let o = u * a.cos() + w * a.sin();
        let n = d.cross(o);
        let m = M3([d, n, o]);
        let vane = move |x: V3| {
            let V3([q, w, h]) = m.inv(x - (p + d * (ln - 1.35)));
            let top = interp(q, &[-1.1, -0.5, 0.8, 1.15], &[0.3, 0.95, 1.0, 0.7]);
            smax(w.abs() - cfg.pick(0.31, 0.5), smax(q.abs() - 1.1, (h - top).max(-0.2 - h), 0.1), 0.1) * 0.85
        };
        let c = p + d * (ln - 1.35);
        f.add(Func(vane, c - V3::splat(1.6), c + V3::splat(1.6)), 0.05);
    }
}

/// A finished field as a primitive.
pub struct Sampled(pub Field);

impl Prim for Sampled {
    fn bbox(&self) -> (V3, V3) {
        let g = &self.0;
        let hi = g.lo + V3(g.n.map(|n| g.h * (n as f64 - 1.0)));
        (g.lo + V3::splat(0.4), hi - V3::splat(0.4))
    }
    fn at(&self, p: V3) -> f64 {
        self.0.sample(p)
    }
}

/// Dressed stone with chipped edges.
pub fn block(f: &mut Field, c: V3, e: V3, r: M3, seed: u64) {
    let mut rng = Rng::new(seed);
    let mut o: Vec<Op> = vec![add(Cuboid(c, e, 0.18, r), 0.05)];
    for _ in 0..7 {
        let mut s = V3(std::array::from_fn(|_| rng.choice(&[-1.0, 1.0])));
        let i = rng.integers(0, 3) as usize;
        s.0[i] = rng.uniform(-0.8, 0.8);
        let mut side = s;
        side.0[i] = 0.0;
        let d = (side + rng.normal3(0.0, 1.0) * 0.2).unit();
        let q = c + r * (s.zip(e, |a, b| a * b) + d * 0.55);
        let [a, b, g] = std::array::from_fn(|_| rng.uniform(-50.0, 50.0));
        o.push(sub(Cuboid(q, v(0.75, 0.75, 0.7), 0.05, r * rot(a, b, g)), 0.05));
    }
    let mut g = Field::new(c - V3::splat(4.5), c + V3::splat(4.5), f.h * 1.5);
    g.apply_ops(&o);
    f.add(Sampled(g), 0.06);
}

/// Cloth: a surface given as a dense set of points, thickened to t with a round rim.
pub struct Sheet {
    cloud: Cloud,
    lo: V3,
    hi: V3,
}

impl Sheet {
    pub fn new(pts: Vec<V3>, t: f64) -> Sheet {
        let (lo, hi) = pts.iter().fold((pts[0], pts[0]), |(a, b), q| (a.min(*q), b.max(*q)));
        let m = V3::splat(0.5 * t + 0.6);
        Sheet { cloud: Cloud::new(pts, 0.5 * t, 0.5 * t + 1.2), lo: lo - m, hi: hi + m }
    }
}

impl Prim for Sheet {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        self.cloud.at(p)
    }
}

/// Light crossbow: wrist of the stock at c, bolt along a.
pub fn crossbow(cfg: &Cfg, o: &mut Vec<Op>, c: V3, a: V3, s: f64) {
    let a = a.unit();
    let sd = a.cross(UP).unit();
    let u = sd.cross(a);
    let m = M3([sd, u, a]);
    let at = |x: f64, y: f64, z: f64| c + (a * x + u * y + sd * z) * s;
    let stock = spline(&[at(-2.3, -0.55, 0.0), at(-1.2, -0.1, 0.0), at(0.3, 0.3, 0.0), at(2.0, 0.6, 0.0)], 4);
    let mut rs = vec![0.62 * s; 4];
    rs.extend([0.5 * s; 9]);
    o.push(add(Tube::new(&stock, &rs, false), 0.05));
    o.push(add(Cuboid(at(-2.35, -0.55, 0.0), v(0.42, 0.85, 0.35) * s, 0.2 * s, m), 0.25)); // butt
    o.push(add(Cuboid(at(2.9, 0.72, 0.0), v(0.46, 0.5, 2.3) * s, 0.12 * s, m), 0.1)); // tiller
    if !cfg.fdm {
        o.push(sub(Cone(at(1.6, 1.3, 0.0), at(5.4, 1.3, 0.0), 0.16 * s, 0.16 * s), 0.03)); // bolt groove
    }
    for x in [1.0, 4.6] {
        o.push(add(Cuboid(at(x, 0.72, 0.0), v(0.56, 0.6, 0.18) * s, 0.06 * s, m), 0.04));
    }
    // bow: thick at the tiller, thinner to the nocks, recurved tips
    let prof = [(0.0, 4.95), (1.2, 4.85), (2.4, 4.35), (3.3, 3.75), (3.75, 3.75)];
    for z in [-1.0, 1.0] {
        let q = spline(&prof.map(|(w, x)| at(x, 0.75, z * w)), 4);
        let r: Vec<f64> = linspace(cfg.pick(0.46, 0.6), cfg.pick(0.34, 0.55), q.len()).map(|r| r * s).collect();
        for off in [-0.17, 0.17] {
            let pts: Vec<V3> =
                q.iter().enumerate().map(|(i, p)| *p + u * off * s * (1.0 - 0.6 * i as f64 / q.len() as f64)).collect();
            o.push(add(Tube::new(&pts, &r, false), 0.08));
        }
        o.push(add(Sphere(q[q.len() - 1], cfg.pick(0.36, 0.55) * s), 0.04));
        o.push(add(Tube::new(&[q[q.len() - 3], at(1.35, 1.12, 0.0)], &[cfg.pick(0.29, 0.5) * s; 2], false), 0.04)); // string
    }
    for x in [4.55, 5.0, 5.4] {
        o.push(add(Cuboid(at(x, 0.74, 0.0), v(0.6, 0.66, 0.11) * s, 0.05, m), 0.04)); // lashing
    }
    let r = cfg.pick(0.34, 0.5) * s;
    o.push(add(Cone(at(1.35, 1.0, -0.42), at(1.35, 1.0, 0.42), r, r), 0.05)); // nut
    let r = cfg.pick(0.31, 0.5) * s;
    o.push(add(Cone(at(1.5, 1.32, 0.0), at(5.9, 1.32, 0.0), r, r), 0.03)); // bolt
    o.push(add(Cone(at(5.7, 1.32, 0.0), at(6.9, 1.32, 0.0), cfg.pick(0.42, 0.52) * s, cfg.pick(0.1, 0.45) * s), 0.04));
    let vane = [at(1.6, 1.55, 0.0), at(2.7, 1.45, 0.0)];
    o.push(add(Blade::new(&vane, &[0.42 * s, 0.15 * s], cfg.pick(0.4, 0.9), sd), 0.04)); // fletching
    let stirrup: Vec<V3> = linspace(0.0, PI, 11).map(|t| at(5.1 + 1.25 * t.sin(), 0.45, 0.85 * t.cos())).collect();
    o.push(add(Tube::new(&stirrup, &[cfg.pick(0.31, 0.52) * s; 11], false), 0.05));
    let bar = spline(&[at(1.0, 0.1, 0.0), at(0.2, -0.75, 0.0), at(-0.9, -1.0, 0.0)], 4);
    o.push(add(Tube::new(&bar, &[cfg.pick(0.31, 0.52) * s; 9], false), 0.05)); // trigger bar
}

/// Upright (tapered) cylinder in the local frame k, sizes in local units, its edges rounded by rnd.
pub fn cyl(k: &Local, z0: f64, z1: f64, r0: f64, r1: f64, rnd: f64) -> impl Prim + 'static {
    let (s, r, c) = (k.s, k.r, k.c);
    let m = V3::splat(r0.max(r1) * s + (z1 - z0).abs() * s);
    let mid = k.p(v(0.0, 0.0, (z0 + z1) / 2.0));
    let at = move |p: V3| {
        let q = r.inv(p - c) / s;
        let t = ((q[2] - z0) / (z1 - z0)).clamp(0.0, 1.0);
        let a = q[0].hypot(q[1]) - (r0 + (r1 - r0) * t) + rnd;
        let b = (q[2] - (z0 + z1) / 2.0).abs() - (z1 - z0).abs() / 2.0 + rnd;
        (a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - rnd) * s
    };
    Func(at, mid - m, mid + m)
}

/// Ring round the local z axis, stretched along y by sq; twist > 0 lays that many turns of three-strand rope, amp high,
/// on it.
pub fn ring(k: &Local, z: f64, big: f64, r: f64, twist: f64, amp: f64, sq: f64) -> impl Prim + 'static {
    let (s, m, c) = (k.s, k.r, k.c);
    let e = V3::splat((big + r + amp) * s * sq.max(1.0));
    let at = move |p: V3| {
        let q = m.inv(p - c) / s;
        let (a, b) = (q[0].hypot(q[1] / sq) - big, q[2] - z);
        let mut d = a.hypot(b) - r;
        if twist != 0.0 {
            d = (d - amp * (3.0 * b.atan2(a) + twist * q[1].atan2(q[0])).cos()) * 0.85;
        }
        d * s
    };
    let p = k.p(v(0.0, 0.0, z));
    Func(at, p - e, p + e)
}

/// Four fingers and a thumb round the palm center c. curls: bend at each finger joint in degrees.
#[allow(clippy::too_many_arguments)]
pub fn hand(f: &mut Field, wr: V3, c: V3, fwd: V3, palm: V3, s: f64, curls: [f64; 3], spread: f64, thumb: f64, tcurl: [f64; 2]) {
    let fwd = fwd.unit();
    let pn = (palm - fwd * palm.dot(fwd)).unit();
    let sd = pn.cross(fwd);
    f.add(Cone(wr, c, 1.15 * s, 1.3 * s), 0.4);
    f.add(Ellipsoid(c, v(1.95, 0.95, 1.7) * s, M3([sd, pn, fwd])), 0.35);
    let mut digit = |mut p: V3, d: V3, seg: &[f64], r: f64, cu: &[f64]| {
        let mut a = 0.0;
        for (i, (l, b)) in seg.iter().zip(cu).enumerate() {
            a += b.to_radians();
            let q = p + (d * a.cos() + pn * a.sin()) * *l * s;
            f.add(Cone(p, q, r * s, r * s * 0.94), if i == 0 { 0.2 } else { 0.06 });
            p = q;
        }
    };
    for i in 0..4 {
        let u = i as f64 - 1.5;
        let l = if i == 1 || i == 2 { [1.35, 1.2, 1.0] } else { [1.15, 1.0, 0.85] };
        digit(c + sd * u * 0.98 * s + fwd * 1.1 * s, (fwd + sd * spread * u).unit(), &l, 0.66, &curls);
    }
    digit(c + sd * thumb * 1.4 * s - fwd * 0.4 * s, (fwd * 0.7 + sd * thumb).unit(), &[1.4, 1.2], 0.7, &tcurl);
}

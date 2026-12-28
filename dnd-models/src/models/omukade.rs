//! Omukade, Medium, 25 mm base: the giant centipede of Japanese folklore, wound round Mount Mikami above Lake Biwa,
//! where it preyed on the dragon folk until Fujiwara no Hidesato shot it with an arrow wetted with his spit.
use crate::Built;
use crate::Cfg;
use crate::Manifold;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::V3;
use crate::geom::interp;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::rot;
use crate::geom::tangents;
use crate::geom::v;
use crate::kits::common;
use crate::kits::limbs::limb;
use crate::kits::parts::HardUnion;
use crate::kits::sculpt::step;
use crate::kits::undead::spline;
use crate::noise::Noise2;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Sphere;
use crate::sdf::Tube;
use crate::sdf::add;
use crate::sdf::smax;
use crate::sdf::smin;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
/// length of one body segment
const SEG: f64 = 1.7;
/// height of the mountain above the base top
const SUMMIT: f64 = 9.6;
/// lake level above the base top
const WATER: f64 = 0.42;
const STAIR_X: f64 = -0.4;
/// centre x, y, half span, half width
const BRIDGE: (f64, f64, f64, f64) = (-0.6, -9.35, 4.9, 0.85);

/// Mountain, shore and lake as heights above the base top.
#[derive(Clone)]
struct Land {
    r: f64,
    n1: Noise2,
    n2: Noise2,
    n3: Noise2,
}

impl Land {
    fn new(r_top: f64, seed: u64) -> Land {
        Land { r: r_top - 0.25, n1: Noise2::new(3.0, seed), n2: Noise2::new(0.95, seed + 1), n3: Noise2::new(0.42, seed + 2) }
    }

    fn cone(&self, x: f64, y: f64) -> f64 {
        let r = (x * x + y * y + 0.5).sqrt();
        SUMMIT * (1.03 - r / 10.2).clamp(0.0, 1.0).powf(1.25) + 0.55
    }

    fn ground(&self, x: f64, y: f64) -> f64 {
        let (r, t) = ((x * x + y * y).sqrt(), y.atan2(x));
        let c = self.cone(x, y);
        let m = step(0.6, 2.2, c);
        let rib = (4.5 * t + 1.1 * self.n1.at(x, y) + 0.25 * r).sin().abs(); // ravines running down between sharp ridges
        let h = c + m * (0.55 * (0.5 - rib.powf(0.8)) * step(0.8, 3.0, r) + 0.24 * self.n2.at(x, y));
        let led = h / 0.8 + 0.5 * self.n1.at(x + 7.0, y); // rock ledges
        let h = h + m * 0.17 * (2.0 * PI * led).sin() + 0.07 * self.n3.at(x, y);
        // steps from the torii up to the first coil
        let w = step(0.95, 0.7, (x - STAIR_X).abs()) * step(-4.4, -4.8, y) * step(-8.2, -7.9, y);
        let q = (y + 8.2) / 0.62;
        let st = self.cone(0.0 * x + STAIR_X, -8.2 + 0.62 * (q.floor() + step(0.0, 0.22, q - q.floor()))) + 0.05;
        let h = h * (1.0 - w) + st * w;
        let shore = y + 8.1 + 0.55 * (0.8 * x + 1.0).sin() + 0.5 * self.n1.at(x, y + 5.0) - 0.02 * x * x;
        let h = h * step(-0.5, 0.75, shore) + 0.12 * step(0.75, -0.5, shore);
        h * step(self.r + 0.25, self.r - 0.9, r).powf(0.7)
    }

    fn water(&self, x: f64, y: f64) -> f64 {
        let r = (x * x + y * y).sqrt();
        let u = 0.35 * x + y;
        let w = 0.24 * (1.0 - (2.1 * u + 0.8 * (1.1 * x).sin() + 0.6 * self.n1.at(x, y)).sin().abs()).powf(1.5)
            + 0.03 * self.n2.at(x, y);
        (WATER + w) * step(self.r + 0.25, self.r - 0.8, r).powf(0.5) * f64::from(y < -4.5)
    }

    fn at(&self, x: f64, y: f64) -> f64 {
        self.ground(x, y).max(self.water(x, y))
    }

    fn normal(&self, x: f64, y: f64) -> V3 {
        let e = 0.3;
        let a = |u: f64, vv: f64| self.cone(u, vv);
        v((a(x - e, y) - a(x + e, y)) / (2.0 * e), (a(x, y - e) - a(x, y + e)) / (2.0 * e), 1.0).unit()
    }
}

/// `gaussian_filter1d` along a list of points, `mode="nearest"`.
fn smoothed(pts: &[V3], sigma: f64) -> Vec<V3> {
    let radius = (4.0 * sigma + 0.5) as i64;
    let mut w: Vec<f64> = (-radius..=radius).map(|i| (-0.5 * (i as f64 / sigma).powi(2)).exp()).collect();
    let total: f64 = w.iter().sum();
    w.iter_mut().for_each(|x| *x /= total);
    (0..pts.len() as i64)
        .map(|i| {
            (-radius..=radius)
                .zip(&w)
                .fold(V3::splat(0.0), |s, (j, &w)| s + pts[(i + j).clamp(0, pts.len() as i64 - 1) as usize] * w)
        })
        .collect()
}

/// The body's centre line with its frames, sampled every 0.12 mm; tail first.
struct Spine {
    ll: f64,
    s: Vec<f64>,
    p: Vec<V3>,
    t: Vec<V3>,
    u: Vec<V3>,
    side: Vec<V3>,
    n: usize,
}

impl Spine {
    fn new(hh: f64, land: &Land) -> Spine {
        let (mut pp, mut uu) = (Vec::new(), Vec::new());
        for t in linspace(0.0, 1.0, 26) {
            // up the mountain
            let (a, r) = ((-34.0 + 478.0 * t).to_radians(), 8.75 - 5.75 * t.powf(0.93));
            let (x, y) = (r * a.cos(), r * a.sin());
            let n = land.normal(x, y);
            let z = land.cone(x, y);
            pp.push(v(x, y, z) + n * (1.05 + 0.15 * t));
            uu.push(n);
        }
        for (p, u) in [
            (v(-0.9, 2.95, 9.0), v(0.2, 0.9, 0.5)),
            (v(-1.75, 2.3, 10.8), v(0.0, 1.0, 0.25)),
            (v(-1.3, 1.9, 13.1), v(0.05, 1.0, 0.1)),
            (v(0.1, 1.55, 15.3), v(0.05, 1.0, 0.15)),
            (v(0.75, 0.3, 17.4), v(0.0, 0.8, 0.6)),
            (v(0.5, -1.9, 18.3), v(0.0, 0.1, 1.0)),
        ] {
            pp.push(p);
            uu.push(u.unit());
        }
        let n = pp.len();
        let q = spline(&pp.iter().map(|&p| p + v(0.0, 0.0, hh)).collect::<Vec<_>>(), 24);
        let knots: Vec<f64> = (0..n).map(|i| i as f64).collect();
        let along = |x: &[f64], xs: &[f64], ys: &[V3]| -> Vec<V3> {
            let cols: [Vec<f64>; 3] = std::array::from_fn(|i| ys.iter().map(|u| u[i]).collect());
            x.iter().map(|&x| V3(std::array::from_fn(|i| interp(x, xs, &cols[i])))).collect()
        };
        let k: Vec<f64> = linspace(0.0, n as f64 - 1.0, q.len()).collect();
        let uu = along(&k, &knots, &uu);
        let s = common::arclen(&q);
        let ll = s[s.len() - 1];
        let ss: Vec<f64> = common::arange(0.0, ll, 0.12).collect();
        // evens out the turn from the slope into the rear
        let p = smoothed(&along(&ss, &s, &q), 9.0);
        let t = tangents(&p);
        let u = smoothed(&along(&ss, &s, &uu), 12.0);
        let u: Vec<V3> = u.iter().zip(&t).map(|(&u, &t)| (u - t * u.dot(t)).unit()).collect();
        let side = t.iter().zip(&u).map(|(&t, &u)| t.cross(u)).collect();
        Spine { ll, s: ss, p, t, u, side, n: (ll / SEG) as usize }
    }

    /// Half-width: narrow at the tail, full from the middle on, a little slimmer at the neck.
    fn w(&self, s: f64) -> f64 {
        let t = s / self.ll;
        1.1 + 0.6 * step(0.0, 0.45, t) - 0.18 * step(0.9, 1.0, t)
    }

    fn at(&self, s: f64) -> (V3, V3, V3, V3) {
        let i = (s / 0.12).round_ties_even().clamp(0.0, (self.s.len() - 1) as f64) as usize;
        (self.p[i], self.t[i], self.u[i], self.side[i])
    }
}

/// Lays the trunk into the field f: every voxel near the spine is measured in the spine's own frame, and the
/// plates are cut from that frame's length (s), width (a) and height (b).
fn trunk(cfg: &Cfg, f: &mut Field, sp: &Spine, seed: u64) {
    let tree = common::Sites::new(sp.p.clone(), 0.5);
    let q = 8_usize; // coarse blocks first, so that only voxels near the body are searched
    let (lo, h, n) = (f.lo, f.h, f.n);
    let count: [usize; 3] = std::array::from_fn(|i| n[i].div_ceil(q));
    let mut near = vec![false; count.iter().product()];
    let reach = 3.0 + h * q as f64;
    for i in 0..count[0] {
        for j in 0..count[1] {
            for k in 0..count[2] {
                let g = V3(std::array::from_fn(|a| lo[a] + h * ((q * [i, j, k][a]) as f64 + q as f64 / 2.0)));
                near[(i * count[1] + j) * count[2] + k] = tree.nearest::<1>(g, reach)[0].1 < reach;
            }
        }
    }
    let noise = Noise3::new(0.5, seed);
    let cfg = *cfg;
    f.map(|x, old| {
        let [i, j, k]: [usize; 3] = std::array::from_fn(|a| ((x[a] - lo[a]) / h).round() as usize / q);
        if !near[(i * count[1] + j) * count[2] + k] {
            return old;
        }
        let j = tree.nearest::<1>(x, 8.0)[0].0;
        let vv = x - sp.p[j];
        let along = vv.dot(sp.t[j]);
        let s = sp.s[j] + along;
        let (a, b) = (vv.dot(sp.side[j]), vv.dot(sp.u[j]));
        let (w, aa) = (sp.w(s), a.abs());
        let nz = noise.at(x);
        let ph = modulo(s / SEG, 1.0); // 0 at the hind edge of a plate, 1 at its front edge
        let mid = step(0.08, 0.25, ph) * step(1.0, 0.85, ph);
        let pinch = 0.09 * (2.0 * PI * ph).cos();
        let (cw, ch) = (w * 0.76 - pinch, w * 0.52);
        let core = (((aa / cw).powi(2) + (b / ch).powi(2)).sqrt() - 1.0) * cw.min(ch) * 0.9;
        // belly plates: gently domed shields, a groove at every joint and one down the middle
        let bot = w * (0.62 - 0.1 * (aa / (0.55 * w)).powi(2))
            - 0.05 * (-(a / 0.13).powi(2)).exp()
            - 0.2 * (-(ph.min(1.0 - ph) * SEG / 0.13).powi(2)).exp();
        let belly = smax(smax(-b - bot, aa - w * 0.55, 0.25), b, 0.1);
        // back plates: a bowed slab, its hind lip lifted over the next plate, hind corners drawn out into spines
        let lift = 0.38 * (1.0 - ph).powf(1.5) * step(0.0, 0.16, ph);
        let wide = w * (0.87 + 0.15 * step(0.0, 0.17, ph) * step(1.0, 0.55, ph))
            + cfg.pick(0.26, 0.06) * step(0.0, 0.17, ph) * step(0.5, 0.17, ph);
        let top = w * 0.60 * (1.0 - 0.5 * (aa / w).powf(2.2)) + lift;
        // keel, furrows, pitting
        let top = top + mid * (0.13 * (-(a / 0.17).powi(2)).exp() - 0.11 * (-((aa - 0.42 * w) / 0.13).powi(2)).exp() - 0.02 * nz);
        let rim = 0.08 * (-((aa - wide + 0.17) / 0.12).powi(2)).exp(); // raised side margin
        let th = cfg.pick(0.82, 1.2);
        let plate = smax(smax(b - top - rim, top - lift - th - b, 0.08), aa - wide, 0.16);
        let d = smin(plate.min(belly), core, 0.1) * 0.8;
        let cap = if s < 0.3 {
            0.3 - s
        } else if s > sp.ll - 0.2 {
            s - sp.ll + 0.2
        } else {
            -9.0
        };
        let cap = if j == 0 && along < 0.0 { -along } else { cap };
        f64::from(old.min(smax(d, cap, 0.3)) as f32)
    });
}

/// Jointed leg through the points P (hip, knee, ankle, toe): three podomeres that swell and pinch, and a claw.
fn leg(cfg: &Cfg, ops: &mut Vec<Op>, pp: &[V3], r: f64, claw: V3) {
    let rt = cfg.pick(0.31, 0.54);
    let rs = [r, r * 0.88, r * 0.74, rt];
    let mut segs: Vec<Box<dyn Prim>> = Vec::new();
    for i in 0..pp.len() - 1 {
        let (p, q) = (pp[i], pp[i + 1]);
        let (r0, r1) = (rs[i].max(rt), rs[i + 1].max(rt));
        segs.push(Box::new(limb(&[p, p + (q - p) * 0.42, q], &[r0 * 0.88, (0.6 * r0 + 0.4 * r1) * 1.18, r1 * 0.94], 3)));
    }
    let last = pp[pp.len() - 1];
    segs.push(Box::new(limb(&[last, last + claw], &[rt, cfg.pick(0.27, 0.54)], 2)));
    ops.push(add(HardUnion(segs), 0.06));
}

/// The first two coordinates drawn in to at most r from the axis.
fn keep_within(p: &mut V3, r: f64) {
    let k = 1.0_f64.min(r / p[0].hypot(p[1]).max(1e-6));
    p[0] *= k;
    p[1] *= k;
}

fn legs(cfg: &Cfg, ops: &mut Vec<Op>, sp: &Spine, hh: f64, land: &Land) {
    let rr = land.r - 0.35;
    for i in 1..sp.n {
        let s = (i as f64 + 0.5) * SEG;
        if s > sp.ll - 1.5 {
            break;
        }
        let (p, t, u, sd) = sp.at(s);
        let w = sp.w(s);
        let up = p[2] - hh - land.cone(p[0], p[1]); // height of the body over the slope
        for sx in [-1.0, 1.0] {
            let side = sd * sx;
            let root = p + side * w * 0.68 - u * 0.26 * w;
            let wave = (i as f64 * 1.05 + if sx > 0.0 { 1.0 } else { 0.0 }).sin();
            let r = 0.4 + 0.05 * step(0.0, 0.4, s / sp.ll);
            if up < 2.4 {
                // walking on the mountain
                let ln = 0.85 + 0.2 * step(0.0, 0.4, s / sp.ll);
                let hill = side[0] * p[0] + side[1] * p[1] < 0.0; // the uphill leg lies flatter and reaches further
                let mut toe = p + side * (w + if hill { 1.8 } else { 1.45 } * ln) + t * (0.42 * wave - 0.1);
                keep_within(&mut toe, rr);
                toe[2] = hh + land.at(toe[0], toe[1]) + 0.12;
                let knee = root + side * 0.85 * ln + u * if hill { 0.3 } else { 0.62 } + t * 0.12 * wave;
                let ankle = knee + (toe - knee) * 0.5 + side * 0.22 + u * 0.2;
                leg(cfg, ops, &[root, knee, ankle, toe], r, (toe - ankle).unit() * 0.3);
            } else {
                // reared: fanned out, hooked in at the ends
                let k = root + (side + u * 0.35 + t * (0.3 + 0.2 * wave)).unit() * 1.35;
                let a = k + (side * 0.85 - u * 0.5 + t * (0.1 + 0.25 * wave)).unit() * 1.2;
                let e = a + (side * 0.15 - u + t * (0.3 + 0.2 * wave)).unit() * 1.1;
                leg(cfg, ops, &[root, k, a, e], r + 0.03, (-side * 0.35 - u).unit() * 0.4);
            }
        }
    }
    // last pair: long, trailing along the shore
    let (p, t, _, sd) = sp.at(0.35);
    for (sx, pts) in [
        (1.0, [v(0.5, 0.7, 1.2), v(0.9, 2.1, 1.05), v(0.7, 3.7, 0.0)]),
        (-1.0, [v(0.5, 0.7, 1.15), v(1.4, 1.9, 1.0), v(2.3, 3.1, 0.0)]),
    ] {
        let mut q = vec![p + sd * sx * 0.45];
        for V3([o, back, z]) in pts {
            let mut vv = p + sd * sx * o - t * back;
            keep_within(&mut vv, rr);
            vv[2] = hh + land.at(vv[0], vv[1]) + z + 0.15;
            q.push(vv);
        }
        ops.push(add(limb(&q, &[0.52, 0.5, 0.42, cfg.pick(0.31, 0.56)], 7), 0.12));
    }
}

/// Head in a local frame: -y forward, z up.
fn head(cfg: &Cfg, f: &mut Field, sp: &Spine) -> f64 {
    let m = rot(24.0, 0.0, -7.0);
    let c = sp.p[sp.p.len() - 1] + m * v(0.0, -1.0, 0.05);
    let l = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    let e = |q: V3, r: V3| Ellipsoid(l(q[0], q[1], q[2]), r, m);
    let mut ops = Vec::<Op>::new();
    ops.push(add(e(v(0.0, 0.35, 0.0), v(1.75, 1.75, 0.8)), 0.2)); // shield
    ops.push(add(e(v(0.0, -0.85, -0.05), v(1.3, 1.25, 0.66)), 0.3));
    ops.push(add(e(v(0.0, 0.35, -0.85), v(1.95, 1.45, 0.72)), 0.15)); // plate that carries the venom claws
    ops.push(add(e(v(0.0, -1.1, -0.85), v(0.95, 0.75, 0.4)), 0.15));
    for sx in [-1.0, 1.0] {
        let rt = cfg.pick(0.28, 0.55);
        // venom claw: swollen base, a pinched joint, then a long sickle closing towards the middle
        ops.push(add(
            limb(&[l(sx * 1.45, 0.45, -0.95), l(sx * 2.3, -0.35, -1.05), l(sx * 2.65, -1.2, -1.2)], &[0.9, 1.0, 0.74], 6),
            0.12,
        ));
        ops.push(add(
            limb(
                &[l(sx * 2.65, -1.3, -1.2), l(sx * 2.72, -2.2, -1.4), l(sx * 2.05, -3.45, -1.75), l(sx * 0.8, -4.15, -2.1)],
                &[0.72, 0.66, 0.46, rt],
                7,
            ),
            0.05,
        ));
        ops.push(add(limb(&[l(sx * 2.4, -1.7, -1.2), l(sx * 1.6, -2.05, -1.3)], &[0.4, cfg.pick(0.3, 0.55)], 2), 0.08)); // tooth on the claw
        for x in [0.3, 0.72] {
            // teeth of the front plate
            ops.push(add(
                limb(&[l(sx * x, -1.5, -0.88), l(sx * x * 0.95, -2.15, -1.0)], &[cfg.pick(0.33, 0.5), cfg.pick(0.29, 0.52)], 2),
                0.04,
            ));
        }
        ops.push(add(
            limb(
                &[l(sx * 1.0, -1.4, -0.35), l(sx * 1.2, -2.15, -0.45), l(sx * 0.45, -2.6, -0.5)],
                &[cfg.pick(0.4, 0.56), cfg.pick(0.42, 0.56), cfg.pick(0.3, 0.55)],
                4,
            ),
            0.05,
        )); // mandible
        // brow ridge over a bulging eye
        ops.push(add(
            limb(&[l(sx * 0.5, -1.7, 0.42), l(sx * 1.15, -1.05, 0.62), l(sx * 1.6, -0.1, 0.55)], &[0.26, 0.34, 0.26], 5),
            0.15,
        ));
        ops.push(add(Sphere(l(sx * 1.4, -1.08, 0.16), 0.56), 0.03));
        for (y, z) in [(-0.35, 0.12), (-0.02, 0.0)] {
            ops.push(add(Sphere(l(sx * 1.66, y, z), 0.3), 0.03));
        }
        // antenna: up from the brow, then swept back over the body
        let a = [
            l(sx * 0.62, -1.6, 0.35),
            l(sx * 1.15, -2.5, 1.5),
            l(sx * 2.3, -2.4, 2.9),
            l(sx * 3.8, -1.1, 3.5),
            l(sx * 5.2, 0.7, 2.9),
            l(sx * 6.1, 2.0, 1.7),
        ];
        let qq = spline(&a, 11);
        let rs: Vec<f64> = linspace(0.0, 1.0, qq.len())
            .enumerate()
            .map(|(i, k)| {
                let ring = if !cfg.fdm { 0.055 * f64::from(i % 3 == 0) } else { 0.0 };
                (0.45 - 0.14 * k).max(cfg.pick(0.32, 0.56)) + ring
            })
            .collect();
        ops.push(add(Tube::new(&qq, &rs, true), 0.1));
        ops.push(sub(
            limb(&[l(sx * 0.35, -0.9, 0.72), l(sx * 0.55, 0.3, 0.92), l(sx * 0.4, 1.5, 0.72)], &[0.12, 0.16, 0.12], 4),
            0.07,
        ));
        ops.push(sub(
            limb(&[l(sx * 0.5, 0.55, 0.92), l(sx * 1.1, 0.75, 0.72), l(sx * 1.65, 0.6, 0.35)], &[0.13, 0.13, 0.1], 4),
            0.07,
        ));
    }
    f.apply_ops(&ops);
    l(0.0, 0.35, 0.8)[2]
}

/// The hero's arrow in a joint of the neck, cracks running from it.
fn arrow(cfg: &Cfg, f: &mut Field, sp: &Spine) {
    let (r, t) = (cfg.pick(0.36, 0.6), cfg.pick(0.37, 0.62));
    let (p, _, u, sd) = sp.at(sp.ll - 4.6);
    let p = p + u * 0.6 - sd * 0.45;
    let ax = v(1.0, 0.35, 0.3).unit();
    let e = p + ax * 5.6;
    f.add(Sphere(p + ax * 0.45, 0.62), 0.25);
    f.add(limb(&[p, e], &[r, r], 2), 0.05);
    let c = cfg.pick(0.05, 0.35); // rounding of the vanes' edges
    let b = ax.cross(v(0.0, 0.0, 1.0)).unit();
    let cc = ax.cross(b);
    for j in 0..3 {
        let a = 2.0 * PI * j as f64 / 3.0 + 0.5;
        let vv = b * a.cos() + cc * a.sin();
        let rr = M3([vv, ax.cross(vv), ax]);
        let o = e - ax * 0.95;
        let vane = move |q: V3| {
            let V3([x, y, z]) = rr.inv(q - o);
            let z = z + 0.55 * x; // swept back
            smax(smax(y.abs() - t, z.abs() - 0.95, c), x - 0.95, c).max(-x) * 0.8
        };
        f.add(Func(vane, o - V3::splat(1.9), o + V3::splat(1.9)), 0.05);
    }
}

/// A wind-bent pine: crooked trunk and flat pads of needles.
fn pine(cfg: &Cfg, g: &mut Field, c: V3, h: f64, lean: [f64; 2], rng: &mut Rng) {
    let lean = v(lean[0], lean[1], 0.0);
    let top = c + v(0.0, 0.0, h) + lean * 0.9;
    let m = c + v(0.0, 0.0, h * 0.5) - lean * 0.35;
    g.add(
        limb(
            &[c - v(0.0, 0.0, 0.4), c + v(0.0, 0.0, 0.1), m, top],
            &[cfg.pick(0.5, 0.6), cfg.pick(0.42, 0.58), cfg.pick(0.36, 0.57), cfg.pick(0.34, 0.57)],
            5,
        ),
        0.1,
    );
    let a0 = lean[1].atan2(lean[0]);
    for (j, (q, rad, off)) in [(0.5, 0.95, 0.75), (0.76, 0.82, 0.6), (1.03, 0.72, 0.1)].into_iter().enumerate() {
        let a = a0 + PI * j as f64 + rng.uniform(-0.5, 0.5); // pads on alternate sides of the trunk
        let base = m + (top - m) * (q - 0.5) * 2.0;
        let d = v(a.cos(), a.sin(), 0.0);
        let o = base + d * off * rad;
        let n = v(-d[1], d[0], 0.0);
        g.add(limb(&[base - v(0.0, 0.0, 0.25), o - v(0.0, 0.0, 0.1)], &[cfg.pick(0.34, 0.57); 2], 2), 0.1);
        if cfg.fdm {
            // one plain cushion: creases between tufts would be too fine
            g.add(Ellipsoid(o, v(1.05 * rad, 1.05 * rad, 0.55), M3::ID), 0.3);
            continue;
        }
        for i in 0..7 {
            // a flat cloud of tufts, longer than wide
            let b = i as f64 * 2.0 * PI / 7.0 + j as f64;
            let u = (d * b.cos() * 0.78 + n * b.sin() * 0.58) * rad;
            g.add(
                Ellipsoid(o + u + v(0.0, 0.0, rng.uniform(-0.06, 0.06)), v(0.36 * rad + 0.03, 0.36 * rad + 0.03, 0.34), M3::ID),
                0.07,
            );
        }
        g.add(Ellipsoid(o + v(0.0, 0.0, 0.1), v(0.75 * rad, 0.75 * rad, 0.42), M3::ID), 0.1);
    }
}

fn torii(cfg: &Cfg, g: &mut Field, x: f64, y: f64, z: f64) {
    let r = cfg.pick(0.35, 0.55);
    let (w, h, lh) = if cfg.fdm { (1.35, 3.5, 0.55) } else { (1.25, 2.9, 0.38) };
    let mut segs: Vec<Box<dyn Prim>> = Vec::new();
    for s in [-1.0, 1.0] {
        segs.push(Box::new(limb(&[v(x + s * (w + 0.12), y, z - 0.4), v(x + s * (w - 0.08), y, z + h)], &[r + 0.05, r], 2)));
    }
    for s in [-1.0, 1.0] {
        segs.push(Box::new(Ellipsoid(v(x + s * (w + 0.1), y, z + 0.05), v(0.55, 0.55, 0.3), M3::ID)));
    }
    if !cfg.fdm {
        // tie beam and name tablet; FDM has no room for them under the lintel
        segs.push(Box::new(Cuboid(v(x, y, z + 2.0), v(w + 0.42, r, r), 0.05, M3::ID)));
        segs.push(Box::new(Cuboid(v(x, y, z + 2.5), v(0.33, r * 0.95, 0.5), 0.05, M3::ID)));
    }
    g.add(HardUnion(segs), 0.05);
    let cfg = *cfg;
    let lintel = move |p: V3| {
        let u = (p[0] - x) / (w + 0.95);
        let zz = p[2] - (z + h + 0.12) - 0.4 * u.abs().powf(2.4); // ends curve up
        let step = if cfg.fdm { 0.0 } else { 0.13 * f64::from(zz > 0.02) };
        ((p[1] - y).abs() - r - 0.06 - step).max(zz.abs() - lh).max((p[0] - x).abs() - w - 0.72 - cfg.pick(0.35, 0.0) * zz) * 0.8
    };
    g.add(Func(lintel, v(x - 2.4, y - 0.9, z + 2.4), v(x + 2.4, y + 0.9, z + 5.0)), 0.0);
}

/// The long bridge of Seta: planked arch, railings with onion-shaped finials, piles in the water.
fn bridge(cfg: &Cfg, g: &mut Field, h: f64) {
    let (x, y, l, w) = BRIDGE;
    let arc = move |xx: f64| h + 0.75 + 1.15 * (1.0 - ((xx - x) / l).powi(2));
    let cfg = *cfg;
    let deck = move |p: V3| {
        let a = arc(p[0]);
        let plank = 0.07 * (-((modulo((p[0] - x) / 0.62, 1.0) - 0.5) / 0.12).powi(2)).exp();
        ((p[2] - a).abs() - cfg.pick(0.42, 0.58) + plank).max((p[1] - y).abs() - w - 0.2).max((p[0] - x).abs() - l) * 0.85
    };
    g.add(Func(deck, v(x - l, y - w - 0.3, h - 0.2), v(x + l, y + w + 0.3, h + 2.6)), 0.0);
    let (rp, rr) = (cfg.pick(0.36, 0.55), cfg.pick(0.33, 0.55));
    for s in [-1.0, 1.0] {
        let yy = y + s * (w - 0.05);
        let pts: Vec<V3> = linspace(x - l + 0.35, x + l - 0.35, 19).map(|q| v(q, yy, arc(q) + 1.05)).collect();
        g.add(Tube::new(&pts, &[rr; 19], false), 0.04);
        if cfg.fdm {
            // solid parapet in place of an open railing
            let wall = move |p: V3| {
                ((p[1] - yy).abs() - 0.55)
                    .max((p[0] - x).abs() - l + 0.35)
                    .max((p[2] - arc(p[0]) - 1.05).max(arc(p[0]) - 0.2 - p[2]))
                    * 0.85
            };
            g.add(Func(wall, v(x - l, yy - 0.6, h), v(x + l, yy + 0.6, h + 3.2)), 0.04);
        }
        for q in linspace(x - l + 0.35, x + l - 0.35, cfg.choose(6, 4)) {
            let z = arc(q);
            g.add(limb(&[v(q, yy, z), v(q, yy, z + 1.3)], &[rp, rp], 2), 0.04);
            g.add(Ellipsoid(v(q, yy, z + 1.55), v(rp + 0.1, rp + 0.1, cfg.pick(0.36, 0.6)), M3::ID), 0.05);
        }
        for q in [x - 1.7, x + 1.7] {
            g.add(limb(&[v(q, yy, h - 0.3), v(q, yy, arc(q))], &[rp + 0.05; 2], 2), 0.08);
        }
    }
    for s in [-1.0, 1.0] {
        // stone abutments
        g.add(Cuboid(v(x + s * (l - 0.1), y, h + 0.35), v(0.6, w + 0.35, 0.75), 0.15, M3::ID), 0.12);
    }
}

fn scene(cfg: &Cfg, hh: f64, r_top: f64, land: &Land, sp: &Spine, seed: u64) -> Result<Manifold> {
    let mut rng = Rng::new(seed);
    let mut g = Field::new(v(-r_top, -r_top, hh - 0.6), v(r_top, r_top, hh + 14.5), cfg.vox(cfg.pick(0.09, 0.095)));
    let ground = land.clone();
    g.add(
        Func(
            move |p: V3| (p[2] - hh - ground.at(p[0], p[1])) * 0.6,
            v(-r_top, -r_top, hh - 0.6),
            v(r_top, r_top, hh + SUMMIT + 1.6),
        ),
        0.0,
    );
    torii(cfg, &mut g, STAIR_X, -7.55, hh + land.at(STAIR_X + 1.2, -7.4));
    bridge(cfg, &mut g, hh);
    // pines wherever the coils leave room
    let mut put: Vec<V3> = Vec::new();
    for _ in 0..6000 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(1.0, land.r - 1.3));
        let (x, y) = (r * a.cos(), r * a.sin());
        let c = v(x, y, hh + land.at(x, y));
        let h = rng.uniform(2.3, 3.2);
        if r < 4.5 && (y > 0.0 || x > -1.2 || put.iter().filter(|q| q[0].hypot(q[1]) < 4.5).count() >= 2) {
            continue; // two on the summit, clear of the reared body
        }
        if (y < -7.0 && x.abs() < 7.0) || ((x - STAIR_X).abs() < 2.0 && y < -3.5) || land.at(x, y) < 0.6 {
            continue;
        }
        let clear =
            [0.3, 0.5 * h, h].into_iter().map(|z| common::nearest(&sp.p, c + v(0.0, 0.0, z)).1).fold(f64::INFINITY, f64::min);
        if clear < 2.75 || put.iter().any(|&q| (c - q).len() < 2.1) {
            continue;
        }
        put.push(c);
        let lean = [a.cos() * 0.35 + rng.uniform(-0.3, 0.3), a.sin() * 0.35 + rng.uniform(-0.3, 0.3)];
        pine(cfg, &mut g, c, h, lean, &mut rng);
        if put.len() == 14 {
            break;
        }
    }
    for _ in 0..26 {
        // rocks along the shore and the foot
        let (a, s) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.35, 0.8));
        let r = rng.uniform(9.0, land.r - 0.9);
        let (x, y) = (r * a.cos(), r * a.sin());
        if y < -7.6 && x.abs() < 6.5 {
            continue;
        }
        let (rx, ry) = (rng.uniform(-25.0, 25.0), rng.uniform(-25.0, 25.0));
        let turn = rot(rx, ry, rng.uniform(0.0, 180.0));
        g.add(Cuboid(v(x, y, hh + land.at(x, y)), v(1.0, 0.8, 0.6) * s, 0.14, turn), 0.1);
    }
    g.map(|p, d| {
        let lim = (hh - 0.5 - p[2]).max((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.25));
        d.max(lim)
    });
    Ok(g.to_solid()?.simplify(cfg.vox(0.006)))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 5151;
    let (r, h, r_top) = base_dims(DIAM);
    let land = Land::new(r_top, seed);
    let sp = Spine::new(h, &land);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.4), v(r_top, r_top, h + 25.0), cfg.vox(cfg.pick(0.082, 0.088)));
    trunk(cfg, &mut f, &sp, seed);
    let mut ops = Vec::<Op>::new();
    legs(cfg, &mut ops, &sp, h, &land);
    f.apply_ops(&ops);
    let head_top = head(cfg, &mut f, &sp) - h;
    arrow(cfg, &mut f, &sp);
    f.within(r - 0.2);
    let base = textured_base(DIAM, Style::Rocky, seed, cfg)?;
    // merges flat faces, under 0.01 mm off
    let m = base.union(&scene(cfg, h, r_top, &land, &sp, seed)?).union(&f.to_solid()?.simplify(cfg.vox(0.006)));
    figure(common::largest(m), &[("head_top", head_top)])
}

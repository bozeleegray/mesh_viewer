//! Rice-Wine Brewer (#1705), Medium NPC, 25 mm base: from a plank step he drives the long paddle down through the mash with
//! his whole weight, and the foam comes over the rim. The brewery cat sleeps on the finished cask.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::city::brows;
use crate::kits::folk::*;
use crate::kits::human::bare_foot_ops;
use crate::kits::rustic::{arm, Hold};
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
/// Top of the plank step over the base top.
const STEP: f64 = 2.3;
/// Middle of the vat, its radius at the rim, the height of the rim and of the mash in it.
const VAT: V3 = v(1.8, -2.8, H);
const RIM: f64 = 4.9;
const HIGH: f64 = 6.3;
const MASH: f64 = 5.5;
const SIDES: [f64; 2] = [-1.0, 1.0];

// ---------------------------------------------------------------- frames

/// As he stands on the step: -Y toward the vat, x > 0 his left.
fn stand() -> Local {
    Local(at(-2.6, 4.8, STEP), rot(0.0, 0.0, 30.0), 1.0)
}
/// Trunk, z from the soles, bent into the push.
fn trunk() -> Local {
    let b = stand();
    let m = b.r * rot(11.0, 0.0, 0.0);
    Local(b.p(0.0, 0.4, 8.9) - m * v(0.0, 0.0, 8.9), m, 1.0)
}
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.8, 19.4), stand().r * rot(14.0, -4.0, 8.0), 0.97)
}
/// The two fists on the paddle.
fn low() -> V3 {
    stand().p(0.3, -5.9, 10.4)
}
fn high() -> V3 {
    stand().p(-1.1, -4.9, 14.7)
}
/// Where the paddle goes through the mash.
fn plunge() -> V3 {
    let (a, d) = (low(), (high() - low()).unit());
    a - d * ((a[2] - H - MASH) / d[2])
}

// ---------------------------------------------------------------- vat and paddle

fn vat(cfg: &Cfg) -> Vec<Op> {
    let k = |x: f64, y: f64, z: f64| VAT + v(x, y, z);
    // staves; the vat is a little narrower at the foot
    let n = cfg.pick(22.0, 14.0);
    let deep = cfg.pick(0.12, 0.16);
    let side = |z: f64| RIM - 0.45 * (1.0 - z / HIGH);
    let wall = move |p: V3| {
        let q = p - VAT;
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let seam = deep * ((0.5 * n * a).cos().abs() * -7.0).exp();
        let r1 = RIM - 0.45 * (1.0 - q[2] / HIGH);
        smax(r - r1 + seam, (r1 - 0.75 - r).max(q[2] - HIGH), 0.12)
    };
    let e = RIM + 0.3;
    let mut o = vec![add(Func(wall, k(-e, -e, -0.4), k(e, e, HIGH + 0.2)), 0.0)];
    // mash: it swirls round the paddle
    let c = plunge() - VAT;
    let wave = cfg.pick(0.13, 0.16);
    let mash = move |p: V3| {
        let q = p - VAT;
        let (x, y) = (q[0] - c[0], q[1] - c[1]);
        let d = x.hypot(y);
        let swirl = wave * (TAU * d / 1.7 - y.atan2(x)).cos() * (1.0 - d / 9.0);
        (q[2] - MASH - swirl).max(q[0].hypot(q[1]) - RIM + 0.4) * 0.8
    };
    o.push(add(Func(mash, k(-e, -e, -0.4), k(e, e, MASH + 0.4)), 0.05));
    // hoops of plaited bamboo
    for z in [1.1, 3.0, 4.9] {
        let r = side(z) + 0.05;
        let t = cfg.pick(0.27, 0.4);
        if cfg.fdm {
            o.push(add(hoop(k(0.0, 0.0, z), UP, r, 0.5), 0.05));
        } else {
            for h in [0.0, PI] {
                let line: Vec<V3> = linspace(0.0, TAU, 121).map(|a| k(r * a.cos(), r * a.sin(), z + 0.24 * (14.0 * a + h).cos())).collect();
                o.push(add(crate::sdf::Tube::new(&line, &[t; 121], true), 0.03));
            }
        }
    }
    // foam: a heap where the paddle goes in, bubbles along the rim
    let p = plunge();
    for i in 0..cfg.choose(15, 9) {
        let (a, r) = (2.4 * i as f64 + 0.4, 0.75 + 0.42 * (i as f64).sqrt());
        let s: f64 = 0.62 - 0.12 * (i % 3) as f64;
        let q = p + v(r * a.cos(), r * a.sin(), 0.12);
        if (q - VAT).with_z(0.0).len() < RIM - 1.0 {
            o.push(add(Sphere(q, cfg.pick(s, s.max(0.55))), 0.1));
        }
    }
    for (i, a) in linspace(-2.6, 0.2, cfg.choose(10, 6)).enumerate() {
        let s = [0.55, 0.42, 0.62][i % 3];
        o.push(add(Sphere(k(3.7 * a.cos(), 3.7 * a.sin(), MASH + 0.2), cfg.pick(s, s.max(0.52))), 0.1));
    }
    // and where it runs down outside, toward the viewer
    for (deg, end, w) in [(-112.0f64, 3.5, 0.62), (-90.0, 1.9, 0.72), (-70.0, 4.1, 0.56)] {
        let (s, c) = deg.to_radians().sin_cos();
        let on = |r: f64, z: f64| k(r * c, r * s, z);
        let line = [on(3.6, MASH + 0.2), on(RIM - 0.5, HIGH + 0.25), on(RIM + 0.15, HIGH - 0.1), on(side(0.5 * (HIGH + end)) + 0.2, 0.5 * (HIGH + end)), on(side(end) + 0.25, end)];
        o.push(add(curve(&line, &[w, w, 0.9 * w, 0.75 * w, w]), 0.12));
        o.push(add(Sphere(on(RIM - 0.2, HIGH + 0.45) + v(-s, c, 0.0) * 0.5, 0.52), 0.1));
    }
    o
}

/// The long paddle: a pole, and where it dips into the mash the shoulders of its blade.
fn paddle(cfg: &Cfg) -> Vec<Op> {
    let d = (high() - low()).unit();
    let r = cfg.r_haft(0.5);
    let p = plunge();
    let m = basis(d, stand().dir(1.0, 0.0, 0.0));
    let mut o = vec![
        add(Cone(p - d * 2.0, high() + d * 1.6, r, r), 0.04),
        add(Sphere(high() + d * 1.6, r + 0.1), 0.05),
        add(Cuboid(p - d * 0.7, v(cfg.pick(0.36, 0.5), 1.25, 1.6), 0.2, m), 0.15),
    ];
    // splashes thrown up by the last stroke
    for (a, h) in cfg.choose(vec![(0.4, 1.5), (1.9, 1.1), (3.4, 1.7), (4.9, 1.2)], vec![(1.0, 1.3), (3.6, 1.5)]) {
        let x = v(f64::cos(a), f64::sin(a), 0.0);
        o.push(add(curve(&[p + x * 1.0, p + x * 1.35 + UP * (0.6 * h), p + x * 1.8 + UP * h], &[0.5, cfg.pick(0.33, 0.5), cfg.pick(0.36, 0.52)]), 0.15));
    }
    o
}

// ---------------------------------------------------------------- base

/// Plank on two blocks.
fn step(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let mut o = vec![add(b.cuboid([-0.1, -0.65, -0.4], [3.6, 2.4, 0.4], 0.12), 0.04)];
    for x in [-2.6, 2.4] {
        o.push(add(b.cuboid([x, -0.65, -1.5], [0.65, 2.0, 0.95], 0.12), 0.05));
    }
    if !cfg.fdm {
        for y in [-2.3, -1.2, -0.1, 0.9] {
            o.push(sub(b.tube(&[[-3.6, y, 0.0], [-1.2, y + 0.14, 0.0], [1.4, y - 0.08, 0.0], [3.4, y, 0.0]], &[0.09]), 0.03));
        }
        for x in SIDES {
            o.push(add(b.sphere([-0.1 + 2.5 * x, 1.3, 0.0], 0.24), 0.03));
        }
    }
    o
}

const CASK: V3 = v(-7.2, -4.0, H + 0.2);

/// Finished cask wrapped in a straw mat and bound with rope, the cat on its lid.
fn cask(cfg: &Cfg) -> Vec<Op> {
    let c = |x: f64, y: f64, z: f64| CASK + v(x, y, z);
    let top = 4.7;
    let belly = |z: f64| 2.45 + 0.32 * (PI * z / 4.7).sin();
    let reed = cfg.pick(0.09, 0.12);
    let n = cfg.pick(40.0, 20.0);
    let mat = move |p: V3| {
        let q = p - CASK;
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let r1 = 2.45 + 0.32 * (PI * q[2].clamp(0.0, 4.7) / 4.7).sin();
        smax(r - r1 - reed * (n * a).cos(), q[2] - 4.7, 0.3) * 0.8
    };
    let mut o = vec![add(Func(mat, c(-3.1, -3.1, -0.4), c(3.1, 3.1, 4.9)), 0.03)];
    // rope: two bands and the zigzag between them
    let t = cfg.pick(0.33, 0.46);
    for z in [0.75, 3.95] {
        o.push(add(hoop(c(0.0, 0.0, z), UP, belly(z) + 0.12, t), 0.04));
    }
    let k = cfg.choose(7, 5);
    for i in 0..k {
        let (a, w) = (TAU * i as f64 / k as f64, TAU / k as f64);
        for (a0, a1) in [(a, a + 0.5 * w), (a + w, a + 0.5 * w)] {
            let q = |u: f64| {
                let (s, c1) = (a0 + (a1 - a0) * u).sin_cos();
                let z = 0.75 + 3.2 * u;
                c((belly(z) + 0.1) * c1, (belly(z) + 0.1) * s, z)
            };
            o.push(add(curve(&[q(0.0), q(0.33), q(0.67), q(1.0)], &[t]), 0.04));
        }
    }
    // the maker's label: a cup under a wave
    let front = v(0.25, -1.0, 0.0).unit();
    let l = Local(c(0.0, 0.0, 2.35) + front * 2.62, M3([UP.cross(front), front * -1.0, UP]), 1.0);
    o.push(add(l.cuboid([0.0, 0.0, 0.0], [1.0, 0.42, 1.15], 0.1), 0.05));
    let r = cfg.pick(0.14, 0.2);
    o.push(sub(l.tube(&[[-0.6, -0.42, 0.05], [-0.4, -0.42, -0.6], [0.4, -0.42, -0.6], [0.6, -0.42, 0.05]], &[r]), 0.03));
    o.push(sub(l.tube(&[[-0.7, -0.42, 0.5], [-0.3, -0.42, 0.75], [0.2, -0.42, 0.45], [0.7, -0.42, 0.7]], &[r]), 0.03));
    // lid and cat
    o.push(add(Disc(c(0.0, 0.0, top - 0.3), c(0.0, 0.0, top + 0.25), 2.05, 0.1), 0.05));
    o.extend(sleeping_cat(cfg, &Local(c(0.05, 0.1, top + 0.1), rot(0.0, 0.0, -18.0), cfg.pick(0.74, 0.86))));
    o
}

/// Ball of cedar twigs under a little roof on a post: green when the wine is new.
fn cedar(cfg: &Cfg) -> Vec<Op> {
    let foot = at(8.4, 4.6, 0.0);
    let p = |x: f64, y: f64, z: f64| foot + v(x, y, z);
    let (top, c) = (12.6, p(-2.7, -0.2, 9.2));
    let mut o = vec![
        add(Cuboid(p(0.0, 0.0, 0.5 * top), v(0.6, 0.6, 0.5 * top + 0.4), 0.12, M3::ID), 0.05),
        add(Cuboid(p(-1.7, -0.1, top - 0.9), v(2.4, 0.45, 0.45), 0.1, M3::ID), 0.05),
        add(Cone(p(-0.2, 0.0, top - 3.0), p(-1.7, -0.1, top - 1.0), 0.42, 0.42), 0.08),
    ];
    for (i, a) in round(4, 0.6).enumerate() {
        let r = 0.8 + 0.05 * i as f64;
        o.push(add(boulder(p(0.85 * a.cos(), 0.85 * a.sin(), 0.35), v(r, 0.85 * r, 0.75), rot(0.0, 0.0, a.to_degrees()), 1705 + i as u64), 0.08));
    }
    // roof over the ball
    for s in SIDES {
        o.push(add(Cuboid(p(-1.7, -0.1 + 0.95 * s, top + 0.1), v(2.9, 1.25, cfg.pick(0.3, 0.45)), 0.08, rot(-28.0 * s, 0.0, 0.0)), 0.05));
    }
    o.push(add(Cone(p(-4.5, -0.1, top + 0.6), p(1.1, -0.1, top + 0.6), 0.42, 0.42), 0.05));
    // cord, ball, twigs clipped round
    o.push(add(Cone(c + UP * 1.5, v(c[0], foot[1] - 0.1, foot[2] + top - 0.9), cfg.pick(0.42, 0.5), cfg.pick(0.42, 0.5)), 0.08));
    o.push(add(Sphere(c, 1.95), 0.05));
    let n = cfg.choose(90, 34);
    for i in 0..n {
        let z = 1.0 - (2.0 * i as f64 + 1.0) / n as f64;
        let (s, w) = ((1.0 - z * z).sqrt(), 2.39996 * i as f64);
        let d = v(s * w.cos(), s * w.sin(), z);
        o.push(add(Sphere(c + d * 1.92, cfg.pick(0.32, 0.5)), 0.05));
    }
    o
}

// ---------------------------------------------------------------- the brewer

fn legs(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let mut o = Vec::new();
    for (s, x, y, turn) in [(1.0, 1.5, 0.05, 8.0), (-1.0, -1.5, 0.75, -24.0)] {
        let f = b.r * rot(0.0, 0.0, turn) * v(0.0, -1.0, 0.0);
        let (k, a) = two_bone(t.p(1.05 * s, 0.05, 8.7), b.p(x, y, 1.55), 4.3, 4.1, f);
        let d = (a - k).unit();
        // close-fitting work trousers to the calf
        o.push(add(union![0.4; Cone(t.p(1.05 * s, 0.05, 8.7), k, 1.45, 1.1), Cone(k, mix(k, a, 0.35), 1.1, 1.08), Cone(mix(k, a, 0.35), mix(k, a, 0.72), 1.08, 0.8)], 0.3));
        o.push(add(hoop(mix(k, a, 0.7), d, 0.76, cfg.pick(0.27, 0.38)), 0.05));
        o.push(add(Cone(mix(k, a, 0.7), a, 0.68, 0.62), 0.1));
        // straw sandals: a sole wound of cord, a loop over the instep
        let sole = 0.42;
        let (foot, toes) = bare_foot_ops(cfg, a, f, H + STEP + sole, 0.88, 1.0);
        let m = Local(v(a[0], a[1], H + STEP), M3([UP.cross(f), f * -1.0, UP]), 1.0);
        o.push(add(union![0.3; m.ell([0.0, 0.25, 0.22], [0.92, 1.0, 0.36]), m.ell([0.0, -1.9, 0.22], [1.08, 1.35, 0.36]), m.cuboid([0.0, -0.8, 0.22], [0.78, 1.2, 0.3], 0.15)], 0.03));
        o.extend(foot);
        o.extend(toes);
        for e in SIDES {
            o.push(add(m.tube(&[[0.0, -2.55, 0.95], [e * 0.5, -1.75, 1.18], [e * 0.85, -0.7, 0.85], [e * 0.8, 0.2, 0.5]], &[cfg.pick(0.28, 0.42)]), 0.06));
        }
        if !cfg.fdm {
            for y in linspace(-2.8, 0.9, 9) {
                o.push(sub(m.cone([-1.25, y, 0.2], [-0.95, y, 0.2], 0.09, 0.09), 0.03));
                o.push(sub(m.cone([1.25, y, 0.2], [0.95, y, 0.2], 0.09, 0.09), 0.03));
            }
        }
    }
    o
}

/// Short work jacket crossed in front, a narrow sash, the cord that ties the sleeves back, the tasting cup.
fn jacket(cfg: &Cfg) -> Vec<Op> {
    let (b, t, l) = (stand(), trunk(), head_frame());
    let g = Gown {
        rows: vec![[6.7, 2.95, 2.6, 0.0, 0.1], [8.2, 2.55, 2.25, 0.0, 0.1], [9.8, 2.2, 1.85, 0.0, 0.05], [11.2, 2.12, 1.75, 0.0, 0.0], [13.4, 2.5, 1.9, 0.0, -0.05], [15.0, 2.6, 1.75, 0.0, 0.1], [16.2, 1.85, 1.4, 0.0, 0.2], [17.0, 1.2, 1.1, 0.0, 0.15]],
        folds: |a: f64, z: f64| ((10.0 - z) / 3.0).clamp(0.0, 1.0) * 0.16 * (7.0 * a + 0.8).cos() + 0.05 * (4.0 * a + 1.3 * z).cos(),
        frame: t,
    };
    let waist = 10.5;
    let edge = cfg.pick(0.34, 0.46);
    let mut trim = vec![
        add(g.band(-180.0, 180.0, 6.95, 0.0, cfg.pick(0.32, 0.44)), 0.08),
        add(g.band(-180.0, 180.0, waist, 0.02, cfg.pick(0.5, 0.56)), 0.06),
        add(g.band(-180.0, 180.0, waist + 0.6, 0.0, cfg.pick(0.4, 0.5)), 0.1),
        // collar: the left side lies over the right one
        add(curve(&g.line(&[(120.0, 16.3), (72.0, 16.2), (38.0, 15.3), (8.0, 13.2), (-22.0, 11.4)], 0.08), &[edge]), 0.08),
        add(curve(&g.line(&[(-120.0, 16.3), (-72.0, 16.2), (-38.0, 15.3), (-14.0, 13.9)], 0.02), &[edge]), 0.08),
        add(curve(&g.line(&[(-26.0, 9.7), (-30.0, 8.2), (-33.0, 6.9)], 0.02), &[edge]), 0.08),
    ];
    // crest on the back: a cup in a ring
    let (p, n) = g.on(180.0, 14.0, 0.02);
    trim.push(add(hoop(p, n, 1.0, cfg.pick(0.24, 0.34)), 0.05));
    trim.push(add(Ellipsoid(p, v(0.5, cfg.pick(0.26, 0.36), 0.38), basis(UP, n)), 0.05));
    for s in SIDES {
        // cord crossed on the back, round the shoulders
        let r = cfg.pick(0.31, 0.45);
        trim.push(add(t.tube(&[[s * 1.9, -1.5, 15.2], [s * 2.05, -0.3, 16.1], [s * 1.4, 1.35, 15.9], [0.0, 1.95, 15.6 - 0.2 * s], [-s * 1.6, 1.75, 13.6], [-s * 2.55, 0.5, 13.2]], &[r]), 0.08));
        trim.push(add(t.tube(&[[s * 1.9, -1.5, 15.2], [s * 2.6, -1.35, 13.9], [s * 2.6, 0.0, 13.2]], &[r]), 0.08));
    }
    // sash knot at the left hip
    let (p, n) = g.on(62.0, waist + 0.2, 0.35);
    trim.push(add(Ellipsoid(p, v(0.7, 0.5, 0.6), basis(UP, n)), 0.1));
    for (dx, len) in [(-0.35, 2.7), (0.4, 2.1)] {
        let x = UP.cross(n) * dx;
        trim.push(add(curve(&[p, p + x - UP * (0.5 * len) + n * 0.2, p + x * 1.6 - UP * len + n * 0.35], &[0.42, cfg.pick(0.36, 0.48)]), 0.08));
    }
    // the tasting cup on its cord at the right hip
    let (p, n) = g.on(-68.0, waist - 0.3, 0.2);
    let c = g.on(-70.0, 7.7, 0.75).0;
    let r = cfg.pick(0.3, 0.45);
    trim.push(add(curve(&[p, mix(p, c, 0.5) + n * 0.3, c + UP * 0.7], &[r]), 0.08));
    trim.push(add(Cone(c + UP * 0.65, c - UP * 0.55, 0.98, 0.72), 0.12));
    trim.push(sub(Ellipsoid(c + UP * 1.35, v(0.72, 0.72, 0.8), M3::ID), 0.06));
    trim.push(add(hoop(c - UP * 0.75, UP, 0.5, cfg.pick(0.26, 0.38)), 0.05));
    let mut o = vec![add(g, 0.2), add(Cone(t.p(0.0, 0.2, 16.4), l.p(0.0, 0.4, -1.2), 1.25, 1.2), 0.3)];
    // bare throat in the opening of the collar
    o.push(sub(t.ell([0.0, -1.75, 16.3], [0.85, 0.7, 1.15]), 0.15));
    o.extend(trim);
    let ax = (high() - low()).unit();
    let rh = cfg.r_haft(0.5);
    let left = Hold { c: low(), axis: ax, rh, out: b.dir(0.6, 0.6, -0.3), thumb: 1.0 };
    let right = Hold { c: high(), axis: ax, rh, out: b.dir(-0.9, 0.5, 0.2), thumb: 1.0 };
    o.extend(arm(cfg, t.p(2.35, 0.1, 15.0), left, b.dir(1.0, 0.3, -0.8), 1.0, 1.05).0);
    o.extend(arm(cfg, t.p(-2.35, 0.1, 15.0), right, b.dir(-1.0, 0.2, -0.1), 1.0, 1.05).0);
    o
}

/// Teeth clenched, the twisted cloth round his forehead, the hair in a short knot.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = face(cfg, &l, Mouth::Grit, (0.0, -0.12), (0.35, 0.5), 0.1);
    o.extend(brows(cfg, &l, [(0.32, 0.72), (0.32, 0.72)], 0.24));
    // cropped hair, the knot folded forward over the crown
    o.push(add(l.ell([0.0, 0.45, 0.6], [1.98, 1.95, 1.98]), 0.08));
    o.push(add(l.ell([0.0, 1.15, -0.6], [1.75, 1.15, 1.5]), 0.3));
    if !cfg.fdm {
        for a in linspace(95.0, 265.0, 14) {
            let (s, c) = f64::to_radians(a).sin_cos();
            let q = |r: f64, z: f64| [r * s, 0.45 - r * c, z];
            o.push(sub(l.tube(&[q(2.02, 0.3), q(1.92, -0.6), q(1.72, -1.4)], &[0.11, 0.13, 0.09]), 0.05));
        }
    }
    let r = cfg.pick(0.44, 0.55);
    o.push(add(l.tube(&[[0.0, 1.7, 2.05], [0.0, 1.45, 2.95], [0.0, 0.5, 3.0], [0.0, -0.3, 2.75]], &[r, r, r + 0.08, r]), 0.08));
    o.push(add(hoop(l.p(0.0, 1.55, 2.75), l.dir(0.0, -0.3, 1.0), r, cfg.pick(0.24, 0.34)), 0.04));
    // two strands twisted round each other, the ends standing up from the knot over the brow
    let (t, h) = (cfg.pick(0.32, 0.46), cfg.pick(0.24, 0.12));
    for ph in [0.0, PI] {
        let line: Vec<V3> = linspace(0.0, TAU, 73)
            .map(|a| {
                let w = 11.0 * a + ph;
                let r = 1.0 + 0.1 * w.cos();
                l.p(1.98 * r * a.sin(), 0.12 - 2.12 * r * a.cos(), 0.98 + 0.22 * a.cos() * -1.0 + h * w.sin())
            })
            .collect();
        o.push(add(crate::sdf::Tube::new(&line, &[t; 73], true), 0.05));
    }
    o.push(add(l.sphere([0.25, -2.25, 0.85], 0.52), 0.08));
    for (x, z) in [(-0.55, 1.95), (1.0, 1.85)] {
        o.push(add(l.tube(&[[0.25, -2.25, 0.9], [0.5 * (0.25 + x), -2.4, 1.4], [x, -2.2, z]], &[0.42, 0.44, cfg.pick(0.34, 0.48)]), 0.08));
    }
    if !cfg.fdm {
        // sweat
        for (x, y, z) in [(1.45, -1.45, -0.05), (-1.4, -1.5, -0.45)] {
            o.push(add(l.cone([x, y, z + 0.25], [x, y - 0.02, z], 0.12, 0.2), 0.03));
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let relief = heightfield(Style::Flagstone, 1705);
    let mut ops = vec![ground(base_dims(DIAM).2, 1.2, move |x, y| relief(x, y))];
    // the puddle under the vat's front
    ops.push(add(Ellipsoid(VAT + v(-0.4, -5.6, 0.3), v(2.6, 1.7, 0.42), M3::ID), 0.2));
    ops.extend(vat(cfg));
    ops.extend(step(cfg));
    ops.extend(cask(cfg));
    ops.extend(cedar(cfg));
    ops.extend(legs(cfg));
    ops.extend(jacket(cfg));
    ops.extend(head(cfg));
    ops.extend(paddle(cfg));
    let crown = head_frame().p(0.0, 0.45, 2.58)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}

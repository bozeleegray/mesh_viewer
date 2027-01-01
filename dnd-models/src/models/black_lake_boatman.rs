//! Black Lake Boatman (#1837), deep gnome, Small NPC, 25 mm base: the reel is empty, and the line has still not found the bottom.
//! The lead is right beside him, in the mouth of a blind fish.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::arctic::hand;
use crate::kits::city::{brows, leg};
use crate::kits::faces::pointed_ears;
use crate::kits::folk::*;
use crate::kits::marsh_folk::coil;
use crate::kits::rustic::{arm, Hold};
use crate::kits::sculpt::courses;
use crate::noise::Noise2;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Prim, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
const S: f64 = 0.76;
const REACH: f64 = 0.8;
/// Level of the lake and of the jetty, and the jetty's edge.
const LAKE: f64 = 0.45;
const QUAY: f64 = 3.0;
const EDGE: f64 = -1.3;
/// Where the line goes into the water, and where the fish has come up.
const DROP: (f64, f64) = (-0.9, -6.9);
const FISH: (f64, f64) = (-5.6, -5.6);

// ---------------------------------------------------------------- frames

/// Trunk from the pelvis up, bent far out over the edge; shoulders at (2.3, 0, 5.8).
fn trunk() -> Local {
    Local(at(-0.6, 2.0, QUAY + 3.3), rot(36.0, 0.0, 0.0) * rot(0.0, -3.0, 0.0), S)
}
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.9, 9.5), rot(0.0, 0.0, 4.0) * rot(30.0, 7.0, 0.0), 0.95)
}
/// The line at his right hand, and the end of it round his left.
fn right() -> V3 {
    at(DROP.0 - 0.6, DROP.1 + 0.7, 7.3)
}
fn left() -> V3 {
    at(5.6, -2.9, 9.2)
}
fn reel() -> Local {
    Local(at(-5.9, 3.3, QUAY), rot(0.0, 0.0, 28.0), 1.0)
}
const POST: (f64, f64) = (6.2, 1.6);

// ---------------------------------------------------------------- water and stone

/// Black water, smooth but for the rings round line and fish; the quay of cut stone behind.
fn shore(cfg: &Cfg) -> Vec<Op> {
    let deep = Noise2::new(4.0, 1837);
    let r = base_dims(DIAM).2;
    let mut o = vec![ground(r, 1.0, move |x, y| {
        let ring = |(a, b): (f64, f64), k: f64| { let d = (x - a).hypot(y - b); k * (TAU * d / 1.25).cos() * (-d / 3.2).exp() };
        LAKE + 0.05 * deep.at(x, y) + ring(DROP, 0.13) + ring(FISH, 0.15)
    })];
    let (top, grain) = (Noise2::new(1.0, 1838), cfg.pick(0.06, 0.02));
    let joint = cfg.pick(0.28, 0.34);
    let wall = move |p: V3| {
        let (x, y, z) = (p[0], p[1], p[2] - H);
        // slabs on top: joints across, one along
        let i = ((y - EDGE) / 3.4).floor();
        let u = ((x + 1.3 + 1.7 * i) / 3.6).fract().abs() * 3.6;
        let line = u.min(3.6 - u).min(((y - EDGE - 3.4).abs()).min((y - EDGE - 6.8).abs()));
        let up = z - QUAY + joint * (1.0 - line / 0.24).max(0.0) + grain * top.at(x, y);
        let front = EDGE - y + 0.8 * courses(x, z, 1.25, 2.6);
        smax(smax(up, front, 0.22), (x.hypot(y) - r + 0.05).max(-0.6 - z), 0.1) * 0.8
    };
    o.push(add(Func(wall, at(-r, EDGE - 0.4, -0.7), at(r, r, QUAY + 0.3)), 0.05));
    if !cfg.fdm {
        // weed along the waterline
        for (i, x) in linspace(-9.5, 3.0, 9).enumerate() {
            let a = at(x, EDGE - 0.1, LAKE + 0.9 + 0.3 * (1.9 * i as f64).sin());
            o.push(add(curve(&[a, a + v(0.15, -0.3, -0.6), a + v(-0.1, -0.45, -1.2)], &[0.3, 0.34, 0.3]), 0.12));
        }
    }
    o
}

/// The bow of his skiff, cut off by the edge of the base, moored short.
fn skiff(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(4.0, -5.7, LAKE - 0.5), rot(0.0, 0.0, 9.0), 1.0);
    // half its width and the height of its side, by the distance from the stem
    let half = |x: f64| 2.75 * (1.0 - (1.0 - (x / 8.0).clamp(0.0, 1.0)).powf(2.0)).sqrt();
    let side = |x: f64| 3.1 + 1.5 * (1.0 - x / 5.5).clamp(0.0, 1.0).powi(2);
    let wall = cfg.pick(0.55, 0.75);
    let strakes = cfg.pick(0.12, 0.14);
    let hull = move |p: V3| {
        let q = l.local(p);
        let (x, z) = (q[0], q[2]);
        let h = side(x);
        // the side flares; its planks overlap
        let flare = 0.72 + 0.28 * (z / h).clamp(0.0, 1.0);
        let lap = strakes * (z / 0.95).rem_euclid(1.0);
        let out = (q[1].abs() - half(x) * flare + lap).max(-x * 0.8);
        let shell = smax(out * 0.8, z - h, 0.12);
        let inner = (out + wall).max(1.1 - z);
        smax(shell, -inner, 0.1).max(-0.2 - z)
    };
    let mut o = vec![add(Func(hull, l.p(-0.4, -3.2, -0.3) - v(0.6, 0.6, 0.0), l.p(9.4, 3.2, 5.0) + v(0.6, 0.6, 0.0)), 0.05)];
    let r = cfg.pick(0.36, 0.5);
    for s in SIDES {
        let rail: Vec<[f64; 3]> = linspace(0.0, 8.8, 10).map(|x| [x, s * (half(x) - 0.15).max(0.0), side(x)]).collect();
        o.push(add(l.tube(&rail, &[r]), 0.06));
    }
    // stem post with a carved head, a bench
    o.push(add(l.tube(&[[0.35, 0.0, 0.2], [0.0, 0.0, 2.4], [-0.35, 0.0, 4.9], [-0.95, 0.0, 6.0]], &[0.5, 0.52, 0.55, 0.62]), 0.1));
    o.push(add(l.sphere([-1.05, 0.0, 6.1], 0.78), 0.08));
    o.push(add(l.cuboid([4.9, 0.0, 2.7], [0.75, 2.3, 0.28], 0.1), 0.06));
    // painter from the stem to the post
    let (a, b) = (l.p(-0.2, 0.0, 4.2), at(POST.0, POST.1, QUAY + 1.9));
    let t = cfg.pick(0.34, 0.46);
    o.push(add(curve(&[a, mix(a, b, 0.5) - UP * 0.9, b], &[t]), 0.05));
    o.push(add(hoop(a, l.dir(0.1, 0.0, 1.0), 0.62, t), 0.05));
    o
}

/// Mooring post, the lamp in its hood, the oar, the empty reel.
fn quay_things(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let t = cfg.pick(0.34, 0.46);
    let p = Local(at(POST.0, POST.1, QUAY), rot(3.0, 4.0, 0.0), 1.0);
    o.push(add(p.disc([0.0, 0.0, -0.4], [0.0, 0.0, 3.3], 1.15, 0.95, 0.15), 0.08));
    o.push(add(p.ell([0.0, 0.0, 3.4], [1.35, 1.35, 0.6]), 0.12));
    for z in cfg.choose(vec![1.3, 1.85, 2.4], vec![1.4, 2.2]) {
        o.push(add(hoop(p.p(0.0, 0.0, z), UP + v(0.08 * z, 0.0, 0.0), 1.12, t), 0.05));
    }
    // lamp: light falls out only toward the water
    let l = Local(at(3.6, 6.3, QUAY - 0.05), rot(0.0, 0.0, -18.0), 1.0);
    o.push(add(l.disc([0.0, 0.0, 0.0], [0.0, 0.0, 0.6], 1.55, 1.45, 0.12), 0.05));
    o.push(add(l.disc([0.0, 0.0, 0.5], [0.0, 0.0, 3.5], 1.25, 1.25, 0.12), 0.05));
    o.push(sub(l.cuboid([0.0, -1.3, 2.0], [0.72, 0.75, 1.05], 0.2), 0.05));
    o.push(add(l.ell([0.0, -0.55, 1.75], [0.45, 0.4, 0.85]), 0.1)); // flame
    o.push(add(l.cone([0.0, 0.0, 3.4], [0.0, 0.0, 4.9], 1.6, 0.5), 0.05));
    o.push(add(l.ell([0.0, -1.35, 3.45], [1.15, 0.85, 0.32]), 0.12)); // the hood over the opening
    o.push(add(hoop(l.p(0.0, 0.0, 5.6), l.dir(0.0, 1.0, 0.0), 0.75, t), 0.06));
    // oar along the back of the quay, its blade behind the reel
    let (a, b) = (at(-7.4, 7.5, QUAY + 0.45), at(6.4, 8.8, QUAY + 0.45));
    let d = (b - a).unit();
    let r = cfg.r_haft(0.5);
    o.push(add(Cone(a, b, r, r), 0.08));
    o.push(add(Ellipsoid(mix(a, b, 0.14), v(1.15, cfg.fdm_min(0.4, 0.5), 2.2), basis(d, UP)), 0.12));
    // the reel: two crosses on an axle, nothing left on it but one turn
    let k = reel();
    for s in SIDES {
        for a in [0.0, 60.0, 120.0] {
            let (n, c) = f64::to_radians(a + 12.0).sin_cos();
            o.push(add(k.cone([1.3 * s, -1.9 * c, 2.1 - 1.9 * n], [1.3 * s, 1.9 * c, 2.1 + 1.9 * n], t, t), 0.06));
        }
        o.push(add(k.cuboid([1.95 * s, 0.0, 1.05], [0.35, 0.95, 1.15], 0.12), 0.06));
        o.push(add(k.cuboid([1.95 * s, 0.0, 0.1], [0.45, 1.6, 0.3], 0.1), 0.05));
    }
    o.push(add(k.cone([-2.5, 0.0, 2.1], [2.7, 0.0, 2.1], 0.5, 0.5), 0.06));
    o.push(add(k.tube(&[[2.7, 0.0, 2.1], [2.95, 0.9, 2.5], [3.5, 1.0, 2.5]], &[t]), 0.06)); // crank
    o.push(add(hoop(k.p(0.2, 0.0, 2.1), k.dir(1.0, 0.0, 0.1), 0.62, t), 0.05));
    o
}

/// Blind fish with whiskers: skin where the eyes should be. It holds the lead by its ring.
fn fish(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(FISH.0, FISH.1, LAKE - 0.2), rot(0.0, 0.0, 52.0) * rot(-38.0, 0.0, 0.0), 1.0);
    let mut o = vec![
        add(union![0.6; l.ell([0.0, 0.8, 0.4], [1.6, 2.4, 1.6]), l.ell([0.0, -1.3, 0.75], [1.35, 1.5, 1.05])], 0.08),
        // jaws round the lead
        add(l.ell([0.0, -2.1, 1.05], [1.0, 0.85, 0.42]), 0.1),
        add(l.ell([0.0, -1.9, 0.05], [0.95, 0.85, 0.4]), 0.1),
        sub(l.ell([0.0, -2.7, 0.58], [0.85, 0.75, 0.32]), 0.05),
    ];
    // the bump of the skull, no eyes; back fin
    o.push(add(l.tube(&[[0.0, 0.0, 1.9], [0.0, 1.1, 2.75], [0.0, 2.2, 2.2]], &[cfg.pick(0.34, 0.48), cfg.pick(0.3, 0.46), 0.4]), 0.2));
    let t = cfg.pick(0.27, 0.42);
    for s in SIDES {
        o.push(add(l.tube(&[[0.8 * s, -2.1, 0.8], [1.8 * s, -2.6, 0.9], [2.4 * s, -2.1, 0.3], [2.6 * s, -1.2, 0.2]], &[t]), 0.06));
        o.push(add(l.ell_r([1.65 * s, 0.4, 0.4], [0.95, 0.75, cfg.pick(0.3, 0.42)], rot(0.0, 20.0 * s, 24.0 * s)), 0.1));
        o.push(sub(l.tube(&[[1.0 * s, -0.4, 1.5], [1.5 * s, -0.25, 0.7], [1.3 * s, -0.5, -0.1]], &[cfg.pick(0.13, 0.18)]), 0.06)); // gill
        if !cfg.fdm {
            o.push(sub(l.sphere([0.28 * s, -2.7, 1.35], 0.13), 0.03));
        }
    }
    // the lead: a pear with a ring; the line runs from it into the water
    let lead = l.p(0.0, -3.0, 0.55);
    o.push(add(union![0.2; Ellipsoid(lead - UP * 0.35, v(0.68, 0.68, 0.85), M3::ID), Sphere(lead + UP * 0.45, 0.42)], 0.05));
    let e = at(-3.2, -7.5, LAKE - 0.1);
    let line = cfg.pick(0.3, 0.44);
    o.push(add(curve(&[lead + UP * 0.5, lead + v(0.6, -0.2, 0.9), mix(lead, e, 0.7) + UP * 0.5, e], &[line]), 0.05));
    o
}

// ---------------------------------------------------------------- the boatman

type Cloth = Gown<fn(f64, f64) -> f64>;

/// Oilskin coat to the thighs.
fn oilskin() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.17 * (5.0 * a + 0.8 * z).cos() * ((3.0 - z) / 4.0).clamp(0.0, 1.0)
    }
    let rows = vec![[-2.4, 3.9, 3.6, 0.0, 0.3], [-0.4, 3.5, 3.2, 0.0, 0.1], [1.6, 3.2, 2.8, 0.0, 0.0], [3.6, 3.2, 2.6, 0.0, 0.0], [5.6, 3.1, 2.3, 0.0, 0.05], [7.0, 2.4, 1.85, 0.0, 0.1], [8.1, 1.6, 1.5, 0.0, 0.05]];
    Gown { rows, folds, frame: trunk() }
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (t, l, g) = (trunk(), head_frame(), oilskin());
    let mut o = Vec::new();
    // left foot at the very edge, right knee on the stone
    o.extend(leg(cfg, t.p(1.3, 0.0, -0.2), at(1.5, -0.1, QUAY + 0.95), v(0.3, -1.0, 0.0), v(0.55, -1.0, 0.6), (2.9, 2.8), 0.84, true).0);
    let hip = t.p(-1.3, 0.0, -0.2);
    let (k, a) = (at(-1.9, 1.1, QUAY + 0.85), at(-2.0, 4.0, QUAY + 0.75));
    o.push(add(union![0.4; Cone(hip, k, 1.35, 1.0), Cone(k, a, 0.98, 0.8)], 0.25));
    o.push(add(union![0.3; Sphere(a, 0.85), Cone(a, a + v(0.0, 1.0, -0.15), 0.8, 0.66)], 0.1));
    o.push(add(Cuboid(a + v(0.0, 1.55, 0.1), v(0.78, 0.26, 0.75), 0.15, rot(18.0, 0.0, 0.0)), 0.06)); // the sole, toes on the ground
    o.push(add(hoop(mix(k, a, 0.45), a - k, 0.98, cfg.pick(0.3, 0.42)), 0.06));
    // coat: hem, buttoned flap, belt of rope
    let r = cfg.pick(0.34, 0.46);
    o.push(add(g.band(0.0, 360.0, -2.15, 0.0, r), 0.08));
    o.push(add(curve(&g.line(&[(18.0, 7.6), (24.0, 5.4), (24.0, 2.4), (22.0, -0.4), (20.0, -2.0)], 0.0), &[r]), 0.08));
    for z in cfg.choose(vec![0.0, 2.6, 4.4, 6.2], vec![2.8, 5.6]) {
        o.push(add(Sphere(g.on(12.0, z, 0.1).0, cfg.pick(0.36, 0.48)), 0.05));
    }
    for z in cfg.choose(vec![1.1, 1.75], vec![1.4]) {
        o.push(add(g.band(0.0, 360.0, z, 0.1, r), 0.06));
    }
    // cape over the shoulders
    let mut c = oilskin();
    c.rows = vec![[3.7, 3.9, 3.3, 0.0, 0.1], [5.4, 3.65, 2.85, 0.0, 0.1], [7.0, 2.8, 2.2, 0.0, 0.1], [8.3, 1.8, 1.7, 0.0, 0.05]];
    c.folds = |a, z| 0.2 * (6.0 * a + 0.4).cos() * ((6.4 - z) / 2.5).clamp(0.0, 1.0);
    o.push(add(c.band(0.0, 360.0, 3.95, 0.0, r), 0.08));
    o.push(add(g, 0.2));
    o.push(add(c, 0.08));
    o.push(add(Cone(t.p(0.0, 0.0, 7.0), l.p(0.0, 0.4, -1.2), 1.25, 1.15), 0.3));
    // a coil of mooring rope at the belt
    let (p, n) = oilskin().on(112.0, 0.4, 0.55);
    o.extend(coil(cfg, &Local(p, basis(n, UP * -1.0), 1.0), 1.15, 3));
    o
}

/// The line: from the last turn on the reel over the left hand and the right one into the lake.
fn line(cfg: &Cfg) -> Vec<Op> {
    let r = cfg.pick(0.32, 0.46);
    let (a, b, c) = (reel().p(0.2, -0.6, 2.2), left(), right());
    let w = at(DROP.0, DROP.1, LAKE - 0.2);
    let mut o = vec![
        // taut from the reel round behind him: it lies on the quay, then rises to the hand
        add(curve(&[a, at(-4.0, 6.2, QUAY + 0.3), at(-0.2, 6.9, QUAY + 0.25), at(3.6, 3.4, QUAY + 0.3), at(4.1, -0.2, QUAY + 2.2), b], &[r]), 0.06),
        add(curve(&[b, mix(b, c, 0.5) - UP * 0.7, c + UP * 0.6, c], &[r]), 0.05),
        add(Cone(c, w, r, r), 0.05),
    ];
    // marks for the fathoms: a rag, a knot, a rag
    for (i, t) in [0.35, 0.58, 0.8].into_iter().enumerate() {
        let p = mix(c, w, t);
        o.push(add(Sphere(p, r + 0.22), 0.05));
        if i % 2 == 0 {
            o.push(add(curve(&[p, p + v(0.7, -0.1, -0.15), p + v(1.25, 0.1, -0.6)], &[r, cfg.pick(0.36, 0.48), cfg.pick(0.3, 0.46)]), 0.06));
        }
    }
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let r = cfg.pick(0.32, 0.46);
    let hold = Hold { c: right(), axis: v(0.1, -0.12, 1.0), rh: r, out: v(-0.55, 0.9, 0.2), thumb: 1.0 };
    let mut o = arm(cfg, t.p(-2.45, 0.0, 5.6), hold, v(-1.0, 0.1, -0.5), REACH, 0.95).0;
    // the left hand is open: there is nothing more to give
    let sh = t.p(2.45, 0.0, 5.6);
    let c = left();
    let f = v(0.45, -0.85, 0.1).unit();
    let (e, w) = two_bone(sh, c - f * 1.0 - UP * 0.35, 4.1 * REACH, 3.9 * REACH, v(1.0, 0.4, -0.7));
    o.extend(sleeved(cfg, sh, e, w, REACH));
    let k = c - UP * 0.62;
    o.push(add(Cone(w, k, 0.52, 0.5), 0.2));
    o.extend(hand(cfg, k, f, v(-0.15, 0.0, 1.0), 1.0, true, [(12.0, 1.0), (8.0, 1.05), (10.0, 1.0), (16.0, 0.95)], 0.2));
    o
}

/// Hood pushed forward by the wind of the cave; pale eyes without pupils, a gray fringe of beard.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = face(cfg, &l, Mouth::Purse, (0.0, 9.0), (0.85, 0.62), 0.5);
    o.extend(brows(cfg, &l, [(0.62, 0.98), (0.62, 0.98)], 0.24));
    o.extend(pointed_ears(cfg, &l, [1.6, 0.5, 0.35]));
    for s in SIDES {
        // beard under the jaw
        for (x, y, z) in cfg.choose(vec![(1.55, -0.6, -1.4), (1.2, -1.15, -1.9), (0.65, -1.6, -2.2)], vec![(1.4, -0.8, -1.6), (0.7, -1.5, -2.2)]) {
            let r = cfg.pick(0.38, 0.52);
            o.push(add(l.tube(&[[s * x, y, z + 0.3], [s * x, y - 0.2, z - 0.5], [s * 0.8 * x, y, z - 1.3]], &[r, r, cfg.pick(0.27, 0.48)]), 0.12));
        }
    }
    // hood: a bag that stands off the skull, open in front, its edge turned back
    let bag = union![0.8; l.ell([0.0, 0.5, 0.45], [2.5, 2.45, 2.55]), l.sphere([0.0, 1.9, 2.0], 1.15), l.ell([0.0, 0.9, -1.8], [2.1, 1.8, 1.4])];
    let (lo, hi) = bag.bbox();
    let front = l.p(0.0, -0.75, 0.0);
    let n = l.dir(0.0, 1.0, -0.12);
    o.push(add(Func(move |p: V3| smax(bag.at(p), (front - p).dot(n), 0.25), lo, hi), 0.1));
    let rim: Vec<[f64; 3]> = linspace(-150.0, 150.0, 19).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); [2.32 * s, -0.78 + 0.12 * c, 0.35 + 2.45 * c] }).collect();
    o.push(add(l.tube(&rim, &[cfg.pick(0.42, 0.52)]), 0.08));
    for (z, w) in [(2.5, 0.9), (1.6, 1.5)] {
        // creases over the top
        o.push(sub(l.tube(&[[-w, 0.6, z + 0.35], [0.0, 1.3, z + 0.9], [w, 0.6, z + 0.35]], &[cfg.pick(0.16, 0.22)]), 0.15));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = shore(cfg);
    ops.extend(skiff(cfg));
    ops.extend(quay_things(cfg));
    ops.extend(fish(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(line(cfg));
    ops.extend(arms(cfg));
    let crown = head_frame().p(0.0, 0.4, 3.0)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}

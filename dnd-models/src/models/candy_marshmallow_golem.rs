//! Toasted Marshmallow Golem, Large, 50 mm base: campfire leftovers stacked into a giant, about to eat. It presses a
//! screaming gingerbread man between two crackers over the campfire and opens its mouth for the first bite, its own head
//! on fire. A little marshmallow brings the next cracker.
//!
//! The body is one field of soft cylinders under a crust that has split and lifted off the molten core. The s'more, the
//! armor, the face and the skewers are added to it. Base: frosting, campfire, a bar of chocolate in torn foil, crackers,
//! the gingerbread man's cane and mint shield, sprinkles. Stand-in stat block: Clay Golem.
use crate::bases::{base_dims, one_body, textured_base, Style};
use crate::geom::{basis, rot, smoothstep, v, M3, UP, V3};
use crate::kits::candy::{self, frosting, gumdrop, marshmallow, mint, sprinkles, TwistTube};
use crate::kits::edt::open;
use crate::kits::flame::Flame;
use crate::kits::gingerbread::{self, strokes, Cookie};
use crate::kits::limbs::limb;
use crate::kits::parts::tapered;
use crate::kits::place::Local;
use crate::kits::prims::{round_edge, within, Disc, Stone, Stretched};
use crate::noise::{bubbles, Noise3};
use crate::rng::Rng;
use crate::sdf::{self, add, smax, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

const DIAM: f64 = 50.0;
const SEED: u64 = 4822;
/// Top of the base.
const H: f64 = 3.6;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// The campfire, below the s'more.
const FIRE: V3 = v(-1.9, -15.4, H);

const fn above(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// Frame of the head: the upper half of it, bent over the s'more.
fn head() -> Local {
    Local::new(above(0.0, -4.8, 30.6), rot(7.0, 0.0, -4.0), 1.0)
}

/// Frame of the lower jaw.
fn jaw() -> Local {
    let l = head();
    Local::new(l.p(0.0, 0.3, -4.3), l.r * rot(20.0, 0.0, 4.0), 1.0)
}

/// Frame of the s'more: -y is its front cracker, z up.
fn smore() -> Local {
    Local::new(above(-1.5, -15.0, 14.4), rot(0.0, 0.0, 45.0) * rot(-7.0, 0.0, 0.0), 1.0)
}

/// f in the axes of l, inside the box lo..hi of these.
fn inside(l: &Local, f: impl Fn(V3) -> f64 + Send + Sync + 'static, lo: V3, hi: V3) -> Box<dyn Prim> {
    let l = sdf::Local { c: l.c, r: l.r, s: 1.0 };
    let b = within(&l, |_| 0.0, lo, hi).bbox();
    Box::new(Func(move |p: V3| f(l.inv(p)), b.0, b.1))
}

/// Graham cracker in the x-z plane of l: half width a, half thickness t, with a scalloped edge, a score and docking holes;
/// `bites` (x, z, radius) are missing.
fn cracker(l: &Local, a: f64, t: f64, bites: &[(f64, f64, f64)]) -> Box<dyn Prim> {
    let bites = bites.to_vec();
    let (grain, puffs) = (Noise3::new(0.6, SEED + 11), bubbles(2.1, 0.45, (0.45, 0.85), SEED + 14));
    let n = (a / 0.95).round();
    let gap = 2.0 * a * 0.86 / n;
    let f = move |q: V3| {
        let edge = |u: f64| a - 0.13 + 0.13 * (TAU * u * n * 1.5 / (2.0 * a)).cos();
        let mut plan = smax(q[0].abs() - edge(q[2]), q[2].abs() - edge(q[0]), 0.5);
        let mut torn = 0.0f64;
        for &(x, z, r) in &bites {
            let gone = r - (q[0] - x).hypot(q[2] - z);
            plan = smax(plan, gone, 0.12);
            torn = torn.max(smoothstep(-0.7, 0.0, gone));
        }
        let r = 0.28;
        let mut d = round_edge(plan + r, q[1].abs() - t + r, r);
        // holes in rows, and the score down the middle
        let cell = |u: f64| (u / gap - 0.5).round() * gap + 0.5 * gap - u;
        let inside = q[0].abs().max(q[2].abs()) < a * 0.88;
        if inside {
            d += 0.38 * smoothstep(0.42, 0.2, cell(q[0]).hypot(cell(q[2])));
        }
        d += 0.24 * smoothstep(0.26, 0.05, q[0].abs());
        // puffed where the dough blistered in the oven, crumbly along a bite
        (d + (0.05 + 0.2 * torn) * grain.at(q) - 0.1 * puffs(q)) * 0.85
    };
    inside(l, f, v(-a - 0.2, -t - 0.2, -a - 0.2), v(a + 0.2, t + 0.2, a + 0.2))
}

/// Chocolate bar in the x-z plane of l: half size e, n pieces across and up, raised toward -y; its lower edge has run by
/// up to `melt`.
fn chocolate(l: &Local, e: V3, n: (f64, f64), melt: f64) -> Box<dyn Prim> {
    let wave = Noise3::new(1.5, SEED + 12);
    let f = move |q: V3| {
        let run = melt * (0.5 + wave.at(v(q[0], 3.0, 0.0)));
        let plan = smax(q[0].abs() - e[0], (q[2] - e[2]).max(-q[2] - e[2] - run), 0.4);
        let groove = |u: f64, a: f64, n: f64| {
            let w = 2.0 * a / n;
            0.5 * w - ((u + a).rem_euclid(w) - 0.5 * w).abs()
        };
        let hill = smoothstep(0.08, 0.62, groove(q[0], e[0], n.0).min(groove(q[2], e[2], n.1)));
        // the pieces are lost where the chocolate runs
        let soft = 1.0 - 0.75 * melt.min(1.0) * smoothstep(-0.1 * e[2], -1.1 * e[2], q[2]);
        let r = 0.3;
        round_edge(plan + r, (q[1] - e[1]).max(-q[1] - e[1] - 0.55 * hill * soft) + r, r) * 0.8
    };
    inside(l, f, v(-e[0] - 0.2, -e[1] - 0.8, -e[2] - melt - 0.4), v(e[0] + 0.2, e[1] + 0.2, e[2] + 0.2))
}

/// The marshmallows of the body: center, axis, radius, half height.
fn stack() -> Vec<(V3, V3, f64, f64)> {
    let (l, j, s) = (head(), jaw(), smore());
    let up = l.r.0[2];
    vec![
        (above(0.0, 1.8, 12.4), v(0.04, 0.05, 1.0), 7.3, 3.7),
        (above(0.0, 0.4, 19.5), v(-0.03, -0.18, 1.0), 8.0, 4.0),
        (l.p(0.0, 0.0, 1.2), up, 5.5, 2.7),
        (j.p(0.0, 0.0, -0.9), j.r.0[2], 4.9, 1.35),
        (above(0.0, -1.2, 24.4), v(0.0, -0.3, 1.0), 5.2, 2.0),
        // legs
        (above(-6.6, -1.6, 2.7), v(0.0, 0.05, 1.0), 4.4, 2.5),
        (above(-5.7, -1.4, 7.6), v(0.14, 0.12, 1.0), 3.9, 3.0),
        (above(6.9, 4.2, 2.7), v(0.0, -0.05, 1.0), 4.4, 2.5),
        (above(5.9, 3.4, 7.6), v(-0.14, -0.12, 1.0), 3.9, 3.0),
        // arms, ending in the palms on either side of the s'more
        (above(-9.8, 0.0, 20.9), v(1.0, 0.1, 0.35), 3.9, 3.0),
        (above(-13.4, -4.2, 17.7), v(0.35, 0.8, 0.55), 3.5, 2.9),
        (above(-11.2, -10.0, 15.3), v(0.75, -0.6, -0.2), 3.2, 2.7),
        (s.p(-3.3, 5.5, -0.5), s.r.0[1], 3.1, 1.7),
        (above(9.8, 0.0, 20.7), v(1.0, -0.1, -0.35), 3.9, 3.0),
        (above(13.5, -4.4, 17.0), v(-0.3, 0.8, 0.6), 3.5, 2.9),
        (above(11.0, -11.0, 14.8), v(0.65, 0.76, 0.1), 3.2, 3.0),
        (s.p(3.5, -5.4, -0.5), s.r.0[1], 3.1, 1.7),
    ]
}

/// The stacked body under its toasted crust.
fn body(cfg: &Cfg, f: &mut Field) {
    let l = head();
    let mut ops: Vec<Op> = stack().into_iter().map(|(c, ax, r, hh)| add(marshmallow(c, ax, r, hh, 0.5 * r.min(hh)), 0.5)).collect();
    // the hinge of the jaw, deep in the mouth
    ops.push(add(Ellipsoid(l.p(0.0, 2.4, -2.6), v(3.9, 2.6, 3.4), l.r), 0.5));
    // brows that have slid down over the eyes, bags under them
    for x in SIDES {
        ops.push(add(tapered(&[l.p(x * 0.6, -5.6, 1.1), l.p(x * 2.0, -5.45, 2.2), l.p(x * 3.9, -4.2, 3.0)], &[0.6, 0.8, 0.6], 6), 0.3));
        ops.push(sub(Ellipsoid(l.p(x * 2.0, -5.3, 0.65), v(1.35, 1.2, 1.05), l.r * rot(0.0, x * 18.0, 0.0)), 0.3));
        ops.push(add(tapered(&[l.p(x * 1.0, -5.2, -0.55), l.p(x * 2.1, -5.05, -0.75), l.p(x * 3.2, -4.4, -0.3)], &[0.4, 0.5, 0.35], 6), 0.35));
    }
    // molten marshmallow running out under the crust
    for (x, y, z, len, r) in [
        (-9.4, -3.2, 18.4, 3.4, 1.0),
        (-13.6, -7.4, 16.0, 4.6, 1.0),
        (-15.6, -2.8, 15.6, 2.6, 0.85),
        (10.2, -3.2, 17.8, 3.0, 1.0),
        (14.6, -7.6, 15.0, 3.6, 0.95),
        (15.8, -3.4, 15.0, 2.2, 0.8),
        (-3.4, -5.0, 9.8, 2.8, 1.0),
        (3.8, -4.7, 9.9, 3.8, 1.05),
        (-4.6, 7.6, 10.2, 3.6, 1.0),
        (2.2, 8.9, 10.0, 2.6, 0.9),
        (5.4, 7.5, 16.8, 3.4, 1.0),
        (-6.2, 6.8, 17.0, 2.6, 0.9),
    ] {
        let (a, b) = (above(x, y, z), above(x, y, z - len));
        ops.push(add(tapered(&[a + UP, a, a.lerp(b, 0.6), b], &[r * 1.5, r * 1.2, r * 0.72, r * 0.72], 5), 0.7));
        ops.push(add(Ellipsoid(b, v(0.95, 0.95, 1.15) * r, M3::ID), 0.3));
    }
    f.apply_ops(&ops);
    f.blur(0.1 / f.h);

    // the crust: toasted plates with a lifted edge, wrinkled and blistered, the smooth core between them
    let (big, wrinkle, blister, wave) = (Noise3::new(4.2, SEED), Noise3::new(1.15, SEED + 1), Noise3::new(0.8, SEED + 2), Noise3::new(1.6, SEED + 3));
    // bubbles that burst in the molten core, and the lines along which it ran
    let (burst, run, deep) = (bubbles(1.9, 0.4, (0.25, 0.6), SEED + 4), Noise3::new(0.9, SEED + 5), cfg.pick(0.26, 0.0));
    let (palms, face) = ([stack()[12].0, stack()[16].0], l.p(0.0, -5.6, 0.2));
    let thick = cfg.pick(0.34, 0.42);
    f.ripple(1.2, |p| {
        let q = p + v(wave.at(p), wave.at(p + v(7.0, 0.0, 0.0)), wave.at(p + v(0.0, 7.0, 0.0))) * 0.7;
        let hot = palms.iter().map(|&c| smoothstep(3.4, 2.4, (p - c).len()) * 0.15).fold(0.0, f64::max).max(smoothstep(5.0, 3.6, (p - face).len()));
        let m = big.at(q) + 0.16 - 0.9 * hot;
        let plate = smoothstep(-0.09, 0.09, m);
        let lip = plate * smoothstep(0.24, 0.06, m);
        // wrinkles run round the marshmallow: the noise is stretched along x and y
        let fold = 1.0 - (wrinkle.at(v(p[0] * 0.55, p[1] * 0.55, p[2] * 1.5)).abs() / 0.35).min(1.0);
        let bubble = smoothstep(0.2, 0.55, blister.at(p));
        let core = (1.0 - plate) * smoothstep(3.0, 4.4, (p - face).len());
        let molten = deep * core * (burst(p) + 0.45 * run.at(v(p[0], p[1], p[2] * 0.3)));
        -(plate * (thick - 0.2 * fold + 0.2 * bubble) + 0.16 * lip) + 0.05 + molten
    });
    // no slivers along the torn edges
    f.blur(cfg.pick(0.11, 0.16) / f.h);
    open(f, cfg.pick(0.36, 0.58), 0.8, 0.05);
}

/// Eyes, a mouth full of candy corn, strings across it.
fn face(cfg: &Cfg, f: &mut Field) {
    let (l, j) = (head(), jaw());
    for x in SIDES {
        let e = l.p(x * 1.95, -4.6, 0.55);
        f.add(Sphere(e, 0.92), 0.05);
        f.sub(Sphere(e + l.r * v(-x * 0.2, -0.95, -0.2), 0.36), 0.04);
    }
    f.sub(l.ell([0.0, -3.8, -2.7], [3.9, 3.6, 1.35]), 0.3);
    let r = cfg.pick(0.52, 0.66);
    for (x, len) in [(-2.9, 1.7), (-1.55, 1.35), (1.45, 1.5), (2.85, 1.8)] {
        let y = -(4.75f64 * 4.75 - x * x).sqrt();
        f.apply_ops(&candy::corn_in(cfg, l.p(x, y, -0.9), l.r * v(0.0, -0.12, -1.0), len, r, 0.12, 0.08));
    }
    for (x, len) in [(-2.2, 1.35), (0.3, 1.1), (2.3, 1.4)] {
        let y = -(4.2f64 * 4.2 - x * x).sqrt();
        f.apply_ops(&candy::corn_in(cfg, j.p(x, y, -0.15), j.r * v(0.0, -0.1, 1.0), len, r, 0.12, 0.08));
    }
    let thin = cfg.pick(0.33, 0.52);
    for (x, y) in [(-3.7, -2.7), (-0.6, -4.5), (0.75, -4.4), (3.8, -2.6)] {
        let (a, b) = (l.p(x, y, -1.1), j.p(x * 0.92, y * 0.9, 0.2));
        f.add(tapered(&[a, a.lerp(b, 0.25), a.lerp(b, 0.55), a.lerp(b, 0.8), b], &[0.85, thin + 0.1, thin, thin + 0.1, 0.85], 5), 0.3);
    }
}

/// A tongue of fire rooted at p, leaning by `lean` and swaying to `sway`.
fn tongue(cfg: &Cfg, p: V3, lean: V3, sway: V3, len: f64, wide: f64, side: V3) -> Op {
    let pts = [p, p + UP * (0.3 * len) + lean * 0.6 + sway * 0.5, p + UP * (0.62 * len) + lean - sway * 0.5, p + UP * len + lean * 0.8 + sway];
    add(Flame::new(cfg, &pts, side, wide, 0.62 * wide), 0.25)
}

/// The fire on its head: a ring of licking flames round a tall one, blown back.
fn burning_head(cfg: &Cfg, f: &mut Field) {
    let l = head();
    let mut rng = Rng::new(SEED + 20);
    let wind = v(1.0, 1.9, 0.0);
    let mut ops = Vec::new();
    for (n, r, len, wide) in [(9, 4.1, 3.6, 1.05), (6, 2.5, 6.2, 1.3), (2, 0.9, 9.0, 1.5)] {
        for i in 0..n {
            let a = TAU * (f64::from(i) + 0.5 * rng.unit()) / f64::from(n) + r;
            let o = v(a.cos(), a.sin(), 0.0);
            let root = l.p(o[0] * r, o[1] * r, 3.2);
            let len = len * rng.uniform(0.8, 1.2);
            let round = v(-o[1], o[0], 0.0);
            ops.push(tongue(cfg, root, wind * (len / 9.0) + o * 0.5, round * rng.uniform(-0.8, 0.8), len, wide, round));
        }
    }
    f.apply_ops(&ops);
}

/// The s'more: gingerbread man, chocolate and molten marshmallow between two crackers, and the fingers that press it.
fn meal(cfg: &Cfg, f: &mut Field) {
    let s = smore();
    let scale = 0.76;
    let feet = s.p(0.3, 0.0, -6.8);
    let turned = s.r * rot(0.0, 7.0, 0.0);
    let top = (0.4, 18.7);
    let outline = strokes(((-6.2, 17.0), (-8.4, 21.4)), ((6.3, 16.6), (8.2, 21.2)), top);
    let ck = Cookie::new(V3::default(), M3::ID, outline, 1.6, &[], SEED + 5);
    let mut ops = vec![add(ck.clone(), 0.0)];
    for x in SIDES {
        ops.extend(gingerbread::eye(&ck, top.0 + x * 1.6, top.1 + 0.9));
        let brow = [(top.0 + x * 0.9, top.1 + 2.7), (top.0 + x * 1.7, top.1 + 2.5), (top.0 + x * 2.6, top.1 + 1.8)];
        ops.push(add(ck.pipe(cfg, &brow, 0.36, -1.0), 0.04));
    }
    // a round, screaming mouth
    let o = ck.pt(top.0, top.1 - 1.7, 0.0, -1.0);
    ops.push(sub(Ellipsoid(o, v(0.95, 0.8, 1.15), M3::ID), 0.08));
    ops.push(add(Stretched::new(Ring(V3::default(), v(0.0, 1.0, 0.0), 1.15, cfg.pick(0.36, 0.6)), o, M3::ID, v(1.0, 1.0, 1.2)), 0.05));
    ops.extend(gingerbread::trim(cfg, &ck, &[], &[((-8.7, 19.0), (-6.4, 19.8)), ((8.7, 18.9), (6.4, 19.6)), ((-4.4, 3.3), (-2.0, 3.3)), ((2.0, 3.3), (4.4, 3.3))]));
    let ops: Vec<Op> = ops.into_iter().map(|o| Op { prim: Box::new(Stretched::new(o.prim, feet, turned, V3::splat(scale))), k: o.k * scale, cut: o.cut }).collect();
    let mut g = f.like();
    g.apply_ops(&ops);
    f.merge(&g);

    // the layers
    let at = |x: f64, y: f64, z: f64, a: f64| Local::new(s.p(x, y, z), s.r * rot(0.0, a, 0.0), 1.0);
    f.add(chocolate(&at(0.0, -1.7, 0.1, 3.0), v(4.1, 0.75, 4.0), (3.0, 3.0), 1.3), 0.12);
    f.add(cracker(&at(0.0, -3.2, 0.0, -3.0), 4.7, cfg.pick(0.66, 0.75), &[]), 0.08);
    f.add(cracker(&at(0.2, 3.3, 0.3, 5.0), 4.7, cfg.pick(0.66, 0.75), &[]), 0.08);
    let ooze = Noise3::new(2.4, SEED + 6);
    let goo = inside(&s, move |q: V3| {
        let r = 4.75 + 0.9 * ooze.at(v(q[0], 0.0, q[2]));
        round_edge(q[0].hypot(q[2]) * 0.96 - r + 0.9, (q[1] - 1.75).abs() - 0.95 + 0.9, 0.9) * 0.85
    }, v(-6.0, 0.6, -6.0), v(6.0, 2.9, 6.0));
    f.add(goo, 0.25);
    // both fillings drip toward the fire
    for (x, y, z, len, r) in [(-3.3, 1.8, -4.0, 3.4, 0.62), (1.4, 1.9, -4.6, 2.2, 0.6), (3.9, 1.8, -3.0, 4.4, 0.66), (-2.4, -1.8, -4.2, 2.4, 0.5), (0.3, -1.9, -4.4, 3.6, 0.52), (3.0, -1.8, -4.2, 2.0, 0.5)] {
        let r = cfg.r_haft(r);
        let a = s.p(x, y, z);
        let b = a - UP * len;
        f.add(tapered(&[a, a.lerp(b, 0.5), b], &[r * 1.5, r * 0.95, r * 0.9], 5), 0.35);
        f.add(Ellipsoid(b, v(1.25, 1.25, 1.6) * r, M3::ID), 0.2);
    }
    // front hand: three fingers across the cracker and a thumb over its top edge
    let finger = |f: &mut Field, q: &[[f64; 3]], r: f64| {
        let pts: Vec<V3> = q.iter().map(|q| s.p(q[0], q[1], q[2])).collect();
        f.add(limb(&pts, &[r * 1.1, r * 1.12, r], 6), 0.28);
    };
    for (z, x, tip) in [(1.5, -1.5, 2.1), (-0.5, -2.1, -0.5), (-2.4, -1.4, -3.0)] {
        finger(f, &[[2.4, -5.6, z], [0.4, -5.5, 0.5 * (z + tip)], [x, -4.65, tip]], 1.0);
    }
    finger(f, &[[3.9, -5.4, 1.6], [3.7, -5.0, 4.2], [3.0, -3.2, 5.4]], 1.0);
    // back hand: the thumb and a finger come round the edge
    finger(f, &[[-4.6, 5.0, 1.2], [-5.9, 2.9, 2.0], [-5.0, 0.4, 2.2]], 1.0);
    finger(f, &[[-4.6, 5.0, -1.4], [-5.9, 2.9, -1.4], [-5.2, 0.2, -1.5]], 1.0);
    for (z, tip) in [(1.4, 2.4), (-0.6, -0.4), (-2.4, -3.0)] {
        finger(f, &[[-2.4, 5.6, z], [-0.2, 5.5, 0.5 * (z + tip)], [1.6, 4.7, tip]], 1.0);
    }
}

/// Rope of licorice laid over the body through the points where rays from `from` leave it.
fn licorice(cfg: &Cfg, f: &mut Field, rays: impl Iterator<Item = (V3, V3)>, r: f64) {
    let line: Vec<V3> = rays.filter_map(|(o, d)| f.surface_point(o, d, 14.0).map(|p| p + d.unit() * 0.25)).collect();
    if line.len() > 3 {
        f.add(TwistTube::new(&line, cfg.r_haft(r), 3, 0.2, 2.6), 0.08);
    }
}

/// Belt, bandolier, melting breastplate and cracker shoulders.
fn armor(cfg: &Cfg, f: &mut Field) {
    let turn = |n: i32| (0..=n).map(move |i| TAU * f64::from(i) / f64::from(n) - PI / 2.0);
    licorice(cfg, f, turn(28).map(|a| (above(0.0, 1.2, 16.0 + 0.5 * a.sin()), v(a.cos(), a.sin(), 0.0))), 0.75);
    let across = |a: f64| above(0.0, 1.0, 19.0) + v(a.cos(), a.sin(), 0.0) * 1.0 + UP * (-3.6 * a.cos());
    licorice(cfg, f, turn(28).map(|a| (across(a), v(a.cos(), a.sin(), -0.32 * a.cos()))), 0.68);

    let plate = Local::new(above(0.0, -7.7, 17.9), rot(8.0, 0.0, 0.0), 1.0);
    f.add(chocolate(&plate, v(5.2, 0.8, 3.3), (4.0, 3.0), 2.0), 0.12);
    for (x, len) in [(-4.3, 3.0), (-1.9, 1.8), (1.2, 3.4), (4.2, 2.3)] {
        let a = plate.p(x, -0.5, -3.8);
        let b = a - UP * len + v(0.0, 0.2, 0.0);
        f.add(tapered(&[a, a.lerp(b, 0.5), b], &[0.95, 0.6, 0.55], 5), 0.4);
        f.add(Ellipsoid(b, v(0.75, 0.75, 0.95), M3::ID), 0.2);
    }
    // shoulders: two crackers each, the lower one stuck on with marshmallow
    let t = cfg.pick(0.7, 0.78);
    for (x, dz, bites) in [(-1.0, 0.0, vec![(-3.6, 3.9, 1.9), (-1.2, 4.7, 1.5)]), (1.0, -0.3, vec![])] {
        let c = above(x * 11.0, 0.3, 24.3 + dz);
        let tilt = rot(0.0, x * 30.0, 0.0) * rot(90.0, 0.0, 0.0) * rot(0.0, x * 9.0, 0.0);
        let l = Local::new(c, tilt, 1.0);
        let low = Local::new(c + v(x * 1.9, -0.3, -1.9), rot(0.0, x * 46.0, 0.0) * rot(90.0, 0.0, 0.0) * rot(0.0, -x * 6.0, 0.0), 1.0);
        f.add(Cone(above(x * 9.6, 0.2, 21.5), c - tilt * v(0.0, 2.4, 0.0), 3.0, 2.0), 0.5);
        f.add(cracker(&low, 4.1, t, &[]), 0.12);
        f.add(cracker(&l, 4.4, t, &bites), 0.12);
        f.add(gumdrop(c + tilt * v(0.0, t - 0.3, 0.0), 1.25, SEED + 7).prim, 0.06);
    }
}

/// On its back: the burning skewer, and the forks of campers who thought it was done.
fn skewers(cfg: &Cfg, f: &mut Field) {
    let (a, b) = (above(8.2, 10.2, 8.2), above(-10.6, 7.8, 36.2));
    let d = (b - a).unit();
    let at = |t: f64| a.lerp(b, t);
    let side = d.cross(v(0.0, 1.0, 0.0)).unit();
    let bark = Noise3::new(0.75, SEED + 13);
    let stick = tapered(&[a, at(0.3) + side * 0.35, at(0.6) - side * 0.25, b], &[1.05, 0.95, 0.88, 0.74], 8);
    f.add(Displace(stick, move |p: V3| 0.28 * bark.at(p - d * (0.8 * p.dot(d))), 0.35), 0.15);
    f.add(Cone(b, b + d * 2.6, 0.72, cfg.tip(0.16)), 0.05);
    for (t, s, len) in [(0.12, 1.0, 1.7), (0.7, -1.0, 1.5)] {
        f.add(Cone(at(t), at(t + 0.02) + side * s * len + d * 0.7, 0.62, 0.5), 0.2); // cut twigs
    }
    f.add(Ellipsoid(above(-1.6, 8.0, 22.6), v(2.4, 1.6, 1.9), M3::ID), 0.6); // stuck fast to the back
    // threaded on it: a gumdrop, a burning marshmallow
    f.add(candy::sugar(Cone(at(0.77), at(0.77) + d * 1.6, 1.85, 1.25), SEED + 8, 0.1), 0.06);
    let m = at(0.93);
    let (bumps, blister) = (Noise3::new(0.8, SEED + 9), Noise3::new(1.4, SEED + 10));
    f.add(Displace(marshmallow(m, d, 2.5, 2.1, 1.1), move |p: V3| 0.2 * bumps.at(p) + 0.25 * blister.at(p), 0.4), 0.06);
    let mut rng = Rng::new(SEED + 21);
    let mut ops = Vec::new();
    for i in 0..7 {
        let ang = TAU * (f64::from(i) + 0.4 * rng.unit()) / 7.0;
        let o = v(ang.cos(), ang.sin(), 0.0);
        let round = v(-o[1], o[0], 0.0);
        let len = rng.uniform(3.6, 5.6);
        ops.push(tongue(cfg, m + o * 1.7 + d * 0.7, v(0.7, 1.0, 0.0) + o * 0.3, round * rng.uniform(-0.6, 0.6), len, 1.0, round));
    }
    f.apply_ops(&ops);

    // a two-pronged fork with its handle, and one that snapped off
    let fork = |f: &mut Field, p: V3, d: V3, len: f64, handle: bool| {
        let d = d.unit();
        let s = d.cross(UP).unit();
        let (r, q) = (cfg.r_haft(0.46), p + d * 1.6);
        for x in SIDES {
            f.add(tapered(&[p - d * 1.6 + s * x * 1.05, p + d * 0.7 + s * x * 1.05, q + d * 0.5 + s * x * 0.5, q + d * 1.2], &[r; 4], 5), 0.1);
        }
        let e = q + d * len;
        f.add(Cone(q + d, e, r, r), 0.1);
        if handle {
            f.add(tapered(&[e, e + d * 0.8, e + d * 2.4, e + d * 3.4], &[0.62, 0.95, 0.8, 0.95], 5), 0.08);
            f.add(Ring(e + d * 0.2, d, 0.55, 0.22), 0.05);
        } else {
            f.add(tapered(&[e - d * 0.2, e + d * 0.4 + s * 0.5 - UP * 0.4, e + d * 0.6 + s * 0.9 - UP * 1.5], &[r; 3], 5), 0.08); // bent over
        }
    };
    fork(f, above(5.0, 6.6, 21.4), v(0.35, 0.85, 0.42), 3.2, true);
    fork(f, above(-5.2, 6.9, 13.6), v(-0.5, 0.9, 0.3), 1.9, false);
}

/// The campfire: stones, a tepee of logs, flames that reach for the gingerbread man's feet.
fn campfire(cfg: &Cfg, ops: &mut Vec<Op>) {
    let mut rng = Rng::new(SEED + 22);
    for i in 0..10 {
        let a = TAU * f64::from(i) / 10.0 + 0.15;
        let c = FIRE + v(a.cos() * 4.9, a.sin() * 4.9, 1.0);
        let m = rot(0.0, 0.0, a.to_degrees()) * rot(rng.uniform(-12.0, 12.0), rng.uniform(-12.0, 12.0), rng.uniform(-20.0, 20.0));
        ops.push(add(Stone::new(c, v(1.15, 1.45, 1.05) * rng.uniform(0.88, 1.1), m, SEED + 30 + i as u64, 14, 0.18), 0.1));
    }
    // the bed: ash with cinders in it
    let (cinder, ash) = (bubbles(1.1, 0.6, (0.3, 0.5), SEED + 45), Noise3::new(0.6, SEED + 46));
    ops.push(add(Displace(Ellipsoid(FIRE + UP * 0.6, v(4.2, 4.2, 1.0), M3::ID), move |p: V3| 0.12 * ash.at(p) - 0.32 * cinder(p), 0.4), 0.3));
    for i in 0..5 {
        let a = TAU * f64::from(i) / 5.0 + 0.45;
        let o = v(a.cos(), a.sin(), 0.0);
        let (p, q) = (FIRE + o * 4.0 + UP * 0.9, FIRE - o * 0.9 + UP * 5.0);
        let bark = Noise3::new(0.7, SEED + 50 + i as u64);
        let l = (q - p).unit();
        // bark below; toward the flames charred into blocks by cracks along and across
        let (m, len, crack) = (basis(l, UP), (q - p).len(), cfg.pick(0.24, 0.0));
        let grain = move |x: V3| {
            let k = m.inv(x - p);
            let rough = bark.at(x - l * (x.dot(l) * 0.8));
            let char = smoothstep(0.25, 0.55, k[2] / len);
            let split = |u: f64| (1.0 - ((u - u.floor()) - 0.5).abs() / 0.17).max(0.0);
            let row = k[1].atan2(k[0]) * 6.0 / TAU + 0.5 * rough;
            let blocks = split(row).max(split(k[2] / 0.95 + 0.5 * row.floor() + 0.6 * rough));
            0.5 * rough * (1.0 - 0.6 * char) + crack * char * blocks
        };
        ops.push(add(Displace(Disc((p + q) / 2.0, l, 0.95, len / 2.0, 0.2), grain, 0.45), 0.1));
    }
    for (n, r, len, wide) in [(5, 2.7, 4.6, 0.95), (4, 1.0, 7.2, 1.2)] {
        for i in 0..n {
            let a = TAU * (f64::from(i) + 0.25 * rng.unit()) / f64::from(n) + 0.95;
            let o = v(a.cos(), a.sin(), 0.0);
            let round = v(-o[1], o[0], 0.0);
            let len = len * rng.uniform(0.85, 1.15);
            ops.push(tongue(cfg, FIRE + o * r + UP * 1.2, o * 0.35, round * rng.uniform(-0.9, 0.9), len, wide, round));
        }
    }
    for _ in 0..12 {
        let (a, r) = (rng.uniform(0.0, TAU), rng.uniform(0.6, 3.6));
        ops.push(add(Cuboid(FIRE + v(a.cos() * r, a.sin() * r, 1.4), V3::splat(rng.uniform(0.35, 0.6)), 0.1, rot(rng.uniform(0.0, 60.0), 30.0, rng.uniform(0.0, 90.0))), 0.05));
    }
}

/// A little marshmallow, two high, with the next cracker over its head.
fn helper(cfg: &Cfg, ops: &mut Vec<Op>) {
    let l = Local::new(above(15.9, -10.2, 0.0), rot(0.0, 0.0, -18.0), 1.0);
    let toast = Noise3::new(1.0, SEED + 60);
    let (skin, burst, depth) = (Arc::new(toast), bubbles(1.3, 0.35, (0.2, 0.42), SEED + 64), cfg.pick(0.16, 0.0));
    for (z, r, hh, lean) in [(2.7, 2.35, 1.65, 0.0), (5.7, 2.15, 1.5, 0.08)] {
        let (n, burst) = (Arc::clone(&skin), burst.clone());
        let m = marshmallow(l.p(0.0, 0.0, z), l.r * v(lean, -lean, 1.0), r, hh, 0.75);
        ops.push(add(Displace(m, move |p: V3| 0.16 * smoothstep(-0.05, 0.1, n.at(p)) + depth * burst(p), 0.32), 0.25));
    }
    for x in SIDES {
        ops.push(add(l.ell([x * 1.15, -0.8, 1.0], [1.05, 1.5, 0.75]), 0.2)); // feet
        ops.push(add(limb(&[l.p(x * 1.8, -0.2, 5.2), l.p(x * 3.0, -0.6, 6.7), l.p(x * 2.5, -0.5, 9.0)], &[0.8, 0.75, 0.85], 6), 0.25));
        ops.push(sub(l.ell([x * 0.8, -2.15, 6.2], [0.36, 0.5, 0.46]), 0.06));
    }
    ops.push(sub(l.ell([0.0, -2.2, 5.1], [0.72, 0.6, 0.5]), 0.08));
    let flat = Local::new(l.p(0.0, -0.3, 10.0), l.r * rot(6.0, -7.0, 0.0) * rot(90.0, 0.0, 0.0), 1.0);
    ops.push(add(cracker(&flat, 3.7, cfg.pick(0.62, 0.72), &[(-3.7, -3.5, 1.7)]), 0.08));
}

/// Behind it: a bar of chocolate in torn foil and a stack of crackers. At its right foot: cane and shield.
fn larder(cfg: &Cfg, ops: &mut Vec<Op>) {
    let l = Local::new(above(-12.8, 12.0, 2.3), rot(0.0, 0.0, 47.0) * rot(-84.0, 0.0, 0.0), 1.0);
    ops.push(add(chocolate(&l, v(3.6, 0.95, 5.6), (3.0, 5.0), 0.0), 0.0));
    let (crease, tear) = (Noise3::new(1.1, SEED + 61), Noise3::new(0.9, SEED + 62));
    let foil = move |q: V3| {
        let edge = 0.4 + 1.5 * tear.at(v(q[0] * 1.2, 0.0, 5.0)) + 0.25 * q[1];
        let plan = smax(q[0].abs() - 4.05, -q[2] - 6.2, 0.3);
        let wrap = round_edge(plan + 0.3, (q[1] + 0.15).abs() - 1.75 + 0.3, 0.3);
        (smax(wrap, q[2] - edge, 0.1) - 0.32 * crease.at(q).abs()) * 0.75
    };
    ops.push(add(inside(&l, foil, v(-4.6, -2.3, -6.8), v(4.6, 2.3, 2.6)), 0.04));

    let c = above(12.6, 13.4, 0.0);
    for (k, (a, dx, dy)) in [(12.0, 0.0, 0.0), (-9.0, 0.4, -0.3), (24.0, -0.2, 0.2), (3.0, 0.5, 0.3)].into_iter().enumerate() {
        let bites: &[(f64, f64, f64)] = if k == 3 { &[(3.4, 3.8, 1.8), (1.0, 4.6, 1.3)] } else { &[] };
        let l = Local::new(c + v(dx, dy, 1.35 + 1.36 * k as f64), rot(0.0, 0.0, a + 20.0) * rot(90.0, 0.0, 0.0), 1.0);
        ops.push(add(cracker(&l, 4.0, 0.72, bites), 0.05));
    }
    let lumps = Noise3::new(0.8, SEED + 63);
    ops.push(add(Displace(marshmallow(c + v(-0.6, -0.5, 7.4), v(0.25, 0.1, 1.0), 1.75, 1.35, 0.7), move |p: V3| 0.12 * lumps.at(p), 0.2), 0.1));

    let hook: Vec<V3> = [(-20.4, -3.4, 1.4), (-18.0, -7.6, 1.5), (-15.9, -11.2, 1.7), (-14.6, -13.2, 1.9), (-12.7, -13.7, 1.9), (-12.0, -12.0, 1.6)].map(|(x, y, z)| above(x, y, z)).into();
    ops.push(candy::cane(cfg, &hook, 0.85));
    ops.push(add(mint(above(-14.2, -6.4, 2.1), v(-0.35, -0.5, 1.0), 3.1, 1.3, 6.0, 0.3), 0.05));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let r_top = base_dims(DIAM).2;
    let mut f = Field::new(v(-19.5, -22.6, H - 0.8), v(19.5, 17.5, H + 44.5), cfg.vox(cfg.pick(0.13, 0.14)));
    body(cfg, &mut f);
    armor(cfg, &mut f);
    face(cfg, &mut f);
    burning_head(cfg, &mut f);
    skewers(cfg, &mut f);
    meal(cfg, &mut f);
    f.within(DIAM / 2.0 - 0.3);
    f.fill_voids();

    let mut ops = vec![frosting(H, r_top, SEED, 0.7, 1.0)];
    campfire(cfg, &mut ops);
    helper(cfg, &mut ops);
    larder(cfg, &mut ops);
    // marshmallow that dripped off it
    for (x, y, r) in [(-13.8, -1.6, 1.5), (14.8, -2.6, 1.3), (-4.6, 8.6, 1.4), (2.2, 9.6, 1.1), (1.2, -4.8, 1.5)] {
        ops.push(add(Ellipsoid(above(x, y, 0.8), v(r, 0.85 * r, 0.6), M3::ID), 0.3));
    }
    ops.push(gumdrop(above(-20.6, 4.0, 0.6), 1.7, SEED + 70));
    ops.push(gumdrop(above(19.6, 4.6, 0.6), 1.9, SEED + 71));
    ops.push(gumdrop(above(1.4, 19.6, 0.6), 1.7, SEED + 72));
    let clear = [(FIRE[0], FIRE[1], 6.6), (-6.6, -1.6, 5.2), (6.9, 4.2, 5.2), (15.9, -10.2, 4.0), (-12.8, 12.0, 6.6), (12.6, 13.4, 5.8), (-14.2, -6.4, 4.0), (-17.5, -8.6, 3.4), (-13.0, -13.0, 2.6), (-20.6, 4.0, 2.3), (19.6, 4.6, 2.5), (1.4, 19.6, 2.3)];
    ops.extend(sprinkles(cfg, H, r_top, 56, SEED, &clear, 0.7));

    let mut all = vec![textured_base(DIAM, Style::Earth, SEED, cfg)?];
    for mut part in [Field::from_ops(&ops, cfg.vox(0.125), 0.6), f] {
        part.within(DIAM / 2.0 - 0.3);
        part.floor(H - 0.6);
        all.push(part.to_solid()?.simplify(0.008));
    }
    Ok(one_body(&all)?.into())
}

//! Plesiosaurus (#1091), Large, 50 mm base: a long-necked sea reptile bursting up under a fishing skiff.
use crate::bases::base_dims;
use crate::geom::{M3, Pair, UP, V3, interp, linspace, modulo, rot, v};
use crate::kits::common::{Sites, arange, arclen, gradient};
use crate::kits::limbs::limb;
use crate::kits::monster::num::interp3;
use crate::kits::monster::yokai;
use crate::kits::place::two_bone;
use crate::kits::robed::Folds;
use crate::kits::undead::spline;
use crate::kits::{bandit, common, figure, human, robed};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Op, Prim, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::{Arc, LazyLock};

static BODY: LazyLock<Local> =
    LazyLock::new(|| Local { c: v(6.4, 8.6, 6.6), r: basis(v(-0.14, -0.52, 0.84), v(0.05, 0.85, 0.5)), s: 1.0 });
static NECK: LazyLock<Vec<V3>> = LazyLock::new(|| {
    spline(
        &[
            BODY.p(v(0.0, 0.4, 3.0)),
            BODY.p(v(0.0, 0.2, 8.0)),
            v(4.4, 0.6, 18.0),
            v(5.9, -0.6, 23.0),
            v(6.3, -1.8, 28.0),
            v(4.3, -3.8, 32.6),
            v(0.6, -6.2, 34.2),
            v(-2.6, -8.2, 32.0),
        ],
        10,
    )
});
static NECK_R: LazyLock<Vec<f64>> = LazyLock::new(|| {
    linspace(0.0, 1.0, NECK.len())
        .map(|t| interp(t, &linspace(0.0, 1.0, 8).collect::<Vec<_>>(), &[5.0, 4.5, 3.5, 2.85, 2.5, 2.25, 2.0, 1.9]))
        .collect::<Vec<_>>()
});
static HEAD: LazyLock<Local> =
    LazyLock::new(|| Local { c: v(-3.0, -8.5, 31.4), r: basis(v(-0.5, -0.18, -0.84), v(-0.84, -0.12, 0.5)), s: 1.25 });
const GAPE: f64 = 54.0;
const FACE: f64 = 67.0;
static B: LazyLock<Local> = LazyLock::new(|| Local {
    c: v(-10.2, -10.0, 2.7),
    r: rot(0.0, 0.0, 180.0 - 23.0) * rot(0.0, -13.0, 0.0) * rot(6.0, 0.0, 0.0),
    s: 1.0,
});
static MAN: LazyLock<Local> = LazyLock::new(|| Local { c: B.p(v(3.0, 0.1, 4.6)), r: rot(0.0, 0.0, FACE), s: 0.88 });
const OAR0: V3 = v(-13.0, -12.2, 7.2);
static OAR1: LazyLock<V3> = LazyLock::new(|| HEAD.p(v(0.0, -0.35, 2.4)));
const WID: f64 = 5.0;
/// The body at the waterline: center and half axes.
const WL: [f64; 2] = [7.4, 10.4];
const WR: [f64; 2] = [8.4, 7.9];

/// Height of the sea at (x, y).
type Sea = Arc<dyn Fn(f64, f64) -> f64 + Send + Sync>;

/// Columns side, up, forward: w forward, v roughly up.
fn basis(w: V3, vv: V3) -> M3 {
    let w = w.unit();
    let vv = (vv - w * vv.dot(w)).unit();
    M3([vv.cross(w), vv, w])
}

fn oar(t: f64) -> V3 {
    OAR0 + (*OAR1 - OAR0) * t
}

/// The body, neck and tail, and the root of the tail fin.
fn body_ops(cfg: &Cfg) -> (Vec<Op>, V3) {
    let mut o = Vec::new();
    let b = &BODY;
    o.push(add(b.ell(v(0.0, 0.0, 0.0), v(7.3, 5.3, 9.6), M3::ID), 0.0));
    o.push(add(b.ell(v(0.0, 0.2, 5.2), v(6.4, 4.5, 4.6), M3::ID), 2.0)); // shoulder girdle
    o.push(add(b.ell(v(0.0, -1.9, 4.0), v(4.6, 3.4, 5.4), M3::ID), 2.0)); // breast
    o.push(add(b.ell(v(0.0, 0.2, -6.5), v(5.2, 4.0, 5.0), M3::ID), 2.0));
    for c in common::tube_chunks(&NECK, &NECK_R, 12, true) {
        o.push(add(c, 1.2));
    }
    // throat sinews
    for s in [-1.0, 1.0] {
        let pp = (18..NECK.len() - 4)
            .step_by(8)
            .map(|i| NECK[i] + side(i) * s * NECK_R[i] * 0.62 + belly(i) * NECK_R[i] * 0.55)
            .collect::<Vec<_>>();
        o.push(add(limb(&pp, &vec![0.75; pp.len()], 5), 0.6));
    }
    // tail, curling up out of the sea behind
    let tt = spline(&[b.p(v(0.0, 0.0, -8.0)), v(7.6, 18.2, 1.8), v(3.0, 20.4, 3.2), v(-2.4, 19.8, 6.2), v(-6.2, 17.6, 10.6)], 8);
    for c in common::tube_chunks(&tt, &linspace(3.7, 0.8, tt.len()).collect::<Vec<_>>(), 12, true) {
        o.push(add(c, 1.0));
    }
    let e = (tt[tt.len() - 1] - tt[tt.len() - 6]).unit();
    let mm = basis(e, v(0.7, 0.2, 0.6));
    let fin = tt[tt.len() - 3];
    for (s, k) in [(1.0, 3.3), (-1.0, 2.5)] {
        // upper and lower lobe of the fin
        let d = (mm.0[1] * s * 0.85 - e * 0.5).unit();
        o.push(add(Ellipsoid(fin + d * k * 0.62, v(cfg.pick(0.5, 0.66), 1.6, k), basis(d, e)), 0.5));
    }
    (o, fin)
}

/// Inside of the neck's sweep: away from its back.
fn belly(i: usize) -> V3 {
    let t = (NECK[(i + 1).min(NECK.len() - 1)] - NECK[i - 1]).unit();
    let up = BODY.r.0[1].lerp(HEAD.r.0[1], i as f64 / (NECK.len() - 1) as f64);
    -up.perp(t)
}

fn side(i: usize) -> V3 {
    (NECK[(i + 1).min(NECK.len() - 1)] - NECK[i - 1]).unit().cross(belly(i))
}

/// Swept wing from root to tip: a thick leading edge, a thin trailing one, five rows of finger bones.
#[derive(Clone, Copy)]
struct Flipper {
    o: V3,
    /// Along it, across it (toward the trailing edge), out of its face.
    m: M3,
    len: f64,
    w: f64,
    droop: f64,
    sweep: f64,
    edge: f64,
    lo: V3,
    hi: V3,
}

impl Flipper {
    fn new(cfg: &Cfg, root: V3, tip: V3, [chord, normal]: [V3; 2], [w, droop, sweep]: [f64; 3]) -> Flipper {
        let len = (tip - root).len();
        let e = (tip - root) / len;
        let n = normal.perp(e);
        let c = n.cross(e);
        let c = if c.dot(chord) < 0.0 { -c } else { c };
        let q = V3::splat(w * 1.5 + sweep + droop + 1.2);
        let edge = cfg.pick(0.36, 0.52);
        Flipper { o: root, m: M3([e, c, n]), len, w, droop, sweep, edge, lo: root.min(tip) - q, hi: root.max(tip) + q }
    }
    /// Point at t along the length and y (-1 leading .. 1 trailing) across.
    fn p(&self, t: f64, y: f64) -> V3 {
        self.o + self.m * v(t * self.len, y * self.half(t) + self.sweep * t * t, -self.droop * t * t)
    }
    fn half(&self, t: f64) -> f64 {
        self.w * (0.6 + 1.9 * t * (1.0 - t)) * (1.0 - t.powi(4)).clamp(0.02, 1.0).sqrt()
    }
}

impl Prim for Flipper {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let V3([x, y, z]) = self.m.inv(p - self.o);
        let t = (x / self.len).clamp(0.0, 1.0);
        let half = self.half(t);
        let (y, z) = (y - self.sweep * t * t, z + self.droop * t * t);
        let u = (y / half).clamp(-1.3, 1.3);
        let a = u.abs();
        let foil = (1.0 - a.powf(2.2)).clamp(0.0, 1.0) * (0.62 - 0.3 * u) * (1.55 - 0.75 * t)
            + 1.5 * (1.0 - t).powi(3) * (1.0 - a * a).clamp(0.0, 1.0);
        let k = if a < 1.0 { ((t - 0.2) / 0.15).clamp(0.0, 1.0) * ((0.96 - t) / 0.12).clamp(0.0, 1.0) } else { 0.0 };
        let row = ((u + 0.05) * PI * 2.5).cos().clamp(0.0, 1.0).powf(1.5);
        let joint = 0.55 + 0.45 * (x * 1.55 + 0.8 * (u * 2.5).round_ties_even()).cos().abs();
        let ragged = 0.2 * (2.9 * x).sin() * (1.3 * x + 1.0).sin() * (u * 2.0).clamp(0.0, 1.0);
        let plan = (y.abs() - half + ragged).max((x - self.len).max(-x - 1.5));
        smax(z.abs() - self.edge - foil - 0.4 * k * row * joint, plan, 0.4) * 0.68
    }
}

fn flippers(cfg: &Cfg) -> [Flipper; 4] {
    let b = &BODY;
    [
        Flipper::new(cfg, b.p(v(4.6, 0.3, 4.4)), v(21.6, 1.4, 20.0), [v(0.3, 1.0, -0.4), v(-0.5, 0.35, 0.8)], [3.5, 2.2, 2.4]),
        Flipper::new(cfg, b.p(v(-4.6, 0.6, 4.6)), v(-13.6, 11.0, 20.4), [v(0.0, 1.0, -0.7), v(0.55, 0.3, 0.8)], [3.5, 2.2, 2.4]),
        Flipper::new(cfg, b.p(v(4.4, 0.4, -5.6)), v(21.4, 9.2, 5.6), [v(0.2, 1.0, 0.0), v(-0.2, 0.0, 1.0)], [2.7, 1.2, 1.6]),
        Flipper::new(cfg, b.p(v(-4.4, 0.4, -5.6)), v(-11.4, 14.6, 5.0), [v(0.2, 1.0, 0.0), v(0.2, 0.0, 1.0)], [2.7, 1.2, 1.2]),
    ]
}

/// Flat skull in the frame HEAD (x side, y up, z forward), the jaws driven wide apart.
fn head_parts(cfg: &Cfg) -> [Vec<Op>; 2] {
    let ll = &HEAD;
    let up = Local { c: ll.p(v(0.0, 0.1, 0.4)), r: ll.r * rot(-GAPE * 0.42, 0.0, 0.0), s: ll.s };
    let lo = Local { c: ll.p(v(0.0, -0.35, 0.4)), r: ll.r * rot(GAPE * 0.58, 0.0, 0.0), s: ll.s };
    let (mut o, mut h) = (Vec::new(), Vec::new());
    o.push(add(ll.ell(v(0.0, 0.15, -0.1), v(1.95, 1.5, 2.0), M3::ID), 0.8));
    o.push(add(up.ell(v(0.0, 0.45, 1.5), v(1.9, 1.0, 2.0), M3::ID), 0.5));
    o.push(add(up.ell(v(0.0, 0.4, 3.9), v(1.35, 0.78, 2.6), M3::ID), 0.5));
    o.push(add(up.ell(v(0.0, 0.32, 5.9), v(0.95, 0.66, 1.1), M3::ID), 0.4));
    o.push(add(lo.ell(v(0.0, -0.35, 1.8), v(1.65, 0.75, 2.6), M3::ID), 0.4));
    o.push(add(lo.ell(v(0.0, -0.32, 4.2), v(1.1, 0.6, 1.9), M3::ID), 0.4));
    o.push(add(lo.ell(v(0.0, -0.3, 5.5), v(0.85, 0.58, 0.8), M3::ID), 0.3));
    for s in [-1.0, 1.0] {
        // jaw muscle
        o.push(add(
            limb(
                &[up.p(v(s * 1.55, 0.2, 0.4)), ll.p(v(s * 1.75, -0.25, 0.5)), lo.p(v(s * 1.45, -0.2, 0.9))],
                &[0.75, 0.8, 0.7],
                5,
            ),
            0.4,
        ));
        // brow
        h.push(add(
            limb(
                &[
                    up.p(v(s * 1.15, 1.0, 0.1)),
                    up.p(v(s * 1.35, 1.12, 1.6)),
                    up.p(v(s * 0.85, 0.95, 3.1)),
                    up.p(v(s * 0.45, 0.85, 4.6)),
                ],
                &[0.35, 0.5, 0.36, 0.28],
                6,
            ),
            0.25,
        ));
        let e = v(s * 1.42, 0.62, 2.05);
        h.push(sub(up.ell(e + v(s * 0.35, 0.02, 0.05), v(0.6, 0.5, 0.72), M3::ID), 0.12));
        h.push(add(up.sphere(e + v(s * 0.02, 0.0, 0.0), 0.56), 0.0));
        if !cfg.fdm {
            h.push(add(up.ell(e + v(s * 0.12, -0.42, 0.0), v(0.42, 0.24, 0.62), M3::ID), 0.12)); // lower lid
            h.push(sub(up.ell(e + v(s * 0.6, 0.02, 0.05), v(0.16, 0.36, 0.12), M3::ID), 0.03)); // slit pupil
        }
        h.push(sub(up.ell(v(s * 0.5, 1.12, 5.0), v(0.2, 0.28, 0.4), M3::ID), 0.1)); // nostril
        h.push(sub(up.ell(v(s * 0.8, 1.75, -0.2), v(0.45, 0.5, 1.0), M3::ID), 0.4)); // temple
        // lips
        h.push(add(
            limb(
                &[
                    up.p(v(s * 1.5, -0.1, 1.4)),
                    up.p(v(s * 1.32, -0.08, 3.4)),
                    up.p(v(s * 1.0, -0.05, 5.4)),
                    up.p(v(s * 0.45, -0.02, 6.6)),
                ],
                &[0.3, 0.36, 0.36, 0.34],
                6,
            ),
            0.12,
        ));
        h.push(add(
            limb(
                &[
                    lo.p(v(s * 1.4, 0.0, 1.5)),
                    lo.p(v(s * 1.1, 0.05, 3.5)),
                    lo.p(v(s * 0.85, 0.05, 5.2)),
                    lo.p(v(s * 0.4, 0.05, 6.0)),
                ],
                &[0.3, 0.34, 0.34, 0.32],
                6,
            ),
            0.12,
        ));
    }
    // throat
    h.push(sub(ll.cone(v(0.0, -0.15, 1.1), v(0.0, -0.35, 4.6), 0.55, 1.0), 0.2));
    h.push(sub(up.ell(v(0.0, -0.3, 3.6), v(0.78, cfg.pick(0.34, 0.22), 2.2), M3::ID), 0.12));
    h.push(sub(lo.ell(v(0.0, 0.3, 3.2), v(0.78, cfg.pick(0.36, 0.22), 2.0), M3::ID), 0.12));
    // tongue
    h.push(add(
        limb(
            &[lo.p(v(0.0, -0.1, 1.2)), lo.p(v(0.0, 0.15, 2.8)), lo.p(v(0.0, 0.3, 4.4))],
            &[0.5, 0.52, if !cfg.fdm { 0.36 } else { 0.45 }],
            5,
        ),
        0.1,
    ));
    let (r0, r1) = (cfg.pick(0.48, 0.78), cfg.pick(0.2, 0.44)); // fangs, splayed; the two rows alternate
    for s in [-1.0, 1.0] {
        for i in 0..cfg.choose(7, 4) {
            let z = 2.2 + cfg.pick(0.66, 1.15) * i as f64;
            let x = s * (1.42 - 0.03 * z - 0.55 * (z - 5.0).max(0.0).powf(1.2) * 0.45);
            let ln = [0.6, 0.85, 0.7, 1.1, 0.8, 1.3, 1.0][i] * cfg.pick(1.0, 0.85);
            h.push(add(up.cone(v(x, 0.0, z), v(x * 1.16, -ln - 0.1, z - 0.12), r0, r1), 0.06));
            let z = 2.1 + cfg.pick(0.6, 1.05) * i as f64;
            let x = s * (1.28 - 0.06 * z - 0.4 * (z - 4.6).max(0.0).powf(1.2) * 0.5);
            h.push(add(lo.cone(v(x, 0.0, z), v(x * 1.16, ln * 0.92 + 0.1, z - 0.12), r0, r1), 0.06));
        }
    }
    [o, h]
}

/// Pebbled hide, creases gathered in the bends of the neck, ribs, belly folds, old scars.
fn skin(cfg: &Cfg, f: &mut Field, seed: u64, paddles: &[Flipper], fin: V3) {
    let near = |d: f32| d.abs() < 0.8;
    // the neck's line
    let steps = (0..NECK.len()).map(|i| i as f64).collect::<Vec<_>>();
    let fine = linspace(0.0, NECK.len() as f64 - 1.0, 900).collect::<Vec<_>>();
    let line = fine.iter().map(|&t| interp3(t, &steps, &NECK)).collect::<Vec<_>>();
    let radius = fine.iter().map(|&t| interp(t, &steps, &NECK_R)).collect::<Vec<_>>();
    let along = arclen(&line);
    // curvature: + on the inside of a bend
    let bend = gradient(&gradient(&line).into_iter().map(|t| t.unit()).collect::<Vec<_>>());
    let step = gradient(&along.iter().map(|&s| v(s, 0.0, 0.0)).collect::<Vec<_>>());
    let bend = bend.into_iter().zip(step).map(|(t, s)| t / s[0]).collect::<Vec<_>>();
    let line = Sites::new(line, 0.6);
    // pebbles
    let mut rng = Rng::new(seed);
    let a = cfg.pick(0.8, 1.35);
    let ([_, ny, nz], lo, h) = (f.n, f.lo, f.h);
    let node = |i: usize| lo + v((i / (ny * nz)) as f64, (i / nz % ny) as f64, (i % nz) as f64) * h;
    let skin = f.d.iter().enumerate().filter(|&(_, &d)| near(d)).step_by(7).map(|(i, _)| node(i)).collect::<Vec<_>>();
    let skin = Sites::new(skin, 0.5);
    let axis = |k: usize| arange(lo[k] - a, lo[k] + h * f.n[k] as f64 + a, a).collect::<Vec<_>>();
    let (xs, ys, zs) = (axis(0), axis(1), axis(2));
    let mut pebbles = Vec::new();
    for &x in &xs {
        for &y in &ys {
            for &z in &zs {
                let c = v(x, y, z);
                let [(_, d)] = skin.nearest(c, 2.0 * a);
                if d < 2.0 * a {
                    pebbles.push(c + v(rng.uniform(-0.38, 0.38), rng.uniform(-0.38, 0.38), rng.uniform(-0.38, 0.38)) * a);
                }
            }
        }
    }
    let pebbles = Sites::new(pebbles, a);
    let noise = Noise3::new(2.6, seed + 3);
    // scars: raked lines across the neck and the left breast
    let breast = [BODY.p(v(3.4, -4.0, 5.0)), BODY.r.0[0] * -0.6 + BODY.r.0[2], -BODY.r.0[1]];
    let scars = [[NECK[34], side(34), belly(34)], [NECK[46], side(46), belly(46)], breast].map(|[c, d, e]| {
        let d = (d + d.cross(e) * 0.5).unit();
        [c, d, e, e.unit().cross(d)]
    });
    f.map(|p, d| {
        if !near(d as f32) {
            return d;
        }
        let q = BODY.r.inv(p - BODY.c);
        let n = noise.at(p);
        let [(i, dist)] = line.nearest(p, 6.6);
        let on_neck = ((radius[i] + 1.1 - dist) / 0.5).clamp(0.0, 1.0) * ((along[i] - 7.0) / 3.0).clamp(0.0, 1.0);
        let inner = ((p - line.pts[i]).dot(bend[i]) * 2.6).clamp(0.0, 1.0);
        let [(_, d0), (_, d1)] = pebbles.nearest(p, 3.0 * a);
        let gap = ((d1 - d0) / (0.45 * a)).clamp(0.0, 1.0);
        let back = ((q[1] + 2.0) / 3.0).clamp(0.25, 1.0); // stronger on the back
        let on = |g: &Flipper| {
            ((1.2 - g.at(p)) / 0.5).clamp(0.0, 1.0) * (((p - g.o).dot(g.m.0[0]) / g.len - 0.12) / 0.15).clamp(0.0, 1.0)
        };
        let paddle = paddles.iter().map(on).fold(((4.2 - (p - fin).len()) / 1.2).clamp(0.0, 1.0), f64::max);
        let mut disp = (0.115 * gap * (2.0 - gap) - 0.06) * (if on_neck > 0.5 { 0.75 } else { back }) * (1.0 - 0.8 * paddle);
        // creases of the neck
        let crease = (along[i] * PI / 1.45 + 0.9 * n).sin().abs().powf(0.55);
        disp += on_neck * (0.1 + 0.2 * inner) * (crease - 0.75);
        // ribs on the flanks, belly folds in front
        let inside = v(q[0] / 8.6, q[1] / 6.6, q[2] / 10.8).len() < 1.0;
        let trunk = if inside { ((8.6 - q[2].abs()) / 2.0).clamp(0.0, 1.0) } else { 0.0 };
        let flank = ((q[0].abs() - 2.6) / 1.4).clamp(0.0, 1.0) * ((q[1] + 2.4) / 1.5).clamp(0.0, 1.0);
        disp += 0.32 * trunk * flank * (((q[2] - 0.45 * q[1] + 0.3 * n) * PI / 1.75).sin().abs().powf(0.8) - 0.6);
        let front = ((-q[1] - 2.4) / 1.2).clamp(0.0, 1.0) * trunk;
        disp += 0.26 * front * (((q[2] + 0.09 * q[0].powi(2)) * PI / 1.35).sin().abs().powf(0.6) - 0.75);
        disp -= 0.2 * front * (-(q[0] / 0.3).powi(2)).exp(); // midline
        for [c, d, e, up] in scars {
            let w = p - c;
            if w.len() < 5.0 && w.dot(e) > 0.0 {
                let end = ((2.6 - w.dot(d).abs()) / 1.2).clamp(0.0, 1.0);
                for j in [-1.0, 0.0, 1.0] {
                    let across = w.dot(up) - 0.8 * j - 0.1 * w.dot(d).sin();
                    disp -= 0.24 * (-(across / 0.2).powi(2)).exp() * end;
                }
            }
        }
        let k = HEAD.r.inv(p - HEAD.c) / HEAD.s;
        if k.len() < 9.0 {
            disp *= 1.0 - 0.7 * ((k[2] - 0.3) / 1.2).clamp(0.0, 1.0);
        }
        d - disp
    });
}

/// Whaler's iron deep in the back, its line trailing into the sea; barnacles round it.
fn harpoon(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let b = &BODY;
    let p = f.surface_point(b.p(v(-1.6, 0.0, 1.0)), b.r * v(-0.15, 1.0, 0.1), 9.0).ok_or("no back for the harpoon")?;
    let d = v(-0.1, 0.72, 0.8).unit();
    f.add(Ring(p, (b.r * v(-0.2, 1.0, 0.1)).unit(), 0.85, cfg.pick(0.34, 0.45)), 0.25); // healed lip of the wound
    f.add(Cone(p - d * 1.5, p + d * 3.2, cfg.pick(0.42, 0.56), cfg.pick(0.42, 0.56)), 0.1);
    f.add(Cone(p + d * 3.0, p + d * 8.0, 0.66, 0.6), 0.05);
    for t in [3.0, 3.5, 4.0] {
        f.add(Ring(p + d * t, d.unit(), 0.66, cfg.pick(0.26, 0.36)), 0.05);
    }
    // splintered end
    for a in 0..3 {
        let o = v((2.1 * a as f64).cos(), 0.2 * (a as f64).sin(), (2.1 * a as f64).sin()) * 0.3;
        f.add(Cone(p + d * 7.6 + o, p + d * (8.6 + 0.45 * a as f64) + o * 1.3, 0.4, cfg.pick(0.28, 0.5)), 0.05);
    }
    let r = cfg.pick(0.36, 0.55);
    let q = p + d * 3.5;
    let mut pp = vec![q + v(0.5, 0.3, 0.0)];
    for (x, z) in [(-0.6, 1.0), (-1.2, -1.5), (-1.4, -4.5), (-1.8, -7.5)] {
        // down the back
        let s = f.surface_point(b.p(v(x, 0.0, z)), b.r * v(0.0, 1.0, 0.0), 9.0);
        pp.push(s.unwrap_or(pp[pp.len() - 1] + v(0.0, 0.5, -2.5)) + b.r * v(0.0, 0.2, 0.0));
    }
    pp.push(v(pp[pp.len() - 1][0] - 0.6, pp[pp.len() - 1][1] + 1.6, 1.4));
    f.add(limb(&pp, &vec![r; pp.len()], 8), 0.06);
    let mut rng = Rng::new(12);
    for i in 0..cfg.choose(26, 12) {
        let (x, z) = if i % 2 == 1 {
            (rng.normal(3.0, 1.1), rng.normal(1.2, 1.4))
        } else {
            (rng.normal(-3.8, 0.9), rng.normal(-1.5, 1.5))
        };
        let vv = b.r * v(x * 0.12, 1.0, 0.0);
        let Some(s) = f.surface_point(b.p(v(x, 0.0, z)), vv, 8.0) else { continue };
        let vv = vv.unit();
        let k = if !cfg.fdm { rng.uniform(0.55, 0.95) } else { 0.95 };
        f.add(Cone(s - vv * 0.2, s + vv * 0.55 * k, 0.8 * k, 0.5 * k), 0.06);
        f.sub(Sphere(s + vv * 1.15 * k, 0.4 * k), 0.04);
    }
    Ok(())
}

fn hull_w(x: f64) -> f64 {
    WID * (1.0 - (x / 11.3).clamp(0.0, 1.0).powf(2.3)).clamp(0.02, 1.0)
}

fn sheer(x: f64) -> f64 {
    4.9 + 0.022 * x.clamp(0.0, 12.0).powi(2)
}

fn keel(x: f64) -> f64 {
    0.012 * x.clamp(0.0, 12.0).powf(2.3)
}

fn skiff_ops(cfg: &Cfg, seed: u64) -> Vec<Op> {
    let cfg = *cfg;
    let n = cfg.choose(5, 4); // strakes a side
    let mut rng = Rng::new(seed);
    let jag = rng.uniforms(-2.2, 1.6, 2 * n);
    let shell = move |p: V3| {
        let V3([x, y, z]) = B.r.inv(p - B.c);
        let (w, g) = (hull_w(x), sheer(x));
        let dep = g - keel(x);
        let a = (y / w).atan2((g - z) / dep); // 0 at the keel, +-pi/2 at the rail
        let r = ((y / w).powi(2) + ((g - z) / dep).powi(2)).sqrt();
        let s = (a.abs() / (PI / 2.0) * n as f64).clamp(0.0, n as f64 - 0.001);
        let lap = cfg.pick(0.34, 0.36) * (1.0 - s.fract()) - 0.12; // each strake laps over the one below
        let ribs = 0.3 * ((x * 2.0 * PI / 2.7).cos() * 3.0 - 1.8).clamp(0.0, 1.0);
        let d = (r - 1.0) * w.min(dep) * 0.8;
        let t = cfg.pick(0.46, 0.74);
        let wall = (d - t - lap).max(-d - t - ribs);
        let i = s as usize + if y > 0.0 { n } else { 0 };
        let end = -7.0 + jag[i] + 0.8 * (modulo(modulo(s, 1.0) * 2.0, 1.0) - 0.5).abs() * 2.0 + 0.25 * (9.0 * s).sin();
        let wall = wall.max((keel(x) - 0.75 - z).max(y.abs() - w - 0.95));
        smax(smax(wall * 0.85, z - g, 0.1), (end - x).max(x - 11.2) * 0.8, 0.1)
    };
    let (lo, hi) = (B.p(v(1.5, 0.0, 3.5)) - V3::splat(13.0), B.p(v(1.5, 0.0, 3.5)) + V3::splat(13.0));
    let mut o = vec![add(Func(shell, lo, hi), 0.0)];
    for s in [-1.0, 1.0] {
        // rails
        let xs = linspace(-6.6 + (if s > 0.0 { 1.4 } else { 0.0 }), 10.9, 12).collect::<Vec<_>>();
        o.push(add(
            limb(
                &xs.iter().copied().map(|x| B.p(v(x, s * (hull_w(x) + 0.12), sheer(x)))).collect::<Vec<_>>(),
                &vec![0.55; 12],
                3,
            ),
            0.08,
        ));
    }
    // keel
    o.push(add(
        limb(
            &[-6.5, -2.0, 2.0, 6.0, 8.8].into_iter().map(|x| B.p(v(x, 0.0, keel(x) - 0.45))).collect::<Vec<_>>(),
            &vec![0.6; 5],
            5,
        ),
        0.1,
    ));
    // stem
    o.push(add(
        limb(
            &[B.p(v(8.6, 0.0, keel(8.6) - 0.1)), B.p(v(10.6, 0.0, 2.9)), B.p(v(11.4, 0.0, 5.4)), B.p(v(11.7, 0.0, 9.0))],
            &[0.6, 0.62, 0.66, 0.72],
            6,
        ),
        0.12,
    ));
    o.push(add(B.cuboid(v(3.2, 0.0, 3.7), v(1.15, 4.6, 0.42), 0.12, M3::ID), 0.05)); // thwart
    o.push(add(B.cuboid(v(8.6, 0.0, 5.4), v(1.7, 1.55, 0.4), 0.12, M3::ID), 0.1)); // foredeck
    o.push(add(Ring(B.p(v(8.6, 0.0, 6.1)), (B.r * v(0.0, 1.0, 0.0)).unit(), 0.7, cfg.pick(0.3, 0.46)), 0.06)); // mooring ring
    // painter: a line made fast to the ring, over the bow and into the sea
    let r = cfg.pick(0.33, 0.55);
    o.push(add(
        limb(
            &[v(8.6, 0.6, 6.2), v(9.7, 1.3, 6.1), v(10.3, 2.2, 5.0), v(9.3, 3.2, 2.2), v(8.0, 4.1, -0.6), v(6.6, 4.8, -2.6)]
                .into_iter()
                .map(|vv| B.p(vv))
                .collect::<Vec<_>>(),
            &vec![r; 6],
            6,
        ),
        0.06,
    ));
    // bottom boards: hide the bilge and carry the man's heels
    for y in [-1.5, 0.0, 1.5] {
        o.push(add(B.cuboid(v(-0.6 + 0.4 * y, y, 1.15), v(5.6, 0.66, 0.5), 0.1, M3::ID), 0.04));
    }
    // sprung planks at the break
    for (y, z, dy, dz, ln) in [(-4.6, 3.4, -0.35, 0.25, 4.4), (4.4, 2.2, 0.45, 0.1, 4.0), (1.4, 0.7, 0.15, 0.55, 3.6)] {
        let d = (B.r * v(-1.0, dy, dz)).unit();
        let p = B.p(v(-5.0, y, z));
        let mm = basis(d, B.r.0[2]);
        o.push(add(Cuboid(p + d * ln / 2.0, v(cfg.pick(0.42, 0.68), 0.8, ln / 2.0), 0.1, mm), 0.05));
        for j in [-1.0, 0.0, 1.0] {
            let q = p + d * (ln - 0.3) + mm.0[1] * 0.5 * j;
            o.push(add(
                Cone(q, q + d * (0.9 + (if j == 0.0 { 0.5 } else { 0.0 })), cfg.pick(0.38, 0.6), cfg.pick(0.25, 0.54)),
                0.04,
            ));
        }
    }
    o
}

/// Thrown back on the thwart, heels braced, both hands on the oar.
fn man(cfg: &Cfg, f: &mut Field) {
    let (ll, s) = (&MAN, MAN.s);
    let neck = ll.p(v(0.0, 2.5, 7.9));
    let chest = ll.p(v(0.0, 1.9, 5.3));
    f.add(
        limb(
            &[ll.p(v(0.0, 0.2, 0.9)), ll.p(v(0.0, 1.0, 3.0)), chest, ll.p(v(0.0, 2.4, 7.0))],
            &[2.2 * s, 2.1 * s, 2.35 * s, 1.6 * s],
            6,
        ),
        0.2,
    );
    let sh = Pair([-1.0, 1.0].map(|k: f64| ll.p(v(k * 2.55, 2.0, 6.6))));
    f.add(limb(&[sh[-1.0], ll.p(v(0.0, 2.3, 7.0)), sh[1.0]], &[1.35 * s, 1.5 * s, 1.35 * s], 5), 0.5);
    // smock skirt over the lap
    f.add(ll.ell(v(0.0, -0.3, 0.7), v(2.7, 2.3, 1.5), M3::ID), 0.5);
    for i in 0..cfg.choose(7, 4) {
        // drag folds across the smock
        let a = -1.1 + 2.2 * i as f64 / (cfg.pick(7.0, 4.0) - 1.0);
        let on = |z: f64| {
            let b = a + 0.09 * z;
            f.surface_point(ll.p(v(0.0, 0.9 + 0.23 * z, z)), ll.r * v(b.sin(), -b.cos(), 0.0), 5.0)
        };
        if let Some(pp) = [0.8, 2.4, 4.2, 5.6].into_iter().map(on).collect::<Option<Vec<_>>>() {
            f.sub(limb(&pp, &[0.1, 0.24, 0.24, 0.08], 5), 0.18);
        }
    }
    let ring = linspace(0.0, 2.0 * PI, 17)
        .filter_map(|a| f.surface_point(ll.p(v(0.0, 0.7, 2.0)), ll.r * v(a.cos(), a.sin(), 0.1), 5.0))
        .collect::<Vec<_>>();
    f.add(limb(&ring, &vec![cfg.pick(0.34, 0.46); ring.len()], 3), 0.08); // rope belt
    // legs: breeches to the knee, bare feet braced on the boards
    for (k, kn, an) in [(-1.0, v(-2.0, -3.9, 3.0), v(-2.3, -6.6, -0.7)), (1.0, v(2.4, -3.3, 4.2), v(2.3, -5.6, -0.4))] {
        let (hip, kn, an) = (ll.p(v(k * 1.25, -0.2, 0.5)), ll.p(kn), ll.p(an));
        f.add(
            robed::folded(
                &[hip, (hip + kn) / 2.0, kn, kn * 0.72 + an * 0.28],
                &[1.7 * s, 1.6 * s, 1.35 * s, 1.45 * s],
                &[0.1, 0.16, 0.12, 0.2],
                8,
                Folds { n: 7.0, twist: 0.3, seed: k, soft: 0.25 },
            ),
            0.4,
        );
        f.add(limb(&[kn, kn * 0.55 + an * 0.45, an], &[1.0 * s, 1.02 * s, 0.68 * s], 6), 0.12);
        let (mut body, det) = human::bare_foot_ops(cfg, an, ll.r * v(0.12 * k, -1.0, 0.0), an[2] - 1.15, 0.9, 1.0);
        body.extend(cfg.choose(det, Vec::new()));
        f.apply_ops(&body);
    }
    // arms
    for (k, t, pole) in [(-1.0, 0.4, v(0.0, 0.2, -1.0)), (1.0, 0.16, v(0.9, 0.3, -0.5))] {
        let c = oar(t);
        let d = (*OAR1 - OAR0).unit();
        let (el, wr) = two_bone(sh[k], c, 4.5 * s, 4.7 * s, ll.r * v(k * 0.5 + pole[0], pole[1], pole[2]));
        let out = (el - c).unit();
        f.add(
            robed::folded(
                &[sh[k], (sh[k] + el) / 2.0, el, el * 0.7 + wr * 0.3],
                &[1.35 * s, 1.3 * s, 1.15 * s, 1.2 * s],
                &[0.08, 0.14, 0.12, 0.16],
                8,
                Folds { n: 7.0, twist: 0.5, seed: k, soft: 0.25 },
            ),
            0.35,
        );
        let w = c + out * 1.1;
        f.add(limb(&[el, el * 0.6 + w * 0.4, w], &[0.9 * s, 0.98 * s, 0.68 * s], 5), 0.12);
        f.apply_ops(&figure::grip_ops_end(cfg, c, d, out, 0.55, 0.98, 1.0));
    }
    // head: thrown back, yelling
    let hh = Local { c: ll.p(v(0.0, 2.0, 10.0)), r: ll.r * rot(-24.0, 0.0, 6.0), s: 0.9 };
    f.add(Cone(neck - v(0.0, 0.0, 0.6), hh.p(v(0.0, 0.4, -1.0)), 1.2 * s, 1.15 * s), 0.3);
    let (mut body, det) = bandit::head_at(cfg, (hh.c, hh.r, hh.s), false, false, 1.0, 1.0, true);
    body.extend(det);
    f.apply_ops(&body);
    f.add(hh.ell(v(0.0, -1.35, -2.35), v(1.1, 0.95, 0.75), M3::ID), 0.25);
    f.sub(hh.ell(v(0.0, -2.35, -1.75), v(cfg.pick(0.62, 0.58), 0.8, cfg.pick(0.72, 0.6)), M3::ID), 0.08);
    for k in [-1.0, 1.0] {
        f.add(
            yokai::rod(
                cfg,
                &[hh.p(v(k * 0.3, -2.22, 0.95)), hh.p(v(k * 0.8, -2.1, 0.95)), hh.p(v(k * 1.3, -1.65, 0.5))],
                &[0.25, 0.28, 0.22],
                4,
            ),
            0.08,
        );
    }
    let mut rng = Rng::new(5);
    for (row, n) in [(0.0, 11), (1.0, 9)] {
        // beard
        for i in 0..n {
            let a = (-105.0 + 210.0 * (i as f64 + 0.5 * row) / (n as f64 - 0.5)).to_radians();
            if a.abs() < 0.55 && row > 0.0 {
                continue;
            }
            let p = v(1.35 * a.sin(), -0.4 - 1.35 * a.cos(), -1.5 - 1.2 * a.cos().powi(2) + 0.45 * row);
            let e = p + v(0.5 * a.sin(), -0.35 * a.cos() + 0.35, -1.3 * rng.uniform(0.8, 1.2));
            f.add(
                yokai::rod(cfg, &[hh.p(p), hh.p((p + e) / 2.0 + v(0.0, -0.15, 0.0)), hh.p(e)], &[0.44, 0.42, 0.26], 4),
                cfg.pick(0.08, 0.3),
            );
        }
    }
    for i in 0..cfg.choose(13, 8) {
        // hair under the cap
        let a = (-125.0 + 250.0 * i as f64 / (cfg.pick(13.0, 8.0) - 1.0)).to_radians() + PI;
        let p = v(1.7 * a.sin(), 0.35 - 1.95 * a.cos(), 0.5);
        if p[1] < -0.9 {
            continue;
        }
        let e = p + v(0.45 * a.sin(), 0.5, -1.7 - 0.3 * (i % 2) as f64);
        f.add(
            yokai::rod(cfg, &[hh.p(p), hh.p((p + e) / 2.0 + v(0.25 * a.sin(), 0.2, 0.0)), hh.p(e)], &[0.48, 0.46, 0.3], 5),
            0.12,
        );
    }
    // knitted cap with a turned-up brim
    f.add(hh.ell(v(0.0, 0.45, 1.2), v(2.05, 2.3, 1.95), rot(-16.0, 0.0, 0.0)), 0.05);
    f.add(hh.ell(v(0.1, 1.5, 2.3), v(1.3, 1.5, 1.0), rot(-30.0, 0.0, 0.0)), 0.6);
    for k in [0.0, 0.62] {
        let pp = linspace(0.0, 2.0 * PI, 17)
            .map(|a| hh.p(v(1.98 * a.sin(), 0.3 - 2.2 * a.cos(), 0.92 + k + 0.62 * a.cos() * 0.55)))
            .collect::<Vec<_>>();
        f.add(limb(&pp, &vec![cfg.pick(0.4, 0.48); 17], 3), 0.05);
    }
    if !cfg.fdm {
        for i in 0..26 {
            // ribbing of the turn-up
            let a = 2.0 * PI * i as f64 / 26.0;
            let q = v(2.42 * a.sin(), 0.3 - 2.64 * a.cos(), 0.92 + 0.34 * a.cos());
            f.sub(Cone(hh.p(q - v(0.0, 0.0, 0.3)), hh.p(q + v(0.0, 0.0, 0.95)), 0.11, 0.11), 0.05);
        }
    }
    // the oar
    let d = (*OAR1 - OAR0).unit();
    f.add(Cone(OAR0 - d * 2.2, oar(0.78), 0.55, 0.55), 0.05);
    f.add(Cone(OAR0 - d * 2.4, OAR0 - d * 1.2, 0.78, 0.78), 0.05);
    let mm = M3([d.cross(HEAD.r.0[1]).unit(), d.cross(d.cross(HEAD.r.0[1]).unit()), d]); // flat between the jaws
    let (c, ln) = ((oar(0.72) + *OAR1) / 2.0, (*OAR1 - oar(0.72)).len() / 2.0);
    f.add(Ellipsoid(c + d * 0.6, v(1.45, cfg.pick(0.42, 0.7), ln + 0.8), mm), 0.3);
    f.add(Cone(oar(0.7), *OAR1, 0.55, 0.42), 0.15);
    if !cfg.fdm {
        // splitting under the teeth
        for x in [-0.6, 0.5] {
            f.sub(
                Cone(c + mm.0[0] * x - mm.0[1] * 0.45 - d * 0.5, c + mm.0[0] * x * 0.8 - mm.0[1] * 0.45 + d * 2.0, 0.12, 0.12),
                0.04,
            );
        }
    }
}

/// Distance-like coordinate of the net's outline: < 1 inside.
fn net_c(xx: f64, yy: f64) -> f64 {
    let (x, y) = (xx - 6.4, yy + 14.6);
    let a = y.atan2(x);
    (x / 8.4).hypot(y / 5.0) / (1.0 + 0.1 * (3.0 * a + 1.0).sin() + 0.06 * (5.0 * a).sin())
}

fn sea_top(seed: u64) -> Sea {
    let (n1, n2, n3) = (Noise2::new(6.0, seed), Noise2::new(1.6, seed + 1), Noise2::new(3.0, seed + 2));
    let rr = base_dims(50.0).2;
    let bow = B.p(v(4.0, 0.0, 0.0));
    Arc::new(move |xx: f64, yy: f64| {
        let q = ((xx - WL[0]) / WR[0]).hypot((yy - WL[1]) / WR[1]);
        let a = (yy - WL[1]).atan2(xx - WL[0]);
        let s = (q - 1.0) * 8.1;
        let z = 1.9 + 0.7 * (0.5 * yy - 0.25 * xx + 1.4 * n1.at(xx, yy)).sin() + 0.13 * n2.at(xx, yy);
        // crests: sharpened ripples running out from the breach
        let w = ((s * 0.62 + 0.8 * n1.at(xx, yy) + 0.4 * (4.0 * a).sin()).sin().powi(2) + 0.012).sqrt();
        let z = z + 1.7 * (1.0 - w).clamp(0.0, 1.0).powf(1.5) * (-s.max(0.0) / 14.0).exp();
        // the thrown-up lip
        let z = z + (1.8 + 0.5 * (7.0 * a).sin() + 0.3 * (17.0 * a + 1.0).sin()) * (-(s / 1.6).powi(2)).exp();
        let z = z + 0.35 * n3.at(1.6 * xx, 1.6 * yy).abs() * (-((s - 1.0) / 3.0).powi(2)).exp();
        let [bx, by] = [bow[0], bow[1]];
        let z = z + 1.3 * (-(((xx - bx) / 6.0).powi(2) + ((yy - by) / 5.0).powi(2))).exp(); // swell under the bow
        let c = net_c(xx, yy);
        let z = z + 0.7 * ((1.05 - c) / 0.25).clamp(0.0, 1.0) * (0.9 + 0.5 * n3.at(xx, yy));
        z * ((rr - xx.hypot(yy)) / 1.4).clamp(0.2, 1.0).powf(0.5)
    })
}

fn sea_ops(cfg: &Cfg, top: &Sea) -> Vec<Op> {
    let rr = base_dims(50.0).2;
    let (p, w) = (cfg.pick(1.55, 2.7), cfg.pick(0.17, 0.38));
    let (cfg, sea) = (*cfg, top.clone());
    let fn_ = move |at: V3| {
        let h = sea(at[0], at[1]);
        let c = net_c(at[0], at[1]);
        let (u, vv) = (at[0] + 0.35 * (0.8 * at[1]).sin(), at[1] + 0.35 * (0.7 * at[0]).sin());
        let d = (modulo((u + vv) / 1.414, p) - p / 2.0).abs().min((modulo((u - vv) / 1.414, p) - p / 2.0).abs());
        let h = h + (if c < 1.0 { cfg.pick(0.3, 0.42) * ((w + 0.16 - d) / 0.16).clamp(0.0, 1.0) } else { 0.0 });
        (at[2] - h) * 0.6
    };
    let cfg = &cfg;
    let mut o = vec![add(Func(fn_, v(-rr, -rr, -0.7), v(rr, rr, 7.5)), 0.0)];
    let at = |x: f64, y: f64| v(x, y, top(x, y));
    // head rope and corks round the edge of the net
    let mut ee = Vec::new();
    for t in linspace(0.0, 2.0 * PI, 41) {
        let r = 1.0 + 0.1 * (3.0 * t + 1.0).sin() + 0.06 * (5.0 * t).sin();
        ee.push([6.4 + 8.4 * r * t.cos() * 0.98, -14.6 + 5.0 * r * t.sin() * 0.98]);
    }
    let ee = ee.into_iter().map(|[x, y]: [f64; 2]| {
        let k = (rr - 1.0) / x.hypot(y);
        if k > 1.0 { [x, y] } else { [x * k, y * k] }
    });
    let pp = ee.map(|e| at(e[0], e[1]) + v(0.0, 0.0, 0.15)).collect::<Vec<_>>();
    o.push(add(limb(&pp, &vec![cfg.pick(0.33, 0.5); 41], 3), 0.08));
    for i in (1..41).step_by(cfg.choose(4, 6)) {
        let d = (pp[(i + 1).min(40)] - pp[i - 1]).unit();
        o.push(add(Cone(pp[i] - d * 0.55 + v(0.0, 0.0, 0.3), pp[i] + d * 0.55 + v(0.0, 0.0, 0.3), 0.72, 0.72), 0.05));
    }
    // the catch
    for (x, y, yaw, s, tilt) in [
        (4.0, -16.0, 20.0, 1.0, 14.0),
        (8.6, -13.2, 130.0, 0.95, 22.0),
        (10.4, -16.6, -35.0, 1.05, 10.0),
        (3.2, -12.4, 200.0, 0.85, 18.0),
    ] {
        o.extend(fish_ops(
            cfg,
            &Local {
                c: at(x, y) + v(0.0, 0.0, 0.75 * s),
                r: rot(0.0, 0.0, yaw) * rot(0.0, -tilt, 0.0) * rot(62.0, 0.0, 0.0),
                s: s,
            },
        ));
    }
    o
}

/// Herring along x (head at +x), its back toward +z.
fn fish_ops(cfg: &Cfg, ll: &Local) -> Vec<Op> {
    let t = cfg.pick(0.36, 0.56);
    let mut o = vec![
        add(
            limb(
                &[ll.p(v(-2.3, 0.0, 0.1)), ll.p(v(-0.8, 0.0, 0.0)), ll.p(v(0.9, 0.0, 0.0)), ll.p(v(2.2, 0.0, -0.05))],
                &[0.42 * ll.s, 0.8 * ll.s, 0.88 * ll.s, 0.5 * ll.s],
                6,
            ),
            0.05,
        ),
        add(ll.ell(v(0.1, 0.0, 0.0), v(2.0, 0.72, 1.08), M3::ID), 0.15),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(ll.cone(v(-2.2, 0.0, 0.0), v(-3.4, 0.0, s * 1.05), 0.42, t), 0.12));
    }
    o.push(add(ll.ell(v(-0.1, 0.0, 1.1), v(0.85, t, 0.55), rot(0.0, 15.0, 0.0)), 0.08));
    for s in [-1.0, 1.0] {
        o.push(sub(ll.sphere(v(1.85, s * 0.68, 0.18), 0.22), 0.04));
        if !cfg.fdm {
            o.push(sub(
                limb(
                    &[ll.p(v(1.25, s * 0.85, 0.75)), ll.p(v(1.02, s * 0.95, 0.0)), ll.p(v(1.25, s * 0.85, -0.7))],
                    &vec![0.1; 3],
                    4,
                ),
                0.05,
            ));
        }
    }
    o
}

/// The sheet of water thrown up round the breach: a flaring wall torn into points, drops breaking off them.
fn crown_ops(cfg: &Cfg, top: &Sea, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let n = cfg.choose(17, 11);
    let turn = 2.0 * PI / n as f64;
    let mut at = rng.uniforms(-0.28, 0.28, n).into_iter().enumerate().map(|(i, u)| (i as f64 + u) * turn).collect::<Vec<_>>();
    at.sort_by(f64::total_cmp);
    let tall = |(i, h): (usize, f64)| h * if i % 3 == 0 { 1.25 } else { 0.85 };
    let hs = rng.uniforms(3.6, 6.4, n).into_iter().enumerate().map(tall).collect::<Vec<_>>();
    let wd = rng.uniforms(0.5, 0.75, n).into_iter().map(|w| turn * w).collect::<Vec<_>>();
    let points = at.iter().zip(&hs).zip(&wd).map(|((&a, &h), &w)| [a, h, w]).collect::<Vec<_>>();
    let cfg = *cfg;
    let z0 = 1.8;
    let height = move |a: f64| {
        let mut h = 1.7 + 0.35 * (5.0 * a + 1.0).sin();
        for &[a0, hh, w] in &points {
            let u = (modulo(a - a0 + PI, 2.0 * PI) - PI).abs() / w;
            h = h.max(hh * (1.0 - u).clamp(0.0, 1.0).powf(1.35) + 1.0);
        }
        h
    };
    let flare = |q: f64| 0.075 * q.clamp(0.0, 9.0).powf(1.75);
    let fn_ = move |p: V3| {
        let (x, y) = (p[0] - WL[0], p[1] - WL[1]);
        let a = (y / WR[1]).atan2(x / WR[0]);
        let s = ((x / WR[0]).hypot(y / WR[1]) - 1.0) * 8.1;
        let q = p[2] - z0;
        let t = interp(q, &[0.0, 2.0, 5.0, 9.0], &[1.0, 0.72, cfg.pick(0.42, 0.6), cfg.pick(0.36, 0.56)]);
        let t = t + cfg.pick(0.13, 0.08) * (23.0 * a + 0.5 * q).sin(); // streaks running up the sheet
        smax(((s - flare(q)).abs() - t) * 0.8, (q - height(a)) * 0.55, 0.3)
    };
    let m = 5.0;
    let mut o =
        vec![add(Func(fn_, v(WL[0] - WR[0] - m, WL[1] - WR[1] - m, -0.5), v(WL[0] + WR[0] + m, WL[1] + WR[1] + m, 11.5)), 0.5)];
    let tip = cfg.pick(0.33, 0.56);
    for (a, h) in at.iter().copied().zip(hs.iter().copied()) {
        // threads drawn out of the points
        let q = h * 0.86;
        let e = |s: f64, z: f64| v(WL[0] + WR[0] * (1.0 + s / 8.1) * a.cos(), WL[1] + WR[1] * (1.0 + s / 8.1) * a.sin(), z0 + z);
        let ln = rng.uniform(0.9, 1.9);
        let pp = vec![e(flare(q - 1.0), q - 1.0), e(flare(q + 0.6), q + 0.6), e(flare(q + 0.6) + 0.5 * ln, q + 0.6 + 0.75 * ln)];
        if {
            let q = pp[pp.len() - 1];
            q[0].hypot(q[1])
        } > 22.6
        {
            continue;
        }
        o.push(add(limb(&pp, &[0.6, if !cfg.fdm { 0.46 } else { 0.6 }, tip], 5), 0.3));
        o.push(add(Sphere(pp[pp.len() - 1], tip * rng.uniform(1.2, 1.55)), 0.15));
    }
    for _ in 0..cfg.choose(60, 20) {
        // foam beads
        let a = rng.uniform(0.0, 2.0 * PI);
        let q = rng.uniform(1.2, 1.55);
        let (x, y) = (WL[0] + WR[0] * q * a.cos(), WL[1] + WR[1] * q * a.sin());
        if x.hypot(y) < 22.5 && net_c(x, y) > 1.1 {
            o.push(add(Sphere(v(x, y, top(x, y) + 0.1), rng.uniform(0.36, 0.72)), 0.12));
        }
    }
    o
}

/// Water running off a flipper in ropes, down to the sea.
fn pour(cfg: &Cfg, f: &mut Field, paddle: &Flipper, top: &Sea) {
    for (t, y) in [(0.92, 0.6), (0.6, 0.93)] {
        let p = paddle.p(t, y);
        let (x0, y0) = (p[0], p[1]);
        let r = x0.hypot(y0);
        let g = v(x0, y0, 0.0) * (22.4 / r).min(1.0);
        let z = top(g[0], g[1]);
        let mut pp = vec![p + v(0.0, 0.0, 0.1)];
        for k in linspace(0.12, 1.0, 7) {
            let w = 0.28 * (6.0 * k + 9.0 * t).sin();
            pp.push(v(x0 + (g[0] - x0) * k + w, y0 + (g[1] - y0) * k + 0.6 * w, p[2] + (z - 0.3 - p[2]) * k));
        }
        let o = cfg.pick(0.46, 0.62);
        f.add(limb(&pp, &[0.62, o * 1.2, o, o * 1.15, o * 0.95, o * 1.15, o * 1.2, 1.1], 5), 0.3);
        let c = v(g[0], g[1], z + 0.15); // rings where it lands
        f.add(Ellipsoid(c, v(1.5, 1.5, 0.8), M3::ID), 0.4);
        if g[0].hypot(g[1]) < 21.4 {
            f.add(Ring(c, UP, 1.75, cfg.pick(0.34, 0.5)), 0.25);
        }
    }
}

/// The stern board, broken off with a yard of planking, and a keg.
fn wreck_ops(cfg: &Cfg, top: &Sea) -> Vec<Op> {
    let cfg = *cfg;
    let mut o = Vec::new();
    let z = top(17.6, -6.6);
    let kk = Local { c: v(17.6, -6.8, z + 1.5), r: rot(0.0, 0.0, 38.0) * rot(74.0, 0.0, 0.0), s: 1.0 };
    let keg = move |p: V3| {
        let V3([x, y, q]) = kk.r.inv(p - kk.c);
        let r = x.hypot(y);
        let a = y.atan2(x);
        let stave = cfg.pick(0.16, 0.0) * (1.0 - (modulo(a / (2.0 * PI) * 14.0, 1.0) - 0.5).abs() / 0.09).clamp(0.0, 1.0);
        let side = r - (2.45 - 0.045 * q * q) + stave;
        let ends = q.abs() - (if r < 1.6 { 2.75 } else { 3.2 }); // heads sunk below the chimes
        side.max(ends) * 0.85
    };
    o.push(add(Func(keg, kk.c - V3::splat(4.6), kk.c + V3::splat(4.6)), 0.05));
    for (q, r) in [(-2.6, 2.2), (-1.2, 2.42), (1.2, 2.42), (2.6, 2.2)] {
        o.push(add(Ring(kk.p(v(0.0, 0.0, q)), kk.r.0[2].unit(), r, cfg.pick(0.28, 0.4)), 0.04));
    }
    // stern board, riding upright on the swell
    let (x, y) = (-2.6, -19.2);
    let z = top(x, y);
    let ss = Local { c: v(x, y, z + 1.2), r: rot(0.0, 0.0, -14.0) * rot(-24.0, 9.0, 0.0), s: 1.0 };
    let t = cfg.pick(0.5, 0.78);
    for (i, w) in [2.7, 3.5, 4.0].into_iter().enumerate() {
        o.push(add(ss.cuboid(v(0.0, 0.12 * i as f64, -1.6 + 1.5 * i as f64), v(w, t, 0.8), 0.12, M3::ID), 0.03));
    }
    o.push(add(ss.cuboid(v(0.0, 0.0, 2.5), v(4.3, t + 0.25, 0.4), 0.15, M3::ID), 0.05));
    o.push(sub(ss.sphere(v(0.0, 0.0, 2.95), 0.85), 0.06)); // sculling notch
    for s in [-1.0, 1.0] {
        o.push(add(ss.cone(v(s * 2.2, 0.8, -2.0), v(s * 3.2, 0.8, 2.0), 0.5, 0.5), 0.05));
        o.push(add(ss.cuboid(v(s * 3.7, 1.7, 1.2), v(t * 0.9, 1.6, 0.8), 0.1, rot(0.0, s * 14.0, s * 8.0)), 0.05));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2091;
    let mut f = yokai::new_field(cfg, 50.0, 41.0, cfg.pick(0.142, 0.15));
    let (mut ops, fin) = body_ops(cfg);
    let ff = flippers(cfg);
    ops.extend(ff.map(|q| add(q, 1.1)));
    let [soft, hard] = head_parts(cfg);
    ops.extend(soft);
    f.apply_ops(&ops);
    // before the skin's relief
    let top_node = f.d.iter().enumerate().filter(|(_, d)| **d < 0.0).map(|(i, _)| i % f.n[2]).max().unwrap_or(0);
    let head_top = f.lo[2] + top_node as f64 * f.h;
    skin(cfg, &mut f, seed, &ff, fin);
    f.apply_ops(&hard);
    harpoon(cfg, &mut f)?;
    let top = sea_top(seed);
    for q in &ff[..2] {
        pour(cfg, &mut f, q, &top);
    }
    f.apply_ops(&skiff_ops(cfg, seed));
    man(cfg, &mut f);
    let mut g = yokai::new_field(cfg, 50.0, 12.0, cfg.pick(0.142, 0.15));
    g.apply_ops(&sea_ops(cfg, &top));
    g.apply_ops(&crown_ops(cfg, &top, seed));
    g.apply_ops(&wreck_ops(cfg, &top));
    let nz = g.n[2];
    for (a, b) in f.d.chunks_mut(f.n[2]).zip(g.d.chunks(nz)) {
        a.iter_mut().zip(b).for_each(|(a, &b)| *a = -smax(f64::from(-*a), f64::from(-b), 0.2) as f32);
    }
    figure(yokai::finish(cfg, &mut f, 50.0, 0.0)?, &[("head_top", head_top)])
}

//! Village Brewer (#1714), Small NPC, 25 mm base: a halfling on a stool tastes the new batch from the ladle, one eyebrow up,
//! and stirs with the other hand while the kettle boils over. The mouse under the tap of the keg has its opinion already.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::arctic::{woman, Eyes};
use crate::kits::folk::*;
use crate::kits::human::bare_foot_ops;
use crate::kits::rustic::{apron, arm, Hold};
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const DIAM: f64 = 25.0;
/// Height of the seat of the stool over the base top.
const STOOL: f64 = 3.3;
/// Middle of the kettle on the ground, its radius at the rim, and the height of the rim.
const KETTLE: V3 = v(4.5, 1.7, H);
const RIM: (f64, f64) = (3.75, 8.7);

// ---------------------------------------------------------------- frames

/// Where she stands on the stool, turned a little to the kettle.
fn stand() -> Local {
    Local(at(-4.0, 1.3, STOOL), rot(0.0, 0.0, 16.0), 1.0)
}
/// Trunk; heights are counted from the seat, as in `stand`.
fn trunk() -> Local {
    let b = stand();
    let m = b.r * rot(3.0, 0.0, 0.0);
    Local(b.p(0.0, 0.0, 5.0) - m * v(0.0, 0.0, 5.0), m, 1.0)
}
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.75, 12.5), stand().r * rot(-3.0, -5.0, -7.0), 1.02)
}
/// The bowl of the ladle under her lower lip, and the fist on its handle.
fn bowl() -> V3 {
    head_frame().p(-0.05, -3.05, -2.0)
}
fn fist() -> V3 {
    trunk().p(-3.5, -4.7, 10.5)
}
/// The stirring paddle: its place in the mash and her left fist on the shaft.
const PADDLE: (V3, V3) = (v(4.9, 1.1, H + 7.2), v(2.9, -0.1, H + 11.6));

// ---------------------------------------------------------------- the brewer

fn stool(cfg: &Cfg) -> Vec<Op> {
    let b = stand();
    let c = b.p(0.0, -0.5, 0.0);
    let mut o = vec![add(Disc(c - UP * 0.95, c, 3.05, 0.18), 0.04)];
    for a in round(3, 0.5) {
        let d = v(a.cos(), a.sin(), 0.0);
        o.push(add(Cone(c + d * 1.9 - UP * 0.6, c + d * 2.6 - UP * (STOOL + 0.1), 0.6, 0.55), 0.1));
    }
    // rungs
    for k in 0..3 {
        let q = |i: usize| { let a = 0.5 + TAU * i as f64 / 3.0; c + v(a.cos(), a.sin(), 0.0) * 2.25 - UP * 2.0 };
        o.push(add(Cone(q(k), q((k + 1) % 3), cfg.pick(0.4, 0.5), cfg.pick(0.4, 0.5)), 0.05));
    }
    if !cfg.fdm {
        // year rings in the seat
        for r in [1.0, 1.7, 2.4] {
            o.push(sub(hoop(c + UP * 0.02, UP, r, 0.09), 0.03));
        }
    }
    o
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let l = head_frame();
    let mut o = Vec::new();
    for (s, x, y, turn) in [(1.0, 1.35, -0.3, 0.3), (-1.0, -1.35, 0.1, -0.4)] {
        let (a, f) = (b.p(x, y, 1.2), b.dir(turn, -1.0, 0.0));
        o.push(add(Cone(b.p(s * 1.2, 0.2, 3.4), a, 1.15, 0.75), 0.2));
        let (foot, toes) = bare_foot_ops(cfg, a, f, H + STOOL - 0.05, 0.95, 1.0);
        o.extend(foot);
        o.extend(toes);
        let m = Local(a, M3([UP.cross(f), -f, UP]), 1.0);
        for x in [-0.4, 0.0, 0.4] {
            // hair on the instep
            o.push(add(m.tube(&[[x, -0.4, 0.3], [x * 1.4, -0.95, -0.05], [x * 1.9, -1.4, -0.4]], &[cfg.pick(0.3, 0.46), cfg.pick(0.3, 0.46)]), 0.08));
        }
    }
    let dress = Gown {
        rows: vec![[1.35, 3.25, 3.05, 0.0, 0.15], [3.4, 3.15, 2.95, 0.0, 0.05], [5.3, 2.85, 2.6, 0.0, -0.05], [6.7, 2.45, 2.2, 0.0, -0.05], [8.2, 2.65, 2.2, 0.0, 0.0], [9.6, 2.4, 1.8, 0.0, 0.15], [10.9, 1.35, 1.2, 0.0, 0.1]],
        folds: |a: f64, z: f64| ((6.2 - z) / 3.5).clamp(0.0, 1.0) * (0.22 * (9.0 * a + (2.0 * a).sin()).cos() + 0.06 * (4.0 * a).cos()),
        frame: t,
    };
    let sheet = Gown {
        rows: vec![[1.9, 3.5, 3.35, 0.0, 0.0], [3.4, 3.42, 3.22, 0.0, 0.0], [5.3, 3.12, 2.88, 0.0, -0.05], [6.7, 2.72, 2.48, 0.0, -0.05], [8.2, 2.92, 2.48, 0.0, 0.0], [9.3, 2.75, 2.15, 0.0, 0.12]],
        folds: |a: f64, z: f64| ((5.5 - z) / 3.0).clamp(0.0, 1.0) * 0.16 * (6.0 * a + 0.6).cos(),
        frame: t,
    };
    let mut trim = vec![add(dress.band(-180.0, 180.0, 1.6, 0.0, cfg.pick(0.3, 0.42)), 0.1), add(sheet.band(-180.0, 180.0, 6.6, -0.05, cfg.pick(0.36, 0.5)), 0.1)];
    // stains, and the print of a mug
    for (a, z, r) in [(-20.0, 4.7, 0.55), (-9.0, 3.9, 0.42), (10.0, 7.9, 0.48), (28.0, 2.9, 0.5)] {
        let (p, n) = sheet.on(a, z, 0.0);
        trim.push(add(Ellipsoid(p, v(r, cfg.pick(0.27, 0.36), 0.85 * r), basis(UP, n)), 0.1));
    }
    if !cfg.fdm {
        let ring: Vec<(f64, f64)> = linspace(0.0, 300.0, 13).map(|g: f64| (15.0 + 15.0 * g.to_radians().cos(), 4.6 + 0.75 * g.to_radians().sin())).collect();
        trim.push(sub(curve(&sheet.line(&ring, 0.0), &[0.13]), 0.05));
    }
    for s in [-1.0, 1.0] {
        // strap round the neck and the bow behind
        trim.push(add(t.tube(&[[s * 1.4, -1.85, 9.1], [s * 1.7, -0.8, 10.3], [s * 1.3, 0.9, 10.75], [0.0, 1.5, 10.6]], &[cfg.pick(0.33, 0.48)]), 0.12));
        trim.push(add(t.tube(&[[0.0, 2.35, 6.6], [s * 0.9, 2.95, 7.3], [s * 1.6, 2.7, 6.7], [s * 0.8, 2.6, 6.3], [0.0, 2.35, 6.6]], &[cfg.pick(0.32, 0.5)]), 0.06));
        trim.push(add(t.tube(&[[0.0, 2.35, 6.6], [s * 0.55, 2.75, 5.5], [s * 0.85, 2.95, 4.5]], &[cfg.pick(0.34, 0.5)]), 0.08));
    }
    // hop pouch at her right hip, cones looking out of it
    let (p, n) = sheet.on(-66.0, 4.9, 0.45);
    let m = Local(p, M3([UP.cross(n), -n, UP]), 1.0);
    trim.push(add(m.ell([0.0, 0.0, 0.0], [1.25, 0.95, 1.2]), 0.15));
    trim.push(add(m.cone([0.0, 0.4, 0.6], [0.0, 0.5, 1.75], 0.6, 0.45), 0.1));
    trim.push(add(hoop(m.p(0.0, -0.05, 0.85), UP, 0.95, cfg.pick(0.3, 0.42)), 0.06));
    for (x, y, lean) in cfg.choose(vec![(-0.5, 0.0, -16.0), (0.5, 0.05, 18.0), (0.0, -0.5, 0.0)], vec![(-0.5, -0.1, -14.0), (0.5, -0.1, 14.0)]) {
        trim.extend(hop(cfg, &Local(m.p(x, y, 1.45), m.r * rot(10.0, lean, 0.0), 1.0)));
    }
    // bung mallet through the string at her left hip
    let (p, n) = sheet.on(72.0, 6.6, 0.4);
    let m = Local(p, M3([UP.cross(n), -n, UP]) * rot(0.0, 10.0, 0.0), 1.0);
    trim.push(add(m.cone([0.0, 0.0, 0.8], [0.0, 0.0, -3.0], cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.06));
    trim.push(add(Disc(m.p(-1.35, 0.0, 1.35), m.p(1.35, 0.0, 1.35), 0.82, 0.16), 0.05));
    for x in [-0.95, 0.95] {
        trim.push(add(hoop(m.p(x, 0.0, 1.35), m.dir(1.0, 0.0, 0.0), 0.8, cfg.pick(0.22, 0.3)), 0.04));
    }
    o.push(add(dress, 0.15));
    for s in [-1.0, 1.0] {
        o.push(add(t.ell([s * 0.95, -1.35, 8.1], [1.1, 0.95, 1.0]), 0.5));
    }
    o.push(add(Cone(t.p(0.0, 0.2, 10.2), l.p(0.0, 0.3, -1.0), 1.25, 1.2), 0.35));
    o.extend(apron(cfg, sheet, &[(1.9, 2.8), (5.6, 2.55), (6.6, 2.1), (9.3, 1.5)]));
    o.extend(trim);
    let handle = (fist() - bowl()).unit();
    let right = Hold { c: fist(), axis: handle, rh: cfg.r_haft(0.45), out: b.dir(-0.25, 0.35, -1.0), thumb: -1.0 };
    let left = Hold { c: PADDLE.1, axis: PADDLE.1 - PADDLE.0, rh: cfg.r_haft(0.48), out: v(-1.0, 0.4, -0.3), thumb: 1.0 };
    o.extend(arm(cfg, t.p(-2.35, 0.15, 9.3), right, b.dir(-0.7, 0.3, -1.0), 0.8, 0.98).0);
    o.extend(arm(cfg, t.p(2.35, 0.15, 9.3), left, b.dir(0.3, 0.5, -1.0), 0.8, 0.98).0);
    o
}

/// A cone of hops: scales in rows, the tip up.
fn hop(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![add(l.ell([0.0, 0.0, 0.35], [0.52, 0.52, 0.85]), 0.05)];
    if !cfg.fdm {
        for (row, z) in [0.05, 0.45, 0.85].into_iter().enumerate() {
            for a in round(5, 0.6 * row as f64) {
                let r = 0.46 - 0.12 * row as f64;
                o.push(add(l.ell([r * a.cos(), r * a.sin(), z], [0.3, 0.3, 0.36]), 0.03));
            }
        }
    }
    o
}

/// Round cheeks, lips at the ladle, the left eyebrow far up; a scarf knotted over the forehead, curls below it.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mouth = [[-0.38, -2.0, -1.36], [-0.15, -2.1, -1.34], [0.15, -2.1, -1.34], [0.38, -2.0, -1.36]];
    // she looks up to her left, the way one does when tasting
    let mut o = woman(cfg, &l, Eyes::Open(0.13, 0.1), [(0.4, 0.06), (0.78, 0.26)], &mouth);
    if cfg.fdm {
        // brows thick enough to print
        for (s, z) in [(-1.0, 0.55), (1.0, 0.95)] {
            o.push(add(l.tube(&[[s * 0.3, -1.95, z], [s * 0.75, -1.9, z + 0.15], [s * 1.25, -1.5, z]], &[0.42]), 0.08));
        }
    }
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.05, -1.3, -0.95], [0.78, 0.72, 0.72]), 0.25));
        o.push(add(l.ell_r([s * 1.85, 0.05, -0.2], [cfg.pick(0.32, 0.45), 0.46, 0.8], rot(-10.0, s * 12.0, s * 18.0)), 0.1));
    }
    o.push(add(l.ell([0.0, -1.1, -2.05], [1.05, 0.75, 0.5]), 0.25));
    // hair: a roll over the brow, curls behind the ears
    for x in linspace(-1.35, 1.35, cfg.choose(6, 4)) {
        o.push(add(l.sphere([x, -1.72 + 0.28 * x * x, 1.42 - 0.12 * x * x], cfg.pick(0.42, 0.55)), 0.1));
    }
    for s in [-1.0, 1.0] {
        for (x, y, z) in [(1.75, 0.75, -0.65), (1.5, 1.2, -1.35), (0.85, 1.65, -1.6), (1.65, 0.75, -1.95), (0.25, 1.85, -1.95), (1.05, 1.45, -2.4)] {
            o.push(add(l.sphere([s * x, y, z], cfg.pick(0.62, 0.72)), 0.12));
            if !cfg.fdm {
                let n = l.dir(s * x, y, 0.1);
                o.push(sub(hoop(l.p(s * x, y, z) + n * 0.52, n, 0.28, 0.08), 0.05));
            }
        }
    }
    // the scarf and its rolled edge
    o.push(add(l.ell([0.0, 0.3, 0.95], [1.98, 2.05, 1.72]), 0.1));
    o.push(add(l.ell([0.0, 0.85, 0.1], [1.92, 1.75, 1.6]), 0.25));
    let edge = |s: f64| [[0.0, -1.5, 1.95], [s * 1.05, -1.25, 1.75], [s * 1.85, -0.5, 0.95], [s * 1.95, 0.5, -0.05], [s * 1.3, 1.8, -0.8], [0.0, 2.45, -1.0]];
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&edge(s), &[cfg.pick(0.38, 0.48)]), 0.12));
        // knot on top with two ends like ears
        o.push(add(l.tube(&[[s * 0.2, -1.45, 2.35], [s * 0.95, -1.5, 2.95], [s * 1.6, -1.35, 3.1]], &[0.45, 0.6, cfg.pick(0.34, 0.5)]), 0.1));
        o.push(sub(l.tube(&[[s * 0.5, -0.9, 2.45], [s * 0.95, 0.3, 2.4], [s * 0.7, 1.8, 1.3]], &[cfg.pick(0.13, 0.18)]), 0.15));
    }
    o.push(add(l.ell([0.0, -1.5, 2.25], [0.55, 0.5, 0.5]), 0.08));
    o
}

/// The ladle: a round bowl, a flat handle with a hook at the end.
fn ladle(cfg: &Cfg) -> Vec<Op> {
    let (c, f) = (bowl(), fist());
    let d = (f - c).unit();
    let r = cfg.r_haft(0.45);
    let e = f + d * 2.6;
    vec![
        add(Ellipsoid(c, v(1.12, 1.12, 0.95), M3::ID), 0.05),
        sub(Ellipsoid(c + UP * 0.75, v(0.85, 0.85, 0.75), M3::ID), 0.04),
        add(hoop(c + UP * 0.28, UP, 1.05, cfg.pick(0.27, 0.38)), 0.04),
        add(Cone(c + d * 1.0, e, r, r), 0.1),
        add(curve(&[e, e + d * 0.8 - UP * 0.1, e + d * 1.1 - UP * 0.8, e + d * 0.6 - UP * 1.3], &[r, cfg.pick(0.4, 0.5)]), 0.05),
        // a drop on its way back
        add(Cone(c - UP * 0.8, c - UP * 1.25, cfg.pick(0.32, 0.46), cfg.pick(0.38, 0.52)), 0.08),
    ]
}

// ---------------------------------------------------------------- base

/// Copper kettle on four stones over the fire, foam climbing over the rim, a paddle in it.
fn kettle(cfg: &Cfg) -> Vec<Op> {
    let k = |x: f64, y: f64, z: f64| KETTLE + v(x, y, z);
    let dent = cfg.pick(0.07, 0.04);
    let (r1, top) = RIM;
    // outline by height: rounded bottom, belly, neck
    let shape: &'static [(f64, f64)] = &[(1.7, 1.6), (2.1, 2.7), (2.8, 3.45), (3.8, 3.95), (4.8, 4.1), (5.8, 4.0), (6.8, 3.7), (7.6, 3.5), (8.8, 3.55)];
    let pot = move |p: V3| {
        let q = p - KETTLE;
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        // hammered
        let blows = dent * (14.0 * a + PI * (q[2] / 0.8).floor()).cos() * (TAU * q[2] / 1.6).sin().abs();
        smax((r - interp(q[2], shape)) * 0.75 + blows, (q[2] - top).max(1.7 - q[2]), 0.25)
    };
    let e = 4.4;
    let mut o = vec![
        add(Func(pot, k(-e, -e, 1.5), k(e, e, top + 0.2)), 0.03),
        add(hoop(k(0.0, 0.0, top), UP, r1, 0.5), 0.08),
        sub(Disc(k(0.0, 0.0, top - 1.0), k(0.0, 0.0, top + 1.5), r1 - 0.95, 0.2), 0.1),
        add(hoop(k(0.0, 0.0, 6.4), UP, 3.8, cfg.pick(0.32, 0.44)), 0.06),
    ];
    for a in round(cfg.choose(18, 11), 0.1) {
        // rivets on the seam
        o.push(add(Sphere(k(4.05 * a.cos(), 4.05 * a.sin(), 6.4), cfg.pick(0.34, 0.46)), 0.04));
    }
    // foam: a heap, and where it runs over at the front
    for i in 0..cfg.choose(17, 11) {
        let (a, r) = (2.4 * i as f64, 0.62 * (i as f64).sqrt());
        let s = 0.85 - 0.2 * (i % 3) as f64;
        o.push(add(Sphere(k(r * a.cos(), r * a.sin(), top + 0.35 - 0.12 * r), s.max(0.6)), 0.12));
    }
    for (deg, low, w) in [(-118.0f64, 4.4, 0.72), (-92.0, 6.2, 0.6), (-66.0, 3.3, 0.68)] {
        let (s, c) = deg.to_radians().sin_cos();
        let on = |z: f64| { let r = interp(z, shape) + 0.25; k(r * c, r * s, z) };
        let line = [k(3.0 * c, 3.0 * s, top + 0.4), k((r1 + 0.45) * c, (r1 + 0.45) * s, top + 0.35), on(7.4), on(0.5 * (7.4 + low)), on(low)];
        o.push(add(curve(&line, &[w, w, 0.8 * w, 0.75 * w, 0.95 * w]), 0.12));
        for (j, u) in [0.1, -0.35, 0.4].into_iter().enumerate() {
            o.push(add(Sphere(line[1] + v(-s, c, 0.0) * u * 1.6 + UP * (0.2 * j as f64 - 0.1), 0.52), 0.1));
        }
    }
    // paddle standing in the mash
    let (a, d) = (PADDLE.0, (PADDLE.1 - PADDLE.0).unit());
    let r = cfg.r_haft(0.48);
    o.push(add(Cone(a, a + d * 7.6, r, r), 0.08));
    o.push(add(Disc(a + d * 7.3, a + d * 8.3, 0.72, 0.18), 0.06));
    // the stones and the fire between them
    for (i, a) in round(4, 0.75).enumerate() {
        let c = k(2.75 * a.cos(), 2.75 * a.sin(), 0.85);
        o.push(add(boulder(c, v(1.35, 1.15, 1.45), rot(0.0, 0.0, a.to_degrees()), 1714 + i as u64), 0.08));
    }
    for (deg, tall) in [(-88.0f64, 3.3), (-70.0, 2.5), (-106.0, 2.7), (178.0, 2.6), (4.0, 2.8), (88.0, 2.6)] {
        let d = v(deg.to_radians().cos(), deg.to_radians().sin(), 0.0);
        o.push(tongue(cfg, KETTLE + d * 2.75, d * 0.75, tall, cfg.pick(0.66, 0.76)));
    }
    for deg in [-80.0f64, 170.0, 85.0] {
        let d = v(deg.to_radians().cos(), deg.to_radians().sin(), 0.0);
        let end = if deg == -80.0 { 5.0 } else { 4.6 };
        o.push(add(Disc(KETTLE + d * 1.2 + UP * 0.6, KETTLE + d * end + UP * 0.6, 0.62, 0.15), 0.06));
        if !cfg.fdm {
            o.push(sub(hoop(KETTLE + d * end + UP * 0.6, d, 0.32, 0.08), 0.03));
        }
    }
    o
}

/// The small keg on its cradle, x along it; the tap at its right end drips.
fn keg_frame() -> Local {
    Local(at(1.6, -7.6, 2.35), rot(0.0, 0.0, 8.0), 1.0)
}

fn keg(cfg: &Cfg) -> Vec<Op> {
    let l = keg_frame();
    let n = cfg.pick(13.0, 9.0);
    let half = 2.35;
    let body = move |p: V3| {
        let q = l.r.inv(p - l.c);
        let (r, a) = (q[1].hypot(q[2]), q[2].atan2(q[1]));
        let bulge = 1.85 - 0.38 * (q[0] / half).powi(2);
        let seam = 0.1 * ((n * a).cos().abs() * -9.0).exp();
        // the heads lie in, behind the chimes
        let head = (q[0].abs() - half).max(-((q[0].abs() - half + 0.4).min(1.12 - r)));
        ((r - bulge) * 0.9 + seam).max(head)
    };
    let e = l.r.extent(v(half + 0.2, 2.1, 2.1));
    let mut o = vec![add(Func(body, l.c - e, l.c + e), 0.02)];
    for x in [-1.75, -0.8, 0.8, 1.75] {
        let r = 1.85 - 0.38 * (x / half).powi(2);
        o.push(add(hoop(l.p(x, 0.0, 0.0), l.dir(1.0, 0.0, 0.0), r, cfg.pick(0.27, 0.36)), 0.03));
    }
    o.push(add(l.cone([0.0, 0.0, 1.7], [0.0, 0.0, 2.15], 0.52, 0.46), 0.05)); // bung
    // cradle
    for x in [-1.3, 1.3] {
        o.push(add(l.cuboid([x, 0.0, -1.95], [0.42, 1.75, 0.55], 0.12), 0.05));
        for s in [-1.0, 1.0] {
            o.push(add(l.cuboid_r([x, s * 1.5, -1.45], [0.42, 0.5, 0.75], 0.12, rot(-s * 28.0, 0.0, 0.0)), 0.06));
        }
    }
    // tap with its key, and the drops down to the puddle
    let r = cfg.pick(0.4, 0.5);
    let z = -0.75;
    o.push(add(l.cone([-half + 0.5, 0.0, z], [-half - 1.35, 0.0, z], 0.5, r), 0.06));
    o.push(add(l.cone([-half - 0.75, 0.0, z], [-half - 0.75, 0.0, z + 1.0], r, r * 0.9), 0.05));
    o.push(add(l.cone([-half - 0.75, -0.6, z + 1.05], [-half - 0.75, 0.6, z + 1.05], cfg.pick(0.32, 0.46), cfg.pick(0.32, 0.46)), 0.05));
    o.push(add(l.cone([-half - 1.3, 0.0, z], [-half - 1.35, 0.0, -2.2], cfg.pick(0.38, 0.48), cfg.pick(0.31, 0.46)), 0.05));
    let puddle = l.p(-half - 1.5, -0.1, 0.0);
    o.push(add(Ellipsoid(v(puddle[0], puddle[1], H + 0.2), v(1.9, 1.35, 0.4), M3::ID), 0.15));
    // the mouse sits at its edge
    let m = Local(v(puddle[0], puddle[1], H + 0.25) + l.dir(-1.0, -0.1, 0.0) * 1.5, l.r * rot(0.0, 0.0, 62.0), cfg.pick(1.12, 1.35));
    o.extend(mouse(cfg, &m, &[[0.0, 0.7, 0.25], [0.6, 1.2, 0.0], [1.3, 1.1, -0.1], [1.7, 0.4, -0.1]]));
    o
}

/// Sack of malt behind the stool, tied at the neck, an ear of barley on it.
fn sack(cfg: &Cfg) -> Vec<Op> {
    let c = at(-2.6, 7.7, 0.0);
    let mut o = vec![
        add(union![0.8; Ellipsoid(c + UP * 1.6, v(2.5, 2.1, 1.75), M3::ID), Ellipsoid(c + v(0.1, 0.0, 3.2), v(2.05, 1.8, 1.9), M3::ID)], 0.1),
        add(Cone(c + UP * 4.6, c + v(0.15, 0.0, 5.5), 0.95, 0.75), 0.3),
        add(hoop(c + v(0.12, 0.0, 5.4), UP, 0.78, cfg.pick(0.34, 0.45)), 0.05),
        add(Cone(c + v(0.15, 0.0, 5.5), c + v(0.3, 0.0, 6.7), 0.7, 1.15), 0.12),
        sub(Sphere(c + v(0.32, 0.0, 7.75), 0.95), 0.1),
    ];
    for a in round(9, 0.2) {
        let d = v(a.cos(), a.sin(), 0.0);
        o.push(sub(curve(&[c + d * 0.95 + UP * 5.0, c + d * 1.6 + UP * 4.4, c + d * 2.12 + UP * 3.3], &[0.2, 0.16, 0.08]), 0.15));
    }
    // corners tied into ears at the bottom
    for s in [-1.0, 1.0] {
        o.push(add(Cone(c + v(s * 1.9, -0.3, 0.8), c + v(s * 2.65, -0.45, 0.55), 0.75, 0.5), 0.2));
    }
    // spilled malt
    for i in 0..cfg.choose(9, 5) {
        let a = 2.4 * i as f64;
        let r = 0.45 * (i as f64).sqrt();
        let p = c + v(3.6 + r * a.cos(), 0.9 + r * a.sin(), 0.15);
        if p[0].hypot(p[1]) < 10.6 {
            o.push(add(Cuboid(p, v(0.5, 0.34, 0.34), 0.3, rot(0.0, 10.0, 50.0 * i as f64)), 0.06));
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let relief = heightfield(Style::Cobblestone, 1714);
    let mut ops = vec![ground(base_dims(DIAM).2, 1.2, move |x, y| relief(x, y))];
    ops.extend(stool(cfg));
    ops.extend(sack(cfg));
    ops.extend(kettle(cfg));
    ops.extend(keg(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(ladle(cfg));
    let crown = head_frame().p(0.0, 0.3, 2.67)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}

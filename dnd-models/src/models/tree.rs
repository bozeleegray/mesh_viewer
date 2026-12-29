//! `tree` (1x1): a knight has climbed up for a cat and is stuck. The ladder has fallen, a hound has torn the end off the
//! cloak, and the knight clings to the trunk with arms and legs. The cat came down long ago: it sits on the knight's helmet
//! and washes a paw. An owl on a dead branch has been woken by the noise.
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::folk;
use crate::kits::forest_folk::owl;
use crate::kits::place::{Local, frame};
use crate::kits::village::{bx, relief_slab, solid, union};
use crate::kits::village_base::{PH, S, plate};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Op, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::sync::Arc;

const UP: V3 = v(0.0, 0.0, 1.0);
/// The trunk: foot, top, and the radius at both.
const FOOT: V3 = v(0.0, 0.0, PH - 0.3);
const TOP: V3 = v(0.6, 0.4, PH + 24.0);
const TRUNK: [f64; 2] = [2.4, 1.2];
/// How far the crown reaches from the middle of the plate, without its leaves.
const CROWN: f64 = 10.4;
/// Direction from which the knight and the hound face the trunk (degrees about the vertical).
const TURN: f64 = 110.0;
/// Where the helmet lies, and its height.
const HELMET: V3 = v(-1.8, -7.6, PH);
const HELMET_H: f64 = 3.3;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut parts = vec![plate(S, S), ground()];
    let e = S / 2.0;
    let mut place = |ops: Vec<Op>, h: f64| {
        parts.push(&solid(Field::from_ops(&ops, cfg.vox(h), 0.6)) ^ &bx(-e, e, -e, e, PH - 0.4, 80.0));
    };
    place(tree(cfg), 0.15);
    for ops in [ladder(cfg), knight(cfg), hound(cfg), helmet(cfg), cat(cfg), perched_owl(cfg)] {
        place(ops, 0.1);
    }
    Ok(Built { pieces: vec![("prop", union(&parts))], info: Vec::new() })
}

// ---------------------------------------------------------------- tree

/// Trodden earth on the plate.
fn ground() -> Manifold {
    let n = Noise2::new(2.4, 6);
    let xs: Vec<f64> = linspace(-11.1, 11.1, 60).collect();
    relief_slab(&xs, &xs, PH - 0.5, |x, y| PH + 0.1 + (0.2 * n.at(x, y)).clamp(-0.2, 0.2))
}

/// Axis and radius of the trunk at a height.
fn trunk_at(z: f64) -> (V3, f64) {
    let t = (z - FOOT[2]) / (TOP[2] - FOOT[2]);
    (FOOT.lerp(TOP, t), TRUNK[0] + (TRUNK[1] - TRUNK[0]) * t)
}

/// Point near the surface of the trunk at an angle (degrees) and height, `out` mm above it.
fn on_trunk(deg: f64, z: f64, out: f64) -> V3 {
    let (c, r) = trunk_at(z);
    let (s, k) = deg.to_radians().sin_cos();
    c + v(k, s, 0.0) * (r + out)
}

fn tree(cfg: &Cfg) -> Vec<Op> {
    let mut rng = Rng::new(6);
    // furrows that wander as they run up the trunk
    let n = Noise3::new(2.6, 6);
    let (waves, deep) = cfg.choose((6.0, 0.3), (4.0, 0.35));
    let furrows = move |p: V3| {
        let q = p - trunk_at(p[2]).0;
        let ridge = (waves * q[1].atan2(q[0]) + 1.8 * n.at(p)).sin().abs();
        deep * (1.0 - ridge).powi(2)
    };
    let mut o = vec![add(Displace(Cone(FOOT, TOP, TRUNK[0], TRUNK[1]), furrows, 0.1), 0.0)];

    // roots: (angle, length, bend to the side)
    let n = Arc::new(Noise3::new(0.9, 16));
    for (a, len, bend) in
        [(20.0_f64, 5.6, 0.5), (80.0, 7.5, -0.9), (125.0, 8.0, 0.8), (165.0, 7.5, 0.9), (238.0, 5.0, -0.4), (292.0, 7.0, 0.8)]
    {
        let (s, c) = a.to_radians().sin_cos();
        let k = Local::new(v(0.0, 0.0, PH), M3([v(c, s, 0.0), v(-s, c, 0.0), UP]), 1.0);
        let line = [[1.1, 0.0, 3.4], [2.6, 0.0, 1.3], [0.68 * len, bend, 0.45], [len, 0.3 * bend, -0.15]];
        let n = n.clone();
        let root = k.vine(&line, &[1.2, 1.05, 0.75, 0.5]);
        o.push(add(Displace(root, move |p: V3| 0.15 * n.at(p), 0.2), 0.7));
    }

    // boughs and the clumps of leaves on them
    let mut clumps = vec![(v(0.5, 0.3, PH + 33.0), 7.0)];
    for [a, zr, ln] in [[40.0_f64, 15.0, 8.0], [160.0, 18.0, 7.5], [260.0, 20.0, 7.0], [330.0, 18.0, 6.5]] {
        let (s, c) = a.to_radians().sin_cos();
        let p0 = v(0.3, 0.2, PH + zr);
        let p1 = p0 + v(c * 0.8, s * 0.8, 0.7) * ln;
        o.push(add(Cone(p0, p1, 0.95, cfg.r_haft(0.5)), 0.6));
        clumps.push((p1 + UP * 2.0, rng.uniform(4.6, 5.6)));
    }
    for _ in 0..5 {
        let (x, y) = (rng.uniform(-5.0, 5.0), rng.uniform(-5.0, 5.0));
        clumps.push((v(x, y, PH + rng.uniform(28.0, 38.0)), rng.uniform(4.0, 5.0)));
    }
    for (c, r) in &mut clumps {
        let far = c[0].hypot(c[1]);
        if far + *r > CROWN {
            let k = (CROWN - *r) / far;
            *c = v(c[0] * k, c[1] * k, c[2]);
        }
    }
    let n = Arc::new(Noise3::new(1.6, 7));
    for &(c, r) in &clumps {
        let n = n.clone();
        o.push(add(Displace(Sphere(c, r), move |p: V3| 0.4 * n.at(p), 0.5), 1.2));
    }
    o.extend(leaves(cfg, &clumps, |p| 0.4 * n.at(p), &mut rng));

    // the dead branch, broken off, with a stub of a twig
    let (root, end) = BRANCH;
    o.push(add(Cone(root, end, 0.85, 0.55), 0.4));
    let fork = root.lerp(end, 0.45);
    o.push(add(Cone(fork, fork + v(0.5, -1.5, -0.5), 0.5, cfg.r_haft(0.45)), 0.15));

    // bracket fungi
    for (a, z, r) in [(-62.0, 4.9, 1.15), (-38.0, 6.3, 0.95), (-58.0, 7.6, 0.75)] {
        o.push(add(Ellipsoid(on_trunk(a, z, 0.15), v(r, r, cfg.pick(0.38, 0.5)), rot(0.0, 0.0, a)), 0.08));
    }
    // the cat's way down
    if !cfg.fdm {
        for (i, a) in [-104.0, -92.0, -80.0].into_iter().enumerate() {
            let z = 5.8 + 0.5 * i as f64;
            o.push(sub(Cone(on_trunk(a, z + 2.6, 0.0), on_trunk(a + 4.0, z, 0.0), 0.12, 0.2), 0.03));
        }
    }
    // leaves that came down with the ladder
    for (x, y, turn) in [(3.8, -9.0, 20.0), (5.0, -6.2, 110.0), (-7.6, -8.6, 65.0), (-9.4, 3.8, 160.0), (1.6, 9.6, 40.0), (-6.0, 8.8, 95.0)] {
        o.push(add(Ellipsoid(v(x, y, PH + 0.25), v(1.05, 0.6, 0.35), rot(8.0, 0.0, turn)), 0.0));
    }
    o
}

/// Leaves that overlap downward on the clumps; those inside another clump are left out.
fn leaves(cfg: &Cfg, clumps: &[(V3, f64)], relief: impl Fn(V3) -> f64, rng: &mut Rng) -> Vec<Op> {
    let (step, size) = cfg.choose((1.35, v(0.58, 1.0, 0.33)), (2.0, v(0.85, 1.4, 0.5)));
    let golden = std::f64::consts::PI * (3.0 - 5.0_f64.sqrt());
    let mut o = Vec::new();
    for (i, &(c, r)) in clumps.iter().enumerate() {
        let n = (4.0 * std::f64::consts::PI * r * r / (step * step)).round();
        for j in 0..n as usize {
            let (spin, tilt) = (rng.uniform(-35.0, 35.0), rng.uniform(12.0, 28.0));
            let z = 1.0 - 2.0 * (j as f64 + 0.5) / n;
            let (s, k) = (golden * j as f64).sin_cos();
            let out = v(k, s, 0.0) * (1.0 - z * z).sqrt() + UP * z;
            let p = c + out * (r - relief(c + out * r));
            let hidden = clumps.iter().enumerate().any(|(m, &(q, rq))| m != i && (p - q).len() < rq - 0.4);
            if !hidden {
                // the lower end stands off the clump
                o.push(add(Ellipsoid(p, size, frame(out, UP) * rot(-tilt, 0.0, spin)), 0.05));
            }
        }
    }
    o
}

/// The ladder on the ground, one rung broken.
fn ladder(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(8.6, 0.2, PH + 0.5), rot(0.0, 0.0, -4.0), 1.0);
    let half = 9.4;
    let mut o: Vec<Op> = [-1.55, 1.55].map(|x| add(k.cuboid([x, 0.0, 0.0], [0.45, half, 0.6], 0.12), 0.0)).into();
    let r = cfg.r_haft(0.45);
    for i in 0..7 {
        let y = 2.7 * (f64::from(i) - 3.0);
        if i == 4 {
            // the rung that broke under the knight
            let thin = cfg.r_feature(0.3);
            o.push(add(k.cone([-1.5, y, 0.1], [-0.6, y - 0.35, -0.1], r, thin), 0.05));
            o.push(add(k.cone([1.5, y, 0.1], [0.75, y - 0.55, -0.1], r, thin), 0.05));
        } else {
            o.push(add(k.cone([-1.5, y, 0.1], [1.5, y, 0.1], r, r), 0.05));
        }
    }
    o
}

// ---------------------------------------------------------------- knight

/// The knight, chest against the trunk (which stands at x = y = 0 of this frame), the face turned to the viewer.
fn knight(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(0.3, 0.2, 1.2), rot(0.0, 0.0, TURN), 1.0);
    let edge = cfg.pick(0.3, 0.5);
    let mut o = vec![
        add(k.ell([0.0, 3.35, 14.0], [1.75, 1.35, 1.95]), 0.0),
        add(k.cone([0.0, 3.4, 12.6], [0.0, 3.35, 10.5], 1.2, 1.35), 0.3),
        add(Ring(k.p(0.0, 3.4, 11.7), k.dir(0.0, 0.0, 1.0), 1.15, edge), 0.05), // belt
        add(k.cone([0.0, 3.3, 15.4], [0.0, 3.1, 17.0], 0.8, 0.7), 0.15),
    ];

    // legs: knees at the sides of the trunk, feet crossed behind it
    for (s, z) in [(-1.0, 8.4), (1.0, 9.5)] {
        let (hip, knee, ankle) = ([0.75 * s, 3.3, 10.2], [2.5 * s, 1.1, 11.4], [1.25 * s, -2.15, z]);
        o.push(add(k.cone(hip, knee, 1.05, 0.8), 0.2));
        o.push(add(k.cone(knee, ankle, 0.8, 0.6), 0.05));
        o.push(add(k.sphere(knee, 0.98), 0.03));
        // sabaton, its lames as rings
        let toe = [-0.9 * s, -2.75, z - 0.35];
        o.push(add(k.cone(ankle, toe, 0.68, cfg.r_feature(0.36)), 0.05));
        if !cfg.fdm {
            for t in [0.2, 0.45, 0.7] {
                let (a, b) = (k.at(V3(ankle)), k.at(V3(toe)));
                o.push(add(Ring(a.lerp(b, t), (b - a).unit(), 0.56 - 0.2 * t, 0.14), 0.03));
            }
        }
    }

    // arms round the trunk
    for (s, z) in [(-1.0, 15.0), (1.0, 13.9)] {
        let (shoulder, elbow, hand) = ([1.75 * s, 3.2, 14.9], [2.35 * s, 0.9, 14.6], [0.95 * s, -1.95, z]);
        o.push(add(k.cone(shoulder, elbow, 0.75, 0.65), 0.1));
        o.push(add(k.cone(elbow, hand, 0.65, 0.55), 0.03));
        o.push(add(k.sphere(elbow, 0.82), 0.03));
        o.push(add(k.ell([1.85 * s, 3.2, 15.0], [1.0, 1.15, 0.95]), 0.03)); // pauldron
        o.push(add(Ring(k.p(1.98 * s, 2.95, 14.75), k.dir(0.35 * s, -0.8, -0.5), 0.86, edge), 0.04));
        // cuff of the gauntlet, and fingers dug into the bark
        let (e, h) = (k.at(V3(elbow)), k.at(V3(hand)));
        o.push(add(Ring(e.lerp(h, 0.68), (h - e).unit(), 0.6, edge), 0.05));
        o.push(add(k.sphere(hand, 0.68), 0.08));
        let (n, r, gap) = cfg.choose((3, 0.3, 0.48), (2, 0.5, 0.8));
        for i in 0..n {
            let q = z + gap * (f64::from(i) - 0.5 * f64::from(n - 1));
            o.push(add(k.cone([0.7 * s, -2.15, q], [-0.35 * s, -2.05, q], r, r), 0.03));
        }
    }

    // the cloak in five folds; where the hound had hold of it a piece is missing
    let fold = cfg.pick(0.55, 0.65);
    for (x, z) in [(-1.7, 9.0), (-0.85, 9.9), (0.0, 11.5), (0.85, 10.6), (1.7, 8.7)] {
        let line = [[0.55 * x, 4.05, 15.7], [0.95 * x, 4.75, 13.8], [1.1 * x, 5.0, 11.9], [1.2 * x, 5.05, z]];
        o.push(add(k.vine(&line, &[fold, 1.1 * fold, fold, cfg.r_feature(0.32)]), 0.3));
    }
    o.push(add(Ring(k.p(0.0, 3.4, 16.05), k.dir(0.0, 0.25, 1.0), 0.95, 0.42), 0.12));

    o.extend(knight_head(cfg, &Local::new(k.p(0.0, 3.05, 18.0), rot(20.0, 6.0, 20.0), 1.0)));
    o
}

/// The knight's head, one cheek against the bark: wide eyes, raised brows, a moustache and a mouth that calls for help.
fn knight_head(cfg: &Cfg, h: &Local) -> Vec<Op> {
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [1.25, 1.3, 1.5]), 0.1),
        add(h.ell([0.0, 0.35, 0.5], [1.48, 1.35, 1.3]), 0.05), // hair
        add(h.ell([0.0, 0.75, -0.35], [1.35, 0.9, 1.0]), 0.2),
        add(h.ell([0.0, -1.0, -1.05], [0.62, 0.5, 0.5]), 0.15), // chin
        sub(h.ell([0.0, -1.5, -0.88], [0.4, 0.6, 0.36]), 0.03),
        add(h.ell([0.0, -1.4, -0.12], [0.32, 0.42, 0.4]), 0.08),
    ];
    let thin = cfg.r_feature(0.3);
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.5 * s, -1.08, 0.28], cfg.pick(0.34, 0.4)), 0.02));
        if !cfg.fdm {
            o.push(sub(h.sphere([0.48 * s, -1.44, 0.2], 0.14), 0.02));
        }
        o.push(add(h.cone([0.25 * s, -1.18, 0.88], [0.85 * s, -0.98, 0.72], thin, thin), 0.04));
        // the moustache stands on end
        o.push(add(h.vine(&[[0.1 * s, -1.42, -0.45], [0.7 * s, -1.35, -0.5], [1.25 * s, -1.2, 0.0]], &[thin, 0.34, thin]), 0.05));
    }
    o
}

/// The knight's helmet, set down before the climb, with its plume.
fn helmet(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(HELMET, rot(0.0, 0.0, -8.0), 1.0);
    let mut o = vec![
        add(k.disc([0.0, 0.0, -0.3], [0.0, 0.0, 2.5], 2.0, 1.9, 0.1), 0.0),
        add(k.ell([0.0, 0.0, 2.35], [1.9, 1.9, HELMET_H - 2.35]), 0.1),
        add(Ring(k.p(0.0, 0.0, 0.3), UP, 1.95, cfg.pick(0.3, 0.45)), 0.04),
        // sights, and the bar between them
        sub(k.cuboid([0.0, -2.0, 1.95], [1.35, 0.5, cfg.pick(0.17, 0.28)], 0.05), 0.02),
        add(k.cuboid([0.0, -1.85, 1.45], [0.32, 0.35, 1.2], 0.1), 0.04),
    ];
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            for (x, z) in [(0.65, 1.3), (1.1, 1.3), (0.65, 0.85), (1.1, 0.85)] {
                let y = -f64::sqrt(1.98 * 1.98 - x * x);
                o.push(sub(k.sphere([x * s, y, z], 0.16), 0.02));
            }
        }
    }
    let plume = [[0.6, 1.4, 2.6], [1.5, 2.2, 3.3], [2.6, 2.1, 2.5], [3.2, 1.6, 1.1], [3.5, 1.1, 0.35]];
    o.push(add(k.vine(&plume, &[0.45, 0.75, 0.85, 0.7, cfg.pick(0.35, 0.5)]), 0.08));
    o
}

// ---------------------------------------------------------------- animals

/// The hound, forepaws on the trunk, with the end of the cloak in its teeth.
fn hound(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(0.15, 0.1, PH), rot(0.0, 0.0, TURN), 1.0);
    let leg = cfg.r_haft(0.46);
    let mut o = vec![
        add(k.vine(&[[0.0, 5.7, 2.0], [0.0, 5.1, 3.3], [0.0, 4.3, 4.6], [0.0, 4.4, 5.4]], &[1.05, 0.95, 1.2, 0.75]), 0.0),
        add(k.vine(&[[0.0, 6.2, 1.9], [0.0, 7.3, 2.5], [0.0, 7.8, 3.7], [0.0, 7.4, 4.8]], &[0.5, leg, leg, cfg.r_feature(0.35)]), 0.12),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([0.78 * s, 5.65, 2.0], [0.62, 0.95, 1.2]), 0.15));
        o.push(add(k.cone([0.85 * s, 5.9, 1.3], [0.9 * s, 6.6, 0.85], 0.6, leg), 0.1));
        o.push(add(k.cone([0.9 * s, 6.6, 0.85], [0.9 * s, 6.2, 0.35], leg, leg), 0.05));
        o.push(add(k.ell([0.9 * s, 5.8, 0.3], [0.5, 0.85, 0.42]), 0.08));
        o.push(add(k.cone([0.75 * s, 3.9, 4.8], [0.75 * s, 2.15, 5.5 + 0.3 * s], 0.62, leg), 0.12));
        o.push(add(k.ell([0.72 * s, 2.0, 5.7 + 0.3 * s], [0.5, 0.55, 0.6]), 0.06));
    }
    o.push(add(Ring(k.p(0.0, 4.38, 5.3), k.dir(0.0, -0.1, 1.0), 0.75, cfg.pick(0.32, 0.5)), 0.04)); // collar

    // head, the nose toward the seat of the knight
    let h = Local::new(k.p(0.0, 4.6, 6.2), rot(-40.0, 0.0, TURN), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.0], [0.98, 1.05, 0.88]), 0.15));
    o.push(add(h.cone([0.0, -0.6, -0.05], [0.0, -1.75, -0.12], 0.62, 0.5), 0.12));
    o.push(add(h.cone([0.0, -0.5, -0.5], [0.0, -1.5, -0.72], 0.45, cfg.r_feature(0.35)), 0.05));
    o.push(add(h.sphere([0.0, -2.15, 0.15], cfg.pick(0.32, 0.5)), 0.04));
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.45 * s, -0.78, 0.48], cfg.pick(0.24, 0.32)), 0.02));
        // the ears hang down whatever the head does
        let root = h.p(0.8 * s, 0.2, 0.35);
        let side = k.dir(s, 0.0, 0.0);
        let back = k.dir(0.0, 1.0, 0.0);
        let ear = frame(side, back);
        o.push(add(Ellipsoid(root + side * 0.2 + back * 0.35 - UP * 0.75, v(1.0, 0.65, cfg.pick(0.34, 0.5)), ear), 0.08));
    }
    // the torn cloth, out of both corners of the mouth
    let cloth = cfg.pick(0.42, 0.52);
    for (s, z) in [(-1.0, 4.0), (1.0, 5.0)] {
        let line = [[0.0, 3.25, 6.8], [0.75 * s, 3.25, 6.65], [1.25 * s, 3.3, 5.7], [1.35 * s, 3.4, z]];
        o.push(add(k.vine(&line, &[cloth, cloth, 1.25 * cloth, cfg.r_feature(0.32)]), 0.05));
        o.push(add(k.vine(&[[0.75 * s, 3.3, 6.6], [1.4 * s, 3.75, 5.8], [1.55 * s, 4.0, z + 0.9]], &[cloth, 1.15 * cloth, cfg.r_feature(0.32)]), 0.15));
    }
    o
}

/// The cat on the helmet, eyes shut, a paw at its tongue.
fn cat(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(HELMET + UP * (HELMET_H - 0.25), rot(0.0, 0.0, 12.0), 0.88);
    let mm = |r: f64| r / k.s; // a length that does not shrink with the cat
    let leg = cfg.r_haft(0.4) / k.s;
    let mut o = vec![
        add(k.vine(&[[0.0, 0.75, 0.9], [0.0, 0.6, 2.0], [0.0, 0.1, 3.0], [0.0, -0.1, 3.8]], &[1.25, 1.1, 0.85, 0.65]), 0.0),
        // the tail hangs down the side of the helmet
        add(
            k.vine(
                &[[0.4, 1.5, 0.6], [1.5, 1.2, 0.45], [2.1, 0.2, 0.0], [2.35, -0.6, -0.9], [2.45, -0.9, -2.0], [2.9, -1.2, -2.4]],
                &[0.45, 0.48, 0.48, 0.46, 0.44, mm(cfg.pick(0.33, 0.5))],
            ),
            0.1,
        ),
        // forelegs: one stands, one is being washed
        add(k.cone([0.5, -0.25, 2.7], [0.5, -0.7, 1.3], 0.5, leg), 0.12),
        add(k.cone([0.5, -0.7, 1.3], [0.48, -0.8, 0.4], leg, leg), 0.05),
        add(k.ell([0.48, -0.95, 0.3], [0.45, 0.55, 0.36]), 0.05),
        add(k.cone([-0.55, -0.25, 2.8], [-1.2, -0.95, 2.65], 0.5, leg), 0.12),
        add(k.cone([-1.2, -0.95, 2.65], [-0.5, -1.45, 3.7], leg, leg), 0.05),
        add(k.sphere([-0.42, -1.45, 3.9], 0.5), 0.05),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([0.9 * s, 0.35, 0.8], [0.58, 1.0, 0.9]), 0.12));
        o.push(add(k.ell([0.98 * s, -0.6, 0.28], [0.44, 0.62, 0.38]), 0.06));
    }

    // head bent to the paw
    let h = Local::new(k.p(0.0, -0.35, 4.75), k.r * rot(12.0, -12.0, -10.0), k.s);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.12, 0.95, 0.92]), 0.1));
    o.push(add(h.sphere([0.0, -0.98, -0.12], mm(cfg.pick(0.2, 0.3))), 0.04));
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.26 * s, -0.8, -0.34], 0.38), 0.05));
        o.push(add(h.cone([0.62 * s, 0.05, 0.5], [0.85 * s, 0.1, 1.35], 0.46, mm(cfg.pick(0.3, 0.5))), 0.08));
        if !cfg.fdm {
            // shut eyes
            o.push(sub(h.vine(&[[0.24 * s, -0.94, 0.16], [0.46 * s, -0.88, 0.05], [0.7 * s, -0.75, 0.2]], &[mm(0.1); 3]), 0.02));
        }
    }
    o
}

/// The dead branch on which the owl sits.
const BRANCH: (V3, V3) = (v(0.3, 0.2, 12.8), v(5.4, -3.4, 14.0));

/// The owl, its head tilted toward the knight.
fn perched_owl(cfg: &Cfg) -> Vec<Op> {
    let (root, end) = BRANCH;
    owl(cfg, &folk::Local(root.lerp(end, 0.7) + UP * 0.45, rot(0.0, 0.0, -28.0), 0.85), -14.0)
}

//! Sun King (#1822), human, Medium NPC, 25 mm base: he raises the scepter to begin the feast, and has begun: one cheek is
//! full and the fruit in his other hand is bitten. The macaw on the bench has seen it.
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::city::brows;
use crate::kits::folk::*;
use crate::kits::temple_folk::*;
use crate::sdf::{add, rod, sub, Cone, Cuboid, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
/// Top of the hide on the bench.
const SEAT: f64 = 5.4;
/// Middle of the bench along y.
const BENCH_Y: f64 = 1.2;

// ---------------------------------------------------------------- frames

/// As he sits: the origin on the hide, -Y ahead of him, x > 0 his left.
fn seat() -> Local {
    Local(at(0.0, 2.6, SEAT), rot(0.0, 0.0, -8.0), 1.0)
}
/// Trunk: the origin in the hips.
fn trunk() -> Local {
    let b = seat();
    Local(b.p(0.0, 0.0, 1.3), b.r * rot(-2.0, 0.0, 0.0), 1.0)
}
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.4, 10.6), seat().r * rot(-4.0, -3.0, 6.0), 0.95)
}
fn shoulder(s: f64) -> V3 {
    trunk().p(2.5 * s, 0.0, 6.5)
}
/// The hand on the scepter and the way this points.
fn scepter_at() -> (V3, V3) {
    let t = trunk();
    (t.p(-5.4, -4.4, 10.4), t.dir(-0.15, -0.1, 1.0))
}
/// The bitten fruit.
fn fruit_at() -> V3 {
    trunk().p(2.5, -4.3, 6.3)
}

// ---------------------------------------------------------------- bench

/// Head of a snarling jaguar, facing -y of l, about 3.2 units wide.
fn jaguar_head(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let min = |r: f64, fdm: f64| cfg.fdm_min(r, fdm / l.s);
    let mut o = vec![
        add(l.ell([0.0, 0.0, 0.0], [1.55, 1.6, 1.45]), 0.15),
        add(l.ell([0.0, -1.25, -1.1], [0.72, 0.8, 0.42]), 0.12),
        add(l.ell([0.0, -1.4, -0.35], [0.85, 0.85, 0.6]), 0.2),
        sub(l.ell([0.0, -2.05, -0.86], [0.62, 0.75, 0.24]), 0.05),
        add(l.ell([0.0, -2.12, -0.02], [0.38, 0.28, 0.25]), 0.06),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 0.95, -0.7, -0.4], [0.7, 0.7, 0.65]), 0.2));
        o.push(add(l.cone([s * 0.45, -1.92, -0.55], [s * 0.45, -1.88, -1.1], min(0.2, 0.42), min(0.13, 0.36)), 0.03));
        o.push(sub(l.ell([s * 0.68, -1.5, 0.35], [0.42, 0.35, 0.3]), 0.08));
        o.push(add(l.sphere([s * 0.66, -1.2, 0.33], 0.3), 0.03));
        o.push(add(l.cone([s * 0.25, -1.55, 0.5], [s * 1.15, -1.0, 0.95], min(0.22, 0.4), min(0.2, 0.4)), 0.08));
        o.push(add(l.ell_r([s * 1.05, 0.25, 1.25], [0.58, min(0.34, 0.45), 0.58], rot(0.0, s * 25.0, 0.0)), 0.1));
        if !cfg.fdm {
            o.push(sub(l.ell([s * 1.1, -0.1, 1.3], [0.3, 0.2, 0.3]), 0.05));
            for (y, z) in [(-0.55, 1.35), (0.1, 1.45)] {
                o.push(sub(l.sphere([s * 0.33, y, z], 0.17), 0.04));
            }
            for (y, z) in [(-1.75, -0.2), (-1.55, -0.45)] {
                o.push(sub(l.sphere([s * 0.72, y, z], 0.1), 0.03));
            }
        }
    }
    o
}

/// Rosette of the coat on a surface with the normal n.
fn rosette(cfg: &Cfg, c: V3, n: V3, r: f64) -> Op {
    sub(hoop(c, n, r, cfg.pick(0.15, 0.25)), 0.04)
}

fn bench(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![add(Cuboid(at(0.0, BENCH_Y, 3.85), v(5.7, 3.5, 1.25), 1.1, M3::ID), 0.1)];
    for x in [-4.3, 4.3] {
        for y in [-1.1, 3.5] {
            o.push(add(Cone(at(x, y, 0.6), at(x, y, 3.6), 1.1, 1.35), 0.35));
            o.push(add(Ellipsoid(at(x, y - 0.35, PAVE + 0.45), v(1.3, 1.45, 0.75), M3::ID), 0.15));
            for i in cfg.choose(vec![-0.75, 0.0, 0.75], vec![-0.6, 0.6]) {
                o.push(add(Sphere(at(x + i, y - 1.45 + 0.2 * f64::abs(i), PAVE + 0.35), cfg.pick(0.42, 0.55)), 0.08));
            }
        }
    }
    for s in [-1.0, 1.0] {
        let l = Local(at(6.9 * s, 0.9, 4.9), rot(0.0, 0.0, 58.0 * s), 1.15);
        o.push(add(Cone(at(4.6 * s, BENCH_Y, 3.9), l.p(0.0, 0.4, -0.1), 1.5, 1.45), 0.4));
        o.extend(jaguar_head(cfg, &l));
        // collar
        o.push(add(hoop(at(6.0 * s, 1.0, 4.5), v(s, -0.15, 0.42), 1.48, cfg.pick(0.32, 0.44)), 0.08));
        // the coat: front, back
        for (x, z) in [(4.55, 4.3), (3.4, 3.4), (4.6, 3.05)] {
            o.push(rosette(cfg, at(x * s, BENCH_Y - 3.5, z), v(0.0, 1.0, 0.0), 0.5));
        }
        for (x, z) in [(1.0, 4.2), (2.5, 3.4), (4.0, 4.2)] {
            o.push(rosette(cfg, at(x * s, BENCH_Y + 3.5, z), v(0.0, 1.0, 0.0), 0.52));
        }
    }
    o
}

/// The hide over the seat: it hangs down in front, a paw at each corner.
fn hide(cfg: &Cfg) -> Vec<Op> {
    let y = BENCH_Y - 3.62;
    let t = cfg.pick(0.36, 0.48);
    let mut o = vec![
        add(Cuboid(at(-0.4, BENCH_Y + 0.05, SEAT - 0.3), v(4.3, 3.7, 0.36), 0.3, M3::ID), 0.12),
        add(Cuboid(at(-1.0, y, 3.6), v(2.7, t, 1.75), 0.3, M3::ID), 0.12),
    ];
    for (x, dx) in [(-3.3, -0.35), (1.3, 0.35)] {
        let p = [at(x, y, 3.4), at(x + dx, y - 0.12, 2.2), at(x + 0.6 * dx, y - 0.2, 1.1)];
        o.push(add(curve(&p, &[0.7, 0.55, 0.62]), 0.12));
        for i in cfg.choose(vec![-0.38, 0.0, 0.38], vec![-0.3, 0.3]) {
            o.push(add(Sphere(p[2] + v(i, -0.12, -0.42), cfg.pick(0.29, 0.42)), 0.05));
        }
    }
    for (x, z) in [(-2.9, 4.5), (-2.2, 3.1), (-0.5, 2.6), (0.85, 3.4), (1.0, 4.6)] {
        o.push(rosette(cfg, at(x, y - t, z), v(0.0, 1.0, 0.0), 0.46));
    }
    // over the back edge
    o.push(add(Cuboid(at(0.3, BENCH_Y + 3.6, 4.3), v(2.4, t, 1.2), 0.3, M3::ID), 0.12));
    for x in [-1.3, 0.3, 1.9] {
        o.push(rosette(cfg, at(x, BENCH_Y + 3.6 + t, 4.1), v(0.0, 1.0, 0.0), 0.46));
    }
    o
}

/// The macaw: it sits on the origin of l, faces -y and screams.
fn macaw(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(7.1, 1.05, 6.35), rot(0.0, 0.0, -56.0), 1.0);
    let mut o = vec![
        add(union![0.5; l.ell_r([0.0, 0.1, 1.6], [0.9, 0.95, 1.55], rot(-14.0, 0.0, 0.0)), l.sphere([0.0, -0.4, 3.45], 0.9)], 0.1),
        // hooked upper beak, the lower one dropped
        add(l.tube(&[[0.0, -1.0, 3.75], [0.0, -1.65, 3.65], [0.0, -1.95, 3.0]], &[0.46, 0.4, cfg.pick(0.2, 0.42)]), 0.06),
        add(l.cone([0.0, -0.95, 3.1], [0.0, -1.25, 2.55], 0.34, cfg.pick(0.26, 0.42)), 0.06),
        // long tail, along the back of the bench's head
        add(l.tube(&[[0.0, 0.7, 0.7], [0.0, 1.5, -0.5], [0.0, 1.85, -2.2], [0.0, 1.95, -3.6]], &[0.6, 0.55, 0.5, cfg.pick(0.36, 0.5)]), 0.12),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([s * 0.82, 0.3, 1.55], [0.4, 0.85, 1.55], rot(-16.0, s * -4.0, 0.0)), 0.06));
        o.push(add(l.ell([s * 0.42, -0.4, 0.1], [0.36, 0.6, 0.34]), 0.08));
        if !cfg.fdm {
            for z in [0.9, 1.6, 2.2] {
                o.push(sub(l.tube(&[[s * 1.2, -0.35, z], [s * 1.26, 0.35, z - 0.3], [s * 1.1, 1.0, z - 0.75]], &[0.1]), 0.04));
            }
            o.push(sub(hoop(l.p(s * 0.8, -0.65, 3.6), l.dir(s, -0.35, 0.1), 0.3, 0.08), 0.03));
        }
        o.push(add(l.sphere([s * 0.72, -0.7, 3.6], cfg.pick(0.2, 0.28)), 0.02));
    }
    if !cfg.fdm {
        o.push(sub(l.tube(&[[0.0, 2.1, -0.6], [0.0, 2.38, -2.2], [0.0, 2.42, -3.7]], &[0.11]), 0.04));
    }
    o
}

// ---------------------------------------------------------------- the feast

/// Round shield, propped against the bench: the face of the sun.
fn shield(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(5.4, -3.45, 3.1), rot(-22.0, 0.0, 6.0), 1.0);
    let r = 2.7;
    let mut o = vec![add(l.disc([0.0, 0.42, 0.0], [0.0, -0.3, 0.0], r, r, 0.12), 0.05)];
    o.push(add(hoop(l.p(0.0, -0.25, 0.0), l.r.0[1], r - 0.25, cfg.pick(0.34, 0.44)), 0.05));
    o.push(add(l.ell([0.0, -0.3, 0.0], [1.2, 0.5, 1.2]), 0.06));
    for s in [-1.0, 1.0] {
        o.push(sub(l.sphere([s * 0.45, -0.85, 0.28], cfg.pick(0.24, 0.3)), 0.04));
    }
    o.push(add(l.cone([0.0, -0.72, 0.3], [0.0, -0.85, -0.15], cfg.pick(0.17, 0.26), cfg.pick(0.22, 0.3)), 0.05));
    o.push(sub(l.tube(&[[-0.5, -0.7, -0.42], [0.0, -0.72, -0.66], [0.5, -0.7, -0.42]], &[cfg.pick(0.14, 0.22)]), 0.03));
    let n = cfg.choose(12, 8);
    for i in 0..n {
        let (s, c) = (TAU * i as f64 / n as f64).sin_cos();
        o.push(add(l.cone([1.3 * s, -0.3, 1.3 * c], [2.0 * s, -0.3, 2.0 * c], cfg.pick(0.32, 0.42), cfg.pick(0.2, 0.36)), 0.05));
    }
    o
}

/// Bowl of fruit: a pineapple, a bunch of bananas and round fruit.
fn fruit_bowl(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-4.9, -6.0, PAVE - 0.1), rot(0.0, 0.0, -30.0), 1.35);
    let mut o = tripod_bowl(cfg, &l);
    for (x, y, z, r) in [(0.75, -0.65, 2.25, 0.72), (-0.35, -0.95, 2.2, 0.66), (0.95, 0.35, 2.3, 0.7), (0.2, -0.3, 2.8, 0.7), (-1.0, -0.2, 2.2, 0.55)] {
        o.push(add(l.sphere([x, y, z], r), 0.04));
        if !cfg.fdm {
            // dimple of the stalk
            o.push(sub(l.sphere([x + 0.15, y - 0.35, z + 0.95 * r], 0.17), 0.08));
        }
    }
    // pineapple
    let p = Local(l.p(-0.3, 0.55, 2.0), l.r * rot(-8.0, -8.0, 0.0), 1.35);
    o.push(add(p.ell([0.0, 0.0, 1.1], [0.85, 0.85, 1.3]), 0.05));
    if !cfg.fdm {
        for dir in [-1.0, 1.0] {
            for i in 0..6 {
                let a0 = TAU * i as f64 / 6.0;
                let q: Vec<[f64; 3]> = linspace(0.15, 2.1, 7)
                    .map(|z| {
                        let r = 0.86 * (1.0 - ((z - 1.1) / 1.3).powi(2)).max(0.05).sqrt();
                        let a = a0 + dir * 0.9 * z;
                        [r * a.sin(), r * a.cos(), z]
                    })
                    .collect();
                o.push(sub(p.tube(&q, &[0.1]), 0.04));
            }
        }
    }
    for i in 0..cfg.choose(6, 4) {
        let (s, c) = (TAU * i as f64 / cfg.pick(6.0, 4.0)).sin_cos();
        o.push(add(p.tube(&[[0.15 * s, 0.15 * c, 2.2], [0.4 * s, 0.4 * c, 2.9], [0.95 * s, 0.95 * c, 3.3]], &[0.42, 0.42, cfg.pick(0.24, 0.42)]), 0.06));
    }
    o.push(add(p.cone([0.0, 0.0, 2.2], [0.0, 0.0, 3.6], 0.36, cfg.pick(0.2, 0.36)), 0.08));
    // bananas over the rim
    for x in cfg.choose(vec![-0.42, 0.0, 0.42], vec![-0.35, 0.35]) {
        o.push(add(l.tube(&[[1.15, 0.9 + 0.3 * x, 2.35], [1.6 + 0.1 * x, 0.3 + x, 2.6], [1.95, -0.35 + x, 2.2], [1.95, -0.75 + 1.1 * x, 1.6]], &[0.4, 0.52, 0.5, cfg.pick(0.32, 0.45)]), 0.06));
    }
    // one that rolled away
    o.push(add(Sphere(at(-1.2, -7.6, PAVE + 0.75), 0.95), 0.05));
    o.push(sub(Sphere(at(-1.35, -8.1, PAVE + 1.62), 0.2), 0.1));
    o
}

// ---------------------------------------------------------------- the king

type Cloth = Gown<fn(f64, f64) -> f64>;

/// Collar of jade over breast and shoulders.
fn collar() -> Cloth {
    fn flat(_: f64, _: f64) -> f64 {
        0.0
    }
    let rows = vec![[5.2, 3.45, 2.3, 0.0, -0.1], [6.6, 3.35, 1.95, 0.0, 0.0], [7.6, 2.2, 1.6, 0.0, 0.0], [8.4, 1.3, 1.2, 0.0, -0.05]];
    Gown { rows, folds: flat, frame: trunk() }
}
fn kilt() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.12 * ((1.0 - z) / 1.5).clamp(0.0, 1.0) * (9.0 * a).cos()
    }
    Gown { rows: vec![[-1.25, 2.75, 2.3, 0.0, 0.0], [0.2, 2.65, 2.2, 0.0, 0.0], [1.5, 2.3, 2.0, 0.0, 0.0]], folds, frame: trunk() }
}

/// Hip, knee and ankle, the shins crossed; s: +1 left.
fn leg(s: f64) -> [V3; 3] {
    let b = seat();
    let ankle = if s > 0.0 { b.p(0.1, -2.95, 1.2) } else { b.p(0.0, -4.2, 1.15) };
    [b.p(1.2 * s, -0.3, 1.2), b.p(4.1 * s, -2.9, 1.2), ankle]
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t, l) = (seat(), trunk(), head_frame());
    let mut o = vec![
        add(union![0.9;
            t.ell([0.0, 0.0, 0.2], [2.3, 1.85, 1.5]),
            t.ell([0.0, -0.45, 2.6], [2.25, 2.05, 2.0]),
            t.ell([0.0, 0.05, 5.1], [2.3, 1.65, 2.1]),
            t.cone([-1.9, 0.1, 6.55], [1.9, 0.1, 6.55], 1.0, 1.0)], 0.2),
        sub(t.sphere([0.0, -2.62, 2.5], 0.25), 0.15),
        add(Cone(t.p(0.0, 0.1, 6.9), l.p(0.0, 0.35, -1.2), 1.25, 1.12), 0.35),
        add(kilt(), 0.1),
    ];
    for s in [-1.0, 1.0] {
        let j = leg(s);
        o.extend(bare_leg(j, UP * -1.0 + b.dir(0.0, 1.0, 0.0) * 0.5, 0.95));
        // the soles turn out, the feet lie on their outer edge
        o.extend(sandal(cfg, j[2], b.dir(-s, -0.12, 0.0), b.dir(0.0, -0.35, 1.0), s, 0.92));
        // garters of jade under the knees
        let (c, d) = (mix(j[1], j[2], 0.24), j[2] - j[1]);
        o.push(add(hoop(c, d, 0.92, cfg.pick(0.32, 0.42)), 0.05));
    }
    // belt, and the end of the loincloth over the shins and down in front of the hide
    let k = kilt();
    o.push(add(k.band(-180.0, 180.0, 1.25, 0.05, cfg.pick(0.42, 0.52)), 0.06));
    let p: Vec<V3> = [[0.0, -2.0, 2.5], [0.0, -2.9, 2.35], [0.0, -4.4, 2.15], [0.0, -5.35, 1.55], [0.0, -5.75, 0.3], [0.0, -5.75, -1.3]].map(|q| b.at(V3(q))).into();
    let w = 0.95;
    o.extend(strip(&p, b.r.0[0], w, cfg.pick(0.34, 0.46)));
    let low = p[5];
    for x in cfg.choose(vec![-0.72, -0.24, 0.24, 0.72], vec![-0.55, 0.55]) {
        let a = low + b.r.0[0] * x;
        o.push(add(rod(a, a - UP * 0.75, cfg.pick(0.27, 0.5)), 0.05));
    }
    o.extend(sign(cfg, &Local(b.p(0.0, -5.75 - cfg.pick(0.34, 0.46), -0.45), b.r, 0.6), Sign::Spiral));
    // mask on the belt
    let m = Local(t.p(0.0, -2.35, 1.2), t.r, 1.0);
    o.push(add(m.ell([0.0, 0.0, 0.0], [0.85, 0.5, 0.75]), 0.06));
    for s in [-1.0, 1.0] {
        o.push(sub(m.sphere([s * 0.33, -0.5, 0.15], cfg.pick(0.17, 0.24)), 0.03));
    }
    o.push(sub(m.tube(&[[-0.3, -0.47, -0.28], [0.3, -0.47, -0.28]], &[cfg.pick(0.12, 0.2)]), 0.03));
    // the collar: rows of beads between cords
    let g = collar();
    let mut late = Vec::new();
    for z in [6.15, 6.95, 7.6] {
        late.push(sub(g.band(-180.0, 180.0, z, 0.0, cfg.pick(0.12, 0.2)), 0.04));
    }
    if !cfg.fdm {
        for (z0, z1, n) in [(5.5, 6.05, 34), (6.25, 6.85, 30), (7.05, 7.5, 24)] {
            for i in 0..n {
                let a = 360.0 * i as f64 / n as f64;
                late.push(sub(rod(g.on(a, z0, 0.03).0, g.on(a, z1, 0.03).0, 0.1), 0.03));
            }
        }
    }
    let n = cfg.choose(24, 14);
    for i in 0..n {
        late.push(add(Sphere(g.on(360.0 * i as f64 / n as f64, 5.35, 0.05).0, cfg.pick(0.4, 0.55)), 0.05));
    }
    // plaque on the breast
    let (q, _) = g.on(0.0, 5.0, 0.12);
    late.push(add(Ellipsoid(q, v(0.85, 0.45, 0.8), t.r), 0.06));
    late.extend(sign(cfg, &Local(q + t.dir(0.0, -1.0, 0.0) * 0.42, t.r, 0.5), Sign::Star));
    o.push(add(g, 0.06));
    o.extend(late);
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let mut o = Vec::new();
    let mut cuff = |e: V3, w: V3| {
        // cuff of jade plates
        let d = (w - e).unit();
        let c = mix(e, w, 0.76);
        o.push(add(Disc(c - d * 0.65, c + d * 0.65, 0.98, 0.15), 0.05));
        if !cfg.fdm {
            for h in [-0.22, 0.22] {
                o.push(sub(hoop(c + d * h, d, 0.98, 0.1), 0.03));
            }
        }
    };
    // the right one lifts the scepter
    let sh = shoulder(-1.0);
    let (c, axis) = scepter_at();
    let rh = cfg.r_haft(0.48);
    let out = (sh - c).perp(axis).unit();
    let (e, w) = two_bone(sh, c + out * (rh + 0.95), 4.1, 4.0, t.dir(-0.9, 0.1, -0.7));
    cuff(e, w);
    let low = c + out * (rh + 0.4);
    let right = [sh, e, w];
    // the left one has the fruit
    let sh = shoulder(1.0);
    let f = fruit_at();
    let up = t.dir(-0.15, 0.1, 1.0);
    let side = t.dir(0.8, -0.1, -0.35).perp(up).unit();
    let (e, w) = two_bone(sh, f + side * (0.95 + 0.9), 4.1, 4.0, t.dir(0.35, 0.7, -1.0));
    cuff(e, w);
    let left = [sh, e, w];
    o.extend(bare_arm(cfg, right, 1.05, 0.0));
    o.push(add(Cone(right[2], low, 0.62, 0.58), 0.15));
    o.extend(grip(cfg, c, axis, out, rh, 1.0, 1.0));
    o.extend(bare_arm(cfg, left, 1.05, 0.0));
    o.push(add(Cone(w, f + side * 1.35, 0.62, 0.58), 0.15));
    o.push(add(Ellipsoid(f, v(0.98, 0.98, 1.5), crate::geom::basis(up, side)), 0.03));
    // two bites, on the side of his mouth
    let bite = f + up * 1.35 + t.dir(-0.3, 0.6, 0.0) * 0.45;
    o.push(sub(Sphere(bite + t.dir(1.0, 0.0, 0.0) * 0.3, 0.52), 0.05));
    o.push(sub(Sphere(bite - t.dir(1.0, 0.0, 0.0) * 0.3, 0.52), 0.05));
    o.extend(grip(cfg, f - up * 0.25, up, side, 0.95, 0.95, 1.0));
    o
}

/// Scepter: a jaguar's head on a collar of short plumes.
fn scepter(cfg: &Cfg) -> Vec<Op> {
    let (c, axis) = scepter_at();
    let r = cfg.r_haft(0.48);
    let q = |t: f64| c + axis * t;
    let mut o = vec![add(rod(q(-3.0), q(3.4), r), 0.04), add(Sphere(q(-3.1), r + 0.35), 0.06)];
    for t in [-2.3, 1.7] {
        o.push(add(hoop(q(t), axis, r, cfg.pick(0.28, 0.36)), 0.05));
    }
    let m = seat().r;
    let head = Local(q(4.3), m, 0.82);
    o.extend(jaguar_head(cfg, &head));
    let n = cfg.choose(8, 5);
    for i in 0..n {
        let a = TAU * i as f64 / n as f64;
        let d = m * v(a.sin(), a.cos(), 0.0);
        o.push(add(curve(&[q(2.9), q(2.75) + d * 0.9, q(2.05) + d * 1.5], &[0.4, cfg.pick(0.4, 0.48), cfg.pick(0.27, 0.42)]), 0.06));
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = face(cfg, &l, Mouth::Purse, (0.12, -0.04), (0.8, 0.62), 0.0);
    o.extend(brows(cfg, &l, [(0.5, 0.95), (0.5, 0.95)], 0.24));
    // the full cheek, a second chin
    o.push(add(l.ell([1.12, -1.42, -1.15], [0.78, 0.72, 0.72]), 0.18));
    o.push(add(l.ell([0.0, -1.0, -2.05], [1.05, 0.85, 0.5]), 0.25));
    o.extend(ear_spools(cfg, &l, 2.15));
    // hair at the nape, under the headdress
    o.push(add(l.ell([0.0, 0.85, -0.15], [1.85, 1.5, 1.9]), 0.1));
    o.extend(headdress(cfg, &l));
    o
}

/// The feathers: a high fan over a stiff crown, a lower row before it, the band with the sign of the sun.
fn headdress(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![add(l.disc([0.0, 0.25, 0.95], [0.0, 0.35, 3.0], 2.2, 2.5, 0.15), 0.08)];
    for z in [1.1, 2.85] {
        o.push(add(hoop(l.p(0.0, 0.25 + 0.05 * z, z), l.r.0[2], (2.05 + 0.15 * z) * l.s, cfg.pick(0.32, 0.42)), 0.05));
    }
    // plates of jade round the crown
    let n = cfg.choose(12, 8);
    for i in 0..n {
        let a = TAU * (i as f64 + 0.5) / n as f64;
        o.push(add(l.sphere([2.28 * a.sin(), 0.3 - 2.28 * a.cos(), 1.98], cfg.pick(0.4, 0.5)), 0.05));
    }
    let up = |a: f64| a.to_radians().sin_cos();
    let back = l.dir(0.0, 1.0, 0.0);
    let look = l.dir(0.0, -1.0, 0.1);
    for (i, u) in linspace(-1.0, 1.0, cfg.choose(9, 7)).enumerate() {
        let (s, c) = up(50.0 * u);
        let len = 6.6 - 1.5 * u * u - 0.3 * (i % 2) as f64;
        o.extend(feather(cfg, l.p(1.7 * s, 0.75, 1.75 + 0.95 * c), l.dir(s, 0.1, c), look, len, cfg.pick(0.78, 0.95), back * 1.1));
    }
    for u in linspace(-1.0, 1.0, cfg.choose(6, 4)) {
        let (s, c) = up(42.0 * u);
        o.extend(feather(cfg, l.p(1.8 * s, -0.1, 1.75 + 0.9 * c), l.dir(s, 0.08, c), look, 3.5 - 0.6 * u * u, cfg.pick(0.72, 0.9), back * 0.4));
    }
    // a pad joins the roots of both rows
    let pad: Vec<[f64; 3]> = linspace(-50.0, 50.0, 7).map(|a: f64| { let (s, c) = up(a); [2.2 * s, 0.35, 1.9 + 1.5 * c] }).collect();
    o.push(add(l.tube(&pad, &[0.85]), 0.1));
    // roundel over the brow
    let p = Local(l.p(0.0, -2.35, 2.0), l.r, l.s);
    o.push(add(p.disc([0.0, 0.5, 0.0], [0.0, -0.3, 0.0], 1.05, 1.05, 0.12), 0.05));
    o.extend(sign(cfg, &Local(p.p(0.0, -0.3, 0.0), p.r, 0.62), Sign::Star));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![paved(cfg, DIAM, 4.4, 1822)];
    ops.extend(bench(cfg));
    ops.extend(hide(cfg));
    ops.extend(macaw(cfg));
    ops.extend(shield(cfg));
    ops.extend(fruit_bowl(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(scepter(cfg));
    ops.extend(arms(cfg));
    let crown = (head_frame().p(0.0, 0.75, 2.7) + UP * 6.6)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}

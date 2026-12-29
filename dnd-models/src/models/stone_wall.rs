//! `stone_wall` (1x1): dry-stone wall segment with a sheep creep, the low hole that lets sheep through, and a ewe in full
//! fleece stuck in it. She chews a thistle. Behind the wall a lamb pushes with its head; the other one has climbed over and
//! eats the shepherd's hat. The stoat that lives in the wall stands on the coping, paws on its hips. The shepherd has taken
//! off one coping stone and gone for help; the crook leans against the wall.
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::place::Local;
use crate::kits::sculpt::vine;
use crate::kits::village::{bx, cylinder, hull, relief_slab, solid, union};
use crate::kits::village_base::{PH, S, plate};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Op, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::sync::Arc;

/// Half length of the wall, and half its thickness.
const L: f64 = S / 2.0 - 0.4;
const T: f64 = 2.25;
/// The creep: its middle, half width, and the underside of its lintel.
const HOLE: f64 = -2.0;
const HOLE_W: f64 = 3.3;
const LINTEL: f64 = 7.9;
/// Bottom and top of the coping.
const COPE: f64 = 10.0;
const TOP: f64 = 12.8;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut parts = vec![plate(S, 5.6), ground(cfg)];
    let wall = solid(Field::from_ops(&masonry(cfg), cfg.vox(0.1), 0.6));
    parts.push(&wall ^ &bx(-S / 2.0, S / 2.0, -2.9, 2.9, PH - 0.3, 30.0));
    for ops in [growth(cfg), ewe(cfg), pusher(cfg), climber(cfg), hat(cfg), stoat(cfg), left_behind(cfg)] {
        let part = solid(Field::from_ops(&ops, cfg.vox(0.1), 0.6));
        parts.push(&part ^ &bx(-11.7, 11.7, -11.7, 11.7, PH - 0.4, 40.0));
    }
    Ok(Built { pieces: vec![("prop", union(&parts))], info: Vec::new() })
}

// ---------------------------------------------------------------- wall and pasture

/// The plate widens to an oval under the sheep; at both ends it stays as narrow as the wall, so that segments line up.
fn ground(cfg: &Cfg) -> Manifold {
    let oval = |inset: f64, z: f64, h: f64| {
        cylinder(h, 1.0, 1.0, cfg.seg(96)).scale(9.8 - inset, 11.6 - inset, 1.0).translate(0.0, 0.0, z)
    };
    let base = hull(&[oval(0.0, 0.0, PH - 0.5), oval(0.5, PH - 0.01, 0.01)]);
    let n = Noise2::new(2.2, 5);
    let xs: Vec<f64> = linspace(-11.5, 11.5, 60).collect();
    let turf = relief_slab(&xs, &xs, PH - 0.5, |x, y| PH + 0.12 + (0.2 * n.at(x, y)).clamp(-0.2, 0.2));
    &base + &(&turf ^ &oval(0.8, 0.0, 5.0))
}

/// Uneven block with rounded edges.
fn stone(n: &Arc<Noise3>, c: V3, half: V3, round: f64, r: M3) -> Op {
    let n = n.clone();
    add(Displace(Cuboid(c, half, round, r), move |p: V3| 0.14 * n.at(p), 0.18), 0.0)
}

/// Joints that split a..b into stones about `mean` wide.
fn joints(rng: &mut Rng, a: f64, b: f64, mean: f64) -> Vec<f64> {
    let n = ((b - a) / mean).round().max(1.0) as usize;
    let widths: Vec<f64> = (0..n).map(|_| rng.uniform(0.75, 1.3)).collect();
    let scale = (b - a) / widths.iter().sum::<f64>();
    let mut x = a;
    let mut out = vec![a];
    for w in widths {
        x += w * scale;
        out.push(x);
    }
    out
}

/// Two faces of coursed stones round a filling, the lintel over the creep, and the coping on edge.
fn masonry(cfg: &Cfg) -> Vec<Op> {
    let mut rng = Rng::new(5);
    let n = Arc::new(Noise3::new(0.9, 5));
    let (h0, h1) = (HOLE - HOLE_W, HOLE + HOLE_W);
    // the filling, set back from the faces: it closes the joints and holds the stones together
    let fill = |x0: f64, x1: f64, z0: f64, z1: f64| {
        let (c, half) = (v(x0 + x1, 0.0, z0 + z1) * 0.5, v((x1 - x0) / 2.0, T - 0.5, (z1 - z0) / 2.0));
        add(Cuboid(c, half, 0.1, M3::ID), 0.0)
    };
    let mut o = vec![
        fill(-L + 0.3, h0 - 0.3, PH - 0.6, COPE),
        fill(h1 + 0.3, L - 0.3, PH - 0.6, COPE),
        fill(-L + 0.3, L - 0.3, LINTEL + 0.3, COPE + 0.4),
    ];
    // (bottom, top, width of a stone, ends of the walling beside the creep)
    let courses = [
        (PH - 0.3, 3.5, 3.4, h0, h1),
        (3.5, 5.7, 2.5, h0, h1),
        (5.7, LINTEL, 3.1, h0, h1),
        (LINTEL, COPE, 2.6, HOLE - 4.6, HOLE + 4.6),
    ];
    for (z0, z1, mean, left, right) in courses {
        for side in [-1.0, 1.0] {
            for (a, b) in [(-L, left), (right, L)] {
                for w in joints(&mut rng, a, b, mean * cfg.pick(1.0, 1.25)).windows(2) {
                    let deep = rng.uniform(1.0, 1.25);
                    let c = v((w[0] + w[1]) / 2.0, side * (T + rng.uniform(-0.1, 0.12) - deep), (z0 + z1) / 2.0);
                    let half = v((w[1] - w[0]) / 2.0 - 0.12, deep, (z1 - z0) / 2.0 - 0.1);
                    let r = rot(rng.uniform(-3.0, 3.0), rng.uniform(-4.0, 4.0), rng.uniform(-3.0, 3.0));
                    o.push(stone(&n, c, half, 0.42, r));
                }
            }
        }
    }
    // lintel, and two through-stones that stick out on both sides
    o.push(stone(&n, v(HOLE, 0.0, 8.97), v(4.5, 2.55, 0.98), 0.35, rot(0.0, 1.2, 0.0)));
    for (x, z) in [(-8.2, 6.8), (4.4, 4.6)] {
        o.push(stone(&n, v(x, 0.0, z), v(1.35, 2.75, 0.75), 0.3, M3::ID));
    }
    // small stones wedged into the joints
    let half = cfg.pick(0.42, 0.55);
    for (x, z) in [(-9.6, 3.5), (-6.6, 5.7), (3.0, 3.5), (6.9, 5.7), (8.8, 3.5), (5.6, LINTEL), (9.7, LINTEL), (-7.6, LINTEL)] {
        for side in [-1.0, 1.0] {
            let c = v(x + 0.4 * side, side * (T - 0.35), z);
            o.push(stone(&n, c, v(half * 1.5, 0.6, half), 0.15, rot(0.0, rng.uniform(-25.0, 25.0), 0.0)));
        }
    }
    // coping: slabs on edge that lean on each other; one is off
    let (count, off) = cfg.choose((14, 12), (11, 9));
    let step = 2.0 * L / f64::from(count);
    for i in 0..count {
        let x = -L + step * (f64::from(i) + 0.5);
        let (lean, up) = (rng.uniform(2.0, 9.0), rng.uniform(-0.15, 0.15));
        if i != off {
            let half = v(step / 2.0 - 0.06, T - 0.05, (TOP - COPE) / 2.0 + 0.2);
            o.push(stone(&n, v(x, rng.uniform(-0.12, 0.12), (TOP + COPE) / 2.0 - 0.2 + up), half, 0.32, rot(0.0, lean, 0.0)));
        }
    }
    o
}

/// Blades of grass from one root.
fn tuft(cfg: &Cfg, o: &mut Vec<Op>, x: f64, y: f64, h: f64, turn: f64) {
    let r = cfg.r_feature(0.33);
    let foot = v(x, y, PH - 0.1);
    for (i, len) in [1.0, 0.75, 0.85, 0.65].into_iter().enumerate() {
        let (s, c) = (turn + 90.0 * i as f64).to_radians().sin_cos();
        o.push(add(Cone(foot, foot + v(0.45 * h * c, 0.45 * h * s, h * len), r + 0.1, r), 0.08));
    }
}

/// Head of a thistle: a ball of scales with a brush on it.
fn thistle_head(cfg: &Cfg, o: &mut Vec<Op>, c: V3, dir: V3) {
    let d = dir.unit();
    o.push(add(Sphere(c, 0.68), 0.05));
    o.push(add(Cone(c + d * 0.6, c + d * 1.25, 0.42, cfg.pick(0.62, 0.7)), 0.05));
}

/// Moss on the stones, grass along the wall, the thistle that the ewe is eating, and a snail on its way over the wall.
fn growth(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let n = Arc::new(Noise3::new(0.6, 8));
    for (x, y, z, a, b, c) in [
        (-10.2, -0.9, TOP, 1.2, 1.5, 0.45),
        (10.6, 0.5, TOP, 0.9, 1.5, 0.45),
        (4.6, 1.4, TOP, 1.5, 1.1, 0.5),
        (HOLE + 3.0, -2.3, COPE, 1.5, 0.6, 0.5),
        (HOLE - 2.6, 2.3, COPE, 1.7, 0.6, 0.5),
        (9.0, -T, PH + 0.3, 1.8, 0.8, 0.9),
        (-9.4, T, PH + 0.3, 1.7, 0.8, 0.8),
    ] {
        let n = n.clone();
        o.push(add(Displace(Ellipsoid(v(x, y, z), v(a, b, c), M3::ID), move |p: V3| 0.13 * n.at(p), 0.2), 0.1));
    }
    for (x, y, h, turn) in [
        (3.4, -3.1, 2.4, 20.0),
        (8.0, -3.2, 1.9, 50.0),
        (-7.4, 3.3, 2.3, 10.0),
        (2.9, 3.2, 2.0, 65.0),
        (4.2, -8.2, 1.6, 35.0),
        (-6.0, 7.2, 1.7, 80.0),
        (3.6, 8.6, 1.5, 5.0),
    ] {
        tuft(cfg, &mut o, x, y, h, turn);
    }

    // thistle: rosette on the ground, one stem in bloom, one bitten off
    let root = v(-6.6, -5.2, PH);
    for a in [10.0_f64, 75.0, 140.0, 215.0, 290.0] {
        let (s, c) = a.to_radians().sin_cos();
        let leaf = Ellipsoid(root + v(0.9 * c, 0.9 * s, 0.3), v(1.1, 0.5, cfg.pick(0.34, 0.5)), rot(0.0, -14.0, a));
        o.push(add(leaf, 0.08));
    }
    let r = cfg.r_haft(0.45);
    let top = root + v(-0.6, 0.5, 5.6);
    o.push(add(vine(&[root, root + v(0.1, 0.1, 2.6), top], &[r + 0.1, r, r]), 0.1));
    thistle_head(cfg, &mut o, top, v(-0.2, 0.0, 1.0));
    let fork = root + v(0.05, 0.1, 2.4);
    o.push(add(Cone(fork, fork + v(-1.3, -0.5, 1.3), r, r), 0.08));
    thistle_head(cfg, &mut o, fork + v(-1.4, -0.55, 1.5), v(-0.5, -0.2, 1.0));
    o.push(add(Cone(root, root + v(1.1, -0.7, 2.2), r, r), 0.1)); // the bitten one
    for (z, s) in [(1.5, 1.0), (3.4, -1.0)] {
        let at = root + v(-0.05, 0.15, z);
        o.push(add(Cone(at, at + v(0.5 * s, -1.0, 0.6), r, cfg.r_feature(0.3)), 0.08));
    }

    // snail on the back of the wall, going up
    let k = Local::new(v(7.2, T + 0.15, 5.6), rot(0.0, 12.0, 0.0), 1.0);
    o.push(add(k.vine(&[[0.0, 0.1, -1.5], [0.0, 0.25, 0.0], [0.0, 0.35, 1.5]], &[0.35, 0.6, 0.5]), 0.05));
    o.push(add(k.ell([0.0, 0.8, -0.2], [0.62, 0.95, 1.0]), 0.03));
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            o.push(add(k.cone([0.2 * s, 0.4, 1.7], [0.45 * s, 0.6, 2.35], 0.3, 0.3), 0.04));
            // the whorl of the shell
            o.push(sub(Ring(k.p(0.6 * s, 0.8, -0.2), k.dir(1.0, 0.0, 0.0), 0.42, 0.12), 0.02));
        }
    }
    o
}

// ---------------------------------------------------------------- sheep

/// Fleece: an ellipsoid covered with curls of radius r.
fn fleece(o: &mut Vec<Op>, body: Ellipsoid, r: f64, k: f64) {
    let Ellipsoid(c, e, m) = body;
    let mut rng = Rng::new(17);
    let mean = (e[0] * e[1] + e[1] * e[2] + e[2] * e[0]) / 3.0;
    let n = (4.0 * std::f64::consts::PI * mean / (1.55 * r).powi(2)).ceil();
    o.push(add(body, k));
    for i in 0..n as usize {
        // even spread over the sphere, along a spiral
        let z = 1.0 - 2.0 * (i as f64 + 0.5) / n;
        let (s, cs) = (2.399_963 * i as f64).sin_cos();
        let w = (1.0 - z * z).sqrt();
        let r = r * rng.uniform(0.85, 1.12);
        let q = v(w * cs, w * s, z).zip(e, |d, e| d * (e - 0.45 * r));
        o.push(add(Sphere(c + m * q, r), 0.06));
    }
}

/// Head of a sheep in the frame h: the skull has a radius of about 1, the muzzle points toward -Y.
fn head(cfg: &Cfg, h: &Local, sleepy: bool) -> Vec<Op> {
    let mm = |r: f64| r / h.s; // a length that does not grow with the head
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [0.82, 0.95, 0.85]), 0.12),
        add(h.cone([0.0, -0.55, 0.0], [0.0, -1.55, -0.48], 0.58, 0.45), 0.2),
        add(h.cone([0.0, -0.5, -0.5], [0.0, -1.4, -0.82], 0.42, 0.33), 0.12),
        add(h.ell([0.0, -1.68, -0.55], [0.5, 0.42, 0.42]), 0.1),
    ];
    for s in [-1.0, 1.0] {
        // ears out to the sides, hanging a little
        let ear = [0.75, mm(cfg.pick(0.42, 0.52)), 0.4];
        o.push(add(h.ell_r([1.2 * s, 0.12, 0.08], ear, rot(0.0, 22.0 * s, 0.0)), 0.08));
        o.push(add(h.sphere([0.62 * s, -0.58, 0.2], mm(cfg.pick(0.25, 0.34)).max(0.18)), 0.02));
        if sleepy {
            o.push(add(h.ell([0.62 * s, -0.6, 0.35], [0.25, 0.27, 0.14]), 0.03)); // heavy lid
        }
    }
    if h.s > 1.5 {
        let line = [[-0.52, -1.35, -0.7], [-0.36, -1.85, -0.74], [0.0, -2.08, -0.72], [0.36, -1.85, -0.74], [0.52, -1.35, -0.7]];
        o.push(sub(h.vine(&line, &[mm(cfg.pick(0.16, 0.25)); 5]), 0.02));
        if !cfg.fdm {
            o.extend([-0.2, 0.2].map(|x| sub(h.ell([x, -2.08, -0.42], [0.09, 0.13, 0.13]), 0.02)));
        }
    }
    // wool between the ears
    let r = mm(cfg.pick(0.5, 0.65)).max(0.36);
    for q in [[0.0, -0.42, 0.72], [0.42, -0.1, 0.68], [-0.42, -0.1, 0.68], [0.0, 0.15, 0.82], [0.5, 0.42, 0.5], [-0.5, 0.42, 0.5]] {
        o.push(add(h.sphere(q, r), 0.05));
    }
    o
}

/// Leg along the points down to a cloven hoof that points toward `toe`.
fn leg(cfg: &Cfg, pts: [V3; 3], thick: f64, toe: V3) -> Vec<Op> {
    let r = cfg.r_haft(0.45).max(0.55 * thick);
    let (hoof, t) = (pts[2], toe.unit());
    let side = v(-t[1], t[0], 0.0);
    let mut o = vec![
        add(vine(&pts, &[thick, r, r]), 0.12),
        add(Cone(hoof, hoof + t * 0.35 + v(0.0, 0.0, -0.15), r + 0.1, r + 0.08), 0.04),
    ];
    if !cfg.fdm {
        let m = M3([side, t, v(0.0, 0.0, 1.0)]);
        o.push(sub(Cuboid(hoof + t * (r + 0.4), v(0.12, 0.35, 0.6), 0.03, m), 0.02));
    }
    o
}

/// The ewe: she fills the creep and swells out on both sides of the wall.
fn ewe(cfg: &Cfg) -> Vec<Op> {
    let curl = cfg.pick(0.75, 0.98);
    let at = |x: f64, y: f64, z: f64| v(HOLE + x, y, z);
    let mut o = vec![add(Cone(at(0.0, -2.5, 5.6), at(0.0, 2.5, 5.6), 2.75, 2.75), 0.0)];
    fleece(&mut o, Ellipsoid(at(0.0, -3.1, 5.7), v(3.9, 2.5, 3.1), M3::ID), curl, 0.3);
    fleece(&mut o, Ellipsoid(at(0.0, 3.2, 5.7), v(3.8, 2.6, 3.1), M3::ID), curl, 0.3);
    fleece(&mut o, Ellipsoid(at(0.1, -4.9, 7.2), v(2.1, 1.9, 2.0), M3::ID), curl, 0.3);

    // one foreleg braced against the ground, the other one straight; the hind legs push
    let (fore, hind) = (v(0.0, -1.0, 0.0), v(0.1, -1.0, 0.0));
    let z = PH + 0.55;
    o.extend(leg(cfg, [at(-1.7, -4.5, 3.8), at(-1.9, -6.0, 2.9), at(-2.0, -7.0, z)], 1.0, fore));
    o.extend(leg(cfg, [at(1.7, -4.4, 3.8), at(1.9, -5.3, 2.8), at(1.9, -5.5, z)], 1.0, fore));
    for s in [-1.0, 1.0] {
        o.extend(leg(cfg, [at(1.8 * s, 3.9, 3.9), at(2.0 * s, 5.5, 3.0), at(2.1 * s, 5.0, z)], 1.1, hind));
    }
    // tail, swung to one side
    o.push(add(Cone(at(-0.2, 5.5, 7.4), at(-1.6, 6.5, 6.3), 0.8, 0.65), 0.15));

    let h = Local::new(at(0.3, -6.8, 8.9), rot(8.0, 0.0, 22.0), 1.75);
    o.extend(head(cfg, &h, true));
    // the thistle, crosswise in her mouth
    let r = cfg.r_haft(0.45) / h.s;
    o.push(add(h.cone([-0.95, -1.78, -0.86], [1.65, -1.72, -0.6], r, r), 0.03));
    o.push(add(h.cone([1.0, -1.74, -0.66], [1.25, -1.95, -1.25], r, cfg.r_feature(0.3) / h.s), 0.05));
    thistle_head(cfg, &mut o, h.p(1.8, -1.71, -0.58), h.dir(1.0, 0.0, 0.15));
    o
}

/// A lamb without its head and legs: trunk, neck and tail in the frame k, which stands on the ground.
fn lamb(cfg: &Cfg, k: &Local, neck: [f64; 3]) -> Vec<Op> {
    let curl = cfg.pick(0.52, 0.75);
    let mut o = Vec::new();
    fleece(&mut o, k.ell([0.0, 0.0, 2.95], [1.35, 2.05, 1.3]), curl, 0.0);
    o.push(add(k.cone([0.0, -1.2, 3.2], neck, 0.95, 0.75), 0.2));
    o.push(add(k.cone([0.0, 1.6, 3.5], [0.3, 2.1, 4.4], 0.55, 0.5), 0.12));
    o
}

/// The lamb behind the wall: head down against its mother's rump, all four legs braced.
fn pusher(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(HOLE + 0.3, 8.9, PH), M3::ID, 1.0);
    let mut o = lamb(cfg, &k, [0.0, -1.7, 3.4]);
    for s in [-1.0, 1.0] {
        let toe = k.dir(0.0, -1.0, 0.0);
        o.extend(leg(cfg, [k.p(0.75 * s, -1.0, 2.3), k.p(0.85 * s, -1.0, 1.3), k.p(0.95 * s, -0.6, 0.5)], 0.65, toe));
        o.extend(leg(cfg, [k.p(0.75 * s, 1.0, 2.4), k.p(0.9 * s, 1.0, 1.4), k.p(1.0 * s, 1.7, 0.5)], 0.7, toe));
    }
    o.extend(head(cfg, &Local::new(k.p(0.0, -1.95, 3.6), rot(48.0, 0.0, 0.0), 1.15), false));
    o
}

fn climber_head() -> Local {
    Local::new(v(-5.2, -0.6, 17.9), rot(14.0, 0.0, 40.0), 1.15)
}

/// The lamb on the wall. It has seen no reason to use the hole.
fn climber(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(-7.7, 0.1, TOP - 0.3), rot(0.0, 0.0, 76.0), 1.0);
    let h = climber_head();
    let q = k.local(h.p(0.0, 0.3, -0.3));
    let mut o = lamb(cfg, &k, [q[0], q[1], q[2]]);
    for s in [-1.0, 1.0] {
        let toe = k.dir(0.0, -1.0, 0.0);
        o.extend(leg(cfg, [k.p(0.7 * s, -1.1, 2.3), k.p(0.8 * s, -1.3, 1.3), k.p(0.85 * s, -1.2, 0.4)], 0.65, toe));
        o.extend(leg(cfg, [k.p(0.7 * s, 1.1, 2.4), k.p(0.8 * s, 1.6, 1.4), k.p(0.85 * s, 1.3, 0.4)], 0.7, toe));
    }
    o.extend(head(cfg, &h, false));
    o
}

/// The shepherd's hat: it hangs by the brim from the lamb's mouth, and two bites are missing.
fn hat(cfg: &Cfg) -> Vec<Op> {
    let mouth = climber_head().p(0.0, -1.75, -0.75);
    // the crown points toward -Y of this frame
    let k = Local::new(mouth + v(0.0, 0.0, -1.85), rot(-6.0, 0.0, 40.0), 1.0);
    let t = cfg.pick(0.38, 0.5);
    vec![
        add(k.disc([0.0, t, 0.0], [0.0, -t, 0.0], 2.25, 2.25, 0.1), 0.0),
        add(k.disc([0.0, 0.0, 0.0], [0.0, -1.75, 0.0], 1.3, 1.05, 0.3), 0.12),
        add(k.disc([0.0, 0.0, 0.0], [0.0, -0.85, 0.0], 1.48, 1.45, 0.08), 0.0), // band
        sub(k.sphere([1.85, 0.0, 1.55], 0.75), 0.02),
        sub(k.sphere([2.45, 0.0, 0.55], 0.6), 0.02),
    ]
}

// ---------------------------------------------------------------- stoat, and what the shepherd has left

/// The stoat on the coping, upright, paws on its hips: the ewe is stuck in its front door.
fn stoat(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(1.4, -0.3, TOP - 0.25), rot(0.0, 0.0, -35.0), 1.0);
    let trunk = [[0.0, 0.5, 0.9], [0.0, 0.35, 2.2], [0.0, -0.1, 3.6], [0.0, -0.3, 4.9]];
    let tail = [[0.0, 1.1, 0.7], [0.8, 1.6, 0.5], [2.1, 1.9, 0.45], [3.2, 2.0, 0.5]];
    let r = cfg.r_haft(0.45);
    let mut o = vec![
        add(k.vine(&trunk, &[1.05, 0.95, 0.8, 0.65]), 0.0),
        add(k.vine(&tail, &[0.55, r, r, 0.6]), 0.12),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([0.7 * s, 0.1, 0.85], [0.55, 0.9, 0.85]), 0.15));
        o.push(add(k.ell([0.72 * s, -0.8, 0.3], [0.45, 0.85, 0.4]), 0.08));
        let elbow = [1.85 * s, 0.2, 3.35];
        o.push(add(k.cone([0.5 * s, -0.2, 4.2], elbow, 0.55, r), 0.12));
        o.push(add(k.cone(elbow, [0.95 * s, -0.4, 2.45], r, r), 0.05));
        o.push(add(k.sphere([0.88 * s, -0.42, 2.4], 0.52), 0.06));
    }
    // flat head, round ears, a stern look down at the ewe
    let h = Local::new(k.p(0.0, -0.5, 5.7), k.r * rot(26.0, 0.0, -6.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.0], [0.92, 1.0, 0.75]), 0.15));
    o.push(add(h.cone([0.0, -0.5, -0.12], [0.0, -1.25, -0.25], 0.55, 0.38), 0.15));
    o.push(add(h.sphere([0.0, -1.6, -0.15], cfg.pick(0.3, 0.42)), 0.04));
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([0.72 * s, 0.25, 0.55], [0.42, cfg.pick(0.36, 0.5), 0.45]), 0.06));
        o.push(add(h.sphere([0.44 * s, -0.76, 0.24], cfg.pick(0.22, 0.32)), 0.02));
        if !cfg.fdm {
            o.push(add(h.cone([0.2 * s, -0.86, 0.36], [0.68 * s, -0.62, 0.58], 0.18, 0.18), 0.04)); // brow
        }
    }
    o
}

/// The crook against the wall, and behind the wall the coping stone that the shepherd has taken off.
fn left_behind(cfg: &Cfg) -> Vec<Op> {
    let r = cfg.r_haft(0.5);
    let pts = [
        v(6.4, -5.6, PH - 0.2),
        v(6.7, -3.65, 7.8),
        v(7.0, -1.7, 14.3),
        v(6.8, -1.4, 15.7),
        v(5.8, -1.25, 16.4),
        v(4.8, -1.4, 15.8),
        v(4.7, -1.6, 14.8),
        v(4.2, -1.65, 14.4),
    ];
    let n = Arc::new(Noise3::new(0.9, 6));
    vec![
        add(vine(&pts, &[r; 8]), 0.0),
        add(Sphere(pts[7], r + 0.12), 0.05),
        stone(&n, v(5.6, 6.0, PH + 0.75), v(2.1, 1.55, 0.78), 0.32, rot(4.0, -3.0, 28.0)),
    ]
}

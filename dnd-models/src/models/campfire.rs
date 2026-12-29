//! `campfire` (1x1): the night watch has fallen asleep, and a vixen has taken over the cooking. The dwarf snores on the seat
//! log, the helmet over the eyes. On the other log the vixen turns the spit, which is the dwarf's own sword, with a goose on
//! it. One cub waits with a tin plate in its mouth, the other one is head first in the cooking pot. The empty scabbard and
//! a jug lie by the dwarf, firewood is stacked at the back.
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::fiend::tongue;
use crate::kits::place::{Local, frame};
use crate::kits::prims::{Inter, Plane};
use crate::kits::village::{arange, bx, relief_slab, solid, union};
use crate::kits::village_base::{PH, S, bark, plate};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Op, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::sync::Arc;

/// Middle of the fire.
const FIRE: V3 = v(0.4, -1.0, PH);
/// Axis of the spit (it runs along X), and where the forks stand that carry it.
const SPIT: V3 = v(0.2, -0.6, 8.2);
const FORKS: [f64; 2] = [-4.9, 5.0];
/// Guard of the sword, and the end of the guard that the vixen has her paw on.
const GUARD: f64 = 6.3;
const CRANK: V3 = v(GUARD, 0.4, 6.7);
/// Radius of the seat logs, and the height at which one sits on them.
const LOG_R: f64 = 1.2;
const SEAT: f64 = PH + 2.15;
const UP: V3 = v(0.0, 0.0, 1.0);

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut parts = vec![plate(S, S), ground()];
    for ops in [fire(cfg), spit(cfg), logs(cfg), dwarf(cfg), belongings(cfg), vixen(cfg), waiting_cub(cfg), cub_in_pot(cfg)] {
        let part = solid(Field::from_ops(&ops, cfg.vox(0.1), 0.6));
        parts.push(&part ^ &bx(-11.6, 11.6, -11.6, 11.6, PH - 0.4, 40.0));
    }
    Ok(Built { pieces: vec![("prop", union(&parts))], info: Vec::new() })
}

// ---------------------------------------------------------------- camp

/// Trodden earth on the plate.
fn ground() -> Manifold {
    let n = Noise2::new(2.4, 7);
    let xs: Vec<f64> = linspace(-11.1, 11.1, 60).collect();
    relief_slab(&xs, &xs, PH - 0.5, |x, y| PH + 0.1 + (0.2 * n.at(x, y)).clamp(-0.2, 0.2))
}

/// Ring of stones, burning logs, embers, and flames that reach the goose.
fn fire(cfg: &Cfg) -> Vec<Op> {
    let mut rng = Rng::new(7);
    let mut o = Vec::new();
    let n = Arc::new(Noise3::new(0.9, 7));
    for a in arange(0.0, 360.0, 40.0) {
        let a = a + rng.uniform(-6.0, 6.0);
        let (s, c) = a.to_radians().sin_cos();
        let n = n.clone();
        let radii = v(rng.uniform(1.3, 1.6), rng.uniform(0.95, 1.2), 1.1);
        let stone = Ellipsoid(FIRE + v(3.8 * c, 3.8 * s, 0.45), radii, rot(0.0, 0.0, a + 90.0));
        o.push(add(Displace(stone, move |p: V3| 0.18 * n.at(p), 0.2), 0.0));
    }
    let bark = bark(0.6, 10, 0.15);
    for a in arange(15.0, 375.0, 72.0) {
        let (s, c) = a.to_radians().sin_cos();
        let (foot, top) = (FIRE + v(2.6 * c, 2.6 * s, 0.4), FIRE + v(-0.3 * c, -0.3 * s, 3.4));
        o.push(add(Displace(Cone(foot, top, 0.75, 0.6), bark.clone(), 0.2), 0.12));
    }
    for _ in 0..14 {
        let (a, r) = (rng.uniform(0.0, std::f64::consts::TAU), rng.uniform(0.4, 2.7));
        o.push(add(Sphere(FIRE + v(r * a.cos(), r * a.sin(), 0.15), rng.uniform(0.45, 0.65)), 0.12));
    }
    // (angle, distance from the middle, height, thickness); the first two end inside the goose
    for (a, r, len, thick) in [
        (0.0_f64, 0.5, 5.6, 1.15),
        (180.0, 0.9, 5.4, 1.05),
        (62.0, 1.7, 5.9, 0.85),
        (118.0, 1.8, 4.8, 0.8),
        (205.0, 2.2, 4.2, 0.75),
        (248.0, 1.8, 5.3, 0.85),
        (295.0, 1.9, 4.5, 0.8),
        (338.0, 2.3, 4.0, 0.75),
    ] {
        let (s, c) = a.to_radians().sin_cos();
        let out = v(c, s, 0.0);
        tongue(cfg, &mut o, FIRE + out * r + UP * 0.8, UP + out * 0.12, len, thick, v(-s, c, 0.0), 0.25);
    }
    o
}

/// The goose on the sword of the dwarf, in two forked branches.
fn spit(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let bark = bark(0.6, 12, 0.08);
    for x in FORKS {
        let (foot, crook) = (v(x, SPIT[1], PH - 0.3), v(x, SPIT[1], 7.0));
        o.push(add(Displace(Cone(foot, crook, 0.62, 0.55), bark.clone(), 0.12), 0.0));
        for s in [-1.0, 1.0] {
            o.push(add(Cone(crook, crook + v(0.0, 0.95 * s, 2.0), 0.52, cfg.r_haft(0.45)), 0.12));
        }
    }
    let k = Local::new(SPIT, M3::ID, 1.0);
    // blade on edge, with a ridge; it comes to a point beyond the left fork
    let t = cfg.pick(0.34, 0.5);
    o.push(add(k.cuboid([0.0, 0.0, 0.0], [6.2, t, 0.82], 0.12), 0.0));
    o.push(add(k.cone([-6.0, 0.0, 0.0], [6.0, 0.0, 0.0], t + 0.13, t + 0.13), 0.05));
    o.push(add(k.cone([-6.0, 0.0, 0.0], [-7.2, 0.0, 0.0], 0.55, cfg.r_feature(0.3)), 0.1));
    // guard, grip wound with wire, pommel
    let hub = v(GUARD, SPIT[1], SPIT[2]);
    let half = CRANK - hub;
    o.push(add(Cone(hub - half, hub + half, 0.5, 0.5), 0.05));
    o.push(add(Sphere(hub - half, 0.62), 0.05));
    let end = v(9.0, SPIT[1], SPIT[2]);
    o.push(add(Cone(hub, end, 0.55, 0.5), 0.05));
    if !cfg.fdm {
        o.extend([0.75, 1.3, 1.85].map(|d| add(Ring(hub + v(d, 0.0, 0.0), v(1.0, 0.0, 0.0), 0.5, 0.17), 0.03)));
    }
    o.push(add(Sphere(end + v(0.3, 0.0, 0.0), 0.8), 0.05));

    // goose, breast up: trunk, breastbone, stump of the neck, wings, drumsticks with their bones
    o.push(add(k.ell([0.0, 0.0, 0.0], [2.8, 1.85, 1.75]), 0.1));
    o.push(add(k.ell([-0.9, 0.0, 0.55], [1.9, 1.35, 1.6]), 0.4));
    o.push(add(k.cone([-2.3, 0.0, 0.1], [-3.1, 0.0, 0.1], 0.95, 0.75), 0.25));
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([-1.5, 1.65 * s, 0.5], [0.5, 1.95 * s, -0.1], 0.62, 0.5), 0.1));
        o.push(add(k.cone([0.5, 1.95 * s, -0.1], [-0.9, 2.05 * s, -0.5], 0.5, 0.45), 0.08));
        o.push(add(k.ell_r([1.5, 1.2 * s, 0.35], [1.35, 0.9, 1.05], rot(0.0, -20.0, 0.0)), 0.15));
        o.push(add(k.cone([2.3, 1.15 * s, 0.7], [3.5, 0.95 * s, 1.25], 0.72, 0.45), 0.2));
        o.push(add(k.sphere([3.75, 1.1 * s, 1.4], cfg.pick(0.42, 0.52)), 0.03));
        o.push(add(k.sphere([3.75, 0.75 * s, 1.4], cfg.pick(0.42, 0.52)), 0.03));
    }
    o
}

/// Log that lies on the ground, with rings on its sawn ends.
fn log(cfg: &Cfg, c: V3, dir: V3, half: f64, r: f64, seed: u64) -> Vec<Op> {
    let d = dir.unit();
    let n = Noise3::new(0.7, seed);
    let m = frame(d, UP);
    // furrows along the wood
    let grain = move |p: V3| {
        let q = m.inv(p - c);
        0.16 * n.at(v(2.4 * q[0], 2.4 * q[1], 0.3 * q[2]))
    };
    let k = Local::new(c, m, 1.0);
    let mut o = vec![add(Displace(k.disc([0.0, 0.0, -half], [0.0, 0.0, half], r, r, 0.12), grain, 0.2), 0.0)];
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            o.extend([0.3, 0.66].map(|f| sub(Ring(c + d * (half * s), d, f * r, 0.11), 0.02)));
        }
    }
    o
}

/// Turned about the vertical so that the front of a body looks `deg` degrees from -Y toward +X.
fn facing(c: V3, deg: f64, s: f64) -> Local {
    Local::new(c, rot(0.0, 0.0, deg), s)
}

fn dwarf_frame() -> Local {
    facing(v(-7.2, 4.4, PH), 60.0, 1.0)
}

fn vixen_frame() -> Local {
    facing(v(8.0, 2.2, SEAT), -65.0, 1.1)
}

/// The two seat logs and the firewood.
fn logs(cfg: &Cfg) -> Vec<Op> {
    let (d, f) = (dwarf_frame(), vixen_frame());
    let flat = |p: V3| p.with_z(PH + 1.0);
    let mut o = log(cfg, flat(d.p(0.0, 0.3, 0.0)), d.dir(1.0, 0.0, 0.0), 3.7, LOG_R, 21);
    o.extend(log(cfg, flat(f.p(0.0, 0.2, 0.0)), f.dir(1.0, 0.0, 0.0), 3.7, LOG_R, 22));
    for (i, (x, y, z, turn)) in [(1.0, 7.6, 0.85, 3.0), (1.3, 9.5, 0.85, -4.0), (0.7, 8.6, 2.35, 8.0)].into_iter().enumerate() {
        let (s, c) = f64::to_radians(turn).sin_cos();
        o.extend(log(cfg, v(x, y, PH + z), v(c, s, 0.0), 3.1, 0.98, 30 + i as u64));
    }
    o
}

/// What the dwarf no longer keeps an eye on: the empty scabbard and the jug.
fn belongings(cfg: &Cfg) -> Vec<Op> {
    let k = facing(v(-9.7, -6.0, PH + 0.4), 7.0, 1.0);
    let mut o = vec![
        add(k.cuboid([0.0, 0.0, 0.0], [0.95, 3.7, 0.55], 0.25), 0.0),
        add(k.cuboid([0.0, 3.2, 0.05], [1.12, 0.6, 0.68], 0.15), 0.03), // locket
        add(k.cuboid([0.0, -3.3, 0.05], [1.1, 0.5, 0.68], 0.15), 0.03), // chape
        add(k.sphere([0.0, -4.0, 0.0], 0.6), 0.1),
    ];
    if !cfg.fdm {
        // the mouth, where the blade is missing
        o.push(sub(k.cuboid([0.0, 3.9, 0.1], [0.66, 0.6, 0.22], 0.05), 0.02));
    }
    // sword belt
    let r = cfg.r_feature(0.38);
    let belt = [[0.6, 1.9, 0.5], [1.5, 1.5, -0.1], [1.9, 0.2, -0.15], [1.4, -1.0, -0.1], [0.4, -1.4, 0.5]];
    o.push(add(k.vine(&belt, &[r; 5]), 0.05));

    // jug, empty: belly, neck, lip, handle, a dark mouth
    let j = facing(v(-9.9, 0.0, PH - 0.1), 25.0, 1.0);
    o.push(add(j.ell([0.0, 0.0, 1.35], [1.2, 1.2, 1.5]), 0.0));
    o.push(add(j.disc([0.0, 0.0, 0.0], [0.0, 0.0, 0.5], 0.95, 1.05, 0.1), 0.1));
    o.push(add(j.disc([0.0, 0.0, 2.4], [0.0, 0.0, 3.7], 0.62, 0.62, 0.05), 0.2));
    o.push(add(Ring(j.p(0.0, 0.0, 3.6), UP, 0.6, 0.27), 0.03));
    let grip = cfg.r_haft(0.45);
    // the handle, clear of the seat log
    o.push(add(j.vine(&[[0.4, -0.3, 3.3], [1.3, -0.7, 3.2], [1.5, -0.8, 2.3], [0.9, -0.5, 1.7]], &[grip; 4]), 0.05));
    o.push(sub(j.cone([0.0, 0.0, 3.3], [0.0, 0.0, 4.5], 0.34, 0.34), 0.02));
    o
}

// ---------------------------------------------------------------- night watch

/// The dwarf asleep on the log in a blanket, hands folded on the beard.
fn dwarf(cfg: &Cfg) -> Vec<Op> {
    let k = dwarf_frame();
    let n = Arc::new(Noise3::new(1.5, 15));
    let amp = cfg.pick(0.22, 0.1);
    let folds = move |p: V3| amp * n.at(v(1.3 * p[0], 1.3 * p[1], 0.4 * p[2]));
    let mut o = vec![
        // blanket round back and shoulders, down to the log
        add(Displace(k.ell([0.0, 0.45, 5.4], [2.95, 2.2, 3.3]), folds.clone(), 0.3), 0.0),
        add(Displace(k.cone([-1.2, 0.7, 2.6], [1.2, 0.7, 2.6], 1.7, 1.7), folds.clone(), 0.3), 0.6),
        // belly and chest in front of it
        add(k.ell([0.0, -0.35, 4.3], [2.3, 2.15, 2.2]), 0.0),
        add(k.ell([0.0, -0.1, 6.6], [2.0, 1.75, 1.6]), 0.4),
    ];
    let hem = cfg.pick(0.36, 0.5);
    for s in [-1.0, 1.0] {
        let edge = [[0.9 * s, -1.55, 7.8], [1.9 * s, -1.6, 6.4], [2.5 * s, -1.2, 4.6], [2.5 * s, -0.8, 2.6]];
        o.push(add(k.vine(&edge, &[hem; 4]), 0.12));
    }

    // legs, the heels in front of the log and the toes up, close to the warm stones
    for s in [-1.0, 1.0] {
        o.push(add(Displace(k.cone([1.1 * s, -0.8, 2.9], [1.35 * s, -2.7, 3.0], 1.2, 1.0), folds.clone(), 0.3), 0.3));
        o.push(add(k.cone([1.35 * s, -2.7, 3.0], [1.35 * s, -3.2, 1.2], 0.98, 0.85), 0.2));
        o.push(add(Ring(k.p(1.35 * s, -2.95, 2.1), k.dir(0.0, -0.27, -0.96), 0.85, 0.34), 0.08)); // cuff of the boot
        let foot = k.r * rot(-22.0, 0.0, 8.0 * s);
        let b = Local::new(k.p(1.35 * s, -3.2, 0.75), foot, 1.0);
        o.push(add(b.ell([0.0, -0.75, 0.15], [0.85, 1.5, 0.75]), 0.2));
        o.push(add(b.cuboid([0.0, -0.65, -0.42], [0.8, 1.45, 0.25], 0.2), 0.05));
    }

    // head sunk forward and to one side
    let h = Local::new(k.p(0.0, -0.65, 9.0), k.r * rot(14.0, 10.0, -8.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.5, 1.5, 1.6]), 0.2));
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.72 * s, -1.05, -0.15], 0.58), 0.12)); // cheek
        o.push(add(h.ell([1.5 * s, 0.05, -0.1], [cfg.pick(0.34, 0.5), 0.5, 0.65]), 0.08)); // ear
    }
    // beard: one mass that lies on chest and belly, with locks on it
    o.push(add(h.cone([0.0, -1.0, -1.1], [0.0, -1.35, -2.4], 1.2, 1.25), 0.2));
    let tip = |x: f64, z: f64| {
        let q = k.p(x, -2.4, z);
        let q = h.local(q);
        [q[0], q[1], q[2]]
    };
    let lock = cfg.pick(0.42, 0.55);
    for (x, z) in [(-1.3, 5.7), (-0.68, 5.0), (0.0, 4.6), (0.68, 5.0), (1.3, 5.7)] {
        let top = [0.75 * x, -1.65 + 0.35 * x * x, -0.95];
        let mid = [0.95 * x, -2.25 + 0.3 * x * x, -2.2];
        o.push(add(h.vine(&[top, mid, tip(x, z)], &[lock, 1.25 * lock, cfg.r_feature(0.3)]), 0.1));
    }
    // the snoring mouth, the moustache over it, the nose
    o.push(sub(h.ell([0.0, -1.95, -1.05], [0.42, 0.75, 0.3]), 0.04));
    let hair = cfg.r_feature(0.4);
    for s in [-1.0, 1.0] {
        o.push(add(h.vine(&[[0.1 * s, -1.62, -0.55], [0.75 * s, -1.68, -0.75], [1.35 * s, -1.3, -1.4]], &[hair, 0.46, hair]), 0.05));
    }
    o.push(add(h.ell([0.0, -1.8, -0.12], [0.55, 0.62, 0.55]), 0.06));

    // helmet down to the nose: dome, brow band, ridge, rivets
    let c = Local::new(h.p(0.0, 0.0, 0.42), h.r * rot(7.0, 0.0, 0.0), 1.0);
    let brow = Plane(c.p(0.0, 0.0, 0.0), c.dir(0.0, 0.0, -1.0)); // nothing of the dome hangs below the band
    let ridge = [cfg.pick(0.33, 0.5), 1.95, 2.05];
    o.push(add(Inter(c.ell([0.0, 0.0, 0.1], [1.72, 1.78, 1.85]), brow, 0.0), 0.0));
    o.push(add(c.disc([0.0, 0.0, -0.12], [0.0, 0.0, cfg.pick(0.6, 0.85)], 1.9, 1.9, 0.12), 0.0));
    let brow = Plane(c.p(0.0, 0.0, 0.0), c.dir(0.0, 0.0, -1.0));
    o.push(add(Inter(c.ell([0.0, 0.0, 0.2], ridge), brow, 0.0), 0.04));
    if !cfg.fdm {
        for a in arange(0.0, 360.0, 36.0) {
            let (s, k) = (a + 18.0).to_radians().sin_cos();
            o.push(add(c.sphere([1.9 * k, 1.9 * s, 0.24], 0.22), 0.02));
        }
    }

    // sleeves, and the hands folded on the end of the beard
    for (s, z) in [(-1.0, 4.35), (1.0, 5.2)] {
        o.push(add(Displace(k.cone([2.6 * s, -0.7, 5.6], [1.75 * s, -2.1, z], 0.95, 0.8), folds.clone(), 0.3), 0.15));
        o.push(add(Ring(k.p(1.65 * s, -2.2, z), k.dir(-0.75 * s, -0.65, 0.0), 0.6, 0.32), 0.06));
        o.push(add(k.ell([0.95 * s, -2.65, z], [0.8, 0.45, 0.68]), 0.1));
        let (n, r) = cfg.choose((4, 0.3), (2, 0.5));
        for i in 0..n {
            let f = (f64::from(i) - 0.5 * f64::from(n - 1)) * cfg.pick(0.4, 0.75);
            o.push(add(k.vine(&[[0.7 * s, -2.75, z + f], [0.1 * s, -2.95, z + 0.95 * f], [-0.5 * s, -2.7, z + 0.85 * f]], &[r; 3]), 0.03));
        }
    }
    o
}

// ---------------------------------------------------------------- foxes

/// Head of a fox in its own frame: middle of the skull, which has a radius of about 1; the snout points toward -Y.
fn fox_head(cfg: &Cfg, h: &Local) -> Vec<Op> {
    let mm = |r: f64| r / h.s; // a length that does not shrink with the head
    let ear = mm(cfg.pick(0.32, 0.5));
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [1.0, 0.95, 0.85]), 0.15),
        add(h.cone([0.0, -0.55, -0.14], [0.0, -1.55, -0.4], 0.55, mm(cfg.pick(0.33, 0.5))), 0.2),
        add(h.sphere([0.0, -1.78, -0.28], mm(cfg.pick(0.32, 0.5))), 0.04),
    ];
    for s in [-1.0, 1.0] {
        // ruff of the cheek
        o.push(add(h.ell_r([0.78 * s, -0.12, -0.32], [0.38, 0.52, 0.55], rot(0.0, 0.0, 30.0 * s)), 0.1));
        let (root, end) = ([0.58 * s, 0.2, 0.5], [0.9 * s, 0.32, 1.65]);
        o.push(add(h.cone(root, end, 0.52, ear), 0.08));
        o.push(add(h.sphere([0.44 * s, -0.76, 0.24], mm(cfg.pick(0.19, 0.28))), 0.02));
        if !cfg.fdm {
            o.push(sub(h.cone([0.64 * s, -0.3, 0.62], [0.85 * s, -0.04, 1.35], 0.24, 0.1), 0.04));
        }
    }
    o
}

/// Body of a fox that sits: trunk, bib, haunches, hind paws, and the brush along `tail`.
fn sitting(cfg: &Cfg, k: &Local, tail: &[[f64; 3]; 5]) -> Vec<Op> {
    let mm = |r: f64| r / k.s;
    let trunk = [[0.0, 1.2, 1.1], [0.0, 0.7, 2.3], [0.0, -0.1, 3.6], [0.0, -0.4, 4.5]];
    let mut o = vec![
        add(k.vine(&trunk, &[1.35, 1.22, 0.92, 0.75]), 0.0),
        add(k.ell([0.0, -0.45, 2.8], [0.78, 0.7, 1.1]), 0.3),
        add(k.vine(tail, &[0.5, 0.75, 0.9, 0.78, mm(cfg.pick(0.32, 0.5))]), 0.12),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([0.95 * s, 0.75, 1.05], [0.65, 1.2, 1.05]), 0.15));
        o.push(add(k.ell([1.0 * s, -0.3, 0.3], [mm(0.45).max(0.42), 0.85, 0.4]), 0.1));
    }
    o
}

/// Foreleg from the shoulder over the elbow to the paw, whose toes point along `toes`.
fn foreleg(cfg: &Cfg, k: &Local, [shoulder, elbow, paw]: [V3; 3], toes: V3) -> Vec<Op> {
    let thin = cfg.r_haft(0.4 * k.s);
    let t = toes.unit();
    let m = frame(t, UP);
    vec![
        add(Cone(shoulder, elbow, 0.55 * k.s, thin), 0.15),
        add(Cone(elbow, paw, thin, thin), 0.06),
        add(Ellipsoid(paw + t * 0.2, v(0.52, 0.42, 0.62) * k.s.max(0.95), m), 0.06),
    ]
}

/// The vixen on the log: one paw turns the guard of the sword, her eyes are on the sleeper.
fn vixen(cfg: &Cfg) -> Vec<Op> {
    let k = vixen_frame();
    // the brush lies along the log and hangs over its front end
    let mut o = sitting(cfg, &k, &[[0.3, 1.9, 0.7], [1.5, 1.5, 0.75], [2.6, 0.6, 0.7], [3.5, 0.0, 0.1], [3.9, -0.3, -0.9]]);
    o.extend(foreleg(cfg, &k, [k.p(-0.5, -0.5, 2.5), k.p(-0.5, -0.8, 1.4), k.p(-0.48, -0.95, 0.35)], k.dir(0.0, -1.0, -0.1)));
    let paw = CRANK + v(0.3, 0.15, 0.1);
    o.extend(foreleg(cfg, &k, [k.p(0.5, -0.45, 2.9), v(7.25, 0.95, 6.3), paw], v(-0.7, -0.5, 0.2)));
    let h = Local::new(k.p(0.0, -0.6, 4.85), rot(4.0, 0.0, -96.0), 1.12);
    o.extend(fox_head(cfg, &h));
    o
}

/// The cub that has brought a plate and looks up at the goose.
fn waiting_cub(cfg: &Cfg) -> Vec<Op> {
    let k = facing(v(6.8, -8.0, PH + 0.05), -104.0, 0.74);
    // the brush comes round on the side of the viewer
    let mut o = sitting(cfg, &k, &[[0.3, 2.0, 0.7], [1.5, 1.8, 0.75], [2.3, 0.5, 0.85], [2.1, -0.9, 0.8], [1.3, -1.8, 0.65]]);
    for s in [-0.8, 0.8] {
        o.extend(foreleg(cfg, &k, [k.p(s, -0.5, 2.5), k.p(s, -0.85, 1.4), k.p(s, -1.0, 0.4)], k.dir(0.0, -1.0, -0.1)));
    }
    let h = Local::new(k.p(0.0, -0.55, 4.8), rot(-20.0, 0.0, -108.0), 0.95);
    o.extend(fox_head(cfg, &h));
    // tin plate, its rim between the jaws
    let half = cfg.pick(0.32, 0.5) / h.s;
    let c = [0.0, -3.0, -0.48];
    o.push(add(h.disc([c[0], c[1], c[2] - half], [c[0], c[1], c[2] + half], 1.55, 1.75, 0.06), 0.02));
    o.push(sub(h.disc([c[0], c[1], c[2] + half - 0.22], [c[0], c[1], c[2] + 1.5], 1.2, 1.35, 0.05), 0.03));
    o
}

/// The cub that did not wait: head first in the pot that has tipped over, hind legs and brush in the air.
fn cub_in_pot(cfg: &Cfg) -> Vec<Op> {
    // -Y of this frame points out of the mouth of the pot
    let k = facing(v(-4.6, -7.7, PH), 70.0, 1.0);
    let z = 2.15;
    let mut o = vec![
        add(k.disc([0.0, 1.9, z], [0.0, -1.3, z], 1.85, 2.15, 0.6), 0.0),
        add(Ring(k.p(0.0, -1.4, z), k.dir(0.0, 1.0, 0.0), 1.95, cfg.pick(0.38, 0.5)), 0.08),
        // on FDM the cub fills the mouth, so that no thin wall is left
        sub(k.disc([0.0, -0.3, z], [0.0, -3.0, z], cfg.pick(1.6, 1.1), cfg.pick(1.6, 1.1), 0.1), 0.05),
    ];
    // the three feet of the pot, and an ear for the hook
    for a in [30.0_f64, 150.0, 270.0] {
        let (s, c) = a.to_radians().sin_cos();
        o.push(add(k.cone([1.35 * c, 1.5, z + 1.35 * s], [1.7 * c, 2.7, z + 1.7 * s], 0.6, 0.5), 0.12));
    }
    o.push(add(Ring(k.p(0.0, -0.9, z + 2.35), k.dir(1.0, 0.0, 0.0), 0.6, cfg.pick(0.32, 0.5)), 0.05));

    // rump out of the mouth, higher than the shoulders inside
    o.push(add(k.cone([0.0, 0.0, z - 0.2], [0.0, -2.9, z + 0.25], 1.15, 1.2), 0.0));
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([0.75 * s, -3.0, z - 0.2], [0.62, 0.85, 1.05]), 0.2));
        // one leg on the ground, the other one kicking
        let (hock, paw) = if s < 0.0 {
            ([-0.95, -4.0, 1.1], [-0.95, -3.5, 0.3])
        } else {
            ([1.05, -4.3, 1.9], [1.1, -5.3, 2.3])
        };
        let r = cfg.r_haft(0.45);
        o.push(add(k.cone([0.85 * s, -3.1, z - 0.5], hock, 0.62, r), 0.12));
        o.push(add(k.cone(hock, paw, r, r), 0.06));
        o.push(add(k.sphere(paw, 0.56), 0.08));
    }
    let brush = [[0.0, -3.6, z + 0.8], [-0.1, -4.3, z + 1.7], [-0.4, -4.4, z + 2.9], [-0.9, -3.9, z + 4.0], [-1.3, -3.3, z + 4.7]];
    o.push(add(k.vine(&brush, &[0.45, 0.62, 0.78, 0.62, cfg.pick(0.32, 0.5)]), 0.12));
    // what was left in the pot has run out under the cub
    let n = Noise3::new(1.2, 9);
    o.push(add(Displace(k.ell([0.3, -2.9, 0.1], [2.0, 2.3, 0.32]), move |p: V3| 0.12 * n.at(p), 0.2), 0.1));
    o
}

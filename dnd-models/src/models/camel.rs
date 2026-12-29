//! Camel (#1087), Large, 50 mm base: the last straw. A dromedary already carries a carpet, saddlebags, a treasure chest and
//! two sacks of grain; now a jerboa stands on its hump and holds one more straw over its head. The camel has turned round to
//! look at it. Two more jerboas wait by the straw heap with a straw each, and on the other side lie the bones of the camel
//! before, the straw still on its back. Coordinates count z from the top of the base; it faces -y, x > 0 is its left side.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::biped::strap;
use crate::kits::deer::grass;
use crate::kits::desert_folk::saddlebag;
use crate::kits::folk;
use crate::kits::loft::{self, lock, tube, Loft};
use crate::kits::place::Local;
use crate::kits::strips::rope;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Func, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const SEED: u64 = 10_872;
const DIAM: f64 = 50.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
/// Middle of the hump and its radii.
const HUMP: (V3, V3) = (v(0.0, 0.6, 20.0), v(2.7, 4.0, 3.8));
/// Origin of the head in the skull, and the way the face points: back past the left shoulder.
const SKULL: V3 = v(2.9, -12.3, 26.0);
const FACE: V3 = v(0.72, 0.62, 0.08);
/// Middle of the carpet on the left side, its radius and half length.
const CARPET: (V3, f64, f64) = (v(5.1, 0.6, 17.5), 1.9, 6.6);
/// Middle of the chest on the right side (without its lid) and its half sizes.
const CHEST: (V3, V3) = (v(-4.2, 0.5, 18.5), v(1.75, 3.2, 1.45));
/// Middle of the straw heap, and of the bones.
const HEAP: V3 = v(14.0, 8.5, 0.0);
const BONES: V3 = v(-14.8, 3.6, 0.0);

/// The head's frame: the face looks along local -y, x > 0 is the camel's left.
fn head_frame() -> Local {
    let y = -FACE.unit();
    let x = y.cross(UP).unit();
    Local::new(SKULL, M3([x, y, x.cross(y)]), 1.15)
}

/// A straw from a to b.
fn straw(cfg: &Cfg, a: V3, b: V3) -> Cone {
    let r = cfg.pick(0.38, 0.55);
    Cone(a, b, r, r)
}

/// Trunk, hump and legs, all four feet set apart under the weight.
fn trunk(f: &mut Field) {
    let rows = [
        (v(0.0, -7.4, 15.6), 2.5, 2.7, 3.4),
        (v(0.0, -4.4, 15.9), 3.5, 3.2, 4.7),
        (v(0.0, 0.0, 16.2), 3.9, 3.4, 4.4),
        (v(0.0, 4.0, 16.4), 3.5, 3.1, 3.3),
        (v(0.0, 7.4, 16.2), 2.7, 2.6, 2.6),
    ];
    f.add(Loft::new(&rows, UP, 24), 0.0);
    f.add(Ellipsoid(HUMP.0, HUMP.1, M3::ID), 1.6);
    f.add(Ellipsoid(v(0.0, -4.4, 11.0), v(1.3, 1.7, 0.9), M3::ID), 0.5); // pad under the breastbone
    let foot = |f: &mut Field, fetlock: V3| {
        // a broad soft pad with two toes, a nail on each
        let c = v(fetlock[0], fetlock[1] - 0.7, 0.85);
        f.add(Ellipsoid(c, v(1.5, 1.9, 0.85), M3::ID), 0.5);
        for s in SIDES {
            f.add(Ellipsoid(c + v(0.72 * s, -1.25, -0.05), v(0.75, 0.95, 0.68), M3::ID), 0.25);
            f.add(Ellipsoid(c + v(0.74 * s, -2.05, 0.05), v(0.42, 0.42, 0.4), M3::ID), 0.05);
        }
        f.sub(Cone(c + v(0.0, -2.5, 0.0), c + v(0.0, -1.0, 0.8), 0.2, 0.14), 0.12);
    };
    for s in SIDES {
        // foreleg: shoulder blade, forearm, callused knee, cannon
        f.add(Ellipsoid(v(2.4 * s, -5.2, 14.9), v(1.6, 2.4, 3.8), rot(-12.0, 0.0, 0.0)), 1.0);
        let (elbow, knee, fetlock) = (v(2.7 * s, -4.7, 11.8), v(3.0 * s, -5.7, 6.4), v(3.3 * s, -5.4, 1.7));
        f.add(Cone(elbow, knee, 1.4, 0.88), 0.7);
        f.add(Ellipsoid(knee + v(0.0, -0.15, 0.0), v(1.05, 1.1, 1.15), M3::ID), 0.25);
        f.add(Cone(knee, fetlock, 0.8, 0.72), 0.3);
        f.add(Sphere(fetlock, 0.9), 0.3);
        foot(f, fetlock);
        // hind leg: thigh, stifle, hock
        f.add(Ellipsoid(v(2.3 * s, 6.2, 13.9), v(1.6, 2.6, 3.9), rot(14.0, 0.0, 0.0)), 1.0);
        let (stifle, hock, fetlock) = (v(2.7 * s, 5.0, 11.2), v(3.0 * s, 8.3, 6.8), v(3.3 * s, 7.6, 1.7));
        f.add(Cone(stifle, hock, 1.55, 0.88), 0.7);
        f.add(Ellipsoid(hock + v(0.0, 0.2, 0.0), v(0.98, 1.1, 1.1), M3::ID), 0.25);
        f.add(Cone(hock, fetlock, 0.8, 0.72), 0.3);
        f.add(Sphere(fetlock, 0.9), 0.3);
        foot(f, fetlock);
    }
}

/// The neck: down out of the breast, up again, and round to the left.
fn neck() -> Loft {
    let rows = [
        (v(0.0, -6.6, 15.7), 2.5, 2.7, 3.0),
        (v(0.0, -9.8, 14.6), 2.05, 2.2, 2.4),
        (v(0.2, -12.7, 15.9), 1.8, 1.9, 2.05),
        (v(0.7, -14.3, 19.2), 1.55, 1.6, 1.75),
        (v(1.6, -14.0, 22.8), 1.4, 1.45, 1.5),
        (v(2.7, -12.6, 25.6), 1.3, 1.3, 1.35),
    ];
    Loft::new(&rows, v(0.0, 1.0, 1.0), 30)
}

/// Long face, heavy lids, small ears, and a lower lip that hangs.
fn head(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let k = head_frame();
    let slit = cfg.pick(0.14, 0.2);
    f.apply_ops(&[
        add(k.ell([0.0, 0.1, 0.1], [1.35, 1.7, 1.35]), 0.7),
        add(k.ell([0.0, -1.3, -0.5], [1.2, 1.6, 1.25]), 0.6), // cheeks
        add(k.cone([0.0, -1.0, 0.1], [0.0, -4.4, -0.35], 1.05, 0.82), 0.5),
        add(k.cone([0.0, -1.0, -1.05], [0.0, -4.3, -1.3], 0.8, 0.58), 0.4),
        add(k.ell([0.0, -5.0, -0.35], [0.97, 0.95, 0.8]), 0.4), // the full upper lip
        add(k.ell([0.0, -4.9, -1.6], [0.66, 0.8, 0.5]), 0.2),
        sub(k.vine(&[[-1.05, -3.7, -1.0], [-0.72, -5.4, -1.12], [0.0, -6.1, -1.15], [0.72, -5.4, -1.12], [1.05, -3.7, -1.0]], &[slit; 5]), 0.05),
        sub(k.vine(&[[0.0, -6.0, -0.25], [0.0, -6.0, -0.65], [0.0, -5.85, -1.15]], &[slit; 3]), 0.05), // it is split
    ]);
    for x in SIDES {
        f.sub(k.vine(&[[0.3 * x, -5.75, 0.0], [0.58 * x, -5.4, 0.2], [0.75 * x, -4.95, 0.12]], &[cfg.pick(0.15, 0.2); 3]), 0.05); // nostril
        f.add(k.ell([0.95 * x, -0.95, 0.65], [0.5, 0.8, 0.5]), 0.25); // brow
        let out = k.dir(x, -0.25, 0.22).unit();
        if let Some(p) = f.surface_point(k.p(0.0, -1.1, 0.3), out, 3.5) {
            let fwd = k.dir(0.0, -1.0, 0.0).perp(out).unit();
            let above = k.dir(0.0, 0.0, 1.0).perp(out).perp(fwd).unit();
            let m = M3([above.cross(out), above, out]);
            f.sub(Ellipsoid(p, v(0.8, 0.56, 0.3), m), 0.12);
            f.add(Sphere(p - out * 0.2, 0.52), 0.03);
            f.add(Ellipsoid(p + above * 0.36 - out * 0.05, v(0.9, 0.36, 0.55), m), 0.06); // the lid
            if !cfg.fdm {
                f.sub(Sphere(p + out * 0.33 - above * 0.12 - fwd * 0.12, 0.15), 0.02);
                for i in 0..4 {
                    let a = p + above * 0.22 + fwd * (0.55 - 0.36 * f64::from(i)) + out * 0.4;
                    f.add(Cone(a, a + out * 0.32 - above * 0.18, 0.2, 0.15), 0.05); // lashes
                }
            }
        }
        let (root, way) = (k.p(1.0 * x, 0.85, 0.85), k.dir(0.75 * x, 0.35, 0.8).unit());
        let front = k.dir(0.3 * x, -1.0, 0.0).perp(way).unit();
        let m = M3([front.cross(way), front, way]);
        f.add(Ellipsoid(root + way * 0.75, v(0.62, 0.48, 1.35), m), 0.2);
        f.sub(Ellipsoid(root + way * 0.95 + front * 0.48, v(0.32, 0.3, 0.8), m), 0.06);
    }
    for (x, y) in [(-0.55, 0.3), (0.0, -0.1), (0.5, 0.35), (0.0, 0.9)] {
        let d = k.dir(0.5 * x, -0.3 + 0.7 * y, 0.9);
        f.add(lock(cfg, k.p(x, y, 1.05), d, rng.uniform(1.4, 1.8), 0.55, k.dir(1.0, 0.0, 0.0), k.dir(x, 0.6, -0.2), 0.42, 0.03), 0.15);
    }
}

/// Shaggy throat, wool on the crown of the hump, tail, short coat.
fn wool(cfg: &Cfg, f: &mut Field, neck: &Loft, rng: &mut Rng) {
    if !cfg.fdm {
        let hair = Noise3::new(0.6, SEED);
        f.ripple(0.3, |p| 0.06 * hair.at(v(p[0] * 1.4, p[1] * 0.9, p[2] * 0.6)));
    }
    let n = cfg.choose(11, 7);
    for i in 0..n {
        let t = 0.26 + 0.6 * f64::from(i) / f64::from(n - 1);
        let q = neck.station(t);
        for (j, x) in cfg.choose(vec![-0.62, 0.0, 0.62], vec![-0.45, 0.45]).into_iter().enumerate() {
            let p = q.c - q.u * (q.r[2] * (1.0 - 0.3 * x * x) - 0.35) + q.s * (x * q.r[0]);
            let len = rng.uniform(1.7, 2.2) + if j == 1 { 0.3 } else { 0.0 };
            f.add(lock(cfg, p, -q.u * 0.75 - UP * 0.7 + q.s * (0.3 * x), len, 0.6, q.s, -UP, 0.45, 0.04), 0.15);
        }
    }
    // round the crown of the hump, falling outward
    let (c, r) = HUMP;
    let n = cfg.choose(12, 8);
    for i in 0..n {
        let a = TAU * (f64::from(i) + rng.uniform(-0.2, 0.2)) / f64::from(n);
        let (s, co) = a.sin_cos();
        let p = c + v(0.62 * r[0] * s, 0.62 * r[1] * co, 0.74 * r[2]);
        f.add(lock(cfg, p, v(s, 0.8 * co, 0.15), rng.uniform(1.5, 1.9), 0.6, v(co, -s, 0.0), v(0.5 * s, 0.5 * co, -1.0), 0.45, 0.04), 0.15);
    }
    // tail against the left thigh
    let bone = [v(0.0, 8.0, 17.4), v(0.1, 9.6, 16.6), v(0.6, 9.8, 13.9), v(1.5, 9.0, 11.6)];
    f.add(tube(cfg, &bone, &[0.8, 0.68, 0.55, 0.55]), 0.25);
    for (x, len) in [(-0.35, 2.6), (0.05, 3.3), (0.45, 2.8)] {
        f.add(lock(cfg, v(1.45 + 0.5 * x, 9.05, 12.2), v(0.25 + 0.4 * x, -0.1, -1.0), len, 0.62, v(1.0, 0.2, 0.0), v(0.3, -0.25, -1.0), 0.5, 0.05), 0.15);
    }
}

/// Halter with a tassel, a collar with a bell, and the breeching of the saddle.
fn tack(cfg: &Cfg, f: &mut Field, neck: &Loft) {
    let k = head_frame();
    let around = |f: &Field, y: f64, z: f64, a: f64| {
        let d = k.dir(a.to_radians().sin(), 0.0, a.to_radians().cos());
        f.surface_point(k.p(0.0, y, z), d, 2.6).map(|p| (p, d))
    };
    let nose: Vec<_> = linspace(0.0, 342.0, 20).filter_map(|a| around(f, -3.4, -0.4, a)).collect();
    strap(cfg, f, &nose, 0.7, 0.45, 0.05, true, 0, 0.0);
    for x in SIDES {
        // below the eye to the back of the cheek
        let cheek: Vec<_> = linspace(0.0, 1.0, 8).filter_map(|t| around(f, -3.4 + 3.7 * t, -0.4, x * (98.0 + 6.0 * (PI * t).sin()))).collect();
        strap(cfg, f, &cheek, 0.7, 0.45, 0.05, false, 0, 0.0);
        if let Some((p, d)) = around(f, -3.4, -0.4, 98.0 * x) {
            f.add(Ring(p + d * 0.2, d, 0.55, cfg.pick(0.3, 0.5)), 0.04);
        }
    }
    if let Some((p, _)) = around(f, -3.4, -0.4, 180.0) {
        f.add(Sphere(p - UP * 0.35, 0.6), 0.08);
        f.add(Cone(p - UP * 0.4, p - UP * 2.0, cfg.pick(0.36, 0.5), 0.62), 0.05);
    }
    let q = neck.station(0.72);
    let collar: Vec<_> = linspace(0.0, 345.0, 24)
        .filter_map(|a| {
            let (s, c) = a.to_radians().sin_cos();
            let d = (q.s * s + q.u * c).unit();
            f.surface_point(q.c, d, 4.0).map(|p| (p, d))
        })
        .collect();
    strap(cfg, f, &collar, 0.95, 0.55, 0.06, true, 0, 0.0);
    if let Some(p) = f.surface_point(q.c, -q.u, 4.0) {
        // the bell hangs clear of the shag of the throat
        let b = p - q.u * 0.7;
        f.add(Sphere(b, 0.55), 0.08);
        f.add(Cone(b - UP * 0.4, b - UP * 1.9, 0.62, 1.05), 0.05);
        f.add(Ring(b - UP * 2.0, UP, 0.88, cfg.pick(0.3, 0.45)), 0.04);
        f.add(Sphere(b - UP * 2.35, 0.55), 0.04);
    }
    let breech: Vec<_> = linspace(80.0, 280.0, 27)
        .filter_map(|a| {
            let d = v(a.to_radians().sin(), -a.to_radians().cos(), 0.0);
            f.surface_point(v(0.0, 4.4, 15.0), d, 8.0).map(|p| (p, d))
        })
        .collect();
    strap(cfg, f, &breech, 0.9, 0.5, 0.06, false, 0, 0.0);
}

/// Blanket, carpet and saddlebags on the left, chest and sacks on the right, and two ropes over it all.
fn load(cfg: &Cfg, f: &mut Field) {
    // the blanket is the trunk itself, 0.45 mm thicker, with woven stripes; the hump comes through it
    let stripes = cfg.pick(0.13, 0.0);
    f.map_box(v(-6.5, -4.5, 11.6), v(6.5, 5.4, 22.0), |p, d| {
        let edge = |a: f64| (a / 0.2).clamp(0.0, 1.0);
        let t = edge(p[1] + 4.3) * edge(5.2 - p[1]) * edge(p[2] - 11.9) * edge(21.7 - p[2]);
        let near = (p[1] + 3.6).abs().min((p[1] - 4.5).abs()).min((p[2] - 21.0).abs());
        d - t * (0.45 - stripes * (1.0 - near / 0.2).max(0.0))
    });
    let (c, r, half) = CARPET;
    let (spiral, weave) = (cfg.pick(0.3, 0.2), cfg.pick(0.12, 0.0));
    let carpet = move |p: V3| {
        let q = p - c;
        let (rr, a) = (q[0].hypot(q[2]), q[2].atan2(q[0]));
        let turn = (rr / 0.7 - a / TAU).rem_euclid(1.0);
        let groove = if rr < r - 0.25 { spiral * (1.0 - (turn - 0.5).abs() / 0.24).max(0.0) } else { 0.0 };
        // lozenges in the middle, a border at each end
        let line = |x: f64| (1.0 - (x.sin().abs() / 0.3)).max(0.0);
        let m = q[1].abs();
        let pattern = if m < half - 1.5 { line(3.0 * a + 1.3 * q[1]).max(line(3.0 * a - 1.3 * q[1])) } else { line((m - half + 1.5) * PI / 0.75) };
        (rr - r + weave * pattern).max(m - half + groove) * 0.75
    };
    let e = v(r + 0.1, half + 0.1, r + 0.1);
    f.add(Func(carpet, c - e, c + e), 0.08);
    for y in [-2.4, 3.2] {
        f.apply_ops(&saddlebag(cfg, &folk::Local(v(4.2, y, 10.7), rot(0.0, 0.0, 90.0), 1.0), 2.35, 5.6, false));
    }

    // sacks of grain, tied at the front end and the back end
    for (y, s) in [(-2.4, -1.0), (3.4, 1.0)] {
        let m = rot(8.0 * s, 0.0, 0.0);
        f.add(Ellipsoid(v(-4.7, y, 14.4), v(2.1, 2.75, 3.1), m), 0.15);
        let tie = v(-4.9, y + 2.55 * s, 15.6);
        let d = v(-0.1, s, 0.45).unit();
        f.add(Cone(tie - d * 0.9, tie + d * 0.3, 1.1, 0.62), 0.3);
        f.add(Ring(tie + d * 0.3, d, 0.66, cfg.pick(0.32, 0.45)), 0.05);
        f.add(Cone(tie + d * 0.3, tie + d * 1.4, 0.6, 1.0), 0.1);
        if !cfg.fdm {
            for a in [-0.8, 0.0, 0.8] {
                let x = v(-7.0, y + 1.5 * a, 14.4);
                f.sub(tube(cfg, &[x + UP * 2.1 + v(0.7, 0.0, 0.0), x + UP * 0.6, x - UP * 1.3], &[0.1, 0.14, 0.1]), 0.1); // creases
            }
        }
    }
    // chest with a rounded lid, iron bands and a lock
    let (c, e) = CHEST;
    f.add(Cuboid(c, e, 0.15, M3::ID), 0.05);
    let lid = c + UP * e[2];
    let vault = move |p: V3| {
        let q = p - lid;
        let arch = (q[0] / e[0]).hypot(q[2] / 1.35) - 1.0;
        (arch * 1.35).max(q[1].abs() - e[1]).max(-q[2] - 0.3) * 0.75
    };
    f.add(Func(vault, lid - v(e[0] + 0.1, e[1] + 0.1, 0.4), lid + v(e[0] + 0.1, e[1] + 0.1, 1.5)), 0.03);
    let seam = cfg.pick(0.13, 0.18);
    for (a, b) in [(v(-1.0, -1.0, 0.0), v(-1.0, 1.0, 0.0)), (v(-1.0, -1.0, 0.0), v(1.0, -1.0, 0.0)), (v(-1.0, 1.0, 0.0), v(1.0, 1.0, 0.0))] {
        let at = |q: V3| lid + v(q[0] * e[0], q[1] * e[1], 0.0);
        f.sub(Cone(at(a), at(b), seam, seam), 0.03);
    }
    let iron = cfg.pick(0.32, 0.5);
    for y in [-2.5, 2.5] {
        let mut hoop = vec![c + v(-e[0], y, -e[2] + 0.3)];
        hoop.extend(linspace(0.0, 150.0, 10).map(|a: f64| lid + v(-e[0] * a.to_radians().cos(), y, 1.35 * a.to_radians().sin())));
        hoop.windows(2).for_each(|w| f.add(Cone(w[0], w[1], iron, iron), 0.03));
    }
    let front = lid + v(-e[0], 0.0, -0.35);
    f.add(Cuboid(front, v(0.4, 0.75, 0.8), 0.15, M3::ID), 0.04);
    f.sub(Sphere(front + v(-0.42, 0.0, 0.0), cfg.pick(0.2, 0.25)), 0.03);

    // each rope lies on the outermost points of its section, taut between them
    let t = 0.42;
    for y in [-1.5, 2.7] {
        let mid = v(0.0, y, 16.0);
        let hit = |a: f64| f.surface_point(mid, v(a.to_radians().sin(), 0.0, a.to_radians().cos()), 11.0);
        let mut line: Vec<V3> = Vec::new();
        for p in linspace(-110.0, 110.0, 89).filter_map(hit) {
            let turns_out = |a: V3, b: V3| (b[0] - a[0]) * (p[2] - b[2]) - (b[2] - a[2]) * (p[0] - b[0]) >= 0.0;
            while line.len() > 1 && turns_out(line[line.len() - 2], line[line.len() - 1]) {
                line.pop();
            }
            line.push(p);
        }
        // the ends go in under the load
        if let (Some(&a), Some(&b)) = (line.first(), line.last()) {
            line.insert(0, a.lerp(mid, 0.2));
            line.push(b.lerp(mid, 0.2));
            rope(cfg, f, &line, t);
        }
    }
}

/// What a jerboa does with its straw.
#[derive(Clone, Copy, PartialEq)]
enum Carry {
    /// Held up over the head with both hands.
    Aloft,
    /// Stood on the ground like a pike.
    Pike,
    /// Over the shoulder.
    Shoulder,
}

/// A jerboa on its hind legs at k (between its feet), looking along local -y.
fn jerboa(cfg: &Cfg, f: &mut Field, k: &Local, carry: Carry) {
    f.apply_ops(&[
        add(k.ell([0.0, 0.2, 1.9], [1.15, 1.2, 1.55]), 0.1),
        add(k.sphere([0.0, -0.35, 3.95], 1.1), 0.3),
        add(k.cone([0.0, -1.0, 3.75], [0.0, -1.75, 3.5], 0.6, 0.36), 0.25),
        add(k.sphere([0.0, -2.0, 3.55], 0.28), 0.04),
    ]);
    for x in SIDES {
        f.add(k.ell_r([0.75 * x, 0.2, 5.7], [0.58, 0.46, 1.4], rot(-8.0, 14.0 * x, 0.0)), 0.12);
        f.sub(k.ell_r([0.8 * x, -0.26, 5.8], [0.3, 0.24, 0.95], rot(-8.0, 14.0 * x, 0.0)), 0.05);
        f.add(k.sphere([0.78 * x, -0.98, 4.15], 0.36), 0.04);
        f.add(k.ell_r([0.95 * x, 0.15, 1.2], [0.62, 1.1, 0.95], rot(-20.0, 0.0, 0.0)), 0.12);
        f.add(k.cone([0.95 * x, 0.6, 0.35], [0.95 * x, -1.9, 0.3], 0.44, 0.4), 0.1); // the long hind foot
    }
    let tail = [k.p(0.0, 1.0, 0.9), k.p(0.1, 2.3, 0.55), k.p(0.4, 3.4, 1.1), k.p(0.6, 4.0, 2.4)];
    f.add(tube(cfg, &tail, &[0.42, 0.38, 0.36, 0.38]), 0.12);
    f.add(k.ell_r([0.65, 4.15, 3.1], [0.5, 0.45, 1.05], rot(-12.0, 5.0, 0.0)), 0.1);
    // shoulders to hands, and the straw through them
    let (hands, a, b) = match carry {
        Carry::Aloft => ([[-1.5, -1.45, 5.5], [1.5, -1.45, 5.5]], [-4.3, -1.55, 5.75], [4.5, -1.35, 5.95]),
        Carry::Pike => ([[-0.5, -2.1, 2.6], [1.45, -1.5, 2.1]], [1.35, -1.95, 0.0], [1.35, -1.95, 9.2]),
        Carry::Shoulder => ([[-1.15, -1.7, 2.6], [-0.4, -1.75, 2.4]], [-1.0, -3.0, 2.1], [-1.75, 5.2, 4.7]),
    };
    // a pike is reached across the chest
    let hands = if carry == Carry::Pike { [[1.05, -1.9, 3.0], hands[1]] } else { hands };
    for (x, h) in SIDES.into_iter().zip(hands) {
        let s = [0.85 * x, -0.45, 2.9];
        let e = [0.5 * (s[0] + h[0]) + 0.35 * x, 0.5 * (s[1] + h[1]) - 0.15, 0.5 * (s[2] + h[2]) - 0.2];
        let r = cfg.r_feature(0.33);
        f.add(tube(cfg, &[k.at(V3(s)), k.at(V3(e)), k.at(V3(h))], &[r * 1.2, r, r]), 0.1);
        f.add(k.sphere(h, 0.48), 0.06);
    }
    f.add(straw(cfg, k.at(V3(a)), k.at(V3(b))), 0.04);
}

/// The straw heap: a mound with straws lying down its slope.
fn heap(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let (r, h) = (4.4, 3.4);
    f.add(Ellipsoid(HEAP - UP * 0.4, v(r, r, h), M3::ID), 0.3);
    for i in 0..cfg.choose(46, 26) {
        let a = 2.4 * f64::from(i) + rng.uniform(-0.3, 0.3);
        let t = rng.uniform(0.15, 0.95);
        let o = v(a.cos(), a.sin(), 0.0);
        let p = HEAP + o * (r * t) + UP * (h * (1.0 - t * t).sqrt() - 0.35);
        let n = v(o[0] * t / r, o[1] * t / r, (1.0 - t * t).sqrt() / h).unit();
        let twist = rng.uniform(-1.1, 1.1);
        let d = (v(-o[1], o[0], 0.0) * f64::sin(twist) + o * f64::cos(twist)).perp(n).unit();
        let l = rng.uniform(1.3, 2.3);
        // the lower end does not go below the sand
        let (a, b) = (p - d * l, p + d * l);
        f.add(straw(cfg, a.with_z(a[2].max(0.4)), b.with_z(b[2].max(0.4))), 0.05);
    }
}

/// The camel before: spine, ribs and skull half in the sand, its straw across the back.
fn bones(cfg: &Cfg, f: &mut Field) {
    let at = |x: f64, y: f64, z: f64| BONES + v(x, y, z);
    let r = cfg.pick(0.45, 0.6);
    let ridge = |y: f64| 3.3 - 0.035 * (y + 0.5) * (y + 0.5);
    let spine: Vec<V3> = linspace(-5.2, 6.6, 9).map(|y| at(0.0, y, ridge(y))).collect();
    f.add(loft::cord(&spine, &[0.62; 9]), 0.05);
    for y in linspace(-5.0, 6.4, 11) {
        f.add(Ellipsoid(at(0.0, y, ridge(y) + 0.1), v(0.85, 0.42, 0.9), M3::ID), 0.12);
    }
    for (i, y) in linspace(-4.0, 4.6, 6).enumerate() {
        let w = [2.5, 2.9, 3.1, 3.0, 2.7, 2.3][i];
        let z = ridge(y);
        for x in SIDES {
            let rib = [at(0.0, y, z), at(0.62 * w * x, y + 0.15, z + 0.05), at(w * x, y + 0.5, 0.5 * z), at(0.88 * w * x, y + 0.8, -0.4)];
            f.add(tube(cfg, &rib, &[r * 1.15, r * 1.1, r, r]), 0.12);
        }
    }
    // the neck goes down into the sand and comes up at the skull
    let k = Local::new(at(1.6, -10.0, 1.35), rot(0.0, 0.0, 28.0) * rot(6.0, 10.0, 0.0), 0.95);
    f.add(tube(cfg, &[at(0.0, -5.0, ridge(-5.0)), at(0.4, -7.0, 1.2), at(1.0, -8.6, 0.7), k.p(0.0, 0.8, 0.0)], &[0.62, 0.62, 0.6, 0.7]), 0.12);
    f.apply_ops(&[
        add(k.ell([0.0, 0.0, 0.1], [1.4, 1.6, 1.25]), 0.2),
        add(k.cone([0.0, -1.0, -0.1], [0.0, -4.6, -0.5], 1.0, 0.68), 0.35),
        add(k.cone([0.0, -0.8, -0.9], [0.0, -4.2, -1.1], 0.8, 0.6), 0.3),
        sub(k.ell([0.0, -4.9, 0.1], [0.4, 0.75, 0.42]), 0.08), // nose
    ]);
    for x in SIDES {
        f.sub(k.ell([1.2 * x, -1.15, 0.45], [0.55, 0.6, 0.5]), 0.08);
        f.sub(k.vine(&[[1.0 * x, -1.9, -0.75], [0.85 * x, -3.4, -0.85], [0.68 * x, -4.9, -0.9]], &[cfg.pick(0.13, 0.2); 3]), 0.04);
    }
    // its middle rests on the ridge of the spine
    f.add(straw(cfg, at(-3.9, 0.2, ridge(1.0) + 1.0), at(3.1, 1.6, ridge(1.0) + 0.55)), 0.08);
}

/// Sand in wind ripples with footprints, stones and dry grass.
fn ground(cfg: &Cfg, g: &mut Field, r_top: f64, rng: &mut Rng) {
    let (n1, n2) = (Noise2::new(6.0, SEED), Noise2::new(0.8, SEED + 1));
    // the camel's own track, coming from behind
    let prints = [(3.0, 14.2), (-3.2, 17.6), (3.4, 20.6), (-2.6, 12.0)];
    let fine = cfg.pick(0.05, 0.0);
    loft::ground(g, r_top, |x, y| {
        let print = |&(a, b): &(f64, f64)| -0.3 * (-(((x - a) / 1.3).powi(2) + ((y - b) / 1.7).powi(2)).powi(2)).exp();
        let wave = 0.16 * (2.3 * (0.35 * x + 0.93 * y) + 1.6 * n1.at(x, y)).sin();
        0.55 + 0.25 * n1.at(y, x) + wave + fine * n2.at(x, y) + prints.iter().map(print).sum::<f64>()
    });
    for (x, y, r) in [(8.4, -17.4, 1.5), (10.6, -16.4, 0.95), (-7.6, 16.8, 1.3), (-9.8, 17.4, 0.8), (-19.4, -6.6, 1.0), (20.2, -4.2, 1.1)] {
        let [a, b, c]: [f64; 3] = std::array::from_fn(|_| rng.uniform(-25.0, 25.0));
        g.add(Cuboid(v(x, y, 0.45), v(r, r * 0.85, r * 0.75), 0.3, rot(a, b, c)), 0.08);
    }
    for (x, y) in [(6.6, -18.6), (-6.0, 18.4), (-20.4, -4.6), (8.2, 18.2)] {
        g.apply_ops(&grass(cfg, v(x, y, 0.3), rng));
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(SEED);
    let (r, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r, -r, -0.6), v(r, r, 32.0), cfg.vox(0.12));
    let mut g = f.like();
    let neck = neck();
    trunk(&mut f);
    f.add(neck.clone(), 1.2);
    head(cfg, &mut f, &mut rng);
    tack(cfg, &mut f, &neck);
    load(cfg, &mut f);
    wool(cfg, &mut f, &neck, &mut rng);
    // one on the hump, looking at the camel's face; two in the queue
    jerboa(cfg, &mut f, &Local::new(v(0.0, 0.3, 23.3), rot(0.0, 0.0, 10.0), 0.85), Carry::Aloft);
    jerboa(cfg, &mut f, &Local::new(v(12.0, -1.2, 0.5), rot(0.0, 0.0, -62.0), 0.95), Carry::Shoulder);
    jerboa(cfg, &mut f, &Local::new(v(11.4, -9.2, 0.5), rot(0.0, 0.0, -75.0), 0.95), Carry::Pike);
    heap(cfg, &mut f, &mut rng);
    bones(cfg, &mut f);
    ground(cfg, &mut g, r_top, &mut rng);
    // between the ears, not the jerboa on the hump
    let top = head_frame().p(0.0, 0.1, 1.45)[2];
    figure(loft::finish(cfg, f, &g, DIAM)?, &[("top", top)])
}

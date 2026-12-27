//! Fishmonger (#1735), Medium NPC, 25 mm base: a broad fishwife bawling the price of the biggest fish of the morning,
//! held up by the tail over her slab. The cat has already sunk its teeth into the goods, and a crab has the cat's tail.
//! The slab stands in front of her right side; the octopus in the tub on her left tugs at her skirt.
use crate::bases::{base_dims, heightfield, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere};
use crate::{union, Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
/// Top of the slab above the base top.
const SLAB: f64 = 7.0;

fn stand() -> Local {
    Local(at(1.6, 2.4, 0.35), rot(0.0, 0.0, -18.0), 1.0)
}

/// Trunk: leans away from the weight of the fish.
fn trunk() -> Local {
    let b = stand();
    let m = b.1 * rot(-2.0, 5.0, -4.0);
    Local(b.p(0.0, 0.0, 11.0) - m * v(0.0, 0.0, 11.0), m, 1.0)
}

/// Frame of the slab: x along it (toward her left), -y toward the customers, z = 0 on its top.
fn slab() -> Local {
    Local(at(-4.66, -4.47, SLAB), rot(0.0, 0.0, -30.0), 1.0)
}

/// The fist round the tail, and the way the fish hangs from it.
fn hold() -> (V3, V3) {
    (at(-5.2, -2.7, 19.2), v(-0.05, 0.03, -1.0).unit())
}

/// Fish in its frame: x from the tail (0) to the snout (10), +y the belly, z across. `bend`: sag of the middle to +y.
fn fish(cfg: &Cfg, l: &Local, bend: f64, scales: bool) -> Vec<Op> {
    let m = *l;
    let s = m.2;
    let sag = move |x: f64| bend * (PI * (x / 10.0).clamp(0.0, 1.0)).sin();
    let least = cfg.pick(0.34, 0.52) / s;
    let deep = move |x: f64| least.max(interp(x, &[(-1.4, 0.62), (0.0, 0.5), (1.4, 0.6), (3.0, 1.15), (4.6, 1.62), (6.4, 1.8), (7.8, 1.6), (9.0, 1.1), (10.0, 0.5)]));
    let thick = move |x: f64| least.max(interp(x, &[(-1.4, 0.42), (1.4, 0.48), (3.0, 0.75), (4.6, 1.0), (6.6, 1.1), (8.0, 1.0), (9.0, 0.78), (10.0, 0.4)]));
    let relief = if scales && !cfg.fdm { 0.07 } else { 0.0 };
    let body = move |p: V3| {
        let q = m.1.inv(p - m.0) / s;
        let (x, y, z) = (q[0], q[1] - sag(q[0]), q[2]);
        let r = y.hypot(z);
        let edge = if r < 1e-6 { thick(x) } else { r / (y / deep(x)).hypot(z / thick(x)) };
        // scales: two sets of slanting lines that cross, faded out at the gills and the tail
        let fade = ((7.0 - x) / 0.5).clamp(0.0, 1.0) * ((x - 1.8) / 0.6).clamp(0.0, 1.0);
        let net = ((x + y) * 4.4).sin().abs().min(((x - y) * 4.4).sin().abs());
        let d = r - edge + relief * fade * (1.0 - net * 2.2).max(0.0);
        smax(smax(d * 0.8, x - 10.0, 0.5), -1.4 - x, 0.2) * s
    };
    let e = V3::splat(11.0 * s);
    let c = m.p(4.3, 0.0, 0.0);
    let mut o = vec![add(Func(body, c - e * 0.62, c + e * 0.62), 0.05)];
    // fins, as plates of a thickness that prints
    let t = cfg.pick(0.32, 0.55);
    let groove = cfg.pick(0.09, 0.05);
    let blunt = cfg.pick(0.5, 1.1);
    let tail = move |p: V3| {
        let q = m.1.inv(p - m.0) / s;
        let u = -1.0 - q[0]; // away from the body
        let w = least.max(0.45) + 0.78 * u.max(0.0);
        let notch = u - 1.75 - 0.5 * q[1].abs();
        // grooves between the rays
        let a = q[1] / w * 3.5;
        let ray = if s > 0.8 { groove * (1.0 - (a - a.round()).abs() / 0.3).max(0.0) * ((u - 0.3) / 0.4).clamp(0.0, 1.0) } else { 0.0 };
        smax(smax((q[1].abs() - w) * 0.75, notch * 0.8, blunt), -u, 0.1).max((q[2].abs() - t / s + ray) * 0.85) * s
    };
    let c = m.p(-2.5, 0.0, 0.0);
    o.push(add(Func(tail, c - V3::splat(3.4 * s), c + V3::splat(3.4 * s)), 0.08));
    let fin = |x: f64, y: f64, rx: f64, ry: f64, turn: f64| l.ell_r([x, y + sag(x), 0.0], [rx, ry, t / s], rot(0.0, 0.0, turn));
    let plain = cfg.fdm && s < 0.8; // too small for more than the tail and the eyes
    for (x, y, rx, ry, turn) in [(5.6, -1.75, 1.75, 0.95, 14.0), (2.6, -1.1, 0.7, 0.55, 25.0), (3.2, 1.3, 0.95, 0.7, -25.0), (6.0, 1.9, 0.9, 0.6, -30.0)] {
        if !plain {
            o.push(add(fin(x, y, rx, ry, turn), 0.08));
        }
    }
    for z in [-1.0, 1.0] {
        let b = sag(8.0);
        // pectoral fin, eye, gill cover
        if !plain {
            o.push(add(l.ell_r([6.35, 0.55 + b, z * 1.1], [0.95, 0.42, cfg.pick(0.28, 0.45) / s], rot(0.0, z * 12.0, -18.0)), 0.06));
        }
        o.push(add(l.sphere([8.75, -0.28 + b * 0.5, z * 0.66], cfg.pick(0.36, 0.5)), 0.03));
        if s > 0.8 {
            let gill = [[7.35, -1.0 + b, z * 0.72], [7.05, 0.0 + b, z * 1.05], [7.5, 1.05 + b, z * 0.72]];
            o.push(sub(l.tube(&gill, &[cfg.pick(0.13, 0.2)]), 0.08));
            if !cfg.fdm {
                o.push(sub(l.sphere([8.8, -0.3 + b * 0.5, z * 1.02], 0.14), 0.02));
                for x in [4.6, 5.2, 5.8, 6.4] {
                    o.push(sub(l.tube(&[[x + 0.2, -1.9 + b, z * 0.36], [x - 0.25, -2.7 + b, z * 0.36]], &[0.08]), 0.03));
                }
            }
        }
    }
    if s > 0.8 {
        // mouth agape
        o.push(sub(l.ell_r([10.0, 0.12, 0.0], [1.0, 0.3, 0.9], rot(0.0, 0.0, 8.0)), 0.06));
    }
    o
}

/// Slab on its trestles, crushed ice, two small fish, the crab.
fn stall(cfg: &Cfg) -> Vec<Op> {
    let l = slab();
    let mut o = vec![add(l.cuboid([0.0, 0.0, -0.55], [5.0, 2.7, 0.55], 0.14), 0.0)];
    let r = cfg.pick(0.5, 0.6);
    for x in [-3.7, 3.6] {
        for s in [-1.0, 1.0] {
            o.push(add(Cone(l.p(x, s * 1.1, -0.9), l.p(x, s * 2.3, -SLAB + 0.1), r, r), 0.05));
        }
        o.push(add(l.cuboid([x, 0.0, -1.35], [0.55, 2.0, 0.42], 0.1), 0.05));
        o.push(add(Cone(l.p(x, -1.85, -4.7), l.p(x, 1.85, -4.7), r * 0.9, r * 0.9), 0.05));
    }
    o.push(add(Cone(l.p(-3.7, 0.0, -4.7), l.p(3.6, 0.0, -4.7), r * 0.9, r * 0.9), 0.05));
    // ice: a heaped bed with broken pieces in it, melting over the front edge
    o.push(add(l.cuboid([0.0, 0.0, 0.0], [4.7, 2.4, 0.35], 0.3), 0.15));
    let mut rng = Rng::new(1735);
    for _ in 0..cfg.choose(40, 11) {
        let (x, y) = (rng.uniform(-4.4, 4.5), rng.uniform(-2.2, 2.2));
        let turn = rot(rng.uniform(0.0, 60.0), rng.uniform(0.0, 60.0), rng.uniform(0.0, 90.0));
        let e = cfg.pick(0.38, 0.72) * rng.uniform(0.8, 1.2);
        if (x + 3.9).hypot(y - 0.2) > 1.6 && (x + 0.9).hypot(y + 1.3) > 1.7 {
            o.push(add(Cuboid(l.p(x, y, 0.38), v(e, e * 0.8, e * 0.8), 0.06, l.1 * turn), 0.03));
        }
    }
    for (x, y, len) in [(-1.6, -2.65, 1.5), (1.0, -2.68, 2.3), (4.2, -2.6, 1.2)] {
        o.push(add(l.tube(&[[x, y + 0.4, 0.1], [x, y, -0.3], [x + 0.05, y, -len]], &[cfg.pick(0.4, 0.52), cfg.pick(0.36, 0.52), cfg.pick(0.3, 0.52)]), 0.12)); // icicles
    }
    // small fish side by side, noses to the customers
    for (x, y, turn) in [(cfg.pick(1.75, 1.5), 0.8, -86.0), (3.55, 0.7, -91.0)] {
        let f = Local(l.p(x, y, 0.82), l.1 * rot(0.0, 0.0, turn), cfg.pick(0.44, 0.55));
        o.extend(fish(cfg, &f, 0.35, false));
    }
    o.extend(crab(cfg, &Local(l.p(-0.85, -1.35, 0.95), l.1 * rot(0.0, 0.0, -22.0), 1.0)));
    o
}

/// Where the claw closes on the cat's tail.
fn nip() -> V3 {
    at(-7.75, -5.35, SLAB + 0.75)
}

/// Crab: faces -y of its frame.
fn crab(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let mut o = vec![
        add(l.ell([0.0, 0.0, 0.0], [1.55, 1.15, 0.72]), 0.05),
        add(l.ell([0.0, 0.1, 0.25], [1.15, 0.85, 0.65]), 0.2),
    ];
    let r = cfg.pick(0.29, 0.52);
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * 0.42, -0.9, 0.2], [s * 0.48, -1.15, 0.95], cfg.pick(0.24, 0.42), cfg.pick(0.3, 0.44)), 0.05)); // eyes on stalks
        for (y, x1, y1) in [(-0.35, 2.4, -0.55), (0.2, 2.55, 0.45), (0.65, 2.2, 1.3)] {
            o.push(add(l.tube(&[[s * 1.1, y, 0.0], [s * 1.8, (y + y1) * 0.5, 0.45], [s * x1, y1, -0.75]], &[r]), 0.06));
        }
    }
    if !cfg.fdm {
        for (x, y) in [(-0.45, 0.0), (0.45, 0.0), (0.0, 0.45), (-0.8, 0.35), (0.8, 0.35)] {
            o.push(add(l.sphere([x, y, 0.86 - 0.12 * x.abs()], 0.15), 0.05));
        }
    }
    // claws: the right one on the tail, the left one raised for more
    let claw = |o: &mut Vec<Op>, root: V3, elbow: V3, hand: V3, d: V3| {
        o.push(add(Cone(root, elbow, r * 1.15, r * 1.2), 0.08));
        o.push(add(Cone(elbow, hand, r * 1.2, r * 1.3), 0.08));
        let side = d.cross(v(0.3, -0.8, 0.2)).unit();
        o.push(add(Ellipsoid(hand + d * 0.45, v(0.68, 0.62, 0.62), M3::ID), 0.1));
        for s in [-1.0, 1.0] {
            let a = hand + d * 0.6 + side * (0.38 * s);
            o.push(add(curve(&[a, a + d * 0.75 + side * (0.3 * s), a + d * 1.4 + side * (-0.12 * s)], &[cfg.pick(0.36, 0.52), cfg.pick(0.36, 0.52), cfg.pick(0.25, 0.5)]), 0.05));
        }
    };
    let n = nip();
    let root = l.p(-0.95, -0.8, 0.0);
    let d = (n - root).unit();
    claw(&mut o, root, mix(root, n, 0.3) + UP * 0.2, n - d * 1.35, d);
    let (root, hand) = (l.p(0.95, -0.8, 0.0), l.p(1.5, -1.75, 0.75));
    claw(&mut o, root, l.p(1.75, -1.2, 0.3), hand, v(-0.25, -0.35, 1.0).unit());
    o
}

/// Cat up on its hind legs on the slab, teeth in the nape of the fish. It faces +x.
fn cat(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-8.35, -2.45, SLAB + 0.25), rot(0.0, 0.0, 0.0), 1.0);
    let mut o = vec![
        add(union![0.7; l.ell([-0.05, 0.0, 1.2], [1.25, 1.2, 1.35]), l.ell_r([0.25, 0.0, 2.75], [0.95, 0.98, 1.4], rot(0.0, 14.0, 0.0)), l.sphere([0.55, 0.0, 3.8], 0.8)], 0.1),
    ];
    for s in [-1.0, 1.0] {
        // haunch, long hind foot, foreleg round the fish
        o.push(add(l.ell_r([0.2, s * 0.8, 0.95], [0.95, 0.55, 1.0], rot(0.0, 20.0, 0.0)), 0.2));
        o.push(add(l.cone([0.0, s * 0.85, 0.22], [1.25, s * 0.95, 0.2], 0.42, cfg.pick(0.4, 0.5)), 0.1));
        let paw = [2.2, s * 1.22, 3.55];
        o.push(add(l.tube(&[[0.6, s * 0.65, 3.3], [1.3, s * 1.25, 2.95], paw], &[0.55, cfg.pick(0.42, 0.52), cfg.pick(0.44, 0.52)]), 0.12));
        o.push(add(l.sphere(paw, cfg.pick(0.5, 0.56)), 0.06));
    }
    // head: jaws shut on the fish, ears back
    let h = Local(l.p(0.85, 0.0, 4.95), rot(0.0, 0.0, 90.0 - 14.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.2, 1.05, 1.0]), 0.18));
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([s * 0.36, -0.88, -0.28], [0.46, 0.5, 0.4]), 0.1));
        o.push(add(h.cone([s * 0.68, 0.15, 0.6], [s * 1.12, 0.4, 1.45], 0.52, cfg.pick(0.25, 0.48)), 0.12));
        o.push(sub(h.cone([s * 0.86, -0.28, 0.85], [s * 1.08, 0.05, 1.3], 0.2, 0.1), 0.05));
        if !cfg.fdm {
            // eyes squeezed shut
            o.push(sub(h.tube(&[[s * 0.32, -1.02, 0.28], [s * 0.6, -0.95, 0.44], [s * 0.9, -0.72, 0.26]], &[0.1]), 0.03));
            for z in [1.5, 2.3, 3.1] {
                o.push(sub(l.tube(&[[-1.2, s * 0.25, z + 0.1], [-0.85, s * 0.95, z], [0.0, s * 1.35, z - 0.2]], &[0.13, 0.13, 0.08]), 0.08)); // tabby stripes
            }
        }
    }
    // tail: down to the slab and into the claw, the tip kinked up
    let n = nip();
    let tail = [l.p(-0.95, 0.0, 0.7), l.p(-1.6, -0.9, 0.35), l.p(-1.0, -2.2, 0.35), n, n + v(0.55, -0.6, 0.9), n + v(0.3, -0.5, 2.0)];
    o.push(add(curve(&tail, &[0.5, 0.48, cfg.pick(0.44, 0.52), cfg.pick(0.42, 0.52), 0.52, cfg.pick(0.4, 0.5)]), 0.1));
    o
}

/// Tub of sea water; its octopus looks over the rim and has got hold of her skirt.
fn tub(cfg: &Cfg) -> Vec<Op> {
    let c = at(7.0, -4.1, 0.0);
    let (h, n) = (3.5, 13.0);
    let groove = cfg.pick(0.16, 0.12);
    let board = cfg.pick(0.7, 1.15);
    let water = cfg.pick(2.9, 3.45);
    let wall = move |p: V3| {
        let q = p - c;
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let r0 = 2.35 + 0.1 * q[2];
        let joint = ((a * n / (2.0 * PI)).rem_euclid(1.0) - 0.5).abs() * 2.0 * PI * r0 / n;
        let d = r - r0 + groove * (1.0 - joint / 0.16).max(0.0);
        // staves outside, the water inside
        smax(smax(d, q[2] - h, 0.12), (r0 - board - r).min(water + 0.1 * (4.0 * r).sin() - q[2]) * -1.0, 0.1).min(smax(r - r0 + 0.3, q[2] - water - 0.1 * (4.0 * r).sin(), 0.05)) * 0.85
    };
    let mut o = vec![add(Func(wall, c + v(-3.0, -3.0, -0.4), c + v(3.0, 3.0, h + 0.3)), 0.0)];
    for z in [0.75, 2.6] {
        o.push(add(hoop(c + UP * z, UP, 2.36 + 0.1 * z, cfg.pick(0.27, 0.48)), 0.04));
    }
    // octopus
    let l = Local(c + v(0.0, 0.1, 3.6), rot(0.0, 0.0, -14.0), 1.0);
    o.push(add(union![0.5; l.ell([0.0, -0.1, 0.0], [1.2, 1.05, 1.0]), l.ell_r([0.25, 0.75, 1.15], [1.15, 1.3, 1.2], rot(-25.0, 0.0, 0.0))], 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.75, -0.72, 0.85], cfg.pick(0.5, 0.52)), 0.08));
        if !cfg.fdm {
            o.push(sub(l.cone([s * 0.75 - 0.2, -1.24, 0.87], [s * 0.75 + 0.2, -1.24, 0.87], 0.11, 0.11), 0.02));
        }
    }
    let grab = stand().p(3.9, -1.55, 4.3);
    let q = |x: f64, y: f64, z: f64| c + v(x, y, z);
    let arms: [Vec<V3>; 4] = [
        vec![q(-0.6, 0.6, 3.3), q(-1.7, 1.7, 4.2), mix(q(-1.7, 1.7, 4.2), grab, 0.5) + UP * 0.35, grab, grab + v(-0.7, -0.75, 0.55), grab + v(-0.75, -0.75, -0.45)],
        vec![q(-0.7, -0.7, 3.2), q(-1.8, -1.6, 4.0), q(-2.35, -2.1, 3.0), q(-2.3, -2.2, 1.6), q(-3.0, -2.4, 0.6), q(-4.0, -2.0, 0.45)],
        vec![q(0.6, -0.9, 3.2), q(0.9, -2.4, 4.0), q(1.0, -3.15, 3.0), q(0.7, -3.1, 2.0), q(0.1, -3.0, 1.75)],
        vec![q(0.9, 0.2, 3.2), q(2.4, 0.5, 4.1), q(3.05, 0.9, 3.1), q(3.0, 1.4, 1.9), q(2.6, 2.0, 1.2)],
    ];
    for p in arms {
        o.push(add(curve(&p, &[0.62, 0.55, cfg.pick(0.5, 0.54), cfg.pick(0.45, 0.54), cfg.pick(0.34, 0.52)]), 0.1));
        if !cfg.fdm {
            let s = spline(&p, 5);
            let k = s.len();
            for i in (8..k - 2).step_by(2) {
                // suckers on the outside of the bend
                let t = i as f64 / (k - 1) as f64;
                let d = (s[i + 1] - s[i - 1]).unit();
                let w = d.cross(s[i] - q(0.0, 0.0, s[i][2] - H)).unit();
                o.push(add(Sphere(s[i] + w * (0.55 - 0.2 * t), 0.2), 0.03));
            }
        }
    }
    o
}

/// Crate of oysters behind her.
fn crate_of_oysters(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-6.0, 5.0, 0.2), rot(0.0, 0.0, 38.0), 1.0);
    let t = cfg.pick(0.32, 0.5);
    let mut o = vec![add(l.cuboid([0.0, 0.0, 1.0], [2.5, 1.75, 1.2], 0.1), 0.0)];
    for z in [0.65, 1.85] {
        o.push(add(l.cuboid([0.0, 0.0, z], [2.75, 2.0, 0.45], 0.08), 0.02));
    }
    for (x, y) in [(-2.6, -1.85), (2.6, -1.85), (-2.6, 1.85), (2.6, 1.85)] {
        o.push(add(l.cuboid([x, y, 1.25], [0.42, 0.42, 1.45], 0.08), 0.02));
    }
    let mut rng = Rng::new(35);
    for (x, y, z) in [(-1.6, -0.9, 2.45), (0.0, -1.0, 2.5), (1.6, -0.8, 2.45), (-1.5, 0.8, 2.5), (0.1, 0.9, 2.5), (1.6, 0.8, 2.45), (-0.7, 0.0, 3.1), (0.8, 0.1, 3.05)] {
        let m = rot(rng.uniform(-22.0, 22.0), rng.uniform(-22.0, 22.0), rng.uniform(0.0, 360.0));
        let s = Local(l.p(x, y, z), l.1 * m, 1.0);
        for (k, u) in [(0.0, 1.0), (0.24, 0.78), (0.44, 0.52)] {
            // the shell grows in layers
            o.push(add(s.ell([-0.3 * k, 0.0, k], [1.12 * u, 0.85 * u, t]), 0.04));
        }
    }
    o
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let mut o = Vec::new();
    let folds = |a: f64, z: f64| {
        let k = ((10.0 - z) / 7.0).clamp(0.0, 1.0);
        k * (0.3 * (8.0 * a + 0.9 * (2.0 * a).sin()).cos() + 0.1 * (5.0 * a + 1.0).cos())
    };
    let skirt = Gown {
        rows: vec![[2.1, 4.05, 3.6, 0.0, 0.2], [5.0, 3.65, 3.3, 0.0, 0.1], [8.2, 3.2, 2.85, 0.0, 0.05], [10.4, 2.6, 2.2, 0.0, 0.0], [11.4, 2.35, 1.95, 0.0, 0.0]],
        folds,
        frame: b,
    };
    let hem = skirt.band(-180.0, 180.0, 2.4, 0.0, cfg.pick(0.32, 0.46));
    o.push(add(skirt, 0.0));
    o.push(add(hem, 0.1));
    let bodice = Gown {
        rows: vec![[10.6, 2.4, 2.0, 0.0, 0.0], [11.6, 2.4, 2.0, 0.0, 0.0], [13.6, 2.8, 2.15, 0.0, 0.0], [15.5, 2.95, 1.9, 0.0, 0.2], [16.8, 2.0, 1.45, 0.0, 0.25], [17.6, 1.15, 1.1, 0.0, 0.15]],
        folds: |_, _| 0.0,
        frame: t,
    };
    o.push(add(bodice, 0.35));
    for s in [-1.0, 1.0] {
        o.push(add(t.ell([s * 1.1, -1.5, 13.6], [1.2, 1.0, 1.2]), 0.5));
    }
    // sea boots
    for (s, x, y, turn) in [(1.0, 1.95, -1.9, 0.35), (-1.0, -2.0, -2.1, -0.3)] {
        let (a, f) = (b.p(x, y, 1.15), b.dir(turn, -1.0, 0.0));
        o.push(add(Cone(a, b.p(s * 1.5, 0.0, 5.0), 0.95, 1.2), 0.1));
        o.extend(shoe(a, f, 0.95));
        if cfg.fdm {
            o.push(add(Cuboid(a + f * 0.8 - UP * 0.8, v(0.9, 1.95, 0.5), 0.3, M3([f.cross(UP), f, UP])), 0.05)); // thicker sole
        }
    }
    // oilcloth apron: stiff, so it hangs nearly smooth
    let apron = Gown {
        rows: vec![[3.0, 4.25, 3.95, 0.0, -0.05], [5.0, 3.95, 3.65, 0.0, -0.05], [8.2, 3.45, 3.12, 0.0, 0.0], [10.4, 2.82, 2.42, 0.0, 0.0], [11.4, 2.55, 2.2, 0.0, 0.0]],
        folds: |a: f64, z: f64| ((9.0 - z) / 6.0).clamp(0.0, 1.0) * 0.14 * (5.0 * a + 0.5).cos(),
        frame: b,
    };
    let half = |z: f64| interp(z, &[(3.0, 3.1), (8.0, 2.7), (11.4, 2.0)]);
    let front = Func(move |p: V3| {
        let q = b.1.inv(p - b.0);
        (q[0].abs() - half(q[2])).max(q[1] + 0.8)
    }, b.0 - v(6.0, 6.0, 0.0), b.0 + v(6.0, 6.0, 13.0));
    let bib = Gown {
        rows: vec![[10.8, 2.65, 2.25, 0.0, 0.0], [11.8, 2.65, 2.4, 0.0, 0.0], [13.5, 3.0, 2.95, 0.0, 0.0], [14.6, 3.0, 2.75, 0.0, 0.0], [15.3, 2.9, 2.3, 0.0, 0.0]],
        folds: |_, _| 0.0,
        frame: t,
    };
    let top = Func(move |p: V3| {
        let q = t.1.inv(p - t.0);
        (q[0].abs() - interp(q[2], &[(11.0, 2.0), (15.3, 1.55)])).max(q[1] + 0.8)
    }, t.0 - v(6.0, 6.0, 0.0), t.0 + v(6.0, 6.0, 17.0));
    let edge = bib.line(&[(-31.0, 15.05), (0.0, 15.1), (31.0, 15.05)], 0.0);
    let lower: Vec<V3> = linspace(-45.0, 45.0, 13).map(|a| apron.on(a, 3.15, 0.0).0).collect();
    let string = bib.band(-180.0, 180.0, 11.3, 0.0, cfg.pick(0.34, 0.48));
    let pocket = [apron.line(&[(-24.0, 9.0), (-24.0, 6.6), (-14.0, 6.0), (14.0, 6.0), (24.0, 6.6), (24.0, 9.0)], 0.0), linspace(-24.0, 24.0, 9).map(|a| apron.on(a, 9.0, 0.0).0).collect()];
    let (hook, hn) = bib.on(-78.0, 11.3, 0.25);
    o.push(add(Clip(apron, front, 0.12), 0.05));
    o.push(add(Clip(bib, top, 0.12), 0.05));
    o.push(add(curve(&edge, &[cfg.pick(0.3, 0.44)]), 0.08));
    o.push(add(curve(&lower, &[cfg.pick(0.3, 0.44)]), 0.08));
    o.push(add(string, 0.08));
    for p in &pocket {
        o.push(add(curve(p, &[cfg.pick(0.24, 0.36)]), 0.06));
    }
    let r = cfg.pick(0.32, 0.48);
    for s in [-1.0, 1.0] {
        o.push(add(t.tube(&[[s * 1.35, -2.0, 15.05], [s * 1.7, -1.0, 16.75], [s * 1.35, 0.9, 17.1], [0.0, 1.55, 16.7]], &[r]), 0.12));
        // bow at the back
        o.push(add(t.tube(&[[0.0, 2.2, 11.3], [s * 1.0, 2.75, 12.1], [s * 1.75, 2.6, 11.4], [s * 0.9, 2.5, 10.9], [0.0, 2.2, 11.3]], &[r]), 0.06));
        o.push(add(t.tube(&[[0.0, 2.2, 11.3], [s * 0.6, 2.75, 9.9], [s * 0.95, 3.05, 8.4]], &[cfg.pick(0.35, 0.5)]), 0.06));
    }
    // rag through the string at her right hip
    let w = UP.cross(hn).unit();
    for (i, x) in [-0.75, -0.25, 0.25, 0.75].into_iter().enumerate() {
        let len = 3.6 + 0.4 * (i % 2) as f64;
        o.push(add(curve(&[hook + UP * 0.7 + w * (x * 0.5), hook + hn * 0.35 + w * (x * 0.7), hook + hn * 0.55 - UP * 1.6 + w * x, hook + hn * 0.8 - UP * len + w * (x * 1.2)], &[cfg.pick(0.36, 0.48)]), 0.12));
    }
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let mut o = Vec::new();
    let arm = |o: &mut Vec<Op>, s: f64, hand: V3, out: V3, reach: f64, pole: V3| {
        let sh = t.p(s * 2.7, 0.15, 15.45);
        let (e, w) = two_bone(sh, hand + out * reach, 4.0, 3.9, pole);
        let (d1, d2) = ((e - sh).unit(), (w - e).unit());
        let cuff = mix(sh, e, 0.62);
        o.push(add(union![0.4; Sphere(sh, 1.45), Cone(sh, cuff, 1.45, 1.4)], 0.35));
        for (z, r) in [(0.0, 1.2), (0.45, 1.12)] {
            o.push(add(hoop(cuff + d1 * z, d1, r, cfg.pick(0.38, 0.48)), 0.06)); // sleeve rolled up
        }
        o.push(add(union![0.4; Cone(cuff, e, 1.18, 1.0), Cone(e, mix(e, w, 0.35), 1.02, 1.18), Cone(mix(e, w, 0.35), w, 1.18, 0.74)], 0.12));
        o.push(add(Cone(w - d2 * 0.3, hand + out * (reach - 0.5), 0.74, 0.66), 0.15));
    };
    // right arm: the fish
    let (hand, ax) = hold();
    let sh = t.p(-2.7, 0.15, 15.45);
    let back = (sh - hand).unit();
    let out = (back - ax * back.dot(ax)).unit();
    arm(&mut o, -1.0, hand, out, 1.4, v(-0.5, 0.5, -1.0));
    o.extend(grip(cfg, hand, ax, out, 0.55, 1.12, -1.0));
    let z = v(-0.28, -0.96, 0.0);
    let z = (z - ax * z.dot(ax)).unit();
    o.extend(fish(cfg, &Local(hand, M3([ax, z.cross(ax), z]), 1.0), 0.35, true));

    // left arm: the gutting knife, beating time to the price
    let b = stand();
    let hand = b.p(7.0, -3.2, 14.6);
    let ax = b.dir(0.3, -0.42, 1.0);
    let back = b.dir(-0.2, 1.0, -0.3);
    let out = (back - ax * back.dot(ax)).unit();
    let rh = cfg.pick(0.52, 0.58);
    arm(&mut o, 1.0, hand, out, 1.4, b.dir(0.7, 0.5, -1.0));
    o.extend(grip(cfg, hand, ax, out, rh, 1.08, 1.0));
    o.push(add(Cone(hand - ax * 1.9, hand + ax * 1.5, rh * 1.1, rh), 0.05));
    let k = Local(hand + ax * 1.5, M3([out, ax.cross(out), ax]), 1.0);
    let th = cfg.pick(0.34, 0.56);
    let point = cfg.pick(0.45, 0.0);
    let blade = move |p: V3| {
        let q = k.1.inv(p - k.0);
        // back of the blade straight on +x, the edge curving up to the point
        let edge = interp(q[2], &[(0.0, -0.75), (2.6, -0.85), (3.8, -0.45), (4.8, point)]);
        let d = smax((edge - q[0]) * 0.85, q[0] - 0.6, 0.08);
        smax(smax(d, q[2] - 4.8, 0.1), -0.3 - q[2], 0.05).max(q[1].abs() - th)
    };
    o.push(add(Func(blade, k.0 - V3::splat(5.2), k.0 + V3::splat(5.2)), 0.05));
    o.push(add(Cone(k.p(-0.75, 0.0, 0.0), k.p(0.6, 0.0, 0.0), cfg.pick(0.45, 0.55), cfg.pick(0.45, 0.55)), 0.05));
    o
}

/// Full face bawling with the head thrown back, headscarf knotted over the forehead.
fn head(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let l = Local(t.p(0.05, -0.55, 19.7), rot(-7.0, 5.0, -4.0), 0.98);
    let mut o = vec![
        add(Cone(t.p(0.0, 0.25, 16.6), l.p(0.0, 0.4, -1.1), 1.15, 1.08), 0.3),
        add(l.ell([0.0, 0.1, 0.35], [1.85, 2.0, 2.0]), 0.1),
        add(l.ell([0.0, -0.65, -0.8], [1.55, 1.35, 1.4]), 0.5),
        add(l.ell([0.0, -1.15, -2.1], [0.75, 0.65, 0.5]), 0.4), // jaw dropped
        add(l.ell([0.0, -0.55, -2.2], [1.1, 0.8, 0.5]), 0.35),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.05, -1.42, -0.68], [0.62, 0.52, 0.5]), 0.25)); // full cheeks
        o.push(sub(l.ell([s * 0.72, -2.15, 0.1], [0.46, 0.32, 0.3]), 0.2));
        o.push(add(l.ell_r([s * 0.72, -1.68, 0.06], [0.42, 0.32, 0.3], rot(0.0, -s * 6.0, s * 14.0)), 0.03));
        o.push(add(l.tube(&[[s * 0.28, -2.0, 0.16], [s * 0.7, -2.06, 0.42], [s * 1.2, -1.75, 0.2]], &[cfg.pick(0.14, 0.24)]), 0.05));
        if !cfg.fdm {
            o.push(sub(l.sphere([s * 0.7, -2.03, 0.08], 0.14), 0.03));
        }
        o.push(add(l.tube(&[[s * 0.3, -2.02, 0.92], [s * 0.8, -2.0, 1.1], [s * 1.38, -1.6, 0.72]], &[cfg.pick(0.19, 0.27), cfg.pick(0.14, 0.25)]), 0.08));
        o.push(add(l.sphere([s * 0.24, -2.16, -0.55], 0.2), 0.1));
        o.push(add(l.ell([s * 1.88, 0.1, -0.2], [cfg.pick(0.3, 0.42), 0.45, 0.6]), 0.1)); // ears
        o.push(add(hoop(l.p(s * 2.02, 0.0, -1.1), l.dir(1.0, 0.0, 0.0), 0.36, cfg.pick(0.26, 0.4)), 0.06));
    }
    o.push(add(l.cone([0.0, -1.9, 0.3], [0.0, -2.38, -0.42], 0.2, 0.28), 0.14));
    // mouth wide open, upper teeth and tongue
    o.push(add(l.ell([0.0, -1.5, -1.45], [0.86, 0.62, 0.84]), 0.2));
    let lips: Vec<[f64; 3]> = linspace(0.0, 2.0 * PI, 17).map(|a: f64| [(0.62 + 0.12 * a.cos()) * a.sin(), -2.1 + 0.2 * a.sin().abs() - 0.12 * (a.cos() - 1.0), -1.62 + 0.58 * a.cos() + 0.3 * a.sin().powi(2)]).collect();
    o.push(add(l.tube(&lips, &[cfg.pick(0.17, 0.24)]), 0.08));
    o.push(sub(l.ell([0.0, -2.2, -1.5], [0.56, 0.75, 0.54]), 0.05));
    if !cfg.fdm {
        o.push(add(l.ell([0.0, -1.85, -1.1], [0.48, 0.25, 0.15]), 0.03));
        o.push(add(l.ell([0.0, -1.72, -1.85], [0.32, 0.3, 0.16]), 0.05));
    }
    // headscarf: a cap of cloth, its rolled edge, the knot with two ends standing up
    let ring = |r: f64, up: f64| -> Vec<[f64; 3]> {
        linspace(0.0, 2.0 * PI, 33).map(|a: f64| [r * a.sin(), 0.12 - 1.07 * r * a.cos(), 0.55 + 0.75 * a.cos() + up]).collect()
    };
    let m = l;
    let cloth = move |p: V3| {
        let q = m.1.inv(p - m.0) / m.2;
        let r = v(q[0] / 2.05, (q[1] - 0.2) / 2.22, (q[2] - 0.4) / 2.2).len();
        let a = q[0].atan2(0.12 - q[1]);
        let low = 0.55 + 0.75 * a.cos();
        let crease = if q[2] < 2.2 { 0.07 * (9.0 * a + 3.0 * q[2]).sin() } else { 0.07 * (3.0 * q[0] + q[1]).sin() };
        smax((r - 1.0) * 1.9 + crease, (low - q[2]) * 0.8, 0.1) * m.2 * 0.85
    };
    o.push(add(Func(cloth, l.0 - V3::splat(3.0), l.0 + V3::splat(3.1)), 0.04));
    o.push(add(l.tube(&ring(1.98, 0.05), &[cfg.pick(0.34, 0.46)]), 0.06));
    o.push(add(l.tube(&ring(2.0, 0.5), &[cfg.pick(0.32, 0.44)]), 0.06));
    o.push(add(l.ell([0.0, -2.1, 1.65], [0.62, 0.5, 0.55]), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 0.2, -2.05, 1.75], [s * 0.85, -2.2, 2.45], [s * 1.5, -1.95, 2.85]], &[0.42, 0.5, cfg.pick(0.3, 0.46)]), 0.08));
        // curls that have come loose at the temples
        o.extend(lock(cfg, &l, &[[s * 1.6, -1.0, 0.85], [s * 1.95, -1.15, 0.1], [s * 1.75, -1.2, -0.7], [s * 2.0, -1.0, -1.3]], [0.0, 1.0, 0.0], 0.2, 2, (0.32, 0.27), 0.08));
    }
    // thick braid out of the scarf, over her left shoulder
    let braid = spline(&[l.p(0.2, 1.75, -0.6), t.p(1.4, 1.9, 17.4), t.p(1.95, 0.7, 17.3), t.p(1.75, -1.55, 15.6), t.p(1.9, -2.75, 13.9), t.p(1.9, -2.85, 12.5)], 6);
    let n = braid.len();
    for i in 1..n - 1 {
        let d = (braid[i + 1] - braid[i - 1]).unit();
        let side = d.cross(v(0.3, -1.0, 0.4)).unit();
        let s = if i % 2 == 0 { 0.24 } else { -0.24 };
        o.push(add(Cone(braid[i] + side * s, braid[i] - side * (s * 0.6) + d * 0.55, 0.5, cfg.pick(0.42, 0.5)), 0.05));
    }
    let e = braid[n - 1];
    o.push(add(hoop(e, UP, 0.4, cfg.pick(0.28, 0.4)), 0.05));
    o.push(add(Cone(e, e - UP * 1.1 + v(0.1, -0.15, 0.0), 0.5, cfg.pick(0.32, 0.48)), 0.06));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let relief = heightfield(Style::Cobblestone, 1735);
    let mut ops = vec![ground(base_dims(DIAM).2, 1.2, move |x, y| relief(x, y))];
    ops.extend(stall(cfg));
    ops.extend(tub(cfg));
    ops.extend(crate_of_oysters(cfg));
    ops.extend(body(cfg));
    ops.extend(arms(cfg));
    ops.extend(head(cfg));
    ops.extend(cat(cfg));
    Ok(finish(cfg, field(cfg, &ops, 0.12), DIAM)?.into())
}

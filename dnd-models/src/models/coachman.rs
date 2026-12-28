//! Coachman (#1729), half-orc, Medium NPC, 25 mm base: one boot on the carriage step, whip up, he bellows for the road to
//! clear. The road is a duck with three ducklings, and she is not in a hurry.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::city::*;
use crate::kits::folk::*;
use crate::noise::Noise2;
use crate::sdf::{add, rod, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
/// Top of the cobbles and of the carriage step above the base top.
const ROAD: f64 = 0.9;
const STEP: f64 = 3.6;
/// Hub of the wheel and the radius of its rim.
const HUB: V3 = V3([3.4, 6.6, H + 7.0]);
const RIM: f64 = 6.0;
const LEGS: (f64, f64) = (4.6, 4.5);
const ARMS: (f64, f64) = (4.5, 4.4);
const HEAD: f64 = 1.03;

/// As he stands: -Y ahead of him, x > 0 his left; turned a little toward his right, down the road.
fn stand() -> Local {
    Local(at(-0.6, 0.9, ROAD), rot(0.0, 0.0, -10.0), 1.0)
}
/// Trunk, z from the soles; the weight on the raised boot.
fn trunk() -> Local {
    let b = stand();
    let m = b.r * rot(5.0, 4.0, 0.0);
    Local(b.p(0.1, 0.0, 9.7) - m * v(0.0, 0.0, 9.7), m, 1.0)
}
fn head_frame() -> Local {
    let t = trunk();
    Local(t.p(-0.1, -0.75, 20.9), stand().r * rot(-7.0, -3.0, -12.0), HEAD)
}
/// Middle of the step plate in the world, at its top.
fn step() -> V3 {
    let p = stand().p(2.5, -2.7, 0.0);
    v(p[0], p[1], H + STEP)
}

// ---------------------------------------------------------------- road and coach

fn cobbles(cfg: &Cfg) -> Op {
    let worn = Noise2::new(1.6, 1729);
    let deep = cfg.pick(0.42, 0.5);
    ground(base_dims(DIAM).2, 1.6, move |x, y| {
        // rows of rounded setts, every other one shifted
        let row = (y / 1.9).floor();
        let u = (x + 1.15 * row.rem_euclid(2.0) + 0.25 * (2.3 * row).sin()).rem_euclid(2.3) - 1.15;
        let w = y - 1.9 * (row + 0.5);
        let e = (u / 1.15).powi(4) + (w / 0.95).powi(4);
        ROAD + 0.07 * worn.at(x, y) - deep * e.min(1.0)
    })
}

/// Wheel upright behind him, its lower edge in the road, and the step on its iron from the axle.
fn coach(cfg: &Cfg) -> Vec<Op> {
    let y = v(0.0, 1.0, 0.0);
    // felloes with a square section, the tire round them
    let (t, d) = (cfg.pick(0.62, 0.68), 0.62);
    let ring = |r0: f64, half: f64, deep: f64| {
        let e = v(r0 + half + 0.2, deep + 0.2, r0 + half + 0.2);
        Func(move |p: V3| {
            let q = p - HUB;
            smax((q[0].hypot(q[2]) - r0).abs() - half, q[1].abs() - deep, 0.12)
        }, HUB - e, HUB + e)
    };
    let mut o = vec![
        add(ring(RIM - 0.3, t, d), 0.05),
        add(ring(RIM + 0.45, cfg.pick(0.27, 0.36), d + 0.14), 0.03),
        add(Disc(HUB - y * 1.25, HUB + y * 1.0, 1.35, 0.2), 0.05),
        add(Cone(HUB - y * 1.2, HUB - y * 1.9, 0.95, 0.75), 0.06),
        add(hoop(HUB - y * 1.1, y, 1.3, cfg.pick(0.28, 0.38)), 0.04),
    ];
    let n = cfg.choose(12, 10);
    for a in round(n, 0.13) {
        let x = v(a.sin(), 0.0, a.cos());
        let mid = HUB + x * 3.2;
        o.push(add(Cone(HUB + x * 1.0, mid, 0.5, 0.42), 0.12));
        o.push(add(Cone(mid, HUB + x * (RIM - 0.6), 0.42, 0.5), 0.08));
    }
    if !cfg.fdm {
        // joints of the felloes and nails of the tire
        for a in round(6, 0.4) {
            let x = v(a.sin(), 0.0, a.cos());
            for s in [-1.0, 1.0] {
                o.push(sub(rod(HUB + x * (RIM - 0.9) + y * (s * d), HUB + x * (RIM + 0.15) + y * (s * d), 0.09), 0.03));
            }
        }
    }
    // step: ribbed plate, two irons that swing down from the axle
    let c = step();
    let sm = rot(0.0, 0.0, -10.0);
    let th = cfg.pick(0.34, 0.5);
    o.push(add(Cuboid(c - UP * th, v(1.75, 2.0, th), 0.12, sm), 0.05));
    if !cfg.fdm {
        for i in linspace(-1.5, 1.5, 6) {
            o.push(sub(rod(c + sm * v(-1.5, i, 0.02), c + sm * v(1.5, i, 0.02), 0.11), 0.03));
        }
    }
    let r = cfg.pick(0.5, 0.58);
    for s in [-1.0, 1.0] {
        let a = c + sm * v(1.2 * s, 1.5, -th);
        let q = HUB + v(0.75 * s, -1.5, -0.2);
        o.push(add(curve(&[a, a + sm * v(0.0, 1.4, -0.35), mix(a, q, 0.62) - UP * 0.6, q], &[r]), 0.12));
    }
    // foot of the step: a stay to the road
    let f = v(c[0] + 0.3, c[1] + 0.9, H + 0.6);
    o.push(add(Cone(f, c - UP * th, 0.75, 0.5), 0.1));
    o
}

/// Travel trunk with a domed lid, straps and lock, and the blanket roll on top of it.
fn luggage(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-6.6, 3.3, ROAD - 0.15), rot(0.0, 0.0, 18.0), 1.0);
    let lid = move |p: V3| {
        let q = l.local(p);
        let d = q[1].hypot((q[2] - 1.75) * 1.25);
        smax(smax(d - 1.65, q[0].abs() - 2.5, 0.12), 1.75 - q[2], 0.1) * 0.8
    };
    let e = v(3.4, 3.4, 2.0);
    let c = l.p(0.0, 0.0, 2.2);
    let mut o = vec![add(l.cuboid([0.0, 0.0, 0.9], [2.4, 1.55, 0.95], 0.1), 0.0), add(Func(lid, c - e, c + e), 0.02)];
    let r = cfg.pick(0.3, 0.4);
    let over = |x: f64, out: f64| -> Vec<[f64; 3]> {
        let mut p = vec![[x, -1.55 - out, 0.1], [x, -1.6 - out, 1.6]];
        p.extend(linspace(-60.0, 60.0, 5).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); [x, (1.65 + out) * s, 1.75 + 0.8 * (1.65 + out) * c] }));
        p.extend([[x, 1.6 + out, 1.6], [x, 1.55 + out, 0.1]]);
        p
    };
    for x in [-1.6, 1.6] {
        o.push(add(l.tube(&over(x, 0.0), &[r]), 0.05));
    }
    for x in [-2.35, 2.35] {
        for y in [-1.5, 1.5] {
            o.push(add(l.sphere([x, y, 0.25], cfg.pick(0.36, 0.46)), 0.05)); // corners
        }
    }
    o.push(add(l.cuboid([0.0, -1.65, 1.6], [0.5, 0.2, 0.55], 0.1), 0.05));
    if !cfg.fdm {
        o.push(sub(l.sphere([0.0, -1.87, 1.45], 0.17), 0.03));
        o.push(sub(l.tube(&[[-2.4, -1.58, 1.78], [2.4, -1.58, 1.78]], &[0.09]), 0.03));
    }
    // blanket roll: a spiral at the ends, two ties
    let z = 4.05;
    let k = cfg.pick(0.16, 0.0);
    let roll = move |p: V3| {
        let q = l.local(p) - v(0.0, 0.1, z);
        let (r, a) = (q[1].hypot(q[2]), q[1].atan2(q[2]));
        let turn = ((r - 0.42 * a / (2.0 * PI)) / 0.42).rem_euclid(1.0) - 0.5;
        let end = k * (1.0 - turn.abs() / 0.25).max(0.0);
        smax(r - 1.12 - 0.02 * a, q[0].abs() - 2.2 + end, 0.15) * 0.85
    };
    let e = v(2.9, 2.9, 1.5);
    o.push(add(Func(roll, l.p(0.0, 0.1, z) - e, l.p(0.0, 0.1, z) + e), 0.08));
    for x in [-1.1, 1.1] {
        o.push(add(hoop(l.p(x, 0.1, z), l.dir(1.0, 0.0, 0.0), 1.1, cfg.pick(0.27, 0.38)), 0.05));
    }
    o
}

/// Duck walking along -Y of l, 3 units long. up: how far she stretches her neck.
fn duck(cfg: &Cfg, l: &Local, up: f64, down: bool) -> Vec<Op> {
    let mut o = vec![
        add(union![0.4; l.ell_r([0.0, 0.1, 1.0], [0.85, 1.4, 0.8], rot(-8.0, 0.0, 0.0)), l.cone([0.0, -0.85, 1.25], [0.0, -1.1, 1.9 + up], 0.52, 0.42)], 0.1),
        add(l.ell([0.0, -1.25, 2.2 + up], [0.52, 0.62, 0.52]), 0.1),
        // broad bill
        add(l.ell([0.0, -1.95, 2.08 + up], [cfg.pick(0.36, 0.5), 0.52, cfg.pick(0.2, 0.42)]), 0.08),
        add(l.cone([0.0, 1.15, 1.15], [0.0, 1.9, 1.6], 0.5, cfg.pick(0.26, 0.45)), 0.15),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * 0.4, 0.1 + 0.3 * s, 0.6], [s * 0.42, 0.45 * s, 0.0], 0.34, 0.4), 0.08));
        if !down {
            o.push(add(l.ell_r([s * 0.75, 0.3, 1.2], [0.32, 1.15, 0.55], rot(6.0, 0.0, s * 8.0)), 0.06));
            if !cfg.fdm {
                for z in [1.0, 1.3] {
                    o.push(sub(l.tube(&[[s * 1.08, 0.0, z], [s * 1.02, 0.7, z + 0.05], [s * 0.8, 1.3, z + 0.12]], &[0.08]), 0.03));
                }
                o.push(add(l.sphere([s * 0.42, -1.5, 2.38 + up], 0.14), 0.02));
            }
        } else {
            o.push(add(l.ell([s * 0.72, 0.1, 1.05], [0.3, 0.6, 0.4]), 0.08));
        }
    }
    o
}

/// The traffic: across the front from his right to his left, the last duckling looking up at him.
fn traffic(cfg: &Cfg) -> Vec<Op> {
    let z = ROAD - 0.15;
    let mut o = duck(cfg, &Local(at(3.6, -7.4, z), rot(0.0, 0.0, 78.0), 1.1), 0.35, false);
    let s = cfg.pick(0.66, 0.74);
    for (x, y, a, up) in [(-0.1, -8.4, 96.0, 0.0), (-3.1, -8.1, 84.0, 0.1), (-6.0, -6.6, 128.0, 0.25)] {
        o.extend(duck(cfg, &Local(at(x, y, z), rot(0.0, 0.0, a), s), up, true));
    }
    o
}

// ---------------------------------------------------------------- the man

fn coat(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let g = Gown {
        rows: vec![[2.7, 4.3, 3.7, 0.2, 0.8], [6.6, 3.55, 3.1, 0.1, 0.4], [9.9, 2.85, 2.45, 0.0, 0.15], [12.0, 2.6, 2.2, 0.0, 0.0], [14.4, 3.0, 2.25, 0.0, 0.0], [16.6, 2.9, 1.95, 0.0, 0.2], [17.8, 1.9, 1.5, 0.0, 0.25], [18.6, 1.25, 1.15, 0.0, 0.15]],
        folds: |a: f64, z: f64| ((10.0 - z) / 6.0).clamp(0.0, 1.0) * (0.3 * (7.0 * a + 0.8 * (2.0 * a).sin()).cos() + 0.1 * (4.0 * a + 1.0).cos()),
        frame: t,
    };
    // the skirts fall open over the raised knee
    let mid = |z: f64| interp(z, &[(2.5, 1.2), (6.5, 1.1), (10.2, 0.2)]);
    let half = |z: f64| interp(z, &[(2.5, 2.5), (6.5, 2.1), (10.2, 0.3)]);
    let slit = Func(move |p: V3| {
        let q = t.local(p);
        smax(((q[0] - mid(q[2])).abs() - half(q[2])) * 0.85, (q[1] + 0.3).max(q[2] - 10.4).max(1.8 - q[2]), 0.15)
    }, t.p(0.0, 0.0, 6.0) - v(6.0, 7.0, 5.0), t.p(0.0, 0.0, 6.0) + v(6.0, 3.5, 5.0));
    let edge = |s: f64| {
        let pts = [3.1, 5.0, 6.8, 8.6, 10.2].map(|z| {
            let a = linspace(0.0, 84.0, 169).find(|&a| s * (t.local(g.on(s * a, z, 0.0).0)[0] - mid(z)) >= half(z) + 0.1).unwrap_or(84.0);
            (s * a, z)
        });
        curve(&g.line(&pts, -0.05), &[cfg.pick(0.36, 0.5)])
    };
    let edges = [edge(-1.0), edge(1.0)];
    let hem = g.band(82.0, 330.0, 2.98, 0.0, cfg.pick(0.38, 0.5));
    let belt = g.band(-180.0, 180.0, 10.9, 0.05, cfg.pick(0.5, 0.56));
    let buckle = g.on(0.0, 10.9, 0.5);
    let studs = buttons(cfg, &g, -9.0, &[12.2, 13.5], 0.36).into_iter().chain(buttons(cfg, &g, 9.0, &[12.2, 13.5], 0.36));
    let pocket = curve(&g.line(&[(-84.0, 8.4), (-66.0, 8.1), (-48.0, 8.4)], 0.1), &[cfg.pick(0.34, 0.48)]);
    let studs: Vec<Op> = studs.collect();
    let mut o = vec![add(g, 0.0), sub(slit, 0.12), add(hem, 0.1), add(belt, 0.06), add(pocket, 0.08)];
    o.extend(edges.map(|e| add(e, 0.08)));
    let m = basis(buckle.1, t.dir(0.0, 0.0, 1.0));
    let plate = Local(buckle.0, M3([m.0[0], m.0[2], m.0[1]]), 1.0);
    o.push(add(plate.cuboid([0.0, 0.0, 0.0], [0.9, 0.34, 0.72], 0.1), 0.04));
    if !cfg.fdm {
        o.push(sub(plate.cuboid([0.0, 0.42, 0.0], [0.5, 0.25, 0.34], 0.05), 0.03));
    }
    o.extend(studs);
    // seat of the breeches in the opening
    o.push(add(Ellipsoid(t.p(0.2, 0.1, 9.3), v(2.2, 1.8, 1.4), t.r), 0.3));
    // right boot on the road, left boot on the step
    let q = step();
    for (s, a, turn) in [(-1.0, b.p(-1.7, 0.5, sole(1.08)), -16.0), (1.0, q + b.dir(0.0, 1.0, 0.0) * 0.7 + UP * sole(1.08), 8.0)] {
        let fwd = b.r * rot(0.0, 0.0, turn) * v(0.0, -1.0, 0.0);
        o.extend(leg(cfg, t.p(1.2 * s, 0.0, 9.5), a, fwd, fwd + b.dir(0.15 * s, 0.0, 0.0), LEGS, 1.08, true).0);
    }
    o
}

/// Three capes over the shoulders, each shorter than the one below, and the collar turned up.
fn capes(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let mut o = Vec::new();
    for (i, (z, grow)) in [(13.0, 0.0), (14.45, 0.28), (15.85, 0.5)].into_iter().enumerate() {
        let shape = [(12.9, 4.25, 3.0), (14.3, 4.05, 2.75), (15.7, 3.7, 2.4), (16.9, 2.95, 1.95), (18.0, 1.75, 1.45), (18.7, 1.3, 1.2)];
        let at_z = |z: f64, k: usize| interp(z, &shape.map(|q| (q.0, [q.1, q.2][k])));
        let mut rows = vec![[z, at_z(z, 0) + grow + 0.15, at_z(z, 1) + grow + 0.15, 0.0, 0.1]];
        rows.extend(shape.iter().filter(|q| q.0 > z + 0.4).map(|q| [q.0, q.1 + 0.6 * grow, q.2 + 0.6 * grow, 0.0, 0.15]));
        let ph = 1.3 * i as f64;
        let g = Gown { rows, folds: move |a: f64, w: f64| 0.13 * (9.0 * a + ph).cos() * ((z + 2.6 - w) / 2.6).clamp(0.0, 1.0), frame: t };
        let hem = g.band(-180.0, 180.0, z + 0.32, -0.02, cfg.pick(0.32, 0.44));
        o.push(add(g, 0.04));
        o.push(add(hem, 0.08));
    }
    // front edges meet under two buttons
    if !cfg.fdm {
        o.push(sub(t.tube(&[[0.1, -3.4, 13.0], [0.1, -3.35, 14.6], [0.05, -3.0, 16.0], [0.0, -2.1, 17.6]], &[0.17]), 0.08));
    }
    for (y, z) in [(-3.3, 15.1), (-2.75, 16.6)] {
        o.push(add(t.sphere([0.5, y, z], cfg.pick(0.38, 0.46)), 0.05));
    }
    let collar: Vec<[f64; 3]> = linspace(28.0, 332.0, 13).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); [1.75 * s, 0.25 - 1.7 * c, 18.7 - 0.25 * c] }).collect();
    o.push(add(t.tube(&collar, &[cfg.pick(0.5, 0.58), 0.62, 0.62, cfg.pick(0.5, 0.58)]), 0.12));
    let low: Vec<[f64; 3]> = collar.iter().map(|q| [q[0] * 0.96, q[1], q[2] - 0.6]).collect();
    o.push(add(t.tube(&low, &[0.6]), 0.25));
    // neckcloth
    o.push(add(t.ell([0.0, -1.45, 17.9], [0.85, 0.55, 0.7]), 0.12));
    o
}

/// Sleeve of the greatcoat with a deep cuff, a flared driving glove.
fn sleeve(cfg: &Cfg, sh: V3, e: V3, w: V3) -> Vec<Op> {
    let d = (w - e).unit();
    let mut o = vec![
        add(union![0.4; Sphere(sh, 1.5), Cone(sh, e, 1.5, 1.3), Cone(e, mix(e, w, 0.6), 1.3, 1.15)], 0.3),
        add(Disc(mix(e, w, 0.36), mix(e, w, 0.7), 1.46, 0.18), 0.06),
        add(Cone(mix(e, w, 0.62), mix(e, w, 0.8), 1.12, 0.85), 0.05),
        add(hoop(mix(e, w, 0.76), d, 1.0, cfg.pick(0.28, 0.4)), 0.06),
        add(Cone(mix(e, w, 0.75), w, 0.85, 0.7), 0.05),
    ];
    let n = basis(d, UP + v(0.3, -0.4, 0.0)).0[1];
    for u in [0.43, 0.62] {
        o.push(add(Sphere(mix(e, w, u) + n * 1.48, cfg.pick(0.3, 0.42)), 0.03));
    }
    o
}

/// Right arm up with the coach whip, its lash caught up in the fist as coachmen do.
fn whip(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let c = b.p(-7.3, -1.6, 21.4);
    let ax = b.dir(0.42, 0.12, 0.9);
    let r = cfg.r_haft(0.47);
    let sh = t.p(-2.75, 0.15, 16.0);
    let (e, w, out) = reach(sh, c, ax, r, ARMS, b.dir(-0.6, 0.5, -1.0));
    let mut o = sleeve(cfg, sh, e, w);
    // the capes lifted by the arm
    o.push(add(union![0.5; Sphere(sh + UP * 0.25, 1.95), Cone(sh + UP * 0.2, mix(sh, e, 0.62), 1.9, 1.8)], 0.5));
    o.push(add(hoop(mix(sh, e, 0.62), e - sh, 1.68, cfg.pick(0.34, 0.45)), 0.08));
    o.extend(hold(cfg, w, c, ax, out, r, 1.12, 1.0));
    let tip = c + ax * 10.5;
    o.push(add(Cone(c - ax * 2.2, c + ax * 2.2, r + 0.16, r + 0.1), 0.04));
    o.push(add(rod(c + ax * 2.0, tip, r), 0.05));
    o.push(add(Sphere(c - ax * 2.3, r + 0.35), 0.06));
    for u in [2.1, 5.0, 7.8] {
        o.push(add(hoop(c + ax * u, ax, r + 0.02, cfg.pick(0.24, 0.32)), 0.05));
    }
    // lash: from the tip out to his right and back into the fist
    let side = b.dir(-1.0, -0.1, 0.0);
    let lash = [tip, tip + ax * 0.6 + side * 0.8, tip - ax * 1.6 + side * 2.4, tip - ax * 5.0 + side * 3.2, tip - ax * 8.0 + side * 2.4, c + ax * 1.1 + side * 0.9, c + ax * 0.4 + side * 0.4];
    o.push(add(curve(&lash, &[cfg.pick(0.42, 0.52)]), 0.06));
    o
}

/// Left hand on the raised thigh, round the long horn.
fn horn(cfg: &Cfg) -> Vec<Op> {
    let (b, t) = (stand(), trunk());
    let c = b.p(4.7, -4.4, 11.0);
    let ax = b.dir(0.35, -0.35, 0.88);
    let r = cfg.pick(0.48, 0.55);
    let sh = t.p(2.75, 0.15, 15.9);
    let (e, w, out) = reach(sh, c, ax, r, ARMS, b.dir(1.0, 0.6, -0.3));
    let mut o = sleeve(cfg, sh, e, w);
    o.extend(hold(cfg, w, c, ax, out, r, 1.12, 1.0));
    let q = |s: f64| c + ax * s;
    // mouthpiece down on the thigh, bell up
    o.push(add(Cone(q(-3.0), q(3.4), r, r + 0.08), 0.05));
    o.push(add(Cone(q(-3.4), q(-2.8), 0.68, r), 0.05));
    o.push(add(Cone(q(3.2), q(5.4), r + 0.08, 0.95), 0.1));
    o.push(add(Cone(q(5.2), q(6.3), 0.9, 1.6), 0.15));
    o.push(add(hoop(q(6.25), ax, 1.5, cfg.pick(0.27, 0.38)), 0.05));
    o.push(sub(Cone(q(5.3), q(6.9), 0.3, 1.55), 0.08));
    for s in [2.0, 3.3] {
        o.push(add(hoop(q(s), ax, r + 0.03, cfg.pick(0.26, 0.34)), 0.04));
    }
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), head_frame());
    let mut o = vec![add(Cone(t.p(0.0, 0.2, 17.2), l.p(0.0, 0.4, -1.2), 1.4, 1.3), 0.25)];
    o.extend(face(cfg, &l, Mouth::Grit, (-0.08, -0.03), (0.7, 0.62), 0.0));
    // heavy brow and jaw
    o.push(add(l.tube(&[[-1.3, -1.6, 0.52], [-0.5, -2.0, 0.55], [0.0, -1.95, 0.42], [0.5, -2.0, 0.55], [1.3, -1.6, 0.52]], &[0.36]), 0.15));
    o.push(add(l.ell([0.0, -1.0, -1.75], [1.45, 1.1, 0.75]), 0.35));
    o.extend(talking(cfg, &l, 0.72, 0.52));
    o.extend(brows(cfg, &l, [(0.5, 0.9), (0.5, 0.9)], 0.24));
    for s in [-1.0, 1.0] {
        // tusk from the lower jaw
        o.push(add(l.tube(&[[s * 0.66, -2.02, -1.95], [s * 0.76, -2.36, -1.5], [s * 0.72, -2.32, -0.9]], &[cfg.pick(0.3, 0.4), cfg.pick(0.26, 0.4), cfg.tip(0.12)]), 0.05));
        // long ear under the brim
        o.push(add(l.ell_r([s * 2.35, 0.35, 0.05], [0.95, cfg.pick(0.3, 0.45), 0.52], rot(0.0, -s * 24.0, s * 24.0)), 0.12));
        o.push(add(l.cone([s * 2.5, 0.4, 0.15], [s * 3.35, 0.8, 0.55], 0.4, cfg.pick(0.2, 0.42)), 0.12));
        o.push(add(hoop(l.p(s * 2.1, 0.1, -0.75), l.dir(0.3, 1.0, 0.0), 0.42, cfg.pick(0.24, 0.36)), 0.04));
        // side whiskers down to the jaw
        for (i, y) in [-0.95, -0.5, -0.05].into_iter().enumerate() {
            let k = 0.2 * i as f64;
            o.extend(lock(cfg, &l, &[[s * 1.8, y + 0.3, 0.6], [s * 1.95, y, -0.8], [s * (1.85 - k), y - 0.25, -1.9], [s * (1.95 - k), y - 0.55, -2.6 + k]], [0.0, 1.0, 0.0], 0.2, 2, (0.36, 0.26), 0.1));
        }
    }
    // hair at the nape
    for a in linspace(110.0, 250.0, cfg.choose(9, 5)) {
        let (s, c) = f64::to_radians(a).sin_cos();
        let q = |r: f64, z: f64| [r * s, 0.15 - 1.08 * r * c, z];
        o.push(add(l.tube(&[q(1.85, 0.9), q(2.02, -0.2), q(1.9, -1.2), q(2.1, -1.9)], &[cfg.pick(0.4, 0.55), cfg.pick(0.4, 0.55), cfg.pick(0.3, 0.5)]), 0.1));
    }
    o.extend(hat(cfg, &l));
    o
}

/// Tall hat, a little back on the head: curled brim, band with a buckle.
fn hat(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let h = Local(l.p(0.0, 0.2, 1.25), l.r * rot(-5.0, 4.0, 0.0), l.s);
    let th = cfg.pick(0.24, 0.42);
    let brim = move |p: V3| {
        let q = h.local(p);
        let r = q[0].hypot(q[1]);
        // turned up at the sides, down before and behind
        let lift = ((r - 1.9) / 1.5).clamp(0.0, 1.2).powi(2) * (1.05 * (q[0] / r.max(0.1)).powi(2) - 0.3);
        smax((q[2] - lift).abs() - th, r - 3.35, 0.15) * 0.75 * h.s
    };
    let e = V3::splat(4.4);
    let mut o = vec![
        add(Func(brim, h.c - e, h.c + e), 0.05),
        add(h.disc([0.0, 0.0, -0.2], [0.0, 0.0, 2.6], 2.12, 1.98, 0.1), 0.15),
        add(h.disc([0.0, 0.0, 2.4], [0.0, 0.0, 5.0], 1.98, 2.28, 0.18), 0.1),
        add(hoop(h.p(0.0, 0.0, 0.62), h.dir(0.0, 0.0, 1.0), 2.0 * h.s, cfg.pick(0.34, 0.44)), 0.05),
        add(hoop(h.p(0.0, 0.0, 1.05), h.dir(0.0, 0.0, 1.0), 1.98 * h.s, cfg.pick(0.34, 0.44)), 0.05),
        add(h.cuboid([0.0, -2.25, 0.85], [0.55, 0.25, 0.6], 0.1), 0.05),
    ];
    if !cfg.fdm {
        o.push(sub(h.cuboid([0.0, -2.5, 0.85], [0.3, 0.2, 0.32], 0.05), 0.03));
        o.push(sub(hoop(h.p(0.0, 0.0, 5.0), h.dir(0.0, 0.0, 1.0), 1.75 * h.s, 0.09), 0.04));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![cobbles(cfg)];
    // first the coat: the opening cut into it reaches over the step and the ducks
    ops.extend(coat(cfg));
    ops.extend(coach(cfg));
    ops.extend(luggage(cfg));
    ops.extend(traffic(cfg));
    ops.extend(horn(cfg));
    ops.extend(whip(cfg));
    ops.extend(capes(cfg));
    ops.extend(head(cfg));
    let crown = head_frame().p(0.0, 0.1, 2.4)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.12), DIAM)?, &[("crown", crown)])
}

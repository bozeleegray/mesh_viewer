//! Cat (#1089), Tiny beast on a 25 mm base: a wizard's cat on the table in the study. It looks you in the eye and pushes a
//! full potion off the edge. The ink has gone over already, and one flask lies broken on the floor. A mouse with a thimble
//! for a helmet waits below for the next one. The mouse is well over life size so that it prints.
use crate::bases::base_dims;
use crate::geom::{basis, interp, modulo, rot, v, M3, UP, V3};
use crate::kits::folk::{at, finish, mouse};
use crate::kits::fur::{patch, Cap, LockFur};
use crate::kits::limbs::limb;
use crate::kits::place::{facing, two_bone, Disc, Local};
use crate::kits::rustic::yarn;
use crate::kits::sculpt::{ground, step};
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Field, Func, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
/// Axis of the table, and the height of its top.
const TABLE: (f64, f64) = (0.0, 2.2);
const TOP: f64 = 8.0;
/// Direction from the axis of the table in which the potion goes over the edge (degrees, 0 to the left, 90 to the back).
const EDGE: f64 = -50.0;
/// How far the potion has tilted.
const TILT: f64 = 28.0;

/// Direction in the plane at an angle.
fn way(deg: f64) -> V3 {
    let (s, c) = deg.to_radians().sin_cos();
    v(c, s, 0.0)
}

/// Point at a distance and an angle from the axis of the table.
fn round_table(r: f64, deg: f64, z: f64) -> V3 {
    at(TABLE.0, TABLE.1, z) + way(deg) * r
}

/// The cloth at a height: its mean radius, and how far a fold stands out or in at an angle.
fn cloth(deg: f64, z: f64) -> (f64, f64) {
    let a = deg.to_radians();
    let deep = interp(z, &[0.0, 5.0, 7.0, TOP], &[0.5, 0.36, 0.14, 0.0]);
    (interp(z, &[0.0, TOP], &[6.6, 6.05]), deep * (11.0 * a + 0.5 * (3.0 * a).sin()).cos())
}

/// Point `out` mm in front of the cloth.
fn on_cloth(deg: f64, z: f64, out: f64) -> V3 {
    let (r, fold) = cloth(deg, z);
    round_table(r + fold + out, deg, z)
}

// ------------------------------------------------------------------ signs

/// Five-pointed star of radius r, its point up (local y).
fn star(x: f64, y: f64, r: f64) -> f64 {
    let sector = PI / 2.5;
    let a = (modulo(x.atan2(y) + sector / 2.0, sector) - sector / 2.0).abs();
    let q = x.hypot(y);
    let (px, py) = (q * a.cos(), q * a.sin());
    // edge from the point to the notch between two points
    let (bx, by) = (0.5 * r * (sector / 2.0).cos(), 0.5 * r * (sector / 2.0).sin());
    let (ex, ey) = (bx - r, by);
    ((px - r) * ey - py * ex) / ex.hypot(ey)
}

/// Crescent of radius r.
fn moon(x: f64, y: f64, r: f64) -> f64 {
    (x.hypot(y) - r).max(0.8 * r - (x - 0.5 * r).hypot(y - 0.12 * r))
}

/// Flat sign with its middle at c, upright on a surface with the normal n; t is half its thickness.
fn sign(shape: fn(f64, f64, f64) -> f64, c: V3, n: V3, r: f64, t: f64) -> Op {
    let m = basis(n, UP);
    let f = move |p: V3| {
        let q = m.inv(p - c);
        shape(q[0], q[1], r).max(q[2].abs() - t)
    };
    add(Func(f, c - V3::splat(r + t), c + V3::splat(r + t)), 0.03)
}

// ------------------------------------------------------------------ the study

/// Floor boards with staggered ends, nails and grain.
fn floor(cfg: &Cfg) -> Op {
    let (cut, wide) = (cfg.pick(0.3, 0.36), cfg.pick(0.16, 0.26));
    let grain = cfg.pick(0.05, 0.0);
    ground(base_dims(DIAM).1, base_dims(DIAM).2, 0.9, move |x, y| {
        let row = (y / 2.7).floor();
        let across = (y / 2.7 - row - 0.5).abs() * 2.7;
        let u = modulo(x + 4.3 * row, 11.0) - 5.5;
        let joint = (1.35 - across).min(5.5 - u.abs());
        let nail = (5.5 - u.abs() - 0.7).hypot(across - 0.7);
        let lines = (6.5 * y + 0.7 * (0.8 * x + 2.1 * row).sin()).sin();
        0.5 + 0.05 * (2.7 * row).sin() + grain * lines - cut * step(wide, 0.0, joint) - 0.14 * step(0.32, 0.18, nail)
    })
}

/// Where stars and moons are sewn on the cloth (degrees).
const SIGNS: [f64; 8] = [-96.0, -66.0, -30.0, 6.0, 42.0, 78.0, 114.0, 150.0];

/// A sign and its height on the cloth: stars and moons in turn.
fn sewn(i: usize) -> (fn(f64, f64, f64) -> f64, f64) {
    if i % 2 == 0 { (star, 5.4) } else { (moon, 3.7) }
}

/// Round table under a cloth that hangs to the floor in folds, with stars and moons sewn on.
fn table(cfg: &Cfg) -> Vec<Op> {
    let c = round_table(0.0, 0.0, 0.0);
    let (size, high) = (cfg.pick(1.1, 1.35), cfg.pick(0.26, 0.32));
    let drape = move |p: V3| {
        let q = p - c;
        let deg = q[1].atan2(q[0]).to_degrees();
        let (r, fold) = cloth(deg, q[2]);
        // the signs follow the folds
        let mark = |(i, &at): (usize, &f64)| {
            let (shape, z) = sewn(i);
            let u = (modulo(deg - at + 180.0, 360.0) - 180.0).to_radians() * r;
            step(0.07, -0.07, shape(u, q[2] - z, size))
        };
        let raised = high * SIGNS.iter().enumerate().map(mark).fold(0.0, f64::max);
        let hem = 0.16 * step(0.24, 0.06, (q[2] - 1.35).abs());
        0.8 * smax(q[0].hypot(q[1]) - r - fold - raised + hem, q[2] - TOP, 0.5)
    };
    let mut ops = vec![
        add(Func(drape, c - v(7.6, 7.6, 0.6), c + v(7.6, 7.6, TOP + 0.1)), 0.05),
        sub(Ring(c + UP * (TOP + 0.04), UP, 5.1, cfg.pick(0.17, 0.26)), 0.05),
    ];
    if !cfg.fdm {
        for (i, &deg) in SIGNS.iter().enumerate() {
            ops.push(add(Sphere(on_cloth(deg + 9.0, 9.2 - sewn(i).1, 0.0), 0.3), 0.03));
        }
    }
    ops
}

/// Ink bottle on its side; the ink has run over the edge and down the cloth.
fn ink(cfg: &Cfg) -> Vec<Op> {
    let deg = 244.0;
    let (c, d) = (round_table(4.3, deg, TOP + 0.85), way(deg));
    let mut ops = vec![
        add(Disc::new(c - d * 1.15, c + d * 0.45, 1.05, 1.05), 0.05),
        add(Disc::new(c + d * 0.3, c + d * 1.2, 0.62, 0.62), 0.12),
        add(Ring(c + d * 1.15, d, 0.55, cfg.pick(0.3, 0.38)), 0.05),
        sub(Cone(c + d * 0.9, c + d * 2.0, 0.3, 0.36), 0.03),
        add(Ellipsoid(round_table(5.35, deg, TOP), v(1.05, 1.7, cfg.pick(0.34, 0.46)), rot(0.0, 0.0, deg)), 0.1),
    ];
    let r = cfg.pick(0.38, 0.52);
    for (turn, end) in [(-4.0, 4.6), (6.0, 2.6)] {
        let a = deg + turn;
        let mut run = vec![round_table(5.4, a, TOP - 0.05), on_cloth(a, TOP - 0.35, 0.05)];
        let mut z = TOP - 1.4;
        while z > end {
            run.push(on_cloth(a, z, 0.05));
            z -= 1.0;
        }
        run.push(on_cloth(a, end, 0.05));
        ops.push(add(limb(&run, &[r, r, r * 0.95], 5), 0.1));
        ops.push(add(Ellipsoid(on_cloth(a, end, 0.08), v(r * 1.3, r * 1.3, r * 1.7), M3::ID), 0.1)); // drop
    }
    if !cfg.fdm {
        // the cat has walked through it
        for (x, y, turn) in [(0.5, -2.4, -60.0), (1.5, -0.7, -25.0)] {
            let l = Local::new(at(x, y, TOP), rot(0.0, 0.0, turn), 1.0);
            ops.push(sub(l.ell([0.0, 0.2, 0.05], [0.4, 0.32, 0.24]), 0.03));
            for (u, w) in [(-0.42, -0.24), (0.0, -0.45), (0.42, -0.24)] {
                ops.push(sub(l.ell([u, w, 0.05], [0.16, 0.2, 0.2]), 0.03));
            }
        }
    }
    ops
}

/// Foot, axis and middle of the belly of the potion.
fn potion_frame() -> (V3, V3, V3) {
    let (s, c) = TILT.to_radians().sin_cos();
    let axis = way(EDGE) * s + UP * c;
    let foot = round_table(5.15, EDGE, TOP + 0.3);
    (foot, axis, foot + axis * 1.9)
}
const BELLY: f64 = 1.95;

/// The potion on its way over the edge. What is in it stays level.
fn potion(cfg: &Cfg) -> Vec<Op> {
    let (foot, a, m) = potion_frame();
    let n = v(0.45, -0.88, 0.1).unit();
    vec![
        add(Sphere(m, BELLY), 0.12),
        add(Disc::new(foot, foot + a * 0.6, 1.5, 1.45), 0.2),
        add(Disc::new(foot + a * 3.3, foot + a * 5.2, 0.78, 0.74), 0.3),
        add(Ring(foot + a * 5.05, a, 0.72, cfg.pick(0.34, 0.4)), 0.05),
        add(Disc::new(foot + a * 5.0, foot + a * 6.1, 0.55, 0.68), 0.04), // cork
        sub(Ring(m + UP * 0.45, UP, (BELLY * BELLY - 0.45 * 0.45_f64).sqrt() + 0.03, cfg.pick(0.14, 0.22)), 0.04),
        sign(star, m + n * BELLY - UP * 0.5, (n - UP * 0.25).unit(), cfg.pick(0.85, 1.0), cfg.pick(0.36, 0.42)),
    ]
}

/// What is left of the flask before that one: the lower half, its neck still corked, shards and a puddle.
fn broken_flask(cfg: &Cfg) -> Vec<Op> {
    let c = at(0.2, -8.2, 1.95);
    let inner = cfg.pick(1.15, 0.85);
    let turn = rot(9.0, -12.0, 0.0);
    let half = move |p: V3| {
        let q = turn.inv(p - c);
        let a = q[1].atan2(q[0]) / (2.0 * PI);
        let teeth = |n: f64| (modulo(a * n, 1.0) - 0.5).abs() * 2.0;
        let edge = 0.05 + 0.75 * teeth(5.0) + 0.3 * teeth(3.0);
        (q.len() - 1.85).max(inner - q.len()).max(0.6 * (q[2] - edge))
    };
    let mut ops = vec![
        add(Ellipsoid(at(0.5, -8.1, 0.42), v(3.0, 1.9, cfg.pick(0.34, 0.42)), rot(0.0, 0.0, -8.0)), 0.05),
        add(Ellipsoid(at(-1.9, -6.5, 0.42), v(0.9, 0.6, 0.32), M3::ID), 0.05),
        add(Func(half, c - V3::splat(1.95), c + V3::splat(1.95)), 0.08),
    ];
    let (n, d) = (at(2.6, -9.6, 0.95), v(0.75, 0.62, 0.05).unit());
    ops.extend([
        add(Disc::new(n - d * 0.8, n + d * 0.7, 0.72, 0.66), 0.03),
        add(Ring(n + d * 0.7, d, 0.62, cfg.pick(0.32, 0.38)), 0.04),
        add(Disc::new(n + d * 0.6, n + d * 1.5, 0.48, 0.58), 0.03),
    ]);
    for (x, y, e, turn) in [(3.1, -7.5, 0.75, 20.0), (-2.2, -9.2, 0.7, -50.0)] {
        // three-sided, stuck in the floor with one edge
        let m = rot(24.0, 14.0, turn);
        let q = at(x, y, 0.6);
        let t = cfg.pick(0.32, 0.5);
        let sliver = move |p: V3| {
            let w = m.inv(p - q);
            let side = |deg: f64, r: f64| w[0] * deg.to_radians().cos() + w[1] * deg.to_radians().sin() - r;
            side(90.0, 0.5 * e).max(side(205.0, 0.6 * e)).max(side(-20.0, 0.8 * e)).max(w[2].abs() - t)
        };
        ops.push(add(Func(sliver, q - V3::splat(2.0 * e), q + V3::splat(2.0 * e)), 0.03));
    }
    ops
}

/// The wizard's hat where it fell, its point bent over.
fn hat(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let t = cfg.pick(0.3, 0.42);
    let c = l.p(0.0, 0.0, 0.35);
    let m = l.r;
    let brim = move |p: V3| {
        let q = m.inv(p - c);
        let (r, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let wave = 0.2 * (3.0 * a + 0.6).sin() * step(1.4, 2.7, r);
        let e = (r - (2.65 - t)).max(0.0);
        // solid below, so that nothing hangs over the floor
        0.85 * e.hypot((q[2] - wave).max(0.0)) - 0.85 * t
    };
    let body: [[f64; 3]; 6] = [[0.0, 0.0, 0.3], [0.0, 0.0, 1.5], [0.05, 0.1, 2.9], [0.55, 0.25, 4.1], [1.45, 0.3, 4.75], [2.2, 0.2, 4.45]];
    let mut ops = vec![
        add(Func(brim, c - v(2.8, 2.8, 0.8), c + v(2.8, 2.8, 0.7)), 0.05),
        add(l.tube(&body, &[1.75, 1.5, 1.15, 0.85, 0.62, cfg.pick(0.42, 0.52)]), 0.25),
        add(Ring(l.p(0.0, 0.0, 1.0), UP, 1.6, cfg.pick(0.3, 0.38)), 0.05),
        sign(star, l.p(0.0, -1.32, 2.35), l.dir(0.0, -1.0, 0.25), cfg.pick(0.85, 1.0), 0.34),
    ];
    for (z, s) in [(3.15, 1.0), (3.75, -1.0)] {
        // creases where it bends
        ops.push(sub(l.tube(&[[-1.2, -0.2 * s, z + 0.35], [0.0, -1.15, z], [1.25, -0.5, z - 0.1]], &[0.1, 0.17, 0.1]), 0.1));
    }
    ops
}

/// Ball of yarn the cat has no eyes for, its end loose on the floor.
fn wool(cfg: &Cfg, c: V3) -> Vec<Op> {
    let mut ops = yarn(cfg, c, 1.45, rot(20.0, 10.0, 40.0));
    let r = cfg.pick(0.3, 0.5);
    ops.push(add(limb(&[c + v(0.2, -0.8, -1.05), c + v(0.3, -1.7, -1.05), c + v(-0.5, -2.6, -1.1), c + v(0.3, -3.5, -1.1)], &[r, r], 6), 0.05));
    ops
}

/// The mouse under the potion, a thimble on its head.
fn guard(cfg: &Cfg) -> Vec<Op> {
    let l = Local::new(at(5.9, -6.7, 0.45), rot(0.0, 0.0, -12.0), 1.55);
    let mut ops = mouse(cfg, &l, &[[0.0, 0.7, 0.25], [0.7, 1.2, 0.14], [1.4, 0.8, 0.12], [1.5, 0.1, 0.12]]);
    ops.push(add(l.disc([0.0, 0.02, 1.72], [0.0, 0.1, 2.75], 0.63, 0.5, 0.12), 0.03));
    ops.push(add(Ring(l.p(0.0, 0.03, 1.84), l.dir(0.0, 0.08, 1.0), 0.6 * l.s, cfg.pick(0.24, 0.36)), 0.03));
    if !cfg.fdm {
        for row in 0..2 {
            for i in 0..9 {
                let a = 40.0 * f64::from(i) + 20.0 * f64::from(row);
                let (z, r) = (2.15 + 0.27 * f64::from(row), 0.6 - 0.035 * f64::from(row));
                ops.push(sub(l.sphere([r * way(a)[0], 0.06 + r * way(a)[1], z], 0.09), 0.02));
            }
        }
    }
    ops
}

// ------------------------------------------------------------------ the cat

/// The cat sits on the table (a little sunk in, so that it holds), turned a little toward the potion.
fn cat_frame() -> Local {
    Local::new(at(-0.9, 3.2, TOP - 0.15), rot(0.0, 0.0, 18.0), 1.0)
}

/// Its head, turned back to whoever is watching.
fn head_frame() -> Local {
    Local::new(cat_frame().p(0.0, -1.2, 10.4), rot(-2.0, 6.0, -10.0), 1.0)
}

/// Paw in a frame with its toes along -y and the upper side up; the sole is at z = 0.
fn paw(cfg: &Cfg, l: &Local) -> (Vec<Op>, Vec<Op>) {
    let mut body = vec![add(l.ell([0.0, 0.1, 0.55], [0.76, 0.95, 0.6]), 0.2)];
    let mut toes = Vec::new();
    for (x, y) in [(-0.45, -0.5), (0.0, -0.68), (0.45, -0.5)] {
        body.push(add(l.ell([x, y, 0.42], [0.31, 0.42, 0.42]), 0.08));
    }
    for x in [-0.23, 0.23] {
        toes.push(sub(l.cone([x, -0.75, 0.85], [x * 1.1, -1.2, 0.2], 0.09, 0.09), cfg.pick(0.04, 0.08)));
    }
    (body, toes)
}

/// Middle line of the trunk from the rump to the neck, with its radii.
const SPINE: [[f64; 3]; 5] = [[0.0, 1.9, 2.3], [0.0, 1.7, 4.0], [0.0, 1.0, 5.9], [0.0, 0.1, 7.6], [0.0, -0.65, 9.4]];
const GIRTH: [f64; 5] = [2.5, 2.5, 2.15, 1.75, 1.5];

/// The tail, over the back of the table, round to its right and down the cloth, the tip curled up.
fn tail() -> Vec<V3> {
    let mut p = vec![cat_frame().p(0.0, 3.4, 1.2), round_table(5.0, 104.0, TOP + 0.65), round_table(5.15, 128.0, TOP + 0.6), round_table(5.4, 150.0, TOP + 0.55), round_table(6.1, 168.0, TOP + 0.1)];
    for (deg, z) in [(178.0, 6.5), (185.0, 4.8), (194.0, 3.3), (205.0, 2.7), (214.0, 3.4), (215.0, 4.7)] {
        // on the cloth, but only half as deep into its folds
        let (r, fold) = cloth(deg, z);
        p.push(round_table(r + 0.5 * fold + 0.3, deg, z));
    }
    p
}

/// Trunk, legs, tail and head without face, and what is cut into them after the fur.
fn body(cfg: &Cfg) -> (Vec<Op>, Vec<Op>) {
    let l = cat_frame();
    let mut ops = vec![
        add(l.ell([0.0, 1.5, 2.3], [2.7, 2.7, 2.4]), 0.0),
        add(l.tube(&SPINE, &GIRTH), 0.7),
        add(l.ell([0.0, -0.6, 6.5], [1.75, 1.5, 2.1]), 0.6), // chest
        add(limb(&tail(), &[0.95, 0.8, 0.72, 0.68, 0.64, 0.6], 7), 0.35),
    ];
    let mut cuts = Vec::new();
    let mut step_on = |l: &Local, ops: &mut Vec<Op>| {
        let (b, c) = paw(cfg, l);
        ops.extend(b);
        cuts.extend(c);
    };
    for s in [-1.0, 1.0] {
        ops.push(add(l.ell_r([s * 1.95, 0.75, 1.95], [1.2, 2.15, 1.85], rot(-14.0, 0.0, s * 8.0)), 0.3)); // thigh
        ops.push(add(l.cone([s * 2.15, 1.0, 0.65], [s * 2.2, -1.1, 0.6], 0.65, 0.6), 0.25));
        step_on(&Local::new(l.p(s * 2.25, -1.35, 0.0), l.r * rot(0.0, 0.0, s * 9.0), 1.0), &mut ops);
    }
    // the leg it stands on
    ops.push(add(l.tube(&[[-1.15, -0.55, 6.2], [-1.2, -0.45, 4.0], [-1.0, -1.15, 2.0], [-0.95, -1.4, 0.7]], &[1.15, 0.9, 0.68, 0.64]), 0.4));
    step_on(&Local::new(l.p(-0.95, -1.6, 0.0), l.r, 1.0), &mut ops);
    // the leg that pushes: the sole lies on the shoulder of the flask
    let (_, _, m) = potion_frame();
    let out = (UP * 0.66 - way(EDGE) * 0.75).unit();
    let toes = way(EDGE).perp(out);
    let sole = m + out * (BELLY - 0.12);
    let foot = Local::new(sole + toes * 0.2, facing(toes, out), 1.0);
    let sh = l.p(1.2, -0.85, 6.3);
    let (elbow, wrist) = two_bone(sh, foot.p(0.0, 0.5, 0.65), 2.9, 3.1, v(0.7, 0.3, -0.7));
    ops.push(add(limb(&[sh, elbow, wrist], &[1.1, 0.82, 0.62], 7), 0.4));
    step_on(&foot, &mut ops);

    let h = head_frame();
    ops.push(add(h.ell([0.0, 0.0, 0.0], [2.4, 2.15, 2.05]), 0.35));
    for s in [-1.0, 1.0] {
        ops.push(add(h.ell([s * 1.3, -0.75, -0.6], [1.15, 1.05, 0.95]), 0.3)); // cheek
        for (a, b) in [([s * 1.9, -0.45, -0.55], [s * 2.75, -0.15, -1.0]), ([s * 1.65, -0.5, -1.0], [s * 2.25, -0.25, -1.65])] {
            ops.push(add(h.cone(a, b, 0.55, cfg.pick(0.22, 0.42)), 0.15));
        }
        ops.push(add(h.cone([s * 1.2, 0.1, 1.2], [s * 1.75, 0.15, 3.05], 1.0, cfg.pick(0.3, 0.48)), 0.2)); // ear
    }
    (ops, cuts)
}

/// Short coat, longer on the chest and the tail; the face stays smooth.
fn coat(cfg: &Cfg, f: &mut Field) {
    let (l, h) = (cat_frame(), head_frame());
    let quiet: Vec<Cap> = vec![(h.p(-0.7, -1.9, 0.0), h.p(0.7, -1.9, 0.0), 1.1), (h.p(-1.75, -0.4, 2.6), h.p(-1.4, -0.4, 2.0), 0.7), (h.p(1.75, -0.4, 2.6), h.p(1.4, -0.4, 2.0), 0.7)];
    let p = |i: usize| l.at(V3(SPINE[i]));
    let regions = [
        (vec![(p(2), p(4), 2.3)], l.dir(0.0, 0.35, -1.0), 0.8, 1.7, 0.24),
        (vec![(p(0), p(2), 3.0)], l.dir(0.0, 0.45, -1.0), 0.85, 1.8, 0.22),
        (vec![(l.p(0.0, -1.5, 8.0), l.p(0.0, -1.7, 5.4), 1.0)], l.dir(0.0, -0.15, -1.0), 0.95, 1.9, 0.3), // chest
        (vec![(h.p(0.0, 0.5, 0.2), h.p(0.0, 0.9, -0.4), 2.0)], h.dir(0.0, 0.8, -0.6), 0.75, 1.5, 0.18),
    ];
    for (i, (caps, flow, width, length, amp)) in regions.into_iter().enumerate() {
        patch(f, &LockFur::new(cfg, caps, flow, width, length, amp, 10891 + 7 * i as u64), &quiet, 0.8);
    }
    for (i, w) in tail().windows(2).enumerate().skip(1) {
        patch(f, &LockFur::new(cfg, vec![(w[0], w[1], 0.75)], w[1] - w[0], 0.7, 1.3, 0.2, 10931 + i as u64), &[], 0.6);
    }
}

/// Tabby stripes over back and flanks, rings round the tail.
fn stripes(cfg: &Cfg, f: &mut Field) {
    let l = cat_frame();
    let r = cfg.pick(0.15, 0.24);
    let mut ops = Vec::new();
    for (i, z) in [2.4, 3.6, 4.8, 6.0, 7.1].into_iter().enumerate() {
        let y = interp(z, &[2.3, 4.0, 5.9, 7.6], &[1.9, 1.7, 1.0, 0.1]);
        for s in [-1.0, 1.0] {
            // from beside the spine forward and down over the flank
            let line: Vec<V3> = [68.0, 48.0, 28.0, 10.0]
                .into_iter()
                .enumerate()
                .filter_map(|(k, a)| {
                    let d = way(a);
                    let from = l.p(0.0, y, z - 0.22 * k as f64 - 0.1 * (i % 2) as f64);
                    f.surface_point(from, l.dir(s * d[0], d[1], 0.0), 4.0)
                })
                .collect();
            if line.len() == 4 {
                ops.push(sub(limb(&line, &[r * 0.7, r, r, r * 0.6], 5), 0.08));
            }
        }
    }
    let t = tail();
    for w in t.windows(2).skip(2) {
        ops.push(sub(Ring((w[0] + w[1]) / 2.0, (w[1] - w[0]).unit(), 0.72, cfg.pick(0.16, 0.22)), 0.08));
    }
    f.apply_ops(&ops);
}

/// Heavy-lidded eyes, nose, a smirk, hollow ears (one with a bite out of it), whiskers laid on the cheeks.
fn face(cfg: &Cfg, f: &mut Field) {
    let h = head_frame();
    let groove = cfg.pick(0.1, 0.16);
    let mut ops = vec![
        add(h.cone([0.0, -1.35, 0.55], [0.0, -2.15, -0.05], 0.68, 0.46), 0.25), // bridge
        add(h.ell([0.0, -1.75, -1.15], [0.65, 0.55, 0.45]), 0.15),              // chin
    ];
    for s in [-1.0, 1.0] {
        ops.push(add(h.ell([s * 0.52, -2.0, -0.6], [0.7, 0.6, 0.5]), 0.1));
        ops.push(add(h.sphere([s * 1.02, -1.52, 0.36], 0.66), 0.03));
        ops.push(add(h.cone([s * 0.42, -1.95, 0.68], [s * 1.72, -1.5, 0.92], cfg.pick(0.32, 0.38), cfg.pick(0.28, 0.36)), 0.06)); // lid
        ops.push(sub(h.cone([s * 1.33, -0.85, 1.45], [s * 1.72, -0.4, 2.65], 0.52, 0.17), 0.08));
        ops.push(sub(h.ell([s * 1.05, -2.18, 0.28], [cfg.pick(0.14, 0.22), 0.2, 0.36]), 0.03)); // pupil
    }
    ops.push(add(h.ell([0.0, -2.5, -0.12], [cfg.pick(0.38, 0.46), 0.26, 0.26]), 0.04));
    ops.push(sub(h.sphere([-2.12, 0.1, 2.35], 0.34), 0.04)); // lost in a fight
    f.apply_ops(&ops);
    // the mouth, cut along the surface: from the nose down, and out to both corners, drawn up into a smirk
    let on = |f: &Field, x: f64, z: f64| f.surface_point(h.p(0.0, -1.1, -0.7), h.dir(x, -1.2, z + 0.7), 3.0);
    let mut mouth = Vec::new();
    for way in [vec![(0.0, -0.4), (0.0, -0.6), (0.0, -0.82)], vec![(0.0, -0.82), (0.35, -0.98), (0.8, -0.95), (1.2, -0.68)], vec![(0.0, -0.82), (-0.35, -0.98), (-0.8, -0.95), (-1.25, -0.55)]] {
        let line: Vec<V3> = way.iter().filter_map(|&(x, z)| on(f, x, z)).collect();
        if line.len() == way.len() {
            mouth.push(sub(limb(&line, &[groove, groove, groove * 0.8], 5), 0.04));
        }
    }
    f.apply_ops(&mouth);
    if !cfg.fdm {
        let mut whiskers = Vec::new();
        for s in [-1.0, 1.0] {
            for (z, up) in [(-0.32, 0.12), (-0.6, -0.08), (-0.85, -0.3)] {
                let line: Vec<V3> = [(0.9, -1.9), (1.45, -1.45), (1.9, -0.95)]
                    .into_iter()
                    .enumerate()
                    .filter_map(|(k, (x, y))| f.surface_point(h.p(0.0, -0.4, z), h.dir(s * x, y + 0.4, up * k as f64 * 0.5), 4.0))
                    .collect();
                if line.len() == 3 {
                    whiskers.push(add(limb(&line, &[0.16, 0.14, 0.12], 5), 0.03));
                }
            }
        }
        f.apply_ops(&whiskers);
    }
}

/// Collar with a bell.
fn collar(cfg: &Cfg) -> Vec<Op> {
    let l = cat_frame();
    let bell = l.p(0.0, -2.35, 7.7);
    let mut ops = vec![
        add(Ring(l.p(0.0, -0.3, 8.25), l.dir(0.0, -0.3, 1.0), 1.75, cfg.pick(0.36, 0.44)), 0.05),
        add(Sphere(bell, cfg.pick(0.62, 0.72)), 0.05),
    ];
    if !cfg.fdm {
        ops.push(sub(Ring(bell, UP, 0.64, 0.09), 0.02));
        ops.push(sub(Cone(bell + l.dir(0.0, -1.0, -0.5) * 0.6, bell + l.dir(0.0, -0.4, -1.0) * 0.65, 0.12, 0.12), 0.02));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let r = base_dims(DIAM).0;
    let mut f = Field::new(at(-r, -r, -0.7), at(r, r, 22.6), cfg.vox(0.1));
    // the cat first: its fur must not run over the table
    let (ops, cuts) = body(cfg);
    f.apply_ops(&ops);
    coat(cfg, &mut f);
    stripes(cfg, &mut f);
    f.apply_ops(&cuts);
    face(cfg, &mut f);
    f.apply_ops(&collar(cfg));
    let crown = f.surface_point(head_frame().c, UP, 4.0).ok_or("no head")?;

    // the study in a field of its own, so that its cuts stay out of the cat
    let mut room = f.like();
    room.apply_ops(&[floor(cfg)]);
    for part in [
        table(cfg),
        ink(cfg),
        potion(cfg),
        broken_flask(cfg),
        hat(cfg, &Local::new(at(-5.7, -6.4, 0.35), rot(0.0, 0.0, -35.0), 1.0)),
        wool(cfg, at(9.0, -0.4, 1.8)),
        guard(cfg),
    ] {
        room.apply_ops(&part);
    }
    f.merge(&room);
    figure(finish(cfg, f, DIAM)?, &[("top", crown[2] - base_dims(DIAM).1)])
}

//! Gate Sentry (#1757), dragonborn, Medium NPC, 25 mm base: a dust cloud in the south; he shades his eyes with his hand and
//! cannot make it out. On the parapet beside him a gecko has risen on its hind legs, shades its eyes with one foot and cannot
//! make it out either.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::*;
use crate::kits::forest_folk::*;
use crate::kits::lizard;
use crate::kits::rustic::Hold;
use crate::kits::steppe_folk::sleeve_on;
use crate::kits::temple_folk::bare_leg;
use crate::sdf::{add, ops_bounds, rod, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// The wall at his left and its corner post.
const WALL: (f64, f64) = (8.1, 4.4);
const POST: V3 = v(7.3, -5.2, H);
const POST_TALL: f64 = 7.2;

fn body() -> Body {
    Body::new(at(-1.3, 1.5, SAND - 0.05), rot(0.0, 0.0, 6.0), rot(2.0, 0.0, 6.0), rot(4.0, 0.0, 14.0), 1.0)
}

fn gate(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![sand(cfg, DIAM, 1757, 24.0)];
    let h = cfg.pick(1.12, 1.45);
    let (x, tall) = WALL;
    o.push(add(mud_wall(cfg, Local(at(x, 0.4, -0.2), M3::ID, 1.0), [1.25, 6.2, 0.5 * tall], h, 1757), 0.05));
    o.push(add(mud_wall(cfg, Local(at(4.4, -7.0, -0.2), M3::ID, 1.0), [3.6, 1.15, 0.36 * tall], h, 1758), 0.05));
    o.push(add(mud_wall(cfg, Local(POST - UP * 0.2, M3::ID, 1.0), [1.75, 1.75, 0.5 * POST_TALL + 0.1], h, 1759), 0.05));
    o.push(add(mud_wall(cfg, Local(at(x, 4.9, -0.2), M3::ID, 1.0), [1.25, 1.6, 0.5 * (tall + 2.3)], h, 1760), 0.05));
    // cap of plaster on the post, broken at one corner
    o.push(add(Cuboid(POST + UP * POST_TALL, v(1.95, 1.95, cfg.fdm_min(0.36, 0.5)), 0.15, M3::ID), 0.05));
    o.push(sub(Cuboid(POST + v(-1.9, -1.9, POST_TALL + 0.1), v(0.75, 0.6, 0.6), 0.1, rot(8.0, 10.0, 30.0)), 0.08));
    // drifts against the walls, two fallen bricks
    for (x, y, rx, ry, z) in [(6.2, 0.6, 1.7, 4.6, 1.5), (3.6, -5.4, 3.0, 1.3, 1.1), (-7.4, 6.0, 3.2, 1.9, 0.9)] {
        o.push(add(Ellipsoid(at(x, y, 0.1), v(rx, ry, z), rot(0.0, 0.0, 6.0)), 0.7));
    }
    for (x, y, turn) in [(1.2, -9.6, 25.0), (-1.6, -8.6, -40.0)] {
        o.push(add(Cuboid(at(x, y, SAND + 0.3), v(1.05, 0.62, 0.5), 0.14, rot(6.0, -9.0, turn)), 0.1));
    }
    o
}

/// Water jar in the shade behind him, with a cup over its neck.
fn jar(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-7.4, 5.3, SAND - 0.3), rot(0.0, 0.0, 20.0), 1.0);
    let mut o = vec![add(turned(l, &[(0.0, 1.0), (0.6, 1.4), (2.0, 2.2), (3.4, 2.45), (4.6, 2.0), (5.5, 1.15), (6.2, 0.95), (6.7, 1.3)]), 0.1)];
    o.push(add(hoop(l.p(0.0, 0.0, 6.55), UP, 1.12, cfg.pick(0.3, 0.42)), 0.05));
    for z in cfg.choose(vec![3.9, 4.35], vec![4.2]) {
        o.push(sub(hoop(l.p(0.0, 0.0, z), UP, interp(z, &[(3.4, 2.47), (4.6, 2.04)]), cfg.pick(0.12, 0.2)), 0.04));
    }
    if !cfg.fdm {
        for i in 0..14 {
            // zigzag round the shoulder
            let q = |k: usize| { let a = std::f64::consts::TAU * k as f64 / 14.0; let z = if k % 2 == 0 { 3.0 } else { 3.6 }; l.p(2.45 * a.cos(), 2.45 * a.sin(), z) };
            o.push(sub(rod(q(i), q(i + 1), 0.12), 0.03));
        }
    }
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 1.0, 0.0, 6.1], [s * 2.0, 0.0, 6.2], [s * 2.35, 0.0, 5.2], [s * 1.85, 0.0, 4.4]], &[cfg.pick(0.36, 0.48)]), 0.1));
    }
    o.push(add(l.cone([0.0, 0.0, 6.7], [0.0, 0.0, 7.7], 1.05, 0.75), 0.05));
    o
}

/// The gecko on the corner post.
fn gecko(cfg: &Cfg) -> Vec<Op> {
    let l = Local(POST + v(0.1, 0.0, POST_TALL + 0.3), rot(0.0, 0.0, 14.0), 1.05);
    let t = cfg.pick(0.3, 0.44);
    let mut o = vec![
        add(l.tube(&[[0.0, 0.35, 0.65], [0.0, 0.2, 1.5], [0.0, 0.0, 2.5]], &[0.5, 0.62, 0.45]), 0.08),
        add(l.ell_r([0.0, -0.35, 3.05], [0.62, 0.88, 0.45], rot(6.0, 0.0, 0.0)), 0.12),
        add(l.tube(&[[0.0, 0.5, 0.6], [0.35, 1.3, 0.2], [1.1, 1.5, 0.2], [1.5, 0.8, 0.25]], &[0.44, 0.4, t, t]), 0.08),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.45, -0.25, 3.35], 0.32), 0.05)); // eyes, bulging
        o.push(add(l.tube(&[[s * 0.35, 0.35, 0.75], [s * 0.95, -0.1, 0.8], [s * 0.75, 0.1, 0.2]], &[0.42, 0.36, t]), 0.06));
        for x in [-0.32, 0.0, 0.32] {
            o.push(add(l.cone([s * 0.75, 0.0, 0.15], [s * 0.75 + x, -0.75, 0.12], t, t), 0.04));
        }
    }
    // left foot over its brow, right one on its hip
    o.push(add(l.tube(&[[0.45, 0.0, 2.3], [1.35, -0.3, 2.75], [1.05, -0.75, 3.6]], &[0.36, t, t]), 0.06));
    o.push(add(l.cone([1.05, -0.75, 3.62], [-0.1, -0.95, 3.72], t, t), 0.05));
    o.push(add(l.tube(&[[-0.45, 0.0, 2.3], [-1.2, 0.05, 1.8], [-0.5, -0.1, 1.2]], &[0.36, t, t]), 0.06));
    o
}

fn coat() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.12 * ((8.0 - z) / 4.0).clamp(0.0, 1.0) * (6.0 * a).cos()
    }
    let rows = vec![[4.2, 3.3, 3.0, 0.0, 0.0], [7.0, 2.95, 2.55, 0.0, 0.05], [10.2, 2.45, 1.95, 0.0, 0.05]];
    Gown { rows, folds, frame: body().stand }
}

fn mantle() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.24 * ((14.0 - z) / 10.0).clamp(0.0, 1.0) * (6.0 * a).cos()
    }
    let rows = vec![
        [1.2, 4.1, 3.5, 0.0, 1.5],
        [8.0, 3.55, 2.95, 0.0, 1.0],
        [13.0, 3.2, 2.4, 0.0, 0.55],
        [15.3, 3.05, 2.0, 0.0, 0.4],
        [16.4, 2.2, 1.75, 0.0, 0.35],
        [17.4, 1.85, 1.75, 0.0, 0.3],
    ];
    Gown { rows, folds, frame: body().trunk }
}

/// Bare shin with a greave, and a foot with three claws and a spur.
fn leg(cfg: &Cfg, s: f64, y: f64) -> Vec<Op> {
    let b = body();
    let f = b.stand.dir(0.35 * s, -1.0, 0.0).unit();
    let (k, a) = two_bone(b.hip(s), b.stand.p(1.9 * s, y, 1.3), 4.4, 4.3, f);
    let mut o = bare_leg([b.hip(s), k, a], f * -1.0, 1.0);
    o.push(add(union![0.4; Cone(b.hip(s), k, 1.7, 1.4), Ellipsoid(k, v(1.45, 1.45, 1.1), basis(a - k, f))], 0.3));
    let d = (a - k).unit();
    o.push(add(Cone(mix(k, a, 0.2) + f * 0.22, mix(k, a, 0.88) + f * 0.12, 1.12, 0.88), 0.05));
    for t in [0.2, 0.86] {
        o.push(add(hoop(mix(k, a, t) + f * 0.15, d, 1.22 - 0.36 * t, cfg.pick(0.28, 0.42)), 0.05));
    }
    let side = f.cross(UP);
    o.push(add(union![0.4; Ellipsoid(a - UP * 0.35, v(0.85, 0.95, 0.75), basis(UP, f)), Cone(a - UP * 0.3, a + f * 1.5 - UP * 0.72, 0.75, 0.68)], 0.15));
    let claw = |p: V3, d: V3| add(curve(&[p, p + d * 0.55 + UP * 0.12, p + d * 1.05 - UP * 0.25], &[cfg.pick(0.36, 0.48), 0.33, cfg.pick(0.25, 0.42)]), 0.04);
    for t in [-1.0, 0.0, 1.0] {
        let e = (f + side * (0.4 * t)).unit();
        let q = a + e * (2.35 - 0.2 * t * t) - UP * 0.85;
        o.push(add(Cone(a + e * 1.0 - UP * 0.65, q, 0.56, 0.47), 0.1));
        o.push(claw(q + e * 0.15, e));
    }
    o.push(claw(a - f * 0.8 - UP * 0.75, f * -0.9));
    o
}

fn clothes(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let mut o = leg(cfg, -1.0, -0.2);
    o.extend(leg(cfg, 1.0, -1.2));
    let (k, j) = (coat(), b.jerkin(1.08, 0.12));
    let mut late = scales(cfg, &k, (4.7, 8.9), (-180.0, 180.0), 20);
    late.extend(scales(cfg, &j, (10.5, 15.1), (-96.0, 96.0), 11));
    late.push(add(k.band(-180.0, 180.0, 4.35, 0.05, cfg.pick(0.34, 0.46)), 0.05));
    // sash under a belt
    for z in [9.2, 9.75] {
        late.push(add(j.band(-180.0, 180.0, z, 0.2, cfg.pick(0.42, 0.5)), 0.08));
    }
    let q = |a: f64, z: f64, out: f64| k.on(a, z, out).0;
    late.push(add(curve(&[q(-14.0, 9.2, 0.4), q(-16.0, 7.4, 0.5), q(-13.0, 5.8, 0.5)], &[0.5, 0.56, 0.62]), 0.08));
    late.push(add(Sphere(j.on(-14.0, 9.5, 0.55).0, 0.68), 0.1));
    // signal horn at his left hip
    late.extend(horn(cfg, &[q(22.0, 7.9, 1.0), q(36.0, 6.6, 1.25), q(54.0, 6.3, 1.45), q(70.0, 7.3, 1.75)], 0.95, j.on(48.0, 9.6, 0.35).0));
    // gorget with a sun
    late.push(add(j.band(-120.0, 120.0, 16.2, 0.25, 0.55), 0.12));
    let (p, n) = j.on(0.0, 15.0, 0.35);
    late.push(add(Disc(p - n * 0.4, p + n * 0.2, 0.8, 0.1), 0.05));
    for a in round(8, 0.0) {
        let e = b.trunk.dir(a.cos(), 0.0, a.sin());
        late.push(add(Cone(p + e * 0.7, p + e * 1.3 + n * 0.05, cfg.pick(0.27, 0.42), cfg.pick(0.24, 0.4)), 0.04));
    }
    o.push(add(k, 0.12));
    o.push(add(j, 0.12));
    o.extend(cloak(cfg, mantle, &[(1.2, 108.0), (9.0, 100.0), (14.0, 74.0), (16.0, 52.0), (17.4, 40.0)]));
    o.push(add(mantle().band(112.0, 248.0, 1.6, 0.0, cfg.pick(0.36, 0.48)), 0.05));
    o.extend(late);
    // round shield on his back: the sun of the city on it
    let s = Local(b.trunk.p(0.0, 3.35, 12.4), b.trunk.r * rot(-6.0, 0.0, 0.0) * M3([v(-1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]), 1.0); // z: backward
    let r = 3.7;
    let dish = move |p: V3| {
        let q = s.local(p);
        let d = q[0].hypot(q[1]);
        crate::sdf::smax((q[2] - 0.75 + 0.055 * d * d).abs() - 0.42, d - r, 0.15)
    };
    let e = V3::splat(r + 0.8);
    o.push(add(Func(dish, s.c - e, s.c + e), 0.05));
    o.push(add(s.cone([0.0, 0.0, -1.2], [0.0, 0.0, 0.6], 1.3, 1.6), 0.2)); // where it rests on the cape
    o.push(add(hoop(s.p(0.0, 0.0, 0.05), s.dir(0.0, 0.0, 1.0), r - 0.1, cfg.pick(0.42, 0.5)), 0.05));
    o.push(add(s.ell([0.0, 0.0, 0.95], [1.15, 1.15, 0.75]), 0.05));
    for (i, a) in round(cfg.choose(12, 8), 0.0).enumerate() {
        let far = if i % 2 == 0 { 3.05 } else { 2.5 };
        let z = |d: f64| 1.12 - 0.055 * d * d;
        o.push(add(s.cone([1.35 * a.cos(), 1.35 * a.sin(), z(1.35)], [far * a.cos(), far * a.sin(), z(far)], cfg.pick(0.34, 0.46), cfg.pick(0.22, 0.38)), 0.04));
    }
    o
}

/// Bare head of the dragonborn, before the details that are traced onto it.
fn skull() -> (Local, Vec<Op>) {
    let b = body();
    let l = Local(b.head.p(0.0, 0.1, 0.6), b.head.r, 1.0);
    let (mut o, _) = lizard::head_ops(l.c, l.r);
    o.push(add(Cone(b.trunk.p(0.0, 0.2, 15.6), l.p(0.0, 1.1, -0.7), 1.75, 1.5), 0.6));
    (l, o)
}

/// Spired helmet over the skull, a curtain of plates at the nape, horns and frill under it.
fn helmet(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let l = *l;
    let cap = l.ell([0.0, 0.75, 0.75], [2.15, 2.25, 1.95]);
    let (lo, hi) = cap.bbox();
    let bowl = move |p: V3| crate::sdf::smax(cap.at(p), 0.95 - l.local(p)[2] - 0.05 * l.local(p)[1], 0.1);
    let mut o = vec![add(Func(bowl, lo, hi), 0.05)];
    let rim = |a: f64, k: f64, z: f64| { let (s, c) = a.to_radians().sin_cos(); [2.15 * k * s, 0.75 - 2.25 * k * c, z] };
    let line: Vec<[f64; 3]> = linspace(0.0, 360.0, 25).map(|a| rim(a, 1.0, 0.98)).collect();
    o.push(add(l.tube(&line, &[cfg.pick(0.35, 0.46)]), 0.05));
    // ribs that run up into the spire
    for a in round(cfg.choose(8, 6), 0.39) {
        let (s, c) = a.sin_cos();
        let q = |r: f64, z: f64| [2.15 * r * s, 0.75 - 2.25 * r * c, z];
        o.push(add(l.tube(&[q(1.0, 1.0), q(0.82, 1.9), q(0.45, 2.55), q(0.1, 2.9)], &[cfg.pick(0.24, 0.38)]), 0.06));
    }
    o.push(add(l.disc([0.0, 0.75, 2.4], [0.0, 0.75, 3.0], 0.85, 0.85, 0.15), 0.1));
    o.push(add(l.cone([0.0, 0.75, 2.8], [0.0, 0.75, 5.4], 0.62, cfg.pick(0.29, 0.45)), 0.15));
    o.push(add(l.sphere([0.0, 0.75, 3.7], 0.6), 0.08));
    for (i, a) in linspace(88.0, 272.0, cfg.choose(9, 6)).enumerate() {
        let z = -2.5 + if i % 2 == 0 { 0.0 } else { 0.2 };
        let w = cfg.pick(0.46, 0.62);
        o.push(add(l.tube(&[rim(a, 0.98, 0.9), rim(a, 1.06, -0.6), rim(a, 1.18, z)], &[w, w + 0.05, w]), 0.05));
    }
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 1.5, 1.6, 0.3], [s * 2.5, 2.6, 0.6], [s * 2.9, 4.0, 1.3], [s * 2.75, 5.2, 2.4]], &[0.62, 0.56, 0.44, cfg.pick(0.29, 0.45)]), 0.12));
        o.push(add(l.tube(&[[s * 1.45, 0.6, -0.9], [s * 2.2, 1.4, -1.3], [s * 2.7, 2.2, -1.9]], &[0.46, 0.4, cfg.pick(0.28, 0.44)]), 0.1));
    }
    o
}

fn arms(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let b = body();
    let mut o = Vec::new();
    // spear, its butt in the sand
    let foot = at(-6.6, -3.0, 0.2);
    let c = b.trunk.p(-4.6, -3.1, 13.6);
    let d = (c - foot).unit();
    let r = cfg.r_haft(0.5);
    let top = foot + d * 23.6;
    o.push(add(rod(foot, top, r), 0.05));
    o.push(add(Cone(foot, foot + d * 1.6, cfg.pick(0.5, 0.55), r + 0.2), 0.05));
    let side = v(1.0, 0.0, 0.0).perp(d).unit();
    let out = side.cross(d);
    let blade = |t: f64, w: f64, len: f64| Ellipsoid(top + d * t, v(w, cfg.pick(0.36, 0.52), len), M3([side, out, d]));
    o.push(add(blade(1.6, 0.95, 1.7), 0.1));
    o.push(add(Cone(top + d * 1.6, top + d * 4.0, 0.62, cfg.pick(0.26, 0.45)), 0.1));
    o.push(add(rod(top - d * 1.2, top + d * 0.4, r + 0.18), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(curve(&[top - d * 0.4, top - d * 0.2 + side * (0.8 * s), top + d * 0.5 + side * (1.35 * s)], &[0.42, 0.36, cfg.pick(0.27, 0.44)]), 0.06));
    }
    // pennant, tied under the head, blown to his left
    let q = top - d * 1.6;
    o.extend(crate::kits::temple_folk::strip(&[q, q + v(1.4, 0.3, -0.2), q + v(2.8, -0.1, 0.05), q + v(4.4, 0.4, -0.35)], d, 0.72, cfg.pick(0.32, 0.46)));
    let sh = b.shoulder(-1.0);
    let (p, e, w) = holding(cfg, sh, Hold { c, axis: d, rh: r, out: sh - c, thumb: 1.0 }, b.trunk.dir(-0.9, 0.4, -1.0), sleeve_on);
    o.extend(p);
    o.extend(shoulder_guard(cfg, sh, e));
    o.push(add(Cone(mix(e, w, 0.3), mix(e, w, 0.8), 1.4, 1.2), 0.06));
    // left hand over his brow, claws and all
    let sh = b.shoulder(1.0);
    let (c, f, palm) = (l.p(1.15, -2.0, 2.0), l.dir(-1.0, -0.22, 0.02), l.dir(0.0, 0.25, -1.0));
    let (p, e, w) = open_arm(cfg, 1.0, sh, c, f, palm, b.trunk.dir(1.0, -0.2, 0.1), [(4.0, 1.0), (4.0, 1.05), (4.0, 1.0), (6.0, 0.95)], 0.3, sleeve_on);
    o.extend(p);
    o.extend(shoulder_guard(cfg, sh, e));
    o.push(add(Cone(mix(e, w, 0.3), mix(e, w, 0.8), 1.4, 1.2), 0.06));
    let f = f.unit();
    let pn = palm.perp(f).unit();
    let sd = pn.cross(f) * -1.0;
    for i in 0..4 {
        let x = -0.63 + 0.42 * i as f64;
        let e = (f + sd * (0.22 * x)).unit();
        let q = c + sd * x + f * 0.72 + e * if i == 3 { 1.35 } else { 1.6 } + pn * 0.2;
        o.push(add(Cone(q - e * 0.3, q + e * 0.6 + pn * 0.2, cfg.pick(0.27, 0.42), cfg.pick(0.24, 0.42)), 0.04));
    }
    o
}

/// Three lapped plates over the shoulder.
fn shoulder_guard(cfg: &Cfg, sh: V3, e: V3) -> Vec<Op> {
    let d = (e - sh).unit();
    let m = basis(d, UP);
    let mut o = Vec::new();
    for (i, t) in [-0.1, 0.75, 1.6].into_iter().enumerate() {
        let r = 1.95 - 0.12 * i as f64;
        o.push(add(Ellipsoid(sh + d * t, v(r, r, 0.85), m), 0.05));
        o.push(add(hoop(sh + d * (t + 0.35), d, r - 0.2, cfg.pick(0.27, 0.4)), 0.05));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (l, bare) = skull();
    let mut ops = gate(cfg);
    ops.extend(jar(cfg));
    ops.extend(gecko(cfg));
    ops.extend(clothes(cfg));
    ops.extend(helmet(cfg, &l));
    ops.extend(arms(cfg, &l));
    // eyes, teeth and nostrils go onto the bare head; everything else comes over it
    let (a, b) = (ops_bounds(&ops), ops_bounds(&bare));
    let (lo, hi) = (a.0.min(b.0), a.1.max(b.1));
    let mut f = Field::new(v(lo[0] - 0.6, lo[1] - 0.6, H - 0.7), hi + V3::splat(0.6), cfg.vox(0.115));
    f.apply_ops(&bare);
    lizard::head_details(cfg, &mut f, l.c, l.r);
    f.apply_ops(&ops);
    let crown = l.p(0.0, 0.75, 2.7)[2] - H;
    figure(finish(cfg, f, DIAM)?, &[("crown", crown)])
}

//! Giant Vulture (#1090), Large, 50 mm base: the undertaker is early. The vulture stands over an open coffin in a top hat with
//! mourning ribbons and dangles a pocket watch from its bill. The dwarf in the coffin has an arrow through his helm and is not
//! dead yet: he sits up and shoves the watch aside. The headstone behind them already says RIP, but a question mark for
//! the date. Coordinates count z from the top of the base; the dwarf, his head and the hat have frames of their own.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::limbs::FlatCone;
use crate::kits::plumage::Plume;
use crate::kits::sculpt::{boulder, disc, finish, ground, spline, vine};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Func, Local, Op, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 50.0;
const SEED: u64 = 10_908;
/// The vulture's trunk: middle, half axes (across, to the back, along) and the way from tail to breast.
const TRUNK: (V3, V3, V3) = (v(0.0, 9.0, 16.5), v(6.2, 6.0, 10.0), v(0.0, -0.74, 0.67));
/// Middle of its skull and the way its bill points.
const SKULL: V3 = v(1.2, -6.5, 29.6);
const GAZE: V3 = v(0.18, -0.86, -0.5);
/// Height of the hat's crown and the way it stands.
const HAT: (f64, V3) = (7.6, v(0.08, -0.2, 0.97));
/// Middle of the watch and the way its dial faces.
const WATCH: V3 = v(2.6, -11.4, 14.6);
const DIAL: V3 = v(-0.35, -0.9, 0.1);
/// Coffin and lid: middle line of the coffin (y); along it, head end, shoulders and foot end with their half widths.
const COFFIN_Y: f64 = -13.3;
const PLAN: [(f64, f64); 3] = [(-11.0, 3.0), (-6.5, 4.6), (5.5, 2.7)];
/// Height of the coffin's walls.
const WALL: f64 = 5.2;

/// Distance to the outline of the coffin: u toward the foot end, w across.
fn outline(u: f64, w: f64) -> f64 {
    let side = |i: usize| {
        let ((a, b), (c, d)) = (PLAN[i], PLAN[i + 1]);
        let k = (d - b) / (c - a);
        (w.abs() - b - k * (u - a)) / k.hypot(1.0)
    };
    side(0).max(side(1)).max(PLAN[0].0 - u).max(u - PLAN[2].0)
}

/// Groove of the given half width and depth round t = 0, to be added to a distance.
fn groove(t: f64, half: f64, depth: f64) -> f64 {
    depth * (1.0 - t.abs() / half).max(0.0)
}

/// Small feather of the body, lying along `flow` on a surface with the normal n.
fn small(cfg: &Cfg, p: V3, flow: V3, n: V3, len: f64, w: f64) -> Plume {
    let mut q = Plume::new(p - flow * (0.25 * len), flow + n * 0.16, n, len, w, cfg.pick(0.42, 0.55));
    (q.cup, q.shaft, q.taper) = (0.3 * w, (cfg.pick(0.15, 0.0), 0.24), 1.3);
    q
}

/// Trunk in rows of feathers, and the tail.
fn body(o: &mut Vec<Op>, cfg: &Cfg) {
    let (c, r, axis) = TRUNK;
    let m = basis(axis, v(0.0, 0.7, 0.7));
    o.push(add(Ellipsoid(c, r, m), 0.8));
    let tail = v(0.0, 14.6, 11.6);
    for i in 0..7 {
        let a = (f64::from(i) - 3.0) / 3.0;
        let way = v(0.26 * a, 0.6, -0.78);
        let mut q = Plume::new(tail + v(1.9 * a, 0.0, -0.3 * a * a), way, v(0.5 * a, 0.78, 0.6), 10.4 - 0.9 * a * a, 1.35, cfg.pick(0.45, 0.6));
        (q.sag, q.barbs) = (0.3, cfg.pick(0.06, 0.0));
        o.push(add(q.rolled(0.18), 0.12));
    }
    let mut g = Rng::new(SEED + 1);
    // rows from the tail to the breast; each feather covers the roots of the row behind it
    for row in 0..9 {
        let t = -0.8 + 0.2 * f64::from(row);
        let wide = (1.0 - t * t).max(0.05).sqrt();
        let n = (6.0 + 9.0 * wide) as i32;
        for i in 0..n {
            let a = TAU * (f64::from(i) + 0.5 * f64::from(row % 2)) / f64::from(n);
            let s = v(wide * a.sin(), wide * a.cos(), t);
            let normal = (m * s.zip(r, |x, y| x / y)).unit();
            let flow = (-axis).perp(normal);
            let len = 4.3 * g.uniform(0.9, 1.12);
            o.push(add(small(cfg, c + m * s.zip(r, |x, y| x * y), flow, normal, len, 1.3), 0.12));
        }
    }
}

/// Wing on side s, folded like a cloak: flight feathers below three rows of coverts.
fn wing(o: &mut Vec<Op>, s: f64, cfg: &Cfg) {
    let at = |x: f64, y: f64, z: f64| v(s * x, y, z);
    let way = at(-0.13, 0.75, -0.65).unit();
    let face = at(1.0, 0.1, 0.12);
    o.push(add(Ellipsoid(at(5.8, 8.6, 15.6), v(2.0, 5.2, 8.8), basis(way, UP)), 0.6));
    // shoulder and the bend of the wing
    o.push(add(Tube::new(&[at(4.6, 3.2, 21.6), at(6.3, 2.6, 19.6), at(6.6, 3.4, 16.4)], &[2.6, 2.2, 1.7], true), 0.8));
    // rows: roots at the lower and upper end, how far out, how many, length, half width
    let rows = [
        (at(6.8, 4.4, 12.6), at(6.6, 9.6, 19.2), 0.0, 8, 15.4, 1.25),
        (at(6.8, 3.9, 13.4), at(6.4, 8.4, 20.4), 0.6, 8, 8.2, 1.2),
        (at(6.7, 3.3, 14.8), at(6.1, 6.8, 21.4), 1.1, 7, 5.4, 1.15),
        (at(6.5, 2.4, 16.4), at(5.7, 5.0, 22.2), 1.5, 6, 3.8, 1.1),
    ];
    for (k, (low, high, out, n, len, wide)) in rows.into_iter().enumerate() {
        for i in 0..n {
            let t = f64::from(i) / f64::from(n - 1);
            let root = low.lerp(high, t) + face * out;
            // the upper flight feathers end above the tail
            let len = if k == 0 { len * (1.0 - 0.16 * t) } else { len };
            let mut q = Plume::new(root, way + at(0.0, -0.05 + 0.1 * t, 0.0), face, len, wide, cfg.pick(0.45, 0.58));
            (q.sag, q.barbs) = (0.25, cfg.pick(0.06, 0.0));
            o.push(add(q.rolled(-0.2 * s), 0.12));
        }
    }
}

/// Feathered thighs, scaled shanks, long toes.
fn legs(o: &mut Vec<Op>, cfg: &Cfg) {
    for s in [-1.0, 1.0] {
        let (hip, knee, foot) = (v(3.4 * s, 7.4, 12.8), v(4.2 * s, 4.4, 7.4), v(4.4 * s, 6.0, 1.3));
        o.push(add(Cone(hip, knee, 3.5, 1.7), 0.8));
        let down = (knee - hip).unit();
        for (row, t) in [0.92, 0.66, 0.4].into_iter().enumerate() {
            for i in 0..8 {
                let a = TAU * (f64::from(i) + 0.5 * (row % 2) as f64) / 8.0;
                let n = v(a.sin(), -a.cos(), 0.0).perp(down);
                let p = hip.lerp(knee, t) + n * (3.4 - 1.8 * t);
                o.push(add(small(cfg, p, down, n, 3.4, 1.0), 0.12));
            }
        }
        o.push(add(Cone(knee, foot, 1.15, 0.95), 0.3));
        for t in linspace(0.4, 0.88, 5) {
            o.push(add(Ring(knee.lerp(foot, t), (foot - knee).unit(), 0.92, cfg.pick(0.32, 0.4)), 0.12));
        }
        o.push(add(Sphere(foot, 1.25), 0.3));
        for (deg, l) in [(-32.0, 3.7), (0.0, 4.4), (32.0, 3.7), (180.0, 2.6)] {
            let a = f64::to_radians(deg + 9.0 * s);
            let d = v(a.sin(), -a.cos(), 0.0);
            let toe = [foot, foot + d * (0.5 * l) + UP * 0.1, foot + d * l - UP * 0.35];
            o.push(add(vine(&toe, &[1.05, 0.9, 0.8]), 0.2));
            o.push(add(Sphere(toe[1], 1.02), 0.15));
            let claw = [toe[2] + UP * 0.1, toe[2] + d * 1.2 + UP * 0.15, toe[2] + d * 2.0 - UP * 0.75];
            o.push(add(vine(&claw, &[0.72, 0.55, cfg.pick(0.32, 0.5)]), 0.08));
        }
    }
}

/// Ruff, bare neck and head. Returns the tip of the bill.
fn head(o: &mut Vec<Op>, cfg: &Cfg) -> V3 {
    let neck = [v(0.0, 3.5, 22.0), v(0.0, 0.8, 26.2), v(0.2, -1.2, 29.0), v(0.6, -3.8, 30.3), SKULL];
    o.push(add(vine(&neck, &[2.8, 2.1, 1.8, 1.8, 1.9]), 0.6));
    let line = spline(&neck, 6);
    for i in (7..20).step_by(2) {
        o.push(add(Ring(line[i], (line[i + 1] - line[i - 1]).unit(), 1.65, cfg.pick(0.42, 0.5)), 0.2)); // folds of skin
    }
    let axis = v(0.0, -0.5, 0.87).unit();
    let (c, m) = (v(0.0, 2.7, 23.0), basis(axis, v(0.0, 1.0, 0.0)));
    o.push(add(Ring(c, axis, 2.7, 1.6), 0.5));
    for (up, n, len) in [(-0.6, 15, 4.4), (0.5, 13, 3.6)] {
        for i in 0..n {
            let a = TAU * (f64::from(i) + 0.5 * f64::from(u8::from(up > 0.0))) / f64::from(n);
            let d = m * v(a.sin(), a.cos(), 0.0);
            let mut q = Plume::new(c + axis * up + d * 2.4, d - axis * 0.45, axis + d * 0.4, len, 0.95, cfg.pick(0.45, 0.58));
            q.sag = 0.35;
            o.push(add(q, 0.15));
        }
    }

    let m = basis(GAZE, UP);
    let p = |x: f64, y: f64, z: f64| SKULL + m * v(x, y, z);
    o.push(add(Ellipsoid(SKULL, v(2.5, 2.4, 3.1), m), 0.5));
    o.push(add(Cone(p(0.0, -0.2, 2.0), p(0.0, -0.1, 5.2), 1.75, 1.35), 0.4));
    o.push(add(Ring(p(0.0, -0.1, 4.0), m.0[2], 1.25, cfg.pick(0.4, 0.45)), 0.15)); // edge of the cere
    let hook = [p(0.0, -0.1, 5.2), p(0.0, -0.6, 7.2), p(0.0, -2.1, 8.1), p(0.0, -3.5, 7.8)];
    o.push(add(vine(&hook, &[1.35, 1.1, 0.8, 0.5]), 0.15));
    o.push(add(Cone(p(0.0, -1.5, 1.5), p(0.0, -1.75, 5.7), 1.05, 0.7), 0.15));
    for s in [-1.0, 1.0] {
        // gape, nostril
        let gape = [p(1.9 * s, -0.9, 2.0), p(1.45 * s, -1.05, 3.6), p(1.0 * s, -1.1, 5.6)];
        o.push(sub(vine(&gape, &[0.24, 0.28, 0.2]), 0.06));
        o.push(sub(Ellipsoid(p(1.2 * s, 0.6, 4.7), v(0.4, 0.3, 0.6), m), 0.05));
        // professional sorrow: heavy lids, the brows slanting outward
        let eye = p(1.85 * s, 0.6, 1.5);
        o.push(add(Sphere(eye, 0.95), 0.08));
        o.push(sub(Sphere(eye + m * v(0.62 * s, -0.25, 0.68), cfg.pick(0.32, 0.38)), 0.03));
        o.push(add(Ellipsoid(eye + m * v(0.1 * s, 0.55, 0.05), v(1.1, 0.55, 1.15), m), 0.05));
        o.push(add(vine(&[p(0.9 * s, 2.0, 2.6), p(2.0 * s, 1.75, 2.0), p(2.7 * s, 0.7, 0.4)], &[0.42, 0.55, 0.38]), 0.15));
        o.push(add(vine(&[p(1.9 * s, -0.4, 2.3), p(2.5 * s, -0.4, 1.2), p(2.4 * s, 0.1, 0.3)], &[0.3, 0.36, 0.3]), 0.12));
    }
    hook[3]
}

/// Top hat with a crape band, its ribbons down the back of the neck.
fn hat(o: &mut Vec<Op>, cfg: &Cfg) {
    let up = HAT.1.unit();
    let c = SKULL + basis(GAZE, UP) * v(0.0, 1.9, -0.4);
    let m = basis(up, v(0.0, 1.0, 0.0));
    let half = cfg.pick(0.5, 0.6);
    let brim = move |p: V3| {
        let q = m.inv(p - c);
        // the sides of the brim curl up
        let z = q[2] - 0.045 * q[0] * q[0];
        0.8 * (q[0].hypot(q[1]) - 4.7).max(z.abs() - half)
    };
    o.push(add(Func(brim, c - V3::splat(5.4), c + V3::splat(5.4)), 0.1));
    o.push(add(disc(c - up * 0.6, c + up * HAT.0, 2.95, 3.4, 0.3), 0.15));
    o.push(sub(disc(c + up * (HAT.0 - 0.35), c + up * (HAT.0 + 1.0), 2.7, 2.7, 0.2), 0.1));
    o.push(add(disc(c + up * 0.5, c + up * 2.5, 3.3, 3.42, 0.15), 0.05));
    let t = cfg.pick(0.9, 1.15);
    for s in [-1.0, 1.0] {
        let tail = [c + m * v(0.7 * s, 3.4, 1.6), v(1.2 * s + 0.3, 0.7, 29.4), v(1.7 * s, 3.3, 25.6)];
        for (a, b, w) in [(tail[0], tail[1], 0.85), (tail[1], tail[2], 1.0)] {
            o.push(add(FlatCone::new(a, b, w, w + 0.1, t, v(1.0, 0.0, 0.0)).rounded(0.25), 0.12));
        }
    }
    // bow at the back of the band
    for s in [-1.0, 1.0] {
        o.push(add(Ellipsoid(c + m * v(1.1 * s, 3.6, 1.6), v(1.2, 0.6, 0.8), m), 0.1));
    }
    o.push(add(Sphere(c + m * v(0.0, 3.8, 1.6), 0.65), 0.08));
}

/// The watch on its chain: five to twelve.
fn watch(o: &mut Vec<Op>, bill: V3, cfg: &Cfg) {
    let n = DIAL.unit();
    let m = basis(n, UP); // x to the right of who looks at the dial, y up
    let p = |x: f64, y: f64, z: f64| WATCH + m * v(x, y, z);
    o.push(add(disc(p(0.0, 0.0, -0.8), p(0.0, 0.0, 0.7), 2.3, 2.3, 0.35), 0.05));
    o.push(add(Ring(p(0.0, 0.0, 0.7), n, 2.0, cfg.pick(0.36, 0.45)), 0.05));
    for i in 0..4 {
        let a = TAU * f64::from(i) / 4.0;
        o.push(sub(Sphere(p(1.35 * a.sin(), 1.35 * a.cos(), 0.75), cfg.pick(0.2, 0.26)), 0.02));
    }
    // the hands stand out from the dial
    let r = cfg.pick(0.22, 0.32);
    o.push(add(Cone(p(0.0, 0.0, 0.75), p(-0.6, 1.15, 0.75), r, r), 0.03));
    o.push(add(Cone(p(0.0, 0.0, 0.75), p(-0.1, 0.85, 0.75), r + 0.06, r + 0.06), 0.03));
    o.push(add(Sphere(p(0.0, 2.6, 0.0), 0.62), 0.08));
    let (a, b) = (p(0.0, 3.0, 0.0), bill + UP * 0.5);
    let cord = cfg.pick(0.42, 0.55);
    o.push(add(Cone(a, b, cord, cord), 0.08));
    for t in linspace(0.0, 1.0, 7) {
        o.push(add(Sphere(a.lerp(b, t), cord + 0.18), 0.05)); // links
    }
}

/// The open coffin.
fn coffin(o: &mut Vec<Op>, cfg: &Cfg) {
    let c = v(0.0, COFFIN_Y, 0.0);
    let (hollow, deep) = (cfg.pick(1.05, 1.2), cfg.pick(0.22, 0.26));
    let grain = Noise3::new(1.4, SEED + 5);
    let f = move |p: V3| {
        let q = p - c;
        let edge = outline(q[0], q[1]);
        // boards
        let wood = groove(q[2] - 1.75, 0.3, deep) + groove(q[2] - 3.5, 0.3, deep) + 0.06 * grain.at(v(0.3 * q[0], q[1], 2.0 * q[2]));
        let solid = (edge + wood).max(q[2] - WALL).max(-0.4 - q[2]);
        solid.max(-(edge + hollow).max(1.0 - q[2]))
    };
    o.push(add(Func(f, c + v(-11.4, -5.0, -0.5), c + v(5.9, 5.0, WALL + 0.3)), 0.05));
    for s in [-1.0, 1.0] {
        for (u, w) in PLAN {
            for z in [0.9, 4.4] {
                o.push(add(Sphere(c + v(u - 0.25 * u.signum(), s * (w - 0.15), z), cfg.pick(0.38, 0.5)), 0.05)); // nails
            }
        }
        for u in [-2.8, 2.4] {
            let w = PLAN[1].1 + (PLAN[2].1 - PLAN[1].1) * (u - PLAN[1].0) / (PLAN[2].0 - PLAN[1].0);
            let q = c + v(u, s * (w + 0.1), 2.5);
            o.push(add(Ring(q, v(0.0, 0.94 * s, 0.34).unit(), 0.95, cfg.pick(0.36, 0.5)), 0.06));
            o.push(add(Sphere(q + UP * 0.95, 0.5), 0.06));
        }
    }
}

/// The lid on the ground, with the hammer and the nails laid ready.
fn lid(o: &mut Vec<Op>, cfg: &Cfg) {
    let b = Local { c: v(12.6, -3.6, 0.0), r: rot(0.0, 0.0, 98.0), s: 0.95 };
    let deep = cfg.pick(0.22, 0.26);
    let f = move |p: V3| {
        let q = b.inv(p);
        let edge = outline(q[0], q[1]);
        let boards = groove(q[1] - 1.5, 0.3, deep) + groove(q[1] + 1.5, 0.3, deep);
        // the upper edge is beveled
        0.95 * (edge.max(q[2] - 1.7 + boards).max(-0.4 - q[2])).max(0.707 * (edge + q[2] - 1.2))
    };
    let (lo, hi) = b.cuboid(v(-2.75, 0.0, 0.7), v(8.6, 5.0, 1.4), 0.1, M3::ID).bbox();
    o.push(add(Func(f, lo, hi), 0.05));
    let r = cfg.pick(0.5, 0.6);
    let (butt, neck) = (v(1.8, -1.0, 2.0), v(-5.2, 1.3, 2.05));
    o.push(add(b.cone(butt, neck, r + 0.12, r), 0.08));
    let turn = basis(UP, neck - butt);
    o.push(add(b.cuboid(neck, v(1.75, 0.8, 0.75), 0.2, turn), 0.05));
    let r = cfg.pick(0.34, 0.5);
    for (x, y, a) in [(-8.6, -1.4, 0.4), (-8.3, 0.9, -0.5), (-3.2, -2.2, 1.1f64)] {
        let (p, d) = (v(x, y, 1.9), v(a.cos(), a.sin(), 0.0));
        o.push(add(b.cone(p, p + d * 2.1, r + 0.05, r), 0.06));
        o.push(add(b.ball(p, v(0.62, 0.62, 0.5)), 0.05));
    }
}

/// The customer. `b`: his seat, he faces -y.
fn dwarf(o: &mut Vec<Op>, b: Local, cfg: &Cfg) {
    o.push(add(b.cone(v(0.0, 0.5, 1.6), v(0.0, 0.2, 7.0), 2.7, 2.5), 0.3));
    for s in [-1.0, 1.0] {
        // legs over the foot end: the coffin is a size too small
        let leg = [v(1.2 * s, -1.4, 1.8), v(1.35 * s, -5.2, 4.7), v(1.3 * s, -9.4, 5.2)];
        o.push(add(Tube::new(&leg.map(|q| b.p(q)), &[1.4, 1.3, 1.05], true), 0.2));
        o.push(add(b.ball(v(1.4 * s, -10.2, 6.0), v(1.15, 1.05, 1.95)), 0.15));
        o.push(add(b.cuboid(v(1.4 * s, -11.05, 5.9), v(1.05, 0.36, 1.75), 0.3, M3::ID), 0.05)); // sole
        o.push(add(Ring(b.p(v(1.32 * s, -8.5, 5.2)), b.r * v(0.0, 1.0, 0.0), 1.05, cfg.pick(0.4, 0.5)), 0.08));
        // shoulder guards with a rolled rim
        o.push(add(b.ball(v(2.8 * s, 0.2, 7.6), v(1.75, 1.7, 1.5)), 0.12));
        o.push(add(Ring(b.p(v(3.1 * s, 0.2, 7.1)), b.r * v(0.5 * s, 0.0, 1.0).unit(), 1.5, cfg.pick(0.34, 0.45)), 0.06));
    }
    // the left hand holds the watch off, the right one grips the edge
    let hand = WATCH + v(-0.8, 0.0, -2.5);
    let elbow = v(-1.0, -9.6, 7.8);
    o.push(add(Tube::new(&[b.p(v(2.7, 0.2, 7.2)), elbow, hand], &[1.25, 1.1, 0.95], true), 0.15));
    o.push(add(Sphere(hand, 1.2), 0.1));
    for i in 0..3 {
        let a = hand + v(-0.9 + 0.75 * f64::from(i), -0.75, 0.3);
        o.push(add(Cone(a, a + UP * 1.5, 0.45, cfg.pick(0.38, 0.46)), 0.05)); // fingers on the case
    }
    let grip = v(-1.9, COFFIN_Y - 3.35, b.c[2] - 1.0 + WALL + 0.5);
    let elbow = v(-4.4, COFFIN_Y - 4.4, b.c[2] + 5.0);
    o.push(add(Tube::new(&[b.p(v(-2.7, 0.2, 7.2)), elbow, grip], &[1.25, 1.1, 0.95], true), 0.15));
    o.push(add(Sphere(grip, 1.1), 0.1));
    for i in 0..3 {
        let a = grip + v(-0.7 + 0.72 * f64::from(i), -0.55, 0.15);
        o.push(add(Cone(a, a + v(0.0, -0.45, -1.5), 0.45, cfg.pick(0.38, 0.46)), 0.05));
    }
}

/// His head. `k`: the middle of the skull, he looks to -y.
fn face(o: &mut Vec<Op>, k: Local, cfg: &Cfg) {
    let cone = |a: V3, b: V3, r: f64, s: f64| Cone(k.p(a), k.p(b), r, s);
    o.push(add(k.ball(v(0.0, 0.0, 0.0), v(2.25, 2.2, 2.3)), 0.2));
    // beard in thick locks, a second row over the first
    for (n, y, tip, len) in [(7, -1.0, -2.3, 6.2), (5, -1.6, -3.0, 4.6)] {
        for i in 0..n {
            let a = 2.0 * f64::from(i) / f64::from(n - 1) - 1.0;
            let root = v(1.9 * a, y - 0.4 + 0.9 * a * a, -0.9);
            let mid = v(2.2 * a, tip + 0.8 * a * a, -0.9 - 0.5 * len);
            let end = v(1.3 * a, tip + 0.3 + 0.6 * a * a, -0.6 - len * (1.0 - 0.25 * a * a));
            o.push(add(vine(&[root, mid, end].map(|q| k.p(q)), &[0.75, 0.95, cfg.pick(0.4, 0.5)]), 0.12));
        }
    }
    // shouting mouth between beard and moustache
    o.push(add(k.ball(v(0.0, -1.9, -1.1), v(1.2, 0.8, 1.0)), 0.15));
    o.push(sub(k.ball(v(0.0, -2.7, -1.35), v(0.75, 0.75, 0.55)), 0.06));
    o.push(add(k.ball(v(0.0, -2.75, 0.0), v(0.85, 0.85, 0.75)), 0.1));
    for s in [-1.0, 1.0] {
        let lip = [v(0.2 * s, -2.75, -0.55), v(1.4 * s, -2.5, -0.9), v(2.4 * s, -1.9, -2.2)].map(|q| k.p(q));
        o.push(add(vine(&lip, &[0.5, 0.65, cfg.pick(0.36, 0.48)]), 0.06));
        let eye = v(0.95 * s, -1.8, 0.45);
        o.push(add(k.sphere(eye, 0.62), 0.05));
        o.push(sub(k.sphere(eye + v(-0.08 * s, -0.6, 0.1), cfg.pick(0.27, 0.33)), 0.02));
        o.push(add(cone(v(0.35 * s, -2.35, 0.85), v(1.8 * s, -1.65, 1.35), 0.46, cfg.pick(0.36, 0.45)), 0.06));
        o.push(add(k.ball(v(2.25 * s, 0.1, -0.1), v(0.45, 0.65, 0.9)), 0.1));
    }
    // helm with a rim, a comb and the arrow
    let dome = k.ball(v(0.0, 0.1, 1.2), v(2.6, 2.6, 2.4));
    let f = move |p: V3| dome.at(p).max(1.0 - k.inv(p)[2]);
    let (lo, hi) = dome.bbox();
    o.push(add(Func(f, lo, hi), 0.05));
    o.push(add(Ring(k.p(v(0.0, 0.1, 1.25)), k.r.0[2], 2.5, cfg.pick(0.42, 0.5)), 0.05));
    let comb = [v(0.0, -2.3, 2.3), v(0.0, -1.2, 3.35), v(0.0, 0.1, 3.7), v(0.0, 1.4, 3.35), v(0.0, 2.5, 2.3)].map(|q| k.p(q));
    o.push(add(vine(&comb, &[cfg.pick(0.42, 0.5); 2]), 0.08));
    let (nock, tip) = (v(-5.2, 0.7, 2.3), v(4.2, 0.0, 2.9));
    let r = cfg.pick(0.42, 0.55);
    o.push(add(cone(nock, tip, r, r), 0.05));
    let along = (tip - nock).unit();
    o.push(add(cone(tip - along * 0.2, tip + along * 1.4, 0.85, cfg.pick(0.32, 0.5)), 0.04));
    for i in 0..3 {
        // three vanes
        let a = TAU * f64::from(i) / 3.0;
        let out = v(0.0, a.sin(), a.cos());
        let (p, q) = (nock + along * 0.3 + out * 0.6, nock + along * 1.9 + out * 0.5);
        o.push(add(FlatCone::new(k.p(p), k.p(q), 0.7, 0.45, cfg.pick(0.62, 0.95), k.r * out).rounded(0.15), 0.05));
    }
}

/// The headstone, with a question mark for the date.
fn headstone(o: &mut Vec<Op>, b: Local, cfg: &Cfg) {
    o.push(add(b.cuboid(v(0.0, 0.0, 0.6), v(4.5, 1.8, 1.0), 0.3, M3::ID), 0.1));
    o.push(add(b.cuboid(v(0.0, 0.0, 4.2), v(3.8, 1.1, 3.8), 0.3, M3::ID), 0.1));
    o.push(add(disc(b.p(v(0.0, -1.1, 7.8)), b.p(v(0.0, 1.1, 7.8)), 3.8, 3.8, 0.3), 0.05));
    let r = cfg.pick(0.3, 0.38);
    let mut carve = |pts: &[(f64, f64)]| {
        let line: Vec<V3> = pts.iter().map(|&(x, z)| b.p(v(x, -1.15, z))).collect();
        o.push(sub(Tube::new(&line, &vec![r; line.len()], false), 0.04));
    };
    carve(&[(-2.7, 6.3), (-2.7, 9.0), (-1.6, 9.0), (-1.2, 8.4), (-1.6, 7.7), (-2.7, 7.7)]);
    carve(&[(-1.9, 7.7), (-1.2, 6.3)]);
    carve(&[(0.0, 6.3), (0.0, 9.0)]);
    carve(&[(1.3, 6.3), (1.3, 9.0), (2.4, 9.0), (2.8, 8.4), (2.4, 7.7), (1.3, 7.7)]);
    carve(&[(-0.85, 4.5), (-0.5, 5.1), (0.3, 5.15), (0.8, 4.6), (0.6, 4.0), (0.0, 3.6), (0.0, 3.1)]);
    o.push(sub(b.sphere(v(0.0, -1.15, 2.2), r + 0.08), 0.04));
}

/// Dug-up earth with the spade in it, stones and grass.
fn yard(o: &mut Vec<Op>, cfg: &Cfg) {
    let mut g = Rng::new(SEED + 9);
    let lumps = Noise3::new(1.5, SEED + 8);
    let heap = Ellipsoid(v(-14.8, 5.0, 0.0), v(5.5, 6.2, 3.7), M3::ID);
    let (lo, hi) = heap.bbox();
    let f = move |p: V3| 0.85 * (heap.at(p) + 0.45 * lumps.at(p));
    o.push(add(Func(f, lo - V3::splat(0.6), hi + V3::splat(0.6)), 0.3));
    for _ in 0..11 {
        let (a, q) = (g.uniform(0.0, TAU), g.uniform(0.5, 1.02));
        let (x, y) = (-14.8 + 5.2 * q * a.cos(), 5.0 + 5.9 * q * a.sin());
        let s = g.uniform(0.75, 1.25);
        o.push(add(boulder(v(x, y, 3.5 * (1.0 - q * q).max(0.0).sqrt() + 0.1), v(s, s, 0.8 * s), &mut g, 14), 0.12));
    }
    // spade: blade in the heap, step, shaft, grip
    let (low, top) = (v(-15.2, 4.6, 2.0), v(-16.6, 8.0, 18.0));
    let m = basis(top - low, v(0.0, -1.0, 0.0));
    let p = |x: f64, y: f64, z: f64| low + m * v(x, y, z);
    o.push(add(FlatCone::new(p(0.0, 0.0, 0.0), p(0.0, 0.0, 4.4), 1.9, 2.1, cfg.pick(0.8, 1.1), m.0[0]).rounded(0.2), 0.05));
    o.push(add(Cone(p(0.0, 0.0, 2.6), p(0.0, 0.0, 6.2), 0.55, 0.95), 0.15));
    o.push(add(Cone(p(0.0, 0.0, 5.0), top, 0.68, 0.68), 0.1));
    o.push(add(Cone(top - m.0[0] * 1.7, top + m.0[0] * 1.7, 0.75, 0.75), 0.15));
    for (x, y, s) in [(-19.4, -5.6, 1.5), (9.4, 19.0, 1.8), (-7.6, 20.0, 1.3), (20.6, 2.6, 1.2), (-14.8, -13.4, 1.2)] {
        o.push(add(boulder(v(x, y, 0.2), v(s, 0.85 * s, 0.75 * s), &mut g, 18), 0.1));
    }
    for (x, y) in [(10.8, 7.6), (19.6, 6.8), (-18.4, -2.4), (-12.6, 15.4), (7.4, -18.6), (-16.8, -9.8), (13.6, 15.4), (-9.6, -4.6)] {
        for _ in 0..cfg.choose(7, 5) {
            let a = g.uniform(0.0, TAU);
            let root = v(x + 0.7 * a.cos(), y + 0.7 * a.sin(), 0.0);
            let tip = root + v(1.1 * a.cos(), 1.1 * a.sin(), g.uniform(1.6, 2.9));
            o.push(add(Cone(root, tip, cfg.pick(0.46, 0.6), cfg.pick(0.3, 0.45)), 0.1));
        }
    }
}

/// Uneven graveyard soil.
fn earth(x: f64, y: f64) -> f64 {
    0.3 + 0.12 * (0.5 * x + 0.9 * (0.45 * y).sin()).sin() + 0.1 * (0.65 * y - 0.4 * x).sin() + 0.05 * (1.8 * x + 1.4 * y).sin()
}

/// The parts moved up by h.
fn raised(parts: Vec<Op>, h: f64) -> impl Iterator<Item = Op> {
    parts.into_iter().map(move |o| {
        let (lo, hi) = o.prim.bbox();
        let prim = o.prim;
        let moved = Func(move |p: V3| prim.at(p - UP * h), lo + UP * h, hi + UP * h);
        Op { cut: o.cut, prim: Box::new(moved), k: o.k }
    })
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let mut parts = Vec::new();
    body(&mut parts, cfg);
    for s in [-1.0, 1.0] {
        wing(&mut parts, s, cfg);
    }
    legs(&mut parts, cfg);
    let bill = head(&mut parts, cfg);
    hat(&mut parts, cfg);
    coffin(&mut parts, cfg);
    lid(&mut parts, cfg);
    let seat = Local { c: v(-4.3, COFFIN_Y, 1.0), r: rot(0.0, 0.0, 90.0), s: 1.0 };
    dwarf(&mut parts, seat, cfg);
    face(&mut parts, Local { c: seat.p(v(0.0, -0.3, 10.0)), r: rot(0.0, 0.0, 52.0), s: 1.0 }, cfg);
    watch(&mut parts, bill, cfg);
    headstone(&mut parts, Local { c: v(15.2, 10.0, 0.0), r: rot(0.0, 0.0, -12.0), s: 1.0 }, cfg);
    yard(&mut parts, cfg);
    let mut o = vec![ground(h, r_top, 1.2, earth)];
    o.extend(raised(parts, h));
    // the rim of the hat's crown is the highest point
    let up = HAT.1.unit();
    let crown = SKULL + basis(GAZE, UP) * v(0.0, 1.9, -0.4) + up * HAT.0;
    let top = crown[2] + 3.4 * up[0].hypot(up[1]);
    figure(finish(cfg, DIAM, 0.14, cfg.pick(0.04, 0.09), &o)?, &[("top", top)])
}

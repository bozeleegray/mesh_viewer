//! Giant Hyena (#1089), Large, 50 mm base: as long as it laughs, it does not eat. A halfling bard on a crate reads from a joke
//! book for dear life; the hyena sits before him, head thrown back, howling, a paw on its aching belly. Its cub does not find
//! him funny: it wears a bib and holds knife and fork. In front lie an empty shield for a plate and the last comedian's skull,
//! still in its cap and bells. The hyena sits `SEAT` from the middle; the bard and the cub have frames of their own.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::limbs::FlatCone;
use crate::kits::sculpt::{boulder, finish, ground, spline, step, vine};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, bounds, rod, smin, sub, Cone, Ellipsoid, Func, Local, Op, Prim, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 50.0;
const SEED: u64 = 10896;
const SEAT: V3 = v(-1.5, 1.5, 0.0);
/// Middle of the hyena's skull and the way its open mouth points, both from its seat.
const SKULL: V3 = v(0.0, 1.0, 34.0);
const HOWL: V3 = v(0.22, -0.8, 0.55);
/// The hyena's nose in the frame of the head (x to its left, y up, z forward).
const NOSE: V3 = v(0.0, 1.0, 9.1);

/// Parts blended into one body, with strokes of short fur and sunken blotches. `grain`: size of the pattern.
fn pelt(parts: Vec<Box<dyn Prim>>, k: f64, grain: f64, seed: u64, cfg: &Cfg) -> Op {
    let (lo, hi) = bounds(parts.iter().map(|p| p.bbox()));
    let (hair, spots) = (Noise3::new(1.1 * grain, seed), Noise3::new(2.6 * grain, seed + 1));
    let (stroke, deep) = (cfg.pick(0.1, 0.05), cfg.pick(0.2, 0.26));
    let f = move |p: V3| {
        let d = parts.iter().map(|q| q.at(p)).reduce(|a, b| smin(a, b, k)).unwrap_or(f64::INFINITY);
        if d.abs() > 1.0 {
            return 0.85 * d;
        }
        // the hair lies downward, so the strokes are long in z
        let coat = stroke * hair.at(v(p[0], p[1], 0.35 * p[2]));
        0.85 * (d + coat + deep * step(0.22, 0.42, spots.at(p)))
    };
    add(Func(f, lo - V3::splat(0.6), hi + V3::splat(0.6)), 0.3)
}

/// Paw with four toes and blunt claws. `d`: where the toes point, `up`: the back of the paw.
fn paw(o: &mut Vec<Op>, c: V3, d: V3, up: V3, s: f64, cfg: &Cfg) {
    let m = basis(d, up);
    let p = |x: f64, y: f64, z: f64| c + m * v(x, y, z) * s;
    o.push(add(Ellipsoid(c, v(1.95, 1.3, 2.5) * s, m), 0.5));
    for i in 0..4 {
        let x = -1.5 + f64::from(i);
        let z = 2.5 - 0.35 * x * x;
        o.push(add(Ellipsoid(p(0.95 * x, -0.1, z), v(0.68, 0.95, 1.25) * s, m), 0.1));
        let r = cfg.pick(0.32, 0.46);
        o.push(add(Cone(p(0.95 * x, 0.1, z + 0.8), p(0.98 * x, -0.45, z + 1.9), r + 0.08, r), 0.08));
    }
}

/// Trunk, thighs and limbs of the hyena on its haunches.
fn body(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let ell = |c: V3, r: V3, m: M3| Box::new(Ellipsoid(at + c, r, m)) as Box<dyn Prim>;
    let mut parts = vec![
        ell(v(0.0, 10.0, 6.3), v(7.0, 7.0, 6.5), M3::ID),
        ell(v(0.0, 8.5, 13.0), v(6.2, 6.0, 6.5), M3::ID),
        ell(v(0.0, 6.8, 20.5), v(7.0, 6.0, 7.0), M3::ID),
        ell(v(0.0, 8.5, 25.5), v(5.2, 4.5, 4.0), M3::ID), // withers
        Box::new(Cone(at + v(0.0, 6.5, 25.0), at + v(0.0, 3.0, 31.5), 5.0, 3.9)),
    ];
    for s in [-1.0, 1.0] {
        parts.push(ell(v(6.3 * s, 6.0, 5.6), v(4.0, 7.5, 5.6), rot(0.0, 0.0, 5.0 * s)));
        parts.push(ell(v(5.6 * s, 5.4, 22.0), v(2.9, 4.0, 5.2), rot(-12.0, 0.0, 0.0)));
    }
    // the right arm goes to the belly, the left one slaps the knee
    let arms = [
        [v(-6.4, 4.4, 22.6), v(-9.4, 1.8, 15.6), v(-4.6, 1.4, 13.2)],
        [v(6.4, 4.4, 22.6), v(9.6, 3.2, 15.4), v(8.3, 1.6, 10.2)],
    ];
    for a in arms {
        let line = spline(&a.map(|q| at + q), 6);
        let r: Vec<f64> = linspace(0.0, 1.0, line.len()).map(|t| 2.7 - 1.1 * t).collect();
        parts.push(Box::new(Tube::new(&line, &r, true)));
    }
    o.push(pelt(parts, 1.4, 1.0, SEED, cfg));
    paw(o, at + v(-3.0, 2.2, 13.0), v(1.0, 0.1, -0.12), v(0.0, -1.0, 0.1), 0.95, cfg);
    paw(o, at + v(8.2, 0.6, 8.8), v(0.1, -1.0, -0.4), v(0.0, -0.4, 1.0), 0.95, cfg);
    for s in [-1.0, 1.0] {
        o.push(add(Cone(at + v(7.5 * s, 3.6, 1.9), at + v(7.9 * s, -2.0, 1.3), 1.9, 1.6), 0.6));
        paw(o, at + v(7.9 * s, -2.4, 1.1), v(0.12 * s, -1.0, 0.0), UP, 1.0, cfg);
    }
    // belly laugh: creases beside the paw
    for (x, z) in [(2.2, 15.4), (2.6, 11.6)] {
        let fold = [v(x - 1.4, 2.6, z + 0.3), v(x + 0.4, 2.8, z), v(x + 2.2, 3.7, z + 0.6)].map(|q| at + q);
        o.push(sub(vine(&fold, &[0.2, 0.4, 0.2]), 0.2));
    }
    // tail round the right side, with its tuft
    let tail = [v(0.0, 15.6, 3.6), v(-5.0, 17.2, 2.2), v(-9.4, 15.2, 1.5), v(-12.6, 11.4, 1.5), v(-14.0, 7.4, 1.4)].map(|q| at + q);
    o.push(add(vine(&tail, &[1.7, 1.2, 1.2, 1.9, 0.6]), 0.4));
    for i in 0..7 {
        let a = 0.9 * f64::from(i);
        let root = tail[3] + v(0.9 * a.cos(), 0.9 * (1.7 * a).sin(), 0.6 * a.sin());
        o.push(add(Cone(root, root + v(-1.5 + 0.9 * a.cos(), -3.0, 0.5 * a.sin()), 0.85, cfg.pick(0.35, 0.5)), 0.15));
    }
}

/// Bristles from the crown to the loins.
fn mane(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let keys = [
        v(-0.5, 2.6, 36.4), v(-0.3, 5.7, 33.4), v(0.0, 8.1, 30.6), v(0.0, 11.3, 27.5), v(0.0, 12.2, 23.5), v(0.0, 12.0, 19.0), v(0.0, 13.4, 14.0),
    ];
    let line = spline(&keys.map(|q| at + q), 4);
    let mut g = Rng::new(SEED + 3);
    let n = line.len();
    for i in 0..n - 1 {
        let along = (line[i + 1] - line[i]).unit();
        let out = v(1.0, 0.0, 0.0).cross(along).unit();
        let out = if out[1] < 0.0 { -out } else { out };
        let long = 3.4 - 1.6 * i as f64 / n as f64;
        for x in [-1.1, 0.0, 1.1] {
            let root = line[i] + v(x, 0.0, 0.0) - out * (0.3 * x * x);
            let to = (out + along * g.uniform(0.35, 0.75) + v(0.25 * x + g.uniform(-0.12, 0.12), 0.0, 0.0)).unit();
            o.push(add(Cone(root, root + to * (long * g.uniform(0.85, 1.1)), 0.85, cfg.pick(0.3, 0.48)), 0.15));
        }
    }
}

/// The laughing head.
fn head(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let m = basis(HOWL, UP);
    let c = at + SKULL;
    let p = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    o.push(add(Ellipsoid(c, v(4.0, 3.6, 4.3), m), 0.8));
    o.push(add(Cone(p(0.0, 0.2, 2.5), p(0.0, 0.3, 7.6), 2.6, 1.9), 0.7));
    // lower jaw, wide open; the throat behind it
    o.push(add(Cone(p(0.0, -2.2, 1.5), p(0.0, -7.0, 5.2), 2.0, 1.3), 0.5));
    o.push(sub(Ellipsoid(p(0.0, -2.7, 3.7), v(1.5, 1.4, 2.4), m * rot(35.0, 0.0, 0.0)), 0.25));
    let tongue = [p(0.0, -2.8, 2.6), p(0.0, -4.5, 5.0), p(0.2, -6.2, 6.5), p(0.6, -7.8, 7.3), p(0.9, -9.2, 6.9)];
    o.push(add(vine(&tongue, &[0.9, 1.0, 1.05, 1.0, 0.75]), 0.1));
    o.push(add(Ellipsoid(p(0.0, 1.0, 8.7), v(1.35, 1.0, 1.0), m), 0.15));
    for s in [-1.0, 1.0] {
        o.push(sub(Sphere(p(0.62 * s, 0.95, 9.6), cfg.pick(0.36, 0.42)), 0.08));
        // teeth: a fang above and below, grinders behind it
        let r = cfg.pick(0.28, 0.45);
        o.push(add(Cone(p(1.2 * s, -0.9, 7.4), p(1.25 * s, -3.4, 7.5), 0.62, r), 0.08));
        o.push(add(Cone(p(0.95 * s, -6.3, 5.6), p(1.05 * s, -4.9, 7.3), 0.55, r), 0.08));
        for i in 0..cfg.choose(3, 2) {
            let z = 5.8 - cfg.pick(1.05, 1.4) * i as f64;
            o.push(add(Cone(p(1.6 * s, -1.0, z), p(1.6 * s, -2.75, z), 0.58, cfg.pick(0.3, 0.45)), 0.08));
        }
        // corner of the mouth drawn up into the cheek
        o.push(add(Ellipsoid(p(2.9 * s, -0.4, 2.6), v(1.4, 1.2, 1.6), m), 0.5));
        o.push(sub(vine(&[p(2.0 * s, -2.0, 4.4), p(3.1 * s, -1.6, 3.8), p(3.9 * s, -0.2, 3.3)], &[0.35, 0.38, 0.22]), 0.1));
        // eye squeezed shut, a tear below it
        let eye = p(2.25 * s, 1.5, 3.2);
        let e = m * basis(v(0.5 * s, 0.32, 0.8), v(0.0, 1.0, 0.0));
        o.push(add(Sphere(eye, 1.2), 0.2));
        let lid = [v(-0.9, -0.3, 0.8), v(0.0, 0.4, 1.17), v(0.9, -0.3, 0.8)].map(|q| eye + e * q);
        o.push(sub(vine(&lid, &[0.2, 0.32, 0.2]), 0.05));
        o.push(add(vine(&[p(0.9 * s, 2.6, 4.2), p(2.2 * s, 3.2, 3.5), p(3.5 * s, 2.4, 2.0)], &[0.45, 0.62, 0.4]), 0.25));
        o.push(add(Cone(p(3.7 * s, 0.6, 2.9), p(4.2 * s, -0.7, 2.7), 0.35, 0.7), 0.05));
        // round ears laid back
        let (root, tip) = (p(2.5 * s, 2.3, -0.6), p(4.5 * s, 5.2, -1.3));
        let (t, side) = (cfg.pick(1.1, 1.4), m * v(0.83 * s, -0.55, 0.0));
        o.push(add(FlatCone::new(root, tip, 1.9, 1.7, t, side).rounded(0.4), 0.4));
        let dip = m * v(0.0, 0.0, 0.5 * t + 0.1);
        o.push(sub(FlatCone::new(root.lerp(tip, 0.3) + dip, root.lerp(tip, 0.95) + dip, 1.15, 1.05, 0.75, side).rounded(0.3), 0.15));
    }
}

/// The bard on his crate. `b`: feet at the origin, he faces -y.
fn bard(o: &mut Vec<Op>, b: Local, cfg: &Cfg) {
    // crate of boards
    o.push(add(b.cuboid(v(0.0, 0.0, -2.5), v(3.3, 3.2, 2.6), 0.2, M3::ID), 0.05));
    for s in [-1.0, 1.0] {
        for z in [-4.1, -0.6] {
            o.push(add(b.cuboid(v(0.0, 3.1 * s, z), v(3.6, 0.4, 0.6), 0.12, M3::ID), 0.04));
            o.push(add(b.cuboid(v(3.2 * s, 0.0, z), v(0.4, 3.4, 0.6), 0.12, M3::ID), 0.04));
        }
        for x in [-1.1, 1.1] {
            o.push(sub(b.cone(v(x, 3.2 * s, -3.2), v(x, 3.2 * s, -1.5), 0.24, 0.24), 0.03));
            o.push(sub(b.cone(v(3.3 * s, x, -3.2), v(3.3 * s, x, -1.5), 0.24, 0.24), 0.03));
        }
        // knees that knock
        o.push(add(Tube::new(&[v(1.0 * s, 0.0, 3.6), v(0.8 * s, -0.7, 2.0), v(1.5 * s, 0.1, 0.5)].map(|q| b.p(q)), &[1.15, 1.0, 0.85], true), 0.15));
        o.push(add(b.ball(v(1.55 * s, -0.6, 0.45), v(0.9, 1.6, 0.65)), 0.15));
    }
    // coat and ruff
    o.push(add(b.cone(v(0.0, 0.1, 3.7), v(0.0, 0.0, 5.4), 2.1, 1.7), 0.2));
    o.push(add(b.cone(v(0.0, 0.0, 5.4), v(0.0, 0.0, 7.1), 1.7, 1.7), 0.3));
    o.push(add(b.cone(v(0.0, 0.0, 7.5), v(0.0, -0.1, 9.5), 1.0, 1.0), 0.2));
    let ruff = b;
    let folds = move |p: V3| {
        let q = ruff.inv(p) - v(0.0, 0.0, 8.5);
        let a = q[0].atan2(q[1]);
        0.7 * (q[0].hypot(q[1]) - 1.7).hypot(1.2 * (q[2] - 0.18 * (9.0 * a).sin())) - 0.7 * 0.62
    };
    let mid = b.p(v(0.0, 0.0, 8.5));
    o.push(add(Func(folds, mid - v(3.2, 3.2, 1.2), mid + v(3.2, 3.2, 1.2)), 0.08));
    // head with a grin that is all teeth
    let c = v(0.0, -0.2, 11.0);
    o.push(add(b.ball(c, v(2.1, 2.0, 2.2)), 0.1));
    o.push(add(b.sphere(v(0.0, -2.3, 10.9), 0.5), 0.12));
    o.push(sub(b.ball(v(0.0, -2.05, 9.85), v(1.15, 0.6, 0.5)), 0.05));
    o.push(add(b.ball(v(0.0, -1.55, 9.9), v(1.0, 0.32, 0.4)), 0.02));
    for x in [-0.45, 0.0, 0.45] {
        o.push(sub(b.cone(v(x, -1.87, 9.5), v(x, -1.87, 10.3), 0.1, 0.1), 0.02));
    }
    for s in [-1.0, 1.0] {
        // eyes on the hyena, brows up
        let e = v(0.85 * s, -1.7, 11.5);
        o.push(add(b.sphere(e, 0.62), 0.05));
        o.push(sub(b.sphere(e + v(-0.42, -0.8, 0.42).unit() * 0.62, cfg.pick(0.26, 0.32)), 0.02));
        o.push(add(b.cone(v(0.4 * s, -1.65, 12.6), v(1.5 * s, -1.2, 12.2), cfg.pick(0.27, 0.36), cfg.pick(0.25, 0.34)), 0.06));
        o.push(add(b.ball(v(2.1 * s, 0.0, 10.9), v(0.45, 0.6, 0.8)), 0.1));
        for (y, z) in [(-0.6, 12.4), (0.9, 11.8), (1.0, 10.3), (0.2, 9.8)] {
            o.push(add(b.sphere(v(1.7 * s - 0.15 * s * y, y, z), 0.8), 0.12)); // curls
        }
    }
    o.push(add(b.ball(v(0.0, 1.3, 11.0), v(1.7, 1.0, 1.8)), 0.2));
    o.push(add(b.cone(v(1.9, -1.1, 11.4), v(2.05, -1.1, 10.4), 0.25, 0.5), 0.04)); // sweat
    // beret with a feather
    o.push(add(b.ell(v(0.4, 0.7, 13.6), v(2.7, 2.6, 0.95), rot(0.0, 14.0, 0.0)), 0.1));
    let (quill, end) = (b.p(v(1.9, 0.6, 13.2)), b.p(v(3.6, 2.8, 16.6)));
    o.push(add(FlatCone::new(quill, end, 0.6, 0.85, cfg.pick(0.8, 1.1), b.r * v(0.5, -0.6, 0.2)).rounded(0.3), 0.12));
    // left arm with the open book, right arm that makes the point
    let r = cfg.pick(0.72, 0.8);
    let hand = v(1.0, -2.9, 5.9);
    o.push(add(Tube::new(&[v(1.6, 0.0, 7.3), v(2.9, -1.2, 5.6), hand].map(|q| b.p(q)), &[r + 0.3, r + 0.1, r], true), 0.15));
    o.push(add(b.sphere(hand, 0.85), 0.1));
    let spine = v(0.6, -3.5, 6.7);
    for s in [-1.0, 1.0] {
        let turn = rot(22.0, 0.0, 0.0) * rot(0.0, 0.0, 16.0 * s);
        o.push(add(b.cuboid(spine + turn * v(1.15 * s, 0.0, 0.0), v(1.25, cfg.pick(0.42, 0.55), 1.5), 0.1, turn), 0.05));
        // the mask on the cover: an eye on each side, the smile across
        o.push(sub(b.sphere(spine + turn * v(0.85 * s, -0.5, 0.5), cfg.pick(0.26, 0.32)), 0.02));
        let grin = [v(0.1 * s, -0.5, -0.7), v(0.9 * s, -0.5, -0.5), v(1.5 * s, -0.5, 0.0)].map(|q| b.p(spine + turn * q));
        o.push(sub(vine(&grin, &[0.2, 0.2, 0.15]), 0.02));
    }
    let hand = v(-3.9, -1.2, 10.4);
    o.push(add(Tube::new(&[v(-1.6, 0.0, 7.3), v(-3.6, -0.7, 7.5), hand].map(|q| b.p(q)), &[r + 0.3, r + 0.1, r], true), 0.15));
    o.push(add(b.sphere(hand, 0.85), 0.1));
    let f = cfg.pick(0.36, 0.5);
    o.push(add(b.cone(hand, hand + v(-0.2, -0.1, 2.2), f + 0.06, f), 0.08));
    o.push(add(b.cone(hand, hand + v(0.9, -0.5, 0.7), f, f), 0.08)); // thumb
}

/// The cub that waits for its dinner. `b`: seat at the origin, it faces -y.
fn cub(o: &mut Vec<Op>, b: Local, cfg: &Cfg) {
    let mut parts: Vec<Box<dyn Prim>> = vec![
        Box::new(b.cone(v(0.0, 1.2, 2.6), v(0.0, -0.2, 7.0), 2.9, 2.2)),
        Box::new(b.ball(v(0.0, -0.9, 10.2), v(2.7, 2.5, 2.5))),
    ];
    for s in [-1.0, 1.0] {
        parts.push(Box::new(b.ball(v(2.2 * s, 0.6, 2.2), v(1.5, 2.6, 2.2))));
    }
    o.push(pelt(parts, 0.5, 0.65, SEED + 7, cfg));
    o.push(add(b.cone(v(0.0, -2.4, 9.5), v(0.0, -4.3, 9.3), 1.45, 1.1), 0.3));
    o.push(add(b.ball(v(0.0, -5.2, 9.85), v(0.75, 0.5, 0.5)), 0.08));
    // a mouth as straight as a ruler
    let mouth = [v(-1.2, -3.5, 8.85), v(-0.85, -4.85, 8.85), v(0.0, -5.3, 8.85), v(0.85, -4.85, 8.85), v(1.2, -3.5, 8.85)].map(|q| b.p(q));
    o.push(sub(vine(&mouth, &[0.2, 0.24, 0.24, 0.24, 0.2]), 0.04));
    for s in [-1.0, 1.0] {
        // eyes half shut
        let e = v(1.25 * s, -2.85, 11.0);
        o.push(add(b.sphere(e, 0.8), 0.06));
        o.push(sub(b.sphere(e + v(0.15, -0.78, -0.15), cfg.pick(0.3, 0.36)), 0.02));
        o.push(add(b.ball(e + v(0.0, -0.1, 0.5), v(0.95, 0.9, 0.42)), 0.04));
        let (root, tip) = (v(1.7 * s, -0.6, 11.7), v(3.1 * s, -0.3, 14.0));
        let (t, side) = (cfg.pick(0.9, 1.2), b.r * v(0.86 * s, 0.0, -0.5));
        o.push(add(FlatCone::new(b.p(root), b.p(tip), 1.35, 1.3, t, side).rounded(0.35), 0.25));
        let dip = v(0.0, -0.5 * t - 0.12, 0.0);
        o.push(sub(FlatCone::new(b.p(root.lerp(tip, 0.4) + dip), b.p(tip + dip), 0.75, 0.75, 0.6, side).rounded(0.2), 0.1));
        // hind paw; arm with a fist
        paw(o, b.p(v(2.5 * s, -2.2, 0.75)), b.r * v(0.2 * s, -1.0, 0.0), UP, 0.55, cfg);
        let fist = v(3.7 * s, -3.5, 5.4);
        o.push(add(Tube::new(&[v(1.7 * s, -0.9, 6.5), v(3.5 * s, -1.5, 4.8), fist].map(|q| b.p(q)), &[1.15, 0.95, 0.85], true), 0.2));
        o.push(add(b.ball(fist, v(1.05, 1.05, 0.95)), 0.1));
    }
    let r = cfg.pick(0.45, 0.58);
    let (x, y) = (3.7, -3.6);
    // fork in the right paw, knife in the left one
    o.push(add(b.cone(v(-x, y, 3.8), v(-x, y, 9.0), r, r), 0.05));
    o.push(add(b.cuboid(v(-x, y, 9.1), v(1.3, cfg.pick(0.42, 0.55), 0.45), 0.15, M3::ID), 0.1));
    for i in cfg.choose(vec![-0.92, 0.0, 0.92], vec![-0.8, 0.8]) {
        o.push(add(b.cone(v(-x + i, y, 9.1), v(-x + i, y, 11.4), cfg.pick(0.36, 0.5), cfg.pick(0.3, 0.45)), 0.04));
    }
    o.push(add(b.cone(v(x, y, 3.8), v(x, y, 6.8), r + 0.05, r + 0.05), 0.05));
    let blade = FlatCone::new(b.p(v(x, y, 6.4)), b.p(v(x, y, 11.2)), 0.8, 0.5, cfg.pick(0.75, 1.1), b.r * v(1.0, 0.0, 0.0));
    o.push(add(blade.rounded(0.2), 0.05));
    // bib with a bone on it, tied behind the neck
    o.push(add(b.ell(v(0.0, -1.95, 5.6), v(2.0, 0.95, 2.3), rot(-14.0, 0.0, 0.0)), 0.06));
    o.push(add(Ring(b.p(v(0.0, -0.4, 7.6)), UP, 2.05, cfg.pick(0.42, 0.52)), 0.08));
    for s in [-1.0, 1.0] {
        o.push(add(b.cone(v(0.0, 1.7, 7.5), v(1.4 * s, 2.7, 7.0), 0.5, cfg.pick(0.5, 0.6)), 0.1));
        for z in [-0.28, 0.28] {
            o.push(sub(b.sphere(v(0.8 * s, -2.85, 5.6 + z), cfg.pick(0.3, 0.34)), 0.03));
        }
    }
    o.push(sub(b.cone(v(-0.8, -2.92, 5.6), v(0.8, -2.92, 5.6), 0.24, 0.24), 0.03));
}

/// Bone with two knobs at each end.
fn bone(o: &mut Vec<Op>, a: V3, b: V3, r: f64) {
    let side = (b - a).cross(UP).unit() * (0.85 * r);
    o.push(add(rod(a, b, r), 0.05));
    for q in [a, b] {
        o.push(add(Sphere(q + side, 1.25 * r), 0.15));
        o.push(add(Sphere(q - side, 1.25 * r), 0.15));
    }
}

/// The skull of the last comedian, in cap and bells. `b`: on the ground, it faces -y.
fn skull(o: &mut Vec<Op>, b: Local, cfg: &Cfg) {
    o.push(add(b.ball(v(0.0, 0.0, 2.5), v(2.1, 2.3, 2.0)), 0.1));
    o.push(add(b.cuboid(v(0.0, -1.3, 0.9), v(1.25, 1.0, 1.0), 0.3, M3::ID), 0.4));
    o.push(sub(b.sphere(v(0.0, -2.45, 1.75), 0.34), 0.05));
    for s in [-1.0, 1.0] {
        o.push(sub(b.sphere(v(0.85 * s, -2.15, 2.5), 0.66), 0.08));
        for x in [0.25, 0.75] {
            o.push(sub(b.cone(v(x * s, -2.35, 0.1), v(x * s, -2.35, 1.0), 0.13, 0.13), 0.02));
        }
        // horns of the cap, a bell on each
        let horn = [v(0.9 * s, 0.3, 4.2), v(2.5 * s, 0.2, 5.5), v(3.9 * s, 0.0, 4.4), v(4.2 * s, -0.1, 3.2)].map(|q| b.p(q));
        o.push(add(vine(&horn, &[1.3, 1.05, 0.75, 0.55]), 0.2));
        let bell = v(4.2 * s, -0.1, 2.5);
        o.push(add(b.sphere(bell, 0.95), 0.05));
        o.push(sub(Ring(b.p(bell), UP, 1.0, 0.16), 0.02));
    }
    o.push(add(b.ball(v(0.0, 0.3, 3.8), v(2.4, 2.45, 1.2)), 0.08));
    o.push(add(Ring(b.p(v(0.0, 0.2, 3.35)), b.r * v(0.0, 0.12, 1.0).unit(), 2.0, cfg.pick(0.5, 0.58)), 0.05));
}

/// What earlier dinners left, stones and grass.
fn remains(o: &mut Vec<Op>, h: f64, cfg: &Cfg) {
    let up = UP * h;
    let mut g = Rng::new(SEED + 11);
    // a shield for a plate, licked clean but for a bone
    let dish = v(-5.6, -18.2, 0.55) + up;
    o.push(add(Ellipsoid(dish, v(3.8, 3.8, 0.95), M3::ID), 0.1));
    o.push(sub(Ellipsoid(dish + UP * 1.15, v(3.1, 3.1, 0.75), M3::ID), 0.1));
    o.push(add(Ring(dish + UP * 0.25, UP, 3.45, cfg.pick(0.5, 0.58)), 0.08));
    o.push(add(Sphere(dish + UP * 0.1, 1.0), 0.1)); // boss
    bone(o, dish + v(-1.9, -0.7, 0.95), dish + v(2.0, 0.9, 1.05), cfg.pick(0.55, 0.65));
    // ribs of something large
    let r = cfg.pick(0.62, 0.78);
    o.push(add(vine(&[v(13.6, 1.8, 0.6) + up, v(14.0, 7.0, 0.8) + up, v(13.2, 13.2, 0.6) + up], &[1.0, 1.2, 0.8]), 0.1));
    for i in 0..4 {
        let (y, tall) = (3.4 + 2.7 * f64::from(i), 5.8 - 0.7 * f64::from(i));
        let far = 20.4 - 0.55 * f64::from(i);
        let rib = [v(13.9, y, 0.6), v(14.8, y, 0.75 * tall), v(17.2, y + 0.3, tall), v(far - 0.6, y + 0.3, 0.6 * tall), v(far, y, 0.0)];
        o.push(add(vine(&rib.map(|q| q + up), &[r + 0.1, r + 0.05, r, r, r - 0.05]), 0.12));
    }
    bone(o, v(-18.6, -1.6, 0.65) + up, v(-14.6, 1.8, 0.7) + up, cfg.pick(0.65, 0.75));
    for (x, y, s) in [(-19.0, 7.0, 1.7), (8.2, 19.6, 1.9), (10.4, -18.0, 1.1), (20.6, -1.0, 1.4)] {
        o.push(add(boulder(v(x, y, 0.2) + up, v(s, 0.85 * s, 0.75 * s), &mut g, 18), 0.1));
    }
    for (x, y) in [(-16.6, 12.6), (11.0, 17.4), (-19.8, 3.4), (4.6, -11.6), (19.6, -4.6)] {
        for _ in 0..cfg.choose(7, 5) {
            let a = g.uniform(0.0, 6.28);
            let root = v(x + 0.7 * a.cos(), y + 0.7 * a.sin(), 0.0) + up;
            let tip = root + v(1.1 * a.cos(), 1.1 * a.sin(), g.uniform(1.6, 2.8));
            o.push(add(Cone(root, tip, cfg.pick(0.46, 0.6), cfg.pick(0.28, 0.45)), 0.1));
        }
    }
}

/// Trampled earth.
fn earth(x: f64, y: f64) -> f64 {
    0.3 + 0.13 * (0.55 * x + 0.8 * (0.4 * y).sin()).sin() + 0.1 * (0.7 * y - 0.35 * x).sin() + 0.05 * (1.9 * x + 1.3 * y).sin()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let at = SEAT + UP * h;
    let mut o = vec![ground(h, r_top, 1.2, earth)];
    body(&mut o, at, cfg);
    mane(&mut o, at, cfg);
    head(&mut o, at, cfg);
    bard(&mut o, Local { c: v(13.4, -9.4, 5.2) + UP * h, r: rot(0.0, 0.0, -46.0), s: 1.05 }, cfg);
    cub(&mut o, Local { c: v(-13.0, -10.5, 0.1) + UP * h, r: rot(0.0, 0.0, 33.0), s: 1.0 }, cfg);
    skull(&mut o, Local { c: v(3.4, -18.3, 0.1) + UP * h, r: rot(0.0, 0.0, 8.0), s: 1.0 }, cfg);
    remains(&mut o, h, cfg);
    // the raised nose is the highest point
    let top = (SKULL + basis(HOWL, UP) * NOSE)[2] + 0.9;
    figure(finish(cfg, DIAM, 0.14, cfg.pick(0.04, 0.09), &o)?, &[("top", top)])
}

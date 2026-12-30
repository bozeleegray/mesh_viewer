//! Catoblepas (#2573), Large, 50 mm base: the heavy-headed bull of Aelian and Pliny, whose look kills. The head is too heavy to
//! carry, so it lies on a pillow in a wheelbarrow, and a goblin in a blindfold heaves at the handles. A crow did not read the sign.
//! The beast faces -y; the barrow stands across its front with the wheel at -x, and the goblin pushes from +x.
use crate::bases::base_dims;
use crate::geom::{basis, rot, tangents, v, M3, UP, V3};
use crate::kits::common::mushroom;
use crate::kits::legends::blades;
use crate::kits::limbs::FlatCone;
use crate::kits::sculpt::{boulder, disc, finish, ground, ramp, spline, vine, Union};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Displace, Ellipsoid, Local, Op, Prim, Ring, Tube};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 50.0;
const SEED: u64 = 2573;
/// Middle of the skull over the base top, and where the muzzle points.
const SKULL: V3 = v(0.0, -11.2, 9.0);
const FORWARD: V3 = v(0.08, -1.0, -0.06);
/// Middle of the barrow, on the ground.
const BARROW: V3 = v(0.0, -11.5, 0.0);
/// The neck, from the shoulders into the back of the skull.
const NECK: [V3; 5] = [v(0.0, 1.0, 17.5), v(-1.5, -4.0, 18.0), v(-2.6, -8.0, 16.0), v(-1.7, -10.2, 12.6), v(-0.4, -10.4, 10.0)];
const NECK_R: [f64; 5] = [4.2, 3.1, 2.5, 2.4, 2.7];
const SHOULDERS: (V3, V3) = (v(0.0, 2.5, 13.0), v(6.8, 6.0, 7.4));
const HUMP: (V3, V3) = (v(0.0, 3.5, 18.0), v(4.2, 5.5, 4.5));
const BARREL: (V3, V3) = (v(0.0, 8.5, 11.2), v(7.2, 8.5, 7.2));

/// Half width of the body at (y, z), and of the neck in front of the shoulders.
fn flank(y: f64, z: f64) -> f64 {
    let wide = |(c, r): (V3, V3)| r[0] * (1.0 - ((y - c[1]) / r[1]).powi(2) - ((z - c[2]) / r[2]).powi(2)).max(0.0).sqrt();
    wide(SHOULDERS).max(wide(HUMP)).max(wide(BARREL)).max(3.5)
}

/// Trunk, neck and legs in one hide with strokes of coarse hair.
fn body(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let ell = |c: V3, r: V3| Box::new(Ellipsoid(at + c, r, M3::ID)) as Box<dyn Prim>;
    let neck = spline(&NECK.map(|q| at + q), 6);
    let mut parts = vec![
        ell(v(0.0, 14.5, 11.5), v(6.2, 6.4, 6.4)),
        ell(BARREL.0, BARREL.1),
        ell(SHOULDERS.0, SHOULDERS.1),
        ell(HUMP.0, HUMP.1),
        Box::new(Tube::new(&neck, &ramp(&NECK_R, neck.len()), true)),
    ];
    let mut feet = Vec::new();
    for s in [-1.0, 1.0] {
        // the right foreleg is braced a little ahead of the left one
        let y = if s < 0.0 { -1.6 } else { 1.0 };
        for (line, r) in [
            ([v(4.5 * s, 2.0, 9.4), v(5.4 * s, 0.4 * (2.0 + y), 5.4), v(5.5 * s, y, 2.0)], [3.3, 2.2, 1.9]),
            ([v(4.2 * s, 14.4, 9.6), v(5.5 * s, 16.6, 5.6), v(5.6 * s, 15.4, 2.0)], [4.0, 2.4, 1.9]),
        ] {
            parts.push(Box::new(Tube::new(&line.map(|q| at + q), &r, true)));
            feet.push(at + line[2]);
        }
    }
    let hair = Noise3::new(1.2, SEED);
    let deep = cfg.pick(0.14, 0.08);
    // the hair lies downward, so the strokes are long in z
    let coat = move |p: V3| deep * hair.at(v(p[0], p[1], 0.3 * p[2]));
    o.push(add(Displace(Union(parts, 1.6), coat, deep), 0.3));
    for f in feet {
        // cloven hoof under a fringe of hair
        for x in [-0.95, 0.95] {
            o.push(add(Ellipsoid(f + v(x, -0.8, -1.0), v(1.05, 1.9, 1.35), rot(0.0, 0.0, -6.0 * x)), 0.08));
        }
        for i in 0..8 {
            let a = 0.785 * f64::from(i);
            let d = v(a.cos(), a.sin(), 0.0);
            o.push(add(Cone(f + d * 1.5 + UP * 1.2, f + d * 2.2 - UP * 0.5, 0.65, cfg.pick(0.32, 0.48)), 0.12));
        }
    }
}

/// Long hair of the neck and shoulders, bristles down the back.
fn mane(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let mut g = Rng::new(SEED + 1);
    let tip = cfg.pick(0.3, 0.48);
    // locks part on the top of the neck and hang down on both sides; none over the face
    let line = spline(&NECK.map(|q| at + q), 6);
    let (dirs, radii) = (tangents(&line), ramp(&NECK_R, line.len()));
    for i in (3..17).step_by(cfg.choose(1, 2)) {
        let (c, r) = (line[i], radii[i]);
        let side = dirs[i].cross(UP).unit();
        let top = side.cross(dirs[i]).unit();
        for s in [-1.0, 1.0] {
            let w = side * s;
            let fall = g.uniform(1.4, 2.8);
            let lock = [
                c + top * (0.95 * r) + w * (0.1 * r),
                c + top * (0.55 * r) + w * (0.95 * r),
                c + w * (1.1 * r) - top * (0.2 * r),
                c + w * (0.95 * r) - top * (0.55 * r) - UP * fall,
            ];
            o.push(add(vine(&lock, &[0.7, 0.85, 0.75, tip]), 0.15));
        }
    }
    // a shaggy cape over the shoulders, the lower row first
    for (high, low) in [(14.6, 7.6), (18.4, 12.2)] {
        for i in 0..cfg.choose(9, 6) {
            let y = -1.6 + cfg.pick(1.1, 1.65) * i as f64 + g.uniform(-0.2, 0.2);
            for s in [-1.0, 1.0] {
                let end = low + g.uniform(-0.8, 0.8);
                let hang = |t: f64, out: f64| {
                    let (yy, z) = (y + 0.8 * t, high + (end - high) * t);
                    at + v(s * (flank(yy, z) + out), yy, z)
                };
                o.push(add(vine(&[hang(0.0, -0.2), hang(0.35, 0.3), hang(0.7, 0.35), hang(1.0, 0.1)], &[0.75, 0.95, 0.8, tip]), 0.15));
            }
        }
    }
    let ridge = [
        v(0.0, -1.0, 20.6), v(0.0, 2.5, 22.1), v(0.0, 6.0, 21.5), v(0.0, 8.8, 18.8), v(0.0, 12.0, 18.0), v(0.0, 16.0, 17.3), v(0.0, 19.0, 15.6),
    ];
    let line = spline(&ridge.map(|q| at + q), 4);
    for (p, d) in line.iter().zip(tangents(&line)) {
        let out = v(1.0, 0.0, 0.0).cross(d).unit();
        let out = if out[2] < 0.0 { -out } else { out };
        for x in [-0.8, 0.8] {
            let root = *p + v(x, 0.0, -0.4);
            let to = (out + d * g.uniform(0.7, 1.2) + v(0.35 * x, 0.0, 0.0)).unit();
            o.push(add(Cone(root, root + to * g.uniform(1.7, 2.3), 0.8, tip), 0.15));
        }
    }
}

/// Tail round its left side, with the bony club on the ground.
fn tail(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let club = at + v(15.6, 9.4, 2.4);
    let line = [v(0.0, 19.4, 14.0), v(3.4, 21.6, 9.6), v(8.4, 19.6, 4.6), v(13.2, 14.8, 2.0)].map(|q| at + q);
    o.push(add(vine(&[line[0], line[1], line[2], line[3], club], &[1.8, 1.35, 1.25, 1.2, 1.4]), 0.5));
    o.push(add(Ellipsoid(club, v(2.2, 2.7, 2.1), rot(0.0, 0.0, 25.0)), 0.3));
    for i in 0..9 {
        // knobs spread evenly over the club
        let z = 0.9 - 0.16 * f64::from(i);
        let a = 2.39996 * f64::from(i);
        let d = v((1.0 - z * z).sqrt() * a.cos(), (1.0 - z * z).sqrt() * a.sin(), z);
        o.push(add(Cone(club + d * 1.7, club + d * 3.0, 0.85, cfg.pick(0.42, 0.55)), 0.12));
    }
}

/// The head on its pillow: bull's horns, boar's tusks, eyes that can hardly stay open. x to its left, y up, z forward.
fn head(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let l = Local { c: at + SKULL, r: basis(FORWARD, UP), s: 1.0 };
    let line = |q: &[V3], r: &[f64]| vine(&q.iter().map(|q| l.p(*q)).collect::<Vec<_>>(), r);
    let tip = cfg.pick(0.35, 0.5);
    o.push(add(l.ball(V3::default(), v(3.7, 3.3, 3.6)), 0.5));
    o.push(add(l.cone(v(0.0, -0.2, 2.0), v(0.0, -0.5, 6.0), 2.7, 2.2), 0.7));
    o.push(add(l.ball(v(0.0, -0.4, 6.6), v(2.8, 2.1, 1.6)), 0.5));
    // folds across the bridge of the nose
    for z in [4.0, 4.9] {
        o.push(sub(line(&[v(-1.3, 1.5, z), v(0.0, 1.98, z + 0.25), v(1.3, 1.5, z)], &[0.15, 0.32, 0.15]), 0.12));
    }
    // the mouth sags at the corners
    let lips = [
        v(-2.35, -1.6, 3.9), v(-2.4, -1.4, 6.3), v(-1.5, -1.3, 7.7), v(0.0, -1.2, 8.05), v(1.5, -1.3, 7.7), v(2.4, -1.4, 6.3), v(2.35, -1.6, 3.9),
    ];
    let w = cfg.pick(0.24, 0.32);
    o.push(sub(line(&lips, &[0.5 * w, w, w, w, w, w, 0.5 * w]), 0.06));
    for s in [-1.0, 1.0] {
        o.push(sub(l.ball(v(1.15 * s, 0.5, 8.0), v(0.55, 0.42, 0.6)), 0.12));
        // brow bone, eye, the heavy lid and the bag below it
        let eye = v(2.5 * s, 1.2, 2.0);
        let look = v(0.4 * s, -0.12, 0.9).unit();
        o.push(add(l.sphere(eye, 1.05), 0.08));
        o.push(sub(l.sphere(eye + look * 1.12, cfg.pick(0.36, 0.42)), 0.03));
        o.push(add(l.ell(eye + v(0.0, 0.62, 0.05), v(1.2, 0.62, 1.2), rot(0.0, 0.0, -10.0 * s)), 0.05));
        let bag = [v(-0.85 * s, -0.55, 0.95), v(0.2 * s, -1.05, 0.95), v(1.05 * s, -0.6, 0.35)].map(|q| eye + q);
        o.push(add(line(&bag, &[0.3, 0.46, 0.3]), 0.12));
        o.push(add(line(&[v(0.9 * s, 2.35, 3.0), v(2.4 * s, 2.55, 2.5), v(3.5 * s, 1.7, 1.2)], &[0.5, 0.65, 0.45]), 0.25));
        // horns, ringed at the root
        let horn = [v(2.2 * s, 2.0, -0.8), v(4.7 * s, 2.7, -0.9), v(6.7 * s, 1.7, 0.2), v(7.2 * s, 1.3, 2.2), v(6.7 * s, 2.2, 3.7)];
        o.push(add(line(&horn, &[1.6, 1.4, 1.1, 0.8, tip]), 0.2));
        for x in [3.4, 4.2, 5.0] {
            o.push(add(Ring(l.p(v(x * s, 2.35 + 0.1 * (x - 3.4), -0.87)), l.r * v(s, 0.2, 0.0).unit(), 1.25, 0.32), 0.1));
        }
        // ears hang over the side of the barrow
        let (root, end) = (v(3.1 * s, 0.4, -1.3), v(6.1 * s, -1.5, -1.6));
        let thick = cfg.pick(1.0, 1.3);
        o.push(add(FlatCone::new(l.p(root), l.p(end), 1.0, 0.75, thick, l.r * v(0.0, 0.0, 1.0)).rounded(0.35), 0.3));
        // tusks out of the lower jaw
        let tusk = [v(2.0 * s, -1.5, 5.6), v(3.3 * s, -1.2, 6.3), v(3.8 * s, 0.2, 6.8), v(3.4 * s, 1.7, 6.9)];
        o.push(add(line(&tusk, &[0.8, 0.75, 0.62, tip]), 0.1));
    }
    // forelock
    for x in [-1.5, -0.75, 0.0, 0.75, 1.5] {
        let far = 4.2 - 0.7 * f64::abs(x);
        o.push(add(line(&[v(x, 3.0, -1.2), v(1.1 * x, 3.3, 0.9), v(1.2 * x, 2.9, 2.6), v(1.1 * x, 2.35, far)], &[0.75, 0.85, 0.7, tip]), 0.12));
    }
    // a daisy, half eaten
    let stem = [v(1.4, -1.2, 7.2), v(1.9, -1.4, 8.6), v(2.3, -2.6, 9.3)];
    o.push(add(line(&stem, &[cfg.pick(0.36, 0.5)]), 0.06));
    let face = basis(v(0.25, -0.5, 0.85), UP);
    for i in 0..5 {
        let a = 1.2566 * f64::from(i);
        o.push(add(l.sphere(stem[2] + face * v(0.85 * a.cos(), 0.85 * a.sin(), 0.0), cfg.pick(0.55, 0.62)), 0.04));
    }
    o.push(add(l.sphere(stem[2] + face * v(0.0, 0.0, 0.3), 0.6), 0.03));
}

/// The wheelbarrow with its pillow. b stands on the ground, the wheel at -x.
fn barrow(o: &mut Vec<Op>, b: &Local, cfg: &Cfg) {
    let groove = cfg.pick(0.16, 0.22);
    o.push(add(b.cuboid(v(0.0, 0.0, 3.9), v(5.5, 3.3, 0.55), 0.15, M3::ID), 0.05));
    for s in [-1.0, 1.0] {
        // boards of the sides and ends, leaning out
        o.push(add(b.cuboid(v(0.0, 3.6 * s, 5.2), v(6.0, 0.55, 1.6), 0.15, rot(-9.0 * s, 0.0, 0.0)), 0.05));
        o.push(add(b.cuboid(v(5.7 * s, 0.0, 5.2), v(0.55, 3.7, 1.6), 0.15, rot(0.0, 9.0 * s, 0.0)), 0.05));
        o.push(sub(b.cone(v(-5.8, 4.17 * s, 5.2), v(5.8, 4.17 * s, 5.2), groove, groove), 0.03));
        for x in [-4.6, 4.6] {
            o.push(add(b.cuboid(v(x, 4.1 * s, 5.2), v(0.55, 0.4, 1.5), 0.12, rot(-9.0 * s, 0.0, 0.0)), 0.04));
        }
        // shaft from the axle to the handle, leg
        o.push(add(b.cone(v(-10.3, 1.6 * s, 2.75), v(13.4, 2.75 * s, 5.75), 0.6, 0.55), 0.06));
        o.push(add(b.cone(v(4.4, 2.8 * s, 4.6), v(4.9, 3.0 * s, 0.1), 0.65, 0.6), 0.08));
    }
    // wheel
    let hub = v(-9.6, 0.0, 2.85);
    o.push(add(b.cone(hub - v(0.0, 2.0, 0.0), hub + v(0.0, 2.0, 0.0), 0.65, 0.65), 0.05));
    o.push(add(Ring(b.p(hub), b.r * v(0.0, 1.0, 0.0), 2.15, 0.58), 0.05));
    for i in 0..3 {
        let a = 1.0472 * f64::from(i) + 0.3;
        let d = v(a.cos(), 0.0, a.sin()) * 2.1;
        o.push(add(b.cone(hub - d, hub + d, cfg.pick(0.38, 0.5), cfg.pick(0.38, 0.5)), 0.08));
    }
    // pillow, its corners over the rim
    o.push(add(b.ball(v(0.0, 0.0, 5.5), v(5.2, 3.6, 1.5)), 0.1));
    for (x, y) in [(-4.9, -3.0), (4.9, -3.0), (-4.9, 3.0), (4.9, 3.0)] {
        o.push(add(b.cone(v(0.8 * x, 0.8 * y, 5.8), v(1.1 * x, 1.1 * y, 6.9), 1.1, 0.6), 0.3));
        o.push(add(b.sphere(v(1.14 * x, 1.14 * y, 7.1), 0.65), 0.05));
    }
}

/// The goblin. b: between its feet, it faces -y and holds the handles.
fn goblin(o: &mut Vec<Op>, b: &Local, cfg: &Cfg) {
    let limb = |q: [V3; 3], r: [f64; 3]| Tube::new(&q.map(|q| b.p(q)), &r, true);
    // patched tunic with a belt
    o.push(add(b.cone(v(0.0, 0.7, 3.9), v(0.0, -0.4, 7.4), 2.0, 1.75), 0.2));
    o.push(add(b.cone(v(0.0, 0.8, 3.7), v(0.0, 1.0, 2.9), 2.0, 2.15), 0.2));
    o.push(add(Ring(b.p(v(0.0, 0.45, 4.7)), b.r * v(0.0, -0.3, 1.0).unit(), 1.85, 0.42), 0.05));
    o.push(add(b.cone(v(0.0, -0.4, 7.4), v(0.0, -1.3, 9.2), 1.1, 1.0), 0.2));
    for s in [-1.0, 1.0] {
        // one foot ahead, one far behind
        let y = if s < 0.0 { -1.5 } else { 2.5 };
        o.push(add(limb([v(0.9 * s, 0.8, 3.4), v(1.45 * s, 0.4 * y - 0.6, 2.2), v(1.4 * s, y, 0.9)], [1.2, 1.0, 0.85]), 0.15));
        o.push(add(b.ball(v(1.45 * s, y - 0.7, 0.75), v(1.05, 1.7, 0.7)), 0.15));
        for x in [-0.6, 0.0, 0.6] {
            o.push(add(b.sphere(v(1.45 * s + x, y - 2.2 + 0.4 * f64::abs(x), 0.65), 0.48), 0.06));
        }
        let fist = v(2.7 * s, -2.2, 5.65);
        o.push(add(limb([v(1.7 * s, -0.3, 7.3), v(3.2 * s, 0.4, 6.2), fist], [1.05, 0.9, 0.8]), 0.15));
        o.push(add(b.ball(fist, v(1.0, 1.05, 1.0)), 0.1));
        for y in [-0.45, 0.0, 0.45] {
            o.push(sub(b.cone(fist + v(1.02 * s, y, -0.5), fist + v(1.02 * s, y, 0.5), 0.13, 0.13), 0.03));
        }
    }
    // head: gritted teeth, long nose, ears straight out
    let c = v(0.0, -1.6, 10.5);
    o.push(add(b.ball(c, v(2.35, 2.15, 2.05)), 0.12));
    o.push(sub(b.ball(v(0.0, -3.4, 9.25), v(1.2, 0.6, 0.48)), 0.05));
    o.push(add(b.ball(v(0.0, -2.95, 9.25), v(1.05, 0.42, 0.42)), 0.02));
    for x in [-0.5, 0.0, 0.5] {
        o.push(sub(b.cone(v(x, -3.4, 8.8), v(x, -3.4, 9.7), 0.12, 0.12), 0.02));
    }
    o.push(add(b.cone(v(0.0, -3.4, 10.5), v(0.0, -5.4, 9.9), 0.7, 0.55), 0.15));
    for s in [-1.0, 1.0] {
        let (root, end) = (v(1.9 * s, -1.4, 10.4), v(5.4 * s, -0.5, 11.5));
        let side = v(0.0, -0.35, 1.0);
        let t = cfg.pick(0.85, 1.15);
        o.push(add(FlatCone::new(b.p(root), b.p(end), 1.15, cfg.pick(0.4, 0.55), t, b.r * side).rounded(0.3), 0.2));
        let dip = v(0.0, -0.5 * t - 0.15, 0.0);
        let hollow = FlatCone::new(b.p(root.lerp(end, 0.25) + dip), b.p(root.lerp(end, 0.8) + dip), 0.6, 0.3, 0.6, b.r * side);
        o.push(sub(hollow.rounded(0.2), 0.08));
        // ends of the blindfold
        o.push(add(FlatCone::new(b.p(v(0.2 * s, 0.6, 11.2)), b.p(v(1.1 * s, 2.7, 9.9 + 0.5 * s)), 0.5, 0.7, cfg.pick(0.7, 1.0), b.r * v(s, 0.0, 1.0)).rounded(0.25), 0.08));
    }
    // blindfold with two creases and its knot
    o.push(add(disc(b.p(v(0.0, -1.6, 10.75)), b.p(v(0.0, -1.6, 12.0)), 2.5, 2.35, 0.2), 0.04));
    for z in [11.15, 11.6] {
        o.push(sub(Ring(b.p(v(0.0, -1.6, z)), UP, 2.52, 0.14), 0.04));
    }
    o.push(add(b.ball(v(0.0, 0.85, 11.3), v(0.75, 0.6, 0.65)), 0.08));
    // three hairs on top, sweat on the cheek
    for x in [-0.6, 0.0, 0.6] {
        o.push(add(b.cone(v(0.5 * x, -1.5, 12.2), v(1.6 * x, -0.9, 14.0), 0.42, cfg.pick(0.3, 0.45)), 0.1));
    }
    o.push(add(b.cone(v(1.75, -2.9, 10.4), v(1.8, -2.85, 9.5), 0.26, 0.48), 0.04));
}

/// The crow that looked. b: on the ground, it lies on its back with its head toward -y.
fn crow(o: &mut Vec<Op>, b: &Local, cfg: &Cfg) {
    let thin = cfg.pick(0.46, 0.64);
    o.push(add(b.ball(v(0.0, 0.0, 1.4), v(1.6, 2.4, 1.4)), 0.1));
    o.push(add(b.sphere(v(0.0, -2.8, 1.4), 1.3), 0.25));
    o.push(add(b.cone(v(0.0, -3.7, 1.6), v(0.0, -5.6, 1.2), 0.65, cfg.pick(0.34, 0.48)), 0.08));
    let t = cfg.pick(0.8, 1.0);
    o.push(add(FlatCone::new(b.p(v(0.0, 1.8, 1.0)), b.p(v(0.0, 4.8, 0.6)), 0.7, 1.2, t, b.r * v(1.0, 0.0, 0.0)).rounded(0.25), 0.1));
    for s in [-1.0, 1.0] {
        for (x, y) in [(5.0, -0.6), (4.8, 0.7), (4.2, 1.9), (3.3, 2.8)] {
            // flight feathers, fanned
            let feather = FlatCone::new(b.p(v(1.0 * s, 0.0, 1.1)), b.p(v(x * s, y, 0.65)), 0.6, 0.7, t, b.r * v(-y * s, x, 0.0));
            o.push(add(feather.rounded(0.25), 0.03));
        }
        // stiff legs, toes curled
        let foot = v(0.85 * s, 1.0, 5.0);
        o.push(add(b.cone(v(0.6 * s, 0.7, 2.3), foot, thin + 0.1, thin), 0.12));
        for (x, y) in [(-0.8, -0.9), (0.0, -1.2), (0.8, -0.9), (0.0, 1.0)] {
            o.push(add(b.cone(foot, foot + v(x, y, 0.55), thin, thin - 0.08), 0.06));
        }
        // eye: a cross
        let eye = v(0.0, -2.8, 1.4) + v(0.62 * s, -0.3, 0.72).unit() * 1.3;
        for d in [v(0.36 * s, 0.35, -0.3), v(0.36 * s, -0.35, -0.3)] {
            o.push(sub(b.cone(eye - d, eye + d, cfg.pick(0.15, 0.22), cfg.pick(0.15, 0.22)), 0.02));
        }
    }
}

/// Warning sign: an eye, crossed out. b: at the foot of the post, it faces -y.
fn sign(o: &mut Vec<Op>, b: &Local, cfg: &Cfg) {
    let line = |q: [V3; 3], r: f64| vine(&q.map(|q| b.p(q)), &[r]);
    o.push(add(b.cone(v(0.0, 0.5, -0.4), v(0.0, 0.5, 7.4), 0.7, 0.6), 0.1));
    let mid = v(0.0, -0.1, 6.9);
    o.push(add(b.cuboid(mid, v(2.8, 0.55, 2.0), 0.15, M3::ID), 0.05));
    let r = cfg.pick(0.22, 0.28);
    for z in [-1.1, 1.1] {
        o.push(sub(line([v(-2.0, -0.65, 6.9), v(0.0, -0.65, 6.9 + z), v(2.0, -0.65, 6.9)], r), 0.03));
    }
    o.push(sub(b.sphere(v(0.0, -0.75, 6.9), 0.55), 0.03));
    let bar = cfg.pick(0.34, 0.46);
    o.push(add(b.cone(v(-2.2, -0.65, 5.5), v(2.2, -0.65, 8.3), bar, bar), 0.03));
}

/// Reed mace, grass, stones and toadstools of the marsh.
fn marsh(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let mut g = Rng::new(SEED + 5);
    let r = cfg.pick(0.46, 0.6);
    for (x, y, z, dx, dy) in [(-15.4, 7.4, 15.0, -1.4, -1.0), (-17.0, 9.4, 12.0, -1.6, 0.6), (-14.6, 11.0, 17.0, -0.8, 1.2)] {
        let top = at + v(x + dx, y + dy, z);
        let line = spline(&[at + v(x, y, -0.3), at + v(x + 0.25 * dx, y + 0.25 * dy, 0.55 * z), top], 6);
        o.push(add(Tube::new(&line, &vec![r; line.len()], false), 0.12));
        let d = (top - line[line.len() - 3]).unit();
        o.push(add(rod(top - d * 3.2, top - d * 0.4, 1.0), 0.06));
        o.push(add(Cone(top - d * 0.4, top + d * 1.7, r, cfg.pick(0.34, 0.5)), 0.08));
    }
    for (x, y, z, n) in [(-16.0, 9.2, 8.0, 9), (-19.6, 1.0, 3.4, 7), (10.4, 1.8, 3.0, 6), (-12.0, 18.4, 3.6, 7), (19.6, -2.6, 3.0, 6), (3.6, -20.6, 2.2, 6)] {
        o.extend(blades(cfg, at + v(x, y, 0.2), z, n, SEED + n as u64 + (x * x) as u64));
    }
    for (x, y, s) in [(-20.0, 5.4, 1.6), (-15.6, 14.8, 1.9), (19.8, 4.2, 1.5), (-15.8, -9.6, 1.3)] {
        o.push(add(boulder(at + v(x, y, 0.3), v(s, 0.85 * s, 0.75 * s), &mut g, 18), 0.1));
    }
    for (x, y, s) in [(13.4, 1.0, 2.2), (15.4, 2.0, 1.6), (14.2, 3.0, 1.3)] {
        o.extend(mushroom(cfg, at + v(x, y, 0.0), v(0.1, -0.1, 1.0), s));
    }
}

/// Soft ground with shallow puddles.
fn mud(x: f64, y: f64) -> f64 {
    let bumps = 0.45 + 0.16 * (0.5 * x + 0.9 * (0.35 * y).sin()).sin() + 0.12 * (0.65 * y - 0.3 * x).sin() + 0.05 * (1.8 * x + 1.4 * y).sin();
    bumps.max(0.36)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let at = UP * h;
    let mut o = vec![ground(h, r_top, 1.2, mud)];
    body(&mut o, at, cfg);
    mane(&mut o, at, cfg);
    tail(&mut o, at, cfg);
    barrow(&mut o, &Local { c: at + BARROW, r: M3::ID, s: 1.0 }, cfg);
    head(&mut o, at, cfg);
    goblin(&mut o, &Local { c: at + BARROW + v(14.2, 0.0, 0.1), r: rot(0.0, 0.0, -90.0), s: 1.0 }, cfg);
    crow(&mut o, &Local { c: at + v(-8.6, -16.9, 0.2), r: rot(0.0, 0.0, -115.0), s: 0.8 }, cfg);
    sign(&mut o, &Local { c: at + v(8.4, -18.8, 0.0), r: rot(0.0, 5.0, 10.0), s: 1.0 }, cfg);
    marsh(&mut o, at, cfg);
    // the hump is the highest part of the beast
    figure(finish(cfg, DIAM, 0.14, cfg.pick(0.04, 0.09), &o)?, &[("top", HUMP.0[2] + HUMP.1[2])])
}

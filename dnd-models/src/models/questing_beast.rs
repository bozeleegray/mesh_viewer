//! Questing Beast (#2681), Large, 50 mm base: the Beste Glatissant of the Arthurian romances, with a serpent's head and neck, the
//! body of a leopard, the haunches of a lion, the feet of a hart and the noise of a pack of hounds in its belly. The knight who has
//! hunted it for years has fallen asleep, so it holds a hoof to its lips and hushes its own belly, where three hounds push their
//! muzzles against the skin from inside. The knight's pup barks back at them.
//! The beast stands along x with its head at -x, bent round toward its flank on the side of -y; the knight sits before its haunches.
use crate::bases::base_dims;
use crate::geom::{basis, rot, tangents, v, M3, UP, V3};
use crate::kits::common::{frames, mushroom, nearest};
use crate::kits::legends::blades;
use crate::kits::sculpt::{boulder, finish, ground, ramp, spline, step, vine, Union};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Local, Op, Prim, Ring, Tube};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 50.0;
const SEED: u64 = 2681;
/// Middle of the skull over the base top, and where the muzzle points: down at the belly.
const SKULL: V3 = v(-5.0, -7.5, 21.5);
const FORWARD: V3 = v(0.75, -0.25, -0.6);
/// The neck, from the shoulders up, over and down into the back of the skull.
const NECK: [V3; 7] = [
    v(-5.6, 4.0, 14.8),
    v(-10.4, 4.2, 18.6),
    v(-13.6, 2.6, 23.6),
    v(-12.8, -1.2, 27.4),
    v(-9.6, -4.6, 27.2),
    v(-6.8, -6.7, 24.4),
    v(-5.4, -7.4, 22.0),
];
const NECK_R: [f64; 7] = [4.0, 3.2, 2.7, 2.4, 2.2, 2.1, 2.1];
/// The raised foreleg: shoulder, knee, fetlock, and the tip of the hoof before the lips.
const HUSH: [V3; 4] = [v(-6.0, 1.6, 12.4), v(-7.2, -5.2, 13.2), v(-0.9, -9.7, 15.6), v(0.0, -9.6, 19.2)];
/// The stone against which the knight sleeps.
const SLAB: V3 = v(8.4, -4.5, 3.6);
const KNIGHT: V3 = v(11.4, -7.8, 0.0);
const PUP: V3 = v(-9.5, -13.5, 0.0);
/// The tail, from the rump round the knight's side; its tuft lies on the knight's belly.
const TAIL: [V3; 6] = [v(12.0, 4.0, 15.2), v(16.4, 4.2, 15.4), v(19.4, 1.6, 12.4), v(19.2, -3.8, 9.6), v(16.6, -8.0, 7.0), v(13.4, -9.7, 5.0)];
/// Rosettes of the coat on both flanks: x, z, radius.
const ROSETTES: [[f64; 3]; 13] = [
    [-7.0, 15.6, 1.2],
    [-4.4, 17.0, 1.1],
    [-4.2, 13.6, 1.2],
    [-6.4, 11.8, 1.1],
    [-1.4, 16.8, 1.1],
    [1.8, 17.0, 1.1],
    [5.4, 17.6, 1.2],
    [8.4, 17.4, 1.2],
    [7.6, 14.0, 1.3],
    [10.8, 15.0, 1.2],
    [9.8, 11.6, 1.3],
    [6.8, 10.6, 1.1],
    [11.8, 12.0, 0.9],
];

fn skull(at: V3) -> Local {
    Local { c: at + SKULL, r: basis(FORWARD, UP), s: 1.0 }
}

/// Cloven hoof of a hart: `f` the fetlock, `toe` where it points, `side` across it.
fn hoof(o: &mut Vec<Op>, f: V3, toe: V3, side: V3) {
    for s in [-0.6, 0.6] {
        o.push(add(Cone(f + side * (0.45 * s) + toe * 0.15, f + side * s + toe, 1.1, 0.95), 0.1));
    }
}

/// A leopard's trunk, a lion's haunches, the legs of a hart.
fn body(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let ell = |c: V3, r: V3| Box::new(Ellipsoid(at + c, r, M3::ID)) as Box<dyn Prim>;
    let mut parts = vec![
        ell(v(-4.6, 4.0, 14.0), v(4.8, 4.1, 5.0)),
        ell(v(1.5, 4.0, 14.0), v(6.6, 4.1, 4.4)),
        ell(v(8.0, 4.0, 14.4), v(5.0, 4.7, 5.0)),
    ];
    let thin = cfg.r_feature(1.05);
    // three feet on the ground
    let fore = [v(-5.6, 6.3, 12.0), v(-6.2, 6.7, 6.4), v(-6.1, 6.7, 1.9)].map(|q| at + q);
    parts.push(Box::new(Tube::new(&fore, &[2.4, 1.3, thin], true)));
    let mut feet = vec![fore[2]];
    for s in [-1.0, 1.0] {
        let y = |out: f64| 4.0 + out * s;
        parts.push(ell(v(8.6, y(2.7), 12.0), v(3.7, 2.2, 4.6)));
        let hind = [v(8.0, y(2.8), 10.0), v(6.6, y(2.9), 7.8), v(10.8, y(2.9), 5.4), v(9.7, y(2.9), 1.9)].map(|q| at + q);
        parts.push(Box::new(Tube::new(&hind, &[2.7, 2.0, 1.25, thin], true)));
        feet.push(hind[3]);
    }
    let hush = HUSH.map(|q| at + q);
    parts.push(Box::new(Tube::new(&hush[..3], &[2.4, 1.35, thin], true)));
    let hair = Noise3::new(1.1, SEED);
    let deep = cfg.pick(0.1, 0.06);
    let high = cfg.pick(0.26, 0.32);
    let wide = cfg.pick(0.3, 0.36);
    let coat = move |p: V3| {
        let q = p - at;
        let mut spot = 0.0_f64;
        for (i, [x, z, r]) in ROSETTES.iter().enumerate() {
            let (dx, dz) = (q[0] - x, q[2] - z);
            let rim = 1.0 - step(wide, wide + 0.25, (dx.hypot(dz) - r).abs());
            // each ring is broken in three places
            let gap = step(-0.75, -0.35, (3.0 * dz.atan2(dx) + 1.9 * i as f64).cos());
            spot = spot.max(rim * gap);
        }
        // none on the raised foreleg
        spot *= step(-1.6, -0.6, q[1]);
        deep * hair.at(v(0.4 * p[0], p[1], p[2])) * (1.0 - spot) - high * spot
    };
    o.push(add(Displace(Union(parts, 1.5), coat, deep + high), 0.3));
    for f in feet {
        hoof(o, f, v(-1.1, 0.0, -1.6), v(0.0, 1.0, 0.0));
    }
    let toe = hush[3] - hush[2];
    o.push(add(Cone(hush[2], hush[2] + toe * 0.5, thin, thin), 0.15));
    hoof(o, hush[2] + toe * 0.45, toe * 0.5, v(0.8, 0.6, 0.0));
}

/// The hounds in the belly: brow, muzzle, nose and ears push the skin of the flank outward.
fn pack(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    // middle of the brow, turn about z and tilt
    let hounds = [(v(-0.6, 1.4, 14.4), -20.0, -8.0), (v(3.4, 1.2, 11.9), 6.0, 12.0), (v(4.4, 1.4, 15.6), 24.0, -16.0)];
    for (c, turn, tilt) in hounds {
        let b = Local { c: at + c, r: rot(tilt, 0.0, turn), s: 1.0 };
        o.push(add(b.ball(v(0.0, 0.0, 0.0), v(1.6, 1.9, 1.5)), 0.6));
        o.push(add(b.cone(v(0.0, -1.0, -0.2), v(0.0, -3.2, -0.3), 1.05, 0.85), 0.45));
        o.push(add(b.sphere(v(0.0, -3.9, 0.05), 0.52), 0.12));
        // the muzzle is open: this one is barking
        o.push(add(b.cone(v(0.0, -0.8, -1.2), v(0.0, -2.6, -1.75), 0.75, 0.6), 0.25));
        for s in [-1.0, 1.0] {
            o.push(add(b.cone(v(1.1 * s, -0.5, 0.9), v(2.1 * s, 0.1, -0.5), 0.75, 0.6), 0.3));
            o.push(sub(b.sphere(v(0.65 * s, -1.75, 0.95), cfg.pick(0.26, 0.34)), 0.1));
        }
    }
}

/// The serpent's neck: rows of scales that fade into the coat at the shoulders.
fn neck(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let line = spline(&NECK.map(|q| at + q), 6);
    let radii = ramp(&NECK_R, line.len());
    let (dirs, side, up) = frames(&line);
    let mut along = vec![0.0];
    for w in line.windows(2) {
        along.push(along[along.len() - 1] + (w[1] - w[0]).len());
    }
    let tube = Tube::new(&line, &radii, true);
    let high = cfg.pick(0.24, 0.28);
    let rows = cfg.choose(7.0, 5.0);
    let scales = move |p: V3| {
        let (i, _) = nearest(&line, p);
        let q = p - line[i];
        let s = (along[i] + q.dot(dirs[i])) * winding(rows);
        let a = q.dot(up[i]).atan2(q.dot(side[i])) * rows;
        // lozenges: two families of grooves that wind round the neck in opposite directions
        let groove = (0.5 * (a + s)).sin().abs().min((0.5 * (a - s)).sin().abs());
        high * (1.0 - step(0.0, 0.45, groove)) * step(4.0, 9.0, along[i])
    };
    o.push(add(Displace(tube, scales, high), 1.0));
}

/// Winding of the scales in radians per mm, so that a lozenge is a little longer than wide.
fn winding(rows: f64) -> f64 {
    rows / 2.9
}

/// The serpent's head with worried brows, slit pupils and a forked tongue. x to its left, y up, z forward.
fn head(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let l = skull(at);
    let line = |q: &[V3], r: &[f64]| vine(&q.iter().map(|q| l.p(*q)).collect::<Vec<_>>(), r);
    o.push(add(l.ball(V3::default(), v(2.8, 2.1, 3.0)), 0.5));
    o.push(add(l.cone(v(0.0, -0.2, 1.0), v(0.0, -0.5, 4.8), 1.95, 1.35), 0.6));
    o.push(add(l.ball(v(0.0, -0.45, 5.0), v(1.7, 1.15, 1.3)), 0.3));
    let w = cfg.pick(0.2, 0.28);
    for s in [-1.0, 1.0] {
        // jowls
        o.push(add(l.ball(v(1.9 * s, -0.6, -0.7), v(1.35, 1.2, 1.9)), 0.4));
        // the corner of the mouth is drawn down
        o.push(sub(line(&[v(0.6 * s, -0.8, 6.3), v(1.6 * s, -0.8, 5.2), v(2.0 * s, -0.8, 3.0), v(2.8 * s, -1.5, 1.2)], &[w]), 0.04));
        o.push(sub(l.sphere(v(0.7 * s, 0.25, 5.95), cfg.pick(0.28, 0.36)), 0.05));
        let eye = v(1.65 * s, 1.0, 2.0);
        o.push(add(l.sphere(eye, 1.05), 0.08));
        let look = eye + v(0.62 * s, 0.2, 0.75) * 1.05;
        o.push(sub(l.cone(look + v(0.0, 0.42, 0.0), look - v(0.0, 0.42, 0.0), cfg.pick(0.22, 0.3), cfg.pick(0.22, 0.3)), 0.03));
        // brow, high in the middle
        o.push(add(line(&[eye + v(-0.75 * s, 1.15, 0.55), eye + v(0.1 * s, 0.98, 0.3), eye + v(0.8 * s, 0.45, -0.3)], &[0.4, 0.48, 0.38]), 0.08));
    }
    // the tongue comes out past the hoof
    let t = cfg.pick(0.5, 0.6);
    o.push(add(line(&[v(-0.7, -0.8, 5.2), v(-1.5, -0.8, 6.6), v(-2.5, -0.4, 7.5)], &[t]), 0.1));
    for q in [v(-3.2, 0.7, 8.0), v(-3.9, -0.7, 7.9)] {
        o.push(add(l.cone(v(-2.4, -0.4, 7.4), q, t, cfg.pick(0.38, 0.5)), 0.08));
    }
}

/// A lion's tail, laid over the sleeping knight like a blanket.
fn tail(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let q = TAIL.map(|q| at + q);
    o.push(add(vine(&q, &[1.5, 1.1, 0.95, 0.9, 0.9, 1.0]), 0.4));
    let tip = cfg.pick(0.4, 0.5);
    for (x, y, z) in [(-3.8, -1.0, -0.3), (-4.4, -0.5, 0.5), (-3.6, -0.9, -1.3), (-4.6, -0.9, -0.7)] {
        let end = q[5] + v(x, y, z);
        o.push(add(Cone(q[5], q[5].lerp(end, 0.55), 1.1, 1.0), 0.2));
        o.push(add(Cone(q[5].lerp(end, 0.55), end, 1.0, tip), 0.2));
    }
}

/// The stone with the knight's tally of the years of the hunt.
fn slab(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let b = Local { c: at + SLAB, r: rot(-7.0, 1.5, 0.0), s: 1.0 };
    let half = v(5.8, 1.2, 4.6);
    let rough = Noise3::new(2.2, SEED + 2);
    let deep = 0.16;
    o.push(add(Displace(b.cuboid(V3::default(), half, 0.7, M3::ID), move |p| deep * rough.at(p), deep), 0.15));
    let w = cfg.pick(0.22, 0.3);
    let mark = |x0: f64, z0: f64, x1: f64, z1: f64| sub(b.cone(v(x0, -half[1], z0), v(x1, -half[1], z1), w, w), 0.03);
    // two rows of five, the fifth across the four
    for z in [2.6, 0.2] {
        for i in 0..4 {
            let x = 0.85 * f64::from(i) - 5.0;
            o.push(mark(x, z - 0.8, x + 0.1, z + 0.8));
        }
        o.push(mark(-5.3, z - 0.6, -2.1, z + 0.6));
    }
    o.push(mark(-5.0, -2.8, -4.9, -1.5));
}

/// The knight, asleep against the stone. b: under the seat, facing -y.
fn knight(o: &mut Vec<Op>, b: &Local, cfg: &Cfg) {
    let tube = |q: [V3; 3], r: [f64; 3]| Tube::new(&q.map(|q| b.p(q)), &r, true);
    o.push(add(b.ball(v(0.0, 0.2, 2.0), v(2.6, 2.2, 1.9)), 0.3));
    // breastplate with its ridge, belt, gorget
    o.push(add(b.cone(v(0.0, 0.3, 3.0), v(0.0, 0.9, 6.9), 2.3, 2.2), 0.3));
    o.push(add(b.cone(v(0.0, -1.85, 3.8), v(0.0, -1.2, 6.6), 0.55, 0.45), 0.4));
    o.push(add(Ring(b.p(v(0.0, 0.25, 2.9)), b.r * v(0.0, 0.15, 1.0).unit(), 2.25, 0.4), 0.08));
    o.push(add(b.cone(v(0.0, 0.8, 8.0), v(0.1, 0.6, 9.4), 1.7, 1.5), 0.2));
    // one leg stretched out, one bent
    let long = [v(1.3, -0.4, 1.8), v(2.1, -4.4, 1.7), v(2.5, -8.0, 1.35)];
    let bent = [v(-1.3, -0.4, 1.9), v(-2.0, -4.2, 4.9), v(-2.3, -6.3, 1.6)];
    for leg in [long, bent] {
        o.push(add(tube(leg, [1.4, 1.15, 0.95]), 0.25));
        o.push(add(b.sphere(leg[1] + v(0.0, -0.25, 0.25), 1.3), 0.08));
    }
    o.push(add(b.cone(v(2.5, -8.1, 1.4), v(3.0, -8.4, 3.1), 1.0, 0.75), 0.12));
    o.push(add(b.cone(v(-2.3, -6.4, 1.1), v(-2.5, -8.3, 0.9), 1.0, 0.75), 0.12));
    // one hand in the lap, the other still on the leash
    let lap = v(0.9, -2.6, 3.5);
    let leash = v(-4.4, -2.7, 1.5);
    o.push(add(tube([v(2.5, 0.8, 7.0), v(4.0, -0.3, 4.4), lap], [1.15, 1.0, 0.8]), 0.2));
    o.push(add(tube([v(-2.5, 0.8, 7.0), v(-4.3, 0.2, 4.3), leash], [1.15, 1.0, 0.8]), 0.2));
    for q in [lap, leash] {
        o.push(add(b.sphere(q, 1.0), 0.1));
    }
    for s in [-1.0, 1.0] {
        o.push(add(b.ball(v(2.8 * s, 0.8, 7.3), v(1.55, 1.7, 1.35)), 0.08));
        o.push(add(Ring(b.p(v(2.95 * s, 0.75, 6.8)), b.r * v(0.45 * s, 0.0, 1.0).unit(), 1.4, 0.32), 0.06));
    }
    // the head has sunk onto the shoulder
    let f = Local { c: b.p(v(0.5, 0.2, 10.9)), r: b.r * rot(12.0, 20.0, 12.0), s: 1.0 };
    o.push(add(f.sphere(V3::default(), 2.25), 0.2));
    o.push(add(f.ball(v(0.0, 0.75, 0.35), v(2.6, 2.3, 2.6)), 0.05));
    // visor pushed up, with its slit
    o.push(add(f.ell(v(0.0, -0.75, 2.5), v(2.3, 1.7, 0.75), rot(-24.0, 0.0, 0.0)), 0.06));
    let w = cfg.pick(0.2, 0.28);
    o.push(sub(f.cone(v(-1.2, -1.75, 3.45), v(1.2, -1.75, 3.45), w, w), 0.03));
    // limp plume
    o.push(add(vine(&[v(0.0, 0.9, 2.6), v(-0.3, 1.9, 3.9), v(-1.0, 3.3, 3.4), v(-1.4, 3.6, 1.4)].map(|q| f.p(q)), &[0.7, 0.95, 1.0, cfg.pick(0.45, 0.55)]), 0.12));
    o.push(add(f.sphere(v(0.0, -2.45, -0.1), 0.65), 0.12));
    for s in [-1.0, 1.0] {
        // closed lids and bushy brows
        let lid = [v(0.45 * s, -2.12, 0.55), v(0.9 * s, -2.05, 0.3), v(1.35 * s, -1.75, 0.5)].map(|q| f.p(q));
        o.push(sub(vine(&lid, &[w]), 0.03));
        o.push(add(f.cone(v(0.4 * s, -2.05, 1.05), v(1.4 * s, -1.7, 1.05), 0.36, 0.32), 0.06));
        // moustache
        o.push(add(f.cone(v(0.25 * s, -2.35, -0.8), v(1.8 * s, -2.15, -1.6), 0.6, 0.42), 0.08));
    }
    // the beard has grown long on this quest
    for (x, z) in [(-0.8, -4.3), (0.0, -5.2), (0.8, -4.5)] {
        o.push(add(f.cone(v(0.8 * x, -1.6, -1.5), v(x, -1.9, z), 0.95, cfg.pick(0.45, 0.55)), 0.18));
    }
}

/// The pup that barks back, on its haunches. b: under it, facing -y.
fn pup(o: &mut Vec<Op>, b: &Local, cfg: &Cfg) {
    o.push(add(b.ball(v(0.0, 1.2, 2.0), v(1.9, 1.9, 1.8)), 0.2));
    o.push(add(b.cone(v(0.0, 0.9, 2.4), v(0.0, -0.6, 4.7), 1.6, 1.3), 0.4));
    for s in [-1.0, 1.0] {
        o.push(add(b.ball(v(1.5 * s, 0.7, 1.6), v(0.8, 1.5, 1.2)), 0.15));
        o.push(add(b.cone(v(1.6 * s, 0.4, 0.8), v(1.6 * s, -0.7, 0.8), 0.7, 0.65), 0.1));
        o.push(add(b.cone(v(0.75 * s, -1.0, 3.8), v(0.85 * s, -1.6, 0.9), 0.75, 0.65), 0.2));
        o.push(add(b.ball(v(0.85 * s, -1.95, 0.8), v(0.7, 0.95, 0.6)), 0.1));
    }
    o.push(add(vine(&[v(0.0, 2.6, 1.6), v(0.3, 3.9, 2.6), v(0.9, 4.2, 4.6)].map(|q| b.p(q)), &[0.75, 0.62, cfg.pick(0.45, 0.55)]), 0.15));
    o.push(add(Ring(b.p(v(0.0, -0.65, 5.1)), b.r * v(0.0, -0.4, 0.9).unit(), 1.25, 0.42), 0.05));
    let f = Local { c: b.p(v(0.0, -1.0, 6.7)), r: b.r * rot(-24.0, 0.0, 0.0), s: 1.0 };
    o.push(add(f.sphere(V3::default(), 1.7), 0.2));
    o.push(add(f.cone(v(0.0, -0.9, 0.0), v(0.0, -2.8, -0.1), 1.05, 0.8), 0.2));
    o.push(add(f.sphere(v(0.0, -3.5, 0.2), 0.5), 0.05));
    o.push(add(f.cone(v(0.0, -0.7, -1.0), v(0.0, -2.2, -1.9), 0.75, 0.55), 0.12));
    for s in [-1.0, 1.0] {
        let eye = v(0.75 * s, -1.4, 0.65);
        o.push(add(f.sphere(eye, 0.5), 0.05));
        o.push(sub(f.sphere(eye + v(0.08 * s, -0.42, 0.1), cfg.pick(0.24, 0.31)), 0.03));
        // the ears fly up with every bark
        o.push(add(vine(&[v(1.2 * s, 0.2, 0.9), v(2.3 * s, 0.6, 1.4), v(3.0 * s, 0.9, 0.7)].map(|q| f.p(q)), &[0.7, 0.8, 0.55]), 0.12));
    }
}

/// Grass, stones and toadstools behind the beast, and the trail: hoofprints that run round in a circle.
fn meadow(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let mut g = Rng::new(SEED + 5);
    let tufts = [(-19.4, 5.0, 3.6, 7), (-13.0, 14.4, 4.2, 8), (0.6, 16.4, 4.4, 8), (13.0, 13.6, 3.8, 8), (20.0, 6.4, 3.0, 7), (3.4, -6.6, 2.4, 6)];
    for (i, (x, y, z, n)) in tufts.into_iter().enumerate() {
        o.extend(blades(cfg, at + v(x, y, 0.2), z, n, SEED + 10 + i as u64));
    }
    for (x, y, s) in [(-15.4, 10.6, 1.8), (7.4, 16.2, 1.7), (9.8, 17.6, 1.1), (18.4, 9.8, 1.4), (-17.6, 0.6, 1.2)] {
        o.push(add(boulder(at + v(x, y, 0.3), v(s, 0.85 * s, 0.75 * s), &mut g, 18), 0.1));
    }
    for (x, y, s) in [(-5.4, 16.6, 2.0), (-7.4, 17.8, 1.4), (2.0, -2.2, 1.6)] {
        o.extend(mushroom(cfg, at + v(x, y, 0.0), v(0.1, -0.1, 1.0), s));
    }
    for i in 0..17 {
        let a = (-172.0 + 10.5 * f64::from(i)).to_radians();
        let out = v(a.cos(), a.sin(), 0.0);
        let c = at + out * (20.6 + if i % 2 == 0 { 0.8 } else { -0.8 }) + UP * 0.55;
        // not under the outstretched foot
        if (c - at - KNIGHT - v(2.0, -8.4, 0.55)).len() < 3.4 {
            continue;
        }
        let m = rot(0.0, 0.0, a.to_degrees());
        for s in [-1.0, 1.0] {
            o.push(sub(Ellipsoid(c + out * (0.42 * s), v(0.36, 0.95, 0.6), m), 0.05));
        }
    }
}

/// The leash: slack on the grass between the pup's collar and the knight's hand.
fn leash(o: &mut Vec<Op>, at: V3, hand: V3, collar: V3, cfg: &Cfg) {
    let run = [collar, v(-7.4, -16.4, 2.6), v(-4.6, -17.2, 0.75), v(-1.2, -14.6, 0.7), v(1.4, -12.0, 0.7), v(4.2, -12.6, 0.75)];
    let mut line: Vec<V3> = run.iter().enumerate().map(|(i, q)| if i == 0 { *q } else { at + *q }).collect();
    line.push(hand);
    o.push(add(vine(&line, &[cfg.pick(0.46, 0.55)]), 0.08));
}

/// Uneven grass.
fn turf(x: f64, y: f64) -> f64 {
    0.55 + 0.12 * (0.6 * x + 0.8 * (0.45 * y).sin()).sin() + 0.08 * (0.7 * y - 0.35 * x).sin()
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let (_, h, r_top) = base_dims(DIAM);
    let at = UP * h;
    let mut o = vec![ground(h, r_top, 1.2, turf)];
    body(&mut o, at, cfg);
    neck(&mut o, at, cfg);
    pack(&mut o, at, cfg);
    head(&mut o, at, cfg);
    slab(&mut o, at, cfg);
    let sleeper = Local { c: at + KNIGHT, r: M3::ID, s: 1.0 };
    knight(&mut o, &sleeper, cfg);
    tail(&mut o, at, cfg);
    let hound = Local { c: at + PUP, r: rot(0.0, 0.0, 138.0), s: 1.0 };
    pup(&mut o, &hound, cfg);
    leash(&mut o, at, sleeper.p(v(-4.4, -2.7, 1.5)), hound.p(v(-1.2, -0.6, 5.0)), cfg);
    meadow(&mut o, at, cfg);
    o
}

/// Top of the neck's arch above the base top.
fn top() -> f64 {
    let line = spline(&NECK, 6);
    let radii = ramp(&NECK_R, line.len());
    // the surface lies above the line by the radius over the slope
    let dirs = tangents(&line);
    line.iter().zip(&radii).zip(&dirs).map(|((q, r), d)| q[2] + r * (1.0 - d[2] * d[2]).sqrt()).fold(0.0, f64::max)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(finish(cfg, DIAM, 0.14, cfg.pick(0.04, 0.09), &parts(cfg))?, &[("top", top())])
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(super::DIAM, super::parts);
    }
}

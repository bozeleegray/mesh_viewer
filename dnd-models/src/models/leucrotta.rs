//! Leucrotta (#2592), Large, 50 mm base: the leucrocotta of Pliny, a stag's body with a lion's tail, a badger's head and a
//! ridge of bone for teeth, which calls travellers to it in a human voice. This one has found a traveller who is hard of
//! hearing: it bawls into the ear trumpet, and the traveller smiles with both eyes shut.
//! The beast faces -y and swings its head toward +x, where the traveller sits on a milestone.
use crate::bases::base_dims;
use crate::geom::{basis, rot, tangents, v, M3, UP, V3};
use crate::kits::common::mushroom;
use crate::kits::legends::blades;
use crate::kits::sculpt::{boulder, finish, ground, ramp, spline, vine, Union};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Local, Op, Prim, Ring, Tube};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 50.0;
const SEED: u64 = 2592;
/// Middle of the skull over the base top, and where the muzzle points.
const SKULL: V3 = v(-2.6, -8.0, 14.2);
const FORWARD: V3 = v(0.86, -0.5, -0.06);
/// The neck, from the chest into the back of the skull.
const NECK: [V3; 4] = [v(-7.0, 0.5, 14.5), v(-6.6, -3.6, 16.2), v(-5.0, -6.4, 15.6), v(-3.2, -7.7, 14.3)];
const NECK_R: [f64; 4] = [4.0, 3.0, 2.6, 2.7];
/// Chest, barrel and hindquarters.
const CHEST: (V3, V3) = (v(-7.0, 1.4, 13.4), v(5.0, 4.8, 5.6));
const BARREL: (V3, V3) = (v(-6.6, 6.8, 13.0), v(4.3, 6.8, 4.6));
const HAUNCH: (V3, V3) = (v(-6.2, 12.2, 13.2), v(4.6, 5.2, 5.2));
/// Where the traveller sits, on the ground.
const SEAT: V3 = v(12.4, -8.6, 0.0);
/// Top of the straw hat over the base top.
const HAT_TOP: f64 = 19.7;

/// A stag's trunk and legs, a lion's neck and tail.
fn body(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let ell = |(c, r): (V3, V3)| Box::new(Ellipsoid(at + c, r, M3::ID)) as Box<dyn Prim>;
    let neck = spline(&NECK.map(|q| at + q), 6);
    let mut parts = vec![ell(CHEST), ell(BARREL), ell(HAUNCH), Box::new(Tube::new(&neck, &ramp(&NECK_R, neck.len()), true))];
    let thin = cfg.r_feature(1.15);
    let mut feet = Vec::new();
    for s in [-1.0, 1.0] {
        // the forelegs are braced wide, so that it can shout the louder
        let fore = [v(-7.0 + 2.8 * s, 1.0, 11.6), v(-7.0 + 3.7 * s, 0.6, 6.2), v(-7.0 + 4.1 * s, -0.6, 1.9)];
        parts.push(Box::new(Tube::new(&fore.map(|q| at + q), &[2.6, 1.35, thin], true)));
        let x = -6.2 + 3.2 * s;
        let hind = [v(x, 12.0, 12.0), v(x + 0.6 * s, 10.0, 8.4), v(x + 0.7 * s, 15.2, 5.6), v(x + 0.7 * s, 13.8, 1.9)];
        parts.push(Box::new(Tube::new(&hind.map(|q| at + q), &[2.9, 1.8, 1.25, thin], true)));
        feet.push(at + fore[2]);
        feet.push(at + hind[3]);
    }
    let hair = Noise3::new(1.1, SEED);
    let deep = cfg.pick(0.13, 0.07);
    let coat = move |p: V3| deep * hair.at(v(p[0], 0.4 * p[1], p[2]));
    o.push(add(Displace(Union(parts, 1.5), coat, deep), 0.3));
    for f in feet {
        // cloven hoof
        for x in [-0.7, 0.7] {
            o.push(add(Cone(f + v(0.5 * x, 0.0, -0.3), f + v(x, -1.3, -1.6), 1.05, 0.95), 0.1));
        }
    }
    // the tail swings out behind, with a tuft
    let line = [v(-6.2, 16.6, 15.0), v(-5.0, 20.2, 14.6), v(-1.4, 20.6, 11.4), v(1.0, 18.8, 9.4)].map(|q| at + q);
    o.push(add(vine(&line, &[1.4, 1.0, cfg.r_feature(0.9), 1.0]), 0.4));
    let end = line[3];
    o.push(add(Ellipsoid(end + v(0.7, -0.6, -0.5), v(1.9, 1.5, 1.4), rot(0.0, 25.0, -40.0)), 0.3));
    for (x, y, z) in [(2.8, -1.8, -1.0), (2.2, -2.2, -2.2), (2.9, -0.6, -2.0)] {
        o.push(add(Cone(end + v(0.5, -0.4, -0.4), end + v(x, y, z), 0.9, cfg.pick(0.32, 0.48)), 0.2));
    }
}

/// Ruff round the neck and a short mane down the back.
fn mane(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let mut g = Rng::new(SEED + 1);
    let tip = cfg.pick(0.32, 0.5);
    let line = spline(&NECK.map(|q| at + q), 6);
    let (dirs, radii) = (tangents(&line), ramp(&NECK_R, line.len()));
    for i in (2..13).step_by(cfg.choose(2, 3)) {
        let (c, d, r) = (line[i], dirs[i], radii[i]);
        let side = d.cross(UP).unit();
        let top = side.cross(d).unit();
        for k in 0..cfg.choose(9, 7) {
            // locks all round, lying back toward the shoulders
            let a = std::f64::consts::TAU * k as f64 / cfg.choose(9, 7) as f64 + 0.35 * i as f64;
            let w = side * a.cos() + top * a.sin();
            let len = g.uniform(1.8, 2.8);
            let root = c + w * (0.75 * r);
            let end = c + w * (r + 0.55) - d * len - UP * 0.4;
            o.push(add(Cone(root, end, 0.8, tip), 0.2));
        }
    }
    let ridge = [v(-6.9, 0.0, 18.6), v(-7.0, 2.6, 18.6), v(-6.7, 6.4, 17.4), v(-6.4, 10.0, 17.7), v(-6.2, 13.4, 18.0)];
    let line = spline(&ridge.map(|q| at + q), 4);
    for (p, d) in line.iter().zip(tangents(&line)) {
        let root = *p - UP * 0.5;
        let to = (UP + d * g.uniform(0.7, 1.3)).unit();
        o.push(add(Cone(root, root + to * g.uniform(1.4, 2.1), 0.75, tip), 0.2));
    }
}

/// The badger's head, its mouth open from ear to ear on ridges of bone. x to its left, y up, z forward.
fn head(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let l = Local { c: at + SKULL, r: basis(FORWARD, UP), s: 1.0 };
    let line = |q: &[V3], r: &[f64]| vine(&q.iter().map(|q| l.p(*q)).collect::<Vec<_>>(), r);
    let tip = cfg.pick(0.35, 0.5);
    // broad skull and tapering muzzle
    o.push(add(l.ball(V3::default(), v(3.4, 3.2, 3.2)), 0.5));
    o.push(add(l.cone(v(0.0, 0.2, 1.5), v(0.0, 0.2, 6.6), 2.3, 1.1), 0.6));
    o.push(add(l.ball(v(0.0, 0.45, 7.3), v(1.05, 0.9, 0.85)), 0.1));
    for s in [-1.0, 1.0] {
        o.push(sub(l.sphere(v(0.5 * s, 0.6, 8.1), cfg.pick(0.28, 0.36)), 0.05));
    }
    // the mouth: cut back to the ears, then the lower jaw dropped wide
    o.push(sub(l.ball(v(0.0, -2.0, 4.4), v(3.6, 1.2, 4.4)), 0.15));
    o.push(add(l.cone(v(0.0, -1.9, 0.2), v(0.0, -4.4, 5.0), 1.7, 0.9), 0.5));
    o.push(add(l.ball(v(0.0, -2.0, 0.0), v(2.2, 1.8, 2.0)), 0.5));
    // one ridge of bone above and one below, notched
    let upper = [v(-2.2, -0.75, 1.2), v(-1.6, -0.9, 4.4), v(-0.75, -0.9, 6.2), v(0.0, -0.85, 6.7), v(0.75, -0.9, 6.2), v(1.6, -0.9, 4.4), v(2.2, -0.75, 1.2)];
    let lower = [v(-2.0, -1.6, 0.8), v(-1.3, -2.8, 3.4), v(-0.7, -3.55, 4.9), v(0.0, -3.7, 5.4), v(0.7, -3.55, 4.9), v(1.3, -2.8, 3.4), v(2.0, -1.6, 0.8)];
    let ridge = cfg.pick(0.48, 0.58);
    o.push(add(line(&upper, &[ridge]), 0.1));
    o.push(add(line(&lower, &[ridge]), 0.1));
    for s in [-1.0, 1.0] {
        for q in [v(1.75 * s, -1.25, 3.6), v(1.15 * s, -1.3, 5.3)] {
            o.push(sub(l.cone(q - v(0.9 * s, 0.0, 0.0), q + v(0.9 * s, 0.0, 0.0), 0.2, 0.2), 0.03));
        }
    }
    // tongue
    o.push(add(line(&[v(0.0, -2.0, 0.6), v(0.0, -2.7, 2.9), v(0.0, -2.75, 4.3), v(0.0, -2.2, 5.0)], &[0.9, 0.85, 0.7, cfg.pick(0.45, 0.55)]), 0.2));
    for s in [-1.0, 1.0] {
        // the badger's stripes stand out from nose to ear
        let stripe = [v(0.7 * s, 1.3, 5.6), v(1.35 * s, 1.75, 3.0), v(2.05 * s, 2.4, 0.6), v(2.55 * s, 2.4, -1.4)];
        o.push(add(line(&stripe, &[0.35, 0.55, 0.65, 0.55]), 0.05));
        // small eyes, wide with effort, under raised brows
        let eye = v(1.95 * s, 0.9, 2.6);
        let look = v(0.65 * s, 0.1, 0.75).unit();
        o.push(add(l.sphere(eye, 0.85), 0.08));
        o.push(sub(l.sphere(eye + look * 0.9, cfg.pick(0.3, 0.38)), 0.03));
        o.push(add(line(&[eye + v(-0.5 * s, 0.9, 0.7), eye + v(0.35 * s, 1.15, 0.0), eye + v(0.7 * s, 0.6, -0.8)], &[0.35, 0.45, 0.35]), 0.1));
        // round ears
        let ear = v(2.7 * s, 2.7, -1.2);
        o.push(add(l.ell(ear, v(1.25, 1.25, 0.7), rot(0.0, 20.0 * s, 0.0)), 0.3));
        o.push(sub(l.ball(ear + v(0.2 * s, 0.15, 0.7), v(0.6, 0.6, 0.35)), 0.08));
        // tufts of the cheeks
        for (y, z) in [(0.2, -0.6), (-0.9, -0.9), (-2.0, -1.0)] {
            o.push(add(l.cone(v(2.4 * s, y, z), v(4.4 * s, y - 0.4, z - 1.3), 0.8, tip), 0.2));
        }
    }
}

/// The traveller. b: on the ground under the milestone, facing -y, the trumpet in the ear toward -x.
fn traveller(o: &mut Vec<Op>, b: &Local, cfg: &Cfg) {
    let tube = |q: [V3; 3], r: [f64; 3]| Tube::new(&q.map(|q| b.p(q)), &r, true);
    // milestone with a rounded top and two grooves
    o.push(add(b.cuboid(v(0.0, 0.9, 2.6), v(3.3, 2.2, 3.0), 0.7, M3::ID), 0.1));
    for z in [2.2, 3.4] {
        o.push(sub(b.cone(v(1.0, -1.35, z), v(2.6, -1.35, z), 0.3, 0.3), 0.04));
    }
    // skirt from the lap to the ground, and the shoes under its hem
    o.push(add(b.cone(v(0.0, -0.2, 6.4), v(0.0, -3.0, 6.4), 2.3, 2.0), 0.3));
    o.push(add(b.cone(v(0.0, -3.0, 6.2), v(0.0, -3.3, 0.9), 2.1, 2.7), 0.8));
    for s in [-1.0, 1.0] {
        o.push(add(b.ball(v(1.3 * s, -5.6, 0.7), v(0.95, 1.6, 0.8)), 0.2));
        // folds of the skirt
        o.push(sub(b.cone(v(0.9 * s, -5.4, 5.4), v(1.4 * s, -6.05, 2.2), 0.2, 0.45), 0.2));
    }
    // body, shawl and neck
    o.push(add(b.cone(v(0.0, 0.0, 6.4), v(0.0, -0.3, 11.2), 2.3, 1.9), 0.4));
    o.push(add(b.cone(v(0.0, -0.3, 10.2), v(0.0, -0.4, 12.4), 2.7, 1.1), 0.3));
    o.push(add(b.sphere(v(0.0, -2.2, 10.3), 0.6), 0.05));
    // head with a happy face: both eyes shut, a small smile
    let c = v(0.0, -0.7, 14.4);
    o.push(add(b.ball(c, v(2.3, 2.2, 2.35)), 0.2));
    o.push(add(b.cone(v(0.0, -2.7, 14.3), v(0.0, -3.4, 13.9), 0.6, 0.55), 0.15));
    let w = cfg.pick(0.18, 0.24);
    for s in [-1.0, 1.0] {
        let lid = [v(0.45 * s, -2.8, 14.85), v(0.95 * s, -2.6, 15.25), v(1.45 * s, -2.45, 14.85)];
        o.push(sub(tube(lid, [w, w, w]), 0.04));
    }
    o.push(sub(tube([v(-0.9, -2.48, 13.35), v(0.0, -2.48, 12.95), v(0.9, -2.48, 13.35)], [w, w, w]), 0.04));
    // wide straw hat, tipped back
    let turn = rot(-12.0, 0.0, 0.0);
    o.push(add(b.ell(v(0.0, -0.2, 16.4), v(3.9, 3.9, 0.65), turn), 0.15));
    o.push(add(b.cone(v(0.0, -0.1, 16.4), v(0.0, 0.3, 18.2), 2.1, 1.5), 0.25));
    o.push(add(Ring(b.p(v(0.0, 0.0, 17.05)), b.r * v(0.0, -0.21, 0.98).unit(), 1.9, 0.35), 0.08));
    // bun at the back
    o.push(add(b.sphere(v(0.0, 1.7, 13.7), 1.25), 0.3));
    // ear trumpet: narrow end in the ear, bell toward the beast
    let (ear, bell) = (v(-2.0, -0.7, 14.3), v(-6.3, -1.65, 13.15));
    let wide = cfg.pick(2.3, 2.5);
    o.push(add(b.cone(ear, bell, cfg.r_feature(0.55), wide), 0.15));
    let inner = ear.lerp(bell, 0.45);
    let out = bell + (bell - ear).unit() * 2.6;
    o.push(sub(b.cone(inner, out, 0.3, wide + cfg.pick(0.55, 0.35)), 0.05));
    // one hand holds the trumpet, the other rests on a stick
    let fist = ear.lerp(bell, 0.4) - v(0.0, 0.0, 1.0);
    o.push(add(tube([v(-1.8, -0.3, 10.8), v(-3.6, -1.4, 9.8), fist], [1.1, 0.95, 0.8]), 0.2));
    o.push(add(b.sphere(fist, 0.95), 0.1));
    let hand = v(3.9, -3.6, 8.9);
    o.push(add(tube([v(1.8, -0.3, 10.8), v(3.6, -0.9, 8.9), hand], [1.1, 0.95, 0.8]), 0.2));
    o.push(add(b.sphere(hand, 0.95), 0.1));
    let stick = cfg.r_feature(0.55);
    o.push(add(b.cone(v(4.4, -4.8, -0.4), hand, stick, stick), 0.1));
    o.push(add(tube([hand, hand + v(0.0, -0.2, 1.4), hand + v(-0.9, -0.2, 1.7)], [stick, stick, stick]), 0.08));
}

/// A hare that holds its ears shut. b: under it, it faces -y.
fn hare(o: &mut Vec<Op>, b: &Local, cfg: &Cfg) {
    o.push(add(b.ball(v(0.0, 0.6, 2.0), v(2.1, 2.4, 2.3)), 0.2));
    o.push(add(b.sphere(v(0.0, 3.0, 2.0), 0.95), 0.15));
    let c = v(0.0, -0.8, 4.9);
    o.push(add(b.ball(c, v(1.75, 1.7, 1.6)), 0.4));
    for s in [-1.0, 1.0] {
        o.push(add(b.ball(v(1.5 * s, -0.7, 0.55), v(0.8, 1.8, 0.65)), 0.2));
        // eyes screwed shut
        let w = cfg.pick(0.15, 0.22);
        o.push(sub(b.cone(v(0.35 * s, -2.45, 5.2), v(1.1 * s, -2.15, 5.45), w, w), 0.03));
        // the ear folded down over the side of the head, a paw pressing on it
        let ear = [v(0.7 * s, -0.4, 6.2), v(1.9 * s, -0.2, 6.0), v(2.3 * s, 0.1, 4.4), v(2.1 * s, 0.6, 2.9)];
        o.push(add(vine(&ear.map(|q| b.p(q)), &[0.65, 0.85, 0.85, cfg.pick(0.45, 0.55)]), 0.15));
        let paw = [v(1.3 * s, -1.0, 2.6), v(2.4 * s, -1.0, 3.3), v(2.25 * s, -0.4, 4.5)];
        o.push(add(Tube::new(&paw.map(|q| b.p(q)), &[0.75, 0.65, 0.7], true), 0.15));
    }
    o.push(add(b.sphere(v(0.0, -2.45, 4.55), 0.45), 0.08));
}

/// What earlier callers left, the traveller's bag, grass, stones and toadstools.
fn wayside(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let mut g = Rng::new(SEED + 5);
    // the skull of one who heard it well
    let s = Local { c: at + v(1.6, -18.6, 0.0), r: rot(0.0, 8.0, 20.0), s: 1.0 };
    o.push(add(s.ball(v(0.0, 0.0, 1.6), v(1.9, 2.0, 1.75)), 0.15));
    o.push(add(s.cuboid(v(0.0, -1.3, 0.55), v(1.15, 0.9, 0.7), 0.25, M3::ID), 0.3));
    for x in [-0.75, 0.75] {
        o.push(sub(s.sphere(v(x, -2.0, 1.65), cfg.pick(0.5, 0.56)), 0.05));
    }
    // and one boot
    let b = Local { c: at + v(-8.0, -17.6, 0.0), r: rot(0.0, 0.0, -35.0), s: 1.0 };
    o.push(add(b.cone(v(0.0, 0.6, 0.8), v(0.0, 0.9, 4.4), 1.25, 1.45), 0.15));
    o.push(add(b.ball(v(0.0, -0.7, 0.75), v(1.35, 2.2, 1.05)), 0.4));
    o.push(sub(b.sphere(v(0.0, 0.95, 5.2), 0.95), 0.1));
    o.push(add(Ring(b.p(v(0.0, 0.88, 4.2)), b.r * v(0.0, 0.08, 1.0).unit(), 1.45, 0.35), 0.08));
    // the traveller's bag with flap and strap
    let c = Local { c: at + v(18.2, -10.4, 0.0), r: rot(0.0, 0.0, 25.0), s: 1.0 };
    o.push(add(c.ball(v(0.0, 0.0, 1.8), v(2.4, 1.6, 2.0)), 0.15));
    o.push(add(c.cuboid(v(0.0, -1.35, 2.5), v(1.9, 0.45, 1.1), 0.3, M3::ID), 0.1));
    o.push(add(c.sphere(v(0.0, -1.85, 1.6), 0.45), 0.05));
    o.push(add(vine(&[v(-2.0, 0.0, 2.6), v(-1.2, 0.0, 4.8), v(1.2, 0.0, 4.8), v(2.0, 0.0, 2.6)].map(|q| c.p(q)), &[cfg.r_feature(0.45)]), 0.15));
    for (x, y, z, n) in [(-19.4, 4.0, 3.4, 7), (-16.4, 13.4, 4.0, 8), (19.0, 3.0, 3.6, 7), (9.6, 14.6, 4.2, 8), (13.6, 10.0, 2.8, 6), (-5.0, -21.0, 2.2, 6)] {
        o.extend(blades(cfg, at + v(x, y, 0.2), z, n, SEED + n as u64 + (x * x) as u64));
    }
    for (x, y, s) in [(-20.4, -3.0, 1.7), (15.6, 13.0, 1.9), (17.6, 9.8, 1.2), (7.4, -20.4, 1.3), (-12.4, 17.6, 1.4)] {
        o.push(add(boulder(at + v(x, y, 0.3), v(s, 0.85 * s, 0.75 * s), &mut g, 18), 0.1));
    }
    for (x, y, s) in [(6.0, 7.0, 2.2), (8.0, 8.2, 1.6), (6.6, 9.4, 1.3)] {
        o.extend(mushroom(cfg, at + v(x, y, 0.0), v(0.1, -0.1, 1.0), s));
    }
}

/// A trodden path across the grass.
fn turf(x: f64, y: f64) -> f64 {
    let bumps = 0.5 + 0.14 * (0.55 * x + 0.8 * (0.4 * y).sin()).sin() + 0.1 * (0.7 * y - 0.35 * x).sin() + 0.05 * (1.7 * x + 1.5 * y).sin();
    let path = (1.0 - ((y + 13.0 - 0.2 * x) / 5.0).powi(2)).max(0.0);
    bumps - 0.22 * path
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let at = UP * h;
    let mut o = vec![ground(h, r_top, 1.2, turf)];
    body(&mut o, at, cfg);
    mane(&mut o, at, cfg);
    // the head after the trumpet, so that the hollow of the bell does not cut into the muzzle
    traveller(&mut o, &Local { c: at + SEAT, r: M3::ID, s: 1.0 }, cfg);
    head(&mut o, at, cfg);
    hare(&mut o, &Local { c: at + v(-15.6, -8.4, 0.0), r: rot(0.0, 0.0, -30.0), s: 1.0 }, cfg);
    wayside(&mut o, at, cfg);
    // the traveller's hat is the highest point
    figure(finish(cfg, DIAM, 0.14, cfg.pick(0.04, 0.09), &o)?, &[("top", HAT_TOP)])
}

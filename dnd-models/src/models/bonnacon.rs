//! Bonnacon (#2596), Large, 50 mm base: the beast of the medieval bestiaries, a bull with a horse's mane and horns that curl
//! back on themselves. Its horns are no use to it, so it defends itself from behind. This one looks over at the viewer with
//! half-shut eyes while its blast breaks on the shield of a kneeling hunter, who pinches their nose. A skunk takes note.
//! The beast stands along x with its head at -x, turned toward -y; the hunter is at +x.
use crate::bases::base_dims;
use crate::geom::{basis, rot, tangents, v, M3, UP, V3};
use crate::kits::common::mushroom;
use crate::kits::legends::blades;
use crate::kits::sculpt::{boulder, finish, ground, ramp, spline, vine};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Local, Op, Ring, Tube};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 50.0;
const SEED: u64 = 2596;
/// Middle of the skull over the base top, and where the muzzle points.
const SKULL: V3 = v(-14.8, -3.5, 15.2);
const FORWARD: V3 = v(0.35, -0.94, -0.12);
/// The neck, from the shoulders into the back of the skull.
const NECK: [V3; 3] = [v(-11.0, 3.0, 13.4), v(-14.2, 1.4, 15.0), v(-14.9, -1.8, 15.2)];
const NECK_R: [f64; 3] = [4.2, 2.9, 2.4];
/// Middle of the hunter's shield.
const SHIELD: V3 = v(12.4, 2.2, 5.4);
/// Where the hunter kneels.
const KNEEL: V3 = v(16.2, 1.6, 0.0);
/// Top of the horns over the base top.
const HORN_TOP: f64 = 21.4;

/// A bull's trunk and legs.
fn body(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let ell = |c: V3, r: V3| Ellipsoid(at + c, r, M3::ID);
    o.push(add(ell(v(-9.6, 3.0, 11.2), v(5.0, 5.0, 5.8)), 0.5));
    o.push(add(ell(v(-4.6, 3.0, 10.8), v(6.0, 4.6, 4.9)), 1.5));
    o.push(add(ell(v(0.6, 3.0, 11.6), v(4.6, 4.8, 5.2)), 1.5));
    // the hump of the shoulders
    o.push(add(ell(v(-10.2, 3.0, 15.0), v(3.6, 3.4, 3.0)), 1.4));
    let neck = spline(&NECK.map(|q| at + q), 6);
    o.push(add(Tube::new(&neck, &ramp(&NECK_R, neck.len()), true), 1.2));
    let thin = cfg.r_feature(1.25);
    for s in [-1.0, 1.0] {
        let fore = [v(-10.4, 3.0 + 2.6 * s, 9.6), v(-10.8, 3.0 + 3.0 * s, 5.4), v(-10.8, 3.0 + 3.0 * s, 1.9)];
        let hind = [v(0.6, 3.0 + 2.6 * s, 10.4), v(-0.6, 3.0 + 3.0 * s, 7.4), v(2.4, 3.0 + 3.1 * s, 4.8), v(1.4, 3.0 + 3.1 * s, 1.9)];
        o.push(add(Tube::new(&fore.map(|q| at + q), &[2.6, 1.5, thin], true), 0.8));
        o.push(add(Tube::new(&hind.map(|q| at + q), &[2.9, 1.9, 1.35, thin], true), 0.8));
        for f in [at + fore[2], at + hind[3]] {
            // cloven hoof, toward the head
            for y in [-0.6, 0.6] {
                o.push(add(Cone(f + v(0.0, 0.45 * y, -0.3), f + v(-1.1, y, -1.6), 1.15, 1.0), 0.1));
            }
        }
    }
    // the tail hoisted out of the way, its end resting on the rump
    let tail = [v(4.2, 3.0, 14.2), v(6.2, 3.0, 17.4), v(4.2, 3.2, 19.2), v(1.4, 3.6, 16.6)].map(|q| at + q);
    o.push(add(vine(&tail, &[1.3, 1.0, 1.1, 1.2]), 0.4));
    let tip = cfg.pick(0.35, 0.5);
    for q in [v(-0.6, 5.0, 15.4), v(0.0, 2.2, 15.8), v(-1.0, 3.6, 16.0), v(1.0, 5.6, 14.8)] {
        o.push(add(Cone(tail[3], at + q, 1.0, tip), 0.2));
    }
}

/// A horse's mane down the neck and over the hump.
fn mane(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let mut g = Rng::new(SEED + 1);
    let tip = cfg.pick(0.32, 0.5);
    let crest = [v(-14.6, -1.2, 17.4), v(-13.8, 1.8, 17.8), v(-11.4, 3.0, 17.9), v(-8.6, 3.0, 17.0), v(-6.0, 3.0, 15.6)];
    let line = spline(&crest.map(|q| at + q), cfg.choose(4, 3));
    o.push(add(Tube::new(&line, &vec![0.8; line.len()], true), 0.4));
    for (p, d) in line.iter().zip(tangents(&line)) {
        let side = d.cross(UP).unit();
        for s in [-1.0, 1.0] {
            // locks falling to both sides
            let end = *p + side * (s * g.uniform(2.3, 3.2)) + d * g.uniform(0.4, 1.4) - UP * g.uniform(1.6, 2.8);
            let mid = p.lerp(end, 0.5) + side * (0.7 * s) + UP * 0.4;
            o.push(add(Tube::new(&[*p, mid, end], &[0.75, 0.7, tip], true), 0.15));
        }
    }
}

/// The head, smug. x to its left, y up, z forward.
fn head(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let l = Local { c: at + SKULL, r: basis(FORWARD, UP), s: 1.0 };
    let line = |q: &[V3], r: &[f64]| vine(&q.iter().map(|q| l.p(*q)).collect::<Vec<_>>(), r);
    o.push(add(l.ball(V3::default(), v(2.9, 2.8, 2.6)), 0.5));
    o.push(add(l.cone(v(0.0, -0.3, 0.8), v(0.0, -1.5, 4.4), 2.3, 1.7), 0.6));
    o.push(add(l.ball(v(0.0, -1.6, 4.7), v(2.2, 1.6, 1.4)), 0.3));
    for s in [-1.0, 1.0] {
        o.push(sub(l.sphere(v(0.95 * s, -1.15, 6.1), cfg.pick(0.38, 0.46)), 0.05));
        // half-shut eyes: a ball under a heavy lid
        let eye = v(1.75 * s, 0.45, 2.1);
        o.push(add(l.sphere(eye, 0.85), 0.08));
        o.push(add(line(&[eye + v(-0.85 * s, 0.25, 0.65), eye + v(0.05 * s, 0.4, 0.85), eye + v(0.85 * s, 0.25, 0.4)], &[0.42, 0.5, 0.42]), 0.08));
        o.push(sub(l.sphere(eye + v(0.15 * s, -0.25, 0.9), cfg.pick(0.26, 0.34)), 0.03));
        // ears
        o.push(add(line(&[v(2.3 * s, 0.4, -0.6), v(3.8 * s, 0.4, -0.7), v(4.8 * s, -0.3, -0.5)], &[0.8, 0.95, cfg.pick(0.35, 0.5)]), 0.2));
        // horns that curl round until they point at the beast's own brow
        let horn = [v(1.9 * s, 1.9, -0.3), v(3.9 * s, 3.0, -0.2), v(4.4 * s, 4.6, 0.2), v(3.3 * s, 5.6, 0.4), v(1.9 * s, 4.9, 0.8), v(1.8 * s, 3.6, 1.2)];
        o.push(add(line(&horn, &[1.15, 0.95, 0.85, 0.75, 0.65, cfg.pick(0.45, 0.55)]), 0.15));
    }
    // one corner of the mouth turned up
    let w = cfg.pick(0.2, 0.28);
    o.push(sub(line(&[v(-1.5, -2.6, 5.0), v(0.0, -2.85, 5.6), v(1.3, -2.7, 5.4), v(2.1, -2.1, 4.6)], &[w]), 0.04));
    // forelock and dewlap
    for (x, y) in [(-0.8, 1.6), (0.1, 1.2), (0.9, 1.8)] {
        o.push(add(l.cone(v(0.3 * x, 2.6, 0.6), v(x, y, 2.9), 0.8, cfg.pick(0.35, 0.5)), 0.2));
    }
    o.push(add(l.cone(v(0.0, -1.8, 1.6), v(0.0, -3.3, -0.6), 0.9, 0.7), 0.7));
}

/// The bonnacon's defence: a growing cloud from under the tail to the shield, with a drip that reaches the ground.
fn blast(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let mut g = Rng::new(SEED + 2);
    let tip = cfg.pick(0.32, 0.5);
    let course = [v(4.4, 3.0, 11.8), v(7.2, 2.8, 12.0), v(9.6, 2.4, 10.4), v(10.4, 2.2, 7.4)].map(|q| at + q);
    let line = spline(&course, 3);
    let radii = ramp(&[1.0, 1.5, 2.0, 2.3], line.len());
    o.push(add(Tube::new(&line, &radii, true), 0.3));
    let dirs = tangents(&line);
    for i in 1..line.len() {
        let (c, d, r) = (line[i], dirs[i], radii[i]);
        let side = d.cross(UP).unit();
        let top = side.cross(d).unit();
        for k in 0..3 {
            let a = std::f64::consts::TAU * k as f64 / 3.0 + 1.3 * i as f64;
            let w = side * a.cos() + top * a.sin();
            o.push(add(Ellipsoid(c + w * (0.75 * r), V3::splat(g.uniform(0.45, 0.65) * r), M3::ID), 0.25));
            // licks of flame trailing back
            if (i + k) % 3 == 0 {
                o.push(add(Cone(c + w * (0.8 * r), c + w * (r + 1.3) - d * 1.6 + UP * 0.6, 0.65, tip), 0.2));
            }
        }
    }
    // a drip down to a puddle
    let drip = [v(8.6, 2.6, 11.0), v(8.4, 2.8, 5.0), v(8.2, 3.0, -0.2)].map(|q| at + q);
    o.push(add(vine(&drip, &[1.0, cfg.r_feature(0.75), 1.3]), 0.5));
    o.push(add(Ellipsoid(drip[2], v(2.8, 3.2, 0.9), M3::ID), 0.5));
    for (x, y, r) in [(7.0, -2.0, 1.0), (9.6, 8.6, 1.2), (5.8, 7.2, 0.9)] {
        o.push(add(Ellipsoid(at + v(x, y, 0.2), v(r, r, 0.75), M3::ID), 0.3));
    }
}

/// The hunter's round shield with what has struck it.
fn shield(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let c = at + SHIELD;
    o.push(add(Ellipsoid(c, v(0.85, 4.8, 5.2), M3::ID), 0.1));
    o.push(add(Ring(c - v(0.3, 0.0, 0.0), v(1.0, 0.0, 0.0), 4.4, cfg.pick(0.4, 0.55)), 0.1));
    for (y, z, r) in [(-2.8, 1.4, 1.2), (2.6, 2.6, 1.0), (1.8, -2.4, 1.3), (-1.4, -3.0, 0.8), (-0.4, 4.2, 0.9)] {
        let p = c + v(-0.7, y, z);
        o.push(add(Ellipsoid(p, v(0.7, r, r), M3::ID), 0.35));
        // each splat runs down
        o.push(add(Cone(p, p - UP * (1.3 * r + 0.6), 0.55, cfg.pick(0.35, 0.5)), 0.2));
    }
}

/// The hunter, on one knee. b: under them, facing -y (toward the shield), +x toward the viewer.
fn hunter(o: &mut Vec<Op>, b: &Local, cfg: &Cfg) {
    let tube = |q: [V3; 3], r: [f64; 3]| Tube::new(&q.map(|q| b.p(q)), &r, true);
    // one knee on the ground, the other foot planted
    o.push(add(tube([v(-1.2, 1.0, 4.0), v(-1.6, -1.4, 1.0), v(-1.6, 2.8, 0.7)], [1.7, 1.3, 1.0]), 0.4));
    o.push(add(tube([v(1.2, 1.0, 4.0), v(2.2, -1.8, 4.2), v(2.3, -1.6, 0.4)], [1.7, 1.3, 1.1]), 0.4));
    o.push(add(b.ball(v(2.3, -2.1, 0.5), v(1.0, 1.6, 0.9)), 0.2));
    // tunic, belt and neck
    o.push(add(b.cone(v(0.0, 1.0, 3.8), v(0.6, -0.2, 7.4), 2.1, 2.0), 0.4));
    o.push(add(Ring(b.p(v(0.15, 0.65, 4.9)), b.r * v(0.17, -0.32, 0.93).unit(), 2.0, 0.35), 0.1));
    o.push(add(b.cone(v(0.8, -0.3, 7.4), v(2.2, -0.6, 9.4), 1.2, 1.0), 0.3));
    // head peering round the shield, one eye screwed shut
    let c = v(2.8, -0.8, 10.2);
    let face = Local { c: b.p(c), r: b.r * rot(0.0, 0.0, 55.0), s: 1.0 };
    o.push(add(face.ball(V3::default(), v(1.9, 1.9, 2.0)), 0.2));
    o.push(add(face.sphere(v(0.0, -2.0, -0.2), 0.55), 0.15));
    let w = cfg.pick(0.18, 0.26);
    o.push(sub(face.sphere(v(-0.75, -1.75, 0.45), cfg.pick(0.34, 0.42)), 0.04));
    o.push(sub(face.cone(v(0.35, -1.85, 0.5), v(1.15, -1.55, 0.65), w, w), 0.03));
    o.push(sub(face.cone(v(-0.6, -1.7, -1.05), v(0.6, -1.7, -0.85), w, w), 0.03));
    // kettle helmet
    o.push(add(face.ball(v(0.0, 0.1, 1.25), v(1.95, 1.95, 1.55)), 0.15));
    o.push(add(face.ell(v(0.0, 0.0, 1.1), v(2.7, 2.7, 0.5), rot(-8.0, 0.0, 0.0)), 0.15));
    // one arm holds the shield, the other hand pinches the nose
    o.push(add(tube([v(-1.0, -0.2, 7.2), v(-2.6, -1.4, 5.6), v(-0.6, -3.4, 5.8)], [1.15, 0.95, 0.85]), 0.3));
    let nose = face.p(v(0.0, -2.35, -0.25));
    let arm = [b.p(v(2.0, -0.2, 7.2)), b.p(v(4.2, -1.6, 7.0)), nose - UP * 0.4];
    o.push(add(Tube::new(&arm, &[1.15, 0.95, 0.75], true), 0.2));
    o.push(add(Ellipsoid(nose, V3::splat(0.8), M3::ID), 0.1));
}

/// A skunk that has sat down to learn how it is done. b: under it, it faces -y.
fn skunk(o: &mut Vec<Op>, b: &Local, cfg: &Cfg) {
    let line = |q: &[V3], r: &[f64]| vine(&q.iter().map(|q| b.p(*q)).collect::<Vec<_>>(), r);
    o.push(add(b.ball(v(0.0, 0.6, 2.0), v(2.0, 2.4, 2.3)), 0.2));
    o.push(add(b.ball(v(0.0, -1.0, 4.5), v(1.6, 1.6, 1.5)), 0.4));
    o.push(add(b.cone(v(0.0, -1.8, 4.3), v(0.0, -3.2, 3.9), 0.9, 0.5), 0.3));
    for s in [-1.0, 1.0] {
        o.push(add(b.sphere(v(1.1 * s, -0.8, 5.8), 0.6), 0.15));
        o.push(add(b.ball(v(1.3 * s, -1.2, 0.5), v(0.75, 1.5, 0.65)), 0.2));
        o.push(sub(b.sphere(v(0.65 * s, -2.55, 4.85), cfg.pick(0.26, 0.34)), 0.03));
    }
    // the plume of a tail, with its two raised stripes
    let tail = [v(0.0, 2.2, 1.2), v(0.0, 4.2, 2.8), v(0.0, 3.8, 6.0), v(0.0, 2.0, 7.4)];
    o.push(add(line(&tail, &[0.9, 1.7, 1.9, 1.1]), 0.3));
    for s in [-0.6, 0.6] {
        let stripe = [v(s, 4.6, 1.6), v(1.4 * s, 5.8, 3.4), v(1.5 * s, 5.4, 6.2), v(s, 2.6, 8.4)];
        o.push(add(line(&stripe, &[cfg.pick(0.4, 0.55)]), 0.1));
    }
}

/// The dropped spear, grass, stones and toadstools.
fn meadow(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let mut g = Rng::new(SEED + 5);
    let shaft = cfg.r_feature(0.55);
    let (butt, neck) = (at + v(1.0, -17.4, 0.4), at + v(13.4, -12.8, 0.4));
    o.push(add(Cone(butt, neck, shaft, shaft), 0.1));
    let d = (neck - butt).unit();
    let blade = basis(d, UP);
    o.push(add(Ellipsoid(neck + d * 1.4, v(1.2, 0.65, 2.3), blade), 0.15));
    o.push(add(Ring(neck - d * 0.2, d, shaft, 0.35), 0.08));
    for (x, y, z, n) in [(-19.6, 4.4, 3.4, 7), (-15.0, 13.6, 3.8, 8), (-3.0, 15.0, 4.2, 8), (18.8, -7.0, 3.2, 7), (-17.0, -12.0, 2.8, 6), (-3.0, -21.0, 2.2, 6)] {
        o.extend(blades(cfg, at + v(x, y, 0.2), z, n, SEED + n as u64 + (x * x) as u64));
    }
    for (x, y, s) in [(-20.6, -4.0, 1.7), (11.0, 15.6, 1.9), (14.0, 13.0, 1.2), (8.4, -20.2, 1.3), (-10.4, 17.6, 1.4)] {
        o.push(add(boulder(at + v(x, y, 0.3), v(s, 0.85 * s, 0.75 * s), &mut g, 18), 0.1));
    }
    for (x, y, s) in [(-12.0, -15.6, 2.2), (-14.0, -14.0, 1.5), (3.0, 13.0, 1.4)] {
        o.extend(mushroom(cfg, at + v(x, y, 0.0), v(0.1, -0.1, 1.0), s));
    }
}

/// Tussocky grass.
fn turf(x: f64, y: f64) -> f64 {
    0.5 + 0.14 * (0.6 * x + 0.8 * (0.45 * y).sin()).sin() + 0.1 * (0.7 * y - 0.35 * x).sin() + 0.05 * (1.6 * x + 1.4 * y).sin()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let at = UP * h;
    let mut o = vec![ground(h, r_top, 1.2, turf)];
    body(&mut o, at, cfg);
    mane(&mut o, at, cfg);
    head(&mut o, at, cfg);
    blast(&mut o, at, cfg);
    shield(&mut o, at, cfg);
    hunter(&mut o, &Local { c: at + KNEEL, r: rot(0.0, 0.0, -90.0), s: 1.0 }, cfg);
    skunk(&mut o, &Local { c: at + v(-4.6, -12.6, 0.0), r: rot(0.0, 0.0, -15.0), s: 1.0 }, cfg);
    meadow(&mut o, at, cfg);
    // the curl of the horns is the highest point
    figure(finish(cfg, DIAM, 0.14, cfg.pick(0.04, 0.09), &o)?, &[("top", HORN_TOP)])
}

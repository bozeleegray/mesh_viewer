//! Blemmyes (#2630), Medium, 25 mm base: the headless people of Herodotus, Pliny and the medieval travel books, who have
//! their face in the chest. This one is trying on a hat. It tips it on its shoulders, where a head would be, and admires
//! itself in a hand mirror. A cat has moved into the hatbox, and a mouse on the lid has found a hat too: an acorn cup.
use crate::bases::base_dims;
use crate::geom::{basis, rot, tangents, v, M3, UP, V3};
use crate::kits::legends::blades;
use crate::kits::sculpt::{boulder, disc, finish, ground, spline, vine};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Local, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SEED: u64 = 2630;
/// Middle and radii of the trunk that carries the face, over the base top.
const TRUNK: V3 = v(0.0, 0.3, 15.2);
const GIRTH: V3 = v(5.0, 3.7, 6.6);
/// Middle of the hat's brim, and its radius.
const HAT: V3 = v(0.2, 0.2, 21.4);
const BRIM: f64 = 4.9;
/// The hand that holds the mirror, and where the glass faces: the face.
const FIST: V3 = v(-6.8, -6.0, 14.8);
const GLASS: V3 = v(0.87, 0.385, -0.308);
/// Top of the plume over the base top.
const TOP: f64 = 28.3;

/// Point `out` mm in front of the trunk's skin at x, z.
fn front(x: f64, z: f64, out: f64) -> V3 {
    let k = 1.0 - (x / GIRTH[0]).powi(2) - ((z - TRUNK[2]) / GIRTH[2]).powi(2);
    v(x, TRUNK[1] - GIRTH[1] * k.max(0.0).sqrt() - out, z)
}

/// Baggy breeches, pointed shoes, a sash knotted on its left hip.
fn legs(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let p = |x: f64, y: f64, z: f64| at + v(x, y, z);
    for s in [-1.0, 1.0] {
        let line = [p(2.2 * s, 0.3, 9.2), p(2.9 * s, -0.5, 5.2), p(2.8 * s, 0.4, 1.0)];
        o.push(add(Tube::new(&line, &[2.0, 1.45, 1.0], true), 0.5));
        o.push(add(Ellipsoid(p(2.6 * s, 0.0, 6.9), v(2.3, 2.4, 2.8), M3::ID), 0.5));
        // the cuff under the knee, folds above it
        o.push(add(Ring(p(2.87 * s, -0.2, 4.3), v(0.0, -0.2, 0.98), 1.3, 0.42), 0.12));
        for (i, x) in [-1.1, 0.0, 1.1].into_iter().enumerate() {
            let z = 7.9 - 0.4 * i as f64;
            let fold = [p(2.6 * s + 0.8 * x, -2.2, z), p(2.7 * s + x, -2.55, 6.6), p(2.8 * s + 0.7 * x, -1.9, 5.0)];
            o.push(sub(vine(&fold, &[0.12, cfg.pick(0.24, 0.3), 0.12]), 0.15));
        }
        // shoe with a turned-up toe, heel to the back
        o.push(add(Ellipsoid(p(2.85 * s, -0.8, 0.8), v(1.25, 2.4, 1.0), M3::ID), 0.3));
        let toe = [p(2.9 * s, -2.4, 0.8), p(2.95 * s, -3.7, 0.95), p(3.0 * s, -4.0, 1.9)];
        o.push(add(vine(&toe, &[0.85, 0.6, cfg.r_feature(0.4)]), 0.2));
    }
    o.push(add(Ellipsoid(p(0.0, 0.3, 9.3), v(4.2, 3.2, 1.9), M3::ID), 0.5));
}

/// Bare trunk and shoulders.
fn trunk(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let p = |x: f64, y: f64, z: f64| at + v(x, y, z);
    o.push(add(Ellipsoid(at + TRUNK, GIRTH, M3::ID), 0.4));
    o.push(add(Ellipsoid(p(0.0, 0.3, 18.2), v(5.8, 3.0, 2.8), M3::ID), 1.0));
    // spine and shoulder blades
    o.push(sub(vine(&[p(0.0, 3.8, 18.6), p(0.0, 4.15, 15.2), p(0.0, 3.85, 11.8)], &[0.3]), 0.5));
    for s in [-1.0, 1.0] {
        o.push(add(Ellipsoid(p(2.4 * s, 2.9, 17.6), v(1.5, 0.8, 1.9), rot(0.0, 18.0 * s, 0.0)), 0.5));
    }
    // sash: two turns, a knot, two ends
    o.push(add(Ellipsoid(p(0.0, 0.3, 9.7), v(4.5, 3.6, 0.95), M3::ID), 0.1));
    o.push(add(Ellipsoid(p(0.0, 0.3, 8.7), v(4.6, 3.6, 0.8), rot(0.0, -4.0, 0.0)), 0.06));
    o.push(add(Sphere(p(3.4, -2.4, 9.3), 0.95), 0.1));
    for (x, z) in [(3.6, 6.0), (4.9, 6.6)] {
        o.push(add(Cone(p(3.4, -2.4, 9.2), p(x, -2.9, z), 0.5, cfg.pick(0.75, 0.8)), 0.12));
    }
}

/// The face in the chest: big eyes on the mirror, one brow up, a waxed moustache, a delighted grin, a tuft on the chin.
fn face(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let q = |x: f64, z: f64, out: f64| at + front(x, z, out);
    // its left brow is the raised one
    for (s, up) in [(-1.0, 0.0), (1.0, 0.6)] {
        let c = q(1.85 * s, 16.9, -0.45);
        o.push(sub(Sphere(c, 1.5), 0.3));
        o.push(add(Sphere(c, 1.25), 0.03));
        let look = v(-0.62, -0.76, 0.18).unit();
        let size = v(cfg.pick(0.48, 0.52), 0.34, cfg.pick(0.52, 0.56));
        o.push(sub(Ellipsoid(c + look * 1.25, size, basis(UP, look)), 0.03));
        // bag under the eye
        let bag = [q(0.8 * s, 15.9, 0.0), q(1.9 * s, 15.35, 0.15), q(3.0 * s, 16.0, 0.0)];
        o.push(add(vine(&bag, &[0.25, 0.4, 0.25]), 0.2));
        let brow = [q(0.65 * s, 18.2 + 0.4 * up, 0.25), q(1.9 * s, 18.75 + up, 0.35), q(3.3 * s, 17.9 + up, 0.15)];
        o.push(add(vine(&brow, &[0.45, 0.55, cfg.r_feature(0.32)]), 0.1));
        // cheek, lifted by the grin
        o.push(add(Ellipsoid(q(3.0 * s, 14.3, -0.4), v(1.2, 0.9, 1.0), M3::ID), 0.4));
    }
    // nose
    o.push(add(Cone(q(0.0, 17.2, -0.3), q(0.0, 15.0, 0.75), 0.6, 1.0), 0.3));
    for s in [-1.0, 1.0] {
        o.push(add(Sphere(q(0.8 * s, 14.75, 0.25), 0.62), 0.2));
        o.push(sub(Sphere(q(0.42 * s, 14.15, 0.95), cfg.pick(0.24, 0.3)), 0.05));
    }
    // mouth, two teeth, lower lip
    let grin = [q(-2.7, 13.0, 0.05), q(-1.5, 12.0, 0.05), q(0.0, 11.75, 0.05), q(1.5, 12.0, 0.05), q(2.7, 13.0, 0.05)];
    o.push(sub(vine(&grin, &[0.3, 0.6, 0.75, 0.6, 0.3]), 0.08));
    for x in [-0.5, 0.5] {
        o.push(add(Ellipsoid(q(x, 12.3, -0.25), v(0.46, 0.5, 0.6), M3::ID), 0.04));
    }
    let lip = [q(-1.5, 11.15, 0.0), q(0.0, 10.8, 0.1), q(1.5, 11.15, 0.0)];
    o.push(add(vine(&lip, &[0.25, 0.42, 0.25]), 0.15));
    for s in [-1.0, 1.0] {
        let half = [q(0.15 * s, 13.5, 0.4), q(1.6 * s, 13.05, 0.45), q(3.0 * s, 13.5, 0.4), q(3.5 * s, 14.6, 0.45)];
        o.push(add(vine(&half, &[0.6, 0.62, 0.48, cfg.r_feature(0.32)]), 0.08));
    }
    for x in [-0.5, 0.0, 0.5] {
        o.push(add(Cone(q(x, 10.6, 0.1), at + v(0.6 * x, -4.2, 9.4 - 0.4 * x), 0.45, cfg.tip(0.26)), 0.1));
    }
}

/// Hat with a round brim, a band and a plume, tipped up on its left. Its frame stands in the middle of the brim.
fn hat(o: &mut Vec<Op>, at: V3, cfg: &Cfg) -> Local {
    let l = Local { c: at + HAT, r: rot(0.0, -8.0, 0.0), s: 1.0 };
    let t = cfg.pick(0.34, 0.5);
    o.push(add(disc(l.p(UP * -t), l.p(UP * t), BRIM, BRIM, 0.6 * t), 0.1));
    o.push(add(disc(l.p(V3::default()), l.p(v(0.0, 0.0, 3.5)), 2.8, 2.35, 0.6), 0.12));
    o.push(sub(l.ball(v(0.0, 0.0, 3.8), v(0.7, 1.9, 0.6)), 0.3));
    o.push(add(Ring(l.p(v(0.0, 0.0, 0.8)), l.r * UP, 2.65, 0.45), 0.08));
    // the plume rises from the band on the right side and curls over to the back
    let line = [v(-2.7, 0.2, 0.7), v(-3.6, 0.8, 3.0), v(-3.0, 2.0, 5.2), v(-1.2, 3.0, 5.9), v(0.4, 3.8, 4.8)];
    let line = spline(&line.map(|q| l.p(q)), 5);
    o.push(add(Tube::new(&line, &vec![cfg.r_feature(0.42); line.len()], false), 0.1));
    let along = tangents(&line);
    let n = line.len() - 1;
    for i in (2..=n).step_by(2) {
        let u = i as f64 / n as f64;
        let wide = 0.75 + 0.75 * (3.1416 * u.powf(0.8)).sin();
        let m = basis(along[i], v(0.5, -0.8, 0.3));
        o.push(add(Ellipsoid(line[i], v(wide, cfg.pick(0.4, 0.55), 1.15), m), 0.08));
    }
    o.push(add(Sphere(l.p(v(-2.9, 0.2, 0.8)), 0.65), 0.08));
    l
}

/// Its left hand tips the brim, its right one holds the mirror.
fn arms(o: &mut Vec<Op>, at: V3, hat: &Local, cfg: &Cfg) {
    let p = |x: f64, y: f64, z: f64| at + v(x, y, z);
    let palm = hat.p(v(5.4, -1.0, -0.5));
    let left = [p(5.2, 0.3, 18.5), p(9.5, 0.3, 18.2), palm];
    let right = [p(-5.2, 0.3, 18.4), p(-8.9, -1.0, 14.4), at + FIST];
    for a in [left, right] {
        o.push(add(Tube::new(&a, &[1.6, 1.1, 0.8], true), 0.5));
        o.push(add(Ellipsoid(a[0].lerp(a[1], 0.55), v(1.55, 1.4, 1.5), M3::ID), 0.5));
        // bracelet
        let d = (a[2] - a[1]).unit();
        o.push(add(Ring(a[1].lerp(a[2], 0.68), d, 0.95, cfg.r_feature(0.35)), 0.05));
    }
    // thumb under the brim, fingers on it
    o.push(add(Sphere(palm, 1.0), 0.2));
    o.push(add(Cone(palm, hat.p(v(4.0, -1.8, -0.7)), 0.5, 0.45), 0.1));
    for i in 0..4 {
        let y = -2.2 + 0.85 * f64::from(i);
        let finger = [hat.p(v(5.4, 0.6 * y - 0.4, 0.0)), hat.p(v(4.9, y, 0.65)), hat.p(v(3.7, 1.1 * y, 0.5))];
        o.push(add(Tube::new(&finger, &[0.5, 0.46, 0.42], true), 0.05));
    }
    // the mirror: handle, frame, glass
    let (n, up) = (GLASS.unit(), UP.perp(GLASS.unit()).unit());
    let fist = at + FIST;
    let c = fist + up * 4.3;
    o.push(add(Cone(fist - up * 1.9, fist + up * 2.3, 0.6, 0.5), 0.1));
    o.push(add(Sphere(fist - up * 2.0, 0.8), 0.1));
    let t = cfg.pick(0.4, 0.5);
    o.push(add(disc(c - n * t, c + n * t, 2.2, 2.2, 0.1), 0.05));
    o.push(add(Ring(c, n, 2.2, 0.58), 0.08));
    // a rosette on the back of the mirror
    let side = up.cross(n);
    for i in 0..6 {
        let (s, k) = (1.0472 * f64::from(i)).sin_cos();
        o.push(add(Sphere(c - n * t + side * (1.05 * s) + up * (1.05 * k), 0.42), 0.06));
    }
    o.push(add(Sphere(c - n * t, 0.5), 0.06));
    // fingers round the handle
    o.push(add(Sphere(fist, 0.95), 0.1));
    for i in 0..4 {
        let k = fist + up * (0.68 * (f64::from(i) - 1.5));
        o.push(add(Ellipsoid(k, v(1.15, 1.2, 0.42), basis(up, n)), 0.04));
    }
}

/// The hatbox, and the cat that sits in it as if it had been made for cats.
fn hatbox(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let b = Local { c: at + v(6.8, -5.8, 0.0), r: rot(0.0, 0.0, 14.0), s: 1.0 };
    let z = |z: f64| b.p(UP * z);
    o.push(add(disc(z(0.0), z(3.8), 3.0, 3.0, 0.15), 0.05));
    o.push(add(Ring(z(3.6), UP, 2.85, 0.35), 0.05));
    o.push(sub(disc(z(1.0), z(5.0), cfg.pick(2.35, 2.15), cfg.pick(2.35, 2.15), 0.1), 0.05));
    // a ribbon round the box
    o.push(add(Ring(z(1.8), UP, 2.95, 0.32), 0.05));
    o.push(add(b.ball(v(0.0, 0.3, 2.9), v(2.1, 1.95, 2.4)), 0.1));
    o.push(add(b.ball(v(0.0, -0.6, 5.6), v(1.75, 1.45, 1.4)), 0.35));
    o.push(add(b.ball(v(0.0, -1.85, 5.2), v(0.85, 0.5, 0.55)), 0.15));
    o.push(add(b.sphere(v(0.0, -2.3, 5.5), 0.25), 0.05));
    let w = cfg.pick(0.16, 0.22);
    for s in [-1.0, 1.0] {
        o.push(add(b.cone(v(1.0 * s, -0.4, 6.4), v(1.35 * s, -0.4, 7.7), 0.75, cfg.tip(0.28)), 0.15));
        // eyes shut with pleasure
        let lid = [v(0.35 * s, -1.95, 5.75), v(0.8 * s, -1.85, 6.1), v(1.25 * s, -1.55, 5.75)];
        o.push(sub(vine(&lid.map(|q| b.p(q)), &[w]), 0.03));
        // paws over the edge
        o.push(add(b.cone(v(0.9 * s, -1.2, 3.8), v(0.95 * s, -2.9, 4.05), 0.65, 0.62), 0.12));
        for x in [-0.22, 0.22] {
            let toe = [v(0.95 * s + x, -3.6, 4.2), v(0.95 * s + x, -3.35, 3.5)];
            o.push(sub(b.cone(toe[0], toe[1], cfg.pick(0.1, 0.14), cfg.pick(0.1, 0.14)), 0.03));
        }
    }
    let tail = [v(0.6, 1.6, 3.4), v(1.5, 2.6, 4.5), v(2.6, 2.4, 3.6), v(3.15, 1.4, 2.4)];
    o.push(add(vine(&tail.map(|q| b.p(q)), &[0.6, 0.6, 0.55, cfg.r_haft(0.5)]), 0.12));
}

/// The lid on the ground, and on it a mouse in an acorn cup, looking up at the hat.
fn lid_and_mouse(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let c = at + v(-2.2, -7.9, 0.0);
    o.push(add(disc(c, c + UP * 1.3, 3.1, 3.1, 0.2), 0.05));
    o.push(add(Ring(c + UP * 0.7, UP, 3.05, 0.3), 0.05));
    let m = Local { c: c + UP * 1.2, r: rot(0.0, 0.0, 160.0), s: 1.0 };
    // sitting up, seen from behind its shoulder
    o.push(add(m.ball(v(0.0, 0.3, 0.95), v(1.05, 1.15, 1.25)), 0.1));
    o.push(add(m.ball(v(0.0, -0.35, 2.35), v(0.85, 0.95, 0.8)), 0.25));
    o.push(add(m.cone(v(0.0, -0.9, 2.45), v(0.0, -1.75, 2.75), 0.5, cfg.tip(0.26)), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(m.ell(v(0.95 * s, 0.05, 2.65), v(0.62, cfg.pick(0.32, 0.5), 0.62), rot(0.0, 0.0, 15.0 * s)), 0.06));
        o.push(add(m.cone(v(0.6 * s, -0.4, 1.4), v(0.3 * s, -1.2, 1.5), 0.36, cfg.r_feature(0.32)), 0.08));
        o.push(add(m.ball(v(0.65 * s, -0.6, 0.25), v(0.45, 0.8, 0.35)), 0.08));
    }
    let tail = [v(0.0, 1.2, 0.4), v(0.9, 1.9, 0.3), v(1.9, 1.5, 0.3)];
    o.push(add(vine(&tail.map(|q| m.p(q)), &[0.42, cfg.r_haft(0.45)]), 0.1));
    // the acorn cup with its stalk
    o.push(add(m.ball(v(0.0, -0.1, 3.05), v(0.95, 0.95, 0.5)), 0.04));
    o.push(add(m.cone(v(0.0, -0.1, 3.3), v(0.15, 0.1, 4.05), 0.32, cfg.r_feature(0.3)), 0.08));
}

/// The club it has put down behind it, stones and grass.
fn ground_things(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let p = |x: f64, y: f64, z: f64| at + v(x, y, z);
    o.push(add(vine(&[p(-7.6, 5.4, 0.9), p(-2.0, 7.2, 0.9), p(4.6, 7.8, 1.2)], &[0.65, 0.85, 1.6]), 0.12));
    for (y, z, x) in [(6.4, 1.9, 4.4), (7.4, 3.0, 3.6), (8.6, 2.4, 5.2), (6.7, 1.6, 6.2)] {
        o.push(add(Cone(p(4.6, 7.8, 1.2), p(x, y, z), 0.8, 0.42), 0.12));
    }
    let mut g = Rng::new(SEED);
    for (x, y, r) in [(8.6, 3.6, 1.2), (9.6, 1.4, 0.8), (-9.3, -1.6, 1.1)] {
        o.push(add(boulder(p(x, y, 0.2), v(r, 0.85 * r, 0.75 * r), &mut g, 14), 0.1));
    }
    for (i, (x, y, z)) in [(-8.8, 2.4, 3.0), (-4.4, 9.2, 2.6), (8.2, 6.0, 2.8), (-8.0, -4.6, 2.2)].into_iter().enumerate() {
        o.extend(blades(cfg, p(x, y, 0.2), z, 6, SEED + 10 + i as u64));
    }
}

/// Trodden soil.
fn soil(x: f64, y: f64) -> f64 {
    0.42 + 0.12 * (0.8 * x + (0.7 * y).sin()).sin() + 0.09 * (1.2 * y - 0.5 * x).sin()
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let (_, h, r_top) = base_dims(DIAM);
    let at = UP * h;
    let mut o = vec![ground(h, r_top, 1.0, soil)];
    ground_things(&mut o, at, cfg);
    legs(&mut o, at, cfg);
    trunk(&mut o, at, cfg);
    face(&mut o, at, cfg);
    let hat = hat(&mut o, at, cfg);
    arms(&mut o, at, &hat, cfg);
    hatbox(&mut o, at, cfg);
    lid_and_mouse(&mut o, at, cfg);
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(finish(cfg, DIAM, 0.1, cfg.pick(0.0, 0.05), &parts(cfg))?, &[("top", TOP)])
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_part_is_attached() {
        crate::kits::gith::assert_whole(super::DIAM, super::parts);
    }
}

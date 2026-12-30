//! Sciapod (#2600), Medium, 25 mm base: the one-legged people of Pliny and the bestiaries, who lie on their backs and shade
//! themselves with their one huge foot. This one has held still so long that a bird has nested on the sole.
//! It lies along x, the head toward -x, the foot held level over chest and face with the toes beyond the head.
use crate::bases::base_dims;
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::legends::blades;
use crate::kits::sculpt::{boulder, finish, ground, vine};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Local, Op, Ring, Tube};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SEED: u64 = 2600;
/// Middle of the head over the base top, and where the face looks: up, past the foot, toward the viewer.
const HEAD: V3 = v(-6.4, 0.0, 3.6);
const FACE: V3 = v(0.25, -0.68, 0.69);
/// Top of the bird's head over the base top.
const TOP: f64 = 19.7;

/// Trunk in a belted tunic, hands behind the head. b: on the ground.
fn body(o: &mut Vec<Op>, b: &Local, cfg: &Cfg) {
    let ell = |c: V3, r: V3| Ellipsoid(b.p(c), r, b.r);
    o.push(add(ell(v(-2.6, 0.0, 2.6), v(3.0, 2.9, 2.4)), 0.3));
    o.push(add(ell(v(0.0, 0.0, 2.2), v(2.8, 2.5, 2.0)), 1.0));
    o.push(add(ell(v(2.5, 0.0, 2.3), v(2.6, 2.8, 2.3)), 0.8));
    // belt and the hem of the tunic
    o.push(add(Ring(b.p(v(1.2, 0.0, 2.1)), v(1.0, 0.0, 0.0), 2.3, 0.38), 0.08));
    o.push(add(ell(v(1.2, -2.6, 2.6), v(0.6, 0.45, 0.6)), 0.05));
    for y in [-2.0, -0.7, 0.7, 2.0] {
        o.push(add(Cone(b.p(v(2.6, y, 2.4)), b.p(v(4.9, 1.35 * y, 0.6)), 0.95, 0.7), 0.3));
    }
    // neck
    o.push(add(Cone(b.p(v(-4.4, 0.0, 3.0)), b.p(HEAD), 1.3, 1.2), 0.3));
    // elbows on the ground, fingers laced under the head
    for s in [-1.0, 1.0] {
        let arm = [v(-3.8, 2.3 * s, 3.0), v(-5.2, 5.5 * s, 1.0), v(-7.8, 1.8 * s, 2.0)];
        o.push(add(Tube::new(&arm.map(|q| b.p(q)), &[1.25, 0.95, cfg.r_haft(0.7)], true), 0.25));
        o.push(add(ell(v(-7.9, 1.6 * s, 2.3), v(0.9, 1.1, 0.8)), 0.15));
    }
}

/// The face: one eye open on the nest, one shut. x to its left, y toward the crown, z forward.
fn head(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let l = Local { c: at + HEAD, r: basis(FACE, v(-1.0, 0.0, 0.2)), s: 1.0 };
    let line = |q: &[V3], r: &[f64]| vine(&q.iter().map(|q| l.p(*q)).collect::<Vec<_>>(), r);
    o.push(add(l.ball(V3::default(), v(2.25, 2.5, 2.3)), 0.25));
    // nose
    o.push(add(l.cone(v(0.0, 0.2, 2.0), v(0.0, -0.35, 2.85), 0.42, 0.55), 0.15));
    // the open eye, looking up, with a raised brow
    o.push(sub(l.sphere(v(0.85, 0.55, 2.2), 0.55), 0.05));
    o.push(add(l.sphere(v(0.85, 0.55, 1.85), 0.52), 0.02));
    o.push(sub(l.sphere(v(0.85, 0.75, 2.4), cfg.pick(0.2, 0.26)), 0.02));
    o.push(add(line(&[v(0.3, 1.3, 2.0), v(0.95, 1.65, 1.85), v(1.6, 1.25, 1.65)], &[0.3, 0.36, 0.3]), 0.08));
    // the shut one
    let w = cfg.pick(0.17, 0.23);
    o.push(sub(line(&[v(-1.4, 0.6, 1.95), v(-0.85, 0.35, 2.25), v(-0.3, 0.6, 2.2)], &[w]), 0.03));
    // crooked mouth
    o.push(sub(line(&[v(-0.8, -1.15, 2.0), v(0.1, -1.3, 2.15), v(0.95, -0.85, 1.9)], &[w]), 0.03));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell(v(2.2 * s, 0.1, 0.0), v(0.5, 0.95, 0.75), M3::ID), 0.15));
    }
    // short beard and a mop of hair
    for x in [-1.0, -0.35, 0.35, 1.0] {
        o.push(add(l.cone(v(x, -1.75, 1.3), v(1.35 * x, -3.05, 1.2), 0.65, cfg.tip(0.3)), 0.3));
    }
    let mut g = Rng::new(SEED + 1);
    for i in 0..15 {
        let a = -2.3 + 4.6 * f64::from(i % 5) / 4.0;
        let back = 1.0 - 1.1 * f64::from(i / 5);
        let root = v(1.7 * a.sin(), 1.8 * a.cos(), back);
        let end = root * 1.45 + v(g.uniform(-0.3, 0.3), g.uniform(-0.2, 0.4), -0.5);
        o.push(add(l.cone(root, end, 0.75, cfg.tip(0.32)), 0.25));
    }
}

/// The one leg, straight up from the middle of the hips, and its foot, sole to the sky.
fn leg_and_foot(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let p = |q: V3| at + q;
    let leg = [v(2.6, 0.0, 2.8), v(4.6, 0.0, 7.6), v(3.6, 0.0, 12.6)];
    o.push(add(Tube::new(&leg.map(p), &[2.3, 1.7, 1.6], true), 0.7));
    o.push(add(Ellipsoid(p(v(4.6, -0.2, 7.6)), v(1.85, 1.8, 1.9), M3::ID), 0.6));
    // ragged trouser leg
    o.push(add(Ring(p(v(3.55, 0.0, 5.1)), v(0.38, 0.0, 0.92).unit(), 1.85, 0.4), 0.1));
    // heel, instep and ball
    o.push(add(Ellipsoid(p(v(3.5, 0.0, 13.5)), v(2.9, 2.9, 1.9), M3::ID), 0.9));
    o.push(add(Ellipsoid(p(v(0.0, 0.2, 14.1)), v(4.6, 3.7, 1.5), M3::ID), 1.2));
    o.push(add(Ellipsoid(p(v(-3.6, 0.0, 14.2)), v(3.0, 4.5, 1.55), M3::ID), 1.2));
    // five toes, the big one on the viewer's side
    let toes = [(-7.3, -3.0, 1.65), (-7.5, -0.8, 1.2), (-7.2, 0.9, 1.1), (-6.7, 2.45, 1.0), (-6.0, 3.8, 0.9)];
    for (x, y, r) in toes {
        o.push(add(Cone(p(v(x + 2.2, 0.85 * y, 14.2)), p(v(x, y, 14.6)), 0.85 * r, r), 0.25));
        // toenail, underneath where the sleeper sees it
        o.push(add(Ellipsoid(p(v(x - 0.2, y, 14.6 - 0.82 * r)), v(0.7 * r, 0.6 * r, 0.35), M3::ID), 0.03));
    }
    // wrinkles of the sole
    let w = cfg.pick(0.2, 0.26);
    for (x, z) in [(-4.4, 15.7), (2.0, 15.5)] {
        let crease = [v(x, -2.6, z - 0.3), v(x + 0.5, 0.0, z), v(x, 2.6, z - 0.3)];
        o.push(sub(vine(&crease.map(p), &[w]), 0.1));
    }
}

/// A nest on the sole, a plump bird sitting in it and two eggs.
fn nest(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let c = at + v(-0.8, 0.0, 15.7);
    o.push(add(Ellipsoid(c, v(2.9, 2.9, 0.65), M3::ID), 0.15));
    o.push(add(Ring(c + UP * 0.55, UP, 2.35, 0.7), 0.15));
    let mut g = Rng::new(SEED + 2);
    for i in 0..16 {
        let a = 6.283 * f64::from(i) / 16.0;
        let (out, along) = (v(a.cos(), a.sin(), 0.0), v(-a.sin(), a.cos(), 0.0));
        let from = c + out * 2.6 - along * 1.1 + UP * g.uniform(0.2, 0.9);
        let to = c + out * 2.9 + along * 1.2 + UP * g.uniform(0.3, 1.2);
        o.push(add(Cone(from, to, cfg.r_feature(0.32), cfg.tip(0.26)), 0.05));
    }
    for (x, y) in [(1.3, -0.9), (1.4, 0.8)] {
        o.push(add(Ellipsoid(c + v(x, y, 0.9), v(0.75, 0.65, 0.85), rot(0.0, 15.0 * y, 0.0)), 0.05));
    }
    // the bird faces the sleeper's head and the viewer
    let b = Local { c: c + v(-0.5, 0.0, 0.6), r: rot(0.0, 0.0, -55.0), s: 1.0 };
    o.push(add(b.ball(v(0.0, 0.3, 0.9), v(1.45, 1.9, 1.25)), 0.2));
    o.push(add(b.ball(v(0.0, -1.0, 2.3), v(1.05, 1.0, 1.05)), 0.4));
    o.push(add(b.cone(v(0.0, -1.8, 2.3), v(0.0, -2.9, 2.15), 0.45, cfg.tip(0.25)), 0.08));
    o.push(add(b.cone(v(0.0, 1.5, 1.2), v(0.0, 3.0, 2.3), 0.8, cfg.tip(0.35)), 0.3));
    for s in [-1.0, 1.0] {
        o.push(add(b.ell(v(1.2 * s, 0.6, 1.1), v(0.5, 1.4, 0.8), rot(15.0, 0.0, 0.0)), 0.1));
        o.push(sub(b.sphere(v(0.8 * s, -1.7, 2.65), cfg.pick(0.24, 0.3)), 0.02));
    }
}

/// A frog that has found the shade, sitting on the belly and looking out.
fn frog(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let b = Local { c: at + v(0.0, -0.5, 3.9), r: rot(0.0, 0.0, -10.0), s: 1.0 };
    o.push(add(b.ball(v(0.0, 0.2, 0.7), v(1.25, 1.3, 0.95)), 0.15));
    o.push(add(b.ball(v(0.0, -0.6, 1.4), v(1.15, 0.85, 0.7)), 0.3));
    for s in [-1.0, 1.0] {
        o.push(add(b.sphere(v(0.65 * s, -0.7, 2.0), 0.48), 0.1));
        o.push(sub(b.sphere(v(0.7 * s, -1.18, 2.05), cfg.pick(0.17, 0.22)), 0.02));
        o.push(add(b.ball(v(1.25 * s, 0.4, 0.4), v(0.65, 1.0, 0.65)), 0.1));
        o.push(add(b.cone(v(0.65 * s, -0.8, 1.0), v(0.75 * s, -1.3, 0.1), 0.38, 0.45), 0.1));
    }
    let w = cfg.pick(0.15, 0.2);
    o.push(sub(b.cone(v(-0.7, -1.45, 1.2), v(0.7, -1.45, 1.2), w, w), 0.02));
}

/// The one sandal, kicked off behind, and what grows round the resting place.
fn ground_things(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let s = Local { c: at + v(0.4, 7.4, 0.3), r: rot(0.0, 0.0, 6.0), s: 1.0 };
    o.push(add(s.ball(v(0.0, 0.0, 0.3), v(5.2, 2.2, 0.75)), 0.15));
    for x in [-2.6, 1.6] {
        let strap = [v(x, -1.8, 0.5), v(x + 0.2, 0.0, 2.3), v(x, 1.8, 0.5)];
        o.push(add(vine(&strap.map(|q| s.p(q)), &[cfg.r_feature(0.45)]), 0.12));
    }
    // the stone under the head and hands
    let mut g = Rng::new(SEED + 3);
    o.push(add(boulder(at + v(-7.9, 0.2, 0.3), v(2.1, 2.4, 1.6), &mut g, 18), 0.1));
    for (x, y, r) in [(6.8, -6.2, 1.3), (8.6, -3.6, 0.8), (-4.0, -8.8, 0.9)] {
        o.push(add(boulder(at + v(x, y, 0.2), v(r, 0.85 * r, 0.75 * r), &mut g, 14), 0.1));
    }
    for (i, (x, y, z)) in [(-7.6, -6.6, 3.0), (2.4, -9.2, 2.2), (8.6, 3.4, 3.2), (-8.0, 6.2, 2.8), (6.6, 7.4, 2.4)].into_iter().enumerate() {
        o.extend(blades(cfg, at + v(x, y, 0.2), z, 6, SEED + 10 + i as u64));
    }
}

/// Short grass, worn flat where the sciapod lies.
fn turf(x: f64, y: f64) -> f64 {
    let worn = (1.0 - (x / 9.0).powi(2) - (y / 5.0).powi(2)).max(0.0);
    0.5 + 0.13 * (0.9 * x + (0.6 * y).sin()).sin() + 0.09 * (1.1 * y - 0.4 * x).sin() - 0.2 * worn
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, h, r_top) = base_dims(DIAM);
    let at = UP * h;
    let mut o = vec![ground(h, r_top, 1.0, turf)];
    ground_things(&mut o, at, cfg);
    body(&mut o, &Local { c: at, r: M3::ID, s: 1.0 }, cfg);
    head(&mut o, at, cfg);
    frog(&mut o, at, cfg);
    leg_and_foot(&mut o, at, cfg);
    nest(&mut o, at, cfg);
    figure(finish(cfg, DIAM, 0.1, cfg.pick(0.0, 0.05), &o)?, &[("top", TOP)])
}

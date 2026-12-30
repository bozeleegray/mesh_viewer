//! Panotti (#2635), Medium, 25 mm base: the all-ears people of Pliny and the medieval travel books, who sleep wrapped in
//! their own ears. This one hears a cricket. It stands there in nightshirt and nightcap with a candle, a cork in one ear and
//! a slipper raised, and peers to its right; the cricket fiddles on the rim of its left ear.
use crate::bases::base_dims;
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::legends::blades;
use crate::kits::membrane::Sheet;
use crate::kits::sculpt::{boulder, disc, finish, ground, spline, vine};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Local, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SEED: u64 = 2635;
/// Middle of the head over the base top, and where the face looks: to its right, away from the cricket.
const HEAD: V3 = v(0.0, -0.4, 19.2);
const FACE: V3 = v(-0.36, -0.93, 0.04);
/// The hands: one with the slipper, one with the candle.
const SLIPPER: V3 = v(-7.6, -4.0, 20.4);
const CANDLE: V3 = v(4.4, -6.4, 12.0);
/// Highest point of the left ear's rim, where the cricket sits.
const PERCH: V3 = v(5.6, 0.9, 24.0);
/// Top of the cricket's feelers over the base top.
const TOP: f64 = 29.3;

/// One ear: the edge next to the body, the outer edge, both from the head to the free end, and how far it is cupped back.
struct Ear {
    inner: [V3; 6],
    outer: [V3; 6],
    cup: f64,
}

/// Hangs down on its left like a cloak; the end lies on the ground in front.
const LEFT: Ear = Ear {
    inner: [v(1.8, 0.4, 19.0), v(4.0, 2.2, 18.4), v(4.0, 3.5, 12.0), v(4.8, 3.4, 6.0), v(5.6, 1.4, 1.8), v(5.2, -3.4, 0.6)],
    outer: [v(1.8, 0.4, 20.6), PERCH, v(9.7, 1.4, 19.5), v(10.5, 1.6, 11.5), v(10.4, 0.4, 4.2), v(9.3, -4.4, 0.6)],
    cup: 1.4,
};
/// Hangs down on its right to the ground.
const RIGHT: Ear = Ear {
    inner: [v(-1.8, 0.4, 19.0), v(-4.0, 2.2, 18.2), v(-4.0, 3.5, 12.0), v(-4.2, 3.7, 6.5), v(-4.9, 3.6, 2.8), v(-6.4, 3.2, 0.6)],
    outer: [v(-1.8, 0.4, 20.6), v(-5.4, 1.1, 22.6), v(-9.5, 1.8, 18.4), v(-10.4, 2.0, 11.5), v(-9.8, 2.2, 5.0), v(-7.4, 3.0, 0.6)],
    cup: 1.3,
};

/// Skin between the edges, a thick rolled rim, veins that stand out on both sides.
fn ear(o: &mut Vec<Op>, at: V3, e: &Ear, cfg: &Cfg) {
    let (a, b) = (spline(&e.inner.map(|q| at + q), 5), spline(&e.outer.map(|q| at + q), 5));
    let t = cfg.pick(0.5, 0.65);
    o.push(add(Sheet::new(&a, &b, 0.0, v(0.0, e.cup, 0.0), t), 0.15));
    let end = a[a.len() - 1].lerp(b[b.len() - 1], 0.5);
    // the rim turns round the free end and runs up the inner edge
    let out = (b[b.len() - 1] - b[b.len() - 3]).unit();
    let around = [e.outer[4] + at, b[b.len() - 1], end + out * 0.8, a[a.len() - 1], e.inner[4] + at];
    o.push(add(Tube::new(&b, &vec![t + 0.22; b.len()], false), 0.12));
    o.push(add(vine(&around, &[t + 0.22, t + 0.22, t + 0.2, t + 0.12, t + 0.05]), 0.12));
    let n = a.len() - 1;
    for w in [0.25, 0.5, 0.75] {
        let line: Vec<V3> = (2..n - 3)
            .map(|i| {
                let u = i as f64 / n as f64;
                // the veins fan out from the root
                let w = 0.5 + (w - 0.5) * (0.4 + 1.4 * u).min(1.2);
                let sag = 4.0 * w * (1.0 - w) * (0.8 * std::f64::consts::PI * u).sin();
                a[i].lerp(b[i], w) + v(0.0, e.cup * sag, 0.0)
            })
            .collect();
        let r: Vec<f64> = (0..line.len()).map(|i| t + 0.26 - 0.2 * i as f64 / line.len() as f64).collect();
        o.push(add(Tube::new(&line, &r, false), 0.12));
    }
    // the root at the head
    let s = e.outer[1][0].signum();
    o.push(add(Cone(at + v(1.6 * s, 0.0, 19.7), at + v(3.9 * s, 1.2, 20.2), 1.35, 0.8), 0.4));
}

/// Bare right foot, slippered left one, and the shins.
fn legs(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let p = |x: f64, y: f64, z: f64| at + v(x, y, z);
    for s in [-1.0, 1.0] {
        o.push(add(Cone(p(1.7 * s, 0.1, 5.4), p(1.9 * s, 0.0, 1.0), 1.35, 1.0), 0.2));
    }
    o.push(add(Ellipsoid(p(-2.0, -1.2, 0.9), v(1.15, 2.3, 0.85), M3::ID), 0.35));
    for (i, x) in [-1.2, -1.85, -2.4, -2.95].into_iter().enumerate() {
        let i = i as f64;
        o.push(add(Sphere(p(x, -3.5 + 0.22 * i, 0.85 - 0.04 * i), 0.55 - 0.05 * i), 0.1));
    }
    let l = Local { c: p(2.1, -1.1, 0.4), r: rot(0.0, 0.0, 12.0), s: 1.0 };
    o.push(add(l.ball(v(0.0, 0.0, 0.7), v(1.45, 2.8, 1.1)), 0.15));
    o.push(add(l.ball(v(0.0, 0.0, 0.1), v(1.65, 3.0, 0.4)), 0.06));
    o.push(add(Ring(p(1.9, 0.0, 1.75), UP, 1.15, cfg.r_feature(0.38)), 0.08));
    o.push(add(l.sphere(v(0.0, -2.1, 1.7), 0.7), 0.06));
}

/// Nightshirt with a hem, folds, a collar and three buttons.
fn shirt(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let p = |x: f64, y: f64, z: f64| at + v(x, y, z);
    let r = |z: f64| 4.0 - 0.139 * (z - 4.2);
    o.push(add(disc(p(0.0, 0.0, 4.2), p(0.0, 0.0, 15.0), r(4.2), r(15.0), 0.5), 0.1));
    o.push(add(Ellipsoid(p(0.0, 0.0, 14.8), v(3.9, 2.6, 2.1), M3::ID), 0.6));
    o.push(add(Ring(p(0.0, 0.0, 4.6), UP, r(4.6) - 0.1, 0.42), 0.1));
    let w = cfg.pick(0.3, 0.36);
    for i in 0..9 {
        let a = (f64::from(i) * 40.0 + 20.0).to_radians();
        let q = |turn: f64, z: f64| p((r(z) + 0.05) * (a + turn).sin(), -(r(z) + 0.05) * (a + turn).cos(), z);
        let top = 9.5 + 1.6 * (2.3 * f64::from(i)).sin();
        o.push(sub(vine(&[q(0.0, 5.3), q(0.06, 7.2), q(0.0, top)], &[w, w, 0.12]), 0.25));
    }
    // neck and collar
    o.push(add(Cone(p(0.0, 0.0, 15.5), p(0.0, -0.2, 18.0), 1.4, 1.3), 0.3));
    o.push(add(Ring(p(0.0, -0.05, 16.7), UP, 1.6, 0.5), 0.1));
    for z in [10.6, 12.6, 14.6] {
        let y = if z > 14.0 { -2.65 } else { -r(z) };
        o.push(add(Ellipsoid(p(0.0, y, z), v(0.5, 0.35, 0.5), M3::ID), 0.04));
    }
}

/// The face: wide awake, bags under the eyes, a long nose, teeth clenched. x to its left, y toward the crown, z forward.
fn head(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let l = Local { c: at + HEAD, r: basis(FACE, UP), s: 1.0 };
    let line = |q: &[V3], r: &[f64]| vine(&q.iter().map(|q| l.p(*q)).collect::<Vec<_>>(), r);
    o.push(add(l.ball(V3::default(), v(2.4, 2.75, 2.4)), 0.25));
    o.push(add(l.ball(v(0.0, -1.6, 0.6), v(1.6, 1.2, 1.5)), 0.4));
    for s in [-1.0, 1.0] {
        let c = v(0.98 * s, 0.45, 1.75);
        o.push(sub(l.sphere(c, 1.0), 0.15));
        o.push(add(l.sphere(c, 0.86), 0.03));
        // both pupils far to its right, and up
        let look = v(-0.5, 0.3, 0.81).unit();
        o.push(sub(l.sphere(c + look * 0.92, cfg.pick(0.32, 0.37)), 0.02));
        let bag = [v(0.3 * s, -0.4, 2.35), v(1.0 * s, -0.75, 2.2), v(1.75 * s, -0.3, 1.75)];
        o.push(add(line(&bag, &[0.24, 0.36, 0.24]), 0.12));
        // brows down over the nose
        let brow = [v(0.35 * s, 1.2, 2.35), v(1.1 * s, 1.6, 2.0), v(1.85 * s, 1.55, 1.5)];
        o.push(add(line(&brow, &[0.38, 0.4, cfg.r_feature(0.3)]), 0.08));
    }
    o.push(add(l.cone(v(0.0, 0.3, 2.2), v(0.0, -0.7, 3.4), 0.42, 0.62), 0.15));
    // the mouth, and the clenched teeth in it
    o.push(sub(l.ell(v(0.0, -1.75, 2.15), v(1.05, 0.5, 0.6), M3::ID), 0.06));
    o.push(add(l.ell(v(0.0, -1.75, 1.6), v(0.95, 0.42, 0.5), M3::ID), 0.02));
    let w = cfg.pick(0.12, 0.16);
    for x in [-0.4, 0.0, 0.4] {
        o.push(sub(l.cone(v(x, -2.1, 2.12), v(x, -1.4, 2.12), w, w), 0.02));
    }
}

/// Nightcap with a rolled edge; the point falls forward on its right.
fn nightcap(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let p = |x: f64, y: f64, z: f64| at + v(x, y, z);
    let line = [p(0.0, 0.1, 21.1), p(-0.6, 0.0, 23.0), p(-2.2, -1.0, 24.3), p(-3.6, -2.3, 23.3), p(-3.9, -2.8, 21.9)];
    o.push(add(vine(&line, &[2.2, 1.85, 1.2, 0.8, cfg.r_haft(0.55)]), 0.15));
    let axis = v(-0.05, 0.14, 1.0).unit();
    o.push(add(Ring(p(0.0, 0.0, 21.35), axis, 2.1, 0.55), 0.08));
    o.push(add(Sphere(p(-3.95, -2.9, 21.3), 1.0), 0.05));
    let w = cfg.pick(0.16, 0.22);
    for (c, d, r) in [(line[1], v(-0.35, -0.15, 1.0), 1.85), (line[2], v(-0.85, -0.6, 0.1), 1.2)] {
        o.push(sub(Ring(c, d.unit(), r + 0.05, w), 0.08));
    }
}

/// Sleeves, hands, the slipper raised to strike and the candle.
fn arms(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let p = |x: f64, y: f64, z: f64| at + v(x, y, z);
    let (hit, light) = (at + SLIPPER, at + CANDLE);
    for (shoulder, elbow, hand) in [(p(-3.1, -0.3, 15.0), p(-7.2, -2.6, 15.6), hit), (p(3.1, -0.3, 15.0), p(5.4, -1.8, 11.2), light)] {
        o.push(add(Tube::new(&[shoulder, elbow], &[1.6, 1.3], true), 0.4));
        let cuff = elbow.lerp(hand, 0.5);
        o.push(add(Cone(elbow, cuff, 1.3, 1.45), 0.2));
        o.push(add(Ring(cuff, (hand - elbow).unit(), 1.15, 0.42), 0.08));
        o.push(add(Cone(cuff, hand, 0.8, 0.75), 0.1));
        o.push(add(Sphere(hand, 0.95), 0.15));
    }
    // slipper: x across, y out of the sole, z from heel to toe
    let s = Local { c: hit, r: basis(v(-0.12, 0.2, 0.97), v(-0.5, -0.85, 0.1)), s: 1.0 };
    o.push(add(s.ball(v(0.0, 0.2, 2.2), v(1.45, 0.5, 3.3)), 0.06));
    o.push(add(s.ball(v(0.0, -0.45, 3.5), v(1.35, 1.15, 1.9)), 0.12));
    o.push(sub(s.ball(v(0.0, -1.0, 1.6), v(0.8, 0.75, 1.0)), 0.12));
    o.push(add(s.sphere(v(0.0, -1.55, 4.2), 0.7), 0.06));
    for i in 0..3 {
        // fingers over the sole
        let z = -0.55 + 0.62 * f64::from(i);
        let finger = [v(-1.0, -0.3, z), v(-0.95, 0.7, z), v(0.3, 0.85, z)];
        o.push(add(vine(&finger.map(|q| s.p(q)), &[0.42, 0.4, 0.36]), 0.05));
    }
    // candlestick: a dish with a rim and a ring for the finger, the candle, drops of wax, the flame
    let c = light + v(0.0, -1.0, 0.9);
    o.push(add(disc(c - UP * 0.4, c + UP * 0.35, 1.7, 2.1, 0.15), 0.1));
    o.push(add(Ring(c + UP * 0.35, UP, 1.95, cfg.r_feature(0.35)), 0.05));
    o.push(add(Cone(c, c + UP * 3.4, 0.85, 0.75), 0.1));
    for (a, z) in [(0.6_f64, 2.2), (2.6, 1.5), (4.5, 2.6)] {
        let side = v(a.cos(), a.sin(), 0.0) * 0.75;
        o.push(add(Cone(c + side + UP * 3.3, c + side + UP * z, 0.3, 0.42), 0.06));
    }
    let flame = [c + UP * 3.7, c + v(0.1, 0.0, 4.9), c + v(0.45, 0.2, 6.5)];
    o.push(add(vine(&flame, &[0.5, 0.8, cfg.tip(0.26)]), 0.08));
}

/// The cork it has put in its right ear. It is far too small.
fn cork(o: &mut Vec<Op>, at: V3) {
    o.push(add(disc(at + v(-3.7, 1.4, 20.1), at + v(-4.0, -1.0, 20.2), 0.7, 0.95, 0.15), 0.05));
}

/// The cricket, upright on the rim of the left ear, fiddling.
fn cricket(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let l = Local { c: at + PERCH + UP * 0.4, r: rot(0.0, 0.0, -10.0), s: 1.0 };
    let thin = cfg.r_feature(0.32);
    let line = |q: &[V3], r: &[f64]| vine(&q.iter().map(|q| l.p(*q)).collect::<Vec<_>>(), r);
    o.push(add(l.ball(v(0.0, 0.2, 1.5), v(0.85, 0.85, 1.7)), 0.12));
    o.push(add(l.ball(v(0.0, -0.1, 3.3), v(0.85, 0.8, 0.8)), 0.1));
    // folded wings down the back
    o.push(add(l.ell(v(0.0, 0.85, 1.4), v(0.75, 0.4, 1.7), rot(-8.0, 0.0, 0.0)), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere(v(0.5 * s, -0.55, 3.55), 0.36), 0.03));
        o.push(add(line(&[v(0.35 * s, -0.2, 3.8), v(0.7 * s, 0.1, 4.3), v(1.2 * s, 0.6, 4.6)], &[thin, thin]), 0.05));
        // the big hind legs, knees up beside the body
        o.push(add(l.cone(v(0.6 * s, 0.3, 0.7), v(1.6 * s, 0.8, 2.4), 0.6, 0.4), 0.08));
        o.push(add(l.cone(v(1.6 * s, 0.8, 2.4), v(1.1 * s, 0.0, -0.5), 0.4, thin), 0.05));
    }
    let smile = [v(-0.35, -0.82, 3.1), v(0.0, -0.95, 2.95), v(0.35, -0.82, 3.1)];
    o.push(sub(line(&smile, &[cfg.pick(0.12, 0.16)]), 0.02));
    // fiddle under the chin, its neck in one hand, the bow in the other
    let out = v(0.93, -0.33, 0.12);
    let body = v(0.45, -0.95, 2.3);
    let m = basis(out, v(0.0, -1.0, 0.3));
    o.push(add(l.ell(body, v(0.72, 0.42, 0.65), m), 0.05));
    o.push(add(l.ell(body + out * 0.75, v(0.55, 0.4, 0.55), m), 0.05));
    o.push(add(l.cone(body, body + out * 2.5, thin, thin), 0.05));
    o.push(add(line(&[v(0.6, 0.0, 2.3), v(1.6, -0.3, 1.5), body + out * 2.1], &[0.36, thin, 0.36]), 0.06));
    let grip = v(-1.4, -1.3, 1.6);
    o.push(add(line(&[v(-0.6, 0.0, 2.3), v(-1.5, -0.4, 2.0), grip], &[0.36, thin, 0.4]), 0.06));
    o.push(add(l.cone(grip + v(-0.4, 0.05, -0.2), v(1.3, -1.6, 2.95), thin, thin), 0.04));
}

/// A mouse asleep on the end of the left ear: somebody can sleep.
fn mouse(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let l = Local { c: at + v(7.4, -2.9, 1.0), r: rot(0.0, 0.0, 25.0), s: 1.0 };
    o.push(add(l.ball(v(0.3, 0.3, 0.8), v(1.6, 1.35, 1.1)), 0.12));
    o.push(add(l.ball(v(-0.9, -0.9, 0.65), v(1.0, 0.85, 0.75)), 0.2));
    o.push(add(l.cone(v(-1.1, -1.1, 0.6), v(-1.0, -2.0, 0.4), 0.55, cfg.tip(0.28)), 0.1));
    for (x, y) in [(-1.5, -0.4), (-0.2, -0.7)] {
        o.push(add(l.ell(v(x, y, 1.35), v(0.58, cfg.pick(0.34, 0.5), 0.58), rot(0.0, 0.0, 10.0)), 0.06));
    }
    let tail = [v(1.6, 0.6, 0.3), v(1.7, -0.7, 0.2), v(0.7, -1.4, 0.2), v(-0.2, -1.8, 0.2)];
    o.push(add(vine(&tail.map(|q| l.p(q)), &[0.5, cfg.r_haft(0.45)]), 0.08));
}

/// The pillow it has left, with the dent of its head, stones and grass.
fn ground_things(o: &mut Vec<Op>, at: V3, cfg: &Cfg) {
    let l = Local { c: at + v(-5.9, -5.3, 1.2), r: rot(0.0, 0.0, -38.0), s: 1.0 };
    o.push(add(l.cuboid(V3::default(), v(2.8, 1.9, 0.55), 0.5, M3::ID), 0.1));
    o.push(add(l.ball(v(0.0, 0.0, 0.1), v(2.6, 1.8, 1.15)), 0.4));
    o.push(sub(l.ball(v(0.2, 0.0, 1.5), v(1.3, 1.0, 0.7)), 0.3));
    for (x, y) in [(-2.7, -1.8), (-2.7, 1.8), (2.7, -1.8), (2.7, 1.8)] {
        o.push(add(l.sphere(v(x, y, -0.1), 0.5), 0.1));
    }
    let mut g = Rng::new(SEED);
    for (x, y, r) in [(1.4, 8.4, 1.3), (3.4, 9.0, 0.8), (0.6, -9.2, 0.9)] {
        o.push(add(boulder(at + v(x, y, 0.2), v(r, 0.85 * r, 0.75 * r), &mut g, 14), 0.1));
    }
    for (i, (x, y, z)) in [(-3.0, 8.6, 3.0), (6.6, 7.2, 2.6), (3.0, -9.0, 2.2), (-9.6, -0.8, 2.4)].into_iter().enumerate() {
        o.extend(blades(cfg, at + v(x, y, 0.2), z, 6, SEED + 10 + i as u64));
    }
}

/// Short grass.
fn turf(x: f64, y: f64) -> f64 {
    0.45 + 0.13 * (0.9 * x + (0.7 * y).sin()).sin() + 0.09 * (1.2 * y - 0.4 * x).sin()
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let (_, h, r_top) = base_dims(DIAM);
    let at = UP * h;
    let mut o = vec![ground(h, r_top, 1.0, turf)];
    ground_things(&mut o, at, cfg);
    legs(&mut o, at, cfg);
    shirt(&mut o, at, cfg);
    ear(&mut o, at, &LEFT, cfg);
    ear(&mut o, at, &RIGHT, cfg);
    head(&mut o, at, cfg);
    nightcap(&mut o, at, cfg);
    arms(&mut o, at, cfg);
    cork(&mut o, at);
    cricket(&mut o, at, cfg);
    mouse(&mut o, at, cfg);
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

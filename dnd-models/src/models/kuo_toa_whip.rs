//! Kuo-toa Whip (#1062), Medium, 25 mm base: the pincer staff has caught a boot. Its owner got away, as the tracks show: one
//! print of a boot, one of a bare foot. The slimy glob on the other hand is ready, and looks back.
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::folk::{at, curve, H};
use crate::kits::kuo_toa::{self as kit, Stance};
use crate::kits::legends::floor;
use crate::kits::{orc, sculpt};
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const O: V3 = at(-0.6, 1.0, 0.5);
/// Staff: butt and the crotch of the pincer.
const STAFF: (V3, V3) = (at(-8.3, -3.6, -0.3), at(-7.3, -2.4, 20.8));
/// Middle of the open hand.
const HAND: V3 = at(5.8, -3.6, 13.0);

fn stance() -> Stance {
    let grip = STAFF.0 + (STAFF.1 - STAFF.0) * 0.55;
    Stance {
        o: O,
        lean: v(0.2, -0.7, 0.0),
        feet: [(v(-2.9, 1.7, 1.3), -20.0), (v(2.7, -0.9, 1.3), 12.0)],
        arms: [
            [v(-2.5, -0.4, 13.2), v(-4.9, 0.7, 10.2), grip + v(0.72, 0.96, -0.15) - O],
            [v(2.8, -0.4, 13.2), v(5.0, -0.9, 10.6), HAND + v(-0.65, 0.8, -0.1) - O],
        ],
        head: (v(0.55, -2.6, 17.5), rot(2.0, 0.0, 14.0)),
    }
}

/// The staff, and between the jaws of its pincer a boot.
fn pincer(cfg: &Cfg) -> Vec<Op> {
    let (a, c) = STAFF;
    let mut o = kit::shaft(cfg, a, c, 0.55, 5);
    o.push(add(Ellipsoid(c, v(1.3, 0.9, 0.95), M3::ID), 0.15));
    for s in [-1.0, 1.0] {
        let p = |x: f64, z: f64| c + v(s * x, 0.15, z);
        o.push(add(curve(&[c, p(1.9, 0.5), p(2.35, 2.2), p(1.2, 3.9)], &[0.8, 0.75, 0.66, cfg.pick(0.42, 0.52)]), 0.12));
        for (x, z, l) in [(2.05, 1.1, 1.0), (2.3, 2.3, 1.2)] {
            o.push(add(Cone(p(x, z), p(x - l, z + 0.1), cfg.r_feature(0.36), cfg.r_feature(0.24)), 0.06)); // teeth
        }
        for (x, z) in [(2.1, 0.9), (2.35, 2.0), (2.0, 3.1)] {
            o.push(add(Cone(p(x, z), p(x + 0.95, z + 0.45), cfg.r_feature(0.4), cfg.tip(0.2)), 0.1)); // spines
        }
    }
    let s = 0.72;
    let ground = c[2] + 0.45;
    let ankle = v(c[0], c[1] + 0.15, ground + 2.0 * s);
    let (boot, det, _) = orc::boot_ops(ankle, v(0.25, -1.0, 0.0), s, ground);
    o.extend(boot);
    o.extend(det);
    o.push(sub(Sphere(ankle + UP * (4.2 * s), 0.85 * s), 0.08)); // it is empty
    o
}

/// A lump of slime on the webbed hand, runny at its edges, with two eyes that look at the one who made it.
fn glob(cfg: &Cfg) -> Vec<Op> {
    let mut o = kit::splayed(cfg, HAND, rot(0.0, 0.0, -90.0) * rot(180.0, 0.0, 0.0));
    let c = HAND + v(0.35, -0.4, 1.35);
    o.push(add(Ellipsoid(c, v(1.75, 1.7, 1.25), M3::ID), 0.2));
    for (x, y, z, r) in [(-0.7, -0.7, 0.75, 0.75), (0.8, -0.5, 0.6, 0.7), (0.1, 0.8, 0.85, 0.85), (-1.1, 0.4, 0.2, 0.7), (0.2, -1.3, -0.1, 0.75)] {
        o.push(add(Sphere(c + v(x, y, z), r), 0.3));
    }
    for i in 0..5 {
        // it runs down between the fingers
        let (s, k) = (0.5 + 1.2 * f64::from(i)).sin_cos();
        let (p, l) = (c + v(1.45 * k, 1.4 * s, -0.4), 1.5 + 0.6 * (2.3 * f64::from(i)).sin());
        let q = p + v(0.25 * k, 0.25 * s, -l);
        o.push(add(curve(&[p, p + v(0.35 * k, 0.35 * s, -0.5 * l), q], &[0.6, cfg.pick(0.38, 0.5), cfg.pick(0.36, 0.5)]), 0.2));
        o.push(add(Sphere(q, cfg.pick(0.5, 0.6)), 0.12));
    }
    let d = v(-0.75, 0.35, 0.55).unit();
    for (x, y, h) in [(-0.2, 0.9, 2.1), (-0.5, -0.6, 1.9)] {
        let e = c + v(x, y, h);
        o.push(add(Cone(e - UP * 1.3, e, 0.45, 0.42), 0.15));
        o.push(add(Sphere(e, 0.62), 0.08));
        o.push(sub(Sphere(e + d * 0.68, 0.24), 0.03));
    }
    o
}

/// Which way the tracks lead at each print: place, heading in degrees from +x, and whether the foot has a boot.
const TRACKS: [(f64, f64, f64, bool); 3] = [(1.6, -8.4, -4.0, true), (5.2, -7.4, 14.0, false), (8.2, -5.2, 34.0, true)];

fn ground(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, kit::rock(cfg, 1071))];
    for (x, y, deg, boot) in TRACKS {
        let m = rot(0.0, 0.0, deg);
        let p = |a: f64, b: f64| at(x, y, 0.85) + m * v(a, b, 0.0);
        o.push(sub(Ellipsoid(p(0.45, 0.0), v(0.95, 0.68, 0.65), m), 0.08));
        o.push(sub(Ellipsoid(p(-0.95, 0.0), v(0.55, 0.52, 0.6), m), 0.08));
        if !boot {
            o.push(sub(Ellipsoid(p(-0.3, 0.12), v(0.8, 0.3, 0.55), m), 0.08));
            for i in 0..5 {
                let b = -0.62 + 0.31 * f64::from(i);
                o.push(sub(Sphere(p(1.62 - 0.45 * (b - 0.3).abs(), b) - UP * 0.22, cfg.pick(0.17, 0.2)), 0.03));
            }
        }
    }
    // stones, a puddle of slime under the glob
    for (x, y, r, i) in [(6.6, 5.2, 1.5, 0), (8.6, 3.2, 0.9, 1), (-6.6, 6.0, 1.2, 2), (-9.4, 2.0, 0.8, 3), (0.8, 9.0, 1.0, 4)] {
        o.push(add(crate::kits::folk::boulder(at(x, y, 0.5), v(r, 0.85 * r, 0.7 * r), rot(0.0, 0.0, 40.0 * f64::from(i)), 1072 + i as u64), 0.1));
    }
    for (x, y, r) in [(6.6, -2.2, 1.3), (7.9, -1.0, 0.8), (5.6, -0.7, 0.6)] {
        o.push(add(Ellipsoid(at(x, y, 0.55), v(r, 0.85 * r, 0.45), rot(0.0, 0.0, 180.0 * r / PI)), 0.2));
    }
    o
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let st = stance();
    let mut o = ground(cfg);
    let (body, marks) = kit::body(cfg, &st);
    o.extend(body);
    o.extend(pincer(cfg));
    let (a, b) = STAFF;
    o.extend(kit::grip(cfg, a + (b - a) * 0.55, (b - a).unit(), v(0.6, 0.8, 0.0), 1.0));
    o.extend(glob(cfg));
    o.extend(kit::dress(cfg, &st, &marks));
    o.extend(kit::head_and_crest(cfg, &st, &marks, kit::CREST));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let top = O[2] + stance().head.0[2] + 2.6 - H;
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg))?, &[("top", top)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }
}

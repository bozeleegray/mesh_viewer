//! Kuo-toa Monitor (#1062), Medium, 25 mm base: the trainer of beasts at work. The bone whip cracks and sparks overhead; what
//! really persuades the crab to sit up is the fish in the other hand.
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::common::{arclen, frames};
use crate::kits::dragon_lairs::{barnacle, starfish};
use crate::kits::folk::{at, boulder, curve, Local, H};
use crate::kits::folklore::{crab, fish};
use crate::kits::kuo_toa::{self as kit, Stance};
use crate::kits::legends::floor;
use crate::kits::sculpt;
use crate::kits::undead::spline;
use crate::sdf::{add, Cone, Ellipsoid, Op, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const O: V3 = at(0.4, 1.0, 0.5);
/// Wrist and elbow of the whip hand, from `O`.
const WHIP: [V3; 2] = [v(-5.9, -1.2, 18.0), v(-5.3, 0.7, 14.6)];
/// The hand that holds the fish by the tail.
const TREAT: V3 = at(5.9, -3.9, 13.2);

/// Middle and direction of the whip's handle, and where the ball of the hand lies on it.
fn handle() -> (V3, V3, V3) {
    let d = v(0.35, 0.75, 0.55).unit();
    let palm = v(0.15, 0.45, -0.85).perp(d);
    (O + WHIP[0] - palm * 1.2, d, palm)
}

fn stance() -> Stance {
    Stance {
        o: O,
        lean: v(0.0, 0.2, 0.0),
        feet: [(v(-3.1, -0.6, 1.3), -24.0), (v(2.5, 1.4, 1.3), 18.0)],
        arms: [[v(-2.6, 0.2, 13.2), WHIP[1], WHIP[0]], [v(2.6, 0.2, 13.2), v(4.9, -0.7, 10.8), TREAT + v(-0.72, 0.96, 0.0) - O]],
        head: (v(0.35, -1.7, 17.6), rot(6.0, 0.0, 24.0)),
    }
}

/// Backbone of something long, on a handle bound with cord: over the head, down behind the back and round on the ground.
fn whip(cfg: &Cfg) -> Vec<Op> {
    let (g, d, _) = handle();
    let end = g + d * 2.3;
    let r = cfg.r_haft(0.55);
    let mut o = vec![add(Cone(g - d * 2.0, end, r, r), 0.0), add(Sphere(g - d * 2.1, 0.8), 0.1)];
    let line = spline(
        &[
            end, at(-3.4, 4.2, 24.6), at(0.0, 6.8, 25.4), at(3.4, 8.0, 21.0), at(4.4, 8.6, 14.0), at(3.4, 8.8, 6.6),
            at(0.6, 9.2, 1.9), at(-3.4, 8.7, 1.1), at(-6.8, 6.4, 1.1), at(-8.8, 3.2, 1.1), at(-9.0, 0.6, 1.1),
        ],
        10,
    );
    let n = line.len();
    let core = cfg.r_haft(0.42);
    o.push(add(Tube::new(&line, &vec![core; n], true), 0.1));
    let s = arclen(&line);
    let (t, u, w) = frames(&line);
    let step = cfg.pick(1.3, 1.7);
    let count = (s[n - 1] / step) as usize;
    for i in 1..=count {
        let k = s.partition_point(|&q| q < step * i as f64).min(n - 1);
        // smaller and smaller vertebrae
        let q = 1.0 - 0.35 * i as f64 / count as f64;
        let p = line[k];
        o.push(add(Ellipsoid(p, v(0.78, 0.78, 0.42) * q, M3([u[k], w[k], t[k]])), 0.06));
        for (a, l) in [(90.0f64, 1.35), (215.0, 1.0), (325.0, 1.0)] {
            let e = u[k] * a.to_radians().cos() + w[k] * a.to_radians().sin();
            o.push(add(Cone(p, p + (e + t[k] * 0.35).unit() * (l * q), cfg.r_feature(0.32), cfg.r_feature(0.2)), 0.05));
        }
        // sparks jump off the part that is in the air
        if i % 4 == 2 && p[2] > H + 8.0 {
            let e = if i % 8 == 2 { u[k] } else { -u[k] };
            let e = (e + v(p[0], p[1] - 3.0, 0.0) * 0.06).unit();
            let f = cfg.r_feature(0.32);
            let zig = [p, p + e * 1.3 + t[k] * 0.7, p + e * 1.5 - t[k] * 0.4, p + e * 2.9 + t[k] * 0.3];
            o.push(add(Tube::new(&zig, &[1.25 * f, 1.15 * f, f, 0.8 * f], true), 0.04));
        }
    }
    // the tip bone, sharp
    let (e, d) = (line[n - 1], t[n - 1]);
    o.push(add(Cone(e, e + d * 1.6, 0.5, cfg.tip(0.2)), 0.08));
    o
}

/// A crab on its rock, claws up, and the fish over it.
fn lesson(cfg: &Cfg) -> Vec<Op> {
    let p = at(5.5, -6.3, 0.0);
    let mut o = vec![add(boulder(p + UP * 0.4, v(3.0, 2.7, 1.1), rot(0.0, 0.0, 20.0), 1081), 0.08)];
    o.extend(crab(cfg, &Local(p + UP * 1.45, rot(-8.0, 0.0, 14.0), 1.2)));
    // head down, its tail in the fist
    let m = M3([v(1.0, 0.0, 0.0), UP, v(0.0, -1.0, 0.0)]);
    o.extend(fish(cfg, &Local(TREAT - UP * 2.2, m, 1.05), 0.0));
    o
}

fn ground(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, kit::rock(cfg, 1082))];
    for (x, y, r, i) in [(-7.6, -5.6, 1.4, 0), (-5.9, -7.4, 0.9, 1), (8.8, 2.6, 1.2, 2), (9.4, 4.8, 0.8, 3)] {
        o.push(add(boulder(at(x, y, 0.5), v(r, 0.85 * r, 0.75 * r), rot(0.0, 0.0, 50.0 * f64::from(i)), 1083 + i as u64), 0.1));
    }
    for (x, y, z, r) in [(-7.9, -5.4, 1.2, 0.55), (-7.0, -6.1, 1.15, 0.45), (8.7, 2.9, 1.1, 0.5)] {
        if cfg.fdm {
            o.push(add(Cone(at(x, y, z), at(x, y, z + 0.6), 1.2 * r, 0.8 * r), 0.06));
        } else {
            o.extend(barnacle(at(x, y, z), UP, r));
        }
    }
    o.extend(starfish(cfg, at(-1.4, -7.6, 0.65), UP, 1.7, 0.4));
    // bones of earlier lessons
    for (x, y, a) in [(1.4, -9.4, 0.4f64), (-3.6, -9.6, 2.2)] {
        let d = v(a.cos(), a.sin(), 0.0);
        let c = at(x, y, 0.75);
        o.push(add(curve(&[c - d * 1.1, c + d * 1.1], &[cfg.pick(0.36, 0.5)]), 0.05));
        for s in [-1.0, 1.0] {
            o.push(add(Sphere(c + d * (1.15 * s) + d.cross(UP) * 0.25, 0.42), 0.05));
            o.push(add(Sphere(c + d * (1.15 * s) - d.cross(UP) * 0.25, 0.42), 0.05));
        }
    }
    o
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let st = stance();
    let mut o = ground(cfg);
    let (body, marks) = kit::body(cfg, &st);
    o.extend(body);
    o.extend(whip(cfg));
    let (g, d, palm) = handle();
    o.extend(kit::grip(cfg, g, d, palm, 1.0));
    o.extend(lesson(cfg));
    o.extend(kit::grip(cfg, TREAT, UP, v(-0.6, 0.8, 0.0), -1.0));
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

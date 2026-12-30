//! Pixie (#1071), Tiny, on a 25 mm base: the cat was hunting her. Now it sleeps, and she asks for quiet. She stands on a toadstool, a
//! finger at her lips, and the last of the dust runs from her other hand onto the cat.
use crate::geom::{rot, v, V3, UP};
use crate::kits::faces::Woman;
use crate::kits::folk::{at, sleeping_cat, Local, H};
use crate::kits::fungus::toadstool;
use crate::kits::legends::{blades, floor, soil};
use crate::kits::pixie::{self, S};
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt::{self, disc};
use crate::sdf::{add, Cone, Ellipsoid, Op, Ring};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
/// Top of the toadstool, and its middle.
const CAP: f64 = 8.6;
const STEM: [f64; 2] = [0.4, 4.4];
const FEET: [V3; 2] = [at(-0.6, 4.6, CAP + 0.75), at(1.5, 3.4, CAP + 0.7)];
const RIGHT: V3 = at(-4.6, -1.0, CAP + 11.2);

fn joints() -> Joints {
    let mut pose = Pose {
        scale: S,
        pelvis: at(0.2, 3.6, CAP + 8.6),
        pelvis_rot: v(6.0, 6.0, 0.0),
        chest_rot: v(8.0, -10.0, -6.0),
        head_rot: v(10.0, 8.0, 0.0),
        head_scale: 1.42,
        span_mul: 0.86,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(RIGHT, RIGHT),
        elbow_pole: Sides(v(-0.8, 0.5, -0.6), v(1.0, 0.1, -0.8)),
        toe: Sides(v(-0.5, -1.0, 0.0), v(0.5, -1.0, 0.0)),
        ..Pose::default()
    };
    // the left hand at her lips
    pose.hand.1 = pose.solve().on_head(v(0.55, -3.0, -2.5));
    pose.solve()
}

fn pixie(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pixie::body(cfg, j, [-UP, -UP]);
    o.extend(pixie::petals(cfg, j, 0.5));
    o.extend(pixie::wings(cfg, j, v(6.0, 2.2, 6.2), v(5.6, 2.4, -2.6)));
    let w = Woman {
        look: (-0.05, -0.12),
        brows: [0.26, 0.26],
        nose: (0.42, 0.2),
        broad: 1.0,
        mouth: [[-0.3, -2.02, -1.32], [-0.1, -2.14, -1.34], [0.1, -2.14, -1.34], [0.3, -2.02, -1.32]],
    };
    o.extend(pixie::head(cfg, j, &w, 7));
    // the finger, and the fist below it
    let l = Local(j.head, j.rh, j.hs);
    let h = j.hand[1.0];
    o.push(add(Ellipsoid(h, V3::splat(0.78), rot(0.0, 0.0, 0.0)), 0.15));
    let r = cfg.pick(0.32, 0.5);
    o.push(add(Cone(h, l.p(0.05, -2.3, -0.95), r, r), 0.06));
    o
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let j = joints();
    let mut o = vec![floor(DIAM, soil(cfg, 1071))];
    // the toadstool
    let c = at(STEM[0], STEM[1], 0.0);
    o.push(add(Cone(c, c + UP * (CAP - 1.4), 1.9, 1.35), 0.4));
    o.push(add(Ellipsoid(c + UP * 0.6, v(2.6, 2.6, 1.1), rot(0.0, 0.0, 0.0)), 0.5));
    o.push(add(disc(c + UP * (CAP - 4.0), c + UP * (CAP - 3.2), 2.1, 1.5, 0.2), 0.1));
    let (rx, rz) = (5.2, 2.0);
    let k = c + UP * (CAP - rz);
    o.push(add(Ellipsoid(k, v(rx, rx, rz), rot(0.0, 0.0, 0.0)), 0.3));
    o.push(add(Ring(k - UP * 0.1, UP, rx - 0.4, cfg.pick(0.45, 0.6)), 0.15));
    for i in 0..cfg.choose(24, 14) {
        // gills
        let (s, x) = (TAU * f64::from(i) / f64::from(cfg.choose(24, 14))).sin_cos();
        let d = v(x, s, 0.0);
        let t = cfg.pick(0.3, 0.5);
        o.push(add(Cone(k + d * 1.3 - UP * 1.95, k + d * 4.5 - UP * 0.75, t, t), 0.1));
    }
    for (a, q, r) in [(0.4, 0.7, 0.75), (1.5, 0.78, 0.6), (2.5, 0.62, 0.8), (3.5, 0.8, 0.65), (4.4, 0.68, 0.7), (5.4, 0.8, 0.6)] {
        let (s, x) = f64::sin_cos(a);
        let p = k + v(rx * q * x, rx * q * s, rz * f64::sqrt(1.0 - q * q));
        o.push(add(Ellipsoid(p, v(r, r, 0.36), crate::geom::basis(v(q * x / rx, q * s / rx, f64::sqrt(1.0 - q * q) / rz), v(0.3, 1.0, 0.0))), 0.06));
    }
    toadstool(cfg, at(-6.0, 6.2, 0.2), v(-0.2, 0.1, 1.0), 1.6, 2.8, 3, &mut o);
    toadstool(cfg, at(-7.6, 3.4, 0.2), v(-0.3, -0.1, 1.0), 1.2, 1.9, 5, &mut o);
    o.extend(pixie(cfg, &j));
    let cat = Local(at(0.6, -6.6, 0.3), rot(0.0, 0.0, -6.0), 1.15);
    o.extend(sleeping_cat(cfg, &cat));
    // open hand, and the dust that runs from it in two turns onto the cat's head
    let h = j.hand[-1.0];
    o.extend(crate::kits::pose::open_hand(cfg, h, v(-0.5, -0.8, -0.35), v(-0.2, -0.4, 1.0), 0.68, 1.0));
    let line = [h + v(0.0, -0.3, 0.2), at(-6.4, -3.4, CAP + 9.0), at(-5.4, -6.4, CAP + 5.6), at(-1.8, -7.4, CAP + 2.6), at(0.6, -5.2, CAP - 0.4), at(-0.6, -5.0, CAP - 3.2), cat.p(-1.3, -1.1, 1.6)];
    o.extend(pixie::dust(cfg, &line, [0.46, 0.62], &[0.3, 0.52, 0.72]));
    o.extend(blades(cfg, at(8.0, 3.6, 0.3), 3.4, 6, 11));
    o.extend(blades(cfg, at(-8.6, -3.4, 0.3), 2.8, 5, 12));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(sculpt::finish(cfg, DIAM, 0.085, 0.0, &parts(cfg))?, &[("top", joints().crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], RIGHT), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }
}

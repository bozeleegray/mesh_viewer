//! Pixie Wonderbringer (#1071), Tiny, on a 25 mm base: a wizard meant to catch her. He is a rabbit now. She laughs on top of a whirl of
//! faerie dust, a star on her wand, and he looks at his paws. The hat still fits, between the ears.
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::animal_lord::{butterfly, rabbit};
use crate::kits::faces::Woman;
use crate::kits::folk::{at, curve, grip, Local, H};
use crate::kits::gith::{coil, strands};
use crate::kits::legends::{blades, floor, soil};
use crate::kits::pixie::{self, S};
use crate::kits::pose::{open_hand, Joints, Pose, Sides};
use crate::kits::sculpt::{self, disc};
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
/// Axis and height of the whirl.
const EYE: V3 = at(-1.4, 4.0, 0.0);
const TOP: f64 = 12.6;
const FEET: [V3; 2] = [at(-1.6, 3.9, TOP + 1.3), at(1.0, 6.2, TOP + 5.6)];
const RIGHT: V3 = at(-4.4, -0.7, TOP + 10.0);
const LEFT: V3 = at(4.4, 1.6, TOP + 17.0);

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(-0.8, 3.7, TOP + 9.4),
        pelvis_rot: v(8.0, -6.0, 0.0),
        chest_rot: v(-4.0, 12.0, -10.0),
        head_rot: v(8.0, -10.0, 8.0),
        head_scale: 1.42,
        span_mul: 0.86,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(RIGHT, LEFT),
        elbow_pole: Sides(v(-0.9, 0.4, -0.6), v(1.0, 0.4, -0.3)),
        toe: Sides(v(0.1, -0.35, -1.0), v(0.3, 0.7, -0.7)),
        ..Pose::default()
    }
    .solve()
}

fn pixie(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pixie::body(cfg, j, [v(0.0, 1.0, -0.3), v(0.0, 0.7, 0.7)]);
    o.extend(pixie::petals(cfg, j, 1.0));
    o.extend(pixie::wings(cfg, j, v(6.4, 1.8, 5.8), v(5.8, 2.0, -3.0)));
    let w = Woman {
        look: (-0.08, -0.1),
        brows: [0.3, 0.3],
        nose: (0.42, 0.2),
        broad: 1.04,
        mouth: [[-0.6, -1.9, -1.15], [-0.2, -2.16, -1.38], [0.2, -2.16, -1.38], [0.6, -1.9, -1.15]],
    };
    o.extend(pixie::head(cfg, j, &w, 9));
    o.extend(crate::kits::city::talking(cfg, &Local(j.head, j.rh, 0.98 * j.hs), 0.52, 0.36)); // she laughs
    o.extend(open_hand(cfg, j.hand[1.0], v(0.5, 0.0, 1.0), v(0.0, -1.0, 0.2), 0.68, 1.2));
    o
}

/// The whirl: a core and three strands that open toward the ground, butterflies on it.
fn whirl(cfg: &Cfg) -> Vec<Op> {
    let (z0, z1) = (H - 0.2, H + TOP + 0.6);
    let mut o = strands(cfg, EYE, [2.7, 0.55], [z0, z1], 1.6, 3, [0.62, 0.5]);
    o.push(add(Cone(EYE - UP * 0.3, EYE + UP * (TOP + 0.4), 2.1, cfg.pick(0.62, 0.7)), 0.3));
    let line = coil(EYE, [3.0, 1.1], [z0 + 1.0, z1 - 1.0], 1.6, 60.0);
    for (i, p) in line.iter().enumerate().step_by(2) {
        o.push(add(Cone(*p, EYE.with_z(p[2]), cfg.pick(0.45, 0.55), 0.6), 0.2));
        if i % 4 == 0 {
            o.push(add(Sphere(*p, 0.62), 0.05));
        }
    }
    for (z, a) in [(3.4, 200.0), (7.4, 330.0), (9.6, 110.0)] {
        let (s, c) = f64::to_radians(a).sin_cos();
        let d = v(c, s, 0.0);
        let r = 2.1 + (0.62 - 2.1) * z / TOP;
        o.push(add(Cone(EYE + UP * z, EYE + UP * z + d * (r + 0.9), 0.6, 0.5), 0.15));
        o.extend(butterfly(cfg, EYE + UP * z + d * (r + 1.0), UP - d * 0.2, d, 2.3));
    }
    o
}

/// The wizard: spectacles, his staff, his robe round his feet.
fn wizard(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(3.6, -5.4, 0.5), rot(0.0, 0.0, 14.0), 0.98);
    let mut o = rabbit(cfg, &l);
    // hat between the ears
    let h = Local(l.p(0.0, -0.75, 5.65), l.r * rot(-10.0, 9.0, 0.0), l.s);
    let t = cfg.pick(0.3, 0.46);
    o.push(add(h.disc([0.0, 0.0, -t], [0.0, 0.0, t], 1.95, 1.95, 0.15), 0.06));
    o.push(add(h.cone([0.0, 0.0, 0.0], [0.0, 0.1, 2.2], 1.2, 0.72), 0.1));
    o.push(add(h.tube(&[[0.0, 0.1, 2.1], [0.2, 0.2, 3.3], [0.9, 0.3, 3.9]], &[0.72, 0.52, cfg.pick(0.32, 0.5)]), 0.08));
    o.push(add(Ring(h.p(0.0, 0.0, 0.5), h.dir(0.0, 0.0, 1.0), 1.12, cfg.pick(0.3, 0.42)), 0.05));
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            o.push(add(Ring(l.p(0.5 * s, -1.75, 5.12), l.dir(0.5 * s, -1.0, 0.1), 0.46, 0.3), 0.04));
        }
    }
    // the robe has slid down
    for (i, (r, z)) in [(2.9, 0.15), (2.45, 0.75), (2.05, 1.3)].into_iter().enumerate() {
        let p: Vec<[f64; 3]> = (0..=24)
            .map(|k| {
                let (s, c) = (TAU * f64::from(k) / 24.0).sin_cos();
                let q = r + 0.28 * (5.0 * TAU * f64::from(k) / 24.0 + 1.7 * i as f64).sin();
                [q * s, 0.25 - q * c, z + 0.12 * (7.0 * s).sin()]
            })
            .collect();
        o.push(add(l.tube(&p, &[0.62]), 0.25));
    }
    o.push(add(l.disc([0.0, 0.25, -0.4], [0.0, 0.25, 1.1], 2.8, 1.9, 0.3), 0.3));
    // the staff he leans on
    let r = cfg.r_haft(0.42);
    let (a, b) = (l.p(-1.0, -2.0, -0.4), l.p(-0.75, -1.7, 7.2));
    o.push(add(Cone(a, b, r, r), 0.08));
    o.push(add(Cone(l.p(-0.35, -1.7, 3.0), a.lerp(b, 0.45), 0.42, 0.55), 0.1));
    o.push(add(crate::kits::folklore::scroll(cfg, b + UP * 0.8, M3([v(0.0, 0.0, -1.0), v(1.0, 0.0, 0.0), v(0.0, -1.0, 0.0)]), 0.95, 0.9, 1.0, 0.42).prim, 0.06));
    o
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let j = joints();
    let mut o = vec![floor(DIAM, soil(cfg, 1072))];
    o.extend(whirl(cfg));
    o.extend(pixie(cfg, &j));
    o.extend(wizard(cfg));
    // wand with its star, the spell on its way to the hat
    let h = j.hand[-1.0];
    let d = v(0.3, -1.0, -0.12).unit();
    let r = cfg.r_haft(0.4);
    let tip = h + d * 3.8;
    o.push(add(Cone(h - d * 1.0, tip, r, r), 0.05));
    o.extend(grip(cfg, h, d, v(-0.6, 0.1, 1.0), r, 0.68, 1.0));
    o.extend(pixie::star(cfg, tip, 1.9));
    let e = at(3.7, -5.6, 9.6);
    o.extend(pixie::dust(cfg, &[tip, at(-5.6, -6.8, TOP + 7.4), at(-3.6, -8.2, TOP + 4.0), at(0.6, -8.0, TOP + 1.2), at(3.6, -6.6, TOP - 1.0), e], [0.46, 0.55], &[0.3, 0.6]));
    // his book, face down
    let k = Local(at(-5.0, -6.4, 1.0), rot(0.0, 0.0, 32.0), 1.0);
    o.extend(crate::kits::folk::book(cfg, &k, [1.9, 2.4, 0.7]));
    o.push(sub(Ring(k.p(0.1, 0.0, 0.72), UP, 0.95, cfg.pick(0.16, 0.24)), 0.03));
    o.extend(blades(cfg, at(8.8, 2.4, 0.3), 3.2, 6, 21));
    let c = at(6.4, 6.2, 0.2);
    o.push(add(disc(c, c + UP * 1.4, 0.7, 0.6, 0.1), 0.2));
    o.push(add(Ellipsoid(c + UP * 1.9, v(1.6, 1.6, 0.9), M3::ID), 0.1));
    o.push(add(curve(&[at(-8.6, 1.4, 0.3), at(-7.0, 0.6, 1.0), at(-5.4, 1.6, 0.4)], &[0.6]), 0.2)); // root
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
        for (a, b) in [(j.hand[-1.0], RIGHT), (j.hand[1.0], LEFT), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }
}

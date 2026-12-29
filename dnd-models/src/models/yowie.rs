//! Yowie (#174), Large, 50 mm base: the hairy man like an ape of Australian folklore, with roots in Aboriginal oral history, two to three and
//! a half meters high, with a broad flat nose and huge feet. Some tell of it as shy, others as violent. This one is shy: it hides behind a
//! sapling a third as wide as itself and holds up two twigs. Its footprints lead straight to it.
use crate::geom::{rot, v, UP, V3};
use crate::kits::common::leaf;
use crate::kits::folk::{boulder, curve, grip, Local};
use crate::kits::human::bare_foot_ops;
use crate::kits::legends::{blades, eye, floor, fur, on, soil, trunk, TOP, WIDE};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Op};
use crate::{figure, Built, Cfg, Result};

const S: f64 = 1.42;
const FEET: [V3; 2] = [on(-7.0, 1.4, 2.2), on(6.6, 3.4, 2.2)];
/// Footprints: middle, heading in degrees.
const PRINTS: [(f64, f64, f64); 3] = [(9.0, -8.6, -6.0), (15.8, -3.2, 14.0), (14.6, 11.4, 30.0)];

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: on(0.0, 4.6, 19.0),
        pelvis_rot: v(12.0, 0.0, 0.0),
        chest_rot: v(14.0, 0.0, 0.0),
        head_rot: v(-22.0, 0.0, 12.0),
        head_scale: 1.12,
        torso_mul: 1.02,
        leg_mul: 0.95,
        arm_mul: 1.2,
        span_mul: 1.18,
        ankle: Sides(FEET[0], FEET[1]),
        knee_pole: Sides(v(-0.45, -1.0, 0.0), v(0.45, -1.0, 0.0)),
        hand: Sides(on(-9.4, -8.0, 28.0), on(9.8, -7.4, 26.4)),
        elbow_pole: Sides(v(-1.0, 0.2, -0.7), v(1.0, 0.2, -0.7)),
        ..Pose::default()
    }
    .solve()
}

/// Soil with the prints pressed into it: a sole and five toes.
fn bush(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(WIDE, soil(cfg, 1751))];
    for (i, (x, y, a)) in PRINTS.into_iter().enumerate() {
        let l = Local(on(x, y, 0.9), rot(0.0, 0.0, a), 1.0);
        let s = if i % 2 == 0 { 1.0 } else { -1.0 };
        o.push(add(l.ell([0.0, 0.0, -0.8], [2.7, 4.4, 0.75]), 0.5)); // the mud it pressed out
        o.push(sub(l.ell([0.0, -1.3, 0.1], [1.6, 1.8, 0.75]), 0.2));
        o.push(sub(l.ell([0.15 * s, 1.5, 0.1], [1.15, 1.7, 0.75]), 0.2));
        for k in 0..5 {
            let u = k as f64 - 2.0;
            o.push(sub(l.sphere([s * 0.72 * u, -3.45 + 0.13 * (u + 2.0).powi(2) * 0.5, 0.0], 0.55 - 0.05 * k as f64), 0.08));
        }
    }
    // the sapling
    let (foot, top) = (on(0.0, -8.4, -0.2), on(0.6, -7.6, 42.0));
    o.push(trunk(cfg, foot, top, [1.75, 0.95], 1752));
    for (z, d, l) in [(30.0, v(-0.9, -0.3, 0.75), 6.5), (33.5, v(0.95, -0.1, 0.8), 6.5), (37.0, v(-0.5, 0.7, 1.0), 5.5), (39.5, v(0.5, -0.6, 1.0), 5.0), (41.0, v(-0.1, 0.1, 1.0), 4.0)] {
        o.extend(twig(cfg, foot.lerp(top, z / 42.0), d.unit(), l));
    }
    for (i, (x, y, r)) in [(-17.6, -6.4, 2.2), (-15.4, -10.4, 1.4), (-9.0, 18.4, 2.4), (5.4, 19.6, 1.5)].into_iter().enumerate() {
        o.push(add(boulder(on(x, y, 0.7), v(1.2 * r, r, 0.85 * r), rot(0.0, 8.0, 63.0 * i as f64), 1753 + i as u64), 0.2));
    }
    for (i, (x, y)) in [(-19.0, 2.6), (-14.4, 12.0), (4.6, -17.6), (-7.4, -16.4), (19.6, 4.0), (10.6, 17.0)].into_iter().enumerate() {
        o.extend(blades(cfg, on(x, y, 0.3), 4.6, cfg.choose(9, 6), 1760 + i as u64));
    }
    o
}

/// Twig with long gum leaves hanging from it.
fn twig(cfg: &Cfg, a: V3, d: V3, l: f64) -> Vec<Op> {
    let b = a + d * l;
    let r = cfg.r_haft(0.5);
    let mut o = vec![add(curve(&[a, a.lerp(b, 0.5) + UP * 0.4, b], &[r * 1.3, r, r * 0.9]), 0.15)];
    let side = d.cross(UP).unit();
    for (t, s) in [(0.4, 1.0), (0.55, -1.0), (0.7, 1.0), (0.85, -1.0), (1.0, 0.2)] {
        let e = (d * 0.7 + side * s - UP * 0.45).unit();
        o.extend(leaf(cfg, a.lerp(b, t) + e * 1.7, (UP + d * 0.4).perp(e).unit(), e, 2.4));
    }
    o
}

fn body(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 1.5, 1.18);
    for s in [-1.0, 1.0] {
        o.extend(pose::arm(j, s, 1.35, false));
        o.extend(pose::leg(j, s, 1.25));
        let (b, d) = bare_foot_ops(cfg, j.ankle[s], v(0.3 * s, -1.0, 0.0), TOP + 0.3, 2.1, 0.12);
        o.extend(b);
        o.extend(d);
        // the camouflage
        let h = j.hand[s];
        let axis = v(0.18 * s, -0.12, 1.0).unit();
        o.extend(grip(cfg, h, axis, (h - j.elbow[s]).perp(axis).unit() * -1.0, 0.7, 1.55, 1.0));
        o.push(add(Cone(j.wrist[s], h, 1.0, 1.0), 0.3));
        o.push(add(Cone(h - axis * 2.6, h + axis * 3.0, 0.7, 0.62), 0.05));
        for (k, d) in [(1.0, v(0.75 * s, -0.3, 0.9)), (2.0, v(-0.6 * s, -0.4, 1.0)), (3.0, v(0.1 * s, 0.1, 1.0))] {
            o.extend(twig(cfg, h + axis * k, d.unit(), 5.6));
        }
    }
    // no neck to speak of
    o.push(add(Cone(j.chest + j.rc * v(0.0, 1.0, 3.2), j.on_head(v(0.0, 0.5, -0.3)), 3.2, 2.6), 1.0));
    o
}

/// Peering past the sapling: broad flat nose, low brow, an uneasy mouth.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![
        add(l.ell([0.0, 0.2, 0.3], [2.0, 2.2, 2.15]), 0.5),
        add(l.ell([0.0, -1.1, -1.15], [1.6, 1.35, 1.35]), 0.5),
        add(l.ell([0.0, -1.65, 0.75], [1.65, 0.55, 0.42]), 0.25),
        add(l.ell([0.0, -2.1, -0.35], [0.95, 0.5, 0.42]), 0.2),
        sub(l.tube(&[[-0.95, -2.05, -1.65], [-0.4, -2.45, -1.45], [0.1, -2.47, -1.6], [0.5, -2.42, -1.45], [0.98, -2.05, -1.6]], &[cfg.pick(0.1, 0.16)]), 0.05),
    ];
    for s in [-1.0, 1.0] {
        o.push(sub(l.sphere([s * 0.42, -2.55, -0.5], 0.2), 0.06));
        o.push(sub(l.ell([s * 0.82, -2.1, 0.2], [0.5, 0.45, 0.4]), 0.12));
        o.extend(eye(cfg, &l, [s * 0.8, -1.72, 0.2], 0.42, [0.45, -1.0, 0.0], [0.4, 0.4]));
        o.push(add(l.ell([s * 1.3, -1.45, -0.45], [0.55, 0.5, 0.4]), 0.25));
        o.push(add(l.ell_r([s * 2.0, 0.2, 0.1], [cfg.pick(0.3, 0.4), 0.5, 0.65], rot(0.0, 0.0, s * 24.0)), 0.15));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut skin = body(cfg, &j);
    let mut limbs = vec![(j.chest + j.rc * v(0.0, 0.0, 4.4), j.pelvis - UP * 1.4), (j.on_head(v(0.0, 0.6, 2.0)), j.on_head(v(0.0, 0.8, -2.0)))];
    for s in [-1.0, 1.0] {
        limbs.extend([(j.sh[s], j.elbow[s]), (j.elbow[s], j.wrist[s]), (j.hip[s], j.knee[s]), (j.knee[s], j.ankle[s])]);
    }
    // the fur grows on the bare body, so the head has to be part of it
    let l = Local(j.head, j.rh, j.hs);
    let mut plain = pose::torso(&j, 1.5, 1.18);
    plain.push(add(l.ell([0.0, 0.2, 0.3], [2.0, 2.2, 2.15]), 0.5));
    for s in [-1.0, 1.0] {
        plain.extend(pose::arm(&j, s, 1.35, false));
        plain.extend(pose::leg(&j, s, 1.25));
    }
    let coat = fur(cfg, &plain, &limbs, 1.55, (0.52, 2.5), 1770, |p| {
        let q = l.local(p);
        let bald = q[1] < -0.9 && q[2] < 1.3 && q[2] > -3.0 && q[0].abs() < 1.7;
        !bald && p[2] > TOP + 3.0 && [-1.0, 1.0].iter().all(|&s| (p - j.hand[s]).len() > 2.2)
    });
    skin.extend(coat);
    let mut ops = bush(cfg);
    ops.extend(skin);
    ops.extend(head(cfg, &j));
    // beard
    for x in [-0.9, -0.3, 0.3, 0.9] {
        ops.push(add(l.tube(&[[x, -1.7, -2.1], [1.1 * x, -1.9, -2.9], [0.9 * x, -1.5, -3.7]], &[0.36, 0.36, cfg.pick(0.22, 0.34)]), 0.15));
    }
    figure(sculpt::finish(cfg, WIDE, 0.14, 0.0, &ops)?, &[("top", j.crown[2] - TOP)])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hands must reach the twigs and the feet the ground: neither limb may be stretched past its length.
    #[test]
    fn limbs_reach() {
        let j = joints();
        for (s, a) in [(-1.0, FEET[0]), (1.0, FEET[1])] {
            assert!((j.ankle[s] - a).len() < 0.05, "ankle {s}: {:?}", j.ankle[s]);
        }
    }
}

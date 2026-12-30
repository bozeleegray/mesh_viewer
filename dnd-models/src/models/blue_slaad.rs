//! Blue Slaad (#1078), Large, 50 mm base: muscular brutes with blades growing from the backs of their claws. This one knows it, and flexes.
//! A shield, a second shield and a kettle helmet have stayed on the blades after earlier admirers came too close; it takes them for medals.
use crate::geom::{linspace, rot, v, V3};
use crate::kits::folk::{boulder, hoop, Local};
use crate::kits::legends::{on, TOP, WIDE};
use crate::kits::place::Disc;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::kits::slaad::{back_warts, body, drifting, foot, hand, hand_blades, head, limbo, Build, Look};
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const S: f64 = 1.5;
const FEET: [V3; 2] = [on(-7.0, 1.0, 4.1), on(7.2, 0.4, 2.6)];
const FISTS: [V3; 2] = [on(-13.0, 0.6, 37.6), on(13.2, 0.4, 36.4)];
const BUILD: Build = Build { limbs: 1.24, chest: 1.14, paunch: 0.35 };
/// Where the blades point.
const BLADES: [V3; 2] = [v(-0.12, -0.12, 1.0), v(0.14, -0.1, 1.0)];
const LONG: f64 = 12.0;

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: on(0.0, 3.0, 16.4),
        chest_rot: v(8.0, 0.0, 0.0),
        head_rot: v(-6.0, 6.0, -16.0),
        head_scale: 1.12,
        span_mul: 1.3,
        arm_mul: 1.12,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(FISTS[0], FISTS[1]),
        knee_pole: Sides(v(-0.8, -1.0, 0.0), v(0.8, -1.0, 0.0)),
        elbow_pole: Sides(v(-1.0, -0.1, -0.7), v(1.0, -0.1, -0.7)),
        toe: Sides(v(-0.45, -1.0, 0.0), v(0.45, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Round shield about c, its front toward n.
fn shield(cfg: &Cfg, c: V3, n: V3, r: f64) -> Vec<Op> {
    let n = n.unit();
    let t = cfg.pick(0.45, 0.6);
    let mut o = vec![
        add(Disc { a: c - n * t, b: c + n * t, ra: r, rb: r, ease: 0.15 }, 0.08),
        add(hoop(c + n * (0.6 * t), n, r - 0.35, cfg.pick(0.42, 0.55)), 0.1),
        add(Sphere(c + n * 0.35, 0.3 * r), 0.15),
    ];
    let u = v(0.0, 1.0, 0.0).perp(n).unit();
    let w = n.cross(u);
    for a in linspace(0.0, 300.0, 6) {
        let (s, k) = f64::to_radians(a).sin_cos();
        o.push(add(Sphere(c + (u * k + w * s) * (r - 0.35) + n * (0.6 * t + 0.35), 0.34), 0.05));
    }
    o
}

fn scene(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![limbo(cfg, WIDE, 1.2, 10791)];
    // the pedestal under the right foot
    o.push(add(boulder(on(-7.6, -1.4, 0.4), v(5.2, 5.6, 1.9), rot(0.0, 0.0, 14.0), 10792), 0.25));
    o.extend(drifting(cfg, on(15.6, 8.4, 0.0), on(17.0, 7.6, 9.0), 2.8, 10793));
    o.extend(drifting(cfg, on(-13.6, 12.4, 0.0), on(-14.4, 11.6, 11.6), 2.6, 10794));
    // the hilt of the sword that was tried on it, bent into a loop, and a broken spear
    let r = cfg.r_haft(0.5);
    o.push(add(crate::kits::folk::curve(&[on(5.6, -14.0, 0.6), on(6.0, -14.4, 4.2), on(8.6, -14.6, 6.0), on(10.8, -14.4, 4.0), on(9.0, -14.2, 2.2), on(6.6, -13.6, 3.6)], &[0.75, 0.7, 0.65, 0.6, 0.55, 0.5]), 0.1));
    o.push(add(Cone(on(-1.6, -15.4, 0.9), on(-9.0, -14.4, 1.2), r, r), 0.1));
    o.push(add(Cone(on(-10.8, -11.6, 0.9), on(-14.4, -9.0, 1.4), r, r), 0.1));
    o.push(add(Ellipsoid(on(-15.4, -8.3, 1.5), v(0.75, 1.7, 0.5), rot(0.0, 0.0, 54.0)), 0.1));
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = scene(cfg);
    o.extend(body(j, &BUILD));
    let l = Local(j.head, j.rh, j.hs);
    o.extend(head(cfg, &l, &Look { open: 0.0, look: [-0.25, -1.0, 0.0], teeth: 1.6 }));
    o.extend(back_warts(cfg, j, &BUILD, 40, 10795));
    // muscles that a red one does not have: chest, belly, upper arms
    let (c, p) = (Local(j.chest, j.rc, S), Local(j.pelvis, j.rp, S));
    for s in [-1.0, 1.0] {
        o.push(add(c.ell_r([s * 1.9, -1.75, 0.9], [2.1, 1.2, 1.6], rot(0.0, s * 14.0, s * 14.0)), 0.35));
        for (z, w) in [(3.9, 0.95), (2.5, 0.95), (1.1, 0.85)] {
            o.push(add(p.ell([s * 0.95, -2.35, z], [w, 0.75, 0.72]), 0.25));
        }
        let (a, b) = (j.sh[s], j.elbow[s]);
        let m = crate::geom::basis(b - a, v(0.0, 0.0, 1.0));
        o.push(add(Ellipsoid(a.lerp(b, 0.58) + m.0[1] * (0.75 * S), v(1.2, 1.35, 2.0) * S, m), 0.35));
    }
    for (i, s) in [-1.0, 1.0].into_iter().enumerate() {
        o.extend(foot(cfg, j.ankle[s], j.toe[s], FEET[i][2] - 1.25 * S, S, 2.0));
        let palm = v(-s, -0.3, 0.0);
        o.extend(hand(cfg, j.hand[s], BLADES[i], palm, [1.0, -1.0][i], S, 1.3, 1.5));
        o.extend(hand_blades(cfg, j.hand[s], BLADES[i], palm, S, LONG));
    }
    // medals
    let on_blade = |i: usize, t: f64| {
        let f = BLADES[i].unit();
        let p = v(if i == 0 { 1.0 } else { -1.0 }, -0.3, 0.0).perp(f).unit();
        j.hand[if i == 0 { -1.0 } else { 1.0 }] - p * (0.45 * S + 0.08 * t) + f * t
    };
    o.extend(shield(cfg, on_blade(0, 4.6), BLADES[0] + v(0.22, -0.2, 0.0), 4.0));
    o.extend(shield(cfg, on_blade(0, 7.6), BLADES[0] + v(-0.2, 0.1, 0.0), 2.9));
    let h = Local(on_blade(1, 7.4), rot(8.0, 10.0, 0.0), 1.15);
    o.push(add(h.ell([0.0, 0.0, 0.4], [2.2, 2.3, 2.1]), 0.05));
    o.push(sub(h.ell([0.0, 0.0, -1.5], [2.6, 2.7, 1.5]), 0.05));
    o.push(add(h.disc([0.0, 0.0, -0.45], [0.0, 0.0, 0.25], 3.3, 2.5, 0.2), 0.12));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let l = Local(j.head, j.rh, j.hs);
    figure(sculpt::finish(cfg, WIDE, 0.13, 0.0, &parts(cfg, &j))?, &[("top", l.p(0.0, 0.0, 2.0)[2] - TOP)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], FISTS[0]), (j.hand[1.0], FISTS[1]), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(WIDE, |cfg| parts(cfg, &joints()));
    }
}

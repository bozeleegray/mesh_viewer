//! Red Slaad (#1078), Large, 50 mm base: red slaadi croak-sing in Limbo while they take islands apart and put them together. This one has
//! reached the slow movement: a claw on the heart, the other flung out, the vocal sac larger than the head. The audience is a bard who
//! hides behind a rock with both hands over their ears.
use crate::geom::{rot, v, V3};
use crate::kits::folk::{boulder, curve, Local, Mouth};
use crate::kits::legends::{on, person, TOP, WIDE};
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::kits::slaad::{back_warts, body, drifting, foot, hand, head, limbo, sac, Build, Look};
use crate::sdf::{add, sub, Cone, Op};
use crate::{figure, Built, Cfg, Result};

const S: f64 = 1.4;
const FEET: [V3; 2] = [on(-6.6, 2.0, 2.5), on(6.4, 3.4, 2.5)];
const HEART: V3 = on(-2.4, -4.0, 19.0);
const OUT: V3 = on(14.6, -6.4, 28.0);
const BUILD: Build = Build { limbs: 1.0, chest: 1.0, paunch: 1.0 };

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: on(0.0, 4.0, 13.4),
        pelvis_rot: v(4.0, 0.0, 4.0),
        chest_rot: v(8.0, 0.0, 6.0),
        head_rot: v(-26.0, 0.0, 4.0),
        head_scale: 1.3,
        span_mul: 1.14,
        arm_mul: 1.2,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(HEART, OUT),
        knee_pole: Sides(v(-1.0, -0.8, 0.2), v(1.0, -0.8, 0.2)),
        elbow_pole: Sides(v(-1.0, 0.1, -0.5), v(0.3, 0.6, -1.0)),
        toe: Sides(v(-0.55, -1.0, 0.0), v(0.55, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// The bard sits with their back against the rock; the hands are at the ears of the solved head.
fn bard() -> (Pose, Joints) {
    let pose = |hand: Sides| Pose {
        scale: 0.72,
        pelvis: on(-10.6, -13.6, 2.2),
        pelvis_rot: v(-10.0, 0.0, -20.0),
        chest_rot: v(26.0, 0.0, 0.0),
        head_rot: v(10.0, 0.0, 0.0),
        head_scale: 1.2,
        ankle: Sides(on(-12.6, -17.2, 1.6), on(-9.8, -18.0, 1.6)),
        hand,
        knee_pole: Sides(v(-0.2, -0.6, 1.0), v(0.2, -0.6, 1.0)),
        elbow_pole: Sides(v(-1.0, -0.3, -0.4), v(1.0, -0.3, -0.4)),
        ..Pose::default()
    };
    let j = pose(Sides(on(-13.0, -13.0, 9.0), on(-8.0, -13.0, 9.0))).solve();
    let l = Local(j.head, j.rh, j.hs);
    let p = pose(Sides(l.p(-2.15, 0.1, -0.1), l.p(2.15, 0.1, -0.1)));
    let j = p.solve();
    (p, j)
}

fn scene(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![limbo(cfg, WIDE, 1.2, 10781)];
    o.push(add(boulder(on(-8.8, -8.6, 2.6), v(4.4, 2.6, 4.2), rot(0.0, 6.0, -22.0), 10782), 0.2));
    let (p, _) = bard();
    o.extend(person(cfg, &p, Mouth::Grit, (0.1, 0.1), true).1);
    // the lute leans against the rock
    let l = Local(on(-3.6, -13.6, 0.9), rot(-16.0, -14.0, 24.0), 1.0);
    o.push(add(l.ell([0.0, 0.0, 1.9], [1.75, 0.85, 2.1]), 0.1));
    o.push(sub(l.ell([0.0, -0.85, 2.1], [0.6, 0.35, 0.6]), 0.05));
    o.push(add(l.cone([0.0, -0.1, 3.4], [0.0, 0.0, 7.4], 0.55, cfg.r_haft(0.45)), 0.12));
    o.push(add(l.cone([0.0, 0.0, 7.2], [0.0, 1.5, 7.9], 0.58, 0.5), 0.1));
    o.extend(drifting(cfg, on(15.4, 9.4, 0.0), on(16.6, 8.6, 10.6), 2.6, 10783));
    o.extend(drifting(cfg, on(-14.0, 11.6, 0.0), on(-13.0, 13.0, 15.0), 3.0, 10784));
    o.extend(drifting(cfg, on(12.6, -12.4, 0.0), on(13.4, -13.2, 6.2), 1.9, 10785));
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = scene(cfg);
    o.extend(body(j, &BUILD));
    let l = Local(j.head, j.rh, j.hs);
    o.extend(sac(&l, [0.0, -1.5, -2.7], 2.0));
    o.extend(head(cfg, &l, &Look { open: 20.0, look: [0.0, -0.7, 0.55], teeth: 0.9 }));
    o.extend(back_warts(cfg, j, &BUILD, 44, 10786));
    for (i, s) in [-1.0, 1.0].into_iter().enumerate() {
        o.extend(foot(cfg, j.ankle[s], j.toe[s], TOP + 0.6, S, 1.8));
        let (f, p) = [(v(0.85, -0.05, 0.5), v(0.1, 1.0, 0.0)), (v(0.75, -0.55, 0.45), v(0.0, -0.4, 1.0))][i];
        o.extend(hand(cfg, j.hand[s], f, p, [1.0, -1.0][i], S, [0.35, 0.3][i], 2.3));
        // hooks on the forearm
        let (e, w) = (j.elbow[s], j.wrist[s]);
        let back = crate::kits::skeleton::bend_dir(j.sh[s], e, w, v(0.0, 1.0, 0.0));
        for t in [0.1, 0.35] {
            let a = e.lerp(w, t) + back * 0.6;
            o.push(add(curve(&[a, a + back * 1.3, a + back * 2.1 + (e - w).unit() * 0.9], &[0.62, 0.5, cfg.tip(0.18)]), 0.15));
        }
    }
    // the hand lies on the chest
    o.push(add(Cone(j.hand[-1.0], j.chest.lerp(j.pelvis, 0.35), 1.0, 1.6), 0.3));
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
        for (a, b) in [(j.hand[-1.0], HEART), (j.hand[1.0], OUT), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
        let (p, b) = bard();
        for s in [-1.0, 1.0] {
            assert!((b.hand[s] - p.hand[s]).len() < 0.05 && (b.ankle[s] - p.ankle[s]).len() < 0.05, "bard {s}");
        }
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(WIDE, |cfg| parts(cfg, &joints()));
    }
}

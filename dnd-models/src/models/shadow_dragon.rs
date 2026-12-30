//! Shadow Dragon (#1077), Huge, on the 50 mm base: `kits::great_dragon` with a head of its own. Sunlight is the only thing that troubles it, so
//! it has put its foot down on the sundial, and it stays there. Its back and tail dissolve in wisps; from an empty suit of armor before it
//! rises the shade of the owner.
use crate::bases::Style;
use crate::geom::{rot, v, UP, V3};
use crate::kits::dragon_heads::Color;
use crate::kits::folk::{hoop, Local};
use crate::kits::great_dragon::{adult_pose, build as dragon, up, Pose, REST};
use crate::kits::limbs::FlatCone;
use crate::kits::shade::{shade, trail, wisp};
use crate::kits::true_dragon::WingPose;
use crate::sdf::{add, sub, Cone, Op};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;

/// Middle of the dial.
const DIAL: [f64; 2] = [-5.4, -9.6];

/// The neck low and forward, the head over the dial, wings half open and swept back.
fn pose() -> Pose {
    let mut p = adult_pose().flat();
    p.spine[0] = (v(-0.8, -8.4, 21.6), 1.75);
    p.spine[1] = (v(-0.5, -7.0, 22.6), 1.95);
    p.spine[2] = (v(-0.2, -5.4, 21.4), 2.25);
    p.spine[3] = (v(0.0, -4.2, 18.6), 2.85);
    p.head = (v(-1.3, -10.6, 20.6), [24.0, -16.0], 24.0);
    let wing = |k: f64| WingPose {
        shoulder: v(2.3, -1.2, 16.2),
        elbow: v(6.6, 3.2, 20.4),
        wrist: v(9.0, 3.0, 27.6 - k),
        tips: [v(11.4 + k, 3.4, 39.4 - 2.6 * k), v(15.8, 6.2, 34.4 - 2.6 * k), v(16.4, 9.6, 26.4 - 2.0 * k), v(12.6, 13.6, 18.4)],
        hint: v(0.0, 1.0, -0.25),
        thumb: None,
        flank: [v(3.0, 2.4, 14.4), v(3.1, 6.0, 12.4)],
    };
    p.wings = [wing(0.0), wing(1.0)];
    p.holes = vec![(-1.0, 0, 0.7, 1.0), (-1.0, 1, 0.55, 1.3), (-1.0, 2, 0.74, 1.0), (1.0, 0, 0.62, 1.1), (1.0, 1, 0.72, 1.2), (1.0, 2, 0.5, 0.9)];
    p
}

/// Sundial on a baluster. The gnomon has snapped off and lies at its foot.
fn sundial(cfg: &Cfg) -> Vec<Op> {
    let [x, y] = DIAL;
    let l = Local(up(x, y, 0.0), rot(0.0, 0.0, 0.0), 1.0);
    let mut o = vec![
        add(l.disc([0.0, 0.0, -0.5], [0.0, 0.0, 0.9], 3.2, 3.0, 0.2), 0.05),
        add(l.disc([0.0, 0.0, 0.7], [0.0, 0.0, 2.6], 1.6, 2.1, 0.2), 0.2),
        add(l.disc([0.0, 0.0, 2.4], [0.0, 0.0, 4.6], 1.9, 1.7, 0.2), 0.25),
        add(l.disc([0.0, 0.0, 4.2], [0.0, 0.0, REST], 3.7, 4.2, 0.18), 0.1),
        sub(hoop(l.p(0.0, 0.0, REST + 0.1), UP, 2.7, 0.24), 0.05),
    ];
    for i in 0..12 {
        let (s, c) = (TAU * f64::from(i) / 12.0).sin_cos();
        // hours, every third one longer
        let a = if i % 3 == 0 { 2.9 } else { 3.2 };
        o.push(add(l.cone([a * s, a * c, REST], [3.7 * s, 3.7 * c, REST], 0.3, 0.3), 0.06));
    }
    // a crack from the rim down
    o.push(sub(l.tube(&[[1.2, -4.2, 5.6], [0.9, -3.9, 4.6], [1.5, -3.6, 4.0]], &[0.26, 0.22, 0.16]), 0.08));
    let (a, b) = (up(-12.2, -8.4, 0.5), up(-10.2, -11.8, 0.6));
    o.push(add(FlatCone::new(a, b, 1.5, 0.35, cfg.pick(0.8, 1.1), v(0.2, 0.1, 1.0)), 0.15));
    o
}

/// The suit of armor on its back, helmet to the left, and its owner.
fn knight(cfg: &Cfg) -> Vec<Op> {
    let l = Local(up(6.0, -13.6, 1.0), rot(0.0, 0.0, 24.0), 1.0);
    let mut o = vec![
        add(l.ell([0.0, 0.0, 0.2], [2.5, 1.9, 1.4]), 0.1),
        add(l.cone([-1.9, 0.0, 1.1], [1.9, 0.0, 1.1], 0.4, 0.4), 0.2),
        sub(l.ell([0.2, 0.3, 1.7], [1.1, 0.9, 0.9]), 0.12),
        // helmet, visor open
        add(l.ell([-4.0, 0.1, 0.3], [1.35, 1.25, 1.35]), 0.08),
        sub(l.cuboid([-4.0, -1.0, 0.8], [0.8, 0.8, 0.25], 0.05), 0.04),
        add(l.cone([-2.9, 0.0, -0.2], [-1.8, 0.0, -0.2], 0.9, 1.1), 0.1),
        // shield
        add(l.disc([2.8, -2.0, -0.6], [2.9, -2.2, -0.1], 1.7, 1.7, 0.15), 0.08),
        add(l.sphere([2.9, -2.2, 0.0], 0.6), 0.08),
    ];
    for y in [-0.8, 0.8] {
        o.push(add(l.tube(&[[2.0, y, -0.1], [3.9, 1.2 * y, -0.1], [5.4, 1.4 * y, -0.3]], &[1.0, 0.75, 0.65]), 0.1));
        o.push(add(l.cone([5.4, 1.4 * y, -0.3], [5.8, 1.5 * y, 0.6], 0.65, 0.5), 0.1));
    }
    // it comes out through the hole in the breastplate
    let g = Local(l.p(0.2, 0.2, 0.9), rot(6.0, 0.0, 14.0), 0.95);
    o.extend(shade(cfg, &g, [[-3.6, -2.2, 8.4], [2.8, -3.0, 6.4]]));
    o
}

fn scene(cfg: &Cfg) -> Vec<Op> {
    let mut o = sundial(cfg);
    o.extend(knight(cfg));
    // torches that went out when it came
    let r = cfg.r_haft(0.45);
    for (a, b) in [(up(-15.0, -3.6, 0.3), up(-11.6, -5.4, 0.5)), (up(-1.0, -16.8, 0.3), up(1.2, -14.4, 0.5))] {
        let d = (b - a).unit();
        o.push(add(Cone(a, b, r, 1.2 * r), 0.1));
        o.push(add(Cone(b - d * 0.4, b + d * 0.9, 0.85, 0.75), 0.1));
        o.push(wisp(cfg, b + d * 0.6, v(0.1, 0.3, 1.0), 4.2, 0.5, 0.18));
    }
    o
}

/// Shadow that comes off the hide: from the hips along the tail, off the shoulders, round the hind feet.
fn tatters(cfg: &Cfg, p: &Pose) -> Vec<Op> {
    let body: Vec<(V3, f64)> = p.spine[5..].iter().map(|(q, r)| (up(q[0], q[1], q[2]), *r)).collect();
    let mut o = trail(cfg, &body, [5.0, 2.6], 10771);
    for (i, s) in [-1.0, 1.0].into_iter().enumerate() {
        for (q, d, l) in [(p.hind[i].joints[1], v(0.8 * s, 0.7, 0.5), 4.0), (p.hind[i].joints[2], v(0.4 * s, 1.0, 0.3), 3.2), (p.fore[i].joints[1], v(0.6 * s, 0.9, 0.3), 3.4)] {
            o.push(wisp(cfg, up(s * q[0], q[1], q[2]), d, l + 1.0, 0.7, 0.2 * s));
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let p = pose();
    dragon(cfg, Color::Shadow, 10770, &p, Style::Flagstone, &scene(cfg), &tatters(cfg, &p))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::great_dragon::reach;
    use crate::sdf::Prim;

    #[test]
    fn scene_stands_on_the_base() {
        crate::kits::gith::assert_whole(2.0 * reach(pose().scale), |cfg| {
            let mut o = vec![add(crate::kits::place::Disc { a: up(0.0, 0.0, -1.0), b: up(0.0, 0.0, 0.0), ra: 20.0, rb: 20.0, ease: 0.1 }, 0.0)];
            o.extend(scene(cfg));
            o
        });
    }

    #[test]
    fn foot_covers_the_dial() {
        let ball = pose().fore[0].joints[3];
        assert!((-ball[0] - DIAL[0]).hypot(ball[1] - DIAL[1]) < 1.5);
    }

    /// The root of every wisp lies in the body it comes from.
    #[test]
    fn tatters_have_roots() {
        let p = pose();
        for o in tatters(&Cfg::default(), &p).iter().take(2 * (p.spine.len() - 6)) {
            let inside = p.spine.windows(2).any(|w| {
                (0..=20).any(|i| {
                    let t = f64::from(i) / 20.0;
                    let q = w[0].0.lerp(w[1].0, t);
                    o.prim.at(up(q[0], q[1], q[2])) < 0.8 * (w[0].1 + (w[1].1 - w[0].1) * t)
                })
            });
            assert!(inside);
        }
    }
}

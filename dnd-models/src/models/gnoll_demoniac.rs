//! Gnoll Demoniac (#1058), Medium, 25 mm base: it has eaten what the Abyss touched, and now the hunger has a mouth of its own. Between
//! horns and spines and too many eyes it roars, black fire in its claws, while its belly swallows an adventurer. There is a hole in the
//! sole of the boot. The other boot is left standing.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::animal_lord::band;
use crate::kits::bones::bone;
use crate::kits::claws::flame_ops;
use crate::kits::folk::{at, boulder, curve, Local, H};
use crate::kits::gnoll::raised_claw_hand;
use crate::kits::gnoll_pack::{build_of, Gnoll};
use crate::kits::legends::{floor, soil};
use crate::kits::pose::{Pose, Sides};
use crate::kits::sculpt;
use crate::noise::Noise3;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::sync::Arc;

const DIAM: f64 = 25.0;
const HOCKS: [V3; 2] = [at(-3.9, 2.0, 4.2), at(4.0, 2.6, 4.2)];
const BALLS: [V3; 2] = [at(-4.5, -0.7, 0.95), at(4.7, -0.1, 0.95)];
const HANDS: [V3; 2] = [at(-8.4, -1.8, 26.0), at(8.6, -2.0, 27.2)];
/// Middle of the mouth in its belly, in the frame of the pelvis.
const MAW: [f64; 3] = [0.0, -4.0, 2.5];

fn demoniac() -> Gnoll {
    let pose = Pose {
        pelvis: at(0.0, 2.6, 14.8),
        pelvis_rot: v(-2.0, 0.0, 0.0),
        chest_rot: v(2.0, 0.0, 0.0),
        ankle: Sides(HOCKS[0], HOCKS[1]),
        knee_pole: Sides(v(-0.6, -1.0, 0.0), v(0.6, -1.0, 0.0)),
        hand: Sides(HANDS[0], HANDS[1]),
        elbow_pole: Sides(v(-0.7, 0.4, -1.0), v(0.7, 0.4, -1.0)),
        span_mul: 1.08,
        ..build_of(1.02)
    };
    Gnoll::new(&pose, Sides(BALLS[0], BALLS[1]), rot(0.0, 0.0, -8.0) * rot(-14.0, 0.0, 0.0), 40.0)
}

fn belly(g: &Gnoll) -> Local {
    Local(g.j.pelvis, g.j.rp, 1.0)
}

/// A boot: ankle at the origin, the shin along +z, the toes along -y. worn: a hole in its sole, with a toe in it.
fn boot(cfg: &Cfg, l: &Local, shaft: f64, worn: bool) -> Vec<Op> {
    let mut o = vec![
        add(l.cone([0.0, 0.0, 0.0], [0.0, 0.1, shaft], 0.92, 1.05), 0.1),
        add(l.ell([0.0, -0.95, -0.4], [0.92, 2.0, 0.78]), 0.3),
        add(l.cuboid([0.0, -0.95, -1.1], [0.98, 2.1, 0.24], 0.2), 0.05),
        add(l.cuboid([0.0, 0.65, -1.45], [0.82, 0.55, 0.28], 0.1), 0.04), // heel
        add(Ring(l.p(0.0, 0.1, shaft - 0.25), l.dir(0.0, 0.0, 1.0), 1.05 * l.s, cfg.pick(0.32, 0.45)), 0.06),
    ];
    for (y, z) in [(-1.0, 0.35), (-0.72, 0.8), (-0.68, 1.3)] {
        o.push(add(l.cone([-0.5, y, z], [0.5, y, z + 0.1], cfg.pick(0.2, 0.32), cfg.pick(0.2, 0.32)), 0.05)); // laces
    }
    if worn {
        o.push(sub(l.ell([0.1, -1.75, -1.35], [0.6, 0.75, 0.42]), 0.05));
        o.push(add(l.sphere([0.12, -1.9, -0.98], 0.42), 0.03)); // the big toe looks out
    }
    o
}

fn ground(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, soil(cfg, 2801))];
    o.push(add(boulder(at(7.8, 5.0, 0.4), v(2.2, 1.9, 1.8), rot(4.0, 0.0, 20.0), 2802), 0.2));
    // the boot that was too slow, or too fast
    o.extend(boot(cfg, &Local(at(-1.6, -7.2, 1.9), rot(0.0, 0.0, -24.0), 1.0), 3.0, false));
    o.push(sub(Cone(at(-1.6, -7.1, 3.0), at(-1.6, -7.1, 5.6), 0.62, 0.72), 0.05));
    // his shield, broken in two, and his sword
    let s = Local(at(4.6, -7.0, 0.75), rot(-7.0, 6.0, 30.0), 1.0);
    o.push(add(s.disc([0.0, 0.0, -0.4], [0.0, 0.0, 0.3], 2.7, 2.6, 0.12), 0.05));
    o.push(add(Ring(s.p(0.0, 0.0, 0.2), s.dir(0.0, 0.0, 1.0), 2.45, cfg.pick(0.32, 0.45)), 0.06));
    o.push(add(s.ell([0.0, 0.0, 0.25], [0.95, 0.95, 0.65]), 0.1));
    let crack = [[-2.9, 0.8, 0.35], [-1.6, 1.2, 0.35], [-0.6, 0.9, 0.35], [0.7, 1.5, 0.35], [2.6, 1.0, 0.35]];
    o.push(sub(s.tube(&crack, &[cfg.pick(0.28, 0.4)]), 0.03));
    let (a, d) = (at(-8.4, -4.4, 0.55), v(0.35, -0.9, 0.0).unit());
    o.push(add(Ellipsoid(a + d * 1.6, v(0.72, 0.3, 3.4), basis(d, UP)), 0.05));
    o.push(add(Cone(a - d * 1.7 - UP.cross(d) * 1.3, a - d * 1.7 + UP.cross(d) * 1.3, 0.38, 0.38), 0.06));
    o.push(add(Cone(a - d * 1.7, a - d * 3.6, 0.4, 0.4), 0.06));
    o.push(add(Sphere(a - d * 3.8, 0.62), 0.06));
    // gnawed bones, and cracks that run out from under it
    o.extend(bone(cfg, at(-7.6, 3.6, 0.8), at(-5.2, 7.4, 0.8), 0.5, 0.85));
    o.extend(bone(cfg, at(1.6, 7.8, 0.8), at(4.8, 8.8, 0.8), 0.45, 0.8));
    if !cfg.fdm {
        for a in [-150.0, -95.0, -20.0, 35.0, 100.0f64] {
            let p = |r: f64, w: f64| { let (s, c) = (a + w).to_radians().sin_cos(); at(r * c, r * s, 0.7) };
            o.push(sub(curve(&[p(2.0, 0.0), p(4.4, 9.0), p(6.6, -4.0), p(9.4, 6.0)], &[0.45, 0.38, 0.32, 0.18]), 0.1));
        }
    }
    o
}

/// The second mouth: lips, two rows of teeth that do not fit, and what is left of the last meal.
fn maw(cfg: &Cfg, g: &Gnoll) -> Vec<Op> {
    let l = belly(g);
    let [x, y, z] = MAW;
    let rim = |a: f64, k: f64, out: f64| {
        let (s, c) = a.to_radians().sin_cos();
        // the lips follow the round of the belly
        [x + 2.7 * k * s, y - 0.15 - out + 0.13 * (2.7 * s).powi(2), z + (1.75 + 0.25 * s.abs()) * k * c]
    };
    let mut o = vec![sub(l.ell([x, y + 0.2, z], [2.45, 2.0, 1.6]), 0.2)];
    let lips: Vec<[f64; 3]> = linspace(0.0, 360.0, 33).map(|a| rim(a, 1.0, 0.0)).collect();
    o.push(add(l.tube(&lips, &[0.52]), 0.18));
    let n = cfg.choose(16, 10);
    for i in 0..n {
        let a = 360.0 * (i as f64 + 0.5) / n as f64;
        let len = 0.8 + 0.4 * (2.7 * i as f64).sin().abs();
        let (p, q) = (rim(a, 0.98, 0.1), rim(a, 1.0 - 0.42 * len, 0.45));
        o.push(add(l.cone(p, q, cfg.pick(0.42, 0.55), cfg.pick(0.22, 0.46)), 0.05));
    }
    // the leg goes in at the trouser and the boot is still outside, sole first
    let into = l.dir(-0.16, 1.0, -0.22);
    let toes = v(0.35, -0.1, 1.0).perp(into);
    let m = M3([(-toes).cross(into), -toes, into]);
    let ankle = l.p(x + 0.5, y - 2.4, z + 0.5);
    o.push(add(Cone(ankle, ankle + into * 4.6, 0.85, 1.15), 0.05));
    o.extend(boot(cfg, &Local(ankle, m, 0.95), 1.9, true));
    // it drools
    for (a, len) in [(148.0, 1.7), (205.0, 2.4)] {
        let p = l.at(V3(rim(a, 1.12, 0.3)));
        o.push(add(curve(&[p, p - UP * (0.5 * len), p - UP * len], &[0.45, cfg.pick(0.32, 0.5), cfg.pick(0.42, 0.55)]), 0.12));
    }
    o
}

/// Horns, spines and the eyes that came with the hunger.
fn corruption(cfg: &Cfg, g: &Gnoll) -> Vec<Op> {
    let l = &g.head;
    let j = &g.j;
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        let horn = [[1.0 * s, 0.9, 1.0], [2.0 * s, 1.9, 2.4], [2.9 * s, 1.9, 4.3], [2.5 * s, 0.6, 6.0]];
        o.push(add(l.tube(&horn, &[0.85, 0.78, 0.58, cfg.pick(0.28, 0.5)]), 0.2));
        for (p, q, t, r) in [(1, 2, 0.0, 0.72), (1, 2, 0.45, 0.66), (1, 2, 0.9, 0.58), (2, 3, 0.35, 0.5)] {
            let (a, b) = (l.at(V3(horn[p])), l.at(V3(horn[q])));
            o.push(add(Ring(a.lerp(b, t), (b - a).unit(), r, cfg.pick(0.22, 0.34)), 0.08));
        }
        // eyes along the brow and down the cheek
        for (q, r) in [([0.95, -1.75, 1.1], 0.33), ([1.65, -1.15, 0.75], 0.3), ([1.75, -1.35, -0.1], 0.28)] {
            o.push(add(l.sphere([q[0] * s, q[1], q[2]], r + 0.16), 0.12));
            o.push(add(l.sphere([q[0] * s, q[1] - 0.24, q[2] + 0.04], r), 0.02));
            if !cfg.fdm {
                o.push(sub(l.sphere([q[0] * s, q[1] - 0.24 - r, q[2] + 0.05], 0.13), 0.02));
            }
        }
        // spikes of bone out of shoulders and elbows
        let c = Local(j.sh[s], j.rc, 1.0);
        for (d, len) in [(v(0.8 * s, 0.3, 0.8), 3.0), (v(0.25 * s, 0.7, 0.9), 2.6), (v(1.0 * s, 0.6, 0.2), 2.3)] {
            let d = c.r * d.unit();
            o.push(add(curve(&[c.c + d * 0.8, c.c + d * (0.6 * len + 0.6) + UP * 0.1, c.c + d * (len + 0.5) + UP * 0.5], &[0.75, 0.55, cfg.pick(0.27, 0.5)]), 0.15));
        }
        let (e, w) = (j.elbow[s], j.wrist[s]);
        let d = (e - w).unit();
        o.push(add(Cone(e, e + d * 2.3, 0.7, cfg.pick(0.27, 0.5)), 0.2));
        // a snapped shackle on each wrist
        o.push(band(cfg, e, w, 0.86, 0.98));
        o.push(band(cfg, e, w, 0.95, 0.94));
    }
    // links of the chain that did not hold it
    let p = j.elbow[-1.0].lerp(j.wrist[-1.0], 0.9) - UP * 1.1;
    for i in 0..3 {
        let turn = if i % 2 == 0 { v(1.0, 0.0, 0.0) } else { v(0.0, 1.0, 0.0) };
        o.push(add(Ring(p - UP * (0.95 * f64::from(i)), turn, cfg.pick(0.55, 0.6), cfg.pick(0.27, 0.38)), 0.05));
    }
    // spines down the back, longest between the shoulders
    let c = Local(j.chest, j.rc, 1.0);
    for (y, z, len) in [(2.6, 3.6, 2.4), (3.0, 2.1, 3.2), (2.6, 0.4, 3.0), (2.1, -1.5, 2.4), (1.9, -3.2, 1.7)] {
        o.push(add(c.tube(&[[0.0, y - 1.4, z - 0.4], [0.0, y + 0.55 * len, z + 0.5], [0.0, y + len, z + 0.6 * len]], &[0.95, 0.62, cfg.pick(0.28, 0.5)]), 0.2));
    }
    o
}

/// Hands flung up, fire standing in the palms.
fn fire(cfg: &Cfg, g: &Gnoll) -> Vec<Op> {
    let mut o = Vec::new();
    let nz = Arc::new(Noise3::new(0.8, 2810));
    for s in [-1.0, 1.0] {
        let (w, h) = (g.j.wrist[s], g.j.hand[s]);
        let fwd = v(0.15 * s, -0.55, 0.85);
        let palm = v(-0.45 * s, -0.75, 0.6);
        o.push(add(Cone(w, h, 0.75, 0.7), 0.2));
        let (hand, claws) = raised_claw_hand(cfg, h + fwd.unit() * 0.7, fwd, palm, 1.15, 1.5, 1.05);
        o.extend(hand);
        o.extend(claws);
        let c = h + fwd.unit() * 0.9 + palm.unit() * 1.15;
        for (i, mut f) in flame_ops(cfg, c, 1.3, &nz).into_iter().enumerate() {
            if i == 0 {
                f.k = 0.15;
            }
            o.push(f);
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let g = demoniac();
    let j = &g.j;
    let l = belly(&g);
    // the belly it has grown, and the swelling round the mouth
    let gut = vec![add(l.ell([0.0, -0.9, 2.3], [3.75, 3.3, 3.7]), 1.0), add(l.ell([0.0, -1.7, 2.5], [3.1, 2.7, 2.5]), 0.6)];
    let rump = j.pelvis + j.rp * v(0.0, 1.9, 0.4);
    let tail = [rump, at(-0.6, 6.6, 13.0), at(-1.8, 8.2, 10.0), at(-3.2, 8.4, 9.0), at(-4.6, 7.8, 9.8)];
    let mut ops = ground(cfg);
    ops.extend(g.flesh(cfg, &tail, 1.2, gut, 2820));
    ops.extend(g.loincloth(cfg, [7.6, 7.2], 2830));
    ops.extend(corruption(cfg, &g));
    ops.extend(maw(cfg, &g));
    ops.extend(fire(cfg, &g));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &ops)?, &[("top", g.head.p(0.0, 0.1, 1.7)[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = demoniac().j;
        for (a, b) in [(j.hand[-1.0], HANDS[0]), (j.hand[1.0], HANDS[1]), (j.ankle[-1.0], HOCKS[0]), (j.ankle[1.0], HOCKS[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }
}

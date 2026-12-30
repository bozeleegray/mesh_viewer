//! Warrior Veteran (#1084), Medium, 25 mm base: forty campaigns, one eye, and lunch at noon whatever the battle is doing. The soup is served in
//! a helmet its owner no longer needs, and the arrows can come out after the meal.
use crate::geom::{basis, rot, v, UP, V3};
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::{at, curve, grip, plait, tongue, Local, H};
use crate::kits::harness::{self, shaft, sword};
use crate::kits::legends::{floor, soil};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt::{self, disc};
use crate::kits::toughs::crossbow;
use crate::sdf::{add, sub, Cone, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const FEET: [V3; 2] = [at(-2.7, -0.4, 1.5), at(2.6, 1.6, 1.5)];
const SWORD: V3 = at(-6.8, -4.4, 18.4);
const BOWL: V3 = at(3.4, -6.6, 24.4);

fn joints() -> Joints {
    Pose {
        pelvis: at(0.0, 0.8, 14.6),
        pelvis_rot: v(0.0, 3.0, -6.0),
        chest_rot: v(5.0, -2.0, 2.0),
        head_rot: v(12.0, -3.0, 12.0),
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(SWORD, BOWL - UP * 2.6),
        elbow_pole: Sides(v(-1.0, 0.5, -0.4), v(1.0, 0.0, -1.0)),
        toe: Sides(v(-0.5, -1.0, 0.0), v(0.6, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// The field, and the fire the soup came from.
fn camp(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, soil(cfg, 10844))];
    let c = at(5.0, -6.7, 0.4);
    for i in 0..7 {
        let (s, k) = (std::f64::consts::TAU * f64::from(i) / 7.0).sin_cos();
        o.push(add(crate::kits::folk::boulder(c + v(2.5 * s, 2.5 * k, 0.2), v(0.9, 0.8, 0.8), rot(0.0, 0.0, 51.0 * f64::from(i)), 10845 + i as u64), 0.08));
    }
    for a in [15.0, 75.0, 135.0] {
        let d = rot(0.0, 0.0, a) * v(1.9, 0.0, 0.0);
        o.push(add(Cone(c - d + UP * 0.4, c + d + UP * 0.9, 0.5, 0.45), 0.08));
    }
    for (x, y, h) in [(0.0, 0.2, 3.8), (-0.8, -0.4, 2.6), (0.8, -0.3, 2.9)] {
        o.push(tongue(cfg, c + v(x, y, 0.3), v(0.3 - 0.4 * x, 0.2, 0.0), h, 0.75));
    }
    o
}

/// Strips riveted over cloth on the arms and legs, a breastplate that has been beaten out many times.
fn splint(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (mut o, c) = harness::cuirass(cfg, j);
    let (skirt, g) = harness::tassets(cfg, j);
    o.extend(skirt);
    for s in [-1.0, 1.0] {
        o.extend(harness::arm(cfg, j, s, false));
        o.extend(harness::leg(cfg, j, s));
        // splints: ribs along the forearm and the shin
        for (a, b, r) in [(j.elbow[s], j.wrist[s], 0.98), (j.knee[s], j.ankle[s], 1.3)] {
            let d = (b - a).unit();
            let m = basis(d, v(0.0, -1.0, 0.01));
            for t in [-70.0, -25.0, 20.0, 65.0f64] {
                let (n, k) = t.to_radians().sin_cos();
                let q = (m.0[0] * n + m.0[1] * k) * r;
                o.push(add(Cone(a.lerp(b, 0.28) + q, a.lerp(b, 0.76) + q * 0.86, cfg.pick(0.27, 0.42), cfg.pick(0.25, 0.4)), 0.06));
            }
        }
        // strips on the skirt
        for a in [20.0, 45.0, 70.0] {
            o.push(add(curve(&[g.on(s * a, 0.9, 0.0).0, g.on(s * a, -1.4, 0.05).0, g.on(s * a, -3.6, 0.05).0], &[cfg.pick(0.3, 0.45)]), 0.06));
        }
    }
    // dents, and three arrows nobody has had time for
    o.push(sub(c.sphere([1.4, -3.6, 0.9], 1.0), 0.15));
    o.push(sub(c.sphere([-0.9, -3.5, -0.9], 0.85), 0.15));
    for (p, d, l) in [([-2.3, -1.6, 1.4], [-0.35, -0.8, 0.45], 5.2), ([2.6, 1.6, 1.8], [0.4, 0.5, 0.8], 5.6), ([-2.2, 1.7, -0.6], [-0.7, 0.6, 0.2], 5.0)] {
        o.extend(shaft(cfg, c.p(p[0], p[1], p[2]), c.dir(d[0], d[1], d[2]), l, true));
    }
    let back = basis(j.rc * v(0.62, 0.0, 0.78), j.rc * v(0.0, -1.0, 0.0));
    o.push(add(c.cone([0.0, 1.5, -1.0], [0.0, 3.4, -1.0], 1.0, 1.0), 0.1));
    o.extend(crossbow(cfg, &Local(c.p(0.0, 3.6, -1.0), back, 1.0)));
    o
}

fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![add(Cone(j.neck - UP, j.on_head(v(0.0, 0.3, -0.8)), 1.2, 1.1), 0.3)];
    let look = Woman { look: (0.05, -0.1), brows: [0.25, 0.1], nose: (0.55, 0.28), broad: 1.1, mouth: [[-0.6, -1.95, -1.4], [-0.2, -2.1, -1.32], [0.25, -2.1, -1.32], [0.6, -1.95, -1.38]] };
    o.extend(woman(cfg, &l, &look));
    // patch over the left eye, and its cord round the head
    o.push(add(l.ell([0.72, -2.0, 0.0], [0.72, 0.34, 0.66]), 0.05));
    let cord: Vec<[f64; 3]> = (0..=28).map(|i| { let (s, c) = (12.857 * f64::from(i)).to_radians().sin_cos(); [2.02 * s, 0.2 - 2.32 * c, 0.55 + 0.35 * s] }).collect();
    o.push(add(l.tube(&cord, &[cfg.pick(0.24, 0.36)]), 0.05));
    o.push(sub(l.tube(&[[-1.3, -1.8, -0.4], [-1.15, -1.95, -0.9], [-0.85, -1.95, -1.4]], &[cfg.pick(0.11, 0.18)]), 0.04)); // scar
    if !cfg.fdm {
        for (x, z) in [(1.35, 0.3), (1.4, 0.0)] {
            o.push(sub(l.tube(&[[-x, -1.6, z], [-x - 0.35, -1.25, z + 0.1]], &[0.07]), 0.02)); // lines beside the eye
        }
    }
    // gray plait, wound over the right shoulder
    let p = [l.p(-0.9, 1.9, -0.8), l.p(-2.1, 1.3, -2.6), l.p(-3.0, -0.8, -4.0), l.p(-2.7, -2.7, -5.6), l.p(-2.4, -3.0, -7.8)];
    o.extend(plait(cfg, &p, j.rc * v(-0.3, -1.0, 0.0), 1.05));
    o
}

/// The helmet, upside down, on the palm. Its nasal hangs over the edge; a carrot floats.
fn soup(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(BOWL, rot(7.0, -4.0, 0.0), 1.0);
    let mut o = vec![add(l.ell([0.0, 0.0, 0.0], [2.45, 2.65, 2.4]), 0.05)];
    o.push(sub(l.cuboid([0.0, 0.0, 2.6], [3.2, 3.2, 2.0], 0.1), 0.05));
    let t = cfg.pick(0.62, 0.85);
    o.push(sub(l.ell([0.0, 0.0, 0.45], [2.45 - t, 2.65 - t, 1.5]), 0.05));
    let ring: Vec<[f64; 3]> = (0..=36).map(|i| { let (s, c) = (10.0 * f64::from(i)).to_radians().sin_cos(); [2.38 * s, -2.58 * c, 0.5] }).collect();
    o.push(add(l.tube(&ring, &[cfg.pick(0.36, 0.5)]), 0.05));
    o.push(add(l.ell([0.0, 0.0, -0.45], [2.0, 2.2, 0.5]), 0.1)); // broth
    o.push(add(l.cone([-0.9, -0.3, -0.2], [-1.9, -1.3, 1.6], 0.42, 0.62), 0.06)); // carrot
    o.push(add(l.sphere([0.7, 0.3, 0.05], 0.55), 0.05)); // onion
    o.push(add(l.tube(&[[0.0, -2.5, 0.4], [0.0, -2.85, 1.2], [0.0, -3.0, 2.1]], &[0.5, 0.5, 0.42]), 0.08)); // nasal
    for (x, y) in [(-1.6, -1.95), (1.6, -1.95), (-2.35, 0.6), (2.35, 0.6)] {
        o.push(add(l.sphere([x, y, 0.45], cfg.pick(0.42, 0.55)), 0.05));
    }
    let h = j.hand[1.0];
    o.extend(pose::open_hand(cfg, h + UP * 0.1, v(-0.35, -0.9, 0.1), UP, 1.05, 0.6));
    o.push(add(Cone(h, BOWL - UP * 2.0, 0.85, 0.9), 0.15));
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = camp(cfg);
    o.extend(splint(cfg, j));
    o.extend(head(cfg, j));
    o.extend(soup(cfg, j));
    // the greatsword stands by itself, a glove on its grip
    let (h, d) = (j.hand[-1.0], v(-0.02, -0.03, -1.0));
    o.extend(sword(cfg, h, d, v(0.35, -1.0, 0.0), 2.6, [15.2, 1.45], 3.4));
    o.extend(grip(cfg, h, UP, (j.wrist[-1.0] - h).with_z(0.0).unit(), cfg.r_haft(0.44), 1.05, 1.0));
    o.push(add(Ring(h - UP * 3.6, UP, 0.75, cfg.pick(0.35, 0.48)), 0.06));
    o.push(add(Sphere(at(SWORD[0], SWORD[1], 0.5), 1.1), 0.4));
    o.push(add(disc(h + UP * 2.9, h + UP * 3.4, 0.95, 0.75, 0.15), 0.06));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg, &j))?, &[("top", j.crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], SWORD), (j.hand[1.0], BOWL - UP * 2.6), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}

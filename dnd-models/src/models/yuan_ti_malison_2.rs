//! Yuan-ti Malison (Type 2) (#1085), Medium, 25 mm base: a person with two serpents for arms, and the arms do not agree. Both want the mouse.
//! The mouse has found the one place where neither can strike: the head of their owner.
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::{at, mouse, Local, H};
use crate::kits::harness::tassets;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::kits::serpent::Serpent;
use crate::kits::temple_folk::paved;
use crate::kits::troupe::boot;
use crate::kits::undead::spline;
use crate::kits::yuan_ti::{facing, head};
use crate::sdf::{add, sub, Cone, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const FEET: [V3; 2] = [at(-2.9, -0.4, 1.5), at(2.9, 1.0, 1.5)];
/// Scale of the two heads at the ends of the arms.
const BITE: f64 = 0.92;

fn joints() -> Joints {
    Pose {
        pelvis: at(0.0, 0.8, 14.4),
        chest_rot: v(2.0, 0.0, 0.0),
        head_rot: v(4.0, 0.0, 0.0),
        ankle: Sides(FEET[0], FEET[1]),
        toe: Sides(v(-0.5, -1.0, 0.0), v(0.5, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Way of the arm of side s from the breast to the back of its head, and the way that head looks.
fn way(j: &Joints, s: f64) -> (Vec<V3>, V3) {
    let c = Local(j.chest, j.rc, 1.0);
    let sh = j.sh[s];
    let prey = j.on_head(v(0.0, 0.0, 3.2));
    // one strikes from above, the other from below it
    let [z, y] = if s < 0.0 { [2.2, -1.4] } else { [0.4, 0.6] };
    let e = prey + v(s * 6.4, y, z);
    let look = (prey - e).unit();
    let p = [c.p(s * 2.0, 0.4, 1.8), sh, sh + v(s * 2.7, -0.6, -1.9), sh + v(s * 4.9, -1.6, 0.6), sh + v(s * 5.4, -1.2, 4.2), e - look * 1.6 + UP * 0.1, e];
    (p.to_vec(), look)
}

fn arms(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        let (p, look) = way(j, s);
        let line = spline(&p, 8);
        let n = line.len();
        let r: Vec<f64> = linspace(0.0, 1.0, n).map(|t| 1.6 - 0.45 * t).collect();
        // the scales end at the shoulder: a ring of gold
        o.push(add(Serpent::new(cfg, line, r, cfg.pick(0.24, 0.3), move |_| v(s * 0.9, 0.3, 0.5)), 0.2));
        o.push(add(crate::sdf::Ring(p[1] + v(s * 1.0, -0.2, -0.7), v(s * 0.8, -0.2, -0.6), 1.6, cfg.pick(0.4, 0.52)), 0.08));
        o.extend(head(cfg, &facing(p[6], look, UP, BITE), 38.0));
    }
    o
}

/// Vest of scales, girdle, plated skirt, boots.
fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.0, 0.98);
    let c = Local(j.chest, j.rc, 1.0);
    for s in [-1.0, 1.0] {
        o.extend(pose::leg(j, s, 1.0));
        o.extend(boot(cfg, j, s, 0.6));
        o.push(add(c.tube(&[[s * 2.6, -1.5, 2.6], [s * 1.6, -2.55, 0.6], [s * 0.4, -2.75, -1.2], [0.0, -2.6, -2.6]], &[cfg.pick(0.42, 0.55)]), 0.08));
    }
    for i in 0..4 {
        // scales of the vest between its two hems
        let z = 1.2 - 0.85 * f64::from(i);
        let w = 1.55 - 0.42 * f64::from(i);
        let k = 4 - i;
        for m in 0..k {
            let x = if k > 1 { w * (2.0 * f64::from(m) / f64::from(k - 1) - 1.0) * 0.8 } else { 0.0 };
            o.push(add(c.ell([x, -2.3 + 0.12 * x * x, z], [0.52, 0.42, 0.58]), 0.06));
        }
    }
    let (skirt, g) = tassets(cfg, j);
    o.extend(skirt);
    for i in 0..12 {
        let a = 15.0 + 30.0 * f64::from(i);
        o.push(add(crate::kits::folk::curve(&[g.on(a, 0.9, 0.0).0, g.on(a, -1.6, 0.05).0, g.on(a, -3.7, 0.05).0], &[cfg.pick(0.3, 0.45)]), 0.06));
    }
    // a serpent that bites its tail, for a buckle
    let ring: Vec<[f64; 3]> = (0..=20).map(|i| { let (s, k) = (18.0 * f64::from(i)).to_radians().sin_cos(); [0.95 * s, -2.95, 1.5 + 0.95 * k] }).collect();
    let p = Local(j.pelvis, j.rp, 1.0);
    o.push(add(p.ell([0.0, -2.4, 1.5], [1.1, 0.6, 1.1]), 0.1));
    o.push(add(p.tube(&ring, &[cfg.pick(0.32, 0.45)]), 0.05));
    o
}

/// The face looks up without moving the head. Black hair, cut straight, and a gold band.
fn face(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![add(Cone(j.neck - UP, j.on_head(v(0.0, 0.3, -0.8)), 1.15, 1.05), 0.3)];
    let look = Woman { look: (0.0, 0.16), brows: [0.45, 0.45], nose: (0.35, 0.24), broad: 1.0, mouth: [[-0.55, -1.95, -1.42], [-0.2, -2.1, -1.3], [0.2, -2.1, -1.3], [0.55, -1.95, -1.42]] };
    o.extend(woman(cfg, &l, &look));
    for s in [-1.0, 1.0] {
        for i in 0..4 {
            let a = (62.0 + 32.0 * f64::from(i)).to_radians();
            let (x, y) = (2.0 * a.sin(), 0.2 - 2.05 * a.cos());
            o.push(add(l.tube(&[[s * 0.8 * x, 0.8 * y, 1.2], [s * x, y, 0.0], [s * 1.04 * x, 1.02 * y, -2.6]], &[0.6, 0.62, 0.55]), 0.12));
        }
    }
    let band: Vec<[f64; 3]> = (0..=30).map(|i| { let (s, k) = (12.0 * f64::from(i)).to_radians().sin_cos(); [2.05 * s, 0.3 - 2.3 * k, 1.0] }).collect();
    o.push(add(l.tube(&band, &[cfg.pick(0.32, 0.46)]), 0.06));
    if !cfg.fdm {
        for (x, z) in [(-1.2, -0.45), (1.2, -0.45), (-1.35, -0.8), (1.35, -0.8)] {
            o.push(sub(l.sphere([x, -1.95, z], 0.13), 0.04)); // a few scales on the cheeks
        }
    }
    // hair for the mouse to stand on, and the mouse
    o.push(add(l.ell([0.0, 0.3, 1.3], [1.6, 1.8, 1.25]), 0.15));
    let m = Local(j.on_head(v(0.0, 0.0, 2.35)), rot(0.0, 0.0, 8.0), 1.05);
    o.extend(mouse(cfg, &m, &[[0.0, 0.8, 0.3], [0.9, 1.2, -0.3], [1.7, 0.8, -0.9]]));
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = vec![paved(cfg, DIAM, 5.0, 10853)];
    o.extend(clothes(cfg, j));
    o.extend(face(cfg, j));
    o.extend(arms(cfg, j));
    // skins the arms have shed, and a dish with what they were meant to eat
    let l = Local(at(-6.2, -7.0, 0.4), rot(0.0, 0.0, 20.0), 1.0);
    o.push(add(l.disc([0.0, 0.0, 0.0], [0.0, 0.0, 0.8], 1.8, 2.7, 0.15), 0.08));
    o.push(sub(l.disc([0.0, 0.0, 0.75], [0.0, 0.0, 1.6], 2.1, 2.5, 0.05), 0.04));
    for (x, y) in [(-0.8, 0.2), (0.7, 0.6), (0.2, -0.9)] {
        o.push(add(l.ell([x, y, 0.95], [0.75, 0.75, 0.95]), 0.06)); // eggs
    }
    let skin = [at(5.2, -8.4, 0.7), at(7.2, -6.8, 0.8), at(6.4, -4.8, 0.7), at(8.4, -3.4, 0.8), at(9.4, -1.4, 0.6)];
    o.push(add(crate::kits::folk::curve(&skin, &[0.4, 0.8, 0.75, 0.6, 0.4]), 0.08));
    o.push(add(crate::sdf::Ellipsoid(skin[0], v(0.8, 0.7, 0.5), M3::ID), 0.1));
    o.push(add(Sphere(skin[4], 0.5), 0.1));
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
    fn feet_reach() {
        let j = joints();
        assert!((j.ankle[-1.0] - FEET[0]).len() < 0.05 && (j.ankle[1.0] - FEET[1]).len() < 0.05);
    }

    /// Both mouths are close to the mouse, and neither has it.
    #[test]
    fn neither_reaches_the_mouse() {
        let j = joints();
        let prey = j.on_head(v(0.0, 0.0, 3.2));
        for s in [-1.0, 1.0] {
            let (p, look) = way(&j, s);
            let gap = (p[6] + look * (3.75 * BITE) - prey).len();
            assert!((1.2..4.0).contains(&gap), "{gap}");
        }
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}

//! Yuan-ti Malison (Type 1) (#1085), Medium, 25 mm base: the body of a priest, the head of a cobra. It offers the cup of welcome, filled by
//! itself a moment ago. The mouse that tastes everything first has done its duty.
use crate::geom::{rot, v, UP, V3};
use crate::kits::cult::{belt, hem, robe, sleeve};
use crate::kits::folk::{at, curve, grip, mouse, Local, H};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::kits::temple_folk::paved;
use crate::kits::vampires::goblet;
use crate::kits::yuan_ti::{head, hood, poison};
use crate::sdf::{add, sub, Cone, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const CUP: V3 = at(-4.6, -8.2, 21.6);
const PALM: V3 = at(6.6, -4.2, 22.4);

fn joints() -> Joints {
    Pose {
        pelvis: at(0.0, 1.0, 14.6),
        chest_rot: v(4.0, 0.0, -8.0),
        head_rot: v(6.0, 0.0, -12.0),
        ankle: Sides(at(-2.0, 0.4, 1.5), at(2.0, 1.4, 1.5)),
        hand: Sides(CUP, PALM),
        elbow_pole: Sides(v(-0.8, 0.0, -1.0), v(0.8, 0.2, -1.0)),
        ..Pose::default()
    }
    .solve()
}

fn dress(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.0, 0.98);
    let g = robe(j, H + 0.5, 0.0, [5.6, 5.2], 7.0);
    o.push(hem(cfg, &g));
    // a broad stole down the front, with a serpent's rings
    for x in [-1.0, 1.0] {
        let line: Vec<V3> = [3.4, 1.0, -2.0, -6.0, -11.0].iter().map(|z| g.on(x * 13.0, *z, 0.1).0).collect();
        o.push(add(curve(&line, &[cfg.pick(0.4, 0.52)]), 0.08));
    }
    for i in 0..5 {
        let z = -1.6 - 2.1 * f64::from(i);
        let ring: Vec<V3> = (0..=12).map(|k| { let (s, c) = (30.0 * f64::from(k)).to_radians().sin_cos(); g.on(6.5 * s, z + 0.62 * c, 0.1).0 }).collect();
        o.push(add(curve(&ring, &[cfg.pick(0.24, 0.38)]), 0.05));
    }
    o.extend(belt(cfg, &g, 0.0, 0.01));
    o.insert(0, add(g, 0.1));
    for s in [-1.0, 1.0] {
        o.extend(sleeve(cfg, j, s, 0.72));
        o.push(add(Cone(j.wrist[s], j.hand[s], 0.66, 0.66), 0.15));
    }
    // collar of gold plates over the shoulders
    let n = Local(j.neck - j.rc * v(0.0, 0.0, 0.9), j.rc * rot(10.0, 0.0, 0.0), 1.0);
    for i in 0..15 {
        let (s, k) = (24.0 * f64::from(i)).to_radians().sin_cos();
        o.push(add(n.cone([1.9 * s, 0.2 - 1.7 * k, 0.3], [3.3 * s, 0.2 - 2.5 * k, -1.1], 0.55, cfg.pick(0.5, 0.58)), 0.08));
        o.push(add(n.sphere([3.35 * s, 0.2 - 2.55 * k, -1.2], cfg.pick(0.42, 0.52)), 0.05));
    }
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = vec![paved(cfg, DIAM, 5.0, 10851)];
    o.extend(dress(cfg, j));
    let l = Local(j.head, j.rh, j.hs);
    o.push(add(Cone(j.neck - UP * 0.6, j.on_head(v(0.0, 0.7, -0.4)), 1.35, 1.3), 0.4));
    o.extend(hood(cfg, &l, 3.7));
    o.extend(head(cfg, &l, 0.0));
    // the cup: poison runs over its edge
    let h = j.hand[-1.0];
    let c = Local(h - UP * 1.05, rot(-4.0, 0.0, 0.0), 1.1);
    o.extend(goblet(cfg, &c));
    o.push(add(c.ell([0.0, 0.0, 3.0], [0.85, 0.85, 0.4]), 0.05));
    o.push(add(c.tube(&[[0.2, -0.8, 3.45], [0.3, -1.25, 3.0], [0.25, -1.1, 2.1]], &[cfg.pick(0.32, 0.45)]), 0.08));
    o.push(add(c.sphere([0.25, -1.1, 1.9], cfg.pick(0.42, 0.52)), 0.06));
    o.extend(grip(cfg, h, UP, (j.wrist[-1.0] - h).with_z(0.0).unit(), cfg.r_haft(0.46), 1.0, 1.0));
    // the other hand has more
    let h = j.hand[1.0];
    o.extend(pose::open_hand(cfg, h, v(0.35, -0.9, 0.15), v(-0.1, 0.0, 1.0), 1.05, 1.0));
    let q = h + v(0.1, -0.5, 2.6);
    o.push(add(Cone(h, q, 0.8, 0.8), 0.2));
    o.extend(poison(cfg, q, 1.9, 10852));
    // the taster, on its back
    let m = Local(at(4.6, -8.2, 0.9), rot(84.0, 0.0, 62.0), 1.15);
    o.extend(mouse(cfg, &m, &[[0.0, 0.7, 0.2], [0.7, 1.0, -0.8], [0.2, 0.7, -2.0]]));
    o.push(add(m.ell([0.0, 0.6, 0.9], [0.8, 0.6, 1.0]), 0.2));
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            o.push(sub(m.cone([s * 0.45, -0.75, 1.75], [s * 0.15, -0.6, 1.45], 0.07, 0.07), 0.02));
        }
    }
    // the cup before this one
    let e = Local(at(-3.4, -9.4, 1.05), rot(78.0, 0.0, 120.0), 0.8);
    o.extend(goblet(cfg, &e));
    o.push(add(Sphere(at(-3.4, -9.4, 0.4), 0.7), 0.1));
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
    fn hands_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], CUP), (j.hand[1.0], PALM)] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}

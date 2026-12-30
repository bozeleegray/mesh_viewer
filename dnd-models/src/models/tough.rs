//! Tough (#1081), Medium, 25 mm base: the protection money is due. One hand is held out for it, the mace lies ready on the shoulder,
//! the stool of the last one who asked for a week more is in pieces. A kitten looks out of the vest; nobody mentions the kitten.
use crate::geom::{basis, rot, v, UP, V3};
use crate::kits::folk::{at, face, grip, Local, Mouth, H};
use crate::kits::legends::floor;
use crate::kits::person::open_hand;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt::{self, disc};
use crate::kits::toughs::{belt, crossbow};
use crate::kits::troupe::{boards, boot, dressed};
use crate::sdf::{add, sub, Cone, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const S: f64 = 1.04;
const FEET: [V3; 2] = [at(-3.0, 1.0, 1.45), at(3.1, -0.4, 1.45)];
const HAFT: V3 = at(-6.6, -4.2, 20.4);
const PALM: V3 = at(4.8, -7.4, 17.4);

/// From the hand over the shoulder to the head of the mace.
fn lean() -> V3 {
    v(0.1, 0.76, 0.64).unit()
}

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(0.0, 0.8, 14.9),
        pelvis_rot: v(-2.0, 0.0, 6.0),
        chest_rot: v(2.0, 0.0, -2.0),
        head_rot: v(8.0, 7.0, 4.0),
        head_scale: 1.1,
        span_mul: 1.1,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(HAFT, PALM),
        elbow_pole: Sides(v(-1.0, 0.0, -0.8), v(1.0, 0.3, -0.7)),
        toe: Sides(v(-0.5, -1.0, 0.0), v(0.45, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Shirt with rolled sleeves, a vest that hangs open, belt, boots, bandaged knuckles.
fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = dressed(j, 1.16, 1.24, 1.12);
    let c = Local(j.chest, j.rc, S);
    let p = Local(j.pelvis, j.rp, S);
    o.push(add(p.ell([0.0, -1.0, 2.7], [2.7, 2.1, 2.3]), 0.6)); // belly
    for s in [-1.0, 1.0] {
        o.extend(boot(cfg, j, s, 0.6));
        let (sh, e, w) = (j.sh[s], j.elbow[s], j.wrist[s]);
        o.push(add(Ring(e.lerp(w, 0.1), (w - e).unit(), 1.12, 0.5), 0.15)); // rolled sleeve
        o.push(add(Ring(sh.lerp(e, 0.3), (e - sh).unit(), 1.5, cfg.pick(0.36, 0.48)), 0.15)); // arm hole of the vest
        for t in [0.72, 0.86, 1.0] {
            o.push(add(Ring(e.lerp(w, t), (w - e + v(0.0, 0.3, 0.2)).unit(), 0.74, cfg.pick(0.26, 0.36)), 0.06));
        }
        // front of the vest, its edge and buttons
        let edge = [[1.4 * s, -1.6, 3.2], [2.1 * s, -2.35, 1.2], [2.3 * s, -2.4, -1.2], [2.35 * s, -2.5, -3.6], [2.2 * s, -2.35, -5.2]];
        o.push(add(c.tube(&edge, &[0.6, 0.62, 0.62, 0.62, 0.52]), 0.12));
        let side = edge.map(|q| [q[0] + 0.85 * s, q[1] + 0.95, q[2]]);
        o.push(add(c.tube(&side, &[0.8]), 0.35));
        for z in [0.6, -1.0, -2.6] {
            o.push(add(c.sphere([2.25 * s, -3.0, z], cfg.pick(0.34, 0.48)), 0.04));
        }
    }
    o.extend(belt(cfg, j, 1.0, [3.3, 2.75]));
    // purse that is not full yet
    o.push(add(p.ell([-2.7, -2.0, -0.6], [0.95, 0.85, 1.15]), 0.12));
    o.push(add(Ring(p.p(-2.65, -1.95, 0.5), p.dir(0.0, 0.0, 1.0), 0.5, cfg.pick(0.3, 0.42)), 0.06));
    // strap of the crossbow
    let strap = [[-3.1, -0.9, 3.1], [-1.6, -2.45, 2.1], [-0.2, -2.85, 0.1], [0.9, -3.1, -1.9], [2.4, -2.5, -3.6]];
    for d in [-0.3, 0.3] {
        o.push(add(c.tube(&strap.map(|q| [q[0] + d, q[1], q[2] + d]), &[cfg.pick(0.42, 0.52)]), 0.1));
    }
    let back = basis(j.rc * v(0.62, 0.0, 0.78), j.rc * v(0.0, -1.0, 0.0));
    o.extend(crossbow(cfg, &Local(c.p(0.0, 3.0, -0.4), back, 1.0)));
    o
}

/// Shaved head, stubble, a nose broken twice, a torn ear and a scar over the brow.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![add(Cone(j.neck - UP * 1.2, j.on_head(v(0.0, 0.5, -0.9)), 1.6, 1.5), 0.4)];
    o.extend(face(cfg, &l, Mouth::Shut, (0.0, 0.0), (0.4, 0.46), 0.0));
    o.push(add(l.ell([0.0, -1.1, -1.7], [1.35, 1.0, 0.75]), 0.4)); // jaw
    o.push(add(l.ell([0.22, -2.3, -0.15], [0.32, 0.3, 0.4]), 0.12)); // hump of the nose
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 0.2, -2.12, 0.42], [s * 0.8, -2.12, 0.6], [s * 1.45, -1.65, 0.6]], &[0.3, 0.34, 0.24]), 0.1));
    }
    o.push(sub(l.tube(&[[0.75, -2.3, 1.35], [0.95, -2.3, 0.6], [1.15, -2.0, -0.5]], &[cfg.pick(0.13, 0.2)]), 0.05));
    o.push(sub(l.sphere([-2.35, 0.1, 0.55], 0.36), 0.05));
    o.push(add(Ring(l.p(2.15, 0.0, -0.95), l.dir(1.0, 0.0, 0.0), 0.42, cfg.pick(0.24, 0.36)), 0.05));
    // folds at the back of the neck
    for z in [-1.1, -1.8] {
        o.push(sub(l.tube(&[[-1.1, 1.8, z], [0.0, 2.2, z - 0.1], [1.1, 1.8, z]], &[cfg.pick(0.12, 0.2)]), 0.08));
    }
    o
}

/// Mace with six flanges.
fn mace(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (h, d) = (j.hand[-1.0], lean());
    let r = cfg.r_haft(0.5);
    let e = h + d * 9.6;
    let mut o = vec![add(Cone(h - d * 2.4, e, r, r), 0.05), add(Sphere(h - d * 2.5, 0.85), 0.06), add(Cone(e - d * 1.2, e + d * 1.3, 1.0, 1.0), 0.1)];
    o.push(add(Cone(e + d * 1.6, e + d * 2.9, 0.75, cfg.pick(0.25, 0.42)), 0.08));
    for t in [-1.9, 1.9] {
        o.push(add(Ring(e + d * t, d, 0.72, cfg.pick(0.34, 0.45)), 0.06));
    }
    let m = basis(d, UP);
    for i in 0..6 {
        let (s, c) = (60.0 * f64::from(i)).to_radians().sin_cos();
        let q = m.0[0] * s + m.0[1] * c;
        let l = Local(e, basis(d, q), 1.0);
        let t = cfg.pick(0.32, 0.5);
        o.push(add(sculpt::hull(e + q * 1.2, &[l.r.0[0], -l.r.0[0], q, q + d * 0.9, q - d * 0.9, -q, d, -d], &[t, t, 0.95, 1.05, 1.05, 1.0, 1.55, 1.55], 2.2), 0.05));
    }
    o.extend(grip(cfg, h, d, v(-0.7, -0.6, 0.2), r, 1.05, 1.0));
    o
}

/// The kitten in the vest: head, ears, two paws over the edge.
fn kitten(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let c = Local(j.chest, j.rc, S);
    let l = Local(c.p(0.55, -3.35, 1.35), j.rc * rot(4.0, -10.0, 14.0), 1.0);
    let mut o = vec![
        add(l.ell([0.0, 0.0, 0.0], [1.25, 1.05, 1.0]), 0.08),
        add(l.ell([0.0, -0.85, -0.3], [0.58, 0.42, 0.38]), 0.12),
        add(l.ell([0.0, 0.5, -1.7], [1.3, 1.1, 1.4]), 0.2),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([0.72 * s, 0.1, 0.6], [1.08 * s, 0.15, 1.6], 0.5, cfg.pick(0.22, 0.45)), 0.1));
        o.push(add(l.sphere([0.5 * s, -0.86, 0.12], cfg.pick(0.26, 0.34)), 0.02));
        o.push(add(l.cone([0.8 * s, -0.1, -1.4], [0.85 * s, -0.75, -1.5], 0.42, 0.46), 0.08));
        if !cfg.fdm {
            o.push(sub(l.sphere([0.5 * s, -1.14, 0.12], 0.1), 0.02));
            o.push(sub(l.cone([0.85 * s, -0.35, 0.85], [1.03 * s, -0.28, 1.35], 0.18, 0.08), 0.04));
        }
    }
    o.push(add(l.sphere([0.0, -1.24, -0.16], cfg.pick(0.16, 0.26)), 0.04));
    o
}

/// The stool: the seat split, one leg still in it.
fn stool(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-6.4, -6.4, 1.1), rot(12.0, 14.0, 20.0), 1.0);
    let r = cfg.pick(0.52, 0.58);
    let mut o = vec![add(l.disc([0.0, 0.0, -0.4], [0.0, 0.0, 0.5], 2.7, 2.7, 0.2), 0.06)];
    o.push(sub(l.tube(&[[-2.9, 0.4, 0.6], [-0.6, -0.3, 0.6], [0.8, 0.5, 0.6], [2.9, 0.0, 0.6]], &[cfg.pick(0.24, 0.32)]), 0.04));
    o.push(add(l.cone([1.3, 1.2, 0.2], [2.1, 2.0, 4.4], 0.62, r), 0.08));
    o.push(add(l.cone([-1.5, 0.8, 0.2], [-1.8, 1.1, 2.0], 0.62, r), 0.08));
    for (a, b) in [(at(6.0, -7.6, 0.75), at(9.2, -4.4, 0.75)), (at(-1.6, -9.6, 0.7), at(2.6, -8.6, 0.75))] {
        o.push(add(Cone(a, b, 0.62, r), 0.08));
    }
    // the coins that were not enough
    for (x, y) in [(4.4, -9.0), (0.4, -6.6), (5.0, -5.4)] {
        o.push(add(disc(at(x, y, 0.1), at(x + 0.1, y, 0.75), 0.75, 0.75, 0.1), 0.03));
    }
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = vec![floor(DIAM, boards(1081, 3.2))];
    o.extend(clothes(cfg, j));
    o.extend(kitten(cfg, j));
    o.extend(head(cfg, j));
    o.extend(mace(cfg, j));
    o.extend(open_hand(cfg, j.hand[1.0], v(-0.05, -1.0, 0.05), v(-0.15, 0.0, 1.0), 1.12, 0.12, 0.5, true));
    o.extend(stool(cfg));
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
        for (a, b) in [(j.hand[-1.0], HAFT), (j.hand[1.0], PALM), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
        // the haft lies on the shoulder: neither through it nor far over it
        let (h, d) = (j.hand[-1.0], lean());
        let q = j.sh[-1.0] - h;
        let gap = (q - d * q.dot(d)).len();
        assert!((1.3..2.4).contains(&gap), "{gap}");
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}

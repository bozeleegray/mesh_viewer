//! Vampire Familiar (#1083), Medium, 25 mm base: dinner is served. The butler bows with the goblet on the tray, and behind the back waits a
//! dagger that drips with shadow. Two small marks on the neck. The shadow on the floor belongs to someone else.
use crate::geom::{basis, linspace, rot, v, UP, V3};
use crate::kits::bandit::dagger;
use crate::kits::city::{brows, combed};
use crate::kits::common::Blade;
use crate::kits::folk::{at, face, grip, Local, Mouth, H};
use crate::kits::legends::floor;
use crate::kits::person::open_hand;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt::{self, disc};
use crate::kits::troupe::{boards, coat, dressed, slipper};
use crate::kits::vampires::{goblet, wisp};
use crate::sdf::{add, sub, Cone, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const FEET: [V3; 2] = [at(-1.9, 2.4, 1.4), at(2.2, 0.6, 1.4)];
const TRAY: V3 = at(5.2, -6.6, 18.6);
const DAGGER: V3 = at(-2.6, 4.4, 16.4);

/// The way the blade points: up across the back.
fn blade() -> V3 {
    v(0.86, 0.38, 0.4).unit()
}

fn joints() -> Joints {
    Pose {
        pelvis: at(0.0, 2.2, 14.7),
        pelvis_rot: v(8.0, 0.0, 0.0),
        chest_rot: v(20.0, 0.0, -4.0),
        head_rot: v(-20.0, 6.0, 8.0),
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(DAGGER, TRAY),
        elbow_pole: Sides(v(-1.0, 0.9, 0.2), v(1.0, 0.2, -0.8)),
        toe: Sides(v(-0.45, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Boards, and on them the master's shadow: horned head, cape, claws.
fn hall(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, boards(1083, 2.9))];
    let t = cfg.pick(0.7, 0.8);
    let flat = |p: &[[f64; 2]], w: &[f64]| {
        let q: Vec<V3> = p.iter().map(|a| at(a[0], a[1], 0.42)).collect();
        add(Blade::new(&q, w, t, UP), 0.05)
    };
    let e = cfg.pick(0.3, 0.45);
    o.push(flat(&[[0.2, 1.4], [-0.2, -2.6], [-0.7, -5.6], [-0.9, -7.2]], &[1.6, 3.6, 3.2, 1.3]));
    o.push(flat(&[[-0.95, -7.4], [-1.1, -9.3]], &[1.0, 1.15]));
    for s in [-1.0, 1.0] {
        o.push(flat(&[[-1.0 + 0.7 * s, -9.4], [-1.2 + 1.7 * s, -10.9]], &[0.6, e])); // ears
        o.push(flat(&[[-0.6 + 2.0 * s, -4.6], [-0.7 + 5.4 * s, -5.6], [-0.9 + 6.9 * s, -7.6]], &[1.3, 0.8, 0.7]));
        for k in [-0.9, 0.0, 0.9] {
            let a = [-0.9 + 6.9 * s, -7.6];
            o.push(flat(&[a, [a[0] + 0.9 * k - 0.3 * s, a[1] - 1.7 + 0.35 * f64::abs(k)]], &[0.45, e]));
        }
    }
    o
}

/// Tailcoat, waistcoat with buttons, bow tie, white gloves.
fn livery(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (mut o, edge) = coat(cfg, j, H + 5.4, 0.0, [4.1, 4.5], [26.0, 84.0]);
    o.extend(dressed(j, 0.94, 1.0, 0.94));
    o.extend(edge);
    let c = Local(j.chest, j.rc, 1.0);
    for s in [-1.0, 1.0] {
        o.extend(slipper(cfg, j, s));
        // lapel
        o.push(add(c.tube(&[[1.5 * s, -1.5, 3.0], [1.75 * s, -2.35, 1.2], [1.0 * s, -2.6, -1.2]], &[0.6, 0.75, cfg.pick(0.4, 0.5)]), 0.1));
        // bow tie
        o.push(add(c.cone([0.2 * s, -2.05, 2.75], [1.05 * s, -2.05, 2.8], 0.36, 0.62), 0.05));
        let (e, w) = (j.elbow[s], j.wrist[s]);
        o.push(add(Ring(e.lerp(w, 0.93), (w - e).unit(), 0.76, cfg.pick(0.34, 0.45)), 0.06));
        o.push(add(c.sphere([2.2 * s, -2.0, -0.3], cfg.pick(0.34, 0.46)), 0.05));
    }
    o.push(add(c.sphere([0.0, -2.2, 2.75], 0.48), 0.05));
    for z in linspace(1.3, -2.3, 4) {
        o.push(add(c.sphere([0.0, -2.35 + 0.02 * z * z, z], cfg.pick(0.32, 0.46)), 0.05));
    }
    // watch chain
    o.push(add(c.tube(&[[0.0, -2.35, -1.2], [1.1, -2.3, -2.3], [2.1, -1.8, -1.5]], &[cfg.pick(0.32, 0.45)]), 0.06));
    o
}

/// Hollow cheeks, eyes turned up to the guest, a thin smile, hair parted with great care.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs * 0.98);
    let neck = (j.neck - UP * 0.8, j.on_head(v(0.0, 0.3, -0.8)));
    let mut o = vec![add(Cone(neck.0, neck.1, 1.05, 0.98), 0.3)];
    o.extend(face(cfg, &l, Mouth::Shut, (-0.06, 0.16), (0.5, 0.28), 1.0));
    o.extend(brows(cfg, &l, [(0.5, 0.78), (0.54, 0.84)], 0.23));
    o.extend(combed(cfg, &l, [0.0, 2.1, -0.9], 74.0));
    o.push(sub(l.tube(&[[0.7, -1.45, 1.9], [0.85, -0.3, 2.62], [0.75, 1.0, 2.4]], &[cfg.pick(0.16, 0.24)]), 0.06)); // parting
    for s in [-1.0, 1.0] {
        o.push(sub(l.tube(&[[0.6 * s, -2.05, -1.38], [0.85 * s, -1.9, -1.2]], &[cfg.pick(0.09, 0.14)]), 0.03));
    }
    // the bite, on the left side of the neck
    let (q, side) = (neck.0.lerp(neck.1, 0.62), (l.dir(1.0, -0.55, 0.0)).perp(neck.1 - neck.0).unit());
    for d in [-0.36, 0.36] {
        o.push(sub(Sphere(q + side * 1.05 + (neck.1 - neck.0).unit().cross(side) * d, cfg.pick(0.2, 0.27)), 0.03));
    }
    o
}

/// Tray on the fingertips, with the goblet and a covered dish.
fn service(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[1.0];
    let mut o = open_hand(cfg, h, v(-0.15, -1.0, 0.12), UP, 1.0, 0.25, 0.8, true);
    let c = h + v(0.0, -0.4, 0.85);
    let t = cfg.pick(0.34, 0.5);
    o.push(add(disc(c - UP * t, c + UP * t, 2.9, 3.05, 0.15), 0.08));
    o.push(add(Ring(c + UP * (0.8 * t), UP, 2.85, cfg.pick(0.34, 0.46)), 0.06));
    o.extend(goblet(cfg, &Local(c + v(-1.2, -0.6, t), rot(0.0, 0.0, 0.0), 1.0)));
    let d = Local(c + v(1.2, 0.7, t), rot(0.0, 0.0, 0.0), 1.0);
    o.push(add(d.ell([0.0, 0.0, 0.0], [1.45, 1.45, 1.6]), 0.05));
    o.push(add(d.sphere([0.0, 0.0, 1.85], cfg.pick(0.4, 0.5)), 0.08));
    o
}

/// The dagger behind the back; darkness runs off its edge.
fn umbral(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (h, d) = (j.hand[-1.0], blade());
    let l = Local(h + d * 1.1, basis(d, v(0.0, 1.0, -0.2)), 1.15);
    let mut o = dagger(cfg, &l, 5.6);
    let back = (j.wrist[-1.0] - h).perp(d).unit();
    o.extend(grip(cfg, h, d, back, cfg.r_haft(0.42), 0.92, 1.0));
    let p = |t: f64| l.p(0.0, 0.0, t);
    o.push(wisp(cfg, &[p(1.6), p(1.8) + v(0.3, 1.0, -2.0), p(2.2) + v(-0.4, 1.7, -4.2), p(1.4) + v(0.5, 2.0, -6.4)], [0.75, 0.36]));
    o.push(wisp(cfg, &[p(3.6), p(4.0) + v(0.6, 0.9, -1.8), p(3.9) + v(1.0, 0.7, -4.4), p(4.6) + v(0.8, 1.6, -6.2)], [0.7, 0.36]));
    o.push(wisp(cfg, &[p(5.0), p(6.2) + v(0.4, 0.2, 0.9), p(6.0) + v(1.0, 0.4, 2.8), p(7.0) + v(0.4, 0.3, 4.2)], [0.62, 0.34]));
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = hall(cfg);
    o.extend(livery(cfg, j));
    o.extend(head(cfg, j));
    o.extend(service(cfg, j));
    o.extend(umbral(cfg, j));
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
        for (a, b) in [(j.hand[-1.0], DAGGER), (j.hand[1.0], TRAY), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}

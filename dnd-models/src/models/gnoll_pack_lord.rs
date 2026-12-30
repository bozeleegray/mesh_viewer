//! Gnoll Pack Lord (#1058), Medium, 25 mm base: the best piece belongs to the leader. He cracks his bone whip over the pack and holds up a
//! haunch as his share. A pup on a rock has its teeth in the other end and has never heard of rank.
use crate::geom::{basis, rot, v, UP, V3};
use crate::kits::folk::{at, boulder, curve, Local, H};
use crate::kits::gnoll::grip_hand;
use crate::kits::hyena::{self, Gnoll};
use crate::kits::legends::{floor, soil};
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, sculpt};
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const WHIP: V3 = at(-8.2, -2.0, 30.5);
const HAUNCH: V3 = at(5.9, -5.6, 22.0);
const HANDLE: V3 = v(0.1, 0.45, 0.9);
/// Along the bone in the haunch, from the hand to the meat.
const BONE: V3 = v(0.14, -0.12, -1.0);

fn gnoll() -> Gnoll {
    let p = Pose {
        pelvis: at(0.0, 1.9, 15.2),
        pelvis_rot: v(10.0, 0.0, 4.0),
        chest_rot: v(16.0, 0.0, 6.0),
        hand: Sides(WHIP, HAUNCH),
        elbow_pole: Sides(v(-1.0, 0.6, -0.3), v(1.0, 0.6, -0.8)),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.1, -1.0, 0.0)),
        ..Pose::default()
    };
    hyena::stand(p, Sides(at(-4.2, 1.6, 1.1), at(2.6, -2.6, 1.1)), v(8.0, 0.0, 30.0), v(0.4, -3.0, 2.0))
}

/// The whip: a tibia for a handle, then the backbone of something long, round behind him and down to the ground.
fn whip(cfg: &Cfg, g: &Gnoll) -> Vec<Op> {
    let h = g.j.hand[-1.0];
    let d = HANDLE.unit();
    let r = cfg.r_haft(0.5);
    let mut o = bones::bone(cfg, h - d * 2.4, h + d * 2.6, r, 0.95);
    let line = [h + d * 2.4, h + v(1.6, 4.0, 5.0), at(-1.6, 6.8, 34.0), at(4.4, 8.6, 29.0), at(8.0, 7.6, 21.0), at(9.6, 4.6, 13.0), at(9.9, 1.6, 6.0), at(9.0, -0.6, 0.5)];
    o.extend(hyena::vertebrae(cfg, &line, [0.98, 0.62], v(0.3, 1.0, 0.3)));
    let (a, b) = grip_hand(cfg, h, d, (h - g.j.elbow[-1.0]).perp(d).unit() * -1.0, r, 1.0);
    o.extend(a);
    o.extend(b);
    o
}

/// The haunch in the left hand.
fn haunch(cfg: &Cfg, g: &Gnoll) -> Vec<Op> {
    let h = g.j.hand[1.0];
    let d = BONE.unit();
    let r = cfg.r_haft(0.52);
    let mut o = bones::bone(cfg, h - d * 2.2, h + d * 5.0, r, 0.95);
    let m = basis(d, v(0.0, -1.0, 0.0));
    o.push(add(Ellipsoid(h + d * 4.7, v(2.1, 1.8, 2.7), m), 0.2));
    o.push(add(Ellipsoid(h + d * 6.2, v(1.5, 1.35, 1.5), m), 0.4));
    if !cfg.fdm {
        for z in [3.4, 4.6, 5.8] {
            // grain of the meat
            o.push(sub(curve(&[h + d * z - m.0[0] * 1.7 + m.0[1] * 1.0, h + d * (z + 0.5) + m.0[1] * 1.85, h + d * z + m.0[0] * 1.7 + m.0[1] * 1.0], &[0.12, 0.2, 0.12]), 0.1));
        }
    }
    let (a, b) = grip_hand(cfg, h, d, (h - g.j.elbow[1.0]).perp(d).unit() * -1.0, r, -1.0);
    o.extend(a);
    o.extend(b);
    o
}

/// The pup, on its hind legs on a rock, hanging on with its teeth.
fn pup(cfg: &Cfg, g: &Gnoll) -> Vec<Op> {
    let rock = at(6.4, -6.6, 1.6);
    let bite = g.j.hand[1.0] + BONE.unit() * 7.6;
    let mut o = vec![add(boulder(rock, v(3.2, 2.9, 3.4), rot(0.0, 0.0, 20.0), 5801), 0.2)];
    let hip = rock + v(0.3, 0.2, 5.2);
    let neck = bite + v(0.5, 0.5, -1.9);
    o.push(add(Cone(hip, neck, 1.35, 1.1), 0.1));
    o.push(add(Sphere(hip - UP * 0.1, 1.5), 0.3));
    // head: the muzzle up in the meat
    let l = Local(bite + v(0.35, 0.3, -1.0), rot(-72.0, 0.0, 12.0), 0.62);
    o.push(add(l.ell([0.0, 0.2, 0.0], [1.95, 2.0, 1.75]), 0.2));
    o.push(add(l.cone([0.0, -1.2, -0.3], [0.0, -3.0, -0.5], 1.1, 0.85), 0.25));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell_r([s * 1.55, 0.9, 1.5], [1.05, cfg.pick(0.5, 0.75), 1.3], rot(0.0, s * 30.0, 0.0)), 0.1));
        o.extend(crate::kits::legends::eye(cfg, &l, [s * 0.95, -1.05, 0.95], 0.6, [s * 0.5, -0.6, 0.7], [0.45, 0.45]));
        // forepaws against the haunch, hind legs on the rock
        let paw = bite + v(1.5 * s, -0.2, 0.6);
        o.push(add(curve(&[neck + v(0.8 * s, 0.0, -0.8), neck + v(1.7 * s, -0.4, 0.4), paw], &[0.62, 0.55, 0.55]), 0.15));
        let foot = rock + v(1.3 * s, -0.5, 2.9);
        o.push(add(curve(&[hip + v(0.7 * s, 0.0, 0.0), hip + v(1.5 * s, -1.0, -0.9), foot], &[0.85, 0.7, 0.55]), 0.15));
        o.push(add(Ellipsoid(foot - v(0.0, 0.5, 0.0), v(0.62, 0.95, 0.5), crate::geom::M3::ID), 0.12));
    }
    o.push(add(curve(&[hip + v(0.0, 1.1, 0.0), hip + v(0.3, 2.0, 0.9), hip + v(0.5, 2.1, 2.3)], &[0.6, 0.62, 0.45]), 0.15));
    o
}

/// Three bone javelins in a hide case on the back, a strap across the chest, fangs round the neck.
fn gear(cfg: &Cfg, g: &Gnoll) -> Vec<Op> {
    let l = Local(g.j.chest, g.j.rc, g.j.s);
    let (a, b) = (l.p(-1.6, 3.4, -3.6), l.p(1.2, 3.6, 3.0));
    let d = (b - a).unit();
    let mut o = vec![add(sculpt::disc(a, b, 1.35, 1.6, 0.2), 0.2)];
    for (i, x) in [-0.75, 0.0, 0.75].into_iter().enumerate() {
        let q = b + l.r * v(x, 0.35 * x, 0.0);
        let e = q + d * (4.6 + 0.8 * i as f64) + l.r * v(0.9 * x, 0.0, 0.0);
        o.push(add(Cone(q - d * 2.0, e, cfg.r_haft(0.5), cfg.r_haft(0.45)), 0.08));
        o.push(add(Cone(e - d * 0.2, e + d * 1.9, 0.75, cfg.pick(0.25, 0.45)), 0.08));
    }
    o.push(add(l.tube(&[[1.6, 2.6, 3.0], [2.5, 0.2, 3.7], [1.4, -2.6, 2.0], [-1.2, -3.0, -0.8], [-3.0, -1.4, -2.6], [-1.8, 2.4, -3.2]], &[cfg.pick(0.5, 0.58)]), 0.1));
    o
}

fn parts(cfg: &Cfg, g: &Gnoll) -> Vec<Op> {
    let mut ops = vec![floor(DIAM, soil(cfg, 5802))];
    let hands = g.j.hand;
    ops.extend(hyena::body(cfg, g, 5803, move |p| (p - hands.0).len() > 3.0 && (p - hands.1).len() > 3.0));
    ops.extend(hyena::head(cfg, &g.head, 26.0, [0.35, -1.0, -0.2]));
    ops.extend(hyena::mane(cfg, g, 2.0));
    ops.extend(hyena::tail(cfg, g, &[at(-2.6, 7.6, 11.0), at(-4.6, 8.4, 7.0)]));
    ops.extend(hyena::loincloth(cfg, g));
    ops.extend(gear(cfg, g));
    ops.extend(whip(cfg, g));
    ops.extend(haunch(cfg, g));
    ops.extend(pup(cfg, g));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let g = gnoll();
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg, &g))?, &[("top", g.head.p(0.0, 0.1, 1.7)[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let g = gnoll();
        for (a, b) in [(g.j.hand[-1.0], WHIP), (g.j.hand[1.0], HAUNCH)] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
        assert!((g.head.p(0.0, -3.0, 0.0) - HAUNCH).len() > 4.0, "hand in the muzzle");
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, |cfg| parts(cfg, &gnoll()));
    }

}

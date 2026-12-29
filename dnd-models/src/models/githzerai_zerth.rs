//! Githzerai Zerth (#1057), Medium, 25 mm base: order in Limbo. He stands on one foot on two balanced stones in a raked garden, the other
//! knee drawn up, and strikes with an open palm; the blow of his mind runs ahead of it in a coil. A frog at the edge of the garden practices
//! the same stance.
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::animal_lord::band;
use crate::kits::folk::{at, boulder, curve, plait, shoe, Gown, Local, Mouth, H};
use crate::kits::gith;
use crate::kits::legends::floor;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Top of the upper stone.
const STONE: f64 = 5.1;
const FEET: [V3; 2] = [at(-0.2, 0.4, STONE + 0.9), at(2.7, -3.0, 13.4)];
const PALM: V3 = at(-1.9, -8.8, 26.6);
const FIST: V3 = at(5.1, 1.8, 21.8);

fn joints() -> Joints {
    Pose {
        scale: 1.0,
        pelvis: at(0.2, 0.8, 18.9),
        pelvis_rot: v(2.0, 0.0, 4.0),
        chest_rot: v(4.0, 0.0, 20.0),
        head_rot: v(-4.0, 0.0, -20.0),
        head_scale: 1.12,
        ankle: Sides(FEET[0], FEET[1]),
        knee_pole: Sides(v(-0.3, -1.0, 0.0), v(0.35, -1.0, 0.6)),
        hand: Sides(PALM, FIST),
        elbow_pole: Sides(v(-0.8, 0.2, -0.7), v(0.6, 1.0, -0.2)),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.1, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Gravel raked in rings round the two stones.
fn garden() -> Vec<Op> {
    let rings = |x: f64, y: f64| 0.36 + 0.24 * (3.6 * (x / 1.08).hypot(y)).cos();
    vec![
        floor(DIAM, rings),
        add(boulder(at(0.0, 0.0, 0.9), v(5.2, 4.6, 1.7), rot(0.0, 0.0, 15.0), 2701), 0.1),
        add(boulder(at(0.2, 0.1, 3.6), v(3.2, 2.9, STONE - 3.6), rot(0.0, 0.0, 70.0), 2702), 0.05),
    ]
}

/// Shirt crossed on the breast, wide trousers tied at the shin, a short skirt slit at the side, sash and wrapped forearms.
fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.0, 0.94);
    let c = Local(j.chest, j.rc, j.s);
    let p = Local(j.pelvis, j.rp, j.s);
    for s in [-1.0, 1.0] {
        o.extend(pose::arm(j, s, 0.92, true));
        o.extend(pose::leg(j, s, 1.14));
        o.extend(shoe(j.ankle[s], j.toe[s], 0.94));
        let (k, a) = (j.knee[s], j.ankle[s]);
        o.push(add(Cone(k.lerp(a, 0.25), k.lerp(a, 0.62), 1.3, 1.45), 0.3)); // the bunched trouser leg
        for t in [0.68, 0.78, 0.88] {
            o.push(band(cfg, k, a, t, 0.98));
        }
        let (e, w) = (j.elbow[s], j.wrist[s]);
        for t in [0.3, 0.44, 0.58, 0.72, 0.86] {
            o.push(band(cfg, e, w, t, 0.86 - 0.2 * t));
        }
        // cap of the sleeve
        o.push(add(Cone(j.sh[s], j.sh[s].lerp(e, 0.45), 1.5, 1.42), 0.2));
        o.push(add(Ring(j.sh[s].lerp(e, 0.45), (e - j.sh[s]).unit(), 1.3, cfg.pick(0.27, 0.42)), 0.06));
        // hem of the shirt from the neck to the other hip
        let hem = [c.p(s * 1.2, 0.7, 3.4), c.p(s * 1.1, -1.6, 2.6), c.p(-s * 0.2, -2.45, 0.6), c.p(-s * 1.7, -1.95, -2.0)];
        o.push(add(curve(&hem, &[cfg.pick(0.38, 0.5)]), 0.1));
    }
    let g = Gown {
        rows: vec![[-3.6, 3.7, 3.1, 0.0, 0.0], [-1.0, 3.35, 2.6, 0.0, 0.0], [2.6, 2.75, 2.05, 0.0, 0.0]],
        folds: |a: f64, z: f64| 0.24 * ((1.5 - z) / 5.0).clamp(0.0, 1.0) * (7.0 * a).cos(),
        frame: p,
    };
    for z in [1.5, 2.3] {
        o.push(add(g.band(-180.0, 180.0, z, 0.15, cfg.pick(0.52, 0.6)), 0.08));
    }
    // knot and the ends of the sash, blown to the side
    let q = g.on(48.0, 1.9, 0.5).0;
    o.push(add(Sphere(q, 0.85), 0.1));
    for (d, k) in [(0.0, 1.0), (1.3, 0.8)] {
        o.push(add(curve(&[q, q + v(1.5, 0.6, -0.4 - d), q + v(3.0, 2.2, 0.2 - 1.6 * d), q + v(4.3 * k, 4.4, -0.8 - 2.0 * d)], &[0.55, 0.62, 0.72, cfg.pick(0.4, 0.55)]), 0.1));
    }
    o.push(add(g, 0.3));
    o
}

/// Shaved head with a single braid that swings with the turn of the shoulders.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs * 0.97);
    let mut o = gith::head(cfg, &l, Mouth::Shut, (-0.04, 0.0), false);
    let a = l.p(0.0, 1.7, 1.5);
    o.push(add(Sphere(a, 0.62), 0.2));
    let braid = [a, a + v(1.0, 1.5, 0.3), a + v(2.8, 2.6, -1.0), a + v(4.4, 3.0, -3.2)];
    o.push(add(gith::cord(cfg, &braid, 0.42), 0.05)); // holds the lobes together
    o.extend(plait(cfg, &braid, UP, 0.72));
    o
}

/// Open palm with the coil of force in front of it, and the fist at the hip.
fn hands(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = Vec::new();
    let r = j.hand[-1.0];
    for s in [-1.0, 1.0] {
        o.push(add(Cone(j.wrist[s], j.hand[s], 0.64, 0.68), 0.15));
    }
    o.extend(pose::open_hand(cfg, r + v(0.0, -0.2, 0.2), v(0.0, -0.12, 1.0), v(0.0, -1.0, 0.0), 1.0, 0.7));
    let n = 26;
    let line: Vec<V3> = (0..=n)
        .map(|i| {
            let t = f64::from(i) / f64::from(n);
            let (a, q) = (std::f64::consts::TAU * 2.4 * t, 0.3 + 2.5 * t);
            r + v(q * a.cos(), -0.65 - 1.5 * t, 0.2 + q * a.sin())
        })
        .collect();
    o.push(add(curve(&line, &[0.6, cfg.r_haft(0.46), cfg.r_haft(0.42)]), 0.06));
    let (body, det) = pose::fist(cfg, j.hand[1.0], v(1.0, 0.1, 0.0), v(0.0, 0.1, -1.0), 0.98);
    o.extend(body);
    o.extend(det);
    o
}

/// Frog on its left leg, the right one drawn up, a forefoot stretched out against the enemy.
fn frog(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let t = |r: f64| cfg.pick(r, r.max(0.5 / l.s));
    let mut o = vec![
        add(boulder(l.p(0.0, 0.0, -0.2), v(1.9, 1.6, 0.9), M3::ID, 2703), 0.05),
        add(l.ell_r([0.0, 0.1, 3.4], [0.95, 0.9, 1.35], rot(16.0, 0.0, 0.0)), 0.1),
        add(l.ell([0.0, -0.45, 4.75], [1.05, 0.95, 0.62]), 0.2),
        sub(l.tube(&[[-0.95, -0.7, 4.7], [0.0, -1.42, 4.62], [0.95, -0.7, 4.7]], &[0.1]), 0.03),
        // the leg it stands on
        add(l.tube(&[[0.5, 0.3, 2.5], [1.0, -0.4, 1.7], [0.3, 0.35, 1.0]], &[0.55, t(0.46), t(0.4)]), 0.12),
        add(l.cone([0.3, 0.35, 0.95], [0.3, -1.0, 0.75], t(0.4), t(0.36)), 0.1),
        // the raised one
        add(l.tube(&[[-0.5, 0.2, 2.6], [-0.95, -1.35, 3.1], [-0.75, -1.0, 1.75]], &[0.55, t(0.46), t(0.4)]), 0.12),
        add(l.cone([-0.75, -1.0, 1.75], [-0.8, -1.9, 1.5], t(0.4), t(0.36)), 0.1),
        // arms: one out, one at the side
        add(l.tube(&[[-0.75, -0.2, 3.9], [-0.95, -1.2, 3.9], [-0.6, -2.1, 4.2]], &[t(0.42), t(0.38), t(0.42)]), 0.1),
        add(l.tube(&[[0.75, -0.1, 3.9], [1.5, 0.3, 3.4], [0.95, -0.35, 2.9]], &[t(0.42), t(0.38), t(0.42)]), 0.1),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.62, -0.5, 5.25], 0.42), 0.06));
        o.push(sub(l.ell([s * 0.66, -0.93, 5.3], [0.22, 0.14, 0.1]), 0.02));
    }
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut ops = garden();
    ops.extend(clothes(cfg, j));
    ops.extend(head(cfg, j));
    ops.extend(hands(cfg, j));
    ops.extend(frog(cfg, &Local(at(7.0, -5.6, 0.5), rot(0.0, 0.0, 12.0), 1.0)));
    ops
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
        for (a, b) in [(j.hand[-1.0], PALM), (j.hand[1.0], FIST), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}

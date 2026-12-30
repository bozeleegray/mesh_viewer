//! Warrior Commander (#1084), Medium, 25 mm base: the battle is planned on a drumhead, with chessmen, because the wooden soldiers were lost in
//! the last one. The knight goes round the flank. The enemy has a pawn and, by the look of it, an acorn.
use crate::geom::{basis, rot, v, UP, V3};
use crate::kits::cult::cape;
use crate::kits::folk::{at, curve, face, lock, Local, Mouth, H};
use crate::kits::harness::{self, sword};
use crate::kits::legends::{blades, floor, soil};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt::{self, disc};
use crate::sdf::{add, sub, Cone, Cuboid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const FEET: [V3; 2] = [at(-2.8, 0.4, 1.5), at(2.4, 1.8, 1.5)];
/// Middle of the sword's grip, and the head of the drum.
const SWORD: V3 = at(-7.0, -4.0, 17.0);
const DRUM: V3 = at(3.4, -7.0, 11.2);
const R: f64 = 4.3;
const KNIGHT: V3 = at(4.2, -6.2, 16.4);

fn pommel() -> V3 {
    SWORD + UP * 3.7
}

fn joints() -> Joints {
    Pose {
        pelvis: at(-0.4, 1.2, 14.6),
        pelvis_rot: v(0.0, 2.0, 6.0),
        chest_rot: v(12.0, 0.0, 6.0),
        head_rot: v(20.0, 0.0, 14.0),
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(pommel(), KNIGHT),
        elbow_pole: Sides(v(-1.0, 0.5, -0.2), v(1.0, 0.3, -0.5)),
        toe: Sides(v(-0.4, -1.0, 0.0), v(0.7, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Chessman of a turned shape, height about 2.4.
fn man(cfg: &Cfg, c: V3, s: f64) -> Vec<Op> {
    let l = Local(c, rot(0.0, 0.0, 0.0), s);
    vec![
        add(l.disc([0.0, 0.0, -0.2], [0.0, 0.0, 0.45], 0.8, 0.7, 0.12), 0.05),
        add(l.cone([0.0, 0.0, 0.3], [0.0, 0.0, 1.5], 0.55, cfg.pick(0.32, 0.45)), 0.1),
        add(l.sphere([0.0, 0.0, 1.85], 0.55), 0.06),
    ]
}

/// The drum, the map over its edge, the state of the war.
fn table(cfg: &Cfg) -> Vec<Op> {
    let l = Local(DRUM, rot(0.0, 0.0, 12.0), 1.0);
    let g = DRUM.with_z(H);
    let mut o = vec![add(disc(g + UP * 0.2, DRUM, R - 0.35, R - 0.35, 0.2), 0.1)];
    for z in [0.9, DRUM[2] - H - 0.5] {
        o.push(add(disc(g + UP * (z - 0.55), g + UP * (z + 0.5), R, R, 0.15), 0.05)); // hoops
    }
    // cords in a zigzag, with their leather ears
    let k = 8;
    let (lo, hi) = (1.5 - (DRUM[2] - H), -1.2);
    let on = |a: f64, z: f64| { let (s, c) = a.to_radians().sin_cos(); [(R - 0.25) * s, -(R - 0.25) * c, z] };
    for i in 0..k {
        let a = 360.0 / f64::from(k) * f64::from(i);
        let h = 180.0 / f64::from(k);
        for (x, y) in [(a, a + h), (a + 2.0 * h, a + h)] {
            o.push(add(l.tube(&[on(x, hi), on(0.5 * (x + y), 0.5 * (lo + hi)), on(y, lo)], &[cfg.pick(0.27, 0.42)]), 0.05));
        }
        let e = on(a + h, lo + 1.5);
        o.push(add(l.ell(e, [0.55, 0.55, 0.75]), 0.08));
    }
    // the map, curled at one corner
    o.push(add(l.cuboid([0.0, -0.2, 0.2], [3.4, 2.7, cfg.pick(0.36, 0.5)], 0.12), 0.05));
    o.push(add(l.tube(&[[-3.4, 2.4, 0.75], [-3.4, 0.0, 0.7], [-3.4, -2.8, 0.75]], &[0.6]), 0.1));
    if !cfg.fdm {
        o.push(sub(l.tube(&[[-2.6, -1.7, 0.6], [-1.0, -0.6, 0.6], [0.6, -1.2, 0.6], [1.4, 0.4, 0.6], [2.8, 0.7, 0.6]], &[0.16]), 0.04)); // river
        o.push(sub(l.tube(&[[1.2, 2.0, 0.6], [2.2, 1.7, 0.6], [2.9, 1.9, 0.6]], &[0.12]), 0.03));
    }
    for (x, y) in [(-1.9, 0.6), (-1.6, -1.6), (-0.3, -2.1)] {
        o.extend(man(cfg, l.p(x, y, 0.5), 0.85));
    }
    // the enemy: a pawn and an acorn
    o.extend(man(cfg, l.p(2.6, -1.2, 0.5), 0.85));
    o.push(add(l.ell([1.4, -1.9, 1.0], [0.62, 0.62, 0.8]), 0.06));
    o.push(add(l.ell([1.4, -1.9, 1.6], [0.8, 0.8, 0.4]), 0.05));
    o.push(add(l.cone([1.4, -1.9, 1.7], [1.5, -1.9, 2.4], cfg.pick(0.25, 0.4), cfg.pick(0.22, 0.38)), 0.05));
    o
}

fn plates(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (mut o, c) = harness::cuirass(cfg, j);
    o.extend(harness::tassets(cfg, j).0);
    for s in [-1.0, 1.0] {
        o.extend(harness::arm(cfg, j, s, false));
        o.extend(harness::leg(cfg, j, s));
        o.push(add(c.sphere([s * 2.4, -1.7, 2.7], 0.75), 0.08)); // clasps of the cape
    }
    // star of an order on the breast
    for i in 0..4 {
        let (s, k) = (45.0 * f64::from(i)).to_radians().sin_cos();
        o.push(add(c.tube(&[[-1.0 * s, -2.75, 0.6 - 1.0 * k], [0.0, -3.0, 0.6], [1.0 * s, -2.75, 0.6 + 1.0 * k]], &[cfg.pick(0.25, 0.4)]), 0.05));
    }
    o.push(add(c.tube(&[[-2.4, -1.7, 2.7], [0.0, -2.7, 2.2], [2.4, -1.7, 2.7]], &[cfg.pick(0.35, 0.5)]), 0.06));
    // cape, and the longbow across it
    let q = j.chest;
    let f = |z: f64| q[2] + z;
    o.push(cape(cfg, v(q[0], q[1], 0.0), &[[1.9, f(3.4)], [3.3, f(1.6)], [4.1, f(-3.0)], [5.0, f(-9.0)], [5.8, H + 2.0]], [68.0, 62.0], 7.0));
    let (a, b) = (v(q[0] - 4.2, q[1] + 5.0, f(-9.6)), v(q[0] + 4.4, q[1] + 3.6, f(7.8)));
    o.extend(harness::bow(cfg, a, b, basis(b - a, v(0.0, 1.0, 0.0)).0[0]));
    o.push(add(Cone(q + v(0.2, 2.6, -0.4), a.lerp(b, 0.5), 0.8, 0.7), 0.2));
    o
}

/// Short hair, a trimmed beard, an eye on the river crossing.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![add(Cone(j.neck - UP, j.on_head(v(0.0, 0.3, -0.8)), 1.15, 1.05), 0.3)];
    o.extend(face(cfg, &l, Mouth::Shut, (0.0, -0.15), (0.4, 0.34), 0.4));
    o.push(add(l.ell([0.0, 0.75, 0.9], [1.98, 1.95, 1.85]), 0.12));
    for i in 0..7 {
        let x = -1.5 + 0.5 * f64::from(i);
        let p = [[0.7 * x, -1.35 + 0.12 * x * x, 1.9], [0.95 * x, -0.2, 2.65 - 0.2 * x * x], [1.1 * x, 1.4, 2.2 - 0.25 * x * x], [1.1 * x, 2.4, 0.6]];
        o.extend(lock(cfg, &l, &p, [1.0, 0.0, 0.0], 0.25, 2, (0.42, 0.3), 0.08));
    }
    o.push(add(l.ell([0.0, -1.55, -1.95], [0.95, 0.75, 0.65]), 0.2)); // beard
    o.push(add(l.cone([0.0, -1.75, -2.1], [0.0, -1.95, -3.1], 0.6, cfg.pick(0.27, 0.42)), 0.15));
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 1.8, -0.5, -0.4], [s * 1.55, -1.0, -1.5], [s * 0.6, -1.7, -2.2]], &[0.36, 0.42, 0.4]), 0.12));
        o.push(add(l.tube(&[[s * 0.05, -2.2, -0.98], [s * 0.5, -2.12, -1.02], [s * 0.95, -1.75, -1.35]], &[0.24, 0.22, cfg.pick(0.13, 0.3)]), 0.06));
        o.push(add(l.tube(&[[s * 0.28, -1.92, 0.5], [s * 0.8, -1.88, 0.62], [s * 1.35, -1.52, 0.45]], &[cfg.pick(0.17, 0.27)]), 0.07));
    }
    o
}

/// The knight between finger and thumb, on its way to the flank.
fn move_knight(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[1.0];
    let c = h + v(-0.9, -1.5, -2.2);
    let l = Local(c, rot(0.0, 0.0, -50.0), 1.0);
    let mut o = vec![
        add(l.disc([0.0, 0.0, -1.6], [0.0, 0.0, -0.9], 0.95, 0.8, 0.12), 0.05),
        add(l.cone([0.0, 0.1, -1.0], [0.0, 0.2, 0.6], 0.62, 0.62), 0.12),
        add(l.ell_r([0.0, -0.45, 0.75], [0.48, 1.05, 0.55], rot(28.0, 0.0, 0.0)), 0.12), // horse's head
        add(l.tube(&[[0.0, 0.7, 1.35], [0.0, 0.95, 0.4], [0.0, 0.75, -0.6]], &[cfg.pick(0.27, 0.42)]), 0.08), // mane
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([s * 0.25, 0.25, 1.1], [s * 0.32, 0.35, 1.8], cfg.pick(0.26, 0.38), cfg.pick(0.15, 0.3)), 0.05));
    }
    let r = cfg.pick(0.36, 0.5);
    o.push(add(crate::sdf::Ellipsoid(h, v(1.0, 1.0, 0.75), crate::geom::M3::ID), 0.2));
    let top = l.p(0.0, 0.1, 0.9);
    for (a, m) in [(v(-0.7, -0.4, -0.1), v(-0.2, -1.5, 0.35)), (v(-0.1, -0.7, 0.1), v(0.5, -1.5, 0.2)), (v(0.5, -0.5, 0.0), v(0.9, -1.4, -0.2)), (v(0.6, -0.1, -0.4), v(0.5, -0.5, -1.4))] {
        o.push(add(curve(&[h + a, h + m, top + (h + m - top) * 0.22], &[r]), 0.1));
    }
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = vec![floor(DIAM, soil(cfg, 10846))];
    o.extend(blades(cfg, at(8.8, 4.4, 0.4), 3.4, 6, 10847));
    o.push(add(crate::kits::folk::boulder(at(-8.6, 5.0, 0.6), v(1.8, 1.5, 1.2), rot(0.0, 0.0, 20.0), 10848), 0.15));
    o.extend(table(cfg));
    o.extend(plates(cfg, j));
    o.extend(head(cfg, j));
    o.extend(move_knight(cfg, j));
    o.extend(sword(cfg, SWORD, -UP, v(0.3, -1.0, 0.0), 2.5, [14.0, 1.4], 3.3));
    o.push(add(Ring(SWORD, UP, cfg.r_haft(0.44), cfg.pick(0.3, 0.42)), 0.05));
    o.push(add(Sphere(at(SWORD[0], SWORD[1], 0.5), 1.1), 0.4));
    let h = j.hand[-1.0];
    o.extend(pose::open_hand(cfg, h, v(-0.2, -1.0, -0.35), -UP, 1.05, 0.5));
    o.push(add(Cuboid(SWORD + UP * 2.9, v(0.7, 0.7, 0.5), 0.2, rot(0.0, 0.0, 45.0)), 0.05));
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
        for (a, b) in [(j.hand[-1.0], pommel()), (j.hand[1.0], KNIGHT), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}

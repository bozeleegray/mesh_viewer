//! Pirate (#1070), Medium, 25 mm base: he has the map, he has the island, and he cannot find the cross. He is standing on it. A corner of
//! the chest already sticks out of the sand behind his peg leg, and the gull on his head has known for an hour.
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::bandit::{bandolier, dagger};
use crate::kits::folk::{at, curve, face, gull, lock, Local, Mouth, H};
use crate::kits::folklore::crab;
use crate::kits::forest_folk::{sand, SAND};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::kits::troupe::{boot, chest, coat, sheet};
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const S: f64 = 0.95;
const RIGHT: V3 = at(-5.0, -5.0, 16.8);
const LEFT: V3 = at(5.0, -5.4, 17.8);
/// The end of the peg and the ankle of the good leg.
const PEG: V3 = at(-2.6, 0.2, 1.6);
const FEET: [V3; 2] = [PEG, at(3.0, 2.6, 1.95)];

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(0.0, 1.6, 14.2),
        pelvis_rot: v(2.0, -4.0, 0.0),
        chest_rot: v(8.0, 5.0, 4.0),
        head_rot: v(8.0, 8.0, -4.0),
        head_scale: 1.18,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(RIGHT, LEFT),
        elbow_pole: Sides(v(-1.0, 0.5, -0.6), v(1.0, 0.5, -0.6)),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.5, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Leather vest over a striped shirt with rolled sleeves, sash, one boot, one peg.
fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (mut o, edge) = coat(cfg, j, H + 11.6, 0.0, [4.2, 3.6], [22.0, 34.0]);
    o.extend(edge);
    o.extend(pose::torso(j, 0.4, 1.02));
    for s in [-1.0, 1.0] {
        o.extend(pose::arm(j, s, 1.12, true));
        o.push(add(Cone(j.wrist[s], j.hand[s], 0.62, 0.6), 0.12));
        let (e, w) = (j.elbow[s], j.wrist[s]);
        o.push(add(Ring(e.lerp(w, 0.18), (w - e).unit(), 0.98, cfg.pick(0.42, 0.5)), 0.1)); // rolled sleeve
        for t in if cfg.fdm { vec![] } else { vec![0.45, 0.62, 0.79] } {
            o.push(sub(Ring(j.sh[s].lerp(e, t), (e - j.sh[s]).unit(), 1.2, 0.17), 0.05));
        }
    }
    o.extend(pose::leg(j, 1.0, 1.1));
    o.extend(boot(cfg, j, 1.0, 0.62));
    // the right leg ends below the knee, in a cup with a strap
    let (h, k, a) = (j.hip[-1.0], j.knee[-1.0], j.ankle[-1.0]);
    let d = (a - k).unit();
    o.push(add(Cone(h, k, 1.75 * S, 1.3 * S), 0.6));
    o.push(add(Cone(k, k + d * 2.2, 1.35, 1.25), 0.3));
    o.push(add(Cone(k + d * 1.6, k + d * 3.4, 1.35, 0.95), 0.05));
    o.push(add(Ring(k + d * 1.7, d, 1.35, cfg.pick(0.34, 0.46)), 0.06));
    o.push(add(Cone(k + d * 3.0, PEG - UP * 1.6, 0.78, 0.6), 0.08));
    o.push(add(Ring(k + d * 4.4, d, 0.72, cfg.pick(0.3, 0.42)), 0.05));
    // sash with its ends at the right hip
    let g = crate::kits::cult::robe(j, H + 12.0, 0.0, [3.9, 3.3], 1.0);
    o.extend(crate::kits::cult::belt(cfg, &g, -38.0, 5.0));
    o.extend(bandolier(cfg, j));
    o
}

/// Kerchief, ring in the ear, stubborn beard, the sixth dagger between his teeth, and the gull.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, 0.97 * j.hs);
    let mut o = face(cfg, &l, Mouth::Grit, (0.0, -0.17), (0.75, 0.5), 0.1);
    o.extend(crate::kits::city::brows(cfg, &l, [(0.42, 0.62), (0.6, 0.95)], 0.24));
    o.push(add(l.ell([0.0, 0.35, 0.95], [2.05, 2.2, 1.75]), 0.08));
    o.push(add(l.tube(&[[-1.75, -0.95, 0.75], [-1.05, -1.8, 1.0], [0.0, -2.05, 1.1], [1.05, -1.8, 1.0], [1.75, -0.95, 0.75], [2.0, 0.4, 0.55], [1.2, 2.1, 0.3], [0.0, 2.45, 0.2], [-1.2, 2.1, 0.3], [-2.0, 0.4, 0.55], [-1.75, -0.95, 0.75]], &[cfg.pick(0.36, 0.48)]), 0.08));
    o.push(add(l.sphere([0.6, 2.5, 0.1], 0.6), 0.08));
    for (x, z) in [(1.5, -1.6), (0.2, -2.1)] {
        o.push(add(l.tube(&[[0.6, 2.5, 0.1], [0.5 * (x + 0.6), 3.0, 0.5 * z], [x, 2.9, z]], &[0.4, 0.55, cfg.pick(0.38, 0.5)]), 0.08));
    }
    for (i, x) in [-1.2, -0.65, 0.0, 0.65, 1.2].into_iter().enumerate() {
        let long = 1.3 + 0.35 * (i % 2) as f64;
        o.extend(lock(cfg, &l, &[[x, -1.45 + 0.35 * x * x, -1.75], [1.1 * x, -1.95 + 0.4 * x * x, -2.4], [1.15 * x, -1.95 + 0.4 * x * x, -1.75 - long]], [1.0, 0.0, 0.0], 0.42, 3, (0.4, 0.26), 0.08));
    }
    o.push(add(Ring(l.p(2.1, -0.1, -1.15), l.dir(1.0, 0.3, 0.0), 0.55, cfg.pick(0.27, 0.42)), 0.04));
    // the dagger: along his mouth, grip to his left
    let k = Local(l.p(1.7, -2.05, -1.25), l.r * M3([v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0), v(-1.0, 0.0, 0.0)]), 0.8);
    o.extend(dagger(cfg, &k, 4.6));
    o.extend(gull(cfg, &Local(l.p(0.0, 0.3, 2.45), rot(0.0, 0.0, 24.0), 1.12), false));
    o
}

/// The map, its face to the viewer: he holds it the wrong way round. A coast, a dotted way, a cross.
fn map(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (a, b) = (j.hand[-1.0], j.hand[1.0]);
    let x = (b - a).unit();
    let c = (a + b) * 0.5;
    let z = v(0.0, 0.22, 1.0).perp(x);
    let l = Local(c, M3([x, z.cross(x), z]), 1.0);
    let w = 0.5 * (b - a).len() + 0.5;
    let bow = 0.9;
    let mut o = vec![sheet(cfg, &l, w, [-3.6, 3.0], bow)];
    let t = 0.5 * cfg.pick(0.95, 1.2);
    let on = |x: f64, z: f64| {
        let u = x / w;
        [x, -bow * (1.0 - u * u) + 0.25 * (2.2 * u + 0.4 * z).sin() - t, z]
    };
    let r = cfg.pick(0.2, 0.3);
    let coast: Vec<[f64; 3]> = [(-3.9, 1.0), (-2.6, 2.1), (-0.6, 1.7), (1.2, 2.2), (3.2, 1.2), (3.4, -0.8), (1.8, -2.4), (-0.4, -2.0), (-2.4, -2.7), (-3.7, -1.2), (-3.9, 1.0)].iter().map(|q| on(q.0, q.1)).collect();
    o.push(sub(l.tube(&coast, &[r]), 0.04));
    for (x, z) in [(-2.7, -1.1), (-1.8, -0.4), (-0.9, -0.5), (0.0, 0.0)] {
        o.push(sub(l.sphere(on(x, z), 1.3 * r), 0.04));
    }
    for s in [-1.0, 1.0] {
        o.push(sub(l.tube(&[on(0.9, 0.3 - 0.75 * s), on(1.65, 0.3), on(2.4, 0.3 + 0.75 * s)], &[1.25 * r]), 0.04));
        // rolled ends
        o.push(add(l.cone(on(s * w, -3.6), on(s * w, 3.0), 0.62, 0.62), 0.1));
    }
    for s in [-1.0, 1.0] {
        let out = v(0.9 * s, 0.4, -0.2);
        o.extend(crate::kits::folk::grip(cfg, j.hand[s], z, out, 0.62, 0.92, 1.0));
    }
    o
}

/// The cross, two crossed boards from a wreck, the peg in the middle; the chest, a crab, and his own footprints all round it.
fn beach(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![sand(cfg, DIAM, 1070, 28.0)];
    let c = PEG.with_z(H + SAND);
    for a in [38.0, 128.0] {
        let l = Local(c, rot(0.0, 0.0, a), 1.0);
        o.push(add(l.cuboid([0.0, 0.0, 0.1], [4.6, 0.8, 0.5], 0.15), 0.08));
        for x in [-3.9, 3.9] {
            o.push(add(l.sphere([x, 0.0, 0.6], cfg.pick(0.32, 0.45)), 0.03));
        }
    }
    let l = Local(at(-5.6, 6.6, 1.3), rot(-18.0, 22.0, 24.0), 1.0);
    o.extend(chest(cfg, &l, [3.0, 2.0, 1.7]));
    o.push(add(Ellipsoid(at(-5.4, 6.4, 0.1), v(4.6, 3.9, 1.15), M3::ID), 0.4));
    for i in 0..9 {
        // round and round
        let a = (200.0 + 26.0 * f64::from(i)).to_radians();
        let r = 9.2 + 0.9 * f64::from(i % 2);
        let p = at(r * a.cos(), r * a.sin(), SAND + 0.25);
        if i % 2 == 0 {
            o.push(sub(Ellipsoid(p, v(0.62, 1.25, 0.6), rot(0.0, 0.0, a.to_degrees())), 0.12));
        } else {
            o.push(sub(Sphere(p, 0.6), 0.12));
        }
    }
    o.extend(crab(cfg, &Local(at(6.6, -4.6, SAND), rot(0.0, 0.0, 30.0), 0.8)));
    o.push(add(curve(&[at(8.6, 4.4, SAND), at(6.9, 5.9, SAND + 0.3), at(6.8, 7.6, SAND)], &[0.5, 0.6, 0.45]), 0.15)); // driftwood
    o
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let j = joints();
    let mut o = beach(cfg);
    o.extend(clothes(cfg, &j));
    o.extend(head(cfg, &j));
    o.extend(map(cfg, &j));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg))?, &[("top", joints().crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], RIGHT), (j.hand[1.0], LEFT), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }
}

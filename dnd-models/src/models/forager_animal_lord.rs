//! Forager Animal Lord (#1044), Medium, 25 mm base: the stag among the lords of the beasts. A stag's head on a bare-chested man with hooves, the
//! sun between his antlers. A wren sits on his finger and another one has built its nest in his antlers; he holds out a handful of
//! berries to a rabbit, which would rather have his skirt of leaves.
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::animal_lord::{band, body, cord, glory, neck, rabbit, torc};
use crate::kits::common::{leaf, mushroom};
use crate::kits::deer;
use crate::kits::folk::{at, Gown, Local, H};
use crate::kits::legends::{blades, eye, floor, fur, shingles, soil};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const S: f64 = 0.96;
const FEET: [V3; 2] = [at(-2.5, 1.4, 1.9), at(3.0, -1.6, 1.9)];
const BERRIES: V3 = at(-6.2, -5.4, 16.2);
const PERCH: V3 = at(6.8, -3.2, 23.6);
/// Size of the head in units of the Elk's.
const HEAD: f64 = 0.84;

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(0.0, 0.4, 15.0),
        pelvis_rot: v(2.0, 0.0, -6.0),
        chest_rot: v(4.0, 0.0, -4.0),
        head_rot: v(10.0, 0.0, -14.0),
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(BERRIES, PERCH),
        elbow_pole: Sides(v(-0.8, 0.4, -0.7), v(0.8, 0.3, -0.9)),
        ..Pose::default()
    }
    .solve()
}

/// Meadow with grass, two mushrooms and the rabbit.
fn meadow(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, soil(cfg, 2101))];
    for (i, (x, y)) in [(8.4, 4.6), (-8.6, 4.4), (7.0, -7.4), (0.6, 9.4)].into_iter().enumerate() {
        o.extend(blades(cfg, at(x, y, 0.3), 3.8, cfg.choose(8, 5), 2102 + i as u64));
    }
    o.extend(mushroom(cfg, at(-0.8, -8.6, 0.3), v(-0.1, 0.0, 1.0), 1.7));
    o.extend(mushroom(cfg, at(1.6, -9.2, 0.3), v(0.2, -0.1, 1.0), 1.2));
    o
}

fn skirt() -> Gown<impl Fn(f64, f64) -> f64> {
    Gown {
        rows: vec![[6.6, 4.9, 4.4, 0.0, 0.2], [10.5, 4.1, 3.5, 0.0, 0.3], [14.0, 3.3, 2.6, 0.0, 0.4], [15.8, 2.9, 2.2, 0.0, 0.4]],
        folds: |a: f64, z: f64| 0.3 * ((15.8 - z) / 9.0).max(0.0) * (7.0 * a).cos(),
        frame: Local(at(0.0, 0.0, 0.0), M3::ID, 1.0),
    }
}

/// Skirt of leaves in four rows on a girdle of vines.
fn leaves(cfg: &Cfg) -> Vec<Op> {
    let g = skirt();
    let mut o = Vec::new();
    let size = cfg.pick(1.35, 1.7);
    for (i, z) in [9.0, 11.2, 13.2, 15.0].into_iter().enumerate() {
        let n = cfg.choose([15, 14, 12, 11], [11, 10, 9, 8])[i];
        for k in 0..n {
            let a = 360.0 * (k as f64 + 0.5 * (i % 2) as f64) / n as f64;
            let (p, out) = g.on(a, z, 0.12);
            o.extend(leaf(cfg, p, out + UP * 0.25, out * 0.3 - UP, size));
        }
    }
    let ring: Vec<V3> = (0..=36).map(|i| g.on(10.0 * f64::from(i), 15.2 + 0.25 * (1.1 * f64::from(i)).sin(), 0.25).0).collect();
    o.push(cord(cfg, &ring, 0.5));
    o.insert(0, add(g, 0.3));
    o
}

/// The stag's head, its antlers, the nest and the sun between them.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, HEAD);
    let mut o = deer::head(&l, [[0.0, -0.9, -1.1], [0.0, -5.3, -0.95], [0.0, -5.9, -0.85]]);
    // mouth and nose
    o.push(sub(l.tube(&[[-0.95, -4.4, -0.5], [-0.8, -6.3, -0.42], [0.0, -7.15, -0.4], [0.8, -6.3, -0.42], [0.95, -4.4, -0.5]], &[cfg.pick(0.13, 0.2)]), 0.05));
    for s in [-1.0, 1.0] {
        o.extend(eye(cfg, &l, [s * 1.12, -1.85, 0.42], 0.52, [s, -0.45, 0.05], [0.42, 0.42]));
        o.push(sub(l.ell_r([s * 0.6, -6.75, 0.35], [0.24, 0.46, 0.28], rot(0.0, 0.0, s * 35.0)), 0.06));
        let d = v(s, 0.15, 0.3).unit();
        let m = basis(d, v(0.0, -1.0, 0.25));
        let p = |k: f64| { let q = v(s * 1.1, 0.6, 0.5) + d * k; [q[0], q[1], q[2]] };
        o.push(add(l.cone(p(0.0), p(1.1), 0.62, 0.72), 0.3));
        o.push(add(l.ell_r(p(2.3), [0.95, 0.6, 1.9], m), 0.2));
        let q = v(p(2.4)[0], p(2.4)[1], p(2.4)[2]) + m.0[1] * 0.62;
        o.push(sub(l.ell_r([q[0], q[1], q[2]], [0.52, 0.42, 1.25], m), 0.1));
        // antler: the beam, then its tines forward and inward
        let dir = |x: f64, y: f64, z: f64| l.dir(s * x, y, z);
        let (beam, r) = deer::tine(l.p(s * 0.72, 0.15, 1.2), dir(0.75, 0.45, 0.6), dir(-0.05, -0.2, 1.0), 11.5, 0.85, cfg.pick(0.42, 0.5));
        o.push(add(Tube::new(&beam, &r, true), 0.25));
        for (k, d0, d1, len) in [
            (1, dir(0.25, -1.0, 0.1), dir(0.1, -0.5, 1.0), 4.4),
            (3, dir(0.5, -0.9, 0.3), dir(0.2, -0.3, 1.0), 4.2),
            (5, dir(0.9, 0.1, 0.4), dir(0.1, 0.0, 1.0), 4.0),
            (7, dir(-0.7, 0.2, 0.6), dir(-0.1, 0.0, 1.0), 3.0),
        ] {
            let (t, r) = deer::tine(beam[k], d0, d1, len, 0.6, cfg.pick(0.32, 0.5));
            o.push(add(Tube::new(&t, &r, true), 0.18));
        }
        if s < 0.0 {
            // nest in the fork, with the wren's head end over its rim
            let c = beam[4] + UP * 0.2;
            o.push(add(Ellipsoid(c, v(1.75, 1.75, 1.05), M3::ID), 0.1));
            o.push(sub(Ellipsoid(c + UP * 0.95, v(1.15, 1.15, 0.75), M3::ID), 0.08));
            for a in [0.0, 60.0, 120.0] {
                let t = rot(12.0, 0.0, a) * v(1.5, 0.0, 0.0);
                let w = UP.cross(t).unit() * 1.5;
                o.push(add(Cone(c + t + w + UP * 0.5, c + t - w + UP * 0.6, cfg.pick(0.3, 0.45), cfg.pick(0.28, 0.45)), 0.08));
            }
            o.extend(deer::wren(cfg, c + UP * 0.35, v(-0.5, -1.0, 0.0)));
        }
    }
    o.extend(glory(cfg, &l, [0.0, 0.5, 4.3], [0.0, 1.7, 3.3], 10, [-180.0, 180.0]));
    // the disc stands on the skull
    o.push(add(l.cone([0.0, 0.4, 1.0], [0.0, 0.5, 4.3], 0.7, 0.6), 0.2));
    o.push(add(l.ell([0.0, 0.5, 4.3], [1.3, 0.55, 1.3]), 0.1));
    o
}

fn hands(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = Vec::new();
    // the right palm up, with the berries in it
    let d = v(-0.35, -1.0, 0.05);
    o.push(add(Cone(j.wrist[-1.0], j.hand[-1.0], 0.6, 0.6), 0.2));
    o.extend(pose::open_hand(cfg, j.hand[-1.0], d, UP, 1.0, 0.4));
    let c = j.hand[-1.0] + d.unit() * 0.4 + UP * 0.6;
    for (x, y, z) in [(-0.5, -0.4, 0.0), (0.5, -0.5, 0.0), (0.0, 0.4, 0.0), (0.0, -0.1, 0.65)] {
        o.push(add(Sphere(c + v(x, y, z), cfg.pick(0.52, 0.6)), 0.03));
    }
    // the left forefinger out for the wren
    let d = v(0.75, -0.65, 0.12).unit();
    o.push(add(Cone(j.wrist[1.0], j.hand[1.0], 0.6, 0.62), 0.2));
    o.push(add(Ellipsoid(j.hand[1.0], v(0.85, 0.6, 0.95), basis(d, UP)), 0.2));
    let tip = j.hand[1.0] + d * 2.6 + UP * 0.1;
    o.push(add(Cone(j.hand[1.0] + d * 0.5 + UP * 0.2, tip, cfg.pick(0.38, 0.5), cfg.pick(0.32, 0.5)), 0.1));
    let side = d.cross(UP);
    for k in [0.0, 0.5, 1.0] {
        let q = j.hand[1.0] + d * 0.7 + side * (0.5 - 0.45 * k) - UP * (0.15 + 0.4 * k);
        o.push(add(Cone(q, q - UP * 0.5 - d * 0.7, cfg.pick(0.34, 0.5), cfg.pick(0.32, 0.5)), 0.08));
    }
    o.extend(deer::wren(cfg, tip - d * 0.5 + UP * 0.1, v(-0.7, -0.7, 0.0)));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut skin = body(&j, 1.08);
    skin.push(neck(&j, [2.0, 1.5]));
    let mut limbs = vec![(j.chest + j.rc * v(0.0, 0.3, 2.6), j.on_head(v(0.0, 0.6, -0.6)))];
    for s in [-1.0, 1.0] {
        limbs.push((j.knee[s], j.ankle[s]));
    }
    // the coat: a mane on the neck and shaggy shanks
    let l = Local(j.head, j.rh, HEAD);
    let coat = fur(cfg, &skin, &limbs, 1.0, (0.34, 1.6), 2110, |p| {
        let q = l.local(p);
        p[2] > H + 2.6 && !(q[1] < -0.9 && q[2] > -1.6) && (p[2] < H + 9.0 || p[2] > j.chest[2] + 1.6)
    });
    let mut ops = meadow(cfg);
    ops.extend(skin);
    ops.extend(coat);
    for s in [-1.0, 1.0] {
        let a = j.ankle[s];
        ops.extend(deer::hoof(cfg, a.with_z(H + 0.35), j.toe[s].with_z(0.0).unit(), UP, a, 1.0));
        ops.push(band(cfg, j.sh[s], j.elbow[s], 0.68, 1.15 * S));
    }
    ops.extend(leaves(cfg));
    // a small mantle of leaves on the shoulders
    let c = j.chest + j.rc * v(0.0, 0.55, 2.0);
    ops.extend(shingles(cfg, (c, v(4.6, 2.35, 1.95), j.rc), (0.75, 1.15), 2111, |p| {
        let q = j.rc.inv(p - c);
        q[2] > -0.9 && !(q[1] < -0.6 && q[0].abs() < 2.4)
    }));
    ops.push(add(Ellipsoid(c, v(4.55, 2.25, 1.9), j.rc), 0.3));
    ops.extend(torc(cfg, &j, 2.3));
    ops.extend(hands(cfg, &j));
    ops.extend(head(cfg, &j));
    // the rabbit has the hem between its teeth
    let (hem, out) = skirt().on(-64.0, 7.6, 0.4);
    let l = Local((hem + out * 1.7).with_z(H + 0.35), basis(UP, out), 1.3);
    ops.extend(rabbit(cfg, &l));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &ops)?, &[("top", j.on_head(v(0.0, 0.0, 1.6))[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], BERRIES), (j.hand[1.0], PERCH), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }
}

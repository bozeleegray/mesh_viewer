//! Death Cultist (#1052), Medium, 25 mm base: one question was put to the skull, at midnight. It is still answering. The cultist leans on the
//! dread scythe with eyes half shut; a spider has had the time to spin a web between the haft and the shoulder.
use crate::geom::{basis, rot, v, UP, V3};
use crate::kits::bandit::hood_ops;
use crate::kits::bones::bone;
use crate::kits::cult::{candle, cape, hem, pauldron, robe};
use crate::kits::folk::{at, boulder, curve, face, grip, shoe, Gown, Local, Mouth, H};
use crate::kits::legends::{blades, floor, soil};
use crate::kits::monster::undead::skull_ops;
use crate::kits::person::open_hand;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::prims::Blade;
use crate::kits::sculpt::{self, disc};
use crate::sdf::{add, rod, sub, Cone, Cuboid, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const FEET: [V3; 2] = [at(-2.6, 0.2, 2.0), at(2.6, 1.6, 2.0)];
/// The hand on the haft, and the one under the skull.
const HAFT: V3 = at(-6.5, -3.2, 19.8);
const PALM: V3 = at(5.2, -5.6, 18.4);

fn joints() -> Joints {
    Pose {
        pelvis: at(-0.4, 0.8, 15.4),
        pelvis_rot: v(0.0, -2.0, 0.0),
        chest_rot: v(5.0, -7.0, 3.0),
        head_rot: v(10.0, -13.0, 12.0),
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(HAFT, PALM),
        elbow_pole: Sides(v(-1.0, 0.3, -0.7), v(0.8, 0.5, -0.8)),
        toe: Sides(v(-0.4, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Splint armor: upright splints riveted to two bands, a skirt of the same, pauldrons, bracers.
fn armor(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.2, 1.0);
    let g = robe(j, H + 0.6, 0.0, [5.0, 4.5], 8.0);
    o.push(hem(cfg, &g));
    o.push(add(g, 0.3));
    let ridge = move |n: f64, deep: f64| move |a: f64, _z: f64| deep * (1.0 - 2.0 * (0.5 * n * a).sin().abs().powf(0.35)) * -1.0;
    let deep = cfg.pick(0.13, 0.2);
    let trunk = Gown {
        rows: vec![[-3.9, 3.35, 2.65, 0.0, 0.0], [-2.0, 3.45, 2.65, 0.0, 0.0], [0.6, 3.9, 2.9, 0.0, 0.0], [2.4, 3.5, 2.5, 0.0, 0.1], [3.3, 2.3, 1.9, 0.0, 0.15]],
        folds: ridge(18.0, deep),
        frame: Local(j.chest, j.rc, 1.0),
    };
    let skirt = Gown {
        rows: vec![[-6.4, 4.75, 4.05, 0.0, 0.0], [-3.0, 4.2, 3.45, 0.0, 0.0], [0.6, 3.6, 2.85, 0.0, 0.0], [2.0, 3.3, 2.6, 0.0, 0.0]],
        folds: ridge(14.0, deep),
        frame: Local(j.pelvis, j.rp, 1.0),
    };
    let r = cfg.pick(0.36, 0.5);
    let mut det = Vec::new();
    for z in [-3.5, -0.6, 1.9] {
        det.push(add(trunk.band(-180.0, 180.0, z, 0.1, r), 0.05));
    }
    for z in [-5.9, -2.6] {
        det.push(add(skirt.band(-180.0, 180.0, z, 0.1, r), 0.05));
    }
    if !cfg.fdm {
        for i in 0..18 {
            for z in [-0.6, 1.9] {
                det.push(add(Sphere(trunk.on(20.0 * f64::from(i) + 10.0, z, 0.42).0, 0.2), 0.03));
            }
        }
    }
    // belt with a skull for a buckle
    det.push(add(skirt.band(-180.0, 180.0, 1.3, 0.2, 0.62), 0.06));
    let (p, _) = skirt.on(0.0, 1.3, 0.55);
    det.extend(skull_ops(cfg, p, j.rp, 0.46, 0.0, false).0);
    o.push(add(trunk, 0.1));
    o.push(add(skirt, 0.1));
    o.extend(det);
    for s in [-1.0, 1.0] {
        o.push(add(Cone(j.knee[s], j.ankle[s], 1.1, 0.95), 0.2));
        o.extend(shoe(j.ankle[s], j.toe[s], 1.05));
        o.extend(pose::arm(j, s, 1.06, false));
        o.push(pauldron(cfg, j, s, 1.95, 3.0));
        let (e, w) = (j.elbow[s], j.wrist[s]);
        o.push(add(Cone(e.lerp(w, 0.2), e.lerp(w, 0.95), 1.12, 0.92), 0.08));
        for i in 0..6 {
            // splints on the forearm
            let m = basis(w - e, UP);
            let (sn, c) = (std::f64::consts::TAU * f64::from(i) / 6.0).sin_cos();
            let d = m.0[0] * sn + m.0[1] * c;
            let k = cfg.pick(0.24, 0.4);
            o.push(add(Cone(e.lerp(w, 0.24) + d * 1.08, e.lerp(w, 0.92) + d * 0.9, k, k), 0.05));
        }
        for t in [0.24, 0.92] {
            o.push(add(Ring(e.lerp(w, t), (w - e).unit(), 1.2 - 0.25 * t, cfg.pick(0.3, 0.46)), 0.05));
        }
        o.push(add(Cone(w, j.hand[s], 0.68, 0.66), 0.15));
    }
    o
}

/// The dread scythe, its foot on the ground, the blade over the head of its owner; and what the spider made of it.
fn scythe(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[-1.0];
    let foot = v(h[0] - 0.5, h[1] - 0.6, H + 0.1);
    let d = (h - foot).unit();
    let r = cfg.r_haft(0.5);
    let top = h + d * 15.0;
    let mut o = vec![add(rod(foot, top, r), 0.06), add(Cone(foot, foot + d * 1.6, 0.75, 0.6), 0.05)];
    o.extend(grip(cfg, h, d, v(-0.85, -0.5, 0.0), r, 0.96, 1.0));
    for k in [4.0, 9.8, 12.2] {
        o.push(add(Ring(h + d * k, d, r + 0.1, cfg.pick(0.3, 0.44)), 0.05));
    }
    // blade: from the head of the haft forward over the hood, thick at its back
    let y = top[1];
    let p = |x: f64, z: f64| v(top[0] + x, y, top[2] + z);
    let line = [p(-1.8, 0.4), p(0.6, 0.3), p(3.6, 0.5), p(6.8, 0.1), p(9.8, -1.2), p(12.6, -3.6), p(14.4, -6.6)];
    let line = crate::kits::undead::spline(&line, 6);
    let n = line.len() - 1;
    let w: Vec<f64> = (0..=n).map(|i| { let t = i as f64 / n as f64; 1.45 * (1.0 - t.powi(3)) * (0.55 + 1.2 * t).min(1.0) }).collect();
    o.push(add(Blade::new(&line, &w, cfg.pick(0.72, 1.05), v(0.0, 1.0, 0.0)), 0.05));
    let back: Vec<V3> = line.iter().zip(&w).take(n - 3).map(|(q, w)| *q + UP * (0.85 * w)).collect();
    o.push(add(curve(&back, &[0.5, cfg.pick(0.44, 0.55), cfg.pick(0.34, 0.5)]), 0.08));
    // skull at the socket
    o.extend(skull_ops(cfg, top + v(-0.1, -0.55, 0.3), rot(0.0, 0.0, 0.0), 0.55, 0.0, false).0);
    // web: spokes from the haft to the shoulder, two threads across them
    let t = cfg.pick(0.3, 0.5);
    let sh = j.sh[-1.0] + UP * 1.6;
    let (a, b, c) = (h + d * 8.4, h + d * 5.0, h + d * 2.4);
    let ends = [sh.lerp(j.neck, 0.25), sh, sh + v(-0.9, -0.3, -0.6)];
    let from = [a, b, c];
    for i in 0..3 {
        o.push(add(rod(from[i], ends[i], t), 0.06));
    }
    for k in [0.3, 0.58] {
        for i in 0..2 {
            let (p, q) = (from[i].lerp(ends[i], k), from[i + 1].lerp(ends[i + 1], k));
            o.push(add(curve(&[p, p.lerp(q, 0.5) + (ends[1] - from[1]).unit() * 0.35, q], &[t]), 0.06));
        }
    }
    let q = from[1].lerp(ends[1], 0.58);
    o.push(add(Ellipsoid(q + v(0.0, -0.5, 0.0), v(0.62, 0.55, 0.75), crate::geom::M3::ID), 0.05));
    for s in [-1.0, 1.0] {
        for z in [-0.45, 0.0, 0.45] {
            let k = q + v(s * 0.8, -0.8, 1.5 * z + 0.25);
            o.push(add(curve(&[q + v(0.0, -0.4, 0.3 * z), k, q + v(s * 1.25, -0.1, 2.2 * z)], &[cfg.pick(0.24, 0.42)]), 0.04));
        }
    }
    o
}

/// The skull on the left palm: its jaw is down, it is in the middle of a sentence.
fn talker(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[1.0];
    let mut o = open_hand(cfg, h, v(0.1, -0.85, 0.25), UP, 1.02, 0.3, 0.4, true);
    let m = rot(-14.0, 0.0, -62.0);
    let c = h + v(0.1, -0.3, 2.9);
    o.push(add(Ellipsoid(h + v(0.05, -0.2, 0.75), v(0.85, 0.85, 0.6), crate::geom::M3::ID), 0.15)); // neck bone, in the palm
    o.push(add(Cone(h + UP * 0.5, c + m * v(0.0, 0.6, -0.9), 0.75, 0.8), 0.2));
    o.extend(skull_ops(cfg, c, m, 0.88, 26.0, true).0);
    o
}

fn grave(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, soil(cfg, 5201))];
    // headstone, sunk and tilted, with a cross cut into it
    let l = Local(at(5.6, 7.0, 0.0), rot(8.0, -9.0, -24.0), 1.0);
    o.push(add(Cuboid(l.p(0.0, 0.0, 3.6), v(2.7, 0.85, 4.2), 0.25, l.r), 0.15));
    o.push(add(disc(l.p(0.0, -0.85, 7.6), l.p(0.0, 0.85, 7.6), 2.7, 2.7, 0.25), 0.1));
    let w = cfg.pick(0.24, 0.34);
    for y in [-0.88, 0.88] {
        o.push(sub(l.cone([0.0, y, 5.2], [0.0, y, 9.0], w, w), 0.04));
        o.push(sub(l.cone([-1.2, y, 7.9], [1.2, y, 7.9], w, w), 0.04));
        o.push(sub(l.cone([-1.6, y, 4.2], [1.6, y, 4.2], w, w), 0.04));
    }
    o.push(add(boulder(at(-7.4, 5.6, 0.5), v(1.7, 1.4, 1.5), rot(0.0, 0.0, 30.0), 5202), 0.2));
    o.extend(bone(cfg, at(-2.6, -9.6, 0.75), at(2.2, -8.6, 0.8), 0.5, 0.8));
    o.extend(bone(cfg, at(-0.6, -7.6, 0.8), at(1.0, -10.6, 0.9), 0.45, 0.75));
    // three candles that were tall at midnight
    o.extend(candle(cfg, at(6.4, -6.4, 0.4), 0.9, 0.85, 0.6));
    o.extend(candle(cfg, at(8.6, -3.8, 0.4), 1.4, 0.85, 2.2));
    o.extend(candle(cfg, at(-9.3, -1.0, 0.4), 1.1, 0.85, 4.0));
    for (i, (x, y)) in [(9.4, 3.2), (1.6, 9.8), (-4.4, 8.8), (-8.8, 2.4)].into_iter().enumerate() {
        o.extend(blades(cfg, at(x, y, 0.3), 3.6, cfg.choose(7, 4), 5203 + i as u64));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut ops = grave(cfg);
    ops.extend(armor(cfg, &j));
    let top = j.chest[2] + 2.8;
    let c = v(j.chest[0] + 0.4, 1.0, 0.0);
    let rows = [[2.6, top], [3.7, top - 2.8], [4.4, top - 9.0], [5.4, top - 16.0], [6.6, H + 2.4], [7.6, H + 1.0], [8.6, H + 0.85]];
    ops.push(cape(cfg, c, &rows, [74.0, 58.0], 8.0));
    // holes and rents in the cape
    for (a, z, r) in [(150.0f64, 7.0, 1.1), (205.0, 4.4, 1.3), (190.0, 11.0, 0.8), (232.0, 8.4, 0.9)] {
        let (s, k) = a.to_radians().sin_cos();
        ops.push(sub(Cone(v(c[0] + 5.4 * s, c[1] - 5.4 * k, H + z), v(c[0] + 8.0 * s, c[1] - 8.0 * k, H + z - 0.6), r, 0.8 * r), 0.15));
    }
    let (hood, det) = hood_ops(cfg, &j);
    ops.extend(hood);
    ops.extend(det);
    let l = Local(j.head, j.rh, j.hs * 0.97);
    ops.extend(face(cfg, &l, Mouth::Shut, (0.15, -0.12), (0.3, 0.3), 1.0));
    for s in [-1.0, 1.0] {
        // heavy lids, and the teeth of a skull painted on the lips
        ops.push(add(l.ell([s * 0.72, -1.86, 0.2], [0.5, 0.36, 0.28]), 0.05));
        ops.push(sub(l.ell([s * 1.3, -1.62, -1.2], [0.26, 0.4, 0.5]), 0.15));
    }
    if !cfg.fdm {
        for i in -3..=3 {
            let x = 0.24 * f64::from(i);
            ops.push(sub(l.cone([x, -2.2 + 0.25 * x * x, -1.05], [x, -2.12 + 0.25 * x * x, -1.6], 0.06, 0.06), 0.02));
        }
    }
    ops.extend(scythe(cfg, &j));
    ops.extend(talker(cfg, &j));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &ops)?, &[("top", j.crown[2] - H)])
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
    }
}

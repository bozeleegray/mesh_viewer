//! Sahuagin Baron (#1075), Large, 50 mm base: the sea collects its rent. The baron has come up on the beach with the tide and sets a foot on the
//! first cask of the toll. Breastplate, a crown of coral, a cape of net in which the last catch still hangs.
use crate::geom::{basis, rot, v, UP, V3};
use crate::kits::cult::{breastplate, pauldron};
use crate::kits::dragon_lairs::{barnacle, cask, starfish, surf};
use crate::kits::folk::{boulder, curve, grip, Gown, Local};
use crate::kits::folklore::fish;
use crate::kits::kuo_toa::scallop;
use crate::kits::legends::{floor, on, TOP, WIDE};
use crate::kits::manes;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::kits::sea_devil::{body, head, tail, trident};
use crate::noise::Noise3;
use crate::sdf::{add, Cone, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const S: f64 = 1.7;
const FEET: [V3; 2] = [on(-5.2, 2.6, 2.75), on(5.4, -7.4, 9.0)];
/// The cask under the left foot, from end to end, and its radius in the middle.
const CASK: (V3, V3) = (on(1.4, -10.4, 3.4), on(11.4, -8.4, 3.4));
const SHAFT: (V3, V3) = (on(-15.4, -7.4, 0.4), on(-13.6, -5.0, 43.0));
const CLAW: V3 = on(13.4, -10.8, 27.4);

fn hold() -> V3 {
    SHAFT.0.lerp(SHAFT.1, 0.67)
}

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: on(-0.6, 1.6, 23.6),
        pelvis_rot: v(6.0, 0.0, 8.0),
        chest_rot: v(6.0, 0.0, -4.0),
        head_rot: v(-6.0, 0.0, 10.0),
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(hold(), CLAW),
        elbow_pole: Sides(v(-1.0, 0.7, -0.5), v(1.0, 0.3, -0.8)),
        toe: Sides(v(-0.45, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Wet sand, the edge of the water, the toll.
fn beach(cfg: &Cfg) -> Vec<Op> {
    let n = Noise3::new(2.4, 10761);
    let sand = move |x: f64, y: f64| 0.45 + 0.16 * (1.5 * y + 0.5 * (0.35 * x).sin() + 0.8 * n.at(v(x, y, 0.0))).sin();
    let mut o = vec![floor(WIDE, sand)];
    o.extend(surf(&[[-18.0, 11.0], [-9.0, 14.6], [0.0, 13.4], [9.0, 16.0], [16.0, 12.6]], 1.4, 10762));
    let (a, b) = CASK;
    o.push(add(boulder(on(6.4, -9.2, 0.4), v(5.0, 2.4, 0.9), rot(0.0, 0.0, 11.0), 10763), 0.3)); // sand it has sunk into
    o.extend(cask(a, b, 3.0));
    o.extend(cask(on(15.8, 3.0, 0.1), on(15.8, 3.0, 7.4), 2.5));
    o.push(add(Cone(on(15.8, 3.0, 2.2), on(15.8, 3.0, 5.2), 2.0, 2.0), 0.0)); // joins its halves
    // coins that fell from a purse, a purse
    o.push(add(Sphere(on(-3.6, -14.4, 1.3), 1.6), 0.15));
    o.push(add(Cone(on(-3.6, -14.4, 2.2), on(-3.4, -14.2, 3.9), 0.75, 1.1), 0.15));
    for (x, y, t) in [(-6.0, -15.2, 0.3), (-5.6, -13.0, -0.2), (-1.2, -15.8, 0.1), (-7.6, -13.8, 0.2)] {
        let q = on(x, y, 0.85);
        let u = v(t, -0.1, 1.0).unit();
        o.push(add(sculpt::disc(q - u * 0.4, q + u * 0.4, 1.0, 1.0, 0.1), 0.05));
    }
    o.extend(starfish(cfg, on(-13.0, 4.0, 0.6), UP, 3.0, 0.8));
    for (x, y, r) in [(-18.0, 1.0, 1.3), (-17.0, 3.4, 1.0), (18.8, -2.2, 1.1)] {
        o.extend(barnacle(on(x, y, 0.4), UP, r));
    }
    o
}

fn armor(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (mut o, c) = breastplate(cfg, j);
    // three claw marks across a shell
    o.push(scallop(cfg, c.p(0.0, -2.75, 0.7), basis(j.rc * v(0.0, -1.0, 0.1), -(j.rc * UP)), 1.35 * S));
    for s in [-1.0, 1.0] {
        o.push(pauldron(cfg, j, s, 2.0 * S, 4.0));
        for i in 0..3 {
            let a = (0.35 + 0.42 * f64::from(i)) * s;
            let d = j.rc * v(a.sin(), 0.15, a.cos());
            let q = j.sh[s] + d * (1.75 * S);
            o.push(add(Cone(q - d * 0.6, q + d * 3.0, 0.85, cfg.pick(0.25, 0.48)), 0.12)); // spikes of an urchin
        }
    }
    let p = Local(j.pelvis, j.rp, S);
    let g = Gown {
        rows: vec![[-5.4, 4.0, 3.5, 0.0, 0.0], [-2.0, 3.6, 2.9, 0.0, 0.0], [0.8, 3.15, 2.4, 0.0, 0.0], [2.2, 3.0, 2.25, 0.0, 0.0]],
        folds: |a: f64, z: f64| 0.3 * ((1.0 - z) / 6.0).clamp(0.0, 1.0) * (7.0 * a).cos(),
        frame: p,
    };
    let mut skirt = Vec::new();
    for z in [1.0, 1.7] {
        skirt.push(add(g.band(-180.0, 180.0, z, 0.12, 0.62), 0.1));
    }
    for (row, (z, n)) in [(0.2, 11), (-1.7, 12), (-3.6, 13)].into_iter().enumerate() {
        // scales of a great fish sewn on in rows
        for i in 0..n {
            let a = 360.0 * (f64::from(i) + 0.5 * (row % 2) as f64) / f64::from(n);
            let (q, out) = g.on(a, z - 0.9, 0.05);
            skirt.push(add(crate::sdf::Ellipsoid(q, v(1.05 * S, 0.45, 1.25 * S), basis_up(out)), 0.08));
        }
    }
    o.push(add(g, 0.3));
    o.extend(skirt);
    o
}

/// Frame whose y points along n and whose z points up as far as it can.
fn basis_up(n: V3) -> crate::geom::M3 {
    let n = n.unit();
    let u = UP.perp(n).unit();
    crate::geom::M3([n.cross(u), n, u])
}

/// Net from the shoulders down the back: cords along it and across, floats on its edge, three fish in it.
fn net(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let c = Local(j.chest, j.rc, S);
    let z0 = 2.9;
    let q = |u: f64, t: f64| {
        // u: -1 to 1 across the back, t: 0 at the shoulders, 1 at the hem
        let a = u * (1.25 - 0.2 * t);
        let r = 3.1 + 1.0 * (t * 2.2).min(1.0) + 1.1 * t;
        let p = c.p(r * a.sin() * 1.15, 0.2 + r * a.cos() * 0.92, z0 - 13.4 * t);
        p.with_z(p[2].max(TOP + 1.6))
    };
    let (n, m) = (cfg.choose(9, 7), cfg.choose(8, 6));
    let r = cfg.pick(0.42, 0.55);
    let mut o = Vec::new();
    for i in 0..n {
        // two sets of slanting cords make the meshes
        for s in [-1.0, 1.0] {
            let line: Vec<V3> = (0..=16)
                .map(|k| {
                    let t = f64::from(k) / 16.0;
                    let x = -1.0 + 2.0 * f64::from(i) / f64::from(n - 1) + 0.9 * s * t;
                    // turned back at the edges
                    let x = (x + 1.0).rem_euclid(4.0) - 1.0;
                    q(if x > 1.0 { 2.0 - x } else { x }, t)
                })
                .collect();
            o.push(add(curve(&line, &[r]), 0.08));
        }
    }
    for t in [0.0, 1.0] {
        let line: Vec<V3> = (0..=14).map(|k| q(-1.0 + f64::from(k) / 7.0, t)).collect();
        o.push(add(curve(&line, &[1.45 * r]), 0.1));
    }
    for i in 0..m {
        o.push(add(Sphere(q(-1.0 + 2.0 * f64::from(i) / f64::from(m - 1), 1.0), 1.05), 0.1));
    }
    for (u, t, turn) in [(-0.35, 0.42, 20.0), (0.3, 0.6, -35.0), (-0.1, 0.8, 70.0)] {
        o.extend(fish(cfg, &Local(q(u, t), rot(0.0, turn, 90.0), 1.15), 0.3));
    }
    o
}

/// Crown of branching coral on the head l.
fn crown(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let ring: Vec<[f64; 3]> = (0..=24).map(|i| { let (s, c) = (15.0 * f64::from(i)).to_radians().sin_cos(); [1.85 * s, 0.35 - 1.95 * c, 1.15] }).collect();
    let mut o = vec![add(l.tube(&ring, &[cfg.pick(0.32, 0.36)]), 0.08)];
    let tip = cfg.pick(0.17, 0.3);
    for i in 0..9 {
        let a = (-160.0 + 40.0 * f64::from(i)).to_radians();
        let (s, c) = a.sin_cos();
        let h = 1.9 + 0.8 * c.max(0.0) + 0.35 * (2.7 * f64::from(i)).sin();
        let p = |out: f64, side: f64, z: f64| [(1.85 + out) * s + side * c, 0.35 - (1.95 + out) * c + side * s, 1.15 + z];
        o.push(add(l.tube(&[p(0.0, 0.0, 0.0), p(0.2, 0.1, 0.5 * h), p(0.55, -0.05, h)], &[0.36, 0.3, tip]), 0.08));
        for (k, z) in [(1.0, 0.4), (-1.0, 0.6)] {
            o.push(add(l.cone(p(0.25, 0.05, z * h), p(0.55, 0.65 * k, (z + 0.32) * h), 0.27, tip), 0.08));
        }
    }
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = beach(cfg);
    o.extend(body(cfg, j));
    o.extend(tail(cfg, j, &[on(-2.4, 9.0, 16.0), on(-6.0, 14.0, 9.4), on(-10.4, 15.4, 4.6)], v(-0.3, 0.1, 1.0).unit(), 7.4));
    o.extend(armor(cfg, j));
    o.extend(net(cfg, j));
    let l = Local(j.head, j.rh, S);
    o.extend(head(cfg, &l, 0.7));
    o.extend(crown(cfg, &l));
    let (a, b) = SHAFT;
    let d = (b - a).unit();
    o.extend(trident(cfg, a, b, v(1.0, 0.1, 0.0), 1.5));
    let r = cfg.r_haft(0.42 * 1.5);
    for i in 0..6 {
        o.push(add(Ring(hold() + d * (3.4 + 0.65 * f64::from(i)), d, r + 0.08, 0.3), 0.05)); // cord
    }
    o.extend(grip(cfg, j.hand[-1.0], d, v(0.0, 1.0, 0.0), r, S, 1.0));
    // the open claw: pay
    o.extend(manes::hand(cfg, 1.0, j.hand[1.0], v(0.35, -0.9, 0.1), v(0.0, 0.1, 1.0), S));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let top = j.head[2] + 1.85 * S - TOP;
    figure(sculpt::finish(cfg, WIDE, 0.14, 0.0, &parts(cfg, &j))?, &[("top", top)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], hold()), (j.hand[1.0], CLAW), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(WIDE, |cfg| parts(cfg, &joints()));
    }
}

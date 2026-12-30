//! Death Slaad (#1078), Medium, 25 mm base: when groups of slaadi act deliberately, a death slaad is often behind it. It plays chess against
//! itself, a claw on the white king, and the board has a third army that is on nobody's side. The Chaos Blade rests on its shoulder.
use crate::geom::{linspace, rot, v, UP, V3};
use crate::kits::folk::{at, boulder, curve, grip, Local, H};
use crate::kits::harness::sword;
use crate::kits::limbs::FlatCone;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::kits::slaad::{back_warts, body, foot, hand, head, limbo, Build, Look};
use crate::sdf::{add, sub, Cone, Cuboid, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const FEET: [V3; 2] = [at(-3.8, -0.2, 1.75), at(3.6, 2.4, 1.75)];
const HILT: V3 = at(-6.2, -3.4, 14.6);
const EDGE: V3 = v(0.04, 0.62, 0.86);
/// Middle of the board, its half width, the height of its top.
const BOARD: (f64, f64, f64, f64) = (1.6, -7.2, 3.3, 8.6);
/// The hand over the king, and the top of the king.
const KING: V3 = at(2.6, -6.6, 11.2);
const MOVE: V3 = at(3.6, -5.0, 14.4);
const BUILD: Build = Build { limbs: 1.0, chest: 1.0, paunch: 0.2 };

fn joints() -> Joints {
    Pose {
        pelvis: at(0.0, 3.0, 13.0),
        chest_rot: v(24.0, 0.0, 4.0),
        head_rot: v(2.0, 4.0, 8.0),
        head_scale: 1.12,
        arm_mul: 1.1,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(HILT, MOVE),
        knee_pole: Sides(v(-0.8, -1.0, 0.0), v(0.8, -1.0, 0.0)),
        elbow_pole: Sides(v(-1.0, 0.3, -0.8), v(1.0, 0.3, -0.2)),
        toe: Sides(v(-0.45, -1.0, 0.0), v(0.45, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Chessboard on a pillar of stacked rubble. The pieces: knobs, a tower, and frogs.
fn game(cfg: &Cfg) -> Vec<Op> {
    let (x0, y0, w, z) = BOARD;
    let t = 0.55;
    let mut o = Vec::new();
    for (i, (h, r)) in [(1.4, 2.3), (4.0, 1.9), (6.4, 1.9)].into_iter().enumerate() {
        o.push(add(boulder(at(x0 + 0.3 * (i as f64 - 1.0), y0, h), v(r, 0.95 * r, 1.7), rot(0.0, 0.0, 37.0 * i as f64), 10821 + i as u64), 0.15));
    }
    o.push(add(Cuboid(at(x0, y0, z - t), v(w, w, t), 0.15, rot(0.0, 0.0, 0.0)), 0.12));
    // dark squares are sunk
    let n = 4;
    let q = 2.0 * (w - 0.3) / n as f64;
    let square = |i: usize, k: usize| at(x0 - w + 0.3 + q * (i as f64 + 0.5), y0 - w + 0.3 + q * (k as f64 + 0.5), z);
    for i in 0..n {
        for k in (0..n).filter(|k| (i + k) % 2 == 0) {
            o.push(sub(Cuboid(square(i, k), v(0.46 * q, 0.46 * q, 0.22), 0.04, rot(0.0, 0.0, 0.0)), 0.03));
        }
    }
    let foot = cfg.pick(0.52, 0.6);
    for (i, k, h) in [(0, 0, 1.5), (1, 0, 1.3), (0, 2, 1.3)] {
        let c = square(i, k);
        o.push(add(Cone(c - UP * 0.4, c + UP * (h - 0.4), foot, cfg.r_feature(0.36)), 0.05));
        o.push(add(Sphere(c + UP * h, cfg.pick(0.44, 0.55)), 0.05));
    }
    // a frog of the third army
    for (i, k) in [(1, 1), (0, 3)] {
        let l = Local(square(i, k), rot(0.0, 0.0, 30.0 * i as f64), 0.72);
        o.push(add(l.ell([0.0, 0.1, 0.5], [0.95, 1.05, 0.85]), 0.1));
        o.push(add(l.ell([0.0, -0.6, 1.0], [0.85, 0.75, 0.55]), 0.12));
        for s in [-1.0, 1.0] {
            o.push(add(l.sphere([s * 0.5, -0.55, 1.45], cfg.pick(0.42, 0.6)), 0.05));
        }
    }
    // the king under the claw
    let c = KING.with_z(H + z);
    o.push(add(Cone(c - UP * 0.4, KING - UP * 0.5, foot + 0.12, 0.42), 0.05));
    o.push(add(Cone(KING - UP * 0.65, KING - UP * 0.2, 0.5, 0.62), 0.05));
    o.push(add(Cone(KING - UP * 0.2, KING + UP * 0.6, cfg.r_feature(0.3), cfg.r_feature(0.28)), 0.05));
    o
}

/// The blade: one edge like flames, the other straight, shards that drift off its back, joined by threads of force.
fn blade(cfg: &Cfg) -> Vec<Op> {
    let d = EDGE.unit();
    let n = v(1.0, 0.0, 0.0).perp(d).unit();
    let x = d.cross(n);
    let mut o = sword(cfg, HILT, d, n, 1.9, [15.5, 1.25], 2.4);
    let t = cfg.pick(0.8, 1.1);
    let g = HILT + d * 1.9;
    for (i, u) in linspace(2.2, 12.6, 5).enumerate() {
        let a = g + d * u - x * 0.5;
        let l = 1.7 + 0.5 * (i % 2) as f64;
        o.push(add(FlatCone::new(a, a + (d * 0.75 - x).unit() * l, 1.05, cfg.r_feature(0.25), t, n).rounded(0.25 * t), 0.12));
    }
    o
}

/// Thorns along the spine, on the shoulders and elbows; a collar of iron with the mark of a slaad lord; a kilt of straps.
fn arms(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (p, c) = (Local(j.pelvis, j.rp, 1.0), Local(j.chest, j.rc, 1.0));
    let l = Local(j.head, j.rh, j.hs);
    let tip = cfg.tip(0.16);
    let mut o = Vec::new();
    for (a, b) in [(l.p(0.0, 1.0, 1.6), l.dir(0.0, 0.6, 1.0)), (l.p(0.0, 2.0, 0.6), l.dir(0.0, 1.0, 0.6)), (c.p(0.0, 2.7, 2.6), c.dir(0.0, 1.0, 0.6)), (c.p(0.0, 2.8, 0.9), c.dir(0.0, 1.0, 0.2)), (p.p(0.0, 1.9, 2.6), p.dir(0.0, 1.0, 0.1))] {
        o.push(add(curve(&[a, a + b * 1.3, a + b * 2.3 - UP * 0.4], &[0.75, 0.55, tip]), 0.15));
    }
    for s in [-1.0, 1.0] {
        for (q, d) in [([s * 4.6, 0.3, 3.2], [s * 0.5, 0.2, 1.0]), ([s * 5.2, 0.6, 2.2], [s * 1.0, 0.3, 0.4])] {
            let (a, d) = (c.p(q[0], q[1], q[2]), c.dir(d[0], d[1], d[2]));
            o.push(add(curve(&[a - d * 0.6, a + d * 0.9, a + d * 2.3 + UP * 0.4], &[0.8, 0.6, tip]), 0.15));
        }
        let e = j.elbow[s];
        let d = crate::kits::skeleton::bend_dir(j.sh[s], e, j.wrist[s], v(0.0, 1.0, 0.0));
        o.push(add(Cone(e, e + d * 2.4, 0.75, tip), 0.12));
        for (x, len) in [(1.2, 4.6), (2.5, 4.2)] {
            o.push(add(p.tube(&[[s * x, -1.9 + 0.25 * x, 0.2], [s * (x + 0.3), -2.4 + 0.25 * x, -0.5 * len], [s * (x + 0.5), -2.2 + 0.25 * x, -len]], &[0.72, 0.72, 0.6]), 0.12));
        }
    }
    o.push(add(p.tube(&[[0.0, -2.0, 0.2], [0.0, -2.7, -2.6], [0.0, -2.5, -5.4]], &[0.8, 0.8, 0.62]), 0.15));
    let ring: Vec<[f64; 3]> = (0..=30).map(|i| { let (s, k) = (12.0 * f64::from(i)).to_radians().sin_cos(); [3.1 * s, -2.3 * k, 0.4] }).collect();
    o.push(add(p.tube(&ring, &[cfg.pick(0.55, 0.62)]), 0.12));
    o.push(add(p.sphere([0.0, -2.45, 0.4], 0.95), 0.08));
    o.push(sub(p.sphere([0.0, -3.4, 0.4], 0.45), 0.1));
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = vec![limbo(cfg, DIAM, 0.95, 10820)];
    o.extend(game(cfg));
    o.extend(body(j, &BUILD));
    let l = Local(j.head, j.rh, j.hs);
    o.extend(head(cfg, &l, &Look { open: 14.0, look: [0.1, -1.0, -0.35], teeth: 1.3 }));
    o.extend(back_warts(cfg, j, &BUILD, 30, 10824));
    o.extend(arms(cfg, j));
    for s in [-1.0, 1.0] {
        o.extend(foot(cfg, j.ankle[s], j.toe[s], H + 0.5, 1.0, 1.4));
    }
    o.extend(blade(cfg));
    let d = EDGE.unit();
    let out = (j.hand[-1.0] - j.wrist[-1.0]).perp(d).unit();
    o.extend(grip(cfg, HILT, d, -out, 0.46, 1.1, 1.0));
    o.push(add(Cone(j.wrist[-1.0], HILT, 0.8, 0.7), 0.2));
    // two claws on the king
    let to = KING + UP * 0.3 - j.hand[1.0];
    o.extend(hand(cfg, j.hand[1.0], to, v(0.0, 0.5, -0.6), -1.0, 0.92, 0.25, 0.9));
    o.push(add(Cone(j.hand[1.0], KING + UP * 0.35, cfg.r_feature(0.38), cfg.r_feature(0.3)), 0.08));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let l = Local(j.head, j.rh, j.hs);
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg, &j))?, &[("top", l.p(0.0, 0.0, 2.0)[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], HILT), (j.hand[1.0], MOVE), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}

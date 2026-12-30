//! Performer Maestro (#1069), Medium, 25 mm base: the star of the season in the great death scene. A tomato came flying out of the pit; he
//! has it on the point of his rapier and does not miss a syllable.
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::cult::{candle, cape, robe};
use crate::kits::folk::{at, curve, face, grip, lock, Local, Mouth, H};
use crate::kits::legends::floor;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::kits::troupe::{boards, dressed, plume, rose, ruff, slipper, studs};
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const S: f64 = 0.95;
const RIGHT: V3 = at(-6.8, -2.6, 21.6);
const LEFT: V3 = at(1.7, -3.7, 18.8);
const FEET: [V3; 2] = [at(-2.9, -2.6, 1.4), at(2.7, 3.2, 1.4)];
const BLADE: f64 = 11.0;

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(0.0, 0.6, 14.3),
        pelvis_rot: v(-4.0, 0.0, 10.0),
        chest_rot: v(-6.0, 4.0, -8.0),
        head_rot: v(-10.0, -8.0, 28.0),
        head_scale: 1.16,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(RIGHT, LEFT),
        elbow_pole: Sides(v(-0.6, 0.5, -1.0), v(1.0, -0.3, -0.7)),
        toe: Sides(v(-0.35, -1.0, 0.0), v(1.0, -0.7, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Doublet, slashed and padded breeches, stockings, shoes with rosettes, half a cape, the ruff.
fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = dressed(j, 1.0, 1.1, 0.88);
    let slash = cfg.pick(0.16, 0.24);
    for s in [-1.0, 1.0] {
        o.extend(slipper(cfg, j, s));
        o.push(add(Sphere(j.ankle[s] + j.toe[s] * 1.5 + UP * 0.35, 0.62), 0.08));
        let (a, k) = (j.hip[s], j.knee[s]);
        let d = (k - a).unit();
        let m = basis(d, UP + v(0.1, 0.0, 0.0));
        let c = a.lerp(k, 0.5);
        o.push(add(Ellipsoid(c, v(2.45, 2.45, 3.5) * S, m), 0.3));
        o.push(add(Ring(a.lerp(k, 0.93), d, 1.15 * S, cfg.pick(0.36, 0.48)), 0.08));
        for i in 0..cfg.choose(9, 6) {
            let (q, p) = (std::f64::consts::TAU * f64::from(i) / f64::from(cfg.choose(9, 6))).sin_cos();
            let x = (m.0[0] * p + m.0[1] * q) * S;
            o.push(sub(curve(&[c + x * 1.9 - d * 2.1, c + x * 2.48, c + x * 1.9 + d * 2.1], &[0.6 * slash, slash, 0.6 * slash]), 0.06));
        }
        // rolls at the shoulders, cuffs
        let e = j.elbow[s];
        o.push(add(Ring(j.sh[s].lerp(e, 0.08), (e - j.sh[s]).unit(), 1.25 * S, cfg.pick(0.62, 0.68)), 0.1));
        o.push(add(Cone(e.lerp(j.wrist[s], 0.82), j.wrist[s], 0.82, 1.15), 0.08));
    }
    let g = robe(j, H + 13.0, 8.0, [3.9, 3.1], 1.0);
    o.extend(studs(cfg, &g, &[(0.0, 2.6, 0.36), (0.0, 3.8, 0.36), (0.0, 5.0, 0.36), (0.0, 6.2, 0.36)]));
    o.push(add(g.band(-180.0, 180.0, 1.7, 0.1, cfg.pick(0.45, 0.55)), 0.08));
    let z = g.rows[0][0] + 0.4;
    o.push(add(g.band(-180.0, 180.0, z, 0.0, cfg.pick(0.4, 0.5)), 0.08));
    o.push(add(g, 0.25));
    let c = j.chest;
    o.push(cape(cfg, c + v(0.4, 0.2, 0.0), &[[2.4, c[2] + 2.9], [3.7, c[2] + 1.6], [4.3, c[2] - 3.0], [5.6, c[2] - 8.6], [7.2, c[2] - 12.4]], [58.0, 66.0], 11.0));
    o.extend(ruff(cfg, j, 3.0, 11.0));
    o
}

/// One eyebrow up, a pointed beard, a mustache with ends, a flat cap with a plume.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, 0.97 * j.hs);
    let mut o = face(cfg, &l, Mouth::Purse, (-0.16, -0.02), (0.5, 0.36), 0.35);
    o.extend(crate::kits::city::brows(cfg, &l, [(0.5, 0.72), (0.38, 0.5)], 0.2));
    o.extend(lock(cfg, &l, &[[0.0, -1.8, -1.95], [0.0, -2.2, -2.6], [0.0, -2.5, -3.2]], [1.0, 0.0, 0.0], 0.4, 3, (0.34, 0.24), 0.08));
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[0.1 * s, -2.3, -1.0], [0.75 * s, -2.15, -1.12], [1.35 * s, -1.95, -0.75]], &[0.24, 0.24, cfg.pick(0.17, 0.3)]), 0.05));
        o.extend(lock(cfg, &l, &[[1.6 * s, -0.4, 0.8], [2.05 * s, 0.1, -0.6], [2.1 * s, 0.7, -1.7]], [0.0, 1.0, 0.0], 0.8, 4, (0.45, 0.3), 0.1));
    }
    o.push(add(l.ell([0.0, 0.7, 0.0], [1.9, 1.8, 1.9]), 0.15));
    // cap, pulled to the right
    o.push(add(l.disc([0.0, 0.1, 1.15], [-0.1, 0.1, 1.75], 2.15, 2.2, 0.25), 0.1));
    o.push(add(l.ell_r([-0.45, 0.35, 2.2], [2.75, 2.65, 0.85], rot(0.0, -11.0, 0.0)), 0.12));
    let p: Vec<V3> = [[1.9, -0.6, 1.6], [2.3, 0.3, 3.3], [1.6, 1.8, 4.6], [0.4, 3.4, 4.3], [-0.2, 4.2, 3.2]].iter().map(|q| l.p(q[0], q[1], q[2])).collect();
    o.extend(plume(cfg, &p, 0.85));
    o.push(add(l.sphere([1.95, -0.7, 1.5], 0.5), 0.05));
    o
}

/// Rapier with a cup hilt; the tomato sits two thirds up and drips.
fn rapier(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[-1.0];
    let d = v(-0.06, -0.24, 1.0).unit();
    let r = cfg.r_haft(0.42);
    let g = h + d * 1.4;
    let m = basis(d, v(0.0, -1.0, 0.0));
    let mut o = vec![
        add(Cone(h - d * 1.7, g, r, r), 0.05),
        add(Sphere(h - d * 2.0, 0.7), 0.06),
        add(Ellipsoid(g - d * 0.1, v(1.75, 1.75, 0.75), m), 0.05),
        sub(Ellipsoid(g - d * 0.95, v(1.35, 1.35, 0.75), m), 0.05),
        add(Cone(g - m.0[0] * 2.1, g + m.0[0] * 2.1, r, r), 0.06),
        add(curve(&[g + m.0[1] * 1.3, h + m.0[1] * 1.95, h - d * 1.8], &[cfg.r_haft(0.36)]), 0.08),
        add(Cone(g, g + d * BLADE, cfg.pick(0.56, 0.62), cfg.r_haft(0.4)), 0.04),
    ];
    o.extend(grip(cfg, h, d, v(-1.0, 0.35, -0.2), r, 0.92, 1.0));
    let c = g + d * (0.68 * BLADE);
    for i in 0..5 {
        let (s, k) = (1.2566 * f64::from(i)).sin_cos();
        o.push(add(Ellipsoid(c + (m.0[0] * k + m.0[1] * s) * 0.75, v(1.05, 1.05, 1.3), m), 0.25));
        o.push(add(Cone(c + d * 1.15, c + d * 1.35 + (m.0[0] * k + m.0[1] * s) * 1.15, 0.36, cfg.pick(0.26, 0.45)), 0.05)); // calyx
    }
    let q = c - d * 1.1;
    o.push(add(curve(&[q, q - d * 1.6 - m.0[1] * 0.2, q - d * 2.6 + m.0[1] * 0.1], &[0.8, cfg.pick(0.5, 0.6), 0.66]), 0.12)); // juice down the blade
    o
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let j = joints();
    let mut o = vec![floor(DIAM, boards(6901, 3.2))];
    o.extend(clothes(cfg, &j));
    o.extend(head(cfg, &j));
    o.extend(rapier(cfg, &j));
    // the hand on his heart
    let (h, pl) = (j.hand[1.0], j.rc * v(0.1, 1.0, 0.0));
    o.extend(crate::kits::arctic::hand(cfg, h, v(-1.0, -0.1, 0.3), pl, 0.92, true, [(6.0, 1.0), (8.0, 1.0), (10.0, 1.0), (10.0, 0.95)], 0.0));
    // footlights, flowers for him and one more tomato for the author
    for (i, x) in [-6.8, 0.2, 7.0].into_iter().enumerate() {
        o.extend(candle(cfg, at(x, -9.6 + 0.045 * x * x, 0.35), 1.6, 0.85, i as f64));
    }
    for (x, y, dx, dy) in [(8.6, -3.8, -1.0, 0.75), (8.9, -2.0, -1.0, 0.45), (8.0, -5.2, -0.9, 1.0)] {
        o.extend(rose(cfg, at(x, y, 0.7), v(dx, dy, 0.14), 3.4));
    }
    let t = at(-7.6, 3.4, 0.5);
    o.push(add(Ellipsoid(t, v(2.2, 1.9, 0.55), M3::ID), 0.15));
    o.push(add(Ellipsoid(t + UP * 0.5, v(1.25, 1.2, 0.95), M3::ID), 0.2));
    for a in [0.4, 1.7, 3.1, 4.4, 5.4f64] {
        o.push(add(Sphere(t + v(a.cos() * 2.6, a.sin() * 2.3, 0.05), 0.55), 0.12));
    }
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

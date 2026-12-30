//! Gray Slaad (#1078), Medium, 25 mm base: gray slaadi go among people in human shape. This one is on its way home from a ball. It still wears
//! the doublet, the ruff and half a cape, and raises its face in greeting as others raise a hat; the claws of the other hand stay behind its
//! back, where they belong in company.
use crate::geom::{linspace, rot, v, V3};
use crate::kits::folk::{at, curve, face, Gown, Local, Mouth, H};
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::kits::slaad::{body, foot, hand, head, limbo, warts, Build, Look};
use crate::sdf::{add, sub, Cone, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const S: f64 = 0.95;
const FEET: [V3; 2] = [at(-2.9, -0.4, 1.7), at(3.0, 1.6, 1.7)];
const MASK: V3 = at(8.0, -3.6, 27.4);
const BEHIND: V3 = at(-3.0, 5.6, 14.6);
const BUILD: Build = Build { limbs: 0.86, chest: 0.94, paunch: 0.4 };

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(0.0, 1.4, 12.8),
        chest_rot: v(14.0, 0.0, 4.0),
        head_rot: v(-8.0, -4.0, 10.0),
        head_scale: 1.12,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(BEHIND, MASK),
        arm_mul: 1.14,
        knee_pole: Sides(v(-0.6, -1.0, 0.0), v(0.6, -1.0, 0.0)),
        elbow_pole: Sides(v(-1.0, 0.5, 0.0), v(1.0, 0.3, -0.6)),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.5, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// The human face with its hair, hollow behind, limp at the chin, in the hand that holds it by the hair.
fn mask(cfg: &Cfg, c: V3) -> Vec<Op> {
    let l = Local(c + v(0.3, -1.6, -2.2), rot(8.0, 10.0, 14.0), 0.92);
    let mut o = face(cfg, &l, Mouth::Shut, (0.0, 0.1), (0.3, 0.42), 0.0);
    // hair, parted, with a tail that the hand holds; a small mustache
    o.push(add(l.ell([0.0, 0.3, 1.15], [1.95, 2.05, 1.45]), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 0.2, -1.65, 1.9], [s * 1.4, -1.35, 1.3], [s * 1.95, -0.3, 0.1], [s * 1.8, 0.2, -1.4]], &[0.42, 0.5, 0.5, cfg.pick(0.35, 0.45)]), 0.12));
        o.push(add(l.tube(&[[s * 0.1, -2.35, -0.95], [s * 0.7, -2.15, -0.98], [s * 1.15, -1.75, -0.75]], &[cfg.r_feature(0.24), cfg.r_feature(0.22), cfg.r_feature(0.18)]), 0.05));
    }
    // nothing is in it
    o.push(sub(l.ell([0.0, 1.6, -0.5], [1.25, 1.75, 1.5]), 0.12));
    o.push(add(l.tube(&[[0.0, 0.2, 1.8], [-0.1, 1.0, 3.0]], &[0.9, 0.8]), 0.25));
    o.push(add(Cone(l.p(-0.1, 1.0, 2.8), c, 0.75, 0.7), 0.2));
    o
}

/// Doublet with buttons and skirts, ruff, breeches that burst at the knee, half a cape.
fn dress(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (p, c) = (Local(j.pelvis, j.rp, S), Local(j.chest, j.rc, S));
    let r = cfg.pick(0.32, 0.46);
    let g = Gown {
        rows: vec![[-2.6, 4.5, 3.7, 0.0, 0.0], [0.4, 3.45, 2.9, 0.0, -0.15], [2.2, 3.2, 2.85, 0.0, -0.3]],
        folds: |a: f64, z: f64| 0.24 * ((0.6 - z) / 3.0).clamp(0.0, 1.0) * (9.0 * a).cos(),
        frame: p,
    };
    let mut o = vec![add(g.band(-180.0, 180.0, 0.9, 0.12, cfg.pick(0.5, 0.58)), 0.08), add(g.band(-180.0, 180.0, -2.1, 0.0, r), 0.1)];
    o.push(add(g, 0.25));
    // buttons
    for z in linspace(-1.6, 2.0, cfg.choose(5, 3)) {
        o.push(add(c.sphere([0.0, -2.15 * (1.0 - (z / 2.9f64).powi(2)).sqrt(), z], cfg.pick(0.36, 0.48)), 0.04));
    }
    // ruff: a wave round the neck
    let n = Local(j.neck, j.rc, S);
    let wave: Vec<[f64; 3]> = (0..=80)
        .map(|i| {
            let a = f64::from(i) * 4.5f64.to_radians();
            let q = 3.1 + 0.15 * (10.0 * a).cos();
            [q * a.sin(), -0.2 - 0.95 * q * a.cos(), 0.1 + 0.42 * (10.0 * a).sin()]
        })
        .collect();
    o.push(add(n.disc([0.0, -0.2, -0.5], [0.0, -0.2, 0.5], 3.0, 3.0, 0.3), 0.15));
    o.push(add(n.tube(&wave, &[cfg.pick(0.4, 0.5)]), 0.12));
    for s in [-1.0, 1.0] {
        let (h, k) = (j.hip[s], j.knee[s]);
        // breeches with torn ends
        o.push(add(Cone(h, h.lerp(k, 0.62), 2.0 * S, 2.05 * S), 0.35));
        let d = (k - h).unit();
        let m = crate::geom::basis(d, v(0.0, -1.0, 0.0));
        for i in 0..6 {
            let (sn, cs) = (60.0 * f64::from(i)).to_radians().sin_cos();
            let out = m.0[0] * sn + m.0[1] * cs;
            let a = h.lerp(k, 0.6) + out * (1.75 * S);
            o.push(add(Cone(a, a + d * (1.5 + 0.5 * f64::from(i % 2)) + out * 0.35, 0.65, cfg.pick(0.32, 0.45)), 0.2));
        }
        // puffed shoulder, slashed
        let e = j.elbow[s];
        let q = j.sh[s].lerp(e, 0.22);
        o.push(add(Sphere(q, 1.95 * S), 0.25));
        let u = (e - j.sh[s]).unit();
        let m = crate::geom::basis(u, v(0.0, 0.0, 1.0));
        for i in 0..6 {
            let (sn, cs) = (60.0 * f64::from(i) + 30.0).to_radians().sin_cos();
            let out = m.0[0] * sn + m.0[1] * cs;
            o.push(sub(Cone(q + out * (1.98 * S) - u * 0.9, q + out * (1.98 * S) + u * 0.9, 0.24, 0.24), 0.1));
        }
        o.push(add(crate::kits::folk::hoop(j.sh[s].lerp(e, 0.48), u, 1.25 * S, cfg.pick(0.4, 0.5)), 0.12));
    }
    // half a cape from the left shoulder down the back
    let top = [c.p(4.3, 0.9, 3.0), c.p(2.4, 2.4, 3.2), c.p(0.0, 2.8, 3.1)];
    for (i, t) in linspace(0.0, 1.0, 7).enumerate() {
        let a = crate::kits::folk::spline(&top, 3)[i];
        let end = at(6.4 - 6.0 * t, 4.8 + 2.0 * t - 0.8 * (i % 2) as f64, 7.4 - 0.8 * (i % 2) as f64);
        let m = a.lerp(end, 0.5) + v(0.4, 1.0, 0.0);
        o.push(add(curve(&[a, m, end], &[0.75, 0.85, 0.7]), 0.5));
    }
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = vec![limbo(cfg, DIAM, 0.95, 10811)];
    o.extend(body(j, &BUILD));
    o.extend(dress(cfg, j));
    let l = Local(j.head, j.rh, j.hs);
    o.extend(head(cfg, &l, &Look { open: 0.0, look: [0.2, -1.0, 0.0], teeth: 0.9 }));
    let m = l.p(0.0, 0.0, 0.2);
    let up = l.dir(0.0, 0.5, 1.0);
    o.extend(warts(cfg, (m, v(2.6, 2.4, 1.75) * l.s, l.r), 34, [0.28, 0.5], 10812, move |p| (p - m).dot(up) > 1.0));
    for s in [-1.0, 1.0] {
        o.extend(foot(cfg, j.ankle[s], j.toe[s], H + 0.5, S, 1.3));
    }
    o.extend(hand(cfg, j.hand[-1.0], v(0.9, 0.35, -0.25), v(0.0, 1.0, 0.1), -1.0, S, 0.35, 2.6));
    o.extend(hand(cfg, j.hand[1.0], v(-0.35, -0.75, 0.3), v(0.0, -0.4, -1.0), -1.0, S, 1.0, 1.5));
    o.extend(mask(cfg, j.hand[1.0]));
    // the invitation, on the ground, and a shoe that did not hold
    let c = at(-5.6, -7.4, 1.15);
    let i = Local(c, rot(6.0, -5.0, 28.0), 1.0);
    o.push(add(i.cuboid([0.0, 0.0, 0.0], [1.9, 1.35, cfg.pick(0.32, 0.5)], 0.1), 0.05));
    o.push(add(i.sphere([0.0, 0.0, 0.35], 0.5), 0.08));
    o.push(add(Cone(c, at(-5.4, -7.2, 0.2), 1.0, 1.1), 0.1));
    o.extend(crate::kits::folk::shoe(at(6.6, -6.2, 2.0), v(-0.4, -1.0, 0.0), 0.9));
    o.push(sub(Sphere(at(6.7, -6.0, 3.0), 0.75), 0.1));
    o.push(add(Cone(at(6.4, -6.8, 1.2), at(6.4, -6.8, 0.2), 0.9, 1.0), 0.1));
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
        for (a, b) in [(j.hand[-1.0], BEHIND), (j.hand[1.0], MASK), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, |cfg| parts(cfg, &joints()));
    }
}

//! Pirate Admiral (#1070), Medium, 25 mm base: a boot on the bow chaser, scimitar and pistol out, and the hats of the last three captains who
//! disagreed in a neat pile. The parrot on her shoulder wears the same hat as she does: it is the vice admiral.
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::bandit::pistol_op;
use crate::kits::faces::{woman, Woman};
use crate::kits::folk::{at, curve, grip, plait, Local, H};
use crate::kits::forest_folk::blade;
use crate::kits::legends::{floor, hat};
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt::{self, disc};
use crate::kits::troupe::{bicorne, boards, boot, coat, dressed, epaulet, parrot, plume};
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const S: f64 = 0.95;
const RIGHT: V3 = at(-6.3, -3.0, 15.8);
const LEFT: V3 = at(6.0, -3.6, 20.2);
/// Middle of the gun and the radius of its barrel there.
const GUN: V3 = at(1.0, -6.2, 3.0);
const BORE: f64 = 1.75;
const FEET: [V3; 2] = [at(-2.8, 3.2, 1.4), at(2.4, -5.9, 3.0 + BORE + 1.05)];

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(0.0, 1.8, 14.2),
        pelvis_rot: v(2.0, 3.0, -4.0),
        chest_rot: v(-2.0, -5.0, 2.0),
        head_rot: v(-4.0, 3.0, 10.0),
        head_scale: 1.16,
        span_mul: 0.95,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(RIGHT, LEFT),
        elbow_pole: Sides(v(-0.9, 0.8, -0.3), v(0.9, 0.3, -0.8)),
        toe: Sides(v(-0.7, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        knee_pole: Sides(v(-0.4, -1.0, 0.0), v(0.35, -1.0, 0.6)),
        ..Pose::default()
    }
    .solve()
}

/// Long coat with braid, epaulets and turned-back cuffs, waistcoat, sash across, boots over the knee.
fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (mut o, edge) = coat(cfg, j, H + 6.6, 2.0, [5.4, 5.0], [16.0, 62.0]);
    o.extend(edge);
    o.extend(dressed(j, 0.98, 1.12, 1.0));
    let c = Local(j.chest, j.rc, S);
    for s in [-1.0, 1.0] {
        o.extend(boot(cfg, j, s, 0.86));
        o.extend(epaulet(cfg, j, s));
        let (e, w) = (j.elbow[s], j.wrist[s]);
        o.push(add(Cone(e.lerp(w, 0.5), e.lerp(w, 0.92), 1.15, 1.42), 0.08));
        o.push(add(Ring(e.lerp(w, 0.52), (w - e).unit(), 1.15, cfg.pick(0.3, 0.42)), 0.05));
        // ruffle below the cuff
        o.push(add(Cone(e.lerp(w, 0.95), w, 1.05, 0.85), 0.1));
        for (i, z) in [2.0, 0.6, -0.8, -2.2].into_iter().enumerate() {
            let x = s * (1.75 - 0.1 * i as f64);
            let y = if i == 0 { -1.95 } else { -2.45 }; // the chest slopes back to the collar
            o.push(add(c.sphere([x, y, z], cfg.pick(0.4, 0.5)), 0.05));
            o.push(add(c.tube(&[[x, y + 0.03, z], [x + 0.95 * s, y + 0.4, z + 0.1]], &[cfg.pick(0.3, 0.42)]), 0.05));
        }
    }
    // neckcloth, order on a sash
    for z in [2.6, 1.7, 0.7] {
        o.push(add(c.ell([0.0, -1.95, z], [0.95, 0.75, 0.75]), 0.12));
    }
    for d in [-0.45, 0.0, 0.45] {
        o.push(add(c.tube(&[[3.1 + d, -1.2, 2.5], [1.4 + d, -2.55, 0.6 - 0.4 * d], [-0.9 + d, -2.7, -2.2], [-2.6 + d, -1.9, -4.2]], &[cfg.pick(0.42, 0.5)]), 0.08));
    }
    o.push(add(c.ell([-0.6, -3.0, -1.7], [0.85, 0.4, 0.85]), 0.05));
    o
}

/// Patch over the right eye, a smile, a plait over the left shoulder blade, and the hat.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, 0.97 * j.hs);
    let w = Woman {
        look: (0.06, 0.0),
        brows: [0.05, 0.24],
        nose: (0.56, 0.25),
        broad: 1.0,
        mouth: [[-0.5, -1.94, -1.42], [-0.15, -2.16, -1.4], [0.25, -2.14, -1.34], [0.62, -1.88, -1.1]],
    };
    let mut o = woman(cfg, &l, &w);
    o.push(add(l.ell([0.0, 0.5, 0.3], [2.0, 2.1, 2.15]), 0.12));
    o.push(add(l.ell_r([-0.7, -1.95, 0.02], [0.66, 0.36, 0.62], rot(0.0, 0.0, -18.0)), 0.05));
    o.push(add(l.tube(&[[-1.9, -0.4, 0.55], [-1.3, -1.62, 0.35], [-0.1, -2.0, 0.65], [1.0, -1.72, 1.0], [1.8, -0.7, 1.15]], &[cfg.pick(0.27, 0.42)]), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[1.6 * s, -0.7, 0.6], [1.95 * s, -0.1, -0.7], [1.7 * s, 0.8, -1.8]], &[0.5, 0.6, cfg.pick(0.4, 0.5)]), 0.12));
    }
    let p: Vec<V3> = [[0.4, 2.2, -0.8], [0.9, 2.9, -2.4], [1.3, 3.2, -4.4], [1.3, 3.5, -6.6], [1.0, 3.9, -8.4]].iter().map(|q| l.p(q[0], q[1], q[2])).collect();
    o.extend(plait(cfg, &p, v(0.0, 1.0, 0.0), 0.95));
    let b = Local(l.p(0.0, 0.2, 1.2), l.r * rot(-4.0, 6.0, 0.0), l.s);
    o.extend(bicorne(cfg, &b, 3.7));
    let q: Vec<V3> = [[1.4, -1.6, 1.7], [1.9, -0.9, 3.7], [1.2, 0.8, 5.0], [0.0, 2.5, 4.9], [-0.7, 3.8, 3.7]].iter().map(|q| b.p(q[0], q[1], q[2])).collect();
    o.extend(plume(cfg, &q, 0.95));
    o
}

/// Scimitar, its point up and back, and the pistol, cocked.
fn arms(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[-1.0];
    let d = v(-0.14, -0.12, 1.0).unit();
    let front = v(-0.35, -1.0, 0.0).perp(d);
    let r = cfg.r_haft(0.44);
    let g = h + d * 1.5;
    let mut o = vec![
        add(Cone(h - d * 1.7, g, r, r), 0.05),
        add(Ellipsoid(h - d * 1.9 + front * 0.25, v(0.6, 0.85, 0.6), basis(d, front)), 0.08),
        add(curve(&[g - front * 1.7 + d * 0.5, g, g + front * 1.6, h + front * 2.0, h - d * 1.7 + front * 0.4], &[cfg.pick(0.4, 0.5)]), 0.08),
    ];
    // the point curves back, the edge lies in front
    o.extend(blade(cfg, g, d, -front, 13.0, 1.25));
    o.extend(grip(cfg, h, d, v(-1.0, 0.5, -0.2), r, 0.92, 1.0));
    // poison beads on the edge
    for (t, k) in [(4.0, 1.4), (7.0, 1.3)] {
        o.push(add(curve(&[g + d * t + front * (0.7 * k), g + d * (t - 0.9) + front * k], &[cfg.pick(0.32, 0.46), cfg.pick(0.5, 0.58)]), 0.08));
    }
    let (p, a) = (j.hand[1.0], v(0.35, -0.6, 0.72).unit());
    o.push(pistol_op(cfg, p + UP * 0.1, a, UP, 0.95));
    let m = v(0.0, 0.55, 1.0).perp(a.cross(UP).unit());
    o.extend(grip(cfg, p - m * 0.3, m, v(0.7, 0.7, -0.1), 0.52, 0.92, 1.0));
    o
}

/// The bow chaser across the front on its cheeks, a lit match in its vent.
fn gun(cfg: &Cfg) -> Vec<Op> {
    let l = Local(GUN, basis(v(-1.0, 0.0, 0.05), UP), 1.0); // z along the barrel to the muzzle, y up
    let p = |z: f64| l.p(0.0, 0.0, z);
    let mut o = vec![
        add(disc(p(-6.6), p(8.0), 2.0, 1.5, 0.2), 0.08),
        add(disc(p(7.4), p(8.4), 1.6, 1.95, 0.25), 0.1),
        sub(Cone(p(6.5), p(9.4), 0.9, 0.9), 0.06),
        add(Ellipsoid(p(-6.6), v(1.95, 1.95, 0.9), l.r), 0.1),
        add(Cone(p(-7.2), p(-8.1), 0.55, 0.85), 0.1),
    ];
    for (z, r) in [(-6.0, 2.05), (-2.6, 1.9), (3.4, 1.7)] {
        o.push(add(Ring(p(z), l.r.0[2], r, cfg.pick(0.34, 0.46)), 0.08));
    }
    for y in [-1.0, 1.0] {
        // cheeks of the carriage, two trucks each
        o.push(add(Cuboid(at(GUN[0] - 0.6, GUN[1] + 1.75 * y, 1.75), v(4.8, 0.5, 1.15), 0.2, M3::ID), 0.05));
        for x in [-3.6, 2.6] {
            let c = at(GUN[0] + x, GUN[1] + 2.25 * y, 1.15);
            o.push(add(disc(c - v(0.0, 0.45, 0.0), c + v(0.0, 0.45, 0.0), 1.15, 1.15, 0.15), 0.05));
            o.push(add(Sphere(c + v(0.0, 0.5 * y, 0.0), cfg.pick(0.4, 0.5)), 0.05));
        }
    }
    o.push(add(Cuboid(at(GUN[0] - 0.6, GUN[1], 1.2), v(4.2, 1.8, 0.8), 0.15, M3::ID), 0.05));
    o
}

/// Three hats, one on the other.
fn trophies(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let c = at(-7.2, -0.6, 0.6);
    for (i, (r, x, a)) in [(2.7, 0.0, 0.0), (2.5, 0.25, 6.0), (2.3, -0.2, -7.0)].into_iter().enumerate() {
        o.extend(hat(cfg, &Local(c + v(x, 0.1 * x, 1.35 * i as f64), rot(a, 0.7 * a, 0.0), 1.0), r));
    }
    o
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let j = joints();
    let mut o = vec![floor(DIAM, boards(1071, 3.0))];
    o.extend(clothes(cfg, &j));
    o.extend(head(cfg, &j));
    o.extend(arms(cfg, &j));
    o.extend(gun(cfg));
    o.extend(trophies(cfg));
    let l = Local(j.sh[1.0] + j.rc * v(0.5, 0.5, 1.55), rot(0.0, 0.0, 24.0), 1.15);
    o.extend(parrot(cfg, &l));
    o.extend(bicorne(cfg, &Local(l.p(0.0, -0.2, 4.0), l.r * rot(-6.0, -8.0, 0.0), l.s), 1.3));
    // round shot
    for (x, y, z) in [(6.6, 4.6, 1.2), (8.6, 3.2, 1.2), (8.5, 5.6, 1.2), (7.9, 4.5, 2.85)] {
        o.push(add(Sphere(at(x, y, z), 1.2), 0.08));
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

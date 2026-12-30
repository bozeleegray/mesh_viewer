//! Cultist Fanatic (#1052), Medium, 25 mm base: a street preacher of the end of all things. He stands on a crate, thrusts the sign of
//! his patron at the sky and shouts. The congregation, one cat, has gone to sleep on the leaflets.
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::city::{brows, talking};
use crate::kits::cult::{belt, hem, pact_blade, robe, sleeve, straps, wild_hair};
use crate::kits::folk::{at, curve, face, grip, lock, shoe, sleeping_cat, Gown, Local, Mouth, H};
use crate::kits::legends::floor;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt::{self, courses, disc};
use crate::sdf::{add, sub, Cone, Cuboid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const S: f64 = 0.95;
/// Height of the crate.
const BOX: f64 = 5.0;
const FEET: [V3; 2] = [at(-2.3, 3.7, BOX + 1.25), at(2.4, 1.6, BOX + 1.25)];
const SWORD: V3 = at(-7.3, 0.4, BOX + 14.6);
const SIGN: V3 = at(5.4, -0.8, BOX + 29.4);

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(0.0, 2.8, BOX + 14.2),
        pelvis_rot: v(0.0, 0.0, 4.0),
        chest_rot: v(-4.0, -5.0, 6.0),
        head_rot: v(-10.0, 0.0, 8.0),
        head_scale: 1.16,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(SWORD, SIGN),
        elbow_pole: Sides(v(-1.0, 0.5, -0.4), v(1.0, 0.2, -0.3)),
        toe: Sides(v(-0.45, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// The crate: boards with gaps between them, a frame of battens.
fn crate_ops(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(0.0, 2.9, 0.0), rot(0.0, 0.0, 5.0), 1.0);
    let (x, y) = (5.3, 3.9);
    let mut o = vec![add(l.cuboid([0.0, 0.0, 0.5 * BOX], [x, y, 0.5 * BOX], 0.15), 0.05)];
    let w = cfg.pick(0.16, 0.24);
    for z in [1.75, 3.3] {
        for s in [-1.0, 1.0] {
            o.push(sub(l.cone([-x, s * y, z], [x, s * y, z], w, w), 0.03));
            o.push(sub(l.cone([s * x, -y, z], [s * x, y, z], w, w), 0.03));
        }
    }
    for k in [-1.95, 0.0, 1.95] {
        o.push(sub(l.cone([-x, k, BOX], [x, k, BOX], w, w), 0.03));
    }
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            o.push(add(l.cuboid([sx * (x - 0.45), sy * (y + 0.05), 0.5 * BOX], [0.75, 0.35, 0.5 * BOX], 0.12), 0.03));
            o.push(add(l.cuboid([sx * (x + 0.05), sy * (y - 0.45), 0.5 * BOX], [0.35, 0.75, 0.5 * BOX], 0.12), 0.03));
            for z in [0.9, 4.1] {
                o.push(add(l.sphere([sx * (x - 0.45), sy * (y + 0.38), z], cfg.pick(0.24, 0.34)), 0.03));
            }
        }
    }
    // the batten across the front
    let e = cfg.pick(0.3, 0.42);
    o.push(add(l.cuboid_r([0.0, -y - 0.05, 0.5 * BOX], [5.0, e, 0.6], 0.1, rot(0.0, 24.0, 0.0)), 0.03));
    o
}

fn clothes(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.1, 1.0);
    let g = robe(j, H + BOX + 1.1, 4.0, [4.3, 3.7], 7.0);
    o.push(hem(cfg, &g));
    o.extend(belt(cfg, &g, 34.0, 5.2));
    o.push(add(g, 0.3));
    for s in [-1.0, 1.0] {
        o.push(add(Cone(j.knee[s], j.ankle[s], 0.95, 0.75), 0.2));
        o.extend(shoe(j.ankle[s], j.toe[s], S));
        o.extend(sleeve(cfg, j, s, 0.72));
    }
    // leather armor: a jerkin laced in front
    let c = Local(j.chest, j.rc, S);
    let jerkin = Gown {
        rows: vec![[-4.6, 3.7, 3.0, 0.0, 0.0], [-2.6, 3.3, 2.6, 0.0, 0.0], [0.6, 3.75, 2.75, 0.0, 0.0], [2.3, 3.4, 2.35, 0.0, 0.1], [3.1, 2.3, 1.9, 0.0, 0.1]],
        folds: |a: f64, z: f64| 0.1 * (-((z + 3.0) / 1.6).powi(2)).exp() * (9.0 * a).cos(),
        frame: c,
    };
    let w = cfg.pick(0.14, 0.2);
    let slit = jerkin.line(&[(0.0, -4.4), (0.0, -1.0), (0.0, 2.6)], 0.05);
    let lace: Vec<Op> = (0..5)
        .flat_map(|i| {
            let z = -3.0 + 1.1 * f64::from(i);
            [(-9.0, 9.0), (9.0, -9.0)].map(|(a, b)| jerkin.line(&[(a, z), (0.0, z + 0.35), (b, z + 0.7)], 0.1))
        })
        .map(|p| add(curve(&p, &[cfg.pick(0.3, 0.42)]), 0.04))
        .collect();
    let edge = jerkin.band(-180.0, 180.0, -4.3, 0.0, cfg.pick(0.34, 0.48));
    o.push(add(jerkin, 0.08));
    o.push(sub(curve(&slit, &[w]), 0.05));
    o.push(add(edge, 0.06));
    o.extend(lace);
    o.extend(straps(cfg, &Local(j.chest - j.rc * v(0.0, 0.0, 3.1), j.rc, S), 3.45, -2.85, &[0.0]));
    // the hood lies on the shoulders and hangs down behind
    let n = Local(j.neck, j.rc, S);
    o.push(add(n.tube(&[[0.0, -2.2, -0.9], [2.3, -1.0, -0.2], [2.4, 1.2, 0.3], [0.0, 2.3, 0.4], [-2.4, 1.2, 0.3], [-2.3, -1.0, -0.2], [0.0, -2.2, -0.9]], &[0.62, 0.85, 1.0, 1.15, 1.0, 0.85, 0.62]), 0.2));
    o.push(add(n.tube(&[[0.0, 2.1, 0.3], [0.2, 3.0, -1.5], [0.0, 2.9, -3.8]], &[1.5, 1.2, 0.55]), 0.35));
    o
}

fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = vec![add(Cone(j.neck - j.rc * v(0.0, 0.0, 1.0), j.on_head(v(0.0, 0.3, -0.8)), 1.15, 1.05), 0.3)];
    o.extend(face(cfg, &l, Mouth::Shut, (0.0, 0.1), (0.5, 0.36), 0.8));
    o.extend(talking(cfg, &l, 0.72, 0.62));
    o.extend(brows(cfg, &l, [(0.42, 0.85), (0.42, 0.85)], 0.17));
    o.extend(wild_hair(cfg, &l, 1.7));
    // a beard that has not seen a comb since the revelation
    for (x, k) in [(-1.1, 0.8), (-0.55, 1.05), (0.0, 1.2), (0.55, 1.05), (1.1, 0.8)] {
        let q = [[x, -1.35, -2.0], [1.1 * x, -1.9, -2.6 - 0.5 * k], [1.35 * x + 0.15, -1.75, -2.5 - 1.6 * k]];
        o.extend(lock(cfg, &l, &q, [1.0, 0.0, 0.0], 0.38, 2, (0.42, 0.26), 0.12));
    }
    o
}

/// The sign: an open eye in a ring of seven flames, on a short staff.
fn sign(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (h, d) = (j.hand[1.0], v(0.08, -0.12, 1.0).unit());
    let r = cfg.r_haft(0.45);
    let mut o = vec![add(Cone(h - d * 2.2, h + d * 3.0, r, r), 0.05), add(Sphere(h - d * 2.3, 0.75), 0.06)];
    o.extend(grip(cfg, h, d, v(0.9, 0.5, 0.0), r, 0.92, 1.0));
    let l = Local(h + d * 4.6, basis(d, v(0.0, 1.0, 0.1)), 1.0);
    let t = cfg.pick(0.42, 0.55);
    // solid from ring to eye: light does not come through, as the skeptics like to remark
    o.push(add(disc(l.p(0.0, -t, 0.0), l.p(0.0, t, 0.0), 2.05, 2.05, 0.15), 0.05));
    o.push(add(Ring(l.p(0.0, 0.0, 0.0), l.dir(0.0, 1.0, 0.0), 2.0, cfg.pick(0.55, 0.68)), 0.05));
    for s in [-1.0, 1.0] {
        let y = s * (t + 0.05);
        o.push(add(l.ell([0.0, y, 0.0], [1.35, 0.4, 0.75]), 0.05));
        o.push(sub(l.ell([0.0, y + s * 0.42, 0.0], [0.32, 0.32, 0.52]), 0.04));
    }
    for i in 0..7 {
        let a = std::f64::consts::TAU * (f64::from(i) + 0.5) / 7.0;
        let (s, c) = (a + std::f64::consts::PI).sin_cos();
        let q = |r: f64, b: f64| [r * s + b * c, 0.0, r * c - b * s];
        o.push(add(l.tube(&[q(1.9, 0.0), q(2.9, 0.35), q(3.9, -0.1)], &[0.72, 0.55, cfg.pick(0.24, 0.5)]), 0.1));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut ops = vec![floor(DIAM, |x, y| 0.45 + courses(x - 0.2 * y, y + 0.2 * x, 2.7, 3.4))];
    ops.extend(crate_ops(cfg));
    ops.extend(clothes(cfg, &j));
    ops.extend(head(cfg, &j));
    ops.extend(sign(cfg, &j));
    // the pact blade, held away from the body
    let d = v(-0.26, -0.16, 1.0).unit();
    let l = Local(j.hand[-1.0] + d * 1.6, basis(d, v(0.3, -1.0, 0.0)), 1.0);
    let (blade, mid) = pact_blade(cfg, &l, 10.5, 0.5);
    ops.extend(blade);
    ops.extend(grip(cfg, mid, d, v(-1.0, 0.3, 0.0), cfg.r_haft(0.45), 0.92, 1.0));
    // the congregation, on three leaflets
    for (x, y, a) in [(-3.4, -5.6, 20.0), (0.4, -8.6, -12.0), (3.6, -6.0, 35.0)] {
        ops.push(add(Cuboid(at(x, y, 0.62), v(1.35, 1.8, cfg.pick(0.3, 0.42)), 0.08, rot(3.0, -3.0, a)), 0.04));
    }
    ops.extend(sleeping_cat(cfg, &Local(at(0.1, -6.3, 0.6), M3::ID, 1.0)));
    // the bowl for the offerings, and the offering
    let b = at(7.6, -3.0, 0.5);
    ops.push(add(disc(b - UP * 0.3, b + UP * 1.3, 1.1, 1.75, 0.15), 0.05));
    ops.push(sub(Sphere(b + UP * 2.1, 1.6), 0.08));
    ops.push(add(disc(b + UP * 0.3, b + UP * 0.85, 0.65, 0.65, 0.1), 0.03));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &ops)?, &[("top", j.crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], SWORD), (j.hand[1.0], SIGN), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }
}

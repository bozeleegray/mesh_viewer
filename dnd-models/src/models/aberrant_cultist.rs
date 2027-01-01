//! Aberrant Cultist (#1052), Medium, 25 mm base: something from beyond the stars has moved into the right sleeve. One tentacle lashes out;
//! the other one has taken up the tea, and sticks out its smallest tip while it does. The cultist listens to a voice in the head.
use crate::geom::{rot, v, UP, V3};
use crate::kits::bandit::hood_ops;
use crate::kits::cult::{belt, hem, robe, sleeve};
use crate::kits::folk::{at, curve, face, shoe, Local, Mouth, H};
use crate::kits::legends::{eye, floor};
use crate::kits::person::open_hand;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt::{self, courses, disc};
use crate::kits::tentacle::Tentacle;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const S: f64 = 0.96;
const FEET: [V3; 2] = [at(-2.4, 1.6, 1.9), at(2.2, -0.8, 1.9)];
/// Where the right wrist would be, and the left hand at the temple.
const ARM: V3 = at(-6.2, -4.2, 17.2);
const TEMPLE: V3 = at(4.3, -1.7, 26.4);
/// Middle of the saucer.
const TEA: V3 = at(1.6, -8.2, 17.6);

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: at(0.0, 0.8, 14.8),
        pelvis_rot: v(0.0, 0.0, -6.0),
        chest_rot: v(4.0, 0.0, 2.0),
        head_rot: v(4.0, 6.0, 4.0),
        head_scale: 1.16,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(ARM, TEMPLE),
        elbow_pole: Sides(v(-1.0, 0.4, -0.7), v(1.0, -0.3, -0.6)),
        toe: Sides(v(-0.4, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Tentacle with two rows of suckers on the side toward `inner`.
fn arm(cfg: &Cfg, pts: &[V3], r: [f64; 2], inner: V3) -> Vec<Op> {
    let t = Tentacle::new(pts, r[0], r[1].max(cfg.pick(0.34, 0.5)), inner, (cfg.pick(0.05, 0.0), 0.62));
    let mut o = Vec::new();
    let (mut s, end) = (1.6, t.length() - 1.0);
    while s < end {
        let (q, w, up) = t.at_length(s);
        let r = t.radius(s);
        let side = w.cross(up);
        if r > cfg.pick(0.42, 0.7) {
            for k in [-1.0, 1.0] {
                let n = (up + side * (0.62 * k)).unit();
                o.push(add(Ellipsoid(q + n * (0.95 * r), v(0.42 * r, 0.42 * r, 0.26 * r).max(V3::splat(0.2)), crate::geom::basis(n, w)), 0.04));
                if !cfg.fdm && r > 0.6 {
                    o.push(sub(Sphere(q + n * (1.3 * r), 0.24 * r), 0.03));
                }
            }
        }
        s += (1.15 * r).max(0.6);
    }
    o.insert(0, add(t, 0.15));
    o
}

fn tea(cfg: &Cfg) -> Vec<Op> {
    let c = TEA;
    let w = cfg.pick(0.34, 0.5);
    let mut o = vec![
        add(disc(c - UP * w, c + UP * w, 2.0, 2.2, 0.2), 0.06), // saucer
        add(disc(c, c + UP * 2.3, 0.85, 1.4, 0.15), 0.06),
        sub(Ellipsoid(c + UP * 2.5, v(1.02, 1.02, 0.75), crate::geom::M3::ID), 0.05),
        add(Ring(c + v(1.35, 0.2, 1.35), v(-0.15, 1.0, 0.0).unit(), 0.72, cfg.pick(0.32, 0.45)), 0.05),
    ];
    // steam, which bends the wrong way
    o.push(add(curve(&[c + UP * 1.6, c + v(0.3, 0.1, 3.4), c + v(-0.5, 0.0, 4.8), c + v(0.2, -0.2, 6.2)], &[0.5, cfg.tip(0.42), cfg.pick(0.38, 0.5), cfg.pick(0.32, 0.5)]), 0.1));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut ops = vec![floor(DIAM, |x, y| 0.45 + courses(x + 0.3 * y, y - 0.3 * x, 3.1, 4.0))];
    // the floor is cracked, and something looks for the way up
    let crack = [at(-10.6, -4.0, 0.7), at(-7.2, -6.2, 0.6), at(-5.0, -7.0, 0.55), at(-2.0, -9.6, 0.6), at(-0.6, -11.2, 0.7)];
    ops.push(sub(curve(&crack, &[0.2, 0.7, 0.95, 0.6, 0.2]), 0.1));
    ops.extend(arm(cfg, &[at(-5.2, -7.0, -0.2), at(-5.9, -7.3, 2.2), at(-7.2, -6.6, 3.8), at(-6.9, -5.6, 5.0)], [0.85, 0.35], at(-4.0, -4.0, 6.0)));
    ops.extend(arm(cfg, &[at(-3.4, -8.3, -0.2), at(-3.1, -8.8, 1.6), at(-3.7, -9.2, 2.9), at(-4.5, -8.7, 3.2)], [0.65, 0.32], at(-5.0, -8.0, 1.0)));
    ops.extend(arm(cfg, &[at(-7.6, -5.9, -0.2), at(-8.5, -5.6, 1.4), at(-9.2, -4.6, 2.0), at(-8.9, -3.7, 2.8)], [0.6, 0.32], at(-8.0, -3.0, 0.5)));

    ops.extend(pose::torso(&j, 0.1, 1.0));
    let g = robe(&j, H + 0.5, -6.0, [5.2, 4.8], 8.0);
    ops.push(hem(cfg, &g));
    ops.extend(belt(cfg, &g, -20.0, 6.0));
    // closed eyes stitched along the hem, one of them not quite closed
    for (i, a) in [-62.0, -36.0, 8.0, 34.0, 62.0].into_iter().enumerate() {
        let (p, n) = g.on(a, -9.4, 0.1);
        let side = UP.cross(n).unit();
        let w = cfg.pick(0.26, 0.4);
        if i == 3 {
            ops.push(add(Ellipsoid(p, v(1.05, 0.72, 0.5), crate::geom::M3([side, UP, side.cross(UP)])), 0.05));
            ops.push(sub(Sphere(p + n * 0.55, 0.3), 0.04));
        } else {
            ops.push(add(curve(&[p - side * 1.1 + UP * 0.25, p - UP * 0.35, p + side * 1.1 + UP * 0.25], &[w]), 0.05));
        }
    }
    ops.push(add(g, 0.3));
    for s in [-1.0, 1.0] {
        ops.push(add(Cone(j.knee[s], j.ankle[s], 0.95, 0.75), 0.2));
        ops.extend(shoe(j.ankle[s], j.toe[s], S));
    }
    ops.extend(sleeve(cfg, &j, 1.0, 0.66));
    // the right sleeve holds no hand: the bare arm in it ends in the first tentacle
    ops.extend(sleeve(cfg, &j, -1.0, 0.86));
    let (e, w) = (j.elbow[-1.0], j.hand[-1.0]);
    let d = (w - e).unit();
    ops.extend(arm(cfg, &[e + d * 2.0, w, at(-9.0, -5.6, 19.4), at(-10.4, -2.8, 24.0), at(-8.6, 0.0, 28.6), at(-6.6, -1.6, 32.0), at(-7.8, -3.6, 33.4), at(-8.8, -2.6, 32.4)], [1.25, 0.4], at(-3.0, -3.0, 26.0)));
    let tip = TEA - UP * 0.5;
    ops.extend(arm(cfg, &[e + d * 2.4, w - UP * 0.4, at(-5.4, -7.6, 14.8), at(-2.2, -9.0, 14.4), tip + v(0.2, 0.2, -1.2), tip], [1.15, 0.62], at(-2.0, -7.0, 22.0)));
    // the smallest tip, stuck out
    ops.push(add(curve(&[tip + v(0.1, 0.1, -1.4), tip + v(1.7, -0.5, -1.2), tip + v(3.0, -0.6, 0.0), tip + v(3.4, -0.5, 1.6)], &[0.6, 0.5, cfg.pick(0.4, 0.5), cfg.pick(0.32, 0.5)]), 0.15));
    ops.extend(tea(cfg));

    let (hood, det) = hood_ops(cfg, &j);
    ops.extend(hood);
    ops.extend(det);
    let l = Local(j.head, j.rh, j.hs * 0.97);
    ops.extend(face(cfg, &l, Mouth::Purse, (0.12, 0.12), (0.35, 0.32), 0.7));
    // the third eye is wide awake
    let q = [0.0, -1.62, 1.0];
    ops.push(add(l.ell(q, [0.82, 0.62, 0.62]), 0.12));
    ops.extend(eye(cfg, &l, [0.0, -1.95, 1.0], 0.47, [-0.3, -1.0, -0.2], [0.2, 0.75]));
    if !cfg.fdm {
        for (h, r) in [(0.5, 0.14), (-0.46, 0.12)] {
            ops.push(add(l.tube(&[[-0.72, -1.95, 1.0], [-0.3, -2.3, 1.0 + h], [0.3, -2.3, 1.0 + h], [0.72, -1.95, 1.0]], &[r]), 0.03));
        }
    }
    // two fingers at the temple
    let f = (j.on_head(v(1.9, -0.9, 0.6)) - j.hand[1.0]).unit();
    let palm = rot(0.0, 0.0, 0.0) * v(-0.6, 0.5, 0.2);
    ops.extend(open_hand(cfg, j.hand[1.0], f, palm, 0.95, 0.2, 0.25, true));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &ops)?, &[("top", j.crown[2] - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], ARM), (j.hand[1.0], TEMPLE), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }
}

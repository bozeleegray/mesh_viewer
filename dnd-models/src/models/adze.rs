//! Adze (#174), Medium, 25 mm base: the vampire of the Ewe in Togo and Ghana. It flies as a firefly, slips through a keyhole and sucks the blood of
//! sleepers; when it is caught it turns into a human. This one is half through the keyhole and half through the change, a finger on its lips.
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::folk::{at, curve, face, Local, Mouth, H};
use crate::kits::human::bare_foot_ops;
use crate::kits::legends::{floor, soil};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::noise::Noise3;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Func, Op, Ring, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Front of the door, and the middle of its keyhole.
const DOOR: f64 = 5.2;
const HOLE: V3 = v(4.4, DOOR, 14.0 + H);

fn joints() -> Joints {
    Pose {
        pelvis: at(-0.8, -1.4, 15.2),
        pelvis_rot: v(10.0, 0.0, -8.0),
        chest_rot: v(12.0, 4.0, 6.0),
        head_rot: v(-14.0, 8.0, 10.0),
        ankle: Sides(at(-3.0, -2.2, 2.2), at(2.6, 0.2, 4.6)),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        knee_pole: Sides(v(-0.2, -1.0, 0.1), v(0.5, -1.0, 0.2)),
        hand: Sides(at(-2.0, -8.4, 23.6), at(7.4, -5.4, 21.4)),
        elbow_pole: Sides(v(-1.0, -0.2, -0.8), v(1.0, 0.3, -0.7)),
        ..Pose::default()
    }
    .solve()
}

/// Plank door in its frame, with carved lozenges, a lock plate and a keyhole through which something is still coming.
fn door(cfg: &Cfg) -> Vec<Op> {
    let grain = Noise3::new(0.9, 1891);
    let a = cfg.pick(0.09, 0.05);
    let planks = move |p: V3| {
        let z = p[2] - 3.2;
        let u = (p[0] + 7.0) / 2.8;
        let gap = (u - u.round()).abs() * 2.8;
        let front = DOOR - p[1] + 0.3 * (1.0 - (gap / 0.3).min(1.0)) + a * grain.at(v(2.0 * p[0], p[1], 0.25 * p[2]));
        front.max(p[1] - DOOR - 1.8).max(p[0].abs() - 7.0).max(z - 31.0)
    };
    let mut o = vec![floor(DIAM, soil(cfg, 1892)), add(Func(planks, at(-7.2, DOOR - 0.4, -0.8), at(7.2, DOOR + 2.0, 31.4)), 0.05)];
    for s in [-1.0, 1.0] {
        o.push(add(Cuboid(at(7.7 * s, DOOR + 0.7, 15.6), v(1.0, 1.5, 16.4), 0.2, M3::ID), 0.06));
    }
    o.push(add(Cuboid(at(0.0, DOOR + 0.7, 32.2), v(9.2, 1.7, 1.2), 0.25, M3::ID), 0.06));
    o.push(add(Cuboid(at(0.0, DOOR - 0.3, 0.6), v(8.8, 2.4, 0.7), 0.2, M3::ID), 0.06)); // threshold
    for z in [5.4, 26.4] {
        o.push(add(Cuboid(at(0.0, DOOR - 0.1, z), v(6.7, 0.5, 1.1), 0.12, M3::ID), 0.05));
        for x in linspace(-5.4, 5.4, 5) {
            o.push(add(Cuboid(at(x, DOOR - 0.6, z), v(0.62, 0.34, 0.62), 0.08, rot(0.0, 45.0, 0.0)), 0.03));
        }
    }
    // lock
    o.push(add(union![0.3; Cuboid(HOLE + UP * -0.6, v(2.0, 0.5, 3.4), 0.4, M3::ID), Sphere(HOLE + v(0.0, 0.9, 0.4), 2.2)], 0.05));
    o.push(sub(sculpt::disc(HOLE + v(0.0, -1.6, 0.5), HOLE + v(0.0, 0.7, 0.5), 1.15, 1.15, 0.05), 0.05));
    o.push(sub(Cuboid(HOLE + v(0.0, -0.4, -1.3), v(0.55, 1.1, 1.5), 0.1, M3::ID), 0.05));
    // a lamp that has gone out, sandals of the one who sleeps
    let l = Local(at(6.4, -5.6, 0.7), rot(0.0, 0.0, 30.0), 1.0);
    o.push(add(l.ell([0.0, 0.0, 0.4], [1.7, 1.5, 0.95]), 0.15));
    o.push(add(l.cone([0.0, -1.0, 0.6], [0.0, -2.4, 0.9], 0.62, 0.5), 0.15));
    o.push(sub(l.ell([0.0, 0.1, 1.35], [0.85, 0.75, 0.5]), 0.08));
    for (x, y, a) in [(-8.0, -3.6, 24.0), (-6.4, -6.4, -10.0)] {
        let l = Local(at(x, y, 0.75), rot(0.0, 0.0, a), 1.0);
        o.push(add(l.ell([0.0, 0.0, 0.0], [0.95, 2.1, 0.42]), 0.08));
        o.push(add(l.tube(&[[-0.85, 0.1, 0.1], [0.0, -0.9, 0.75], [0.85, 0.1, 0.1]], &[cfg.pick(0.26, 0.42)]), 0.08));
    }
    o
}

/// Human in front; behind: the ringed, glowing abdomen of a firefly that thins into the keyhole, wing cases and wings.
fn body(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 0.0, 0.9);
    for s in [-1.0, 1.0] {
        o.extend(pose::arm(j, s, 0.9, true));
        o.extend(pose::leg(j, s, 0.9));
    }
    let (b, d) = bare_foot_ops(cfg, j.ankle[-1.0], j.toe[-1.0], 3.2 + 0.4, 1.0, 0.1);
    o.extend(b);
    o.extend(d);
    // the left foot is on its toes on the threshold
    let (a, t) = (j.ankle[1.0], at(3.4, -2.0, 1.5));
    o.push(add(curve(&[a, a.lerp(t, 0.6) + v(0.0, 0.3, 0.1), t], &[0.78, 0.85, 0.7]), 0.2));
    for k in linspace(-0.75, 0.75, 4) {
        o.push(add(Cone(t + v(k, 0.0, -0.1), t + v(1.2 * k, -1.0, -0.35), cfg.tip(0.4), cfg.tip(0.36)), 0.1));
    }
    o.push(add(Cone(t, t - UP * 1.6, 0.9, 1.1), 0.1)); // step under it
    // abdomen: from the small of the back down and into the lock
    let root = j.pelvis + j.rp * v(0.4, 1.2, 1.6);
    let line = [root, root + v(1.4, 2.2, -1.6), at(3.4, 3.2, 12.0), HOLE + v(0.0, -1.0, 0.2), HOLE + v(0.0, 0.9, 0.5)];
    let radii = [1.7, 2.3, 1.7, 1.0, 0.85];
    o.push(add(curve(&line, &radii), 0.5));
    let p = crate::kits::folk::spline(&line, 6);
    for i in (4..p.len() - 5).step_by(2) {
        let u = i as f64 / (p.len() - 1) as f64 * 4.0;
        let k = u as usize;
        let r = radii[k] + (radii[k + 1] - radii[k]) * (u - k as f64);
        o.push(add(Ring(p[i], (p[i + 1] - p[i - 1]).unit(), r - 0.05, cfg.pick(0.28, 0.4)), 0.1));
    }
    // wing cases lifted, wings between them
    let c = j.chest + j.rc * v(0.0, 1.7, 1.6);
    let t = cfg.pick(0.34, 0.5);
    for s in [-1.0, 1.0] {
        let (h, q) = (c + v(1.2 * s, 0.0, 0.0), rot(0.0, 40.0 * s, 0.0) * rot(-22.0, 0.0, 0.0));
        o.push(add(Cone(c, h + q * v(0.0, 0.0, 1.4), 1.0, 0.8), 0.3));
        let q = |deg: f64| rot(0.0, deg * s, 0.0) * rot(-16.0, 0.0, 0.0);
        let case = q(52.0);
        o.push(add(Ellipsoid(h + case * v(0.0, 0.0, 4.6), v(1.75, 0.75, 4.8), case), 0.2));
        o.push(sub(Cone(h + case * v(0.0, -0.8, 1.6), h + case * v(0.0, -0.7, 7.6), 0.18, 0.14), 0.08));
        let wing = q(102.0);
        o.push(add(Ellipsoid(h + wing * v(0.0, 0.2, 4.4), v(1.9, t, 4.7), wing), 0.15));
        for a in [-16.0f64, 0.0, 16.0] {
            let d = v(a.to_radians().sin(), 0.0, a.to_radians().cos());
            o.push(add(Cone(h + wing * v(0.0, -0.1, 0.6), h + wing * (d * 7.6 + v(0.0, -0.1, 0.4)), 0.32, 0.26), 0.08));
        }
    }
    // cloth round the hips
    let l = Local(j.pelvis, j.rp, 1.0);
    let folds = |x: f64| 0.35 * (4.0 * x).sin();
    o.push(add(l.ell([0.0, 0.0, 0.9], [3.15, 2.35, 0.75]), 0.1));
    for x in linspace(-2.4, 2.4, 7) {
        o.push(add(l.tube(&[[x, -1.9 + 0.2 * x * x, 0.8], [1.08 * x, -2.5 + 0.24 * x * x + folds(x), -1.8], [1.12 * x, -2.4 + 0.24 * x * x - folds(x), -4.4]], &[0.55, 0.72, 0.66]), 0.35));
    }
    o.push(add(l.ell([1.6, -2.3, 0.8], [0.8, 0.55, 0.65]), 0.1));
    // right hand: finger to the lips; left hand: feels its way, fingers spread
    let (h, lip) = (j.hand[-1.0], j.on_head(v(0.0, -2.5, -1.4)));
    o.push(add(Cone(j.wrist[-1.0], h, 0.62, 0.66), 0.2));
    o.push(add(Ellipsoid(h, v(0.75, 0.7, 0.85), M3::ID), 0.2));
    o.push(add(curve(&[h + v(0.1, 0.1, 0.3), h.lerp(lip, 0.6) + v(0.0, -0.35, 0.1), lip + v(0.0, 0.0, 0.5)], &[0.42, 0.38, 0.34].map(|r| cfg.tip(r))), 0.1));
    for k in 0..3 {
        let q = h + v(-0.3 + 0.12 * k as f64, -0.6, 0.35 - 0.5 * k as f64);
        o.push(add(curve(&[h + v(-0.5, 0.0, 0.3 - 0.5 * k as f64), q, h + v(0.45, -0.25, 0.3 - 0.5 * k as f64)], &[0.36]), 0.08));
    }
    crate::kits::claws::slim_hand(cfg, &mut o, j.wrist[1.0], v(0.35, -0.9, 0.25), v(0.0, -0.3, -1.0), v(-1.0, 0.0, 0.2), 10.0, 14.0, 1.0);
    o
}

/// The face is human already, the eyes and the antennae are not.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = face(cfg, &l, Mouth::Purse, (0.1, 0.0), (0.25, 0.5), 0.4);
    o.push(add(l.ell([0.0, 0.45, 0.75], [1.98, 2.0, 1.95]), 0.1)); // cropped hair
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.0, -1.62, 0.2], [0.78, 0.62, 0.72]), 0.05));
        if !cfg.fdm {
            // facets
            for (a, b) in [(-0.35, 0.25), (0.05, 0.35), (0.4, 0.2), (-0.2, -0.15), (0.2, -0.1), (0.0, -0.45)] {
                o.push(sub(l.sphere([s * 1.0 + a, -2.28 + 0.5 * (a * a + b * b), 0.2 + b], 0.12), 0.03));
            }
        }
        let e = [[s * 0.6, -1.0, 2.3], [s * 1.1, -2.0, 4.0], [s * 2.4, -2.2, 5.2], [s * 3.6, -1.6, 5.3]];
        o.push(add(l.tube(&e, &[cfg.r_haft(0.36) / l.s]), 0.12));
        o.push(add(l.sphere(e[3], 0.55), 0.08));
        for t in [1, 2] {
            o.push(add(l.sphere(e[t], 0.42), 0.05));
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut ops = door(cfg);
    ops.extend(body(cfg, &j));
    ops.extend(head(cfg, &j));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &ops)?, &[("top", j.crown[2] - 3.2)])
}

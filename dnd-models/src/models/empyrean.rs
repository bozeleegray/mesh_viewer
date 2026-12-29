//! Empyrean (#1054), Huge, 50 mm base: heir to a god, and to the paperwork. He leans on his sacred hammer in the temple of his parent and reads
//! a petition. It is long: it falls from his hand to the floor and runs on to the priest, who is still writing.
use crate::geom::{basis, rot, v, M3, UP, V3};
use crate::kits::animal_lord::{band, body, glory};
use crate::kits::common::Blade;
use crate::kits::folk::{curve, face, grip, shoe, Gown, Local, Mouth};
use crate::kits::legends::{floor, on, person, TOP, WIDE};
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::sculpt;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

/// Size of the empyrean, and of the priest.
const S: f64 = 1.6;
const SMALL: f64 = 0.52;
const FEET: [V3; 2] = [on(-4.6, 2.4, 2.45), on(5.0, -1.6, 2.45)];
const HAFT: V3 = on(-10.6, -6.0, 26.0);
const ROLL: V3 = on(8.8, -9.2, 32.6);
/// Plane of the hanging part of the petition.
const SHEET: f64 = -10.2;

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: on(-0.4, 1.4, 24.4),
        pelvis_rot: v(-2.0, 3.0, 4.0),
        chest_rot: v(6.0, -5.0, 4.0),
        head_rot: v(14.0, 0.0, 22.0),
        head_scale: 1.08,
        ankle: Sides(FEET[0], FEET[1]),
        hand: Sides(HAFT, ROLL),
        elbow_pole: Sides(v(-1.0, 0.7, -0.2), v(1.0, 0.1, -0.8)),
        toe: Sides(v(-0.4, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        ..Pose::default()
    }
    .solve()
}

/// Paving of the temple, a drum and a splinter of a fallen column.
fn temple(cfg: &Cfg) -> Vec<Op> {
    let n = Noise3::new(1.1, 3201);
    let slabs = move |x: f64, y: f64| {
        let row = (y / 7.0).floor();
        let u = x / 9.0 + 0.5 * row;
        let d = |a: f64| 0.5 - ((a).rem_euclid(1.0) - 0.5).abs();
        let gap = (d(u) * 9.0).min(d(y / 7.0) * 7.0);
        0.1 + 0.4 * (gap / 0.4).min(1.0) + 0.05 * n.at(v(x, y, 0.0))
    };
    let mut o = vec![floor(WIDE, slabs)];
    let (a, b) = (on(8.0, 14.5, 3.3), on(17.0, 9.5, 3.3));
    let d = (b - a).unit();
    o.push(add(sculpt::disc(a, b, 3.5, 3.5, 0.3), 0.1));
    let m = basis(d, UP);
    for i in 0..14 {
        // flutes
        let (s, k) = f64::to_radians(360.0 * f64::from(i) / 14.0).sin_cos();
        let q = m * v(3.75 * s, 3.75 * k, 0.0);
        o.push(sub(Cone(a + q - d, b + q + d, 0.62, 0.62), 0.1));
    }
    o.push(add(Cuboid(on(-13.0, 12.5, 1.2), v(3.4, 2.4, 1.5), 0.3, rot(8.0, -10.0, 28.0)), 0.1));
    if !cfg.fdm {
        // cracks where the hammer was set down
        for a in [150.0, 205.0, 262.0, 310.0f64] {
            let (s, k) = a.to_radians().sin_cos();
            let p = |r: f64, t: f64| on(HAFT[0] + r * k - t * s, HAFT[1] + r * s + t * k, 0.55);
            o.push(sub(curve(&[p(3.0, 0.0), p(4.6, 0.6), p(6.2, -0.3), p(7.6, 0.4)], &[0.35, 0.28, 0.16]), 0.05));
        }
    }
    o
}

/// Bare breast and arms; a skirt to the shins, a fold of cloth over the left shoulder, sandals, arm rings.
fn dress(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = body(j, 1.06);
    let c = Local(j.chest, j.rc, S);
    let p = Local(j.pelvis, j.rp, S);
    let k = cfg.pick(1.0, 1.15);
    for s in [-1.0, 1.0] {
        o.push(add(Cone(j.wrist[s], j.hand[s], 0.66 * S, 0.7 * S), 0.2));
        o.push(band(cfg, j.sh[s], j.elbow[s], 0.62, 1.12 * S));
        o.push(band(cfg, j.sh[s], j.elbow[s], 0.72, 1.08 * S));
        let (e, w) = (j.elbow[s], j.wrist[s]);
        o.push(add(Cone(e.lerp(w, 0.5), e.lerp(w, 0.95), 0.98 * S, 0.84 * S), 0.08));
        for t in [0.5, 0.94] {
            o.push(band(cfg, e, w, t, (1.04 - 0.2 * t) * S));
        }
        o.extend(shoe(j.ankle[s], j.toe[s], S));
        for (t, tilt) in [(0.06, 0.5), (0.18, -0.4), (0.3, 0.4)] {
            let (a, b) = (j.ankle[s], j.knee[s]);
            o.push(add(Ring(a.lerp(b, t), ((b - a).unit() + v(0.0, tilt, 0.0)).unit(), (0.86 + 0.35 * t) * S, 0.36 * k), 0.06));
        }
    }
    let g = Gown {
        rows: vec![[-11.2, 5.2, 4.0, 0.2, 0.0], [-6.0, 4.4, 3.4, 0.1, 0.0], [0.0, 3.45, 2.6, 0.0, 0.0], [2.8, 2.85, 2.1, 0.0, 0.0]],
        folds: |a: f64, z: f64| 0.3 * ((1.5 - z) / 9.0).clamp(0.0, 1.0) * (9.0 * a + 0.12 * z).cos() + 0.1 * (4.0 * a - 0.4 * z).sin() * ((1.0 - z) / 8.0).clamp(0.0, 1.0),
        frame: p,
    };
    // border at the hem, broad belt with a sun
    o.push(add(g.band(-180.0, 180.0, -10.6, 0.05, 0.6 * k), 0.15));
    for z in [1.5, 2.4] {
        o.push(add(g.band(-180.0, 180.0, z, 0.2, 0.75), 0.1));
    }
    let (q, out) = g.on(0.0, 1.95, 0.75);
    o.push(add(sculpt::disc(q - out * 0.6, q + out * 0.6, 1.5, 1.4, 0.2), 0.08));
    let sun = basis(out, UP);
    for i in 0..10 {
        let (s, k) = f64::to_radians(36.0 * f64::from(i)).sin_cos();
        let d = sun * v(s, k, 0.0);
        o.push(add(Cone(q + d * 1.2 + out * 0.2, q + d * 2.3 + out * 0.1, 0.42, cfg.pick(0.27, 0.45)), 0.05));
    }
    o.push(add(g, 0.4));
    // the cloth from the right hip over the left shoulder and down the back, in five folds
    for i in 0..5 {
        let u = f64::from(i) - 2.0;
        let line = [
            p.p(-2.6 + 0.2 * u, -1.5, 1.6 + 0.35 * u),
            c.p(-1.2 + 0.45 * u, -2.35, -1.6 - 0.1 * u),
            c.p(1.2 + 0.5 * u, -2.35, 1.1 - 0.35 * u),
            c.p(2.75 + 0.42 * u, -0.6, 3.75 - 0.18 * u * u.abs().max(1.0)),
            c.p(2.5 + 0.55 * u, 2.0, 2.3),
            c.p(1.9 + 0.7 * u, 2.7, -3.0),
            p.p(1.5 + 0.85 * u, 3.4, -4.0),
            p.p(1.4 + 0.95 * u, 4.0, -9.0 - 0.4 * u.abs()),
        ];
        o.push(add(curve(&line, &[0.75, 0.8, 0.85, 0.9, 0.95, 1.05, 1.1, 0.75]), 0.35));
    }
    o.push(add(c.ell([2.9, -1.5, 2.5], [0.75, 0.6, 0.75]), 0.1)); // brooch
    o
}

/// Even features, curls under a wreath, the rays behind them. He frowns a little: it is the ninth paragraph.
fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let mut o = face(cfg, &l, Mouth::Shut, (0.05, -0.12), (0.3, 0.34), 0.0);
    o.push(add(l.ell([0.0, 0.5, 0.65], [2.05, 2.05, 2.0]), 0.12));
    let mut rng = Rng::new(3202);
    let n = cfg.choose(64, 34);
    for i in 0..n {
        // curls: rings on the skull
        let z = 1.0 - 1.35 * (i as f64 + 0.5) / n as f64;
        let a = 2.39996 * i as f64;
        let d = v((1.0 - z * z).sqrt() * a.cos(), (1.0 - z * z).sqrt() * a.sin(), z);
        let q = [2.05 * d[0], 0.5 + 2.05 * d[1], 0.65 + 2.0 * d[2]];
        // not on the face, nor under the wreath
        if q[1] < -0.9 && q[2] < 1.35 || (q[2] - 1.3).abs() < 0.32 {
            continue;
        }
        let r = rng.uniform(0.34, 0.44) * cfg.pick(1.0, 1.3);
        o.push(add(Ring(l.at(V3(q)), (l.r * d + rng.normal3(0.0, 0.2)).unit(), r * S, cfg.pick(0.34, 0.5)), 0.08));
    }
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 0.25, -1.93, 0.6], [s * 0.8, -1.88, 0.82], [s * 1.35, -1.48, 0.62]], &[0.3, 0.36, 0.24]), 0.1));
        // wreath: a twig, and leaves in pairs toward the brow
        let twig: Vec<[f64; 3]> = (0..=12).map(|i| { let a = f64::to_radians(15.0 * f64::from(i)); [s * 1.95 * a.sin(), 0.45 - 2.0 * a.cos(), 1.35 - 0.1 * a] }).collect();
        o.push(add(l.tube(&twig, &[0.55]), 0.06));
        for i in 0..6 {
            let a = f64::to_radians(20.0 + 24.0 * f64::from(i));
            let at = |a: f64, up: f64| [s * 2.05 * a.sin(), 0.45 - 2.1 * a.cos(), 1.35 - 0.1 * a + up];
            let (b, e) = (l.at(V3(at(a, 0.0))), l.at(V3(at(a - 0.3, 0.35))));
            let out = (b - l.p(0.0, 0.35, 1.0)).unit();
            let m = basis(e - b, out);
            o.push(add(Ellipsoid(b.lerp(e, 0.5) + out * 0.1, v(0.55, cfg.pick(0.34, 0.5), 1.15), m), 0.06));
        }
    }
    o.extend(glory(cfg, &l, [0.0, 1.9, 0.7], [1.0, 3.7, 5.4], 18, [-140.0, 140.0]));
    o
}

/// The sacred weapon, head down on the paving: a hammer with a sun on either cheek.
fn hammer(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[-1.0];
    let c = h.with_z(TOP + 3.3);
    let turn = rot(0.0, 0.0, 24.0);
    let l = Local(c, turn, 1.0);
    let r = 0.85;
    let mut o = vec![add(Cone(c, h + UP * 2.4, r, r), 0.1), add(Sphere(h + UP * 3.0, 1.45), 0.1)];
    o.push(add(l.cuboid([0.0, 0.0, 0.0], [4.6, 2.5, 2.6], 0.5), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(l.cuboid([4.3 * s, 0.0, 0.0], [0.8, 2.95, 3.0], 0.35), 0.1));
        o.push(add(l.cuboid([2.0 * s, 0.0, 0.0], [0.35, 2.75, 2.8], 0.15), 0.06));
        // sun on the cheek
        o.push(add(l.ell([0.0, 2.45 * s, 0.0], [1.0, 0.55, 1.0]), 0.06));
        for i in 0..8 {
            let (a, b) = f64::to_radians(45.0 * f64::from(i)).sin_cos();
            o.push(add(l.cone([0.8 * a, 2.5 * s, 0.8 * b], [1.5 * a, 2.5 * s, 1.95 * b], 0.36, cfg.pick(0.26, 0.42)), 0.05));
        }
    }
    o.push(add(l.cone([0.0, 0.0, 2.2], [0.0, 0.0, 4.6], 1.6, 1.0), 0.15));
    for z in [7.0, 9.5, h[2] - c[2] - 3.4, h[2] - c[2] + 2.1] {
        o.push(add(Ring(c + UP * z, UP, r, cfg.pick(0.34, 0.45)), 0.06));
    }
    for i in 0..9 {
        o.push(add(Ring(h + UP * (-2.8 + 0.6 * f64::from(i)), UP, r, 0.24), 0.05)); // cord on the grip
    }
    o.extend(grip(cfg, h, UP, v(-1.0, -0.35, 0.0), r, S, 1.0));
    o
}

/// The petition: rod and roll in his hand, the hanging sheet, the part on the floor, all of it written on.
fn petition(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[1.0];
    let r = 0.62;
    let mut o = vec![add(Cone(h - v(2.6, 0.0, 0.0), h + v(2.6, 0.0, 0.0), r, r), 0.05)];
    for s in [-1.0, 1.0] {
        o.push(add(Sphere(h + v(2.8 * s, 0.0, 0.0), 0.95), 0.08));
        // what he has read is rolled up on either side of his fist
        o.push(add(Cone(h + v(1.35 * s, -0.3, 0.0), h + v(2.3 * s, -0.3, 0.0), 1.05, 1.05), 0.06));
    }
    o.extend(grip(cfg, h, v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.35), r, S * 0.92, -1.0));
    let t = cfg.pick(0.8, 1.1);
    let q = |x: f64, z: f64| v(h[0] + x, SHEET, z + TOP);
    let z1 = h[2] - TOP - 0.2;
    let sway = [q(0.0, z1), q(0.3, 0.75 * z1), q(-0.5, 0.5 * z1), q(-0.9, 0.25 * z1), q(-0.4, 0.4)];
    o.push(add(Blade::new(&sway, &[2.0; 5], t, v(0.0, 1.0, 0.0)), 0.05));
    let g = |x: f64, y: f64| on(x, y, 0.85);
    let path = [g(h[0] - 0.4, SHEET + 0.2), g(h[0] - 0.6, SHEET - 3.0), g(6.2, -15.6), g(3.2, -16.9), g(0.4, -17.1)];
    o.push(add(Blade::new(&path, &[2.0, 2.0, 1.9, 1.8, 1.8], t + 0.3, UP), 0.1));
    if !cfg.fdm {
        for i in 0..22 {
            let z = 3.0 + 1.2 * f64::from(i);
            let x = -0.95 + 1.15 * sculpt::step(4.0, 26.0, z);
            let w = 1.45 - 0.5 * (2.3 * f64::from(i)).sin().powi(2);
            for f in [-0.5, 0.5] {
                o.push(sub(Cone(q(x - w, z) + v(0.0, f * t, 0.0), q(x + w, z) + v(0.0, f * t, 0.0), 0.17, 0.17), 0.03));
            }
        }
        for i in 0..6 {
            let (x, z) = (2.0 + 0.85 * f64::from(i), 0.85 + 0.5 * (t + 0.3));
            let y = -17.0 + 0.16 * (x - 2.0).max(0.0).powi(2) * 0.4;
            o.push(sub(Cone(on(x, y - 1.2, z), on(x, y + 1.2, z), 0.15, 0.15), 0.03));
        }
    }
    o
}

/// The priest on his knees, quill in hand, four more rolls on his back.
fn priest_pose() -> Pose {
    Pose {
        scale: SMALL,
        pelvis: on(-3.2, -17.0, 4.4),
        pelvis_rot: v(24.0, 0.0, 90.0),
        chest_rot: v(24.0, 0.0, 0.0),
        head_rot: v(-6.0, 0.0, 0.0),
        head_scale: 1.25,
        arm_mul: 1.15,
        ankle: Sides(on(-6.0, -18.0, 1.1), on(-6.0, -16.0, 1.1)),
        knee_pole: Sides(v(1.0, -0.1, -0.7), v(1.0, 0.1, -0.7)),
        hand: Sides(on(0.6, -18.1, 2.4), on(0.7, -15.9, 1.9)),
        elbow_pole: Sides(v(0.0, -1.0, 0.2), v(0.0, 1.0, 0.2)),
        toe: Sides(v(-1.0, 0.0, 0.0), v(-1.0, 0.0, 0.0)),
        ..Pose::default()
    }
}

fn priest(cfg: &Cfg) -> Vec<Op> {
    let (j, mut o) = person(cfg, &priest_pose(), Mouth::Purse, (0.0, -0.15), true);
    let c = Local(j.chest, j.rc, SMALL);
    let l = Local(j.head, j.rh, j.hs);
    // the robe on the floor round his knees
    o.push(add(Ellipsoid(on(-3.6, -17.0, 1.6), v(3.0, 2.0, 1.7), M3::ID), 0.6));
    // hair in a ring round a bald crown
    for i in 0..cfg.choose(13, 9) {
        let a = f64::to_radians(-125.0 + 250.0 * i as f64 / (cfg.choose(13, 9) - 1) as f64);
        o.push(add(l.sphere([1.85 * a.sin(), 0.2 + 1.95 * a.cos(), 0.55], cfg.pick(0.55, 0.75)), 0.05));
    }
    for (x, z, len) in [(-1.5, -0.8, 5.2), (0.0, 0.0, 6.0), (1.5, -0.6, 5.4), (0.4, 1.7, 5.0)] {
        let y = 3.0 + if z > 1.0 { 1.3 } else { 0.0 };
        o.push(add(c.disc([x, y, z - 0.5 * len], [x + 0.2, y, z + 0.5 * len], 0.95, 0.95, 0.1), 0.05));
        if !cfg.fdm {
            o.push(sub(c.sphere([x + 0.2, y, z + 0.5 * len + 0.1], 0.42), 0.04));
        }
    }
    o.push(add(c.tube(&[[-2.2, 2.6, 0.2], [0.0, 3.9, 0.4], [2.3, 2.6, 0.2]], &[cfg.pick(0.32, 0.48)]), 0.05));
    // quill, longer than the arm that holds it
    let h = j.hand[-1.0];
    let d = v(-0.25, -0.35, 1.0).unit();
    o.push(add(Cone(h - d * 1.5, h + d * 2.4, cfg.r_feature(0.27), cfg.r_feature(0.3)), 0.05));
    o.push(add(Blade::new(&[h + d * 1.2, h + d * 3.0, h + d * 5.4], &[0.3, 0.75, 0.3], cfg.pick(0.55, 0.9), v(1.0, 0.0, 0.25)), 0.08));
    // inkwell
    let k = on(2.0, -19.9, 0.2);
    o.push(add(sculpt::disc(k, k + UP * 1.5, 0.95, 0.75, 0.15), 0.08));
    o.push(sub(Sphere(k + UP * 1.7, 0.5), 0.05));
    o
}

fn parts(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut ops = temple(cfg);
    ops.extend(dress(cfg, j));
    ops.extend(head(cfg, j));
    ops.extend(hammer(cfg, j));
    ops.extend(petition(cfg, j));
    ops.extend(priest(cfg));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    figure(sculpt::finish(cfg, WIDE, 0.14, 0.0, &parts(cfg, &j))?, &[("top", j.crown[2] - TOP)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::gith;

    #[test]
    fn limbs_reach() {
        let j = joints();
        let p = priest_pose();
        let q = p.solve();
        for (a, b) in [(j.hand[-1.0], HAFT), (j.hand[1.0], ROLL), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
        for s in [-1.0, 1.0] {
            assert!((q.hand[s] - p.hand[s]).len() < 0.05 && (q.ankle[s] - p.ankle[s]).len() < 0.05, "priest {s}: {:?} {:?}", q.hand[s], q.ankle[s]);
        }
    }

    #[test]
    fn one_piece() {
        gith::assert_whole(WIDE, |cfg| parts(cfg, &joints()));
    }
}

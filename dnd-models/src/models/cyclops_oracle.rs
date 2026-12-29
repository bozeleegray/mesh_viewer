//! Cyclops Oracle (#1053), Huge, on the 50 mm Large base: one eye that sees what was and what will be, and a die to prove it. Whichever way
//! the oracle turns it, it shows a one. The petitioner has seen it too: hat, pack and stick lie where they fell, the footprints lead away.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::animal_lord::glory;
use crate::kits::folk::{boulder, curve, lock, Gown, Local};
use crate::kits::legends::{blades, eye, floor, hat, on, soil, toes, TOP, WIDE};
use crate::kits::person::open_hand;
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::kits::prims::{Inter, Plane};
use crate::kits::sculpt::{self, disc, hull};
use crate::kits::ogre;
use crate::sdf::{add, rod, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};

const S: f64 = 1.5;
const FEET: [V3; 2] = [on(-6.0, 1.6, 3.0), on(5.6, -2.6, 3.0)];
const STAFF: V3 = on(-11.0, -8.0, 24.5);
const DIE: V3 = on(9.4, -9.6, 25.0);

fn joints() -> Joints {
    Pose {
        scale: S,
        pelvis: on(0.0, 1.0, 19.4),
        pelvis_rot: v(0.0, 0.0, 6.0),
        chest_rot: v(7.0, 0.0, 6.0),
        head_rot: v(15.0, 0.0, 20.0),
        head_scale: 1.12,
        torso_mul: 1.08,
        leg_mul: 0.86,
        arm_mul: 1.17,
        span_mul: 1.24,
        ankle: Sides(FEET[0], FEET[1]),
        knee_pole: Sides(v(-0.6, -1.0, 0.0), v(0.5, -1.0, 0.0)),
        hand: Sides(STAFF, DIE),
        elbow_pole: Sides(v(-1.0, 0.25, -0.75), v(0.9, 0.3, -0.9)),
        toe: Sides(v(-0.4, -1.0, 0.0), v(0.3, -1.0, 0.0)),
    }
    .solve()
}

/// The top of the base: trodden soil with stones and grass, and the prints of someone in a hurry.
fn ground(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(WIDE, soil(cfg, 5301))];
    for i in 0..5 {
        // from the hat to the edge, farther apart each time
        let t = f64::from(i);
        let p = on(12.4 + 1.6 * t + 0.12 * t * t, -11.4 + 2.9 * t, 0.75);
        let d = v(0.5, 0.87, 0.0);
        let q = p + v(0.87, -0.5, 0.0) * if i % 2 == 0 { 0.9 } else { -0.9 };
        let m = basis(d, UP);
        o.push(sub(Ellipsoid(q, v(0.75, 0.55, 1.25), m), 0.1));
        o.push(sub(Ellipsoid(q - d * 1.35, v(0.6, 0.5, 0.65), m), 0.1));
    }
    for (i, (x, y, r, h, a)) in [(-16.0, 9.0, 4.2, 4.6, 20.0), (-12.0, 15.0, 3.0, 2.6, 70.0), (-19.6, 3.2, 2.2, 1.9, 10.0), (14.0, 14.4, 2.8, 2.2, 40.0)].into_iter().enumerate() {
        o.push(add(boulder(on(x, y, 0.3 * h), v(r, 0.85 * r, 0.8 * h), rot(4.0, -4.0, a), 5302 + i as u64), 0.25));
    }
    for (i, (x, y)) in [(-20.4, -4.6), (-8.0, 19.0), (4.0, 20.4), (18.6, 9.0), (-17.0, -13.6), (-3.0, -20.6)].into_iter().enumerate() {
        o.extend(blades(cfg, on(x, y, 0.3), 5.0, cfg.choose(9, 5), 5310 + i as u64));
    }
    o
}

/// What the petitioner left behind.
fn left_behind(cfg: &Cfg) -> Vec<Op> {
    let mut o = hat(cfg, &Local(on(9.4, -15.6, 1.35), rot(14.0, -10.0, 30.0), 1.0), 3.0);
    // pack with a rolled blanket, on its side
    let l = Local(on(1.4, -18.4, 1.9), rot(0.0, 10.0, 24.0), 1.0);
    o.push(add(l.ell([0.0, 0.0, 0.0], [2.7, 1.9, 1.75]), 0.15));
    o.push(add(l.cone([2.5, -1.3, 0.2], [2.5, 1.5, 0.2], 1.05, 1.05), 0.1));
    o.push(add(l.ell([-0.9, -0.3, 0.9], [1.5, 1.7, 1.1]), 0.15)); // flap
    for x in [-1.3, 0.3] {
        let p: Vec<[f64; 3]> = linspace(-100.0, 100.0, 9).map(|a| { let (s, c) = a.to_radians().sin_cos(); [x, 1.95 * s, 1.95 * c] }).collect();
        o.push(add(l.tube(&p, &[cfg.pick(0.32, 0.46)]), 0.06));
        o.push(add(l.cuboid([x, -1.75, 0.6], [0.5, 0.3, 0.5], 0.1), 0.04));
    }
    // stick
    o.push(add(curve(&[on(-6.6, -19.2, 0.9), on(-3.4, -20.4, 1.0), on(0.4, -21.8, 0.9)], &[0.55, 0.5, 0.45]), 0.12));
    o
}

/// Bare arms and legs, and a robe that leaves the right shoulder free.
fn body(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = pose::torso(j, 1.1, 1.25);
    for s in [-1.0, 1.0] {
        o.extend(pose::arm(j, s, 1.08, true));
        o.extend(pose::leg(j, s, 1.0));
        let (a, f) = (j.ankle[s], j.toe[s].with_z(0.0).unit());
        let ball = (a + f * 3.0).with_z(TOP + 1.35);
        o.push(add(Cone(a, ball, 1.55, 1.4), 0.6));
        o.push(add(Ellipsoid((a - f * 0.9).with_z(TOP + 1.3), v(1.5, 1.6, 1.4), M3::ID), 0.6));
        toes(cfg, &mut o, ball, f, &[-32.0, -14.0, 3.0, 20.0, 36.0], 2.1, 0.72, 0.0);
        // sandal strap
        o.push(add(Ring(a.lerp(ball, 0.55), (ball - a).unit(), 1.55, cfg.pick(0.36, 0.5)), 0.08));
    }
    let l = Local(j.pelvis, rot(0.0, 0.0, 6.0), 1.0);
    let c = l.local(j.chest);
    let z0 = TOP + 3.4 - j.pelvis[2];
    let rows = vec![
        [z0, 10.0, 9.0, 0.0, -0.4],
        [-8.0, 8.6, 7.5, 0.0, -0.3],
        [-1.0, 6.9, 6.0, 0.0, 0.0],
        [3.4, 6.5, 5.6, 0.0, 0.5 * c[1]],
        [c[2], 7.5, 5.6, c[0], c[1]],
        [c[2] + 3.6, 8.2, 4.6, c[0], c[1] - 0.5],
        [c[2] + 6.6, 4.4, 3.4, c[0], c[1] - 0.8],
    ];
    let folds = move |a: f64, z: f64| {
        let low = ((3.0 - z) / (3.0 - z0)).clamp(0.0, 1.0);
        // above the belt the folds run slantwise, up to the left shoulder
        0.75 * low * (9.0 * a + 0.9 * (2.0 * a).sin()).cos() + 0.22 * (1.0 - low) * (3.0 * a + 1.5 * z).cos()
    };
    let g = Gown { rows, folds, frame: l };
    // what lies above a plane from the right armpit to the left side of the neck is bare
    let slope = 0.74;
    let edge = move |x: f64| c[2] + 0.4 + slope * (x + 6.0);
    let cut = Plane(l.p(-6.0, 0.0, c[2] + 0.4), l.dir(-slope, 0.0, 1.0));
    let mut det = vec![];
    let hem: Vec<V3> = (0..=72).map(|i| g.on(5.0 * f64::from(i), z0 + 0.5, 0.0).0).collect();
    det.push(add(curve(&hem, &[cfg.pick(0.55, 0.62)]), 0.1));
    let roll: Vec<V3> = (0..=60)
        .map(|i| {
            let a = 6.0 * f64::from(i);
            let mut z = c[2];
            for _ in 0..12 {
                z = 0.5 * (z + edge(l.local(g.on(a, z, 0.0).0)[0]).min(c[2] + 6.4));
            }
            g.on(a, z, -0.1).0
        })
        .collect();
    det.push(add(curve(&roll, &[cfg.pick(0.62, 0.7)]), 0.15));
    // band with waves above the hem
    let z = z0 + 2.6;
    for k in [0.0, 1.0] {
        let p: Vec<V3> = (0..=180).map(|i| { let a = 2.0 * f64::from(i); g.on(a, z + 0.7 * (24.0 * a.to_radians() + 3.14 * k).sin(), 0.02).0 }).collect();
        if k == 0.0 || !cfg.fdm {
            det.push(add(curve(&p, &[cfg.pick(0.3, 0.5)]), 0.06));
        }
    }
    // broad belt, its ends tied in front
    for dz in [2.2, 3.3] {
        det.push(add(g.band(-180.0, 180.0, dz, 0.1, 0.78), 0.1));
    }
    det.push(add(Ellipsoid(g.on(-24.0, 2.7, 0.8).0, v(1.3, 1.2, 1.3), M3::ID), 0.15));
    for (a, k) in [(-31.0, -6.4), (-19.0, -4.6)] {
        det.push(add(curve(&[g.on(-24.0, 2.4, 0.8).0, g.on(0.5 * (a - 24.0), -1.6, 0.6).0, g.on(a, k, 0.5).0], &[0.7, 0.75, 0.9]), 0.15));
    }
    o.push(add(Inter(g, cut, 0.2), 0.2));
    o.extend(det);
    // bronze rings on the upper arms, bracers
    for s in [-1.0, 1.0] {
        let (e, w) = (j.elbow[s], j.wrist[s]);
        if s < 0.0 {
            for t in [0.62, 0.72] {
                o.push(add(Ring(j.sh[s].lerp(e, t), (e - j.sh[s]).unit(), 1.72, 0.45), 0.08));
            }
        }
        o.push(add(Cone(e.lerp(w, 0.5), e.lerp(w, 0.97), 1.55, 1.3), 0.1));
        for t in [0.5, 0.73, 0.97] {
            o.push(add(Ring(e.lerp(w, t), (w - e).unit(), 1.62 - 0.35 * t, 0.42), 0.06));
        }
    }
    o
}

fn head(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = Local(j.head, j.rh, j.hs);
    let (mut o, _) = pose::head(cfg, j, true, false, 1.1, false);
    o.push(add(Cone(j.chest + j.rc * v(0.0, 0.6, 3.6), j.on_head(v(0.0, 0.5, -0.6)), 2.6, 2.2), 0.8));
    // one eye, wide open, in a deep socket under a single brow
    o.push(add(l.ell([0.0, -1.75, 1.35], [1.95, 0.85, 0.62]), 0.35));
    o.push(sub(l.ell([0.0, -2.35, 0.2], [1.25, 0.6, 1.0]), 0.2));
    o.extend(eye(cfg, &l, [0.0, -1.5, 0.2], 1.0, [0.12, -1.0, -0.16], [0.36, 0.36]));
    if !cfg.fdm {
        // iris around the pupil
        o.push(sub(Ring(l.p(0.11, -2.46, 0.05), l.dir(0.12, -1.0, -0.16), 0.58 * l.s, 0.11), 0.03));
    }
    for (h, r) in [(0.92, 0.24), (-0.78, 0.18)] {
        let lid: Vec<[f64; 3]> = linspace(-82.0, 82.0, 9).map(|a: f64| { let (s, c) = a.to_radians().sin_cos(); [1.18 * s, -2.32 + 0.55 * s * s, 0.2 + h * c] }).collect();
        o.push(add(l.tube(&lid, &[r * l.s]), 0.05));
    }
    for i in -4..=4 {
        // bristles of the brow
        let x = 0.42 * f64::from(i);
        o.push(add(l.cone([x, -2.35 + 0.16 * x * x, 1.35], [1.25 * x, -2.75 + 0.2 * x * x, 1.95 - 0.12 * x.abs()], 0.3, cfg.pick(0.15, 0.32)), 0.08));
    }
    // broad nose, cheeks, mouth
    o.push(add(l.cone([0.0, -2.05, -0.5], [0.0, -2.6, -1.0], 0.36, 0.44), 0.18));
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.42, -2.25, -1.02], 0.32), 0.12));
        o.push(add(l.ell([s * 1.25, -1.45, -0.85], [0.65, 0.6, 0.42]), 0.3));
        o.push(add(l.tube(&[[s * 0.1, -2.42, -1.42], [s * 0.85, -2.3, -1.55], [s * 1.5, -1.75, -2.3]], &[0.4, 0.5, 0.42]), 0.12)); // mustache
    }
    o.push(add(l.ell([0.0, -1.95, -1.85], [0.6, 0.32, 0.18]), 0.08));
    // beard in long locks, hair down to the shoulders
    for (x, k) in [(-1.5, 0.6), (-1.0, 0.85), (-0.5, 1.0), (0.0, 1.1), (0.5, 1.0), (1.0, 0.85), (1.5, 0.6)] {
        let y = -1.75 + 0.35 * x * x;
        let q = [[x, y + 0.2, -1.9], [1.05 * x, y - 0.55, -2.5 - 0.9 * k], [0.7 * x + 0.12, y - 0.6, -2.2 - 2.9 * k]];
        o.extend(lock(cfg, &l, &q, [1.0, 0.0, 0.0], 0.4, 3, (0.62, 0.36), 0.15));
    }
    o.push(add(l.ell([0.0, 0.5, 0.75], [2.02, 1.95, 1.8]), 0.15));
    for i in 0..11 {
        let a = (76.0 + 20.8 * f64::from(i)).to_radians();
        let (s, c) = a.sin_cos();
        let q = [[1.7 * s, 0.4 - 1.6 * c, 1.2], [2.3 * s, 0.6 - 2.1 * c, -0.8], [2.2 * s, 0.9 - 2.2 * c, -2.9]];
        o.extend(lock(cfg, &l, &q, [c, s, 0.0], 0.5, 3, (0.66, 0.38), 0.2));
    }
    // diadem with the rays of the sun
    o.extend(glory(cfg, &l, [0.0, 0.5, 0.7], [1.2, 2.9, 4.3], 9, [-84.0, 84.0]));
    o
}

/// The die, as big as a head: twenty faces, every one of them a one.
fn die(cfg: &Cfg, c: V3) -> Vec<Op> {
    let g = 0.5 * (1.0 + 5.0_f64.sqrt());
    let mut n = Vec::new();
    for a in [-1.0, 1.0] {
        for b in [-1.0, 1.0] {
            n.extend([v(a, b, -1.0), v(a, b, 1.0), v(0.0, a / g, b * g), v(a / g, b * g, 0.0), v(a * g, 0.0, b / g)]);
        }
    }
    let n: Vec<V3> = n.into_iter().map(V3::unit).collect();
    // the direction from the middle of a face to one of its corners: away from a neighbor
    let corner = |k: V3| {
        let near = n.iter().copied().filter(|q| q.dot(k) < 0.999).fold(-k, |b, q| if q.dot(k) > b.dot(k) { q } else { b });
        (-near).perp(k)
    };
    // the first face looks at the reader
    let (from, to) = (basis(n[0], corner(n[0])), basis(v(-0.12, -1.0, 0.62), UP));
    let turn = |q: V3| to * from.inv(q);
    let r = 2.75;
    let faces: Vec<V3> = n.iter().map(|&q| turn(q)).collect();
    let mut o = vec![add(hull(c, &faces, &[r; 20], 3.7), 0.05)];
    let w = cfg.pick(0.19, 0.27);
    for &k in &n {
        let (z, y) = (turn(k), turn(corner(k)));
        let x = y.cross(z);
        let p = |a: f64, b: f64| c + z * (r + 0.02) + x * a + y * b;
        o.push(sub(rod(p(0.0, -0.62), p(0.0, 0.88), w), 0.03));
        o.push(sub(rod(p(0.0, 0.88), p(-0.42, 0.5), w), 0.03));
        o.push(sub(rod(p(-0.42, -0.64), p(0.42, -0.64), w), 0.03));
    }
    o
}

fn staff(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let h = j.hand[-1.0];
    let foot = v(h[0] - 0.8, h[1] - 1.2, TOP + 0.2);
    let d = (h - foot).unit();
    let top = h + d * 21.0;
    let r = 1.05;
    let mut o = vec![add(rod(foot, top, r), 0.1), add(Cone(foot, foot + d * 2.6, 1.5, 1.2), 0.1)];
    o.extend(ogre::grip(cfg, h, d, j.wrist[-1.0] - h, r, Some(j.wrist[-1.0]), 1.0));
    for k in [-6.0, 5.0, 12.0, 19.0] {
        o.push(add(Ring(h + d * k, d, r + 0.1, 0.5), 0.08));
    }
    // knots in the wood
    for (k, a) in [(-12.0, 0.4f64), (-8.0, 2.6), (8.4, 4.0), (15.6, 1.2)] {
        o.push(add(Sphere(h + d * k + v(a.sin(), a.cos(), 0.0) * 0.6, 0.85), 0.35));
    }
    // the all-seeing eye in a sun
    let l = Local(top + d * 3.4, basis(d, v(0.0, 1.0, 0.0)), 1.0);
    o.push(add(disc(l.p(0.0, -0.55, 0.0), l.p(0.0, 0.55, 0.0), 2.9, 2.9, 0.2), 0.1));
    o.push(add(Ring(l.p(0.0, 0.0, 0.0), l.dir(0.0, 1.0, 0.0), 2.9, 0.75), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([0.0, 0.6 * s, 0.0], [2.0, 0.55, 1.1]), 0.06));
        o.push(sub(l.sphere([0.0, 1.35 * s, 0.0], 0.62), 0.05));
    }
    for i in 0..12 {
        let (s, c) = (std::f64::consts::TAU * f64::from(i) / 12.0).sin_cos();
        if c < -0.95 {
            continue; // the haft
        }
        let far = if i % 2 == 0 { 5.6 } else { 4.7 };
        o.push(add(l.cone([3.0 * s, 0.0, 3.0 * c], [far * s, 0.0, far * c], 0.72, cfg.pick(0.26, 0.5)), 0.08));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let j = joints();
    let mut ops = ground(cfg);
    ops.extend(left_behind(cfg));
    ops.extend(body(cfg, &j));
    ops.extend(head(cfg, &j));
    ops.extend(staff(cfg, &j));
    let h = j.hand[1.0];
    let fwd = (h - j.elbow[1.0]).with_z(0.0).unit() + v(0.0, 0.0, 0.12);
    ops.push(add(Cone(j.wrist[1.0], h, 1.1, 1.0), 0.3));
    ops.extend(open_hand(cfg, h, fwd, UP, 2.0, 0.35, 0.5, true));
    ops.extend(die(cfg, h + fwd * 0.9 + UP * 3.1));
    figure(sculpt::finish(cfg, WIDE, 0.165, 0.0, &ops)?, &[("top", j.crown[2] - TOP)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limbs_reach() {
        let j = joints();
        for (a, b) in [(j.hand[-1.0], STAFF), (j.hand[1.0], DIE), (j.ankle[-1.0], FEET[0]), (j.ankle[1.0], FEET[1])] {
            assert!((a - b).len() < 0.05, "{a:?} {b:?}");
        }
    }

    /// Twenty even faces, and the die is solid out to their planes.
    #[test]
    fn die_has_twenty_faces() {
        let o = die(&Cfg::default(), V3::default());
        assert_eq!(o.len(), 1 + 3 * 20);
        assert!(o[0].prim.at(v(0.0, 0.0, 2.7)) < 0.0 && o[0].prim.at(v(0.0, 0.0, 3.6)) > 0.0);
    }
}

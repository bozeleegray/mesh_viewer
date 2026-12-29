//! Centaur Warden (#1112), Large, 50 mm base: the warden of a fey forest bars the way with a raised hand. The last visitor, a
//! woodcutter, did not stop: he left in such a hurry that one boot and his axe stayed behind, and the ivy has both of them. The
//! owl on her croup keeps an eye on the road behind.
//!
//! Horse body on the Horse kit, human torso on the pose kit, face of `kits::faces`.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::arctic;
use crate::kits::common::{leaf, mushroom};
use crate::kits::faces::{pointed_ears, woman, Woman};
use crate::kits::folk::{curve, grip, hoop, lock, mix, plait, shoe, spline, Local};
use crate::kits::forest_folk::{ivy, owl, root};
use crate::kits::horse::horse_ops;
use crate::kits::pose::{arm, surface_ring, torso, Joints, Pose, Sides};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Cuboid, Ellipsoid, Field, Op, Sphere};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 50.0;
const SEED: u64 = 1112;
/// Height of the base.
const G: f64 = 3.6;
/// Scale of the horse and where it stands along y; scale of the woman.
const HORSE: f64 = 1.15;
const BACK: f64 = 3.0;
const WOMAN: f64 = 1.25;
/// The staff: foot, direction, length, and how high the hand holds it.
const FOOT: V3 = v(-12.6, -14.0, G - 0.3);
const TALL: f64 = 47.0;
const GRIP: f64 = 28.0;

fn staff_dir() -> V3 {
    v(0.03, 0.05, 1.0).unit()
}
fn r_staff(cfg: &Cfg) -> f64 {
    cfg.r_haft(0.8)
}
/// Point on the horse, in its units: height over the ground.
fn horse(x: f64, y: f64, z: f64) -> V3 {
    v(x * HORSE, BACK + y * HORSE, G + z * HORSE)
}
/// Middle of the palm that says stop, its fingers and the way it faces.
fn palm() -> (V3, V3, V3) {
    (v(7.2, -15.6, 41.2), v(0.08, 0.1, 1.0).unit(), v(0.05, -1.0, 0.12))
}
/// Where the hand is on the staff, and the way to the back of the hand.
fn on_staff() -> (V3, V3) {
    let c = FOOT + staff_dir() * GRIP;
    (c, (v(-5.0, -6.7, 36.0) - c).perp(staff_dir()))
}

fn joints(cfg: &Cfg) -> Joints {
    let (c, out) = on_staff();
    let (p, f, _) = palm();
    Pose {
        scale: WOMAN,
        pelvis: horse(0.0, -8.6, 19.0),
        pelvis_rot: v(-3.0, 0.0, 0.0),
        chest_rot: v(2.0, 0.0, -8.0),
        head_rot: v(9.0, 0.0, 10.0),
        hand: Sides(c + out * (r_staff(cfg) + 1.6), p - f * 0.9),
        elbow_pole: Sides(v(-0.8, 0.5, -0.8), v(0.9, 0.2, -0.7)),
        ..Default::default()
    }
    .solve()
}

fn skin(cfg: &Cfg, j: &Joints) -> (Vec<Op>, V3) {
    let (mut o, dock) = horse_ops(G, 0.0, HORSE, BACK);
    o.extend(torso(j, -0.2, 0.9));
    o.push(add(Ellipsoid(j.pelvis + v(0.0, 0.6, -2.0), v(3.5, 3.4, 3.4) * HORSE, M3::ID), 1.6)); // waist into the withers
    for s in [-1.0, 1.0] {
        o.extend(arm(j, s, 0.94, true));
        o.push(add(Ellipsoid(j.chest + j.rc * (v(1.35 * s, -1.75, 0.35) * WOMAN), v(1.4, 1.15, 1.3) * WOMAN, j.rc), 0.5));
    }
    let l = head_frame(j);
    o.push(add(Cone(j.neck, l.p(0.0, 0.4, -1.1), 1.3, 1.2), 0.4));
    // left wrist into the open hand, right one into the fist
    let (p, _, _) = palm();
    o.push(add(Cone(j.wrist[1.0], p, 0.78, 0.7), 0.2));
    let (c, out) = on_staff();
    o.push(add(Cone(j.wrist[-1.0], c + out * (r_staff(cfg) + 0.5), 0.78, 0.74), 0.2));
    (o, dock)
}

fn head_frame(j: &Joints) -> Local {
    Local(j.head, j.rh, 0.94 * j.hs)
}

/// Leaves in rows on the finished body: rays from `from` along `dir` find the places; `down` is the way they hang.
fn leaves(cfg: &Cfg, f: &Field, places: &[(V3, V3, V3)], reach: f64, size: f64) -> Vec<Op> {
    let mut o = Vec::new();
    for (i, &(from, dir, down)) in places.iter().enumerate() {
        if let Some(q) = f.surface_point(from, dir, reach) {
            let n = f.normal(q);
            let side = n.cross(down).unit() * if i % 2 == 0 { 0.12 } else { -0.12 };
            // the tip stands off a little
            let ax = down.perp(n) + side;
            o.extend(leaf(cfg, q + n * 0.1 - ax * (0.3 * size), n - ax.unit() * 0.16, ax, size));
        }
    }
    o
}

/// Breastplate, girdle and gorget of leaves, and the blanket of leaves on the horse's back.
fn leaf_armor(cfg: &Cfg, j: &Joints, f: &Field) -> Vec<Op> {
    let w = WOMAN;
    let big = cfg.pick(1.0, 1.3);
    let mut o = Vec::new();
    let chest = |z: f64| j.chest + j.rc * (v(0.0, 0.1, z) * w);
    let ring = |c: V3, r: M3, half: f64, n: usize, shift: f64, tilt: f64| -> Vec<(V3, V3, V3)> {
        (0..n)
            .map(|i| {
                let a = (-half + 2.0 * half * (i as f64 + shift) / n as f64).to_radians();
                let d = r * v(a.sin(), -a.cos(), tilt);
                (c, d, UP * -1.0)
            })
            .collect()
    };
    // from the girdle upward, so that each row lies over the one below
    let n = cfg.choose(15, 10);
    o.extend(leaves(cfg, f, &ring(j.pelvis + j.rp * (v(0.0, 0.0, 0.9) * w), j.rp, 180.0, n, 0.0, 0.0), 8.0, 1.75 * big));
    o.extend(leaves(cfg, f, &ring(j.pelvis + j.rp * (v(0.0, 0.0, 1.9) * w), j.rp, 180.0, n, 0.5, 0.0), 7.0, 1.35 * big));
    let rows = cfg.choose(vec![(-1.9, 180.0, 15), (-1.0, 180.0, 15), (-0.1, 75.0, 7), (0.8, 72.0, 7), (1.7, 66.0, 6)], vec![(-1.7, 180.0, 10), (-0.3, 72.0, 5), (1.2, 66.0, 5)]);
    for (i, (z, half, n)) in rows.into_iter().enumerate() {
        o.extend(leaves(cfg, f, &ring(chest(z), j.rc, half, n, if i % 2 == 0 { 0.5 } else { 0.25 }, 0.0), 7.0, 1.1 * big));
    }
    let n = cfg.choose(14, 9);
    o.extend(leaves(cfg, f, &ring(mix(j.neck, chest(2.4), 0.45), j.rc, 180.0, n, 0.5, 0.35), 5.0, 1.15 * big));
    // blanket
    let half = cfg.choose(4, 3);
    let turn = cfg.pick(19.0, 26.0);
    let mut places = Vec::new();
    for (k, y) in linspace(-3.6, 7.2, cfg.choose(7, 5)).enumerate().collect::<Vec<_>>().into_iter().rev() {
        for i in (-half..=half).rev() {
            let a = turn * (i as f64 + if k % 2 == 0 { 0.0 } else { 0.5 });
            let (s, c) = a.to_radians().sin_cos();
            places.push((horse(0.0, y, 15.4), v(s, 0.0, c), v(c * a.signum(), 0.9, -s.abs())));
        }
    }
    o.extend(leaves(cfg, f, &places, 9.0, 1.75 * big));
    o
}

/// Straps of vine: the girth and the band round the horse's breast.
fn vines(cfg: &Cfg, f: &Field) -> Vec<Op> {
    let mut o = Vec::new();
    let n = cfg.choose(30, 22);
    let c = horse(0.0, -3.9, 15.0);
    let mut girth = surface_ring(f, c, v(0.0, 1.0, 0.0), UP, n, 0.1, 9.0, None);
    if let Some(&q) = girth.first() {
        girth.push(q);
        o.extend(ivy(cfg, &girth, |p| v(p[0] - c[0], 0.0, p[2] - c[2]), cfg.pick(0.8, 1.05)));
    }
    let c = horse(0.0, -5.0, 16.0);
    let breast = surface_ring(f, c, v(0.0, 0.25, 1.0).unit(), v(0.0, -1.0, 0.0), cfg.choose(17, 13), 0.1, 12.0, Some((-1.9, 1.9)));
    if breast.len() > 4 {
        let front = breast[breast.len() / 2];
        o.extend(ivy(cfg, &breast, |p| v(p[0] - c[0], p[1] - c[1], 0.0), cfg.pick(0.8, 1.05)));
        // an acorn hangs on it
        o.push(add(Ellipsoid(front - UP * 1.1, v(0.8, 0.75, 1.0), M3::ID), 0.08));
        o.push(add(Ellipsoid(front - UP * 0.45, v(0.95, 0.9, 0.5), M3::ID), 0.05));
    }
    o
}

fn face(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let l = head_frame(j);
    let face = Woman {
        look: (0.0, -0.1),
        brows: [0.0, 0.0],
        nose: (0.5, 0.25),
        broad: 0.98,
        mouth: [[-0.5, -1.95, -1.4], [-0.2, -2.1, -1.33], [0.2, -2.1, -1.33], [0.5, -1.95, -1.4]],
    };
    let mut o = woman(cfg, &l, &face);
    o.extend(pointed_ears(cfg, &l, [0.95, 0.7, 1.35]));
    // stripes of paint on the cheeks
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            for z in [-0.55, -0.85] {
                o.push(sub(l.tube(&[[s * 0.72, -1.98, z], [s * 1.35, -1.6, z - 0.12]], &[0.09]), 0.03));
            }
        }
    }
    // hair to the horse's back, in locks that wave
    let n = cfg.choose(9, 5);
    for (i, x) in linspace(-1.5, 1.5, n).enumerate() {
        let y = 1.85 - 0.3 * x * x;
        let w = if i % 2 == 0 { 0.25 } else { -0.2 };
        let p = [[0.75 * x, y - 0.6, 1.55], [1.1 * x, y + 0.2, 0.2], [1.2 * x + w, y + 0.35, -2.4], [1.45 * x - w, y + 1.1, -4.8], [1.5 * x + w, y + 1.35, -7.2 + 0.5 * x.abs()]];
        o.extend(lock(cfg, &l, &p, [1.0, 0.0, 0.0], 0.42, 3, (0.42, 0.28), 0.12));
    }
    // two plaits before the shoulders
    for s in [-1.0, 1.0] {
        let sh = j.sh[s];
        let q = |x: f64, y: f64, z: f64| j.chest + j.rc * (v(x * s, y, z) * WOMAN);
        let line = [l.p(1.6 * s, -0.4, -1.0), mix(l.p(1.5 * s, -0.5, -2.2), sh, 0.12), q(1.9, -2.3, 2.0), q(1.75, -3.35, 0.4), q(1.6, -3.1, -1.6)];
        o.push(add(curve(&line, &[0.62, 0.55, 0.5]), 0.1));
        o.extend(plait(cfg, &line, j.rc * v(0.0, -1.0, 0.0), 0.98));
    }
    // crown of living twigs: a band, two boughs like antlers, leaves
    let band = |a: f64, z: f64| {
        let (s, c) = a.to_radians().sin_cos();
        [2.02 * s, 0.3 - 2.12 * c, z]
    };
    for (turn, dz) in [(0.0, 0.0), (15.0, 0.12)] {
        let line: Vec<[f64; 3]> = linspace(-180.0, 180.0, 25).enumerate().map(|(i, a)| band(a + turn, 1.3 + if i % 2 == 0 { dz } else { -dz })).collect();
        o.push(add(l.tube(&line, &[cfg.pick(0.38, 0.5)]), 0.06));
    }
    let tip = cfg.pick(0.32, 0.5);
    for s in [-1.0, 1.0] {
        for (p, r) in [
            (vec![[1.3, 0.1, 1.4], [2.1, 0.5, 3.1], [3.4, 0.7, 4.5], [3.6, 0.3, 6.2], [2.9, 0.0, 7.6]], 0.72),
            (vec![[2.1, 0.5, 3.1], [2.3, -0.6, 4.0], [2.1, -1.1, 5.0]], 0.52),
            (vec![[3.3, 0.7, 4.4], [4.6, 1.0, 5.0], [5.2, 1.0, 6.2]], 0.5),
            (vec![[3.55, 0.4, 5.8], [4.2, -0.3, 6.7], [4.2, -0.6, 7.7]], 0.46),
        ] {
            let p: Vec<[f64; 3]> = p.iter().map(|q| [s * q[0], q[1], q[2]]).collect();
            o.push(add(l.tube(&p, &[r, 0.8 * r, tip]), 0.12));
            let e = p[p.len() - 1];
            o.extend(leaf(cfg, l.p(e[0], e[1], e[2] - 0.2), l.dir(0.3 * s, -1.0, 0.3), l.dir(0.5 * s, 0.1, 1.0), cfg.pick(0.75, 1.0)));
        }
    }
    for a in cfg.choose(vec![-75.0, -45.0, -15.0, 15.0, 45.0, 75.0, 110.0, 145.0, 180.0, 215.0, 250.0], vec![-60.0, -20.0, 20.0, 60.0, 120.0, 180.0, 240.0]) {
        let (s, c) = f64::to_radians(a).sin_cos();
        let q = band(a, 1.4);
        o.extend(leaf(cfg, l.p(q[0], q[1], q[2]), l.dir(s, -c, 0.25), l.dir(0.35 * c, 0.35 * s, 1.0), cfg.pick(0.72, 0.95)));
    }
    o
}

/// Bracers of bark, the open hand and the fist.
fn hands(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        let (e, w) = (j.elbow[s], j.wrist[s]);
        let d = (w - e).unit();
        o.push(add(Cone(mix(e, w, 0.25), mix(e, w, 0.92), 1.32, 1.08), 0.06));
        for (t, r) in [(0.27, 1.32), (0.9, 1.1)] {
            o.push(add(hoop(mix(e, w, t), d, r, cfg.pick(0.32, 0.46)), 0.06));
        }
        if !cfg.fdm {
            let (u, q, _) = crate::geom::frame(d, UP);
            for i in 0..9 {
                let (n, c) = (TAU * i as f64 / 9.0).sin_cos();
                let out = u * c + q * n;
                let p = |t: f64, r: f64| mix(e, w, t) + out * r;
                o.push(sub(curve(&[p(0.33, 1.32), p(0.58, 1.24) + d.cross(out) * 0.18, p(0.84, 1.13)], &[0.13]), 0.06));
            }
        }
    }
    let (c, f, p) = palm();
    o.extend(arctic::hand(cfg, c, f, p, 1.3, true, [(4.0, 1.0), (3.0, 1.08), (4.0, 1.02), (7.0, 0.95)], 0.0));
    let (c, out) = on_staff();
    o.extend(grip(cfg, c, staff_dir(), out, r_staff(cfg), 1.28, 1.0));
    o
}

/// The staff: a young tree that still grows. Its top winds round a seed as large as a fist, its roots hold the ground.
fn staff(cfg: &Cfg) -> Vec<Op> {
    let (d, r) = (staff_dir(), r_staff(cfg));
    let p = |t: f64| FOOT + d * t + v((0.35 * t).sin(), (0.27 * t).cos() - 1.0, 0.0) * (0.3 * ((t - GRIP).abs() / 6.0).min(1.0));
    let line: Vec<V3> = linspace(0.0, 38.0, 12).map(p).collect();
    let mut o = vec![root(cfg, &line, &[r + 0.35, r + 0.05, r, r, r + 0.1], SEED)];
    o.push(add(rod(p(0.0), p(38.0), 0.9 * r), 0.1));
    let c = FOOT + d * (TALL - 4.6) + v(0.3, 0.0, 0.0);
    // the crook: once round the seed
    let mut crook = vec![p(36.0), p(38.0)];
    for a in linspace(-70.0, 235.0, 9) {
        let (s, k) = f64::to_radians(a).sin_cos();
        let big = 3.7 - 1.0 * (a + 70.0) / 305.0;
        crook.push(c + v(big * k, 0.25 * (a / 60.0).sin(), big * s));
    }
    o.push(add(curve(&crook, &[r + 0.1, r, 0.95 * r, 0.8 * r, cfg.pick(0.45, 0.55)]), 0.15));
    // the seed in three thin roots
    o.push(add(Ellipsoid(c, v(1.55, 1.4, 1.75), M3::ID), 0.05));
    o.push(add(Cone(c + UP * 1.4, c + UP * 2.5, 0.55, cfg.pick(0.32, 0.46)), 0.1));
    for a in [200.0, 320.0, 80.0] {
        let (s, k) = f64::to_radians(a).sin_cos();
        let e = v(k, 0.0, s);
        o.push(add(curve(&[c + e * 3.3, c + e * 2.2 - v(0.0, 0.9, 0.0), c - v(0.0, 1.35, 0.0) + e * 0.6], &[0.5, 0.42, cfg.pick(0.34, 0.46)]), 0.1));
    }
    if !cfg.fdm {
        for k in [-0.7, 0.0, 0.7] {
            o.push(sub(curve(&[c + v(0.5 * k, 1.2, 1.2), c + v(1.5 * k, 1.2, 0.0), c + v(0.5 * k, 1.2, -1.2)], &[0.13]), 0.05));
        }
    }
    for (i, q) in crook.iter().enumerate().skip(3) {
        let e = (*q - c).unit();
        let turn = if i % 2 == 0 { 0.7 } else { -0.7 };
        o.extend(leaf(cfg, *q + e * 0.5, v(0.0, turn, 0.0) + e.cross(v(0.0, 1.0, 0.0)) * 0.7, e + UP * 0.2, cfg.pick(1.05, 1.25)));
    }
    // shoots below the crook
    for (t, x, y) in [(33.0, -1.0, -0.3), (24.0, -0.8, -0.8), (15.0, 0.6, -1.0), (8.0, -1.0, 0.2)] {
        let e = v(x, y, 0.9).unit();
        let q = p(t);
        o.push(add(curve(&[q, q + e * 1.2, q + e * 2.0 + UP * 0.3], &[0.45, cfg.pick(0.34, 0.48)]), 0.12));
        for s in [-1.0, 1.0] {
            o.extend(leaf(cfg, q + e * 1.7, v(0.2 * s, -1.0, 0.4), e + v(0.5 * s, 0.0, 0.1), cfg.pick(0.85, 1.1)));
        }
    }
    // roots
    for (i, deg) in [200.0, 262.0, 310.0, 20.0, 95.0].into_iter().enumerate() {
        let (s, k) = f64::to_radians(deg).sin_cos();
        let far = [5.0, 6.4, 7.0, 5.0, 4.4][i];
        let q = |r: f64, z: f64, w: f64| v(FOOT[0] + r * k - w * s, FOOT[1] + r * s + w * k, G + z);
        o.push(root(cfg, &[q(0.0, 2.2, 0.0), q(0.3 * far, 1.0, 0.5), q(0.65 * far, 0.6, -0.5), q(far, -0.1, 0.3)], &[0.95, 0.85, 0.7, 0.5], SEED + 7 + i as u64));
    }
    o
}

/// Tail: a thick plait with flowers and an open end.
fn tail(cfg: &Cfg, dock: V3) -> Vec<Op> {
    let s = HORSE;
    let line = [dock - v(0.0, 0.8, -0.2), dock + v(0.0, 1.7, 0.2) * s, dock + v(0.3, 3.0, -2.4) * s, dock + v(0.7, 3.2, -6.2) * s, dock + v(0.5, 2.6, -10.2) * s, dock + v(0.0, 2.4, -13.0) * s];
    let mut o = vec![add(curve(&line, &[1.05, 1.2, 1.1, 0.95, 0.8]), 0.3)];
    o.extend(plait(cfg, &line, v(0.0, 1.0, 0.35), 1.75));
    let e = line[5];
    for a in linspace(0.0, 300.0, cfg.choose(6, 4)) {
        let (n, c) = f64::to_radians(a).sin_cos();
        let d = v(c, n, 0.0);
        o.push(add(curve(&[e + UP * 1.6, e + d * 0.6, e + d * 0.7 - UP * 1.6], &[0.62, 0.6, cfg.pick(0.34, 0.5)]), 0.15));
    }
    for (i, q) in spline(&line, 4).iter().enumerate().skip(6).step_by(4) {
        let out = v(if i % 8 == 2 { 0.8 } else { -0.8 }, 0.8, 0.2).unit();
        let c = *q + out * 1.35;
        o.push(add(Cone(*q, c, 0.8, 0.6), 0.1));
        let (u, w, _) = crate::geom::frame(out, UP);
        for k in 0..5 {
            let (n, m) = (TAU * k as f64 / 5.0).sin_cos();
            o.push(add(Sphere(c + (u * m + w * n) * 0.6, cfg.pick(0.42, 0.5)), 0.04));
        }
        o.push(add(Sphere(c + out * 0.35, 0.36), 0.03));
    }
    o
}

/// What the woodcutter left: a boot and an axe, in ivy.
fn left_behind(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    // boot
    let a = v(8.2, -16.2, G + 1.55);
    let fwd = v(0.55, -0.85, 0.0);
    o.extend(shoe(a, fwd, 1.2));
    let top = a + v(-0.15, 0.25, 4.3);
    o.push(add(Cone(a, top, 1.2, 1.45), 0.2));
    o.push(add(hoop(top - UP * 0.1, UP, 1.32, cfg.pick(0.36, 0.48)), 0.06));
    o.push(sub(Cone(top + UP * 1.6, top - UP * 1.9, 0.95, 0.8), 0.05));
    let coil: Vec<V3> = linspace(0.0, 1.0, 11)
        .map(|t| {
            let (s, c) = (0.6 + TAU * 1.6 * t).sin_cos();
            mix(a - UP * 0.6, top, t) + v(c, s, 0.0) * (1.75 - 0.15 * t)
        })
        .collect();
    let mut line = vec![v(4.6, -18.4, G + 0.35), v(6.4, -18.8, G + 0.4)];
    line.extend(coil);
    o.extend(ivy(cfg, &line, |p| v(p[0] - a[0], p[1] - a[1], 0.3), cfg.pick(0.8, 1.05)));
    // axe: the edge has bitten into the ground, the handle leans on a root
    let (h, e) = (v(-1.6, -19.4, G + 1.2), v(4.2, -12.6, G + 1.15));
    let d = (e - h).unit();
    let r = cfg.r_haft(0.55);
    o.push(add(curve(&[h - d * 1.0, mix(h, e, 0.35) + UP * 0.12, mix(h, e, 0.75), e], &[r, r, r + 0.12]), 0.06));
    let side = d.cross(UP).unit();
    let m = M3([d, side, d.cross(side)]);
    o.push(add(Cuboid(h, v(0.85, 0.75, 0.85), 0.15, m), 0.06));
    let w = v(side[0], side[1], -0.28).unit();
    for k in [-1.0, -0.5, 0.0, 0.5, 1.0] {
        o.push(add(Cone(h + d * (0.5 * k), h + w * (2.7 - 0.25 * k * k) + d * (1.5 * k), 0.68, cfg.pick(0.3, 0.45)), 0.12));
    }
    o.push(add(Cuboid(h - w * 1.1, v(0.6, 0.5, 0.6), 0.12, m), 0.1));
    let up = |t: f64, x: f64, z: f64| mix(h, e, t) + side * x + UP * z;
    let line = [up(1.12, 1.6, -0.7), up(0.95, 0.95, 0.1), up(0.82, 0.0, 0.85), up(0.68, -0.95, 0.0), up(0.52, 0.0, 0.85), up(0.38, 0.95, 0.0), up(0.2, 0.0, 0.95), up(0.08, -1.2, 0.2)];
    o.extend(ivy(cfg, &line, move |p| p - mix(h, e, ((p - h).dot(d) / (e - h).len()).clamp(0.0, 1.0)) + UP * 0.2, cfg.pick(0.8, 1.05)));
    // the root under the handle
    o.push(root(cfg, &[v(8.5, -9.0, G - 0.2), v(5.6, -11.2, G + 0.4), v(2.4, -13.6, G + 0.35), v(-0.6, -14.6, G - 0.2)], &[0.7, 0.9, 0.85, 0.5], SEED + 21));
    o
}

/// Turf with stones, grass, ferns and mushrooms.
fn ground(cfg: &Cfg) -> Vec<Op> {
    let mut rng = Rng::new(SEED);
    let mut o = vec![add(Ellipsoid(v(0.5, 3.0, G - 0.75), v(17.5, 16.0, 1.45), M3::ID), 0.8)];
    for (x, y, r) in [(-17.5, 2.0, 1.9), (-15.4, 4.4, 1.2), (16.0, 6.5, 1.7), (13.0, 14.5, 1.3), (-9.0, 18.0, 1.5)] {
        o.push(add(Ellipsoid(v(x, y, G + 0.2), v(1.35 * r, r, 0.85 * r), rot(8.0, -10.0, 31.0 * x)), 0.2));
    }
    for (x, y) in [(-19.5, -5.0), (-13.5, 11.0), (-3.0, 20.6), (9.5, 18.8), (18.8, 1.5), (17.0, -9.0), (0.5, -8.0), (-5.5, -21.0), (13.5, -18.0), (-17.5, 9.5)] {
        for i in 0..cfg.choose(7, 4) {
            let (s, c) = (TAU * i as f64 / cfg.pick(7.0, 4.0) + rng.uniform(-0.3, 0.3)).sin_cos();
            let (d, h) = (v(c, s, 0.0), rng.uniform(1.7, 3.0));
            let a = v(x, y, G - 0.1) + d * 0.35;
            o.push(add(curve(&[a, a + UP * (0.6 * h) + d * 0.3, a + UP * h + d * rng.uniform(0.8, 1.3)], &[0.46, 0.4, cfg.pick(0.3, 0.5)]), 0.12));
        }
    }
    for (x, y, s) in [(-19.0, -9.6, 1.25), (-20.4, -7.8, 0.95), (-18.0, -7.4, 1.1), (15.8, 9.8, 1.2), (17.3, 9.0, 0.9)] {
        o.extend(mushroom(cfg, v(x, y, G - 0.1), v(0.06, -0.05, 1.0).unit(), s));
    }
    // ferns: fronds with leaflets on both sides
    for (x, y, turn) in [(-13.0, 15.0, 0.4), (18.0, -4.5, 1.2)] {
        for i in 0..cfg.choose(6, 5) {
            let (s, c) = (turn + TAU * i as f64 / cfg.pick(6.0, 5.0)).sin_cos();
            let d = v(c, s, 0.0);
            let a = v(x, y, G - 0.1);
            let line = spline(&[a, a + d * 1.2 + UP * 1.9, a + d * 2.8 + UP * 2.4, a + d * 3.9 + UP * 1.5], 4);
            o.push(add(curve(&[line[0], line[4], line[8], line[line.len() - 1]], &[0.5, 0.42, cfg.pick(0.3, 0.46)]), 0.1));
            for k in (3..line.len() - 1).step_by(cfg.choose(2, 4)) {
                let t = (line[k + 1] - line[k - 1]).unit();
                let side = t.cross(UP).unit();
                for q in [-1.0, 1.0] {
                    o.extend(leaf(cfg, line[k], side.cross(t), side * q + t * 0.5, cfg.pick(0.62, 0.9) * (1.15 - 0.04 * k as f64)));
                }
            }
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (_, height, r_top) = base_dims(DIAM);
    let j = joints(cfg);
    let (bare, dock) = skin(cfg, &j);
    let mut f = Field::from_ops(&bare, cfg.vox(0.12), 8.5);
    // coat of the horse: short hair that lies backward; her skin stays smooth
    let hair = [Noise3::new(0.5, SEED), Noise3::new(2.6, SEED + 1)];
    let waist = j.pelvis[2] - 1.0;
    let deep = cfg.pick(0.05, 0.03);
    f.ripple(0.5, |p| {
        let k = ((waist - p[2]) / 3.0).clamp(0.0, 1.0);
        if k == 0.0 { 0.0 } else { k * (deep * hair[0].at(v(p[0] * 1.6, p[1] * 0.45, p[2] * 0.9)) + 0.06 * hair[1].at(p)) }
    });
    let mut dress = leaf_armor(cfg, &j, &f);
    dress.extend(vines(cfg, &f));
    f.apply_ops(&dress);
    f.apply_ops(&face(cfg, &j));
    f.apply_ops(&hands(cfg, &j));
    f.apply_ops(&tail(cfg, dock));
    f.apply_ops(&owl(cfg, &Local(horse(0.0, 9.9, 20.05), rot(0.0, 0.0, 172.0), 1.35), 12.0));
    f.map(|p, d| d.max(height - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top + 0.7)));
    f.fill_voids();
    // the staff and the forest floor are fields of their own: a field round everything would be far larger
    let mut solids = vec![textured_base(DIAM, Style::Earth, SEED, cfg)?, f.to_solid()?];
    for (ops, reach) in [(staff(cfg), r_top + 0.7), (ground(cfg), r_top - 0.3), (left_behind(cfg), r_top + 0.4)] {
        let mut g = Field::from_ops(&ops, cfg.vox(0.12), 0.8);
        g.map(|p, d| d.max(height - 0.6 - p[2]).max(p[0].hypot(p[1]) - reach));
        solids.push(g.to_solid()?);
    }
    let mut parts = Manifold::batch_union(&solids).decompose();
    parts.sort_by(|a, b| b.volume().total_cmp(&a.volume()));
    for p in parts.iter().skip(1).filter(|p| p.volume() > 0.15) {
        let b = p.bounding_box().ok_or("empty part")?;
        return Err(format!("loose part of {:.2} mm3 at {:?} to {:?}", p.volume(), b.min(), b.max()).into());
    }
    let crown = head_frame(&j).p(0.0, 0.3, 2.3)[2] - height;
    figure(parts.swap_remove(0), &[("crown", crown)])
}

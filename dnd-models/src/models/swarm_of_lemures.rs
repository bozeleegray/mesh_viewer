//! Swarm of Lemures, Large, 50 mm base: a wave of molten flesh, ten lemures in it, rolls over the last standard of a crusade.
use crate::bases::{Style, base_dims};
use crate::geom::{M3, UP, V3, frame, linspace, rot, v};
use crate::kits::bones;
use crate::kits::common::on_base;
use crate::kits::limbs::{limb, limb_in};
use crate::kits::mob::{Perch, claws};
use crate::kits::sculpt::{boulder, step};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Local, Ring, Sphere};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::{PI, TAU};

/// Where a hand is: hanging in front and lying on the flesh at the local (x, y), or at a point of the scene.
#[derive(Clone, Copy)]
enum Hand {
    Down(f64, f64),
    At(V3),
}
use Hand::{At, Down};

struct Pose {
    /// Right hand (x < 0), left hand.
    hands: [Hand; 2],
    /// Pitch (up is positive), roll and turn of the head, in degrees.
    head: [f64; 3],
    /// Side (-1 or 1) on which the face has slid down.
    slid: f64,
}

/// Boneless arm, sagging between shoulder and hand, with a pouch of skin under it and three hooked fingers.
fn arm(cfg: &Cfg, f: &mut Field, sh: V3, hand: V3, out: V3, s: f64) {
    let long = (hand - sh).len();
    let a = sh.lerp(hand, 0.32) + out * (0.16 * long) - UP * (0.05 * long);
    let b = sh.lerp(hand, 0.68) + out * (0.1 * long) - UP * (0.13 * long);
    f.add(limb(&[sh, a, b, hand], &[1.05 * s, 0.85 * s, 0.7 * s, 0.6 * s], 6), 0.6);
    f.add(Ellipsoid(a.lerp(b, 0.4) - UP * (0.55 * s), v(0.6, 0.6, 0.8) * s, M3::ID), 0.4);
    f.add(Sphere(hand, 0.75 * s), 0.25);
    let d = (hand - b).unit();
    let up = if d[2].abs() > 0.85 { -out } else { UP };
    claws(f, hand, d, up, 2.3 * s, 0.5 * s, cfg.r_feature(0.33));
}

/// One lemure, sunk to the waist: a slumping trunk, the head pushed forward between the shoulders. About 9.5 mm at size 1.
/// Returns the crown.
fn lemure(cfg: &Cfg, f: &mut Field, at: &Perch, pose: &Pose, rng: &mut Rng) -> V3 {
    let l = at.l;
    f.add(l.ball(v(0.0, 0.3, 0.5), v(3.3, 3.1, 1.7)), 1.6);
    f.add(limb_in(&l, &[v(0.0, 0.6, 0.0), v(0.0, 0.6, 3.0), v(0.0, 0.1, 5.6)], &[2.6, 2.1, 1.9], 5, 0.0), 1.2);
    f.add(l.ell(v(0.0, 0.2, 6.3), v(2.7, 1.7, 1.3), rot(18.0, 0.0, 0.0)), 0.8);
    // rolls that cling at their ends and sag between them
    for (z, r) in [(1.8, 0.62), (3.6, 0.52)] {
        let (a0, dz) = (rng.uniform(-0.7, 0.7), rng.uniform(0.5, 0.9));
        let pts: Vec<V3> = linspace(-1.5, 1.5, 9)
            .filter_map(|t| {
                let a = a0 + t;
                let sag = dz * (1.0 - (t / 1.5).powi(2));
                f.surface_point(l.p(v(0.0, 0.5, z + 0.5 - sag)), l.r * v(a.sin(), -a.cos(), 0.0), 5.0 * l.s)
            })
            .collect();
        if pts.len() > 4 {
            f.add(limb(&pts, &[0.25 * l.s, r * l.s, 0.25 * l.s], 2), 0.35);
        }
    }
    for (i, sx) in [-1.0, 1.0].into_iter().enumerate() {
        let hand = match pose.hands[i] {
            Down(x, y) => at.touch(x, y, 0.75 * l.s),
            At(p) => p,
        };
        arm(cfg, f, l.p(v(sx * 2.3, 0.1, 6.2)), hand, l.r * v(sx, 0.0, 0.0), l.s);
    }
    // head: a bald half-melted skull; the cheek and the eye of one side have slid down
    let [pitch, tilt, turn] = pose.head;
    let h = Local { c: l.p(v(0.0, -1.5, 7.9)), r: l.r * rot(0.0, 0.0, turn) * rot(-pitch, tilt, 0.0), s: 1.06 * l.s };
    let w = pose.slid;
    f.add(limb(&[l.p(v(0.0, 0.0, 6.2)), h.p(v(0.0, 0.5, -0.3))], &[1.5 * l.s, 1.25 * l.s], 3), 0.5);
    f.add(h.ball(v(0.0, 0.0, 0.35), v(1.45, 1.55, 1.5)), 0.5);
    f.add(h.ball(v(0.0, -0.55, -1.15), v(1.1, 1.0, 1.25)), 0.4); // long jaw
    f.add(h.ball(v(w * 0.95, -0.6, -1.5), v(0.6, 0.65, 0.95)), 0.35); // slid cheek
    f.sub(h.ball(v(-w * 0.05, -1.55, -1.35), v(0.55, 0.6, 0.82)), 0.15); // mouth, a slack hole
    for (x, z, ln) in [(-0.28, -0.72, -0.42), (0.26, -0.75, -0.36), (-0.12, -2.0, 0.45), (0.3, -1.95, 0.36)] {
        let r = cfg.r_feature(0.2 * h.s) / h.s;
        f.add(h.cone(v(x, -1.35, z), v(x, -1.42, z + ln), r, r * 0.85), 0.05); // stumps of teeth
    }
    for sx in [-1.0, 1.0] {
        let low = if sx == w { -0.42 } else { 0.08 };
        let e = v(sx * 0.6, -1.4, 0.32 + low);
        f.sub(h.sphere(e + v(0.0, -0.12, 0.0), 0.42), 0.15);
        f.add(h.sphere(e + v(0.0, 0.12, -0.05), cfg.pick(0.26, 0.34)), 0.05);
        f.add(h.ell(e + v(sx * 0.1, -0.02, 0.42), v(0.62, 0.36, 0.3), rot(0.0, sx * 16.0, 0.0)), 0.2); // brow, sliding over it
        f.add(h.ball(e + v(sx * 0.08, 0.02, -0.5), v(0.48, 0.3, 0.24)), 0.18); // bag under the eye
    }
    f.add(h.ell(v(w * 0.12, -1.62, -0.28), v(0.33, 0.42, 0.62), rot(-16.0, 0.0, w * 12.0)), 0.18); // drooping nose
    // drops from the chin
    for (x, ln) in [(w * 0.5, 0.9), (-w * 0.35, 0.55)] {
        let p = h.p(v(x, -0.75, -2.1));
        f.add(Cone(p, p - UP * (ln * l.s), 0.45 * l.s, cfg.r_haft(0.4)), 0.25);
        f.add(Sphere(p - UP * (ln * l.s), 0.52 * l.s), 0.15);
    }
    h.p(v(0.0, 0.0, 1.85))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1166;
    let diam = 50.0;
    let (r_b, hh, _) = base_dims(diam);
    let zz = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-r_b, -r_b, hh - 0.8), v(r_b, r_b, hh + 37.0), cfg.vox(0.16));
    // the flesh: a pool with a rolled edge that rises to a crest behind the middle and falls steeply to the back
    let (n1, n2) = (Noise3::new(4.2, seed), Noise3::new(1.7, seed + 1));
    let flesh = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let (r, a) = (x.hypot(y), y.atan2(x));
        let edge = 20.2 + 1.1 * (3.0 * a + 0.6).sin() + 0.8 * (5.0 * a + 2.0).sin();
        let (fall, x) = (if y > 4.0 { 6.5 } else { 10.5 }, x + 0.12 * y);
        let crest = 8.2 * (-(x / 11.5).powi(2) - ((y - 4.0) / fall).powi(2)).exp();
        let furrow = 0.35 * (0.85 * r + 1.6 * n1.at(v(x, y, 0.0))).sin(); // slow folds, as on cooling lava
        let top = -0.5 + step(edge, edge - 1.7, r) * (1.7 + crest + furrow + 0.5 * n1.at(p) + 0.14 * n2.at(p));
        0.62 * (p[2] - hh - top)
    };
    f.add(Func(flesh, v(-23.0, -23.0, hh - 0.8), v(23.0, 23.0, hh + 12.5)), 0.0);
    // bubbles, one burst
    for (x, y, r) in
        [(-7.5, -14.2, 1.3), (-5.4, -15.6, 0.8), (12.8, -13.0, 1.1), (-17.0, 4.6, 1.2), (16.8, 5.8, 0.9), (2.6, -16.6, 1.5)]
    {
        if let Some(p) = f.surface_point(zz(x, y, 0.0), UP, 12.0) {
            f.add(Sphere(p - UP * (0.25 * r), r), 0.3);
            if r > 1.4 {
                f.sub(Sphere(p + UP * (0.55 * r), 0.72 * r), 0.12);
            }
        }
    }
    let scene = f.clone();
    // the standard: a leaning pole with a cross-tree, its banner torn, a sun on it
    let foot = zz(2.6, 6.5, 0.0);
    let axis = v(0.16, 0.13, 1.0).unit();
    let (u, w, _) = frame(axis, v(0.0, 1.0, 0.0)); // u to the side, w to the back
    let pole = Local { c: foot, r: M3([u, w, axis]), s: 1.0 };
    let on_pole = |z: f64| pole.p(v(0.0, 0.0, z));
    f.add(pole.cone(v(0.0, 0.0, -0.4), v(0.0, 0.0, 32.0), 0.85, 0.75), 0.3);
    f.add(pole.cone(v(-5.6, 0.0, 30.0), v(5.6, 0.0, 30.0), 0.7, 0.7), 0.2);
    for sx in [-1.0, 1.0] {
        f.add(pole.sphere(v(sx * 5.7, 0.0, 30.0), 0.95), 0.1);
    }
    f.add(pole.ball(v(0.0, 0.0, 33.0), v(1.0, 0.6, 1.5)), 0.15);
    let t = cfg.pick(0.42, 0.62);
    let ragged = Noise3::new(1.9, seed + 7);
    let cloth = move |p: V3| {
        let q = pole.inv(p);
        let down = 30.0 - q[2];
        let wave = -0.85 + (0.05 * down).min(0.5) * (1.1 * q[0] + 0.25 * down).sin();
        let hem = 9.6 + 1.5 * (1.9 * q[0]).sin() + 1.6 * ragged.at(v(q[0], 0.0, 3.0));
        let sheet = (q[1] - wave).abs() * 0.85 - t;
        let edge = (q[0].abs() - 4.7).max(0.6 * (down - hem)).max(-0.4 - down);
        sheet.max(edge)
    };
    let mid = pole.p(v(0.0, 0.0, 24.0));
    f.add(Func(cloth, mid - V3::splat(9.5), mid + V3::splat(9.5)), 0.12);
    // sun on the banner: disc and rays on its front
    let sun = v(0.0, -1.35, 25.6);
    f.add(pole.ball(sun, v(1.25, 0.65, 1.25)), 0.08);
    for i in 0..8 {
        let a = TAU * f64::from(i) / 8.0;
        let d = v(a.cos(), 0.0, a.sin());
        let r = cfg.r_feature(0.32);
        f.add(pole.cone(sun + d * 1.6, sun + d * 2.6, r, r), 0.06);
    }
    // the swarm, each where the flesh is: place, heading (degrees, 0 = toward the viewer), lean, size
    let ahead = |deg: f64| v(deg.to_radians().sin(), -deg.to_radians().cos(), 0.0);
    let list: [(f64, f64, f64, f64, f64, Pose); 10] = [
        // the crest: two at the pole, pulling it down
        (
            -2.4,
            3.6,
            6.0,
            0.75,
            1.24,
            Pose { hands: [At(zz(-7.6, -4.4, 20.0)), At(on_pole(20.5) - UP * 0.4)], head: [16.0, -8.0, -8.0], slid: -1.0 },
        ),
        (7.8, 4.4, 24.0, 0.7, 1.1, Pose { hands: [At(on_pole(15.2)), Down(3.4, -4.2)], head: [22.0, 10.0, -26.0], slid: 1.0 }),
        // the front, breaking toward the viewer
        (
            -6.4,
            -7.4,
            -14.0,
            0.75,
            1.14,
            Pose { hands: [Down(-3.0, -5.0), At(zz(-3.6, -15.2, 10.6))], head: [8.0, 6.0, 8.0], slid: 1.0 },
        ),
        (
            4.6,
            -8.4,
            12.0,
            0.75,
            1.08,
            Pose { hands: [At(zz(1.2, -14.8, 6.4)), At(zz(10.4, -15.0, 12.2))], head: [12.0, -10.0, 4.0], slid: -1.0 },
        ),
        (-14.0, -4.8, -62.0, 0.8, 0.92, Pose { hands: [Down(-2.8, -4.4), Down(2.8, -4.6)], head: [-4.0, 0.0, 14.0], slid: 1.0 }),
        (
            13.4,
            -4.4,
            58.0,
            0.8,
            0.98,
            Pose { hands: [Down(-3.0, -4.3), At(zz(19.6, -1.2, 9.4))], head: [10.0, 8.0, -12.0], slid: 1.0 },
        ),
        // the sides and the back
        (
            -11.8,
            6.8,
            -104.0,
            0.75,
            1.02,
            Pose { hands: [At(zz(-18.0, 10.2, 10.0)), Down(2.9, -4.4)], head: [14.0, 0.0, 20.0], slid: -1.0 },
        ),
        (15.0, 8.6, 112.0, 0.8, 0.9, Pose { hands: [Down(-2.8, -4.0), Down(2.8, -3.8)], head: [4.0, 12.0, 10.0], slid: -1.0 }),
        (
            -4.4,
            13.4,
            192.0,
            0.8,
            1.0,
            Pose { hands: [Down(-2.9, -4.2), At(zz(-10.4, 18.0, 8.6))], head: [8.0, -8.0, 10.0], slid: 1.0 },
        ),
        (
            6.4,
            14.6,
            162.0,
            0.8,
            0.94,
            Pose { hands: [At(zz(10.0, 18.0, 8.5)), Down(2.8, -4.0)], head: [6.0, 6.0, -8.0], slid: -1.0 },
        ),
    ];
    let mut crown = 0.0_f64;
    for (x, y, deg, upright, s, pose) in &list {
        let at = Perch::new(&scene, zz(*x, *y, -0.2), UP, ahead(*deg), *upright, *s)?;
        crown = crown.max(lemure(cfg, &mut f, &at, pose, &mut rng)[2] - hh);
    }
    // two arms of others that are still under
    for (x, y, tx, ty, tz) in [(-0.6, -13.0, 0.4, -16.8, 6.4), (-16.6, 1.0, -20.0, 0.2, 6.2)] {
        let root = zz(x, y, 1.0);
        arm(cfg, &mut f, root, zz(tx, ty, tz), v(1.0, 0.0, 0.0), 0.95);
        f.add(Ellipsoid(root + UP * 0.5, v(1.9, 1.9, 1.2), M3::ID), 0.9);
    }
    // flesh: lumps and blisters, not on the cloth and the pole
    let (w1, w2) = (Noise3::new(1.9, seed + 3), Noise3::new(0.75, seed + 4));
    let (a1, a2) = (cfg.pick(0.13, 0.12), cfg.pick(0.06, 0.03));
    f.ripple(0.7, |p| {
        let q = pole.inv(p);
        let free = step(1.2, 2.2, q[0].hypot(q[1])) * step(hh + 21.0, hh + 19.0, p[2]);
        free * (a1 * w1.at(p) + a2 * w2.at(p))
    });
    // what the wave carries along: a kite shield, a great helm and a sword arm's worth of steel
    let sh = Local { c: zz(-1.4, -19.0, 1.7), r: rot(-28.0, 14.0, 12.0), s: 1.0 };
    let plate = move |p: V3| {
        // almond outline, slightly bowed: x across, z along, y through the plate
        let q = sh.inv(p);
        let half = 2.7 * (1.0 - ((q[2] - 0.9) / if q[2] > 0.9 { 2.6 } else { 5.0 }).powi(2)).max(0.0).sqrt();
        ((q[1] - 0.07 * q[0] * q[0]).abs() - 0.5).max(0.7 * (q[0].abs() - half))
    };
    f.add(Func(plate, sh.c - V3::splat(5.5), sh.c + V3::splat(5.5)), 0.12);
    f.add(sh.sphere(v(0.0, -0.45, 0.9), 0.85), 0.1); // boss
    let helm = Local { c: zz(16.4, -12.4, 1.8), r: rot(0.0, 24.0, 40.0) * rot(-12.0, 0.0, 0.0), s: 1.0 };
    f.add(helm.ball(v(0.0, 0.0, 0.2), v(1.95, 2.15, 2.3)), 0.12);
    f.add(helm.cone(v(0.0, -2.1, -1.4), v(0.0, -2.1, 1.0), 0.36, 0.36), 0.08); // nose bar
    f.add(Ring(helm.p(v(0.0, 0.0, 0.55)), helm.r.0[2], 2.1, 0.36), 0.06);
    for sx in [-1.0, 1.0] {
        f.sub(helm.ball(v(sx * 0.85, -2.0, 0.0), v(0.5, 0.7, 0.24)), 0.05); // eye slits
    }
    for (a, b) in [((-19.6, -9.0), (-16.0, -13.2)), ((9.6, 19.8), (14.2, 17.0))] {
        f.apply_each(&bones::bone(cfg, zz(a.0, a.1, 0.7), zz(b.0, b.1, 0.8), 0.5, 0.8));
    }
    for (x, y, r) in [(-21.0, -3.6, 1.0), (20.6, 7.6, 1.2), (-14.8, 16.2, 1.5), (0.6, 22.0, 1.0), (21.4, -5.4, 0.9)] {
        f.add(boulder(zz(x, y, 0.2), v(r, r * 0.9, r * 0.8), &mut rng, 11), 0.15); // cinders
    }
    // embers' pits in the rock at the rim
    for i in 0..9 {
        let a = PI * (0.13 + 2.0 * f64::from(i) / 9.0);
        f.sub(Sphere(zz(22.6 * a.cos(), 22.6 * a.sin(), 0.6), 0.45), 0.05);
    }
    f.fill_voids();
    figure(on_base(cfg, f, diam, Style::Rocky, seed)?, &[("crown", crown)])
}

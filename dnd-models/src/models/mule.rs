//! Mule (#1087), Medium, 25 mm base: a pack mule turns round and finds a goblin in its basket. The stowaway has thrown the
//! provisions overboard, wears the basket's lid as a hat, lays a finger on its lips and offers a carrot; the mule has taken
//! the carrot between its lips and is thinking about it. Coordinates count z from the top of the base.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::biped::strap;
use crate::kits::deer::{grass, wren};
use crate::kits::goblin::{self, Mood};
use crate::kits::horse::horse_ops;
use crate::kits::loft::{self, cord, lock, tube, Loft};
use crate::kits::place::Local;
use crate::kits::props::scroll;
use crate::kits::rustic::basket_in;
use crate::kits::strips::rope;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Func, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

const SEED: u64 = 10_871;
/// Scale of the horse's trunk and legs, and where its middle stands.
const S: f64 = 0.86;
const Y0: f64 = -0.2;
/// Between the ears, and the way the face points: back past the left shoulder.
const POLL: V3 = v(1.3, -8.4, 24.2);
const FACE: V3 = v(0.8, 0.28, -0.53);
/// Middle of the bedroll and its radius; it lies along the back from y -2.9 to 4.5.
const ROLL: (V3, f64) = (v(0.0, 0.8, 18.7), 1.55);
/// Middle of the cask on the right side, its radius and half length.
const CASK: (V3, f64, f64) = (v(-5.9, 0.9, 12.4), 2.3, 3.4);
/// Foot of the goblin's basket, radius, height and flare.
const BASKET: (V3, f64, f64, f64) = (v(6.2, 1.3, 8.6), 2.2, 4.6, 0.12);

/// The head's frame: the face looks along local -y, x > 0 is the mule's left.
fn head_frame() -> Local {
    let y = -FACE.unit();
    let x = y.cross(UP).unit();
    Local::new(POLL, M3([x, y, x.cross(y)]), 0.9)
}

/// Trunk and legs, the neck bent round to the left, the long heavy head, brush mane and ears.
fn mule(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let (ops, dock) = horse_ops(0.0, 0.0, S, Y0);
    f.apply_ops(&ops);
    let rows = [
        (v(0.0, -5.8, 14.0), 2.6, 3.0, 3.3),
        (v(0.1, -7.6, 17.2), 2.05, 2.6, 2.6),
        (v(0.5, -8.4, 20.4), 1.7, 2.1, 2.1),
        (v(1.1, -8.3, 23.3), 1.45, 1.6, 1.6),
    ];
    // the crest turns with the head
    let n = 24;
    let neck = Loft::new(&rows, v(0.0, 1.0, 0.3), n)
        .roll(|i, _| v(0.0, 1.0, 0.3).lerp(v(-0.75, 0.6, 0.1), (i as f64 / (n - 1) as f64).powf(1.3)));
    f.add(neck.clone(), 1.1);

    let k = head_frame();
    f.apply_ops(&[
        add(k.ell([0.0, -1.05, 0.0], [1.55, 1.75, 1.5]), 0.7),
        add(k.ell([0.0, -2.6, -0.9], [1.5, 1.7, 1.7]), 0.7), // jowl
        add(k.cone([0.0, -1.8, 0.6], [0.0, -7.2, 0.15], 1.15, 0.92), 0.55),
        add(k.ell([0.0, -4.7, 0.72], [0.75, 2.3, 0.65]), 0.4), // Roman nose
        add(k.cone([0.0, -3.1, -1.2], [0.0, -7.5, -0.75], 0.9, 0.7), 0.55),
        add(k.ell([0.0, -7.9, -0.2], [1.12, 1.05, 1.08]), 0.4),
        // the parted lips
        add(k.ell([0.0, -8.0, -1.15], [0.72, 0.8, 0.45]), 0.2),
        sub(k.vine(&[[-0.95, -7.1, -0.85], [0.0, -9.0, -0.8], [0.95, -7.1, -0.85]], &[cfg.pick(0.14, 0.2); 3]), 0.05),
    ]);
    for x in [-1.0, 1.0] {
        f.sub(k.ell_r([0.66 * x, -8.55, 0.2], [0.26, 0.42, 0.34], rot(0.0, 0.0, 35.0 * x)), 0.08);
        // eye half shut: the ball in a shallow socket under a heavy lid
        let out = k.dir(x, -0.2, 0.32).unit();
        if let Some(p) = f.surface_point(k.p(0.0, -2.0, 0.2), out, 3.5) {
            let fwd = k.dir(0.0, -1.0, 0.0).perp(out);
            let above = k.dir(0.0, 0.0, 1.0).perp(out).perp(fwd);
            let m = M3([above.cross(out), above, out]);
            f.sub(Ellipsoid(p, v(0.72, 0.5, 0.3), m), 0.12);
            f.add(Sphere(p - out * 0.2, 0.46), 0.03);
            f.add(Ellipsoid(p + above * 0.3 - out * 0.05, v(0.8, 0.34, 0.45), m), 0.06);
            if !cfg.fdm {
                f.sub(Sphere(p + out * 0.28 - above * 0.12, 0.13), 0.02);
            }
        }
    }
    // ears: the right one straight up, the left one turned back to the goblin
    for (x, way, open) in [(-1.0, k.dir(-0.25, 0.6, 1.0), k.dir(-0.35, -1.0, 0.0)), (1.0, k.dir(0.75, 0.3, 0.75), k.dir(0.5, 0.2, -0.6))] {
        let d = way.unit();
        let a = k.p(0.72 * x, -0.1, 1.0);
        let b = open.perp(d).unit();
        let m = M3([b.cross(d), b, d]);
        f.add(Cone(a - d * 0.3, a + d * 1.0, 0.6, 0.62), 0.25);
        f.add(Ellipsoid(a + d * 2.2, v(0.92, 0.55, 2.5), m), 0.15);
        f.sub(Ellipsoid(a + d * 2.3 + b * 0.55, v(0.5, 0.36, 1.7), m), 0.08);
    }
    // brush mane, clipped short, and a forelock
    for i in 0..13 {
        let q = neck.station(0.24 + 0.74 * i as f64 / 12.0);
        let p = q.c + q.u * (q.r[1] - 0.35);
        let d = q.u + q.t * 0.35;
        f.add(lock(cfg, p, d, rng.uniform(1.35, 1.6), 0.62, q.t, q.u + q.t * 0.8, 0.42, 0.0), 0.12);
    }
    for x in [-0.4, 0.1, 0.5] {
        let (d, down) = (k.dir(0.2 * x, -0.8, 0.6), k.dir(0.4 * x, -1.0, -0.3));
        f.add(lock(cfg, k.p(x, 0.1, 1.2), d, rng.uniform(1.9, 2.3), 0.46, k.dir(1.0, 0.0, 0.0), down, 0.36, 0.03), 0.1);
    }
    if !cfg.fdm {
        // short coat, and the dark bars on the legs
        let hair = Noise3::new(0.5, SEED);
        f.ripple(0.3, |p| {
            let bars = if (4.0..8.0).contains(&p[2]) { 0.07 * (TAU * p[2] / 1.3).sin().max(0.0) } else { 0.0 };
            0.045 * hair.at(v(p[0] * 1.5, p[1] * 0.5, p[2] * 1.1)) - bars
        });
    }
    // breast strap and breeching: the surface met from the middle of the trunk, `a` degrees round from the front to the left
    let round = |f: &Field, c: V3, from: f64, to: f64| -> Vec<(V3, V3)> {
        let ray = |a: f64| {
            let d = v(a.to_radians().sin(), -a.to_radians().cos(), 0.0);
            f.surface_point(c, d, 9.0).map(|p| (p, d))
        };
        linspace(from, to, 25).filter_map(ray).collect()
    };
    let breast = round(f, v(0.0, -3.0, 13.4), -80.0, 80.0);
    strap(cfg, f, &breast, 0.85, 0.5, 0.06, false, 0, 0.0);
    let breech = round(f, v(0.0, 4.2, 13.0), 95.0, 265.0);
    strap(cfg, f, &breech, 0.85, 0.5, 0.06, false, 0, 0.0);
    // thin tail with a tuft at its end, swung against the left hock
    let bone = [dock, v(0.2, 10.8, 13.6), v(0.8, 10.7, 11.0), v(1.5, 10.2, 8.6)];
    f.add(tube(cfg, &bone, &[0.7, 0.58, 0.52, 0.55]), 0.2);
    for (x, len) in [(-0.35, 3.0), (0.05, 3.7), (0.45, 3.2)] {
        let p = v(1.35 + 0.6 * x, 10.25, 9.2);
        f.add(lock(cfg, p, v(0.25 + 0.4 * x, 0.12, -1.0), len, 0.62, v(1.0, 0.2, 0.0), v(0.1, -0.15, -1.0), 0.5, 0.05), 0.15);
    }
}

/// Halter, and the lead tied up round the neck.
fn halter(cfg: &Cfg, f: &mut Field) {
    let k = head_frame();
    let around = |f: &Field, y: f64, z: f64, a: f64| {
        let d = k.dir(a.to_radians().sin(), 0.0, a.to_radians().cos());
        f.surface_point(k.p(0.0, y, z), d, 3.0).map(|p| (p, d))
    };
    let nose: Vec<_> = linspace(0.0, 342.0, 20).filter_map(|a| around(f, -5.6, -0.2, a)).collect();
    strap(cfg, f, &nose, 0.7, 0.45, 0.05, true, 0, 0.0);
    for x in [-1.0, 1.0] {
        // from the noseband up the cheek, below the eye, to behind the ear
        let cheek: Vec<_> = linspace(0.0, 1.0, 9).filter_map(|t| around(f, -5.6 + 5.2 * t, -0.3, x * (95.0 - 25.0 * t + 18.0 * (PI * t).sin()))).collect();
        strap(cfg, f, &cheek, 0.7, 0.45, 0.05, false, 0, 0.0);
        if let Some((p, d)) = around(f, -5.6, -0.3, 95.0 * x) {
            f.add(Ring(p + d * 0.2, d, 0.55, cfg.pick(0.3, 0.5)), 0.04);
        }
    }
    let (c, m) = (v(0.3, -8.0, 19.0), rot(12.0, 4.0, 0.0));
    let ray = |a: f64| f.surface_point(c, m * v(a.sin(), -a.cos(), 0.0), 4.0).map(|p| p + (p - c).unit() * 0.2);
    let mut line: Vec<V3> = (0..32).filter_map(|i| ray(TAU * f64::from(i) / 32.0)).collect();
    line.extend(line.first().copied());
    let knot = line[4];
    rope(cfg, f, &line, 0.42);
    f.add(Sphere(knot, 0.75), 0.1);
    let end = knot + v(0.25, -0.1, -2.4);
    f.add(tube(cfg, &[knot, knot.lerp(end, 0.5) + v(0.1, -0.1, 0.0), end], &[0.42, 0.42, 0.55]), 0.06);
}

/// Blanket, crossed pack saddle, bedroll with a scolding wren on it, cask, and the ropes that hold everything.
fn load(cfg: &Cfg, f: &mut Field) {
    // the blanket is the trunk itself, 0.45 mm thicker, with woven stripes
    let stripes = cfg.pick(0.12, 0.0);
    f.map_box(v(-6.0, -3.4, 9.6), v(6.0, 5.2, 20.0), |p, d| {
        let edge = |a: f64| (a / 0.2).clamp(0.0, 1.0);
        let t = edge(p[1] + 3.3) * edge(5.1 - p[1]) * edge(p[2] - 9.8);
        let near = ((p[1] + 2.6).abs()).min((p[1] - 4.4).abs());
        d - t * (0.45 - stripes * (1.0 - near / 0.2).max(0.0))
    });
    for y in [-3.5, 5.1] {
        for x in [-1.0, 1.0] {
            let (a, b) = (v(-2.4 * x, y + 0.2 * x, 15.7), v(2.0 * x, y + 0.2 * x, 20.7));
            f.add(Cuboid((a + b) / 2.0, v(0.6, 0.42, (b - a).len() / 2.0), 0.15, loft::facing(b - a)), 0.05);
        }
        // the pin where the bars cross
        f.add(Ellipsoid(v(0.0, y, 18.4), v(0.42, 0.85, 0.42), M3::ID), 0.05);
    }
    let (c, r) = ROLL;
    let spiral = cfg.pick(0.28, 0.2);
    let bedroll = move |p: V3| {
        let q = p - c;
        let (rr, a) = (q[0].hypot(q[2]), q[2].atan2(q[0]) / TAU);
        let turn = (rr / 0.62 - a).rem_euclid(1.0);
        let groove = if rr < r - 0.25 { spiral * (1.0 - (turn - 0.5).abs() / 0.24).max(0.0) } else { 0.0 };
        // drawn in where the ropes go round
        let waist = [-1.4, 1.8].map(|y| 0.18 * (-((q[1] - y) / 0.5).powi(2)).exp()).iter().sum::<f64>();
        (rr - r + waist).max(q[1].abs() - 3.7 + groove) * 0.8
    };
    let e = v(r + 0.1, 3.8, r + 0.1);
    f.add(Func(bedroll, c - e, c + e), 0.08);

    let (c, r, half) = CASK;
    let bulge = move |y: f64| r - 0.32 * (y / half).powi(2);
    let cask = move |p: V3| {
        let q = p - c;
        let (rr, a) = (q[0].hypot(q[2]), q[2].atan2(q[0]));
        let joint = 0.12 * (1.0 - (6.5 * a).sin().abs() / 0.22).max(0.0);
        let rim = bulge(q[1]) - 0.42;
        // the heads lie a little inside the ends of the staves
        let depth = if rr < rim { 0.4 } else { 0.0 };
        (rr - bulge(q[1]) + joint).max(q[1].abs() - half + depth) * 0.75
    };
    let e = v(r + 0.1, half + 0.1, r + 0.1);
    f.add(Func(cask, c - e, c + e), 0.05);
    let along = v(0.0, 1.0, 0.0);
    for y in [-2.75, 2.75] {
        f.add(Ring(c + along * y, along, bulge(y) + 0.02, cfg.pick(0.27, 0.42)), 0.04);
    }
    // tap at the front, bung on the outside
    let tap = c + v(0.0, -half + 0.2, -1.0);
    f.add(Cone(tap, tap - along * 1.1, 0.45, 0.42), 0.06);
    f.add(Cone(tap - along * 0.75 - UP * 0.55, tap - along * 0.75 + UP * 0.75, cfg.pick(0.32, 0.5), cfg.pick(0.32, 0.5)), 0.05);
    f.add(Sphere(c + v(-r + 0.05, 0.0, 0.35), 0.5), 0.05);

    for y in [-0.6, 2.6] {
        let t = 0.4;
        f.add(Ring(v(c[0], y, c[2]), along, bulge(y - c[1]) + 0.12, cfg.pick(t, 0.52)), 0.05);
        let over = [
            v(-5.0, y, 14.6),
            v(-3.0, y, 16.6),
            v(-1.75, y, 18.6),
            v(-1.15, y, 19.95),
            v(0.0, y, 20.3),
            v(1.15, y, 19.95),
            v(1.75, y, 18.6),
            v(2.7, y, 16.4),
            v(4.0, y, 13.3),
        ];
        rope(cfg, f, &loft::curve(&over, 40), t);
    }
    f.apply_ops(&wren(cfg, v(0.1, 1.0, 20.0), v(0.75, -0.65, 0.0)));
}

/// The basket on the left side and the goblin in it, under the lid.
fn stowaway(cfg: &Cfg, f: &mut Field) {
    let (foot, r, h, flare) = BASKET;
    f.apply_ops(&basket_in(cfg, &Local::new(foot, M3::ID, 1.0), r, h, flare));
    // trunk in a rough shirt, open at the neck
    f.add(Ellipsoid(v(6.2, 1.7, 12.6), v(1.75, 1.4, 2.3), M3::ID), 0.1);
    f.add(Cone(v(6.2, 1.6, 14.0), v(6.3, 1.2, 15.8), 0.95, 0.85), 0.3);
    f.add(Ring(v(6.2, 1.55, 14.5), v(0.05, -0.25, 1.0).unit(), 1.0, cfg.pick(0.32, 0.5)), 0.1);

    let k = Local::new(v(6.3, 1.0, 16.8), rot(0.0, 0.0, 12.0) * rot(-14.0, 0.0, 0.0), 0.85);
    f.apply_ops(&goblin::head_ears(cfg, &k, Mood::Grin, [[3.0, 0.9, 0.9], [3.7, 0.9, 0.5]]));
    // the lid: rings of wound straw, pushed back off the brow, with its loop
    let l = Local::new(k.p(0.0, 0.75, 2.1), k.r * rot(-10.0, 0.0, 0.0), 1.0);
    let rings = cfg.pick(0.13, 0.0);
    let lid = move |p: V3| {
        let q = l.local(p);
        let rr = q[0].hypot(q[1]);
        let coil = rings * ((TAU * rr / 0.72).cos() + 0.6 * (9.0 * q[1].atan2(q[0]) + 4.0 * rr).cos());
        let (a, b) = (rr - 2.35, (q[2] + 0.05 * rr * rr - 0.15).abs() - 0.2);
        ((a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0)) - 0.3 - 0.5 * coil) * 0.75
    };
    let e = V3::splat(2.95);
    f.add(Func(lid, l.c - e, l.c + e), 0.08);
    f.add(Ring(l.p(0.0, 0.0, 0.7), l.dir(0.0, 1.0, 0.0), 0.6, cfg.pick(0.32, 0.5)), 0.08);

    // right hand: a finger on the lips
    let fist = k.p(0.15, -2.75, -3.35);
    let elbow = v(4.5, -0.3, 13.2);
    f.add(cord(&[v(4.9, 1.6, 13.8), elbow], &[0.78, 0.62]), 0.25);
    f.add(cord(&[elbow, fist + v(-0.5, 0.2, -0.3)], &[0.6, 0.46]), 0.12);
    f.add(k.ell([0.15, -2.7, -3.3], [0.85, 0.62, 0.7]), 0.12);
    for i in 0..3 {
        // the other fingers folded, their knuckles outward
        let z = -3.15 - 0.36 * f64::from(i);
        f.add(k.cone([-0.35, -3.2, z], [0.6, -3.15, z], cfg.pick(0.27, 0.4), cfg.pick(0.27, 0.4)), 0.05);
    }
    let t = cfg.pick(0.33, 0.55);
    f.add(k.vine(&[[0.3, -2.95, -3.0], [0.2, -2.85, -1.9], [0.05, -2.4, -0.95]], &[t * 1.1, t, 0.85 * t]), 0.05);

    // left hand: the carrot, its point between the mule's lips
    let (butt, tip) = (v(8.8, -2.7, 16.5), head_frame().p(0.3, -8.4, -0.75));
    let axis = (tip - butt).unit();
    f.add(Cone(butt, tip, 0.78, 0.42), 0.04);
    if !cfg.fdm {
        for (t, a) in [(0.42, 0.4), (0.55, 2.3), (0.68, 1.0), (0.8, 3.4)] {
            let m = loft::facing(axis);
            let r = 0.78 - 0.36 * t;
            let at = |a: f64| butt.lerp(tip, t) + m * v(f64::cos(a), f64::sin(a), 0.0) * r;
            f.sub(cord(&[at(a), at(a + 0.6), at(a + 1.2)], &[0.08, 0.11, 0.08]), 0.02);
        }
    }
    for (x, z) in [(-0.5, 0.1), (0.1, -0.35), (0.6, 0.25)] {
        let d = v(0.2 + 0.5 * x, 0.65, -0.35 + z);
        f.add(lock(cfg, butt - axis * 0.3, d, 2.1, 0.5, v(1.0, 0.0, 0.4), v(0.1 * x, 0.4, -1.0), 0.4, 0.06), 0.1);
    }
    let held = butt + axis * 0.95;
    let back = v(0.9, 0.15, -0.45).perp(axis).unit();
    f.apply_ops(&goblin::grip_hand_ops(cfg, held, axis, back, 0.7, 1.0, 215.0));
    let wrist = held + back * 1.4 - axis * 0.2;
    let elbow = v(9.5, -0.4, 13.9);
    f.add(cord(&[v(7.6, 1.6, 13.8), elbow], &[0.78, 0.62]), 0.25);
    f.add(cord(&[elbow, elbow.lerp(wrist, 0.4) + back * 0.1, wrist], &[0.6, 0.6, 0.44]), 0.12);
    // frayed ends of the sleeves
    for (a, b) in [(v(4.9, 1.6, 13.8), v(4.5, -0.3, 13.2)), (v(7.6, 1.6, 13.8), elbow)] {
        f.add(Ring(a.lerp(b, 0.72), (b - a).unit(), 0.62, cfg.pick(0.3, 0.45)), 0.06);
    }
}

/// Trodden earth with the thrown-out provisions under the basket: a loaf, onions, a map; stones and grass.
fn ground(cfg: &Cfg, g: &mut Field, r_top: f64, rng: &mut Rng) {
    let (n1, n2) = (Noise2::new(3.6, SEED), Noise2::new(0.8, SEED + 1));
    loft::ground(g, r_top, |x, y| {
        // hoofprints behind and between the legs
        let print = |a: f64, b: f64| -0.22 * (-(((x - a).hypot(y - b) - 0.8) / 0.3).powi(2)).exp();
        0.42 + 0.16 * n1.at(x, y) + 0.06 * n2.at(x, y) + print(-1.0, 2.6) + print(1.6, -1.6) + print(-5.6, 6.6)
    });
    let l = Local::new(v(7.6, 4.2, 1.15), rot(0.0, 0.0, 35.0), 1.0);
    g.add(l.ell([0.0, 0.0, 0.0], [2.0, 1.15, 0.95]), 0.05);
    for x in [-0.9, 0.0, 0.9] {
        g.sub(l.vine(&[[x - 0.25, -0.75, 0.85], [x, 0.0, 1.0 - 0.12 * x * x], [x + 0.25, 0.75, 0.85]], &[0.16, 0.22, 0.16]), 0.08);
    }
    for (x, y, r, a) in [(9.3, 0.2, 1.05, 0.5), (6.6, 0.4, 0.95, 2.4), (8.1, -2.4, 1.0, 4.4)] {
        // onions lying on their sides, with shoot and roots
        let d = v(f64::cos(a), f64::sin(a), 0.3).unit();
        let c = v(x, y, 0.35 + 0.8 * r);
        g.add(Ellipsoid(c, v(r, r, 0.85 * r), loft::facing(d)), 0.06);
        g.add(cord(&[c + d * (0.6 * r), c + d * (1.15 * r), c + d * (1.7 * r) - UP * 0.2], &[0.55, 0.36, cfg.pick(0.3, 0.45)]), 0.15);
    }
    g.apply_ops(&scroll(cfg, v(4.6, -6.3, 0.95), v(8.0, -5.2, 0.95), 0.68));
    for (x, y, r) in [(-7.6, -5.8, 1.2), (-9.0, 3.4, 0.9), (-6.3, -7.6, 0.7), (4.6, 9.2, 0.8)] {
        let [a, b, c]: [f64; 3] = std::array::from_fn(|_| rng.uniform(-25.0, 25.0));
        g.add(Cuboid(v(x, y, 0.4), v(r, r * 0.85, r * 0.75), 0.25, rot(a, b, c)), 0.08);
    }
    for (x, y) in [(-8.6, -1.0), (-0.2, -9.5), (-5.2, 7.9), (9.0, -4.4)] {
        g.apply_ops(&grass(cfg, v(x, y, 0.2), rng));
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    let mut rng = Rng::new(SEED);
    let (r, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r, -r, -0.6), v(r, r, 32.0), cfg.vox(0.088));
    let mut g = f.like();
    mule(cfg, &mut f, &mut rng);
    halter(cfg, &mut f);
    load(cfg, &mut f);
    stowaway(cfg, &mut f);
    ground(cfg, &mut g, r_top, &mut rng);
    // between the ears, not their tips
    let top = head_frame().p(0.0, -0.6, 1.5)[2];
    figure(loft::finish(cfg, f, &g, DIAM)?, &[("top", top)])
}

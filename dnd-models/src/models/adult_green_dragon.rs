//! Adult Green Dragon (#1039), Huge, on the 50 mm base: `kits::great_dragon` with the green dragon's head. It stands in the forest with a
//! forefoot on the stump of a tree. The woodcutter's axe is still in the wood; of the woodcutter only the boots are left.
use crate::bases::Style;
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::bones::plain_skull;
use crate::kits::common::leaf;
use crate::kits::dragon_heads::Color;
use crate::kits::foliage::bowed_leaf;
use crate::kits::folk::{boulder, curve, hoop, shoe};
use crate::kits::fungi::{bracket, toadstool};
use crate::kits::great_dragon::{adult_pose, build as dragon, up, REST};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Func, Op, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::TAU;

/// Middle and radius of the stump.
const STUMP: ([f64; 2], f64) = ([-5.4, -10.6], 3.9);

/// The stump: bark, roots, the cut level under the foot, with growth rings and a crack.
fn stump(cfg: &Cfg) -> Vec<Op> {
    let ([x0, y0], r0) = STUMP;
    let zero = up(0.0, 0.0, 0.0)[2];
    let n = Noise3::new(1.8, 10391);
    let ring = cfg.pick(0.12, 0.16);
    let wood = move |p: V3| {
        let (x, y, z) = (p[0] - x0, p[1] - y0, p[2] - zero);
        let (r, w) = (x.hypot(y), x.atan2(-y));
        let root = 1.9 * (-(z.max(0.0)) / 1.5).exp() * (0.5 + 0.5 * (5.0 * w + 0.6).cos()).powf(1.5);
        let bark = 0.2 * (17.0 * w + 0.6 * (0.9 * z).sin()).sin() + 0.2 * n.at(p);
        let side = r - (r0 + root + bark);
        let cut = z - REST + ring * (0.5 + 0.5 * (TAU * (r + 0.2 * n.at(v(p[0], p[1], 0.0))) / 0.85).cos());
        (0.7 * side).max(cut)
    };
    let e = r0 + 2.7;
    let mut o = vec![add(Func(wood, up(x0 - e, y0 - e, -0.6), up(x0 + e, y0 + e, REST + 0.2)), 0.0)];
    // crack from the left edge toward the middle
    o.push(sub(Cone(up(x0 + 4.4, y0 - 0.4, REST), up(x0 + 1.5, y0 - 0.1, REST), 0.4, 0.12), 0.06));
    // splinters where the tree broke off, right of the foot
    for (dx, dy, h) in [(-3.3, 0.4, 1.5), (-3.2, 1.2, 2.3), (-2.8, 1.9, 1.6), (-2.3, 2.5, 2.0)] {
        o.push(add(Cone(up(x0 + dx, y0 + dy, REST - 0.8), up(x0 + 1.05 * dx, y0 + 1.03 * dy, REST + h), 0.62, cfg.tip(0.2)), 0.12));
    }
    let on = |deg: f64, z: f64| {
        let (s, c) = f64::to_radians(deg).sin_cos();
        (up(x0 + (r0 + 0.1) * s, y0 - (r0 + 0.1) * c, z), v(s, -c, 0.0))
    };
    for (deg, z, w) in [(-24.0, 3.7, 1.3), (-8.0, 2.6, 1.6), (-32.0, 1.7, 1.2), (-96.0, 3.2, 1.5)] {
        let (p, out) = on(deg, z);
        o.extend(bracket(p, out, w, cfg.pick(0.4, 0.5)));
    }
    o
}

/// The axe: its edge in the left rim of the stump, the haft up to the left.
fn axe(cfg: &Cfg) -> Vec<Op> {
    let ([x0, y0], _) = STUMP;
    let (a, d) = (up(x0 + 2.6, y0 + 1.3, REST + 0.7), v(0.8, -0.34, 0.5).unit());
    // the edge points down into the wood
    let e = (-UP).perp(d).unit();
    let m = M3([d, e, d.cross(e)]);
    let r = cfg.r_haft(0.42);
    let end = a + d * 6.6;
    let t = cfg.pick(0.32, 0.45);
    vec![
        add(curve(&[a - d * 1.0, a + d * 3.0 + UP * 0.2, end], &[r]), 0.05),
        add(Sphere(end, 1.35 * r), 0.1),
        add(Cuboid(a - e * 0.35, v(0.8, 0.75, 0.6), 0.15, m), 0.08),
        add(Cuboid(a + e * 0.8, v(0.85, 1.0, t), 0.12, m), 0.1),
        // the bit flares toward its edge
        add(Cone(a + e * 1.7 - d * 1.15, a + e * 1.7 + d * 1.15, t, t), 0.15),
    ]
}

/// The boots, side by side, and the woodcutter's hat gone flat.
fn boots(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (x, y, d) in [(2.0, -13.4, v(-0.12, -1.0, 0.0)), (4.7, -13.8, v(0.3, -1.0, 0.0))] {
        let a = up(x, y, 1.15);
        o.extend(shoe(a, d, 1.0));
        // empty leg, a cuff at its top
        let top = a + UP * 2.6 - d * 0.1;
        o.push(add(Cone(a, top, 1.02, 1.12), 0.15));
        o.push(add(hoop(top, UP, 0.98, 0.36), 0.08));
        o.push(sub(Cone(a + UP * 0.9, top + UP * 1.6, 0.55, 0.78), 0.06));
        for z in [0.4, 1.0] {
            let q = a + d * 0.98 + UP * z;
            let s = v(0.5, 0.0, 0.0);
            o.push(add(Cone(q - s, q + s, cfg.r_feature(0.2), cfg.r_feature(0.2)), 0.06));
        }
    }
    o
}

/// Plant with broad leaves that rise from one root.
fn plant(cfg: &Cfg, x: f64, y: f64, n: usize, ln: f64, seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let c = up(x, y, 0.0);
    let mut o = vec![add(Ellipsoid(c, v(1.0, 1.0, 0.8), M3::ID), 0.2)];
    for i in 0..n {
        let a = TAU * (i as f64 + rng.uniform(-0.2, 0.2)) / n as f64;
        let d = v(a.cos(), a.sin(), rng.uniform(0.7, 1.5)).unit();
        let ln = ln * rng.uniform(0.8, 1.1);
        o.push(add(bowed_leaf(cfg, c + UP * 0.3, d, UP, ln), 0.08));
        // stalk under the midrib
        o.push(add(Cone(c, c + d * (0.55 * ln), 0.5, cfg.r_feature(0.34)), 0.12));
    }
    o
}

/// Forest floor: plants, toadstools, a skull grown over, stones and a root across the moss.
fn forest(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    for (i, (x, y, n, ln)) in [(-12.4, 7.6, 8, 5.4), (-14.8, 1.4, 7, 4.4), (-7.6, 13.4, 7, 4.6), (12.2, 4.6, 6, 3.8)].into_iter().enumerate() {
        o.extend(plant(cfg, x, y, n, ln, 10392 + i as u64));
    }
    let h = up(0.0, 0.0, 0.0)[2];
    for (x, y, tall, r, lean) in [(-12.6, -5.6, 3.6, 1.7, (-0.4, -0.3)), (-14.6, -7.2, 2.4, 1.2, (-0.5, 0.0)), (-11.2, -4.2, 2.2, 1.1, (0.3, 0.3)), (9.6, -12.8, 2.8, 1.5, (0.3, -0.3)), (8.0, -14.8, 1.9, 1.1, (-0.2, -0.3)), (-9.6, 10.0, 2.6, 1.4, (0.0, 0.3))] {
        o.extend(toadstool(cfg, x, y, h, tall, r, lean));
    }
    o.extend(plain_skull(cfg, up(-1.8, -17.8, 0.9), rot(-10.0, 8.0, -14.0), 0.62, None));
    // fallen leaves
    for (x, y, deg) in [(6.8, -11.2, 250.0f64), (2.8, -17.4, 190.0), (-11.8, -13.2, 130.0), (-13.4, -10.8, 20.0), (-9.4, 6.2, 310.0)] {
        let (s, c) = deg.to_radians().sin_cos();
        o.extend(leaf(cfg, up(x, y, 0.2), v(0.12 * c, -0.14, 1.0), v(c, s, 0.05), 1.15));
    }
    let r = cfg.r_haft(0.42);
    o.push(add(curve(&[up(-4.4, -18.0, 0.0), up(-3.0, -17.8, 1.2), up(-1.8, -17.3, 2.2), up(-0.6, -17.2, 1.2), up(0.6, -18.2, 0.0)], &[r]), 0.1));
    for (i, (x, y, r)) in [(-16.0, -2.6, 1.4), (-3.4, 16.4, 1.5), (12.6, 0.6, 1.4)].into_iter().enumerate() {
        o.push(add(boulder(up(x, y, 0.4), v(1.2 * r, r, 0.9 * r), rot(0.0, 10.0, 55.0 * i as f64), 10400 + i as u64), 0.1));
    }
    o.push(add(curve(&[up(-17.6, 4.8, 0.0), up(-14.8, 5.0, 0.7), up(-11.2, 4.0, 0.3), up(-9.0, 5.0, -0.3)], &[0.6, 0.75, 0.65, 0.5]), 0.25));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut scene = stump(cfg);
    scene.extend(axe(cfg));
    scene.extend(boots(cfg));
    scene.extend(forest(cfg));
    dragon(cfg, Color::Green, 10390, &adult_pose().flat().look(1.4, 24.0, 10.0, 28.0), Style::Earth, &scene, &[])
}

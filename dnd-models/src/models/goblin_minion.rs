//! Goblin Minion (#1059), Small, 25 mm base: the least of the warband, wearing a saucepan and very sure of itself.
use crate::bases::base_dims;
use crate::geom::{basis, interp, linspace, rot, v, M3, UP, V3};
use crate::kits::loft::{self, cord, facing, grip, muscle, round, Loft, Row};
use crate::kits::props::{cyl, ring};
use crate::noise::{Noise2, Noise3};
use crate::sdf::{rod, Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

/// Long ear: a cupped leaf with a rolled rim.
fn ear(cfg: &Cfg, f: &mut Field, k: &Local, x: f64, torn: bool) {
    let (b, m, t) = (k.p(v(x * 2.0, 0.4, 0.1)), k.p(v(x * 4.2, 1.1, 0.9)), k.p(v(x * 6.6, 2.3, if torn { 0.7 } else { 1.7 })));
    let up = k.r * v(0.0, 0.15, 1.0);
    let (th, tip) = (cfg.pick(0.42, 0.52), cfg.pick(0.3, 0.5));
    let leaf: [Row; 5] = [
        (b, th * 1.3, 0.9, 0.9),
        (b * 0.6 + m * 0.4, th * 1.1, 1.3, 1.35),
        (m, th, 1.05, 1.1),
        (m * 0.45 + t * 0.55, th, 0.7, 0.65),
        (t, th * 0.85, tip, tip),
    ];
    f.add(Loft::new(&leaf, up, 16).blade(0.0), 0.2);
    let front = k.r * v(x * 0.25, -1.0, 0.1).unit();
    let mut cup = [0, 1, 2, 3].map(|i| (leaf[i].0 + front * cfg.pick(0.62, 0.8), 0.42, leaf[i].2 * 0.55, leaf[i].3 * 0.5));
    cup[0].0 = cup[0].0 + front * 0.1;
    f.sub(Loft::new(&cup, up, 12), 0.12);
    if torn {
        for &(q, r) in cfg.choose(&[(0.5, 0.5), (0.78, 0.36)][..], &[(0.5, 0.5)]) {
            f.sub(Sphere(b.lerp(t, q) + up * (1.5 - 0.9 * q), r), 0.08);
        }
    }
}

fn head(cfg: &Cfg, f: &mut Field, k: &Local) {
    let c = |a: V3, b: V3, ra: f64, rb: f64| k.cone(a, b, ra, rb);
    let line = |x: f64, pts: [(f64, f64, f64); 3]| pts.map(|(a, y, z)| k.p(v(x * a, y, z)));
    f.add(k.ball(v(0.0, 0.3, 0.6), v(2.45, 2.5, 2.2)), 0.3);
    f.add(k.ball(v(0.0, -0.9, -0.4), v(2.0, 1.6, 1.1)), 0.4);
    f.add(k.ell(v(0.0, -0.75, -2.15), v(1.55, 1.5, 0.75), rot(16.0, 0.0, 0.0)), 0.35); // dropped jaw
    f.add(k.ball(v(0.0, -2.0, -2.6), v(0.75, 0.6, 0.5)), 0.25);
    for x in [-1.0, 1.0] {
        f.add(c(v(x * 1.6, 0.1, -0.6), v(x * 1.25, -0.6, -2.0), 0.75, 0.6), 0.3);
        f.add(k.ball(v(x * 1.5, -1.35, -0.25), v(0.75, 0.65, 0.5)), 0.2);
    }
    f.sub(k.ball(v(0.0, -1.9, -1.45), v(1.2, 1.5, 0.68)), 0.12); // mouth
    f.add(k.ell(v(0.0, -1.3, -1.95), v(0.65, 1.3, 0.3), rot(8.0, 0.0, 0.0)), 0.1); // tongue
    let lip: Vec<V3> =
        linspace(0.0, TAU, 15).map(|a| k.p(v(1.35 * a.cos(), -1.35 - 1.05 * a.sin().abs().powf(0.8), -1.4 + 0.78 * a.sin()))).collect();
    f.add(cord(&lip, &[0.24 * k.s; 15]), 0.1);
    let r = cfg.pick(0.26, 0.44);
    let upper = cfg.choose(&[(-0.75, -0.85, -1.4), (0.1, -0.72, -1.12), (0.8, -0.8, -1.5)][..], &[(-0.75, -0.8, -1.35), (0.75, -0.8, -1.35)]);
    for &(x, z0, z1) in upper {
        f.add(c(v(x, -2.1, z0), v(x * 1.05, -2.2, z1), r * 1.2, r * 0.75), 0.04);
    }
    for &(x, z1) in cfg.choose(&[(-0.6, -1.4), (0.05, -1.75), (0.65, -1.25)][..], &[(-0.55, -1.45)]) {
        f.add(c(v(x, -2.15, -2.1), v(x * 1.1, -2.35, z1), r * 1.2, r * 0.75), 0.04);
    }
    // eyes under an angry brow
    for x in [-1.0, 1.0] {
        f.sub(k.ball(v(x * 0.95, -2.2, 0.35), v(0.7, 0.55, 0.5)), 0.15);
        f.add(k.sphere(v(x * 0.92, -1.75, 0.35), 0.58), 0.02);
        if !cfg.fdm {
            f.sub(k.sphere(v(x * 0.86, -2.36, 0.32), 0.15), 0.03);
        }
        f.add(cord(&line(x, [(0.25, -2.35, 0.55), (0.95, -2.35, 0.95), (1.75, -1.65, 1.2)]), &[0.36, 0.38, 0.26].map(|r| r * k.s)), 0.1);
        f.add(cord(&line(x, [(0.45, -2.15, -0.05), (1.0, -2.15, -0.2), (1.5, -1.75, 0.05)]), &[0.15, 0.2, 0.15].map(|r| r * k.s)), 0.08);
    }
    let nose = [
        (k.p(v(0.0, -2.0, 0.6)), 0.42, 0.4, 0.4),
        (k.p(v(0.0, -2.85, 0.25)), 0.45, 0.42, 0.42),
        (k.p(v(0.0, -3.6, -0.35)), 0.46, 0.44, 0.44),
        round(k.p(v(0.05, -3.75, -1.0)), cfg.pick(0.28, 0.45)),
    ];
    f.add(Loft::new(&nose, k.r * UP, 12).cap(1.0), 0.15);
    for x in [-1.0, 1.0] {
        f.add(k.ball(v(x * 0.45, -2.6, -0.25), v(0.34, 0.45, 0.3)), 0.1);
    }
    f.add(k.sphere(v(0.42, -3.0, 0.35), 0.24), 0.06); // wart
    ear(cfg, f, k, 1.0, false);
    ear(cfg, f, k, -1.0, true);
}

/// Saucepan worn upside down: rim, rivets, a dent and the handle out behind. Returns the height of its bottom.
fn pan(cfg: &Cfg, f: &mut Field, k: &Local) -> f64 {
    let m = Local { c: k.p(v(0.1, 0.35, 1.25)), r: k.r * rot(-9.0, 13.0, 0.0), s: k.s };
    f.add(cyl(&m, 0.0, 2.9, 2.85, 2.6, 0.35), 0.03);
    f.add(ring(&m, 0.1, 2.85, 0.36, 0.0, 0.0, 1.0), 0.05);
    f.sub(m.ball(v(1.5, -2.3, 2.2), v(0.9, 0.75, 0.8)), 0.3);
    f.sub(m.ball(v(-0.6, 0.2, 3.25), v(1.1, 1.0, 0.5)), 0.3);
    let handle = [(v(0.7, 2.4, 1.1), 0.7, 0.4), (v(1.1, 4.2, 1.5), 0.5, 0.4), (v(1.5, 6.4, 2.3), 0.72, 0.42)];
    f.add(Loft::new(&handle.map(|(q, w, t)| (m.p(q), w, t, t)), m.r * UP, 12), 0.08);
    if !cfg.fdm {
        f.sub(rod(m.p(v(1.42, 5.9, 0.8)), m.p(v(1.42, 5.9, 3.6)), 0.3), 0.03);
    }
    for x in [0.2, 1.2] {
        f.add(m.sphere(v(x, 2.75, 1.15), 0.3), 0.04);
    }
    m.p(UP * 2.9)[2]
}

/// Bare foot with four clawed toes (three on FDM), sole at height z.
fn foot(cfg: &Cfg, f: &mut Field, ankle: V3, yaw: f64, z: f64) {
    let k = Local { c: v(ankle[0], ankle[1], z), r: rot(0.0, 0.0, yaw), s: 1.0 };
    f.add(k.ball(v(0.0, 0.35, 0.5), v(0.65, 0.8, 0.6)), 0.3);
    f.add(k.ball(v(0.0, -0.9, 0.5), v(0.95, 1.3, 0.5)), 0.35);
    for u in linspace(-1.0, 1.0, cfg.choose(4, 3)) {
        let r = cfg.pick(0.34, 0.5);
        let a = k.p(v(0.68 * u, -1.6, 0.5));
        let b = k.p(v(1.05 * u, -2.55 + 0.25 * u.abs(), 0.42));
        f.add(cord(&[a, (a + b) / 2.0 + UP * 0.2, b], &[r, r * 1.08, r]), 0.1);
        f.add(Cone(b, k.p(v(1.15 * u, -3.1 + 0.25 * u.abs(), 0.2)), r * 0.75, cfg.pick(0.2, 0.42)), 0.04);
    }
}

/// Great helm lying in the mud: flat top, brow band, cross over the face, eye slits and breaths.
fn helm(cfg: &Cfg, f: &mut Field, k: &Local) {
    f.add(cyl(k, -0.8, 4.0, 2.75, 2.45, 0.3), 0.03);
    f.add(ring(k, 2.7, 2.55, 0.32, 0.0, 0.0, 1.0), 0.05);
    f.add(k.cuboid(v(0.0, -2.62, 1.6), v(0.42, 0.3, 2.3), 0.12, M3::ID), 0.05);
    for x in [-1.0, 1.0] {
        let a: f64 = x * 0.5;
        f.sub(k.cuboid(v(2.6 * a.sin(), -2.6 * a.cos(), 2.05), v(0.72, 0.5, 0.2), 0.08, rot(0.0, 0.0, a.to_degrees())), 0.03);
        for q in [0.38, 0.65, 0.92].map(|q: f64| x * q) {
            for z in cfg.choose(&[0.45, 1.05][..], &[]) {
                f.sub(k.sphere(v(2.72 * q.sin(), -2.72 * q.cos(), *z), 0.17), 0.02);
            }
        }
    }
    for i in 0..10 {
        let q = TAU * f64::from(i) / 10.0 + 0.3;
        f.add(k.sphere(v(2.55 * q.cos(), 2.55 * q.sin(), 3.35), cfg.pick(0.24, 0.34)), 0.03);
    }
}

/// Pot lid carried by its strap: turned rings, a knob and a bite out of the edge.
fn lid(cfg: &Cfg, f: &mut Field, c: V3, normal: V3) {
    let m = Local { c, r: facing(normal), s: 1.0 };
    f.add(cyl(&m, -0.35, 0.35, 3.3, 3.3, 0.2), 0.03);
    f.add(m.ball(v(0.0, 0.0, 0.2), v(2.7, 2.7, 0.75)), 0.1);
    f.add(ring(&m, 0.05, 3.25, 0.45, 0.0, 0.0, 1.0), 0.05);
    f.add(ring(&m, 0.62, 1.7, 0.24, 0.0, 0.0, 1.0), 0.08);
    f.add(m.cone(UP * 0.6, UP * 1.4, 0.5, 0.5), 0.12);
    f.add(m.ball(UP * 1.7, v(0.95, 0.95, 0.5)), 0.06);
    f.sub(m.sphere(v(2.9, 2.2, 0.0), 0.85), 0.1);
    if !cfg.fdm {
        // sword cuts
        for (a, b) in [((-2.3, 0.4), (-1.0, 1.7)), ((-0.8, -2.5), (0.9, -2.0))] {
            f.sub(rod(m.p(v(a.0, a.1, 0.85)), m.p(v(b.0, b.1, 0.95)), 0.2), 0.05);
        }
    }
}

fn dagger(cfg: &Cfg, f: &mut Field, g: V3, d: V3, up: V3) {
    f.add(rod(g - d * 1.7, g + d * 1.7, 0.46), 0.04);
    f.add(Sphere(g - d * 2.0, 0.72), 0.05);
    let m = Local { c: g + d * 1.9, r: basis(d, up), s: 1.0 };
    f.add(cord(&[m.p(v(0.0, -1.6, 0.35)), m.c, m.p(v(0.0, 1.6, 0.35))], &[0.42, 0.52, 0.42]), 0.05);
    let tip = cfg.pick(0.3, 0.45);
    let blade = [
        (m.c, 0.42, 0.85, 0.85),
        (m.p(UP * 1.6), 0.42, 0.95, 0.9),
        (m.p(UP * 3.4), 0.4, 0.8, 0.75),
        (m.p(v(0.0, 0.1, 5.4)), cfg.pick(0.32, 0.45), tip, tip),
    ];
    f.add(Loft::new(&blade, m.r.0[1], 14).cap(1.0), 0.03);
    f.add(m.cone(UP * 0.2, v(0.0, 0.05, 4.2), cfg.pick(0.46, 0.55), 0.36), 0.06);
    f.sub(m.sphere(v(0.0, 1.05, 2.5), 0.34), 0.04);
}

/// Hide jerkin over the chest, open down the front, with a ragged hem.
fn jerkin(seed: u64) -> impl Prim {
    let worn = Noise3::new(1.1, seed);
    let at = move |p: V3| {
        let [x, y, z] = p.0;
        let y0 = y - interp(z, &[8.0, 9.6, 11.4, 12.9], &[0.4, -0.1, -0.5, -0.8]);
        let w = interp(z, &[8.0, 9.6, 11.4, 12.3, 13.2], &[2.35, 2.4, 2.75, 2.5, 1.7]);
        let a = y0.atan2(x);
        let q = ((x / w).hypot(y0 / (w * 0.84)) - 1.0) * w * 0.84 - 0.1 * worn.at(p);
        let hem = 9.0 + 0.45 * (5.0 * a).sin() + 0.3 * (9.0 * a + 1.0).sin();
        let gap = 0.42 - (x + 0.12 * (z - 10.2)).abs() - (y + 1.0).clamp(0.0, 9.0);
        q.max(hem - z).max(gap).max(z - 13.0) * 0.85
    };
    Func(at, v(-3.1, -3.4, 8.0), v(3.1, 2.6, 13.2))
}

/// Mud, the fallen knight's helm and sword, toadstools, a snapped arrow and stones.
fn scenery(cfg: &Cfg, g: &mut Field, r_top: f64, seed: u64) {
    let (n1, n2) = (Noise2::new(2.6, seed), Noise2::new(0.8, seed + 1));
    loft::ground(g, r_top, |x, y| 0.4 + 0.32 * n1.at(x, y) + 0.12 * n2.at(x, y));
    helm(cfg, g, &Local { c: v(2.7, -4.7, 0.2), r: rot(0.0, 0.0, 14.0), s: 1.0 });
    g.add(Ellipsoid(v(4.6, -3.0, 0.1), v(3.0, 2.4, 0.9), M3::ID), 0.5);
    // sword standing in the mud behind
    let k = Local { c: v(-7.6, -4.6, 0.0), r: basis(v(-0.12, 0.1, 1.0), v(0.8, 0.5, 0.0)), s: 1.0 };
    g.add(Loft::new(&[(k.p(UP * -0.5), 0.42, 1.0, 1.0), (k.p(UP * 4.4), 0.46, 1.1, 1.1)], k.r.0[1], 8).cap(0.3), 0.05);
    g.add(k.cuboid(UP * 4.9, v(0.6, 2.6, 0.5), 0.2, M3::ID), 0.05);
    g.add(k.cone(UP * 5.2, UP * 8.0, 0.52, 0.5), 0.05);
    for i in 0..cfg.choose(4, 0) {
        g.add(ring(&k, 5.7 + 0.55 * f64::from(i), 0.5, 0.18, 0.0, 0.0, 1.0), 0.05);
    }
    g.add(k.ball(UP * 8.5, v(0.6, 0.9, 0.85)), 0.06);
    g.add(Ellipsoid(v(-7.6, -4.6, 0.1), v(2.0, 1.8, 0.8), M3::ID), 0.5);
    for (x, y, h, r) in [(5.6, 6.2, 3.0, 1.55), (7.5, 4.6, 2.0, 1.15), (4.0, 8.2, 1.7, 1.0), (-8.6, 4.6, 1.8, 1.1)] {
        // toadstool
        let t = v(x + 0.3, y, h);
        g.add(Cone(v(x, y, -0.2), t, 0.62, 0.5), 0.15);
        let cap = Ellipsoid(t, v(r, r, r * 0.85), M3::ID);
        g.add(Func(|p: V3| cap.at(p).max(t[2] - 0.15 - p[2]), t - v(r, r, 0.2), t + V3::splat(r)), 0.08);
        for a in [0.4f64, 2.3, 4.4] {
            g.add(Sphere(t + v(a.cos(), a.sin(), 1.0) * (0.62 * r), cfg.pick(0.25, 0.34) * r / 1.2), 0.05);
        }
    }
    g.add(rod(v(-1.6, -9.3, 0.55), v(-6.0, -8.3, 0.75), 0.45), 0.08); // snapped arrow
    for s in [-1.0, 1.0] {
        g.add(Cuboid(v(-5.4, -8.45, 0.9 + 0.35 * s), v(1.0, cfg.pick(0.3, 0.45), 0.55), 0.12, rot(s * 35.0, 0.0, -13.0)), 0.05);
    }
    for (x, y, r) in [(0.2, 9.4, 0.9), (-3.6, 8.2, 0.6), (9.6, -1.6, 0.8), (-10.0, 0.8, 0.65), (7.6, -7.4, 0.7)] {
        g.add(Ellipsoid(v(x, y, 0.35), v(r, r * 0.8, r * 0.7), M3::ID), 0.15);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (diam, seed) = (25.0, 1059);
    let (r_base, _, r_top) = base_dims(diam);
    // z = 0 is the base top
    let mut f = Field::new(v(-r_base, -r_base, -0.6), v(r_base, r_base, 25.0), cfg.vox(0.088));
    let mut ground = Field::new(f.lo, v(r_base, r_base, 25.0), f.h);
    let legs =
        [(v(1.3, 0.2, 7.4), v(3.4, -4.2, 8.4), v(2.7, -3.6, 5.2), 6.0, 3.95), (v(-1.3, 1.0, 7.2), v(-3.4, 0.4, 4.7), v(-4.4, 3.6, 1.6), -38.0, 0.3)];
    for (hip, knee, ankle, yaw, z) in legs {
        f.add(Loft::free(&[round(hip, 1.35), (hip * 0.55 + knee * 0.45, 1.2, 1.25, 1.25), round(knee, 0.88)], 12).cap(1.0), 0.35);
        let ax = (ankle - knee).unit();
        let back = (hip - knee).unit().perp(ax).unit();
        f.add(Cone(knee, ankle, 0.85, 0.6), 0.15);
        f.add(muscle(knee + ax * 0.2 + back * 0.35, knee + ax * 2.4 + back * 0.2, 0.75, 0.8, 0.6), 0.3);
        f.add(Sphere(knee - back * 0.45, 0.62), 0.2);
        for (j, tilt) in [(0.0, 0.12), (1.0, -0.12), (2.0, 0.12)] {
            // ankle wrap
            let k = Local { c: ankle - ax * (0.35 + 0.55 * j), r: facing(ax + v(tilt, 0.1, 0.0)), s: 1.0 };
            f.add(ring(&k, 0.0, 0.68 + 0.05 * j, cfg.pick(0.27, 0.34), 0.0, 0.0, 1.0), 0.05);
        }
        foot(cfg, &mut f, ankle, yaw, z);
    }
    // trunk: pot belly, ribs, hunched back
    let trunk = [
        (v(0.0, 0.8, 6.2), 1.7, 1.4, 1.4),
        (v(0.0, 0.4, 7.8), 2.0, 1.9, 1.6),
        (v(0.0, -0.1, 9.6), 1.95, 1.7, 1.6),
        (v(0.0, -0.5, 11.4), 2.3, 1.6, 1.9),
        (v(0.0, -0.9, 12.9), 1.6, 1.2, 1.5),
    ];
    let front = v(0.0, -1.0, 0.0);
    f.add(Loft::new(&trunk, front, 20), 0.2);
    for i in (0..5).map(f64::from) {
        f.add(Sphere(v(0.0, 2.05 - 0.28 * i, 7.8 + i), 0.36), 0.15); // backbone
    }
    f.add(jerkin(seed), 0.06);
    // lacing across the opening
    for z in (0..3).map(|i| 10.0 + 0.95 * f64::from(i)) {
        let ends = [f.surface_point(v(-0.75, -0.3, z), front, 5.0), f.surface_point(v(0.75, -0.3, z + 0.4), front, 5.0)];
        if let [Some(p), Some(q)] = ends {
            f.add(cord(&[p, (p + q) / 2.0 + front * 0.1, q], &[cfg.pick(0.25, 0.42); 3]), 0.05);
        }
    }
    // rope belt, loincloth, pouch
    let b = Local { c: v(0.0, 0.5, 7.6), r: rot(-6.0, 0.0, 0.0), s: 1.0 };
    f.add(ring(&b, 0.0, 2.2, 0.5, 10.0, cfg.pick(0.1, 0.0), 1.0), 0.06);
    f.add(b.sphere(v(0.9, -2.1, 0.0), 0.62), 0.1);
    f.add(cord(&[b.p(v(0.9, -2.2, -0.2)), b.p(v(1.15, -2.35, -1.5)), b.p(v(1.0, -2.2, -2.4))], &[0.42, 0.42, 0.5]), 0.08);
    for (s, l) in [(-1.0, 3.7), (1.0, 3.4)] {
        let (y, w) = (0.5 + s * 1.75, cfg.pick(0.0, 0.12));
        let flap = [
            (v(0.0, y, 7.6), 0.55 + w, 1.35, 1.35),
            (v(0.0, y + s * 0.45, 7.6 - l * 0.5), 0.5 + w, 1.45, 1.45),
            (v(0.25, y + s * 0.4, 7.6 - l), 0.42 + w, 1.0, 1.25),
        ];
        f.add(Loft::new(&flap, v(1.0, 0.0, 0.0), 12).blade(0.0), 0.1);
        for x in cfg.choose(&[-0.6, 0.5][..], &[]) {
            f.sub(Cone(v(*x, y + s * 0.75, 6.8), v(x * 1.3, y + s * 1.05, 7.6 - l), 0.16, 0.24), 0.12);
        }
    }
    f.add(Ellipsoid(v(-2.35, 0.2, 6.4), v(0.9, 1.0, 1.15), M3::ID), 0.1);
    f.add(Ellipsoid(v(-2.45, 0.2, 7.05), v(0.95, 1.1, 0.5), M3::ID), 0.04);
    // hands and arms
    let (g, d) = (v(-5.6, -1.7, 17.9), v(0.12, -0.78, 0.62).unit());
    let (c, normal) = (v(6.0, -5.2, 11.9), v(0.42, -0.9, 0.08).unit());
    let strap = c - normal * 1.55;
    let across = normal.cross(UP).unit();
    let w1 = grip(cfg, &mut f, g, d, v(-0.35, 0.6, -0.75), 0.46, 0.6, 1.0, 0.4);
    let w2 = grip(cfg, &mut f, strap, across, -normal, 0.4, 0.6, 1.0, 0.0);
    let line = [(-1.0, 1.3), (-0.6, 0.0), (0.0, 0.0), (0.6, 0.0), (1.0, 1.3)].map(|(s, out)| strap + across * (s * 1.9) + normal * out);
    f.add(cord(&line, &[0.45; 5]), 0.1);
    f.add(rod(strap, c, 0.75), 0.1);
    let e1 = v(-5.0, 0.9, 13.6);
    for (sh, el, wr) in [(v(-2.1, -0.6, 12.2), e1, w1), (v(2.1, -0.6, 12.0), v(4.7, 0.2, 9.9), w2)] {
        let ax = (wr - el).unit();
        f.add(Sphere(sh, 1.15), 0.45);
        f.add(Cone(sh, el, 0.95, 0.75), 0.25);
        f.add(muscle(sh * 0.75 + el * 0.25 + v(0.0, -0.15, 0.1), sh * 0.2 + el * 0.8, 0.9, 0.9, 0.55), 0.25);
        f.add(Cone(el, wr, 0.75, 0.6), 0.12);
        f.add(muscle(el + ax * 0.1, el + ax * 2.4, 0.88, 0.85, 0.6), 0.25);
        f.add(Sphere(el - ((sh - el).unit() + ax).unit() * 0.4, 0.5), 0.15);
    }
    let cuff = Local { c: w1 - (w1 - e1).unit(), r: facing(w1 - e1), s: 1.0 };
    f.add(ring(&cuff, 0.0, 0.7, 0.34, 0.0, 0.0, 1.0), 0.05);
    dagger(cfg, &mut f, g, d, v(0.2, 0.2, 1.0));
    lid(cfg, &mut f, c, normal);
    let k = Local { c: v(0.15, -2.2, 15.6), r: rot(0.0, 0.0, 8.0) * rot(-4.0, 5.0, 0.0), s: 1.0 };
    f.add(Cone(v(0.0, -0.7, 12.4), k.p(v(0.0, 0.7, -0.9)), 1.15, 1.2), 0.4);
    // finger-bone necklace
    for i in 0..cfg.choose(7, 0) {
        let a = (-62.0 + 124.0 * f64::from(i) / 6.0) * PI / 180.0;
        if let Some(p) = f.surface_point(v(0.0, -0.8, 12.5 - 0.7 * a.cos()), v(a.sin(), -a.cos(), -0.15), 4.0) {
            f.add(Cone(p, p + v(0.1 * a.sin(), -0.25, -0.8), 0.3, 0.32), 0.05);
        }
    }
    head(cfg, &mut f, &k);
    let top = pan(cfg, &mut f, &k);
    scenery(cfg, &mut ground, r_top, seed);
    figure(loft::finish(cfg, f, &ground, diam)?, &[("top", top)])
}

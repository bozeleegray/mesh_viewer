//! Miner (#1699), Medium NPC, 25 mm base: a dwarf at the top of the swing, the ore already showing in the face.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::loft::{self, cord, facing, grip, lock, round, Loft, Row};
use crate::kits::props::{cyl, ring};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Local, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{FRAC_PI_4, PI, TAU};
use std::sync::Arc;

/// Height of the belt over the base top.
const BELT: f64 = 9.0;
const FRONT: V3 = v(0.0, -1.0, 0.0);

/// Upright local frame.
fn upright(c: V3) -> Local {
    Local { c, r: M3::ID, s: 1.0 }
}

/// Broad dwarf face with a bulbous nose, cheeks pushed up by the effort.
fn head(f: &mut Field, k: &Local) {
    let line = |x: f64, pts: [(f64, f64, f64); 3]| pts.map(|(a, y, z)| k.p(v(x * a, y, z)));
    f.add(k.ball(v(0.0, 0.3, 0.4), V3::splat(2.3)), 0.4);
    f.add(k.ball(v(0.0, -0.7, -1.2), v(1.8, 1.5, 1.3)), 0.5);
    for x in [-1.0, 1.0] {
        f.add(k.ball(v(x * 1.25, -1.5, -0.35), v(0.8, 0.7, 0.6)), 0.25);
        f.sub(k.ball(v(x * 0.95, -2.2, 0.45), v(0.6, 0.5, 0.36)), 0.12);
        f.add(k.sphere(v(x * 0.9, -1.8, 0.42), 0.46), 0.02);
        f.add(cord(&line(x, [(0.3, -2.4, 0.75), (0.95, -2.4, 1.15), (1.75, -1.75, 0.95)]), &[0.34, 0.42, 0.28]), 0.08);
        f.add(cord(&line(x, [(0.5, -2.1, 0.12), (0.95, -2.1, 0.0), (1.4, -1.75, 0.16)]), &[0.14, 0.18, 0.14]), 0.08);
        f.add(k.ball(v(x * 2.3, 0.2, -0.1), v(0.42, 0.65, 0.9)), 0.12);
    }
    f.add(k.cone(v(0.0, -2.1, 0.6), v(0.0, -2.85, -0.25), 0.4, 0.68), 0.15);
    for x in [-1.0, 1.0] {
        f.add(k.ball(v(x * 0.55, -2.45, -0.4), v(0.4, 0.42, 0.34)), 0.1);
    }
}

/// Locks from the cheeks and the chin running down over the belly and in behind the belt.
fn beard(cfg: &Cfg, f: &mut Field, k: &Local) {
    let chin = k.p(v(0.0, -1.7, -1.5));
    let mass = [
        (chin, 1.5, 0.5, 1.0),
        (v(chin[0] * 0.6, -3.0, 13.6), 1.7, 0.4, 1.0),
        (v(0.0, -3.6, 11.4), 1.3, 0.35, 0.9),
        (v(0.0, -3.6, BELT), 0.7, 0.3, 0.8),
    ];
    f.add(Loft::new(&mass, FRONT, 12), 0.2);
    for (row, n, w) in [(0.0, 7, 0.55), (1.0, 6, 0.55), (2.0, 5, 0.5)] {
        for u in linspace(-1.0, 1.0, n) {
            let a = u * (1.25 - 0.25 * row);
            let p = k.p(v(1.75 * a.sin(), 0.3 - 2.1 * a.cos(), -1.0 - 0.45 * row + 0.8 * u * u));
            let e = v(u * (0.75 - 0.1 * row), -4.15 - 0.1 * row + 0.5 * u * u, BELT + 0.1 + 0.6 * u * u);
            let m = (p + e) / 2.0 + v(u * 1.1, -1.1 - 0.3 * row, 0.0);
            let hair = |t: f64| {
                let q = p * (1.0 - t).powi(2) + m * (2.0 * t * (1.0 - t)) + e * (t * t);
                let wide = w * (1.05 - 0.4 * t);
                (q + v(0.28 * (7.0 * t + 2.3 * row + 3.0 * u).sin(), 0.0, 0.0), 0.45, wide, wide)
            };
            let rows: Vec<Row> = linspace(0.0, 1.0, 8).map(hair).collect();
            f.add(Loft::new(&rows, v(1.0, 0.0, 0.0), 12).blade(cfg.pick(0.17, 0.0)), 0.1);
        }
    }
    // moustache
    for x in [-1.0, 1.0] {
        let (root, out) = (k.p(v(x * 0.15, -2.45, -0.9)), k.r * v(x, -0.25, -0.25).unit());
        f.add(lock(cfg, root, out, 2.5, 0.55, k.r * v(0.3 * x, 0.0, 1.0), k.r * v(x * 0.5, 0.3, -0.7), 0.45, 0.05), 0.1);
    }
}

/// Padded cap: stitched rolls over the crown, a stiff brim and a candle stuck on it with clay. Returns its height.
fn cap(cfg: &Cfg, f: &mut Field, k: &Local) -> f64 {
    let m = Local { c: k.p(v(0.0, 0.3, 1.35)), r: k.r * rot(-6.0, 0.0, 0.0), s: k.s };
    f.add(m.ball(V3::splat(0.0), v(2.55, 2.6, 2.0)), 0.04);
    for a in (0..8).map(|i| (f64::from(i) + 0.5) * FRAC_PI_4) {
        let seam: Vec<V3> = linspace(0.3, 1.45, 6).map(|b| m.p(v(2.6 * b.sin() * a.cos(), 2.65 * b.sin() * a.sin(), 2.05 * b.cos()))).collect();
        f.sub(cord(&seam, &[cfg.pick(0.16, 0.13); 6]), 0.12);
    }
    f.add(m.sphere(UP * 2.0, 0.45), 0.1);
    f.add(ring(&m, 0.0, 2.55, 0.42, 0.0, 0.0, 1.0), 0.05);
    f.add(m.ball(v(0.0, -1.9, -0.05), v(2.1, 1.8, cfg.pick(0.36, 0.5))), 0.08);
    f.add(m.ball(v(0.0, -2.85, 0.35), v(0.95, 0.75, 0.5)), 0.15);
    let c = Local { r: M3::ID, c: m.p(v(0.0, -2.85, 0.4)), s: k.s };
    f.add(cyl(&c, 0.0, 2.0, 0.62, 0.62, 0.12), 0.08);
    f.add(cord(&[c.p(v(0.55, -0.2, 2.0)), c.p(v(0.66, -0.25, 1.1))], &[0.24, 0.32]), 0.06);
    let flame = [(v(0.0, 0.0, 1.9), 0.35), (v(0.0, 0.0, 2.5), 0.58), (v(0.05, 0.1, 3.2), 0.38), (v(0.1, 0.25, 3.8), cfg.pick(0.24, 0.42))];
    f.add(Loft::new(&flame.map(|(q, r)| round(c.p(q), r)), v(1.0, 0.0, 0.0), 12).cap(1.0), 0.05);
    m.p(UP * 2.4)[2]
}

fn boot(cfg: &Cfg, f: &mut Field, ankle: V3, yaw: f64) {
    let k = Local { c: v(ankle[0], ankle[1], 0.4), r: rot(0.0, 0.0, yaw), s: 1.0 };
    f.add(k.ball(v(0.0, -1.5, 0.95), v(1.5, 2.2, 1.15)), 0.4);
    f.add(k.ball(v(0.0, 0.4, 0.9), v(1.35, 1.35, 1.3)), 0.4);
    f.add(k.cuboid(v(0.0, -1.2, 0.1), v(1.5, 2.65, 0.36), 0.32, M3::ID), 0.05);
    f.add(k.cuboid(v(0.0, 0.8, 0.25), v(1.3, 0.9, 0.5), 0.2, M3::ID), 0.05);
    f.add(ring(&upright(v(ankle[0], ankle[1], 3.1)), 0.0, 1.45, 0.42, 0.0, 0.0, 1.0), 0.12);
    for (z, y) in [(1.75, -1.35), (2.2, -0.75)] {
        // laces
        let line = [k.p(v(-0.9, y + 0.25, z - 0.35)), k.p(v(0.0, y - 0.1, z)), k.p(v(0.9, y + 0.25, z - 0.35))];
        f.add(cord(&line, &[cfg.pick(0.25, 0.32); 3]), 0.06);
    }
}

/// Pickaxe: haft along d through the grip g, forged head with a point and a chisel end, langets and a wedge.
fn pick(cfg: &Cfg, f: &mut Field, g: V3, d: V3) {
    let up = v(0.1, -0.55, 0.83).perp(d).unit();
    let e = g + d * 9.4;
    f.add(cord(&[g - d * 2.0, g + d * 2.0, g + d * 6.0, e + d * 0.9], &[0.72, 0.58, 0.6, 0.74]), 0.05);
    f.add(Sphere(g - d * 2.1, 0.82), 0.15);
    let chisel = cfg.pick(0.34, 0.5);
    let steel = [
        (5.0, -1.7, 0.36, 0.36),
        (3.0, -0.55, 0.62, 0.66),
        (1.1, 0.0, 0.82, 0.85),
        (0.0, 0.0, 1.05, 1.0),
        (-1.1, 0.0, 0.82, 0.85),
        (-2.8, -0.5, 0.8, 0.6),
        (-4.2, -1.3, 1.05, chisel),
    ];
    f.add(Loft::new(&steel.map(|(z, y, w, t)| (e + up * z + d * y, w, t, t)), d, 22), 0.05);
    let m = M3([d.cross(up), up, d]);
    f.add(Cuboid(e - d * 0.2, v(1.05, 1.15, 1.15), 0.25, m), 0.1);
    f.add(Cuboid(e + d * 1.1, v(0.28, 0.6, 0.35), 0.1, m), 0.03);
}

/// Three values from a to b.
fn uniform3(rng: &mut Rng, a: f64, b: f64) -> V3 {
    let q = rng.uniforms(a, b, 3);
    v(q[0], q[1], q[2])
}

/// Broken face at his right front: tilted slabs, with a band of ore crystals standing out of it.
fn rock(f: &mut Field, rng: &mut Rng, seed: u64) {
    let worn = Arc::new(Noise3::new(1.7, seed));
    let slabs = [
        (v(-7.2, -5.6, 1.6), v(3.4, 3.0, 2.6), rot(8.0, -10.0, 25.0)),
        (v(-7.8, -4.2, 4.6), v(2.5, 2.4, 2.4), rot(-6.0, 14.0, -12.0)),
        (v(-4.4, -8.2, 1.2), v(2.6, 2.2, 1.9), rot(12.0, 8.0, -20.0)),
        (v(-8.6, -2.6, 2.0), v(2.2, 2.8, 2.5), rot(5.0, -8.0, 8.0)),
        (v(-7.0, -5.6, 6.6), v(1.7, 1.5, 1.7), rot(14.0, -10.0, 34.0)),
        (v(-2.0, -9.2, 0.6), v(1.5, 1.3, 1.1), rot(20.0, 5.0, 30.0)),
    ];
    for (c, e, m) in slabs {
        let worn = worn.clone();
        f.add(Displace(Cuboid(c, e, 0.3, m), move |p| 0.32 * worn.at(p), 0.4), 0.12);
    }
    let line = [v(-2.6, -8.9, 1.2), v(-3.9, -7.6, 2.4), v(-4.8, -6.6, 3.6), v(-5.4, -5.4, 5.0), v(-6.0, -5.0, 6.6), v(-6.6, -4.9, 8.0)];
    // crystals along the vein
    for i in 0..24 {
        let t = f64::from(i) / 23.0 * 5.0;
        let j = (t as usize).min(4);
        let p = line[j].lerp(line[j + 1], t - j as f64) + uniform3(rng, -0.6, 0.6);
        let Some(q) = f.surface_point(p + v(-2.2, 1.6, -0.2), v(0.75, -0.6, 0.15), 6.0) else { continue };
        let d = (v(0.7, -0.6, 0.35) + uniform3(rng, -0.45, 0.45)).unit();
        let r = rng.uniform(0.5, 0.78);
        f.add(Cuboid(q + d * 0.2, v(r, r * 0.9, r * 1.35), 0.08, basis(d, uniform3(rng, -1.0, 1.0))), 0.03);
    }
}

/// Lump of ore.
fn lump(f: &mut Field, c: V3, r: f64, rng: &mut Rng) {
    let a = uniform3(rng, -60.0, 60.0);
    f.add(Cuboid(c, v(r, r * 0.85, r * 0.8), 0.2, rot(a[0], a[1], a[2])), 0.05);
}

/// Woven back basket heaped with ore.
fn basket(cfg: &Cfg, f: &mut Field, c: V3, rng: &mut Rng) {
    let amp = cfg.pick(0.16, 0.1);
    let wicker = |p: V3| {
        let [x, y, z] = (p - c).0;
        let turn = PI * modulo((z / 0.88).floor(), 2.0);
        let weave = amp * (12.0 * y.atan2(x) + turn).cos() * (PI * z / 0.88).sin().abs();
        ((x.hypot(y) - (1.9 + 0.65 * (z / 4.4).clamp(0.0, 1.0) + weave)) * 0.85).max((z - 2.2).abs() - 2.2)
    };
    f.add(Func(wicker, c - v(3.0, 3.0, 0.2), c + v(3.0, 3.0, 4.6)), 0.05);
    f.add(ring(&upright(c), 4.35, 2.5, 0.42, 9.0, cfg.pick(0.09, 0.0), 1.0), 0.05);
    let heap = [
        (v(0.0, 0.0, 4.9), 1.1),
        (v(1.2, 0.5, 4.6), 0.9),
        (v(-1.2, 0.4, 4.7), 0.95),
        (v(0.3, -1.3, 4.6), 0.9),
        (v(0.2, 1.3, 4.6), 0.85),
        (v(0.2, 0.1, 5.9), 0.8),
    ];
    for (q, r) in heap {
        lump(f, c + q, r, rng);
    }
}

/// Wire cage with a canary on its floor.
fn cage(cfg: &Cfg, f: &mut Field, c: V3) {
    let (k, r) = (upright(c), cfg.pick(0.32, 0.5));
    let (n, wide) = (cfg.choose(9, 6), 2.15);
    f.add(cyl(&k, 0.0, 0.8, wide + 0.35, wide + 0.35, 0.12), 0.05);
    f.add(ring(&k, 3.6, wide, r, 0.0, 0.0, 1.0), 0.05);
    for i in 0..n {
        let a = TAU * (f64::from(i) + 0.5) / f64::from(n) - PI / 2.0;
        let d = v(a.cos(), a.sin(), 0.0) * wide;
        f.add(cord(&[k.p(d + UP * 0.5), k.p(d + UP * 3.6), k.p(d * 0.75 + UP * 4.9), k.p(UP * 5.6)], &[r; 4]), 0.05);
    }
    f.add(k.sphere(UP * 5.6, 0.55), 0.1);
    let handle = Local { c: k.p(UP * 6.4), r: rot(90.0, 0.0, 0.0), s: 1.0 };
    f.add(ring(&handle, 0.0, 0.7, cfg.pick(0.28, 0.42), 0.0, 0.0, 1.0), 0.05);
    f.add(k.ell(v(0.0, 0.1, 1.55), v(0.85, 1.2, 0.9), rot(-25.0, 0.0, 0.0)), 0.1);
    f.add(k.sphere(v(0.0, -0.65, 2.55), 0.68), 0.2);
    f.add(k.cone(v(0.0, -1.2, 2.5), v(0.0, -1.65, 2.4), 0.32, cfg.pick(0.2, 0.42)), 0.05);
    f.add(k.cone(v(0.0, 0.9, 1.3), v(0.0, 1.75, 0.9), 0.5, cfg.pick(0.3, 0.45)), 0.1);
}

/// Two sleepers and a short length of rail leading off the base.
fn rail(f: &mut Field) {
    let m = Local { c: v(5.0, -8.0, 0.2), r: rot(0.0, 0.0, 118.0), s: 1.0 };
    let mut bar = |q: V3, e: V3, round: f64, k: f64| f.add(m.cuboid(q, e, round, M3::ID), k);
    for y in [-1.9, 1.5] {
        bar(v(0.0, y, 0.25), v(3.7, 0.75, 0.5), 0.12, 0.05);
    }
    for x in [-1.9, 1.9] {
        bar(v(x, 0.0, 0.95), v(0.62, 3.9, 0.3), 0.1, 0.04);
        bar(v(x, 0.0, 1.35), v(0.36, 3.9, 0.5), 0.1, 0.04);
        bar(v(x, 0.0, 1.85), v(0.55, 3.9, 0.32), 0.14, 0.04);
        for (y, e) in [(-1.9, -0.95), (-1.9, 0.95), (1.5, -0.95), (1.5, 0.95)] {
            bar(v(x + e, y, 0.85), v(0.3, 0.34, 0.3), 0.08, 0.03);
        }
    }
}

/// Rough ground with the rock face, the rail, the ore basket and the caged canary on a block.
fn scenery(cfg: &Cfg, g: &mut Field, r_top: f64, seed: u64) {
    let mut rng = Rng::new(seed);
    let (n1, n2) = (Noise2::new(3.0, seed), Noise2::new(0.9, seed + 1));
    loft::ground(g, r_top, |x, y| 0.4 + 0.3 * n1.at(x, y) + 0.14 * n2.at(x, y));
    rock(g, &mut rng, seed);
    rail(g);
    basket(cfg, g, v(-6.6, 7.2, 0.0), &mut rng);
    g.add(Cuboid(v(7.0, 6.2, 1.2), v(2.9, 2.7, 1.6), 0.3, rot(4.0, -5.0, 20.0)), 0.05);
    cage(cfg, g, v(7.0, 6.2, 2.6));
    for (x, y, r) in
        [(0.2, -7.2, 0.75), (-0.6, -5.6, 0.5), (1.0, 8.8, 0.8), (-1.2, 9.6, 0.55), (0.4, -10.0, 0.6), (9.8, 1.0, 0.7), (-10.4, 2.2, 0.75)]
    {
        lump(g, v(x, y, 0.45), r, &mut rng);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (diam, seed) = (25.0, 1699);
    let (r_base, _, r_top) = base_dims(diam);
    // z = 0 is the base top
    let (lo, hi) = (v(-r_base, -r_base, -0.6), v(r_base, r_base, 34.0));
    let mut f = Field::new(lo, hi, cfg.vox(0.092));
    let mut ground = Field::new(lo, hi, f.h);
    // legs, knee pads, boots
    let legs = [(v(-2.0, 1.2, 7.8), v(-4.0, 0.2, 5.3), v(-4.3, 2.6, 1.9), -30.0f64), (v(2.0, 0.6, 7.8), v(3.9, -2.2, 5.2), v(4.1, -1.2, 1.9), 24.0)];
    for (hip, knee, ankle, yaw) in legs {
        f.add(Cone(hip, knee, 2.1, 1.75), 0.3);
        f.add(Cone(knee, ankle, 1.7, 1.4), 0.3);
        let (s, c) = yaw.to_radians().sin_cos();
        let front = v(s, -c, 0.25).unit();
        let pad = Local { c: knee + front * 1.05, r: facing(front), s: 1.0 };
        f.add(pad.ball(V3::splat(0.0), v(1.45, 1.55, 0.95)), 0.04);
        f.sub(ring(&pad, 0.5, 0.85, cfg.pick(0.16, 0.12), 0.0, 0.0, 1.0), 0.08);
        f.add(ring(&upright(knee + UP * 0.1), 0.0, 1.62, 0.36, 0.0, 0.0, 1.0), 0.06);
        boot(cfg, &mut f, ankle, yaw);
    }
    // trunk, belly pushed out by the swing; tunic skirt, hollow below
    let trunk = [
        (v(0.0, 0.9, 6.2), 3.7, 3.0, 2.8),
        (v(0.0, 0.6, 8.0), 4.2, 3.8, 3.3),
        (v(0.0, 0.5, 10.2), 4.4, 4.2, 3.4),
        (v(0.0, 1.0, 12.6), 4.5, 3.6, 3.2),
        (v(0.0, 1.5, 14.6), 4.2, 2.8, 2.7),
        (v(0.0, 1.5, 16.0), 2.4, 2.0, 2.0),
    ];
    f.add(Loft::new(&trunk, FRONT, 24), 0.2);
    let skirt = [(v(0.0, 0.6, 9.2), 4.2, 3.9, 3.4), (v(0.0, 0.6, 7.2), 4.5, 4.1, 3.7), (v(0.0, 0.6, 5.2), 4.7, 4.2, 3.9)];
    f.add(Loft::new(&skirt, FRONT, 12).cap(0.1), 0.1);
    f.sub(Ellipsoid(v(0.0, 0.8, 4.7), v(3.1, 2.7, 0.9), M3::ID), 0.3);
    // creases of the shirt, folds of the skirt
    let creases = Noise3::new(1.6, seed);
    let (fold, crease) = (cfg.pick(0.24, 0.16), cfg.pick(0.17, 0.1));
    f.ripple(0.9, |p| {
        if p[2] <= 5.0 {
            return 0.0;
        }
        let folds = fold * (10.0 * (p[1] - 0.8).atan2(p[0])).cos() * ((BELT - p[2]) / 2.5).clamp(0.0, 1.0);
        let shirt = if p[2] > BELT { crease * creases.at(v(p[0] * 0.6, p[1] * 0.6, p[2] * 1.2)) } else { 0.0 };
        -folds - shirt
    });
    let c = v(0.0, 0.6, BELT);
    let belt = |p: V3| (((p[0] / 4.62).hypot((p[1] - 0.6) / 4.25) - 1.0) * 4.2).max((p[2] - BELT).abs() - 0.72) * 0.9;
    f.add(Func(belt, c - v(5.0, 4.8, 1.0), c + v(5.0, 4.8, 1.0)), 0.05);
    f.add(Cuboid(v(0.0, -3.8, BELT), v(1.35, 0.4, 1.0), 0.15, M3::ID), 0.03);
    // rope coil from the left shoulder to the right hip, three turns
    let w = v(0.72, 0.0, 0.7).unit().cross(-FRONT).unit();
    for j in [-1.0, 0.0, 1.0] {
        let o = v(0.0, 1.0, 12.9) + w.cross(-FRONT).unit() * (j * 0.85);
        let rope: Vec<V3> = linspace(0.0, TAU, 17)
            .filter_map(|t| {
                let d = FRONT * t.cos() + w * t.sin();
                f.surface_point(o, d, 8.0).map(|q| q + d * 0.12)
            })
            .collect();
        if rope.len() > 6 {
            f.add(cord(&rope, &vec![0.46; rope.len()]), 0.03);
        }
    }
    let k = Local { c: v(-0.2, -0.2, 17.9), r: rot(0.0, 0.0, -24.0) * rot(6.0, 0.0, 0.0), s: 1.0 };
    f.add(Cone(v(0.0, 1.2, 15.0), v(-0.1, 0.4, 17.2), 2.0, 1.8), 0.4);
    head(&mut f, &k);
    beard(cfg, &mut f, &k);
    let top = cap(cfg, &mut f, &k);
    // arms and pickaxe
    let d = v(-0.45, 0.75, 0.5).unit();
    let g = v(1.0, -0.8, 25.4);
    pick(cfg, &mut f, g, d);
    let arms = [
        (v(3.9, 1.4, 14.4), v(6.6, 0.2, 19.6), g, v(1.0, 0.1, -0.7), -1.0),
        (v(-3.9, 1.6, 14.4), v(-6.6, 1.6, 20.0), g + d * 3.1, v(-0.75, -0.2, -0.75), 1.0),
    ];
    for (sh, el, g, back, turn) in arms {
        let wr = grip(cfg, &mut f, g, d, back, 0.6, 0.78, turn, 0.0);
        let ax = (wr - el).unit();
        f.add(Sphere(sh, 2.15), 0.7);
        f.add(Cone(sh, el, 2.0, 1.55), 0.4);
        f.add(Cone(el, el + ax * 2.4, 1.5, 1.45), 0.25);
        f.add(Cone(el + ax * 2.0, wr, 1.35, 0.85), 0.2);
        let up = (el - sh).unit();
        for (j, tilt) in [(0.0, 0.3), (1.0, -0.3), (2.0, 0.3), (3.0, -0.3)] {
            // crease of the sleeve
            let k = Local { c: sh + up * (1.7 + 0.95 * j), r: facing(up + v(tilt, 0.35, 0.0)), s: 1.0 };
            f.sub(ring(&k, 0.0, 1.98 - 0.09 * j, 0.24, 0.0, 0.0, 1.0), 0.25);
        }
        // rolled sleeve
        for (z, r, k) in [(1.9, 0.42, 0.06), (1.2, 0.36, 0.1)] {
            f.add(ring(&Local { c: el + ax * z, r: facing(ax), s: 1.0 }, 0.0, 1.35, r, 0.0, 0.0, 1.0), k);
        }
    }
    // hammer and wedge in the belt on his left
    f.add(cord(&[v(4.7, -0.4, 5.0), v(4.9, -0.6, 8.0), v(4.9, -0.7, 10.6)], &[0.52, 0.52, 0.55]), 0.08);
    f.add(Cuboid(v(5.0, -0.7, 11.0), v(0.85, 1.7, 0.85), 0.2, M3::ID), 0.05);
    let wedge = [(v(3.6, -3.2, 10.7), 0.75, 0.45, 0.6), (v(3.8, -3.4, 8.6), 0.65, 0.42, 0.6), (v(3.9, -3.5, 6.8), 0.5, 0.3, 0.5)];
    f.add(Loft::new(&wedge, v(0.6, -0.8, 0.0), 8), 0.05);
    scenery(cfg, &mut ground, r_top, seed);
    figure(loft::finish(cfg, f, &ground, diam)?, &[("top", top)])
}

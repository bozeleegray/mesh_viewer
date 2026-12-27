//! Water Carrier (#1746), Medium NPC, 25 mm base: a bazaar water carrier pouring a cup without setting down the skin.
//!
//! He stoops under a whole goatskin of water on his back. Its neck comes round under his right arm; the right hand
//! squeezes it, and a thin stream falls into the brass cup in his left. A thirsty kid stands on its toes beneath the cup
//! for whatever runs over. Clothes: `Swept` of the Ferryman for the loose tunic. The headcloth is a cap with a draped
//! fall at the back.
//!
//! Millimeters, Z up, he faces -Y, x > 0 is his left side. `at(x, y, z)` takes z above the base top.
use crate::bases::base_dims;
use crate::geom::{linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::human::{bare_foot_ops, grip_ops, head_ops, Swept};
use crate::kits::place::{finish, frame, two_bone, Disc, Local, Union};
use crate::kits::undead::{even, spline};
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const FLOOR: f64 = 0.45;

fn top() -> f64 {
    base_dims(DIAM).1
}

/// Point with z above the base top.
fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, top() + z)
}

fn spout() -> V3 {
    at(-1.9, -7.7, 16.9)
}

/// Middle of the foot of the cup.
fn cup() -> V3 {
    at(-0.6, -8.0, 11.6)
}

/// Right hand on the neck of the skin.
fn grip() -> V3 {
    at(-3.75, -5.9, 16.3)
}

fn tunic() -> Swept {
    let rows = [
        [4.6, 3.7, 3.1, -0.1, 1.9],
        [7.0, 3.35, 2.75, -0.1, 1.9],
        [10.0, 2.95, 2.4, 0.0, 1.8],
        [12.6, 2.6, 2.1, 0.0, 1.2],
        [15.2, 2.8, 2.15, 0.0, 0.1],
        [17.6, 3.1, 2.1, 0.0, -1.2],
        [19.2, 2.7, 1.8, 0.0, -2.2],
        [20.4, 1.6, 1.4, 0.0, -2.9],
        [21.4, 1.0, 1.0, 0.0, -3.3],
    ];
    Swept::new(
        &rows,
        Box::new(|th| 4.9 + 0.3 * (4.0 * th + 0.5).sin()),
        Box::new(|th, z| ((12.4 - z) / 5.0).clamp(0.0, 1.0) * 0.34 * (9.0 * th + 0.7 * (2.0 * th).sin()).cos()),
        None,
        0.8,
        0.0,
        0.9,
    )
}

/// Blend one part into the field (`f.add` in Python).
fn put(f: &mut Field, p: impl Prim + 'static, k: f64) {
    f.apply_ops(&[add(p, k)]);
}

/// Cut one part out of the field (`f.sub` in Python).
fn cut(f: &mut Field, p: impl Prim + 'static, k: f64) {
    f.apply_ops(&[sub(p, k)]);
}

/// Linear interpolation through (xp, fp), as `np.interp`.
fn interp(x: f64, xp: &[f64], fp: &[f64]) -> f64 {
    let n = xp.len();
    if x >= xp[n - 1] {
        return fp[n - 1];
    }
    if x <= xp[0] {
        return fp[0];
    }
    let i = (1..n).find(|&i| x < xp[i]).unwrap_or(n - 1) - 1;
    (fp[i + 1] - fp[i]) / (xp[i + 1] - xp[i]) * (x - xp[i]) + fp[i]
}

/// Legs with bare feet on the soles of sandals.
fn legs(cfg: &Cfg, f: &mut Field) {
    let h = top();
    for (sx, hip, ankle, fwd) in [(1.0, at(1.3, 1.6, 9.8), at(2.5, -0.9, FLOOR + 1.35), v(0.2, -1.0, 0.0)), (-1.0, at(-1.3, 2.0, 9.8), at(-2.7, 4.7, FLOOR + 1.35), v(-0.45, -1.0, 0.0))] {
        let (knee, an) = two_bone(hip, ankle, 4.6, 4.6, v(0.2 * sx, -1.0, 0.0));
        let (d, g) = (fwd.unit(), h + FLOOR + 0.3);
        let parts: Vec<Box<dyn Prim>> = vec![
            Box::new(Cone(hip, knee, 1.5, 1.15)),
            Box::new(Cone(knee, an, 1.05, 0.68)),
            Box::new(Ellipsoid(knee + (an - knee) * 0.35 + d * -0.3, v(0.95, 0.95, 1.7), M3::ID)),
        ];
        put(f, Union(parts, 0.4), 0.3);
        let (body, det) = bare_foot_ops(cfg, an, d, g, 1.0, 1.0);
        f.apply_ops(&body);
        f.apply_ops(&det);
        let s = Local::new(an.zip(v(1.0, 1.0, 0.0), |a, b| a * b) + d * 0.75 + v(0.0, 0.0, g - 0.12), M3([UP.cross(d), d, UP]), 1.0);
        put(f, s.ell([0.0, 0.0, 0.0], [1.12, 2.25, cfg.pick(0.42, 0.55)]), 0.04); // sole of the sandal
        let r = cfg.pick(0.28, 0.45);
        put(f, Ring(an + UP * 0.1, (UP + d * 0.2).unit(), 0.78, r), 0.05);
        for side in [-1.0, 1.0] {
            put(f, Cone(s.p(side * 0.9, 0.2, 0.2), an + d * 0.75 + UP * 0.05, r, r), 0.05);
        }
    }
}

/// Goatskin of water: a fat sack over his back, its four tied legs and stitched seam, and the neck led round under his
/// arm.
fn skin(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let r = rot(24.0, 0.0, 0.0) * rot(0.0, 12.0, 0.0);
    let l = Local::new(at(0.3, 4.6, 16.2), r, 1.0);
    f.apply_ops(&[
        add(l.ell([0.0, 0.0, -0.6], [4.7, 3.3, 4.1]), 0.15),
        add(l.ell([0.6, 0.3, 2.4], [3.6, 2.6, 2.6]), 1.4),
        add(l.ell([-1.2, 0.5, -2.6], [3.7, 2.9, 2.5]), 1.4),
    ]);
    for (x, y, z, ox, oz) in [(3.3, 0.4, 3.0, 0.75, 0.75), (-2.6, 0.5, 3.4, -0.7, 0.8), (4.0, 0.4, -2.2, 0.9, -0.35)] {
        // tied legs
        let (a, d) = (l.p(x, y, z), r * v(ox, 0.1, oz).unit());
        put(f, Cone(a - d, a + d * 0.9, 1.15, 0.62), 0.5);
        put(f, Cone(a + d * 0.9, a + d * 2.0, 0.55, 0.85), 0.08);
        put(f, Ring(a + d * 0.95, d.unit(), 0.55, cfg.pick(0.27, 0.42)), 0.03);
    }
    let back = r * v(0.0, 1.0, 0.0);
    let seam: Option<Vec<V3>> = linspace(-3.4, 3.4, 16).map(|z| f.surface_point(l.p(0.2, 0.0, z), back, 6.0)).collect();
    let seam = seam.ok_or("water_carrier: the seam misses the skin")?;
    put(f, even(&seam, cfg.pick(0.24, 0.36)), 0.12);
    if !cfg.fdm {
        for z in linspace(-3.0, 3.0, 11) {
            // lacing over the seam
            let p = [(-0.45, -0.12), (0.85, 0.12)].map(|(x, o)| f.surface_point(l.p(x, 0.0, z + o), back, 6.0));
            let [Some(a), Some(b)] = p else { return Err("water_carrier: the lacing misses the skin".into()) };
            put(f, Cone(a, b, 0.17, 0.17), 0.04);
        }
        for (x, z, a) in [(-2.6, 0.4, 0.4f64), (2.7, -0.8, -0.5), (-2.2, -2.8, 0.9), (2.2, 2.2, -0.9), (3.3, -2.6, 0.3), (-3.0, 2.0, -0.3)] {
            // creases
            let p: Vec<V3> = linspace(-1.0, 1.0, 7)
                .filter_map(|t| f.surface_point(l.p(x + 0.9 * t * a.cos(), 0.0, z + 1.1 * t * a.sin() + 0.25 * t * t), back, 6.0))
                .collect();
            cut(f, even(&p, 0.17), 0.18);
        }
    }
    let (spout, grip) = (spout(), grip());
    let e = (spout - grip).unit();
    let n = spline(&[l.p(-2.6, 0.2, -2.6), at(-5.0, 1.6, 13.6), at(-6.0, -1.6, 13.7), at(-5.3, -4.4, 15.0), grip, spout - e * 0.5], 7);
    let rs: Vec<f64> = linspace(0.0, 1.0, n.len()).map(|t| interp(t, &[0.0, 0.3, 0.65, 0.8, 1.0], &[2.2, 1.45, 1.05, 0.62, 0.6])).collect();
    put(f, Tube::new(&n, &rs, false), 0.35);
    put(f, Disc::new(spout - e * 0.75, spout + e * 0.05, 0.62, cfg.pick(0.8, 0.85)), 0.05); // horn mouthpiece
    put(f, Ring(spout - e * 0.75, e.unit(), 0.62, cfg.pick(0.26, 0.38)), 0.03);
    Ok(())
}

/// Carrying strap from the skin over his left shoulder, and the belt with spare cups and a bell on it.
fn strap(cfg: &Cfg, f: &mut Field, tunic: &Swept) -> Result<()> {
    let heights = linspace(0.0, 1.0, 25).map(|t| interp(t, &[0.0, 0.25, 0.5, 1.0], &[18.6, 19.7, 18.3, 13.6]));
    let p: Vec<V3> = linspace(118.0, -62.0, 25).zip(heights).filter_map(|(a, z)| tunic.on(f, a, z, 5.0).0).collect();
    for o in [-0.36, 0.0, 0.36] {
        let q: Vec<V3> = p.iter().map(|&p| p + v(o * 0.6, 0.0, o * 0.8)).collect();
        put(f, even(&q, cfg.pick(0.33, 0.45)), 0.08);
    }
    let lost = "water_carrier: the belt misses the tunic";
    let belt: Option<Vec<V3>> = linspace(0.0, 360.0, 41).map(|a| tunic.on(f, a, 12.3 + 0.2 * a.to_radians().cos(), 4.2).0).collect();
    put(f, even(&belt.ok_or(lost)?, 0.48), 0.06);
    let belt: Option<Vec<V3>> = linspace(0.0, 360.0, 41).map(|a| tunic.on(f, a, 12.95, 4.2).0).collect();
    put(f, even(&belt.ok_or(lost)?, cfg.pick(0.33, 0.42)), 0.06);
    let flat = v(1.0, 1.0, 0.0);
    for (a, z) in [(-38.0, 11.6), (8.0, 11.4), (40.0, 11.6)] {
        // cups hung by the handle, mouth down
        let (q, n) = tunic.on(f, a, z, 4.5);
        let n = n.zip(flat, |a, b| a * b).unit();
        let c = q.ok_or(lost)? + n * 0.55;
        put(f, Ring(c + UP * 0.25, n.cross(UP).unit(), 0.5, cfg.pick(0.27, 0.42)), 0.05);
        put(f, Disc::new(c - UP * 0.2, c - UP * 1.9, 0.72, 1.08), 0.05);
        put(f, Ring(c - UP * 1.85, UP, 1.0, cfg.pick(0.24, 0.35)), 0.05);
        cut(f, Ellipsoid(c - UP * 2.05, v(0.7, 0.7, 0.45), M3::ID), 0.05);
    }
    let (q, n) = tunic.on(f, 82.0, 11.7, 4.5); // bell on his left hip
    let n = n.zip(flat, |a, b| a * b).unit();
    let c = q.ok_or(lost)? + n * 0.6;
    put(f, Ring(c + UP * 0.3, n.cross(UP).unit(), 0.45, cfg.pick(0.27, 0.42)), 0.05);
    let parts: Vec<Box<dyn Prim>> = vec![Box::new(Sphere(c - UP * 0.5, 0.75)), Box::new(Cone(c - UP * 0.6, c - UP * 1.5, 0.78, 1.0))];
    put(f, Union(parts, 0.2), 0.04);
    put(f, Ring(c - UP * 1.75, UP, 0.98, cfg.pick(0.3, 0.4)), 0.06);
    put(f, Sphere(c - UP * 2.2, cfg.pick(0.45, 0.55)), 0.05);
    Ok(())
}

/// Arms in wide sleeves and the two hands.
fn arms(cfg: &Cfg, f: &mut Field) {
    let (grip, e) = (grip(), (spout() - grip()).unit());
    let out = v(-0.6, 0.1, 0.9).unit();
    let out = (out - e * out.dot(e)).unit();
    let cup_out = v(0.95, 0.35, 0.0).unit();
    let c = cup() + UP * 0.95;
    for (sh, g, ax, o, pole, rh) in [(at(-2.9, -1.5, 18.4), grip, e, out, v(-1.0, 0.6, 0.15), 0.62), (at(2.9, -1.5, 18.4), c, UP, cup_out, v(1.0, 0.5, -0.5), 0.75)] {
        let w = g + o * (rh + 0.75);
        let (el, w) = two_bone(sh, w, 4.5, 4.4, pole);
        let d = (w - el).unit();
        let m = sh + (el - sh) * 0.95;
        let parts: Vec<Box<dyn Prim>> = vec![Box::new(Sphere(sh, 1.5)), Box::new(Cone(sh, m, 1.45, 1.55))];
        put(f, Union(parts, 0.4), 0.5); // wide sleeve to the elbow
        let s = (el - sh).unit();
        put(f, Ring(m, s.unit(), 1.3, cfg.pick(0.36, 0.45)), 0.15);
        for t in [0.35, 0.7] {
            cut(f, Ring(sh + (el - sh) * t, (s + v(0.2, 0.3, 0.2)).unit(), 1.52, 0.16), 0.22);
        }
        let parts: Vec<Box<dyn Prim>> = vec![Box::new(Cone(el, el + d * 1.6, 0.88, 0.85)), Box::new(Cone(el + d * 1.6, w, 0.85, 0.55))];
        put(f, Union(parts, 0.2), 0.12);
        put(f, Cone(w, g + o * (rh + 0.3), 0.55, 0.58), 0.15);
        f.apply_ops(&grip_ops(cfg, g, ax, o, rh, 0.95, 1.0, 245.0, true));
    }
}

/// Brass cup, the stream that falls into it and what runs over its lip.
fn pour(cfg: &Cfg, f: &mut Field) {
    let cup = cup();
    put(f, Disc::new(cup, cup + UP * 0.4, 0.8, 0.7), 0.04);
    put(f, Disc::new(cup + UP * 0.3, cup + UP * 2.3, 0.72, 1.12), 0.05);
    put(f, Ring(cup + UP * 2.25, UP, 1.05, cfg.pick(0.24, 0.36)), 0.05);
    cut(f, Ellipsoid(cup + UP * 2.65, v(0.88, 0.88, 0.42), M3::ID), 0.05);
    let (from, end) = (spout() + v(0.1, -0.02, 0.0), cup + UP * 2.0);
    let p: Vec<V3> = linspace(0.0, 1.0, 13).map(|t| from + (end - from).zip(v(t.powf(0.62), t.powf(0.62), 0.0), |a, b| a * b) + UP * ((end - from)[2] * t)).collect();
    let w: Vec<f64> = (0..13).map(|i| cfg.pick(0.4, 0.56) + 0.05 * (2.2 * f64::from(i)).sin()).collect();
    put(f, Tube::new(&p, &w, false), 0.06);
    put(f, Ring(cup + UP * 2.3, UP, 0.42, cfg.pick(0.2, 0.3)), 0.1); // splash
    let a = cup + UP * 2.2 + v(0.55, -0.8, 0.0).unit() * 1.05;
    let rs = [cfg.pick(0.3, 0.5), cfg.pick(0.3, 0.5), cfg.pick(0.38, 0.52)];
    put(f, Tube::new(&[a, a + v(0.12, -0.18, -0.9), a + v(0.05, -0.1, -1.9)], &rs, false), 0.12);
}

/// Head with short beard and headcloth. Returns the height of the crown above the base top.
fn head(cfg: &Cfg, f: &mut Field) -> f64 {
    let (c, r, s) = (at(0.0, -4.7, 22.9), rot(17.0, 0.0, 0.0) * rot(0.0, 0.0, -6.0), 0.98);
    let l = Local::new(c, r, s);
    put(f, Cone(at(0.0, -3.0, 20.2), l.p(0.0, 0.45, -1.2), 1.1, 0.95), 0.3);
    let (body, det) = head_ops(cfg, s, c, r, 1.0, 0.5);
    f.apply_ops(&body);
    f.apply_ops(&det);
    put(f, l.cone([0.0, -2.2, 0.1], [0.0, -2.75, -0.65], 0.27, 0.38), 0.1);
    put(f, l.ell([0.0, -1.75, -2.15], [1.05, 0.75, 0.6]), 0.15); // short beard
    for s in [-1.0, 1.0] {
        put(f, l.cone([s * 1.35, -0.6, -1.5], [s * 0.7, -1.75, -2.1], 0.5, 0.5), 0.15);
        let p = [l.p(s * 0.1, -2.5, -1.12), l.p(s * 0.6, -2.35, -1.3), l.p(s * 0.95, -2.0, -1.65)];
        put(f, Tube::new(&p, &[cfg.pick(0.27, 0.44), cfg.pick(0.28, 0.44), cfg.pick(0.22, 0.4)], false), 0.06);
        let p = [l.p(s * 0.25, -2.35, 0.5), l.p(s * 0.75, -2.2, 0.72), l.p(s * 1.25, -1.75, 0.45)];
        put(f, even(&p, cfg.pick(0.24, 0.44)), 0.08);
    }
    if !cfg.fdm {
        for x in [-0.6, -0.2, 0.2, 0.6] {
            cut(f, l.cone([x, -2.45, -1.9], [x * 0.8, -2.35, -2.7], 0.1, 0.1), 0.06);
        }
    }
    // headcloth: over the crown, held by a double cord, falling behind the ears to the shoulders
    put(f, l.ell([0.0, 0.35, 1.2], [2.25, 2.5, 1.95]), 0.1);
    let mut fall = vec![add(l.ell([0.0, 1.6, -0.8], [2.35, 1.35, 2.5]), 0.4)];
    for s in [-1.0, 1.0] {
        fall.push(add(l.cone([s * 2.0, 0.3, 0.9], [s * 2.35, 0.55, -2.5], 0.62, 0.85), 0.3));
        fall.push(add(l.cone([s * 2.3, 0.5, -2.4], [s * 2.5, -0.1, -3.7], 0.85, cfg.pick(0.45, 0.55)), 0.25));
    }
    f.apply_ops(&fall);
    for x in [-1.6, -0.8, 0.0, 0.8, 1.6] {
        // folds down the back
        let p: Vec<V3> = (0..4)
            .map(f64::from)
            .filter_map(|k| f.surface_point(l.p(x * (0.7 + 0.12 * k), 0.6, 1.2 - 1.1 * k), r * v(x * 0.18, 1.0, 0.1), 4.0))
            .collect();
        if p.len() > 1 {
            cut(f, even(&p, 0.2), 0.2);
        }
    }
    let n = r * v(0.0, 0.14, 1.0).unit();
    let [u, w, _] = frame(n, UP).0;
    for (z, rad) in [(1.35, 2.42), (1.95, 2.3)] {
        let c = l.p(0.0, 0.3, z);
        let wide = if u[0].abs() < 0.5 { 1.0 } else { 0.94 };
        let p: Vec<V3> = linspace(0.0, 2.0 * PI, 41).map(|a| c + (u * a.cos() * wide + w * a.sin()) * rad * s).collect();
        put(f, even(&p, cfg.pick(0.36, 0.45)), 0.04);
        if !cfg.fdm {
            for i in 0..26 {
                // twist of the cord
                let a = f64::from(i) * (2.0 * PI / 26.0);
                let q = c + (u * a.cos() + w * a.sin()) * rad * s * 1.12;
                let t = -u * a.sin() + w * a.cos();
                cut(f, Cone(q - t * 0.12 - n * 0.32, q + t * 0.12 + n * 0.32, 0.1, 0.1), 0.05);
            }
        }
    }
    l.p(0.0, 0.35, 3.15)[2] - top()
}

/// Kid on tiptoe under the cup: forefeet on a loose stone, neck stretched up, tongue out.
fn goat(cfg: &Cfg, f: &mut Field) {
    let g = FLOOR;
    let (rump, chest) = (at(8.3, 0.2, g + 4.7), at(5.2, -4.9, g + 6.1));
    let ax = (chest - rump).unit();
    let side = ax.cross(UP).unit();
    let flat = |p: V3| p.zip(v(1.0, 1.0, 0.0), |a, b| a * b);
    put(f, Cuboid(at(4.6, -6.0, g + 0.45), v(1.9, 1.5, 0.75), 0.25, rot(4.0, 0.0, 25.0)), 0.05); // loose stone
    let hd = at(2.2, -8.2, g + 9.4); // back of the skull
    let up = v(-0.75, -0.1, 0.62).unit(); // muzzle direction
    let mut ops = vec![
        add(Cone(rump, chest, 1.65, 1.75), 0.3),
        add(Ellipsoid((rump + chest) / 2.0 - UP * 0.35, v(1.7, 1.7, 1.55), M3::ID), 0.6),
        add(Cone(chest + UP * 0.3 + ax * 0.3, hd, 1.4, 0.85), 0.7),
        add(Sphere(hd, 1.15), 0.3),
        add(Cone(hd, hd + up * 1.9, 1.0, 0.68), 0.35),
    ];
    for (s, dx) in [(1.0, 0.0), (-1.0, 0.5)] {
        let h = rump + side * s * 0.8 - UP * 0.4; // hind leg: thigh, hock, cannon
        let kn = h + ax * 0.9 - UP * 1.5 + side * s * 0.2;
        let hk = h - ax * (0.75 - dx * 0.4) - UP * 2.4 + side * s * 0.25;
        let ft = flat(h) + v(0.0, 0.0, top() + g + 0.55) - flat(ax) * (0.3 - dx) + side * s * 0.3;
        ops.extend([add(Cone(h, kn, 1.25, 0.85), 0.4), add(Cone(kn, hk, 0.75, 0.52), 0.2), add(Cone(hk, ft, 0.52, 0.5), 0.1)]);
        let c = chest + side * s * 0.75 - UP * 0.7; // foreleg
        let (fk, ff) = (c - UP * 2.0 - flat(ax) * 0.1, at(4.7, -5.9, g + 1.75) + side * s * 0.75);
        ops.extend([add(Cone(c, fk, 0.9, 0.62), 0.4), add(Sphere(fk, 0.62), 0.15), add(Cone(fk, ff, 0.52, 0.5), 0.1)]);
        for q in [ft, ff] {
            ops.push(add(Disc::new(q + UP * 0.05, q - UP * 0.6, 0.55, 0.68), 0.04));
        }
    }
    f.apply_ops(&ops);
    let nu = (UP - up * UP.dot(up)).unit(); // top of the head
    let sd = up.cross(nu);
    let l = Local::new(hd, M3([sd, -up, nu]), 1.0);
    cut(f, l.cone([-0.8, -2.45, -0.18], [0.8, -2.45, -0.18], 0.17, 0.17), 0.05);
    put(f, l.cone([0.0, -2.0, -0.3], [0.0, -2.95, -0.42], cfg.pick(0.36, 0.5), cfg.pick(0.3, 0.46)), 0.05); // tongue
    for s in [-1.0, 1.0] {
        put(f, l.sphere([s * 0.82, -0.75, 0.42], 0.36), 0.04);
        put(f, l.ell([s * 0.8, -0.7, 0.75], [0.35, 0.45, 0.2]), 0.1);
        if !cfg.fdm {
            cut(f, l.sphere([s * 0.3, -2.55, 0.35], 0.12), 0.03);
        }
        put(f, l.ell_r([s * 1.45, 0.45, -0.1], [1.05, 0.62, cfg.pick(0.36, 0.52)], rot(0.0, s * 28.0, 0.0)), 0.15); // ears hanging out sideways
        put(f, l.cone([s * 0.4, 0.25, 0.85], [s * 0.55, 1.0, 1.75], cfg.pick(0.4, 0.52), cfg.pick(0.28, 0.46)), 0.08); // horn buds
    }
    let t = rump - ax * 1.4 + UP * 0.8;
    put(f, Cone(t, t - ax * 0.6 + UP * 1.0, 0.6, cfg.pick(0.38, 0.5)), 0.2); // tail up
    if !cfg.fdm {
        // coat: short combed strokes along the back and flanks
        let mut rng = Rng::new(3);
        for _ in 0..60 {
            let p = rump + (chest - rump) * rng.uniform(-0.1, 1.0);
            let a = rng.uniform(-1.9, 1.9);
            let o = UP * a.cos() + side * a.sin();
            if let Some(q) = f.surface_point(p, o, 3.0) {
                let r = q - ax * 0.75 - UP * 0.12 * a.sin().abs();
                cut(f, Cone(q, r, 0.13, 0.08), 0.08);
            }
        }
    }
}

/// Wet paving, the curb of the well and the water jar behind him.
fn ground(cfg: &Cfg, f: &mut Field, r_top: f64) {
    let n1 = Noise2::new(2.4, 1746);
    let wc = [-14.6, 0.5]; // middle of the well
    let wet = [-0.4, -8.6];
    let h_top = top();
    let paving = move |p: V3| {
        let (x0, y0) = (p[0], p[1]);
        let (x, y) = (x0 * 0.9 - y0 * 0.436, y0 * 0.9 + x0 * 0.436);
        let row = (y / 3.5).floor();
        let x = x + 1.7 * modulo(row, 2.0);
        let col = (x / 4.2).floor();
        let e = (2.1 - (modulo(x / 4.2, 1.0) - 0.5).abs() * 4.2).min(1.75 - (modulo(y / 3.5, 1.0) - 0.5).abs() * 3.5);
        let top = FLOOR + 0.08 * (12.9 * col + 78.2 * row).sin() + 0.09 * n1.at(x0, y0);
        let mut top = top - 0.34 * (1.0 - e / 0.3).clamp(0.0, 1.0);
        let a = (y0 - wet[1]).atan2(x0 - wet[0]); // wet patch: a level film with rings where the drops land
        let q = (x0 - wet[0]).hypot((y0 - wet[1]) * 1.25) - 3.3 - 0.45 * (3.0 * a + 1.0).sin() - 0.25 * (5.0 * a).sin();
        let film = FLOOR + 0.12 + 0.12 * (2.0 * PI * (x0 - wet[0]).hypot(y0 - wet[1]) / 1.15).cos();
        let t = (0.5 - q / 0.3).clamp(0.0, 1.0);
        top = top * (1.0 - t) + (top - 0.1).max(film) * t;
        let rw = (x0 - wc[0]).hypot(y0 - wc[1]); // water in the well
        if rw < 5.6 {
            top = 0.9 + 0.12 * (2.0 * PI * rw / 1.3).cos();
        }
        let r = x0.hypot(y0);
        top -= 0.4 * ((r - r_top + 0.9) / 0.8).clamp(0.0, 1.0);
        (0.7 * (p[2] - h_top - top)).max(r - r_top - 1.0)
    };
    put(f, Func(paving, at(-r_top - 1.0, -r_top - 1.0, -0.7), at(r_top + 1.0, r_top + 1.0, 1.8)), 0.0);
    let mut rng = Rng::new(5);
    for (z0, h, n0) in [(0.0, 2.1, 0.0), (2.05, 1.9, 0.5)] {
        // curb: two courses of worn stones on a circle
        for k in -4..=4 {
            let a = ((f64::from(k) + n0) * 24.0).to_radians();
            let c = at(wc[0] + 6.6 * a.cos(), wc[1] + 6.6 * a.sin(), z0 + h / 2.0 + 0.15);
            if c[0].hypot(c[1]) > r_top + 0.5 {
                continue;
            }
            let e = v(1.35 + rng.uniform(-0.06, 0.08), 1.33, h / 2.0 + 0.12);
            put(f, Cuboid(c, e, 0.3, rot(rng.uniform(-2.0, 2.0), 0.0, a.to_degrees())), 0.05);
        }
    }
    let wall = move |p: V3| (((p[0] - wc[0]).hypot(p[1] - wc[1]) - 6.55).abs() - 0.95).max((p[2] - h_top - 1.8).abs() - 1.8);
    put(f, Func(wall, at(-r_top - 1.0, -9.0, -0.1), at(-6.5, 9.0, 3.7)), 0.05);
    // water jar behind him
    let c = at(4.7, 8.0, FLOOR);
    for (z0, z1, r0, r1) in [(-0.2, 0.5, 1.1, 1.2), (0.4, 2.6, 1.2, 2.1), (2.6, 4.2, 2.1, 1.75), (4.2, 5.2, 1.75, 0.95), (5.2, 6.0, 0.95, 0.9), (6.0, 6.7, 0.95, 1.4)] {
        put(f, Disc::new(c + UP * z0, c + UP * z1, r0, r1), 0.25);
    }
    cut(f, Ellipsoid(c + UP * 6.9, v(0.95, 0.95, 0.9), M3::ID), 0.08);
    for (z, r) in [(2.6, 2.05), (3.5, 1.93)] {
        put(f, Ring(c + UP * z, UP, r, cfg.pick(0.2, 0.3)), 0.08);
    }
    for s in [-1.0, 1.0] {
        let o = v(0.8 * s, 0.6 * s, 0.0);
        let p = spline(&[c + o * 0.9 + UP * 5.7, c + o * 1.9 + UP * 5.7, c + o * 2.15 + UP * 4.8, c + o * 1.75 + UP * 3.7], 4);
        put(f, even(&p, cfg.pick(0.36, 0.52)), 0.1);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (r, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(at(-r, -r, -0.7), at(r, r, 28.5), cfg.vox(0.128));
    ground(cfg, &mut f, r_top);
    legs(cfg, &mut f);
    put(&mut f, tunic(), 0.08);
    strap(cfg, &mut f, &tunic())?;
    skin(cfg, &mut f)?;
    let crown = head(cfg, &mut f);
    arms(cfg, &mut f);
    pour(cfg, &mut f);
    goat(cfg, &mut f);
    let fuller = cfg.pick(0.02, 0.04); // a hair fuller, for the wall-thickness limit
    f.map(|_, d| d - fuller);
    let mut built: Built = finish(cfg, f, DIAM)?.into();
    built.info.push(("crown", crown));
    Ok(built)
}

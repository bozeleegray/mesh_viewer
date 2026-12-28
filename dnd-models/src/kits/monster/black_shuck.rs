//! Head and paws of the Black Shuck (`_head` and `_paw` of `detailed/black_shuck.py`), for the big lofted hounds.
use super::loft::{cord, Loft};
use crate::geom::{linspace, rot, v, UP, V3};
use crate::sdf::{Cone, Ellipsoid, Field, Local};
use crate::Cfg;
use std::f64::consts::PI;

fn row(l: &Local, q: V3, w: f64, a: f64, b: f64) -> [f64; 6] {
    let c = l.p(q);
    [c[0], c[1], c[2], w * l.s, a * l.s, b * l.s]
}

/// A big splayed paw at the end of the leg `wr`: c is the middle of the sole. `s` scales it.
pub fn paw(cfg: &Cfg, f: &mut Field, wr: V3, c: V3, yaw: f64, s: f64) {
    let (sin, cos) = yaw.to_radians().sin_cos();
    let (fwd, side) = (v(sin, -cos, 0.0), v(cos, sin, 0.0));
    f.add(Cone(wr, c + UP * 1.15 * s - fwd * 0.4, 1.2 * s, 1.35 * s), 0.5);
    f.add(Ellipsoid(c + UP * 0.85 * s, v(1.75, 1.75, 0.95) * s, rot(0.0, 0.0, yaw)), 0.5);
    for (k, spread, l) in [(-1.5, -0.3, 1.35), (-0.5, -0.09, 1.85), (0.5, 0.09, 1.85), (1.5, 0.3, 1.35)] {
        let d = (fwd + side * spread).unit();
        let r = c + side * k * 0.98 * s + fwd * 0.3 * s;
        let kn = r + d * l * 0.45 * s + UP * 1.35 * s;
        let tip = r + d * l * s + UP * 0.62 * s;
        f.add(Cone(r + UP * s, kn, 0.84 * s, 0.9 * s), 0.22);
        f.add(Cone(kn, tip, 0.88 * s, 0.78 * s), 0.12);
        let cl = tip + d * 0.35 * s + UP * 0.18 * s;
        let rt = cfg.pick(0.2, 0.42_f64);
        let claw = [cl, cl + d * 0.75 * s + UP * 0.08, cl + d * 1.3 * s - UP * 0.65 * s];
        f.add(cord(&claw, &[0.46, rt.max(0.38), rt]), 0.08);
    }
}

/// Head in the frame l (x its left, -y toward the nose): jaws open, saucer eyes, the ears laid back.
pub fn head(cfg: &Cfg, f: &mut Field, l: &Local) {
    let up = l.r.0[2];
    let at = |y: f64, z: f64, w: f64, a: f64, b: f64| row(l, v(0.0, y, z), w, a, b);
    let skull = [
        at(2.2, 0.0, 2.0, 1.6, 2.0),
        at(0.0, 0.25, 2.6, 1.9, 2.3),
        at(-2.0, 0.25, 2.3, 1.6, 2.0),
        at(-3.5, -0.1, 1.85, 1.5, 1.45),
        at(-5.4, -0.3, 1.62, 1.35, 1.25),
        at(-7.1, -0.35, 1.6, 1.3, 1.25),
        at(-8.1, -0.45, 1.2, 1.05, 0.95),
    ];
    f.add(Loft::new(&skull, Some(up), 18), 0.7);
    // lower jaw, swung open about the corner of the mouth
    let j = Local { c: l.p(v(0.0, -0.6, -1.5)), r: l.r * rot(33.0, 0.0, 0.0), s: l.s };
    let at = |y: f64, z: f64, w: f64, a: f64, b: f64| row(&j, v(0.0, y, z), w, a, b);
    let jaw = [
        at(0.8, 0.0, 2.1, 0.9, 1.3),
        at(-1.6, -0.3, 1.85, 0.6, 1.35),
        at(-4.0, -0.4, 1.5, 0.55, 1.1),
        at(-5.9, -0.4, 1.38, 0.55, 1.0),
        at(-7.0, -0.3, 1.0, 0.5, 0.8),
    ];
    f.add(Loft::new(&jaw, Some(up), 16), 0.5);
    f.sub(j.ball(v(0.0, -4.0, 0.42), v(0.92, 3.0, 0.5)), 0.15); // floor of the mouth
    f.sub(l.ball(v(0.0, -4.6, -1.75), v(0.95, 2.9, 0.42)), 0.15); // palate
    f.sub(l.cone(v(0.0, -1.6, -1.7), v(0.0, -4.0, -2.3), 0.85, 0.9), 0.3); // throat
    let tr = cfg.pick(0.17, 0.36_f64);
    for sx in [-1.0, 1.0] {
        let p = |x: f64, y: f64, z: f64| l.p(v(sx * x, y, z));
        let q = |x: f64, y: f64, z: f64| j.p(v(sx * x, y, z));
        f.add(l.ball(v(sx * 1.75, -0.9, -0.95), v(0.85, 1.75, 1.35)), 0.5); // jaw muscle
        f.add(l.cone(v(sx * 2.25, -0.8, -0.1), v(sx * 1.6, -3.4, -0.25), 0.55, 0.4), 0.35); // cheekbone
        // flews: the upper lip, folded back off the teeth and joined to the lower one behind them
        let corner = p(1.62, -2.2, -2.3);
        let upper = [corner, p(1.78, -3.4, -1.7), p(1.68, -5.0, -1.4), p(1.58, -6.9, -1.45), p(0.95, -8.15, -1.2)];
        f.add(cord(&upper, &[0.42, 0.45, 0.45, 0.5, 0.4]), 0.22);
        let lower = [corner, q(1.62, -3.0, 0.1), q(1.42, -4.8, 0.08), q(1.2, -6.2, 0.08)];
        f.add(cord(&lower, &[0.42, 0.36, 0.33, 0.3]), 0.2);
        for i in 0..4 {
            // wrinkles up the side of the muzzle
            let y = -4.1 - 0.85 * i as f64;
            let line = [p(0.25, y + 0.25, 1.15 - 0.05 * i as f64), p(1.0, y, 0.8), p(1.6, y + 0.15, 0.1), p(1.7, y + 0.5, -0.6)];
            f.sub(cord(&line, &[0.12, 0.22, 0.22, 0.1]), 0.18);
        }
        for (y, len, r) in [(-7.4, 1.95, 0.5), (-6.3, 0.75, 0.36), (-5.4, 0.9, 0.4), (-4.45, 1.0, 0.43), (-3.5, 0.8, 0.4)] {
            let x = if y > -7.0 { 1.22 } else { 1.08 };
            f.add(l.cone(v(sx * x, y, -1.35), v(sx * (x + 0.05), y + 0.12 * len, -1.55 - len), r, tr), 0.05);
        }
        for (y, len, r) in [(-6.35, 1.75, 0.46), (-5.3, 0.75, 0.36), (-4.4, 0.85, 0.38), (-3.5, 0.75, 0.36)] {
            let x = if y > -6.0 { 1.14 } else { 0.92 };
            f.add(j.cone(v(sx * x, y, 0.0), v(sx * (x + 0.05), y + 0.1, 0.2 + len), r, tr), 0.05);
        }
        for x in [0.22, 0.62] {
            let y = 0.4 * x;
            f.add(l.cone(v(sx * x, -8.0 + y, -1.2), v(sx * x, -8.05 + y, -1.95), 0.27, tr.max(0.2)), 0.04);
            f.add(j.cone(v(sx * x * 0.85, -7.05 + y, 0.0), v(sx * x * 0.85, -7.05 + y, 0.6), 0.26, tr.max(0.2)), 0.04);
        }
        // saucer eye: socket, great domed ball, lids, burning ring and pupil
        let e = v(sx * 1.42, -2.75, 0.78);
        let a = v(sx * 0.62, -1.0, 0.18).unit();
        f.sub(l.ball(e + a * 0.5, v(1.15, 1.0, 1.05)), 0.3);
        f.add(l.sphere(e, 1.02), 0.0);
        let b = (UP - a * a[2]).unit();
        let w = a.cross(b);
        let ring = |r: f64, d: f64| {
            linspace(0.0, 2.0 * PI, 17).map(|q| l.p(e + a * d + (w * q.cos() + b * q.sin()) * r)).collect::<Vec<_>>()
        };
        f.add(cord(&ring(0.98, 0.32), &[0.25; 17]), 0.14);
        f.sub(cord(&ring(0.5, 0.9), &[0.13; 17]), 0.05);
        // brow: heavy, drawn down to the nose
        f.add(l.cone(v(sx * 1.55, -1.2, 1.25), v(sx * 0.55, -3.6, 1.35), 0.5, 0.42), 0.6);
        // nostril
        f.add(l.ball(v(sx * 0.5, -8.25, 0.3), v(0.62, 0.65, 0.58)), 0.2);
        f.sub(l.ell(v(sx * 0.62, -8.85, 0.27), v(0.27, 0.36, 0.23), rot(0.0, sx * 25.0, 0.0)), 0.06);
        // ears laid back, the left one torn
        let (b, tip) = (v(sx * 1.75, 0.6, 1.5), v(sx * 3.5, 4.0, 3.3));
        let ax = (tip - b).unit();
        let op = v(sx * 0.75, -0.9, 0.6).unit();
        let op = (op - ax * op.dot(ax)).unit();
        let (wd, len) = (ax.cross(op), (tip - b).len());
        let th = cfg.pick(0.42, 0.58);
        let q = |t: f64, dz: f64| b + ax * len * t + op * (dz - 0.3 * (PI * t).sin());
        let blade = |t0: f64, t1: f64, dz: f64, th: f64, wide: &[f64]| {
            let ts = linspace(t0, t1, wide.len());
            ts.zip(wide).map(|(t, &k)| at6(l.p(q(t, dz)), th, k)).collect::<Vec<_>>()
        };
        let ear = blade(0.0, 1.0, 0.0, th, &[1.15, 1.3, 1.1, 0.8, cfg.pick(0.35, 0.58)]);
        f.add(Loft::new(&ear, Some(l.r * wd), 16).blade(0.0), 0.25);
        let bowl = blade(0.08, 0.8, th + 0.2, 0.36, &[0.75, 0.85, 0.65, 0.4]);
        f.sub(Loft::new(&bowl, Some(l.r * wd), 12).blade(0.0), 0.15);
        if sx > 0.0 {
            f.sub(l.cone(q(0.62, 0.0) + wd * 1.5, q(0.55, 0.0) + wd * 0.35, 0.62, 0.2), 0.05);
        }
    }
    f.sub(l.cone(v(0.0, -8.95, 0.1), v(0.0, -8.45, -1.2), 0.14, 0.14), 0.08); // philtrum
    f.sub(l.cone(v(0.0, -0.6, 2.3), v(0.0, -3.6, 1.35), 0.2, 0.25), 0.4); // furrow between the brows
    // tongue: up out of the floor, over the teeth on its left and hanging
    let tongue = [
        (v(0.0, -1.6, 0.2), 0.45, 0.7),
        (v(0.05, -3.6, 0.5), 0.36, 0.9),
        (v(0.25, -5.7, 0.95), 0.32, 0.95),
        (v(0.5, -7.5, 0.7), 0.32, 1.05),
        (v(0.8, -8.1, -0.5), 0.33, 1.1),
        (v(0.95, -7.9, -1.8), 0.33, 0.8),
    ];
    let tongue = tongue.map(|(q, t, w)| at6(j.p(q), t, w));
    f.add(Loft::new(&tongue, Some(l.r.0[0]), 26).blade(0.0), 0.06);
}

/// Row of a blade: center, half thickness, half width.
fn at6(c: V3, t: f64, w: f64) -> [f64; 6] {
    [c[0], c[1], c[2], t, w, w]
}

//! Colossus (#1116), on the 50 mm Large base: the bronze giant that carried a harbour's beacon has stepped off its plinth.
//! One foot still stands in the sea, the other comes down on a harbour tower. It is far larger than its base can show, so the
//! town and the ships at its feet give the scale.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, frame, linspace, modulo, rot, v};
use crate::kits::prims::Disc;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Op, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

/// Hand closed round a rod through c along ax. back: from the rod to the palm; out: from the wrist to the knuckles.
fn grip(o: &mut Vec<Op>, c: V3, ax: V3, back: V3, out: V3, r: f64, s: f64) {
    let pp = |t: f64, a: f64, q: f64| c + ax * t + (back * a.cos() + out * a.sin()) * q;
    let mm = M3([ax, out, back]);
    o.push(add(Ellipsoid(c + back * (r + 0.75 * s) - out * 0.6 * s, v(2.35, 2.3, 1.25) * s, mm), 0.5));
    for i in 0..4 {
        let t = (i as f64 - 1.5) * 1.22 * s;
        let k = [0.94, 1.0, 0.97, 0.86][i];
        let q = r + 0.62 * s;
        let pts = [[0.35, 0.5 * s], [1.0, 0.4 * s], [1.75, 0.2 * s], [2.5, 0.05], [3.2, 0.0]]
            .into_iter()
            .map(|[a, e]| pp(t, a * k, q + e))
            .collect::<Vec<_>>();
        o.push(add(
            Tube::new(&pts, &vec![0.8, 0.8, 0.74, 0.68, 0.6].into_iter().map(|q| q * s).collect::<Vec<_>>(), false),
            0.12,
        ));
        o.push(add(Sphere(pts[1], 0.88 * s), 0.15));
    }
    let q = r + 0.65 * s;
    let th = vec![pp(1.6 * s, -0.7, q + 0.5 * s), pp(2.2 * s, -1.4, q + 0.2 * s), pp(1.6 * s, -2.1, q), pp(0.8 * s, -2.7, q)];
    o.push(add(Tube::new(&th, &vec![1.0, 0.9, 0.78, 0.66].into_iter().map(|q| q * s).collect::<Vec<_>>(), false), 0.3));
}

fn head(cfg: &Cfg, o: &mut Vec<Op>, ll: &Local) {
    let s = ll.s;
    o.push(add(ll.ell(v(0.0, 0.5, 1.0), v(2.75, 3.2, 3.0), M3::ID), 0.5));
    o.push(add(ll.ell(v(0.0, -0.9, -1.5), v(2.2, 2.2, 2.7), M3::ID), 0.9));
    o.push(add(ll.ell(v(0.0, -2.35, -3.3), v(1.15, 0.95, 0.85), M3::ID), 0.6)); // chin
    for sx in [-1.0, 1.0] {
        o.push(add(ll.ell(v(sx * 1.75, -0.6, -2.4), v(0.85, 1.6, 1.0), rot(-20.0, 0.0, 0.0)), 0.6)); // jaw
        o.push(add(ll.ell(v(sx * 1.55, -2.05, -0.75), v(0.8, 0.75, 0.6), M3::ID), 0.5)); // cheekbone
        o.push(sub(ll.ell(v(sx * 1.12, -3.0, 0.3), v(0.82, 0.85, 0.5), M3::ID), 0.2)); // socket
        o.push(add(ll.ell(v(sx * 1.1, -2.2, 0.27), v(0.68, 0.55, 0.45), M3::ID), 0.05)); // blank eye
        o.push(add(
            Tube::new(
                &[v(0.45, -3.0, 0.72), v(1.25, -3.0, 1.12), v(2.15, -2.2, 0.95)]
                    .into_iter()
                    .map(|V3([x, y, z])| ll.p(v(sx * x, y, z)))
                    .collect::<Vec<_>>(),
                &[0.42 * s, 0.45 * s, 0.36 * s],
                false,
            ),
            0.2,
        ));
        o.push(add(ll.ell(v(sx * 0.5, -3.15, -1.0), v(0.42, 0.5, 0.36), M3::ID), 0.15)); // nostril wing
        o.push(add(ll.ell(v(sx * 2.75, 0.3, -0.2), v(0.45, 0.8, 1.05), rot(0.0, 0.0, sx * 20.0)), 0.2));
    }
    o.push(add(ll.cone(v(0.0, -2.95, 0.85), v(0.0, -3.6, -0.85), 0.42, 0.52), 0.2));
    o.push(add(ll.ell(v(0.0, -2.75, -1.95), v(1.05, 0.62, 0.32), M3::ID), 0.15));
    o.push(add(ll.ell(v(0.0, -2.75, -2.5), v(0.85, 0.62, 0.34), M3::ID), 0.12));
    o.push(sub(
        Tube::new(
            &[v(-1.15, -2.85, -2.38), v(0.0, -3.5, -2.2), v(1.15, -2.85, -2.38)].into_iter().map(|p| ll.p(p)).collect::<Vec<_>>(),
            &vec![0.17 * s; 3],
            false,
        ),
        0.08,
    ));
    // curls: three rows of coiled locks below the crown
    for (z, n, k, a0, a1) in [(1.7, 13, 1.0, -62.0, 242.0), (0.3, 9, 1.02, -12.0, 192.0), (-1.2, 8, 0.96, -2.0_f64, 182.0)] {
        for i in 0..n {
            let a = (a0 + (a1 - a0) * i as f64 / (n as f64 - 1.0)).to_radians();
            let c = v(2.75 * k * a.cos(), 0.5 + 3.1 * k * a.sin(), z);
            let d = v(a.cos(), a.sin(), 0.0);
            let t = v(-d[1], d[0], 0.0);
            o.push(add(ll.ell(c, v(0.85, 0.85, 0.85), M3::ID), 0.15));
            let sp = linspace(0.0, 6.6, 12)
                .map(|w| ll.p(c + d * 0.62 + (t * (w + i as f64).cos() + UP * (w + i as f64).sin()) * (0.12 + 0.095 * w)))
                .collect::<Vec<_>>();
            o.push(add(Tube::new(&sp, &vec![0.27 * s; 12], false), 0.05));
        }
    }
    // crown
    for i in 0..48 {
        let a = 2.0 * PI * i as f64 / 48.0;
        let b = a + 2.0 * PI / 48.0;
        let q = |w: f64| ll.p(v(2.95 * w.cos(), 0.45 + 3.35 * w.sin(), 2.75 - 0.18 * w.sin()));
        o.push(add(Cone(q(a), q(b), 0.55 * s, 0.55 * s), 0.05));
    }
    for i in 0..11 {
        let a = (-90.0 + (i as f64 - 5.0) * 26.0).to_radians();
        let d = v(a.cos(), a.sin(), 0.0);
        let p = v(2.9 * d[0], 0.45 + 3.3 * d[1], 2.9);
        let ln = if [3, 8].contains(&i) { 1.6 } else { if i % 2 == 1 { 4.8 } else { 3.9 } };
        let e = p + (d * 0.42 + UP * 0.9) * ln;
        let tip = if ln < 2.0 { 0.5 } else { cfg.pick(0.38, 0.52) / s };
        o.push(add(ll.cone(p, e, 0.62, tip), 0.12));
    }
}

/// War galley, bow along local -y, deck up +z.
fn galley(cfg: &Cfg, o: &mut Vec<Op>, c: V3, mm: M3, s: f64) {
    let ll = Local { c: c, r: mm, s: s };
    let beam = cfg.pick(0.4, 0.75);
    let hull = move |p: V3| {
        let V3([x, y, z]) = mm.inv(p - c) / s;
        let u = (y / 9.0).clamp(-1.0, 1.0);
        let w = (1.0 - u.abs().powf(2.6)) * 2.0 + beam;
        let sheer = 1.1 + u.powi(4) * 1.2;
        let keel = -1.6 + u.abs().powi(3) * 1.0;
        let zz = ((z - keel) / (sheer - keel)).clamp(0.0, 1.2);
        let side = x.abs() - w * (0.12 + zz * 0.88).sqrt();
        (side * 0.8).max((z - sheer).max(keel - z)).max(y.abs() - 9.0) * s * 0.85
    };
    let e = 10.5 * s;
    o.push(add(Func(hull, c - V3::splat(e), c + V3::splat(e)), 0.1));
    o.push(sub(ll.cuboid(v(0.0, 0.3, 1.7), v(cfg.pick(1.25, 1.0), cfg.pick(6.3, 5.6), 0.75), 0.3, M3::ID), 0.1)); // sunk deck
    for y in [-4.6, -2.6, 2.8, 4.8] {
        o.push(add(ll.cuboid(v(0.0, y, 0.95), v(1.6, cfg.pick(0.4, 0.5), cfg.pick(0.35, 0.5)), 0.1, M3::ID), 0.05)); // rowing benches
    }
    o.push(add(ll.cone(v(0.0, -8.6, -0.7), v(0.0, -11.0, -0.9), 0.75, 0.5), 0.3)); // ram
    o.push(add(
        Tube::new(
            &[v(0.0, 8.4, 1.6), v(0.0, 9.6, 3.0), v(0.0, 9.2, 4.6), v(0.0, 8.0, 5.0)]
                .into_iter()
                .map(|p| ll.p(p))
                .collect::<Vec<_>>(),
            &vec![0.75, 0.62, 0.55, 0.5].into_iter().map(|q| q * s).collect::<Vec<_>>(),
            false,
        ),
        0.2,
    ));
    o.push(add(ll.cone(v(0.0, -5.8, 0.8), v(0.3, -6.4, 5.0), 0.55, 0.5), 0.15)); // snapped mast
    for sx in [-1.0, 1.0] {
        o.push(add(
            Tube::new(
                &[v(0.5, -8.6, 1.9), v(1.75, -5.0, 0.95), v(2.2, 0.0, 0.75), v(1.75, 5.0, 0.95), v(0.5, 8.6, 1.9)]
                    .into_iter()
                    .map(|V3([w, y, z])| ll.p(v(sx * w, y, z)))
                    .collect::<Vec<_>>(),
                &vec![cfg.pick(0.34, 0.5) * s; 5],
                false,
            ),
            0.08,
        ));
        for y in [-6.0, -4.4, 4.4, 6.0] {
            // stumps of the oars
            o.push(add(
                ll.cone(v(sx * 1.5, y, 0.1), v(sx * 3.0, y + 0.5, -0.9), cfg.pick(0.4, 0.52) / s, cfg.pick(0.4, 0.52) / s),
                0.1,
            ));
        }
    }
}

/// Bed of fire with n twisting tongues, the tallest in the middle.
fn flame(cfg: &Cfg, o: &mut Vec<Op>, c: V3, r: f64, h: f64, seed: u64, n: usize) {
    let mut rng = Rng::new(seed);
    o.push(add(Ellipsoid(c, v(r, r, r * 0.42), M3::ID), 0.0));
    for i in 0..n {
        let a = 2.4 * i as f64;
        let k = (i as f64 / n as f64).sqrt();
        let d = v(a.cos(), a.sin(), 0.0);
        let tw = v(-d[1], d[0], 0.0);
        let b = c + d * r * k * 0.8;
        let g = h * (1.0 - 0.55 * k) * rng.uniform(0.88, 1.05);
        let sp = spline(
            &[
                b,
                b + UP * g * 0.3 + d * 0.5 + tw * 0.5,
                b + UP * g * 0.62 + d * 0.15 - tw * 0.45,
                b + UP * g + d * 0.5 + tw * 0.7,
            ],
            6,
        );
        let t = linspace(0.0, 1.0, sp.len()).collect::<Vec<_>>();
        o.push(add(
            Tube::new(
                &sp,
                &t.iter()
                    .copied()
                    .map(|tt| (1.75 * (1.0 - 0.3 * k) * (1.0 - tt.powf(1.9))).max(cfg.pick(0.36, 0.52)))
                    .collect::<Vec<_>>(),
                false,
            ),
            0.25,
        ));
    }
}

fn house(cfg: &Cfg, o: &mut Vec<Op>, x: f64, y: f64, z: f64, w: f64, d: f64, h: f64, yaw: f64, chimney: bool) {
    let ll = Local { c: v(x, y, z), r: rot(0.0, 0.0, yaw), s: 1.0 };
    o.push(add(ll.cuboid(v(0.0, 0.0, h / 2.0 - 0.5), v(w, d, h / 2.0 + 0.5), 0.1, M3::ID), 0.0));
    let (mm, c) = (ll.r, ll.c);
    let (ribs, eave) = (cfg.pick(0.09, 0.05), cfg.pick(0.5, 0.85));
    let roof = move |p: V3| {
        let q = mm.inv(p - c);
        let rib = (q[1] * 2.0 * PI / 0.95).cos() * ribs;
        let a = (q[0].abs() * 0.75 + (q[2] - h) - ((w + 0.9) * 0.75)) / 1.25 - rib;
        let a = a.max(q[0].abs() - w - 0.55); // upright edge at the eaves
        a.max((h - eave) - q[2]).max(q[1].abs() - d - 0.35)
    };
    let e = v(w + d + 1.0, w + d + 1.0, 0.0);
    o.push(add(Func(roof, c - e + UP * (h - 1.0), c + e + UP * (h + w + 1.0)), 0.0));
    o.push(sub(ll.cuboid(v(0.0, -d, 0.8), v(0.5, 0.45, 0.95), 0.1, M3::ID), 0.0));
    for sx in [-1.0, 1.0] {
        for q in [-0.5, 0.5] {
            o.push(sub(ll.cuboid(v(sx * w, q * d, h * 0.62), v(0.4, 0.38, 0.45), 0.08, M3::ID), 0.0));
        }
    }
    o.push(sub(ll.cuboid(v(0.0, -d, h + 0.25), v(0.35, 0.8, 0.4), 0.08, M3::ID), 0.0));
    if chimney {
        o.push(add(ll.cuboid(v(w * 0.5, d * 0.4, h + w * 0.6), v(0.5, 0.5, 1.2), 0.08, M3::ID), 0.05));
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1116;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let mut rng = Rng::new(seed);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let ww = r_top + 0.5;
    let mut f = Field::new(v(-ww, -ww, hh - 0.7), v(ww, ww, hh + 76.0), cfg.vox(0.2));
    let mut o = Vec::new();
    // joints
    let hip = Pair([vv(-3.5, 0.4, 26.6), vv(3.7, -0.2, 26.8)]);
    let kn = Pair([vv(-6.2, -0.4, 15.0), vv(7.0, -9.2, 21.6)]);
    let an = Pair([vv(-7.6, 4.2, 4.2), vv(7.4, -7.6, 9.6)]);
    let toe = Pair([v(-0.28, -1.0, -0.1).unit(), v(0.2, -1.0, -0.12).unit()]);
    let sh = Pair([vv(-8.4, -0.6, 43.6), vv(8.3, 0.2, 42.0)]);
    let el = Pair([vv(-16.2, 0.6, 47.2), vv(13.6, 2.6, 32.6)]);
    let wr = Pair([vv(-16.4, -4.2, 56.0), vv(15.0, -4.6, 27.0)]);
    // trunk
    o.push(add(Ellipsoid(vv(0.0, 0.2, 27.2), v(5.9, 4.3, 3.6), M3::ID), 0.0));
    o.push(add(Ellipsoid(vv(0.0, -0.2, 32.0), v(5.1, 3.7, 5.0), M3::ID), 1.6));
    o.push(add(Ellipsoid(vv(0.0, -0.2, 39.0), v(7.0, 4.7, 5.6), rot(0.0, -4.0, 0.0)), 1.8));
    o.push(add(Cone(vv(-6.6, -0.2, 43.0), vv(6.6, 0.1, 42.0), 2.9, 2.9), 1.6));
    o.push(add(Cone(vv(0.0, 0.3, 43.0), vv(0.2, -1.0, 47.6), 3.0, 2.3), 1.2));
    for sx in [-1.0, 1.0] {
        o.push(add(Cone(vv(sx * 1.6, 0.6, 46.0), vv(sx * 6.2, 0.2, 44.4), 1.5, 1.6), 0.9)); // trapezius
        o.push(add(Cuboid(vv(sx * 3.15, -3.35, 40.6 - sx * 0.3), v(3.0, 1.35, 2.1), 1.3, rot(12.0, sx * 8.0, -sx * 16.0)), 0.55));
        o.push(add(Ellipsoid(vv(sx * 6.0, 1.2, 38.0), v(2.2, 3.2, 5.2), rot(0.0, sx * 12.0, 0.0)), 0.9)); // broad back muscle
        o.push(add(Ellipsoid(vv(sx * 4.7, -1.0, 30.6), v(1.6, 2.7, 2.2), M3::ID), 0.6)); // flank over the belt
        for k in 0..3 {
            o.push(add(Ellipsoid(vv(sx * 1.25, -3.35 + 0.1 * k as f64, 36.1 - 2.3 * k as f64), v(1.3, 0.95, 1.1), M3::ID), 0.25));
            o.push(add(
                Ellipsoid(
                    vv(sx * (4.5 - 0.15 * k as f64), -2.7, 36.4 - 1.5 * k as f64),
                    v(1.5, 0.8, 0.6),
                    rot(0.0, sx * 25.0, sx * 30.0),
                ),
                0.6,
            ));
        }
    }
    // legs
    for sx in [-1.0, 1.0] {
        let (a, b, c) = (hip[sx], kn[sx], an[sx]);
        let (d1, d2) = ((b - a).unit(), (c - b).unit());
        let fr = (v(0.0, -1.0, 0.0) - d1 * -d1[1]).unit(); // front of the thigh
        o.push(add(Tube::new(&[a, (a + b) / 2.0, b], &[3.7, 3.35, 2.3], false), 1.0));
        for (q, e, r) in [(0.42, 1.0, 2.3), (0.72, 0.9, 1.7)] {
            for sd in [-1.0, 1.0] {
                let x = d1.cross(fr);
                o.push(add(Ellipsoid(a + (b - a) * q + fr * e + x * sd * 1.35, v(3.1, r * 0.75, r), M3([d1, x, fr])), 0.4));
            }
        }
        let fr2 = (v(toe[sx][0], toe[sx][1], 0.0) - d2 * v(toe[sx][0], toe[sx][1], 0.0).dot(d2)).unit();
        o.push(add(Sphere(b + fr2 * 0.9, 1.75), 0.45)); // kneecap
        o.push(add(Tube::new(&[b, b + (c - b) * 0.3 - fr2 * 0.6, b + (c - b) * 0.7, c], &[2.2, 2.45, 1.75, 1.6], false), 0.8));
        for sd in [-1.0, 1.0] {
            o.push(add(
                Ellipsoid(
                    b + (c - b) * 0.33 - fr2 * 1.3 + d2.cross(fr2) * sd * 0.85,
                    v(3.3, 1.2, 1.5),
                    M3([d2, d2.cross(fr2), fr2]),
                ),
                0.45,
            ));
        }
        o.push(add(Cone(b + d2 * 2.0 + fr2 * 1.35, c + fr2 * 0.6, 0.8, 0.8), 0.6)); // shin bone
        // foot
        let t = toe[sx];
        let x = t.cross(UP).unit();
        let up = x.cross(t);
        let mf = M3([x, t, up]);
        o.push(add(Ellipsoid(c - up * 1.6 - t * 1.0, v(1.7, 1.9, 1.5), mf), 0.8));
        o.push(add(Cone(c + t * 0.5 - up * 0.5, c + t * 4.6 - up * 2.0, 1.7, 1.25), 0.9));
        o.push(add(Ellipsoid(c + t * 4.0 - up * 2.3, v(2.3, 2.2, 0.95), mf), 0.5));
        o.push(add(Cuboid(c + t * 2.2 - up * 3.2, v(2.35, 5.2, 0.45), 0.4, mf), 0.15)); // sole of the sandal
        let inn = if (x[0] * sx) < 0.0 { 1 } else { -1 };
        for i in 0..5 {
            let u = inn as f64 * (1.65 - 0.86 * i as f64);
            let r = [0.78, 0.6, 0.56, 0.53, 0.5][i];
            let ln = 6.6 - 0.35 * i as f64;
            o.push(add(
                Tube::new(
                    &[
                        c + t * (ln - 1.9) + x * u - up * 2.0,
                        c + t * (ln - 0.6) + x * u * 1.05 - up * 1.95,
                        c + t * ln + x * u * 1.05 - up * 2.4,
                    ],
                    &[r, r, r * 0.95],
                    false,
                ),
                0.12,
            ));
        }
        for q in [1.7, 3.5] {
            // sandal straps
            o.push(add(
                Tube::new(
                    &[
                        v(-1.0, 2.1, 2.9),
                        v(-1.0, 1.55, 1.2 + q * 0.2),
                        v(1.0, 0.0, -0.75 + q * 0.42),
                        v(1.0, 1.55, 1.2 + q * 0.2),
                        v(1.0, 2.1, 2.9),
                    ]
                    .into_iter()
                    .map(|V3([sd, w, z])| c + t * (q + 0.6) + x * sd * w - up * z)
                    .collect::<Vec<_>>(),
                    &vec![0.42; 5],
                    false,
                ),
                0.1,
            ));
        }
    }
    // arms
    for sx in [-1.0, 1.0] {
        let (a, b, c) = (sh[sx], el[sx], wr[sx]);
        let (d1, d2) = ((b - a).unit(), (c - b).unit());
        let (m1u, m1v, m1w) = frame(d1, UP);
        let m1 = M3([m1w, m1v, m1u]);
        let bend = (c - b - d1 * (c - b).dot(d1)).unit();
        o.push(add(Ellipsoid(a + d1 * 0.9, v(3.6, 3.0, 3.0), m1), 0.8));
        o.push(add(Tube::new(&[a, (a + b) / 2.0, b], &[2.6, 2.2, 1.85], false), 0.8));
        o.push(add(Ellipsoid(a + (b - a) * 0.6 + bend * 0.95, v(2.7, 1.55, 1.55), m1), 0.35));
        o.push(add(Ellipsoid(a + (b - a) * 0.55 - bend * 0.95, v(3.0, 1.5, 1.5), m1), 0.4));
        o.push(add(Tube::new(&[b, b + (c - b) * 0.3, b + (c - b) * 0.7, c], &[1.85, 2.2, 1.75, 1.4], false), 0.6));
        let bend = (bend - d2 * bend.dot(d2)).unit();
        let side = d2.cross(bend);
        o.push(add(Ellipsoid(b + (c - b) * 0.28 + side * 0.8, v(2.8, 1.3, 1.5), M3([d2, side, bend])), 0.45));
        // bracer
        for q in [0.5, 0.86] {
            let p = b + (c - b) * q;
            let r = if q < 0.6 { 2.15 } else { 1.8 };
            o.push(add(Disc(p, d2, r, 0.45, 0.25), 0.12));
        }
    }
    f.apply_ops(&o);
    // plate seams and rivets
    let pair = |a: Pair<V3>, b: Pair<V3>, reach: f64, at: [f64; 2]| [-1.0, 1.0].map(|s| (a[s], b[s], reach, at));
    let limbs = [pair(hip, kn, 5.0, [0.5, 0.88]), pair(kn, an, 4.0, [0.2, 0.62]), pair(sh, el, 4.0, [0.42, 0.85])].concat();
    let mut riv = Vec::new();
    for (a, b, rr, ts) in limbs.iter().copied() {
        let ax = b - a;
        let ln = ax.len();
        let ax = ax / ln;
        let (u, vvv, _) = frame(ax, UP);
        for q in ts.iter().copied() {
            for k in 0..11 {
                let w = 2.0 * PI * k as f64 / 11.0;
                riv.push((a + ax * (q * ln - 0.85), u * w.cos() + vvv * w.sin(), rr));
            }
        }
    }
    let seam = 32.4; // round the trunk
    for k in 0..20 {
        let w = 2.0 * PI * k as f64 / 20.0;
        riv.push((vv(0.0, 0.0, seam + 0.9), v(w.cos(), w.sin(), 0.1), 8.0));
    }
    let nz = Noise3::new(1.7, seed);
    let line = |x: f64| (1.6 - x.abs() / 0.17).clamp(0.0, 1.0);
    let arm = [0.3, 0.6, 1.0].map(|q| sh[1.0] + (el[1.0] - sh[1.0]) * q);
    f.ripple(0.6, |p| {
        let mut groove: f64 = 0.0;
        for &(a, b, rr, ts) in &limbs {
            let ln = (b - a).len();
            let ax = (b - a) / ln;
            let t = (p - a).dot(ax);
            if (p - a - ax * t).len() < rr {
                groove = groove.max(line(t - ts[0] * ln)).max(line(t - ts[1] * ln));
            }
        }
        if p[0].abs() < 9.0 && arm.iter().all(|&q| (p - q).len() > 3.2) {
            groove = groove.max(line(p[2] - hh - seam - 0.12 * p[0].abs()));
        }
        0.26 * groove + 0.05 * nz.at(p)
    });
    let pts = riv.iter().copied().map(|(p, d, t)| f.surface_point(p, d, t)).collect::<Vec<_>>();
    for p in pts.iter().copied() {
        if let Some(p) = p {
            f.add(Sphere(p, cfg.pick(0.4, 0.5)), 0.05);
        }
    }
    // torn flank with the iron frame inside
    let mut o = Vec::new();
    let hc = vv(-5.7, -2.7, 35.6);
    let n = v(-0.75, -0.75, 0.05).unit();
    let (u, vvv, _) = frame(n, UP);
    let edge = linspace(0.0, 2.0 * PI, 14 + 1)
        .take(14)
        .map(|a| 2.5 + 0.55 * (3.0 * a + 1.0).sin() + 0.45 * (5.0 * a).sin())
        .collect::<Vec<_>>();
    let ring = linspace(0.0, 2.0 * PI, 14 + 1)
        .take(14)
        .zip(edge.iter().copied())
        .map(|(a, r)| hc + (u * a.cos() * 0.85 + vvv * a.sin() * 1.15) * r)
        .collect::<Vec<_>>();
    for p in ring.iter().copied() {
        let q = (p + hc) / 2.0;
        o.push(sub(Cone(p + n * 2.0 - (p - hc) * 0.25, q - n * 1.6, 0.8, 1.2), 0.08));
    }
    o.push(sub(Ellipsoid(hc, v(2.3, 3.2, 2.9), M3([u, vvv, n])), 0.1));
    for k in [-1.25, 1.25] {
        o.push(add(
            Cone(
                hc - n * 1.7 + u * k * 0.7 - vvv * 3.2,
                hc - n * 1.7 + u * k * 0.7 + vvv * 3.2,
                cfg.pick(0.42, 0.52),
                cfg.pick(0.42, 0.52),
            ),
            0.05,
        ));
    }
    for k in [-1.5, 0.0, 1.5] {
        o.push(add(
            Cone(hc - n * 1.8 + vvv * k - u * 2.2, hc - n * 1.8 + vvv * k + u * 2.2, cfg.pick(0.42, 0.52), cfg.pick(0.42, 0.52)),
            0.05,
        ));
    }
    f.apply_ops(&o);
    // kilt: straps that slide down over whatever is under them
    let mut o = Vec::new();
    o.push(add(Ellipsoid(vv(0.0, 0.2, 25.0), v(5.8, 4.4, 4.4), M3::ID), 0.8));
    f.apply_ops(&o);
    let mut o = Vec::new();
    let drape = |p: V3, out: V3, ln: f64, gap: f64| {
        let mut path = vec![p];
        for _ in 0..(ln / 0.5) as usize {
            let mut q = path[path.len() - 1] + (out * 0.16 - UP).unit() * 0.5;
            for _ in 0..8 {
                let d0 = f.sample(q);
                if d0 >= gap || d0 > 50.0 {
                    break;
                }
                let g = V3(M3::ID.0.map(|e| f.sample(q + e * 0.4) - f.sample(q - e * 0.4)));
                q = q + (g + out * 0.05).unit() * (gap - d0).min(0.5);
            }
            path.push(path[path.len() - 1] + (q - path[path.len() - 1]).unit() * 0.5);
        }
        path
    };
    let ns = cfg.choose(24, 20);
    for (ln, gap, off) in [(8.0, 0.25, 0.0), (4.6, 0.75, 0.5)] {
        for i in 0..ns {
            let a = 2.0 * PI * (i as f64 + off) / ns as f64;
            let d = v(a.cos(), a.sin(), 0.0);
            let p0 = vv(5.75 * d[0], 0.2 + 4.35 * d[1], 28.0) + d * gap;
            let path = drape(p0, d, ln, gap).into_iter().step_by(2).collect::<Vec<_>>();
            let x = d.cross(UP);
            let r = cfg.pick(0.52, 0.6);
            for sd in [-0.35, 0.35] {
                // two cords make one flat strap
                o.push(add(
                    Tube::new(&path.iter().copied().map(|p| p + x * sd).collect::<Vec<_>>(), &vec![r; path.len()], false),
                    0.1,
                ));
            }
            o.push(add(Sphere(path[path.len() - 1], r * 1.5), 0.12));
        }
    }
    for i in 0..60 {
        // belt
        let (a, b) = (2.0 * PI * i as f64 / 60.0, 2.0 * PI * (i as f64 + 1.0) / 60.0);
        let q = |w: f64, z: f64| vv(6.0 * w.cos(), 0.2 + 4.6 * w.sin(), z);
        for [z, r] in [[28.3, 0.85], [29.2, 0.45], [27.4, 0.45]] {
            o.push(add(Cone(q(a, z), q(b, z), r, r), 0.05));
        }
    }
    let bc = vv(0.0, -4.9, 28.3);
    o.push(add(Disc(bc, v(0.0, -1.0, 0.0), 1.7, 0.7, 0.25), 0.05));
    for i in 0..12 {
        let a = 2.0 * PI * i as f64 / 12.0;
        let d = v(a.cos(), 0.0, a.sin());
        o.push(add(Cone(bc + d * 1.2 - v(0.0, 0.35, 0.0), bc + d * 2.5 + v(0.0, 0.05, 0.0), 0.5, 0.36), 0.08));
    }
    o.push(add(Sphere(bc - v(0.0, 0.5, 0.0), 0.95), 0.05));
    // cloak
    let th = cfg.pick(0.72, 0.9);
    let cloak = move |p: V3| {
        let z = p[2] - hh;
        let t = ((44.5 - z) / 35.0).clamp(0.0, 1.0);
        let xc = 0.8 + 3.2 * t.powf(1.5);
        let hw = 7.4 + 3.0 * t;
        let x = p[0] - xc;
        let fold = (x * 1.12 + 1.6 * t + 0.6 * (z * 0.16).sin()).sin() + 0.35 * (x * 2.1 + 2.0 - z * 0.1).sin();
        let yc = 4.7 + 5.5 * t.powf(1.35) - 0.035 * x.powi(2) * (1.0 - 0.6 * t) + (0.22 + 1.15 * t) * fold;
        let slope = (0.22 + 1.15 * t)
            * (1.12 * (x * 1.12 + 1.6 * t + 0.6 * (z * 0.16).sin()).cos() + 0.735 * (x * 2.1 + 2.0 - z * 0.1).cos())
            - 0.07 * x * (1.0 - 0.6 * t);
        let d = (p[1] - yc).abs() / (1.0 + slope.powi(2)).sqrt() - th;
        let hem = 9.4 + 0.9 * (x * 0.8 + 0.6).sin();
        d.max(x.abs() - hw).max((hem - z).max(z - 44.2)) * 0.9
    };
    o.push(add(Func(cloak, vv(-9.0, 0.0, 7.0), vv(16.0, 14.0, 45.0)), 0.35));
    for sx in [-1.0, 1.0] {
        // rolled side hems
        let mut pts = Vec::new();
        for z in linspace(43.8, 10.0, 24) {
            let t = (44.5 - z) / 35.0;
            let x = sx * (7.0 + 3.0 * t);
            let fold = (x * 1.12 + 1.6 * t + 0.6 * (z * 0.16).sin()).sin() + 0.35 * (x * 2.1 + 2.0 - z * 0.1).sin();
            pts.push(vv(
                x + 0.8 + 3.2 * t.powf(1.5),
                4.7 + 5.5 * t.powf(1.35) - 0.035 * x.powi(2) * (1.0 - 0.6 * t) + (0.22 + 1.15 * t) * fold,
                z,
            ));
        }
        o.push(add(Tube::new(&pts, &vec![cfg.pick(0.74, 0.9); 24], false), 0.2));
    }
    // roll of cloth over the shoulders and across the chest to the pin
    let pin = vv(6.2, -3.6, 43.4);
    for (k, [dz, r]) in [[0.0, 1.0], [-1.15, 0.85], [-2.1, 0.7]].into_iter().enumerate() {
        let pts = vec![
            vv(-7.0 + k as f64 * 0.5, 4.0, 43.2 + dz),
            vv(-1.0, 4.4, 44.6 + dz),
            vv(4.5, 3.6, 45.2 + dz),
            vv(7.6, 1.0, 45.6 + dz * 0.6),
            vv(7.4 + k as f64 * 0.4, -1.8, 45.0 + dz * 0.5),
            pin,
        ];
        o.push(add(Tube::new(&spline(&pts, 6), &vec![r; 31], false), 0.3));
    }
    o.push(add(Disc(pin, v(0.35, -1.0, 0.35).unit(), 1.6, 0.8, 0.25), 0.08));
    o.push(add(Sphere(pin + v(0.35, -1.0, 0.35).unit() * 0.8, 0.8), 0.05));
    // head
    let hs = 1.12;
    let hl = Local { c: vv(0.3, -2.0, 51.2), r: rot(12.0, 0.0, 10.0), s: hs };
    head(cfg, &mut o, &hl);
    f.apply_ops(&o);
    // beacon and hand
    let mut o = Vec::new();
    let back = v(-1.0, 0.0, 0.0);
    let out = v(0.0, -1.0, 0.0);
    let gc = wr[-1.0] + v(1.5, -2.2, 1.6);
    let rs = 1.15;
    o.push(add(Cone(gc - UP * 4.6, gc + UP * 5.0, rs, rs), 0.0));
    o.push(add(Sphere(gc - UP * 5.0, 1.75), 0.2));
    o.push(add(Cone(gc - UP * 6.2, gc - UP * 7.4, 0.9, 0.5), 0.2));
    o.push(add(Disc(gc + UP * 3.6, UP, 1.9, 0.45, 0.25), 0.1));
    let bz = gc[2] + 4.2;
    let bowl = move |p: V3| {
        let rr = (p[0] - gc[0]).hypot(p[1] - gc[1]);
        let z = p[2] - bz;
        let ang = (p[1] - gc[1]).atan2(p[0] - gc[0]);
        let prof = 1.3
            + 3.7 * (z / 4.0).clamp(0.0, 1.0).sqrt()
            + (if z < 3.0 { 0.14 * (16.0 * ang).cos() * z.clamp(0.0, 1.0) } else { 0.0 });
        ((rr - prof) * 0.7).max((-z).max(z - 4.0))
    };
    o.push(add(Func(bowl, gc + v(-6.0, -6.0, 3.8), gc + v(6.0, 6.0, 9.0)), 0.15));
    for i in 0..48 {
        let (a, b) = (2.0 * PI * i as f64 / 48.0, 2.0 * PI * (i as f64 + 1.0) / 48.0);
        let q = |w: f64| v(gc[0] + 5.05 * w.cos(), gc[1] + 5.05 * w.sin(), bz + 3.8);
        o.push(add(Cone(q(a), q(b), 0.62, 0.62), 0.05));
    }
    flame(cfg, &mut o, v(gc[0], gc[1], bz + 3.6), 4.3, 9.2, 7, 11);
    grip(&mut o, gc, UP, back, out, rs, 0.98);
    o.push(add(Cone(wr[-1.0], gc + back * (rs + 0.7) - out * 0.8, 1.45, 1.4), 0.5));
    // galley and hand
    let gax = v(0.1, -1.0, -0.16).unit();
    let gb = (v(1.0, 0.1, 0.12) - gax * v(1.0, 0.1, 0.12).dot(gax)).unit();
    let go = gax.cross(gb);
    let go = if go[2] < 0.0 { go } else { -go };
    let c2 = wr[1.0] + v(-0.3, -1.4, -3.4);
    let mg = M3([(-gax).cross(-go).unit(), -gax, -go]);
    galley(cfg, &mut o, c2 - go * 0.2, mg, 1.15);
    grip(&mut o, c2, gax, gb, go, 1.95, 1.1);
    o.push(add(Cone(wr[1.0], c2 + gb * 2.8 - go * 0.6, 1.45, 1.5), 0.6));
    f.apply_ops(&o);
    // ground: sea to the right, quay to the left
    let mut o = Vec::new();
    let qx = move |y: f64| 0.6 + 0.12 * y;
    let (n1, n2) = (Noise3::new(3.2, seed + 1), Noise3::new(1.1, seed + 2));
    let sea = move |p: V3| {
        let z0 = 0.0;
        let w = 0.75 * (0.62 * p[0] + 0.95 * p[1] + 1.3 * n1.at(v(p[0], p[1], z0))).sin();
        let rr = (p[0] - an[-1.0][0]).hypot((p[1] - an[-1.0][1] + 1.0) * 0.8);
        let ringw = 0.7 * ((rr - 5.4) * 1.5).cos() * (-((rr - 5.4) / 3.2).powi(2)).exp();
        let fade = ((r_top - 0.3 - p[0].hypot(p[1])) / 1.4).clamp(0.0, 1.0);
        let top = hh + (1.15 + w.abs() * 1.0 + ringw + 0.12 * n2.at(v(p[0], p[1], z0))) * fade;
        ((p[2] - top) * 0.75).max(p[0] - qx(p[1]) - 0.8)
    };
    o.push(add(Func(sea, vv(-ww, -ww, -1.0), vv(5.0, ww, 4.0)), 0.0));
    let nv = Noise3::new(1.3, seed + 3);
    let qh = 2.9;
    let nv = Arc::new(nv);
    let paving = nv.clone();
    let quay = move |p: V3| {
        let z = p[2] - hh;
        let course = if z < qh - 0.5 { (1.4 - (modulo(z + 0.1, 1.15) - 0.55 + 0.0).abs() / 0.16).clamp(0.0, 1.0) } else { 0.0 };
        let rowi = ((z + 0.1 - 0.55) / 1.15).floor();
        let joint = if z < qh - 0.5 { (1.4 - (modulo(p[1] + rowi * 1.4, 2.8) - 1.4).abs() / 0.16).clamp(0.0, 1.0) } else { 0.0 };
        let side = qx(p[1]) - p[0] + 0.22 * course.max(joint) + 0.05 * paving.at(p);
        let (px, py) = (modulo(p[0] + 0.9 * (p[1] / 1.8).floor(), 2.4) - 1.2, modulo(p[1], 1.8) - 0.9);
        let pav = (1.4 - (px.abs() - 1.2).abs().min((py.abs() - 0.9).abs()) / 0.16).clamp(0.0, 1.0);
        let top = z - qh + 0.22 * pav + 0.07 * paving.at(p);
        let rim = p[0].hypot(p[1]) - (r_top - 0.6) + 0.22 * course;
        side.max(top).max(rim)
    };
    o.push(add(Func(quay, vv(-4.0, -ww, -1.0), vv(ww, ww, 4.0)), 0.0));
    for y in [-19.0, -2.0, 9.5] {
        // bollards
        let x = qx(y) + 1.0;
        o.push(add(Cone(vv(x, y, qh - 0.5), vv(x, y, qh + 0.9), 0.5, 0.5), 0.05));
        o.push(add(Sphere(vv(x, y, qh + 1.1), 0.72), 0.05));
    }
    // tower under the foot: split, leaning apart
    let tc = vv(8.0, -10.2, qh);
    let tower = move |p: V3| {
        let (x, y, z) = (p[0] - tc[0], p[1] - tc[1], p[2] - tc[2]);
        let (a, rr) = (y.atan2(x), x.hypot(y));
        let r0 = 5.0 - 0.1 * z;
        let cc = (1.4 - (modulo(z, 1.05) - 0.52).abs() / 0.15).clamp(0.0, 1.0);
        let j = (1.4 - (modulo(a * 5.0 + 1.0 * ((z + 0.52) / 1.05).floor(), 2.094) - 1.047).abs() / 0.15).clamp(0.0, 1.0);
        let side = rr - r0 + 0.24 * cc.max(j);
        let top = z - 3.3 - 0.8 * (2.0 * a + 0.5).sin() - 0.8 * nv.at(v(p[0], p[1], p[2] * 0.0)) - 0.7 * (5.0 * a).sin();
        side.max((top * 0.7).max(-z - 1.0)) * 0.9
    };
    o.push(add(Func(tower, tc + v(-6.0, -6.0, -1.0), tc + v(6.0, 6.0, 6.5)), 0.0));
    o.push(sub(Cuboid(tc + v(-1.0, -5.0, 0.9), v(0.75, 1.0, 1.4), 0.3, M3::ID), 0.0)); // gate
    for (a, tl, _) in [(-2.5_f64, 0.5_f64, 5.0_f64), (-0.95, -0.5, 4.5), (0.4, 0.4, 5.0)] {
        // cracks
        let d = v(a.cos(), a.sin(), 0.0);
        let ss = v(-d[1], d[0], 0.0);
        o.push(sub(
            Tube::new(
                &[[0.0, 5.0], [tl, 3.4], [-tl * 0.6, 2.0], [tl * 0.5, 0.8]]
                    .into_iter()
                    .map(|[w, z]| tc + d * 4.9 + ss * w + UP * z)
                    .collect::<Vec<_>>(),
                &[0.5, 0.42, 0.34, 0.26],
                false,
            ),
            0.05,
        ));
    }
    // stones thrown out by the blow, and pieces of the battlement
    for _ in 0..20 {
        let a = rng.uniform(-2.9, 0.5);
        let r = rng.uniform(5.2, 8.6);
        let p = tc + v(a.cos() * r, a.sin() * r, 0.25);
        if p[0].hypot(p[1]) > r_top - 2.0 || p[0] < qx(p[1]) + 1.2 {
            continue;
        }
        let e = V3(std::array::from_fn(|_| rng.uniform(0.55, 1.05)));
        o.push(add(Cuboid(p, e, 0.12, rot(rng.uniform(-40.0, 40.0), rng.uniform(-40.0, 40.0), rng.uniform(-40.0, 40.0))), 0.05));
    }
    for [a, rr] in [[2.6_f64, 4.4_f64], [-0.4, 4.3]] {
        let p = tc + v(a.cos() * rr, a.sin() * rr, 2.9);
        o.push(add(Cuboid(p, v(0.8, 1.0, 1.6), 0.12, rot(0.0, 14.0 * a.cos(), a.to_degrees())), 0.05));
    }
    let zq = hh + qh;
    house(cfg, &mut o, 7.0, 16.6, zq, 2.3, 2.9, 3.6, 12.0, true);
    house(cfg, &mut o, 13.6, 13.0, zq, 2.0, 2.5, 3.0, -38.0, false);
    house(cfg, &mut o, 18.6, 6.4, zq, 1.9, 2.4, 3.4, -68.0, true);
    house(cfg, &mut o, 15.2, 1.2, zq, 1.7, 2.1, 2.7, -80.0, false);
    house(cfg, &mut o, 19.4, -4.6, zq, 1.6, 2.0, 2.9, -96.0, false);
    // boats
    for [x, y, yaw, s, z] in [[-15.6, -10.2, 38.0, 0.52, 2.0], [-16.5, 11.5, -25.0, 0.45, 2.0]] {
        let mm = rot(6.0, 10.0, yaw);
        let ll = Local { c: vv(x, y, z), r: mm, s: s };
        let nn = 9;
        o.push(add(
            Tube::new(
                &(0..nn + 1)
                    .map(|i| {
                        ll.p(v(
                            0.0,
                            -7.0 + 14.0 * i as f64 / nn as f64,
                            0.5 + 1.3 * (i as f64 / nn as f64 * 2.0 - 1.0).abs().powi(3),
                        ))
                    })
                    .collect::<Vec<_>>(),
                &(0..nn + 1).map(|i| s * (0.7 + 2.3 * (PI * i as f64 / nn as f64).sin().powf(0.7))).collect::<Vec<_>>(),
                false,
            ),
            0.1,
        ));
        o.push(sub(ll.ell(v(0.0, 0.0, 3.6), v(2.3, 5.4, 2.2), M3::ID), 0.1));
        o.push(add(Cone(ll.p(v(0.0, -0.8, -0.5)), ll.p(v(0.0, -0.8, 13.0)), cfg.pick(0.42, 0.55), cfg.pick(0.42, 0.55)), 0.15));
        // full sail
        let c0 = ll.p(v(0.0, -1.2, 8.2));
        let th = cfg.pick(0.4, 0.56) / s;
        let sail = move |p: V3| {
            let q = mm.inv(p - c0) / s;
            let yb = (1.0 - (q[0] / 4.6).powi(2)) * -1.7 * (1.0 - (q[2] / 5.2).powi(2) * 0.8) + 0.9;
            ((q[1] - yb).abs() - th).max(q[0].abs() - 3.6 + q[2] * 0.12).max(q[2].abs() - 3.9) * s * 0.85
        };
        o.push(add(Func(sail, c0 - V3::splat(5.0 * s) - V3::splat(1.0), c0 + V3::splat(5.0 * s) + V3::splat(1.0)), 0.15));
    }
    // splash round the shin
    let ac = an[-1.0] + v(-0.1, -1.4, 0.0);
    for i in 0..17 {
        let a = 2.0 * PI * i as f64 / 17.0 + rng.uniform(-0.1, 0.1);
        let d = v(a.cos(), a.sin(), 0.0);
        let b = v(ac[0], ac[1], hh + 1.0) + d.zip(v(3.7, 6.2, 0.0), |a, b| a * b);
        if b[0] > qx(b[1]) - 0.8 {
            continue;
        }
        let h = rng.uniform(2.6, 4.8);
        let sp = vec![b, b + UP * h * 0.5 + d * 0.35, b + UP * h * 0.85 + d * 1.0, b + UP * h * 0.9 + d * 1.8];
        o.push(add(Tube::new(&spline(&sp, 4), &linspace(1.25, cfg.pick(0.42, 0.56), 13).collect::<Vec<_>>(), false), 0.6));
        if i % 3 == 0 {
            o.push(add(Sphere(sp[sp.len() - 1] + d * 0.1, 0.62), 0.15));
        }
    }
    f.apply_ops(&o);
    f.floor(hh - 0.6);
    f.within(r_top - 0.2);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    f.fill_voids();
    let head_top = hl.p(v(0.0, 0.5, 4.0))[2] - hh;
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    let mut parts = base.union(&f.to_solid()?).decompose();
    parts.sort_by(|a, b| b.volume().total_cmp(&a.volume()));
    // only crumbs may be dropped
    if let Some(q) = parts[1..].iter().find(|q| q.volume() > 0.05) {
        return Err(format!("detached piece of {:.2} mm3", q.volume()).into());
    }
    figure(parts.swap_remove(0), &[("head_top", head_top)])
}

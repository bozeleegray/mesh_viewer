//! Okubi, Medium, 25 mm base: the great head of Japanese folklore, an enormous woman's face that looms out of the
//! rain clouds at night, grinning with blackened teeth (ohaguro), her hair wild. She leans down over a shrine gate no
//! higher than her chin, and the one traveller on the path has dropped his lantern and thrown up an arm.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, linspace, rot, smoothstep, v};
use crate::kits::loft;
use crate::kits::loft::Loft;
use crate::kits::monster::loft::curve3;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Local, Op, Prim, Ring, Sphere, add, smax, smin, sub};
use crate::{Built, Cfg, Result, figure};
use rayon::prelude::*;
use std::f64::consts::PI;
use std::sync::Arc;

const SKULL: V3 = v(0.0, 1.6, 2.2);
const SKULL_R: V3 = v(7.1, 7.0, 7.5);
/// `loft.cord`, never thinner than 1.1 mm on FDM.
fn cord(cfg: &Cfg, pts: &[V3], rs: &[f64]) -> Loft {
    loft::cord(pts, &rs.iter().map(|&r| cfg.pick(r, r.max(0.55))).collect::<Vec<_>>())
}

/// (upper edge, lower edge) of the open mouth at x: a crescent with its corners pulled up.
fn mouth_z(x: f64) -> [f64; 2] {
    let q = (x.abs() / 4.3).clamp(0.0, 1.0);
    [-4.55 + 1.55 * q * q, -7.15 + 4.15 * q.powf(2.2)]
}

/// Front of the jaws (the arch the teeth stand in) at x.
fn face_y(x: f64, _z: f64) -> f64 {
    -5.5 + 0.13 * x * x
}

/// Masses of the face.
fn face_ops(ll: &Local) -> Vec<Op> {
    let mut o = Vec::new();
    o.push(add(ll.ell(SKULL, SKULL_R, M3::ID), 0.0));
    o.push(add(ll.ell(v(0.0, -0.4, -2.6), v(5.7, 5.7, 6.0), M3::ID), 2.4));
    o.push(add(ll.ell(v(0.0, -2.6, -7.6), v(2.9, 2.7, 2.2), M3::ID), 1.6));
    o.push(add(ll.ell(v(0.0, -4.6, -8.5), v(1.5, 1.2, 1.05), M3::ID), 0.9)); // chin
    o.push(add(ll.ell(v(0.0, -4.4, 5.0), v(3.8, 1.5, 2.6), M3::ID), 1.6)); // forehead
    for s in [-1.0, 1.0] {
        // cheek pushed up by the grin
        o.push(add(ll.ell(v(s * 3.75, -4.0, -1.9), v(1.75, 1.45, 1.35), rot(0.0, s * 22.0, 0.0)), 1.1));
        o.push(add(ll.ell(v(s * 4.6, -2.0, -5.0), v(1.2, 2.0, 2.2), M3::ID), 1.2)); // jowl
        o.push(add(ll.ell(v(s * 2.6, -5.1, 3.1), v(2.1, 0.9, 0.65), rot(0.0, s * -14.0, s * 10.0)), 0.8)); // brow ridge
    }
    o
}

fn mouth_cut(&ll: &Local) -> impl Prim {
    let f = move |p: V3| {
        let (dx, dy, dz) = (p[0] - ll.c[0], p[1] - ll.c[1], p[2] - ll.c[2]);
        let [x, y, z] = ll.r.inv(v(dx, dy, dz)).0;
        let [hi, lo] = mouth_z(x);
        let d = (z - hi).max(lo - z) * 0.85;
        let d = smax(d, x.abs() - 4.25, 0.3);
        smax(d, y + 2.6, 0.5) // back wall of the mouth
    };
    let c = ll.p(v(0.0, -5.0, -5.2));
    Func(f, c - V3::splat(5.6), c + V3::splat(5.6))
}

/// Eyelid: a shell t thick round the ball (c, r), on the far side of a plane `off` from its center.
fn lid(c: V3, r: f64, t: f64, n: V3, off: f64) -> impl Prim {
    let (n, m) = (n.unit(), V3::splat(r + t + 0.2));
    Func(move |p: V3| smax((p - c).len() - (r + t), off - (p - c).dot(n), 0.18), c - m, c + m)
}

fn features(cfg: &Cfg, ll: &Local) -> Vec<Op> {
    let mut o = Vec::new();
    // mouth: cut, tongue, teeth, lips
    o.push(sub(mouth_cut(ll), 0.25));
    o.push(add(ll.ell(v(0.0, -3.6, -6.9), v(2.3, 1.8, 0.85), rot(-12.0, 0.0, 0.0)), 0.2));
    o.push(sub(ll.cone(v(0.0, -5.6, -6.2), v(0.0, -3.0, -6.0), 0.16, 0.16), 0.15));
    let n = cfg.choose(8, 6);
    for row in [0, 1] {
        let m = if row == 0 { n } else { n - 1 };
        for i in 0..m {
            let x = (i as f64 - (m as f64 - 1.0) / 2.0) * (7.3 / n as f64) * (if row == 0 { 1.0 } else { 0.92 });
            let z = mouth_z(x)[row];
            let a = (0.26 * x).atan().to_degrees();
            let gap = mouth_z(x)[0] - mouth_z(x)[1];
            let h = (if row == 0 { 0.86_f64 } else { 0.62 }).min(gap * 0.42);
            let y = face_y(x, z) + (if row == 0 { 0.3 } else { 0.5 });
            let w = 7.3 / n as f64 / 2.0 * (if row == 0 { 0.99 } else { 0.92 });
            let k = if row == 0 { -1.0 } else { 1.0 };
            o.push(add(ll.cuboid(v(x, y + 0.25, z + k * (h - 0.45)), v(w, 0.62, h + 0.25), 0.26, rot(0.0, 0.0, a)), 0.0));
        }
    }
    let xs = linspace(-4.35, 4.35, 13).collect::<Vec<_>>();
    for (row, r) in [(0, 0.44), (1, 0.56)] {
        let (mut pts, mut rs) = (Vec::new(), Vec::new());
        for x in xs.iter().copied() {
            let z = mouth_z(x)[row];
            let q = 1.0 - (x.abs() / 4.35).powi(2);
            let bow = if row == 0 {
                0.22 * (-((x.abs() - 0.75) / 0.5).powi(2)).exp() - 0.12 * (-(x / 0.35).powi(2)).exp()
            } else {
                0.0
            };
            pts.push(ll.p(v(x, face_y(x, z) - 0.2 * q - 0.05, z + (if row == 0 { 0.34 + bow } else { -0.34 }))));
            rs.push(0.3 + (r - 0.3) * q.powf(0.6));
        }
        o.push(add(cord(cfg, &pts, &rs), 0.22));
    }
    for s in [-1.0, 1.0] {
        // dimpled corner and the crease from the nose round it
        let c = curve3(
            &[
                ll.p(v(s * 1.75, -6.1, -1.9)),
                ll.p(v(s * 3.3, -5.6, -2.55)),
                ll.p(v(s * 4.75, -4.3, -3.1)),
                ll.p(v(s * 5.35, -3.3, -4.6)),
                ll.p(v(s * 4.7, -3.5, -6.4)),
            ],
            9,
        );
        o.push(sub(loft::cord(&c, &[0.2, 0.28, 0.32, 0.34, 0.34, 0.32, 0.28, 0.22, 0.12]), 0.4));
    }
    let c = vec![ll.p(v(-1.5, -5.75, -8.05)), ll.p(v(0.0, -6.0, -7.95)), ll.p(v(1.5, -5.75, -8.05))];
    o.push(sub(loft::cord(&c, &[0.1, 0.24, 0.1]), 0.35)); // under the lower lip
    // nose
    o.push(add(
        Loft::new(
            &[
                (v(0.0, -5.2, 2.9), 0.75, 0.6, 0.8),
                (v(0.0, -5.9, 1.4), 0.62, 0.7, 0.9),
                (v(0.0, -6.6, -0.2), 0.72, 0.75, 1.0),
                (v(0.0, -7.2, -1.35), 0.95, 0.75, 0.8),
            ]
            .into_iter()
            .map(|(q, a, h, d)| (ll.p(q), a, h, d))
            .collect::<Vec<_>>(),
            ll.r * v(0.0, -1.0, 0.25),
            14,
        ),
        0.7,
    ));
    o.push(add(ll.ell(v(0.0, -7.3, -1.5), v(0.85, 0.8, 0.72), M3::ID), 0.35));
    for s in [-1.0, 1.0] {
        o.push(add(ll.ell(v(s * 1.05, -6.55, -1.72), v(0.66, 0.85, 0.58), rot(0.0, 0.0, s * 18.0)), 0.25));
        o.push(sub(ll.ell(v(s * 0.55, -7.0, -2.2), v(0.3, 0.5, 0.34), rot(0.0, 0.0, s * 15.0)), 0.12));
        o.push(sub(
            loft::cord(
                &[ll.p(v(s * 1.5, -7.0, -1.2)), ll.p(v(s * 1.85, -6.3, -1.25)), ll.p(v(s * 1.8, -5.9, -2.0))],
                &[0.1, 0.16, 0.12],
            ),
            0.15,
        ));
    }
    o.push(sub(ll.cone(v(0.0, -6.75, -2.6), v(0.0, -6.35, -3.6), 0.2, 0.2), 0.25)); // philtrum
    // eyes: she stares down at the gate
    for s in [-1.0, 1.0] {
        let e = v(s * 2.75, -4.55, 1.1);
        o.push(sub(ll.ell(e + v(0.0, -1.1, 0.0), v(2.05, 1.3, 1.45), rot(0.0, s * -10.0, s * 12.0)), 0.7));
        let c = ll.p(e);
        o.push(add(Sphere(c, 1.6), 0.0));
        let look = (ll.r * v(-s * 0.1, -1.0, -0.36)).unit();
        if !cfg.fdm {
            o.push(add(Ring(c + look * 1.43, look.unit(), 0.76, 0.16), 0.08));
        }
        o.push(sub(Sphere(c + look * 1.72, cfg.pick(0.42, 0.5)), 0.05));
        let up = ll.r * v(s * 0.2, 0.36, 1.0); // tilted up at the outer corner
        o.push(add(lid(c, 1.6, cfg.pick(0.38, 0.6), up, 0.52), 0.12));
        o.push(add(lid(c, 1.6, cfg.pick(0.32, 0.6), ll.r * v(-s * 0.1, 0.42, -1.0), 0.72), 0.2));
        // crease over the lid, bag under it, crow's feet
        o.push(sub(
            loft::cord(
                &[
                    ll.p(v(s * 1.05, -5.6, 1.9)),
                    ll.p(v(s * 1.9, -6.0, 2.85)),
                    ll.p(v(s * 3.1, -5.75, 3.05)),
                    ll.p(v(s * 4.5, -4.5, 2.5)),
                ],
                &[0.1, 0.17, 0.18, 0.1],
            ),
            0.2,
        ));
        o.push(sub(
            loft::cord(
                &[ll.p(v(s * 1.3, -5.95, -0.35)), ll.p(v(s * 2.5, -5.95, -0.85)), ll.p(v(s * 3.9, -5.2, -0.55))],
                &[0.1, 0.2, 0.1],
            ),
            0.25,
        ));
        for (z0, z1) in [(1.6, 2.3), (1.15, 1.2), (0.7, 0.1)] {
            o.push(sub(ll.cone(v(s * 4.75, -4.25, z0), v(s * 5.75, -3.1, z1), 0.15, 0.08), 0.2));
        }
        // smudged court brow, high on the forehead
        o.push(add(ll.ell(v(s * 2.35, -5.35, 5.25), v(1.25, 0.62, 0.66), rot(-18.0, s * -16.0, s * 16.0)), 0.15));
    }
    for x in [-0.45, 0.45] {
        // frown
        o.push(sub(ll.cone(v(x, -5.95, 2.7), v(x * 1.5, -6.0, 3.9), 0.15, 0.08), 0.2));
    }
    o
}

/// Combed cap of hair with the face left open.
fn scalp_ops(&ll: &Local) -> Vec<Op> {
    let (c, r) = (SKULL, SKULL_R + V3::splat(0.75));
    let f = move |p: V3| {
        let (dx, dy, dz) = (p[0] - ll.c[0], p[1] - ll.c[1], p[2] - ll.c[2]);
        let [x, y, z] = ll.r.inv(v(dx, dy, dz)).0;
        let q = vec![x - c[0], y - c[1], z - c[2]];
        let k0 = q.iter().copied().zip(r.0.into_iter()).map(|(a, b)| (a / b).powi(2)).sum::<f64>().sqrt();
        let k1 = q.iter().copied().zip(r.0.into_iter()).map(|(a, b)| (a / b.powi(2)).powi(2)).sum::<f64>().sqrt() + 1e-06;
        let d = k0 * (k0 - 1.0) / k1;
        let az = q[1].atan2(q[0].abs() + 0.3);
        let d = d - 0.13 * (az * 24.0).cos() * (q[0].hypot(q[1]) / 3.5).clamp(0.0, 1.0);
        let d = d + (if y < 5.0 { (-(x / 0.35).powi(2)).exp() * 0.5 } else { 0.0 }); // the parting
        let top = 7.5 - 0.055 * x * x;
        // window on the face
        let win = smax(((x / 6.0).powi(2) + ((z + 1.0).min(0.0) / 11.0).powi(2)).sqrt() * 6.0 - 6.0, z - top, 1.5);
        smax(d, -smax(win, y - 0.4, 0.8), 0.35)
    };
    let p = ll.p(c);
    vec![add(Func(f, p - V3::splat(8.8), p + V3::splat(8.8)), 0.0)]
}

/// A lock from the parting over the skull at azimuth az (0 = out to the side, 90 = back), then on through pts
/// (radius from the axis, drop below the skull's centre, swing along the tangent).
fn strand(cfg: &Cfg, ll: &Local, az: f64, y0: f64, pts: &[V3], w: f64, t: f64, s: f64) -> Vec<Op> {
    let a = az.to_radians();
    let out = v(s * a.cos(), a.sin(), 0.0);
    let tan = v(-s * a.sin(), a.cos(), 0.0);
    let rad = 1.0 / ((a.cos() / SKULL_R[0]).powi(2) + (a.sin() / SKULL_R[1]).powi(2)).sqrt() + 0.75;
    let st = v(0.0, y0, 0.0);
    let mut rows = Vec::new();
    for q in [12.0_f64, 38.0, 64.0, 90.0] {
        let b = q.to_radians();
        rows.push(SKULL + st * b.cos() + out * rad * b.sin() + v(0.0, 0.0, (SKULL_R[2] + 0.55) * b.cos()));
    }
    rows.extend(pts.iter().copied().map(|V3([r, z, vv])| SKULL + out * r + tan * vv + v(0.0, 0.0, -z)).collect::<Vec<_>>());
    let n = rows.len();
    let tip = cfg.pick(0.3, 0.55);
    let mut out_rows = Vec::new();
    for (i, q) in rows.iter().copied().enumerate() {
        let u = i as f64 / (n as f64 - 1.0);
        let prof = if u < 0.6 { (0.45 + 2.2 * u).min(1.0) } else { 1.0 - ((u - 0.6) / 0.4).powf(1.6) };
        let hw = tip.max(w * prof);
        let mut p = ll.p(q);
        let inside = (11.55 / p[0].hypot(p[1])).min(1.0);
        (p[0], p[1]) = (p[0] * inside, p[1] * inside); // stay over the base
        out_rows.push((p, tip.max(t * (1.0 - 0.35 * u)), hw, hw));
    }
    Loft::new(&out_rows, ll.r * tan, n * 3).blade(cfg.pick(0.2, 0.0)).pieces(4)
}

fn hair_ops(cfg: &Cfg, ll: &Local, rng: &mut Rng) -> Vec<Op> {
    let mut ops = Vec::new();
    // side locks: down past the cheeks, then blown outward and curled up at the ends
    let nn = cfg.choose(9, 7);
    for s in [-1.0, 1.0] {
        for (i, az) in linspace(-24.0, 62.0, nn).enumerate() {
            let y0 = -4.6 + 5.0 * i as f64 / (nn as f64 - 1.0);
            let j = rng.uniforms(-1.0, 1.0, 6);
            let drop = (if i % 2 == 1 { 9.5 } else { 12.5 }) + j[0];
            let flare = 1.6 + 0.6 * j[1] + (if s > 0.0 { 0.9 } else { 0.0 });
            let pts = vec![
                v(7.4 + 0.2 * j[2], 4.0, 0.4),
                v(7.0 + 0.3 * j[3], 8.0, 0.9 + 0.3 * j[4]),
                v(7.5, drop, 1.3),
                v(7.7 + 0.6 * flare, drop + 2.0, 0.9 + 0.5 * j[5]),
                v(8.0 + flare, drop + 2.9, 0.1),
                v(8.9 + flare, drop + 2.5, -0.5),
            ];
            ops.extend(strand(cfg, ll, az, y0, &pts, 1.15, 0.62, s));
        }
        for (i, [az, z, r, vv]) in
            [[-4.0, 2.0, 10.6, -0.6], [20.0, -0.6, 11.0, 0.6], [44.0, 3.4, 10.6, 0.5]].into_iter().enumerate()
        {
            // loose flyaways
            let z = z + (if s > 0.0 { 1.4 } else { 0.0 });
            let pts = vec![
                v(8.0, z + 1.2, vv * 0.3),
                v(8.7, z + 3.0, vv * 1.2),
                v(r - 1.1, z + 4.4, vv * 1.0),
                v(r - 0.4, z + 5.2, vv * 0.2),
                v(r + 0.3, z + 5.0, -vv * 0.6),
            ];
            ops.extend(strand(cfg, ll, az, -2.5 + 2.0 * i as f64, &pts, 0.85, 0.52, s));
        }
    }
    // curtain down the back
    let nn = cfg.choose(11, 8);
    for (lay, (_dr, dz)) in [(0.0, 0.0), (0.0, -4.0)].into_iter().enumerate() {
        for (i, az) in linspace(58.0, 122.0, nn - lay).enumerate() {
            let j = rng.uniforms(-1.0, 1.0, 4);
            let dr = 0.75 * lay as f64 + 0.35 * (i % 2) as f64;
            let pts = vec![
                v(7.2 + dr, 4.5, 0.5 * j[0]),
                v(6.0 + dr, 9.0, 1.0 * j[0]),
                v(5.0 + dr, 13.0 + dz, 0.9 * j[1]),
                v(4.9 + dr, 16.2 + dz + j[2], 0.6 * j[1]),
                v(5.3 + dr, 18.2 + dz + j[2], 0.9 * j[1]),
            ];
            ops.extend(strand(cfg, ll, az, 0.8, &pts, 1.35, 0.7, 1.0));
        }
    }
    ops
}

/// Half-moon comb slipping out over her right temple, two pins on the left.
fn comb_ops(cfg: &Cfg, ll: &Local) -> Vec<Op> {
    let mut o = Vec::new();
    let n = v(-0.55, -0.35, 0.75).unit();
    let c = SKULL + n * 8.6;
    let (_u, vv, _) = frame(n, v(0.0, 1.0, 0.0));
    let b = (n * 1.0 + vv * 0.25).unit();
    let mm = M3([vv.cross(b).unit(), (vv - b * vv.dot(b)).unit(), b]);
    let half = cfg.pick(0.42, 0.65);
    let hh = Local { c: ll.p(c), r: ll.r * M3([mm.0[1], b.cross(mm.0[1]), b]), s: 1.0 };
    let f = move |p: V3| {
        let (dx, dy, dz) = (p[0] - hh.c[0], p[1] - hh.c[1], p[2] - hh.c[2]);
        let [x, y, z] = hh.r.inv(v(dx, dy, dz)).0;
        let rad = ((x / 2.7).powi(2) + (z / 2.0).powi(2)).sqrt();
        let d = smax((rad - 1.0) * 2.0, y.abs() - half, 0.2);
        let d = smax(d, -z - 1.2, 0.1);
        let teeth = if z < 0.35 { if (x * 2.0 * PI / 0.75).cos() > 0.1 { 0.16 } else { 0.0 } } else { 0.0 };
        (d + teeth) + (if z > 0.35 { (-((rad - 0.72) / 0.07).powi(2)).exp() * 0.14 } else { 0.0 })
    };
    o.push(add(Func(f, hh.c - V3::splat(3.2), hh.c + V3::splat(3.2)), 0.05));
    for (dz, dy) in [(0.62, -0.42), (0.36, -0.1)] {
        let d = v(0.86, dy, dz).unit();
        let (p, q) = (ll.p(SKULL + d * 6.6), ll.p(SKULL + d * 10.9 + v(0.0, 0.0, 0.5)));
        o.push(add(cord(cfg, &[p, (p + q) / 2.0, q], &vec![cfg.pick(0.42, 0.62); 3]), 0.05));
        o.push(add(Sphere(q, 0.85), 0.08));
        for i in 0..5 {
            let (u, vv, w) = frame(q - p, UP);
            let t = 2.0 * PI * i as f64 / 5.0;
            o.push(add(Sphere(q + (u * t.cos() + vv * t.sin()) * 0.8 + w * 0.2, cfg.pick(0.42, 0.55)), 0.06));
        }
    }
    o
}

/// Scrolled cloud lobe, its spiral facing n.
fn volute(cfg: &Cfg, c: V3, r: f64, n: V3, hand: f64, turn: f64, flat: f64) -> Op {
    let (u, vv, w) = frame(n.unit(), UP);
    let ee = Ellipsoid(c, v(r, r, r * flat), M3([u, vv, w]));
    let pitch = r / 2.35;
    let amp = cfg.pick(0.2, 0.24) * (0.55 + r / 5.0).min(1.25);
    let f = move |p: V3| {
        let (dx, dy, dz) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let (a, b) = (u[0] * dx + u[1] * dy + u[2] * dz, vv[0] * dx + vv[1] * dy + vv[2] * dz);
        let rho = a.hypot(b);
        let ph = rho / pitch - hand * (b.atan2(a) + turn) / (2.0 * PI);
        let s = (PI * ph).sin().abs(); // sharp valleys between round rolls
        amp * (1.0 - 1.5 * s.sqrt()) * smoothstep(0.12 * r, 0.3 * r, rho)
    };
    add(Displace(ee, f, amp), 0.18)
}

fn cloud_ops(cfg: &Cfg, hh: f64) -> Vec<Op> {
    let mut ops = vec![
        add(Ellipsoid(v(0.0, 3.4, hh + 4.6), v(7.4, 5.0, 6.4), M3::ID), 0.0),
        add(Ellipsoid(v(0.0, 0.6, hh + 5.2), v(4.8, 3.6, 4.6), M3::ID), 1.2),
    ];
    // x, y, z, r, normal, hand
    let vv = vec![
        (-7.6, -0.2, 2.6, 3.3, v(-0.5, -1.0, 0.15), 1.0),
        (7.7, -0.4, 2.4, 3.2, v(0.5, -1.0, 0.15), -1.0),
        (-3.2, -1.7, 3.0, 2.9, v(-0.1, -1.0, 0.25), -1.0),
        (2.9, -1.9, 3.4, 3.1, v(0.1, -1.0, 0.25), 1.0),
        (0.2, -2.4, 6.6, 2.6, v(0.0, -1.0, 0.1), 1.0),
        (-4.6, -1.6, 7.0, 2.7, v(-0.3, -1.0, 0.1), 1.0),
        (5.0, -1.4, 7.2, 2.6, v(0.35, -1.0, 0.1), -1.0),
        (-9.2, 3.2, 3.0, 2.9, v(-1.0, 0.0, 0.2), -1.0),
        (9.2, 3.0, 3.2, 2.9, v(1.0, 0.0, 0.2), 1.0),
        (-8.2, 6.4, 2.2, 2.7, v(-0.9, 0.8, 0.2), 1.0),
        (8.0, 6.6, 2.4, 2.7, v(0.9, 0.8, 0.2), -1.0),
        (-4.4, 8.4, 2.6, 3.0, v(-0.3, 1.0, 0.2), -1.0),
        (1.0, 9.0, 2.2, 2.7, v(0.0, 1.0, 0.2), 1.0),
        (5.0, 8.4, 3.2, 2.7, v(0.4, 1.0, 0.2), 1.0),
        (-5.6, 0.6, 10.6, 2.5, v(-0.5, -1.0, 0.1), -1.0),
        (5.8, 0.8, 10.4, 2.4, v(0.5, -1.0, 0.1), 1.0),
        (-1.6, 0.2, 9.6, 2.4, v(-0.1, -1.0, 0.2), 1.0),
        (2.4, 0.2, 9.8, 2.3, v(0.1, -1.0, 0.2), -1.0),
        (-6.0, 6.6, 6.4, 2.5, v(-0.6, 1.0, 0.2), 1.0),
        (-1.6, 7.6, 6.2, 2.5, v(-0.1, 1.0, 0.2), -1.0),
        (2.8, 7.4, 6.8, 2.4, v(0.2, 1.0, 0.2), 1.0),
        (6.6, 5.8, 6.4, 2.3, v(0.7, 0.8, 0.2), -1.0),
        (-8.6, 2.4, 6.6, 2.2, v(-1.0, -0.25, 0.2), 1.0),
        (8.6, 2.2, 6.8, 2.2, v(1.0, -0.25, 0.2), -1.0),
    ];
    ops.extend(vv.iter().copied().map(|(x, y, z, r, n, h)| volute(cfg, v(x, y, hh + z), r, n, h, x, 0.62)).collect::<Vec<_>>());
    // tails trailing off the bank
    let rt = cfg.pick(0.34, 0.6);
    for q in [
        [v(-6.5, -3.2, 0.9), v(-9.0, -4.0, 1.0), v(-10.4, -2.6, 1.3), v(-11.2, -0.4, 1.7)],
        [v(6.5, -3.6, 0.8), v(8.8, -4.2, 0.9), v(10.3, -3.0, 1.2), v(11.2, -0.6, 1.5)],
    ] {
        ops.push(add(
            loft::cord(&q.iter().copied().map(|V3([a, b, c])| v(a, b, hh + c)).collect::<Vec<_>>(), &[0.95, 0.85, 0.62, rt]),
            0.2,
        ));
    }
    ops
}

fn torii_ops(cfg: &Cfg, gg: f64, c: [f64; 2], yaw: f64) -> Vec<Op> {
    let ll = Local { c: v(c[0], c[1], gg), r: rot(0.0, 0.0, yaw), s: 1.0 };
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        o.push(add(ll.cone(v(s * 2.75, 0.0, 0.0), v(s * 2.75, 0.0, 0.55), 0.8, 0.72), 0.05));
        o.push(add(ll.cone(v(s * 2.75, 0.0, 0.3), v(s * 2.5, 0.0, 6.6), cfg.pick(0.5, 0.64), cfg.pick(0.45, 0.6)), 0.08));
        o.push(add(ll.cuboid(v(s * 2.52, 0.0, 6.35), v(0.7, 0.7, cfg.pick(0.16, 0.3)), 0.06, M3::ID), 0.05));
    }
    let t = cfg.pick(0.34, 0.62);
    o.push(add(ll.cuboid(v(0.0, 0.0, 5.0), v(3.5, t, cfg.pick(0.36, 0.62)), 0.06, M3::ID), 0.04));
    o.push(add(ll.cuboid(v(0.0, 0.0, 5.75), v(cfg.pick(0.42, 0.65), t + 0.12, 0.7), 0.06, M3::ID), 0.04)); // plaque
    let lin = vec![v(-4.6, 0.0, 7.45), v(-2.6, 0.0, 6.95), v(0.0, 0.0, 6.8), v(2.6, 0.0, 6.95), v(4.6, 0.0, 7.45)];
    o.push(add(
        Loft::new(&lin.iter().copied().map(|q| (ll.p(q), 0.55, 0.42, 0.42)).collect::<Vec<_>>(), v(0.0, 0.0, 1.0), 14)
            .cap(0.8)
            .blade(0.0),
        0.04,
    ));
    // roofed upper lintel
    o.push(add(
        Loft::new(
            &lin.iter().copied().map(|q| (ll.p(q + v(0.0, 0.0, 0.42)), 0.78, 0.36, 0.3)).collect::<Vec<_>>(),
            v(0.0, 0.0, 1.0),
            14,
        )
        .cap(0.6),
        0.04,
    ));
    // straw rope with paper streamers
    let xs = linspace(-2.5, 2.5, 19).collect::<Vec<_>>();
    let ln = xs.iter().copied().map(|x| v(x, -0.35, 4.35 - 0.75 * (1.0 - (x / 2.5).powi(2)))).collect::<Vec<_>>();
    if cfg.fdm {
        o.push(add(
            cord(
                cfg,
                &ln.iter().copied().step_by(3).collect::<Vec<_>>().iter().copied().map(|q| ll.p(q)).collect::<Vec<_>>(),
                &vec![0.68; 7],
            ),
            0.05,
        ));
    } else {
        for ph in [0.0_f64, PI] {
            o.push(add(
                loft::cord(
                    &ln.iter()
                        .copied()
                        .enumerate()
                        .map(|(i, q)| ll.p(q + v(0.0, (ph + i as f64).cos(), (ph + i as f64).sin()) * 0.2))
                        .collect::<Vec<_>>(),
                    &[0.27; 19],
                ),
                0.04,
            ));
        }
    }
    for &i in if cfg.fdm { &[9][..] } else { &[5, 9, 13] } {
        let q = ln[i];
        if cfg.fdm {
            o.push(add(ll.cuboid(q + v(0.0, 0.0, -0.9), v(0.65, 0.62, 0.6), 0.05, M3::ID), 0.05));
            continue;
        }
        for j in 0..3 {
            o.push(add(
                ll.cuboid(
                    q + v(0.2 * (if j % 2 == 0 { 1.0 } else { -1.0 }), 0.0, -0.45 - 0.45 * j as f64),
                    v(0.34, 0.31, 0.3),
                    0.04,
                    M3::ID,
                ),
                0.0,
            ));
        }
    }
    o
}

/// Stone lantern: foot, post, fire box with windows, hipped roof, jewel.
fn lantern_ops(cfg: &Cfg, gg: f64, c: [f64; 2], yaw: f64) -> Vec<Op> {
    let ll = Local { c: v(c[0], c[1], gg), r: rot(0.0, 0.0, yaw), s: 1.0 };
    let mut o = Vec::new();
    let drum = |z0: f64, z1: f64, r0: f64, r1: f64| {
        let ap = [0, 1, 2, 3, 4, 5].map(|i| (PI * i as f64 / 3.0).sin_cos());
        let f = move |p: V3| {
            let (x, y, z) = (p[0] - c[0], p[1] - c[1], p[2] - gg);
            let rr = ap.iter().map(|(sin, cos)| x * cos + y * sin).fold(f64::MIN, f64::max);
            let t = ((z - z0) / (z1 - z0)).clamp(0.0, 1.0);
            smax(rr - (r0 + (r1 - r0) * t), (z - (z0 + z1) / 2.0).abs() - (z1 - z0) / 2.0, 0.08) * 0.9
        };
        let rrr = r0.max(r1) * 1.2;
        Func(f, v(c[0] - rrr, c[1] - rrr, gg + z0 - 0.1), v(c[0] + rrr, c[1] + rrr, gg + z1 + 0.1))
    };
    for a in [
        [-0.2, 0.5, 1.15, 1.05],
        [0.4, 0.75, 0.95, 0.6],
        [0.6, 2.2, 0.52, 0.48],
        [2.05, 2.5, 0.6, 1.0],
        [2.4, 3.45, 0.74, 0.74],
        [cfg.pick(3.2, 2.95), 3.65, cfg.pick(1.3, 0.8), 1.25],
        [3.6, 4.3, 1.2, 0.4],
    ] {
        o.push(add(drum(a[0], a[1], a[2], a[3]), 0.03));
    }
    if !cfg.fdm {
        for i in 0..6 {
            let t = PI * i as f64 / 3.0;
            let d = v(t.cos(), t.sin(), 0.0);
            o.push(sub(
                Cuboid(
                    v(c[0] + d[0] * 0.75, c[1] + d[1] * 0.75, gg + 2.95),
                    v(0.17, 0.2, 0.28),
                    0.03,
                    rot(0.0, 0.0, t.to_degrees()),
                ),
                0.0,
            ));
        }
    }
    o.push(add(ll.ell(v(0.0, 0.0, 4.55), v(0.42, 0.42, 0.5), M3::ID), 0.08));
    o
}

/// Old pine bent over by her breath, needles in flat pads.
fn pine_ops(cfg: &Cfg, c: V3) -> Vec<Op> {
    let n1 = Arc::new(Noise3::new(0.55, 77));
    let trunk = curve3(
        &[v(0.0, 0.0, -0.3), v(0.35, 0.1, 1.5), v(-0.1, -0.2, 3.0), v(0.7, -0.4, 4.4), v(0.5, -0.1, 5.8)]
            .into_iter()
            .map(|q| c + q)
            .collect::<Vec<_>>(),
        14,
    );
    let mut ops = vec![add(loft::cord(&trunk, &linspace(0.75, 0.42, 14).collect::<Vec<_>>()), 0.1)];
    for q in [v(0.8, 0.3, 0.2), v(-0.7, 0.5, 0.15), v(0.0, -0.9, 0.15)] {
        ops.push(add(cord(cfg, &[c + v(0.0, 0.0, 0.6), c + q * 1.1], &[0.42, 0.32]), 0.2));
    }
    for (V3([x, y, z]), r, a) in [
        (v(-1.2, -0.4, 3.2), 1.25, 0.32),
        (v(1.5, -0.6, 4.4), 1.35, 0.5),
        (v(0.4, -0.1, 6.0), 1.45, 0.7),
        (v(0.0, 0.8, 4.9), 1.1, 0.6),
    ] {
        let p = c + v(x, y, z);
        ops.push(add(
            cord(
                cfg,
                &[trunk[((a * 13.0) as usize).min(13)], (trunk[((a * 13.0) as usize).min(13)] + p) / 2.0 + v(0.0, 0.0, -0.1), p],
                &[0.38, 0.36, 0.34],
            ),
            0.1,
        ));
        let n1 = n1.clone();
        let tuft = move |at: V3| {
            let th = (at[1] - p[1]).atan2(at[0] - p[0]);
            0.1 * (th * 11.0).cos() * ((at[0] - p[0]).hypot(at[1] - p[1]) / 0.8).clamp(0.0, 1.0) + 0.1 * n1.at(at)
        };
        ops.push(add(Displace(Ellipsoid(p, v(r, r * 0.9, cfg.pick(0.62, 0.75)), M3::ID), tuft.clone(), 0.25), 0.06));
        ops.push(add(Displace(Ellipsoid(p + v(0.15, 0.0, 0.4), v(r * 0.62, r * 0.55, 0.5), M3::ID), tuft, 0.25), 0.06));
    }
    ops
}

/// A man in a straw cape and hat, dropped to one knee with an arm thrown up; his lantern rolls away.
fn traveller_ops(cfg: &Cfg, gg: f64, c: [f64; 2], yaw: f64) -> Vec<Op> {
    let ll = Local { c: v(c[0], c[1], gg), r: rot(0.0, 0.0, yaw), s: 1.0 };
    let mut o = Vec::new();
    let cape = move |p: V3| {
        let (dx, dy, z) = (p[0] - ll.c[0], p[1] - ll.c[1], p[2] - gg);
        let (x, y) = (ll.r.0[0][0] * dx + ll.r.0[0][1] * dy, ll.r.0[1][0] * dx + ll.r.0[1][1] * dy);
        let y = y - (0.28 * (z - 1.0) * 0.6);
        let t = (z / 2.6).clamp(0.0, 1.0);
        let th = y.atan2(x);
        let d = x.hypot(y) - (1.3 - 0.72 * t.powf(1.4)) - 0.07 * (th * 13.0).cos() * (1.0 - 0.5 * t);
        smax(d, (z - 1.35).abs() - 1.4, 0.35) * 0.85
    };
    let q = v(1.8, 1.8, 0.0);
    o.push(add(Func(cape, ll.c - q + v(0.0, 0.0, -0.2), ll.c + q + v(0.0, 0.0, 2.9)), 0.0));
    o.push(add(ll.cone(v(0.5, -0.8, 1.0), v(0.55, -1.35, 0.85), 0.42, 0.42), 0.1)); // raised knee, shin, foot
    o.push(add(ll.cone(v(0.55, -1.35, 0.85), v(0.55, -1.3, 0.05), 0.36, 0.36), 0.05));
    o.push(add(ll.ell(v(0.0, 0.25, 3.0), v(0.58, 0.58, 0.62), M3::ID), 0.1));
    o.push(add(ll.cone(v(-0.45, 0.2, 2.2), v(-1.2, -0.45, 2.75), cfg.pick(0.36, 0.55), cfg.pick(0.34, 0.55)), 0.1)); // arm up
    o.push(add(ll.cone(v(-1.2, -0.45, 2.75), v(-0.75, -1.0, 3.45), cfg.pick(0.34, 0.55), cfg.pick(0.32, 0.52)), 0.08));
    // the other hand behind him
    o.push(add(ll.cone(v(0.5, 0.45, 2.0), v(1.1, 1.05, 0.9), cfg.pick(0.36, 0.55), cfg.pick(0.33, 0.55)), 0.1));
    let ax = ll.r * v(0.1, 0.45, 1.0).unit(); // hat tipped back
    let p = ll.p(v(0.0, 0.35, 3.15));
    let (u, vv, w) = frame(ax, UP);
    let deep = cfg.pick(0.22, 0.5);
    let hat = move |at: V3| {
        let (dx, dy, dz) = (at[0] - p[0], at[1] - p[1], at[2] - p[2]);
        let [a, b, h] = [u, vv, w].map(|k| k[0] * dx + k[1] * dy + k[2] * dz);
        let r = a.hypot(b);
        smax((r - 1.45 * (1.0 - h.max(0.0) / 1.15)) * 0.62 - 0.03 * (b.atan2(a) * 12.0).cos(), -h - deep, 0.12)
    };
    o.push(add(Func(hat, p - V3::splat(1.7), p + V3::splat(1.7)), 0.03));
    // dropped paper lantern
    let (q, a) = (ll.p(v(1.0, -2.75, 0.62)), ll.r * v(1.0, 0.35, 0.05).unit());
    let (u, vv, w) = frame(a, UP);
    o.push(add(
        Displace(
            Ellipsoid(q, v(0.72, 0.72, 0.9), M3([u, vv, w])),
            move |p: V3| 0.05 * (((p[0] - q[0]) * a[0] + (p[1] - q[1]) * a[1]) * 2.0 * PI / 0.42).cos(),
            0.06,
        ),
        0.0,
    ));
    for s in [-1.0, 1.0] {
        o.push(add(Cone(q + a * s * 0.75, q + a * s * 0.92, 0.42, 0.42), 0.03));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 7272;
    let diam = 25.0;
    let (rr, hh, _) = base_dims(diam);
    let gg = hh + 0.1;
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-rr, -rr, hh - 0.7), v(rr, rr, hh + 33.0), cfg.vox(0.1));
    let ll = Local { c: v(0.0, 0.6, hh + 19.6), r: rot(13.0, 4.0, -5.0), s: 1.0 };
    f.apply_ops(&cloud_ops(cfg, hh));
    f.apply_ops(&hair_ops(cfg, &ll, &mut rng));
    f.apply_ops(&scalp_ops(&ll));
    let mut w = f.like(); // the face on its own, so that the hair does not melt into it
    w.apply_ops(&face_ops(&ll));
    w.apply_ops(&features(cfg, &ll));
    // the open mouth must stay clear of hair and cloud
    let mut mc = f.like();
    mc.add(mouth_cut(&ll), 0.0);
    f.d.par_iter_mut()
        .zip(&mc.d)
        .zip(&w.d)
        .for_each(|((d, &mouth), &face)| *d = smin(f64::from(d.max(-mouth)), f64::from(face), 0.12) as f32);
    f.apply_ops(&comb_ops(cfg, &ll));
    f.apply_ops(&torii_ops(cfg, gg, [-2.6, -7.4], -8.0));
    f.apply_ops(&lantern_ops(cfg, gg, [-8.6, -6.2], 10.0));
    f.apply_ops(&pine_ops(cfg, v(7.5, -6.0, gg)));
    f.apply_ops(&traveller_ops(cfg, gg, [3.3, -8.6], 160.0));
    f.floor(hh - 0.6);
    f.within(rr - 0.15);
    f.fill_voids();
    let head_top = ll.p(SKULL + v(0.0, 0.0, SKULL_R[2] + 0.75))[2] - hh;
    let mut m = f.to_solid()?;
    if !cfg.draft {
        m = m.simplify(0.013);
    }
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    let out = largest(base.union(&m));
    figure(out, &[("head_top", head_top)])
}

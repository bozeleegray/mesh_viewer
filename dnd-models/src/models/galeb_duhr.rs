//! Galeb Duhr, Medium, 25 mm base: a boulder that wakes up. It has slept on its hillside long enough for moss to cap
//! it and a wind-bent pine to root in its crown; now it has got to its feet, beckons with one great open hand, and rests
//! the other on a small boulder at its side that is just opening its eyes at the call.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::grain;
use crate::kits::monster::kobold::catmull;
use crate::kits::prims::Stone;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Sphere};
use crate::{figure, Built, Cfg, Result};
use rayon::prelude::*;
use std::f64::consts::PI;
use std::sync::Arc;

/// Tube through the points, tapering from r0 to r1.
fn tube(f: &mut Field, pts: &[V3], r0: f64, r1: f64, k: f64, n: usize) {
    let c = catmull(pts, n);
    let m = c.len() - 1;
    let r = |i: usize| r1 + (r0 - r1) * (1.0 - i as f64 / m as f64);
    for i in 0..m {
        f.add(Cone(c[i], c[i + 1], r(i), r(i + 1)), k);
    }
}

/// A crack cut along the surface, through the points seen from center in the directions dirs.
fn crack(f: &mut Field, center: V3, dirs: &[V3], r: f64, k: f64) {
    let mut pp = Vec::new();
    for (a, b) in dirs.windows(2).map(|w| (w[0], w[1])) {
        for t in linspace(0.0, 1.0, 7 + 1).take(7) {
            if let Some(q) = f.surface_point(center, (a * (1.0 - t) + b * t).unit(), 14.0) {
                pp.push(q);
            }
        }
    }
    for i in 0..pp.len() - 1 {
        if (pp[i + 1] - pp[i]).len() < 2.0 {
            let s = (PI * (i as f64 + 0.6) / pp.len() as f64).sin().powf(0.5);
            f.sub(Cone(pp[i], pp[i + 1], r * s, r * s), k);
        }
    }
}

/// Squared distance, in voxels, of every node to the nearest one inside the solid; only distances below `reach` are right.
fn squared_distance(f: &Field, reach: usize) -> Vec<f32> {
    let [_, ny, nz] = f.n;
    let mut d2 = f.d.iter().map(|&d| if d > 0.0 { f32::MAX } else { 0.0 }).collect::<Vec<_>>();
    for (axis, stride) in [ny * nz, nz, 1].into_iter().enumerate() {
        let (len, src) = (f.n[axis], &d2);
        d2 = (0..src.len())
            .into_par_iter()
            .map(|i| {
                let k = i / stride % len;
                let line = k.saturating_sub(reach)..(k + reach + 1).min(len);
                line.map(|j| src[i - k * stride + j * stride] + (j.abs_diff(k) as f32).powi(2)).fold(f32::MAX, f32::min)
            })
            .collect();
    }
    d2
}

/// Thicken the field with cushions of moss on the faces that look up, above height zlo, except where skip > 0.
fn moss(f: &mut Field, zlo: f64, seed: u64, cover: f64, thick: f64, skip: impl Fn(V3) -> f64 + Sync) {
    let (n1, n2, n3) = (Noise3::new(2.6, seed), Noise3::new(0.95, seed + 1), Noise3::new(0.55, seed + 2));
    let ([nx, ny, nz], h) = (f.n, f.h);
    let i0 = ((zlo - f.lo[2]) / h) as usize;
    let d = f.d.chunks(nz).flat_map(|column| column[i0..].iter().copied()).collect();
    let mut top = Field { lo: f.lo + v(0.0, 0.0, i0 as f64 * h), h, n: [nx, ny, nz - i0], d };
    // parts are only evaluated near themselves: restore true distances outside before growing the surface
    let far = squared_distance(&top, (2.0 / h).ceil() as usize);
    for (d, d2) in top.d.iter_mut().zip(far) {
        if f64::from(*d) > 1.5 * h {
            *d = d.min(((f64::from(d2).sqrt() - 0.5) * h) as f32);
        }
    }
    // the slope from a blurred, half-resolution copy of the solid: only the broad faces count
    let mut solid = Field { lo: top.lo, h: 2.0 * h, n: top.n.map(|n| n.div_ceil(2)), d: Vec::new() };
    for x in (0..nx).step_by(2) {
        for y in (0..ny).step_by(2) {
            let at = (x * ny + y) * top.n[2];
            solid.d.extend(top.d[at..at + top.n[2]].iter().step_by(2).map(|&d| if d < 0.0 { 1.0 } else { 0.0 }));
        }
    }
    solid.blur(0.55 / solid.h);
    let mut up = solid.like();
    up.map(|p, _| {
        let g = V3([v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), UP]
            .map(|e| (solid.sample(p + e * solid.h) - solid.sample(p - e * solid.h)) / 2.0));
        -g[2] / (g.len() + 1e-3)
    });
    let mut grow = top.clone();
    grow.map(|p, d| {
        if d.abs() >= 1.8 {
            return 0.0;
        }
        let m = ((up.sample(p) - cover + 0.3 * n1.at(p)) / 0.3).clamp(0.0, 1.0) * ((p[2] - zlo) / 0.8).clamp(0.0, 1.0);
        m * (1.0 - skip(p).clamp(0.0, 1.0)) * thick * (1.25 - 0.95 * n2.at(p).abs() - 0.5 * n3.at(p).abs())
    });
    grow.blur(0.09 / h);
    let grown = top.d.iter().zip(&grow.d).map(|(d, g)| d - g).collect::<Vec<_>>();
    f.d.chunks_mut(nz).zip(grown.chunks(nz - i0)).for_each(|(column, new)| column[i0..].copy_from_slice(new));
}

/// Palm stone, three blunt fingers of two stones each and a thumb. R: columns side, palm normal, finger direction.
fn hand(f: &mut Field, palm: V3, rr: M3, spread: f64, curl: f64, seed: u64, s: f64) {
    f.add(Stone::new(palm, v(1.75 * s, 1.2 * s, 1.6 * s), rr, seed, 16, 0.25), 0.2);
    let (side, nrm, up) = (rr.0[0], rr.0[1], rr.0[2]);
    for (i, V3([o, a, ln])) in
        [v(-1.15_f64, -spread, 0.95_f64), v(0.0, 0.0, 1.08), v(1.15, spread, 0.95), v(1.5, 62.0, 0.8)].into_iter().enumerate()
    {
        let t = a.to_radians();
        let d = (up * t.cos() + side * t.sin()).unit();
        let b = palm + side * o * s + (if i < 3 { up * 1.25 * s } else { up * -0.35 * s });
        let (c, sn) = (curl.cos(), curl.sin());
        let d2 = (d * c + nrm * sn).unit();
        let w = d.cross(nrm).unit();
        let (m1, m2) = (b + d * 0.55 * s * ln, b + d * 1.25 * s * ln + d2 * 0.75 * s * ln);
        f.add(
            Stone::new(m1, v(0.78 * s, 0.8 * s, 1.0 * s), M3([w, d.cross(w), d]), (seed as f64 + 3.0 + i as f64) as u64, 14, 0.2),
            0.22,
        );
        f.add(
            Stone::new(
                m2,
                v(0.72 * s, 0.74 * s, 1.0 * s),
                M3([w, d2.cross(w), d2]),
                (seed as f64 + 9.0 + i as f64) as u64,
                20,
                0.2,
            ),
            0.14,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1131;
    let diam = 25.0;
    let (r_b, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.108);
    let mut rng = Rng::new(seed);
    let g = hh + 0.15;
    let (n1, n2, n3) =
        (Arc::new(Noise3::new(2.2, seed)), Arc::new(Noise3::new(0.9, seed + 1)), Arc::new(Noise3::new(0.45, seed + 2)));
    let rough = grain([(0.1, &n1), (0.08, &n2), (0.06, &n3)]);
    let fine = grain([(0.08, &n2), (0.05, &n3)]);
    let mut f = Field::new(v(-r_b, -r_b, hh - 0.7), v(r_b, r_b, hh + 28.0), h);
    // the boulder
    let cc = v(-0.2, 1.4, g + 9.4);
    let rb = rot(4.0, -5.0, 0.0);
    f.add(Displace(Stone::new(cc, v(7.3, 6.3, 7.4), rb, seed + 3, 24, 0.45), rough.clone(), 0.0), 0.0);
    // crown
    f.add(
        Displace(
            Stone::new(cc + v(0.6, 1.2, 4.2), v(5.0, 4.6, 4.2), rot(0.0, 12.0, 30.0), seed + 4, 20, 0.4),
            rough.clone(),
            0.0,
        ),
        0.35,
    );
    // jaw
    f.add(
        Displace(
            Stone::new(cc + v(0.3, -1.6, -4.0), v(5.7, 4.6, 3.1), rot(-6.0, 0.0, 10.0), seed + 5, 20, 0.4),
            rough.clone(),
            0.0,
        ),
        0.35,
    );
    let face = |f: &Field, x: f64, z: f64| f.surface_point(v(x, cc[1], cc[2] + z), v(0.0, -1.0, 0.0), 12.0);
    // legs: a thigh stone, and a broad foot with three toe stones
    for sx in [-1.0_f64, 1.0] {
        let toe = (sx * 20.0).to_radians();
        let fd = v(toe.sin(), -toe.cos(), 0.0);
        let ank = v(sx * 4.1, -0.6 + 0.5 * sx, g + 1.2);
        let rf = rot(0.0, 0.0, sx * 20.0);
        f.add(
            Displace(
                Stone::new(ank + v(-sx * 0.2, 0.9, 1.7), v(2.3, 2.2, 2.0), rf, (seed as f64 + 20.0 + sx) as u64, 16, 0.3),
                fine.clone(),
                0.0,
            ),
            0.15,
        );
        f.add(
            Displace(
                Stone::new(ank + fd * 0.7 - v(0.0, 0.0, 0.1), v(2.2, 2.7, 1.45), rf, (seed as f64 + 24.0 + sx) as u64, 18, 0.3),
                fine.clone(),
                0.0,
            ),
            0.15,
        );
        for j in [-1.0_f64, 0.0, 1.0] {
            let q = ank + fd * (3.1 - 0.35 * j.abs()) + v(toe.cos(), toe.sin(), 0.0) * j * 1.35 - v(0.0, 0.0, 0.45);
            f.add(Stone::new(q, v(0.78, 1.05, 0.85), rf, (seed as f64 + 30.0 + j + 4.0 * sx) as u64, 14, 0.2), 0.15);
        }
    }
    // right arm raised, the open hand beckoning; left arm down, the hand on the waking boulder
    let bb = v(6.3, -6.1, g + 2.2); // the waking boulder
    let arms = [
        (-1.0, v(-6.6, 0.4, g + 11.6), v(-9.2, -1.6, g + 10.8), v(-8.9, -4.0, g + 14.6)),
        (1.0, v(6.4, 0.6, g + 11.4), v(9.5, 0.0, g + 9.6), v(8.4, -3.0, g + 7.0)),
    ];
    for (sx, s, e, w) in arms.iter().copied() {
        f.add(
            Displace(
                Stone::new(s, v(2.4, 2.5, 2.4), rot(0.0, sx * 25.0, 0.0), (seed as f64 + 40.0 + sx) as u64, 18, 0.3),
                fine.clone(),
                0.0,
            ),
            0.2,
        );
        for (i, (a, b, r)) in [(s, e, 1.6), (e, w, 1.95)].into_iter().enumerate() {
            // the forearm is the heavier stone
            let d = (b - a).unit();
            let u = d.cross(v(0.3, 0.2, 1.0)).unit();
            let ll = (b - a).len();
            f.add(
                Displace(
                    Stone::new(
                        (a + b) / 2.0,
                        v(r, r * 0.92, ll / 2.0 + 0.55),
                        M3([u, d.cross(u), d]),
                        (seed as f64 + 44.0 + i as f64 + 3.0 * sx) as u64,
                        20,
                        0.3,
                    ),
                    fine.clone(),
                    0.0,
                ),
                0.12,
            );
        }
    }
    let w = arms[0].3;
    let up = v(0.05, -0.12, 1.0).unit();
    let nr = (v(0.35, -1.0, 0.0) - up * v(0.35, -1.0, 0.0).dot(up)).unit();
    hand(&mut f, w + up * 1.9 + nr * 0.1, M3([up.cross(nr), nr, up]), 24.0, 0.55, seed + 60, 1.0);
    let w = arms[1].3;
    let dn = v(-0.35, -1.0, -0.3).unit();
    let nr = (v(0.0, 0.0, -1.0) - dn * v(0.0, 0.0, -1.0).dot(dn)).unit();
    hand(&mut f, w + dn * 1.1, M3([nr.cross(dn), nr, dn]), 22.0, 0.6, seed + 80, 0.98);
    // the waking boulder: slit eyes and a yawning crack of a mouth
    f.add(Displace(Stone::new(bb, v(3.0, 2.85, 2.75), rot(0.0, 0.0, 20.0), seed + 91, 20, 0.3), fine.clone(), 0.0), 0.05);
    let bf = v(0.12, -1.0, 0.0).unit();
    let bs = v(-bf[1], bf[0], 0.0);
    for sx in [-1.0, 1.0] {
        let q = f.surface_point(bb + bs * sx * 0.95 + v(0.0, 0.0, 0.7), bf, 6.0).ok_or("no skin where q belongs")?;
        f.sub(Ellipsoid(q, v(0.78, 0.6, 0.5), rot(0.0, sx * 10.0, 7.0)), 0.12);
        f.add(Sphere(q - bf * -0.02 + bf * -0.35, 0.52), 0.03);
        f.add(Ellipsoid(q + v(0.0, 0.0, 0.42) - bf * 0.1, v(0.95, 0.5, 0.3), rot(0.0, sx * 10.0, 7.0)), 0.12);
        // heavy lid
    }
    let q = f.surface_point(bb + v(0.0, 0.0, -0.75), bf, 6.0).ok_or("no skin where q belongs")?;
    f.sub(Ellipsoid(q, v(1.25, 0.8, 0.42), rot(0.0, 6.0, 7.0)), 0.12);
    // cracks over the back, sides and forehead
    let lines: [(&[V3], f64); 5] = [
        (&[v(-0.3, 1.0, 0.9), v(0.1, 1.0, 0.45), v(-0.25, 1.0, 0.1), v(0.2, 1.0, -0.5)], 0.34),
        (&[v(-0.25, 1.0, 0.1), v(-0.8, 0.8, 0.0), v(-1.0, 0.5, -0.3)], 0.26),
        (&[v(0.1, 1.0, 0.45), v(0.7, 0.9, 0.4), v(1.0, 0.6, 0.1)], 0.26),
        (&[v(0.5, -1.0, 0.85), v(0.32, -1.0, 0.72), v(0.42, -1.0, 0.55)], 0.24),
        (&[v(-1.0, -0.35, -0.2), v(-0.9, -0.6, -0.42), v(-1.0, -0.4, -0.65)], 0.24),
    ];
    for (dirs, r) in lines {
        crack(&mut f, cc, dirs, cfg.pick(r, r + 0.08), 0.08);
    }
    // the face: sockets, nose, brow
    for sx in [-1.0, 1.0] {
        let q = face(&f, sx * 2.55, 1.35).ok_or("no brow")?;
        f.sub(Ellipsoid(q + v(0.0, 0.1, 0.0), v(1.75, 1.7, 1.3), rot(0.0, sx * 12.0, 0.0)), 0.35);
        let e = q + v(0.0, 1.15, -0.05);
        f.add(Sphere(e, 1.22), 0.05);
        let look = v(0.16, -1.0, -0.08).unit();
        f.sub(Sphere(e + look * 1.3, 0.5), 0.06); // pupil
                                                  // lower lid, a chipped ledge of stone
        f.add(
            Stone::new(
                q + v(sx * 0.1, 0.35, -1.35),
                v(1.7, 1.0, 0.55),
                rot(12.0, sx * 8.0, 0.0),
                (seed as f64 + 100.0 + sx) as u64,
                14,
                0.2,
            ),
            0.2,
        );
        f.add(
            Displace(
                Stone::new(
                    q + v(sx * 0.35, -0.15, 1.65 + (if sx < 0.0 { 0.35 } else { 0.0 })),
                    v(2.5, 1.55, 0.85),
                    rot(14.0, -sx * 15.0, -sx * 8.0),
                    (seed as f64 + 104.0 + sx) as u64,
                    16,
                    0.22,
                ),
                fine.clone(),
                0.0,
            ),
            0.2,
        );
    }
    let nq = face(&f, 0.0, 0.0).ok_or("no nose")?;
    f.add(
        Displace(
            Stone::new(nq + v(0.0, -0.05, 0.9), v(0.95, 1.15, 1.9), rot(-16.0, 0.0, 0.0), seed + 110, 14, 0.25),
            fine.clone(),
            0.0,
        ),
        0.25,
    );
    f.add(
        Displace(
            Stone::new(nq + v(0.05, -0.75, -0.55), v(1.65, 1.45, 1.15), rot(-8.0, 0.0, 5.0), seed + 111, 16, 0.25),
            fine.clone(),
            0.0,
        ),
        0.2,
    );
    // mouth: a wide crack, higher at one end, with uneven block teeth over a jutting lip
    let mz = |x: f64| -3.15 + 0.022 * x * x + 0.07 * x + 0.12 * (2.3 * x).sin();
    let xs = linspace(-4.1, 4.1, 15).collect::<Vec<_>>();
    let mm = xs.iter().copied().map(|x| face(&f, x, mz(x))).collect::<Option<Vec<_>>>().ok_or("no mouth")?;
    for i in 0..14 {
        let s = 0.35 + 0.65 * (PI * (i as f64 + 0.5) / 14.0).sin();
        f.sub(Cone(mm[i] + v(0.0, 0.25, 0.0), mm[i + 1] + v(0.0, 0.25, 0.0), 0.95 * s, 0.95 * s), 0.12);
    }
    for (i, x) in [-2.7, -1.55, -0.3, 1.05, 2.3].into_iter().enumerate() {
        let j = (0..15).min_by(|&a, &b| (xs[a] - x).abs().total_cmp(&(xs[b] - x).abs())).unwrap_or(0);
        let lower = i % 2 == 0;
        f.add(
            Stone::new(
                mm[j] + v(0.0, 0.45, if lower { -0.5 } else { 0.52 }),
                v(0.62, 0.62, 0.72),
                rot(0.0, rng.uniform(-10.0, 10.0), 0.0),
                (seed as f64 + 120.0 + i as f64) as u64,
                12,
                0.15,
            ),
            0.06,
        );
    }
    for i in (2..12).step_by(2) {
        // lower lip, broken into slabs
        let q = (mm[i] + mm[i + 1]) / 2.0;
        f.add(
            Stone::new(
                q + v(0.0, 0.1, -1.25),
                v(0.95, 0.85, 0.5),
                rot(10.0, 0.0, rng.uniform(-10.0, 10.0)),
                (seed as f64 + 130.0 + i as f64) as u64,
                12,
                0.15,
            ),
            0.18,
        );
    }
    let head_top = f.surface_point(cc, v(0.0, 0.0, 1.0), 16.0).ok_or("no crown")?[2] - hh;
    // moss on everything that looks up, but not on the hands, face or waking boulder's face
    let hand = |p: V3| {
        ((-2.6 - p[1]) / 1.2).clamp(0.0, 1.0) * ((g + 12.6 - p[2]) / 1.0).clamp(0.0, 1.0)
            + ((-4.6 - p[0]) / 0.8).clamp(0.0, 1.0)
                * ((-2.4 - p[1]) / 1.0).clamp(0.0, 1.0)
                * ((p[2] - g - 13.4) / 1.0).clamp(0.0, 1.0)
    };
    moss(&mut f, g + 9.0, seed + 140, 0.5, 0.42, hand);
    // the beard: locks of hanging moss from under the lip
    for (row, V3([dz, n, ln])) in [v(-4.65, 12.0, 3.7), v(-5.2, 11.0, 3.0), v(-5.7, 8.0, 2.4)].into_iter().enumerate() {
        for i in 0..n as usize {
            let t =
                if row != 1 { (i as f64 + 0.5 * row as f64) / (n - 1.0) * 2.0 - 1.0 } else { (i as f64 + 0.5) / n * 2.0 - 1.0 };
            let x = 3.7 * t;
            let Some(q) = face(&f, x, dz + 0.5 * t * t) else { continue };
            let ll = ln * (1.1 - 0.5 * t.abs()) * rng.uniform(0.7, 1.2);
            let q = q + v(0.0, 0.15 - 0.15 * (2.0 - row as f64), 0.0);
            let sw = rng.uniform(-0.35, 0.35);
            let pp = vec![q, q + v(sw, -0.35, -0.35 * ll), q + v(-sw, -0.2, -0.7 * ll), q + v(0.5 * sw, -0.4, -ll)];
            tube(&mut f, &pp, 0.6, cfg.pick(0.24, 0.5), 0.06, 4);
        }
    }
    // the pine in its crown: roots gripping the stone, a wind-bent trunk, pads of needles
    let tp = f.surface_point(cc + v(1.6, 1.8, 0.0), v(0.0, 0.0, 1.0), 16.0).ok_or("no skin where tp belongs")?;
    for a in linspace(0.3, 0.3 + 2.0 * PI, 6).take(5) {
        let mut pp = vec![tp + v(0.0, 0.0, 0.9)];
        for r in [0.7, 1.5, 2.3, 3.0] {
            let b = a + 0.3 * (2.0 * r + a).sin();
            let Some(q) = f
                .surface_point(cc + v(1.6 + r * b.cos(), 1.8 + r * b.sin(), 0.0), v(0.0, 0.0, 1.0), 16.0)
                .filter(|q| q[2] >= tp[2] - 3.2)
            else {
                break;
            };
            pp.push(q + v(0.0, 0.0, 0.08));
        }
        if pp.len() > 2 {
            tube(&mut f, &pp, 0.58, cfg.pick(0.25, 0.52), 0.15, 4);
        }
    }
    let ttt = vec![
        tp - v(0.0, 0.0, 0.5),
        tp + v(0.35, 0.1, 1.6),
        tp + v(-0.25, 0.2, 3.2),
        tp + v(0.5, 0.0, 4.7),
        tp + v(1.7, -0.2, 6.0),
    ];
    tube(&mut f, &ttt, 0.85, cfg.r_haft(0.5), 0.2, 6);
    let pads = [
        (ttt[2] + v(0.0, 0.0, 0.2), ttt[2] + v(-2.5, -0.9, 0.9), 1.7),
        (ttt[3] - v(0.0, 0.0, 0.5), ttt[3] + v(2.6, 0.9, -0.5), 1.6),
        (ttt[3], ttt[3] + v(-1.0, 1.0, 1.1), 1.4),
        (ttt[4] - v(0.3, 0.0, 0.3), ttt[4] + v(0.4, -0.2, 0.5), 1.75),
    ];
    let nd = Arc::new(Noise3::new(0.6, seed + 150));
    for (_, (a, b, r)) in pads.iter().copied().enumerate() {
        tube(&mut f, &[a, (a + b) / 2.0 + v(0.0, 0.0, -0.15), b], 0.52, cfg.r_haft(0.45), 0.15, 3);
        for j in 0..9 {
            // each pad is a flat cloud of needle tufts
            let t = j as f64 * 2.4;
            let q = b
                + v(t.cos(), 0.85 * t.sin(), 0.0) * r * 0.62 * (j as f64 / 8.0).sqrt()
                + v(0.0, 0.0, 0.45 - 0.35 * j as f64 / 8.0);
            f.add(Displace(Ellipsoid(q, v(0.82, 0.82, cfg.pick(0.62, 0.8)), M3::ID), grain([(0.2, &nd)]), 0.22), 0.16);
        }
    }
    // base dressing: the torn-up bed behind, loose stones, toadstools, grass
    for (i, V3([t, r, s])) in [
        v(30.0_f64, 9.9_f64, 0.9_f64),
        v(41.0, 9.3, 1.7),
        v(58.0, 9.9, 1.2),
        v(69.0, 9.2, 0.8),
        v(96.0, 9.8, 1.5),
        v(106.0, 8.4, 1.0),
        v(113.0, 10.1, 0.9),
        v(131.0, 9.3, 1.9),
        v(149.0, 10.0, 1.0),
    ]
    .into_iter()
    .enumerate()
    {
        let t = t.to_radians();
        let q = v(r * t.cos(), r * t.sin(), hh + 0.35);
        f.add(
            Displace(
                Stone::new(
                    q,
                    v(s, s * 0.8, s * 0.85),
                    rot(rng.uniform(-20.0, 20.0), 30.0, t.to_degrees()),
                    (seed as f64 + 160.0 + i as f64) as u64,
                    14,
                    0.2,
                ),
                fine.clone(),
                0.0,
            ),
            0.15,
        );
    }
    for (i, V3([x, y, s])) in [
        v(-9.7, -3.2, 1.1),
        v(-10.0, -1.0, 0.8),
        v(-7.6, -7.4, 0.75),
        v(1.6, -9.6, 0.9),
        v(0.4, -10.4, 0.6),
        v(10.4, -0.6, 1.0),
        v(-9.8, 3.6, 1.1),
    ]
    .into_iter()
    .enumerate()
    {
        f.add(
            Stone::new(
                v(x, y, hh + 0.3 * s),
                v(s, s * 0.85, s * 0.8),
                rot(0.0, 0.0, 40.0 * i as f64),
                (seed as f64 + 180.0 + i as f64) as u64,
                14,
                0.2,
            ),
            0.12,
        );
    }
    for [x, y, ll, r] in [[-4.9, -8.9, 2.3, 1.15], [-3.3, -9.7, 1.5, 0.85], [-6.2, -9.1, 1.3, 0.75]] {
        // toadstools
        let q = v(x, y, hh);
        let t = q + v(0.12, 0.1, ll);
        f.add(Cone(q, t, cfg.r_haft(0.5), cfg.r_haft(0.5)), 0.15);
        f.add(Ellipsoid(t, v(r, r, 0.62 * r), M3::ID), 0.1);
        for a in [0.4_f64, 2.3, 4.2] {
            f.add(Sphere(t + v(0.6 * r * a.cos(), 0.6 * r * a.sin(), 0.44 * r), 0.2), 0.05);
        }
    }
    for [x, y] in [[-8.6, -5.3], [3.3, -9.3], [9.7, 2.0], [-9.7, 1.2]] {
        // grass tufts
        for j in 0..6 {
            let a = 1.05 * j as f64;
            let q = v(x + 0.4 * a.cos(), y + 0.4 * a.sin(), hh - 0.1);
            let e = q + v(0.55 * a.cos(), 0.55 * a.sin(), rng.uniform(1.3, 2.0));
            f.add(Cone(q, e, cfg.pick(0.42, 0.6), cfg.pick(0.27, 0.54)), 0.1);
        }
    }
    f.map(|p, d| {
        d.max(if p[2] < hh + 1.5 {
            (hh - 0.6 - p[2]).max((p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.1))
        } else {
            (p[0].powi(2) + p[1].powi(2)).sqrt() - (r_b - 0.1)
        })
    });
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&f.to_solid()?), &[("head_top", head_top)])
}

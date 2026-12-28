//! Umibozu, Large, 50 mm base: the sea monk of Japanese folklore, a vast, smooth, black shape that rises out
//! of a calm night sea to capsize boats. Its bald dome of a head bears down on a fishing boat; one huge hand has
//! the boat by the stern and is dragging it under, the other rears out of the swell to strike.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{frame, rot, v, M3, UP, V3};
use crate::kits::common::largest;
use crate::kits::limbs::limb;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, smax, smin, sub, Cone, Displace, Ellipsoid, Field, Func, Op, Sphere, Tube};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::TAU;

/// Where the body breaks the surface.
const BODY: (f64, f64) = (1.5, 7.0);

/// A huge blunt hand of the size s at the wrist wr. d: along the hand; nrm: out of its back; side: +1 if the thumb lies
/// toward d x nrm. curl: degrees each joint folds toward the palm; spread: degrees between the fingers.
#[allow(clippy::too_many_arguments)]
fn hand(wr: V3, d: V3, nrm: V3, side: f64, curl: f64, spread: f64, s: f64) -> Vec<Op> {
    let d = d.unit();
    let nrm = nrm.perp(d).unit();
    // toward the thumb
    let x = d.cross(nrm) * side;
    let m = M3([x, d, nrm]);
    let pal = wr + d * 2.0 * s;
    let mut ops = vec![
        add(Ellipsoid(pal, v(2.1, 2.3, 1.05) * s, m), 0.9),
        add(Ellipsoid(pal + (x * 1.3 - d * 0.6 - nrm * 0.35) * s, v(0.95, 1.4, 0.85) * s, m), 0.5),
    ];
    for (j, size) in [0.88, 1.0, 1.0, 0.82].into_iter().enumerate() {
        let t = (1.5 - j as f64) / 1.5;
        let b = pal + (x * 1.45 * t + d * (1.75 - 0.35 * t * t)) * s;
        let dr = (d + x * (spread * t).to_radians().tan()).unit();
        let (mut pts, mut ang, mut end) = (vec![b - dr * 0.8 * s, b], 0.0_f64, b);
        for (fold, len) in [(0.6, 1.75), (1.1, 1.35), (1.0, 1.1)] {
            ang += (curl * fold).to_radians();
            end = end + (dr * ang.cos() - nrm * ang.sin()) * (len * s * size);
            pts.push(end);
        }
        ops.push(add(limb(&pts, &[0.8, 0.82, 0.76, 0.66, 0.5].map(|r| r * s), 4), 0.4));
        // knuckle
        ops.push(add(Ellipsoid(b + nrm * 0.35 * s, v(0.7, 0.8, 0.6) * s, m), 0.35));
    }
    let tb = pal + (x * 1.7 - d * 0.3 - nrm * 0.3) * s;
    let td = (x * 0.75 + d * 0.65 - nrm * 0.25).unit();
    let thumb = [tb, tb + td * 1.5 * s, tb + (td - nrm * 0.5 + d * 0.3).unit() * 2.7 * s];
    ops.push(add(limb(&thumb, &[0.95, 0.8, 0.55].map(|r| r * s), 4), 0.5));
    ops
}

/// Water sheeting down a body about a vertical axis from z.1 to z.0: n wandering ridges, broken along their length.
fn runnels(axis: (f64, f64), seed: u64, z: (f64, f64), amp: f64, n: f64) -> impl Fn(V3) -> f64 + Clone + Send + Sync + 'static {
    let (nz, nb) = (Noise3::new(3.0, seed), Noise3::new(2.2, seed + 1));
    move |p| {
        let a = (p[0] - axis.0).atan2(axis.1 - p[1]);
        let ridge = (n * a + 1.5 * nz.at(p)).cos().max(0.0).powi(3);
        let broken = (nb.at(p) * 2.0 + 0.45).clamp(0.0, 1.0);
        -amp * ridge * broken * ((z.1 - p[2]) / 4.0).clamp(0.0, 1.0) * ((p[2] - z.0) / 2.0).clamp(0.0, 1.0)
    }
}

/// Height of the water at (x, y): trochoid-like wavelets, heaped up round the body, with foam at its waterline.
fn sea(h: f64, seed: u64) -> impl Fn(f64, f64) -> f64 + Sync {
    let n1 = Noise2::new(7.0, seed);
    let n2 = Noise2::new(2.2, seed + 1);
    let n3 = Noise2::new(0.75, seed + 2);
    let n4 = Noise2::new(3.0, seed + 3);
    move |x, y| {
        let w = n1.at(x, y) * 2.6;
        let c1 = 1.0 - (0.36 * x + 0.17 * y + w).sin().abs();
        let c2 = 1.0 - (-0.22 * x + 0.47 * y + 0.8 * w + 1.0).sin().abs();
        let rb = ((x - BODY.0) / 13.4).hypot((y - BODY.1) / 9.4);
        let heap = (-(rb - 0.8).max(0.0).powi(2) / 0.05).exp();
        let foam = (-((rb - 1.03 - 0.07 * n4.at(x, y)) / 0.085).powi(2)).exp();
        let rim = ((x.hypot(y) - 20.0) / 4.0).clamp(0.0, 1.0);
        let waves = 0.95 * c1 * c1 + 0.6 * c2 * c2 + 0.16 * n2.at(x, y);
        h + 2.2 + waves * (1.0 - 0.5 * rim) + 1.3 * heap + foam * (0.35 + 0.5 * n3.at(x, y).abs()) - 0.5 * rim
    }
}

/// Lapstrake fishing boat in the frame m (u to the bow, v across, w up) about c, with its snapped mast and its boatman.
fn boat(cfg: &Cfg, c: V3, m: M3) -> Vec<Op> {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    // half its length
    const L: f64 = 7.4;
    let wall = fp(0.8, 1.6);
    let hull = move |p: V3| {
        let V3([u, side, w]) = m.inv(p - c);
        let t = (u / L).clamp(-1.0, 1.0);
        let aft = (1.0 - ((t + 0.2) / 1.2).powi(2)).clamp(0.0, 1.0).sqrt();
        let half = 2.75 * if t > -0.2 { aft } else { 1.0 - 0.35 * (t + 0.2).powi(2) };
        // the forefoot rises to the stem
        let keel = -1.7 + 1.5 * t.max(0.0).powi(3);
        let top = 1.15 + 1.35 * (t + 0.1).max(0.0).powi(2) + 0.3 * t * t;
        let q = ((w - keel) / (top - keel).max(0.3)).clamp(0.0, 1.0);
        let lap = 0.16 * (1.0 - (q * 4.0).fract());
        let hb = half * q.powf(0.42);
        let out = smax(smax(side.abs() - hb - lap, keel - w, 0.1), (w - top).max(u.abs() - L), 0.1);
        let inn = (side.abs() - hb + wall).max(keel + 0.9 - w).max((u + 0.2).abs() - L + wall + 0.2);
        smax(out, -inn, 0.1) * 0.75
    };
    let p = |x: f64, y: f64, z: f64| c + m * v(x, y, z);
    let r = |r| cfg.r_feature(r);
    let reach = V3::splat(L + 1.5);
    let stem = [p(L * 0.86, 0.0, -0.4), p(L * 0.97, 0.0, 1.2), p(L * 1.04, 0.0, 3.4)];
    let mut ops = vec![
        add(Func(hull, c - reach, c + reach), 0.0),
        add(Tube::new(&stem, &[fp(0.5, 0.65), fp(0.5, 0.65), fp(0.42, 0.6)], false), 0.12),
    ];
    // thwarts
    for u in [-1.2, 3.3] {
        let hw = 2.75 * (1.0 - ((u / L + 0.2) / 1.2_f64).powi(2)).sqrt() - 0.2;
        ops.push(add(Tube::new(&[p(u, -hw, 0.75), p(u, hw, 0.75)], &[fp(0.42, 0.56); 2], false), 0.08));
    }
    // snapped mast
    let mast = [p(1.9, 0.0, -0.9), p(1.75, 0.1, 3.0), p(1.6, 0.2, 5.0)];
    ops.push(add(Tube::new(&mast, &[0.5, 0.46, 0.42], false), 0.12));
    for (a, b, z) in [(0.22, 0.1, 6.1), (-0.2, -0.12, 5.7), (0.0, 0.26, 5.5)] {
        ops.push(add(Cone(p(1.6 + a * 0.5, 0.2 + b * 0.5, 4.7), p(1.55 + a, 0.2 + b, z), r(0.3), r(0.2)), 0.05));
    }
    // the boatman, crouched against the forward thwart, his hat tipped back to look up
    let k = p(3.7, 0.1, 0.9);
    ops.push(add(Ellipsoid(k + UP * 0.5, v(0.95, 0.9, 1.35), M3::ID), 0.15));
    ops.push(add(Sphere(k + UP * 2.0, 0.66), 0.12));
    // arms flung over the head
    let M3([bow, across, _]) = m;
    for sx in [-1.0, 1.0] {
        let sh = k + UP * 1.25 + across * 0.75 * sx;
        let arm = [sh, sh + across * 0.75 * sx + UP * 0.5, sh + across * 0.45 * sx + UP * 1.55 - bow * 0.5];
        ops.push(add(Tube::new(&arm, &[r(0.36); 3], false), 0.1));
    }
    // conical straw hat, stepped by its courses
    let ax = v(0.3, -0.25, 1.0).unit();
    let (a, b, w) = frame(ax, UP);
    for i in 0..6 {
        let wide = 1.5 - 0.23 * i as f64;
        ops.push(add(Ellipsoid(k + UP * 2.35 + ax * 0.2 * i as f64, v(wide, wide, 0.3), M3([a, b, w])), 0.05));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 1650;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut rng = Rng::new(SEED);
    // mean waterline
    let w = h + 3.0;
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 32.0), cfg.vox(0.12));

    // body: the dome bowed forward over sloping shoulders
    let hc = v(0.6, 2.8, w + 18.6);
    let hr = rot(12.0, 0.0, -14.0);
    let wet = runnels((0.8, 5.0), SEED + 11, (w - 1.0, w + 23.5), fp(0.42, 0.38), 13.0);
    let wetted = |c: V3, radii: V3, r: M3| Displace(Ellipsoid(c, radii, r), wet.clone(), 0.45);
    let mut ops = vec![
        add(wetted(hc, v(6.5, 6.4, 7.4), hr), 0.0),
        // thick neck
        add(wetted(hc + v(0.1, 2.0, -5.0), v(6.6, 6.2, 5.6), M3::ID), 3.0),
        // shoulders and chest
        add(wetted(v(BODY.0, BODY.1 - 0.6, w + 7.6), v(11.2, 7.0, 7.6), M3::ID), 4.5),
        add(wetted(v(BODY.0, BODY.1, w + 0.6), v(12.4, 8.4, 5.4), M3::ID), 3.0),
    ];
    // right arm: down over the boat's stern
    let arm_wet = |seed, z| runnels((0.0, 5.0), seed, z, 0.25, 26.0);
    let wr = v(-14.2, -7.4, w + 6.9);
    let arm = limb(&[v(-7.5, 5.0, w + 10.4), v(-13.2, 1.8, w + 11.2), v(-15.4, -3.0, w + 9.6), wr], &[3.7, 3.1, 2.5, 1.75], 6);
    ops.push(add(Displace(arm, arm_wet(SEED + 21, (w + 2.0, w + 14.0)), 0.3), 2.0));
    ops.extend(hand(wr, v(0.12, -0.8, -0.6), v(0.05, -0.6, 0.8), 1.0, 27.0, 13.0, 1.12));
    // left arm: reared out of the water, hand open above the boat's bow
    let wl = v(15.6, -5.6, w + 13.2);
    let arm = limb(&[v(10.0, 5.5, w + 9.6), v(15.0, 3.2, w + 7.6), v(16.6, -1.4, w + 9.2), wl], &[3.7, 3.0, 2.4, 1.7], 6);
    ops.push(add(Displace(arm, arm_wet(SEED + 31, (w + 3.0, w + 15.0)), 0.3), 2.0));
    ops.extend(hand(wl, v(-0.25, -0.45, 0.86), v(0.2, 0.85, 0.5), -1.0, 22.0, 17.0, 1.08));

    // face
    let p = |x: f64, y: f64, z: f64| hc + hr * v(x, y, z);
    // brow bank
    ops.push(add(Ellipsoid(p(0.0, -5.0, 2.6), v(3.9, 1.5, 0.9), hr), 1.2));
    let re = 1.75;
    for sx in [-1.0, 1.0] {
        let ec = p(sx * 2.55, -4.75, 0.3);
        ops.push(sub(Sphere(ec + hr * v(0.0, -0.9, 0.0), re + 0.45), 0.5));
        ops.push(add(Sphere(ec, re), 0.08));
        let tilt = hr * rot(0.0, -sx * 17.0, 0.0);
        // upper and lower lids: caps of a shell on the eyeball
        for (up, r, cut) in [(v(0.0, 0.18, 1.0), re + 0.42, 0.55), (v(0.0, 0.0, -1.0), re + 0.32, 1.05)] {
            let n = tilt * up.unit();
            let lid = move |q: V3| smax((q - ec).len() - r, cut - (q - ec).dot(n), 0.25);
            ops.push(add(Func(lid, ec - V3::splat(r), ec + V3::splat(r)), 0.25));
        }
    }
    let mouth = [p(-2.1, -5.75, -3.9), p(-0.9, -6.1, -3.45), p(0.9, -6.1, -3.45), p(2.1, -5.75, -3.9)];
    ops.push(sub(limb(&mouth, &[0.12, 0.26, 0.26, 0.12], 6), 0.25));
    f.apply_ops(&ops);
    // drips running off the raised forearm and elbow
    for (x, y, len) in [(16.4, -0.4, 2.6), (15.4, 1.8, 1.8), (16.2, -2.6, 1.7), (-15.2, -2.0, 2.3), (-15.0, -4.4, 1.6)] {
        let from = v(x, y, w + if x > 0.0 { 8.6 } else { 9.4 });
        if let Some(q) = f.surface_point(from, -UP, 5.0) {
            f.add(Tube::new(&[q + UP * 0.7, q - UP * (len * 0.5), q - UP * len], &[0.75, rf(0.36), rf(0.42)], false), 0.4);
        }
    }

    // sea: its height over every column of the grid, then blended with the body
    let height = sea(h, SEED);
    let (lo, cell, [nx, ny, _]) = (f.lo, f.h, f.n);
    let zs: Vec<f64> = (0..nx * ny).map(|i| height(lo[0] + cell * (i / ny) as f64, lo[1] + cell * (i % ny) as f64)).collect();
    f.map(|p, d| {
        let [i, j] = [0, 1].map(|k| ((p[k] - lo[k]) / cell).round() as usize);
        smin(d, (p[2] - zs[i * ny + j]) * 0.82, 0.5)
    });
    // spray thrown up at the waterline
    for j in 0..26 {
        let a = TAU * j as f64 / 26.0 + rng.uniform(-0.1, 0.1);
        let (x, y) = (BODY.0 + a.sin() * 13.9, BODY.1 - a.cos() * 9.8);
        if x.hypot(y) > r_top - 1.5 {
            continue;
        }
        let d = v(a.sin() * 0.5, -a.cos() * 0.5, 1.0) * rng.uniform(0.7, 1.7);
        let b = v(x, y, height(x, y) - 0.3);
        let jet = [b, b + d * 0.6, b + d + v(d[0] * 0.3, d[1] * 0.3, -0.1)];
        f.add(Tube::new(&jet, &[0.75, fp(0.5, 0.65), fp(0.34, 0.56)], false), 0.35);
    }

    // boat: yawed across the front, stern dragged under, bow kicked up, heeled toward the viewer
    let bow = v(0.95, -0.2, 0.26).unit();
    let across = v(0.0, -0.22, 1.0).cross(bow).unit();
    f.apply_ops(&boat(cfg, v(-6.8, -12.6, w + 1.75), M3([bow, across, bow.cross(across)])));

    // the ladle and a bucket, adrift
    let a = v(8.2, -15.6, height(8.2, -15.6) + 0.35);
    let b = v(12.6, -13.0, height(12.6, -13.0) + 0.75);
    f.add(Tube::new(&[a, b], &[rf(0.4), rf(0.36)], false), 0.1);
    f.add(Cone(a + v(-0.6, -0.4, -0.5), a + v(-0.75, -0.45, 0.75), 1.15, 1.25), 0.1);
    f.sub(Cone(a + v(-0.75, -0.45, 0.9), a + v(-0.85, -0.5, 2.4), fp(0.72, 0.5), fp(0.8, 0.55)), 0.05);
    let bk = v(18.0, -8.0, height(18.0, -8.0) + 0.5);
    let (fu, fv, bn) = frame(v(0.45, -0.5, 0.75), UP);
    let wall = fp(0.68, 1.0);
    let pail = |q: V3| {
        let V3([x, y, z]) = M3([fu, fv, bn]).inv(q - bk);
        let stave = 0.09 * (6.0 * y.atan2(x)).sin().abs();
        let hoop = if (z.abs() - 0.85).abs() < 0.28 { 0.16 } else { 0.0 };
        let d = x.hypot(y) - 1.55 - 0.12 * z;
        smax(smax(d + stave - hoop, z.abs() - 1.5, 0.1), -(d + wall).max(-0.6 - z), 0.1) * 0.85
    };
    f.add(Func(pail, bk - V3::splat(3.0), bk + V3::splat(3.0)), 0.1);
    f.floor(h - 0.6);
    f.within(r_top - 0.25);
    let head_top = f.surface_point(hc, UP, 12.0).ok_or("no head")?[2] - h;
    let solid = Manifold::batch_union(&[textured_base(DIAM, Style::Rocky, SEED, cfg)?, largest(f.to_solid()?)]);
    figure(solid, &[("head_top", head_top)])
}

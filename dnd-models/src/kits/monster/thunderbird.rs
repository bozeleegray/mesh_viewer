//! Parts of `detailed/thunderbird.py` that other figures use.
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::limbs::limb;
use crate::kits::monster::num::FieldExt;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Ellipsoid, Field, Func, Op, Prim, Sphere};
use crate::Cfg;
use std::f64::consts::PI;
use std::sync::Arc;

/// A feather from p along d, its face toward nrm. lift: how far the tip curls toward nrm; sweep: how far it
/// curves sideways; barbs: depth of the slanting grooves; point: higher is blunter.
pub fn feather(cfg: &Cfg, p0: V3, d: V3, nrm: V3, l: f64, w: f64, t: f64, lift: f64, sweep: f64, barbs: f64, point: f64) -> impl Prim {
    let cfg = *cfg;
    let d = d.unit();
    let nrm = (nrm - d * nrm.dot(d)).unit();
    let x = d.cross(nrm);
    let func_ = move |p: V3| {
        let (dx, dy, dz) = (p[0] - p0[0], p[1] - p0[1], p[2] - p0[2]);
        let u = dx * x[0] + dy * x[1] + dz * x[2];
        let vv = dx * d[0] + dy * d[1] + dz * d[2];
        let h = dx * nrm[0] + dy * nrm[1] + dz * nrm[2];
        let q = (vv / l).clamp(0.0, 1.0);
        let (u, h) = (u - sweep * q * q, h - lift * q * q);
        let half = w * (1.0 - q.powf(point)).clamp(0.0, 1.0).sqrt() * (0.6 + 0.4 * (q * 3.0).min(1.0));
        let au = u.abs();
        let mut face = h.abs() - t * (1.0 - 0.25 * (au / w).clamp(0.0, 1.0).powi(2)) - 0.13 * (1.0 - au / 0.24).clamp(0.0, 1.0);
        if barbs != 0.0 {
            // half as deep for FDM, where they would thin the blade
            let s = (vv - 1.1 * au) / 0.85;
            face = face + cfg.pick(barbs, barbs * 0.5) * (1.0 - (2.0 * (s - s.floor()) - 1.0).abs()) * ((au - 0.2) / 0.2).clamp(0.0, 1.0);
        }
        smax(smax(au - half, (-vv).max(vv - l), 0.1), face, 0.16) * 0.8
    };
    let m = w + sweep.abs() + lift.abs() + t + 0.2;
    let e = p0 + d * l;
    Func(func_, p0.min(e) - V3::splat(m), p0.max(e) + V3::splat(m))
}

/// An angular block of rock: a tapering prism of uneven faces with a sloping top, ledged along its bedding.
pub fn shard(c: &[f64; 2], top_: f64, r: f64, h: f64, lean: &[f64; 2], seed: u64, sides: usize, slope: f64) -> impl Prim {
    let mut rng = Rng::new(seed);
    let mut planes = Vec::new();
    for i in 0..sides {
        let a = 2.0 * PI * (i as f64 + rng.uniform(-0.28, 0.28)) / sides as f64;
        planes.push((v(a.cos(), a.sin(), rng.uniform(0.14, 0.42)).unit(), r * rng.uniform(0.82, 1.08)));
    }
    let a = rng.uniform(0.0, 2.0 * PI);
    let top = v(slope * a.cos(), slope * a.sin(), 1.0).unit();
    let rm = rot(lean[0], lean[1], 0.0);
    let o = v(c[0], c[1], top_);
    let (n1, n2) = (Arc::new(Noise3::new(2.6, seed)), Arc::new(Noise3::new(0.8, seed + 1)));
    let bed = v(rng.uniform(-0.2, 0.2), rng.uniform(-0.2, 0.2), 1.0).unit();
    let step = rng.uniform(2.0, 2.7);
    let func_ = {
        let n1 = n1.clone();
        let n2 = n2.clone();
        let planes = planes.clone();
        move |p: V3| {
            let (dx, dy, dz) = (p[0] - o[0], p[1] - o[1], p[2] - o[2]);
            let x = rm.0[0][0] * dx + rm.0[0][1] * dy + rm.0[0][2] * dz;
            let y = rm.0[1][0] * dx + rm.0[1][1] * dy + rm.0[1][2] * dz;
            let z = rm.0[2][0] * dx + rm.0[2][1] * dy + rm.0[2][2] * dz;
            let q = n1.at(p);
            let s = (x * bed[0] + y * bed[1] + z * bed[2] + 0.5 * q) / step;
            let s = s - s.floor();
            let ledge = 0.42 * s + 0.35 * (1.0 - s / 0.12).clamp(0.0, 1.0);
            let mut d = f64::MIN;
            for (n, off) in planes.iter().copied() {
                let vv = x * n[0] + y * n[1] + z * n[2] - off - h * 0.5 * n[2];
                d = d.max(vv);
            }
            let d = (d + ledge - 0.25).max(x * top[0] + y * top[1] + (z - h) * top[2]);
            (d + 0.22 * q + 0.09 * n2.at(p)) * 0.85
        }
    };
    let e = r * 1.9 + 1.0 + h * 0.35;
    Func(func_, v(c[0] - e, c[1] - e, top_ - 1.0), v(c[0] + e, c[1] + e, top_ + h + r * slope + 1.5))
}

/// Unit outward normal of the field at p, from differences over e mm.
pub fn grad(f: &Field, p: V3, e: f64) -> V3 {
    f.grad(p, e).unit()
}

/// Eagle's foot at c. toes: [(angle, length)]; grip: how far the toes curl down (mm).
pub fn foot(cfg: &Cfg, c: V3, fwd: V3, up: V3, s: f64, toes: &[[f64; 2]], grip: f64) -> Vec<Op> {
    let (fwd, up) = (fwd.unit(), up.unit());
    let lat = fwd.cross(up);
    let mut ops = vec![add(Sphere(c, 1.0 * s), 0.3)];
    for [a, l] in toes.iter().copied() {
        let d = (fwd * a.to_radians().cos() + lat * a.to_radians().sin()).unit();
        let q = vec![c, c + d * l * 0.36 + up * 0.35 * s, c + d * l * 0.74 - up * grip * 0.3, c + d * l - up * grip * 0.75];
        ops.push(add(limb(&q, &[0.85 * s, 0.72 * s, 0.66 * s, 0.6 * s], 5), 0.2));
        for t in [0.38, 0.72] {
            // knuckles and pads
            let m = if t < 0.5 { q[1] } else { q[2] };
            ops.push(add(Ellipsoid(m + up * 0.12 * s, v(0.78, 0.78, 0.74) * s, M3::ID), 0.18));
        }
        if !cfg.fdm {
            for t in linspace(0.18, 0.9, 7) {
                // scutes over the toe
                let m = c + d * l * t + up * (if t < 0.5 { 0.35 * s } else { -grip * (t - 0.45) * 1.2 });
                ops.push(sub(
                    limb(
                        &[-d.cross(up) * 0.7 * s, up * 0.42 * s, d.cross(up) * 0.7 * s]
                            .into_iter()
                            .map(|lat_| m + lat_ + up * 0.45 * s)
                            .collect::<Vec<_>>(),
                        &vec![0.09; 3],
                        3,
                    ),
                    0.05,
                ));
            }
        }
        let e = q[q.len() - 1];
        ops.push(add(
            limb(
                &[e + up * 0.1, e + d * 0.95 * s + up * 0.15 * s, e + d * 1.6 * s - up * 0.75 * s, e + d * 1.5 * s - up * 1.75 * s],
                &[0.6 * s, 0.52 * s, cfg.r_feature(0.38 * s), cfg.pick(0.31, 0.55)],
                5,
            ),
            0.08,
        )); // talon
    }
    ops
}

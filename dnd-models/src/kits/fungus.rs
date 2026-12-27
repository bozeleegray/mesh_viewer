//! Fungi: gilled caps, toadstools that grow out of a surface, bracket fungi. From the Violet Fungus Necrohulk.
use crate::geom::{basis, v, M3, UP, V3};
use crate::kits::sculpt::{bump, disc, ground, step, vine, Local};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, smax, Ellipsoid, Func, Op};
use crate::Cfg;
use std::f64::consts::TAU;

/// Cap of radius r and height t on the third axis of l, gills below, veil patches on top.
pub fn cap(cfg: &Cfg, l: Local, r: f64, t: f64, seed: i64, o: &mut Vec<Op>) {
    let ph = seed as f64 * 1.7;
    let n = (TAU * r / cfg.pick(0.95, 1.9)).round().max(7.0);
    let amp = cfg.pick(0.16, 0.24).min(0.08 * r);
    let (deep, c) = (0.5 * t + 0.12 * r, 1.14 * t);
    let silk = if cfg.fdm || r < 1.8 { 0.0 } else { 0.036 };
    let round = (0.14 * r).clamp(0.2, 0.4);
    let rim = move |a: f64| r * (1.0 + 0.05 * (3.0 * a + ph).sin() + 0.035 * (5.0 * a + 2.0 * ph).sin());
    let f = move |p: V3| {
        let q = l.local(p);
        let (rho, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let w = rim(a);
        let z = q[2] + c - t;
        let k0 = v(rho / w, z / c, 0.0).len();
        let k1 = v(rho / (w * w), z / (c * c), 0.0).len().max(1e-6);
        let dome = k0 * (k0 - 1.0) / k1;
        let below = -deep * (1.0 - rho / w) - 0.32 - q[2];
        let slope = (1.0 + (deep / w).powi(2)).sqrt();
        let gills = amp * (n * a).cos() * step(0.2, 0.45, rho / w) * step(1.0, 0.86, rho / w);
        let silk = silk * (n * 1.5 * a + 2.0 * (rho * 0.8 + ph).sin()).cos() * step(0.25, 0.6, rho / w);
        smax(0.85 * dome + silk, below / slope + gills, round)
    };
    let e = V3::splat(1.12 * r + 0.3 * t);
    o.push(add(Func(f, l.c - e, l.c + e), 0.08));
    // patches of the torn veil
    let mut rng = Rng::new(7000 + seed.unsigned_abs());
    let k = (r * cfg.pick(3.6, 2.0) * if r > 6.0 { 1.6 } else { 1.0 }) as usize;
    for i in 0..k {
        let u = ((i as f64 + 0.4) / k as f64).sqrt() * 0.86;
        let a = 2.4 * i as f64 + rng.uniform(-0.3, 0.3);
        let (x, y) = (u * r * a.cos(), u * r * a.sin());
        let z = c * (1.0 - u * u).sqrt() - (c - t);
        let nn = l.dir(x / (r * r), y / (r * r), (z + c - t) / (c * c)).unit();
        let s = r.sqrt() * rng.uniform(0.24, 0.44) * (1.15 - 0.6 * u);
        let s = s.max(cfg.pick(0.3, 0.5));
        let m = basis(nn, l.dir(a.cos(), a.sin(), 0.2));
        o.push(add(Ellipsoid(l.p(x, y, z) - nn * 0.16, v(s, s * rng.uniform(0.6, 0.95), cfg.pick(0.36, 0.46)), m), 0.05));
    }
}

/// Toadstool from a point on a surface of normal n: it grows out, then up. Returns the middle of its cap.
pub fn toadstool(cfg: &Cfg, p: V3, n: V3, r: f64, len: f64, seed: i64, o: &mut Vec<Op>) -> V3 {
    let up = (n * 0.4 + UP).unit();
    let mid = p + n * (0.6 * len) + UP * (0.1 * len);
    let top = mid + up * (0.7 * len);
    let q = (0.3 * r).max(cfg.pick(0.38, 0.55));
    o.push(add(vine(&[p - n * 0.8, mid, top + up * (0.2 * r)], &[q * 1.5, q * 1.05, q]), 0.25));
    if r > 2.2 {
        o.push(add(disc(mid + up * (0.25 * len), mid + up * (0.25 * len + 0.75), q * 1.9, q * 1.2, 0.3), 0.15)); // ring
    }
    cap(cfg, Local::new(top + up * (0.3 * r), basis(up, v(0.2, 1.0, 0.0)), 1.0), r, 0.62 * r, seed, o);
    top
}

/// Bracket fungus: a half-round shelf out of a surface, zoned on top.
pub fn bracket(cfg: &Cfg, p: V3, out: V3, r: f64, o: &mut Vec<Op>) {
    let x = v(out[0], out[1], 0.0).unit();
    let m = M3([x, UP.cross(x), UP]);
    let l = Local::new(p - x * (0.35 * r), m, 1.0);
    let f = move |p: V3| {
        let q = l.local(p);
        let rho = q[0].hypot(q[1]);
        let a = q[1].atan2(q[0]);
        let w = r * 1.35 * (1.0 + 0.05 * (4.0 * a).cos());
        let t = rho / w;
        let top = 0.32 * r * (1.0 - t * t) + 0.09 * (rho * 5.2).sin();
        let low = -0.75 * r * (1.0 - t) - 0.25;
        smax(smax(0.85 * (q[2] - top), 0.75 * (low - q[2]), 0.12), rho - w, 0.25)
    };
    let e = V3::splat(1.5 * r);
    o.push(add(Func(f, l.c - e, l.c + e), cfg.pick(0.15, 0.2)));
}

/// Lumpy skin: relief for `Displace`, coarse by a and fine by b.
pub fn rough(seed: u64, a: f64, b: f64) -> impl Fn(V3) -> f64 + Send + Sync + 'static {
    let (n1, n2, n3) = (Noise3::new(4.2, seed), Noise3::new(1.5, seed + 1), Noise3::new(0.62, seed + 2));
    move |p| a * n1.at(p) + b * n2.at(p) + 0.3 * b * n3.at(p)
}

/// Cracked cavern floor in worn ledges, up to 2.2 mm over the base top h.
pub fn cavern(h: f64, r_top: f64, seed: u64) -> Op {
    let (n1, n2, n3) = (Noise2::new(8.0, seed), Noise2::new(3.0, seed + 1), Noise2::new(0.9, seed + 2));
    ground(h, r_top, 2.6, move |x, y| {
        let q = 0.9 + 0.75 * n1.at(x, y) + 0.3 * n2.at(x, y);
        let s = q / 0.5; // worn ledges
        let ledge = 0.5 * (s.floor() + step(0.25, 1.0, s - s.floor()));
        let crack = bump(n2.at(x + 40.0, y - 13.0), 0.11);
        (ledge + 0.07 * n3.at(x, y) - 0.32 * crack).clamp(0.05, 2.2)
    })
}

//! Peryton, Large, 50 mm base: half stag, half bird of prey, and it casts the shadow of a man. It rears on a mountain
//! ledge with its talons locked on the rock, forehooves striking, wings thrown up and antlers high, bellowing.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, rot, v, M3, V3};
use crate::kits::limbs::limb;
use crate::kits::monster::num::{arange, interp3, RngExt};
use crate::kits::monster::pelt::{fur_pass, Pelt};
use crate::kits::monster::{thunderbird, undead};
use crate::kits::undead::spline;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, smin, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Func, Prim, Sphere};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const ARM: [&[f64]; 2] = [&[0.0, 0.12, 0.3, 0.42, 0.62, 0.8, 1.0], &[1.9, 1.6, 1.15, 1.25, 1.05, 0.8, 0.52]];
const D_L: &[f64] = &[5.5, 6.8, 8.0, 8.9, 9.6, 10.4, 11.0, 11.2];
const D_S: &[f64] = &[0.0, 0.16, 0.3, 0.48, 0.62, 0.78, 0.92, 1.0];
const D_V: &[V3] = &[
    v(0.1, 0.6, -0.9),
    v(0.25, 0.6, -0.8),
    v(0.45, 0.6, -0.65),
    v(0.72, 0.55, -0.42),
    v(0.9, 0.5, -0.05),
    v(0.72, 0.4, 0.55),
    v(0.46, 0.3, 0.85),
    v(0.22, 0.2, 0.97),
];
const W_P: &[V3] = &[v(2.3, 0.4, 21.4), v(7.6, 4.6, 24.0), v(12.0, 2.6, 31.0), v(14.6, 4.4, 38.4)];
const W_S: &[f64] = &[0.0, 0.3, 0.62, 1.0];

fn wing(cfg: &Cfg, f: &mut Field, sx: f64, h: f64, rng: &mut Rng) {
    let m = v(sx, 1.0, 1.0);
    let line = spline(W_P, 12);
    let ls = linspace(0.0, 1.0, line.len()).map(|a| interp(a, &[0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0], W_S)).collect::<Vec<_>>();
    let at = |tt: &[V3], s: f64, ss: &[f64]| interp3(s, ss, &tt);
    let frame_at = |s: f64| {
        let p = at(&line, s, &ls);
        let nn = (v(0.25, -0.85, -0.45) * (1.0 - s) + v(-0.5, -0.86, 0.1) * s).unit(); // underside, cupped forward
        let d = at(D_V, s, D_S);
        let d = (d - nn * d.dot(nn)).unit();
        ((p + v(0.0, 0.0, h)).zip(m, |a, b| a * b), d.zip(m, |a, b| a * b), nn.zip(m, |a, b| a * b), interp(s, D_S, D_L))
    };
    let t = cfg.pick(0.42, 0.62);
    let fine = linspace(0.0, 1.0, 40).collect::<Vec<_>>();
    let mut ops = vec![add(
        limb(
            &fine.iter().copied().map(|s| frame_at(s).0).collect::<Vec<_>>(),
            &fine.iter().map(|&a| interp(a, &ARM[0], &ARM[1])).collect::<Vec<_>>(),
            2,
        ),
        0.5,
    )];
    for (i, s) in
        [linspace(0.07, 0.6, 12).collect::<Vec<_>>(), linspace(0.65, 1.0, 9).collect::<Vec<_>>()].concat().iter().copied().enumerate()
    {
        // flight feathers
        let (p, d, nn, l) = frame_at(s);
        let prim = i >= 12;
        let side = d.cross(nn) * sx;
        ops.push(add(
            thunderbird::feather(
                cfg,
                p,
                d,
                nn + side * 0.16,
                l * (1.0 + rng.uniform(-0.03, 0.03)),
                if prim { 0.92 } else { 1.05 },
                t,
                if prim { 0.8 } else { 0.4 },
                (if prim { -0.6 } else { 0.2 }) * sx,
                0.13,
                if prim { 3.0 } else { 5.0 },
            ),
            0.03,
        ));
    }
    for face in [1.0, -1.0] {
        for (frac, off, n, w) in [(0.54, 0.38, 17, 0.92), (0.36, 0.66, 19, 0.8), (0.21, 0.9, 21, 0.7)] {
            // coverts
            for j in 0..n {
                let s = 0.03 + 0.95 * (j as f64 + 0.5 * f64::from(n == 19)) / n as f64;
                let (p, d, nn, l) = frame_at(s);
                let k = interp(s, &[0.0, 0.8, 1.0], &[1.0, 0.95, 0.65]);
                let side = d.cross(nn) * sx;
                ops.push(add(
                    thunderbird::feather(
                        cfg,
                        p + nn * face * off * k - d * 0.15,
                        d - nn * face * 0.05,
                        nn * face + side * 0.14 * face,
                        l * frac * k * rng.uniform(0.94, 1.06),
                        w * (0.8 + 0.2 * k),
                        cfg.pick(0.34, 0.45),
                        0.12,
                        0.0,
                        0.09,
                        4.0,
                    ),
                    0.04,
                ));
            }
        }
        for j in 0..25 {
            // marginal coverts over the leading edge
            let s = 0.04 + 0.94 * j as f64 / 25.0;
            let (p, d, nn, _) = frame_at(s);
            let r = interp(s, &ARM[0], &ARM[1]);
            for (u, l_) in [(0.62, 1.4), (-0.25, 1.5)] {
                let o = (nn * face * f64::sqrt(1.0 - u * u) - d * u).unit();
                ops.push(add(thunderbird::feather(cfg, p + o * (r + 0.02), d + o * 0.08, o, l_, 0.62, 0.32, 0.1, 0.0, 0.0, 4.0), 0.05));
            }
        }
    }
    f.apply_ops(&ops);
}

/// Plan distance to the shadow: a walking man, his feet toward the ledge and his head toward the rim.
fn man(x: f64, y: f64) -> f64 {
    let (o, a) = ([0.0, -2.6], (-8.0f64).to_radians()); // origin between the feet, lean of the body axis
    let (c, s) = (a.cos(), a.sin());
    let (u, vv) = ((x - o[0]) * c - (y - o[1]) * s, -(x - o[0]) * s - (y - o[1]) * c);
    let cap = |p: &[f64; 2], q: &[f64; 2], r0: f64, r1: f64| {
        let (bx, by) = (q[0] - p[0], q[1] - p[1]);
        let t = (((u - p[0]) * bx + (vv - p[1]) * by) / (bx * bx + by * by)).clamp(0.0, 1.0);
        (u - p[0] - bx * t).hypot(vv - p[1] - by * t) - (r0 + (r1 - r0) * t)
    };
    let mut d = cap(&[0.0, 9.0], &[0.0, 12.6], 1.65, 2.1); // trunk
    for q in [
        cap(&[-1.6, 13.5], &[1.6, 13.5], 0.85, 0.85),
        cap(&[-0.75, 8.4], &[-1.7, 4.4], 1.15, 0.85),
        cap(&[-1.7, 4.4], &[-2.4, 0.2], 0.85, 0.6),
        cap(&[-2.4, 0.2], &[-3.6, -0.1], 0.6, 0.45),
        cap(&[0.75, 8.4], &[1.9, 4.6], 1.15, 0.85),
        cap(&[1.9, 4.6], &[2.0, 0.4], 0.85, 0.6),
        cap(&[2.0, 0.4], &[3.2, -0.1], 0.6, 0.45),
        cap(&[-2.3, 13.4], &[-3.9, 10.6], 0.75, 0.6),
        cap(&[-3.9, 10.6], &[-4.6, 7.6], 0.6, 0.48),
        cap(&[-4.6, 7.6], &[-4.6, 6.7], 0.6, 0.4),
        cap(&[2.3, 13.4], &[4.1, 11.0], 0.75, 0.6),
        cap(&[4.1, 11.0], &[5.4, 8.6], 0.6, 0.48),
        cap(&[5.4, 8.6], &[5.9, 7.9], 0.6, 0.4),
    ] {
        // shoulders // legs // arms
        d = smin(d, q, 0.35);
    }
    let d = smin(d, cap(&[0.0, 14.0], &[0.0, 15.2], 0.65, 0.65), 0.3);
    d.min(u.hypot((vv - 16.6) / 1.15) - 1.35)
}

fn ground(h: f64, r_top: f64, seed: u64) -> impl Prim {
    let (n1, n2, n3, n4) = (
        Arc::new(Noise2::new(5.5, seed)),
        Arc::new(Noise2::new(1.5, seed + 1)),
        Arc::new(Noise2::new(7.0, seed + 2)),
        Arc::new(Noise2::new(0.5, seed + 3)),
    );
    let func_ = {
        let n1 = n1.clone();
        let n2 = n2.clone();
        let n3 = n3.clone();
        let n4 = n4.clone();
        move |p: V3| {
            let (x, y) = (p[0], p[1]);
            let r = x.hypot(y);
            let top = 1.15 + 0.16 * n1.at(x, y) + 0.12 * n2.at(x, y) + 0.05 * n4.at(x, y)
                - 0.32 * (1.0 - n3.at(x, y).abs() / 0.05).clamp(0.0, 1.0);
            let man = man(x, y);
            let near = ((1.2 - man) / 1.0).clamp(0.0, 1.0); // level the rock around the outline so that it reads
            let top = top * (1.0 - near) + 1.18 * near;
            let top = if man < 0.0 { (1.18 + man * 3.5).max(0.62) } else { top };
            let top = top * ((r_top - 0.25 - r) / 0.9).clamp(0.0, 1.0).powf(0.5);
            ((p[2] - h - top) * 0.75).max(r - (r_top - 0.25))
        }
    };
    Func(func_, v(-r_top, -r_top, h - 0.6), v(r_top, r_top, h + 1.9))
}

/// One antler in the frame L (a function local -> world); the tines curve up from a tapering beam.
fn antler(cfg: &Cfg, f: &mut Field, l: impl Fn(V3) -> V3, sx: f64, _s: f64, seed: f64) {
    let tip = cfg.pick(0.31, 0.5);
    let nz = Arc::new(Noise3::new(0.5, (seed) as u64));
    let beam = vec![v(0.8, 0.3, 0.9), v(1.7, 1.2, 3.0), v(3.7, 2.1, 5.6), v(5.3, 1.7, 8.6), v(5.5, 0.6, 11.4)];
    let qq = spline(&beam, 8);
    let at = |t: f64| qq[(t * (qq.len() as f64 - 1.0)).round_ties_even() as usize];
    let mut parts = vec![(beam.clone(), vec![0.86, 0.72, 0.64, 0.58, 0.5])];
    for (t, (dx, dy, dz)) in [(0.07, (0.5, -3.0, 1.7)), (0.27, (1.1, -2.7, 1.9)), (0.53, (0.7, -2.6, 2.4))] {
        // brow, bez, trez
        let p0 = at(t);
        parts.push((vec![p0, p0 + v(dx * 0.55, dy * 0.62, dz * 0.22), p0 + v(dx, dy, dz)], vec![0.54, 0.46, tip]));
    }
    for (dx, dy, dz) in [(-1.3, -0.7, 2.9), (0.9, -1.5, 2.3), (1.5, 1.2, 2.5)] {
        // crown
        let p0 = beam[beam.len() - 1];
        parts.push((vec![p0 - v(0.0, 0.0, 0.3), p0 + v(dx * 0.6, dy * 0.6, dz * 0.42), p0 + v(dx, dy, dz)], vec![0.5, 0.45, tip]));
    }
    for (pts, rs) in &parts {
        let w = pts.iter().copied().map(|q| l(q.zip(v(sx, 1.0, 1.0), |a, b| a * b))).collect::<Vec<_>>();
        let ax = (w[w.len() - 1] - w[0]).unit();
        let fur = |p: V3| {
            let h = (p[0] * ax[0] + p[1] * ax[1] + p[2] * ax[2]) * 0.85;
            cfg.pick(0.17, 0.08) * (nz.at(v(p[0] - ax[0] * h, p[1] - ax[1] * h, p[2] - ax[2] * h)).abs() - 0.3)
        };
        f.add(Displace(limb(&w, &rs, 6), fur, 0.15), 0.22);
    }
    let b0 = v(0.8, 0.35, 1.05);
    for j in 0..9 {
        // burr
        let a = 2.0 * PI * j as f64 / 9.0;
        f.add(Sphere(l((b0 + v(0.86 * a.cos(), 0.86 * a.sin(), -0.05)).zip(v(sx, 1.0, 1.0), |a, b| a * b)), 0.36), 0.12);
    }
}

/// Cloven hoof below the fetlock ank, pointing along d.
fn hoof(cfg: &Cfg, f: &mut Field, ank: V3, d: V3, front: V3) {
    let (d, front) = (d.unit(), front);
    let front = (front - d * front.dot(d)).unit();
    let side = front.cross(d);
    let r = M3([side, front, d]);
    f.add(Sphere(ank, 0.92), 0.3);
    f.add(limb(&[ank, ank + d * 1.3 + front * 0.35], &[0.8, 0.86], 3), 0.2);
    let c = ank + d * 2.3 + front * 0.5;
    f.add(Cone(c - d * 0.8, c + d * 0.85 + front * 0.25, 0.95, 1.12), 0.08);
    f.sub(Cuboid(c + d * 2.5, v(3.0, 3.0, 1.5), 0.0, r), 0.08);
    f.sub(Cuboid(c + front * 1.0 + d * 0.5, v(cfg.pick(0.17, 0.24), 1.0, 1.7), 0.05, r), 0.08);
    for sg in [-1.0, 1.0] {
        // dewclaws
        f.add(Ellipsoid(ank + d * 0.55 - front * 0.75 + side * sg * 0.45, v(0.38, 0.38, 0.62), r), 0.1);
    }
}

/// The last traveller's helm, sword and skull; the nest; grass.
fn props(cfg: &Cfg, f: &mut Field, top: f64, rng: &mut Rng) {
    let pt = |x: f64, y: f64, z: f64| v(x, y, top + z);
    // helm, tipped on its side: a domed shell with a brow band, comb and nasal
    let (c, rm) = (pt(12.6, -9.6, 2.9), rot(-58.0, 18.0, 40.0));
    let g = |x: f64, y: f64, z: f64| c + rm * v(x, y, z);
    f.add(Ellipsoid(c, v(2.35, 2.6, 2.75), rm), 0.0);
    f.sub(Cuboid(g(0.0, 0.0, -3.1), v(4.0, 4.0, 2.6), 0.0, rm), 0.05);
    f.sub(Ellipsoid(g(0.0, 0.0, -0.5), v(2.35 - cfg.pick(0.75, 1.15), 2.6 - cfg.pick(0.75, 1.15), 2.0), rm), 0.05);
    f.add(
        limb(&linspace(0.0, 2.0 * PI, 19).map(|a| g(2.42 * a.cos(), 2.68 * a.sin(), -0.3)).collect::<Vec<_>>(), &vec![0.38; 19], 2),
        0.05,
    );
    f.add(limb(&linspace(0.05, PI - 0.05, 9).map(|a| g(0.0, 2.6 * a.cos(), 2.75 * a.sin())).collect::<Vec<_>>(), &vec![0.36; 9], 3), 0.08);
    f.add(limb(&[g(0.0, -2.62, 0.0), g(0.0, -2.75, -2.2)], &[0.46, 0.5], 2), 0.08);
    for a in (0..8).map(|i| 0.0 + (2.0 * PI - 0.0) * i as f64 / 8 as f64) {
        f.add(Sphere(g(2.72 * a.cos(), 2.98 * a.sin(), -0.3), 0.3), 0.03);
    }
    // sword flat on the rock
    let (a, b) = ([10.2, -16.2], [19.6, -4.6]);
    let d = v(b[0] - a[0], b[1] - a[1], 0.0).unit();
    let n = v(-d[1], d[0], 0.0);
    let s = M3([d, n, v(0.0, 0.0, 1.0)]);
    let (o, ln) = (pt(a[0], a[1], 1.55), (b[0] - a[0]).hypot(b[1] - a[1]));
    let blade = |p: V3| {
        let [h, w, z] = s.inv(p - o).0;
        let half = 0.85 - 0.02 * h - (h - (ln - 1.6)).max(0.0) * 0.45;
        let ridge = 0.55 - 0.32 * (w.abs() / 0.85).clamp(0.0, 1.0);
        (w.abs() - half).max(z.abs() - ridge).max((3.0 - h).max(h - ln)) * 0.8
    };
    f.add(
        Func(
            blade,
            pt(a[0], a[1], 0.7).min(pt(b[0], b[1], 0.7)) - V3::splat(1.0),
            pt(a[0], a[1], 2.3).max(pt(b[0], b[1], 2.3)) + V3::splat(1.0),
        ),
        0.03,
    );
    f.add(limb(&[o + d * 3.0 - n * 2.0, o + d * 2.8, o + d * 3.0 + n * 2.0], &[0.5, 0.45, 0.5], 4), 0.06);
    f.add(limb(&[o + d * 0.5, o + d * 2.9], &[0.48, 0.52], 3), 0.05);
    f.add(Sphere(o + d * 0.2, 0.72), 0.05);
    for t in linspace(0.95, 2.4, 4) {
        f.add(limb(&[o + d * t - n * 0.3, o + d * (t + 0.12) + v(0.0, 0.0, 0.3), o + d * t + n * 0.3], &vec![0.33; 3], 2), 0.05);
    }
    // skull and rib-bones on the other side
    f.apply_ops(&undead::skull_ops(cfg, pt(-13.4, -9.2, 3.05), rot(6.0, 14.0, -24.0), 1.0, 6.0, !cfg.fdm).0);
    f.add(Ellipsoid(pt(-13.4, -9.0, 1.4), v(1.7, 1.7, 0.6), M3::ID), 0.3);
    for ((x0, y0), (x1, y1)) in [((-18.6, -4.2), (-14.6, -5.0)), ((-17.6, -11.4), (-15.2, -14.4))] {
        let (p0, q) = (pt(x0, y0, 1.7), pt(x1, y1, 1.6));
        let e = (q - p0).unit();
        let m = e.cross(v(0.0, 0.0, 1.0));
        f.add(limb(&[p0, q], &[0.52, 0.48], 2), 0.1);
        for c_ in [p0, q] {
            for sg in [-1.0, 1.0] {
                f.add(Sphere(c_ + m * sg * 0.42, 0.62), 0.15);
            }
        }
    }
    // nest: woven sticks round a bowl, two eggs
    let c = pt(-13.6, 10.2, 1.2);
    f.add(Ellipsoid(c + v(0.0, 0.0, 0.2), v(3.7, 3.7, 1.3), M3::ID), 0.3);
    f.sub(Ellipsoid(c + v(0.0, 0.0, 1.6), v(2.5, 2.5, 1.5), M3::ID), 0.3);
    for _ in 0..46 {
        let (a, r, z) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(2.9, 3.9), rng.uniform(0.2, 1.7));
        let t = a + PI / 2.0 + rng.uniform(-0.45, 0.45);
        let e = v(t.cos(), t.sin(), rng.uniform(-0.16, 0.16));
        let (m, l_) = (c + v(r * a.cos(), r * a.sin(), z - 0.25 * (r - 3.3).abs()), rng.uniform(1.3, 2.2));
        f.add(
            limb(&[m - e * l_, m + v(0.2 * a.cos(), 0.2 * a.sin(), 0.0), m + e * l_], &[cfg.r_feature(0.3), 0.4, cfg.r_feature(0.3)], 3),
            0.08,
        );
    }
    for (x, y, a) in [(-0.95, -0.2, 25.0), (1.0, 0.35, -40.0)] {
        f.add(Ellipsoid(c + v(x, y, 1.35), v(0.98, 0.98, 1.35), rot(68.0, 0.0, a)), 0.05);
    }
    for (x, y) in [(-20.0, 2.0), (14.8, 12.8), (17.8, 6.0), (-8.6, -18.4), (6.8, -20.2), (4.6, 19.8), (-7.4, 17.8), (19.8, 0.4)] {
        // grass
        for j in 0..9 {
            // blades arching out from the clump
            let a = 2.0 * PI * (j as f64 + rng.uniform(-0.3, 0.3)) / 9.0;
            let d = v(a.cos(), a.sin(), 0.0);
            let (q, l_) = (pt(x, y, 0.8) + d * rng.uniform(0.3, 0.9), rng.uniform(1.5, 3.4));
            f.add(
                limb(&[q, q + d * 0.25 + v(0.0, 0.0, l_ * 0.6), q + d * 0.4 * l_ + v(0.0, 0.0, l_)], &[0.46, 0.42, cfg.pick(0.3, 0.48)], 4),
                0.04,
            );
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1499;
    let dd = DIAM;
    let (rm, top, r_top) = base_dims(dd);
    let mut rng = Rng::new(seed);
    let p0 = |x: f64, y: f64, z: f64| v(x, y, top + z);
    let mut f = Field::new(v(-24.8, -24.8, top - 0.6), v(24.8, 24.8, top + 52.0), cfg.vox(0.145));
    f.add(ground(top, r_top, seed + 1), 0.0);
    for (i, (x, y, r, h, lx, ly)) in [
        (-3.8, 4.6, 4.3, 4.6, 3.0, -2.0),
        (3.9, 4.4, 4.2, 4.9, -3.0, -2.0),
        (0.2, 7.6, 4.6, 4.1, 0.0, 3.0),
        (0.0, 2.9, 3.2, 4.0, 0.0, -4.0),
        (-7.2, 7.0, 3.0, 2.6, 8.0, 3.0),
        (7.6, 7.4, 3.2, 2.5, -6.0, 4.0),
        (1.6, 11.6, 3.2, 2.3, 3.0, 6.0),
        (8.2, 2.4, 2.1, 2.2, -8.0, -4.0),
    ]
    .into_iter()
    .enumerate()
    {
        f.add(thunderbird::shard(&[x, y], top, r, h, &[lx, ly], seed + (7 * i) as u64, 5 + i % 3, 0.05), 0.12);
    }
    for _ in 0..26 {
        // scree
        let (a, rr) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(8.0, 21.5));
        let (x, y) = (rr * a.cos(), rr * a.sin());
        let s = rng.uniform(0.5, 1.1);
        if man(x, y) > 1.6 && (x + 13.6).hypot(y - 10.2) > 5.0 && (x + 13.4).hypot(y + 9.2) > 3.4 {
            f.add(
                thunderbird::shard(
                    &[x, y],
                    top + 0.6,
                    s,
                    s * rng.uniform(0.9, 1.3),
                    &[rng.uniform(-14.0, 14.0), rng.uniform(-14.0, 14.0)],
                    rng.integers(0, 1000000) as u64,
                    5,
                    0.25,
                ),
                0.05,
            );
        }
    }
    // ---- the body, in a field of its own as the form that coat and feathers follow
    let (rump, chest) = (p0(0.0, 6.0, 14.2), p0(0.0, -2.6, 20.4));
    let ax = (chest - rump).unit();
    let bm = M3([v(1.0, 0.0, 0.0), ax.cross(v(1.0, 0.0, 0.0)), ax]);
    let hc = p0(0.5, -6.6, 33.0);
    let hm = rot(10.0, 0.0, 16.0);
    let neck = vec![chest + v(0.0, -0.2, 0.6), p0(0.0, -4.4, 24.2), p0(0.1, -5.6, 28.0), p0(0.3, -5.4, 31.2), hc + v(0.0, 0.3, -0.2)];
    let mut b = Field::new(v(-9.5, -20.0, top + 3.5), v(9.5, 13.0, top + 37.0), cfg.vox(0.17));
    let mut ops = vec![
        add(Ellipsoid(chest - ax * 1.6, v(3.7, 4.0, 5.0), bm), 0.0),
        add(Ellipsoid((rump + chest) / 2.0 - ax * 0.6, v(3.0, 3.1, 5.4), bm), 1.2),
        add(Ellipsoid(rump, v(3.1, 3.1, 3.8), bm), 1.2),
        add(Ellipsoid(p0(0.0, -4.6, 19.2), v(2.4, 2.0, 3.0), rot(-20.0, 0.0, 0.0)), 1.0),
        add(limb(&neck, &[3.3, 2.7, 2.1, 1.75, 1.6], 6), 1.2),
    ];
    // forelegs: shoulder, elbow, knee, fetlock
    let fore = [
        [p0(-2.7, -2.8, 20.4), p0(-3.1, -4.2, 16.2), p0(-3.5, -9.6, 16.9), p0(-3.4, -10.8, 11.8)],
        [p0(2.7, -3.0, 20.8), p0(3.2, -5.2, 17.2), p0(3.6, -10.4, 19.6), p0(3.7, -14.4, 16.6)],
    ];
    for (sx, [sh, el, kn, fe]) in [-1.0, 1.0].into_iter().zip(fore.iter().copied()) {
        ops.push(add(Ellipsoid(sh + v(sx * 0.1, 0.3, -0.4), v(1.5, 2.3, 3.4), rot(-22.0, 0.0, 0.0)), 0.8));
        ops.push(add(limb(&[sh, el], &[2.0, 1.5], 3), 0.7));
        ops.push(add(limb(&[el, el + (kn - el) * 0.35 + v(0.0, 0.0, -0.1), kn], &[1.45, 1.35, 0.92], 6), 0.45));
        ops.push(add(Ellipsoid(kn, v(0.95, 1.0, 1.05), M3::ID), 0.25));
        ops.push(add(limb(&[kn, (kn + fe) / 2.0, fe], &[0.86, 0.66, 0.74], 6), 0.2));
    }
    // hind legs: hip, knee, ankle
    let (mut hind, mut feet) = (Vec::new(), Vec::new());
    for sx in [-1.0, 1.0] {
        let (fx, fy) = (sx * 3.9, 2.9 + 0.5 * sx);
        let tp = f.surface_point(p0(fx, fy, 0.2), v(0.0, 0.0, 1.0), 8.0).unwrap();
        feet.push(v(fx, fy, tp[2] + 0.75));
        hind.push((rump + v(sx * 2.0, -0.4, -0.2), p0(sx * 4.3, 1.0, 11.6), p0(sx * 3.9, 5.3, 8.3), feet[usize::from(sx > 0.0)]));
        let (hp, kn, an, _) = hind[usize::from(sx > 0.0)];
        ops.push(add(limb(&[hp, (hp + kn) / 2.0 + v(0.0, 0.4, 0.0), kn], &[2.7, 2.4, 1.5], 6), 0.9));
        ops.push(add(limb(&[kn, (kn + an) / 2.0 + v(0.0, 0.1, -0.1), an], &[1.5, 1.2, 0.85], 6), 0.4));
    }
    let line = spline(W_P, 12).iter().map(|&q| q + v(0.0, 0.0, top)).collect::<Vec<_>>();
    for sx in [-1.0, 1.0] {
        ops.push(add(
            limb(&[p0(sx * 1.2, -0.6, 19.6), p0(sx * 2.0, 0.0, 21.0), line[3].zip(v(sx, 1.0, 1.0), |a, b| a * b)], &[2.0, 1.9, 1.6], 6),
            0.9,
        ));
        ops.push(add(
            limb(
                &line[..14].iter().map(|q| q.zip(v(sx, 1.0, 1.0), |a, b| a * b)).collect::<Vec<_>>(),
                &linspace(0.0, 0.32, 14).map(|a| interp(a, &ARM[0], &ARM[1])).collect::<Vec<_>>(),
                2,
            ),
            0.5,
        ));
    }
    b.apply_ops(&ops);
    f.apply_ops(&ops);
    // ---- the stag's coat: short locks over neck, shoulders and forelegs
    let regs = [
        [
            (0..4)
                .map(|i| (neck[i], neck[i + 1], 3.4 - 0.4 * i as f64, (neck[i] - neck[i + 1]).unit() + v(0.0, 0.2, 0.0)))
                .collect::<Vec<_>>(),
            vec![(chest, chest - ax * 3.5, 4.2, -ax)],
        ]
        .concat(),
        fore.iter()
            .copied()
            .flat_map(|q| [(0, 2.2), (1, 1.6), (2, 1.0)].into_iter().map(move |(i, r)| (q[i], q[i + 1], r, (q[i + 1] - q[i]).unit())))
            .collect::<Vec<_>>(),
    ]
    .concat()
    .iter()
    .copied()
    .enumerate()
    .map(|(i, (a, c, r, fl))| Pelt::locks(cfg, &[(a, c, r)], fl, 0.62, 1.9, 0.17, seed + 20 + i as u64))
    .collect::<Vec<_>>();
    fur_pass(
        &mut f,
        &regs,
        &Pelt::clumps(&[], v(0.0, 0.0, 1.0), 1.0, 2.0, 0.0, seed),
        &arange(-24.0, 25.0, 4.0).map(|y| (p0(-20.0, y, 0.0), p0(20.0, y, 0.0), 6.0)).collect::<Vec<_>>(),
        0.5,
    );
    // ---- the eagle's half
    let mut shingle = |a0: V3,
                       a1: V3,
                       rad: f64,
                       flow: V3,
                       pitch: f64,
                       l: f64,
                       w: f64,
                       put: &dyn Fn(V3, V3, V3, f64, f64, &mut Rng, &mut Field),
                       keep: Option<&dyn Fn(V3) -> bool>,
                       t_max: f64,
                       gap: f64,
                       rng: &mut Rng,
                       f: &mut Field| {
        let (a0, a1) = (a0, a1);
        let aa = (a1 - a0).unit();
        let u = aa.cross(if aa[2].abs() < 0.9 { v(0.31, 0.2, 0.93) } else { v(1.0, 0.0, 0.0) }).unit();
        let vv = aa.cross(u);
        let n = 1usize.max(((a1 - a0).len() / pitch) as usize);
        for i in 0..n + 1 {
            let o = a0 + (a1 - a0) * i as f64 / n as f64;
            let m = 6usize.max((2.0 * PI * rad / (w * gap)) as usize);
            for j in 0..m {
                let an = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64 + rng.uniform(-0.1, 0.1)) / m as f64;
                let tp = b.surface_point(o, u * an.cos() + vv * an.sin(), t_max);
                let Some(tp) = tp else {
                    continue;
                };
                if keep.is_some_and(|f| !f(tp)) {
                    continue;
                }
                let g = thunderbird::grad(&mut b, tp, 0.25);
                let fl = flow - g * flow.dot(g);
                if fl.len() > 0.2 {
                    put(tp, fl.unit(), g, l * rng.uniform(0.9, 1.12), w, rng, f);
                }
            }
        }
    };
    let plume = |q: V3, d: V3, g: V3, l: f64, w: f64, _: &mut Rng, f: &mut Field| {
        f.add(thunderbird::feather(cfg, q - g * 0.15, d + g * 0.07, g, l, w, cfg.pick(0.32, 0.4), 0.14, 0.0, 0.07, 2.8), 0.04)
    };
    let lock = |q: V3, d: V3, g: V3, l: f64, w: f64, rng: &mut Rng, f: &mut Field| {
        let side = d.cross(g) * rng.uniform(-0.35, 0.35);
        f.add(
            limb(
                &[
                    q - g * 0.25,
                    q + (d + side * 0.4) * l * 0.4 + g * 0.3,
                    q + (d + side) * l * 0.8 + g * 0.55 - v(0.0, 0.0, 0.08 * l),
                    q + (d + side * 0.6) * l + g * 0.75 - v(0.0, 0.0, 0.12 * l),
                ],
                &[w * 0.8, w * 1.15, w * 0.75, cfg.pick(0.31, 0.48)],
                4,
            ),
            0.07,
        );
    };
    let tail_d = v(0.0, 0.8, -0.6).unit();
    let tail_u = v(1.0, 0.0, 0.0).cross(tail_d).unit();
    let root = rump + v(0.0, 2.0, -0.6);
    for (sp, l, w, up, n) in [(44.0, 10.6, 1.35, 0.0, 9), (40.0, 6.4, 1.1, 0.55, 8), (36.0, 4.2, 0.95, 1.0, 7)] {
        // tail fan and its coverts
        let mut fan = linspace(-sp, sp, n).collect::<Vec<_>>();
        fan.sort_by(|a, b| b.abs().total_cmp(&a.abs())); // the outer feathers first
        for a in fan {
            let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
            f.add(
                thunderbird::feather(
                    cfg,
                    root + v(s * 1.6, 0.0, 0.0) + tail_u * (up - 0.016 * a.abs()),
                    tail_d * c + v(s, 0.0, 0.0),
                    tail_u + v(s * 0.5, 0.0, 0.0),
                    l * (1.0 - 0.0025 * a.abs()),
                    w,
                    cfg.pick(0.44, 0.62),
                    0.5,
                    0.0,
                    0.13,
                    5.0,
                ),
                0.05,
            );
        }
    }
    f.add(limb(&[rump + v(0.0, 0.6, -0.2), root + tail_d * 1.6], &[2.3, 1.3], 4), 0.6);
    for sx in [-1.0, 1.0] {
        wing(cfg, &mut f, sx, top, &mut rng);
    }
    let wing = |q: V3| q[0].abs() > 3.7 && q[2] > top + 20.5;
    shingle(
        rump - ax * 1.6,
        rump + ax * 8.4,
        3.4,
        -ax,
        1.0,
        2.1,
        0.74,
        &plume,
        Some(&|q: V3| !wing(q) && !(q[1] < -2.6 && q[2] > top + 17.0)),
        6.0,
        1.6,
        &mut rng,
        &mut f,
    );
    for (sx, (hp, kn, an, ft)) in [-1.0, 1.0].into_iter().zip(hind.iter().copied()) {
        shingle(
            hp,
            kn,
            2.4,
            (kn - hp).unit() * 0.6 + (an - kn).unit(),
            1.0,
            2.0,
            0.7,
            &plume,
            Some(&|q: V3| q[0] * sx > 1.2),
            6.0,
            1.6,
            &mut rng,
            &mut f,
        );
        shingle(kn, kn + (an - kn) * 0.8, 1.35, (an - kn).unit(), 0.85, 1.9, 0.56, &plume, None, 6.0, 1.6, &mut rng, &mut f);
        f.add(limb(&[an, (an + ft) / 2.0, ft], &[0.86, 0.72, 0.8], 6), 0.2);
        for t in linspace(0.12, 0.85, 6) {
            // scutes down the shank
            let c = an + (ft - an) * t;
            f.add(limb(&[c + v(-0.62, -0.42, 0.05), c + v(0.0, -0.72, -0.08), c + v(0.62, -0.42, 0.05)], &vec![0.27; 3], 3), 0.1);
        }
        let fwd = v(sx * 0.18, -1.0, 0.0);
        f.apply_ops(&thunderbird::foot(cfg, ft, fwd, v(0.0, 0.0, 1.0), 0.86, &[[-34.0, 3.0], [0.0, 3.4], [34.0, 3.0], [180.0, 2.2]], 0.9));
    }
    for sx in [-1.0, 1.0] {
        // scapulars and small feathers over the shoulder of the wing
        let arm = line.iter().map(|q| q.zip(v(sx, 1.0, 1.0), |a, b| a * b)).collect::<Vec<_>>();
        shingle(
            arm[1],
            arm[12],
            1.9,
            v(sx * 0.35, 0.75, -0.65),
            0.95,
            1.8,
            0.66,
            &plume,
            Some(&|q: V3| q[0].abs() > 2.6),
            6.0,
            1.6,
            &mut rng,
            &mut f,
        );
    }
    // ---- the mane, thickest at the throat and brisket, breaking over the first feathers
    let nk = spline(&neck, 4);
    for i in (1..15).step_by(2) {
        let aa = (nk[(i + 1).min(nk.len() - 1)] - nk[i]).unit();
        let q = i as f64 / 14.0;
        shingle(
            nk[i],
            nk[i] + aa * 0.2,
            2.9 - 1.1 * q,
            -aa + v(0.0, 0.12, -0.35),
            1.0,
            3.5 - 0.9 * q,
            0.52,
            &lock,
            Some(&|q: V3| !wing(q)),
            6.0,
            2.5,
            &mut rng,
            &mut f,
        );
    }
    shingle(
        p0(0.0, -3.2, 17.0),
        p0(0.0, -3.4, 21.0),
        2.6,
        v(0.0, 0.1, -1.0),
        1.7,
        3.0,
        0.52,
        &lock,
        Some(&|q: V3| q[1] < -4.2 && q[0].abs() < 2.3),
        6.0,
        2.5,
        &mut rng,
        &mut f,
    );
    // ---- forehooves
    for (sx, [_, el, kn, fe]) in [-1.0, 1.0].into_iter().zip(fore.iter().copied()) {
        let d = (fe - kn).unit();
        hoof(cfg, &mut f, fe, d + v(0.0, 0.25, -0.35), if sx > 0.0 { v(0.0, -0.9, 0.55) } else { v(0.0, -1.0, 0.0) });
        for j in 0..5 {
            // hair at the elbow
            f.add(
                limb(
                    &[
                        el + v(sx * 0.2, 0.7, -0.5),
                        el + v(sx * (0.4 - 0.2 * j as f64), 1.5, -1.2),
                        el + v(sx * (0.5 - 0.3 * j as f64), 1.9, -2.3 - 0.2 * (j % 2) as f64),
                    ],
                    &[0.6, 0.48, cfg.pick(0.32, 0.48)],
                    4,
                ),
                0.15,
            );
        }
    }
    // ---- head
    let l = |q: V3| hc + hm * q;
    let e = |q: V3, r: V3, mm: M3| Ellipsoid(l(q), r, hm * mm);
    let mut h = vec![
        add(e(v(0.0, 0.1, 0.1), v(1.65, 2.0, 1.75), M3::ID), 0.4),
        add(limb(&[l(v(0.0, -0.8, 0.25)), l(v(0.0, -3.4, -0.1)), l(v(0.0, -6.0, -0.75))], &[1.45, 1.08, 0.86], 5), 0.4),
        add(e(v(0.0, -6.35, -0.7), v(0.98, 0.72, 0.78), M3::ID), 0.2),
        add(e(v(0.0, -2.6, 0.55), v(0.75, 2.2, 0.75), M3::ID), 0.4),
        add(
            limb(
                &[l(v(0.0, -0.3, -1.1)), l(v(0.0, -2.4, -2.35)), l(v(0.0, -4.7, -3.75)), l(v(0.0, -5.3, -4.0))],
                &[1.05, 0.72, 0.6, 0.55],
                5,
            ),
            0.25,
        ),
        add(
            limb(
                &[l(v(0.0, -1.6, -1.45)), l(v(0.0, -3.6, -2.35)), l(v(0.0, -5.0, -2.75)), l(v(0.0, -5.8, -3.3))],
                &[0.55, 0.5, 0.5, 0.4],
                5,
            ),
            0.08,
        ),
    ]; // tongue
    for sx in [-1.0, 1.0] {
        h.push(add(e(v(sx * 0.95, -0.7, -0.75), v(0.7, 1.35, 1.2), rot(20.0, 0.0, 0.0)), 0.3)); // cheek
        h.push(sub(e(v(sx * 1.32, -1.75, 0.5), v(0.55, 0.72, 0.52), M3::ID), 0.12)); // eye
        h.push(add(Sphere(l(v(sx * 1.14, -1.74, 0.5)), 0.56), 0.0));
        h.push(add(
            limb(&[l(v(sx * 1.02, -2.55, 0.65)), l(v(sx * 1.5, -1.8, 1.08)), l(v(sx * 1.6, -0.9, 0.8))], &[0.26, 0.32, 0.28], 4),
            0.08,
        )); // lids
        h.push(add(
            limb(&[l(v(sx * 1.05, -2.5, 0.3)), l(v(sx * 1.48, -1.75, 0.02)), l(v(sx * 1.58, -0.95, 0.3))], &[0.2, 0.24, 0.2], 4),
            0.06,
        ));
        h.push(sub(limb(&[l(v(sx * 1.2, -2.75, 0.25)), l(v(sx * 1.05, -3.5, -0.05))], &[0.24, 0.16], 3), 0.08)); // preorbital pit
        h.push(sub(e(v(sx * 0.62, -6.85, -0.55), v(0.24, 0.42, 0.3), rot(0.0, 0.0, sx * 35.0)), 0.06)); // nostril
        h.push(add(limb(&[l(v(sx * 0.62, -5.3, -1.25)), l(v(sx * 0.66, -5.35, -2.25))], &[0.42, cfg.pick(0.31, 0.48)], 3), 0.05)); // fangs
        h.push(add(limb(&[l(v(sx * 0.48, -5.1, -3.55)), l(v(sx * 0.5, -5.3, -2.75))], &[0.38, cfg.pick(0.31, 0.48)], 3), 0.05));
        let mm = rot(0.0, sx * 62.0, 0.0) * rot(-12.0, 0.0, 0.0) * rot(0.0, 0.0, sx * 12.0); // ear: out, back and a little up
        let t = cfg.pick(0.5, 0.68);
        let c = v(sx * 2.9, 0.9, 0.75);
        h.push(add(e(c, v(0.85, t, 1.9), mm), 0.2));
        h.push(sub(Ellipsoid(l(c) + hm * mm * v(0.0, -t * 1.0, 0.05), v(0.5, t * 0.8, 1.3), hm * mm), 0.08));
    }
    f.apply_ops(&h);
    let am = rot(4.0, 0.0, 16.0);
    for sx in [-1.0, 1.0] {
        antler(cfg, &mut f, |q: V3| hc + am * q, sx, 1.0, seed as f64 + 40.0 + sx);
    }
    for (x, y, l_) in [(0.0, -0.9, 1.3), (-0.5, -0.6, 1.2), (0.5, -0.6, 1.2)] {
        // forelock
        f.add(
            limb(
                &[l(v(x * 0.8, y + 0.6, 1.55)), l(v(x, y - 0.3, 1.85)), l(v(x * 1.2, y - l_, 1.35))],
                &[0.5, 0.45, cfg.pick(0.32, 0.48)],
                4,
            ),
            0.12,
        );
    }
    props(cfg, &mut f, top, &mut rng);
    if cfg.fdm {
        // round the knife edges that a 0.4 mm nozzle cannot draw, and thicken everything
        f.map(|_, d| d.clamp(-1.0, 1.0));
        f.blur(0.8);
        f.map(|_, d| d - 0.13);
    }
    f.map(|p, d| d.max(top - 0.5 - p[2]));
    f.map(|p, d| d.max((p[0] * p[0] + p[1] * p[1]).sqrt() - (if p[2] < top + 0.4 { r_top - 0.2 } else { rm - 0.1 })));
    f.fill_voids(); // air pockets sealed in between overlapping parts
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let head_top = hc[2] + 1.8 - top; // -> info
    let mut out = textured_base(dd, Style::Rocky, seed, cfg)?;
    for q in &f.to_solid()?.decompose() {
        if q.bounding_box().map_or(0.0, |b| b.min()[2]) < top - 0.05 {
            out = out.union(q);
        } else if q.volume() > 0.05 {
        }
    }
    let solid = out;
    Ok(Built { pieces: vec![("", solid)], info: vec![("head_top", head_top)] })
}

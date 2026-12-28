//! Stirge, Small, 25 mm base: a blood-drinking cross of bat and mosquito, clamped to a dead stump with its wings up and
//! its proboscis sunk in a drained rat.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::UP;
use crate::geom::{M3, V3, linspace, modulo, rot, v};
use crate::kits::common::smoothstep;
use crate::kits::limbs::limb;
use crate::kits::membrane::polyline;
use crate::kits::skin::{Spot, Swept, Web};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, Tube, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

/// n roughly uniform unit directions (Fibonacci sphere).
fn fib(n: usize) -> impl Iterator<Item = V3> {
    (0..n).map(move |i| {
        let i = i as f64 + 0.5;
        let phi = (1.0 - 2.0 * i / n as f64).acos();
        let th = PI * (1.0 + 5.0_f64.powf(0.5)) * i;
        v(th.cos() * phi.sin(), th.sin() * phi.sin(), phi.cos())
    })
}

/// Raised bat wings: arm, thumb hook, three fingers, and skin back to the flank.
fn wings(cfg: &Cfg, ops: &mut Vec<Op>, hh: f64) {
    let th = cfg.pick(0.37, 0.56);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let tip = cfg.pick(0.31, 0.54);
    for sx in [-1.0, 1.0] {
        let lift = if sx > 0.0 { 0.0 } else { -0.5 }; // not quite a mirror image
        let (sh, el, wr) = (vv(sx * 1.2, 0.8, 11.6), vv(sx * 4.0, 2.6, 13.0 + lift), vv(sx * 6.2, 1.4, 16.6 + lift));
        let f1 = vec![wr, vv(sx * 8.6, 1.6, 19.0 + lift), vv(sx * 10.6, 2.8, 19.6 + lift)];
        let f2 = vec![wr, vv(sx * 9.0, 2.6, 16.4 + lift), vv(sx * 11.2, 4.0, 14.2 + lift)];
        let f3 = vec![wr, vv(sx * 7.6, 3.6, 14.0 + lift), vv(sx * 8.4, 5.2, 10.6 + lift)];
        let fl = vec![sh, vv(sx * 2.0, 3.0, 11.0), vv(sx * 2.4, 5.4, 8.9)];
        ops.push(add(
            limb(&[sh - v(0.4 * sx, 0.0, 0.5), sh, (sh + el) / 2.0 + v(0.0, 0.1, 0.35), el], &[1.0, 0.85, 0.6, 0.55], 5),
            0.25,
        ));
        ops.push(add(limb(&[el, (el + wr) / 2.0 + v(0.15 * sx, 0.15, 0.0), wr], &[0.55, 0.5, 0.52], 5), 0.08));
        ops.push(add(Sphere(el, 0.62), 0.08));
        ops.push(add(Sphere(wr, 0.6), 0.08));
        // thumb
        ops.push(add(
            limb(
                &[wr, wr + v(0.1 * sx, -0.8, 0.9), wr + v(0.35 * sx, -1.8, 0.8), wr + v(0.5 * sx, -2.2, 0.1)],
                &[0.44, 0.42, 0.36, tip],
                5,
            ),
            0.08,
        ));
        for f in [&f1, &f2, &f3] {
            ops.push(add(limb(&f, &[0.46, 0.4, tip], 8), 0.06));
            ops.push(add(Sphere(f[1], 0.45), 0.08));
        }
        let pl = |f: &[V3]| polyline(&spline(f, 10));
        for (i, (a, b, sag, sc)) in [(&f1, &f2, 0.45, 0.3), (&f2, &f3, 0.5, 0.28)].into_iter().enumerate() {
            ops.push(add(Web::new(pl(a), pl(b), th, sag, v(0.0, 1.0, 0.2), sc, 10 * i as u64 + (sx > 0.0) as u64), 0.05));
        }
        // inner panel: elbow to wrist and third finger on one side, the flank on the other
        let arm = polyline(&spline(&[el, wr, f3[1], f3[2]], 10));
        let body = polyline(&spline(&[el, (el + fl[1]) / 2.0, fl[1], fl[2]], 10));
        ops.push(add(Web::new(arm, body, th, 0.45, v(0.0, 1.0, 0.2), 0.16, 31 + (sx > 0.0) as u64), 0.05));
        ops.push(add(
            Web::new(
                polyline(&spline(&[el, sh], 10)),
                polyline(&spline(&[el, fl[1], fl[1] + v(-0.6 * sx, -0.4, 0.0)], 10)),
                th,
                0.1,
                v(0.0, 1.0, 0.0),
                0.0,
                5,
            ),
            0.08,
        ));
    }
}

fn body(cfg: &Cfg, ops: &mut Vec<Op>, hh: f64, seed: u64) {
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let (n1, n2) = (Arc::new(Noise3::new(0.9, seed)), Arc::new(Noise3::new(0.4, seed + 1)));
    let (m1, m2) = (n1.clone(), n2.clone());
    let fur = move |Spot { s, phi, q, .. }: Spot| {
        // overlapping locks, longest on the ruff
        let a = m1.at(q);
        let row = modulo(s / 1.05 + 0.5 * modulo((phi * 3.2 + 0.5 * a).floor(), 2.0), 1.0);
        let lock = (phi * 5.0 * 1.0 + 1.3 * a).sin().abs();
        0.26 * row * (0.45 + 0.55 * lock) - 0.1 + 0.05 * (phi * 26.0 + 5.0 * a).sin() + 0.04 * m2.at(q)
    };
    // thorax, from the waist forward to the neck
    ops.push(add(
        Swept::new(
            &[vv(0.0, 2.9, 10.4), vv(0.0, 1.4, 11.2), vv(0.0, -0.4, 11.4), vv(0.0, -1.9, 10.8)],
            &[1.35, 2.15, 2.1, 1.25],
            UP,
            fur,
        ),
        0.0,
    ));
    let belly = move |Spot { t, s, phi, q, .. }: Spot| {
        // bands stretched apart by the blood, veins between them
        let n = 7.0;
        let ph = modulo(t * n, 1.0);
        let top = smoothstep(2.5, 1.7, phi.abs());
        let plate = 0.3 * ph.powi(2) * smoothstep(1.0, 0.86, ph) * top;
        let fold = 0.12 * (-((modulo(ph + 0.5, 1.0) - 0.5) / 0.1).powi(2)).exp() * (1.0 - top);
        let a = n1.at(q * 0.8);
        let vein = 0.13 * (-((a + 0.35 * (phi * 2.0 + s).sin()).abs() / 0.13).powi(2)).exp() * smoothstep(0.1, 0.25, t);
        plate - fold + vein * (1.0 - 0.6 * top) + 0.02 * n2.at(q)
    };
    ops.push(add(
        Swept::new(
            &[vv(0.0, 2.4, 10.3), vv(0.0, 4.0, 9.9), vv(0.0, 5.9, 8.2), vv(0.0, 6.6, 5.9), vv(0.0, 6.2, 4.0), vv(0.0, 5.6, 3.0)],
            &[1.0, 2.0, 2.65, 2.45, 1.35, 0.55],
            UP,
            belly,
        ),
        0.12,
    ));
    // ruff of long tufts round the neck
    for a in linspace(-2.3, 2.3, 13) {
        let d = v(a.sin(), 0.0, a.cos());
        let p = vv(0.0, -1.2, 11.0) + d * 1.5;
        ops.push(add(
            limb(&[p, p + d * 0.75 + v(0.0, -0.35, 0.0), p + d * 1.15 + v(0.0, 0.45, 0.0)], &[0.5, 0.42, cfg.pick(0.25, 0.5)], 3),
            0.12,
        ));
    }
}

fn head(cfg: &Cfg, f: &mut Field, hh: f64, tip: V3) {
    let c = v(0.0, -3.0, hh + 10.6);
    let mm = rot(24.0, 0.0, 0.0);
    let ll = |x: f64, y: f64, z: f64| c + mm * v(x, y, z);
    let ee = |x: f64, y: f64, z: f64, r: V3, qq: Option<M3>| Ellipsoid(ll(x, y, z), r, qq.map_or(mm, |qq| mm * qq));
    let mut ops = Vec::new();
    ops.push(add(ee(0.0, 0.2, 0.1, v(1.15, 1.35, 1.05), None), 0.3));
    ops.push(add(ee(0.0, -1.1, -0.2, v(0.8, 1.0, 0.72), None), 0.3));
    ops.push(add(limb(&[ll(0.0, 0.6, 0.95), ll(0.0, -0.6, 0.98), ll(0.0, -1.6, 0.4)], &[0.3, 0.34, 0.26], 5), 0.15));
    let b = ll(0.0, -1.8, -0.35);
    let m = (b + tip) / 2.0 + v(0.0, -1.15, 0.9);
    let qq = spline(&[b, m, tip], 20); // proboscis: a ringed sheath, then a bare needle
    let r: Vec<f64> = linspace(0.0, 1.0, qq.len())
        .enumerate()
        .map(|(i, t)| (0.62 - 0.36 * t).max(cfg.pick(0.31, 0.56)) + if t < 0.55 && i % 3 == 0 { 0.06 } else { 0.0 })
        .collect();
    ops.push(add(Tube::new(&qq, &r, true), 0.15));
    ops.push(add(Ring(ll(0.0, -1.95, -0.45), (m - b).unit(), 0.52, 0.24), 0.08));
    for sx in [-1.0, 1.0] {
        ops.push(add(ee(sx * 0.95, -0.35, 0.25, v(0.85, 0.95, 0.9), None), 0.05)); // compound eye
        // ear
        ops.push(add(
            limb(
                &[ll(sx * 0.6, 0.7, 0.7), ll(sx * 1.2, 1.2, 1.7), ll(sx * 1.5, 2.0, 2.5)],
                &[0.62, 0.55, cfg.pick(0.29, 0.52)],
                5,
            ),
            0.15,
        ));
        ops.push(sub(limb(&[ll(sx * 0.85, 0.65, 1.15), ll(sx * 1.2, 1.0, 1.8)], &[0.2, 0.16], 3), 0.08));
        let rt = cfg.pick(0.29, 0.53);
        // palp
        ops.push(add(
            limb(&[ll(sx * 0.6, -1.5, -0.5), ll(sx * 0.95, -2.5, -0.85), ll(sx * 0.7, -3.2, -1.6)], &[0.38, 0.36, rt], 5),
            0.08,
        ));
    }
    f.apply_ops(&ops);
    let mut ops = Vec::new();
    let q = cfg.pick(0.19, 0.4);
    for sx in [-1.0, 1.0] {
        // facets
        let o = ll(sx * 0.95, -0.35, 0.25);
        for vv in fib(if !cfg.fdm { 150 } else { 34 }) {
            if (vv[0] * sx) < 0.15 || vv[1] > 0.55 {
                continue;
            }
            let hit = o + mm * (v(0.85, 0.95, 0.9).zip(vv, |a, b| a * b));
            ops.push(add(Sphere(hit - mm * vv * q * 0.35, q), 0.03));
        }
    }
    f.apply_ops(&ops);
}

/// Insect leg: swelling femur with a row of bristles, slender shin with a spur, foot of two hooks.
fn leg(cfg: &Cfg, ops: &mut Vec<Op>, [a, k, h, e]: [V3; 4]) {
    ops.push(add(limb(&[a, a + (k - a) * 0.45 + v(0.0, 0.0, 0.25), k], &[0.72, 0.78, 0.5], 5), 0.25));
    ops.push(add(limb(&[k, (k + h) / 2.0, h], &[0.52, 0.45, 0.42], 5), 0.06));
    ops.push(add(Sphere(k, 0.56), 0.06));
    ops.push(add(limb(&[h, (h + e) / 2.0 + (h - k).unit() * 0.12, e], &[0.44, 0.4, 0.42], 5), 0.06));
    let out = (k - a).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let rt = cfg.pick(0.26, 0.5);
    ops.push(add(limb(&[h - (h - k) * 0.12, h - (h - k) * 0.02 + out * 0.75], &[0.34, rt], 2), 0.06));
    if !cfg.fdm {
        for t in [0.35, 0.6, 0.85] {
            let p = a + (k - a) * t + v(0.0, 0.0, 0.6);
            ops.push(add(limb(&[p, p + out * 0.25 + v(0.0, 0.0, 0.62)], &[0.32, 0.24], 2), 0.08));
        }
    }
    let d = (e - h).zip(v(1.0, 1.0, 0.35), |a, b| a * b).unit();
    let s = d.cross(v(0.0, 0.0, 1.0)).unit();
    for sg in [-1.0, 1.0] {
        ops.push(add(
            limb(
                &[e, e + d * 0.45 + s * sg * 0.45 + v(0.0, 0.0, 0.12), e + d * 0.75 + s * sg * 0.62 - v(0.0, 0.0, 0.55)],
                &[0.38, 0.34, rt],
                4,
            ),
            0.06,
        ));
    }
}

/// Dead stump: spreading roots, furrowed bark, a splintered crown round a sunken, ringed heart.
fn stump(hh: f64, seed: u64) -> impl Prim {
    let c = v(0.0, 1.5, hh);
    let (n1, n2) = (Noise3::new(1.3, seed + 3), Noise3::new(0.5, seed + 4));
    let fn_ = move |p: V3| {
        let (x, y, z) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let (r, a) = ((x * x + y * y).sqrt(), y.atan2(x));
        let (n, m) = (n1.at(v(p[0], p[1], p[2] * 0.6)), n2.at(v(p[0], p[1], p[2] * 0.5)));
        let flare = (-z.max(0.0) / 1.0).exp() * (0.9 + 2.0 * (2.5 * a + 0.7).cos().clamp(0.0, 1.0).powi(2));
        let fur = 0.36 * (1.0 - (7.0 * a + 0.35 * z + 1.0 * n).sin().abs()).powf(1.4);
        let crk = 0.08 * (1.0 - (1.7 * z + 2.0 * ((7.0 * a + 0.35 * z + n) / PI).floor()).sin().abs() / 0.15).clamp(0.0, 1.0);
        let side = r - 2.55 + 0.05 * z - flare + fur + crk + 0.06 * m;
        let rim = 0.75 * smoothstep(1.5, 1.9, r) * ((4.0 * a + 1.2).sin() + 0.6 * (9.0 * a).sin()).clamp(0.0, 1.2);
        let top =
            5.0 + 0.1 * y + 0.1 * n + rim + (if r < 1.6 { 0.09 * (8.5 * r).sin() } else { 0.0 }) - 0.35 * smoothstep(1.6, 0.4, r);
        smax(side, z - top, 0.1) * 0.62
    };
    Func(fn_, c - v(5.4, 5.4, 0.4), c + v(5.4, 5.4, 7.4))
}

/// The drained victim: a rat on its side, ribs showing, legs stiff, tail trailing.
fn rat(cfg: &Cfg, ops: &mut Vec<Op>, det: &mut Vec<Op>, c: V3, seed: u64) {
    let mm = rot(0.0, 0.0, 14.0);
    let ll = |x: f64, y: f64, z: f64| c + mm * v(x, y, z);
    let n1 = Noise3::new(0.6, seed + 8);
    let hide = move |Spot { t, s, phi, q, .. }: Spot| {
        let rib = 0.11 * (s * 7.5).sin() * smoothstep(0.3, 0.42, t) * smoothstep(0.78, 0.66, t) * smoothstep(2.4, 1.6, phi.abs());
        rib + 0.07 * (phi * 9.0 + 3.0 * n1.at(q) + s * 1.2).sin()
    };
    ops.push(add(
        Swept::new(
            &[ll(3.0, 0.1, 0.5), ll(1.9, 0.1, 0.75), ll(0.2, 0.15, 0.7), ll(-1.5, 0.0, 0.75), ll(-2.4, 0.0, 0.6)],
            &[0.85, 1.45, 1.15, 1.3, 0.9],
            UP,
            hide,
        ),
        0.1,
    ));
    ops.push(add(Ellipsoid(ll(-3.0, -0.15, 0.6), v(1.1, 0.86, 0.82), mm), 0.25));
    ops.push(add(limb(&[ll(-3.2, -0.15, 0.58), ll(-4.3, -0.4, 0.42)], &[0.55, 0.32], 3), 0.15));
    let rt = cfg.pick(0.3, 0.52);
    for y in [0.55, -0.75] {
        ops.push(add(Ellipsoid(ll(-2.6, y, 1.05), v(0.5, 0.3, 0.52), mm * rot(y * 40.0, 0.0, 0.0)), 0.08)); // ears
    }
    det.push(sub(Sphere(ll(-3.45, -0.55, 0.95), 0.17), 0.04));
    for (x, dx, ln) in [(-1.7, -0.7, 1.35), (-1.2, 0.1, 1.45), (1.9, 0.2, 1.7), (2.5, 0.8, 1.6)] {
        let a = ll(x, -1.0, 0.55);
        let b = ll(x + dx * 0.4, -1.0 - ln * 0.6, 0.6);
        let e = ll(x + dx, -1.0 - ln, 0.42);
        ops.push(add(limb(&[a, b, e], &[0.5, 0.36, rt], 3), 0.12));
        for s in [-0.25, 0.25] {
            ops.push(add(limb(&[e, e + mm * v(s, -0.45, 0.05)], &[rt, rt * 0.9], 2), 0.04));
        }
    }
    ops.push(add(
        limb(
            &[ll(3.4, 0.1, 0.45), ll(4.7, 0.6, 0.4), ll(5.6, 1.7, 0.4), ll(5.5, 3.0, 0.42), ll(6.3, 3.9, 0.4)],
            &[0.46, 0.4, 0.36, 0.33, rt],
            6,
        ),
        0.1,
    ));
}

fn ground(hh: f64, r_top: f64, seed: u64, pool: [f64; 2]) -> impl Prim {
    let (nz, fine) = (Noise3::new(2.6, seed + 5), Noise3::new(0.5, seed + 6));
    let fn_ = move |p: V3| {
        let n = nz.at(v(p[0], p[1], p[2] * 0.0));
        let h = 0.42 + 0.2 * n + 0.07 * fine.at(v(p[0], p[1], p[2] * 0.0));
        let q = (((p[0] - pool[0]) / 3.0).powi(2) + ((p[1] - pool[1]) / 1.7).powi(2)).sqrt() + 0.16 * n;
        let w = smoothstep(0.92, 1.12, q);
        let h = h * w + (0.36 + 0.05 * smoothstep(1.0, 0.86, q)) * (1.0 - w); // blood pooled in a hollow
        (p[2] - hh - h * ((r_top - 0.25 - (p[0] * p[0] + p[1] * p[1]).sqrt()) / 1.1).clamp(0.0, 1.0).powf(0.6)) * 0.75
    };
    Func(fn_, v(-r_top, -r_top, hh - 0.5), v(r_top, r_top, hh + 1.6))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 73;
    let diam = 25.0;
    let (rr, hh, r_top) = base_dims(diam);
    let mut f = Field::new(v(-rr + 0.1, -rr + 0.1, hh - 0.7), v(rr - 0.1, rr - 0.1, hh + 21.5), cfg.vox(0.101));
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    body(cfg, &mut ops, hh, seed);
    wings(cfg, &mut ops, hh);
    for sx in [-1.0, 1.0] {
        leg(
            cfg,
            &mut ops,
            [vv(sx * 1.1, -1.0, 10.0), vv(sx * 4.3, -3.6, 11.5), vv(sx * 3.7, -2.9, 7.6), vv(sx * 2.0, -1.4, 5.0)],
        );
        leg(cfg, &mut ops, [vv(sx * 1.3, 0.6, 9.8), vv(sx * 5.8, 0.0, 12.0), vv(sx * 4.8, 0.8, 7.4), vv(sx * 2.75, 1.4, 4.4)]);
        leg(cfg, &mut ops, [vv(sx * 1.2, 2.0, 9.6), vv(sx * 5.4, 4.4, 11.2), vv(sx * 4.4, 4.2, 6.8), vv(sx * 2.5, 3.1, 3.7)]);
    }
    f.apply_ops(&ops);
    let prey = v(0.2, -7.3, hh + 0.65);
    head(cfg, &mut f, hh, prey + v(0.3, 0.2, 1.35));
    let mut ops = Vec::new();
    ops.push(add(stump(hh, seed), 0.05));
    ops.push(add(ground(hh, r_top, seed, [-3.0, -8.2]), 0.1));
    rat(cfg, &mut ops, &mut det, prey, seed);
    for (x, y, q) in
        [(-8.6, 2.0, 0.8), (-9.4, 3.3, 0.5), (8.8, -3.6, 0.7), (6.0, 7.8, 0.75), (7.2, 7.0, 0.45), (-6.6, -5.2, 0.55)]
    {
        ops.push(add(Ellipsoid(v(x, y, hh + 0.55), v(q * 1.25, q, q * 0.85), rot(6.0, 0.0, x * 25.0)), 0.06));
    }
    let mut rng = Rng::new(seed);
    for [bx, by] in [[-6.4, 7.2], [8.6, 1.6], [-8.6, -1.8]] {
        // grass
        for _ in 0..6 {
            let p = v(bx + rng.normal(0.0, 0.45), by + rng.normal(0.0, 0.45), hh + 0.2);
            let d = v(rng.normal(0.0, 0.9), rng.normal(0.0, 0.9), rng.uniform(2.2, 3.6));
            ops.push(add(
                limb(
                    &[p, p + d * 0.55, p + d + d.zip(v(0.45, 0.45, -0.08), |a, b| a * b)],
                    &[0.46, 0.38, cfg.pick(0.24, 0.5)],
                    4,
                ),
                0.06,
            ));
        }
    }
    ops.extend(det);
    f.apply_ops(&ops);
    f.map(|_, d| d - cfg.pick(0.03, 0.085)); // grow thin edges over the minimum feature
    f.floor(hh - 0.5);
    f.map(|p, d| if p[2] < hh + 1.0 { d.max(p[0].hypot(p[1]) - (r_top - 0.2)) } else { d.max(p[0].hypot(p[1]) - (rr - 0.05)) });
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    let out = base.union(&f.to_solid()?);
    let fig_top = out.bounding_box().map_or(0.0, |b| b.max()[2]) - hh;
    figure(out, &[("fig_top", fig_top)])
}

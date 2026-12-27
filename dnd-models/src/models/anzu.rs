//! Anzû, Large, 50 mm base: the storm bird of Mesopotamian myth (Sumerian Imdugud), a giant eagle with the head of
//! a lion, which stole the Tablet of Destinies from Enlil and fled to the mountains. It stands on its crag as on the
//! copper relief from Tell al-'Ubaid (British Museum, museum number 114308): front on, wings spread, each foot clamped on the
//! haunches of a stag.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, interp, linspace, rot, v, M3, V3};
use crate::kits::limbs::{limb, FlatCone};
use crate::kits::monster::num::{arange, interp3, sign, RngExt};
use crate::kits::monster::thunderbird;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, sub, Ellipsoid, Field, Func, Prim, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const D_L: &[f64] = &[7.0, 8.6, 10.0, 11.6, 13.0, 13.2, 11.4, 8.4];
const D_S: &[f64] = &[0.0, 0.16, 0.3, 0.48, 0.64, 0.76, 0.88, 1.0];
const D_V: &[V3] = &[
    v(0.1, 0.0, -1.0),
    v(0.12, 0.0, -1.0),
    v(0.14, 0.0, -0.98),
    v(0.2, 0.0, -0.98),
    v(0.32, 0.0, -0.95),
    v(0.5, 0.0, -0.86),
    v(0.74, 0.0, -0.66),
    v(0.98, 0.0, -0.18),
];
const SLAB: f64 = 2.2;
const W_P: &[V3] = &[v(2.8, 1.6, 25.6), v(8.2, 3.4, 26.8), v(13.2, 1.4, 31.6), v(16.4, 0.6, 31.8)];
const W_S: &[f64] = &[0.0, 0.3, 0.64, 1.0];
const W_R: (&[f64], &[f64]) = (&[0.0, 0.12, 0.3, 0.42, 0.64, 0.8, 1.0], &[2.2, 1.85, 1.3, 1.45, 1.25, 1.0, 0.65]);

/// An angular block of rock: a tapering prism of uneven faces with a sloping top, ledged along its bedding.
/// sx: stretch along x.
fn block(c: &[f64; 2], top_: f64, r: f64, h: f64, lean: &[f64; 2], seed: u64, sides: usize, slope: f64, sx: f64) -> impl Prim {
    let c = *c;
    let lean = *lean;
    let mut rng = Rng::new(seed);
    let mut planes = Vec::new();
    for i in 0..sides {
        let a = 2.0 * PI * (i as f64 + rng.uniform(-0.28, 0.28)) / sides as f64;
        planes.push((v(a.cos(), a.sin(), rng.uniform(0.12, 0.4)).unit(), r * rng.uniform(0.85, 1.08)));
    }
    let a = rng.uniform(0.0, 2.0 * PI);
    let top = v(slope * a.cos(), slope * a.sin(), 1.0).unit();
    let rm = rot(lean[0], lean[1], 0.0);
    let (n1, n2) = (Arc::new(Noise3::new(2.6, seed)), Arc::new(Noise3::new(0.8, seed + 1)));
    let bed = v(rng.uniform(-0.2, 0.2), rng.uniform(-0.2, 0.2), 1.0).unit();
    let step = rng.uniform(1.7, 2.4);
    let func_ = {
        let n1 = n1.clone();
        let n2 = n2.clone();
        let planes = planes.clone();
        move |p: V3| {
            let (dx, dy, dz) = ((p[0] - c[0]) / sx, p[1] - c[1], p[2] - top_);
            let x = rm.0[0][0] * dx + rm.0[0][1] * dy + rm.0[0][2] * dz;
            let y = rm.0[1][0] * dx + rm.0[1][1] * dy + rm.0[1][2] * dz;
            let z = rm.0[2][0] * dx + rm.0[2][1] * dy + rm.0[2][2] * dz;
            let q = n1.at(p);
            let s = (x * bed[0] + y * bed[1] + z * bed[2] + 0.5 * q) / step;
            let s = s - s.floor();
            let ledge = 0.42 * s + 0.35 * (1.0 - s / 0.12).clamp(0.0, 1.0);
            let mut d = -1e9;
            for (n, off) in planes.iter().copied() {
                let vv = x * n[0] + y * n[1] + z * n[2] - off - h * 0.5 * n[2];
                d = f64::max(d, vv);
            }
            let d = (d + ledge - 0.25).max(x * top[0] + y * top[1] + (z - h) * top[2]);
            (d + 0.2 * q + 0.08 * n2.at(p)) * 0.8
        }
    };
    let e = r * 1.7 + 1.0 + h * 0.35;
    Func(func_, v(c[0] - e * sx, c[1] - e, top_ - 1.0), v(c[0] + e * sx, c[1] + e, top_ + h + r * slope + 1.5))
}

/// The ledge the stags lie on, the peak behind and the scree.
fn crag(f: &mut Field, top: f64, seed: u64) {
    let mut rng = Rng::new(seed);
    f.add(block(&[0.0, -1.0], top, 7.6, SLAB, &[0.0, 0.0], seed, 8, 0.0, 2.15), 0.0);
    for (i, (x, y, r, h, lx, ly)) in [
        (0.6, 9.6, 5.4, 7.3, -6.0, 2.0),
        (-6.4, 10.2, 4.4, 4.9, -5.0, -8.0),
        (7.4, 10.0, 4.6, 5.4, -6.0, 8.0),
        (-12.6, 8.0, 3.6, 3.6, -4.0, -10.0),
        (13.4, 7.6, 3.4, 3.2, -4.0, 10.0),
        (0.4, 15.6, 4.2, 3.6, -12.0, 0.0),
        (-8.6, 15.0, 3.0, 2.4, -10.0, -6.0),
        (9.4, 15.0, 2.8, 2.8, -10.0, 6.0),
        (0.3, -6.7, 3.3, 5.8, 0.0, 0.0),
    ]
    .into_iter()
    .enumerate()
    {
        f.add(block(&[x, y], top, r, h, &[lx, ly], seed + (7 * i) as u64 + 3, 5 + i % 3, 0.28, 1.0), 0.08);
    }
    for _ in 0..30 {
        let (a, rr) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(13.5, 21.8));
        let (x, y) = (rr * a.cos(), rr * a.sin());
        let s = rng.uniform(0.55, 1.3);
        if !(x.abs() < 7.0 && y < -8.0) {
            // keep the ground before the tablet clear
            f.add(
                block(
                    &[x, y],
                    top - 0.1,
                    s,
                    s * rng.uniform(0.7, 1.2),
                    &[rng.uniform(-14.0, 14.0), rng.uniform(-14.0, 14.0)],
                    rng.integers(0, 1000000) as u64,
                    5,
                    0.25,
                    1.0,
                ),
                0.05,
            );
        }
    }
}

/// The Tablet of Destinies: a pillow-shaped clay tablet, ruled in columns and pressed with wedges. M: across, up, out.
fn tablet(cfg: &Cfg, f: &mut Field, c: V3, m: M3) {
    let (hw, hh, ht) = (3.7, 4.7, cfg.pick(0.95, 1.05));
    let mut rng = Rng::new(77);
    let ww = |u: f64, vv: f64, w: f64| c + m * v(u, vv, w);
    let front = |u: f64, vv: f64| ht * (1.0 - 0.18 * (u / hw).powi(2) - 0.18 * (vv / hh).powi(2));
    let func_ = |p: V3| {
        let d = vec![p[0] - c[0], p[1] - c[1], p[2] - c[2]];
        let u = m.0[0][0] * d[0] + m.0[0][1] * d[1] + m.0[0][2] * d[2];
        let vv = m.0[1][0] * d[0] + m.0[1][1] * d[1] + m.0[1][2] * d[2];
        let w = m.0[2][0] * d[0] + m.0[2][1] * d[1] + m.0[2][2] * d[2];
        let side = smax(u.abs() - hw + 0.03 * vv * vv / hh, vv.abs() - hh + 0.05 * u * u / hw, 1.3);
        smax(side, w.abs() - front(u.clamp(-hw, hw), vv.clamp(-hh, hh)), 0.45) * 0.85
    };
    f.add(Func(func_, c - V3::splat(6.6), c + V3::splat(6.6)), 0.04);
    let r = cfg.pick(0.13, 0.17);
    let mut ops = [-1.12, 1.12]
        .into_iter()
        .map(|u| {
            sub(limb(&linspace(-hh + 0.7, hh - 0.7, 5).map(|vv| ww(u, vv, front(u, vv) + 0.02)).collect::<Vec<_>>(), &vec![r; 5], 2), 0.04)
        })
        .collect::<Vec<_>>();
    let rows = if cfg.fdm { 6 } else { 7 };
    for i in 0..rows + 1 {
        let vv = -hh + 0.75 + (2.0 * hh - 1.5) * i as f64 / rows as f64;
        ops.push(sub(
            limb(&linspace(-hw + 0.65, hw - 0.65, 5).map(|u| ww(u, vv, front(u, vv) + 0.04)).collect::<Vec<_>>(), &vec![r * 0.85; 5], 2),
            0.03,
        ));
    }
    if !cfg.fdm {
        let dv = (2.0 * hh - 1.5) / rows as f64;
        for i in 0..rows {
            let vv = -hh + 0.75 + dv * (i as f64 + 0.5);
            for u0 in [-2.3, 0.0, 2.3] {
                let mut u = u0 - 0.72;
                while u < u0 + 0.8 {
                    let a = rng.choice(&[-PI / 2.0, 0.0, -PI / 4.0]);
                    let on = |t: f64| (u + a.cos() * (t - 0.2), vv + a.sin() * (t - 0.2));
                    let mark = [(0.0, 0.03), (0.2, 0.08), (0.58, 0.09)].map(|(t, lift)| {
                        let (a, b) = on(t);
                        ww(a, b, front(u, vv) + lift)
                    });
                    ops.push(sub(limb(&mark, &[0.27, 0.2, 0.12], 2), 0.02));
                    u += rng.uniform(0.62, 0.78);
                }
            }
        }
    }
    f.apply_ops(&ops);
}

/// A stag brought down on the ledge, rump under the bird's foot, head up and turned to the front.
fn stag(cfg: &Cfg, f: &mut Field, sx: f64, h: f64, seed: f64) {
    let z0 = h + SLAB;
    let mut rng = Rng::new((seed) as u64);
    let pp = |x: f64, y: f64, z: f64| v(sx * x, y, z0 + z);
    let mut ops = vec![
        add(limb(&[pp(2.9, -0.6, 3.0), pp(6.4, -0.6, 3.0), pp(9.6, -1.0, 3.2), pp(12.0, -1.6, 4.0)], &[2.6, 2.45, 2.65, 2.2], 6), 0.0),
        add(Ellipsoid(pp(4.6, -0.7, 3.1), v(3.5, 2.7, 2.7), rot(0.0, -sx * 8.0, 0.0)), 1.2),
        add(Ellipsoid(pp(5.4, -2.5, 2.5), v(2.9, 1.35, 2.2), rot(0.0, sx * 24.0, 0.0)), 0.7),
        add(Ellipsoid(pp(11.0, -2.8, 3.3), v(1.7, 1.2, 2.3), rot(0.0, -sx * 20.0, 0.0)), 0.7),
        add(limb(&[pp(11.8, -1.6, 4.6), pp(13.5, -2.0, 6.6), pp(14.0, -2.8, 9.0)], &[2.3, 1.7, 1.25], 6), 0.9),
    ]; // near thigh; shoulder; neck, arched back and up
    ops.push(add(limb(&[pp(7.4, -3.4, 1.7), pp(5.4, -4.3, 1.1), pp(4.2, -4.5, 0.75)], &[1.05, 0.72, 0.62], 6), 0.35)); // shank to hock
    ops.push(add(limb(&[pp(4.2, -4.5, 0.75), pp(6.4, -5.2, 0.5), pp(8.0, -5.3, 0.45)], &[0.62, 0.5, 0.52], 6), 0.12));
    ops.push(add(limb(&[pp(11.2, -3.2, 2.0), pp(13.2, -3.8, 1.2), pp(14.3, -3.9, 0.85)], &[1.0, 0.72, 0.66], 6), 0.35)); // forearm to knee
    ops.push(add(limb(&[pp(14.3, -3.9, 0.85), pp(12.6, -4.8, 0.55), pp(11.2, -4.9, 0.45)], &[0.66, 0.5, 0.52], 6), 0.12));
    ops.push(add(
        limb(&[pp(12.6, 0.1, 2.4), pp(14.9, 0.3, 1.9), pp(16.2, -0.2, 0.5), pp(16.9, -0.8, -0.3)], &[1.1, 0.75, 0.58, 0.56], 6),
        0.35,
    ));
    for (a, b) in [(pp(8.0, -5.3, 0.45), pp(9.3, -5.1, 0.35)), (pp(11.2, -4.9, 0.45), pp(9.95, -4.6, 0.35))] {
        // cloven hooves
        let s = (b - a).unit().cross(v(0.0, 0.0, 1.0));
        for o in [-1.0, 1.0] {
            ops.push(add(limb(&[a + s * o * 0.25, b + s * o * 0.3], &[0.5, cfg.pick(0.4, 0.5)], 2), 0.08));
        }
    }
    // head: poll, cheeks, tapering muzzle, turned out and to the front
    let hc = pp(14.3, -3.4, 9.9);
    let m = v(sx * 0.62, -1.0, -0.42).unit();
    let lat = m.cross(v(0.0, 0.0, 1.0)).unit();
    let up = lat.cross(m);
    let qq = |a: f64, b: f64, c: f64| hc + m * a + lat * b + up * c;
    ops.push(add(limb(&[pp(14.0, -2.8, 9.0), hc], &[1.25, 1.3], 2), 0.4));
    ops.push(add(
        limb(&[qq(0.0, 0.0, 0.0), qq(1.3, 0.0, -0.1), qq(2.7, 0.0, -0.25), qq(3.7, 0.0, -0.3)], &[1.3, 1.08, 0.78, 0.74], 6),
        0.35,
    ));
    ops.push(add(limb(&[qq(0.3, 0.0, -0.75), qq(2.0, 0.0, -0.85), qq(3.3, 0.0, -0.75)], &[0.85, 0.62, 0.52], 3), 0.25));
    f.apply_ops(&ops);
    // coat: short strokes of hair on the barrel and haunch, a ruff of longer hair down the neck
    let lay = |f: &Field, tp: V3, flow: V3| {
        let g = thunderbird::grad(f, tp, 0.35);
        let fl = flow;
        (g, (fl - g * fl.dot(g)).unit())
    };
    let (mut cuts, mut locks) = (Vec::new(), Vec::new());
    if !cfg.fdm {
        for (i, x) in arange(2.2, 12.4, 0.62).enumerate() {
            for j in 0..14 {
                let a = (-100.0 + 24.0 * j as f64 + 12.0 * (i % 2) as f64 + rng.uniform(-5.0, 5.0)).to_radians(); // round the barrel, belly to back
                let tp = f.surface_point(pp(x, -0.9, 3.0), v(0.0, -a.cos(), a.sin()), 4.5);
                let Some(tp) = tp else {
                    continue;
                };
                if tp[2] < z0 + 0.8 {
                    continue;
                }
                let (g, d) = lay(&f, tp, v(-sx * 1.0, 0.0, -0.55));
                cuts.push(sub(limb(&[tp - d * 0.55 + g * 0.12, tp + g * 0.03, tp + d * 0.55 + g * 0.12], &[0.1, 0.17, 0.1], 2), 0.12));
            }
        }
    }
    let axis = vec![pp(12.3, -1.7, 4.8), pp(13.1, -1.9, 6.0), pp(13.7, -2.2, 7.2), pp(13.9, -2.6, 8.3)];
    for (i, o) in axis.iter().copied().enumerate() {
        for j in 0..11 {
            let a = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / 11.0;
            let rd = v(a.cos(), a.sin(), 0.1);
            let Some(p) = f.surface_point(o, rd, 3.6) else {
                continue;
            };
            let (g, d) = lay(&f, p, v(-sx * 0.45, 0.05, -1.0));
            let ln = rng.uniform(1.5, 2.1);
            locks.push(Box::new(limb(
                &[p - g * 0.3 - d * 0.3, p - g * 0.08 + d * ln * 0.5, p + d * ln - g * 0.05],
                &[0.46, 0.45, cfg.pick(0.28, 0.45)],
                3,
            )));
        }
    }
    f.apply_ops(&cuts);
    for q in &locks {
        f.add(q, 0.2);
    }
    f.add(limb(&[pp(2.0, 1.6, 3.6), pp(1.2, 2.1, 3.0)], &[0.6, 0.5], 2), 0.2);
    // face
    let mut det = vec![sub(
        limb(
            &[qq(1.5, 0.95, -0.72), qq(3.2, 0.72, -0.68), qq(4.3, 0.0, -0.66), qq(3.2, -0.72, -0.68), qq(1.5, -0.95, -0.72)],
            &vec![0.12; 5],
            4,
        ),
        0.06,
    )];
    for o in [-1.0, 1.0] {
        det.push(sub(Ellipsoid(qq(1.05, o * 0.98, 0.42), V3::splat(0.42), M3::ID), 0.12));
        det.push(add(Sphere(qq(1.05, o * 0.84, 0.4), 0.4), 0.02));
        det.push(add(limb(&[qq(0.5, o * 0.95, 0.75), qq(1.1, o * 0.95, 0.9), qq(1.7, o * 0.72, 0.62)], &[0.3, 0.3, 0.26], 3), 0.1));
        det.push(sub(Sphere(qq(4.25, o * 0.36, 0.05), 0.17), 0.05));
        // ears, out and back below the antlers
        let (b0, tip) = (qq(-0.25, o * 0.95, 0.45), qq(-0.9, o * 2.9, 0.75));
        let opn = (m * 0.7 + up * 0.35 + lat * o * 0.3).unit();
        det.push(add(FlatCone::new(b0, tip, 0.72, cfg.r_feature(0.32), cfg.pick(0.72, 1.05), opn.cross(tip - b0)).rounded(0.25), 0.15));
        if !cfg.fdm {
            det.push(sub(limb(&[b0 + (tip - b0) * 0.3 + opn * 0.5, b0 + (tip - b0) * 0.8 + opn * 0.46], &[0.3, 0.16], 2), 0.1));
        }
        // antlers: a beam curving back, out and up, with brow, trez and crown tines
        let (r0, r1) = (cfg.pick(0.55, 0.64), cfg.pick(0.36, 0.54));
        let bb = vec![qq(-0.05, o * 0.5, 1.0), qq(-0.85, o * 1.25, 2.4), qq(-1.0, o * 2.15, 4.0), qq(-0.3, o * 2.45, 5.8)];
        det.push(add(limb(&[bb[0] - up * 0.2, bb[0] + up * 0.15], &[0.78, 0.74], 2), 0.1));
        det.push(add(limb(&bb, &[r0, r0, r0 * 0.92, r1], 6), 0.08));
        for (a, d, l) in [
            (0.16, m * 1.0 + up * 0.35 + lat * o * 0.25, 1.9),
            (0.5, m * 0.9 + up * 0.6 + lat * o * 0.1, 1.9),
            (0.74, up * 0.9 - m * 0.35 + lat * o * 0.75, 1.7),
        ] {
            let q = spline(&bb, 10)[(a * 30.0) as usize];
            let d = d.unit();
            det.push(add(limb(&[q, q + d * l * 0.6, q + d * l + up * 0.45], &[r0 * 0.95, r0 * 0.85, r1], 3), 0.12));
        }
    }
    f.apply_ops(&det);
}

fn wing(cfg: &Cfg, f: &mut Field, sx: f64, h: f64, rng: &mut Rng) {
    let m = v(sx, 1.0, 1.0);
    let line = spline(W_P, 12);
    let ls = linspace(0.0, 1.0, line.len()).map(|a| interp(a, &[0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0], W_S)).collect::<Vec<_>>();
    let rad = |s: f64| interp(s, W_R.0, W_R.1);
    let frame_at = |s: f64| {
        let p = interp3(s, &ls, &line);
        let nn = (v(-0.05, -1.0, -0.12) * (1.0 - s) + v(-0.32, -0.95, 0.0) * s).unit(); // ventral face, cupped forward
        let d = interp3(s, D_S, D_V);
        let d = (d - nn * d.dot(nn)).unit();
        ((p + v(0.0, 0.0, h)).zip(m, |a, b| a * b), d.zip(m, |a, b| a * b), nn.zip(m, |a, b| a * b), interp(s, D_S, D_L))
    };
    let t = cfg.pick(0.42, 0.7);
    let fine = linspace(0.0, 1.0, 60).collect::<Vec<_>>();
    let mut ops = vec![add(
        Tube::new(
            &fine.iter().copied().map(|s| frame_at(s).0).collect::<Vec<_>>(),
            &fine.iter().copied().map(|s| rad(s)).collect::<Vec<_>>(),
            true,
        ),
        0.6,
    )];
    let ss = [linspace(0.05, 0.62, 16).collect::<Vec<_>>(), linspace(0.66, 1.0, 10).collect::<Vec<_>>()].concat();
    for (i, s) in ss.iter().copied().enumerate() {
        // tertials and secondaries, then slotted primaries
        let (p, d, nn, l) = frame_at(s);
        let prim = i >= 16;
        let side = d.cross(nn) * sx;
        ops.push(add(
            thunderbird::feather(
                cfg,
                p,
                d,
                nn + side * 0.16,
                l * (1.0 + rng.uniform(-0.03, 0.03)),
                if prim { 1.05 } else { 1.1 },
                t,
                if prim { 0.9 } else { 0.5 },
                (if prim { -0.7 } else { 0.2 }) * sx,
                0.13,
                if prim { 3.2 } else { 6.0 },
            ),
            0.03,
        ));
    }
    for face in [1.0, -1.0] {
        // coverts, three rows on each face
        for (frac, off, n, w) in [(0.52, 0.42, 22, 0.98), (0.35, 0.72, 24, 0.88), (0.2, 0.98, 26, 0.78)] {
            for j in 0..n {
                let s = 0.03 + 0.95 * (j as f64 + 0.5 * f64::from(n == 24)) / n as f64;
                let (p, d, nn, l) = frame_at(s);
                let k = interp(s, &[0.0, 0.8, 1.0], &[1.0, 1.0, 0.75]);
                let side = d.cross(nn) * sx;
                ops.push(add(
                    thunderbird::feather(
                        cfg,
                        p + nn * face * off * k - d * 0.15,
                        d - nn * face * 0.05,
                        nn * face + side * 0.14 * face,
                        l * frac * k * rng.uniform(0.94, 1.06),
                        w * (0.8 + 0.2 * k),
                        cfg.pick(0.36, 0.45),
                        0.12,
                        0.0,
                        0.09,
                        5.0,
                    ),
                    0.04,
                ));
            }
        }
        for (u, n) in [(-0.45, 16), (0.2, 17), (0.78, 16)] {
            // marginal coverts, shingled over the leading edge and laid round it
            for j in 0..n {
                let s = 0.02 + 0.95 * (j as f64 + 0.5 * f64::from(n == 17)) / n as f64;
                let (p, d, nn, _) = frame_at(s);
                let o = (nn * face * f64::sqrt(1.0 - u * u) - d * u).unit();
                ops.push(add(
                    thunderbird::feather(
                        cfg,
                        p + o * (rad(s) - 0.12),
                        d - o * d.dot(o) + o * 0.06,
                        o,
                        if u < 0.7 { 2.0 } else { 1.8 },
                        0.86 - 0.12 * s,
                        0.34,
                        -0.25,
                        0.0,
                        0.0,
                        2.6,
                    ),
                    0.05,
                ));
            }
        }
    }
    f.apply_ops(&ops);
}

/// An eagle's foot closed over the stag's haunch: every toe follows the hide out from c0. hc: a point inside the haunch.
fn foot(cfg: &Cfg, f: &mut Field, hc: V3, c0: V3, ank: V3, sx: f64, up0: V3, s: f64) {
    let (mut ops, mut toes, mut late) = (Vec::new(), Vec::new(), Vec::new());
    for (a, reach) in [(-58.0, 84.0), (-12.0, 78.0), (34.0, 80.0), (178.0, 62.0)] {
        // bearing from straight ahead, degrees down the flank
        let fwd = v(sx * f64::to_radians(a).sin(), -f64::to_radians(a).cos(), 0.0);
        let mut path = Vec::new();
        for q in linspace(0.12, 1.0, 5) {
            let b = f64::to_radians(reach) * q;
            let d = up0 * b.cos() + fwd * b.sin();
            let tp = f.surface_point(hc, d, 5.5);
            if let Some(tp) = tp {
                path.push((tp, thunderbird::grad(f, tp, 0.35)));
            }
        }
        toes.push(path.clone());
    }
    ops.push(add(limb(&[ank, (ank + c0) / 2.0 + v(0.0, 0.1, 0.0), c0 + up0 * 0.6], &[1.0, 0.9, 1.05], 6), 0.25));
    ops.push(add(Sphere(c0 + up0 * 0.55, 1.1 * s), 0.25));
    for path in &toes {
        let rs = (&vec![0.9, 0.76, 0.7, 0.62][..path.len() - 1]).iter().map(|&a| a * s).collect::<Vec<_>>();
        let qq = path[..path.len() - 1].iter().copied().zip(rs.iter().copied()).map(|((p, g), r)| p + g * r * 0.72).collect::<Vec<_>>();
        ops.push(add(limb(&qq, &rs, 6), 0.18));
        for i in [1, 2, 3] {
            if i < qq.len() {
                ops.push(add(Sphere(qq[i], rs[i] * 1.14), 0.15));
            }
        }
        let (p, g) = path[path.len() - 1];
        let d = (p - path[path.len() - 2].0).unit();
        let e = qq[qq.len() - 1];
        ops.push(add(
            limb(
                &[e + g * 0.1, e + d * 0.9 + g * 0.55, e + d * 1.9 + g * 0.4, e + d * 2.7 - g * 0.7],
                &[0.5 * s, 0.44 * s, cfg.pick(0.38, 0.52), cfg.pick(0.26, 0.5)],
                5,
            ),
            0.04,
        ));
        if !cfg.fdm {
            // scutes over the toe
            let d_ = spline(&qq, 4);
            for i in (5..d_.len() - 1).step_by(2) {
                let dd = (d_[i + 1] - d_[i - 1]).unit();
                let gg = (path[path.len() - 1].1 * interp(i as f64 / (d_.len() as f64 - 1.0), &[0.0, 1.0], &[0.0, 1.0])
                    + up0 * (1.0 - i as f64 / (d_.len() as f64 - 1.0)))
                    .unit();
                let gg = (gg - dd * gg.dot(dd)).unit();
                let lt = dd.cross(gg);
                let rr = interp(i as f64 / (d_.len() as f64 - 1.0), &linspace(0.0, 1.0, rs.len()).collect::<Vec<_>>(), &rs) * 1.04;
                late.push(sub(
                    limb(
                        &linspace(-1.1, 1.1, 5)
                            .map(|b| d_[i] + (gg * b.cos() + lt * b.sin()) * rr - dd * 0.14 * b.cos())
                            .collect::<Vec<_>>(),
                        &vec![0.13; 5],
                        2,
                    ),
                    0.08,
                ));
            }
        }
    }
    f.apply_ops(&ops);
    if !cfg.fdm {
        // scutes across shank and toes
        let mut cuts = late;
        let ax = (c0 - ank).unit();
        for t in linspace(0.1, 0.85, 6) {
            let m = ank + (c0 - ank) * t;
            cuts.push(sub(
                limb(
                    &linspace(-1.2, 1.2, 5).map(|b| m + v(b.sin() * 0.98, -b.cos() * 0.98, 0.0) - ax * 0.12 * b.cos()).collect::<Vec<_>>(),
                    &vec![0.1; 5],
                    2,
                ),
                0.05,
            ));
        }
        f.apply_ops(&cuts);
    }
}

/// A pointed lock of mane from p along d, its end carried by bend.
fn lock(cfg: &Cfg, p: V3, d: V3, bend: V3, ln: f64, r: f64) -> impl Prim {
    let (p, d, bend) = (p, d.unit(), bend);
    limb(
        &[p - d * 0.5, p + d * ln * 0.35 + bend * 0.1, p + d * ln * 0.72 + bend * 0.5, p + d * ln + bend],
        &[r, r * 1.05, r * 0.72, cfg.pick(0.34, 0.54)],
        3,
    )
}

/// The roaring lion's head, after the mane is on.
fn head(cfg: &Cfg, f: &mut Field, hc: V3, hm: M3, s: f64, _rng: &mut Rng) {
    let l = |x: f64, y: f64, z: f64| hc + hm * v(x, y, z) * s;
    let e = |q: V3, rad: V3, rr: Option<M3>| Ellipsoid(l(q[0], q[1], q[2]), rad * s, rr.map_or(hm, |rr| hm * rr));
    let tt = |pts: &[V3], rs: &[f64], n: usize| {
        limb(
            &pts.iter().copied().map(|q| l(q[0], q[1], q[2])).collect::<Vec<_>>(),
            &rs.iter().copied().map(|r| r * s).collect::<Vec<_>>(),
            n,
        )
    };
    let k = s;
    let piv = v(0.0, -0.15, -0.55);
    let rj = rot(36.0, 0.0, 0.0);
    let jj = |x: f64, y: f64, z: f64| piv + rj * (v(x, y, z) - piv);
    let mut ops = vec![
        add(e(v(0.0, 0.2, 0.15), v(1.4, 1.4, 1.25), None), 0.3 * k),
        add(e(v(0.0, -0.7, 0.55), v(1.0, 0.7, 0.6), None), 0.35 * k),
        add(tt(&[v(0.0, -0.8, 0.45), v(0.0, -1.6, 0.2), v(0.0, -2.25, 0.02)], &[0.72, 0.62, 0.52], 4), 0.3 * k),
    ]; // broad nose bridge
    for x in [-1.0, 1.0] {
        ops.push(add(e(v(x * 0.9, -0.55, -0.32), v(0.55, 0.95, 0.55), None), 0.5 * k));
        ops.push(add(e(v(x * 0.46, -2.0, -0.32), v(0.56, 0.6, 0.42), None), 0.18 * k));
    }
    ops.push(sub(e(v(0.0, -1.75, -1.12), v(0.68, 1.35, 0.5), Some(rot(17.0, 0.0, 0.0))), 0.12 * k));
    ops.push(add(
        Ellipsoid(l(jj(0.0, -1.15, -0.95)[0], jj(0.0, -1.15, -0.95)[1], jj(0.0, -1.15, -0.95)[2]), v(0.78, 1.15, 0.36) * s, hm * rj),
        0.25 * k,
    ));
    ops.push(add(
        Ellipsoid(l(jj(0.0, -1.95, -0.98)[0], jj(0.0, -1.95, -0.98)[1], jj(0.0, -1.95, -0.98)[2]), v(0.5, 0.42, 0.42) * s, hm * rj),
        0.18 * k,
    ));
    ops.push(sub(
        Ellipsoid(l(jj(0.0, -1.25, -0.52)[0], jj(0.0, -1.25, -0.52)[1], jj(0.0, -1.25, -0.52)[2]), v(0.5, 1.1, 0.26) * s, hm * rj),
        0.1 * k,
    ));
    ops.push(add(tt(&[jj(0.0, -0.4, -0.62), jj(0.0, -1.2, -0.62), jj(0.0, -1.75, -0.5)], &[0.36, 0.34, 0.27], 4), 0.05 * k)); // tongue
    ops.push(add(e(v(0.0, -2.5, 0.06), v(0.5, 0.2, 0.2), None), 0.08 * k));
    ops.push(add(e(v(0.0, -2.52, -0.12), v(0.24, 0.18, 0.2), None), 0.08 * k));
    ops.push(sub(tt(&[v(0.0, -2.62, -0.2), v(0.0, -2.52, -0.55)], &[0.055, 0.055], 2), 0.04 * k));
    for x in [-1.0, 1.0] {
        ops.push(sub(e(v(x * 0.27, -2.7, 0.0), v(0.14, 0.13, 0.08), None), 0.03 * k));
        ops.push(sub(e(v(x * 0.72, -1.5, 0.3), v(0.42, 0.5, 0.3), Some(rot(0.0, -x * 22.0, 0.0))), 0.12 * k));
        ops.push(add(Sphere(l(x * 0.68, -1.12, 0.28), 0.34 * s), 0.02 * k));
        ops.push(add(tt(&[v(x * 0.24, -1.62, 0.52), v(x * 0.62, -1.36, 0.76), v(x * 1.02, -0.9, 0.86)], &[0.2, 0.26, 0.2], 4), 0.22 * k)); // brow, angled in
        ops.push(add(tt(&[v(x * 0.4, -1.6, 0.06), v(x * 0.74, -1.36, -0.06), v(x * 1.04, -0.98, 0.16)], &[0.12, 0.13, 0.12], 4), 0.06 * k)); // lower lid
        ops.push(add(
            tt(
                &[v(x * 0.62, -2.28, -0.42), v(x * 0.86, -1.7, -0.52), v(x * 0.92, -1.05, -0.75), v(x * 0.82, -0.75, -1.2)],
                &[0.15, 0.17, 0.17, 0.15],
                4,
            ),
            0.07 * k,
        )); // lip
        ops.push(add(
            tt(&[jj(x * 0.6, -0.9, -0.68), jj(x * 0.52, -1.55, -0.66), jj(x * 0.3, -2.1, -0.68)], &[0.15, 0.15, 0.14], 4),
            0.07 * k,
        ));
        ops.push(add(
            tt(&[v(x * 0.4, -2.12, -0.55), v(x * 0.4, -2.2, -0.95), v(x * 0.36, -2.1, -1.3)], &[0.18, 0.16, cfg.pick(0.11, 0.2)], 4),
            0.04 * k,
        )); // canines
        ops.push(add(
            tt(
                &[jj(x * 0.36, -1.98, -0.72), jj(x * 0.37, -2.08, -0.38), jj(x * 0.35, -2.02, -0.05)],
                &[0.18, 0.15, cfg.pick(0.11, 0.2)],
                4,
            ),
            0.04 * k,
        ));
        if !cfg.fdm {
            for j in 0..2 {
                // soft folds of the snarl either side of the bridge
                ops.push(sub(
                    tt(
                        &[
                            v(x * 0.2, -1.8 - 0.26 * j as f64, 0.68 - 0.1 * j as f64),
                            v(x * 0.52, -1.72 - 0.26 * j as f64, 0.4 - 0.12 * j as f64),
                        ],
                        &[0.09, 0.09],
                        2,
                    ),
                    0.3 * k,
                ));
            }
            for j in 0..3 {
                // cheek teeth
                ops.push(add(
                    tt(&[v(x * 0.55, -1.75 + 0.32 * j as f64, -0.58), v(x * 0.55, -1.75 + 0.32 * j as f64, -0.88)], &[0.15, 0.09], 2),
                    0.03 * k,
                ));
            }
        }
    }
    for j in 0..4 {
        // incisors
        ops.push(add(Sphere(l((j as f64 - 1.5) * 0.15, -2.28, -0.64), 0.13 * s), 0.03 * k));
        ops.push(add(
            Sphere(
                l(
                    jj((j as f64 - 1.5) * 0.13, -2.12, -0.55)[0],
                    jj((j as f64 - 1.5) * 0.13, -2.12, -0.55)[1],
                    jj((j as f64 - 1.5) * 0.13, -2.12, -0.55)[2],
                ),
                0.12 * s,
            ),
            0.03 * k,
        ));
    }
    f.apply_ops(&ops);
    let mut det = Vec::new();
    for x in [-1.0, 1.0] {
        det.push(sub(Sphere(l(x * 0.71, -1.49, 0.27), 0.095 * s), 0.02 * k));
        for j in 0..11 {
            // short locks framing the face
            let a = (-84.0 + 17.0 * j as f64).to_radians();
            det.push(add(
                lock(
                    cfg,
                    l(x * 1.34 * a.cos(), -0.3 + 0.25 * 0.0f64.max(a.sin()), 0.02 + 1.26 * a.sin()),
                    hm * v(x * 0.9 * a.cos(), 0.55, 0.8 * a.sin() - 0.1),
                    hm * v(0.0, 0.9, -0.4),
                    2.6,
                    0.58,
                ),
                0.1,
            ));
        }
        let (b0, tip) = (l(x * 1.0, 0.15, 0.9), l(x * 1.78, 0.35, 1.6)); // round ears
        let op = hm * v(x * 0.35, -0.9, 0.2).unit();
        let t = cfg.pick(1.0, 1.25);
        det.push(add(FlatCone::new(b0, tip, 1.3, 0.95, t, op.cross(tip - b0)).rounded(0.35), 0.25));
        det.push(sub(Ellipsoid(tip - (tip - b0) * 0.15 + op * (t * 0.5 + 0.12), v(0.66, 0.66, 0.5), basis(op, tip - b0)), 0.15));
    }
    for j in 0..5 {
        // beard
        det.push(add(
            lock(
                cfg,
                l(
                    jj(-0.5 + 0.25 * j as f64, -1.1 + 0.12 * (j as f64 - 2.0).abs(), -1.2)[0],
                    jj(-0.5 + 0.25 * j as f64, -1.1 + 0.12 * (j as f64 - 2.0).abs(), -1.2)[1],
                    jj(-0.5 + 0.25 * j as f64, -1.1 + 0.12 * (j as f64 - 2.0).abs(), -1.2)[2],
                ),
                hm * v(0.15 * (j as f64 - 2.0), 0.1, -1.0),
                v(0.0, 0.7, -0.2),
                2.5 - 0.25 * (j as f64 - 2.0).abs(),
                0.66,
            ),
            0.18,
        ));
    }
    f.apply_ops(&det);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1919;
    let dd = DIAM;
    let (r, h, r_top) = base_dims(dd);
    let mut rng = Rng::new(seed);
    let pt = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let mut f = Field::new(v(-25.0, -23.2, h - 0.6), v(25.0, 23.2, h + 39.5), cfg.vox(0.155));
    crag(&mut f, h, seed);
    let out_ = v(0.0, -0.83, 0.56).unit(); // the tablet leans back on the block in front
    let upv = out_.cross(v(1.0, 0.0, 0.0)).unit();
    let upv = if upv[2] > 0.0 { upv } else { -upv };
    let acr = upv.cross(out_);
    let roll = (-7.0f64).to_radians();
    tablet(cfg, &mut f, pt(0.2, -11.3, 3.75), M3([acr * roll.cos() + upv * roll.sin(), upv * roll.cos() - acr * roll.sin(), out_]));
    for sx in [-1.0, 1.0] {
        stag(cfg, &mut f, sx, h, seed as f64 + sx);
    }
    // ---- body, also alone in b, where feather roots are found
    let (tail, chest) = (pt(0.0, 4.4, 16.4), pt(0.0, -0.4, 24.2));
    let ax = (chest - tail).unit();
    let bm = M3([v(1.0, 0.0, 0.0), ax.cross(v(1.0, 0.0, 0.0)), ax]);
    let hc = pt(0.2, -3.9, 31.4);
    let neck = vec![pt(0.0, 0.4, 25.4), pt(0.0, -0.8, 28.2), hc + v(0.0, 1.6, -0.4)];
    let mut b = Field::new(v(-18.5, -12.0, h + 8.0), v(18.5, 12.0, h + 39.0), cfg.vox(0.3));
    let mut ops = vec![
        add(Ellipsoid((tail + chest) / 2.0, v(4.0, 3.9, 6.6), bm), 0.0),
        add(Ellipsoid(chest + v(0.0, -0.7, -0.9), v(4.3, 3.7, 4.4), bm), 1.6),
        add(Ellipsoid(tail + v(0.0, 0.2, 0.0), v(2.5, 1.9, 3.0), bm), 1.2),
        add(limb(&neck, &[3.5, 3.2, 2.9], 6), 1.4),
    ];
    let mut legs = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.push(add(limb(&[pt(sx * 1.4, -2.4, 23.4), pt(sx * 2.8, -0.8, 25.2), pt(sx * 4.2, 1.6, 26.0)], &[2.2, 2.1, 1.8], 6), 1.0)); // pectoral
        let (hp, kn, an) = (pt(sx * 2.5, 1.8, 18.4), pt(sx * 4.0, -1.7, 15.6), pt(sx * 4.5, 0.6, 12.0));
        legs.push((sx, hp, kn, an));
        ops.push(add(limb(&[hp, (hp + kn) / 2.0, kn], &[2.8, 2.6, 1.95], 6), 0.9));
        ops.push(add(limb(&[kn, (kn + an) / 2.0, an], &[1.95, 1.45, 1.0], 6), 0.5));
    }
    let mut arm = Vec::new();
    for sx in [-1.0, 1.0] {
        arm.push(spline(W_P, 12).iter().copied().map(|q| q.zip(v(sx, 1.0, 1.0), |a, b| a * b) + v(0.0, 0.0, h)).collect::<Vec<_>>());
        let rs: Vec<f64> = (0..37).map(|i| interp(interp(i as f64, &[0.0, 12.0, 24.0, 36.0], W_S), W_R.0, W_R.1)).collect();
        ops.push(add(Tube::new(arm.last().unwrap(), &rs, true), 0.6));
    }
    b.apply_ops(&ops);
    f.apply_ops(&ops);
    for (sx, _, _, an) in &legs {
        let hc_ = v(sx * 4.4, -0.7, h + SLAB + 3.2);
        let up0 = v(0.0, 0.0, 1.0);
        foot(cfg, &mut f, hc_, v(sx * 4.4, -0.7, h + SLAB + 6.2), *an, *sx, up0, 1.12);
    }
    for sx in [-1.0, 1.0] {
        wing(cfg, &mut f, sx, h, &mut rng);
    }
    // ---- tail, fanned down the rock behind
    let root = tail + v(0.0, 0.9, -0.8);
    let down = v(0.0, 0.62, -0.78).unit();
    let tn = v(0.0, 0.78, 0.62).unit();
    let lat = v(1.0, 0.0, 0.0);
    for j in [-5.0, 5.0, -4.0, 4.0, -3.0, 3.0, -2.0, 2.0, -1.0, 1.0, 0.0] {
        let a = f64::to_radians(9.5 * j);
        f.add(
            thunderbird::feather(
                cfg,
                root + lat * 0.28 * j - tn * 0.09 * j.abs(),
                down * a.cos() + lat * a.sin(),
                tn + lat * 0.12 * sign(j),
                12.6 - 0.12 * j.abs(),
                1.2,
                cfg.pick(0.42, 0.7),
                1.0,
                0.0,
                0.13,
                7.0,
            ),
            0.03,
        );
    }
    for face in [1.0, -1.0] {
        for (r_, l) in [(0.5, 6.2), (0.85, 4.0)] {
            for j in linspace(-4.0, 4.0, 8) {
                let a = (9.0 * j).to_radians();
                f.add(
                    thunderbird::feather(
                        cfg,
                        root + lat * 0.3 * j + tn * face * (r_ - 0.05 * j.abs()),
                        down * a.cos() + lat * a.sin(),
                        tn * face,
                        l,
                        0.95,
                        cfg.pick(0.36, 0.45),
                        0.0,
                        0.0,
                        0.09,
                        4.0,
                    ),
                    0.05,
                );
            }
        }
    }
    // ---- contour feathers, laid along the form
    let mut shingle = |a0: V3,
                       a1: V3,
                       rad: f64,
                       flow: V3,
                       pitch: f64,
                       l: f64,
                       w: f64,
                       lift: f64,
                       k: f64,
                       skip: &dyn Fn(V3) -> bool,
                       t_max: f64,
                       f: &mut Field,
                       rng: &mut Rng| {
        let (a0, a1) = (a0, a1);
        let aa = (a1 - a0).unit();
        let u = aa.cross(if aa[2].abs() < 0.9 { v(0.31, 0.2, 0.93) } else { v(1.0, 0.0, 0.0) }).unit();
        let vv = aa.cross(u);
        let n = 2usize.max(((a1 - a0).len() / pitch) as usize);
        for i in 0..n + 1 {
            let o = a0 + (a1 - a0) * i as f64 / n as f64;
            let m = 6usize.max((2.0 * PI * rad / (w * 1.55)) as usize);
            for j in 0..m {
                let t = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64 + rng.uniform(-0.12, 0.12)) / m as f64;
                let tp = b.surface_point(o, u * t.cos() + vv * t.sin(), t_max);
                let Some(tp) = tp else {
                    continue;
                };
                if skip(tp) {
                    continue;
                }
                let g = thunderbird::grad(&mut b, tp, 0.35);
                let fl = flow - g * flow.dot(g);
                if fl.len() < 0.2 {
                    continue;
                }
                f.add(
                    thunderbird::feather(
                        cfg,
                        tp - g * 0.18,
                        fl.unit() + g * 0.07,
                        g,
                        l * rng.uniform(0.9, 1.12),
                        w,
                        0.3,
                        lift,
                        0.0,
                        0.0,
                        2.8,
                    ),
                    k,
                );
            }
        }
    };
    let near_wing = |q: V3| q[0].abs() > 4.9;
    shingle(tail, chest + ax * 1.0, 4.0, -ax, 1.15, 2.4, 0.84, 0.16, 0.05, &near_wing, 6.5, &mut f, &mut rng);
    shingle(chest + ax, chest + ax * 2.6, 3.6, v(0.0, -0.1, -1.0), 0.9, 2.6, 0.74, 0.25, 0.05, &near_wing, 6.5, &mut f, &mut rng);
    for (sx, hp, kn, an) in legs {
        shingle(
            hp,
            kn,
            2.6,
            (kn - hp).unit() + (an - kn).unit() * 0.7,
            1.15,
            2.3,
            0.74,
            0.16,
            0.05,
            &|q: V3| q[0] * sx < 1.2,
            6.5,
            &mut f,
            &mut rng,
        );
        shingle(kn, kn + (an - kn) * 0.75, 1.6, (an - kn).unit(), 0.85, 2.1, 0.62, 0.3, 0.05, &|_| false, 6.5, &mut f, &mut rng);
    }
    // ---- mane: rings of locks from the nape forward, so the front ones lie on top
    let s = 1.95;
    let hm = rot(3.0, 0.0, -12.0);
    let (a0_, a1_) = (hc + hm * v(0.0, 0.5, 0.0), pt(0.0, 0.6, 26.6));
    let mass = vec![
        add(Ellipsoid(hc + hm * v(0.0, 1.9, -0.1), v(4.0, 3.0, 4.0), hm), 1.2),
        add(Ellipsoid(pt(0.0, -1.4, 27.0), v(4.2, 3.3, 3.8), M3::ID), 1.4),
    ];
    b.apply_ops(&mass);
    f.apply_ops(&mass);
    let mut locks = Vec::new();
    for (i, z) in linspace(23.4, 29.6, 6).enumerate() {
        // down the throat and breast, the upper rows on top
        for x in linspace(-3.7, 3.7, 10).map(|a| a + (if i % 2 != 0 { 0.2 } else { -0.2 })) {
            let p0 = b.surface_point(pt(0.55 * x, 0.0, z), v(0.2 * x, -1.0, 0.0), 7.0);
            if let Some(p0) = p0 {
                locks.push(Box::new(lock(
                    cfg,
                    p0 + v(0.0, 0.3, 0.0),
                    v(0.12 * x, -0.25, -1.0),
                    v(rng.uniform(-0.45, 0.45), 0.35, -0.2),
                    rng.uniform(2.9, 3.8),
                    0.66,
                )));
            }
        }
    }
    let rings = 7;
    for i in (0..rings).rev() {
        let q = i as f64 / (rings as f64 - 1.0);
        let o = a0_ + (a1_ - a0_) * q;
        let axm = (hm * v(0.0, 1.0, 0.0) * (1.0 - q) + v(0.0, 0.35, -0.95) * q).unit();
        let uu = v(1.0, 0.0, 0.0).cross(axm).unit();
        let vv = axm.cross(uu);
        let n = 23 + i % 2;
        for j in 0..n {
            let a = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / n as f64 + rng.uniform(-0.08, 0.08);
            let rd = uu * a.cos() + vv * a.sin();
            let p0 = b.surface_point(o, rd, 5.6);
            let Some(p0) = p0 else {
                continue;
            };
            if rd[1] < -0.4 && i > 1 {
                continue;
            }
            let low = 0.0f64.max(-rd[2]);
            let d = axm * (0.45 + 0.35 * q - 0.3 * low) + rd * (0.85 - 0.5 * q) + v(0.0, 0.0, -0.1 - 0.7 * low - 0.3 * q);
            locks.push(Box::new(lock(
                cfg,
                p0 - rd * 0.6,
                d,
                hm * v(rng.uniform(-0.5, 0.5), 1.3, -1.7),
                (3.9 + 0.6 * q + 0.8 * low) * rng.uniform(0.8, 1.2),
                0.76 * rng.uniform(0.85, 1.15),
            )));
        }
    }
    for q in &locks {
        f.add(q, 0.1);
    }
    head(cfg, &mut f, hc, hm, s, &mut rng);
    if cfg.fdm {
        // round the knife edges a 0.4 mm nozzle cannot draw, and thicken everything
        f.map(|_, d| d.clamp(-1.0, 1.0));
        f.blur(0.9);
        f.map(|_, d| d - 0.13);
    }
    f.map(|p, d| d.max(h - 0.5 - p[2]));
    f.map(|p, d| {
        let rim = (p[0] * p[0] + p[1] * p[1]).sqrt() - (if p[2] < h + 6.0 { r_top - 0.3 } else { r - 0.2 });
        d.max(rim)
    });
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let head_top = hc[2] + 1.4 * s - h; // -> info
    let base = textured_base(dd, Style::Rocky, seed, cfg)?;
    let mut out = base;
    for q in &f.to_solid()?.decompose() {
        // scree stands on the plate by itself; anything else loose is a sliver
        if q.bounding_box().is_some_and(|b| b.min()[2] < h - 0.05) {
            out = out.union(q);
        }
    }
    let solid = out;
    Ok(Built { pieces: vec![("", solid)], info: vec![("head_top", head_top)] })
}

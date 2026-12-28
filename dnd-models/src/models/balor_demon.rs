//! Balor, Huge in the SRD, on the 50 mm Large base like the other Huge figures (#1102): the demon general of the
//! Abyss striding over a field of split basalt, wings thrown up, a blade of forked lightning raised in the right fist
//! and a whip of fire trailing from the left across the ground in front.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, V3, interp, linspace, rot, v};
use crate::kits::arthro::spike;
use crate::kits::common::tube_chunks;
use crate::kits::fiend;
use crate::kits::monster::kobold::catmull;
use crate::kits::monster::membrane::bezier;
use crate::kits::parts::{self, Panel, membrane, polyline};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Op, Prim, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// A tongue of fire: swells above the root, then draws out into an S-curved point.
fn flame(cfg: &Cfg, ops: &mut Vec<Op>, p: V3, d: V3, ll: f64, r: f64, curl: V3, k: f64) {
    let (d, c) = (d.unit(), curl);
    let c = c - d * c.dot(d);
    let c = if c.len() > 1e-06 { c.unit() } else { c };
    let pts = vec![
        p - d * 0.4,
        p + d * 0.25 * ll + c * 0.1 * ll,
        p + d * 0.55 * ll + c * 0.12 * ll,
        p + d * 0.8 * ll - c * 0.02 * ll,
        p + d * ll - c * 0.16 * ll,
    ];
    fiend::path(ops, &pts, &[0.8 * r, r, 0.8 * r, 0.52 * r, cfg.pick(0.34, 0.54)], k, 7);
}

/// Split the skin into irregular plates with sunken seams: distance between the two nearest cell centers.
fn crust(cfg: &Cfg, f: &mut Field, seed: u64, mask: impl Fn(V3) -> f64 + Sync) {
    let (cell, width, depth) = (2.5, cfg.pick(0.4, 0.46), cfg.pick(0.34, 0.28));
    let pts = f.near_surface(1.2);
    let lo = pts.iter().copied().reduce(V3::min).expect("skin") - V3::splat(cell);
    let hi = pts.iter().copied().reduce(V3::max).expect("skin") + V3::splat(cell);
    let n = [0, 1, 2].map(|k| ((hi[k] - lo[k]) / cell).ceil() as usize);
    let mut rng = Rng::new(seed);
    let mut centers = Vec::new();
    for i in 0..n[0] * n[1] * n[2] {
        let at = v((i / (n[1] * n[2])) as f64, (i / n[2] % n[1]) as f64, (i % n[2]) as f64);
        centers.push(lo + (at + V3(std::array::from_fn(|_| rng.uniform(-0.45, 0.45)))) * cell);
    }
    let two = |p: V3| {
        let c = [0, 1, 2].map(|k| ((p[k] - lo[k]) / cell).round() as i64);
        let near = |k: usize| (c[k] - 2).max(0) as usize..((c[k] + 3).max(0) as usize).min(n[k]);
        let (mut a, mut b) = (f64::INFINITY, f64::INFINITY);
        for (i, j, k) in near(0).flat_map(|i| near(1).flat_map(move |j| near(2).map(move |k| (i, j, k)))) {
            let l = (centers[(i * n[1] + j) * n[2] + k] - p).len();
            (a, b) = (a.min(l), b.min(l.max(a)));
        }
        (a, b)
    };
    let nz = Noise3::new(1.6, seed);
    f.ripple(1.2, |p| {
        let warp = V3([0.0, 1.0, 2.0].map(|i| 0.35 * nz.at(v(p[0] + 31.0 * i, p[1], p[2]))));
        let (a, b) = two(p + warp);
        let seam = (-((b - a) / width).powi(2)).exp();
        let dome = 0.1 * (1.0 - a / (0.7 * cell)).clamp(0.0, 1.0);
        mask(p) * (depth * seam - dome) - 0.04 * nz.at(p * 1.9)
    });
}

/// Upper arm and forearm with separate deltoid, biceps, triceps and forearm bellies.
fn limb_arm(ops: &mut Vec<Op>, sh: V3, el: V3, wr: V3, sg: f64) {
    ops.push(add(Cone(sh, el, 2.0, 1.55), 0.5));
    ops.push(add(Cone(el, wr, 1.6, 1.15), 0.5));
    let (ax, fa) = ((el - sh).unit(), (wr - el).unit());
    let bend = (fa - ax * fa.dot(ax)).unit(); // side toward which the elbow closes
    fiend::muscle(ops, sh - ax * 1.6 + v(sg * 0.5, 0.0, 0.5), sh + (el - sh) * 0.55, 2.75, 2.7, 0.5, 1.12, v(0.0, -1.0, 0.0));
    fiend::muscle(
        ops,
        sh + (el - sh) * 0.25 + bend * 0.85,
        sh + (el - sh) * 0.95 + bend * 0.75,
        1.6,
        1.6,
        0.4,
        1.12,
        v(0.0, -1.0, 0.0),
    );
    fiend::muscle(
        ops,
        sh + (el - sh) * 0.15 - bend * 0.9,
        sh + (el - sh) * 0.9 - bend * 0.8,
        1.7,
        1.6,
        0.4,
        1.12,
        v(0.0, -1.0, 0.0),
    );
    let side = ax.cross(bend);
    for s2 in [-1.0, 1.0] {
        fiend::muscle(
            ops,
            el - fa * 0.4 + side * s2 * 0.8,
            el + (wr - el) * 0.62 + side * s2 * 0.55,
            1.35,
            1.45,
            0.4,
            1.12,
            v(0.0, -1.0, 0.0),
        );
    }
}

/// Clawed fist closed round a grip along ax; returns the grip centre. fw: along the forearm.
fn fist(ops: &mut Vec<Op>, wr: V3, fw: V3, ax: V3, rh: f64) -> V3 {
    let ax = ax.unit();
    let fw = (fw - ax * fw.dot(ax)).unit();
    let q = ax.cross(fw);
    let g = wr + fw * (rh + 2.1);
    ops.push(add(Ellipsoid(g - fw * (rh + 0.65), v(2.45, 1.35, 1.75), M3([ax, fw, q])), 0.45));
    let rr = rh + 0.52;
    for i in 0..4 {
        let o = ax * (i as f64 - 1.5) * 1.22;
        // squared at the knuckles
        let pts = linspace(PI * 0.72, -PI * 0.62, 8)
            .map(|t| g + o + (fw * t.cos() + q * t.sin()) * rr / t.cos().abs().max(t.sin().abs()).powf(0.55))
            .collect::<Vec<_>>();
        fiend::path(ops, &pts, &[0.74, 0.82, 0.66, 0.76, 0.62, 0.7, 0.6, 0.45], 0.07, 3);
    }
    let th =
        vec![g - fw * rr * 0.9 - q * 0.9 + ax * 2.0, g - q * rr * 1.1 + ax * 2.6, g - q * rr * 0.75 + fw * rr * 0.7 + ax * 2.3];
    fiend::path(ops, &th, &[0.85, 0.75, 0.5], 0.12, 4);
    g
}

fn hoof(ops: &mut Vec<Op>, ft: V3, sg: f64) {
    for s2 in [-1.0, 1.0] {
        // two toes, splayed, flat-soled
        let yaw = rot(0.0, 0.0, s2 * 9.0 + sg * 14.0);
        let c = ft + yaw * v(s2 * 1.12, -0.8, 0.0);
        let rr = yaw;
        let toe = move |p: V3| {
            let (dx, dy, z) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
            let (x, y) = (dx * rr.0[0][0] + dy * rr.0[0][1], dx * rr.0[1][0] + dy * rr.0[1][1]);
            let t = (z / 2.6).clamp(0.0, 1.0);
            let e = ((x / (1.1 - 0.12 * t)).powi(2) + ((y - 0.75 * t) / (2.3 - 0.9 * t)).powi(2)).sqrt();
            let ring = 0.07 * (2.0 * PI * z / 0.75).cos();
            smax((e - 1.0) * 0.85 + ring * 0.6, (z - 2.6).max(-0.8 - z), 0.25) * 0.85
        };
        ops.push(add(Func(toe, c - V3::splat(2.9), c + V3::splat(3.1)), 0.12));
    }
}

/// Where the body bends, and the top of the base.
struct Joints {
    h: f64,
    pelvis: V3,
    chest: V3,
    neck: V3,
    head: V3,
    sh: Pair<V3>,
}

/// Torso from pelvis to neck: ribcage, pectorals, lats, trapezius and a banded belly.
fn body(ops: &mut Vec<Op>, jt: &Joints) {
    let (ch, pv, nk, hd) = (jt.chest, jt.pelvis, jt.neck, jt.head);
    let rt = rot(16.0, 0.0, 0.0); // hunched forward
    let add_ = |ops: &mut Vec<Op>, c: V3, r: V3, k: f64, rr: M3| ops.push(add(Ellipsoid(c, r, rr), k));
    add_(ops, ch, v(6.3, 4.5, 6.0), 0.0, rt);
    ops.push(add(Cone(ch + v(0.0, 0.6, -3.0), pv, 4.7, 4.1), 1.2));
    add_(ops, pv, v(4.9, 3.6, 3.3), 1.0, rt);
    ops.push(add(Cone(nk, hd, 3.0, 2.3), 0.9));
    for sg in [-1.0, 1.0] {
        add_(ops, ch + v(sg * 2.9, -3.3, 1.9), v(3.35, 1.9, 2.5), 0.35, rot(20.0, 0.0, sg * 22.0)); // pectorals
        add_(ops, ch + v(sg * 4.6, 1.2, -0.6), v(2.0, 3.1, 5.6), 1.1, rot(12.0, sg * 12.0, 0.0)); // lats
        ops.push(add(Cone(nk + v(sg * 1.2, 1.2, 1.4), jt.sh[sg] + v(-sg * 0.8, 0.4, 1.3), 2.3, 1.9), 0.9));
        for i in 0..3 {
            // belly blocks
            add_(
                ops,
                pv + v(sg * 1.35, -3.75 - 0.12 * i as f64, 0.9 + 2.0 * i as f64),
                v(1.42, 0.95, 1.05),
                0.22,
                rot(8.0, 0.0, sg * 12.0),
            );
        }
        add_(ops, ch + v(sg * 2.5, 3.7, 2.0), v(2.4, 1.7, 3.5), 0.6, rt); // shoulder blades
    }
}

/// Roaring horned head at C facing a.
fn head(cfg: &Cfg, ops: &mut Vec<Op>, cc: V3, a: V3, up: V3, s: f64) {
    let uu = (up - a * up.dot(a)).unit();
    let ss = uu.cross(-a); // its left
    let rr = M3([ss, a, uu]);
    let qq = |x: f64, y: f64, z: f64| cc + (ss * x + a * y + uu * z) * s;
    let ee = |c: V3, r: V3, mm: M3| Ellipsoid(c, r * s, mm);
    let tip = cfg.pick(0.33, 0.52);
    ops.push(add(ee(qq(0.0, 0.0, 0.6), v(2.6, 2.9, 2.6), rr), 0.6));
    ops.push(add(ee(qq(0.0, 2.7, 0.15), v(1.75, 2.35, 1.2), rr * rot(-10.0, 0.0, 0.0)), 0.6)); // muzzle
    let jt = rr * rot(-34.0, 0.0, 0.0);
    let kk = |x: f64, y: f64, z: f64| qq(0.0, 0.5, -1.0) + jt * v(x, y, z) * s;
    ops.push(add(ee(kk(0.0, 1.9, -0.75), v(1.75, 2.6, 0.95), jt), 0.5)); // dropped jaw
    ops.push(add(ee(kk(0.0, 3.9, -1.0), v(0.95, 0.7, 0.9), jt), 0.4));
    ops.push(sub(ee(qq(0.0, 3.1, -1.35), v(1.3, 2.9, 0.95), rr * rot(-19.0, 0.0, 0.0)), 0.2)); // mouth
    fiend::path(
        ops,
        &[kk(0.0, 0.4, 0.0), kk(0.0, 1.9, 0.35), kk(0.15, 3.2, 0.5), kk(0.35, 4.3, 1.1)],
        &[0.8 * s, 0.75 * s, 0.6 * s, tip],
        0.2,
        5,
    );
    for sg in [-1.0, 1.0] {
        ops.push(add(ee(qq(sg * 1.75, 0.9, -0.75), v(0.95, 1.5, 1.2), rr), 0.5)); // cheek
        for (y, x, ln) in [(4.35, 0.6, 1.0), (3.7, 1.15, 1.75), (2.75, 1.38, 0.95), (1.95, 1.45, 0.85)] {
            // upper teeth
            for c in spike(qq(sg * x, y, -0.45), -uu + a * 0.1, (ln + 0.3) * s, cfg.pick(0.42, 0.55), tip, -a * 0.15) {
                ops.push(add(c, 0.1));
            }
        }
        for (y, x, ln) in [(4.0, 0.5, 0.7), (3.4, 1.05, 2.1), (2.4, 1.3, 0.8), (1.6, 1.4, 0.7)] {
            // lower teeth and tusk
            for c in
                spike(kk(sg * x, y, -0.35), jt * v(sg * 0.12, 0.1, 1.0), (ln + 0.3) * s, cfg.pick(0.44, 0.56), tip, V3::default())
            {
                ops.push(add(c, 0.1));
            }
        }
        ops.push(add(Cone(qq(sg * 0.45, 3.1, 1.15), qq(sg * 2.35, 1.5, 2.15), 0.62 * s, 0.85 * s), 0.3)); // scowling brow
        ops.push(sub(ee(qq(sg * 1.35, 2.35, 1.0), v(0.95, 0.75, 0.5), rr * rot(0.0, -sg * 24.0, sg * -28.0)), 0.12));
        ops.push(add(ee(qq(sg * 1.3, 1.95, 0.98), v(0.6, 0.5, 0.34), rr * rot(0.0, -sg * 24.0, sg * -28.0)), 0.0)); // eye
        ops.push(sub(Sphere(qq(sg * 0.55, 4.7, 0.62), 0.3 * s), 0.12)); // nostril
        ops.push(add(Cone(qq(sg * 0.7, 4.1, 0.55), qq(sg * 1.5, 2.6, -0.05), 0.5 * s, 0.45 * s), 0.2)); // snarl fold
        for (y, z, ln) in [(0.6, -1.3, 2.3), (-0.5, -0.5, 2.7), (-1.0, 0.7, 2.4)] {
            // cheek spines
            for c in spike(qq(sg * 2.1, y, z), ss * sg - a * 0.9 - uu * 0.25, ln * s, 0.68 * s, tip, uu * 0.3) {
                ops.push(add(c, 0.25));
            }
        }
        let hh = catmull(
            &[
                qq(sg * 1.7, -0.6, 2.0),
                qq(sg * 3.9, -0.9, 3.3),
                qq(sg * 6.2, -0.1, 4.9),
                qq(sg * 6.7, 1.3, 7.2),
                qq(sg * 5.4, 2.4, 9.3),
            ],
            10,
        );
        let t = linspace(0.0, 1.0, hh.len()).collect::<Vec<_>>();
        let r = t
            .iter()
            .copied()
            .map(|tt| {
                interp(tt, &[0.0, 0.4, 1.0], &[1.3 * s, 1.1 * s, cfg.pick(0.38, 0.55)])
                    + (if tt < 0.8 { 0.13 * (tt * 2.0 * PI * 12.0).sin() } else { 0.0 })
            })
            .collect::<Vec<_>>();
        for c in tube_chunks(&hh, &r, 8, true) {
            ops.push(add(c, 0.3));
        }
    }
    ops.push(add(ee(qq(0.0, 4.5, 0.65), v(0.6, 0.5, 0.4), rr), 0.25)); // nose
    for [y, z] in [[1.5, 3.0], [3.0, 1.55]] {
        // brow boss and snout ridge
        for c in spike(qq(0.0, y, z - 0.3), uu + a * 0.2, 1.3 * s, 0.6 * s, tip, -a * 0.3) {
            ops.push(add(c, 0.25));
        }
    }
    for z in [-1.0_f64, 0.0, 1.0] {
        // chin beard of spines
        for c in spike(
            kk(z * 0.65, 3.6 - z.abs() * 0.5, -1.4),
            jt * v(z * 0.2, 0.25, -1.0),
            (2.0 - 0.5 * z.abs()) * s,
            0.5 * s,
            tip,
            -a * 0.3,
        ) {
            ops.push(add(c, 0.2));
        }
    }
}

/// Raised bat wing: arm, three bowed fingers, thumb claw and four membrane panels.
fn wing(cfg: &Cfg, ops: &mut Vec<Op>, jt: &Joints, sg: f64) {
    let mm = |x: f64, y: f64, z: f64| v(sg * x, y, jt.h + z);
    let t = cfg.pick(0.82, 1.12);
    let (root, el, wr) = (mm(2.8, 4.0, 32.5), mm(8.6, 10.2, 38.0), mm(11.0, 11.8, 49.0));
    let tips = vec![mm(20.4, 9.4, 53.5), mm(20.8, 9.8, 39.0), mm(16.2, 15.6, 27.0)];
    let mids = vec![mm(16.0, 10.0, 55.0), mm(18.4, 12.0, 48.5), mm(15.4, 16.6, 39.5)];
    ops.push(add(Cone(root, el, 1.9, 1.3), 0.5));
    ops.push(add(Cone(el, wr, 1.3, 1.0), 0.3));
    ops.push(add(Sphere(el, 1.5), 0.3));
    ops.push(add(Sphere(wr, 1.25), 0.3));
    fiend::muscle(ops, root, el, 1.7, 1.9, 0.5, 0.95, v(0.0, -1.0, 0.0));
    fiend::muscle(ops, el, el + (wr - el) * 0.7, 1.3, 1.5, 0.4, 1.12, v(0.0, -1.0, 0.0));
    let ff = mids.iter().copied().zip(tips.iter().copied()).map(|(m, q)| bezier(wr, m, q)).collect::<Vec<_>>();
    let hint = v(sg * 0.3, 1.0, 0.0);
    for (aa, bb) in ff.windows(2).map(|w| (&w[0], &w[1])) {
        ops.extend(membrane(aa, bb, Panel { t: t, nu: 12, nv: 8, scallop: 0.17, sag: 1.1, hint: hint, ..Panel::default() }));
    }
    // membrane between the last finger and the arm, reaching down to the hip
    ops.extend(membrane(
        &ff[2],
        polyline(&[wr, el, root + v(sg * 0.6, 0.6, -1.0), mm(3.2, 5.2, 24.0)]),
        Panel { t: t, nu: 16, nv: 12, scallop: 0.13, sag: 1.4, hint: hint, ..Panel::default() },
    ));
    for (fn_, q) in ff.iter().zip(tips) {
        let u = linspace(0.0, 1.0, 15).collect::<Vec<_>>();
        let r = u
            .iter()
            .copied()
            .map(|tt| interp(tt, &[0.0, 1.0], &[0.95, cfg.pick(0.48, 0.62)]) + 0.22 * (-((tt - 0.42) / 0.05).powi(2)).exp())
            .collect::<Vec<_>>();
        for c in tube_chunks(&u.iter().copied().map(|x| fn_(x)).collect::<Vec<_>>(), &r, 7, true) {
            ops.push(add(c, 0.25));
        }
        for c in spike(q, (fn_(1.0) - fn_(0.9)).unit(), 1.6, 0.55, cfg.pick(0.34, 0.54), V3::default()) {
            ops.push(add(c, 0.15));
        }
    }
    for c in spike(wr, v(sg * -0.35, -0.75, 0.8), 4.2, 0.95, cfg.pick(0.36, 0.54), v(sg * 0.2, -0.4, -0.2)) {
        ops.push(add(c, 0.3));
    }
}

/// Forked-lightning sword: g is the grip centre, ax points to the tip, wide spans the blade's flat.
fn lightning_blade(cfg: &Cfg, ops: &mut Vec<Op>, g: V3, ax: V3, wide: V3) {
    let u = (wide - ax * wide.dot(ax)).unit();
    let vv = ax.cross(u);
    let (z0, ll) = (3.8, 17.0);
    let kz = [0.0, 3.0, 5.0, 8.0, 10.0, 12.8, 14.4, 17.0]; // kinks along the blade
    let kx = [0.0, 1.3, -1.25, 1.1, -1.05, 0.8, -0.6, 0.1];
    let lo = cfg.pick(0.36, 0.56);
    let cfg = *cfg;
    let blade = move |p: V3| {
        let (dx, dy, dz) = (p[0] - g[0], p[1] - g[1], p[2] - g[2]);
        let [x, y, z] = [u, vv, ax].map(|q| dx * q[0] + dy * q[1] + dz * q[2]);
        let z = z - z0;
        let w = interp(z, &[0.0, 13.0, ll], &[1.9, 1.25, lo]);
        let e = ((x - interp(z, &kz, &kx)).abs() - w) * 0.8;
        let th = (cfg.pick(0.7, 0.85) + 0.36 * e).max(lo); // thickest along the middle, bevelled to the edges
        smax(smax(y.abs() - th, e, 0.12), (z - ll).max(-0.5 - z), 0.15) * 0.85
    };
    ops.push(add(Func(blade, g.min(g + ax * 22.0) - V3::splat(3.2), g.max(g + ax * 22.0) + V3::splat(3.2)), 0.1));
    for i in 1..6 {
        // a barb of lightning off each kink
        let sd = 1.0_f64.copysign(kx[i]);
        let p = g + ax * (z0 + kz[i]) + u * (kx[i] + sd * 0.9);
        let t = p + u * sd * (2.5 - 0.22 * i as f64) + ax * (2.6 - 0.2 * i as f64);
        for q in [0.0, 0.5] {
            // two cones side by side: a flat, straight fork
            ops.push(add(Cone(p + ax * (q - 0.5), t, 0.62, lo), 0.08));
        }
    }
    ops.push(add(Cone(g - ax * 3.4, g + ax * 3.2, cfg.r_haft(0.72), cfg.r_haft(0.72)), 0.1));
    for sd in [-1.0, 1.0] {
        // crossguard of two hooked spines
        fiend::path(
            ops,
            &[g + ax * 3.4, g + ax * 3.5 + u * sd * 2.0, g + ax * 4.5 + u * sd * 3.6, g + ax * 6.1 + u * sd * 4.0],
            &[1.1, 0.95, 0.7, lo],
            0.2,
            5,
        );
    }
    ops.push(add(Sphere(g - ax * 3.9, 1.15), 0.2));
    for c in spike(g - ax * 4.4, -ax, 1.8, 0.7, lo, V3::default()) {
        ops.push(add(c, 0.15));
    }
}

/// Split basalt: Voronoi plates at slightly different heights and tilts, with deep cracks between them.
fn basalt(hh: f64, r_top: f64, seed: u64) -> impl Prim {
    let mut rng = Rng::new(seed);
    let mut g = Vec::new();
    for i in 0..64 {
        g.push([-27.0 + 7.0 * (i / 8) as f64 + rng.uniform(-2.7, 2.7), -27.0 + 7.0 * (i % 8) as f64 + rng.uniform(-2.7, 2.7)]);
    }
    let hs = rng.uniforms(0.75, 1.75, g.len());
    let tl: Vec<[f64; 2]> = g.iter().map(|_| [rng.uniform(-0.07, 0.07), rng.uniform(-0.07, 0.07)]).collect();
    let n = Noise3::new(1.7, seed);
    let top = move |x: f64, y: f64| {
        let [wx, wy] = [0.0, 9.0].map(|c| 0.45 * n.at(v(x, y, c)));
        let (mut near, mut a, mut b) = (0, f64::INFINITY, f64::INFINITY);
        for (i, q) in g.iter().enumerate() {
            let l = (x + wx - q[0]).hypot(y + wy - q[1]);
            if l < a {
                (near, a, b) = (i, l, a);
            } else {
                b = b.min(l);
            }
        }
        let tilt = (x - g[near][0]) * tl[near][0] + (y - g[near][1]) * tl[near][1];
        let top = hs[near] + tilt + 0.12 * n.at(v(x * 2.0, y * 2.0, 0.0));
        let top = top * ((b - a - 0.35) / 0.75).clamp(0.0, 1.0).sqrt() + 0.05;
        top * ((r_top - 0.7 - x.hypot(y)) / 0.9).clamp(0.0, 1.0).sqrt()
    };
    Func(move |p: V3| (p[2] - hh - top(p[0], p[1])) * 0.7, v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 2.6))
}

/// Fallen fluted column drum along R's local z, broken at the far end.
fn column(ops: &mut Vec<Op>, c: V3, rr: M3, r: f64, ll: f64) {
    let n = Noise3::new(1.8, 5);
    let fn_ = move |p: V3| {
        let (dx, dy, dz) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let [x, y, z] = [0, 1, 2].map(|i| dx * rr.0[i][0] + dy * rr.0[i][1] + dz * rr.0[i][2]);
        let (q, t) = ((x * x + y * y).sqrt(), y.atan2(x));
        let flute = if z > -ll + 1.3 { 0.32 * (t * 6.0).sin().abs().powf(0.7) } else { 0.0 };
        let end = (-ll - z).max(z - ll + 1.1 * n.at(v(x, y, z * 0.0)) + 0.25 * x);
        smax(q - r - 0.3 + flute, end, 0.2) * 0.8
    };
    ops.push(add(Func(fn_, c - V3::splat(ll + 2.0), c + V3::splat(ll + 2.0)), 0.15));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1102;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(50.0);
    let mut rng = Rng::new(seed);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let jt = Joints {
        h: hh,
        pelvis: vv(0.2, 2.6, 20.0),
        chest: vv(0.0, 0.4, 28.6),
        neck: vv(-0.2, -1.6, 33.6),
        head: vv(-0.8, -5.6, 36.2),
        sh: Pair([vv(-8.0, 0.6, 33.0), vv(8.0, 0.2, 31.6)]),
    };
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.8), v(r_top, r_top, hh + 60.0), cfg.vox(cfg.pick(0.18, 0.18)));
    // body and limbs, then the cracked hide over them
    let mut ops = Vec::new();
    body(&mut ops, &jt);
    let el = Pair([vv(-14.6, 1.2, 31.6), vv(13.4, 1.6, 25.2)]);
    let wr = Pair([vv(-15.4, -3.6, 37.2), vv(14.4, -4.6, 21.4)]);
    for sg in [-1.0, 1.0] {
        limb_arm(&mut ops, jt.sh[sg], el[sg], wr[sg], sg);
    }
    let hock = Pair([vv(-8.6, 7.0, 8.0), vv(8.4, -0.6, 10.2)]);
    let feet = Pair([vv(-8.6, 4.6, 1.3), vv(8.4, -5.0, 4.2)]);
    fiend::goat_leg(&mut ops, vv(-3.6, 2.6, 19.0), vv(-8.4, -1.6, 13.6), hock[-1.0], feet[-1.0], -1.0);
    fiend::goat_leg(&mut ops, vv(3.8, 2.0, 19.0), vv(8.2, -5.4, 15.6), hock[1.0], feet[1.0], 1.0);
    let tail = fiend::path(
        &mut ops,
        &[
            vv(0.0, 4.6, 19.5),
            vv(0.4, 9.4, 15.6),
            vv(1.6, 13.4, 9.4),
            vv(6.6, 16.8, 4.0),
            vv(13.0, 14.6, 2.6),
            vv(17.6, 8.4, 3.0),
            vv(18.6, 3.0, 5.6),
        ],
        &[2.7, 2.2, 1.8, 1.45, 1.15, 0.9, 0.65],
        0.6,
        9,
    );
    f.apply_ops(&ops);
    let belly = jt.chest + v(0.0, -5.0, -2.5);
    let mask = |p: V3| {
        // quieter over the muscles of the chest and belly
        let q = (p - belly).zip(v(5.5, 3.0, 8.0), |a, b| a / b);
        1.0 - 0.72 * (-q.dot(q)).exp()
    };
    crust(cfg, &mut f, seed, mask);
    let mut ops = Vec::new();
    // tail spines and barb
    for i in (6..tail.len() - 4).step_by(5) {
        let d = (tail[i + 1] - tail[i - 1]).unit();
        let up = (v(0.0, 0.5, 1.0) - d * d.dot(v(0.0, 0.5, 1.0))).unit();
        let w = 1.0 - i as f64 / tail.len() as f64;
        for c in spike(
            tail[i] + up * (0.5 + 1.6 * w),
            up + d * 0.7,
            1.5 + 1.7 * w,
            0.55 + 0.45 * w,
            cfg.pick(0.35, 0.54),
            V3::default(),
        ) {
            ops.push(add(c, 0.3));
        }
    }
    flame(cfg, &mut ops, tail[tail.len() - 1], v(0.0, -0.35, 1.0), 6.0, 1.35, v(0.0, 1.0, 0.0), 0.3);
    flame(cfg, &mut ops, tail[tail.len() - 1], v(-0.55, -0.5, 1.0), 4.0, 0.95, v(0.0, -1.0, 0.0), 0.3);
    // spurs at the elbows and hocks
    for sg in [-1.0, 1.0] {
        let (ax, fa) = ((el[sg] - jt.sh[sg]).unit(), (wr[sg] - el[sg]).unit());
        let back = (ax - fa).unit();
        for (q, d, ln) in [(el[sg] + back * 0.7, back, 3.8), (hock[sg] + v(0.0, 0.7, 0.3), v(0.0, 0.75, 0.7), 3.4)] {
            for c in spike(q, d, ln, 1.1, cfg.pick(0.36, 0.54), v(0.0, 0.0, 0.3)) {
                ops.push(add(c, 0.4));
            }
        }
    }
    // head, wings, fists
    let aim = v(-0.14, -0.97, 0.16).unit();
    head(cfg, &mut ops, jt.head, aim, v(0.0, 0.0, 1.0), 1.24);
    for sg in [-1.0, 1.0] {
        wing(cfg, &mut ops, &jt, sg);
        hoof(&mut ops, feet[sg], sg);
    }
    let ax = v(-0.03, 0.05, 1.0).unit();
    let g = fist(&mut ops, wr[-1.0], wr[-1.0] - el[-1.0], ax, 0.72);
    lightning_blade(cfg, &mut ops, g, ax, v(1.0, -0.25, 0.0));
    let wa = v(0.2, -0.9, 0.42).unit();
    let gw = fist(&mut ops, wr[1.0], wr[1.0] - el[1.0], wa, 0.72);
    // whip of fire: out of the fist, over and down, then snaking across the ground in front
    ops.push(add(Cone(gw - wa * 3.6, gw + wa * 3.0, cfg.r_haft(0.72), cfg.r_haft(0.72)), 0.1));
    ops.push(add(Sphere(gw - wa * 3.8, 1.05), 0.2));
    let wp = vec![
        gw + wa * 2.4,
        gw + wa * 4.4,
        vv(15.9, -12.5, 20.4),
        vv(15.8, -14.5, 16.8),
        vv(15.4, -15.3, 11.0),
        vv(13.6, -16.4, 5.4),
        vv(9.0, -18.6, 2.3),
        vv(2.0, -17.6, 2.0),
        vv(-4.0, -14.4, 2.0),
        vv(-10.4, -15.6, 2.2),
        vv(-15.4, -13.4, 2.8),
        vv(-17.0, -8.6, 5.2),
        vv(-14.8, -6.0, 8.6),
    ];
    let ww = fiend::path(&mut ops, &wp, &[0.95, 1.0, 1.0, 1.0, 1.0, 1.05, 1.0, 0.95, 0.9, 0.85, 0.8, 0.7, 0.5], 0.2, 8);
    for i in (6..ww.len() - 3).step_by(4) {
        let d = (ww[i + 1] - ww[i - 1]).unit();
        let out = -v(ww[i][0], ww[i][1], 0.0) / 45.0
            + v(0.0, 0.0, 1.0)
            + d * rng.uniform(0.2, 0.9)
            + V3(std::array::from_fn(|_| rng.uniform(-0.45, 0.45)));
        flame(cfg, &mut ops, ww[i], out, rng.uniform(2.6, 4.4), rng.uniform(0.75, 0.95), d * rng.choice(&[-1.0, 1.0]), 0.35);
    }
    // mane of fire from the crown down the spine, and off the shoulders
    let cc = jt.head;
    for (row, [y, z, ln, w]) in
        [[0.2, 2.9, 5.4, 1.2], [2.2, 2.6, 7.0, 2.6], [4.2, 1.6, 7.8, 3.6], [6.4, -0.2, 7.4, 4.2]].into_iter().enumerate()
    {
        for x in linspace(-1.0, 1.0, 3 + row.min(2)) {
            let p = cc + v(x * w * 0.75, y + 0.4 * x.abs(), z - 0.9 * x.abs());
            flame(
                cfg,
                &mut ops,
                p,
                v(0.38 * x, 0.55 + 0.12 * row as f64, 1.0 - 0.1 * row as f64),
                ln * rng.uniform(0.8, 1.1),
                1.2,
                v(rng.uniform(-1.0, 1.0), 0.6, 0.0),
                0.5,
            );
        }
    }
    for (z, y, ln) in [(29.5, 5.6, 5.4), (26.0, 5.6, 4.8), (22.8, 5.6, 4.0)] {
        for x in [-1.0, 1.0] {
            flame(
                cfg,
                &mut ops,
                vv(x * 1.0, y - 0.6, z),
                v(0.25 * x, 1.0, 0.95),
                ln * rng.uniform(0.85, 1.1),
                1.05,
                v(x, 0.0, 0.5),
                0.4,
            );
        }
    }
    for sg in [-1.0, 1.0] {
        for (x, y, ln) in [(0.0, 0.0, 4.6), (1.5, -0.9, 3.4), (1.3, 1.3, 3.8)] {
            flame(
                cfg,
                &mut ops,
                jt.sh[sg] + v(sg * x, y, 2.2 - 0.35 * x),
                v(sg * 0.5, 0.25, 1.0),
                ln,
                1.0,
                v(0.0, 1.0, 0.0),
                0.4,
            );
        }
    }
    // ground: basalt, column under the left hoof, skull, flames at the hooves
    ops.push(add(basalt(hh, r_top, seed), 0.0));
    column(&mut ops, vv(9.6, -3.8, 1.8), rot(0.0, 0.0, 24.0) * rot(0.0, 90.0, 0.0), 2.6, 6.6);
    ops.extend(parts::small_skull(cfg, vv(-7.6, -7.6, 2.6), -18.0, -12.0, 0.0, 0.95, false, None));
    for (x, y, ln) in
        [(-12.2, 3.0, 4.6), (-11.8, 6.6, 5.6), (-5.4, 7.6, 4.8), (-13.6, 9.8, 3.6), (-4.6, 3.6, 3.4), (1.0, 7.6, 3.6)]
    {
        flame(
            cfg,
            &mut ops,
            vv(x, y, 1.2),
            v(rng.uniform(-0.2, 0.2), 0.2, 1.0),
            ln,
            1.15,
            v(rng.uniform(-1.0, 1.0), 1.0, 0.0),
            0.5,
        );
    }
    f.apply_ops(&ops);
    f.floor(hh - 0.6);
    f.within(r_top - 0.2);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let head_top = jt.head[2] + 3.2 * 1.24 - hh; // crown of the skull under the fire
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    let all = base.union(&f.to_solid()?);
    // only sub-millimeter crumbs cut off by the rim may be dropped
    if !cfg.draft && all.decompose().iter().filter(|q| q.volume() > 0.5).count() > 1 {
        return Err("detached piece".into());
    }
    figure(largest(all), &[("head_top", head_top)])
}

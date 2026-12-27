//! Polar Bear (#1089), Large, 50 mm base: a polar bear waiting at a seal's breathing hole, one forepaw cocked to strike,
//! its nose almost in the water, and the seal surfacing behind it at the other hole. Base: a sheet of sea ice with
//! wind-cut snow, cracks, paw prints and a pressure ridge of slabs.
use crate::bases::base_dims;
use crate::geom::{linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::fur::{catmull, frame_at, fur_pass, limb_regions, spline_regions, Capsule, LockFur};
use crate::kits::place::{finish, frame, Local};
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 50.0;
const H: f64 = 3.6; // height of the base
const ICE: f64 = 1.7; // top of the ice sheet
const WATER: f64 = 0.6; // and of the open water
const HOLES: [(f64, f64, f64); 2] = [(-0.6, -18.2, 3.7), (14.3, 11.6, 3.9)]; // breathing holes: the bear's and the seal's

/// A point with z above the base top.
fn above(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, H + z)
}

/// (half width, half height) along the body.
fn profile(u: f64) -> (f64, f64) {
    const K: [(f64, f64, f64); 12] = [(0.0, 1.35, 1.1), (0.05, 1.6, 1.4), (0.1, 2.0, 1.85), (0.15, 2.7, 2.4), (0.2, 2.95, 2.75), (0.27, 3.1, 3.2), (0.36, 4.0, 4.3),
        (0.46, 5.0, 5.2), (0.65, 5.4, 5.3), (0.82, 5.6, 5.3), (0.94, 4.4, 4.0), (1.0, 2.2, 2.0)];
    let i = K.iter().rposition(|k| k.0 <= u).unwrap_or(0).min(K.len() - 2);
    let (a, b) = (K[i], K[i + 1]);
    let t = ((u - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
    (a.1 + (b.1 - a.1) * t, a.2 + (b.2 - a.2) * t)
}

/// The bear: body, legs, coat, paws and head. Returns the height of the rump above the base top.
fn bear(cfg: &Cfg, f: &mut Field, seed: u64) -> f64 {
    let (rh, rf) = (|r| cfg.r_haft(r), |r| cfg.r_feature(r));
    let ctrl = [above(-0.7, -17.4, 7.0), above(-0.6, -15.9, 8.2), above(-0.5, -13.9, 9.8), above(-0.3, -11.2, 11.7), above(-0.1, -7.6, 13.0), above(0.0, -2.6, 13.3), above(0.0, 3.0, 13.8),
        above(0.0, 7.6, 13.9), above(0.0, 10.8, 12.9), above(0.0, 12.8, 10.6)];
    let (pts, u) = catmull(&ctrl, 300);
    let last = pts.len() - 1;
    let tang: Vec<V3> = (0..=last).map(|i| if i == 0 { pts[1] - pts[0] } else if i == last { pts[i] - pts[i - 1] } else { (pts[i + 1] - pts[i - 1]) / 2.0 }).collect();
    let n = last as f64;
    let mut ops: Vec<Op> = Vec::new();
    for i in (0..pts.len()).step_by(2) {
        let (w, hh) = profile(u[i]);
        ops.push(add(Ellipsoid(pts[i], v(w, tang[i].len() * 1.8 + 0.4, hh), frame_at(tang[i])), 0.8));
    }
    ops.push(add(Ellipsoid(above(0.0, -5.8, 9.6), v(3.5, 4.4, 2.8), M3::ID), 1.4)); // brisket, belly, stub tail
    ops.push(add(Ellipsoid(above(0.0, 3.0, 9.6), v(4.0, 5.6, 2.4), M3::ID), 1.4));
    ops.push(add(Ellipsoid(pts[last] + v(0.0, 1.3, 0.2), v(1.0, 1.1, 1.2), M3::ID), 0.5));
    let ih = (0.13 * n) as usize;
    let rot_head = frame_at(tang[ih]);
    let [hx, hy, hz] = rot_head.0;
    ops.push(add(Ellipsoid(pts[ih] + hz * 0.9 + hy * 1.1, v(2.0, 2.2, 1.4), rot_head), 0.9)); // low, flat crown
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(pts[ih] + hx * sx * 1.7 - hz * 0.6 + hy * 1.1, v(1.2, 1.7, 1.4), rot_head), 0.8));
    }
    let im = (0.045 * n) as usize;
    ops.push(add(Ellipsoid(pts[im] + hz * 0.35, v(1.15, 2.6, 0.95), rot_head), 0.6)); // straight bridge of the nose
    let mut paws: Vec<(V3, M3, bool, bool)> = Vec::new();
    let mut segs: Vec<Capsule> = Vec::new();
    let g = ICE;
    for (y, front) in [(-6.2, true), (8.6, false)] {
        for sx in [-1.0, 1.0] {
            let raised = front && sx < 0.0;
            let (pw, rp) = if front {
                let sh = above(sx * 3.4, y, 11.0);
                let el = if raised { above(-7.0, y - 1.8, 8.8) } else { above(4.5, y + 1.0, g + 5.4) };
                let pw = if raised { above(-7.3, y - 7.2, 11.4) } else { above(4.6, y - 2.4, g + 1.5) };
                ops.push(add(Ellipsoid(sh + v(sx * 0.3, 0.0, 0.0), v(3.5, 3.5, 4.0), M3::ID), 1.4));
                ops.push(add(Sphere(el + v(sx * 0.2, 0.7, 0.1), 2.2), 0.5));
                ops.push(add(Cone(sh, el, 3.1, 2.6), 1.2));
                ops.push(add(Cone(el, pw, 2.7, 2.2), 0.6));
                ops.push(add(Ellipsoid(el + (pw - el) * 0.3 + v(sx * 0.2, -0.2, 0.0), v(2.4, 2.4, 2.5), M3::ID), 0.8));
                let rp = if raised { rot(28.0, 0.0, 0.0) } else { M3::ID };
                ops.push(add(Ellipsoid(pw + rp * v(0.0, -1.0, -0.2), v(2.75, 3.0, 1.35), rp), 0.5)); // paddle of a paw
                segs.extend([(sh, el, 3.1), (el, pw, 2.5)]);
                (pw, rp)
            } else {
                let sh = above(sx * 3.6, y, 11.4);
                let (kn, heel, pw) = (above(sx * 4.7, y - 1.9, g + 6.0), above(sx * 4.8, y + 2.1, g + 2.2), above(sx * 4.9, y - 0.8, g + 1.35));
                ops.push(add(Ellipsoid(sh + v(sx * 0.3, 0.5, 0.0), v(3.7, 4.3, 4.6), M3::ID), 1.4));
                ops.push(add(Cone(sh, kn, 3.7, 2.9), 1.2));
                ops.push(add(Cone(kn, heel, 2.8, 1.9), 0.6));
                ops.push(add(Sphere(heel + v(0.0, 0.3, -0.2), 1.7), 0.4));
                ops.push(add(Ellipsoid(above(sx * 4.85, y + 0.8, g + 0.95), v(2.4, 3.5, 1.15), M3::ID), 0.5));
                ops.push(add(Ellipsoid(pw + v(0.0, -1.1, -0.25), v(2.6, 1.9, 1.1), M3::ID), 0.4));
                segs.extend([(sh, kn, 3.5), (kn, heel, 2.4)]);
                (pw, M3::ID)
            };
            paws.push((pw, rp, front, raised));
        }
    }
    f.apply_ops(&ops);
    f.map(|_, d| d.clamp(-3.0, 3.0));
    f.blur(0.36 / f.h); // the discs of the sweep leave steps on the bend of the rump
    // coat: close on the head, long and dense on the neck, belly and backs of the legs
    let mut reg = spline_regions(cfg, &pts, &u, profile, &[(0.0, 0.1, 0.32, 0.55, 0.04), (0.1, 0.21, 0.5, 0.95, 0.09), (0.21, 0.36, 1.05, 2.3, 0.2), (0.36, 0.55, 1.3, 2.5, 0.19)], seed, 3, 0.45);
    reg.extend(spline_regions(cfg, &pts, &u, profile, &[(0.55, 0.72, 1.3, 2.5, 0.19), (0.72, 0.93, 1.1, 2.1, 0.19)], seed + 9, 3, 0.0)); // locks lie along the falling line of the rump
    reg.push(LockFur::fitted(cfg, &[(above(0.0, 13.4, 11.4), above(0.0, 13.9, 8.4), 3.6)], v(0.0, 0.25, -1.0).unit(), 1.1, 2.2, 0.19, seed + 40)); // hanging down over the rump
    reg.extend(limb_regions(cfg, &segs, seed + 50, 1.1, 2.2, 0.2));
    let feet: Vec<Capsule> = paws.iter().map(|&(p, r, _, _)| (p + r * v(0.0, 0.6, 1.6), p + r * v(0.0, -2.2, 0.0), 2.0)).collect();
    reg.extend(limb_regions(cfg, &feet, seed + 70, 0.5, 0.9, 0.08));
    let default = LockFur::fitted(cfg, &[], v(0.0, 0.8, -0.55), 1.2, 2.2, 0.19, seed + 90);
    fur_pass(f, &reg, &default, &[(pts[0], pts[im], 1.0)], 1.3);
    // toes, claws and pads
    for &(p, r, front, raised) in &paws {
        for k in 0..5 {
            let a = f64::from(-40 + 20 * k).to_radians();
            let tip = if front { -3.45 } else { -2.55 };
            let t = p + r * v(a.sin() * 2.2, tip * a.cos() * 0.94, -0.35);
            f.apply_ops(&[add(Sphere(t, 0.82), 0.3)]);
            let d = r * v(a.sin() * 0.8, -a.cos(), 0.0);
            let c = t + d * 0.55 + r * v(0.0, 0.0, 0.2);
            let m = c + d * 0.75;
            f.apply_ops(&[add(Cone(c, m, rh(0.42), rh(0.36)), 0.08)]);
            f.apply_ops(&[add(Cone(m, m + d * 0.45 + r * v(0.0, 0.0, -0.55), rh(0.36), rf(0.2)), 0.04)]);
            if k < 4 {
                // grooves between the toes
                let b = f64::from(-30 + 20 * k).to_radians();
                let q = p + r * v(b.sin() * 2.3, tip * b.cos(), 0.35);
                let line: Vec<V3> = linspace(0.0, 1.0, 5).filter_map(|t| f.surface_point(q + r * v(-b.sin() * 0.9 * t, 1.5 * t, -0.6), r * v(0.0, 0.0, 1.0), 3.0)).collect();
                if line.len() > 1 {
                    let radii: Vec<f64> = linspace(0.3, 0.12, line.len()).collect();
                    f.apply_ops(&[sub(Tube::new(&line, &radii, false), 0.15)]);
                }
            }
        }
        if raised {
            f.apply_ops(&[add(Ellipsoid(p + r * v(0.0, -0.6, -1.4), v(1.7, 1.0, 0.45), r), 0.15)]);
            for k in 0..5 {
                let a = f64::from(-40 + 20 * k).to_radians();
                f.apply_ops(&[add(Sphere(p + r * v(a.sin() * 2.0, -2.95 * a.cos(), -1.05), 0.52), 0.1)]);
            }
        }
    }
    // head
    for sx in [-1.0, 1.0] {
        let c = pts[(0.112 * n) as usize];
        let o = (hx * sx * 0.95 + hz * 0.62 - hy * 0.25).unit();
        let e = f.surface_point(c, o, 4.0).expect("no eye socket");
        f.apply_ops(&[sub(Ellipsoid(e, v(0.62, 0.78, 0.55), rot_head), 0.2)]); // eye deep in its socket under a low brow
        f.apply_ops(&[add(Sphere(e - o * 0.22, 0.42), 0.03)]);
        f.apply_ops(&[add(Ellipsoid(e + hz * 0.62 + hy * 0.1 - hx * sx * 0.1, v(0.6, 0.85, 0.3), rot_head), 0.3)]);
        let o = (hx * sx * 0.8 + hz).unit();
        let ea = f.surface_point(pts[(0.21 * n) as usize], o, 6.0).expect("no ear root") + o * 0.55;
        let re = rot_head * rot(-10.0, sx * 30.0, 0.0);
        f.apply_ops(&[add(Ellipsoid(ea, v(1.2, 0.72, 1.3), re), 0.25)]); // small round ear, set far back
        f.apply_ops(&[sub(Ellipsoid(ea + re * v(0.0, -0.68, 0.2), v(0.68, 0.32, 0.72), re), 0.12)]);
        // lips: shut, with the corner drawn back under the eye
        let a = pts[0] + hx * sx * 0.35 - hz * 0.55 - hy * 0.4;
        let b = pts[(0.085 * n) as usize] + hx * sx * 1.7 - hz * 0.75;
        let lips: Vec<V3> = linspace(0.05, 1.0, 8).filter_map(|t| f.surface_point(a + (b - a) * t - hx * sx * 0.6, (hx * sx - hz * 0.35).unit(), 2.5)).collect();
        if lips.len() > 2 {
            f.apply_ops(&[sub(Tube::new(&lips, &vec![0.17; lips.len()], false), 0.08)]);
        }
    }
    let nose = pts[0] - hy * 0.75 + hz * 0.45;
    f.apply_ops(&[add(Ellipsoid(nose, v(0.92, 0.65, 0.72), rot_head), 0.2)]);
    for sx in [-1.0, 1.0] {
        f.apply_ops(&[sub(Ellipsoid(nose - hy * 0.55 + hx * sx * 0.4 + hz * 0.05, v(0.23, 0.3, 0.2), rot_head), 0.04)]);
    }
    let top = f.surface_point(above(0.0, 7.6, 14.0), UP, 8.0).expect("no rump");
    top[2] - H
}

/// Ringed seal up to its chest in the second hole, looking at the bear.
fn seal(cfg: &Cfg, f: &mut Field) {
    let (x, y, _) = HOLES[1];
    let d = v(-0.78, -0.62, 0.0).unit(); // toward the bear
    let c = above(x, y, WATER);
    let hd = c + d * 1.0 + v(0.0, 0.0, 6.2);
    let mut r = M3([UP.cross(-d) * -1.0, -d, UP]);
    if r.0[0].dot(r.0[1].cross(r.0[2])) < 0.0 {
        r.0[0] = r.0[0] * -1.0;
    }
    let l = Local::new(hd, r * rot(-8.0, 0.0, 0.0), 1.0); // local -y: the way it looks
    f.apply_ops(&[
        add(Cone(c - v(0.0, 0.0, 0.8) - d * 0.5, c - d * 0.3 + v(0.0, 0.0, 2.9), 2.75, 2.35), 0.2),
        add(Cone(c - d * 0.3 + v(0.0, 0.0, 2.9), hd - v(0.0, 0.0, 0.6), 2.3, 1.75), 0.8),
        add(l.ell([0.0, 0.2, 0.2], [2.05, 2.3, 1.85]), 0.6),
        add(l.ell([0.0, -1.9, -0.45], [1.25, 1.05, 0.9]), 0.5),
    ]);
    for s in [-1.0, 1.0] {
        f.apply_ops(&[add(l.ell([s * 0.55, -2.55, -0.6], [0.68, 0.6, 0.58]), 0.15)]); // whisker pads
        let o = l.r * v(s * 0.75, -1.0, 0.42).unit();
        let e = f.surface_point(l.p(0.0, 0.0, 0.0), o, 4.0).expect("no seal eye");
        f.apply_ops(&[sub(Sphere(e, 0.72), 0.12)]);
        f.apply_ops(&[add(Sphere(e - o * 0.28, 0.62), 0.02)]); // big round eyes
        f.apply_ops(&[sub(l.ell([s * 1.85, 0.2, 0.35], [0.35, 0.22, 0.22]), 0.08)]); // ear hole
        if !cfg.fdm {
            for k in 0..3 {
                let k = f64::from(k);
                f.apply_ops(&[sub(l.sphere([s * (0.5 + 0.28 * k), -3.1 + 0.16 * k, -0.6 + 0.12 * modulo(k, 2.0)], 0.1), 0.03)]);
            }
        }
        // flipper hooked over the ice
        let side = r.0[0] * s;
        let p = c + side * 2.3 + d * 0.9 + v(0.0, 0.0, 0.9);
        let q = c + side * 3.4 + d * 2.6 + v(0.0, 0.0, ICE - WATER + 0.45);
        f.apply_ops(&[add(Cone(p, q, 1.0, 0.75), 0.4)]);
        for k in 0..3 {
            let o = (d + side * (0.35 * f64::from(k) - 0.1)).unit();
            f.apply_ops(&[add(Cone(q, q + o * 1.7 - v(0.0, 0.0, 0.2), 0.62, cfg.pick(0.42, 0.55)), 0.12)]);
        }
    }
    f.apply_ops(&[add(l.ell([0.0, -2.9, -0.12], [0.45, 0.4, 0.33]), 0.08)]);
    for s in [-1.0, 1.0] {
        f.apply_ops(&[sub(l.cone([s * 0.14, -3.35, -0.02], [s * 0.3, -3.25, 0.12], 0.1, 0.1), 0.02)]);
    }
    let mouth = [(-0.85, -2.75, -1.1), (-0.4, -3.08, -1.0), (0.0, -3.1, -0.85), (0.4, -3.08, -1.0), (0.85, -2.75, -1.1)].map(|(s, y, z)| l.p(s, y, z));
    f.apply_ops(&[sub(Tube::new(&mouth, &[0.13; 5], false), 0.04)]);
    if !cfg.fdm {
        // ringed coat
        for (a, z) in [(150.0f64, 3.0), (185.0, 4.6), (215.0, 2.8), (120.0, 4.6), (90.0, 3.2), (240.0, 4.4), (180.0, 2.2), (270.0, 3.2), (60.0, 4.4), (300.0, 4.4)] {
            let o = r * v(a.to_radians().sin(), -a.to_radians().cos(), 0.0);
            if let Some(p) = f.surface_point(c + v(0.0, 0.0, z), o, 4.0) {
                let [u, w, _] = frame(o, UP).0;
                let ring: Vec<V3> = linspace(0.0, 2.0 * PI, 17).filter_map(|t| f.surface_point(p - o * 1.2 + (u * t.cos() + w * t.sin()) * 0.55, o, 3.0)).collect();
                if ring.len() == 17 {
                    f.apply_ops(&[sub(Tube::new(&ring, &[0.13; 17], false), 0.05)]);
                }
            }
        }
    }
}

/// Sea ice with the two breathing holes, cracks and paw prints, and the pressure ridge.
fn ice(f: &mut Field, r_top: f64, seed: u64) {
    let (n1, n2, w1) = (Noise2::new(7.0, seed), Noise2::new(2.6, seed + 1), Noise2::new(3.0, seed + 2));
    let cracks: [&[(f64, f64)]; 5] = [&[(-1.5, -14.6), (-4.5, -10.5), (-10.5, -9.0), (-15.5, -5.0), (-24.5, -4.5)], &[(-10.5, -9.0), (-13.5, -14.0), (-14.5, -20.0)],
        &[(12.0, 8.4), (11.0, 2.0), (14.0, -3.5), (12.5, -9.0), (16.5, -18.5)], &[(14.0, -3.5), (24.5, -2.0)], &[(13.0, 15.4), (8.0, 19.0), (7.5, 24.0)]];
    let prints = [(-5.4, 19.6), (0.2, 16.6), (4.6, 20.6)]; // its own tracks, coming in from the back
    let surface = move |p: V3| {
        let [x, y, z] = p.0;
        let (wx, wy) = (x + 0.8 * w1.at(x, y), y + 0.8 * w1.at(y + 9.0, x));
        let s = n1.at(wx * 1.0, wy * 0.42).abs(); // wind-cut snow: long ridges along y, sharp creases
        let mut top = ICE + 0.62 * s.powf(0.8) - 0.12 + 0.13 * n2.at(wx * 1.5, wy * 0.6);
        let r = x.hypot(y);
        for line in cracks {
            for ab in line.windows(2) {
                let (a, b) = (ab[0], ab[1]);
                let e = (b.0 - a.0, b.1 - a.1);
                let t = (((wx - a.0) * e.0 + (wy - a.1) * e.1) / (e.0 * e.0 + e.1 * e.1)).clamp(0.0, 1.0);
                let q = (wx - a.0 - t * e.0).hypot(wy - a.1 - t * e.1);
                top -= 0.6 * (1.25 - q / 0.42).clamp(0.0, 1.0);
            }
        }
        for (px, py) in prints {
            let q = ((x - px) / 1.75).hypot((y - py) / 1.7);
            top = top + 0.18 * (-((q - 1.22) / 0.16).powi(2)).exp() - 0.6 * ((1.08 - q) / 0.25).clamp(0.0, 1.0);
            for k in 0..5 {
                let a = f64::from(-44 + 22 * k).to_radians();
                let q = (x - px - 2.75 * a.sin()).hypot(y - py + 3.0 * a.cos());
                top -= 0.55 * ((0.66 - q) / 0.2).clamp(0.0, 1.0);
            }
        }
        for (hx, hy, hr) in HOLES {
            // raised, gnawed rim; open water with rings on it
            let a = (y - hy).atan2(x - hx);
            let q = (x - hx).hypot(y - hy) - hr - 0.22 * (5.0 * a + hx).sin() - 0.14 * (9.0 * a + 1.0).sin();
            top += 0.55 * (-((q - 0.75) / 0.6).powi(2)).exp();
            let pool = WATER + 0.13 * (2.0 * PI * (q + hr) / 1.5).cos();
            let t = (q / 0.35 + 0.5).clamp(0.0, 1.0);
            top = pool * (1.0 - t) + top * t;
        }
        let edge = ((r - r_top + 0.7 + 0.35 * w1.at(x * 1.3, y * 1.3)) / 0.5).clamp(0.0, 1.0); // broken edge of the sheet
        top -= (top + 0.3) * edge;
        (0.62 * (z - H - top)).max(r - r_top - 1.0)
    };
    f.apply_ops(&[add(Func(surface, above(-r_top - 1.0, -r_top - 1.0, -0.7), above(r_top + 1.0, r_top + 1.0, 3.4)), 0.0)]);
    // pressure ridge: slabs driven up on edge along the left side of the base
    let mut rng = Rng::new(seed);
    for (x, y, a, tilt, e) in [(-16.6, 5.0, 12.0, 52.0f64, [3.6, 4.2, 0.95]), (-19.2, 0.4, -14.0, 38.0, [2.9, 3.4, 0.85]), (-14.4, 10.6, 30.0, 34.0, [3.0, 2.9, 0.9]), (-18.6, 9.2, 22.0, 66.0, [2.8, 3.2, 0.9]),
        (-15.2, -0.6, -30.0, 22.0, [2.0, 2.3, 0.8]), (18.6, -10.6, 160.0, 30.0, [2.8, 3.2, 0.85]), (20.0, -6.6, 190.0, 48.0, [2.0, 2.6, 0.8])] {
        let u1 = rng.uniform(-8.0, 8.0);
        let u2 = rng.uniform(-20.0, 20.0);
        let m = rot(0.0, 0.0, a) * rot(u1, tilt, 0.0) * rot(0.0, 0.0, u2);
        let lift = e[0] * tilt.to_radians().sin() * 0.55;
        f.apply_ops(&[add(Cuboid(above(x, y, ICE + lift), V3(e), 0.15, m), 0.1)]);
        for s in [-1.0, 1.0] {
            // layers in the broken edges
            for o in [-0.3, 0.3] {
                let q = above(x, y, ICE + lift);
                f.apply_ops(&[sub(Cone(q + m * v(-e[0], s * (e[1] + 0.05), o), q + m * v(e[0], s * (e[1] + 0.05), o), 0.13, 0.13), 0.04)]);
            }
        }
        f.apply_ops(&[add(Ellipsoid(above(x, y, ICE + lift) + m * v(e[0] * 0.5, 0.0, e[2] * 0.9), v(e[0] * 0.5, e[1] * 0.75, 0.55), m), 0.4)]); // snow lodged on top
    }
    for (x, y, r) in [(-11.6, 3.0, 1.0), (-12.6, -4.0, 0.9), (15.2, -13.6, 1.0), (-20.8, -4.8, 0.9), (20.6, 2.8, 0.8), (-9.8, 7.6, 0.7), (9.8, -17.8, 0.8)] {
        let rx = rng.uniform(-25.0, 25.0);
        let ry = rng.uniform(-25.0, 25.0);
        let rz = rng.uniform(0.0, 90.0);
        f.apply_ops(&[add(Cuboid(above(x, y, ICE + 0.45), v(r, r * 0.75, r * 0.6), 0.1, rot(rx, ry, rz)), 0.1)]);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const SEED: u64 = 1089;
    let (r, _, r_top) = base_dims(DIAM);
    let mut f = Field::new(above(-13.5, -23.0, -0.7), above(13.5, 18.0, 23.5), cfg.vox(cfg.pick(0.14, 0.15)));
    let top = bear(cfg, &mut f, SEED);
    let mut g = Field::new(above(-r, -r, -0.7), above(r, r, 13.0), f.h);
    ice(&mut g, r_top, SEED);
    seal(cfg, &mut g);
    // the bear joins the ice on the same grid
    let at: [usize; 3] = std::array::from_fn(|i| ((f.lo[i] - g.lo[i]) / f.h).round_ties_even() as usize);
    let mut big = Field::new(above(-r, -r, -0.7), above(r, r, 23.5), f.h);
    let [_, by, bz] = big.n;
    for x in 0..g.n[0] {
        for y in 0..g.n[1] {
            let (from, to) = ((x * g.n[1] + y) * g.n[2], (x * by + y) * bz);
            big.d[to..to + g.n[2]].copy_from_slice(&g.d[from..from + g.n[2]]);
        }
    }
    let n: [usize; 3] = std::array::from_fn(|i| f.n[i].min(big.n[i] - at[i]));
    for x in 0..n[0] {
        for y in 0..n[1] {
            for z in 0..n[2] {
                let d = &mut big.d[((x + at[0]) * by + y + at[1]) * bz + z + at[2]];
                *d = d.min(f.d[(x * f.n[1] + y) * f.n[2] + z]);
            }
        }
    }
    let mut built: Built = finish(cfg, big, DIAM)?.into();
    built.info.push(("top", top));
    Ok(built)
}

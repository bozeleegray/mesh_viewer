//! Wolpertinger, Small, 25 mm base: the chimeric hare of Bavarian folklore, a hare with roe-deer antlers, a
//! bird's wings and little fangs, caught sitting up on a forest stump beside a beer stein it has knocked over
//! (the traditional bait), wings going up to be off.
//!
//! Detail pass:
//! - Body: a hare's build with a deep chest, arched back, folded haunches, long hind feet with toes, and forepaws held
//!   up (it was a pile of smooth balls), in lock fur that follows the body, with a thick ruff and a flagged tail.
//! - Head: turned to its left, with a long cheeked face, split lip, whisker pads, lidded eyes and two fangs.
//! - Ears: long, broad and cupped, swept back out of the way of the antlers, one of them half cocked.
//! - Antlers: forked roe antlers with pearled burrs, standing clear in front of the ears.
//! - Wings: raised and half spread, with two layers of coverts over fanned primaries (they were flat combs).
//! - Base (earth): a stump with bark, growth rings and roots; an overturned, studded stein with beer foaming out,
//!   toadstools and leaves.
//!
//! Folklore creature (no SRD statistics).
//!
//! Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{rot, v, M3, UP, V3};
use crate::kits::common::{crust, largest, leaf};
use crate::kits::fur::{fur_pass, LockFur};
use crate::kits::limbs::{limb, FlatCone};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{smax, Cone, Displace, Ellipsoid, Field, Func, Sphere};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;
use std::sync::Arc;

/// A vaned feather from a to b: a flat, round-ended blade with a raised quill.
fn feather(cfg: &Cfg, f: &mut Field, a: V3, b: V3, w: f64, side: V3, t: f64, k: f64) {
    let m = a + (b - a) * 0.6;
    f.add(FlatCone::new(a, m, w * 0.72, w, t, side).rounded(0.12), k);
    f.add(FlatCone::new(m, b, w, cfg.pick(0.34, 0.5), t, side).rounded(0.12), 0.04);
}

/// Half-spread wing: arm, fanned primaries and secondaries, two rows of coverts on its outer face.
fn wing(cfg: &Cfg, f: &mut Field, root: V3, sx: f64) {
    let t = cfg.pick(0.62, 1.1);
    let el = root + v(sx * 2.0, 1.5, 1.7);
    let wr = el + v(sx * 1.7, 0.1, 3.0);
    f.add(limb(&[root + v(-sx * 0.5, -0.4, -0.3), root, el, wr], &[1.0, 0.85, 0.62, 0.55], 6), 0.35);
    let out = v(sx * 0.62, 1.0, 0.1).unit(); // the wing's back face
    let n = 9;
    // flight feathers, from the outermost primary in to the last secondary
    for i in 0..n {
        let u = i as f64 / (n as f64 - 1.0);
        let q = if u < 0.8 { wr + (el - wr) * (u * 1.25).min(1.0) } else { el + (root - el) * (u - 0.8) * 2.2 };
        let ang = (62.0 - 118.0 * u).to_radians(); // up and out, round to down and out
        let d = v(sx * ang.cos() * 0.95, 0.42, ang.sin()).unit();
        let l = 5.2 - 2.0 * u + 0.6 * (PI * u).sin();
        let side = d.cross(out).unit();
        feather(cfg, f, q - out * 0.12 * (i % 2) as f64, q + d * l, 0.72, side, t, 0.05);
    }
    for (row, (l, w, lift, m)) in [(2.9, 0.68, 0.34, 7), (1.7, 0.62, 0.66, 6)].into_iter().enumerate() {
        for i in (0..m).map(f64::from) {
            let u = (i + 0.5 * row as f64) / (m as f64 - 0.5);
            let q = wr + (el - wr) * (u * 1.2).min(1.0);
            let ang = (55.0 - 112.0 * u).to_radians();
            let d = v(sx * ang.cos() * 0.95, 0.42, ang.sin()).unit();
            let side = d.cross(out).unit();
            for face in [1.0, -1.0] {
                feather(cfg, f, q + out * lift * face, q + out * lift * face + d * l, w, side, t, 0.08);
            }
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1516;
    let dd = DIAM;
    let (_, hh, r_top) = base_dims(dd);
    let h = cfg.vox(0.078);
    let mut rng = Rng::new(SEED);
    let pick = |a, b| cfg.pick(a, b);
    let t = hh + 3.2;
    let vv = |x: f64, y: f64, z: f64| v(x, y, t + z);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 23.0), h);
    // body
    f.add(Ellipsoid(vv(0.0, 2.3, 2.5), v(2.7, 3.0, 2.7), rot(12.0, 0.0, 0.0)), 0.0); // rump
    f.add(Ellipsoid(vv(0.0, 1.2, 4.8), v(2.25, 2.3, 2.9), rot(-16.0, 0.0, 0.0)), 1.4); // arched back
    f.add(Ellipsoid(vv(0.0, -0.5, 6.1), v(1.95, 1.9, 2.3), rot(-8.0, 0.0, 0.0)), 1.2); // chest
    f.add(Ellipsoid(vv(0.0, -0.7, 3.4), v(1.7, 1.5, 1.9), M3::ID), 1.0); // belly
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(vv(sx * 2.15, 1.4, 2.2), v(1.25, 2.45, 2.0), rot(24.0, 0.0, sx * 10.0)), 0.45); // folded thigh

        // hock, long foot
        f.add(
            limb(
                &[vv(sx * 2.4, -0.5, 1.5), vv(sx * 2.45, 0.9, 0.75), vv(sx * 2.2, -0.9, 0.5), vv(sx * 2.1, -3.0, 0.42)],
                &[0.85, 0.75, 0.62, 0.7],
                6,
            ),
            0.3,
        );
        for tx in [-0.5, 0.0, 0.5] {
            f.add(Ellipsoid(vv(sx * 2.1 + tx, -3.55, 0.36), v(0.33, 0.62, 0.4), M3::ID), 0.1);
        }
        let lift = if sx < 0.0 { 0.5 } else { 0.0 };
        let (el, pw) = (vv(sx * 1.55, -2.0, 4.7 + lift), vv(sx * 0.95, -3.45, 5.6 + lift));
        // forepaw held up
        f.add(limb(&[vv(sx * 1.35, -0.7, 6.4), el, pw, pw + v(-sx * 0.05, -0.55, -0.55)], &[0.95, 0.68, 0.5, 0.55], 6), 0.3);
        for tx in [-0.26, 0.26] {
            f.add(Ellipsoid(pw + v(tx, -0.75, -0.75), v(0.3, 0.36, 0.45), M3::ID), 0.06);
        }
    }
    f.add(limb(&[vv(0.0, 4.6, 2.2), vv(0.0, 5.7, 3.2), vv(0.0, 5.9, 4.6)], &[1.0, 1.15, 0.65], 6), 0.4); // flagged scut

    // head
    let hc = vv(0.25, -1.7, 9.6);
    let mm = rot(-4.0, 0.0, 20.0);
    let pp = |x: f64, y: f64, z: f64| hc + mm * v(x, y, z);
    let e = |c: V3, r: V3, rx: f64, ry: f64, rz: f64| Ellipsoid(pp(c[0], c[1], c[2]), r, mm * rot(rx, ry, rz));
    f.add(limb(&[vv(0.0, -0.4, 7.4), pp(0.0, 0.6, -0.4)], &[1.65, 1.35], 6), 0.7); // neck
    f.add(e(v(0.0, 0.2, 0.25), v(1.45, 1.75, 1.45), 0.0, 0.0, 0.0), 0.5); // skull
    f.add(e(v(0.0, -1.5, -0.25), v(1.0, 1.5, 0.95), 14.0, 0.0, 0.0), 0.5); // muzzle
    for sx in [-1.0, 1.0] {
        f.add(e(v(sx * 0.9, -0.5, -0.55), v(0.75, 1.0, 0.8), 0.0, 0.0, 0.0), 0.35); // cheek
        f.add(e(v(sx * 0.42, -2.45, -0.55), v(0.55, 0.55, 0.48), 0.0, 0.0, 0.0), 0.1); // whisker pad
        f.add(e(v(sx * 1.18, -0.75, 0.42), v(0.42, 0.55, 0.52), 0.0, 0.0, 0.0), 0.04); // eye
        f.sub(Sphere(pp(sx * 1.62, -0.95, 0.46), pick(0.2, 0.22)), 0.03); // pupil

        // lid
        f.add(
            limb(
                &[pp(sx * 0.85, -1.4, 0.6), pp(sx * 1.2, -0.75, 0.98), pp(sx * 1.2, 0.0, 0.62)],
                &[pick(0.26, 0.4), pick(0.32, 0.45), 0.3],
                6,
            ),
            0.12,
        );
        // fang
        f.add(Cone(pp(sx * 0.3, -2.5, -0.8), pp(sx * 0.27, -2.6, -1.75), pick(0.36, 0.5), pick(0.27, 0.47)), 0.04);
    }
    f.add(e(v(0.0, -1.8, -1.05), v(0.65, 0.95, 0.4), 10.0, 0.0, 0.0), 0.2); // chin
    f.sub(e(v(0.0, -2.85, -0.62), v(0.09, 0.4, 0.45), 0.0, 0.0, 0.0), 0.08); // split lip
    f.add(e(v(0.0, -2.78, -0.12), v(0.42, 0.32, 0.28), 0.0, 0.0, 0.0), 0.06); // nose

    // fur
    // ruff and chest; back
    let reg = vec![
        LockFur::new(cfg, vec![(vv(0.0, -0.8, 7.6), vv(0.0, -1.4, 4.6), 2.2)], v(0.0, -0.25, -1.0), 0.75, 2.0, 0.42, SEED + 1),
        LockFur::new(cfg, vec![(vv(0.0, 0.8, 7.2), vv(0.0, 2.8, 3.0), 3.2)], v(0.0, 0.6, -1.0), 0.62, 1.7, 0.3, SEED + 2),
        LockFur::new(cfg, vec![(vv(-2.2, 2.4, 3.2), vv(-2.4, 0.6, 1.6), 2.0)], v(-0.1, 0.6, -0.8), 0.6, 1.5, 0.28, SEED + 3),
        LockFur::new(cfg, vec![(vv(2.2, 2.4, 3.2), vv(2.4, 0.6, 1.6), 2.0)], v(0.1, 0.6, -0.8), 0.6, 1.5, 0.28, SEED + 4),
        LockFur::new(cfg, vec![(vv(0.0, 4.8, 2.4), vv(0.0, 5.8, 4.4), 1.5)], v(0.0, 0.5, 1.0), 0.6, 1.4, 0.36, SEED + 5),
        LockFur::new(cfg, vec![(pp(0.0, 0.4, 0.4), pp(0.0, -0.8, 0.4), 1.8)], mm * v(0.0, 1.0, -0.15), 0.42, 1.0, 0.13, SEED + 6),
    ];
    let quiet = vec![
        (pp(0.0, -2.2, -0.5), pp(0.0, -3.0, -0.5), 1.0),
        (pp(-1.2, -0.8, 0.4), pp(-1.2, -0.8, 0.5), 0.75),
        (pp(1.2, -0.8, 0.4), pp(1.2, -0.8, 0.5), 0.75),
        (vv(-2.1, -1.0, 0.3), vv(-2.1, -3.8, 0.3), 0.9),
        (vv(2.1, -1.0, 0.3), vv(2.1, -3.8, 0.3), 0.9),
        (vv(-1.0, -3.4, 5.6), vv(1.0, -3.4, 5.4), 0.9),
    ];
    fur_pass(&mut f, &reg, &LockFur::new(cfg, vec![], v(0.0, 0.4, -1.0), 0.6, 1.4, 0.2, SEED + 9), &quiet, 0.7);
    // ears, antlers
    let te = pick(0.8, 1.2);
    for sx in [-1.0, 1.0] {
        let b0 = pp(sx * 0.75, 0.7, 1.15);
        let m0 = b0 + mm * v(sx * 1.0, 1.0, 2.6);
        let tip = m0 + mm * (if sx < 0.0 { v(sx * 0.9, 1.0, 2.4) } else { v(sx * 2.2, 0.7, 1.0) });
        let op = (mm * v(sx * 0.45, -1.0, 0.25)).unit();
        let (s1, s2) = (op.cross(m0 - b0).unit(), op.cross(tip - m0).unit());
        f.add(FlatCone::new(b0, m0, 0.65, 1.15, te, s1).rounded(0.3), 0.25);
        f.add(FlatCone::new(m0, tip, 1.15, pick(0.34, 0.5), te, s2).rounded(0.3), 0.15);
        f.add(FlatCone::new(b0 - op * 0.25, m0 - op * 0.3, 0.45, 0.62, te, s1).rounded(0.3), 0.3); // thick back

        // cup
        f.sub(
            limb(&[b0 + op * 0.62 + (m0 - b0) * 0.25, m0 + op * 0.72, m0 + op * 0.66 + (tip - m0) * 0.55], &[0.3, 0.55, 0.3], 6),
            0.15,
        );
        let r = pick(0.42, 0.55);
        let a0 = pp(sx * 0.62, -0.35, 1.45);
        let (a1, a2) = (a0 + mm * v(sx * 0.75, -0.35, 1.7), a0 + mm * v(sx * 0.95, -0.1, 3.4));
        let a3 = a0 + mm * v(sx * 1.55, 0.25, 4.7);
        let tp = pick(0.3, 0.56);
        f.add(limb(&[a0 - v(0.0, 0.0, 0.3), a1, a2, a3], &[r * 1.15, r, r * 0.85, tp], 6), 0.12);
        // brow tine
        f.add(
            limb(&[a1, a1 + mm * v(sx * 0.25, -0.75, 0.75), a1 + mm * v(sx * 0.25, -1.0, 1.6)], &[r * 0.9, r * 0.8, tp], 6),
            0.1,
        );
        // back tine
        f.add(
            limb(&[a2, a2 + mm * v(-sx * 0.35, 0.35, 0.7), a2 + mm * v(-sx * 0.35, 0.45, 1.5)], &[r * 0.8, r * 0.75, tp], 6),
            0.1,
        );
        // pearled burr
        for i in (0..7).map(f64::from) {
            let a = 2.0 * PI * i / 7.0;
            f.add(Sphere(a0 + mm * v(0.5 * a.cos(), 0.5 * a.sin(), 0.05), 0.22), 0.08);
        }
        wing(cfg, &mut f, vv(sx * 1.6, 0.9, 6.6), sx);
    }
    f.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top + 0.3)));
    let head_top = hc[2] + 1.7 - hh;
    // stump
    let mut g = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, t + 3.0), cfg.vox(0.09));
    let (bark, nz) = (crust(SEED, 0.18, 0.09, 0.7), Arc::new(Noise3::new(0.8, SEED)));
    let sc = [0.0, 0.9];
    let stump = {
        let bark = bark.clone();
        let nz = nz.clone();
        move |p: V3| {
            let (x, y) = (p[0] - sc[0], p[1] - sc[1]);
            let (r, a) = ((x * x + y * y).sqrt(), y.atan2(x));
            let rr = 4.9 + 0.22 * (3.0 * a + 1.0).sin() + 1.1 * (-(p[2] - hh) / 0.9).exp() * (0.65 + 0.35 * (5.0 * a).cos());
            let ridge = 0.24 * (10.0 * a + 1.5 * nz.at(v(p[0], p[1], p[2] * 0.4))).sin().abs();
            let top = t + 0.12
                - 0.11 * (1.0 - (r * 3.7 + 0.3 * (2.0 * a).sin()).sin().abs() / 0.35).clamp(0.0, 1.0) * f64::from(r < 4.5);
            smax((r - rr + ridge + 0.5 * bark(p)) * 0.8, p[2] - top, 0.12)
        }
    };
    g.add(Func(stump, v(-7.2, -6.3, hh - 0.7), v(7.2, 8.1, t + 0.5)), 0.0);
    for (a, l) in [(-150f64, 3.4), (-60.0, 3.0), (-10.0, 3.2), (55.0, 2.8), (120.0, 2.8), (175.0, 3.2)] {
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        let b = v(sc[0], sc[1], hh) + d * 4.8;
        g.add(
            limb(
                &[b + v(0.0, 0.0, 1.1), b + d * l * 0.5 + v(0.3, 0.2, 0.4), b + d * l + v(0.0, 0.0, -0.15)],
                &[1.05, 0.75, 0.5],
                6,
            ),
            0.45,
        );
    }
    for (x, y, z, r) in [(-4.0, 2.4, 2.9, 1.1), (-3.2, 3.9, 2.6, 1.0), (4.6, 2.2, 2.7, 0.9)] {
        g.add(
            Displace(
                Ellipsoid(v(x, y, hh + z), v(r * 1.15, r, r * 0.55), M3::ID),
                {
                    let nz = nz.clone();
                    move |p: V3| 0.16 * nz.at(p * 3.0)
                },
                0.2,
            ),
            0.2,
        );
    }
    // the stein, knocked over
    let ax = v(-0.95, -0.32, -0.04).unit();
    let c = v(5.6, -6.6, hh + 1.75);
    let u = UP.cross(ax).unit();
    let stein = move |p: V3| {
        let d = vec![p[0] - c[0], p[1] - c[1], p[2] - c[2]];
        let w = d[0] * ax[0] + d[1] * ax[1] + d[2] * ax[2];
        let r = (d[0].powi(2) + d[1].powi(2) + d[2].powi(2) - w * w).max(0.0).sqrt();
        let rr = 1.6 + 0.16 * (1.0 - (w.abs() - 1.75).abs() / 0.3).clamp(0.0, 1.0) - 0.05 * w;
        smax(r - rr, w.abs() - 2.2, 0.15).max(-(r - pick(0.95, 0.5)).max(0.9 - w))
    };
    g.add(Func(stein, c - V3::splat(3.2), c + V3::splat(3.2)), 0.0);
    let up = ax.cross(u) * (if ax.cross(u)[2] > 0.0 { 1.0 } else { -1.0 });
    let hd = (up * 0.75 - u * 0.65 * u[1].signum() * -1.0).unit();
    // handle
    g.add(
        limb(
            &[c + hd * 1.4 - ax * 1.2, c + hd * 2.7 - ax * 1.1, c + hd * 2.8 + ax * 0.7, c + hd * 1.4 + ax * 1.1],
            &[0.5, 0.45, 0.45, 0.5],
            6,
        ),
        0.12,
    );
    // studs round the middle
    for i in (0..5).map(f64::from) {
        let a = 2.0 * PI * i / 5.0 + 0.5;
        g.add(Sphere(c + (u * a.cos() + up * a.sin()) * 1.55, 0.42), 0.1);
    }
    let m0 = c + ax * 2.3;
    let foam = {
        let nz = nz.clone();
        move |p: V3| 0.2 * nz.at(p * 1.6)
    };
    g.add(Displace(Ellipsoid(m0 + v(0.0, 0.0, -0.3), v(0.8, 1.2, 1.15), M3::ID), foam.clone(), 0.25), 0.15);
    g.add(Displace(Ellipsoid(m0 + v(-1.5, -0.5, -1.5), v(2.2, 1.45, 0.85), M3::ID), foam.clone(), 0.25), 0.4);
    g.add(Displace(Ellipsoid(m0 + v(-3.8, -0.7, -1.7), v(1.5, 1.0, 0.55), M3::ID), foam.clone(), 0.25), 0.4);
    for (dx, dy, dz, r) in [
        (-0.5, -0.7, -0.4, 0.5),
        (-1.1, 0.4, -0.95, 0.5),
        (-2.0, -0.9, -1.0, 0.45),
        (-0.2, 0.6, 0.3, 0.5),
        (-2.4, 0.1, -1.1, 0.4),
    ] {
        g.add(Sphere(m0 + v(dx, dy, dz), r), 0.12);
    }
    // toadstools, leaves
    for (x, y, z, r) in [(-8.0, -4.6, 2.3, 1.45), (-6.6, -6.4, 1.4, 1.0), (-9.0, -2.4, 1.3, 0.85)] {
        let b = v(x, y, hh - 0.1);
        g.add(limb(&[b, b + v(0.12, 0.0, z * 0.5), b + v(0.0, 0.0, z)], &[0.6, 0.45, 0.45], 6), 0.05);
        g.add(Ellipsoid(b + v(0.0, 0.0, z + 0.1), v(r, r, r * 0.62), M3::ID), 0.08);
        for a in [30f64, 150.0, 270.0] {
            let q = v(a.to_radians().cos() * 0.55 * r, a.to_radians().sin() * 0.55 * r, z + 0.1 + 0.5 * r);
            g.add(Sphere(b + q, 0.2 * r + 0.05), 0.04);
        }
    }
    let mut gops = Vec::new();
    for (x, y) in [(-3.2, -8.6), (8.6, 3.2), (-8.4, 4.8), (3.4, 9.4), (9.4, -1.6)] {
        let ax = rng.normal3(0.0, 1.0);
        gops.extend(leaf(cfg, v(x, y, hh + 0.25), UP, v(ax[0], ax[1], 0.0).unit(), 1.2));
    }
    let gl = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    let base = textured_base(dd, Style::Earth, SEED, cfg)?;
    let mut parts = vec![base];
    for mut q in [g, gl] {
        q.map(|p, d| d.max(hh - 0.6 - p[2]));
        q.map(|p, d| d.max(p[0].hypot(p[1]) - (r_top - 0.25)));
        parts.push(q.to_solid()?);
    }
    parts.push(f.to_solid()?);
    Ok(Built { info: vec![("head_top", head_top)], ..largest(Manifold::batch_union(&parts)).into() })
}

//! Displacer Beast, Large, 50 mm base: the six-legged hunting cat of the Feywild, never quite where it seems to be.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, interp, linspace, rot, v, M3, V3};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::num::{arclen, gradient, interp3, largest};
use crate::kits::monster::pelt::{fur_pass, limb_regions, Pelt};
use crate::kits::monster::{canine, lion};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, smax, Cone, Ellipsoid, Field, Func, Prim, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const LOG_A: V3 = v(-17.6, -7.4, 2.9);
const LOG_B: V3 = v(17.2, -11.6, 2.5);
const LOG_R: f64 = 3.5;

fn limb(pts: &[V3], rs: &[f64], n: usize) -> impl Prim {
    let q = spline(pts, n);
    Tube::new(
        &q,
        &linspace(0.0, 1.0, q.len()).map(|a| interp(a, &linspace(0.0, 1.0, rs.len()).collect::<Vec<_>>(), rs)).collect::<Vec<_>>(),
        true,
    )
}

/// Fallen trunk: bark ridges along the grain, ends broken off, hollow, with growth rings.
fn trunk(cfg: &Cfg, a: V3, b: V3, r: f64, seed: u64) -> impl Prim {
    let cfg = *cfg;
    let ax = (b - a).unit();
    let vv = (v(0.0, 0.0, 1.0) - ax * ax[2]).unit();
    let u = vv.cross(ax);
    let l = (b - a).len();
    let (n1, n2, n3) = (Arc::new(Noise3::new(3.2, seed)), Arc::new(Noise3::new(0.8, seed + 1)), Arc::new(Noise3::new(1.1, seed + 2)));
    let amp = cfg.pick(0.34, 0.26);
    let func_ = {
        let n1 = n1.clone();
        let n2 = n2.clone();
        let n3 = n3.clone();
        move |p: V3| {
            let d = vec![p[0] - a[0], p[1] - a[1], p[2] - a[2]];
            let t = ax[0] * d[0] + ax[1] * d[1] + ax[2] * d[2];
            let p0 = u[0] * d[0] + u[1] * d[1] + u[2] * d[2];
            let q = vv[0] * d[0] + vv[1] * d[1] + vv[2] * d[2];
            let (rr, th) = ((p0 * p0 + q * q).sqrt(), q.atan2(p0));
            let w = n1.at(p);
            let ridge = (6.5 * th + 0.28 * t + 1.7 * w).sin().abs(); // 13 furrows, wandering with the grain
            let plate = ((0.85 * t + 2.5 * w + 2.0 * (3.0 * th).sin()).sin().abs() / 0.2).clamp(0.0, 1.0);
            let side = rr - (r + 0.35 * w - 0.5 * t / l - amp * (1.0 - (ridge / 0.55).min(plate)));
            let jag = 0.9 * n3.at(v(p0 * 1.0, q * 1.0, 0.0 * t + 3.0));
            let rings = 0.14 * (2.0 * PI * rr / 0.95).cos();
            let end = (t - l / 2.0).abs() - (l / 2.0 + jag + rings);
            let core = (rr - 1.35 - 0.3 * w).max(l / 2.0 - 3.5 - (t - l / 2.0).abs());
            smax(smax(side, end, 0.25), -core, 0.2) * 0.7 + 0.04 * n2.at(p)
        }
    };
    let e = r + 1.8;
    Func(func_, a.min(b) - V3::splat(e), a.max(b) + V3::splat(e))
}

fn toadstool(cfg: &Cfg, g: &mut Field, p: V3, h: f64, r: f64, lean: &[f64; 2], seed: u64) {
    let top = p + v(lean[0], lean[1], h);
    let rs = cfg.r_haft(0.3 * r + 0.12);
    g.add(limb(&[p - v(0.0, 0.0, 0.4), p + (top - p) * 0.5 + v(0.1, 0.0, 0.0), top], &[rs * 1.35, rs, rs], 3), 0.15);
    let m = basis(v(lean[0], lean[1], h * 1.6).unit(), v(0.0, 1.0, 0.0));
    g.add(Ellipsoid(top, v(r, r, r * 0.62), m), 0.1);
    g.sub(Ellipsoid(top - m.0[2] * r * 0.62, v(r * 0.86, r * 0.86, r * 0.4), m), 0.08);
    g.add(limb(&[p, top], &[rs * 1.1, rs], 2), 0.12);
    for j in 0..5 {
        // warts
        let a = 2.4 * j as f64 + seed as f64;
        let n = m * v(a.cos() * 0.65, a.sin() * 0.65, if j != 0 { 0.8 } else { 5.0 }).unit();
        let o = m.inv(n);
        let t = 1.0 / ((o[0] / r).powi(2) + (o[1] / r).powi(2) + (o[2] / (0.62 * r)).powi(2)).sqrt();
        g.add(Sphere(top + n * t, 0.17 * r + 0.06), 0.06);
    }
}

/// Arrow stuck at p, its shaft running back along d, with three vanes.
fn arrow(cfg: &Cfg, g: &mut Field, p: V3, d: V3, ln: f64) {
    let d = d.unit();
    let r = cfg.r_haft(0.4);
    g.add(Tube::new(&[p - d * 1.6, p + d * ln], &[r, r], false), 0.05);
    let u = d.cross(v(0.2, 0.1, 1.0)).unit();
    let vv = d.cross(u);
    let t = cfg.pick(0.62, 1.05);
    for j in 0..3 {
        let a = 2.0 * PI * j as f64 / 3.0 + 0.5;
        let o = u * a.cos() + vv * a.sin();
        g.add(FlatCone::new(p + d * (ln - 2.7) + o * 0.35, p + d * (ln - 0.5) + o * 0.7, 0.35, 0.6, t, o).rounded(0.15), 0.05);
    }
    g.add(Sphere(p + d * ln, r * 1.15), 0.04);
}

fn terrain(cfg: &Cfg, h: f64, r_top: f64, seed: u64) -> Field {
    let p0 = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let up = v(0.0, 0.0, h);
    let mut rng = Rng::new(seed);
    let mut g = Field::new(v(-r_top, -r_top, h - 0.6), v(r_top, r_top, h + 15.0), cfg.vox(0.14));
    let (a, b) = (LOG_A + up, LOG_B + up);
    let ax = (b - a).unit();
    g.add(trunk(cfg, a, b, LOG_R, seed), 0.0);
    // a branch stub and the root of another
    g.add(
        limb(&[a + ax * 6.5 + v(0.0, 1.6, 1.5), a + ax * 5.6 + v(0.0, 3.6, 3.6), a + ax * 4.4 + v(0.0, 4.3, 6.2)], &[1.4, 1.0, 0.75], 5),
        0.7,
    );
    g.add(
        limb(&[b - ax * 5.0 + v(0.0, -1.8, 0.6), b - ax * 4.2 + v(0.0, -4.2, 1.4), b - ax * 3.0 + v(0.0, -5.8, 0.6)], &[1.3, 0.9, 0.7], 5),
        0.7,
    );
    // moss cushions over the back of the trunk
    let mn = Arc::new(Noise3::new(0.55, seed + 9));
    for (t, dy, s) in [(10.5, 1.9, 1.9), (13.6, 2.4, 1.4), (23.4, 1.6, 1.7), (30.5, 0.4, 1.6), (3.0, -0.6, 1.4)] {
        let c = a + ax * t + v(0.0, dy, (LOG_R.powi(2) - dy * dy).sqrt() - 0.45);
        let e = Ellipsoid(c, v(s * 1.3, s * 0.9, 0.75), rot(-(dy / LOG_R).asin().to_degrees(), 0.0, 0.0));
        let (lo, hi) = e.bbox();
        g.add(Func(|p: V3| (e.at(p) - 0.18 * mn.at(p)) * 0.85, lo - V3::splat(0.3), hi + V3::splat(0.3)), 0.25);
    }
    // bracket fungus on the front of the trunk
    for (t, z, r) in [(9.0, 1.3, 1.7), (10.8, 0.2, 1.3), (7.6, -0.2, 1.2), (20.6, 1.0, 1.5), (22.0, -0.2, 1.15)] {
        let c = a + ax * t + v(0.0, -(LOG_R.powi(2) - z * z).sqrt() + 0.35, z);
        g.add(Ellipsoid(c, v(r, r * 0.95, 0.55), rot(-8.0, 0.0, 0.0)), 0.12);
        g.add(Ellipsoid(c + v(0.0, 0.35, 0.36), v(r * 0.62, r * 0.6, 0.4), rot(-8.0, 0.0, 0.0)), 0.06);
    }
    // stones
    let sn = Arc::new(Noise3::new(1.1, seed + 5));
    for (x, y, s) in
        [(15.8, 6.5, 2.3), (18.6, 3.4, 1.3), (-17.8, 3.8, 1.7), (9.6, 18.6, 1.6), (-4.4, 20.4, 1.1), (13.0, 14.8, 0.9), (-8.0, -19.0, 1.2)]
    {
        let e = Ellipsoid(
            p0(x, y, 0.15 * s),
            v(s, s * 0.8, s * 0.7),
            rot(rng.uniform(-18.0, 18.0), rng.uniform(-18.0, 18.0), rng.uniform(0.0, 180.0)),
        );
        let (lo, hi) = e.bbox();
        g.add(Func(|p: V3| (e.at(p) + 0.3 * sn.at(p).abs()) * 0.85, lo, hi), 0.1);
    }
    // part of a fairy ring round the left hind quarter
    for (j, q) in linspace(-0.5, 1.75, 8).enumerate() {
        let rr = 16.0 + 0.7 * (3.1 * j as f64).sin();
        let (mut x, mut y) = (3.0 + rr * q.cos(), 3.0 + rr * q.sin());
        if x.hypot(y) > 20.6 {
            let r = 20.6 / x.hypot(y);
            (x, y) = (x * r, y * r);
        }
        let s = [1.0, 1.35, 0.85, 1.5, 1.05, 1.3, 0.9, 1.2][j];
        toadstool(
            cfg,
            &mut g,
            p0(x, y, 0.15),
            1.5 * s + 0.6,
            1.15 * s,
            &[0.25 * (2.0 * j as f64).cos(), 0.25 * (2.0 * j as f64).sin()],
            j as u64,
        );
    }
    // arrows that hit where it was not, and the quiver
    arrow(cfg, &mut g, a + ax * 8.6 + v(0.0, -2.4, 2.4), v(-0.25, -0.75, 0.62), 7.6);
    arrow(cfg, &mut g, a + ax * 26.4 + v(0.0, -2.0, 2.7), v(-0.1, -0.62, 0.8), 7.2);
    arrow(cfg, &mut g, p0(-9.4, 9.8, 0.4), v(-0.3, -0.28, 0.9), 7.6);
    let (q0, qd) = (p0(-3.4, -20.3, 1.45), v(1.0, 0.13, 0.0).unit());
    let q1 = q0 + qd * 7.6;
    g.add(drum(q0, q1, 1.4, 1.7, 0.18), 0.05);
    for (t, w) in [(-0.1, 0.8), (3.4, 0.7), (6.9, 0.8)] {
        // leather bands
        g.add(drum(q0 + qd * t, q0 + qd * (t + w), 1.64 + 0.04 * t, 1.64 + 0.04 * (t + w), 0.12), 0.04);
    }
    g.sub(drum(q1 - qd * 1.8, q1 + qd * 1.0, 0.9, 0.95, 0.18), 0.06);
    g.add(
        limb(
            &[
                q0 + qd * 0.8 + v(0.0, 1.2, 0.2),
                q0 + qd * 3.0 + v(0.0, 2.6, -0.9),
                q0 + qd * 5.2 + v(0.0, 2.6, -0.9),
                q0 + qd * 7.4 + v(0.0, 1.3, 0.1),
            ],
            &vec![cfg.r_haft(0.42); 4],
            5,
        ),
        0.1,
    );
    for ((x, y), an) in [((6.4, -19.6), 0.25), ((6.6, -20.4), -0.12), ((13.6, -16.0), 0.75)] {
        // spilled arrows
        let d = v(f64::cos(an), f64::sin(an), 0.0);
        g.add(Tube::new(&[p0(x, y, 0.55) - d * 2.0, p0(x, y, 0.45) + d * 4.4], &vec![cfg.r_haft(0.4); 2], false), 0.05);
        let side = d.cross(v(0.0, 0.0, 1.0));
        for sg in [-1.0, 1.0] {
            g.add(
                FlatCone::new(
                    p0(x, y, 0.45) + d * 2.2 + side * sg * 0.4,
                    p0(x, y, 0.45) + d * 4.0 + side * sg * 0.75,
                    0.35,
                    0.5,
                    cfg.pick(0.7, 1.0),
                    side,
                )
                .rounded(0.15),
                0.05,
            );
        }
    }
    g.map(|p, d| d.max((h - 0.5 - p[2]).max((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.3))));
    g
}

/// Flat-ended tapered cylinder from a to b with rounded edges.
fn drum(a: V3, b: V3, r0: f64, r1: f64, rr: f64) -> impl Prim {
    let (d, l) = ((b - a).unit(), (b - a).len());
    let func_ = move |p: V3| {
        let q = vec![p[0] - a[0], p[1] - a[1], p[2] - a[2]];
        let t = d[0] * q[0] + d[1] * q[1] + d[2] * q[2];
        let rad = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] - t * t).max(0.0).sqrt();
        smax(rad - (r0 + (r1 - r0) * (t / l).clamp(0.0, 1.0)), (t - l / 2.0).abs() - l / 2.0, rr)
    };
    let e = r0.max(r1) + 0.2;
    Func(func_, a.min(b) - V3::splat(e), a.max(b) + V3::splat(e))
}

/// Tentacle along pts; its gripping side faces `grip` at the pad. Added to the field f.
fn tentacle(cfg: &Cfg, f: &mut Field, pts: &[V3], grip: V3, r0: f64, r1: f64) {
    let qq = spline(pts, 10);
    let s = arclen(&qq);
    let total = s[s.len() - 1];
    let r = |x: f64| r0 * (1.0 - x / total).powf(1.6) + r1;
    f.add(Tube::new(&qq, &s.iter().map(|&x| r(x)).collect::<Vec<_>>(), true), 0.9);
    let tt = gradient(&qq);
    // rings on the underside: shallow grooves carried across the gripping side only
    let n = (total / 1.25) as usize;
    for i in 3..n {
        let x = i as f64 * 1.25;
        let (c, t) = (interp3(x, &s, &qq), interp3(x, &s, &tt).unit());
        let g = (grip - t * grip.dot(t)).unit();
        let w = t.cross(g);
        let arc = linspace(-1.5, 1.5, 9).map(|a| c + (g * a.cos() + w * a.sin()) * (r(x) + 0.1)).collect::<Vec<_>>();
        f.sub(Tube::new(&arc, &linspace(-1.5, 1.5, 9).map(|a| 0.2 * (a * 0.8).cos() + 0.05).collect::<Vec<_>>(), false), 0.16);
    }
    // pad
    let d = (qq[qq.len() - 1] - qq[qq.len() - 4]).unit();
    let g = (grip - d * grip.dot(d)).unit();
    let m = M3([d.cross(g), d, d.cross(g).cross(d)]); // across, along, grip side
    let e = qq[qq.len() - 1];
    let l = |a: f64, b: f64, c: f64| e + m * v(a, b, c);
    let (ln, wd) = (4.3, 2.25);
    let leaf = |p: V3| {
        let dd = vec![p[0] - e[0], p[1] - e[1], p[2] - e[2]];
        let a = m.0[0][0] * dd[0] + m.0[0][1] * dd[1] + m.0[0][2] * dd[2];
        let b = m.0[1][0] * dd[0] + m.0[1][1] * dd[1] + m.0[1][2] * dd[2];
        let c = m.0[2][0] * dd[0] + m.0[2][1] * dd[1] + m.0[2][2] * dd[2];
        let u = ((b + 0.6) / (2.0 * ln)).clamp(0.0, 1.0);
        let half = wd * (PI * u.powf(0.75)).sin().powf(0.8) + 0.15;
        let cc = c - 0.055 * a * a - 0.012 * (b - 2.0).powi(2); // cupped to the grip side
        let plan = (a.abs() - half).max((b + 0.6 - ln).abs() - ln);
        let th = cfg.pick(0.7, 0.74) + 0.42 * (-(a / 0.7).powi(2)).exp() * f64::from(cc < 0.0);
        smax(plan, cc.abs() - th, 0.5) * 0.75
    };
    f.add(Func(leaf, e - V3::splat(ln * 2.3), e + V3::splat(ln * 2.3)), 0.45);
    let (rs, tp) = (cfg.r_feature(0.48), cfg.tip(0.24));
    for j in 0..5 {
        // two rows of spikes on the gripping face
        let b = 0.9 + 1.25 * j as f64;
        let hw = wd * (PI * ((b + 0.6) / (2.0 * ln)).powf(0.75)).sin().powf(0.8);
        for sg in [-1.0, 1.0] {
            let a = sg * hw * 0.42;
            let z = 0.055 * a * a + 0.012 * (b - 2.0).powi(2) + 0.3;
            f.add(Cone(l(a, b, z), l(a * 1.15, b - 0.45, z + 1.65), rs * 1.15, tp), 0.12);
            if j < 4 {
                // hooks along the rim
                let (a, b2) = (sg * (hw - 0.1), b + 0.5);
                let z = 0.055 * a * a;
                f.add(Cone(l(a, b2, z), l(a + sg * 1.15, b2 - 0.5, z + 0.75), rs * 1.1, tp), 0.12);
            }
        }
    }
    f.add(Cone(l(0.0, 2.0 * ln - 1.3, 0.3), l(0.0, 2.0 * ln + 0.6, 1.3), rs * 1.3, tp), 0.15);
    // end hook
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1122;
    let dd = DIAM;
    let (_, h, r_top) = base_dims(dd);
    let pp = |x: f64, y: f64, z: f64| v(x, y, h + z);
    let land = terrain(cfg, h, r_top, seed);
    let ground = |x: f64, y: f64| {
        let q = land.surface_point(pp(x, y, 0.3), v(0.0, 0.0, 1.0), 8.0);
        q.map_or(0.3, |q| q[2] - h) - 0.12
    };
    let mut f = Field::new(v(-18.5, -24.0, h - 0.1), v(19.5, 23.0, h + 40.0), cfg.vox(cfg.pick(0.15, 0.16)));
    // ---- trunk: hips low, shoulders high, belly tucked up
    let back = vec![
        pp(0.0, 13.0, 14.6),
        pp(0.0, 9.0, 15.6),
        pp(0.0, 3.6, 15.4),
        pp(0.0, -1.0, 16.2),
        pp(0.0, -5.4, 17.8),
        pp(0.4, -9.0, 18.4),
        pp(1.1, -11.6, 18.6),
    ];
    let mut ops = vec![
        add(limb(&back, &[2.5, 2.9, 2.5, 2.9, 3.0, 2.5, 2.2], 4), 0.0),
        add(Ellipsoid(pp(0.0, -1.6, 14.7), v(3.1, 6.6, 3.7), rot(-13.0, 0.0, 0.0)), 1.3),
        add(Ellipsoid(pp(0.0, -7.2, 15.6), v(2.6, 2.4, 3.3), rot(-15.0, 0.0, 0.0)), 1.2),
        add(Ellipsoid(pp(0.0, 10.6, 14.8), v(2.9, 3.2, 2.9), M3::ID), 1.2),
    ]; // rib cage; chest
    let (mut paws, mut segs) = (Vec::new(), Vec::new());
    // ---- two pairs of forelegs
    for (sx, wx, wy, y0, z0, e_dy) in [
        (-1.0, -3.5, -9.2, -6.2, 17.0, 3.4),
        (1.0, 3.9, -11.2, -6.6, 17.0, 3.8),
        (-1.0, -4.1, -2.4, 0.4, 14.6, 2.4),
        (1.0, 4.0, 1.6, 0.8, 14.6, 1.4),
    ] {
        let gz = ground(wx, wy - 1.0);
        let (sh, wr) = (pp(sx * 2.6, y0, z0 - 0.6), pp(wx, wy + 0.6, gz + 2.4));
        let el = pp(sx * 3.5, (y0 + 1.2).max(wy + e_dy), gz + 2.4 + 0.52 * (z0 - gz - 2.4));
        let (pw, vv) = (pp(wx, wy, gz + 0.95), (wr - el).unit());
        ops.push(add(Ellipsoid(pp(sx * 2.25, y0 + 1.1, z0 + 0.9), v(1.1, 2.0, 3.2), rot(-28.0, sx * 9.0, 0.0)), 0.9)); // blade
        ops.push(add(Ellipsoid(pp(sx * 2.8, y0 - 0.4, z0 - 1.6), v(1.35, 1.8, 2.5), rot(18.0, 0.0, 0.0)), 0.7)); // upper arm
        ops.push(add(Ellipsoid((sh + el) / 2.0 + v(sx * 0.1, 0.9, 0.3), v(1.15, 1.4, 2.5), basis(sh - el, v(0.0, 1.0, 0.0))), 0.6)); // triceps
        ops.push(add(limb(&[sh, el], &[1.8, 1.25], 2), 0.6));
        ops.push(add(Sphere(el + v(0.0, 0.6, 0.15), 0.85), 0.5));
        ops.push(add(limb(&[el, el + (wr - el) * 0.35, wr], &[1.3, 1.35, 0.95], 3), 0.5));
        ops.push(add(Ellipsoid(el + vv * 1.8 + v(0.0, -0.25, 0.0), v(1.15, 1.2, 2.1), basis(vv, v(0.0, -1.0, 0.0))), 0.5));
        ops.push(add(limb(&[wr, pw], &[1.0, 1.0], 2), 0.35));
        paws.push((pp(wx, wy - 0.3, gz - 0.12), true, sx, 1.75));
        segs.push((sh, el, 1.9));
        segs.push((el, wr, 1.5));
    }
    // ---- hind legs
    for (sx, wx, wy) in [(-1.0, -3.6, 9.0), (1.0, 3.9, 12.6)] {
        let gz = ground(wx, wy - 0.6);
        let (hp, st) = (pp(sx * 2.1, 10.8, 14.6), pp(sx * 3.4, wy - 3.6, gz + 8.0));
        let (hk, pw) = (pp(wx, wy + 2.7, gz + 4.7), pp(wx, wy + 0.6, gz + 0.95));
        ops.push(add(Ellipsoid((hp + st) / 2.0 + v(sx * 0.2, 0.7, 0.6), v(1.7, 3.1, 3.7), rot(28.0, 0.0, 0.0)), 0.9)); // thigh
        ops.push(add(limb(&[hp, st], &[2.4, 1.5], 2), 0.7));
        ops.push(add(Sphere(st + v(0.0, -0.3, 0.0), 1.15), 0.5));
        ops.push(add(limb(&[st, st + (hk - st) * 0.35, hk], &[1.45, 1.35, 0.8], 3), 0.5));
        ops.push(add(limb(&[st + (hk - st) * 0.35 + v(0.0, 0.9, 0.6), hk + v(0.0, 0.6, 0.35)], &[0.7, 0.5], 2), 0.45)); // tendon
        ops.push(add(Sphere(hk + v(0.0, 0.45, 0.1), 0.8), 0.35));
        ops.push(add(limb(&[hk, pw], &[0.95, 0.95], 2), 0.35));
        paws.push((pp(wx, wy, gz - 0.12), false, sx, 1.7));
        segs.push((hp, st, 2.6));
        segs.push((st, hk, 1.6));
    }
    let mut det = Vec::new();
    for (c, front, sx, s) in &paws {
        let [b, d] = canine::paw_ops(cfg, *c, v(0.0, -1.0, 0.0), v(0.0, 0.0, 1.0), *s, *front, *sx, false, 1.0);
        ops.extend(b);
        det.extend(d);
    }
    // ---- tail, swept round to the right
    ops.push(add(
        limb(
            &[
                pp(0.0, 12.8, 15.0),
                pp(-0.4, 16.0, 13.4),
                pp(-2.6, 18.6, 9.6),
                pp(-7.0, 19.0, 6.6),
                pp(-11.6, 16.4, 6.6),
                pp(-14.0, 12.4, 9.2),
                pp(-13.6, 9.6, 12.6),
            ],
            &[1.35, 1.0, 0.85, 0.8, 0.8, 0.85, 0.6],
            6,
        ),
        0.9,
    ));
    f.apply_ops(&ops);
    // ---- gaunt relief: ribs, spine
    for sx in [-1.0, 1.0] {
        for j in [0.0, 1.0, 4.0, 5.0, 6.0] {
            // none across the middle shoulder
            let pts = linspace(0.0, 1.0, 7)
                .map(|q| f.surface_point(pp(0.0, 5.4 - 1.45 * j - 1.2 * q, 16.4 - 4.2 * q), v(sx, 0.0, -0.4 * q), 6.0))
                .collect::<Vec<_>>();
            let pts = pts.iter().copied().flatten().map(|p| p + v(sx * 0.1, 0.0, 0.0)).collect::<Vec<_>>();
            if pts.len() > 3 {
                f.sub(Tube::new(&pts, &vec![0.26; pts.len()], false), 0.6);
            }
        }
    }
    let bb = spline(&back, 5);
    for p in bb[2..bb.len() - 6].iter().copied() {
        let q = f.surface_point(p, v(0.0, 0.0, 1.0), 6.0);
        if let Some(q) = q {
            f.add(Ellipsoid(q - v(0.0, 0.0, 0.12), v(0.42, 0.5, 0.42), M3::ID), 0.35);
        }
    }
    // ---- short coat along the body and down the limbs
    let a = cfg.pick(0.1, 0.08);
    let mut regs = vec![Pelt::locks(cfg, &[(pp(0.0, 12.0, 14.5), pp(0.0, -7.0, 16.5), 4.4)], v(0.0, 0.9, -0.42), 0.6, 2.3, a, seed)];
    regs.extend(limb_regions(cfg, &segs, seed + 1, 0.55, 1.9, a));
    fur_pass(
        &mut f,
        &regs,
        &Pelt::locks(cfg, &[], v(0.0, 0.5, -0.85), 0.55, 1.8, a * 0.8, seed + 2),
        &paws.iter().map(|(c, ..)| (*c + v(0.0, 0.2, 0.5), *c + v(0.0, -2.2, 0.4), 1.5)).collect::<Vec<_>>(),
        0.5,
    );
    f.apply_ops(&det);
    // ---- tentacles out of the shoulders
    tentacle(
        cfg,
        &mut f,
        &[pp(-1.8, -3.6, 18.6), pp(-3.8, -1.6, 22.0), pp(-6.8, 1.6, 26.4), pp(-8.4, 1.6, 31.4), pp(-8.4, -2.8, 34.6), pp(-7.6, -7.4, 34.0)],
        v(0.0, -0.45, -1.0),
        1.1,
        0.82,
    );
    tentacle(
        cfg,
        &mut f,
        &[pp(1.8, -3.6, 18.6), pp(4.6, -1.4, 21.4), pp(8.6, 0.4, 24.4), pp(12.6, -1.4, 25.4), pp(14.6, -5.6, 23.4), pp(14.6, -9.4, 20.0)],
        v(0.0, -0.6, -1.0),
        1.1,
        0.82,
    );
    // ---- head, low and turned a little to its left
    let s = 1.72;
    let (hc, hm) = (pp(1.9, -14.0, 18.6), rot(8.0, 0.0, 16.0));
    let l = |x: f64, y: f64, z: f64| hc + hm * v(x, y, z) * s;
    // a leaner face than the lion's: smaller cheeks
    let (mut hb, hd, _) = lion::head_ops(cfg, hc, hm, s, 38.0, v(0.8, 0.95, 0.85));
    hb[0].k = 0.5;
    f.add(limb(&[pp(0.5, -9.0, 18.2), l(0.0, 0.9, -0.1)], &[2.5, 1.9], 3), 0.8);
    f.apply_ops(&hb);
    f.apply_ops(&hd);
    for sx in [-1.0, 1.0] {
        // long ears laid back
        let (b0, tip) = (l(sx * 0.95, 0.35, 0.8), l(sx * 1.85, 2.75, 1.0));
        let op = hm * v(sx * 0.8, 0.1, 0.6).unit();
        let t = cfg.pick(0.85, 1.15);
        let sd = op.cross(tip - b0);
        f.add(FlatCone::new(b0, tip, 1.05, cfg.r_feature(0.3), t, sd).rounded(0.3), 0.25);
        let cut = op * (t * 0.5 + 0.12);
        f.sub(FlatCone::new(b0 + (tip - b0) * 0.12 + cut, b0 + (tip - b0) * 0.75 + cut, 0.68, 0.2, 0.55, sd), 0.12);
    }
    if cfg.fdm {
        f.map(|_, d| d - 0.06);
    }
    let top = pp(0.0, 0.0, 21.0)[2] - h; // -> info
    let base = textured_base(dd, Style::Earth, seed, cfg)?;
    let mut m = base.union(&land.to_solid()?).union(&f.to_solid()?);
    let parts = m.decompose();
    if parts.len() > 1 {
        m = largest(m);
    }
    let solid = m;
    Ok(Built { pieces: vec![("", solid)], info: vec![("top", top)] })
}

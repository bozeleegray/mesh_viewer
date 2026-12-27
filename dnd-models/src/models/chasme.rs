//! Chasme, Large, 50 mm base: a fly demon of the Abyss come down off a broken parapet onto a sentry its drone has
//! put to sleep.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, interp, linspace, rot, v};
use crate::kits::arthro::{Shell, jointed_plated};
use crate::kits::common::{Cloud, gradient, grain};
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Local, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

fn taper(r0: f64, r1: f64, n: usize, p: f64) -> Vec<f64> {
    linspace(0.0, 1.0, n).map(|t| r0 + (r1 - r0) * t.powf(p)).collect::<Vec<_>>()
}

fn horn(cfg: &Cfg, f: &mut Field, pts: &[V3], r0: f64, r1: f64, k: f64, p: f64, n: usize) {
    let q = spline(pts, n);
    f.add(Tube::new(&q, &taper(r0, cfg.tip(r1), q.len(), p), false), k);
}

/// Membrane from root to tip, its chord toward `back`. (t, v): t along the leading edge, v across the chord.
fn wing(cfg: &Cfg, f: &mut Field, sx: f64, root: V3, tip: V3, back: V3) {
    let ax = tip - root;
    let ll = ax.len();
    let a = ax / ll;
    let w = (back - a * back.dot(a)).unit();
    let n = a.cross(w).unit();
    let nicks = [(0.3, 0.16, 0.03), (0.47, 0.22, 0.035), (0.66, 0.17, 0.03), (0.83, 0.2, 0.03)];
    let chord = |t: f64| {
        let mut c = 11.5 * (PI * (0.06 + 0.935 * t).clamp(0.0, 1.0)).sin().powf(0.6) * (1.0 - 0.28 * t);
        for (t0, d, s) in nicks {
            // torn notches in the trailing edge
            c = c * (1.0 - d * (-((t - t0) / s).powi(2)).exp());
        }
        c * (1.0 + 0.025 * (31.0 * t + sx).sin())
    };
    let n_sign = if n[2] > 0.0 { 1.0 } else { -1.0 };
    let pt = |t: f64, vv: f64| {
        let c = chord(t);
        let camber = 1.5 * (PI * vv.min(1.0)).sin() * (PI * t).sin() + 1.5 * t * t;
        let ripple = 0.22 * vv * (17.0 * t).sin();
        root + a * ll * t + w * (vv * c - 1.6 * (PI * t).sin()) + n * (camber + ripple) * n_sign
    };
    let half = cfg.pick(0.42, 0.6);
    let mut pts = Vec::new();
    for t in linspace(0.0, 1.0, (ll / 0.2) as usize) {
        for vv in linspace(0.0, 1.0, ((chord(t) / 0.2) as usize).max(3)) {
            pts.push(pt(t, vv));
        }
    }
    f.add(Cloud::new(pts, half, 1.5), 0.5);
    let lead = linspace(0.0, 1.0, 26).map(|t| pt(t, 0.0)).collect::<Vec<_>>();
    f.add(Tube::new(&lead, &taper(1.25, 0.55, 26, 0.8), false), 0.25);
    let veins: [&[[f64; 2]]; 7] = [
        &[[0.0, 0.1], [0.25, 0.2], [0.6, 0.2], [0.94, 0.3]],
        &[[0.0, 0.2], [0.25, 0.42], [0.55, 0.5], [0.77, 0.94]],
        &[[0.0, 0.35], [0.2, 0.62], [0.4, 0.95]],
        &[[0.27, 0.42], [0.42, 0.7], [0.58, 0.94]],
        &[[0.4, 0.2], [0.42, 0.45]],
        &[[0.66, 0.21], [0.67, 0.68]],
        &[[0.0, 0.5], [0.1, 0.7], [0.2, 0.95]],
    ];
    let vr = cfg.pick(0.5, 0.6);
    for line in veins {
        let q = spline(&line.iter().map(|&[t, vv]| v(t, vv, 0.0)).collect::<Vec<_>>(), 7);
        let pp = q.iter().copied().map(|V3([t, vv, _])| pt(t, vv)).collect::<Vec<_>>();
        f.add(Tube::new(&pp, &taper(half + vr * 0.75, half + 0.22, pp.len(), 1.0), false), 0.12);
    }
}

/// A man asleep on his back along x, head to -x, on the pavement in front of the wall.
fn sentry(cfg: &Cfg, f: &mut Field, pp: impl Fn(f64, f64, f64) -> V3) {
    let y0 = -14.2;
    let ss = |x: f64, y: f64, z: f64| pp(x, y0 + y, z);
    let mail = |p: V3| cfg.pick(0.13, 0.0) * (2.0 * PI * p[0] / 0.95).cos() * (2.0 * PI * (p[1] + p[2]) / 0.95).cos();
    // trunk: chest, belly, hips, then the tabard lying over them
    for [c, r] in
        [[v(-4.2, 0.0, 2.5), v(3.6, 3.5, 2.5)], [v(-0.6, 0.0, 2.2), v(3.0, 3.0, 2.2)], [v(2.4, 0.0, 2.2), v(2.4, 3.2, 2.3)]]
    {
        f.add(Displace(Ellipsoid(ss(c[0], c[1], c[2]), r, M3::ID), mail, 0.2), 0.9);
    }
    let fold = |p: V3| 0.16 * (1.9 * (p[1] - y0 - 0.0) + 0.25 * p[0]).sin();
    f.add(Displace(Cuboid(ss(-1.4, 0.0, 3.55), v(4.9, 1.95, 1.3), 0.7, rot(0.0, 7.0, 0.0)), fold, 0.2), 0.12);
    f.add(Ring(ss(0.9, 0.0, 2.3), v(1.0, 0.0, 0.1).unit(), 2.65, 0.55), 0.12); // belt
    f.add(Cuboid(ss(0.8, 0.0, 4.9), v(0.75, 0.8, 0.45), 0.2, M3::ID), 0.08);
    // legs: his left stretched out, his right (toward the viewer) bent up at the knee
    let legs = [
        [ss(3.2, 1.5, 2.1), ss(8.4, 2.4, 2.2), ss(13.6, 2.6, 1.5), v(0.25, 0.25, 1.0)],
        [ss(3.2, -1.5, 2.2), ss(7.6, -2.3, 6.0), ss(10.6, -2.0, 1.4), v(1.0, -0.15, 0.15)],
    ];
    for [hip, kn, an, toe] in legs {
        f.add(Cone(hip, kn, 1.75, 1.3), 0.5);
        f.add(Cone(kn, an, 1.3, 1.0), 0.25);
        f.add(Ellipsoid(kn, v(1.45, 1.45, 1.45), M3::ID), 0.2);
        let d = (an - kn).unit();
        f.add(Ring(kn + d * 1.9, d.unit(), 1.12, 0.45), 0.12); // boot cuff
        let t = toe.unit();
        f.add(Ellipsoid(an + d * 0.35, v(1.15, 1.15, 1.15), M3::ID), 0.2);
        f.add(Cone(an + d * 0.45, an + d * 0.35 + t * 2.3, 1.05, 0.8), 0.25);
    }
    // arms: one flung out over his head's side, one across the belly
    for [sh, el, wr] in [
        [ss(-5.4, -3.0, 2.6), ss(-2.6, -4.9, 1.5), ss(0.4, -3.2, 3.9)],
        [ss(-5.4, 3.0, 2.6), ss(-8.2, 5.8, 1.5), ss(-12.2, 6.4, 1.3)],
    ] {
        f.add(Displace(Ellipsoid(sh, v(1.8, 1.7, 1.7), M3::ID), mail, 0.2), 0.4);
        f.add(Displace(Cone(sh, el, 1.4, 1.15), mail, 0.2), 0.3);
        f.add(Cone(el, wr, 1.15, 0.85), 0.2);
        let d = (wr - el).unit();
        f.add(Ring(wr - d * 0.5, d.unit(), 0.85, 0.35), 0.08);
        f.add(Ellipsoid(wr + d * 1.0, v(1.1, 0.95, 0.75), M3::ID), 0.2);
        let s = d.cross(UP).unit();
        for j in 0..4 {
            let b = wr + d * 1.4 + s * (j as f64 - 1.5) * 0.56;
            horn(cfg, f, &[b, b + d * 0.9 + UP * 0.1, b + d * 1.6 - UP * 0.35], 0.42, 0.36, 0.08, 1.0, 3);
        }
    }
    // head on his rolled cloak, turned a little to the viewer, mouth open
    f.add(
        Displace(Cone(ss(-10.4, -3.4, 1.0), ss(-10.0, 3.0, 1.0), 1.5, 1.5), |p: V3| 0.16 * (2.6 * p[1] + 1.2 * p[2]).sin(), 0.2),
        0.2,
    );
    let hc = ss(-10.2, -0.4, 4.2);
    // K: local x = his left (-y), local -... y down out of the back of his head, z the crown
    let ee = |q: V3| hc + rot(24.0, 0.0, 0.0) * v(-q[2], q[0], q[1]);
    f.add(Cone(ss(-6.6, 0.0, 3.0), ee(v(0.0, -0.2, -1.4)), 1.35, 1.2), 0.3);
    for (c, r) in [(v(0.0, 0.0, 0.3), 1.95), (v(0.0, 0.35, -0.8), 1.5)] {
        f.add(Sphere(ee(c), r), 0.4);
    }
    f.add(Cone(ee(v(0.0, 1.8, 0.3)), ee(v(0.0, 2.25, -0.35)), 0.34, 0.45), 0.12); // nose
    // brow
    f.add(
        Tube::new(
            &linspace(-1.2, 1.2, 7).map(|x| ee(v(x, 1.72 - 0.12 * x * x, 0.72))).collect::<Vec<_>>(),
            &vec![0.34; 7],
            false,
        ),
        0.12,
    );
    for sx in [-1.0, 1.0] {
        f.add(Sphere(ee(v(sx * 0.72, 1.36, 0.22)), 0.46), 0.1); // closed lid
        f.add(Sphere(ee(v(sx * 1.9, 0.0, -0.1)), 0.5), 0.12);
    }
    f.add(Sphere(ee(v(0.0, 1.25, -1.75)), 0.72), 0.2); // chin
    f.sub(Ellipsoid(ee(v(0.0, 1.95, -1.05)), v(0.36, 0.5, 0.45), M3::ID), 0.08);
    // kettle hat, slipped back off his crown
    let h1 = (ee(v(0.0, -0.25, 1.0)) - hc).unit();
    let bc = ee(v(0.0, -0.15, 1.15));
    f.add(Cone(bc, bc + h1 * 0.9, 2.3, 1.85), 0.08);
    f.add(Func(|p: V3| plate(p - bc, h1, 3.05, 0.42), bc - V3::splat(3.6), bc + V3::splat(3.6)), 0.25);
    f.add(Ring(bc, h1.unit(), 3.0, 0.46), 0.1);
    f.add(Sphere(bc + h1 * 2.75, 0.5), 0.1);
    // his spear on the ground before him, in front of the body
    let (a, b) = (pp(-9.4, -19.9, 0.55), pp(9.6, -19.7, 0.55));
    let d = (b - a).unit();
    f.add(Cone(a, b, cfg.r_haft(0.55), cfg.r_haft(0.55)), 0.08);
    let mm = M3([UP.cross(d), UP, d]);
    f.add(Ring(b, d.unit(), 0.55, 0.35), 0.05);
    f.add(Ellipsoid(b + d * 2.2, v(1.15, 0.6, 2.6), mm), 0.1);
}

/// Breached parapet along x at the back: three courses of worn blocks, stepping down at both ends.
fn wall(f: &mut Field, pp: impl Fn(f64, f64, f64) -> V3, seed: u64) {
    let mut rng = Rng::new(seed);
    let (grit, pit) = (Arc::new(Noise3::new(1.3, seed + 1)), Arc::new(Noise3::new(0.5, seed + 2)));
    let rough = grain([(0.24, &grit), (0.09, &pit)]);
    let courses: [&[f64]; 3] =
        [&[-15.4, -10.6, -5.2, 0.4, 5.6, 10.4, 15.2], &[-13.4, -8.2, -2.6, 3.4, 8.6, 13.4], &[-12.2, -7.2, 7.0, 12.4]];
    let hgt = 2.9;
    // mortar core
    f.add(Displace(Cuboid(pp(0.0, 14.6, 2.7), v(12.0, 2.2, 3.1), 0.4, M3::ID), |p: V3| 2.2 * rough(p), 0.8), 0.0);
    for (j, xs) in courses.iter().enumerate() {
        for &x in xs.iter() {
            let w = if j < 2 { 2.55 } else { 2.35 };
            let c = pp(x + rng.uniform(-0.15, 0.15), 14.6 + rng.uniform(-0.2, 0.2), hgt * (j as f64 + 0.5) - 0.1);
            f.add(
                Displace(
                    Cuboid(c, v(w, 2.65, hgt / 2.0 - 0.05), 0.55, {
                        let r = V3(std::array::from_fn(|_| rng.uniform(-2.5, 2.5)));
                        rot(r[0], r[1], r[2])
                    }),
                    rough.clone(),
                    0.4,
                ),
                0.06,
            );
        }
    }
    for [x, y, s, r] in [
        [18.6, 7.6, 1.5, 20.0],
        [-18.2, 7.4, 1.7, 50.0],
        [1.0, 9.9, 1.3, 35.0],
        [-4.6, 10.4, 1.0, 70.0],
        [20.4, 2.4, 1.0, 10.0],
        [-20.6, 2.0, 1.1, 30.0],
        [6.2, 10.2, 0.9, 15.0],
    ] {
        // fallen stones
        f.add(Displace(Cuboid(pp(x, y, s * 0.6), v(s * 1.3, s, s * 0.85), 0.4, rot(12.0, -9.0, r)), rough.clone(), 0.4), 0.1);
    }
}

/// Round plate of radius r and half thickness t about the axis n; q from its center.
fn plate(q: V3, n: V3, r: f64, t: f64) -> f64 {
    let a = q.dot(n);
    ((q.dot(q) - a * a).max(0.0).sqrt() - r).max(a.abs() - t)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1113;
    let diam = 50.0;
    let (r_b, hh, r_top) = base_dims(diam);
    let mut f =
        Field::new(v(-r_b - 0.4, -r_b - 0.4, hh - 0.7), v(r_b + 0.4, r_b + 0.4, hh + 42.0), cfg.vox(cfg.pick(0.17, 0.175)));
    let pp = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    // thorax: humped back, ribbed breast below; its frame leans head down
    let th = pp(0.0, 2.5, 19.5);
    let tt = Local { c: th, r: rot(20.0, 0.0, 0.0), s: 1.0 };
    f.add(tt.ell(v(0.0, 0.0, 0.0), v(5.2, 6.0, 5.0), M3::ID), 0.5);
    f.add(tt.ell(v(0.0, 0.4, 2.2), v(4.4, 4.9, 3.9), M3::ID), 0.8);
    f.add(tt.ell(v(0.0, 4.4, 3.6), v(2.6, 1.9, 1.5), M3::ID), 0.5); // scutellum
    for sx in [-1.0, 1.0] {
        f.add(tt.ell(v(sx * 3.6, -1.0, 1.8), v(2.3, 3.2, 2.7), M3::ID), 0.5);
        for j in 0..4 {
            // ribs down the breast
            let y = -3.6 + 1.75 * j as f64;
            let q = linspace(0.12, 1.25, 12)
                .map(|a| tt.p(v((4.9 - 0.15 * j as f64) * a.sin() * sx * 1.02, y - 0.7 * a.cos(), -5.0 * a.cos() * 0.98)))
                .collect::<Vec<_>>();
            f.add(Tube::new(&q, &taper(0.62, 0.5, 12, 1.4), false), 0.3);
        }
    }
    // abdomen: lapped plates on a drooping curve, the end hanging over the back of the wall
    let ab =
        spline(&[pp(0.0, 6.0, 20.6), pp(0.0, 11.0, 21.4), pp(0.0, 16.6, 19.4), pp(0.0, 20.0, 15.2), pp(0.0, 20.8, 11.4)], 16);
    let along = linspace(0.0, 1.0, ab.len()).zip(&ab);
    let rad = along
        .map(|(t, q)| {
            interp(t, &[0.0, 0.1, 0.3, 0.52, 0.75, 0.92, 1.0], &[2.6, 4.0, 5.9, 5.8, 4.2, 2.3, 1.1]).min(24.3 - q[1] + 0.7)
        })
        .collect::<Vec<_>>();
    f.add(Tube::new(&ab, &rad, false), 0.6);
    let tan = gradient(&ab);
    for i in (12..ab.len() - 4).step_by(9) {
        // rear rim of each plate, highest on the back, fading underneath
        let t = tan[i].unit();
        let vv = t.cross(v(1.0, 0.0, 0.0)).unit();
        let vv = if vv[2] > 0.0 || vv[1] > 0.0 { vv } else { -vv };
        {
            let q = linspace(-2.25, 2.25, 40)
                .map(|a| ab[i] + (v(1.0, 0.0, 0.0) * a.sin() + vv * a.cos()) * (rad[i] - 0.25))
                .collect::<Vec<_>>();
            f.add(
                Tube::new(&q, &linspace(-1.25, 1.25, 40).map(|ttt| 0.8 * (0.35 + 0.65 * ttt.cos())).collect::<Vec<_>>(), false),
                0.35,
            );
        }
        for a in [-1.0_f64, -0.35, 0.35, 1.0] {
            // bristles on the rims
            let u = v(1.0, 0.0, 0.0) * a.sin() + vv * a.cos();
            let b = ab[i] + u * (rad[i] + 0.2);
            f.add(Cone(b, b + (u + t * 1.3).unit() * 1.7, 0.52, cfg.tip(0.25)), 0.15);
        }
    }
    // head, slung low
    let hc = pp(0.0, -6.6, 16.6);
    let kk = Local { c: hc, r: rot(24.0, 0.0, 0.0), s: 1.0 };
    f.add(Cone(tt.p(v(0.0, -4.4, 0.0)), kk.p(v(0.0, 1.5, 0.0)), 3.1, 2.6), 0.7);
    f.add(kk.ell(v(0.0, 0.0, 0.0), v(3.6, 3.2, 3.5), M3::ID), 0.4);
    f.add(kk.ell(v(0.0, -1.2, -2.6), v(2.35, 2.2, 2.3), M3::ID), 0.6); // muzzle and jaw
    for sx in [-1.0, 1.0] {
        f.add(kk.ell(v(sx * 2.0, -2.1, -1.5), v(1.05, 1.0, 0.8), M3::ID), 0.35); // cheekbone
        let ec = kk.p(v(sx * 2.9, -0.7, 1.0));
        let en = (kk.r * v(sx, -0.6, 0.25)).unit();
        let er = 2.35;
        f.add(Sphere(ec, er), 0.08);
        let u = en.cross(UP).unit();
        let vv = u.cross(en);
        for (ring, m) in [(0.0_f64, 1), (0.36, 6), (0.71, 11), (1.06, 16), (1.4, 19)] {
            for j in 0..m {
                let a = 2.0 * PI * (j as f64 + 0.5 * (m % 2) as f64) / m as f64;
                let w = en * ring.cos() + (u * a.cos() + vv * a.sin()) * ring.sin();
                f.add(Sphere(ec + w * (er - 0.2), 0.47), 0.04);
            }
        }
        // scowling brow over the eye
        horn(
            cfg,
            &mut f,
            &[
                kk.p(v(sx * 0.3, -3.2, 0.7)),
                kk.p(v(sx * 1.5, -3.3, 1.9)),
                kk.p(v(sx * 2.9, -2.2, 3.2)),
                kk.p(v(sx * 3.9, -0.4, 3.7)),
            ],
            0.85,
            0.5,
            0.25,
            1.0,
            6,
        );
        // antenna: a short club and its bristle
        horn(
            cfg,
            &mut f,
            &[kk.p(v(sx * 0.9, -2.5, 2.5)), kk.p(v(sx * 1.4, -4.1, 3.7)), kk.p(v(sx * 1.9, -5.0, 3.3))],
            0.65,
            0.75,
            0.2,
            1.0,
            6,
        );
        let q = kk.p(v(sx * 1.5, -4.1, 3.9));
        horn(cfg, &mut f, &[q, q + v(sx * 1.0, -0.5, 1.5), q + v(sx * 2.4, -0.4, 2.5)], 0.5, 0.3, 0.1, 1.4, 6);
    }
    // proboscis: a ridged horn, leaning down to the sleeper's chest
    let pq = spline(&[kk.p(v(0.0, -1.8, -0.2)), kk.p(v(0.0, -4.6, -0.8)), kk.p(v(0.0, -7.6, -3.0)), pp(-2.6, -14.1, 6.4)], 12);
    let pr = taper(1.75, cfg.tip(0.3), pq.len(), 1.15);
    f.add(Tube::new(&pq, &pr, false), 0.35);
    for i in (7..29).step_by(4) {
        f.add(Ring(pq[i], (pq[i + 1] - pq[i - 1]).unit(), pr[i] * 0.92, 0.36), 0.12);
    }
    // mouth under it, slack, with needle teeth
    f.sub(kk.ell(v(0.0, -3.4, -3.2), v(1.5, 1.35, 1.05), M3::ID), 0.15);
    for x in [-1.15, -0.4, 0.4, 1.15] {
        let z = 0.12 * x * x;
        f.add(Cone(kk.p(v(x, -2.95, -2.1 - z)), kk.p(v(x * 0.95, -3.25, -3.35 - z)), 0.45, cfg.tip(0.24)), 0.06);
        f.add(Cone(kk.p(v(x, -2.7, -4.35 + z)), kk.p(v(x * 0.95, -3.2, -3.35 + z)), 0.45, cfg.tip(0.24)), 0.06);
    }
    // legs: coxa, femur, tibia, tarsus, claws
    // hip, knee, ankle, foot, claw yaw direction
    let legs = [
        (v(-3.6, -1.0, -2.6), pp(-13.2, -1.2, 21.0), pp(-16.6, -4.6, 7.0), pp(-17.8, -7.2, 0.9), [-0.25, -1.0]),
        (v(3.6, -1.0, -2.6), pp(12.6, -3.2, 22.4), pp(16.2, -3.6, 8.0), pp(18.0, -5.6, 0.9), [0.4, -1.0]),
        (v(-3.6, 2.8, -2.4), pp(-12.2, 8.6, 21.6), pp(-13.4, 14.6, 12.4), pp(-11.6, 13.8, 9.2), [0.0, -1.0]),
        (v(3.6, 2.8, -2.4), pp(12.8, 8.0, 20.4), pp(13.6, 14.4, 12.6), pp(12.0, 13.6, 9.2), [0.0, -1.0]),
    ];
    for (hip, knee, ank, ft, yaw) in legs {
        let hip = tt.p(hip);
        let sx = 1.0_f64.copysign(hip[0]);
        let cx = hip + v(sx, 0.0, -0.25).unit() * 2.4;
        let mut ops = Vec::new();
        let shell = Shell { flat: 0.88, square: 2.5, keels: 4, amp: cfg.pick(0.16, 0.0) };
        jointed_plated(
            cfg,
            &mut ops,
            &[hip, cx, knee, ank, ft],
            &[[1.9, 2.0, 1.55, 0.5], [1.3, 1.75, 1.05, 0.35], [0.98, 1.15, 0.8, 0.3], [0.75, 0.85, 0.75, 0.5]],
            |_| v(0.0, 0.2, 1.0),
            shell,
            0.95,
            (0.6, 0.15),
        );
        f.apply_ops(&ops);
        f.add(Sphere(knee, 1.18), 0.15);
        let o = (knee - (cx + ank) / 2.0).unit();
        horn(cfg, &mut f, &[knee, knee + o * 1.5, knee + o * 2.7 + UP * 0.4], 0.85, 0.28, 0.2, 1.4, 6);
        for t in [0.25, 0.45, 0.65, 0.84] {
            // tibial spurs
            let m = knee * (1.0 - t) + ank * t;
            let s = (o + (ank - knee) / (ank - knee).len() * 1.0).unit();
            f.add(Cone(m, m + s * 2.5, 0.62, cfg.tip(0.26)), 0.15);
        }
        let d = v(yaw[0], yaw[1], 0.0).unit();
        let s = UP.cross(d);
        f.add(Ellipsoid(ft + d * 0.2, v(1.25, 1.25, 0.95), M3::ID), 0.3);
        for g in [-1.0, 1.0] {
            // double claw, hooked down
            let e = (d + s * g * 0.75).unit();
            horn(
                cfg,
                &mut f,
                &[ft, ft + e * 1.6 + UP * 0.6, ft + e * 3.0 + UP * 0.1, ft + e * 3.6 - UP * 1.0],
                0.85,
                0.32,
                0.15,
                1.4,
                6,
            );
        }
        horn(cfg, &mut f, &[ft, ft - d * 1.5 + UP * 0.2, ft - d * 2.3 - UP * 0.8], 0.75, 0.32, 0.15, 1.4, 6);
    }
    // arms: short, bent, ending in three hooks
    for (sx, el, wr) in [(-1.0, pp(-7.6, -7.4, 11.8), pp(-6.4, -12.8, 12.6)), (1.0, pp(7.4, -7.0, 11.4), pp(5.4, -12.4, 10.6))] {
        let sh = tt.p(v(sx * 3.2, -3.8, -2.8));
        let mut ops = Vec::new();
        let shell = Shell { flat: 0.9, square: 2.0, keels: 0, amp: 0.0 };
        jointed_plated(
            cfg,
            &mut ops,
            &[sh, el, wr],
            &[[1.45, 1.4, 1.05, 0.4], [1.0, 1.25, 0.8, 0.3]],
            |_| UP,
            shell,
            0.95,
            (0.5, 0.15),
        );
        f.apply_ops(&ops);
        f.add(Sphere(el, 1.1), 0.12);
        let d = (wr - el).unit();
        horn(cfg, &mut f, &[el, el - d * 1.4 - UP * 0.2, el - d * 2.4 + UP * 0.2], 0.75, 0.28, 0.15, 1.4, 6);
        let s = d.cross(UP).unit();
        f.add(Ellipsoid(wr + d * 0.5, v(1.25, 1.25, 1.0), M3::ID), 0.25);
        for g in [-1.0, 0.0, 1.0] {
            let e = (d + s * g * 0.7).unit();
            horn(
                cfg,
                &mut f,
                &[
                    wr + d * 0.4,
                    wr + d * 0.4 + e * 1.9 + UP * 0.6,
                    wr + d * 0.4 + e * 3.3 - UP * 0.5,
                    wr + d * 0.4 + e * 3.1 - UP * 2.0,
                ],
                0.72,
                0.28,
                0.12,
                1.4,
                6,
            );
        }
    }
    // hide: pits and wrinkles, then bristles on the hump
    let (n1, n2) = (Noise3::new(1.4, seed + 3), Noise3::new(0.6, seed + 4));
    f.map(|p, d| if d.abs() < 0.5 { d + 0.08 * n1.at(p) + 0.05 * n2.at(p) } else { d });
    let mut rng = Rng::new(seed);
    for y in linspace(-3.6, 3.4, 5) {
        for x in [-3.0, -1.0, 1.0, 3.0] {
            let o = tt.p(v(0.0, y * 0.6, 0.8));
            let dv = tt.r * v(x * 0.33, y * 0.2, 1.0).unit();
            let Some(s) = f.surface_point(o, dv, 9.0) else { continue };
            let e = (dv + tt.r * v(rng.uniform(-0.15, 0.15), 0.9, 0.0)).unit();
            f.add(Cone(s - dv * 0.3, s + e * rng.uniform(1.7, 2.4), 0.55, cfg.tip(0.25)), 0.15);
        }
    }
    // wings
    for sx in [-1.0, 1.0] {
        wing(cfg, &mut f, sx, tt.p(v(sx * 3.2, 1.2, 4.2)), pp(sx * 17.0, 10.5, 40.0), v(sx * 1.25, 1.0, -0.6));
        f.add(tt.ell(v(sx * 3.1, 1.2, 3.9), v(1.7, 2.0, 1.4), M3::ID), 0.4);
    }
    // the scene
    wall(&mut f, pp, seed);
    sentry(cfg, &mut f, pp);
    // lantern, tipped over beside him
    let ll = Local { c: pp(7.6, -6.6, 1.75), r: rot(0.0, 88.0, 28.0), s: 1.0 };
    f.add(ll.cone(v(0.0, 0.0, -1.6), v(0.0, 0.0, 1.4), 1.15, 1.15), 0.0);
    for z in [-2.0, 1.6] {
        f.add(
            Func(
                |p: V3| plate(p - ll.p(v(0.0, 0.0, z)), ll.r * UP, 1.7, 0.45),
                ll.p(v(0.0, 0.0, z)) - V3::splat(2.0),
                ll.p(v(0.0, 0.0, z)) + V3::splat(2.0),
            ),
            0.05,
        );
    }
    for j in 0..6 {
        let a = j as f64 * PI / 3.0;
        f.add(
            ll.cone(
                v(1.35 * a.cos(), 1.35 * a.sin(), -2.0),
                v(1.35 * a.cos(), 1.35 * a.sin(), 1.6),
                cfg.pick(0.34, 0.5),
                cfg.pick(0.34, 0.5),
            ),
            0.05,
        );
    }
    f.add(ll.cone(v(0.0, 0.0, 1.7), v(0.0, 0.0, 2.9), 1.3, 0.6), 0.08);
    f.add(Ring(ll.p(v(0.0, 0.0, 3.7)), (ll.r * v(1.0, 0.0, 0.0)).unit(), 0.85, 0.36), 0.08);
    if cfg.fdm {
        f.map(|_, d| d - 0.12);
    }
    // trim to the base
    f.floor(hh - 0.6);
    f.map(|p, d| if p[2] < hh + 0.4 { d.max(p[0].hypot(p[1]) - (r_top - 0.2)) } else { d });
    f.within(r_b - 0.05);
    let head_top = tt.p(v(0.0, 0.4, 6.1))[2] - hh;
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(largest(base.union(&f.to_solid()?)), &[("head_top", head_top)])
}

//! Piercer, Medium, 25 mm base: a roper's young, which hides on cave ceilings in a shell with the look of a stalactite,
//! waits for something to walk beneath it and lets go.
use crate::bases::{Style, base_dims};
use crate::geom::{M3, V3, interp, linspace, modulo, rot, v};
use crate::kits::common::grain;
use crate::kits::limbs::limb;
use crate::kits::monster::loft::curve3;
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{SKEW, axes};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Prim;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Local, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::{Arc, LazyLock};

static P: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.0, 1.0, 1.6), r: rot(7.0, 8.0, 0.0), s: 1.0 });
const RIM: f64 = 17.6;
/// Radius of the shell (R) at the heights W above its point.
const W: [f64; 9] = [-2.0, 0.0, 2.0, 5.0, 8.0, 11.0, 14.0, 17.0, 19.0];
const R: [f64; 9] = [0.8, 0.9, 1.5, 2.8, 3.85, 4.5, 4.95, 5.3, 5.3];
const EYE_W: f64 = 13.7;
const MAW_W: f64 = 8.0;
/// The arms: root angle, then control points along the root direction, sideways and up from the rim.
const ARMS: [(f64, [V3; 6]); 5] = [
    (200.0, [v(3.2, 0.0, 0.2), v(5.4, 0.4, 2.8), v(6.4, 1.5, 5.8), v(5.0, 2.8, 7.8), v(3.2, 2.6, 7.0), v(3.6, 1.6, 5.9)]),
    (262.0, [v(3.0, 0.0, 0.2), v(4.4, -0.6, 3.0), v(4.1, -1.7, 6.4), v(5.6, -2.4, 8.6), v(7.3, -1.6, 8.3), v(7.0, -0.6, 7.2)]),
    (304.0, [v(3.2, 0.0, 0.2), v(5.2, 0.5, 1.6), v(7.0, 0.9, 2.7), v(7.6, 0.4, 4.9), v(6.2, -0.3, 5.7), v(5.5, -0.2, 4.5)]),
    (85.0, [v(3.0, 0.0, 0.2), v(4.6, 0.8, 3.0), v(4.4, 2.0, 6.2), v(2.6, 2.8, 8.4), v(0.9, 2.0, 8.8), v(0.7, 0.8, 7.9)]),
    (140.0, [v(3.2, 0.0, 0.2), v(5.8, -0.4, 1.8), v(7.6, -0.9, 0.2), v(8.4, -0.8, -2.6), v(7.6, 0.4, -4.4), v(6.7, 0.9, -3.4)]),
];
/// The part of a prim where b < 0.
fn inside(a: impl Prim, b: impl Fn(V3) -> f64 + Send + Sync) -> impl Prim {
    let (lo, hi) = a.bbox();
    Func(move |p| a.at(p).max(b(p)), lo, hi)
}

fn rad(w: f64) -> f64 {
    interp(w, &W, &R)
}

fn at(a: f64, w: f64, r: f64) -> V3 {
    P.p(v(r * a.cos(), r * a.sin(), w))
}

/// Fluted core under tiers of drips.
fn shell(cfg: &Cfg, f: &mut Field, rng: &mut Rng, seed: u64) {
    let (n1, n2, n3) = (Noise3::new(3.0, seed), Arc::new(Noise3::new(1.0, seed + 1)), Noise3::new(0.45, seed + 2));
    let near = n2.clone();
    let core = move |p: V3| {
        let q = v(p[0] - P.c[0], p[1] - P.c[1], p[2] - P.c[2]);
        let [u, vv, w] = P.r.inv(q).0;
        let (a, r) = (vv.atan2(u), (u * u + vv * vv).sqrt());
        let lo = n1.at(v(u, vv, w));
        let d = r - rad(w) + 0.16 * (5.5 * a + 0.8 * lo).sin().abs() * (w / 5.0).clamp(0.2, 1.0);
        let d =
            d - 0.25 * lo - 0.12 * near.at(v(u, vv, w)) + cfg.pick(0.09, 0.0) * (n3.at(v(u, vv, w)) - 0.25).clamp(0.0, 1.0) * 2.0;
        smax(d * 0.85, w - RIM, 0.9)
    };
    let c = P.p(v(0.0, 0.0, 8.5));
    f.add(Func(core, c - v(8.0, 8.0, 12.5), c + v(8.0, 8.0, 12.5)), 0.0);
    let front = -PI / 2.0;
    // from  count          length      stands out
    for (w0, n, l0, l1, out) in [
        (4.6, cfg.choose(8, 6), 2.2, 3.4, 0.0),
        (8.4, cfg.choose(12, 8), 2.6, 4.6, 0.1),
        (12.4, cfg.choose(15, 10), 2.6, 5.0, 0.2),
        (17.0, cfg.choose(19, 13), 2.4, 6.0, 0.3),
    ] {
        for j in 0..n {
            let a = 2.0 * PI * (j as f64 + rng.uniform(-0.3, 0.3)) / n as f64 + w0;
            let off = (modulo(a - front + PI, 2.0 * PI) - PI).abs();
            let mut ln = rng.uniform(l0, l1);
            if off < 0.62 && w0 > 14.0 {
                ln = ln.min(1.7); // the brow
            } else if off < 0.75 && w0 > 6.0 {
                continue;
            }
            let w1 = w0 - ln;
            let r0 = rng.uniform(0.75, 1.15) * (0.75 + 0.02 * w0);
            let sway = rng.uniform(-0.06, 0.06);
            let tip = rng.uniform(0.2, 0.6) + out;
            let pts = vec![
                at(a, w0 + 1.0, rad(w0) - 0.75),
                at(a, w0, rad(w0) - 0.2),
                at(a + sway, w0 - 0.5 * ln, rad(w0 - 0.5 * ln) + 0.15 + 0.4 * out),
                at(a + 1.5 * sway, w1, rad(w1) + tip * cfg.pick(1.0, 0.4)),
            ];
            let n2 = n2.clone();
            let bead = move |p: V3| 0.09 * n2.at(v(1.6 * p[0], 1.6 * p[1], 0.8 * p[2]));
            f.add(Displace(limb(&pts, &[r0 * 0.8, r0, r0 * 0.72, cfg.pick(0.36, 0.58)], 8), bead, 0.1), 0.22);
        }
    }
}

/// Shell surface seen from the front at local x = u, height w.
fn on_shell(f: &mut Field, u: f64, w: f64) -> V3 {
    let q = f.surface_point(P.p(v(u * 0.9, 0.6, w)), P.r * v(0.0, -1.0, 0.0), 9.0);
    q.map_or(P.p(v(u, -rad(w), w)), |q| q)
}

fn face(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let fwd = P.r * v(0.0, -1.0, 0.0);
    let (up, sx) = (P.r.0[2], P.r.0[0]);
    // the eye
    let c = on_shell(f, 0.0, EYE_W) - fwd * 0.35;
    let ee = Local { c: c, r: P.r * rot(10.0, 0.0, 0.0), s: 1.0 };
    f.sub(ee.ell(v(0.0, -0.9, 0.0), v(2.6, 1.7, 1.9), M3::ID), 0.4);
    f.add(ee.sphere(v(0.0, 0.0, 0.0), 1.72), 0.05);
    for (s, z, h) in [(1.0_f64, 1.5_f64, 0.5_f64), (-1.0, -1.45, 0.48)] {
        // lids: fleshy folds drawn round the ball, with a crease in each
        for (k, [rr, t]) in [[1.0, h], [1.42, h * 0.9]].into_iter().enumerate() {
            let pts = linspace(-1.0, 1.0, 9)
                .map(|x| {
                    ee.p(v(
                        x * 2.15 * (1.0 + 0.12 * k as f64),
                        -1.72 * (1.0 - (0.78 * x).powi(2)).max(0.0).sqrt() + 0.12 + 0.25 * k as f64,
                        s * (0.15 + (z.abs() * rr - 0.15) * (1.0 - x * x).powf(0.6)),
                    ))
                })
                .collect::<Vec<_>>();
            f.add(yokai::rod(cfg, &pts, &[0.36, t, t, 0.36], 3), 0.12);
        }
    }
    let look = (ee.r * v(-0.1, -1.0, -0.36)).unit(); // down at the goblin
    let mm = axes(look, SKEW);
    f.add(Ellipsoid(ee.c + look * 1.62, v(0.98, 0.98, 0.3), mm), 0.05); // iris, with a slit pupil cut into it
    f.sub(
        Ellipsoid(
            ee.c + look * 2.0,
            v(cfg.pick(0.3, 0.36), 0.72, 0.5),
            M3([up.cross(look).unit(), (up - look * up.dot(look)).unit(), look]),
        ),
        0.05,
    );
    let nb = Arc::new(Noise3::new(0.9, 77));
    // stone brow: two slabs that meet in a scowl
    for s in [-1.0, 1.0] {
        f.add(
            Displace(
                ee.cuboid(v(s * 1.45, -0.95, 2.6), v(1.8, 1.1, 0.68), 0.3, rot(-12.0, s * -18.0, s * 14.0)),
                grain([(0.22, &nb)]),
                0.25,
            ),
            0.3,
        );
    }
    // the maw
    let (aw, ah) = (3.0, 2.8);
    let mc = P.p(v(0.0, -rad(MAW_W) + 0.2, MAW_W));
    let n = cfg.choose(14, 7);
    let mut ring = Vec::new();
    for t in linspace(0.0, 2.0 * PI, 41) {
        let (x, z) = (aw * t.cos(), ah * t.sin() * (if t.sin() > 0.0 { 1.0 } else { 0.85 }));
        ring.push(on_shell(f, x * 1.02, MAW_W + z));
    }
    let ring: Vec<V3> = (0..41).map(|i| (38..43).fold(V3::default(), |s, k| s + ring[(i + k) % 40]) / 5.0).collect();
    f.sub(Ellipsoid(mc + fwd * 0.4, v(aw * 1.0, 3.3, ah * 0.95), P.r), 0.3);
    f.add(limb(&ring, &[0.7, 0.58, 0.78, 0.55, 0.72, 0.6, 0.7], 2), 0.3); // gum
    for (row, (m, l0, inn, dep)) in [(n, 1.25, 0.0, 0.1), (cfg.choose(6, 0), 0.9, 0.7, -1.2)].into_iter().enumerate() {
        // fangs
        for j in 0..m {
            let t = (j as f64 + 0.5 * row as f64) / m as f64;
            let i = 40.0 * t;
            let q = ring[i as usize] + (ring[(i as usize + 1).min(40)] - ring[i as usize]) * modulo(i, 1.0);
            let d = (mc - q - fwd * (mc - q).dot(fwd)).unit();
            if row == 0 && (2.0 * PI * t).cos().abs() < 0.35 && (2.0 * PI * t).sin() < 0.0 {
                continue; // the tongue comes out here
            }
            let ln = l0 * (if j % 2 == 1 { 1.25 } else { 0.8 }) * rng.uniform(0.9, 1.1);
            let a = q + d * inn + fwd * dep;
            f.add(
                limb(
                    &[a - d * 0.2, a + d * 0.45 * ln + fwd * 0.45, a + d * ln + fwd * 0.4],
                    &[cfg.pick(0.5, 0.62), cfg.pick(0.42, 0.56), cfg.pick(0.25, 0.5)],
                    4,
                ),
                0.06,
            );
        }
    }
    // tongue: over the lower gum, down the shell, its tip curling up off the shield
    let q = ring[30];
    let tt = vec![
        mc - fwd * 2.2 - up * 0.6,
        mc - fwd * 0.6 - up * 0.9,
        q + fwd * 0.75 + up * 0.35,
        q + fwd * 1.25 - up * 1.3 + sx * 0.25,
        q + fwd * 1.2 - up * 2.9 + sx * 0.9,
        q + fwd * 2.0 - up * 3.7 + sx * 1.7,
        q + fwd * 2.9 - up * 3.3 + sx * 2.1,
    ];
    f.add(yokai::rod(cfg, &tt, &[0.9, 0.95, 0.88, 0.8, 0.68, cfg.pick(0.55, 0.62), cfg.pick(0.38, 0.56)], 6), 0.1);
    if !cfg.fdm {
        let cc = curve3(&tt[1..], 40);
        for i in (8..29).step_by(3) {
            // papillae down both sides
            let tn = (cc[i + 1] - cc[i - 1]).unit();
            let o = tn.cross(fwd).unit();
            for s in [-1.0, 1.0] {
                let r = interp(i as f64, &[0.0, 40.0], &[1.0, 0.45]);
                f.add(
                    Cone(
                        cc[i] + o * s * r * 0.55 + fwd * r * 0.6,
                        cc[i] + o * s * r * 0.85 + fwd * r * 1.1 + tn * 0.15,
                        0.26,
                        0.2,
                    ),
                    0.08,
                );
            }
        }
    }
}

fn arm(cfg: &Cfg, f: &mut Field, pts: &[V3], r0: f64, r1: f64, axis_pt: V3) {
    let m = 60;
    let cc = curve3(pts, m);
    let rr = linspace(0.0, 1.0, m).map(|t| interp(t, &[0.0, 0.15, 1.0], &[r0 * 1.25, r0, cfg.pick(r1, 0.6)])).collect::<Vec<_>>();
    f.add(
        limb(
            &[(0..m).step_by(4).map(|i| cc[i]).collect::<Vec<_>>(), vec![cc[cc.len() - 1]]].concat(),
            &rr.iter().copied().step_by(4).chain([rr[m - 1]]).collect::<Vec<_>>(),
            2,
        ),
        0.35,
    );
    if cfg.fdm {
        return;
    }
    let (mut s, mut last) = (0.0, -9.0);
    for i in 6..m - 2 {
        s += (cc[i] - cc[i - 1]).len();
        if (s - last) < 1.75 * rr[i] + 0.25 {
            continue;
        }
        last = s;
        let tn = (cc[i + 1] - cc[i - 1]).unit();
        let d = axis_pt - cc[i];
        let d = (d - tn * d.dot(tn)).unit();
        let b = tn.cross(d);
        for o in [-1.0, 1.0] {
            let n = (d + b * 0.62 * o).unit();
            let q = cc[i] + n * rr[i] * 0.98;
            f.add(Ring(q, n.unit(), rr[i] * 0.42, 0.2), 0.12);
            f.sub(Sphere(q + n * 0.2, rr[i] * 0.3), 0.04);
        }
    }
}

/// The foot: a ruffled skirt over the rim, the wrinkled sole, and the arms.
fn foot(cfg: &Cfg, f: &mut Field, seed: u64) {
    let n1 = Noise3::new(1.3, seed + 7);
    let half = cfg.pick(0.56, 0.86);
    let skirt = move |p: V3| {
        let q = v(p[0] - P.c[0], p[1] - P.c[1], p[2] - P.c[2]);
        let [u, vv, w] = P.r.inv(q).0;
        let (a, r) = (vv.atan2(u), (u * u + vv * vv).sqrt());
        let k = ((r - 3.4) / 3.0).clamp(0.0, 1.2);
        let wave = (8.0 * a + 0.9 * (2.0 * a).sin()).sin() + 0.35 * (13.0 * a + 1.0).sin();
        let mid = RIM + 0.75 - 1.5 * k.powi(2) + 0.6 * k.powf(1.6) * wave;
        let edge = 6.5 + 0.3 * (5.0 * a + 2.0).sin() + 0.2 * (8.0 * a).sin();
        let rad = cfg.pick(0.05, 0.0) * (34.0 * a).sin() * k.clamp(0.0, 1.0);
        let d = ((r - edge).max(0.0).powi(2) + (w - mid).powi(2)).sqrt() - half * (1.0 + cfg.pick(0.3, 0.4) * k.clamp(0.0, 1.0))
            + rad;
        d * 0.62
    };
    let c = P.p(v(0.0, 0.0, RIM));
    f.add(Func(skirt, c - v(8.2, 8.2, 4.0), c + v(8.2, 8.2, 4.0)), 0.25);
    f.add(Displace(P.ell(v(0.0, 0.0, RIM + 0.4), v(4.4, 4.4, 1.7), M3::ID), |p: V3| 0.22 * n1.at(p).abs() - 0.05, 0.25), 0.5);
    if !cfg.fdm {
        // sole: rings of suckers
        for (m, r) in [(1, 0.0), (6, 1.55), (10, 2.85)] {
            for j in 0..m {
                let t = 2.0 * PI * j as f64 / m as f64 + r;
                let Some(q) = f.surface_point(P.p(v(r * t.cos(), r * t.sin(), RIM - 1.0)), P.r.0[2], 6.0) else { continue };
                f.add(Ring(q, P.r.0[2].unit(), 0.5, 0.2), 0.12);
                f.sub(Sphere(q + P.r.0[2] * 0.2, 0.32), 0.06);
            }
        }
    }
    for (a, pts) in ARMS.iter().copied() {
        let t = a.to_radians();
        let (o, s) = (v(t.cos(), t.sin(), 0.0), v(-t.sin(), t.cos(), 0.0));
        let qq = pts.iter().copied().map(|V3([x, y, z])| P.p(o * x + s * y + v(0.0, 0.0, RIM + z))).collect::<Vec<_>>();
        arm(cfg, f, &qq, 0.92, 0.36, (qq[2] + qq[4]) / 2.0);
    }
}

/// The sixth arm has wound itself round the goblin's spear.
fn spear_arm(cfg: &Cfg, f: &mut Field) {
    let (a, b) = (v(9.0, 2.6, 7.0), v(10.0, -0.6, 21.0));
    let d = (b - a).unit();
    let r = cfg.pick(0.45, 0.58);
    f.add(yokai::rod(cfg, &[a, a * 0.5 + b * 0.5 + v(0.12, 0.0, 0.0), b], &[r, r, r], 6), 0.0);
    let mm = axes(d, SKEW);
    f.add(Cone(a, a - d * 0.7 + mm.0[0] * 0.2, r * 0.9, cfg.pick(0.3, 0.5)), 0.05);
    let ss = Local {
        c: b + d * 1.9,
        r: M3([d.cross(v(0.0, -1.0, 0.1)).unit(), d.cross(d.cross(v(0.0, -1.0, 0.1)).unit()), d]),
        s: 1.0,
    };
    let blade = move |p: V3| {
        // knapped leaf-shaped head
        let q = v(p[0] - ss.c[0], p[1] - ss.c[1], p[2] - ss.c[2]);
        let [x, y, z] = ss.r.inv(q).0;
        let w =
            interp(z, &[-2.2, -1.2, -0.6, 2.3], &[0.55, 1.2, 1.3, cfg.pick(0.3, 0.5)]) + cfg.pick(0.06, 0.0) * (6.5 * z).sin();
        let t = cfg.pick(0.74, 0.95);
        ((x.abs() * 0.42 + y.abs() - t * w.clamp(0.7, 1.0)) * 0.9).max((x.abs() - w).max(z.abs() - 2.4)) * 0.85
    };
    f.add(Func(blade, ss.c - V3::splat(3.0), ss.c + V3::splat(3.0)), 0.05);
    for z in [-0.1, 0.45, 1.0] {
        // lashing
        f.add(Ring(b - d * (0.6 - z * 0.7), (d + mm.0[0] * 0.15).unit(), r + 0.05, cfg.pick(0.24, 0.3)), 0.04);
    }
    let mut pts = vec![P.p(v(3.2, 0.6, RIM + 0.2)), P.p(v(6.0, 1.2, RIM + 1.0))];
    let m = a + d * 6.4;
    for i in 0..12 {
        let t = (150.0 - 58.0 * i as f64).to_radians();
        pts.push(
            m + d * (1.6 - 0.42 * i as f64)
                + (mm.0[0] * t.cos() + mm.0[1] * t.sin()) * (r + cfg.pick(0.5, 0.52) - 0.015 * i as f64),
        );
    }
    let cc = curve3(&pts, 90);
    f.add(
        limb(
            &(0..90).step_by(2).map(|i| cc[i]).collect::<Vec<_>>(),
            &linspace(0.0, 1.0, 45)
                .map(|t| interp(t, &[0.0, 0.09, 0.2, 1.0], &[1.1, 0.95, 0.72, cfg.pick(0.4, 0.58)]))
                .collect::<Vec<_>>(),
            1,
        ),
        0.06,
    );
}

/// Hand flat on the floor, fingers hooked into it.
fn hand(cfg: &Cfg, f: &mut Field, wr: V3, d: V3, s: f64) {
    let d = v(d[0], d[1], 0.0).unit();
    let sd = v(-d[1], d[0], 0.0);
    let c = wr + d * 0.8;
    f.add(Ellipsoid(c, v(0.95, 0.85, 0.52), M3([d, sd, v(0.0, 0.0, 1.0)])), 0.2);
    for i in 0..4 {
        let o = i as f64 - 1.5;
        let q = (d + sd * o * 0.26 * (if s > 0.0 { 1.0 } else { 1.0 })).unit();
        let b = c + d * 0.45 + sd * o * 0.5;
        let ln = [0.85, 1.1, 1.1, 0.8][i];
        f.add(
            yokai::rod(
                cfg,
                &[
                    b,
                    b + q * 0.75 * ln + v(0.0, 0.0, 0.5),
                    b + q * 1.5 * ln + v(0.0, 0.0, 0.1),
                    b + q * 1.75 * ln - v(0.0, 0.0, 0.45),
                ],
                &[cfg.pick(0.38, 0.54), cfg.pick(0.38, 0.54), 0.36, 0.33],
                5,
            ),
            0.05,
        );
    }
    let b = c - sd * s * 0.6;
    f.add(
        yokai::rod(
            cfg,
            &[b, b - sd * s * 0.7 + d * 0.3 + v(0.0, 0.0, 0.2), b - sd * s * 1.0 + d * 0.9 - v(0.0, 0.0, 0.3)],
            &[0.38, 0.36, 0.3],
            4,
        ),
        0.08,
    );
}

fn goblin(cfg: &Cfg, f: &mut Field) {
    f.add(Ellipsoid(v(0.0, 0.6, 1.1), v(3.4, 5.2, 1.5), M3::ID), 0.3);
    f.add(Ellipsoid(v(-0.9, -3.8, 1.3), v(3.3, 1.7, 1.4), M3::ID), 0.4); // shoulders
    // ragged tunic hem
    for (i, x) in linspace(-3.0, 3.0, 7).enumerate() {
        f.add(Cone(v(x * 0.8, 4.6, 1.0), v(x * 1.1, 6.6 + 0.5 * (i % 2) as f64, 0.45), 0.75, cfg.pick(0.4, 0.5)), 0.15);
    }
    // arms
    for (sh, el, wr, d, s) in [
        (v(-3.4, -3.9, 1.4), v(-7.3, -2.6, 2.0), v(-7.3, -5.0, 0.9), v(0.0, -1.0, 0.0), 1.0),
        (v(1.7, -4.1, 1.4), v(4.5, -5.0, 2.1), v(3.6, -7.1, 0.9), v(-0.05, -1.0, 0.0), -1.0),
    ] {
        f.add(limb(&[sh, sh * 0.5 + el * 0.5 + v(0.0, 0.0, 0.1), el], &[1.1, 0.95, 0.72], 6), 0.3);
        f.add(limb(&[el, el * 0.6 + wr * 0.4, wr], &[0.74, 0.84, 0.52], 6), 0.1);
        let vv = (wr - el).unit();
        for t in [0.45, 0.62, 0.8] {
            // rag wound round the forearm
            f.add(
                Ring(
                    el + (wr - el) * t,
                    (vv + v(0.2, 0.1, 0.25 * (-1.0_f64).powi((t * 10.0) as i32))).unit(),
                    0.66 - 0.18 * (t - 0.45),
                    cfg.pick(0.24, 0.32),
                ),
                0.1,
            );
        }
        hand(cfg, f, wr, d, s);
    }
    // legs: one flat on the floor, one kicked up
    for [hip, kn, an, toe] in [
        [v(-1.7, 4.2, 1.1), v(-4.6, 6.4, 1.0), v(-2.7, 8.2, 0.8), v(-4.6, 9.6, 0.6)],
        [v(1.7, 4.2, 1.1), v(3.4, 8.2, 1.0), v(4.3, 8.7, 4.6), v(4.9, 10.8, 5.4)],
    ] {
        f.add(limb(&[hip, hip * 0.5 + kn * 0.5 + v(0.0, 0.0, 0.2), kn], &[1.45, 1.25, 0.95], 6), 0.3);
        f.add(limb(&[kn, kn * 0.6 + an * 0.4, an], &[0.92, 0.98, 0.6], 6), 0.15);
        f.add(Ring(kn * 0.35 + an * 0.65, (an - kn).unit(), 0.72, cfg.pick(0.26, 0.34)), 0.12); // trouser cuff
        let d = (toe - an).unit();
        let sd = d.cross(an - kn).unit();
        f.add(limb(&[an - d * 0.45, an + d * 0.9, an + d * 1.6], &[0.62, 0.68, 0.72], 4), 0.15);
        for i in 0..3 {
            let o = (i as f64 - 1.0) * 0.55;
            f.add(
                yokai::rod(
                    cfg,
                    &[an + d * 1.5 + sd * o, an + d * 2.3 + sd * o * 1.35, an + d * 2.7 + sd * o * 1.4 - (an - kn).unit() * 0.25],
                    &[0.4, 0.42, 0.3],
                    4,
                ),
                0.06,
            );
        }
    }
}

/// Chin on the floor, face to the front: eyes popping, tongue out.
fn goblin_head(cfg: &Cfg, f: &mut Field) {
    let gg = Local { c: v(-2.3, -6.9, 2.15), r: rot(6.0, -10.0, -8.0), s: 1.12 };
    let mut ops = Vec::new();
    let lm = |q: Vec<V3>, r: Vec<f64>, n: usize| {
        limb(
            &q.iter().copied().map(|x| gg.p(x)).collect::<Vec<_>>(),
            &r.iter().copied().map(|x| (x * gg.s).max(cfg.pick(0.0, 0.46))).collect::<Vec<_>>(),
            n,
        )
    };
    ops.push(add(gg.ell(v(0.0, 0.3, 0.35), v(1.75, 1.7, 1.35), M3::ID), 0.3));
    ops.push(add(gg.ell(v(0.0, -0.7, -0.6), v(1.35, 1.15, 0.8), M3::ID), 0.35)); // jaw, squashed against the floor
    ops.push(add(lm(vec![v(0.0, 1.2, 0.0), v(0.5, 3.0, -0.4)], vec![1.1, 1.3], 3), 0.4));
    ops.push(sub(gg.ell(v(0.0, -1.7, -0.62), v(0.95, 0.9, 0.42), M3::ID), 0.12));
    for s in [-1.0, 1.0] {
        ops.push(sub(gg.ell(v(s * 0.72, -1.35, 0.5), v(0.62, 0.45, 0.5), M3::ID), 0.12));
        ops.push(add(gg.sphere(v(s * 0.72, -1.12, 0.5), 0.56), 0.03));
        ops.push(add(gg.sphere(v(s * 0.5, -1.62, 0.55), 0.17), 0.03)); // crossed pupils
        // brows up
        ops.push(add(
            lm(vec![v(s * 0.1, -1.6, 1.0), v(s * 0.75, -1.55, 1.35), v(s * 1.45, -0.95, 0.95)], vec![0.27, 0.34, 0.27], 5),
            0.12,
        ));
        ops.push(add(
            lm(vec![v(s * 0.35, -1.65, -0.05), v(s * 1.05, -1.35, -0.05), v(s * 1.45, -0.7, -0.5)], vec![0.25, 0.32, 0.3], 5),
            0.15,
        ));
        // ears, flung out
        let ee = Local { c: gg.p(v(s * 1.5, 0.1, 0.5)), r: gg.r * rot(0.0, s * -14.0, s * 10.0), s: 1.0 };
        ops.push(add(
            limb(
                &[ee.p(v(0.0, 0.0, 0.0)), ee.p(v(s * 1.5, 0.1, 0.25)), ee.p(v(s * 3.4, 0.6, 0.2))],
                &[0.8, 0.82, cfg.pick(0.42, 0.6)],
                6,
            ),
            0.15,
        ));
        if !cfg.fdm {
            ops.push(sub(
                limb(
                    &[ee.p(v(s * 0.4, -0.62, 0.05)), ee.p(v(s * 1.5, -0.72, 0.25)), ee.p(v(s * 2.5, -0.4, 0.25))],
                    &[0.26, 0.3, 0.1],
                    5,
                ),
                0.08,
            ));
        }
        // lower tusks
        ops.push(add(
            lm(vec![v(s * 0.62, -1.62, -0.95), v(s * 0.66, -1.75, -0.4)], vec![cfg.pick(0.24, 0.36), cfg.pick(0.16, 0.34)], 2),
            0.04,
        ));
    }
    // nose
    ops.push(add(lm(vec![v(0.0, -1.35, 0.55), v(0.0, -2.15, 0.2), v(0.02, -2.65, -0.12)], vec![0.34, 0.42, 0.42], 5), 0.12));
    for s in [-1.0, 1.0] {
        ops.push(add(gg.sphere(v(s * 0.36, -2.25, -0.08), 0.28), 0.1));
    }
    ops.push(add(
        lm(
            vec![v(0.1, -0.9, -0.75), v(0.2, -1.9, -0.8), v(0.5, -2.7, -1.35), v(0.75, -3.3, -1.6)],
            vec![0.45, 0.48, cfg.pick(0.5, 0.56), cfg.pick(0.42, 0.54)],
            5,
        ),
        0.04,
    ));
    let crop = gg.cuboid(v(0.0, 2.6, 2.6), v(4.0, 3.0, 2.0), 0.1, rot(28.0, 0.0, 0.0));
    // leather cap with a seam and a strap, knocked back
    ops.push(add(inside(gg.ell(v(0.0, 0.55, 0.55), v(1.95, 1.75, 1.5), M3::ID), move |p| crop.at(p)), 0.04));
    ops.push(add(
        lm(
            vec![v(-1.75, 0.0, 0.95), v(-1.0, -0.95, 1.42), v(0.0, -1.2, 1.6), v(1.0, -0.95, 1.42), v(1.75, 0.0, 0.95)],
            vec![0.27; 5],
            5,
        ),
        0.06,
    ));
    if !cfg.fdm {
        ops.push(add(lm(vec![v(0.0, -1.1, 1.65), v(0.0, 0.3, 2.08), v(0.0, 1.6, 1.75)], vec![0.2; 3], 5), 0.05));
    }
    f.apply_ops(&ops);
}

/// Round shield broken along a plank by the point, its halves tipped up either side.
fn shield(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let c = v(0.1, 1.0, 2.55);
    let half = cfg.pick(0.5, 0.72);
    let rr = 5.7_f64;
    for s in [-1.0, 1.0] {
        let ll = Local { c: c, r: rot(-5.0, 0.0, 0.0) * rot(0.0, -s * 17.0, 0.0) * rot(0.0, 0.0, 9.0), s: 1.0 };
        let loc = move |p: V3| {
            let q = v(p[0] - ll.c[0], p[1] - ll.c[1], p[2] - ll.c[2]);
            ll.r.inv(q).0
        };
        let split = move |p: V3| {
            // jagged break
            let [x, y, _] = loc(p);
            -s * x + 0.45 + cfg.pick(0.35, 0.2) * (modulo(1.3 * y + s, 2.0) - 1.0).abs() + 0.2 * (4.1 * y + s).sin()
        };
        let board = move |p: V3| {
            let [x, y, z] = loc(p);
            let r = x.hypot(y);
            let g = (modulo(x + 0.9, 1.8) - 0.9).abs(); // planks and their grain
            let gr = cfg.pick(0.05, 0.0) * (9.0 * x + 1.2 * (0.7 * y + 2.0 * ((x + 0.9) / 1.8).floor()).sin()).sin();
            let top = 0.22 * (1.0 - g / cfg.pick(0.16, 0.22)).clamp(0.0, 1.0) + gr;
            let dz = (z - 0.035 * (rr * rr - r * r) * 0.5).abs() - half + if z > 0.0 { top } else { 0.0 };
            dz.max(r - rr).max(split(p) * 0.8) * 0.8
        };
        f.add(Func(board, c - v(6.4, 6.4, 3.6), c + v(6.4, 6.4, 3.6)), 0.0);
        f.add(inside(Ring(c, ll.r.0[2].unit(), rr - 0.05, cfg.pick(0.52, 0.66)), split), 0.05);
        for t in linspace(-70.0, 70.0, 5) {
            // rivets
            let a = (if s > 0.0 { t } else { 180.0 + t }).to_radians();
            f.add(Sphere(ll.p(v(rr * a.cos(), rr * a.sin(), 0.5)), cfg.pick(0.3, 0.42)), 0.05);
        }
        // iron strap across the planks
        for y in [-2.6, 2.7] {
            f.add(ll.cuboid(v(s * 3.05, y, half + 0.3), v(1.95, 0.42, 0.24), 0.08, M3::ID), 0.05);
            for x in [1.7, 3.0, 4.2] {
                f.add(ll.sphere(v(s * x, y, half + 0.55), cfg.pick(0.22, 0.32)), 0.03);
            }
        }
        // splinters standing round the point
        for [y, ln] in [[-3.6, 1.2], [-2.0, 1.9], [0.2, 1.4], [2.0, 2.1], [3.7, 1.3]] {
            let a = ll.p(v(s * 1.0, y, 0.0));
            f.add(
                Cone(
                    a,
                    a + ll.r * v(-s * 0.35 * ln, rng.uniform(-0.4, 0.4), 0.95 * ln),
                    cfg.pick(0.45, 0.6),
                    cfg.pick(0.32, 0.54),
                ),
                0.1,
            );
        }
    }
}

fn floor(cfg: &Cfg, g: &mut Field, rng: &mut Rng, seed: u64) {
    let r_top = base_dims(25.0).2;
    g.add(yokai::ground(r_top, Style::Rocky, seed, 0.0, 1.0), 0.0);
    let n2 = Arc::new(Noise3::new(1.0, seed + 11));
    let rough = grain([(0.13, &n2)]);
    // slabs heaved up round the blow
    for (t, r, s) in [
        (-163.0_f64, 10.2_f64, 0.95_f64),
        (175.0, 9.0, 1.6),
        (150.0, 9.7, 1.2),
        (88.0, 10.3, 1.0),
        (12.0, 8.7, 1.7),
        (-12.0, 10.0, 1.1),
        (38.0, 9.8, 1.4),
    ] {
        let a = t.to_radians();
        let rr = rot(0.0, 0.0, t) * rot(rng.uniform(-10.0, 10.0), -24.0, rng.uniform(-22.0, 22.0));
        let c = v(r * a.cos(), r * a.sin(), 0.35);
        g.add(Displace(Cuboid(c, v(s, s * 1.15, 0.5), 0.08, rr), rough.clone(), 0.14), 0.08);
        g.add(
            Displace(
                Cuboid(c + rr * v(0.25, 0.1, 0.55), v(s * 0.7, s * 0.75, 0.35), 0.06, rr * rot(4.0, 0.0, 14.0)),
                rough.clone(),
                0.14,
            ),
            0.05,
        );
    }
    for t in [-170.0_f64, -122.0, -58.0, -28.0, 25.0, 100.0, 130.0] {
        // cracks running out from it
        let a = t.to_radians();
        let pts = [[3.0, 0.0], [5.5, 0.5], [7.5, -0.3], [9.3, 0.5], [11.2, 0.0]]
            .into_iter()
            .map(|[q, w]| v(q * a.cos() - w * a.sin(), q * a.sin() + w * a.cos(), 0.32))
            .collect::<Vec<_>>();
        g.sub(limb(&pts, &[0.42, 0.36, 0.3, 0.2], 3), 0.05);
    }
    // stalagmites at the back left, ringed by the drip that made them
    for [x, y, h, r] in [[-8.3, 3.6, 6.4, 1.55], [-9.6, 1.2, 3.2, 1.1], [-7.4, 6.2, 3.6, 1.15]] {
        let n2 = n2.clone();
        let p = v(x, y, -0.3);
        g.add(
            Displace(
                limb(
                    &[p, p + v(0.1, 0.0, h * 0.35), p + v(0.25, 0.1, h * 0.75), p + v(0.2, 0.1, h)],
                    &[r * 1.15, r * 0.85, r * 0.55, cfg.pick(0.36, 0.5)],
                    6,
                ),
                move |p: V3| 0.16 * n2.at(p) - 0.12 * (2.6 * p[2] + 0.8 * n2.at(p)).sin().abs(),
                0.3,
            ),
            0.3,
        );
        g.add(Ellipsoid(p + v(0.0, 0.0, 0.35), v(r * 1.6, r * 1.5, 0.4), M3::ID), 0.4);
    }
}

/// A smaller piercer that dropped as well and hit nothing: on its side, point chipped, looking put out.
fn young(cfg: &Cfg, g: &mut Field, rng: &mut Rng) {
    let mut ll = Local { c: v(7.9, -5.6, 1.75), r: axes(v(0.62, 0.72, 0.16).unit(), v(0.0, 0.0, 1.0)), s: 1.0 };
    if ll.r.0[1][2] < 0.0 {
        let [x, y, z] = ll.r.0;
        ll.r = M3([-x, -y, z]); // local y is up
    }
    g.add(
        limb(
            &[-3.6, -1.8, 0.2, 1.9].into_iter().map(|z| ll.p(v(0.0, 0.0, z))).collect::<Vec<_>>(),
            &[cfg.pick(0.4, 0.5), 0.95, 1.5, 1.75],
            5,
        ),
        0.1,
    );
    let m = cfg.choose(9, 7);
    for [w0, ln] in [[1.6, 2.2], [-0.1, 1.7]] {
        for j in 0..m {
            let a = 2.0 * PI * (j as f64 + rng.uniform(-0.2, 0.2)) / m as f64 + w0;
            let r = interp(w0, &[-1.8, 0.2, 1.9], &[0.95, 1.5, 1.75]);
            let r1 = interp(w0 - ln, &[-3.6, -1.8, 0.2], &[0.4, 0.95, 1.5]);
            let ln2;
            if a.sin() > 0.35 && w0 > 1.0 {
                ln2 = 0.9;
            } else {
                ln2 = ln;
            }
            let o = ll.r * v(a.cos(), a.sin(), 0.0);
            let z = ll.r.0[2];
            g.add(
                limb(
                    &[
                        ll.c + z * w0 + o * (r - 0.1),
                        ll.c + z * (w0 - ln2 * 0.5) + o * (r * 0.5 + r1 * 0.5 + 0.1),
                        ll.c + z * (w0 - ln2) + o * (r1 + 0.2),
                    ],
                    &[0.52, 0.46, cfg.pick(0.3, 0.45)],
                    4,
                ),
                0.12,
            );
        }
    }
    let mut d = ll.r * v(-0.55, 0.75, -0.15).unit();
    if d[1] > 0.0 {
        d = ll.r * v(0.55, 0.75, -0.15).unit();
    }
    let q = g.surface_point(ll.p(v(0.0, 0.0, -0.2)), d, 4.0);
    let q = q.map_or(ll.c + d * 1.6, |q| q);
    g.add(Sphere(q - d * 0.2, 0.82), 0.05);
    g.add(Ring(q + d * 0.05, d.unit(), 0.85, cfg.pick(0.26, 0.36)), 0.12);
    g.sub(Sphere(q + d * 0.78, 0.3), 0.04);
    let c = ll.p(v(0.0, 0.0, 2.1));
    g.add(ll.ell(v(0.0, 0.0, 2.0), v(1.9, 1.9, 0.6), M3::ID), 0.15);
    for j in 0..6 {
        // its own foot, curled in
        let a = 2.0 * PI * j as f64 / 6.0 + 0.3;
        let o = ll.r * v(a.cos(), a.sin(), 0.0);
        let z = ll.r.0[2];
        if (c + o * 2.4)[2] < 0.2 {
            continue;
        }
        g.add(
            yokai::rod(
                cfg,
                &[c + o * 1.2, c + o * 2.0 + z * 0.5, c + o * 1.9 + z * 1.4, c + o * 1.0 + z * 1.6],
                &[0.5, 0.48, 0.42, 0.33],
                5,
            ),
            0.1,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1150;
    let mut rng = Rng::new(seed);
    let mut f = yokai::new_field(cfg, 25.0, 30.0, 0.088);
    let mut g = yokai::new_field(cfg, 25.0, 9.0, 0.088);
    floor(cfg, &mut g, &mut rng, seed);
    young(cfg, &mut g, &mut rng);
    goblin(cfg, &mut g);
    shield(cfg, &mut g, &mut rng);
    goblin_head(cfg, &mut g);
    shell(cfg, &mut f, &mut rng, seed);
    face(cfg, &mut f, &mut rng);
    foot(cfg, &mut f, seed);
    spear_arm(cfg, &mut f);
    yokai::merge(&mut f, &g, 0.08);
    let m = yokai::finish(cfg, &mut f, 25.0, 0.0)?;
    let head_top = P.p(v(0.0, 0.0, RIM + 1.9))[2];
    figure(m, &[("head_top", head_top)])
}

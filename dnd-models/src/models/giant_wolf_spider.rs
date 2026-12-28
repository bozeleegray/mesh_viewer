//! Giant Wolf Spider (#1094), Medium, 25 mm base: a mother reared up over her burrow, her brood riding on her back.
use crate::bases::base_dims;
use crate::geom::{interp, linspace, rot, v, M3, UP, V3};
use crate::kits::monster::undead::skull_ops;
use crate::kits::place::finish;
use crate::kits::spider::{jointed_leg, leg_points, raised_leg, spines};
use crate::kits::undead::spline;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, rod, Cone, Displace, Ellipsoid, Field, Func, Local, Ring, Sphere, Tube};
use crate::union;
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;
use std::sync::Arc;

const DIAM: f64 = 25.0;
/// Radii of the abdomen.
const ABDOMEN: V3 = v(3.75, 4.7, 3.5);

/// Point given over the base top.
fn at(x: f64, y: f64, z: f64) -> V3 {
    v(x, y, base_dims(DIAM).1 + z)
}

/// Frame of the front body: +z out of the carapace, -y forward; reared, so the face looks up and ahead.
fn front() -> Local {
    Local { c: at(0.0, -1.5, 9.4), r: rot(-36.0, 0.0, 0.0), s: 1.0 }
}

fn abdomen() -> Local {
    Local { c: at(0.0, 4.6, 7.6), r: rot(6.0, 0.0, 0.0), s: 1.0 }
}

/// Carapace and abdomen, the spinnerets and the torn egg sac.
fn body(cfg: &Cfg, f: &mut Field) {
    let (c, a) = (front(), abdomen());
    let h2 = Noise3::new(0.75, 8);
    let amp = cfg.pick(0.1, 0.05);
    let fur = |p: V3| amp * (2.2 * h2.at(v(p[0] * 2.2, p[1] * 0.6, p[2] * 2.0))).clamp(-0.3, 1.0);
    f.add(
        union![0.7;
            c.ball(v(0.0, 0.0, 0.0), v(2.75, 3.3, 1.65)),
            c.ball(v(0.0, -2.0, 0.55), v(1.75, 1.7, 1.55)),
            c.ball(v(0.0, 0.2, -1.0), v(2.1, 2.6, 1.0))
        ],
        0.0,
    );
    f.add(Cone(c.p(v(0.0, 2.7, -0.4)), a.p(v(0.0, -3.9, -0.6)), 0.85, 0.95), 0.4);
    f.add(Displace(a.ball(V3::splat(0.0), ABDOMEN), fur, 0.15), 0.35);
    f.add(Displace(a.ball(v(0.0, 1.4, -0.5), v(3.6, 3.4, 3.2)), fur, 0.15), 0.8);
    // pale band down the carapace with dark, radiating stripes beside it
    let band = [v(0.0, -1.6, 1.75), v(0.0, 0.4, 1.38), v(0.0, 2.4, 0.8)].map(|q| c.p(q));
    f.add(Tube::new(&band, &[0.55, 0.62, 0.4], false), 0.2);
    for s in [-1.0, 1.0] {
        for t in [-0.75_f64, -0.2, 0.35, 0.9] {
            let ray = |e: f64| c.r * v(s * t.cos() * e, t.sin() * e, 1.0 - 0.5 * e);
            let pts: Vec<V3> =
                [0.75, 1.1, 1.5].into_iter().filter_map(|e| f.surface_point(c.p(v(0.0, 0.3, -0.2)), ray(e), 5.0)).collect();
            if pts.len() > 1 {
                f.sub(Tube::new(&pts, &vec![0.2; pts.len()], false), 0.12);
            }
        }
    }
    let q = a.p(v(0.0, 4.6, -1.3));
    for s in [-1.0, 1.0] {
        f.add(Cone(q + v(s * 0.45, -0.7, 0.0), q + v(s * 0.6, 0.55, -0.45), 0.55, 0.46), 0.12);
    }
    let sac = q + v(0.2, 1.1, -2.7);
    let silk = |p: V3| 0.11 * (5.0 * h2.at(p)).sin() * cfg.pick(1.0, 0.3);
    f.add(Displace(Sphere(sac, 1.95), silk, 0.15), 0.1);
    f.sub(union![0.1; Sphere(sac + v(1.0, 1.7, 0.9), 0.95), Sphere(sac + v(1.7, 1.0, 0.7), 0.75)], 0.08);
    for x in [-0.5, 0.45] {
        f.add(rod(q + v(x, 0.3, -0.2), sac + v(x * 1.4, 0.0, 1.6), cfg.pick(0.36, 0.52)), 0.2);
    }
}

/// Spread chelicerae with the fangs out, half-raised palps and eight eyes.
fn face(cfg: &Cfg, f: &mut Field) {
    let c = front();
    for s in [-1.0, 1.0] {
        let k = Local { c: c.p(v(s * 0.95, -3.2, -0.65)), r: c.r * rot(-24.0, s * 12.0, 0.0), s: 1.0 };
        f.add(k.ball(v(0.0, 0.0, -0.5), v(0.86, 0.9, 1.5)), 0.3);
        let a = k.p(v(s * 0.1, -0.35, -1.75));
        f.add(Sphere(a, 0.52), 0.15);
        let fang = spline(&[a, a + k.r * v(s * 0.25, -0.75, -0.55), a + k.r * v(-s * 0.1, -0.8, -1.45)], 5);
        let rs: Vec<f64> = linspace(0.44, cfg.pick(0.3, 0.5), fang.len()).collect();
        f.add(Tube::new(&fang, &rs, false), 0.05);
        let hip = c.p(v(s * 1.55, -2.5, -0.95));
        let palp = [v(0.0, 0.0, 0.0), v(0.9, -1.0, 0.7), v(1.6, -2.1, 1.2), v(1.5, -3.2, 0.3), v(1.2, -3.7, -0.7)];
        let palp = spline(&palp.map(|q| hip + v(s * q[0], q[1], q[2])), 5);
        let r = |u| interp(u, &[0.0, 0.3, 0.5, 0.75, 1.0], &[0.56, 0.52, 0.44, 0.52, cfg.pick(0.4, 0.54)]);
        f.add(Tube::new(&palp, &linspace(0.0, 1.0, palp.len()).map(r).collect::<Vec<_>>(), false), 0.12);
    }
    let hc = c.p(v(0.0, -1.9, 0.6));
    for (d, r) in
        [(v(0.3, -1.0, -0.12), 0.3), (v(0.85, -0.95, -0.06), 0.28), (v(0.48, -1.0, 0.62), 0.62), (v(0.95, -0.25, 1.0), 0.5)]
    {
        for s in [-1.0, 1.0] {
            let n = (c.r * v(s * d[0], d[1], d[2])).unit();
            let Some(p) = f.surface_point(hc, n, 4.0) else { continue };
            f.add(Sphere(p - n * r * 0.75, r * 1.25), 0.12);
            f.sub(Sphere(p + n * r * 0.25, r * 1.05), 0.05);
            f.add(Sphere(p - n * r * 0.25, cfg.r_feature(r)), 0.02);
        }
    }
}

/// Where a leg starts (y on the front body), its yaw and the change of it per joint, the lengths of its segments, and
/// their elevations; the feet of the rear pairs are on the ground.
struct Leg {
    y: f64,
    yaw: f64,
    step: f64,
    lens: [f64; 7],
    elevs: Vec<f64>,
    down: bool,
}

/// The eight legs, the front two pairs raised. Returns the joints of the left hind leg.
fn legs(cfg: &Cfg, f: &mut Field) -> Vec<V3> {
    let c = front();
    let ground = at(0.0, 0.0, 0.45)[2];
    let hair = Arc::new(Noise3::new(0.6, 14));
    let mut rng = Rng::new(4);
    let tip = cfg.pick(0.46, 0.56);
    let mut ops = Vec::new();
    let mut last = Vec::new();
    for s in [-1.0, 1.0] {
        let left = s > 0.0;
        for leg in [
            Leg {
                y: -1.7,
                yaw: if left { -58.0 } else { -50.0 },
                step: 5.0,
                lens: [0.8, 0.6, 3.6, 1.4, 3.2, 2.7, 1.5],
                elevs: vec![
                    15.0,
                    45.0,
                    if left { 74.0 } else { 64.0 },
                    if left { 58.0 } else { 46.0 },
                    if left { 46.0 } else { 24.0 },
                    if left { 30.0 } else { 52.0 },
                    if left { 8.0 } else { 34.0 },
                ],
                down: false,
            },
            Leg {
                y: -0.6,
                yaw: if left { -20.0 } else { -16.0 },
                step: -6.0,
                lens: [0.8, 0.6, 3.8, 1.3, 2.9, 2.7, 1.3],
                elevs: vec![
                    5.0,
                    35.0,
                    62.0,
                    30.0,
                    if left { 4.0 } else { 22.0 },
                    if left { -18.0 } else { 6.0 },
                    if left { -38.0 } else { -16.0 },
                ],
                down: false,
            },
            Leg {
                y: 0.7,
                yaw: 18.0,
                step: 4.0,
                lens: [0.8, 0.6, 3.9, 1.4, 3.0, 3.6, 1.5],
                elevs: vec![-12.0, 20.0, 50.0, 4.0, -36.0],
                down: true,
            },
            Leg {
                y: 1.8,
                yaw: 56.0,
                step: 3.0,
                lens: [0.8, 0.7, 4.3, 1.4, 3.6, 4.0, 1.6],
                elevs: vec![-14.0, 14.0, 42.0, 0.0, -34.0],
                down: true,
            },
        ] {
            let hip = c.p(v(s * 1.95, leg.y, -0.75));
            let mut lens = leg.lens;
            // shortened until it stays over the base
            let mut k = 1.0;
            let pts = loop {
                for j in 2..7 {
                    lens[j] = leg.lens[j] * k;
                }
                let pts = if leg.down {
                    leg_points(hip, s, leg.yaw, leg.step, &lens, &leg.elevs, ground)
                } else {
                    raised_leg(hip, s, leg.yaw, leg.step, &lens, &leg.elevs)
                };
                if pts.iter().all(|p| p[0].hypot(p[1]) <= 11.0) {
                    break pts;
                }
                k *= 0.97;
            };
            let mids = [(0.86, 0.5), (0.74, 0.5), (0.86, 0.4), (0.76, 0.5), (0.72, 0.35), (0.6, 0.3), (0.52, 0.3)]
                .map(|(r, t): (f64, f64)| (r.max(tip + 0.02), t));
            let rj = [0.8, 0.74, 0.68, 0.7, 0.66, 0.56, 0.5, tip];
            jointed_leg(&mut ops, &pts, &rj, &mids, &hair, cfg.pick(0.05, 0.0), cfg.pick(0.84, 0.95), 0.25);
            ops.push(add(Sphere(pts[7], tip * 1.12), 0.08));
            if !cfg.fdm {
                spines(cfg, &mut ops, pts[4], pts[5], |_| 0.6, &mut rng, &[-2.2, 2.2], 3, 0.62, (0.2, 0.85), 0.3);
                spines(cfg, &mut ops, pts[5], pts[6], |_| 0.5, &mut rng, &[-2.2, 2.2], 2, 0.55, (0.15, 0.7), 0.3);
            }
            last = pts;
        }
    }
    f.apply_ops(&ops);
    last
}

/// A spiderling on a surface at q with normal n: carapace, round abdomen and legs that lie along the surface.
fn spiderling(cfg: &Cfg, f: &mut Field, q: V3, n: V3, fwd: V3, s: f64) {
    let w = n.unit();
    let y = -fwd.perp(w);
    let l = Local { c: q, r: M3([y.cross(w), y, w]), s };
    f.add(l.ball(v(0.0, 0.55, 0.5), v(0.62, 0.72, 0.58)), 0.08);
    f.add(l.ball(v(0.0, -0.42, 0.38), v(0.48, 0.55, 0.45)), 0.08);
    let r = cfg.pick(0.3, 0.5);
    let angles: &[f64] = if cfg.fdm { &[-0.75, 0.6] } else { &[-1.0, -0.33, 0.33, 1.0] };
    for sx in [-1.0, 1.0] {
        for t in angles {
            let d = v(sx * t.cos(), t.sin(), 0.0);
            let (k, e) = (l.p(d * 0.85 + v(0.0, -0.25, 0.32)), l.p(d * 1.4 + v(0.0, -0.25, -0.15)));
            f.add(rod(l.p(v(0.0, -0.25, 0.25)), k, r), 0.04);
            f.add(rod(k, e, r), 0.1);
        }
    }
}

/// Spiderlings packed over the abdomen, one on the carapace and one on the left hind leg.
fn brood(cfg: &Cfg, f: &mut Field, leg: &[V3]) {
    let (c, a) = (front(), abdomen());
    let mut rng = Rng::new(17);
    let (s, gap) = (cfg.pick(1.0, 1.2), cfg.pick(2.05, 2.9));
    let mut places: Vec<(V3, V3)> = Vec::new();
    for _ in 0..900 {
        let d = rng.normal3(0.0, 1.0).unit();
        if d[2] < -0.1 || d[1] < -0.86 {
            continue;
        }
        let q = a.p(d.zip(ABDOMEN, |d, r| d * r));
        if places.iter().all(|p| (q - p.0).len() >= gap) {
            places.push((q, (a.r * d.zip(ABDOMEN, |d, r| d / r)).unit()));
        }
    }
    for (q, n) in places {
        let fwd = rng.normal3(0.0, 1.0) + v(0.0, -0.6, 0.5);
        spiderling(cfg, f, q + n * 0.05, n, fwd, s * rng.uniform(0.92, 1.08));
    }
    spiderling(cfg, f, c.p(v(1.0, 1.0, 1.42)), c.r * v(0.35, 0.15, 1.0), c.r * v(-0.25, -1.0, 0.0), s);
    let d = (leg[4] - leg[5]).unit();
    let n = d.cross(UP.cross(d));
    spiderling(cfg, f, leg[5] * 0.45 + leg[4] * 0.55 + n.unit() * 0.5, n, d, s);
}

/// Bare earth with her burrow, the boulder that carries her, and what lies round it.
fn ground(cfg: &Cfg, f: &mut Field, h: f64, r_top: f64) {
    let (n1, n2, n3) = (Noise2::new(3.2, 2), Noise2::new(1.1, 6), Noise2::new(0.5, 7));
    let hole = at(0.0, -5.6, 0.0);
    let earth = |p: V3| {
        let (x, y) = (p[0], p[1]);
        let r = x.hypot(y);
        let e = (x - hole[0]).hypot((y - hole[1]) * 1.1);
        let mound = 1.9 * (-((e - 3.0) / 1.5).powi(2)).exp() + 1.5 * (-((x / 3.2).powi(2) + ((y - 1.0) / 2.6).powi(2))).exp();
        let top = 0.35 + 0.22 * n1.at(x, y) + 0.12 * n2.at(x, y) + 0.05 * n3.at(x, y) + mound;
        let top = top - 0.55 * ((r - r_top + 1.0) / 0.9).clamp(0.0, 1.0).powi(2) * (1.0 + mound);
        let pit = ((2.3 - e) / 0.5).clamp(0.0, 1.0);
        (0.55 * (p[2] - h - (top * (1.0 - pit) - 0.45 * pit))).max(r - r_top - 1.0)
    };
    f.add(Func(earth, at(-r_top - 1.0, -r_top - 1.0, -0.7), at(r_top + 1.0, r_top + 1.0, 4.6)), 0.0);
    // boulder under the body, split into ledges
    let (n, n4) = (Noise3::new(1.5, 21), Noise3::new(0.55, 22));
    let ledges = |p: V3| {
        let w = n.at(p);
        let layer = (p[2] - h + 0.25 * p[0] + 0.7 * w) / 1.5;
        0.5 * w + 0.13 * n4.at(p) + 0.7 * (layer.rem_euclid(1.0) - 0.5).abs()
    };
    let rock = union![0.6;
        Ellipsoid(at(0.0, 1.2, 1.5), v(2.7, 2.5, 3.6), M3::ID),
        Ellipsoid(at(0.2, 0.8, 5.0), v(1.7, 1.6, 3.4), M3::ID)
    ];
    f.add(Displace(rock, ledges, 0.9), 0.35);
    // collar of twigs and pebbles, silk strands into the hole
    let mut rng = Rng::new(9);
    let m = cfg.choose(20, 13);
    for i in 0..m {
        let a = TAU * i as f64 / m as f64 + rng.uniform(-0.08, 0.08);
        let o = v(a.cos(), a.sin() / 1.1, 0.0);
        let c = hole + UP * 2.1 + o * 2.75;
        if i % 4 == 3 {
            f.add(Ellipsoid(c, v(0.85, 0.7, 0.62), rot(0.0, 0.0, rng.uniform(0.0, 180.0))), 0.08);
            continue;
        }
        let t = v(-a.sin(), a.cos(), rng.uniform(-0.25, 0.25));
        let t = (t + o * rng.uniform(-0.3, 0.3)).unit();
        let r = cfg.pick(rng.uniform(0.36, 0.46), 0.55);
        f.add(rod(c - t * 1.3, c + t * 1.3 + UP * rng.uniform(0.0, 0.5), r), 0.06);
    }
    let m = cfg.choose(12, 8);
    for i in 0..m {
        let a = TAU * (i as f64 + 0.5) / m as f64;
        let o = v(a.cos(), a.sin() / 1.1, 0.0);
        let strand = [(3.4, 2.0), (2.6, 2.65), (2.05, 1.4), (1.7, -0.3)].map(|(r, z)| hole + o * r + UP * z);
        let strand = spline(&strand, 4);
        f.add(Tube::new(&strand, &vec![cfg.pick(0.32, 0.5); strand.len()], false), 0.12);
    }
    // the last visitor
    f.apply_ops(&skull_ops(cfg, at(-6.6, -5.6, 2.25), rot(-14.0, 12.0, -30.0), 0.92, 10.0, !cfg.fdm).0);
    let (a, b) = (at(3.6, -9.4, 1.0), at(8.4, -0.9, 0.95));
    let d = (b - a).unit();
    let r = cfg.r_haft(0.5);
    f.add(Tube::new(&[a, (a + b) / 2.0 + UP * 0.1, b], &[r; 3], false), 0.08);
    let s = d.cross(UP).unit();
    f.add(Cone(b, b + d * 0.5, 0.75, 0.7), 0.08);
    f.add(Ellipsoid(b + d * 1.5, v(1.0, 1.75, 0.6), M3([s, d, s.cross(d)])), 0.1);
    for t in [-0.2, 0.25] {
        f.add(Ring(b + d * t, d, r + 0.05, 0.27), 0.05);
    }
    // grass
    let r = cfg.pick(0.36, 0.54);
    for (x, y) in [(-9.6, 2.4), (-6.8, 8.0), (7.8, 7.2), (-9.0, -1.4)] {
        for _ in 0..cfg.choose(6, 3) {
            let t = rng.uniform(0.0, 6.28);
            let o = v(t.cos(), t.sin(), 0.0);
            let tall = rng.uniform(2.0, 3.8);
            let p = at(x, y, 0.1) + o * 0.4;
            let blade = [p, p + o * 0.15 + UP * tall * 0.6, p + o * 0.95 + UP * tall];
            f.add(Tube::new(&blade, &[r * 1.1, r, r * 0.92], false), 0.12);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let (r, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(at(-r, -r, -0.7), at(r, r, 24.0), cfg.vox(0.11));
    ground(cfg, &mut f, h, r_top);
    body(cfg, &mut f);
    let leg = legs(cfg, &mut f);
    face(cfg, &mut f);
    brood(cfg, &mut f, &leg);
    // the tip of the raised front legs
    let nz = f.n[2];
    let layer = f.d.iter().enumerate().filter(|(_, d)| **d < 0.0).map(|(i, _)| i % nz).max().ok_or("empty field")?;
    let top = f.lo[2] + layer as f64 * f.h - h;
    figure(finish(cfg, f, DIAM)?, &[("top", top)])
}

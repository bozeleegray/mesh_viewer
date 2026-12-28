//! Roper, Large, 50 mm base: the stalagmite that was not one, hauling a halfling miner off the cave floor feet first into its maw.
use crate::bases::{Style, base_dims};
use crate::geom::{M3, V3, interp, linspace, modulo, rot, v};
use crate::kits::boned;
use crate::kits::common::{arange, arclen};
use crate::kits::limbs::{FlatCone, limb};
use crate::kits::monster::yokai;
use crate::kits::monster::yokai::{SKEW, axes, lay};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Ring, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const ZS: [f64; 10] = [0.0, 3.0, 8.0, 14.0, 20.0, 26.0, 31.0, 35.0, 38.5, 41.0];
const CX: [f64; 10] = [-2.6, -2.6, -2.5, -2.3, -2.0, -1.8, -1.9, -2.2, -2.6, -3.0];
const CY: [f64; 10] = [4.6, 4.5, 4.2, 3.4, 2.2, 0.6, -1.3, -3.4, -5.6, -7.4];
const RR: [f64; 10] = [11.6, 10.2, 9.5, 9.3, 8.4, 6.9, 5.0, 3.4, 2.1, 0.9];
const MAW_Z: f64 = 12.6;
const MAW_W: f64 = 6.7;
const MAW_H: f64 = 5.3;
const ANK: V3 = v(5.2, -11.6, 17.6);
const GRIP: V3 = v(18.2, -9.4, 0.0);
const PICK: V3 = v(-17.0, -8.0, 27.0);
fn at(z: f64, col: &[f64]) -> f64 {
    interp(z, &ZS, &col)
}

fn mid(z: f64) -> V3 {
    v(at(z, &CX), at(z, &CY), z)
}

fn column(cfg: &Cfg, f: &mut Field, seed: u64) {
    let (n1, n2, n3) = (Noise3::new(5.0, seed), Noise3::new(1.7, seed + 1), Noise3::new(0.6, seed + 2));
    let fn_ = move |p: V3| {
        let z = p[2].clamp(0.0, 41.0);
        let (x, y) = (p[0] - at(z, &CX), p[1] - at(z, &CY));
        let a = y.atan2(x);
        let big = n1.at(p);
        let r = at(z, &RR);
        let g = (r / 9.0).clamp(0.15, 1.1);
        let w = (5.5 * a + 0.9 * big + 0.05 * z).sin().abs(); // curtains of flowstone
        let flute = 1.0 * (w.powf(0.7) - 0.6);
        let t = z / 5.6 + 0.35 * (2.0 * a + 1.0).sin() + 0.5 * big; // drip ledges: swell downward, then cut back
        let s = t - t.floor();
        let ledge = (if s > 0.22 { (1.0 - s) / 0.78 } else { s / 0.22 }) - 0.5;
        let r = r + g * (0.75 * flute + 1.15 * ledge + 0.5 * big) + 0.16 * n2.at(p) + cfg.pick(0.1, 0.03) * n3.at(p);
        let d = (x * x + y * y).sqrt() - r;
        smax(d * 0.62, p[2] - 41.0, 0.8)
    };
    f.add(Func(fn_, v(-17.5, -13.0, -0.6), v(12.5, 19.0, 41.6)), 0.5);
    f.add(Sphere(mid(40.6), 1.0), 0.5);
}

/// Terraces of flowstone and the feet that creep out from under them.
fn skirt(f: &mut Field, rng: &mut Rng) {
    for i in 0..17 {
        let a = 2.0 * PI * i as f64 / 17.0 + rng.uniform(-0.08, 0.08);
        let d = v(a.cos(), a.sin(), 0.0);
        let c = v(-2.6, 4.6, 0.0) + d * 11.6;
        f.add(Ellipsoid(c + v(0.0, 0.0, 0.9), v(2.6, 1.5, 1.2), rot(0.0, 12.0, a.to_degrees())), 0.6);
        for q in [-0.5, 0.5] {
            // two blunt toes
            let e = rot(0.0, 0.0, q * 34.0) * d;
            f.add(
                limb(
                    &[
                        c + d * 1.4 + v(0.0, 0.0, 0.7),
                        c + d * 2.2 + e * 0.7 + v(0.0, 0.0, 0.75),
                        c + d * 2.4 + e * 1.7 + v(0.0, 0.0, 0.35),
                    ],
                    &[0.75, 0.68, 0.5],
                    4,
                ),
                0.15,
            );
        }
    }
}

/// Small stalactites under the drip ledges.
fn drips(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    for _ in 0..cfg.choose(80, 36) {
        let (z, a) = (rng.uniform(7.0, 32.0), rng.uniform(0.0, 2.0 * PI));
        let d = v(a.cos(), a.sin(), 0.0);
        if d[1] < -0.55 && z < 29.0 {
            // keep the face clear
            continue;
        }
        let o = mid(z);
        let (Some(p), Some(q)) = (f.surface_point(o, d, 14.0), f.surface_point(o - v(0.0, 0.0, 1.4), d, 14.0)) else { continue };
        if (p - q).dot(d) < 0.35 {
            continue;
        }
        let ll = rng.uniform(1.4, 3.0);
        let r = rng.uniform(0.5, 0.75);
        f.add(Cone(p - d * 0.45, p - d * 0.5 - v(0.0, 0.0, ll), r, cfg.pick(0.32, 0.5)), 0.3);
    }
}

fn maw(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let c = mid(MAW_Z);
    let mut pp = Vec::new();
    for t in linspace(0.0, 2.0 * PI, 29).take(28) {
        let (x, z) = (MAW_W * t.cos(), MAW_H * t.sin());
        let z = z + 0.09 * x * x * (if z > 0.0 { 0.35 } else { 0.0 }) - 0.06 * x * x; // corners pulled down
        let o = v(c[0] + x, 1.0, MAW_Z + z);
        let p = f.surface_point(o, v(0.0, -1.0, 0.0), 16.0);
        pp.push(p.unwrap_or(o + v(0.0, -4.0, 0.0)));
    }
    let n = pp.len();
    for _ in 0..3 {
        let y: Vec<f64> = pp.iter().map(|p| p[1]).collect();
        (0..n).for_each(|i| pp[i][1] = 0.5 * y[i] + 0.25 * (y[(i + n - 1) % n] + y[(i + 1) % n]));
    }
    f.add(limb(&[&pp[..], &pp[..1]].concat(), &vec![1.55; n + 1], 2), 0.7); // lip
    for i in 0..n {
        f.add(Sphere(pp[i] + v(rng.uniform(-0.3, 0.3), -0.75, rng.uniform(-0.3, 0.3)), rng.uniform(0.85, 1.25)), 0.35);
    }
    let mid = pp.iter().fold(V3::default(), |a, b| a + *b) / n as f64;
    f.sub(Ellipsoid(mid + v(0.0, -1.0, 0.0), v(MAW_W - 1.0, 5.2, MAW_H - 0.9), M3::ID), 0.5);
    f.sub(limb(&[mid, mid + v(0.0, 3.6, 0.0), mid + v(0.0, 6.4, -1.2)], &[4.4, 3.6, 2.0], 5), 0.5);
    for (y, r) in [(3.0, 4.2), (4.7, 3.6), (6.2, 2.8)] {
        // rings of the gullet
        f.add(Ring(mid + v(0.0, y, -0.12 * y), v(0.0, 1.0, 0.0).unit(), r, 0.55), 0.3);
    }
    // fangs: long ones on the lip, a second row behind
    for (row, (m, back, s)) in [(cfg.choose(18, 14), 0.15, 1.0), (cfg.choose(15, 10), 2.0, 0.72)].into_iter().enumerate() {
        for i in 0..m {
            let t = 2.0 * PI * (i as f64 + 0.5 * row as f64 + rng.uniform(-0.15, 0.15)) / m as f64;
            let j = t / (2.0 * PI) * n as f64;
            let p = pp[j as usize % n] * (1.0 - modulo(j, 1.0)) + pp[(j as usize + 1) % n] * modulo(j, 1.0);
            let inn = (mid - p).zip(v(0.5, 0.0, 1.0), |a, b| a * b).unit();
            let ll = s * (if t.sin().abs() > 0.5 { rng.uniform(3.4, 4.6) } else { rng.uniform(2.0, 2.6) });
            let b = p + inn * 0.5 + v(0.0, back - 0.4, 0.0);
            let r = (0.78 * s).max(cfg.pick(0.5, 0.72));
            f.add(
                limb(
                    &[b - inn * 0.7, b + inn * ll * 0.5 + v(0.0, -0.45, 0.0), b + inn * ll + v(0.0, 0.25, 0.0)],
                    &[r * 1.15, r * 0.8, cfg.pick(0.24, 0.42)],
                    5,
                ),
                0.12,
            );
        }
    }
    for x in [-3.6, 3.9] {
        // strings of slime at the corners
        let (a, b) = (mid + v(x, -0.4, 3.6), mid + v(x * 1.05, -0.4, -3.4));
        let r = cfg.pick(0.32, 0.55);
        f.add(limb(&[a, (a + b) * 0.5, b], &[r * 2.2, r, r * 2.2], 4), 0.25);
    }
}

fn eye(cfg: &Cfg, f: &mut Field, seed: u64) -> Result<()> {
    let z = 24.4;
    let n = v(0.1, -1.0, -0.12).unit();
    let p = f.surface_point(mid(z), n, 14.0).ok_or("no skin where p belongs")?;
    let c = p - n * 0.5;
    let r = 3.35;
    let ll = Local { c, r: M3([(-n).cross(v(0.0, 0.0, 1.0)).unit(), -n, (-n).cross(v(0.0, 0.0, 1.0)).cross(-n).unit()]), s: 1.0 };
    f.add(ll.ell(v(0.0, 1.2, 0.4), v(4.9, 3.0, 4.6), M3::ID), 1.0);
    f.add(ll.ell(v(0.0, 2.2, 4.6), v(5.4, 3.7, 3.4), M3::ID), 1.4); // swollen socket
    f.sub(Sphere(c - v(0.0, 0.3, 0.0), r + 0.35), 0.35);
    f.add(Sphere(c, r), 0.0);
    let look = v(0.36, -1.0, -0.02).unit(); // at its catch
    let mm = axes(look, v(1.0, 0.0, 0.0));
    f.sub(Ring(c + look * r * 0.8, look.unit(), r * 0.6, 0.17), 0.06); // edge of the iris
    f.add(Ellipsoid(c + look * r * 0.86, v(1.75, 1.75, 0.62), mm), 0.08);
    let up = (v(0.0, 0.0, 1.0) - look * look[2]).unit();
    let s = up.cross(look);
    f.sub(Ellipsoid(c + look * (r + 0.05), v(0.48, 1.45, 0.75), M3([s, up, look])), 0.06); // slit pupil
    if !cfg.fdm {
        // rays of the iris, veins of the white
        for i in 0..16 {
            let w = 2.0 * PI * i as f64 / 16.0;
            let d = s * w.cos() + up * w.sin();
            f.sub(Cone(c + look * r * 1.005 + d * 0.85, c + look * r * 0.965 + d * 1.5, 0.1, 0.1), 0.03);
        }
    }
    let lid = |q: f64, z0: f64, x: f64| ll.p(v(x, -((r + q).powi(2) - x * x - z0 * z0).max(0.1).sqrt(), z0));
    f.add(
        limb(
            &[lid(0.1, -0.6, -3.2), lid(0.15, -1.9, -2.0), lid(0.2, -2.5, 0.0), lid(0.15, -1.9, 2.0), lid(0.1, -0.6, 3.2)],
            &[0.8, 0.85, 0.95, 0.85, 0.8],
            6,
        ),
        0.25,
    );
    // bag below it
    f.add(
        limb(
            &[v(-3.6, -1.3, -2.6), v(-1.6, -2.6, -3.7), v(1.6, -2.6, -3.7), v(3.6, -1.3, -2.6)]
                .into_iter()
                .map(|q| ll.p(q))
                .collect::<Vec<_>>(),
            &[0.55, 0.75, 0.75, 0.55],
            5,
        ),
        0.4,
    );
    let mut rng = Rng::new(seed + 8);
    for q in [-1.0, 1.0] {
        // scowling brow: a shelf of broken slabs
        for (t, h) in [(0.0_f64, 3.6), (0.33, 4.6), (0.66, 5.2), (1.0, 4.2)] {
            let e = ll.p(v(q * (1.0 + 4.0 * t), -2.5 + 3.0 * t * t, 3.5 + 1.7 * t));
            let bb = ll.r * rot(rng.uniform(-14.0, 2.0), -q * 22.0 + rng.uniform(-9.0, 9.0), q * (8.0 + 34.0 * t));
            f.add(Cuboid(e, v(1.15, 1.6, 0.95), 0.3, bb), 0.22);
            // shard standing on it
            f.add(Cone(e + ll.r * v(0.0, 0.9, 0.2), e + ll.r * v(q * 0.35 * h, 0.12 * h, h), 1.25, cfg.pick(0.35, 0.55)), 0.35);
        }
    }
    weather(f, seed, c[2] + 3.9, 33.0, 0.2, 0.1);
    Ok(())
}

/// Roughens the front of the body between two heights like the rest of the stone.
fn weather(f: &mut Field, seed: u64, z0: f64, z1: f64, a1: f64, a2: f64) {
    let (n1, n2) = (Noise3::new(1.7, seed + 1), Noise3::new(0.6, seed + 2));
    f.map(|p, d| {
        let w = ((p[2] - z0) / 0.8).clamp(0.0, 1.0) * ((z1 - p[2]) / 0.8).clamp(0.0, 1.0) * ((2.0 - p[1]) / 2.0).clamp(0.0, 1.0);
        if w > 0.0 && d.abs() < 1.0 { d + w * (a1 * n1.at(p) + a2 * n2.at(p)) } else { d }
    });
}

/// Points of a helix round the axis d through c; start: direction from which it is entered.
fn coil(c: V3, d: V3, r: f64, turns: f64, pitch: f64, start: V3, n: usize) -> Vec<V3> {
    let d = d.unit();
    let u = start;
    let u = (u - d * u.dot(d)).unit();
    let vv = d.cross(u);
    linspace(0.0, 2.0 * PI * turns, (turns * n as f64) as usize + 1)
        .map(|t| c + d * pitch * t / (2.0 * PI) + (u * t.cos() + vv * t.sin()) * r)
        .collect::<Vec<_>>()
}

/// Point at length s of a line; `ll` are the lengths at its points.
fn along(line: &[V3], ll: &[f64], s: f64) -> V3 {
    let i = ll.partition_point(|l| *l < s).clamp(1, ll.len() - 1);
    line[i - 1].lerp(line[i], ((s - ll[i - 1]) / (ll[i] - ll[i - 1])).clamp(0.0, 1.0))
}

/// Ringed tendril; under: direction in which the suckers point from a place. The first point is the root. bare: length at the end without suckers.
fn tendril(cfg: &Cfg, f: &mut Field, pts: &[V3], r0: f64, r1: f64, under: &dyn Fn(V3) -> V3, pad: bool, bare: f64) {
    let r1 = r1.max(cfg.pick(0.62, 0.75));
    let qq = spline(pts, 6);
    let ll = arclen(&qq);
    let tt = ll[ll.len() - 1];
    let rad = |s: f64| r1 + (r0 - r1) * (1.0 - s / tt).powf(1.25);
    let at = |s: f64| along(&qq, &ll, s);
    f.add(Sphere(qq[0], r0 * 1.7), 1.0);
    let m = ((tt / 1.0) as usize).max(8);
    let ss = linspace(0.0, tt, m).collect::<Vec<_>>();
    f.add(
        limb(&ss.iter().copied().map(|s| at(s)).collect::<Vec<_>>(), &ss.iter().copied().map(|s| rad(s)).collect::<Vec<_>>(), 2),
        0.2,
    );
    let mut s = 1.2;
    while s < tt - 1.0 {
        // rings
        let r = rad(s);
        let t = (at(s + 0.2) - at(s - 0.2)).unit();
        f.add(Ring(at(s), t.unit(), r * 0.93, 0.13 * r + 0.13), 0.1);
        s += 0.62 * r + 0.42;
    }
    if !cfg.fdm {
        let mut s = 2.6;
        while s < tt - 0.8 - bare {
            // suckers
            let r = rad(s);
            let t = (at(s + 0.2) - at(s - 0.2)).unit();
            let u = under(at(s));
            let u = u - t * u.dot(t);
            if u.len() > 0.2 {
                let u = u.unit();
                let p = at(s) + u * r * 1.02;
                let q = (0.46 * r).max(0.36);
                f.add(Ellipsoid(p, v(q * 1.25, q * 1.25, q * 0.8), axes(u, SKEW)), 0.1);
                f.sub(Sphere(p + u * q * 0.95, q * 0.62), 0.05);
            }
            s += 1.05 * r + 0.55;
        }
    }
    if pad {
        // leaf-shaped pad with barbs
        let t = (qq[qq.len() - 1] - qq[qq.len() - 3]).unit();
        let e = qq[qq.len() - 1];
        let u = under(e);
        let u = (u - t * u.dot(t)).unit();
        let w = t.cross(u);
        let mm = M3([w, u, t]);
        f.add(Ellipsoid(e + t * 1.5, v(1.35, 0.72, 2.4), mm), 0.4);
        for i in 0..3 {
            for q in [-1.0, 1.0] {
                let b = e + t * (0.4 + 1.05 * i as f64) + w * q * (1.0 - 0.12 * i as f64);
                f.add(Cone(b, b + (w * q * 0.7 + t * 0.5 + u * 0.35) * 1.15, 0.45, cfg.pick(0.26, 0.55)), 0.15);
            }
        }
        f.add(Cone(e + t * 3.4, e + t * 4.7 + u * 0.3, 0.5, cfg.pick(0.28, 0.45)), 0.2);
    }
}

fn root(f: &Field, z: f64, deg: f64) -> Result<(V3, V3)> {
    let a = deg.to_radians();
    let d = v(a.cos(), a.sin(), 0.0);
    let p = f.surface_point(mid(z), d, 14.0).ok_or("no skin where p belongs")?;
    Ok((p - d * 0.6, d))
}

fn tendrils(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let up = v(0.0, 0.0, 1.0);
    // 1 round the miner's ankles
    let (p, d) = root(f, 20.5, -32.0)?;
    let w = v(-0.62, 0.22, 0.75).unit();
    tendril(
        cfg,
        f,
        &[
            vec![p, p + d * 3.6 + up * 3.2, p + d * 4.5 + v(1.4, -4.0, 4.4)],
            coil(ANK - w * 0.4, -w, 1.75, 2.0, 1.75, v(0.4, 0.3, 1.0), 8),
        ]
        .concat(),
        2.0,
        0.75,
        &|q| ANK - q,
        false,
        9.0,
    );
    // 2 holds the pickaxe up
    let (p, d) = root(f, 20.0, -152.0)?;
    let h = v(-0.35, -0.25, 1.0).unit();
    tendril(
        cfg,
        f,
        &[
            vec![p, p + d * 4.0 + up * 0.5, v(-18.2, -4.2, 20.0), v(-18.6, -5.4, 24.0)],
            coil(PICK - h * 1.6, h, 1.25, 2.0, 1.6, v(-0.3, 1.0, 0.0), 8),
        ]
        .concat(),
        2.0,
        0.72,
        &|q| PICK - q,
        false,
        8.0,
    );
    // 3 drawn back to strike
    let (p, d) = root(f, 26.0, 20.0)?;
    tendril(
        cfg,
        f,
        &[
            p,
            p + d * 4.0 + up * 2.0,
            v(12.4, 6.5, 32.0),
            v(14.0, 6.0, 38.0),
            v(12.8, 1.8, 43.0),
            v(10.5, -3.0, 42.6),
            v(9.4, -5.2, 39.8),
        ],
        1.9,
        0.72,
        &|q| v(8.0, -3.0, 34.0) - q,
        true,
        0.0,
    );
    // 4 wound round the stalagmite on its right
    let (p, d) = root(f, 14.5, 172.0)?;
    let s = v(-19.2, 5.0, 0.0);
    tendril(
        cfg,
        f,
        &[vec![p, p + d * 2.6 + up * 1.5, s + v(2.9, -0.6, 9.4)], coil(s + up * 7.4, -up, 2.35, 1.75, 2.2, v(1.0, -0.5, 0.0), 9)]
            .concat(),
        1.9,
        0.72,
        &|q| s + v(0.0, 0.0, q[2]) - q,
        false,
        0.0,
    );
    // 5 arched over the back
    let (p, d) = root(f, 25.0, 118.0)?;
    tendril(
        cfg,
        f,
        &[
            p,
            p + d * 4.0 + up * 3.4,
            v(-8.6, 13.6, 33.0),
            v(-12.4, 13.4, 36.4),
            v(-15.6, 11.4, 36.8),
            v(-17.0, 8.8, 33.8),
            v(-16.4, 8.6, 31.0),
        ],
        1.9,
        0.72,
        &|q| v(-10.0, 9.0, 28.0) - q,
        true,
        0.0,
    );
    // 6 along the floor, up over a rock
    let (p, d) = root(f, 9.5, 24.0)?;
    tendril(
        cfg,
        f,
        &[
            p,
            p + d * 3.6 + up * 0.6,
            v(14.2, 9.5, 4.6),
            v(17.8, 7.0, 1.1),
            v(20.0, 2.2, 0.9),
            v(18.6, -2.4, 0.9),
            v(15.0, -3.4, 1.1),
            v(13.4, -5.4, 1.4),
        ],
        1.9,
        0.72,
        &|_| -up,
        true,
        0.0,
    );
    Ok(())
}

/// Small gripping hand: d along the back of the hand, fingers curling toward palm.
fn hand(cfg: &Cfg, f: &mut Field, c: V3, d: V3, palm: V3) {
    let s = d.cross(palm);
    f.add(Ellipsoid(c + d * 0.5, v(0.85, 0.55, 0.95), M3([s, palm, d])), 0.15);
    let r = cfg.pick(0.33, 0.5);
    for i in 0..cfg.choose(4, 3) {
        let q = c + d * 1.0 + s * (i as f64 - cfg.pick(1.5, 1.0)) * cfg.pick(0.5, 0.65);
        f.add(limb(&[q, q + d * 0.8 + palm * 0.25, q + d * 1.1 + palm * 1.0], &[r, r, r * 0.9], 3), 0.05);
    }
    f.add(limb(&[c + d * 0.2, c + d * 0.7 + palm * 0.8 - s * 0.6], &[r, r], 2), 0.08);
}

/// Big hairy halfling foot; d: down the shin, toe: where the toes point.
fn foot(cfg: &Cfg, f: &mut Field, an: V3, d: V3, toe: V3) {
    let toe = (toe - d * toe.dot(d)).unit();
    let s = toe.cross(d);
    let mm = M3([s, toe, d]);
    f.add(Ellipsoid(an + d * 0.7 + toe * 1.1, v(0.95, 2.1, 0.62), mm), 0.4);
    f.add(Ellipsoid(an + d * 0.5 - toe * 0.4, v(0.82, 0.9, 0.85), mm), 0.3);
    f.add(Ellipsoid(an + d * 0.8 + toe * 2.4, v(1.15, 0.8, 0.52), mm), 0.3);
    for (i, x) in cfg.choose(&[-0.85, -0.35, 0.1, 0.5, 0.88][..], &[-0.75, 0.05, 0.75]).iter().copied().enumerate() {
        let r = cfg.pick([0.46, 0.36, 0.34, 0.32, 0.3][i], 0.5);
        f.add(Sphere(an + d * 0.75 + toe * (3.25 - 0.14 * i as f64) + s * x, r), 0.06);
    }
    for (x, y) in [(-0.35, 0.7), (0.3, 1.0), (-0.1, 1.6)] {
        // tuft on the instep
        let b = an + s * x + toe * y + d * 0.2;
        f.add(Cone(b, b - d * 0.35 + toe * 0.75, 0.36, 0.26), 0.08);
    }
}

fn miner(cfg: &Cfg, f: &mut Field, seed: u64) {
    let (hip, sh) = (v(10.0, -12.6, 12.8), v(13.8, -13.6, 8.9));
    let ax = (sh - hip).unit();
    let back = (v(0.35, -0.25, 1.0) - ax * v(0.35, -0.25, 1.0).dot(ax)).unit(); // belly down
    let mut side = ax.cross(back); // toward -y or +y
    if side[1] > 0.0 {
        side = -side; // side: toward the viewer
    }
    let mm = M3([side, back, ax]);
    // stalagmite he holds on to
    stalagmite(f, GRIP[0], GRIP[1], 10.6, 2.3, 3, false, &[-0.6, 0.2]);
    // tunic and breeches
    f.add(limb(&[hip - ax * 0.6, (hip + sh) / 2.0, sh - ax * 0.2], &[2.15, 1.95, 2.05], 6), 0.3);
    f.add(Ellipsoid(sh - ax * 0.5, v(2.75, 1.5, 1.5), mm), 0.5);
    f.add(Ellipsoid(hip - ax * 0.4, v(2.35, 1.9, 1.9), mm), 0.5);
    for (i, t) in [0.35, 0.52, 0.7, 0.86].into_iter().enumerate() {
        // folds of the stretched shirt
        let c = hip + (sh - hip) * t;
        f.add(Ring(c, (ax + side * (if i % 2 == 1 { 0.35 } else { -0.35 })).unit(), 1.93, 0.27), 0.22);
    }
    f.add(Ring(hip + ax * 0.9, ax.unit(), 2.0, cfg.pick(0.42, 0.55)), 0.08); // belt
    f.add(Cuboid(hip + ax * 0.9 + (side - back * 0.5).unit() * 2.1, v(0.65, 0.35, 0.65), 0.12, mm), 0.05);
    f.add(Ellipsoid(hip + ax * 1.1 + (side + back * 0.7).unit() * 2.6, v(0.95, 0.9, 1.15), mm), 0.15); // pouch
    // legs: the near one caught, the other kicking
    for (q, kn, an, toe) in [
        (-0.5, v(8.6, -11.2, 17.0), ANK, v(-0.3, -0.8, 0.8)),
        (1.0, v(7.4, -16.4, 13.6), v(4.0, -17.2, 10.2), v(-0.6, -0.5, 0.6)),
    ] {
        let h = hip - ax * 0.9 + side * q;
        f.add(limb(&[h, (h + kn) / 2.0, kn], &[1.6, 1.4, 1.15], 5), 0.35);
        let d = (an - kn).unit();
        f.add(limb(&[kn, kn + d * 1.7], &[1.2, 1.12], 3), 0.15);
        f.add(Ring(kn + d * 1.8, d.unit(), 0.95, cfg.pick(0.38, 0.5)), 0.1); // breeches cuff
        f.add(limb(&[kn + d * 1.4, kn + d * 2.4, an], &[0.95, 1.0, 0.72], 4), 0.1);
        for e in [0.3, 0.75] {
            // creases at the knee
            f.add(Ring(kn + d * e, (d + side * 0.3).unit(), 1.08, 0.24), 0.15);
        }
        if q < 0.0 {
            f.add(limb(&[an, an + d * 2.0], &[0.75, 0.8], 2), 0.1);
        }
        foot(cfg, f, an + d * (if q < 0.0 { 1.5 } else { 0.0 }), d, toe);
    }
    // arms round the stalagmite
    for (q, el, wr, pm) in [
        (1.0, v(17.4, -14.6, 6.9), v(19.8, -11.9, 6.3), v(-0.7, 0.75, 0.0)),
        (-1.0, v(14.3, -9.8, 7.6), v(16.6, -7.5, 7.8), v(0.6, -0.9, 0.0)),
    ] {
        let s0 = sh + side * q * 1.9 - ax * 0.2;
        f.add(limb(&[s0, (s0 + el) / 2.0, el], &[1.2, 1.1, 0.95], 5), 0.35);
        f.add(limb(&[el, el * 0.55 + wr * 0.45], &[0.98, 1.0], 3), 0.15);
        let d = (wr - el).unit();
        f.add(Ring(el * 0.5 + wr * 0.5, d.unit(), 0.85, cfg.pick(0.36, 0.5)), 0.08); // rolled sleeve
        f.add(limb(&[el * 0.5 + wr * 0.5, wr], &[0.8, 0.66], 3), 0.08);
        let pm = pm.unit();
        let g = (v(pm[1], -pm[0], 0.0) * (if d.dot(v(pm[1], -pm[0], 0.0)) > 0.0 { 1.0 } else { -1.0 }) + pm * 0.35).unit();
        let pm = (pm - g * pm.dot(g)).unit();
        hand(cfg, f, wr, g, pm);
    }
    // head, thrown up and toward the viewer, yelling
    let hc = sh + ax * 1.0 + back * 2.7 + side * 0.4;
    f.add(limb(&[sh, hc], &[1.15, 1.0], 3), 0.3);
    let face = v(0.12, -1.0, 0.12).unit();
    let hh = boned::facing(hc, face, 1.0, v(0.45, -0.1, 1.0), 0.0);
    let mut ops = vec![
        add(hh.ell(v(0.0, 0.15, 0.35), v(1.72, 1.75, 1.75), M3::ID), 0.2),
        add(hh.ell(v(0.0, -0.4, -0.75), v(1.35, 1.25, 1.35), M3::ID), 0.4),
        add(hh.ell(v(0.0, -0.75, -1.55), v(0.85, 0.85, 0.6), M3::ID), 0.3),
    ];
    for q in [-1.0, 1.0] {
        // cheek brows, raised in the middle pointed ear
        ops.push(add(hh.ell(v(q * 0.88, -1.25, -0.45), v(0.6, 0.5, 0.5), M3::ID), 0.2));
        ops.push(sub(hh.ell(v(q * 0.66, -1.72, 0.22), v(0.44, 0.36, 0.34), M3::ID), 0.12));
        ops.push(add(hh.sphere(v(q * 0.64, -1.38, 0.2), 0.36), 0.03));
        ops.push(add(hh.cone(v(q * 0.3, -1.68, 0.78), v(q * 1.05, -1.3, 0.62), 0.28, 0.24), 0.1));
        ops.push(add(hh.ell(v(q * 1.75, 0.0, -0.05), v(0.32, 0.62, 0.75), rot(0.0, 0.0, q * 20.0)), 0.12));
        ops.push(add(hh.cone(v(q * 1.8, 0.2, 0.3), v(q * 2.15, 0.45, 1.15), 0.36, cfg.pick(0.26, 0.4)), 0.12));
    }
    ops.push(add(hh.cone(v(0.0, -1.6, 0.25), v(0.0, -2.0, -0.28), 0.27, 0.4), 0.12));
    ops.push(sub(hh.ell(v(0.0, -1.75, -1.12), v(0.62, 0.8, 0.62), M3::ID), 0.12));
    ops.push(add(hh.ell(v(0.0, -1.05, -1.5), v(0.4, 0.5, 0.25), M3::ID), 0.08));
    f.apply_ops(&ops);
    let mut rng = Rng::new(seed + 3);
    for _ in 0..cfg.choose(46, 26) {
        // curls
        let (w, vv) = (rng.uniform(-0.25, PI + 0.25), rng.uniform(-0.3, 1.45));
        let n = v(w.cos() * vv.cos(), w.sin() * vv.cos(), vv.sin());
        if n[1] < 0.05 && n[2] < 0.6 {
            continue;
        }
        f.add(hh.sphere(n.zip(v(1.7, 1.75, 1.75), |a, b| a * b) + v(0.0, 0.15, 0.4), rng.uniform(0.42, 0.62)), 0.06);
    }
    // neckerchief and braces
    f.add(Ring(sh + ax * 0.75 + back * 0.6, (ax + back * 0.8).unit(), 1.15, cfg.pick(0.45, 0.55)), 0.1);
    for q in [-1.0, 1.0] {
        let pp = [0.15, 0.4, 0.65, 0.9]
            .into_iter()
            .map(|t| f.surface_point(hip + (sh - hip) * t + side * q * 0.9, back, 5.0))
            .collect::<Vec<_>>();
        let pp = pp.into_iter().flatten().collect::<Vec<_>>();
        if pp.len() > 1 {
            f.add(limb(&pp, &vec![cfg.pick(0.34, 0.5); pp.len()], 4), 0.06);
        }
    }
}

fn pickaxe(cfg: &Cfg, f: &mut Field) {
    let h = v(-0.35, -0.25, 1.0).unit();
    let (a, b) = (PICK - h * 6.4, PICK + h * 5.6);
    f.add(limb(&[a, PICK, b + h * 1.0], &[cfg.pick(0.62, 0.7), cfg.pick(0.5, 0.62), cfg.pick(0.62, 0.7)], 4), 0.05);
    let s = h.cross(v(0.25, 1.0, 0.2)).unit();
    f.add(Cuboid(b, v(1.0, 0.85, 0.9), 0.2, M3([s, h.cross(s), h])), 0.08);
    f.add(limb(&[b, b + s * 3.0 - h * 0.35, b + s * 5.6 - h * 1.7], &[0.85, 0.7, cfg.pick(0.32, 0.5)], 6), 0.1);
    f.add(limb(&[b, b - s * 2.6 - h * 0.25], &[0.85, 0.7], 5), 0.1);
    f.add(
        FlatCone::new(b - s * 2.2 - h * 0.2, b - s * 4.6 - h * 1.1, 0.75, 1.15, cfg.pick(0.75, 1.15), h.cross(s)).rounded(0.2),
        0.15,
    );
}

/// Dripstone: stacked drip skirts with fluted sides and a worn dimple at the tip.
fn stalagmite(f: &mut Field, x: f64, y: f64, h: f64, r: f64, seed: u64, broken: bool, tilt: &[f64]) {
    let n1 = Noise3::new(1.6, seed + 900);
    let fn_ = move |p: V3| {
        let t = (p[2] / h).clamp(0.0, 1.0);
        let q = ((p[0] - x - tilt[0] * t).powi(2) + (p[1] - y - tilt[1] * t).powi(2)).sqrt();
        let a = (p[1] - y - tilt[1] * t).atan2(p[0] - x - tilt[0] * t);
        let k = p[2] / (0.42 * r + 1.1) + 0.12 * (2.0 * a + seed as f64).sin() + 0.15 * n1.at(p);
        let s = k - k.floor();
        let led = (if s > 0.25 { (1.0 - s) / 0.75 } else { s / 0.25 }) - 0.5;
        let rr = r * (1.12 - (if broken { 0.35 } else { 0.68 }) * t.powf(0.8))
            + 0.24 * r.powf(0.7) * led
            + 0.09 * (7.0 * a + seed as f64).sin()
            + 0.1 * n1.at(p);
        let d = (q - rr) * 0.7;
        let top = p[2] - h
            + (if broken { 0.35 * (p[0] - x) + 0.2 * (p[1] - y) + 0.3 * n1.at(v(3.0 * p[0], 3.0 * p[1], p[2])) } else { 0.0 });
        smax(d, top, if broken { 0.1 } else { 0.6 })
    };
    let e = r * 1.6 + 1.0;
    f.add(Func(fn_, v(x - e, y - e, -0.6), v(x + e, y + e, h + (if broken { 1.6 } else { 0.4 }))), 0.5);
    if !broken {
        f.sub(Sphere(v(x + tilt[0], y + tilt[1], h + 0.15), 0.42), 0.15);
    }
    f.add(Ellipsoid(v(x, y, 0.0), v(r * 1.7, r * 1.7, 0.75), M3::ID), 0.6); // apron on the floor
}

fn cave(f: &mut Field) {
    stalagmite(f, -19.2, 5.0, 14.5, 2.4, 11, false, &[0.0, 0.0]);
    stalagmite(f, -16.8, 11.8, 6.4, 1.7, 12, false, &[0.0, 0.0]);
    stalagmite(f, 10.8, 17.6, 9.6, 2.2, 13, true, &[0.0, 0.0]);
    stalagmite(f, 14.6, 15.4, 4.6, 1.4, 14, false, &[0.0, 0.0]);
    stalagmite(f, 5.0, 21.0, 5.4, 1.5, 15, false, &[0.0, 0.0]);
    stalagmite(f, -20.6, -3.2, 4.4, 1.3, 16, false, &[0.0, 0.0]);
    stalagmite(f, 21.4, -7.2, 3.8, 1.2, 17, false, &[0.0, 0.0]);
    f.add(limb(&[v(15.6, 18.4, 0.9), v(14.3, 19.4, 0.8)], &[1.0, 0.8], 3), 0.1); // the piece that broke off
}

/// Rimstone pool with the rings of a falling drop.
fn pool(cfg: &Cfg, f: &mut Field) {
    let c = v(-14.2, -14.4, 0.0);
    let fn_ = move |p: V3| {
        let (x, y) = (p[0] - c[0], p[1] - c[1]);
        let a = y.atan2(x);
        let q = ((x / 1.2).powi(2) + (y / 0.95).powi(2)).sqrt();
        let r = 4.0 + 0.32 * (4.5 * a).sin().abs() + 0.2 * (2.0 * a + 1.0).sin();
        let rim = 1.0 * (-((q - r) / cfg.pick(0.45, 0.6)).powi(2)).exp() + 0.45 * (-((q - r - 1.0) / 0.5).powi(2)).exp();
        let water = 0.28
            + cfg.pick(0.1, 0.14)
                * (4.4 * ((x + 0.6).powi(2) + (y - 0.3).powi(2)).sqrt()).cos()
                * (-0.32 * ((x + 0.6).powi(2) + (y - 0.3).powi(2)).sqrt()).exp();
        (p[2] - (if q < r { water.max(rim) } else { rim })) * 0.6
    };
    f.sub(Ellipsoid(c + v(0.0, 0.0, 0.9), v(4.6, 3.7, 0.85), M3::ID), 0.2);
    f.add(Func(fn_, c - v(6.6, 5.4, 0.6), c + v(6.6, 5.4, 1.4)), 0.12);
}

fn lantern(cfg: &Cfg, f: &mut Field) {
    let rr = rot(0.0, 78.0, 25.0);
    let ll = Local { c: v(7.6, -20.0, 1.55), r: rr, s: 1.0 };
    f.add(ll.ell(v(0.0, 0.0, 0.0), v(1.15, 1.15, 1.35), M3::ID), 0.05); // glass
    for z in [-1.35, 1.35] {
        f.add(ll.cone(v(0.0, 0.0, z - 0.2), v(0.0, 0.0, z + 0.2), 1.15, 1.15), 0.05);
    }
    f.add(ll.cone(v(0.0, 0.0, 1.7), v(0.0, 0.0, 2.5), 0.9, 0.5), 0.08);
    for i in 0..4 {
        let w = PI * (i as f64 + 0.5) / 2.0;
        f.add(
            ll.cone(
                v(1.25 * w.cos(), 1.25 * w.sin(), -1.3),
                v(1.25 * w.cos(), 1.25 * w.sin(), 1.3),
                cfg.pick(0.3, 0.45),
                cfg.pick(0.3, 0.45),
            ),
            0.05,
        );
    }
    f.add(Ring(ll.p(v(0.0, 0.0, 3.1)), (rr * v(0.35, 1.0, 0.0)).unit(), 0.95, cfg.pick(0.33, 0.5)), 0.08);
}

fn meals(cfg: &Cfg, f: &mut Field) {
    for [x, y, a, s] in [
        [-6.0_f64, -13.5_f64, 20.0_f64, 2.3_f64],
        [-1.6, -16.4, 120.0, 2.6],
        [2.4, -13.0, 160.0, 2.2],
        [-5.4, -18.6, 75.0, 2.0],
        [1.6, -20.2, 35.0, 2.2],
        [4.6, -16.6, 100.0, 1.9],
        [-9.0, -10.6, 130.0, 1.9],
    ] {
        let d = v(a.to_radians().cos(), a.to_radians().sin(), 0.0) * s;
        boned::long_bone(cfg, f, lay(f, x + d[0], y + d[1], 0.25, 4.0), lay(f, x - d[0], y - d[1], 0.25, 4.0), 0.55, 0.06, false);
    }
    boned::skull(cfg, f, &boned::facing(v(-3.4, -14.6, 1.75), v(-0.25, -1.0, 0.2), 1.0, v(0.0, 0.0, 1.0), 18.0));
    boned::skull(cfg, f, &boned::facing(v(-7.6, -20.4, 1.6), v(0.5, -1.0, 0.35), 0.95, v(0.0, 0.0, 1.0), -28.0));
    for i in 0..3 {
        // ribs still standing
        let x = 0.4 + 1.6 * i as f64;
        f.add(
            limb(
                &[v(x, -18.6, 0.0), v(x + 0.2, -18.9, 2.2), v(x + 0.5, -17.7, 3.4 - 0.3 * i as f64)],
                &[0.55, 0.48, cfg.pick(0.34, 0.5)],
                5,
            ),
            0.1,
        );
    }
}

/// A climber's piton in its back, the rope hanging from it.
fn piton(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let o = mid(24.0);
    let d = v(0.35, 1.0, 0.12).unit();
    let p = f.surface_point(o, d, 14.0).ok_or("no skin where p belongs")?;
    f.add(Cone(p - d * 1.0, p + d * 1.3, 0.55, 0.55), 0.1);
    f.add(Ring(p + d * 1.8, v(1.0, -0.3, 0.1).unit(), 0.85, cfg.pick(0.4, 0.52)), 0.06);
    let r = cfg.pick(0.5, 0.6);
    let mut pp = vec![p + d * 1.8 + v(0.0, 0.0, -0.8)];
    for z in arange(21.0, 3.0, -1.5).collect::<Vec<_>>() {
        // rope lies on the stone
        let o = mid(z);
        let q = f.surface_point(o, d, 14.0).ok_or("no skin where q belongs")?;
        pp.push(q + d * r * 0.55 + v(0.35 * z.sin(), 0.0, 0.0));
    }
    for _ in 0..2 {
        let y: Vec<f64> = pp.iter().map(|p| p[1]).collect();
        (1..pp.len() - 1).for_each(|i| pp[i][1] = y[i].max(0.5 * (y[i - 1] + y[i + 1])));
    }
    f.add(limb(&pp, &vec![r; pp.len()], 4), 0.05);
    let qq = spline(&pp, 8);
    let ll = arclen(&qq);
    if !cfg.fdm {
        // strands
        for s in arange(0.5, ll[ll.len() - 1], 0.62).collect::<Vec<_>>() {
            let c = along(&qq, &ll, s);
            let t = (along(&qq, &ll, s + 0.2) - along(&qq, &ll, s - 0.2)).unit();
            f.add(Ring(c, (t + v(0.7, 0.0, 0.0)).unit(), r * 0.78, 0.24), 0.04);
        }
    }
    for j in [4, 8] {
        // climbing knots
        f.add(Ellipsoid(pp[j], v(0.95, 0.85, 0.8), M3::ID), 0.12);
    }
    f.add(Sphere(pp[pp.len() - 1], 0.85), 0.1);
    f.add(Cone(pp[pp.len() - 1], pp[pp.len() - 1] + v(0.1, 0.3, -1.3), 0.5, 0.7), 0.1);
    Ok(())
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 9393;
    let diam = 50.0;
    let (rr, _, _) = base_dims(50.0);
    let mut rng = Rng::new(seed);
    let mut f = yokai::new_field(cfg, diam, 46.5, cfg.pick(0.105, 0.13));
    f.add(yokai::ground(rr, Style::Rocky, seed, 0.0, 1.0), 0.0);
    column(cfg, &mut f, seed);
    skirt(&mut f, &mut rng);
    drips(cfg, &mut f, &mut rng);
    let head_top = f.surface_point(mid(39.0), v(0.0, 0.0, 1.0), 8.0).ok_or("no tip")?[2];
    maw(cfg, &mut f, &mut rng);
    weather(&mut f, seed, 3.0, 31.0, 0.12, 0.1);
    eye(cfg, &mut f, seed)?;
    cave(&mut f);
    pool(cfg, &mut f);
    piton(cfg, &mut f)?;
    meals(cfg, &mut f);
    lantern(cfg, &mut f);
    miner(cfg, &mut f, seed);
    pickaxe(cfg, &mut f);
    tendrils(cfg, &mut f)?;
    f.map(|_, d| d - cfg.pick(0.0, 0.035)); // a little thicker all over in FDM
    figure(yokai::finish(cfg, &mut f, diam, cfg.vox(0.009))?, &[("head_top", head_top)])
}

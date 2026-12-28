//! Yuki-onna, Medium, 25 mm base: the snow woman of Japanese folklore, a pale spirit who appears to
//! travellers lost in a blizzard and breathes on them a frost that freezes them where they stand. She
//! stoops here over a man who sat down in the snow to rest, and blows her breath to him off her open palm.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, Pair, UP, V3, frame, interp, linspace, modulo, rot, smoothstep, v};
use crate::kits::human::Pchip;
use crate::kits::limbs::limb;
use crate::kits::monster::loft::Loft;
use crate::kits::robed;
use crate::mesh::largest;
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Local, Op, Prim, Sphere, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

/// A row of a loft: center and three sizes.
fn at6(c: V3, a: f64, b: f64, d: f64) -> [f64; 6] {
    [c[0], c[1], c[2], a, b, d]
}

type Curve = LazyLock<Pchip>;
/// Half width of the robe at height z above the base top.
static RX: Curve = LazyLock::new(|| {
    pc(&[
        (0.0, 4.5),
        (1.5, 3.95),
        (4.0, 3.15),
        (7.0, 2.75),
        (9.6, 2.65),
        (12.6, 1.95),
        (15.0, 2.2),
        (16.6, 2.15),
        (17.6, 1.35),
        (19.0, 0.9),
    ])
});
/// Half depth of the robe in front.
static RYF: Curve = LazyLock::new(|| {
    pc(&[
        (0.0, 3.3),
        (1.5, 2.9),
        (4.0, 2.4),
        (7.0, 2.1),
        (9.6, 1.95),
        (12.6, 1.55),
        (15.0, 1.75),
        (16.6, 1.35),
        (17.6, 1.05),
        (19.0, 0.9),
    ])
});
/// Half depth of the robe behind.
static RYB: Curve = LazyLock::new(|| {
    pc(&[
        (0.0, 6.1),
        (1.5, 4.7),
        (4.0, 3.2),
        (7.0, 2.4),
        (9.6, 2.2),
        (12.6, 1.5),
        (15.0, 1.6),
        (16.6, 1.4),
        (17.6, 1.1),
        (19.0, 0.9),
    ])
});
/// Middle of the robe.
static CX: Curve = LazyLock::new(|| pc(&[(0.0, 2.3), (4.0, 1.95), (9.0, 1.6), (13.0, 0.95), (16.6, 0.4), (19.0, 0.0)]));
static CY: Curve = LazyLock::new(|| pc(&[(0.0, 3.1), (4.0, 3.0), (9.0, 2.6), (13.0, 1.55), (16.6, 0.45), (19.0, -0.4)]));
const MOTIFS: [V3; 5] = [v(-0.3, 7.9, 1.25), v(-1.3, 5.4, 1.4), v(1.6, 4.6, 1.5), v(2.55, 5.6, 1.45), v(-2.2, 4.0, 1.5)];
const HC: V3 = v(-0.75, -1.6, 20.9);
static HR: LazyLock<M3> = LazyLock::new(|| rot(0.0, 0.0, -24.0) * rot(15.0, 5.0, 0.0));
const MAN: V3 = v(-5.6, -4.9, 0.0);
/// Monotone curve through the points (z, value).
fn pc(points: &[(f64, f64)]) -> Pchip {
    let (x, y) = points.iter().copied().unzip();
    Pchip::new(x, y)
}

fn rad(a: f64, z: f64) -> f64 {
    let ry = if a.cos() > 0.0 { RYF.at(z) } else { RYB.at(z) };
    1.0 / ((a.sin() / RX.at(z)).powi(2) + (a.cos() / ry).powi(2)).sqrt()
}

/// Azimuth of the front edge of the outer panel (0 = front, positive toward her left): from the neck across
/// the breast to her left hip, then down.
fn edge(z: f64) -> f64 {
    interp(z, &[0.0, 6.0, 11.0, 14.2, 17.6], &[0.95, 0.72, 0.62, 0.42, -0.75])
}

/// Relief of the cloth at azimuth a and height z: folds that swing backward as they fall.
fn folds(cfg: &Cfg, a: f64, z: f64) -> f64 {
    let g = ((10.8 - z) / 10.0).clamp(0.0, 1.0);
    let aw = a + 0.42 * g * a.sin() + 0.12 * (2.0 * a + 1.3).sin() + 0.07 * (5.0 * a + 0.35 * z).sin();
    let main = 1.0 - ((4.5 * aw + 0.5).sin().powi(2) + cfg.pick(0.05, 0.12)).sqrt();
    let out = cfg.pick(1.15, 0.9) * g.powf(1.15) * (main - 0.35);
    let out = out + cfg.pick(0.07, 0.02) * g * (17.0 * aw + 1.5 * (0.5 * z).sin()).cos();
    let b = ((z - 14.2) / 1.0).clamp(0.0, 1.0) * ((17.4 - z) / 1.0).clamp(0.0, 1.0);
    out + 0.1 * b * (6.0 * a + 1.8 * z).sin()
}

/// Outer panel lying on the inner one.
fn panel(cfg: &Cfg, a: f64, z: f64) -> f64 {
    (if a > -2.6 { cfg.pick(0.26, 0.4) * smoothstep(0.05, -0.02, (a - edge(z)) * 0.9) } else { 0.0 }) * smoothstep(-2.6, -1.2, a)
}

fn surf(cfg: &Cfg, a: f64, z: f64, lift: f64, cloth: f64) -> V3 {
    let r = rad(a, z) + cloth * folds(cfg, a, z) + lift;
    v(CX.at(z) + r * a.sin(), CY.at(z) - r * a.cos(), z)
}

/// Distance-like pattern of a six-armed snow crystal of radius R in the plane.
fn flake(u: f64, vv: f64, rr: f64) -> f64 {
    let (r, t) = (u.hypot(vv), vv.atan2(u));
    let t = (modulo(t + PI / 6.0, PI / 3.0) - PI / 6.0).abs();
    let (x, y) = (r * t.cos(), r * t.sin());
    let mut d = (x - rr).max(0.0).hypot(y);
    for [q, ln] in [[0.52, 0.36]] {
        // side barbs
        let (px, py) = (x - q * rr, y);
        let w = (px * 0.5 + py * 0.866).clamp(0.0, ln * rr);
        d = d.min((px - 0.5 * w).hypot(py - 0.866 * w));
    }
    d
}

fn robe(cfg: &Cfg) -> impl Prim + 'static {
    let cfg = *cfg;
    let fn_ = move |p: V3| {
        let zz = p[2].clamp(0.0, 19.0);
        let (dx, dy) = (p[0] - CX.at(zz), p[1] - CY.at(zz));
        let (a, r) = (dx.atan2(-dy), dx.hypot(dy));
        let rad = rad(a, zz);
        let d = r - rad - folds(&cfg, a, zz) - panel(&cfg, a, zz);
        // stitched edge
        let mut hem = if zz < 11.5 { 0.13 * (-((a - edge(zz) + 0.13) * rad / 0.1).powi(2)).exp() } else { 0.0 };
        if !cfg.fdm {
            for V3([a0, z0, rr]) in MOTIFS.iter().copied() {
                let q = flake((a - a0) * rad, p[2] - z0, rr);
                hem = hem.max(0.24 * smoothstep(0.26, 0.06, q));
            }
        }
        smax((d + hem) * 0.72, p[2] - 18.4, 0.2)
    };
    Func(fn_, v(-4.6, -3.4, -0.7), v(8.4, 11.2, 18.6))
}

fn robe_trim(cfg: &Cfg, f: &mut Field) {
    // collar: a flat band from the nape down both sides, right over left
    for [s, lift] in [[1.0, 0.12], [-1.0, 0.3]] {
        let mut rows = Vec::new();
        for t in linspace(0.0, 1.0, 9) {
            let z = 17.75 - 3.6 * t.powf(1.15);
            let a = s * (2.7 * (1.0 - t).powf(1.7) + 0.12) - s * 0.66 * t.powf(1.5);
            let p = surf(cfg, a, z, lift, 0.0);
            rows.push(at6(p, cfg.pick(0.3, 0.5), cfg.pick(0.55, 0.62), cfg.pick(0.55, 0.62)));
        }
        f.add(Loft::new(&rows, Some(v(0.1, 0.35, 1.0)), 26).blade(0.0), 0.04);
    }
    // sash with its cord, knotted in front
    let zs = |a: f64| 12.75 - 0.35 * a.cos() + 0.12 * a.sin();
    let ring = |o: f64, lift: f64, r: f64| {
        limb(&linspace(0.0, 2.0 * PI, 41).map(|a| surf(cfg, a, zs(a) + o, lift, 0.0)).collect::<Vec<_>>(), &vec![r; 41], 2)
    };
    let sash = move |p: V3| {
        let zz = p[2].clamp(0.0, 19.0);
        let (dx, dy) = (p[0] - CX.at(zz), p[1] - CY.at(zz));
        let (a, r) = (dx.atan2(-dy), dx.hypot(dy));
        let o = p[2] - (12.75 - 0.35 * a.cos() + 0.12 * a.sin());
        let rad = rad(a, zz);
        let wv = cfg.choose(0.06 * (rad * a * 4.6 + 3.0 * o).sin() * (rad * a * 4.6 - 3.0 * o).sin(), 0.0);
        smax((r - rad - 0.62 + wv) * 0.8, o.abs() - 1.35, 0.2)
    };
    f.add(Func(sash, v(-2.6, -2.0, 10.8), v(4.4, 5.2, 14.8)), 0.05);
    for o in [-0.2, 0.22] {
        f.add(ring(o, 0.68, cfg.pick(0.27, 0.4)), 0.03);
    }
    let kn = surf(cfg, 0.1, zs(0.1), 0.95, 0.0);
    f.add(Ellipsoid(kn, v(0.6, 0.45, 0.5), M3::ID), 0.06);
    for (s, z1, w) in [(-1.0, 7.6, 0.25), (1.0, 8.4, 0.3)] {
        // cord ends with tassels, blown a little to her left
        let pp = [
            vec![kn],
            [0.25, 0.5, 0.75, 1.0]
                .into_iter()
                .map(|t| surf(cfg, 0.1 + (s * 0.16 + w) * t, zs(0.1) + (z1 - zs(0.1)) * t, 0.5 + 0.15 * (1.0 - t), 0.9))
                .collect::<Vec<_>>(),
        ]
        .concat();
        f.add(limb(&pp, &vec![cfg.pick(0.32, 0.5); 5], 6), 0.05);
        f.add(Cone(pp[pp.len() - 1], pp[pp.len() - 1] + v(0.12, 0.0, -1.0), cfg.pick(0.38, 0.5), cfg.pick(0.52, 0.6)), 0.05);
    }
    // bow at the back
    let c = surf(cfg, PI, 12.9, 0.75, 0.0);
    for s in [-1.0, 1.0] {
        f.add(Ellipsoid(c + v(s * 1.15, 0.15, 0.25), v(1.25, 0.55, 0.85), rot(0.0, s * -14.0, 0.0)), 0.12);
        f.sub(limb(&[c + v(s * 0.6, 0.8, 0.2), c + v(s * 1.9, 0.75, 0.5)], &[0.12, 0.16], 6), 0.08);
        f.add(
            Loft::new(
                &[
                    at6(c + v(s * 0.3, 0.1, -0.2), 0.4, 0.5, 0.5),
                    at6(surf(cfg, PI - s * 0.25, 10.6, 0.5, 0.0), 0.42, 0.75, 0.75),
                    at6(surf(cfg, PI - s * 0.34, 8.4, 0.45, 0.8), 0.4, 0.85, 0.85),
                ],
                Some(v(1.0, 0.0, 0.0)),
                10,
            )
            .blade(0.0),
            0.08,
        );
    }
    f.add(Ellipsoid(c + v(0.0, 0.3, 0.2), v(0.5, 0.5, 0.62), M3::ID), 0.06);
}

fn face(cfg: &Cfg, ll: &Local) -> Vec<Op> {
    let mut ops = vec![
        add(ll.ell(v(0.0, 0.3, 0.45), v(1.5, 1.75, 1.6), M3::ID), 0.0),
        add(ll.ell(v(0.0, -0.42, -0.5), v(1.22, 1.2, 1.45), M3::ID), 0.4),
        add(ll.sphere(v(0.0, -1.05, -1.72), 0.4), 0.5),
    ];
    for s in [-1.0, 1.0] {
        // soft cheek
        ops.push(add(ll.ell(v(s * 0.72, -1.02, -0.6), v(0.46, 0.4, 0.42), M3::ID), 0.35));
        ops.push(sub(ll.ell(v(s * 0.58, -1.75, 0.02), v(0.44, 0.4, 0.27), M3::ID), 0.16));
    }
    ops.push(add(ll.cone(v(0.0, -1.46, 0.22), v(0.0, -1.78, -0.5), 0.15, 0.2), 0.16));
    ops.push(add(ll.ell(v(0.0, -1.64, -0.58), v(0.29, 0.22, 0.13), M3::ID), 0.1));
    for s in [-1.0, 1.0] {
        // lowered lid: a smooth dome closed by a lash line that turns up at the outer end
        ops.push(add(ll.sphere(v(s * 0.57, -1.17, -0.02), 0.36), 0.03));
        ops.push(sub(
            limb(
                &[ll.p(v(s * 0.24, -1.62, -0.08)), ll.p(v(s * 0.56, -1.62, -0.2)), ll.p(v(s * 0.98, -1.34, -0.02))],
                &vec![cfg.pick(0.09, 0.12); 3],
                4,
            ),
            0.03,
        ));
        ops.push(add(
            limb(
                &[ll.p(v(s * 0.24, -1.5, 0.2)), ll.p(v(s * 0.58, -1.52, 0.27)), ll.p(v(s * 1.0, -1.24, 0.14))],
                &[0.09, 0.12, 0.09],
                4,
            ),
            0.1,
        ));
        ops.push(add(
            limb(
                &[ll.p(v(s * 0.3, -1.42, 0.66)), ll.p(v(s * 0.6, -1.36, 0.76)), ll.p(v(s * 0.9, -1.16, 0.7))],
                &[0.1, 0.12, 0.08],
                4,
            ),
            0.2,
        ));
    }
    // pursed lips, blowing
    ops.push(add(ll.ell(v(0.0, -1.5, -1.13), v(0.36, 0.32, 0.27), M3::ID), 0.12));
    ops.push(sub(ll.ell(v(0.0, -1.86, -1.13), v(0.15, 0.2, cfg.pick(0.1, 0.12)), M3::ID), 0.05));
    ops
}

fn hair(cfg: &Cfg, f: &mut Field, ll: &Local, rng: &mut Rng) {
    // cap with a centre parting and combed strands
    let cap = move |p: V3| {
        let (xx, yy, zz) = (p[0] - ll.c[0], p[1] - ll.c[1], p[2] - ll.c[2]);
        let V3([x, y, z]) = ll.r.inv(v(xx, yy, zz));
        let k = ((x / 1.85).powi(2) + ((y - 0.45) / 2.1).powi(2) + ((z - 0.5) / 1.95).powi(2)).sqrt();
        let d = (k - 1.0) * 1.85;
        let ang = x.abs().atan2(z - 0.2);
        let d = d - ((y + (0.5 * ang)) * 6.0).cos() * cfg.pick(0.06, 0.02) * (ang * 1.5).clamp(0.0, 1.0);
        let d = d + (if z > 0.3 { (-(x / 0.16).powi(2)).exp() * cfg.pick(0.22, 0.25) } else { 0.0 });
        // hairline: open in front of the face
        let face = ((x / 1.4).powi(2) + ((z + 0.36) / 1.86).powi(2)).sqrt() - 1.0;
        smax(d, -(face * 1.3).max(y + 0.35), 0.12) * 0.8
    };
    f.add(Func(cap, ll.c - V3::splat(3.0), ll.c + V3::splat(3.0)), 0.03);
    // locks before the ears, one down each breast
    for s in [-1.0, 1.0] {
        let n = cfg.choose(3, 2);
        for j in 0..n {
            let o = (j as f64 - (n as f64 - 1.0) / 2.0) * 0.42;
            let mut pp = vec![
                ll.p(v(s * 0.75, -0.75 + 0.3 * j as f64, 1.75)),
                ll.p(v(s * 1.52, -0.75 + 0.35 * j as f64, 0.5)),
                ll.p(v(s * 1.62, -0.65 + 0.35 * j as f64, -1.2)),
            ];
            pp.extend(
                [16.7, 15.2]
                    .into_iter()
                    .map(|z| surf(cfg, s * 0.62 + o * 0.45 + 0.06 * (2.1 * z + j as f64).sin(), z, 0.75, 0.0))
                    .collect::<Vec<_>>(),
            );
            pp.extend(
                [13.4, 11.4, 9.6 + 0.8 * j as f64]
                    .into_iter()
                    .enumerate()
                    .map(|(i, z)| {
                        surf(
                            cfg,
                            s * (if s < 0.0 { 0.66 } else { 0.7 }) + o * 0.45 + 0.1 * i as f64,
                            z,
                            1.02 - 0.12 * i as f64,
                            0.4,
                        )
                    })
                    .collect::<Vec<_>>(),
            );
            f.add(limb(&pp, &[vec![cfg.pick(0.4, 0.56); 6], vec![cfg.pick(0.36, 0.54), cfg.pick(0.3, 0.5)]].concat(), 5), 0.07);
        }
    }
    // the mass streaming off to her left and behind on the wind
    let path = |b: f64, lift: f64, dz: f64, ln: f64| {
        let p0 = ll.p(v(1.3 * b, 0.9, 1.75 - 0.35 * b.abs()));
        let p1 = ll.p(v(1.62 * b, 2.0 + 0.5 * (1.0 - b * b) + lift, 0.2));
        let e = v(5.0 + 1.0 * b + 0.4 * ln, 6.3 - 1.7 * b, 0.0);
        let mut q = vec![p0, p1];
        for t in [0.25, 0.45, 0.65, 0.83, 1.0] {
            let u = t * ln;
            let c = p1 * (1.0 - u) + v(e[0], e[1], 0.0) * u;
            let z = p1[2] - (9.8 - 1.3 * b) * u.powf(0.85) + 0.75 * (6.0 * u + 0.5 * b).sin() * u + dz * u;
            let w = 0.55 * (5.0 * u + 1.2 + 0.6 * b).sin();
            q.push(v(c[0] + w * 0.75 + b * 0.75 * (1.0 - u), c[1] - w * 0.6 + lift * 0.8 + 0.6 * (PI * u).sin(), z));
        }
        q
    };
    for b in linspace(-0.9, 0.9, 6) {
        f.add(limb(&path(b, -0.25, 0.0, 0.92), &[0.6, 0.7, 0.75, 0.75, 0.7, 0.58, 0.45], 4), 0.45);
    }
    let n = cfg.choose(17, 10);
    for (i, b) in linspace(-1.0, 1.0, n).enumerate() {
        let r = cfg.pick(rng.uniform(0.36, 0.47), 0.58);
        let pp = path(b + rng.uniform(-0.04, 0.04), 0.22 + 0.22 * (i % 2) as f64, rng.uniform(-0.9, 0.9), rng.uniform(0.9, 1.12));
        f.add(limb(&pp, &[r, r * 1.1, r * 1.1, r, r, r * 0.9, cfg.pick(0.3, 0.5)], 6), 0.06);
    }
}

/// Snow crystal: six barbed arms and a hub.
fn crystal(cfg: &Cfg, c: V3, nrm: V3, rr: f64, spin: f64) -> Vec<Op> {
    let (u, vv, w) = frame(nrm, UP);
    let (r, t) = (cfg.pick(0.31, 0.52), cfg.pick(0.3, 0.5));
    let mut ops = vec![add(Ellipsoid(c, v(0.48, 0.48, 0.42), M3([u, vv, w])), 0.05)];
    for k in 0..6 {
        let g = spin + k as f64 * PI / 3.0;
        let (d, e) = (u * g.cos() + vv * g.sin(), -u * g.sin() + vv * g.cos());
        ops.push(add(Cone(c, c + d * rr, r, t), 0.04));
        if !cfg.fdm {
            for s in [-1.0, 1.0] {
                let b = c + d * rr * 0.58;
                ops.push(add(Cone(b, b + (d * 0.55 + e * s * 0.83) * rr * 0.36, 0.29, 0.29), 0.03));
            }
        }
    }
    ops
}

fn breath(cfg: &Cfg, ll: &Local, hat: V3) -> Vec<Op> {
    let m = ll.p(v(0.0, -1.75, -1.13));
    let pp = vec![
        m,
        m + v(-0.55, -0.95, -0.2),
        m + v(-1.75, -1.85, -1.3),
        m + v(-3.3, -2.15, -3.5),
        m + v(-4.3, -1.55, -6.3),
        m + v(-4.25, -1.5, -9.0),
        hat,
    ];
    let core = Loft::new(
        &pp.iter()
            .copied()
            .zip([0.3, 0.42, 0.6, 0.85, 1.0, 1.1, 1.5].into_iter())
            .map(|(p, r)| at6(p, r, r, r))
            .collect::<Vec<_>>(),
        None,
        40,
    )
    .cap(1.0);
    let mut ops = vec![add(core.clone(), 0.12)];
    let ns = cfg.choose(5, 4);
    for ph in 0..ns {
        // strands winding round it, half sunk in it
        let mut rows = Vec::new();
        for q in linspace(0.1, 1.0, 30) {
            let (c, _, uu, ss, r) = core.at_t(q);
            let g = 2.0 * PI * (ph as f64 / ns as f64 + 1.35 * q.powf(0.8));
            let o = r[0] * (0.95 + 0.3 * (3.0 * PI * q + 2.4 * ph as f64).sin());
            let rr = cfg.pick(0.3, 0.45) + 0.14 * q;
            rows.push(at6(c + (uu * g.cos() + ss * g.sin()) * o, rr, rr, rr));
        }
        ops.push(add(Loft::new(&rows, None, 70), 0.1));
    }
    for (q, g, s) in [(0.4_f64, 2.2_f64, 0.9_f64), (0.56, 5.0, 1.0), (0.74, 1.0, 1.0)] {
        // wisps peeling off
        let (c, tt, uu, ss, r) = core.at_t(q);
        let (o, e) = (uu * g.cos() + ss * g.sin(), -uu * g.sin() + ss * g.cos());
        let pts = vec![
            c + o * r[0] * 0.8 - e * 0.6,
            c + o * (r[0] + 0.35) + e * 0.3,
            c + (o * (r[0] + 0.95) + e * 0.9 - tt * 0.4) * s,
            c + (o * (r[0] + 1.25) + e * 0.9 - tt * 1.3) * s,
        ];
        ops.push(add(limb(&pts, &[0.55, 0.5, 0.4, cfg.pick(0.3, 0.5)], 5), 0.2));
    }
    for (q, g, rrr) in [(0.47_f64, 0.6_f64, 1.15_f64), (0.63, 3.6, 1.05), (0.8, -0.8, 1.2)] {
        let (c, _tt, uu, ss, r) = core.at_t(q);
        let o = uu * g.cos() + ss * g.sin();
        ops.extend(crystal(cfg, c + o * (r[0] + 0.75), v(-0.35, -1.0, 0.25), rrr * 1.1, g));
    }
    ops
}

fn traveller(cfg: &Cfg, f: &mut Field, hat: V3, tilt: V3) {
    let (x, y) = (MAN[0], MAN[1]);
    let face = v(0.12, -1.0, 0.0).unit(); // looks out of the scene, head sunk
    let side = v(-face[1], face[0], 0.0);
    // straw cape: a hunched bell, layered, combed into straws
    let cape = move |p: V3| {
        let (xx, yy) = (p[0] - x, p[1] - y);
        let (u, vv) = (xx * side[0] + yy * side[1], xx * face[0] + yy * face[1]);
        let zz: f64 = p[2].clamp(0.0, 6.0);
        let (rx, ry) = (
            interp(zz, &[0.0, 1.4, 3.0, 4.3, 5.2, 6.0], &[3.0, 2.95, 2.5, 1.9, 1.2, 0.9]),
            interp(zz, &[0.0, 1.4, 3.0, 4.3, 5.2, 6.0], &[3.0, 2.9, 2.2, 1.6, 1.1, 0.9]),
        );
        let (a, r): (f64, f64) = ((u / rx).atan2(vv / ry), u.hypot(vv));
        let rad = r / ((u / rx).powi(2) + (vv / ry).powi(2)).sqrt().max(0.001);
        let st =
            cfg.pick(0.11, 0.05) * (cfg.pick(30.0, 16.0) * a + 1.4 * (3.0 * a + zz).sin()).cos() + 0.1 * (5.0 * a + 1.0).sin();
        // tiers of thatch, each flaring at its foot
        let tier = cfg.pick(0.2, 0.14) * modulo((zz + 0.3 * (7.0 * a).sin() + 0.2 * (17.0 * a).sin()) / 1.75, 1.0) - 0.1;
        let d = r - rad - st + tier;
        let gap = (a - 0.1).abs() * rad - (0.75 - 0.1 * zz) + 3.0 * smoothstep(3.6, 4.4, zz); // hangs open down the front
        let d = d.max(-gap.max(rad - 0.7 - r));
        0.65 * d.max(p[2] - 5.6)
    };
    f.add(Func(cape, v(x - 3.6, y - 3.6, -0.7), v(x + 3.6, y + 3.6, 5.8)), 0.08);
    let ww = |u: f64, vv: f64, z: f64| v(x, y, 0.0) + side * u + face * vv + v(0.0, 0.0, z);
    // knees drawn up, forearms crossed over them, mittened hands
    for s in [-1.0, 1.0] {
        f.add(limb(&[ww(s * 0.7, 0.6, 1.2), ww(s * 0.78, 2.35, 2.5), ww(s * 0.75, 2.75, 0.4)], &[0.8, 0.78, 0.65], 5), 0.1);
    }
    f.add(limb(&[ww(-2.0, 0.9, 3.4), ww(-1.3, 2.4, 2.65), ww(0.6, 2.95, 2.5)], &[0.62, 0.58, 0.45], 5), 0.08);
    f.add(limb(&[ww(2.0, 0.9, 3.3), ww(1.3, 2.5, 2.85), ww(-0.5, 2.8, 3.0)], &[0.62, 0.58, 0.45], 5), 0.08);
    for [u, z] in [[0.85, 2.45], [-0.75, 3.05]] {
        f.add(Ellipsoid(ww(u, 2.9, z), v(0.52, 0.42, 0.4), M3::ID), 0.08);
    }
    f.add(Cone(ww(0.0, -0.1, 4.6), hat - v(0.0, 0.0, 1.2), 1.5, 1.6), 0.3); // head and hood, filling the hat
    // face under the brim
    let h = Local { c: ww(0.1, 1.45, 5.35), r: M3([side, -face, v(0.0, 0.0, 1.0)]) * rot(4.0, 0.0, 0.0), s: 0.92 };
    f.add(h.ell(v(0.0, 0.0, 0.0), v(1.25, 1.4, 1.65), M3::ID), 0.2);
    for s in [-1.0, 1.0] {
        f.sub(h.ell(v(s * 0.5, -1.38, 0.1), v(0.36, 0.3, 0.2), M3::ID), 0.08);
    }
    f.add(h.cone(v(0.0, -1.25, 0.2), v(0.0, -1.55, -0.4), 0.18, 0.26), 0.1);
    f.sub(h.ell(v(0.0, -1.45, -0.95), v(0.4, 0.3, 0.16), M3::ID), 0.05);
    for i in 0..cfg.choose(5, 3) {
        // frozen beard
        let u = (i as f64 / (cfg.pick(5.0, 3.0) - 1.0) - 0.5) * 1.4;
        f.add(
            h.cone(v(u, -1.0 - 0.2 * (1.0 - u.abs()), -1.2), v(u * 0.8, -1.25, -2.3 + 0.5 * u.abs()), 0.36, cfg.pick(0.3, 0.5)),
            0.05,
        );
    }
    // hat: a cone of straw with ribs and stitched rings, snow heaped on it
    let mm = {
        let r = tilt;
        rot(r[0], r[1], r[2])
    };
    let kasa = move |at: V3| {
        let (xx, yy, at_z) = (at[0] - hat[0], at[1] - hat[1], at[2] - hat[2]);
        let V3([p, q, w]) = mm.inv(v(xx, yy, at_z));
        let (r, t) = (p.hypot(q), q.atan2(p));
        let top = -0.62 * r + 0.18 * (-(r / 0.5).powi(2)).exp();
        let rel = cfg.pick(0.05, 0.02) * (24.0 * t).cos() * smoothstep(0.5, 1.6, r)
            - 0.09 * (-((modulo(r / 0.75 + 0.5, 1.0) - 0.5) * 0.75 / 0.09).powi(2)).exp();
        (w - top - rel).max((top - cfg.pick(1.1, 1.6)) - w).max(r - 3.05 - 0.05 * (24.0 * t).cos()) * 0.75
    };
    f.add(Func(kasa, hat - v(3.6, 3.6, 3.2), hat + v(3.6, 3.6, 1.2)), 0.05);
    let nz = Noise2::new(1.1, 77);
    let snow = move |at: V3| {
        let (xx, yy, at_z) = (at[0] - hat[0], at[1] - hat[1], at[2] - hat[2]);
        let V3([p, q, w]) = mm.inv(v(xx, yy, at_z));
        let (r, t) = (p.hypot(q), q.atan2(p));
        let lim = 2.15 + 0.4 * (3.0 * t + 0.7).sin() + 0.2 * (7.0 * t).sin();
        let th = 0.8 * (1.0 - (r / lim).powi(2)).clamp(0.0, 1.0).sqrt() + (if r < lim { 0.12 * nz.at(p, q) } else { 0.0 });
        (w + (0.62 * r) - th).max((-0.62 * r - 0.5) - w).max(r - lim) * 0.7
    };
    f.add(Func(snow, hat - v(3.2, 3.2, 2.6), hat + v(3.2, 3.2, 1.3)), 0.1);
    for (i, t) in [180.0_f64, 208.0, 226.0, 318.0, 336.0, 5.0, 150.0]
        .into_iter()
        .map(f64::to_radians)
        .collect::<Vec<_>>()
        .into_iter()
        .enumerate()
    {
        // icicles on the brim
        let p = hat + mm * v(2.8 * t.cos(), 2.8 * t.sin(), -0.62 * 2.8 - 0.35);
        f.add(Cone(p, p - v(0.0, 0.0, [0.9, 1.5, 0.8, 1.3, 0.9, 1.4, 1.1][i]), cfg.pick(0.36, 0.52), cfg.pick(0.29, 0.5)), 0.1);
    }
    for [u, vv, z, r] in [[-1.75, 0.2, 3.9, 0.95], [1.75, 0.1, 3.85, 0.9], [0.8, 2.6, 2.85, 0.0]] {
        // snow on the shoulders
        if r != 0.0 {
            f.add(Ellipsoid(ww(u, vv, z), v(r, r * 1.1, 0.5), M3::ID), 0.25);
        }
    }
    // staff
    f.add(
        limb(
            &[ww(-3.0, 1.2, -0.3), ww(-2.95, 0.9, 3.0), ww(-2.6, 0.2, 7.4)],
            &[cfg.pick(0.4, 0.55), cfg.pick(0.38, 0.55), cfg.pick(0.4, 0.55)],
            5,
        ),
        0.12,
    );
}

/// Yukimi-doro: three curved legs, a hexagonal light box, a broad roof under snow.
fn lantern(cfg: &Cfg, f: &mut Field) {
    let c = v(7.3, -4.4, 0.4);
    for k in 0..3 {
        let g = (30.0 + 120.0 * k as f64).to_radians();
        let o = v(g.cos(), g.sin(), 0.0);
        f.add(
            limb(
                &[c + o * 0.7 + v(0.0, 0.0, 2.0), c + o * 1.75 + v(0.0, 0.0, 1.55), c + o * 2.0 + v(0.0, 0.0, -0.6)],
                &[0.5, 0.5, 0.45],
                5,
            ),
            0.08,
        );
    }
    let body = move |p: V3| {
        let (xx, yy, zz) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let h = xx.abs().max((xx * 0.5 + yy * 0.866).abs()).max((xx * 0.5 - yy * 0.866).abs());
        let d = (h - 1.55).max((zz - 2.05).abs() - 0.36);
        let box_ = (h - 1.15).max((zz - 3.0).abs() - 0.95);
        let t = modulo(yy.atan2(xx) + PI / 6.0, PI / 3.0) - PI / 6.0;
        let win = ((xx.hypot(yy) * t.sin()).abs() - 0.36).max((zz - 3.02).abs() - 0.42).max(0.85 - h);
        let d = d.min(box_.max(-win));
        let roof = (h - 2.55).max((zz - 4.95 + 0.27 * h).max(cfg.pick(3.4, 3.0) + 0.04 * h - zz));
        0.8 * d.min(roof) - 0.05
    };
    f.add(Func(body, c + v(-3.0, -3.0, 1.4), c + v(3.0, 3.0, 4.8)), 0.03);
    let nz = Noise2::new(1.2, 91);
    let cap = move |p: V3| {
        let (xx, yy, zz) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let (r, t) = (xx.hypot(yy), yy.atan2(xx));
        let lim = 2.45 + 0.13 * (6.0 * t).cos() + 0.12 * (2.0 * t + 1.0).sin();
        let th = 1.15 * (1.0 - (r / lim).powf(2.6)).clamp(0.0, 1.0).sqrt() + 0.1 * nz.at(xx, yy);
        0.75 * (zz - 4.45 + 0.1 * r - th).max(3.8 - zz).max(r - lim)
    };
    f.add(Func(cap, c + v(-2.9, -2.9, 3.8), c + v(2.9, 2.9, 5.9)), 0.1);
    f.add(Sphere(c + v(0.0, 0.0, 5.6), 0.62), 0.25);
    for (i, t) in
        [190.0_f64, 225.0, 258.0, 290.0, 325.0].into_iter().map(f64::to_radians).collect::<Vec<_>>().into_iter().enumerate()
    {
        let p = c + v(2.25 * t.cos(), 2.25 * t.sin(), 3.7);
        f.add(Cone(p, p - v(0.0, 0.0, [1.0, 1.4, 0.8, 1.3, 1.0][i]), cfg.pick(0.34, 0.52), cfg.pick(0.29, 0.5)), 0.1);
    }
}

fn ground(seed: u64) -> impl Prim {
    let (n1, n2) = (Noise2::new(4.2, seed), Noise2::new(1.3, seed + 1));
    let (lx, ly) = (7.3, -4.4);
    let height = move |x: f64, y: f64| {
        let r = x.hypot(y);
        let s = x * 0.8 + y * 0.6 + 0.9 * n1.at(x * 0.6, y * 0.6); // wind from her right front
        let c = modulo(s / 3.1, 1.0); // wind-carved crests: long back, short lee
        let crest = if c < 0.72 { smoothstep(0.0, 0.72, c) } else { 1.0 - smoothstep(0.72, 1.0, c) };
        let g = 0.55 + 0.6 * crest * (0.6 + 0.4 * n1.at(x + 7.0, y)) + 0.18 * n1.at(x, y) + 0.04 * n2.at(x, y);
        // banked on the hem
        let g = g + 1.1 * (-((((x - 2.3) / 4.5).hypot((y - 4.3) / 4.7) - 1.0).abs() / 0.28).powi(2)).exp();
        let g = g + 0.75 * (-(((x - MAN[0]).hypot(y - MAN[1]) - 3.0).abs() / 0.9).powi(2)).exp(); // and on the man
        let g = g + 0.45 * (-((x - lx).hypot(y - ly) / 2.2).powi(4)).exp();
        let w = smoothstep(11.75, 9.8, r);
        -0.25 + (g + 0.25) * w
    };
    let fn_ = move |p: V3| {
        let (xx, yy) = (p[0], p[1]);
        0.8 * (p[2] - height(xx, yy))
    };
    Func(fn_, v(-12.0, -12.0, -0.7), v(12.0, 12.0, 3.6))
}

/// Snow blown up out of the hem: crests that sweep up round the robe and thin out to a point.
fn whirl(cfg: &Cfg, f: &mut Field) {
    for (a0, da, z1) in [(-2.5, 1.7, 5.2), (-1.0, 1.5, 3.2), (0.3, 1.6, 4.4), (1.6, 1.5, 3.4), (2.6, 1.7, 6.0)] {
        for (dz, d0, d2) in [(0.0, 0.0, 0.0), (-1.3, 0.25, -0.1), (-2.2, 0.55, -0.45)] {
            let mut rows = Vec::new();
            for t in linspace(0.0, 1.0, 9) {
                let a = modulo(a0 + d0 + (da + d2 - d0) * t + PI, 2.0 * PI) - PI;
                let z = 0.5 + (z1 + dz - 0.5_f64).max(0.7) * t.powf(1.8);
                let w = cfg.pick(0.3, 0.5).max(0.95 * (1.0 - t).powf(0.8));
                rows.push(at6(
                    surf(cfg, a, z, 0.12 + 0.3 * (PI * t).sin(), 0.8),
                    cfg.pick(0.3, 0.5).max(0.5 * (1.0 - 0.4 * t)),
                    w,
                    w,
                ));
            }
            f.add(Loft::new(&rows, Some(v(0.0, 0.0, 1.0)), 26).blade(0.0), 0.3);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1212;
    let (_, hh, r_top) = base_dims(25.0);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-r_top, -r_top, -0.7), v(r_top, r_top, 25.5), cfg.vox(0.08));
    f.add(robe(cfg), 0.0);
    // shoulders, arms, sleeves
    let sh = Pair([v(-1.55, 0.75, 16.5), v(2.3, 0.75, 16.4)]);
    let el = Pair([v(-3.9, -0.6, 13.9), v(5.0, 1.3, 13.6)]);
    let wr = Pair([v(-2.5, -4.0, 17.2), v(7.3, -1.6, 13.2)]);
    for s in [-1.0, 1.0] {
        f.add(limb(&[sh[s], (sh[s] + el[s]) / 2.0 + v(s * 0.15, 0.1, 0.15), el[s]], &[1.15, 1.08, 1.0], 6), 0.6);
        f.add(limb(&[el[s], (el[s] + wr[s]) / 2.0, wr[s]], &[0.95, 0.82, 0.6], 6), 0.3);
        let m = el[s] + (wr[s] - el[s]) * 0.78;
        let dr = if s < 0.0 { [1.4, 3.0, 5.4, 7.6] } else { [1.4, 3.4, 5.6, 7.4] };
        f.add(robed::sleeve(cfg, &[sh[s] * 0.35 + el[s] * 0.65, el[s], el[s] * 0.5 + m * 0.5, m], &dr, 1.0 + s), 0.35);
        let ax = (wr[s] - el[s]).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
        f.sub(
            Ellipsoid(
                m + ax * 0.85 - v(0.0, 0.0, dr[dr.len() - 1] * 0.52),
                v(cfg.pick(0.62, 0.45), cfg.pick(0.2, 0.13), dr[dr.len() - 1] * 0.3),
                M3([ax, v(0.0, 0.0, 1.0).cross(ax), v(0.0, 0.0, 1.0)]),
            ),
            0.12,
        );
    }
    robe_trim(cfg, &mut f);
    // head
    let ll = Local { c: HC, r: *HR, s: 1.0 };
    f.add(Cone(surf(cfg, 0.0, 17.4, -0.95, 0.0), ll.p(v(0.0, 0.5, -0.9)), 0.85, 0.8), 0.35);
    let mut hf = Field::new(ll.c - V3::splat(3.2), ll.c + V3::splat(3.2), f.h);
    hf.apply_ops(&face(cfg, &ll));
    f.add(Func(|p: V3| hf.sample(p), ll.c - V3::splat(2.9), ll.c + V3::splat(2.9)), 0.12);
    hair(cfg, &mut f, &ll, &mut rng);
    // hands
    f.apply_ops(&robed::hand(cfg, wr[-1.0], v(0.1, -0.9, 0.5), v(0.1, 0.45, 1.0), [22.0, 26.0, 34.0, 46.0], 0.12, 1.0, -1.0));
    f.apply_ops(&robed::hand(cfg, wr[1.0], v(0.6, -0.8, -0.1), v(-0.2, 0.1, -1.0), [50.0, 36.0, 30.0, 26.0], 0.17, 1.0, 1.0));
    // ground, victim, lantern
    f.add(ground(seed), 0.35);
    whirl(cfg, &mut f);
    let hat = MAN + v(0.1, 0.1, 8.1);
    traveller(cfg, &mut f, hat, v(-17.0, 5.0, 0.0));
    f.apply_ops(&breath(cfg, &ll, hat + v(0.0, 0.0, 0.35)));
    lantern(cfg, &mut f);
    f.floor(-0.55);
    f.within(r_top - 0.12);
    f.fill_voids();
    let m = f.to_solid()?;
    let head_top = ll.p(v(0.0, 0.45, 2.45))[2];
    let m = bevel_base(25.0, cfg).union(&m.translate(0.0, 0.0, hh));
    let m = largest(m);
    figure(m.simplify(cfg.vox(0.004)), &[("head_top", head_top)])
}

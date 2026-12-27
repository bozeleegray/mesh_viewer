//! Akaname, Small, 25 mm base: the "filth-licker" of Japanese folklore, a red, sticky imp that creeps into neglected
//! bathhouses at night to lick the scum off the tubs.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, interp, linspace, rot, v};
use crate::kits::common::arange;
use crate::kits::common::arclen;
use crate::kits::limbs::limb;
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Local, Prim, Sphere, smax, smin};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;
use std::sync::LazyLock;

const TC: [f64; 2] = [0.0, -1.7];
const TH: f64 = 5.0;
const WATER: f64 = 3.9;
const WALL: f64 = 1.0;
static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(0.15, -4.1, 14.3), r: rot(4.0, 7.0, 12.0), s: 1.0 });
const SPINE: [V3; 6] =
    [v(0.0, 1.9, 7.7), v(0.0, 1.75, 9.4), v(0.0, 1.15, 11.2), v(0.0, -0.05, 12.75), v(0.0, -1.6, 13.6), v(0.0, -2.9, 14.0)];
/// Outer radius of the tub at height z.
fn ro(z: f64) -> f64 {
    4.75 + 0.07 * z
}

/// Point on the tub wall: azimuth az (degrees, 0 = front, positive toward its left), r beyond the outer face.
fn rim(az: f64, r: f64, z: f64) -> V3 {
    let a = az.to_radians();
    let q = ro(z.min(TH)) + r;
    v(TC[0] + q * a.sin(), TC[1] - q * a.cos(), z)
}

fn tub(cfg: &Cfg, seed: u64) -> impl Prim + 'static {
    let cfg = *cfg;
    let n = cfg.choose(24, 18);
    let mut rng = Rng::new(seed);
    let (jr, jz) = (rng.uniforms(-0.07, 0.07, n), rng.uniforms(-0.16, 0.08, n));
    let (wood, scum) = (Noise3::new(0.55, seed), Noise3::new(0.8, seed + 1));
    let fn_ = move |p: V3| {
        let (dx, dy) = (p[0] - TC[0], p[1] - TC[1]);
        let r = (dx * dx + dy * dy).sqrt();
        let u = (dx.atan2(-dy) / (2.0 * PI) + 1.0) * n as f64;
        let i = u.floor() as usize % n;
        let e = (0.5 - (u - u.floor() - 0.5).abs()) * 2.0 * PI * 5.0 / n as f64; // distance to the nearest joint
        let joint = (-(e / 0.13).powi(2)).exp();
        let grain = 0.05 * wood.at(v(u * 2.2, i as f64 * 3.7, p[2] * 0.16));
        let out = r - (ro(p[2]) + jr[i] - 0.2 * joint + grain);
        let top = p[2] - (TH + jz[i] - 0.14 * joint);
        let inner = ro(p[2]) - WALL - r;
        let rings = 0.07 * (r * 4.2).sin() * (-((r - 1.7) / 1.6).powi(2)).exp();
        let froth = 0.24 * (scum.at(v(p[0], p[1], 0.0 * p[2])) - 0.12).clamp(0.0, 0.5) / 0.5;
        let wall = smax(smax(out, top, 0.12), inner, 0.12);
        let fill = (r - (ro(p[2]) - 0.4)).max(p[2] - (WATER + rings + froth));
        smin(wall, fill, 0.15).max(-0.7 - p[2]) * 0.85
    };
    let rr = 5.6;
    Func(fn_, v(TC[0] - rr, TC[1] - rr, -0.7), v(TC[0] + rr, TC[1] + rr, TH + 0.3))
}

/// Two bamboo strands twisted round each other.
fn hoop(cfg: &Cfg, z: f64, turns: f64) -> impl Prim + 'static {
    let cfg = *cfg;
    let (rs, off) = (cfg.pick(0.27, 0.42), cfg.pick(0.2, 0.16));
    let r0 = ro(z) + 0.1;
    let fn_ = move |p: V3| {
        let (dx, dy) = (p[0] - TC[0], p[1] - TC[1]);
        let (r, a) = ((dx * dx + dy * dy).sqrt() - r0, dx.atan2(-dy));
        let (c, s) = (off * (turns * a).cos(), off * (turns * a).sin());
        let z1 = p[2] - z;
        ((r - c).powi(2) + (z1 - s).powi(2)).sqrt().min(((r + c).powi(2) + (z1 + s).powi(2)).sqrt()) * 0.9 - rs * 0.9
    };
    let e = r0 + 0.7;
    Func(fn_, v(TC[0] - e, TC[1] - e, z - 0.7), v(TC[0] + e, TC[1] + e, z + 0.7))
}

/// Grime hanging over the rim and running down the staves; bare where the tongue has been.
fn slime(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    for [az, ll] in [
        [-38.0, 2.6],
        [-52.0, 1.5],
        [-64.0, 3.4],
        [22.0, 1.7],
        [60.0, 2.2],
        [118.0, 2.8],
        [131.0, 1.4],
        [150.0, 3.3],
        [176.0, 2.0],
        [-128.0, 2.9],
        [-143.0, 1.6],
        [-165.0, 2.6],
    ] {
        let r = cfg.pick(0.36, 0.52) * rng.uniform(0.9, 1.15);
        let w = rng.uniform(-3.0, 3.0);
        let pp = vec![
            rim(az, -0.8, TH + 0.02),
            rim(az, -0.15, TH + 0.05),
            rim(az + w * 0.4, 0.1, TH - 0.6),
            rim(az + w, 0.08, TH - ll),
        ];
        f.add(limb(&pp, &[r * 1.15, r * 1.35, r, r * 0.85], 6), 0.3);
        f.add(Ellipsoid(rim(az + w, 0.1, TH - ll), v(r * 1.2, r * 1.2, r * 1.55), M3::ID), 0.15);
    }
}

/// Finger or toe through P, with swollen joints and a hooked claw along `claw` (offset from its tip).
fn digit(cfg: &Cfg, f: &mut Field, pp: &[V3], r0: f64, r1: f64, claw: V3, k: f64) {
    let m = pp.len();
    f.add(limb(pp, &(0..m).map(|i| r0 + (r1 - r0) * i as f64 / (m as f64 - 1.0)).collect::<Vec<_>>(), 6), k);
    for p in pp[1..pp.len() - 1].iter().copied() {
        f.add(Sphere(p, r0 * 1.14), 0.1);
    }
    let c = claw;
    let b = (pp[pp.len() - 1] - pp[pp.len() - 2]).unit();
    let ll = c.len();
    f.add(
        limb(
            &[pp[pp.len() - 1] - b * 0.1, pp[pp.len() - 1] + (b * ll * 0.6 + c * 0.45) * 0.5, pp[pp.len() - 1] + c],
            &[r1 * 0.98, cfg.pick(0.34, 0.57), cfg.pick(0.31, 0.54)],
            5,
        ),
        0.04,
    );
}

/// Skinny limb segment; belly = (offset vector, radius, position along it) adds a muscle.
fn bone(cfg: &Cfg, f: &mut Field, a: V3, b: V3, ra: f64, rb: f64, belly: Option<(V3, f64, f64)>, k: f64) {
    let (a, b) = (a, b);
    let [ra, rb] = [ra, rb].map(|r| r.max(cfg.pick(0.0, 0.54)));
    f.add(Cone(a, b, ra, rb), k);
    if let Some(belly) = belly {
        let (off, r, t) = belly;
        let d = (b - a).unit();
        let u = d.cross(v(0.3, 0.2, 1.0)).unit();
        f.add(Ellipsoid(a + (b - a) * t + off, v(r, r, (b - a).len() * 0.34), M3([u, d.cross(u), d])), 0.35);
    }
}

fn legs(cfg: &Cfg, f: &mut Field) {
    for [s, az] in [[-1.0, -86.0], [1.0, 84.0]] {
        let (hip, knee) = (v(s * 1.15, 1.1, 8.3), v(s * 5.0, -2.1, 10.5));
        let ank = rim(az, -0.45, TH + 0.95);
        bone(cfg, f, hip, knee, 1.05, 0.66, Some((v(0.0, 0.0, -0.3), 0.98, 0.42)), 0.5);
        f.add(Sphere(knee + v(s * 0.12, -0.15, 0.1), 0.76), 0.2); // knobbly knee
        bone(cfg, f, knee, ank, 0.6, 0.46, Some((v(0.0, 0.42, 0.1), 0.62, 0.36)), 0.3);
        f.add(Sphere(ank, 0.56), 0.2);
        let heel = rim(az + s * 9.0, -1.15, TH + 0.5);
        f.add(Cone(ank, heel, 0.5, 0.46), 0.25);
        for (_, d) in [-21.0, -8.0, 5.0].into_iter().enumerate() {
            // toes fan forward and hook over the rim
            let t = az + s * d;
            let r = cfg.pick(0.36, 0.56);
            digit(
                cfg,
                f,
                &[
                    rim(az + s * d * 0.35, -0.55, TH + 0.5),
                    rim(az + s * d * 0.8, -0.05, TH + 0.62),
                    rim(t, 0.42, TH + 0.05),
                    rim(t, 0.38, TH - 0.65),
                ],
                r * 1.1,
                r * 0.92,
                rim(t, 0.02, TH - 1.35) - rim(t, 0.38, TH - 0.65),
                0.12,
            );
        }
    }
}

fn arms(cfg: &Cfg, f: &mut Field) {
    let r = cfg.pick(0.34, 0.57);
    // its left hand grips the front rim
    let (sh, el, wr) = (v(2.1, -1.5, 12.5), v(4.0, -4.4, 9.9), rim(38.0, -0.55, TH + 1.35));
    f.add(Sphere(sh, 0.92), 0.4);
    bone(cfg, f, sh, el, 0.62, 0.48, Some((v(0.1, -0.2, 0.1), 0.66, 0.45)), 0.3);
    f.add(Sphere(el + v(0.2, 0.1, 0.0), 0.58), 0.15);
    bone(cfg, f, el, wr, 0.5, 0.4, Some((v(0.15, 0.0, 0.0), 0.56, 0.3)), 0.3);
    let pm = rim(38.0, -0.4, TH + 0.6);
    f.add(Ellipsoid(pm, v(0.85, 0.7, 0.55), rot(0.0, 0.0, 38.0)), 0.25);
    for d in [-13.0, -1.0, 11.0] {
        digit(
            cfg,
            f,
            &[
                rim(38.0 + d * 0.6, -0.3, TH + 0.6),
                rim(38.0 + d, 0.2, TH + 0.6),
                rim(38.0 + d * 1.05, 0.44, TH - 0.1),
                rim(38.0 + d * 1.05, 0.36, TH - 0.8),
            ],
            r * 1.08,
            r * 0.92,
            rim(38.0 + d * 1.05, 0.1, TH - 1.5) - rim(38.0 + d * 1.05, 0.36, TH - 0.8),
            0.12,
        );
    }
    digit(
        cfg,
        f,
        &[pm, rim(54.0, -0.95, TH + 0.25), rim(55.0, -1.2, TH - 0.35)],
        r * 1.1,
        r,
        rim(54.0, -1.0, TH - 1.0) - rim(55.0, -1.2, TH - 0.35),
        0.12,
    );
    // its right hand is flung up
    let (sh, el, wr) = (v(-2.1, -1.4, 12.6), v(-5.3, -0.9, 12.7), v(-7.0, -2.7, 15.2));
    f.add(Sphere(sh, 0.92), 0.4);
    bone(cfg, f, sh, el, 0.62, 0.5, Some((v(0.0, 0.0, 0.18), 0.66, 0.45)), 0.3);
    f.add(Sphere(el + v(-0.12, 0.2, -0.12), 0.6), 0.15);
    bone(cfg, f, el, wr, 0.52, 0.42, Some((v(-0.1, 0.15, 0.0), 0.6, 0.3)), 0.3);
    let hh = Local { c: wr, r: rot(24.0, -14.0, 14.0), s: 1.0 };
    f.add(hh.ell(v(0.0, 0.0, 0.75), v(0.86, 0.46, 0.85), M3::ID), 0.25);
    for (x, tilt, ll) in [(-0.62_f64, -26.0_f64, 0.95_f64), (-0.02, -4.0, 1.1), (0.58, 18.0, 1.0)] {
        let (c, q) = (tilt.to_radians().sin(), tilt.to_radians().cos());
        let pp = vec![
            hh.p(v(x * 0.8, 0.0, 0.9)),
            hh.p(v(x + c * ll, -0.05, 1.3 + q * ll)),
            hh.p(v(x + c * ll * 1.8, -0.5, 1.25 + q * ll * 1.75)),
            hh.p(v(x + c * ll * 2.2, -1.15, 1.2 + q * ll * 2.0)),
        ];
        digit(cfg, f, &pp, r * 1.05, r * 0.9, hh.r * v(c * 0.2, -0.85, -0.25), 0.12);
    }
    digit(
        cfg,
        f,
        &[hh.p(v(0.5, 0.0, 0.45)), hh.p(v(1.35, -0.3, 0.85)), hh.p(v(1.75, -0.85, 1.35))],
        r * 1.1,
        r * 0.9,
        hh.r * v(-0.05, -0.65, 0.35),
        0.12,
    );
}

fn trunk(cfg: &Cfg, f: &mut Field) {
    f.add(Ellipsoid(v(0.0, 1.0, 8.3), v(1.75, 1.35, 1.35), M3::ID), 0.3);
    f.add(Ellipsoid(v(0.0, 0.15, 9.6), v(1.75, 1.6, 1.5), rot(20.0, 0.0, 0.0)), 0.5); // pot belly
    f.add(Ellipsoid(v(0.0, -0.35, 11.7), v(2.0, 1.45, 1.85), rot(38.0, 0.0, 0.0)), 0.5); // rib cage
    f.add(Cone(v(-1.9, -1.2, 12.6), v(1.9, -1.2, 12.6), 0.72, 0.72), 0.5);
    f.add(limb(&[v(0.0, -0.8, 12.9), v(0.0, -2.0, 13.5), v(0.0, -3.4, 14.0)], &[1.05, 0.9, 0.95], 5), 0.4);
    for s in [-1.0, 1.0] {
        f.add(Ellipsoid(v(s * 1.1, 0.72, 12.3), v(0.72, 0.45, 1.05), rot(42.0, 0.0, s * -18.0)), 0.45); // shoulder blade
        f.add(Ellipsoid(v(s * 0.85, 1.75, 7.9), v(0.95, 0.85, 0.85), M3::ID), 0.25); // buttock
        for j in 0..4 {
            // ribs, laid on the measured flank
            let c = v(0.0, 0.35 - 0.36 * j as f64, 10.6 + 0.6 * j as f64);
            let mut pp = Vec::new();
            for [a, dz] in [[150.0_f64, 0.3_f64], [118.0, 0.15], [88.0, -0.1], [60.0, -0.4], [36.0, -0.7]] {
                let (o, d) = (c + v(0.0, 0.0, dz), v(s * a.to_radians().sin(), -a.to_radians().cos(), 0.0));
                if let Some(sp) = f.surface_point(o, d, 2.6) {
                    pp.push(sp - d * 0.12);
                }
            }
            if pp.len() > 2 {
                f.add(limb(&pp, &[[vec![0.2], vec![0.27; pp.len() - 2]].concat(), vec![0.2]].concat(), 6), 0.16);
            }
        }
    }
    let ss = spline(&SPINE, 10);
    let ll = arclen(&ss);
    for q in arange(1.7, ll[ll.len() - 1] - 1.3, 0.72).collect::<Vec<_>>() {
        // vertebrae, set on the measured back
        let [p, p2] = [q, q + 0.1].map(|s| V3([0, 1, 2].map(|i| interp(s, &ll, &ss.iter().map(|p| p[i]).collect::<Vec<_>>()))));
        let t = (p2 - p).unit();
        let b = (v(0.0, 1.0, 0.0) - t * t[1]).unit();
        if let Some(sp) = f.surface_point(p - b * 0.8, b, 4.0) {
            f.add(Ellipsoid(sp - b * 0.08, v(cfg.pick(0.36, 0.5), 0.36, 0.3), M3([b.cross(t), b, t])), 0.12);
        }
    }
    f.sub(Sphere(v(0.0, -1.5, 9.5), 0.17), 0.1);
}

fn fundoshi(cfg: &Cfg, f: &mut Field) {
    let t = cfg.pick(0.34, 0.55);
    let c = v(0.0, 0.95, 8.75);
    let ring = linspace(0.0, 2.0 * PI, 17).map(|a| c + v(1.98 * a.sin(), -1.62 * a.cos(), 0.28 * a.cos())).collect::<Vec<_>>();
    for dz in [-0.2, 0.2] {
        f.add(limb(&ring.iter().copied().map(|p| p + v(0.0, 0.0, dz)).collect::<Vec<_>>(), &vec![t; 17], 3), 0.05);
    }
    // front apron, folded over the band
    f.add(Cuboid(v(0.0, -0.85, 7.75), v(0.95, cfg.pick(0.44, 0.62), 1.15), 0.25, rot(-16.0, 0.0, 3.0)), 0.12);
    for x in cfg.choose(&[-0.42, 0.05, 0.5][..], &[]).iter().copied() {
        f.add(Cone(v(x, -1.2, 8.7), v(x * 1.3, -0.82, 6.9), 0.17, 0.17), 0.12);
    }
    // knot at the back with two tails
    let kn = v(0.0, 2.72, 8.6);
    f.add(Ellipsoid(kn, v(0.62, 0.45, 0.48), M3::ID), 0.08);
    for [s, ll] in [[-1.0, 2.3], [1.0, 1.7]] {
        let pp = vec![kn, kn + v(s * 0.45, 0.42, -0.5), kn + v(s * 0.6, 0.25, -0.6 * ll), kn + v(s * 0.95, 0.42, -ll)];
        f.add(limb(&pp, &[t, t * 1.1, t * 1.15, t * 1.2], 6), 0.08);
    }
}

fn head(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let hh = &*HEAD;
    f.add(hh.ell(v(0.0, 0.3, 0.55), v(2.05, 2.15, 1.85), M3::ID), 0.4);
    f.add(hh.ell(v(0.0, -1.05, -0.35), v(1.75, 1.35, 1.1), M3::ID), 0.4); // muzzle
    f.add(hh.ell(v(0.0, -0.95, -1.75), v(1.5, 1.45, 0.72), rot(16.0, 0.0, 0.0)), 0.3); // dropped jaw
    for s in [-1.0, 1.0] {
        f.add(hh.ell(v(s * 1.4, -1.25, -0.15), v(0.6, 0.7, 0.5), M3::ID), 0.25); // cheekbone
    }
    // mouth
    f.sub(hh.ell(v(0.0, -2.2, -1.05), v(1.4, 1.75, 0.74), rot(9.0, 0.0, 0.0)), 0.12);
    let lip =
        vec![v(-1.72, -1.15, -0.35), v(-1.15, -2.02, -0.52), v(0.0, -2.45, -0.42), v(1.15, -2.02, -0.52), v(1.72, -1.15, -0.35)];
    f.add(
        limb(
            &lip.iter().copied().map(|p| hh.p(p)).collect::<Vec<_>>(),
            &[0.26, 0.3, 0.32, 0.3, 0.26].into_iter().map(|q| cfg.pick(q, 0.42)).collect::<Vec<_>>(),
            6,
        ),
        0.12,
    );
    let low = vec![v(-1.72, -1.15, -0.35), v(-1.3, -1.92, -1.6), v(0.0, -2.4, -2.1), v(1.3, -1.92, -1.6), v(1.72, -1.15, -0.35)];
    f.add(
        limb(
            &low.iter().copied().map(|p| hh.p(p)).collect::<Vec<_>>(),
            &[0.26, 0.33, 0.36, 0.33, 0.26].into_iter().map(|q| cfg.pick(q, 0.44)).collect::<Vec<_>>(),
            6,
        ),
        0.12,
    );
    for [x, ll] in
        cfg.choose(&[[-1.05, 0.62], [-0.55, 0.42], [0.5, 0.45], [1.0, 0.7]][..], &[[-1.0, 0.6], [1.0, 0.6]]).iter().copied()
    {
        // crooked upper teeth
        let q = v(x, -2.4 + 0.32 * x * x, -0.55);
        f.add(hh.cone(q, q + v(x * 0.08, 0.05, -ll), cfg.r_feature(0.3), cfg.pick(0.3, 0.52)), 0.03);
    }
    for x in [-1.12, 1.12] {
        // lower tusks
        let q = v(x, -2.05, -1.7);
        f.add(hh.cone(q, q + v(x * 0.12, -0.05, 0.62), cfg.r_feature(0.31), cfg.pick(0.3, 0.54)), 0.03);
    }
    // snub nose
    f.add(hh.ell(v(0.0, -2.3, 0.3), v(0.5, 0.5, 0.42), M3::ID), 0.15);
    for s in [-1.0, 1.0] {
        f.add(hh.sphere(v(s * 0.42, -2.2, 0.16), 0.3), 0.1);
        if cfg.fdm {
            continue;
        }
        f.sub(hh.sphere(v(s * 0.27, -2.66, 0.1), 0.15), 0.04);
    }
    // bulging eyes: ball, pupil, upper lid and pouch
    for s in [-1.0, 1.0] {
        let e = v(s * 1.0, -1.72, 1.02);
        f.sub(hh.sphere(e, 0.95), 0.1);
        f.add(hh.sphere(e, 0.84), 0.02);
        let g = v(s * 0.12, -1.0, -0.22).unit();
        f.sub(hh.sphere(e + g * 0.9, 0.29), 0.03);
        for (zz, r0, sg) in [(0.6, cfg.pick(0.2, 0.3), 1.0), (-0.62, cfg.pick(0.17, 0.28), -1.0)] {
            let pp = [-0.9, -0.5, 0.0, 0.5, 0.9]
                .into_iter()
                .map(|dx| {
                    e + v(
                        dx * 0.95,
                        -(0.84_f64.powi(2) - (dx * 0.72).powi(2) - zz * zz).max(0.0).sqrt() - 0.02,
                        zz - sg * 0.45 * dx * dx,
                    )
                })
                .collect::<Vec<_>>();
            f.add(limb(&pp.iter().copied().map(|p| hh.p(p)).collect::<Vec<_>>(), &vec![r0; 5], 5), 0.08);
        }
        // raised brow
        f.add(
            limb(
                &[v(s * 0.25, -2.15, 1.45), v(s * 0.7, -1.9, 2.1), v(s * 1.45, -1.45, 2.3), v(s * 2.05, -0.75, 1.8)]
                    .into_iter()
                    .map(|p| hh.p(p))
                    .collect::<Vec<_>>(),
                &[0.28, 0.32, 0.3, 0.26].into_iter().map(|q| cfg.pick(q, 0.52)).collect::<Vec<_>>(),
                6,
            ),
            0.15,
        );
        // bat ear with a cupped front
        let (r, u) = (v(s * 1.75, 0.15, 0.5), rot(0.0, s * 62.0, s * 16.0));
        f.add(hh.ell(r + u * v(0.0, 0.0, 1.0), v(0.95, cfg.pick(0.45, 0.72), 1.75), u), 0.2);
        let tip = r + u * v(0.0, 0.1, cfg.pick(3.15, 2.5));
        f.add(hh.cone(r + u * v(0.0, 0.0, 1.7), tip, 0.55, cfg.pick(0.31, 0.54)), 0.25);
        f.sub(hh.ell(r + u * v(0.0, cfg.pick(-0.45, -0.78), 1.25), v(0.55, 0.3, 1.25), u), 0.1);
    }
    // greasy hair
    let mut pts = Vec::new();
    for i in 0..400 {
        // roots: a spiral over the scalp, behind the hairline
        let t = i as f64 / 399.0;
        let z = 1.0 - 1.25 * t;
        let q = (1.0 - z * z).max(0.0).sqrt();
        let a = i as f64 * 2.39996;
        let p = v(q * a.cos(), q * a.sin(), z);
        if p[1] > -0.42 + 0.9 * (0.75 - p[2]).max(0.0) && pts.iter().all(|&o: &V3| (p - o).len() > cfg.pick(0.36, 0.5)) {
            pts.push(p);
        }
    }
    for p in pts.iter().copied() {
        let root = v(0.0, 0.35, 0.6) + v(1.85 * p[0], 1.95 * p[1], 1.7 * p[2]);
        let d = (p + v(0.0, 0.35, 0.55) + rng.normal3(0.0, 1.0) * 0.2).unit();
        let ll = rng.uniform(2.0, 3.3) * (1.0 + 0.35 * p[2].max(0.0));
        let side = d.cross(rng.normal3(0.0, 1.0)).unit();
        let bend = v(0.0, 0.55, -0.35 - 0.5 * (1.0 - p[2])) + side * rng.uniform(-0.5, 0.5);
        let pp = vec![
            root - p * 0.25,
            root + d * ll * 0.4,
            root + d * ll * 0.75 + bend * 0.35 * ll * 0.5,
            root + d * ll * 0.95 + bend * ll * 0.55,
        ];
        if cfg.fdm {
            f.add(limb(&pp.iter().copied().map(|q| hh.p(q)).collect::<Vec<_>>(), &[0.68, 0.66, 0.62, 0.56], 6), 0.06);
            continue;
        }
        let (t0, u2) = (rng.uniform(0.0, 2.0 * PI), d.cross(side));
        for j in 0..3 {
            // three strands, wound a little and meeting at the tip
            let qq = pp
                .iter()
                .copied()
                .zip([0.24, 0.27, 0.2, 0.05].into_iter())
                .enumerate()
                .map(|(i, (q, o))| {
                    q + (side * (t0 + 2.094 * j as f64 + 0.45 * i as f64).cos()
                        + u2 * (t0 + 2.094 * j as f64 + 0.45 * i as f64).sin())
                        * o
                })
                .collect::<Vec<_>>();
            f.add(limb(&qq.iter().copied().map(|q| hh.p(q)).collect::<Vec<_>>(), &[0.33, 0.33, 0.32, 0.3], 6), 0.05);
        }
    }
}

/// Broad flat tongue out of the mouth, over the front rim and down the staves.
fn tongue(cfg: &Cfg, f: &mut Field, seed: u64) {
    let hh = &*HEAD;
    let pp = vec![
        hh.p(v(0.0, -0.6, -1.35)),
        hh.p(v(0.0, -2.2, -1.42)),
        hh.p(v(-0.1, -3.7, -1.85)),
        v(-0.75, -8.6, 9.8),
        v(-1.0, -8.15, 7.4),
        rim(-10.0, 0.42, TH + 0.35),
        rim(-9.0, 0.42, 3.4),
        rim(-14.0, 0.52, 2.0),
        rim(-24.0, 0.55, 1.35),
        rim(-33.0, 0.65, 1.95),
    ];
    let cc = spline(&pp, 9);
    let n = cc.len();
    let ww = linspace(0.0, 1.0, n)
        .map(|t| interp(t, &[0.0, 0.2, 0.55, 0.8, 0.93, 1.0], &[1.05, 1.25, 1.6, 1.5, 1.0, 0.5]))
        .collect::<Vec<_>>();
    let th = cfg.pick(0.42, 0.56);
    let mut ops = Vec::new();
    for i in 0..n - 1 {
        let (c, t) = ((cc[i] + cc[i + 1]) / 2.0, (cc[i + 1] - cc[i]).unit());
        let w = ((i as f64 / n as f64 - 0.12) / 0.25).clamp(0.0, 1.0); // its upper side turns outward as it falls
        let up = v(0.0, -0.2, 1.0) * (1.0 - w) + v(c[0] - TC[0], c[1] - TC[1], 0.0).unit() * w;
        let vv = (up - t * up.dot(t)).unit();
        ops.push((c, M3([vv.cross(t), vv, t]), ww[i], (cc[i + 1] - cc[i]).len()));
    }
    for (c, rr, w, ll) in ops.iter().copied() {
        f.add(Ellipsoid(c, v(w, th * 1.12, (ll * 1.6).max(0.62)), rr), 0.12);
    }
    // centre groove and taste buds on the outer face
    let top = ops.iter().copied().map(|(c, rr, _, _)| c + rr.0[1] * (th * 1.12 + 0.02)).collect::<Vec<_>>();
    let (a, b) = ((n as f64 * 0.2) as usize, n - 6);
    let groove = top[a..b].iter().copied().step_by(4).collect::<Vec<_>>();
    f.sub(limb(&groove, &vec![0.15; groove.len()], 4), 0.14);
    if !cfg.fdm {
        let mut rng = Rng::new(seed);
        for i in a..b {
            let (c, rr, w, _) = ops[i];
            let x = rng.uniform(0.2, 0.75) * w * rng.choice(&[-1.0, 1.0]);
            let q = c
                + rr.0[0] * x
                + rr.0[1] * (th * 1.12 * (1.0 - (x / w).powi(2)).sqrt() - 0.05)
                + rr.0[2] * rng.uniform(-0.2, 0.2);
            f.add(Sphere(q, 0.12), 0.08);
        }
    }
}

fn floor(cfg: &Cfg, f: &mut Field, seed: u64) {
    // duckboard: three slats on two battens
    let bb = Local { c: v(6.3, -6.0, 0.0), r: rot(0.0, 0.0, 44.0), s: 1.0 };
    for y in [-1.6, 1.6] {
        f.add(bb.cuboid(v(0.0, y, 0.25), v(2.25, cfg.pick(0.45, 0.6), cfg.pick(0.45, 0.6)), 0.06, M3::ID), 0.0);
    }
    let wn = Arc::new(Noise3::new(0.5, seed + 5));
    for [x, dy] in [[-1.55, 0.15], [0.0, -0.2], [1.55, 0.05]] {
        let g = Local { c: bb.p(v(x, dy, 0.85)), r: bb.r, s: 1.0 };
        let wn = Arc::clone(&wn);
        let grain = move |p: V3| {
            let d = p - g.c;
            let q = g.r.inv(v(d[0], d[1], 0.0));
            0.06 * wn.at(v(q[0] * 2.2, q[1] * 0.25, 0.0 * p[0] + g.c[0]))
        };
        f.add(
            Displace(g.cuboid(v(0.0, 0.0, 0.0), v(cfg.pick(0.6, 0.64), 2.5, cfg.pick(0.4, 0.56)), 0.1, M3::ID), grain, 0.07),
            0.0,
        );
        for y in [-1.6, 1.6] {
            f.add(g.sphere(v(0.0, y - dy, cfg.pick(0.34, 0.45)), cfg.pick(0.2, 0.3)), 0.0); // peg
        }
    }
    // wash pail on its side, mouth to the front, and the puddle it spilled
    // local z points out of its mouth
    let kk = Local { c: v(-7.1, -4.4, 1.5), r: rot(0.0, 0.0, 24.0) * rot(90.0, 0.0, 0.0), s: 1.0 };
    let (r0, lp) = (1.62, 1.6);
    let ns = 13;
    let pail = move |p: V3| {
        let q = kk.r.inv(p - kk.c);
        let r = (q[0].powi(2) + q[1].powi(2)).sqrt();
        let e = (q[0].atan2(q[1]) * ns as f64 / 2.0).sin().abs() * 2.0 / ns as f64 * r0;
        let o = r - (r0 + q[2] * 0.06 - cfg.pick(0.13, 0.06) * (-(e / 0.11).powi(2)).exp());
        let o = smin(o, ((r - r0 - 0.02).powi(2) + ((q[2] - 0.05).abs() - 0.85).powi(2)).sqrt() - cfg.pick(0.26, 0.34), 0.03);
        let cup = (r - (r0 - cfg.pick(0.62, 1.12))).max(-(q[2] + lp - 0.7));
        o.max(q[2].abs() - lp).max(-cup) * 0.9
    };
    f.add(Func(pail, kk.c - V3::splat(2.6), kk.c + V3::splat(2.6)), 0.0);
    let m = kk.p(v(0.0, 0.0, lp));
    for [dx, dy, a, b] in [[-0.1, -0.3, 1.2, 0.9], [0.6, -1.2, 1.5, 0.9], [2.2, -1.8, 1.3, 0.7]] {
        f.add(Ellipsoid(v(m[0] + dx, m[1] + dy, 0.28), v(a, b, 0.34), M3::ID), 0.35);
    }
    // long-handled dipper leaning on the back of the tub, its cup tipped on the flagstones
    let end = rim(133.0, 0.3, 6.6);
    let qq = Local { c: v(6.3, 5.9, 1.12), r: rot(0.0, 0.0, 40.0) * rot(24.0, 0.0, 0.0), s: 1.0 };
    let cup = move |p: V3| {
        let q = qq.r.inv(p - qq.c);
        let r = (q[0].powi(2) + q[1].powi(2)).sqrt();
        let o = smin(
            (r - 1.3).max(q[2].abs() - 1.05),
            ((r - 1.27).powi(2) + (q[2] - 0.35).powi(2)).sqrt() - cfg.pick(0.24, 0.32),
            0.04,
        );
        smax(o, -(r - cfg.pick(0.68, 0.46)).max(cfg.pick(-0.35, 0.3) - q[2]), 0.05)
    };
    f.add(Func(cup, qq.c - V3::splat(1.9), qq.c + V3::splat(1.9)), 0.0);
    let side = qq.c + (v(end[0], end[1], qq.c[2]) - qq.c).unit() * 1.1;
    f.add(Cone(side, end, cfg.pick(0.4, 0.54), cfg.pick(0.4, 0.54)), 0.0);
    // toadstools at the back of the tub
    for [x, y, h, r, lean] in
        [[-2.6, 4.9, 2.3, 1.1, -0.25], [-4.3, 4.3, 1.5, 0.85, -0.2], [-3.5, 6.2, 1.1, 0.7, 0.1], [-0.9, 5.2, 1.2, 0.75, 0.15]]
    {
        let c = v(x + lean, y + 0.15, h);
        f.add(Cone(v(x, y, -0.2), c, cfg.pick(0.42, 0.55), cfg.pick(0.36, 0.55)), 0.05);
        f.add(
            Func(
                move |p: V3| {
                    smax(
                        ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2) + ((p[2] - c[2]) * 1.15).powi(2)).sqrt() - r,
                        c[2] - cfg.pick(0.12, 0.4) - p[2],
                        0.2,
                    )
                },
                c - V3::splat(r) - V3::splat(0.2),
                c + V3::splat(r) + V3::splat(0.2),
            ),
            0.12,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1942;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.085, 0.086));
    let hb = cfg.vox(0.11); // tub and floor
    let mut rng = Rng::new(seed);
    let clip = |mut f: Field| -> Result<_> {
        f.map(|p, d| d.max(((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.2)).max(-0.6 - p[2])));
        f.to_solid()
    };
    // tub
    let mut t = Field::new(v(-6.3, TC[1] - 6.3, -0.8), v(6.3, TC[1] + 6.3, TH + 1.0), hb);
    t.add(tub(cfg, seed), 0.0);
    for [z, n] in [[1.05, 26.0], [3.05, 27.0]] {
        t.add(hoop(cfg, z, n), 0.05);
    }
    slime(cfg, &mut t, &mut rng);
    // imp
    let mut f = Field::new(v(-10.5, -10.8, 1.0), v(8.5, 6.0, 21.5), h);
    trunk(cfg, &mut f);
    legs(cfg, &mut f);
    arms(cfg, &mut f);
    if !cfg.fdm {
        // pebbled, wrinkled skin
        let (coarse, fine) = (Noise3::new(0.42, seed + 7), Noise3::new(0.9, seed + 8));
        f.ripple(0.3, |p| 0.055 * coarse.at(p) + 0.03 * fine.at(p));
    }
    fundoshi(cfg, &mut f);
    head(cfg, &mut f, &mut rng);
    tongue(cfg, &mut f, seed + 9);
    // floor
    let mut g = Field::new(v(-r_top, -r_top, -0.7), v(r_top, r_top, 7.4), hb);
    floor(cfg, &mut g, seed);
    let head_top = HEAD.p(v(0.0, 0.3, 2.4))[2];
    let m = clip(t)?.union(&f.to_solid()?).union(&clip(g)?);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    let m = base.union(&m.translate(0.0, 0.0, hh));
    let m = largest(m);
    figure(m, &[("head_top", head_top)])
}

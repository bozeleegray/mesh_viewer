//! Redcap, Small, 25 mm base: the murderous goblin of the ruined peel towers of the Scottish Borders, who keeps his cap
//! red by dipping it in the blood of travellers.
use crate::bases::Stones;
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, Pair, V3, interp, linspace, modulo, rot, v};
use crate::kits::common::arange;
use crate::kits::common::arclen;
use crate::kits::limbs::{FlatCone, limb};
use crate::kits::limbs::{along, seg};
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::add;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Local, Prim, Ring, Sphere, smax, smin};
use crate::{Built, Cfg, Result, figure};
use manifold_csg::Manifold;
use std::f64::consts::PI;
use std::sync::Arc;
use std::sync::LazyLock;

static HEAD: LazyLock<Local> = LazyLock::new(|| Local { c: v(-0.15, -2.9, 14.6), r: rot(-11.0, 5.0, -14.0), s: 1.26 });
static HELM: LazyLock<Local> = LazyLock::new(|| Local { c: v(-3.0, -4.5, 1.95), r: rot(-4.0, -5.0, -10.0), s: 1.05 });
const HIP: Pair<V3> = Pair([v(-1.5, 0.8, 8.3), v(1.5, 1.2, 8.2)]);
const KNEE: Pair<V3> = Pair([v(-3.3, -3.0, 9.2), v(3.5, -0.5, 5.0)]);
const ANK: Pair<V3> = Pair([v(-3.0, -2.8, 5.4), v(3.5, 2.6, 1.6)]);
static TOE: LazyLock<Pair<V3>> = LazyLock::new(|| Pair([v(-0.12, -1.0, -0.1).unit(), v(0.42, -1.0, 0.0).unit()]));
const SHO: Pair<V3> = Pair([v(-3.0, -0.7, 13.0), v(3.0, -0.5, 13.0)]);
const ELB: Pair<V3> = Pair([v(-6.1, -0.4, 11.9), v(6.1, 1.0, 10.9)]);
const WRI: Pair<V3> = Pair([v(-6.3, -3.4, 12.9), v(6.3, -1.9, 11.6)]);
const PIKE: V3 = v(6.35, -3.3, 12.2);
static PIKE_AX: LazyLock<V3> = LazyLock::new(|| v(0.035, 0.06, 1.0).unit());
fn torso(f: &mut Field) {
    f.add(Ellipsoid(v(0.0, 1.1, 8.7), v(2.5, 2.0, 1.5), M3::ID), 0.3);
    f.add(Ellipsoid(v(0.0, 0.1, 10.1), v(2.5, 2.2, 1.8), rot(12.0, 0.0, 0.0)), 0.6); // paunch
    f.add(Ellipsoid(v(0.0, -0.2, 12.2), v(2.8, 2.0, 2.1), rot(28.0, 0.0, 0.0)), 0.6);
    f.add(Ellipsoid(v(0.0, 0.6, 13.2), v(2.3, 1.5, 1.3), rot(30.0, 0.0, 0.0)), 0.5); // hunched back
    f.add(Cone(SHO[-1.0].zip(v(0.8, 1.0, 1.0), |a, b| a * b), SHO[1.0].zip(v(0.8, 1.0, 1.0), |a, b| a * b), 1.05, 1.05), 0.5);
}

fn limbs(cfg: &Cfg, f: &mut Field) {
    f.add(Cone(v(0.0, -0.6, 13.4), HEAD.p(v(0.0, 0.6, -0.2)), 1.35, 1.2), 0.5);
    for s in [-1.0, 1.0] {
        let (hp, kn, an) = (HIP[s], KNEE[s], ANK[s]);
        f.add(Cone(hp, kn, 1.6, 1.12), 0.5);
        f.add(seg(hp, kn, 1.55), 0.4);
        f.add(Sphere(kn, 1.2), 0.3);
        f.add(Cone(kn, an, 1.0, 0.8), 0.3);
        // breeches bagging over the knee and creased behind it
        let (d, u) = ((kn - hp).unit(), (an - kn).unit());
        let b = d.cross(u).unit();
        for V3([t, r0, w]) in
            cfg.choose(vec![v(0.35, 1.5, 0.28), v(0.58, 1.42, 0.3), v(0.8, 1.25, 0.32)], vec![v(0.7, 1.35, 0.4)])
        {
            let c = hp + (kn - hp) * t;
            let n = b.cross(d);
            let pp = linspace(-0.6, 3.9, 8)
                .map(|q| c + (b * q.cos() + n * q.sin()) * r0 * 0.93 + d * 0.5 * (2.0 * q + t * 9.0).sin())
                .collect::<Vec<_>>();
            f.add(limb(&pp, &[w * 0.6, w, w, w * 0.6], 5), 0.3);
        }
        for (j, o) in cfg.choose(vec![0.35, 0.95], vec![]).into_iter().enumerate() {
            // cloth pulled into the boot
            let pp = linspace(-0.4, 3.5, 8)
                .map(|q| {
                    kn + u * o
                        + (b * q.cos() - u.cross(b) * q.sin()) * (1.13 - 0.1 * j as f64)
                        + u * 0.3 * (2.0 * q + 2.0 * j as f64).cos()
                })
                .collect::<Vec<_>>();
            f.add(limb(&pp, &[0.12, 0.22, 0.24, 0.12], 5), 0.16);
        }
        // arms: shirt sleeve rolled above the elbow, sinewy forearm
        let (sh, el, wr) = (SHO[s], ELB[s], WRI[s]);
        let d = (el - sh).unit();
        f.add(Ellipsoid(sh + d * 0.4, v(1.3, 1.25, 1.2), M3::ID), 0.4);
        f.add(Cone(sh, el - d * 0.7, 1.08, 1.0), 0.4);
        let rr = along(d);
        for (j, t) in cfg.choose(vec![1.0, 1.6, 2.2], vec![1.5]).into_iter().enumerate() {
            let a0 = 1.3 * j as f64;
            let pp = linspace(0.0, 3.6, 7)
                .map(|q| {
                    sh + d * (t + 0.22 * (2.0 * q + j as f64).sin())
                        + (rr.0[0] * (q + a0).cos() + rr.0[1] * (q + a0).sin()) * 1.02
                })
                .collect::<Vec<_>>();
            f.add(limb(&pp, &[0.15, 0.26, 0.26, 0.15], 5), 0.22);
        }
        let q = el - d * 0.72;
        for (o, r) in [(0.0, 0.36), (0.42, 0.33)] {
            f.add(
                Ring(q - d * o, (d + v(0.1, 0.06, 0.0) * (if o != 0.0 { 1.0 } else { -1.0 })).unit(), 0.92, cfg.pick(r, 0.42)),
                0.06,
            );
        }
        f.add(Cone(q, el, 0.8, 0.68), 0.06);
        f.add(Sphere(el, 0.74), 0.2);
        f.add(Cone(el, wr, 0.68, 0.5), 0.2);
        f.add(seg(el, el + (wr - el) * 0.72, 0.84), 0.25);
        if !cfg.fdm {
            // tendons and veins
            let rr = along(wr - el);
            for q in [0.4_f64, 1.5, 2.7, 4.2] {
                let o = rr.0[0] * q.cos() + rr.0[1] * q.sin();
                f.add(
                    limb(
                        &[el + o * 0.55, el + (wr - el) * 0.4 + o * 0.78, el + (wr - el) * 0.75 + o * 0.6, wr + o * 0.42],
                        &[0.16, 0.2, 0.18, 0.14],
                        5,
                    ),
                    0.18,
                );
            }
        }
    }
}

/// Point on the belt line at azimuth a (0 = front, positive toward its left).
fn ring(a: f64, z: f64, r: f64) -> V3 {
    v((2.72 + r) * a.sin(), 0.75 - (2.42 + r) * a.cos(), z)
}

/// Leather shell over the torso field T, laced down the front, with split and ragged skirts below the belt.
fn jerkin(cfg: &Cfg, f: &mut Field, tt: &Field, _rng: &mut Rng) {
    let (n1, n2) = (Noise3::new(1.5, 51), Noise3::new(0.5, 52));
    f.map_box(v(-4.6, -5.0, 5.5), v(4.6, 5.0, 15.5), |p, d| {
        let (x, y, z) = (p[0], p[1], p[2]);
        if !(z > 5.5 && z < 15.5 && x.abs() < 4.6 && y > -5.0 && y < 5.0) {
            return d;
        }
        let t = tt.sample(p);
        let crease = 0.15 * n1.at(v(x, y, z * 1.6)) + cfg.pick(0.03, 0.0) * n2.at(v(x, y, z));
        let a = x.atan2(0.75 - y);
        let front =
            if y < 0.0 { (x + 0.12 * (1.7 * z).sin()).abs() - (0.26 + 0.07 * (z - 10.2).max(0.0).powf(1.3)) } else { 1.0 };
        let shell = t - cfg.pick(0.34, 0.45) - crease;
        // back seam and its stitches
        let seam = (if y > 1.0 { 0.16 * (-(x / 0.13).powi(2)).exp() } else { 0.0 }) * cfg.pick(1.0, 0.0);
        let seam = seam
            - (if y > 1.0 {
                if x.abs() < 0.42 { 0.2 * (-((modulo(z * 1.5, 1.0) - 0.5) / 0.2).powi(2)).exp() } else { 0.0 }
            } else {
                0.0
            }) * cfg.pick(1.0, 0.0);
        let shell = shell + seam;
        let hem = -cfg.pick(0.1, 0.0) * (-((front - 0.2) / 0.14).powi(2)).exp(); // raised edge along the lacing
        let shell = smax((shell + hem).max(8.7 - z), 0.0 - front, cfg.pick(0.08, 0.35));
        let shell = shell.max(x.abs() - 3.05 - 0.1 * (5.0 * z).sin());
        let d = smin(d, shell, 0.05);
        // skirts: folded leather hanging from the belt, open in front, split at the sides, torn at the hem
        let g = ((9.3 - z) / 3.4).clamp(0.0, 1.0);
        let fold = 0.24 * g * (9.0 * a + 0.8).sin() + 0.12 * g * (17.0 * a).sin();
        let rho = 1.0 / ((a.sin() / (2.62 + 1.15 * g)).powi(2) + (a.cos() / (2.35 + 1.05 * g)).powi(2)).sqrt();
        let r = x.hypot(y - 0.75);
        let out = (r - rho - fold) * 0.9;
        let th = cfg.pick(1.25, 1.8);
        let tear = 6.05 + 0.32 * (modulo(a * 2.55, 2.0) - 1.0).abs() + 0.35 * (6.3 * a + 1.0).sin();
        let gap = (a.abs() - 0.62).min((a.abs() - 1.75).abs() - 0.09 * g * 2.0);
        let sk = smax(smax(out, -(out + th), 0.1), (tear - z).max(z - 9.4), 0.35);
        let sk = smax(sk, -gap * 2.6, 0.35);
        smin(d, sk, 0.05)
    });
    // lacing
    let zs: &[f64] = if cfg.fdm { &[] } else { &[10.2, 10.9, 11.6, 12.3] };
    let ff = |px: f64, pz: f64| tt.surface_point(v(px, 0.4, pz), v(0.0, -1.0, -0.05), 40.0);
    for (i, z0) in zs.iter().copied().enumerate() {
        for s in [-1.0, 1.0] {
            let w = 0.62 + 0.07 * i as f64;
            let (p, q) = (ff(-s * w, z0), ff(s * w, z0 + cfg.pick(0.62, 0.7)));
            let c = ff(0.0, z0 + 0.32);
            let (Some(p), Some(q), Some(c)) = (p, q, c) else { continue };
            let o = v(0.0, -0.27, 0.0);
            f.add(limb(&[p + o, c + o * 0.9, q + o], &vec![cfg.pick(0.24, 0.32); 3], 4), 0.08);
            f.add(Sphere(p + o, cfg.pick(0.25, 0.36)), 0.05);
        }
    }
}

fn belt(cfg: &Cfg, f: &mut Field, _rng: &mut Rng) {
    let zb = 9.25;
    for a in linspace(0.0, 2.0 * PI, 44 + 1).take(44) {
        let tilt = zb - 0.12 * a.cos();
        let yaw = (2.42 * a.sin()).atan2(2.72 * a.cos()).to_degrees();
        f.add(Cuboid(ring(a, tilt, 0.12), v(0.34, cfg.pick(0.34, 0.5), 0.55), 0.1, rot(0.0, 0.0, yaw)), 0.04);
    }
    for dz in cfg.choose(vec![-0.42, 0.42], vec![]) {
        // raised edges
        let pp = linspace(0.0, 2.0 * PI, 25).map(|a| ring(a, zb + dz - 0.12 * a.cos(), 0.32)).collect::<Vec<_>>();
        f.add(limb(&pp, &vec![0.24; 3], 3), 0.06);
    }
    let b = ring(0.0, zb - 0.12, 0.42);
    f.add(Cuboid(b, v(0.85, 0.3, 0.8), 0.18, M3::ID), 0.03);
    f.sub(Cuboid(b - v(0.0, 0.4, 0.0), v(0.48, 0.25, 0.44), 0.08, M3::ID), 0.03);
    f.add(Cone(b + v(-0.1, -0.12, 0.0), b + v(0.55, -0.15, 0.0), cfg.pick(0.17, 0.25), cfg.pick(0.17, 0.25)), 0.03);
    // belt end
    f.add(
        limb(&[b + v(0.7, 0.1, 0.0), b + v(1.25, 0.05, -0.5), b + v(1.35, -0.1, -1.7)], &vec![cfg.pick(0.34, 0.54); 3], 5),
        0.05,
    );
    // dirk in its sheath, on its left hip
    let p = ring(1.25, zb - 0.1, 0.75);
    let d = v(0.28, 0.42, -1.0).unit();
    let sd = d.cross(ring(1.25, 0.0, 0.0) - v(0.0, 0.75, 0.0)).unit();
    f.add(FlatCone::new(p - d * 0.2, p + d * 3.1, 0.62, 0.32, cfg.pick(0.72, 1.05), sd).rounded(0.2), 0.06);
    f.add(Sphere(p + d * 3.35, cfg.pick(0.4, 0.52)), 0.05);
    f.add(Cuboid(p - d * 0.3, v(0.95, cfg.pick(0.34, 0.5), 0.28), 0.12, M3([sd, d.cross(sd), d])), 0.03);
    f.add(Cone(p - d * 0.3, p - d * 1.6, cfg.pick(0.34, 0.5), cfg.pick(0.42, 0.52)), 0.03);
    if !cfg.fdm {
        for t in [0.75, 1.1, 1.45] {
            f.add(Ring(p - d * t, d.unit(), 0.36, 0.13), 0.03);
        }
    }
    f.add(Sphere(p - d * 1.8, cfg.pick(0.52, 0.6)), 0.03);
    f.add(Cone(p, ring(1.25, zb - 0.1, 0.0), 0.45, 0.45), 0.1);
    // dungeon keys on a ring, on its right hip
    let c = ring(-1.05, zb - 1.0, 1.0);
    let n = (ring(-1.05, 0.0, 0.0) - v(0.0, 0.75, 0.0)).unit();
    f.add(Cone(ring(-1.05, zb, 0.0), c + v(0.0, 0.0, 0.55), cfg.pick(0.32, 0.5), cfg.pick(0.32, 0.5)), 0.05);
    f.add(Ring(c, n.unit(), 0.64, cfg.pick(0.31, 0.5)), 0.04);
    let sd = n.cross(v(0.0, 0.0, 1.0)).unit();
    for q in cfg.choose(vec![-0.45, 0.4], vec![0.0]) {
        let e = (v(0.0, 0.0, -1.0) + sd * q).unit();
        let k0 = c + e * 0.75 + n * 0.1;
        let rr = cfg.pick(0.31, 0.5);
        f.add(Ring(k0 + e * 0.25, n.unit(), 0.38, cfg.pick(0.31, 0.5)), 0.03);
        f.add(Cone(k0 + e * 0.6, k0 + e * 2.3, rr, rr), 0.03);
        let x = n.cross(e).unit() * (if q > 0.0 { 1.0 } else { -1.0 });
        for t in cfg.choose(vec![1.75, 2.25], vec![2.0]) {
            f.add(Cone(k0 + e * t, k0 + e * t + x * 0.62, cfg.pick(0.32, 0.5), cfg.pick(0.32, 0.5)), 0.02);
        }
    }
}

/// Iron boot: a thick sole, a plated foot, and a riveted shaft of three lames under a rolled top.
fn boot(cfg: &Cfg, f: &mut Field, s: f64) {
    let (an, kn, tf) = (ANK[s], KNEE[s], TOE[s]);
    let up = tf.cross(v(0.0, 0.0, 1.0)).cross(tf).unit();
    let mut bb = Local { c: an, r: M3([up.cross(-tf) * -1.0, -tf, up]), s: 1.0 };
    if bb.r.0[0].cross(bb.r.0[1]).dot(bb.r.0[2]) < 0.0 {
        bb.r.0[0] = bb.r.0[0] * -1.0;
    }
    f.add(bb.cuboid(v(0.0, -0.85, -1.3), v(1.12, 2.15, 0.3), 0.22, M3::ID), 0.02); // sole
    f.add(bb.ell(v(0.0, -2.0, -1.3), v(1.3, 1.3, 0.3), M3::ID), 0.08);
    f.add(bb.ell(v(0.0, -1.35, -0.75), v(1.12, 1.85, 0.95), M3::ID), 0.15); // foot
    f.add(bb.ell(v(0.0, 0.25, -0.45), v(1.05, 1.1, 1.1), M3::ID), 0.2); // heel
    f.add(bb.ell(v(0.0, -2.35, -0.72), v(1.24, 1.05, 0.85), M3::ID), 0.03); // toe cap
    if !cfg.fdm {
        for (y, w, z) in [(-0.55, 1.1, 0.3), (-1.2, 1.14, 0.12)] {
            // lames over the instep
            let pp = linspace(-1.35, 1.35, 9)
                .map(|q| bb.p(v(w * 1.02 * q.sin(), y - 0.25 * q.cos(), -1.0 + (z + 1.02) * q.cos())))
                .collect::<Vec<_>>();
            f.add(limb(&pp, &vec![0.26; 3], 3), 0.05);
        }
    }
    for q in cfg.choose(vec![-0.8_f64, 0.0, 0.8], vec![]) {
        f.add(bb.sphere(v(1.12 * q.sin(), -1.75, -0.72 + 0.83 * q.cos()), 0.2), 0.02);
    }
    let d = kn - an;
    let rr = along(d);
    let r = |t: f64| 1.08 + 0.42 * t;
    let top = 0.74;
    f.add(Cone(an, an + d * (top - 0.04), r(0.0), r(top)), 0.12);
    f.add(Cone(an + d * 0.5, kn, 1.12, 1.12), 0.12); // breeches tucked in
    for t in [0.06, 0.3, 0.53] {
        let n = 26;
        for i in 0..n {
            // lame edges, dipping to a point in front
            let (q0, q1) = (2.0 * PI * i as f64 / n as f64, 2.0 * PI * (i as f64 + 1.0) / n as f64);
            let pt = |q: f64| {
                an + d * t + (rr.0[0] * q.cos() + rr.0[1] * q.sin()) * (r(t) + 0.02)
                    - d.unit() * 0.3 * ((rr.0[0] * q.cos() + rr.0[1] * q.sin()).dot(tf)).max(0.0).powi(3)
            };
            f.add(Cone(pt(q0), pt(q1), cfg.pick(0.24, 0.3), cfg.pick(0.24, 0.3)), 0.09);
        }
        for q in &linspace(0.0, 2.0 * PI, cfg.choose(7, 1) + 1).take(cfg.choose(7, 1)).collect::<Vec<_>>()[..cfg.choose(7, 0)] {
            let o = rr.0[0] * (q + 0.3).cos() + rr.0[1] * (q + 0.3).sin();
            f.add(Sphere(an + d * (t + 0.1) + o * (r(t + 0.1) + 0.02), 0.2), 0.02);
        }
    }
    f.add(Ring(an + d * top, d.unit(), r(top) + 0.02, cfg.pick(0.35, 0.45)), 0.04);
}

fn head(cfg: &Cfg, f: &mut Field, _rng: &mut Rng) {
    let hh = *HEAD;
    f.add(hh.ell(v(0.0, 0.15, 0.4), v(1.6, 1.75, 1.55), M3::ID), 0.4);
    f.add(hh.ell(v(0.0, -0.9, -0.55), v(1.35, 1.1, 1.1), M3::ID), 0.3);
    f.add(hh.cone(v(0.0, -0.4, -1.5), v(0.0, -1.55, -2.3), 0.95, 0.6), 0.3); // dropped jaw
    f.add(hh.ell(v(0.0, -1.8, -2.45), v(0.5, 0.42, 0.4), M3::ID), 0.25); // jutting chin
    // hooked nose
    f.add(
        limb(
            &[v(0.0, -1.45, 0.8), v(0.0, -2.1, 0.55), v(0.0, -2.65, 0.1), v(0.0, -2.7, -0.4)]
                .into_iter()
                .map(|p| hh.p(p))
                .collect::<Vec<_>>(),
            &[0.36, 0.46, 0.46, 0.3],
            6,
        ),
        0.14,
    );
    for s in [-1.0, 1.0] {
        if !cfg.fdm {
            f.add(hh.ell(v(s * 0.36, -2.05, -0.12), v(0.27, 0.36, 0.26), M3::ID), 0.08);
        }
        f.add(hh.ell(v(s * 1.12, -1.25, -0.3), v(0.52, 0.6, 0.42), rot(0.0, s * 25.0, 0.0)), 0.35); // cheekbone
        // big sunken eyes, half lidded
        let e = v(s * 0.78, -1.36, 0.42);
        f.sub(hh.sphere(e + v(0.0, -0.2, 0.0), 0.62), 0.08);
        f.add(hh.sphere(e, 0.52), 0.02);
        if !cfg.fdm {
            f.sub(hh.sphere(e + v(-s * 0.03, -0.56, -0.02), 0.2), 0.05);
            // bag under the eye
            f.add(
                limb(
                    &[v(s * 0.3, -1.85, 0.1), v(s * 0.75, -1.9, -0.1), v(s * 1.2, -1.55, 0.15)]
                        .into_iter()
                        .map(|p| hh.p(p))
                        .collect::<Vec<_>>(),
                    &[0.15, 0.17, 0.13],
                    5,
                ),
                0.07,
            );
        }
        f.add(
            limb(
                &[v(s * 0.14, -1.85, 0.78), v(s * 0.7, -1.88, 1.12), v(s * 1.3, -1.45, 1.22), v(s * 1.6, -0.85, 0.95)]
                    .into_iter()
                    .map(|p| hh.p(p))
                    .collect::<Vec<_>>(),
                &[0.32, 0.36, 0.34, 0.27].into_iter().map(|q| cfg.pick(q, 0.5)).collect::<Vec<_>>(),
                6,
            ),
            0.1,
        );
    }
    // gape and teeth
    f.sub(hh.ell(v(0.0, -1.8, -1.32), v(1.06, cfg.pick(0.66, 0.5), 0.72), rot(10.0, 0.0, 0.0)), 0.08);
    let lip = |x: f64, z: f64, y0: f64| hh.p(v(x, y0 + 0.5 * x * x, z));
    let xs = [-1.12, -0.6, 0.0, 0.6, 1.12];
    f.add(
        limb(
            &xs.iter().copied().map(|x| lip(x, -0.62 - 0.3 * x * x, -1.98)).collect::<Vec<_>>(),
            &vec![cfg.pick(0.23, 0.42); 3],
            5,
        ),
        0.07,
    );
    f.add(
        limb(
            &xs.iter().copied().map(|x| lip(x, -2.02 + 0.55 * x * x, -1.9)).collect::<Vec<_>>(),
            &vec![cfg.pick(0.23, 0.42); 3],
            5,
        ),
        0.07,
    );
    for [x, ll] in cfg.choose(
        vec![[-0.88, 0.95], [-0.45, 0.6], [-0.02, 0.72], [0.42, 0.52], [0.86, 1.05]],
        vec![[-0.7, 0.8], [0.0, 0.6], [0.7, 0.85]],
    ) {
        let q = v(x, -1.92 + 0.48 * x * x, -0.62 - 0.25 * x * x);
        f.add(hh.cone(q, q + v(0.0, -0.1, -ll), cfg.pick(0.24, 0.4), cfg.pick(0.19, 0.34)), 0.05);
    }
    for [x, ll] in cfg.choose(vec![[-0.6, 0.72], [-0.2, 0.45], [0.22, 0.52], [0.62, 0.62]], vec![]) {
        let q = v(x, -1.84 + 0.45 * x * x, -1.95 + 0.35 * x * x);
        f.add(hh.cone(q, q + v(0.0, -0.05, ll), 0.22, 0.18), 0.05);
    }
    // long ears, notched and cupped
    for s in [-1.0, 1.0] {
        let (r, t) = (hh.p(v(s * 1.45, -0.1, 0.1)), hh.p(v(s * 3.7, 1.15, 0.85 - 0.25 * s)));
        let n = (hh.r * v(-s * 0.25, -1.0, 0.1)).unit();
        let sd = (t - r).unit().cross(n);
        f.add(FlatCone::new(r, t, 0.88, cfg.pick(0.32, 0.5), cfg.pick(0.82, 1.25), sd).rounded(0.2), 0.12);
        let m = r + (t - r) * 0.36;
        f.sub(Ellipsoid(m + n * cfg.pick(0.58, 0.72), v(0.42, 0.36, 1.15), M3([sd.unit(), n, (t - r).unit()])), 0.1);
        if s < 0.0 && !cfg.fdm {
            f.sub(Sphere(r + (t - r) * 0.62 - sd.unit() * 0.62, 0.28), 0.04);
        }
    }
    for V3([x, y, z]) in cfg.choose(vec![v(1.15, -1.75, -0.35), v(-0.25, -2.75, 0.42)], vec![]) {
        // warts
        f.add(hh.sphere(v(x, y, z), 0.2), 0.04);
    }
}

fn lock(f: &mut Field, pp: &[V3], r: f64, rng: &mut Rng, n: usize, w: f64) {
    let pp = pp.iter().copied().map(|p| p).collect::<Vec<_>>();
    let d = (pp[pp.len() - 1] - pp[0]).unit();
    let sd = d.cross(v(0.3, -0.8, 0.4)).unit();
    for j in 0..n {
        let o = (j as f64 - (n as f64 - 1.0) / 2.0) * w;
        let qq = pp
            .iter()
            .copied()
            .enumerate()
            .map(|(i, p)| {
                p + sd * o * (1.0 - 0.6 * i as f64 / (pp.len() as f64 - 1.0)) * 1.4 + rng.normal3(0.0, 1.0) * 0.05 * i as f64
            })
            .collect::<Vec<_>>();
        f.add(limb(&qq, &[r, r * 1.05, r, r * 0.92], 5), 0.04);
    }
}

/// Grisly hair from under the brim to the shoulders and down the hunched back; a thin beard.
fn hair(cfg: &Cfg, f: &mut Field, body: &Field, rng: &mut Rng) {
    let hh = *HEAD;
    let r = cfg.pick(0.325, 0.52);
    let ns = cfg.choose(3, 1);
    for (_, a) in linspace(84.0, 276.0, cfg.choose(17, 9)).enumerate() {
        let t = a.to_radians();
        let (x, y) = (1.62 * t.sin(), 0.15 - 1.78 * t.cos());
        let back = (-t.cos()).max(0.0);
        let s = if x > 0.0 { 1.0 } else { -1.0 };
        let q = v(x, y, 0.75);
        let ll = 3.5 + 1.0 * back + rng.uniform(-0.5, 0.6);
        let mut pp = vec![
            hh.p(q.zip(v(0.92, 0.92, 1.0), |a, b| a * b)),
            hh.p(q + v(x * 0.22, 0.35 * back, -1.1)),
            hh.p(q + v(x * 0.34 + rng.uniform(-0.2, 0.2), 0.75 * back + 0.25, -0.6 * ll)),
            hh.p(q + v(x * 0.52 + rng.uniform(-0.25, 0.25), 1.25 * back + 0.35, -ll)),
        ];
        if back > 0.3 {
            // over the hunched back: on its surface, spreading downward
            let x0 = pp[0][0];
            pp.truncate(1);
            for (j, e) in [72.0_f64, 42.0, 14.0, -10.0 - rng.uniform(0.0, 12.0)].into_iter().enumerate() {
                let (xw, e) = (x0 * (1.0 + 0.16 * j as f64) + rng.uniform(-0.12, 0.12), e.to_radians());
                let d = v(x0 * 0.05, e.cos(), e.sin()).unit();
                if let Some(q) = body.surface_point(v(xw * 0.9, 0.3, 12.1), d, 40.0) {
                    pp.push(q + d * 0.24);
                }
            }
        } else {
            for j in 2..4 {
                // clear of the shoulders
                let vv = body.sample(pp[j]);
                if vv < 0.2 {
                    pp[j] = pp[j] + v(s * 0.25, -0.8, 0.1) * (0.25 - vv).min(1.3);
                }
            }
        }
        lock(f, &pp, r, rng, ns, 0.22);
    }
    for [x, ll] in
        cfg.choose(vec![[-0.62, 0.9], [-0.32, 1.4], [0.0, 1.9], [0.32, 1.5], [0.62, 1.0]], vec![[-0.32, 1.2], [0.3, 1.5]])
    {
        let q = v(x, -1.85 + 0.7 * x * x, -2.75 + 0.3 * x.abs());
        let q = hh.p(q);
        let pp = vec![
            q + v(0.0, 0.1, 0.25),
            q + v(x * 0.2, -0.1, -0.35 * ll),
            q + v(x * 0.1 + 0.1, 0.15, -0.75 * ll),
            q + v(-x * 0.3 + 0.05, 0.05, -1.15 * ll),
        ];
        lock(f, &pp, r, rng, cfg.choose(2, 1), 0.22);
    }
}

/// Tall wool cap, slumped to its right over a rolled brim, soaked and dripping.
fn cap(cfg: &Cfg, f: &mut Field, _rng: &mut Rng) {
    let hh = *HEAD;
    let cc = spline(
        &[
            v(0.0, 0.15, 0.8),
            v(0.05, 0.25, 2.2),
            v(-0.1, 0.5, 3.6),
            v(-0.8, 0.85, 4.8),
            v(-2.0, 1.2, 5.2),
            v(-3.0, 1.5, 4.5),
            v(-3.55, 1.7, 3.3),
        ]
        .into_iter()
        .map(|p| hh.p(p))
        .collect::<Vec<_>>(),
        12,
    );
    let ll = arclen(&cc);
    let u: Vec<f64> = ll.iter().map(|l| l / ll[ll.len() - 1]).collect();
    let rr: Vec<f64> =
        u.iter().map(|&u| interp(u, &[0.0, 0.12, 0.3, 0.5, 0.7, 0.88, 1.0], &[1.95, 2.0, 1.6, 1.18, 0.82, 0.56, 0.5])).collect();
    for i in 0..cc.len() - 1 {
        f.add(Cone(cc[i], cc[i + 1], rr[i], rr[i + 1]), 0.02);
    }
    // heavy folds where the wool sinks and bends, each running part of the way round
    let sag = [
        [0.2, -0.4, 4.4, 0.34, 0.5],
        [0.3, 1.7, 3.9, 0.32, -0.6],
        [0.4, -1.6, 3.6, 0.3, 0.5],
        [0.47, 0.6, 3.6, 0.28, -0.4],
        [0.56, 2.6, 3.8, 0.27, 0.4],
        [0.65, 0.0, 3.4, 0.24, -0.3],
        [0.76, 1.6, 3.6, 0.22, 0.2],
    ];
    for [t, a0, span, w, sl] in sag.iter().copied() {
        let mut pp = Vec::new();
        for q in linspace(0.0, 1.0, 8) {
            let vv = t + sl * 0.12 * (q - 0.5);
            let i = u.partition_point(|&u| u < vv).clamp(1, cc.len() - 2);
            let rrr = along(cc[i + 1] - cc[i - 1]);
            let a = a0 + span * q;
            pp.push(cc[i] + (rrr.0[0] * a.cos() + rrr.0[1] * a.sin()) * rr[i] * 0.95);
        }
        f.add(limb(&pp, &[w * 0.45, w, w * 1.05, w, w * 0.4], 5), cfg.pick(0.2, 0.3));
    }
    // rolled brim, lumpy
    let n = 34;
    let bb = |a: f64| hh.p(v(1.86 * a.sin(), 0.15 - 2.0 * a.cos(), 1.45 + 0.4 * a.cos() - 0.1 * (3.0 * a).sin()));
    for i in 0..n {
        let (a, b) = (2.0 * PI * i as f64 / n as f64, 2.0 * PI * (i as f64 + 1.0) / n as f64);
        let w = 0.43 + 0.06 * (5.0 * a).sin() + 0.04 * (9.0 * a + 1.0).sin();
        f.add(Cone(bb(a), bb(b), w * hh.s, w * hh.s), 0.05);
        if !cfg.fdm {
            // twist of the roll
            let q = bb(a);
            let o = (q - hh.p(v(0.0, 0.15, 1.3))).unit();
            f.add(
                Cone(q + o * 0.36 * hh.s + v(0.0, 0.0, 0.3), bb(b + 0.12) + o * 0.36 * hh.s - v(0.0, 0.0, 0.32), 0.17, 0.17),
                0.12,
            );
        }
    }
    // blood running from the brim: over the brow, the temple and the hair
    for [a, ll] in
        cfg.choose(vec![[-0.08, 0.35], [0.95, 0.9], [1.3, 1.7], [-0.9, 0.7], [-1.25, 1.5]], vec![[0.8, 1.1], [-0.8, 1.1]])
    {
        let q = bb(a) + (bb(a) - hh.p(v(0.0, 0.15, 1.3))).unit() * 0.36;
        let e = q - v(0.0, 0.0, 0.35 + ll);
        f.add(Cone(q, e, cfg.pick(0.32, 0.52), cfg.pick(0.3, 0.5)), 0.12);
        f.add(Sphere(e, cfg.pick(0.38, 0.56)), 0.1);
    }
}

/// Right hand reaching out, palm forward and down, skinny fingers spread and hooked into talons.
fn claw_hand(cfg: &Cfg, f: &mut Field) {
    let wr = WRI[-1.0];
    let d = v(0.12, -1.0, 0.3).unit(); // along the hand
    let mut sd = d.cross(v(0.25, 0.3, 1.0)).unit(); // toward its thumb side
    if sd[0] < 0.0 {
        sd = -sd;
    }
    let mut up = sd.cross(d);
    if up[2] < 0.0 {
        up = -up;
    }
    let c = wr + d * 1.15;
    f.add(Cone(wr, c, 0.52, 0.6), 0.2);
    f.add(Ellipsoid(c + d * 0.1, v(1.0, 0.98, 0.52), M3([sd, d, up])), 0.2);
    let r = cfg.pick(0.33, 0.52);
    for [x, sp, ll, cu] in cfg.choose(
        vec![[-0.78, -0.42, 0.9, 0.05], [-0.26, -0.13, 1.05, 0.0], [0.28, 0.14, 1.08, -0.05], [0.8, 0.42, 0.98, 0.1]],
        vec![[-0.8, -0.42, 0.9, 0.0], [0.0, 0.0, 1.05, 0.0], [0.8, 0.42, 0.95, 0.0]],
    ) {
        let mut pp = vec![c + d * 0.62 + sd * x + up * 0.12];
        for (l, e) in [(1.35, 0.42 - cu), (1.05, -0.32), (0.75, -1.15)] {
            pp.push(pp[pp.len() - 1] + (d + sd * sp + up * e).unit() * l * ll * cfg.pick(1.0, 0.88));
        }
        for i in 0..3 {
            f.add(Cone(pp[i], pp[i + 1], r * (1.1 - 0.05 * i as f64), r * (1.0 - 0.03 * i as f64)), 0.05);
            f.add(Sphere(pp[i], r * 1.3), 0.1);
        }
        // talon
        f.add(
            limb(
                &[
                    pp[3] - up * 0.0,
                    pp[3] + (d * 0.35 + sd * sp - up).unit() * 0.75,
                    pp[3] + (-d * 0.1 + sd * sp * 0.6 - up).unit() * 1.45,
                ],
                &[r * 1.05, r, cfg.pick(0.31, 0.5)],
                5,
            ),
            0.03,
        );
    }
    let pp = vec![c + sd * 0.7 - d * 0.35, c + sd * 1.6 + d * 0.45 - up * 0.15, c + sd * 2.0 + d * 1.35 - up * 0.45];
    f.add(Cone(pp[0], pp[1], r * 1.25, r * 1.1), 0.12);
    f.add(Sphere(pp[1], r * 1.3), 0.08);
    f.add(Cone(pp[1], pp[2], r * 1.1, r), 0.04);
    f.add(limb(&[pp[2], pp[2] + d * 0.55 - up * 0.4, pp[2] + d * 0.7 - up * 1.1], &[r, r * 0.95, cfg.pick(0.31, 0.5)], 5), 0.03);
}

/// Bony left fist closed round a shaft of radius rh through c; `palm` points from the shaft to the palm.
fn fist(cfg: &Cfg, f: &mut Field, c: V3, ax: V3, palm: V3, wr: V3, rh: f64) {
    let r = cfg.pick(0.36, 0.52);
    let palm = (palm - ax * palm.dot(ax)).unit();
    let b = ax.cross(palm);
    let pm = c + palm * (rh + 0.42);
    f.add(Ellipsoid(pm, v(0.56, 0.85, 1.3), M3([palm, b, ax])), 0.15);
    f.add(Cone(wr, pm, 0.52, 0.6), 0.25);
    let pt = |o: f64, a: f64, x: f64| {
        let a = a.to_radians();
        c + ax * o + (palm * a.cos() + b * a.sin()) * (rh + r * 0.75 + x)
    };
    for [o, k] in
        cfg.choose(vec![[-1.02, -14.0], [-0.34, 0.0], [0.34, 4.0], [1.02, -6.0]], vec![[-0.95, -8.0], [0.0, 0.0], [0.95, -4.0]])
    {
        let pp = vec![pt(o * 0.9, 28.0, 0.25), pt(o, 78.0 + k, 0.36), pt(o, 150.0 + k, 0.22), pt(o * 0.97, 212.0 + k, 0.04)];
        for i in 0..3 {
            f.add(Cone(pp[i], pp[i + 1], r * (1.02 - 0.05 * i as f64), r * (0.95 - 0.04 * i as f64)), 0.04);
            f.add(Sphere(pp[i], r * (1.24 - 0.05 * i as f64)), 0.09);
        }
        f.add(
            limb(
                &[pp[3], pt(o * 0.97 - 0.05, 238.0 + k, 0.1), pt(o * 0.97 - 0.15, 262.0 + k, 0.35)],
                &[r * 0.95, r * 0.9, cfg.pick(0.31, 0.5)],
                4,
            ),
            0.03,
        );
    }
    f.add(limb(&[pt(0.7, -12.0, 0.12), pt(1.35, -65.0, 0.12), pt(1.5, -125.0, 0.02)], &[r * 1.2, r * 1.12, r], 6), 0.06);
    f.add(limb(&[pt(1.5, -125.0, 0.02), pt(1.6, -160.0, 0.2)], &[r * 0.95, cfg.pick(0.28, 0.5)], 4), 0.03);
}

fn pike(cfg: &Cfg, f: &mut Field, rng: &mut Rng) {
    let (c, ax) = (PIKE, *PIKE_AX);
    let at = |z: f64| c + ax * (z - c[2]) / ax[2];
    let r = cfg.pick(0.5, 0.62);
    let zs = linspace(0.1, 19.0, 40).collect::<Vec<_>>();
    let n = Noise2::new(1.0, 5);
    let w: Vec<f64> = zs.iter().map(|&z| n.at(z, 0.0)).collect();
    for i in 0..zs.len() - 1 {
        // hand-hewn ash
        f.add(Cone(at(zs[i]), at(zs[i + 1]), r + 0.04 * w[i], r + 0.04 * w[i + 1]), 0.02);
    }
    f.add(Cone(at(0.0), at(1.5), 0.6, 0.72), 0.03); // iron shoe
    let rr = along(ax);
    let x = (v(1.0, 0.35, 0.0) - ax * ax.dot(v(1.0, 0.35, 0.0))).unit();
    let y = ax.cross(x);
    // langets, socket, collar
    for s in [-1.0, 1.0] {
        f.add(Cuboid((at(17.0) + at(19.2)) / 2.0 + x * s * r * 0.85, v(0.24, 0.34, 1.35), 0.1, M3([x, y, ax])), 0.03);
        if !cfg.fdm {
            for z in [16.5, 17.7] {
                f.add(Sphere(at(z) + x * s * (r + 0.13), 0.19), 0.02);
            }
        }
    }
    f.add(Cone(at(18.6), at(20.2), 0.68, 0.5), 0.03);
    f.add(Ring(at(18.7), ax.unit(), 0.55, cfg.pick(0.3, 0.4)), 0.04);
    f.add(Ring(at(20.2), ax.unit(), 0.42, cfg.pick(0.28, 0.36)), 0.04);
    // leaf blade with a midrib, and two lugs below it
    let th = cfg.pick(0.9, 1.45);
    let mm = M3([x, y, ax]);
    let (b0, lb) = (at(20.1), 5.0);
    let blade = move |at: V3| {
        let p = (0..3)
            .map(|i| mm.0[i][0] * (at[0] - b0[0]) + mm.0[i][1] * (at[1] - b0[1]) + mm.0[i][2] * (at[2] - b0[2]))
            .collect::<Vec<_>>();
        let vv = (p[2] / lb).clamp(0.0, 1.0);
        let half = 1.32 * interp(vv, &[0.0, 0.12, 0.33, 0.6, 0.85, 1.0], &[0.3, 0.75, 1.0, 0.78, 0.36, 0.02]);
        let side = p[0].abs() - half;
        let t = (1.0 - (p[0].abs() / half.max(0.05)).clamp(0.0, 1.0) * 0.35) * (th / 2.0)
            + (if vv < 0.9 { (-(p[0] / 0.2).powi(2)).exp() * 0.2 } else { 0.0 });
        smax(smax(side * 0.85, p[1].abs() - t, 0.08), (-p[2]).max(p[2] - lb), 0.05) * 0.85
    };
    f.add(Func(blade, b0 - V3::splat(2.2) + ax * 2.0, b0 + V3::splat(2.2) + ax * lb), 0.05);
    f.add(Cone(b0 + ax * (lb - 1.3), b0 + ax * (lb - 0.35), cfg.pick(0.33, 0.52), cfg.pick(0.3, 0.5)), 0.1);
    // a victim's hair and a rag of plaid knotted below the socket
    for i in 0..cfg.choose(7, 3) {
        let a = 2.0 * PI * i as f64 / cfg.pick(7.0, 3.0) + 0.3;
        let o = rr.0[0] * a.cos() + rr.0[1] * a.sin();
        let q = at(16.1) + o * r;
        let s = 1.6 + rng.uniform(0.0, 1.0);
        f.add(
            limb(
                &[q, q + o * 0.3 - v(0.0, 0.0, 0.5 * s), q + o * 0.15 - v(-0.15, -0.1, s)],
                &[cfg.pick(0.31, 0.5), cfg.pick(0.36, 0.52), cfg.pick(0.3, 0.5)],
                5,
            ),
            0.05,
        );
    }
    f.add(Ring(at(16.15), ax.unit(), r + 0.08, cfg.pick(0.28, 0.4)), 0.05);
    f.add(Ring(at(15.8), ax.unit(), r + 0.06, cfg.pick(0.26, 0.4)), 0.05);
}

fn ground(seed: u64, rt: f64) -> impl Prim {
    let (n1, n2, n3) = (Noise2::new(3.4, seed), Noise2::new(1.1, seed + 1), Noise2::new(0.4, seed + 2));
    let (stones, cracks) = (Stones::new(4.4, seed + 3, 0.5, 0.42), Noise2::new(4.0, seed + 9));
    let fn_ = move |p: V3| {
        let (x, y) = (p[0], p[1]);
        let t = 0.12 + stones.at(x, y) + 0.07 * n1.at(x, y) + 0.05 * n2.at(x, y) + 0.025 * n3.at(x, y);
        let crack = cracks.at(x, y).abs();
        let t = t - 0.2 * (1.0 - crack / 0.07).clamp(0.0, 1.0);
        // pool of blood round the helmet, level and round-edged, with a run along a joint
        let q = ((x + 2.6) / 3.5).hypot((y + 6.0) / 2.6) + 0.13 * (5.0 * (y + 6.0).atan2(x + 2.6) + 1.0).sin() - 1.0;
        let mut q = q.min(((x - 1.8) / 1.4).hypot((y + 7.4) / 0.95) - 1.0);
        for (cx, cy, rr) in [(3.9, -8.2, 0.55), (4.5, -6.7, 0.4), (-6.6, -3.2, 0.5)] {
            q = q.min(((x - cx).hypot(y - cy) - rr) / 1.2);
        }
        let lvl = 0.62 + 0.13 * (-q / 0.12).clamp(0.0, 1.0).powf(0.5);
        let t = if q < 0.0 { lvl } else { t };
        let r = x.hypot(y);
        let t = t * ((rt - r) / 0.8).clamp(0.0, 1.0).powf(0.5);
        (p[2] - t).max(-0.6 - p[2]).max((p[0] * p[0] + p[1] * p[1]).sqrt() - rt) * 0.85
    };
    Func(fn_, v(-rt, -rt, -0.7), v(rt, rt, 1.6))
}

/// Reiver's steel bonnet with its cheek pieces, and his skull inside it.
fn helm(cfg: &Cfg, f: &mut Field) {
    let hh = *HELM;
    f.add(hh.ell(v(0.0, 0.15, 0.35), v(1.45, 1.85, 1.5), M3::ID), 0.05); // skull
    f.add(hh.ell(v(0.0, -1.05, -0.75), v(0.95, 0.85, 0.85), M3::ID), 0.2); // upper jaw
    for s in [-1.0, 1.0] {
        f.sub(hh.ell(v(s * 0.6, -1.75, 0.0), v(cfg.pick(0.44, 0.36), cfg.pick(0.55, 0.32), cfg.pick(0.42, 0.36)), M3::ID), 0.06);
        if !cfg.fdm {
            f.add(hh.ell(v(s * 1.05, -1.1, -0.5), v(0.42, 0.5, 0.32), M3::ID), 0.15);
        }
    }
    if !cfg.fdm {
        f.sub(hh.ell(v(0.0, -1.85, -0.5), v(0.2, 0.4, 0.3), M3::ID), 0.05);
    }
    for x in cfg.choose(vec![-0.6, -0.2, 0.2, 0.6], vec![]) {
        f.add(hh.cone(v(x, -1.75 + 0.35 * x * x, -0.95), v(x, -1.72 + 0.35 * x * x, -1.45), 0.2, 0.2), 0.02);
    }
    let bowl = move |at: V3| {
        let p = (0..3)
            .map(|i| hh.r.0[i][0] * (at[0] - hh.c[0]) + hh.r.0[i][1] * (at[1] - hh.c[1]) + hh.r.0[i][2] * (at[2] - hh.c[2]))
            .collect::<Vec<_>>();
        let e = ((p[0] / 1.85).powi(2) + ((p[1] - 0.2) / 2.0).powi(2) + ((p[2] - 0.2) / 1.85).powi(2)).sqrt();
        let d = (e - 1.0) * 1.8;
        smax(d, -(p[1] + 0.3).max(p[2] - 0.62), 0.08)
    };
    f.add(Func(bowl, hh.c - V3::splat(2.3), hh.c + V3::splat(2.3)), 0.03);
    // brim to a point in front, comb, cheek pieces, rivets
    for s in [-1.0, 1.0] {
        f.add(
            limb(
                &[
                    v(0.0, -2.4, 1.0),
                    v(s * 0.95, -1.85, 0.85),
                    v(s * 1.75, -0.7, 0.6),
                    v(s * 1.95, 0.6, 0.35),
                    v(s * 1.3, 1.9, 0.1),
                    v(0.0, 2.45, 0.0),
                ]
                .into_iter()
                .map(|p| hh.p(p))
                .collect::<Vec<_>>(),
                &vec![cfg.pick(0.32, 0.5); 6],
                7,
            ),
            0.08,
        );
        f.add(hh.ell(v(s * 1.6, -0.45, -0.7), v(cfg.pick(0.4, 0.56), 0.75, 1.15), rot(0.0, 0.0, s * 12.0)), 0.05);
        for y in cfg.choose(vec![-1.0_f64, -0.2, 0.6, 1.3], vec![]) {
            let x = 1.85 * (1.0 - ((y - 0.2) / 2.0).powi(2) - 0.12).max(0.0).sqrt();
            f.add(hh.sphere(v(s * x, y, 0.95), 0.19), 0.02);
        }
    }
    f.add(hh.cuboid(v(0.0, -1.8, 0.95), v(0.75, 0.55, cfg.pick(0.3, 0.5)), 0.2, rot(8.0, 0.0, 0.0)), 0.12);
    let pp = linspace(0.45, 2.9, 9).map(|a| hh.p(v(0.0, 0.2 - 2.05 * a.cos(), 0.2 + 1.95 * a.sin()))).collect::<Vec<_>>();
    f.add(limb(&pp, &vec![cfg.pick(0.3, 0.5); 3], 4), 0.08);
}

/// Corner of the peel tower: courses of squared rubble with a gun loop, broken down in steps.
fn wall(cfg: &Cfg, f: &mut Field, seed: u64, _rt: f64) {
    let mut rng = Rng::new(seed);
    let (nz, nf) = (Arc::new(Noise3::new(1.3, seed + 4)), Arc::new(Noise3::new(0.45, seed + 5)));
    let rough = |b: Cuboid, k: f64, k2: f64| {
        let ((lo, hi), nz, nf) = (b.bbox(), nz.clone(), nf.clone());
        add(Func(move |p: V3| b.at(p) + k * nz.at(p) + k2 * nf.at(p), lo - V3::splat(0.2), hi + V3::splat(0.2)), 0.05)
    };
    let ww = Local { c: v(-3.4, 7.5, 0.0), r: rot(0.0, 0.0, 14.0), s: 1.0 };
    let top = |x: f64| interp(x, &[-6.0, -3.6, -2.3, -0.5, 0.6, 2.2, 3.6, 5.5], &[9.0, 9.0, 9.0, 6.4, 5.0, 3.9, 2.4, 1.2]);
    for x in arange(-5.3, 5.2, 0.5).collect::<Vec<_>>() {
        // mortar core under the ragged top
        let t = (top(x) - 0.75).max(0.4);
        f.add(ww.cuboid(v(x, 0.0, t / 2.0), v(0.4, 1.0, t / 2.0), 0.1, M3::ID), 0.05);
    }
    let (mut z, mut row) = (0.0, 0);
    while z < 9.2 {
        let hh = rng.uniform(1.15, 1.6);
        let mut x = -6.4 + (if row % 2 == 1 { 0.5 } else { 0.0 });
        while x < 5.8 {
            let w = rng.uniform(1.5, 2.7);
            let xc = x + w / 2.0;
            if (z + hh * 0.55) < top(xc) {
                let rr = ww.r * rot(rng.uniform(-3.0, 3.0), rng.uniform(-2.5, 2.5), rng.uniform(-3.0, 3.0));
                let b = Cuboid(
                    ww.p(v(xc, rng.uniform(-0.12, 0.12), z + hh / 2.0)),
                    v(w / 2.0 - cfg.pick(0.07, 0.09), 1.28, hh / 2.0 - cfg.pick(0.07, 0.09)),
                    0.22,
                    rr,
                );
                f.apply_ops(&[rough(b, 0.12, cfg.pick(0.05, 0.02))]);
            }
            x += w;
        }
        z += hh;
        row += 1;
    }
    // inverted-keyhole gun loop with a dressed surround
    for y in cfg.choose([-1.25, 1.25], [-0.95, 0.95]) {
        let g = v(-1.8, y, 3.3);
        f.add(ww.cuboid(g + v(0.0, 0.0, 0.2), v(1.15, cfg.pick(0.32, 0.5), 1.75), 0.15, M3::ID), 0.04);
    }
    f.sub(ww.cuboid(v(-1.8, 0.0, 3.95), v(0.33, 2.5, 1.15), 0.1, M3::ID), 0.05);
    f.sub(ww.cone(v(-1.8, -2.5, 2.75), v(-1.8, 2.5, 2.75), cfg.pick(0.62, 0.5), cfg.pick(0.62, 0.5)), 0.05);
    // fallen blocks
    for [c, e, r] in [
        [v(4.4, 7.9, 0.75), v(1.2, 0.85, 0.7), v(8.0, 12.0, 25.0)],
        [v(7.0, 6.4, 0.6), v(0.95, 0.8, 0.6), v(-10.0, 6.0, -30.0)],
        [v(5.0, 8.2, 1.75), v(0.9, 0.8, 0.6), v(12.0, -14.0, 50.0)],
    ] {
        let b = Cuboid(c, e, 0.2, rot(r[0], r[1], r[2]));
        f.apply_ops(&[rough(b, 0.14, 0.04)]);
    }
}

fn thistle(cfg: &Cfg, f: &mut Field, _rng: &mut Rng) {
    let root = v(8.3, 3.4, 0.3);
    let r = cfg.pick(0.36, 0.55);
    for (top, s) in cfg.choose(
        vec![(v(8.7, 3.8, 6.2), 1.0), (v(7.6, 4.6, 4.3), 0.8), (v(9.3, 2.5, 3.6), 0.72)],
        vec![(v(8.6, 3.8, 5.6), 1.0), (v(8.4, 2.6, 3.4), 0.9)],
    ) {
        let m = (root + top) / 2.0 + v(0.3, -0.3, -0.1);
        f.add(limb(&[root, m, top], &[r, r * 0.95, r * 0.95], 6), 0.1);
        f.add(Ellipsoid(top + v(0.0, 0.0, 0.5 * s), v(0.88, 0.88, 0.92) * s, M3::ID), 0.05);
        let n = cfg.choose(7, 0);
        for j in 0..n {
            // spiny bracts
            for (lv, el) in [(0.05_f64, 0.5), (0.5, 1.1), (0.85, 1.8)] {
                let a = 2.0 * PI * (j as f64 + lv) / n as f64;
                let o = v(a.cos(), a.sin(), 0.0);
                let q = top + v(0.0, 0.0, lv * s) + o * (0.72 - 0.5 * (lv - 0.45).powi(2)) * s;
                f.add(Cone(q, q + (o + v(0.0, 0.0, el)).unit() * 0.42 * s, 0.3, 0.17), 0.08);
            }
        }
        for j in 0..cfg.choose(8, 4) {
            // tuft of florets
            let a = 2.0 * PI * j as f64 / cfg.pick(8.0, 4.0);
            let o = v(a.cos(), a.sin(), 0.0) * 0.4 * s;
            f.add(
                Cone(
                    top + v(0.0, 0.0, 1.1 * s) + o * 0.6,
                    top + v(0.0, 0.0, 2.0 * s) + o * 1.6,
                    cfg.pick(0.34, 0.52),
                    cfg.pick(0.34, 0.52),
                ),
                0.08,
            );
        }
        f.add(Cone(top + v(0.0, 0.0, 1.0 * s), top + v(0.0, 0.0, 1.9 * s), 0.45 * s, 0.45 * s), 0.05);
    }
    for V3([a, ll, up]) in cfg.choose(
        vec![v(200.0, 2.4, 0.5), v(265.0, 2.6, 0.4), v(320.0, 2.0, 0.6), v(120.0, 2.2, 0.6), v(165.0, 2.2, 1.1)],
        vec![v(210.0, 2.3, 0.5), v(285.0, 2.4, 0.5), v(130.0, 2.0, 0.6)],
    ) {
        // lobed, spiny leaves
        let t = a.to_radians();
        let (d, sd) = (v(t.cos(), t.sin(), 0.0), v(-t.sin(), t.cos(), 0.0));
        let at = |vv: f64| root + d * ll * vv + v(0.0, 0.0, 0.15 + up * 2.4 * vv * (1.0 - vv) + 0.35 * vv);
        f.add(limb(&[at(0.0), at(0.4), at(0.75), at(1.0)], &[r, r * 1.05, r, cfg.pick(0.3, 0.5)], 5), 0.05);
        for vv in cfg.choose(vec![0.35, 0.6, 0.82], vec![0.5]) {
            for s in [-1.0, 1.0] {
                let w = 0.95 * (1.1 - vv * 0.6);
                f.add(
                    Cone(at(vv), at(vv + 0.16) + sd * s * w + v(0.0, 0.0, 0.12), cfg.pick(0.34, 0.5), cfg.pick(0.27, 0.48)),
                    0.08,
                );
            }
        }
    }
}

fn bones(cfg: &Cfg, f: &mut Field) {
    let r = cfg.pick(0.36, 0.52);
    for [a, b] in [[v(3.0, -7.6, 0.75), v(6.6, -6.7, 0.8)], [v(-8.6, 1.2, 0.7), v(-6.6, 3.9, 0.85)]] {
        let d = (b - a).unit();
        let sd = d.cross(v(0.0, 0.0, 1.0)).unit();
        f.add(Cone(a, b, r, r), 0.05);
        for (q, o) in [(a, -1.0), (b, 1.0)] {
            for s in [-1.0, 1.0] {
                f.add(Sphere(q + d * o * 0.12 + sd * s * 0.34, r * 1.35), 0.08);
            }
        }
    }
    let c = v(-8.3, -4.6, 0.35); // ribs of a rib cage sunk between the flags
    for i in 0..cfg.choose(4, 3) {
        let q = c + v(0.35, 1.0, 0.0) * (i as f64 * cfg.pick(0.95, 1.35));
        f.add(
            limb(
                &[
                    q + v(-0.9, 0.2, 0.0),
                    q + v(-0.75, 0.05, 1.3 - 0.12 * i as f64),
                    q + v(0.35, -0.2, 1.75 - 0.15 * i as f64),
                    q + v(1.2, -0.35, 1.1 - 0.1 * i as f64),
                ],
                &[cfg.pick(0.33, 0.52), cfg.pick(0.36, 0.55), cfg.pick(0.34, 0.52), cfg.pick(0.3, 0.5)],
                6,
            ),
            0.06,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1313;
    let diam = 25.0;
    let (rr, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.08, 0.09));
    let hb = cfg.vox(0.09);
    let mut rng = Rng::new(seed);
    let rt = r_top - 0.2;
    let clip = |mut f: Field, rt: f64| {
        f.map(|p, d| d.max(((p[0] * p[0] + p[1] * p[1]).sqrt() - rt).max(-0.6 - p[2])));
        f
    };
    let (lo, hi) = (v(-11.6, -11.6, -0.7), v(11.6, 7.0, 26.0));
    let mut tt = Field::new(lo, hi, h);
    torso(&mut tt);
    let mut f = tt.clone();
    limbs(cfg, &mut f);
    jerkin(cfg, &mut f, &tt, &mut rng);
    if !cfg.fdm {
        // weave and skin texture
        let n = Noise3::new(0.4, seed + 7);
        f.ripple(0.3, |p| 0.03 * n.at(p));
    }
    let body = f.clone();
    for s in [-1.0, 1.0] {
        boot(cfg, &mut f, s);
    }
    belt(cfg, &mut f, &mut rng);
    head(cfg, &mut f, &mut rng);
    hair(cfg, &mut f, &body, &mut rng);
    cap(cfg, &mut f, &mut rng);
    claw_hand(cfg, &mut f);
    pike(cfg, &mut f, &mut rng);
    fist(cfg, &mut f, PIKE, *PIKE_AX, WRI[1.0] - PIKE + v(0.0, 0.4, 0.0), WRI[1.0], cfg.pick(0.5, 0.62));
    let mut g = Field::new(v(-r_top, -r_top, -0.7), v(r_top, r_top, 11.0), hb);
    g.add(ground(seed, rt), 0.0);
    wall(cfg, &mut g, seed, rt);
    helm(cfg, &mut g);
    bones(cfg, &mut g);
    thistle(cfg, &mut g, &mut rng);
    let head_top = HEAD.p(v(0.0, 0.15, 1.95))[2];
    f.fill_voids();
    let slim = |m: Manifold| if cfg.draft { m } else { m.simplify(0.01) };
    let m = slim(clip(f, rr - 0.15).to_solid()?).union(&slim(clip(g, rt).to_solid()?));
    let m = bevel_base(diam, cfg).union(&m.translate(0.0, 0.0, hh));
    let m = largest(m);
    figure(m, &[("head_top", head_top)])
}

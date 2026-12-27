//! Cylinders, rings and rope of a local frame (`detailed/beacon_keeper.py`) and a planked round shield
//! (`detailed/human_fighter.py`).
use crate::geom::{basis, linspace, v, M3, UP, V3};
use crate::kits::biped;
use crate::kits::prims::{round_edge, Disc, Inter, Plane};
use crate::rng::Rng;
use crate::sdf::{rod, Cuboid, Field, Func, Local, Prim, Ring, Sphere};
use crate::Cfg;

/// Upright (tapered) cylinder in the local frame k, sizes in local units; `round` rounds its edges.
pub fn cyl(k: &Local, z0: f64, z1: f64, r0: f64, r1: f64, round: f64) -> impl Prim + 'static {
    let k = *k;
    let e = V3::splat((r0.max(r1) + (z1 - z0).abs()) * k.s);
    let mid = k.p(UP * ((z0 + z1) / 2.0));
    let at = move |p: V3| {
        let q = k.r.inv(p - k.c) / k.s;
        let t = ((q[2] - z0) / (z1 - z0)).clamp(0.0, 1.0);
        let a = q[0].hypot(q[1]) - (r0 + (r1 - r0) * t) + round;
        let b = (q[2] - (z0 + z1) / 2.0).abs() - (z1 - z0).abs() / 2.0 + round;
        round_edge(a, b, round) * k.s
    };
    Func(at, mid - e, mid + e)
}

/// Ring round the local z axis, stretched by `sq` along y; twist > 0 lays that many turns of three-strand rope on it,
/// `amp` deep.
pub fn ring(k: &Local, z: f64, major: f64, r: f64, twist: f64, amp: f64, sq: f64) -> impl Prim + 'static {
    let k = *k;
    let e = V3::splat((major + r + amp) * k.s * sq.max(1.0));
    let at = move |p: V3| {
        let q = k.r.inv(p - k.c) / k.s;
        let (a, b) = (q[0].hypot(q[1] / sq) - major, q[2] - z);
        let d = a.hypot(b) - r;
        let strands = if twist > 0.0 { amp * (3.0 * b.atan2(a) + twist * q[1].atan2(q[0])).cos() } else { 0.0 };
        (d - strands) * k.s * if twist > 0.0 { 0.85 } else { 1.0 }
    };
    let p = k.p(UP * z);
    Func(at, p - e, p + e)
}

/// Planked round shield: iron rim with nails, two notches, domed boss on a riveted flange.
pub fn shield(cfg: &Cfg, f: &mut Field, c: V3, nrm: V3, up_hint: V3, seed: u64) {
    let nrm = nrm.unit();
    let m = basis(nrm, up_hint);
    let (a_, b_) = (m.0[0], m.0[1]);
    let (rs, t) = (4.7, cfg.pick(0.85, 1.2));
    f.add(Disc(c, nrm, rs, t / 2.0, 0.2), 0.0);
    let front = c + nrm * t / 2.0;
    let w = |x: f64, y: f64, z: f64| front + a_ * x + b_ * y + nrm * z;
    let mut rng = Rng::new(seed);
    if !cfg.fdm {
        // plank seams, with a little grain between them
        for x in linspace(-3.6, 3.6, 9) {
            let hl = (rs * rs - x * x).max(0.0).sqrt() - 0.35;
            f.sub(rod(w(x, -hl, 0.03), w(x, hl, 0.03), 0.07), 0.03);
            for j in 0..2 {
                let xx = x + 0.3 + 0.3 * (j as f64);
                let hg = (rs * rs - xx * xx).max(0.0).sqrt() - 0.6;
                let y0 = rng.uniform(-hg, 0.0);
                f.sub(rod(w(xx, y0, 0.02), w(xx, y0 + rng.uniform(1.0, 2.2), 0.02), 0.04), 0.02);
            }
        }
    }
    let ring = linspace(0.0, 360.0, 46).map(f64::to_radians).map(|a| c + a_ * rs * a.cos() + b_ * rs * a.sin()).collect::<Vec<_>>();
    biped::tube(f, &ring, &[(t * 0.62).max(cfg.r_feature(0.4)); 46], 0.05, false); // iron rim, clenched round the edge
    for a in linspace(5.0, 341.0, 15).map(f64::to_radians) {
        f.add(Sphere(w((rs - 0.45) * a.cos(), (rs - 0.45) * a.sin(), 0.05), cfg.r_feature(0.19)), 0.03);
    }
    // boss: a flange ring with rivets and a dome
    f.add(Disc(w(0.0, 0.0, 0.05), nrm, 1.75, cfg.pick(0.15, 0.3), 0.1), 0.04);
    for a in [45.0_f64, 135.0, 225.0, 315.0].map(f64::to_radians) {
        f.add(Sphere(w(1.4 * a.cos(), 1.4 * a.sin(), 0.2), cfg.r_feature(0.2)), 0.03);
    }
    f.add(Inter(Sphere(w(0.0, 0.0, -0.55), 1.55), Plane(w(0.0, 0.0, 0.1), -nrm), 0.05), 0.08);
    f.add(Ring(w(0.0, 0.0, 0.12), nrm.unit(), 1.38, cfg.r_feature(0.14)), 0.04);
    // notches hacked into the rim
    for a in [62.0_f64, 200.0].map(f64::to_radians) {
        let p0 = c + (a_ * a.cos() + b_ * a.sin()) * (rs + 0.15);
        f.sub(Cuboid(p0, v(0.3, 0.42, t), 0.05, M3([nrm.cross(a_ * a.cos() + b_ * a.sin()).unit(), a_ * a.cos() + b_ * a.sin(), nrm])), 0.03);
    }
}

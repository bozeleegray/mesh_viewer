//! Parts of `detailed/barlgura.py` that other figures use.
use crate::geom::{linspace, v, V3};
use crate::kits::monster::loft::{self, Loft};
use crate::kits::monster::num::FieldExt;
use crate::kits::undead::spline;
use crate::rng::Rng;
use crate::sdf::{Field, Tube};
use crate::Cfg;
use std::f64::consts::PI;

pub const GROW: f64 = 0.12;
pub const UP: V3 = v(0.0, 0.0, 1.0);

pub fn tip(cfg: &Cfg, r: f64) -> f64 {
    cfg.pick(r, r.max(0.5 - GROW))
}

/// Claw, tusk or tooth: a smooth taper through pts.
pub fn horn(cfg: &Cfg, f: &mut Field, pts: &[V3], r0: f64, r1: f64, k: f64, p: f64, n: usize) {
    let q = spline(pts, n);
    f.add(
        Tube::new(
            &q,
            &linspace(0.0, 1.0, q.len()).map(|a| a.powf(p)).map(|a| (tip(cfg, r1) - r0) * a).map(|a| r0 + a).collect::<Vec<_>>(),
            true,
        ),
        k,
    );
}

/// Locks over a limb or trunk along a-b. Each root is found by walking out from the axis on the snapshot field.
pub fn coat(
    cfg: &Cfg,
    f: &mut Field,
    snap: &Field,
    rng: &mut Rng,
    a: V3,
    b: V3,
    rows: usize,
    n: usize,
    flow: V3,
    l: f64,
    w: f64,
    rmax: f64,
    skip: &dyn Fn(f64, V3) -> bool,
    droop: f64,
    lift: f64,
) {
    let ax = (b - a).unit();
    let e1 = ax.cross(v(0.31, 0.9, 0.2)).unit();
    let e2 = ax.cross(e1);
    for i in 0..rows {
        for j in 0..n {
            let t = (i as f64 + 0.5 + rng.uniform(-0.28, 0.28)) / rows as f64;
            let th = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64 + rng.uniform(-0.2, 0.2)) / n as f64;
            let d = e1 * th.cos() + e2 * th.sin();
            let o = a + (b - a) * t;
            if skip(t, d) {
                continue;
            }
            let Some(p) = snap.surface_point(o, d, rmax) else {
                continue;
            };
            let nr = snap.grad(p, 0.35).unit();
            let fl = flow;
            if nr.dot(d) < 0.35 {
                // the ray came out through another part of the body
                continue;
            }
            let mut tg = fl.unit() - nr * fl.unit().dot(nr);
            if tg.len() < 0.5 {
                // the coat would stand on end here: let it hang instead
                tg = tg - (UP - nr * nr[2]) * 0.8;
            }
            let tg = (tg + V3::splat(1e-06)).unit();
            if snap.sample(p + nr + tg) < 0.2 {
                // no room: the root is in a fold
                continue;
            }
            let ln = l * rng.uniform(0.8, 1.2);
            let bend = (tg - UP * droop - nr * 0.12 + V3(std::array::from_fn(|_| rng.normal(0.0, 0.12)))).unit();
            let wd = w * rng.uniform(0.85, 1.15);
            let wob = rng.uniform(-0.09, 0.09);
            f.add(lock(cfg, p - nr * 0.3, tg + nr * lift, ln, wd, nr.cross(tg), bend, 0.4, 11, wob), 0.08);
        }
    }
}

/// `loft::lock` with a tip thick enough for the resin limit.
pub fn lock(cfg: &Cfg, p0: V3, d0: V3, l: f64, w: f64, side: V3, bend: V3, t: f64, n: usize, wob: f64) -> Loft {
    let mut q = loft::lock(cfg, p0, d0, l, w, side, bend, t, n, wob);
    let least = cfg.pick(0.33, 0.47);
    for r in &mut q.r {
        *r = V3(r.0.map(|a| a.max(least)));
    }
    q
}

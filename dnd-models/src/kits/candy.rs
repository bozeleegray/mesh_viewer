//! Confectionery kit (#481), from `detailed/candy.py`: so far what the Jelly Bean Swarm and the Spun-Sugar Wraith use. Port the rest here as
//! the other `candy_*` figures need it.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{v, V3};
use crate::rng::Rng;
use crate::sdf::{add, ops_bounds, smax, Cone, Field, Func, Op};
use crate::{Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

/// Pool of piped frosting over the base top, with a scalloped edge and spiral ridges.
pub fn frosting(h: f64, r_top: f64, seed: u64, height: f64, swirl: f64) -> Op {
    let ph = Rng::new(seed).uniforms(0.0, 6.28, 4);
    let f = move |p: V3| {
        let (q, a) = (p[0].hypot(p[1]), p[1].atan2(p[0]));
        let edge = r_top - 0.9 + 0.35 * (7.0 * a + ph[0]).sin() + 0.3 * (11.0 * a + ph[1]).sin();
        let ridge = (2.3 * q + a + 0.5 * (3.0 * a + ph[2]).sin()).sin();
        let top = h + height + 0.17 * swirl * ridge + 0.1 * (0.7 * p[0] + ph[3]).sin();
        smax((p[2] - top) * 0.85, q - edge, 0.9)
    };
    add(Func(f, v(-r_top, -r_top, h - 1.0), v(r_top, r_top, h + height + 0.4)), 0.0)
}

/// n sprinkles scattered on the frosting, clear of the discs avoid = [(x, y, r)].
pub fn sprinkles(cfg: &Cfg, h: f64, r_top: f64, n: usize, seed: u64, avoid: &[(f64, f64, f64)], height: f64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let (mut ops, mut pts) = (Vec::new(), Vec::<(f64, f64)>::new());
    for _ in 0..60 * n {
        if ops.len() == n {
            break;
        }
        let q = (r_top - 1.9) * rng.unit().sqrt();
        let a = rng.uniform(0.0, 6.283);
        let (x, y) = (q * a.cos(), q * a.sin());
        let near = |u: f64, w: f64, r2: f64| (x - u).powi(2) + (y - w).powi(2) < r2;
        if avoid.iter().any(|&(u, w, r)| near(u, w, r * r)) || pts.iter().any(|&(u, w)| near(u, w, 2.0)) {
            continue;
        }
        pts.push((x, y));
        let t = rng.uniform(0.0, PI);
        let (c, d) = (v(x, y, h + height + 0.12), v(t.cos(), t.sin(), 0.0) * 0.6);
        let r = cfg.r_feature(0.34);
        ops.push(add(Cone(c - d, c + d, r, r), 0.04));
    }
    ops
}

/// Field round the added parts, cut off below the base top (h).
pub fn figure_field(cfg: &Cfg, ops: &[Op], h: f64, vox: f64) -> Field {
    let (lo, hi) = ops_bounds(ops);
    let (lo, hi) = (lo - V3::splat(0.6), hi + V3::splat(0.6));
    let mut f = Field::new(v(lo[0], lo[1], lo[2].max(h - 0.8)), hi, cfg.vox(vox));
    f.apply_ops(ops);
    f
}

/// As `figure_field`, with room for parts added later: `pad` round the parts, and down to the base top in any case.
pub fn open_field(cfg: &Cfg, ops: &[Op], h: f64, vox: f64, pad: f64) -> Field {
    let (lo, hi) = ops_bounds(ops);
    let mut f = Field::new(v(lo[0] - pad, lo[1] - pad, h - 0.8), hi + V3::splat(pad), cfg.vox(vox));
    f.apply_ops(ops);
    f
}

/// Radius of a rod, claw or wisp of candy: at least 0.58 mm on FDM (`stout`).
pub fn stout(cfg: &Cfg, r: f64) -> f64 {
    cfg.fdm_min(r, 0.58)
}

/// Base, ground and figure as one solid.
pub fn assemble(cfg: &Cfg, diam: f64, seed: u64, bodies: Vec<Field>, ground: &[Op], vox: f64) -> Result<Manifold> {
    let (_, h, _) = base_dims(diam);
    let mut all = vec![textured_base(diam, Style::Earth, seed, cfg)?];
    for mut f in std::iter::once(Field::from_ops(ground, cfg.vox(vox), 0.6)).chain(bodies) {
        f.map(|p, d| d.max(h - 0.6 - p[2]));
        all.push(f.to_solid()?);
    }
    let mut parts = Manifold::batch_union(&all).decompose();
    parts.sort_by(|a, b| b.volume().total_cmp(&a.volume()));
    let loose: f64 = parts.iter().skip(1).map(Manifold::volume).sum();
    if loose > 1.0 {
        return Err(format!("{} loose parts, {loose:.1} mm3", parts.len() - 1).into()); // a floating limb, not a crumb
    }
    Ok(parts.swap_remove(0))
}

/// Angle of item i of n round a circle, starting at the front (-Y).
pub fn round_angle(i: f64, n: usize) -> f64 {
    TAU * i / n as f64 - PI / 2.0
}

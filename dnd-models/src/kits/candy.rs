//! Confectionery kit (#481), from `detailed/candy.py`: so far what the Jelly Bean Swarm, the Spun-Sugar Wraith, the
//! Gummy Bear, the Taffy Ooze and the Cupcake Mimic use. Port the rest here as the other `candy_*` figures need it.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, interp, linspace, v, UP, V3};
use crate::kits::common::{arclen, frames, nearest};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, ops_bounds, smax, Cone, Displace, Ellipsoid, Field, Func, Op, Prim};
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
        return Err(format!("{} loose parts, {loose:.1} mm3", parts.len() - 1).into());
        // a floating limb, not a crumb
    }
    Ok(parts.swap_remove(0))
}

/// Angle of item i of n round a circle, starting at the front (-Y).
pub fn round_angle(i: f64, n: usize) -> f64 {
    TAU * i / n as f64 - PI / 2.0
}

/// Curve through ctrl resampled to an even step of about 0.16 mm, with the arc length at each point (`dense`).
fn dense(ctrl: &[V3]) -> (Vec<V3>, Vec<f64>) {
    let q = spline(ctrl, 24);
    let s = arclen(&q);
    let end = s[s.len() - 1];
    let u: Vec<f64> = linspace(0.0, end, ((end / 0.16) as usize).max(3)).collect();
    let axis = |i: usize| q.iter().map(|p| p[i]).collect::<Vec<_>>();
    let (x, y, z) = (axis(0), axis(1), axis(2));
    (u.iter().map(|&u| v(interp(u, &s, &x), interp(u, &s, &y), interp(u, &s, &z))).collect(), u)
}

/// Strands twisted round a line: |sin| profile of n of them at the offset from its nearest point. The arc length is
/// carried on past that point along the tangent, or every point would leave a step in the groove.
struct Strands {
    p: Vec<V3>,
    s: Vec<f64>,
    t: Vec<V3>,
    n: Vec<V3>,
    b: Vec<V3>,
    count: f64,
    pitch: f64,
}

impl Strands {
    fn new(p: Vec<V3>, s: Vec<f64>, count: usize, pitch: f64) -> Strands {
        let (t, n, b) = frames(&p);
        Strands { p, s, t, n, b, count: count as f64, pitch }
    }
    fn at(&self, j: usize, p: V3) -> f64 {
        let rel = p - self.p[j];
        let a = rel.dot(self.b[j]).atan2(rel.dot(self.n[j]));
        (0.5 * self.count * (a - TAU * (self.s[j] + rel.dot(self.t[j])) / self.pitch)).sin().abs()
    }
}

/// Rope of n round strands twisted along the curve through ctrl; radii: one value or one per control point (`TwistTube`).
pub fn twist_tube(ctrl: &[V3], radii: &[f64], n: usize, amp: f64, pitch: f64) -> impl Prim {
    let (p, s) = dense(ctrl);
    let knots: Vec<f64> = linspace(0.0, 1.0, radii.len()).collect();
    let r: Vec<f64> =
        linspace(0.0, 1.0, p.len()).map(|u| if radii.len() == 1 { radii[0] } else { interp(u, &knots, radii) }).collect();
    let m = V3::splat(r.iter().copied().fold(0.0, f64::max) + amp + 0.1);
    let (lo, hi) = p.iter().fold((p[0], p[0]), |(lo, hi), q| (lo.min(*q), hi.max(*q)));
    let st = Strands::new(p, s, n, pitch);
    let rope = move |q: V3| {
        let (j, d) = nearest(&st.p, q);
        (d - r[j] - amp * (st.at(j, q).sqrt() - 0.6) * r[j].min(1.0)) * 0.85
    };
    Func(rope, lo - m, hi + m)
}

/// Cut n twisted strands into the body round the line p (arc length s, radii r) in the field.
#[allow(clippy::too_many_arguments)]
pub fn twist_pass(f: &mut Field, p: &[V3], s: &[f64], r: &[f64], n: usize, amp: f64, pitch: f64, band: f64, limit: f64) {
    let st = Strands::new(p.to_vec(), s.to_vec(), n, pitch);
    let top = r.iter().copied().fold(0.0, f64::max);
    f.map(|q, d| {
        if d.abs() >= band {
            return d;
        }
        let (j, e) = nearest(p, q);
        let w = ((limit - e / r[j]) / 0.2).clamp(0.0, 1.0);
        d - w * amp * (st.at(j, q).sqrt() - 0.7) * (r[j] / top + 0.2).min(1.0)
    });
}

/// Soft cylinder: center, axis, radius r, half height hh, edge rounding rr.
pub fn marshmallow(c: V3, axis: V3, r: f64, hh: f64, rr: f64) -> impl Prim {
    let ax = axis.unit();
    let e = V3(std::array::from_fn(|i| (1.0 - ax[i] * ax[i]).max(0.0).sqrt() * r + ax[i].abs() * hh + 0.1));
    let body = move |p: V3| {
        let d = p - c;
        let a = d.dot(ax);
        let (p, q) = ((d.dot(d) - a * a).max(0.0).sqrt() - r + rr, a.abs() - hh + rr);
        p.max(0.0).hypot(q.max(0.0)) + p.max(q).min(0.0) - rr
    };
    Func(body, c - e, c + e)
}

/// Coarse sugar grains over a part.
pub fn sugar(prim: impl Prim, seed: u64, amp: f64, cell: f64) -> impl Prim {
    let n = Noise3::new(cell, seed);
    Displace(prim, move |p: V3| -amp * n.at(p).abs() * 1.6 + amp * 0.5, amp * 1.7)
}

/// Wrapped sweet: a round center and a pleated fan of paper at both ends (`wrapped_ops`).
pub fn wrapped(cfg: &Cfg, c: V3, ax: V3, r: f64) -> Vec<Op> {
    let ax = ax.unit();
    let m = basis(ax, if ax[2].abs() < 0.9 { UP } else { v(0.0, 1.0, 0.0) });
    let mut ops = vec![add(Ellipsoid(c, v(r, r, 1.15 * r), m), 0.0)];
    for sg in [-1.0, 1.0] {
        let a = c + ax * sg * r;
        ops.push(add(Cone(a, a + ax * sg * 0.35 * r, 0.42 * r, 0.42 * r), 0.1));
        for t in linspace(-0.9, 0.9, 5) {
            let e = a + (ax * sg * t.cos() + m.0[1] * t.sin()) * 1.25 * r;
            ops.push(add(Cone(a, e, cfg.r_feature(0.22 * r), cfg.r_feature(0.3 * r)), 0.08));
        }
    }
    ops
}

//! Confectionery kit (#481), from `detailed/candy.py`. The biscuit (`Cookie`) is in `kits::gingerbread`.
use crate::bases::{base_dims, one_body, textured_base, Style};
use crate::geom::{basis, interp, linspace, modulo, tangents, v, UP, V3};
use crate::kits::prims::round_edge;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, ops_bounds, smax, sub, Cone, Displace, Ellipsoid, Field, Func, Op, Prim, Ring};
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

/// The added rods, blades and rings of finished parts, thickened in the same way.
pub fn stout_ops(cfg: &Cfg, ops: &mut [Op]) {
    if cfg.fdm {
        ops.iter_mut().filter(|o| !o.cut).for_each(|o| o.prim.thicken(0.58));
    }
}

/// Rope of n round strands, `amp` deep and one turn per `pitch`, along the curve through ctrl.
pub struct TwistTube {
    n: f64,
    amp: f64,
    pitch: f64,
    /// Points of the line with their radius, arc length, tangent and two normals that do not turn about it.
    line: Vec<(V3, f64, f64, [V3; 3])>,
}

impl TwistTube {
    pub fn new(ctrl: &[V3], r: f64, n: usize, amp: f64, pitch: f64) -> TwistTube {
        TwistTube::tapered(ctrl, &[r, r], n, amp, pitch)
    }
    /// With radii spread evenly along the curve.
    pub fn tapered(ctrl: &[V3], radii: &[f64], n: usize, amp: f64, pitch: f64) -> TwistTube {
        let q = spline(ctrl, 24);
        let mut at = vec![0.0];
        for w in q.windows(2) {
            at.push(at[at.len() - 1] + (w[1] - w[0]).len());
        }
        let axis = [0, 1, 2].map(|k| q.iter().map(|p| p[k]).collect::<Vec<f64>>());
        let len = at[at.len() - 1];
        let s: Vec<f64> = linspace(0.0, len, ((len / 0.16) as usize).max(3)).collect();
        let p: Vec<V3> = s.iter().map(|&u| V3([0, 1, 2].map(|k| interp(u, &at, &axis[k])))).collect();
        let knots: Vec<f64> = linspace(0.0, 1.0, radii.len()).collect();
        let r: Vec<f64> = linspace(0.0, 1.0, p.len()).map(|u| interp(u, &knots, radii)).collect();
        TwistTube::along(&p, &s, &r, n, amp, pitch)
    }
    /// Round a line of points with their arc length and radius.
    fn along(p: &[V3], s: &[f64], r: &[f64], n: usize, amp: f64, pitch: f64) -> TwistTube {
        let tangents = tangents(p);
        let mut side = tangents[0].cross(v(0.31, 0.52, 0.8));
        let mut line = Vec::new();
        for (i, t) in tangents.into_iter().enumerate() {
            side = (side - t * side.dot(t)).unit();
            line.push((p[i], r[i], s[i], [t, side, t.cross(side)]));
        }
        TwistTube { n: n as f64, amp, pitch, line }
    }
    /// Distance from the line, its radius and arc length there, and the height of the strands (0 in the grooves, 1 on top).
    fn near(&self, p: V3) -> (f64, f64, f64, f64) {
        let d2 = |q: V3| (p - q).dot(p - q);
        let &(q, r, s, [t, side, up]) = self.line.iter().min_by(|a, b| d2(a.0).total_cmp(&d2(b.0))).expect("a rope has points");
        let rel = p - q;
        // the arc length is carried on past the point along the tangent: no steps in the grooves
        let turn = rel.dot(up).atan2(rel.dot(side)) - TAU * (s + rel.dot(t)) / self.pitch;
        (rel.len(), r, s, (0.5 * self.n * turn).sin().abs().sqrt())
    }
}

impl Prim for TwistTube {
    fn bbox(&self) -> (V3, V3) {
        let m = V3::splat(self.line.iter().map(|q| q.1).fold(0.0, f64::max) + self.amp + 0.1);
        let p = self.line[0].0;
        let (lo, hi) = self.line.iter().fold((p, p), |b, q| (b.0.min(q.0), b.1.max(q.0)));
        (lo - m, hi + m)
    }
    fn at(&self, p: V3) -> f64 {
        let (d, r, _, w) = self.near(p);
        (d - r - self.amp * (w - 0.6) * r.min(1.0)) * 0.85
    }
}

/// Cut n twisted strands into the body round the line p (arc length s, radii r) in the field.
#[allow(clippy::too_many_arguments)]
pub fn twist_pass(f: &mut Field, p: &[V3], s: &[f64], r: &[f64], n: usize, amp: f64, pitch: f64, band: f64, limit: f64) {
    twist_pass_from(f, p, s, r, n, amp, pitch, band, limit, |_| 1.0);
}

/// `twist_pass` with the depth of the strands times weight(arc length).
#[allow(clippy::too_many_arguments)]
pub fn twist_pass_from(f: &mut Field, p: &[V3], s: &[f64], r: &[f64], n: usize, amp: f64, pitch: f64, band: f64, limit: f64, weight: impl Fn(f64) -> f64 + Sync) {
    let rope = TwistTube::along(p, s, r, n, amp, pitch);
    let top = r.iter().copied().fold(0.0, f64::max);
    f.ripple(band, |q| {
        let (d, r, s, w) = rope.near(q);
        let fade = ((limit - d / r) / 0.2).clamp(0.0, 1.0);
        -fade * weight(s) * amp * (w - 0.7) * (r / top + 0.2).min(1.0)
    });
}

/// Layer of thickness t poured over a part: it covers everything above z0 and runs down in n uneven drips of up to
/// `drip` mm round the vertical axis through c.
pub fn coat(prim: impl Prim + 'static, t: f64, z0: f64, drip: f64, n: usize, seed: u64, c: (f64, f64)) -> impl Prim {
    let mut rng = Rng::new(seed);
    let ph = rng.uniforms(0.0, TAU, 3)[0];
    let am = rng.uniforms(0.45, 1.0, n);
    let (lo, hi) = prim.bbox();
    let (lo, hi) = (lo - V3::splat(t + 0.3), hi + V3::splat(t + 0.3));
    let f = move |p: V3| {
        let a = modulo((p[1] - c.1).atan2(p[0] - c.0), TAU);
        let u = a / TAU * n as f64;
        let w = (PI * u.fract()).sin().powi(2);
        let z = z0 - drip * am[u as usize % n] * w.powf(1.5) + 0.12 * (3.0 * a + ph).sin();
        smax(prim.at(p) - t, z - p[2], 0.35)
    };
    Func(f, v(lo[0], lo[1], lo[2].max(z0 - drip - 0.8)), hi)
}

/// Coarse sugar grains, `amp` high, over a part.
pub fn sugar<P: Prim>(prim: P, seed: u64, amp: f64) -> impl Prim + use<P> {
    let n = Noise3::new(0.42, seed);
    Displace(prim, move |p: V3| amp * (0.5 - 1.6 * n.at(p).abs()), amp * 1.7)
}

/// Sugared gumdrop of radius r standing on c, 1.5 r high.
pub fn gumdrop(c: V3, r: f64, seed: u64) -> Op {
    add(sugar(Cone(c, c + UP * (0.9 * r), r, 0.62 * r), seed, 0.09), 0.05)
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

/// Six-sided crystal from a along d: radius r, length len, the last `tip` of it (a share) a six-sided point.
pub fn crystal(a: V3, d: V3, r: f64, len: f64, tip: f64, spin: f64) -> impl Prim + 'static {
    let m = basis(d, if d.unit()[2].abs() < 0.9 { v(0.2, 0.3, 0.9) } else { v(0.3, 1.0, 0.1) });
    let sides: [(f64, f64); 6] = std::array::from_fn(|i| (spin + i as f64 * PI / 3.0).sin_cos());
    let (b, e) = (a + m.0[2] * len, V3::splat(r * 1.16));
    let slope = r / (tip * len);
    let at = move |p: V3| {
        let q = m.inv(p - a);
        let h = sides.iter().map(|(s, c)| q[0] * c + q[1] * s).fold(f64::MIN, f64::max);
        let cap = (h - (len - q[2]) * slope) / (1.0 + slope * slope).sqrt();
        (h - r).max(cap).max(-q[2])
    };
    Func(at, a.min(b) - e, a.max(b) + e)
}

/// Candy corn from the middle of its broad end a along d: a plump tapering kernel, its three colors parted by grooves.
pub fn corn(cfg: &Cfg, a: V3, d: V3, len: f64, r: f64) -> Vec<Op> {
    corn_in(cfg, a, d, len, r, 0.06, 0.09)
}

/// `corn` blended by k into what it stands in; groove: radius of the two between its colors.
pub fn corn_in(cfg: &Cfg, a: V3, d: V3, len: f64, r: f64, k: f64, groove: f64) -> Vec<Op> {
    let d = d.unit();
    let t = cfg.r_feature(0.26 * r);
    let mut ops = vec![add(Cone(a + d * (0.6 * r), a + d * (len - t), r, t), k)];
    for u in [0.4, 0.7] {
        let at = r + (t - r) * (u * len - 0.6 * r) / (len - t - 0.6 * r);
        ops.push(sub(Ring(a + d * (u * len), d, at * 1.04, groove), 0.06));
    }
    ops
}

/// Round peppermint of radius r and thickness t: a disc with a swirl of n raised arms on both faces.
pub fn mint(c: V3, normal: V3, r: f64, t: f64, n: f64, relief: f64) -> impl Prim + 'static {
    let m = basis(normal, if normal.unit()[2].abs() < 0.9 { UP } else { v(0.0, 1.0, 0.0) });
    let at = move |p: V3| {
        let l = m.inv(p - c);
        let q = l[0].hypot(l[1]);
        let arms = (1.6 * (n * (l[1].atan2(l[0]) + 1.1 * q / r)).sin()).clamp(-1.0, 1.0) * (q / (0.3 * r)).clamp(0.0, 1.0);
        round_edge(q - r + 0.5 * t, l[2].abs() - 0.5 * t - relief * arms * 0.5, 0.5 * t) * 0.85
    };
    Func(at, c - V3::splat(r + t), c + V3::splat(r + t))
}

/// Candy cane: a rope of three strands along the curve through ctrl.
pub fn cane(cfg: &Cfg, ctrl: &[V3], r: f64) -> Op {
    add(TwistTube::new(ctrl, r.max(cfg.r_haft(0.5)), 3, 0.2, 4.2), 0.05)
}

/// Base, ground and figure as one solid.
pub fn assemble(cfg: &Cfg, diam: f64, seed: u64, bodies: Vec<Field>, ground: &[Op], vox: f64) -> Result<Manifold> {
    let (_, h, _) = base_dims(diam);
    let mut all = vec![textured_base(diam, Style::Earth, seed, cfg)?];
    for mut f in std::iter::once(Field::from_ops(ground, cfg.vox(vox), 0.6)).chain(bodies) {
        f.map(|p, d| d.max(h - 0.6 - p[2]));
        all.push(f.to_solid()?);
    }
    one_body(&all)
}

/// Angle of item i of n round a circle, starting at the front (-Y).
pub fn round_angle(i: f64, n: usize) -> f64 {
    TAU * i / n as f64 - PI / 2.0
}

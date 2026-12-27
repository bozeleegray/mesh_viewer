//! Parts of the great spiders (`detailed/giant_spider.py`): jointed legs with hair and spines, the relief of the abdomen.
//! So far what the Phase Spider uses.
use super::common::smoothstep;
use super::place::Union;
use crate::geom::{v, UP, V3};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Displace, Op, Prim, Tube};
use crate::Cfg;
use std::f64::consts::PI;
use std::sync::Arc;

/// Level direction on side s (1 left, -1 right), yaw degrees back from straight out.
fn level(s: f64, yaw: f64) -> V3 {
    let a = yaw.to_radians();
    v(s * a.cos(), a.sin(), 0.0)
}

/// Joints of a leg from the hip outward: segment lengths, their elevations in degrees, `step` degrees of yaw from one
/// to the next. With `ground`, the elevations of the last two segments are solved so that the tip lands on it.
pub fn leg(hip: V3, s: f64, yaw: f64, step: f64, lens: &[f64], elevs: &[f64], ground: Option<f64>) -> Vec<V3> {
    let mut pts = vec![hip];
    let fixed = lens.len() - if ground.is_some() { 2 } else { 0 };
    let side = |i: usize| level(s, yaw + step * i as f64);
    let mut p = hip;
    for i in 0..fixed {
        let (sin, cos) = elevs[i].to_radians().sin_cos();
        p = p + (side(i) * cos + UP * sin) * lens[i];
        pts.push(p);
    }
    let Some(ground) = ground else { return pts };
    const REL: f64 = 28.0; // the last segment is this much flatter than the one before
    let (mut a, mut b) = (lens[fixed], lens[fixed + 1]);
    let fall = |a: f64, b: f64, m: f64| a * m.to_radians().sin() + b * (m + REL).to_radians().sin();
    while a * 85.0f64.to_radians().sin() + b * (85.0 - REL).to_radians().sin() < p[2] - ground {
        a *= 1.05;
        b *= 1.05;
    }
    let (mut lo, mut hi) = (-85.0, 0.0);
    for _ in 0..40 {
        let m = 0.5 * (lo + hi);
        if p[2] + fall(a, b, m) < ground {
            lo = m;
        } else {
            hi = m;
        }
    }
    let m = (0.5 * (lo + hi)).to_radians();
    let t = m + REL.to_radians();
    let q = p + (side(fixed) * m.cos() + UP * m.sin()) * a;
    pts.extend([q, q + (side(fixed + 1) * t.cos() + UP * t.sin()) * b]);
    pts
}

/// One seamless segment from a to b: pinched by wa and wb at the ends, swelling to `mid.0` at `mid.1`, with low hair
/// combed along it that fades out at the joints.
fn podomere(a: V3, b: V3, ra: f64, mid: (f64, f64), rb: f64, wa: f64, wb: f64, noise: &Arc<Noise3>, amp: f64) -> Box<dyn Prim> {
    let pts = [0.0, 0.1, mid.1, 0.9, 1.0].map(|t| a + (b - a) * t);
    let tube = Tube::new(&pts, &[ra * wa, ra, mid.0, rb, rb * wb], false);
    if amp <= 0.0 {
        return Box::new(tube);
    }
    let l = (b - a).len();
    let d = (b - a).unit();
    let hint = if d[2].abs() < 0.9 { UP } else { v(1.0, 0.0, 0.0) };
    let e1 = (hint - d * hint.dot(d)).unit();
    let e2 = d.cross(e1);
    let n = (2.0 * PI * mid.0 / 0.4).round_ties_even().max(6.0);
    let noise = noise.clone();
    let hair = move |p: V3| {
        let q = p - a;
        let s = q.dot(d) / l;
        let th = q.dot(e2).atan2(q.dot(e1));
        let nz = noise.at(p);
        let g = 0.5 + 0.5 * (n * th + 2.4 * nz).sin();
        let dash = smoothstep(0.15, 0.75, 0.5 + 0.5 * (2.0 * PI * s * l / 0.85 + 4.0 * nz + 1.7 * th).sin());
        amp * g * (0.35 + 0.65 * dash) * smoothstep(0.0, 0.14, s) * smoothstep(1.0, 0.86, s)
    };
    Box::new(Displace(tube, hair, amp))
}

/// Leg through the joints: `rj` the radius at each, `mids` the (radius, position) of each segment's belly.
pub fn leg_ops(pts: &[V3], rj: &[f64], mids: &[(f64, f64)], noise: &Arc<Noise3>, amp: f64) -> [Op; 2] {
    let n = pts.len() - 1;
    let mut segs: Vec<_> = (0..n)
        .map(|i| {
            let (wa, wb) = (if i == 0 { 1.0 } else { 0.8 }, if i == n - 1 { 1.0 } else { 0.8 });
            podomere(pts[i], pts[i + 1], rj[i], mids[i], rj[i + 1], wa, wb, noise, amp)
        })
        .collect();
    let coxa = segs.remove(0);
    [Op { cut: false, prim: coxa, k: 0.3 }, add(Union(segs, 0.0), 0.04)]
}

/// Rows of spines on a leg segment.
pub struct Spines<'a> {
    /// Angles of the rows round the leg, from its upper side.
    pub rows: &'a [f64],
    /// Spines in a row.
    pub n: usize,
    pub length: f64,
    /// Where a row starts and ends along the segment.
    pub span: (f64, f64),
    pub rake: f64,
}

/// Tapering thorns from a to b, raked toward b; `r_at` the radius of the leg along it.
pub fn spines(cfg: &Cfg, a: V3, b: V3, r_at: impl Fn(f64) -> f64, rng: &mut Rng, s: &Spines) -> Vec<Op> {
    let l = (b - a).len();
    let d = (b - a) / l;
    let up = UP - d * d[2];
    let up = up / (up.len() + 1e-9);
    let side = d.cross(up);
    let (r0, r1) = (cfg.r_feature(cfg.pick(0.5, 0.62)), cfg.r_feature(0.3));
    let mut ops = Vec::new();
    for ang in s.rows {
        let radial = up * ang.cos() + side * ang.sin();
        for k in 0..s.n {
            let t = s.span.0 + (s.span.1 - s.span.0) * (k as f64 + 0.5) / s.n as f64 + rng.uniform(-0.04, 0.04);
            let base = a + d * (l * t) + radial * (r_at(t) * 0.7);
            let ln = s.length * rng.uniform(0.85, 1.1);
            ops.push(add(Cone(base, base + (radial * s.rake + d) / s.rake.hypot(1.0) * ln, r0, r1), 0.07));
        }
    }
    ops
}

/// Relief on top of an abdomen centered at c: a raised, grooved heart mark, two pairs of dimples beside it and four
/// chevrons behind (negative = raised).
pub fn abdomen_relief(c: V3) -> impl Fn(V3) -> f64 + Send + Sync + Clone + 'static {
    move |p| {
        let (u, w) = (p[0] - c[0], p[1] - c[1]);
        let t = (w + 7.2) / 8.4;
        let e = 1.35 * (t * (1.0 - t)).max(0.0).sqrt() * 2.0 * (1.0 - 0.35 * t) - u.abs();
        let mut out = 0.0;
        if t > 0.0 && t < 1.0 {
            out += -0.3 * smoothstep(-0.12, 0.25, e) + 0.26 * smoothstep(0.32, 0.0, (e + 0.32).abs());
        }
        for (sv, su) in [(-3.6, 2.1), (-1.2, 2.5)] {
            for sg in [-1.0, 1.0] {
                out += 0.24 * smoothstep(0.55, 0.0, (u - sg * su).hypot((w - sv) * 0.8));
            }
        }
        for (k, cc) in [2.0, 3.6, 5.0, 6.2].into_iter().enumerate() {
            let band = w - cc - 0.5 * u.abs();
            let lim = smoothstep(-0.3, 0.3, 4.4 - 0.75 * k as f64 - u.abs());
            out += lim * (0.18 * smoothstep(0.3, 0.0, (band - 0.62).abs()) - 0.24 * smoothstep(0.36, 0.0, band.abs()));
        }
        out * smoothstep(c[2] + 0.5, c[2] + 3.0, p[2])
    }
}

/// Fine hair combed from front to back over an abdomen centered at c, fading toward its poles.
pub fn abdomen_hair(c: V3, noise: Noise3, amp: f64) -> impl Fn(V3) -> f64 + Send + Sync + Clone + 'static {
    let noise = Arc::new(noise);
    move |p| {
        let rho = (p[0] - c[0]).hypot(p[2] - c[2]);
        amp * smoothstep(1.0, 3.5, rho) * smoothstep(-0.15, 0.45, noise.at(v(p[0] * 2.6, p[1] * 0.55, p[2] * 2.6)))
    }
}

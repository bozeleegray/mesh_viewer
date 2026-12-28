//! Spider parts (`detailed/giant_spider.py`): legs of pinched segments with combed setae and spines, the abdomen's relief
//! and hair.
use crate::Cfg;
use crate::geom::{UP, V3, v};
use crate::kits::common::smoothstep;
use crate::kits::parts::HardUnion;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Op, Prim, Tube, add};
use std::f64::consts::PI;
use std::sync::Arc;

/// Level direction of a leg on side s; yaw in degrees, positive to the rear.
pub fn level(s: f64, yaw: f64) -> V3 {
    let a = yaw.to_radians();
    v(s * a.cos(), a.sin(), 0.0)
}

/// Joints of a leg held in the air: every segment at its own elevation (degrees).
pub fn raised_leg(hip: V3, s: f64, yaw: f64, yaw_step: f64, lens: &[f64], elevs: &[f64]) -> Vec<V3> {
    let mut pts = vec![hip];
    for (i, (l, e)) in lens.iter().zip(elevs).enumerate() {
        let e = e.to_radians();
        pts.push(pts[i] + (level(s, yaw + yaw_step * i as f64) * e.cos() + UP * e.sin()) * *l);
    }
    pts
}

/// Joints of a leg from its hip. `lens` covers every segment, `elevs` all but the last two: those are solved so that the
/// tip lands at z = ground, with the last one 28 degrees flatter than the one before.
pub fn leg_points(hip: V3, s: f64, yaw: f64, yaw_step: f64, lens: &[f64], elevs: &[f64], ground: f64) -> Vec<V3> {
    let mut pts = vec![hip];
    let mut p = hip;
    let fixed = lens.len() - 2;
    let step = |i: usize, e: f64| level(s, yaw + yaw_step * i as f64) * e.cos() + UP * e.sin();
    for i in 0..fixed {
        p = p + step(i, elevs[i].to_radians()) * lens[i];
        pts.push(p);
    }
    let (mut lm, mut lt) = (lens[fixed], lens[fixed + 1]);
    let sin = |deg: f64| deg.to_radians().sin();
    while lm * sin(85.0) + lt * sin(85.0 - 28.0) < p[2] - ground {
        lm *= 1.05;
        lt *= 1.05;
    }
    let (mut lo, mut hi) = (-85.0, 0.0);
    for _ in 0..40 {
        let m = 0.5 * (lo + hi);
        (lo, hi) = if p[2] + lm * sin(m) + lt * sin(m + 28.0) < ground { (m, hi) } else { (lo, m) };
    }
    let m = 0.5 * (lo + hi);
    let q = p + step(fixed, m.to_radians()) * lm;
    pts.extend([q, q + step(fixed + 1, (m + 28.0).to_radians()) * lt]);
    pts
}

/// Short hair strands sunk along a segment, fading out at its joints.
fn setae(a: V3, b: V3, noise: Arc<Noise3>, amp: f64, r_mid: f64) -> impl Fn(V3) -> f64 + Send + Sync + 'static {
    let l = (b - a).len();
    let d = (b - a) / l;
    let e1 = if d[2].abs() < 0.9 { UP } else { v(1.0, 0.0, 0.0) };
    let e1 = (e1 - d * e1.dot(d)).unit();
    let e2 = d.cross(e1);
    let n = (2.0 * PI * r_mid / 0.4).round_ties_even().max(6.0);
    move |p| {
        let q = p - a;
        let s = q.dot(d) / l;
        let th = q.dot(e2).atan2(q.dot(e1));
        let nz = noise.at(p);
        let g = 0.5 + 0.5 * (n * th + 2.4 * nz).sin();
        let dash = smoothstep(0.15, 0.75, 0.5 + 0.5 * (2.0 * PI * s * l / 0.85 + 4.0 * nz + 1.7 * th).sin());
        amp * g * (0.35 + 0.65 * dash) * smoothstep(0.0, 0.14, s) * smoothstep(1.0, 0.86, s)
    }
}

/// Leg through the joints pts: `rj` the radii at the joints, `mids` the (radius, position) of each segment's belly. Each
/// segment is pinched to `waist` at its hinges; the first is blended into the body with `k_base`.
#[allow(clippy::too_many_arguments)]
pub fn jointed_leg(ops: &mut Vec<Op>, pts: &[V3], rj: &[f64], mids: &[(f64, f64)], noise: &Arc<Noise3>, amp: f64, waist: f64, k_base: f64) {
    let n = pts.len() - 1;
    let mut segs = (0..n).map(|i| {
        let (a, b, (rm, tm)) = (pts[i], pts[i + 1], mids[i]);
        let wa = if i == 0 { 1.0 } else { waist };
        let wb = if i == n - 1 { 1.0 } else { waist };
        let q = [0.0, 0.1, tm, 0.9, 1.0].map(|t| a + (b - a) * t);
        let tube = Tube::new(&q, &[rj[i] * wa, rj[i], rm, rj[i + 1], rj[i + 1] * wb], false);
        Box::new(Displace(tube, setae(a, b, noise.clone(), amp, rm), amp)) as Box<dyn Prim>
    });
    ops.push(Op { cut: false, prim: segs.next().expect("a coxa"), k: k_base });
    ops.push(add(HardUnion(segs.collect()), 0.04));
}

/// Rows of n thorns each on the segment from a to b, `rows` their angles round it from its upper side, between the
/// fractions `span` of its length, raked towards the foot. `r_at`: the segment's radius there.
#[allow(clippy::too_many_arguments)]
pub fn spines(cfg: &Cfg, ops: &mut Vec<Op>, a: V3, b: V3, r_at: impl Fn(f64) -> f64, rng: &mut Rng, rows: &[f64], n: usize, length: f64, span: (f64, f64), rake: f64) {
    let l = (b - a).len();
    let d = (b - a) / l;
    let up = UP - d * d[2];
    let up = up / (up.len() + 1e-9);
    let side = d.cross(up);
    for &ang in rows {
        let radial = up * ang.cos() + side * ang.sin();
        for k in 0..n {
            let t = span.0 + (span.1 - span.0) * (k as f64 + 0.5) / n as f64 + rng.uniform(-0.04, 0.04);
            let base = a + d * l * t + radial * r_at(t) * 0.7;
            let ln = length * rng.uniform(0.85, 1.1);
            let tip = base + (radial * rake + d) / rake.hypot(1.0) * ln;
            ops.push(add(Cone(base, tip, cfg.r_feature(cfg.pick(0.5, 0.62)), cfg.r_feature(0.3)), 0.07));
        }
    }
}

/// Relief on top of the abdomen centered at c, as a displacement: a raised heart mark in a groove, two pairs of dimples
/// beside it and four chevron ridges behind.
pub fn abdomen_relief(c: V3) -> impl Fn(V3) -> f64 + Send + Sync + Copy + 'static {
    move |p| {
        let (u, w) = (p[0] - c[0], p[1] - c[1]);
        let t = (w + 7.2) / 8.4;
        let e = 1.35 * (t * (1.0 - t)).max(0.0).sqrt() * 2.0 * (1.0 - 0.35 * t) - u.abs();
        let mut out = 0.0;
        if t > 0.0 && t < 1.0 {
            out = -0.3 * smoothstep(-0.12, 0.25, e) + 0.26 * smoothstep(0.32, 0.0, (e + 0.32).abs());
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

/// Fine hair combed to the rear over the abdomen centered at c, fading towards its poles.
pub fn abdomen_hair(c: V3, noise: Noise3, amp: f64) -> impl Fn(V3) -> f64 + Send + Sync + 'static {
    move |p| {
        let g = smoothstep(-0.15, 0.45, noise.at(v(p[0] * 2.6, p[1] * 0.55, p[2] * 2.6)));
        amp * smoothstep(1.0, 3.5, (p[0] - c[0]).hypot(p[2] - c[2])) * g
    }
}

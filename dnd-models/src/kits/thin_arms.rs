//! Bony arms and slender hands of the robed yokai.
use crate::Cfg;
use crate::geom::{M3, V3, frame, smoothstep, v};
use crate::kits::limbs::limb;
use crate::kits::loft;
use crate::kits::monster::yokai::{SKEW, axes};
use crate::sdf::{Cone, Ellipsoid, Field, Func, Op, Prim, Sphere, add};
use std::f64::consts::TAU;

/// Bony arm: elbow knob, forearm with two tendons.
pub fn arm(f: &mut Field, sh: V3, el: V3, wr: V3, s: f64) {
    f.add(limb(&[sh, (sh + el) / 2.0, el], &[0.98 * s, 0.82 * s, 0.68 * s], 6), 0.3);
    f.add(Sphere(el, 0.74 * s), 0.15);
    f.add(limb(&[el, el * 0.65 + wr * 0.35, wr], &[0.7 * s, 0.84 * s, 0.52 * s], 6), 0.15);
    let m = axes(wr - el, SKEW);
    for i in [-0.42, 0.42] {
        let o = m.0[0] * i * s;
        f.add(limb(&[el * 0.7 + wr * 0.3 + o, wr + o * 0.7], &[0.36 * s, 0.3 * s], 3), 0.12);
    }
}

/// Slender hand: from the wrist along d, the palm facing `palm`; curls = total bend (degrees) of each finger, index
/// first. thumb: +1 if the thumb lies on the side `palm` x d, else -1.
pub fn hand(cfg: &Cfg, wr: V3, d: V3, palm: V3, curls: [f64; 4], spread: f64, s: f64, thumb: f64) -> Vec<Op> {
    let d = d.unit();
    let pn = (palm - d * palm.dot(d)).unit();
    let sd = pn.cross(d) * thumb;
    let r = cfg.pick(0.33, 0.56) * s;
    let c = wr + d * 0.95 * s;
    let mut ops = vec![
        add(Cone(wr - d * 0.6, wr + d * 0.3, 0.5 * s, 0.47 * s), 0.2),
        add(Ellipsoid(c, v(0.92, cfg.pick(0.46, 0.62), 1.05) * s, M3([sd, pn, d])), 0.2),
    ];
    for (i, (ln, curl)) in [0.85, 0.95, 0.88, 0.7].into_iter().zip(curls).enumerate() {
        let u = i as f64;
        let p = c + sd * (0.68 - 0.46 * u) * s + d * (0.72 - 0.06 * (u - 1.0).abs()) * s;
        let f = (d + sd * spread * (1.5 - u)).unit();
        let mut pts = vec![p];
        for (bend, len) in [(0.2, 1.0), (0.55, 0.72), (1.0, 0.55)] {
            let b = curl.to_radians() * bend;
            pts.push(pts[pts.len() - 1] + (f * b.cos() + pn * b.sin()) * ln * len * s);
        }
        ops.push(add(limb(&pts, &[r * 1.05, r, r * 0.95, r * 0.88], 3), 0.05));
    }
    let p = wr + d * 0.55 * s + sd * 0.55 * s;
    let tip = [p, p + (sd * 0.55 + d * 0.5 + pn * 0.25) * s, p + (sd * 0.72 + d * 1.25 + pn * 0.45) * s];
    ops.push(add(limb(&tip, &[r * 1.25, r * 1.1, r * 0.92], 3), 0.1));
    ops
}

/// Thin, long-fingered hand from the wrist w along d. pn: palm side; thumb: side of the thumb; fan: degrees between
/// the fingers; curl: bend of each finger toward the palm, degrees per joint.
pub fn long_hand(cfg: &Cfg, w: V3, d: V3, pn: V3, thumb: V3, fan: f64, curl: [f64; 4]) -> Vec<Op> {
    let d = d.unit();
    let pn = (pn - d * pn.dot(d)).unit();
    let sd = pn.cross(d);
    let sd = if sd.dot(thumb) > 0.0 { sd } else { -sd };
    let mm = M3([sd, d.cross(sd), d]);
    let r = cfg.pick(0.29, 0.5);
    let mut ops = vec![
        add(Ellipsoid(w + d * 0.72, v(0.72, 0.4, 0.92), mm), 0.2),
        add(loft::tube(cfg, &[w - d * 0.4, w + d * 0.4], &[0.47, 0.5]), 0.2),
    ];
    for (i, (ll, c)) in [0.94, 1.05, 1.0, 0.82].into_iter().zip(curl).enumerate() {
        let g = (fan * (1.5 - i as f64)).to_radians();
        let o = d * g.cos() + sd * g.sin();
        let mut q = vec![
            w + d * 0.7 + sd * 0.3 * (1.5 - i as f64),
            w + d * (1.35 - 0.07 * (i as f64 - 1.0).abs()) + sd * 0.38 * (1.5 - i as f64) - pn * 0.08,
        ];
        for (k, l) in [0.95, 0.72, 0.62].into_iter().enumerate() {
            let a = (c * (k as f64 + 0.5)).to_radians();
            q.push(q[q.len() - 1] + (o * a.cos() + pn * a.sin()) * (ll * l));
        }
        ops.push(add(loft::cord(&q, &[0.3, 0.35, r + 0.04, r + 0.02, r]), 0.05));
    }
    let q = [
        w + d * 0.3 + sd * 0.35,
        w + d * 0.75 + sd * 0.85 + pn * 0.2,
        w + d * 1.35 + sd * 1.2 + pn * 0.42,
        w + d * 1.95 + sd * 1.3 + pn * 0.6,
    ];
    ops.push(add(loft::cord(&q, &[0.36, 0.4, 0.34, r]), 0.12));
    ops
}

/// Tapered sleeve from a (radius ra) to b (rb) with folds that wind round it, deepest toward b. amp, pitch, ph: depth,
/// spacing and phase of the folds.
pub fn sleeve(a: V3, b: V3, ra: f64, rb: f64, amp: f64, pitch: f64, ph: f64) -> impl Prim {
    let ((e0, e1, e2), ll) = (frame(b - a, crate::geom::UP), (b - a).len());
    let fr = M3([e0, e1, e2]);
    let reach = V3::splat(ra.max(rb) + amp);
    let fold = move |p: V3| {
        let V3([x, y, z]) = fr.inv(p - a);
        let (t, g) = ((z / ll).clamp(0.0, 1.0), y.atan2(x));
        let wave = (TAU * z / pitch + 1.7 * (g + ph).sin() + 0.6 * (2.0 * g + z).sin()).sin();
        let deep = smoothstep(0.0, 0.3, z / ll) * smoothstep(1.0, 0.75, z / ll) * wave;
        let r = ra + (rb - ra) * t + amp * (0.35 + 0.65 * t) * deep * (0.65 + 0.35 * (g * 2.0 + ph + 2.0 * z).sin());
        0.8 * ((x * x + y * y + (z - t * ll).powi(2)).sqrt() - r)
    };
    Func(fold, a.min(b) - reach, a.max(b) + reach)
}

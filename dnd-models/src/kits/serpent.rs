//! Snake hide (`_scales` in the Python spirit naga), and a whole scaled body (`Serpent`).
use crate::geom::{interp, smoothstep, tangents, UP, V3};
use crate::kits::common::arclen;
use crate::sdf::{Field, Prim};
use crate::Cfg;
use std::f64::consts::TAU;

/// Overlapping scales round a body: `around` scales to a row, `long` mm each, as relief of height `amp` that starts
/// `from` mm down the body. `band` = (period, half width, rise): smooth raised chevrons across the back.
pub struct Scales {
    pub amp: f64,
    pub from: f64,
    pub around: usize,
    pub long: f64,
    pub band: Option<(f64, f64, f64)>,
}

impl Scales {
    /// Raise the scales on the surface near the body's centre line `pts` with radii `rads`. Alternate rows are offset by
    /// half a scale; each scale rises from its overlapped root to a curved free edge facing the tail. The relief fades on
    /// thin parts.
    pub fn apply(&self, f: &mut Field, pts: &[V3], rads: &[f64]) {
        let step = |x: f64| smoothstep(0.0, 1.0, x);
        let mut cum = vec![0.0];
        for w in pts.windows(2) {
            cum.push(cum[cum.len() - 1] + (w[1] - w[0]).len());
        }
        let end = cum[cum.len() - 1];
        f.ripple(0.6, |p| {
            let (mut best, mut l, mut rad, mut axis) = (f64::INFINITY, 0.0, V3::splat(0.0), UP);
            for (i, w) in pts.windows(2).enumerate() {
                let (seg, ln) = (w[1] - w[0], cum[i + 1] - cum[i]);
                let t = ((p - w[0]).dot(seg) / (ln * ln)).clamp(0.0, 1.0);
                let q = p - (w[0] + seg * t);
                if q.len() < best {
                    (best, l, rad, axis) = (q.len(), cum[i] + t * ln, q, seg * (1.0 / ln));
                }
            }
            let rr = interp(l, &cum, rads);
            let fade = step((rr + 0.4 - best) / 0.3) * step(l - self.from) * step((end - 0.6 - l) / 0.6) * (rr / 1.6).clamp(0.0, 1.0);
            if fade == 0.0 {
                return 0.0;
            }
            let side = axis.cross(UP);
            let side = side * (1.0 / side.len().max(1e-9));
            let th = rad.dot(side.cross(axis)).atan2(rad.dot(side));
            let a = l / self.long;
            let b = th / TAU * self.around as f64 + 0.5 * a.floor();
            let fb = b - b.floor() - 0.5;
            let saw = a + 1.1 * fb * fb;
            let mut relief = self.amp * (0.45 - (saw - saw.floor()).powf(1.3));
            if let Some((period, half, rise)) = self.band {
                let ph = (l + 0.8 * rr * th.cos().powi(2)) / period; // chevrons point to the head along the spine
                let on = step((half - (ph - ph.round_ties_even()).abs() * period) / 0.2);
                relief = relief * (1.0 - 0.75 * on) - rise * on;
            }
            fade * relief
        });
    }
}

/// Body of a snake as one solid: rows of keeled scales, broad plates on the belly and, with a `zigzag` height, the band down
/// the back of an adder.
pub struct Serpent {
    pts: Vec<V3>,
    r: Vec<f64>,
    s: Vec<f64>,
    back: Vec<V3>, // direction of its back at each point
    relief: f64,
    zigzag: f64,
    pad: f64,
}

impl Serpent {
    /// Center line and radii from the tail to the neck; `up`: direction of the back at a fraction of the length.
    pub fn new(cfg: &Cfg, pts: Vec<V3>, r: Vec<f64>, zigzag: f64, up: impl Fn(f64) -> V3) -> Serpent {
        let s = arclen(&pts);
        let (total, tang) = (s[s.len() - 1], tangents(&pts));
        let back = tang.iter().zip(&s).map(|(t, s)| up(s / total).perp(*t)).collect();
        let pad = r.iter().fold(0.0, |a: f64, b| a.max(*b)) + 0.2;
        Serpent { pts, r, s, back, relief: cfg.pick(0.1, 0.0), zigzag, pad }
    }
}

impl Prim for Serpent {
    fn bbox(&self) -> (V3, V3) {
        let (lo, hi) = self.pts.iter().fold((self.pts[0], self.pts[0]), |(a, b), p| (a.min(*p), b.max(*p)));
        (lo - V3::splat(self.pad), hi + V3::splat(self.pad))
    }
    fn at(&self, p: V3) -> f64 {
        let mut best = (f64::INFINITY, 0, 0.0);
        for i in 1..self.pts.len() {
            let (a, d) = (self.pts[i - 1], self.pts[i] - self.pts[i - 1]);
            let t = ((p - a).dot(d) / d.dot(d)).clamp(0.0, 1.0);
            let e = (p - a - d * t).len() - (self.r[i - 1] + (self.r[i] - self.r[i - 1]) * t);
            if e < best.0 {
                best = (e, i, t);
            }
        }
        let (e, i, t) = best;
        if e.abs() > 0.4 {
            return e;
        }
        let r = self.r[i - 1] + (self.r[i] - self.r[i - 1]) * t;
        let s = self.s[i - 1] + (self.s[i] - self.s[i - 1]) * t;
        let axis = (self.pts[i] - self.pts[i - 1]).unit();
        let up = self.back[i - 1].lerp(self.back[i], t).perp(axis);
        let q = p - self.pts[i - 1].lerp(self.pts[i], t);
        let a = q.dot(axis.cross(up)).atan2(q.dot(up)); // 0 on the back
        let saw = |x: f64| (x - x.floor() - 0.5).abs() * 2.0; // 0 mid-cell, 1 at its edge
        let zigzag = smoothstep(0.42, 0.3, (a - 0.42 * (2.0 * saw(s / 1.9) - 1.0)).abs());
        let belly = smoothstep(1.9, 2.1, a.abs());
        let (n, pitch) = (11.0, 0.62);
        let (x, y) = (a * n / TAU + s / pitch, a * n / TAU - s / pitch);
        let scale = saw(x).max(saw(y)).powi(4) * (1.0 - belly) + saw(s / 0.55).powi(6) * belly;
        let taper = (r / 0.8).min(1.0);
        e + taper * (self.relief * (scale - 0.35) - self.zigzag * zigzag * (1.0 - belly))
    }
}

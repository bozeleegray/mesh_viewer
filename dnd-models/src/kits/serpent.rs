//! Snake hide (`_scales` in the Python spirit naga).
use crate::geom::{interp, smoothstep, UP, V3};
use crate::sdf::Field;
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

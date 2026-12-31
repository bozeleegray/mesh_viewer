//! Hair that follows the body (`detailed/spinefur.py`): grooves along a swept body, down its legs and along its tail.
use crate::geom::V3;
use crate::kits::common::{arclen, nearest};
use crate::noise::Noise3;
use crate::sdf::Field;
use std::f64::consts::PI;

/// Samples of the lines the hair follows, each with the direction of its line and the one its angle is measured from.
#[derive(Default)]
pub struct Spines {
    pub p: Vec<V3>,
    t: Vec<V3>,
    up: Vec<V3>,
}

/// Coordinates of a point near a spine.
pub struct SpineCoords {
    /// Nearest sample of the spine.
    pub j: usize,
    /// Distance round the body, from the top.
    pub arc: f64,
    pub along: f64,
    /// 0 on the back, half a turn along the belly.
    pub ang: f64,
    pub r: f64,
}

/// Grooves `pitch` apart and `amp` deep within `band` of the surface; `slant`: how far they lean back and down over the
/// flanks; `clump`: size of the noise that bends them.
pub struct Hair {
    pub pitch: f64,
    pub amp: f64,
    pub band: f64,
    pub slant: f64,
    pub clump: f64,
    pub seed: u64,
}

impl Spines {
    /// Joints of a trunk or leg, sampled every 0.2 mm (`chain_samples`). `up`: e.g. the way the leg faces.
    pub fn chain(&mut self, joints: &[V3], up: V3) {
        for w in joints.windows(2) {
            let d = w[1] - w[0];
            let n = ((d.len() / 0.2) as usize).max(2);
            (0..n).for_each(|i| self.push(w[0] + d * (i as f64 * (1.0 / n as f64)), d, up));
        }
        let n = joints.len();
        self.push(joints[n - 1], joints[n - 1] - joints[n - 2], up);
    }

    pub fn push(&mut self, p: V3, t: V3, up: V3) {
        self.p.push(p);
        self.t.push(t);
        self.up.push(up);
    }

    /// Adds `groove` to the field within `band` of the surface: a function of the point, the nearest sample, the distance
    /// round the body from its `up`, the distance along the lines and the angle from `up` (`spine_coords`).
    pub fn relief(&self, f: &mut Field, band: f64, groove: impl Fn(V3, usize, f64, f64, f64) -> f64 + Sync) {
        let at = self.coords();
        f.map(|p, d| {
            if d.abs() >= band {
                return d;
            }
            let q = at(p);
            d + groove(p, q.j, q.arc, q.along, q.ang)
        });
    }

    /// Coordinates of points about the lines (`spine_coords`).
    pub fn coords(&self) -> impl Fn(V3) -> SpineCoords + Send + Sync + 'static {
        let s = arclen(&self.p);
        let axes: Vec<[V3; 3]> = (0..self.p.len())
            .map(|i| {
                let t = self.t[i].unit();
                let x = t.cross(self.up[i]);
                let x = x / x.len().max(1e-9);
                [t, x, x.cross(t)]
            })
            .collect();
        let line = self.p.clone();
        move |p| {
            let j = nearest(&line, p).0;
            let [va, vx, vz] = axes[j].map(|a| a.dot(p - line[j]));
            let (ang, r) = (vx.atan2(vz), vx.hypot(vz));
            SpineCoords { j, arc: ang * r, along: s[j] + va, ang, r }
        }
    }

    /// `spine_hair`; `weight`: of the grooves nearest to a sample, at the angle from its `up`.
    pub fn hair(&self, f: &mut Field, o: Hair, weight: impl Fn(usize, f64) -> f64 + Sync) {
        let (n1, n2) = (Noise3::new(1.1 * o.clump, o.seed), Noise3::new(0.35, o.seed + 1));
        self.relief(f, o.band, |p, j, arc, along, ang| {
            let phase = 2.0 * PI * (arc + o.slant * along * ang.abs().sin()) / o.pitch;
            // locks start and stop instead of running as endless ridges
            let lock = 0.55 + 0.45 * (n2.at(p) * 1.6 + 0.3).clamp(0.0, 1.0);
            o.amp * lock * weight(j, ang) * (phase + 2.2 * n1.at(p)).sin()
        });
    }
}

/// Soft lumpy relief over the band (`spine_noise`).
pub fn spine_noise(f: &mut Field, amp: f64, cell: f64, seed: u64, band: f64) {
    let n = Noise3::new(cell, seed);
    f.map(|p, d| if d.abs() < band { d + amp * n.at(p) } else { d });
}

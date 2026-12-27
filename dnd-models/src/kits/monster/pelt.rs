//! Fur and feathers as relief on the surface of a field: `FurRegion` and `fur_pass` of `detailed/canine.py`, `LockFur` of
//! `bugbear.py` and `bodyfur.py`.
use crate::geom::{modulo, v, UP, V3};
use crate::kits::fur::Cap;
use crate::kits::monster::num::smoothstep;
use crate::kits::place::frame;
use crate::noise::Noise3;
use crate::sdf::Field;
use crate::Cfg;

/// Relief that applies inside its capsules.
pub struct Pelt {
    pub caps: Vec<Cap>,
    pub value: Box<dyn Fn(V3) -> f64 + Send + Sync>,
}

fn noise(seed: u64) -> Noise3 {
    Noise3::with_size(1.0, seed, 96)
}

impl Pelt {
    pub fn new(caps: &[Cap], value: impl Fn(V3) -> f64 + Send + Sync + 'static) -> Pelt {
        Pelt { caps: caps.to_vec(), value: Box::new(value) }
    }

    /// Clumps along `flow` (`FurRegion`): cell = their width (mm), stretch = length / width, amp = groove depth (mm).
    pub fn clumps(caps: &[Cap], flow: V3, cell: f64, stretch: f64, amp: f64, seed: u64) -> Pelt {
        let (m, (a, b)) = (frame(flow, UP), rayon::join(|| noise(seed), || noise(seed + 101)));
        Pelt::new(caps, move |p| {
            let q = m.inv(p);
            let q = v(q[0] / cell, q[1] / cell, q[2] / (cell * stretch));
            // ridged noise: V-grooves along the zero set, i.e. elongated clumps between them
            amp * ((0.42 - a.at(q).abs()) + 0.18 * (0.42 - b.at(q * 2.1 + v(5.0, 0.0, 0.0)).abs()))
        })
    }

    /// Overlapping locks (`bugbear.LockFur`): flow = lie of the fur, width and length = lock size (mm), amp = tier step
    /// (mm). Along the flow the surface rises in tiers to ragged, pointed lock tips, then drops back under the next tier.
    pub fn sharp_locks(caps: &[Cap], flow: V3, w: f64, l: f64, amp: f64, seed: u64) -> Pelt {
        let (m, (clump, (tier, zig))) =
            (frame(flow, UP), rayon::join(|| noise(seed), || rayon::join(|| noise(seed + 31), || noise(seed + 57))));
        Pelt::new(caps, move |p| {
            let [a, b, c] = m.inv(p).0;
            let nc = clump.at(v(a / w, b / w, c / (w * 4.5))).abs();
            let groove = (1.0 - nc / 0.32).clamp(0.0, 1.0); // V grooves between the locks
            let zig = zig.at(v(a / (w * 1.3), b / (w * 1.3), c / (l * 5.0))).abs(); // V-shaped lock tips
            let off = 0.5 * tier.at(v(a / (w * 3.5), b / (w * 3.5), c / (l * 3.0)));
            let t = c / l + off + 0.9 * zig;
            let fr = t - t.floor();
            let saw = if fr < 0.8 { fr / 0.8 } else { (1.0 - fr) / 0.2 }.powf(1.3); // rises to the lock tip, then tucks under
            amp * (0.7 * (0.5 - saw) + 0.65 * groove * (0.5 + 0.5 * saw) - 0.15)
        })
    }

    /// Overlapping contour feathers (`owlbear.FeatherFur`): flow = the way they point (root to tip), w and l = feather size
    /// (mm), amp = step between rows (mm). Rows across the flow, staggered by half a feather; each feather rises from its
    /// root, tucked under the row above, to a scalloped tip over the root of the row below.
    pub fn feathers(caps: &[Cap], flow: V3, w: f64, l: f64, amp: f64, seed: u64) -> Pelt {
        let (m, (row, (na, nb))) = (frame(flow, UP), rayon::join(|| noise(seed), || rayon::join(|| noise(seed + 17), || noise(seed + 41))));
        Pelt::new(caps, move |p| {
            let [a, b, c] = m.inv(p).0;
            let t = c / l + 0.3 * row.at(v(a / (w * 3.0), b / (w * 3.0), c / (l * 4.0))); // rows wave gently
            let (r, fr) = (t.floor(), t - t.floor());
            let st = 0.5 * modulo(r, 2.0); // stagger alternate rows
            let q = v(a / (w * 2.0), b / (w * 2.0), r * 0.37);
            let (aa, bb) = (a / w + st + 0.18 * na.at(q), b / w + st + 0.18 * nb.at(q));
            let (ua, ub) = (aa - aa.floor() - 0.5, bb - bb.floor() - 0.5);
            let u = (2.0 * (ua * ua + ub * ub).sqrt() / 1.15).clamp(0.0, 1.0); // 0 on the rachis, 1 at the edge
            let tip = 0.95 - 0.7 * (u * u); // scalloped feather tip
            let hgt = if fr <= tip { (fr / tip).clamp(0.0, 1.0).powf(0.75) } else { (1.0 - (fr - tip) / 0.1).clamp(0.0, 1.0) };
            amp * (0.55 - hgt * (1.0 - 0.6 * smoothstep(0.62, 1.0, u))) // feathers part along their sides
        })
    }

    /// `sharp_locks`, on FDM 30 % wider and 30 % shallower (`bodyfur.LockFur`).
    #[allow(clippy::too_many_arguments)]
    pub fn locks(cfg: &Cfg, caps: &[Cap], flow: V3, w: f64, l: f64, amp: f64, seed: u64) -> Pelt {
        Pelt::sharp_locks(caps, flow, w * cfg.pick(1.0, 1.3), l, amp * cfg.pick(1.0, 0.7), seed)
    }
}

/// Lock fur regions down limbs: segments (top, bottom, radius), the fur lying from top to bottom.
pub fn limb_regions(cfg: &Cfg, segments: &[Cap], seed: u64, width: f64, length: f64, amp: f64) -> Vec<Pelt> {
    segments
        .iter()
        .enumerate()
        .map(|(k, &(a, b, r))| Pelt::locks(cfg, &[(a, b, r + 0.5)], (b - a).unit(), width, length, amp, seed + k as u64))
        .collect()
}

/// Distance from p to the segment a-b.
pub fn seg_dist(p: V3, a: V3, b: V3) -> f64 {
    let ba = b - a;
    let t = ((p - a).dot(ba) / (ba.dot(ba) + 1e-12)).clamp(0.0, 1.0);
    (p - (a + ba * t)).len()
}

/// Max over the capsules of a soft membership: 1 inside the radius, 0 beyond it + 0.8.
pub fn capsule_weight(p: V3, caps: &[Cap]) -> f64 {
    caps.iter().fold(0.0, |w, &(a, b, r)| w.max(smoothstep(r + 0.8, r - 0.2, seg_dist(p, a, b))))
}

/// Displace the band |d| < band of the field. `rest` applies where no region does; in the `quiet` capsules the fur fades
/// out (nose, lips, pads).
pub fn fur_pass(f: &mut Field, regions: &[Pelt], rest: &Pelt, quiet: &[Cap], band: f64) {
    f.map(|p, d| {
        if (d as f32).abs() >= band as f32 {
            return d;
        }
        let (mut wsum, mut acc) = (0.0, 0.0);
        for r in regions {
            let w = capsule_weight(p, &r.caps);
            if w > 1e-3 {
                acc += w * (r.value)(p);
                wsum += w;
            }
        }
        let left = (1.0f64 - wsum).clamp(0.0, 1.0);
        if left > 1e-3 {
            acc += left * (rest.value)(p);
        }
        d + acc / f64::max(wsum, 1.0) * (1.0 - capsule_weight(p, quiet))
    });
}

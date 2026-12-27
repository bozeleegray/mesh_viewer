//! Fur laid in locks along a body and its limbs (`detailed/bodyfur.py`), with the spline sweep of `brown_bear.py`,
//! `LockFur` of `bugbear.py` and `fur_pass` of `canine.py`.
use crate::geom::{linspace, v, V3, M3, UP};
use crate::kits::place::frame;
use crate::noise::Noise3;
use crate::sdf::Field;
use crate::Cfg;

/// A capsule (a, b, radius) that says where something applies.
pub type Cap = (V3, V3, f64);

/// Catmull-Rom spline through the control points, resampled to n points evenly spaced by length, with their 0..1 parameter.
pub fn catmull(ctrl: &[V3], n: usize) -> (Vec<V3>, Vec<f64>) {
    let m = ctrl.len();
    let mut c = vec![ctrl[0] * 2.0 - ctrl[1]];
    c.extend(ctrl);
    c.push(ctrl[m - 1] * 2.0 - ctrl[m - 2]);
    let mut pts = Vec::new();
    for q in c.windows(4) {
        let (p0, p1, p2, p3) = (q[0], q[1], q[2], q[3]);
        for i in 0..30 {
            let t = i as f64 * (1.0 / 30.0);
            let (t2, t3) = (t * t, t * t * t);
            pts.push((p1 * 2.0 + (-p0 + p2) * t + (p0 * 2.0 - p1 * 5.0 + p2 * 4.0 - p3) * t2 + (-p0 + p1 * 3.0 - p2 * 3.0 + p3) * t3) * 0.5);
        }
    }
    pts.push(ctrl[m - 1]);
    let mut s = vec![0.0];
    for w in pts.windows(2) {
        s.push(s[s.len() - 1] + (w[1] - w[0]).len());
    }
    let total = s[s.len() - 1];
    let interp = |x: f64| {
        let j = s.partition_point(|&a| a <= x);
        if j >= s.len() {
            return pts[pts.len() - 1];
        }
        let (i, t) = (j - 1, x - s[j - 1]);
        (pts[j] - pts[i]) / (s[j] - s[i]) * t + pts[i]
    };
    let si: Vec<f64> = linspace(0.0, total, n).collect();
    (si.iter().map(|&x| interp(x)).collect(), si.iter().map(|&x| x / total).collect())
}

/// Columns (side, tangent, up) of a frame along the tangent.
pub fn frame_at(t: V3) -> M3 {
    let t = t.unit();
    let x = t.cross(v(0.0, 0.0, 1.0)).unit();
    M3([x, t, x.cross(t)])
}

/// Directional fur of overlapping locks: caps say where it applies, flow is the lie of the fur, width and length the
/// lock size (mm), amp the tier step (mm).
pub struct LockFur {
    caps: Vec<Cap>,
    w: f64,
    l: f64,
    amp: f64,
    u: M3,
    n_clump: Noise3,
    n_tier: Noise3,
    n_zig: Noise3,
}

/// Relief of a coat for `fur_pass`: where it applies and how it displaces the surface there.
pub trait Coat: Sync {
    fn caps(&self) -> &[Cap];
    fn value(&self, p: V3) -> f64;
}

impl Coat for Box<dyn Coat> {
    fn caps(&self) -> &[Cap] {
        (**self).caps()
    }
    fn value(&self, p: V3) -> f64 {
        (**self).value(p)
    }
}

impl LockFur {
    /// On FDM the locks are 30 % wider and 30 % shallower (`LockFur` of `bodyfur.py`).
    pub fn new(cfg: &Cfg, caps: Vec<Cap>, flow: V3, width: f64, length: f64, amp: f64, seed: u64) -> LockFur {
        LockFur::plain(caps, flow, width * cfg.pick(1.0, 1.3), length, amp * cfg.pick(1.0, 0.7), seed)
    }

    /// The same locks on both printers (`LockFur` of `bugbear.py`).
    pub fn plain(caps: Vec<Cap>, flow: V3, width: f64, length: f64, amp: f64, seed: u64) -> LockFur {
        let noise = |s: u64| Noise3::with_size(1.0, s, 96);
        let (n_clump, (n_tier, n_zig)) = rayon::join(|| noise(seed), || rayon::join(|| noise(seed + 31), || noise(seed + 57)));
        LockFur { caps, w: width, l: length, amp, u: frame(flow, UP), n_clump, n_tier, n_zig }
    }
}

impl Coat for LockFur {
    fn caps(&self) -> &[Cap] {
        &self.caps
    }
    fn value(&self, p: V3) -> f64 {
        let [a, b, c] = self.u.inv(p).0;
        let (w, l) = (self.w, self.l);
        let nc = self.n_clump.at(v(a / w, b / w, c / (w * 4.5))).abs();
        let groove = (1.0 - nc / 0.32).clamp(0.0, 1.0); // V grooves between the locks
        let zig = self.n_zig.at(v(a / (w * 1.3), b / (w * 1.3), c / (l * 5.0))).abs(); // V-shaped lock tips
        let off = 0.5 * self.n_tier.at(v(a / (w * 3.5), b / (w * 3.5), c / (l * 3.0)));
        let t = c / l + off + 0.9 * zig;
        let fr = t - t.floor();
        let saw = if fr < 0.8 { fr / 0.8 } else { (1.0 - fr) / 0.2 }.powf(1.3); // rises to the lock tip, then tucks under
        self.amp * (0.7 * (0.5 - saw) + 0.65 * groove * (0.5 + 0.5 * saw) - 0.15)
    }
}

/// Lock fur regions along a swept spline body. spans: (u0, u1, width, length, amp), each cut into `pieces` capsules
/// whose flow follows the spline tangent with a downward `droop`.
#[allow(clippy::too_many_arguments)]
pub fn spline_regions(cfg: &Cfg, pts: &[V3], u: &[f64], profile: impl Fn(f64) -> (f64, f64), spans: &[(f64, f64, f64, f64, f64)], seed: u64, pieces: usize, droop: f64) -> Vec<LockFur> {
    const PAD: f64 = 0.8;
    let mut regs = Vec::new();
    let n = (pts.len() - 1) as f64;
    let mut s = seed;
    for &(u0, u1, width, length, amp) in spans {
        let cuts: Vec<f64> = linspace(u0, u1, pieces + 1).collect();
        for c in cuts.windows(2) {
            let (i0, i1) = ((c[0] * n).round_ties_even() as usize, (c[1] * n).round_ties_even() as usize);
            if i1 <= i0 {
                continue;
            }
            let r = [i0, (i0 + i1) / 2, i1].iter().map(|&i| profile(u[i])).map(|(a, b)| a.max(b)).fold(f64::NEG_INFINITY, f64::max) + PAD;
            let flow = ((pts[i1] - pts[i0]).unit() + v(0.0, 0.0, -droop)).unit();
            regs.push(LockFur::new(cfg, vec![(pts[i0], pts[i1], r)], flow, width, length, amp, s));
            s += 1;
        }
    }
    regs
}

/// Lock fur regions down limbs: segments (top, bottom, radius), the fur lying from top to bottom.
pub fn limb_regions(cfg: &Cfg, segments: &[Cap], seed: u64, width: f64, length: f64, amp: f64) -> Vec<LockFur> {
    const PAD: f64 = 0.5;
    segments.iter().enumerate().map(|(k, &(a, b, r))| LockFur::new(cfg, vec![(a, b, r + PAD)], (b - a).unit(), width, length, amp, seed + k as u64)).collect()
}

/// Max over the capsules of a soft membership: 1 inside r, 0 beyond r + 0.8.
fn capsule_weight(p: V3, caps: &[Cap]) -> f64 {
    caps.iter().fold(0.0, |w, &(a, b, r)| {
        let ba = b - a;
        let t = ((p - a).dot(ba) / (ba.dot(ba) + 1e-12)).clamp(0.0, 1.0);
        let dist = (p - (a + ba * t)).len();
        let (e0, e1) = (r + 0.8, r - 0.2);
        let s = ((dist - e0) / (e1 - e0)).clamp(0.0, 1.0);
        w.max(s * s * (3.0 - 2.0 * s))
    })
}

/// Displace the band |d| < band of the field. `default` applies where no region does; in the `quiet` capsules the fur
/// fades out (nose, lips, pads).
pub fn fur_pass<C: Coat>(f: &mut Field, regions: &[C], default: &LockFur, quiet: &[Cap], band: f64) {
    f.map(|p, d| {
        if (d as f32).abs() >= band as f32 {
            return d;
        }
        let (mut wsum, mut acc) = (0.0, 0.0);
        for r in regions {
            let w = capsule_weight(p, r.caps());
            if w > 1e-3 {
                acc += w * r.value(p);
                wsum += w;
            }
        }
        let rest = (1.0f64 - wsum).clamp(0.0, 1.0);
        if rest > 1e-3 {
            acc += rest * default.value(p);
        }
        let mut fur = acc / f64::max(wsum, 1.0);
        if !quiet.is_empty() {
            fur *= 1.0 - capsule_weight(p, quiet);
        }
        d + fur
    });
}

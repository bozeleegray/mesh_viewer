//! Coats of fur laid on a field, and the paws, eyes and snarl lines of furred beasts. From `detailed/canine.py`,
//! `bugbear.py`, `bodyfur.py` and `brown_bear.py`.
use crate::geom::{basis, frame, linspace, smoothstep, v, M3, UP, V3};
use crate::kits::parts::{paw_frame, surface_groove};
use crate::noise::Noise3;
use crate::sdf::{add, rod, sub, Cone, Ellipsoid, Field, Op, Sphere};
use crate::Cfg;

/// Where a coat of fur grows: segments with a radius.
pub type Cap = (V3, V3, f64);

/// 1 inside a capsule, fading to 0 at 0.8 mm outside; the largest over all of them.
pub fn weight(p: V3, caps: &[Cap]) -> f64 {
    let one = |&(a, b, r): &Cap| {
        let ba = b - a;
        let t = ((p - a).dot(ba) / (ba.dot(ba) + 1e-12)).clamp(0.0, 1.0);
        smoothstep(r + 0.8, r - 0.2, (p - (a + ba * t)).len())
    };
    caps.iter().map(one).fold(0.0, f64::max)
}

/// A coat of fur: where it grows, and how far it moves the surface (positive = inward) at a point.
pub trait Coat: Sync {
    fn caps(&self) -> &[Cap];
    fn value(&self, p: V3) -> f64;
}

/// No fur: the default region of a `fur_pass` that only covers parts of a figure.
pub struct Bald;

impl Coat for Bald {
    fn caps(&self) -> &[Cap] {
        &[]
    }
    fn value(&self, _: V3) -> f64 {
        0.0
    }
}

/// Clumps along `flow`: ridged noise, `cell` wide, `stretch` times as long, `amp` deep (`canine.FurRegion`).
pub struct FurRegion {
    caps: Vec<Cap>,
    axes: M3,
    cell: f64,
    stretch: f64,
    amp: f64,
    noise: [Noise3; 2],
}

impl FurRegion {
    pub fn new(caps: &[Cap], flow: V3, cell: f64, stretch: f64, amp: f64, seed: u64) -> FurRegion {
        let (u, w, along) = frame(flow, UP);
        let noise = [seed, seed + 101].map(|s| Noise3::with_size(1.0, s, 96));
        FurRegion { caps: caps.to_vec(), axes: M3([u, w, along]), cell, stretch, amp, noise }
    }
}

impl Coat for Box<dyn Coat> {
    fn caps(&self) -> &[Cap] {
        (**self).caps()
    }
    fn value(&self, p: V3) -> f64 {
        (**self).value(p)
    }
}

impl Coat for FurRegion {
    fn caps(&self) -> &[Cap] {
        &self.caps
    }
    fn value(&self, p: V3) -> f64 {
        let q = self.axes.inv(p) / self.cell;
        let q = v(q[0], q[1], q[2] / self.stretch);
        let (a, b) = (self.noise[0].at(q), self.noise[1].at(q * 2.1 + v(5.0, 0.0, 0.0)));
        // V-grooves along the zero set, with elongated clumps between them
        self.amp * ((0.42 - a.abs()) + 0.18 * (0.42 - b.abs()))
    }
}

/// Overlapping pointed locks `width` by `length` along `flow`: the surface rises in tiers, `amp` high, to ragged lock tips
/// and drops back under the next tier (`bugbear.LockFur`). With `strands`, the tiers are lower and carry fine streaks of
/// hair on resin (`bugbear.StrandFur`).
pub struct LockFur {
    caps: Vec<Cap>,
    axes: M3,
    size: (f64, f64),
    amp: f64,
    noise: [Noise3; 3],
    strands: Strands,
}

/// What lies on the locks, with the scale of their tiers.
enum Strands {
    /// Nothing.
    None(f64),
    /// Streaks of hair: tier scale, spacing.
    Streaks(f64, f64, [Noise3; 2]),
    /// Fine grooves, gently waved: spacing, depth.
    Hair(f64, f64, [Noise3; 3]),
}

impl LockFur {
    pub fn plain(caps: &[Cap], flow: V3, width: f64, length: f64, amp: f64, seed: u64) -> LockFur {
        let (u, w, along) = frame(flow, UP);
        let noise = [seed, seed + 31, seed + 57].map(|s| Noise3::with_size(1.0, s, 96));
        LockFur { caps: caps.to_vec(), axes: M3([u, w, along]), size: (width, length), amp, noise, strands: Strands::None(1.0) }
    }
    /// The same with locks 30 % wider and 30 % shallower on FDM.
    pub fn new(cfg: &Cfg, caps: Vec<Cap>, flow: V3, width: f64, length: f64, amp: f64, seed: u64) -> LockFur {
        LockFur::plain(&caps, flow, width * cfg.pick(1.0, 1.3), length, amp * cfg.pick(1.0, 0.7), seed)
    }
    /// Lower tiers (scaled by `tier`) with streaks of hair `spacing` apart; plain locks on FDM.
    pub fn strands(self, cfg: &Cfg, seed: u64, tier: f64, spacing: f64) -> LockFur {
        if cfg.fdm {
            return self;
        }
        let noise = [seed + 77, seed + 91].map(|s| Noise3::with_size(1.0, s, 96));
        LockFur { strands: Strands::Streaks(tier, spacing, noise), ..self }
    }
    /// Short hair over visible muscle (`gnoll.HairFur`): halved tiers cut by hair grooves `depth` deep and `spacing` apart.
    /// On FDM only the tiers, a little lower.
    pub fn hair(self, cfg: &Cfg, seed: u64, spacing: f64, depth: f64) -> LockFur {
        if cfg.fdm {
            return LockFur { strands: Strands::None(0.75), ..self };
        }
        let noise = [(77, 96), (91, 96), (13, 64)].map(|(s, n)| Noise3::with_size(1.0, seed + s, n));
        LockFur { strands: Strands::Hair(spacing, depth, noise), ..self }
    }
}

impl Coat for LockFur {
    fn caps(&self) -> &[Cap] {
        &self.caps
    }
    fn value(&self, p: V3) -> f64 {
        let q = self.axes.inv(p);
        let (w, l) = self.size;
        let [clump, tier, zig] = &self.noise;
        let at = |n: &Noise3, across: f64, along: f64| n.at(v(q[0] / across, q[1] / across, q[2] / along));
        let groove = (1.0 - at(clump, w, w * 4.5).abs() / 0.32).clamp(0.0, 1.0);
        let t = q[2] / l + 0.5 * at(tier, w * 3.5, l * 3.0) + 0.9 * at(zig, w * 1.3, l * 5.0).abs();
        let fr = t - t.floor();
        let saw = (if fr < 0.8 { fr / 0.8 } else { (1.0 - fr) / 0.2 }).powf(1.3);
        let locks = self.amp * (0.7 * (0.5 - saw) + 0.65 * groove * (0.5 + 0.5 * saw) - 0.15);
        match &self.strands {
            Strands::None(tier) => tier * locks,
            Strands::Streaks(tier, ws, [a, b]) => {
                let streaks = at(a, *ws, ws * 9.0) + 0.5 * at(b, ws * 0.6, ws * 6.0);
                tier * locks + (0.25 * self.amp + 0.02).min(0.06) * streaks
            }
            Strands::Hair(ws, depth, [a, b, wave]) => {
                let shift = 1.2 * ws * at(wave, w * 2.5, l * 2.0);
                let (x, y) = (q[0] + shift, q[1] - shift);
                let line = |n: &Noise3, f: f64, along: f64, width: f64| {
                    let d = n.at(v(x / (ws * f), y / (ws * f), q[2] / (ws * along))).abs();
                    (1.0 - d / width).clamp(0.0, 1.0)
                };
                0.5 * locks + depth * (line(a, 1.0, 9.0, 0.22) + 0.6 * line(b, 0.6, 6.0, 0.2) - 0.35)
            }
        }
    }
}

/// Move the surface (the band |d| < band) by the fur of each region; `rest` covers what no region does. The fur fades
/// out inside `quiet` (nose, lips, pads).
pub fn fur_pass<C: Coat, D: Coat>(f: &mut Field, regions: &[C], rest: &D, quiet: &[Cap], band: f64) {
    f.ripple(band, |p| {
        let (mut sum, mut acc) = (0.0, 0.0);
        for r in regions {
            let w = weight(p, r.caps());
            if w > 1e-3 {
                acc += w * r.value(p);
                sum += w;
            }
        }
        if sum < 1.0 - 1e-3 {
            acc += (1.0 - sum) * rest.value(p);
        }
        acc / sum.max(1.0) * (1.0 - weight(p, quiet))
    });
}

/// Coat of one region alone, fading out around it.
pub fn patch(f: &mut Field, region: &dyn Coat, quiet: &[Cap], band: f64) {
    f.ripple(band, |p| {
        let w = weight(p, region.caps()) * (1.0 - weight(p, quiet));
        if w > 1e-3 {
            w * region.value(p)
        } else {
            0.0
        }
    });
}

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

/// Lock fur regions along a swept spline body. spans: (u0, u1, width, length, amp), each cut into `pieces` capsules
/// whose flow follows the spline tangent with a downward `droop`.
#[allow(clippy::too_many_arguments)]
pub fn spline_regions(cfg: &Cfg, pts: &[V3], u: &[f64], profile: impl Fn(f64) -> (f64, f64), spans: &[(f64, f64, f64, f64, f64)], seed: u64, pieces: usize, droop: f64) -> Vec<LockFur> {
    spline_regions_near(cfg, pts, u, profile, spans, seed, pieces, droop, 0.8)
}

/// The same with the capsules reaching `pad` beyond the body.
#[allow(clippy::too_many_arguments)]
pub fn spline_regions_near(cfg: &Cfg, pts: &[V3], u: &[f64], profile: impl Fn(f64) -> (f64, f64), spans: &[(f64, f64, f64, f64, f64)], seed: u64, pieces: usize, droop: f64, pad: f64) -> Vec<LockFur> {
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
            let r = [i0, (i0 + i1) / 2, i1].iter().map(|&i| profile(u[i])).map(|(a, b)| a.max(b)).fold(f64::NEG_INFINITY, f64::max) + pad;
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

/// First point where the ray from o (inside) leaves the field, or None (`Field::surface_point` returns the last one,
/// which can be on a neighboring limb).
pub fn first_hit(f: &Field, o: V3, d: V3, reach: f64) -> Option<V3> {
    let (d, step) = (d.unit(), f.h * 0.5);
    let mut last = f.sample(o);
    for i in 1..(reach / step).ceil() as usize {
        let now = f.sample(o + d * (i as f64 * step));
        if last < 0.0 && now >= 0.0 {
            return Some(o + d * (step * (i as f64 - 1.0 + last / (last - now))));
        }
        last = now;
    }
    None
}

/// Tapered segments through joints with joint knuckles; muscles: [(center, radii, R)].
pub fn leg_ops(joints: &[V3], radii: &[f64], k: f64, muscles: &[(V3, V3, M3)]) -> Vec<Op> {
    let mut ops = Vec::new();
    for i in 0..(joints.len() - 1) {
        ops.push(add(Cone(joints[i], joints[i + 1], radii[i], radii[i + 1]), k));
        if i + 2 < joints.len() {
            ops.push(add(Sphere(joints[i + 1], radii[i + 1] * 1.05), k * 0.6));
        }
    }
    for (c, rad, r) in muscles.iter().copied() {
        ops.push(add(Ellipsoid(c, rad, r), 0.5));
    }
    ops
}

/// Paw whose sole centre is c; f: toe direction, u: dorsal direction, s: scale.
/// Returns (body ops, detail ops). Detail ops (claws, pads, toe clefts) go after the fur pass.
/// side: +1 left paw, -1 right paw (puts the dewclaw on the inner side).
pub fn paw_ops(cfg: &Cfg, c: V3, f: V3, u: V3, s: f64, front: bool, side: f64, pads: bool, spread: f64) -> (Vec<Op>, Vec<Op>) {
    let m = paw_frame(f, u);
    let p = |q: V3| c + m * q * s;
    let (mut body, mut det) = (Vec::new(), Vec::new());
    body.push(add(Ellipsoid(p(v(0.0, -0.1, 0.6)), v(0.92, 1.15, 0.62) * s, m), 0.0));
    let xs = [-0.58, -0.2, 0.2, 0.58].map(|x| x * spread);
    let fy = [0.78, 1.02, 1.02, 0.78];
    // four toes
    for (x, y) in xs.into_iter().zip(fy) {
        body.push(add(Sphere(p(v(x, y, 0.42)), 0.4 * s), 0.18 * s));
        det.push(add(Cone(p(v(x, y + 0.3, 0.5)), p(v(x * 1.05, y + 0.62, 0.12)), cfg.r_feature(0.2 * s), cfg.r_feature(0.12 * s)), 0.05));
    }
    // clefts between the toes on the dorsal side
    for x in [-0.39, 0.0, 0.39] {
        det.push(sub(rod(p(v(x * spread, 0.65, 0.95)), p(v(x * spread, 1.35, 0.55)), 0.09 * s), 0.08 * s));
    }
    // dewclaw on the inner side, above the paw
    if front {
        let dx = -side * 0.78;
        body.push(add(Sphere(p(v(dx, -0.35, 1.45)), 0.3 * s), 0.15 * s));
        det.push(add(Cone(p(v(dx * 1.05, -0.2, 1.4)), p(v(dx * 1.12, 0.1, 1.05)), cfg.r_feature(0.16 * s), cfg.r_feature(0.1 * s)), 0.04));
    }
    // metacarpal pad and four digital pads on the sole (visible on a raised paw)
    if pads {
        det.push(add(Ellipsoid(p(v(0.0, -0.05, 0.08)), v(0.52, 0.42, 0.22) * s, m), 0.06 * s));
        for (x, y) in xs.into_iter().zip(fy) {
            det.push(add(Ellipsoid(p(v(x * 0.95, y - 0.02, 0.1)), v(0.27, 0.27, 0.16) * s, m), 0.04 * s));
        }
    }
    (body, det)
}

/// A beast's head in world points, for its fur and the details on it: scale, eyes (point inside the head, direction),
/// snarl lines (point inside, from, to), and the ends of the muzzle and of the jaw.
pub struct Head {
    pub s: f64,
    pub eyes: Vec<(V3, V3)>,
    pub grooves: Vec<(V3, V3, V3)>,
    pub muzzle: (V3, V3),
    pub jaw: (V3, V3),
    pub nose: V3,
    pub brow: V3,
    pub skull: V3,
}

/// Eyes and snarl wrinkles on the furred surface, found by marching out from inside the head.
pub fn surface_details(f: &mut Field, head: &Head) {
    let s = head.s;
    for &(o, d) in &head.eyes {
        let Some(p) = f.surface_point(o, d, 40.0) else { continue };
        let n = d.unit();
        // almond socket, and the eyeball set in under the lids
        f.sub(Ellipsoid(p + n * 0.08 * s, v(0.5, 0.32, 0.4) * s, basis(n, UP)), 0.12 * s);
        f.add(Sphere(p - n * 0.3 * s, 0.3 * s), 0.04 * s);
    }
    for &(o, d0, d1) in &head.grooves {
        surface_groove(f, o, d0, d1, 0.12 * s, 0.1 * s, 9, 0.0);
    }
}

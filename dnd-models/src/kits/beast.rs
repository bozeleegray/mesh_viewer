//! Beast helpers, ported from `detailed/canine.py`, `bodyfur.py`, `bugbear.py`, `panther.py` and `parts.py`: so far
//! what the Tiger uses (the Butcher needs none).
use crate::geom::{rot, v, M3, V3};
use crate::kits::figure::frame;
use crate::noise::Noise3;
use crate::sdf::{add, sub, Cone, Ellipsoid, Field, Op, Sphere};
use crate::Cfg;

fn smoothstep(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A capsule: end points and radius.
pub type Capsule = (V3, V3, f64);

/// Distance from p to segment ab.
fn seg_dist(p: V3, a: V3, b: V3) -> f64 {
    let ba = b - a;
    let t = ((p - a).dot(ba) / (ba.dot(ba) + 1e-12)).clamp(0.0, 1.0);
    (p - (a + ba * t)).len()
}

/// Max over capsules of a soft membership 1 inside r, 0 beyond r + 0.8.
fn capsule_weight(p: V3, caps: &[Capsule]) -> f64 {
    caps.iter().fold(0.0, |w, &(a, b, r)| w.max(smoothstep(r + 0.8, r - 0.2, seg_dist(p, a, b))))
}

/// Directional fur of overlapping locks for `fur_pass`. caps: capsules where it applies; flow: lie of the fur;
/// width / length: lock size (mm); amp: tier step (mm). Along the flow the surface rises in tiers to ragged, pointed
/// lock tips, then drops back under the next tier; clump grooves along the flow split each tier into locks.
pub struct LockFur {
    caps: Vec<Capsule>,
    w: f64,
    l: f64,
    amp: f64,
    u: (V3, V3, V3),
    n_clump: Noise3,
    n_tier: Noise3,
    n_zig: Noise3,
}

impl LockFur {
    /// With FDM softening (`bodyfur.LockFur`): the locks are 30 % wider and 30 % shallower there.
    pub fn new(cfg: &Cfg, caps: Vec<Capsule>, flow: V3, width: f64, length: f64, amp: f64, seed: u64) -> LockFur {
        LockFur {
            caps,
            w: width * cfg.pick(1.0, 1.3),
            l: length,
            amp: amp * cfg.pick(1.0, 0.7),
            u: frame(flow, crate::geom::UP),
            n_clump: Noise3::sized(1.0, seed, 96),
            n_tier: Noise3::sized(1.0, seed + 31, 96),
            n_zig: Noise3::sized(1.0, seed + 57, 96),
        }
    }

    fn value(&self, p: V3) -> f64 {
        let (a, b, c) = (p.dot(self.u.0), p.dot(self.u.1), p.dot(self.u.2));
        let (w, l) = (self.w, self.l);
        let nc = self.n_clump.at(v(a / w, b / w, c / (w * 4.5))).abs();
        let groove = (1.0 - nc / 0.32).clamp(0.0, 1.0); // V grooves between the locks
        let zig = self.n_zig.at(v(a / (w * 1.3), b / (w * 1.3), c / (l * 5.0))).abs(); // V-shaped lock tips
        let off = 0.5 * self.n_tier.at(v(a / (w * 3.5), b / (w * 3.5), c / (l * 3.0)));
        let t = c / l + off + 0.9 * zig;
        let fr = t - t.floor();
        let saw = (if fr < 0.8 { fr / 0.8 } else { (1.0 - fr) / 0.2 }).powf(1.3); // rises to the lock tip, then tucks under
        self.amp * (0.7 * (0.5 - saw) + 0.65 * groove * (0.5 + 0.5 * saw) - 0.15)
    }
}

/// Displace the band |d| < band of the field. `default` is used where no region applies; quiet: capsules where the fur
/// fades out (nose, lips, pads).
pub fn fur_pass(field: &mut Field, regions: &[LockFur], default: &LockFur, quiet: &[Capsule], band: f64) {
    field.map(|p, d| {
        if d.abs() >= band {
            return d;
        }
        let (mut wsum, mut acc) = (0.0, 0.0);
        for r in regions {
            let w = capsule_weight(p, &r.caps);
            if w > 1e-3 {
                acc += w * r.value(p);
                wsum += w;
            }
        }
        let rest = (1.0f64 - wsum).clamp(0.0, 1.0);
        if rest > 1e-3 {
            acc += rest * default.value(p);
        }
        let mut fur = acc / wsum.max(1.0);
        if !quiet.is_empty() {
            fur *= 1.0 - capsule_weight(p, quiet);
        }
        d + fur
    });
}

/// Paw whose sole center is c; f: toe direction, u: dorsal direction, s: scale; side: +1 left paw, -1 right paw.
/// Returns (body ops, detail ops). The detail ops are the toe clefts and, with `pads`, the pads; the claws of the
/// Python `paw_ops` are not ported, as the Tiger drops them. Detail ops go after the fur pass.
#[allow(clippy::too_many_arguments)]
pub fn paw_ops(c: V3, f: V3, u: V3, s: f64, front: bool, side: f64, pads: bool, spread: f64) -> (Vec<Op>, Vec<Op>) {
    let f = f.unit();
    let u = u.unit();
    let u = (u - f * u.dot(f)).unit();
    let m = M3([f.cross(u), f, u]);
    let p = |x: f64, y: f64, z: f64| c + (m * v(x, y, z)) * s;
    let (mut body, mut det) = (Vec::new(), Vec::new());
    body.push(add(Ellipsoid(p(0.0, -0.1, 0.6), v(0.92, 1.15, 0.62) * s, m), 0.0));
    let xs = [-0.58, -0.2, 0.2, 0.58].map(|x| x * spread);
    let fy = [0.78, 1.02, 1.02, 0.78];
    for (x, y) in xs.into_iter().zip(fy) {
        body.push(add(Sphere(p(x, y, 0.42), 0.4 * s), 0.18 * s)); // four toes
    }
    for x in [-0.39, 0.0, 0.39] {
        // clefts between the toes on the dorsal side
        det.push(sub(Cone(p(x * spread, 0.65, 0.95), p(x * spread, 1.35, 0.55), 0.09 * s, 0.09 * s), 0.08 * s));
    }
    if front {
        // dewclaw on the inner side, above the paw
        body.push(add(Sphere(p(-side * 0.78, -0.35, 1.45), 0.3 * s), 0.15 * s));
    }
    if pads {
        // metacarpal pad and four digital pads on the sole (visible on a raised paw)
        det.push(add(Ellipsoid(p(0.0, -0.05, 0.08), v(0.52, 0.42, 0.22) * s, m), 0.06 * s));
        for (x, y) in xs.into_iter().zip(fy) {
            det.push(add(Ellipsoid(p(x * 0.95, y - 0.02, 0.1), v(0.27, 0.27, 0.16) * s, m), 0.04 * s));
        }
    }
    (body, det)
}

/// Tapered tube along a quadratic Bezier curve.
#[allow(clippy::too_many_arguments)]
fn bezier_tube_ops(p0: V3, p1: V3, p2: V3, r0: f64, r1: f64, n: usize, k: f64) -> Vec<Op> {
    let ts: Vec<f64> = crate::geom::linspace(0.0, 1.0, n).collect();
    let pts: Vec<V3> = ts.iter().map(|&t| p0 * (1.0 - t).powi(2) + p1 * (2.0 * (1.0 - t) * t) + p2 * (t * t)).collect();
    let rs: Vec<f64> = ts.iter().map(|&t| r0 + (r1 - r0) * t).collect();
    (0..n - 1).map(|i| add(Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), k)).collect()
}

/// Short, broad snarling cat head (`panther.head_ops`; local -Y forward, +X the figure's left), without its ears.
/// Returns (body ops, detail ops).
pub fn cat_head_ops(cfg: &Cfg, c: V3, r: M3, s: f64, jaw_open: f64) -> (Vec<Op>, Vec<Op>) {
    let p = |x: f64, y: f64, z: f64| c + (r * v(x, y, z)) * s;
    let e = |x: f64, y: f64, z: f64, rad: V3| Ellipsoid(p(x, y, z), rad * s, r);
    let er = |x: f64, y: f64, z: f64, rad: V3, rr: M3| Ellipsoid(p(x, y, z), rad * s, r * rr);
    let rf = |a: f64| cfg.r_feature(a);
    let (mut body, mut det) = (Vec::new(), Vec::new());
    body.push(add(e(0.0, 0.25, 0.1, v(1.45, 1.55, 1.2)), 0.0)); // rounded cranium
    body.push(add(e(0.0, 1.1, 0.55, v(0.4, 0.9, 0.45)), 0.35 * s)); // sagittal crest
    body.push(add(e(0.0, -0.75, 0.42, v(1.1, 0.75, 0.66)), 0.4 * s)); // forehead
    for sx in [-1.0, 1.0] {
        body.push(add(e(sx * 1.18, -0.45, -0.35, v(0.72, 1.0, 0.72)), 0.4 * s)); // zygomatic cheeks
        body.push(add(er(sx * 0.7, -1.3, 0.58, v(0.5, 0.36, 0.24), rot(0.0, -sx * 14.0, 0.0)), 0.2 * s)); // heavy brows
        body.push(add(e(sx * 0.46, -2.05, -0.5, v(0.5, 0.5, 0.45)), 0.25 * s)); // whisker pads
    }
    body.push(add(e(0.0, -1.55, -0.2, v(0.82, 0.9, 0.66)), 0.4 * s)); // short muzzle
    body.push(add(e(0.0, -1.85, 0.12, v(0.46, 0.75, 0.38)), 0.3 * s)); // nose bridge
    // open mouth: cut the gape, then the lower jaw swung down about its hinge
    body.push(sub(er(0.0, -1.7, -0.98, v(0.62, 1.15, 0.3), rot(jaw_open * 0.45, 0.0, 0.0)), 0.1 * s));
    let piv = v(0.0, -0.2, -0.75);
    let rj0 = rot(jaw_open, 0.0, 0.0);
    let j = |x: f64, y: f64, z: f64| c + (r * (piv + rj0 * (v(x, y, z) - piv))) * s;
    let rj = r * rj0;
    body.push(add(Ellipsoid(j(0.0, -1.2, -1.05), v(0.75, 1.1, 0.38) * s, rj), 0.3 * s)); // lower jaw
    body.push(add(Ellipsoid(j(0.0, -1.95, -1.08), v(0.45, 0.4, 0.32) * s, rj), 0.2 * s)); // chin
    body.push(add(Ellipsoid(j(0.0, -1.45, -0.86), v(0.42, 0.95, 0.16) * s, rj), 0.08 * s)); // tongue
    // ---- crisp details
    det.push(add(e(0.0, -2.45, -0.1, v(0.36, 0.22, 0.22)), 0.1 * s)); // broad nose leather
    for sx in [-1.0, 1.0] {
        det.push(sub(Sphere(p(sx * 0.15, -2.66, -0.16), 0.09 * s), 0.03 * s)); // nostrils
    }
    det.push(sub(Cone(p(0.0, -2.6, -0.3), p(0.0, -2.45, -0.62), 0.06 * s, 0.06 * s), 0.04 * s)); // philtrum
    if !cfg.fdm {
        for k in 0..3 {
            // snarl wrinkles across the nose bridge
            let k = k as f64;
            let y = -1.45 - 0.22 * k;
            det.push(sub(Cone(p(-0.42, y, 0.28 - 0.03 * k), p(0.42, y, 0.28 - 0.03 * k), 0.05 * s, 0.05 * s), 0.04 * s));
        }
    }
    for sx in [-1.0, 1.0] {
        let sl = rot(0.0, -sx * 12.0, 0.0);
        let ec = v(sx * 0.68, -1.32, 0.2);
        det.push(sub(er(ec[0], ec[1] - 0.08, ec[2], v(0.46, 0.28, 0.28), sl), 0.08 * s)); // almond socket
        det.push(add(Sphere(p(ec[0], ec[1], ec[2]), 0.32 * s), 0.03 * s)); // eyeball, forward-facing
        det.push(add(er(ec[0], ec[1] - 0.15, ec[2] + 0.25, v(0.44, 0.22, 0.12), sl), 0.06 * s)); // upper lid, lowered
        det.push(add(er(ec[0], ec[1] - 0.14, ec[2] - 0.24, v(0.38, 0.2, 0.09), sl), 0.05 * s)); // lower lid
        if !cfg.fdm {
            // slit pupil, whisker-root dots
            det.push(sub(Cone(p(ec[0], ec[1] - 0.33, ec[2] - 0.15), p(ec[0], ec[1] - 0.33, ec[2] + 0.15), 0.05 * s, 0.05 * s), 0.02 * s));
            for (dz, dy) in [(0.12, -0.15), (-0.08, -0.05), (-0.28, 0.05)] {
                for i in 0..3 {
                    let i = i as f64;
                    let q = p(sx * (0.72 + 0.1 * i), -2.2 + dy + 0.18 * i, -0.45 + dz);
                    det.push(add(Sphere(q, rf(0.07 * s)), 0.015 * s));
                }
            }
        }
        // canines: long, the upper ones overlapping the lower lip line
        det.push(add(Cone(p(sx * 0.4, -2.2, -0.75), p(sx * 0.38, -2.15, -1.55), rf(0.21 * s), cfg.tip(0.07 * s)), 0.05 * s));
        det.push(add(Cone(j(sx * 0.36, -1.95, -0.92), j(sx * 0.35, -2.0, -0.3), rf(0.19 * s), cfg.tip(0.07 * s)), 0.05 * s));
        // lips drawn back from the teeth
        det.extend(bezier_tube_ops(p(sx * 0.8, -1.0, -0.82), p(sx * 0.72, -1.7, -0.82), p(sx * 0.3, -2.35, -0.78), 0.17 * s, 0.14 * s, 6, 0.06 * s));
        det.extend(bezier_tube_ops(j(sx * 0.62, -0.95, -1.0), j(sx * 0.55, -1.6, -0.98), j(sx * 0.22, -2.1, -0.95), 0.16 * s, 0.13 * s, 6, 0.06 * s));
        for k in 0..2 {
            // premolars
            let yk = -1.4 + 0.35 * k as f64;
            det.push(add(Cone(p(sx * 0.56, yk, -0.78), p(sx * 0.56, yk, -1.08), rf(0.15 * s), cfg.tip(0.07 * s)), 0.03 * s));
        }
    }
    for k in 0..4 {
        // small incisors between the canines
        let x = -0.24 + 0.16 * k as f64;
        det.push(add(Sphere(p(x, -2.32, -0.82), rf(0.11 * s)), 0.03 * s));
        det.push(add(Sphere(j(x * 0.9, -2.05, -0.88), rf(0.1 * s)), 0.03 * s));
    }
    (body, det)
}

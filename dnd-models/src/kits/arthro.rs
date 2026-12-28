//! Jointed limbs of insects and crustaceans (`detailed/arthro.py`), and a spline body with a frame at each point
//! (`Sweep` and `spike` of `detailed/purple_worm.py`), and the claw of a crab (`detailed/giant_crab.py`).
use crate::Cfg;
use crate::geom::{M3, V3, interp, linspace, v};
use crate::kits::common::{arclen, gradient, tube_chunks};
use crate::kits::parts::HardUnion;
use crate::kits::snake::ProfileLimb;
use crate::kits::undead::spline;
use crate::sdf::{Cone, Ellipsoid, Op, Prim, Sphere, Tube, add};

/// Round limb segment from a to b with flat ends: `r` the radii at the fractions `t` of its length. The rim of one
/// segment covers the narrower base of the next.
pub struct Podomere {
    a: V3,
    b: V3,
    t: [f64; 5],
    r: [f64; 5],
}

impl Podomere {
    /// Round segment from a to b with the radii at its base, belly (half way) and end, without neck or rim.
    pub fn plain(cfg: &Cfg, a: V3, b: V3, ra: f64, rm: f64, rb: f64) -> Podomere {
        Podomere { a, b, t: [0.0, 0.12, 0.5, 0.9, 1.0], r: [ra, ra, rm, rb, rb].map(|r| r.max(cfg.pick(0.0, 0.5))) }
    }

    /// Round segment from a to b; neck and rim: its first and last radius, as fractions of the radius next to them.
    pub fn shaped(cfg: &Cfg, a: V3, b: V3, [ra, rm, rb]: [f64; 3], neck: f64, rim: f64) -> Podomere {
        let r = [ra * neck, ra, rm, rb, rb * rim].map(|r| r.max(cfg.pick(0.0, 0.5)));
        Podomere { a, b, t: [0.0, 0.12, 0.5, 0.9, 1.0], r }
    }
}

impl Prim for Podomere {
    fn bbox(&self) -> (V3, V3) {
        let m = V3::splat(self.r.iter().copied().fold(0.0, f64::max) + 0.05);
        (self.a.min(self.b) - m, self.a.max(self.b) + m)
    }
    fn at(&self, p: V3) -> f64 {
        let l = (self.b - self.a).len();
        let d = (self.b - self.a) / l;
        let q = p - self.a;
        let s = q.dot(d);
        let side = (q - d * s).len() - interp((s / l).clamp(0.0, 1.0), &self.t, &self.r);
        side.max(-s).max(s - l)
    }
}

/// Jointed limb through pts. `prof`: per segment the radii at its base, belly and end, and the belly's place. The first
/// segment is blended into the body with `k_base`, the others are one part blended with `k_rest`.
pub fn jointed(cfg: &Cfg, ops: &mut Vec<Op>, pts: &[V3], prof: &[(f64, f64, f64, f64)], k_base: f64, k_rest: f64) {
    let n = pts.len() - 1;
    let segment = |i: usize| {
        let (ra, rm, rb, tm) = prof[i];
        let (ra, rb) = if i == n - 1 { (cfg.r_haft(ra), cfg.r_haft(rb)) } else { (ra, rb) };
        let neck = if i == 0 { 1.0 } else { 0.72 };
        let r = [ra * neck, ra, rm, rb, rb * 1.06].map(|r| r.max(cfg.pick(0.0, 0.5)));
        Podomere { a: pts[i], b: pts[i + 1], t: [0.0, 0.12, tm, 0.9, 1.0], r }
    };
    let membrane = |i: usize| {
        let r = 0.8 * prof[i - 1].2.min(prof[i].0);
        Sphere(pts[i], r.max(cfg.r_haft(0.3)).max(cfg.pick(0.0, 0.55)))
    };
    ops.push(add(segment(0), k_base));
    let rest = (1..n).flat_map(|i| [Box::new(segment(i)) as Box<dyn Prim>, Box::new(membrane(i))]);
    ops.push(add(HardUnion(rest.collect()), k_rest));
}

/// Section of a flattened limb segment: `flat` scales the half axis along the segment's `up`, `square` is the exponent (2 an
/// ellipse, higher a rounded square), `keels` lengthwise ridges stand `amp` high and fade out near both ends.
#[derive(Clone, Copy)]
pub struct Shell {
    pub flat: f64,
    pub square: f64,
    pub keels: usize,
    pub amp: f64,
}

/// `Podomere` with such a section.
struct Plated {
    a: V3,
    d: V3,
    side: V3,
    up: V3,
    len: f64,
    t: [f64; 5],
    r: [f64; 5],
    shell: Shell,
}

impl Prim for Plated {
    fn bbox(&self) -> (V3, V3) {
        let b = self.a + self.d * self.len;
        let m = V3::splat(self.r.iter().copied().fold(0.0, f64::max) + self.shell.amp + 0.05);
        (self.a.min(b) - m, self.a.max(b) + m)
    }
    fn at(&self, p: V3) -> f64 {
        let Shell { flat, square, keels, amp } = self.shell;
        let q = p - self.a;
        let (s, u, w) = (q.dot(self.d), q.dot(self.side), q.dot(self.up) / flat);
        let t = (s / self.len).clamp(0.0, 1.0);
        let e = if square == 2.0 { u.hypot(w) } else { (u.abs().powf(square) + w.abs().powf(square)).powf(1.0 / square) };
        let ridge = if keels > 0 && amp > 0.0 {
            let ends = (t / 0.18).clamp(0.0, 1.0) * ((1.0 - t) / 0.18).clamp(0.0, 1.0);
            amp * (keels as f64 * u.atan2(w)).cos().max(0.0).powi(6) * ends
        } else {
            0.0
        };
        ((e - interp(t, &self.t, &self.r) - ridge) * flat.min(1.0)).max(-s).max(s - self.len)
    }
}

/// `jointed` with segments of the section `shell`; `up(i)` is the back of segment i, `membrane` the width of the joints'
/// skin against the narrower rim.
#[allow(clippy::too_many_arguments)]
pub fn jointed_plated(
    cfg: &Cfg,
    ops: &mut Vec<Op>,
    pts: &[V3],
    prof: &[[f64; 4]],
    up: impl Fn(usize) -> V3,
    shell: Shell,
    membrane: f64,
    (k_base, k_rest): (f64, f64),
) {
    let n = pts.len() - 1;
    let flat = cfg.pick(shell.flat, shell.flat.max(0.92)); // FDM: near-round sections
    let segment = |i: usize| {
        let [ra, rm, rb, tm] = prof[i];
        let (ra, rb) = if i == n - 1 { (cfg.r_haft(ra), cfg.r_haft(rb)) } else { (ra, rb) };
        let neck = if i == 0 { 1.0 } else { 0.72 };
        let r = [ra * neck, ra, rm, rb, rb * 1.06].map(|r| r.max(cfg.pick(0.0, 0.5 / flat)));
        let (a, d) = (pts[i], (pts[i + 1] - pts[i]).unit());
        let u = up(i) - d * up(i).dot(d);
        let u = if u.len() < 1e-6 { v(1.0, 0.0, 0.0) - d * d[0] } else { u }.unit();
        let len = (pts[i + 1] - a).len();
        Plated { a, d, side: u.cross(d), up: u, len, t: [0.0, 0.12, tm, 0.9, 1.0], r, shell: Shell { flat, ..shell } }
    };
    let skin = |i: usize| {
        let r = membrane * prof[i - 1][2].min(prof[i][0]) * shell.flat.min(1.0);
        Sphere(pts[i], r.max(cfg.r_haft(0.3)).max(cfg.pick(0.0, 0.55)))
    };
    ops.push(add(segment(0), k_base));
    let rest = (1..n).map(|i| Box::new(segment(i)) as Box<dyn Prim>).chain((1..n).map(|i| Box::new(skin(i)) as Box<dyn Prim>));
    ops.push(add(HardUnion(rest.collect()), k_rest));
}

/// A spline body: points, tangents, back and side directions, radii, and the length up to each point.
pub struct Sweep {
    pub p: Vec<V3>,
    pub t: Vec<V3>,
    pub d: Vec<V3>,
    pub s: Vec<V3>,
    pub r: Vec<f64>,
    pub len: Vec<f64>,
}

/// Place on a `Sweep`: point, tangent, back and side directions, radius.
pub struct Station {
    pub p: V3,
    pub t: V3,
    pub d: V3,
    pub s: V3,
    pub r: f64,
}

impl Sweep {
    /// Body through `ctrl`, with a radius and a rough back direction at each of its points.
    pub fn new(ctrl: &[V3], radii: &[f64], back: &[V3]) -> Sweep {
        Sweep::with_steps(ctrl, radii, back, 12)
    }
    /// The same with `n` steps between two points.
    pub fn with_steps(ctrl: &[V3], radii: &[f64], back: &[V3], n: usize) -> Sweep {
        let p = spline(ctrl, n);
        let k: Vec<f64> = (0..ctrl.len()).map(|i| i as f64).collect();
        let u: Vec<f64> = linspace(0.0, k[k.len() - 1], p.len()).collect();
        let t: Vec<V3> = gradient(&p).into_iter().map(V3::unit).collect();
        let hint = [0, 1, 2].map(|i| back.iter().map(|b| b[i]).collect::<Vec<_>>());
        let d: Vec<V3> = u
            .iter()
            .map(|&u| V3([0, 1, 2].map(|i| interp(u, &k, &hint[i]))))
            .zip(&t)
            .map(|(h, &t)| (h - t * h.dot(t)).unit())
            .collect();
        let s = d.iter().zip(&t).map(|(d, t)| d.cross(*t)).collect();
        Sweep { r: u.iter().map(|&u| interp(u, &k, radii)).collect(), len: arclen(&p), p, t, d, s }
    }
    pub fn length(&self) -> f64 {
        self.len[self.len.len() - 1]
    }
    /// The place at length x along the body.
    pub fn at(&self, x: f64) -> Station {
        let i = self.len.partition_point(|l| *l <= x).clamp(1, self.len.len() - 1);
        let w = ((x - self.len[i - 1]) / (self.len[i] - self.len[i - 1])).clamp(0.0, 1.0);
        let mix = |a: &[V3]| a[i - 1] + (a[i] - a[i - 1]) * w;
        Station {
            p: mix(&self.p),
            t: mix(&self.t),
            d: mix(&self.d),
            s: mix(&self.s),
            r: self.r[i - 1] + (self.r[i] - self.r[i - 1]) * w,
        }
    }
    /// Lengths at which the body's segments meet, each segment `pitch` body radii long.
    pub fn rings(&self, pitch: f64) -> Vec<f64> {
        let mut out = vec![0.0];
        let mut s = 0.0;
        while s < self.length() {
            s += (pitch * interp(s, &self.len, &self.r)).max(1.3);
            out.push(s);
        }
        out
    }
}

/// A point in body coordinates.
pub struct Skin {
    /// Distance to the center line.
    pub dist: f64,
    /// Length along the body.
    pub s: f64,
    /// Angle round the body: 0 on the spine, +-pi on the belly.
    pub a: f64,
    /// Body radius here.
    pub r: f64,
}

impl Sweep {
    /// Body coordinates of a point, from the nearest of the points every 0.1 mm along the center line.
    pub fn skin(&self) -> impl Fn(V3) -> Skin + Sync {
        let l = self.length();
        let fine: Vec<f64> = linspace(0.0, l, (l / 0.1) as usize + 2).collect();
        let at: Vec<Station> = fine.iter().map(|&s| self.at(s)).collect();
        move |q| {
            let (mut i, mut best) = (0, f64::INFINITY);
            for (j, c) in at.iter().enumerate() {
                let d = (q - c.p).dot(q - c.p);
                if d < best {
                    (i, best) = (j, d);
                }
            }
            let c = &at[i];
            let v = q - c.p;
            Skin { dist: best.sqrt(), s: (fine[i] + v.dot(c.t)).clamp(0.0, l), a: v.dot(c.s).atan2(v.dot(c.d)), r: c.r }
        }
    }
}

/// Number of the segment that holds length s, between the `rings` of a body.
pub fn segment(joints: &[f64], s: f64) -> usize {
    joints.partition_point(|&j| j <= s).saturating_sub(1).min(joints.len() - 2)
}

/// A slightly curved horn from `base` along d, bending towards `bend`.
pub fn spike(base: V3, d: V3, length: f64, r0: f64, r1: f64, bend: V3) -> Vec<Tube> {
    let d = d.unit();
    let t = [0.0, 0.35, 0.7, 1.0];
    tube_chunks(&t.map(|t| base + d * length * t + bend * length * t * t), &t.map(|t| r0 + (r1 - r0) * t), 6, true)
}

/// Finger of a claw from root along dd: one swept section, compressed across nn x dd and deep along nn, thick for most
/// of its length and then drawn to a point; `curl` mm bend the tip toward nn. Returns points on the centre line of its
/// cutting edge.
fn finger(cfg: &Cfg, ops: &mut Vec<Op>, root: V3, dd: V3, nn: V3, length: f64, r0: f64, curl: f64) -> Vec<V3> {
    let (tip, flat) = (cfg.pick(0.17, 0.5), cfg.pick(0.62, 0.9));
    let rows: Vec<_> = linspace(0.0, 1.0, 8)
        .map(|t| {
            let r = tip + (r0 - tip) * (1.0 - t).powf(0.55);
            (t, r * flat, r, curl * t.powf(2.2))
        })
        .collect();
    ops.push(add(ProfileLimb::with_min(cfg.pick(0.16, 0.5), root, root + dd * length, nn, &rows), 0.2));
    rows.iter().map(|q| root + dd * length * q.0 + nn * q.3).collect()
}

/// Crab's claw: the palm along d from the wrist, a fixed finger on the -up side and one hinged on the +up side, opened
/// by `open` degrees (`_chela` of `giant_crab.py`). The teeth go into `det`, so that they sit on the finished fingers.
/// Returns points along both fingers.
pub fn chela(
    cfg: &Cfg,
    ops: &mut Vec<Op>,
    det: &mut Vec<Op>,
    wrist: V3,
    d: V3,
    up: V3,
    palm_len: f64,
    palm_r: f64,
    finger_len: f64,
    open: f64,
) -> (Vec<V3>, Vec<V3>) {
    let d = d.unit();
    let up = (up - d * up.dot(d)).unit();
    // the palm: tall and box-like, deepest just before the fingers, its upper and lower margins keeled
    let end = wrist + d * palm_len;
    let palm = [
        (0.0, palm_r * 0.5, palm_r * 0.72, 0.0),
        (0.55, palm_r * 0.66, palm_r * 1.12, 0.0),
        (1.0, palm_r * 0.6, palm_r * 1.05, -palm_r * 0.08),
    ];
    // it closes in a cap beyond its end: stop short, so that the cap does not swallow the fingers
    ops.push(add(ProfileLimb::new(cfg, wrist - d * 0.15, end - d * palm_r * 0.5, up, &palm), 0.3));
    for sg in [-1.0, 1.0] {
        let (a, b) = (wrist + d * palm_len * 0.15 + up * sg * palm_r * 0.68, end - d * 0.2 + up * sg * palm_r * 0.95);
        ops.push(add(Cone(a, b, cfg.r_feature(0.22), cfg.r_feature(0.26)), 0.25));
    }
    let mut hinged = |root: V3, angle: f64, sign: f64, r: f64| {
        let (s, c) = angle.to_radians().sin_cos();
        let nn = up * c - d * s; // toward the hinged finger
        let pts = finger(cfg, ops, root, d * c + up * s, nn, finger_len * 1.15, r, -sign * 0.26 * finger_len); // tips hook together
        (pts[1..pts.len() - 1].to_vec(), nn)
    };
    let (fixed, n_fix) = hinged(end - up * palm_r * 0.5 - d * 0.35, -6.0, -1.0, palm_r * 0.52);
    let (dact, n_dac) = hinged(end + up * palm_r * 0.46 - d * 0.35, open, 1.0, palm_r * 0.48);
    // hinge knuckle
    let knuckle = v(palm_r * 0.45, palm_r * 0.36, palm_r * 0.4);
    ops.push(add(Ellipsoid(end + up * palm_r * 0.42 - d * 0.35, knuckle, M3([d.cross(up), up, d])), 0.2));
    // low, blunt teeth on the cutting edges, largest near the base of the finger
    let rt = cfg.pick(0.3, 0.5);
    for (pts, nn, sg) in [(&fixed, n_fix, 1.0), (&dact, n_dac, -1.0)] {
        for (i, q) in pts.windows(2).enumerate() {
            let along = (q[1] - q[0]).unit();
            let r = 0.17 + (palm_r * 0.5 - 0.17) * (1.0 - (i as f64 + 1.0) / 7.0).powf(0.55);
            let e = v(rt * 0.8, rt * if i < 2 { 1.2 } else { 0.95 }, rt * 1.1);
            det.push(add(Ellipsoid(q[0] + nn * sg * (r * 0.75), e, M3([nn.cross(along), nn, along])), 0.06));
        }
    }
    (fixed, dact)
}

//! Bat-like wings: the bony one of `detailed/bone_devil.py`, and the leathery one built as a hand of `imp.py` (`_wing`),
//! with the parts it is made of.
use crate::geom::{interp, linspace, v, M3, UP, V3};
use crate::kits::parts::{membrane, polyline, Band, Panel, Slab};
use crate::kits::undead::spline;
use crate::sdf::{add, Cone, Displace, Ellipsoid, Op, Prim, Sphere, Tube};
use crate::Cfg;
use std::f64::consts::PI;

/// Cones from point to point, the radius falling evenly from r0 to r1 but not under 0.3 mm (`_tube`).
fn tube(ops: &mut Vec<Op>, pts: &[V3], r0: f64, r1: f64, k: f64) {
    let r = |i: usize| (r0 + (r1 - r0) * i as f64 / (pts.len() - 1) as f64).max(0.3);
    ops.extend((1..pts.len()).map(|i| add(Cone(pts[i - 1], pts[i], r(i - 1), r(i)), k)));
}

/// Half-raised bony wing on side sx: arm, three finger bones and whole membranes between them.
pub fn bony_wing(cfg: &Cfg, sx: f64, root: V3, t_mem: f64) -> Vec<Op> {
    let vv = |x: f64, y: f64, z: f64| root + v(sx * x, y, z);
    let el = vv(5.0, 3.6, 5.0);
    let wr = vv(9.0, 4.4, 10.0);
    let tips = [vv(13.0, 1.6, 13.0), vv(16.0, 4.0, 7.0), vv(15.0, 6.0, 0.5), vv(10.0, 5.4, -5.5)];
    let mut ops = Vec::new();
    tube(&mut ops, &[root, el], 1.1, 0.8, 0.4);
    tube(&mut ops, &[el, wr], 0.8, 0.6, 0.2);
    ops.push(add(Sphere(el, 0.95), 0.2));
    ops.push(add(Sphere(wr, 0.8), 0.2));
    ops.push(add(Cone(wr, wr + v(sx * 0.6, -1.0, 1.4), 0.5, cfg.r_feature(0.3)), 0.1)); // thumb claw
    let mut lines = Vec::new();
    for tp in tips.into_iter().take(3) {
        let mid = (wr + tp) / 2.0 + v(0.0, 0.8, 0.4);
        let pts = linspace(0.0, 1.0, 9)
            .map(|u| wr * (1.0 - u).powi(2) + mid * (2.0 * (1.0 - u) * u) + tp * (u * u))
            .collect::<Vec<_>>();
        tube(&mut ops, &pts, 0.5, cfg.r_feature(0.34), 0.08);
        for (jj, rr) in [(3, 0.62), (6, 0.5)] {
            // knuckled finger joints
            ops.push(add(Sphere(pts[jj], rr), 0.12));
        }
        let tg = (pts[pts.len() - 1] - pts[pts.len() - 2]).unit();
        ops.push(add(
            Cone(pts[pts.len() - 1], pts[pts.len() - 1] + tg * 0.9 + v(0.0, 0.0, -0.5), cfg.r_feature(0.36), cfg.r_feature(0.3)),
            0.05,
        )); // a hooked claw at the tip
        lines.push(pts);
    }
    lines.push(vec![root + v(sx * 0.6, 1.0, -3.0), root + v(sx * 1.6, 2.2, -8.0), tips[3]]);
    let hint = v(0.0, 1.0, 0.0);
    for a in 0..3 {
        let (aa, b) = (polyline(&lines[a]), polyline(&lines[a + 1]));
        ops.extend(membrane(aa, b, Panel { t: t_mem, nu: 9, nv: 4, scallop: 0.22, sag: 0.9, hint, ..Default::default() }));
    }
    let fore = polyline(&[root, (root + wr) / 2.0 + v(0.0, -0.4, 0.6), wr]);
    let panel = Panel { t: t_mem, nu: 6, nv: 2, sag: 0.2, hint, closed: true, ..Default::default() };
    ops.extend(membrane(polyline(&[root, el, wr]), fore, panel));
    ops
}

/// The part of `d` across the unit vector `e`, as a unit vector (`_perp`).
pub fn across(d: V3, e: V3) -> V3 {
    (d - e * d.dot(e)).unit()
}

/// Columns (x, y, z) with z along `z` and y as close as possible to `hint`.
pub fn frame(z: V3, hint: V3) -> M3 {
    let z = z.unit();
    let y = across(hint, z);
    M3([y.cross(z), y, z])
}

/// `p` turned about the axis by `deg` degrees (`rot_axis`).
pub fn turned(p: V3, axis: V3, deg: f64) -> V3 {
    let (s, c) = deg.to_radians().sin_cos();
    let a = axis.unit();
    p * c + a.cross(p) * s + a * (a.dot(p) * (1.0 - c))
}

/// A swelling at c, w wide.
pub fn bump(u: f64, c: f64, w: f64) -> f64 {
    (-((u - c) / w).powi(2)).exp()
}

/// From the middle of a-b toward the joint j: the outside of the bend.
pub fn bend_out(a: V3, j: V3, b: V3) -> V3 {
    (j - (a + b) * 0.5).unit()
}

/// Limb segment from a to b with an elliptical section that follows a profile (`_Limb`).
pub struct Segment {
    a: V3,
    b: V3,
    len: f64,
    /// Across it, toward its front, along it.
    m: M3,
    at: Vec<f64>,
    /// Half width, half depth and offset toward the front.
    rows: [Vec<f64>; 3],
    pad: f64,
}

impl Segment {
    /// prof: (0..1 along the segment, half width, half depth, offset toward the front); nothing is thinner than rmin.
    pub fn new(a: V3, b: V3, front: V3, prof: &[[f64; 4]], rmin: f64) -> Segment {
        let e = (b - a).unit();
        let fr = across(front, e);
        let fine = |k: usize| -> Vec<f64> {
            spline(&prof.iter().map(|q| v(q[k], 0.0, 0.0)).collect::<Vec<_>>(), 6).iter().map(|p| p[0]).collect()
        };
        let [at, w, d, o] = [0, 1, 2, 3].map(fine);
        let mut order: Vec<usize> = (0..at.len()).collect();
        order.sort_by(|&i, &j| at[i].total_cmp(&at[j]));
        let pick = |x: &[f64], least: f64| -> Vec<f64> { order.iter().map(|&i| x[i].max(least)).collect() };
        let rows = [pick(&w, rmin), pick(&d, rmin), pick(&o, f64::NEG_INFINITY)];
        let pad = (0..at.len()).map(|i| rows[0][i].max(rows[1][i] + rows[2][i].abs())).fold(0.0, f64::max) + 0.1;
        Segment { a, b, len: (b - a).len(), m: M3([e.cross(fr), fr, e]), at: pick(&at, f64::NEG_INFINITY), rows, pad }
    }
}

impl Prim for Segment {
    fn bbox(&self) -> (V3, V3) {
        (self.a.min(self.b) - V3::splat(self.pad), self.a.max(self.b) + V3::splat(self.pad))
    }
    fn at(&self, p: V3) -> f64 {
        let q = self.m.inv(p - self.a);
        let t = (q[2] / self.len).clamp(0.0, 1.0);
        let [w, d, o] = [0, 1, 2].map(|k| interp(t, &self.at, &self.rows[k]));
        let past = q[2] - q[2].clamp(0.0, self.len); // beyond the ends the section closes in a cap
        let r = w.min(d);
        (((q[0] / w).powi(2) + ((q[1] - o) / d).powi(2) + (past / r).powi(2)).sqrt() - 1.0) * r
    }
}

/// Tapered tube along a spline through ctrl, its radius given by the part of its length, and its points (`_rtube`).
pub fn spline_tube(ctrl: &[V3], radius: impl Fn(f64) -> f64, n: usize) -> (Tube, Vec<V3>) {
    let q = spline(ctrl, n);
    let mut l = vec![0.0];
    for w in q.windows(2) {
        l.push(l[l.len() - 1] + (w[1] - w[0]).len());
    }
    let rs: Vec<f64> = l.iter().map(|x| radius(x / l[l.len() - 1])).collect();
    (Tube::new(&q, &rs, false), q)
}

/// Tapering hooked claw from p along d, curving about the axis by `curl` degrees over its length.
pub fn claw(cfg: &Cfg, p: V3, d: V3, axis: V3, r0: f64, length: f64, curl: f64) -> Op {
    let (mut pts, mut d) = (vec![p], d.unit());
    for i in (0..5).map(f64::from) {
        d = turned(d, axis, curl / 5.0 * (0.6 + 0.2 * i)).unit();
        pts.push(pts[pts.len() - 1] + d * (length / 5.0));
    }
    let tip = cfg.pick(0.13, 0.5);
    let rs: Vec<f64> = (0..6).map(|i| r0 + (tip - r0) * (f64::from(i) / 5.0).powf(2.8)).collect();
    add(Tube::new(&pts, &rs, false), 0.04)
}

/// Membrane between two edges, given as functions of 0..1 that start together, as a grid of `Slab`s t thick (`Panel` of
/// `imp.py`; `parts::membrane` cuts the free edge along another curve).
pub struct Skin<F> {
    pub a: F,
    pub b: F,
    pub t: f64,
    /// Steps along the edges and from edge to edge.
    pub n: (usize, usize),
    /// Cut of the free edge at its middle, as a part of its length.
    pub scallop: f64,
    /// Billow along the normal, on the side of `hint`.
    pub sag: f64,
    pub hint: V3,
    /// The edges also meet at u = 1.
    pub closed: bool,
}

impl<F: Fn(f64) -> V3> Skin<F> {
    fn axis(&self) -> V3 {
        let n = ((self.a)(0.6) - (self.a)(0.0)).cross((self.b)(0.6) - (self.a)(0.0));
        let n = if n.len() > 1e-9 { n.unit() } else { UP };
        if n.dot(self.hint) < 0.0 {
            -n
        } else {
            n
        }
    }
    /// Point at s along the edges and w from a to b.
    pub fn point(&self, s: f64, w: f64) -> V3 {
        let u = (1.0 - self.scallop * (PI * w).sin().max(0.0).powf(0.75)) * s;
        let full = if self.closed { (PI * u).sin() } else { (0.5 * PI * (u * 1.3).min(1.0)).sin() };
        (self.a)(u) * (1.0 - w) + (self.b)(u) * w + self.axis() * (self.sag * (PI * w).sin() * full)
    }
    /// Direction out of the membrane at a point, on the side of `hint`.
    pub fn normal(&self, s: f64, w: f64) -> V3 {
        const E: f64 = 0.02;
        let du = self.point((s + E).min(1.0), w) - self.point((s - E).max(0.0), w);
        let dw = self.point(s, (w + E).min(1.0)) - self.point(s, (w - E).max(0.0));
        let (n, axis) = (du.cross(dw), self.axis());
        if n.len() < 1e-9 {
            axis
        } else if n.dot(axis) < 0.0 {
            -n.unit()
        } else {
            n.unit()
        }
    }
    /// The free edge, thickened.
    pub fn hem(&self, cfg: &Cfg) -> Op {
        let pts: Vec<V3> = linspace(0.0, 1.0, 3 * self.n.1 + 1).map(|w| self.point(1.0, w)).collect();
        add(Tube::new(&pts, &vec![self.t * 0.5 + cfg.pick(0.08, 0.05); pts.len()], false), 0.05)
    }
    /// A raised line on one face (side: 1 toward `hint`, -1 away) along path(0..1) -> (s, w), fading out at both ends.
    pub fn ridge(&self, path: impl Fn(f64) -> (f64, f64), side: f64, rise: f64, r: f64) -> Op {
        let on = |x: f64| {
            let (s, w) = path(x);
            let off = self.t * 0.5 + rise * (PI * x).sin().max(0.0).powf(0.6) - r;
            self.point(s, w) + self.normal(s, w) * (side * off)
        };
        let pts: Vec<V3> = linspace(0.0, 1.0, 10).map(on).collect();
        add(Tube::new(&pts, &[r; 10], false), 0.06)
    }
    pub fn ops(&self, k: f64) -> Vec<Op> {
        let (n, m) = self.n;
        let q: Vec<Vec<V3>> =
            (0..=n).map(|i| (0..=m).map(|j| self.point(i as f64 / n as f64, j as f64 / m as f64)).collect()).collect();
        let mut ops = Vec::new();
        for i in 0..n {
            for j in 0..m {
                for t in [[q[i][j], q[i + 1][j], q[i + 1][j + 1]], [q[i][j], q[i + 1][j + 1], q[i][j + 1]]] {
                    if (t[1] - t[0]).cross(t[2] - t[0]).len() > 1e-4 {
                        ops.push(add(Slab(t, self.t), k));
                    }
                }
            }
        }
        ops
    }
}

/// One wing (sx: 1 left, -1 right) from the shoulder, its membrane running back to the hip. skin: relief of the upper
/// arm, at most 0.05 mm. Returns (bones, membranes).
pub fn bat_wing(
    cfg: &Cfg,
    sx: f64,
    shoulder: V3,
    hip: V3,
    skin: impl Fn(V3) -> f64 + Send + Sync + 'static,
) -> (Vec<Op>, Vec<Op>) {
    let z = |x: f64, y: f64, z: f64| shoulder + v(sx * x, y, z);
    let (elbow, wrist) = (z(2.2, 1.9, 2.3), z(4.0, 1.5, 4.7));
    // tips of the four fingers, and how they bend
    let fingers = [
        (z(5.7, -0.7, 8.2), v(sx * 0.1, 0.35, 0.25)),
        (z(7.8, 1.2, 7.2), v(sx * 0.2, 0.45, 0.1)),
        (z(8.5, 3.5, 4.6), v(sx * 0.1, 0.45, -0.1)),
        (z(6.9, 5.0, 1.1), v(0.0, 0.35, -0.25)),
    ];
    // humerus: a muscled upper arm from the shoulder, wasting to the elbow
    let front = ((elbow - shoulder).cross(v(0.0, 1.0, 0.0)) * sx + v(0.0, -0.3, 0.5)).unit();
    let arm = [[0.0, 0.72, 0.7, 0.0], [0.3, 0.6, 0.62, 0.06], [0.75, 0.42, 0.44, 0.02], [1.0, 0.46, 0.42, -0.02]];
    let mut bones = vec![add(Displace(Segment::new(shoulder, elbow, front, &arm, cfg.pick(0.4, 0.6)), skin, 0.05), 0.3)];
    // forearm: long, bowed toward the leading edge, swelling at the elbow, slim to the wrist
    let lead = v(0.0, -1.0, 0.35).unit();
    let r = |u: f64| cfg.pick(0.48, 0.62) * (1.0 - 0.25 * u) + 0.1 * bump(u, 0.0, 0.18);
    bones.push(add(spline_tube(&[elbow, (elbow + wrist) / 2.0 + lead * 0.25, wrist], r, 6).0, 0.12));
    let out = bend_out(shoulder, elbow, wrist);
    bones.push(add(Ellipsoid(elbow + out * 0.22, v(0.36, 0.36, 0.4), frame(wrist - shoulder, out)), 0.12)); // point of the elbow
    bones.push(add(Ellipsoid(wrist, v(0.55, 0.5, 0.5), frame(wrist - elbow, UP)), 0.1)); // wrist knob
                                                                                         // thumb on the leading edge, ending in a big hooked claw
    let th1 = wrist + v(sx * 0.15, -0.55, 0.42);
    let th2 = th1 + v(sx * 0.05, -0.38, 0.12);
    let rt = cfg.pick(0.34, 0.52);
    bones.push(add(Tube::new(&[wrist, th1, th2], &[rt * 1.15, rt * 1.05, rt], false), 0.06));
    bones.push(add(Sphere(th1, rt * 1.18), 0.04));
    let along = (th2 - th1).unit();
    bones.push(claw(cfg, th2, along, along.cross(v(0.0, -0.6, -0.8).unit()).unit(), rt * 0.95, 0.75, 80.0));
    // fingers: metacarpal and two phalanges, tapering, with knuckle swellings and a hooked talon at the end
    let (r0, r1) = (cfg.pick(0.47, 0.64), cfg.pick(0.36, 0.56));
    let mut digits = Vec::new();
    for (i, (tip, bend)) in fingers.into_iter().enumerate() {
        let k1 = wrist + (tip - wrist) * 0.42 + bend * 0.95;
        let k2 = wrist + (tip - wrist) * 0.74 + bend * 0.62;
        let r0 = r0 - 0.025 * i as f64;
        let radius = |u: f64| {
            let knuckles = 0.16 * bump(u, 0.43, 0.045) + 0.13 * bump(u, 0.75, 0.04);
            (r0 + (r1 - r0) * u) * (1.0 + knuckles - 0.05 * bump(u, 0.6, 0.08) - 0.05 * bump(u, 0.88, 0.05))
        };
        let (tube, q) = spline_tube(&[wrist, k1, k2, tip], radius, 5);
        bones.push(add(tube, 0.05));
        let end = (q[q.len() - 1] - q[q.len() - 3]).unit();
        let hook = across(v(0.0, 1.0, -0.3), end);
        bones.push(claw(cfg, q[q.len() - 1], end, end.cross(hook).unit(), r1 * 0.95, 0.6, 55.0));
        digits.push(polyline(&q));
    }
    let t = cfg.pick(0.72, 1.1);
    let hint = v(0.0, 1.0, 0.2);

    // before the arm, between the fingers, and from the last finger to the flank
    let bent = polyline(&[shoulder, elbow + (wrist - elbow) * 0.2, wrist]);
    let fore = Skin { a: polyline(&[shoulder, wrist]), b: bent, t, n: (6, 2), scallop: 0.0, sag: 0.2, hint, closed: true };
    let mut mem = fore.ops(0.04);
    let mut hand = Vec::new();
    for (i, d) in digits.windows(2).enumerate() {
        let scallop = 0.2 + 0.06 * i as f64;
        let p = Skin { a: d[0].clone(), b: d[1].clone(), t, n: (11, 5), scallop, sag: 0.42, hint, closed: false };
        mem.extend(p.ops(0.04));
        mem.push(p.hem(cfg));
        hand.push(p);
    }
    let mut arm = vec![shoulder, elbow, wrist];
    arm.extend(linspace(0.1, 1.0, 6).map(|u| digits[3](u)));
    let flank = polyline(&[shoulder, z(0.5, 0.9, -2.2), hip]);
    let rear = Skin { a: polyline(&arm), b: flank, t, n: (14, 6), scallop: 0.18, sag: 0.55, hint, closed: false };
    mem.extend(rear.ops(0.04));
    mem.push(rear.hem(cfg));
    // tension ridges radiating from the wrist, on alternating faces
    if !cfg.fdm {
        for p in &hand {
            for (w, side) in [(0.35, 1.0), (0.68, -1.0)] {
                mem.push(p.ridge(|x| (0.1 + 0.62 * x, w + 0.05 * x), side, 0.12, 0.19));
            }
        }
        for w in [0.3, 0.6] {
            mem.push(rear.ridge(|x| (0.25 + 0.5 * x, w), 1.0, 0.12, 0.19));
        }
    }
    (bones, mem)
}

/// Feathered wing raised high from the shoulder sh on side sx: arm bones, staggered primaries and secondaries with their
/// shafts, two rows of coverts on both faces, tertials (`feather_wing_ops` of `detailed/griffon.py`).
pub fn feather_wing(cfg: &Cfg, sx: f64, sh: V3) -> Vec<Op> {
    // a feature built at the 25 mm scale and printed at x1.9
    let thin = |r: f64| r.max(cfg.pick(0.16, 0.27));
    let z = |x: f64, y: f64, z: f64| sh + v(sx * x, y, z);
    let (el, wr, hd) = (z(2.5, 1.5, 2.2), z(4.7, 0.9, 4.6), z(6.1, 0.1, 7.0));
    let span = (hd - wr).unit();
    let nrm = span.cross(v(0.0, 1.0, -0.6)).unit() * sx;
    let back = nrm.cross(span).unit() * sx;
    let back = if back[1] < 0.0 { -back } else { back };
    let mut ops = vec![add(Cone(sh, el, 0.62, 0.48), 0.3), add(Cone(el, wr, 0.48, 0.38), 0.2), add(Cone(wr, hd, 0.38, 0.28), 0.15)];
    let hh = cfg.pick(0.17, 0.27);
    let vane = |c: V3, d: V3, l: f64, w: f64, hh: f64, k: f64| add(Band::new(c, nrm, l, w, hh, Some(d)), k);
    let feather = |ops: &mut Vec<Op>, root: V3, d: V3, l: f64, w: f64, off: f64| {
        ops.push(vane(root + d * l * 0.5 + nrm * off, d, l * 0.5, w, hh, 0.03));
        for sg in [-1.0, 1.0] {
            // the shaft, standing on both faces
            let (a, b) = (root + d * 0.15 + nrm * (off + sg * hh * 0.8), root + d * l * 0.9 + nrm * (off + sg * hh * 0.6));
            ops.push(add(Cone(a, b, thin(0.11), thin(0.08)), 0.02));
        }
    };
    // primaries, staggered so each vane steps over the next
    for i in (0..9).map(f64::from) {
        let t = i / 8.0;
        let root = hd + (wr - hd) * t * 0.9;
        let ph = (6.0 + 74.0 * t).to_radians();
        let d = (span * ph.cos() + back * ph.sin()).unit();
        let l = (4.3 - 1.1 * t) * if i % 2.0 == 0.0 { 0.94 } else { 1.0 };
        feather(&mut ops, root, d, l, 0.48, 0.09 * i);
        if i < 5.0 {
            // the tip of the outer ones narrows to a separate finger
            ops.push(vane(root + d * (l + 0.5) + nrm * 0.09 * i, d, 0.65, 0.3, hh, 0.03));
        }
    }
    // secondaries along the forearm
    for i in (0..7).map(f64::from) {
        let t = i / 6.0;
        feather(&mut ops, wr + (el - wr) * t, (back - span * 0.15).unit(), 3.2 - 0.4 * t, 0.55, -0.09 * i);
    }
    // greater and lesser covert rows, both faces
    for (row, l, n, w) in [(0.0, 1.7, 9, 0.5), (1.0, 1.0, 8, 0.42)] {
        for t in linspace(0.0, 1.0, n) {
            let root = hd + (el - hd) * t + back * (0.15 + 0.35 * row);
            let d = (back - span * 0.1).unit();
            for sg in [-1.0, 1.0] {
                ops.push(vane(root + d * l * 0.5 + nrm * sg * (hh * (2.0 + 1.6 * row)), d, l * 0.5, w, hh, 0.04));
            }
        }
    }
    // tertials by the body
    for i in (0..3).map(f64::from) {
        let d = (back - UP * 0.3).unit();
        ops.push(vane(el + (sh - el) * (i / 3.0) + d * 1.2, d, 1.3, 0.55, hh, 0.05));
    }
    // marginal coverts over the arm
    for (a, b) in [(sh, el), (el, wr), (wr, hd)] {
        ops.push(vane((a + b) / 2.0 + back * 0.45, (b - a).unit(), (b - a).len() * 0.6, 0.75, hh + 0.12, 0.3));
    }
    ops
}

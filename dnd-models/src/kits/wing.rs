//! Leathery bat wing built as a hand (`_wing` of `detailed/imp.py`), with the parts it is made of.
use super::membrane::{Edge, Panel};
use super::undead::spline;
use crate::geom::{interp, linspace, v, M3, UP, V3};
use crate::sdf::{add, Displace, Ellipsoid, Op, Prim, Sphere, Tube};
use crate::Cfg;

/// The part of `d` across the unit vector `e`, as a unit vector (`_perp`).
pub fn across(d: V3, e: V3) -> V3 {
    (d - e * d.dot(e)).unit()
}

/// Columns (x, y, z) with z along `z` and y as close as possible to `hint`.
fn frame(z: V3, hint: V3) -> M3 {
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

fn bump(u: f64, c: f64, w: f64) -> f64 {
    (-((u - c) / w).powi(2)).exp()
}

/// From the middle of a-b toward the joint j: the outside of the bend.
fn bend_out(a: V3, j: V3, b: V3) -> V3 {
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
        digits.push(Edge::new(&q));
    }
    let t = cfg.pick(0.72, 1.1);
    let panel = |a: Edge, b: Edge, n: (usize, usize), scallop: f64, sag: f64| Panel {
        a,
        b,
        t,
        n,
        scallop: (scallop, 0.75),
        sag,
        hint: v(0.0, 1.0, 0.2),
        closed: false,
    };
    // before the arm, between the fingers, and from the last finger to the flank
    let bent = Edge::new(&[shoulder, elbow + (wrist - elbow) * 0.2, wrist]);
    let fore = Panel { closed: true, ..panel(Edge::new(&[shoulder, wrist]), bent, (6, 2), 0.0, 0.2) };
    let mut mem = fore.ops(0.04);
    let mut hand = Vec::new();
    for (i, d) in digits.windows(2).enumerate() {
        let p = panel(d[0].clone(), d[1].clone(), (11, 5), 0.2 + 0.06 * i as f64, 0.42);
        mem.extend(p.ops(0.04));
        mem.push(p.hem(cfg));
        hand.push(p);
    }
    let mut arm = vec![shoulder, elbow, wrist];
    arm.extend(linspace(0.1, 1.0, 6).map(|u| digits[3].p(u)));
    let flank = Edge::new(&[shoulder, z(0.5, 0.9, -2.2), hip]);
    let rear = panel(Edge::new(&arm), flank, (14, 6), 0.18, 0.55);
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

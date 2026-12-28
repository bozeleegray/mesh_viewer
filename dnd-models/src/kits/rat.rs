//! Parts of the rats (giant rat, wererat): head, ears, long hind feet and the scaly tail.
use crate::geom::{basis, modulo, rot, v, M3, UP, V3};
use crate::kits::parts;
use crate::kits::fur::Head;
use crate::sdf::{add, rod, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Sphere};
use crate::Cfg;
use std::f64::consts::PI;

/// Plantigrade hind foot: long sole from the heel forward along f, five toes (inner one short,
/// middle three longest), claws. Returns (body ops, detail ops).
pub fn foot_ops(cfg: &Cfg, heel: V3, f: V3, length: f64, width: f64) -> (Vec<Op>, Vec<Op>) {
    let m = parts::paw_frame(f, UP);
    let p = |q: V3| heel + m * q;
    let (mut body, mut det) = (Vec::new(), Vec::new());
    body.push(add(Cone(p(v(0.0, 0.25, 0.42)), p(v(0.0, length * 0.72, 0.3)), 0.42, width * 0.42), 0.2)); // sole
    body.push(add(Ellipsoid(p(v(0.0, length * 0.7, 0.28)), v(width * 0.5, length * 0.22, 0.28), m), 0.15)); // ball
    let toes = [(-0.44_f64, -30.0_f64, 0.55), (-0.22, -12.0, 0.95), (0.0, 0.0, 1.05), (0.22, 12.0, 0.95), (0.44, 30.0, 0.75)];
    for (x, a, ln) in toes {
        let b = p(v(x * width, length * 0.78 - 0.25 * x.abs(), 0.25));
        let d = m * v(a.to_radians().sin(), a.to_radians().cos(), -0.2).unit();
        let k1 = b + d * ln * 0.5 + v(0.0, 0.0, 0.05);
        let tip = b + d * ln;
        body.push(add(Cone(b, k1, cfg.r_feature(0.2), cfg.r_feature(0.18)), 0.08));
        body.push(add(Cone(k1, tip, cfg.r_feature(0.18), cfg.r_feature(0.16)), 0.05));
        det.push(add(Cone(tip + d * 0.02, tip + d * 0.34 + v(0.0, 0.0, -0.2), cfg.r_feature(0.13), cfg.tip(0.05)), 0.03));
    }
    (body, det)
}

/// Parallel-transported normals along a polyline (one per segment).
pub fn transport_frames(pts: &[V3]) -> Vec<V3> {
    let t = (0..(pts.len() - 1)).map(|i| (pts[i + 1] - pts[i]).unit()).collect::<Vec<_>>();
    let mut nn = vec![(if t[0][2].abs() < 0.9 { t[0].cross(UP) } else { t[0].cross(v(1.0, 0.0, 0.0)) }).unit()];
    for i in 1..t.len() {
        let n = nn[nn.len() - 1] - t[i] * nn[nn.len() - 1].dot(t[i]);
        nn.push(n.unit());
    }
    nn
}

/// Tapered tube along a polyline with shallow rings of scales `pitch` apart along its length, `amp` deep and overlapping
/// toward the tip; `tiles` seams (0 for none) split each ring into staggered scales. `s0`: length up to the first point.
struct ScaledTail {
    pts: Vec<V3>,
    radii: Vec<f64>,
    normals: Vec<V3>,
    s0: f64,
    pitch: f64,
    amp: f64,
    tiles: f64,
}

impl Prim for ScaledTail {
    fn bbox(&self) -> (V3, V3) {
        let m = V3::splat(self.radii.iter().copied().fold(0.0, f64::max) + 0.2);
        let lo = self.pts.iter().copied().reduce(V3::min).unwrap();
        let hi = self.pts.iter().copied().reduce(V3::max).unwrap();
        (lo - m, hi + m)
    }
    fn at(&self, p: V3) -> f64 {
        let (mut best, mut start) = (1e3_f64, self.s0);
        for i in 0..self.pts.len() - 1 {
            let (a, ba) = (self.pts[i], self.pts[i + 1] - self.pts[i]);
            let t = ((p - a).dot(ba) / (ba.dot(ba) + 1e-12)).clamp(0.0, 1.0);
            let q = p - a - ba * t;
            let r = self.radii[i] + (self.radii[i + 1] - self.radii[i]) * t;
            let s = start + ba.len() * t;
            start += ba.len();
            let fs = s / self.pitch;
            // each ring of scales overlaps the next: a step at its edge, easing back up
            let mut groove = (1.0 - (fs - fs.floor()) / 0.35).clamp(0.0, 1.0).powi(2);
            if self.tiles > 0.0 {
                let n = self.normals[i];
                let th = q.dot(ba.unit().cross(n)).atan2(q.dot(n));
                let fa = th / (2.0 * PI) * self.tiles + 0.5 * modulo(fs.floor(), 2.0);
                let seam = (1.0 - (fa - fa.round()).abs() / 0.1).clamp(0.0, 1.0).powi(2);
                groove = groove.max(0.4 * seam);
            }
            let fade = ((s - 1.2) / 1.5).clamp(0.0, 1.0); // smooth where the tail leaves the furred rump
            best = best.min(q.len() - r + self.amp * groove * fade);
        }
        best
    }
}

/// Naked scaly tail along a curve of points. `radius` gives its radius at a fraction of its length, 0 at the root.
pub fn tail_ops(pts: &[V3], radius: impl Fn(f64) -> f64, pitch: f64, amp: f64, tiles: usize) -> Vec<Op> {
    let mut s = vec![0.0];
    for w in pts.windows(2) {
        s.push(s[s.len() - 1] + (w[1] - w[0]).len());
    }
    let radii: Vec<f64> = s.iter().map(|x| radius(x / s[s.len() - 1])).collect();
    let normals = transport_frames(pts);
    // short pieces keep the box of each primitive small
    let piece = |i: usize| {
        let j = pts.len().min(i + 9);
        let (pts, radii, normals) = (pts[i..j].to_vec(), radii[i..j].to_vec(), normals[i..j - 1].to_vec());
        add(ScaledTail { pts, radii, normals, s0: s[i], pitch, amp, tiles: tiles as f64 }, 0.0)
    };
    (0..pts.len() - 1).step_by(8).map(piece).collect()
}

/// Half of a thin ellipsoidal shell, open toward `m`'s third column: half axes of its outline, depth of the cup, wall
/// thickness at the bottom and at the edge.
fn cup_ear(c: V3, m: M3, half: (f64, f64), depth: f64, t: f64, lip: f64) -> impl Prim {
    let outer = Ellipsoid(c, v(half.0, half.1, depth + t), m);
    let inner = Ellipsoid(c, v(half.0 - lip, half.1 - lip, depth), m);
    let e = V3::splat(half.0.max(half.1) + depth + t + 0.1);
    Func(move |p| outer.at(p).max(-inner.at(p)).max((p - c).dot(m.0[2])), c - e, c + e)
}

/// World point of a point of the head; the muzzle is drawn in a little.
fn on_head(c: V3, r: M3, s: f64, q: V3) -> V3 {
    let y = if q[1] < -1.5 { -1.5 + (q[1] + 1.5) * 0.88 } else { q[1] };
    c + r * v(q[0], y, q[2]) * s
}

/// Smaller rounded ears on the back of the skull, carried up, out and a little back, cups facing
/// forward-out; an ear-canal hollow at the base of the concha. Applied after the fur pass.
pub fn ear_ops(cfg: &Cfg, c: V3, r: M3, s: f64) -> Vec<Op> {
    // thin, nearly naked shells with a plain edge: the rolled tube rim read as a ring doughnut
    let t = cfg.pick(0.6, 1.0);
    let lip = cfg.pick(0.62, 1.0);
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        let root = on_head(c, r, s, v(sx * 1.05, 0.8, 0.6));
        let up = r * v(sx * 0.85, 0.75, 0.75).unit();
        let opening = r * v(sx * 0.9, -0.7, 0.25).unit();
        let c = root + up * 0.72 + opening * 0.2;
        let y = up.perp(opening);
        let m = M3([opening.cross(y), y, opening]);
        // ear root, behind the cup
        ops.push(add(Ellipsoid(root.lerp(c, 0.2) - opening * 0.25, v(0.45, 0.35, 0.45), basis(up, opening)), 0.25));
        ops.push(add(cup_ear(c, m, (0.98, 1.15), 0.34, t, lip), 0.15));
        ops.push(sub(Sphere(c - up * 0.5 - opening * 0.12, 0.24), 0.1)); // ear canal at the base of the concha
    }
    ops
}

/// Rat head. c: cranium centre, R: local-to-world rotation (local -Y forward).
/// Returns (body ops, detail ops, info).
pub fn head_ops(cfg: &Cfg, c: V3, r: M3, s: f64) -> (Vec<Op>, Vec<Op>, Head) {
    let p = |q: V3| on_head(c, r, s, q);
    let e = |q: V3, rad: V3, rr: M3| Ellipsoid(p(q), rad * s, r * rr);
    let (mut body, mut det) = (Vec::new(), Vec::new());
    body.push(add(e(v(0.0, 0.35, 0.05), v(1.5, 1.85, 1.3), M3::ID), 0.0)); // cranium
    for sx in [-1.0, 1.0] {
        body.push(add(e(v(sx * 0.85, -0.85, -0.35), v(0.8, 1.2, 0.85), M3::ID), 0.5));
        // cheeks / zygomatic arch
    }
    // muzzle: a long wedge tapering to the nose, flat-topped profile
    for (q, rad) in [(v(0.0, -1.9, -0.2), v(1.05, 1.45, 0.95)), (v(0.0, -3.0, -0.3), v(0.78, 1.15, 0.72)), (v(0.0, -3.85, -0.36), v(0.56, 0.7, 0.54))]
    {
        body.push(add(e(q, rad, M3::ID), 0.45));
    }
    for sx in [-1.0, 1.0] {
        body.push(add(e(v(sx * 0.46, -3.55, -0.6), v(0.52, 0.75, 0.5), M3::ID), 0.25));
        // puffy whisker pads
    }
    // snarl: lower jaw dropped 9 degrees about the hinge, mouth gap under the lifted lip
    let hinge = v(0.0, -0.8, -0.9);
    let rj = rot(9.0, 0.0, 0.0);
    let jt = |q: V3| p(hinge + rj * (q - hinge));
    body.push(sub(Ellipsoid(p(v(0.0, -3.4, -1.12)), v(0.42, 0.95, 0.2) * s, r * rot(7.0, 0.0, 0.0)), 0.08));
    for (q, rad) in [(v(0.0, -2.2, -1.0), v(0.62, 1.25, 0.4)), (v(0.0, -3.1, -1.05), v(0.4, 0.55, 0.28))] {
        body.push(add(Ellipsoid(jt(q), rad * s, r * rj), 0.3));
    }
    // crisp details
    det.push(add(e(v(0.0, -4.47, -0.36), v(0.3, 0.2, 0.25), M3::ID), 0.14)); // rhinarium
    for sx in [-1.0, 1.0] {
        // nostrils
        det.push(sub(Ellipsoid(p(v(sx * 0.15, -4.8, -0.36)), v(0.06, 0.07, 0.11) * s, r * rot(0.0, sx * 35.0, 0.0)), 0.03));
    }
    // split upper lip
    det.push(sub(rod(p(v(0.0, -4.72, -0.55)), p(v(0.0, -4.28, -1.02)), 0.055), 0.04));
    // incisors: upper pair a single chisel under the split lip (split by a groove on resin), lower pair
    // longer, from the dropped jaw tip, behind it
    let wi = cfg.pick(0.3, 0.5);
    let di = cfg.pick(0.26, 0.5);
    det.push(add(Cuboid(p(v(0.0, -4.12, -1.02)), v(wi, di, 0.34) * s, 0.08, r * rot(-12.0, 0.0, 0.0)), 0.05));
    det.push(add(Cuboid(jt(v(0.0, -3.62, -1.22)), v(wi * 0.9, di * 0.9, 0.38) * s, 0.08, r * rj * rot(22.0, 0.0, 0.0)), 0.05));
    // the cleft between the two teeth of each pair
    if !cfg.fdm {
        det.push(sub(rod(p(v(0.0, -4.45, -0.95)), p(v(0.0, -4.5, -1.45)), 0.035), 0.01));
        det.push(sub(rod(jt(v(0.0, -3.95, -1.0)), jt(v(0.0, -3.9, -1.5)), 0.035), 0.01));
    }
    let eyes = [-1.0, 1.0].into_iter().map(|sx| (p(v(sx * 0.72, -1.25, 0.32)), r * v(sx * 0.9, -0.45, 0.45).unit())).collect();

    let muzzle = (p(v(0.0, -2.2, -0.3)), p(v(0.0, -4.2, -0.6)));
    let jaw = (jt(v(0.0, -2.3, -1.2)), jt(v(0.0, -3.4, -1.25)));
    let (nose, brow, skull) = (p(v(0.0, -4.5, -0.4)), p(v(0.0, -1.1, 0.3)), p(v(0.0, 0.4, 0.3)));
    (body, det, Head { s, eyes, grooves: Vec::new(), muzzle, jaw, nose, brow, skull })
}

/// Eyes and whisker follicles, placed on the furred surface.
pub fn head_surface_details(cfg: &Cfg, f: &mut Field, head: &Head, c: V3, r: M3) {
    for (o, d) in head.eyes.iter().copied() {
        let Some(p) = f.surface_point(o, d, 40.0) else {
            continue;
        };
        let n = d.unit();
        let re = basis(n, UP);
        f.sub(Ellipsoid(p + n * 0.05, v(0.44, 0.34, 0.28), re), 0.1); // shallow socket
        f.add(Ellipsoid(p - n * 0.2, v(0.33, 0.27, 0.3), re), 0.03); // small dark eye, set in it
    }
    for sx in [-1.0, 1.0] {
        let o = on_head(c, r, head.s, v(sx * 0.3, -3.5, -0.6));
        // whisker roots: staggered rows of follicle dimples on each pad (5, 4, 3 from upper to lower)
        let rows: &[usize] = if cfg.fdm { &[3, 2] } else { &[5, 4, 3] };
        let mut roots = Vec::new();
        for (row, cols) in rows.iter().copied().enumerate() {
            let vv = -0.3 + 0.55 * (row as f64) / (rows.len() as f64 - 1.0);
            for col in 0..cols {
                let u = -0.6 + 1.05 * (col as f64 + 0.5 * (row % 2) as f64) / (rows[0] as f64 - 1.0);
                let dd = r * v(sx * 1.0, u, -vv).unit();
                if let Some(p) = f.surface_point(o, dd, 40.0) {
                    roots.push(p);
                }
            }
        }
        for p in roots.iter().copied() {
            f.sub(Sphere(p, cfg.pick(0.09, 0.18)), 0.02);
        }
    }
}

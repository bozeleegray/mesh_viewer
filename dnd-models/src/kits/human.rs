//! Parts of the human figures: the solid garment `Swept` (`detailed/ferryman.py`), `grad` (`detailed/biped.py`), the
//! gripping hand and the head (`detailed/bandit_kit.py`) and the bare foot (`detailed/folk.py`).
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::Union;
use crate::kits::place::{frame, Local};
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Field, Op, Prim, Sphere};
use crate::Cfg;

pub type Profile = Box<dyn Fn(f64) -> f64 + Send + Sync>;
pub type Folds = Box<dyn Fn(f64, f64) -> f64 + Send + Sync>;

/// Top of a base of up to 30 mm, the zero of a garment's heights.
fn top() -> f64 {
    base_dims(25.0).1
}

/// Monotone cubic through (x, y), as `scipy.interpolate.PchipInterpolator`.
#[derive(Clone)]
pub struct Pchip {
    x: Vec<f64>,
    y: Vec<f64>,
    d: Vec<f64>,
}

impl Pchip {
    /// From its points [x, y].
    pub fn points(p: &[[f64; 2]]) -> Pchip {
        Pchip::new(p.iter().map(|q| q[0]).collect(), p.iter().map(|q| q[1]).collect())
    }
    pub fn new(x: Vec<f64>, y: Vec<f64>) -> Pchip {
        let n = x.len();
        let h: Vec<f64> = x.windows(2).map(|w| w[1] - w[0]).collect();
        let m: Vec<f64> = (0..n - 1).map(|k| (y[k + 1] - y[k]) / h[k]).collect();
        let sign = |a: f64| if a == 0.0 { 0.0 } else { a.signum() };
        let edge = |h0: f64, h1: f64, m0: f64, m1: f64| {
            let d = ((2.0 * h0 + h1) * m0 - h0 * m1) / (h0 + h1);
            if sign(d) != sign(m0) {
                0.0
            } else if sign(m0) != sign(m1) && d.abs() > 3.0 * m0.abs() {
                3.0 * m0
            } else {
                d
            }
        };
        let mut d = vec![0.0; n];
        if n == 2 {
            d = vec![m[0]; 2];
        } else {
            for k in 1..n - 1 {
                let (a, b) = (m[k - 1], m[k]);
                if !(sign(a) != sign(b) || a == 0.0 || b == 0.0) {
                    let (w1, w2) = (2.0 * h[k] + h[k - 1], h[k] + 2.0 * h[k - 1]);
                    d[k] = 1.0 / ((w1 / a + w2 / b) / (w1 + w2));
                }
            }
            d[0] = edge(h[0], h[1], m[0], m[1]);
            d[n - 1] = edge(h[n - 2], h[n - 3], m[n - 2], m[n - 3]);
        }
        Pchip { x, y, d }
    }

    /// Value at z within the range of x.
    pub fn at(&self, z: f64) -> f64 {
        let i = self.x[1..self.x.len() - 1].iter().take_while(|&&a| a <= z).count();
        let h = self.x[i + 1] - self.x[i];
        let slope = (self.y[i + 1] - self.y[i]) / h;
        let t = (self.d[i] + self.d[i + 1] - 2.0 * slope) / h;
        let s = z - self.x[i];
        self.y[i] + self.d[i] * s + ((slope - self.d[i]) / h - t) * (s * s) + t / h * (s * s * s)
    }

    /// Derivative at z.
    pub fn slope(&self, z: f64) -> f64 {
        let i = self.x[1..self.x.len() - 1].iter().take_while(|&&a| a <= z).count();
        let h = self.x[i + 1] - self.x[i];
        let slope = (self.y[i + 1] - self.y[i]) / h;
        let t = (self.d[i] + self.d[i + 1] - 2.0 * slope) / h;
        let s = z - self.x[i];
        self.d[i] + 2.0 * ((slope - self.d[i]) / h - t) * s + 3.0 * t / h * (s * s)
    }
}

/// Solid garment. rows: (z, half width x, half depth y, center x, center y) above the base top; hem(th) is the height of
/// its lower edge, th = 0 in front and growing toward the wearer's left; folds(th, z) is added to the radius; slit(z) is
/// the half angle of an opening in front, where the garment sinks by `sink`; hollow leaves the underside open this deep.
pub struct Swept {
    f: [Pchip; 4],
    z: (f64, f64),
    hem: Profile,
    folds: Folds,
    slit: Option<Profile>,
    sink: f64,
    hollow: f64,
    wall: f64,
    mean: f64,
    lo: V3,
    hi: V3,
}

impl Swept {
    pub fn new(rows: &[[f64; 5]], hem: Profile, folds: Folds, slit: Option<Profile>, sink: f64, hollow: f64, wall: f64) -> Swept {
        let col = |i: usize| rows.iter().map(|r| r[i]).collect::<Vec<f64>>();
        let max = |i: usize| col(i).into_iter().fold(f64::NEG_INFINITY, f64::max);
        let min = |i: usize| col(i).into_iter().fold(f64::INFINITY, f64::min);
        let pi = std::f64::consts::PI;
        let mean = linspace(-pi, pi, 90).map(&hem).sum::<f64>() / 90.0;
        let (mx, my) = (max(1) + 1.6, max(2) + 1.6);
        let z = (rows[0][0], rows[rows.len() - 1][0]);
        Swept {
            f: std::array::from_fn(|i| Pchip::new(col(0), col(i + 1))),
            z,
            hem,
            folds,
            slit,
            sink,
            hollow,
            wall,
            mean,
            lo: v(min(3) - mx, min(4) - my, top() + (z.0 - 1.5)),
            hi: v(max(3) + mx, max(4) + my, top() + (z.1 + 0.4)),
        }
    }

    pub fn axis(&self, z: f64) -> V3 {
        v(self.f[2].at(z), self.f[3].at(z), top() + z)
    }

    /// Point of the surface of field f at height z, deg from the front toward the wearer's left, and its normal.
    pub fn on(&self, f: &Field, deg: f64, z: f64, t_max: f64) -> (Option<V3>, V3) {
        let a = deg.to_radians();
        let q = f.surface_point(self.axis(z), v(a.sin(), -a.cos(), 0.0), t_max);
        (q, q.map_or(v(0.0, -1.0, 0.0), |q| grad(f, q)))
    }

    /// The same where there must be a surface.
    pub fn touch(&self, f: &Field, deg: f64, z: f64, t_max: f64) -> crate::Result<(V3, V3)> {
        let (q, n) = self.on(f, deg, z, t_max);
        Ok((q.ok_or("no surface here")?, n))
    }
}

impl Prim for Swept {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let z0 = p[2] - top();
        let z = z0.clamp(self.z.0, self.z.1);
        let [rx, ry, cx, cy] = std::array::from_fn(|i| self.f[i].at(z));
        let (x, y) = (p[0] - cx, p[1] - cy);
        let (th, r) = (x.atan2(-y), x.hypot(y));
        let mut rc = 1.0 / ((th.sin() / rx).powi(2) + (th.cos() / ry).powi(2)).sqrt();
        let near = ((r - 0.8) / 0.6).clamp(0.0, 1.0);
        rc += near * (self.folds)(th, z);
        if let Some(slit) = &self.slit {
            let e = ((slit(z) - th.abs()) / 0.38).clamp(0.0, 1.0);
            rc -= near * self.sink * e * e * (3.0 - 2.0 * e);
        }
        // level inside, ragged along the rim
        let mut hem = self.mean + ((self.hem)(th) - self.mean) * ((r - rc + 1.9) / 1.0).clamp(0.0, 1.0);
        if self.hollow != 0.0 {
            hem += self.hollow * ((rc - self.wall - r) / 0.7).clamp(0.0, 1.0);
        }
        smax(0.8 * (r - rc), (0.65 * (hem - z0)).max(z0 - self.z.1), 0.2)
    }
}

/// Outward normal of field f at p (central differences).
pub fn grad(f: &Field, p: V3) -> V3 {
    let g = V3(std::array::from_fn(|k| {
        let o = M3::ID.0[k] * f.h;
        f64::from(f.sample(p + o) as f32 - f.sample(p - o) as f32)
    }));
    if g.len() > 1e-9 { g.unit() } else { v(0.0, -1.0, 0.0) }
}

/// A fold laid on the surface: rays from inner centers along dirs give the points; a groove (`cut`) or ridge tapering from
/// r0 to r1 runs through them, its axis `out` + 0.6 r above the skin, so it is wide and shallow (`cultist.fold_path`).
#[allow(clippy::too_many_arguments)]
pub fn fold_path(f: &mut Field, rays: &[(V3, V3)], r0: f64, r1: f64, k: f64, cut: bool, out: f64, t_max: f64, gap: f64) {
    let pts: Vec<V3> = rays.iter().filter_map(|(c, d)| f.surface_point(*c, *d, t_max)).collect();
    let r = |i: usize| r0 + (r1 - r0) * i as f64 / (pts.len() - 1).max(1) as f64;
    let mut cones: Vec<Box<dyn Prim>> = Vec::new();
    for (i, w) in pts.windows(2).enumerate().filter(|(_, w)| (w[1] - w[0]).len() < gap) {
        let up = |p: V3, r: f64| p + grad(f, p) * (out + 0.6 * r);
        cones.push(Box::new(Cone(up(w[0], r(i)), up(w[1], r(i + 1)), r(i), r(i + 1))));
    }
    if !cones.is_empty() {
        let line = Union(cones, 0.0); // one part: no beads where the segments meet
        f.apply_op(&if cut { sub(line, k) } else { add(line, k) });
    }
}

/// Human hand gripping a haft of radius rh at c: back of the hand toward `out`, three-segment fingers wrapped round the
/// haft (four on resin, three thicker ones on FDM) with knuckles, joints and nails, the thumb over the index finger at
/// the `thumb_end` (+1 / -1 along axis) end.
#[allow(clippy::too_many_arguments)]
pub fn grip_ops(cfg: &Cfg, c: V3, axis: V3, out: V3, rh: f64, s: f64, thumb_end: f64, a1: f64, nails: bool) -> Vec<Op> {
    let m = frame(axis, out);
    let [u, vv, w] = m.0;
    let nf: usize = if cfg.fdm { 3 } else { 4 };
    let rf = cfg.pick(0.27, 0.5) * s.max(0.9);
    let sp = cfg.pick(0.52, 0.92) * s;
    let n = nf as f64;
    let mut ops = vec![
        add(Ellipsoid(c + vv * (rh + 0.42 * s), v(0.72, 0.42, n * sp * 0.55 + 0.15) * s, m), 0.25 * s), // back of the hand
        add(Ellipsoid(c + vv * (rh + 0.2 * s) - w * thumb_end * 0.1 * s + u * 0.35 * s, v(0.55, 0.5, 0.85) * s, m), 0.25 * s), // heel of the palm
    ];
    let rr = rh + rf * 0.92;
    let ring = |z: f64, a: f64, r: f64| c + w * z + (vv * a.cos() + u * a.sin()) * r;
    for kf in 0..nf {
        let kf = kf as f64;
        let z = (kf - (n - 1.0) / 2.0) * sp;
        let ln = 1.0 - 0.08 * (kf - (n - 1.0) / 2.0 + 0.5 * thumb_end).abs(); // outer fingers a touch shorter
        let [a0, j1, j2, ae] = [-35.0, 55.0, 140.0, a1 * ln].map(f64::to_radians);
        ops.push(add(Sphere(ring(z, a0, rr + 0.1 * s), rf * 1.18), 0.08 * s)); // knuckle
        for (p, q) in [(a0, j1), (j1, j2), (j2, ae)] {
            ops.push(add(Cone(ring(z, p, rr), ring(z, q, rr), rf, rf), 0.05 * s));
        }
        for q in [j1, j2] {
            ops.push(add(Sphere(ring(z, q, rr + 0.03 * s), rf * 1.08), 0.04 * s)); // finger joints
        }
        if nails && !cfg.fdm {
            ops.push(add(Sphere(ring(z, ae, rr + rf * 0.6), 0.12 * s), 0.04));
        }
        if !cfg.fdm {
            // extensor tendon over the back of the hand
            ops.push(add(Cone(c + vv * (rh + 0.75 * s) - w * thumb_end * 0.6 * s + w * z * 0.4, ring(z, a0, rr + 0.22 * s), 0.08 * s, 0.08 * s), 0.06));
        }
    }
    let zt = thumb_end * ((n - 1.0) / 2.0 * sp + 0.25 * s);
    let t0 = c + vv * (rh + 0.3 * s) + u * (rh + 0.35 * s) + w * (zt - thumb_end * 0.4 * s);
    let t1 = c + vv * 0.05 * s - u * (rh + 0.35 * s) + w * (zt + thumb_end * 0.1 * s);
    ops.push(add(Ellipsoid(c + vv * (rh + 0.15 * s) + u * (rh + 0.35 * s) + w * (zt - thumb_end * 0.85 * s), v(0.42, 0.38, 0.6) * s, m), 0.15 * s)); // thumb pad
    ops.push(add(Cone(t0, t1, 0.3 * s, cfg.r_feature(0.25 * s)), 0.1 * s)); // thumb over the index finger
    ops.push(add(Sphere((t0 + t1) / 2.0 + ((t0 + t1) / 2.0 - c).unit() * 0.08 * s, 0.28 * s), 0.05 * s)); // thumb joint
    ops
}

/// Naturalistic adult head of scale s at c, turned by r: (body ops, detail ops). Only the path `hair="none"`,
/// `masked=False`, `ears=True` of the Python `head_ops` is ported.
pub fn head_ops(cfg: &Cfg, s: f64, c: V3, r: M3, jaw: f64, age: f64) -> (Vec<Op>, Vec<Op>) {
    let l = Local::new(c, r, 1.0);
    let p = |x: f64, y: f64, z: f64| l.p(x * s, y * s, z * s);
    let e = |q: [f64; 3], e: [f64; 3], rr: M3| Ellipsoid(p(q[0], q[1], q[2]), V3(e) * s, r * rr);
    let e0 = |q: [f64; 3], radii: [f64; 3]| Ellipsoid(p(q[0], q[1], q[2]), V3(radii) * s, r);
    let cone = |a: V3, b: V3, ra: f64| Cone(a, b, ra, ra);
    let mut body = vec![
        add(e0([0.0, 0.3, 0.2], [1.82, 2.2, 2.15]), 0.0),            // cranium
        add(e0([0.0, -0.95, -0.65], [1.42, 1.35, 1.45]), 0.6),       // midface
        add(e0([0.0, -1.92, 0.42], [1.3, 0.36, 0.3]), 0.3),          // brow ridge
        add(e0([0.0, -1.85, -1.95], [0.62 * jaw, 0.45, 0.5]), 0.35), // chin
    ];
    for sx in [-1.0, 1.0] {
        body.push(add(Cone(p(sx * 1.3, 0.15, -0.95), p(sx * 1.2 * jaw, -0.55, -1.85), 0.5 * s, 0.48 * s), 0.35)); // ramus
        body.push(add(Cone(p(sx * 1.2 * jaw, -0.55, -1.85), p(sx * 0.5, -1.72, -2.05), 0.48 * s, 0.4 * s), 0.35)); // jaw line
        body.push(add(e([sx * 1.0, -1.55, -0.45], [0.58, 0.55, 0.38], rot(0.0, 0.0, -sx * 20.0)), 0.3)); // cheekbone
    }
    let mut det = vec![sub(Sphere(p(0.0, -2.32, 0.42), 0.2 * s), 0.12)]; // glabella notch
    for sx in [-1.0, 1.0] {
        det.push(sub(e0([sx * 1.62, -0.75, 0.75], [0.32, 0.8, 0.6]), 0.3)); // temple
        det.push(sub(e0([sx * 0.62, -2.12, 0.0], [0.46, 0.34, 0.3]), 0.12)); // eye socket under the brow
        det.push(add(Sphere(p(sx * 0.62, -1.9, -0.03), 0.31 * s), 0.03)); // eyeball, filling the opening between the lids
        if !cfg.fdm {
            // lids frame an open eye; below the FDM minimum feature, dropped there
            det.push(add(e([sx * 0.62, -2.0, 0.22], [0.4, 0.19, 0.1], rot(14.0, 0.0, 0.0)), 0.05)); // upper lid
            det.push(add(e0([sx * 0.62, -1.96, -0.27], [0.33, 0.13, 0.07]), 0.06)); // lower lid
            det.push(sub(e0([sx * 0.62, -2.13, 0.36], [0.36, 0.1, 0.05]), 0.04)); // lid crease
        }
        det.extend(ear_ops(cfg, &p, r, s, sx));
    }
    // nose: bridge, tip and nostril wings
    det.push(add(Cone(p(0.0, -2.15, 0.2), p(0.0, -2.55, -0.72), 0.2 * s, 0.27 * s), 0.12));
    det.push(add(Sphere(p(0.0, -2.6, -0.78), 0.27 * s), 0.1));
    for sx in [-1.0, 1.0] {
        det.push(add(e0([sx * 0.3, -2.36, -0.86], [0.2, 0.22, 0.17]), 0.08)); // nostril wing
        det.push(sub(Sphere(p(sx * 0.17, -2.5, -1.02), 0.09 * s), 0.03)); // nostril
        det.push(sub(cone(p(sx * 0.48, -2.28, -0.82), p(sx * 0.68, -2.1, -1.45), 0.07 * s), 0.05)); // nasolabial fold
    }
    det.push(sub(cone(p(0.0, -2.42, -1.08), p(0.0, -2.36, -1.27), 0.07 * s), 0.04)); // philtrum
    let lt = cfg.pick(1.0, 1.6); // FDM: fuller lips that stay above the minimum feature
    det.push(add(e0([0.0, -2.22, -1.34], [0.5, 0.2, 0.11 * lt]), 0.05 * lt)); // upper lip
    det.push(add(e0([0.0, -2.16, -1.56], [0.42, 0.2, 0.14 * lt]), 0.05 * lt)); // lower lip
    det.push(sub(cone(p(-0.52, -2.3, -1.45), p(0.52, -2.3, -1.45), 0.06 * s), 0.03)); // mouth line
    det.push(sub(e0([0.0, -2.1, -1.83], [0.35, 0.12, 0.08]), 0.06)); // mentolabial groove
    if age > 0.0 {
        for sx in [-1.0, 1.0] {
            // crow's feet and a deeper fold under the eye
            for dz in [-0.1, 0.08] {
                det.push(sub(cone(p(sx * 1.05, -1.82, dz), p(sx * 1.35, -1.55, dz - 0.12), 0.05 * s), 0.03));
            }
        }
    }
    (body, det)
}

/// Ear: a flat shell with a rolled helix rim, a hollow concha and a lobe. p: head coordinates to world.
fn ear_ops(cfg: &Cfg, p: &impl Fn(f64, f64, f64) -> V3, r: M3, s: f64, sx: f64) -> Vec<Op> {
    let re = r * rot(0.0, 0.0, -sx * 20.0);
    let t = cfg.pick(0.26, 0.5);
    let mut ops = vec![add(Ellipsoid(p(sx * 1.78, 0.3, -0.4), v(t, 0.5, 0.78) * s, re), 0.12)];
    let rim: Vec<V3> = (0..10)
        .map(|i| {
            let a = f64::from(-20 + 22 * i).to_radians();
            p(sx * (1.82 + 0.1 * a.cos().powi(2)), 0.3 + 0.48 * a.sin(), -0.35 + 0.72 * a.cos())
        })
        .collect();
    for q in rim.windows(2) {
        let rr = cfg.r_feature(0.12 * s);
        ops.push(add(Cone(q[0], q[1], rr, rr), 0.05));
    }
    ops.push(add(Sphere(p(sx * 1.85, 0.38, -1.1), cfg.r_feature(0.2 * s)), 0.08)); // lobe
    if !cfg.fdm {
        ops.push(sub(Ellipsoid(p(sx * 2.0, 0.22, -0.45), v(0.14, 0.24, 0.3) * s, re), 0.05)); // concha
    }
    ops
}

/// Bare foot: heel, sole with an arch, ball, five toes with nail dents, ankle bones: (body ops, detail ops).
pub fn bare_foot_ops(cfg: &Cfg, an: V3, fwd: V3, g: f64, s: f64, toe_spread: f64) -> (Vec<Op>, Vec<Op>) {
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let sd = f.cross(UP); // toward the figure's right for a forward foot
    let m = basis(UP, f); // columns: side, forward, up
    let under = |h: f64| v(an[0], an[1], g + h * s);
    let body = vec![
        add(Cone(an + v(0.0, 0.0, 1.3 * s), an, 0.72 * s, 0.68 * s), 0.25 * s),
        add(Ellipsoid(under(0.62) - f * 0.2 * s, v(0.7, 0.85, 0.62) * s, m), 0.35 * s), // heel
        add(Ellipsoid(under(0.55) + f * 1.25 * s, v(0.78, 1.65, 0.5) * s, m), 0.45 * s), // sole
        add(Ellipsoid(under(0.5) + f * 2.3 * s, v(0.95, 0.65, 0.45) * s, m), 0.3 * s),  // ball
    ];
    let mut det = Vec::new();
    let tip0 = under(0.33) + f * 2.95 * s;
    for (x, l, r) in [(-0.62, 0.62, 0.3), (-0.22, 0.55, 0.24), (0.12, 0.5, 0.22), (0.42, 0.44, 0.2), (0.7, 0.36, 0.19)] {
        let x = x * toe_spread;
        let a = tip0 + sd * x * s - f * 0.25 * s;
        let b = a + f * l * s + sd * x * 0.12 * s - v(0.0, 0.0, 0.05 * s);
        det.push(add(Cone(a, b, cfg.r_feature(r * s), cfg.r_feature(r * 0.92 * s)), 0.1 * s));
        det.push(add(Sphere(b, cfg.r_feature(r * 0.95 * s)), 0.06 * s));
        det.push(sub(Sphere(b + v(0.0, 0.0, r * s * 0.95) + f * 0.05 * s, r * 0.42 * s), 0.04 * s)); // nail
    }
    for sg in [-1.0, 1.0] {
        // ankle bones
        det.push(add(Sphere(an + sd * sg * 0.58 * s + v(0.0, 0.0, 0.15 * s), 0.26 * s), 0.18 * s));
    }
    (body, det)
}

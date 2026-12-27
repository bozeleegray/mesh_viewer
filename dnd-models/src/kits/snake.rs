//! Parts of the snakes: the viper head of `detailed/giant_snake.py`, and the profiled limb of `detailed/imp.py`.
use crate::Cfg;
use crate::geom::{M3, V3, interp, linspace, rot, v};
use crate::kits::undead::spline;
use crate::sdf::{Cone, Ellipsoid, Op, Prim, Sphere, add, sub};

/// Limb segment from a to b with an elliptical cross-section following a profile. Its rows are (t, half width, half
/// depth, front offset), t from a (0) to b (1); the depth axis points along `front` and the offset shifts the section
/// toward (+) or away from (-) it. Beyond the ends the section closes in an ellipsoidal cap, so consecutive segments
/// meet in a smooth joint without a ball.
pub struct ProfileLimb {
    a: V3,
    b: V3,
    m: M3, // side, front, axis
    len: f64,
    rows: [Vec<f64>; 4],
}

impl ProfileLimb {
    pub fn new(cfg: &Cfg, a: V3, b: V3, front: V3, prof: &[(f64, f64, f64, f64)]) -> ProfileLimb {
        ProfileLimb::with_min(cfg.pick(0.28, 0.5), a, b, front, prof)
    }
    /// The same, with `min` the least half width and half depth.
    pub fn with_min(min: f64, a: V3, b: V3, front: V3, prof: &[(f64, f64, f64, f64)]) -> ProfileLimb {
        let e = (b - a).unit();
        let f = (front - e * front.dot(e)).unit();
        let one = spline(&prof.iter().map(|q| v(q.0, q.1, q.2)).collect::<Vec<_>>(), 6);
        let two = spline(&prof.iter().map(|q| v(q.0, q.3, 0.0)).collect::<Vec<_>>(), 6);
        let mut rows: Vec<[f64; 4]> = one.iter().zip(&two).map(|(p, q)| [p[0], p[1], p[2], q[1]]).collect();
        rows.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let column = |i: usize| rows.iter().map(|q| if i == 1 || i == 2 { q[i].max(min) } else { q[i] }).collect();
        ProfileLimb {
            a,
            b,
            m: M3([e.cross(f), f, e]),
            len: (b - a).len(),
            rows: std::array::from_fn(column),
        }
    }
}

impl Prim for ProfileLimb {
    fn bbox(&self) -> (V3, V3) {
        let [_, w, d, o] = &self.rows;
        let m = w.iter().zip(d).zip(o).fold(0.0f64, |m, ((w, d), o)| m.max(*w).max(d + o.abs())) + 0.1;
        (self.a.min(self.b) - V3::splat(m), self.a.max(self.b) + V3::splat(m))
    }
    fn at(&self, p: V3) -> f64 {
        let V3([x, y, s]) = self.m.inv(p - self.a);
        let t = (s / self.len).clamp(0.0, 1.0);
        let [w, d, o] = [1, 2, 3].map(|i| interp(t, &self.rows[0], &self.rows[i]));
        let r = w.min(d);
        (v(x / w, (y - o) / d, (s.min(0.0) + (s - self.len).max(0.0)) / r).len() - 1.0) * r
    }
}

/// Head of a viper: the ops of its body and of its details, and its frames.
pub struct Head {
    pub body: Vec<Op>,
    pub detail: Vec<Op>,
    /// Frames (side, up, forward) of the upper and the lower jaw.
    pub ru: M3,
    pub rl: M3,
    pub c: V3,
    pub fangs: Vec<Vec<V3>>,
}

impl Head {
    /// The point (side, up, forward) of the upper jaw.
    pub fn upper(&self, x: f64, y: f64, z: f64) -> V3 {
        self.c + self.ru * v(x, y, z)
    }
    /// The same of the lower jaw.
    pub fn lower(&self, x: f64, y: f64, z: f64) -> V3 {
        self.c + self.rl * v(x, y, z)
    }
}

/// Viper head at hinge point c. The mouth gapes by `gape` degrees.
pub fn head(cfg: &Cfg, c: V3, fwd: V3, up_: V3, side: V3, gape: f64) -> Head {
    let (mut body, mut det) = (Vec::new(), Vec::new());
    let ga = (gape * 0.42).to_radians(); // upper jaw rotation (the skull tilts up a little)
    let gb = (gape * 0.58).to_radians(); // lower jaw rotation
    let rot0 = |axis: V3, ang: f64, vv: V3| {
        let axis = axis.unit();
        vv * ang.cos() + axis.cross(vv) * ang.sin() + axis * axis.dot(vv) * (1.0 - ang.cos())
    };
    let (uf, uu) = (rot0(side, -ga, fwd), rot0(side, -ga, up_)); // upper jaw frame (pitched up)
    let (lf, lu) = (rot0(side, gb, fwd), rot0(side, gb, up_)); // lower jaw frame (pitched down)
    let ru = M3([side, uu, uf]);
    let rl = M3([side, lu, lf]);
    let u = |q: V3| c + ru * q; // (side, up, fwd) in the upper-jaw frame
    let lw = |q: V3| c + rl * q;
    // upper head: one lofted section from the occiput to the snout tip, so the venom-gland cheeks, the
    // temples and the tapering snout are a single smooth spade (wide, flat-topped, broadest behind the eyes)
    // rather than a cranium with two ball cheeks stuck on
    let (a_h, b_h) = (u(v(0.0, 0.2, -1.0)), u(v(0.0, 0.18, 3.55)));
    body.push(add(
        ProfileLimb::new(
            cfg,
            a_h,
            b_h,
            uu,
            &[
                (0.0, 1.05, 0.62, -0.08),
                (0.16, 1.62, 0.74, -0.12),
                (0.32, 1.52, 0.68, -0.06),
                (0.55, 1.12, 0.56, 0.0),
                (0.8, 0.78, 0.46, 0.02),
                (1.0, 0.5, 0.36, 0.0),
            ],
        ),
        0.0,
    ));
    body.push(sub(Ellipsoid(u(v(0.0, 1.05, 1.0)), v(0.75, 0.32, 1.9), ru), 0.35)); // flat crown between the brows
    // palate: flatten the underside of the upper jaw
    body.push(sub(Ellipsoid(u(v(0.0, -1.1, 2.0)), v(0.85, 0.75, 2.2), ru), 0.2));
    // lower jaw: two slender rami meeting at a narrow chin, with a thin skin floor
    for sx in [-1.0, 1.0] {
        body.push(add(
            ProfileLimb::new(
                cfg,
                lw(v(sx * 1.22, -0.25, -0.35)),
                lw(v(sx * 0.16, -0.34, 3.0)),
                lu,
                &[(0.0, 0.42, 0.36, 0.0), (0.5, 0.33, 0.3, 0.0), (1.0, 0.27, 0.27, 0.0)],
            ),
            0.15,
        ));
    }
    body.push(add(Ellipsoid(lw(v(0.0, -0.34, 3.0)), v(0.36, 0.27, 0.3), rl), 0.15)); // chin
    body.push(add(Ellipsoid(lw(v(0.0, -0.5, 1.2)), v(0.82, 0.2, 1.45), rl), 0.25)); // floor of the mouth
    body.push(add(Ellipsoid(lw(v(0.0, -0.2, -0.6)), v(1.25, 0.66, 1.0), rl), 0.5)); // throat behind the hinge
    // jaw hinge (quadrate) bulge joining both jaws at the back of the head
    for sx in [-1.0, 1.0] {
        body.push(add(
            Ellipsoid(c + side * sx * 1.3 - fwd * 0.3, v(0.42, 0.5, 0.55), M3([side, up_, fwd])),
            0.4,
        ));
    }
    // mouth cavity: keep the inside of the jaws open at the corners
    body.push(sub(
        Ellipsoid(c + fwd * 0.9 + up_ * -0.15, v(0.7, 0.45, 0.9), M3([side, up_, fwd])),
        0.25,
    ));
    // fangs: hinged forward from the front of the upper jaw, curving back into the mouth
    let mut fangs = Vec::new();
    for sx in [-1.0, 1.0] {
        let root = u(v(sx * 0.42, -0.36, 2.85));
        // erected for the strike: swung forward to stand nearly square to the palate, curving gently back
        // (about a quarter of the head length; a long fang reads as a tusk at this scale)
        let pts = spline(
            &[
                root,
                root - uu * 0.45 + uf * 0.14,
                root - uu * 0.85 + uf * 0.06,
                root - uu * 1.1 - uf * 0.1,
            ],
            4,
        );
        let r0f = cfg.pick(0.36, 0.52);
        let rs = linspace(0.0, 1.0, pts.len())
            .map(|t| r0f + (cfg.pick(0.13, 0.5) - r0f) * t.powf(1.6))
            .collect::<Vec<_>>(); // needle tip on resin
        for i in 0..(pts.len() - 1) {
            det.push(add(Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), if i == 0 { 0.12 } else { 0.03 }));
        }
        det.push(add(Ellipsoid(root + uu * 0.1, v(0.36, 0.24, 0.4), ru), 0.12)); // fang sheath
        fangs.push(pts);
    }
    // forked tongue sheath and glottis on the floor of the mouth
    det.push(add(Ellipsoid(lw(v(0.0, -0.15, 1.9)), v(0.32, 0.22, 0.95), rl), 0.15));
    det.push(add(Ellipsoid(lw(v(0.0, -0.12, 0.6)), v(0.28, 0.25, 0.35), rl), 0.12));
    // supraocular plates, eyes, slit pupils, heat pits, nostrils
    for sx in [-1.0, 1.0] {
        det.push(add(
            Ellipsoid(u(v(sx * 0.8, 0.7, 1.25)), v(0.46, 0.2, 0.72), ru * rot(0.0, 0.0, -sx * 12.0)),
            0.15,
        ));
        let eye = u(v(sx * 1.02, 0.42, 1.28));
        if !cfg.fdm {
            det.push(sub(Sphere(eye, 0.44), 0.08));
        }
        det.push(add(Sphere(eye, cfg.pick(0.44, 0.46)), 0.05));
        if !cfg.fdm {
            let n_out = (eye - u(v(0.0, 0.3, 1.28))).unit();
            let p = eye + n_out * 0.38;
            det.push(sub(Cone(p + uu * 0.24, p - uu * 0.24, 0.055, 0.055), 0.02)); // vertical slit pupil
            det.push(sub(Sphere(u(v(sx * 0.86, 0.18, 2.35)), 0.2), 0.05)); // heat pit (loreal)
            det.push(sub(Sphere(u(v(sx * 0.5, 0.42, 3.45)), 0.13), 0.04)); // nostril
        }
        // canthal ridge from the brow to the snout tip
        det.push(add(
            Cone(
                u(v(sx * 0.7, 0.58, 1.9)),
                u(v(sx * 0.4, 0.42, 3.4)),
                cfg.pick(0.14, 0.45),
                cfg.pick(0.12, 0.42),
            ),
            0.12,
        ));
    }
    Head {
        body,
        detail: det,
        ru,
        rl,
        c,
        fangs,
    }
}

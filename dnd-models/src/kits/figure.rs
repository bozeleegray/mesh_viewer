//! General figure helpers, ported from the Python figure kits (`detailkit/sdf.py`, `yokai_kit`, `nemean_lion`,
//! `biped`, `human`, `bandit_kit`, `camp_cook`): so far what the Tiger and the Butcher use.
use crate::bases::{heightfield, Style};
use crate::geom::{basis, rot, v, V3, M3, UP};
use crate::kits::limbs::limb;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube};
use crate::Cfg;

/// Places primitives given in a local frame: world = c + s * R @ local (R a rotation).
#[derive(Clone, Copy)]
pub struct Local {
    pub c: V3,
    pub r: M3,
    pub s: f64,
}

impl Local {
    pub fn new(c: V3, r: M3, s: f64) -> Local {
        Local { c, r, s }
    }
    pub fn p(&self, q: V3) -> V3 {
        self.c + (self.r * q) * self.s
    }
    pub fn sphere(&self, q: V3, r: f64) -> Sphere {
        Sphere(self.p(q), r * self.s)
    }
    pub fn ell(&self, q: V3, radii: V3) -> Ellipsoid {
        Ellipsoid(self.p(q), radii * self.s, self.r)
    }
    /// `ell` with a rotation inside the local frame.
    pub fn ell_r(&self, q: V3, radii: V3, r: M3) -> Ellipsoid {
        Ellipsoid(self.p(q), radii * self.s, self.r * r)
    }
    pub fn cone(&self, a: V3, b: V3, ra: f64, rb: f64) -> Cone {
        Cone(self.p(a), self.p(b), ra * self.s, rb * self.s)
    }
    pub fn cuboid(&self, q: V3, e: V3, r: f64) -> Cuboid {
        Cuboid(self.p(q), e * self.s, r * self.s, self.r)
    }
    /// `cuboid` with a rotation inside the local frame.
    pub fn cuboid_r(&self, q: V3, e: V3, r: f64, m: M3) -> Cuboid {
        Cuboid(self.p(q), e * self.s, r * self.s, self.r * m)
    }
}

/// Orthonormal frame (u, v, w) with w along direction (`frame` with its default up: `UP`).
pub fn frame(direction: V3, up: V3) -> (V3, V3, V3) {
    let w = direction.unit();
    let up = if up.dot(w).abs() > 0.95 {
        if w[0].abs() < 0.9 { v(1.0, 0.0, 0.0) } else { v(0.0, 1.0, 0.0) }
    } else {
        up
    };
    let u = up.cross(w).unit();
    (u, w.cross(u), w)
}

/// Topmost point of the ground at (x, y).
pub fn lay(f: &Field, x: f64, y: f64, top: f64) -> V3 {
    f.surface_point(v(x, y, -0.5), v(0.0, 0.0, 1.0), top).unwrap_or(v(x, y, 0.2))
}

/// `folk.Torus`: ring of major radius `major` and tube radius r round axis n through c.
pub fn torus(c: V3, n: V3, major: f64, r: f64) -> Ring {
    Ring(c, n.unit(), major, r)
}

/// A pointed lock of hair from p along d, its end carried by `bend`.
pub fn lock(p: V3, d: V3, bend: V3, ln: f64, r: f64, tip: f64) -> Tube {
    let d = d.unit();
    limb(&[p - d * 0.5, p + d * ln * 0.35 + bend * 0.1, p + d * ln * 0.72 + bend * 0.5, p + d * ln + bend], &[r, r * 1.05, r * 0.75, tip], 3)
}

/// Boot: foot, toe cap and a cuffed shaft rising from the ankle; sole on `ground`. Returns (ops, detail ops).
pub fn boot_ops(ankle: V3, fwd: [f64; 2], s: f64, ground: f64) -> (Vec<Op>, Vec<Op>) {
    let a = ankle;
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let g = ground;
    let m = basis(v(0.0, 0.0, 1.0), f);
    let at = |fw: f64, z: f64| v(a[0] + f[0] * fw * s, a[1] + f[1] * fw * s, z);
    let ops = vec![
        add(Ellipsoid(at(0.9, g + 0.85 * s), v(1.15, 2.2, 0.9) * s, m), 0.5 * s),
        add(Ellipsoid(at(2.3, g + 0.6 * s), v(1.05, 1.0, 0.62) * s, m), 0.4 * s),
        add(Cone(a + v(0.0, 0.0, -0.6 * s), a + v(0.0, 0.0, 2.6 * s), 1.15 * s, 1.2 * s), 0.4 * s),
    ];
    let det = vec![
        add(Cuboid(at(1.1, g + 0.25 * s), v(1.05, 2.3, 0.25) * s, 0.15 * s, m), 0.15 * s), // sole
        add(Cone(a + v(0.0, 0.0, 2.3 * s), a + v(0.0, 0.0, 2.85 * s), 1.35 * s, 1.35 * s), 0.12 * s),
    ];
    (ops, det)
}

/// d without its part along axis, as a unit vector.
fn perp(d: V3, axis: V3) -> V3 {
    let a = axis.unit();
    (d - a * d.dot(a)).unit()
}

/// Ellipsoid along segment a-b at fraction t; radii (side, toward `up`, along the segment).
fn seg_ell(a: V3, b: V3, t: f64, radii: V3, off: V3, up: V3) -> Ellipsoid {
    let (u, w, n) = frame(b - a, perp(up, b - a));
    Ellipsoid(a + (b - a) * t + off, radii, M3([u, w, n]))
}

/// Bare-forearmed arm from the shoulder `sh` over the elbow `el` to the wrist `wr`, with modeled muscle groups.
/// s: scale; sx: the side; sleeve: how much the cloth inflates the upper arm.
pub fn arm_ops(s: f64, sx: f64, sh: V3, el: V3, wr: V3, sleeve: f64) -> Vec<Op> {
    let (ua, fa) = (el - sh, wr - el);
    let fl_u = perp(fa, ua); // flexion side of the upper arm (toward the forearm)
    let fl_f = perp(-ua, fa); // flexion side of the forearm
    let out_f = fa.cross(fl_f).unit() * sx;
    let fwd = v(0.0, -1.0, 0.0);
    let m = 1.0 + 0.7 * (sleeve - 1.0); // muscles under cloth: less inflated than the old tube sleeves
    let mf = 1.0;
    let kk = 1.0 + 0.6 * (m - 1.0); // looser cloth: softer blends
    let sm = |r: V3| r * s * m;
    let dn = v(0.0, -1.0, 0.0);
    let o = V3::splat(0.0);
    vec![
        add(Cone(sh, el, 0.98 * s * m, 0.74 * s * m), 0.45 * kk),
        add(Sphere(el, 0.74 * s * m), 0.3 * kk),
        add(Cone(el, wr, 0.8 * s * mf, 0.5 * s * (1.0 + 0.5 * (mf - 1.0))), 0.35 * kk),
        add(seg_ell(sh, el, 0.12, sm(v(1.08, 1.08, 1.3)), o, dn), 0.45 * kk), // deltoid, middle head
        add(seg_ell(sh, el, 0.2, sm(v(0.75, 0.7, 1.25)), fwd * 0.55 * s, dn), 0.35 * kk), // deltoid, front head
        add(seg_ell(sh, el, 0.2, sm(v(0.75, 0.7, 1.25)), -fwd * 0.55 * s, dn), 0.35 * kk), // deltoid, rear head
        add(seg_ell(sh, el, 0.56, sm(v(0.78, 0.8, 1.35)), fl_u * 0.32 * s, fl_u), 0.35 * kk), // biceps
        add(seg_ell(sh, el, 0.45, sm(v(0.8, 0.8, 1.7)), -fl_u * 0.3 * s, fl_u), 0.4 * kk), // triceps
        add(Sphere(el - fl_u * 0.45 * s * m, 0.48 * s * m), 0.25 * kk), // olecranon
        add(seg_ell(el, wr, 0.22, v(0.82, 0.78, 1.25) * s * mf, (out_f * 0.3 + fl_f * 0.2) * s, fl_f), 0.35 * kk), // brachioradialis
        add(seg_ell(el, wr, 0.3, v(0.78, 0.72, 1.45) * s * mf, (-out_f * 0.22 + fl_f * 0.12) * s, fl_f), 0.35 * kk), // flexors
        add(seg_ell(el, wr, 0.92, v(0.6, 0.42, 0.6) * s, o, fl_f), 0.25), // flattened wrist
    ]
}

/// Human hand gripping a haft of radius rh at c: back of the hand toward `out`, three-segment fingers wrapped round
/// the haft (four on resin, three thicker ones on FDM) with knuckles, joints and nails, the thumb over the index
/// finger at the +axis end.
pub fn grip_ops(cfg: &Cfg, c: V3, axis: V3, out: V3, rh: f64, s: f64) -> Vec<Op> {
    grip_ops_end(cfg, c, axis, out, rh, s, 1.0)
}

/// `grip_ops` with the thumb at the +axis (thumb_end = 1) or the -axis end (-1).
pub fn grip_ops_end(cfg: &Cfg, c: V3, axis: V3, out: V3, rh: f64, s: f64, thumb_end: f64) -> Vec<Op> {
    let a1 = 245.0;
    let (u, vv, w) = frame(axis, out);
    let nf = cfg.pick(4.0, 3.0);
    let rf = cfg.pick(0.27, 0.5) * s.max(0.9);
    let sp = cfg.pick(0.52, 0.92) * s;
    let mh = M3([u, vv, w]);
    let mut ops = vec![
        add(Ellipsoid(c + vv * (rh + 0.42 * s), v(0.72, 0.42, nf * sp * 0.55 + 0.15) * s, mh), 0.25 * s), // back of the hand
        add(Ellipsoid(c + vv * (rh + 0.2 * s) - w * thumb_end * 0.1 * s + u * 0.35 * s, v(0.55, 0.5, 0.85) * s, mh), 0.25 * s), // heel of the palm
    ];
    let rr = rh + rf * 0.92;
    let ring = |z: f64, a: f64, r: f64| c + w * z + (vv * a.cos() + u * a.sin()) * r;
    for kf in 0..nf as usize {
        let kf = kf as f64;
        let z = (kf - (nf - 1.0) / 2.0) * sp;
        let ln = 1.0 - 0.08 * (kf - (nf - 1.0) / 2.0 + 0.5 * thumb_end).abs(); // outer fingers a touch shorter
        let [a0, j1, j2, ae] = [-35.0, 55.0, 140.0, a1 * ln].map(f64::to_radians);
        ops.push(add(Sphere(ring(z, a0, rr + 0.1 * s), rf * 1.18), 0.08 * s)); // knuckle
        for (p, q) in [(a0, j1), (j1, j2), (j2, ae)] {
            ops.push(add(Cone(ring(z, p, rr), ring(z, q, rr), rf, rf), 0.05 * s));
        }
        for q in [j1, j2] {
            ops.push(add(Sphere(ring(z, q, rr + 0.03 * s), rf * 1.08), 0.04 * s)); // finger joints
        }
        if !cfg.fdm {
            let tp = ring(z, ae, rr + rf * 0.6);
            ops.push(add(Sphere(tp, 0.12 * s), 0.04));
            // extensor tendon over the back of the hand
            ops.push(add(Cone(c + vv * (rh + 0.75 * s) - w * thumb_end * 0.6 * s + w * z * 0.4, ring(z, a0, rr + 0.22 * s), 0.08 * s, 0.08 * s), 0.06));
        }
    }
    let zt = thumb_end * ((nf - 1.0) / 2.0 * sp + 0.25 * s);
    let t0 = c + vv * (rh + 0.3 * s) + u * (rh + 0.35 * s) + w * (zt - thumb_end * 0.4 * s);
    let t1 = c + vv * 0.05 * s - u * (rh + 0.35 * s) + w * (zt + thumb_end * 0.1 * s);
    ops.push(add(Ellipsoid(c + vv * (rh + 0.15 * s) + u * (rh + 0.35 * s) + w * (zt - thumb_end * 0.85 * s), v(0.42, 0.38, 0.6) * s, mh), 0.15 * s)); // thumb pad
    ops.push(add(Cone(t0, t1, 0.3 * s, cfg.r_feature(0.25 * s)), 0.1 * s)); // thumb over the index finger
    ops.push(add(Sphere((t0 + t1) / 2.0 + ((t0 + t1) / 2.0 - c).unit() * 0.08 * s, 0.28 * s), 0.05 * s)); // thumb joint
    ops
}

/// Relaxed open hand: fingers along fwd, slightly curled toward the palm; thumb apart.
pub fn open_hand_ops(cfg: &Cfg, c: V3, fwd: V3, palm: V3, s: f64, curl: f64, spread: f64) -> Vec<Op> {
    open_hand_min(cfg, c, fwd, palm, s, curl, spread, (0.0, 0.0))
}

/// `open_hand_ops` with no finger thinner than the radius `least`.
#[allow(clippy::too_many_arguments)]
pub fn open_hand_least(cfg: &Cfg, c: V3, fwd: V3, palm: V3, s: f64, curl: f64, spread: f64, least: f64) -> Vec<Op> {
    open_hand_min(cfg, c, fwd, palm, s, curl, spread, (least, least))
}

/// `open_hand_ops` with a least radius at both ends of the finger segments.
#[allow(clippy::too_many_arguments)]
pub fn open_hand_min(cfg: &Cfg, c: V3, fwd: V3, palm: V3, s: f64, curl: f64, spread: f64, least: (f64, f64)) -> Vec<Op> {
    let seg = |a: V3, b: V3, ra: f64, rb: f64| Cone(a, b, ra.max(least.0), rb.max(least.1));
    let f = fwd.unit();
    let pn = perp(palm, f);
    let sd = pn.cross(f);
    let m = M3([sd, pn, f]);
    let mut ops = vec![add(Ellipsoid(c, v(0.82, 0.34, 0.85) * s, m), 0.18 * s)];
    let rf = cfg.pick(0.2, 0.5) * s;
    let nf = cfg.pick(4.0, 3.0);
    for i in 0..nf as usize {
        let i = i as f64;
        let x = (-0.54 + 1.08 * i / (nf - 1.0).max(1.0)) * s;
        let ln = (1.0 - 0.15 * (i - 1.2).abs()) * s;
        let a = c + sd * x + f * 0.75 * s;
        let dirv = (f + sd * (x / s) * spread).unit();
        let b = a + dirv * 0.55 * ln + pn * 0.08 * s;
        let cc = b + (dirv + pn * curl).unit() * 0.45 * ln;
        let d = cc + (dirv + pn * curl * 2.2).unit() * 0.35 * ln;
        ops.push(add(seg(a, b, rf * 1.05, rf), 0.06 * s));
        ops.push(add(seg(b, cc, rf, rf * 0.95), 0.04 * s));
        ops.push(add(seg(cc, d, rf * 0.95, rf * 0.85), 0.04 * s));
        ops.push(add(Sphere(a, rf * 1.15), 0.05 * s));
    }
    let t0 = c - sd * 0.62 * s + pn * 0.12 * s;
    let t1 = t0 - sd * 0.45 * s + f * 0.55 * s + pn * 0.32 * s;
    ops.push(add(seg(t0, t1, 0.28 * s, 0.24 * s), 0.1 * s));
    ops.push(add(seg(t1, t1 + (f + pn * 0.6).unit() * 0.5 * s, 0.24 * s, rf), 0.05 * s));
    ops
}

/// Naturalistic adult head without hair and ears (`bandit_kit.head_ops`). Returns (body ops, detail ops).
pub fn head_ops(cfg: &Cfg, c: V3, r: M3, s: f64, jaw: f64) -> (Vec<Op>, Vec<Op>) {
    let p = |x: f64, y: f64, z: f64| c + r * (v(x, y, z) * s);
    let e = |x: f64, y: f64, z: f64, rad: V3| Ellipsoid(p(x, y, z), rad * s, r);
    let er = |x: f64, y: f64, z: f64, rad: V3, rr: M3| Ellipsoid(p(x, y, z), rad * s, r * rr);
    let cone = |a: V3, b: V3, ra: f64, rb: f64| Cone(a, b, ra, rb);
    let mut body = vec![
        add(e(0.0, 0.3, 0.2, v(1.82, 2.2, 2.15)), 0.0),            // cranium
        add(e(0.0, -0.95, -0.65, v(1.42, 1.35, 1.45)), 0.6),       // midface
        add(e(0.0, -1.92, 0.42, v(1.3, 0.36, 0.3)), 0.3),          // brow ridge
        add(e(0.0, -1.85, -1.95, v(0.62 * jaw, 0.45, 0.5)), 0.35), // chin
    ];
    for sx in [-1.0, 1.0] {
        body.push(add(cone(p(sx * 1.3, 0.15, -0.95), p(sx * 1.2 * jaw, -0.55, -1.85), 0.5 * s, 0.48 * s), 0.35)); // ramus
        body.push(add(cone(p(sx * 1.2 * jaw, -0.55, -1.85), p(sx * 0.5, -1.72, -2.05), 0.48 * s, 0.4 * s), 0.35)); // jaw line
        body.push(add(er(sx * 1.0, -1.55, -0.45, v(0.58, 0.55, 0.38), rot(0.0, 0.0, -sx * 20.0)), 0.3)); // cheekbone
    }
    let mut det = vec![sub(Sphere(p(0.0, -2.32, 0.42), 0.2 * s), 0.12)]; // glabella notch
    for sx in [-1.0, 1.0] {
        det.push(sub(e(sx * 1.62, -0.75, 0.75, v(0.32, 0.8, 0.6)), 0.3)); // temple
        det.push(sub(e(sx * 0.62, -2.12, 0.0, v(0.46, 0.34, 0.3)), 0.12)); // eye socket under the brow
        det.push(add(Sphere(p(sx * 0.62, -1.9, -0.03), 0.31 * s), 0.03)); // eyeball, filling the opening between the lids
        if !cfg.fdm {
            // lids frame an open eye; below the FDM minimum feature, dropped there
            det.push(add(er(sx * 0.62, -2.0, 0.22, v(0.4, 0.19, 0.1), rot(14.0, 0.0, 0.0)), 0.05)); // upper lid
            det.push(add(e(sx * 0.62, -1.96, -0.27, v(0.33, 0.13, 0.07)), 0.06)); // lower lid
            det.push(sub(e(sx * 0.62, -2.13, 0.36, v(0.36, 0.1, 0.05)), 0.04)); // lid crease
        }
    }
    // nose: bridge, tip and nostril wings
    det.push(add(cone(p(0.0, -2.15, 0.2), p(0.0, -2.55, -0.72), 0.2 * s, 0.27 * s), 0.12));
    det.push(add(Sphere(p(0.0, -2.6, -0.78), 0.27 * s), 0.1));
    for sx in [-1.0, 1.0] {
        det.push(add(e(sx * 0.3, -2.36, -0.86, v(0.2, 0.22, 0.17)), 0.08)); // nostril wing
        det.push(sub(Sphere(p(sx * 0.17, -2.5, -1.02), 0.09 * s), 0.03)); // nostril
        det.push(sub(cone(p(sx * 0.48, -2.28, -0.82), p(sx * 0.68, -2.1, -1.45), 0.07 * s, 0.07 * s), 0.05)); // nasolabial fold
    }
    det.push(sub(cone(p(0.0, -2.42, -1.08), p(0.0, -2.36, -1.27), 0.07 * s, 0.07 * s), 0.04)); // philtrum
    let lt = cfg.pick(1.0, 1.6); // FDM: fuller lips that stay above the minimum feature
    det.push(add(e(0.0, -2.22, -1.34, v(0.5, 0.2, 0.11 * lt)), 0.05 * lt)); // upper lip
    det.push(add(e(0.0, -2.16, -1.56, v(0.42, 0.2, 0.14 * lt)), 0.05 * lt)); // lower lip
    det.push(sub(cone(p(-0.52, -2.3, -1.45), p(0.52, -2.3, -1.45), 0.06 * s, 0.06 * s), 0.03)); // mouth line
    det.push(sub(e(0.0, -2.1, -1.83, v(0.35, 0.12, 0.08)), 0.06)); // mentolabial groove
    (body, det)
}

/// World point in the frame of l (not scaled).
pub fn to_local(l: &Local, p: V3) -> V3 {
    l.r.inv(p - l.c)
}

/// Long bone: shaft with two knuckles at each end.
pub fn bone(cfg: &Cfg, ops: &mut Vec<Op>, a: V3, b: V3, r: f64) {
    let (_, vv, w) = frame(b - a, UP);
    ops.push(add(Tube::new(&[a, (a + b) / 2.0, b], &[r, if cfg.fdm { r } else { r * 0.82 }, r], false), 0.05));
    for (q, s) in [(a, -1.0), (b, 1.0)] {
        for e in [-1.0, 1.0] {
            ops.push(add(Sphere(q + vv * e * r * 0.85 + w * s * r * 0.25, r * 1.18), 0.1));
        }
    }
}

/// Relief of the base top (`yokai_kit.ground` with h = 0), moved up by z0.
pub fn ground(r: f64, style: Style, seed: u64, relief: f64, z0: f64) -> Func<impl Fn(V3) -> f64 + Send + Sync + 'static> {
    let hf = heightfield(style, seed);
    let f = move |p: V3| {
        let h = hf(p[0], p[1]) * relief;
        let q = ((r - 0.2 - (p[0] * p[0] + p[1] * p[1]).sqrt()) / 0.9).clamp(0.0, 1.0);
        (p[2] - z0 - h * q) * 0.7
    };
    Func(f, v(-r, -r, z0 - 0.7), v(r, r, z0 + 1.4))
}

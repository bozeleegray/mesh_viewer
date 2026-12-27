//! Parts of `detailed/human.py` that other figures use.
use crate::geom::{basis, linspace, rot, v, M3, V3};
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Op, Prim, Sphere};
use crate::Cfg;
use std::f64::consts::PI;

pub const BIG: f64 = 1000.0;

/// Flat blade: a 2-D round shape around the centreline polyline pts (in the plane with normal nrm),
/// half width hw[i] at pts[i], thickness t, rounded edges. Straight or curved (scimitar).
pub struct Blade {
    p: Vec<V3>,
    n: V3,
    t: f64,
    rr: f64,
    hw: Vec<f64>,
}

impl Blade {
    pub fn new(pts: &[V3], hw: &[f64], t: f64, nrm: V3, rr: Option<f64>) -> Blade {
        let p = pts.to_vec();
        let n = nrm.unit();
        let rr = rr.map_or(0.8 * (0.5 * t).min(0.25), |rr| rr);
        let hw = hw.iter().map(|&a| a.max(rr + 0.02)).collect::<Vec<_>>();
        Blade { p, n, t, rr, hw }
    }
}

impl Prim for Blade {
    fn bbox(&self) -> (V3, V3) {
        let m = self.hw.iter().copied().fold(f64::MIN, f64::max).max(self.t) + 0.05;
        let (lo, hi) = self.p.iter().fold((self.p[0], self.p[0]), |(lo, hi), &q| (lo.min(q), hi.max(q)));
        (lo - V3::splat(m), hi + V3::splat(m))
    }
    fn at(&self, p: V3) -> f64 {
        let (n, p0, rr) = (self.n, self.p[0], self.rr);
        let dz = ((p[0] - p0[0]) * n[0] + (p[1] - p0[1]) * n[1] + (p[2] - p0[2]) * n[2]).abs() - (0.5 * self.t - rr);
        let mut d2 = BIG;
        for i in 0..self.p.len() - 1 {
            let (a, b) = (self.p[i], self.p[i + 1]);
            let ab = b - a - n * (b - a).dot(n);
            let l2 = ab.dot(ab) + 1e-12;
            let (px, py, pz) = (p[0] - a[0], p[1] - a[1], p[2] - a[2]);
            let tt = ((px * ab[0] + py * ab[1] + pz * ab[2]) / l2).clamp(0.0, 1.0);
            let (qx, qy, qz) = (px - ab[0] * tt, py - ab[1] * tt, pz - ab[2] * tt);
            let qn = qx * n[0] + qy * n[1] + qz * n[2];
            let (qx, qy, qz) = (qx - n[0] * qn, qy - n[1] * qn, qz - n[2] * qn);
            let w = self.hw[i] + (self.hw[i + 1] - self.hw[i]) * tt - rr;
            d2 = d2.min((qx * qx + qy * qy + qz * qz).sqrt() - w);
        }
        (d2.max(0.0).powi(2) + dz.max(0.0).powi(2)).sqrt() + d2.max(dz).min(0.0) - rr
    }
}

/// Middle joint of a two-bone chain from root to target (clamped to reach), bending toward pole.
pub fn two_bone(root: V3, target: V3, l1: f64, l2: f64, pole: V3) -> [V3; 2] {
    let (r, t) = (root, target);
    let d = t - r;
    let l = d.len();
    let dirv = d / l;
    let l = l.min(0.999 * (l1 + l2));
    let a = (l1 * l1 - l2 * l2 + l * l) / (2.0 * l);
    let hgt = (l1 * l1 - a * a).max(0.0).sqrt();
    let p = pole;
    let p = (p - dirv * p.dot(dirv)).unit();
    [r + dirv * a + p * hgt, r + dirv * l]
}

/// Points on the field surface around `axis` through `center` (rays perpendicular to the axis,
/// starting at angle `ref`), pushed out by `out`; returns the point list (closed if arc is None).
pub fn surface_ring(
    f: &Field,
    center: V3,
    axis: V3,
    rf: V3,
    _r_tube: f64,
    n: usize,
    out: f64,
    t_max: f64,
    arc: Option<&[f64; 2]>,
    _k: f64,
) -> Vec<V3> {
    let ax = axis.unit();
    let u = (rf - ax * rf.dot(ax)).unit();
    let vv = ax.cross(u);
    let [a0, a1] = arc.map_or([0.0, 2.0 * PI], |arc| *arc);
    let mut pts = Vec::new();
    for a in (0..n).map(|i| a0 + (a1 - a0) * i as f64 / n as f64) {
        let d = u * a.cos() + vv * a.sin();
        let p = f.surface_point(center, d, t_max);
        if let Some(p) = p {
            pts.push(p + d * out);
        }
    }
    pts
}

/// Flat strap through surface points pts (from surface_ring), facing away from `center`.
pub fn add_strap(f: &mut Field, pts: &[V3], center: V3, width: f64, thick: f64, closed: bool, k: f64, max_gap: f64) {
    let mut seq = pts.to_vec();
    if closed && pts.len() > 2 {
        seq.push(pts[0]);
    }
    for (a, b) in seq.windows(2).map(|w| (w[0], w[1])) {
        let l = (b - a).len();
        if l < 1e-06 || l > max_gap {
            continue;
        }
        let m = (a + b) / 2.0;
        f.add(Cuboid(m, v(0.5 * width, 0.5 * thick, 0.5 * l + 0.06), 0.12f64.min(0.45 * thick), basis(b - a, m - center)), k);
    }
}

/// Fold grooves round a sleeve or trouser leg near the joint a, on the inner side of the bend.
pub fn sleeve_folds(f: &mut Field, a: V3, b: V3, r: f64, n: usize, s: f64, side: V3) {
    let ax = (b - a).unit();
    let m = basis(ax, side);
    for i in 0..n {
        let c = a + ax * (0.45 + 0.42 * i as f64) * s;
        let pts = linspace(-1.0, 1.0, 6)
            .map(|a| a + PI / 2.0 + if i % 2 != 0 { 0.3 } else { -0.2 })
            .map(|t| c + (m.0[0] * t.cos() + m.0[1] * t.sin()) * r + ax * 0.12 * (2.0 * t + i as f64).sin() * s)
            .collect::<Vec<_>>();
        for (p0, p1) in pts.windows(2).map(|w| (w[0], w[1])) {
            f.sub(Cone(p0, p1, 0.085 * s, 0.085 * s), 0.06 * s);
        }
    }
}

/// Where the parts of a figure stand. Pairs are (right, left).
#[derive(Clone, Copy)]
pub struct Pose {
    pub scale: f64,
    pub head_scale: f64,
    pub pelvis: V3,
    pub pelvis_rot: [f64; 3],
    pub chest_rot: [f64; 3],
    pub head_rot: [f64; 3],
    pub ankle: [V3; 2],
    pub hand: [V3; 2],
    pub toe: [V3; 2],
    pub knee_pole: [V3; 2],
    pub elbow_pole: [V3; 2],
    /// Length of the torso, legs and arms and span of the shoulders and hips, as multiples of a human's.
    pub torso_mul: f64,
    pub leg_mul: f64,
    pub arm_mul: f64,
    pub span_mul: f64,
}

impl Default for Pose {
    fn default() -> Pose {
        let pair = |x: f64, y: f64, z: f64| [v(-x, y, z), v(x, y, z)];
        Pose {
            scale: 1.0,
            head_scale: 1.14,
            pelvis: V3::default(),
            pelvis_rot: [0.0; 3],
            chest_rot: [0.0; 3],
            head_rot: [0.0; 3],
            ankle: pair(0.0, 0.0, 0.0),
            hand: pair(0.0, 0.0, 0.0),
            toe: pair(0.25, -1.0, 0.0),
            knee_pole: pair(0.15, -1.0, 0.0),
            elbow_pole: pair(0.4, 0.6, -0.6),
            torso_mul: 1.0,
            leg_mul: 1.0,
            arm_mul: 1.0,
            span_mul: 1.0,
        }
    }
}

/// Frames and joints for a pose.
pub fn solve_pose(pose: &Pose) -> Joints {
    let s = pose.scale;
    let rp = rot(pose.pelvis_rot[0], pose.pelvis_rot[1], pose.pelvis_rot[2]);
    let rc = rp * rot(pose.chest_rot[0], pose.chest_rot[1], pose.chest_rot[2]);
    let rh = rc * rot(pose.head_rot[0], pose.head_rot[1], pose.head_rot[2]);
    let pel = pose.pelvis;
    // optional proportion multipliers (default 1.0 = human): torso length, leg and arm length, shoulder/hip span
    let tm = pose.torso_mul;
    let lm = pose.leg_mul;
    let am = pose.arm_mul;
    let sm = pose.span_mul;
    let chest = pel + rp * (v(0.0, 0.0, 3.0 * tm) * s) + rc * (v(0.0, 0.0, 2.7 * tm) * s);
    let neck = chest + rc * (v(0.0, 0.15, 3.3 * tm) * s);
    let hs = s * pose.head_scale;
    let head = neck + rh * v(0.0, -0.15, 0.55 * s + 2.05 * hs); // cranium centre
    let zero = [V3::default(); 2];
    let mut j = Joints {
        s,
        hs,
        rp,
        rc,
        rh,
        pelvis: pel,
        chest,
        neck,
        head,
        crown: head + rh * (v(0.0, 0.2, 2.35) * hs),
        hip: zero,
        knee: zero,
        ankle: zero,
        sh: zero,
        elbow: zero,
        wrist: zero,
        hand: zero,
        toe: pose.toe.map(V3::unit),
    };
    for (i, sx) in [-1.0, 1.0].into_iter().enumerate() {
        let hip = pel + rp * (v(sx * 1.85 * sm, 0.0, -0.55) * s);
        let [knee, ankle] = two_bone(hip, pose.ankle[i], 7.3 * s * lm, 7.1 * s * lm, pose.knee_pole[i]);
        let sh = chest + rc * (v(sx * 4.05 * sm, 0.15, 2.35 * tm) * s);
        let [elbow, hand] = two_bone(sh, pose.hand[i], 5.4 * s * am, 5.4 * s * am, pose.elbow_pole[i]);
        let wrist = elbow + (hand - elbow) * (4.6 / 5.4);
        (j.hip[i], j.knee[i], j.ankle[i]) = (hip, knee, ankle);
        (j.sh[i], j.elbow[i], j.wrist[i], j.hand[i]) = (sh, elbow, wrist, hand);
    }
    j
}

/// Clothed torso (shirt / jerkin silhouette), neck.
pub fn torso_ops(j: &Joints, belly: f64, chest_mul: f64) -> Vec<Op> {
    let s = j.s;
    let pp = |q: V3| j.pelvis + j.rp * (q * s);
    let pc = |q: V3| j.chest + j.rc * (q * s);
    let ep = |q: V3, r: V3, k: f64| add(Ellipsoid(pp(q), r * s, j.rp), k);
    let ec = |q: V3, r: V3, k: f64| add(Ellipsoid(pc(q), r * s, j.rc), k);
    let cm = chest_mul;
    let mut ops = vec![
        ep(v(0.0, 0.1, 0.1), v(3.05, 2.15, 2.0), 0.0),
        ep(v(0.0, 0.0, 2.6), v(2.75 + 0.3 * belly, 2.0 + 0.6 * belly, 2.3), 1.2),
        ec(v(0.0, 0.05, 0.0), v(3.25 * cm, 2.25 * cm, 2.9), 1.4),
        ec(v(0.0, 0.3, 1.9), v(4.0 * cm, 1.95, 1.45), 1.0),
        ec(v(0.0, 0.7, 0.6), v(2.6, 1.7, 2.2), 1.0),
    ]; // hips; abdomen; ribcage; shoulder girdle / trapezius; upper back
    for sx in [-1.0, 1.0] {
        ops.push(ec(v(sx * 1.45, -1.25, 0.6), v(1.5 * cm, 1.05, 1.25), 0.8)); // pectorals
        ops.push(ep(v(sx * 1.35, 1.1, -0.55), v(1.55, 1.25, 1.5), 0.7)); // buttocks
        ops.push(add(Sphere(j.sh[usize::from(sx > 0.0)], 1.42 * s), 0.9)); // deltoids
    }
    ops.push(add(Cone(pc(v(0.0, 0.35, 2.4)), j.neck + j.rh * (v(0.0, 0.05, 1.1) * s), 1.12 * s, 1.0 * s), 0.6));
    ops
}

pub fn arm_ops(j: &Joints, sx: f64, sleeve: f64, bare_forearm: bool) -> Vec<Op> {
    let s = j.s;
    let (sh, el, wr) = (j.sh[usize::from(sx > 0.0)], j.elbow[usize::from(sx > 0.0)], j.wrist[usize::from(sx > 0.0)]);
    let rf = if bare_forearm { 0.62 } else { 0.74 };
    vec![
        add(Cone(sh, el, 1.13 * s * sleeve, 0.88 * s * sleeve), 0.5),
        add(Sphere(el, 0.9 * s * sleeve), 0.4),
        add(Ellipsoid(sh + (el - sh) * 0.42, v(1.05, 1.05, 1.6) * s * sleeve, basis(el - sh, v(0.0, 0.0, 1.0))), 0.4),
        add(Cone(el, wr, 0.86 * s * sleeve, rf * s), 0.35),
        add(Ellipsoid(el + (wr - el) * 0.3, v(0.9, 0.9, 1.45) * s * sleeve, basis(wr - el, v(0.0, 0.0, 1.0))), 0.35),
    ] // biceps; forearm muscle
}

pub fn leg_ops(j: &Joints, sx: f64, trouser: f64) -> Vec<Op> {
    let s = j.s;
    let (hp, kn, an) = (j.hip[usize::from(sx > 0.0)], j.knee[usize::from(sx > 0.0)], j.ankle[usize::from(sx > 0.0)]);
    vec![
        add(Cone(hp, kn, 1.72 * s * trouser, 1.12 * s * trouser), 0.6),
        add(Ellipsoid(hp + (kn - hp) * 0.35, v(1.6, 1.6, 2.6) * s * trouser, basis(kn - hp, v(0.0, -1.0, 0.0))), 0.6),
        add(Sphere(kn, 1.02 * s * trouser), 0.5),
        add(Cone(kn, an, 1.1 * s * trouser, 0.78 * s), 0.4),
        add(
            Ellipsoid(kn + (an - kn) * 0.3 + v(0.0, 0.25, 0.0) * s, v(1.05, 1.1, 1.9) * s * trouser, basis(an - kn, v(0.0, -1.0, 0.0))),
            0.5,
        ),
    ] // thigh; calf
}

/// Boot: shaft from the ankle to `top` of the shin, turned-down cuff, foot with sole and heel.
/// ground: Z of the sole bottom. Returns (body ops, detail ops).
pub fn boot_ops(j: &Joints, sx: f64, cuff: bool, top: f64, ground: Option<f64>) -> [Vec<Op>; 2] {
    let s = j.s;
    let (kn, an) = (j.knee[usize::from(sx > 0.0)], j.ankle[usize::from(sx > 0.0)]);
    let f = j.toe[usize::from(sx > 0.0)];
    let f = v(f[0], f[1], 0.0).unit();
    let side = f.cross(v(0.0, 0.0, 1.0));
    let g = ground.map_or(an[2] - 1.35 * s, |ground| ground);
    let tp = an + (kn - an) * top;
    let mut body = vec![add(Cone(an, tp, 0.92 * s, 1.08 * s), 0.25)];
    let mut det = Vec::new();
    if cuff {
        body.push(add(Cone(tp - (tp - an) * 0.12, tp + (tp - an) * 0.06, 1.3 * s, 1.36 * s), 0.12));
    }
    let m = basis(v(0.0, 0.0, 1.0), f); // columns: side, forward, up
    let foot_c = v(an[0], an[1], g) + f * 1.05 * s;
    body.push(add(Ellipsoid(foot_c + v(0.0, 0.0, 0.75 * s), v(0.98, 2.3, 0.85) * s, m), 0.5));
    body.push(add(Ellipsoid(foot_c + f * 1.55 * s + v(0.0, 0.0, 0.5 * s), v(0.92, 0.95, 0.55) * s, m), 0.4)); // toe box
    body.push(add(Ellipsoid(an + v(0.0, 0.0, -0.3) * s - f * 0.35 * s, v(0.95, 0.95, 0.9) * s, m), 0.3)); // heel

    // sole and heel block: a slab below the foot
    let sole_c = foot_c + v(0.0, 0.0, 0.18 * s);
    body.push(add(Ellipsoid(sole_c + f * 0.2 * s, v(1.05, 2.55, 0.32) * s, m), 0.1));
    // sole welt groove and heel line
    det.push(sub(
        Cone(sole_c + f * 2.3 * s + v(0.0, 0.0, 0.32 * s), sole_c - f * 1.6 * s + v(0.0, 0.0, 0.32 * s), 0.07 * s, 0.07 * s),
        0.05,
    ));
    for k in 0..3 {
        // creases at the ankle
        let c0 = an + (tp - an) * (0.08 + 0.12 * k as f64);
        det.push(sub(Cone(c0 - side * 0.9 * s - f * 0.1, c0 + f * 0.95 * s, 0.07 * s, 0.07 * s), 0.05));
    }
    [body, det]
}

/// Head in the head frame: (body ops, detail ops). `hair`: a cap of short hair.
pub fn head_ops(cfg: &Cfg, j: &Joints, ears: bool, hair: bool, jaw: f64, masked: bool) -> (Vec<Op>, Vec<Op>) {
    head_at(cfg, j.head, j.rh, j.hs, ears, hair, jaw, masked)
}

/// Head of size s at c, turned by rm. Returns (body, detail) ops.
#[allow(clippy::too_many_arguments)]
pub fn head_at(cfg: &Cfg, c: V3, rm: M3, s: f64, ears: bool, hair: bool, jaw: f64, masked: bool) -> (Vec<Op>, Vec<Op>) {
    let p = |q: V3| c + rm * (q * s);
    let e = |q: V3, r: V3, rr: Option<M3>| Ellipsoid(p(q), r * s, rr.map_or(rm, |rr| rm * rr));
    let mut body = vec![
        add(e(v(0.0, 0.2, 0.1), v(1.95, 2.25, 2.25), None), 0.0),
        add(e(v(0.0, -0.7, -1.1), v(1.55 * jaw, 1.5, 1.55), None), 0.6),
        add(Sphere(p(v(0.0, -1.72, -1.85)), 0.72 * s), 0.45),
        add(e(v(0.0, -1.95, 0.4), v(1.3, 0.38, 0.3), None), 0.35),
    ]; // cranium; jaw / face; chin; brow ridge
    for sx in [-1.0, 1.0] {
        body.push(add(e(v(sx * 0.95, -1.7, -0.4), v(0.55, 0.5, 0.38), None), 0.3)); // cheekbones
        body.push(add(e(v(sx * 1.15, -0.9, -1.75), v(0.45, 0.9, 0.5), None), 0.4));
        // jaw angle
    }
    let mut det = Vec::new();
    det.push(add(
        Cone(p(v(0.0, -2.18, 0.15)), p(v(0.0, if masked { -2.5 } else { -2.62 }, if masked { -0.45 } else { -0.75 })), 0.24 * s, 0.33 * s),
        0.18,
    )); // nose (only its bridge shows above a mask)
    for sx in [-1.0, 1.0] {
        if !masked {
            det.push(add(Sphere(p(v(sx * 0.3, -2.38, -0.78)), 0.22 * s), 0.12));
            // nostril wings
        }
        det.push(sub(Sphere(p(v(sx * 0.6, -2.22, -0.02)), 0.36 * s), 0.14)); // eye sockets
        det.push(add(Sphere(p(v(sx * 0.6, -1.98, -0.06)), 0.26 * s), 0.04)); // eyeballs
        det.push(add(e(v(sx * 0.6, -2.05, 0.13), v(0.34, 0.18, 0.1), None), 0.08)); // upper lids
        if ears {
            det.push(add(e(v(sx * 1.98, 0.25, -0.35), v(cfg.pick(0.3, 0.45), 0.52, 0.78), Some(rot(0.0, 0.0, -sx * 18.0))), 0.15));
            det.push(sub(Sphere(p(v(sx * 2.32, 0.15, -0.35)), 0.25 * s), 0.08));
        }
    }
    if !masked {
        det.push(add(e(v(0.0, -2.17, -1.5), v(0.56, 0.2, 0.17), None), 0.1)); // lips
        det.push(sub(Cone(p(v(-0.5, -2.36, -1.5)), p(v(0.5, -2.36, -1.5)), 0.08 * s, 0.08 * s), 0.05));
        // mouth line
    }
    if hair {
        body.push(add(e(v(0.0, 0.45, 0.55), v(2.05, 2.25, 2.05), None), 0.3));
    }
    (body, det)
}

/// Fist gripping a haft of radius rh along `axis` (thumb end toward +axis) at c; back of the hand
/// toward `back`. Returns (body, detail) ops.
pub fn fist_ops(cfg: &Cfg, c: V3, axis: V3, back: V3, s: f64, _rh: f64) -> [Vec<Op>; 2] {
    let ax = axis.unit();
    let bk = (back - ax * back.dot(ax)).unit();
    let fw = ax.cross(bk); // finger-tip side
    let body = vec![add(Ellipsoid(c + bk * 0.35 * s, v(1.02, 0.78, 1.0) * s, M3([fw, bk, ax])), 0.25 * s)];
    let mut det = Vec::new();
    for i in 0..4 {
        let z = (-0.68 + 0.45 * i as f64) * s;
        det.push(add(Sphere(c + ax * z + bk * 0.78 * s + fw * 0.45 * s, cfg.r_feature(0.27 * s)), 0.12 * s)); // knuckles
        det.push(add(
            Cone(
                c + ax * z + fw * 0.85 * s + bk * 0.2 * s,
                c + ax * z + fw * 0.55 * s - bk * 0.6 * s,
                cfg.r_feature(0.27 * s),
                cfg.r_feature(0.27 * s),
            ),
            0.1 * s,
        )); // curled fingers
    }
    for i in 0..3 {
        let z = (-0.455 + 0.45 * i as f64) * s;
        det.push(sub(
            Cone(c + ax * z + fw * 1.05 * s + bk * 0.5 * s, c + ax * z + fw * 0.8 * s - bk * 0.75 * s, 0.06 * s, 0.06 * s),
            0.04 * s,
        ));
    }
    det.push(add(
        Cone(
            c + ax * 0.75 * s + bk * 0.4 * s - fw * 0.55 * s,
            c + ax * 0.75 * s - bk * 0.45 * s + fw * 0.35 * s,
            cfg.r_feature(0.3 * s),
            cfg.r_feature(0.25 * s),
        ),
        0.12 * s,
    )); // thumb wrapped over the fingers
    [body, det]
}

/// Dagger whose grip centre is c; blade along +axis; `flat`: blade face normal. Returns ops.
pub fn dagger_ops(cfg: &Cfg, c: V3, axis: V3, flat: V3, blade: f64, s: f64, guard: bool) -> Vec<Op> {
    let ax = axis.unit();
    let nn = (flat - ax * flat.dot(ax)).unit();
    let wd = nn.cross(ax);
    let rh = cfg.r_haft(0.45);
    let t = cfg.pick(0.66, 1.15);
    let g0 = c + ax * 1.0 * s;
    let tip = g0 + ax * blade * s;
    let pts = vec![g0 + ax * 0.1, g0 + ax * blade * 0.35 * s, g0 + ax * blade * 0.75 * s, tip];
    let wmin = cfg.pick(0.0, 0.55); // FDM: blade at least 1.1 mm wide
    let hw = vec![(0.42 * s).max(wmin), (0.4 * s).max(wmin), (0.3 * s).max(wmin), 0.0];
    let mut ops = vec![add(Cone(c - ax * 1.0 * s, g0, rh * 0.95, rh), 0.0), add(Blade::new(&pts, &hw, t, nn, None), 0.05)]; // grip
    if guard {
        ops.push(add(Cone(g0 - wd * 0.95 * s, g0 + wd * 0.95 * s, cfg.r_feature(0.3) * s, cfg.r_feature(0.3) * s), 0.08));
        for sgn in [-1.0, 1.0] {
            ops.push(add(Sphere(g0 + wd * sgn * 0.98 * s, cfg.r_feature(0.36) * s), 0.06));
        }
    }
    ops.push(add(Sphere(c - ax * 1.15 * s, 0.5 * s), 0.08)); // pommel

    // central ridge on both faces
    for sg in [-1.0, 1.0] {
        ops.push(add(
            Cone(
                g0 + ax * 0.2 * s + nn * sg * (t * 0.5 - 0.05),
                g0 + ax * blade * 0.8 * s + nn * sg * (t * 0.5 - 0.05),
                0.09 * s,
                0.05 * s,
            ),
            0.05,
        ));
    }
    ops
}

/// Helical leather wrap on a grip (applied directly to the field).
pub fn grip_wrap(f: &mut Field, c: V3, axis: V3, length: f64, rh: f64, turns: f64, s: f64) {
    let ax = axis.unit();
    let u = ax.cross(v(0.3, 0.5, 0.8)).unit();
    let vv = ax.cross(u);
    let n = 40;
    for i in 0..n {
        let t = i as f64 / (n as f64 - 1.0);
        let a = t * 2.0 * PI * turns;
        let p = c + ax * (t - 0.5) * length + (u * a.cos() + vv * a.sin()) * rh;
        f.add(Sphere(p, 0.13 * s), 0.05);
    }
}

/// Frames, joints and centers of a posed figure. Pairs are (right, left).
pub struct Joints {
    pub s: f64,
    pub hs: f64,
    pub rp: M3,
    pub rc: M3,
    pub rh: M3,
    pub pelvis: V3,
    pub chest: V3,
    pub neck: V3,
    pub head: V3,
    pub crown: V3,
    pub hip: [V3; 2],
    pub knee: [V3; 2],
    pub ankle: [V3; 2],
    pub sh: [V3; 2],
    pub elbow: [V3; 2],
    pub wrist: [V3; 2],
    pub hand: [V3; 2],
    pub toe: [V3; 2],
}

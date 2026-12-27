//! Human figures: a pose, the joints solved from it, and the clothed body on them. From `detailed/human.py`.
use crate::geom::{basis, linspace, rot, v, Pair, M3, V3};
use crate::kits::limbs::chain_even;
use crate::kits::prims::{Inter, Plane, Union};
use crate::sdf::{add, cuts, rod, sub, Cone, Cuboid, Ellipsoid, Field, Op, Prim, Sphere};
use crate::Cfg;
use std::f64::consts::PI;

/// Where a figure's joints go; the elbows and knees follow. Rotations are X, Y, Z in degrees, each relative to the part
/// below it; the poles are the directions elbows and knees bend to. Lengths of torso, legs, arms and the span of
/// shoulders and hips can be multiplied (1 = human).
#[derive(Clone, Copy)]
pub struct Pose {
    pub scale: f64,
    pub pelvis: V3,
    pub pelvis_rot: V3,
    pub chest_rot: V3,
    pub head_rot: V3,
    pub torso_mul: f64,
    pub leg_mul: f64,
    pub arm_mul: f64,
    pub span_mul: f64,
    pub head_scale: f64,
    pub ankle: Pair<V3>,
    pub toe: Pair<V3>,
    pub knee_pole: Pair<V3>,
    pub hand: Pair<V3>,
    pub elbow_pole: Pair<V3>,
}

impl Default for Pose {
    fn default() -> Pose {
        let o = V3::splat(0.0);
        let sides = |f: fn(f64) -> V3| Pair([f(-1.0), f(1.0)]);
        Pose {
            scale: 1.0,
            pelvis: o,
            pelvis_rot: o,
            chest_rot: o,
            head_rot: o,
            torso_mul: 1.0,
            leg_mul: 1.0,
            arm_mul: 1.0,
            span_mul: 1.0,
            head_scale: 1.14,
            ankle: Pair([o; 2]),
            toe: sides(|sx| v(0.25 * sx, -1.0, 0.0)),
            knee_pole: sides(|sx| v(0.15 * sx, -1.0, 0.0)),
            hand: Pair([o; 2]),
            elbow_pole: sides(|sx| v(0.4 * sx, 0.6, -0.6)),
        }
    }
}

/// Joints and frames of a posed figure (`J`): scale of the body and of the head, rotations of pelvis, chest and head.
#[derive(Clone, Copy)]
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
    pub hip: Pair<V3>,
    pub knee: Pair<V3>,
    pub ankle: Pair<V3>,
    pub sh: Pair<V3>,
    pub elbow: Pair<V3>,
    pub wrist: Pair<V3>,
    pub hand: Pair<V3>,
    pub toe: Pair<V3>,
}

impl Joints {
    /// World point of a point in head units (`P` of the Python head builders).
    pub fn on_head(&self, q: V3) -> V3 {
        self.head + self.rh * (q * self.hs)
    }
}

/// Middle joint of a two-bone chain from root to target (clamped to reach), bending toward pole.
pub fn two_bone(root: V3, target: V3, l1: f64, l2: f64, pole: V3) -> (V3, V3) {
    let (r, t) = (root, target);
    let d = t - r;
    let l = d.len();
    let dirv = d / l;
    let l = l.min(0.999 * (l1 + l2));
    let a = (l1 * l1 - l2 * l2 + l * l) / (2.0 * l);
    let hgt = (l1 * l1 - a * a).max(0.0).sqrt();
    let p = pole;
    let p = (p - dirv * p.dot(dirv)).unit();
    (r + dirv * a + p * hgt, r + dirv * l)
}

/// Points on the field surface around `axis` through `center` (rays perpendicular to the axis,
/// starting at angle `ref`), pushed out by `out`; returns the point list (closed if arc is None).
pub fn surface_ring(f: &Field, center: V3, axis: V3, ref_: V3, n: usize, out: f64, t_max: f64, arc: Option<(f64, f64)>) -> Vec<V3> {
    let ax = axis.unit();
    let u = (ref_ - ax * ref_.dot(ax)).unit();
    let vv = ax.cross(u);
    let (a0, a1) = arc.unwrap_or((0.0, 2.0 * PI * (n as f64 - 1.0) / n as f64));
    let mut pts = Vec::new();
    for a in linspace(a0, a1, n) {
        let d = u * a.cos() + vv * a.sin();
        if let Some(p) = f.surface_point(center, d, t_max) {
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
        f.add(Cuboid(m, v(0.5 * width, 0.5 * thick, 0.5 * l + 0.06), (0.45 * thick).min(0.12), basis(b - a, m - center)), k);
    }
}

/// Fold grooves round a sleeve or trouser leg near the joint a, on the inner side of the bend.
pub fn sleeve_folds(f: &mut Field, a: V3, b: V3, r: f64, n: usize, s: f64, side: V3) {
    let ax = (b - a).unit();
    let m = basis(ax, side);
    for i in 0..n {
        let c = a + ax * (0.45 + 0.42 * (i as f64)) * s;
        let from = PI / 2.0 + if i % 2 == 1 { 0.3 } else { -0.2 };
        let pts = linspace(from - 1.0, from + 1.0, 6)
            .map(|t| c + (m.0[0] * t.cos() + m.0[1] * t.sin()) * r + ax * 0.12 * (2.0 * t + i as f64).sin() * s)
            .collect::<Vec<_>>();
        for (p0, p1) in pts.windows(2).map(|w| (w[0], w[1])) {
            f.sub(rod(p0, p1, 0.085 * s), 0.06 * s);
        }
    }
}

pub fn add_ring(f: &mut Field, pts: &[V3], r: f64, closed: bool, k: f64) {
    let mut seq = pts.to_vec();
    if closed && pts.len() > 2 {
        seq.push(pts[0]);
    }
    for (a, b) in seq.windows(2).map(|w| (w[0], w[1])) {
        f.add(rod(a, b, r), k);
    }
}

/// Frames and joints for a pose dict. Returns J.
pub fn solve_pose(pose: &Pose) -> Joints {
    let s = pose.scale;
    let rp = rot(pose.pelvis_rot[0], pose.pelvis_rot[1], pose.pelvis_rot[2]);
    let rc = rp * rot(pose.chest_rot[0], pose.chest_rot[1], pose.chest_rot[2]);
    let rh = rc * rot(pose.head_rot[0], pose.head_rot[1], pose.head_rot[2]);
    let pel = pose.pelvis;
    // optional proportion multipliers (default 1.0 = human): torso length, leg and arm length, shoulder/hip span
    let (tm, lm, am, sm) = (pose.torso_mul, pose.leg_mul, pose.arm_mul, pose.span_mul);
    let chest = pel + rp * (v(0.0, 0.0, 3.0 * tm) * s) + rc * (v(0.0, 0.0, 2.7 * tm) * s);
    let neck = chest + rc * (v(0.0, 0.15, 3.3 * tm) * s);
    let hs = s * pose.head_scale;
    let head = neck + rh * v(0.0, -0.15, 0.55 * s + 2.05 * hs); // cranium centre
    let crown = head + rh * (v(0.0, 0.2, 2.35) * hs);
    let none = Pair([V3::splat(0.0); 2]);
    let mut jt = Joints {
        s,
        hs,
        rp,
        rc,
        rh,
        pelvis: pel,
        chest,
        neck,
        head,
        crown,
        hip: none,
        knee: none,
        ankle: none,
        sh: none,
        elbow: none,
        wrist: none,
        hand: none,
        toe: none,
    };
    for sx in [-1.0, 1.0] {
        let hip = pel + rp * (v(sx * 1.85 * sm, 0.0, -0.55) * s);
        let ankle = pose.ankle[sx];
        let pole = pose.knee_pole[sx];
        let (knee, ankle2) = two_bone(hip, ankle, 7.3 * s * lm, 7.1 * s * lm, pole);
        let sh = chest + rc * (v(sx * 4.05 * sm, 0.15, 2.35 * tm) * s);
        let hand = pose.hand[sx];
        let epole = pose.elbow_pole[sx];
        let (elbow, hand2) = two_bone(sh, hand, 5.4 * s * am, 5.4 * s * am, epole);
        let wrist = elbow + (hand2 - elbow) * (4.6 / 5.4);
        for (joint, at) in [
            (&mut jt.hip, hip),
            (&mut jt.knee, knee),
            (&mut jt.ankle, ankle2),
            (&mut jt.sh, sh),
            (&mut jt.elbow, elbow),
            (&mut jt.wrist, wrist),
            (&mut jt.hand, hand2),
            (&mut jt.toe, pose.toe[sx].unit()),
        ] {
            joint[sx] = at;
        }
    }
    jt
}

/// Clothed torso (shirt / jerkin silhouette), neck.
pub fn torso_ops(jt: &Joints, belly: f64, chest_mul: f64) -> Vec<Op> {
    let s = jt.s;
    let pp = |q: V3| jt.pelvis + jt.rp * (q * s);
    let pc = |q: V3| jt.chest + jt.rc * (q * s);
    let ep = |q: V3, r: V3, k: f64| add(Ellipsoid(pp(q), r * s, jt.rp), k);
    let ec = |q: V3, r: V3, k: f64| add(Ellipsoid(pc(q), r * s, jt.rc), k);
    let cm = chest_mul;
    let mut ops = vec![
        ep(v(0.0, 0.1, 0.1), v(3.05, 2.15, 2.0), 0.0),                            // hips
        ep(v(0.0, 0.0, 2.6), v(2.75 + 0.3 * belly, 2.0 + 0.6 * belly, 2.3), 1.2), // abdomen
        ec(v(0.0, 0.05, 0.0), v(3.25 * cm, 2.25 * cm, 2.9), 1.4),                 // ribcage
        ec(v(0.0, 0.3, 1.9), v(4.0 * cm, 1.95, 1.45), 1.0),                       // shoulder girdle / trapezius
        ec(v(0.0, 0.7, 0.6), v(2.6, 1.7, 2.2), 1.0),                              // upper back
    ];
    for sx in [-1.0, 1.0] {
        ops.push(ec(v(sx * 1.45, -1.25, 0.6), v(1.5 * cm, 1.05, 1.25), 0.8)); // pectorals
        ops.push(ep(v(sx * 1.35, 1.1, -0.55), v(1.55, 1.25, 1.5), 0.7)); // buttocks
        ops.push(add(Sphere(jt.sh[sx], 1.42 * s), 0.9)); // deltoids
    }
    ops.push(add(Cone(pc(v(0.0, 0.35, 2.4)), jt.neck + jt.rh * (v(0.0, 0.05, 1.1) * s), 1.12 * s, 1.0 * s), 0.6));
    ops
}

pub fn arm_ops(jt: &Joints, sx: f64, sleeve: f64, bare_forearm: bool) -> Vec<Op> {
    let s = jt.s;
    let (sh, el, wr) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx]);
    let rf = if bare_forearm { 0.62 } else { 0.74 };
    vec![
        add(Cone(sh, el, 1.13 * s * sleeve, 0.88 * s * sleeve), 0.5),
        add(Sphere(el, 0.9 * s * sleeve), 0.4),
        add(Ellipsoid(sh + (el - sh) * 0.42, v(1.05, 1.05, 1.6) * s * sleeve, basis(el - sh, v(0.0, 0.0, 1.0))), 0.4), // biceps
        add(Cone(el, wr, 0.86 * s * sleeve, rf * s), 0.35),
        add(Ellipsoid(el + (wr - el) * 0.3, v(0.9, 0.9, 1.45) * s * sleeve, basis(wr - el, v(0.0, 0.0, 1.0))), 0.35), // forearm muscle
    ]
}

pub fn leg_ops(jt: &Joints, sx: f64, trouser: f64) -> Vec<Op> {
    let s = jt.s;
    let (hp, kn, an) = (jt.hip[sx], jt.knee[sx], jt.ankle[sx]);
    vec![
        add(Cone(hp, kn, 1.72 * s * trouser, 1.12 * s * trouser), 0.6),
        add(Ellipsoid(hp + (kn - hp) * 0.35, v(1.6, 1.6, 2.6) * s * trouser, basis(kn - hp, v(0.0, -1.0, 0.0))), 0.6), // thigh
        add(Sphere(kn, 1.02 * s * trouser), 0.5),
        add(Cone(kn, an, 1.1 * s * trouser, 0.78 * s), 0.4),
        add(
            Ellipsoid(
                kn + (an - kn) * 0.3 + jt.toe[sx].unit() * 0.0 + v(0.0, 0.25, 0.0) * s,
                v(1.05, 1.1, 1.9) * s * trouser,
                basis(an - kn, v(0.0, -1.0, 0.0)),
            ),
            0.5,
        ), // calf
    ]
}

/// Boot: shaft from the ankle to `top` of the shin, turned-down cuff, foot with sole and heel.
/// ground: Z of the sole bottom. Returns (body ops, detail ops).
pub fn boot_ops(jt: &Joints, sx: f64, cuff: bool, top: f64, ground: f64) -> (Vec<Op>, Vec<Op>) {
    let s = jt.s;
    let (kn, an) = (jt.knee[sx], jt.ankle[sx]);
    let f = jt.toe[sx];
    let f = v(f[0], f[1], 0.0).unit();
    let side = f.cross(v(0.0, 0.0, 1.0));
    let g = ground;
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
                                                                                                              // heel
    body.push(add(Ellipsoid(an + v(0.0, 0.0, -0.3) * s - f * 0.35 * s, v(0.95, 0.95, 0.9) * s, m), 0.3));
    // sole and heel block: a slab below the foot
    let sole_c = foot_c + v(0.0, 0.0, 0.18 * s);
    body.push(add(Ellipsoid(sole_c + f * 0.2 * s, v(1.05, 2.55, 0.32) * s, m), 0.1));
    // sole welt groove and heel line
    det.push(sub(rod(sole_c + f * 2.3 * s + v(0.0, 0.0, 0.32 * s), sole_c - f * 1.6 * s + v(0.0, 0.0, 0.32 * s), 0.07 * s), 0.05));
    // creases at the ankle
    for k in 0..3 {
        let c0 = an + (tp - an) * (0.08 + 0.12 * (k as f64));
        det.push(sub(rod(c0 - side * 0.9 * s - f * 0.1, c0 + f * 0.95 * s, 0.07 * s), 0.05));
    }
    (body, det)
}

/// Head in the head frame. Returns (body ops, detail ops, P) with P(local) -> world.
pub fn head_ops(cfg: &Cfg, jt: &Joints, ears: bool, hair: bool, jaw: f64, masked: bool) -> (Vec<Op>, Vec<Op>) {
    let s = jt.hs;
    let (c, r0) = (jt.head, jt.rh);
    let p = |q: V3| c + r0 * (q * s);
    let e = |q: V3, r: V3, rr: M3| Ellipsoid(p(q), r * s, r0 * rr);
    let mut body = vec![
        add(e(v(0.0, 0.2, 0.1), v(1.95, 2.25, 2.25), M3::ID), 0.0),        // cranium
        add(e(v(0.0, -0.7, -1.1), v(1.55 * jaw, 1.5, 1.55), M3::ID), 0.6), // jaw / face
        add(Sphere(p(v(0.0, -1.72, -1.85)), 0.72 * s), 0.45),              // chin
        add(e(v(0.0, -1.95, 0.4), v(1.3, 0.38, 0.3), M3::ID), 0.35),       // brow ridge
    ];
    for sx in [-1.0, 1.0] {
        body.push(add(e(v(sx * 0.95, -1.7, -0.4), v(0.55, 0.5, 0.38), M3::ID), 0.3)); // cheekbones
        body.push(add(e(v(sx * 1.15, -0.9, -1.75), v(0.45, 0.9, 0.5), M3::ID), 0.4));
        // jaw angle
    }
    let mut det = Vec::new();
    // nose (only its bridge shows above a mask)
    det.push(add(
        Cone(p(v(0.0, -2.18, 0.15)), p(v(0.0, if masked { -2.5 } else { -2.62 }, if masked { -0.45 } else { -0.75 })), 0.24 * s, 0.33 * s),
        0.18,
    ));
    for sx in [-1.0, 1.0] {
        if !masked {
            det.push(add(Sphere(p(v(sx * 0.3, -2.38, -0.78)), 0.22 * s), 0.12));
            // nostril wings
        }
        det.push(sub(Sphere(p(v(sx * 0.6, -2.22, -0.02)), 0.36 * s), 0.14)); // eye sockets
        det.push(add(Sphere(p(v(sx * 0.6, -1.98, -0.06)), 0.26 * s), 0.04)); // eyeballs
        det.push(add(e(v(sx * 0.6, -2.05, 0.13), v(0.34, 0.18, 0.1), M3::ID), 0.08)); // upper lids
        if ears {
            det.push(add(e(v(sx * 1.98, 0.25, -0.35), v(cfg.pick(0.3, 0.45), 0.52, 0.78), rot(0.0, 0.0, -sx * 18.0)), 0.15));
            det.push(sub(Sphere(p(v(sx * 2.32, 0.15, -0.35)), 0.25 * s), 0.08));
        }
    }
    if !masked {
        det.push(add(e(v(0.0, -2.17, -1.5), v(0.56, 0.2, 0.17), M3::ID), 0.1)); // lips
        det.push(sub(rod(p(v(-0.5, -2.36, -1.5)), p(v(0.5, -2.36, -1.5)), 0.08 * s), 0.05));
        // mouth line
    }
    if hair {
        body.push(add(e(v(0.0, 0.45, 0.55), v(2.05, 2.25, 2.05), M3::ID), 0.3));
    }
    (body, det)
}

/// Cloth mask over the lower face (use with head_ops(masked=True)): from just under the eyes, over
/// the nose, round the jaw to the ears and down to the neck; a rolled top hem and draping folds.
pub fn mask_ops(jt: &Joints, top: f64, folds: usize) -> (Vec<Op>, Vec<Op>) {
    let (s, r0) = (jt.hs, jt.rh);
    let p = |q: V3| jt.on_head(q);
    let e = |q: V3, r: V3| -> Box<dyn Prim> { Box::new(Ellipsoid(p(q), r * s, r0)) };
    let up = r0 * v(0.0, 0.0, 1.0);
    let fwd = r0 * v(0.0, -1.0, 0.0);
    let (cy, rr) = (-0.68, 1.9);
    let cloth = Union(
        vec![
            e(v(0.0, cy, -1.15), v(1.9, rr, 1.8)),
            e(v(0.0, -2.4, -0.62), v(0.62, 0.55, 0.62)), // over the nose
            e(v(0.0, -0.1, -2.6), v(1.6, 1.6, 1.1)),
        ],
        0.45 * s,
    );
    let nrm = up + fwd * 0.1; // the hem dips toward the front, under the eyes
    let top_p = p(v(0.0, 0.0, top));
    let mut ops = vec![add(Inter(cloth, Plane(top_p, nrm.unit()), 0.05 * s), 0.08 * s)];
    let hem = Inter(
        Inter(
            Union(vec![e(v(0.0, cy, -1.15), v(2.0, rr + 0.12, 1.9)), e(v(0.0, -2.4, -0.62), v(0.72, 0.66, 0.72))], 0.45 * s),
            Plane(top_p, nrm.unit()),
            0.04 * s,
        ),
        Plane(top_p - nrm.unit() * 0.32 * s, -nrm.unit()),
        0.04 * s,
    );
    ops.push(add(hem, 0.05 * s));
    let mut det = Vec::new();
    // sagging folds under the nose, following the cloth round the face
    for k in 0..folds {
        let z = top - 0.75 - 0.5 * (k as f64);
        let mut pts = Vec::new();
        for a in linspace(-1.05, 1.05, 9) {
            let sag = 0.18 * (a * 1.4).cos() * (1.0 + 0.4 * (k as f64));
            pts.push(p(v(a.sin() * 1.92, cy - a.cos() * (rr + 0.04), z - sag)));
        }
        det.extend(cuts(chain_even(&pts, 0.09 * s, 0.05 * s)));
    }
    (ops, det)
}

/// Fist gripping a haft along `axis` (thumb end toward +axis) at c; back of the hand
/// toward `back`. Returns (body, detail) ops.
pub fn fist_ops(cfg: &Cfg, c: V3, axis: V3, back: V3, s: f64) -> (Vec<Op>, Vec<Op>) {
    let ax = axis.unit();
    let bk = (back - ax * back.dot(ax)).unit();
    let fw = ax.cross(bk); // finger-tip side
    let body = vec![add(Ellipsoid(c + bk * 0.35 * s, v(1.02, 0.78, 1.0) * s, M3([fw, bk, ax])), 0.25 * s)];
    let mut det = Vec::new();
    for i in 0..4 {
        let z = (-0.68 + 0.45 * (i as f64)) * s;
        // knuckles
        det.push(add(Sphere(c + ax * z + bk * 0.78 * s + fw * 0.45 * s, cfg.r_feature(0.27 * s)), 0.12 * s));
        // curled fingers
        det.push(add(rod(c + ax * z + fw * 0.85 * s + bk * 0.2 * s, c + ax * z + fw * 0.55 * s - bk * 0.6 * s, cfg.r_feature(0.27 * s)), 0.1 * s));
    }
    for i in 0..3 {
        let z = (-0.455 + 0.45 * (i as f64)) * s;
        det.push(sub(rod(c + ax * z + fw * 1.05 * s + bk * 0.5 * s, c + ax * z + fw * 0.8 * s - bk * 0.75 * s, 0.06 * s), 0.04 * s));
    }
    // thumb wrapped over the fingers
    det.push(add(
        Cone(
            c + ax * 0.75 * s + bk * 0.4 * s - fw * 0.55 * s,
            c + ax * 0.75 * s - bk * 0.45 * s + fw * 0.35 * s,
            cfg.r_feature(0.3 * s),
            cfg.r_feature(0.25 * s),
        ),
        0.12 * s,
    ));
    (body, det)
}

/// Open hand (fingers along fwd, palm facing `palm`).
pub fn open_hand_ops(cfg: &Cfg, c: V3, fwd: V3, palm: V3, s: f64, spread: f64) -> Vec<Op> {
    let f = fwd.unit();
    let pn = (palm - f * palm.dot(f)).unit();
    let sd = pn.cross(f);
    let mut ops = vec![add(Ellipsoid(c, v(0.95, 0.42, 0.9) * s, M3([sd, pn, f])), 0.2 * s)];
    for i in 0..4 {
        let x = (-0.6 + 0.4 * (i as f64)) * s;
        let a = c + sd * x + f * 0.75 * s;
        ops.push(add(Cone(a, a + f * 1.05 * s + sd * x * 0.15 * spread + pn * 0.25 * s, cfg.r_feature(0.22 * s), cfg.r_feature(0.18 * s)), 0.1 * s));
    }
    ops.push(add(Cone(c - sd * 0.75 * s, c - sd * 1.35 * s + f * 0.6 * s + pn * 0.3 * s, 0.26 * s, 0.2 * s), 0.12 * s));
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

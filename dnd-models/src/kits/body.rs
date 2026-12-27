//! The posed human body of `detailed/human.py` and the strung bow of `detailed/folk.py`: so far what the Centaur uses
//! (it has no human legs, so they are not solved).
use super::common::Local;
use super::place::two_bone;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::limbs::chain;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Ring, Sphere};
use crate::Cfg;
use std::f64::consts::PI;

/// Angles in degrees round x, y and z: the chest relative to the pelvis, the head to the chest.
pub struct Pose {
    pub scale: f64,
    pub pelvis: V3,
    pub pelvis_rot: [f64; 3],
    pub chest_rot: [f64; 3],
    pub head_rot: [f64; 3],
    pub head_scale: f64,
    /// Where each hand goes and which way its elbow points: right (-x), then left.
    pub hands: [(V3, V3); 2],
}

pub struct Arm {
    pub shoulder: V3,
    pub elbow: V3,
    pub wrist: V3,
    pub hand: V3,
}

/// Frames in millimetres times the scale, and the joints.
pub struct Body {
    pub s: f64,
    pub pelvis: Local,
    pub chest: Local,
    pub neck: V3,
    pub head: Local,
    pub crown: V3,
    /// Right, then left.
    pub arms: [Arm; 2],
}

impl Pose {
    pub fn solve(&self) -> Body {
        let s = self.scale;
        let turn = |a: [f64; 3]| rot(a[0], a[1], a[2]);
        let rp = turn(self.pelvis_rot);
        let rc = rp * turn(self.chest_rot);
        let rh = rc * turn(self.head_rot);
        let chest = self.pelvis + rp * v(0.0, 0.0, 3.0 * s) + rc * v(0.0, 0.0, 2.7 * s);
        let neck = chest + rc * (v(0.0, 0.15, 3.3) * s);
        let hs = s * self.head_scale;
        let head = Local { c: neck + rh * v(0.0, -0.15, 0.55 * s + 2.05 * hs), r: rh, s: hs };
        let chest = Local { c: chest, r: rc, s };
        let arm = |sx: f64, (hand, pole): (V3, V3)| {
            let shoulder = chest.p(v(sx * 4.05, 0.15, 2.35));
            let (elbow, hand) = two_bone(shoulder, hand, 5.4 * s, 5.4 * s, pole);
            Arm { shoulder, elbow, wrist: elbow + (hand - elbow) * (4.6 / 5.4), hand }
        };
        Body {
            s,
            pelvis: Local { c: self.pelvis, r: rp, s },
            neck,
            crown: head.p(v(0.0, 0.2, 2.35)),
            arms: [arm(-1.0, self.hands[0]), arm(1.0, self.hands[1])],
            chest,
            head,
        }
    }
}

/// Clothed torso and neck.
pub fn torso_ops(b: &Body, belly: f64, chest_mul: f64) -> Vec<Op> {
    let (s, cm) = (b.s, chest_mul);
    let p = |q: V3, r: V3, k: f64| add(b.pelvis.ell(q, r, M3::ID), k);
    let c = |q: V3, r: V3, k: f64| add(b.chest.ell(q, r, M3::ID), k);
    let mut ops = vec![
        p(v(0.0, 0.1, 0.1), v(3.05, 2.15, 2.0), 0.0),                            // hips
        p(v(0.0, 0.0, 2.6), v(2.75 + 0.3 * belly, 2.0 + 0.6 * belly, 2.3), 1.2), // abdomen
        c(v(0.0, 0.05, 0.0), v(3.25 * cm, 2.25 * cm, 2.9), 1.4),                 // ribcage
        c(v(0.0, 0.3, 1.9), v(4.0 * cm, 1.95, 1.45), 1.0),                       // shoulder girdle
        c(v(0.0, 0.7, 0.6), v(2.6, 1.7, 2.2), 1.0),                              // upper back
    ];
    for (sx, arm) in [-1.0, 1.0].into_iter().zip(&b.arms) {
        ops.push(c(v(sx * 1.45, -1.25, 0.6), v(1.5 * cm, 1.05, 1.25), 0.8)); // pectorals
        ops.push(p(v(sx * 1.35, 1.1, -0.55), v(1.55, 1.25, 1.5), 0.7)); // buttocks
        ops.push(add(Sphere(arm.shoulder, 1.42 * s), 0.9)); // deltoids
    }
    ops.push(add(Cone(b.chest.p(v(0.0, 0.35, 2.4)), b.neck + b.head.r * (v(0.0, 0.05, 1.1) * s), 1.12 * s, 1.0 * s), 0.6));
    ops
}

pub fn arm_ops(arm: &Arm, s: f64, sleeve: f64, bare_forearm: bool) -> Vec<Op> {
    let (sh, el, wr) = (arm.shoulder, arm.elbow, arm.wrist);
    let r = s * sleeve;
    vec![
        add(Cone(sh, el, 1.13 * r, 0.88 * r), 0.5),
        add(Sphere(el, 0.9 * r), 0.4),
        add(Ellipsoid(sh + (el - sh) * 0.42, v(1.05, 1.05, 1.6) * r, basis(el - sh, UP)), 0.4), // biceps
        add(Cone(el, wr, 0.86 * r, if bare_forearm { 0.62 } else { 0.74 } * s), 0.35),
        add(Ellipsoid(el + (wr - el) * 0.3, v(0.9, 0.9, 1.45) * r, basis(wr - el, UP)), 0.35), // forearm muscle
    ]
}

/// Head with ears and short hair: body and detail parts.
pub fn head_ops(cfg: &Cfg, b: &Body) -> (Vec<Op>, Vec<Op>) {
    let (l, s) = (&b.head, b.head.s);
    let e = |x: f64, y: f64, z: f64, r: V3| l.ell(v(x, y, z), r, M3::ID);
    let mut body = vec![
        add(e(0.0, 0.2, 0.1, v(1.95, 2.25, 2.25)), 0.0),  // cranium
        add(e(0.0, -0.7, -1.1, v(1.55, 1.5, 1.55)), 0.6), // jaw and face
        add(l.sphere(v(0.0, -1.72, -1.85), 0.72), 0.45),  // chin
        add(e(0.0, -1.95, 0.4, v(1.3, 0.38, 0.3)), 0.35), // brow ridge
    ];
    let mut det = vec![add(l.cone(v(0.0, -2.18, 0.15), v(0.0, -2.62, -0.75), 0.24, 0.33), 0.18)]; // nose
    for sx in [-1.0, 1.0] {
        body.push(add(e(sx * 0.95, -1.7, -0.4, v(0.55, 0.5, 0.38)), 0.3)); // cheekbone
        body.push(add(e(sx * 1.15, -0.9, -1.75, v(0.45, 0.9, 0.5)), 0.4)); // jaw angle
        det.push(add(l.sphere(v(sx * 0.3, -2.38, -0.78), 0.22), 0.12)); // nostril wing
        det.push(sub(l.sphere(v(sx * 0.6, -2.22, -0.02), 0.36), 0.14)); // eye socket
        det.push(add(l.sphere(v(sx * 0.6, -1.98, -0.06), 0.26), 0.04)); // eyeball
        det.push(add(e(sx * 0.6, -2.05, 0.13, v(0.34, 0.18, 0.1)), 0.08)); // upper lid
        let ear = v(cfg.pick(0.3, 0.45), 0.52, 0.78);
        det.push(add(l.ell(v(sx * 1.98, 0.25, -0.35), ear, rot(0.0, 0.0, -sx * 18.0)), 0.15));
        det.push(sub(l.sphere(v(sx * 2.32, 0.15, -0.35), 0.25), 0.08));
    }
    det.push(add(e(0.0, -2.17, -1.5, v(0.56, 0.2, 0.17)), 0.1)); // lips
    det.push(sub(Cone(l.p(v(-0.5, -2.36, -1.5)), l.p(v(0.5, -2.36, -1.5)), 0.08 * s, 0.08 * s), 0.05)); // mouth line
    body.push(add(e(0.0, 0.45, 0.55, v(2.05, 2.25, 2.05)), 0.3)); // hair
    (body, det)
}

/// Fist at c round a haft along `axis` (the thumb toward +axis), the back of the hand toward `back`: body
/// and detail parts.
pub fn fist_ops(cfg: &Cfg, c: V3, axis: V3, back: V3, s: f64) -> (Vec<Op>, Vec<Op>) {
    let rf = |r: f64| cfg.r_feature(r * s);
    let ax = axis.unit();
    let bk = (back - ax * back.dot(ax)).unit();
    let fw = ax.cross(bk); // the side of the fingertips
    let at = |z: f64, f: f64, b: f64| c + (ax * z + fw * f + bk * b) * s;
    let body = vec![add(Ellipsoid(at(0.0, 0.0, 0.35), v(1.02, 0.78, 1.0) * s, M3([fw, bk, ax])), 0.25 * s)];
    let mut det = Vec::new();
    for i in (0..4).map(f64::from) {
        let z = -0.68 + 0.45 * i;
        det.push(add(Sphere(at(z, 0.45, 0.78), rf(0.27)), 0.12 * s)); // knuckle
        det.push(add(Cone(at(z, 0.85, 0.2), at(z, 0.55, -0.6), rf(0.27), rf(0.27)), 0.1 * s));
        // curled finger
    }
    for i in (0..3).map(f64::from) {
        let z = -0.455 + 0.45 * i;
        det.push(sub(Cone(at(z, 1.05, 0.5), at(z, 0.8, -0.75), 0.06 * s, 0.06 * s), 0.04 * s));
    }
    det.push(add(Cone(at(0.75, -0.55, 0.4), at(0.75, 0.35, -0.45), rf(0.3), rf(0.25)), 0.12 * s)); // thumb over them
    (body, det)
}

/// Shortbow with recurved tips, gripped at `grip`, its limbs along `up`, `back` toward the string, which is drawn to
/// `string_to`.
pub fn bow_ops(cfg: &Cfg, grip: V3, up: V3, back: V3, length: f64, s: f64, string_to: V3) -> Vec<Op> {
    let u = up.unit();
    let bk = (back - u * back.dot(u)).unit();
    let mut ops = vec![add(Cone(grip - u * 1.3 * s, grip + u * 1.3 * s, 0.62 * s, 0.62 * s), 0.1)];
    for i in (0..5).map(f64::from) {
        ops.push(add(Ring(grip + u * ((-1.0 + 0.5 * i) * s), u, 0.58 * s, cfg.r_feature(0.12 * s)), 0.04));
        // grip wrap
    }
    let mut tips = Vec::new();
    for sg in [1.0, -1.0] {
        let ts = linspace(0.0, 1.0, 9);
        let pts: Vec<V3> = ts
            .clone()
            .map(|t| {
                let z = sg * (1.1 * s + (length / 2.0 - 1.1 * s) * t);
                // the belly bends away from the string, the tips back toward it
                let off =
                    -1.2 * s * (PI * 0.85 * t).sin() * (1.0 - t) - s * t * t + 1.6 * s * (t - 0.82).max(0.0).powf(1.2) * 3.0;
                grip + u * z + bk * off
            })
            .collect();
        let rs: Vec<f64> = ts.map(|t| cfg.r_haft(0.62 * s * (1.0 - 0.4 * t))).collect();
        ops.extend(chain(&pts, &rs, 0.1));
        ops.push(add(Sphere(pts[8], cfg.r_feature(0.38 * s)), 0.06)); // horn nock
        tips.push(pts[8]);
    }
    let r = cfg.pick(0.34, 0.54);
    ops.extend(tips.into_iter().map(|t| add(Cone(t, string_to, r, r), 0.04)));
    ops
}

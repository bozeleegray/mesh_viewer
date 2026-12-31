//! The clothed human body in a pose (`detailed/human.py`): `Pose` gives the joints, the other functions its parts.
use crate::Cfg;
use crate::geom::{M3, V3, basis, linspace, rot, v};
use crate::kits::limbs::chain_even;
use crate::kits::place::{Union, two_bone};
use crate::kits::prims::{Inter, Plane, Plate};
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Prim, Sphere, add, cuts, rod, sub};
use std::f64::consts::PI;
use std::ops::Index;

/// A point or a direction on either side: the right one (x < 0) and the left one, indexed with the sign of x.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sides(pub V3, pub V3);

impl Sides {
    /// (sign of x, point) of the right side, then of the left one.
    pub fn both(self) -> [(f64, V3); 2] {
        [(-1.0, self.0), (1.0, self.1)]
    }
}

impl Index<f64> for Sides {
    type Output = V3;
    fn index(&self, sx: f64) -> &V3 {
        if sx < 0.0 { &self.0 } else { &self.1 }
    }
}

impl std::ops::IndexMut<f64> for Sides {
    fn index_mut(&mut self, side: f64) -> &mut V3 {
        if side < 0.0 { &mut self.0 } else { &mut self.1 }
    }
}

/// Rotations are in degrees about x, y, z, each relative to the part before it. The `_mul` are proportions, 1 for a human:
/// torso, legs and arms length, span of shoulders and hips.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub scale: f64,
    pub pelvis: V3,
    pub pelvis_rot: V3,
    pub chest_rot: V3,
    pub head_rot: V3,
    pub head_scale: f64,
    pub torso_mul: f64,
    pub leg_mul: f64,
    pub arm_mul: f64,
    pub span_mul: f64,
    pub ankle: Sides,
    pub hand: Sides,
    pub knee_pole: Sides,
    pub elbow_pole: Sides,
    pub toe: Sides,
}

impl Default for Pose {
    fn default() -> Pose {
        let o = V3::default();
        let sides = |x: f64, y: f64, z: f64| Sides(v(-x, y, z), v(x, y, z));
        Pose {
            scale: 1.0,
            pelvis: o,
            pelvis_rot: o,
            chest_rot: o,
            head_rot: o,
            head_scale: 1.14,
            torso_mul: 1.0,
            leg_mul: 1.0,
            arm_mul: 1.0,
            span_mul: 1.0,
            ankle: Sides(o, o),
            hand: Sides(o, o),
            knee_pole: sides(0.15, -1.0, 0.0),
            elbow_pole: sides(0.4, 0.6, -0.6),
            toe: sides(0.25, -1.0, 0.0),
        }
    }
}

impl Default for Joints {
    /// The joints of the default pose, for parts that need only some of them.
    fn default() -> Joints {
        Pose::default().solve()
    }
}

/// The joints of a pose; rp, rc and rh are the frames of the pelvis, the chest and the head, hs is the head's scale.
#[derive(Clone, Copy, Debug)]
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
    pub hip: Sides,
    pub knee: Sides,
    pub ankle: Sides,
    pub sh: Sides,
    pub elbow: Sides,
    pub wrist: Sides,
    pub hand: Sides,
    pub toe: Sides,
}

impl Pose {
    pub fn solve(&self) -> Joints {
        let s = self.scale;
        let turn = |r: V3| rot(r[0], r[1], r[2]);
        let rp = turn(self.pelvis_rot);
        let rc = rp * turn(self.chest_rot);
        let rh = rc * turn(self.head_rot);
        let (tm, sm) = (self.torso_mul, self.span_mul);
        let chest = self.pelvis + rp * v(0.0, 0.0, 3.0 * tm * s) + rc * v(0.0, 0.0, 2.7 * tm * s);
        let neck = chest + rc * (v(0.0, 0.15, 3.3 * tm) * s);
        let hs = s * self.head_scale;
        let head = neck + rh * v(0.0, -0.15, 0.55 * s + 2.05 * hs); // center of the cranium
        let both = |f: &dyn Fn(f64) -> V3| Sides(f(-1.0), f(1.0));
        let hip = both(&|sx| self.pelvis + rp * (v(sx * 1.85 * sm, 0.0, -0.55) * s));
        let sh = both(&|sx| chest + rc * (v(sx * 4.05 * sm, 0.15, 2.35 * tm) * s));
        let (l1, l2, la) = (7.3 * s * self.leg_mul, 7.1 * s * self.leg_mul, 5.4 * s * self.arm_mul);
        let leg = |sx: f64| two_bone(hip[sx], self.ankle[sx], l1, l2, self.knee_pole[sx]);
        let arm = |sx: f64| two_bone(sh[sx], self.hand[sx], la, la, self.elbow_pole[sx]);
        let (elbow, hand) = (both(&|sx| arm(sx).0), both(&|sx| arm(sx).1));
        Joints {
            s,
            hs,
            rp,
            rc,
            rh,
            pelvis: self.pelvis,
            chest,
            neck,
            head,
            crown: head + rh * (v(0.0, 0.2, 2.35) * hs),
            hip,
            knee: both(&|sx| leg(sx).0),
            ankle: both(&|sx| leg(sx).1),
            sh,
            elbow,
            wrist: both(&|sx| elbow[sx] + (hand[sx] - elbow[sx]) * (4.6 / 5.4)),
            hand,
            toe: both(&|sx| self.toe[sx].unit()),
        }
    }
}

impl Joints {
    /// The point q of the head's frame.
    pub fn on_head(&self, q: V3) -> V3 {
        self.head + self.rh * (q * self.hs)
    }
}

/// Clothed torso (shirt / jerkin silhouette), neck.
pub fn torso(j: &Joints, belly: f64, chest_mul: f64) -> Vec<Op> {
    let s = j.s;
    let pp = |q: V3| j.pelvis + j.rp * (q * s);
    let pc = |q: V3| j.chest + j.rc * (q * s);
    let ep = |q: V3, r: V3, k: f64| add(Ellipsoid(pp(q), r * s, j.rp), k);
    let ec = |q: V3, r: V3, k: f64| add(Ellipsoid(pc(q), r * s, j.rc), k);
    let cm = chest_mul;
    let mut ops = vec![
        ep(v(0.0, 0.1, 0.1), v(3.05, 2.15, 2.0), 0.0),                            // hips
        ep(v(0.0, 0.0, 2.6), v(2.75 + 0.3 * belly, 2.0 + 0.6 * belly, 2.3), 1.2), // abdomen
        ec(v(0.0, 0.05, 0.0), v(3.25 * cm, 2.25 * cm, 2.9), 1.4),                 // ribcage
        ec(v(0.0, 0.3, 1.9), v(4.0 * cm, 1.95, 1.45), 1.0),                       // shoulder girdle
        ec(v(0.0, 0.7, 0.6), v(2.6, 1.7, 2.2), 1.0),                              // upper back
    ];
    for sx in [-1.0, 1.0] {
        ops.push(ec(v(sx * 1.45, -1.25, 0.6), v(1.5 * cm, 1.05, 1.25), 0.8)); // pectorals
        ops.push(ep(v(sx * 1.35, 1.1, -0.55), v(1.55, 1.25, 1.5), 0.7)); // buttocks
        ops.push(add(Sphere(j.sh[sx], 1.42 * s), 0.9)); // deltoids
    }
    ops.push(add(Cone(pc(v(0.0, 0.35, 2.4)), j.neck + j.rh * (v(0.0, 0.05, 1.1) * s), 1.12 * s, 1.0 * s), 0.6));
    ops
}

pub fn arm(j: &Joints, sx: f64, sleeve: f64, bare_forearm: bool) -> Vec<Op> {
    let s = j.s;
    let (sh, el, wr) = (j.sh[sx], j.elbow[sx], j.wrist[sx]);
    let rf = if bare_forearm { 0.62 } else { 0.74 };
    vec![
        add(Cone(sh, el, 1.13 * s * sleeve, 0.88 * s * sleeve), 0.5),
        add(Sphere(el, 0.9 * s * sleeve), 0.4),
        add(Ellipsoid(sh + (el - sh) * 0.42, v(1.05, 1.05, 1.6) * s * sleeve, basis(el - sh, v(0.0, 0.0, 1.0))), 0.4),
        add(Cone(el, wr, 0.86 * s * sleeve, rf * s), 0.35),
        add(Ellipsoid(el + (wr - el) * 0.3, v(0.9, 0.9, 1.45) * s * sleeve, basis(wr - el, v(0.0, 0.0, 1.0))), 0.35),
    ] // forearm muscle
}

pub fn leg(j: &Joints, sx: f64, trouser: f64) -> Vec<Op> {
    let s = j.s;
    let (hp, kn, an) = (j.hip[sx], j.knee[sx], j.ankle[sx]);
    vec![
        add(Cone(hp, kn, 1.72 * s * trouser, 1.12 * s * trouser), 0.6),
        add(Ellipsoid(hp + (kn - hp) * 0.35, v(1.6, 1.6, 2.6) * s * trouser, basis(kn - hp, v(0.0, -1.0, 0.0))), 0.6),
        add(Sphere(kn, 1.02 * s * trouser), 0.5),
        add(Cone(kn, an, 1.1 * s * trouser, 0.78 * s), 0.4),
        add(
            Ellipsoid(kn + (an - kn) * 0.3 + v(0.0, 0.25, 0.0) * s, v(1.05, 1.1, 1.9) * s * trouser, basis(an - kn, v(0.0, -1.0, 0.0))),
            0.5,
        ),
    ] // calf
}

/// Head in the head frame. Returns its body and its details; `Joints::on_head` places more.
pub fn head(cfg: &Cfg, j: &Joints, ears: bool, hair: bool, jaw: f64, masked: bool) -> (Vec<Op>, Vec<Op>) {
    head_at(cfg, j.head, j.rh, j.hs, ears, hair, jaw, masked)
}

/// `head` of size s with its center at c, turned by r.
#[allow(clippy::too_many_arguments)]
pub fn head_at(cfg: &Cfg, c: V3, r: M3, s: f64, ears: bool, hair: bool, jaw: f64, masked: bool) -> (Vec<Op>, Vec<Op>) {
    let p = |q: V3| c + r * (q * s);
    let e = |q: V3, radii: V3| Ellipsoid(p(q), radii * s, r);
    let mut body = vec![
        add(e(v(0.0, 0.2, 0.1), v(1.95, 2.25, 2.25)), 0.0),
        add(e(v(0.0, -0.7, -1.1), v(1.55 * jaw, 1.5, 1.55)), 0.6),
        add(Sphere(p(v(0.0, -1.72, -1.85)), 0.72 * s), 0.45),
        add(e(v(0.0, -1.95, 0.4), v(1.3, 0.38, 0.3)), 0.35),
    ]; // cranium
    for sx in [-1.0, 1.0] {
        body.push(add(e(v(sx * 0.95, -1.7, -0.4), v(0.55, 0.5, 0.38)), 0.3)); // cheekbones
        body.push(add(e(v(sx * 1.15, -0.9, -1.75), v(0.45, 0.9, 0.5)), 0.4)); // jaw angle
    }
    let mut det = Vec::new();
    det.push(add(
        Cone(p(v(0.0, -2.18, 0.15)), p(v(0.0, if masked { -2.5 } else { -2.62 }, if masked { -0.45 } else { -0.75 })), 0.24 * s, 0.33 * s),
        0.18,
    )); // nose (only its bridge shows above a mask)
    for sx in [-1.0, 1.0] {
        if !masked {
            det.push(add(Sphere(p(v(sx * 0.3, -2.38, -0.78)), 0.22 * s), 0.12)); // nostril wings
        }
        det.push(sub(Sphere(p(v(sx * 0.6, -2.22, -0.02)), 0.36 * s), 0.14)); // eye sockets
        det.push(add(Sphere(p(v(sx * 0.6, -1.98, -0.06)), 0.26 * s), 0.04)); // eyeballs
        det.push(add(e(v(sx * 0.6, -2.05, 0.13), v(0.34, 0.18, 0.1)), 0.08)); // upper lids
        if ears {
            det.push(add(
                Ellipsoid(p(v(sx * 1.98, 0.25, -0.35)), v(cfg.pick(0.3, 0.45), 0.52, 0.78) * s, r * rot(0.0, 0.0, -sx * 18.0)),
                0.15,
            ));
            det.push(sub(Sphere(p(v(sx * 2.32, 0.15, -0.35)), 0.25 * s), 0.08));
        }
    }
    if !masked {
        det.push(add(e(v(0.0, -2.17, -1.5), v(0.56, 0.2, 0.17)), 0.1)); // lips
        det.push(sub(Cone(p(v(-0.5, -2.36, -1.5)), p(v(0.5, -2.36, -1.5)), 0.08 * s, 0.08 * s), 0.05)); // mouth line
    }
    if hair {
        body.push(add(e(v(0.0, 0.45, 0.55), v(2.05, 2.25, 2.05)), 0.3));
    }
    (body, det)
}

/// Fist gripping a haft of radius rh along `axis` (thumb end toward +axis) at c; back of the hand toward `back`. Returns (body, detail) ops.
pub fn fist(cfg: &Cfg, c: V3, axis: V3, back: V3, s: f64) -> (Vec<Op>, Vec<Op>) {
    let ax = axis.unit();
    let bk = (back - ax * back.dot(ax)).unit();
    let fw = ax.cross(bk); // finger-tip side
    let c = c;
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
    (body, det)
}

/// Open hand (fingers along fwd, palm facing `palm`).
pub fn open_hand(cfg: &Cfg, c: V3, fwd: V3, palm: V3, s: f64, spread: f64) -> Vec<Op> {
    let f = fwd.unit();
    let pn = (palm - f * palm.dot(f)).unit();
    let sd = pn.cross(f);
    let c = c;
    let mut ops = vec![add(Ellipsoid(c, v(0.95, 0.42, 0.9) * s, M3([sd, pn, f])), 0.2 * s)];
    for i in 0..4 {
        let x = (-0.6 + 0.4 * i as f64) * s;
        let a = c + sd * x + f * 0.75 * s;
        ops.push(add(
            Cone(a, a + f * 1.05 * s + sd * x * 0.15 * spread + pn * 0.25 * s, cfg.r_feature(0.22 * s), cfg.r_feature(0.18 * s)),
            0.1 * s,
        ));
    }
    ops.push(add(Cone(c - sd * 0.75 * s, c - sd * 1.35 * s + f * 0.6 * s + pn * 0.3 * s, 0.26 * s, 0.2 * s), 0.12 * s));
    ops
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

/// Gentle face over the head: soft jaw, cheeks, full lips, a half smile, lowered lids (`priestess.face_ops`).
pub fn gentle_face(j: &Joints) -> Vec<Op> {
    let (s, p) = (j.hs, |x: f64, y: f64, z: f64| j.on_head(v(x, y, z)));
    let ell = |c: V3, r: V3| Ellipsoid(c, r * s, j.rh);
    let mut ops = vec![
        add(ell(p(0.0, -1.85, 0.3), v(1.4, 0.45, 0.55)), 0.5), // smooth forehead over the brow ridge
        add(Cone(p(0.0, -2.18, 0.1), p(0.0, -2.55, -0.68), 0.2 * s, 0.27 * s), 0.18), // straight nose
        add(ell(p(0.0, -2.12, -1.48), v(0.5, 0.24, 0.22)), 0.1), // full lips
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(p(sx * 0.95, -1.75, -0.75), 0.5 * s), 0.4)); // soft cheeks
        ops.push(add(ell(p(sx * 0.6, -2.02, 0.05), v(0.36, 0.2, 0.22)), 0.06)); // lowered lids over the eyes
    }
    let mouth: Vec<V3> = linspace(-0.4, 0.4, 7).map(|x| p(x, -2.33 + 0.12 * x * x, -1.5 + 0.05 * x * x)).collect();
    ops.extend(mouth.windows(2).map(|w| sub(Cone(w[0], w[1], 0.055 * s, 0.055 * s), 0.03)));
    ops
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

/// Nasal helm: a peaked skull in riveted strips, a brow band and a bar over the nose (`helm_ops` of `human_fighter.py`).
pub fn nasal_helm(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let (s, r) = (j.hs, j.rh);
    let p = |x: f64, y: f64, z: f64| j.on_head(v(x, y, z));
    let rf = |q: f64| cfg.r_feature(q * s);
    let dome = Ellipsoid(p(0.0, 0.25, 0.55), v(2.5, 2.7, 2.45) * s, r);
    let peak = Cone(p(0.0, 0.25, 1.6), p(0.0, 0.35, 3.35), 1.85 * s, 0.35 * s);
    let skull = Union(vec![Box::new(dome), Box::new(peak)], s);
    let cut = Plane(p(0.0, 0.0, 0.5), -(r * v(0.0, 0.15, 1.0).unit()));
    let mut ops = vec![add(Inter(skull, cut, cfg.pick(0.06, 0.25) * s), 0.08)];
    let band = |a: f64| p(2.55 * a.sin(), 0.25 - 2.75 * a.cos(), 0.62);
    let band: Vec<V3> = linspace(-PI, PI, 33).map(band).collect();
    ops.extend(band.windows(2).map(|w| add(Cone(w[0], w[1], rf(0.32), rf(0.32)), 0.08)));
    let mid = p(0.0, 0.25, 0.62);
    ops.extend(band[..32].iter().step_by(4).map(|&q| add(Sphere(q + (q - mid).unit() * 0.3 * s, rf(0.22)), 0.04)));
    // four raised strips from the band to the peak, riveted
    let mid = p(0.0, 0.25, 0.6);
    for a in [0.0, PI / 2.0, PI, -PI / 2.0] {
        let strip = |t: f64| {
            let (up, out) = (t * 1.45).sin_cos();
            p(2.62 * out * a.sin(), 0.25 - 2.82 * out * a.cos(), 0.62 + 2.6 * up + 0.25 * t * t)
        };
        let pts: Vec<V3> = linspace(0.0, 1.0, 8).map(strip).collect();
        ops.extend(pts.windows(2).map(|w| add(Cone(w[0], w[1], rf(0.3), rf(0.26)), 0.1)));
        ops.extend([1, 3, 5].map(|i| add(Sphere(pts[i] + (pts[i] - mid).unit() * 0.22 * s, rf(0.2)), 0.04)));
    }
    // a bar from the band down over the nose bridge, flaring a little at the end
    let side = r * v(1.0, 0.0, 0.0);
    let (n0, n1) = (p(0.0, -2.6, 0.62), p(0.0, -2.95, -0.55));
    let (w, len) = ((n0 - n1).unit(), (n0 - n1).len());
    let bar = [(-0.32 * s, 0.0), (0.32 * s, 0.0), (0.38 * s, -len), (-0.38 * s, -len)];
    ops.push(add(Plate::new(n0, side, w, &bar, cfg.pick(0.6, 1.05)).rounded(0.15), 0.1));
    ops.push(add(Sphere(n0 - w * 0.35 * s + side.cross(w).unit() * 0.1, rf(0.2)), 0.04));
    ops
}

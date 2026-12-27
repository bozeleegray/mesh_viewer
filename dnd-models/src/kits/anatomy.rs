//! Anatomical bones of the skeletons (`detailed/undead.py`, `skeleton_warrior.py`, `skeleton_archer.py`): pelvis, ribcage,
//! regional spine, limbs with their joints, hands and feet, and rags. The simpler set is in `skeleton.rs`.
use crate::Cfg;
use crate::geom::{M3, Pair, UP, V3, basis, interp, linspace, rot, v};
use crate::kits::common::{Local, arclen};
use crate::kits::limbs::FlatCone;
use crate::kits::parts::{polyline, sheet};
use crate::kits::place;
use crate::kits::monster::undead::{rf, skull_ops};
use crate::kits::skeleton::{ribcage_with, thorax_spine, tube_op};
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Op, Prim, Sphere, Tube, add, ops_bounds, smax, sub};
use std::f64::consts::PI;

/// Landmarks of `pelvis_ops`; the pairs are right, left.
pub struct Pelvis {
    /// Hip joints.
    pub hips: Pair<V3>,
    pub sacrum_top: V3,
    /// Tops of the iliac crests, and their front ends.
    pub crest: Pair<V3>,
    pub asis: Pair<V3>,
}

/// Pelvis in its frame (local -Y forward).
pub fn pelvis_ops(cfg: &Cfg, c: V3, rr: M3, s: f64) -> (Vec<Op>, Pelvis) {
    let ll = Local { c: c, r: rr, s: s };
    let mut ops = Vec::new();
    ops.push(add(ll.ell(v(0.0, 0.95, 0.25), v(0.8, 0.45, 1.05), M3::ID), 0.0)); // sacrum
    let th = cfg.pick(0.45, 0.62);
    for sx in [-1.0, 1.0] {
        let rw = basis(v(sx * 0.35, 0.0, 1.0), v(0.0, -1.0, 0.0));
        let rw = rw
            * M3([
                v((sx * 30.0).to_radians().cos(), (sx * 30.0).to_radians().sin(), 0.0),
                v(-(sx * 30.0).to_radians().sin(), (sx * 30.0).to_radians().cos(), 0.0),
                v(0.0, 0.0, 1.0),
            ]);
        ops.push(add(Ellipsoid(ll.p(v(sx * 1.5, 0.35, 0.75)), v(th, 1.2, 1.0) * s, rr * rw), 0.3)); // iliac wing
        // iliac crest to the anterior superior spine
        ops.push(tube_op(
            &[
                ll.p(v(sx * 0.75, 1.15, 1.2)),
                ll.p(v(sx * 1.5, 0.65, 1.7)),
                ll.p(v(sx * 2.0, -0.35, 1.35)),
                ll.p(v(sx * 1.9, -0.9, 0.7)),
            ],
            rf(cfg, 0.3),
            rf(cfg, 0.3),
            0.12,
        ));
        ops.push(add(ll.ell(v(sx * 0.85, 1.0, 0.55), v(0.4, 0.35, 0.6), M3::ID), 0.2)); // sacroiliac joint
        ops.push(add(ll.sphere(v(sx * 1.65, -0.25, -0.55), 0.62), 0.25)); // acetabulum
        // pubis
        ops.push(tube_op(
            &[ll.p(v(sx * 1.55, -0.45, -0.7)), ll.p(v(sx * 0.85, -1.15, -0.95)), ll.p(v(sx * 0.22, -1.3, -1.15))],
            rf(cfg, 0.32),
            rf(cfg, 0.32),
            0.1,
        ));
        // ischium
        ops.push(tube_op(
            &[
                ll.p(v(sx * 1.6, -0.05, -0.95)),
                ll.p(v(sx * 1.35, 0.4, -1.55)),
                ll.p(v(sx * 0.7, -0.3, -1.78)),
                ll.p(v(sx * 0.22, -1.15, -1.38)),
            ],
            rf(cfg, 0.32),
            rf(cfg, 0.32),
            0.1,
        ));
    }
    ops.push(add(ll.ell(v(0.0, -1.3, -1.25), v(0.4, 0.3, 0.42), M3::ID), 0.12)); // pubic symphysis
    for sx in [-1.0, 1.0] {
        ops.push(sub(ll.sphere(v(sx * 2.1, -0.35, -0.65), 0.5), 0.05)); // socket cup
    }
    let sides = |x: f64, y: f64, z: f64| Pair([ll.p(v(-x, y, z)), ll.p(v(x, y, z))]);
    let info = Pelvis {
        hips: sides(1.95, -0.3, -0.62),
        sacrum_top: ll.p(v(0.0, 0.95, 1.3)),
        crest: sides(1.5, 0.65, 1.7),
        asis: sides(1.9, -0.9, 0.7),
    };
    (ops, info)
}

/// `spine_ops` with regional vertebrae instead of uniform beads. Lumbar: broad, squat bodies, hatchet-shaped spinous
/// processes standing straight back and long flat transverse processes. Thoracic: long spinous blades slanting down over
/// the vertebra below like shingles, transverse processes angled back to meet the ribs. Cervical: small bodies, short
/// forked spines. The bodies stand on a narrower disc core, so the column shows a waist between vertebrae.
pub fn spine(cfg: &Cfg, pts: &[V3], back: V3) -> Vec<Op> {
    spine_sized(cfg, pts, back, 0.72, 0.42, 0.62)
}

/// The same with the radius at its lower and upper end and the distance between vertebrae.
pub fn spine_sized(cfg: &Cfg, pts: &[V3], back: V3, r_lo: f64, r_hi: f64, pitch: f64) -> Vec<Op> {
    let rf = |r| rf(cfg, r);
    let q = spline(pts, 16);
    let s = arclen(&q);
    let total = s[s.len() - 1];
    let n = usize::max(3, (total / pitch) as usize);
    let back = back.unit();
    let t_fl = cfg.pick(0.62, 1.04); // thickness of the flat processes
    let flat = |a: V3, b: V3, ra: f64, rb: f64, tg: V3| FlatCone::new(a, b, ra, rb, t_fl, tg).rounded(0.2);
    let mut ops = Vec::new();
    for i in 0..=n {
        let t = i as f64 / n as f64;
        let si = t * total;
        let p = V3(std::array::from_fn(|k| interp(si, &s, &q.iter().map(|q| q[k]).collect::<Vec<_>>())));
        let j = s.partition_point(|&x| x < si).clamp(1, q.len() - 1);
        let tg = (q[j] - q[j - 1]).unit();
        let m = basis(tg, back);
        let (a, b) = (m.0[0], m.0[1]); // across, toward the back
        let (lumbar, cervical) = (t < 0.3, t > 0.84);
        let rb = (r_lo + (r_hi - r_lo) * t).max(rf(0.45)) * if lumbar { 1.08 } else { 1.0 };
        let hz = pitch * if lumbar { 0.34 } else { 0.3 }; // half height of the body: the core shows between bodies
        ops.push(add(Ellipsoid(p, v(rb * 1.12, rb * 0.86, hz), m), 0.06)); // vertebral body, kidney-shaped
        if i == 0 || i == n {
            continue;
        }
        let arch = p + b * rb * 0.8; // vertebral arch behind the body
        ops.push(add(Ellipsoid(arch, v(rb * 0.62, rf(0.32), pitch * 0.3), m), 0.08));
        if lumbar {
            // hatchet: a tall, flat plate standing straight back
            ops.push(add(flat(arch, arch + b * 0.75 - tg * 0.05, rf(0.32) + 0.08, rf(0.3) + 0.06, tg), 0.08));
            for sx in [-1.0, 1.0] {
                // long, flat transverse processes
                let (from, to) = (p + a * sx * rb * 0.6 + b * 0.25, p + a * sx * (rb + 0.75) + b * 0.4);
                ops.push(add(flat(from, to, rf(0.3), rf(0.3), tg), 0.06));
            }
        } else if !cervical {
            // thoracic: a long blade slanting down over the next vertebra
            let tip = arch + b * 0.7 - tg * 0.62;
            ops.push(add(flat(arch, tip, rf(0.3) + 0.04, rf(0.3), tg), 0.08));
            ops.push(add(Sphere(tip, rf(0.32)), 0.06));
            for sx in [-1.0, 1.0] {
                // transverse processes angled back toward the rib angles
                let (from, to) = (arch - b * 0.1 + a * sx * 0.25, p + a * sx * (rb + 0.45) + b * 0.75);
                ops.push(add(Cone(from, to, rf(0.24), rf(0.28)), 0.06));
            }
        } else {
            // cervical: short, forked spine
            for sx in [-1.0, 1.0] {
                ops.push(add(Cone(arch, arch + b * 0.45 + a * sx * 0.18 - tg * 0.1, rf(0.26), rf(0.24)), 0.06));
                ops.push(add(Cone(p + a * sx * rb * 0.6, p + a * sx * (rb + 0.25), rf(0.24), rf(0.22)), 0.06));
            }
        }
    }
    let core = q.iter().step_by(8).copied().chain(q.last().copied()).collect::<Vec<_>>();
    ops.push(tube_op(&core, rf(r_lo * 0.62), rf(r_hi * 0.66), 0.08)); // disc core: keeps the column one body
    ops
}

/// Curved shoulder blade in the chest frame of `ribcage`: a plate `th` thick on the elliptic cylinder that wraps the back
/// of the thorax, cut to a rounded triangle in the (x, z) plane whose medial border bows a little toward the spine.
struct Scapula {
    l: Local,
    sx: f64,
    th: f64,
}

/// Half axes of that cylinder, and the triangle: superior angle, glenoid corner, inferior angle.
const SHELL: (f64, f64) = (3.18, 2.15);
const CORNERS: [(f64, f64); 3] = [(1.25, 2.4), (2.85, 2.3), (1.6, -0.45)];

/// Depth of the cylinder at x, `off` further out.
fn shell(x: f64, off: f64) -> f64 {
    SHELL.1 * (1.0 - (x / SHELL.0).powi(2)).max(0.0).sqrt() + off
}

impl Scapula {
    /// Signed distance (approximate, local units) to the triangle.
    fn outline(&self, x: f64, z: f64) -> f64 {
        let mid = (CORNERS.iter().map(|q| q.0).sum::<f64>() / 3.0, CORNERS.iter().map(|q| q.1).sum::<f64>() / 3.0);
        let side = |i: usize| {
            let (a, b) = (CORNERS[i], CORNERS[(i + 1) % 3]);
            let e = (b.0 - a.0, b.1 - a.1);
            let len = e.0.hypot(e.1);
            let mut n = (e.1 / len, -e.0 / len);
            if n.0 * (mid.0 - a.0) + n.1 * (mid.1 - a.1) > 0.0 {
                n = (-n.0, -n.1);
            }
            let h = (x - a.0) * n.0 + (z - a.1) * n.1;
            // medial border (inferior to superior angle): bowed toward the spine
            let u = (((x - a.0) * e.0 + (z - a.1) * e.1) / (len * len)).clamp(0.0, 1.0);
            if i == 2 { h - 0.22 * (PI * u).sin() } else { h }
        };
        smax(smax(side(0), side(1), 0.32), side(2), 0.32) // rounded angles
    }
}

impl Prim for Scapula {
    fn bbox(&self) -> (V3, V3) {
        let [a, b, c] = CORNERS.map(|(x, z)| self.l.p(v(self.sx * x, shell(x, 0.0), z)));
        let e = V3::splat(1.2 * self.l.s);
        (a.min(b).min(c) - e, a.max(b).max(c) + e)
    }
    fn at(&self, p: V3) -> f64 {
        let s = self.l.s;
        let q = self.l.r.inv(p - self.l.c) / s;
        let x = q[0] * self.sx;
        let (qx, qy) = (x / SHELL.0, q[1] / SHELL.1);
        let r = (qx * qx + qy * qy).sqrt() + 1e-9;
        let g = ((qx / SHELL.0).powi(2) + (qy / SHELL.1).powi(2)).sqrt() / r + 1e-9;
        let from_shell = (r - 1.0) / g; // distance to the cylinder, local units
        let d = smax(from_shell.abs() * s - self.th / 2.0, self.outline(x, q[2]) * s, 0.12);
        d.max((0.2 - q[1]) * s) // the back sheet of the cylinder only
    }
}

/// `skeleton::ribcage_ops` with shoulder blades curved round the back of the thorax: a bowed medial border, a thickened
/// lateral border, the spine standing proud to a flat acromion over the shoulder joint, and a coracoid process hooking
/// forward under the clavicle. Shoulder joints and spine: `skeleton::shoulder`, `skeleton::thorax_spine`.
pub fn ribcage(cfg: &Cfg, c: V3, r: M3, s: f64, rr: f64, droop: f64) -> Vec<Op> {
    ribcage_with(cfg, c, r, s, rr, droop, blade)
}

fn blade(cfg: &Cfg, l: &place::Local, sx: f64, th: f64) -> Vec<Op> {
    let rf = |r| rf(cfg, r);
    let p = |x: f64, y: f64, z: f64| l.p(sx * x, y, z);
    vec![
        add(Scapula { l: Local { c: l.c, r: l.r, s: l.s }, sx, th }, 0.12),
        // thick lateral border
        tube_op(
            &[p(1.62, shell(1.62, 0.0), -0.3), p(2.2, shell(2.2, 0.0), 0.85), p(2.65, shell(2.65, 0.0), 1.85)],
            rf(0.34),
            rf(0.3),
            0.1,
        ),
        // spine, rising toward the acromion
        tube_op(
            &[p(1.3, shell(1.3, 0.12), 1.65), p(2.05, shell(2.05, 0.22), 2.05), p(2.75, shell(2.75, 0.2), 2.55)],
            rf(0.26),
            rf(0.34),
            0.1,
        ),
        add(l.ell_r([sx * 2.95, 0.7, 2.78], [0.5, 0.55, rf(0.32) / l.s], rot(0.0, -sx * 15.0, 0.0)), 0.12), // acromion
        // coracoid process
        tube_op(&[p(2.4, shell(2.4, 0.0), 2.05), p(2.6, 0.55, 2.55), p(2.4, -0.25, 2.45)], rf(0.3), rf(0.27), 0.08),
    ]
}

/// Skeletal hand gripping a haft of radius rh whose axis passes through c: carpals at the wrist, metacarpals to
/// the knuckles beside the haft, and three phalanges per finger wrapped round it.
pub fn grip(cfg: &Cfg, c: V3, axis: V3, wrist: V3, rh: f64, n_fingers: usize) -> Vec<Op> {
    let (c, w) = (c, axis.unit());
    let ww = wrist;
    let back = ww - c;
    let back = (back - w * back.dot(w)).unit(); // from the haft toward the wrist
    let out = w.cross(back).unit(); // knuckle side
    let front = -back;
    let mut ops = vec![add(Ellipsoid(ww, v(0.62, 0.5, 0.75), basis(w, out)), 0.2)]; // carpals
    let rr = rf(cfg, 0.3);
    let r0 = rh + rr + 0.02;
    let ring = |z: f64, phi: f64| c + w * z + (out * phi.cos() + front * phi.sin()) * r0;
    for k in 0..n_fingers {
        let z = (k as f64 - (n_fingers as f64 - 1.0) / 2.0) * 0.68;
        let kn = ring(z, (-25.0_f64).to_radians()) + out * 0.15;
        ops.push(add(Cone(ww + w * z * 0.45, kn, rf(cfg, 0.27), rf(cfg, 0.3)), 0.08)); // metacarpal
        ops.push(add(Sphere(kn, rf(cfg, 0.36)), 0.08)); // knuckle
        let mut prev = kn;
        for (j, ph) in [60.0_f64, 150.0, 225.0].into_iter().enumerate() {
            let p = ring(z, ph.to_radians());
            ops.push(add(Cone(prev, p, rr, rr * (if j < 2 { 0.96 } else { 0.85 })), 0.05));
            if j < 2 {
                ops.push(add(Sphere(p, rr * 1.12), 0.04));
            }
            prev = p;
        }
    }
    let zt = -((n_fingers as f64 - 1.0) / 2.0) * 0.68 - 0.45;
    let tb = ww - out * 0.65 + w * zt * 0.6;
    let q1 = c + w * zt + (out * 200.0_f64.to_radians().cos() + front * 200.0_f64.to_radians().sin()) * (rh + rr);
    let q2 = c + w * zt + (out * 130.0_f64.to_radians().cos() + front * 130.0_f64.to_radians().sin()) * (rh + rr);
    let q3 = c + w * (zt + 0.25) + (out * 75.0_f64.to_radians().cos() + front * 75.0_f64.to_radians().sin()) * (rh + rr);
    ops.push(add(Cone(tb, q1, rf(cfg, 0.32), rf(cfg, 0.3)), 0.08));
    ops.push(add(Sphere(q1, rf(cfg, 0.34)), 0.05));
    ops.push(add(Cone(q1, q2, rf(cfg, 0.3), rf(cfg, 0.29)), 0.05));
    ops.push(add(Sphere(q2, rf(cfg, 0.32)), 0.04));
    ops.push(add(Cone(q2, q3, rf(cfg, 0.29), rf(cfg, 0.26)), 0.04));
    ops
}

/// Two rows of four carpals at the wrist W: across the hand along `across`, toward the knuckles along fwd.
pub fn carpal_ops(cfg: &Cfg, ww: V3, across: V3, fwd: V3) -> Vec<Op> {
    let (a, f) = (across.unit(), fwd.unit());
    let f = (f - a * f.dot(a)).unit();
    let mut ops = Vec::new();
    for [off, half] in [[-0.28, 0.5], [0.3, 0.56]] {
        for k in 0..4 {
            let t = -1.0 + 2.0 * k as f64 / 3.0;
            let c = ww + f * off + a * t * half;
            ops.push(add(Ellipsoid(c, v(rf(cfg, 0.27), rf(cfg, 0.24), rf(cfg, 0.25)), basis(f, a)), 0.12));
        }
    }
    ops
}

/// Bone radius kept above the print target's minimum feature (with a small margin).
fn rb(cfg: &Cfg, r: f64) -> f64 {
    r.max(cfg.min_feature() / 2.0 + 0.06)
}

/// Bone shaft from a to b whose radius follows `radii` (evenly spaced along the shaft), bowed by `bow` at mid-length.
pub fn shaft_ops(cfg: &Cfg, a: V3, b: V3, radii: &[f64], bow: V3, k: f64) -> Vec<Op> {
    let xs = linspace(0.0, 1.0, radii.len()).collect::<Vec<_>>();
    let pts = linspace(0.0, 1.0, 11).map(|t| a + (b - a) * t + bow * (PI * t).sin()).collect::<Vec<_>>();
    let rs = linspace(0.0, 1.0, 11).map(|t| rb(cfg, interp(t, &xs, radii))).collect::<Vec<_>>();
    vec![add(Tube::new(&pts, &rs, false), k)]
}

/// Femur: head in the acetabulum, waisted neck, greater and lesser trochanters, a shaft bowed forward with the
/// linea aspera down its back, and two condyles bulging behind the knee. Returns (ops, knee_front).
pub fn femur_ops(cfg: &Cfg, hp: V3, kk: V3, lat: V3, fwd: V3) -> (Vec<Op>, V3) {
    let (lat, fwd) = (lat.unit(), fwd.unit());
    let mut ops = vec![add(Sphere(hp, 0.56), 0.0)];
    let nb = hp + lat * 0.95 - UP * 0.5; // base of the neck
    ops.push(add(Cone(hp + lat * 0.2, nb, rb(cfg, 0.34), rb(cfg, 0.46)), 0.12));
    ops.push(add(Ellipsoid(nb + lat * 0.38 + UP * 0.3 - fwd * 0.05, v(0.42, 0.45, 0.62), M3::ID), 0.2)); // greater trochanter
    let top = nb + lat * 0.12 - UP * 0.25;
    let d = (kk - top).unit();
    let back = (-fwd - d * (-fwd).dot(d)).unit();
    ops.push(add(Sphere(top + d * 1.1 - lat * 0.35 + back * 0.25, rb(cfg, 0.3)), 0.12)); // lesser trochanter
    let ll = (kk - top).len();
    let end = kk - d * 0.55;
    ops.extend(shaft_ops(cfg, top, end, &[0.66, 0.5, 0.44, 0.42, 0.46, 0.6], -back * 0.28, 0.06));
    // linea aspera: a ridge down the back of the middle shaft
    let (p0, p1) = (top + d * ll * 0.3 + back * 0.33 - back * 0.28 * 0.8, top + d * ll * 0.75 + back * 0.36 - back * 0.28 * 0.7);
    ops.push(add(Cone(p0, p1, rb(cfg, 0.2), rb(cfg, 0.2)), 0.12));
    let side = d.cross(back).unit();
    for s in [-1.0, 1.0] {
        // condyles: rounded behind and below, the medial one a little lower
        let c = kk + side * s * 0.4 + back * 0.12 + d * (if (s * side.dot(lat)) < 0.0 { 0.05 } else { -0.02 });
        ops.push(add(Ellipsoid(c, v(0.4, 0.58, 0.5), basis(d, back)), 0.18));
        ops.push(add(Sphere(kk + side * s * 0.62 - d * 0.45, rb(cfg, 0.3)), 0.15)); // epicondyles
    }
    (ops, -back)
}

/// Kneecap riding on the front of the knee.
pub fn patella_ops(kk: V3, d_fem: V3, front: V3) -> Vec<Op> {
    let rr = basis(d_fem, front);
    vec![add(Ellipsoid(kk + front * 0.62 - d_fem * 0.25, v(0.4, 0.24, 0.5), rr), 0.1)]
}

/// Tibia (split plateau, tuberosity, sharp anterior crest, medial malleolus) and fibula (head under the lateral
/// plateau, slender shaft, lateral malleolus lower than the medial).
pub fn tibia_ops(cfg: &Cfg, kk: V3, aa: V3, lat: V3, front: V3) -> Vec<Op> {
    let d = (aa - kk).unit();
    let front = (front - d * front.dot(d)).unit();
    let lat = (lat - d * lat.dot(d) - front * lat.dot(front)).unit();
    let top = kk + d * 0.42;
    let mut ops = vec![add(Ellipsoid(top + d * 0.1, v(0.98, 0.72, 0.36), basis(d, front)), 0.12)]; // plateau
    for s in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(top + lat * s * 0.45 + d * 0.3, v(0.48, 0.55, 0.45), basis(d, front)), 0.15));
    }
    ops.push(add(Ellipsoid(top + d * 1.2 + front * 0.42, v(0.3, 0.3, 0.55), basis(d, front)), 0.15)); // tuberosity
    let bot = aa - d * 0.45;
    ops.extend(shaft_ops(cfg, top + d * 0.4, bot, &[0.62, 0.46, 0.4, 0.38, 0.42, 0.54], V3::default(), 0.08));
    let ll = (bot - top).len();
    // crest
    ops.push(add(Cone(top + d * 1.5 + front * 0.3, top + d * ll * 0.8 + front * 0.2, rb(cfg, 0.22), rb(cfg, 0.2)), 0.12));
    ops.push(add(Ellipsoid(aa - lat * 0.4 - d * 0.05, v(0.3, 0.36, 0.5), basis(d, front)), 0.15)); // medial malleolus
    let fh = kk + d * 0.75 + lat * 0.78 - front * 0.18;
    let fm = aa + lat * 0.6 + d * 0.2 - front * 0.05;
    ops.push(add(Sphere(fh, 0.36), 0.12));
    ops.extend(shaft_ops(cfg, fh, fm, &[0.3, 0.28, 0.3, 0.32], V3::default(), 0.04));
    ops.push(add(Ellipsoid(fm, v(0.32, 0.34, 0.5), basis(d, front)), 0.12));
    ops
}

/// Humerus: head, greater tubercle, deltoid tuberosity, flattened distal end with epicondyles, trochlea and
/// capitulum. out: the back of the elbow.
pub fn humerus_ops(cfg: &Cfg, ss: V3, ee: V3, lat: V3, out: V3) -> (Vec<Op>, V3) {
    let d = (ee - ss).unit();
    let out = (out - d * out.dot(d)).unit();
    let mut side = d.cross(out).unit();
    if side.dot(lat) < 0.0 {
        side = -side; // side: lateral across the elbow
    }
    let mut ops = vec![add(Sphere(ss - side * 0.1 + out * 0.1, 0.58), 0.0)];
    ops.push(add(Sphere(ss + side * 0.38 - out * 0.15 + d * 0.25, rb(cfg, 0.36)), 0.15)); // greater tubercle
    let (a, b) = (ss + d * 0.45, ee - d * 0.45);
    ops.extend(shaft_ops(cfg, a, b, &[0.5, 0.42, 0.38, 0.36, 0.42, 0.52], V3::default(), 0.06));
    let ll = (b - a).len();
    ops.push(add(Ellipsoid(a + d * ll * 0.4 + side * 0.25, v(0.24, 0.24, 0.6), basis(d, side)), 0.12)); // deltoid
    ops.push(add(Ellipsoid(ee - d * 0.2, v(0.72, 0.36, 0.35), basis(d, side)), 0.15)); // flattened distal end
    ops.push(add(Sphere(ee - side * 0.68 - d * 0.15, rb(cfg, 0.3)), 0.12)); // medial epicondyle
    ops.push(add(Sphere(ee + side * 0.58 - d * 0.2, rb(cfg, 0.26)), 0.12)); // lateral epicondyle
    ops.push(add(Sphere(ee - side * 0.25 + d * 0.05, 0.38), 0.1)); // trochlea
    ops.push(add(Sphere(ee + side * 0.3 + d * 0.05 - out * 0.1, 0.34), 0.1)); // capitulum
    (ops, side)
}

/// Ulna (olecranon hook, coronoid, tapering to a small head and styloid) and radius (disc head, widening to a
/// broad distal end).
pub fn forearm_ops(cfg: &Cfg, ee: V3, ww: V3, out: V3, side: V3) -> Vec<Op> {
    let fd = (ww - ee).unit();
    let out = (out - fd * out.dot(fd)).unit();
    let side = (side - fd * side.dot(fd) - out * side.dot(out)).unit();
    let mut ops = Vec::new();
    let (ua, ub) = (ee - side * 0.22 + out * 0.08, ww - side * 0.32);
    // olecranon
    ops.push(add(Ellipsoid(ee + out * 0.45 - fd * 0.12 - side * 0.2, v(0.34, 0.38, 0.5), basis(fd, out)), 0.15));
    ops.extend(shaft_ops(cfg, ua, ub, &[0.42, 0.34, 0.3, 0.28, 0.27, 0.3], V3::default(), 0.04));
    ops.push(add(Sphere(ub - out * 0.05, rb(cfg, 0.34)), 0.1));
    let (ra, end) = (ee + side * 0.34 - out * 0.08, ww + side * 0.2);
    ops.push(add(Ellipsoid(ra + fd * 0.2, v(0.36, 0.36, 0.22), basis(fd, out)), 0.1)); // radial head
    ops.extend(shaft_ops(cfg, ra + fd * 0.3, end, &[0.3, 0.29, 0.31, 0.34, 0.42], V3::default(), 0.04));
    ops.push(add(Ellipsoid(end - fd * 0.05, v(0.48, 0.58, 0.34), basis(fd, out)), 0.12)); // broad distal radius
    ops
}

/// Arched skeletal foot standing on the metatarsal heads at B (on the ground) and pointing along fwd; the heel
/// rolls up about the line of the heads by heel_lift degrees. Returns (ops, ankle).
pub fn foot_ops(cfg: &Cfg, bb: V3, fwd: V3, ground: f64, medial: V3, heel_lift: f64) -> (Vec<Op>, V3) {
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let md = (medial - f * medial.dot(f) - UP * medial[2]).unit();
    let bb = v(bb[0], bb[1], ground);
    let th = heel_lift.to_radians();
    let sc = 0.92;
    let at = |fw: f64, sd: f64, mut z: f64| {
        let mut fw = fw * sc;
        if fw < 0.0 {
            z = 0.3 + (z - 0.3) * th.cos() - fw * th.sin();
            fw = fw * th.cos();
        }
        bb + f * fw + md * sd + UP * z
    };
    let mut ops = Vec::new();
    let aa = at(-3.35, 0.05, 1.62); // talus / ankle
    ops.push(add(Ellipsoid(aa, v(0.5, 0.62, 0.45), basis(UP, f)), 0.0)); // talus
    ops.push(add(Cone(at(-3.45, -0.05, 1.05), at(-4.7, -0.05, 0.5), 0.55, 0.46), 0.2)); // calcaneus
    ops.push(add(Ellipsoid(at(-4.75, -0.05, 0.48), v(0.48, 0.42, 0.45), basis(UP, f)), 0.15)); // heel tuber
    ops.push(add(Ellipsoid(at(-2.75, 0.42, 1.28), v(0.42, 0.36, 0.36), basis(UP, f)), 0.15)); // navicular
    ops.push(add(Ellipsoid(at(-2.6, -0.55, 0.95), v(0.4, 0.42, 0.38), basis(UP, f)), 0.15)); // cuboid
    for sd in [0.55, 0.12, -0.25] {
        ops.push(add(Ellipsoid(at(-2.05, sd, 1.05), v(0.24, 0.36, 0.34), basis(UP, f)), 0.1)); // cuneiforms
    }
    let sds = [0.78, 0.38, 0.0, -0.38, -0.74];
    for (k, sd) in sds.iter().copied().enumerate() {
        let rr = rf(cfg, if k == 0 { 0.36 } else { 0.29 });
        let base = at(-1.75 + 0.1 * k as f64, sd * 0.72, 0.98 - 0.08 * k as f64);
        let head = at(-0.08 * k as f64, sd, 0.3);
        ops.push(add(Cone(base, head, rr * 1.1, rr * 0.92), 0.06)); // metatarsal
        ops.push(add(Sphere(head, rr * 1.12), 0.06));
        let p1 = at(1.0 - 0.1 * k as f64, sd * 1.05, 0.3);
        ops.push(add(Cone(head, p1, rr * 0.95, rr * 0.86), 0.05)); // proximal phalanx
        ops.push(add(Sphere(p1, rr * 0.98), 0.04));
        let p2;
        if k == 0 {
            p2 = at(1.75, sd * 1.06, 0.26);
        } else {
            p2 = at(1.55 - 0.14 * k as f64, sd * 1.08, 0.3);
            let p3 = at(1.95 - 0.2 * k as f64, sd * 1.1, 0.24); // middle and distal phalanx, toe tip curling down
            ops.push(add(Cone(p2, p3, rr * 0.8, rf(cfg, rr * 0.72)), 0.04));
            ops.push(add(Sphere(p2, rr * 0.86), 0.04));
        }
        ops.push(add(Cone(p1, p2, rr * 0.86, rr * 0.8), 0.04));
    }
    (ops, aa)
}

/// Horizontal unit vector.
pub fn level(d: V3) -> V3 {
    v(d[0], d[1], 0.0).unit()
}

/// Shape of `curtain_ops`: number and depth of the folds, how far the hem stands out, columns and rows, and the share of the
/// length torn off at random.
pub struct Curtain {
    pub folds: f64,
    pub amp: f64,
    pub flare: f64,
    pub nu: usize,
    pub nv: usize,
    pub rag: f64,
}

impl Default for Curtain {
    fn default() -> Curtain {
        Curtain { folds: 3.0, amp: 0.28, flare: 0.35, nu: 12, nv: 6, rag: 0.3 }
    }
}

/// Cloth hanging plumb from the polyline `top` (gathered at the belt): vertical folds that deepen toward a
/// ragged hem (per-column lengths). out_c: centre the cloth hangs away from.
pub fn curtain_ops(top: &[V3], out_c: V3, ll: f64, th: f64, seed: u64, o: Curtain) -> Vec<Op> {
    let Curtain { folds, amp, flare, nu, nv, rag } = o;
    let along = polyline(top);
    let mut rng = Rng::new(seed);
    let mut lens = rng.uniforms(0.0, 1.0, nu + 1).into_iter().map(|q| ll * (1.0 - rag * q)).collect::<Vec<_>>();
    lens[0] *= 0.8;
    lens[nu] *= 0.8;
    let ph = rng.uniform(0.0, 2.0 * PI);
    let column = |i: usize| {
        let u = i as f64 / nu as f64;
        let p0 = along(u);
        let o = level(p0 - out_c);
        let point = |j: usize| {
            let w = j as f64 / nv as f64;
            let fold = amp * (0.35 + 0.65 * w) * (2.0 * PI * folds * u + ph).sin();
            p0 - UP * w * lens[i] + o * (flare * w * w + fold)
        };
        (0..=nv).map(point).collect::<Vec<_>>()
    };
    sheet(&(0..=nu).map(column).collect::<Vec<_>>(), th, 0.04)
}

/// Pelvis, ribcage, open-jawed skull and the spine through them, each part given as (center, turn, scale); the jaw hangs
/// `jaw` degrees open. Returns the parts and the landmarks of the pelvis.
pub fn trunk(cfg: &Cfg, pelvis: (V3, M3, f64), chest: (V3, M3, f64), skull: (V3, M3, f64), jaw: f64) -> (Vec<Op>, Pelvis) {
    let (mut ops, hip) = pelvis_ops(cfg, pelvis.0, pelvis.1, pelvis.2);
    ops.extend(ribcage(cfg, chest.0, chest.1, chest.2, 0.34, 1.0));
    let (head, info) = skull_ops(cfg, skull.0, skull.1, skull.2, jaw, true);
    ops.extend(head);
    ops.extend(spine(cfg, &column(&hip, chest, info.base), chest_back(chest.1)));
    (ops, hip)
}

/// Path of the spine from the sacrum through a chest (center, turn, scale) to the base of the skull.
pub fn column(hip: &Pelvis, chest: (V3, M3, f64), skull_base: V3) -> Vec<V3> {
    let ribs = thorax_spine(chest.0, chest.1, chest.2);
    let loin = (hip.sacrum_top + ribs[0]) / 2.0 + chest_back(chest.1) * 0.2;
    [&[hip.sacrum_top, loin], &ribs[..], &[skull_base]].concat()
}

/// Where the back of a chest turned by `r` faces.
pub fn chest_back(r: M3) -> V3 {
    (r * v(0.0, 1.0, 0.0)).unit()
}

/// Thigh, kneecap and shin from the hip over the knee to the ankle; the knee faces `fwd`.
pub fn leg(cfg: &Cfg, hip: V3, knee: V3, ankle: V3, lat: V3, fwd: V3) -> Vec<Op> {
    let (mut ops, front) = femur_ops(cfg, hip, knee, lat, fwd);
    ops.extend(patella_ops(knee, (knee - hip).unit(), front));
    ops.extend(tibia_ops(cfg, knee, ankle, lat, front));
    ops
}

/// Upper arm and forearm from the shoulder over the elbow to the wrist.
pub fn arm(cfg: &Cfg, shoulder: V3, elbow: V3, wrist: V3, lat: V3) -> Vec<Op> {
    let out = ((elbow - shoulder).unit() + (elbow - wrist).unit()).unit();
    let (mut ops, side) = humerus_ops(cfg, shoulder, elbow, lat, out);
    ops.extend(forearm_ops(cfg, elbow, wrist, out, side));
    ops
}

/// Roughen the surface by `amp` times the noise.
pub fn pitted(f: &mut Field, noise: &Noise3, amp: f64) {
    f.map(|p, d| if d.abs() < 0.3 { d + amp * noise.at(p) } else { d });
}

/// Empty field with grid edge h, `margin` larger than the added parts of all lists, from no lower than z.
pub fn field_round(lists: &[&[Op]], margin: f64, z: f64, h: f64) -> Field {
    let boxes = lists.iter().map(|ops| ops_bounds(ops));
    let (lo, hi) = boxes.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))).expect("no parts");
    let mut lo = lo - V3::splat(margin);
    lo[2] = lo[2].max(z);
    Field::new(lo, hi + V3::splat(margin), h)
}

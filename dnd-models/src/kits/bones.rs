//! Bones of the undead figures (`detailed/undead.py`): skull, spine, ribcage, long bones and arms.
use crate::Cfg;
use crate::geom::{M3, V3, basis, interp, v};
use crate::kits::common::arclen;
use crate::kits::parts::Slab;
use crate::kits::place::Local;
use crate::kits::undead::spline;
use crate::sdf::{Cone, Ellipsoid, Op, Sphere, Tube, add, sub};

const RIB_W: [f64; 6] = [0.6, 0.8, 0.93, 1.0, 1.0, 0.93];
const RIB_D: [f64; 6] = [0.78, 0.9, 0.97, 1.0, 0.98, 0.9];

/// Tapered round tube along a Catmull-Rom spline through pts.
pub fn tube_op(pts: &[V3], r0: f64, r1: f64, k: f64) -> Op {
    let q = spline(pts, 5);
    let m = (q.len() - 1) as f64;
    add(Tube::new(&q, &(0..q.len()).map(|i| r0 + (r1 - r0) * i as f64 / m).collect::<Vec<_>>(), false), k)
}

/// Unit vector pointing out of the bend at joint j (the elbow or knee point).
pub fn bend_dir(a: V3, j: V3, b: V3, fallback: V3) -> V3 {
    let d = (j - a).unit() + (j - b).unit();
    if d.len() > 1e-3 { d.unit() } else { fallback.unit() }
}

/// Shoulder joint of the ribcage `ribcage_ops(c, r, s)` on side sx.
pub fn shoulder(c: V3, r: M3, s: f64, sx: f64) -> V3 {
    c + r * v(sx * 3.05, 0.0, 2.15) * s
}

/// The spine's path through that ribcage, bottom to top.
pub fn thorax_spine(c: V3, r: M3, s: f64) -> [V3; 4] {
    [-3.1, -1.0, 1.0, 2.9].map(|z| c + r * v(0.0, 1.55, z) * s)
}

/// Anatomical skull facing local -Y; c is the cranium centre. Returns (ops, info).
pub fn skull_ops(cfg: &Cfg, c: V3, r: M3, s: f64, jaw_open: f64, teeth: bool) -> Vec<Op> {
    let l = Local::new(c, r, s);
    let mut ops = Vec::new();
    ops.push(add(l.ell([0.0, 0.3, 0.1], [1.9, 2.3, 2.05]), 0.0)); // cranium
    ops.push(add(l.ell([0.0, -1.15, 0.5], [1.7, 1.1, 1.45]), 0.5)); // frontal bone
    ops.push(add(l.ell([0.0, 1.55, -0.75], [1.45, 0.9, 1.0]), 0.5)); // occiput
    ops.push(add(l.ell([0.0, -1.95, 0.0], [1.55, 0.42, 0.4]), 0.3)); // brow ridge
    ops.push(add(l.ell([0.0, -1.7, -1.45], [1.05, 0.85, 0.72]), 0.45)); // maxilla
    for sx in [-1.0, 1.0] {
        ops.push(add(l.ell([sx * 1.3, -1.6, -0.78], [0.55, 0.55, 0.42]), 0.25)); // cheekbones
        ops.push(add(l.cone([sx * 1.45, -1.3, -0.85], [sx * 1.85, 0.05, -0.75], cfg.r_feature(0.3) / s, cfg.r_feature(0.26) / s), 0.15)); // zygomatic arches
        ops.push(add(l.ell([sx * 1.7, 0.45, -1.25], [0.3, 0.42, 0.42]), 0.2)); // mastoid
    }
    // mandible, hinged at the temporomandibular joints and opened by jaw_open degrees
    let hinge = v(0.0, -0.05, -1.2);
    let (ca, sa) = (jaw_open.to_radians().cos(), jaw_open.to_radians().sin());
    let rj = M3([v(1.0, 0.0, 0.0), v(0.0, ca, sa), v(0.0, -sa, ca)]);
    let j = |q: V3| hinge + rj * (q - hinge);
    ops.push(add(l.ell_r((j(v(0.0, -1.8, -2.68))).0, [0.8, 0.55, 0.48], rj), 0.25)); // chin
    for sx in [-1.0, 1.0] {
        ops.push(add(
            l.cone((j(v(sx * 0.55, -1.75, -2.68))).0, (j(v(sx * 1.4, -0.5, -2.58))).0, cfg.r_feature(0.4) / s, cfg.r_feature(0.36) / s),
            0.2,
        )); // mandible body
        ops.push(add(
            l.cone((j(v(sx * 1.4, -0.5, -2.58))).0, (j(v(sx * 1.6, -0.12, -1.35))).0, cfg.r_feature(0.36) / s, cfg.r_feature(0.3) / s),
            0.15,
        )); // ramus
        ops.push(add(
            l.cone((j(v(sx * 1.42, -0.6, -2.0))).0, (j(v(sx * 1.4, -0.95, -1.5))).0, cfg.r_feature(0.22) / s, cfg.r_feature(0.18) / s),
            0.1,
        )); // coronoid process
    }
    for sx in [-1.0, 1.0] {
        // orbits, spaced so that the bridge of the nose between them stays thicker than the minimum feature
        ops.push(sub(l.sphere([sx * 0.85, -2.1, -0.35], cfg.pick(0.54, 0.44)), 0.12));
        ops.push(sub(l.sphere([sx * 0.8, -1.62, -0.42], cfg.pick(0.46, 0.38)), 0.15));
        ops.push(sub(l.ell([sx * 2.05, -0.55, -0.25], [0.35, 0.8, 0.7]), 0.3)); // temporal fossa
    }
    for sx in [-1.0, 1.0] {
        // nasal aperture: an inverted heart (the two lobes overlap, so no paper-thin septum)
        ops.push(sub(l.cone([sx * 0.1, -2.42, -0.82], [sx * 0.2, -2.42, -1.3], 0.17, 0.24), 0.06));
    }
    if teeth {
        for i in 0..8 {
            // upper teeth
            let aa = (-60.0 + i as f64 * (120.0 / 7.0)).to_radians();
            ops.push(add(
                l.ell(
                    [0.92 * aa.sin(), -1.62 - 0.88 * aa.cos(), -2.08],
                    [cfg.r_feature(0.19) / s, cfg.r_feature(0.16) / s, cfg.r_feature(0.3) / s],
                ),
                0.03,
            ));
        }
        for i in 0..8 {
            // lower teeth
            let aa = (-58.0 + i as f64 * (116.0 / 7.0)).to_radians();
            ops.push(add(
                l.ell_r(
                    (j(v(0.82 * aa.sin(), -1.55 - 0.8 * aa.cos(), -2.2))).0,
                    [cfg.r_feature(0.18) / s, cfg.r_feature(0.15) / s, cfg.r_feature(0.27) / s],
                    rj,
                ),
                0.03,
            ));
        }
    }
    ops
}

/// Vertebral column along a spline through pts (sacrum to skull); back: unit vector toward the back. anatomical: regional vertebrae instead of uniform beads. Lumbar: broad, squat bodies, hatchet-shaped spinous processes standing straight back and long flat transverse processes. Thoracic: long spinous blades slanting down over the vertebra below like shingles, transverse processes angled back to meet the ribs. Cervical: small bodies, short forked spines. The bodies stand on a narrower disc core, so the column shows a waist between vertebrae.
pub fn spine_ops(cfg: &Cfg, pts: &[V3], back: V3, r_lo: f64, r_hi: f64, pitch: f64) -> Vec<Op> {
    let q = spline(pts, 16);
    let s = arclen(&q);
    let total = s[s.len() - 1];
    let n = usize::max(3, (total / pitch) as usize);
    let mut ops = Vec::new();
    let back = back.unit();
    for i in 0..(n + 1) {
        let t = i as f64 / n as f64;
        let si = t * total;
        let p = V3(std::array::from_fn(|k| interp(si, &s, &q.iter().map(|q| q[k]).collect::<Vec<_>>())));
        let j = s.partition_point(|&x| x < si).clamp(1, q.len() - 1);
        let tg = (q[j] - q[j - 1]).unit();
        let rb = (r_lo + (r_hi - r_lo) * t).max(cfg.r_feature(0.45));
        let m = basis(tg, back);
        ops.push(add(Ellipsoid(p, v(rb, rb * 0.82, pitch * 0.36), m), 0.08)); // vertebral body
        if 0 < i && i < n {
            let (b, a) = (m.0[1], m.0[0]);
            ops.push(add(Cone(p + b * rb * 0.5, p + b * (rb + 0.65) - tg * 0.3, cfg.r_feature(0.27), cfg.r_feature(0.2)), 0.08)); // spinous
            if t < 0.82 {
                for sx in [-1.0, 1.0] {
                    // transverse processes
                    ops.push(add(
                        Cone(p + a * sx * rb * 0.5, p + a * sx * (rb + 0.4) + b * 0.25, cfg.r_feature(0.22), cfg.r_feature(0.18)),
                        0.06,
                    ));
                }
            }
        }
    }
    ops.push(tube_op(
        &q.iter().step_by(8).copied().chain(q.last().copied()).collect::<Vec<_>>(),
        cfg.r_feature(r_lo * 0.62),
        cfg.r_feature(r_hi * 0.66),
        0.1,
    )); // disc core: keeps the column one body
    ops
}

/// Rib cage, sternum, clavicles and scapulae in the chest frame (local -Y forward, spine at local y = +1.45). droop > 0 slopes each bony rib down from the spine toward the front (more on the lower ribs) so the costal cartilage climbs back up to the sternum, as in a real thorax; 0 keeps the original level hoops. curved_scapula: shoulder blades curved round the back of the thorax (ScapulaShell) with a bowed medial border, a thickened lateral border, the spine standing proud to a flat acromion over the shoulder joint and a coracoid process hooking forward under the clavicle; False keeps the flat triangular slabs. Returns (ops, info) with the shoulder joints and the spine path through the thorax.
pub fn ribcage_ops(cfg: &Cfg, c: V3, r: M3, s: f64, rr: f64, droop: f64) -> Vec<Op> {
    let l = Local::new(c, r, s);
    let p = |q: V3| l.p(q[0], q[1], q[2]);
    let rr = cfg.r_feature(rr);
    let mut ops = Vec::new();
    for i in 0..6 {
        let z0 = 2.5 - 0.98 * i as f64;
        let (w, d) = (RIB_W[i], RIB_D[i]);
        let dr = droop * (0.75 + 0.1 * i as f64); // how far the front of the bony rib sits below its plain position
        for sx in [-1.0, 1.0] {
            let mut pts =
                vec![v(sx * 0.42, 1.45, z0), v(sx * 1.35 * w, 1.78, z0 - 0.15 - dr * 0.15), v(sx * 2.45 * w, 0.45, z0 - 0.5 - dr * 0.55)];
            if i <= 3 {
                // true ribs: costal cartilage to the sternum
                let zs = 1.7 - 0.62 * i as f64;
                pts.extend([
                    v(sx * 2.0 * w, -1.3 * d, (z0 - 0.5 + zs) / 2.0 - 0.45 - dr),
                    v(sx * 0.95, -1.88, zs - 0.05 - dr * 0.35),
                    v(sx * 0.3, -2.0, zs),
                ]);
                ops.push(tube_op(&pts.iter().map(|&q| p(q)).collect::<Vec<_>>(), rr, cfg.r_feature(rr * 0.85), 0.06));
            } else if i == 4 {
                pts.extend([
                    v(sx * 2.0 * w, -1.25 * d, z0 - 1.05 - dr * 0.6),
                    v(sx * 1.1, -1.8, -1.85 - dr * 0.25),
                    v(sx * 0.3, -2.0, -1.05),
                ]);
                ops.push(tube_op(&pts.iter().map(|&q| p(q)).collect::<Vec<_>>(), rr, cfg.r_feature(rr * 0.8), 0.06));
            } else {
                // floating rib
                pts.push(v(sx * 1.9 * w, -0.7, z0 - 0.85 - dr * 0.6));
                ops.push(tube_op(&pts.iter().map(|&q| p(q)).collect::<Vec<_>>(), rr, cfg.r_feature(rr * 0.75), 0.06));
            }
        }
    }
    // sternum: manubrium, body, xiphoid
    ops.push(add(l.ell([0.0, -2.0, 1.85], [0.62, 0.36, 0.45]), 0.15));
    ops.push(add(l.ell([0.0, -2.05, 0.35], [0.42, 0.36, 1.45]), 0.2));
    ops.push(add(l.cone([0.0, -2.05, -1.05], [0.0, -1.9, -1.6], 0.24 / s * 1.1, cfg.r_feature(0.2) / s), 0.1));
    let th = cfg.pick(0.78, 1.1);
    for sx in [-1.0, 1.0] {
        ops.push(tube_op(
            &[p(v(sx * 0.55, -2.0, 2.15)), p(v(sx * 1.6, -1.75, 2.6)), p(v(sx * 2.9, -0.6, 2.72))],
            cfg.r_feature(0.33),
            cfg.r_feature(0.33),
            0.1,
        )); // clavicle
        let tri = [p(v(sx * 0.85, 2.08, 2.4)), p(v(sx * 2.85, 0.95, 2.55)), p(v(sx * 1.3, 2.02, -0.75))];
        ops.push(add(Slab(tri, th), 0.12)); // scapula blade
        ops.push(tube_op(
            &[p(v(sx * 0.95, 2.18, 1.75)), p(v(sx * 2.0, 1.75, 2.2)), p(v(sx * 2.9, 0.95, 2.55))],
            cfg.r_feature(0.3),
            cfg.r_feature(0.3),
            0.1,
        )); // spine of scapula
        ops.push(add(Sphere(p(v(sx * 2.95, 0.15, 2.45)), 0.42), 0.15)); // acromion / glenoid
    }
    ops
}

fn joint_end(end: V3, inward: V3, side: V3, r: f64, kind: &str) -> Vec<Op> {
    let mut ops = Vec::new();
    if kind == "condyle" {
        // two rounded knuckles side by side across the joint
        for s in [-1.0, 1.0] {
            ops.push(add(Sphere(end + side * s * r * 0.72 + inward * r * 0.3, r * 0.95), 0.25));
        }
    } else if kind == "plateau" {
        ops.push(add(Ellipsoid(end + inward * r * 0.55, v(r * 1.3, r * 1.55, r * 0.7), basis(inward, side)), 0.3));
    } else if kind == "head" {
        ops.push(add(Sphere(end + inward * r * 0.4, r * 1.3), 0.3));
    } else if kind == "knob" {
        ops.push(add(Ellipsoid(end + inward * r * 0.4, v(r * 1.15, r * 1.35, r * 0.85), basis(inward, side)), 0.25));
    }
    ops
}

/// Long bone from a to b: a shaft waisted in the middle, with joint ends of the given kinds.
pub fn long_bone_ops(cfg: &Cfg, a: V3, b: V3, r: f64, side: V3, top: &str, bottom: &str) -> Vec<Op> {
    let d = (b - a).unit();
    let side = (side - d * side.dot(d)).unit();
    let m = (a + b) / 2.0;
    let r = cfg.r_haft(r);
    let rw = cfg.r_feature(r * 0.82); // waist of the shaft
    let mut ops = vec![add(Cone(a + d * r * 0.5, m, r, rw), 0.0), add(Cone(m, b - d * r * 0.5, rw, r), 0.0)];
    ops.extend(joint_end(a, d, side, r, top));
    ops.extend(joint_end(b, -d, side, r, bottom));
    ops
}

/// Humerus, radius and ulna. lateral: unit vector away from the body.
pub fn arm_ops(cfg: &Cfg, s: V3, e: V3, w: V3, lateral: V3, r: f64) -> Vec<Op> {
    let mut ops = long_bone_ops(cfg, s, e, r, lateral, "head", "condyle");
    let out = bend_dir(s, e, w, -lateral); // back of the elbow
    let fd = (w - e).unit();
    let side = out.cross(fd).unit();
    for (ss, rr) in [(-1.0, 0.34), (1.0, 0.31)] {
        // ulna on the back, radius in front
        let a = e + side * ss * 0.28 - out * 0.05;
        let b = w + side * ss * 0.3;
        ops.extend(long_bone_ops(cfg, a, b, rr, side, "none", "knob"));
    }
    ops.push(add(Sphere(e + out * 0.42, 0.42), 0.2)); // olecranon
    ops
}

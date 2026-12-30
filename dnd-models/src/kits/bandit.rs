//! Lean human anatomy, heads, masks, gripping hands, clothing and a tricorn. From `detailed/bandit_kit.py` and
//! `detailed/bandit_captain.py`; joints as in `kits::pose`.
use crate::geom::{basis, frame, linspace, rot, v, M3, UP, V3};
pub use crate::kits::human::grip_ops;
use crate::kits::common;
use crate::kits::courtly::Sampled;
use crate::kits::folk::Local;
use crate::kits::limbs::{chain, chain_even};
use crate::kits::pose::{self, Joints};
use crate::kits::prims::{self, Blade, TricornBrim};
use crate::kits::undead;
use crate::sdf::{add, cuts, rod, sub, Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere, Tube};
use crate::Cfg;
use std::f64::consts::PI;

/// Ellipsoid along segment a-b at fraction t; radii (side, toward `up`, along the segment).
pub fn seg_ell(a: V3, b: V3, t: f64, radii: V3, off: V3, up: V3) -> Ellipsoid {
    let (u, vv, w) = frame(b - a, up.perp((b - a).unit()));
    Ellipsoid(a + (b - a) * t + off, radii, M3([u, vv, w]))
}

/// Trapezius slopes, neck cords and Adam's apple; to add after human.torso_ops.
pub fn torso_extra_ops(jt: &Joints) -> Vec<Op> {
    let (s, rc) = (jt.s, jt.rc);
    let pc = |q: V3| jt.chest + rc * (q * s);
    let neck = jt.neck;
    let up = rc * UP;
    let fwd = rc * v(0.0, -1.0, 0.0);
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        let sh = jt.sh[sx];
        // trapezius: a sloping wedge from the side of the neck to the top of the shoulder
        ops.push(add(
            Cone(neck + rc * (v(sx * 0.55, 0.35, -0.1) * s), sh + up * 0.55 * s + rc * (v(-sx * 0.4, 0.2, 0.0) * s), 0.85 * s, 0.75 * s),
            0.6 * s,
        ));
        // sternocleidomastoid: from behind the ear down to the top of the sternum
        let ear = jt.head + jt.rh * (v(sx * 1.45, 0.25, -1.2) * jt.hs);
        ops.push(add(Cone(ear, pc(v(sx * 0.3, -0.95, 2.75)), 0.36 * s, 0.3 * s), 0.3 * s));
    }
    ops.push(add(Ellipsoid(neck + fwd * 0.75 * s - up * 0.15 * s + jt.rh * v(0.0, -0.15, 0.6) * s, v(0.26, 0.24, 0.36) * s, rc), 0.18 * s));
    ops
}

/// Arm from the shoulder to the wrist with modelled muscle groups (see module notes).
pub fn arm_ops(jt: &Joints, sx: f64, sleeve: f64, bare_forearm: bool) -> Vec<Op> {
    let s = jt.s;
    let (ss, e, w) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx]);
    let (ua, fa) = (e - ss, w - e);
    let fl_u = fa.perp(ua.unit()); // flexion side of the upper arm (toward the forearm)
    let fl_f = (-ua).perp(fa.unit()); // flexion side of the forearm
    let out_f = fa.cross(fl_f).unit() * sx;
    let fwd = v(0.0, -1.0, 0.0);
    let m = 1.0 + 0.7 * (sleeve - 1.0); // muscles under cloth: less inflated than the old tube sleeves
    let mf = if bare_forearm { 1.0 } else { m };
    let kk = 1.0 + 0.6 * (m - 1.0); // looser cloth: softer blends
    let sm = |r: V3| r * s * m;
    vec![
        add(Cone(ss, e, 0.98 * s * m, 0.74 * s * m), 0.45 * kk),
        add(Sphere(e, 0.74 * s * m), 0.3 * kk),
        add(Cone(e, w, 0.8 * s * mf, 0.5 * s * (1.0 + 0.5 * (mf - 1.0))), 0.35 * kk),
        add(seg_ell(ss, e, 0.12, sm(v(1.08, 1.08, 1.3)), v(0.0, 0.0, 0.0), v(0.0, -1.0, 0.0)), 0.45 * kk), // deltoid, middle head
        add(seg_ell(ss, e, 0.2, sm(v(0.75, 0.7, 1.25)), fwd * 0.55 * s, v(0.0, -1.0, 0.0)), 0.35 * kk),    // deltoid, front head
        add(seg_ell(ss, e, 0.2, sm(v(0.75, 0.7, 1.25)), -fwd * 0.55 * s, v(0.0, -1.0, 0.0)), 0.35 * kk),   // deltoid, rear head
        add(seg_ell(ss, e, 0.56, sm(v(0.78, 0.8, 1.35)), fl_u * 0.32 * s, fl_u), 0.35 * kk),               // biceps
        add(seg_ell(ss, e, 0.45, sm(v(0.8, 0.8, 1.7)), -fl_u * 0.3 * s, fl_u), 0.4 * kk),                  // triceps
        add(Sphere(e - fl_u * 0.45 * s * m, 0.48 * s * m), 0.25 * kk),                                     // olecranon
        add(seg_ell(e, w, 0.22, v(0.82, 0.78, 1.25) * s * mf, (out_f * 0.3 + fl_f * 0.2) * s, fl_f), 0.35 * kk), // brachioradialis
        add(seg_ell(e, w, 0.3, v(0.78, 0.72, 1.45) * s * mf, (-out_f * 0.22 + fl_f * 0.12) * s, fl_f), 0.35 * kk), // flexors
        add(seg_ell(e, w, 0.92, v(0.6, 0.42, 0.6) * s, v(0.0, 0.0, 0.0), fl_f), 0.25),                     // flattened wrist
    ]
}

/// Leg from the hip to the ankle: quadriceps, vastus medialis, hamstrings, kneecap, calf.
pub fn leg_ops(jt: &Joints, sx: f64, trouser: f64) -> Vec<Op> {
    let s = jt.s;
    let (hp, k, a) = (jt.hip[sx], jt.knee[sx], jt.ankle[sx]);
    let (th, sh) = (k - hp, a - k);
    let toe = jt.toe[sx];
    let fwd_t = toe.perp(th.unit()); // front of the thigh (the knee points along the toe)
    let fwd_s = toe.perp(sh.unit());
    let inner = v(-sx, 0.0, 0.0).perp(th.unit());
    let m = trouser;
    let sm = |r: V3| r * s * m;
    vec![
        add(Cone(hp, k, 1.55 * s * m, 0.95 * s * m), 0.55),
        add(seg_ell(hp, k, 0.42, sm(v(1.3, 1.25, 2.55)), fwd_t * 0.32 * s, fwd_t), 0.55), // quadriceps
        add(seg_ell(hp, k, 0.8, sm(v(0.62, 0.6, 0.95)), (fwd_t * 0.32 + inner * 0.45) * s, fwd_t), 0.35), // vastus medialis
        add(seg_ell(hp, k, 0.5, sm(v(1.15, 1.05, 2.3)), -fwd_t * 0.38 * s, fwd_t), 0.5),  // hamstrings
        add(Sphere(k, 0.9 * s * m), 0.4),
        add(
            Ellipsoid(
                k + fwd_s * 0.62 * s * m + sh.unit() * 0.1 * s,
                sm(v(0.52, 0.4, 0.55)),
                M3([frame(sh, fwd_s).0, frame(sh, fwd_s).1, frame(sh, fwd_s).2]),
            ),
            0.25,
        ), // kneecap
        add(Cone(k, a, 0.92 * s * m, 0.62 * s), 0.4),
        add(seg_ell(k, a, 0.3, sm(v(0.98, 0.92, 1.75)), -fwd_s * 0.38 * s, fwd_s), 0.45), // calf
        add(seg_ell(k, a, 0.86, v(0.62, 0.6, 0.85) * s, -fwd_s * 0.12 * s, fwd_s), 0.3),  // Achilles / slim ankle
    ]
}

/// Cut leather boot; sole_fdm: half thickness (x scale) of the sole in FDM mode. Returns (body ops, detail ops).
pub fn boot_ops(cfg: &Cfg, jt: &Joints, sx: f64, ground: f64, top: f64, cuff: bool, sole_fdm: f64) -> (Vec<Op>, Vec<Op>) {
    let s = jt.s;
    let (kk, aa) = (jt.knee[sx], jt.ankle[sx]);
    let f = jt.toe[sx];
    let f = v(f[0], f[1], 0.0).unit();
    let sd = f.cross(UP);
    let m = basis(UP, f); // columns: side, forward, up
    let at = |p: V3, z: f64| v(p[0], p[1], ground + z * s);
    let tp = aa + (kk - aa) * top;
    let mut body = vec![
        add(Cone(aa - (tp - aa) * 0.05, tp, 0.8 * s, 0.98 * s), 0.25),                // shaft
        add(Ellipsoid(at(aa - f * 0.4 * s, 0.95), v(0.78, 0.88, 0.95) * s, m), 0.35), // heel
        add(Cone(aa - v(0.0, 0.0, 0.25 * s), at(aa + f * 1.75 * s, 0.78), 0.85 * s, 0.68 * s), 0.4), // instep
        add(Ellipsoid(at(aa + f * 1.45 * s, 0.58), v(0.9, 1.55, 0.6) * s, m), 0.35),  // ball of the foot
        add(Ellipsoid(at(aa + f * 2.45 * s + sd * 0.08 * s, 0.5), v(0.72, 0.8, 0.48) * s, m), 0.3), // tapered toe
    ];
    let mut det = Vec::new();
    let sole_c = at(aa + f * 1.0 * s, 0.16);
    let st = cfg.pick(0.16, sole_fdm);
    // sole
    det.push(add(Cuboid(sole_c + f * 0.2 * s + v(0.0, 0.0, 0.5 * (st - 0.16) * s), v(0.98, 2.15, st) * s, 0.12 * s, m), 0.06));
    // heel block
    det.push(add(Cuboid(at(aa - f * 0.45 * s, 0.32), v(0.75, 0.62, 0.3) * s, 0.12 * s, m), 0.05));
    // welt groove round the foot
    let pts = linspace(-60.0, 240.0, 16)
        .map(f64::to_radians)
        .map(|q| at(aa + f * (1.0 + 2.0 * q.sin()) * s + sd * 0.95 * q.cos() * s * (if q.sin() > 0.6 { 0.85 } else { 1.0 }), 0.38))
        .collect::<Vec<_>>();
    for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
        det.push(sub(rod(a, b, 0.065 * s), 0.03));
    }
    // slouch folds round the shaft above the ankle
    for (k, z) in [0.2, 0.42, 0.66].into_iter().enumerate() {
        let c0 = aa + (tp - aa) * z;
        let a0 = ((25 + 70 * k) as f64).to_radians();
        for sg in [-1.0, 1.0] {
            let d0 = f * a0.cos() + sd * (sg * a0.sin());
            let d1 = f * (a0 + 1.0).cos() + sd * (sg * (a0 + 1.0).sin());
            det.push(sub(rod(c0 + d0 * 0.88 * s, c0 + d1 * 0.9 * s + v(0.0, 0.0, 0.18 * s), 0.07 * s), 0.05));
        }
    }
    if cuff {
        body.push(add(Cone(tp - (tp - aa) * 0.16, tp + (tp - aa) * 0.04, 1.12 * s, 1.2 * s), 0.1));
    }
    (body, det)
}

/// Naturalistic adult head on a figure's joints (`head_at`).
pub fn head_ops(cfg: &Cfg, jt: &Joints, masked: bool, hair: bool, jaw: f64, age: f64, ears: bool) -> (Vec<Op>, Vec<Op>) {
    head_at(cfg, (jt.head, jt.rh, jt.hs), masked, hair, jaw, age, ears)
}

/// Naturalistic adult head at c, turned by r0, of size s; jaw: width of the jaw and chin, 1 for an average one, never 0.
/// Returns (body ops, detail ops).
pub fn head_at(
    cfg: &Cfg,
    (c, r0, s): (V3, M3, f64),
    masked: bool,
    hair: bool,
    jaw: f64,
    age: f64,
    ears: bool,
) -> (Vec<Op>, Vec<Op>) {
    assert!(jaw > 0.0, "a jaw of no width turns the chin into a block (#2114)");
    let p = |q: V3| c + r0 * (q * s);
    let e = |q: V3, r: V3, rr: M3| Ellipsoid(p(q), r * s, r0 * rr);
    let mut body = vec![
        add(e(v(0.0, 0.3, 0.2), v(1.82, 2.2, 2.15), M3::ID), 0.0),            // cranium
        add(e(v(0.0, -0.95, -0.65), v(1.42, 1.35, 1.45), M3::ID), 0.6),       // midface
        add(e(v(0.0, -1.92, 0.42), v(1.3, 0.36, 0.3), M3::ID), 0.3),          // brow ridge
        add(e(v(0.0, -1.85, -1.95), v(0.62 * jaw, 0.45, 0.5), M3::ID), 0.35), // chin
    ];
    for sx in [-1.0, 1.0] {
        // ramus
        body.push(add(Cone(p(v(sx * 1.3, 0.15, -0.95)), p(v(sx * 1.2 * jaw, -0.55, -1.85)), 0.5 * s, 0.48 * s), 0.35));
        // jaw line
        body.push(add(Cone(p(v(sx * 1.2 * jaw, -0.55, -1.85)), p(v(sx * 0.5, -1.72, -2.05)), 0.48 * s, 0.4 * s), 0.35));
        body.push(add(e(v(sx * 1.0, -1.55, -0.45), v(0.58, 0.55, 0.38), rot(0.0, 0.0, -sx * 20.0)), 0.3));
        // cheekbone
    }
    let mut det = Vec::new();
    det.push(sub(Sphere(p(v(0.0, -2.32, 0.42)), 0.2 * s), 0.12)); // glabella notch
    for sx in [-1.0, 1.0] {
        det.push(sub(e(v(sx * 1.62, -0.75, 0.75), v(0.32, 0.8, 0.6), M3::ID), 0.3)); // temple
                                                                                     // eye socket under the brow
        det.push(sub(e(v(sx * 0.62, -2.12, 0.0), v(0.46, 0.34, 0.3), M3::ID), 0.12));
        // eyeball, filling the opening between the lids
        det.push(add(Sphere(p(v(sx * 0.62, -1.9, -0.03)), 0.31 * s), 0.03));
        // lids: below the FDM minimum feature, dropped there
        if !cfg.fdm {
            // lids frame an open eye: the upper lid sits high on the eyeball with its crease under the
            // brow, the lower lid low, so a band of eyeball shows between them instead of a shut slit
            det.push(add(e(v(sx * 0.62, -2.0, 0.22), v(0.4, 0.19, 0.1), rot(14.0, 0.0, 0.0)), 0.05)); // upper lid
            det.push(add(e(v(sx * 0.62, -1.96, -0.27), v(0.33, 0.13, 0.07), M3::ID), 0.06)); // lower lid
            det.push(sub(e(v(sx * 0.62, -2.13, 0.36), v(0.36, 0.1, 0.05), M3::ID), 0.04));
            // lid crease
        }
        if ears {
            det.extend(ear_ops(cfg, &p, r0, s, sx));
        }
    }
    // nose: bridge, tip and (if visible) nostril wings
    det.push(add(Cone(p(v(0.0, -2.15, 0.2)), p(v(0.0, -2.55, -0.72)), 0.2 * s, 0.27 * s), 0.12));
    det.push(add(Sphere(p(v(0.0, -2.6, -0.78)), 0.27 * s), 0.1));
    if !masked {
        for sx in [-1.0, 1.0] {
            det.push(add(e(v(sx * 0.3, -2.36, -0.86), v(0.2, 0.22, 0.17), M3::ID), 0.08)); // nostril wing
                                                                                           // nostril
            det.push(sub(Sphere(p(v(sx * 0.17, -2.5, -1.02)), 0.09 * s), 0.03));
            // nasolabial fold
            det.push(sub(rod(p(v(sx * 0.48, -2.28, -0.82)), p(v(sx * 0.68, -2.1, -1.45)), 0.07 * s), 0.05));
        }
        det.push(sub(rod(p(v(0.0, -2.42, -1.08)), p(v(0.0, -2.36, -1.27)), 0.07 * s), 0.04)); // philtrum
        let lt = cfg.pick(1.0, 1.6); // FDM: fuller lips that stay above the minimum feature
        det.push(add(e(v(0.0, -2.22, -1.34), v(0.5, 0.2, 0.11 * lt), M3::ID), 0.05 * lt)); // upper lip
        det.push(add(e(v(0.0, -2.16, -1.56), v(0.42, 0.2, 0.14 * lt), M3::ID), 0.05 * lt)); // lower lip
        det.push(sub(rod(p(v(-0.52, -2.3, -1.45)), p(v(0.52, -2.3, -1.45)), 0.06 * s), 0.03)); // mouth line
        det.push(sub(e(v(0.0, -2.1, -1.83), v(0.35, 0.12, 0.08), M3::ID), 0.06)); // mentolabial groove
        if age > 0.0 {
            // crow's feet and a deeper fold under the eye
            for sx in [-1.0, 1.0] {
                for dz in [-0.1, 0.08] {
                    det.push(sub(rod(p(v(sx * 1.05, -1.82, dz)), p(v(sx * 1.35, -1.55, dz - 0.12)), 0.05 * s), 0.03));
                }
            }
        }
    }
    if hair {
        body.push(add(e(v(0.0, 0.45, 0.55), v(1.92, 2.25, 2.0), M3::ID), 0.3));
    }
    (body, det)
}

/// Ear: a flat shell with a rolled helix rim, a hollow concha and a lobe.
pub fn ear_ops(cfg: &Cfg, p: &dyn Fn(V3) -> V3, r: M3, s: f64, sx: f64) -> Vec<Op> {
    let c = v(sx * 1.78, 0.3, -0.4);
    let re = r * rot(0.0, 0.0, -sx * 20.0);
    let t = cfg.pick(0.26, 0.5);
    let mut ops = vec![add(Ellipsoid(p(c), v(t, 0.5, 0.78) * s, re), 0.12)];
    let rim = linspace(-20.0, 178.0, 10)
        .map(f64::to_radians)
        .map(|a| p(v(sx * (1.82 + 0.1 * a.cos().powi(2)), 0.3 + 0.48 * a.sin(), -0.35 + 0.72 * a.cos())))
        .collect::<Vec<_>>();
    for (a, b) in rim.windows(2).map(|w| (w[0], w[1])) {
        ops.push(add(rod(a, b, cfg.r_feature(0.12 * s)), 0.05));
    }
    ops.push(add(Sphere(p(v(sx * 1.85, 0.38, -1.1)), cfg.r_feature(0.2 * s)), 0.08)); // lobe
    if !cfg.fdm {
        ops.push(sub(Ellipsoid(p(v(sx * 2.0, 0.22, -0.45)), v(0.14, 0.24, 0.3) * s, re), 0.05));
        // concha
    }
    ops
}

/// Cloth face mask (with head_ops(masked=True)): the shape of human.mask_ops, but folded the way cloth
/// tied over a face falls. The cloth hangs from the bridge of the nose, so the folds run diagonally
/// from under the nose tip to the jaw (a V either side), and loose cloth sags in a shallow loop under
/// the chin. The old horizontal folds sat at mouth height and read as a grinning mouth.
pub fn mask_ops(cfg: &Cfg, jt: &Joints, top: f64) -> (Vec<Op>, Vec<Op>) {
    let s = jt.hs;
    let (ops, _) = pose::mask_ops(jt, top, 0);
    let p = |q: V3| jt.on_head(q);
    let (cy, rr, cz, rz) = (-0.68, 1.9, -1.15, 1.8); // cloth ellipsoid of human.mask_ops (local head units)
    let on_cloth = |a: f64, z: f64| {
        let f = (1.0 - ((z - cz) / rz).powi(2)).max(0.05).sqrt();
        p(v(a.sin() * 1.92 * f, cy - a.cos() * (rr * f + 0.03), z))
    };
    let mut det = Vec::new();
    let folds = [(0.18, -0.85, 0.95, -2.05, 0.085), (0.12, -1.3, 0.55, -2.15, 0.07)];
    for sx in [-1.0, 1.0] {
        // main diagonal fold from beside the nose tip down and out to the jaw, and a shorter one inside it
        // (FDM: the main fold only; the grooves leave ridges between them under the FDM minimum)
        for (a0, z0, a1, z1, r) in folds[..cfg.choose(2, 1)].iter().copied() {
            let pts =
                linspace(0.0, 1.0, 6).map(|u| on_cloth(sx * (a0 + (a1 - a0) * u), z0 + (z1 - z0) * u - 0.12 * (PI * u).sin())).collect::<Vec<_>>();
            let rad = [0.4, 0.85, 1.0, 1.0, 0.8, 0.45].into_iter().map(|q| r * s * q).collect::<Vec<_>>();
            det.extend(cuts(chain(&pts, &rad, 0.05 * s)));
        }
    }
    // a slack loop under the chin (a second, lower one cut the mask's bottom edge thin)
    for (z, w) in [(-2.0, 0.7)] {
        let pts = linspace(-w, w, 7).map(|a| on_cloth(a, z - 0.22 * (a * 1.6).cos())).collect::<Vec<_>>();
        let rad = linspace(-w, w, 7).map(|a| 0.075 * s * (0.45 + 0.55 * (a * 1.6 / w * 0.9).cos())).collect::<Vec<_>>();
        det.extend(cuts(chain(&pts, &rad, 0.05 * s)));
    }
    (ops, det)
}

/// Cloth laid over the torso: fills the hollows between the pectorals and over the sternum and
/// spine so a jerkin or coat reads as a garment hanging from the chest, not as bare muscle.
pub fn garment_ops(jt: &Joints, chest: f64) -> Vec<Op> {
    let (s, rc) = (jt.s, jt.rc);
    let pc = |q: V3| jt.chest + rc * (q * s);
    vec![
        add(Ellipsoid(pc(v(0.0, -0.35, -0.2)), v(3.15 * chest, 2.45 * chest, 3.0) * s, rc), 1.0 * s),
        add(Ellipsoid(pc(v(0.0, 0.5, -0.4)), v(3.0, 2.2, 3.1) * s, rc), 1.0 * s),
    ]
}

/// Armhole seams round both shoulders, a yoke seam across the shoulder blades and soft vertical
/// drape folds down the back (applied directly to the field).
pub fn garment_details(cfg: &Cfg, f: &mut Field, jt: &Joints, seams: bool, back_folds: usize) {
    let (s, rc) = (jt.s, jt.rc);
    let (up_c, fwd_c) = (rc * UP, rc * v(0.0, -1.0, 0.0));
    let rs = cfg.r_feature(0.1 * s);
    if seams {
        for sx in [-1.0, 1.0] {
            let (sh, el) = (jt.sh[sx], jt.elbow[sx]);
            let c0 = sh + (el - sh) * 0.06 + rc * v(-sx * 0.25, 0.0, 0.0) * s;
            let ring = pose::surface_ring(f, c0, el - sh, up_c, 20, 0.0, 3.5, None);
            for (a, b) in ring.iter().copied().zip(ring.iter().copied().cycle().skip(1)) {
                if (b - a).len() < 1.2 * s {
                    f.add(rod(a, b, rs), 0.05 * s);
                }
            }
        }
        let yoke = pose::surface_ring(f, jt.chest + up_c * 1.2 * s, up_c, -fwd_c, 11, 0.0, 7.0, Some((-1.1, 1.1)));
        for (a, b) in yoke.windows(2).map(|w| (w[0], w[1])) {
            f.add(rod(a, b, rs), 0.05 * s);
        }
    }
    for i in 0..back_folds {
        let x = (i as f64 - (back_folds as f64 - 1.0) / 2.0) * 1.1;
        let mut pts = Vec::new();
        for z in linspace(0.6, -3.6, 6) {
            if let Some(q) = f.surface_point(jt.chest + rc * v(x * 0.6, 0.0, z) * s, rc * v(x * 0.18, 1.0, 0.0).unit(), 7.0) {
                pts.push(q);
            }
        }
        for (k, (a, b)) in pts.windows(2).map(|w| (w[0], w[1])).enumerate() {
            let r = 0.07 + 0.05 * (k as f64) / (pts.len() as f64 - 2.0).max(1.0);
            f.sub(rod(a, b, r * s), 0.12 * s);
        }
    }
}

pub fn tricorn_ops(cfg: &Cfg, jt: &Joints) -> (Vec<Op>, Vec<Op>) {
    let (s, r) = (jt.hs, jt.rh);
    let p = |q: V3| jt.head + r * (q * s);
    let crown = Ellipsoid(p(v(0.0, 0.25, 1.55)), v(2.15, 2.35, 1.5) * s, r);
    let t = cfg.pick(0.8, 1.15);
    let brim = TricornBrim { c: p(v(0.0, 0.25, 0.95)), m: r, rc: 2.0 * s, r_out: 3.25 * s, t, rise: 1.75 * s, corner: 0.22 };
    let ops = vec![add(crown, 0.0), add(brim, 0.25 * s)];
    let mut det = Vec::new();
    let band = linspace(0.0, 2.0 * PI, 25).map(|a| p(v(2.2 * a.sin(), 0.25 - 2.4 * a.cos(), 1.12))).collect::<Vec<_>>();
    det.extend(chain_even(&band, cfg.r_feature(0.22 * s), 0.06 * s));
    // pinched crown top
    det.push(sub(Ellipsoid(p(v(0.0, 0.25, 3.05)), v(1.1, 1.4, 0.35) * s, r), 0.3 * s));
    // ostrich plume tucked into the band at the left: a bare quill rises from the band, the vane widens
    // as it sweeps up and back over the crown, and the soft tip droops and curls down past the back of
    // the brim (the old vane was as wide at the root as at the middle and stood up like a ribbon)
    let root = p(v(1.75, 0.15, 1.55));
    let pts = linspace(0.0, 1.0, 11)
        .map(|u| root + r * (v(0.45 * u - 0.15 * u.powi(3), 3.9 * u, 2.4 * (PI * u * 0.8).sin() - 0.6 * u.powi(3)) * s))
        .collect::<Vec<_>>();
    let hw = linspace(0.0, 1.0, 11)
        .map(|u| cfg.pick(0.16, 0.58).max(0.95 * (PI * (u * 1.12).min(1.0)).sin().powf(0.8) * (1.0 - 0.6 * u.powi(4))) * s)
        .collect::<Vec<_>>();
    let nrm = r * v(1.0, 0.0, 0.1).unit();
    let tp = cfg.pick(0.76, 1.15);
    det.push(add(Blade::new(&pts, &hw, tp, nrm), 0.06 * s));
    // quill, tapering
    det.extend(chain(&pts[..7], &linspace(0.24, 0.14, 7).map(|q| cfg.r_feature(q) * s).collect::<Vec<_>>(), 0.03));
    // barb grooves (dropped in FDM mode: lands under 1 mm)
    for i in 2..cfg.choose(10, 2) {
        let a = pts[i];
        let d = (pts[i + 1] - pts[i - 1]).unit();
        let up = nrm.cross(d).unit();
        for sg in [-1.0, 1.0] {
            // grooves on both faces (centred on the face, never inside the vane)
            for face in [-1.0, 1.0] {
                let o = nrm * face * (0.5 * tp + 0.02);
                det.push(sub(rod(a + up * sg * 0.2 * s + o, a + up * sg * hw[i] * 1.1 - d * 0.35 * s + o, 0.06 * s), 0.03));
            }
        }
    }
    (ops, det)
}

/// Cloth hood: two panels sewn along a centre-back seam, sitting close over the skull and sagging
/// behind it into a soft, drooping peak; a rolled hem round the face opening; a cowl that drapes over
/// the shoulders and dips to a point on the chest and the back; folds radiating from the opening and
/// hanging from the peak.
pub fn hood_ops(cfg: &Cfg, j: &Joints) -> (Vec<Op>, Vec<Op>) {
    let (s, rr) = (j.hs, j.rh);
    let p = |q: V3| j.head + rr * (q * s);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * s, rr);
    let up_w = v(0.0, 0.0, 1.0);
    let (rc, sc) = (j.rc, j.s);
    let fw = rr * v(0.0, -1.0, 0.0);
    let fw = (fw - up_w * fw.dot(up_w)).unit(); // facing direction, horizontal
    let hc = j.head;
    // slack cloth gathers into a soft point that falls back over the crown and lies down the back of the
    // hood under its own weight, rather than standing off the skull as a stub
    let peak_mid = hc - fw * 2.45 * s + up_w * 0.45 * s;
    let peak_tip = hc - fw * 2.75 * s - up_w * 1.25 * s;
    // loose over the skull, rounder and shallower (not an egg)
    // gathered cloth behind the crown
    // the point, draped down the back
    // sides fall to the shoulders (no egg-shaped column)
    // cowl on the shoulders
    let outer = crate::union![
        0.9 * s;
            e(v(0.0, 0.45, 0.15), v(2.3, 2.4, 2.3)),
            Cone(hc - fw * 1.2 * s + up_w * 1.2 * s, peak_mid, 1.3 * s, 0.75 * s),
            Cone(peak_mid, peak_tip, 0.75 * s, cfg.pick(0.34, 0.5) * s),
            Cone(hc - fw * 0.55 * s + up_w * 0.2 * s, j.neck - fw * 0.35 * s - up_w * 1.2 * sc, 2.2 * s, 2.42 * sc),
            Ellipsoid(j.neck + rc * (v(0.0, 0.35, 0.2) * sc), v(3.35, 2.75, 1.25) * sc, rc),
    ];
    let opening = crate::union![
        0.4 * s;
            e(v(0.0, -2.4, -0.62), v(1.6, 1.9, 1.95)),
            Cone(p(v(0.0, -2.7, -1.6)), p(v(0.0, -3.4, -4.2)), 1.3 * s, 1.7 * s),
    ]; // open at the throat
    let ops = vec![add(prims::Diff(outer, opening, 0.18 * s), 0.3)];
    let mut det: Vec<Op> = Vec::new();
    // rolled hem round the face opening
    // the rim lies where the opening ellipsoid meets the outer shell: sample it by bisection along y
    let mut rim: Vec<V3> = Vec::new();
    for a in (0..21).map(|i| (-100.0 + 10.0 * i as f64).to_radians()) {
        let (x, z) = (1.5 * a.sin(), -0.62 + 1.85 * a.cos());
        let (mut lo, mut hi) = (-4.0_f64, 2.0_f64);
        for _ in 0..30 {
            // find y where the opening surface is
            let m = 0.5 * (lo + hi);
            let vv = (x / 1.6).powi(2) + ((m + 2.4) / 1.9).powi(2) + ((z + 0.62) / 1.95).powi(2) - 1.0;
            if vv < 0.0 {
                lo = m;
            } else {
                hi = m;
            }
        }
        rim.push(p(v(x * 1.02, lo + 0.05, z)));
    }
    for (a, b) in rim[..rim.len() - 1].iter().copied().zip(rim[1..].iter().copied()) {
        det.push(add(Cone(a, b, cfg.pick(cfg.r_feature(0.14 * s), 0.6), cfg.pick(cfg.r_feature(0.14 * s), 0.6)), 0.1 * s));
    }
    // centre-back seam over the crown to the peak
    let seam = {
        let mut all: Vec<V3> =
            linspace(0.1, 0.75, 6).map(|t| p(v(0.0, 0.45 + 2.38 * t.sin(), 0.15 + 2.28 * t.cos()))).collect::<Vec<_>>();
        all.extend(vec![hc - fw * 1.6 * s + up_w * 1.85 * s, peak_mid - fw * 0.7 * s, peak_tip - fw * 0.28 * s]);
        all
    };
    for (a, b) in seam[..seam.len() - 1].iter().copied().zip(seam[1..].iter().copied()) {
        det.push(add(Cone(a, b, cfg.r_feature(0.13 * s), cfg.r_feature(0.13 * s)), 0.06 * s));
    }
    // hanging folds round the cowl
    for k in 0..12 {
        let ar = (-150.0 + 30.0 * k as f64).to_radians();
        let d = rc * v(ar.sin(), -ar.cos(), 0.0);
        let c0 = j.neck + rc * (v(0.0, 0.35, 0.2) * sc);
        let ridge = k % 2 == 1;
        let p0 = c0 + d * (if ridge { 2.55 } else { 2.3 }) * sc + rc * v(0.0, 0.0, if ridge { 0.35 } else { 0.9 }) * sc; // ridges start on the cowl, not as knobs on the hood
        let p1 = c0 + d * 3.2 * sc - rc * v(0.0, 0.0, 0.6) * sc;
        det.push(if ridge {
            add(Cone(p0, p1, 0.06 * s, 0.13 * s), 0.12 * s)
        } else {
            sub(Cone(p0, p1, 0.08 * s, 0.15 * s), 0.12 * s)
        });
    }
    // folds sagging from the peak
    // (projected onto the skull shell so they run along the cloth instead of tunnelling into it)
    let shell = |w: V3, out: f64| {
        let q = rr.inv(w - hc) / s - v(0.0, 0.45, 0.15);
        let q = q / q.zip(v(2.3, 2.4, 2.3), |a, b| a / b).len();
        p(q * (1.0 + out / 2.4) + v(0.0, 0.45, 0.15))
    };
    let side = fw.cross(up_w);
    for sx in [-1.0, 1.0] {
        if cfg.fdm {
            break;
        }
        // resin only: narrow grooves measure as thin walls at FDM size
        let a = vec![
            shell(hc + up_w * 1.9 * s - fw * 0.4 * s + side * sx * 0.9 * s, 0.03),
            shell(hc + up_w * 1.2 * s - fw * 1.6 * s + side * sx * 1.1 * s, 0.03),
            peak_mid + side * sx * 0.6 * s + up_w * 0.2 * s,
        ];
        for (p0, p1) in a[..a.len() - 1].iter().copied().zip(a[1..].iter().copied()) {
            det.push(sub(Cone(p0, p1, 0.1 * s, 0.07 * s), 0.06 * s));
        }
        let b = vec![
            shell(hc - fw * 0.9 * s + side * sx * 2.2 * s + up_w * 0.4 * s, 0.03),
            shell(hc - fw * 1.4 * s + side * sx * 2.2 * s - up_w * 0.9 * s, 0.03),
        ];
        det.push(sub(Cone(b[0], b[1], 0.11 * s, 0.08 * s), 0.08 * s));
    }
    (ops, det)
}

/// Soft folds radiating back from the face opening over the crown and down the sides. Traced on the
/// built hood surface (outermost crossing), so each groove has an even shallow depth along its length
/// instead of tunnelling in and out of the cloth. Resin only: they would thin the hood below the FDM
/// minimum beside the opening.
pub fn hood_folds(cfg: &Cfg, f: &mut Field, jt: &Joints) {
    if cfg.fdm {
        return;
    }
    let (s, rr) = (jt.hs, jt.rh);
    let cc = jt.head + rr * (v(0.0, 0.45, 0.15) * s);
    for a in [-72.0_f64, -46.0, -20.0, 8.0, 34.0, 60.0] {
        let ar = a.to_radians();
        let mut pts = Vec::new();
        for u in linspace(0.28, 1.0, 5) {
            let dl = v(ar.sin() * 0.95, -0.6 + 1.25 * u, ar.cos() * 0.95);
            if let Some(q) = f.surface_point(cc, rr * dl, 5.0 * s) {
                pts.push(q + rr * dl.unit() * 0.03);
            }
        }
        for (i, (p0, p1)) in pts.windows(2).map(|w| (w[0], w[1])).enumerate() {
            let r = (0.12 - 0.02 * i as f64) * s;
            f.sub(Cone(p0, p1, r, (r - 0.02 * s).max(0.05 * s)), 0.1 * s);
        }
    }
}

/// Flintlock (`detailed/pirate_captain.py`): grip centre c, barrel along a, `u` up.
pub fn pistol(cfg: &Cfg, f: &mut Field, c: V3, a: V3, u: V3, s: f64) {
    let a = a.unit();
    let u = (u - a * u.dot(a)).unit();
    let sd = a.cross(u);
    let at = |x: f64, y: f64, z: f64| c + (a * x + u * y + sd * z) * s;
    let rb = cfg.pick(0.36, 0.55);
    f.add(
        Tube::new(
            &undead::spline(
                &[at(-0.75, -1.35, 0.0), at(-0.35, -0.3, 0.0), at(0.25, 0.65, 0.0), at(1.4, 0.85, 0.0), at(3.6, 0.95, 0.0)],
                4,
            ),
            &{
                let mut all: Vec<f64> = vec![0.52 * s; 5];
                all.extend(vec![0.55 * s; 7]);
                all.extend(vec![(0.4 * s).max(rb); 5]);
                all
            },
            false,
        ),
        0.05,
    ); // stock
    f.add(Cone(at(0.1, 1.3, 0.0), at(4.7, 1.3, 0.0), 0.45 * s, rb * s), 0.05); // barrel
    f.add(Ring(at(4.7, 1.3, 0.0), a.unit(), 0.36 * s, cfg.pick(0.26, 0.32) * s), 0.05); // muzzle ring
    if !cfg.choose(false, true) {
        f.sub(Cone(at(4.45, 1.3, 0.0), at(5.6, 1.3, 0.0), 0.2 * s, 0.2 * s), 0.02); // bore
    }
    for x in [2.0, 3.4] {
        f.add(Ring(at(x, 1.12, 0.0), a.unit(), 0.44 * s, 0.17 * s), 0.04);
    }
    f.add(Ellipsoid(at(-0.85, -1.6, 0.0), v(0.62, 0.62, 0.45) * s, basis(at(-0.85, -1.6, 0.0) - at(-0.35, -0.3, 0.0), a)), 0.05); // butt cap
    for z in [-1.0, 1.0] {
        // lock plate, cock and frizzen on both sides read as one mass from any view
        f.add(Cuboid(at(0.8, 0.95, 0.42 * z), v(0.95, 0.35, 0.16) * s, 0.08 * s, M3([a, u, sd])), 0.04);
    }
    f.add(
        Tube::new(&[at(0.3, 1.2, 0.25), at(-0.05, 1.95, 0.2), at(0.45, 2.3, 0.15)], &vec![cfg.pick(0.33, 0.55) * s; 3], false),
        0.05,
    );
    f.add(Tube::new(&[at(1.05, 1.5, 0.15), at(1.25, 2.1, 0.1)], &vec![cfg.pick(0.33, 0.55) * s; 2], false), 0.05);
    f.add(
        Tube::new(
            &undead::spline(&[at(1.6, 0.5, 0.0), at(1.2, -0.25, 0.0), at(0.35, -0.2, 0.0)], 4),
            &vec![cfg.pick(0.2, 0.42) * s; 9],
            false,
        ),
        0.04,
    ); // trigger guard
}

/// `pistol` as a part of a figure that is made of a list of parts.
pub fn pistol_op(cfg: &Cfg, c: V3, a: V3, u: V3, s: f64) -> Op {
    let r = V3::splat(6.5 * s);
    let mut f = Field::new(c - r, c + r, cfg.vox(0.1));
    pistol(cfg, &mut f, c, a, u, s);
    add(Sampled(f), 0.04)
}

/// Dagger in the frame l: the blade runs up along z from the guard at the origin, the grip down from it. blade: its length; 0 leaves it out,
/// for one that is stuck in something up to its guard.
pub fn dagger(cfg: &Cfg, l: &Local, blade: f64) -> Vec<Op> {
    let r = cfg.r_haft(0.36 * l.s) / l.s;
    let mut o = vec![
        add(l.cone([0.0, 0.0, 0.0], [0.0, 0.0, -1.9], r, r), 0.05),
        add(l.sphere([0.0, 0.0, -2.1], 1.5 * r), 0.05),
        add(l.cone([-0.95, 0.0, 0.0], [0.95, 0.0, 0.0], r, r), 0.05),
    ];
    if blade > 0.0 {
        let p = [l.p(0.0, 0.0, 0.0), l.p(0.0, 0.0, 0.7 * blade), l.p(0.0, 0.0, blade)];
        let w = 0.6 * l.s;
        o.push(add(common::Blade::new(&p, &[w, 0.85 * w, cfg.pick(0.22, 0.4)], cfg.pick(0.62, 1.0), l.dir(0.0, 1.0, 0.0)), 0.05));
    }
    o
}

/// Bandolier from the left shoulder to the right hip with five daggers in it, over a shirt.
pub fn bandolier(cfg: &Cfg, j: &Joints) -> Vec<Op> {
    let c = Local(j.chest, j.rc, j.s);
    let line = [[3.1, -1.1, 2.5], [1.6, -2.3, 1.2], [0.0, -2.6, -0.4], [-1.5, -2.35, -2.2], [-2.7, -1.5, -3.8]];
    let mut o = Vec::new();
    for w in [-0.45, 0.0, 0.45] {
        let q: Vec<[f64; 3]> = line.iter().map(|p| [p[0] + 0.65 * w, p[1], p[2] - 0.75 * w]).collect();
        o.push(add(c.tube(&q, &[cfg.pick(0.4, 0.5)]), 0.1));
    }
    for t in [0.65, 1.35, 2.0, 2.65, 3.3f64] {
        let (k, f) = (t as usize, t.fract());
        let p: [f64; 3] = std::array::from_fn(|i| line[k][i] + (line[k + 1][i] - line[k][i]) * f);
        let out = v(0.45 * p[0], -1.0, 0.0).unit();
        // hilt up, blade down in its sheath
        let m = basis(v(-0.45, 0.0, -1.0).perp(out), out);
        let q = c.p(p[0], p[1], p[2]) + c.r * (out * 0.55);
        let l = Local(q, c.r * m, 0.72);
        o.extend(dagger(cfg, &l, 0.0));
        o.push(add(l.cone([0.0, -0.1, 0.2], [0.0, -0.1, 2.4], 0.62, cfg.pick(0.4, 0.6)), 0.06));
    }
    o
}

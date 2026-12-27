//! The village hunter who stalks forward with a strung shortbow: body, leather jerkin, fur mantle, quiver, belt gear and
//! forest floor. What is worn on the head, and whether rabbits hang at the hip, is up to the model. From `detailed/hunter.py`.
use crate::bases::{base_dims, on_base, Style};
use crate::geom::{basis, linspace, v, Pair, M3, UP, V3};
use crate::kits::fur::{patch, FurRegion};
use crate::kits::garb::{arrow_ops, bow_ops, cloth_noise, quiver_ops, rabbit_ops};
use crate::kits::limbs::{chain, chain_even, FlatCone};
use crate::kits::place::Union;
use crate::kits::pose::{add_strap, arm_ops, boot_ops, fist_ops, leg_ops, sleeve_folds, solve_pose, surface_ring, torso_ops, Joints, Pose};
use crate::kits::prims::{Diff, Inter, Plane, Skirt};
use crate::kits::{bandit, fur::Capsule};
use crate::rng::Rng;
use crate::sdf::{add, ops_bounds, rod, sub, Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere};
use crate::{Cfg, Manifold, Result};
use std::f64::consts::PI;

const CROWN: f64 = 30.7;

fn pose(top: f64) -> (Pose, f64) {
    let s = 1.16;
    let g = top - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(0.0, 0.6, 0.0),
        pelvis_rot: v(6.0, 0.0, -12.0),
        chest_rot: v(8.0, 0.0, 20.0),
        head_rot: v(-6.0, 0.0, -12.0),
        ankle: Pair([v(-2.6, 4.4, za + 0.15), v(2.9, -4.6, za)]),
        toe: Pair([v(-0.35, -0.95, 0.0), v(0.2, -1.0, 0.0)]),
        knee_pole: Pair([v(-0.15, -1.0, 0.0), v(0.2, -1.0, 0.0)]),
        hand: Pair([v(1.0, -4.2, top + 14.0), v(5.0, -6.4, top + 13.6)]),
        elbow_pole: Pair([v(-1.0, 0.6, -0.4), v(1.0, 0.2, -0.4)]),
        ..Pose::default()
    };
    let j0 = solve_pose(&p);
    p.pelvis = v(0.0, 0.6, top + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Fur mantle over the shoulders: a thick, rounded cape-collar open in a V at the front.
pub fn mantle_ops(jt: &Joints) -> Vec<Op> {
    let (s, rc) = (jt.s, jt.rc);
    let pc = |q: V3| jt.chest + rc * (q * s);
    let e = |q: V3, r: V3| Box::new(Ellipsoid(pc(q), r * s, rc));
    let outer = Union(vec![e(v(0.0, 0.15, 1.6), v(5.6, 3.55, 2.55)), e(v(0.0, 1.4, 0.2), v(4.6, 2.7, 2.7))], 0.8 * s);
    // hem: lower at the back than the front
    let hem = -(rc * UP + rc * v(0.0, -1.0, 0.0) * 0.28).unit();
    let cape = Inter(outer, Plane(pc(v(0.0, 0.0, 0.15)), hem), 0.15 * s);
    let opening = Cone(pc(v(0.0, -3.5, -1.5)), pc(v(0.0, -2.6, 2.1)), 0.4 * s, 1.0 * s);
    vec![add(Diff(cape, opening, 0.25 * s), 0.35)]
}

/// Short grooved beard and moustache.
fn beard_ops(cfg: &Cfg, jt: &Joints) -> Vec<Op> {
    let hs = jt.hs;
    let p = |q: V3| jt.on_head(q);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * hs, jt.rh);
    let mut ops = vec![add(e(v(0.0, -1.55, -1.6), v(1.45, 0.75, 0.95)), 0.35), add(e(v(0.0, -1.95, -2.15), v(0.75, 0.45, 0.55)), 0.3)];
    for sx in [-1.0, 1.0] {
        ops.push(add(Cone(p(v(sx * 0.1, -2.42, -1.18)), p(v(sx * 0.72, -2.2, -1.55)), 0.2 * hs, cfg.r_feature(0.15 * hs)), 0.08));
    }
    for x in linspace(-1.0, 1.0, 9) {
        let mid = 1.0 - x.abs();
        ops.push(sub(rod(p(v(x, -2.0 - 0.25 * mid, -1.35)), p(v(x * 0.85, -2.05 - 0.2 * mid, -1.95)), 0.045 * hs), 0.02));
    }
    ops
}

/// Pheasant tail feather tucked in at the left side of the head, sweeping back and up: a quill and a tapering vane with
/// barbs cut on the slant, bands across it.
pub fn feather_ops(cfg: &Cfg, jt: &Joints) -> Vec<Op> {
    let b = jt.on_head(v(2.2, -0.35, 0.55));
    let d = (jt.rh * v(0.1, 1.0, 0.3)).unit();
    let side = d.cross(jt.rh * v(1.0, 0.0, 0.0)).unit(); // the vane lies flat against the head
    let len = 5.4;
    let t = cfg.pick(0.7, 1.05);
    let mut ops = vec![
        add(Cone(b - d * 0.6, b + d * len, cfg.r_feature(0.22), cfg.r_feature(0.16)), 0.05),
        add(FlatCone::new(b + d * 0.9, b + d * len, 0.72, 0.22, t, side).rounded(0.2), 0.14),
    ];
    let face = d.cross(side) * t;
    for i in 0..8 {
        let c = b + d * (1.4 + 0.52 * i as f64) + face * 0.5;
        for sg in [-1.0, 1.0] {
            ops.push(sub(rod(c + side * sg * 0.08, c + side * sg * 0.6 + d * 0.35, 0.05), 0.02));
        }
    }
    // dark bars across the feather read as low ridges
    for i in 0..4 {
        let c = b + d * (1.9 + 1.05 * i as f64) + face * 0.45;
        ops.push(add(rod(c - side * 0.45, c + side * 0.45, 0.08), 0.03));
    }
    ops
}

/// Fern of four arching fronds with paired leaflets.
fn fern_ops(cfg: &Cfg, top: f64) -> Vec<Op> {
    let mut ops = Vec::new();
    let root = v(-6.2, -3.8, top - 0.1);
    for (i, ang) in [-30.0f64, 10.0, 45.0, 80.0].into_iter().enumerate() {
        let a = (ang + 200.0).to_radians();
        let d = v(a.cos(), a.sin(), 0.0);
        let pts: Vec<V3> = linspace(0.0, 4.6 - 0.4 * i as f64, 8).map(|l| root + d * l + UP * 1.6 * (PI * l / 5.2).sin()).collect();
        ops.extend(chain_even(&pts, cfg.r_haft(0.3), 0.06));
        let side = d.cross(UP);
        for (j, &q) in pts[1..7].iter().enumerate() {
            for sg in [-1.0, 1.0] {
                let tip = q + side * sg * 0.9 * (1.0 - j as f64 / 7.0) + d * 0.35 - UP * 0.2;
                ops.push(add(FlatCone::new(q, tip, cfg.pick(0.36, 0.55), cfg.pick(0.2, 0.46), cfg.pick(0.78, 1.05), d).rounded(0.2), 0.06));
            }
        }
    }
    ops
}

/// Cloven deer slots in a line across the earth, a forked twig, a mossy stone.
fn base_props(cfg: &Cfg, top: f64, seed: u64) -> Vec<Op> {
    let mut ops = Vec::new();
    for (x, y, a) in [(5.6, 6.6, 200.0f64), (7.6, 4.0, 205.0), (2.9, 8.6, 195.0)] {
        let r = a.to_radians();
        let fw = v(r.cos(), r.sin(), 0.0);
        let sd = v(-fw[1], fw[0], 0.0);
        let c = v(x, y, top + 0.05);
        // two half-hearts, points forward, and the dew claws
        for sg in [-1.0, 1.0] {
            ops.push(sub(Ellipsoid(c + sd * sg * 0.32, v(0.3, 0.75, 0.32), basis(UP, fw)), 0.05));
            ops.push(sub(Sphere(c + sd * sg * 0.3 - fw * 1.1, 0.2), 0.04));
        }
    }
    let twig = [v(-2.4, 7.9, top + 0.25), v(-4.6, 6.6, top + 0.4), v(-7.2, 5.4, top + 0.3)];
    ops.extend(chain(&twig, &[cfg.r_haft(0.5), cfg.r_haft(0.45), cfg.r_haft(0.4)], 0.08));
    ops.push(add(rod(twig[1], v(-5.6, 8.3, top + 0.45), cfg.r_haft(0.36)), 0.06)); // fork
    for q in &twig[..2] {
        ops.push(add(Sphere(*q, cfg.r_haft(0.55)), 0.06)); // nodes
    }
    let stone = v(8.3, -4.3, top + 0.1);
    ops.push(add(Ellipsoid(stone, v(1.5, 1.15, 0.95), basis(v(0.1, 0.2, 1.0), v(1.0, 0.3, 0.0))), 0.3));
    let mut rng = Rng::new(seed + 9);
    for _ in 0..14 {
        let a = rng.uniform(0.0, 2.0 * PI);
        let r = rng.uniform(0.0, 0.95);
        ops.push(add(Sphere(stone + v(a.cos() * r * 1.2, a.sin() * r, 0.8 - 0.35 * r * r), 0.22), 0.1));
        // moss
    }
    ops
}

/// Belt with buckle and sheathed knife, laced front, stitched seams, folds, the archer's bracer.
pub fn jerkin_details(cfg: &Cfg, f: &mut Field, jt: &Joints) {
    let (s, rc, rp) = (jt.s, jt.rc, jt.rp);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    let (upp, fp) = (rp * UP, rp * v(0.0, -1.0, 0.0));
    let wc = jt.pelvis + upp * 1.35 * s;
    let belt = surface_ring(f, wc, upp, fp, 40, 0.12, 12.0, None);
    add_strap(f, &belt, wc, 0.8 * s, cfg.fdm_min(0.4 * s, 1.0), true, 0.1, 2.5);
    if let Some(&front) = belt.iter().max_by(|a, b| a.dot(fp).total_cmp(&b.dot(fp))) {
        let m = basis(fp, upp).0;
        let m = M3([m[0], m[2], m[1]]);
        f.add(Cuboid(front + fp * 0.25 * s, v(0.55 * s, cfg.fdm_min(0.22 * s, 0.5), 0.5 * s), 0.12 * s, m), 0.08);
        f.sub(Cuboid(front + fp * 0.45 * s, v(0.32, 0.2, 0.28) * s, 0.06 * s, m), 0.04);
    }
    // knife in a sheath on the left hip, angled forward
    let a = 70f64.to_radians();
    let d = rp * v(a.sin(), -a.cos(), 0.0);
    if let Some(q) = f.surface_point(wc - upp * 0.3 * s, d, 8.0) {
        let ax = (fp * 0.35 - upp).unit();
        let c = q + d * 0.45 * s;
        f.add(Cuboid(c + ax * 1.2 * s, v(0.42 * s, cfg.fdm_min(0.3 * s, 0.55), 1.45 * s), 0.2 * s, basis(ax, d)), 0.08);
        f.add(rod(c - ax * 0.3 * s, c - ax * 1.6 * s, cfg.r_haft(0.3 * s)), 0.05); // handle
        f.add(Sphere(c - ax * 1.7 * s, cfg.r_feature(0.36 * s)), 0.04);
        f.add(rod(c - ax * 0.2 * s, c - ax * 0.35 * s, 0.52 * s), 0.04); // guard collar
    }
    // laced front
    let pts: Vec<V3> = [-2.2, -1.4, -0.6, 0.2].iter().filter_map(|z| f.surface_point(jt.chest + rc * UP * *z * s, fwd_c, 6.0)).collect();
    let sd = rc * v(0.36, 0.0, 0.0) * s;
    for q in pts.windows(2) {
        f.add(rod(q[0] - sd, q[1] + sd, cfg.r_feature(0.13 * s)), 0.04);
        f.add(rod(q[0] + sd, q[1] - sd, cfg.r_feature(0.13 * s)), 0.04);
    }
    // front edges of the jerkin
    for sx in [-1.0, 1.0] {
        let edge = |z: f64| jt.chest + rc * (v(sx * 0.7 * (1.0 - 0.1 * z), 0.0, z) * s);
        let pts: Vec<V3> = linspace(-3.4, 1.2, 8).filter_map(|z| f.surface_point(edge(z), fwd_c, 6.0)).collect();
        for q in pts.windows(2) {
            f.add(rod(q[0], q[1], cfg.r_feature(0.16 * s)), 0.1);
        }
    }
    // stitched side seams
    for sx in [-1.0, 1.0] {
        for z in linspace(-2.4, 1.0, 8) {
            if let Some(q) = f.surface_point(jt.chest + rc * (v(0.0, 0.2, z) * s), rc * v(sx, 0.15, 0.0), 6.0) {
                f.sub(Sphere(q, 0.1 * s), 0.03);
            }
        }
    }
    for sx in [-1.0, 1.0] {
        sleeve_folds(f, jt.elbow[sx], jt.sh[sx], 0.98 * s, 2, s, jt.wrist[sx] - jt.elbow[sx]);
        sleeve_folds(f, jt.knee[sx], jt.hip[sx], 1.2 * s, 2, s, jt.ankle[sx] - jt.knee[sx]);
    }
    // archer's bracer on the bow (left) forearm, laced on the inside; a plain cuff on the right
    for sx in [-1.0, 1.0] {
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        let (a, b) = (wr.lerp(el, 0.06), wr.lerp(el, if sx > 0.0 { 0.7 } else { 0.3 }));
        f.add(Cone(a, b, 0.88 * s, 1.0 * s), 0.06);
        if sx > 0.0 {
            let [u, w, _] = basis(b - a, UP).0;
            for t in linspace(0.15, 0.85, 5) {
                let c = a.lerp(b, t) - w * 0.95 * s;
                f.add(rod(c - u * 0.3 * s, c + u * 0.3 * s, cfg.r_feature(0.1 * s)), 0.03);
            }
        }
        for t in [0.02, 0.98] {
            f.add(rod(a.lerp(b, t - 0.02), a.lerp(b, t + 0.02), (0.94 + 0.12 * t) * s), 0.04);
        }
    }
}

/// Surface point on the belt line at an angle (degrees, 0 = front, 90 = left), and the way out there.
fn belt_point(f: &Field, jt: &Joints, ang: f64, dz: f64) -> Option<(V3, V3)> {
    let a = ang.to_radians();
    let d = jt.rp * v(a.sin(), -a.cos(), 0.0);
    f.surface_point(jt.pelvis + jt.rp * (v(0.0, 0.0, 1.35) * jt.s) + UP * dz, d, 8.0).map(|q| (q, d))
}

/// Cross-gartering, boot toggles, a knee patch, the cut hem, back seam, hood folds, hunting horn, fox tail and pouch.
pub fn extras(cfg: &Cfg, f: &mut Field, jt: &Joints, seed: u64) {
    let (s, rp, rc) = (jt.s, jt.rp, jt.rc);
    let up = UP;
    for sx in [-1.0, 1.0] {
        // two leather thongs spiraling opposite ways up each shin
        let (kn, an) = (jt.knee[sx], jt.ankle[sx]);
        let ax = (kn - an).unit();
        let [u, w, _] = basis(ax, v(0.0, -1.0, 0.0)).0;
        for sg in [-1.0, 1.0] {
            let mut pts = Vec::new();
            for t in linspace(0.5, 0.9, 13) {
                let ph = sg * 2.0 * PI * 1.6 * (t - 0.5) / 0.4 + if sg > 0.0 { 0.0 } else { PI };
                let d = u * ph.cos() + w * ph.sin();
                pts.extend(f.surface_point(an.lerp(kn, t), d, 3.5).map(|q| q + d * 0.05));
            }
            for q in pts.windows(2) {
                f.add(rod(q[0], q[1], cfg.pick(0.34, 0.5)), 0.06);
            }
        }
        // tie below the knee, on the outside
        if let Some(q) = f.surface_point(an.lerp(kn, 0.92), rp * v(sx, 0.0, 0.0), 3.5) {
            f.add(Sphere(q, 0.4), 0.06);
            for j in [-1.0, 1.0] {
                f.add(rod(q, q - ax * (1.0 + 0.3 * j) + rp * v(sx * 0.3, j * 0.25, 0.0), cfg.pick(0.36, 0.5)), 0.05);
            }
        }
        // horn toggles down the outside of the boot shaft
        let d = (rp * v(sx * 0.8, -0.6, 0.0)).unit();
        for t in [0.15, 0.5, 0.85] {
            if let Some(q) = f.surface_point(an.lerp(kn, 0.42 * t), d, 3.5) {
                let q = q - d * 0.1;
                f.add(rod(q - ax * 0.38, q + ax * 0.38, cfg.r_feature(0.24 * s)), 0.14);
            }
        }
    }
    // leather patch sewn on the forward (left) knee
    let kn = jt.knee[1.0];
    let out = (kn - (jt.hip[1.0] + jt.ankle[1.0]) / 2.0).unit();
    if let Some(q) = f.surface_point(kn, out, 3.5) {
        let m = basis(out, jt.hip[1.0] - kn);
        f.add(Cuboid(q - out * 0.2, v(0.95, 1.05, 0.3), 0.25, m), 0.16);
        for i in 0..14 {
            let a = 2.0 * PI * i as f64 / 14.0;
            f.sub(Sphere(q + out * 0.06 + m.0[0] * 0.78 * a.cos() + m.0[1] * 0.88 * a.sin(), 0.09), 0.03);
        }
    }
    // cut-leather edge round the hem of the split skirt, except over the front opening and under the fox tail
    let pel = jt.pelvis;
    let zh = pel[2] - 3.1 * s;
    for i in 0..15 {
        let th = -PI + 2.0 * PI * i as f64 / 15.0;
        let d = rp * v(th.sin(), -th.cos(), 0.0);
        let Some(q) = f.surface_point(v(pel[0], pel[1] - 0.15, zh + 0.9), d - up * 0.15, 6.0) else { continue };
        if q[2] > zh + 1.6 || (th.abs() - PI).abs() < 0.75 || th.abs() < 0.75 {
            continue;
        }
        let tg = up.cross(d);
        for o in [-0.45, 0.45] {
            f.sub(Sphere(q - up * 0.95 + tg * o, 0.33), 0.04);
        }
    }
    // stitching down the center of the back
    for z in linspace(-3.2, 1.6, 14) {
        if let Some(q) = f.surface_point(jt.chest + rc * UP * z * s, rc * v(0.0, 1.0, 0.0), 8.0) {
            f.sub(Sphere(q, 0.11), 0.03);
        }
    }
    // two drape grooves from the face opening back over the skull to the nape, traced on the built surface
    for a in [-25f64, 25.0] {
        let (sa, ca) = a.to_radians().sin_cos();
        let mut pts = Vec::new();
        for t in linspace(0.18, 1.0, 9) {
            let d = (jt.rh * v(sa * (1.0 - 0.15 * t), -0.85 + 3.2 * t, ca * (1.0 - 0.55 * t) - 0.1 - 0.9 * t * t)).unit();
            pts.extend(f.surface_point(jt.head, d, 6.0).map(|q| q - d * 0.04));
        }
        let n = pts.len().saturating_sub(1).max(1) as f64;
        for (j, q) in pts.windows(2).enumerate() {
            let taper = (PI * (j as f64 + 0.5) / n).sin();
            f.sub(rod(q[0], q[1], 0.11 * jt.hs * (0.4 + 0.6 * taper)), 0.08);
        }
    }
    if let Some((q, d)) = belt_point(f, jt, 128.0, 0.0) {
        horn(cfg, f, q, d);
    }
    if let Some((q, d)) = belt_point(f, jt, 194.0, 0.0) {
        fox_tail(cfg, f, q, d, seed);
    }
    if let Some((q, d)) = belt_point(f, jt, 222.0, -0.2) {
        // flap pouch
        let tg = up.cross(d).unit();
        let m = M3([tg, d, up]);
        let c = q + d * 0.55 - up * 0.95;
        f.add(Cuboid(c, v(1.05, 0.6, 1.05), 0.32, m), 0.12);
        f.add(Cuboid(c + d * 0.5 + up * 0.35, v(1.1, 0.3, 0.75), 0.22, m), 0.1); // flap
        let toggle = c + d * 0.8 - up * 0.25;
        f.add(rod(toggle - tg * 0.45, toggle + tg * 0.45, cfg.r_feature(0.19 * s)), 0.08);
        for x in linspace(-0.85, 0.85, 7) {
            f.sub(Sphere(c + d * 0.8 + tg * x + up * 0.95, 0.08), 0.02); // stitches along the flap fold
        }
    }
}

/// Ox-horn hunting horn with brass bands, mouthpiece and carrying cord, hung from the belt at q.
fn horn(cfg: &Cfg, f: &mut Field, q: V3, d: V3) {
    let up = UP;
    let tg = up.cross(d).unit(); // along the waist toward the back
    let m0 = q + d * 0.85 - up * 0.9 - tg * 1.6;
    let c = q + d * 1.5 - up * 3.1 - tg * 0.7;
    let m2 = q + d * 1.45 - up * 3.2 + tg * 1.5;
    let pts: Vec<V3> = linspace(0.0, 1.0, 12).map(|t| m0 * (1.0 - t).powi(2) + c * 2.0 * (1.0 - t) * t + m2 * t * t).collect();
    let thin = cfg.r_haft(0.3);
    let rs: Vec<f64> = (0..12).map(|i| thin + (1.05 - thin) * (i as f64 / 11.0).powf(1.6)).collect();
    f.apply_each(&chain(&pts[..11], &rs[..11], 0.05));
    let (e0, e1) = (pts[10], pts[11]);
    let bd = (e1 - e0).unit();
    let ring = cfg.r_feature(0.3);
    // flared bell, cut flat at the mouth, with a shallow open mouth and a rolled brass rim
    f.add(Inter(Cone(e0, e1 + bd * 0.4, rs[10], rs[11] + 0.15), Plane(e1, bd), 0.08), 0.05);
    f.add(Ring(e1 - bd * 0.3, bd, rs[11] - 0.05, ring), 0.12);
    f.sub(Sphere(e1 + bd * 0.4, 0.62), 0.06);
    // brass bands with the carrying cord
    for (i, side) in [(3, -0.5), (8, 0.5)] {
        f.add(Ring(pts[i], (pts[i + 1] - pts[i - 1]).unit(), rs[i] - 0.05, ring), 0.08);
        f.add(rod(pts[i] + up * rs[i], q + d * 0.3 + tg * side, cfg.pick(0.37, 0.5)), 0.06);
    }
    f.add(Cone(m0, m0 - (pts[1] - m0).unit() * 0.5, cfg.r_haft(0.32), cfg.r_haft(0.38)), 0.04); // mouthpiece
    f.add(Sphere(q + d * 0.3, 0.42), 0.06); // cord knot on the belt
}

/// Fox tail tied to the belt at q, hanging over the skirt.
fn fox_tail(cfg: &Cfg, f: &mut Field, q: V3, d: V3, seed: u64) {
    let tg = UP.cross(d).unit();
    let pts: Vec<V3> = linspace(0.0, 1.0, 9).map(|t| q + d * (0.5 + 0.9 * (PI * t * 0.8).sin()) - UP * 4.3 * t + tg * 0.7 * t * t).collect();
    let rr = [0.6, 0.9, 1.05, 1.1, 1.05, 0.95, 0.82, 0.68, 0.55];
    f.apply_each(&chain(&pts, &rr, 0.25));
    let caps: Vec<Capsule> = (0..7).map(|i| (pts[i], pts[i + 1], rr[i] + 0.6)).collect();
    patch(f, &FurRegion::new(&caps, -UP, 0.34, 3.4, 0.12, seed + 31), &[], 0.6);
    f.add(Ring(pts[0] - UP * 0.15, (pts[1] - pts[0]).unit(), 0.5, cfg.r_feature(0.18)), 0.04);
    // binding
}

/// The hunter on the base, and the joints. `hat` makes the headgear: (body, details).
pub fn build(cfg: &Cfg, seed: u64, hat: impl Fn(&Cfg, &Joints) -> (Vec<Op>, Vec<Op>), rabbits: bool) -> Result<(Manifold, Joints)> {
    let diam = 25.0;
    let (_, top, _) = base_dims(diam);
    let (mut p, g) = pose(top);
    let mut jt = solve_pose(&p);
    let s = jt.s;
    // bow in the left hand, arrow nocked, right hand on the string; top limb canted back toward the shoulder, so the arrow
    // points forward and down
    let grip = jt.hand[1.0];
    let b_up = v(0.22, 0.55, 1.0).unit();
    let b_back = v(-0.3, 1.0, -0.45).unit();
    let (mut bow, (t_top, t_bot, _)) = bow_ops(cfg, grip, b_up, b_back, 15.0, 1.2, 0.0, None);
    bow.truncate(bow.len() - 2); // the string is drawn here instead
    let nock = grip + b_back * 3.0 + b_up * 0.7;
    for tip in [t_top, t_bot] {
        bow.push(add(rod(tip, nock, cfg.pick(0.34, 0.54)), 0.04));
    }
    let rest = grip + b_up * 1.35 - b_back * 0.1;
    let ad = (rest - nock).unit();
    let arrow = arrow_ops(cfg, nock - ad * 0.1, ad, (rest - nock).len() + 3.4, 1.0, false, seed, true, true);
    let draw = nock + b_back * 0.75 - b_up * 0.05; // fingers hooked on the string at the nock
    let (fist_l, fist_l_det) = fist_ops(cfg, grip, b_up, v(0.6, 0.0, 0.0) - b_back, s * 0.95);
    let (fist_r, fist_r_det) = fist_ops(cfg, draw, b_up, b_back - v(0.4, 0.0, 0.0), s * 0.9);
    p.hand = Pair([draw + b_back * 0.3, grip]);
    let j2 = solve_pose(&p);
    jt.elbow = Pair([j2.elbow[-1.0], jt.elbow[1.0]]);
    jt.wrist = Pair([j2.wrist[-1.0], jt.wrist[1.0]]);
    jt.hand = Pair([j2.hand[-1.0], grip]);

    let (mut ops, mut det) = (torso_ops(&jt, 0.0, 1.0), Vec::new());
    for sx in [-1.0, 1.0] {
        ops.extend(arm_ops(&jt, sx, 1.15, false));
        ops.extend(leg_ops(&jt, sx, 1.08));
        let (b, d) = boot_ops(&jt, sx, true, 0.42, g);
        ops.extend(b);
        det.extend(d);
    }
    let (hb, hd) = bandit::head_ops(cfg, &jt, false, false, 1.0, 0.8, false);
    ops.extend(hb);
    det.extend(hd);
    det.push(sub(rod(jt.on_head(v(0.38, -2.2, 0.75)), jt.on_head(v(0.9, -2.05, -0.35)), 0.07 * jt.hs), 0.03)); // scar through the left eyebrow
    let beard = beard_ops(cfg, &jt);
    let (hood, hood_det) = hat(cfg, &jt);
    let feather = feather_ops(cfg, &jt);
    let mantle = mantle_ops(&jt);
    let pel = jt.pelvis;
    let skirt = || Skirt {
        flare: 0.17,
        open: (0.06, 0.2),
        folds: (0.14, 12.0),
        hem_amp: 0.12,
        vent: 0.14,
        yaw: -10.0,
        ..Skirt::new(v(pel[0], pel[1] - 0.15, 0.0), 3.15 * s, 2.35 * s, pel[2] + 0.9, pel[2] - 3.1 * s, cfg.pick(0.85, 1.1))
    };
    let (rc, rp) = (jt.rc, jt.rp);
    let pc = |q: V3| jt.chest + rc * (q * s);
    // quiver on the back, mouth over the right shoulder
    let quiver = quiver_ops(cfg, pc(v(1.6, 2.6, -3.4)), pc(v(-2.0, 3.1, 3.2)), 1.05, 6, 1.0, seed);
    // cord loop on the right hip, and the brace of rabbits on it
    let out = (rp * v(-1.0, -0.1, 0.0)).unit();
    let tie = pel + rp * (v(0.0, 0.0, 1.25) * s) + out * 4.05 * s;
    let mut brace = Vec::new();
    if rabbits {
        for (dy, sd) in [(-0.6, 0.1), (0.75, -0.1)] {
            let down = (out * 0.34 - UP + rp * v(0.0, sd, 0.0)).unit();
            brace.extend(rabbit_ops(cfg, tie + rp * v(0.0, dy, 0.0) * s, down, out, 0.8));
        }
    }
    brace.push(add(Ring(tie + out * 0.1, rp * v(0.0, 1.0, 0.0), 0.5, cfg.r_feature(0.22)), 0.06));
    brace.push(add(rod(tie - out * 1.4, tie + out * 0.3, cfg.r_haft(0.3)), 0.08));
    let fern = fern_ops(cfg, top);
    let props = base_props(cfg, top, seed);

    let skirt_box = [add(skirt(), 0.0)];
    let boxed = [&ops[..], &det, &hood, &mantle, &beard, &feather, &props, &skirt_box, &fist_l, &fist_r, &bow, &arrow, &quiver, &brace, &fern];
    let boxes = boxed.map(ops_bounds);
    let lo = boxes.iter().map(|b| b.0).fold(V3::splat(f64::MAX), V3::min) - V3::splat(1.2);
    let hi = boxes.iter().map(|b| b.1).fold(V3::splat(f64::MIN), V3::max) + V3::splat(1.2);
    let mut f = Field::new(v(lo[0], lo[1], lo[2].max(top - 1.0)), hi, cfg.vox(cfg.pick(0.103, 0.106)));
    f.apply_each(&ops);
    f.add(skirt(), 0.25);
    cloth_noise(&mut f, seed, 0.05, 1.4, &[(jt.head, 2.9 * s)]);
    for part in [&det, &beard, &hood, &hood_det] {
        f.apply_each(part);
    }
    jerkin_details(cfg, &mut f, &jt);
    extras(cfg, &mut f, &jt, seed);
    f.apply_each(&mantle);
    // fur on the mantle: clumps flowing down and outward from the neck
    let up_c = rc * UP;
    let caps = [(pc(v(-3.6, 0.6, 1.0)), pc(v(3.6, 0.6, 1.0)), 2.4 * s), (pc(v(0.0, 1.6, 0.2)), pc(v(0.0, 1.6, 2.0)), 2.6 * s)];
    patch(&mut f, &FurRegion::new(&caps, -up_c, 0.4, 3.0, 0.2, seed + 7), &[(jt.head, jt.head + up_c * 0.1, 2.4 * s)], 0.6);
    // toggle at the throat: an antler tine through a loop
    let tq = pc(v(0.0, -2.35, 2.2));
    let tine = Cone(tq - rc * v(0.85, 0.0, 0.15) * s, tq + rc * v(0.85, 0.0, -0.1) * s, cfg.r_feature(0.25 * s), cfg.r_feature(0.18 * s));
    f.add(tine, 0.06);
    f.apply_each(&quiver);
    // quiver strap: right shoulder (over the quiver mouth) across the chest to the left hip
    let fwd = rc * v(0.0, -1.0, 0.0);
    let mut strap = surface_ring(&f, jt.chest - up_c * 0.4 * s, rc * v(-0.72, 0.0, 0.7).unit(), fwd, 48, 0.05, 10.0, None);
    strap.retain(|q| (*q - jt.chest).dot(fwd) > -0.5 * s);
    add_strap(&mut f, &strap, jt.chest, 0.95 * s, cfg.fdm_min(0.34 * s, 1.0), false, 0.1, 2.5);
    for part in [&brace, &fist_l, &fist_l_det, &fist_r, &fist_r_det, &bow, &arrow, &fern, &feather, &props] {
        f.apply_each(part);
    }
    f.floor(top - 0.6);
    Ok((on_base(cfg, diam, Style::Earth, seed, &[f.to_solid()?])?, jt))
}

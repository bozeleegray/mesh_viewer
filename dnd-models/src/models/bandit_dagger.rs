//! Bandit (daggers) (#56), Medium, 25 mm base: a masked bandit in a low knife-fighter's crouch, left
//! foot forward, a dagger raised in the right hand and a second dagger held reversed, low, in the left.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, linspace, v, M3, V3};
use crate::kits::common::arange;
use crate::kits::figure::grip_ops_end;
use crate::kits::garb::cloth_noise;
use crate::kits::monster::human::dagger_ops;
use crate::kits::place::Union;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::prims::{Diff, Skirt};
use crate::kits::{bandit, pose};
use crate::sdf::{add, ops_bounds, sub, Cone, Cuboid, Ellipsoid, Field, Op, Prim, Sphere};
use crate::{figure, Built, Cfg, Result};

const CROWN: f64 = 30.6;
fn pose(hh: f64) -> (Pose, f64) {
    let s = 1.17;
    let g = hh - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(0.0, 0.9, 0.0),
        pelvis_rot: v(13.0, 0.0, -8.0),
        chest_rot: v(8.0, 0.0, 10.0),
        head_rot: v(-31.0, 4.0, -6.0),
        ankle: Sides(v(-3.5, 3.6, za), v(3.4, -3.0, za)),
        toe: Sides(v(-0.55, -0.85, 0.0), v(0.3, -1.0, 0.0)),
        knee_pole: Sides(v(-0.45, -1.0, 0.0), v(0.35, -1.0, 0.1)),
        hand: Sides(v(-3.2, -6.0, hh + 19.6), v(3.9, -4.4, hh + 14.6)),
        elbow_pole: Sides(v(-0.7, 0.5, -0.6), v(0.8, 0.5, -0.2)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 0.9, hh + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Cloth hood: two panels sewn along a centre-back seam, sitting close over the skull and sagging
/// behind it into a soft, drooping peak; a rolled hem round the face opening; a cowl that drapes over
/// the shoulders and dips to a point on the chest and the back; folds radiating from the opening and
/// hanging from the peak.
fn hood_ops(cfg: &Cfg, jt: &Joints) -> (Vec<Op>, Vec<Op>) {
    let (s, rr) = (jt.hs, jt.rh);
    let pp = |q: V3| jt.head + rr * (q * s);
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * s, rr);
    let up_w = v(0.0, 0.0, 1.0);
    let (rc, sc) = (jt.rc, jt.s);
    let fw = rr * v(0.0, -1.0, 0.0);
    let fw = (fw - up_w * fw.dot(up_w)).unit(); // facing direction, horizontal
    let hc = jt.head;
    // slack cloth gathers into a soft point that falls back over the crown and lies down the back of the
    // hood under its own weight, rather than standing off the skull as a stub
    let peak_mid = hc - fw * 2.45 * s + up_w * 0.45 * s;
    let peak_tip = hc - fw * 2.75 * s - up_w * 1.25 * s;
    let outer: Vec<Box<dyn Prim>> = vec![
        Box::new(ee(v(0.0, 0.45, 0.15), v(2.3, 2.4, 2.3))), // loose over the skull, rounder and shallower (not an egg)
        Box::new(Cone(hc - fw * 1.2 * s + up_w * 1.2 * s, peak_mid, 1.3 * s, 0.75 * s)), // gathered cloth behind the crown
        Box::new(Cone(peak_mid, peak_tip, 0.75 * s, cfg.pick(0.34, 0.5) * s)), // the point, draped down the back
        // sides fall to the shoulders (no egg-shaped column)
        Box::new(Cone(hc - fw * 0.55 * s + up_w * 0.2 * s, jt.neck - fw * 0.35 * s - up_w * 1.2 * sc, 2.2 * s, 2.42 * sc)),
        Box::new(Ellipsoid(jt.neck + rc * (v(0.0, 0.35, 0.2) * sc), v(3.35, 2.75, 1.25) * sc, rc)), // cowl on the shoulders
    ];
    let opening: Vec<Box<dyn Prim>> = vec![
        Box::new(ee(v(0.0, -2.4, -0.62), v(1.6, 1.9, 1.95))),
        Box::new(Cone(pp(v(0.0, -2.7, -1.6)), pp(v(0.0, -3.4, -4.2)), 1.3 * s, 1.7 * s)), // open at the throat
    ];
    let (outer, opening) = (Union(outer, 0.9 * s), Union(opening, 0.4 * s));
    let ops = vec![add(Diff(outer, opening, 0.18 * s), 0.3)];
    let mut det = Vec::new();
    // rolled hem round the face opening
    // the rim lies where the opening ellipsoid meets the outer shell: sample it by bisection along y
    let mut rim = Vec::new();
    for a in arange(-100.0, 101.0, 10.0).map(f64::to_radians) {
        let (x, z) = (1.5 * a.sin(), -0.62 + 1.85 * a.cos());
        let (mut lo, mut hi) = (-4.0, 2.0);
        for _ in 0..30 {
            // find y where the opening surface is
            let m = 0.5_f64 * (lo + hi);
            let vv = (x / 1.6).powi(2) + ((m + 2.4) / 1.9).powi(2) + ((z + 0.62) / 1.95).powi(2) - 1.0;
            if vv < 0.0 {
                lo = m;
            } else {
                hi = m;
            }
        }
        rim.push(pp(v(x * 1.02, lo + 0.05, z)));
    }
    for (a, b) in rim.windows(2).map(|w| (w[0], w[1])) {
        det.push(add(Cone(a, b, cfg.pick(cfg.r_feature(0.14 * s), 0.6), cfg.pick(cfg.r_feature(0.14 * s), 0.6)), 0.1 * s));
    }
    // centre-back seam over the crown to the peak
    let seam = [
        linspace(0.1, 0.75, 6).map(|t| pp(v(0.0, 0.45 + 2.38 * t.sin(), 0.15 + 2.28 * t.cos()))).collect::<Vec<_>>(),
        vec![hc - fw * 1.6 * s + up_w * 1.85 * s, peak_mid - fw * 0.7 * s, peak_tip - fw * 0.28 * s],
    ]
    .concat();
    for (a, b) in seam.windows(2).map(|w| (w[0], w[1])) {
        det.push(add(Cone(a, b, cfg.r_feature(0.13 * s), cfg.r_feature(0.13 * s)), 0.06 * s));
    }
    // hanging folds round the cowl
    for (k, ang) in (-150..181).step_by(30).enumerate() {
        let ar = (ang as f64).to_radians();
        let d = rc * v(ar.sin(), -ar.cos(), 0.0);
        let c0 = jt.neck + rc * (v(0.0, 0.35, 0.2) * sc);
        // ridges start on the cowl, not as knobs on the hood
        let ridge = k % 2 > 0;
        let (out, up) = if ridge { (2.55, 0.35) } else { (2.3, 0.9) };
        let p0 = c0 + d * out * sc + rc * v(0.0, 0.0, up) * sc;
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
        pp(q * (1.0 + out / 2.4) + v(0.0, 0.45, 0.15))
    };
    let side = fw.cross(up_w);
    for sx in if cfg.fdm { vec![] } else { vec![-1.0, 1.0] } {
        // resin only: narrow grooves measure as thin walls at FDM size
        let a = vec![
            shell(hc + up_w * 1.9 * s - fw * 0.4 * s + side * sx * 0.9 * s, 0.03),
            shell(hc + up_w * 1.2 * s - fw * 1.6 * s + side * sx * 1.1 * s, 0.03),
            peak_mid + side * sx * 0.6 * s + up_w * 0.2 * s,
        ];
        for (p0, p1) in a.windows(2).map(|w| (w[0], w[1])) {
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
fn hood_folds(cfg: &Cfg, f: &mut Field, jt: &Joints) {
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

fn jerkin_details(cfg: &Cfg, f: &mut Field, jt: &Joints) {
    let s = jt.s;
    let (rc, rp) = (jt.rc, jt.rp);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    // belt at the waist, buckle at the front
    let wc = jt.pelvis + rp * (v(0.0, 0.0, 1.35) * s);
    let belt = pose::surface_ring(f, wc, rp * v(0.0, 0.0, 1.0), rp * v(0.0, -1.0, 0.0), 40, 0.12, 12.0, None);
    pose::add_strap(f, &belt, wc, 0.85 * s, cfg.fdm_min(0.4 * s, 1.0), true, 0.1, 2.5);
    let fp = rp * v(0.0, -1.0, 0.0);
    if let Some(&front) = belt.iter().max_by(|a, b| a.dot(fp).total_cmp(&b.dot(fp))) {
        let [side, out, up] = basis(fp, rp * v(0.0, 0.0, 1.0)).0;
        let turn = M3([side, up, out]);
        f.add(Cuboid(front + fp * 0.25 * s, v(0.62 * s, cfg.fdm_min(0.22 * s, 0.5), 0.55 * s), 0.12 * s, turn), 0.08);
        f.sub(Cuboid(front + fp * 0.45 * s, v(0.36, 0.2, 0.3) * s, 0.06 * s, turn), 0.04);
        f.add(
            Cone(
                front + fp * 0.4 * s - rp * v(0.3, 0.0, 0.0) * s,
                front + fp * 0.4 * s + rp * v(0.1, 0.0, 0.0) * s,
                0.09 * s,
                0.09 * s,
            ),
            0.03,
        );
    }
    // belt pouches: left hip, right hip, back
    for ang in [62.0_f64, -70.0, 160.0] {
        let a = ang.to_radians();
        let d = rp * v(a.sin(), -a.cos(), 0.0);
        let Some(q) = f.surface_point(wc - rp * v(0.0, 0.0, 0.9) * s, d, 8.0) else { continue };
        let mm = basis(d, rp * v(0.0, 0.0, 1.0)); // columns: side, up, out
        let c = q + d * 0.45 * s;
        f.add(Cuboid(c, v(0.78, 0.95, 0.55) * s, 0.35 * s, mm), 0.15); // pouch body
        f.add(Cuboid(c + mm.0[1] * 0.55 * s + d * 0.12 * s, v(0.85, 0.42, 0.5) * s, 0.25 * s, mm), 0.06); // flap
        f.sub(
            Cone(
                c + mm.0[1] * 0.13 * s + d * 0.62 * s - mm.0[0] * 0.8 * s,
                c + mm.0[1] * 0.13 * s + d * 0.62 * s + mm.0[0] * 0.8 * s,
                0.06 * s,
                0.06 * s,
            ),
            0.04,
        );
        f.add(Sphere(c + mm.0[1] * 0.25 * s + d * 0.62 * s, cfg.r_feature(0.17 * s)), 0.04);
        // button
    }
    // bandolier: right shoulder to left hip, front and back
    let ax = rc * v(0.72, 0.0, 0.7).unit();
    let strap = pose::surface_ring(f, jt.chest - up_c * 0.6 * s, ax, rc * v(0.0, -1.0, 0.0), 48, 0.05, 10.0, None);
    pose::add_strap(f, &strap, jt.chest, 1.1 * s, cfg.fdm_min(0.36 * s, 1.0), true, 0.1, 2.5);
    // three sheathed throwing knives on the front of the strap, hilts up
    let mut fr = strap.iter().copied().filter(|&q| (q - jt.chest).dot(fwd_c) > 0.8 * s).collect::<Vec<_>>();
    fr.sort_by(|a, b| a.dot(up_c).total_cmp(&b.dot(up_c)));
    if fr.len() >= 6 {
        for q in [fr[fr.len() / 4], fr[fr.len() / 2], fr[3 * fr.len() / 4]] {
            let out = (q - jt.chest - up_c * (q - jt.chest).dot(up_c)).unit();
            let dirv = (up_c * 0.9 - rc * v(0.5, 0.0, 0.0)).unit();
            let c = q + out * 0.3 * s;
            // sheath
            f.add(Cuboid(c - dirv * 0.4 * s, v(0.3 * s, cfg.fdm_min(0.22 * s, 0.5), 0.8 * s), 0.12 * s, basis(dirv, out)), 0.06);
            // hilt
            f.add(Cone(c + dirv * 0.45 * s, c + dirv * 1.35 * s, cfg.r_feature(0.22) * s, cfg.r_feature(0.22) * s), 0.05);
            f.add(Sphere(c + dirv * 1.45 * s, cfg.r_feature(0.27) * s), 0.04); // pommel
        }
    }
    // laced front: crossing laces up the chest
    let lc = [-2.2, -1.4, -0.6, 0.2, 1.0].into_iter().map(|z| jt.chest + rc * (v(0.0, 0.0, z) * s)).collect::<Vec<_>>();
    let mut pts = Vec::new();
    for (_, c0) in lc.iter().copied().enumerate() {
        if let Some(q) = f.surface_point(c0, fwd_c, 6.0) {
            pts.push(q);
        }
    }
    for i in 0..pts.len() - 1 {
        let (a, b) = (pts[i], pts[i + 1]);
        let sd = rc * v(0.38, 0.0, 0.0) * s;
        f.add(Cone(a - sd, b + sd, cfg.r_feature(0.13 * s), cfg.r_feature(0.13 * s)), 0.04);
        f.add(Cone(a + sd, b - sd, cfg.r_feature(0.13 * s), cfg.r_feature(0.13 * s)), 0.04);
    }
    // jerkin collar and the edges of its front opening
    let collar = pose::surface_ring(f, jt.neck - up_c * 0.2 * s, up_c, fwd_c, 28, 0.0, 4.0, None);
    pose::add_ring(f, &collar, cfg.r_feature(0.3 * s), true, 0.15);
    for sx in [-1.0, 1.0] {
        let mut pts = Vec::new();
        for z in linspace(-3.4, 2.2, 9) {
            let c0 = jt.chest + rc * (v(sx * 0.75 * (1.0 - 0.1 * z), 0.0, z) * s);
            if let Some(q) = f.surface_point(c0, fwd_c, 6.0) {
                pts.push(q);
            }
        }
        for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
            f.add(Cone(a, b, cfg.r_feature(0.17 * s), cfg.r_feature(0.17 * s)), 0.1);
        }
    }
    // sleeve folds at the elbows, trouser folds behind the knees and at the hips
    for sx in [-1.0, 1.0] {
        pose::sleeve_folds(f, jt.elbow[sx], jt.sh[sx], 0.98 * s, 2, s, jt.wrist[sx] - jt.elbow[sx]);
        pose::sleeve_folds(f, jt.knee[sx], jt.hip[sx], 1.2 * s, 2, s, jt.ankle[sx] - jt.knee[sx]);
    }
    // stitched seams down the sides of the jerkin
    for sx in [-1.0, 1.0] {
        for z in linspace(-2.4, 1.6, 9) {
            let c0 = jt.chest + rc * (v(0.0, 0.2, z) * s);
            if let Some(q) = f.surface_point(c0, rc * v(sx, 0.15, 0.0), 6.0) {
                f.sub(Sphere(q, 0.1 * s), 0.03);
            }
        }
    }
    // bracers: laced leather cuffs on both forearms
    for sx in [-1.0, 1.0] {
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        let (a, b) = (wr + (el - wr) * 0.08, wr + (el - wr) * 0.62);
        f.add(Cone(a, b, 0.86 * s, 0.98 * s), 0.06);
        let [u, vv, _] = basis(b - a, v(0.0, 0.0, 1.0)).0;
        for t in linspace(0.15, 0.85, 4) {
            let c0 = a + (b - a) * t;
            f.sub(Cone(c0 + vv * 0.95 * s - u * 0.25 * s, c0 + vv * 0.95 * s + u * 0.25 * s, 0.07 * s, 0.07 * s), 0.03);
        }
        for t in [0.02, 0.98] {
            f.add(Cone(a + (b - a) * (t - 0.02), a + (b - a) * (t + 0.02), (0.92 + 0.12 * t) * s, (0.92 + 0.12 * t) * s), 0.04);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 56;
    let diam = 25.0;
    let (_, hh, _) = base_dims(diam);
    let h = cfg.vox(0.095);
    let (p, g) = pose(hh);
    let jt = p.solve();
    let s = jt.s;
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    ops.extend(pose::torso(&jt, 0.0, 1.0));
    ops.extend(bandit::torso_extra_ops(&jt));
    ops.extend(bandit::garment_ops(&jt, 1.0));
    for sx in [-1.0, 1.0] {
        ops.extend(bandit::arm_ops(&jt, sx, 1.12, false));
        ops.extend(bandit::leg_ops(&jt, sx, 1.06));
        let (b, d) = bandit::boot_ops(cfg, &jt, sx, g, 0.42, true, 0.3);
        ops.extend(b);
        det.extend(d);
    }
    let (hb, hd) = bandit::head_ops(cfg, &jt, true, true, 1.0, 0.0, true);
    ops.extend(hb);
    det.extend(hd);
    let (mo, md) = bandit::mask_ops(cfg, &jt, -0.2);
    let (hood, hood_det) = hood_ops(cfg, &jt);
    // jerkin skirt: flared, split at the front
    let pel = jt.pelvis;
    let skirt = || Skirt {
        flare: 0.16,
        open: (0.05, 0.16),
        folds: (0.12, 12.0),
        hem_amp: 0.12,
        vent: 0.0,
        yaw: -8.0,
        ..Skirt::new(v(pel[0], pel[1] - 0.15, 0.0), 3.2 * s, 2.35 * s, pel[2] + 0.9, pel[2] - 2.9 * s, cfg.pick(0.85, 1.1))
    };
    // hands and daggers
    let rh_c = jt.hand[-1.0];
    let r_ax = v(-0.1, -0.72, 0.68).unit();
    let fb_r = grip_ops_end(cfg, rh_c, r_ax, v(-0.8, 0.1, 0.5), cfg.r_haft(0.45), s, 1.0);
    let dag_r = dagger_ops(cfg, rh_c, r_ax, v(-0.9, 0.0, 0.3), 3.9, s, true);
    let lh_c = jt.hand[1.0];
    let l_ax = v(0.15, 0.05, -1.0).unit(); // reverse grip: blade points down along the forearm side
    let fb_l = grip_ops_end(cfg, lh_c, l_ax, v(0.85, 0.2, 0.2), cfg.r_haft(0.45), s, -1.0);
    let dag_l = dagger_ops(cfg, lh_c, l_ax, v(0.2, -1.0, 0.0), 3.6, s, true);
    let skirt_box = [add(skirt(), 0.0)];
    let sets = [&ops[..], &det, &mo, &md, &hood, &skirt_box, &fb_r, &fb_l, &dag_r, &dag_l];
    let boxes: Vec<_> = sets.iter().filter(|o| o.iter().any(|o| !o.cut)).map(|o| ops_bounds(o)).collect();
    let lo = boxes.iter().map(|b| b.0).fold(V3::splat(f64::MAX), V3::min) - V3::splat(1.2);
    let hi = boxes.iter().map(|b| b.1).fold(V3::splat(f64::MIN), V3::max) + V3::splat(1.2);
    let mut f = Field::new(v(lo[0], lo[1], lo[2].max(hh - 1.0)), hi, h);
    f.apply_each(&ops);
    f.add(skirt(), 0.25);
    cloth_noise(&mut f, seed, 0.05, 1.4, &[(jt.head, 2.9 * s)]); // not on the face
    f.apply_each(&det);
    f.apply_each(&mo);
    f.apply_each(&md);
    f.apply_each(&hood);
    f.apply_each(&hood_det);
    hood_folds(cfg, &mut f, &jt);
    bandit::garment_details(cfg, &mut f, &jt, true, 4);
    jerkin_details(cfg, &mut f, &jt);
    f.apply_each(&fb_r);
    f.apply_each(&fb_l);
    f.apply_each(&dag_r);
    f.apply_each(&dag_l);
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", jt.crown[2] - hh)])
}

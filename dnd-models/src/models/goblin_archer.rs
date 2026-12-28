//! Goblin Archer (#52), Small, 25 mm base: a lean, wiry goblin skirmisher at full draw, standing side-on to
//! the target with its left shoulder leading. The bow arm is extended almost straight from the shoulder with
//! the elbow rotated down and out; the drawing hand hooks the string with three fingers (index above the
//! arrow, two below) and anchors under the corner of the mouth, the draw forearm in line with the arrow and
//! the elbow raised behind the head. The feet are planted across the line of the shot, knees flexed by IK,
//! the pelvis shifted over the forward (left) foot and the trunk pitched a little into the shot, the head
//! turned to look down the shaft.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, basis, frame, linspace, rot, v};
use crate::kits::common::{Local, arange};
use crate::kits::limbs::FlatCone;
use crate::kits::outfit::Layer;
use crate::kits::parts::Slab;
use crate::kits::place::two_bone;
use crate::kits::skirmisher;
use crate::kits::snake::ProfileLimb;
use crate::kits::undead::Garment;
use crate::kits::{biped, outfit};
use crate::rng::Rng;
use crate::sdf::Prim;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Sphere, add, bounds, ops_bounds};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const Y0: f64 = 2.0;
/// Straight arrow from `nock` along d: a nock swelling, a shaft barrelled slightly toward the middle,
/// three swept vanes (cock vane toward `cock`) with thread bindings at both ends, an iron leaf head on a
/// socket.
fn arrow(cfg: &Cfg, f: &mut Field, nock: V3, d: V3, length: f64, seed: u64, head: bool, vanes: bool, cock: Option<V3>) {
    let mut rng = Rng::new(seed);
    let (nock, d) = (nock, d.unit());
    let r = cfg.r_haft(0.42);
    let tipb = nock + d * length;
    f.add(Cone(nock + d * 0.1, nock + d * length * 0.5, r, r * 1.04), 0.03);
    f.add(Cone(nock + d * length * 0.5, tipb, r * 1.04, r * 0.96), 0.03);
    f.add(Ellipsoid(nock + d * 0.12, v(r * 1.22, r * 1.22, 0.24), basis(d, v(0.0, 0.0, 1.0))), 0.05); // nock swelling
    let up = if d[2].abs() < 0.9 { v(0.0, 0.0, 1.0) } else { v(1.0, 0.0, 0.0) };
    let side = d.cross(up).unit();
    let u0 = cock.map_or(side.cross(d).unit(), |cock| cock.perp(d));
    let w0 = d.cross(u0);
    if vanes {
        let th = cfg.pick(0.62, 1.0);
        let (f0, f1) = (0.42, 2.0 + rng.uniform(-0.1, 0.1)); // vane from just above the nock to here
        let hgt = cfg.pick(0.62, 0.7);
        for k in 0..3 {
            let a = (120.0 * k as f64).to_radians();
            let rad = u0 * a.cos() + w0 * a.sin();
            let base = |t: f64| nock + d * t + rad * r * 0.6;
            let top = |t: f64, h: f64| nock + d * t + rad * (r + h);
            // swept profile: low and fine at the front, full height near the back, cut square at the rear
            f.add(Slab([base(f0), base(f1), top(f0 + 0.15, hgt)], th), 0.03);
            f.add(Slab([base(f1), top(f0 + 0.15, hgt), top(f0 + (f1 - f0) * 0.55, hgt * 0.72)], th), 0.03);
        }
        for tt in [f0 - 0.08, f1 + 0.06] {
            // thread bindings
            f.add(Cone(nock + d * (tt - 0.07), nock + d * (tt + 0.07), r * 1.16, r * 1.16), 0.02);
        }
    }
    if head {
        f.add(Cone(tipb - d * 0.1, tipb + d * 0.45, r * 1.18, r * 0.95), 0.04); // socket
        let th = cfg.pick(0.6, 1.0);
        let hs = up.perp(d); // blade laid flat (horizontal), so it never stands as a thin vertical fin
        f.add(FlatCone::new(tipb + d * 0.3, tipb + d * 1.35, 0.5, cfg.tip(0.08), th, d.cross(hs)).rounded(0.2), 0.04);
        f.add(Cone(tipb + d * 0.3, tipb + d * 1.15, cfg.r_feature(0.3), cfg.tip(0.12)), 0.04); // midrib
    }
}

/// Self bow at full draw gripped at G: a thick riser with a cord-wrapped grip, flat limbs (wide across,
/// thin toward the archer) tapering and bending back toward the archer, static recurved tips with horn
/// nocks, and the string from both nocks to N. Returns the nock points.
fn bow(cfg: &Cfg, f: &mut Field, gg: V3, up: V3, ad: V3, nn: V3, _: u64) {
    let up = up.unit();
    let bk = (-ad).perp(up); // toward the archer
    let side = up.cross(bk).unit(); // across the limbs
    let rg = cfg.r_haft(0.62);
    f.add(Cone(gg - up * 2.0, gg + up * 2.0, rg, rg), 0.1); // riser
    for s in [-1.0, 1.0] {
        // riser swelling into the limb fades
        f.add(Ellipsoid(gg + up * s * 2.0 + bk * 0.05, v(rg * 1.05, rg * 0.95, 0.9), basis(up, bk)), 0.2);
    }
    let n_turn = 6.0; // leather thong wrapped over the grip, its turns showing above and below the hand
    let pts = linspace(0.0, 1.0, 60)
        .map(|t| {
            gg + up * (-1.55 + 3.1 * t)
                + (bk * (2.0 * PI * n_turn * t).cos() + side * (2.0 * PI * n_turn * t).sin()) * (rg - 0.12)
        })
        .collect::<Vec<_>>();
    biped::tube_even(f, &pts, cfg.r_feature(0.16), 0.06, false);
    let tw = cfg.pick(0.7, 1.05);
    for [s, lb] in [[1.0, 5.0], [-1.0, 4.5]] {
        // the lower limb a little shorter (the grip sits below centre)
        let mut pp = Vec::new();
        for u in linspace(0.0, 1.0, 10) {
            // drawn back, then recurving forward
            let back = 2.05 * u.powf(1.7) - 1.15 * ((u - 0.72) / 0.28).max(0.0).powf(2.2);
            pp.push(gg + up * s * (2.4 + lb * u) + bk * back);
        }
        let hw = linspace(cfg.pick(0.68, 0.75), cfg.pick(0.34, 0.5), pp.len()).collect::<Vec<_>>();
        for i in 0..pp.len() - 1 {
            f.add(
                FlatCone::new(pp[i], pp[i + 1], hw[i], hw[i + 1], tw * (1.0 - 0.12 * i as f64 / pp.len() as f64), side)
                    .rounded(0.22),
                0.08,
            );
        }
        f.add(Cone(gg + up * s * 2.0, pp[1], rg * 0.95, hw[1] * 0.95), 0.15); // fade from the riser
        let tip = pp[pp.len() - 1];
        let e = (pp[pp.len() - 1] - pp[pp.len() - 2]).unit();
        f.add(Cone(tip - e * 0.45, tip + e * 0.25, cfg.r_feature(0.4), cfg.r_feature(0.32)), 0.06); // horn nock
        f.add(Sphere(tip - e * 0.15 + bk * 0.12, cfg.r_feature(0.36)), 0.05); // string loop
        f.add(Cone(tip - e * 0.15 + bk * 0.12, nn, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.04); // drawn string
    }
}

/// Goblin hand closed round a bar of radius rh at c (goblin_scimitar.grip_hand_ops at scale s): the back
/// of the hand toward `out`, knuckled three-segment fingers (three on FDM) with pointed nails, the thumb at
/// the `thumb_end` end of the bar. Returns ops.
fn hand_ops(cfg: &Cfg, c: V3, axis: V3, out: V3, rh: f64, s: f64, thumb_end: f64, a1: f64, fingers: Option<usize>) -> Vec<Op> {
    let (u, vv, w) = frame(axis, out);
    let nf = fingers.unwrap_or(cfg.choose(4, 3));
    let nz = nf as f64;
    let rf = (cfg.pick(0.3, 0.5) * s).max(cfg.min_feature() / 2.0);
    let sp = (cfg.pick(0.56, 0.98) * s).max(rf * 2.0);
    let mh = M3([u, vv, w]);
    let mut ops = vec![add(Ellipsoid(c + vv * (rh + 0.5 * s), v(0.75 * s, 0.45 * s, nz * sp * 0.55 + 0.15 * s), mh), 0.25 * s)];
    let rr = rh + rf * 0.95;
    let ring = |z: f64, a: f64, r: f64| c + w * z + (vv * a.cos() + u * a.sin()) * r;
    for kf in 0..nf {
        let z = (kf as f64 - (nz - 1.0) / 2.0) * sp;
        let [a0, j1, j2, ae] = [-35.0_f64, 55.0, 140.0, a1].map(|q| q.to_radians());
        ops.push(add(Sphere(ring(z, a0, rr + 0.12 * s), rf * 1.15), 0.08)); // knuckle
        for [p, q] in [[a0, j1], [j1, j2], [j2, ae]] {
            ops.push(add(Cone(ring(z, p, rr), ring(z, q, rr), rf, rf), 0.05));
        }
        let tp = ring(z, ae, rr);
        let tg = vv * -ae.sin() + u * ae.cos();
        let inward = -(vv * ae.cos() + u * ae.sin());
        ops.push(add(Cone(tp, tp + tg * 0.28 * s + inward * 0.1 * s, cfg.r_feature(0.2), cfg.tip(0.07)), 0.03)); // nail
        if !cfg.fdm {
            // tendon over the back of the hand
            ops.push(add(Cone(c + vv * (rh + 0.9 * s) + w * z * 0.5, ring(z, a0, rr + 0.25 * s), 0.08, 0.08), 0.06));
        }
    }
    let zt = thumb_end * ((nz - 1.0) / 2.0 * sp + 0.25 * s);
    let t0 = c + vv * (rh + 0.35 * s) + u * (rh + 0.35 * s) + w * (zt - thumb_end * 0.35 * s);
    let t1 = c + vv * 0.05 - u * (rh + 0.4 * s) + w * (zt + thumb_end * 0.1 * s);
    let rt = (0.34 * s).max(cfg.min_feature() / 2.0);
    ops.push(add(Cone(t0, t1, rt * 1.1, rt), 0.1)); // thumb
    ops.push(add(Sphere(t0 + (t1 - t0) * 0.45 + (t0 + (t1 - t0) * 0.45 - c).unit() * 0.1, rt), 0.05)); // thumb knuckle
    ops.push(add(Cone(t1, t1 - u * 0.22 * s - vv * 0.12 * s + w * thumb_end * 0.05, cfg.r_feature(0.2), cfg.tip(0.07)), 0.03));
    ops
}

/// Cloth wrap spiralling round a limb from a to b: goblin_scimitar.wrap_spiral (flat strips) on resin; on
/// FDM a rounded 1 mm cord half sunk into the limb, since a strip at the FDM minimums stands off a thin shin
/// as a block.
fn wrap(cfg: &Cfg, f: &mut Field, a: V3, b: V3, w: f64, tail: Option<V3>) {
    if !cfg.fdm {
        skirmisher::wrap_spiral(cfg, f, a, b, 2.0, w, tail);
        return;
    }
    let ax = (b - a).unit();
    let mut pts = biped::rays_points(f, &skirmisher::spiral(a, b, 2.0), 0.0, 1.0);
    pts.retain(|(p, _)| (*p - a).cross(ax).len() < 1.0);
    let cord: Vec<V3> = pts.iter().map(|&(p, n)| p - n * 0.15).collect();
    for run in cord.chunk_by(|a, b| (*b - *a).len() < 0.9).filter(|r| r.len() > 1) {
        biped::tube_even(f, run, 0.5, 0.12, false);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 52;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.07, 0.078));
    let z_at = |z: f64| hh + z;
    let g = hh + 0.05;
    let pelvis = v(0.55, Y0 - 0.1, z_at(7.35)); // shifted over the forward (left) foot
    let lean = rot(12.0, -4.0, -64.0); // side-on, pitched a little into the shot, the right hip dropped
    let ll = Local { c: pelvis, r: lean, s: 1.0 };
    let rl = lean;
    let (mut ops, shells) = skirmisher::torso_ops(&ll);
    let mut sh = Pair([-1.0, 1.0].map(|sx: f64| ll.p(v(sx * 2.2, 0.2, 4.1))));
    sh[1.0] = ll.p(v(2.15, 0.1, 4.0)); // bow shoulder set low, pushed toward the target
    sh[-1.0] = ll.p(v(-2.15, 0.3, 4.25)); // draw shoulder drawn back and up
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(sh[sx], 0.55), 0.3));
    }
    // neck and head: turned to look down the arrow, chin toward the bow shoulder
    let neck0 = ll.p(v(0.0, 0.25, 4.4));
    let head_c = ll.p(v(0.15, -0.55, 7.35));
    let head_r = rot(4.0, 7.0, -6.0);
    let pp = |q: V3| head_c + head_r * q;
    ops.push(add(Cone(neck0, pp(v(0.0, 0.35, -1.0)), 0.8, 0.62), 0.45));
    for sx in [-1.0, 1.0] {
        // sternocleidomastoids
        ops.push(add(
            Cone(pp(v(sx * 1.05, 0.55, -1.05)), ll.p(v(sx * 0.28, -1.05, 4.5)), cfg.pick(0.33, 0.5), cfg.pick(0.3, 0.5)),
            0.25,
        ));
    }
    ops.extend(skirmisher::nape_ops(cfg, &ll, pp));
    let (hb, hd, ears) = skirmisher::head_ops(cfg, head_c, head_r);
    ops.extend(hb);
    let det = hd;
    // legs: feet across the line of the shot, both knees flexed, the rear leg longer
    let hips = Pair([-1.0, 1.0].map(|sx: f64| ll.p(v(sx * 1.15, 0.2, -0.35))));
    let ankles = Pair([v(-0.55, Y0 + 3.3, z_at(1.1)), v(0.15, Y0 - 3.0, z_at(1.1))]);
    let poles = Pair([v(-1.0, 0.1, 0.0), v(-0.55, -1.0, 0.1)]);
    let fwds = Pair([v(-1.0, -0.15, 0.0), v(-0.75, -0.75, 0.0)]);
    let (mut legs, mut feet) = (Pair([[V3::default(); 3]; 2]), Vec::new());
    for sx in [-1.0, 1.0] {
        let (kk, aa) = two_bone(hips[sx], ankles[sx], 4.1, 3.95, poles[sx]);
        legs[sx] = [hips[sx], kk, aa];
        let (loo, _) = skirmisher::leg_ops(cfg, hips[sx], kk, aa, sx);
        ops.extend(loo);
        let (fo, fd) = skirmisher::foot_ops(cfg, aa, fwds[sx], g, sx, 0.0, 1.0, kk - aa);
        ops.extend(fo);
        feet.extend(fd);
    }
    // the shot: anchor under the right corner of the mouth, aim along -Y
    let ad = v(0.04, -1.0, -0.03).unit();
    let up_b = v(-0.16, 0.0, 1.0).unit(); // bow canted, top toward the archer's right
    let nnn = pp(v(-1.05, -1.45, -1.45)); // nock, at the anchor
    let left = up_b.cross(ad).unit();
    let rg = cfg.r_haft(0.62);
    let out_l = (-ad * 0.75 + left * 0.65).unit(); // back of the bow hand: toward the archer and out to the left
    let bow_at = |ld: f64| {
        let gg = nnn + ad * ld - up_b * 1.55 - left * (rg + 0.35);
        (gg, gg + out_l * (rg + 0.45) - up_b * 0.1)
    };
    let (mut loo, mut hii, mut ld) = (3.0, 12.0, 0.0);
    for _ in 0..30 {
        // bow position: the bow arm almost straight (5.45 of 5.65 mm)
        ld = 0.5 * (loo + hii);
        if (bow_at(ld).1 - sh[1.0]).len() > 5.45 {
            hii = ld;
        } else {
            loo = ld;
        }
    }
    let (gg, w_l) = bow_at(ld);
    let rest = gg + up_b * 1.55 + left * (rg + 0.35);
    let e_l = two_bone(sh[1.0], w_l, 2.9, 2.75, left * 0.6 - up_b * 0.8).0; // elbow rotated down and out
    // draw hand: three fingers on the string, the back of the hand out to the right, the forearm in line
    let s_dir = up_b; // string direction at the fingers (the V is symmetric about the arrow)
    let out_r = (-ad * 0.55 - left * 0.85).unit();
    let hc_r = nnn - s_dir * 0.68 - ad * 0.05; // index above the arrow, three fingers below
    let w_r = hc_r + out_r * (0.3 + 0.4) - ad * 0.5 - s_dir * 0.1;
    let e_r = two_bone(sh[-1.0], w_r, 2.9, 2.6, -ad * 1.0 - left * 0.3 + v(0.0, 0.0, 0.35)).0;
    let arms = Pair([[sh[-1.0], e_r, w_r], [sh[1.0], e_l, w_l]]);
    for [a, b, c] in [arms[1.0], arms[-1.0]] {
        ops.extend(skirmisher::arm_ops(cfg, a, b, c));
    }
    // field
    let (lo, mut hi) = {
        let (lo, hi) = bounds([ops_bounds(&ops), ops_bounds(&ears)]);
        {
            let (lo, hi) = (lo - V3::splat(1.5), hi + V3::splat(1.5));
            (lo.min(v(-r_top, -r_top, f64::MAX)), hi.max(v(r_top, r_top, f64::MIN)))
        }
    };
    hi[2] = hi[2].max(z_at(26.0));
    let mut f = Field::new(lo, hi, h);
    f.apply_ops(&ops);
    f.apply_ops(&det);
    outfit::goblin_skin(cfg, &mut f, seed, &[], (head_c, head_r));
    skirmisher::head_wrinkles(cfg, &mut f, head_c, head_r);
    f.apply_ops(&feet);
    // ribs under taut skin, costal arch, sternal furrow, clavicles, vertebra knobs, navel
    let rc = ll.p(v(0.0, -0.05, 2.95));
    for (j, z) in [3.3, 2.85, 2.42, 2.02].into_iter().enumerate() {
        for sx in [-1.0, 1.0] {
            let a_end = 35.0 + 7.0 * j as f64;
            let rays = linspace(a_end, 130.0, 7)
                .map(|az| {
                    (
                        rc + rl * v(0.0, 0.0, z - 2.95 - 0.55 * (1.0 - az / 130.0)),
                        rl * v(sx * az.to_radians().sin(), -az.to_radians().cos(), 0.0),
                    )
                })
                .collect::<Vec<_>>();
            let pts = biped::rays_points(&f, &rays, 0.0, 4.0).into_iter().map(|(p, nn)| p - nn * 0.07).collect::<Vec<_>>();
            if pts.len() > 2 {
                biped::tube(
                    &mut f,
                    &pts,
                    &(0..pts.len()).map(|i| if i == 0 || i == pts.len() - 1 { 0.1 } else { 0.13 }).collect::<Vec<_>>(),
                    0.14,
                    false,
                );
            }
        }
    }
    if !cfg.fdm {
        for sx in [-1.0, 1.0] {
            // costal arch
            let rays = [[0.05, -0.35], [0.3, -0.55], [0.6, -0.72], [0.95, -0.8]]
                .into_iter()
                .map(|[x, zz]| (rc, rl * v(sx * x, -1.0, zz).unit()))
                .collect::<Vec<_>>();
            let line = biped::rays_points(&f, &rays, 0.0, 4.0).into_iter().map(|(p, nn)| p + nn * 0.02).collect::<Vec<_>>();
            biped::tube_even(&mut f, &line, 0.07, 0.06, true);
        }
        let rays = [-0.3, 0.05, 0.4].into_iter().map(|zz| (rc, rl * v(0.0, -1.0, zz).unit())).collect::<Vec<_>>();
        // sternal furrow
        let line = biped::rays_points(&f, &rays, 0.0, 4.0).into_iter().map(|(p, nn)| p + nn * 0.03).collect::<Vec<_>>();
        biped::tube_even(&mut f, &line, 0.1, 0.08, true);
    }
    for z in linspace(1.3, 3.9, 6) {
        // vertebra knobs (the collar covers the top of the spine)
        if let Some(q) = f.surface_point(ll.p(v(0.0, 0.4, z)), rl * v(0.0, 1.0, 0.15), 3.0) {
            f.add(Sphere(q - rl * v(0.0, 0.12, 0.0), 0.2), 0.08);
        }
    }
    for sx in [1.0, -1.0] {
        let [_, ee, ww] = arms[sx];
        // forearm tendons
        let (u, vv, _) = frame(ww - ee, UP);
        for ang in [20.0_f64, 75.0, 200.0, 250.0] {
            let aaa = ang.to_radians();
            let dd = u * aaa.cos() + vv * aaa.sin();
            let pts = biped::rays_points(
                &f,
                &[0.4, 0.6, 0.8, 0.97].into_iter().map(|t| (ee + (ww - ee) * t, dd)).collect::<Vec<_>>(),
                0.0,
                2.0,
            )
            .into_iter()
            .map(|(p, nn)| p - nn * 0.05)
            .collect::<Vec<_>>();
            if pts.len() > 2 {
                biped::tube(&mut f, &pts, &[0.08, 0.1, 0.1, 0.09][..pts.len()], 0.06, false);
            }
        }
    }
    // cloth kilt from the belt to mid-thigh, hanging in folds, with a torn hem
    let gr = cfg.pick(0.36, 0.45);
    let mut kops = vec![
        add(Ellipsoid(shells[0].0, shells[0].1 + V3::splat(gr), shells[0].2), 0.0),
        add(Ellipsoid(shells[1].0, shells[1].1 + V3::splat(gr), shells[1].2), 0.6),
    ];
    for sx in [-1.0, 1.0] {
        // over the tops of the thighs
        let [_, kk, _] = legs[sx];
        kops.push(add(Cone(hips[sx], hips[sx] + (kk - hips[sx]) * 0.3, 1.0 + gr, 0.9 + gr), 0.7));
    }
    // the skirt hanging across both thighs
    kops.push(add(ll.ell(v(0.0, 0.15, -0.9), v(2.05 + gr, 1.45 + gr, 1.2), M3::ID), 0.8));
    let kilt_cut = |p: V3, d: f64| {
        let V3([lx, ly, lz]) = rl.inv(p - pelvis);
        let ang = lx.atan2(-ly);
        let hem = -1.75 + 0.3 * (ang * 5.0 + 0.5).sin() + 0.12 * (ang * 11.0).sin();
        let e = (1.1 - lz).min(lz - hem);
        let fold = ((0.6 - lz) / 2.0).clamp(0.0, 1.0); // folds deepen toward the hem
        let d = d - fold * 0.14 * (ang * 9.0 + 0.6 * (ang * 3.0).sin()).sin().powi(2);
        d.max(-e) + (1.0 - e / 0.5).clamp(0.0, 1.0) * (gr * 0.65)
    };
    let dk = Layer::over(&mut f, &kops, kilt_cut);
    outfit::texture(&mut f, |f, p| dk.on(f, p), 0.03, 0.55, seed + 5, v(1.0, 1.0, 0.5), 0.2);
    // belt with a knot, a pouch, and a hide flap behind
    let belt = biped::rays_points(
        &f,
        &arange(0.0, 360.0, 12.0)
            .collect::<Vec<_>>()
            .into_iter()
            .map(f64::to_radians)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|a| (ll.p(v(0.0, 0.1, 0.95)), rl * v(a.cos(), a.sin(), 0.0)))
            .collect::<Vec<_>>(),
        0.0,
        5.0,
    );
    biped::strap(cfg, &mut f, &belt, 0.6, 0.28, 0.08, true, 0, 0.28);
    let th = cfg.pick(0.85, 1.1);
    let pb = ll.p(v(0.0, 1.6, 0.75));
    f.add(
        skirmisher::flap(
            pb[0] + 0.3,
            (0.7, 0.9),
            (pb[1] + 0.15, pb[1] + 0.85),
            (pb[2] + 0.1, pb[2] - 2.6),
            th,
            seed + 41,
            (1.2, 0.3, 0.7),
        ),
        0.1,
    );
    if let Some(kn) = f.surface_point(ll.p(v(0.0, 0.1, 0.95)), rl * v(0.5, -1.0, 0.0).unit(), 5.0) {
        // knot with two hanging ends
        let nk = f.normal(kn);
        f.add(Ellipsoid(kn + nk * 0.2, v(0.42, 0.32, 0.36), basis(nk, v(0.0, 0.0, 1.0))), 0.08);
        for [sd, ln] in [[-0.25, 1.4], [0.3, 1.0]] {
            let e0 = kn + nk * 0.25;
            let e1 = e0 + v(sd, -0.05, -ln) + nk * 0.15;
            f.add(
                Cuboid(e0 + (e1 - e0) * 0.5, v(0.27, cfg.pick(0.2, 0.5), (e1 - e0).len() / 2.0), 0.1, basis(e1 - e0, nk)),
                0.06,
            );
        }
    }
    let p = f.surface_point(ll.p(v(0.0, 0.1, 0.95)), rl * v(-1.0, -0.4, 0.0).unit(), 5.0);
    if let Some(p) = p {
        // pouch on the right hip
        let dirv = rl * v(-1.0, -0.4, 0.0).unit();
        let dn = v(0.0, 0.0, -1.0);
        let mp = basis(dirv, dn);
        let c0 = p + dirv * 0.22 + dn * 0.5;
        f.add(Cuboid(c0, v(0.5, 0.55, 0.36), 0.25, mp), 0.15);
        f.add(Cuboid(c0 - dn * 0.28 + dirv * 0.2, v(0.53, 0.33, cfg.pick(0.24, 0.3)), 0.12, mp), 0.1); // flap
        f.add(Sphere(c0 + dirv * 0.44 - dn * 0.05, cfg.r_feature(0.13)), 0.03); // toggle
    }
    // cloth cowl: a loose hood thrown back off the head, bunched round the neck and over the shoulders,
    // with radial folds and a ragged hem; the bare head and ears stay free
    f.apply_ops(&ears);
    // round the neck the hood, thrown back, bunched on the nape
    let cowl_parts = vec![
        Box::new(Cone(pp(v(0.0, 0.9, -1.35)), ll.p(v(0.0, 0.3, 4.55)), 1.3, 1.55)) as Box<dyn Prim>,
        Box::new(Ellipsoid(ll.p(v(0.0, 0.25, 4.5)), v(2.3, 1.75, 0.9), lean)),
        Box::new(Ellipsoid(ll.p(v(0.0, 1.25, 4.75)), v(1.5, 0.75, 0.75), lean * rot(-30.0, 0.0, 0.0))),
    ];
    let keep = move |p: V3| {
        let lz = rl.inv(p - pelvis)[2];
        let ang = (p[0] - pelvis[0]).atan2(p[1] - pelvis[1]);
        let hem = 3.85 + 0.22 * (ang * 7.0).sin() + 0.12 * (ang * 17.0 + 1.0).sin();
        hem - lz
    };
    // the cowl stops short of the skull and jaw
    let head_clear = vec![Box::new(Ellipsoid(pp(v(0.0, -0.2, 0.35)), v(1.95, 2.3, 1.85), head_r)) as Box<dyn Prim>];
    let cowl = Garment::new(cfg, cowl_parts, cfg.pick(0.5, 0.65)).blend(0.6).keep(keep).holes(head_clear);
    let dh = Layer::over(&mut f, &[add(cowl, 0.0)], |_, d| d);
    outfit::texture(&mut f, |f, p| dh.on(f, p), 0.04, 0.6, seed + 5, v(1.0, 1.0, 0.6), 0.2);
    let nc = ll.p(v(0.0, 0.3, 4.6));
    for a in arange(15.0, 360.0, 40.0).collect::<Vec<_>>().into_iter().map(f64::to_radians).collect::<Vec<_>>() {
        // radial folds draping from the neck
        let dv = rl * v(a.sin(), -a.cos(), -0.35);
        if let Some(p) = f.surface_point(nc, dv, 4.0) {
            if dh.on(&f, p) {
                let nn = f.normal(p);
                let dd = dv.perp(nn);
                f.add(Cone(p - dd * 0.45 - nn * 0.12, p + dd * 0.55 - nn * 0.12, 0.2, 0.15), 0.2);
            }
        }
    }
    // quiver on the back: the mouth behind the right shoulder, capped bottom by the left hip
    let (q_top, q_bot) = (ll.p(v(-1.85, 2.3, 5.05)), ll.p(v(1.45, 2.0, 0.55)));
    let qa = (q_top - q_bot).unit();
    let rq = 0.8;
    let qu = (ll.r * v(0.0, 1.0, 0.0)).perp(qa); // outward from the back
    let qv = qa.cross(qu);
    // a soft leather tube, flattened against the back and flaring a little toward the mouth, slightly
    // bellied where the arrows sit (swept elliptical section, imp `_Limb`)
    let wall = cfg.pick(0.4, 0.5);
    let qprof = [
        (0.0, 0.66, 0.52, 0.0),
        (0.12, 0.72, 0.56, 0.02),
        (0.5, 0.8, 0.6, 0.04),
        (0.88, 0.86, 0.64, 0.02),
        (1.0, 0.88, 0.66, 0.0),
    ];
    f.add(ProfileLimb::new(cfg, q_bot, q_top, qu, &qprof), 0.3);
    // rolled, stiffened mouth
    f.add(
        ProfileLimb::new(
            cfg,
            q_top - qa * 0.38,
            q_top + qa * 0.02,
            qu,
            &[(0.0, 0.98, 0.76, 0.0), (0.5, 1.04, 0.8, 0.0), (1.0, 1.0, 0.78, 0.0)],
        ),
        0.08,
    );
    f.sub(
        ProfileLimb::new(
            cfg,
            q_top - qa * 1.2,
            q_top + qa * 0.6,
            qu,
            &[(0.0, 0.86 - wall, 0.64 - wall, 0.0), (1.0, 0.88 - wall, 0.66 - wall, 0.0)],
        ),
        0.05,
    );
    // stitched bottom cap
    f.add(ProfileLimb::new(cfg, q_bot - qa * 0.12, q_bot + qa * 0.3, qu, &[(0.0, 0.72, 0.58, 0.0), (1.0, 0.8, 0.64, 0.0)]), 0.12);
    // leather grain on the quiver tube
    let in_q = |_: &Field, p: V3| {
        let t = ((p - q_bot).dot(qa) / (q_top - q_bot).len()).clamp(0.0, 1.0);
        (p - q_bot - (q_top - q_bot) * t).len() < rq + 0.35
    };
    outfit::texture(&mut f, in_q, 0.05, 0.5, seed + 9, v(1.0, 1.0, 1.0), 0.2);
    for tt in [0.28, 0.72] {
        // two narrow strap loops, not a stack of rings
        let c = q_bot + (q_top - q_bot) * tt;
        let w = 0.72 + 0.12 * tt + 0.09;
        f.add(
            ProfileLimb::new(cfg, c - qa * 0.13, c + qa * 0.13, qu, &[(0.0, w, w - 0.18, 0.04), (1.0, w, w - 0.18, 0.04)]),
            0.04,
        );
    }
    if !cfg.fdm {
        // stitched seam up the side
        let sp = linspace(0.1, 0.9, 10).map(|t| q_bot + (q_top - q_bot) * t + qv * (0.68 + 0.18 * t - 0.03)).collect::<Vec<_>>();
        biped::tube_even(&mut f, &sp, 0.05, 0.02, true);
        for (aaa, b) in sp.windows(2).map(|w| (w[0], w[1])) {
            let m = (aaa + b) / 2.0;
            f.sub(Cone(m - qu * 0.18, m + qu * 0.18, 0.05, 0.05), 0.015);
        }
    }
    for (kkk, [ang, ln]) in
        [[0.2_f64, 2.6_f64], [1.25, 3.2], [2.3, 2.3], [3.35, 2.9], [4.4, 2.45], [5.4, 3.05]].into_iter().enumerate()
    {
        let off = (qu * ang.cos() * 0.75 + qv * ang.sin()) * 0.36;
        let d = (qa + off * 0.8).unit(); // fanned out of the mouth
        let nock = q_top - qa * 0.7 + off + d * ln;
        arrow(cfg, &mut f, nock, -d, ln + 0.6, seed + kkk as u64, false, true, Some(off));
    }
    let mut pts = Vec::new();
    for q in [
        v(-1.6, 2.4, 5.1),
        v(-0.4, 1.4, 5.2),
        v(1.6, -0.1, 4.95),
        v(2.1, -1.3, 3.8),
        v(1.35, -2.0, 2.4),
        v(0.0, -2.05, 1.6),
        v(-1.4, -1.7, 1.15),
    ] {
        let o = ll.p(v(0.0, 0.3, 2.8));
        if let Some(p) = f.surface_point(o + (ll.p(q) - o) * 0.2, ll.p(q) - o, 6.0) {
            pts.push((p, f.normal(p)));
        }
    }
    // sling strap over the left shoulder, across the chest to the belt
    biped::strap(cfg, &mut f, &pts, 0.6, 0.26, 0.08, false, 0, 0.28);
    // wraps round the shins and the draw forearm; a laced bracer on the bow forearm
    for sx in [-1.0, 1.0] {
        let [_, kk, aa] = legs[sx];
        wrap(cfg, &mut f, aa + (kk - aa) * -0.02, aa + (kk - aa) * 0.45, 0.42, (sx > 0.0).then_some(v(0.15, -0.2, -0.4)));
    }
    let [_, ee, ww] = arms[-1.0];
    wrap(cfg, &mut f, ee + (ww - ee) * 0.5, ee + (ww - ee) * 0.92, 0.4, None);
    let [_, ee, ww] = arms[1.0];
    let (a0, a1) = (ee + (ww - ee) * 0.3, ee + (ww - ee) * 0.9);
    f.add(Cone(a0, a1, cfg.pick(0.6, 0.7), cfg.pick(0.46, 0.66)), 0.08); // bracer
    // rolled edges
    f.add(Cone(a0 - (ww - ee).unit() * 0.05, a0 + (ww - ee).unit() * 0.12, cfg.pick(0.66, 0.76), cfg.pick(0.66, 0.76)), 0.04);
    f.add(Cone(a1 - (ww - ee).unit() * 0.12, a1 + (ww - ee).unit() * 0.05, cfg.pick(0.52, 0.72), cfg.pick(0.52, 0.72)), 0.04);
    let lace_side = (-left + v(0.0, 0.0, -0.4)).perp(ww - ee); // lacing on the inside of the forearm
    for (_, t) in linspace(0.38, 0.82, 4).enumerate() {
        let c = ee + (ww - ee) * t;
        let r = cfg.pick(0.6, 0.7) + (cfg.pick(0.46, 0.66) - cfg.pick(0.6, 0.7)) * (t - 0.3) / 0.6;
        let xxx = (ww - ee).cross(lace_side).unit() * 0.28;
        f.add(
            Cone(
                c + lace_side * r - xxx,
                c + (ww - ee).unit() * 0.25 + lace_side * r + xxx,
                cfg.r_feature(0.1),
                cfg.r_feature(0.1),
            ),
            0.03,
        );
        f.add(
            Cone(
                c + lace_side * r + xxx,
                c + (ww - ee).unit() * 0.25 + lace_side * r - xxx,
                cfg.r_feature(0.1),
                cfg.r_feature(0.1),
            ),
            0.03,
        );
    }
    // bow, nocked arrow and hands
    bow(cfg, &mut f, gg, up_b, ad, nnn, seed + 20);
    arrow(cfg, &mut f, nnn, ad, (rest - nnn).len() + 0.8, seed + 11, true, true, Some(-left));
    f.apply_each(&hand_ops(cfg, gg, up_b, out_l, rg, 0.7, 1.0, 250.0, None));
    f.apply_each(&hand_ops(cfg, hc_r, s_dir, out_r, cfg.r_feature(0.3), 0.68, 1.0, 215.0, None));
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let head_top = skirmisher::head_top(head_c, head_r) - hh;
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&m_body), &[("head_top", head_top)])
}

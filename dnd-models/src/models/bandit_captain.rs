//! Bandit Captain (#58), Medium, 25 mm base: the bandit leader in a swaggering stance, weight on the
//! right leg, the left boot planted on a strongbox, chest out and chin up, a scimitar resting on the
//! right shoulder and a parrying dagger held low and forward in the left hand.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, basis, linspace, rot, v};
use crate::kits::garb::cloth_noise;
use crate::kits::limbs::{chain, chain_even};
use crate::kits::monster::human::dagger_ops;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::prims::{Blade, Inter, Plane, Skirt};
use crate::kits::scimitar::scimitar;
use crate::kits::{bandit, pose};
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Sphere, add, cuts, ops_bounds, sub};
use crate::{Built, Cfg, Result, figure, union};
use std::f64::consts::PI;

/// Skull crown above the base top; the hat rises above it.
const CROWN: f64 = 30.9;
const CHEST_C: [f64; 2] = [3.0, -3.9];
const CHEST_YAW: f64 = 18.0;
/// The pose, the ground under the right boot and the top of the strongbox under the left one.
fn stance(hh: f64) -> (Joints, f64, f64) {
    let s = 1.04;
    let g = hh - 0.15;
    let za = g + 1.35 * s;
    let lid_top = hh + 2.3 + 1.5;
    let mut p = Pose {
        scale: s,
        pelvis: v(-0.5, 1.0, 0.0),
        pelvis_rot: v(-2.0, -5.0, 14.0),
        chest_rot: v(-8.0, 3.0, -6.0),
        head_rot: v(-6.0, 4.0, -14.0),
        ankle: Sides(v(-1.9, 1.6, za), v(CHEST_C[0] - 0.1, CHEST_C[1] + 0.35, lid_top + 1.25 * s)),
        toe: Sides(v(-0.55, -0.85, 0.0), v(0.35, -1.0, 0.0)),
        knee_pole: Sides(v(-0.3, -1.0, 0.0), v(0.4, -1.0, 0.3)),
        hand: Sides(v(-4.0, -3.0, hh + 22.0), v(3.5, -5.0, hh + 15.0)),
        elbow_pole: Sides(v(-0.85, 0.0, -0.8), v(0.9, 0.6, -0.3)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(-0.5, 1.0, hh + CROWN - (j0.crown[2] - j0.pelvis[2]));
    let j0 = p.solve();
    p.hand = Sides(j0.sh[-1.0] + v(-0.4, -3.2, -1.7) * s, v(3.7, -4.6, hh + 15.4));
    (p.solve(), g, lid_top)
}

fn strongbox_ops(cfg: &Cfg, hh: f64, lid_top: f64) -> [Vec<Op>; 2] {
    let c = v(CHEST_C[0], CHEST_C[1], 0.0);
    let rr = rot(0.0, 0.0, CHEST_YAW);
    let (ex, ey, ez) = (rr.0[0], rr.0[1], rr.0[2]);
    let zb = hh - 0.3;
    let (lr, lx, ly) = (1.5, 2.6, 1.7); // lid radius, half length, half depth
    let hz = (lid_top - lr - zb) / 2.0;
    let body_c = c + ez * (zb + hz);
    let mut ops = vec![add(Cuboid(body_c, v(lx, ly, hz), 0.15, rr), 0.0)];
    let (lid_ax0, lid_ax1) = (c + ez * (lid_top - lr) - ex * (lx - 0.02), c + ez * (lid_top - lr) + ex * (lx - 0.02));
    let lid = Inter(Cone(lid_ax0, lid_ax1, lr, lr), Plane(c + ez * (lid_top - lr - 0.05), (-ez).unit()), 0.05);
    ops.push(add(lid, 0.1));
    // lid seam
    let mut det =
        if cfg.fdm { Vec::new() } else { vec![sub(Cuboid(c + ez * (lid_top - lr), v(lx + 0.2, ly + 0.1, 0.07), 0.0, rr), 0.03)] };
    for x in [-1.75, 0.0, 1.75] {
        // iron bands over the lid and down the front and back
        det.push(add(
            Inter(
                Cone(lid_ax0 + ex * (lx + x - 0.2), lid_ax0 + ex * (lx + x + 0.2), lr + 0.06, lr + 0.06),
                Plane(c + ez * (lid_top - lr - 0.05), (-ez).unit()),
                0.03,
            ),
            0.04,
        ));
        det.push(add(Cuboid(body_c + ex * x, v(0.2, ly + 0.1, hz), 0.06, rr), 0.04));
    }
    let lock = c + ez * (lid_top - lr - 0.25) - ey * (ly + 0.08);
    det.push(add(Cuboid(lock, v(0.6, cfg.fdm_min(0.3, 0.5), 0.7), 0.1, rr), 0.04));
    det.push(sub(Cone(lock - ey * 0.36 + ez * 0.18, lock - ey * 0.36 - ez * 0.22, 0.13, 0.13), 0.02)); // keyhole
    for x in [-lx + 0.3, lx - 0.3] {
        // corner studs
        for z in [zb + 0.55, lid_top - lr - 0.4] {
            det.push(add(Sphere(c + ez * z + ex * x - ey * (ly - 0.05), cfg.pick(0.32, 0.55)), 0.04)); // FDM: studs >= 1 mm
        }
    }
    [ops, det]
}

/// Moustache, short beard, scar, hair queue.
fn face_ops(cfg: &Cfg, jt: &Joints) -> [Vec<Op>; 2] {
    let (s, rr) = (jt.hs, jt.rh);
    let ee = |q: V3, r: V3| Ellipsoid(jt.on_head(q), r * s, rr);
    let mut ops = vec![add(
        union![0.3 * s; ee(v(0.0, -1.55, -1.85), v(1.2, 0.8, 0.95)), ee(v(0.0, -1.15, -1.4), v(1.36, 1.05, 0.82))],
        0.25 * s,
    )];
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        // moustache: from under the nose, drooping past the mouth corners
        det.extend(chain(
            &[jt.on_head(v(sx * 0.1, -2.45, -0.98)), jt.on_head(v(sx * 0.55, -2.4, -1.15)), jt.on_head(v(sx * 0.85, -2.2, -1.6))],
            &[cfg.r_feature(0.26 * s), cfg.r_feature(0.24 * s), cfg.r_feature(0.17 * s)],
            0.08 * s,
        ));
    }
    // mouth line
    det.push(sub(Cone(jt.on_head(v(-0.42, -2.42, -1.48)), jt.on_head(v(0.42, -2.42, -1.48)), 0.08 * s, 0.08 * s), 0.04 * s));
    for x in linspace(-1.0, 1.0, 7) {
        // beard strands
        det.push(sub(
            Cone(
                jt.on_head(v(x * 1.1, -1.9 + 0.5 * x.abs(), -1.35)),
                jt.on_head(v(x * 0.85, -2.15 + 0.35 * x.abs(), -2.2)),
                0.06 * s,
                0.06 * s,
            ),
            0.04 * s,
        ));
    }
    // scar: brow, across the left eye, onto the cheek
    let scar = chain_even(
        &[
            jt.on_head(v(0.45, -2.15, 0.85)),
            jt.on_head(v(0.62, -2.28, 0.1)),
            jt.on_head(v(0.8, -2.18, -0.55)),
            jt.on_head(v(1.05, -1.95, -1.05)),
        ],
        0.075 * s,
        0.03 * s,
    );
    det.extend(cuts(scar));
    // hair queue at the nape with a ribbon tie
    let (q0, q1) = (jt.on_head(v(0.0, 1.9, -0.75)), jt.on_head(v(0.0, 1.95, -2.45))); // hangs close to the nape
    ops.push(add(Cone(q0, q1, 0.48 * s, 0.24 * s), 0.25 * s));
    // ribbon wrap
    det.push(add(
        Cone(q0 + (q1 - q0) * 0.22, q0 + (q1 - q0) * 0.36, 0.52 * s + cfg.pick(0.0, 0.15), 0.52 * s + cfg.pick(0.0, 0.15)),
        0.06 * s,
    ));
    [ops, det]
}

fn coat_details(cfg: &Cfg, f: &mut Field, jt: &Joints) {
    let (s, rc, rp) = (jt.s, jt.rc, jt.rp);
    let (up_c, fwd_c, side_c) = (rc * v(0.0, 0.0, 1.0), rc * v(0.0, -1.0, 0.0), rc * v(1.0, 0.0, 0.0));
    let ch = jt.chest;
    // banded leather armour between the lapels: horizontal plate edges and stitching
    for z in linspace(-3.0, 1.0, 6) {
        let pts = pose::surface_ring(f, ch + up_c * z * s, up_c, fwd_c, 7, 0.0, 6.0, Some((-0.5, 0.5)));
        if pts.len() > 2 {
            for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
                f.add(Cone(a, b, cfg.r_feature(0.16 * s), cfg.r_feature(0.16 * s)), 0.1 * s);
            }
            for q in pts[1..pts.len() - 1].iter().copied() {
                f.sub(Sphere(q - up_c * 0.32 * s, 0.09 * s), 0.03);
            }
        }
    }
    // lapels and front edges of the coat, with buttons
    for sx in [-1.0, 1.0] {
        let mut edge = Vec::new();
        for z in linspace(-3.8, 2.6, 11) {
            let w = 1.25 + 0.35 * (z - 0.4).max(0.0);
            if let Some(q) = f.surface_point(ch + up_c * z * s + side_c * sx * w * s, fwd_c + side_c * sx * 0.35, 6.0) {
                edge.push((z, q));
            }
        }
        for ((z0, a), (_, b)) in edge.windows(2).map(|w| (w[0], w[1])) {
            let wid = (if z0 < 0.4 { 0.75 } else { 1.0 + 0.5 * (z0 - 0.4) }) * s;
            let m = (a + b) / 2.0;
            f.add(
                Cuboid(
                    m + side_c * sx * 0.3 * wid - (m - ch).unit() * 0.1 * s,
                    v(0.5 * wid, cfg.fdm_min(0.32 * s, 0.5), 0.5 * (b - a).len() + 0.05),
                    0.15 * s,
                    basis(b - a, m - ch),
                ),
                0.08 * s,
            );
        }
        for &(_, q) in edge.iter().take(7).skip(1).step_by(2) {
            f.add(Sphere(q + side_c * sx * 0.55 * s + (q - ch).unit() * 0.2 * s, cfg.r_feature(0.24 * s)), 0.05);
        }
    }
    // turned-down collar behind the neck
    let col = pose::surface_ring(f, jt.neck - up_c * 0.35 * s, up_c, -fwd_c, 11, 0.0, 4.5, Some((-1.9, 1.9)));
    pose::add_strap(
        f,
        &col.iter().copied().map(|q| q + up_c * 0.15 * s).collect::<Vec<_>>(),
        jt.neck,
        1.3 * s,
        cfg.fdm_min(0.5 * s, 1.0),
        false,
        0.15 * s,
        2.5,
    );
    // sash and belt with a large buckle
    let wc = jt.pelvis + rp * (v(0.0, 0.0, 1.3) * s);
    let (zp, fp) = (rp * v(0.0, 0.0, 1.0), rp * v(0.0, -1.0, 0.0));
    let sash = pose::surface_ring(f, wc + zp * 0.35 * s, zp, fp, 40, 0.12, 12.0, None);
    pose::add_strap(f, &sash, wc, 1.5 * s, cfg.fdm_min(0.62 * s, 1.0), true, 0.15, 2.5);
    let belt = pose::surface_ring(f, wc - zp * 0.55 * s, zp, fp, 40, 0.1, 12.0, None);
    pose::add_strap(f, &belt, wc, 0.7 * s, cfg.fdm_min(0.62 * s, 1.0), true, 0.08, 2.5);
    let q = f.surface_point(wc - zp * 0.55 * s, fp, 6.0);
    if let Some(q) = q {
        let mm = {
            let m = basis(fp, zp).0;
            M3([m[0], m[2], m[1]])
        };
        // (side, out, up)
        f.add(Cuboid(q + fp * 0.35 * s, v(0.8 * s, cfg.fdm_min(0.3 * s, 0.5), 0.65 * s), 0.15 * s, mm), 0.06);
        f.sub(Cuboid(q + fp * 0.75 * s, v(0.48, 0.2, 0.34) * s, 0.08 * s, mm), 0.04);
    }
    // sash knot and hanging ends at the right hip
    if let Some(q) = f.surface_point(wc + zp * 0.35 * s, rp * v(-1.0, -0.5, 0.0).unit(), 6.0) {
        f.add(Sphere(q, 0.6 * s), 0.2 * s);
        let tt = cfg.pick(0.7, 1.05);
        // FDM: ends >= 1.2 mm wide
        f.add(
            Blade::new(
                &[q, q + v(-0.25, -0.2, -1.6) * s, q + v(-0.35, -0.1, -3.0) * s],
                &[0.5, 0.45, 0.4].into_iter().map(|w| (w * s).max(cfg.pick(0.0, 0.6))).collect::<Vec<_>>(),
                tt,
                rp * v(-1.0, -0.5, 0.0).unit(),
            ),
            0.1 * s,
        );
    }
    // baldric from the right shoulder to the left hip, scabbard hanging behind the left hip
    let ax = rc * v(0.75, 0.0, 0.66).unit();
    let bal = pose::surface_ring(f, ch - up_c * 0.8 * s, ax, fwd_c, 44, 0.15, 10.0, None);
    pose::add_strap(f, &bal, ch, 0.85 * s, cfg.fdm_min(0.45 * s, 1.0), true, 0.1, 2.5);
    let hip_l = jt.pelvis + rp * (v(3.1, 0.6, -0.3) * s);
    let sc0 = hip_l + rp * (v(0.5, 0.6, 0.0) * s);
    let pts = linspace(0.0, 1.0, 7).map(|u| sc0 + v(0.2 * u, 1.2 * u + 1.5 * u * u, -6.5 * u) * s).collect::<Vec<_>>();
    for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
        f.add(Cone(a, b, cfg.r_haft(0.62) * s, cfg.r_haft(0.58) * s), 0.05);
    }
    f.add(Cone(pts[0] - (pts[1] - pts[0]) * 0.1, pts[0] + (pts[1] - pts[0]) * 0.7, 0.8 * s, 0.8 * s), 0.08); // throat
    f.add(Sphere(pts[pts.len() - 1], 0.7 * s), 0.1); // chape
    // deep cuffs with buttons; sleeve folds
    for sx in [-1.0, 1.0] {
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        // turned-back cuff: a band flaring a little off the sleeve toward the elbow, open at the wrist,
        // with the slit at the back (resin only) and three buttons along it
        let (a, b) = (wr + (el - wr) * 0.04, wr + (el - wr) * 0.38);
        f.add(Cone(a, b, 0.86 * s, 1.06 * s), 0.1 * s);
        let u = basis(b - a, v(0.0, 0.0, 1.0)).0[1];
        if !cfg.fdm {
            f.sub(Cone(a - (b - a) * 0.05 + u * 0.95 * s, b - (b - a) * 0.1 + u * 1.08 * s, 0.07 * s, 0.07 * s), 0.03); // slit
        }
        for t in [0.25, 0.5, 0.75] {
            f.add(
                Sphere(
                    a + (b - a) * t + u * (0.9 + 0.16 * t) * s - basis(b - a, v(0.0, 0.0, 1.0)).0[0] * 0.25 * s,
                    cfg.r_feature(0.16 * s),
                ),
                0.03,
            );
        }
        // FDM: one fold (two leave a thin ridge in the crook)
        pose::sleeve_folds(f, el, jt.sh[sx], 1.1 * s, cfg.choose(2, 1), s, wr - el);
        pose::sleeve_folds(f, jt.knee[sx], jt.hip[sx], 1.2 * s, 2, s, jt.ankle[sx] - jt.knee[sx]);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 58;
    let diam = 25.0;
    let (_, hh, _) = base_dims(diam);
    let h = cfg.vox(0.1);
    let (jt, g, lid_top) = stance(hh);
    let s = jt.s;
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    ops.extend(pose::torso(&jt, 0.0, 1.08));
    ops.extend(bandit::torso_extra_ops(&jt));
    ops.extend(bandit::garment_ops(&jt, 1.05));
    for sx in [-1.0, 1.0] {
        ops.extend(bandit::arm_ops(&jt, sx, 1.12, false));
        ops.extend(bandit::leg_ops(&jt, sx, 1.06));
        // left sole pressed onto the curved lid, not floating on it
        let (b, d) = bandit::boot_ops(cfg, &jt, sx, if sx < 0.0 { g } else { lid_top - 0.4 }, 0.5, true, 0.3);
        ops.extend(b);
        det.extend(d);
    }
    let (hb, hd) = bandit::head_ops(cfg, &jt, false, true, 1.06, 1.0, true);
    ops.extend(hb);
    det.extend(hd);
    let [fo, fd] = face_ops(cfg, &jt);
    let (to, td) = bandit::tricorn_ops(cfg, &jt);
    let pel = jt.pelvis;
    let coat = || Skirt {
        flare: 0.33,
        open: (0.22, 1.12),
        folds: (0.2, 9.0),
        hem_amp: 0.25,
        vent: 0.0,
        yaw: 14.0,
        ..Skirt::new(v(pel[0], pel[1] + 0.05, 0.0), 2.75 * s, 1.95 * s, pel[2] + 0.7, pel[2] - 7.6 * s, cfg.pick(1.0, 1.2))
    };
    let [so, sd] = strongbox_ops(cfg, hh, lid_top);
    // weapons
    let rc = jt.hand[-1.0];
    let tgt = jt.sh[-1.0] + v(-1.35, 0.4, 2.3) * s; // blade laid back over the shoulder, clear of the hat brim
    let r_ax = (tgt - (rc + (tgt - rc).unit() * 1.2 * s)).unit();
    let fb_r = bandit::grip_ops(cfg, rc, r_ax, v(-1.0, -0.4, 0.0), cfg.r_haft(0.42), s, 1.0, 245.0, true);
    let lc = jt.hand[1.0];
    let l_ax = v(0.15, -0.8, 0.55).unit();
    let fb_l = bandit::grip_ops(cfg, lc, l_ax, v(0.9, 0.1, 0.3), cfg.r_haft(0.45), s, 1.0, 245.0, true);
    let mut dag = dagger_ops(cfg, lc, l_ax, v(0.95, 0.0, 0.3), 4.2, s, true);
    let wd = (v(0.95, 0.0, 0.3) - l_ax * v(0.95, 0.0, 0.3).dot(l_ax)).unit().cross(l_ax);
    let g0 = lc + l_ax * 1.0 * s;
    // long quillons of the main-gauche
    dag.extend(chain_even(
        &[g0 - wd * 1.7 * s + l_ax * 0.45 * s, g0 - wd * 0.6 * s, g0 + wd * 0.6 * s, g0 + wd * 1.7 * s + l_ax * 0.45 * s],
        cfg.r_feature(0.3) * s,
        0.06,
    ));
    let ring_c = g0 + l_ax.cross(wd).unit() * 0.9 * s;
    let ring = linspace(0.0, 2.0 * PI, 11)
        .map(|a| ring_c + (l_ax.cross(wd).unit() * a.cos() + l_ax * a.sin()) * (0.75 * s))
        .collect::<Vec<_>>();
    dag.extend(chain_even(&ring, cfg.r_feature(0.26) * s, 0.05)); // side ring guard
    // room for the scimitar in the field
    let reach = [-3.6, 4.0, 9.8].into_iter().map(|u| add(Sphere(rc + r_ax * u * s, 2.0), 0.0)).collect::<Vec<_>>();
    let coat_box = [add(coat(), 0.0)];
    let boxes = [&ops[..], &det, &fo, &to, &td, &coat_box, &so, &dag, &fb_r, &fb_l, &reach].map(ops_bounds);
    let lo = boxes.iter().map(|b| b.0).fold(V3::splat(f64::MAX), V3::min) - V3::splat(1.2);
    let hi = boxes.iter().map(|b| b.1).fold(V3::splat(f64::MIN), V3::max) + V3::splat(1.2);
    let mut f = Field::new(v(lo[0], lo[1], lo[2].max(hh - 1.0)), hi, h);
    f.apply_each(&ops);
    f.apply_each(&fo);
    f.add(coat(), 0.3);
    cloth_noise(&mut f, seed, 0.05, 1.4, &[(jt.head, 2.9 * s)]);
    f.apply_each(&det);
    f.apply_each(&fd);
    bandit::garment_details(cfg, &mut f, &jt, true, 0);
    coat_details(cfg, &mut f, &jt);
    // edge turned outward, flat toward the viewer
    scimitar(cfg, &mut f, rc, r_ax, v(-1.0, 0.3, 0.2), 8.0);
    for part in [&to, &td, &so, &sd, &fb_r, &dag, &fb_l] {
        f.apply_each(part);
    }
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let base = textured_base(diam, Style::Cobblestone, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", jt.crown[2] - hh)])
}

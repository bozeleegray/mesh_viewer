//! Goblin (scimitar) (#51), Small, 25 mm base: a lean, wiry goblin in a hunched fighting crouch, knees
//! flexed, weight over the forward left foot and the right heel raised, trunk pitched forward and head
//! thrust out, a forged scimitar cocked back over the right shoulder and a battered round shield pushed
//! forward on the left arm.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, basis, frame, linspace, rot, v};
use crate::kits::common::{Local, arange};
use crate::kits::outfit::Layer;
use crate::kits::place::two_bone;
use crate::kits::skirmisher;
use crate::kits::{biped, outfit, pose};
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Sphere, add, bounds, ops_bounds};
use crate::{Built, Cfg, Result, figure};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 51;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.07, 0.078));
    let z_at = |z: f64| hh + z;
    let g = hh + 0.05;
    let pelvis = v(0.1, 0.9, z_at(7.5));
    let lean = rot(28.0, 0.0, -10.0); // hunched: pitched well forward, turned a little toward the shield side
    let ll = Local { c: pelvis, r: lean, s: 1.0 };
    let rl = lean;
    let (mut ops, shells) = skirmisher::torso_ops(&ll);
    let sh = Pair([-1.0, 1.0].map(|sx: f64| ll.p(v(sx * 2.2, 0.2, 4.1))));
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(sh[sx], 0.55), 0.3));
    }
    // neck and head: thrust forward, chin up to look at the foe
    let neck0 = ll.p(v(0.0, 0.25, 4.4));
    let head_c = ll.p(v(0.0, -1.0, 7.6));
    let head_r = rot(-8.0, 3.0, 2.0);
    let ppp = |q: V3| head_c + head_r * q;
    ops.push(add(Cone(neck0, ppp(v(0.0, 0.35, -1.0)), 0.8, 0.62), 0.45)); // stringy neck
    for sx in [-1.0, 1.0] {
        // sternocleidomastoids
        ops.push(add(
            Cone(ppp(v(sx * 1.05, 0.55, -1.05)), ll.p(v(sx * 0.28, -1.05, 4.5)), cfg.pick(0.33, 0.5), cfg.pick(0.3, 0.5)),
            0.25,
        ));
    }
    ops.extend(skirmisher::nape_ops(cfg, &ll, ppp));
    let (hb, hd, ears) = skirmisher::head_ops(cfg, head_c, head_r);
    ops.extend(hb);
    let det = hd;
    // crouched legs: weight on the forward left foot, right foot back on the ball with the heel up
    let hips = Pair([-1.0, 1.0].map(|sx: f64| ll.p(v(sx * 1.15, 0.2, -0.35))));
    let ankles = Pair([v(-2.5, 3.0, z_at(1.55)), v(2.55, -2.3, z_at(1.05))]);
    let poles = Pair([v(-0.15, -1.0, -0.2), v(0.25, -1.0, 0.1)]);
    let (mut legs, mut feet) = (Pair([[V3::default(); 3]; 2]), Vec::new());
    for sx in [-1.0, 1.0] {
        let (kk, aa) = two_bone(hips[sx], ankles[sx], 4.1, 3.95, poles[sx]);
        legs[sx] = [hips[sx], kk, aa];
        let (loo, _) = skirmisher::leg_ops(cfg, hips[sx], kk, aa, sx);
        ops.extend(loo);
        let (fo, fd) = skirmisher::foot_ops(
            cfg,
            aa,
            if sx > 0.0 { v(0.3 * sx, -1.0, 0.0) } else { v(-0.2, -1.0, 0.0) },
            g,
            sx,
            if sx > 0.0 { 0.0 } else { 0.55 },
            1.0,
            kk - aa,
        );
        ops.extend(fo);
        feet.extend(fd);
    }
    // arms: scimitar cocked back over the right shoulder, shield pushed forward on the left
    let r_hand = v(-4.3, 0.2, z_at(14.0));
    let s_axis = v(-0.25, 0.55, 0.8).unit();
    let r_out = v(-1.0, 0.15, 0.1).perp(s_axis);
    let rh = cfg.r_haft(0.42);
    let (r_el, _) = two_bone(sh[-1.0], r_hand + r_out * (rh + 0.7) - s_axis * 0.2, 2.9, 2.6, v(-0.6, 0.5, -0.8));
    let r_wr = r_hand + r_out * (rh + 0.55) - s_axis * 0.15;
    let l_wr = v(2.35, -3.7, z_at(10.0));
    let (l_el, _) = two_bone(sh[1.0], l_wr, 2.9, 2.75, v(0.8, 0.3, -0.6));
    let arms = Pair([[sh[-1.0], r_el, r_wr], [sh[1.0], l_el, l_wr]]);
    for [a, b, c] in arms.0 {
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
    hi[2] = hi[2].max(z_at(25.0));
    let mut f = Field::new(lo, hi, h);
    f.apply_ops(&ops);
    f.apply_ops(&det);
    outfit::goblin_skin(cfg, &mut f, seed, &[], (head_c, head_r));
    skirmisher::head_wrinkles(cfg, &mut f, head_c, head_r); // before the ears, so no wart or crease lands on an ear
    f.apply_ops(&ears);
    f.apply_ops(&feet);
    // ribs under taut skin, costal arch, sternal furrow, clavicles, vertebra knobs, navel
    let rc = ll.p(v(0.0, -0.05, 2.95));
    for (j, z) in [3.75, 3.3, 2.85, 2.42, 2.02].into_iter().enumerate() {
        for sx in [-1.0, 1.0] {
            let a_end = 28.0 + 7.0 * j as f64;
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
                // soft rib lines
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
            // costal arch: lower border of the ribs rising to the sternum
            let rays = [[0.05, -0.35], [0.3, -0.55], [0.6, -0.72], [0.95, -0.8]]
                .into_iter()
                .map(|[x, zz]| (rc, rl * v(sx * x, -1.0, zz).unit()))
                .collect::<Vec<_>>();
            let line = biped::rays_points(&f, &rays, 0.0, 4.0).into_iter().map(|(p, nn)| p + nn * 0.02).collect::<Vec<_>>();
            biped::tube_even(&mut f, &line, 0.07, 0.06, true);
        }
        let rays = [-0.3, 0.05, 0.4, 0.75].into_iter().map(|zz| (rc, rl * v(0.0, -1.0, zz).unit())).collect::<Vec<_>>();
        // sternal furrow
        let line = biped::rays_points(&f, &rays, 0.0, 4.0).into_iter().map(|(p, nn)| p + nn * 0.03).collect::<Vec<_>>();
        biped::tube_even(&mut f, &line, 0.1, 0.08, true);
        if let Some(p) = f.surface_point(ll.p(v(0.0, -0.3, 1.25)), rl * v(0.0, -1.0, -0.1), 4.0) {
            f.sub(Sphere(p, 0.15), 0.06); // navel
        }
    }
    for sx in [-1.0, 1.0] {
        // clavicles, with the hollow above them
        let rays = linspace(0.3, 1.95, 6)
            .map(|x| (ll.p(v(sx * x, -0.2, 4.15)), rl * v(sx * 0.1, -1.0, 0.75).unit()))
            .collect::<Vec<_>>();
        let pts = biped::rays_points(&f, &rays, 0.0, 3.0).into_iter().map(|(p, nn)| p - nn * 0.05).collect::<Vec<_>>();
        if pts.len() > 2 {
            biped::tube(&mut f, &pts, &[0.17, 0.15, 0.14, 0.14, 0.15, 0.17][..pts.len()], 0.08, false);
        }
        if !cfg.fdm {
            if let Some(q) = f.surface_point(ll.p(v(sx * 0.95, 0.1, 4.45)), rl * v(0.0, -0.6, 1.0).unit(), 3.0) {
                f.sub(Sphere(q, 0.2), 0.12);
            }
        }
    }
    for z in linspace(1.3, 4.6, 8) {
        // vertebra knobs along the hunched back
        if let Some(q) = f.surface_point(ll.p(v(0.0, 0.4, z)), rl * v(0.0, 1.0, 0.15), 3.0) {
            f.add(Sphere(q - rl * v(0.0, 0.12, 0.0), 0.2), 0.08);
        }
    }
    // forearm tendons and veins
    for sx in [-1.0, 1.0] {
        let [_, ee, ww] = arms[sx];
        let fa = ww - ee;
        let (u, vv, _) = frame(fa, UP);
        for (_, ang) in [20.0_f64, 75.0, 200.0, 250.0].into_iter().enumerate() {
            let aaa = ang.to_radians();
            let d = u * aaa.cos() + vv * aaa.sin();
            let rays = [0.4, 0.6, 0.8, 0.97].into_iter().map(|t| (ee + (ww - ee) * t, d)).collect::<Vec<_>>();
            let pts = biped::rays_points(&f, &rays, 0.0, 2.0).into_iter().map(|(p, nn)| p - nn * 0.05).collect::<Vec<_>>();
            if pts.len() > 2 {
                biped::tube(&mut f, &pts, &[0.08, 0.1, 0.1, 0.09][..pts.len()], 0.06, false);
            }
        }
    }
    // hide half-vest over the left shoulder and chest, a ragged hem of uneven tongues
    let gr = cfg.pick(0.36, 0.45);
    let mut sops = shells[1..].iter().map(|&(c, r, m, k)| add(Ellipsoid(c, r + V3::splat(gr), m), k)).collect::<Vec<_>>();
    sops.push(add(Sphere(sh[1.0], 0.55 + gr + 0.1), 0.5));
    for sx in [-1.0, 1.0] {
        // the pectorals and obliques under the hide as well, so none pokes through
        sops.push(add(ll.ell(v(sx * 0.82, -1.08, 3.72), v(0.88 + gr, 0.36 + gr, 0.58 + gr), M3::ID), 0.35));
        sops.push(add(ll.ell(v(sx * 1.55, -0.25, 1.4), v(0.45 + gr, 0.9 + gr, 0.85 + gr), M3::ID), 0.5));
    }
    sops.push(add(ll.cone(v(0.3, 0.5, 4.7), v(2.0, 0.3, 4.35), 0.55 + gr, 0.36 + gr), 0.45));
    let vest_cut = |p: V3, d: f64| {
        let V3([lx, ly, lz]) = rl.inv(p - pelvis);
        // diagonal edge from the right side of the neck down to the left hip (in front) and to the right
        // shoulder blade (behind): keep the left / upper side
        let wf = ((0.9 - ly) / 1.2).clamp(0.0, 1.0); // 1 in front, 0 behind, blended over the flank
        let s = wf * ((lx - 0.15) * 0.72 + (lz - 4.5) * 0.69) + (1.0 - wf) * ((lx + 0.9) * 0.6 + (lz - 4.6) * 0.8);
        let rag = (lz * 4.0 + lx * 2.0).sin() * 0.15 + (lz * 9.0 + 1.0).sin() * 0.06;
        // ragged hem
        let e = (s + 0.2 + rag).min(4.95 - lz).min(lz - 1.65 - 0.25 * (lx.atan2(-ly) * 4.0).sin() - (lx * 5.0).sin() * 0.08);
        // inside the edges (e > 0); the hide thins toward its cut edges, so no free-standing lip is left
        d.max(-e) + (1.0 - e / 0.5).clamp(0.0, 1.0) * (gr * 0.65)
    };
    let dv = Layer::over(&mut f, &sops, vest_cut);
    outfit::texture(&mut f, |f, p| dv.on(f, p), 0.03, 0.55, seed + 3, v(1.0, 1.0, 1.4), 0.2);
    if !cfg.fdm {
        // stitched seam down the vest and a stitched patch
        let rays = linspace(1.9, 4.2, 9).map(|z| (ll.p(v(1.25, -0.2, z)), rl * v(0.35, -1.0, 0.0).unit())).collect::<Vec<_>>();
        let seam = biped::rays_points(&f, &rays, 0.0, 4.0);
        biped::tube_even(&mut f, &seam.iter().copied().map(|(p, nn)| p + nn * 0.03).collect::<Vec<_>>(), 0.05, 0.02, true);
        for ((p, nn), (q, _)) in seam.windows(2).map(|w| (w[0], w[1])) {
            let m = (p + q) / 2.0 + nn * 0.05;
            let x = nn.cross(q - p).unit() * 0.2;
            f.sub(Cone(m - x, m + x, 0.045, 0.045), 0.015);
        }
        if let Some(pp) = f.surface_point(ll.p(v(1.2, 0.2, 2.6)), rl * v(0.9, 0.4, 0.1).unit(), 4.0) {
            let nn = f.normal(pp);
            let uu = nn.cross(rl * v(0.0, 0.0, 1.0)).unit();
            let vvv = nn.cross(uu);
            f.add(Cuboid(pp - nn * 0.1, v(0.6, 0.5, 0.2), 0.08, M3([uu, vvv, nn])), 0.05);
            for a in arange(0.0, 360.0, 30.0).map(f64::to_radians).collect::<Vec<_>>() {
                let q = pp + uu * 0.52 * a.cos() + vvv * 0.43 * a.sin() + nn * 0.1;
                f.sub(Sphere(q, 0.06), 0.015);
            }
        }
    }
    // iron pauldron on the left shoulder over the hide
    let out = (sh[1.0] - ll.p(v(0.0, 0.1, 3.6)) + v(0.0, 0.0, 0.9)).unit();
    outfit::pauldron(cfg, &mut f, sh[1.0] + out * 0.02, out, UP, 1.3, 1);
    // hide breech-wrap round the hips with a ragged hem over the tops of the thighs
    let bops = vec![
        add(Ellipsoid(shells[0].0, shells[0].1 + V3::splat(gr), shells[0].2), 0.0),
        add(Ellipsoid(shells[1].0, shells[1].1 + V3::splat(gr), shells[1].2), 0.6),
    ];
    let breech_cut = |p: V3, d: f64| {
        let V3([lx, ly, lz]) = rl.inv(p - pelvis);
        let ang = lx.atan2(-ly);
        let hem = -0.8 + 0.2 * (ang * 5.0 + 0.5).sin() + 0.08 * (ang * 9.0).sin();
        let e = (1.05 - lz).min(lz - hem);
        d.max(-e) + (1.0 - e / 0.5).clamp(0.0, 1.0) * (gr * 0.65)
    };
    let db = Layer::over(&mut f, &bops, breech_cut);
    outfit::texture(&mut f, |f, p| db.on(f, p), 0.03, 0.55, seed + 5, v(1.0, 1.0, 1.4), 0.2);
    // belt with a buckle, a flapped pouch and a tied sack; a hide flap hanging behind
    let belt = biped::rays_points(
        &f,
        &arange(0.0, 360.0, 12.0)
            .map(f64::to_radians)
            .map(|a| (ll.p(v(0.0, 0.1, 0.95)), rl * v(a.cos(), a.sin(), 0.0)))
            .collect::<Vec<_>>(),
        0.0,
        5.0,
    );
    biped::strap(cfg, &mut f, &belt, 0.65, 0.28, 0.08, true, 0, 0.28);
    let th = cfg.pick(0.85, 1.1);
    let pb = ll.p(v(0.0, 1.6, 0.75));
    f.add(
        skirmisher::flap(
            pb[0] + 0.4,
            (0.75, 0.95),
            (pb[1] + 0.15, pb[1] + 0.95),
            (pb[2] + 0.1, pb[2] - 3.0),
            th,
            seed + 41,
            (1.2, 0.32, 1.7),
        ),
        0.1,
    );
    if let Some(bk) = f.surface_point(ll.p(v(0.0, 0.1, 0.95)), rl * v(0.0, -1.0, 0.0), 5.0) {
        let nb = rl * v(0.0, -1.0, 0.0);
        let b_m = basis(nb, rl * v(0.0, 0.0, 1.0));
        f.add(Cuboid(bk + nb * 0.05, v(0.45, 0.42, 0.3), 0.1, b_m), 0.04); // buckle frame
        f.sub(Cuboid(bk + nb * 0.48, v(0.24, 0.22, 0.15), 0.05, b_m), 0.02);
        // tongue
        f.add(
            Cone(
                bk + nb * 0.25 + rl * v(0.0, 0.0, 0.3),
                bk + nb * 0.25 - rl * v(0.0, 0.0, 0.3),
                cfg.r_feature(0.09),
                cfg.r_feature(0.09),
            ),
            0.03,
        );
    }
    for (a, kind) in [(-140.0_f64, "pouch"), (35.0, "sack")] {
        let dirv = rl * v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        let Some(p) = f.surface_point(ll.p(v(0.0, 0.1, 0.95)), dirv, 5.0) else { continue };
        let dn = v(0.0, 0.0, -1.0);
        let mp = basis(dirv, dn); // columns: across, down, out
        if kind == "pouch" {
            let c0 = p + dirv * 0.22 + dn * 0.5;
            f.add(Cuboid(c0, v(0.55, 0.6, 0.38), 0.25, mp), 0.15); // pouch body
            f.add(Cuboid(p + dirv * 0.15 + dn * 0.05, v(0.3, 0.35, 0.3), 0.1, mp), 0.1); // belt loop
            f.add(Cuboid(c0 - dn * 0.28 + dirv * 0.2, v(0.58, 0.36, cfg.pick(0.24, 0.3)), 0.12, mp), 0.1); // flap
            f.add(Sphere(c0 + dirv * 0.46 - dn * 0.05, cfg.r_feature(0.13)), 0.03); // toggle
            if !cfg.fdm {
                for x in linspace(-0.45, 0.45, 6) {
                    f.sub(Sphere(c0 + mp.0[0] * x + mp.0[1] * 0.45 + dirv * 0.36, 0.05), 0.01); // stitching
                }
            }
        } else {
            let c0 = p + dirv * 0.3 + dn * 0.85;
            f.add(Ellipsoid(c0, v(0.42, 0.5, 0.32), mp), 0.1); // sack, hanging flat against the hip
            f.add(Cone(c0 - dn * 0.45, p + dirv * 0.25, 0.22, 0.2), 0.08); // gathered neck
            f.add(Sphere(c0 - dn * 0.5, cfg.r_feature(0.24)), 0.04); // tie
        }
    }
    // cloth wraps: spiralling round the ankles and lower shins, and round the sword forearm
    for sx in [-1.0, 1.0] {
        let [_, kk, aa] = legs[sx];
        skirmisher::wrap_spiral(
            cfg,
            &mut f,
            aa + (kk - aa) * -0.02,
            aa + (kk - aa) * 0.42,
            2.6,
            0.42,
            (sx > 0.0).then_some(v(sx * 0.2, -0.25, -0.4)),
        );
    }
    let [_, ee, ww] = arms[-1.0];
    skirmisher::wrap_spiral(cfg, &mut f, ee + (ww - ee) * 0.45, ee + (ww - ee) * 0.92, 2.2, 0.4, None);
    // scimitar in the right hand
    f.apply_each(&skirmisher::grip_hand_ops(cfg, r_hand, s_axis, r_out, rh, 1.0, 250.0));
    let edge = v(0.1, -0.8, 0.6).perp(s_axis);
    skirmisher::scimitar(cfg, &mut f, r_hand, s_axis, edge);
    // shield on the left forearm, the fist on its grip
    let (el, wr) = (arms[1.0][1], arms[1.0][2]);
    let fa = (wr - el).unit();
    let (mut fb, fd) = pose::fist(cfg, wr + fa * 0.42, v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0), 0.72);
    fb.extend(fd);
    f.apply_ops(&fb);
    let nrm = v(0.3, -0.95, 0.1).unit();
    let sc = el + (wr - el) * 0.55 + nrm * 1.05;
    for tt in [0.3, 0.8] {
        // arm straps to the shield
        let a = el + (wr - el) * tt;
        f.add(Cone(a, a + nrm * 0.75, 0.4, 0.4), 0.1);
    }
    outfit::battered_shield(cfg, &mut f, sc, nrm, v(0.1, 0.0, 1.0), seed + 9, 2.9, cfg.pick(0.95, 1.1), false);
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let head_top = skirmisher::head_top(head_c, head_r) - hh;
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&m_body), &[("head_top", head_top)])
}

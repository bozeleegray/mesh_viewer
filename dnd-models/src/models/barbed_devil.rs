//! Barbed Devil, Medium, 25 mm base: a wiry fiend bristling with hooked thorns, stalking forward with a
//! ball of hellfire flaring off its raised right palm and its left claw raking low.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::limbs::FlatCone;
use crate::kits::parts::Slab;
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, claws, fiend, pose};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 6606;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.085, 0.092)); // coarser on FDM, whose 1 mm floor hides nothing finer
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 0.95,
        pelvis: v(0.0, 1.6, zz(11.2)),
        pelvis_rot: v(14.0, 0.0, 6.0),
        chest_rot: v(24.0, 0.0, 10.0),
        head_rot: v(-30.0, 0.0, -10.0),
        span_mul: 0.95,
        head_scale: 1.02,
        ankle: Sides(v(-2.6, 4.6, zz(2.0)), v(2.6, -2.6, zz(2.0))),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        knee_pole: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        hand: Sides(v(-6.6, -3.0, zz(22.0)), v(5.0, -8.0, zz(9.0))),
        elbow_pole: Sides(v(-1.0, 0.4, -0.6), v(0.8, 0.3, 0.0)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let mut ops = pose::torso(&jt, -0.6, 0.92);
    let mut det = Vec::new();
    let rc0 = jt.rc;
    let pc = |q: V3| jt.chest + rc0 * (q * s);
    for sx in [-1.0, 1.0] {
        // wiry musculature: pectorals, abdominal blocks, serratus
        ops.push(add(Ellipsoid(pc(v(sx * 1.4, -1.35, 0.75)), v(1.3, 0.62, 0.9) * s, rc0), 0.35));
        for rr in 0..3 {
            ops.push(add(Ellipsoid(pc(v(sx * 0.52, -1.55, -1.0 - 0.78 * rr as f64)), v(0.46, 0.3, 0.36) * s, rc0), 0.18));
        }
    }
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.88, true));
        ops.extend(pose::leg(&jt, sx, 0.88));
        let (an, tf) = (jt.ankle[sx], jt.toe[sx]);
        let g = zz(0.0);
        let heel = an + v(0.0, 0.0, -0.6);
        let ball = v(an[0], an[1], g + 0.55) + tf * 2.2;
        ops.push(add(Cone(heel, ball, 0.7, 0.6), 0.3));
        ops.push(add(Sphere(heel - tf * 0.3, 0.6), 0.2));
        for a in [-1.0, 0.0, 1.0] {
            let d = (tf + tf.cross(v(0.0, 0.0, 1.0)) * a * 0.35).unit();
            // toe claws
            ops.push(add(Cone(ball, ball + d * 1.0, 0.36, 0.3), 0.12));
            ops.push(add(Cone(ball + d * 1.0, ball + d * 1.7 + v(0.0, 0.0, -0.45), 0.28, cfg.r_feature(0.27)), 0.05));
        }
    }
    let (hb, hd) = pose::head(cfg, &jt, false, false, 0.88, false);
    let pp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    let mut hops = Vec::new();
    for sx in [-1.0, 1.0] {
        let wr = jt.wrist[sx];
        let palm = if sx == -1.0 { v(0.0, -0.3, 1.0) } else { v(0.0, -0.2, -1.0) };
        claws::hand(cfg, &mut hops, wr, (jt.hand[sx] - jt.elbow[sx]).unit(), palm, 1.05, 24.0, 34.0, 0.85, 18.0);
    }
    // the tail: whipping out behind, ending in an arrow-headed hooked barb
    let tc = vec![jt.pelvis + jt.rp * v(0.0, 2.0, -0.8), v(-1.0, 9.0, zz(5.0)), v(6.0, 10.5, zz(2.0)), v(8.6, 4.0, zz(5.5))];
    let tpts = linspace(0.0, 1.0, 30).map(|t| fiend::cubic(&tc, t)).collect::<Vec<_>>();
    for i in 0..29 {
        let (r0, r1) = (0.75 - 0.42 * i as f64 / 29.0, 0.75 - 0.42 * (i as f64 + 1.0) / 29.0);
        ops.push(add(
            Cone(tpts[i], tpts[i + 1], r0.max(cfg.r_feature(0.34)), r1.max(cfg.r_feature(0.34))),
            if i > 0 { 0.15 } else { 0.5 },
        ));
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(27.0)), h);
    f.apply_ops(&ops);
    f.apply_each(&det);
    f.apply_each(&hops);
    let hs = jt.hs;
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * hs, jt.rh);
    // the devil's face: long chin, heavy brow, hooked nose, needle-tooth grin, horns, spine crest
    f.add(ee(v(0.0, -1.75, -2.25), v(0.55, 0.55, 0.6)), 0.3); // long pointed chin
    f.add(ee(v(0.0, -1.95, 0.5), v(1.35, 0.42, 0.35)), 0.3); // heavy brow
    f.add(Cone(pp(v(0.0, -2.3, 0.2)), pp(v(0.0, -2.75, -0.85)), cfg.r_feature(0.3), cfg.r_feature(0.2)), 0.15); // hooked nose
    f.sub(ee(v(0.0, -2.15, -1.45), v(1.05, 0.38, 0.3)), 0.08); // a wide grin, the corners pulled up
    for sx in [-1.0, 1.0] {
        f.sub(Cone(pp(v(sx * 0.9, -2.0, -1.4)), pp(v(sx * 1.15, -1.8, -1.1)), 0.09 * hs * 1.5, 0.09 * hs * 1.5), 0.04);
    }
    for j in 0..11 {
        // needle teeth, long and sharp, upper and lower
        let x = -0.85 + 0.17 * j as f64;
        f.add(Cone(pp(v(x, -2.12, -1.2)), pp(v(x * 0.97, -2.2, -1.66)), cfg.r_feature(0.15), cfg.tip(0.07)), 0.02);
        if 0 < j && j < 10 {
            f.add(Cone(pp(v(x * 0.95, -2.08, -1.72)), pp(v(x * 0.93, -2.16, -1.32)), cfg.r_feature(0.14), cfg.tip(0.07)), 0.02);
        }
    }
    for sx in [-1.0, 1.0] {
        // slanted eyes, the outer corners swept up, under a sharp brow
        let sl = jt.rh * rot(0.0, -sx * 28.0, 0.0);
        let ec = pp(v(sx * 0.55, -2.0, 0.15));
        f.sub(Ellipsoid(ec + jt.rh * v(0.0, -0.1, 0.0) * hs, v(0.42, 0.22, 0.16) * hs, sl), 0.05);
        f.add(Ellipsoid(ec, v(0.32, 0.2, 0.13) * hs, sl), 0.02);
        f.add(Ellipsoid(pp(v(sx * 0.6, -2.1, 0.42)), v(0.55, 0.22, 0.14) * hs, sl), 0.12); // the brow over it
    }
    for sx in [-1.0, 1.0] {
        // swept-back horns
        f.apply_ops(&bones::bezier_tube(
            pp(v(sx * 0.9, -0.8, 1.6)),
            pp(v(sx * 1.9, 0.5, 2.6)),
            pp(v(sx * 2.0, 2.6, 2.5)),
            cfg.r_feature(0.5),
            cfg.r_feature(0.28),
            9,
            0.15,
        ));
        // pointed ears
        f.add(Cone(pp(v(sx * 1.85, 0.1, -0.2)), pp(v(sx * 2.9, 0.9, 0.5)), cfg.r_feature(0.36), cfg.r_feature(0.27)), 0.15);
    }
    for j in 0..5 {
        let q = pp(v(0.0, -0.4 + 0.75 * j as f64, 2.15 - 0.2 * j as f64 * j as f64 * 0.2));
        // crest spines
        f.add(Cone(q, q + jt.rh * v(0.0, 0.6, 0.9) * (1.0 - 0.1 * j as f64), cfg.r_feature(0.36), cfg.r_feature(0.27)), 0.1);
    }
    // barbs
    let tb = cfg.pick(0.66, 1.0);
    let thorn = |f: &mut Field, p0: V3, d: V3, back: V3, ln: f64, w: f64| {
        let side = if d.cross(back).len() > 0.001 { d.cross(back).unit() } else { v(1.0, 0.0, 0.0) };
        let mut pts = vec![p0];
        for bend in [0.05, 0.4, 1.1] {
            pts.push(pts[pts.len() - 1] + (d + back * bend).unit() * ln / 3.0);
        }
        let lo = cfg.pick(0.0, 0.52); // on FDM every section stays at the 1 mm floor
        let ws = vec![w.max(lo + 0.15), (w * 0.55).max(0.34).max(lo), (w * 0.4).max(0.3).max(lo), cfg.pick(0.26, 0.52)];
        for kk in 0..3 {
            f.add(
                FlatCone::new(pts[kk], pts[kk + 1], ws[kk], ws[kk + 1], tb, side.cross(pts[kk + 1] - pts[kk])).rounded(0.12),
                if kk > 0 { 0.06 } else { 0.15 },
            );
        }
    };
    let barb = |f: &mut Field, origin: V3, d: V3, ln: f64, r: f64| {
        let Some(tp) = f.surface_point(origin, d, 5.0) else {
            return;
        };
        let back = (v(0.0, 0.6, 0.6) - d * d.dot(v(0.0, 0.6, 0.6))).unit();
        thorn(f, tp - d * 0.2, d, back, ln * 1.8, (r * 1.5).max(0.6));
    };
    let rc = jt.rc;
    for j in 0..8 {
        // down the spine
        let q = jt.chest + rc * (v(0.0, 0.5, 2.6 - 0.9 * j as f64) * s);
        barb(&mut f, q, (rc * v(0.0, 1.0, 0.2)).unit(), 1.1 - 0.06 * j as f64, 0.42);
    }
    for sx in [-1.0, 1.0] {
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        let out = ((wr - el).cross(v(0.0, 0.0, 1.0)) * -sx).unit();
        for t in [0.25, 0.5, 0.75] {
            barb(&mut f, el + (wr - el) * t, out, 0.8, 0.36);
        }
        barb(&mut f, jt.sh[sx], v(sx * 1.0, 0.2, 0.8).unit(), 1.0, 0.45);
        barb(&mut f, el, (el - jt.sh[sx] + (el - wr) * 0.5).unit(), 0.9, 0.36);
        let (kn, an) = (jt.knee[sx], jt.ankle[sx]);
        for t in [0.3, 0.6] {
            barb(&mut f, kn + (an - kn) * t, v(0.0, -1.0, 0.1), 0.75, 0.36);
        }
        barb(&mut f, kn, v(0.0, -1.0, 0.3), 0.9, 0.42);
        for t in [0.3, 0.6] {
            let hp = jt.hip[sx];
            barb(&mut f, hp + (kn - hp) * t, v(sx * 1.0, 0.3, 0.2).unit(), 0.7, 0.36);
        }
    }
    for _ in 0..10 {
        // scatter over the back
        let q = jt.chest + rc * (v(rng.uniform(-2.2, 2.2), 0.3, rng.uniform(-2.0, 1.8)) * s);
        barb(&mut f, q, (rc * v(rng.uniform(-0.6, 0.6), 1.0, rng.uniform(0.0, 0.4))).unit(), 0.6, 0.3);
    }
    for (n, i) in (3..27).step_by(2).enumerate() {
        // thorns down the tail, alternating side, top, side, raked back
        let tg = (tpts[i + 1] - tpts[i - 1]).unit();
        let sd = tg.cross(v(0.0, 0.0, 1.0)).unit();
        let up = sd.cross(tg).unit();
        let d = [sd, up, -sd][n % 3];
        let q = tpts[i] + d * (0.72 - 0.4 * i as f64 / 29.0) * 0.8;
        thorn(&mut f, q, d, -tg, 1.2 - 0.015 * i as f64, 0.62);
    }
    let end = tpts[tpts.len() - 1];
    let td = (tpts[tpts.len() - 1] - tpts[tpts.len() - 3]).unit();
    let sd = td.cross(v(0.0, 0.0, 1.0)).unit();
    let aaa = |aa: f64, b: f64| end + td * aa + sd * b;
    // barbed back corners
    let head = vec![[0.0, 0.35], [0.6, 1.25], [0.2, 1.35], [2.3, 0.0], [0.2, -1.35], [0.6, -1.25], [0.0, -0.35]];
    let cen = aaa(0.7, 0.0);
    for ([a0, b0], [a1, b1]) in head.iter().copied().zip([&head[1..], &head[..1]].concat().iter().copied()) {
        f.add(Slab([cen, aaa(a0, b0), aaa(a1, b1)], cfg.pick(0.65, 1.0)), 0.02);
    }
    f.add(Cone(aaa(-0.2, 0.0), aaa(1.7, 0.0), cfg.r_feature(0.36), cfg.r_feature(0.3)), 0.06); // its mid-rib
    if !cfg.fdm {
        // ribs showing down the flanks, tendons standing on the forearms
        for sx in [-1.0, 1.0] {
            for rr in 0..4 {
                let z = 0.6 - 0.65 * rr as f64;
                let g0 = f.surface_point(pc(v(0.0, 0.0, z)), rc * v(sx * 0.9, -0.5, -0.1).unit(), 6.0);
                let g1 = f.surface_point(pc(v(0.0, 0.0, z - 0.35)), rc * v(sx * 1.0, 0.25, -0.15).unit(), 6.0);
                if let (Some(g0), Some(g1)) = (g0, g1) {
                    f.sub(Cone(g0, g1, 0.12, 0.12), 0.08);
                }
            }
            let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
            for o in [-0.3, 0.3] {
                let mut pts = Vec::new();
                for t in linspace(0.3, 0.95, 5) {
                    let q = el + (wr - el) * t;
                    let dd = ((wr - el).cross(v(0.0, 0.0, 1.0)) * o + v(0.0, 0.0, 1.0)).unit();
                    if let Some(tp) = f.surface_point(q, dd, 3.0) {
                        pts.push(tp);
                    }
                }
                for (aa, b) in pts.windows(2).map(|w| (w[0], w[1])) {
                    f.add(Cone(aa, b, 0.12, 0.12), 0.04);
                }
            }
        }
    }
    // hellfire flaring off the raised right palm
    let mut fops = Vec::new();
    let hc = jt.hand[-1.0] + v(0.0, -0.2, 1.4);
    let nfb = Noise3::new(0.7, seed + 5);
    f.add(Displace(Sphere(hc, 1.35), move |p: V3| 0.3 * nfb.at(p), 0.3), 0.35); // a roiling ball of hellfire
    let nfl = if !cfg.fdm { 8 } else { 5 }; // (fewer, fatter tongues on FDM)
    for j in 0..nfl {
        let a = 2.0 * PI * j as f64 / nfl as f64;
        fiend::lick(
            cfg,
            &mut fops,
            hc + v(0.9 * a.cos(), 0.9 * a.sin(), 0.5),
            v(0.35 * a.cos(), 0.35 * a.sin(), 1.0),
            rng.uniform(2.4, 3.8) * cfg.pick(1.0, 0.8),
            cfg.pick(cfg.r_feature(0.75), 1.0),
            &mut rng,
            v(-a.sin(), a.cos(), 1.0),
            j % 2 == 0 && !cfg.fdm,
            8,
        );
    }
    f.apply_ops(&fops);
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let tp = f.surface_point(jt.head, v(0.0, 0.0, 1.0), 5.0);
    let head_top = tp.map(|tp| tp[2] - hh).ok_or("no surface at the head")?;
    let m_fig = f.to_solid()?;
    // hellstone: brimstone lumps, a jet of flame from a crack
    let mut gops = Vec::new();
    for (c, r) in [([-7.6, -5.0], 0.9), ([8.4, -4.4], 0.7), ([-8.6, 3.4], 0.8), ([-3.6, -9.2], 0.6), ([3.0, -10.0], 0.55)] {
        gops.push(add(Ellipsoid(v(c[0], c[1], zz(0.1)), v(r * 1.3, r, r * 0.8), M3::ID), 0.2));
    }
    for j in 0..5 {
        // glowing fissures: branching cracks with molten beads welling in them
        let mut a = 2.0 * PI * j as f64 / 5.0 + 0.9;
        let mut pts = vec![v(2.6 * a.cos(), 2.6 * a.sin(), zz(0.05))];
        for _ in 0..5 {
            a += rng.uniform(-0.45, 0.45);
            pts.push(pts[pts.len() - 1] + v(a.cos(), a.sin(), 0.0) * rng.uniform(1.2, 1.8));
        }
        for (q0, q1) in pts.windows(2).map(|w| (w[0], w[1])) {
            if q1[0].hypot(q1[1]) < r_top - 1.0 {
                gops.push(add(Cone(q0 - v(0.0, 0.0, 0.1), q1 - v(0.0, 0.0, 0.1), 0.42, 0.36), 0.2));
                gops.push(sub(Cone(q0 + v(0.0, 0.0, 0.3), q1 + v(0.0, 0.0, 0.3), 0.25, 0.2), 0.05));
                gops.push(add(Cone(q0, q1, cfg.r_feature(0.3) * 0.6, cfg.r_feature(0.3) * 0.55), 0.03));
            }
        }
    }
    let jet = v(-6.0, 7.4, zz(0.0));
    gops.push(sub(Cone(jet - v(2.5, 0.8, 0.0), jet + v(2.5, 0.8, 0.0), 0.35, 0.35), 0.05));
    let mut fl = Vec::new();
    let njt = if !cfg.fdm { 7 } else { 5 };
    for j in 0..njt {
        // a larger jet of flame roaring from the crack
        let a = 2.0 * PI * j as f64 / njt as f64;
        fiend::lick(
            cfg,
            &mut fl,
            jet + v(0.6 * a.cos(), 0.6 * a.sin(), -0.2),
            v(0.18 * a.cos(), 0.18 * a.sin(), 1.0),
            rng.uniform(3.6, 5.6) * cfg.pick(1.0, 0.8),
            cfg.pick(cfg.r_feature(0.8), 1.0),
            &mut rng,
            v(-a.sin(), a.cos(), 1.0),
            j % 2 == 0 && !cfg.fdm,
            8,
        );
    }
    gops.extend(fl);
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}

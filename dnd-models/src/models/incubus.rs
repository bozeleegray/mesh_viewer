//! Incubus, Medium, 25 mm base: a fiendish tempter in the guise of a handsome noble, strolling across a
//! ballroom floor in a high-collared frock coat, one clawed hand extending a goblet in invitation and the
//! other resting on a slender cane, swept-back horns in his slicked hair, leathery bat wings half-open
//! behind him and a barbed tail coiled round the cane.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, UP, V3, linspace, v};
use crate::kits::parts::{Panel, membrane, polyline};
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, claws, fiend, pose};
use crate::mesh::largest;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Ring, Sphere, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1066;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.094, 0.098));
    let at_z = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 0.96,
        pelvis: v(0.0, 0.6, at_z(14.6)),
        pelvis_rot: v(-2.0, 0.0, 10.0),
        chest_rot: v(-6.0, 0.0, 14.0),
        head_rot: v(6.0, 0.0, -22.0),
        span_mul: 0.9,
        head_scale: 1.0,
        ankle: Sides(v(-1.6, -3.0, at_z(1.6)), v(1.8, 3.2, at_z(1.6))),
        toe: Sides(v(-0.15, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        hand: Sides(v(-3.4, -7.2, at_z(17.2)), v(4.4, -2.4, at_z(10.8))),
        elbow_pole: Sides(v(-1.0, 0.2, -0.6), v(0.9, 0.5, -0.4)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let (rcc, rp) = (jt.rc, jt.rp);
    let pc = |q: V3| jt.chest + rcc * (q * s);
    let pp = |q: V3| jt.pelvis + rp * (q * s);
    let mut ops = pose::torso(&jt, -0.5, 0.95);
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.08, false));
        ops.extend(pose::leg(&jt, sx, 0.98));
        let (bb, bd) = pose::boot_ops(&jt, sx, true, 0.55, hh);
        ops.extend(bb);
        det.extend(bd);
    }
    let (hb, hd) = pose::head(cfg, &jt, false, true, 0.95, false);
    let ppp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    let mut hops = Vec::new();
    claws::hand(
        cfg,
        &mut hops,
        jt.wrist[-1.0],
        (jt.hand[-1.0] - jt.elbow[-1.0]).unit(),
        v(0.0, 0.0, 1.0),
        0.95,
        14.0,
        40.0,
        0.7,
        18.0,
    );
    claws::hand(
        cfg,
        &mut hops,
        jt.wrist[1.0],
        (jt.hand[1.0] - jt.elbow[1.0]).unit(),
        v(0.0, 0.0, -1.0),
        0.95,
        10.0,
        60.0,
        0.7,
        18.0,
    );
    // goblet in the offered hand, cane under the other
    let gc = jt.hand[-1.0] + v(0.0, -0.2, 0.9);
    let zv = v(0.0, 0.0, 1.0);
    // spreading foot slender stem knop rounded bowl
    ops.push(add(Ellipsoid(gc - zv * 0.85, v(0.75, 0.75, cfg.pick(0.3, 0.5)), M3::ID), 0.05));
    ops.push(add(Cone(gc - zv * 0.7, gc + zv * 0.5, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.1));
    ops.push(add(Sphere(gc - zv * 0.1, 0.42), 0.08));
    ops.push(add(Ellipsoid(gc + zv * 1.25, v(0.95, 0.95, 0.85), M3::ID), 0.15));
    let ck = jt.hand[1.0] + v(0.0, 0.0, 0.6);
    let cfoot = v(ck[0] + 0.8, ck[1] - 0.6, at_z(0.1));
    let cax = (ck - cfoot).unit();
    // knob its finial collar under the knob ferrule
    ops.push(add(Ellipsoid(ck + cax * 0.25, v(0.72, 0.72, 0.62), M3::ID), 0.1));
    ops.push(add(Cone(ck + cax * 0.75, ck + cax * 1.15, 0.38, cfg.r_feature(0.28)), 0.06));
    ops.push(add(Ring(ck - cax * 0.35, cax.unit(), 0.42, 0.2), 0.05));
    ops.push(add(Cone(ck, cfoot, cfg.r_haft(0.36), cfg.r_haft(0.36)), 0.05));
    ops.push(add(Cone(cfoot, cfoot + cax * 0.9, cfg.r_haft(0.36) + 0.1, cfg.r_haft(0.36) + 0.1), 0.05));
    // tail curling from under the coat
    // the tail sweeps out from under the coat tails and coils one and a half times round the cane
    let (h0, h1) = (at_z(7.5), at_z(2.6));
    let cr = cax.cross(v(0.0, 0.0, 1.0)).unit();
    let cu = cax.cross(cr);
    let mut helix = Vec::new();
    for t in linspace(0.0, 1.0, 22) {
        let zz = h0 + (h1 - h0) * t;
        let a = 2.0 * PI * 1.5 * t;
        helix.push(cfoot + cax * ((zz - cfoot[2]) / cax[2]) + (cr * a.cos() + cu * a.sin()) * 0.95);
    }
    let tc = vec![pp(v(0.0, 1.6, -0.6)), pp(v(0.0, 1.6, -0.6)) + v(0.6, 3.2, -3.0), helix[0] + v(0.4, 2.6, 1.6), helix[0]];
    let tpts = [linspace(0.0, 1.0, 16).map(|t| fiend::cubic(&tc, t)).collect::<Vec<_>>(), helix[1..].to_vec()].concat();
    fiend::tube(&mut ops, &tpts, 0.65, 0.4, 0.15, cfg.r_feature(0.36));
    let (end, td) = (tpts[tpts.len() - 1], (tpts[tpts.len() - 1] - tpts[tpts.len() - 3]).unit());
    let sd = td.cross(v(0.0, 0.0, 1.0)).unit();
    ops.push(add(Cone(end, end + td * 1.2, 0.6, cfg.r_feature(0.3)), 0.06));
    for sg in [-1.0, 1.0] {
        ops.push(add(Cone(end + td * 0.5, end - td * 0.1 + sd * sg * 0.7, 0.42, cfg.r_feature(0.3)), 0.05));
    }
    // wings, half-folded
    let mut wings = Vec::new();
    let t_mem = cfg.pick(0.7, 1.08);
    for sx in [-1.0, 1.0] {
        let (w, _) = fiend::bone_wing(cfg, sx, V3::splat(0.0), &mut rng, t_mem / 0.56 - 0.3, false);
        // as large as the base rim allows
        wings.extend(fiend::placed(w, 0.56, M3::ID, pc(v(sx * 1.3, 1.6, 1.8)), 0.18));
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, at_z(30.0)), h);
    ops.extend(wings);
    f.apply_ops(&ops);
    f.apply_each(&det);
    f.apply_each(&hops);
    f.sub(Ellipsoid(gc + zv * 2.0, v(0.52, 0.52, 0.6), M3::ID), 0.08); // the bowl's hollow, with wine in it
    f.add(Ring(gc + zv * 1.85, UP, 0.72, cfg.pick(0.3, 0.42)), 0.06); // lip
    let (hs, rh) = (jt.hs, jt.rh);
    // frock coat: body, standing collar, buttons, cuffs, flaring split tails
    f.add(Ellipsoid(pc(v(0.0, 0.0, 0.2)), v(2.95, 2.15, 3.1) * s, rcc), 0.4);
    f.add(Cone(jt.neck + rcc * v(0.0, 0.3, -0.6) * s, jt.neck + rcc * v(0.0, 0.5, 0.9) * s, 1.45 * s, 1.65 * s), 0.2); // collar
    if !cfg.fdm {
        // (FDM keeps the collar closed: cut open, its walls are too thin)
        // open at the front
        f.sub(Cone(jt.neck + rcc * v(0.0, -0.6, -0.4) * s, jt.neck + rcc * v(0.0, -1.4, 1.2) * s, 0.9 * s, 1.4 * s), 0.2);
    }
    for j in 0..5 {
        if let Some(tp) = f.surface_point(pc(v(0.35, 0.0, 1.4 - 0.7 * j as f64)), (rcc * v(0.1, -1.0, 0.0)).unit(), 6.0) {
            f.add(Sphere(tp, cfg.r_feature(0.3)), 0.03);
        }
    }
    for sx in [-1.0, 1.0] {
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        let ax = (wr - el).unit();
        f.add(Cone(wr - ax * 1.4, wr - ax * 0.2, 0.7, 0.8), 0.15); // turned-back cuff
    }
    let fwd = rcc * v(0.0, -1.0, 0.0);
    let up = rcc * v(0.0, 0.0, 1.0);
    let tl = cfg.pick(0.34, 0.5);
    for sx in [-1.0, 1.0] {
        // lapels folded back from the collar to the waist, either side of the waistcoat
        let o = linspace(0.0, 1.0, 5).map(|u| pc(v(sx * (0.55 + 0.75 * u), -3.0, 2.2 - 3.3 * u))).collect::<Vec<_>>();
        let mut edge = Vec::new();
        for q in o.iter().copied() {
            let mut tp = f.surface_point(q, fwd, 6.0);
            if tp.is_none() {
                tp = f.surface_point(q - fwd * 3.0, fwd, 6.0);
            }
            if let Some(tp) = tp {
                edge.push(tp);
            }
        }
        if edge.len() >= 3 {
            // a smooth lapel: a sheet from the front edge out to a tapering outer edge
            let (mut aa, mut bbb) = (Vec::new(), Vec::new());
            for (j, q) in edge.iter().copied().enumerate() {
                let u = j as f64 / (edge.len() as f64 - 1.0);
                let xx = fwd.cross(up).unit() * -sx;
                aa.push(q + fwd * 0.18);
                bbb.push(q + fwd * 0.12 + xx * (1.15 * (1.0 - u).powf(0.8) + 0.05) - up * 0.15 * (1.0 - u));
            }
            f.apply_ops(&membrane(
                polyline(&aa),
                polyline(&bbb),
                Panel { t: cfg.pick(0.6, 1.0), nu: 8, nv: 2, hint: fwd, k: 0.05, ..Panel::default() },
            ));
            for (aaa, b) in aa.windows(2).map(|w| (w[0], w[1])) {
                f.add(Cone(aaa, b, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.05); // the coat's rolled front edge
            }
        }
        if !edge.is_empty() {
            // the notch where the lapel meets the collar
            f.add(Ellipsoid(edge[0] + fwd * 0.15 + rcc * v(sx * 0.9, 0.0, 0.2), v(0.55, tl, 0.35), rcc), 0.06);
        }
        // a pocket flap on each hip
        if let Some(tp) = f.surface_point(pp(v(sx * 1.6, -3.0, 0.0)), (rp * v(sx * 0.45, -1.0, 0.0)).unit(), 6.0) {
            let nv = (rp * v(sx * 0.45, -1.0, 0.0)).unit();
            let xv = (rp * v(0.0, 0.0, 1.0)).cross(nv).unit();
            f.add(Cuboid(tp + nv * 0.12, v(0.85, tl, 0.35), tl * 0.9, M3([xv, nv, xv.cross(nv)])), 0.05);
        }
        // long coat tails behind: swallowtail panels flaring out and back, with a hem
        let t0 = pp(v(sx * 0.4, 1.9, -0.2));
        let t1 = pp(v(sx * 2.2, 1.6, -0.2));
        let b0 = v(t0[0] + sx * 0.6, t0[1] + 2.0, at_z(5.0));
        let b1 = v(t1[0] + sx * 1.6, t1[1] + 1.6, at_z(4.4));
        let aaaa = polyline(&[t0, (t0 + b0) / 2.0 + v(0.0, 0.6, 0.0), b0]);
        let bbbb = polyline(&[t1, (t1 + b1) / 2.0 + v(sx * 0.4, 0.5, 0.0), b1]);
        f.apply_ops(&membrane(
            aaaa,
            bbbb,
            Panel { t: cfg.pick(0.7, 1.05), nu: 6, nv: 3, sag: 0.25, hint: v(0.0, 1.0, 0.0), ..Panel::default() },
        ));
        f.add(Cone(b0, b1, 0.4, 0.4), 0.08); // hem
    }
    // cutaway: the coat's front below the waist cut back to the hips, showing the waistcoat's points
    for sx in [-1.0, 1.0] {
        let q = pp(v(sx * 0.55, -2.4, -0.2));
        f.add(Cone(q, q + rp * v(-sx * 0.45, -0.1, -0.9) * s, 0.4, cfg.r_feature(0.3)), 0.15); // waistcoat point
    }
    // face and horns
    let ee = |q: V3, r: V3| Ellipsoid(ppp(q), r * hs, rh);
    for sx in [-1.0, 1.0] {
        // swept-back horns, clearly visible, ridged at the base
        let mut hp = bones::bezier_tube(
            ppp(v(sx * 0.85, -0.9, 1.7)),
            ppp(v(sx * 1.55, 0.3, 2.9)),
            ppp(v(sx * 1.3, 2.0, 3.0)),
            0.5,
            cfg.r_feature(0.3),
            9,
            0.1,
        );
        hp[1..].iter_mut().for_each(|o| o.k = 0.04);
        f.apply_ops(&hp);
        if !cfg.fdm {
            // growth ring
            f.add(Ring(ppp(v(sx * 0.95, -0.75, 1.9)), (rh * v(sx * 0.4, 0.6, 0.7)).unit(), 0.48, cfg.r_feature(0.27)), 0.05);
        }
        f.add(ee(v(sx * 1.05, -1.85, -0.35), v(0.42, 0.32, cfg.pick(0.22, 0.42))), 0.08); // sharp, high cheekbones
        if !cfg.fdm {
            f.sub(ee(v(sx * 1.0, -1.55, -1.05), v(0.35, 0.5, 0.42)), 0.2); // lean hollow under them
        }
        if !cfg.fdm {
            // arched brows
            f.add(Cone(ppp(v(sx * 0.3, -2.15, 0.55)), ppp(v(sx * 1.0, -2.05, 0.75)), 0.17 * hs, 0.15 * hs), 0.06);
        }
    }
    if !cfg.fdm {
        // face details finer than an FDM nozzle can lay down
        // a smirk, one corner lifted
        f.sub(Cone(ppp(v(-0.45, -2.25, -1.3)), ppp(v(0.5, -2.25, -1.12)), 0.08 * hs, 0.08 * hs), 0.03);
        f.add(ee(v(0.0, -2.0, -2.15), v(0.3, 0.25, 0.25)), 0.15); // pointed goatee
    }
    if cfg.fdm {
        // slicked-back hair as one smooth cap: separate strands crease too finely for FDM
        f.add(ee(v(0.0, 0.45, 1.05), v(1.7, 2.15, 1.45)), 0.3);
    }
    for j in 0..cfg.choose(6, 0) {
        // slicked-back hair
        let x = -1.1 + 0.44 * j as f64;
        f.apply_ops(&bones::bezier_tube(
            ppp(v(x, -1.2, 1.7)),
            ppp(v(x * 1.05, 0.6, 2.3)),
            ppp(v(x * 0.9, 2.2, 0.8)),
            cfg.r_feature(0.38),
            cfg.r_feature(0.32),
            8,
            0.15,
        ));
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let tp = f.surface_point(jt.head, v(0.0, 0.0, 1.0), 4.0);
    let head_top = tp.map_or(jt.crown[2] - hh, |tp| tp[2] - hh);
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // ballroom floor: chequered tiles (alternate tiles slightly raised), a dropped rose
    // a flat ballroom floor with an inlaid chequer: every tile set in with a fine joint, alternate tiles
    // standing a hair proud of the others so the chequer reads, and a border band round the edge
    let mut gops = Vec::new();
    for i in -6..7 {
        for j in -6..7 {
            let c = v(i as f64 * 2.2, j as f64 * 2.2, 0.0);
            if (c[0].abs() + 1.1).hypot(c[1].abs() + 1.1) < r_top - 1.0 {
                let hgt = if (i + j) % 2 == 0 { 0.22 } else { 0.1 };
                gops.push(add(Cuboid(v(c[0], c[1], hh - 0.2 + hgt / 2.0), v(1.0, 1.0, 0.2 + hgt / 2.0), 0.04, M3::ID), 0.0));
            }
        }
    }
    gops.push(add(Ring(v(0.0, 0.0, hh + 0.02), UP, r_top - 1.1, cfg.pick(0.3, 0.5)), 0.02)); // border band
    let rc = v(-6.0, -6.0, at_z(0.5));
    gops.push(add(Ellipsoid(rc, v(0.7, 0.7, 0.55), M3::ID), 0.1));
    gops.push(add(Cone(rc, rc + v(3.0, 0.8, -0.2), cfg.pick(0.3, 0.5), cfg.pick(0.3, 0.5)), 0.05));
    for j in 0..5 {
        let a = 2.0 * PI * j as f64 / 5.0;
        gops.push(add(Ellipsoid(rc + v(0.5 * a.cos(), 0.5 * a.sin(), 0.1), v(0.42, 0.42, 0.35), M3::ID), 0.05));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = bevel_base(diam, cfg);
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}

//! Cambion, Medium, 25 mm base: a half-fiend mercenary striding forward with a greatsword held low in the right fist,
//! its left hand open and raised, bat wings half-raised behind, and a tapering tail with a spade tip.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, linspace, rot, v};
use crate::kits::parts::{Panel, Slab, membrane, polyline};
use crate::kits::pose::{Pose, Sides};
use crate::kits::undead::spline;
use crate::kits::{bones, claws, fiend, pose};
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Op, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Raised bat wing: an arm from the shoulder to a high wrist, three finger bones fanning to the tips, and the
/// membrane between them, pinned to the flank. `up` lifts the wrist. Returns ops.
fn wing(cfg: &Cfg, sx: f64, root: V3, up: f64) -> Vec<Op> {
    let vv = |x: f64, y: f64, z: f64| root + v(sx * x, y, z);
    let (el, wr) = (vv(3.0, 2.0, 2.0 + 0.4 * up), vv(5.4, 1.6, 8.4 + 1.2 * up));
    // FDM: the tips end inside the rim of the base, which would pare the membrane down to a sliver
    let w = cfg.pick(1.0, 0.86);
    let tips = vec![vv(9.6 * w, 0.0, 7.6 + 1.0 * up), vv(10.4 * w, 1.3, 1.2 + 0.6 * up), vv(8.6 * w, 2.4, -4.8 + 0.3 * up)];
    let mut lines = Vec::new();
    for (i, tp) in tips.iter().copied().enumerate() {
        let mid = (wr + tp) / 2.0 + v(sx * (0.8 - 0.2 * i as f64), 0.6, 1.2 - 0.25 * i as f64);
        let pts = spline(&[wr, (wr + mid) / 2.0 + v(0.0, 0.12, 0.22), mid, (mid + tp) / 2.0 + v(sx * 0.2, 0.1, 0.1), tp], 5)
            .into_iter()
            .map(|p| p)
            .collect::<Vec<_>>();
        lines.push(pts);
    }
    let flank = spline(&[wr, el + v(sx * 0.1, 0.3, -0.7), vv(1.9, 1.6, -1.6), vv(2.6, 1.9, -5.0)], 6)
        .into_iter()
        .map(|p| p)
        .collect::<Vec<_>>();
    lines.push(flank);
    let t = cfg.pick(0.7, 1.3);
    let mut ops = Vec::new();
    for (a, sg) in (0..3).zip([0.5, 0.65, 0.7].into_iter()) {
        ops.extend(membrane(
            polyline(&lines[a]),
            polyline(&lines[a + 1]),
            Panel { t: t, nu: 12, nv: 6, scallop: 0.2, sag: sg, hint: v(0.0, 1.0, 0.0), k: 0.0, ..Panel::default() },
        ));
    }
    ops.extend(membrane(
        polyline(&[root + v(0.0, 0.2, 0.0), vv(1.9, 1.6, -1.6), vv(2.6, 1.9, -5.0)]),
        polyline(&[root + v(0.0, 0.2, 0.0), vv(0.4, 0.9, -2.4), vv(0.8, 0.9, -4.4)]),
        Panel { t: t, nu: 8, nv: 4, k: 0.0, ..Panel::default() },
    ));
    ops.extend(membrane(
        polyline(&[root, el, wr]),
        polyline(&[root, (root + wr) / 2.0 + v(-sx * 0.1, -0.6, 0.8), wr]),
        Panel { t: t, nu: 10, nv: 4, sag: 0.1, closed: true, k: 0.0, ..Panel::default() },
    ));
    ops.push(add(Sphere(el, cfg.pick(0.62, 0.72)), 0.15));
    ops.push(add(Sphere(wr, cfg.pick(0.52, 0.6)), 0.15));
    ops.extend(bones::bezier_tube(root, root + v(sx * 1.2, 1.2, 0.4), el, cfg.r_feature(0.7), cfg.r_feature(0.5), 8, 0.2));
    ops.extend(bones::bezier_tube(
        el,
        (el + wr) / 2.0 + v(sx * 0.25, 0.1, 0.0),
        wr,
        cfg.r_feature(0.5),
        cfg.r_feature(0.42),
        8,
        0.15,
    ));
    for (_, pts) in lines[..3].iter().enumerate() {
        // finger bones
        ops.extend(bones::bezier_tube(
            wr,
            pts[pts.len() / 3],
            pts[pts.len() - 1],
            cfg.pick(0.62, 0.5),
            cfg.pick(0.6, 0.5),
            8,
            0.1,
        ));
        ops.push(add(Sphere(pts[pts.len() / 2], cfg.pick(0.4, 0.46)), 0.08));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1404;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.095, 0.1));
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 0.97,
        pelvis: v(0.0, 0.8, zz(13.4)),
        pelvis_rot: v(4.0, 0.0, -8.0),
        chest_rot: v(6.0, 0.0, 12.0),
        head_rot: v(-8.0, 0.0, -6.0),
        span_mul: 1.0,
        head_scale: 1.02,
        ankle: Sides(v(-2.4, -3.6, zz(1.6)), v(2.4, 3.8, zz(1.6))),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        hand: Sides(v(-4.8, -6.4, zz(10.0)), v(5.4, -2.2, zz(15.0))),
        elbow_pole: Sides(v(-1.0, 0.5, -0.4), v(0.8, 0.4, -0.6)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let (rc, rp) = (jt.rc, jt.rp);
    let pc = |q: V3| jt.chest + rc * (q * s);
    let pp = |q: V3| jt.pelvis + rp * (q * s);
    let mut ops = pose::torso(&jt, -0.3, 1.0);
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        // heavy shoulders, pectorals and a hard abdomen under the bare skin
        ops.push(add(Ellipsoid(pc(v(sx * 1.5, -1.1, 1.2)), v(1.2, 0.6, 0.85) * s, rc), 0.3));
        for rr in 0..3 {
            ops.push(add(Ellipsoid(pc(v(sx * 0.5, -1.45, -0.6 - 0.8 * rr as f64)), v(0.42, 0.28, 0.34) * s, rc), 0.16));
        }
    }
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.92, true));
        ops.extend(pose::leg(&jt, sx, 0.9));
        let (bb, bd) = pose::boot_ops(&jt, sx, false, 0.45, hh);
        ops.extend(bb);
        det.extend(bd);
    }
    let (hb, hd) = pose::head(cfg, &jt, true, false, 0.95, false);
    let ppp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    // greatsword held low in the right fist, point up at the front
    let sh = jt.hand[-1.0];
    let sax = v(-0.25, -1.0, 0.3).unit(); // from the hilt toward the point
    let (fb, fd) = pose::fist(cfg, sh, -sax, v(-1.0, 0.3, 0.2).unit(), 0.95);
    ops.extend(fb);
    det.extend(fd);
    let ll = 10.5;
    let tip = sh + sax * (2.0 + ll);
    let tip_b = tip - sax * 1.7; // the stock blade stops short; a tapered point is added to reach `tip`
    let sword = bones::sword(cfg, tip_b, -sax, ll - 1.7, 40.0);
    let (u, vv, w) = frame(-sax, UP);
    let rs = M3([u, vv, w]) * rot(0.0, 0.0, 40.0);
    let tt = (cfg.min_feature() / 2.0 + 0.2).max(0.5);
    let mut sword_det = vec![
        add(Ellipsoid(tip_b - sax * 0.9, v(0.95, tt, 2.3), rs), 0.1),
        add(Cone(tip_b + sax * 0.6, tip, cfg.r_feature(0.45), cfg.r_feature(0.15)), 0.1),
    ];
    for sg in [-1.0, 1.0] {
        let a0 = tip_b - sax * 0.2 + rs.0[1] * sg * (tt + 0.1);
        let a1 = tip_b - sax * 6.0 + rs.0[1] * sg * (tt + 0.1);
        sword_det.push(sub(Cone(a0, a1, cfg.pick(0.28, 0.3), cfg.pick(0.3, 0.32)), 0.06));
    }
    // open left hand raised, palm out
    let mut hops = Vec::new();
    let wr = jt.wrist[1.0];
    claws::hand(cfg, &mut hops, wr, (jt.hand[1.0] - jt.elbow[1.0]).unit(), v(0.0, -0.2, -1.0), 1.05, 20.0, 26.0, 0.85, 18.0);
    // wings, half-raised, the right a little higher than the left
    let mut wing_ops = Vec::new();
    for [sx, up] in [[-1.0, 0.4], [1.0, 0.0]] {
        wing_ops.extend(wing(cfg, sx, pc(v(sx * 1.4, 1.6, 1.6)), up));
    }
    // tail: a tapering cord over the hip, curling up behind, ending in a spade
    let tc = vec![pp(v(0.0, 2.0, -0.8)), v(-1.0, 8.6, zz(4.0)), v(4.6, 9.6, zz(2.4)), v(7.4, 5.2, zz(4.4))];
    let tpts = linspace(0.0, 1.0, 26).map(|t| fiend::cubic(&tc, t)).collect::<Vec<_>>();
    let mut tail_ops = Vec::new();
    for i in 0..25 {
        let (r0, r1) = (0.62 - 0.28 * i as f64 / 25.0, 0.62 - 0.28 * (i as f64 + 1.0) / 25.0);
        tail_ops.push(add(
            Cone(tpts[i], tpts[i + 1], r0.max(cfg.pick(0.34, 0.55)), r1.max(cfg.pick(0.34, 0.55))),
            if i > 0 { 0.15 } else { 0.5 },
        ));
    }
    let end = tpts[tpts.len() - 1];
    let td = (tpts[tpts.len() - 1] - tpts[tpts.len() - 3]).unit();
    let sd = td.cross(v(0.0, 0.0, 1.0)).unit();
    // the spade: a diamond about `ctr` in the plane of sd
    let spade = vec![[1.5, 0.0], [0.0, 1.0], [-1.5, 0.0], [0.0, -1.0]];
    let ctr = end + td * 0.8;
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(34.0)), h);
    ops.extend(wing_ops);
    ops.extend(tail_ops);
    f.apply_ops(&ops);
    f.apply_each(&det);
    f.apply_each(&sword_det);
    f.apply_each(&hops);
    f.apply_ops(&sword);
    for ([a0, b0], [a1, b1]) in spade.iter().copied().zip([&spade[1..], &spade[..1]].concat().iter().copied()) {
        f.add(Slab([ctr, ctr + td * a0 + sd * b0, ctr + td * a1 + sd * b1], cfg.pick(0.6, 0.95)), 0.02); // fan from the centre
    }
    let hs = jt.hs;
    let ee = |q: V3, r: V3| Ellipsoid(ppp(q), r * hs, jt.rh);
    // face: heavy brow, slanted eyes, a hard grin with two fangs, curled horns
    f.add(ee(v(0.0, -1.9, 0.5), v(1.3, 0.4, 0.32)), 0.3);
    f.sub(ee(v(0.0, -2.1, -1.5), v(1.0, 0.34, 0.26)), 0.08);
    for sx in [-1.0, 1.0] {
        // fang
        f.add(Cone(ppp(v(sx * 0.7, -2.2, -1.25)), ppp(v(sx * 0.8, -2.4, -1.8)), cfg.pick(0.36, 0.55), cfg.tip(0.14)), 0.03);
        let sl = jt.rh * rot(0.0, -sx * 26.0, 0.0);
        let ec = ppp(v(sx * 0.55, -2.0, 0.15));
        f.sub(Ellipsoid(ec, v(0.4, 0.2, 0.15) * hs, sl), 0.05);
        f.add(Ellipsoid(ppp(v(sx * 0.6, -2.08, 0.42)), v(0.5, 0.2, 0.13) * hs, sl), 0.12); // brow over it
        // short curled ram horns
        f.apply_ops(&bones::bezier_tube(
            ppp(v(sx * 1.0, -0.6, 1.8)),
            ppp(v(sx * 2.1, 0.2, 2.7)),
            ppp(v(sx * 1.6, 1.8, 3.2)),
            cfg.r_feature(0.42),
            cfg.r_feature(0.22),
            9,
            0.12,
        ));
        // pointed ears
        f.add(Cone(ppp(v(sx * 1.85, 0.1, -0.1)), ppp(v(sx * 2.8, 0.7, 0.45)), cfg.r_feature(0.32), cfg.r_feature(0.24)), 0.12);
    }
    // hellstone base follows
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let tp = f.surface_point(jt.head, v(0.0, 0.0, 1.0), 5.0);
    let head_top = tp.map(|tp| tp[2] - hh).ok_or("no surface at the head")?;
    let m_fig = f.to_solid()?;
    // base: broken hellstone shards and a few loose stones
    let mut gops = Vec::new();
    for (c, r) in [([-7.6, -5.0], 0.9), ([8.4, -4.4], 0.7), ([-8.6, 3.4], 0.8), ([-3.6, -9.2], 0.6), ([3.0, -10.0], 0.55)] {
        gops.push(add(Ellipsoid(v(c[0], c[1], zz(0.1)), v(r * 1.3, r, r * 0.8), M3::ID), 0.2));
    }
    for j in 0..4 {
        let mut a = 2.0 * PI * j as f64 / 4.0 + 0.6;
        let mut pts = vec![v(2.8 * a.cos(), 2.8 * a.sin(), zz(0.05))];
        for _ in 0..4 {
            a += rng.uniform(-0.4, 0.4);
            pts.push(pts[pts.len() - 1] + v(a.cos(), a.sin(), 0.0) * rng.uniform(1.2, 1.6));
        }
        for (q0, q1) in pts.windows(2).map(|w| (w[0], w[1])) {
            if q1[0].hypot(q1[1]) < r_top - 1.0 {
                gops.push(sub(Cone(q0 + v(0.0, 0.0, 0.2), q1 + v(0.0, 0.0, 0.2), 0.22, 0.18), 0.05));
            }
        }
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}

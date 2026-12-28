//! Cockatrice, Small, 25 mm base: a rooster-serpent hissing over a victim it has turned to stone.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::cockatrice::{blade, bump, grad, plate, seam};
use crate::kits::monster::num::{arange, arclen, sign};
use crate::kits::monster::{kobold, membrane};
use crate::kits::place::frame;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Field, Op, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 25.0;

fn tube(ops: &mut Vec<Op>, pts: &[V3], r0: f64, r1: f64, k: f64) {
    let n = pts.len();
    for i in 0..n - 1 {
        let ra = r0 + (r1 - r0) * i as f64 / (n as f64 - 1.0);
        let rb = r0 + (r1 - r0) * (i as f64 + 1.0) / (n as f64 - 1.0);
        ops.push(add(Cone(pts[i], pts[i + 1], ra, rb), k));
    }
}

/// One raised, half-spread wing (sx = +1 left, -1 right): arm bones, thumb claw, four tapering
/// fingers, billowed scalloped membranes. Returns (ops, arm polyline, membrane normal).
fn wing(cfg: &Cfg, sx: f64, h: f64) -> (Vec<Op>, [V3; 3], V3, Vec<V3>) {
    let z = |x: f64, y: f64, zz: f64| v(sx * x, y, h + zz);
    let (sh, el, wr) = (z(2.3, 0.2, 11.6), z(4.6, 1.9, 14.4), z(6.8, 0.4, 17.4));
    let tips = vec![z(9.2, -2.2, 20.6), z(11.2, -0.2, 18.8), z(11.4, 2.6, 15.9), z(9.6, 4.9, 13.0)];
    let bulge = v(0.0, 0.5, -0.15);
    let digits = tips
        .iter()
        .copied()
        .enumerate()
        .map(|(i, tp)| membrane::bezier(wr, (wr + tp) / 2.0 + bulge * (0.5 + 0.2 * i as f64), tp))
        .collect::<Vec<_>>();
    let t_mem = cfg.pick(0.8, 1.1);
    let hint = v(0.0, 1.0, -0.3);
    // realism pass: humerus and forearm are one seamless bone (a muscled upper arm wasting into a slim
    // forearm, swelling into the elbow and wrist) instead of cones joined by ball spheres; thumb claw and
    // fingers are seamless tapering bones with only a faint swelling at the first joint
    let mut bo = Vec::new();
    let arm_pts = kobold::catmull(&[sh, (sh + el) * 0.5 + v(0.0, 0.0, 0.2), el, (el + wr) * 0.5 + v(0.0, 0.1, 0.12), wr], 6);
    let (r_el, r_wr) = (cfg.r_haft(0.5), cfg.r_haft(0.46));
    let arm_r = |u: f64| {
        let base = if u < 0.5 { 0.95 + (r_el - 0.95) * (u / 0.5) } else { r_el + (r_wr - r_el) * ((u - 0.5) / 0.5) };
        base + 0.12 * bump(u, 0.5, 0.07) + 0.12 * bump(u, 1.0, 0.06) + 0.08 * bump(u, 0.62, 0.08)
    };
    seam(&mut bo, &arm_pts, &arm_r, 0.3);
    let tq = kobold::catmull(&[wr, wr + v(sx * 0.2, -0.95, 0.7), wr + v(sx * 0.3, -1.45, 0.9), wr + v(sx * 0.35, -1.75, 0.5)], 5);
    seam(&mut bo, &tq, &(|u: f64| 0.42 + (cfg.tip(0.1) - 0.42) * u.powf(1.2)), 0.08);
    for (i, dg) in digits.iter().enumerate() {
        let us = linspace(0.0, 1.06, 25).collect::<Vec<_>>();
        let pts = us.iter().copied().map(|u| dg(u)).collect::<Vec<_>>();
        let r0 = 0.44 - 0.03 * i as f64;
        seam(
            &mut bo,
            &pts,
            &(|u: f64| {
                cfg.tip(0.1).max(
                    cfg.r_feature(r0 * (1.0 - 0.55 * u.powf(1.1))) * (1.0 - 0.6 * (u - 0.85).max(0.0) / 0.15) + 0.05 * bump(u, 0.42, 0.05),
                )
            }),
            0.05,
        );
    }
    let mut ops = bo;
    ops.extend(membrane::membrane_ops(
        &membrane::polyline(&[sh, wr]),
        &membrane::polyline(&[sh, el, wr]),
        t_mem,
        6,
        3,
        0.0,
        0.25,
        hint,
        true,
        0.04,
    ));
    for a in 0..3 {
        ops.extend(membrane::membrane_ops(&digits[a], &digits[a + 1], t_mem, 9, 5, 0.26, 0.75, hint, false, 0.04));
    }
    let flank = z(2.2, 2.6, 10.2);
    ops.extend(membrane::membrane_ops(
        &membrane::polyline(&[sh, el, wr, tips[3]]),
        &membrane::polyline(&[sh, flank, z(2.0, 4.6, 9.0)]),
        t_mem,
        10,
        5,
        0.2,
        0.8,
        hint,
        false,
        0.04,
    ));
    let mut nrm = (el - sh).cross(tips[3] - sh).unit();
    if nrm.dot(hint) < 0.0 {
        nrm = -nrm;
    }
    (ops, [sh, el, wr], nrm, tips)
}

/// Rows of covert feathers on both faces of the arm, lying back over the membrane root.
fn wing_coverts(cfg: &Cfg, t_plate: f64, arm: [V3; 3], nrm: V3, tips: &[V3]) -> Vec<Op> {
    let [sh, el, wr] = arm;
    let mut ops = Vec::new();
    let trail = (tips[3] - wr).unit();
    for (_row, (off, l)) in [(0.3, 1.6)].into_iter().enumerate() {
        for t in linspace(0.08, 0.95, 13) {
            let p = if t < 0.5 { sh + (el - sh) * t * 2.0 } else { el + (wr - el) * (t - 0.5) * 2.0 };
            let flow = (trail * 0.8 + v(0.0, 0.0, -0.6) * 0.3).unit();
            for face in [1.0, -1.0] {
                let q = p + flow * off + nrm * face * 0.35;
                plate(cfg, &mut ops, t_plate, q, nrm * face, flow, l * (1.0 - 0.25 * t), 0.42, 0.7, 0.03, 0.03, 0.25, 0.2);
            }
        }
    }
    ops
}

/// Feathered thigh, scaly tarsus, a curved backward spur, three jointed forward toes and a hind toe.
fn leg(cfg: &Cfg, ops: &mut Vec<Op>, sx: f64, h: f64) -> [V3; 3] {
    let hip = v(sx * 1.7, 1.2, h + 7.4);
    let hock = v(sx * 2.0, 1.9, h + 3.7);
    let ankle = v(sx * 2.15, 0.9, h + 0.75);
    ops.push(add(Ellipsoid((hip + hock) * 0.5 + v(sx * 0.2, -0.3, 0.4), v(1.45, 1.6, 2.1), rot(-25.0, sx * 8.0, 0.0)), 0.5)); // drumstick

    // realism pass: hock to ankle is one seamless tarsus, slightly flattened toward the toes, with the joints
    // as soft swellings instead of ball spheres
    let tp = kobold::catmull(&[hip + (hock - hip) * 0.55, hock, hock + (ankle - hock) * 0.5, ankle], 5);
    seam(ops, &tp, &(|u: f64| cfg.r_haft(0.78 - 0.18 * u) + 0.1 * bump(u, 0.33, 0.1) + 0.06 * bump(u, 1.0, 0.08)), 0.18);
    // spur: from the back of the tarsus, curving back, up and in
    let s0 = hock + (ankle - hock) * 0.6 + v(0.0, 0.35, 0.0);
    let s1 = s0 + v(-sx * 0.1, 0.7, -0.05);
    let s2 = s1 + v(-sx * 0.15, 0.45, 0.45);
    ops.push(add(Cone(s0, s1, cfg.r_feature(0.38), cfg.r_feature(0.3)), 0.06));
    ops.push(add(Cone(s1, s2, cfg.r_feature(0.3), cfg.tip(0.08)), 0.02));
    let dz = v(0.0, 0.0, 1.0);
    let mut toes = Vec::new();
    for (a, nseg) in [(-32.0, 2), (0.0, 3), (32.0, 2)] {
        let ang = (a * sx - 90.0 + sx * 6.0).to_radians();
        let d = v(ang.cos(), ang.sin(), 0.0);
        let lens = if nseg == 3 { &[0.95, 0.85, 0.75][..nseg] } else { &[1.15, 1.05] };
        let mut pts = vec![ankle];
        for (i, l) in lens.iter().copied().enumerate() {
            pts.push(pts[pts.len() - 1] + d * l - dz * (if i == 0 { 0.35 } else { 0.06 }));
        }
        toes.push((d, pts));
    }
    let d = v(sx * 0.25, 1.0, 0.0).unit();
    toes.push((d, vec![ankle, ankle + d * 0.9 - dz * 0.45]));
    for (d, pts) in &toes {
        // each toe one seamless tube, tapering, swelling slightly at each joint, curving into its claw
        let tip = pts[pts.len() - 1];
        let c1 = tip + *d * 0.45 + dz * 0.04;
        let c2 = c1 + *d * 0.32 - dz * 0.34;
        let line = kobold::catmull(&[pts.clone(), vec![c1, c2]].concat(), 5);
        let l = arclen(&line);
        let u_j = pts[1..pts.len() - 1].iter().copied().map(|p| (p - pts[0]).len() / l[l.len() - 1]).collect::<Vec<_>>();
        let u_c = (l[l.len() - 1] - (c2 - c1).len() - (c1 - tip).len()) / l[l.len() - 1];
        let toe_r = |u: f64| {
            let r;
            if u <= u_c {
                r = cfg.r_haft(0.52 - 0.08 * u / u_c) + u_j.iter().copied().map(|uj| 0.06 * bump(u, uj, 0.05)).sum::<f64>();
            } else {
                r = cfg.r_haft(0.42) + (cfg.tip(0.1) - cfg.r_haft(0.42)) * ((u - u_c) / (1.0 - u_c)).powf(0.9);
            }
            r
        };
        seam(ops, &line, &toe_r, 0.06);
        for p in pts[1..].iter().copied() {
            ops.push(add(Ellipsoid(p - dz * 0.22, v(0.4, 0.45, 0.26), M3::ID), 0.1));
            // digital pad
        }
    }
    [hip, hock, ankle]
}

/// A rat turned to stone mid-flight: body, head, ears, legs, tail, with cracks and a chipped ear.
fn rat(cfg: &Cfg, ops: &mut Vec<Op>, sub_ops: &mut Vec<Op>, c: V3, yaw: f64) {
    let r = rot(0.0, 0.0, yaw);
    let w = |x: f64, y: f64, zz: f64| c + r * v(x, y, zz);
    ops.push(add(Ellipsoid(w(0.0, 0.4, 1.25), v(1.2, 2.0, 1.15), r * rot(8.0, 0.0, 0.0)), 0.0));
    ops.push(add(Ellipsoid(w(0.0, -1.9, 1.6), v(0.85, 1.15, 0.8), r * rot(-15.0, 0.0, 0.0)), 0.45));
    ops.push(add(Cone(w(0.0, -2.6, 1.55), w(0.0, -3.3, 1.3), 0.5, cfg.r_feature(0.3)), 0.2));
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(w(sx * 0.6, -1.6, 2.4), v(0.55, cfg.pick(0.3, 0.5), 0.55), r * rot(0.0, sx * 25.0, 0.0)), 0.1));
        ops.push(add(Sphere(w(sx * 0.42, -2.45, 1.85), cfg.r_feature(0.2)), 0.04));
        for (y0, y1, z1) in [(-1.0, -1.9, 0.25), (1.4, 2.1, 0.25)] {
            let (a, b) = (w(sx * 0.8, y0, 0.9), w(sx * 1.2, y1, z1));
            ops.push(add(Cone(a, b, cfg.r_haft(0.4), cfg.r_haft(0.34)), 0.1));
        }
    }
    let tail = kobold::catmull(&[w(0.0, 2.3, 1.0), w(0.4, 3.4, 0.45), w(1.6, 4.0, 0.35), w(2.4, 3.2, 0.35)], 4);
    tube(ops, &tail, cfg.r_haft(0.45), cfg.r_haft(0.34), 0.05);
    // a chip broken off the right ear and a crack running over the back
    sub_ops.push(sub(Sphere(w(-0.95, -1.55, 2.85), 0.42), 0.04));
    let crack = vec![w(-1.1, -0.3, 1.6), w(-0.4, 0.4, 2.3), w(0.3, 0.9, 2.35), w(1.1, 1.6, 1.6)];
    for (p0, p1) in crack.windows(2).map(|w| (w[0], w[1])) {
        sub_ops.push(sub(Cone(p0, p1, cfg.pick(0.14, 0.26), cfg.pick(0.14, 0.26)), 0.03));
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 91;
    let mut rng = Rng::new(seed);
    let dd = DIAM;
    let (_, top_, r_top) = base_dims(dd);
    let h = cfg.vox(cfg.pick(0.1, 0.105));
    let mut f = Field::new(v(-r_top, -r_top, top_ - 0.7), v(r_top, r_top, top_ + 23.5), h);
    let n2 = Arc::new(Noise3::new(1.6, seed + 2));
    let t_plate = cfg.pick(0.7, 1.0);
    let ss = cfg.pick(1.0, 1.2); // feather / scale size factor
    let down = v(0.0, 0.0, -1.0);
    let back = v(0.0, 1.0, 0.0);
    // --------------------------------------------------------------- body, breast, neck, head
    let body_c = v(0.0, 1.2, top_ + 9.2);
    let breast = v(0.0, -1.4, top_ + 10.0);
    let neck = kobold::catmull(
        &[v(0.0, -1.5, 11.0), v(0.0, -2.6, 13.3), v(0.0, -2.3, 15.4), v(0.0, -2.9, 17.0)]
            .into_iter()
            .map(|pt| pt + v(0.0, 0.0, top_))
            .collect::<Vec<_>>(),
        4,
    );
    let hc = v(0.0, -3.7, top_ + 17.6);
    let hdir = v(0.0, -1.0, -0.15).unit();
    let hu = (v(0.0, 0.0, 1.0) - hdir * hdir[2]).unit();
    let hs = hu.cross(hdir);
    let rh = M3([hs, hdir, hu]);
    let mut ops = Vec::new();
    ops.push(add(Ellipsoid(body_c, v(3.0, 4.3, 3.2), rot(-18.0, 0.0, 0.0)), 0.0));
    ops.push(add(Ellipsoid(breast, v(2.7, 2.3, 2.9), rot(-10.0, 0.0, 0.0)), 0.8));
    ops.push(add(Ellipsoid(body_c + v(0.0, 3.4, -0.6), v(2.0, 1.8, 1.9), M3::ID), 0.8)); // rump
    tube(&mut ops, &neck, 2.0, 1.25, 0.6);
    ops.push(add(Ellipsoid(hc, v(1.5, 1.75, 1.45), rh), 0.45));
    let leg_info = [-1.0, 1.0].into_iter().map(|sx| leg(cfg, &mut ops, sx, top_)).collect::<Vec<_>>();
    f.apply_ops(&ops);
    // --------------------------------------------------------------- serpent tail curling round the left side
    let tail_pts = [
        v(0.0, 4.6, 7.6),
        v(0.3, 6.6, 4.6),
        v(1.4, 8.0, 1.6),
        v(4.0, 8.2, 0.95),
        v(6.8, 6.5, 0.95),
        v(8.4, 3.4, 1.0),
        v(8.4, 0.0, 1.1),
        v(7.6, -3.0, 1.5),
        v(6.4, -4.8, 3.0),
        v(6.9, -5.6, 4.8),
    ]
    .into_iter()
    .map(|pt| pt + v(0.0, 0.0, top_))
    .collect::<Vec<_>>();
    let tail = kobold::catmull(&tail_pts, 6);
    let n_t = tail.len();
    let rad = (0..n_t).map(|i| 1.7 - 1.2 * (i as f64 / (n_t as f64 - 1.0)).powf(0.85)).collect::<Vec<_>>();
    let rad = rad.iter().copied().map(|r| r.max(cfg.r_haft(0.5))).collect::<Vec<_>>();
    let mut ops = Vec::new();
    ops.push(add(Tube::new(&tail, &rad, false), 0.12)); // realism pass: one seamless trunk

    // leaf-shaped barb at the tip, flattened side to side
    let (tip, tdir) = (tail[tail.len() - 1], (tail[tail.len() - 1] - tail[tail.len() - 3]).unit());
    let M3([tu, _, _]) = frame(tdir, UP);
    let tb = cfg.pick(0.7, 1.05);
    blade(
        &mut ops,
        &[tip - tdir * 0.3, tip + tdir * 0.6, tip + tdir * 1.4, tip + tdir * 2.1],
        &[rad[rad.len() - 1], 0.95, 0.55, cfg.tip(0.1)],
        tb,
        tu,
        0.08,
    );
    f.apply_ops(&ops);
    // overlapping scales, rooted toward the body and lapping toward the tip, and a low dorsal ridge
    let mut ops = Vec::new();
    let mut ridge = Vec::new();
    for i in 2..n_t - 3 {
        let ax = (tail[i + 1] - tail[i - 1]).unit();
        let M3([u, vv, _]) = frame(ax, UP);
        let w = (0.4 * rad[i]).max(0.3 * ss);
        let m = 6usize.max((2.0 * PI * rad[i] / (1.55 * w)).round_ties_even() as usize);
        for j in 0..m {
            let a = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / m as f64;
            let d = (u * a.cos() + vv * a.sin()).unit();
            let pt = f.surface_point(tail[i], d, rad[i] + 1.0);
            let Some(pt) = pt else {
                continue;
            };
            if pt[2] < top_ + 0.45 {
                continue;
            }
            plate(cfg, &mut ops, t_plate, pt, d, ax, 2.0 * w + 0.3, 0.55 * w, 0.95 * w, 0.045 * ss, 0.03, 0.45, 0.12);
        }
        let up = (v(0.0, 0.0, 1.0) - ax * ax[2]).unit();
        let pt = f.surface_point(tail[i], up, rad[i] + 1.0);
        if let Some(pt) = pt {
            ridge.push((pt, up, rad[i]));
        }
    }
    f.apply_ops(&ops);
    let mut ops = Vec::new();
    let tr = cfg.pick(0.7, 1.05);
    for ((p0, u0, r0), (p1, _, r1)) in ridge.windows(2).map(|w| (w[0], w[1])) {
        if (p1 - p0).len() > 1.5 {
            continue;
        }
        ops.push(add(FlatCone::new(p0, p1, 0.2 + 0.3 * r0, 0.2 + 0.3 * r1, tr, u0).rounded(0.35 * tr), 0.06));
    }
    f.apply_ops(&ops);
    // --------------------------------------------------------------- tarsus scutes (front half), toe scutes
    if !cfg.fdm {
        let mut ops = Vec::new();
        for [_hip, hock, ankle] in leg_info.iter().copied() {
            let ax = (ankle - hock).unit();
            let fwd = (v(0.0, -1.0, 0.0) - ax * ax[1]).unit();
            let sd = ax.cross(fwd);
            for t in linspace(0.12, 0.9, 8) {
                let o = hock + (ankle - hock) * t;
                let ring = linspace(-1.35, 1.35, 9)
                    .map(|a| f.surface_point(o, (fwd * a.cos() + sd * a.sin()).unit(), 2.0))
                    .flatten()
                    .collect::<Vec<_>>();
                for (p0, p1) in ring.windows(2).map(|w| (w[0], w[1])) {
                    ops.push(sub(Cone(p0 - ax * 0.12, p1 - ax * 0.12, 0.11, 0.11), 0.03));
                }
            }
            for s in [-1.0, 1.0] {
                // seam between scute rows
                let a0 = f.surface_point(hock + (ankle - hock) * 0.1, (fwd * 0.2 + sd * s).unit(), 2.0);
                let a1 = f.surface_point(hock + (ankle - hock) * 0.92, (fwd * 0.2 + sd * s).unit(), 2.0);
                if let (Some(a0), Some(a1)) = (a0, a1) {
                    ops.push(sub(Cone(a0, a1, 0.1, 0.1), 0.03));
                }
            }
        }
        f.apply_ops(&ops);
    }
    // --------------------------------------------------------------- shingled body, thigh and neck feathers
    let mut ops = Vec::new();
    for (zi, z) in arange(top_ + 6.0, top_ + 12.6, 0.72 * ss).enumerate() {
        let o = v(0.0, 0.9, z);
        for j in 0..26 {
            let a = 2.0 * PI * (j as f64 + 0.5 * (zi % 2) as f64) / 26.0 + rng.uniform(-0.05, 0.05);
            let d = v(a.sin(), -a.cos(), 0.0);
            let Some(pt) = f.surface_point(o, d, 6.0) else {
                continue;
            };
            let nrm = grad(&mut f, pt);
            let flow = (down * 0.85 + back * 0.4 + V3(std::array::from_fn(|_| rng.normal(0.0, 0.06)))).unit();
            let sc = rng.uniform(0.9, 1.1) * ss;
            plate(cfg, &mut ops, t_plate, pt, nrm, flow, 1.35 * sc, 0.35 * sc, 0.92 * sc, 0.04, 0.03, 0.22, 0.3);
            // realism: broad, flat contour feather
        }
    }
    for [hip, hock, _ankle] in leg_info.iter().copied() {
        // thigh "trousers"
        let c = (hip + hock) * 0.5 + v(sign(hip[0]) * 0.2, -0.3, 0.4);
        for (zi, z) in arange(hock[2] + 0.9, hip[2] + 0.3, 0.8 * ss).enumerate() {
            for j in 0..10 {
                let a = 2.0 * PI * (j as f64 + 0.5 * (zi % 2) as f64) / 10.0;
                let d = v(a.sin(), -a.cos(), 0.0);
                let Some(pt) = f.surface_point(v(c[0], c[1], z), d, 3.5) else {
                    continue;
                };
                plate(
                    cfg,
                    &mut ops,
                    t_plate,
                    pt,
                    grad(&mut f, pt),
                    down + back * 0.15,
                    1.3 * ss,
                    0.32 * ss,
                    0.8 * ss,
                    0.03,
                    0.03,
                    0.22,
                    0.3,
                );
            }
        }
    }
    f.apply_ops(&ops);
    // hackles: long narrow pointed feathers streaming down the neck onto the shoulders
    let mut ops = Vec::new();
    for i in 1..neck.len() - 2 {
        let ax = (neck[i + 1] - neck[(i - 1).max(0)]).unit();
        let M3([u, vv, _]) = frame(ax, UP);
        for j in 0..13 {
            let a = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / 13.0;
            let d = (u * a.cos() + vv * a.sin()).unit();
            if d.dot(v(0.0, -1.0, 0.0)) > 0.6 && i > neck.len() - 6 {
                continue; // bare throat under the head
            }
            let Some(pt) = f.surface_point(neck[i], d, 3.5) else {
                continue;
            };
            let flow = (-ax + back * 0.3 + down * 0.2).unit();
            let l = rng.uniform(1.8, 2.2) * ss;
            let nrm = grad(&mut f, pt);
            let fl = (flow - nrm * flow.dot(nrm)).unit();
            let side = nrm.cross(fl);
            let a0 = pt - fl * l * 0.25 - nrm * 0.25;
            let a1 = pt + fl * l * 0.45 + nrm * 0.0;
            let a2 = pt + fl * l * 0.8 + nrm * 0.1;
            ops.push(add(
                FlatCone::new(a0, a1, cfg.r_feature(0.28 * ss), cfg.r_feature(0.44 * ss), t_plate, side).rounded(0.25 * t_plate),
                0.03,
            ));
            ops.push(add(
                FlatCone::new(a1, a2, cfg.r_feature(0.44 * ss), cfg.r_feature(0.15), t_plate, side).rounded(0.25 * t_plate),
                0.02,
            ));
        }
    }
    f.apply_ops(&ops);
    // --------------------------------------------------------------- sickle feathers and tail coverts over the tail root
    let mut ops = Vec::new();
    let root = body_c + v(0.0, 3.8, 0.6);
    let tf = cfg.pick(0.7, 1.05);
    let sick = [
        [-1.4, 3.6, 4.8, 0.85],
        [-0.5, 4.6, 5.6, 0.95],
        [0.5, 4.4, 5.0, 0.9],
        [1.4, 3.8, 3.9, 0.8],
        [-0.9, 3.0, 2.6, 0.7],
        [0.9, 3.2, 2.4, 0.7],
        [0.0, 2.6, 1.6, 0.65],
    ];
    for [ax_, ay, az, wmax] in sick {
        let top = root + v(ax_, ay * 0.55, az);
        let end = root + v(ax_ * 1.3, ay, az * 0.3);
        let path = kobold::catmull(&[root - v(0.0, 0.8, 0.0), top, end], 8);
        let n = path.len();
        let ws = (0..n)
            .map(|i| {
                if i < n - 1 {
                    cfg.r_feature(wmax * (PI * 1.0f64.min(0.18 + 0.82 * i as f64 / (n as f64 - 1.0)).powf(0.9)).sin())
                } else {
                    cfg.r_feature(0.15)
                }
            })
            .collect::<Vec<_>>();
        let nrm = (v(1.0, 0.0, 0.0) + v(0.0, 0.0, 0.0) * ax_).unit();
        blade(&mut ops, &path, &ws, tf, nrm, 0.03);
    }
    // saddle feathers draping from the back over the tail root
    for (_, x) in linspace(-1.8, 1.8, 7).enumerate() {
        let p0 = body_c + v(x, 2.2, 2.4 - 0.15 * x.abs());
        let pt = f.surface_point(body_c + v(x * 0.5, 1.5, 0.0), (p0 - body_c - v(x * 0.5, 1.5, 0.0)).unit(), 6.0);
        if let Some(pt) = pt {
            let nrm = grad(&mut f, pt);
            let ff = (back * 0.8 + down * 0.6 + v(x * 0.15, 0.0, 0.0)).unit();
            let fl = (ff - nrm * ff.dot(nrm)).unit();
            let side = nrm.cross(fl);
            ops.push(add(
                FlatCone::new(
                    pt - nrm * 0.25,
                    pt + fl * 2.2 * ss + nrm * 0.12,
                    cfg.r_feature(0.36 * ss),
                    cfg.r_feature(0.44 * ss),
                    t_plate,
                    side,
                )
                .rounded(0.25 * t_plate),
                0.03,
            ));
            ops.push(add(
                FlatCone::new(
                    pt + fl * 2.2 * ss + nrm * 0.12,
                    pt + fl * 3.0 * ss + nrm * 0.25,
                    cfg.r_feature(0.44 * ss),
                    cfg.tip(0.1),
                    t_plate,
                    side,
                )
                .rounded(0.25 * t_plate),
                0.02,
            ));
        }
    }
    f.apply_ops(&ops);
    // --------------------------------------------------------------- wings, feathered at the arm
    for sx in [-1.0, 1.0] {
        let (wops, arm, nrm, tips) = wing(cfg, sx, top_);
        f.apply_ops(&wops);
        f.apply_ops(&wing_coverts(cfg, t_plate, arm, nrm, &tips));
    }
    // --------------------------------------------------------------- head: beak, tongue, comb, wattles, eyes
    let mut ops = Vec::new();
    let bb = hc + hdir * 1.2 + hu * 0.05; // beak base
    let upper = membrane::bezier(bb + hu * 0.25, bb + hdir * 1.15 + hu * 0.3, bb + hdir * 1.5 - hu * 0.6);
    for u in linspace(0.0, 1.0, 12) {
        let q = upper(u);
        let tg = (upper((u + 0.05).min(1.0)) - upper((u - 0.05).max(0.0))).unit();
        let rm = M3([hs, tg, hs.cross(tg)]);
        let wv = 0.58 - 0.36 * u.powf(1.2);
        let hv = 0.72 - 0.5 * u.powf(0.9);
        ops.push(add(
            Ellipsoid(q, v(if u < 0.9 { cfg.r_feature(wv) } else { wv.max(cfg.tip(0.15)) }, 0.3, hv.max(cfg.tip(0.15))), rm),
            0.08,
        ));
    }
    let low_dir = (hdir - hu * 0.55).unit(); // gaping lower mandible
    let lb = bb - hu * 0.45;
    let lower = membrane::bezier(lb, lb + low_dir * 0.7, lb + low_dir * 1.15 + hu * 0.12);
    for u in linspace(0.0, 1.0, 9) {
        let q = lower(u);
        let rm = M3([hs, low_dir, hs.cross(low_dir)]);
        ops.push(add(Ellipsoid(q, v(cfg.r_feature(0.48 - 0.24 * u), 0.3, cfg.r_feature(0.36 - 0.14 * u)), rm), 0.06));
    }
    ops.push(add(Cone(bb - hu * 0.15, lb + low_dir * 0.6 + hu * 0.25, 0.3, cfg.r_feature(0.22)), 0.05)); // tongue
    ops.push(add(Cone(lb + low_dir * 0.6 + hu * 0.25, lb + low_dir * 0.9 + hu * 0.55, cfg.r_feature(0.22), cfg.tip(0.12)), 0.03));
    // serrated blade comb along the crown
    let tc = cfg.pick(0.75, 1.1);
    let c0 = hc + hdir * 1.15 + hu * 0.75;
    let c1 = hc + hdir * 0.2 + hu * 1.35;
    let c2 = hc - hdir * 1.3 + hu * 1.0;
    let crown = membrane::bezier(c0, c1, c2);
    let cpts = linspace(0.0, 1.0, 7).map(|u| crown(u)).collect::<Vec<_>>();
    blade(&mut ops, &cpts, &[0.45, 0.6, 0.65, 0.65, 0.6, 0.5, 0.4], tc, hs, 0.08);
    for (_, u) in linspace(0.08, 0.95, 6).enumerate() {
        let b = crown(u) + hu * 0.3;
        let hgt = 0.8 + 0.75 * (PI * (0.25 + 0.65 * u)).sin();
        let tp = b + hu * hgt - hdir * (0.15 + 0.35 * u);
        blade(&mut ops, &[b, tp], &[0.42, cfg.tip(0.14)], tc, hs, 0.06);
    }
    // pendulous wattles and earlobes
    for sx in [-1.0, 1.0] {
        let w0 = lb - hu * 0.3 + hs * sx * 0.32 - hdir * 0.15;
        let rw = rh * rot(-12.0, sx * 10.0, 0.0);
        ops.push(add(Ellipsoid(w0 - hu * 0.55, v(cfg.pick(0.36, 0.5), 0.5, 0.75), rw), 0.15));
        ops.push(add(Ellipsoid(w0 - hu * 1.25 - hdir * 0.1, v(cfg.pick(0.42, 0.55), 0.62, 0.6), rw), 0.25));
        ops.push(add(Ellipsoid(hc + hs * sx * 1.2 - hu * 0.55 + hdir * 0.15, v(0.28, 0.45, 0.42), rh), 0.15));
    }
    // eyes under a brow ridge
    let mut eyes = Vec::new();
    for sx in [-1.0, 1.0] {
        let e = hc + hs * sx * 1.1 + hdir * 0.45 + hu * 0.35;
        eyes.push((sx, e));
        ops.push(add(Sphere(e, 0.52), 0.1));
        ops.push(add(Cone(e + hu * 0.55 - hdir * 0.5, e + hu * 0.45 + hdir * 0.55 + hs * sx * 0.05, 0.28, 0.22), 0.1));
    }
    f.apply_ops(&ops);
    let mut ops = Vec::new();
    for (sx, e) in eyes.iter().copied() {
        let d = (hs * sx * 0.7 + hdir * 0.7).unit();
        let pt = f.surface_point(e, d, 1.5);
        if let Some(pt) = pt {
            ops.push(sub(Sphere(pt + d * 0.05, cfg.pick(0.22, 0.3)), 0.03)); // pupil
        }
        let pt = f.surface_point(upper(0.22), (hs * sx + hu * 0.6).unit(), 1.5);
        if let Some(pt) = pt {
            ops.push(sub(Ellipsoid(pt, v(cfg.pick(0.16, 0.25), 0.26, cfg.pick(0.12, 0.22)), rh), 0.03));
            // nostril
        }
    }
    f.apply_ops(&ops);
    // --------------------------------------------------------------- ground: petrified rat, eggshell, pebbles
    let mut ops = Vec::new();
    let mut cut = Vec::new();
    rat(cfg, &mut ops, &mut cut, v(-5.2, -6.4, top_ - 0.1), -35.0);
    f.apply_ops(&ops);
    f.apply_ops(&cut);
    let mut ops = Vec::new();
    let egg_c = v(-6.6, 5.2, top_ + 1.0);
    let re = rot(0.0, 65.0, 20.0);
    ops.push(add(Ellipsoid(egg_c, v(1.6, 1.6, 2.1), re), 0.0));
    f.apply_ops(&ops);
    let mut ops = Vec::new();
    ops.push(sub(Ellipsoid(egg_c, v(1.6, 1.6, 2.1) - V3::splat(cfg.pick(0.75, 1.0)), re), 0.0));
    let ax = re * v(0.0, 0.0, 1.0);
    for a in (0..9).map(|i| 0.0 + (2.0 * PI - 0.0) * i as f64 / 9 as f64) {
        // jagged open end
        let M3([u, vv, _]) = frame(ax, UP);
        let r = 1.8 + 0.5 * modulo(a, 1.4);
        ops.push(sub(Sphere(egg_c + ax * (1.6 + rng.uniform(0.0, 0.45)) + (u * a.cos() + vv * a.sin()) * 0.6, r), 0.03));
    }
    f.apply_ops(&ops);
    let mut ops = Vec::new();
    for (c, turn) in [([-4.0, 7.6], 30.0), ([-8.2, 2.2], 110.0), ([5.6, 1.5], 75.0)] {
        ops.push(add(Ellipsoid(v(c[0], c[1], top_ + 0.2), v(0.9, 0.65, cfg.pick(0.32, 0.5)), rot(12.0, 0.0, turn)), 0.1));
    }
    for (c, rr) in [([-8.6, -2.4], 0.7), ([-2.2, -9.0], 0.5), ([2.4, -8.8], 0.65), ([-1.6, 9.8], 0.55), ([3.4, 4.4], 0.45)] {
        let value = n2.clone();
        ops.push(add(
            Displace(
                Ellipsoid(v(c[0], c[1], top_ + 0.15), v(rr * 1.2, rr, rr * 0.7), rot(0.0, 0.0, rng.uniform(0.0, 180.0))),
                move |p: V3| 0.05 * value.at(p),
                0.05,
            ),
            0.15,
        ));
    }
    f.apply_ops(&ops);
    f.map(|p, d| d.max(top_ - 0.6 - p[2]));
    f.map(|p, d| d.max((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.25)));
    let fig = f.to_solid()?;
    let base = textured_base(dd, Style::Earth, seed, cfg)?;
    let out = base.union(&fig);
    let fig_top = out.bounding_box().map_or(0.0, |b| b.max()[2]) - top_;
    Ok(Built { pieces: vec![("", out)], info: vec![("fig_top", fig_top)] })
}

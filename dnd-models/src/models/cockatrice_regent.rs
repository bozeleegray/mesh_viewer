//! Cockatrice Regent, Large, 50 mm base: the crowned elder of its kind, one foot on the warrior it has turned to stone.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, rot, v, M3, UP, V3};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::num::{arange, arclen};
use crate::kits::monster::{cockatrice, kobold, membrane};
use crate::kits::place::{frame, Local};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Displace, Ellipsoid, Field, Op, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;

/// The petrified warrior: a torso on its back, broken at the thighs, and the two boots still standing.
fn victim(cfg: &Cfg, f: &mut Field, h: f64, rng: &mut Rng) {
    let a = v(-0.97, 0.22, 0.05).unit(); // waist to crown
    let y = (v(0.0, 0.0, -1.0) - a * -a[2]).unit(); // the victim's back, facing the ground
    let rm = M3([y.cross(a), y, a]); // +x: its left side, toward the rear of the base
    let l = Local::new(v(-3.4, -11.4, h + 2.7), rm, 1.0);
    let mut o = Vec::new();
    o.push(add(l.ell([0.0, 0.0, 1.4], [3.9, 2.7, 3.9]), 0.0)); // breastplate
    o.push(add(l.ell([0.0, -0.7, 1.9], [3.1, 2.4, 2.9]), 0.4));
    o.push(add(l.ell([0.0, 0.1, -2.6], [3.0, 2.3, 2.6]), 0.5)); // waist
    o.push(add(l.cone([-1.5, 0.1, -4.4], [-1.9, 0.0, -7.2], 1.9, 1.7), 0.4)); // thighs, snapped off
    o.push(add(l.cone([1.5, 0.1, -4.4], [1.8, 0.1, -6.4], 1.9, 1.75), 0.4));
    for z in [-3.0, -3.9] {
        // belt
        o.push(add(Ellipsoid(l.p(0.0, 0.0, z), v(3.25, 2.55, 0.5), rm), 0.05));
    }
    o.push(add(l.cuboid([0.0, -2.5, -3.45], [0.8, 0.4, 0.8], 0.15), 0.05));
    for x in [-2.0, -0.7, 0.7, 2.0] {
        // tassets
        o.push(add(l.cuboid([x, -1.95 + 0.12 * x.abs(), -5.0], [0.55, 0.45, 1.1], 0.2), 0.05));
    }
    o.push(add(l.cone([0.0, 0.0, 4.6], [0.0, 0.0, 6.0], 1.75, 1.6), 0.3)); // gorget
    for sx in [-1.0, 1.0] {
        // lapped pauldrons
        for (_, (d, r)) in [(0.0, 1.95), (0.75, 1.75), (1.4, 1.5)].into_iter().enumerate() {
            o.push(add(l.ell([sx * (3.9 + d), 0.0, 3.5 - 0.75 * d], [r, r * 1.05, r]), 0.04));
        }
    }
    // right arm thrown up, palm toward the beast
    let (sh, el, wr) = (l.p(-4.6, 0.0, 3.0), v(-8.0, -18.0, h + 6.3), v(-7.6, -16.6, h + 11.0));
    o.push(add(Cone(sh, el, 1.4, 1.2), 0.2));
    o.push(add(Cone(el, wr, 1.3, 0.95), 0.15));
    o.push(add(Cone(el + (wr - el) * 0.55, wr, 1.35, 1.45), 0.04)); // gauntlet cuff
    let up = v(0.05, 0.25, 1.0).unit();
    let palm = (v(0.5, 1.0, 0.0) - up * 0.25).unit();
    let sd = up.cross(palm);
    let c = wr + up * 1.3;
    o.push(add(Ellipsoid(c, v(1.15, 0.65, 1.3), M3([sd, palm, up])), 0.2));
    for (i, ang) in [-32.0, -11.0, 10.0, 30.0].into_iter().enumerate() {
        let d = (up * f64::to_radians(ang).cos() + sd * f64::to_radians(ang).sin()).unit();
        let q0 = c + up * 0.65 + sd * (-0.8 + 0.53 * i as f64);
        let q1 = q0 + d * 1.35;
        let q2 = q1 + (d + palm * 0.7).unit() * 1.1;
        o.push(add(Cone(q0, q1, cfg.pick(0.42, 0.52), cfg.pick(0.4, 0.52)), 0.06));
        o.push(add(Cone(q1, q2, cfg.pick(0.4, 0.52), cfg.pick(0.34, 0.5)), 0.04));
    }
    let th = (sd * 1.0 + up * 0.35 + palm * 0.3).unit();
    o.push(add(Cone(c - up * 0.4 + sd * 0.6, c - up * 0.3 + sd * 0.6 + th * 1.8, 0.5, cfg.pick(0.4, 0.52)), 0.08));
    // left arm slack along the ground, the round shield fallen beyond it
    let (sh2, el2, wr2) = (l.p(4.6, 0.0, 3.0), v(-10.6, -4.4, h + 1.4), v(-13.6, -2.4, h + 1.3));
    o.push(add(Cone(sh2, el2, 1.4, 1.2), 0.2));
    o.push(add(Cone(el2, wr2, 1.25, 0.95), 0.15));
    o.push(add(Ellipsoid(wr2 + (wr2 - el2).unit() * 1.0, v(1.0, 1.1, 0.8), M3::ID), 0.2));
    let (sc, rs) = (v(-16.2, 2.4, h + 1.35), rot(-12.0, 14.0, 0.0));
    let s = Local::new(sc, rs, 1.0);
    o.push(add(s.ell([0.0, 0.0, -0.35], [4.6, 4.6, 1.15]), 0.0));
    for i in 0..28 {
        let (t0, t1) = (2.0 * PI * i as f64 / 28.0, 2.0 * PI * (i as f64 + 1.0) / 28.0);
        o.push(add(s.cone([4.4 * t0.cos(), 4.4 * t0.sin(), 0.0], [4.4 * t1.cos(), 4.4 * t1.sin(), 0.0], 0.55, 0.55), 0.03));
    }
    o.push(add(s.ell([0.0, 0.0, 0.7], [1.35, 1.35, 0.95]), 0.08));
    for i in 0..8 {
        let t = 2.0 * PI * (i as f64 + 0.5) / 8.0;
        o.push(add(s.sphere([3.1 * t.cos(), 3.1 * t.sin(), 0.5], cfg.pick(0.36, 0.5)), 0.03));
    }
    // head: open helmet, face turned up and to the front, mouth wide
    let hz = (a + v(0.0, 0.0, 0.12)).unit();
    let hy = -(v(-0.1, -0.62, 0.8) - hz * v(-0.1, -0.62, 0.8).dot(hz)).unit();
    let p = Local::new(l.p(0.0, -0.2, 7.9) + v(0.0, 0.0, 0.35), M3([hy.cross(hz), hy, hz]), 1.05);
    o.push(add(p.ell([0.0, 0.2, 0.3], [2.1, 2.2, 2.3]), 0.2)); // skull and helmet
    o.push(add(p.ell([0.0, -0.5, -0.5], [1.55, 1.75, 1.9]), 0.15)); // face
    for i in 0..12 {
        // helmet rim over the brow
        let (t0, t1) = ((-105.0 + 210.0 * i as f64 / 12.0).to_radians(), (-105.0 + 210.0 * (i as f64 + 1.0) / 12.0).to_radians());
        let q = |t: f64| v(2.15 * t.sin(), 0.1 - 2.25 * t.cos(), 0.95 - 0.25 * (1.0 - t.cos()));
        o.push(add(p.cone(q(t0).0, q(t1).0, cfg.pick(0.36, 0.5), cfg.pick(0.36, 0.5)), 0.04));
    }
    o.push(add(p.cone([0.0, -1.6, 2.0], [0.0, 1.8, 2.3], 0.4, 0.45), 0.08)); // comb of the helmet
    o.push(add(p.cone([0.0, -2.1, 0.45], [0.0, -2.55, -0.35], 0.28, 0.42), 0.12)); // nose
    o.push(add(p.ell([0.0, -1.75, -1.95], [0.75, 0.6, 0.5]), 0.2)); // chin
    for sx in [-1.0, 1.0] {
        o.push(add(p.ell([sx * 0.95, -1.6, -0.55], [0.55, 0.45, 0.45]), 0.2)); // cheekbones
        o.push(sub(p.ell([sx * 0.72, -2.05, 0.2], [0.46, 0.35, 0.36]), 0.06));
        o.push(add(p.sphere([sx * 0.72, -1.72, 0.2], cfg.pick(0.3, 0.32)), 0.02));
    }
    o.push(sub(p.ell([0.0, -2.2, -1.2], [0.55, 0.75, 0.6]), 0.05));
    // the boots, still standing where the gaze met them
    let mut stumps = Vec::new();
    for (bx, by, top, yaw) in [(7.6, -15.2, 6.6, -8.0), (8.4, -10.4, 5.2, 12.0)] {
        let b = Local::new(v(bx, by, h), rot(0.0, 0.0, yaw), 1.0);
        o.push(add(b.cone([0.0, 0.0, 1.0], [-0.25, 0.0, top], 1.3, 1.75), 0.1));
        o.push(add(b.ell([1.5, 0.0, 0.75], [2.4, 1.25, 1.05]), 0.4));
        o.push(add(b.cuboid([1.0, 0.0, 0.2], [2.6, 1.35, 0.35], 0.2), 0.05));
        o.push(add(b.ell([-0.2, 0.0, top - 1.6], [1.95, 1.95, 0.5]), 0.05)); // turned-down cuff
        stumps.push(b.p(-0.25, 0.0, top + 1.0));
    }
    f.apply_ops(&o);
    // broken faces: jagged cuts at the boots and thighs, a crack over the breastplate
    let mut o = Vec::new();
    for c in stumps.iter().copied() {
        o.push(sub(Cuboid(c + v(0.0, 0.0, 1.0), v(3.4, 3.4, 1.5), 0.0, rot(rng.uniform(-16.0, 16.0), rng.uniform(8.0, 20.0), 0.0)), 0.0));
        for _ in 0..5 {
            o.push(sub(
                Cuboid(
                    c + v(rng.uniform(-1.3, 1.3), rng.uniform(-1.3, 1.3), -0.3),
                    v(0.75, 0.75, 0.8),
                    0.0,
                    rot(rng.uniform(-50.0, 50.0), rng.uniform(-50.0, 50.0), rng.uniform(-50.0, 50.0)),
                ),
                0.0,
            ));
        }
    }
    for (x, z) in [(-1.9, -8.1), (1.8, -7.3)] {
        o.push(sub(l.cuboid_r([x, 0.0, z - 0.9], [2.4, 3.0, 1.3], 0.0, rot(rng.uniform(-18.0, 18.0), rng.uniform(-18.0, 18.0), 0.0)), 0.0));
        for _ in 0..4 {
            o.push(sub(
                l.cuboid_r(
                    [x + rng.uniform(-1.2, 1.2), rng.uniform(-1.3, 1.0), z + 0.7],
                    [0.7, 0.7, 0.7],
                    0.0,
                    rot(rng.uniform(-50.0, 50.0), rng.uniform(-50.0, 50.0), rng.uniform(-50.0, 50.0)),
                ),
                0.0,
            ));
        }
    }
    f.apply_ops(&o);
    let mut o = Vec::new();
    for path in [
        vec![[-3.4, 0.2], [-2.3, -0.5], [-1.6, -1.5], [-0.4, -1.8], [0.7, -2.6], [1.9, -2.4]],
        vec![[-1.6, -1.5], [-1.9, -2.6], [-1.2, -3.3]],
        vec![[0.7, 4.0], [1.4, 2.9], [1.2, 1.7], [2.3, 0.6]],
    ] {
        let pts = path.iter().copied().map(|[x, z]| f.surface_point(l.p(x, 0.0, z), -rm.0[1], 6.0)).collect::<Vec<_>>();
        for (p0, p1) in pts.windows(2).map(|w| (w[0], w[1])) {
            if let (Some(p0), Some(p1)) = (p0, p1) {
                o.push(sub(Cone(p0, p1, cfg.pick(0.2, 0.28), cfg.pick(0.2, 0.28)), 0.03));
            }
        }
    }
    f.apply_ops(&o);
}

/// One wing raised high (sx = +1 left, -1 right). Returns (ops, arm points, membrane normal, finger tips).
fn wing(cfg: &Cfg, sx: f64, h: f64) -> (Vec<Op>, [V3; 3], V3, Vec<V3>) {
    let z = |x: f64, y: f64, zz: f64| v(sx * x, y, h + zz);
    let (sh, el, wr) = (z(3.4, 0.5, 23.6), z(8.2, 4.6, 29.2), z(12.2, 1.6, 36.4));
    let tips = vec![z(16.4, -4.2, 43.4), z(20.4, -0.4, 39.6), z(21.0, 4.8, 32.6), z(17.2, 9.4, 25.2)];
    let digits = tips
        .iter()
        .copied()
        .enumerate()
        .map(|(i, tp)| membrane::bezier(wr, (wr + tp) / 2.0 + v(0.0, 1.0, 0.9 - 0.25 * i as f64), tp))
        .collect::<Vec<_>>();
    let t = cfg.pick(1.0, 1.25);
    let hint = v(0.0, 1.0, -0.3);
    let mut bo = Vec::new();
    let arm = kobold::catmull(&[sh, (sh + el) * 0.5 + v(0.0, 0.1, 0.4), el, (el + wr) * 0.5 + v(0.0, 0.2, 0.2), wr], 7);
    let arm_r = |u: f64| {
        let base = if u < 0.5 { 2.1 - 1.95 * u } else { 1.125 - 0.45 * (u - 0.5) };
        base + 0.3 * cockatrice::bump(u, 0.5, 0.06) + 0.25 * cockatrice::bump(u, 1.0, 0.05) + 0.3 * cockatrice::bump(u, 0.66, 0.09)
    };
    cockatrice::seam(&mut bo, &arm, &arm_r, 0.8);
    cockatrice::seam(
        &mut bo,
        &kobold::catmull(&[wr, wr + v(sx * 0.2, -2.0, 1.3), wr + v(sx * 0.4, -3.1, 1.3), wr + v(sx * 0.5, -3.7, 0.4)], 6),
        &(|u: f64| 0.8 + (cfg.tip(0.16) - 0.8) * u.powf(1.3)),
        0.15,
    ); // thumb claw
    for (i, dg) in digits.iter().enumerate() {
        let r0 = 0.85 - 0.05 * i as f64;
        cockatrice::seam(
            &mut bo,
            &linspace(0.0, 1.03, 25).map(|u| dg(u)).collect::<Vec<_>>(),
            &(|u: f64| {
                cfg.r_haft(0.45).max(r0 * (1.0 - 0.5 * u))
                    + 0.14 * cockatrice::bump(u, 0.42, 0.045)
                    + 0.1 * cockatrice::bump(u, 0.74, 0.035)
            }),
            0.08,
        );
    }
    let mut ops = bo;
    ops.extend(membrane::membrane_ops(
        &membrane::polyline(&[sh, wr]),
        &membrane::polyline(&[sh, el, wr]),
        t,
        8,
        4,
        0.0,
        0.4,
        hint,
        true,
        0.04,
    ));
    for a in 0..3 {
        ops.extend(membrane::membrane_ops(&digits[a], &digits[a + 1], t, 14, 7, 0.24, 1.3, hint, false, 0.06));
    }
    ops.extend(membrane::membrane_ops(
        &membrane::polyline(&[sh, el, wr, tips[3]]),
        &membrane::polyline(&[sh, z(3.6, 4.6, 20.4), z(3.2, 8.6, 18.2)]),
        t,
        15,
        8,
        0.2,
        1.4,
        hint,
        false,
        0.06,
    ));
    let mut nrm = (el - sh).cross(tips[3] - sh).unit();
    if nrm.dot(hint) < 0.0 {
        nrm = -nrm;
    }
    (ops, [sh, el, wr], nrm, tips)
}

/// Thigh, tarsus and spur, then a foot whose toes settle on whatever lies under them. Returns the joints.
fn leg(cfg: &Cfg, f: &mut Field, h: f64, hip: V3, knee: V3, hock: V3, ankle: V3, yaw: f64) -> [V3; 4] {
    let mut ops = Vec::new();
    let mid = (hip + knee) * 0.5;
    let ax = (knee - hip).unit();
    ops.push(add(Ellipsoid(mid, v(2.7, 3.0, (knee - hip).len() / 2.0 + 2.3), frame(ax, UP)), 1.0));
    ops.push(add(Cone(knee, knee + (hock - knee) * 0.75, 2.6, 1.35), 1.0)); // drumstick
    let tp = kobold::catmull(&[knee + (hock - knee) * 0.6, hock, hock + (ankle - hock) * 0.5, ankle], 6);
    cockatrice::seam(
        &mut ops,
        &tp,
        &(|u: f64| 1.3 - 0.3 * u + 0.25 * cockatrice::bump(u, 0.3, 0.08) + 0.15 * cockatrice::bump(u, 1.0, 0.07)),
        0.3,
    );
    let dn = (ankle - hock).unit();
    let back = (v(0.0, 1.0, 0.0) - dn * dn[1]).unit();
    let s0 = hock + (ankle - hock) * 0.62 + back * 0.5;
    cockatrice::seam(
        &mut ops,
        &kobold::catmull(&[s0, s0 + back * 1.3 - dn * 0.1, s0 + back * 2.3 - dn * 0.8, s0 + back * 2.7 - dn * 1.9], 5),
        &(|u: f64| 0.72 + (cfg.tip(0.14) - 0.72) * u),
        0.12,
    ); // spur
    let probe = Field { d: f.d.clone(), ..*f }; // what the foot stands on
    let top = |p: V3| probe.surface_point(v(p[0], p[1], h + 0.3), v(0.0, 0.0, 1.0), ankle[2] - h + 0.6).map_or(h + 0.15, |q| q[2]);
    for (a, lens) in [(-34.0, &[2.0, 1.8][..]), (0.0, &[2.0, 1.8, 1.5][..]), (34.0, &[2.0, 1.8][..]), (178.0, &[1.7, 0.9][..])] {
        let ang = (-90.0 + a + yaw).to_radians();
        let d = v(ang.cos(), ang.sin(), 0.0);
        let (mut pts, mut p) = (vec![ankle], ankle);
        for l in lens {
            p = p + d * *l;
            p = v(p[0], p[1], (top(p) + 0.45).max(pts[pts.len() - 1][2] - 1.5));
            pts.push(p);
        }
        let c1 = p + d * 1.0 + v(0.0, 0.0, 0.35);
        let mut c2 = c1 + d * 0.9;
        c2.0[2] = (top(c2) + 0.05).max(c1[2] - 1.4);
        let line = kobold::catmull(&[pts.clone(), vec![c1, c2]].concat(), 6);
        let s = arclen(&line);
        let uj = (1..pts.len()).map(|i| s[6 * i] / s[s.len() - 1]).collect::<Vec<_>>();
        let uc = uj[uj.len() - 1];
        let toe_r = |u: f64| {
            if u <= uc {
                return 0.98 - 0.2 * u / uc + uj.iter().copied().map(|j| 0.14 * cockatrice::bump(u, j, 0.04)).sum::<f64>();
            }
            cfg.r_haft(0.72) + (cfg.tip(0.14) - cfg.r_haft(0.72)) * ((u - uc) / (1.0 - uc)).powf(0.9)
        };
        cockatrice::seam(&mut ops, &line, &toe_r, 0.1);
        for q in pts[1..].iter().copied() {
            ops.push(add(Ellipsoid(q - v(0.0, 0.0, 0.4), v(0.8, 0.85, 0.5), M3::ID), 0.15));
            // digital pad
        }
    }
    f.apply_ops(&ops);
    [hip, knee, hock, ankle]
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1115;
    let mut rng = Rng::new(seed);
    let dd = DIAM;
    let (_, top, r_top) = base_dims(dd);
    let h = cfg.vox(cfg.pick(0.16, 0.162));
    let mut f = Field::new(v(-r_top, -r_top, top - 0.7), v(r_top, r_top, top + 46.0), h);
    let tt = cfg.pick(0.85, 1.15);
    let vv = |x: f64, y: f64, z: f64| v(x, y, top + z);
    let (down, back) = (v(0.0, 0.0, -1.0), v(0.0, 1.0, 0.0));
    victim(cfg, &mut f, top, &mut rng);
    // ---- body, breast, neck, head
    let mut ops = Vec::new();
    let (rump, breast) = (vv(0.0, 9.2, 16.6), vv(0.0, -3.6, 22.0));
    ops.push(add(Ellipsoid(vv(0.0, 2.6, 19.4), v(5.2, 8.2, 5.6), rot(-24.0, 0.0, 0.0)), 0.0));
    ops.push(add(Ellipsoid(breast, v(4.7, 4.3, 5.2), rot(-12.0, 0.0, 0.0)), 1.4));
    ops.push(add(Ellipsoid(rump, v(3.6, 3.4, 3.4), M3::ID), 1.4));
    let neck = kobold::catmull(&[vv(0.0, -3.0, 23.6), vv(-0.1, -6.8, 27.6), vv(-0.3, -6.9, 31.8), vv(-0.6, -9.4, 35.2)], 6);
    cockatrice::seam(&mut ops, &neck, &(|u: f64| 4.0 - 2.0 * u.powf(0.8)), 1.2);
    let hc = vv(-0.8, -11.4, 36.0);
    let hd = v(-0.12, -1.0, -0.42).unit();
    let hs = v(0.0, 0.0, 1.0).cross(-hd).unit(); // the head's left
    let hs = if hs[0] > 0.0 { hs } else { -hs };
    let hu = hs.cross(-hd);
    let hu = if hu[2] > 0.0 { hu } else { -hu };
    let mut rh = M3([hs, hd, hu]);
    if hs.cross(hd).dot(hu) < 0.0 {
        rh.0[0] = -hs;
    }
    let ww = |x: f64, y: f64, z: f64| hc + hs * x + hd * y + hu * z;
    ops.push(add(Ellipsoid(hc, v(2.45, 3.1, 2.35), rh), 0.8));
    ops.push(add(Ellipsoid(ww(0.0, 1.7, -0.2), v(1.9, 1.9, 1.75), rh), 0.5));
    f.apply_ops(&ops);
    let legs = vec![
        leg(cfg, &mut f, top, vv(3.4, 2.6, 17.0), vv(4.4, 0.2, 13.4), vv(4.7, 5.6, 7.6), vv(4.9, 1.6, 1.4), 8.0),
        leg(cfg, &mut f, top, vv(-3.4, 1.2, 18.0), vv(-4.6, -3.8, 16.2), vv(-4.8, -2.2, 10.4), vv(-4.6, -8.6, 6.9), -6.0),
    ];
    // ---- serpent tail round the left side of the base
    let tail = kobold::catmull(
        &[
            vv(0.0, 9.4, 15.6),
            vv(0.8, 14.4, 10.4),
            vv(3.4, 18.2, 4.8),
            vv(8.2, 18.6, 2.3),
            vv(14.0, 14.6, 2.0),
            vv(17.9, 8.6, 1.9),
            vv(18.9, 1.6, 1.8),
            vv(18.0, -4.6, 1.9),
            vv(16.2, -8.8, 3.6),
            vv(16.4, -11.0, 7.4),
        ],
        8,
    );
    let n = tail.len();
    let rad = (0..n).map(|i| 3.3 - 2.55 * (i as f64 / (n as f64 - 1.0)).powf(0.85)).collect::<Vec<_>>();
    let mut ops = Vec::new();
    ops.push(add(Tube::new(&tail, &rad, false), 0.6));
    let tdir = (tail[tail.len() - 1] - tail[tail.len() - 3]).unit();
    cockatrice::blade(
        &mut ops,
        &[-0.5, 1.0, 2.6, 4.4].into_iter().map(|q| tail[tail.len() - 1] + tdir * q).collect::<Vec<_>>(),
        &[rad[rad.len() - 1], 1.9, 1.15, cfg.tip(0.18)],
        cfg.pick(0.95, 1.2),
        v(0.5, -1.0, 0.0).unit(),
        0.15,
    );
    f.apply_ops(&ops);
    let (mut ops, mut ridge) = (Vec::new(), Vec::new());
    let mut acc = 0.0;
    let (mut last, mut row) = (0.0, 0);
    for i in 3..n - 2 {
        acc += (tail[i] - tail[i - 1]).len();
        let w = (0.36 * rad[i]).max(cfg.pick(0.52, 0.62));
        let ax = (tail[i + 1] - tail[i - 1]).unit();
        let up = (v(0.0, 0.0, 1.0) - ax * ax[2]).unit();
        let pt = f.surface_point(tail[i], up, rad[i] + 1.5);
        if let Some(pt) = pt {
            ridge.push((pt, up, rad[i]));
        }
        if acc - last < 1.15 * w {
            continue;
        }
        (last, row) = (acc, row + 1);
        let M3([u, fv, _]) = frame(ax, UP);
        let m = 7usize.max((2.0 * PI * rad[i] / (1.55 * w)).round_ties_even() as usize);
        for j in 0..m {
            let an = 2.0 * PI * (j as f64 + 0.5 * (row % 2) as f64) / m as f64;
            let d = (u * an.cos() + fv * an.sin()).unit();
            let pt = f.surface_point(tail[i], d, rad[i] + 1.0);
            let Some(pt) = pt else {
                continue;
            };
            if pt[2] < top + 0.5 {
                continue;
            }
            cockatrice::plate(cfg, &mut ops, tt, pt, d, ax, 2.1 * w + 0.4, 0.55 * w, 0.95 * w, 0.08, 0.03, 0.45, 0.12);
        }
    }
    f.apply_ops(&ops);
    let mut ops = Vec::new();
    for i in (0..ridge.len() - 3).step_by(3) {
        // low spines on the ridge
        let (pt, up, r) = ridge[i];
        let ax = (ridge[i + 2].0 - pt).unit();
        ops.push(add(
            FlatCone::new(
                pt - up * 0.4,
                pt + up * (0.35 + 0.42 * r) + ax * (0.5 + 0.3 * r),
                0.5 + 0.22 * r,
                cfg.pick(0.3, 0.55),
                cfg.pick(0.8, 1.1),
                ax,
            )
            .rounded(0.25),
            0.12,
        ));
    }
    f.apply_ops(&ops);
    // ---- scutes on the tarsi
    if !cfg.fdm {
        let mut ops = Vec::new();
        for [_hip, _knee, hock, ankle] in legs.iter().copied() {
            let ax = (ankle - hock).unit();
            let fwd = ax.cross(v(1.0, 0.0, 0.0)).unit(); // front of the shank, also when it slants
            let sd = ax.cross(fwd);
            for t in linspace(0.06, 0.88, 9) {
                let o = hock + (ankle - hock) * t;
                let ring = linspace(-1.4, 1.4, 9)
                    .map(|a| f.surface_point(o, (fwd * a.cos() + sd * a.sin()).unit(), 1.9))
                    .flatten()
                    .collect::<Vec<_>>();
                for (p0, p1) in ring.windows(2).map(|w| (w[0], w[1])) {
                    if (p1 - p0).len() < 1.0 {
                        ops.push(sub(Cone(p0, p1, 0.17, 0.17), 0.04));
                    }
                }
            }
        }
        f.apply_ops(&ops);
    }
    // ---- contour feathers: rings about the body axis, lapping back toward the tail
    let mut ops = Vec::new();
    let (a0, a1) = (rump + v(0.0, 1.0, 0.0), breast + v(0.0, -0.8, 0.6));
    let axb = (a0 - a1).unit();
    let M3([u, fv, _]) = frame(axb, UP);
    let nr = if !cfg.fdm { 13 } else { 11 };
    for i in 0..nr {
        let o = a1 + (a0 - a1) * i as f64 / (nr as f64 - 1.0);
        let prev = f.surface_point(o, u, 9.0);
        let rr = prev.map_or(4.5, |prev| (prev - o).len());
        let m = (2.0 * PI * rr / cfg.pick(2.05, 2.4)).round_ties_even() as usize;
        for j in 0..m {
            let an = 2.0 * PI * (j as f64 + 0.5 * (i % 2) as f64) / m as f64 + rng.uniform(-0.03, 0.03);
            let d = u * an.cos() + fv * an.sin();
            let Some(pt) = f.surface_point(o, d, 8.0) else {
                continue;
            };
            let sc = rng.uniform(0.92, 1.08) * cfg.pick(1.0, 1.12);
            cockatrice::plate(
                cfg,
                &mut ops,
                tt,
                pt,
                cockatrice::grad(&f, pt),
                (axb + down * 0.35 + V3(std::array::from_fn(|_| rng.normal(0.0, 0.05)))).unit(),
                2.7 * sc,
                0.6 * sc,
                1.3 * sc,
                0.12,
                0.03,
                0.25,
                0.4,
            );
        }
    }
    // breast front: rows running down from the throat
    for (zi, z) in arange(17.4, 24.4, 1.25).enumerate() {
        for j in 0..9 {
            let an = (j as f64 - 4.0 + 0.5 * (zi % 2) as f64) * 0.32;
            let pt = f.surface_point(vv(0.0, -2.2, z), v(an.sin(), -an.cos(), 0.0), 8.0);
            if let Some(pt) = pt {
                let sc = rng.uniform(0.92, 1.08) * cfg.pick(1.0, 1.12);
                cockatrice::plate(
                    cfg,
                    &mut ops,
                    tt,
                    pt,
                    cockatrice::grad(&f, pt),
                    down + back * 0.25,
                    2.5 * sc,
                    0.6 * sc,
                    1.2 * sc,
                    0.12,
                    0.03,
                    0.25,
                    0.4,
                );
            }
        }
    }
    // thigh feathers, down to the hock
    for [hip, knee, hock, _] in legs.iter().copied() {
        let path = [
            vec![hip - (knee - hip) * 0.1, hip + (knee - hip) * 0.45, hip + (knee - hip) * 0.95],
            [0.2, 0.4, 0.58, 0.74].into_iter().map(|q| knee + (hock - knee) * q).collect::<Vec<_>>(),
        ]
        .concat();
        for (zi, o) in path.iter().copied().enumerate() {
            let ax = if zi > 2 { (hock - knee).unit() } else { ((hock - knee).unit() + (knee - hip).unit() * 0.4).unit() };
            let M3([uu, fv, _]) = frame(ax, UP);
            let m = if zi < 4 {
                11
            } else {
                if zi < 6 {
                    9
                } else {
                    7
                }
            };
            for j in 0..m {
                let an = 2.0 * PI * (j as f64 + 0.5 * (zi % 2) as f64) / m as f64;
                let d = uu * an.cos() + fv * an.sin();
                let pt = f.surface_point(o, d, 5.4);
                if let Some(pt) = pt {
                    if pt[0] * hip[0] > 0.0 {
                        let sc = cfg.pick(1.0, 1.1) * (if zi < 5 { 1.0 } else { 0.8 });
                        cockatrice::plate(
                            cfg,
                            &mut ops,
                            tt,
                            pt,
                            cockatrice::grad(&f, pt),
                            ax,
                            2.4 * sc,
                            0.55 * sc,
                            1.1 * sc,
                            0.1,
                            0.03,
                            0.25,
                            0.4,
                        );
                    }
                }
            }
        }
    }
    f.apply_ops(&ops);
    // ---- hackles: a mantle of long pointed feathers down the neck
    let mut ops = Vec::new();
    for i in (1..neck.len() - 1).step_by(2) {
        let q = i as f64 / (neck.len() as f64 - 1.0);
        let ax = (neck[i + 1] - neck[i - 1]).unit();
        let M3([u, fv, _]) = frame(ax, UP);
        let m = (19.0 - 5.0 * q).round_ties_even() as usize;
        for j in 0..m {
            let an = 2.0 * PI * (j as f64 + 0.5 * (i / 2 % 2) as f64) / m as f64;
            let d = u * an.cos() + fv * an.sin();
            let Some(pt) = f.surface_point(neck[i], d, 5.5) else {
                continue;
            };
            let nrm = cockatrice::grad(&f, pt);
            let fl = -ax + down * 0.25 + V3(std::array::from_fn(|_| rng.normal(0.0, 0.05)));
            let fl = (fl - nrm * fl.dot(nrm)).unit();
            let l = rng.uniform(4.2, 5.2) * (1.0 - 0.25 * q);
            let side = nrm.cross(fl);
            let wd = cfg.pick(0.72, 0.85) * (1.0 - 0.15 * q);
            let (c0, c1, c2) = (pt - fl * 0.8 - nrm * 0.45, pt + fl * l * 0.5 + nrm * 0.05, pt + fl * l * 0.88 + nrm * 0.28);
            ops.push(add(FlatCone::new(c0, c1, 0.6 * wd, wd, tt, side).rounded(0.25 * tt), 0.04));
            ops.push(add(FlatCone::new(c1, c2, wd, cfg.r_feature(0.26), tt, side).rounded(0.25 * tt), 0.03));
        }
    }
    f.apply_ops(&ops);
    // ---- sickle feathers over the root of the tail
    let mut ops = Vec::new();
    let root = rump + v(0.0, 0.8, 1.6);
    for (ax_, ay, az, w) in [
        (-2.6, 8.4, 9.2, 1.2),
        (-0.9, 10.4, 11.4, 1.35),
        (0.9, 9.8, 10.2, 1.3),
        (2.6, 8.0, 8.0, 1.2),
        (-3.2, 6.6, 5.2, 1.1),
        (3.2, 6.4, 4.6, 1.1),
        (-1.6, 7.4, 6.6, 1.15),
        (1.6, 7.2, 5.8, 1.15),
        (0.0, 6.6, 3.6, 1.1),
    ] {
        let path = kobold::catmull(
            &[root + v(ax_ * 0.35, -1.6, -0.6), root + v(ax_ * 0.8, ay * 0.5, az), root + v(ax_ * 1.35, ay, az * 0.42)],
            10,
        );
        let k = path.len();
        let ws = (0..k).map(|i| cfg.r_feature(w * (PI * 1.0f64.min(0.22 + 0.76 * i as f64 / (k as f64 - 1.0))).sin())).collect::<Vec<_>>();
        cockatrice::blade(&mut ops, &path, &ws, cfg.pick(0.9, 1.15), v(1.0, 0.0, -0.12 * ax_).unit(), 0.05);
    }
    f.apply_ops(&ops);
    // ---- wings with covert feathers over the arm
    for sx in [-1.0, 1.0] {
        let (wops, [sh, el, wr], nrm, tips) = wing(cfg, sx, top);
        f.apply_ops(&wops);
        let mut ops = Vec::new();
        let trail = (tips[3] - wr).unit();
        for (off, l, w, m, sh_) in [(1.7, 3.3, 0.95, 13, 0.5), (0.5, 2.5, 0.8, 14, 0.0)] {
            for j in 0..m {
                let t = 0.1 + 0.86 * (j as f64 + sh_) / m as f64;
                let pt = if t < 0.5 { sh + (el - sh) * t * 2.0 } else { el + (wr - el) * (t - 0.5) * 2.0 };
                let fl = (trail + down * 0.25).unit();
                for face in [1.0, -1.0] {
                    let s = f.surface_point(pt + fl * off, nrm * face, 3.0);
                    let q = s.unwrap_or(pt + fl * off + nrm * face * 0.4);
                    cockatrice::plate(cfg, &mut ops, tt, q, nrm * face, fl, l * (1.05 - 0.2 * t), 0.7 * w, w, 0.05, 0.03, 0.25, 0.35);
                }
            }
        }
        f.apply_ops(&ops);
    }
    // ---- head: hooked beak agape, tongue, brow, eyes, triple comb, wattles
    let mut ops = Vec::new();
    let upper = membrane::bezier(ww(0.0, 2.6, 0.45), ww(0.0, 5.6, 0.95), ww(0.0, 6.3, -1.75));
    let ax_r = linspace(0.0, 1.0, 15).map(|u| interp(u, &[0.0, 0.5, 0.85, 1.0], &[1.45, 1.0, 0.55, cfg.tip(0.2)])).collect::<Vec<_>>();
    let beak = linspace(0.0, 1.0, 15).map(&upper).collect::<Vec<_>>();
    for i in 0..14 {
        let (q0, q1, r0, r1) = (beak[i], beak[i + 1], ax_r[i], ax_r[i + 1]);
        ops.push(add(Cone(q0, q1, r0, r1), 0.1));
    }
    let ld = (hd - hu * 0.72).unit();
    let lb = ww(0.0, 1.9, -1.1);
    let lower = membrane::bezier(lb, lb + ld * 2.4 - hu * 0.15, lb + ld * 3.9 + hu * 0.55);
    cockatrice::seam(
        &mut ops,
        &linspace(0.0, 1.0, 9).map(|u| lower(u)).collect::<Vec<_>>(),
        &(|u: f64| 1.15 + (cfg.tip(0.3) - 1.15) * u.powf(1.2)),
        0.3,
    );
    let tg = kobold::catmull(&[ww(0.0, 2.2, -0.75), ww(0.0, 3.6, -1.35), ww(0.15, 4.7, -1.45), ww(0.3, 5.3, -1.0)], 5);
    cockatrice::seam(&mut ops, &tg, &(|u: f64| cfg.pick(0.5, 0.58) - 0.12 * u), 0.1);
    // comb: a tall serrated middle blade and a splayed, lower one on each side: a crown
    let tc = cfg.pick(0.95, 1.2);
    for (x, tilt, hm) in [(0.0, 0.0, 1.0), (1.35, 0.42, 0.62), (-1.35, -0.42, 0.62)] {
        let cu = (hu + hs * tilt).unit();
        let cn = cu.cross(hd).unit();
        let crown = membrane::bezier(ww(x * 0.7, 2.5, 1.35), ww(x, 0.4, 2.7 - 0.35 * x.abs()), ww(x * 0.9, -2.5, 1.35));
        cockatrice::blade(
            &mut ops,
            &linspace(0.0, 1.0, 8).map(|u| crown(u)).collect::<Vec<_>>(),
            &[0.7, 0.95, 1.05, 1.1, 1.05, 1.0, 0.9, 0.7],
            tc,
            cn,
            0.12,
        );
        for (_, t) in linspace(0.08, 0.95, 5).enumerate() {
            let b = crown(t) + cu * 0.2;
            let g = hm * (2.4 + 2.2 * (PI * (0.2 + 0.66 * t)).sin());
            let m1 = b + cu * g * 0.6 - hd * (0.15 + 0.5 * t);
            cockatrice::blade(&mut ops, &[b, m1, b + cu * g - hd * (0.3 + 1.3 * t)], &[0.68, 0.62, cfg.tip(0.2)], tc, cn, 0.08);
        }
    }
    let mut eyes = Vec::new();
    for sx in [-1.0, 1.0] {
        let rw = rh * rot(-10.0, sx * 8.0, 0.0);
        ops.push(add(Ellipsoid(ww(sx * 0.75, 1.9, -2.7), v(cfg.pick(0.6, 0.7), 0.85, 1.3), rw), 0.35)); // wattles
        ops.push(add(Ellipsoid(ww(sx * 0.9, 1.8, -4.1), v(cfg.pick(0.7, 0.75), 1.05, 1.15), rw), 0.5));
        ops.push(add(Ellipsoid(ww(sx * 2.15, -0.1, -1.0), v(0.45, 0.8, 0.8), rh), 0.2)); // earlobe
        let e = ww(sx * 1.75, 1.35, 0.55);
        eyes.push((sx, e));
        ops.push(sub(Sphere(e + hs * sx * 0.45 + hd * 0.2, 0.95), 0.15)); // socket
        ops.push(add(Sphere(e, 0.78), 0.03));
        ops.push(add(Cone(ww(sx * 2.25, -0.4, 1.75), ww(sx * 1.35, 2.9, 1.1), 0.5, 0.42), 0.15)); // scowling brow
        ops.push(add(Cone(ww(sx * 2.15, 0.2, -0.2), ww(sx * 1.5, 2.3, -0.3), 0.34, 0.32), 0.15)); // lower lid
        ops.push(sub(Ellipsoid(ww(sx * 0.95, 3.7, 0.95), v(0.35, 0.5, 0.24), rh), 0.06));
        // nostril
    }
    f.apply_ops(&ops);
    let mut ops = Vec::new();
    for (sx, e) in eyes.iter().copied() {
        let d = (hs * sx * 0.85 + hd * 0.5).unit();
        ops.push(sub(Ellipsoid(e + d * 0.82, v(0.3, 0.26, 0.42), rh), 0.03)); // pupil
    }
    f.apply_ops(&ops);
    // ---- loose stone about the base
    let n3 = Arc::new(Noise3::new(1.4, seed + 2));
    let mut ops = Vec::new();
    for (x, y, r) in [
        (3.6, -12.6, 1.0),
        (3.0, -15.6, 0.7),
        (4.6, -9.6, 0.8),
        (12.4, -16.0, 0.7),
        (-17.6, -9.6, 1.0),
        (-14.0, 9.0, 1.7),
        (-11.6, 11.4, 1.0),
        (-7.6, 16.6, 1.3),
        (10.8, 5.0, 1.2),
        (12.2, 2.6, 0.7),
        (-3.0, 20.0, 0.8),
        (-2.0, -19.6, 0.9),
        (2.6, -20.4, 0.6),
        (-9.4, 3.4, 0.7),
        (10.0, -4.6, 0.8),
    ] {
        let b = Cuboid(
            v(x, y, top + 0.3 * r),
            v(1.15 * r, 0.9 * r, 0.75 * r),
            0.25 * r,
            rot(rng.uniform(-25.0, 25.0), rng.uniform(-25.0, 25.0), rng.uniform(0.0, 180.0)),
        );
        ops.push(add(
            Displace(
                b,
                {
                    let n3 = n3.clone();
                    move |p: V3| 0.12 * n3.at(p)
                },
                0.12,
            ),
            0.1,
        ));
    }
    f.apply_ops(&ops);
    f.fill_voids();
    f.map(|p, d| d.max(top - 0.6 - p[2]));
    f.map(|p, d| d.max((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.25)));
    let base = textured_base(dd, Style::Earth, seed, cfg)?;
    let out = base.union(&f.to_solid()?);
    let tp = f.surface_point(hc, hu, 12.0);
    let fig_top = tp.map_or(out.bounding_box().map_or(0.0, |b| b.max()[2]) - top, |tp| tp[2] - top); // -> info
    let solid = out;
    Ok(Built { pieces: vec![("", solid)], info: vec![("fig_top", fig_top)] })
}

//! Yeti, Large, 50 mm base: a hulking, shaggy beast of the high glaciers, rearing up on a snowdrift to roar, one long
//! arm flung up with its claws spread and the other dragging low, its whole body hung with long, matted, frost-clotted
//! white fur, on a wind-scoured snowfield with ice rocks and a half-buried shield.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::bones::bone;
use crate::kits::common::largest;
use crate::kits::pose::{Pose, Sides, arm, leg, torso};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Ring, Sphere, add};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 50.0;
const SEED: u64 = 1051;

/// A broad, heavy paw: a thick palm pad, four short stout fingers and a thumb, thick hooked claws.
fn paw(cfg: &Cfg, f: &mut Field, wr: V3, fwd: V3, palm: V3, s: f64, spread: f64, curl: f64) {
    let fwd = fwd.unit();
    let pn = (palm - fwd * palm.dot(fwd)).unit();
    let sd = pn.cross(fwd);
    let c = wr + fwd * 1.3 * s;
    let m = M3([sd, pn, fwd]);
    f.add(Ellipsoid(c, v(1.35, 0.85, 1.25) * s, m), 0.5);
    let mut claws = Vec::new();
    for (_, x) in [-0.95, -0.32, 0.32, 0.95].into_iter().enumerate() {
        let a = (spread * x).to_radians();
        let d = (fwd * a.cos() + sd * a.sin()).unit();
        let k0 = c + sd * x * s + fwd * 0.9 * s;
        let cu = curl.to_radians();
        let k1 = k0 + (d * (cu * 0.5).cos() + pn * (cu * 0.5).sin()) * 0.9 * s;
        let k2 = k1 + (d * cu.cos() + pn * cu.sin()) * 0.7 * s;
        f.add(Cone(k0, k1, 0.48 * s, 0.42 * s), 0.15);
        f.add(Cone(k1, k2, 0.42 * s, 0.38 * s), 0.1);
        let cd = (d * (cu * 1.4).cos() + pn * (cu * 1.4).sin()).unit();
        claws.push((k2, cd));
    }
    let t0 = c - sd * 1.1 * s + fwd * 0.1 * s;
    let t1 = t0 - sd * 0.5 * s + fwd * 0.8 * s + pn * 0.4 * s;
    f.add(Cone(t0, t1, 0.5 * s, 0.4 * s), 0.15);
    claws.push((t1, (fwd + pn * 0.6).unit()));
    for &(q, cd) in &claws {
        // thick hooked claws
        let mm = q + cd * 0.7 * s;
        f.add(Cone(q, mm, 0.34 * s, 0.26 * s), 0.05);
        f.add(Cone(mm, mm + (cd + pn * 0.9).unit() * 0.55 * s, 0.26 * s, cfg.r_feature(0.3)), 0.04);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let d = DIAM;
    let (_, h, r_top) = base_dims(d);
    let hh = cfg.vox(0.15);
    let z = |z: f64| h + z;
    let mut rng = Rng::new(SEED);
    let pose = Pose {
        scale: 1.6,
        pelvis: v(0.0, 2.0, z(16.0)),
        pelvis_rot: v(6.0, 0.0, -6.0),
        chest_rot: v(14.0, 0.0, -12.0),
        head_rot: v(-30.0, 0.0, 10.0),
        span_mul: 1.25,
        head_scale: 1.0,
        leg_mul: 0.8,
        arm_mul: 1.3,
        ankle: Sides(v(-5.0, -3.0, z(2.6)), v(5.0, 5.0, z(2.6))),
        toe: Sides(v(-0.25, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        knee_pole: Sides(v(-0.4, -1.0, 0.0), v(0.4, -1.0, 0.0)),
        hand: Sides(v(-13.0, -6.0, z(44.0)), v(13.0, -7.0, z(9.0))),
        elbow_pole: Sides(v(-1.0, 0.4, -0.4), v(1.0, 0.6, 0.0)),
        ..Default::default()
    };
    let j = Pose::solve(&pose);
    let s = j.s;
    let rc = j.rc;
    let pc = |q: V3| j.chest + rc * (q * s);
    let mut ops = torso(&j, 0.4, 1.4);
    ops.push(add(Ellipsoid(pc(v(0.0, 0.9, 1.4)), v(4.6, 2.6, 2.6) * s, rc), 1.0)); // hunched shoulders
    ops.push(add(Ellipsoid(pc(v(0.0, -0.6, -1.0)), v(3.6, 2.6, 3.0) * s, rc), 1.0)); // deep chest and belly
    for sx in [-1.0, 1.0] {
        ops.extend(arm(&j, sx, 1.4, false));
        ops.extend(leg(&j, sx, 1.45));
        ops.push(add(Sphere(j.sh[sx] + v(0.0, 0.3, 0.4), 2.8), 0.9));
        let (an, tf) = (j.ankle[sx], j.toe[sx]);
        let sd = tf.cross(v(0.0, 0.0, 1.0));
        let fc = v(an[0], an[1], z(1.0)) + tf * 1.8;
        ops.push(add(Cone(an + v(0.0, 0.0, 0.8), fc, 2.2, 1.9), 0.6));
        ops.push(add(Ellipsoid(fc + tf * 0.9, v(2.4, 1.3, 2.8), M3([sd, v(0.0, 0.0, 1.0), tf])), 0.6));
        for a in [-1.2, -0.4, 0.4, 1.2] {
            // stubby clawed toes
            let q = fc + tf * 3.3 + sd * a * 1.2;
            ops.push(add(Sphere(q + v(0.0, 0.0, -0.2), 0.75), 0.3));
            ops.push(add(Cone(q + tf * 0.4, q + tf * 1.4 + v(0.0, 0.0, -0.6), 0.45, cfg.r_feature(0.3)), 0.06));
        }
    }
    // head: low and heavy, a bare flat face
    let rh = j.rh;
    let hc = j.head;
    let p = |q: V3| hc + rh * (q * s);
    ops.extend([
        add(Ellipsoid(p(v(0.0, 0.4, 0.3)), v(2.2, 2.2, 2.1) * s, rh), 0.8),
        add(Ellipsoid(p(v(0.0, -1.4, -0.7)), v(1.9, 1.3, 1.4) * s, rh), 0.6),
        add(Ellipsoid(p(v(0.0, -1.0, -2.55)), v(1.6, 1.3, 0.8) * s, rh), 0.5),
        add(Cone(j.neck - v(0.0, 0.0, 1.0), p(v(0.0, 0.4, -0.8)), 2.4 * s * 0.8, 1.8 * s * 0.8), 1.0),
    ]);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, z(56.0)), hh);
    f.apply_ops(&ops);
    // shaggy coat
    let (n1, n2) = (Noise3::new(1.2, SEED), Noise3::new(0.5, SEED + 1));
    f.map(|p, d| if d.abs() < 0.8 { d - 0.16 * n1.at(p).abs() + 0.05 * n2.at(p) } else { d });
    // long, layered, combed fur strands lying along the body, frost clumps at many tips
    let wind = v(0.15, 0.6, 0.0);
    let (sr0, st) = (cfg.pick(0.6, 0.65), cfg.pick(0.5, 0.6)); // strand half-width, half-thickness
    let mut anchors =
        vec![(j.chest, 60, 9.0), (j.pelvis, 32, 8.0), (j.head + j.rh * v(0.0, 1.2, 0.6) * j.s, 18, 6.0), (pc(v(0.0, 1.5, 0.5)), 40, 9.0)];
    for sx in [-1.0, 1.0] {
        anchors.extend([
            ((j.sh[sx] + j.elbow[sx]) / 2.0, 20, 5.0),
            ((j.elbow[sx] + j.wrist[sx]) / 2.0, 20, 5.0),
            ((j.hip[sx] + j.knee[sx]) / 2.0, 24, 5.0),
            ((j.knee[sx] + j.ankle[sx]) / 2.0, 18, 4.0),
            (j.sh[sx], 12, 5.0),
        ]);
    }
    let mut tips = Vec::new();
    for &(o, n, tm) in &anchors {
        for _ in 0..n {
            let dd = rng.normal3(0.0, 1.0).zip(v(1.0, 1.0, 0.6), |a, b| a * b).unit();
            let Some(tp) = f.surface_point(o, dd, tm) else {
                continue;
            };
            if tp[2] < z(3.0) {
                continue;
            }
            let ln = rng.uniform(3.0, 5.6);
            let fall = v(0.0, 0.0, -1.0) + wind + rng.normal3(0.0, 1.0) * 0.15;
            let fall = fall - dd * fall.dot(dd);
            if fall.len() < 0.4 {
                // on top of a surface: no way down, skip
                continue;
            }
            let fall = fall.unit(); // along the surface, downward
            if fall[2] > -0.25 {
                continue;
            }
            let Some(m0) = f.surface_point(o, tp + fall * ln * 0.5 - o, tm + 4.0) else {
                continue;
            };
            let e0 = f.surface_point(o, m0 + fall * ln * 0.5 - o, tm + 6.0);
            let mut end = m0 + fall * ln * 0.5;
            if let Some(e0) = e0.filter(|e| (*e - end).len() < 1.2) {
                end = e0 + dd * 0.25; // the tip lies on the coat below
            }
            if end[2] < z(1.0) {
                continue;
            }
            let (p0, p1, p2) = (tp + dd * 0.05, m0 + dd * 0.2, end);
            let q = linspace(0.0, 1.0, 6).map(|t| p0 * (1.0 - t).powi(2) + p1 * (2.0 * (1.0 - t) * t) + p2 * (t * t)).collect::<Vec<_>>();
            for i in 0..5 {
                // a soft, flat, combed lock lying along the coat, tapering to its tip
                let (a0, a1) = (q[i], q[i + 1]);
                let zz = (a1 - a0).unit();
                let yy = (dd - zz * dd.dot(zz)).unit();
                let w = sr0 * 1.5 * (1.0 - 0.12 * i as f64);
                f.add(Ellipsoid((a0 + a1) / 2.0, v(w, st, (a1 - a0).len() * 0.75 + 0.1), M3([yy.cross(zz), yy, zz])), 0.22);
            }
            tips.push((end, fall));
        }
    }
    for &(end, fall) in tips.iter().step_by(5) {
        // frost clotted on some strand tips
        f.add(Ellipsoid(end - fall * 0.2, v(0.6, 0.45, 0.8), fz(fall)), 0.2);
    }
    for sx in [-1.0, 1.0] {
        let (wr, el) = (j.wrist[sx], j.elbow[sx]);
        paw(
            cfg,
            &mut f,
            wr,
            j.hand[sx] - el,
            if sx < 0.0 { v(0.3, -1.0, 0.2) } else { v(-1.0, 0.0, -0.3) },
            s * 1.15,
            if sx < 0.0 { 30.0 } else { 18.0 },
            if sx < 0.0 { 25.0 } else { 30.0 },
        );
    }
    // face: heavy brow, small deep eyes, flat nose, a wide roaring gape with big fangs and a tongue
    let e = |q: V3, rr: V3| Ellipsoid(p(q), rr * s, rh);
    f.add(e(v(0.0, -2.2, 0.55), v(1.7, 0.5, 0.42)), 0.3); // heavy brow
    for sx in [-1.0, 1.0] {
        f.sub(Sphere(p(v(sx * 0.66, -2.55, 0.0)), 0.6), 0.12); // deep-set eyes
        f.add(Sphere(p(v(sx * 0.66, -2.2, 0.0)), cfg.r_feature(0.38)), 0.04);
        f.sub(Sphere(p(v(sx * 0.35, -3.0, -0.72)), 0.32), 0.05); // nostrils
    }
    f.add(e(v(0.0, -2.75, -0.6), v(0.75, 0.42, 0.4)), 0.2); // broad flat nose
    f.sub(e(v(0.0, -2.55, -1.8), v(1.4, 1.2, 0.9)), 0.15); // wide gaping mouth
    f.add(e(v(0.0, -2.0, -2.4), v(0.8, 1.0, 0.3)), 0.15); // the tongue on the mouth floor
    f.sub(Cone(p(v(0.0, -2.7, -2.2)), p(v(0.0, -1.4, -2.2)), 0.1, 0.1), 0.04); // its groove
    let fr = cfg.pick(0.5, 0.6);
    for sx in [-1.0, 1.0] {
        f.add(Cone(p(v(sx * 0.9, -2.75, -1.1)), p(v(sx * 0.85, -2.85, -1.85)), cfg.r_feature(fr), cfg.r_feature(0.3)), 0.05); // upper fangs
        f.add(Cone(p(v(sx * 0.8, -2.65, -2.65)), p(v(sx * 0.76, -2.8, -2.0)), cfg.r_feature(fr * 0.9), cfg.r_feature(0.3)), 0.05); // lower fangs
        for jj in 0..2 {
            let x = sx * (0.38 - 0.2 * jj as f64);
            f.add(Cone(p(v(x, -2.85, -1.1)), p(v(x, -2.9, -1.4)), cfg.r_feature(0.32), cfg.r_feature(0.3)), 0.03); // incisors
        }
    }
    // icicles hanging from the fur of the arms and chin
    for (o, nn) in [(j.elbow[-1.0], 4), (j.elbow[1.0], 4), ((j.elbow[1.0] + j.wrist[1.0]) / 2.0, 3), (p(v(0.0, -1.0, -3.0)), 3)] {
        for _ in 0..nn {
            let dv = v(rng.normal(0.0, 1.0) * 0.4, rng.normal(0.0, 1.0) * 0.4, -1.0).unit();
            if let Some(tp) = f.surface_point(o, dv, 6.0).filter(|q| q[2] > z(5.0)) {
                let ln = rng.uniform(1.2, 2.2);
                f.add(Cone(tp + v(0.0, 0.0, 0.3), tp - v(0.0, 0.0, ln), cfg.pick(0.45, 0.55), cfg.r_feature(0.3)), 0.08);
            }
        }
    }
    f.map(|p, d| d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.3)));
    let tp = f.surface_point(hc, v(0.0, 0.0, 1.0), 6.0);
    let head_top = tp.map_or(j.crown[2] - h, |q| q[2] - h);
    let m_fig = largest(f.to_solid()?);
    // snowfield: a snow sheet with drifts carved into sastrugi, footprints, an ice patch with cracks,
    // ice rocks, a half-buried shield and bones
    let mut ground = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, z(7.0)), cfg.vox(0.12));
    let nz = Noise2::new(2.2, SEED + 3);
    ground.map(|p, _| (p[2] - z(0.55) - 0.15 * nz.at(p[0], p[1])).max(p[0].hypot(p[1]) - (r_top - 1.0)));
    let wd = v(0.35, 1.0, 0.0).unit(); // the wind
    let wsd = v(-wd[1], wd[0], 0.0);
    let mw = M3([wsd, wd, v(0.0, 0.0, 1.0)]);
    for (c, rr_) in [((-12.0, -10.0), 4.0), ((12.0, 10.0), 4.6), ((-14.0, 8.0), 3.4), ((6.0, -16.0), 3.0)] {
        let cc = v(c.0, c.1, z(-0.4));
        ground.add(Ellipsoid(cc, v(rr_ * 0.8, rr_ * 1.5, 1.9), mw), 0.8); // drift, long along the wind
        for jj in 0..3 {
            // sastrugi: sharp wind-carved ridges with a scooped lee face
            let q = cc + wsd * (jj as f64 - 1.0) * rr_ * 0.45 + wd * rr_ * 0.2 * jj as f64 + v(0.0, 0.0, 1.4 - 0.2 * jj as f64);
            ground.add(Ellipsoid(q, v(0.55, rr_ * 0.9, 0.9), mw), 0.4);
            ground.sub(Ellipsoid(q + wd * rr_ * 0.55 + wsd * 0.6 + v(0.0, 0.0, 0.6), v(0.7, rr_ * 0.55, 0.9), mw), 0.25);
        }
    }
    for (fx, fy, yaw) in [(-4.5, 10.5, -10.0f64), (5.5, 16.5, 5.0), (-3.0, 20.0, -5.0)] {
        // its footprints behind it
        let rz = rot(0.0, 0.0, yaw);
        ground.add(Ellipsoid(v(fx, fy, z(0.5)), v(2.6, 3.6, 0.5), rz), 0.4); // snow pushed up round it
        ground.sub(Ellipsoid(v(fx, fy + 0.4, z(1.05)), v(1.9, 2.6, 0.75), rz), 0.2);
        for x in [-1.1, -0.37, 0.37, 1.1] {
            ground.sub(Sphere(v(fx, fy, z(0.95)) + rz * v(x, -2.5, 0.0), 0.6), 0.15); // toe dents
        }
    }
    let ic = [-3.0, -14.0];
    ground.sub(Ellipsoid(v(ic[0], ic[1], z(0.8)), v(6.0, 3.6, 0.55), M3::ID), 0.5); // a scoured patch of bare ice
    let cw = cfg.pick(0.22, 0.42);
    for _ in 0..6 {
        // cracks in the ice
        let mut a = rng.uniform(0.0, 2.0 * PI);
        let mut p0 = v(ic[0] + rng.normal(0.0, 1.0) * 0.8, ic[1] + rng.normal(0.0, 1.0) * 0.8, z(0.15));
        for _ in 0..4 {
            a += rng.uniform(-0.5, 0.5);
            let p1 = p0 + v(a.cos() * 1.4, a.sin() * 0.9, 0.0);
            ground.sub(Cone(p0, p1, cw, cw * 0.8), 0.03);
            p0 = p1;
        }
    }
    for c in [(16.0, -6.0), (-6.0, 16.0)] {
        ground.add(Ellipsoid(v(c.0, c.1, z(0.6)), v(2.6, 2.0, 2.2), M3::ID), 0.3);
        ground.add(Ellipsoid(v(c.0 + 1.6, c.1 + 0.8, z(0.2)), v(1.5, 1.2, 1.4), M3::ID), 0.2);
    }
    let sc = v(-17.0, -2.0, z(1.0));
    let rsh = rot(55.0, 0.0, 0.0);
    let nsh = rsh * v(0.0, 0.0, 1.0);
    ground.add(Ellipsoid(sc, v(3.3, 3.3, 0.55), rsh), 0.1); // a round shield, tilted into the snow
    ground.add(Ring(sc + nsh * 0.35, nsh.unit(), 3.05, 0.42), 0.08); // iron rim
    ground.add(Sphere(sc + nsh * 0.5, 0.95), 0.15); // boss
    for ang in [0.0, PI / 2.0] {
        // crossed iron bands
        let dv = rsh * v(ang.cos(), ang.sin(), 0.0);
        ground.add(Cone(sc + nsh * 0.5 - dv * 2.9, sc + nsh * 0.5 + dv * 2.9, 0.3, 0.3), 0.06);
    }
    for x in [-1.6, -0.6, 0.6, 1.6] {
        // plank seams
        let dv = rsh * v(0.0, 1.0, 0.0);
        let q = sc + rsh * v(x, 0.0, 0.55);
        ground.sub(Cone(q - dv * 2.6, q + dv * 2.6, 0.12, 0.12), 0.03);
    }
    ground.apply_ops(&bone(cfg, v(3.0, 15.0, z(0.6)), v(9.0, 17.0, z(0.6)), 0.7, 1.1));
    ground.map(|p, d| d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.4)));
    let base = textured_base(d, Style::Rocky, SEED, cfg)?;
    let m = base.union(&ground.to_solid()?).union(&m_fig);
    Ok(Built { info: vec![("head_top", head_top)], ..m.into() })
}

fn fz(z: V3) -> M3 {
    let z = z.unit();
    let x = (if z[2].abs() < 0.9 { v(0.3, 0.1, 1.0) } else { v(1.0, 0.0, 0.0) }).cross(z).unit();
    M3([x, z.cross(x), z])
}

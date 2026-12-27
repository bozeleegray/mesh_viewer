//! Ahool, Large, 50 mm base: the giant bat cryptid of the Javan rainforest, a huge grey bat with a monkey-like face,
//! said to have a three-metre wingspan and to cry "ahOOOL" as it swoops over the rivers. It hunches on a branch over a
//! jungle river with its vast wings half spread, shrieking, a fish it has just snatched from the water in one foot.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, v};
use crate::kits::common::{arange, crust};
use crate::kits::pose::{Pose, Sides, leg, torso};
use crate::kits::wing::bony_wing;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Sphere, Tube, add};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 50.0;
const SEED: u64 = 1927;

/// A pointed jungle leaf with a sunken midrib, growing from `stem` towards `out`.
fn leaf(cfg: &Cfg, f: &mut Field, stem: V3, out: V3, size: f64) {
    let u = out.unit();
    let vv = u.cross(v(0.0, -1.0, 0.2)).unit();
    let r = M3([u, vv, u.cross(vv)]);
    let c = stem + u * size * 0.55;
    f.add(Ellipsoid(c, v(size * 0.6, size * 0.34, cfg.r_feature(0.32)), r), 0.08);
    f.add(Cone(c + u * size * 0.35, c + u * size * 0.85, cfg.r_feature(0.28), cfg.r_feature(0.2)), 0.12); // drip tip
    if !cfg.fdm {
        // the groove would leave the leaf too thin for FDM
        f.sub(Tube::new(&[c - u * size * 0.35 + r.0[2] * 0.36, c + u * size * 0.45 + r.0[2] * 0.36], &[0.16, 0.12], false), 0.03);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let d = DIAM;
    let (_, h, r_top) = base_dims(d);
    let hh = cfg.vox(cfg.pick(0.115, 0.118));
    let mut rng = Rng::new(SEED);
    let br = h + 9.0; // branch top under the feet
    let z = |z: f64| br + z;
    let pose = Pose {
        scale: 1.0,
        pelvis: v(0.0, 0.8, z(5.0)),
        pelvis_rot: v(20.0, 0.0, 0.0),
        chest_rot: v(14.0, 0.0, 0.0),
        head_rot: v(-26.0, 0.0, 12.0),
        span_mul: 1.0,
        head_scale: 1.0,
        arm_mul: 1.0,
        leg_mul: 0.6,
        ankle: Sides(v(-2.0, 0.2, z(0.9)), v(2.7, -3.1, z(-0.2))),
        knee_pole: Sides(v(-0.4, -1.0, 0.0), v(0.4, -1.0, 0.0)),
        hand: Sides(v(-4.0, 0.0, z(10.0)), v(4.0, 0.0, z(10.0))),
        ..Default::default()
    };
    let j = Pose::solve(&pose);
    let (s, rc) = (j.s, j.rc);
    let mut ops = torso(&j, 0.4, 1.05);
    for sx in [-1.0, 1.0] {
        ops.extend(leg(&j, sx, 1.1));
    }
    let an = j.ankle[-1.0]; // right foot: toes curled over the branch
    let ft = v(an[0], an[1] - 0.6, z(0.4));
    ops.push(add(Ellipsoid(ft, v(0.9, 1.2, 0.5), M3::ID), 0.3));
    for o in [-0.5, 0.0, 0.5] {
        let c0 = ft + v(o, -1.0, 0.0);
        ops.push(add(
            Tube::new(&[c0, c0 + v(o * 0.3, -0.6, -0.6), c0 + v(o * 0.3, -0.2, -1.4)], &[0.4, 0.34, cfg.r_feature(0.2)], false),
            0.05,
        ));
    }
    let pc = |q: V3| j.chest + rc * (q * s);
    let t_mem = cfg.pick(0.85, 1.1);
    for sx in [-1.0, 1.0] {
        ops.extend(bony_wing(cfg, sx, pc(v(sx * 2.4, 0.6, 2.0)), t_mem));
    }
    // head: big flat monkey face, thrown open in a shriek
    let (hc, rh) = (j.head, j.rh);
    let k = 1.3; // oversized head, so the face reads at table distance
    let hc = hc + v(0.0, -0.3, 0.7);
    let p = |q: V3| hc + rh * (q * k);
    let e = |q: V3, rr: V3, kk: f64| add(Ellipsoid(p(q), rr * k, rh), kk);
    ops.extend([
        e(v(0.0, 0.3, 0.3), v(2.3, 2.1, 2.1), 0.6),
        e(v(0.0, -1.1, -0.1), v(1.95, 1.0, 1.35), 0.5),
        e(v(0.0, -1.55, -0.55), v(1.15, 0.8, 0.7), 0.25),
        e(v(0.0, -0.95, -2.45), v(1.25, 1.15, 0.55), 0.25),
    ]); // skull
    for sx in [-1.0, 1.0] {
        ops.push(e(v(sx * 1.25, -0.9, -1.5), v(0.55, 0.75, 1.2), 0.3)); // cheeks joining the jaw
    }
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, z(26.0)), hh);
    f.apply_ops(&ops);
    let fur = crust(SEED, 0.1, 0.0, 0.55);
    f.map(|p, d| if d.abs() < 0.4 && p[0].abs() < 5.0 { d + fur(p) } else { d });
    // a lock of fur: from the skin along `aim` it lies down towards `sweep`
    let tuft = |f: &mut Field, origin: V3, aim: V3, sweep: V3, length: f64, rr: f64| {
        let Some(q) = f.surface_point(origin, aim.unit(), 7.0) else {
            return;
        };
        let out = aim.unit();
        let dd = (sweep.unit() + out * 0.1).unit();
        f.add(Cone(q - out * rr * 0.7, q + dd * length + out * 0.05, rr, cfg.r_feature(0.22)), cfg.pick(0.2, 0.45)); // flat, tapering lock
    };
    // shaggy coat: rows of locks down the trunk and thighs, and a ruff round the neck
    for (row, zz) in linspace(-3.6, 1.8, 7).enumerate() {
        let c = j.chest + rc * v(0.0, 0.2, zz);
        for a in arange(0.0, 2.0 * PI, PI / 9.0).map(|t| t + row as f64 * 0.17) {
            let aim = v(a.cos(), a.sin(), rng.uniform(-0.1, 0.1));
            tuft(&mut f, c, aim, v(0.0, 0.0, -1.0), rng.uniform(1.1, 1.7), 0.48);
        }
    }
    for sx in [-1.0, 1.0] {
        let mid = (j.hip[sx] + j.knee[sx]) / 2.0;
        for a in arange(0.0, 2.0 * PI, PI / 4.0) {
            tuft(&mut f, mid, v(a.cos(), 0.3, a.sin()), v(0.0, 0.3, -1.0), 1.1, 0.4);
        }
    }
    for a in arange(0.0, 2.0 * PI, PI / 10.0) {
        let aim = v(a.cos(), a.sin(), -0.35);
        tuft(&mut f, j.neck + v(0.0, 0.0, 0.3), aim, v(a.cos() * 0.5, a.sin() * 0.5, -1.0), 1.8, 0.55);
    }
    for (x, y) in [(-0.7, -0.6), (0.0, -0.8), (0.7, -0.6), (-0.4, 0.4), (0.4, 0.4)] {
        // ragged tuft on the crown
        tuft(&mut f, p(v(0.0, 0.3, 0.3)), v(x, y * 0.6, 1.3), v(x * 0.6, 0.8, 0.35), 0.8, 0.45);
    }
    // open mouth with a tongue and four fangs
    f.sub(Ellipsoid(p(v(0.0, -2.0, -1.5)), v(1.1, 1.25, 0.95) * k, rh), 0.08);
    f.add(Ellipsoid(p(v(0.0, -1.45, -2.15)), v(0.45, 0.8, 0.22) * k, rh), 0.08); // tongue
    for sx in [-1.0, 1.0] {
        f.add(Cone(p(v(sx * 0.68, -2.05, -0.65)), p(v(sx * 0.64, -2.15, -1.25)), cfg.r_feature(0.28), cfg.r_feature(0.16)), 0.02); // upper fangs
        f.add(Cone(p(v(sx * 0.55, -1.9, -2.4)), p(v(sx * 0.53, -2.05, -1.95)), cfg.r_feature(0.24), cfg.r_feature(0.16)), 0.02); // lower fangs
        let ec = p(v(sx * 0.82, -1.95, 0.35));
        f.sub(Sphere(ec, 0.72), 0.08);
        f.add(Sphere(ec + rh * v(0.0, 0.2, 0.0), 0.6), 0.03); // big dark eyes
        f.sub(Sphere(ec + rh * v(-sx * 0.05, -0.5, 0.02), 0.22), 0.02); // pupils
        f.add(
            Tube::new(
                &[p(v(sx * 0.12, -1.95, 0.8)), p(v(sx * 0.85, -2.05, 1.08)), p(v(sx * 1.55, -1.45, 0.85))],
                &[0.34, 0.36, 0.26],
                false,
            ),
            0.15,
        ); // scowling brow
        // tall pointed ears with a hollow
        let (e0, e1, e2) = (p(v(sx * 1.55, 0.3, 1.1)), p(v(sx * 2.35, 0.4, 2.2)), p(v(sx * 2.65, 0.6, 3.4)));
        f.add(Tube::new(&[e0, e1, e2], &[0.95, 0.7, cfg.r_feature(0.22)], false), 0.2);
        f.sub(Ellipsoid(e1 + rh * v(-sx * 0.1, -0.7, 0.05), v(0.34, 0.42, 0.85), rh), 0.08);
    }
    f.add(Ellipsoid(p(v(0.0, -2.3, -0.4)), v(0.5, 0.3, 0.3) * k, rh), 0.1); // squashed nose
    for sx in [-1.0, 1.0] {
        f.sub(Sphere(p(v(sx * 0.22, -2.55, -0.42)), 0.2), 0.02); // nostrils
    }
    // the jungle branch (part of the field), rising from the base edge and arching over the stream
    let rn = Arc::new(crust(SEED + 3, 0.2, 0.06, 1.0));
    let bark = || {
        let rn = rn.clone();
        move |p| rn(p)
    };
    let br_ = [v(14.0, 12.0, h - 0.4), v(11.0, 8.0, h + 6.0), v(5.0, 2.0, br - 0.6), v(-4.0, -0.6, br - 0.8), v(-11.0, -2.0, br - 2.0)];
    f.add(Displace(Tube::new(&br_, &[2.4, 1.8, 1.3, 1.0, 0.7], false), bark(), 0.2), 0.3);
    f.add(Displace(Ellipsoid(v(14.0, 12.0, h + 1.0), v(3.2, 2.8, 2.2), M3::ID), bark(), 0.25), 0.6); // root flare
    for (u0, u1, sag) in [(0.05, 0.3, 3.4), (0.55, 0.95, 3.0)] {
        // lianas looped under the branch, in leaf
        let q0 = if sag > 3.2 { br_[1] + (br_[2] - br_[1]) * u0 } else { br_[3] + (br_[4] - br_[3]) * u0 * 0.5 };
        let q1 = if sag > 3.2 { br_[1] + (br_[2] - br_[1]) * u1 } else { br_[3] + (br_[4] - br_[3]) * u1 };
        let pts = linspace(0.0, 1.0, 11).map(|t| q0 + (q1 - q0) * t + v(0.0, 0.5, -sag * (PI * t).sin())).collect::<Vec<_>>();
        f.add(Tube::new(&pts, &[cfg.r_feature(0.36); 11], false), 0.1);
        for (i, q) in pts[..10].iter().copied().skip(2).step_by(2).enumerate() {
            leaf(cfg, &mut f, q, v(0.5 * if i % 2 == 0 { 1.0 } else { -1.0 }, -0.6, -0.7), 1.9);
        }
    }
    let turns = linspace(0.0, 1.0, 40).collect::<Vec<f64>>(); // a creeper wound round the thick end of the branch
    let axis = (br_[2] - br_[1]).unit();
    let e1 = axis.cross(v(0.0, 0.0, 1.0)).unit();
    let e2 = axis.cross(e1);
    let coil = turns
        .iter()
        .map(|&t| br_[1] + (br_[2] - br_[1]) * t + (e1 * (t * 15.0).cos() + e2 * (t * 15.0).sin()) * (1.95 - 0.5 * t))
        .collect::<Vec<_>>();
    f.add(Tube::new(&coil, &vec![cfg.r_feature(0.34); coil.len()], false), 0.08);
    for i in [8, 19, 24] {
        leaf(cfg, &mut f, coil[i], coil[i] - (br_[1] + (br_[2] - br_[1]) * turns[i]) + v(0.0, -0.8, -1.6), 2.0);
    }
    // the catch: a river carp clutched in the left foot, still joined to the water by its splash
    let ww = h + 0.9; // water level
    let body = [
        v(-2.4, -4.2, h + 7.9),
        v(-0.9, -4.6, h + 7.5),
        v(1.3, -4.8, h + 6.7),
        v(3.6, -4.8, h + 6.0),
        v(5.4, -4.6, h + 4.9),
        v(6.2, -4.5, h + 3.7),
    ];
    f.add(Tube::new(&body, &[0.55, 1.35, 1.6, 1.25, 0.75, 0.45], false), 0.08);
    f.add(Ellipsoid(body[2] + v(0.0, 0.0, -0.4), v(2.4, 1.2, 1.9), M3::ID), 0.5); // deep carp belly
    for tip in [v(8.9, -4.5, h + 4.4), v(6.9, -4.5, h + 1.4)] {
        // broad forked tail
        f.add(Tube::new(&[body[4], (body[5] + tip) / 2.0, tip], &[0.6, 0.75, cfg.r_feature(0.24)], false), 0.2);
    }
    f.add(
        Tube::new(
            &[body[2] + v(-0.4, 0.0, 1.4), body[2] + v(1.2, 0.0, 2.3), body[3] + v(0.6, 0.0, 1.0)],
            &[0.4, cfg.r_feature(0.3), 0.36],
            false,
        ),
        0.3,
    ); // dorsal fin
    f.add(Cone(body[1] + v(0.7, -1.1, -0.6), body[1] + v(1.9, -1.7, -1.9), 0.45, cfg.r_feature(0.22)), 0.15); // pectoral fin
    let ec = body[1] + v(-0.5, -1.15, 0.45);
    f.sub(Sphere(ec, 0.6), 0.05);
    f.add(Sphere(ec + v(0.0, 0.1, 0.0), 0.43), 0.02); // round fish eye
    f.sub(Ellipsoid(body[0] + v(-0.35, -0.1, -0.1), v(0.75, 0.8, 0.3), M3::ID), 0.08); // gaping mouth
    let gill = linspace(-1.1, 1.1, 9).map(|a| body[1] + v(0.55 - 0.5 * a.cos() * 0.6, -1.5 * a.cos(), 1.5 * a.sin())).collect::<Vec<_>>();
    f.sub(Tube::new(&gill, &[0.2; 9], false), 0.05);
    for (i, x) in arange(1.2, 4.6, 0.75).enumerate() {
        // rows of scales
        for zz in [-0.55, 0.25, 0.95] {
            if let Some(q) = f.surface_point(v(x, -4.75, h + 6.9 - 0.36 * x + zz + 0.3 * (i % 2) as f64), v(0.0, -1.0, 0.0), 3.0) {
                f.sub(Sphere(q + v(0.0, -0.25, 0.0), 0.42), 0.04);
            }
        }
    }
    // the foot: an ankle and three long toes hooked over and behind the fish
    let an = j.ankle[1.0];
    let pad = v(2.6, -4.3, h + 8.1);
    f.add(Tube::new(&[an, pad], &[0.85, 0.75], false), 0.3);
    for dx in [-1.1, 0.1, 1.3] {
        f.add(
            Tube::new(
                &[pad, pad + v(dx, -1.35, -0.4), pad + v(dx * 1.15, -1.9, -1.9), pad + v(dx * 1.2, -1.15, -3.0)],
                &[cfg.r_feature(0.44), cfg.r_feature(0.36), cfg.r_feature(0.29), cfg.r_feature(0.2)],
                false,
            ),
            0.08,
        );
    }
    f.add(Tube::new(&[pad, pad + v(0.3, 1.1, -0.8), pad + v(0.3, 0.8, -2.4)], &[0.5, 0.4, cfg.r_feature(0.22)], false), 0.08); // hind toe
    // splash: a column of water thrown up with the fish, a crown round it and flying drops
    f.add(
        Displace(
            Tube::new(&[v(6.6, -4.7, ww - 0.3), v(6.2, -4.5, h + 2.4), v(6.1, -4.5, h + 3.9)], &[1.5, 0.65, 0.5], false),
            |p: V3| 0.1 * (5.0 * p[0] + 3.0 * p[2]).sin() * (4.0 * p[1]).sin(),
            0.1,
        ),
        0.3,
    );
    for (jj, a) in linspace(0.0, 2.0 * PI, 9).take(8).enumerate() {
        let dd = v(a.cos(), a.sin(), 0.0);
        let q0 = v(6.6, -4.7, ww - 0.2) + dd * 1.5;
        let tip = q0 + dd * 1.1 + v(0.0, 0.0, 1.5 + 0.8 * (jj % 2) as f64);
        f.add(
            Tube::new(&[q0, q0 + dd * 0.8 + v(0.0, 0.0, 1.2), tip], &[cfg.r_feature(0.5), cfg.r_feature(0.34), cfg.r_feature(0.22)], false),
            0.25,
        );
        f.add(Sphere(tip, cfg.r_feature(0.36)), 0.1);
    }
    // the river: a winding channel with flow lines, rings round the splash and boulders on the banks
    f.map(|p, d| {
        let (x, y) = (p[0], p[1]);
        let mid = -9.0 + 2.2 * (x * 0.17 + 0.6).sin();
        let half = 5.6 + 0.8 * (x * 0.33).sin();
        let r = (x - 6.6).hypot(y + 4.7);
        let flow = 0.16 * ((y - mid) * 2.6 + 1.3 * (x * 0.5).sin()).sin() * ((r - 3.0) / 2.0).clamp(0.0, 1.0);
        let ripple = flow + 0.3 * ((r - 2.6) * 2.9).cos() * (-((r - 3.6) / 2.6).powi(2)).exp();
        d.min((p[2] - (ww + ripple)).max((y - mid).abs() - half))
    });
    let rock = crust(SEED + 11, 0.35, 0.12, 1.2);
    for (x, y, aa, b, cc) in [
        (-15.0, -3.8, 2.6, 2.0, 2.0),
        (-12.0, -2.4, 1.5, 1.3, 1.2),
        (-6.5, -15.0, 2.2, 1.7, 1.5),
        (13.5, -12.5, 2.4, 1.9, 1.9),
        (11.0, -14.8, 1.4, 1.2, 1.0),
        (12.5, -1.0, 1.8, 1.5, 1.4),
        (-9.0, -9.5, 1.7, 1.4, 1.5),
        (2.0, -15.4, 1.2, 1.0, 0.9),
    ] {
        f.add(Displace(Ellipsoid(v(x, y, h + 0.6), v(aa, b, cc), M3::ID), &rock, 0.3), 0.15);
    }
    f.map(|p, d| d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.3)));
    let head_top = j.crown[2] - h;
    let parts = f.to_solid()?.decompose();
    let few = parts.len() == 1;
    let m = parts.into_iter().filter(|q| few || q.volume() > 2.0).reduce(|a, b| a.union(&b)).expect("a figure");
    let mut gops = Vec::new();
    for (x, y) in [(-14.0, 8.0), (6.0, 16.0), (-4.0, 12.0)] {
        let fc = v(x, y, h);
        for jj in 0..6 {
            // ferns: arching fronds with pointed leaflets
            let a = 2.0 * PI * jj as f64 / 6.0 + x;
            let dd = v(a.cos(), a.sin(), 0.0);
            let side = v(-dd[1], dd[0], 0.0);
            let pts = linspace(0.0, 1.0, 7).map(|t| fc + dd * 4.6 * t + v(0.0, 0.0, 4.2 * t * (1.25 - t))).collect::<Vec<_>>();
            gops.push(add(Tube::new(&pts, &[cfg.r_feature(0.34); 7], false), 0.05));
            for (i, q) in (pts[2..pts.len() - 1]).iter().copied().enumerate() {
                for sg in [-1.0, 1.0] {
                    let uu = (side * sg + dd * 0.7).unit();
                    let rl = M3([uu, v(0.0, 0.0, 1.0).cross(uu), v(0.0, 0.0, 1.0)]);
                    gops.push(add(Ellipsoid(q + uu * 0.7, v(1.0 - 0.12 * i as f64, 0.42, cfg.r_feature(0.28)), rl), 0.05));
                }
            }
        }
    }
    let mut gf = Field::from_ops(&gops, cfg.vox(0.105), 0.6);
    gf.map(|p, d| d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.4)));
    let base = textured_base(d, Style::Earth, SEED, cfg)?;
    let m = base.union(&gf.to_solid()?).union(&m);
    Ok(Built { info: vec![("head_top", head_top)], ..m.into() })
}

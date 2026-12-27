//! Grimlock, Medium, 25 mm base: a hunched, eyeless cave brute stalking over a stony Underdark floor, its head cocked
//! and its wide nostrils flared as it hunts by smell and sound, a heavy club studded with bone spikes raised in the
//! right hand and the left hand clawing forward. Its gray skin is ridged and scarred, it wears a ragged loincloth and
//! a cord of teeth round its neck, and its face is a blank brow of smooth skin over where eyes should be, above a
//! mouth of jagged teeth.
use crate::bases::{base_dims, on_base, Style};
use crate::geom::{v, Pair, M3, UP, V3};
use crate::kits::human::Pose;
use crate::kits::{claws, human, parts};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Cuboid, Ellipsoid, Field, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1733;
    let diam = 25.0;
    let (_, top, r_top) = base_dims(diam);
    let h = cfg.vox(0.08);
    let zz = |z: f64| top + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 1.0,
        pelvis: v(0.0, 1.6, zz(9.6)),
        pelvis_rot: v(18.0, 0.0, 8.0),
        chest_rot: v(28.0, 0.0, 10.0),
        head_rot: v(-36.0, 0.0, -24.0),
        span_mul: 1.08,
        head_scale: 0.95,
        arm_mul: 1.12,
        leg_mul: 0.92,
        ankle: Pair([v(-2.6, -1.6, zz(1.6)), v(2.6, 3.6, zz(1.6))]),
        toe: Pair([v(-0.2, -1.0, 0.0), v(0.3, -1.0, 0.0)]),
        knee_pole: Pair([v(-0.4, -1.0, 0.0), v(0.4, -1.0, 0.0)]),
        hand: Pair([v(-4.2, 1.4, zz(19.4)), v(3.6, -6.8, zz(9.6))]),
        elbow_pole: Pair([v(-1.0, 0.2, -0.6), v(0.8, 0.4, -0.6)]),
        ..Pose::default()
    };
    let jt = human::solve_pose(&pose);
    let (s, rc, rp) = (jt.s, jt.rc, jt.rp);
    let mut ops = human::torso_ops(&jt, -0.2, 1.2);
    ops.push(add(Ellipsoid(jt.chest + rc * v(0.0, 1.2, 1.8) * s, v(3.2, 2.0, 2.0) * s, rc), 0.9)); // hunched back muscle
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(human::arm_ops(&jt, sx, 1.1, true));
        ops.extend(human::leg_ops(&jt, sx, 1.05));
        let (an, tf) = (jt.ankle[sx], jt.toe[sx]);
        let fc = v(an[0], an[1], zz(0.55)) + tf * 0.8;
        ops.push(add(Cone(an, fc, 0.8, 0.75), 0.3));
        // bare foot
        ops.push(add(Ellipsoid(fc + tf * 0.6, v(1.0, 1.7, 0.55), M3([tf.cross(UP), tf, UP])), 0.2));
    }
    let (hb, hd) = human::head_ops(cfg, &jt, true, false, 1.15, false);
    let pp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    // club raised in the right fist
    let hr = jt.hand[-1.0];
    let cax = v(-0.2, 0.55, 0.8).unit();
    let (fb, fd) = human::fist_ops(cfg, hr, cax, v(-1.0, 0.0, 0.0), s * 1.05);
    ops.extend(fb);
    det.extend(fd);
    let (c0, c1) = (hr - cax * 1.6, hr + cax * 7.0);
    ops.push(add(Cone(c0, c1, cfg.r_haft(0.45), 1.1), 0.1)); // gnarled club, thickening to the head
    ops.push(add(
        Ellipsoid(c1 - cax * 0.8, v(1.2, 1.2, 1.6), M3([cax.cross(v(1.0, 0.0, 0.0)).unit(), cax.cross(cax.cross(v(1.0, 0.0, 0.0)).unit()), cax])),
        0.3,
    ));
    let mut hops = Vec::new();
    claws::hand(cfg, &mut hops, jt.wrist[1.0], (jt.hand[1.0] - jt.elbow[1.0]).unit(), v(0.0, 0.2, -1.0), 1.05, 26.0, 30.0, 1.1, 18.0);
    let mut f = Field::new(v(-r_top, -r_top, top - 0.7), v(r_top, r_top, zz(26.0)), h);
    f.apply_ops(&ops);
    let n1 = Noise3::new(1.1, seed);
    f.ripple(0.45, |p| 0.08 * n1.at(p).abs()); // ridged hide
    for part in [det, hops] {
        f.apply_each(&part);
    }
    // bone spikes on the club head
    for _ in 0..7 {
        let d = (rng.normal3() + cax * 0.3).unit();
        let q = c1 - cax * 0.8 + d * 1.1;
        f.add(Cone(q, q + d * 1.1, 0.42, cfg.r_feature(0.28)), 0.05);
    }
    let (hs, rh) = (jt.hs, jt.rh);
    let e = |q: V3, r: V3| Ellipsoid(pp(q), r * hs, rh);
    // eyeless face: a smooth heavy brow over the sockets, flared nostrils, wide jaw of jagged teeth
    f.add(e(v(0.0, -1.8, 0.2), v(1.7, 0.7, 0.75)), 0.4); // smooth skin over where the eyes would be
    f.add(e(v(0.0, -2.25, -0.55), v(0.65, 0.45, 0.45)), 0.2); // broad nose
    for sx in [-1.0, 1.0] {
        f.sub(Sphere(pp(v(sx * 0.3, -2.6, -0.7)), 0.2 * hs), 0.05); // flared nostrils
    }
    f.add(e(v(0.0, -1.5, -1.8), v(1.4, 1.0, 0.75)), 0.3); // wide jaw
    f.sub(e(v(0.0, -2.25, -1.45), v(1.0, 0.5, 0.4)), 0.1);
    for j in 0..7 {
        let x = -0.85 + 0.283 * (j as f64);
        f.add(Cone(pp(v(x, -2.15, -1.1)), pp(v(x + rng.uniform(-0.1, 0.1), -2.25, -1.55)), cfg.r_feature(0.36), cfg.r_feature(0.28)), 0.03);
    }
    // scar seams
    for _ in 0..4 {
        let d = rng.normal3().unit();
        if let Some(tp) = f.surface_point(jt.chest, d, 6.0) {
            let t2 = d.cross(rng.normal3()).unit();
            f.add(Cone(tp - t2 * 1.0, tp + t2 * 1.0, 0.3, 0.3), 0.1);
        }
    }
    // ragged loincloth, cord of teeth
    let pel = jt.pelvis;
    let upp = rp * UP;
    f.add(Ring(pel + upp * 0.5, upp.unit(), 2.85 * s, cfg.r_feature(0.36)), 0.15);
    for sgn in [-1.0, 1.0] {
        let d = rp * v(0.0, sgn * 1.0, 0.0);
        let top_ = pel + upp * 0.3 + d * 2.4 * s;
        f.add(Cuboid(top_ + d * 0.3 - upp * 1.6, v(1.2, 0.35, 1.6), 0.2, M3([upp.cross(d), d, upp])), 0.2);
    }
    let nk = jt.neck;
    let upc = rc * UP;
    for j in 0..9 {
        let a = PI * (0.15 + 0.7 * (j as f64) / 8.0);
        let d = rc * v(a.cos(), -a.sin(), 0.0);
        let q = nk - upc * 0.9 + d * 1.9 * s;
        f.add(Sphere(q, cfg.r_feature(0.3)), 0.05);
        if j % 2 == 0 {
            f.add(Cone(q, q - upc * 0.7 + d * 0.2, cfg.r_feature(0.32), cfg.r_feature(0.28)), 0.04);
            // teeth on the cord
        }
    }
    f.floor(top - 0.6);
    f.within(r_top - 0.25);
    let head_top = jt.crown[2] - top;
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // cave floor: stalagmite stumps, bones, a gnawed skull
    let mut gops = Vec::new();
    for ((x, y), hh) in [((-8.0, -4.4), 3.0), ((7.8, 6.0), 4.2), ((8.6, -4.0), 1.8)] {
        let q = v(x, y, top - 0.2);
        gops.push(add(Cone(q, q + v(0.1, 0.0, hh), 1.4, 0.5), 0.3));
    }
    gops.extend(parts::skull_ops(cfg, v(-6.8, 6.4, zz(0.9)), -140.0, -10.0, 0.0, 0.75, false, None));
    for (a, b) in [((-3.0, -9.0), (1.5, -8.0)), ((4.0, 8.4), (0.4, 9.6))] {
        gops.extend(parts::bone_ops(cfg, v(a.0, a.1, zz(0.35)), v(b.0, b.1, zz(0.35)), 0.42, 0.7));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(top - 0.6);
    ground.within(r_top - 0.3);
    figure(on_base(cfg, diam, Style::Rocky, seed, &[ground.to_solid()?, m_fig])?, &[("head_top", head_top)])
}

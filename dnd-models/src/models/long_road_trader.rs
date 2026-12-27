//! Long-Road Trader (#1855), Medium NPC, 25 mm base: a human trader on the caravan road, unrolling a map.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{rot, v, Pair, M3, UP, V3};
use crate::kits::human::Pose;
use crate::kits::{bandit, folk, human};
use crate::mesh::largest;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Ring, Sphere};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const S: f64 = 1.12;
/// right knee down under the hip, shin lying back along the ground; left foot planted forward; right hand on the far corner of the map, left hand flat on the near corner.
fn pose(top: f64) -> Pose {
    let s = S;
    Pose {
        scale: s,
        head_scale: 1.0,
        pelvis: v(0.0, 0.0, top + 9.9),
        pelvis_rot: v(0.0, 0.0, 0.0),
        chest_rot: v(-8.0, 0.0, 0.0),
        head_rot: v(-16.0, 0.0, 0.0),
        ankle: Pair([v(-1.85 * s, 7.5, top + 0.8), v(2.2 * s, -6.4, top + 0.9)]),
        toe: Pair([v(-0.2, 1.0, 0.0), v(0.1, -1.0, 0.0)]),
        knee_pole: Pair([v(-0.2, -1.0, 0.0), v(0.3, -1.0, 0.25)]),
        hand: Pair([v(-0.2, -2.6, top + 11.4), v(4.6, -6.6, top + 11.4)]),
        elbow_pole: Pair([v(-1.0, 0.4, -0.6), v(1.0, 0.2, -0.6)]),
        ..Pose::default()
    }
}

/// Map centre and rotation: flat on the raised thigh, turned a little.
fn map_frame() -> (V3, M3) {
    (v(2.6, -4.9, 13.8), rot(0.0, 0.0, -8.0))
}

/// Carpet corner, a porcelain jar in straw and a lute, on the packed earth.
fn base_props(cfg: &Cfg, f: &mut Field, top: f64, seed: u64) {
    let up = UP;
    // carpet corner: a thin striped rug lying on the earth at the front left
    let cc = v(-6.4, -4.2, top + 0.34);
    let r = rot(0.0, 0.0, 32.0);
    f.add(Cuboid(cc, v(2.6, 1.5, 0.34), 0.1, r), 0.05);
    if !cfg.fdm {
        // stripes
        for dy in [-0.7, 0.0, 0.7] {
            f.sub(Cuboid(cc + r * v(0.0, dy, 0.2), v(2.5, 0.07, 0.08), 0.02, r), 0.02);
        }
    }
    // porcelain jar standing in straw, back right
    let jc = v(6.8, 4.4, top);
    let mut rng = Rng::new(seed + 3);
    // straw: short stalks leaning out of the bed
    for i in 0..8 {
        let a = 2.0 * PI * (i as f64) / 8.0 + rng.uniform(-0.2, 0.2);
        let r0 = 1.5 + rng.uniform(0.0, 0.4);
        let b = jc + v(r0 * a.cos(), r0 * a.sin(), 0.2);
        let t = b + v(0.8 * a.cos(), 0.8 * a.sin(), 1.2 + rng.uniform(0.0, 0.5));
        f.add(Cone(b, t, cfg.r_feature(0.22), cfg.r_feature(0.2)), 0.05);
    }
    f.add(Ellipsoid(jc + up * 1.5, v(1.15, 1.15, 1.3), M3::ID), 0.2); // body
    f.add(Cone(jc + up * 2.6, jc + up * 3.0, 0.62, 0.55), 0.1); // neck
                                                                // rim
    f.add(Ring(jc + up * 3.05, up.unit(), 0.6, cfg.r_feature(0.14)), 0.05);
    // lute lying on the earth, its neck pointing back toward the right
    let lc = v(6.4, -2.0, top + 0.7);
    f.add(Ellipsoid(lc, v(1.9, 1.7, 0.7), rot(0.0, 0.0, 20.0)), 0.15); // body
    f.add(Cone(lc + v(1.4, 1.2, 0.0), lc + v(3.0, 2.8, 0.1), cfg.r_feature(0.45), cfg.r_feature(0.38)), 0.1);
    f.add(Cuboid(lc + v(3.6, 3.3, 0.1), v(0.55, 0.6, 0.45), 0.12, rot(0.0, 0.0, 20.0)), 0.05); // pegbox
    if !cfg.fdm {
        f.sub(Ellipsoid(lc + v(-0.2, 0.1, 0.72), v(0.6, 0.6, 0.2), M3::ID), 0.02);
        // sound hole
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1855;
    let diam = 25.0;
    let (_, top, r_top) = base_dims(diam);
    let h = cfg.vox(0.112);
    let s = S;
    let p = pose(top);
    let jt = human::solve_pose(&p);
    let hs = jt.hs;
    let (rc, rp, rh) = (jt.rc, jt.rp, jt.rh);
    let pel = jt.pelvis;
    let pc = |q: V3| jt.chest + rc * (q * s);
    let pp = |q: V3| pel + rp * (q * s);
    let p0 = |q: V3| jt.head + rh * (q * hs);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    // torso and long coat
    ops.extend(human::torso_ops(&jt, 0.5, 1.05));
    ops.push(add(Ellipsoid(pc(v(0.0, 0.2, 0.9)), v(3.45, 2.5, 3.2) * s, rc), 0.8)); // coat body over the shirt
                                                                                    // coat hips
    ops.push(add(Ellipsoid(pp(v(0.0, 0.4, -0.2)), v(3.55, 3.0, 2.3) * s, rp), 0.9));
    // back tail of the coat, falling over the shin to the ground behind the kneeling leg
    let (tail_top, tail_end) = (pp(v(0.0, 1.4, -0.9)), v(-0.9, 5.6, top + 0.55));
    ops.push(add(Cone(tail_top, tail_end, 2.6 * s, 2.1 * s), 0.7));
    // sash-belt round the waist, with the purse on the right hip and the perfume bottle on the left
    ops.push(add(Ring(pp(v(0.0, 0.0, 1.4)), (rp * UP).unit(), 3.05 * s, cfg.r_feature(0.36 * s)), 0.2));
    // purse
    ops.push(add(Ellipsoid(pp(v(-2.9, -0.9, -0.9)), v(0.95, 0.85, 1.0) * s, rp), 0.25));
    // cord
    ops.push(add(Cone(pp(v(-2.9, -0.9, 0.0)), pp(v(-2.9, -0.9, -0.1)), cfg.r_feature(0.1 * s), cfg.r_feature(0.1 * s)), 0.05));
    ops.push(add(Ellipsoid(pp(v(2.9, -1.0, -1.0)), v(0.55, 0.55, 0.95) * s, rp), 0.2)); // perfume bottle
                                                                                        // stopper
    ops.push(add(Sphere(pp(v(2.9, -1.0, -0.02)), cfg.r_feature(0.25 * s)), 0.1));
    // arms: coat sleeves; hands gripping the map corners
    for sx in [-1.0, 1.0] {
        ops.extend(human::arm_ops(&jt, sx, 1.28, false));
        // coat shoulder
        ops.push(add(Ellipsoid(jt.sh[sx] + rc * v(sx * 0.25, 0.0, -0.1) * s, v(1.6, 1.5, 1.7) * s, rc), 0.4));
        ops.extend(human::leg_ops(&jt, sx, 1.12));
        let (b, d) = human::boot_ops(&jt, sx, true, 0.42, top);
        ops.extend(b);
        det.extend(d);
    }
    for (c, ax, bk) in [(jt.hand[-1.0], v(0.0, 0.5, -1.0), v(0.9, 0.2, 0.0)), (jt.hand[1.0], v(0.0, 0.0, -1.0), v(0.0, -1.0, 0.0))] {
        let (fb, fd) = human::fist_ops(cfg, c, ax, bk, s * 1.2);
        ops.extend(fb);
        det.extend(fd);
    }
    // head: weathered face, felt hat, long forked beard
    let (hb, hd) = bandit::head_ops(cfg, &jt, false, false, 1.05, 0.35, true);
    ops.extend(hb);
    det.extend(hd);
    // conical felt hat with a turned-up brim
    ops.push(add(Cone(p0(v(0.0, 0.2, 1.3)), p0(v(0.0, 0.5, 4.0)), 2.0 * hs, 1.25 * hs), 0.3));
    // brim
    ops.push(add(Ring(p0(v(0.0, 0.2, 1.45)), (rh * UP).unit(), 2.3 * hs, cfg.r_feature(0.36 * hs)), 0.25));
    // beard mass
    ops.push(add(Ellipsoid(p0(v(0.0, -1.4, -2.6)), v(1.0, 0.6, 1.5) * hs, rh), 0.3));
    // forked locks of the beard
    for x in [-0.8, -0.4, 0.0, 0.4, 0.8] {
        ops.push(add(Cone(p0(v(x, -1.6, -2.2)), p0(v(x * 1.15, -1.8, -4.9 + 0.3 * x.abs())), 0.36 * hs, cfg.r_feature(0.2 * hs)), 0.12));
    }
    // moustache
    ops.push(add(Ellipsoid(p0(v(0.0, -1.9, -0.95)), v(0.8, 0.22, 0.28) * hs, rh), 0.15));
    // the map: spread flat over the raised thigh, weighted by the hands at its corners
    let (mc, mr) = map_frame();
    let mt = cfg.pick(0.34, 0.5);
    ops.push(add(Cuboid(mc, v(2.6, 2.7, mt), 0.1, mr), 0.12));
    // road grooves (resin only)
    for dy in [-1.4, 0.2, 1.6] {
        det.push(sub(Cuboid(mc + mr * v(0.0, dy, mt), v(2.2, 0.06, 0.08), 0.02, mr), 0.02));
    }
    // the field holds every part, over the whole top of the base
    let boxes: Vec<_> = ops.iter().chain(&det).filter(|o| !o.cut).map(|o| o.prim.bbox()).collect();
    let lo = boxes.iter().fold(V3::splat(f64::MAX), |a, b| a.min(b.0)) - V3::splat(1.0);
    let hi = boxes.iter().fold(V3::splat(f64::MIN), |a, b| a.max(b.1)) + V3::splat(1.0);
    let lo = v(lo[0].min(-r_top), lo[1].min(-r_top), lo[2].max(top - 1.0));
    let hi = v(hi[0].max(r_top), hi[1].max(r_top), hi[2].max(jt.crown[2] + 4.0));
    let mut f = Field::new(lo, hi, h);
    // each part reaches 2 mm past its own window (1.5 * 4 / 3), as the wide blends of the coat need it
    ops.iter().for_each(|o| f.apply(&*o.prim, o.cut, o.k, o.k + 4.0 / 3.0));
    f.apply_each(&det);
    folk::cloth_noise(&mut f, seed, 0.03, 1.0, &[(jt.head, 2.9 * hs), (jt.ankle[-1.0], 2.0), (jt.ankle[1.0], 2.0)]);
    base_props(cfg, &mut f, top, seed);
    f.fill_voids();
    let hat_top = p0(v(0.0, 0.5, 4.0))[2];
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(largest(Manifold::batch_union(&[base, f.to_solid()?])), &[("crown", hat_top - top)])
}

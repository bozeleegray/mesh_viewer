//! Jersey Devil, Large, 50 mm base: the winged devil of the New Jersey Pine Barrens legend, shrieking
//! from a pine stump in the night. It has the long head of a horse with curled horns, great bat wings
//! half spread, clawed arms, goat legs on cloven hooves, and a long forked tail.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, v};
use crate::kits::common::flat_ellipse;
use crate::kits::pose::{Pose, Sides};
use crate::kits::{claws, fiend, pose};
use crate::mesh::largest;
use crate::noise::crust;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Ring, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1735;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.1);
    let mut rng = Rng::new(seed);
    let st = hh + 4.0; // top of the stump
    let zz = |z: f64| st + z;
    let pose = Pose {
        scale: 1.0,
        pelvis: v(0.0, 1.6, zz(11.0)),
        pelvis_rot: v(16.0, 0.0, 0.0),
        chest_rot: v(22.0, 0.0, 0.0),
        head_rot: v(-40.0, 0.0, 0.0),
        span_mul: 1.0,
        head_scale: 1.0,
        arm_mul: 1.1,
        leg_mul: 1.0,
        ankle: Sides(v(-2.4, 2.8, zz(3.2)), v(2.4, 0.6, zz(3.2))),
        toe: Sides(v(-0.1, -1.0, 0.0), v(0.1, -1.0, 0.0)),
        knee_pole: Sides(v(-0.2, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        hand: Sides(v(-6.0, -6.4, zz(17.4)), v(6.0, -6.0, zz(15.6))),
        elbow_pole: Sides(v(-1.0, 0.5, -0.3), v(1.0, 0.4, -0.4)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let (s, rc) = (jt.s, jt.rc);
    let mut ops = pose::torso(&jt, -0.4, 0.95);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.9, true));
        ops.extend(pose::leg(&jt, sx, 1.05));
        let (an, tf) = (jt.ankle[sx], jt.toe[sx]);
        let hoof = v(an[0], an[1], zz(0.55)) + tf * 1.3;
        ops.push(add(Cone(an, hoof, 0.58, 0.5), 0.2));
        for sg in [-1.0, 1.0] {
            let side = tf.cross(v(0.0, 0.0, 1.0)) * sg * 0.32;
            ops.push(add(Cone(hoof + side, hoof + side + tf * 0.85 - v(0.0, 0.0, 0.15), 0.42, 0.3), 0.08));
        }
    }
    let pc = |q: V3| jt.chest + rc * (q * s);
    let t_mem = cfg.pick(0.85, 1.1);
    for sx in [-1.0, 1.0] {
        let (w, _) = fiend::bone_wing(cfg, sx, pc(v(sx * 2.2, 1.8, 1.8)), &mut rng, t_mem, false);
        ops.extend(w);
    }
    // tail: long and whip-thin, curling behind and down the stump, forked tip
    let pel = jt.pelvis;
    let tail = vec![
        pel + v(0.0, 2.0, -0.6),
        pel + v(0.6, 5.0, -2.6),
        pel + v(2.6, 8.0, -6.0),
        v(5.0, 9.6, st - 1.0),
        v(8.0, 8.0, hh + 0.8),
        v(10.6, 5.4, hh + 0.6),
    ];
    ops.push(add(Tube::new(&tail, &[0.85, 0.7, 0.55, 0.48, 0.42, 0.4], false), 0.3));
    let (tip, td) = (tail[tail.len() - 1], (tail[tail.len() - 1] - tail[tail.len() - 2]).unit());
    let sd = td.cross(v(0.0, 0.0, 1.0)).unit();
    for sg in [-1.0, 1.0] {
        ops.push(add(Cone(tip, tip + td * 1.6 + sd * sg * 0.9 + v(0.0, 0.0, 0.4), 0.45, cfg.r_feature(0.26)), 0.1)); // fork
    }
    // horse head
    let (hc, rh) = (jt.head, jt.rh);
    let pp = |q: V3| hc + rh * q;
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r, rh);
    // cranium long muzzle nose
    ops.push(add(ee(v(0.0, 0.2, 0.3), v(1.5, 1.8, 1.5)), 0.6));
    ops.push(add(Cone(pp(v(0.0, -1.0, -0.2)), pp(v(0.0, -4.2, -1.2)), 1.2, 0.85), 0.6));
    ops.push(add(ee(v(0.0, -4.0, -1.0), v(0.95, 0.8, 0.8)), 0.3));
    for sx in [-1.0, 1.0] {
        ops.push(add(ee(v(sx * 0.9, -0.9, -0.4), v(0.5, 1.2, 0.7)), 0.4)); // cheeks
    }
    let piv = pp(v(0.0, -0.6, -1.0));
    let jaw_d = rh * v(0.0, -1.0, -0.9);
    ops.push(add(Cone(piv, piv + jaw_d.unit() * 3.4, 0.7, 0.5), 0.3)); // dropped lower jaw
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, st + 34.0), h);
    f.apply_ops(&ops);
    let fur = crust(seed, 0.12, 0.0, 0.6);
    f.ripple(0.4, |p| fur(p));
    f.sub(Ellipsoid(pp(v(0.0, -3.0, -1.55)), v(0.55, 1.4, 0.35), rh), 0.1); // open mouth
    for sx in [-1.0, 1.0] {
        f.sub(Sphere(pp(v(sx * 0.45, -4.75, -0.75)), 0.3), 0.08); // flared nostrils
        f.add(Sphere(pp(v(sx * 1.05, -1.0, 0.45)), cfg.r_feature(0.42)), 0.05); // glowing eyes
        f.add(ee(v(sx * 1.05, -1.1, 0.75), v(0.5, 0.35, 0.18)), 0.1); // brow
        // fangs
        f.add(Cone(pp(v(sx * 0.55, -4.0, -1.4)), pp(v(sx * 0.55, -4.0, -2.1)), cfg.r_feature(0.24), cfg.r_feature(0.14)), 0.03);
        f.add(Cone(pp(v(sx * 0.9, 0.6, 1.2)), pp(v(sx * 1.4, 1.0, 2.8)), 0.45, cfg.r_feature(0.22)), 0.1); // pricked ears
        let h0 = pp(v(sx * 0.7, -0.2, 1.4));
        // ram-curled horns
        f.add(
            Tube::new(
                &[
                    h0,
                    h0 + rh * v(sx * 1.2, 1.0, 1.0),
                    h0 + rh * v(sx * 2.4, 1.6, -0.4),
                    h0 + rh * v(sx * 2.6, 0.4, -1.4),
                    h0 + rh * v(sx * 2.2, -0.6, -1.0),
                ],
                &[0.55, 0.5, cfg.pick(0.42, 0.5), cfg.pick(0.34, 0.48), cfg.r_feature(0.24)],
                false,
            ),
            0.15,
        );
    }
    for j in 0..6 {
        // bristly mane down the neck
        let q = pp(v(0.0, 1.6 + 0.6 * j as f64, 0.8 - 0.6 * j as f64));
        f.add(Cone(q, q + rh * v(0.0, 1.0, 0.8), 0.4, cfg.r_feature(0.24)), 0.1);
    }
    for sx in [-1.0, 1.0] {
        let mut ho = Vec::new();
        claws::hand(
            cfg,
            &mut ho,
            jt.wrist[sx],
            (jt.hand[sx] - jt.elbow[sx]).unit(),
            v(0.0, -0.5, -1.0),
            1.0,
            24.0,
            34.0,
            1.2,
            18.0,
        );
        f.apply_each(&ho);
    }
    // the pine stump, part of the figure so the hooves fuse to it
    let sn = crust(seed + 2, 0.2, 0.08, 1.0);
    let sc = v(0.0, 1.6, hh);
    let stump = flat_ellipse(
        v(sc[0], sc[1], (hh - 0.5 + st) / 2.0 + 0.25),
        v(1.0, 0.0, 0.0),
        v(0.0, 1.0, 0.0),
        v(0.0, 0.0, 1.0),
        4.4,
        4.4,
        (st - hh + 0.5) / 2.0 + 0.25,
    );
    f.add(Displace(stump, sn, 0.3), 0.4);
    for j in 0..5 {
        let a = 2.0 * PI * j as f64 / 5.0 + 0.3;
        // roots
        f.add(Cone(sc + v(a.cos() * 3.4, a.sin() * 3.4, 1.4), sc + v(a.cos() * 6.6, a.sin() * 6.6, 0.0), 1.0, 0.5), 0.4);
    }
    for sx in [-1.0, 1.0] {
        // hooves planted into the cut top
        let (an, tf) = (jt.ankle[sx], jt.toe[sx]);
        let hf = v(an[0], an[1], zz(0.55)) + tf * 1.3;
        f.add(Ellipsoid(v(hf[0], hf[1], st + 0.4), v(0.9, 1.2, 0.6), M3::ID), 0.2);
    }
    for t in 0..9 {
        // growth rings on the cut top (clear of the hooves)
        if 1.9 < 0.5 + 0.45 * t as f64 && (0.5 + 0.45 * t as f64) < 3.3 {
            continue;
        }
        f.sub(Ring(v(sc[0], sc[1], st + 0.52), UP, 0.5 + 0.45 * t as f64, cfg.r_feature(0.12)), 0.02);
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    let head_top = jt.crown[2] - hh;
    let m = f.to_solid()?;
    let m = largest(m);
    // ground: pine cones, needles, a fern, a dented lantern
    let mut gops = Vec::new();
    for [x, y] in [[-9.0, -6.0], [-12.0, 4.0], [8.0, -10.0], [13.0, 9.0], [-4.0, 13.0]] {
        let c = v(x, y, hh + 0.6);
        gops.push(add(Ellipsoid(c, v(1.4, 0.75, 0.75), M3::ID), 0.1)); // pine cone
        for t in linspace(-1.0, 1.0, 5) {
            gops.push(add(
                Ring(c + v(t, 0.0, 0.0), v(1.0, 0.0, 0.0).unit(), 0.65 * (1.0 - t * t * 0.8).sqrt(), cfg.r_feature(0.16)),
                0.02,
            ));
        }
    }
    for _ in 0..26 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(8.0, 21.0));
        let p = v(a.cos() * r, a.sin() * r, hh + 0.15);
        let d = v((a * 3.0).cos(), (a * 3.0).sin(), 0.0);
        gops.push(add(Cone(p - d * 1.0, p + d * 1.0, cfg.r_feature(0.2), cfg.r_feature(0.18)), 0.02)); // needles
    }
    let fc = v(-14.0, -2.0, hh);
    for j in 0..5 {
        // fern fronds
        let a = 2.0 * PI * j as f64 / 5.0;
        let d = v(a.cos(), a.sin(), 0.0);
        let pts = vec![fc, fc + d * 2.0 + v(0.0, 0.0, 2.4), fc + d * 4.0 + v(0.0, 0.0, 2.0)];
        gops.push(add(Tube::new(&pts, &vec![cfg.r_feature(0.3); 3], false), 0.05));
        for t in linspace(0.25, 0.9, 5) {
            let q = pts[0] + (pts[2] - pts[0]) * t + v(0.0, 0.0, 2.2 * (t * PI).sin() * 0.9);
            let sd2 = d.cross(v(0.0, 0.0, 1.0));
            gops.push(add(Ellipsoid(q, v(0.55, 0.55, 0.22), M3::ID), 0.03));
            for sg in [-1.0, 1.0] {
                gops.push(add(Cone(q, q + sd2 * sg * 0.9 * (1.1 - t), cfg.r_feature(0.24), cfg.r_feature(0.18)), 0.03));
            }
        }
    }
    let lc = v(10.0, -3.0, hh + 1.2);
    gops.push(add(Cuboid(lc, v(1.0, 1.0, 1.2), 0.2, M3::ID), 0.0)); // lantern body lying
    gops.push(add(Cone(lc + v(0.0, 0.0, 1.2), lc + v(0.0, 0.0, 2.0), 0.9, 0.4), 0.1)); // cap
    gops.push(add(Ring(lc + v(0.0, 0.0, 2.5), v(1.0, 0.0, 0.0).unit(), 0.5, cfg.r_feature(0.18)), 0.03)); // ring
    gops.push(sub(Cuboid(lc + v(0.0, -1.0, 0.0), v(0.6, 0.2, 0.7), 0.1, M3::ID), 0.03)); // window
    let mut gf = Field::from_ops(&gops, cfg.vox(0.1), 0.6);
    gf.floor(hh - 0.6);
    gf.within(r_top - 0.4);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&gf.to_solid()?).union(&m), &[("head_top", head_top)])
}

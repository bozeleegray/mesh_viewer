//! Kudan, Medium, 25 mm base: the human-faced calf of Japanese folklore, born to an ordinary cow, which speaks in a
//! human voice to deliver a prophecy of disaster, war or plague, always true, and then dies within days. It stands on
//! wobbly new-born legs in the straw of a cowshed beside the manger, its calf's body still damp and gangly, but with
//! the solemn, bearded face of an old man, lips parted as it speaks its prophecy; a lantern hangs on the post and a
//! milk pail has been knocked over.
//!
//! Built directly as one signed-distance field in the 25 mm frame: a gangly calf with a deep chest, a bony spine and
//! hips, knobbly knees, long thin legs splayed for balance, cloven hooves, a short tail with a tuft and floppy ears;
//! an old man's face on the calf's head: a furrowed brow, deep-set eyes, a long nose, a mouth open in speech and a
//! straggling beard; a wooden manger, a post with a hanging lantern, straw heaps, and a toppled milk pail.
//!
//! Base (earth): a straw-strewn cowshed floor.
//!
//! Folklore creature (no SRD statistics).
//!
//! Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
use crate::bases::{base_dims, Style};
use crate::geom::{rot, v, M3, V3};
use crate::kits::common::on_base;
use crate::kits::undead::{even, spline};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 5555;
    let (_, h, r_top) = base_dims(DIAM);
    let rf = |r| cfg.r_feature(r);
    let fp = |a, b| cfg.pick(a, b);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 16.0), cfg.vox(0.07));
    let nz = Noise3::new(0.8, SEED);
    let mut rng = Rng::new(SEED);
    let g = h + 0.2;
    // straw heaps on the floor
    for (x, y, s) in [(-6.0, 5.0, 2.4), (6.5, 4.0, 2.0), (-6.5, -5.0, 1.6), (3.0, 7.5, 1.6)] {
        f.add(Displace(Ellipsoid(v(x, y, g), v(s * 1.2, s, s * 0.45), M3::ID), |p: V3| 0.12 * nz.at(p * 3.0), 0.15), 0.4);
    }
    // loose straws
    for _ in 0..22 {
        let p = v(rng.uniform(-8.0, 8.0), rng.uniform(-8.0, 8.0), g + 0.25);
        if p[0].hypot(p[1]) > r_top - 1.5 {
            continue;
        }
        let a = rng.uniform(0.0, PI);
        let d = v(a.cos(), a.sin(), 0.0);
        f.add(even(&[p - d * 0.9, p + d * 0.9], fp(0.3, 0.47)), 0.05);
    }
    // wooden manger and a post with a hanging lantern
    let mg = v(0.0, 7.6, g);
    for sx in [-1.0, 1.0] {
        // legs
        f.add(Cuboid(mg + v(sx * 3.6, 0.0, 1.4), v(fp(0.35, 0.55), fp(0.35, 0.55), 1.5), 0.05, M3::ID), 0.03);
    }
    // trough
    f.add(
        Func(
            |p: V3| {
                ((p[0] - mg[0]).abs() - 3.9)
                    .max((p[1] - mg[1]).abs() - 1.2 + fp(0.4, 0.0) * ((mg[2] + 3.6 - p[2]) / 1.2).clamp(0.0, 1.0))
                    .max((p[2] - (mg[2] + 3.6)).max(mg[2] + 2.4 - p[2]))
            },
            mg + v(-4.2, -1.5, 2.2),
            mg + v(4.2, 1.5, 3.8),
        ),
        0.05,
    );
    // hay in it
    f.add(
        Displace(
            Ellipsoid(mg + v(0.0, 0.0, 3.5), v(3.3, fp(0.8, 1.0), fp(0.45, 0.65)), M3::ID),
            |p: V3| 0.1 * nz.at(p * 4.0),
            0.12,
        ),
        0.1,
    );
    let ps = v(7.0, 2.0, g);
    f.add(Cuboid(ps + v(0.0, 0.0, 6.5), v(0.6, 0.6, 6.7), 0.12, M3::ID), 0.03); // weathered post
    let mut rngw = Rng::new(SEED + 9);
    // grain and splits in the old wood
    for k in 0..if cfg.fdm { 0 } else { 6 } {
        let x0 = rngw.uniform(-0.4, 0.4);
        let (z0, z1) = (g + rngw.uniform(0.5, 5.0), g + rngw.uniform(6.0, 12.5));
        if k % 2 != 0 {
            f.sub(even(&[ps + v(x0, -0.62, z0), ps + v(x0 + 0.1, -0.62, z1)], fp(0.06, 0.12)), 0.02);
        } else {
            f.sub(even(&[ps + v(0.62, x0, z0), ps + v(0.62, x0 - 0.1, z1)], fp(0.06, 0.12)), 0.02);
        }
    }
    let cb = ps + v(-2.0, 0.0, 12.6);
    f.add(Cuboid(cb, v(3.0, 0.5, fp(0.45, 0.52)), 0.1, M3::ID), 0.05); // crossbeam
    f.add(Cuboid(ps + v(-0.95, 0.0, 11.6), v(fp(0.3, 0.47), 0.4, 1.0), 0.05, rot(0.0, -45.0, 0.0)), 0.05); // brace
    let rp = cb + v(-2.2, 0.0, -0.45);
    let rp_ = spline(&[rp, rp + v(0.1, 0.05, -2.2), rp + v(-0.05, 0.1, -4.2)], 3);
    f.add(even(&rp_, fp(0.28, 0.52)), 0.05); // hanging rope
    f.add(Ring(rp_[rp_.len() - 1] + v(0.0, 0.0, -0.55), v(0.0, 1.0, 0.0), 0.5, fp(0.3, 0.52)), 0.05); // its loop
    f.add(Sphere(rp_[rp_.len() - 1], fp(0.4, 0.5)), 0.05); // knot
    let hk = ps + v(-0.6, 0.0, 11.0);
    f.add(even(&spline(&[hk, hk + v(-0.8, 0.0, 0.3), hk + v(-1.2, 0.0, -0.3)], 2), fp(0.28, 0.47)), 0.02); // hook
    let lt = hk + v(-1.2, 0.0, -1.6);
    f.add(Cuboid(lt, v(0.6, 0.6, 0.85), 0.15, M3::ID), 0.03); // lantern
    f.add(Cone(lt + v(0.0, 0.0, 0.8), lt + v(0.0, 0.0, 1.3), 0.75, fp(0.25, 0.46)), 0.03);
    // the mother cow lying in the straw behind, head turned to the calf
    let mc = v(-5.6, 3.6, g + 1.0);
    let rm = rot(0.0, 0.0, 28.0);
    f.add(Ellipsoid(mc, v(3.3, 1.9, 1.45), rm), 0.4); // body
    f.add(Ellipsoid(mc + rm * v(-1.5, 0.0, 0.55), v(1.2, 1.4, 0.8), rm), 0.4); // shoulders
    f.add(Ellipsoid(mc + rm * v(1.9, 0.0, 0.5), v(1.1, 1.3, 0.8), rm), 0.4); // hips

    // legs folded under
    for (lx, ly) in [(-1.9, -1.4), (1.6, -1.5)] {
        f.add(Ellipsoid(mc + rm * v(lx, ly, -0.8), v(1.1, 0.55, 0.45), rm), 0.3);
    }
    let mh = mc + rm * v(-3.2, -1.2, 0.9);
    f.add(Tube::new(&[mc + rm * v(-2.3, -0.4, 0.6), mh], &[1.0, 0.8], false), 0.4); // neck
    f.add(Ellipsoid(mh + v(0.6, -0.7, -0.15), v(0.75, 1.1, 0.7), rot(0.0, 0.0, 35.0)), 0.3); // head
    f.add(Ellipsoid(mh + v(1.0, -1.4, -0.35), v(0.6, 0.6, 0.5), rot(0.0, 0.0, 35.0)), 0.2); // muzzle
    for sg in [-1.0, 1.0] {
        let q = mh + v(0.6, -0.7, 0.3) + v(0.85, 0.6, 0.0) * sg * 0.75;
        f.add(Ellipsoid(q, v(0.6, fp(0.3, 0.46), 0.3), rot(0.0, sg * 20.0, 35.0)), 0.08); // ears

        // stubby horns
        f.add(Cone(q + v(0.0, 0.0, 0.25), q + v(-0.1 * sg, 0.1, 0.8), fp(0.3, 0.46), rf(0.2)), 0.05);
    }
    // tail
    f.add(
        even(
            &spline(&[mc + rm * v(3.2, 0.2, 0.3), mc + rm * v(3.8, 0.9, -0.6), mc + rm * v(3.4, 1.8, -0.95)], 2),
            fp(0.28, 0.47),
        ),
        0.08,
    );
    // toppled milk pail
    let mp = v(-4.8, -1.0, g + 0.9);
    let pa = v(1.0, -0.4, 0.15).unit();
    f.add(
        Func(
            |p: V3| {
                let (a, r) = (
                    (p[0] - mp[0]) * pa[0] + (p[1] - mp[1]) * pa[1] + (p[2] - mp[2]) * pa[2],
                    ((p[0] - mp[0]).powi(2) + (p[1] - mp[1]).powi(2) + (p[2] - mp[2]).powi(2)
                        - ((p[0] - mp[0]) * pa[0] + (p[1] - mp[1]) * pa[1] + (p[2] - mp[2]) * pa[2]).powi(2))
                    .max(0.0)
                    .sqrt(),
                );
                (r - (0.9 + 0.1 * a)).max(a.abs() - 0.9)
            },
            mp - V3::splat(1.5),
            mp + V3::splat(1.5),
        ),
        0.05,
    );
    f.sub(Sphere(mp + pa * 1.1, fp(0.75, 0.5)), 0.03);
    for t in [-0.5, 0.4] {
        f.add(Ring(mp + pa * t, pa.unit(), 0.95 + 0.1 * t, fp(0.15, 0.3)), 0.02);
    }
    // spilt milk
    f.add(
        Displace(
            Ellipsoid(mp + pa * 2.2 + v(0.0, 0.0, -0.9), v(1.4, 1.0, fp(0.4, 0.55)), M3::ID),
            |p: V3| 0.05 * nz.at(v(p[0] * 5.0, p[1] * 5.0, p[2])),
            0.06,
        ),
        0.1,
    );
    // the calf
    let bc = v(0.0, 0.5, g + 6.2);
    f.add(Ellipsoid(bc, v(1.7, 3.0, 1.6), M3::ID), 0.6); // body
    f.add(Ellipsoid(bc + v(0.0, -1.7, 0.2), v(1.6, 1.4, 1.75), M3::ID), 0.6); // deep chest

    // bony spine
    for i in (0..7).map(f64::from) {
        f.add(Sphere(bc + v(0.0, -1.8 + 0.6 * i, 1.55 - 0.05 * (i - 3.0).abs()), 0.38), 0.15);
    }
    for sx in [-1.0, 1.0] {
        // hip bones
        f.add(Sphere(bc + v(sx * 1.1, 2.2, 0.8), 0.55), 0.2);
    }
    // long, unsteady legs: knees and hocks, fetlocks above cloven hooves
    for (fy, sx, splay) in [(-1.8, -1.0, 0.6), (-1.8, 1.0, 0.9), (2.2, -1.0, 0.8), (2.2, 1.0, 0.5)] {
        let top = bc + v(sx * 0.9, fy, -0.8);
        let hf = v(top[0] + sx * splay, top[1] + (if fy > 0.0 { 0.4 } else { -0.3 }), g + 0.4);
        // foreleg: knee (carpus) bent slightly forward
        let j1 = if fy < 0.0 {
            v(top[0] + sx * splay * 0.45, top[1] - 0.25, g + 3.0)
        } else {
            // hindleg: hock jutting backward
            v(top[0] + sx * splay * 0.5, top[1] + 0.7, g + 2.9)
        };
        let fl = v(hf[0] - sx * 0.05, hf[1] + (if fy > 0.0 { 0.25 } else { -0.15 }), g + 1.1);
        let wob = v(0.12 * sx, 0.0, 0.0);
        f.add(Tube::new(&spline(&[top, (top + j1) / 2.0 + wob, j1], 2), &[0.75, 0.6, 0.5, 0.46, 0.44], false), 0.25);
        f.add(Tube::new(&[j1, (j1 + fl) / 2.0 - wob, fl], &[fp(0.42, 0.5), fp(0.36, 0.48), fp(0.38, 0.48)], false), 0.15);
        f.add(Tube::new(&[fl, hf], &[fp(0.38, 0.48), fp(0.36, 0.47)], false), 0.1);
        f.add(Sphere(j1, 0.52), 0.12); // knobbly knee / hock
        f.add(Sphere(fl, fp(0.42, 0.52)), 0.1); // fetlock
        for s in [-1.0, 1.0] {
            // cloven hoof
            f.add(Ellipsoid(hf + v(s * 0.22, -0.2, -0.1), v(fp(0.24, 0.3), 0.42, 0.3), M3::ID), 0.05);
        }
    }
    // short tail curving off to the side, with a tuft
    let tb = bc + v(0.0, 3.0, 0.8);
    let tq = spline(&[tb, tb + v(0.6, 0.6, -0.5), tb + v(1.4, 0.7, -1.2)], 2);
    f.add(even(&tq, fp(0.34, 0.48)), 0.1);
    f.add(Cone(tq[tq.len() - 1], tq[tq.len() - 1] + v(0.5, 0.1, -0.6), fp(0.42, 0.5), rf(0.25)), 0.08);
    // the head: a large, solemn old man's face
    let nk = bc + v(0.0, -2.6, 1.0);
    let hc = nk + v(0.0, -1.6, 1.3);
    f.add(Tube::new(&[nk, hc + v(0.0, 0.5, -0.4)], &[1.1, 0.9], false), 0.5);
    f.add(Ellipsoid(hc, v(1.25, 1.25, 1.35), M3::ID), 0.3); // skull
    let fc = hc + v(0.0, -1.0, -0.15);
    f.add(Ellipsoid(fc, v(1.15, 0.65, 1.3), M3::ID), 0.3); // broad human face
    f.add(Ellipsoid(fc + v(0.0, -0.5, 0.55), v(0.95, 0.3, 0.22), M3::ID), 0.15); // brow ridge

    // lined forehead
    for z in [0.95, 1.18] {
        f.add(even(&[fc + v(-0.65, -0.42, z), fc + v(0.0, -0.52, z + 0.06), fc + v(0.65, -0.42, z)], fp(0.14, 0.4)), 0.06);
    }
    for sx in [-1.0, 1.0] {
        let e = fc + v(sx * 0.42, -0.6, 0.3);
        f.sub(Sphere(e, 0.25), 0.05);
        f.add(Sphere(e + v(0.0, 0.06, -0.02), fp(0.17, 0.2)), 0.02); // eyes

        // heavy lids drooping at the outer corners
        f.add(Ellipsoid(e + v(sx * 0.04, -0.08, 0.13), v(0.3, 0.16, fp(0.12, 0.16)), rot(0.0, sx * 18.0, 0.0)), 0.03);
        // brows raised in sorrow at the inner ends
        f.add(even(&[e + v(-sx * 0.12, -0.05, 0.38), e + v(sx * 0.3, 0.0, 0.25)], fp(0.16, 0.36)), 0.05);
        // deep folds by the mouth
        f.add(
            even(
                &spline(&[fc + v(sx * 0.32, -0.7, -0.15), fc + v(sx * 0.5, -0.62, -0.55), fc + v(sx * 0.45, -0.58, -0.85)], 2),
                fp(0.13, 0.38),
            ),
            0.05,
        );
        f.add(Sphere(fc + v(sx * 0.62, -0.48, -0.1), 0.3), 0.12); // cheekbones

        // floppy calf ears
        f.add(
            Ellipsoid(hc + v(sx * 1.45, 0.0, 0.2), v(0.85, fp(0.32, 0.52), fp(0.34, 0.52)), rot(0.0, sx * -30.0, sx * 20.0)),
            0.12,
        );
    }
    f.add(Tube::new(&[fc + v(0.0, -0.62, 0.35), fc + v(0.0, -0.85, -0.2)], &[0.2, 0.26], false), 0.08); // nose bridge
    f.add(Ellipsoid(fc + v(0.0, -0.85, -0.3), v(0.32, 0.22, 0.2), M3::ID), 0.06); // nose tip
    f.add(Ellipsoid(fc + v(0.0, -0.66, -0.58), v(0.38, 0.14, 0.1), M3::ID), 0.04); // upper lip
    f.add(Ellipsoid(fc + v(0.0, -0.62, -0.82), v(0.33, 0.14, 0.11), M3::ID), 0.04); // lower lip
    f.sub(Ellipsoid(fc + v(0.0, -0.72, -0.7), v(0.28, 0.12, fp(0.06, 0.1)), M3::ID), 0.02); // lips parted, about to speak
    f.add(Ellipsoid(fc + v(0.0, -0.45, -1.2), v(0.45, 0.35, 0.3), M3::ID), 0.15); // chin
    let head_top = ps[2] + 13.2 - h;
    Ok(Built { info: vec![("head_top", head_top)], ..on_base(cfg, f, DIAM, Style::Earth, SEED)?.into() })
}

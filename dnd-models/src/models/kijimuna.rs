//! Kijimuna, Medium, 25 mm base: the banyan-tree sprite of Okinawan folklore, a mischievous child-sized spirit
//! with a wild mane of red hair, living in old gajumaru (banyan) trees. It loves fishing and eats only the left eye of
//! each fish, befriends people and brings them luck, but hates octopus and chickens. It stands on a knot of banyan
//! roots below its tree's curtain of hanging aerial roots, holding up a fish it has just caught in one hand and a
//! little fishing rod in the other, grinning.
use crate::bases::{base_dims, Style};
use crate::geom::{v, M3, UP, V3};
use crate::kits::common::on_base;

use crate::kits::undead::{even, spline};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 2323;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 21.0), cfg.vox(fp(0.088, 0.092)));
    let nz = Noise3::new(0.8, SEED);
    let mut rng = Rng::new(SEED);
    let g = h + 0.2;
    let bark = |p: V3| 0.1 * nz.at(v(p[0] * 2.5, p[1] * 2.5, p[2] * 0.7));

    // the banyan: braided trunk of fused stems
    let tb = v(2.5, 5.0, g - 0.3);
    // separate stems twisting round each other, grooved between, with bark
    for j in 0..5 {
        let a0 = j as f64 * 2.0 * PI / 5.0;
        let ps = (0..5)
            .map(|z| tb + v(1.85 * (a0 + 0.55 * z as f64 / 4.0).cos(), 1.45 * (a0 + 0.55 * z as f64 / 4.0).sin(), 4.0 * z as f64))
            .collect::<Vec<_>>();
        f.add(
            Displace(
                Tube::new(&spline(&ps, 3), &(0..13).map(|i| 1.12 - 0.03 * i as f64).collect::<Vec<_>>(), false),
                &bark,
                0.12,
            ),
            0.18,
        );
    }
    // the heartwood the stems wrap
    f.add(Tube::new(&[tb + v(0.0, 0.0, 0.5), tb + v(0.0, 0.0, 15.0)], &[1.0, 0.9], false), 0.2);
    // roots flaring over the ground
    for a in [-160.0_f64, -120.0, -70.0, -20.0, 30.0, 90.0, 150.0] {
        let r = a.to_radians();
        let d = v(r.cos(), r.sin(), 0.0);
        let b = tb + v(0.0, 0.0, 2.2) + d * 2.0;
        f.add(
            Tube::new(
                &spline(&[b, b + d * 2.4 + v(0.0, 0.0, -1.6), b + d * 4.0 + v(0.0, 0.0, -2.3)], 3),
                &[1.0, 0.85, 0.7, 0.6, 0.55, 0.5, 0.5],
                false,
            ),
            0.4,
        );
    }
    // canopy limbs
    let top = tb + v(0.0, 0.0, 14.5);
    let mut limbs = Vec::new();
    for (dx, dy, dz) in [(-8.0, -1.5, 2.6), (6.0, -2.0, 3.2), (-1.0, 3.0, 3.6)] {
        let e = top + v(dx, dy, dz);
        let ps = spline(&[top, top + v(dx * 0.45, dy * 0.45, dz * 0.9), e], 3);
        f.add(Tube::new(&ps, &[1.4, 1.2, 1.0, 0.9, 0.8, 0.75, 0.7], false), 0.4);
        limbs.push(ps);
    }
    // leaf clumps
    let spray = |p: V3| 0.07 * nz.at(p * 3.0);
    // layered sprays of leaves: flat tiers, offset, along each limb
    for ps in &limbs {
        for (i, p) in ps[2..].iter().step_by(2).copied().enumerate() {
            for (tier, (dz, sc)) in [(0.5, 1.0), (1.25, 0.75), (1.9, 0.5)].into_iter().enumerate() {
                let off = v(0.4 * (i as f64 * 2.1 + tier as f64).cos(), 0.4 * (i as f64 * 2.1 + tier as f64).sin(), dz);
                f.add(Displace(Ellipsoid(p + off, v(2.0 * sc + 0.3, 1.6 * sc + 0.3, fp(0.52, 0.62)), M3::ID), &spray, 0.08), 0.3);
            }
        }
    }
    // curtain of aerial roots hanging from the limbs: wavering, some forking, with thicker rooted bases
    let mut aerials = |p: V3, j: usize| {
        let q = v(p[0] + rng.uniform(-0.4, 0.4), p[1] + rng.uniform(-0.4, 0.4), g - 0.2);
        if q[0].hypot(q[1]) > (r_top - 1.2) {
            return;
        }
        let pts = [
            &[p][..],
            &[0.3, 0.55, 0.8]
                .map(|t| p + (q - p) * t + v(0.3 * (7.0 * t + j as f64).sin(), 0.25 * (5.0 * t + j as f64).cos(), 0.0)),
            &[q],
        ]
        .concat();
        f.add(Tube::new(&spline(&pts, 2), &[&[fp(0.36, 0.48); 8][..], &[fp(0.42, 0.52)]].concat(), false), 0.15);
        // flared, rooted base
        f.add(Cone(q + v(0.0, 0.0, 1.2), q, fp(0.42, 0.52), 0.85), 0.3);
        // a fork splitting off low down to root beside it
        if j % 2 == 0 {
            let fk = pts[3];
            let q2 = q + v(0.9 * (j as f64).cos(), 0.9 * (j as f64).sin(), 0.0);
            if q2[0].hypot(q2[1]) < (r_top - 1.2) {
                f.add(
                    Tube::new(
                        &spline(&[fk, (fk + q2) / 2.0 + v(0.2, 0.1, 0.2), q2], 2),
                        &[&[fp(0.32, 0.46); 4][..], &[0.5]].concat(),
                        false,
                    ),
                    0.12,
                );
                f.add(Cone(q2 + v(0.0, 0.0, 0.8), q2, fp(0.38, 0.5), 0.7), 0.25);
            }
        }
    };
    let l0 = &limbs[0];
    for (i, p) in (l0[2..l0.len() - 1].to_vec().iter().copied()).enumerate() {
        aerials(p, i);
    }
    for (i, p) in limbs[1][3..limbs[1].len() - 1].iter().step_by(2).copied().enumerate() {
        aerials(p, i + 5);
    }

    // the Kijimuna: a skinny child with a huge red mane
    let root = v(-1.5, -2.5, g);
    // a knot of gnarled roots it stands on, twisting over one another
    for j in 0..5 {
        let a1 = j as f64 * 2.0 * PI / 5.0 + 0.3;
        let d = v(a1.cos(), a1.sin(), 0.0);
        let sdv = v(-d[1], d[0], 0.0);
        let ps = [
            root + d * -1.6 + sdv * 0.5 + v(0.0, 0.5, 0.2),
            root + d * -0.2 + v(0.0, 0.5, 1.0),
            root + d * 1.2 - sdv * 0.6 + v(0.0, 0.5, 0.75),
            root + d * 2.4 - sdv * 0.3 + v(0.0, 0.5, 0.1),
        ];
        f.add(
            Displace(Tube::new(&spline(&ps, 3), &[0.55, 0.62, 0.66, 0.62, 0.58, 0.52, 0.48, 0.45, 0.42, 0.4], false), &bark, 0.1),
            0.25,
        );
    }
    for (dx, dy) in [(0.6, 0.2), (-0.8, 0.9), (0.2, 1.3)] {
        // knobs where the roots cross
        f.add(Sphere(root + v(dx, dy, 0.95), 0.55), 0.2);
    }
    let hip = root + v(0.0, 0.0, 5.3);
    for sx in [-1.0, 1.0] {
        let ft = root + v(sx * 0.9, -0.2, 1.05);
        let kn = hip + v(sx * 1.0, -0.5, -2.2);
        f.add(Tube::new(&[hip + v(sx * 0.5, 0.0, 0.0), kn, ft], &[0.55, fp(0.4, 0.52), fp(0.38, 0.5)], false), 0.2);
        // knobbly knee
        f.add(Sphere(kn, 0.48), 0.15);
        // bare foot
        f.add(Ellipsoid(ft + v(sx * 0.1, -0.5, -0.15), v(0.45, 0.85, 0.32), M3::ID), 0.15);
    }
    // round belly
    f.add(Ellipsoid(hip + v(0.0, -0.2, 1.1), v(1.25, 1.1, 1.5), M3::ID), 0.5);
    let ch = hip + v(0.0, 0.1, 2.6);
    f.add(Ellipsoid(ch, v(1.2, 0.85, 1.1), M3::ID), 0.5);
    // short grass skirt
    for j in 0..14 {
        let a = j as f64 * 2.0 * PI / 14.0;
        let p = hip + v(1.2 * a.cos(), 1.05 * a.sin(), 0.3);
        f.add(Cone(p, p + v(0.6 * a.cos(), 0.5 * a.sin(), -1.6), fp(0.36, 0.5), rf(0.25)), 0.1);
    }
    // long arms: right holds up a fish, left a little bent rod
    for sx in [-1.0, 1.0] {
        let sh = ch + v(sx * 1.15, 0.0, 0.6);
        let (el, hd) = if sx < 0.0 {
            let el = sh + v(-1.2, -0.6, 0.6);
            let hd = el + v(0.0, -0.6, 2.2);
            (el, hd)
        } else {
            let el = sh + v(0.9, -0.8, -1.4);
            let hd = el + v(0.3, -1.4, 0.4);
            (el, hd)
        };
        f.add(Tube::new(&[sh, el, hd], &[fp(0.45, 0.55), fp(0.36, 0.52), fp(0.35, 0.5)], false), 0.2);
        f.add(Sphere(hd, 0.45), 0.12);
        if sx < 0.0 {
            // fish held up by the tail
            let fh = hd + v(0.0, 0.0, 0.3);
            f.add(Cone(fh, fh + v(-0.2, -0.2, -0.3), 0.25, rf(0.25)), 0.05);
            for (t, w) in [(0.6, 0.35_f64), (1.4, 0.55), (2.2, 0.6), (2.9, 0.45)] {
                f.add(
                    Ellipsoid(
                        fh + v(-0.2 * t / 3.0, -0.2, -0.3 - t),
                        v((w * 0.55).max(fp(0.2, 0.48)), w.max(fp(0.3, 0.5)), 0.55),
                        M3::ID,
                    ),
                    0.25,
                );
            }
            // tail fin
            f.add(Cone(fh + v(-0.2, -0.2, -0.1), fh + v(-0.2, -0.2, 0.8), 0.55, rf(0.3)), 0.08);
            // the eye
            f.sub(Sphere(fh + v(-0.3, -0.75, -3.0), if rf(0.15) == 0.15 { 0.15 } else { 0.18 }), 0.02);
        } else {
            let rb = hd + v(-0.3, 0.3, -0.6);
            // bowed rod, bending over at the tip
            let rod =
                spline(&[rb, hd + v(0.7, -0.8, 1.8), hd + v(1.9, -1.9, 3.5), hd + v(3.4, -2.6, 3.9), hd + v(4.3, -3.0, 3.3)], 3);
            f.add(
                Tube::new(
                    &rod,
                    &(0..rod.len())
                        .map(|i| (0.4 - 0.12 * i as f64 / (rod.len() as f64 - 1.0)).max(fp(0.28, 0.46)))
                        .collect::<Vec<_>>(),
                    false,
                ),
                0.08,
            );
            let rt = rod[rod.len() - 1];
            // the tip's eye
            f.add(Sphere(rt, fp(0.33, 0.5)), 0.04);
            let wp = v(rt[0] + 0.5, rt[1] - 0.6, g + 0.25);
            // the line, hanging clear of the rod to the water
            f.add(even(&[rt, (rt + wp) / 2.0 + v(0.15, -0.1, 0.0), wp], fp(0.31, 0.52)), 0.03);
            // a little pool where it enters the water
            f.add(Ellipsoid(wp + v(0.0, 0.0, -0.2), v(1.3, 1.1, 0.35), M3::ID), 0.2);
            for rr in [0.55, 1.0] {
                // ripples
                f.add(Ring(wp + v(0.0, 0.0, 0.13), UP, rr, fp(0.12, 0.2)), 0.03);
            }
        }
    }
    // head with an enormous shaggy red mane
    let hc = ch + v(0.0, -0.2, 2.4);
    f.add(even(&[ch + v(0.0, 0.0, 0.8), hc], 0.6), 0.3);
    f.add(Ellipsoid(hc, v(1.25, 1.2, 1.25), M3::ID), 0.3);
    for sx in [-1.0, 1.0] {
        let e = hc + v(sx * 0.45, -1.0, 0.2);
        // big eyes
        f.add(Sphere(e, 0.33), 0.04);
        f.sub(Sphere(e + v(0.0, -0.25, 0.0), if rf(0.16) == 0.16 { 0.16 } else { 0.18 }), 0.02);
    }
    // nose
    f.add(Sphere(hc + v(0.0, -1.2, -0.15), 0.22), 0.08);
    // grin
    f.sub(Ellipsoid(hc + v(0.0, -1.15, -0.6), v(0.55, 0.3, if rf(0.12) == 0.12 { 0.12 } else { 0.2 }), M3::ID), 0.05);
    let n_h = cfg.choose(60, 38);
    // Fibonacci-spread shaggy locks, leaving the face clear
    for j in 0..n_h {
        let zc = 1.0 - 2.0 * (j as f64 + 0.5) / n_h as f64;
        let a = j as f64 * PI * (3.0 - 5.0_f64.sqrt());
        let rr = (1.0 - zc * zc).sqrt();
        let d = v(rr * a.cos(), rr * a.sin(), zc);
        if zc < -0.35 || d[1] < -0.35 && zc < 0.55 {
            continue;
        }
        let p = hc + d * 0.95;
        let out = (d + v(0.0, 0.15, -0.35)).unit();
        let l = 1.5 + 0.4 * (j * 7 % 3) as f64 / 2.0;
        f.add(
            Tube::new(
                &spline(&[p, p + out * l * 0.5 + v(0.0, 0.0, 0.2), p + out * l], 2),
                &[0.6, 0.55, 0.48, 0.4, 0.32].map(|r: f64| r.max(fp(0.3, 0.55))),
                false,
            ),
            fp(0.25, 0.35),
        );
    }
    let head_top = top[2] + 5.2 - h;

    // coral stones on the shore
    for (x, y, s) in [(7.5, -4.5, 1.1), (-7.5, -4.0, 0.9), (4.0, -8.6, 0.85)] {
        f.add(Displace(Ellipsoid(v(x, y, g + 0.1), v(s * 1.2, s, s * 0.7), M3::ID), |p: V3| 0.12 * nz.at(p * 5.0), 0.15), 0.2);
    }
    figure(on_base(cfg, f, DIAM, Style::Rocky, SEED)?, &[("head_top", head_top)])
}

//! Sunakake-baba, Medium, 25 mm base: the sand-throwing hag of Japanese folklore (Nara and Hyogo), an old
//! woman who hides in the trees by lonely shrines and throws sand down on people walking beneath. She crouches
//! on a crooked branch of an old pine by a shrine path, cackling, one hand flinging a stream of sand that pours
//! down to the path in a widening plume, the other gripping the trunk; a little bag of sand hangs at her waist,
//! and sand lies heaped on a stone lantern below.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::on_base;
use crate::kits::undead::{even, spline};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 2727;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 23.5), cfg.vox(fp(0.08, 0.086)));
    let nz = Noise3::new(0.6, SEED);
    let mut rng = Rng::new(SEED);
    let g = h + 0.2;
    let tc = v(5.0, 4.5, 0.0);
    // plated pine bark: raised scales split by fissures
    let plates = |p: V3| {
        let th = (p[1] - tc[1]).atan2(p[0] - tc[0]);
        fp(0.14, 0.08) * (fp(3.0, 1.8) * (p[2] * 1.7 + 0.9 * nz.at(p)).sin() * (th * 7.0 + 0.45 * p[2]).sin()).tanh()
            + 0.04 * nz.at(p * 3.0)
    };

    let bark = |p: V3| 0.12 * nz.at(v(p[0] * 1.5, p[1] * 1.5, p[2] * 0.5));

    // the old pine
    let trunk = spline(
        &[
            v(tc[0], tc[1], g - 0.5),
            v(tc[0] - 0.5, tc[1], g + 7.0),
            v(tc[0] + 0.3, tc[1] - 0.3, g + 14.0),
            v(tc[0] - 0.3, tc[1] + 0.2, g + 20.0),
        ],
        5,
    );
    let ns = trunk.len();
    f.add(
        Displace(
            Tube::new(&trunk, &(0..ns).map(|i| 1.9 - 0.9 * i as f64 / (ns as f64 - 1.0)).collect::<Vec<_>>(), false),
            &plates,
            0.2,
        ),
        0.3,
    );
    for a in [-140.0_f64, -60.0, 20.0, 100.0, 180.0] {
        let r = a.to_radians();
        let d = v(r.cos(), r.sin(), 0.0);
        let p0 = v(tc[0], tc[1], g + 2.0) + d * 1.4;
        f.add(
            Displace(
                Tube::new(
                    &spline(&[p0, p0 + d * 1.8 + v(0.0, 0.0, -1.2), p0 + d * 3.0 + v(0.0, 0.0, -1.8)], 3),
                    &[0.9, 0.75, 0.6, 0.5, 0.42, 0.38, 0.36].map(|r: f64| r.max(fp(0.36, 0.52))),
                    false,
                ),
                &bark,
                0.12,
            ),
            0.5,
        );
    }
    let br = spline(&[v(tc[0] - 0.4, tc[1], g + 11.0), v(2.0, 3.0, g + 11.8), v(-1.5, 1.8, g + 11.2), v(-4.8, 1.2, g + 12.4)], 4);
    let nb = br.len();
    // crooked branch
    f.add(
        Displace(
            Tube::new(&br, &(0..nb).map(|i| 1.0 - 0.45 * i as f64 / (nb as f64 - 1.0)).collect::<Vec<_>>(), false),
            &plates,
            0.2,
        ),
        0.4,
    );
    let bristle = |p: V3| fp(0.1, 0.05) * nz.at(p * 3.2);
    // bottlebrush needle clusters
    for (p, up) in [
        (br[br.len() - 1], v(-0.6, -0.2, 1.0)),
        (trunk[trunk.len() - 1], UP),
        (trunk[(ns as f64 * 0.75) as usize], v(0.7, 0.3, 0.6)),
    ] {
        let up = up.unit();
        let u0 = up.cross(v(1.0, 0.2, 0.0)).unit();
        let v0 = up.cross(u0);
        for j in 0..5 {
            let a = j as f64 * 2.0 * PI / 5.0 + 0.4;
            let d = (up * 1.0 + (u0 * a.cos() + v0 * a.sin()) * 0.9).unit();
            let q0 = p + d * 0.4;
            let q1 = p + d * rng.uniform(1.7, 2.3);
            // twig
            f.add(even(&[p, q0], fp(0.3, 0.5)), 0.1);
            // brush of needles
            f.add(Displace(Tube::new(&[q0, (q0 + q1) / 2.0, q1], &[0.6, 0.75, 0.55], false), &bristle, 0.16), 0.15);
        }
    }
    let head_top = trunk[trunk.len() - 1][2] + 2.6 - h;

    // the crouching old woman, enlarged and leaning out over the path
    let seat = br[(nb as f64 * 0.55) as usize] + v(0.0, 0.0, 0.9);
    let s = 1.3;
    // leaning forward, turned toward the path
    let rl = rot(0.0, 0.0, 25.0) * rot(16.0, 0.0, 0.0);
    let hg = |vs: V3| seat + rl * vs * s;
    let rag = |p: V3| 0.07 * nz.at(p * 2.0);
    // haunches in the kimono
    f.add(Displace(Ellipsoid(hg(v(0.0, 0.2, 0.6)), v(1.6, 1.3, 1.2) * s, rl), &rag, 0.08), 0.4);
    // bent back
    f.add(
        Displace(
            Tube::new(
                &spline(&[hg(v(0.0, 0.3, 0.8)), hg(v(0.0, -0.2, 2.6)), hg(v(0.0, -1.4, 3.6))], 3),
                &[1.5, 1.45, 1.4, 1.35, 1.3, 1.2, 1.1].map(|r: f64| r * s),
                false,
            ),
            &rag,
            0.08,
        ),
        0.6,
    );
    // knobbly knees up, bare feet gripping the branch
    for sx in [-1.0, 1.0] {
        let kn = hg(v(sx * 1.0, -1.4, 1.6));
        let ft = hg(v(sx * 0.8, -1.0, -0.5));
        f.add(Tube::new(&[hg(v(sx * 0.8, -0.2, 0.4)), kn, ft], &[0.6 * s, 0.45 * s, 0.38 * s], false), 0.25);
        f.add(Sphere(kn, 0.5 * s), 0.12);
        f.add(Ellipsoid(ft + rl * v(0.0, -0.3, -0.1) * s, v(0.4, 0.7, 0.28) * s, rl), 0.12);
        for j in 0..3 {
            // toes curled over
            f.add(
                Cone(
                    hg(v(sx * 0.8 - 0.25 + 0.25 * j as f64, -1.85, -0.55)),
                    hg(v(sx * 0.8 - 0.25 + 0.25 * j as f64, -1.95, -1.05)),
                    rf(0.22),
                    rf(0.2),
                ),
                0.04,
            );
        }
    }
    // sash
    f.add(Ring(hg(v(0.0, 0.1, 1.6)), (rl * v(0.0, 0.3, 1.0).unit()).unit(), 1.45 * s, fp(0.26, 0.42)), 0.05);
    let bag = hg(v(1.4, -0.6, 0.6));
    // cloth sand bag
    f.add(Displace(Ellipsoid(bag, v(0.6, 0.55, 0.75) * s, M3::ID), &rag, 0.08), 0.15);
    // its tie
    f.add(Ellipsoid(bag + v(0.0, 0.0, 0.75 * s), v(0.35, 0.3, 0.25) * s, M3::ID), 0.08);
    // head: hooked nose, toothy cackle, a wild matted white mane
    let hc = hg(v(0.0, -2.4, 4.3));
    let rh = rl;
    let fps = |vs: V3| hc + rh * vs * s;
    f.add(Cone(hg(v(0.0, -1.4, 3.6)), fps(v(0.0, 0.5, -0.8)), 0.5 * s, 0.5 * s), 0.25);
    f.add(Ellipsoid(hc, v(1.15, 1.25, 1.3) * s, rh), 0.2);
    for sx in [-1.0, 1.0] {
        let e = fps(v(sx * 0.45, -1.05, 0.25));
        f.sub(Ellipsoid(e, v(0.32, 0.24, 0.2) * s, rh), 0.05);
        // glinting eye
        f.add(Sphere(fps(v(sx * 0.45, -0.97, 0.25)), (0.17 * s).max(rf(0.17))), 0.02);
        // wicked brow
        f.add(
            Ellipsoid(fps(v(sx * 0.48, -1.05, 0.52)), v(0.36, fp(0.16, 0.3), fp(0.12, 0.28)) * s, rh * rot(0.0, -sx * 18.0, 0.0)),
            0.05,
        );
        // wrinkled cheek
        f.add(Ellipsoid(fps(v(sx * 0.7, -0.95, -0.35)), v(0.32, 0.22, 0.22) * s, rh), 0.1);
    }
    // hooked nose
    f.add(
        Tube::new(
            &spline(&[fps(v(0.0, -1.05, 0.2)), fps(v(0.0, -1.65, -0.1)), fps(v(0.0, -1.55, -0.55))], 2),
            &[0.28, 0.3, 0.28, 0.27, 0.26].map(|r: f64| (r * s).max(fp(0.3, 0.47))),
            false,
        ),
        0.1,
    );
    let mc = fps(v(0.0, -1.0, -0.78));
    // cackling mouth, wide open
    f.sub(Ellipsoid(mc, v(0.55, fp(0.4, 0.3), fp(0.3, 0.24)) * s, rh), 0.05);
    if !cfg.fdm {
        for x in [-0.24, 0.22] {
            // two snaggle teeth
            f.add(Cuboid(fps(v(x, -0.88, -0.6)), v(fp(0.17, 0.3), 0.3, 0.3) * s, 0.05, rh), 0.03);
        }
    }
    // pointed chin
    f.add(Ellipsoid(fps(v(0.0, -0.85, -1.25)), v(0.45, 0.35, 0.3) * s, rh), 0.15);
    let hair = |p: V3| fp(0.11, 0.06) * nz.at(p * 2.2);
    // matted mass of hair
    f.add(Displace(Ellipsoid(fps(v(0.0, 0.45, 0.45)), v(1.45, 1.35, 1.45) * s, rh), &hair, 0.2), 0.3);
    // wild matted locks springing out in every direction
    for _ in 0..22 {
        let a = rng.uniform(0.0, TAU);
        let el = rng.uniform(-0.35, 1.2);
        let d = v(a.cos() * el.cos(), a.sin() * el.cos() * 0.8 + 0.35, el.sin());
        if d[1] < -0.35 && d[2] < 0.6 {
            continue;
        }
        let d = d.unit();
        let root = fps(d.zip(v(1.1, 1.15, 1.2), |a, b| a * b) + v(0.0, 0.2, 0.3));
        let dw = rh * d;
        let l = rng.uniform(1.2, 2.1) * s;
        let kink = (dw.cross(UP) + V3::splat(1e-6)).unit() * rng.uniform(-0.4, 0.4);
        let lock = [root, root + dw * l * 0.5 + kink, root + dw * l + kink * 0.3 + v(0.0, 0.0, -0.25)];
        f.add(Displace(Tube::new(&lock, &[fp(0.55, 0.62), fp(0.46, 0.56), fp(0.38, 0.52)], false), &hair, 0.16), 0.2);
    }
    // arms: one gripping the trunk, one flung out scattering sand
    let hand = fps(v(-2.3, -1.3, 0.7));
    for (sx, hd) in [(1.0, v(tc[0] - 1.3, tc[1] - 0.9, g + 14.5)), (-1.0, hand)] {
        let sh = hg(v(sx * 1.2, -1.0, 3.2));
        let els = (sh + hd) / 2.0 + v(sx * 0.6, 0.4, -0.6);
        f.add(Tube::new(&[sh, els, hd], &[0.48 * s, 0.4 * s, 0.34 * s], false), 0.2);
        // ragged sleeve
        f.add(Displace(Ellipsoid(els + v(0.0, 0.3, -0.5), v(0.55, 0.7, 0.9) * s, M3::ID), &rag, 0.08), 0.2);
        f.add(Ellipsoid(hd, v(0.36, 0.3, 0.32) * s, M3::ID), 0.1);
        for j in 0..4 {
            let d = v(-sx * 0.6 + 0.3 * (j as f64 - 1.5), -0.8, 0.3 + (if sx < 0.0 { 0.4 } else { 0.0 })).unit();
            // bony fingers, splayed on the flinging hand
            f.add(Cone(hd + d * 0.3 * s, hd + d * 0.9 * s, rf(0.19), rf(0.17)), 0.04);
        }
    }
    let head_top = (head_top + h).max(hc[2] + 2.6 * s) - h;

    // the flung sand: a fanning spray that leaves the hand outward, arcs over and falls, thinning to grains at its edges
    let heap_c = v(-4.4, -5.2, 0.0);
    let out0 = v(heap_c[0] - hand[0], heap_c[1] - hand[1], 0.0).unit();
    let side0 = v(-out0[1], out0[0], 0.0);
    let gz = g + 0.5;
    let mut lands = Vec::new();
    for j in 0..7 {
        // 1 .. 1 across the fan
        let sp = (j as f64 - 3.0) / 3.0;
        let ang = sp * 55.0_f64.to_radians();
        let dirh = out0 * ang.cos() + side0 * ang.sin();
        let dist = 4.6 + 1.0 * (1.0 - sp.abs()) + 0.4 * (3.0 * j as f64).sin();
        // flung up and out before it falls
        let vz = 2.4;
        let hv = dirh * dist;
        let gs = 2.0 * (hand[2] + vz - gz);
        let mut pts =
            linspace(0.04, 1.0, 11).map(|t: f64| hand + hv * t + v(0.0, 0.0, vz * t - 0.5 * gs * t * t)).collect::<Vec<_>>();
        lands.push(pts[pts.len() - 1]);
        // the fan's edges break up into scattered grains
        if sp.abs() > 0.9 {
            for t in linspace(0.12, 0.9, cfg.choose(7, 5)) {
                let q = hand + hv * t + v(0.0, 0.0, vz * t - 0.5 * gs * t * t);
                f.add(Sphere(q, fp(0.36, 0.52)), 0.15);
            }
            pts = pts[..3].to_vec();
        }
        f.add(even(&pts, fp(0.3, 0.5)), 0.2);
        // grains peeling off the stream
        if !cfg.fdm {
            for t in [0.35, 0.6, 0.8] {
                let q =
                    hand + hv * t + v(0.0, 0.0, vz * t - 0.5 * gs * t * t) + side0 * 0.35 * (if j % 2 != 0 { 1.0 } else { -1.0 });
                f.add(Sphere(q, fp(0.33, 0.5)), 0.15);
            }
        }
    }
    // each stream raising a little cone of sand where it lands
    for q in lands.iter().copied() {
        f.add(Displace(Ellipsoid(v(q[0], q[1], g + 0.25), v(1.2, 1.2, 0.55), M3::ID), |p: V3| 0.08 * nz.at(p * 3.0), 0.1), 0.4);
    }

    // a stone lantern: base, pillar, platform, a fire box with windows, a kasa roof with curled corners, a jewel
    let lc = v(-6.6, 3.2, g);
    // kiso base
    f.add(Cuboid(lc + v(0.0, 0.0, 0.3), v(1.15, 1.15, 0.3), 0.12, M3::ID), 0.1);
    // sao pillar
    f.add(Cone(lc + v(0.0, 0.0, 0.5), lc + v(0.0, 0.0, 3.1), 0.55, 0.48), 0.1);
    // chudai platform
    f.add(Cuboid(lc + v(0.0, 0.0, 3.25), v(1.0, 1.0, 0.25), 0.12, M3::ID), 0.1);
    let fb = lc + v(0.0, 0.0, 4.05);
    // hibukuro fire box
    f.add(Cuboid(fb, v(fp(0.8, 0.95), fp(0.8, 0.95), 0.6), 0.1, M3::ID), 0.05);
    let ww = fp(0.38, 0.3);
    // FDM: recessed windows, not cut through (the core between them was too thin)
    let (wy, wd) = (fp(0.6, 1.0), fp(0.5, 0.42));
    // front window
    f.sub(Cuboid(fb + v(0.0, -wy, 0.05), v(ww, wd, 0.38), 0.06, M3::ID), 0.03);
    // back window
    f.sub(Cuboid(fb + v(0.0, wy, 0.05), v(ww, wd, 0.38), 0.06, M3::ID), 0.03);
    if !cfg.fdm {
        for sx in [-1.0, 1.0] {
            // round moon windows on the sides
            f.sub(even(&[fb + v(sx * fp(0.55, 0.65), 0.0, 0.05), fb + v(sx * 1.1, 0.0, 0.05)], fp(0.3, 0.28)), 0.03);
        }
    }
    let rb = lc + v(0.0, 0.0, 4.65);
    let rw = 1.65;
    // a square pyramidal roof
    let kasa = |p: V3| {
        let (qx, qy, qz) = (p[0] - rb[0], p[1] - rb[1], p[2] - rb[2]);
        let w = rw - 0.15 - (rw - 0.5) * ((qz - 0.3) / 0.9).clamp(0.0, 1.0);
        (qx.abs().max(qy.abs()) - w).max((0.1 - qz).max(qz - 1.2)) * 0.8
    };

    // eave slab
    f.add(Cuboid(rb + V3::splat(0.0), v(rw, rw, fp(0.3, 0.55)), 0.12, M3::ID), 0.05);
    f.add(Func(&kasa, rb - V3::splat(2.2), rb + V3::splat(2.2)), 0.08);
    // warabite: curled-up corners
    for (cx, cy) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let c0 = rb + v(cx * (rw - 0.15), cy * (rw - 0.15), 0.15);
        f.add(Cone(c0, c0 + v(cx * 0.3, cy * 0.3, 0.28), fp(0.34, 0.5), rf(0.24)), 0.1);
    }
    // hoju jewel
    f.add(Sphere(rb + v(0.0, 0.0, 1.35), 0.42), 0.1);
    f.add(Cone(rb + v(0.0, 0.0, 1.6), rb + v(0.0, 0.0, 2.05), 0.28, rf(0.12)), 0.05);

    // the victim's straw kasa, dropped on the path and half buried in sand, and a fallen walking stick
    let kh = v(0.4, -8.2, g + 0.2);
    let ka = v(0.3, -0.4, 1.0).unit();
    f.add(Cone(kh, kh + ka * 1.1, 2.0, 0.3), 0.15);
    // sand drifted over its brim
    f.add(Displace(Ellipsoid(kh + v(-1.0, 0.6, 0.1), v(1.1, 0.8, 0.45), M3::ID), |p: V3| 0.1 * nz.at(p * 3.0), 0.12), 0.4);
    // walking stick
    f.add(Cone(v(2.4, -6.0, g + 0.15), v(4.6, -8.0, g + 0.15), rf(0.3), rf(0.3)), 0.08);
    figure(on_base(cfg, f, DIAM, Style::Earth, SEED)?, &[("head_top", head_top)])
}

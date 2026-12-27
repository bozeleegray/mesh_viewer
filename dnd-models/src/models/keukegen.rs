//! Keukegen, Small, 25 mm base: the hairy-hairy-hairy yokai of Japanese folklore (Toriyama Sekien), a small creature
//! like a dog-sized ball of long, matted hair, that lives in the damp, dark crawlspaces under old houses and brings
//! sickness to the household. It shuffles out from under the raised floor of an old house, a shaggy heap of long hair
//! with only two glinting eyes and a little nose peeking out, its feet hidden, dust balls and a mouldy wooden bowl
//! around it, mushrooms sprouting from the damp posts.
//!
//! Built directly as one signed-distance field in the 25 mm frame: a narrow veranda edge (engawa, boards running along it
//! on a sill beam, short posts and foundation stones) leaving a dark crawlspace, with a step stone in front and cobwebs
//! strung between the posts and the sill; the keukegen: a lumpy round body covered in clumps of fine, wavy, tangled
//! strands that sweep to the ground with curled, matted tips, stray strands crossing between clumps and dust balls caught
//! in the hair; the hair parts wide over a hollow face with two raised glinting dome eyes and a small nose, two tiny paws
//! peeking from under the hair; a centipede scurrying out from under the floor, dust balls, a mouldy bowl, clusters of
//! mushrooms on the posts, the foundation stones and the step stone.
//!
//! Base (earth): a damp crawlspace.
//!
//! Folklore creature (no SRD statistics).
//!
//! Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, v, M3, V3};
use crate::kits::figure::{arange, mushroom, on_base};
use crate::kits::undead::{even, spline};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cuboid, Displace, Ellipsoid, Field, Func, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 10303;
    let (_, h, r_top) = base_dims(DIAM);
    let rf = |r| cfg.r_feature(r);
    let fp = |a, b| cfg.pick(a, b);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 12.0), cfg.vox(0.065));
    let nz = Noise3::new(0.8, SEED);
    let mut rng = Rng::new(SEED);
    let g = h + 0.2;
    // a narrow veranda edge (engawa) at the back, on a sill beam, short posts and foundation stones
    let fz = g + 6.2;
    let ye = 6.0; // front edge of the veranda
    f.add(Cuboid(v(0.0, ye + 1.4, fz), v(12.5, 1.4, 0.45), 0.05, M3::ID), 0.03); // veranda deck

    // boards running along the veranda
    for y in arange(ye + 0.7, ye + 2.7, 0.7) {
        f.sub(Cuboid(v(0.0, y, fz + 0.45), v(12.5, fp(0.07, 0.15), 0.12), 0.02, M3::ID), 0.01);
    }
    // board butt joints
    for x in [-9.3, -3.1, 3.1, 9.3] {
        f.sub(Cuboid(v(x, ye + 1.4, fz + 0.45), v(fp(0.07, 0.15), 1.4, 0.12), 0.02, M3::ID), 0.01);
    }
    f.add(Cuboid(v(0.0, ye + 0.35, fz - 0.75), v(12.5, 0.45, 0.4), 0.05, M3::ID), 0.03); // sill beam
    let (mut posts, mut stones) = (Vec::new(), Vec::new());
    for x in [-6.0, 0.0, 6.0] {
        let p = v(x, ye + 0.6, g);
        // foundation stone
        f.add(Displace(Ellipsoid(p + v(0.0, 0.0, 0.4), v(1.15, 1.05, 0.8), M3::ID), |p: V3| 0.12 * nz.at(p * 3.0), 0.15), 0.2);
        f.add(Cuboid(p + v(0.0, 0.0, 3.3), v(0.55, 0.55, 2.9), 0.05, M3::ID), 0.03); // short post
        posts.push(p);
        stones.push(p + v(0.0, 0.0, 0.4));
    }
    // the step stone (kutsunugi-ishi) in front of the veranda
    let ss = v(-6.8, 2.6, g);
    f.add(Displace(Cuboid(ss + v(0.0, 0.0, 0.75), v(1.9, 1.25, 0.75), 0.45, M3::ID), |p: V3| 0.1 * nz.at(p * 2.5), 0.12), 0.15);
    // cobwebs strung in the corners between the posts and the sill beam
    let wr = fp(0.3, 0.5);
    for (x, sx) in [(-6.0, 1.0), (6.0, -1.0), (0.0, 1.0)] {
        let cw = v(x + sx * 0.55, ye + 0.15, fz - 1.15);
        let l = if x != 0.0 { 2.6 } else { 2.1 };
        let spokes = linspace(0.08, PI / 2.0 - 0.08, 4).map(|a| cw + v(sx * l * a.cos(), 0.0, -l * a.sin())).collect::<Vec<_>>();
        for q in spokes.iter().copied() {
            f.add(Tube::new(&[cw, q], &[wr, wr], false), 0.02);
        }
        let rings: &[f64] = match (cfg.fdm, x != 0.0) {
            (false, true) => &[1.1, 2.3],
            (false, false) => &[0.9, 1.85],
            (true, true) => &[1.8],
            (true, false) => &[1.5],
        };
        for &rr in rings {
            let arc = linspace(0.0, PI / 2.0, 6).map(|a| cw + v(sx * rr * a.cos(), 0.0, -rr * a.sin())).collect::<Vec<_>>();
            // sagging threads
            let arc = arc
                .iter()
                .copied()
                .enumerate()
                .map(|(i, q)| cw + (q - cw) * (1.0 - 0.07 * (i as f64 * PI / 5.0).sin()))
                .collect::<Vec<_>>();
            f.add(even(&arc, wr), 0.04);
        }
    }
    // mushrooms clustered on the damp posts, the stones and the step stone
    for (i, p) in posts.iter().copied().enumerate() {
        for (dz, s, ax) in [(1.6, 0.85, -0.5), (2.4, 0.7, 0.5), (3.3, 0.6, -0.3), (1.2, 0.6, 0.55)] {
            if i == 1 && dz > 3.0 {
                continue;
            }
            for o in mushroom(cfg, p + v(ax, -0.5, dz), v(ax * 1.4, -0.6, 0.35), s) {
                f.apply_op(&o);
            }
        }
    }
    for st in stones.iter().copied() {
        for (dx, s) in [(-0.8, 0.7), (0.75, 0.6)] {
            for o in mushroom(cfg, st + v(dx, -0.6, 0.1), v(dx * 0.5, -0.4, 1.0), s) {
                f.apply_op(&o);
            }
        }
    }
    for (dx, dy, s) in [(-1.5, 0.7, 0.8), (-0.6, 0.95, 0.6), (1.5, 0.8, 0.65)] {
        for o in mushroom(cfg, ss + v(dx, dy, 1.3), v(dx * 0.3, dy * 0.3, 1.0), s) {
            f.apply_op(&o);
        }
    }
    // a centipede scurrying out from under the floor
    let cp = (0..13).map(f64::from).map(|i| v(2.8 + 0.42 * i, ye - 2.2 + 0.9 * (i * 0.55).sin(), g + 0.3)).collect::<Vec<_>>();
    for (i, q) in cp.iter().copied().enumerate() {
        let t = (cp[(i + 1).min(12)] - cp[i.saturating_sub(1)]).unit();
        let nrm = v(-t[1], t[0], 0.0);
        f.add(Ellipsoid(q, if i != 0 { v(0.32, 0.32, 0.28) } else { v(0.36, 0.36, 0.3) }, M3::ID), 0.12);
        if 0 < i && i < 12 {
            for sd in [-1.0, 1.0] {
                let ph = 0.35 * sd * (if i % 2 != 0 { 1.0 } else { -1.0 });
                let tip = q + nrm * sd * 0.75 + t * ph + v(0.0, 0.0, -0.32);
                f.add(even(&[q, q + nrm * sd * 0.45 + v(0.0, 0.0, 0.12), tip], rf(0.15)), 0.03);
            }
        }
    }
    let (h0, tt) = (cp[0], (cp[0] - cp[1]).unit());
    let nrm = v(-tt[1], tt[0], 0.0);
    for sd in [-1.0, 1.0] {
        // antennae
        f.add(
            even(
                &spline(
                    &[h0, h0 + tt * 0.6 + nrm * sd * 0.3 + v(0.0, 0.0, 0.15), h0 + tt * 1.1 + nrm * sd * 0.7 + v(0.0, 0.0, 0.05)],
                    2,
                ),
                rf(0.15),
            ),
            0.03,
        );
    }
    // the keukegen: a heap of long, tangled, dusty hair
    let c = v(0.0, 0.2, g);
    let cb = c + v(0.0, 0.0, 2.6);
    f.add(Displace(Ellipsoid(cb, v(2.8, 2.6, 2.6), M3::ID), |p: V3| 0.15 * nz.at(p * 2.0), 0.2), 0.5);
    let (r0, r1) = (fp(0.36, 0.42), fp(0.3, 0.38));
    let nc = 80;
    let mut tips = Vec::new();
    // clumps of fine strands drooping to the ground
    for j in (0..nc).map(f64::from) {
        let zc = 1.0 - 1.3 * (j + 0.5) / nc as f64;
        let a = j * PI * (3.0 - 5f64.sqrt()) + rng.uniform(-0.15, 0.15);
        let rr = (1.0 - zc * zc).max(0.0).sqrt();
        let d = v(rr * a.cos(), rr * a.sin(), zc);
        if d[1] < -0.35 && -0.35 < zc && zc < 0.7 && d[0].abs() < 0.72 {
            continue; // leave a wide parting for the face
        }
        let p = cb + d.zip(v(2.55, 2.35, 2.35), |a, b| a * b);
        let out = (v(d[0], d[1], 0.0) + v(0.0, 0.0, 0.0001)).unit();
        let side = v(-out[1], out[0], 0.0);
        let reach = 1.0 + 0.6 * rng.unit();
        let ctip = v(p[0] + out[0] * reach, p[1] + out[1] * reach, 0.0) + side * rng.normal(0.0, 0.4);
        let ns = if cfg.fdm { 2 } else { rng.integers(2, 4) as i32 };
        for s_ in (0..ns).map(f64::from) {
            let jit = rng.normal3(0.0, 0.28);
            let root = p + side * (s_ - f64::from(ns - 1) / 2.0) * 0.45 + jit.zip(v(1.0, 1.0, 0.5), |a, b| a * b);
            let mid = root + out * (0.7 + 0.3 * rng.unit()) + side * rng.normal(0.0, 0.35) + v(0.0, 0.0, -0.8 - 0.6 * rng.unit());
            let tz = g + 0.15 + 0.6 * rng.unit() * (if zc > 0.2 { 1.0 } else { 0.4 });
            let tip = v(ctip[0], ctip[1], tz) + side * rng.normal(0.0, 0.35) + out * rng.normal(0.0, 0.2);
            let curl = tip + side * rng.choice(&[-1.0, 1.0]) * 0.45 + out * 0.25 + v(0.0, 0.0, 0.15); // curled, matted tip
            let wav = (mid + tip) / 2.0 + side * rng.normal(0.0, 0.3) + out * 0.25; // wavy, tangled lie
            let qq = spline(&[root, mid, wav, tip, curl], 3);
            f.add(Tube::new(&qq, &linspace(r0, r1, qq.len()).collect::<Vec<_>>(), false), 0.12);
            tips.push(tip);
        }
    }
    // stray strands tangled across neighbouring clumps
    for i in (0..(tips.len() - 6)).step_by(5) {
        let (a_, b) = (tips[i], tips[i + 6]);
        if (a_ - b).len() > 3.5 {
            continue;
        }
        let mut m_ = (a_ + b) / 2.0 + v(0.0, 0.0, 0.6 + 0.5 * rng.unit());
        m_ += (v(m_[0] - c[0], m_[1] - c[1], 0.0) + V3::splat(0.0001)).unit() * 0.3;
        f.add(even(&spline(&[a_, m_, b], 3), r1), 0.1);
    }
    // dust balls and fluff caught in the hair
    for _ in 0..14 {
        let a = rng.uniform(0.0, 2.0 * PI);
        let zc = rng.uniform(-0.1, 0.8);
        let d = v((1.0 - zc * zc).sqrt() * a.cos(), (1.0 - zc * zc).sqrt() * a.sin(), zc);
        if d[1] < -0.35 && d[0].abs() < 0.75 && zc < 0.7 {
            continue;
        }
        f.add(
            Displace(Sphere(cb + d.zip(v(2.9, 2.7, 2.7), |a, b| a * b), fp(0.38, 0.5)), |p: V3| 0.08 * nz.at(p * 8.0), 0.1),
            0.12,
        );
    }
    // the face in the parting: a dark hollow, two glinting dome eyes and a little nose
    let fc = c + v(0.0, -2.35, 3.0);
    f.sub(Ellipsoid(fc + v(0.0, -0.6, 0.05), v(1.35, 0.6, 1.0), M3::ID), 0.3); // parted hollow
    f.add(Ellipsoid(fc + v(0.0, 0.1, 0.0), v(1.1, 0.4, 0.85), M3::ID), 0.25); // face patch
    for sx in [-1.0, 1.0] {
        let e = fc + v(sx * 0.48, -0.32, 0.18);
        f.sub(Sphere(e + v(0.0, -0.05, 0.0), 0.5), 0.05); // socket
        f.add(Sphere(e, 0.38), 0.03); // raised dome eye
        f.add(Sphere(e + v(sx * -0.08, -0.22, 0.17), rf(0.16)), 0.03); // glint

        // fringe swept aside
        f.add(
            Tube::new(
                &spline(
                    &[
                        fc + v(sx * 0.15, 0.1, 1.25),
                        fc + v(sx * 0.9, -0.25, 0.95),
                        fc + v(sx * 1.35, -0.35, 0.2),
                        fc + v(sx * 1.5, -0.4, -0.8),
                    ],
                    2,
                ),
                &linspace(0.42, 0.34, 7).collect::<Vec<_>>(),
                false,
            ),
            0.12,
        );
        f.add(
            Tube::new(
                &spline(
                    &[
                        fc + v(sx * 0.4, 0.15, 1.3),
                        fc + v(sx * 1.15, -0.1, 1.05),
                        fc + v(sx * 1.75, -0.2, 0.3),
                        fc + v(sx * 1.9, -0.2, -0.9),
                    ],
                    2,
                ),
                &linspace(0.4, 0.32, 7).collect::<Vec<_>>(),
                false,
            ),
            0.12,
        );
    }
    f.add(Sphere(fc + v(0.0, -0.42, -0.32), 0.24), 0.05); // little nose

    // two tiny paws peeking out
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(c + v(sx * 1.0, -2.6, 0.35), v(0.42, 0.55, 0.3), M3::ID), 0.1);
        for k_ in (0..3).map(f64::from) {
            f.add(Sphere(c + v(sx * 1.0 + (k_ - 1.0) * 0.2, -3.05, 0.3), if rf(0.17) == 0.17 { rf(0.17) } else { 0.2 }), 0.02);
        }
    }
    let head_top = fz + 0.45 - h;
    // dust balls and a mouldy bowl
    for (x, y, s) in [(-4.5, -5.5, 0.7), (4.5, -5.8, 0.6), (-8.5, -2.0, 0.55), (7.5, -2.5, 0.75)] {
        f.add(Displace(Sphere(v(x, y, g + s * 0.6), s), |p: V3| 0.12 * nz.at(p * 6.0), 0.15), 0.15);
    }
    let bw = v(4.0, -8.0, g);
    f.add(
        Func(
            |p: V3| {
                (((p[0] - bw[0]).powi(2) + (p[1] - bw[1]).powi(2) + (p[2] - bw[2] - 1.1).powi(2)).sqrt() - 1.2)
                    .max(p[2] - (bw[2] + 1.0))
            },
            bw - V3::splat(1.6),
            bw + V3::splat(1.6),
        ),
        0.05,
    );
    // mould
    f.add(Displace(Ellipsoid(bw + v(0.0, 0.0, 0.9), v(0.8, 0.8, 0.25), M3::ID), |p: V3| 0.08 * nz.at(p * 6.0), 0.1), 0.05);
    if cfg.fdm {
        f.map(|_, d| d - 0.2);
    }
    Ok(Built { info: vec![("head_top", head_top)], ..on_base(cfg, f, DIAM, Style::Earth, SEED)?.into() })
}

//! Hyakume, Medium, 25 mm base: the hundred-eyed yokai of Japanese folklore, a round, fleshy creature covered
//! in eyes that lives in temple precincts and keeps watch at night; if someone approaches, an eye flies off and
//! clings to them. It squats under the eaves of a temple gate on its stubby legs, a lump of furred flesh studded
//! with eyes of every size all staring different ways, one eye floating loose above it on a wisp, a pair of
//! stubby clawed hands planted on the stone step.
use crate::bases::{base_dims, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::on_base;
use crate::kits::undead::{even, spline};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

/// An eye at surface point c with outward normal out, radius r, gaze offset `look` (in the tangent plane).
/// kind: open, closed (a lid drawn over it with a lash line), bloodshot (veins over the white), lashed.
fn eye(cfg: &Cfg, f: &mut Field, c: V3, out: V3, r: f64, look: V3, lids: bool, kind: &str) {
    let rf = |r| cfg.r_feature(r);
    let up = if out[2].abs() < 0.95 { (UP - out * out[2]).unit() } else { v(0.0, 1.0, 0.0) };
    let side = out.cross(up).unit();
    if kind == "closed" {
        f.sub(Sphere(c + out * r * 0.25, r * 1.05), 0.06);
        // the lid, drawn down over the eye
        f.add(Sphere(c - out * r * 0.12, r * 1.02), 0.05);
        // a shallow lash line
        f.sub(
            even(
                &linspace(-0.85, 0.85, 7)
                    .map(|x: f64| c + out * r * 1.12 + side * x * r - up * (0.15 * r + 0.18 * r * (1.0 - x * x)))
                    .collect::<Vec<_>>(),
                0.36,
            ),
            0.05,
        );
        f.add(Ring(c + out * r * 0.05, out.unit(), r * 1.02, (r * 0.2).max(rf(0.33))), 0.06);
        return;
    }
    // socket
    f.sub(Sphere(c + out * r * 0.25, r * 1.05), 0.06);
    // eyeball
    f.add(Sphere(c - out * r * 0.15, r), 0.03);
    let g = (out + look).unit();
    // iris
    f.add(Sphere(c - out * r * 0.15 + g * r * 0.72, r * 0.45), 0.02);
    // pupil
    f.sub(Sphere(c - out * r * 0.15 + g * r * 1.08, (r * 0.22).max(0.17)), 0.02);
    if lids {
        // lid rim
        f.add(Ring(c + out * r * 0.05 + up * r * 0.15, out.unit(), r * 1.02, (r * 0.24).max(rf(0.33))), 0.06);
    }
    // veins creeping in over the white from the rim
    if kind == "bloodshot" && !cfg.fdm {
        let e0 = c - out * r * 0.15;
        for a in linspace(0.3, TAU, 5) {
            let d = side * a.cos() + up * a.sin();
            let pts = [
                e0 + (out * 0.55 + d * 0.85).unit() * r * 0.86,
                e0 + (out * 0.75 + d * 0.65 + side * 0.15).unit() * r * 0.86,
                e0 + (out * 0.9 + d * 0.43).unit() * r * 0.86,
            ];
            // raised veins, sunk so they stand only a little proud
            f.add(even(&pts, 0.3), 0.04);
        }
    }
    if kind == "lashed" && !cfg.fdm {
        for x in linspace(-0.6, 0.6, 3) {
            let q = c + out * r * 0.2 + up * r * (1.12 - 0.15 * x * x) + side * x * r;
            f.add(Cone(q, q + up * 0.45 + out * 0.3 + side * x * 0.3, 0.33, 0.29), 0.03);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1100;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 17.0), cfg.vox(0.075));
    let nz = Noise3::new(1.0, SEED);
    let mut rng = Rng::new(SEED);
    let g = h + 0.2;

    // granite step and the gate pillar
    // step
    f.add(Cuboid(v(0.0, 3.5, g + 0.4), v(11.0, 4.5, 0.55), 0.25, M3::ID), 0.2);
    let st = g + 0.95;
    let pc = v(6.6, 6.4, 0.0);
    // pillar base stone
    f.add(Cuboid(v(pc[0], pc[1], st + 0.6), v(1.8, 1.8, 0.6), 0.25, M3::ID), 0.2);
    // round wooden pillar
    f.add(
        Displace(
            Cone(v(pc[0], pc[1], st + 1.0), v(pc[0], pc[1], st + 15.0), 1.25, 1.15),
            |p: V3| 0.05 * nz.at(v(p[0] * 3.0, p[1] * 3.0, p[2] * 0.4)),
            0.06,
        ),
        0.2,
    );
    for z in [st + 4.0, st + 11.0] {
        // iron bands
        f.add(Ring(v(pc[0], pc[1], z), UP, 1.25, 0.16), 0.04);
    }
    // pillar cap
    f.add(Cone(v(pc[0], pc[1], st + 15.0), v(pc[0], pc[1], st + 15.6), 1.45, 0.9), 0.15);
    // the gate's sill beam
    f.add(Cuboid(v(0.0, 7.3, st + 0.3), v(6.8, 0.6, 0.32), 0.1, M3::ID), 0.1);
    // a small stone lantern on the step behind
    let lt = v(-6.6, 5.4, st);
    // base
    f.add(Cuboid(lt + v(0.0, 0.0, 0.35), v(1.1, 1.1, 0.35), 0.15, M3::ID), 0.1);
    // post
    f.add(Cone(lt + v(0.0, 0.0, 0.6), lt + v(0.0, 0.0, 3.0), 0.5, 0.45), 0.15);
    // platform
    f.add(Cuboid(lt + v(0.0, 0.0, 3.15), v(0.95, 0.95, 0.2), 0.1, M3::ID), 0.1);
    // fire box
    f.add(Cuboid(lt + v(0.0, 0.0, 3.95), v(0.7, 0.7, 0.6), 0.1, M3::ID), 0.1);
    if !cfg.fdm {
        // its window
        f.sub(Cuboid(lt + v(0.0, -0.7, 4.0), v(0.4, 0.3, 0.38), 0.05, M3::ID), 0.03);
    }
    // roof
    f.add(Cone(lt + v(0.0, 0.0, 4.5), lt + v(0.0, 0.0, 5.4), 1.35, 0.35), 0.1);
    // jewel
    f.add(Sphere(lt + v(0.0, 0.0, 5.55), 0.35), 0.1);
    let lth = fp(0.3, 0.5);
    // fallen ginkgo leaves
    for (x, y, a) in [(-3.8, 2.2, 30.0), (3.2, 1.2, -60.0), (1.0, 5.2, 120.0), (-4.6, 6.8, 200.0), (4.6, 3.4, 75.0)] {
        let c0 = v(x, y, st + lth * 0.6);
        let d = rot(0.0, 0.0, a) * v(1.0, 0.0, 0.0);
        let sd = v(-d[1], d[0], 0.0);
        // two lobes of the fan, notched in the middle
        for lobe in [-1.0, 1.0] {
            let dd = (d + sd * lobe * 0.42).unit();
            f.add(Ellipsoid(c0 + dd * 0.65, v(0.75, 0.55, lth), rot(0.0, 0.0, dd[1].atan2(dd[0]).to_degrees())), 0.06);
        }
        // stalk
        f.add(Cone(c0, c0 - d * 0.75, rf(0.18), rf(0.15)), 0.04);
    }

    // squat furred body
    let bc = v(-0.8, -0.6, st + 5.0);
    let furf = |p: V3| 0.12 * nz.at(p) + 0.04 * nz.at(p * 2.5);
    f.add(Displace(Ellipsoid(bc, v(5.0, 4.3, 4.4), M3::ID), &furf, 0.38), 0.6);
    // sagging bottom
    f.add(Displace(Ellipsoid(bc + v(0.0, -0.3, -2.4), v(5.4, 4.6, 2.2), M3::ID), &furf, 0.38), 1.0);
    // stubby legs and clawed hands
    for sx in [-1.0, 1.0] {
        let lg = bc + v(sx * 2.6, -0.2, -4.2);
        f.add(Displace(Cone(lg + v(0.0, 0.0, 1.6), v(lg[0], lg[1] - 0.3, st + 0.5), 1.3, 1.1), &furf, 0.38), 0.6);
        for j in [-1.0, 0.0, 1.0] {
            f.add(
                Cone(
                    v(lg[0] + j * 0.5, lg[1] - 1.2, st + 0.4),
                    v(lg[0] + j * 0.6, lg[1] - 1.9, st + 0.25),
                    fp(0.3, 0.5),
                    rf(0.24),
                ),
                0.08,
            );
        }
        let hd = bc + v(sx * 4.6, -2.6, -3.9);
        f.add(
            Displace(
                Tube::new(
                    &spline(&[bc + v(sx * 4.0, -1.4, -1.2), hd + UP, hd], 3),
                    &[1.0, 0.92, 0.85, 0.8, 0.75, 0.72, 0.7],
                    false,
                ),
                &furf,
                0.3,
            ),
            0.5,
        );
        for j in [-1.0, 0.0, 1.0] {
            f.add(Cone(hd + v(j * 0.45, -0.5, -0.1), hd + v(j * 0.6, -1.3, -0.45), fp(0.32, 0.5), rf(0.24)), 0.08);
        }
    }

    // eyes all over the body (Fibonacci spiral over the upper surface)
    // point on the body ellipsoid in direction dirv from its centre, and its normal
    let surf = |dirv: V3| {
        let d = dirv.unit();
        let t = 1.0 / ((d[0] / 5.0).powi(2) + (d[1] / 4.3).powi(2) + (d[2] / 4.4).powi(2)).sqrt();
        let p = bc + d * t * 0.98;
        [p, v((p - bc)[0] / 25.0, (p - bc)[1] / 18.5, (p - bc)[2] / 19.4).unit()]
    };
    let mut placed = Vec::new();
    // a face on the front: two very large eyes over a smaller middle one, and a wide grinning mouth below
    for (dv, r, kind, look) in [
        (v(-0.42, -1.0, 0.28), 1.35, "lashed", v(0.15, 0.0, -0.25)),
        (v(0.42, -1.0, 0.28), 1.3, "bloodshot", v(-0.1, 0.0, -0.25)),
        (v(0.0, -1.0, 0.62), 0.8, "open", v(0.0, 0.0, -0.3)),
    ] {
        let [p, o] = surf(dv);
        placed.push((p, r));
        eye(cfg, &mut f, p, o, r, look, true, kind);
    }
    let mut mpts = Vec::new();
    for x in linspace(-0.62, 0.62, 9) {
        // low, clear of the big eyes' lids
        let [p, o] = surf(v(x, -1.0, -0.4 - 0.15 * (1.0 - (x / 0.62).powi(2))));
        mpts.push(p + o * 0.12);
    }
    if !cfg.fdm {
        // wide grin
        f.sub(Tube::new(&mpts, &[0.3, 0.38, 0.45, 0.5, 0.52, 0.5, 0.45, 0.38, 0.3], false), 0.08);
    } else {
        // FDM: thick lips over a shallow, wide mouth line
        for dz in [0.55, -0.55] {
            f.add(even(&mpts.iter().copied().map(|q| q + v(0.0, 0.0, dz)).collect::<Vec<_>>(), 0.5), 0.2);
        }
        f.sub(even(&mpts.iter().copied().map(|q| q + v(0.0, -0.35, 0.0)).collect::<Vec<_>>(), 0.5), 0.1);
    }
    let mouth_zone = mpts.iter().map(|&q| (q, 0.6)).collect::<Vec<_>>();
    let ns = 90;
    let golden = PI * (3.0 - 5.0_f64.sqrt());
    let kinds = ["open", "open", "open", "open", "open", "open", "closed", "closed", "bloodshot", "lashed"];
    for i in 0..ns {
        // from the crown down to below the equator
        let zf = 1.0 - (i as f64 + 0.5) / ns as f64 * 1.55;
        if zf < -0.55 {
            break;
        }
        let rr = (1.0 - zf * zf).max(0.0).sqrt();
        let a = i as f64 * golden;
        let out = v(rr * a.cos() / 5.0, rr * a.sin() / 4.3, zf / 4.4).unit();
        let p = bc + v(5.0 * rr * a.cos(), 4.3 * rr * a.sin(), 4.4 * zf) * 0.98;
        let r = if i % 7 != 0 { rng.uniform(0.32, 0.75) } else { rng.uniform(0.85, 1.05) };
        if placed.iter().chain(&mouth_zone).any(|&(q, rq)| (p - q).len() < (r + rq) * 1.25) {
            continue;
        }
        if out[1] > 0.6 && p[0] > 2.0 {
            // the side against the pillar
            continue;
        }
        placed.push((p, r));
        let look = V3(std::array::from_fn(|_| rng.uniform(-0.5, 0.5)));
        let kind = if r > 0.45 {
            kinds[i % kinds.len()]
        } else if i % 5 == 0 {
            "closed"
        } else {
            "open"
        };
        eye(cfg, &mut f, p, out, r, look, true, kind);
    }
    // combed fur: locks lying down the body between the eyes, combed down and back
    for i in 0..170 {
        let zf = 1.0 - (i as f64 + 0.5) / 170.0 * 1.6;
        if zf < -0.6 {
            break;
        }
        let rr = (1.0 - zf * zf).max(0.0).sqrt();
        let a = i as f64 * golden + 0.9;
        let [p, o] = surf(v(rr * a.cos(), rr * a.sin(), zf));
        if placed.iter().chain(&mouth_zone).any(|&(q, rq)| (p - q).len() < rq * 1.4 + 0.65) {
            continue;
        }
        let down = (v(0.0, 0.35, -1.0) - o * o.dot(v(0.0, 0.35, -1.0))).unit();
        let wd = o.cross(down).unit();
        f.add(Ellipsoid(p + o * 0.02 + down * 0.3, v(fp(0.3, 0.45), 0.22, 0.85), M3([wd, o, down])), fp(0.1, 0.2));
    }
    // one eye flying loose on a wisp
    let lp = bc + v(-2.9, -1.9, 6.7);
    let root = bc + v(-1.2, -0.6, 4.25);
    let smoke = linspace(0.0, 1.0, 9)
        .map(|t: f64| root + v(-0.9 * t + 0.6 * (t * 7.0).sin(), -0.4 * t + 0.5 * (t * 7.0).cos() - 0.5, 2.3 * t))
        .collect::<Vec<_>>();
    // curling smoke trail
    f.add(
        Tube::new(
            &spline(&[&smoke[..], &[lp + v(0.25, 0.7, -0.6)]].concat(), 2),
            &(0..19).map(|i| (0.7 - 0.5 * i as f64 / 18.0).max(rf(0.32))).collect::<Vec<_>>(),
            false,
        ),
        0.25,
    );
    f.add(Sphere(lp, 0.8), 0.12);
    let nerve = [lp + v(0.3, 0.6, -0.1), lp + v(0.9, 1.2, -0.6), lp + v(0.7, 1.7, -1.3), lp + v(1.2, 1.9, -1.9)];
    // trailing optic nerve
    f.add(Tube::new(&spline(&nerve, 3), &[&[rf(0.34); 9][..], &[rf(0.3)]].concat(), false), 0.12);
    eye(cfg, &mut f, lp + v(0.0, -0.68, 0.05), v(0.0, -1.0, 0.05), 0.62, v(0.3, 0.0, -0.2), true, "open");
    let head_top = (lp[2] + 0.9).max(bc[2] + 4.8) - h;
    figure(on_base(cfg, f, DIAM, Style::Flagstone, SEED)?, &[("head_top", head_top)])
}

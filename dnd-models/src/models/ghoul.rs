//! Ghoul, Medium, 25 mm base: a starved grave-robber crouched in front of a toppled headstone, one clawed
//! hand planted in the earth and the other raised to rake, its jaw hanging open.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, V3, linspace, rot, v};
use crate::kits::common::grain;
use crate::kits::monster::kobold::catmull;
use crate::kits::{bones, claws, ghoul, parts};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Sphere, add, cuts};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1313;
    let mut rng = Rng::new(seed);
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let tt = hh;
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 24.0), cfg.vox(0.085));
    let n1 = Arc::new(Noise3::new(0.32, seed + 1));
    let n2 = Arc::new(Noise3::new(1.4, seed + 2));
    let n3 = Arc::new(Noise3::new(0.16, seed + 3));
    let n4 = Arc::new(Noise3::new(0.7, seed + 4));
    let skin = grain([(0.025, &n3), (0.03, &n1)]);
    let soil = grain([(0.12, &n2), (0.05, &n3)]);
    // base dressing behind: headstone and grave mound
    let mut ops = Vec::new();
    let hs_r = rot(-14.0, 0.0, 18.0); // tilted back, turned
    let hs_c = v(4.6, 7.4, tt - 0.6);
    ops.push(add(Displace(ghoul::headstone(hs_c, hs_r, 2.7, 0.62, 5.2), grain([(0.05, &n4)]), 0.05), 0.0));
    ops.push(add(Displace(Ellipsoid(v(-5.2, 6.4, tt - 0.3), v(4.4, 3.4, 1.7), rot(0.0, 0.0, 25.0)), soil.clone(), 0.18), 0.6));
    for (c, r) in [([-8.6, 3.6], 0.75), ([-2.4, 8.9], 0.6), ([-7.6, 8.0], 0.55), ([-1.6, 5.4], 0.5)] {
        ops.push(add(Displace(Sphere(v(c[0], c[1], tt + 0.15), r), soil.clone(), 0.12), 0.2));
    }
    f.apply_ops(&ops);
    let phh = |q: V3| hs_c + hs_r * q;
    let mut cut = Vec::new();
    cut.push(add(Sphere(phh(v(2.6, -0.2, 7.2)), 1.1), 0.2)); // chipped shoulder
    cut.push(add(Cuboid(phh(v(0.0, -0.62, 4.6)), v(1.9, 0.18, 2.7), 0.3, hs_r), 0.1)); // sunken face panel
    let crack = vec![
        phh(v(1.9, -0.7, 6.9)),
        phh(v(1.2, -0.7, 5.9)),
        phh(v(1.5, -0.7, 4.9)),
        phh(v(0.6, -0.7, 3.8)),
        phh(v(0.9, -0.7, 2.6)),
        phh(v(0.2, -0.7, 1.4)),
    ];
    let cw = cfg.pick(0.12, 0.25);
    for (a, b) in crack.windows(2).map(|w| (w[0], w[1])) {
        cut.push(add(Cone(a, b, cw, cw * 0.8), 0.03));
    }
    f.apply_ops(&cuts(cut));
    let mut ops = Vec::new(); // carved circle-cross raised inside the panel
    let rc = cfg.pick(0.17, 0.32);
    let cc = phh(v(0.0, -0.44, 5.3));
    ops.push(add(Cone(phh(v(0.0, -0.44, 3.6)), phh(v(0.0, -0.44, 6.6)), rc, rc), 0.05));
    ops.push(add(Cone(phh(v(-1.0, -0.44, 5.6)), phh(v(1.0, -0.44, 5.6)), rc, rc), 0.05));
    let ring = linspace(0.0, 2.0 * PI, 17).map(|a| cc + hs_r * v(0.7 * a.cos(), 0.0, 0.3 + 0.7 * a.sin())).collect::<Vec<_>>();
    for (a, b) in ring.windows(2).map(|w| (w[0], w[1])) {
        ops.push(add(Cone(a, b, rc, rc), 0.03));
    }
    f.apply_ops(&ops);
    // skeleton of the pose
    let spine = [
        v(0.0, 4.3, tt + 6.7),
        v(0.0, 3.7, tt + 8.7),
        v(0.0, 2.3, tt + 10.7),
        v(0.0, 0.7, tt + 11.9),
        v(0.0, -0.7, tt + 12.5),
    ];
    let [p0, p1, p2, p3, p4] = spine;
    let u = (p3 - p1).unit();
    let xa = v(1.0, 0.0, 0.0);
    let b = xa.cross(u).unit(); // belly side (forward and down)
    let mm = M3([xa, b, u]);
    let u_p = (p1 - p0).unit();
    let mp = M3([xa, xa.cross(u_p).unit(), u_p]);
    let b_p = mp.0[1];
    let mut ops = Vec::new();
    let rib_c = (p2 + p3) * 0.5 + b * 0.45;
    ops.push(add(Displace(Ellipsoid(rib_c, v(1.95, 1.45, 2.2), mm), skin.clone(), 0.07), 0.0)); // ribcage
    ops.push(add(Displace(Ellipsoid(p1 + b * 0.1, v(1.2, 0.85, 1.5), mm), skin.clone(), 0.07), 0.6)); // starved waist
    ops.push(add(Displace(Ellipsoid(p0 + b_p * 0.2, v(1.65, 1.2, 1.1), mp), skin.clone(), 0.07), 0.6)); // pelvis
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(p0 + xa * sx * 1.42 + u_p * 0.65 + b_p * 0.45, v(0.4, 0.55, 0.36), mp), 0.25)); // iliac crests
        ops.push(add(Ellipsoid(p0 + xa * sx * 0.8 - b_p * 0.85 - u_p * 0.3, v(0.8, 0.65, 0.85), mp), 0.4)); // buttocks
    }
    for sx in [-1.0, 1.0] {
        // shoulder blades
        ops.push(add(
            Ellipsoid(p3 - b * 0.75 + xa * sx * 1.15 - u * 0.5, v(0.85, 0.35, 1.05), mm * rot(0.0, sx * 12.0, 0.0)),
            0.35,
        ));
    }
    f.apply_ops(&ops);
    // ribs, sternum, collarbones, spine knobs
    let mut ops = Vec::new();
    let rr = cfg.pick(0.28, 0.45);
    for (_, z) in [1.25_f64, 0.72, 0.18, -0.38, -0.95].into_iter().enumerate() {
        let s = (1.0 - (z / 2.2).powi(2)).max(0.05).sqrt();
        for sx in [-1.0, 1.0] {
            let mut pts = Vec::new();
            for phi in linspace(-55.0, 62.0, 9) {
                let ph = phi.to_radians();
                let mut q = v(sx * 1.95 * s * ph.cos(), 1.45 * s * ph.sin(), z - 0.45 * (phi + 55.0) / 117.0);
                q = q * 1.02;
                pts.push(rib_c + mm * q);
            }
            ghoul::chain(&mut ops, &pts, rr, rr * 0.85, 0.2);
        }
    }
    let (st0, st1) = (rib_c + mm * v(0.0, 1.43, 1.3), rib_c + mm * v(0.0, 1.35, -0.9));
    ops.push(add(Cone(st0, st1, cfg.pick(0.25, 0.4), cfg.pick(0.25, 0.4)), 0.2));
    let mut sh = Pair([V3::default(); 2]);
    for sx in [-1.0, 1.0] {
        sh[sx] = p3 + xa * sx * 1.95 + b * 0.1 + u * 0.2;
        ops.push(add(Cone(st0 + u * 0.1, sh[sx] + b * 0.2 + u * 0.1, cfg.pick(0.26, 0.42), 0.3), 0.18)); // collarbone
        ops.push(add(Ellipsoid(sh[sx] + u * 0.2, v(0.42, 0.45, 0.3), mm), 0.25)); // acromion
    }
    let back = catmull(&[p0 - b_p * 1.0, p1 - b * 0.92, p2 - b * 1.0 + u * 0.2, p3 - b * 0.88, p4 - b * 0.55], 5);
    ghoul::chain(&mut ops, &back, cfg.pick(0.24, 0.5), cfg.pick(0.24, 0.5), 0.25);
    for i in (1..back.len() - 1).step_by(2) {
        let dv = (back[i + 1] - back[i - 1]).unit();
        ops.push(add(Ellipsoid(back[i] - b * 0.06, v(cfg.pick(0.3, 0.46), cfg.pick(0.3, 0.46), 0.26), ghoul::frame(dv, b)), 0.1));
    }
    f.apply_ops(&ops);
    // legs: stalking crouch
    let mut ops = Vec::new();
    let legs = Pair([
        (v(-2.4, -0.6, tt + 3.7), v(-2.2, 5.6, tt + 2.6), v(-2.3, 4.5, tt + 0.5), v(-0.12, -1.0, 0.0)),
        (v(2.5, -1.0, tt + 7.4), v(2.3, 1.9, tt + 1.6), v(2.45, 0.0, tt + 0.45), v(0.08, -1.0, 0.0)),
    ]);
    let rmin_leg = cfg.pick(0.3, 0.56);
    for sx in [1.0, -1.0] {
        let (knee, ankle, ball, fwd) = legs[sx];
        let hip = p0 + xa * sx * 1.2 + b_p * 0.2 - u_p * 0.15;
        let out = ghoul::bend_out(hip, knee, ankle); // outside of the knee bend: the front of thigh and shin
        let th = (knee - hip).unit();
        let sh_d = (ankle - knee).unit();
        // thigh: a stringy quadriceps belly high on the front, wasting to the knee
        ops.push(add(
            Displace(
                ghoul::seg(
                    cfg,
                    hip,
                    knee,
                    out,
                    &[
                        [0.0, 0.82, 0.85, -0.05],
                        [0.28, 0.72, 0.76, 0.06],
                        [0.62, 0.55, 0.56, 0.04],
                        [0.9, 0.47, 0.44, 0.0],
                        [1.0, 0.55, 0.45, -0.04],
                    ],
                    Some(rmin_leg),
                ),
                skin.clone(),
                0.06,
            ),
            0.35,
        ));
        // vastus medialis teardrop
        ops.push(add(
            Ellipsoid(
                hip + (knee - hip) * 0.78 + out.perp(th) * 0.32 + (th.cross(out) * sx).perp(th) * -0.12,
                v(0.3, 0.22, 0.5),
                ghoul::frame(th, out),
            ),
            0.18,
        ));
        // knee: kneecap on the outside of the bend, tibial tuberosity below it, femoral condyle sides
        ops.push(add(Ellipsoid(knee + out * 0.38, v(0.34, 0.2, 0.4), ghoul::frame((th - sh_d).unit(), out)), 0.12));
        ops.push(add(
            Ellipsoid(
                knee + sh_d * 0.55 + out.perp(sh_d) * 0.42,
                v(cfg.r_feature(0.22), cfg.r_feature(0.16), 0.3),
                ghoul::frame(sh_d, out),
            ),
            0.1,
        ));
        let sdk = th.cross(sh_d).unit();
        for sgn in [-1.0, 1.0] {
            ops.push(add(Ellipsoid(knee - th * 0.15 + sdk * sgn * 0.36, v(0.2, 0.32, 0.36), ghoul::frame(th, sdk)), 0.15));
        }
        // shin: calf belly behind, wasting to a thin ankle
        ops.push(add(
            Displace(
                ghoul::seg(
                    cfg,
                    knee,
                    ankle,
                    out,
                    &[
                        [0.0, 0.52, 0.5, 0.0],
                        [0.15, 0.5, 0.52, -0.08],
                        [0.36, 0.46, 0.6, -0.2],
                        [0.62, 0.36, 0.4, -0.08],
                        [0.88, 0.3, 0.3, 0.0],
                        [1.0, 0.34, 0.31, 0.0],
                    ],
                    Some(rmin_leg),
                ),
                skin.clone(),
                0.05,
            ),
            0.25,
        ));
        let fo = out.perp(sh_d);
        // tibial crest
        ops.push(add(
            Cone(knee + sh_d * 0.8 + fo * 0.38, knee + sh_d * 5.0 + fo * 0.22, cfg.pick(0.15, 0.42), cfg.pick(0.12, 0.4)),
            0.1,
        ));
        // Achilles tendon
        ops.push(add(
            Cone(knee + sh_d * 3.3 - fo * 0.42, ankle - fo * 0.42 - sh_d * 0.1, cfg.pick(0.17, 0.42), cfg.pick(0.15, 0.42)),
            0.12,
        ));
        ghoul::foot(cfg, &mut ops, ankle, ball, fwd, tt, -sx);
    }
    f.apply_ops(&ops);
    // arms
    let mut ops = Vec::new();
    // left: reaching down outside the knee, hand planted with the talons dug into the soil
    let (e_l, w_l) = (v(5.7, 1.4, tt + 7.6), v(4.9, -2.2, tt + 2.3));
    // right: cocked high, upper arm out and back, forearm up and forward
    let (e_r, w_r) = (v(-5.2, 2.0, tt + 15.0), v(-3.9, -2.3, tt + 18.4));
    for (sx, e, w) in [(1.0, e_l, w_l), (-1.0, e_r, w_r)] {
        let s0 = sh[sx];
        let ad = (e - s0).unit();
        let fd = (w - e).unit();
        let out = ghoul::bend_out(s0, e, w); // point of the elbow
        // upper arm: deltoid high, wasted biceps in front, triceps behind, wide at the epicondyles
        ops.push(add(
            Displace(
                ghoul::seg(
                    cfg,
                    s0,
                    e,
                    -out,
                    &[
                        [0.0, 0.58, 0.58, 0.0],
                        [0.2, 0.5, 0.5, 0.0],
                        [0.48, 0.38, 0.42, 0.04],
                        [0.82, 0.31, 0.33, 0.0],
                        [1.0, 0.42, 0.32, -0.04],
                    ],
                    None,
                ),
                skin.clone(),
                0.05,
            ),
            0.25,
        ));
        let lat = (s0 - (p3 + p2) * 0.5 + u * 0.6).perp(ad);
        ops.push(add(Ellipsoid(s0 + ad * 0.55 + lat * 0.22, v(0.5, 0.42, 0.95), ghoul::frame(ad, lat)), 0.3)); // deltoid
        // forearm: brachioradialis / flexor belly near the elbow tapering to a flat wrist
        ops.push(add(
            Displace(
                ghoul::seg(
                    cfg,
                    e,
                    w,
                    -out,
                    &[
                        [0.0, 0.42, 0.38, 0.0],
                        [0.2, 0.5, 0.42, 0.06],
                        [0.5, 0.36, 0.32, 0.02],
                        [0.85, 0.29, 0.26, 0.0],
                        [1.0, 0.33, 0.27, 0.0],
                    ],
                    None,
                ),
                skin.clone(),
                0.05,
            ),
            0.2,
        ));
        let oc = out.perp(fd);
        // olecranon
        ops.push(add(
            Ellipsoid(e + oc * 0.3 - fd * 0.05, v(cfg.r_feature(0.22), 0.2, 0.36), ghoul::frame((fd - ad).unit(), oc)),
            0.1,
        ));
        // ulna ridge
        ops.push(add(Cone(e + oc * 0.3 + fd * 0.4, w + oc * 0.22 - fd * 0.25, cfg.pick(0.13, 0.42), cfg.pick(0.12, 0.4)), 0.12));
        ops.push(add(Ellipsoid(w + oc * 0.2, v(0.18, 0.15, 0.18), ghoul::frame(fd, oc)), 0.08)); // ulna head at the wrist
        if !cfg.fdm {
            let sdf = fd.cross(oc).unit();
            for t_off in [-0.12, 0.12] {
                // flexor tendons
                ops.push(add(
                    Cone(
                        e + fd * 3.0 * ((w - e).len() / 6.0) - oc * 0.26 + sdf * t_off,
                        w - oc * 0.24 + sdf * t_off * 0.8,
                        0.09,
                        0.09,
                    ),
                    0.1,
                ));
            }
        }
    }
    f.apply_ops(&ops);
    let mut ops = Vec::new();
    claws::hand(cfg, &mut ops, w_l, v(0.1, -1.0, -0.38), v(0.0, 0.25, -1.0), 1.05, 14.0, 24.0, 1.05, 18.0);
    claws::hand(cfg, &mut ops, w_r, v(-0.1, -0.7, 0.72), v(0.15, -1.0, -0.45), 1.05, 16.0, 30.0, 1.05, 22.0);
    f.apply_ops(&ops);
    // neck and head
    let hc = v(0.0, -3.0, tt + 13.6);
    let hf = v(0.0, -1.0, 0.32).unit();
    let hu = v(0.05, 0.0, 1.0).perp(hf);
    let mut ops = Vec::new();
    let nb = p4 - b * 0.2;
    let ntop = hc + hu * -0.9 - hf * 0.6;
    // neck
    ops.push(add(
        Displace(
            ghoul::seg(cfg, nb, ntop, -b, &[[0.0, 0.85, 0.75, 0.0], [0.5, 0.6, 0.58, 0.0], [1.0, 0.65, 0.62, 0.0]], None),
            skin.clone(),
            0.05,
        ),
        0.4,
    ));
    for sx in [-1.0, 1.0] {
        // sternocleidomastoid cords from behind the ear to the collarbone head
        ops.push(add(
            Cone(ntop + xa * sx * 0.48 - hf * 0.05, st0 + xa * sx * 0.32 + u * 0.15, cfg.pick(0.22, 0.5), cfg.pick(0.2, 0.48)),
            0.3,
        ));
    }
    ops.push(add(Cone(hc - hu * 1.9 + hf * 0.05, st0 - u * 0.1 - b * 0.1, 0.5, 0.42), 0.3)); // throat and windpipe
    f.apply_ops(&ops);
    let (hadd, hcut, hdet) = ghoul::head(cfg, hc, hf, hu, skin.clone());
    f.apply_ops(&hadd);
    f.apply_ops(&cuts(hcut));
    f.apply_ops(&hdet);
    // loincloth: rope belt, front and rear rags
    let mut ops = Vec::new();
    let mut belt = Vec::new();
    for a in linspace(0.0, 2.0 * PI, 25) {
        let q = v(1.74 * a.cos(), 1.28 * a.sin(), 0.3 + 0.12 * a.sin());
        belt.push(p0 + b_p * 0.2 + mp * q);
    }
    let br = cfg.pick(0.28, 0.42);
    ghoul::chain(&mut ops, &belt, br, br, 0.08);
    for (a, b2) in belt.windows(2).step_by(2).map(|w| (w[0], w[1])) {
        // twist bumps
        ops.push(add(Sphere((a + b2) * 0.5 + ((a + b2) * 0.5 - p0).unit() * 0.15, br * 0.9), 0.05));
    }
    let knot = belt[4] + (belt[4] - p0).unit() * 0.25;
    ops.push(add(Ellipsoid(knot, v(0.42, 0.36, 0.34), ghoul::frame((belt[5] - belt[3]).unit(), (knot - p0).unit())), 0.1));
    let tail = catmull(&[knot, knot + v(0.35, -0.3, -0.7), knot + v(0.3, -0.25, -1.5)], 4);
    ghoul::chain(&mut ops, &tail, cfg.pick(br, 0.5), cfg.pick(br * 0.9, 0.5), 0.06);
    let ct = cfg.pick(0.8, 1.25);
    let amp = cfg.pick(0.19, 0.16);
    let jag = cfg.pick(0.4, 0.15);
    let ftop = p0 + b_p * 1.25 + u_p * 0.15;
    ops.push(add(
        Displace(
            ghoul::flap(
                ftop,
                xa,
                -v(0.0, 1.0, 0.0),
                (ftop[2] - (tt + 3.3), 0.8, 0.95),
                ct,
                (amp * 0.9, 1.6),
                seed + 7,
                ghoul::Hang { cup: 0.12, lean: 0.06, jag: jag },
            ),
            grain([(0.03, &n1)]),
            0.03,
        ),
        0.3,
    ));
    let rtop = p0 - b_p * 1.05 + u_p * 0.1;
    ops.push(add(
        Displace(
            ghoul::flap(
                rtop,
                xa,
                v(0.0, 1.0, 0.0),
                (rtop[2] - (tt + 2.6), 1.15, 1.35),
                ct,
                (amp, 2.4),
                seed + 8,
                ghoul::Hang { cup: 0.12, lean: 0.12, jag: jag },
            ),
            grain([(0.03, &n1)]),
            0.03,
        ),
        0.3,
    ));
    f.apply_ops(&ops);
    // base dressing in front: femur, skull, pebbles
    let mut ops = Vec::new();
    ops.extend(bones::bone(cfg, v(-5.2, -6.6, tt + 0.35), v(0.2, -8.6, tt + 0.4), 0.5, 0.85));
    let mut cut = Vec::new();
    for t in [0.35, 0.55] {
        // gnaw marks
        let q = v(-5.2, -6.6, tt + 0.35) + v(5.4, -2.0, 0.05) * t;
        cut.push(add(Cone(q + v(0.0, 0.0, 0.6), q + v(0.2, 0.5, 0.6), 0.2, 0.2), 0.05));
    }
    ops.extend(parts::small_skull(cfg, v(6.9, -5.4, tt + 1.05), -40.0, 12.0, -10.0, cfg.pick(0.66, 0.8), false, None));
    for (c, r) in [
        ([-8.8, -2.6], 0.7),
        ([-7.6, -4.0], 0.45),
        ([8.9, 1.2], 0.6),
        ([2.4, -9.6], 0.5),
        ([-2.8, -4.4], 0.42),
        ([9.0, -2.4], 0.4),
    ] {
        ops.push(add(
            Displace(
                Ellipsoid(v(c[0], c[1], tt + 0.12), v(r * 1.2, r, r * 0.7), rot(0.0, 0.0, rng.uniform(0.0, 180.0))),
                grain([(0.05, &n2)]),
                0.05,
            ),
            0.15,
        ));
    }
    // soil scraped up by the claws
    ops.push(add(Displace(Ellipsoid(v(4.9, -4.4, tt + 0.05), v(1.6, 1.2, 0.35), M3::ID), soil.clone(), 0.1), 0.4));
    f.apply_ops(&ops);
    f.apply_ops(&cuts(cut));
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let fig = f.to_solid()?;
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    let out = base.union(&fig);
    let top = out.bounding_box().ok_or("empty figure")?.max()[2] - hh;
    figure(out, &[("head_top", top)])
}

//! Ghast Gravecaller, Medium, 25 mm base: a gaunt, pot-bellied ghast-priest in a rotting burial shroud, calling the
//! dead out of the ground. Its right fist holds a staff of fused bone, topped with a horned skull and a crook from
//! which a grave bell hangs; its left hand is held out palm up with a lick of grave-fire on it, and below that hand a
//! corpse is hauling itself out of its grave.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, linspace, rot, v};
use crate::kits::common::{arange, grain};
use crate::kits::monster::kobold::catmull;
use crate::kits::{bones, claws, ghoul, parts};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Op, Ring, Sphere, Tube, add, cuts};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1132;
    let mut rng = Rng::new(seed);
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let tt = hh;
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 30.0), cfg.vox(cfg.pick(0.087, 0.093)));
    let (n1, n2, n3) =
        (Arc::new(Noise3::new(0.32, seed + 1)), Arc::new(Noise3::new(1.4, seed + 2)), Arc::new(Noise3::new(0.16, seed + 3)));
    let skin = grain([(0.025, &n3), (0.03, &n1)]);
    let soil = grain([(0.12, &n2), (0.05, &n3)]);
    let vv = |x: f64, y: f64, z: f64| v(x, y, tt + z);
    // headstone behind
    let hs_r = rot(-9.0, 7.0, -16.0);
    let hc0 = vv(-4.8, 7.2, -0.6);
    let mut ops = Vec::new();
    ops.push(add(Displace(ghoul::headstone(hc0, hs_r, 2.4, 0.65, 4.8), grain([(0.05, &n2)]), 0.05), 0.0));
    ops.push(add(Displace(Ellipsoid(vv(-4.6, 7.0, -0.2), v(3.6, 2.0, 0.9), M3::ID), soil.clone(), 0.18), 0.5));
    f.apply_ops(&ops);
    let phh = |q: V3| hc0 + hs_r * q;
    f.sub(Sphere(phh(v(-2.3, 0.0, 6.8)), 1.0), 0.4);
    for sg in [-1.0, 1.0] {
        // sunken panel on both faces, a raised cross in each
        f.sub(Cuboid(phh(v(0.0, sg * 0.68, 4.4)), v(1.6, 0.17, 2.4), 0.2, hs_r), 0.08);
        let rc = cfg.pick(0.18, 0.32);
        f.add(Cone(phh(v(0.0, sg * 0.5, 2.8)), phh(v(0.0, sg * 0.5, 6.2)), rc, rc), 0.05);
        f.add(Cone(phh(v(-0.9, sg * 0.5, 5.2)), phh(v(0.9, sg * 0.5, 5.2)), rc, rc), 0.05);
    }
    // trunk
    let (p0, p1, p2, p3, p4) =
        (vv(0.0, 2.4, 11.0), vv(0.0, 2.1, 13.1), vv(0.0, 1.3, 15.4), vv(0.0, 0.0, 17.3), vv(0.0, -1.2, 18.2));
    let xa = v(1.0, 0.0, 0.0);
    let u = (p3 - p1).unit();
    let b = xa.cross(u).unit();
    let mm = M3([xa, b, u]);
    let u_p = (p1 - p0).unit();
    let b_p = xa.cross(u_p).unit();
    let mp = M3([xa, b_p, u_p]);
    let mut ops = Vec::new();
    let rib_c = (p2 + p3) * 0.5 + b * 0.45;
    ops.push(add(Displace(Ellipsoid(rib_c, v(2.2, 1.6, 2.3), mm), skin.clone(), 0.07), 0.0));
    ops.push(add(Displace(Ellipsoid(p1 + b * 0.1, v(1.5, 1.1, 1.6), mm), skin.clone(), 0.07), 0.6));
    ops.push(add(Displace(Ellipsoid(p0 + b_p * 0.2, v(1.85, 1.35, 1.2), mp), skin.clone(), 0.07), 0.6));
    let belly = p1 + v(0.0, -1.15, -0.35);
    ops.push(add(Displace(Ellipsoid(belly, v(1.95, 1.75, 1.8), M3::ID), skin.clone(), 0.07), 0.5)); // swollen, sagging belly
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(p0 + xa * sx * 0.85 - b_p * 0.45 - u_p * 0.3, v(0.85, 0.7, 0.9), mp), 0.4));
        ops.push(add(Ellipsoid(p3 - b * 0.8 + xa * sx * 1.2 - u * 0.5, v(0.9, 0.4, 1.1), mm * rot(0.0, sx * 12.0, 0.0)), 0.35));
    }
    f.apply_ops(&ops);
    f.sub(Sphere(belly + v(0.0, -1.8, 0.15), 0.2), 0.12); // navel
    let mut ops = Vec::new();
    let rr = cfg.pick(0.29, 0.45);
    for z in [1.3_f64, 0.72, 0.14, -0.44] {
        let s = (1.0 - (z / 2.3).powi(2)).sqrt();
        for sx in [-1.0, 1.0] {
            let mut pts = Vec::new();
            for phi in linspace(-50.0, 64.0, 12) {
                let ph = phi.to_radians();
                pts.push(rib_c + mm * v(sx * 2.24 * s * ph.cos(), 1.63 * s * ph.sin(), z - 0.45 * (phi + 50.0) / 114.0));
            }
            ops.push(add(Tube::new(&pts, &linspace(rr, rr * 0.85, 12).collect::<Vec<_>>(), false), 0.18));
        }
    }
    let (st0, st1) = (rib_c + mm * v(0.0, 1.57, 1.3), rib_c + mm * v(0.0, 1.55, -0.7));
    ops.push(add(Cone(st0, st1, cfg.pick(0.27, 0.4), cfg.pick(0.27, 0.4)), 0.2));
    let mut sh = Pair([V3::default(); 2]);
    for sx in [-1.0, 1.0] {
        sh[sx] = p3 + xa * sx * 2.3 + b * 0.1 + u * 0.1;
        ops.push(add(Cone(st0 + u * 0.1, sh[sx] + b * 0.2 + u * 0.1, cfg.pick(0.28, 0.42), 0.32), 0.18));
        ops.push(add(Ellipsoid(sh[sx] + u * 0.15, v(0.55, 0.55, 0.4), mm), 0.3));
    }
    f.apply_ops(&ops);
    // legs
    let mut ops = Vec::new();
    let legs = Pair([
        (v(-2.1, 1.1, 5.9), v(-2.4, 4.2, 1.9), v(-2.7, 2.6, 0.45), [-0.25, -1.0]),
        (v(2.3, -1.5, 6.4), v(2.4, 0.0, 1.35), v(2.7, -1.9, 0.45), [0.2, -1.0]),
    ]);
    for sx in [1.0, -1.0] {
        let (kk, aa, bb, fw) = legs[sx];
        let hip = p0 + xa * sx * 1.25 + b_p * 0.2 - u_p * 0.2;
        let (knee, ankle, ball) = (vv(kk[0], kk[1], kk[2]), vv(aa[0], aa[1], aa[2]), vv(bb[0], bb[1], bb[2]));
        let out = ghoul::bend_out(hip, knee, ankle);
        let (th, sd) = ((knee - hip).unit(), (ankle - knee).unit());
        let rmin = cfg.pick(0.32, 0.56);
        ops.push(add(
            Displace(
                ghoul::seg(
                    cfg,
                    hip,
                    knee,
                    out,
                    &[
                        [0.0, 0.95, 0.95, -0.05],
                        [0.28, 0.82, 0.86, 0.06],
                        [0.62, 0.62, 0.64, 0.04],
                        [0.9, 0.52, 0.5, 0.0],
                        [1.0, 0.58, 0.5, -0.04],
                    ],
                    Some(rmin),
                ),
                skin.clone(),
                0.06,
            ),
            0.35,
        ));
        ops.push(add(Ellipsoid(knee + out * 0.4, v(0.36, 0.22, 0.42), ghoul::frame((th - sd).unit(), out)), 0.12));
        ops.push(add(
            Displace(
                ghoul::seg(
                    cfg,
                    knee,
                    ankle,
                    out,
                    &[
                        [0.0, 0.56, 0.54, 0.0],
                        [0.15, 0.55, 0.57, -0.08],
                        [0.36, 0.52, 0.66, -0.2],
                        [0.62, 0.42, 0.46, -0.08],
                        [0.88, 0.36, 0.36, 0.0],
                        [1.0, 0.38, 0.36, 0.0],
                    ],
                    Some(rmin),
                ),
                skin.clone(),
                0.05,
            ),
            0.25,
        ));
        let fo = out.perp(sd);
        ops.push(add(
            Cone(knee + sd * 0.8 + fo * 0.42, knee + sd * 4.2 + fo * 0.28, cfg.pick(0.16, 0.42), cfg.pick(0.13, 0.4)),
            0.1,
        ));
        ghoul::foot(cfg, &mut ops, ankle, ball, v(fw[0], fw[1], 0.0), tt, -sx);
    }
    f.apply_ops(&ops);
    // shroud: cape, cowl, belt and rag
    let mut ops = Vec::new();
    let cloth = grain([(0.03, &n1)]);
    let ct = cfg.pick(1.05, 1.6);
    let ctop = p3 - b * 1.1 + v(0.0, 0.75, -0.35);
    ops.push(add(
        Displace(
            ghoul::flap(
                ctop,
                xa,
                v(0.0, 1.0, 0.0),
                (ctop[2] - (tt + 3.0), 2.2, 3.5),
                ct,
                (cfg.pick(0.42, 0.4), 3.0),
                seed + 5,
                ghoul::Hang { cup: 0.13, lean: 0.24, jag: cfg.pick(1.0, 0.5) },
            ),
            cloth.clone(),
            0.03,
        ),
        0.3,
    ));
    let mut cowl = Vec::new(); // rolled collar over the shoulders, dipping on the breast
    for a in linspace(0.0, 2.0 * PI, 33) {
        cowl.push(
            p3 + u * (0.75 + 0.1 * (3.0 * a).sin()) + xa * 2.05 * a.cos() + b * (1.5 * a.sin() + 0.1)
                - v(0.0, 0.0, 0.55 * a.sin().max(0.0)),
        );
    }
    ops.push(add(Displace(Tube::new(&cowl, &vec![0.55; 33], false), grain([(0.08, &n2)]), 0.1), 0.2));
    // gathered under the cowl
    ops.push(add(Displace(Ellipsoid(ctop + v(0.0, -0.4, 0.1), v(2.5, 0.8, 0.9), M3::ID), cloth.clone(), 0.03), 0.5));
    ops.push(add(
        Displace(
            Tube::new(&cowl.iter().copied().map(|q| q - u * 0.55 + (q - p3) * 0.12).collect::<Vec<_>>(), &vec![0.45; 33], false),
            grain([(0.08, &n2)]),
            0.1,
        ),
        0.15,
    ));
    let br = cfg.pick(0.3, 0.42);
    let belt = linspace(0.0, 2.0 * PI, 29)
        .map(|a| {
            p0 + u_p * (0.15 + 0.1 * a.sin()) + b_p * (0.35 + (if a < PI { 1.62 } else { 1.25 }) * a.sin()) + xa * 1.98 * a.cos()
        })
        .collect::<Vec<_>>();
    ops.push(add(Tube::new(&belt, &vec![br; 29], false), 0.08));
    for (a, c) in belt.windows(2).map(|w| (w[0], w[1])) {
        // rope lay
        ops.push(add(Sphere((a + c) * 0.5 + ((a + c) * 0.5 - p0).unit() * 0.14, br * 0.85), 0.04));
    }
    let ftop = p0 + b_p * 1.5 + u_p * 0.1;
    ops.push(add(
        Displace(
            ghoul::flap(
                ftop,
                xa,
                v(0.0, -1.0, 0.0),
                (ftop[2] - (tt + 5.2), 0.95, 1.15),
                ct,
                (cfg.pick(0.19, 0.16), 1.6),
                seed + 7,
                ghoul::Hang { cup: 0.12, lean: 0.08, jag: cfg.pick(0.45, 0.2) },
            ),
            cloth.clone(),
            0.03,
        ),
        0.3,
    ));
    f.apply_ops(&ops);
    // on the hip
    f.apply_ops(&parts::small_skull(cfg, p0 + xa * 2.45 + v(0.0, -1.0, -1.0), 35.0, 8.0, 0.0, cfg.pick(0.54, 0.66), false, None));
    // arms
    let mut ops = Vec::new();
    let (e_r, w_r) = (vv(-5.4, 1.7, 13.9), vv(-5.7, -3.0, 15.2));
    let (e_l, w_l) = (vv(5.3, 1.3, 14.4), vv(5.5, -3.3, 17.2));
    for (sx, e, w) in [(-1.0, e_r, w_r), (1.0, e_l, w_l)] {
        ghoul::arm(cfg, &mut ops, sh[sx], e, w, skin.clone(), xa * sx + u * 0.6, 1.0);
    }
    let (hf_r, pn_r) = (v(0.1, -1.0, 0.0).unit(), v(1.0, 0.1, 0.0));
    claws::hand(cfg, &mut ops, w_r, hf_r, pn_r, 1.1, 5.0, 58.0, 0.6, 40.0);
    ghoul::sturdy(&mut ops, cfg.pick(0.26, 0.5));
    ghoul::left_hand(cfg, &mut ops, w_l, v(0.05, -1.0, 0.25), v(0.0, 0.3, 1.0), 1.15, 17.0, 24.0, 1.05, 18.0);
    f.apply_ops(&ops);
    // staff of fused bone with skull, crook and bell
    let grip = w_r + hf_r * (1.45 * 1.1 + 0.35) + pn_r * 0.72;
    let rs = cfg.r_haft(0.48);
    let s0 = v(grip[0] - 0.15, grip[1] - 0.25, tt - 0.2);
    let sax = (grip - s0).unit();
    let s1 = grip + sax * 7.2;
    let mut ops = Vec::new();
    let sp = linspace(0.0, 1.0, 24)
        .map(|t| s0 + (s1 - s0) * t + v(0.12 * (9.0 * t).sin(), 0.12 * (7.0 * t).cos(), 0.0))
        .collect::<Vec<_>>();
    ops.push(add(Tube::new(&sp, &vec![rs; 24], false), 0.0));
    let ll = (s1 - s0).len();
    for z in arange(1.6, ll - 0.3, 1.55).collect::<Vec<_>>() {
        // joints of the fused bones
        let q = s0 + sax * z;
        if (q - grip).len().abs() < 1.3 {
            continue;
        }
        ops.push(add(Ellipsoid(q, v(rs * 1.5, rs * 1.5, cfg.pick(0.48, 0.62)), ghoul::frame(sax, b)), 0.14));
        let a = 2.4 * z;
        ops.push(add(Sphere(q + v(a.cos(), a.sin(), 0.0) * rs * 1.35, cfg.pick(0.27, 0.45)), 0.1));
    }
    f.apply_ops(&ops);
    let kc = s1 + sax * 1.0;
    f.apply_ops(&parts::small_skull(cfg, kc, 0.0, 6.0, 0.0, cfg.pick(0.76, 0.84), false, None));
    let mut ops = Vec::new();
    for sx in [-1.0, 1.0] {
        // horns
        let hp = catmull(
            &[kc + v(sx * 0.9, 0.2, 0.7), kc + v(sx * 1.9, 0.4, 1.3), kc + v(sx * 2.2, 0.3, 2.4), kc + v(sx * 1.6, 0.0, 3.3)],
            5,
        );
        ops.push(add(Tube::new(&hp, &linspace(0.5, cfg.pick(0.24, 0.45), hp.len()).collect::<Vec<_>>(), false), 0.1));
    }
    // crook: a rib curving forward and down from under the skull, with the bell on its end
    let c0 = s1 - sax * 1.3;
    let ck = catmull(&[c0, c0 + v(-1.1, -0.5, 0.9), c0 + v(-2.3, -0.9, 0.5), c0 + v(-2.7, -1.0, -0.6)], 6);
    ops.push(add(
        Tube::new(&ck, &linspace(cfg.pick(0.42, 0.55), cfg.pick(0.36, 0.5), ck.len()).collect::<Vec<_>>(), false),
        0.12,
    ));
    let bt = ck[ck.len() - 1] + v(0.0, 0.0, -0.9);
    ops.push(add(Cone(ck[ck.len() - 1], bt, cfg.pick(0.3, 0.48), cfg.pick(0.3, 0.48)), 0.05)); // cord
    let prof = vec![[0.0, 0.5], [0.35, 0.68], [0.9, 0.78], [1.4, 0.98], [1.75, 1.22]];
    for ([z0, r0], [z1, r1]) in prof.windows(2).map(|w| (w[0], w[1])) {
        ops.push(add(Cone(bt - v(0.0, 0.0, z0), bt - v(0.0, 0.0, z1), r0, r1), 0.08));
    }
    let bm = bt - v(0.0, 0.0, 1.75);
    f.apply_ops(&ops);
    f.sub(Cuboid(bm - v(0.0, 0.0, 1.0), v(1.6, 1.6, 0.85), 0.0, M3::ID), 0.05); // flat mouth
    f.sub(Ellipsoid(bm - v(0.0, 0.0, 0.1), v(0.62, 0.62, 0.55), M3::ID), 0.05);
    f.add(Ring(bm + v(0.0, 0.0, 0.12), UP, 1.0, cfg.pick(0.36, 0.52)), 0.06); // lip
    f.add(Cone(bm + v(0.0, 0.0, 1.0), bm - v(0.0, 0.0, 0.35), cfg.pick(0.32, 0.5), cfg.pick(0.4, 0.55)), 0.05); // clapper
    // grave-fire on the left palm
    let pc = w_l + v(0.05, -1.0, 0.25).unit() * 1.15 + v(0.0, 0.2, 1.0);
    f.apply_ops(
        &claws::flame_ops(cfg, pc, 1.05, &Arc::new(Noise3::new(0.5, seed + 9)))
            .into_iter()
            .map(|o| Op { k: o.k.max(0.12), ..o })
            .collect::<Vec<_>>(),
    );
    // neck, head, tongue
    let hc = vv(0.1, -3.3, 19.9);
    let hf = v(0.22, -1.0, -0.12).unit();
    let hu = v(0.08, 0.0, 1.0).perp(hf);
    let mut ops = Vec::new();
    let ntop = hc - hu * 0.9 - hf * 0.6;
    ops.push(add(
        Displace(
            ghoul::seg(
                cfg,
                p4 - b * 0.2 - u * 0.4,
                ntop,
                -b,
                &[[0.0, 0.95, 0.85, 0.0], [0.5, 0.72, 0.7, 0.0], [1.0, 0.72, 0.7, 0.0]],
                None,
            ),
            skin.clone(),
            0.05,
        ),
        0.4,
    ));
    ops.push(add(Cone(hc - hu * 1.9, st0 - b * 0.1, 0.55, 0.5), 0.3));
    f.apply_ops(&ops);
    let (hadd, hcut, hdet) = ghoul::head(cfg, hc, hf, hu, skin.clone());
    f.apply_ops(&hadd);
    // the ear hollows (cuts 0 and 1) are left out: the ears are too thin for them at this size
    f.apply_ops(&cuts(hcut.into_iter().skip(2).collect()));
    f.apply_ops(&hdet);
    let hs = hf.cross(hu).unit();
    let qq = |x: f64, y: f64, z: f64| hc + hs * x + hf * y + hu * z;
    let tg = catmull(&[qq(0.0, 0.7, -2.2), qq(0.05, 1.5, -2.3), qq(0.2, 1.75, -3.1), qq(0.5, 1.6, -4.1), qq(0.95, 1.8, -4.8)], 5);
    let mut ops = Vec::new();
    ghoul::chain(&mut ops, &tg, cfg.pick(0.38, 0.5), cfg.pick(0.27, 0.46), 0.05);
    f.apply_ops(&ops);
    let head_top = hc[2] + 1.9 - hh;
    // the burst grave and the corpse rising from it
    let g = vv(4.6, -6.0, 0.0);
    let mut ops = Vec::new();
    for j in 0..13 {
        // clods heaped round the hole
        let a = 2.0 * PI * j as f64 / 13.0 + rng.uniform(-0.15, 0.15);
        let q = g + v(2.9 * a.cos(), 2.5 * a.sin(), 0.15);
        let r = rng.uniform(0.6, 0.95);
        ops.push(add(
            Displace(
                Ellipsoid(q, v(r * 1.2, r, r * 0.8), {
                    let r = V3(std::array::from_fn(|_| rng.uniform(-30.0, 30.0)));
                    rot(r[0], r[1], r[2])
                }),
                soil.clone(),
                0.15,
            ),
            0.25,
        ));
    }
    ops.push(add(Displace(Ellipsoid(g + v(0.0, 0.0, -0.1), v(2.7, 2.3, 0.6), M3::ID), soil.clone(), 0.15), 0.3));
    f.apply_ops(&ops);
    let mut ops = Vec::new();
    let cs = g + v(0.0, 0.3, 1.9); // shoulders
    ops.push(add(Displace(Ellipsoid(cs - v(0.0, 0.0, 0.9), v(1.35, 0.95, 1.7), M3::ID), skin.clone(), 0.06), 0.15));
    ops.push(add(Cone(cs + v(-1.25, 0.0, 0.1), cs + v(1.25, 0.0, 0.2), 0.45, 0.45), 0.2));
    ops.push(add(Cone(cs, cs + v(0.0, -0.45, 1.3), 0.5, 0.45), 0.2));
    let (ehi, whi) = (cs + v(2.0, -0.5, 1.9), cs + v(1.5, -0.9, 4.4));
    ghoul::arm(cfg, &mut ops, cs + v(1.25, 0.0, 0.2), ehi, whi, skin.clone(), xa, 0.85); // reaching up to the caller
    ghoul::left_hand(cfg, &mut ops, whi, v(-0.1, -0.1, 1.0), v(-0.3, -1.0, 0.0), 0.85, 18.0, 24.0, 0.7, 18.0);
    let (elo, wlo) = (cs + v(-2.4, -0.4, 0.5), cs + v(-2.7, -2.2, -0.75));
    ghoul::arm(cfg, &mut ops, cs + v(-1.25, 0.0, 0.1), elo, wlo, skin.clone(), -xa, 0.85); // clawing at the edge
    claws::hand(cfg, &mut ops, wlo, v(-0.1, -1.0, -0.3), v(0.0, 0.25, -1.0), 0.85, 15.0, 24.0, 0.6, 18.0);
    ghoul::sturdy(&mut ops, cfg.pick(0.26, 0.5));
    f.apply_ops(&ops);
    f.apply_ops(&parts::small_skull(cfg, cs + v(0.0, -0.75, 2.1), -8.0, -16.0, 0.0, 0.68, true, None));
    let mut ops = Vec::new();
    ops.extend(bones::bone(cfg, vv(-7.6, -0.6, 0.4), vv(-8.6, 3.6, 0.4), 0.48, 0.75));
    ops.extend(parts::small_skull(cfg, vv(-1.8, -8.4, 1.0), -20.0, 10.0, 14.0, cfg.pick(0.7, 0.8), false, None));
    for (c, r) in [([-6.6, -7.0], 0.55), ([7.8, 3.2], 0.65), ([5.6, 6.8], 0.8), ([-9.2, -2.6], 0.5), ([8.6, 1.6], 0.4)] {
        ops.push(add(
            Displace(
                Ellipsoid(vv(c[0], c[1], 0.1), v(r * 1.2, r, r * 0.7), rot(0.0, 0.0, rng.uniform(0.0, 180.0))),
                soil.clone(),
                0.1,
            ),
            0.15,
        ));
    }
    f.apply_ops(&ops);
    f.map(|_, d| d - cfg.pick(0.035, 0.06)); // grow the skin a little: margin for the thinnest edges
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let fig = f.to_solid()?;
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&fig), &[("head_top", head_top)])
}

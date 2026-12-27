//!
use crate::geom::{linspace, v, V3};
use crate::kits::desert::{lip_dims, lip_gap, open_sack, rug_stack};
use crate::kits::steppe::{cloud_scroll, eagle_relief, frame, grass_plate, horse_relief, GP};
use crate::kits::steppe_camp::{
    banner_stand, bedroll, bowl, bucket, chest, ell, felt_rug, horses_clip, horses_ring, horses_rope, low_table, roof_profile,
    rope_coil, sack, saddle_blanket, sag,
};
use crate::kits::village::{arange, bx, cyl, cyl_x, cyl_y, hull, jar, place, revolve, rod, section, sphere, union, CYC, G, T};
use crate::kits::village_props::stitch_seam;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::CrossSection;
use std::f64::consts::PI;

/// tent center
const TC: [f64; 2] = [-8.4, 6.2];
/// tent half-length between the end centers, outer end radius
const TR: f64 = 17.2;
/// wall height
const THW: f64 = 38.0;
/// tent half-length between the end centers, outer end radius
const TA: f64 = 11.0;
/// front opening: everything ahead of this line (tent frame)
const TY0: f64 = -6.5;
const ZUP: [f64; 3] = [0.0, 0.0, 1.0];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(185);
    let (hx, hy) = (1.5 * G, G);
    let z = GP;
    let [tx, ty] = TC;
    let fl = cfg.pick(0.6, 0.9);
    // contents (tent frame) leave 27 x 22 mm clear in the middle for a 25 mm base: sacks at the left front,
    // bales and chests round the back, the weighing table across the right end
    let mut inside = vec![
        trade_walls(cfg),
        felt_rug(cfg, -6.6, 12.4, -11.6, 6.4, z, true),
        weigh_table(cfg, 19.4, 0.0, z, -90.0),
        chest(cfg, 5.2, 10.9, z, 8.0, 4.2, 5.0, 0.0, "horse"),
        chest(cfg, -4.2, 11.0, z, 7.4, 4.0, 4.6, 0.0, "scroll"),
        chest(cfg, 5.0, 10.6, z + 5.4, 5.6, 3.2, 3.2, 0.0, "scroll"),
        bale(cfg, -13.0, 9.6, z, 8.4, 5.4, 5.2, 28.0),
        bale(cfg, -13.2, 9.4, z + 5.2, 7.0, 4.8, 4.4, 36.0),
        bale(cfg, -20.6, 2.4, z, 7.4, 5.0, 5.0, 80.0),
        bale(cfg, -20.7, 2.4, z + 5.0, 6.2, 4.4, 4.2, 70.0),
        bedroll(cfg, -3.9, 11.0, z + 4.95, 7.0, 1.4, 4.0),
        rug_stack(cfg, 14.6, 10.2, z, 6.4, 4.2, 4),
    ];
    for [x, y, r] in [[-20.4, -4.4, 2.1], [-15.9, -5.6, 2.2], [-17.6, -9.6, 2.0], [-12.6, -9.6, 1.9]] {
        inside.push(open_sack(cfg, x, y, z - 0.1, r, 4.4));
        // deeper rolled mouth
        if cfg.fdm {
            inside.push(cyl(x, y, z + 2.9, r * 0.8 + 0.4, 1.4, 24));
        }
    }
    inside.push(sack(cfg, -14.6, -1.2, z, 160.0, 1.1));
    // outside (tent frame offset): display rug, banner, water jars
    let tent = union(&inside).translate(tx, ty, 0.0);
    let front = vec![
        felt_rug(cfg, -33.4, -20.0, -22.6, -14.6, z, false),
        jar(cfg, -31.4, -20.6, z + fl, 1.3, 4.4, false),
        jar(cfg, -28.4, -17.0, z + fl, 1.0, 3.2, false),
        jar(cfg, -31.4, -16.8, z + fl, 1.1, 3.6, false),
        saddle_blanket(cfg, -24.0, -20.4, z + fl, 4.6, 3.2, 6.0),
        bowl(cfg, -28.2, -20.8, z + fl, 1.1, 0.8),
        bowl(cfg, -25.6, -16.6, z + fl, 0.9, 0.8),
        bowl(cfg, -22.6, -16.8, z + fl, 1.0, 0.8),
        banner_stand(cfg, 18.4, -20.2, z, 33.0, 0.0, &mut rng),
    ];
    let side = vec![
        pack_frame(cfg, 29.2, 12.8, z, z + 9.6, true),
        pack_frame(cfg, 29.6, -8.6, z, z + 9.6, false),
        rope_coil(cfg, 24.4, 1.6, z - 0.15, 1.7, 3),
        bucket(cfg, 33.8, 1.6, z, 1.6, 3.0),
    ];
    let keep = &(&(&(&(&(&stad(cfg, &section(&sq(0.05, TR + 1.6, -1.0, 80.0)), TA).translate(tx, ty, 0.0)
        + &bx(tx - TA, tx + TA, ty - TR, ty + TR, -1.0, 80.0))
        + &bx(-34.6, -18.6, -23.8, -13.4, -1.0, 40.0))
        + &cyl(18.4, -20.2, -1.0, 5.6, 60.0, 20))
        + &bx(20.8, 37.4, 4.6, 21.0, -1.0, 40.0))
        + &bx(24.6, 34.6, -16.0, 5.0, -1.0, 40.0))
        + &cyl(24.4, 1.6, -1.0, 2.8, 20.0, 20);
    let plate = grass_plate(cfg, hx, hy, &mut rng, &keep, 18, 3, &[[-4.6, -17.6, 9.0, 3.6]], &[[-4.6, -23.0, 10.0, -22.6]]);
    let base = horses_clip(&union(&[vec![plate, tent], front, side].concat()), hx, hy);
    Ok(Built {
        pieces: vec![("base", base), ("roof", horses_clip(&trade_roof(cfg).translate(tx, ty, 0.0), hx, hy))],
        info: Vec::new(),
    })
}

/// Ring of section poly (r, z) swept round the tent outline: half turns at the ends (centers
/// at x = +-a), straight runs along the front and back.
fn stad(cfg: &Cfg, poly: &CrossSection, a: f64) -> Manifold {
    let m = revolve(poly, cfg.seg(128));
    let parts = vec![
        (&m ^ &bx(-0.005, 200.0, -200.0, 200.0, -50.0, 200.0)).translate(a, 0.0, 0.0),
        (&m ^ &bx(-200.0, 0.005, -200.0, 200.0, -50.0, 200.0)).translate(-a, 0.0, 0.0),
    ];
    let st = place(&Manifold::extrude(poly, 2.0 * a + 0.02).translate(0.0, 0.0, -a - 0.01), CYC, V3::splat(0.0));
    union(&[parts, vec![st.clone(), st.mirror([0.0, 1.0, 0.0])]].concat())
}

fn sq(r0: f64, r1: f64, z0: f64, z1: f64) -> Vec<[f64; 2]> {
    vec![[r0, z0], [r1, z0], [r1, z1], [r0, z1]]
}

/// Point and outward normal at arc length s along the outline of radius r; s = 0 is the middle of
/// the back wall, positive towards +X.
fn outline(r: f64, s: f64) -> [Vec<f64>; 2] {
    let (sg, s) = (if s >= 0.0 { 1.0 } else { -1.0 }, s.abs());
    if s <= TA {
        return [vec![sg * s, r], vec![0.0, 1.0]];
    }
    let a = (s - TA) / r;
    let n = vec![sg * a.sin(), a.cos()];
    [vec![sg * TA, 0.0].into_iter().zip(n.iter().copied().map(|x| x * r)).map(|(a, b)| a + b).collect::<Vec<_>>(), n]
}

/// Felt walls round the back and ends, front posts, valance, rolled front felt and lip (tent frame).
fn trade_walls(cfg: &Cfg) -> Manifold {
    let (r, ri, zt) = (TR, TR - T, GP + THW);
    let sk = 0.55;
    let (zl, zv) = (GP + THW * 0.47, zt - 4.8);
    let mut wall = vec![
        stad(cfg, &section(&sq(ri, r, GP - 0.1, zt)), TA),
        stad(
            cfg,
            &section(&[
                [ri + 0.5, GP - 0.1],
                [r + sk, GP - 0.1],
                [r + sk, GP + 2.4],
                [r, GP + 2.4 + sk],
                [ri + 0.5, GP + 2.4 + sk],
            ]),
            TA,
        ),
        stad(cfg, &section(&[[ri + 0.5, zl], [r, zl], [r + sk, zl + sk], [r + sk, zt], [ri + 0.5, zt]]), TA),
    ];
    let rr = cfg.pick(0.55, 0.7);
    for f in [0.24, 0.66] {
        let z = GP + THW * f;
        wall.push(stad(
            cfg,
            &CrossSection::circle(rr, 12 as i32).translate(r + (if z > zl { sk } else { 0.0 }) + rr * 0.5, z),
            TA,
        ));
    }
    let half = TA + PI / 2.0 * r;
    // stitched seams
    for s in linspace(-half, half, 9) {
        if s.abs() < 1.0 {
            continue;
        }
        let [p, n] = outline(r + sk, s);
        wall.push(stitch_seam(cfg, v(p[0], p[1], GP + 3.2), v(p[0], p[1], zv + 0.6), cfg.pick(0.5, 0.7), 8, v(n[0], n[1], 0.0)));
    }
    // inner lattice of crossing laths
    let lr = cfg.pick(0.5, 0.7);
    let (rl, z0, z1) = (ri - lr * 0.5, GP + 0.4, zt - 1.4);
    let run = (z1 - z0) / 52.0_f64.to_radians().tan();
    let end = TA + rl * (PI / 2.0 + 0.6);
    let m = 14;
    let mut lat: Vec<Manifold> = Vec::new();
    for s0 in arange(-end - run, end, 3.9) {
        for sgn in [1.0, -1.0] {
            let mut pts: Vec<V3> = Vec::new();
            for i in 0..m + 1 {
                let s = s0 + run * i as f64 / m as f64;
                if s.abs() <= end {
                    let [p, _] = outline(rl, sgn * s);
                    pts.push(v(p[0], p[1], z0 + (z1 - z0) * i as f64 / m as f64));
                }
            }
            if pts.len() > 1 {
                lat.push(horses_rope(&pts, lr, false));
            }
        }
    }
    let hb = cfg.pick(1.0, 1.3);
    wall.extend([union(&lat), stad(cfg, &section(&sq(ri - hb, ri + 0.2, GP - 0.1, GP + 1.7)), TA)]);
    let walls = &union(&wall) - &bx(-60.0, 60.0, -60.0, TY0, GP - 5.0, zt + 5.0);
    let mut parts = vec![walls];
    // valance round the whole top (45-degree underside), its rope band and the lip
    parts.push(stad(
        cfg,
        &section(&[[ri - 0.6, zt], [ri - 0.6, zt - 1.8], [ri, zt - 2.4], [r, zv], [r + sk, zv + sk], [r + sk, zt]]),
        TA,
    ));
    parts.push(stad(cfg, &CrossSection::circle(rr, 12 as i32).translate(r + sk + rr * 0.5, zt - 2.0), TA));
    let [lw, lh] = lip_dims(cfg);
    parts.push(stad(cfg, &section(&sq(ri, ri + lw, zt - 0.1, zt + lh)), TA));
    // painted posts: two at the wall ends, two at the entrance
    let rp = r - T / 2.0;
    let xe = TA + (rp * rp - TY0 * TY0).sqrt();
    let xm = 14.6;
    let ym = -(rp * rp - (xm - TA).powi(2)).sqrt();
    for sx in [-1.0, 1.0] {
        // the end posts cover the cut wall ends
        for [x, y, pr] in [[sx * xe, TY0, 2.1], [sx * xm, ym, 1.35]] {
            parts.extend([
                cyl(x, y, GP - 0.4, pr, zt - 1.2 - GP + 0.4, 20),
                bx(x - pr - 0.55, x + pr + 0.55, y - pr - 0.55, y + pr + 0.55, GP - 0.2, GP + 1.0),
            ]);
            for zz in [GP + 3.0, GP + 4.8, GP + 15.0, zv - 5.4] {
                parts.push(cyl(x, y, zz, pr + cfg.pick(0.3, 0.45), cfg.pick(0.8, 1.2), 20));
            }
        }
    }
    // the front felt rolled up under the valance and tied
    let roll = &stad(cfg, &CrossSection::circle(1.4, 16 as i32).translate(r - 0.3, zv - 1.1), TA)
        ^ &bx(-60.0, 60.0, -60.0, TY0 + 0.6, 0.0, 90.0);
    parts.push(roll);
    let tr = cfg.pick(0.36, 0.55);
    for x in [-9.6, -3.2, 3.2, 9.6] {
        parts.push(horses_ring(1.6, tr, "x").translate(x, -(r - 0.3), zv - 1.1));
        parts.push(rod(v(x, -(r - 0.3) - 1.6, zv - 1.1), v(x, -(r - 0.3) - 1.4, zv - 2.5), tr, 8));
    }
    // applied felt: a horse between two scrolls on the back, eagles on the ends, scrolls on the valance
    let yb = r + sk;
    let zm = GP + THW * 0.56;
    parts.push(horse_relief(cfg, &frame(v(0.0, yb, zm + 0.6), v(-1.0, 0.0, 0.0), V3(ZUP)), 8.6, None));
    for sx in [-1.0, 1.0] {
        parts.push(cloud_scroll(
            cfg,
            &frame(v(sx * 4.5, r, GP + 12.4), v(-1.0, 0.0, 0.0), V3(ZUP)),
            6.4,
            Some(cfg.pick(1.0, 0.7)),
        ));
        // midway between two seams
        let [p, n] = outline(r + sk - 0.15, sx * (half - half / 8.0));
        parts.push(eagle_relief(
            cfg,
            &frame(v(p[0], p[1], zm + 0.6), v(-n[1], n[0], 0.0), V3(ZUP)),
            6.4,
            Some(cfg.pick(0.7, 0.9)),
        ));
    }
    for x in [-8.8, 0.0, 8.8] {
        parts.push(cloud_scroll(
            cfg,
            &frame(v(x, -(r + sk), zt - 3.3), v(1.0, 0.0, 0.0), V3(ZUP)),
            4.6,
            Some(cfg.pick(0.7, 0.5)),
        ));
    }
    union(&parts)
}

/// Balance scales on a counter top at z: foot, pillar, beam and two pans on rods.
fn scales(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let rr = cfg.fdm_min(0.45, 0.55);
    let zb = z + 5.0;
    let mut parts = vec![
        bx(x - 1.0, x + 1.0, y - 1.0, y + 1.0, z - 0.1, z + 0.9),
        rod(v(x, y, z + 0.8), v(x, y, zb + 0.4), rr, cfg.seg(12)),
        rod(v(x - 3.2, y, zb), v(x + 3.2, y, zb), rr, cfg.seg(12)),
    ];
    for s in [-1.0, 1.0] {
        parts.push(cyl(x + s * 3.2, y, z - 0.1, 1.4, 0.7, cfg.seg(24)));
        parts.push(rod(v(x + s * 3.2, y, z + 0.5), v(x + s * 3.2, y, zb + 0.1), rr, cfg.seg(12)));
    }
    union(&parts)
}

/// Open ledger: two page blocks rising to the gutter on a cover, ruled lines and a pen beside it.
fn ledger(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64) -> Manifold {
    let mut parts = vec![bx(-2.3, 2.3, -1.6, 1.6, z - 0.1, z + cfg.pick(0.4, 0.6))];
    for sx in [-1.0, 1.0] {
        parts.push(hull(&[
            bx(f64::min(sx * 0.4, 0.0), f64::max(sx * 0.4, 0.0), -1.4, 1.4, z, z + 1.2),
            bx(f64::min(sx * 1.7, sx * 2.1), f64::max(sx * 1.7, sx * 2.1), -1.4, 1.4, z, z + 0.9),
        ]));
    }
    let m = union(&parts);
    if cfg.fdm {
        return m.rotate(0.0, 0.0, ang).translate(x, y, 0.0);
    }
    let m = &m - &bx(-0.14, 0.14, -2.0, 2.0, z + 0.85, z + 3.0);
    let lines = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for yy in [-0.9, -0.3, 0.3, 0.9] {
                list.push(bx(sx * 1.05 - 0.65, sx * 1.05 + 0.65, yy - 0.13, yy + 0.13, z + 0.8, z + 3.0));
            }
        }
        list
    };
    // ruled lines 0.18 mm deep
    let m = &m - &(&union(&lines) - &m.translate(0.0, 0.0, -0.18));
    let pen = rod(v(-2.0, -2.2, z + 0.3), v(0.4, -2.4, z + 0.3), 0.4, 8);
    union(&[m, pen]).rotate(0.0, 0.0, ang).translate(x, y, 0.0)
}

/// Trader's weighing table: a painted table with a cloth over its front, balance scales, a row of
/// weights, a ledger and a coin box.
fn weigh_table(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64) -> Manifold {
    let h = 8.0;
    let mut parts = vec![low_table(cfg, 0.0, 0.0, z, 15.6, 5.6, h, 0.0)];
    let ct = cfg.pick(0.7, 1.0);
    let cl = bx(-5.4, 5.4, -2.8 - ct, -2.7, z + h - 4.4, z + h + 0.3);
    let cl = &cl
        - &union(
            &(0..6)
                .map(|k| {
                    bx(-0.9, 0.9, -9.0, 9.0, -0.9, 0.9).rotate(0.0, 45.0, 0.0).translate(-5.4 + 2.16 * k as f64, 0.0, z + h - 4.4)
                })
                .collect::<Vec<_>>(),
        );
    parts.extend([cl, bx(-5.4, 5.4, -2.8 - ct, 2.6, z + h - 0.1, z + h + 0.3)]);
    parts.push(cloud_scroll(
        cfg,
        &frame(v(0.0, -2.8 - ct, z + h - 1.7), v(1.0, 0.0, 0.0), V3(ZUP)),
        6.4,
        Some(cfg.pick(0.8, 0.55)),
    ));
    let zt = z + h + 0.3;
    parts.push(scales(cfg, -2.6, 0.5, zt));
    // deeper scale pans
    if cfg.fdm {
        for sx in [-1.0, 1.0] {
            parts.push(cyl(-2.6 + sx * 3.2, 0.5, zt - 0.1, 1.4, 1.2, 24));
        }
    }
    parts.push(ledger(cfg, 4.7, 0.2, zt - (if cfg.fdm { 0.3 } else { 0.0 }), 0.0));
    for [xw, r] in [[-4.4, 0.85], [-2.6, 0.7], [-1.0, 0.6]] {
        parts.push(cyl(xw, -1.9, zt - 0.1, r, 0.6 + r, 16));
    }
    union(&parts).rotate(0.0, 0.0, ang).translate(x, y, 0.0)
}

/// Square cloth bale: a pillowed body, a lapped wrapper edge and rope cords both ways.
fn bale(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, w: f64, h: f64, ang: f64) -> Manifold {
    let s = sphere(1.0, 16);
    let b = hull(
        &[
            {
                let mut list = Vec::new();
                for sx in [-1.0, 1.0] {
                    for sy in [-1.0, 1.0] {
                        for zz in [0.75, h - 0.85] {
                            list.push(s.scale(0.8, 0.8, 0.8).translate(sx * (l / 2.0 - 0.9), sy * (w / 2.0 - 0.9), zz));
                        }
                    }
                }
                list
            },
            vec![
                s.scale(l * 0.42, w * 0.42, h / 2.0).translate(0.0, 0.0, h / 2.0),
                s.scale(l / 2.0, w * 0.36, h * 0.36).translate(0.0, 0.0, h / 2.0),
                s.scale(l * 0.36, w / 2.0, h * 0.36).translate(0.0, 0.0, h / 2.0),
            ],
        ]
        .concat(),
    );
    let b = &b ^ &bx(-l, l, -w, w, 0.0, h + 1.0);
    let (cw, ch) = (cfg.pick(0.42, 0.55), cfg.pick(0.35, 0.45));
    let grown = b.scale((l + 2.0 * ch) / l, (w + 2.0 * ch) / w, (h + ch) / h);
    let cords = [
        [-1.0, 1.0]
            .into_iter()
            .map(|sx| &grown ^ &bx(sx * l * 0.24 - cw, sx * l * 0.24 + cw, -w, w, 0.0, h + 2.0))
            .collect::<Vec<_>>(),
        vec![&grown ^ &bx(-l, l, -cw, cw, 0.0, h + 2.0)],
    ]
    .concat();
    let knots = [-1.0, 1.0]
        .into_iter()
        .map(|sx| ell(cfg, v(sx * l * 0.24, 0.0, h + ch * 0.6), v(0.95, 0.95, 0.6), 12))
        .collect::<Vec<_>>();
    union(&[vec![b], cords, knots].concat()).rotate(0.0, 0.0, ang).translate(x, y, z - 0.15)
}

/// Pack-camel frame on a trestle, long axis along Y: two stuffed pads hung either side of the rail,
/// crossed forks front and back lashed where they cross, side bars, a breast rope; loaded adds a roped bale
/// on each side and a rolled felt on top.
fn pack_frame(cfg: &Cfg, x: f64, y: f64, z: f64, zr: f64, loaded: bool) -> Manifold {
    let lr = cfg.r_haft(cfg.pick(0.6, 0.7));
    let mut parts: Vec<Manifold> = Vec::new();
    for sy in [-1.0, 1.0] {
        for sx in [-1.0, 1.0] {
            parts.push(rod(v(sx * 3.0, sy * 5.4, z - 0.4), v(0.0, sy * 5.0, zr), lr, 12));
        }
        parts.push(cyl_x(sy * 5.25, z + 3.0, lr * 0.9, -2.2, 2.2, 10));
        parts.push(ell(cfg, v(0.0, sy * 5.0, zr), v(1.1, 0.9, 1.0), 14));
    }
    parts.push(cyl_y(0.0, zr, lr * 1.1, -6.0, 6.0, 12));
    let s = sphere(1.0, 20);
    for sx in [-1.0, 1.0] {
        let pad = hull(
            &[
                [-3.4, 3.4].into_iter().map(|yy| s.scale(1.0, 1.0, 0.9).translate(sx * 0.7, yy, zr + 0.7)).collect::<Vec<_>>(),
                [-2.9, 2.9].into_iter().map(|yy| s.scale(0.95, 1.0, 0.9).translate(sx * 2.5, yy, zr - 3.4)).collect::<Vec<_>>(),
            ]
            .concat(),
        );
        parts.push(pad);
        // quilting ties
        for yy in [-1.2, 1.2] {
            parts.push(rod(v(sx * 1.55, yy, zr + 1.0), v(sx * 3.35, yy, zr - 3.0), cfg.pick(0.4, 0.55), 8));
        }
        // side bar
        parts.push(cyl_y(sx * 3.2, zr - 1.4, lr * 0.9, -4.0, 4.0, 10));
    }
    for yy in [-2.9, 2.9] {
        for sx in [-1.0, 1.0] {
            parts.push(rod(v(sx * 3.7, yy, zr - 2.5), v(-sx * 1.7, yy, zr + 4.6), lr, 12));
            parts.push(ell(cfg, v(-sx * 1.75, yy, zr + 4.7), v(0.85, 0.85, 0.85), 12));
        }
        parts.push(ell(cfg, v(0.0, yy, zr + 2.35), v(1.0, 1.0, 0.9), 14));
    }
    if loaded {
        for sx in [-1.0, 1.0] {
            let b = bale(cfg, 0.0, 0.0, 0.0, 8.2, 3.6, 6.2, 90.0);
            parts.push(b.translate(sx * 5.1, 0.0, zr - 5.0));
            parts.push(horses_rope(
                &sag([sx * 6.0, 2.9, zr + 1.0], [-sx * 1.7, 2.9, zr + 4.3], 0.5, 6),
                cfg.pick(0.4, 0.55),
                false,
            ));
        }
        parts.push(bedroll(cfg, 0.0, 0.0, zr + 2.3, 8.6, 1.5, 90.0));
    } else {
        // breast rope
        parts.push(horses_rope(&sag([3.2, -3.9, zr - 1.4], [-3.2, -3.9, zr - 1.4], 3.4, 10), cfg.pick(0.45, 0.6), false));
    }
    union(&parts).translate(x, y, 0.0)
}

/// Removable roof over the long tent: the hull of two domes on the end centers (eave 54 to 45 degrees
/// at the ridge, inside), with roof poles inside, ropes and applied felt outside, two crown rings
/// joined by a ridge pole, and the groove for the wall lip.
fn trade_roof(cfg: &Cfg) -> Manifold {
    let (big_r, ri, zt) = (TR, TR - T, GP + THW);
    let re = big_r + 1.5;
    let ledge = lip_gap(cfg) + 1.0;
    let prof = roof_profile(ri - ledge, zt, 0.0, [54.0, 45.0], None);
    let th = (prof[1][1] - prof[0][1]).atan2(prof[0][0] - prof[1][0]);
    let drip = 1.0;
    // outer slope reaches the drip edge
    let t = th.cos() * (drip + (re - prof[0][0]) * th.tan());
    let sg = cfg.seg(128);
    let two = |poly: &[[f64; 2]]| -> Manifold {
        let m = revolve(&section(poly), sg);
        hull(&[m.translate(TA, 0.0, 0.0), m.translate(-TA, 0.0, 0.0)])
    };
    let cavity = two(&[
        vec![[0.0, zt - 1.0], [prof[0][0], zt - 1.0]],
        prof[..prof.len() - 1].to_vec(),
        vec![[0.0, prof[prof.len() - 1][1]]],
    ]
    .concat());
    let mut out: Vec<[f64; 4]> = Vec::new();
    // normal offset of the inner profile
    for i in 0..prof.len() - 1 {
        let [[r0, z0], [r1, z1]] = [prof[i], prof[i + 1]];
        let l = (r1 - r0).hypot(z1 - z0);
        let (nr, nz) = ((z1 - z0) / l, (r0 - r1) / l);
        out.push([r0 + nr * t, z0 + nz * t, nr, nz]);
    }
    let out = out.iter().copied().filter(|&o| o[0] <= re + 0.01).map(|o| o).collect::<Vec<_>>();
    let ztop = out[out.len() - 1][1];
    let shell = two(&[
        vec![[0.0, zt], [re, zt], [re, zt + drip]],
        out.iter().copied().filter(|&[r, z, _, _]| r < re - 0.05 && z > zt + drip).map(|[r, z, _, _]| [r, z]).collect::<Vec<_>>(),
        vec![[0.0, ztop]],
    ]
    .concat());
    let on = |f: f64| -> [f64; 4] {
        let k = ((out.len() - 1) as i64).min(((f * (out.len() as f64 - 1.0)).round_ties_even() as i64).max(0));
        out[k as usize]
    };
    let mut parts = vec![shell];
    let rr = cfg.pick(0.5, 0.65);
    let mut dirs = [
        [-60.0, -30.0, 0.0, 30.0, 60.0].into_iter().map(|a| [TA, a]).collect::<Vec<_>>(),
        [120.0, 150.0, 180.0, 210.0, 240.0].into_iter().map(|a| [-TA, a]).collect::<Vec<_>>(),
    ]
    .concat();
    // none behind the front eagle
    for [x, a] in [[-TA, 90.0], [0.0, 90.0], [TA, 90.0], [-TA, -90.0], [TA, -90.0]] {
        dirs.push([x, a]);
    }
    // ropes from the crown to the eave
    for [x0, a] in dirs.iter().copied() {
        let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
        let pts = [
            vec![v(x0 + c * (re + 0.1), s * (re + 0.1), zt + 0.65)],
            out.iter()
                .step_by(2)
                .copied()
                .filter(|&[r, _, _, _]| r < re - 0.3)
                .map(|[r, z, nr, nz]| v(x0 + c * (r - nr * rr * 0.4), s * (r - nr * rr * 0.4), z - nz * rr * 0.4))
                .collect::<Vec<_>>(),
        ]
        .concat();
        parts.push(horses_rope(&pts, rr, false));
    }
    // scrolls between the ropes, an eagle at the middle of the front and back slopes
    let [r, z, nr, nz] = on(0.3);
    for sy in [-1.0, 1.0] {
        let u_ = if sy < 0.0 { [1.0, 0.0, 0.0] } else { [-1.0, 0.0, 0.0] };
        let v_ = [0.0, -sy * nz, nr];
        let o = |x: f64| [x, sy * (r - 0.05), z - 0.03];
        if sy < 0.0 {
            parts.push(eagle_relief(cfg, &frame(V3(o(0.0)), V3(u_), V3(v_)), 11.0, Some(cfg.pick(0.55, 0.7))));
            for sx in [-1.0, 1.0] {
                parts.push(cloud_scroll(cfg, &frame(V3(o(sx * 8.4)), V3(u_), V3(v_)), 4.0, Some(cfg.pick(0.8, 0.55))));
            }
        } else {
            for sx in [-1.0, 1.0] {
                parts.push(cloud_scroll(cfg, &frame(V3(o(sx * 5.5)), V3(u_), V3(v_)), 7.0, None));
            }
        }
    }
    for [x0, a0] in [[TA, 0.0], [-TA, 180.0]] {
        for da in [-45.0_f64, -15.0, 15.0, 45.0] {
            let (c, s) = ((a0 + da).to_radians().cos(), (a0 + da).to_radians().sin());
            parts.push(cloud_scroll(
                cfg,
                &frame(v(x0 + c * (r - 0.1), s * (r - 0.1), z - 0.05), v(-s, c, 0.0), v(-c * nz, -s * nz, nr)),
                5.0,
                Some(cfg.pick(0.9, 0.6)),
            ));
        }
    }
    // ridge pole with lashings
    parts.push(cyl_x(0.0, ztop + 0.3, cfg.pick(1.0, 1.1), -TA, TA, 16));
    for x in [-3.0, 0.0, 3.0] {
        parts.push(horses_ring(cfg.pick(1.15, 1.25), cfg.pick(0.42, 0.55), "x").translate(x, 0.0, ztop + 0.3));
    }
    let roof = &union(&parts) - &cavity;
    let [lw, lh] = lip_dims(cfg);
    let g = lip_gap(cfg);
    let roof = &roof
        - &stad(
            cfg,
            &section(&[
                [ri - g, zt - 1.0],
                [ri + lw + g, zt - 1.0],
                [ri + lw + g, zt + lh + g],
                [ri + lw / 2.0, zt + lh + g + lw / 2.0 + g],
                [ri - g, zt + lh + g],
            ]),
            TA,
        );
    // roof poles on the inner slope
    let pr = cfg.pick(0.5, 0.65);
    let mut poles: Vec<Manifold> = Vec::new();
    let mut pd = [
        arange(-75.0, 76.0, 25.0).into_iter().map(|a| [TA, a]).collect::<Vec<_>>(),
        arange(105.0, 256.0, 25.0).into_iter().map(|a| [-TA, a]).collect::<Vec<_>>(),
    ]
    .concat();
    for x in [-8.25, -2.75, 2.75, 8.25] {
        for a in [90.0, -90.0] {
            pd.push([x, a]);
        }
    }
    for [x0, a] in pd.iter().copied() {
        let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
        let pts = prof[1..prof.len() - 3]
            .iter()
            .step_by(3)
            .copied()
            .map(|[r0, z0]| v(x0 + c * (r0 - pr * 0.3), s * (r0 - pr * 0.3), z0 + 0.15))
            .collect::<Vec<_>>();
        poles.push(horses_rope(&pts, pr, false));
    }
    let mut roof = &roof + &(&union(&poles) ^ &two(&[[0.0, zt + 0.4], [re, zt + 0.4], [0.0, ztop]]));
    // two open crown rings
    let rc = 3.6;
    let zc = ztop;
    let mut rows: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        let ring_ = vec![
            [rc, prof[prof.len() - 1][1] - 5.4],
            [rc + 1.9, prof[prof.len() - 1][1] - 5.4],
            [rc + 1.9, zc + 1.4],
            [rc, zc + 1.4],
        ];
        rows.push(revolve(&section(&ring_), cfg.seg(64)).translate(sx * TA, 0.0, 0.0));
        roof = &roof - &cyl(sx * TA, 0.0, zt + 2.0, rc, 60.0, cfg.seg(64));
        let sr = cfg.pick(0.55, 0.7);
        // crossed crown spokes
        for a in [45.0_f64, 135.0] {
            let (c, s) = (a.to_radians().cos() * (rc + 0.6), a.to_radians().sin() * (rc + 0.6));
            rows.push(rod(v(sx * TA - c, -s, zc + 0.5), v(sx * TA + c, s, zc + 0.5), sr, 12));
        }
    }
    &roof + &union(&rows)
}

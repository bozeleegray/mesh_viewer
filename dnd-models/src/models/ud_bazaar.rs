//! Cavern Bazaar (#105), 3x2. One piece.
use crate::geom::{v, V3};
use crate::kits::cavern::{heap, skull};
use crate::kits::underdark::{
    ball, basket, cave_plate, chest, crescent, crystal, crystals, filled, fungi, lathe, polar, puffball, spider, spire, stool,
    toadstool, trumpet, urn, web_panel, Area, PH,
};
use crate::kits::village::{arange, bx, cyl, cyl_y, diff, hull, prism, rod, union};
use crate::kits::village_walls::pointed_shape;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Displace};
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 105;
    let mut rng = Rng::new(seed as u64);
    let (n1, n2) = (Noise3::new(2.6, seed as u64), Noise3::new(1.1, (seed + 1) as u64));
    let disp = move |V3([gx, gy, gz]): V3| 0.55 * n1.at(v(gx, gy, gz * 0.6)) + 0.2 * n2.at(v(gx, gy, gz));
    let mut ops = Vec::new();
    let ribs = vec![[-35.0, 47.0], [0.0, 51.0], [35.0, 45.0]];
    for [x, za] in ribs.iter().copied() {
        for s in [-1.0, 1.0] {
            let pts = vec![
                (v(x, s * 22.6, 0.0), 3.3),
                (v(x, s * 21.8, 9.0), 2.5),
                (v(x + 0.4, s * 20.0, 23.0), 2.2),
                (v(x, s * 13.6, 34.5), 2.2),
                (v(x, 0.0, za), 2.6),
            ];
            ops.extend(
                pts[..pts.len() - 1]
                    .iter()
                    .copied()
                    .zip(pts[1..].iter().copied())
                    .map(|((a, ra), (b, rb))| add(Displace(Cone(a, b, ra, rb), disp.clone(), 0.8), 1.0)),
            );
        }
        ops.push(add(
            spire(x + 0.3, -1.4, &[[za - 1.0, 2.4], [za + 3.0, 1.5], [za + 7.5, 0.6]], seed, 5.0, 0.3, [0.0, 0.0]),
            1.0,
        ));
    }
    let plate = cave_plate(
        cfg,
        3.0,
        2.0,
        seed,
        &[Area::Rect([-38.0, 38.0, -12.4, 12.4])],
        &[[33.0, -17.5, 2.8, 3.4]],
        &[[-34.6, 14.8, 7.0, 1.6], [-34.6, -16.0, 9.0, 1.8], [34.6, 15.4, 8.0, 1.6]],
        ops,
        0.7,
        0.2,
    );
    let mut flags = Vec::new();
    let g = cfg.pick(0.35, 0.5);
    for (i, y) in arange(-12.6, 13.0, 6.3).into_iter().enumerate() {
        flags.push(bx(-37.0, 37.0, y - g / 2.0, y + g / 2.0, PH - 0.35, PH + 0.6));
        if y < 12.0 {
            flags.extend(
                arange(-34.0 + 3.4 * (i % 2) as f64, 36.0, 6.8)
                    .into_iter()
                    .map(|x| bx(x - g / 2.0, x + g / 2.0, y, y + 6.3, PH - 0.35, PH + 0.6)),
            );
        }
    }
    let mut out = vec![diff(&plate, &[&union(&flags) ^ &bx(-31.5, 31.5, -12.7, 12.7, 0.0, 9.0)])];
    let zc = PH + 10.0;
    let back = |m: &Manifold, x: f64| m.translate(x, 13.1, 0.0);
    let front = |m: &Manifold, x: f64| m.rotate(0.0, 0.0, 180.0).translate(x, -13.1, 0.0);
    // 1 ore: lumps, ingots, crystals, a pick
    let mut a = vec![
        stall(cfg, 26.0, "ribbed", "crystal"),
        heap(cfg, -6.6, 5.0, zc, 2.7, &mut rng, 9, 1.3),
        heap(cfg, -0.8, 5.2, zc, 2.3, &mut rng, 7, 1.1),
        crystals(cfg, 4.0, 5.2, zc, 5, 5.5, &mut rng, 0.9, 1.7, 26.0),
    ];
    for [x, z] in [[7.2, 0.0], [9.2, 0.0], [8.2, 1.25]] {
        a.push(hull(&[
            bx(x - 0.95, x + 0.95, 3.4, 6.8, zc - 0.1 + z, zc + z),
            bx(x - 0.6, x + 0.6, 3.8, 6.4, zc + 1.2 + z, zc + 1.25 + z),
        ]));
    }
    a.extend([
        heap(cfg, -9.0, 0.6, PH, 2.2, &mut rng, 7, 1.2),
        rod(v(10.6, 9.4, PH), v(10.6, 9.4, PH + 14.0), cfg.pick(0.55, 0.65), 12),
        hull(&[bx(8.0, 8.4, 9.1, 9.7, PH + 12.0, PH + 12.4), bx(10.2, 11.0, 9.0, 10.0, PH + 13.0, PH + 14.4)]),
        hull(&[bx(12.4, 12.8, 9.1, 9.7, PH + 12.0, PH + 12.4), bx(10.2, 11.0, 9.0, 10.0, PH + 13.0, PH + 14.4)]),
    ]);
    out.push(back(&union(&a), -17.4));
    // 2 fungus: baskets, pots, puffballs, bracket shelf
    let b = vec![
        stall(cfg, 26.0, "ribbed", "web"),
        toadstool(cfg, -8.2, 5.2, zc, 3.4, 2.4, None, Some(&mut rng), 32),
        toadstool(cfg, -4.6, 4.4, zc, 2.2, 1.6, None, None, 32),
        puffball(cfg, -1.4, 5.4, zc, 1.7),
        puffball(cfg, 1.6, 4.4, zc, 1.2),
        trumpet(cfg, 4.8, 5.2, zc, 4.6, 2.2),
        trumpet(cfg, 8.4, 5.0, zc, 3.4, 1.8),
        basket(cfg, -9.4, 0.2, PH, 2.2, 3.6, Some("fungi")),
        basket(cfg, 9.6, 0.4, PH, 2.4, 3.8, Some("fungi")),
        basket(cfg, -4.6, -0.2, PH, 1.9, 3.0, Some("fungi")),
    ];
    out.push(back(&union(&b), 17.4));
    // 3 cloth: bolts, folded stacks, a length draped over the counter
    let mut c = vec![stall(cfg, 26.0, "ribbed", "spider")];
    for [x, z] in [[-8.6, 0.0], [-5.8, 0.0], [-3.0, 0.0], [-7.2, 2.35], [-4.4, 2.35], [-5.8, 4.7]] {
        c.push(bolt(cfg, x, 5.1, zc + z - 0.1, 1.42, 5.6));
    }
    for k in 0..4 {
        c.push(hull(&[
            bx(6.2, 10.4, 3.4, 6.8, zc - 0.1 + 1.25 * k as f64, zc + 1.25 * k as f64),
            bx(6.0, 10.6, 3.2, 7.0, zc + 0.3 + 1.25 * k as f64, zc + 0.8 + 1.25 * k as f64),
            bx(6.2, 10.4, 3.4, 6.8, zc + 1.1 + 1.25 * k as f64, zc + 1.2 + 1.25 * k as f64),
        ]));
    }
    c.push(union(
        &[
            vec![bx(-0.4, 4.8, 1.5, 7.0, zc - 0.1, zc + 0.8), bx(-0.4, 4.8, 1.5, 2.6, PH + 2.2, zc + 0.8)],
            [0.2, 1.7, 3.0, 4.2].into_iter().map(|x| cyl(x, 1.6, PH + 2.2, 0.62, zc - PH - 1.9, 12)).collect::<Vec<_>>(),
        ]
        .concat(),
    ));
    out.push(front(&union(&c), -17.4));
    // 4 curiosities (narrower stall) and 5 the money changer's desk
    let d = vec![
        stall(cfg, 17.0, "ribbed", "crescent"),
        skull(cfg, -4.6, 4.6, zc, 1.5, 0.0),
        crystal(cfg, 5.0, 4.8, zc, 1.1, 5.0, 8.0, 30.0, 0.0),
        cyl(5.0, 4.8, zc - 0.1, 1.8, 0.8, 6),
        lathe(cfg, &[[0.0, 0.0], [1.3, 0.0], [1.3, 3.0], [0.8, 3.7], [0.95, 4.4], [0.0, 4.4]], -1.4, 5.2, zc - 0.05, 20),
        ball(cfg, 1.9, 5.0, zc + 2.6, 1.55, [1.0, 1.0, 1.0], 20),
        lathe(cfg, &[[0.0, 0.0], [1.3, 0.0], [0.7, 0.8], [0.7, 1.4], [0.0, 1.4]], 1.9, 5.0, zc - 0.05, 20),
        urn(cfg, -6.6, 0.6, PH, 1.7, 5.0),
        chest(cfg, 4.8, 0.6, PH, 0.0, 5.4, 3.4, 2.8),
    ];
    out.push(front(&union(&d), 11.6));
    let (ex, ey) = (27.0, -17.6);
    let r = cfg.pick(0.5, 0.65);
    let mut e = vec![
        hull(&[bx(ex - 4.6, ex + 4.6, ey - 2.4, ey + 2.4, PH + 8.0, PH + 9.4)]),
        bx(ex - 4.0, ex - 2.0, ey - 2.0, ey + 2.0, PH - 0.4, PH + 8.2),
        bx(ex + 2.0, ex + 4.0, ey - 2.0, ey + 2.0, PH - 0.4, PH + 8.2),
        bx(ex - 3.0, ex + 3.0, ey - 1.8, ey - 0.6, PH - 0.4, PH + 8.2),
    ];
    let zt = PH + 9.4;
    e.extend([
        lathe(cfg, &[[0.0, -0.1], [1.4, -0.1], [r + 0.1, 1.0], [r, 7.0], [0.0, 7.4]], ex - 1.6, ey + 0.3, zt, 20),
        bx(ex - 4.6, ex + 1.4, ey + 0.3 - r, ey + 0.3 + r, zt + 6.0, zt + 7.1),
        ball(cfg, ex - 1.6, ey + 0.3, zt + 7.6, 0.8, [1.0, 1.0, 1.0], 20),
    ]);
    for q in [-2.6, 2.6] {
        let px = ex - 1.6 + q;
        e.extend([
            lathe(cfg, &[[0.0, 1.2], [0.5, 1.2], [1.6, 2.2], [1.6, 2.7], [0.0, 2.7]], px, ey + 0.3, zt, 20),
            cyl(px, ey + 0.3, zt - 0.1, 0.6, 1.5, 12),
            cyl(px, ey + 0.3, zt + 2.5, r, 3.8, 12),
        ]);
    }
    e.extend(
        [v(2.4, 1.3, 1.6), v(3.6, 0.4, 2.6), v(2.3, -0.9, 1.0), v(3.7, -1.4, 1.8)]
            .into_iter()
            .map(|V3([x, y, h])| cyl(ex + x, ey + y, zt - 0.05, 0.85, h, 20)),
    );
    e.extend([stool(cfg, ex, ey - 4.8, PH, 5.0, 1.8), chest(cfg, ex + 5.6, ey + 6.4, PH, -90.0, 5.0, 3.2, 2.8)]);
    out.extend(e);
    let mut lan = ribs
        .iter()
        .copied()
        .zip([31.5, 35.0, 31.0].into_iter())
        .map(|([x, za], z)| lantern(cfg, x, 0.0, za - 1.0, z))
        .collect::<Vec<_>>();
    for [x, _za] in ribs.iter().copied() {
        lan.extend(if x != 0.0 {
            [-1.0, 1.0].into_iter().map(|s| lantern(cfg, x, s * 11.8, 36.5, 24.5)).collect::<Vec<_>>()
        } else {
            [-1.0, 1.0].into_iter().map(|s| lantern(cfg, x, s * 11.4, 38.0, 26.0)).collect::<Vec<_>>()
        });
    }
    out.extend(lan);
    out.extend([fungi(cfg, -30.8, 22.0, PH + 0.2, &mut rng, 4, 0.7, 3.2)]);
    filled(vec![("market", &union(&out) ^ &bx(-37.9, 37.9, -25.2, 25.2, 0.0, 200.0))])
}

/// Rolled bolt of cloth along local Y with a spiral end.
fn bolt(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, l: f64) -> Manifold {
    let m = cyl_y(x, z + r, r, y - l / 2.0, y + l / 2.0, cfg.seg(28));
    let c = if r > 1.2 && !cfg.fdm {
        vec![
            &cyl_y(x, z + r, r * 0.62, y - l / 2.0 - 1.0, y - l / 2.0 + 0.35, 24)
                - &cyl_y(x, z + r, r * 0.36, y - l / 2.0 - 2.0, y - l / 2.0 + 2.0, 24),
        ]
    } else {
        Vec::new()
    };
    diff(&m, &c)
}

/// Market stall, local frame: aisle side at y = 0, back screen at y = 11.4; the awning grows out of the
/// back screen at 45 degrees, so it prints without supports. Counter top at PH + 10.
fn stall(cfg: &Cfg, w: f64, style: &'static str, motif: &'static str) -> Manifold {
    let t = 1.4;
    let d = 11.4;
    let (zb, zf) = (PH + 20.0, PH + 29.8);
    let back = bx(-w / 2.0, w / 2.0, d - t, d, PH - 0.5, zb + 1.0);
    let mut g = arange(-w / 2.0 + 3.0, w / 2.0 - 1.0, 3.2)
        .into_iter()
        .map(|x| bx(x - 0.2, x + 0.2, d - 0.4, d + 1.0, PH - 1.0, zb + 3.0))
        .collect::<Vec<_>>();
    g.extend(
        arange(-w / 2.0 + 3.0, w / 2.0 - 1.0, 3.2)
            .into_iter()
            .map(|x| bx(x - 0.2, x + 0.2, 0.0, d - t + 0.35, PH - 1.0, zb + 3.0)),
    );
    let back = diff(&back, if !cfg.fdm { &g } else { &[] });
    let rails = [PH + 3.0, PH + 16.6]
        .into_iter()
        .map(|z| bx(-w / 2.0 - 0.3, w / 2.0 + 0.3, d - t - 0.3, d + 0.25, z, z + 1.4))
        .collect::<Vec<_>>();
    // awning: scalloped cloth, ridged along the slope
    let aw = prism(
        &vec![[0.4, zf - 0.6], [-0.5, zf - 0.6], [-0.5, zf + 1.0], [0.4, zf + 1.0], [d, zb + 1.0], [d, zb - 0.9]],
        -w / 2.0 - 0.8,
        w / 2.0 + 0.8,
    );
    let mut m = [vec![back, aw], rails].concat();
    let n = (w / 3.6).round_ties_even() as i64;
    let p = (w + 1.6) / n as f64;
    for k in 0..n {
        let u = -w / 2.0 - 0.8 + (k as f64 + 0.5) * p;
        m.push(if style != "plain" {
            prism(&vec![[0.4, zf + 0.6], [0.4, zf + 1.6], [d + 0.2, zb + 1.7], [d + 0.2, zb + 0.6]], u - p * 0.25, u + p * 0.25)
        } else {
            bx(u, u + 0.01, 0.0, 0.01, zf, zf + 0.01)
        });
        m.push(hull(&[
            bx(u - p / 2.0, u + p / 2.0, -0.5, 0.8, zf + 0.2, zf + 0.9),
            bx(u - p / 2.0 + 0.05, u + p / 2.0 - 0.05, -0.5, 0.8, zf - 0.8, zf - 0.7),
            bx(u - 0.6, u + 0.6, -0.5, 0.8, zf - 2.8, zf - 2.7),
        ]));
    }
    let r = cfg.pick(0.85, 0.95);
    for s in [-1.0, 1.0] {
        let x = s * (w / 2.0 - 0.6);
        m.extend([
            cyl(x, 1.3, PH - 0.4, r, zf - PH + 0.4, 16),
            lathe(cfg, &[[0.0, 0.0], [r + 0.9, 0.0], [r + 0.9, 0.9], [r, 1.8], [0.0, 1.8]], x, 1.3, PH - 0.2, 16),
        ]);
        m.push(rod(v(x, 1.3, zf - 7.5), v(x, 6.0, zf - 3.9), r * 0.8, 12));
    }
    // counter
    let c = vec![
        bx(-w / 2.0 + 2.6, w / 2.0 - 2.6, 3.0, 7.2, PH - 0.4, PH + 8.8),
        bx(-w / 2.0 + 1.9, w / 2.0 - 1.9, 2.3, 7.9, PH + 8.7, PH + 10.0),
    ];
    let pn = arange(-w / 2.0 + 5.4, w / 2.0 - 4.4, 4.4)
        .into_iter()
        .map(|u| pointed_shape(cfg, u, PH + 1.4, 3.0, 6.4, 2.0, 3.5, 0.0, Some(48)))
        .collect::<Vec<_>>();
    m.push(diff(&union(&c), &pn));
    if motif == "spider" {
        m.push(spider(cfg, 3.6, -0.8, 0.3).rotate(0.0, 0.0, 180.0).translate(0.0, d, PH + 10.0));
    } else if motif == "crescent" {
        m.push(crescent(cfg, 3.4, -0.8, 0.3, 90.0).rotate(0.0, 0.0, 180.0).translate(0.0, d, PH + 10.0));
    } else if motif == "web" {
        m.push(web_panel(cfg, w * 0.42, 12.4, PH + 4.2, d - 0.3, d + 0.7, 0.0, 9, 2, 0.0, None));
    } else {
        m.extend(
            [[0.0, 11.0], [-2.8, 7.5], [2.8, 6.5]]
                .into_iter()
                .map(|[x, h]| crystal(cfg, x, d + 0.1, PH + 4.6, 1.0, h, 0.0, 0.0, 0.0)),
        );
    }
    union(&m)
}

/// Lantern under a rib: chain, cap, crystal cage, pointed drop.
fn lantern(cfg: &Cfg, x: f64, y: f64, z_top: f64, z: f64) -> Manifold {
    let r = cfg.pick(0.5, 0.6);
    let mut out = vec![cyl(x, y, z + 7.4, r, z_top - z - 7.0, 12)];
    out.extend(arange(z + 9.2, z_top - 0.5, 1.9).into_iter().map(|q| ball(cfg, x, y, q, r + 0.4, [1.0, 1.0, 1.0], 12)));
    out.push(lathe(cfg, &[[0.0, -1.8], [0.4, -1.8], [2.1, 0.0], [2.1, 0.9], [0.0, 0.9]], x, y, z, 24));
    out.push(lathe(cfg, &[[0.0, 5.2], [1.2, 4.9], [2.3, 5.8], [2.3, 6.4], [0.7, 7.8], [0.0, 7.8]], x, y, z, 24));
    out.push(cyl(x, y, z + 0.5, 1.2, 5.0, 6));
    out.extend(if !cfg.fdm {
        (0..6)
            .map(|k| {
                let p = polar(x, y, 1.75, 60.0 * k as f64);
                cyl(p[0], p[1], z + 0.5, cfg.pick(0.35, 0.5), 5.6, 10)
            })
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    });
    union(&out)
}

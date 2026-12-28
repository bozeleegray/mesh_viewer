//! Plaza Market (#130), 3x2. Pieces: plaza (paving, three stalls, marker stone) and three thatch roofs.
use crate::geom::{V3, v};
use crate::kits::deepworks::on_side;
use crate::kits::jungle::{
    SIDES, Surface, WALL, basket, bowl, broadleaf, course_joints, feather, feather_shield, fern, flags, folded, jaguar_mask, jar,
    jungle_plate, kerb, litter, serpent_band, small, step_fret, sun_disk, thatch_roof, vine,
};
use crate::kits::underdark::{Area, PH, ball, filled, frustum, inset, lathe};
use crate::kits::village::{bx, cyl, cyl_y, diff, hull, hull_points, rod, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// stall width and depth over the posts
const SD: f64 = 9.6;
/// stall width and depth over the posts
const SW: f64 = 22.0;
/// stall beam top
const ZS: f64 = PH + 28.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 130;
    let mut rng = Rng::new(seed as u64);
    let p = [-36.6, 36.6, -23.8, 23.8];
    let plate = diff(
        &jungle_plate(cfg, 3.0, 2.0, seed, &[Area::Rect(p)], Vec::new(), 0.8, 0.2, &[], 0.3),
        &[flags(cfg, p[0], p[1], p[2], p[3], PH, &mut rng, cfg.pick(6.6, 8.0), 0.45)],
    );
    let zc = PH + 9.0;
    let zb = ZS - 2.4;
    // inner face of the screen
    let ys = SD - 2.1;
    let t = cfg.pick(1.1, 1.35);
    // 1 fruit
    let mut a = vec![stall(cfg, "fret", false)];
    // trays of round fruit
    for V3([x, r, q]) in [v(-6.6, 1.15, 1.0), v(6.4, 0.95, 1.15)] {
        a.push(bx(x - 2.6, x + 2.6, 2.0, 6.0, zc - 0.2, zc + 0.9));
        a.extend([-1.0, 0.0, 1.0].into_iter().flat_map(|i| {
            [-1.0, 1.0].into_iter().map(move |j| ball(cfg, x + i * 1.6, 4.0 + j * 1.3, zc + 1.4, r, [1.0, 1.0, q], 12))
        }));
        a.extend([-0.5, 0.5].into_iter().map(|i| ball(cfg, x + i * 1.6, 4.0, zc + 1.4 + 1.1 * r, r, [1.0, 1.0, q], 12)));
    }
    // pineapples
    for [x, y] in [[-1.8, 4.9], [1.6, 4.5]] {
        a.extend([ball(cfg, x, y, zc + 1.7, 1.55, [1.0, 1.0, 1.3], 10)]);
        a.extend(
            [0.0, 90.0, 180.0, 270.0]
                .into_iter()
                .map(|q| feather(cfg, 2.8, 1.3, t).rotate(20.0, 0.0, 0.0).rotate(0.0, 0.0, q).translate(x, y, zc + 3.0)),
        );
    }
    a.push(ball(cfg, 0.0, 2.6, zc + 0.55, 0.9, [1.4, 1.0, 0.9], 12));
    // bunches of plantains tied to the screen
    for x in [-5.0, 5.0] {
        a.push(rod(v(x, ys - 0.4, zc + 14.5), v(x, ys - 0.9, zc + 5.0), 0.8, 12));
        a.extend([zc + 6.0, zc + 8.6, zc + 11.2].into_iter().flat_map(|z| {
            [-1.1_f64, -0.37, 0.37, 1.1].into_iter().map(move |q| {
                hull(&[
                    ball(cfg, x, ys - 0.8, z, 0.7, [1.0, 1.0, 1.0], 10),
                    ball(cfg, x + 2.0 * q.sin(), ys - 0.5 - 1.3 * q.cos(), z + 0.7, 0.8, [1.0, 1.0, 1.0], 10),
                    ball(cfg, x + 2.2 * q.sin(), ys - 0.5 - 1.5 * q.cos(), z + 2.4, 0.6, [1.0, 1.0, 1.0], 10),
                ])
            })
        }));
    }
    // 2 feathers and cloth
    let mut b =
        vec![stall(cfg, "serpent", false), folded(cfg, -6.8, 4.0, zc, 4.6, 3.6, 4), folded(cfg, -1.8, 4.2, zc, 4.0, 3.2, 2)];
    b.extend([jar(cfg, 2.4, 4.3, zc, 1.5, 3.2), jar(cfg, 6.4, 4.3, zc, 1.8, 3.8)]);
    b.extend([v(2.4, 5.2, 2.8), v(6.4, 6.2, 3.4)].into_iter().flat_map(|V3([x, q, h])| {
        (0..5).map(move |k| {
            feather(cfg, q, 1.9, t).rotate(13.0, 0.0, 0.0).rotate(0.0, 0.0, 72.0 * k as f64).translate(x, 4.3, zc + h)
        })
    }));
    // length of cloth over the counter
    b.extend([bx(-4.4, 0.8, 1.0, 5.4, zc - 0.1, zc + 0.6), bx(-4.4, 0.8, 1.0, 2.2, PH + 1.8, zc + 0.6)]);
    b.extend([step_fret(cfg, -1.8, PH + 6.2, 1.6, 0.6, 1.4, 1.0)]);
    b.extend([-3.8, -2.4, -1.1, 0.2].into_iter().map(|u| {
        hull_points(
            &[1.0, 2.2]
                .into_iter()
                .flat_map(|y| {
                    [[-0.6, PH + 1.9], [0.6, PH + 1.9], [0.0, PH + 0.6]].into_iter().map(move |[p_, z]| v(u + p_, y, z))
                })
                .collect::<Vec<_>>(),
        )
    }));
    b.extend(
        [(-5.6, 1), (5.6, 2)]
            .into_iter()
            .map(|(q, k)| feather_shield(cfg, q, zc + 10.4, 2.7, k as f64, -1.3).translate(0.0, ys + 0.2, 0.0)),
    );
    b.extend(
        [-44.0, -22.0, 0.0, 22.0, 44.0]
            .into_iter()
            .map(|w| feather(cfg, 6.2, 1.7, t).rotate(0.0, w, 0.0).translate(0.0, ys - 0.2, zc + 7.6)),
    );
    b.extend([ball(cfg, 0.0, ys - 0.3, zc + 7.6, 1.3, [1.0, 1.0, 1.0], 14)]);
    // 3 pottery
    let mut c = vec![
        stall(cfg, "sun", true),
        jar(cfg, -7.0, 4.0, zc, 1.8, 4.6),
        jar(cfg, -3.0, 4.4, zc, 1.5, 3.4),
        jar(cfg, 6.8, 4.2, zc, 1.9, 5.0),
        bowl(cfg, 3.2, 4.2, zc, 1.7, 1.5, "fruit"),
    ];
    // nested bowls
    c.push(lathe(
        cfg,
        &[
            [0.0, -0.1],
            [1.0, -0.1],
            [1.0, 0.5],
            [1.7, 1.6],
            [1.7, 2.4],
            [1.2, 2.4],
            [1.2, 2.9],
            [1.8, 3.6],
            [1.8, 4.4],
            [0.0, 4.4],
        ],
        0.2,
        4.4,
        zc,
        20,
    ));
    // painted plates standing on the screen's top rail
    for (x, k) in [(-4.9, 0), (3.4, 1)] {
        let z = PH + 11.2;
        let pl = [
            vec![cyl_y(0.0, z, 2.7, -cfg.pick(0.7, 0.9), cfg.pick(0.7, 0.9), 28)],
            [0.0, 180.0]
                .into_iter()
                .flat_map(|f| {
                    [
                        diff(
                            &cyl_y(0.0, z, 2.7, -cfg.pick(1.0, 1.2), -0.6, 28),
                            &[cyl_y(0.0, z, cfg.pick(1.9, 1.5), -2.0, 0.0, 24)],
                        )
                        .rotate(0.0, 0.0, f),
                        vec![
                            cyl_y(0.0, z, cfg.pick(1.0, 0.8), -cfg.pick(1.0, 1.2), -0.5, 14),
                            if !cfg.fdm {
                                step_fret(cfg, 0.0, z, 1.0, -1.0, -0.5, 1.0)
                            } else {
                                cyl_y(0.0, z, 0.8, -1.2, -0.5, 14)
                            },
                        ][k as usize]
                            .rotate(0.0, 0.0, f),
                    ]
                    .into_iter()
                    .map(move |q| q)
                })
                .collect::<Vec<_>>(),
        ]
        .concat();
        c.push(union(&pl).translate(x, SD - 1.25, 0.0));
    }
    // clay figurine
    c.extend([
        ball(cfg, -0.8, SD - 1.25, PH + 10.2, 1.5, [1.0, 0.8, 1.0], 14),
        ball(cfg, -0.8, SD - 1.4, PH + 12.2, 1.0, [1.0, 0.9, 1.0], 12),
    ]);
    let mut back = vec![
        union(&[
            bx(-6.0, 6.0, SD - 0.5, SD + 0.3, PH + 11.0, PH + 12.2),
            jaguar_mask(cfg, 0.0, PH + 17.0, 3.0, -1.0, 0.5).rotate(0.0, 0.0, 180.0).translate(0.0, SD - 0.4, 0.0),
        ]),
        union(&[sun_disk(cfg, 0.0, PH + 14.0, 5.0, -0.9, 0.4, 16).rotate(0.0, 0.0, 180.0).translate(0.0, SD - 0.4, 0.0)]),
        union(&[serpent_band(cfg, -7.4, 7.4, PH + 4.8, 4.6, -0.9, 0.4, 1.0).rotate(0.0, 0.0, 180.0).translate(
            0.0,
            SD - 0.4,
            0.0,
        )]),
    ];
    back[0] = &back[0]
        + &union(
            &[-5.0, 5.0]
                .into_iter()
                .map(|u| {
                    step_fret(cfg, u, PH + 7.0, 1.7, -0.7, 0.4, if u > 0.0 { 1.0 } else { -1.0 })
                        .rotate(0.0, 0.0, 180.0)
                        .translate(0.0, SD - 0.4, 0.0)
                })
                .collect::<Vec<_>>(),
        );
    // post feet leave 25.5 mm clear both ways
    let (xc, ys_) = (24.5, 13.5);
    let n = |m: &Manifold, x: f64| m.translate(x, ys_, 0.0);
    let s = |m: &Manifold, x: f64| m.rotate(0.0, 0.0, 180.0).translate(x, -ys_, 0.0);
    let mut m = vec![
        plate,
        n(&union(&[a, vec![back[0].clone()]].concat()), -xc),
        n(&union(&[b, vec![back[1].clone()]].concat()), xc),
        s(&union(&[c, vec![back[2].clone()]].concat()), -xc),
        marker(cfg, xc, -17.0, &mut rng),
    ];
    // goods on the ground outside the aisles
    m.extend([basket(cfg, xc - 7.4, -21.0, PH, 2.0, 3.0, "pods"), jar(cfg, xc + 8.6, -21.0, PH, 2.0, 5.2)]);
    let m = union(&m);
    let sf = Surface::new(&m);
    let gr = vec![
        moss(cfg, &sf, p, cfg.choose(1500, 900), &mut rng, 0.2),
        broadleaf(cfg, xc + 9.6, -10.6, PH, 3.4, &mut rng, 5, 52.0),
        fern(cfg, xc - 8.6, -15.4, PH, 3.0, &mut rng, 7),
        fern(cfg, 0.0, 22.0, PH, 3.6, &mut rng, 8),
        broadleaf(cfg, 5.0, 23.0, PH, 2.6, &mut rng, 5, 52.0),
        small(cfg, || broadleaf(cfg, -4.6, 22.6, PH, 3.0, &mut rng, 5, 52.0)),
        broadleaf(cfg, -9.0, -21.6, PH, 3.0, &mut rng, 5, 52.0),
        small(cfg, || fern(cfg, -4.0, -22.4, PH, 2.8, &mut rng, 7)),
        vine(
            cfg,
            &sf,
            &[[-33.0, PH + 1.0], [-31.0, PH + 8.0], [-33.6, PH + 16.0], [-32.0, zb]],
            &mut rng,
            Some(180.0),
            2,
            3.0,
            1.6,
        ),
        vine(cfg, &sf, &[[17.0, PH + 1.0], [19.0, PH + 9.0], [16.0, PH + 18.0]], &mut rng, Some(180.0), 2, 3.0, 1.6),
        vine(
            cfg,
            &sf,
            &[[xc - 3.0, PH + 1.0], [xc - 2.6, PH + 8.0], [xc - 3.0, PH + 16.0], [xc - 1.6, PH + 22.0]],
            &mut rng,
            Some(0.0),
            2,
            3.0,
            1.6,
        ),
        litter(
            cfg,
            &sf,
            &[[-36.0, 36.0, -23.0, -20.0], [-36.0, 36.0, 20.0, 23.0], [-10.0, 10.0, -20.0, 20.0]],
            cfg.choose(24, 14),
            &mut rng,
            [2.6, 3.8],
        ),
    ];
    let area = bx(-38.0, 38.0, -25.3, 25.3, 0.0, 200.0);
    let mut out = vec![("plaza", &union(&[vec![m], gr].concat()) ^ &area)];
    for (k, x, y0) in [("roof_fruit", -xc, ys_), ("roof_feathers", xc, ys_), ("roof_pottery", -xc, -ys_ - SD)] {
        let b = [x - SW / 2.0, x + SW / 2.0, y0, y0 + SD];
        let r = thatch_roof(cfg, b, ZS, &mut rng, 2.2, 50.0, WALL, 3.2, 0.35);
        let sr = Surface::new(&r);
        let up_front = [[x - 10.0, y0 - 1.0], [x - 6.0, y0 + 1.6], [x - 3.0, y0 + 0.4], [x + 1.0, y0 + 2.0]];
        let behind = [[x + 1.0, y0 + 11.0], [x + 4.0, y0 + 8.4], [x + 8.0, y0 + 9.6]];
        let r = union(&[
            r,
            vine(cfg, &sr, &up_front, &mut rng, None, 2, 3.0, 1.6),
            vine(cfg, &sr, &behind, &mut rng, None, 2, 3.0, 1.6),
        ]);
        out.push((k, &r ^ &bx(-38.0, 38.0, -25.3, 25.3, ZS, 200.0)));
    }
    filled(out)
}

/// Moss cushions along the flag joints: random spots whose surface lies under the flag tops.
fn moss(cfg: &Cfg, sf: &Surface, area: [f64; 4], n: i64, rng: &mut Rng, depth: f64) -> Manifold {
    let p = (0..n).map(|_| [rng.uniform(area[0], area[1]), rng.uniform(area[2], area[3])]).collect::<Vec<_>>();
    let mut out = Vec::new();
    for h in sf.down(&p, 200.0).into_iter().flatten() {
        if PH - 1.0 < h.0[2] && h.0[2] < PH - depth {
            let r = rng.uniform(0.7, 1.15);
            out.push(ball(cfg, h.0[0], h.0[1], PH - 0.15, r, [1.0, 1.0, 0.55], 10));
        }
    }
    if !out.is_empty() { union(&out) } else { Manifold::empty() }
}

/// Stall frame, open to local -Y, centered on x: x +-SW/2, y 0..SD: posts, beams with knee braces, woven back screen,
/// counter with a carved front (low: the screen ends under the counter top, so the goods show on both sides).
/// Counter top PH + 9.
fn stall(cfg: &Cfg, cloth: &'static str, low: bool) -> Manifold {
    let b = [-SW / 2.0, SW / 2.0, 0.0, SD];
    let r = 1.25;
    let zb = ZS - 2.4;
    let ring = &bx(b[0], b[1], b[2], b[3], zb, ZS)
        - &{
            let p = inset(b, WALL);
            bx(p[0], p[1], p[2], p[3], zb - 1.0, ZS + 1.0)
        };
    let mut m = vec![ring, kerb(b, ZS, WALL)];
    let (gx, gy) = (SW / 2.0 - 1.25, [1.25, SD - 1.25]);
    for x in [-gx, gx] {
        let s = if x < 0.0 { 1.0 } else { -1.0 };
        for y in gy {
            m.extend([
                cyl(x, y, PH - 0.4, r, zb - PH + 0.5, 18),
                lathe(cfg, &[[0.0, -0.3], [2.0, -0.3], [2.0, 0.8], [1.25, 1.6], [0.0, 1.6]], x, y, PH, 18),
            ]);
            m.extend([6.6, 5.2].into_iter().map(|q| cyl(x, y, zb - q, r + 0.35, 1.0, 18)));
            m.push(hull_points(
                &[-0.9, 0.9]
                    .into_iter()
                    .flat_map(|b_| {
                        [[0.0, -4.6], [0.0, -2.8], [2.8, 0.1], [4.6, 0.1]]
                            .into_iter()
                            .map(move |[a, c]| v(x + s * a, y + b_, zb + c))
                    })
                    .collect::<Vec<_>>(),
            ));
        }
    }
    // screen: woven mat, both faces
    let zs = if low { PH + 8.4 } else { zb };
    let scr = bx(-gx, gx, SD - 2.1, SD - 0.4, PH - 0.3, zs + 0.1);
    let c = 3.2;
    let (g, d) = (cfg.pick(0.35, 0.55), 0.3);
    let mut cu = Vec::new();
    let (nx, nz) = ((2.0 * gx / c) as i64, ((zs - PH) / c) as i64);
    // FDM: one groove a cell, so the strips stay over 1 mm
    let fs = cfg.choose([0.33, 0.67].to_vec(), vec![0.5]);
    let (cx, cz) = (2.0 * gx / nx as f64, (zs - PH) / nz as f64);
    for i in 0..nx {
        for j in 0..nz {
            let (u0, z0) = (-gx + i as f64 * cx, PH + j as f64 * cz);
            let q = if (i + j) % 2 != 0 {
                fs.iter()
                    .copied()
                    .map(|f| bx(u0 + cx * f - g / 2.0, u0 + cx * f + g / 2.0, -1.0, d, z0 + 0.15, z0 + cz - 0.15))
                    .collect::<Vec<_>>()
            } else {
                fs.iter()
                    .copied()
                    .map(|f| bx(u0 + 0.15, u0 + cx - 0.15, -1.0, d, z0 + cz * f - g / 2.0, z0 + cz * f + g / 2.0))
                    .collect::<Vec<_>>()
            };
            cu.extend([union(&q).translate(0.0, SD - 2.1, 0.0), union(&q).rotate(0.0, 0.0, 180.0).translate(0.0, SD - 0.4, 0.0)]);
        }
    }
    m.push(diff(&scr, &cu));
    m.extend(
        (if low { [PH + 0.2, zs - 0.6].to_vec() } else { vec![PH + 0.2] })
            .into_iter()
            .map(|z| bx(-gx, gx, SD - 2.5, SD, z, z + 1.2)),
    );
    // counter
    let c_ = [-gx + 0.6, gx - 0.6, 2.0, 6.0];
    let ct = vec![bx(c_[0], c_[1], c_[2], c_[3], PH - 0.3, PH + 8.2), frustum(&c_, PH + 7.4, &inset(c_, -0.6), PH + 8.0), {
        let p = inset(c_, -0.6);
        bx(p[0], p[1], p[2], p[3], PH + 7.99, PH + 9.0)
    }];
    m.push(diff(&union(&ct), &[bx(c_[0] + 1.0, c_[1] - 1.0, 0.0, 2.5, PH + 1.4, PH + 6.6)]));
    if cloth == "fret" {
        m.extend(
            [-6.4, -2.2, 2.2, 6.4]
                .into_iter()
                .map(|u| step_fret(cfg, u, PH + 4.0, 1.8, 1.7, 3.0, if u > 0.0 { 1.0 } else { -1.0 })),
        );
    } else if cloth == "serpent" {
        m.push(serpent_band(cfg, c_[0] + 1.6, c_[1] - 1.6, PH + 4.0, 3.8, 1.7, 3.0, 1.0));
    } else {
        m.extend([sun_disk(cfg, 0.0, PH + 4.0, 2.4, 1.6, 3.0, 16)]);
        m.extend([-5.6, 5.6].into_iter().map(|u| step_fret(cfg, u, PH + 4.0, 1.7, 1.7, 3.0, if u > 0.0 { 1.0 } else { -1.0 })));
    }
    union(&m)
}

/// Carved market marker: two-step foot and a tapering slab with a sun, a serpent, hooks and a jaguar.
fn marker(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let mut m = Vec::new();
    for V3([a, z0, z1]) in [v(6.4, PH - 0.3, PH + 2.0), v(5.0, PH + 1.99, PH + 4.0)] {
        let r = [-a, a, -a + 0.8, a - 0.8];
        m.push(diff(
            &frustum(&r, z0, &inset(r, 0.3), z1),
            &SIDES
                .iter()
                .copied()
                .map(|s| on_side(&course_joints(cfg, 2.0 * a, z0.max(PH), z1, rng, 99.0, 5.0, 0.35, 0.0), s, r))
                .collect::<Vec<_>>(),
        ));
    }
    let z0 = PH + 3.9;
    m.extend([
        frustum(&[-3.8, 3.8, -2.3, 2.3], z0, &[-3.3, 3.3, -1.9, 1.9], z0 + 20.0),
        frustum(&[-3.3, 3.3, -1.9, 1.9], z0 + 19.5, &[-4.1, 4.1, -2.7, 2.7], z0 + 20.6),
        bx(-4.1, 4.1, -2.7, 2.7, z0 + 20.5, z0 + 22.0),
        frustum(&[-4.1, 4.1, -2.7, 2.7], z0 + 21.9, &[-1.5, 1.5, -0.8, 0.8], z0 + 24.6),
    ]);
    let f = vec![
        jaguar_mask(cfg, 0.0, z0 + 15.4, 2.7, -0.9, 1.0),
        sun_disk(cfg, 0.0, z0 + 8.6, 3.2, -0.9, 0.9, 16),
        step_fret(cfg, 0.0, z0 + 2.9, 1.7, -0.7, 0.8, 1.0),
    ];
    m.extend([union(&f).translate(0.0, -2.1, 0.0), union(&f).rotate(0.0, 0.0, 180.0).translate(0.0, 2.1, 0.0)]);
    for (s, r) in [("left", 1.0), ("right", -1.0)] {
        m.extend(
            [3.0, 8.0, 13.0, 17.5]
                .into_iter()
                .map(|q| on_side(&step_fret(cfg, 0.0, z0 + q, 1.35, -0.6, 0.9, r), s, [-3.55, 3.55, -2.0, 2.0])),
        );
    }
    union(&m).translate(x, y, 0.0)
}

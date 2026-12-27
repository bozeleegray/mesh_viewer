//!
use crate::geom::{modulo, v, V3};
use crate::kits::infernal::{
    basalt_face, basalt_plate, bone, bottle, flame, horn, horned_mask, horned_skull, imp, jag, mark, rack, shelf, shield,
    soul_face, tip, PH,
};
use crate::kits::underdark::{ball, lathe, turn};
use crate::kits::village::{bx, chain, cone, cyl, cyl_x, cyl_y, diff, hull_points, rod, union, CLEAR};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// stall: width, depth to the back of its wall
const SW: f64 = 19.0;
/// stall: width, depth to the back of its wall
const SD: f64 = 11.0;
/// underside of the canopies
const ZE: f64 = 27.0;
/// locating pins of a canopy
const PINS: [[f64; 2]; 4] = [[-6.9, 1.7], [-4.5, 9.3], [6.9, 1.7], [4.5, 9.3]];
/// stall center in x, counter front in y
const XC: f64 = 25.2;
/// stall center in x, counter front in y
const YC: f64 = 13.2;
/// back wall
const WT: f64 = 2.4;
/// counter top
const CT: f64 = 11.4;
/// posts at the counter's ends
const POST: f64 = 8.2;
/// half-sizes of the plate
const AX: f64 = 37.8;
/// half-sizes of the plate
const AY: f64 = 25.2;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(245);
    let cr = vec![
        jag([-31.0, 0.5], [-14.0, -1.0], &mut rng, 9, 1.1),
        jag([13.0, 1.0], [32.0, -0.5], &mut rng, 9, 1.1),
        jag([-2.0, -21.0], [1.5, -7.0], &mut rng, 8, 1.0),
        jag([-9.0, 5.0], [8.0, 4.0], &mut rng, 9, 1.0),
    ];
    let mut m = vec![basalt_plate(cfg, 3.0, 2.0, &mut rng, &(if cfg.fdm { Vec::new() } else { cr }), None, 5.5, 0.2, PH)];
    let mut roofs: Vec<Manifold> = Vec::new();
    for (k, [sx, sy]) in [[-1.0, 1.0], [1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]].into_iter().enumerate() {
        let put = |q: &Manifold| q.rotate(0.0, 0.0, if sy > 0.0 { 0.0 } else { 180.0 }).translate(sx * XC, sy * YC, 0.0);
        let stall = stall_frame(cfg, &mut rng, k);
        let goods = if k == 0 {
            goods_masks(cfg)
        } else {
            if k == 1 {
                goods_souls(cfg, &mut rng)
            } else {
                if k == 2 {
                    goods_weapons(cfg)
                } else {
                    goods_maps(cfg, &mut rng)
                }
            }
        };
        m.push(put(&union(&[stall, goods])));
        roofs.push(put(&canopy(cfg, k, 4)));
    }
    m.push(imp_cage(cfg, 0.0, 19.0, 5.3, 17.5));
    // stock beside the cage
    for s in [-1.0, 1.0] {
        let x = s * 11.0;
        m.push(bx(x - 2.4, x + 2.4, 18.6, 23.6, PH - 0.5, PH + 5.0));
        for a in [-1.9, 1.9] {
            m.push(bx(x + a - 0.5, x + a + 0.5, 18.2, 24.0, PH - 0.5, PH + 5.4));
        }
        m.push(bx(x - 2.8, x + 2.8, 18.2, 24.0, PH + 1.6, PH + 2.7));
    }
    m.extend([
        horned_skull(cfg, -11.0, 21.0, PH + 4.9, cfg.pick(2.0, 2.4), 10.0, true),
        bottle(cfg, 10.2, 20.0, PH + 4.9, 1.4, 5.0, 0.0),
        bottle(cfg, 12.0, 22.0, PH + 4.9, 1.2, 4.2, 1.0),
        bone(cfg, v(-12.6, 15.4, PH + 0.9), v(-8.6, 16.6, PH + 0.9), 0.65),
        horned_skull(cfg, 10.6, 16.0, PH, 1.5, -25.0, false),
    ]);
    // arches over the three entrances, their posts outside the 1-inch aisles
    m.push(skull_arch(cfg, &mut rng, 14.5, PH + 16.0).translate(0.0, -23.2, 0.0));
    for s in [-1.0, 1.0] {
        m.push(skull_arch(cfg, &mut rng, 14.5, PH + 16.0).rotate(0.0, 0.0, 90.0 * s).translate(s * 36.2, 0.0, 0.0));
    }
    let lim = bx(-AX, AX, -AY, AY, 0.0, 99.0);
    Ok(Built {
        pieces: vec![
            ("market", &union(&m) ^ &lim),
            ("roof_1", &roofs[0] ^ &lim),
            ("roof_2", &roofs[1] ^ &lim),
            ("roof_3", &roofs[2] ^ &lim),
            ("roof_4", &roofs[3] ^ &lim),
        ],
        info: Vec::new(),
    })
}

/// Hide stretched over claw ribs: flat underside with sockets, sagging bays, a ridge with a horn at each end.
fn canopy(cfg: &Cfg, k: usize, n: i64) -> Manifold {
    let (x0, x1, ya, yb) = (-SW / 2.0 + 0.3, SW / 2.0 - 0.3, -1.2, SD + 0.8);
    let (yr, h, e) = (5.6, 7.0, 1.4);
    let b = (x1 - x0) / n as f64;
    let mut m: Vec<Manifold> = Vec::new();
    for i in 0..n {
        let (a, c) = (x0 + i as f64 * b, x0 + (i as f64 + 1.0) * b);
        let sec = vec![[a, 0.0], [a + b * 0.25, 0.5], [a + b * 0.5, 0.68], [a + b * 0.75, 0.5], [c, 0.0]];
        for ([p, u_], [q, v_]) in sec.windows(2).map(|w| (w[0], w[1])) {
            let mut pts: Vec<V3> = Vec::new();
            for [x, dn] in [[p, u_], [q, v_]] {
                pts.extend([
                    v(x, ya + 0.9 * dn, ZE),
                    v(x, yb - 0.4 * dn, ZE),
                    v(x, ya + 0.9 * dn, ZE + e),
                    v(x, yb - 0.4 * dn, ZE + e),
                    v(x, yr - 0.5, ZE + h - dn),
                    v(x, yr + 0.5, ZE + h - dn),
                ]);
            }
            m.push(hull_points(&pts));
        }
    }
    let r = cfg.pick(0.7, 0.8);
    let zz = |f: f64| ZE + e + (h - e) * f;
    let lim = bx(x0 - 0.9, x1 + 0.9, ya - 0.9, SD + 0.95, ZE, 99.0);
    for i in 0..n + 1 {
        let x = (x0 + i as f64 * b).max(x0 + 0.3).min(x1 - 0.3);
        m.push(
            &chain(
                &[
                    v(x, ya + 0.2, ZE + 0.7),
                    v(x, ya + 0.1, zz(0.0)),
                    v(x, yr, zz(1.0) + 0.1),
                    v(x, yb - 0.1, zz(0.0)),
                    v(x, yb - 0.2, ZE + 0.7),
                ],
                &[r, r, r + 0.1, r, r],
                12,
            ) ^ &lim,
        );
        if 0 < i && i < n {
            m.push(horn(
                cfg,
                &[v(x, yr, zz(1.0)), v(x, yr - 0.3, zz(1.0) + 1.6), v(x, yr + 0.4, zz(1.0) + 3.4)],
                0.95,
                tip(cfg),
                0,
                12,
                1.0,
            ));
        }
    }
    for [s, x] in [[-1.0, x0], [1.0, x1]] {
        m.push(horn(
            cfg,
            &[
                v(x - s * 1.0, yr, zz(1.0) - 0.6),
                v(x + s * 0.0, yr, zz(1.0) + 1.6),
                v(x + s * 0.3, yr, zz(1.0) + 4.0),
                v(x - s * 1.4, yr, zz(1.0) + 6.4),
            ],
            1.35,
            tip(cfg),
            2,
            14,
            1.0,
        ));
        m.push(turn(&mark(cfg, (k + 1) % 4, 1.7, -0.6, 0.4, false, None), 0.0, 0.0, 90.0 * s).translate(x, yr, ZE + 2.9));
    }
    // mark sewn on the front slope, seams on the back one
    let lean = (yr - 0.5 - ya).atan2(h - e).to_degrees();
    m.push(mark(cfg, k, 2.5, -0.5, 0.9, true, None).rotate(-lean, 0.0, 0.0).translate(0.0, (ya + yr) / 2.0 - 0.15, zz(0.5)));
    let lb = (yb - yr - 0.5).atan2(h - e).to_degrees();
    m.push(mark(cfg, (k + 2) % 4, 2.3, -0.5, 1.1, true, None).rotate(-lb, 0.0, 0.0).rotate(0.0, 0.0, 180.0).translate(
        0.0,
        (yb + yr) / 2.0 + 0.1,
        zz(0.5),
    ));
    diff(&union(&m), &PINS.iter().copied().map(|[x, y]| cyl(x, y, ZE - 1.0, 0.9 + CLEAR, 2.95, 20)).collect::<Vec<_>>())
}

/// Back wall with columnar basalt outside, clawed counter, two horned posts with pins for the canopy.
fn stall_frame(cfg: &Cfg, rng: &mut Rng, k: usize) -> Manifold {
    let w = SW / 2.0;
    let y0 = SD - WT;
    let mut m = vec![
        bx(-w, w, y0, SD, PH - 0.7, ZE),
        basalt_face(cfg, SW, PH, ZE - 1.6, rng, [2.8, 4.4], [6.0, 13.0], [0.15, 0.8], &[])
            .rotate(0.0, 0.0, 180.0)
            .translate(0.0, SD, 0.0),
    ];
    for s in [-1.0, 1.0] {
        m.push(
            turn(&basalt_face(cfg, WT, PH, ZE - 1.6, rng, [2.0, 2.4], [6.0, 13.0], [0.1, 0.4], &[]), 0.0, 0.0, 90.0 * s)
                .translate(s * w, SD - WT / 2.0, 0.0),
        );
    }
    m.push(bx(-w - 0.3, w + 0.3, y0 + 0.5, SD + 0.6, ZE - 1.7, ZE));
    // outside: a marked iron plate held by two claws, over a hanging chain
    m.extend([
        cyl_y(0.0, PH + 14.5, 4.2, SD - 0.5, SD + 0.7, 8),
        turn(&mark(cfg, k, 3.2, -SD - 1.2, -SD - 0.5, true, None), 0.0, 0.0, 180.0).translate(0.0, 0.0, PH + 14.5),
    ]);
    for s in [-1.0, 1.0] {
        m.push(
            &horn(
                cfg,
                &[
                    v(s * 6.6, SD + 0.1, ZE - 2.0),
                    v(s * 6.9, SD + 0.35, PH + 16.0),
                    v(s * 6.2, SD + 0.2, PH + 11.0),
                    v(s * 3.6, SD + 0.35, PH + 10.2),
                ],
                1.1,
                0.6,
                0,
                14,
                1.0,
            ) ^ &bx(-20.0, 20.0, 0.0, SD + 1.15, 0.0, 99.0),
        );
    }
    for s in [-1.0, 1.0] {
        for a in [2.4, 5.0, 7.6] {
            m.push(
                &horn(
                    cfg,
                    &[
                        v(s * a, SD, PH - 0.5),
                        v(s * a, SD + 0.35, PH + 2.0),
                        v(s * (a - 0.2), SD + 0.3, PH + 4.6),
                        v(s * (a - 0.6), SD, PH + 7.0),
                    ],
                    1.0,
                    0.5,
                    0,
                    12,
                    1.0,
                ) ^ &bx(-20.0, 20.0, 0.0, SD + 1.15, 0.0, 99.0),
            );
        }
    }
    // counter: slab over a front of ribs and a mark
    m.extend([
        bx(-w + 1.0, w - 1.0, 0.7, 4.0, PH - 0.7, CT - 0.5),
        hull_points(&{
            let mut list = Vec::new();
            for s in [-1.0, 1.0] {
                for [a, y, z] in [
                    [w - 1.0, 0.7, CT - 1.9],
                    [w - 0.6, 0.0, CT - 1.2],
                    [w - 0.6, 0.0, CT],
                    [w - 0.6, 4.8, CT],
                    [w - 0.6, 4.8, CT - 1.2],
                    [w - 1.0, 4.0, CT - 1.9],
                ] {
                    list.push(v(s * a, y, z));
                }
            }
            list
        }),
    ]);
    for u_ in [-5.8, -3.8, 3.8, 5.8] {
        m.push(horn(
            cfg,
            &[v(u_, 0.8, PH + 7.4), v(u_, 0.2, PH + 5.2), v(u_, 0.4, PH + 2.6), v(u_ + 0.01, 0.0, PH - 0.2)],
            0.8,
            0.8,
            0,
            12,
            1.0,
        ));
    }
    m.push(mark(cfg, k, 2.6, 0.0, 1.0, true, None).translate(0.0, 0.0, PH + 3.9));
    for s in [-1.0, 1.0] {
        let x = s * POST;
        m.extend([
            horn(
                cfg,
                &[v(x, 1.7, PH - 0.5), v(x + s * 0.35, 1.5, PH + 8.0), v(x - s * 0.2, 1.7, PH + 16.0), v(x, 1.7, ZE - 1.3)],
                1.45,
                1.15,
                5,
                16,
                1.0,
            ),
            &lathe(cfg, &[[0.0, -0.4], [1.7, -0.4], [1.7, 0.6], [1.2, 1.6], [0.0, 1.6]], x, 1.7, PH, 20)
                ^ &bx(-w, w, 0.0, 9.0, 0.0, 99.0),
            cone(x, 1.7, ZE - 2.8, 1.0, 2.2, 1.61, 20),
            cyl(x, 1.7, ZE - 1.2, 2.2, 1.2, 20),
        ]);
    }
    union(&[m, PINS.iter().copied().map(|[x, y]| cone(x, y, ZE - 0.1, 0.9, 0.75, 1.7, 20)).collect::<Vec<_>>()].concat())
}

fn goods_masks(cfg: &Cfg) -> Manifold {
    let y = SD - WT;
    let mut m = [
        [-1.0, 1.0]
            .into_iter()
            .map(|s| horned_mask(cfg, cfg.pick(0.86, 1.0)).translate(s * 5.0, y + 0.1, PH + 17.6))
            .collect::<Vec<_>>(),
        vec![soul_face(cfg, 0.0, 0.0, 0, 0.8, 0.0).translate(0.0, y - 0.1, PH + 16.6)],
    ]
    .concat();
    for s in [-1.0, 1.0] {
        m.push(soul_face(cfg, 0.0, 0.0, 0, 0.72, 0.0).translate(s * 5.0, y - 0.1, PH + 10.6));
    }
    m.push(ball(cfg, 0.0, y - 0.2, PH + 21.6, 0.9, [1.0, 1.0, 1.0], 12));
    // on the counter, leaning on a wedge
    for [x, s] in [[-5.0, 0.72], [0.2, 0.8], [5.2, 0.72]] {
        m.extend([
            hull_points(&{
                let mut list = Vec::new();
                for i in [-1.0, 1.0] {
                    for [a, b] in [[2.2, CT - 0.3], [4.7, CT - 0.3], [4.0, CT + 5.6], [4.7, CT + 5.6]] {
                        list.push(v(x + i * 1.7, a, b));
                    }
                }
                list
            }),
            (if cfg.fdm && s < 0.8 { soul_face(cfg, 0.0, 0.0, 0, 0.9, 0.0) } else { horned_mask(cfg, cfg.pick(s, 1.0)) })
                .rotate(-14.0, 0.0, 0.0)
                .translate(x, 3.3, CT + cfg.pick(4.3 * s + 0.4, 4.6)),
        ]);
    }
    union(&m)
}

/// Large flask on a clawed foot with a face pressed against the glass.
fn soul_flask(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let mut m = vec![
        bottle(cfg, 0.0, 0.0, 0.6, 2.5, 8.6, 0.0),
        lathe(cfg, &[[0.0, -0.2], [2.4, -0.2], [1.7, 1.0], [0.0, 1.0]], 0.0, 0.0, 0.0, 20),
    ];
    m.push(
        &soul_face(cfg, 0.0, 0.0, 0, cfg.pick(0.5, 0.62), 0.0).translate(0.0, -1.75, 3.2) ^ &bx(-1.9, 1.9, -9.0, 0.0, 0.9, 6.0),
    );
    union(&m).translate(x, y, z)
}

fn goods_souls(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let y = SD - WT;
    let mut m: Vec<Manifold> = Vec::new();
    for (z, n) in [(PH + 11.0, 5), (PH + 18.0, 6)] {
        m.push(shelf(z, SW - 2.0, 3.2));
        for i in 0..n {
            let x = (i as f64 - (n as f64 - 1.0) / 2.0) * 15.0 / n as f64;
            m.push(bottle(cfg, x, y - 1.5, z, rng.uniform(1.15, 1.35), rng.uniform(4.2, 5.4), modulo((i + n) as f64, 3.0)));
        }
    }
    m.extend([
        soul_flask(cfg, -5.0, 3.15, CT),
        soul_flask(cfg, 0.6, 3.15, CT),
        bottle(cfg, 5.2, 1.7, CT, 1.35, 5.0, 1.0),
        bottle(cfg, 4.0, 3.7, CT, 1.2, 4.2, 2.0),
        horned_skull(cfg, 6.4, 3.6, CT - 0.1, 1.25, 0.0, false),
    ]);
    union(&m)
}

/// Sword lying along x on z = 0: broad blade with a ridge (k = 1: hooked), guard with horns, wrapped grip.
fn blade(cfg: &Cfg, l: f64, k: f64) -> Manifold {
    let t = 1.0;
    let b: Manifold;
    if k == 0.0 {
        b = hull_points(
            &[
                [0.0, -0.95, 0.0],
                [0.0, 0.95, 0.0],
                [0.0, 0.0, t],
                [l - 1.8, -0.8, 0.0],
                [l - 1.8, 0.8, 0.0],
                [l - 1.8, 0.0, t],
                [l, 0.0, 0.0],
                [l, 0.0, 0.6],
                [0.0, -0.95, 0.55],
                [0.0, 0.95, 0.55],
                [l - 1.8, -0.8, 0.55],
                [l - 1.8, 0.8, 0.55],
            ]
            .into_iter()
            .map(|[a, q, z]| v(a, q, z))
            .collect::<Vec<_>>(),
        );
    } else {
        let p = vec![[0.0, 0.0, 0.8], [l * 0.35, 0.5, 0.95], [l * 0.7, 0.2, 1.2], [l, -1.6, 0.45]];
        b = union(
            &p.windows(2)
                .map(|w| (w[0], w[1]))
                .map(|(a, c)| {
                    hull_points(&{
                        let mut list = Vec::new();
                        for [x, yy, w] in [a, c] {
                            for s in [-1.0, 1.0] {
                                for z in [0.0, 0.8] {
                                    list.push(v(x + 0.0, yy + s * w, z));
                                }
                            }
                        }
                        list
                    })
                })
                .collect::<Vec<_>>(),
        );
    }
    let g = horn(cfg, &[v(0.2, -2.0, 0.65), v(-0.3, -1.0, 0.65), v(-0.3, 1.0, 0.65), v(0.2, 2.0, 0.65)], 0.62, 0.62, 0, 10, 1.0);
    union(&[b, g, rod(v(-0.3, 0.0, 0.6), v(-3.4, 0.0, 0.6), 0.6, 12), ball(cfg, -3.6, 0.0, 0.65, 0.85, [1.0, 1.0, 1.0], 12)])
}

fn goods_weapons(cfg: &Cfg) -> Manifold {
    let y = SD - WT;
    let mut m = vec![rack(cfg, 3.6, y - 0.2, PH, 9.6, cfg.choose(4, 3), 21.5)];
    // round shields: the points of the horned ones are too thin
    if cfg.fdm {
        for (z, k) in [(PH + 18.4, 2), (PH + 11.6, 3)] {
            m.push(union(&[
                cyl_y(-5.2, z, 3.0, y - 1.2, y + 0.3, 8),
                mark(cfg, k, 2.2, y - 2.0, y - 1.0, false, None).translate(-5.2, 0.0, z),
            ]));
        }
    } else {
        m.extend([shield(cfg, -5.2, y - 0.2, PH + 18.0, 2, 3.1), shield(cfg, -5.2, y - 0.2, PH + 11.2, 1, 2.7)]);
    }
    m.extend([
        blade(cfg, 8.6, 0.0).rotate(0.0, 0.0, 8.0).translate(-3.4, 2.2, CT - 0.1),
        blade(cfg, 8.0, 1.0).rotate(0.0, 0.0, 176.0).translate(3.6, 3.7, CT - 0.1),
    ]);
    // horned helm on the counter
    let h = [
        vec![ball(cfg, 0.0, 0.0, 1.5, 1.7, [1.0, 1.05, 1.15], 20), cyl(0.0, 0.0, 0.0, 1.75, 1.6, 20)],
        [-1.0, 1.0]
            .into_iter()
            .map(|s| horn(cfg, &[v(s * 1.3, 0.0, 2.2), v(s * 2.5, 0.0, 2.7), v(s * 2.7, 0.0, 4.4)], 0.6, tip(cfg), 0, 10, 1.0))
            .collect::<Vec<_>>(),
    ]
    .concat();
    m.push(diff(&union(&h), &[bx(-1.1, 1.1, -3.0, -1.2, 1.1, 1.7), bx(-0.35, 0.35, -3.0, -1.2, -1.0, 1.7)]).translate(
        6.2,
        2.4,
        CT - 0.1,
    ));
    // glaive blades at full thickness, backed by the wall
    if cfg.fdm {
        m.push(rack(cfg, 3.6, y + 0.35, PH, 9.6, 3, 21.5));
    }
    union(&m)
}

fn goods_maps(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let y = SD - WT;
    let mut m: Vec<Manifold> = Vec::new();
    // pigeonholes full of scrolls, left; a hung map, right
    let cs = &bx(-9.1, 0.0, y - 3.0, y + 0.3, PH + 10.2, PH + 23.0)
        + &hull_points(&{
            let mut list = Vec::new();
            for x in [-9.1, 0.0] {
                for [a, b] in [[y + 0.3, PH + 10.3], [y - 3.0, PH + 10.3], [y + 0.3, PH + 7.0]] {
                    list.push(v(x, a, b));
                }
            }
            list
        });
    let (mut holes, mut rolls) = (Vec::new(), Vec::new());
    for i in 0..2 {
        for j in 0..3 {
            let (x, z) = (-6.9 + 4.3 * i as f64, PH + 12.6 + 4.0 * j as f64);
            holes.push(hull_points(&{
                let mut list = Vec::new();
                for b in [y - 4.0, y - 0.7] {
                    for [a, c] in [[-1.4, 0.0], [0.0, 1.4], [1.4, 0.0], [0.0, -1.4]] {
                        list.push(v(x + a, b, z + c));
                    }
                }
                list
            }));
            let l = rng.uniform(0.3, 1.0);
            rolls.push(diff(
                &cyl_y(x, z - 0.15, 1.05, y - 3.2 - l, y, 16),
                &(if cfg.fdm { Vec::new() } else { vec![cyl_y(x, z - 0.15, 0.4, y - 5.0, y - 2.9 - l, 10)] }),
            ));
        }
    }
    m.push(diff(&cs, &holes));
    m.extend(rolls);
    m.extend([
        bx(0.7, 8.3, y - 0.9, y + 0.3, PH + 11.6, PH + 21.8),
        cyl_x(y - 0.6, PH + 22.0, 0.95, 0.3, 8.7, 16),
        cyl_x(y - 0.6, PH + 11.4, 0.95, 0.3, 8.7, 16),
    ]);
    m.push(mark(cfg, 1, cfg.pick(2.2, 2.6), y - 1.5, y - 0.7, !cfg.fdm, None).translate(4.5, 0.0, PH + 17.6));
    m.push(chain(
        &(0..5).map(|i| v(1.7 + 1.4 * i as f64, y - 0.95, PH + 13.7 + (if i % 2 != 0 { 0.7 } else { 0.0 }))).collect::<Vec<_>>(),
        &[0.5],
        10,
    ));
    // open map on the counter with curled ends, weighted by a skull, and a compass
    let w = 4.6;
    let mut mp = [
        vec![bx(-w, w, -1.8, 1.8, -0.2, 0.55)],
        [-1.0, 1.0].into_iter().map(|s| rod(v(s * w, -1.8, 0.65), v(s * w, 1.8, 0.65), 0.75, 14)).collect::<Vec<_>>(),
    ]
    .concat();
    mp.extend([
        chain(
            &(0..6).map(|i| v(-3.2 + 1.1 * i as f64, 0.9 * (1.7 * i as f64).sin(), 0.5)).collect::<Vec<_>>(),
            &[cfg.pick(0.35, 0.5)],
            8,
        ),
        ball(cfg, 2.9, 0.9, 0.55, 0.65, [1.0, 1.0, 1.0], 10),
        ball(cfg, -2.9, -1.1, 0.55, 0.65, [1.0, 1.0, 1.0], 10),
    ]);
    m.push(union(&mp).rotate(0.0, 0.0, -6.0).translate(-2.4, 2.4, CT));
    m.extend([
        horned_skull(cfg, 4.6, 2.9, CT - 0.1, cfg.pick(1.35, 1.7), 0.0, !cfg.fdm),
        lathe(cfg, &[[0.0, -0.2], [1.2, -0.2], [1.2, 0.9], [0.0, 0.9]], 7.0, 1.5, CT, 20),
        rod(v(7.0, 1.5, CT + 0.7), v(7.5, 1.1, CT + 2.6), cfg.pick(0.45, 0.65), 10),
    ]);
    union(&m)
}

/// Round cage on a stepped foot with clawed legs: bars drawn into a horned crown, two imps inside, one free on top.
fn imp_cage(cfg: &Cfg, x: f64, y: f64, r: f64, h: f64) -> Manifold {
    let b = cfg.pick(0.55, 0.66);
    let z = PH + 3.0;
    let mut m = vec![lathe(
        cfg,
        &[
            [0.0, -0.5],
            [r + 0.5, -0.5],
            [r + 0.5, 0.8],
            [r - 0.4, 1.4],
            [r - 0.4, 1.9],
            [r + 0.4, 2.6],
            [r + 0.4, 3.0],
            [0.0, 3.0],
        ],
        0.0,
        0.0,
        PH,
        40,
    )];
    let n = 11;
    for k in 0..n {
        let a = 2.0 * PI * (k as f64 + 0.5) / n as f64;
        let (c, s) = (a.sin(), -a.cos());
        m.push(chain(
            &[
                v(r * c, r * s, z - 0.4),
                v(r * c, r * s, z + h * 0.62),
                v(r * 0.86 * c, r * 0.86 * s, z + h * 0.78),
                v(r * 0.5 * c, r * 0.5 * s, z + h * 0.93),
                v(0.9 * c, 0.9 * s, z + h),
            ],
            &[b],
            12,
        ));
    }
    for q in [0.34, 0.62] {
        m.push(&cyl(0.0, 0.0, z + h * q - 0.55, r + 0.5, 1.1, 40) - &cyl(0.0, 0.0, z + h * q - 1.0, r - 0.55, 3.0, 40));
    }
    m.extend([
        lathe(cfg, &[[0.0, -1.2], [1.3, -1.2], [2.2, 0.0], [2.2, 0.9], [0.0, 0.9]], 0.0, 0.0, z + h, 24),
        imp(cfg, 0.0, 0.3, z + h + 0.9, 12.0, 1.0, 1.0),
    ]);
    for k in 0..4 {
        m.push(turn(
            &horn(
                cfg,
                &[v(0.0, -r + 0.3, PH + 1.6), v(0.0, -r - 1.0, PH + 1.8), v(0.0, -r - 1.7, PH + 0.9), v(0.0, -r - 1.8, PH - 0.3)],
                1.0,
                0.7,
                0,
                12,
                1.0,
            ),
            0.0,
            0.0,
            90.0 * k as f64 + 45.0,
        ));
    }
    m.extend([imp(cfg, -1.7, -0.9, z, -18.0, 0.0, 1.0), imp(cfg, 2.0, 0.8, z, 75.0, 0.0, 1.0)]);
    // padlock on the lower band
    let zl = z + h * 0.34;
    m.push(bx(-1.2, 1.2, -r - 0.95, -r - 0.2, zl - 1.8, zl + 0.5));
    union(&m).translate(x, y, 0.0)
}

/// Horned skull that serves as a lantern, its crown at z: iron cap, fire in the crown.
fn lantern(cfg: &Cfg, z: f64) -> Manifold {
    let s = 2.35;
    let c = cfg.pick(0.7, 0.8);
    let mut m = vec![horned_skull(cfg, 0.0, 0.0, z - 2.25 * s, s, 0.0, true)];
    m.push(lathe(cfg, &[[0.0, -1.0], [1.7, -1.0], [1.7, -0.2], [c, 0.8], [0.0, 0.8]], 0.0, 0.0, z, 20));
    union(&m)
}

/// Arch of two long horns that cross at the apex, in the XZ plane at y = 0; clear width 2 * half - 3.1. A skull lantern hangs in the
/// apex, its chin 31 mm above the ground; two more sit on the haunches with flames in them.
fn skull_arch(cfg: &Cfg, rng: &mut Rng, half: f64, zs: f64) -> Manifold {
    let w = 2.0 * half;
    let mut m: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let mut p = vec![v(s * half, 0.0, PH - 0.5), v(s * (half + 0.25), 0.0, PH + 6.0), v(s * half, 0.0, zs)];
        for t in [15.0, 30.0, 45.0, 58.0, 67.0] {
            p.push(v(s * (-half + w * f64::to_radians(t).cos()), 0.0, zs + w * f64::to_radians(t).sin()));
        }
        m.push(horn(cfg, &p, 1.4, 0.75, 7, 16, 1.0));
        m.push(lathe(cfg, &[[0.0, -0.5], [1.55, -0.5], [1.55, 1.6], [1.2, 2.2], [0.0, 2.2]], s * half, 0.0, PH, 20));
        let (x, z) = (-half + w * 24.0_f64.to_radians().cos(), zs + w * 24.0_f64.to_radians().sin());
        m.extend([
            hull_points(&{
                let mut list = Vec::new();
                for b in [-1.1, 1.1] {
                    for [a, c] in [[-0.6, -2.2], [-0.8, 1.6], [1.9, 1.6], [1.9, 0.8]] {
                        list.push(v(s * (x + a), b, z + c));
                    }
                }
                list
            }),
            horned_skull(cfg, s * (x + 0.8), 0.0, z + 1.4, 1.6, 0.0, false),
            flame(cfg, s * (x + 0.8), 0.2, z + 4.4, 4.2, cfg.pick(1.05, 1.5), rng, 4),
        ]);
    }
    let top = zs + w * 60.0_f64.to_radians().sin();
    m.extend([
        ball(cfg, 0.0, 0.0, top + 0.3, 1.6, [1.0, 1.0, 1.0], 18),
        rod(v(0.0, 0.0, top), v(0.0, 0.0, top - 3.4), cfg.pick(0.6, 0.75), 14),
        lantern(cfg, top - 3.2),
    ]);
    union(&m)
}

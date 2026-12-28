//! Cave Lizard Stable (#117), 3x2. Pieces: base, roof (a flat-bottomed slab that drops over pins on the walls).
use crate::geom::{linspace, v, M3, V3};
use crate::kits::cavern::{cable, cask, heap, lump, niche, skull};
use crate::kits::underdark::{
    ball, basket, cave_plate, crescent, crystals, filled, fungi, glow_lamp, lathe, polar, puffball, rock, spider, spire,
    toadstool, turn, up, urn, Area, PH,
};
use crate::kits::village::{arange, bx, cyl, cyl_x, cyl_y, diff, hull_points, union};
use crate::kits::village_walls::pointed_shape;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Cuboid, Displace, Ellipsoid};
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 117;
    let mut rng = Rng::new(seed as u64);
    let n = Noise3::new(3.2, seed as u64);
    let disp = move |V3([gx, gy, gz]): V3| 0.9 * n.at(v(gx, gy, gz * 0.7));
    let (x0, yf, _yb, zt) = (34.4, -2.0, 24.4, 36.0);
    let mut ops =
        vec![add(Displace(Cuboid(v(0.0, 21.0, zt / 2.0), v(35.0, 3.0, zt / 2.0 + 1.0), 0.6, M3::ID), disp.clone(), 1.0), 1.0)];
    ops.extend([-1.0, 1.0].into_iter().map(|s| {
        add(Displace(Cuboid(v(s * 34.2, 11.0, zt / 2.0), v(1.2, 12.6, zt / 2.0 + 1.0), 0.4, M3::ID), disp.clone(), 0.9), 1.4)
    }));
    ops.extend(
        [
            (-36.0, 22.6, 24.0, 2.8),
            (36.0, 21.8, 20.0, 2.6),
            (-14.0, 23.6, 17.0, 2.4),
            (14.6, 23.8, 22.0, 2.6),
            (35.8, -22.4, 12.0, 2.2),
            (-35.6, -22.8, 14.0, 2.4),
            (-30.6, -23.4, 7.0, 1.6),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (x, y, h, r))| {
            add(spire(x, y, &[[0.0, r * 1.4], [h * 0.3, r], [h, 0.7]], seed + i as i64, 6.0, 0.6, [0.0, 0.0]), 1.2)
        }),
    );
    let plate =
        cave_plate(cfg, 3.0, 2.0, seed, &[Area::Rect([-32.0, 32.0, 0.0, 18.0])], &[[14.0, -19.6, 5.6, 3.0]], &[], ops, 0.7, 0.2);
    let lim = bx(-37.9, 37.9, -25.2, 25.2, 0.0, 200.0);
    let mut m = vec![&plate ^ &(&lim ^ &bx(-60.0, 60.0, -60.0, 60.0, 0.0, zt))];
    let t = cfg.pick(2.4, 2.4);
    let bays = v(-22.6, 0.0, 22.6);
    // stall dividers with a scooped front
    for x in [-11.3, 11.3] {
        m.push(hull_points(
            &[-1.0, 1.0]
                .into_iter()
                .flat_map(|s| {
                    [[yf, PH - 0.5], [19.0, PH - 0.5], [yf, 20.0], [10.0, zt], [19.0, zt]]
                        .into_iter()
                        .map(move |[y, z]| v(x + s * t / 2.0, y, z))
                })
                .collect::<Vec<_>>(),
        ));
    }
    m.push(diff(
        &bx(-x0 - 1.0, x0 + 1.0, yf - 1.3, yf + 1.3, PH - 0.5, zt),
        &bays.0.into_iter().map(|x| pointed_shape(cfg, x, PH, 17.4, 31.0, -30.0, 30.0, 0.0, None)).collect::<Vec<_>>(),
    ));
    m.extend(bays.0.into_iter().map(|x| {
        diff(
            &pointed_shape(cfg, x, PH, 17.4, 31.0, yf - 2.0, yf, 1.6, None),
            &[pointed_shape(cfg, x, PH - 1.0, 17.4, 32.0, -30.0, 30.0, 0.0, None), bx(-60.0, 60.0, -60.0, 60.0, -5.0, PH - 0.4)],
        )
    }));
    // carved piers with stalagmite caps
    for x in [-33.9, -11.3, 11.3, 33.9].into_iter() {
        m.push(lathe(
            cfg,
            &[
                [0.0, -0.4],
                [2.7, -0.4],
                [2.4, 2.0],
                [1.8, 3.4],
                [1.7, 24.0],
                [2.5, 28.0],
                [2.7, zt - PH - 1.2],
                [2.7, zt - PH],
                [0.0, zt - PH],
            ],
            x,
            yf - 0.8,
            PH,
            10,
        ));
        m.push(cyl(x, yf - 0.8, PH + 15.0, 2.2, 1.4, 10));
    }
    // climbing holds: chamfered ledges and knobs up the back wall of every stall
    for b in bays.0 {
        for k in 0..11 {
            let (u, z) = (b + rng.uniform(-7.2, 7.2), 5.5 + k as f64 * 2.6 + rng.uniform(-0.4, 0.4));
            let (w, d) = (rng.uniform(1.6, 2.6), rng.uniform(1.8, 2.8));
            m.push(hull_points(
                &[
                    [-1.0, 1.0]
                        .into_iter()
                        .flat_map(|s| [z - d * 1.15 - 0.8, z + 0.3].into_iter().map(move |zz| v(u + s * w, 18.8, zz)))
                        .collect::<Vec<_>>(),
                    [-1.0, 1.0]
                        .into_iter()
                        .flat_map(|s| [z - 0.9, z].into_iter().map(move |zz| v(u + s * w * 0.7, 18.2 - d, zz)))
                        .collect::<Vec<_>>(),
                ]
                .concat(),
            ));
        }
    }
    // half gates: left bay closed by a stone hurdle, right bay's hurdle stands open against the divider
    let hurdle = |w: f64| {
        let h = 11.0;
        let g = [
            [0.0, 4.6, 9.2].into_iter().map(|z| bx(-w / 2.0, w / 2.0, -0.7, 0.7, z, z + 1.6)).collect::<Vec<_>>(),
            linspace(-w / 2.0 + 0.8, w / 2.0 - 0.8, 5).map(|q| bx(q - 0.8, q + 0.8, -0.8, 0.8, 0.0, h + 0.4)).collect::<Vec<_>>(),
        ]
        .concat();
        return union(
            &[
                g,
                [-w / 2.0 + 0.8, w / 2.0 - 0.8]
                    .into_iter()
                    .map(|q| ball(cfg, q, -0.8, 10.0, 0.75, [1.0, 1.0, 1.0], 12))
                    .collect::<Vec<_>>(),
            ]
            .concat(),
        );
    };
    m.push(hurdle(17.6).translate(-22.6, yf, PH - 0.1));
    m.push(hurdle(14.0).rotate(0.0, 0.0, -96.0).translate(31.8, -10.2, PH - 0.1));
    // beasts, bedding, water
    m.push(lizard(cfg, 1.0, 30.0, 0.86).rotate(90.0, 0.0, 0.0).rotate(0.0, 0.0, 0.0).translate(0.4, 18.2, 20.0));
    m.push(lizard(cfg, 2.0, 30.0, 0.92).rotate(0.0, 0.0, 160.0).translate(22.4, 7.6, PH - 0.2));
    m.push(lizard(cfg, 3.0, 30.0, 0.8).rotate(90.0, 0.0, 0.0).rotate(0.0, 0.0, 90.0).translate(35.0, 10.0, 21.0));
    m.extend(
        [-22.6, -22.6, -22.6, 0.0, 0.0, 22.6]
            .into_iter()
            .map(|b| lump(b + rng.uniform(-6.0, 6.0), rng.uniform(2.0, 15.0), PH - 0.2, rng.uniform(0.8, 1.5), &mut rng, 0.6)),
    );
    m.push(urn(cfg, -15.0, 14.8, PH - 0.1, 1.9, 4.6));
    // yard: trough, nest, saddle rack, tack wall, casks and lamp
    let tr = diff(
        &hull_points(
            &[-1.0, 1.0]
                .into_iter()
                .flat_map(|sx| {
                    [-1.0, 1.0].into_iter().flat_map(move |sy| {
                        [0.0, 5.4]
                            .into_iter()
                            .map(move |z| v(sx * (if z != 0.0 { 7.0 } else { 6.2 }), sy * (if z != 0.0 { 2.9 } else { 2.3 }), z))
                    })
                })
                .collect::<Vec<_>>(),
        ),
        &[hull_points(
            &[-1.0, 1.0]
                .into_iter()
                .flat_map(|sx| {
                    [-1.0, 1.0].into_iter().flat_map(move |sy| {
                        [2.6, 5.5]
                            .into_iter()
                            .map(move |z| v(sx * (if z > 3.0 { 5.9 } else { 5.2 }), sy * (if z > 3.0 { 1.8 } else { 1.4 }), z))
                    })
                })
                .collect::<Vec<_>>(),
        )],
    );
    let tr = union(
        &[
            vec![tr.clone()],
            [-3.4, 0.0, 3.4].into_iter().map(|q| heap(cfg, q, 0.0, 3.0, 1.7, &mut rng, 5, 1.0)).collect::<Vec<_>>(),
            [-5.0, 5.0]
                .into_iter()
                .map(|q| &cyl_y(q, 2.8, 1.0, -3.2, 3.2, 14) ^ &bx(-9.0, 9.0, -3.2, 3.2, 0.0, 6.0))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    m.push(tr.rotate(0.0, 0.0, 8.0).translate(-5.4, -12.2, PH - 0.2));
    m.push(nest(cfg, 9.4, -10.6, PH - 0.1, &mut rng, 5.4));
    let (rx, ry, rz) = (-24.6, -13.6, 14.0);
    m.push(cyl_x(ry, rz, 1.0, rx - 9.4, rx + 9.4, 18));
    for s in [-1.0, 1.0] {
        m.push(
            &hull_points(
                &[-0.9, 0.9]
                    .into_iter()
                    .flat_map(|a| {
                        [[-4.6, PH - 0.3], [-2.8, PH - 0.3], [-1.0, rz + 1.2], [1.0, rz + 1.2], [4.6, PH - 0.3], [2.8, PH - 0.3]]
                            .into_iter()
                            .map(move |[b, z]| v(rx + s * 8.2 + a, ry + b, z))
                    })
                    .collect::<Vec<_>>(),
            ) - &pointed_shape(cfg, ry, PH - 1.0, 4.4, 8.6, -60.0, 60.0, 0.0, None).rotate(0.0, 0.0, 90.0),
        );
        m.push(ball(cfg, rx + s * 9.4, ry, rz, 1.4, [1.0, 1.0, 1.0], 16));
    }
    m.extend([saddle(cfg, rx - 4.2, ry, rz + 1.0, 0.0), saddle(cfg, rx + 3.8, ry, rz + 1.0, 0.0)]);
    // bridles on the pier pegs
    let rr = cfg.pick(0.5, 0.65);
    for x in [-11.3, 11.3] {
        m.extend([
            cyl_y(x, PH + 20.4, 0.75, yf - 4.6, yf - 1.0, 12),
            ball(cfg, x, yf - 4.6, PH + 20.4, 1.0, [1.0, 1.0, 1.0], 14),
        ]);
        m.extend([-1.0, 1.0].into_iter().map(|s| {
            cable(
                cfg,
                &[
                    v(x, yf - 3.3, PH + 20.0),
                    v(x + s * 1.9, yf - 3.0, PH + 15.6),
                    v(x + s * 1.3, yf - 2.9, PH + 10.8),
                    v(x, yf - 2.8, PH + 9.6),
                ],
                rr,
                12,
            )
        }));
        m.extend([cable(cfg, &[v(x - 1.8, yf - 3.0, PH + 14.6), v(x + 1.8, yf - 3.0, PH + 14.6)], rr, 12)]);
    }
    m.extend([
        cask(cfg, 26.0, -17.6, PH - 0.2, 2.6, 7.0, 0.0, false, false),
        basket(cfg, 31.2, -13.6 - 5.4, PH - 0.2, 2.4, 3.8, None),
        glow_lamp(cfg, 18.6, -14.6, PH - 0.2, 12.0),
        fungi(cfg, -14.6, -21.6, PH, &mut rng, 5, 0.75, 3.2),
        crystals(cfg, 33.4, -5.6, PH - 0.2, 5, 8.0, &mut rng, 1.1, 2.4, 26.0),
        toadstool(cfg, 3.8, -21.0, PH - 0.2, 3.6, 2.2, None, None, 32),
        skull(cfg, 20.6, -20.8, PH - 0.2, 1.6, 20.0),
    ]);
    // back and west faces
    let mut fr = Vec::new();
    let mut cu = Vec::new();
    let mut inn = Vec::new();
    for (u, mot) in [(-25.0, "spider"), (0.0, "web"), (25.0, "crescent")] {
        let (f, c, i) = niche(cfg, -u, 8.0, 7.0, 20.0, -24.0, 1.9, mot, &mut rng);
        fr.push(turn(&f, 0.0, 0.0, 180.0));
        cu.push(turn(&c, 0.0, 0.0, 180.0));
        inn.extend(i.iter().map(|q| turn(q, 0.0, 0.0, 180.0)));
    }
    let (f, c, i) = niche(cfg, -9.0, 8.0, 7.0, 20.0, -35.6, 1.0, "crescent", &mut rng);
    fr.push(turn(&f, 0.0, 0.0, -90.0));
    cu.push(turn(&c, 0.0, 0.0, -90.0));
    inn.extend(i.iter().map(|q| turn(q, 0.0, 0.0, -90.0)));
    let pins = [
        [-22.6, 22.6].into_iter().flat_map(|x| [21.0].into_iter().map(move |y| [x, y])).collect::<Vec<_>>(),
        vec![[-11.3, 13.0], [11.3, 13.0]],
    ]
    .concat();
    let hp = 2.6;
    m.extend(pins.iter().copied().map(|[x, y]| {
        &bx(x - 1.0, x + 1.0, y - 2.0, y + 2.0, zt - 2.0, zt + hp - 0.6)
            + &hull_points(
                &[-1.0, 1.0]
                    .into_iter()
                    .flat_map(|s| {
                        [-1.0, 1.0].into_iter().flat_map(move |q| {
                            [v(1.0, 2.0, zt + hp - 0.61), v(0.6, 1.6, zt + hp)]
                                .into_iter()
                                .map(move |V3([a, b, z])| v(x + s * a, y + q * b, z))
                        })
                    })
                    .collect::<Vec<_>>(),
            )
    }));
    let base = &union(&[vec![diff(&union(&[m, fr].concat()), &cu)], inn].concat()) ^ &lim;
    // roof: three riveted stone slabs, joined by iron cover straps
    let c = cfg.pick(0.3, 0.4);
    let (ya, yb_) = (-6.2, 25.0);
    let mut rf = vec![bx(-37.0, 37.0, ya, yb_, zt, zt + 3.0)];
    for (b, h) in bays.0.into_iter().zip([6.4, 7.6, 6.8].into_iter()) {
        rf.push(hull_points(
            &[-1.0, 1.0]
                .into_iter()
                .flat_map(|s| {
                    [[11.2, ya, yb_, zt + 2.9], [10.8, ya + 0.6, yb_ - 0.6, zt + 4.2], [8.6, ya + 5.0, yb_ - 5.0, zt + h]]
                        .into_iter()
                        .flat_map(move |[w, y0, y1, z]| [y0, y1].into_iter().map(move |y| v(b + s * w, y, z)))
                })
                .collect::<Vec<_>>(),
        ));
        let z = zt + h;
        if b == 0.0 {
            rf.push(spider(cfg, 6.4, -0.8, 0.7).rotate(-90.0, 0.0, 0.0).rotate(0.0, 0.0, 180.0).translate(b, 9.4, z));
        } else {
            rf.push(diff(&cyl(b, 9.4, z - 0.4, 6.0, 1.2, 48), &[cyl(b, 9.4, z + 0.2, 5.0, 2.0, 48)]));
            rf.push(crescent(cfg, 3.8, -0.9, 0.6, 90.0).rotate(-90.0, 0.0, 0.0).rotate(0.0, 0.0, 180.0).translate(b, 9.4, z));
        }
        // rivets on the slab borders
        for s in [-1.0, 1.0] {
            rf.extend(
                linspace(ya + 7.0, yb_ - 7.0, 4)
                    .map(|y| ball(cfg, b + s * 9.4, y, zt + 4.2 + (h - 4.2) * 0.64, 0.95, [1.0, 1.0, 1.0], 14)),
            );
        }
    }
    for x in [-37.0 + 1.4, -11.3, 11.3, 37.0 - 1.4] {
        rf.push(hull_points(
            &[-1.0, 1.0]
                .into_iter()
                .flat_map(|s| {
                    [[1.6, ya - 0.5, yb_, zt], [1.6, ya - 0.5, yb_, zt + 5.0], [1.1, ya + 0.1, yb_ - 0.6, zt + 5.7]]
                        .into_iter()
                        .flat_map(move |[w, y0, y1, z]| [y0, y1].into_iter().map(move |y| v(x + s * w, y, z)))
                })
                .collect::<Vec<_>>(),
        ));
        rf.extend(linspace(ya + 2.0, yb_ - 2.4, 6).map(|y| ball(cfg, x, y, zt + 5.6, 0.95, [1.0, 1.0, 0.8], 14)));
        rf.extend(
            (if x < -30.0 {
                vec![-1.0]
            } else {
                if x > 30.0 {
                    vec![1.0]
                } else {
                    Vec::new()
                }
            })
            .into_iter()
            .flat_map(|q| {
                linspace(ya + 2.0, yb_ - 2.4, 8).map(move |y| ball(cfg, x + q * 1.6, y, zt + 1.9, 0.85, [0.7, 1.0, 1.0], 14))
            }),
        );
        rf.extend([1.4, 3.6].into_iter().map(|q| ball(cfg, x, yb_ - 0.1, zt + q, 0.75, [1.0, 1.0, 1.0], 12)));
    }
    rf.extend([bx(-37.0, 37.0, ya - 0.4, ya + 0.1, zt + 0.0, zt + 2.2)]);
    rf.extend(arange(-33.0, 34.0, 4.4).into_iter().map(|x| ball(cfg, x, ya - 0.3, zt + 1.3, 0.75, [1.0, 1.0, 1.0], 12)));
    rf.extend(arange(-33.0, 34.0, 4.4).into_iter().map(|x| ball(cfg, x, yb_, zt + 1.6, 0.75, [1.0, 1.0, 1.0], 12)));
    rf.extend(
        [
            (-34.0, 21.4, 13.0, 2.2),
            (-30.8, 23.0, 9.0, 1.6),
            (33.6, 21.6, 15.0, 2.4),
            (30.0, 22.8, 9.0, 1.6),
            (34.4, -3.0, 9.0, 1.7),
        ]
        .into_iter()
        .map(|(x, y, h, r)| {
            rock(
                cfg,
                &[add(
                    spire(x, y, &[[zt + 2.5, r * 1.3], [zt + 5.0, r], [zt + h, 0.6]], seed + x as i64 + 50, 5.0, 0.4, [0.0, 0.0]),
                    0.0,
                )],
                0.25,
            )
        }),
    );
    rf.extend([
        crystals(cfg, -16.6, 20.6, zt + 4.0, 5, 9.0, &mut rng, 1.2, 2.4, 26.0),
        fungi(cfg, 14.8, 20.2, zt + 4.4, &mut rng, 4, 0.75, 3.2),
        puffball(cfg, -34.6, 3.0, zt + 3.0, 1.6),
    ]);
    let roof = &diff(
        &union(&rf),
        &pins
            .iter()
            .copied()
            .map(|[x, y]| bx(x - 1.0 - c, x + 1.0 + c, y - 2.0 - c, y + 2.0 + c, zt - 1.0, zt + hp + 0.4))
            .collect::<Vec<_>>(),
    ) ^ &bx(-37.9, 37.9, -25.2, 25.2, zt, 200.0);
    filled(vec![("base", base), ("roof", roof)])
}

/// Cave gecko lying on the plane z=0, head to local +Y: splayed climbing toes, curling tail, dorsal ridge.
fn lizard(cfg: &Cfg, _seed: f64, _l: f64, s: f64) -> Manifold {
    let mut ops = Vec::new();
    let e = |c: V3, r: V3, k: f64, ops: &mut Vec<_>| {
        ops.push(add(Ellipsoid(V3(c.0.map(|q| q * s)), V3(r.0.map(|q| q * s)), M3::ID), k * s));
    };
    let k = |a: V3, b: V3, ra: f64, rb: f64, kk: f64, ops: &mut Vec<_>| {
        ops.push(add(Cone(V3(a.0.map(|q| q * s)), V3(b.0.map(|q| q * s)), ra * s, rb * s), kk * s));
    };
    e(v(0.0, 0.0, 1.4), v(2.7, 6.2, 2.4), 0.0, &mut ops);
    e(v(0.0, 8.6, 1.6), v(2.3, 3.2, 1.9), 1.6, &mut ops);
    k(v(0.0, 5.0, 1.4), v(0.0, 8.0, 1.5), 1.9, 1.8, 0.8, &mut ops);
    let tail = vec![v(0.0, -5.0, 1.2), v(0.8, -8.6, 1.0), v(2.8, -11.6, 0.9), v(5.6, -13.0, 0.8), v(7.8, -12.0, 0.7)];
    for (i, (a, b)) in tail[..tail.len() - 1].iter().copied().zip(tail[1..].iter().copied()).enumerate() {
        k(a, b, 1.9 - 0.32 * i as f64, 1.58 - 0.32 * i as f64, 0.8, &mut ops);
    }
    for [sx, y0, x1, y1, x2, y2] in [
        [1.0, 3.6, 5.2, 5.6, 6.2, 8.8],
        [-1.0, 3.4, -5.4, 2.6, -7.4, 5.2],
        [1.0, -3.6, 5.6, -3.0, 7.2, -6.2],
        [-1.0, -3.8, -5.2, -5.6, -6.8, -2.6],
    ] {
        k(v(sx * 1.8, y0, 1.2), v(x1, y1, 1.2), 1.15, 0.95, 0.8, &mut ops);
        k(v(x1, y1, 1.2), v(x2, y2, 0.6), 0.95, 0.75, 0.8, &mut ops);
        let a0 = (y2 - y1).atan2(x2 - x1);
        for d in [-0.75, 0.0, 0.75] {
            k(v(x2, y2, 0.5), v(x2 + 1.9 * (a0 + d).cos(), y2 + 1.9 * (a0 + d).sin(), 0.4), 0.6, 0.7, 0.3, &mut ops);
        }
    }
    let m = rock(cfg, &ops, 0.25);
    let mut add_ = [-1.0, 1.0]
        .into_iter()
        .map(|q| ball(cfg, q * 1.7 * s, 9.4 * s, 2.7 * s, 0.75 * s, [1.0, 1.0, 1.0], 14))
        .collect::<Vec<_>>();
    add_.extend([[5.6, 3.1], [3.4, 3.5], [1.2, 3.75], [-1.0, 3.75], [-3.2, 3.4]].into_iter().map(|[y0, h]| {
        hull_points(
            &[-1.0, 1.0]
                .into_iter()
                .flat_map(|q| {
                    [[y0 - 0.9, h - 0.6], [y0 + 0.7, h - 0.6], [y0 - 0.5, h + 0.8], [y0 - 0.1, h + 0.8]]
                        .into_iter()
                        .map(move |[y, z]| v(q * 0.45 * s, y * s, z * s))
                })
                .collect::<Vec<_>>(),
        )
    }));
    union(&[vec![m], add_].concat())
}

/// Riding saddle over a beam that runs along local X at height z: seat, pommel horn, cantle, girth and stirrups.
fn saddle(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64) -> Manifold {
    let mut ops = vec![add(Ellipsoid(v(0.0, 0.0, 0.2), v(3.0, 2.5, 1.5), M3::ID), 0.0)];
    for s in [-1.0, 1.0] {
        ops.extend([
            add(Cone(v(0.0, s * 1.6, 0.4), v(0.0, s * 2.3, -3.6), 1.6, 1.1), 0.8),
            add(Cone(v(-2.4, s * 0.9, 1.0), v(-2.9, 0.0, 2.9), 0.8, 0.8), 0.6),
        ]);
    }
    ops.push(add(Cone(v(2.3, 0.0, 0.9), v(3.0, 0.0, 3.4), 0.9, 0.6), 0.6));
    let mut m = vec![rock(cfg, &ops, 0.25)];
    let r = cfg.pick(0.45, 0.6);
    for s in [-1.0, 1.0] {
        m.extend([
            cable(cfg, &[v(0.3, s * 2.3, -3.0), v(0.3, s * 2.4, -4.6)], r, 12),
            cable(cfg, &[v(0.3, s * 2.4, -4.6), v(-0.9, s * 2.4, -6.4), v(1.5, s * 2.4, -6.4), v(0.3, s * 2.4, -4.6)], r, 12),
        ]);
    }
    turn(&union(&m).translate(0.0, 0.0, z), x, y, ang)
}

/// Egg nest: ring of woven bone and root bundles round a clutch of ridged eggs.
fn nest(cfg: &Cfg, x: f64, y: f64, z: f64, _rng: &mut Rng, r: f64) -> Manifold {
    let mut m = vec![lathe(
        cfg,
        &[[0.0, -0.4], [r + 0.8, -0.4], [r + 1.3, 1.2], [r + 0.4, 2.6], [r - 1.3, 2.7], [r - 2.2, 1.2], [0.0, 0.9]],
        x,
        y,
        z,
        36,
    )];
    let q = cfg.pick(0.6, 0.75);
    for k in 0..13 {
        let a = (360 * k) as f64 / 13.0;
        m.push(cable(
            cfg,
            &[
                up(polar(x, y, r + 1.1, a), z + 0.9),
                up(polar(x, y, r - 0.2, a + 24.0), z + 2.8),
                up(polar(x, y, r - 1.2, a + 46.0), z + 1.8),
            ],
            q,
            12,
        ));
    }
    for V3([a, d, _t]) in [v(0.0, 1.9, 0.0), v(120.0, 1.9, 10.0), v(240.0, 1.9, -10.0), v(0.0, 0.0, 0.0)] {
        let [px, py] = polar(x, y, d, a);
        let _h = if d != 0.0 { 3.0 } else { 4.6 };
        m.push(lathe(
            cfg,
            &[[0.0, 0.0], [1.3, 0.0], [1.75, 1.3], [1.6, 2.8], [0.95, 4.0], [0.35, 4.5], [0.0, 4.5]],
            px,
            py,
            z + (if d != 0.0 { 0.5 } else { 1.6 }),
            24,
        ));
        m.push(cyl(px, py, z + (if d != 0.0 { 0.5 } else { 1.6 }) + 1.2, 1.95, cfg.pick(0.6, 1.0), 24));
    }
    union(&m)
}

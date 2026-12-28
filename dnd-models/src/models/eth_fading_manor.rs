//! Fading Manor (#1499), 3x3. Pieces: manor, upper, roof.
use crate::geom::{V3, linspace, v};
use crate::kits::eth::{Drift, bank, curl, drift, mark, mist_plate, star, upright};
use crate::kits::eth_house::{
    C8, T8, ashlar, buttress, constellation, courses, crystal_row, door_leaf, doorway, fade, fade_gable, gable_hollow,
    gable_roof, globe, lantern, length, oct, pale_hearth, rose, round_table, seat_cut, star_disc, star_finial, steps,
    string_course, walls, window,
};
use crate::kits::eth_house::{Joints, tracery};
use crate::kits::infernal::{inner, outer};
use crate::kits::underdark::Area;
use crate::kits::underdark::{PH, ball, bed, chest, crystal, filled, frustum, inset, lathe, polar, stool, turn, up};
use crate::kits::village::{T, bx, cyl, diff, hull_points, minmax, scale2, union};
use crate::kits::village_walls::{floor_flags, pointed_shape};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// half size of a 2- and a 3-square plate, less a hair
const LIM3: f64 = 38.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1499;
    let mut rng = Rng::new(seed);
    // hall floor, wall head, upper floor, upper wall head
    let (fz, z1, z2, zw) = (6.0, 41.0, 44.0, 79.4);
    let l = LIM3;
    let r = [-34.4, 9.6, -14.6, 33.0];
    let inn = inset(r, T);
    let mx = (r[0] + r[1]) / 2.0;
    let ta = 4.0;
    // corner turrets
    let tur = vec![[r[0] + 0.6, r[2] + 0.6], [r[1] - 0.6, r[2] + 0.6]];
    // ground
    let mut ops = Vec::new();
    for [x, y, q, h] in [
        [-31.0, -29.0, 6.4, 6.0],
        [13.0, -27.0, 6.6, 6.4],
        [-35.6, -4.0, 3.6, 3.4],
        [-35.6, 20.0, 3.6, 3.6],
        [30.0, -16.0, 7.0, 6.8],
        [33.6, 2.0, 4.6, 4.2],
        [24.6, -30.4, 5.6, 4.6],
        [22.0, 5.0, 5.4, 4.2],
        [27.0, 16.0, 6.2, 5.0],
        [34.0, 14.0, 4.0, 3.2],
    ] {
        ops.extend(bank(x, y, q, h, &mut rng, 7));
    }
    let plate = mist_plate(
        cfg,
        3,
        3,
        seed,
        &[Area::Rect([mx - 13.0, mx + 13.0, -39.0, -14.0])],
        &[
            [33.0, -30.6, 5.6, 1.0],
            [17.6, -17.0, 5.2, -1.0],
            [-28.6, -20.4, 4.6, 1.0],
            [34.0, -7.4, 4.2, -1.0],
            [15.6, -35.0, 3.6, 1.0],
        ],
        ops,
        0.34,
    )?;
    let mut terr = vec![
        frustum(&inset(r, -2.6), PH - 0.4, &inset(r, -1.8), PH + 1.6),
        frustum(&inset(r, -1.5), PH + 1.5, &inset(r, -0.8), fz),
    ];
    terr[1] = &terr[1] - &floor_flags(r[1] - r[0], r[3] - r[2], fz, &mut rng, 2.4, 6.0).translate(mx, (r[2] + r[3]) / 2.0, 0.0);
    // main block
    let faces = vec![
        (
            "front",
            vec![
                doorway(cfg, 0.0, fz, 14.0, 31.0, T, false),
                window(cfg, -14.0, fz + 8.0, 6.6, 22.0, T, true, true, true),
                window(cfg, 14.0, fz + 8.0, 6.6, 22.0, T, true, true, true),
            ],
        ),
        (
            "left",
            [-14.4, 2.4, 15.6].into_iter().map(|u| window(cfg, u, fz + 8.0, 7.0, 22.0, T, true, true, true)).collect::<Vec<_>>(),
        ),
        (
            "back",
            [-13.0, 0.0, 13.0].into_iter().map(|u| window(cfg, u, fz + 8.0, 7.0, 22.0, T, true, true, true)).collect::<Vec<_>>(),
        ),
        ("right", vec![doorway(cfg, -14.0, fz, 11.0, 30.4, T, false)]),
    ];
    let (sh, mut dress, cuts) = walls(cfg, r, fz, z1, &faces, &mut rng, &[]);
    dress.push(
        &string_course(r, fz + 1.0, 0.9, 1.4)
            - &union(&[
                bx(mx - 10.6, mx + 10.6, -99.0, r[2] + 1.0, 0.0, fz + 9.0),
                bx(r[1] - 1.0, 99.0, r[2], 5.0, 0.0, fz + 9.0),
            ]),
    );
    dress.extend(
        [("left", -6.0), ("left", 9.0), ("left", 22.0), ("back", -20.0), ("back", -6.5), ("back", 6.5), ("back", 20.0)]
            .into_iter()
            .map(|(f, u)| outer(&buttress(cfg, 31.0, 3.2, 2.5, true).translate(u, 0.0, fz), f, r)),
    );
    dress.extend(
        [(0, "left", -14.4), (1, "left", 2.4), (2, "left", 15.6), (1, "back", -13.0), (0, "back", 0.0), (2, "back", 13.0)]
            .into_iter()
            .map(|(k, f, u)| outer(&mark(cfg, k, 2.6, -0.8, 0.3).translate(u, 0.0, fz + 31.7), f, r)),
    );
    let m = union(&[vec![diff(&union(&[vec![sh], dress].concat()), &cuts)], tracery(&faces, r)].concat());
    let m = union(&[m.clone(), key_ridge(r, z1, 0.0)]);
    // portico: three pointed arches, a balcony on top
    let p = [mx - 13.2, mx + 13.2, -32.6, r[2] + 0.5];
    // the balcony lies level with the upper floor
    let zt = 43.0;
    let p0 = PH + 2.0;
    let por = &(&bx(p[0], p[1], p[2], p[3], p0, zt)
        - &union(&[
            {
                let p = inset(p, 2.6);
                bx(p[0], p[1], p[2], p[3], p0 - 1.0, 36.2)
            },
            frustum(&inset(p, 2.6), 36.19, &inset(p, 8.1), 41.7),
        ]))
        - &bx(p[0] + 2.6, p[1] - 2.6, -20.0, p[3] + 1.0, p0 - 1.0, 36.2);
    let arch = vec![
        pointed_shape(cfg, 0.0, p0 - 1.0, 9.6, 32.2, -9.0, 2.65, 0.0, None),
        pointed_shape(cfg, -8.9, p0 - 1.0, 5.2, 27.5, -9.0, 2.65, 0.0, None),
        pointed_shape(cfg, 8.9, p0 - 1.0, 5.2, 27.5, -9.0, 2.65, 0.0, None),
    ];
    let fr = [v(0.0, 9.6, 31.2), v(-8.9, 5.2, 26.5), v(8.9, 5.2, 26.5)]
        .into_iter()
        .map(|V3([u, w, h])| {
            diff(
                &pointed_shape(cfg, u, p0, w, h, -0.8, 0.4, 1.1, None),
                &[pointed_shape(cfg, u, p0 - 2.0, w, h + 2.0, -3.0, 3.0, 0.0, None)],
            )
        })
        .collect::<Vec<_>>();
    let sd = vec![pointed_shape(cfg, 0.0, p0 - 1.0, 9.4, 31.0, -9.0, 2.65, 0.0, None)];
    let fs = vec![diff(
        &pointed_shape(cfg, 0.0, p0, 9.4, 30.0, -0.8, 0.4, 1.1, None),
        &[pointed_shape(cfg, 0.0, p0 - 2.0, 9.4, 32.0, -3.0, 3.0, 0.0, None)],
    )];
    let blocks = ["front", "left", "right"]
        .into_iter()
        .map(|f| {
            diff(
                &outer(&ashlar(cfg, length(f, p), p0, zt, &mut rng, [3.5, 4.3], [5.0, 9.0], true, [0.12, 0.4]), f, p),
                &(if f == "front" { arch.clone() } else { sd.clone() }).into_iter().map(|c| outer(&c, f, p)).collect::<Vec<_>>(),
            )
        })
        .collect::<Vec<_>>();
    let por = union(
        &[
            vec![diff(
                &por,
                &[arch.iter().map(|c| outer(c, "front", p)).collect::<Vec<_>>(), {
                    let mut list = Vec::new();
                    for c in &sd {
                        for f in ["left", "right"] {
                            list.push(outer(c, f, p));
                        }
                    }
                    list
                }]
                .concat(),
            )],
            blocks,
            fr.iter().map(|q| outer(q, "front", p)).collect::<Vec<_>>(),
            {
                let mut list = Vec::new();
                for q in &fs {
                    for f in ["left", "right"] {
                        list.push(outer(q, f, p));
                    }
                }
                list
            },
        ]
        .concat(),
    );
    let mut bal = vec![
        string_course(p, zt - 1.2, 0.9, 1.4),
        diff(
            &bx(p[0], p[1], p[2], p[3], zt - 0.6, zt + 1.0),
            &[floor_flags(p[1] - p[0], p[3] - p[2], zt + 1.0, &mut rng, 1.6, 5.0).translate(mx, (p[2] + p[3]) / 2.0, 0.0)],
        ),
    ];
    let rail = &bx(p[0], p[1], p[2], p[3], zt + 0.9, zt + 7.0) - &bx(p[0] + 1.6, p[1] - 1.6, p[2] + 1.6, 99.0, zt, 99.0);
    let holes = [
        linspace(-10.4, 10.4, 6)
            .map(|u| outer(&pointed_shape(cfg, u, zt + 1.9, 2.4, 3.9, -2.0, 3.0, 0.0, None), "front", p))
            .collect::<Vec<_>>(),
        ["left", "right"]
            .into_iter()
            .flat_map(|f| {
                [-6.0, -2.0, 2.0, 6.0]
                    .into_iter()
                    .map(move |u| outer(&pointed_shape(cfg, u, zt + 1.9, 2.4, 3.9, -2.0, 3.0, 0.0, None), f, p))
            })
            .collect::<Vec<_>>(),
    ]
    .concat();
    bal.push(diff(&rail, &holes));
    for x in [p[0] + 0.8, p[1] - 0.8] {
        bal.extend([
            bx(x - 1.4, x + 1.4, p[2] - 0.6, p[2] + 2.2, zt, zt + 8.0),
            star_finial(cfg, x, p[2] + 0.8, zt + 7.8, 2.0, 1.0),
        ]);
    }
    bal.push(outer(
        &union(&[
            upright(&star(cfg, 3.0, 8, 0.4), -1.3, 0.4),
            constellation(cfg, &[[-1.0, 0.1], [-0.62, -0.25], [0.62, -0.25], [1.0, 0.1]], &[[0, 1], [2, 3]], 7.6, -0.9, 0.4, 1.1),
        ])
        .translate(0.0, 0.0, zt - 3.6),
        "front",
        p,
    ));
    // clear of the upper storey
    let por = diff(&union(&[vec![por.clone()], bal].concat()), &[bx(-99.0, 99.0, r[2] - 0.35, 99.0, z1, 199.0)]);
    let st = vec![
        bx(p[0] - 0.8, p[1] + 0.8, p[2] - 0.8, r[2], PH - 0.4, p0),
        steps(cfg, mx - 11.0, mx + 11.0, -37.4, p[2] + 0.4, PH, p0, 2),
        steps(cfg, mx - 7.4, mx + 7.4, r[2] - 4.8, r[2] + 0.4, p0, fz, 2),
        star_disc(cfg, mx, -24.4, p0, 5.0, 0.4, true, 0.0),
    ];
    // the lost wing: walls that sink towards the south-east, a floor in pieces
    let w = [r[1] - 0.2, 35.4, -5.6, 33.0];
    let far = [w[1], w[2]];
    let wf = vec![
        (
            "front",
            vec![
                window(cfg, 6.6, fz + 7.0, 6.6, 20.0, T, true, true, true),
                window(cfg, -6.4, fz + 7.0, 6.6, 20.0, T, true, true, true),
            ],
        ),
        (
            "right",
            [
                [-7.0, 6.0].into_iter().map(|u| window(cfg, u, fz + 7.0, 7.0, 20.0, T, true, true, true)).collect::<Vec<_>>(),
                vec![window(cfg, 15.0, fz + 7.0, 5.0, 20.0, T, true, true, true)],
            ]
            .concat(),
        ),
        ("back", [-6.4, 6.4].into_iter().map(|u| window(cfg, u, fz + 7.0, 7.0, 22.0, T, true, true, true)).collect::<Vec<_>>()),
    ];
    let (ws, mut wd, wc) = walls(cfg, w, fz, z1 - 2.0, &wf, &mut rng, &[]);
    wd.extend([string_course(w, fz + 1.0, 0.9, 1.4)]);
    wd.extend(
        [("back", 0.0), ("back", 11.4), ("right", 17.6 - 6.8), ("right", -0.6)]
            .into_iter()
            .map(|(f, u)| outer(&buttress(cfg, 28.0, 3.0, 2.2, true).translate(u, 0.0, fz), f, w)),
    );
    let wing = union(&[vec![diff(&union(&[vec![ws], wd].concat()), &wc)], tracery(&wf, w)].concat());
    // open towards the house and its side door
    let wing = diff(
        &wing,
        &[
            bx(-99.0, r[1] - 0.6, -99.0, 99.0, 0.0, 99.0),
            bx(-99.0, w[0] + T + 0.02, w[2] + T, w[3] - T - 0.7, 0.0, 99.0),
            bx(-99.0, w[0] + 7.0, -99.0, 3.0, fz - 0.02, 99.0),
        ],
    );
    let wing = union(&[
        wing.clone(),
        &frustum(&inset(w, -1.2), PH - 0.4, &inset(w, -0.6), fz)
            - &floor_flags(w[1] - w[0], w[3] - w[2], fz, &mut rng, 2.4, 6.0).translate(
                (w[0] + w[1]) / 2.0,
                (w[2] + w[3]) / 2.0,
                0.0,
            ),
    ]);
    let wing = fade(
        &wing,
        far,
        [PH - 0.5, z1 - 2.0],
        &|z: f64| 17.0 + 1.12 * (z - fz).max(0.0),
        &mut rng,
        [4.6, 4.6, 3.8],
        0.0,
        3.6,
        [-1.0, 1.0],
        T + 0.7,
    );
    // the stair along the main wall, its last treads adrift
    let (sx0, sx1, n) = (r[1] + 0.3, r[1] + 7.6, 13);
    let ys = |k: f64| 3.6 + 1.92 * k;
    let zs = |k: f64| fz + 2.05 * (k + 1.0);
    let stair = (0..n)
        .map(|k| {
            hull_points(&{
                let mut list = Vec::new();
                for x in [sx0, sx1] {
                    for [y, z] in [
                        [ys(k as f64), zs(k as f64)],
                        [ys(k as f64), zs(k as f64) - 1.2],
                        [ys(k as f64 + 1.0) + 0.3, zs(k as f64)],
                        [ys(k as f64 + 1.0) + 0.3, zs(k as f64) - 1.2],
                    ] {
                        list.push(v(x, y, z));
                    }
                }
                list
            })
        })
        .collect::<Vec<_>>();
    let body = (0..n)
        .map(|k| {
            hull_points(&{
                let mut list = Vec::new();
                for x in [sx0, sx1 - 0.7] {
                    for [y, z] in [
                        [ys(k as f64) + 0.4, fz - 0.4],
                        [ys(k as f64 + 1.0) + 0.4, fz - 0.4],
                        [ys(k as f64) + 0.4, zs(k as f64) - 1.0],
                        [ys(k as f64 + 1.0) + 0.4, zs(k as f64) - 1.0],
                    ] {
                        list.push(v(x, y, z));
                    }
                }
                list
            })
        })
        .collect::<Vec<_>>();
    let arches = ([9.4, ys(6.6)], [15.5, ys(10.5)]);
    let under = [arches.0, arches.1]
        .into_iter()
        .map(|[h, y]| {
            pointed_shape(cfg, 0.0, fz - 0.2, 5.4, h, -9.0, 5.4, 0.0, None).rotate(0.0, 0.0, 90.0).translate(sx1 - 0.7, y, 0.0)
        })
        .collect::<Vec<_>>();
    let ring = [arches.0, arches.1]
        .into_iter()
        .map(|[h, y]| {
            diff(
                &pointed_shape(cfg, 0.0, fz - 0.2, 5.4, h, -0.6, 0.5, 1.0, None),
                &[pointed_shape(cfg, 0.0, fz - 2.0, 5.4, h + 1.8, -3.0, 3.0, 0.0, None)],
            )
            .rotate(0.0, 0.0, 90.0)
            .translate(sx1 - 0.7, y, 0.0)
        })
        .collect::<Vec<_>>();
    let side = turn(
        &ashlar(cfg, n as f64 * 1.92, fz, zs(n as f64), &mut rng, [3.5, 4.3], [5.0, 9.0], false, [0.12, 0.4]),
        0.0,
        0.0,
        90.0,
    )
    .translate(sx1 - 0.7, ys(n as f64 / 2.0) + 0.4, 0.0);
    let prof = union(&body.iter().map(|b| &b.translate(0.3, 0.0, 0.0) + b).collect::<Vec<_>>());
    let stair_ = &diff(&union(&[union(&stair), union(&body), &side ^ &prof.translate(0.4, 0.0, 0.0)]), &under) + &union(&ring);
    let top = v(sx0 + 3.6, ys(n as f64) + 0.4, zs(n as f64 - 1.0));
    let dr = vec![
        drift(
            cfg,
            &[
                v(top[0], top[1] - 1.0, top[2] - 1.0),
                v(top[0] + 2.0, 30.6, top[2] + 3.6),
                v(top[0] + 6.6, 30.4, top[2] + 7.4),
                v(top[0] + 10.6, 27.4, top[2] + 11.0),
            ],
            &mut rng,
            Drift { n: 5, size: [5.0, 2.8], r: 1.15, end: 7.0, ang: -30.0 },
        ),
        drift(
            cfg,
            &[v(31.0, 31.6, 24.0), v(34.4, 29.6, 30.0), v(35.2, 24.6, 36.0), v(32.6, 20.0, 41.0)],
            &mut rng,
            Drift { n: 4, size: [4.4, 2.4], r: 0.95, end: 5.0, ang: 200.0 },
        ),
        drift(
            cfg,
            &[v(34.2, 13.0, 8.0), v(35.0, 9.4, 15.0), v(33.0, 4.6, 21.0), v(29.0, 2.0, 26.0)],
            &mut rng,
            Drift { n: 4, size: [4.6, 2.4], r: 0.95, end: 5.4, ang: 180.0 },
        ),
        drift(
            cfg,
            &[v(17.4, -4.4, 9.0), v(22.0, -5.6, 14.0), v(26.4, -4.0, 19.5), v(28.4, 0.6, 24.6)],
            &mut rng,
            Drift { n: 4, size: [4.4, 2.6], r: 0.95, end: 0.0, ang: 0.0 },
        ),
    ];
    let cu = vec![
        curl(cfg, v(-35.0, -24.0, PH + 1.0), 9.0, 90.0, 1.1),
        curl(cfg, v(16.4, -30.6, PH + 0.8), 8.4, 90.0, 1.05),
        curl(cfg, v(33.6, -19.0, PH + 1.6), 9.6, 180.0, 1.15),
        curl(cfg, v(24.0, -10.6, PH), 7.0, 0.0, 0.95),
        curl(cfg, v(35.0, 6.4, PH + 0.6), 7.0, 90.0, 0.95),
        curl(cfg, v(26.0, 12.4, fz + 0.4), 7.6, 60.0, 1.0),
        curl(cfg, v(-27.0, -34.4, PH + 0.6), 6.4, 180.0, 0.9),
    ];
    // hall
    let [ix0, ix1, iy0, iy1] = inn;
    // winding stair
    let sc = v(ix0 + 8.1, iy1 - 8.1, 6.4);
    let mut fit = vec![
        long_table(cfg, mx + 1.6, 9.6, fz, 8.0, 22.0, 8.4),
        inner(&pale_hearth(cfg, 14.0, 18.0, 4.2).translate(1.0, 0.0, fz), "left", inn),
        inner(&bookcase(cfg, 11.0, 20.0, 3.2, &mut rng).translate(8.0, 0.0, fz), "right", inn),
    ];
    fit.extend(
        [-1.0, 1.0]
            .into_iter()
            .flat_map(|s| [-6.4, 6.4].into_iter().map(move |q| chair(cfg, mx + 1.6 + s * 6.4, 9.6 + q, fz, -s * 90.0))),
    );
    fit.extend([chair(cfg, mx + 1.6, 9.6 + 14.2, fz, 0.0)]);
    fit.extend([
        spiral_stair(cfg, sc[0], sc[1], fz, z1 - 0.2, sc[2], 90.0, 24.0, 2.1, 1.0),
        star_disc(cfg, mx + 1.0, -6.0, fz, 5.4, 0.35, true, 0.0),
        chest(cfg, ix1 - 4.6, iy1 - 3.0, fz, 0.0, 7.0, 4.2, 3.6),
        globe(cfg, ix0 + 4.0, iy0 + 9.6, fz, 2.3),
    ]);
    fit.extend(
        [-1.0, 1.0]
            .into_iter()
            .map(|s| door_leaf(cfg, 6.8, 28.0).rotate(0.0, 0.0, 90.0).translate(mx + s * 7.8 + 0.8, iy0 - 0.3, fz)),
    );
    fit.extend(
        [("back", 7.0), ("right", -5.4)].into_iter().map(|(f, u)| inner(&lantern(cfg, u, 0.0, fz + 24.0, 4.0, 0.0, 1.0), f, inn)),
    );
    let fit = &union(&fit) ^ &bx(ix0 - 0.4, ix1 + 0.4, iy0 - 0.4, iy1 + 0.4, fz - 0.4, z1 - 0.15);
    let tg = tur.iter().copied().map(|[x, y]| turret(cfg, x, y, PH, z1, ta)).collect::<Vec<_>>();
    let gm = union(&[vec![m, wing, por, fit], terr, st, tg].concat());
    let gm = diff(
        &gm,
        &[&bx(-99.0, 99.0, -99.0, 99.0, z1, 199.0)
            ^ &union(&tur.iter().copied().map(|[x, y]| oct(x, y, ta + 1.0, z1 - 1.0, 199.0, None)).collect::<Vec<_>>())],
    );
    let ground = &union(&[vec![plate, gm, stair_], dr, cu].concat()) ^ &bx(-l, l, -l, l, 0.0, 120.0);
    // upper storey
    let uf = vec![
        (
            "front",
            vec![
                doorway(cfg, 0.0, z2, 9.0, 30.4, T, false),
                window(cfg, -13.4, z2 + 10.2, 6.6, 17.5, T, true, true, true),
                window(cfg, 13.4, z2 + 10.2, 6.6, 17.5, T, true, true, true),
            ],
        ),
        (
            "left",
            [-14.0, 0.0, 14.0].into_iter().map(|u| window(cfg, u, z2 + 5.0, 6.6, 22.5, T, true, true, true)).collect::<Vec<_>>(),
        ),
        ("right", [-13.0, 0.0].into_iter().map(|u| window(cfg, u, z2 + 5.0, 6.6, 22.5, T, true, true, true)).collect::<Vec<_>>()),
        ("back", [12.6, 0.0].into_iter().map(|u| window(cfg, u, z2 + 5.0, 6.6, 22.5, T, true, true, true)).collect::<Vec<_>>()),
    ];
    let (us, mut ud, uc) = walls(cfg, r, z2, zw, &uf, &mut rng, &[]);
    ud.extend(
        [("left", -7.0), ("left", 7.0), ("left", 21.0), ("right", -6.5), ("back", 19.4), ("back", 6.3)]
            .into_iter()
            .map(|(f, u)| outer(&buttress(cfg, 30.0, 2.8, 1.9, false).translate(u, 0.0, z2), f, r)),
    );
    ud.extend([("left", -14.0), ("left", 0.0), ("left", 14.0), ("right", -13.0), ("back", 12.6), ("back", 0.0)].into_iter().map(
        |(f, u)| {
            outer(
                &constellation(
                    cfg,
                    &[[-1.1, -0.2], [-0.5, 0.25], [0.0, -0.1], [0.55, 0.3], [1.1, 0.0]],
                    &[[0, 1], [1, 2], [2, 3], [3, 4]],
                    4.0,
                    -0.8,
                    0.3,
                    0.85,
                )
                .translate(u, 0.0, zw - 3.2),
                f,
                r,
            )
        },
    ));
    let up = union(&[vec![diff(&union(&[vec![us], ud].concat()), &uc)], tracery(&uf, r)].concat());
    let slab = &(&frustum(&r, z1, &inset(r, -1.0), z1 + 1.0)
        + &{
            let p = inset(r, -1.0);
            bx(p[0], p[1], p[2], p[3], z1 + 0.99, z2 - 0.9)
        })
        + &frustum(&inset(r, -1.0), z2 - 0.91, &inset(r, -0.1), z2);
    let fl = floor_flags(r[1] - r[0], r[3] - r[2], z2, &mut rng, 2.4, 6.0).translate(mx, (r[2] + r[3]) / 2.0, 0.0);
    let slab = diff(&slab, &[fl, cyl(sc[0], sc[1], z1 - 1.0, sc[2] + 0.7, 9.0, cfg.seg(64)), key_ridge(r, z1, 0.3)]);
    let up = diff(
        &union(&[up.clone(), slab]),
        &[
            vec![seat_cut(inn, zw), bx(p[0] - 1.3, p[1] + 1.3, -60.0, r[2] - 0.05, z1 - 1.0, zt + 1.15)],
            [p[0], p[1] - 1.6]
                .into_iter()
                .map(|x| bx(x - 0.4, x + 2.0, -60.0, r[2] - 0.05, z1 - 1.0, zt + 7.4))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    // rail round the stair head
    let rs = vec![
        &(&cyl(sc[0], sc[1], z2 - 0.4, sc[2] + cfg.pick(2.0, 2.3), 7.4, cfg.seg(64))
            - &cyl(sc[0], sc[1], z1, sc[2] + 0.7, 30.0, cfg.seg(64)))
            - &turn(
                &hull_points(
                    &[[0.0, 0.0], [-21.0, -30.0], [21.0, -30.0]]
                        .into_iter()
                        .flat_map(|[a, b]| [z1, 99.0].into_iter().map(move |z| v(a, b, z)))
                        .collect::<Vec<_>>(),
                ),
                sc[0],
                sc[1],
                70.0,
            ),
    ];
    let rs = vec![diff(
        &rs[0],
        &(0..9)
            .map(|k| {
                turn(
                    &pointed_shape(cfg, 0.0, z2 + 1.0, cfg.pick(2.6, 2.0), 4.6, -20.0, 0.0, 0.0, None),
                    sc[0],
                    sc[1],
                    122.5 + 31.9 * k as f64,
                )
            })
            .collect::<Vec<_>>(),
    )];
    let ufit = [
        rs,
        vec![
            bed(cfg, ix1 - 9.2, 12.0, z2, 10.0, 18.0, -90.0),
            inner(&pale_hearth(cfg, 11.0, 14.0, 3.4).translate(1.0, 0.0, z2), "left", inn),
            round_table(cfg, mx - 4.0, 2.0, z2, 4.2, 8.0),
            candles(cfg, mx - 4.0, 2.0, z2 + 7.9, 4.6, 1.5),
            stool(cfg, mx + 2.6, 1.0, z2, 5.0, 2.0),
            stool(cfg, mx - 10.0, 3.4, z2, 5.0, 2.0),
            chest(cfg, ix1 - 10.4, 24.6, z2, 0.0, 7.0, 4.2, 3.6),
            star_disc(cfg, mx, -6.4, z2, 4.6, 0.35, true, 0.0),
        ],
    ]
    .concat();
    let up = union(&[up.clone(), &union(&ufit) ^ &bx(ix0 - 0.4, ix1 + 0.4, iy0 - 0.4, iy1 + 0.4, z1 + 0.6, zw - 3.4)]);
    let corner = [r[1], r[3]];
    let mut up =
        fade(&up, corner, [z1, zw], &|z: f64| 9.0 + 0.3 * (z - z1), &mut rng, [4.9, 4.9, 3.8], 0.0, 2.4, [-1.0, -1.0], T + 0.7);
    let zt_ = zw + 9.0;
    // turret tops with small spires
    for [x, y] in tur.iter().copied() {
        up = &up + &union(&[turret(cfg, x, y, z1, zt_, ta), oct(x, y, ta, zt_ - 0.9, zt_, Some(ta + 0.9))]);
        let pr = vec![
            [ta + 0.9, zt_],
            [ta + 0.9, zt_ + 0.8],
            [ta * 0.62, zt_ + 5.2],
            [ta * 0.34, zt_ + 10.4],
            [ta * 0.17, zt_ + 15.6],
        ];
        up = &up
            + &union(
                &[
                    pr[..pr.len() - 1]
                        .iter()
                        .copied()
                        .zip(pr[1..].iter().copied())
                        .map(|([a, za], [b, zb])| oct(x, y, a, za - 0.01, zb, Some(b)))
                        .collect::<Vec<_>>(),
                    vec![star_finial(cfg, x, y, zt_ + 15.4, 2.0, 1.2)],
                    (0..8)
                        .map(|k| {
                            let p = polar(x, y, (ta + 0.4) / C8 - 0.5, (45 * k) as f64 + 22.5);
                            crystal(cfg, p[0], p[1], zt_ + 0.7, 0.75, 3.8, 0.0, 0.0, 0.0)
                        })
                        .collect::<Vec<_>>(),
                ]
                .concat(),
            );
    }
    let up = &up
        + &union(&[
            drift(
                cfg,
                &[v(8.6, 20.6, z1 + 11.0), v(13.0, 24.0, z1 + 16.0), v(14.6, 29.0, z1 + 21.0), v(11.0, 32.6, z1 + 26.0)],
                &mut rng,
                Drift { n: 4, size: [4.4, 2.6], r: 0.95, end: 5.0, ang: 180.0 },
            ),
            drift(
                cfg,
                &[v(-2.6, 32.0, z1 + 12.0), v(1.6, 33.8, z1 + 17.0), v(6.0, 32.0, z1 + 21.6)],
                &mut rng,
                Drift { n: 3, size: [4.0, 2.6], r: 0.95, end: 4.6, ang: 0.0 },
            ),
        ]);
    // roof
    let h = 33.0;
    let mut jt = Joints::new();
    let rf = gable_roof(cfg, r, zw, h, &mut rng, 11, 1.7, 1.22, 2.7, (4, 8.0), &mut jt);
    let zr = zw + h + 2.3;
    let hw = gable_hollow(r, zw, h, 1.7, 1.22, 2.7);
    let add_ = vec![
        crystal_row(cfg, [mx, r[2] + 2.6], [mx, r[3] - 11.0], zr, &mut rng, 9, [3.4, 9.0], [0.9, 1.45], 0.4),
        star_finial(cfg, mx, r[2] + 0.0, zr, 3.2, 3.0),
    ];
    let mut luc = Vec::new();
    // star lucarnes
    for s in [-1.0, 1.0] {
        for yy in if s > 0.0 { [-1.0, 13.6] } else { [1.6, 19.4] } {
            let mut q = vec![bx(-3.7, 3.7, 0.0, 16.0, zw + 4.0, zw + 10.4)];
            // three rows of slate
            for i in 0..3 {
                let (za, zb, a) = (9.6 + 2.1 * i as f64, 17.4, 4.7 - 1.25 * i as f64);
                q.push(hull_points(
                    &[-1.0, 1.0]
                        .into_iter()
                        .flat_map(|j| {
                            [0.35 * i as f64 - 0.7, 16.0].into_iter().flat_map(move |y| {
                                [[a - 0.9, za - 0.9], [a, za], [a, za + cfg.pick(0.6, 0.9)], [0.4, zb - 0.55 * (2 - i) as f64]]
                                    .into_iter()
                                    .map(move |[u, z]| v(j * u, y, zw + z))
                            })
                        })
                        .collect::<Vec<_>>(),
                ));
            }
            let (sol, c) = rose(cfg, 0.0, zw + 9.0, 2.3, T, 4);
            let q = union(&[
                diff(
                    &union(&q),
                    &[
                        c,
                        bx(-2.1, 2.1, T, 30.0, zw + 4.0, zw + 9.0),
                        hull_points(
                            &[T, 30.0]
                                .into_iter()
                                .flat_map(|y| {
                                    [[-2.1, 8.99], [2.1, 8.99], [0.0, 12.2]].into_iter().map(move |[a, z]| v(a, y, zw + z))
                                })
                                .collect::<Vec<_>>(),
                        ),
                    ],
                ),
                sol,
                star_finial(cfg, 0.0, 0.7, zw + 17.0, 1.6, 0.6),
            ]);
            luc.push(turn(&q.translate(0.0, -(r[1] - r[0]) / 2.0 + 0.4, 0.0), mx, yy, 90.0 * s));
        }
    }
    let mut ch = vec![
        bx(-29.0, -22.4, 7.0, 13.6, zw + 6.0, zw + 31.0),
        frustum(&[-28.8, -22.6, 7.2, 13.4], zw + 29.6, &[-30.0, -21.4, 6.0, 14.6], zw + 31.0),
        bx(-30.0, -21.4, 6.0, 14.6, zw + 30.99, zw + 32.4),
        curl(cfg, v(-24.6, 10.4, zw + 32.0), 9.0, 180.0, 1.35),
        curl(cfg, v(-26.6, 9.2, zw + 32.0), 5.6, 100.0, 1.1),
    ];
    ch[0] = diff(
        &ch[0],
        &["front", "back", "left", "right"]
            .into_iter()
            .map(|f| {
                outer(
                    &courses(cfg, 6.6, zw + 8.0, zw + 29.0, &mut rng, 0.35, [3.5, 4.3], [5.5, 9.0]),
                    f,
                    [-29.0, -22.4, 7.0, 13.6],
                )
            })
            .collect::<Vec<_>>(),
    );
    let rf = union(&[vec![rf.clone()], add_, vec![diff(&union(&[luc, ch].concat()), &[hw])]].concat());
    let rf = diff(
        &rf,
        &[
            tur.iter().copied().map(|[x, y]| oct(x, y, ta + 1.75, zw - 9.0, 199.0, None)).collect::<Vec<_>>(),
            [-1.0, 1.0]
                .into_iter()
                .map(|s| {
                    let p = minmax(mx + s * 15.7, mx + s * 60.0);
                    bx(p[0], p[1], -60.0, tur[0][1] + ta + 1.75, zw - 9.0, 199.0)
                })
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let rf = fade_gable(cfg, &rf, r, zw, h, &mut rng, 11, 1.7, 1.22, [15.0, 4.6], 11.8, &jt, 2.7);
    let rf = union(&[
        rf.clone(),
        drift(
            cfg,
            &[v(mx + 6.2, 22.4, zw + 22.8), v(mx + 9.6, 25.6, zw + 28.4), v(mx + 8.2, 28.0, zw + 34.0)],
            &mut rng,
            Drift { n: 3, size: [4.0, 2.4], r: 1.0, end: 6.0, ang: 180.0 },
        ),
    ]);
    let lim = bx(-l, l, -l, l, 0.0, 220.0);
    filled(vec![("manor", ground), ("upper", &up ^ &lim), ("roof", &rf ^ &lim)])
}

fn candles(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, s: f64) -> Manifold {
    let r = cfg.pick(0.55, 0.8);
    let mut out = vec![
        lathe(cfg, &[[0.0, -0.2], [1.3, -0.2], [0.6, 0.8], [0.6, h * 0.55], [0.0, h * 0.55]], x, y, z, 16),
        bx(x - s - r, x + s + r, y - r, y + r, z + h * 0.5, z + h * 0.5 + 2.0 * r),
    ];
    for [q, e] in [[-s, 0.0], [0.0, 0.9], [s, 0.0]] {
        out.extend([
            cyl(x + q, y, z + h * 0.5, r, h * 0.42 + e, 14),
            ball(cfg, x + q, y, z + h * 0.92 + e + 0.3, r, [1.0, 1.0, 1.5], 12),
        ]);
    }
    union(&out)
}

/// Ridge on the wall heads of r (45-degree flanks) that locates the storey above; g: clearance of its groove.
fn key_ridge(r: [f64; 4], z: f64, g: f64) -> Manifold {
    let (w, h) = (0.45 + g, 0.8 + g);
    let c = inset(r, T / 2.0);
    let mut out = Vec::new();
    for V3([a, b, ax]) in [v(c[0], c[1], 0.0), v(c[2], c[3], 1.0)] {
        for q in if ax == 0.0 { c[2..].to_vec() } else { c[..2].to_vec() } {
            // the middle of every wall only
            let e = 0.38 * (b - a);
            let (p, k0, k1) = ([a + e - g, b - e + g], a + e - g + h, b - e + g - h);
            let pts = vec![
                v(p[0], q - w, z - 0.05),
                v(p[0], q + w, z - 0.05),
                v(p[1], q - w, z - 0.05),
                v(p[1], q + w, z - 0.05),
                v(k0, q, z + h),
                v(k1, q, z + h),
            ];
            out.push(hull_points(
                &pts.iter().copied().map(|V3([x, y, k])| if ax == 0.0 { v(x, y, k) } else { v(y, x, k) }).collect::<Vec<_>>(),
            ));
        }
    }
    union(&out)
}

fn long_table(cfg: &Cfg, x: f64, y: f64, z: f64, w: f64, l: f64, h: f64) -> Manifold {
    let top = cfg.fdm_min(1.1, 1.3);
    let mut out = vec![bx(x - w / 2.0, x + w / 2.0, y - l / 2.0, y + l / 2.0, z + h - top, z + h)];
    for s in [-1.0, 1.0] {
        let yy = y + s * (l / 2.0 - 3.2);
        out.push(hull_points(
            &[-1.0, 1.0]
                .into_iter()
                .flat_map(|i| {
                    [-0.9, 0.9].into_iter().flat_map(move |j| {
                        [[2.6, -0.3], [2.6, 0.8], [1.2, 2.0], [1.2, h - 3.6], [w / 2.0 - 0.4, h - top + 0.05]]
                            .into_iter()
                            .map(move |[a, q]| v(x + i * a, yy + j, z + q))
                    })
                })
                .collect::<Vec<_>>(),
        ));
    }
    out.push(bx(x - 0.7, x + 0.7, y - l / 2.0 + 3.0, y + l / 2.0 - 3.0, z + 2.0, z + 3.6));
    out.push(candles(cfg, x, y, z + h - 0.05, 5.0, 1.8));
    for s in [-1.0, 1.0] {
        for q in [-7.6, 0.0, 7.6] {
            out.push(lathe(
                cfg,
                &[[0.0, 0.0], [1.1, 0.0], [1.4, cfg.pick(0.5, 0.9)], [0.0, cfg.pick(0.5, 0.9)]],
                x + s * 2.3,
                y + q,
                z + h - 0.05,
                20,
            ));
        }
    }
    union(&out)
}

/// High-backed chair with a pointed back, facing local -y.
fn chair(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64) -> Manifold {
    let m = vec![
        &bx(-2.0, 2.0, -2.0, 2.0, z - 0.3, z + 4.6) - &bx(-1.1, 1.1, -3.0, 3.0, z - 1.0, z + 3.4),
        bx(-2.2, 2.2, -2.2, 2.0, z + 4.4, z + 5.4),
        pointed_shape(cfg, 0.0, z, 4.0, 13.0, 1.0, 2.2, 0.0, None),
        upright(&star(cfg, cfg.pick(1.2, 1.6), 8, 0.4), 0.6, 1.4).translate(0.0, 0.0, z + 9.4),
    ];
    turn(&union(&m), x, y, ang)
}

/// Bookcase for an inner wall, face-local, standing on z = 0, its books filling each shelf.
fn bookcase(cfg: &Cfg, w: f64, h: f64, dep: f64, rng: &mut Rng) -> Manifold {
    let f = cfg.pick(0.8, 1.15);
    let n = 4;
    let p = (h - 1.0) / n as f64;
    let m = bx(-w / 2.0, w / 2.0, -dep, 0.4, -0.3, h);
    let mut cu = Vec::new();
    let mut bk = Vec::new();
    for k in 0..n {
        let (z0, z1) = (0.6 + p * k as f64, 0.6 + p * (k + 1) as f64 - f);
        cu.push(bx(-w / 2.0 + f, w / 2.0 - f, -dep - 1.0, -0.6, z0, z1));
        let mut x = -w / 2.0 + f;
        while x < w / 2.0 - f - 0.4 {
            let (q, rest) = (rng.uniform(1.0, 1.6), w / 2.0 - f - x);
            let q = if rest - q < 1.0 { rest } else { q };
            bk.push(bx(
                x,
                x + q + 0.01,
                -dep + rng.uniform(0.35, 1.0),
                0.0,
                z0 - 0.05,
                if cfg.fdm { z1 + 0.05 } else { z0 + (z1 - z0) * rng.uniform(0.72, 1.0) },
            ));
            x += q;
        }
    }
    let top = hull_points(
        &[-1.0, 1.0]
            .into_iter()
            .flat_map(|s| {
                [
                    v(w / 2.0, 0.4, h - 0.6),
                    v(w / 2.0, -dep, h - 0.6),
                    v(w / 2.0 + 0.7, 0.4, h + 0.2),
                    v(w / 2.0 + 0.7, -dep - 0.7, h + 0.2),
                    v(w / 2.0 + 0.7, 0.4, h + 1.0),
                    v(w / 2.0 + 0.7, -dep - 0.7, h + 1.0),
                ]
                .into_iter()
                .map(move |V3([a, y, z])| v(s * a, y, z))
            })
            .collect::<Vec<_>>(),
    );
    union(
        &[vec![diff(&m, &cu), top, upright(&star(cfg, 2.2, 8, 0.4), -dep * 0.6, 0.4).translate(0.0, 0.0, h + 2.4)], bk].concat(),
    )
}

/// Solid eight-sided corner turret with a sunk lancet on every side.
fn turret(cfg: &Cfg, x: f64, y: f64, z0: f64, z1: f64, a: f64) -> Manifold {
    let m = oct(x, y, a, z0, z1, None);
    let w = 2.0 * a * T8;
    let h = z1 - z0;
    let n = ((h / 15.0).floor() as i64).max(1);
    let cu = (0..8)
        .flat_map(|k| {
            (0..n).map(move |i| {
                turn(
                    &pointed_shape(
                        cfg,
                        0.0,
                        z0 + 2.6 + h * i as f64 / n as f64,
                        w * 0.46,
                        h / n as f64 - 5.2,
                        -a - 1.0,
                        -a + 0.7,
                        0.0,
                        None,
                    ),
                    x,
                    y,
                    45.0 * k as f64,
                )
            })
        })
        .collect::<Vec<_>>();
    let mut out = vec![diff(&m, &cu)];
    for i in 0..n + 1 {
        let z = z0 + h * i as f64 / n as f64;
        if i < n {
            out.extend(if i != 0 {
                vec![oct(x, y, a, z, z + 0.5, Some(a + 0.5)), oct(x, y, a + 0.5, z + 0.49, z + 1.2, None)]
            } else {
                vec![oct(x, y, a + 0.5, z, z + 1.2, None)]
            });
        }
    }
    union(&out)
}

/// Winding stair round a post: treads whose undersides rise at 45 degrees from the post.
fn spiral_stair(cfg: &Cfg, x: f64, y: f64, z0: f64, z1: f64, r: f64, start: f64, step: f64, rise: f64, hand: f64) -> Manifold {
    let n = (((z1 - z0) / rise).round_ties_even() as i64).max(2);
    let dz = (z1 - z0) / n as f64;
    // each tread rests on the one below
    let e = dz + 0.6;
    let mut out = vec![cyl(x, y, z0 - 0.3, 1.5, z1 - z0 + 0.3, cfg.seg(24))];
    for k in 0..n {
        let a = start + hand * step * k as f64;
        let zt = z0 + dz * (k + 1) as f64;
        let mut p = Vec::new();
        for b in [-step * 0.62, step * 0.62] {
            let q = polar(0.0, 0.0, r, b);
            p.extend([
                up(q, zt),
                up(q, (z0 - 0.3).max(zt - e)),
                up(scale2(q, 0.1), zt),
                up(scale2(q, 0.1), (z0 - 0.3).max(zt - e - r * 0.8)),
            ]);
        }
        p.extend([up(polar(0.0, 0.0, r, 0.0), zt), up(polar(0.0, 0.0, r, 0.0), (z0 - 0.3).max(zt - e))]);
        out.push(turn(&hull_points(&p), x, y, a));
    }
    union(&out)
}

//! Deep-Dwarf Barracks (#110), 3x2. Pieces: base, roof.
use crate::geom::{linspace, v, V3};
use crate::kits::cavern::cask;
use crate::kits::deepworks::Face;
use crate::kits::deepworks::{fort, on_side, rivet, side_len, straps};
use crate::kits::underdark::{
    ball, cave_plate, chest, crystals, filled, frustum, fungi, glow_lamp, inset, lathe, lean_in, seat_hole, seat_plate, spire,
    stool, turn, urn, Area, PH,
};
use crate::kits::village::{arange, bx, cyl, cyl_x, cyl_y, diff, hull_points, rod, union};
use crate::rng::Rng;
use crate::sdf::add;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 110;
    let mut rng = Rng::new(seed as u64);
    let zw = 38.0;
    let r = [-36.4, 36.4, -15.6, 23.8];
    let ops = [[-34.6, -22.4, 2.8, 15.0], [-29.6, -23.4, 1.8, 8.0], [34.8, -22.6, 2.5, 12.0]]
        .into_iter()
        .enumerate()
        .map(|(k, [x, y, a, h])| {
            add(spire(x, y, &[[0.0, a], [h * 0.35, a * 0.6], [h, 0.6]], seed + k as i64, 6.0, 0.5, [0.0, 0.0]), 1.0)
        })
        .collect::<Vec<_>>();
    let plate = cave_plate(
        cfg,
        3.0,
        2.0,
        seed,
        &[Area::Rect([-38.0, 38.0, -16.0, 26.0]), Area::Disc([0.0, -20.0, 8.0])],
        &[[22.0, -21.0, 5.6, 2.6]],
        &[],
        ops,
        0.7,
        0.2,
    );
    let dx = -4.0;
    let slits = |us: &[f64], z: f64, h: f64| us.iter().map(|&u| Face::Slit { u, z, h }).collect::<Vec<_>>();
    let faces = [
        ("front", [vec![Face::Door(dx)], slits(&[-29.0, -20.5, 13.0, 21.0, 29.0], 15.0, 13.0)].concat()),
        ("back", slits(&[-28.5, -14.5, 0.0, 14.5, 28.5], 21.0, 9.0)),
        ("left", slits(&[9.5, -11.0], 15.0, 13.0)),
        ("right", slits(&[-10.0, 0.0, 10.0], 15.0, 13.0)),
    ];
    let (walls, cuts, inn) = fort(cfg, r, PH - 0.3, zw, 2.0, 3.2, &mut rng, &faces, true);
    let base = diff(&union(&[plate, walls]), &[seat_hole(inn, PH, zw, 2.2), cuts].concat());
    let g = cfg.pick(0.35, 0.5);
    let fl = [
        arange(inn[2] + 5.0, inn[3], 6.2)
            .into_iter()
            .map(|y| bx(inn[0], inn[1], y - g / 2.0, y + g / 2.0, PH - 0.3, PH + 0.5))
            .collect::<Vec<_>>(),
        arange(inn[0] + 6.0, inn[1], 8.4)
            .into_iter()
            .map(|x| bx(x - g / 2.0, x + g / 2.0, inn[2], inn[3], PH - 0.3, PH + 0.5))
            .collect::<Vec<_>>(),
    ]
    .concat();
    let base = diff(&base, &[union(&fl)]);
    let mut fur = Vec::new();
    let yb = inn[3];
    // three two-tier bunks: six berths
    for x in [inn[0] + 6.4, inn[0] + 21.0, inn[0] + 35.6] {
        fur.push(bunk(cfg, x, yb - 8.3, PH, 9.0, 17.0, 0.0));
        fur.push(chest(cfg, x, yb - 20.4, PH, 0.0, 5.8, 3.4, 2.8));
    }
    // officer's corner behind a low slab screen
    let px = 14.6;
    fur.extend([
        frustum(&[px - 1.2, px + 1.2, 4.0, yb + 0.5], PH - 0.3, &[px - 0.9, px + 0.9, 4.4, yb + 0.5], PH + 17.0),
        frustum(&[px - 1.6, px + 1.6, 2.6, 5.4], PH - 0.3, &[px - 1.2, px + 1.2, 3.0, 5.0], PH + 20.0),
        bx(px - 1.4, px + 1.4, 4.0, yb + 0.5, PH + 16.9, PH + 18.6),
    ]);
    fur.extend([-1.0, 1.0].into_iter().flat_map(|s| {
        [8.0, 12.0, 16.0].into_iter().map(move |y| ball(cfg, px + s * 1.05, y, PH + 14.0, 0.7, [1.0, 1.0, 1.0], 12))
    }));
    fur.extend([
        map_table(cfg, 23.4, 10.6, PH, &mut rng, 11.0, 7.6),
        bx(21.4, 25.6, 16.4, 17.8, PH - 0.3, PH + 13.0),
        bx(21.4, 25.6, 14.0, 17.6, PH - 0.3, PH + 4.6),
        hull_points(
            &[16.4, 17.8]
                .into_iter()
                .flat_map(|y| {
                    [[-2.1, PH + 12.9], [2.1, PH + 12.9], [0.0, PH + 15.2]].into_iter().map(move |[a, z]| v(23.5 + a, y, z))
                })
                .collect::<Vec<_>>(),
        ),
        chest(cfg, 29.0, 1.0, PH, -90.0, 6.0, 4.0, 3.4),
        urn(cfg, 17.6, 16.6, PH, 1.5, 4.4),
        stool(cfg, 17.8, 6.0, PH, 4.6, 1.8),
    ]);
    // weapon rack on the front wall, mess table, stove
    fur.push(arms_rack(cfg, 20.2, inn[2], PH, 180.0, 17.0));
    fur.extend([bx(-26.0, -14.6, -5.4, -1.0, PH + 7.0, PH + 8.5)]);
    fur.extend(
        [-23.6, -17.0]
            .into_iter()
            .map(|x| frustum(&[x - 1.5, x + 1.5, -5.0, -1.4], PH - 0.3, &[x - 1.1, x + 1.1, -5.0, -1.4], PH + 7.1)),
    );
    fur.extend([-8.0].into_iter().map(|y| {
        &bx(-25.4, -15.2, y - 1.3, y + 1.3, PH + 3.4, PH + 4.8)
            + &union(
                &[-23.8, -16.8]
                    .into_iter()
                    .map(|x| bx(x - 0.9, x + 0.9, y - 1.1, y + 1.1, PH - 0.3, PH + 3.5))
                    .collect::<Vec<_>>(),
            )
    }));
    fur.extend(
        [[-24.4, -2.4], [-19.0, -4.0], [-16.4, -2.2]]
            .into_iter()
            .map(|[x, y]| lathe(cfg, &[[0.0, -0.1], [0.85, -0.1], [0.95, 1.9], [0.0, 1.9]], x, y, PH + 8.5, 14)),
    );
    fur.extend([ball(cfg, -21.6, -2.8, PH + 9.0, 1.2, [1.3, 0.9, 0.7], 14)]);
    fur.push(cask(cfg, -28.6, -7.6, PH, 2.3, 6.4, 0.0, false, false));
    let fur = &union(&fur) ^ &bx(inn[0] - 0.6, inn[1] + 0.6, inn[2] - 0.6, inn[3] + 0.6, PH - 0.4, zw - 2.6);
    // outside: rungs up the west wall to the roof, lamp, growths
    let s = 2.0 / (zw - PH + 0.3);
    let mut rg = arange(PH + 5.5, zw - 5.0, 4.4).into_iter().map(|z| bx(-2.9, 2.9, -2.4, 1.5, z, z + 1.4)).collect::<Vec<_>>();
    rg.extend(arange(PH + 5.5, zw - 5.0, 4.4).into_iter().flat_map(|z| {
        [-2.1, 2.1].into_iter().map(move |u| {
            hull_points(
                &[-0.8, 0.8]
                    .into_iter()
                    .flat_map(|a| {
                        [[-2.4, z + 0.01], [1.2, z + 0.01], [1.2, z - 3.0]].into_iter().map(move |[y, zz]| v(u + a, y, zz))
                    })
                    .collect::<Vec<_>>(),
            )
        })
    }));
    let rungs = on_side(&lean_in(&union(&rg), PH, s), "left", r);
    let yard = vec![
        glow_lamp(cfg, -15.6, -20.4, PH, 11.0),
        fungi(cfg, 28.6, -20.4, PH + 0.1, &mut rng, 4, 0.7, 3.2),
        crystals(cfg, 12.6, -21.6, PH, 5, 7.0, &mut rng, 1.2, 2.4, 26.0),
        bx(dx - 7.4, dx + 7.4, -19.6, r[2] + 1.0, PH - 0.4, PH + 1.0),
    ];
    let lim = bx(-37.9, 37.9, -25.2, 25.2, 0.0, 200.0);
    let base = &union(&[vec![base.clone(), fur, rungs], yard].concat()) ^ &lim;
    // roof: waffle-vaulted slab (the ribs stand on the print bed), flagged walk, crenellated parapet, hatch, signal brazier
    let top = inset(r, 2.0);
    let e = inset(top, -1.2);
    // walking surface
    let zf = zw + 4.6;
    let rf = vec![frustum(&top, zw, &e, zw + 1.2), bx(e[0], e[1], e[2], e[3], zw + 1.19, zf), seat_plate(inn, zw, 2.2)];
    let b = inset(inn, 1.6);
    let (nx, ny) = (6, 3);
    let rw = cfg.pick(1.6, 1.8);
    let (px_, py) = ((b[1] - b[0] + rw) / nx as f64, (b[3] - b[2] + rw) / ny as f64);
    let mut cof = Vec::new();
    for i in 0..nx {
        for j in 0..ny {
            let q =
                [b[0] + i as f64 * px_, b[0] + (i + 1) as f64 * px_ - rw, b[2] + j as f64 * py, b[2] + (j + 1) as f64 * py - rw];
            let dq = ((q[1] - q[0]).min(q[3] - q[2]) / 2.0 - 0.6).min(zf - 1.8 - (zw - 2.2));
            cof.extend([frustum(&inset(q, -0.02), zw - 2.4, &inset(q, dq), zw - 2.2 + dq)]);
        }
    }
    let g = cfg.pick(0.4, 0.6);
    let mut fl = linspace(e[2], e[3], 6).collect::<Vec<_>>()[1..linspace(e[2], e[3], 6).collect::<Vec<_>>().len() - 1]
        .iter()
        .copied()
        .map(|y| bx(-40.0, 40.0, y - g / 2.0, y + g / 2.0, zf - 0.4, zf + 1.0))
        .collect::<Vec<_>>();
    let rows = linspace(e[2], e[3], 6).collect::<Vec<_>>();
    for k in 0..5 {
        fl.extend(
            arange(e[0] + (if k % 2 != 0 { 4 } else { 9 }) as f64, e[1] - 3.0, 10.0)
                .into_iter()
                .map(|x| bx(x - g / 2.0, x + g / 2.0, rows[k as usize], rows[(k + 1) as usize], zf - 0.4, zf + 1.0)),
        );
    }
    let slab = diff(
        &union(&rf),
        &[
            cof,
            vec![
                &union(&fl)
                    ^ &{
                        let p = inset(e, 2.4);
                        bx(p[0], p[1], p[2], p[3], 0.0, 99.0)
                    },
            ],
        ]
        .concat(),
    );
    let mut par = vec![diff(
        &bx(e[0], e[1], e[2], e[3], zf - 0.5, zf + 4.6),
        &[{
            let p = inset(e, 2.6);
            bx(p[0], p[1], p[2], p[3], zf - 2.0, zf + 9.0)
        }],
    )];
    for side in ["front", "right", "back", "left"] {
        let l = side_len(side, e);
        let n = (l / 9.2).round_ties_even() as i64;
        let pt = l / n as f64;
        for k in 0..n {
            let u = -l / 2.0 + (k as f64 + 0.5) * pt;
            let w = pt * 0.32;
            par.push(on_side(
                &union(&[
                    bx(u - w, u + w, 0.0, 2.6, zf + 4.5, zf + 7.8),
                    hull_points(
                        &[
                            v(-w, 0.0, zf + 7.79),
                            v(w, 0.0, zf + 7.79),
                            v(-w, 2.6, zf + 7.79),
                            v(w, 2.6, zf + 7.79),
                            v(-w + 1.0, 1.0, zf + 9.0),
                            v(w - 1.0, 1.0, zf + 9.0),
                            v(-w + 1.0, 1.6, zf + 9.0),
                            v(w - 1.0, 1.6, zf + 9.0),
                        ]
                        .into_iter()
                        .map(|V3([a, y, z])| v(u + a, y, z))
                        .collect::<Vec<_>>(),
                    ),
                    rivet(cfg, u, zf + 6.2, 0.0, 0.75),
                ]),
                side,
                e,
            ));
        }
        par.push(on_side(&straps(cfg, l, zf + 0.4, 2.2, 0.0, 0.0, 0.6, 5.2, true), side, e));
    }
    let (hx, hy) = (-27.0, 5.0);
    let mut ht = vec![
        frustum(&[hx - 4.6, hx + 4.6, hy - 4.6, hy + 4.6], zf - 0.5, &[hx - 4.2, hx + 4.2, hy - 4.2, hy + 4.2], zf + 1.2),
        bx(hx - 3.5, hx + 3.5, hy - 3.5, hy + 3.5, zf, zf + 1.9),
        bx(hx - 3.9, hx + 3.9, hy - 2.2, hy - 0.9, zf, zf + 2.6),
        bx(hx - 3.9, hx + 3.9, hy + 0.9, hy + 2.2, zf, zf + 2.6),
    ];
    ht.extend(
        [-2.8, 2.8]
            .into_iter()
            .flat_map(|a| [-1.55, 1.55].into_iter().map(move |c| ball(cfg, hx + a, hy + c, zf + 2.6, 0.7, [1.0, 1.0, 1.0], 10))),
    );
    ht.extend([bx(hx - 0.8, hx + 0.8, hy - 3.4, hy - 2.1, zf + 1.8, zf + 2.9)]);
    let (bx_, by) = (24.0, 6.0);
    let mut bz = vec![
        lathe(
            cfg,
            &[[0.0, -0.5], [4.0, -0.5], [4.0, 1.0], [2.6, 2.4], [2.4, 4.4], [3.9, 6.4], [3.8, 8.0], [0.0, 8.0]],
            bx_,
            by,
            zf,
            8,
        ),
        crystals(cfg, bx_, by, zf + 7.9, 6, 9.0, &mut rng, 1.5, 2.2, 26.0),
    ];
    bz.extend([0.0, 90.0, 180.0, 270.0].into_iter().map(|q| {
        turn(
            &hull_points(
                &[-0.9, 0.9]
                    .into_iter()
                    .flat_map(|a| {
                        [
                            [-3.9, zf + 5.4],
                            [-2.4, zf + 5.4],
                            [-4.9, zf + 8.0],
                            [-3.0, zf + 8.0],
                            [-4.7, zf + 10.6],
                            [-3.3, zf + 10.6],
                        ]
                        .into_iter()
                        .map(move |[y, z]| v(a, y, z))
                    })
                    .collect::<Vec<_>>(),
            ),
            bx_,
            by,
            q,
        )
    }));
    let roof = union(&[vec![slab], par, ht, bz].concat());
    filled(vec![("base", base), ("roof", &roof ^ &lim)])
}

/// Two-tier stone bunk: head at local +Y, slab ends, two mattresses with bolsters and turned-back blankets, foot rungs.
fn bunk(cfg: &Cfg, x: f64, y: f64, z: f64, w: f64, l: f64, ang: f64) -> Manifold {
    let mut m = vec![
        bx(-w / 2.0 - 1.0, w / 2.0 + 1.0, l / 2.0 - 1.4, l / 2.0, z - 0.3, z + 19.0),
        bx(-w / 2.0 - 1.0, w / 2.0 + 1.0, -l / 2.0, -l / 2.0 + 1.4, z - 0.3, z + 17.0),
    ];
    m.extend([-1.0, 1.0].into_iter().flat_map(|s| {
        [[-0.3, 4.4], [11.0, 3.2]]
            .into_iter()
            .map(move |[a, b]| bx(s * (w / 2.0 + 0.4) - 0.6, s * (w / 2.0 + 0.4) + 0.6, -l / 2.0, l / 2.0, z + a, z + a + b))
    }));
    for s in [-1.0, 1.0] {
        m.push(
            &hull_points(
                &[-l / 2.0 + 1.0, l / 2.0 - 1.0]
                    .into_iter()
                    .flat_map(|y_| {
                        [[w / 2.0 + 1.0, z + 11.1], [w / 2.0 - 2.2, z + 11.1], [w / 2.0 - 0.2, z + 8.8], [w / 2.0 + 1.0, z + 8.8]]
                            .into_iter()
                            .map(move |[a, zz]| v(s * a, y_, zz))
                    })
                    .collect::<Vec<_>>(),
            ) ^ &union(&[bx(-w, w, -l / 2.0, -l / 2.0 + 3.4, 0.0, 99.0), bx(-w, w, l / 2.0 - 3.4, l / 2.0, 0.0, 99.0)]),
        );
    }
    for q in [0.0, 10.4] {
        let b = z + q;
        m.extend([
            bx(-w / 2.0, w / 2.0, -l / 2.0 + 0.5, l / 2.0 - 0.5, b + (if q != 0.0 { 0.6 } else { -0.3 }), b + 2.6),
            frustum(
                &[-w / 2.0 + 0.3, w / 2.0 - 0.3, -l / 2.0 + 1.0, l / 2.0 - 1.0],
                b + 2.5,
                &[-w / 2.0 + 0.9, w / 2.0 - 0.9, -l / 2.0 + 1.6, l / 2.0 - 1.0],
                b + 3.7,
            ),
            cyl_x(l / 2.0 - 2.9, b + 3.9, 1.2, -w / 2.0 + 1.2, w / 2.0 - 1.2, 20),
            frustum(
                &[-w / 2.0 + 0.1, w / 2.0 - 0.1, -l / 2.0 + 0.8, l * 0.14],
                b + 2.5,
                &[-w / 2.0 + 0.7, w / 2.0 - 0.7, -l / 2.0 + 1.4, l * 0.14],
                b + 4.4,
            ),
            cyl_x(l * 0.14, b + 3.9, 0.8, -w / 2.0 + 0.3, w / 2.0 - 0.3, 14),
        ]);
    }
    m.extend([3.0, 6.6, 10.2, 13.8].into_iter().map(|a| bx(-2.6, 2.6, -l / 2.0 - 1.0, -l / 2.0 + 0.3, z + a, z + a + 1.3)));
    m.extend([-1.0, 1.0].into_iter().map(|s| ball(cfg, s * (w / 2.0 - 0.6), -l / 2.0, z + 15.2, 0.75, [1.0, 0.8, 1.0], 12)));
    turn(&union(&m), x, y, ang)
}

/// Wall rack with axes, hammers, spears and two round shields; back at local y = 0, front to local -Y.
fn arms_rack(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64, l: f64) -> Manifold {
    let mut m = vec![
        bx(-l / 2.0, l / 2.0, -4.4, 0.5, z - 0.3, z + 1.8),
        bx(-l / 2.0, l / 2.0, -2.6, 0.5, z + 13.0, z + 14.4),
        hull_points(
            &[-l / 2.0, l / 2.0]
                .into_iter()
                .flat_map(|u| [[-2.6, z + 13.05], [0.4, z + 13.05], [0.4, z + 10.2]].into_iter().map(move |[a, zz]| v(u, a, zz)))
                .collect::<Vec<_>>(),
        ),
    ];
    m.extend(
        [-1.0, 1.0].into_iter().map(|s| bx(s * (l / 2.0 - 0.6) - 0.8, s * (l / 2.0 - 0.6) + 0.8, -2.8, 0.5, z - 0.3, z + 19.0)),
    );
    let r = cfg.pick(0.6, 0.7);
    let y0 = -2.5;
    for (k, u) in linspace(-l / 2.0 + 3.0, l / 2.0 - 3.0, 5).enumerate() {
        m.push(rod(v(u, y0 - 0.9, z + 1.5), v(u, y0 - 0.1, z + 19.0), r, 12));
        // axe: broad blade growing at 45 degrees from the haft
        if k % 2 == 0 {
            m.push(hull_points(
                &[-0.55, 0.55]
                    .into_iter()
                    .flat_map(|b| {
                        [[-0.4, 14.2], [0.4, 14.2], [2.3, 16.2], [2.3, 18.6], [-0.4, 18.2]]
                            .into_iter()
                            .map(move |[a, c]| v(u + a, y0 - 0.3 + b, z + c))
                    })
                    .collect::<Vec<_>>(),
            ));
            m.push(if k == 2 {
                hull_points(
                    &[-0.55, 0.55]
                        .into_iter()
                        .flat_map(|b| {
                            [[0.4, 14.2], [-0.4, 14.2], [-2.0, 16.2], [-2.0, 18.4], [0.4, 18.2]]
                                .into_iter()
                                .map(move |[a, c]| v(u + a, y0 - 0.3 + b, z + c))
                        })
                        .collect::<Vec<_>>(),
                )
            } else {
                bx(u - 1.4, u, y0 - 0.9, y0 + 0.3, z + 15.6, z + 17.2)
            });
        } else {
            m.extend([
                frustum(&[u - 0.7, u + 0.7, y0 - 1.0, y0 + 0.4], z + 14.6, &[u - 1.9, u + 1.9, y0 - 1.5, y0 + 0.9], z + 15.8),
                bx(u - 1.9, u + 1.9, y0 - 1.5, y0 + 0.9, z + 15.79, z + 18.2),
            ]);
        }
    }
    for u in [-3.0, 3.0] {
        let s = &lathe(cfg, &[[0.0, 0.0], [3.1, 0.0], [3.1, 0.6], [2.3, 1.3], [0.0, 1.6]], 0.0, 0.0, 0.0, 28)
            + &ball(cfg, 0.0, 0.0, 1.6, 0.9, [1.0, 1.0, 1.0], 14);
        m.push(s.rotate(72.0, 0.0, 0.0).translate(u, y0 - 1.6, z + 4.7));
    }
    turn(&union(&m), x, y, ang)
}

/// Slab table with a relief map of caverns, markers and a rolled chart.
fn map_table(cfg: &Cfg, x: f64, y: f64, z: f64, _rng: &mut Rng, w: f64, d: f64) -> Manifold {
    let mut m = [
        vec![bx(-w / 2.0, w / 2.0, -d / 2.0, d / 2.0, z + 7.2, z + 8.8)],
        [-1.0, 1.0]
            .into_iter()
            .map(|s| {
                frustum(
                    &[s * w * 0.3 - 1.4, s * w * 0.3 + 1.4, -d / 2.0 + 0.8, d / 2.0 - 0.8],
                    z - 0.3,
                    &[s * w * 0.3 - 1.0, s * w * 0.3 + 1.0, -d / 2.0 + 0.6, d / 2.0 - 0.6],
                    z + 7.3,
                )
            })
            .collect::<Vec<_>>(),
    ]
    .concat();
    let zt = z + 8.75;
    m.push(bx(-w / 2.0 + 0.8, w / 2.0 - 2.8, -d / 2.0 + 0.8, d / 2.0 - 0.8, zt, zt + 0.6));
    m.extend(
        [v(-3.2, 1.2, 1.3), v(-1.4, -1.2, 1.0), v(0.6, 1.4, 0.9)]
            .into_iter()
            .map(|V3([u, v_, a])| lathe(cfg, &[[0.0, 0.0], [a, 0.0], [a * 0.4, a * 1.1], [0.0, a * 1.2]], u, v_, zt + 0.55, 10)),
    );
    m.extend(
        [[-3.4, -1.6], [1.4, -1.4]]
            .into_iter()
            .map(|[u, v_]| &cyl(u, v_, zt + 0.5, 0.6, 1.8, 10) + &ball(cfg, u, v_, zt + 2.5, 0.75, [1.0, 1.0, 1.0], 10)),
    );
    m.push(cyl_y(w / 2.0 - 1.5, zt + 0.8, 0.95, -d / 2.0 + 0.8, d / 2.0 - 0.8, 16));
    union(&m).translate(x, y, 0.0)
}

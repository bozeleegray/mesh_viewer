//! Brimstone Tavern (#244), 3x2. Pieces: base, roof. The front wall stands back 2 mm to make room for the sign.
use crate::geom::{v, V3};
use crate::kits::infernal::{
    bone, bottle, extrude, fire_grate, forge_stack, glaive, glyph, hip_cover, horn, horned_mask, horned_skull, imp, inner,
    lava_pool, life_shield, mark, outer, rect, shelf, shell, soul_face, steam, tip, torch, PH, SD, WT,
};
use crate::kits::underdark::{ball, frustum, inset, lathe, turn};
use crate::kits::village::{arange, at, bx, chain, cyl_x, cyl_y, diff, hull_points, rod, union};
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(244);
    let zw = 46.0;
    let r = [-35.0, 35.0, -20.3, 22.3];
    let yc = 1.0;
    // (-32, 32, -17.3, 19.3)
    let inn = inset(r, 3.0);
    let lim = bx(-37.9, 37.9, -25.2, 25.2, 0.0, 200.0);
    let wins = vec![
        ("front", -26.6, 20.0, 5.0, 14.0),
        ("front", 15.4, 20.0, 4.0, 13.0),
        ("right", -9.4, 21.0, 5.0, 14.0),
        ("right", 9.4, 21.0, 5.0, 14.0),
        ("left", -12.4, 22.0, 4.0, 13.0),
        ("back", -2.4, 21.0, 5.0, 14.0),
    ];
    let gr = vec![("back", 14.0, 6.0, 6.0, 9.0), ("back", 25.0, 6.0, 6.0, 9.0), ("left", 7.4, 6.0, 7.0, 10.0)];
    let clear = vec![
        ("front", vec![bx(-21.6, -11.8, -9.0, 9.0, 9.0, 32.0), bx(19.6, 32.0, -9.0, 9.0, 15.6, 38.0)]),
        (
            "back",
            vec![
                bx(-30.6, -9.4, -9.0, 9.0, 0.0, 20.4),
                bx(-26.6, -13.4, -9.0, 9.0, 22.0, 34.0),
                cyl_y(19.5, 28.0, 7.0, -9.0, 9.0, 8),
            ],
        ),
        ("left", vec![cyl_y(7.4, 27.0, 5.4, -9.0, 9.0, 24)]),
        ("right", Vec::new()),
    ];
    let claws = [
        ("front", -10.9 - 0.6, 30.0),
        ("front", 32.0, 34.0),
        ("right", 0.0, 38.0),
        ("right", -18.2, 38.0),
        ("right", 18.2, 38.0),
        ("left", -4.4, 38.0),
        ("left", -18.2, 38.0),
        ("left", 17.6, 34.0),
        ("back", 8.0, 38.0),
        ("back", 31.6, 38.0),
        ("back", -32.0, 34.0),
    ];
    let [m, cut, mut ins] =
        shell(cfg, r, zw, &mut rng, [0.0, 16.0, 33.0], &wins, &gr, &clear, &claws, 4.0, [37.9, 25.2], 0x5f3788a54ec4e03de5c13);
    // outside: sign, bounty board, keg rack, chimney device
    let mut add = vec![
        outer(&horned_mask(cfg, 0.62).translate(0.0, -1.4, PH + 34.6), "front", r),
        outer(&tavern_sign(cfg, -2.7).translate(25.6, 0.0, 35.0), "front", r),
    ];
    let bd = vec![
        bx(-4.6, 4.6, -1.0, 0.4, 0.0, 20.0),
        bx(-5.2, 5.2, -1.7, 0.4, -0.6, 0.8),
        bx(-5.2, 5.2, -1.7, 0.4, 19.4, 20.8),
        bounty(cfg, 6.0, 9.0, 1.0).rotate(0.0, 3.0, 0.0).translate(-0.8, -0.8, 9.6),
        bounty(cfg, 6.4, 7.4, 6.0).rotate(0.0, -4.0, 0.0).translate(0.9, -0.8, 1.4),
    ];
    add.push(outer(&union(&bd).translate(-16.7, 0.0, 10.2), "front", r));
    for (f, q) in [
        ("front", [-27.2, 9.4, 1.0, 0.95, 4.0]),
        ("front", [15.6, 9.0, 0.0, 0.95, -5.0]),
        ("right", [-9.4, 9.6, 1.0, 1.0, -4.0]),
        ("right", [9.4, 9.6, 1.0, 1.0, 5.0]),
        ("left", [-11.4, 10.6, 1.0, 0.95, 5.0]),
        ("back", [-2.4, 9.8, 0.0, 1.0, 0.0]),
    ] {
        add.push(outer(&soul_face(cfg, q[0], q[1], q[2] as i64, q[3], q[4]), f, r));
    }
    add.extend([
        outer(
            &(&mug(cfg, 0.0, -0.6, 0.0, 2.2, 0.0) ^ &bx(-9.0, 9.0, -2.8, 9.0, -1.0, 9.0)).translate(26.4, 0.0, 6.0),
            "front",
            r,
        ),
        outer(
            &union(&[
                bx(22.4, 31.0, -2.6, 0.4, 4.6, 6.1),
                hull_points(&{
                    let mut list = Vec::new();
                    for x in [22.4, 31.0] {
                        for [y, z] in [[-2.6, 4.7], [0.4, 4.7], [0.4, 1.9]] {
                            list.push(v(x, y, z));
                        }
                    }
                    list
                }),
            ]),
            "front",
            r,
        ),
    ]);
    let mut kr = [
        vec![bx(-10.2, 10.2, -2.2, 0.4, PH - 0.3, PH + 1.2), bx(-10.2, 10.2, -1.2, 0.4, PH, 19.6)],
        [[-5.0, PH + 5.4], [5.0, PH + 5.4], [0.0, PH + 13.2]]
            .into_iter()
            .map(|[q, z]| keg(cfg, 4.5, 1.7).translate(q, 0.0, z))
            .collect::<Vec<_>>(),
    ]
    .concat();
    for s in [-1.0, 1.0] {
        kr.push(bx(s * 9.9 - 0.8, s * 9.9 + 0.8, -2.0, 0.4, PH, 19.0));
    }
    for s in [-1.0, 1.0] {
        kr.push(horn(cfg, &[v(s * 9.9, -1.0, 18.4), v(s * 10.6, -1.4, 21.0), v(s * 9.2, -1.2, 23.4)], 1.1, tip(cfg), 0, 12, 1.0));
    }
    add.push(outer(&union(&kr).translate(-20.0, 0.0, 0.0), "back", r));
    add.push(outer(
        &union(&[
            bounty(cfg, 6.0, 10.4, 3.0).rotate(0.0, -4.0, 0.0).translate(-3.3, 0.0, 0.0),
            bounty(cfg, 5.6, 9.2, 0.0).rotate(0.0, 5.0, 0.0).translate(3.4, 0.0, 0.9),
        ])
        .translate(-20.0, 0.0, 23.0),
        "back",
        r,
    ));
    add.extend([
        outer(
            &union(&[cyl_y(0.0, 0.0, 6.6, -1.2, 0.4, 8), mark(cfg, 3, 5.0, -2.1, -0.8, true, None)]).translate(19.5, 0.0, 28.0),
            "back",
            r,
        ),
        outer(
            &union(&[cyl_y(0.0, 0.0, 4.9, -1.0, 0.4, 8), mark(cfg, 0, 3.8, -1.9, -0.6, true, None)]).translate(7.4, 0.0, 27.0),
            "left",
            r,
        ),
    ]);
    // bar, back left, with the keeper behind it and shelves on the wall
    let (solid, dress, [_, _, by, zt]) = lava_bar(cfg, &mut rng, -32.3, -6.0, 3.2, 10.0, 10.2);
    ins.extend([solid, dress, inner(&lava_spout(cfg, PH + 18.4, 8.0).translate(by - yc, 0.0, 0.0), "left", inn)]);
    ins.push(steam(cfg, 0.0, 0.0, 0.0, 21.0, &mut rng).scale(0.72, 0.62, 0.8).translate(-10.2, by, zt - 0.6));
    ins.extend([
        lathe(cfg, &[[0.0, -0.3], [2.2, -0.3], [2.2, 2.4], [1.7, 3.0], [0.0, 3.0]], -18.6, 12.9, PH, 24),
        imp(cfg, -18.6, 12.7, PH + 3.0, 0.0, 1.0, 1.15),
    ]);
    let sw = 22.0;
    for z in [PH + 11.6, PH + 19.4] {
        ins.push(shelf(z, sw, 3.0).translate(-20.4, inn[3] - (SD - WT), 0.0));
        let n = cfg.choose(9, 7);
        for i in 0..n {
            let x = -20.4 + (i as f64 - (n as f64 - 1.0) / 2.0) * (sw - 1.6) / n as f64;
            if i == 4 && z < PH + 15.0 {
                ins.push(horned_skull(cfg, x, 17.8, z - 0.1, cfg.pick(1.2, 1.35), 0.0, false));
            } else {
                ins.push(bottle(cfg, x, 17.8, z, rng.uniform(0.95, 1.12), rng.uniform(4.0, 5.4), rng.integers(0, 3) as f64));
            }
        }
    }
    for q in [-28.6, -22.4, -12.4] {
        ins.push(inner(&keg(cfg, 2.9, 3.0).translate(q, 0.0, PH + 3.1), "back", inn));
    }
    ins.push(inner(
        &union(
            &[
                vec![horned_mask(cfg, 0.9).translate(-20.4, 0.0, PH + 32.4)],
                [-1.0, 1.0]
                    .into_iter()
                    .map(|s| glaive(cfg, 17.0, s * 62.0, s).translate(-20.4 - s * 7.6, 0.0, PH + 28.4))
                    .collect::<Vec<_>>(),
            ]
            .concat(),
        ),
        "back",
        inn,
    ));
    // stools
    for x in [-27.0, -19.6, -12.2] {
        ins.push(lathe(
            cfg,
            &[[0.0, -0.3], [1.6, -0.3], [1.6, 0.4], [0.8, 1.2], [0.8, 4.4], [1.9, 5.4], [1.9, 6.2], [0.0, 6.2]],
            x,
            -0.4,
            PH,
            22,
        ));
    }
    // three booths: Large, back right; for Medium folk, front right; for imps, front left
    ins.extend([
        inner(&booth(cfg, 20.6, 9.4, 9.6, 27.0, 2, 2.2).translate(21.4, 0.0, PH), "back", inn),
        slab_table(cfg, 17.0, 5.2, 14.0).translate(21.4, 5.4, PH),
    ]);
    ins.extend([
        mug(cfg, 16.6, 5.4, PH + 13.95, 1.55, 30.0),
        horned_skull(cfg, 26.4, 5.6, PH + 13.9, 1.7, 20.0, true),
        lathe(cfg, &[[0.0, -0.1], [1.6, -0.1], [2.3, 0.6], [2.3, 1.0], [0.0, 1.0]], 21.6, 5.2, PH + 14.0, 24),
        bone(cfg, v(20.4, 4.6, PH + 15.4), v(22.9, 5.8, PH + 15.5), 0.6),
    ]);
    let bm = booth(cfg, 12.6, 4.6, 5.8, 13.4, 1, 1.7);
    ins.extend([
        bm.translate(25.5, -0.6, PH),
        bm.rotate(0.0, 0.0, 180.0).translate(25.5, inn[2], PH),
        slab_table(cfg, 11.0, 4.2, 9.0).translate(25.5, -8.9, PH),
    ]);
    ins.extend([
        mug(cfg, 22.4, -8.6, PH + 8.95, cfg.pick(0.95, 1.1), 90.0),
        mug(cfg, 28.4, -9.4, PH + 8.95, cfg.pick(0.95, 1.1), -60.0),
        bottle(cfg, 25.4, -8.8, PH + 9.0, 1.1, 4.8, 0.0),
    ]);
    ins.extend([
        inner(&booth(cfg, 7.6, 3.6, 3.8, 8.6, 0, 1.4).translate(-14.0, 0.0, PH), "left", inn),
        slab_table(cfg, 4.6, 4.6, 6.0).translate(-24.6, -13.0, PH),
        mug(cfg, -24.6, -13.2, PH + 5.95, 0.95, 120.0),
        imp(cfg, -30.0, -13.0, PH + 3.7, 90.0, 0.0, 0.85),
    ]);
    // notice wall and the rest of the walls
    ins.push(inner(&notice_wall(cfg).translate(-5.6, 0.0, PH + 10.4), "left", inn));
    for (f, u_) in [("right", 0.0), ("front", -11.4), ("front", 11.4), ("back", 7.6)] {
        ins.push(inner(&torch(cfg, PH + 24.0).translate(u_, 0.0, 0.0), f, inn));
    }
    for (f, q) in [
        ("back", [2.4, PH + 10.6, 0.0, 1.0, 4.0]),
        ("front", [20.4, PH + 25.0, 0.0, 0.9, 5.0]),
        ("left", [-15.0, PH + 16.0, 1.0, 0.8, -4.0]),
        ("right", [17.0, PH + 20.0, 0.0, 0.9, 4.0]),
        ("front", [-14.4, PH + 9.6, 1.0, 0.9, -4.0]),
        ("front", [13.8, PH + 13.4, 0.0, 0.9, 5.0]),
    ] {
        ins.push(inner(&soul_face(cfg, q[0], q[1], q[2] as i64, q[3], q[4]), f, inn));
    }
    ins.push(inner(&keg(cfg, 3.2, 3.4).translate(14.0, 0.0, PH + 3.2), "front", inn));
    ins.extend([
        inner(&horned_mask(cfg, 1.0).translate(21.4, 0.0, PH + 33.6), "back", inn),
        inner(&life_shield(cfg, -25.6, PH + 26.6, 3, 3.4), "front", inn),
        inner(&life_shield(cfg, 0.0, PH + 33.6, 0, 2.6), "right", inn),
    ]);
    let base = &union(&[vec![diff(&union(&[m, add].concat()), &cut)], ins].concat()) ^ &lim;
    // roof: hip with a spined ridge, the bar's smokestack behind and a dormer on each long side
    let rd = [-15.0, 15.0, yc - 2.4, yc + 2.4];
    let [roof, core] = hip_cover(cfg, r, inn, zw, 20.0, rd, &mut rng, 6, 1.7, 1.7, [vec![-24.0, -9.0, 9.0, 24.0], vec![yc]]);
    let zr = zw + 23.0;
    let mut x = vec![frustum(&[-15.4, 15.4, yc - 2.8, yc + 2.8], zr - 1.0, &[-14.8, 14.8, yc - 1.2, yc + 1.2], zr + 1.2)];
    for [q, h] in [[-10.0, 4.4], [-6.0, 6.4], [-2.0, 4.4], [2.0, 6.4], [6.0, 4.4], [10.0, 6.4]] {
        x.push(horn(
            cfg,
            &[v(q, yc, zr + 0.6), v(q + 0.4, yc, zr + 0.6 + h * 0.5), v(q - 0.3, yc, zr + 0.6 + h)],
            1.15,
            tip(cfg),
            0,
            12,
            1.0,
        ));
    }
    for s in [-1.0, 1.0] {
        x.push(horn(
            cfg,
            &[v(s * 13.4, yc, zr), v(s * 17.4, yc, zr + 2.2), v(s * 18.6, yc, zr + 6.4), v(s * 16.4, yc, zr + 10.8)],
            1.7,
            tip(cfg),
            4,
            14,
            1.0,
        ));
    }
    x.extend([
        forge_stack(cfg, -17.0, yc + 10.4, zw + 7.0, zw + 31.0, 3.6, &mut rng),
        steam(cfg, -17.0, yc + 10.4, zw + 29.0, 15.0, &mut rng),
    ]);
    for a in [0.0, 180.0] {
        let g = diff(
            &union(&[
                pointed_shape(cfg, 0.0, zw + 5.4, 7.4, 12.0, -19.6, -4.0, 1.4, None),
                hull_points(&{
                    let mut list = Vec::new();
                    for q in [-5.8, 5.8] {
                        for [y, z] in [[-20.1, zw + 4.8], [-20.1, zw + 6.2], [-8.0, zw + 4.8], [-8.0, zw + 6.2]] {
                            list.push(v(q, y, z));
                        }
                    }
                    list
                }),
            ]),
            &[pointed_shape(cfg, 0.0, zw + 6.3, 7.0, 10.8, -30.0, -18.2, 0.0, None)],
        );
        let g = union(
            &[
                vec![
                    g,
                    &mug(cfg, 0.0, 0.0, 0.0, 1.9, 0.0).translate(-0.7, -18.2, zw + 6.2)
                        ^ &bx(-9.0, 9.0, -19.9, -10.0, 0.0, 200.0),
                ],
                [-1.0, 1.0]
                    .into_iter()
                    .map(|s| {
                        horn(
                            cfg,
                            &[v(s * 4.6, -18.0, zw + 11.4), v(s * 7.4, -18.4, zw + 12.6), v(s * 6.4, -18.2, zw + 17.4)],
                            1.2,
                            tip(cfg),
                            0,
                            12,
                            1.0,
                        )
                    })
                    .collect::<Vec<_>>(),
            ]
            .concat(),
        );
        x.push(turn(&g.translate(0.0, -1.2, 0.0), 0.0, 0.0, a).translate(0.0, yc, 0.0));
    }
    let roof = &diff(&union(&[vec![roof], x].concat()), &[core]) ^ &(&lim ^ &bx(-99.0, 99.0, -99.0, 99.0, zw - 1.7, 200.0));
    Ok(Built { pieces: vec![("base", base), ("roof", roof)], info: Vec::new() })
}

/// Hanging sign (face-local, 12 mm wide, plate 1.6 mm thick at y): two claw brackets, a beam, two chains and a round plate with
/// the tavern's own device: a horned tankard that boils over, over three drops of brimstone. Its beam is at z = 0.
fn tavern_sign(cfg: &Cfg, y: f64) -> Manifold {
    let mut m: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        m.extend([
            bx(s * 5.0 - 1.1, s * 5.0 + 1.1, -1.0, 0.4, -4.6, 1.6),
            chain(&[v(s * 5.0, 0.2, -4.0), v(s * 5.0, y * 0.75, -2.2), v(s * 5.0, y, 0.0)], &[0.75], 12),
            ball(cfg, s * 5.0, -1.0, 0.8, 0.62, [1.0, 1.0, 1.0], 10),
        ]);
        m.push(horn(cfg, &[v(s * 6.0, y, 0.0), v(s * 7.6, y, 0.5), v(s * 7.2, y, 3.4)], 0.95, tip(cfg), 0, 12, 1.0));
        for i in 0..3 {
            m.push(ball(
                cfg,
                s * 3.4,
                y,
                -1.0 - 1.25 * i as f64,
                0.9,
                if i % 2 != 0 { [0.7, 0.85, 1.05] } else { [1.0, 0.8, 1.0] },
                12,
            ));
        }
    }
    m.push(cyl_x(y, 0.0, 0.9, -6.4, 6.4, 14));
    let zc = -9.4;
    m.extend([
        cyl_y(0.0, zc, 6.2, y - 0.8, y + 0.8, 40),
        &cyl_y(0.0, zc, 6.2, y - 1.4, y + 0.8, 40) - &cyl_y(0.0, zc, 6.2 - cfg.pick(0.9, 1.1), y - 3.0, y + 3.0, 40),
    ]);
    for s in [-1.0, 1.0] {
        m.push(bx(s * 3.4 - 0.8, s * 3.4 + 0.8, y - 0.8, y + 0.8, zc + 3.0, -3.0));
    }
    let y1 = y - 0.7;
    let mut d = vec![
        hull_points(&{
            let mut list = Vec::new();
            for s in [-1.0, 1.0] {
                for b in [y1 - 0.9, y1 + 0.3] {
                    for [a, c] in [[1.9, -2.6], [1.6, 0.8]] {
                        list.push(v(s * a, b, zc + c));
                    }
                }
            }
            list
        }),
        bx(-2.2, 2.2, y1 - 1.1, y1 + 0.3, zc - 3.0, zc - 2.0),
        bx(-2.0, 2.0, y1 - 1.1, y1 + 0.3, zc + 0.4, zc + 1.4),
    ];
    for s in [-1.0, 1.0] {
        d.push(horn(
            cfg,
            &[v(s * 1.4, y1 - 0.2, zc - 0.6), v(s * 3.4, y1 - 0.2, zc - 0.4), v(s * 3.7, y1 - 0.2, zc + 2.4)],
            0.8,
            tip(cfg),
            0,
            12,
            1.0,
        ));
    }
    for [q, h] in [[-1.1, 2.4], [0.0, 3.7], [1.1, 2.4]] {
        d.push(horn(
            cfg,
            &[v(q, y1 - 0.2, zc + 1.0), v(q * 1.4 + 0.3, y1 - 0.2, zc + 1.0 + h * 0.5), v(q * 1.1, y1 - 0.2, zc + 1.0 + h)],
            0.75,
            tip(cfg),
            0,
            12,
            1.0,
        ));
    }
    for q in [-1.7, 0.0, 1.7] {
        d.push(ball(cfg, q, y1 - 0.1, zc - 4.0 - (if q == 0.0 { 0.4 } else { 0.0 }), 0.62, [1.0, 0.9, 1.2], 10));
    }
    union(&[m, d].concat())
}

/// Bounty bill pinned to a board (face-local, foot at z = 0): curled sheet, a sketched head, a line of letters, a nail.
fn bounty(cfg: &Cfg, w: f64, h: f64, k: f64) -> Manifold {
    let mut m = vec![
        hull_points(&{
            let mut list = Vec::new();
            for s in [-1.0, 1.0] {
                for [y, z] in [[0.3, 0.0], [-0.9, 0.0], [0.3, h], [-0.6, h]] {
                    list.push(v(s * w / 2.0, y, z));
                }
            }
            list
        }),
        cyl_x(-0.7, 0.1, 0.62, -w / 2.0, w / 2.0, 12),
    ];
    let g = cfg.pick(1.5, 2.2);
    let n = (((w - 0.5) / (g + 0.35)) as i64).max(1);
    for i in 0..n {
        m.push(glyph(cfg, (k + 3.0 * i as f64) as usize, g, g, -1.4, -0.5, Some(cfg.pick(0.6, 0.95))).translate(
            (i as f64 - (n as f64 - 1.0) / 2.0) * (g + 0.35),
            0.0,
            0.9,
        ));
    }
    let z = (h + g + 1.0) / 2.0 + 0.2;
    let q = (w * 0.3).min((h - g - 1.6) * 0.42);
    m.push(ball(cfg, 0.0, -0.7, z, q, [0.85, 0.45, 1.0], 16));
    for s in [-1.0, 1.0] {
        m.push(horn(
            cfg,
            &[v(s * q * 0.6, -0.8, z + q * 0.5), v(s * q * 1.2, -0.8, z + q * 0.9), v(s * q * 1.0, -0.8, z + q * 1.5)],
            0.5,
            tip(cfg),
            0,
            10,
            1.0,
        ));
    }
    let m = vec![diff(
        &union(&m),
        &(if !cfg.fdm {
            [-1.0, 1.0]
                .into_iter()
                .map(|s| ball(cfg, s * q * 0.35, -0.7 - q * 0.42, z + 0.1, (q * 0.2).max(0.3), [1.0, 1.0, 1.0], 8))
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        }),
    )];
    union(&[m, vec![ball(cfg, 0.0, -0.7, h - 0.5, 0.6, [1.0, 1.0, 1.0], 10)]].concat())
}

/// Tankard 3 mm tall at s = 1, its handle towards +x.
fn mug(cfg: &Cfg, x: f64, y: f64, z: f64, s: f64, ang: f64) -> Manifold {
    let t = (0.42 * s).max(cfg.pick(0.35, 0.52));
    let mut m = vec![
        lathe(
            cfg,
            &[[0.0, -0.1], [1.05 * s, -0.1], [0.9 * s, 0.6 * s], [0.9 * s, 2.2 * s], [1.05 * s, 2.7 * s], [0.0, 2.7 * s]],
            0.0,
            0.0,
            0.0,
            20,
        ),
        ball(cfg, 0.0, 0.0, 2.7 * s, 0.95 * s, [1.0, 1.0, 0.55], 14),
    ];
    m.push(chain(
        &[v(0.7 * s, 0.0, 2.2 * s), v(1.9 * s, 0.0, 2.0 * s), v(1.9 * s, 0.0, 0.9 * s), v(0.7 * s, 0.0, 0.6 * s)],
        &[t],
        10,
    ));
    union(&m).rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Keg end on a face (face-local, centerd on (0, 0)), d proud: hoops, boards, a tap.
fn keg(cfg: &Cfg, r: f64, d_: f64) -> Manifold {
    let g = cfg.pick(0.35, 0.5);
    let mut m = vec![diff(
        &cyl_y(0.0, 0.0, r - 0.5, -d_ + 0.5, 0.4, 32),
        &(if r > 2.4 {
            [-r * 0.4, 0.0, r * 0.4]
                .into_iter()
                .map(|q| bx(q - g / 2.0, q + g / 2.0, -d_ - 1.0, -d_ + 0.8, -r, r))
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        }),
    )];
    m.extend([
        &cyl_y(0.0, 0.0, r, -d_, -d_ + 1.2, 32) - &cyl_y(0.0, 0.0, r - cfg.pick(0.8, 1.1), -d_ - 1.0, -d_ + 3.0, 32),
        cyl_y(0.0, 0.0, r + 0.1, -d_ * 0.45, 0.4, 32),
    ]);
    union(
        &[
            m,
            vec![
                cyl_y(0.0, -r * 0.35, 0.75, -d_ - 1.2, -d_ + 1.0, 12),
                bx(-0.6, 0.6, -d_ - 1.2, -d_ + 0.8, -r * 0.35, -r * 0.35 + 1.6),
            ],
        ]
        .concat(),
    )
}

/// Bar heated by lava: solid counter along x with its front at y0; barred fire vents and claws in the front, a kerbed lava channel
/// along the back half of its top, fed from a devil's mouth in the left wall (`lava_spout`), a cauldron and a grill plate over
/// the channel, tankards on the free half. Global position, foot at PH.
fn lava_bar(cfg: &Cfg, rng: &mut Rng, x0: f64, x1: f64, y0: f64, y1: f64, h: f64) -> (Manifold, Manifold, [f64; 4]) {
    let zt = PH + h;
    let (yc0, yc1) = (y0 + 2.9, y1 - 0.9);
    let (m, mut cut) = (
        vec![
            bx(x0, x1, y0 + 0.6, y1 - 0.2, PH - 0.5, zt - 1.0),
            frustum(&[x0, x1 - 0.2, y0 + 0.6, y1 - 0.2], zt - 2.0, &[x0, x1 + 0.4, y0, y1], zt - 1.3),
            bx(x0, x1 + 0.4, y0, y1, zt - 1.31, zt),
        ],
        Vec::new(),
    );
    let ch = rect(x0 + 0.1, x1 - 1.4, yc0, yc1);
    cut.push(extrude(&ch, zt - 0.8, zt + 2.0));
    let mut ins = vec![lava_pool(&ch, zt - 0.5, rng, zt - 2.5)];
    let n = 4;
    let p = (x1 - x0 - 1.0) / n as f64;
    for i in 0..n {
        let [s, c] = fire_grate(cfg, 0.0, PH + 2.0, 3.4, 5.6, rng);
        let at_ = [x0 + 0.5 + p * (i as f64 + 0.5), y0 + 0.6, 0.0];
        ins.push(at(&s, V3(at_)));
        cut.push(at(&c, V3(at_)));
    }
    for i in 1..n + 1 {
        let x = x0 + 0.5 + p * i as f64 - (if i == n { 0.3 } else { 0.0 });
        ins.push(horn(
            cfg,
            &[v(x, y0 + 0.4, PH - 0.4), v(x, y0 - 0.4, PH + 2.6), v(x, y0 + 0.4, PH + 5.4), v(x, y0 + 0.2, zt - 1.2)],
            0.95,
            0.8,
            0,
            12,
            1.0,
        ));
    }
    // cauldron on two bars, grill plate with skewers, smoke
    let yc = (yc0 + yc1) / 2.0;
    let r = cfg.pick(0.55, 0.65);
    let (xa, xb) = (x0 + 7.6, x0 + 13.6);
    for q in [-1.4, 1.4] {
        ins.push(rod(v(xa + q, yc0 - 0.6, zt + 0.3), v(xa + q, yc1 + 0.6, zt + 0.3), r + 0.1, 12));
    }
    ins.push(lathe(
        cfg,
        &[[0.0, -0.2], [1.3, -0.2], [2.3, 1.2], [2.4, 2.4], [1.9, 3.4], [2.3, 3.9], [2.3, 4.3], [0.0, 4.3]],
        xa,
        yc,
        zt + 0.4,
        28,
    ));
    for [a, b, q] in [[0.8, 0.4, 0.85], [-0.7, 0.7, 0.75], [-0.2, -0.8, 0.8]] {
        ins.push(ball(cfg, xa + a, yc + b, zt + 4.6, q, [1.0, 1.0, 1.0], 12));
    }
    ins.push(rod(v(xa + 0.6, yc - 0.4, zt + 4.0), v(xa + 2.3, yc + 0.7, zt + 7.6), r, 12));
    ins.push(bx(xb - 2.6, xb + 2.6, yc0 - 0.5, yc1 + 0.5, zt - 0.6, zt + 0.7));
    for q in [-1.6, 0.0, 1.6] {
        ins.push(cyl_y(xb + q, zt + 1.1, 0.75, yc0 - 0.2, yc1 + 0.2, 12));
    }
    // tankards, a coin heap and a skull bowl on the free half
    for [a, q] in [[4.0, 200.0], [12.4, -30.0], [15.6, 150.0], [21.6, 20.0]] {
        ins.push(mug(cfg, x0 + a, y0 + 1.35, zt - 0.05, cfg.pick(0.95, 1.1), q));
    }
    ins.extend([
        ball(cfg, x0 + 8.0, y0 + 1.3, zt, 1.0, [1.2, 1.0, 0.7], 12),
        ball(cfg, x0 + 9.2, y0 + 1.5, zt, 0.7, [1.0, 1.0, 1.0], 10),
    ]);
    ins.push(turn(&mark(cfg, 3, 2.7, -0.7, 0.3, true, None), x1, (y0 + y1) / 2.0, 90.0).translate(0.0, 0.0, PH + 4.6));
    (diff(&union(&m), &cut), union(&ins), [xa, xb, yc, zt])
}

/// Devil's mask on a wall (face-local) that spits a rope of lava down to z - drop.
fn lava_spout(cfg: &Cfg, z: f64, drop: f64) -> Manifold {
    let mut m = vec![horned_mask(cfg, 1.0).translate(0.0, 0.0, z), cyl_y(0.0, z, 4.6, -0.8, 0.4, 8)];
    m.extend([
        chain(
            &[v(0.0, -1.0, z - 3.2), v(0.0, -2.7, z - 4.4), v(0.0, -3.0, z - 6.5), v(0.0, -3.0, z - drop - 0.6)],
            &[0.9, 0.95, 0.9, 1.3],
            14,
        ),
        ball(cfg, 0.0, -3.0, z - drop, 1.7, [1.0, 1.0, 0.5], 16),
    ]);
    union(&m)
}

/// High-backed bench (face-local: back at y = 0, seat towards -y), foot at z = 0: tufted back and cushion between two claw-footed
/// cheeks that end in horns. w: width over the cheeks, d: depth, hs and hb: heights of the seat and the back.
fn booth(cfg: &Cfg, w: f64, d: f64, hs: f64, hb: f64, k: usize, t: f64) -> Manifold {
    let a = w / 2.0;
    let c = cfg.pick(1.3, 1.5);
    let mut m = vec![bx(-a, a, -d, 0.3, -0.3, hs - 1.0), bx(-a, a, -t, 0.3, 0.0, hb), cyl_x(-t * 0.55, hb, t * 0.75, -a, a, 18)];
    m.push(hull_points(&{
        let mut list = Vec::new();
        for s in [-1.0, 1.0] {
            for [y, z] in [[-d - 0.3, hs - 1.4], [-d - 0.3, hs - 0.5], [-d + 0.3, hs], [-t, hs], [-t, hs - 1.4]] {
                list.push(v(s * (a - c), y, z));
            }
        }
        list
    }));
    for s in [-1.0, 1.0] {
        let x = s * (a - c / 2.0);
        m.push(hull_points(&{
            let mut list = Vec::new();
            for i in [-1.0, 1.0] {
                for [y, z] in
                    [[-d - 0.4, -0.3], [0.3, -0.3], [-d - 0.4, hs + hs * 0.35], [-t - 0.4, hs + (hb - hs) * 0.62], [0.3, hb]]
                {
                    list.push(v(x + i * c / 2.0, y, z));
                }
            }
            list
        }));
        m.extend([
            horn(
                cfg,
                &[v(x, -d - 0.1, hs * 1.3 - 1.0), v(x, -d - 0.7, hs * 1.3 + 1.2), v(x, -d + 0.7, hs * 1.3 + 3.0)],
                c * 0.72,
                tip(cfg),
                0,
                12,
                1.0,
            ),
            ball(cfg, x, -d - 0.3, 0.5, c * 0.8, [1.0, 1.3, 1.0], 12),
        ]);
        m.push(horn(
            cfg,
            &[v(x, -0.6, hb - 0.4), v(x + s * 0.3, -0.8, hb + w * 0.12), v(x - s * 1.0, -0.7, hb + w * 0.26)],
            c * 0.75,
            tip(cfg),
            0,
            12,
            1.0,
        ));
    }
    // tufts: diamonds between buttons
    let pw = cfg.pick(3.2, 3.8);
    let n = (((w - 2.0 * c) / pw) as i64).max(2);
    let mut q = (w - 2.0 * c) / n as f64;
    let nz = (((hb - hs - 1.0) / pw) as i64).max(1);
    let qz = (hb - hs - 0.6) / nz as f64;
    for i in 0..n {
        for j in 0..nz {
            m.push(ball(
                cfg,
                -a + c + q * (i as f64 + 0.5),
                -t,
                hs + 0.4 + qz * (j as f64 + 0.5),
                1.0,
                [q * 0.49, 0.75, qz * 0.49],
                14,
            ));
        }
    }
    let f = -d + 0.2;
    // iron marks on the outer sides
    if hs > 5.0 {
        q = (d * 0.32).min(2.8);
        for s in [-1.0, 1.0] {
            m.push(turn(&mark(cfg, k + 1, q, -a - 0.7, -a + 0.3, true, None), 0.0, 0.0, 90.0 * s).translate(
                0.0,
                -d * 0.52,
                hs * 0.62,
            ));
        }
    }
    if hs > 5.0 {
        m.push(mark(cfg, k, (hs * 0.32).min(2.6), f - 1.0, f + 0.3, false, None).translate(0.0, 0.0, hs * 0.44));
    }
    union(&m)
}

/// Stone table with a beveled top on a clawed pedestal; middle of the foot at the origin.
fn slab_table(cfg: &Cfg, w: f64, d: f64, h: f64) -> Manifold {
    let (a, b) = (w / 2.0, d / 2.0);
    let mut m =
        vec![frustum(&[-a + 0.7, a - 0.7, -b + 0.7, b - 0.7], h - 1.6, &[-a, a, -b, b], h - 0.9), bx(-a, a, -b, b, h - 0.91, h)];
    let p = lathe(
        cfg,
        &[[0.0, -0.3], [2.3, -0.3], [2.3, 0.6], [1.2, 2.2], [1.2, h - 3.4], [2.3, h - 1.5], [0.0, h - 1.5]],
        0.0,
        0.0,
        0.0,
        20,
    );
    let u_ = if w > 9.0 { a - 3.2 } else { 0.0 };
    for s in if u_ != 0.0 { vec![-1.0, 1.0] } else { vec![0.0] } {
        m.push(p.scale(1.0, ((b - 0.2) / 2.3).min(1.0), 1.0).translate(s * u_, 0.0, 0.0));
    }
    union(&m)
}

/// Notice wall (face-local, 13 x 21 mm, foot at z = 0): plank board in a horned iron frame, four bills, a dagger through one.
fn notice_wall(cfg: &Cfg) -> Manifold {
    let (w, h) = (6.5, 21.0);
    let mut m = vec![diff(
        &bx(-w, w, -1.2, 0.4, 0.0, h),
        &(if !cfg.fdm {
            arange(3.0, h, 3.0).into_iter().map(|z| bx(-w, w, -2.0, -0.9, z - 0.15, z + 0.15)).collect::<Vec<_>>()
        } else {
            Vec::new()
        }),
    )];
    for z in [-0.4, h - 0.6] {
        m.push(bx(-w - 0.6, w + 0.6, -2.0, 0.4, z, z + 1.3));
    }
    for s in [-1.0, 1.0] {
        m.push(bx(s * w - 0.65, s * w + 0.65, -2.0, 0.4, -0.4, h + 0.6));
    }
    for s in [-1.0, 1.0] {
        m.push(horn(
            cfg,
            &[v(s * w, -1.0, h), v(s * (w + 0.9), -1.3, h + 2.4), v(s * (w - 0.8), -1.1, h + 5.0)],
            1.1,
            tip(cfg),
            0,
            12,
            1.0,
        ));
    }
    m.push(horned_skull(cfg, 0.0, -0.8, h + 0.3, 1.6, 0.0, true));
    for s in [-1.0, 1.0] {
        for z in [0.3, 7.0, 13.6, h] {
            m.push(ball(cfg, s * w, -2.0, z, 0.62, [1.0, 1.0, 1.0], 10));
        }
    }
    for [u_, z, a, b, k, t] in [
        [-3.4, 10.8, 5.0, 8.4, 0.0, 4.0],
        [2.9, 11.6, 5.4, 7.6, 5.0, -5.0],
        [-3.6, 1.6, 4.6, 8.0, 2.0, -3.0],
        [3.1, 1.6, 5.0, 8.6, 7.0, 3.0],
    ] {
        m.push(bounty(cfg, a, b, k).rotate(0.0, t, 0.0).translate(u_, -1.0, z));
    }
    // dagger
    m.extend([
        rod(v(3.0, -2.2, 6.4), v(3.4, -4.4, 7.4), cfg.pick(0.55, 0.7), 12),
        rod(v(2.0, -2.6, 6.9), v(4.2, -2.6, 6.3), cfg.pick(0.45, 0.6), 10),
        ball(cfg, 3.45, -4.6, 7.5, 0.8, [1.0, 1.0, 1.0], 12),
    ]);
    union(&m)
}

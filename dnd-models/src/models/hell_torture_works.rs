//! Hall of Torment (#238), 2x2. Pieces: base, roof. A forecourt with two gibbets lies before the door.
use crate::geom::{v, V3};
use crate::kits::infernal::{
    basalt_face, bones, claw, edge_irons, flame, frieze, glyph, hip_cover, hook, horned_mask, inner, iron_chain, lava_plate, maw,
    outer, slab_floor, slit, soul_face, tip, tool_board, torch, wall_joints, wraith, ZG,
};
use crate::kits::underdark::{ball, frustum, inset, lathe, seat_hole, shackles, turn};
use crate::kits::village::{
    arange, bx, chain, cyl, cyl_x, cyl_y, diff, face_mut, face_ops, hull, hull_points, minmax, rod, union,
};
use crate::kits::village_props::skull;
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(238);
    let zw = 45.0;
    let r = [-22.2, 22.2, -15.4, 22.3];
    // (-19.2, 19.2, -12.4, 19.3)
    let inn = inset(r, 3.0);
    let lim = bx(-25.2, 25.2, -25.2, 25.2, 0.0, 200.0);
    let m = vec![
        lava_plate(cfg, 25.2, 25.2, &mut rng, 5.6, &bx(r[0], r[1], r[2], r[3], 0.0, 9.0)),
        bx(r[0], r[1], r[2], r[3], 0.0, zw),
    ];
    let (dw, dh) = (13.0, 33.6);
    let mut cut = [
        seat_hole(inn, ZG, zw, 1.7),
        vec![
            slab_floor(cfg, inn, &mut rng, 0x168efaff174),
            wall_joints(cfg, inn, ZG, zw - 2.5, &mut rng, ["front", "back", "left", "right"], 5.0),
        ],
    ]
    .concat();
    let [dr, dc] = maw(cfg, dw, dh, 3.0, 0.6, 3.4, false, 0.0);
    let (mut ins, mut add, mut tex) = (vec![outer(&dr, "front", r)], Vec::new(), Vec::new());
    cut.push(outer(&dc, "front", r));
    let mut fc = vec![
        ("front", vec![pointed_shape(cfg, 0.0, ZG - 1.0, dw, dh + 1.0, -9.0, 9.0, 2.6, None)]),
        ("back", Vec::new()),
        ("left", Vec::new()),
        ("right", Vec::new()),
    ];
    for (f, u_, z0, w, h) in [
        ("back", -14.0, 19.0, 4.0, 14.0),
        ("back", 14.0, 19.0, 4.0, 14.0),
        ("left", 10.0, 21.0, 4.0, 13.0),
        ("left", -10.0, 21.0, 4.0, 13.0),
        ("right", -10.0, 21.0, 4.0, 13.0),
        ("right", 10.0, 21.0, 4.0, 13.0),
    ] {
        let [a, c] = slit(cfg, u_, z0, w, h, 3.0);
        ins.push(outer(&a, f, r));
        cut.push(outer(&c, f, r));
        face_mut(&mut fc, f).extend([
            pointed_shape(cfg, u_, z0, w, h, -9.0, 9.0, 2.2, None),
            bx(u_ - w / 2.0 - 1.7, u_ + w / 2.0 + 1.7, -9.0, 9.0, z0 - 3.0, z0 + 0.1),
        ]);
    }
    // back wall: a great wheel of torment in relief, the sign of the house
    let mut wh =
        vec![&cyl_y(0.0, 24.0, 7.4, -1.5, 0.5, 56) - &cyl_y(0.0, 24.0, 5.8, -9.0, 9.0, 48), cyl_y(0.0, 24.0, 1.9, -2.0, 0.5, 24)];
    for k in 0..8 {
        wh.push(bx(-0.75, 0.75, -1.1, 0.5, 0.0, 6.6).rotate(0.0, 45.0 * k as f64, 0.0).translate(0.0, 0.0, 24.0));
    }
    for a in arange(0.0, 8.0, 1.0).into_iter().map(|x| x * PI).map(|x| x / 4.0).map(|x| x + (PI / 8.0)) {
        wh.push(hook(
            cfg,
            &[
                v(7.0 * a.sin(), -0.6, 24.0 + 7.0 * a.cos()),
                v(8.6 * (a + 0.05).sin(), -1.4, 24.0 + 8.6 * (a + 0.05).cos()),
                v(9.6 * (a + 0.28).sin(), -0.9, 24.0 + 9.6 * (a + 0.28).cos()),
            ],
            1.0,
            tip(cfg),
            6,
            10,
        ));
    }
    add.push(outer(&union(&wh), "back", r));
    face_mut(&mut fc, "back").push(cyl_y(0.0, 24.0, 7.0, -9.0, 9.0, 48));
    let souls = vec![
        (
            "front",
            vec![
                [-13.8, 10.0, 0.0, 1.0, 6.0],
                [14.2, 11.0, 0.0, 1.0, -8.0],
                [-14.6, 31.0, 2.0, 0.95, 5.0],
                [13.6, 30.0, 0.0, 1.0, 8.0],
            ],
        ),
        ("back", vec![[-13.6, 9.0, 1.0, 1.0, -5.0], [13.8, 9.2, 1.0, 1.0, 5.0], [0.0, 9.6, 0.0, 1.1, 0.0]]),
        ("left", vec![[10.0, 10.6, 1.0, 1.0, 5.0], [-10.4, 10.0, 2.0, 1.0, -6.0]]),
        ("right", vec![[-10.0, 10.4, 1.0, 1.0, -5.0], [10.4, 10.0, 0.0, 1.0, 7.0]]),
    ];
    for (i, &(f, ref fs)) in souls.iter().enumerate() {
        let l = if matches!(f, "front" | "back") { r[1] - r[0] } else { r[3] - r[2] };
        tex.push(outer(
            &basalt_face(cfg, l, ZG, zw - 7.0, &mut rng, [2.8, 4.4], [6.0, 13.0], [0.15, 0.8], face_ops(&fc, f)),
            f,
            r,
        ));
        for q in fs.iter().copied() {
            add.push(outer(&soul_face(cfg, q[0], q[1], q[2] as i64, q[3], q[4]), f, r));
        }
        add.push(outer(&frieze(cfg, l, zw - 6.65, 4.0 * i as f64 + 2.0, 3.6, 5.2, 0.6), f, r));
    }
    for f in ["left", "right"] {
        add.push(outer(&claw(cfg, 38.0, 2.1, 2.1, 1.0), f, r));
    }
    add.push(edge_irons(cfg, r, ZG - 0.3, zw - 0.02, 0.9));
    ins.push(outer(&horned_mask(cfg, 0.86).translate(0.0, -1.2, ZG + dh + 2.6), "front", r));
    // instruments, set round a clear disc for a 25 mm base
    ins.extend([
        rack(cfg, -15.0, 3.8, 0.0),
        inner(&torment_wheel(cfg, 7.2), "back", inn).translate(-2.6, 0.0, 0.0),
        iron_maiden(cfg, 13.4, 13.6, -38.0),
        fire_basket(cfg, 15.6, -8.6, &mut rng, 6.6),
    ]);
    ins.push(inner(&tool_board(cfg, 17.0, ZG + 22.0).translate(0.4, 0.0, 0.0), "left", inn));
    ins.extend([
        shackles(cfg, inn[1], 1.0, 17.0, 6.0, -90.0),
        inner(&torch(cfg, ZG + 23.0).translate(13.6, 0.0, 0.0), "front", inn),
        inner(&torch(cfg, ZG + 23.0).translate(-13.6, 0.0, 0.0), "front", inn),
    ]);
    ins.extend([
        inner(&soul_face(cfg, -15.0, 10.4, 0, 0.9, 0.0), "front", inn),
        inner(&soul_face(cfg, 12.0, 29.0, 1, 0.9, 5.0), "back", inn),
        inner(&soul_face(cfg, -15.6, 10.0, 2, 0.9, 5.0), "back", inn),
        inner(&soul_face(cfg, 2.0, 32.0, 1, 0.9, -4.0), "right", inn),
        inner(&soul_face(cfg, 3.0, 33.0, 0, 0.9, 4.0), "back", inn),
    ]);
    // cage on a claw arm inside
    let (cx, cy, zc) = (14.0, 2.6, ZG + 15.6);
    ins.extend([
        hook(
            cfg,
            &[
                v(inn[1] + 0.8, cy, zc + 10.0),
                v(inn[1] - 1.8, cy, zc + 22.6),
                v(cx - 0.6, cy, zc + 17.4),
                v(cx - 0.4, cy, zc + 14.0),
            ],
            1.7,
            0.95,
            12,
            12,
        ),
        hung_cage(cfg, cx, cy, zc, 11.4, 3.5, &wraith(cfg, 0.0, 0.0, -60.0, 2.0, 0.7, 1.0)),
    ]);
    // gibbets in the forecourt
    for s in [-1.0, 1.0] {
        let (px, py, gx, gy, zt) = (s * 22.8, -22.4, s * 15.8, -20.7, 36.0);
        ins.extend([
            bx(px - 1.3, px + 1.3, py - 1.3, py + 1.3, 1.0, zt + 2.0),
            hull_points(&{
                let mut list = Vec::new();
                for a in [-1.0, 1.0] {
                    for b in [-1.0, 1.0] {
                        for [k, z] in [[2.3, 1.0], [2.3, ZG + 1.2], [1.3, ZG + 4.4]] {
                            list.push(v(px + a * k, py + b * k, z));
                        }
                    }
                }
                list
            }),
            hook(
                cfg,
                &[v(px, py, zt + 1.0), v(px + s * 0.6, py, zt + 5.0), v(px - s * 1.6, py, zt + 9.0)],
                1.45,
                tip(cfg),
                9,
                12,
            ),
        ]);
        ins.push(hull_points(
            &[
                {
                    let mut list = Vec::new();
                    for b in [0.0] {
                        for [a, _] in [[0.4, 0.0]] {
                            for q in [-1.0, 1.0] {
                                for z in [zt - 1.1, zt + 1.1] {
                                    list.push(v(px - s * a, py + b * 0.0 + q, z));
                                }
                            }
                        }
                    }
                    list
                },
                {
                    let mut list = Vec::new();
                    for q in [-1.0, 1.0] {
                        for z in [zt - 1.0, zt + 0.8] {
                            list.push(v(gx - s * 1.2, gy + q, z));
                        }
                    }
                    list
                },
            ]
            .concat(),
        ));
        ins.extend([
            chain(&[v(px - s * 0.6, py, zt - 6.6), v(px - s * 5.2, py + 1.2, zt - 0.8)], &[0.95], 12),
            hook(
                cfg,
                &[v(gx - s * 0.8, gy, zt), v(gx - s * 3.0, gy, zt + 0.6), v(gx - s * 2.6, gy, zt + 4.4)],
                1.05,
                tip(cfg),
                7,
                12,
            ),
        ]);
        ins.push(hung_cage(
            cfg,
            gx,
            gy,
            19.0,
            11.4,
            3.4,
            &(if s < 0.0 {
                wraith(cfg, 0.0, 0.0, s * 20.0, 2.0, 0.7, 1.0)
            } else {
                union(&[skull(cfg, 0.0, -0.2, 2.6, 3.0, -15.0), chain(&[v(-1.6, 0.9, 1.3), v(1.6, 1.2, 1.3)], &[0.65], 12)])
            }),
        ));
        ins.push(cyl(gx, gy, 33.0, cfg.pick(0.6, 0.7), 2.4, 12));
    }
    ins.extend([bones(cfg, 16.0, -20.6, &mut rng, ZG + 0.1), ball(cfg, -16.0, -20.6, ZG, 1.8, [1.2, 0.9, 0.5], 16)]);
    let base = &union(&[vec![diff(&union(&[m, tex, add].concat()), &cut)], ins].concat()) ^ &lim;
    // roof with a smoke lantern and four hooded vents
    let yc = (r[2] + r[3]) / 2.0;
    let rd = [-5.4, 5.4, yc - 5.4, yc + 5.4];
    let [roof, core] = hip_cover(cfg, r, inn, zw, 21.0, rd, &mut rng, 5, 1.7, 1.7, [Vec::new(), Vec::new()]);
    let zt = zw + 24.0;
    let sq = |a: f64| [-a, a, yc - a, yc + a];
    let lan = vec![
        frustum(&sq(6.2), zt - 1.0, &sq(6.2), zt + 0.6),
        bx(sq(4.9)[0], sq(4.9)[1], sq(4.9)[2], sq(4.9)[3], zt - 1.0, zt + 10.0),
        frustum(&sq(4.9), zt + 9.0, &sq(6.6), zt + 10.7),
        frustum(&sq(6.6), zt + 10.69, &sq(6.6), zt + 11.9),
        frustum(&sq(6.0), zt + 11.8, &sq(0.9), zt + 20.0),
    ];
    let mut lcut = vec![frustum(&sq(3.3), zt - 6.0, &sq(3.3), zt + 7.4), frustum(&sq(3.3), zt + 7.39, &sq(0.3), zt + 11.2)];
    for a in [0.0, 90.0] {
        lcut.push(turn(&pointed_shape(cfg, 0.0, zt + 1.4, 5.0, 7.0, -9.0, 9.0, 0.0, None), 0.0, 0.0, a).translate(0.0, yc, 0.0));
    }
    let mut lx = vec![hook(cfg, &[v(0.0, yc, zt + 19.0), v(0.4, yc, zt + 24.0), v(-0.6, yc, zt + 28.0)], 1.3, tip(cfg), 8, 12)];
    for i in [-1.0, 1.0] {
        for j in [-1.0, 1.0] {
            lx.push(chain(&[v(i * 6.0, yc + j * 6.0, zt + 12.0), v(i * 0.8, yc + j * 0.8, zt + 20.0)], &[0.85], 12));
            for [a, b] in [[6.6, 1.9], [6.6, 4.4], [1.9, 6.6], [4.4, 6.6]] {
                lx.push(ball(cfg, i * a, yc + j * b, zt + 11.3, 0.7, [1.0, 1.0, 1.0], 10));
            }
            lx.push(hook(
                cfg,
                &[v(i * 5.4, yc + j * 5.4, zt + 11.0), v(i * 7.4, yc + j * 7.4, zt + 12.6), v(i * 5.8, yc + j * 5.8, zt + 18.0)],
                1.35,
                tip(cfg),
                9,
                12,
            ));
        }
    }
    for q in 0..4 {
        lx.push(
            turn(
                &glyph(cfg, (3 + 2 * q) as usize, 3.4, 4.0, -0.55, 0.5, None).rotate(-41.0, 0.0, 0.0).translate(
                    0.0,
                    -5.1,
                    zt + 13.2,
                ),
                0.0,
                0.0,
                90.0 * q as f64,
            )
            .translate(0.0, yc, 0.0),
        );
    }
    let br = cfg.pick(0.65, 0.75);
    for p in [[0.0, yc - 4.1], [0.0, yc + 4.1], [4.1, yc], [-4.1, yc]] {
        lx.push(cyl(p[0], p[1], zt + 1.0, br, 7.0, 12));
    }
    let (mut vent, mut vcut, mut vx) = (Vec::new(), Vec::new(), Vec::new());
    for [a, d_] in [[0.0, r[3] - yc], [180.0, r[3] - yc], [90.0, r[1]], [-90.0, r[1]]] {
        let zv = zw + 6.4;
        // front of the hood, on the slope
        let yv = -(d_ - 2.6);
        vent.push(
            turn(&pointed_shape(cfg, 0.0, zv - 3.0, 5.0, 12.4, yv, yv + 12.0, 1.7, None), 0.0, 0.0, a).translate(0.0, yc, 0.0),
        );
        vcut.push(
            turn(&pointed_shape(cfg, 0.0, zv + 0.6, 5.0, 8.8, yv - 5.0, yv + 12.0, 0.0, None), 0.0, 0.0, a)
                .translate(0.0, yc, 0.0),
        );
        let lv = [0.6, 3.9, 7.2]
            .into_iter()
            .map(|z| hull_rods([yv + 0.9, zv + z], [yv + 2.3, zv + z + 1.7], 3.1, cfg.pick(0.7, 0.85)))
            .collect::<Vec<_>>();
        vx.push(
            turn(&(&union(&lv) ^ &pointed_shape(cfg, 0.0, zv + 0.4, 5.0, 9.0, yv, yv + 5.0, 0.3, None)), 0.0, 0.0, a)
                .translate(0.0, yc, 0.0),
        );
        vx.push(
            turn(
                &union(
                    &[
                        [-1.0, 1.0]
                            .into_iter()
                            .map(|q| {
                                hook(
                                    cfg,
                                    &[
                                        v(q * 3.6, yv + 1.6, zv + 6.4),
                                        v(q * 7.2, yv + 0.6, zv + 7.4),
                                        v(q * 5.8, yv + 1.0, zv + 13.0),
                                    ],
                                    1.25,
                                    tip(cfg),
                                    9,
                                    12,
                                )
                            })
                            .collect::<Vec<_>>(),
                        vec![skull(cfg, 0.0, yv + 0.2, zv + 11.0, 3.4, 0.0)],
                    ]
                    .concat(),
                ),
                0.0,
                0.0,
                a,
            )
            .translate(0.0, yc, 0.0),
        );
    }
    let roof = &union(
        &[
            vec![diff(
                &union(&[
                    roof,
                    diff(&union(&[vent, vx[1..].iter().step_by(2).cloned().collect::<Vec<_>>()].concat()), &[core]),
                    union(&lan),
                ]),
                &[lcut, vcut].concat(),
            )],
            lx,
            vx[0..].iter().step_by(2).cloned().collect::<Vec<_>>(),
        ]
        .concat(),
    ) ^ &bx(-25.2, 25.2, -25.2, 25.2, zw - 1.7, 300.0);
    Ok(Built { pieces: vec![("base", base), ("roof", roof)], info: Vec::new() })
}

/// Rack 7.6 x 17 mm: plank bed on a beam frame, a roller with handspikes at each end, ropes to four cuffs.
fn rack(cfg: &Cfg, x: f64, y: f64, ang: f64) -> Manifold {
    let r = cfg.pick(0.55, 0.68);
    let mut m = [
        [-1.0, 1.0].into_iter().map(|s| bx(s * 3.2 - 0.7, s * 3.2 + 0.7, -8.2, 8.2, 4.6, 6.6)).collect::<Vec<_>>(),
        vec![bx(-3.2, 3.2, -6.0, 6.0, 5.0, 6.1)],
    ]
    .concat();
    for s in [-1.0, 1.0] {
        for q in [-1.0, 1.0] {
            m.push(bx(s * 3.2 - 0.9, s * 3.2 + 0.9, q * 7.2 - 0.9, q * 7.2 + 0.9, -0.3, 7.4));
        }
    }
    for q in [-1.0, 1.0] {
        m.push(bx(-3.2, 3.2, q * 7.2 - 0.6, q * 7.2 + 0.6, 1.4, 2.8));
    }
    m.push(bx(-0.7, 0.7, -7.2, 7.2, 1.4, 2.7));
    let mut m = if !cfg.fdm {
        vec![diff(
            &union(&m),
            &[-1.5, 0.0, 1.5].into_iter().map(|u_| bx(u_ - 0.17, u_ + 0.17, -6.1, 6.1, 5.8, 9.0)).collect::<Vec<_>>(),
        )]
    } else {
        m
    };
    for q in [-1.0, 1.0] {
        m.push(cyl_x(q * 7.2, 6.9, 1.25, -3.9, 3.9, 20));
        for u_ in [-1.7, 1.7] {
            m.push(cyl_x(q * 7.2, 6.9, 1.6, u_ - 0.45, u_ + 0.45, 18));
        }
        let a = [35.0_f64, 125.0].into_iter().map(|d_| d_.to_radians()).collect::<Vec<_>>();
        for t in a.iter().copied() {
            for s in [1.0] {
                m.push(rod(
                    v(s * 4.1, q * 7.2 - 2.6 * t.cos(), 6.9 - 2.6 * t.sin()),
                    v(s * 4.1, q * 7.2 + 2.6 * t.cos(), 6.9 + 2.6 * t.sin()),
                    r,
                    10,
                ));
            }
        }
        m.push(cyl_x(q * 7.2, 6.9, 1.1, 3.8, 4.8, 14));
        // ropes and open cuffs
        for s in [-1.0, 1.0] {
            m.extend([
                chain(&[v(s * 1.7, q * 6.4, 7.4), v(s * 1.6, q * 4.4, 6.5), v(s * 1.5, q * 3.4, 6.4)], &[r], 10),
                &cyl(s * 1.5, q * 2.4, 6.0, 1.25, 1.3, 20) - &cyl(s * 1.5, q * 2.4, 6.1 + 0.4, cfg.pick(0.6, 0.55), 3.0, 16),
            ]);
        }
    }
    turn(&union(&m).translate(0.0, 0.0, ZG), x, y, ang)
}

/// Upright breaking wheel in front of a wall (face-local, wall face y = 0): studded rim, eight spokes, four cuffs, two raking
/// posts and a cradle block under the rim.
fn torment_wheel(cfg: &Cfg, big_r: f64) -> Manifold {
    let r = cfg.pick(0.68, 0.78);
    let z = ZG + big_r + 2.6;
    let yw = -3.6;
    let mut m = vec![
        &cyl_y(0.0, z, big_r, yw - 1.0, yw + 1.0, 56) - &cyl_y(0.0, z, big_r - 1.7, yw - 3.0, yw + 3.0, 48),
        cyl_y(0.0, z, 1.9, yw - 1.7, 0.4, 24),
        cyl_y(0.0, z, 1.0, yw - 2.4, yw, 16),
    ];
    for k in 0..8 {
        let a = (45.0 * k as f64 + 22.5).to_radians();
        m.push(rod(v(0.0, yw, z), v((big_r - 0.8) * a.cos(), yw, z + (big_r - 0.8) * a.sin()), r, 12));
        let b = (45.0 * k as f64).to_radians();
        m.push(ball(cfg, (big_r - 0.85) * b.cos(), yw - 1.0, z + (big_r - 0.85) * b.sin(), 0.62, [1.0, 1.0, 1.0], 10));
    }
    // leather cuffs across the rim
    for a in [40.0_f64, 140.0, 220.0, 320.0] {
        let a = a.to_radians();
        m.push(bx(-1.0, 1.0, yw - 1.45, yw + 1.0, -0.8, 0.8).rotate(0.0, -a.to_degrees(), 0.0).translate(
            (big_r - 0.85) * a.cos(),
            0.0,
            z + (big_r - 0.85) * a.sin(),
        ));
    }
    m.push(
        &hull_points(&{
            let mut list = Vec::new();
            for s in [-1.0, 1.0] {
                for y in [yw - 1.6, 0.3] {
                    for [a, q] in [[4.4, ZG - 0.3], [4.4, ZG + 1.4], [3.0, ZG + 3.6]] {
                        list.push(v(s * a, y, q));
                    }
                }
            }
            list
        }) - &cyl_y(0.0, z, big_r - 0.3, yw - 1.1, yw + 1.1, 56),
    );
    // raking posts from the floor to the hub, behind the wheel
    for s in [-1.0, 1.0] {
        m.push(hull_points(
            &[
                {
                    let mut list = Vec::new();
                    for a in [-0.9, 0.9] {
                        for b in [-1.9, 0.3] {
                            list.push(v(s * 5.6 + a, b, ZG - 0.3));
                        }
                    }
                    list
                },
                {
                    let mut list = Vec::new();
                    for a in [-0.9, 0.9] {
                        for b in [-1.9, 0.3] {
                            list.push(v(s * 0.6 + a, b, z + 0.6));
                        }
                    }
                    list
                },
            ]
            .concat(),
        ));
    }
    union(&m)
}

/// Straight spike from a to b with rounded ends.
fn spike_rod(a: [f64; 3], b: [f64; 3], ra: f64, rb: f64) -> Manifold {
    chain(&[V3(a), V3(b)], &[ra, rb], 12)
}

/// Iron maiden 25 mm tall: a coffin in the shape of a crowned fiend, both spiked doors standing open, nobody inside.
fn iron_maiden(cfg: &Cfg, x: f64, y: f64, ang: f64) -> Manifold {
    let k = 0.84;
    let prof = vec![[3.3, 0.0], [3.3, 1.6], [3.0, 2.0], [4.0, 8.0], [4.5, 14.6], [3.9, 17.4], [2.2, 18.9]];
    let body = lathe(cfg, &[vec![[0.0, 0.0]], prof.clone(), vec![[0.0, 18.9]]].concat(), 0.0, 0.0, 0.0, 40).scale(1.0, k, 1.0);
    let cav = lathe(
        cfg,
        &[
            vec![[0.0, 2.4]],
            prof[2..6].iter().copied().map(|[a, b]| [a - 1.25, b.max(2.4)]).collect::<Vec<_>>(),
            vec![[1.3, 17.6], [0.0, 17.9]],
        ]
        .concat(),
        0.0,
        0.0,
        0.0,
        40,
    )
    .scale(1.0, k * 0.94, 1.0);
    let shell = diff(&body, &[cav]);
    let front = bx(-9.0, 9.0, -9.0, -0.6, 2.0, 17.3);
    let sp = cfg.pick(0.34, 0.5);
    let spike =
        |u_: f64, v_: f64, z: f64, d_: f64, l: f64| spike_rod([u_, v_, z], [u_, v_ + d_ * l, z], cfg.pick(0.62, 0.75), sp);
    let back = union(
        &[vec![diff(&shell, &[front.clone()])], {
            let mut list = Vec::new();
            for u_ in [-1.2, 1.2] {
                for z in [6.0, 9.4, 12.8] {
                    list.push(spike(u_, 2.6 + 0.2, z, -1.0, 2.0));
                }
            }
            list
        }]
        .concat(),
    );
    let mut out = vec![back];
    let leaf = &shell ^ &front;
    for [s, op] in [[-1.0, 100.0], [1.0, 72.0]] {
        let half = &leaf ^ &bx(minmax(s * 0.12, s * 9.0)[0], minmax(s * 0.12, s * 9.0)[1], -9.0, 0.0, 0.0, 30.0);
        let dress = [[1.6, 0.5, 5.0], [1.8, 0.3, 9.4], [1.9, 0.1, 13.8]]
            .into_iter()
            .map(|[q, dy, z]| ball(cfg, s * q, -4.2 * k + dy, z, 0.6, [1.0, 1.0, 1.0], 10))
            .collect::<Vec<_>>();
        let half = union(
            &[
                vec![half],
                {
                    let mut list = Vec::new();
                    for u_ in [1.6] {
                        for z in [6.4, 10.0, 13.6] {
                            list.push(spike(s * u_, -3.2, z, 1.0, 2.1));
                        }
                    }
                    list
                },
                dress,
            ]
            .concat(),
        );
        let hx = s * 4.1;
        out.push(half.translate(-hx, 0.6, 0.0).rotate(0.0, 0.0, s * op).translate(hx, -0.6, 0.0));
        for z in [3.6, 9.0, 13.4] {
            out.push(cyl(hx + s * 0.1, -0.5, z, 0.95, 2.4, 14));
        }
        out.push(cyl(hx + s * 0.1, -0.5, 0.0, 0.75, 15.6, 12));
    }
    // stern horned head
    let hz = 21.0;
    out.extend([
        ball(cfg, 0.0, 0.0, hz, 2.5, [0.95, 0.95, 1.12], 28),
        cyl(0.0, 0.0, 18.2, 2.1, 2.0, 24),
        hull_points(
            &[
                [-0.5, -2.2, hz + 0.7],
                [0.5, -2.2, hz + 0.7],
                [0.0, -3.0, hz - 0.7],
                [-0.7, -2.0, hz - 0.8],
                [0.7, -2.0, hz - 0.8],
            ]
            .into_iter()
            .map(|[a, b, z]| v(a, b, z))
            .collect::<Vec<_>>(),
        ),
    ]);
    let mut out = vec![diff(
        &union(&out),
        &[
            [-1.0, 1.0].into_iter().map(|q| ball(cfg, q * 1.05, -2.45, hz + 0.35, 0.6, [1.1, 1.0, 0.65], 12)).collect::<Vec<_>>(),
            vec![bx(-1.1, 1.1, -3.2, -1.9, hz - 1.95, hz - 1.35)],
        ]
        .concat(),
    )];
    for q in [-1.0, 1.0] {
        out.push(chain(&[v(q * 0.4, -2.25, hz + 0.9), v(q * 1.9, -1.75, hz + 1.6)], &[0.5, 0.5], 10));
    }
    for q in [-1.0, 1.0] {
        out.push(hook(
            cfg,
            &[v(q * 1.7, 0.0, hz + 1.4), v(q * 4.0, -0.2, hz + 1.8), v(q * 3.4, 0.0, hz + 5.2)],
            0.95,
            tip(cfg),
            8,
            12,
        ));
    }
    out.push(cyl(0.0, 0.0, -0.3, 4.6, 1.5, 8).rotate(0.0, 0.0, 22.5).scale(1.0, 0.92, 1.0));
    turn(&union(&out).translate(0.0, 0.0, ZG), x, y, ang)
}

/// Claw-footed brazier heaped with coals and flame; irons: three branding irons heating in it.
fn fire_basket(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng, h: f64) -> Manifold {
    let mut m = vec![
        lathe(
            cfg,
            &[[0.0, h - 3.2], [0.9, h - 3.2], [3.1, h - 0.6], [3.1, h + 0.8], [2.2, h + 0.8], [2.0, h], [0.0, h]],
            0.0,
            0.0,
            0.0,
            32,
        ),
        cyl(0.0, 0.0, 0.6, 0.95, h - 2.6, 16),
    ];
    for k in 0..3 {
        let a = 120 * k + 20;
        let (c, s) = ((a as f64).to_radians().cos(), (a as f64).to_radians().sin());
        m.push(hook(cfg, &[v(0.3 * c, 0.3 * s, 3.6), v(2.6 * c, 2.6 * s, 4.6), v(2.9 * c, 2.9 * s, 0.4)], 0.8, 0.8, 8, 12));
        m.push(ball(cfg, 3.0 * c, 3.0 * s, 0.3, 0.95, [1.0, 1.0, 0.8], 12));
    }
    for _ in 0..7 {
        m.push(ball(cfg, rng.uniform(-1.5, 1.5), rng.uniform(-1.5, 1.5), h + 0.3, rng.uniform(0.75, 1.0), [1.0, 1.0, 0.8], 10));
    }
    m.push(flame(cfg, 0.0, 0.0, h + 0.2, 5.4, 1.6, rng, 5));
    let r = cfg.pick(0.5, 0.62);
    for [a, l] in [[150.0_f64, 6.6], [195.0, 7.4], [245.0, 6.8]] {
        let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
        let (p, q) = (v(1.0 * c, 1.0 * s, h + 0.4), v((1.0 + l * 0.66) * c, (1.0 + l * 0.66) * s, h + 0.4 + l * 0.75));
        m.extend([
            rod(p, q, r, 10),
            rod(p + (q - p) * 0.72, q, r + 0.3, 10),
            ball(cfg, q[0], q[1], q[2], r + 0.45, [1.0, 1.0, 1.0], 12),
        ]);
    }
    union(&m).translate(x, y, ZG)
}

/// Iron cage with its foot at z: a dished floor (45 degrees underneath), bars bent into a dome, a ring on top (z + H + 3).
/// soul: optional solid (local, foot at z = 0) sitting in it.
fn hung_cage(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, r: f64, soul: &Manifold) -> Manifold {
    let b = cfg.pick(0.5, 0.62);
    let n = 7;
    let mut m = vec![lathe(cfg, &[[0.0, -r + 0.9], [0.7, -r + 0.9], [r, 0.0], [r, 1.0], [0.0, 1.0]], 0.0, 0.0, 0.0, 28)];
    let zc = h - r * 0.9;
    for k in 0..n {
        let (c, s) = ((2.0 * PI * k as f64 / n as f64).cos(), (2.0 * PI * k as f64 / n as f64).sin());
        let rr = r - b;
        m.push(chain(
            &[v(rr * c, rr * s, 0.6), v(rr * c, rr * s, zc), v(rr * 0.8 * c, rr * 0.8 * s, zc + r * 0.5), v(0.4 * c, 0.4 * s, h)],
            &[b],
            10,
        ));
    }
    for zz in [zc * 0.5, zc] {
        m.push(&cyl(0.0, 0.0, zz - 0.6, r + 0.15, 1.2, 28) - &cyl(0.0, 0.0, zz - 1.0, r - cfg.pick(0.85, 1.05), 2.4, 28));
    }
    m.extend([
        ball(cfg, 0.0, 0.0, h, 0.95, [1.0, 1.0, 1.0], 14),
        iron_chain(cfg, v(0.0, 0.0, h - 0.3), v(0.01, 0.0, h + 3.2), 0.0, None),
    ]);
    m.push(soul.clone());
    union(&m).translate(x, y, z)
}

/// Slat between two horizontal rods at (y, z) = a and b, half-width w: round edges, no knife edge.
fn hull_rods(a: [f64; 2], b: [f64; 2], w: f64, r: f64) -> Manifold {
    hull(&[cyl_x(a[0], a[1], r, -w, w, 16), cyl_x(b[0], b[1], r, -w, w, 16)])
}

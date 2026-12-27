//! Soul Forge (#240), 3x2. Pieces: base, roof.
use crate::geom::{linspace, v, M3, V3};
use crate::kits::infernal::{
    basalt_joints, bone, cog, crack, extrude, fang, flame, flat, forge_stack, glyph, hip_cover, hook, horn, horned_mask,
    horned_skull, inner, iron_chain, jag, lava_pool, mark, outer, pipe, rack, rect, shell, soul_face, tip, tool_board, torch, PH,
};
use crate::kits::underdark::{ball, frustum, inset, lathe, polar, turn};
use crate::kits::village::{arange, bx, chain, cyl, cyl_x, cyl_y, diff, hull_points, rod, solid, union};
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field};
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::JoinType;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(240);
    let zw = 46.0;
    let r = [-35.0, 35.0, -22.3, 22.3];
    // (-32, 32, -19.3, 19.3)
    let inn = inset(r, 3.0);
    let lim = bx(-37.9, 37.9, -25.2, 25.2, 0.0, 200.0);
    // axis of the door and of the furnace
    let fx = -12.0;
    let breast = hull_points(&{
        let mut list = Vec::new();
        for s in [-1.0, 1.0] {
            for [a, y, z] in [
                [10.5, 0.5, PH - 0.4],
                [10.5, -2.4, PH - 0.4],
                [10.5, 0.5, 20.0],
                [10.5, -2.4, 20.0],
                [6.5, 0.5, zw - 7.2],
                [6.5, -1.5, zw - 7.2],
            ] {
                list.push(v(s * a - fx, y, z));
            }
        }
        list
    });
    let round = |u_: f64, z: f64, q: f64| cyl_y(u_, z, q, -9.0, 9.0, 40);
    let clear = vec![
        ("back", vec![breast.clone()]),
        ("front", vec![round(20.0, 26.0, 5.6)]),
        ("left", vec![round(-6.4, 23.0, 8.6), round(7.8, 30.0, 4.6)]),
    ];
    let wins = vec![
        ("front", 11.6, 20.0, 4.0, 13.0),
        ("front", 28.4, 20.0, 4.0, 13.0),
        ("back", -8.0, 21.0, 4.0, 13.0),
        ("back", -24.0, 21.0, 4.0, 13.0),
        ("right", -11.6, 21.0, 4.0, 13.0),
        ("right", 11.6, 21.0, 4.0, 13.0),
    ];
    let gr = vec![
        ("front", 11.6, 5.4, 6.0, 9.0),
        ("front", 28.4, 5.4, 6.0, 9.0),
        ("right", 0.0, 6.0, 7.0, 11.0),
        ("left", 15.0, 6.0, 6.0, 10.0),
        ("back", -16.0, 6.0, 7.0, 10.0),
    ];
    let [m, cut, mut ins] = shell(
        cfg,
        r,
        zw,
        &mut rng,
        [fx, 22.0, 33.0],
        &wins,
        &gr,
        &clear,
        &[
            ("front", 3.9, 38.0),
            ("left", 20.0, 30.0),
            ("right", -18.4, 38.0),
            ("right", 18.4, 38.0),
            ("back", -31.6, 38.0),
            ("back", -2.2, 22.0),
            ("back", 27.6, 38.0),
        ],
        0.0,
        [37.9, 25.2],
        0xeba7f9c5188605cb45232,
    );
    let mut add: Vec<Manifold> = Vec::new();
    // chimney breast: open stone joints, glowing cracks, a face in the ash door, iron bands and the mark of the forge
    let mut cr = [[-7.0, 1.6], [7.4, -1.8]]
        .into_iter()
        .map(|[u_, d_]| {
            crack(&jag([u_, 6.0], [u_ + d_, 18.0], &mut rng, 6, 0.9), 0.0, 1.5, 0.8)
                .rotate(90.0, 0.0, 0.0)
                .translate(-fx, -2.4, 0.0)
        })
        .collect::<Vec<_>>();
    cr.extend([
        basalt_joints(cfg, 21.0, PH, 18.8, &mut rng, 0.45).translate(-fx, -2.4, 0.0),
        pointed_shape(cfg, -fx, 4.4, 7.4, 12.6, -9.0, 0.1, 0.0, None),
    ]);
    add.extend([outer(&diff(&breast, &cr), "back", r), outer(&soul_face(cfg, -fx, 9.4, 0, 1.0, 0.0), "back", r)]);
    add.push(outer(
        &(&pointed_shape(cfg, -fx, 3.4, 7.4, 13.6, -2.9, 0.2, 1.3, None)
            - &pointed_shape(cfg, -fx, 4.4, 7.4, 12.6, -9.0, 0.1, 0.0, None)),
        "back",
        r,
    ));
    for [z, a, y] in [[19.0, 10.6, -2.45], [31.4, 8.4, -1.9]] {
        add.push(outer(
            &union(
                &[
                    vec![bx(-fx - a, -fx + a, y - 0.4, 0.4, z, z + 1.8)],
                    [-0.85, -0.42, 0.0, 0.42, 0.85]
                        .into_iter()
                        .map(|q| ball(cfg, -fx + q * a, y - 0.4, z + 0.9, 0.65, [1.0, 1.0, 1.0], 10))
                        .collect::<Vec<_>>(),
                ]
                .concat(),
            ),
            "back",
            r,
        ));
    }
    add.push(outer(&mark(cfg, 3, 3.2, -2.9, -1.0, true, None).translate(-fx, 0.0, 26.0), "back", r));
    add.push(outer(&glyph(cfg, 5, 4.6, 4.2, -2.3, -1.0, None).translate(-fx, 0.0, 34.2), "back", r));
    // gear train on the left wall, hammer sign on the front
    add.push(outer(
        &union(&[
            cog(cfg, 8.0, -1.9, 0.4, 16, 0.3, 6).translate(-6.4, 0.0, 23.0),
            cog(cfg, 4.2, -1.9, 0.4, 9, 0.3, 5).translate(7.8, 0.0, 30.0),
        ]),
        "left",
        r,
    ));
    let sign = union(&[
        cog(cfg, 5.2, -1.4, 0.4, 12, 0.3, 0),
        cyl_y(0.0, 0.0, 4.6, -0.7, 0.4, 40),
        hull_points(&{
            let mut list = Vec::new();
            for s in [-1.0, 1.0] {
                for [a, y, z] in [[3.0, -2.4, 0.6], [3.0, -2.4, 2.8], [3.0, 0.0, 0.4], [3.0, 0.0, 3.0]] {
                    list.push(v(s * a, y, z));
                }
            }
            list
        }),
        bx(-0.75, 0.75, -2.2, 0.0, -3.8, 1.0),
    ]);
    add.push(outer(&sign.translate(20.0, 0.0, 26.0), "front", r));
    for (f, q) in [
        ("front", [20.0, 10.0, 1.0, 0.95, -4.0]),
        ("front", [31.8, 34.6, 0.0, 0.7, 6.0]),
        ("back", [-16.0, 28.0, 0.0, 1.0, 5.0]),
        ("back", [-25.0, 10.0, 1.0, 0.95, -5.0]),
        ("left", [-15.0, 9.0, 1.0, 0.95, 5.0]),
        ("left", [2.4, 9.0, 0.0, 1.0, -7.0]),
        ("right", [0.0, 26.0, 1.0, 1.0, 0.0]),
        ("right", [-10.4, 10.0, 0.0, 0.95, 6.0]),
        ("right", [10.4, 10.0, 0.0, 0.95, -6.0]),
    ] {
        add.push(outer(&soul_face(cfg, q[0], q[1], q[2] as i64, q[3], q[4]), f, r));
    }
    // furnace, casting channel and molds
    let zl = PH + 2.4;
    ins.push(inner(&furnace(cfg, zw - 2.4 - PH, &mut rng).translate(fx, 0.0, PH), "back", inn));
    let ch = &rect(fx - 2.3, fx + 2.3, 3.2, 7.6) + &rect(fx - 2.3, 27.0, 3.2, 6.6);
    ins.extend([
        lava_pool(&ch, zl, &mut rng, 1.0),
        extrude(&(&ch.offset(1.3, JoinType::Round, 2.0, 0) - &ch), PH - 0.3, zl + 1.0),
    ]);
    for q in (0..40).step_by(5) {
        ins.push(ball(cfg, fx + q as f64, 1.9, zl + 1.0, 0.75, [1.0, 1.0, 0.7], 10));
    }
    let (x0, x1, y0, y1) = (4.0, 28.4, 8.4, inn[3] + 0.3);
    let mut ins = vec![
        diff(&union(&ins), &[bx(x0 + 1.2, x0 + 2.9, 6.4, 8.5, zl, zl + 3.0)]),
        mould_table(cfg, x0, x1, y0, y1, zl + 0.8, &mut rng),
    ];
    // anvil under its hoist
    ins.extend([
        anvil(cfg).translate(16.6, -6.4, PH),
        inner(&jib_hoist(cfg, PH + 35.0, 17.6, 11.0).translate(6.4, 0.0, 0.0), "right", inn),
    ]);
    // bellows with its blast pipe, trough, racks, stock
    ins.extend([pot_bellows(cfg, -27.4, 12.6), pipe(cfg, &[v(-26.0, 13.0, PH + 1.6), v(-19.6, 15.4, PH + 1.6)], 1.3, 5.0)]);
    ins.push(inner(&quench(cfg, 14.0).translate(-12.4, 0.0, 0.0), "front", inn));
    ins.push(inner(&rack(cfg, -13.4, 0.0, PH, 9.0, 3, 24.0), "right", inn));
    // ingots
    for [v_, k] in [[0.0, 0.0], [2.5, 0.0], [5.0, 0.0], [1.25, 1.0], [3.75, 1.0], [2.5, 2.0]] {
        ins.push(frustum(
            &[-31.0, -25.4, -8.2 + v_, -5.9 + v_],
            PH - 0.2 + 1.6 * k,
            &[-30.6, -25.8, -7.9 + v_, -6.2 + v_],
            PH + 1.6 * (k + 1.0),
        ));
    }
    ins.extend([
        horned_skull(cfg, -28.4, -15.6, PH, 2.0, 35.0, true),
        horned_skull(cfg, -29.6, -12.0, PH, 1.7, 80.0, false),
        bone(cfg, v(-29.0, -9.6, PH + 0.6), v(-25.8, -13.0, PH + 0.6), 0.65),
    ]);
    ins.push(inner(&tool_board(cfg, 15.0, PH + 24.0).translate(-7.0, 0.0, 0.0), "left", inn));
    for (f, u_) in [("front", -2.6), ("right", -0.6), ("front", 27.0)] {
        ins.push(inner(&torch(cfg, PH + 23.0).translate(u_, 0.0, 0.0), f, inn));
    }
    for (f, q) in [
        ("back", [9.6, 27.0, 1.0, 0.9, 5.0]),
        ("left", [9.6, 27.0, 0.0, 0.9, -5.0]),
        ("front", [-21.0, 33.0, 0.0, 0.8, 0.0]),
        ("left", [6.0, 12.0, 1.0, 0.9, 4.0]),
    ] {
        ins.push(inner(&soul_face(cfg, q[0], q[1], q[2] as i64, q[3], q[4]), f, inn));
    }
    // the great hammer leans on the anvil
    ins.extend([
        rod(v(25.6, -16.6, PH + 0.3), v(22.6, -10.6, PH + 13.0), 0.8, 14),
        hull_points(&{
            let mut list = Vec::new();
            for i in [-1.0, 1.0] {
                for j in [-1.0, 1.0] {
                    for k in [-0.3, 3.6] {
                        list.push(v(25.4 + i * 2.0, -16.6 + j * 2.9, PH + k));
                    }
                }
            }
            list
        }),
    ]);
    let base = &union(&[vec![diff(&union(&[m, add].concat()), &cut)], ins].concat()) ^ &lim;
    // roof: slabs up to a long fire vent on the ridge, two stacks behind
    let rd = [-19.0, 19.0, -5.4, 5.4];
    let [roof, core] = hip_cover(cfg, r, inn, zw, 18.0, rd, &mut rng, 5, 1.7, 1.7, [vec![-20.0, -7.0, 7.0, 20.0], Vec::new()]);
    let zt = zw + 21.0;
    let core2 = frustum(&[-17.0, 17.0, -4.6, 4.6], zt - 3.8, &[-13.0, 13.0, -0.4, 0.4], zt + 0.6);
    let mut vent = vec![
        bx(-17.6, 17.6, -4.2, 4.2, zt - 1.0, zt + 8.0),
        frustum(&[-17.6, 17.6, -4.2, 4.2], zt + 7.4, &[-19.0, 19.0, -5.6, 5.6], zt + 8.8),
        bx(-19.0, 19.0, -5.6, 5.6, zt + 8.79, zt + 10.0),
        frustum(&[-18.4, 18.4, -5.0, 5.0], zt + 9.99, &[-15.0, 15.0, -0.9, 0.9], zt + 14.4),
    ];
    vent.push(frustum(&[-19.0, 19.0, -5.4, 5.4], zt - 0.6, &[-18.0, 18.0, -4.6, 4.6], zt + 1.0));
    let (mut vc, mut vf) = (Vec::new(), Vec::new());
    for s in [0.0, 180.0] {
        for q in linspace(-14.0, 14.0, 6) {
            vc.push(pointed_shape(cfg, q, zt + 1.4, 3.4, 5.6, -9.0, -2.6, 0.0, None).rotate(0.0, 0.0, s));
            vf.push(
                (&flame(cfg, q, -2.9, zt + 1.2, 4.8, 0.95, &mut rng, 3) ^ &bx(-99.0, 99.0, -4.1, 0.0, 0.0, 200.0))
                    .rotate(0.0, 0.0, s),
            );
        }
        for q in linspace(-16.8, 16.8, 7) {
            vf.push(bx(q - 0.6, q + 0.6, -4.9, -4.0, zt + 0.2, zt + 8.2).rotate(0.0, 0.0, s));
        }
        for q in linspace(-15.0, 15.0, 5) {
            vf.push(ball(cfg, q, -5.6, zt + 9.4, 0.7, [1.0, 1.0, 1.0], 10).rotate(0.0, 0.0, s));
        }
    }
    for s in [-1.0, 1.0] {
        vf.extend([
            turn(&mark(cfg, 0, 2.7, -18.4, -17.0, true, None), 0.0, 0.0, 90.0 * s).translate(0.0, 0.0, zt + 4.4),
            horn(
                cfg,
                &[
                    v(s * 14.6, 0.0, zt + 13.4),
                    v(s * 18.0, 0.0, zt + 15.4),
                    v(s * 19.6, 0.0, zt + 19.4),
                    v(s * 17.6, 0.0, zt + 23.4),
                ],
                1.7,
                tip(cfg),
                4,
                14,
                1.0,
            ),
        ]);
    }
    for q in [-9.0, -3.0, 3.0, 9.0] {
        vf.push(horn(
            cfg,
            &[v(q, 0.0, zt + 13.6), v(q + 0.3, 0.0, zt + 16.4), v(q - 0.3, 0.0, zt + 18.6)],
            1.1,
            tip(cfg),
            0,
            12,
            1.0,
        ));
    }
    // iron straps over the vent's own roof
    for q in [-12.0, -4.0, 4.0, 12.0] {
        let (p0, p1) = ([q, 5.0, zt + 10.1], [q * 0.86, 0.9, zt + 14.3]);
        for i in [-1.0, 1.0] {
            vf.push(
                union(
                    &[
                        vec![chain(&[V3(p0), V3(p1)], &[0.75], 10)],
                        [0.25, 0.7]
                            .into_iter()
                            .map(|f| {
                                ball(
                                    cfg,
                                    (V3(p0) + (V3(p1) - V3(p0)) * f + V3([0.0, 0.5, 0.5]))[0],
                                    (V3(p0) + (V3(p1) - V3(p0)) * f + V3([0.0, 0.5, 0.5]))[1],
                                    (V3(p0) + (V3(p1) - V3(p0)) * f + V3([0.0, 0.5, 0.5]))[2],
                                    0.62,
                                    [1.0, 1.0, 1.0],
                                    10,
                                )
                            })
                            .collect::<Vec<_>>(),
                    ]
                    .concat(),
                )
                .scale(1.0, i, 1.0),
            );
        }
    }
    let mut x = [vec![diff(&union(&vent), &vc)], vf].concat();
    x.extend([
        forge_stack(cfg, fx, 12.4, zw + 6.0, zw + 32.0, 3.9, &mut rng),
        forge_stack(cfg, 12.0, 12.8, zw + 6.0, zw + 26.0, 3.1, &mut rng),
    ]);
    // mask over the door
    x.extend([
        horned_mask(cfg, 1.15).rotate(-20.0, 0.0, 0.0).translate(fx, -16.6, zw + 10.4),
        hull_points(&{
            let mut list = Vec::new();
            for s in [-1.0, 1.0] {
                for [a, y, z] in [
                    [5.0, -18.0, zw + 4.6],
                    [5.0, -8.0, zw + 4.6],
                    [5.0, -16.4, zw + 9.0],
                    [3.0, -14.6, zw + 14.6],
                    [3.0, -8.0, zw + 14.6],
                ] {
                    list.push(v(fx + s * a, y, z));
                }
            }
            list
        }),
    ]);
    let roof =
        &diff(&union(&[vec![roof], x].concat()), &[core, core2]) ^ &(&lim ^ &bx(-99.0, 99.0, -99.0, 99.0, zw - 1.7, 200.0));
    Ok(Built { pieces: vec![("base", base), ("roof", roof)], info: Vec::new() })
}

/// The furnace: a devil's head 20 mm wide against a wall (y = 0), chin on the floor (z = 0), a cave of a mouth.
fn furnace_head(cfg: &Cfg) -> Manifold {
    let mut ops = vec![
        add(Ellipsoid(v(0.0, -3.2, 20.5), v(9.4, 7.6, 8.6), M3::ID), 0.0),
        add(Cuboid(v(0.0, -2.6, 11.0), v(8.8, 5.2, 9.0), 3.0, M3::ID), 2.0),
    ];
    for s in [-1.0, 1.0] {
        ops.extend([
            add(Ellipsoid(v(s * 7.2, -5.6, 14.6), v(3.0, 3.4, 3.0), M3::ID), 1.5),
            add(Cone(v(s * 0.6, -10.2, 18.6), v(s * 8.0, -7.4, 23.0), 1.5, 1.7), 0.8),
            add(Cone(v(s * 7.6, -5.4, 12.0), v(0.0, -10.4, 13.2), 1.9, 2.1), 1.0),
            add(Cone(v(s * 8.6, -2.5, 19.0), v(s * 12.0, -1.8, 21.6), 2.0, 0.8), 0.8),
        ]);
    }
    ops.push(add(Cone(v(0.0, -10.2, 19.0), v(0.0, -12.4, 14.8), 1.2, 1.9), 1.0));
    for s in [-1.0, 1.0] {
        ops.extend([
            sub(Ellipsoid(v(s * 1.0, -14.0, 14.4), v(0.62, 1.1, 0.75), M3::ID), 0.2),
            sub(Ellipsoid(v(s * 4.3, -10.2, 18.0), v(2.2, 2.6, 1.35), M3::ID), 0.3),
            add(Ellipsoid(v(s * 4.2, -8.0, 18.0), v(1.0, 1.0, 1.4), M3::ID), 0.1),
        ]);
    }
    ops.extend([
        sub(Ellipsoid(v(0.0, -8.0, 6.4), v(6.7, 7.4, 6.0), M3::ID), 0.6),
        sub(Cuboid(v(0.0, -8.4, 5.0), v(6.2, 7.2, 2.2), 1.2, M3::ID), 0.5),
        add(Cuboid(v(0.0, -6.6, 1.4), v(8.0, 6.0, 2.0), 1.2, M3::ID), 0.8),
        add(Cone(v(-6.4, -11.4, 2.4), v(6.4, -11.4, 2.4), 1.7, 1.7), 0.8),
        sub(Cone(v(0.0, -4.0, 5.0), v(0.0, -15.0, 4.0), 1.8, 1.8), 0.3),
    ]);
    // folds from the nose to the jaw
    for s in [-1.0, 1.0] {
        ops.extend([
            add(Cone(v(s * 2.4, -11.4, 15.6), v(s * 8.6, -7.0, 10.0), 0.8, 0.9), 0.5),
            add(Cone(v(s * 8.6, -7.0, 10.0), v(s * 7.8, -8.4, 3.0), 0.9, 1.4), 0.8),
        ]);
    }
    &solid(Field::from_ops(&ops, cfg.vox(0.28), 0.8)) ^ &bx(-20.0, 20.0, -30.0, 0.7, -0.4, 60.0)
}

/// Furnace head with horns, teeth, the fire in its mouth, a lava tongue over the lip and a hood up to ZT. Face-local.
fn furnace(cfg: &Cfg, zt: f64, rng: &mut Rng) -> Manifold {
    let mut m = vec![furnace_head(cfg)];
    for s in [-1.0, 1.0] {
        m.push(horn(
            cfg,
            &[v(s * 7.4, -4.0, 23.4), v(s * 11.6, -5.4, 25.2), v(s * 14.4, -6.6, 29.6), v(s * 13.2, -7.4, 35.4)],
            2.7,
            tip(cfg),
            6,
            18,
            1.0,
        ));
        for [x, l] in [[5.6, 3.6], [3.4, 2.8], [1.3, 2.2]] {
            m.push(fang(cfg, s * x, -10.4 + 0.62 * x, 12.0, l, 1.05, [0.0, 0.0], false));
        }
        m.extend([
            fang(cfg, s * 5.6, -11.2, 3.6, 4.8, 1.15, [0.0, 0.0], true),
            fang(cfg, s * 3.4, -12.0, 3.6, 3.0, 0.95, [0.0, 0.0], true),
        ]);
        m.push(flame(cfg, s * 3.4, -4.6, 2.6, 5.4, 1.5, rng, 4));
    }
    m.push(flame(cfg, 0.0, -3.6, 2.6, 7.6, 1.9, rng, 5));
    // lava tongue: over the lip and down
    m.push(chain(
        &[v(0.0, -4.0, 3.6), v(0.0, -9.0, 3.9), v(0.0, -12.6, 4.0), v(0.0, -14.1, 2.6), v(0.0, -14.5, -0.2)],
        &[1.7, 1.7, 1.6, 1.4, 1.7],
        18,
    ));
    m.push(ball(cfg, 0.0, -14.7, 0.4, 2.2, [1.1, 0.9, 0.5], 18));
    // iron circlet with a mark, and the hood
    m.push(mark(cfg, 3, 2.6, -0.7, 2.4, true, None).rotate(-29.0, 0.0, 0.0).translate(0.0, -9.6, 25.2));
    m.push(hull_points(&{
        let mut list = Vec::new();
        for s in [-1.0, 1.0] {
            for [a, y, z] in [[7.4, 0.5, 24.0], [7.4, -5.0, 24.0], [4.6, 0.5, zt], [4.6, -3.4, zt]] {
                list.push(v(s * a, y, z));
            }
        }
        list
    }));
    let at_ = |z: f64| [7.4 - 2.8 * (z - 24.0) / (zt - 24.0), -5.0 + 1.6 * (z - 24.0) / (zt - 24.0)];
    for z in arange(29.5, zt - 1.0, 5.0) {
        let [a, y] = at_(z);
        m.push(bx(-a - 0.6, a + 0.6, y - 0.6, 0.5, z, z + 1.5));
        for q in [-0.75, 0.0, 0.75] {
            m.push(ball(cfg, q * a, y - 0.6, z + 0.75, 0.62, [1.0, 1.0, 1.0], 10));
        }
    }
    union(&m)
}

/// Casting bed: a stone table with three blade-shaped molds brimming with lava. Returns (solid, lava).
fn mould_table(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, rng: &mut Rng) -> Manifold {
    let mut c: Vec<Manifold> = Vec::new();
    for (_, [yy, kind]) in [[y0 + 1.9, 0.0], [(y0 + y1) / 2.0 + 0.1, 1.0], [y1 - 1.8, 2.0]].into_iter().enumerate() {
        let (a, b) = (x0 + 1.4, x1 - 1.5);
        let w = 0.95;
        let mut q = vec![
            bx(a, b - 3.0, yy - w, yy + w, z - 1.0, z + 3.0),
            hull_points(
                &[
                    [z - 1.0, z + 3.0].into_iter().map(|k| v(b - 3.1, yy - w, k)).collect::<Vec<_>>(),
                    [z - 1.0, z + 3.0].into_iter().map(|k| v(b - 3.1, yy + w, k)).collect::<Vec<_>>(),
                    [z - 1.0, z + 3.0].into_iter().map(|k| v(b, yy + 0.2, k)).collect::<Vec<_>>(),
                    [z - 1.0, z + 3.0].into_iter().map(|k| v(b, yy - 0.2, k)).collect::<Vec<_>>(),
                ]
                .concat(),
            ),
        ];
        if kind == 0.0 {
            q.push(bx(a + 4.4, a + 6.0, yy - 1.5, yy + 1.5, z - 1.0, z + 3.0));
        } else if kind == 1.0 {
            q.push(cyl(b - 6.0, yy, z - 1.0, 1.75, 4.0, 24));
        }
        c.extend(q.iter().cloned());
    }
    let feed = bx(x0 + 1.2, x0 + 2.9, y0 - 1.6, y1 - 1.0, z - 1.0, z + 3.0);
    let c = union(&[c, vec![feed]].concat());
    let m = &diff(&frustum(&[x0, x1, y0, y1], PH - 0.3, &[x0, x1, y0, y1], z), &[c.clone()])
        + &(&c ^ &bx(x0, x1, y0 - 9.0, y1, z - 1.2, z - 0.45));
    let d_ = (0..4)
        .map(|_| ball(cfg, rng.uniform(x0 + 3.0, x1 - 4.0), rng.uniform(y0 + 1.0, y1 - 1.0), z - 0.5, 0.7, [1.3, 1.0, 0.5], 10))
        .collect::<Vec<_>>();
    union(&[vec![m], d_.iter().map(|q| q ^ &c).collect::<Vec<_>>()].concat())
}

/// Giant anvil, long axis along x, horn to -x, its face 13 mm above the floor (z = 0), with a half-made greatsword on it.
fn anvil(cfg: &Cfg) -> Manifold {
    let mut m = vec![
        frustum(&[-6.6, 6.6, -5.0, 5.0], -0.3, &[-6.0, 6.0, -4.4, 4.4], 2.4),
        frustum(&[-5.4, 5.4, -4.0, 4.0], 2.3, &[-3.6, 3.6, -2.7, 2.7], 5.4),
        frustum(&[-3.6, 3.6, -2.7, 2.7], 5.39, &[-8.4, 8.4, -3.8, 3.8], 10.4),
        bx(-8.4, 8.4, -3.8, 3.8, 10.39, 13.0),
    ];
    m.push(
        &horn(cfg, &[v(-7.4, 0.0, 11.0), v(-11.0, 0.0, 11.2), v(-14.6, 0.0, 12.0)], 2.6, 0.9, 0, 20, 1.0)
            ^ &bx(-20.0, 0.0, -9.0, 9.0, 0.0, 13.0),
    );
    for i in [-1.0, 1.0] {
        for j in [-1.0, 1.0] {
            m.push(hook(cfg, &[v(i * 5.2, j * 3.8, 2.4), v(i * 6.8, j * 5.4, 2.6), v(i * 7.0, j * 5.8, -0.3)], 1.2, 0.8, 7, 12));
        }
    }
    for s in [0.0, 180.0] {
        m.push(mark(cfg, 2, 1.9, -4.5, -2.0, false, None).translate(0.0, 0.0, 7.8).rotate(0.0, 0.0, s));
        for q in [-7.0, -3.5, 0.0, 3.5, 7.0] {
            m.push(ball(cfg, q, -3.8, 11.7, 0.62, [1.0, 1.0, 1.0], 10).rotate(0.0, 0.0, s));
        }
    }
    // greatsword: finished towards +x, still a raw bar with a ragged end towards -x
    let t = 1.7;
    let mut b = vec![hull_points(
        &[
            {
                let mut list = Vec::new();
                for s in [-1.0, 1.0] {
                    for [x, a, z] in [[-9.0, 2.5, 0.0], [-9.0, 2.5, 0.7], [7.6, 2.9, 0.0], [7.6, 2.9, 0.7]] {
                        list.push(v(x, s * a, z));
                    }
                }
                list
            },
            vec![v(-9.0, 0.0, t), v(7.6, 0.0, t)],
        ]
        .concat(),
    )];
    for [y, q] in [[-1.7, 1.8], [-0.3, 3.6], [1.4, 2.6]] {
        b.push(hull_points(&[
            v(-8.9, y - 0.75, 0.0),
            v(-8.9, y + 0.75, 0.0),
            v(-8.9, y - 0.75, 1.2),
            v(-8.9, y + 0.75, 1.2),
            v(-8.9 - q, y - 0.4, 0.0),
            v(-8.9 - q, y + 0.4, 0.0),
            v(-8.9 - q, y, 1.0),
        ]));
    }
    b.extend([
        hull_points(
            &[
                {
                    let mut list = Vec::new();
                    for s in [-1.0, 1.0] {
                        for [a, z] in [[2.9, 0.0], [2.9, 1.2]] {
                            list.push(v(7.5, s * a, z));
                        }
                    }
                    list
                },
                {
                    let mut list = Vec::new();
                    for s in [-1.0, 1.0] {
                        for [a, z] in [[4.2, 0.2], [4.2, 1.6], [2.0, 0.0], [2.0, 1.9]] {
                            list.push(v(9.4, s * a, z));
                        }
                    }
                    list
                },
            ]
            .concat(),
        ),
        rod(v(9.0, 0.0, 0.95), v(14.6, 0.0, 0.95), 0.95, 14),
    ]);
    for (k, x) in [(3, 5.6), (0, 2.0), (6, -1.6)] {
        b.push(
            flat(&glyph(cfg, k, 2.2, 2.6, -1.9, -0.6, Some(cfg.pick(0.7, 1.05)))).rotate(0.0, 0.0, -90.0).translate(x, 0.0, 0.0),
        );
    }
    m.push(union(&b).rotate(0.0, 0.0, 7.0).translate(1.6, 0.2, 12.95));
    union(&m)
}

/// Chain hoist on a wall bracket (face-local): claw-ended arm at height z reaching `reach` out, a pulley, a double chain and a
/// block with a hook and tongs `drop` below the arm.
fn jib_hoist(cfg: &Cfg, z: f64, reach: f64, drop: f64) -> Manifold {
    let r = cfg.pick(0.6, 0.72);
    let y = -reach + 2.6;
    let mut m = [vec![bx(-2.2, 2.2, -1.3, 0.5, z - 16.0, z + 3.0)], {
        let mut list = Vec::new();
        for s in [-1.0, 1.0] {
            for q in [z - 14.8, z - 9.6, z - 4.4, z + 1.8] {
                list.push(ball(cfg, s * 1.4, -1.3, q, 0.65, [1.0, 1.0, 1.0], 10));
            }
        }
        list
    }]
    .concat();
    m.push(hull_points(&{
        let mut list = Vec::new();
        for s in [-1.0, 1.0] {
            for [a, b, q] in [[1.3, 0.3, z - 2.0], [1.3, 0.3, z + 1.6], [1.0, -reach, z - 0.6], [1.0, -reach, z + 1.3]] {
                list.push(v(s * a, b, q));
            }
        }
        list
    }));
    m.push(hull_points(&{
        let mut list = Vec::new();
        for s in [-1.0, 1.0] {
            for [b, q] in [[0.2, z - 15.0], [0.2, z - 12.4], [-11.6, z - 1.0], [-9.4, z - 1.0]] {
                list.push(v(s * 0.9, b, q));
            }
        }
        list
    }));
    m.push(horn(
        cfg,
        &[v(0.0, -reach + 0.6, z + 0.4), v(0.0, -reach - 1.6, z + 1.4), v(0.0, -reach - 1.8, z + 4.6)],
        1.2,
        tip(cfg),
        0,
        12,
        1.0,
    ));
    m.extend([
        cyl_x(y, z + 0.6, 2.6, -1.9, -0.9, 24),
        cyl_x(y, z + 0.6, 2.6, 0.9, 1.9, 24),
        cyl_x(y, z + 0.6, 1.9, -1.4, 1.4, 20),
        cyl_x(y, z + 0.6, 0.9, -2.5, 2.5, 12),
    ]);
    let zb = z - drop;
    m.push(iron_chain(cfg, v(0.0, y, z - 0.6), v(0.01, y, zb + 1.2), 0.0, None));
    m.extend([
        hull_points(&{
            let mut list = Vec::new();
            for s in [-1.0, 1.0] {
                for [a, b, q] in
                    [[1.1, -1.5, 0.9], [1.1, 1.5, 0.9], [1.1, 1.5, -1.0], [1.1, -1.5, -1.0], [0.7, 0.0, 2.2], [0.7, 0.0, -2.4]]
                {
                    list.push(v(s * a, y + b, zb + q));
                }
            }
            list
        }),
        cyl_x(y, zb, 1.0, -1.7, 1.7, 14),
    ]);
    m.push(chain(
        &[
            v(0.0, y, zb - 2.0),
            v(0.0, y + 0.1, zb - 3.4),
            v(0.0, y - 1.6, zb - 4.6),
            v(0.0, y - 1.4, zb - 6.4),
            v(0.0, y + 0.6, zb - 7.0),
            v(0.0, y + 1.9, zb - 5.6),
        ],
        &[0.95, 0.9, 0.95, 1.0, 0.85, r],
        14,
    ));
    union(&m)
}

/// Concertina bellows on a clawed drum, a skull for a weight on its top board; 14 mm tall.
fn pot_bellows(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let z = 3.2;
    let mut p = vec![[0.0, -0.3], [4.0, -0.3], [4.0, 0.9], [3.4, 1.6], [3.4, 2.4], [4.0, z], [3.9, z + 0.6]];
    for k in 0..4 {
        let q = z + 0.6 + 1.7 * k as f64;
        p.extend([[3.0, q + 0.85], [3.9, q + 1.7]]);
    }
    let zt = z + 7.4;
    p.extend([[4.2, zt + 0.3], [4.2, zt + 1.3], [0.0, zt + 1.3]]);
    let mut m = vec![lathe(cfg, &p, 0.0, 0.0, 0.0, 36), horned_skull(cfg, 0.0, -0.4, zt + 1.2, 1.9, 0.0, true)];
    for a in (0..360).step_by(45) {
        m.push(ball(cfg, polar(0.0, 0.0, 3.9, a as f64)[0], polar(0.0, 0.0, 3.9, a as f64)[1], 0.6, 0.65, [1.0, 1.0, 1.0], 10));
    }
    union(&m).translate(x, y, PH)
}

/// Stone quenching trough along a wall (face-local), 6 mm deep, two blades cooling in it, steam rising.
fn quench(cfg: &Cfg, l: f64) -> Manifold {
    let b = l / 2.0;
    let mut m = vec![diff(
        &hull_points(&{
            let mut list = Vec::new();
            for s in [-1.0, 1.0] {
                for [a, y, z] in
                    [[0.8, 0.4, -0.3], [0.8, -5.6, -0.3], [0.0, 0.4, 1.4], [0.0, -6.4, 1.4], [0.0, 0.4, 5.6], [0.0, -6.4, 5.6]]
                {
                    list.push(v(s * (b - a), y, z));
                }
            }
            list
        }),
        &[bx(-b + 1.4, b - 1.4, -5.0, -0.9, 4.2, 9.0)],
    )];
    for [u_, v_] in [[-b + 3.6, -3.0], [b - 3.8, -2.8]] {
        m.push(&cyl(u_, v_, 4.0, 1.5, 0.55, 20) - &cyl(u_, v_, 4.0, 0.8, 3.0, 16));
    }
    for (k, u_) in [(0, -4.4), (3, 0.0), (0, 4.4)] {
        m.push(mark(cfg, k, 1.9, -7.0, -6.0, false, None).translate(u_, 0.0, 2.9));
    }
    for [u_, q] in [[-1.6, 14.5], [2.2, 13.0]] {
        m.extend([
            hull_points(
                &[
                    [-1.1, -3.2, 3.8],
                    [1.1, -3.2, 3.8],
                    [0.0, -2.6, 3.8],
                    [0.0, -3.8, 3.8],
                    [-1.1, -0.9, q],
                    [1.1, -0.9, q],
                    [0.0, -0.3, q],
                    [0.0, -1.5, q],
                ]
                .into_iter()
                .map(|[a, v_, z]| v(u_ + a, v_, z))
                .collect::<Vec<_>>(),
            ),
            chain(&[v(u_ - 1.9, -1.0, q), v(u_ + 1.9, -1.0, q)], &[0.7], 10),
            rod(v(u_, -0.9, q), v(u_, -0.3, q + 3.4), 0.7, 12),
            ball(cfg, u_, -0.3, q + 3.6, 0.95, [1.0, 1.0, 1.0], 12),
        ]);
    }
    union(&m).translate(0.0, 0.0, PH)
}

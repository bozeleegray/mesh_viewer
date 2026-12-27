//! Soul Prison (#237), 3x2. Pieces: base, roof.
use crate::geom::{linspace, v};
use crate::kits::infernal::{
    basalt_face, bones, claw, edge_irons, frieze, hip_cover, hook, inner, iron_chain, lava_plate, maw, outer, slab_floor, slit,
    soul_face, tip, torch, wall_joints, wraith, ZG,
};
use crate::kits::underdark::{ball, frustum, inset, lathe, seat_hole, shackles, turn};
use crate::kits::village::{arange, bx, cyl, cyl_x, diff, face_mut, face_ops, hull_points, minmax, nonzero, rod, sign, union};
use crate::kits::village_props::skull;
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(237);
    let zw = 45.0;
    let r = [-35.0, 35.0, -22.3, 22.3];
    // (-32, 32, -19.3, 19.3)
    let inn = inset(r, 3.0);
    let lim = bx(-37.9, 37.9, -25.2, 25.2, 0.0, 200.0);
    let m = vec![
        lava_plate(cfg, 37.9, 25.2, &mut rng, 5.6, &bx(r[0], r[1], r[2], r[3], 0.0, 9.0)),
        bx(r[0], r[1], r[2], r[3], 0.0, zw),
    ];
    // door axis, width, height
    let (du, dw, dh) = (-5.4, 14.0, 37.5);
    let mut cut = [
        seat_hole(inn, ZG, zw, 1.7),
        vec![
            slab_floor(cfg, inn, &mut rng, 0x61d57fdccb9912ab5389e),
            wall_joints(cfg, inn, ZG, zw - 2.5, &mut rng, ["front", "back", "left", "right"], 5.0),
        ],
    ]
    .concat();
    let (mut add, mut tex) = (Vec::new(), Vec::new());
    // openings: (face, u, z0, w, h); u is face-local
    let mut wins = vec![("front", 17.0, 20.0, 4.0, 14.0), ("front", 27.0, 20.0, 4.0, 14.0), ("front", -27.0, 20.0, 4.0, 14.0)];
    for u_ in [-24.0, -8.0, 8.0, 24.0] {
        wins.push(("back", u_, 20.0, 4.0, 14.0));
    }
    wins.extend([("left", 6.6, 20.0, 4.0, 14.0), ("right", -6.6, 20.0, 4.0, 14.0)]);
    let mut fc = vec![("front", Vec::new()), ("back", Vec::new()), ("left", Vec::new()), ("right", Vec::new())];
    let [dr, dc] = maw(cfg, dw, dh, 3.0, 0.6, 3.4, false, du);
    // joined after the openings are cut
    let mut ins = vec![outer(&dr, "front", r)];
    cut.push(outer(&dc, "front", r));
    face_mut(&mut fc, "front").push(pointed_shape(cfg, du, ZG - 1.0, dw, dh + 1.0, -9.0, 9.0, 2.6, None));
    for (f, u_, z0, w, h) in wins.iter().copied() {
        let [a, c] = slit(cfg, u_, z0, w, h, 3.0);
        ins.push(outer(&a, f, r));
        cut.push(outer(&c, f, r));
        face_mut(&mut fc, f).extend([
            pointed_shape(cfg, u_, z0, w, h, -9.0, 9.0, 2.2, None),
            bx(u_ - w / 2.0 - 1.7, u_ + w / 2.0 + 1.7, -9.0, 9.0, z0 - 3.0, z0 + 0.1),
        ]);
    }
    // trapped faces in the outer walls
    let souls = vec![
        (
            "front",
            vec![
                [17.0, 9.6, 1.0, 1.0, -5.0],
                [28.6, 8.0, 0.0, 1.0, 12.0],
                [-21.6, 11.0, 0.0, 1.0, -8.0],
                [-28.6, 8.0, 2.0, 1.0, 6.0],
                [22.0, 28.5, 0.0, 0.9, 8.0],
                [-20.4, 27.0, 0.0, 0.85, -6.0],
                [8.2, 32.0, 0.0, 0.9, -14.0],
            ],
        ),
        (
            "back",
            vec![
                [-24.0, 9.6, 1.0, 1.0, 6.0],
                [-8.6, 8.6, 0.0, 1.0, -10.0],
                [0.0, 25.0, 1.0, 1.0, 0.0],
                [8.0, 9.4, 2.0, 1.0, 5.0],
                [24.4, 9.4, 1.0, 1.0, -6.0],
                [-16.0, 29.0, 0.0, 0.95, 9.0],
                [16.0, 28.6, 2.0, 0.95, -8.0],
            ],
        ),
        (
            "left",
            vec![
                [-10.0, 10.0, 1.0, 1.0, 5.0],
                [6.4, 9.4, 0.0, 1.0, -8.0],
                [-10.0, 27.0, 2.0, 1.0, -5.0],
                [15.6, 24.0, 0.0, 0.9, 6.0],
            ],
        ),
        (
            "right",
            vec![
                [10.0, 10.0, 1.0, 1.0, -5.0],
                [-6.4, 9.4, 2.0, 1.0, 8.0],
                [10.0, 27.0, 0.0, 1.0, 5.0],
                [-15.6, 24.0, 0.0, 0.9, -6.0],
            ],
        ),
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
        add.push(outer(&frieze(cfg, l, zw - 6.65, 5.0 * i as f64, 3.6, 5.2, 0.6), f, r));
    }
    for (f, us, big_h) in [
        ("front", vec![-16.9, 12.2], 40.0),
        ("back", vec![-16.0, 0.0, 16.0], 23.0),
        ("left", vec![-2.0], 38.0),
        ("right", vec![2.0], 38.0),
    ] {
        for u_ in us.iter().copied() {
            add.push(outer(
                &claw(cfg, if nonzero(u_, (f != "back") as i64 as f64) != 0.0 { big_h } else { 17.0 }, 2.1, 2.1, 1.0)
                    .translate(u_, 0.0, 0.0),
                f,
                r,
            ));
        }
    }
    add.push(edge_irons(cfg, r, ZG - 0.3, zw - 0.02, 0.9));
    // chains swagged between iron rings on the front
    for [a, b] in [[[-32.0, 36.4], [-22.0, 36.4]], [[14.0, 37.0], [31.0, 37.0]]] {
        add.push(outer(
            &union(
                &[
                    [a, b].into_iter().map(|p| ball(cfg, p[0], -0.6, p[1], 1.15, [1.0, 1.0, 1.0], 14)).collect::<Vec<_>>(),
                    vec![iron_chain(cfg, v(a[0], -1.5, a[1]), v(b[0], -1.5, b[1]), 1.6, None)],
                ]
                .concat(),
            ),
            "front",
            r,
        ));
    }
    // cells: four at the back, one on each side; partitions, grates, chains and their souls
    // grate lines
    let (yb, xs) = (7.0, 18.6);
    let big_h = 27.0;
    let mut part = [-16.0, 0.0, 16.0]
        .into_iter()
        .map(|x| bx(x - 1.1, x + 1.1, yb - 1.0, inn[3] + 0.2, ZG - 0.2, ZG + big_h + 1.6))
        .collect::<Vec<_>>();
    for s in [-1.0, 1.0] {
        part.push(bx(
            minmax(s * (xs - 1.3), s * (inn[1] + 0.2))[0],
            minmax(s * (xs - 1.3), s * (inn[1] + 0.2))[1],
            yb - 1.2,
            yb + 1.2,
            ZG - 0.2,
            ZG + big_h + 1.6,
        ));
    }
    // posts where the grates meet
    for s in [-1.0, 1.0] {
        part.extend([
            bx(s * xs - 1.7, s * xs + 1.7, yb - 1.7, yb + 1.7, ZG - 0.2, ZG + big_h + 2.4),
            hook(
                cfg,
                &[
                    v(s * xs, yb, ZG + big_h + 2.0),
                    v(s * xs + 1.2, yb - 1.2, ZG + big_h + 6.0),
                    v(s * xs - 1.0, yb + 0.6, ZG + big_h + 9.0),
                ],
                1.4,
                tip(cfg),
                8,
                12,
            ),
        ]);
    }
    for x in [-16.0, 0.0, 16.0] {
        part.push(hook(
            cfg,
            &[v(x, yb, ZG + big_h + 1.2), v(x, yb - 1.6, ZG + big_h + 4.0), v(x, yb, ZG + big_h + 7.0)],
            1.2,
            tip(cfg),
            7,
            12,
        ));
    }
    ins.extend(part);
    for [x, u_] in [[-24.6_f64, 0.4], [-8.0, 0.0], [8.0, 0.0], [24.6, -0.4]] {
        ins.push(grate(cfg, if x.abs() < 20.0 { 14.2 } else { 14.0 }, big_h, [u_, 7.4], ZG).translate(x, yb, 0.0));
    }
    let ly = yb - 1.0 - inn[2];
    for s in [-1.0, 1.0] {
        ins.push(grate(cfg, ly + 0.4, big_h, [s * 3.0, 7.8], ZG).rotate(0.0, 0.0, 90.0 * s).translate(
            s * xs,
            (inn[2] + yb - 1.0) / 2.0,
            0.0,
        ));
    }
    ins.extend([
        wraith(cfg, -24.4, 13.4, -6.0, 0.0, ZG, 1.0),
        wraith(cfg, 8.2, 13.6, 10.0, 1.0, ZG, 1.0),
        wraith(cfg, 25.6, -5.4, -90.0, 0.0, ZG, 1.0),
        wraith(cfg, -8.6, 14.0, -12.0, 1.0, ZG, 0.9),
    ]);
    ins.extend([bones(cfg, 24.4, 13.4, &mut rng, ZG), bones(cfg, -25.0, -11.6, &mut rng, ZG)]);
    // shackles on the cell walls, under the windows
    for x in [-27.6, -8.0, 8.0, 27.8] {
        ins.push(shackles(cfg, x, inn[3], 17.0, 5.0, 0.0));
    }
    ins.extend([
        shackles(cfg, inn[0], 0.6, 21.0, 6.6, 90.0),
        shackles(cfg, inn[1], 1.4, 15.0, 5.0, -90.0),
        shackles(cfg, inn[0], -14.6, 21.0, 6.6, 90.0),
    ]);
    for (f, fs) in [
        (
            "back",
            vec![
                [-16.4 + 8.0 + 4.6, 26.0, 0.0, 0.8, 0.0],
                [12.6, 27.0, 0.0, 0.8, 0.0],
                [-19.4, 28.0, 0.0, 0.8, 0.0],
                [19.4, 28.0, 0.0, 0.8, 0.0],
            ],
        ),
        (
            "front",
            vec![
                [-7.6, 30.0, 1.0, 0.9, 6.0],
                [17.0, 12.0, 0.0, 0.9, -8.0],
                [24.4, 13.0, 1.0, 0.9, 5.0],
                [-24.4, 14.0, 2.0, 0.9, 0.0],
            ],
        ),
        ("left", vec![[-6.0, 11.0, 1.0, 0.9, 4.0], [4.0, 30.0, 0.0, 0.9, 0.0]]),
        ("right", vec![[-12.0, 12.0, 1.0, 0.9, -4.0], [12.6, 13.0, 0.0, 0.9, 6.0], [-13.0, 29.0, 0.0, 0.9, 0.0]]),
    ] {
        for q in fs.iter().copied() {
            ins.push(inner(&soul_face(cfg, q[0], q[1], q[2] as i64, q[3], q[4]), f, inn));
        }
    }
    ins.extend([warden_desk(cfg, 12.8, -3.6), inner(&winch(cfg, ZG + 32.0), "front", inn).translate(8.6, 0.0, 0.0)]);
    ins.push(inner(&torch(cfg, ZG + 22.0).translate(-15.2 + 0.4, 0.0, 0.0), "front", inn));
    let base = &union(&[vec![diff(&union(&[m, tex, add].concat()), &cut)], ins].concat()) ^ &lim;
    // roof
    let rd = [-19.0, 19.0, -1.7, 1.7];
    let [roof, core] = hip_cover(cfg, r, inn, zw, 25.0, rd, &mut rng, 6, 1.7, 1.7, [vec![-20.0, -7.0, 7.0, 20.0], Vec::new()]);
    let zt = zw + 28.0;
    let mut x = vec![
        frustum(&[-20.0, 20.0, -2.4, 2.4], zt - 2.0, &[-20.0, 20.0, -2.4, 2.4], zt - 0.4),
        frustum(&[-20.0, 20.0, -2.4, 2.4], zt - 0.41, &[-19.0, 19.0, -1.3, 1.3], zt + 1.2),
    ];
    for (i, q) in linspace(-15.0, 15.0, 7).enumerate() {
        let h = if i % 2 != 0 { 8.5 } else { 5.4 };
        x.extend([
            ball(cfg, q, 0.0, zt + 0.8, 1.6, [1.1, 1.0, 0.7], 14),
            hook(cfg, &[v(q, 0.0, zt), v(q + 0.5, 0.6, zt + h * 0.6), v(q - 0.4 * sign(q), 0.0, zt + h)], 1.25, tip(cfg), 8, 12),
        ]);
    }
    for s in [-1.0, 1.0] {
        x.push(hook(
            cfg,
            &[v(s * 18.5, 0.0, zt - 0.6), v(s * 24.5, 0.0, zt + 1.0), v(s * 22.5, 0.0, zt + 10.0)],
            1.9,
            tip(cfg),
            11,
            14,
        ));
    }
    // dormers: a soul screams out of a pointed gable on both long sides
    for s in [-1.0, 1.0] {
        let g = vec![
            pointed_shape(cfg, 0.0, zw + 5.0, 9.0, 13.0, -17.4, -4.0, 1.2, None),
            hull_points(
                &[
                    [[-6.4, zw + 4.4], [6.4, zw + 4.4], [-6.0, zw + 5.8], [6.0, zw + 5.8]]
                        .into_iter()
                        .map(|[q, z]| v(q, -17.8, z))
                        .collect::<Vec<_>>(),
                    [[-6.4, zw + 4.4], [6.4, zw + 4.4], [-6.0, zw + 5.8], [6.0, zw + 5.8]]
                        .into_iter()
                        .map(|[q, z]| v(q, -8.0, z))
                        .collect::<Vec<_>>(),
                ]
                .concat(),
            ),
        ];
        let g = diff(&union(&g), &[pointed_shape(cfg, 0.0, zw + 5.9, 8.4, 11.6, -30.0, -16.2, 0.0, None)]);
        let g = union(
            &[
                vec![g, soul_face(cfg, 0.0, zw + 11.4, 0, 1.15, 0.0).translate(0.0, -16.4, 0.0)],
                [-1.0, 1.0]
                    .into_iter()
                    .map(|q| {
                        hook(
                            cfg,
                            &[v(q * 5.0, -15.6, zw + 13.0), v(q * 9.0, -16.4, zw + 14.0), v(q * 7.6, -16.0, zw + 20.0)],
                            1.35,
                            tip(cfg),
                            9,
                            12,
                        )
                    })
                    .collect::<Vec<_>>(),
            ]
            .concat(),
        );
        x.push(turn(&g, 0.0, 0.0, if s < 0.0 { 0.0 } else { 180.0 }));
    }
    let roof = &union(&[roof, diff(&union(&x), &[core])]) ^ &(&lim ^ &bx(-99.0, 99.0, -99.0, 99.0, zw - 1.7, 200.0));
    Ok(Built { pieces: vec![("base", base), ("roof", roof)], info: Vec::new() })
}

/// Barred iron cell front along x, centerd on x = 0, y = 0: sill, two cross rails, spiked head rail. gate: (u, w) of the
/// barred door in it, with stiles, hinges and a skull lock.
fn grate(cfg: &Cfg, l: f64, h: f64, gate: [f64; 2], z0: f64) -> Manifold {
    let r = cfg.pick(0.62, 0.72);
    let mut m =
        vec![bx(-l / 2.0, l / 2.0, -1.1, 1.1, z0 - 0.3, z0 + 1.3), bx(-l / 2.0, l / 2.0, -1.0, 1.0, z0 + h - 1.8, z0 + h)];
    for f in [0.33, 0.67] {
        m.push(bx(-l / 2.0, l / 2.0, -0.75, 0.75, z0 + h * f, z0 + h * f + 1.3));
    }
    let n = ((l / 2.75).round_ties_even() as i64).max(2);
    let p = l / n as f64;
    for k in 0..n {
        let x = -l / 2.0 + p * (k as f64 + 0.5);
        m.extend([
            cyl(x, 0.0, z0, r, h, 12),
            hull_points(
                &[
                    [[-0.85, 0.0], [0.85, 0.0], [0.0, 0.85], [0.0, -0.85]]
                        .into_iter()
                        .map(|[a, b]| v(x + a, b, z0 + h - 0.05))
                        .collect::<Vec<_>>(),
                    {
                        let mut list = Vec::new();
                        for a in [-0.3, 0.3] {
                            for b in [-0.3, 0.3] {
                                list.push(v(x + a, b, z0 + h + 2.3));
                            }
                        }
                        list
                    },
                ]
                .concat(),
            ),
        ]);
    }
    let [u_, w] = gate;
    for s in [-1.0, 1.0] {
        m.push(bx(u_ + s * w / 2.0 - 0.9, u_ + s * w / 2.0 + 0.9, -1.2, 1.2, z0, z0 + h - 0.4));
        for f in [0.1, 0.24, 0.5, 0.8, 0.93] {
            m.push(ball(cfg, u_ + s * w / 2.0, -1.2, z0 + h * f, 0.62, [1.0, 1.0, 1.0], 10));
        }
    }
    for f in [0.12, 0.78] {
        m.push(cyl(u_ - w / 2.0, -1.3, z0 + h * f, 0.95, 3.0, 14));
    }
    m.extend([
        bx(u_ + w / 2.0 - 3.3, u_ + w / 2.0 + 0.9, -1.4, 1.2, z0 + h * 0.4, z0 + h * 0.4 + 4.8),
        skull(cfg, u_ + w / 2.0 - 1.2, -1.5, z0 + h * 0.4 + 2.4, 2.6, 0.0),
    ]);
    union(&m)
}

/// Desk 8 x 15 mm, its front towards -x: ledger, inkwell, candle and skull; two claw-footed pedestals.
fn warden_desk(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let (w, l, h) = (3.8, 7.2, 9.6);
    let t = cfg.fdm_min(1.3, 1.4);
    let mut m = vec![
        bx(-w, w, -l, l, h - t, h),
        bx(-w + 0.6, w - 0.6, -l + 0.5, -l + 4.6, -0.3, h),
        bx(-w + 0.6, w - 0.6, l - 4.6, l - 0.5, -0.3, h),
        bx(w - 2.0, w - 0.7, -l + 1.0, l - 1.0, 2.6, h),
    ];
    for s in [-1.0, 1.0] {
        for zz in [1.2, 4.6] {
            m.extend([
                bx(-w + 0.15, -w + 1.0, s * (l - 2.55) - 1.6, s * (l - 2.55) + 1.6, zz, zz + 2.7),
                ball(cfg, -w + 0.1, s * (l - 2.55), zz + 1.35, 0.62, [1.0, 1.0, 1.0], 10),
            ]);
        }
    }
    let led = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            hull_points(&{
                let mut list = Vec::new();
                for q in [-1.9, 1.9] {
                    for [a, z] in [[0.0, 0.0], [3.0, 0.0], [2.8, 0.95], [0.3, 0.6]] {
                        list.push(v(q, s * a, z));
                    }
                }
                list
            })
        })
        .collect::<Vec<_>>();
    let ln = if !cfg.fdm {
        {
            let mut list = Vec::new();
            for s in [-1.0, 1.0] {
                for q in [-1.1, -0.3, 0.5, 1.3] {
                    list.push(bx(q - 0.15, q + 0.15, s * 1.6 - 1.0, s * 1.6 + 1.0, 0.45, 2.0));
                }
            }
            list
        }
    } else {
        Vec::new()
    };
    m.push(diff(&union(&led), &ln).rotate(0.0, 0.0, 8.0).translate(-0.6, 0.4, h - 0.1));
    m.extend([
        lathe(cfg, &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.2], [0.6, 1.6], [0.0, 1.6]], 1.8, 4.6, h - 0.1, 16),
        skull(cfg, 0.2, -5.0, h + 1.4, 2.8, -90.0),
    ]);
    m.push(lathe(
        cfg,
        &[[0.0, 0.0], [1.3, 0.0], [1.3, 0.5], [0.75, 0.6], [0.75, 3.0], [0.45, 4.2], [0.0, 4.4]],
        -2.2,
        5.4,
        h - 0.1,
        16,
    ));
    union(&m).translate(x, y, ZG)
}

/// Chain winch against the front wall (local: wall face y = 0, room towards -y): drum between two clawed cheeks, a spoked
/// hand wheel, and the chain up to a horned pulley block at zt.
fn winch(cfg: &Cfg, zt: f64) -> Manifold {
    let (y, z) = (-3.6, ZG + 9.0);
    let mut m = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            hull_points(&{
                let mut list = Vec::new();
                for a in [-0.8, 0.8] {
                    for [b, q] in [[0.4, ZG - 0.3], [-6.0, ZG - 0.3], [y - 1.4, z + 1.8], [y + 1.4, z + 1.8], [0.4, z + 0.5]] {
                        list.push(v(s * 3.6 + a, b, q));
                    }
                }
                list
            })
        })
        .collect::<Vec<_>>();
    m.extend([cyl_x(y, z, 1.9, -3.8, 3.8, 24), cyl_x(y, z, 0.95, -4.8, 6.4, 14)]);
    for q in [-1.9, -0.6, 0.7, 2.0] {
        m.push(cyl_x(y, z, 2.45, q - 0.65, q + 0.65, 20));
    }
    let (big_r, r) = (3.9, cfg.pick(0.6, 0.72));
    let mut whl = [
        vec![&cyl_x(y, z, big_r, 5.2, 6.6, 32) - &cyl_x(y, z, big_r - 1.25, 0.0, 9.0, 32)],
        arange(0.0, 6.0, 1.0)
            .into_iter()
            .map(|x| x * PI)
            .map(|x| x / 3.0)
            .map(|x| x + 0.3)
            .map(|a| rod(v(5.9, y, z), v(5.9, y + (big_r + 1.0) * a.cos(), z + (big_r + 1.0) * a.sin()), r, 10))
            .collect::<Vec<_>>(),
    ]
    .concat();
    for a in arange(0.0, 6.0, 1.0).into_iter().map(|x| x * PI).map(|x| x / 3.0).map(|x| x + 0.3) {
        whl.push(ball(cfg, 5.9, y + (big_r + 1.0) * a.cos(), z + (big_r + 1.0) * a.sin(), 0.85, [1.0, 1.0, 1.0], 10));
    }
    whl.push(cyl_x(y, z, 1.4, 5.0, 6.9, 16));
    m.extend(whl);
    m.push(iron_chain(cfg, v(0.0, y + 1.6, z + 1.4), v(0.01, y + 1.9, zt - 0.8), 0.0, None));
    m.extend([
        hull_points(&{
            let mut list = Vec::new();
            for a in [-1.5, 1.5] {
                for [b, q] in [[0.4, zt - 3.4], [0.4, zt + 2.4], [y + 0.6, zt - 0.6], [y + 0.6, zt + 1.8]] {
                    list.push(v(a, b, q));
                }
            }
            list
        }),
        cyl_x(y + 1.2, zt + 0.2, 1.9, -1.9, 1.9, 22),
    ]);
    for s in [-1.0, 1.0] {
        m.push(hook(
            cfg,
            &[v(s * 1.0, -1.2, zt + 1.6), v(s * 3.4, -1.6, zt + 2.0), v(s * 3.2, -1.4, zt + 5.4)],
            0.95,
            tip(cfg),
            7,
            10,
        ));
    }
    union(&m)
}

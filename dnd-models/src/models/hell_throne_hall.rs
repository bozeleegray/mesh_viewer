//! Archdevil's Throne Hall (#232), 3x3. The notes are in `dnd-minis/src/village/hell_citadel.py`.
use crate::geom::{linspace, v, M3, V3};
use crate::kits::infernal::{
    basalt_face, basalt_plate, bone, brazier, claw_buttress, columns, crack, extrude, fanged_arch, horn, horned_skull,
    horned_spire, iron_chain, jag, lava_pool, mark, oct_faces, octagon, pave, rect, ring_bolt, sinew, spike, PH,
};
use crate::kits::underdark::{ball, lathe, turn};
use crate::kits::village::{bx, diff, hull, hull_points, make_room, minmax, place, section, union, CLEAR, T};
use crate::kits::village_walls::{pointed_shape, roof_rows};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::{CrossSection, JoinType};

/// outer faces of the hall
const HY0: f64 = -33.4;
/// outer faces of the hall
const HY1: f64 = 36.0;
/// outer faces of the hall
const HX: f64 = 36.0;
/// wall top
const HW: f64 = 43.0;
/// hall floor
const FZ: f64 = 3.6;
/// lava channels
const LX0: f64 = 26.0;
/// lava channels
const LX1: f64 = 30.2;
/// dais: center (0, DC) and radius
const DC: f64 = 7.9;
/// dais: center (0, DC) and radius
const DR: f64 = 25.5;
/// dais top
const DZ: f64 = 8.7;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(232);
    let yc = (HY0 + HY1) / 2.0;
    let (ix, iy0, iy1) = (HX - T, HY0 + T, HY1 - T);
    let plate = {
        let cracks_a =
            vec![jag([-36.0, -36.0], [-12.0, -35.4], &mut rng, 9, 0.6), jag([12.0, -35.4], [36.0, -36.0], &mut rng, 9, 0.6)];
        basalt_plate(cfg, 3.0, 3.0, &mut rng, &cracks_a, Some(&rect(-HX, HX, HY0, HY1)), 4.2, 0.2, PH)
    };
    let shell = diff(&bx(-HX, HX, HY0, HY1, 0.0, HW), &[bx(-ix, ix, iy0, iy1, FZ - 0.45, HW + 1.0)]);
    // wall faces, outside and inside
    let (dx, dy) = (2.0 * HX, HY1 - HY0);
    let mut tex = vec![
        basalt_face(cfg, dx - 0.6, PH, HW - 0.5, &mut rng, [2.8, 4.4], [6.0, 13.0], [0.1, 0.6], &[]).translate(0.0, HY0, 0.0),
        turn(
            &basalt_face(cfg, dx - 0.6, PH, HW - 0.5, &mut rng, [2.8, 4.4], [6.0, 13.0], [0.1, 0.6], &[])
                .translate(0.0, -HY1, 0.0),
            0.0,
            0.0,
            180.0,
        ),
    ];
    for s in [-1.0, 1.0] {
        tex.push(turn(
            &basalt_face(cfg, dy - 0.6, PH, HW - 0.5, &mut rng, [2.8, 4.4], [6.0, 13.0], [0.1, 0.6], &[]).translate(
                s * yc,
                -HX,
                0.0,
            ),
            0.0,
            0.0,
            90.0 * s,
        ));
    }
    tex.extend([
        basalt_face(cfg, 2.0 * ix - 0.6, FZ, HW - 3.6, &mut rng, [2.8, 4.4], [6.0, 13.0], [0.08, 0.35], &[])
            .mirror([0.0, 1.0, 0.0])
            .translate(0.0, iy0, 0.0),
        basalt_face(cfg, 2.0 * ix - 0.6, FZ, HW - 3.6, &mut rng, [2.8, 4.4], [6.0, 13.0], [0.08, 0.35], &[])
            .translate(0.0, iy1, 0.0),
    ]);
    for s in [-1.0, 1.0] {
        tex.push(turn(
            &basalt_face(cfg, iy1 - iy0 - 0.6, FZ, HW - 3.6, &mut rng, [2.8, 4.4], [6.0, 13.0], [0.08, 0.35], &[]).translate(
                s * yc,
                ix,
                0.0,
            ),
            0.0,
            0.0,
            -90.0 * s,
        ));
    }
    // openings
    let (mut fr, mut cu) = (Vec::new(), Vec::new());
    let (dw, dh) = (16.0, 32.0);
    let [door, _] = fanged_arch(
        cfg,
        dw,
        dh,
        -37.0,
        HY0 + 0.6,
        FZ,
        0.0,
        &[[20.0, 3.6], [33.0, 6.4], [45.0, 4.0], [54.0, 2.6]],
        true,
        &[1.6, 3.2, 4.6],
    );
    let dcut = pointed_shape(cfg, 0.0, FZ, dw, dh, -45.0, iy0 + 1.0, 0.0, None);
    let mut bars: Vec<Manifold> = Vec::new();
    let mb = cfg.pick(0.9, 1.1);
    let mut window = |u_: f64, a: f64, off: f64, z0: f64, w: f64, h: f64| {
        fr.push(turn(
            &union(&[
                pointed_shape(cfg, u_, z0, w, h, -off - 0.9, -off + 0.3, 1.5, None),
                hull_points(&{
                    let mut list = Vec::new();
                    for s in [-1.0, 1.0] {
                        for [q, y, z] in [
                            [w / 2.0 + 2.0, -off - 1.4, z0 - 1.2],
                            [w / 2.0 + 2.0, -off - 1.4, z0 + 0.1],
                            [w / 2.0 + 2.0, -off + 1.0, z0 + 0.1],
                            [w / 2.0 + 1.0, -off, z0 - 3.2],
                        ] {
                            list.push(v(u_ + s * q, y, z));
                        }
                    }
                    list
                }),
            ]),
            0.0,
            0.0,
            a,
        ));
        cu.push(turn(&pointed_shape(cfg, u_, z0, w, h, -off - 4.0, -off + T + 1.2, 0.0, None), 0.0, 0.0, a));
        bars.push(turn(
            &(&union(&[
                bx(u_ - mb / 2.0, u_ + mb / 2.0, -off + 0.7, -off + 1.7, z0 - 0.3, z0 + h),
                bx(
                    u_ - w / 2.0 - 0.3,
                    u_ + w / 2.0 + 0.3,
                    -off + 0.7,
                    -off + 1.7,
                    z0 + h * 0.4 - mb / 2.0,
                    z0 + h * 0.4 + mb / 2.0,
                ),
            ]) ^ &pointed_shape(cfg, u_, z0 - 0.3, w, h + 0.5, -off - 1.0, -off + 3.0, 0.3, None)),
            0.0,
            0.0,
            a,
        ));
    };
    for s in [-1.0, 1.0] {
        for y in [-20.4, 1.3, 23.0] {
            window(s * y, 90.0 * s, HX, 13.0, 6.0, 20.0);
        }
        window(s * 24.0, 0.0, -HY0, 13.0, 5.0, 18.0);
        window(s * 21.0, 180.0, HY1, 15.0, 5.0, 18.0);
    }
    let hall = diff(&union(&[vec![plate, shell], tex, fr].concat()), &[cu, vec![dcut]].concat());
    // floor with the lava channels, and the round dais
    let ch = [-1.0, 1.0]
        .into_iter()
        .map(|s| rect(minmax(s * LX0, s * LX1)[0], minmax(s * LX0, s * LX1)[1], iy0 + 1.4, iy1 - 0.4))
        .collect::<Vec<_>>();
    let chan = &ch[0] + &ch[1];
    let fl = rect(-ix, ix, iy0, iy1);
    let hall = union(&[
        diff(&union(&[hall, pave(cfg, &(&fl - &chan), FZ, &mut rng, 5.0, 0.25)]), &[extrude(&chan, 1.2, FZ + 2.0)]),
        &lava_pool(&chan, FZ - 2.0, &mut rng, 0.9) ^ &extrude(&chan.offset(0.05, JoinType::Round, 2.0, 0), 0.0, FZ + 0.5),
    ]);
    // kerbs
    let hall = union(
        &[
            vec![hall],
            [-1.0, 1.0]
                .into_iter()
                .map(|s| {
                    bx(
                        minmax(s * (LX1 - 0.1), s * (LX1 + 1.0))[0],
                        minmax(s * (LX1 - 0.1), s * (LX1 + 1.0))[1],
                        iy0 + 0.8,
                        iy1,
                        FZ - 0.5,
                        FZ + 0.9,
                    )
                })
                .collect::<Vec<_>>(),
            [-1.0, 1.0]
                .into_iter()
                .map(|s| {
                    bx(
                        minmax(s * (LX0 - 1.0), s * LX0)[0],
                        minmax(s * (LX0 - 1.0), s * LX0)[1],
                        iy0 + 0.8,
                        DC - 10.0,
                        FZ - 0.5,
                        FZ + 0.9,
                    )
                })
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let kx = LX0 - 0.3;
    let disc = |r: f64| {
        &(&CrossSection::circle(r, cfg.seg(128) as i32).translate(0.0, DC) + &rect(-r, r, DC, 60.0))
            ^ &rect(-kx, kx, -60.0, iy1 + 0.1)
    };
    let dais = (0..3)
        .map(|i| {
            extrude(&disc(DR + 2.6 * (2.0 - i as f64)), FZ - 0.4, FZ + 1.7 * (i as f64 + 1.0) - (if i == 2 { 0.45 } else { 0.0 }))
        })
        .collect::<Vec<_>>();
    let ring = CrossSection::circle(13.6, cfg.seg(96) as i32).translate(0.0, 5.0);
    let top = vec![
        pave(cfg, &(&disc(DR - 0.3) - &ring), DZ - 0.25, &mut rng, 5.0, 0.25),
        extrude(&ring.offset(-0.4, JoinType::Round, 2.0, 0), DZ - 0.6, DZ - 0.05),
    ];
    // face-local relief laid on the floor
    let flat = |m: &Manifold, z: f64| m.rotate(-90.0, 0.0, 0.0).translate(0.0, 5.0, z);
    let seal = vec![flat(&mark(cfg, 0, 12.0, -1.0, 1.0, true, Some(1.5)), DZ + 0.3)];
    let ray = [-70.0_f64, -25.0, 25.0, 70.0]
        .map(f64::to_radians)
        .into_iter()
        .map(|a| {
            crack(
                &jag([13.9 * a.sin(), 5.0 - 13.9 * a.cos()], [24.0 * a.sin(), 5.0 - 21.5 * a.cos()], &mut rng, 5, 0.8),
                DZ,
                1.3,
                0.9,
            )
        })
        .collect::<Vec<_>>();
    let hall = union(&[vec![hall, diff(&union(&[dais, top].concat()), &[seal, ray].concat())], bars].concat());
    // the door: surround, step, horned skull over the apex, chains to ring bolts, spikes and marks
    let mut deco = vec![
        &door - &bx(-HX, HX, iy0 + 0.01, 0.0, 0.0, 99.0),
        hull_points(&{
            let mut list = Vec::new();
            for s in [-1.0, 1.0] {
                for [q, y, z] in
                    [[11.5, -37.7, PH - 0.5], [11.5, -37.7, PH + 0.6], [10.5, HY0 + 1.0, PH + 0.6], [10.5, HY0 + 1.0, PH - 0.5]]
                {
                    list.push(v(s * q, y, z));
                }
            }
            list
        }),
        bx(-dw / 2.0 - 0.2, dw / 2.0 + 0.2, -36.6, HY0 + T, PH - 0.5, FZ),
    ];
    deco.push(horned_skull(cfg, 0.0, -34.4, FZ + dh + 1.6, 2.7, 0.0, true));
    for s in [-1.0, 1.0] {
        deco.extend([
            ring_bolt(cfg, s * 32.6, HY0 + 0.1, 40.0, 1.5),
            iron_chain(cfg, v(s * 10.4, -35.2, 32.0), v(s * 32.6, HY0 - 1.0, 38.6), 4.2, Some(1.35)),
        ]);
        deco.extend([
            claw_buttress(27.0, 3.6, 4.6).translate(s * 33.2, HY0, 0.0),
            claw_buttress(27.0, 3.6, 4.6).translate(s * 14.8, HY0, 0.0),
        ]);
        for k in [1] {
            deco.push(mark(cfg, k, 2.6, HY0 - 1.2, HY0 + 0.3, true, None).translate(s * 24.0, 0.0, 8.2));
        }
        for y in [-31.0, -9.6, 12.2, 33.6] {
            deco.push(turn(&claw_buttress(30.0, 1.85, 4.8).translate(s * y, -HX, 0.0), 0.0, 0.0, 90.0 * s));
        }
        for (k, y, z) in [(3, -20.4, 38.4), (2, 1.3, 38.4), (3, 23.0, 38.4)] {
            deco.push(turn(&mark(cfg, k, 2.7, -HX - 1.2, -HX + 0.3, true, None).translate(s * y, 0.0, z), 0.0, 0.0, 90.0 * s));
        }
        for x in [33.2, 12.6] {
            deco.push(turn(&claw_buttress(30.0, 1.85, 4.8).translate(s * x, -HY1, 0.0), 0.0, 0.0, 180.0));
        }
        deco.push(turn(
            &union(&[
                spike(cfg, v(s * 27.6, -HY1 + 0.3, 14.0), v(s * 27.6, -HY1 - 1.7, 23.0), 1.0),
                mark(cfg, 1, 2.7, -HY1 - 1.2, -HY1 + 0.3, true, None).translate(s * 21.0, 0.0, 38.0),
            ]),
            0.0,
            0.0,
            180.0,
        ));
        deco.push(columns(s * 36.2, -36.2, PH, &mut rng, 3.0, 5.0, 0.9));
    }
    deco.extend([
        turn(&mark(cfg, 2, 7.6, -HY1 - 1.6, -HY1 + 0.3, true, None), 0.0, 0.0, 180.0).translate(0.0, 0.0, 27.0),
        turn(&iron_chain(cfg, v(-10.2, -HY1 - 1.0, 17.5), v(10.2, -HY1 - 1.0, 17.5), 4.0, Some(1.35)), 0.0, 0.0, 180.0),
    ]);
    for s in [-1.0, 1.0] {
        deco.push(turn(&ring_bolt(cfg, s * 10.4, -HY1 + 0.1, 19.0, 1.5), 0.0, 0.0, 180.0));
    }
    // inside: claw columns with chains, fires by the door, banners and a great mark behind the throne
    let mut ins: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        for y in [-28.4, -9.6, 12.2, 31.0] {
            ins.push(claw_column(cfg, s, y));
        }
        for [a, b] in [[-28.4, -9.6], [-9.6, 12.2], [12.2, 31.0]] {
            ins.push(iron_chain(cfg, v(s * 30.4, a, FZ + 24.0), v(s * 30.4, b, FZ + 24.0), 4.0, Some(1.3)));
        }
        ins.push(brazier(cfg, s * 20.6, -25.8, FZ, &mut rng, 9.0, 3.0, 7.5));
    }
    for s in [-1.0, 1.0] {
        ins.push(mark(cfg, 3, 5.4, iy1 - 1.2, iy1 + 0.3, true, None).translate(s * 11.8, 0.0, 30.0));
    }
    for s in [-1.0, 1.0] {
        ins.push(sinew(
            cfg,
            &[
                v(s * 7.0, iy1 - 0.2, HW - 3.6),
                v(s * 5.4, iy1 - 0.4, 32.0),
                v(s * 6.8, iy1 - 0.4, 22.0),
                v(s * 5.8, iy1 - 0.2, DZ - 0.3),
            ],
            0.9,
            4,
        ));
    }
    let hall = &union(&[vec![hall], deco, ins].concat()) ^ &bx(-37.9, 37.9, -37.9, 37.9, 0.0, HW);
    let mut pieces = vec![("hall", hall), ("throne", throne(cfg)), ("roof", hall_roof(cfg, &mut rng))];
    make_room(&mut pieces, "hall", "throne", 60.0, 80.0);
    make_room(&mut pieces, "hall", "roof", 60.0, 80.0);
    make_room(&mut pieces, "roof", "throne", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Column on the side wall shaped as a claw: a knuckled finger that grips the wall head with three talons over the
/// lava, on a clawed foot.
fn claw_column(cfg: &Cfg, s: f64, y: f64) -> Manifold {
    let x = 32.2;
    let big_p = vec![
        v(s * x, y, FZ - 0.3),
        v(s * (x - 0.5), y, FZ + 7.0),
        v(s * (x + 0.1), y, FZ + 14.0),
        v(s * (x - 0.5), y, FZ + 21.0),
        v(s * (x - 0.2), y, FZ + 28.0),
    ];
    let mut out = [
        vec![horn(cfg, &big_p, 2.1, 1.7, 0, 18, 1.0)],
        big_p[1..].iter().copied().map(|p| ball(cfg, p[0], p[1], p[2], 2.45, [1.0, 1.0, 0.8], 18)).collect::<Vec<_>>(),
    ]
    .concat();
    out.push(
        &lathe(cfg, &[[0.0, 0.0], [3.0, 0.0], [2.6, 1.0], [2.0, 2.2], [0.0, 2.2]], s * x, y, FZ - 0.3, 20)
            ^ &bx(-HX + 1.0, HX - 1.0, -60.0, 60.0, 0.0, 99.0),
    );
    for q in [-1.0, 0.0, 1.0] {
        out.push(horn(
            cfg,
            &[
                v(s * (x - 0.4), y + q * 0.8, FZ + 27.0),
                v(s * (x - 1.4), y + q * 3.4, FZ + 31.0),
                v(s * (x - 2.6), y + q * 4.4, FZ + 35.0),
                v(s * (x - 4.6), y + q * 3.4, FZ + 38.4),
            ],
            1.5,
            0.5,
            0,
            14,
            1.0,
        ));
        out.push(horn(
            cfg,
            &[
                v(s * (x - 0.8), y + q * 1.0, FZ + 1.8),
                v(s * (x - 1.6), y + q * 2.6, FZ + 1.5),
                v(s * (x - 2.3), y + q * 3.4, FZ + 0.2),
            ],
            1.0,
            0.5,
            0,
            12,
            1.0,
        ));
    }
    union(&out)
}

/// Loose throne on the dais top, facing the door: seat between skull-ended arms, tall back with a mark, a crest of
/// horns and a fan of spikes behind it.
fn throne(cfg: &Cfg) -> Manifold {
    let (y0, y1, z) = (19.6, 32.6, DZ);
    let mut out = vec![bx(-10.0, 10.0, y0, y1, z, z + 1.6), bx(-8.6, 8.6, y0 + 1.6, y1, z + 1.5, z + 3.2)];
    out.push(hull_points(&{
        let mut list = Vec::new();
        for a in [-1.0, 1.0] {
            for [q, y, zz] in
                [[6.4, y0 + 3.2, z + 3.0], [6.4, y1 - 1.0, z + 3.0], [6.0, y0 + 3.6, z + 9.0], [6.0, y1 - 1.0, z + 9.0]]
            {
                list.push(v(a * q, y, zz));
            }
        }
        list
    }));
    out.push(diff(
        &hull_points(&{
            let mut list = Vec::new();
            for a in [-1.0, 1.0] {
                for y in [y0 + 3.9, y1 - 4.0] {
                    for zz in [z + 8.9, z + 10.0] {
                        list.push(v(a * 5.6, y, zz));
                    }
                }
            }
            list
        }),
        &[bx(-9.0, 9.0, y0 + 7.0, y0 + 7.4, z + 9.7, z + 11.0)],
    ));
    let back = vec![
        [-6.6, 3.0],
        [6.6, 3.0],
        [7.4, 22.0],
        [5.2, 27.0],
        [2.6, 24.5],
        [0.0, 31.0],
        [-2.6, 24.5],
        [-5.2, 27.0],
        [-7.4, 22.0],
    ];
    let b = Manifold::extrude(&section(&back), 3.0).rotate(90.0, 0.0, 0.0).translate(0.0, y1, z);
    let pan = Manifold::extrude(&section(&[[-4.8, 12.0], [4.8, 12.0], [5.4, 21.5], [0.0, 25.5], [-5.4, 21.5]]), 2.0)
        .rotate(90.0, 0.0, 0.0)
        .translate(0.0, y1 - 2.4, z);
    out.extend([diff(&b, &[pan]), mark(cfg, 2, 3.7, y1 - 3.2, y1 - 2.0, false, None).translate(0.0, 0.0, z + 18.4)]);
    for s in [-1.0, 1.0] {
        out.extend([
            hull_points(&{
                let mut list = Vec::new();
                for x in [6.0, 8.6] {
                    for [y, zz] in [[y0 + 3.0, z + 3.0], [y1 - 1.0, z + 3.0], [y0 + 3.0, z + 13.0], [y1 - 1.0, z + 14.2]] {
                        list.push(v(s * x, y, zz));
                    }
                }
                list
            }),
            horned_skull(cfg, s * 7.3, y0 + 3.6, z + 12.6, 1.8, 0.0, false),
        ]);
        out.push(horn(
            cfg,
            &[
                v(s * 6.4, y1 - 1.5, z + 24.0),
                v(s * 9.0, y1 - 2.0, z + 27.0),
                v(s * 9.6, y1 - 2.6, z + 31.0),
                v(s * 7.6, y1 - 3.0, z + 35.0),
            ],
            1.7,
            0.5,
            4,
            16,
            1.0,
        ));
        for q in [0.35, 0.75] {
            out.push(spike(
                cfg,
                v(s * 4.6 * q, y1 - 1.3, z + 22.0 + 4.0 * (1.0 - q)),
                v(s * (8.6 * q + 0.6), y1 - 1.3, z + 38.0 - 7.0 * q),
                0.95,
            ));
        }
        out.extend([
            horn(
                cfg,
                &[v(s * 8.4, y0 + 1.2, z + 1.2), v(s * 9.0, y0 + 0.9, z + 4.0), v(s * 8.2, y0 + 1.1, z + 6.6)],
                1.1,
                0.5,
                0,
                12,
                1.0,
            ),
            bone(cfg, v(s * 9.3, y0 + 4.5, z + 2.1), v(s * 9.3, y1 - 1.6, z + 2.1), 0.65),
        ]);
        for k in [3] {
            out.push(turn(&mark(cfg, k, 2.2, -8.6 - 0.7, -8.6 + 0.4, true, None), 0.0, 0.0, 90.0 * s).translate(
                0.0,
                (y0 + y1) / 2.0 + 1.0,
                z + 8.2,
            ));
        }
    }
    out.extend([
        turn(&mark(cfg, 0, 4.2, -y1 - 0.8, -y1 + 0.4, true, None), 0.0, 0.0, 180.0).translate(0.0, 0.0, z + 14.5),
        spike(cfg, v(0.0, y1 - 1.4, z + 28.0), v(0.0, y1 - 1.4, z + 41.0), 1.1),
    ]);
    &union(&out) ^ &bx(-13.0, 13.0, 0.0, 33.3, z, 200.0)
}

/// Ribbed pyramid roof with a central horned spire; the hollow under it is steeper than 45 degrees.
fn hall_roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let yc = (HY0 + HY1) / 2.0;
    let (hx, hy) = (HX, (HY1 - HY0) / 2.0);
    let (ov, z1) = (1.6, HW + 1.6);
    let (top, zt) = (6.2, HW + 36.0);
    let big_r = |ax: f64, ay: f64, z: f64| {
        let mut list = Vec::new();
        for a in [-1.0, 1.0] {
            for b in [-1.0, 1.0] {
                list.push([a * ax, yc + b * ay, z]);
            }
        }
        list
    };
    let ze = z1 + 1.2;
    let shape = vec![
        hull_points(
            &[big_r(hx - 0.1, hy - 0.1, HW), big_r(hx + ov, hy + ov, z1)].concat().into_iter().map(V3).collect::<Vec<_>>(),
        ),
        hull_points(
            &[big_r(hx + ov, hy + ov, z1 - 0.01), big_r(hx + ov, hy + ov, ze)].concat().into_iter().map(V3).collect::<Vec<_>>(),
        ),
        hull_points(&[big_r(hx + ov, hy + ov, ze - 0.01), big_r(top, top, zt)].concat().into_iter().map(V3).collect::<Vec<_>>()),
    ];
    let c = CLEAR;
    let (ix, iy) = (hx - T - c, hy - T - c);
    let lip = diff(
        &bx(-ix, ix, yc - iy, yc + iy, HW - 3.0, HW + 0.1),
        &[bx(-ix + 1.8, ix - 1.8, yc - iy + 1.8, yc + iy - 1.8, HW - 4.0, HW + 1.0)],
    );
    let hollow = vec![
        bx(-ix + 1.8, ix - 1.8, yc - iy + 1.8, yc + iy - 1.8, HW - 1.0, HW + 0.8),
        hull_points(
            &[big_r(ix - 1.8, iy - 1.8, HW + 0.79), big_r(1.2, 1.2, HW + 0.8 + (ix - 3.0) * 1.03)]
                .concat()
                .into_iter()
                .map(V3)
                .collect::<Vec<_>>(),
        ),
    ];
    // slabs on the four faces
    let clip = hull_points(&{
        let mut list = Vec::new();
        for dz in [-3.0, 1.5] {
            for [x, y, z] in [big_r(hx + ov, hy + ov, ze), big_r(top, top, zt)].concat() {
                list.push(v(x, y, z + dz));
            }
        }
        list
    });
    let mut tiles: Vec<Manifold> = Vec::new();
    for (k, [run, half]) in [[hy, hx], [hx, hy], [hy, hx], [hx, hy]].into_iter().enumerate() {
        let e = run + ov;
        let big_p = (zt - ze).atan2(e - top);
        let (dir, n) = (v(0.0, big_p.cos(), big_p.sin()), v(0.0, -big_p.sin(), big_p.cos()));
        let rows = roof_rows(cfg, 2.0 * (half + ov), (e - top) / big_p.cos(), "slab", rng, Some(6.6));
        let m = place(&rows, M3([dir, n, dir.cross(n)]), v(0.0, -e, ze));
        let wedge = hull_points(
            &[vec![v(0.0, 0.0, HW - 5.0), v(0.0, 0.0, zt + 9.0)], {
                let mut list = Vec::new();
                for a in [-1.0, 1.0] {
                    for z in [HW - 5.0, zt + 9.0] {
                        list.push(v(a * (half + ov + 0.6) * 1.0, -(e + 0.6), z));
                    }
                }
                list
            }]
            .concat(),
        );
        tiles.push(turn(&(&m ^ &wedge), 0.0, 0.0, 90.0 * k as f64).translate(0.0, yc, 0.0));
    }
    let body = union(&[shape, vec![&union(&tiles) ^ &clip]].concat());
    // ribs: on the hips and three to a face, each hooked over the eave and ending against the spire drum
    let mut ribs: Vec<Manifold> = Vec::new();
    for (k, [run, half]) in [[hy, hx], [hx, hy], [hy, hx], [hx, hy]].into_iter().enumerate() {
        let e = run + ov;
        for q in [-0.98_f64, -0.52, 0.0, 0.52] {
            let (a, b) = (v(q * (half + ov), -e, ze), v(q * top, -top, zt));
            let big_p = linspace(0.02, 1.0, 7).map(|f| a + (b - a) * f + v(0.0, -0.2, 0.5)).collect::<Vec<_>>();
            let r = if q.abs() > 0.9 { 1.35 } else { 1.1 };
            let bl = big_p
                .iter()
                .copied()
                .enumerate()
                .map(|(i, p)| ball(cfg, p[0], p[1], p[2], r * (1.0 - 0.25 * i as f64 / 6.0), [1.0, 1.0, 1.0], 12))
                .collect::<Vec<_>>();
            let mut m = bl.windows(2).map(|w| (&w[0], &w[1])).map(|(u_, v_)| hull(&[u_.clone(), v_.clone()])).collect::<Vec<_>>();
            // hooked crockets
            for i in [1, 3, 5] {
                let p = big_p[i as usize];
                m.push(horn(
                    cfg,
                    &[p, p + V3([0.0, -0.6, 1.9]), p + V3([0.0, -0.2, 4.6 - 0.4 * i as f64])],
                    r * 0.85,
                    cfg.pick(0.4, 0.55),
                    0,
                    12,
                    1.0,
                ));
            }
            ribs.push(turn(&union(&m), 0.0, 0.0, 90.0 * k as f64).translate(0.0, yc, 0.0));
        }
        // horns standing on the eave at the foot of each rib
        for q in [-0.98, -0.52, 0.0, 0.52] {
            let x = q * (half + ov - 1.2);
            ribs.push(
                turn(
                    &horn(
                        cfg,
                        &[
                            v(x, -e + 1.6, ze - 0.4),
                            v(x, -e + 1.35, ze + 3.0),
                            v(x * 0.985, -e + 1.7, ze + 6.0),
                            v(x * 0.96, -e + 2.8, ze + 8.4),
                        ],
                        1.4,
                        0.5,
                        0,
                        14,
                        1.0,
                    ),
                    0.0,
                    0.0,
                    90.0 * k as f64,
                )
                .translate(0.0, yc, 0.0),
            );
        }
    }
    let drum = vec![
        octagon(0.0, yc, zt - 4.0, zt + 3.0, 6.6, None),
        oct_faces(cfg, 0.0, yc, 6.6, zt - 1.0, zt + 2.6, rng, &[], [2.4, 3.2], [3.0, 4.0], [0.1, 0.4]),
        horned_spire(cfg, 0.0, yc, zt + 2.99, 6.6, 27.0, 1.0, 8, 5),
    ];
    let m = diff(&union(&[vec![body], ribs, drum].concat()), &hollow);
    let m = union(&[m, lip]);
    // ribs on the underside, seen when the roof is lifted
    let zi = HW + 0.8 + (ix - 3.0) * 1.03;
    let inner = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                list.push(hull(&[
                    ball(cfg, sx * (ix - 2.4), yc + sy * (iy - 2.4), HW + 1.4, 1.1, [1.0, 1.0, 1.0], 12),
                    ball(cfg, sx * 1.2, yc + sy * 1.2, zi - 0.6, 1.1, [1.0, 1.0, 1.0], 12),
                ]));
            }
        }
        list
    };
    &union(&[vec![m], inner].concat()) ^ &bx(-37.9, 37.9, -37.9, 37.9, 0.0, 300.0)
}

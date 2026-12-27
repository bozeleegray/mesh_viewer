//! Row-House Terrace (#215), 3x1. The notes are in `dnd-minis/src/village/capital_houses.py`.
use crate::geom::v;
use crate::kits::capital::{
    ashlar_face, balconette, bed, chest, column_door, cornice, faced_shell, hearth, houses_jar, pediment, plate, shelf, stool,
    table, xz_prism, ZG,
};
use crate::kits::mountain::{face_xf, flag_joints};
use crate::kits::village::{arange, bounds, bx, cyl, cyl_y, diff, hull, make_room, prism, rod, sphere, union, Opening, FLOOR, T};
use crate::kits::village_walls::{floorboards, gable_roof, lip_frame, stone_texture};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const DOOR_U: [f64; 3] = [-4.5, 3.5, 0.0];
/// raised ground floor (stoop top)
const RZS: f64 = 5.0;
/// house boundaries
const RXS: [f64; 4] = [-36.9, -12.3, 12.3, 36.9];
/// ground-story top
const RZ1: f64 = 39.0;
const RYF: f64 = -10.0;
const RYB: f64 = 11.4;
/// downpipes on the back face, just inside houses A and C
const PIPE_X: [f64; 2] = [-13.6, 13.6];
/// upper-story tops of houses A, B, C
const EAVE: [f64; 3] = [70.0, 64.0, 74.0];
const RYC: f64 = 0.7;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(215);
    let mut out = vec![("base", row_base(cfg, &mut rng))];
    for (k, name) in ["upper_a", "upper_b", "upper_c"].into_iter().enumerate() {
        out.push((name, row_upper(cfg, k as i64, &mut rng)));
    }
    for (k, name) in ["roof_a", "roof_b", "roof_c"].into_iter().enumerate() {
        out.push((name, row_roof(cfg, k as i64, &mut rng)));
    }
    let mut pieces = out;
    make_room(&mut pieces, "base", "upper_c", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Banded rustication: long, tall blocks with deep, wide joints.
fn rustic(cfg: &Cfg, l: f64, z0: f64, z1: f64, rng: &mut Rng, parity: i64) -> Manifold {
    stone_texture(l, z0, z1, rng, parity, [4.3, 4.5], [8.0, 11.0], cfg.pick(0.7, 0.9), [0.4, 0.5], false, 0.0)
}

/// Pilaster strips at both ends of a house front (y = RYF).
fn strips(x0: f64, x1: f64, z0: f64, z1: f64) -> Vec<Manifold> {
    vec![bx(x0, x0 + 1.8, RYF - 0.6, RYF + 0.01, z0, z1), bx(x1 - 1.8, x1, RYF - 0.6, RYF + 0.01, z0, z1)]
}

fn stoop(cfg: &Cfg, x: f64) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    for k in 0..3 {
        parts.push(bx(x - 5.0, x + 5.0, RYF - (3.0 - k as f64) * 0.85, RYF + 0.01, ZG - 0.4, ZG + (k as f64 + 1.0) * 1.0));
    }
    let pr = cfg.pick(0.55, 0.6);
    let rr = cfg.pick(0.5, 0.55);
    for s in [-1.0, 1.0] {
        let xx = x + s * 4.3;
        let (y_a, y_b) = (RYF - 1.75, RYF - 0.45);
        let (za, zb) = (ZG + 1.0, ZG + 3.0);
        parts.push(cyl(xx, y_a, za - 0.01, pr, 6.5, cfg.seg(16)));
        parts.push(sphere(0.9, cfg.seg(16)).translate(xx, y_a, za + 6.9));
        parts.push(cyl(xx, y_b, zb - 0.01, pr, 6.5, cfg.seg(16)));
        parts.push(rod(v(xx, y_a, za + 6.0), v(xx, y_b, zb + 6.0), rr, cfg.seg(16)));
        parts.push(cyl(xx, (y_a + y_b) / 2.0, ZG + 1.99, rr, 6.0, cfg.seg(16)));
    }
    union(&parts)
}

/// Cast downpipes on the back face (y = RYB) between z0 and z1, with brackets every 9 mm and,
/// at the top of the upper stories, a hopper head.
fn downpipes(cfg: &Cfg, z0: f64, z1: f64, xs: &[f64], hopper: bool) -> Vec<Manifold> {
    let r = cfg.pick(0.65, 0.75);
    let yc = RYB + r - cfg.pick(0.2, 0.25);
    let mut out: Vec<Manifold> = Vec::new();
    for x in xs.iter().copied() {
        out.push(cyl(x, yc, z0, r, z1 - z0, cfg.seg(16)));
        if !cfg.fdm {
            for zz in arange(z0 + 5.0, z1 - 2.0, 9.0) {
                out.push(
                    &cyl(x, yc, zz, r + 0.3, 0.6, cfg.seg(16)) ^ &bx(x - 2.0, x + 2.0, RYB - 0.1, RYB + 1.2, zz - 1.0, zz + 1.0),
                );
            }
        }
        if hopper {
            out.push(hull(&[
                bx(x - 1.1, x + 1.1, RYB - 0.2, RYB + 1.2, z1 - 3.2, z1 - 0.6),
                cyl(x, yc, z1 - 5.0, r, 0.01, cfg.seg(16)),
            ]));
        }
    }
    out
}

fn row_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let hy = 12.7;
    let mut parts = vec![plate(cfg, 38.1, hy, rng, 3.0)];
    let win_lo = |u_: f64| Opening { kind: "window", u: u_, z0: ZG + 15.0, w: 5.0, h: 11.0, ..Opening::default() };
    let house_ops = vec![
        vec![
            (
                "front",
                vec![Opening { kind: "arch_door", u: DOOR_U[0], z0: RZS, w: 8.0, h: 30.5, ..Opening::default() }, win_lo(6.0)],
            ),
            ("back", vec![win_lo(0.0)]),
            ("left", vec![win_lo(0.0)]),
        ],
        vec![
            ("front", vec![Opening { kind: "door", u: DOOR_U[1], z0: RZS, w: 8.0, h: 30.5, ..Opening::default() }, win_lo(-6.0)]),
            ("back", vec![win_lo(0.0)]),
        ],
        vec![
            ("front", vec![Opening { kind: "door", u: DOOR_U[2], z0: RZS, w: 8.0, h: 30.5, ..Opening::default() }]),
            ("back", vec![win_lo(0.0)]),
            ("right", vec![win_lo(0.0)]),
        ],
    ];
    for k in 0..3 {
        let (x0, x1) = (RXS[k as usize], RXS[(k + 1) as usize]);
        let faces = [
            vec!["front", "back"],
            if k == 0 { vec!["left"] } else { Vec::new() },
            if k == 2 { vec!["right"] } else { Vec::new() },
        ]
        .concat();
        let tex = |l: f64, i: i64, rng: &mut Rng| {
            if k == 1 {
                rustic(cfg, l, ZG, RZ1, rng, i.rem_euclid(2))
            } else {
                ashlar_face(cfg, l, ZG, RZ1, rng, i.rem_euclid(2), false)
            }
        };
        parts.push(faced_shell(
            cfg,
            x0,
            x1,
            RYF,
            RYB,
            ZG - 0.4,
            RZ1,
            ZG,
            &house_ops[k as usize],
            Some(&tex),
            rng,
            &faces,
            "stone",
        ));
        let fl = bx(x0 + T, x1 - T, RYF + T, RYB - T, ZG - 0.4, RZS);
        parts.push(diff(&fl, &flag_joints(cfg, x0 + T, x1 - T, RYF + T, RYB - T, RZS, rng, 4.0, &[])));
        parts.extend(strips(x0, x1, ZG - 0.4, RZ1));
        let xc = (x0 + x1) / 2.0;
        parts.push(stoop(cfg, xc + DOOR_U[k as usize]));
        parts.push(hearth(cfg, xc + (if k != 1 { -4.0 } else { 4.0 }), RYB - T, RZS, 1.0));
        let tx = xc + (if k != 1 { 3.0 } else { -4.0 });
        parts.push(table(cfg, tx, -1.0, RZS, 7.0, 5.0, 6.5));
        parts.extend([stool(cfg, tx - 2.0, 3.4, RZS, 4.5), stool(cfg, tx + 2.0, 3.4, RZS, 4.5)]);
        // wall shelf beside the back window
        let [sx0, sx1] = if k != 1 { [xc + 3.0, x1 - T] } else { [x0 + T, xc - 3.0] };
        parts.push(shelf(sx0, sx1, RYB - T, RZS + 14.0, 2.0, 1.0));
        for x in arange(sx0 + 1.2, sx1 - 0.6, 2.2) {
            parts.push(houses_jar(cfg, x, RYB - T - 1.1, RZS + 15.0, 0.8, 2.0));
        }
        // door leaf standing open inward, hinged on the jamb away from the window
        let dx = xc + DOOR_U[k as usize];
        let lt = cfg.pick(1.0, 1.3);
        let [xa, xb] = if k != 1 { [dx - 4.5, dx - 4.0 + lt] } else { [dx + 4.0 - lt, dx + 4.5] };
        let zl = RZS + (if k == 0 { 26.5 } else { 30.0 });
        let leaf = bx(xa, xb, RYF + T - 0.8, RYF + T + 8.0, RZS - 0.01, zl);
        // plank joints on the room side
        let xg = if k != 1 { xb - 0.01 } else { xa - cfg.pick(0.3, 0.5) + 0.01 };
        let leaf = diff(
            &leaf,
            &arange(RYF + T + 1.8, RYF + T + 7.4, 2.0)
                .into_iter()
                .map(|y| bx(xg, xg + cfg.pick(0.3, 0.5), y, y + cfg.pick(0.3, 0.5), RZS + 0.5, zl - 0.5))
                .collect::<Vec<_>>(),
        );
        parts.push(leaf);
    }
    parts.push(face_xf(&column_door(cfg, DOOR_U[2], RZS, 30.5), "front", RXS[2], RXS[3], RYF, RYB));
    parts.extend(downpipes(cfg, ZG - 0.01, RZ1, &PIPE_X, false));
    union(&parts)
}

/// Scored stucco: even, flush-looking blocks (0.12 mm proud) with narrow joints, as if lined
/// out in the render; separate blocks, so openings drop whole blocks.
fn scored(cfg: &Cfg, l: f64, z0: f64, z1: f64, rng: &mut Rng, course: f64) -> Manifold {
    stone_texture(l - 3.4, z0, z1, rng, 0, [course, course], [7.2, 7.2], cfg.pick(0.35, 0.55), [0.12, 0.12], false, 0.0)
}

fn row_upper(cfg: &Cfg, k: i64, rng: &mut Rng) -> Manifold {
    let (x0, x1) = (RXS[k as usize], RXS[(k + 1) as usize]);
    let xc = (x0 + x1) / 2.0;
    let zt = EAVE[k as usize];
    let z1 = RZ1;
    let wu = |u_: f64, w: f64, h: f64, kind: &'static str| Opening {
        kind: kind,
        u: u_,
        z0: z1 + 9.0,
        w: w,
        h: h,
        ..Opening::default()
    };
    let ops: Vec<(&'static str, Vec<Opening>)>;
    let faces: Vec<&'static str>;
    if k == 0 {
        ops = vec![
            ("front", vec![wu(-5.0, 5.0, 12.0, "window"), wu(5.0, 5.0, 12.0, "window")]),
            ("back", vec![wu(0.0, 5.0, 12.0, "window")]),
            ("left", vec![wu(0.0, 5.0, 12.0, "window")]),
        ];
        faces = vec!["front", "back", "left"];
    } else if k == 1 {
        ops = vec![
            (
                "front",
                vec![
                    Opening { kind: "window", u: -5.0, z0: z1 + 7.0, w: 5.0, h: 11.0, ..Opening::default() },
                    Opening { kind: "window", u: 5.0, z0: z1 + 7.0, w: 5.0, h: 11.0, ..Opening::default() },
                ],
            ),
            ("back", vec![Opening { kind: "window", u: 0.0, z0: z1 + 7.0, w: 5.0, h: 11.0, ..Opening::default() }]),
        ];
        faces = vec!["front", "back"];
    } else {
        ops = vec![
            (
                "front",
                [-7.5, 0.0, 7.5]
                    .into_iter()
                    .map(|u_| Opening { kind: "arch", u: u_, z0: z1 + 10.0, w: 3.8, h: 16.0, ..Opening::default() })
                    .collect::<Vec<_>>(),
            ),
            ("back", vec![wu(0.0, 5.0, 12.0, "window")]),
            ("right", vec![wu(0.0, 5.0, 12.0, "window")]),
        ];
        faces = vec!["front", "back", "right"];
    }
    let tex = |l: f64, i: i64, rng: &mut Rng| {
        if k == 1 {
            scored(cfg, l, z1 + 3.0, zt - 1.6, rng, 3.6)
        } else {
            ashlar_face(cfg, l, z1, zt, rng, i.rem_euclid(2), false)
        }
    };
    let shell = faced_shell(cfg, x0, x1, RYF, RYB, z1, zt, z1 + FLOOR, &ops, Some(&tex), rng, &faces, "stone");
    let shell = diff(&shell, &[floorboards(x1 - x0, RYB - RYF, FLOOR, T, 3.0).translate(xc, RYC, z1)]);
    let lip = lip_frame(x1 - x0, RYB - RYF, z1 + 0.01, 3.01, T, 1.6, 0.0).translate(xc, RYC, 0.0);
    let mut parts = [vec![shell, lip], strips(x0, x1, z1, zt)].concat();
    let fx = |m: &Manifold| face_xf(m, "front", x0, x1, RYF, RYB);
    let hw = (x1 - x0) / 2.0;
    parts.push(fx(&cornice(-hw, hw, zt, 1.2, 1.4)));
    if k == 1 {
        parts.push(fx(&cornice(-hw, hw, z1 + 2.4, 0.7, 1.2)));
        for u_ in [-5.0, 5.0] {
            parts.push(fx(&pediment(u_, z1 + 7.0 + 11.0 + 2.6, 9.4)));
            parts.push(fx(&balconette(cfg, u_, z1 + 6.0)));
        }
    }
    let zf = z1 + FLOOR;
    parts.push(bed(xc - 9.4, xc - 2.4, RYF + T + 1.0, RYB - T, zf));
    parts.push(chest(cfg, xc + 2.0, xc + 8.0, RYB - T - 3.6, RYB - T, zf, 3.4));
    // side table, candle
    parts.push(table(cfg, xc + 6.0, -4.6, zf, 3.4, 3.0, 5.4));
    parts.extend([
        cyl(xc + 6.0, -4.6, zf + 5.39, 0.8, 0.5, cfg.seg(16)),
        cyl(xc + 6.0, -4.6, zf + 5.88, cfg.pick(0.4, 0.5), 1.6, cfg.seg(12)),
    ]);
    parts.push(stool(cfg, xc + 6.0, -0.8, zf, 4.5));
    // downpipe to the higher eave
    if k != 1 {
        parts.extend(downpipes(cfg, z1, zt, &[if k == 0 { PIPE_X[0] } else { PIPE_X[1] }], true));
    }
    union(&parts)
}

/// Cut the knife-edge wedge of the gable triangles below the soffit of a gable_roof built with
/// no eave overhang (oe = 0): local frame, ridge along x, shell depth d, wall top hw.
fn trim_eave(r: &Manifold, d_: f64, hw: f64, sf: f64) -> Manifold {
    diff(
        r,
        &[
            bx(-200.0, 200.0, d_ / 2.0 - 1.45, d_ / 2.0 + 5.0, hw - 10.0, hw + sf),
            bx(-200.0, 200.0, -d_ / 2.0 - 5.0, -d_ / 2.0 + 1.45, hw - 10.0, hw + sf),
        ],
    )
}

/// Crow-stepped gable wall over a front-gabled 45-degree roof on a house x0..x1 with eaves at zt.
fn crow_steps(cfg: &Cfg, x0: f64, x1: f64, zt: f64, y0: f64, y1: f64, rng: &mut Rng, front: bool) -> Manifold {
    let hw = (x1 - x0) / 2.0;
    let xc = (x0 + x1) / 2.0;
    let tv = T / 45.0_f64.to_radians().cos();
    let ws = hw / 5.0;
    let mut steps: Vec<Manifold> = Vec::new();
    for i in 0..5 {
        let top = zt + (i as f64 + 1.0) * ws + tv + 1.0 + (if i == 4 { 1.6 } else { 0.0 });
        let (a, b) = (hw - (i as f64 + 1.0) * ws, hw - i as f64 * ws);
        if i == 4 {
            steps.push(bx(xc - b, xc + b, y0, y1, zt - 0.01, top));
        } else {
            steps.extend([bx(xc + a, xc + b, y0, y1, zt - 0.01, top), bx(xc - b, xc - a, y0, y1, zt - 0.01, top)]);
        }
    }
    let mut wall = union(&steps);
    if front {
        let tex = ashlar_face(cfg, x1 - x0, zt, zt + hw + tv + 4.0, rng, 0, false);
        let tex = &face_xf(&tex, "front", x0, x1, y0, y1)
            ^ &union(&[steps.iter().map(|s| s.translate(0.0, -1.0, 0.0)).collect::<Vec<_>>(), steps.clone()].concat());
        let tex = &tex ^ &bx(x0 + 0.01, x1 - 0.01, y0 - 1.0, y0 + 0.5, zt, zt + 40.0);
        let mut caps: Vec<Manifold> = Vec::new();
        for s in &steps {
            let [bx0, _, _, bx1, _, bz1] = bounds(s);
            caps.push(hull(&[
                bx(bx0, bx1, y0 - 0.0, y1, bz1 - 0.8, bz1 - 0.79),
                bx(bx0, bx1, y0 - 0.6, y1, bz1 - 0.01, bz1 + 0.4),
            ]));
        }
        let zo = zt + 6.5;
        let ring = &cyl_y(xc, zo, 3.6, y0 - 0.6, y0 + 0.3, cfg.seg(48)) - &cyl_y(xc, zo, 2.4, y0 - 1.0, y0 + 1.0, cfg.seg(48));
        wall = diff(&union(&[vec![wall, tex, ring], caps].concat()), &[cyl_y(xc, zo, 2.4, y0 - 2.0, y1 + 6.0, cfg.seg(48))]);
        let mf = cfg.pick(0.8, 1.0);
        wall = union(&[
            wall,
            bx(xc - mf / 2.0, xc + mf / 2.0, y0 + 0.6, y0 + 1.6, zo - 2.5, zo + 2.5),
            bx(xc - 2.5, xc + 2.5, y0 + 0.6, y0 + 1.6, zo - mf / 2.0, zo + mf / 2.0),
        ]);
    }
    wall
}

/// Gabled dormer with a round-headed window on the front slope of roof C (local frame:
/// house center at the origin, depth 22, 45-degree pitch).
fn dormer_c(cfg: &Cfg, hw: f64) -> Manifold {
    let half = (RYB - RYF) / 2.0;
    let yf = -5.0;
    let keep = prism(&[[-half - 3.0, hw - 3.0 + 0.0], [0.0, hw + half], [0.0, hw + 80.0], [-half - 3.0, hw + 80.0]], -60.0, 60.0);
    let body = &bx(-3.0, 3.0, yf, 0.0, hw + (half + yf) + 0.3, hw + 11.0) ^ &keep;
    let gable = xz_prism(&[[-3.5, hw + 10.9], [3.5, hw + 10.9], [0.0, hw + 14.4]], yf - 0.5, 0.0);
    let rec =
        &bx(-1.6, 1.6, yf - 1.0, yf + 1.2, hw + 6.4, hw + 8.8) + &cyl_y(0.0, hw + 8.8, 1.6, yf - 1.0, yf + 1.2, cfg.seg(48));
    let m = cfg.pick(0.5, 0.5);
    let bar = bx(-m, m, yf - 0.2, yf + 1.3, hw + 6.4, hw + 10.4);
    union(&[diff(&union(&[body, gable]), &[rec]), bar])
}

fn row_roof(cfg: &Cfg, k: i64, rng: &mut Rng) -> Manifold {
    let (x0, x1) = (RXS[k as usize], RXS[(k + 1) as usize]);
    let xc = (x0 + x1) / 2.0;
    let zt = EAVE[k as usize];
    let (w, dp) = (x1 - x0, RYB - RYF);
    if k == 0 {
        // over the hearth (world x = xc - 4)
        let (r, _) = gable_roof(cfg, dp, w, zt, rng, 45.0, "slate", 0.0, 0.0, T, "none", None, Some([4.0, 4.0, 4.0]), 3.0, None);
        let r = trim_eave(&r, w, zt, cfg.pick(0.9, 1.4));
        let r = r.rotate(0.0, 0.0, 90.0).translate(xc, RYC, 0.0);
        let cw = crow_steps(cfg, x0, x1, zt, RYF, RYF + T, rng, true);
        let bw = crow_steps(cfg, x0, x1, zt, RYB - T, RYB, rng, false);
        return union(&[r.clone(), cw, bw]);
    }
    if k == 1 {
        let gw = vec![Opening { kind: "round", u: 0.0, z0: zt + 4.0, w: 5.0, h: 5.0, ..Opening::default() }];
        // over the hearth (world x = xc + 4)
        let (r, info) =
            gable_roof(cfg, dp, w, zt, rng, 45.0, "slate", 0.0, 0.6, T, "none", Some(&gw), Some([4.0, -4.0, 4.0]), 3.0, None);
        let r = trim_eave(&r, w, zt, cfg.pick(0.9, 1.4));
        let r = r.rotate(0.0, 0.0, 90.0).translate(xc, RYC, 0.0);
        let top = info.ridge_top;
        let fin = union(&[
            bx(xc - 1.2, xc + 1.2, RYF - 0.6, RYF + 1.8, top - 1.0, top + 1.0),
            sphere(1.5, cfg.seg(24)).translate(xc, RYF + 0.6, top + 2.3),
        ]);
        let mut coping: Vec<Manifold> = Vec::new();
        for s in [-1.0, 1.0] {
            // FDM (#1126): 1.1 mm deep, so not a fin
            coping.push(xz_prism(
                &[[xc, top - 0.2], [xc + s * w / 2.0, zt + 0.0], [xc + s * w / 2.0, zt + 1.2], [xc, top + 1.0]],
                RYF - cfg.pick(0.6, 0.8),
                RYF + cfg.pick(0.01, 0.3),
            ));
        }
        return union(&[vec![r, fin], coping].concat());
    }
    // over the hearth, back slope
    let (r, _) = gable_roof(cfg, w, dp, zt, rng, 45.0, "slate", 0.0, 0.0, T, "stone", None, Some([-4.0, 4.0, 4.0]), 3.0, None);
    let r = trim_eave(&r, dp, zt, cfg.pick(0.9, 1.4));
    let dorm = dormer_c(cfg, zt).translate(xc, RYC, 0.0);
    let r = union(&[r.translate(xc, RYC, 0.0), dorm]);
    // balustraded parapet along the front
    let (y0, y1) = (RYF, RYF + 1.6);
    let br = cfg.pick(0.55, 0.6);
    let mut par = vec![bx(x0, x1, y0, y1, zt - 0.01, zt + 4.5), bx(x0, x1, y0 - 0.2, y1 + 0.2, zt + 8.5, zt + 9.7)];
    for x in [x0, x1 - 2.0, xc - 1.0] {
        par.push(bx(x, x + 2.0, y0, y1, zt - 0.01, zt + 9.7));
    }
    for x in [arange(x0 + 3.2, xc - 1.6, 1.9), arange(xc + 2.2, x1 - 2.4, 1.9)].concat() {
        par.push(cyl(x, (y0 + y1) / 2.0, zt + 4.49, br, 4.02, cfg.seg(16)));
    }
    union(&[vec![r], par].concat())
}

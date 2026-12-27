//! Grand Townhouse (#214), 2x2. The notes are in `dnd-minis/src/village/capital_houses.py`.
use crate::geom::{v, M3, V3};
use crate::kits::capital::{ashlar_face, bed, chest, dormer, faced_shell, houses_jar, plate, shelf, stool, table, FACES, ZG};
use crate::kits::village::{
    arange, bx, cyl, cyl_x, cyl_y, diff, hull, make_room, prism, prism_on, rod, union, Opening, FLOOR, T,
};
use crate::kits::village_walls::{floorboards, gable_roof, lip_frame, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// fronts of the ground, first and second stories: two 2 mm jetties
const TYF: [f64; 3] = [-19.0, -21.0, -23.0];
const TZ1: f64 = 38.0;
/// half width of every story
const TX: f64 = 23.0;
/// back face
const TYB: f64 = 23.0;
const TZ2: f64 = 68.0;
const EYE: M3 = M3([v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, 0.0, 1.0)]);
const TZ3: f64 = 96.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(214);
    let mut pieces = vec![
        ("ground", town_ground(cfg, &mut rng)),
        ("first", town_first(cfg, &mut rng)),
        ("second", town_second(cfg, &mut rng)),
        ("roof", town_roof(cfg, &mut rng)),
    ];
    make_room(&mut pieces, "ground", "first", 60.0, 80.0);
    make_room(&mut pieces, "first", "second", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Hanging shop sign on an iron bracket at x, wall face y0, arm at zt. Plate in the YZ plane.
fn houses_sign(cfg: &Cfg, x: f64, y0: f64, zt: f64) -> Manifold {
    let ar = cfg.pick(0.6, 0.7);
    let pt = cfg.pick(1.0, 1.0);
    let parts = vec![
        bx(x - 1.4, x + 1.4, y0 - 0.6, y0 + 0.3, zt - 2.0, zt + 1.4),
        cyl_y(x, zt, ar, y0 - 5.0, y0 - 0.3, cfg.seg(48)),
        rod(v(x, y0 - 0.3, zt - 1.6), v(x, y0 - 3.0, zt), ar, cfg.seg(24)),
    ];
    let (py0, py1) = (y0 - 4.6, y0 - 0.8);
    let z1 = zt - 2.2;
    let plate = bx(x - pt / 2.0, x + pt / 2.0, py0, py1, z1 - 6.0, z1);
    let border = &bx(x - pt / 2.0 - 0.35, x + pt / 2.0 + 0.35, py0, py1, z1 - 6.0, z1)
        - &bx(x - 2.0, x + 2.0, py0 + 0.7, py1 - 0.7, z1 - 5.3, z1 - 0.7);
    let coin = cyl_x((py0 + py1) / 2.0, z1 - 3.0, 1.2, x - pt / 2.0 - 0.4, x + pt / 2.0 + 0.4, cfg.seg(32));
    let hooks =
        [py0 + 0.8, py1 - 0.8].into_iter().map(|yy| bx(x - 0.6, x + 0.6, yy - 0.5, yy + 0.5, z1 - 0.01, zt)).collect::<Vec<_>>();
    union(&[parts, vec![plate, border, coin], hooks].concat())
}

/// Upright barrel: a bellied stave body and two proud hoops.
fn barrel(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let body = hull(&[
        cyl(x, y, z - 0.01, r * 0.85, 0.01, cfg.seg(24)),
        cyl(x, y, z + h / 2.0 - 0.3, r, 0.6, cfg.seg(24)),
        cyl(x, y, z + h - 0.01, r * 0.85, 0.01, cfg.seg(24)),
    ]);
    let hoops = [z + 0.7, z + h - 1.3]
        .into_iter()
        .map(|zz| cyl(x, y, zz, if (zz - z - h / 2.0).abs() > 1.0 { r * 0.9 + 0.25 } else { r + 0.2 }, 0.6, cfg.seg(24)))
        .collect::<Vec<_>>();
    // FDM: plain staves (hoop rims are sub-line)
    union(&[vec![body], if cfg.fdm { Vec::new() } else { hoops }].concat())
}

/// Ladder leaning toward +y: rails from the floor at y_top - foot up to y_top at ztop, rungs.
fn ladder(cfg: &Cfg, x: f64, y_top: f64, z: f64, ztop: f64, w: f64, foot: f64) -> Manifold {
    let rr = cfg.pick(0.45, 0.65);
    let rg = cfg.pick(0.35, 0.55);
    let y0 = y_top - foot;
    let rails = [-1.0, 1.0]
        .into_iter()
        .map(|s| rod(v(x + s * w / 2.0, y0, z - 0.3), v(x + s * w / 2.0, y_top, ztop), rr, cfg.seg(24)))
        .collect::<Vec<_>>();
    let mut rungs: Vec<Manifold> = Vec::new();
    for zz in arange(z + 2.4, ztop - 1.0, 2.6) {
        let yy = y0 + foot * (zz - z + 0.3) / (ztop - z + 0.3);
        rungs.push(cyl_x(yy, zz, rg, x - w / 2.0, x + w / 2.0, cfg.seg(12)));
    }
    union(&[rails, rungs].concat())
}

fn town_ground(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let y0 = TYF[0];
    let ops = vec![
        (
            "front",
            vec![
                Opening { kind: "window", u: -8.0, z0: ZG + 9.0, w: 16.0, h: 15.0, ..Opening::default() },
                Opening { kind: "arch_door", u: 12.0, z0: ZG, w: 9.0, h: 31.0, ..Opening::default() },
            ],
        ),
        ("right", vec![Opening { kind: "window", u: 0.0, z0: ZG + 14.0, w: 6.0, h: 10.0, ..Opening::default() }]),
        ("left", vec![Opening { kind: "window", u: 0.0, z0: ZG + 14.0, w: 6.0, h: 10.0, ..Opening::default() }]),
        ("back", vec![Opening { kind: "window", u: -10.0, z0: ZG + 14.0, w: 6.0, h: 10.0, ..Opening::default() }]),
    ];
    let tex = |l: f64, i: i64, rng: &mut Rng| ashlar_face(cfg, l, ZG, TZ1 - 2.4, rng, i.rem_euclid(2), true);
    let shell = faced_shell(cfg, -TX, TX, y0, TYB, ZG - 0.4, TZ1, ZG, &ops, Some(&tex), rng, &FACES, "stone");
    let mut parts = vec![plate(cfg, 25.4, 25.4, rng, 4.0), shell];
    // stall board on brackets, with goods
    let zs = ZG + 8.0;
    parts.push(bx(-17.0, 1.0, y0 - 3.6, y0 + 0.01, zs - 1.2, zs));
    let bw = cfg.pick(1.2, 1.2);
    for x in [-15.6, -0.4] {
        parts.push(prism(
            &[[y0 + 0.01, zs - 1.2 - 3.4], [y0 + 0.01, zs - 1.19], [y0 - 3.4, zs - 1.19]],
            x - bw / 2.0,
            x + bw / 2.0,
        ));
    }
    for x in [-16.0, -12.6] {
        parts.push(bx(x, x + 3.0, y0 - 3.2, y0 - 0.6, zs - 0.01, zs + 2.2));
    }
    parts.push(bx(-12.3, -9.9, y0 - 2.9, y0 - 0.9, zs + 2.19, zs + 3.8));
    parts.push(cyl_x(y0 - 1.9, zs + 1.1, 1.1, -7.0, -2.0, cfg.seg(32)));
    parts.push(cyl_x(y0 - 1.9, zs + 1.1, 1.5, -7.0, -6.0, cfg.seg(32)));
    // fascia board over the shop window
    let fb = bx(-16.0, 0.0, y0 - 0.8, y0 + 0.01, ZG + 27.2, ZG + 31.2);
    let rim = cfg.pick(0.6, 1.0);
    let fb = diff(&fb, &[bx(-16.0 + rim, -rim, y0 - 1.0, y0 - 0.4, ZG + 27.2 + rim, ZG + 31.2 - rim)]);
    parts.push(fb);
    parts.push(houses_sign(cfg, 20.6, y0, TZ1 - 6.0));
    // shop fittings
    let yi = TYB - T;
    parts.push(bx(-20.6, -4.0, -4.0, -1.6, ZG - 0.01, ZG + 9.0));
    parts.push(bx(-21.0, -3.6, -4.4, -1.2, ZG + 9.0, ZG + 10.2));
    for z in [ZG + 11.0, ZG + 18.0, ZG + 25.0] {
        parts.push(shelf(-20.6, 6.0, yi, z, 2.0, 1.0));
        for (k, x) in arange(-18.5, 5.0, 3.6).into_iter().enumerate() {
            if (k as i64 + z as i64).rem_euclid(3) != 0 {
                parts.push(houses_jar(cfg, x, yi - 1.1, z + 1.0, 0.9, 2.2));
            }
        }
    }
    // on the counter: scales, a till box, a ledger; barrels and a stack of cloth bolts
    let zc = ZG + 10.2;
    let sp = cfg.pick(0.5, 0.7);
    let (bh, ph) = (cfg.pick(0.4, 0.8), cfg.pick(0.6, 1.0));
    // till
    // ledger (FDM: thicker, the audit flagged 0.7 mm)
    parts.extend([
        cyl(-17.0, -2.8, zc - 0.01, 1.0, bh, cfg.seg(24)),
        cyl(-17.0, -2.8, zc + bh - 0.01, sp, 3.6 - bh, cfg.seg(12)),
        bx(-19.4, -14.6, -3.2 - cfg.pick(0.0, 0.2), -2.4 + cfg.pick(0.0, 0.2), zc + 3.5, zc + 3.5 + cfg.pick(0.6, 1.1)),
        cyl(-19.0, -2.8, zc - 0.01, 1.1, ph, cfg.seg(24)),
        cyl(-15.0, -2.8, zc - 0.01, 1.1, ph, cfg.seg(24)),
        bx(-12.0, -8.6, -4.0, -1.6, zc - 0.01, zc + 2.0),
        bx(-11.8, -8.8, -4.2, -1.4, zc + 1.99, zc + 2.5),
        bx(-7.4, -5.0, -3.6, -2.0, zc - 0.01, zc + cfg.pick(0.7, 1.4)),
    ]);
    for x in [-18.4, -14.6] {
        parts.push(barrel(cfg, x, yi - 2.0, ZG, 1.7, 5.0));
    }
    for [y, z] in [[14.1, ZG + 0.95], [15.9, ZG + 0.95], [15.0, ZG + 2.65]] {
        parts.push(cyl_x(y, z, 1.0, 1.0, 5.6, cfg.seg(24)));
    }
    // ladder in the back-right corner up to the hatch in the first-story floor
    // rail tops touch the back wall
    parts.push(ladder(cfg, 18.6, yi - 0.4, ZG, TZ1 - 0.6, 2.4, 7.0));
    // the shop door leaf, swung in against the right jamb
    let lt = cfg.pick(1.0, 1.3);
    // let 0.5 x 0.8 into the jamb
    let leaf = bx(16.5 - lt, 17.0, y0 + T - 0.8, y0 + T + 8.6, ZG - 0.01, ZG + 26.5);
    // plank joints
    let leaf = diff(
        &leaf,
        &arange(y0 + T + 1.9, y0 + T + 8.0, 2.2)
            .into_iter()
            .map(|y| bx(16.5 - lt - 1.0, 16.5 - lt + 0.3, y, y + cfg.pick(0.3, 0.5), ZG + 0.5, ZG + 26.0))
            .collect::<Vec<_>>(),
    );
    let straps = [ZG + 5.0, ZG + 20.0]
        .into_iter()
        .map(|z| bx(16.5 - lt - 0.3, 17.0, y0 + T - 0.8, y0 + T + 7.6, z, z + cfg.pick(0.8, 1.0)))
        .collect::<Vec<_>>();
    parts.push(leaf);
    parts.extend(straps);
    union(&parts)
}

/// Canted oriel bay on the first-story front: 45-degree corbel, leaded panes, lead roof.
fn oriel(cfg: &Cfg, zb: f64, zt: f64) -> Manifold {
    let (yf, yo) = (TYF[1], TYF[1] - 3.5);
    let poly = vec![[-10.5, yf + 0.4], [-10.5, yf], [-7.0, yo], [7.0, yo], [10.5, yf], [10.5, yf + 0.4]];
    let body = prism_on(&poly, zb, zt, EYE, V3::splat(0.0));
    let corbel =
        hull(&[prism_on(&poly, zb - 0.01, zb + 0.01, EYE, V3::splat(0.0)), bx(-10.5, 10.5, yf, yf + 0.4, zb - 3.9, zb - 3.88)]);
    let roof = hull(&[prism_on(&poly, zt - 0.01, zt, EYE, V3::splat(0.0)), bx(-10.5, 10.5, yf, yf + 0.4, zt + 3.6, zt + 3.61)]);
    let mw = cfg.pick(0.8, 1.0);
    let (za, zc) = (zb + 2.4, zt - 2.4);
    let zm = (za + zc) / 2.0;
    let front = diff(
        &bx(-5.0, 5.0, yo - 1.0, yo + 0.8, za, zc),
        &[
            [-1.7, 1.7].into_iter().map(|x| bx(x - mw / 2.0, x + mw / 2.0, yo - 2.0, yo + 2.0, za, zc)).collect::<Vec<_>>(),
            vec![bx(-6.0, 6.0, yo - 2.0, yo + 2.0, zm - mw / 2.0, zm + mw / 2.0)],
        ]
        .concat(),
    );
    let mut cuts = vec![front];
    for s in [-1.0, 1.0] {
        let c = diff(&bx(-1.3, 1.3, -1.0, 0.8, za, zc), &[bx(-2.0, 2.0, -2.0, 2.0, zm - mw / 2.0, zm + mw / 2.0)]);
        cuts.push(c.rotate(0.0, 0.0, -45.0 * s).translate(s * 8.75, yf - 1.75, 0.0));
    }
    let sill = hull(&[
        prism_on(&poly, zb - 0.01, zb + 1.2, EYE, V3::splat(0.0)).scale(1.04, 1.0, 1.0).translate(0.0, -0.3, 0.0),
        prism_on(&poly, zb - 0.9, zb - 0.89, EYE, V3::splat(0.0)),
    ]);
    union(&[diff(&union(&[body, corbel]), &cuts), roof, sill])
}

/// Joist-end corbels under a jetty: wall face y_wall, jetty front y_out, slab bottom z.
fn joists(y_wall: f64, y_out: f64, z: f64, skip: f64, pitch: f64, w: f64) -> Vec<Manifold> {
    let mut out: Vec<Manifold> = Vec::new();
    for x in arange(-TX + 2.0, TX - 1.0, pitch) {
        if x.abs() < skip {
            continue;
        }
        out.push(prism(&[[y_wall + 0.2, z - 2.2], [y_wall + 0.2, z + 0.01], [y_out, z + 0.01]], x - w / 2.0, x + w / 2.0));
    }
    out
}

/// Trap hatch through a story floor in the back-right corner (top face zf): the cut, a curb
/// and the lid standing open against the back wall.
fn hatch(cfg: &Cfg, zf: f64) -> [Manifold; 2] {
    let (x0, x1, y0, y1) = (15.6, TX - T, TYB - T - 5.6, TYB - T);
    let cut = bx(x0, x1 + 0.01, y0, y1 + 0.01, zf - FLOOR - 4.0, zf + 0.01);
    let cw = cfg.pick(0.8, 1.2);
    let curb = &bx(x0 - cw, x1, y0 - cw, y1, zf - 0.01, zf + 0.8) - &bx(x0, x1 + 1.0, y0, y1 + 1.0, zf - 1.0, zf + 2.0);
    let lid = bx(x0, x1, y1 - cfg.pick(0.9, 1.2), y1 + 0.01, zf + 0.79, zf + 0.8 + (y1 - y0));
    [cut, union(&[curb, lid])]
}

/// Dresser against the wall y = yw: a cupboard (two paneled doors), a shelved plate rack above
/// with plates standing on edge.
fn dresser(cfg: &Cfg, x0: f64, x1: f64, yw: f64, z: f64, depth: f64) -> Manifold {
    let ya = yw - depth;
    let body = bx(x0, x1, ya, yw + 0.01, z - 0.4, z + 7.0);
    let xm = (x0 + x1) / 2.0;
    let body = diff(
        &body,
        &[[x0, xm], [xm, x1]]
            .into_iter()
            .map(|[a, b]| bx(a + 0.7, b - 0.7, ya - 1.0, ya + 0.3, z + 1.0, z + 6.0))
            .collect::<Vec<_>>(),
    );
    let top = bx(x0 - 0.3, x1 + 0.3, ya - 0.3, yw + 0.01, z + 6.99, z + 7.8);
    let rack =
        &bx(x0, x1, yw - 1.4, yw + 0.01, z + 7.79, z + 15.0) - &bx(x0 + 0.8, x1 - 0.8, yw - 2.0, yw - 0.6, z + 8.6, z + 14.2);
    let shelf = bx(x0 + 0.79, x1 - 0.79, yw - 1.4, yw - 0.59, z + 11.2, z + 11.2 + cfg.pick(0.6, 1.0));
    let pt = cfg.pick(0.7, 0.9);
    let mut plates: Vec<Manifold> = Vec::new();
    for zb in [z + 8.6, z + 11.2 + cfg.pick(0.6, 1.0)] {
        for x in arange(x0 + 2.0, x1 - 1.4, 2.4) {
            plates.push(cyl_y(x, zb + 1.0, 1.1, yw - 0.6 - pt, yw - 0.59, cfg.seg(24)));
        }
    }
    union(&[vec![body, top, rack, shelf], plates].concat())
}

fn town_first(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (yf, yb) = (TYF[1], TYB);
    let d_ = yb - yf;
    let yc = (yf + yb) / 2.0;
    let h = TZ2 - TZ1;
    let faces = vec![
        (
            "front",
            [-1.0, 1.0]
                .into_iter()
                .map(|s| Opening { kind: "window", u: s * 17.0, z0: 9.0, w: 5.0, h: 11.0, ..Opening::default() })
                .collect::<Vec<_>>(),
        ),
        ("right", vec![Opening { kind: "window", u: 0.0, z0: 9.0, w: 6.0, h: 11.0, ..Opening::default() }]),
        ("left", vec![Opening { kind: "window", u: 0.0, z0: 9.0, w: 6.0, h: 11.0, ..Opening::default() }]),
        ("back", vec![Opening { kind: "window", u: 0.0, z0: 9.0, w: 6.0, h: 11.0, ..Opening::default() }]),
    ];
    let w = walls(cfg, 2.0 * TX, d_, h, &faces, "timber", rng, 0.0, 0.0, T, FLOOR).translate(0.0, yc, TZ1);
    let w = diff(&w, &[floorboards(2.0 * TX, d_, FLOOR, T, 3.0).translate(0.0, yc, TZ1)]);
    let lip = lip_frame(2.0 * TX, TYB - TYF[0], TZ1 + 0.01, 3.01, T, 1.6, 0.0).translate(0.0, (TYF[0] + TYB) / 2.0, 0.0);
    let zf = TZ1 + FLOOR;
    let mut parts = [vec![w, lip, oriel(cfg, TZ1 + 7.0, TZ2 - 4.6)], joists(TYF[0], yf, TZ1, 0.0, 4.1, 1.4)].concat();
    parts.extend([table(cfg, -8.0, 8.0, zf, 10.0, 6.0, 7.0), stool(cfg, -15.0, 8.0, zf, 4.5), stool(cfg, -1.0, 8.0, zf, 4.5)]);
    let [cut, curb] = hatch(cfg, zf);
    parts.push(dresser(cfg, -19.0, -8.0, TYB - T, zf, 3.0));
    &diff(&union(&parts), &[cut]) + &curb
}

fn town_second(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (yf, yb) = (TYF[2], TYB);
    let d_ = yb - yf;
    let yc = (yf + yb) / 2.0;
    let h = TZ3 - TZ2;
    let faces = vec![
        (
            "front",
            [-13.0, 0.0, 13.0]
                .into_iter()
                .map(|u_| Opening { kind: "window", u: u_, z0: 8.5, w: 5.0, h: 10.0, ..Opening::default() })
                .collect::<Vec<_>>(),
        ),
        ("right", vec![Opening { kind: "window", u: 0.0, z0: 8.5, w: 6.0, h: 10.0, ..Opening::default() }]),
        ("left", vec![Opening { kind: "window", u: 0.0, z0: 8.5, w: 6.0, h: 10.0, ..Opening::default() }]),
        ("back", vec![Opening { kind: "window", u: -8.0, z0: 8.5, w: 6.0, h: 10.0, ..Opening::default() }]),
    ];
    let w = walls(cfg, 2.0 * TX, d_, h, &faces, "timber", rng, 0.0, 0.0, T, FLOOR).translate(0.0, yc, TZ2);
    let w = diff(&w, &[floorboards(2.0 * TX, d_, FLOOR, T, 3.0).translate(0.0, yc, TZ2)]);
    let lip = lip_frame(2.0 * TX, TYB - TYF[1], TZ2 + 0.01, 3.01, T, 1.6, 0.0).translate(0.0, (TYF[1] + TYB) / 2.0, 0.0);
    let zf = TZ2 + FLOOR;
    let mut parts = [vec![w, lip], joists(TYF[1] - 0.6, yf, TZ2, 11.8, 4.1, 1.4)].concat();
    parts.extend([bed(6.0, 16.0, 4.0, TYB - T, zf), chest(cfg, -18.0, -10.0, TYB - T - 4.0, TYB - T, zf, 4.0)]);
    let xi = TX - T;
    // washstand on the left wall below the window: stand, basin, jug
    parts.extend([
        bx(-xi - 0.01, -xi + 3.0, -6.0, -1.6, zf - 0.4, zf + 6.0),
        &cyl(-xi + 1.6, -4.4, zf + 5.99, 1.2, 0.8, cfg.seg(24)) - &cyl(-xi + 1.6, -4.4, zf + 6.4, 0.8, 1.0, cfg.seg(24)),
        cyl(-xi + 1.5, -2.4, zf + 5.99, 0.6, 1.8, cfg.seg(16)),
        cyl(-xi + 1.5, -2.4, zf + 7.0, 0.75, 0.9, cfg.seg(16)),
    ]);
    // wardrobe on the right wall near the front: carcass, two doors, a cornice
    let wd = bx(xi - 3.4, xi + 0.01, -18.0, -9.0, zf - 0.4, zf + 15.0);
    let wd = diff(
        &wd,
        &[-18.0, -13.5].into_iter().map(|y| bx(xi - 4.0, xi - 3.1, y + 0.7, y + 3.8, zf + 1.0, zf + 13.6)).collect::<Vec<_>>(),
    );
    parts.extend([wd, bx(xi - 3.8, xi + 0.01, -18.4, -8.6, zf + 14.99, zf + 15.8)]);
    union(&parts)
}

fn town_roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let gw = vec![Opening { kind: "window", u: 0.0, z0: TZ3 + 3.0, w: 6.0, h: 10.0, ..Opening::default() }];
    // gable_roof puts the ridge along x: build it with w = depth, d = width, then turn it
    let (r, _) = gable_roof(
        cfg,
        TYB - TYF[2],
        2.0 * TX,
        TZ3,
        rng,
        45.0,
        "slate",
        1.8,
        0.6,
        T,
        "timber",
        Some(&gw),
        Some([10.0, 9.0, 5.0]),
        3.0,
        None,
    );
    let dorm = dormer(cfg, -6.0, TZ3, 23.0);
    let r = union(&[r, dorm.clone(), dorm.mirror([0.0, 1.0, 0.0])]);
    r.rotate(0.0, 0.0, 90.0).translate(0.0, (TYF[2] + TYB) / 2.0, 0.0)
}

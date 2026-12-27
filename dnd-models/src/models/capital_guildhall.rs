//! Guildhall (#216), 3x2. The notes are in `dnd-minis/src/village/capital_civic.py`.
use crate::kits::capital::{
    archivolt, ashlar_face, belfry_spire, bench, chest, civic_banner, clear, clock_face, cornice, dentils, drop, faced_shell,
    hearth, high_chair, houses_jar, plate, shelf, shield_poly, stool, table, xz_prism, FACES, ZG,
};
use crate::kits::mountain::face_xf;
use crate::kits::village::{arange, bx, cyl, cyl_y, diff, face_ops, hull, minmax, prism, union, Opening, FLOOR, T};
use crate::kits::village_walls::{floorboards, gable_roof, lip_frame, opening_cut, opening_dress};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

const ARCH_H: f64 = 30.0;
const ARCH_W: f64 = 10.0;
/// front and back faces
const GY0: f64 = -23.0;
/// front face of the loggia's inner wall
const YL: f64 = -13.6;
const ARCH_U: [f64; 5] = [-28.8, -14.4, 0.0, 14.4, 28.8];
/// ground-story top, upper-story top (eaves)
const GZ1: f64 = 50.0;
/// half width of the stories
const GX: f64 = 36.6;
/// front and back faces
const GY1: f64 = 23.0;
/// ground-story top, upper-story top (eaves)
const GZ2: f64 = 84.0;
const WIN_W: f64 = 5.5;
const WIN_H: f64 = 24.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(216);
    Ok(Built {
        pieces: vec![
            ("ground", guild_ground(cfg, &mut rng)),
            ("upper", guild_upper(cfg, &mut rng)),
            ("roof", guild_roof(cfg, &mut rng)),
        ],
        info: Vec::new(),
    })
}

/// Face-local original guild crest, the shield's top edge at ztop: a rimmed heater shield with
/// a chevron and three coins, a ribbon scroll under it and a merchant's mark above.
fn guild_crest(cfg: &Cfg, u_: f64, ztop: f64) -> Manifold {
    let (w, h) = (8.0, 9.0);
    let rim = cfg.pick(0.8, 1.0);
    let poly = shield_poly(w, h, 10).into_iter().map(|[x, z]| [u_ + x, ztop + z]).collect::<Vec<_>>();
    let inner = shield_poly(w, h, 10)
        .into_iter()
        .map(|[x, z]| [u_ + x * (1.0 - 2.0 * rim / w), ztop - rim + z * (1.0 - 1.8 * rim / h)])
        .collect::<Vec<_>>();
    let sh = &xz_prism(&poly, -1.0, 0.3) - &xz_prism(&inner, -2.0, -0.5);
    let cw = cfg.pick(0.9, 1.0);
    // chevron apex
    let zc = ztop - 4.6;
    let chev = xz_prism(
        &[
            [u_ - 3.0, zc - 3.2],
            [u_, zc],
            [u_ + 3.0, zc - 3.2],
            [u_ + 3.0, zc - 3.2 - cw * 1.4],
            [u_, zc - cw * 1.4],
            [u_ - 3.0, zc - 3.2 - cw * 1.4],
        ],
        -0.95,
        -0.4,
    );
    let chev = &chev ^ &xz_prism(&inner, -2.0, 0.0);
    let coins = [[-1.9, ztop - 2.4], [1.9, ztop - 2.4], [0.0, ztop - 7.0]]
        .into_iter()
        .map(|[du, z]| cyl_y(u_ + du, z, 0.95, -1.05, -0.4, cfg.seg(32)))
        .collect::<Vec<_>>();
    // ribbon scroll under the shield point, curled ends
    let zs = ztop - h - 0.4;
    let rib = bx(u_ - 5.5, u_ + 5.5, -0.9, 0.3, zs - 1.4, zs);
    let curls = [-1.0, 1.0].into_iter().map(|s| cyl_y(u_ + s * 5.5, zs - 0.7, 0.9, -1.1, 0.3, cfg.seg(24))).collect::<Vec<_>>();
    // merchant's mark: a staff with a cross bar and a pennant shaped like a "4"
    let sw = cfg.pick(0.8, 1.0);
    let staff = bx(u_ - sw / 2.0, u_ + sw / 2.0, -0.8, 0.3, ztop - 0.01, ztop + 4.6);
    let bar = bx(u_ - 1.6, u_ + 1.6, -0.8, 0.3, ztop + 3.4, ztop + 3.4 + sw);
    let pen =
        xz_prism(&[[u_ + sw / 2.0 - 0.01, ztop + 4.6], [u_ + 2.6, ztop + 3.6], [u_ + sw / 2.0 - 0.01, ztop + 2.4]], -0.8, 0.3);
    union(&[vec![sh, chev, rib, staff, bar, pen], coins, curls].concat())
}

/// Face-local engaged column from z0 to z1: molded base, shaft, 45-degree capital, abacus.
fn column(cfg: &Cfg, u_: f64, z0: f64, z1: f64, r: f64, yc: f64) -> Manifold {
    let seg = cfg.seg(32);
    let base = hull(&[
        bx(u_ - 1.7, u_ + 1.7, yc - 1.5, 0.3, z0 - 0.01, z0 + 0.8),
        bx(u_ - 1.3, u_ + 1.3, yc - 1.1, 0.3, z0 + 1.2, z0 + 1.21),
    ]);
    let shaft = cyl(u_, yc, z0 + 1.0, r, z1 - z0 - 2.0, seg);
    let cap =
        hull(&[cyl(u_, yc, z1 - 1.7, r, 0.01, seg), bx(u_ - r - 0.6, u_ + r + 0.6, yc - r - 0.6, 0.3, z1 - 1.1, z1 - 1.09)]);
    let abacus = bx(u_ - r - 0.6, u_ + r + 0.6, yc - r - 0.6, 0.3, z1 - 1.1, z1);
    union(&[base, shaft, cap, abacus])
}

/// A straight wall from x0 to x1 with its front face at yf (2.4 mm thick, back at yf + T),
/// face texture tex (face-local) with stones round the openings dropped, openings cut and dressed.
fn faced_wall(cfg: &Cfg, x0: f64, x1: f64, yf: f64, zb: f64, zt: f64, ops: &[Opening], tex: &Manifold) -> Manifold {
    let w = bx(x0, x1, yf, yf + T, zb, zt);
    let t = drop(tex, &ops.iter().map(|o| clear(o)).collect::<Vec<_>>());
    let xf = |m: &Manifold| face_xf(m, "front", x0, x1, yf, yf + T);
    let w = diff(&union(&[w, xf(&t)]), &ops.iter().map(|o| xf(&opening_cut(cfg, o, T))).collect::<Vec<_>>());
    union(&[vec![w], ops.iter().map(|o| xf(&opening_dress(cfg, o, "stone", T))).collect::<Vec<_>>()].concat())
}

/// Floor candelabrum: a stepped foot, a turned shaft, a drip dish and a candle.
fn candelabrum(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64) -> Manifold {
    let sr = cfg.pick(0.5, 0.7);
    let cr = cfg.pick(0.5, 0.7);
    union(&[
        cyl(x, y, z - 0.01, 1.5, 0.6, cfg.seg(24)),
        cyl(x, y, z + 0.59, 1.0, 0.6, cfg.seg(24)),
        cyl(x, y, z + 1.18, sr, h - 1.2, cfg.seg(16)),
        cyl(x, y, z + h - 0.6, 0.8, 0.61, cfg.seg(16)),
        cyl(x, y, z + h, 1.3, 0.6, cfg.seg(24)),
        cyl(x, y, z + h + 0.59, cr, 2.2, cfg.seg(16)),
    ])
}

/// Stone bench against a wall face y = yw (bench toward -y): a slab on two end blocks.
fn loggia_bench(x0: f64, x1: f64, yw: f64, z: f64, h: f64, d: f64) -> Manifold {
    let slab = bx(x0, x1, yw - d, yw + 0.01, z + h - 1.2, z + h);
    let ends = [x0 + 0.6, x1 - 2.0]
        .into_iter()
        .map(|x| bx(x, x + 1.4, yw - d + 0.3, yw + 0.01, z - 0.01, z + h - 1.19))
        .collect::<Vec<_>>();
    union(&[vec![slab], ends].concat())
}

/// Face-local notice board: a framed timber board with a small gabled hood and pinned bills of
/// assorted sizes.
fn notice_board(cfg: &Cfg, u0: f64, u1: f64, z0: f64, z1: f64, rng: &mut Rng) -> Manifold {
    let fr = cfg.pick(0.6, 1.0);
    let board = &bx(u0, u1, -0.8, 0.3, z0, z1) - &bx(u0 + fr, u1 - fr, -2.0, -0.4, z0 + fr, z1 - fr);
    let hood = prism(&[[-1.6, z1 - 0.01], [0.3, z1 - 0.01], [0.3, z1 + 1.6]], u0 - 0.5, u1 + 0.5);
    let mut bills: Vec<Manifold> = Vec::new();
    let mut u_ = u0 + fr + 0.3;
    while u_ < u1 - fr - 1.6 {
        let w = rng.uniform(1.4, 2.4);
        let zb = rng.uniform(z0 + fr + 0.3, z0 + fr + 1.5);
        let hh = rng.uniform(2.6, z1 - fr - 0.3 - zb);
        bills.push(bx(u_, (u_ + w).min(u1 - fr - 0.3), -0.75, -0.39, zb, zb + hh));
        u_ += w + 0.4;
    }
    union(&[vec![board, hood], bills].concat())
}

/// Face-local stone tablet of tolls: a raised border, rows of incised strokes (resin), a
/// molded cap.
fn tariff_tablet(cfg: &Cfg, u0: f64, u1: f64, z0: f64, z1: f64) -> Manifold {
    let mut tab = &bx(u0, u1, -0.9, 0.3, z0, z1) - &bx(u0 + 0.8, u1 - 0.8, -2.0, -0.5, z0 + 0.8, z1 - 0.8);
    if !cfg.fdm {
        tab = diff(&tab, &{
            let mut list = Vec::new();
            for zz in arange(z0 + 1.4, z1 - 1.5, 1.2) {
                for u_ in arange(u0 + 1.4, u1 - 1.3, 0.75) {
                    list.push(bx(u_ - 0.15, u_ + 0.15, -0.8, -0.3, zz, zz + 0.7));
                }
            }
            list
        });
    }
    let cap =
        hull(&[bx(u0 - 0.3, u1 + 0.3, -1.3, 0.3, z1 - 0.01, z1 + 0.8), bx(u0 + 0.3, u1 - 0.3, -0.6, 0.3, z1 + 1.4, z1 + 1.41)]);
    union(&[tab, cap])
}

fn guild_ground(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts = vec![plate(cfg, 38.1, 25.4, rng, 4.0)];
    // springing line of the arcade
    let zt_arch = ZG + ARCH_H - ARCH_W / 2.0;
    // loggia center line (y)
    let yl_c = (GY0 + YL) / 2.0;
    let ops = vec![
        (
            "front",
            ARCH_U
                .into_iter()
                .map(|u_| Opening { kind: "arch_door", u: u_, z0: ZG, w: ARCH_W, h: ARCH_H, ..Opening::default() })
                .collect::<Vec<_>>(),
        ),
        (
            "right",
            vec![
                Opening { kind: "arch_door", u: yl_c, z0: ZG, w: 7.0, h: 28.0, ..Opening::default() },
                Opening { kind: "arch", u: 6.0, z0: ZG + 13.0, w: 5.0, h: 14.0, ..Opening::default() },
            ],
        ),
        (
            "left",
            vec![
                Opening { kind: "arch_door", u: -yl_c, z0: ZG, w: 7.0, h: 28.0, ..Opening::default() },
                Opening { kind: "arch", u: -6.0, z0: ZG + 13.0, w: 5.0, h: 14.0, ..Opening::default() },
            ],
        ),
        (
            "back",
            [-22.0, 0.0, 22.0]
                .into_iter()
                .map(|u_| Opening { kind: "arch", u: u_, z0: ZG + 13.0, w: 5.0, h: 14.0, ..Opening::default() })
                .collect::<Vec<_>>(),
        ),
    ];
    let tex = |l: f64, i: i64, rng: &mut Rng| ashlar_face(cfg, l, ZG, GZ1, rng, i.rem_euclid(2), true);
    parts.push(faced_shell(cfg, -GX, GX, GY0, GY1, ZG - 0.4, GZ1, ZG, &ops, Some(&tex), rng, &FACES, "civic"));
    let fx = |m: &Manifold| face_xf(m, "front", -GX, GX, GY0, GY1);
    // arcade dressing: archivolts, keystones, engaged columns on the piers
    for u_ in ARCH_U {
        parts.push(fx(&archivolt(cfg, u_, zt_arch, ARCH_W, 1.3, true)));
    }
    for u_ in [-21.6, -7.2, 7.2, 21.6] {
        // base fills the flag joints
        parts.push(fx(&column(cfg, u_, ZG - 0.4, zt_arch, 1.0, -0.7)));
    }
    // end piers: pilaster strips
    for s in [-1.0, 1.0] {
        parts.push(fx(&bx(
            s * GX - (if s > 0.0 { 2.4 } else { 0.0 }),
            s * GX + (if s > 0.0 { 0.0 } else { 2.4 }),
            -0.7,
            0.3,
            ZG - 0.01,
            GZ1,
        )));
    }
    // side loggia arches
    for f in ["right", "left"] {
        let u_ = if f == "right" { yl_c } else { -yl_c };
        parts.push(face_xf(&archivolt(cfg, u_, ZG + 28.0 - 3.5, 7.0, 1.1, true), f, -GX, GX, GY0, GY1));
    }
    parts.push(fx(&guild_crest(cfg, 0.0, GZ1 - 5.5)));
    // loggia inner wall with the hall door and windows
    let wops = [
        vec![Opening { kind: "arch_door", u: 0.0, z0: ZG, w: 10.0, h: 31.0, leaf: "both", ..Opening::default() }],
        [-28.0, -19.5, 19.5, 28.0]
            .into_iter()
            .map(|u_| Opening { kind: "arch", u: u_, z0: ZG + 12.0, w: 5.0, h: 13.0, ..Opening::default() })
            .collect::<Vec<_>>(),
    ]
    .concat();
    let wtex = ashlar_face(cfg, 2.0 * (GX - T), ZG, GZ1, rng, 0, false);
    let inner = faced_wall(cfg, -GX + T, GX - T, YL, ZG - 0.4, GZ1, &wops, &wtex);
    // notches for the upper story's locating lip rails
    let inner = diff(
        &inner,
        &[-1.0, 1.0]
            .into_iter()
            .map(|s| {
                bx(
                    if s > 0.0 { s * 31.9 - 0.01 } else { -34.3 },
                    if s > 0.0 { 34.3 } else { -31.9 },
                    YL - 1.0,
                    YL + T + 1.0,
                    GZ1 - 3.4,
                    GZ1 + 1.0,
                )
            })
            .collect::<Vec<_>>(),
    );
    parts.push(inner);
    // hall fittings
    let yb = GY1 - T;
    for x in [-14.0, 14.0] {
        parts.push(table(cfg, x, 3.0, ZG, 11.0, 5.0, 7.0));
        parts.extend([stool(cfg, x - 3.0, -1.8, ZG, 4.5), stool(cfg, x + 3.0, -1.8, ZG, 4.5)]);
        // ledger on the table
        parts.push(bx(x - 3.2, x - 0.2, 2.2, 4.2, ZG + 6.99, ZG + 7.8));
    }
    parts.push(chest(cfg, -4.0, 4.0, yb - 4.4, yb, ZG, 4.4));
    for z in [ZG + 9.0, ZG + 15.0] {
        parts.push(shelf(-30.0, -12.0, yb, z, 2.0, 1.0));
        parts.push(shelf(12.0, 30.0, yb, z, 2.0, 1.0));
        for x in [arange(-29.0, -12.5, 1.6), arange(13.0, 29.5, 1.6)].concat() {
            if rng.unit() < 0.8 {
                parts.push(bx(x, x + 1.2, yb - 1.8, yb - 0.4, z + 0.99, z + 1.0 + rng.uniform(2.6, 3.4)));
            }
        }
    }
    parts.push(houses_jar(cfg, -32.6, yb - 1.6, ZG, 1.2, 3.0));
    parts.push(houses_jar(cfg, 32.6, yb - 1.6, ZG, 1.2, 3.0));
    // side walls: a banner each between the window and the back corner, a floor candelabrum each
    let xi = GX - T;
    parts.push(civic_banner(cfg, -16.0, xi, ZG + 32.0, 6.0, 14.0).rotate(0.0, 0.0, -90.0));
    parts.push(civic_banner(cfg, 16.0, xi, ZG + 32.0, 6.0, 14.0).rotate(0.0, 0.0, 90.0));
    for s_ in [-1.0, 1.0] {
        parts.push(candelabrum(cfg, s_ * (xi - 2.4), -5.0, ZG, 10.0));
    }
    // loggia: stone benches against the inner wall, a notice board and a tariff tablet over them
    for s_ in [-1.0, 1.0] {
        let [x0, x1] = minmax(s_ * 7.0, s_ * 16.0);
        parts.push(loggia_bench(x0, x1, YL, ZG, 4.0, 2.4));
    }
    let fw = |m: &Manifold| face_xf(m, "front", -GX + T, GX - T, YL, YL + T);
    parts.push(fw(&notice_board(cfg, 7.6, 15.4, ZG + 13.0, ZG + 20.5, rng)));
    parts.push(fw(&tariff_tablet(cfg, -15.4, -7.6, ZG + 13.0, ZG + 21.0)));
    union(&parts)
}

/// Sideboard against the wall y = yw (toward -y): a cupboard with two paneled doors, a top
/// with a back rail and three plates standing on edge.
fn sideboard(cfg: &Cfg, x0: f64, x1: f64, yw: f64, z: f64, h: f64, depth: f64) -> Manifold {
    let ya = yw - depth;
    let body = bx(x0, x1, ya, yw + 0.01, z - 0.4, z + h);
    let xm = (x0 + x1) / 2.0;
    let body = diff(
        &body,
        &[[x0, xm], [xm, x1]]
            .into_iter()
            .map(|[a, b]| bx(a + 0.6, b - 0.6, ya - 1.0, ya + 0.3, z + 1.2, z + h - 1.2))
            .collect::<Vec<_>>(),
    );
    let top = bx(x0 - 0.3, x1 + 0.3, ya - 0.3, yw + 0.01, z + h - 0.01, z + h + 0.8);
    let rail = bx(x0, x1, yw - 0.8, yw + 0.01, z + h + 0.79, z + h + 2.4);
    let pt = cfg.pick(0.8, 1.0);
    let plates = [x0 + 1.6, xm, x1 - 1.6]
        .into_iter()
        .map(|x| cyl_y(x, z + h + 0.8 + 1.1, 1.3, yw - 0.8 - pt, yw - 0.79, cfg.seg(32)))
        .collect::<Vec<_>>();
    union(&[vec![body, top, rail], plates].concat())
}

fn guild_upper(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (z1, z2) = (GZ1, GZ2);
    let zw = z1 + FLOOR + 5.0;
    let ops = vec![
        (
            "front",
            ARCH_U
                .into_iter()
                .map(|u_| Opening { kind: "arch", u: u_, z0: zw, w: WIN_W, h: WIN_H, ..Opening::default() })
                .collect::<Vec<_>>(),
        ),
        (
            "back",
            ARCH_U
                .into_iter()
                .map(|u_| Opening { kind: "arch", u: u_, z0: zw, w: WIN_W, h: WIN_H, ..Opening::default() })
                .collect::<Vec<_>>(),
        ),
        (
            "right",
            [-13.0, 0.0, 13.0]
                .into_iter()
                .map(|u_| Opening { kind: "arch", u: u_, z0: zw, w: WIN_W, h: WIN_H, ..Opening::default() })
                .collect::<Vec<_>>(),
        ),
        (
            "left",
            [-13.0, 0.0, 13.0]
                .into_iter()
                .map(|u_| Opening { kind: "arch", u: u_, z0: zw, w: WIN_W, h: WIN_H, ..Opening::default() })
                .collect::<Vec<_>>(),
        ),
    ];
    let tex = |l: f64, i: i64, rng: &mut Rng| ashlar_face(cfg, l, z1 + 3.0, z2 - 4.0, rng, i.rem_euclid(2), true);
    let shell = faced_shell(cfg, -GX, GX, GY0, GY1, z1, z2, z1 + FLOOR, &ops, Some(&tex), rng, &FACES, "civic");
    let shell = diff(&shell, &[floorboards(2.0 * GX, GY1 - GY0, z1 + FLOOR, T, 3.0)]);
    let lip = lip_frame(2.0 * GX, GY1 - GY0, z1 + 0.01, 3.01, T, 1.6, 0.0);
    let mut parts = vec![shell, lip];
    for f in FACES {
        let l = if matches!(f, "front" | "back") { 2.0 * GX } else { GY1 - GY0 };
        let xf = |m: &Manifold, f: &str| face_xf(m, f, -GX, GX, GY0, GY1);
        // string course
        parts.push(xf(&cornice(-l / 2.0 - 0.8, l / 2.0 + 0.8, z1 + 2.6, 0.8, 1.2), f));
        // eaves cornice
        parts.push(xf(&cornice(-l / 2.0 - 1.4, l / 2.0 + 1.4, z2, 1.4, 1.6), f));
        parts.push(xf(&dentils(cfg, -l / 2.0, l / 2.0, z2 - 1.6 - 1.4, 0.9, 1.1), f));
        for o in face_ops(&ops, f) {
            parts.push(xf(&archivolt(cfg, o.u, o.z0 + o.h - o.w / 2.0, o.w, 1.0, true), f));
        }
    }
    let fx = |m: &Manifold| face_xf(m, "front", -GX, GX, GY0, GY1);
    // pilasters between the front windows
    for u_ in [-21.6, -7.2, 7.2, 21.6] {
        parts.push(fx(&bx(u_ - 1.4, u_ + 1.4, -0.6, 0.3, z1 + 2.6, z2 - 4.4)));
        parts.push(fx(&hull(&[
            bx(u_ - 1.4, u_ + 1.4, -0.6, 0.3, z2 - 5.8, z2 - 5.79),
            bx(u_ - 2.0, u_ + 2.0, -1.2, 0.3, z2 - 4.4, z2 - 4.39),
        ])));
    }
    let zf = z1 + FLOOR;
    let yb = GY1 - T;
    parts.push(table(cfg, 0.0, 1.0, zf, 34.0, 7.0, 7.5));
    for y in [-5.2, 7.2] {
        parts.push(bench(cfg, -15.0, 15.0, y, zf, 3.6, 2.4));
    }
    parts.push(high_chair(cfg, -22.0, 1.0, zf, 1.0));
    parts.push(hearth(cfg, 24.0, yb, zf, 1.0));
    for x in [-12.0, 8.0] {
        parts.push(civic_banner(cfg, x, yb, z2 - 7.0, 5.0, 10.0));
    }
    for x in [-10.0, -2.0, 6.0] {
        parts.push(houses_jar(cfg, x, 1.0, zf + 7.5, 0.9, 2.0));
    }
    // table top
    let zt = zf + 7.5;
    let pt = cfg.pick(0.6, 0.8);
    // platters
    for [x, y] in [[-14.0, -0.8], [-6.0, 2.8], [2.0, -0.8], [10.0, 2.8], [14.0, -0.8]] {
        parts.push(cyl(x, y, zt - 0.01, 1.5, pt, cfg.seg(32)));
    }
    let gr = cfg.pick(0.5, 0.6);
    // goblets
    for [x, y] in [[-12.0, 3.0], [-4.0, -1.2], [4.0, 3.0], [12.0, -1.2]] {
        parts.extend([
            cyl(x, y, zt - 0.01, 0.8, 0.4, cfg.seg(16)),
            cyl(x, y, zt + 0.39, gr, 1.2, cfg.seg(16)),
            cyl(x, y, zt + 1.58, 0.85, 1.0, cfg.seg(16)),
        ]);
    }
    parts.push(sideboard(cfg, -25.0, -18.5, yb, zf, 8.0, 3.0));
    union(&parts)
}

/// capital_houses._dormer with a thicker gable eave (the gable triangle overhangs the cheeks
/// on a 0.9 mm band, 1.3 mm in FDM, instead of a knife edge).
fn dormer(cfg: &Cfg, e: f64, hw: f64, half: f64) -> Manifold {
    let yf = -(half - 6.0);
    let keep = prism(&[[-half - 3.0, hw - 3.0], [0.0, hw + half], [0.0, hw + 80.0], [-half - 3.0, hw + 80.0]], -60.0, 60.0);
    let body = &bx(e - 4.0, e + 4.0, yf, -6.0, hw + 6.3, hw + 14.0) ^ &keep;
    let eb = cfg.pick(0.9, 1.3);
    let gable = xz_prism(
        &[[e - 4.6, hw + 13.9 - eb], [e + 4.6, hw + 13.9 - eb], [e + 4.6, hw + 13.9], [e, hw + 18.5], [e - 4.6, hw + 13.9]],
        yf - 0.6,
        -6.0,
    );
    let m = 0.5;
    let rec = bx(e - 2.2, e + 2.2, yf - 1.0, yf + 1.2, hw + 7.6, hw + 12.4);
    let bars = vec![
        bx(e - m, e + m, yf - 0.2, yf + 1.3, hw + 7.6, hw + 12.4),
        bx(e - 2.2, e + 2.2, yf - 0.2, yf + 1.3, hw + 10.0 - m, hw + 10.0 + m),
    ];
    let sill = bx(e - 3.0, e + 3.0, yf - 1.0, yf + 0.01, hw + 6.8, hw + 7.6);
    union(&[vec![diff(&union(&[body, gable]), &[rec])], bars, vec![sill]].concat())
}

/// Clock and bell turret on the ridge; rt = ridge top. Returns (body, underside cutter).
/// The body is trimmed to the region above the roof's underside by the caller.
fn turret(cfg: &Cfg, rt: f64, rng: &mut Rng) -> Manifold {
    let h1 = 6.0;
    // clock stage top
    let z1t = rt + 11.5;
    let stage = bx(-h1, h1, -h1, h1, GZ2 + 8.0, z1t + 0.8);
    let mut parts = vec![stage];
    for f in FACES {
        let xf = |m: &Manifold, f: &str| face_xf(m, f, -h1, h1, -h1, h1);
        let tex = ashlar_face(cfg, 2.0 * h1, rt - 4.0, z1t - 1.2, rng, 0, true);
        parts.push(xf(&drop(&tex, &[bx(-5.2, 5.2, -2.0, 1.0, rt + 6.0 - 5.2, rt + 6.0 + 5.2)]), f));
        parts.push(xf(&clock_face(cfg, 0.0, rt + 6.0, 3.8), f));
        parts.push(xf(&cornice(-h1 - 0.8, h1 + 0.8, z1t + 0.8, 0.8, cfg.pick(0.8, 1.3)), f));
    }
    parts.push(belfry_spire(cfg, z1t + 0.8, 5.0, 4.0, 8.0, 11.0, 16.0));
    union(&parts)
}

fn guild_roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let d = GY1 - GY0;
    let gw = vec![Opening { kind: "round", u: 0.0, z0: GZ2 + 6.0, w: 5.0, h: 5.0, ..Opening::default() }];
    let (r, info) = gable_roof(cfg, 2.0 * GX, d, GZ2, rng, 45.0, "slate", 1.8, 0.6, T, "stone", Some(&gw), None, 3.0, None);
    let mut dorms: Vec<Manifold> = Vec::new();
    for e in [-22.0, 22.0] {
        let dm = dormer(cfg, e, GZ2, d / 2.0);
        dorms.extend([dm.clone(), dm.mirror([0.0, 1.0, 0.0])]);
    }
    let hw = d / 2.0;
    let above = prism(
        &[[-hw - 3.0, GZ2 - 3.0], [0.0, GZ2 + hw], [hw + 3.0, GZ2 - 3.0], [hw + 3.0, GZ2 + 200.0], [-hw - 3.0, GZ2 + 200.0]],
        -12.0,
        12.0,
    );
    let tur = &turret(cfg, info.ridge_top, rng) ^ &above;
    union(&[vec![r, tur], dorms].concat())
}

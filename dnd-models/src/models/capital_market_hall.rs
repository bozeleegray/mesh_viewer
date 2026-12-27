//! Royal Capital (#209): Market Hall (`capital_market_hall`, #224).
//!
//! A covered market raised on arches, 3x2 squares, three prints:
//!
//!     arcade  - flagstone plate; a dressed-ashlar arcade 70 x 40 mm, 28 mm high: four round arches
//!               (13 mm wide, 24.5 mm to the crown) on each long face and two on each end, voussoir
//!               rings and keystones, columns with bases and capitals inside; under it four market stalls (trestle
//!               counters with produce, crates and barrels). A locating rail runs round the top.
//!     hall    - the enclosed upper hall (removable): a 3.4 mm floor with a groove over the arcade's
//!               rail, stone walls 20 mm high with arched windows along both long sides and the
//!               east end.
//!     roof    - removable slate gable roof with stone gables; the east gable carries the clock: a
//!               ringed dial with twelve hour marks and two hands.
//!
//! Frame: front = -Y, z up; everything inside 76.2 x 50.8 mm.
use crate::geom::v;
use crate::kits::capital::{ashlar, cornice};
use crate::kits::mountain::{face_xf, flag_joints};
use crate::kits::village::{
    arange, bounds, bx, cone, cyl, cyl_x, cyl_y, diff, hull, prism, rod, sphere, union, Opening, CLEAR, T,
};
use crate::kits::village_arch::{arch_shape, column, voussoirs};
use crate::kits::village_walls::{gable_roof, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// arcade half-sizes
const AX: f64 = 35.0;
/// arcade half-sizes
const AY: f64 = 20.0;
/// hall wall height
const HW: f64 = 20.0;
/// arcade top
const ZA: f64 = 28.0;
const HX: f64 = 38.1;
const HY: f64 = 25.4;
const ZG: f64 = 2.0;
/// arcade wall thickness
const TW: f64 = 3.0;
const BAYS_X: [f64; 4] = [-26.25, -8.75, 8.75, 26.25];
/// arch springing
const ZS: f64 = 18.0;
const BAYS_Y: [f64; 2] = [-10.0, 10.0];
/// hall floor thickness
const FL: f64 = 3.4;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 224;
    let mut rng = Rng::new(seed as u64);
    let (roof, _) = gable_roof(
        cfg,
        2.0 * AX,
        2.0 * AY,
        HW,
        &mut Rng::new((seed + 1) as u64),
        40.0,
        "slate",
        2.6,
        2.0,
        T,
        "stone",
        None,
        None,
        3.0,
        None,
    );
    let roof = roof.translate(0.0, 0.0, ZA);
    // clock on the east gable, facing +X
    let roof = union(&[roof.clone(), clock(cfg, -AX, ZA + HW + 6.0, 4.2).mirror([1.0, 0.0, 0.0]), cupola(&roof)]);
    Ok(Built {
        pieces: vec![("arcade", arcade(cfg, &mut rng)), ("hall", hall(cfg, &mut Rng::new((seed + 2) as u64))), ("roof", roof)],
        info: Vec::new(),
    })
}

/// Clock dial on a gable face at x = x_face, facing -X.
fn clock(cfg: &Cfg, x_face: f64, zc: f64, r: f64) -> Manifold {
    let dial = cyl_x(0.0, zc, r, x_face - 0.6, x_face + 0.3, 64);
    let rim = &cyl_x(0.0, zc, r + 0.8, x_face - 1.0, x_face + 0.3, 64) - &cyl_x(0.0, zc, r, x_face - 2.0, x_face, 64);
    let tw = cfg.pick(0.5, 0.7);
    let ticks = (0..12)
        .map(|k| {
            bx(x_face - 1.0, x_face - 0.5, -tw / 2.0, tw / 2.0, r - 1.4, r - 0.3)
                .rotate(360.0 / 12.0 * k as f64, 0.0, 0.0)
                .translate(0.0, 0.0, zc)
        })
        .collect::<Vec<_>>();
    let hands = vec![
        bx(x_face - 1.2, x_face - 0.5, -tw / 2.0, tw / 2.0, 0.0, r * 0.55).rotate(-60.0, 0.0, 0.0).translate(0.0, 0.0, zc),
        bx(x_face - 1.4, x_face - 0.5, -tw / 2.0, tw / 2.0, 0.0, r * 0.8).rotate(10.0, 0.0, 0.0).translate(0.0, 0.0, zc),
        cyl_x(0.0, zc, 0.6, x_face - 1.6, x_face - 0.5, 16),
    ];
    union(&[vec![dial, rim], ticks, hands].concat())
}

/// #1023: a bell cupola astride the ridge: a base set into the roof, four arched openings round a
/// hanging bell, a pyramid cap and a ball finial.
fn cupola(roof: &Manifold) -> Manifold {
    let zr = bounds(&(roof ^ &bx(-1.0, 1.0, -0.3, 0.3, 0.0, 300.0)))[5];
    let a = 3.2;
    let base = bx(-a, a, -a, a, zr - 3.0, zr + 1.6);
    let (zb, zt) = (zr + 1.6, zr + 7.6);
    let body = bx(-a + 0.4, a - 0.4, -a + 0.4, a - 0.4, zb - 0.01, zt);
    let ow = 1.6;
    let opens = vec![
        &bx(-ow, ow, -a - 1.0, a + 1.0, zb + 1.0, zt - 2.4) + &cyl_y(0.0, zt - 2.4, ow, -a - 1.0, a + 1.0, 24),
        (&bx(-ow, ow, -a - 1.0, a + 1.0, zb + 1.0, zt - 2.4) + &cyl_y(0.0, zt - 2.4, ow, -a - 1.0, a + 1.0, 24))
            .rotate(0.0, 0.0, 90.0),
    ];
    let body = diff(&body, &opens);
    let bell = union(&[
        cyl(0.0, 0.0, zt - 1.4, 0.4, 1.0, 12),
        cone(0.0, 0.0, zb + 2.2, 1.6, 0.8, 2.6, 24),
        cyl(0.0, 0.0, zb + 1.8, 1.8, 0.5, 24),
    ]);
    let corn = hull(&[
        bx(-a + 0.4, a - 0.4, -a + 0.4, a - 0.4, zt - 0.01, zt),
        bx(-a - 0.3, a + 0.3, -a - 0.3, a + 0.3, zt + 0.7, zt + 1.2),
    ]);
    let cap =
        hull(&[bx(-a - 0.3, a + 0.3, -a - 0.3, a + 0.3, zt + 1.19, zt + 1.2), bx(-0.3, 0.3, -0.3, 0.3, zt + 4.8, zt + 4.81)]);
    let ball = sphere(0.9, 16).translate(0.0, 0.0, zt + 5.4);
    union(&[base, body, bell, corn, cap, ball])
}

/// Round arch opening (vkit_arch.arch_shape, #143), sill below the plate top, springing at ZS.
fn arch_cut(cfg: &Cfg, u: f64, w: f64, y0: f64, y1: f64) -> Manifold {
    arch_shape(cfg, "round", u, ZG - 0.5, w, ZS - (ZG - 0.5) + w / 2.0, y0, y1, 0.0, Some(64))
}

/// Face-local voussoir ring with keystone and imposts (vkit_arch.voussoirs, #143); neighboring
/// rings meet over the piers.
fn market_hall_ring(cfg: &Cfg, u: f64, w: f64) -> Manifold {
    voussoirs(cfg, "round", u, ZG - 0.5, w, ZS - (ZG - 0.5) + w / 2.0, 2.4, -0.6, 0.3, None, true, true, Some(64))
}

/// #1023: market stall: a plank counter on two A-frame trestles, a cloth awning on two poles at the
/// back (side = +1/-1: the customers' side, toward the nearer long face), produce on the counter, a
/// crate, a barrel, sacks and a basket; one stall also carries a balance scale.
fn stall(cfg: &Cfg, cx: f64, cy: f64, rng: &mut Rng, side: f64) -> Manifold {
    let zt = ZG + 6.0;
    let pt = cfg.pick(0.8, 1.2);
    let rl = cfg.r_haft(0.5);
    let mut parts = vec![bx(cx - 4.5, cx + 4.5, cy - 1.6, cy + 1.6, zt - pt, zt)];
    for x in [cx - 3.6, cx + 3.6] {
        // FDM: solid trestle boards (the A-frame rods read thin)
        if cfg.fdm {
            parts.push(prism(
                &[[cy - 1.4, ZG - 0.01], [cy + 1.4, ZG - 0.01], [cy + 0.5, zt - pt + 0.05], [cy - 0.5, zt - pt + 0.05]],
                x - 0.6,
                x + 0.6,
            ));
        } else {
            parts.extend([
                rod(v(x, cy - 1.3, ZG - 0.01), v(x, cy, zt - pt + 0.05), rl, 8),
                rod(v(x, cy + 1.3, ZG - 0.01), v(x, cy, zt - pt + 0.05), rl, 8),
            ]);
        }
    }
    let sw = cfg.pick(0.4, 0.65);
    // stretcher
    parts.push(bx(cx - 3.6, cx + 3.6, cy - sw, cy + sw, ZG + 2.4, ZG + 2.4 + cfg.pick(0.8, 1.3)));
    // awning: two poles behind the counter carrying a sloped cloth that overhangs the customers' side
    let yb = cy - side * 2.4;
    for x in [cx - 4.3, cx + 4.3] {
        parts.push(cyl(x, yb, ZG - 0.01, cfg.pick(rl, 0.65), 11.2, 12));
    }
    let ct = cfg.pick(0.7, 1.8);
    let yf = cy + side * 2.6;
    let cloth = hull(&[
        bx(cx - 4.9, cx + 4.9, yb.min(yb + 0.01), yb.max(yb + 0.01), ZG + 11.2 - ct, ZG + 11.2),
        bx(cx - 4.9, cx + 4.9, yf.min(yf + 0.01), yf.max(yf + 0.01), ZG + 9.8 - ct, ZG + 9.8),
    ]);
    let scal = if cfg.fdm {
        Vec::new()
    } else {
        arange(cx - 4.2, cx + 4.4, 1.4)
            .into_iter()
            .map(|x| sphere(0.7, 10).scale(1.0, 0.6, 1.0).translate(x, yf, ZG + 9.8 - ct / 2.0 - 0.3))
            .collect::<Vec<_>>()
    };
    parts.push(cloth);
    parts.extend(scal);
    for k in 0..if !cfg.fdm { 7 } else { 4 } {
        let x = cx - 3.6 + k as f64 * cfg.pick(1.2, 2.4);
        parts.push(sphere(0.6, 12).translate(x, cy + rng.uniform(-0.6, 0.6), zt + 0.5));
    }
    parts.push(bx(cx + 6.0, cx + 9.0, cy - 1.5, cy + 1.5, ZG - 0.01, ZG + 2.6));
    parts.push(cyl(cx - 6.8, cy, ZG - 0.01, 1.5, 4.2, 24));
    parts.push(cyl(cx - 6.8, cy, ZG + 1.0, 1.7, cfg.pick(0.6, 1.1), 24));
    // two sacks leaning together and a basket of produce
    for dx in [0.0, 1.6] {
        let (sx, sy) = (cx + 6.6 + dx, cy - side * 2.6);
        parts.push(sphere(1.0, 14).scale(1.0, 0.9, 1.4).translate(sx, sy, ZG + 1.2));
        if !cfg.fdm {
            // tied neck (resin)
            parts.push(cyl(sx, sy, ZG + 2.4, 0.4, 0.8, 10));
        }
    }
    let (bx_, by) = (cx - 6.6, cy - side * 3.0);
    parts.push(&cone(bx_, by, ZG - 0.01, 1.2, 1.5, 1.6, 20) - &cyl(bx_, by, ZG + 0.9, cfg.pick(0.75, 0.35), 2.0, 20));
    for a in [0.0, 2.1, 4.2] {
        parts.push(sphere(0.55, 10).translate(bx_ + 0.5 * f64::cos(a), by + 0.5 * f64::sin(a), ZG + 1.7));
    }
    // a balance scale on the end stall (resin)
    if cx < -20.0 && !cfg.fdm {
        parts.extend([
            cyl(cx + 3.0, cy, zt - 0.01, 0.9, 0.5, 16),
            cyl(cx + 3.0, cy, zt, cfg.pick(0.35, 0.55), 4.0, 12),
            bx(cx + 1.2, cx + 4.8, cy - cfg.pick(0.3, 0.5), cy + cfg.pick(0.3, 0.5), zt + 3.6, zt + 3.6 + cfg.pick(0.5, 1.0)),
        ]);
        for x in [cx + 1.4, cx + 4.6] {
            parts.extend([
                rod(v(x, cy, zt + 3.7), v(x, cy, zt + 1.6), cfg.pick(0.25, 0.5), 6),
                cone(x, cy, zt + 1.1, 0.9, 1.1, cfg.pick(0.5, 0.9), 16),
            ]);
        }
    }
    union(&parts)
}

fn arcade(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let plate = hull(&[bx(-HX, HX, -HY, HY, 0.0, ZG - 0.6), bx(-HX + 0.6, HX - 0.6, -HY + 0.6, HY - 0.6, ZG - 0.01, ZG)]);
    let plate = diff(&plate, &flag_joints(cfg, -HX + 0.8, HX - 0.8, -HY + 0.8, HY - 0.8, ZG, rng, 5.4, &[]));
    let shell = &bx(-AX, AX, -AY, AY, 0.0, ZA) - &bx(-AX + TW, AX - TW, -AY + TW, AY - TW, ZG, ZA + 1.0);
    let mut cuts = [
        BAYS_X.into_iter().map(|x| arch_cut(cfg, x, 13.0, -AY - 1.0, -AY + TW + 1.0)).collect::<Vec<_>>(),
        BAYS_X.into_iter().map(|x| arch_cut(cfg, x, 13.0, AY - TW - 1.0, AY + 1.0)).collect::<Vec<_>>(),
    ]
    .concat();
    for y in BAYS_Y {
        for sx in [-1.0, 1.0] {
            cuts.push(arch_cut(cfg, y, 14.0, -2.5, 2.5).rotate(0.0, 0.0, 90.0).translate(sx * (AX - TW / 2.0), 0.0, 0.0));
        }
    }
    // face texture and rings
    let mut tex: Vec<Manifold> = Vec::new();
    for (f, l, w) in [("front", 2.0 * AX, 13.0), ("back", 2.0 * AX, 13.0), ("left", 2.0 * AY, 14.0), ("right", 2.0 * AY, 14.0)] {
        let bays = if w == 13.0 { BAYS_X.to_vec() } else { BAYS_Y.to_vec() };
        // FDM: plain faces
        let t = if !cfg.fdm { ashlar(cfg, l, ZG + 0.01, ZA - 0.3, rng, 3.4, [5.6, 7.4], 0.0) } else { Manifold::empty() };
        let t = diff(
            &t,
            &bays
                .iter()
                .copied()
                .map(|u_| {
                    &bx(u_ - w / 2.0 - 2.6, u_ + w / 2.0 + 2.6, -3.0, 3.0, -1.0, ZS)
                        + &cyl_y(u_, ZS, w / 2.0 + 2.6, -3.0, 3.0, 64)
                })
                .collect::<Vec<_>>(),
        );
        let rr = union(&bays.iter().copied().map(|u_| market_hall_ring(cfg, u_, w)).collect::<Vec<_>>());
        tex.push(face_xf(&union(&[t, rr]), f, -AX, AX, -AY, AY));
    }
    let m = diff(&union(&[vec![shell], tex].concat()), &cuts);
    // vkit_arch, #143
    let piers = [-17.5, 0.0, 17.5].into_iter().map(|x| column(cfg, x, 0.0, ZG - 0.01, ZA, 1.6, 0.6)).collect::<Vec<_>>();
    let lw = cfg.pick(1.4, 1.6);
    let rail = &bx(-AX + 1.4, AX - 1.4, -AY + 1.4, AY - 1.4, ZA - 0.01, ZA + 1.6)
        - &bx(-AX + 1.4 + lw, AX - 1.4 - lw, -AY + 1.4 + lw, AY - 1.4 - lw, ZA - 1.0, ZA + 3.0);
    let stalls = [[-26.0, -8.0], [-8.5, 8.0], [9.0, -8.0], [26.0, 8.0]]
        .into_iter()
        .map(|[x, y]| stall(cfg, x, y, rng, if y < 0.0 { -1.0 } else { 1.0 }))
        .collect::<Vec<_>>();
    union(&[vec![plate, m, rail], piers, stalls].concat())
}

fn hall(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let faces = vec![
        (
            "front",
            [-24.0, -8.0, 8.0, 24.0]
                .into_iter()
                .map(|u_| Opening { kind: "arch", u: u_, z0: 6.0, w: 5.0, h: 10.0, ..Opening::default() })
                .collect::<Vec<_>>(),
        ),
        (
            "back",
            [-24.0, -8.0, 8.0, 24.0]
                .into_iter()
                .map(|u_| Opening { kind: "arch", u: u_, z0: 6.0, w: 5.0, h: 10.0, ..Opening::default() })
                .collect::<Vec<_>>(),
        ),
        (
            "right",
            [-8.0, 8.0]
                .into_iter()
                .map(|u_| Opening { kind: "arch", u: u_, z0: 6.0, w: 5.0, h: 10.0, ..Opening::default() })
                .collect::<Vec<_>>(),
        ),
    ];
    let h = walls(cfg, 2.0 * AX, 2.0 * AY, HW, &faces, "stone", rng, 0.0, 0.0, T, FL);
    let lw = cfg.pick(1.4, 1.6);
    let groove = &bx(-AX + 1.4 - CLEAR, AX - 1.4 + CLEAR, -AY + 1.4 - CLEAR, AY - 1.4 + CLEAR, -1.0, 1.9)
        - &bx(-AX + 1.4 + lw + CLEAR, AX - 1.4 - lw - CLEAR, -AY + 1.4 + lw + CLEAR, AY - 1.4 - lw - CLEAR, -2.0, 3.0);
    // #1023: a string course at the hall's foot (marks the line over the arcade) and a cornice under
    // the eaves on the long faces
    let mut trim: Vec<Manifold> = Vec::new();
    for (f, l) in [("front", 2.0 * AX), ("back", 2.0 * AX), ("left", 2.0 * AY), ("right", 2.0 * AY)] {
        let band = union(&[
            bx(-l / 2.0, l / 2.0, -0.8, 0.3, 0.0, 1.0),
            hull(&[bx(-l / 2.0, l / 2.0, -0.8, 0.3, 0.99, 1.0), bx(-l / 2.0, l / 2.0, -0.01, 0.3, 1.79, 1.8)]),
        ]);
        trim.push(face_xf(&band, f, -AX, AX, -AY, AY));
        if matches!(f, "front" | "back") {
            trim.push(face_xf(&cornice(-l / 2.0, l / 2.0, HW, 1.0, 1.2), f, -AX, AX, -AY, AY));
        }
    }
    // #1023: the guild hall inside: a long table with benches, a ledger desk, grain sacks on a pallet
    let zf = FL;
    let mut ins = vec![bx(-12.0, 12.0, -2.4, 2.4, zf + 6.0 - cfg.pick(0.8, 1.2), zf + 6.0)];
    for x in [-10.5, 10.5] {
        ins.push(bx(x - 0.6, x + 0.6, -1.8, 1.8, zf - 0.01, zf + 5.3));
    }
    for sy in [-1.0, 1.0] {
        let st = cfg.pick(0.7, 1.1);
        ins.push(bx(-11.0, 11.0, sy * 4.4 - 0.8, sy * 4.4 + 0.8, zf + 3.4 - st, zf + 3.4));
        for x in [-9.5, 9.5] {
            ins.push(bx(x - 0.5, x + 0.5, sy * 4.4 - 0.6, sy * 4.4 + 0.6, zf - 0.01, zf + 3.45 - st));
        }
    }
    let (dx, dy) = (26.0, -11.0);
    // open ledger
    ins.extend([
        hull(&[
            bx(dx - 2.5, dx + 2.5, dy - 1.8, dy - 1.7, zf + 6.4, zf + 7.0 + cfg.pick(0.0, 0.4)),
            bx(dx - 2.5, dx + 2.5, dy + 1.7, dy + 1.8, zf + 5.4, zf + 6.0 + cfg.pick(0.0, 0.4)),
        ]),
        bx(dx - 2.0, dx + 2.0, dy - 1.4, dy + 1.4, zf - 0.01, zf + 5.5),
        bx(dx - 1.4, dx + 1.4, dy - 1.0, dy + 0.6, zf + 6.6, zf + 7.3),
    ]);
    let (px, py) = (-26.0, 10.0);
    ins.push(bx(px - 3.6, px + 3.6, py - 2.6, py + 2.6, zf - 0.01, zf + 0.8));
    for (_, [ox, oy, oz]) in [[-1.8, -1.2, 0.0], [1.8, -1.2, 0.0], [0.0, 1.2, 0.0], [0.0, 0.0, 1.1]].into_iter().enumerate() {
        ins.push(sphere(1.0, 14).scale(1.6, 1.1, 0.9).translate(px + ox, py + oy, zf + 1.6 + oz));
    }
    union(&[vec![&h - &groove], trim, ins].concat()).translate(0.0, 0.0, ZA)
}

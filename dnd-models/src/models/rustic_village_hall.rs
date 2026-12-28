//! Village hall, 3x2. Half-timber body (66 x 32) with a gabled entrance porch and a notice board on the
//! front, a long table with benches and a stone hearth inside, and a removable 50-degree shingle roof.
//! Two pieces: hall and roof.
use crate::geom::{M3, linspace, v};
use crate::kits::village::{
    FLOOR, Opening, T, add2, arange, bounds, bx, cone, cyl, cyl_x, cyl_y, cylinder, diff, hull, on_face, prism, prism_on,
    revolve, rod, scale2, section, sphere, sub2, union,
};
use crate::kits::village_walls::{floorboards, gable_roof, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// hall body: width, depth, wall height
const W: f64 = 66.0;
/// hall body: width, depth, wall height
const DP: f64 = 32.0;
/// hall body: width, depth, wall height
const HW: f64 = 50.0;
/// body shift: front wall outer face at y = -12
const YS: f64 = 4.0;
const XZ_Y: M3 = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]);
/// inner face of the end walls: x = +-30.6
const XI: f64 = W / 2.0 - T;
/// inner faces of the front and back walls: y = -9.6, 17.6
const YB: f64 = YS + DP / 2.0 - T;
/// inner faces of the front and back walls: y = -9.6, 17.6
const YF: f64 = YS - DP / 2.0 + T;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 158;
    let mut rng = Rng::new(seed as u64);
    let win = |u: f64, sh: bool| Opening { kind: "window", u, z0: 16.0, w: 8.0, h: 11.0, shutters: sh, ..Default::default() };
    let faces = vec![
        (
            "front",
            vec![
                Opening { kind: "door", u: 0.0, z0: FLOOR, w: 11.0, h: 31.0, leaf: "left", ..Default::default() },
                win(-24.0, true),
                win(24.0, true),
            ],
        ),
        ("back", vec![win(-21.0, false), win(0.0, false), win(21.0, false)]),
        ("left", vec![win(0.0, true)]),
        ("right", Vec::new()),
    ];
    let body = walls(cfg, W, DP, HW, &faces, "timber", &mut rng, 6.0, 0.0, 2.4, 2.0);
    let body = &body - &floorboards(W, DP, FLOOR, 2.4, 3.2);
    let body = &body + &on_face(&notice_board(cfg, 11.0, &mut rng), "front", W, DP);
    let body = body.translate(0.0, YS, 0.0);
    let inside = union(&[table(cfg), bench(-1.0), bench(9.0), chair(), hearth(cfg)]);
    // detail pass (#1740): a separate random stream, so the walls' textures keep their sequence
    let mut drng = Rng::new((seed + 7) as u64);
    let inside = union(&[
        inside.clone(),
        banner(cfg, -4.6),
        banner(cfg, 12.6),
        mantel(cfg),
        log_basket(cfg, 25.0, 13.6, &mut drng),
        fire_irons(cfg, -3.6),
        record_chest(cfg, -30.7, -27.2, -8.6, -3.4),
        wall_bench(cfg, -27.0, 20.0),
        peg_rail(cfg, 9.0, 18.5, FLOOR + 21.0),
        charter(cfg, -10.5, FLOOR + 17.0, FLOOR + 26.0),
        sconce(cfg, 10.5, FLOOR + 22.0),
    ]);
    // clear of the open door leaf (x -18.4 .. -7.4, to z 33)
    let outside = union(&[porch_bench(cfg, -30.2, -19.2), bell(cfg, -11.2, 35.6)]);
    let (roof, _) = gable_roof(
        cfg,
        W,
        DP,
        HW,
        &mut Rng::new((seed + 1) as u64),
        50.0,
        "shingle",
        2.6,
        2.0,
        2.4,
        "timber",
        None,
        None,
        3.0,
        None,
    );
    let roof = roof.translate(0.0, YS, 0.0);
    // porch roof must clear the main roof's front eave by 0.5 mm; shrink the half-span (45 degrees kept) if not
    let zmin_roof = bounds(&(&roof ^ &bx(-10.5, 10.5, -25.0, -11.0, 0.0, 200.0)))[2];
    let mut hs = 9.8;
    let mut porch_ = porch(cfg, hs);
    while bounds(&porch_)[5] > zmin_roof - 0.5 && hs > 7.0 {
        hs -= 0.2;
        porch_ = porch(cfg, hs);
    }
    assert!(bounds(&porch_)[5] <= zmin_roof - 0.5, "porch roof does not clear the main roof");
    let hall = union(&[body, inside, porch_, outside]);
    Ok(Built { pieces: vec![("hall", hall), ("roof", roof)], info: Vec::new() })
}

/// Gabled porch roof, ridge along Y, exactly 45 degrees: a 2 mm (vertical) slab on a half-span hs with
/// shingle grooves (resin only) and the timber gable triangle under it at the front.
fn porch_roof(cfg: &Cfg, hs: f64) -> Manifold {
    let ze = 34.6;
    let za = ze + hs;
    let mut slab = prism_on(
        &[[-hs, ze], [0.0, za], [hs, ze], [hs, ze + 2.0], [0.0, za + 2.0], [-hs, ze + 2.0]],
        -22.5,
        -11.7,
        XZ_Y,
        v(0.0, 0.0, 0.0),
    );
    if !cfg.fdm {
        let r2 = 0.5_f64.sqrt();
        let mut cuts = Vec::new();
        let slope = hs * 2.0_f64.sqrt();
        for s in arange(2.6, slope - 1.0, 2.6) {
            for sx in [1.0, -1.0] {
                let p = [sx * (hs - s * r2), ze + 2.0 + s * r2];
                let dv = [-sx * r2, r2];
                let nv = [sx * r2, r2];
                let pts = vec![
                    add2(p, scale2(nv, 0.2)),
                    add2(add2(p, scale2(dv, 0.35)), scale2(nv, 0.2)),
                    sub2(add2(p, scale2(dv, 0.35)), scale2(nv, 0.3)),
                    sub2(p, scale2(nv, 0.3)),
                ];
                cuts.push(prism_on(&pts.iter().copied().map(|q| q).collect::<Vec<_>>(), -23.0, -11.7, XZ_Y, v(0.0, 0.0, 0.0)));
            }
        }
        slab = diff(&slab, &cuts);
    }
    let mut gable = prism_on(&[[-(hs - 1.0), 36.35], [0.0, za + 0.1], [hs - 1.0, 36.35]], -21.0, -19.0, XZ_Y, v(0.0, 0.0, 0.0));
    if !cfg.fdm {
        // king post groove
        gable = &gable - &bx(-0.175, 0.175, -21.1, -20.7, 36.5, za - 1.0);
    }
    union(&[slab, gable])
}

/// Entrance porch in front of the door (y from -21.5 to -11.7): a fieldstone step, two posts on stone pads,
/// side plates, a front tie beam, 45-degree knee braces and the gabled roof.
fn porch(cfg: &Cfg, hs: f64) -> Manifold {
    let px = hs - 2.2;
    let mut step = bx(-9.7, 9.7, -21.5, -11.7, 0.0, FLOOR);
    if !cfg.fdm {
        let g = 0.175;
        step = diff(
            &step,
            &[
                [-19.4, -17.2, -15.0]
                    .into_iter()
                    .map(|y| bx(-9.8, 9.8, y - g, y + g, FLOOR - 0.3, FLOOR + 0.1))
                    .collect::<Vec<_>>(),
                vec![bx(0.5 - g, 0.5 + g, -21.6, -11.8, FLOOR - 0.3, FLOOR + 0.1)],
            ]
            .concat(),
        );
    }
    let mut parts = vec![step];
    let (bl, bh) = (5.0, 0.8);
    let yf = -18.6;
    let zb = 34.0;
    for s in [-1.0, 1.0] {
        let x = s * px;
        // post
        parts.push(bx(x - 1.2, x + 1.2, -21.0, -18.6, 0.0, 36.4));
        // stone pad
        parts.push(bx(x - 2.0, x + 2.0, -21.8, -17.8, FLOOR - 0.05, FLOOR + 1.2));
        // side plate (runs into the roof)
        parts.push(bx(x - 1.2, x + 1.2, -21.0, -11.7, zb, 38.05));
        parts.push(hull(&[
            bx(x - 0.6, x + 0.6, yf - 0.1, yf + bh, zb - bl - bh, zb - bl + bh),
            bx(x - 0.6, x + 0.6, yf + bl - bh, yf + bl + bh, zb - bh, zb + 0.05),
        ]));
    }
    // front tie beam
    parts.push(bx(-(hs - 1.0), hs - 1.0, -21.0, -18.6, zb, 36.4));
    parts.push(porch_roof(cfg, hs));
    union(&parts)
}

/// Notice board on the front wall (face-local, outer face at y = 0, outside at -y): a backing board in a
/// frame, four pinned papers at slight angles and a small gabled hood.
fn notice_board(cfg: &Cfg, u: f64, rng: &mut Rng) -> Manifold {
    let (z0, z1) = (18.0, 27.0);
    let bw = 3.25;
    let rw = cfg.fdm_min(0.6, 1.0);
    let pt = cfg.pick(0.6, 1.0);
    let yr = if cfg.fdm { -(1.0 + pt + 0.3) } else { -1.6 };
    let board = bx(u - bw, u + bw, -1.0, 0.05, z0, z1);
    let rim = &bx(u - bw - rw, u + bw + rw, yr, 0.05, z0 - rw, z1 + rw) - &bx(u - bw, u + bw, yr - 1.0, -0.99, z0, z1);
    let mut parts = vec![board, rim];
    let cells = vec![
        (u - 1.6, 24.75, [2.2, 2.8]),
        (u + 1.6, 24.75, [2.0, 2.4]),
        (u - 1.6, 20.25, [2.6, 2.0]),
        (u + 1.6, 20.25, [1.8, 2.6]),
    ];
    let pr = cfg.pick(0.35, 0.5);
    for (cu, cz, [pw, ph]) in cells.iter().copied() {
        let ang = rng.uniform(-8.0, 8.0);
        let paper = bx(-pw / 2.0, pw / 2.0, -pt, 0.05, -ph / 2.0, ph / 2.0).rotate(0.0, ang, 0.0).translate(cu, -1.0, cz);
        let pin = cyl_y(cu, cz + ph / 2.0 - 0.7, pr, -1.0 - pt - 0.4, -1.0 - pt + 0.05, 16);
        parts.extend([paper, pin]);
    }
    let zh = z1 + rw - 0.05;
    parts.push(prism_on(&[[u - 3.75, zh], [u + 3.75, zh], [u, zh + 2.5]], -2.0, 0.05, XZ_Y, v(0.0, 0.0, 0.0)));
    union(&parts)
}

/// Long trestle table along X, centered at y = 4: planked top on three splayed trestles joined by two
/// stretchers, with tankards, a candlestick, two rolled scrolls and a ledger on it.
fn table(cfg: &Cfg) -> Manifold {
    let zt = FLOOR + 9.0;
    let tt = 1.2;
    let mut top = bx(-20.0, 20.0, 1.6, 6.4, zt - tt, zt);
    if !cfg.fdm {
        top = diff(
            &top,
            &[3.2, 4.8].into_iter().map(|y| bx(-21.0, 21.0, y - 0.175, y + 0.175, zt - 0.3, zt + 0.1)).collect::<Vec<_>>(),
        );
    }
    let rl = cfg.r_haft(0.6);
    let mut parts = vec![top];
    let zt0 = zt - tt + 0.7;
    let zb0 = FLOOR - 0.2;
    for x in [-16.0, 0.0, 16.0] {
        for [yt, yb] in [[3.2, 1.0], [4.8, 7.0]] {
            parts.push(rod(v(x, yt, zt0), v(x, yb, zb0), rl, cfg.seg(24)));
        }
    }
    let f = (zt0 - (FLOOR + 3.0)) / (zt0 - zb0);
    let rs = cfg.r_haft(0.5);
    for [yt, yb] in [[3.2, 1.0], [4.8, 7.0]] {
        let ys = yt + (yb - yt) * f;
        parts.push(rod(v(-16.0, ys, FLOOR + 3.0), v(16.0, ys, FLOOR + 3.0), rs, cfg.seg(24)));
    }
    // tankards with handles
    let rh = cfg.r_haft(0.45);
    for [x, y] in [[-12.0, 3.0], [-7.5, 5.3], [9.0, 3.4]] {
        parts.push(cyl(x, y, zt - 0.05, 0.9, 1.65, 24));
        parts.push(rod(v(x + 0.6, y, zt + 0.4), v(x + 1.7, y, zt + 0.4), rh, cfg.seg(24)));
        parts.push(rod(v(x + 1.7, y, zt + 0.4), v(x + 1.7, y, zt + 1.3), rh, cfg.seg(24)));
        parts.push(rod(v(x + 1.7, y, zt + 1.3), v(x + 0.6, y, zt + 1.3), rh, cfg.seg(24)));
    }
    // candlestick
    let (cx, cy) = (-1.5, 4.0);
    parts.extend([
        cyl(cx, cy, zt - 0.05, cfg.pick(0.9, 1.0), 0.65, 24),
        cyl(cx, cy, zt + 0.5, cfg.fdm_min(0.6, 0.8), 2.5, 16),
        cyl(cx, cy, zt + 3.0, 0.6, 1.5, 16),
    ]);
    // scrolls and ledger
    parts.push(cyl_x(2.8, zt + 0.55, 0.6, 3.5, 7.0, 16));
    parts.push(cyl_x(5.4, zt + 0.55, 0.6, 4.0, 7.5, 16));
    parts.push(bx(11.5, 14.5, 2.9, 5.1, zt - 0.05, zt + 0.8));
    union(&parts)
}

/// Bench along X: a plank seat on three plank-leg pairs.
fn bench(yc: f64) -> Manifold {
    let zs = FLOOR + 5.0;
    let mut parts = vec![bx(-18.0, 18.0, yc - 1.2, yc + 1.2, zs - 1.2, zs)];
    parts.extend([-16.0, 0.0, 16.0].into_iter().map(|x| bx(x - 0.6, x + 0.6, yc - 1.2, yc + 1.2, FLOOR - 0.2, zs - 1.2 + 0.05)));
    union(&parts)
}

/// Head chair at the -X end of the table: a seat on four legs and a tall back.
fn chair() -> Manifold {
    let (x, y) = (-24.0, 4.0);
    let zs = FLOOR + 5.0;
    let mut parts = vec![
        bx(x - 2.0, x + 2.0, y - 2.0, y + 2.0, zs - 1.2, zs),
        bx(x - 2.0, x - 0.8, y - 2.0, y + 2.0, zs - 1.2, FLOOR + 13.0),
    ];
    parts.extend([-1.0, 1.0].into_iter().flat_map(|sx| {
        [-1.0, 1.0].into_iter().map(move |sy| {
            let q = if sx < 0.0 { [x - 2.0, x - 0.8] } else { [x + 0.8, x + 2.0] };
            let p = if sy < 0.0 { [y - 2.0, y - 0.8] } else { [y + 0.8, y + 2.0] };
            bx(q[0], q[1], p[0], p[1], FLOOR - 0.2, zs - 1.2 + 0.05)
        })
    }));
    union(&parts)
}

/// Fireplace breast of fieldstone against the inside of the east wall, with a firebox (cut only into the
/// breast) holding three logs, and a hearthstone in front.
fn hearth(cfg: &Cfg) -> Manifold {
    let breast = bx(27.6, 30.6, -2.0, 10.0, 0.0, 40.0);
    let mut breast = &breast - &bx(28.6, 30.7, 0.5, 7.5, FLOOR, 12.0);
    if !cfg.fdm {
        for z in arange(5.0, 39.0, 3.4) {
            breast = &breast - &bx(27.5, 27.9, -2.1, 10.1, z - 0.175, z + 0.175);
        }
    }
    let stone = bx(26.8, 28.7, -2.4, 10.4, FLOOR - 0.3, FLOOR + 0.6);
    let rl = 0.9;
    let logs = [[0.0, 1.0, 6.8, FLOOR + 0.85], [0.1, 1.4, 6.4, FLOOR + 2.5], [-0.1, 1.8, 6.0, FLOOR + 4.15]]
        .into_iter()
        .map(|[dx, y0, y1, z]| rod(v(29.6 + dx, y0, z), v(29.6 + dx, y1, z), rl, cfg.seg(24)))
        .collect::<Vec<_>>();
    union(&[vec![breast, stone], logs].concat())
}

fn ell(cfg: &Cfg, x: f64, y: f64, z: f64, rx: f64, ry: f64, rz: f64, seg: i64) -> Manifold {
    sphere(1.0, cfg.seg(seg as usize)).scale(rx, ry, rz).translate(x, y, z)
}

/// Banner hung on the west wall (inner face x = -XI, room at +x): a pole on two pegs with ball finials, a
/// cloth with a swallowtail foot, a lozenge emblem and a band in relief.
fn banner(cfg: &Cfg, yc: f64) -> Manifold {
    let ct = cfg.pick(0.9, 1.1);
    let rp = cfg.pick(0.6, 0.7);
    let rel = cfg.pick(0.45, 0.6);
    let x0 = -XI - 0.1;
    let (zt, zb) = (FLOOR + 31.5, FLOOR + 17.5);
    let hw = 2.3;
    let cloth = bx(x0, -XI + ct, yc - hw, yc + hw, zb, zt);
    let cloth = &cloth - &prism(&[[yc - 1.4, zb - 0.1], [yc + 1.4, zb - 0.1], [yc, zb + 2.6]], x0 - 1.0, -XI + ct + 1.0);
    let xr = -XI + ct;
    let emblem =
        bx(-1.25, 1.25, -1.25, 1.25, 0.0, rel).rotate(0.0, 0.0, 45.0).rotate(0.0, 90.0, 0.0).translate(xr - 0.05, yc, zb + 8.5);
    let band = bx(xr - 0.05, xr + rel, yc - hw, yc + hw, zb + 4.2, zb + 5.2);
    let zp = zt + 0.6;
    let pole = cyl_y(xr + 0.3, zp, rp, yc - hw - 0.8, yc + hw + 0.8, 16);
    let fin = [-1.0, 1.0].into_iter().map(|s| ell(cfg, xr + 0.3, yc + s * (hw + 1.2), zp, 0.8, 0.8, 0.8, 16)).collect::<Vec<_>>();
    let pegs = [yc - hw + 0.6, yc + hw - 0.6]
        .into_iter()
        .map(|y| bx(x0, xr + 0.6, y - 0.5, y + 0.5, zp - 1.4, zp - 0.2))
        .collect::<Vec<_>>();
    union(&[vec![cloth, emblem, band, pole], fin, pegs].concat())
}

/// Pricket candlestick: a round foot, a stem, a drip pan and a candle.
fn candlestick(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    union(&[
        cyl(x, y, z - 0.05, cfg.pick(0.9, 1.0), 0.6, 20),
        cyl(x, y, z + 0.5, cfg.fdm_min(0.45, 0.55), 1.8, 12),
        cyl(x, y, z + 2.2, cfg.pick(0.75, 0.85), cfg.fdm_min(0.45, 0.6), 16),
        cyl(x, y, z + 2.5, 0.5, 1.8, 12),
    ])
}

/// Earthenware jug with a strap handle toward -x.
fn jug(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let prof = vec![
        [0.0, 0.0],
        [r * 0.75, 0.0],
        [r, h * 0.3],
        [r * 0.9, h * 0.6],
        [r * 0.5, h * 0.8],
        [r * 0.5, h - 0.4],
        [r * 0.62, h - 0.2],
        [r * 0.62, h],
        [0.0, h],
    ];
    let body = revolve(&section(&prof), cfg.seg(32)).translate(x, y, z - 0.05);
    let mut strap = bx(x - r - 0.9, x - r * 0.5, y - 0.45, y + 0.45, z + h * 0.35, z + h - 0.2);
    if !cfg.fdm {
        strap = &strap - &bx(x - r - 0.1, x - r * 0.9, y - 1.0, y + 1.0, z + h * 0.35 + 0.8, z + h - 1.0);
    }
    union(&[body, strap])
}

/// Oak mantel shelf across the hearth breast (front face x = 27.6) on two corbels, with two candlesticks
/// and a jug on it.
fn mantel(cfg: &Cfg) -> Manifold {
    let st = cfg.fdm_min(1.0, 1.2);
    let zs = FLOOR + 14.0;
    let mut parts = vec![bx(25.9, 27.8, -2.6, 10.6, zs - st, zs)];
    parts.extend([-1.6, 9.6].into_iter().map(|y| {
        prism_on(&[[27.7, zs - st + 0.05], [26.2, zs - st + 0.05], [27.7, zs - 3.2]], y - 0.5, y + 0.5, XZ_Y, v(0.0, 0.0, 0.0))
    }));
    parts.extend([candlestick(cfg, 26.8, -1.3, zs), candlestick(cfg, 26.8, 9.3, zs), jug(cfg, 26.9, 4.0, zs, 1.1, 2.8)]);
    union(&parts)
}

/// Wicker log basket by the hearth: a tapered body with weave grooves (resin only), a rolled rim and three
/// split logs standing in it at a slant.
fn log_basket(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let (r, h) = (2.3, 3.6);
    let mut body = cone(x, y, FLOOR - 0.3, r - 0.3, r, h + 0.3, cfg.seg(32));
    if !cfg.fdm {
        body = diff(
            &body,
            &arange(FLOOR + 0.8, FLOOR + h - 0.8, 0.9)
                .into_iter()
                .map(|z| {
                    &cyl(x, y, z, r + 1.0, 0.35, cfg.seg(32))
                        - &cyl(x, y, z - 0.5, r - 0.62 + 0.3 * (z - FLOOR) / h, 1.4, cfg.seg(32))
                })
                .collect::<Vec<_>>(),
        );
    }
    let rim = cyl(x, y, FLOOR + h - cfg.pick(0.9, 1.3), r + 0.4, cfg.pick(0.9, 1.3), cfg.seg(32));
    let mut logs = Vec::new();
    for (k, [dx, dy]) in [[-0.8, -0.6], [0.7, -0.4], [0.0, 0.8]].into_iter().enumerate() {
        let a = rng.uniform(0.0, 360.0);
        let lg =
            cylinder(6.0, 0.85, 0.85, 7).rotate(0.0, 0.0, a).rotate(12.0 * (if k % 2 != 0 { 1 } else { -1 }) as f64, 8.0, 0.0);
        logs.push(lg.translate(x + dx, y + dy, FLOOR + 0.6));
    }
    union(&[vec![body, rim], logs].concat())
}

/// Poker and shovel leaning on the south end of the hearth breast.
fn fire_irons(cfg: &Cfg, y: f64) -> Manifold {
    let rh = cfg.r_haft(0.45);
    let poker = rod(v(26.0, y, FLOOR - 0.2), v(27.2, y + 0.4, FLOOR + 11.0), rh, cfg.seg(24));
    let hook = rod(v(26.0, y, FLOOR + 0.2), v(26.0, y - 1.0, FLOOR + 1.0), rh, cfg.seg(24));
    let sh = rod(v(25.8, y - 1.6, FLOOR + 1.6), v(27.2, y - 1.2, FLOOR + 10.5), rh, cfg.seg(24));
    let blade = bx(25.2, 26.6, y - 2.6, y - 0.6, FLOOR - 0.2, FLOOR + 1.8).rotate(0.0, 0.0, 0.0);
    let blade = &blade
        - &bx(
            25.2 + cfg.pick(0.6, 1.0),
            27.0,
            y - 2.6 + cfg.pick(0.6, 1.0),
            y - 0.6 - cfg.pick(0.6, 1.0),
            FLOOR + 0.6,
            FLOOR + 3.0,
        );
    let knob = vec![
        ell(cfg, 27.25, y + 0.42, FLOOR + 11.2, 0.6, 0.6, 0.6, 12),
        ell(cfg, 27.25, y - 1.18, FLOOR + 10.7, 0.6, 0.6, 0.6, 12),
    ];
    union(&[vec![poker, hook, sh, blade], knob].concat())
}

/// Iron-banded record chest: a plank box with a slightly overhanging lid, the lid seam and board joints cut
/// (resin only), two iron straps over the lid and front, a hasp and end handles.
fn record_chest(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64) -> Manifold {
    let h = 3.6;
    let body = bx(x0, x1, y0, y1, FLOOR - 0.2, FLOOR + h - 0.9);
    let lid = hull(&[
        bx(x0 - 0.3, x1 + 0.3, y0 - 0.3, y1 + 0.3, FLOOR + h - cfg.pick(0.9, 1.4), FLOOR + h - 0.4),
        bx(x0, x1, y0 + 0.4, y1 - 0.4, FLOOR + h - 0.4, FLOOR + h + 0.3),
    ]);
    let mut cuts = Vec::new();
    if !cfg.fdm {
        cuts = vec![
            &bx(x0 - 1.0, x1 + 1.0, y0 - 1.0, y1 + 1.0, FLOOR + 1.4, FLOOR + 1.75)
                - &bx(x0 + 0.35, x1 - 0.35, y0 + 0.35, y1 - 0.35, 0.0, 20.0),
        ];
    }
    let sp = cfg.pick(0.35, 0.5);
    let mut straps = Vec::new();
    let lb = FLOOR + h - cfg.pick(0.9, 1.4);
    // straps follow the lid's sloped top, so no strap edge stands clear of it
    for y in [y0 + 1.1, y1 - 1.1] {
        straps.push(hull(&[
            bx(x0 - 0.3 - sp, x1 + 0.3 + sp, y - 0.45, y + 0.45, lb - 0.1, FLOOR + h - 0.4 + sp * 0.4),
            bx(x0 - sp, x1 + sp, y - 0.45, y + 0.45, FLOOR + h - 0.4, FLOOR + h + 0.3 + sp),
        ]));
        straps.push(bx(x1 - 0.1, x1 + sp, y - 0.45, y + 0.45, FLOOR + 0.2, FLOOR + h));
    }
    let xm = (x0 + x1) / 2.0;
    let ym = (y0 + y1) / 2.0;
    let hasp = bx(x1 + 0.2, x1 + 0.3 + cfg.pick(0.5, 0.7), ym - 0.6, ym + 0.6, FLOOR + h - 2.0, FLOOR + h - 0.2);
    let handles = [[y0, 1.0], [y1, -1.0]]
        .into_iter()
        .map(|[yy, s]| {
            if s > 0.0 {
                bx(xm - 0.9, xm + 0.9, yy - 0.7 * s, yy + 0.05 * s, FLOOR + 1.8, FLOOR + 2.4)
            } else {
                bx(xm - 0.9, xm + 0.9, yy - 0.05, yy + 0.7, FLOOR + 1.8, FLOOR + 2.4)
            }
        })
        .collect::<Vec<_>>();
    union(&[vec![diff(&union(&[body, lid]), &cuts), hasp], straps, handles].concat())
}

/// Plank bench against the back wall (inner face YB, room at -y) on plank legs.
fn wall_bench(cfg: &Cfg, x0: f64, x1: f64) -> Manifold {
    let zs = FLOOR + 5.0;
    let st = cfg.fdm_min(1.0, 1.2);
    let mut parts = vec![bx(x0, x1, YB - 2.4, YB + 0.1, zs - st, zs)];
    parts.extend(linspace(x0 + 1.0, x1 - 1.0, 5).map(|x| bx(x - 0.6, x + 0.6, YB - 2.2, YB + 0.05, FLOOR - 0.2, zs - st + 0.05)));
    union(&parts)
}

/// Cloak hung by its hood from a peg on the front wall (inner face YF, room at +y): a hull of a gathered
/// neck and a broad hem, flattened against the wall, with the hood bunched over the peg.
fn cloak(cfg: &Cfg, x: f64, zpeg: f64) -> Manifold {
    let mut body = hull(&[
        ell(cfg, x, YF + 0.7, zpeg - 1.4, 1.0, 0.7, 0.8, 20),
        ell(cfg, x, YF + 1.0, zpeg - 7.5, 2.4, 1.0, 1.2, 20),
        ell(cfg, x + 0.3, YF + 0.9, zpeg - 9.5, 2.2, 0.9, 0.6, 20),
    ]);
    let hood = ell(cfg, x, YF + 1.2, zpeg - 0.6, 1.3, 1.1, 1.3, 20);
    // two folds down the front
    if !cfg.fdm {
        body = diff(
            &body,
            &[-0.9, 0.9]
                .into_iter()
                .map(|dx| bx(x + dx - 0.2, x + dx + 0.2, YF + 1.5, YF + 3.0, zpeg - 9.0, zpeg - 3.5))
                .collect::<Vec<_>>(),
        );
    }
    union(&[body, hood])
}

/// Peg rail on the front wall east of the door with two cloaks and a satchel.
fn peg_rail(cfg: &Cfg, x0: f64, x1: f64, z: f64) -> Manifold {
    let rh = cfg.r_haft(0.45);
    let rail = bx(x0, x1, YF - 0.1, YF + 0.9, z - 0.6, z + 0.6);
    let pegs = [x0 + 1.5, x0 + 5.5, x1 - 1.5]
        .into_iter()
        .map(|x| rod(v(x, YF + 0.8, z), v(x, YF + 2.0, z + 0.5), rh, cfg.seg(24)))
        .collect::<Vec<_>>();
    let bag = bx(x1 - 3.0, x1, YF + 0.8, YF + 2.0, z - 6.5, z - 3.5);
    let flap = bx(x1 - 3.1, x1 + 0.1, YF + 1.8, YF + 2.3, z - 4.8, z - 3.4);
    let strap = vec![
        rod(v(x1 - 2.6, YF + 1.6, z - 3.6), v(x1 - 1.5, YF + 1.8, z + 0.4), rh, cfg.seg(24)),
        rod(v(x1 - 0.4, YF + 1.6, z - 3.6), v(x1 - 1.5, YF + 1.8, z + 0.4), rh, cfg.seg(24)),
    ];
    union(&[vec![rail, bag, flap, cloak(cfg, x0 + 1.5, z + 0.3), cloak(cfg, x0 + 5.5, z + 0.3)], pegs, strap].concat())
}

/// Framed charter on the back wall: a moulded frame, a recessed board with ruled lines (resin only) and a
/// hanging wax seal on a ribbon.
fn charter(cfg: &Cfg, xc: f64, z0: f64, z1: f64) -> Manifold {
    let fw = cfg.pick(0.8, 1.0);
    let hw = 3.2;
    let fr = bx(xc - hw - fw, xc + hw + fw, YB - 1.1, YB + 0.1, z0 - fw, z1 + fw);
    let mut fr = &fr - &bx(xc - hw, xc + hw, YB - 2.0, YB - 0.5, z0, z1);
    let mut parts = vec![fr.clone()];
    if !cfg.fdm {
        fr = diff(
            &fr,
            &arange(z0 + 3.0, z1 - 0.8, 1.2)
                .into_iter()
                .map(|z| bx(xc - hw + 0.8, xc + hw - 0.8, YB - 0.7, YB - 0.3, z, z + 0.3))
                .collect::<Vec<_>>(),
        );
        parts = vec![fr];
    }
    parts.push(bx(xc - 0.4, xc + 0.4, YB - 1.0, YB - 0.4, z0 - 2.0, z0 + 0.5));
    parts.push(cyl_y(xc, z0 - 2.4, 1.0, YB - 1.6, YB - 0.4, 20));
    union(&parts)
}

/// Wall sconce on the back wall: a backplate, an arm, a drip cup and a candle.
fn sconce(cfg: &Cfg, xc: f64, z: f64) -> Manifold {
    let rh = cfg.r_haft(0.45);
    let plate = bx(xc - 0.9, xc + 0.9, YB - 0.6, YB + 0.1, z - 2.5, z + 1.0);
    let arm = rod(v(xc, YB - 0.4, z - 1.8), v(xc, YB - 2.4, z - 0.4), rh, cfg.seg(24));
    let cup = cyl(xc, YB - 2.4, z - 0.6, cfg.pick(0.8, 0.9), cfg.fdm_min(0.5, 0.6), 16);
    let candle = cyl(xc, YB - 2.4, z - 0.2, 0.5, 2.0, 12);
    union(&[plate, arm, cup, candle])
}

/// Bench against the outside of the front wall (outer face y = YS - DP / 2) under the west window, on plank
/// legs.
fn porch_bench(cfg: &Cfg, x0: f64, x1: f64) -> Manifold {
    let yw = YS - DP / 2.0;
    let zs = 5.2;
    let st = cfg.fdm_min(1.0, 1.4);
    let mut parts = vec![bx(x0, x1, yw - 2.6, yw + 0.1, zs - st, zs)];
    let lw = cfg.pick(0.6, 0.8);
    parts.extend([x0 + 1.0, x1 - 1.0].into_iter().map(|x| bx(x - lw, x + lw, yw - 2.4, yw + 0.05, -0.0, zs - st + 0.05)));
    union(&parts)
}

/// Summons bell on a wall bracket above the open door leaf: a bracket arm with a brace from the front wall, a bell of
/// revolution (mouth hollowed on resin) with its clapper ball, and a pull rope.
fn bell(cfg: &Cfg, x: f64, zb: f64) -> Manifold {
    let yw = YS - DP / 2.0;
    let yb = yw - 4.0;
    let arm = bx(x - 0.6, x + 0.6, yb - 0.8, yw + 0.1, zb, zb + 1.2);
    let brace = rod(v(x, yw + 0.05, zb - 2.2), v(x, yw - 2.6, zb + 0.2), cfg.r_haft(0.5), cfg.seg(24));
    let prof =
        vec![[0.0, 0.0], [1.5, 0.0], [1.7, 0.25], [1.6, cfg.pick(0.6, 1.0)], [1.15, 1.6], [1.0, 2.4], [0.75, 2.9], [0.0, 3.0]];
    let mut bell = revolve(&section(&prof), cfg.seg(32));
    if !cfg.fdm {
        bell = &bell - &revolve(&section(&[[0.0, -0.1], [0.85, -0.1], [0.7, 1.3], [0.0, 1.5]]), cfg.seg(32));
    }
    let bell = bell.translate(x, yb, zb - 3.1);
    let clapper = &ell(cfg, x, yb, zb - 3.4, 0.55, 0.55, 0.55, 12)
        + &rod(v(x, yb, zb - 1.2), v(x, yb, zb - 3.4), cfg.r_haft(0.4), cfg.seg(24));
    let yoke = bx(x - 0.5, x + 0.5, yb - 0.6, yb + 0.6, zb - 0.2, zb + 0.1);
    let rope = rod(v(x, yb, zb - 3.2), v(x, yb, zb - 9.0), cfg.r_haft(0.45), cfg.seg(24));
    let tassel = ell(cfg, x, yb, zb - 9.3, 0.6, 0.6, 0.8, 12);
    union(&[arm, brace, bell, clapper, yoke, rope, tassel])
}

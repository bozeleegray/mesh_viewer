//! Log Cabin (2x2). Pieces: base, roof.
use crate::geom::{V3, v};
use crate::kits::arctic_village::{G, clip_plate, drift, face, fur, pot, snow_cap};
use crate::kits::desert::{lip, lip_gap, xprism};
use crate::kits::village::{
    arange, bx, cone, cyl, cyl_x, cyl_y, cylinder, diff, hull, minmax, prism, rod, section, sphere, union,
};
use crate::kits::village_terrain::{SNOW, snow_plate};
use crate::kits::village_walls::stone_texture;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// log radius
const LR: f64 = 1.6;
/// course pitch on one wall
const LS: f64 = 2.8;
/// log centrelines
const CY: f64 = 11.0;
/// log centrelines
const CX: f64 = 15.0;
/// inner wall faces
const IY: f64 = CY - LR;
/// inner wall faces
const IX: f64 = CX - LR;
/// wall top (roof seat)
const ZW: f64 = SNOW + 34.0;
/// floor top
const FZ: f64 = SNOW + 0.6;
/// door half-width, height above the plate
const DW: f64 = 4.6;
/// door half-width, height above the plate
const DH: f64 = 31.0;
/// window sill and head
const WZ0: f64 = SNOW + 13.0;
/// window sill and head
const WZ1: f64 = SNOW + 21.0;
/// log ends past the corner crossing
const EXT: f64 = 2.6;
/// chimney stack
const CHX0: f64 = CX + LR - 0.3;
/// chimney stack
const CHX1: f64 = CX + LR + 6.6;
/// chimney stack
const CHY: f64 = 3.6;
/// chimney top
const ZCH: f64 = ZW + 21.0;
const CABIN_WINDOWS: &[(&'static str, [f64; 2], f64)] =
    &[("front", [9.5, -CY - LR], 2.5), ("back", [-5.5, CY + LR], 3.0), ("left", [-CX - LR, 0.0], 3.0)];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 200;
    let mut rng = Rng::new(seed);
    Ok(Built { pieces: vec![("base", cabin_base(cfg, &mut rng)), ("roof", clip_plate(&cabin_roof(cfg)))], info: Vec::new() })
}

/// Round log along X or Y between scalar ends p0, p1; other coordinates in axis tuple
/// ('x', y, zc) or ('y', x, zc). Resin: a ring of end grain cut into both ends.
fn log(cfg: &Cfg, p0: f64, p1: f64, axis: (&'static str, f64, f64), r: f64) -> Manifold {
    let (kind, a, zc) = axis;
    let s = cfg.seg(24);
    let m = if kind == "x" { cyl_x(a, zc, r, p0, p1, s) } else { cyl_y(a, zc, r, p0, p1, s) };
    if cfg.fdm {
        return m;
    }
    let mut cuts = Vec::new();
    for [e, sg] in [[p0, -1.0], [p1, 1.0]] {
        let [lo, hi] = if sg > 0.0 { [e - 0.3, e + 0.1] } else { [e - 0.1, e + 0.3] };
        if kind == "x" {
            cuts.push(&cyl_x(a, zc, r * 0.5 + 0.15, lo, hi, s) - &cyl_x(a, zc, r * 0.5 - 0.15, lo - 1.0, hi + 1.0, s));
        } else {
            cuts.push(&cyl_y(a, zc, r * 0.5 + 0.15, lo, hi, s) - &cyl_y(a, zc, r * 0.5 - 0.15, lo - 1.0, hi + 1.0, s));
        }
    }
    diff(&m, &cuts)
}

fn cabin_walls(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts = Vec::new();
    let mut zc = SNOW + LR - 0.4;
    let mut zy = zc - LS / 2.0;
    while zy - LR < ZW {
        if zc - LR < ZW {
            for y in [-CY, CY] {
                parts.push(log(cfg, -CX - EXT, CX + EXT, ("x", y, zc), LR * rng.uniform(0.97, 1.03)));
            }
        }
        for x in [-CX, CX] {
            parts.push(log(cfg, -CY - EXT, CY + EXT, ("y", x, zy), LR * rng.uniform(0.97, 1.03)));
        }
        zc += LS;
        zy += LS;
    }
    // backing slabs (wall core from the log centreline to the inner face)
    parts.extend([
        bx(-CX, CX, -CY, -IY, SNOW - 0.3, ZW),
        bx(-CX, CX, IY, CY, SNOW - 0.3, ZW),
        bx(-CX, -IX, -CY, CY, SNOW - 0.3, ZW),
        bx(IX, CX, -CY, CY, SNOW - 0.3, ZW),
    ]);
    // chinking in the outer seams between courses
    let mut zc = SNOW + LR - 0.4;
    while zc < ZW {
        let zs = zc + LS / 2.0;
        for [y, s] in [[-CY, -1.0], [CY, 1.0]] {
            let [y0, y1] = minmax(y, y + s * 0.9);
            parts.push(bx(-CX + LR, CX - LR, y0, y1, zs - 0.5, zs + 0.5));
        }
        let zsy = zc;
        for [x, s] in [[-CX, -1.0], [CX, 1.0]] {
            let [x0, x1] = minmax(x, x + s * 0.9);
            parts.push(bx(x0, x1, -CY + LR, CY - LR, zsy - 0.5, zsy + 0.5));
        }
        zc += LS;
    }
    &union(&parts) ^ &bx(-30.0, 30.0, -30.0, 30.0, SNOW - 0.5, ZW)
}

/// Window in front-face local coordinates (outer log face at y = 0, wall to y = 2 LR):
/// returns (cut, dress).
fn window(cfg: &Cfg, hw: f64) -> (Manifold, Manifold) {
    let cut = bx(-hw, hw, -3.0, 2.0 * LR + 0.6, WZ0, WZ1);
    let fb = 1.2;
    let (yo, yi) = (-0.6, LR);
    let mut dress = vec![
        bx(-hw - fb, -hw, yo, yi, WZ0 - 1.2, WZ1 + fb),
        bx(hw, hw + fb, yo, yi, WZ0 - 1.2, WZ1 + fb),
        bx(-hw - fb, hw + fb, yo, yi, WZ1, WZ1 + fb),
        bx(-hw - 1.8, hw + 1.8, -1.8, yi, WZ0 - 1.2, WZ0),
    ];
    let mw = cfg.fdm_min(0.8, 1.0);
    let ym = LR;
    dress.extend([
        bx(-mw / 2.0, mw / 2.0, ym - mw / 2.0, ym + mw / 2.0, WZ0 - 0.1, WZ1 + 0.1),
        bx(-hw - 0.1, hw + 0.1, ym - mw / 2.0, ym + mw / 2.0, (WZ0 + WZ1) / 2.0 - mw / 2.0, (WZ0 + WZ1) / 2.0 + mw / 2.0),
    ]);
    dress.push(snow_cap(cfg, 0.0, -0.8, WZ0 - 0.05, hw + 1.4, 1.0, cfg.pick(0.6, 0.8)));
    (cut, union(&dress))
}

fn door_dress(cfg: &Cfg) -> Manifold {
    let (y0, y1) = (-CY - LR - 0.4, -CY + LR);
    let mut parts = vec![
        bx(-DW - 1.4, -DW, y0, y1, SNOW - 0.1, SNOW + DH + 1.6),
        bx(DW, DW + 1.4, y0, y1, SNOW - 0.1, SNOW + DH + 1.6),
        bx(-DW - 1.4, DW + 1.4, y0, y1, SNOW + DH, SNOW + DH + 1.6),
    ];
    // leaf swung in against the left jamb
    let (lx0, lx1) = (-DW - 0.3, -DW + 1.2);
    let (ly0, ly1) = (-IY - 0.5, -IY + 9.6);
    let mut leaf = bx(lx0, lx1, ly0, ly1, FZ, SNOW + DH - 0.4);
    if !cfg.fdm {
        leaf = diff(
            &leaf,
            &arange(ly0 + 2.4, ly1 - 0.6, 2.4)
                .into_iter()
                .map(|y| bx(lx1 - 0.3, lx1 + 0.1, y - 0.17, y + 0.17, FZ + 0.5, SNOW + DH - 0.9))
                .collect::<Vec<_>>(),
        );
    }
    parts.push(leaf);
    for z in [FZ + 5.0, SNOW + DH - 7.0] {
        parts.push(bx(lx1 - 0.1, lx1 + cfg.fdm_min(0.6, 1.0), ly0 + 1.0, ly1 - 0.6, z, z + 1.4));
    }
    parts.push(sphere(cfg.pick(0.55, 0.7), cfg.seg(12)).translate(lx1 + 0.4, ly1 - 1.5, FZ + 14.0));
    union(&parts)
}

fn chimney(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let xc = (CHX0 + CHX1) / 2.0;
    let stack = bx(CHX0, CHX1, -CHY, CHY, SNOW - 0.3, ZCH);
    let mut tex = vec![
        face(
            &stone_texture(CHX1 - CHX0, SNOW, ZCH - 1.4, rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.15, 0.4], false, 0.0),
            "front",
            [xc, -CHY],
        ),
        face(
            &stone_texture(CHX1 - CHX0, SNOW, ZCH - 1.4, rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.15, 0.4], false, 0.0),
            "back",
            [xc, CHY],
        ),
        face(
            &stone_texture(2.0 * CHY, SNOW, ZCH - 1.4, rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.15, 0.4], false, 0.0),
            "right",
            [CHX1, 0.0],
        ),
    ];
    // the face above the roof; FDM leaves it plain so the roof notch keeps a 1 mm wall
    if !cfg.fdm {
        tex.push(face(
            &stone_texture(2.0 * CHY, ZW + 0.5, ZCH - 1.4, rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.15, 0.4], false, 0.0),
            "left",
            [CHX0, 0.0],
        ));
    }
    let tex = tex.iter().map(|t| t ^ &bx(CHX0 - 0.45, CHX1 + 0.6, -CHY - 0.6, CHY + 0.6, SNOW, ZCH)).collect::<Vec<_>>();
    let cap = bx(CHX0 - 0.1, CHX1 + 0.6, -CHY - 0.6, CHY + 0.6, ZCH - 1.4, ZCH);
    let flue = bx(CHX0 + 2.0, CHX1 - 2.0, -CHY + 1.6, CHY - 1.6, ZCH - 5.0, ZCH + 1.0);
    let snow = [[CHX0 + 0.9, -CHY + 0.4], [CHX1 - 0.6, CHY - 0.2]]
        .into_iter()
        .map(|[x, y]| snow_cap(cfg, x, y, ZCH - 0.05, 1.3, 1.1, cfg.pick(0.6, 0.8)))
        .collect::<Vec<_>>();
    diff(&union(&[vec![stack, cap], tex, snow].concat()), &[flue])
}

fn fireplace(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (x0, x1) = (IX - 4.2, IX + 0.2);
    let hy = CHY;
    let body = bx(x0, x1, -hy, hy, SNOW - 0.1, SNOW + 10.0);
    let tex = &face(
        &stone_texture(2.0 * hy, FZ, SNOW + 9.0, rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.15, 0.4], false, 0.0),
        "left",
        [x0, 0.0],
    ) ^ &bx(x0 - 0.6, x1, -hy, hy, SNOW, SNOW + 10.0);
    let opening = bx(x0 - 0.6, IX - 1.0, -2.2, 2.2, FZ, FZ + 4.8);
    let fp = diff(&union(&[body, tex]), &[opening]);
    let mantel = bx(x0 - 0.9, x0 + 0.5, -hy - 0.6, hy + 0.6, SNOW + 9.2, SNOW + 10.2);
    let hearth = bx(x0 - 3.0, x0 + 0.1, -hy, hy, SNOW - 0.1, FZ + 0.4);
    let lr = cfg.pick(0.55, 0.6);
    let logs = vec![
        rod(v(x0 + 0.6, -1.4, FZ + lr - 0.15), v(IX - 1.4, 1.2, FZ + lr - 0.15), lr, cfg.seg(12)),
        rod(v(x0 + 0.6, 1.4, FZ + lr - 0.15), v(IX - 1.4, -1.2, FZ + lr - 0.15), lr, cfg.seg(12)),
    ];
    let items = if !cfg.fdm {
        vec![pot(cfg, x0 - 0.4, -2.6, SNOW + 10.2, 0.9, 1.4), pot(cfg, x0 - 0.4, 2.4, SNOW + 10.2, 0.9, 1.4)]
    } else {
        Vec::new()
    };
    union(&[vec![fp, mantel, hearth], logs, items].concat())
}

fn cabin_interior(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts = Vec::new();
    let mut floor = bx(-IX - 0.1, IX + 0.1, -IY - 0.1, IY + 0.1, SNOW - 0.1, FZ);
    if !cfg.fdm {
        floor = diff(
            &floor,
            &arange(-IY + 2.6, IY - 0.5, 2.6)
                .into_iter()
                .map(|y| bx(-IX, IX, y - 0.17, y + 0.17, FZ - 0.3, FZ + 1.0))
                .collect::<Vec<_>>(),
        );
    }
    parts.push(floor);
    // bunk with a fur and a bolster, back-left corner
    let bz = FZ + 4.5;
    parts.push(bx(-IX - 0.1, -2.0, IY - 5.6, IY + 0.1, FZ - 0.1, bz));
    parts.push(fur(cfg, -IX + 0.6, -2.8, IY - 5.2, IY - 0.4, bz, rng));
    parts.push(sphere(1.0, cfg.seg(20)).scale(1.6, 2.0, 0.9).translate(-IX + 2.4, IY - 2.8, bz + 0.9));
    // table on a flared pedestal and a log-round stool
    parts.push(bx(-9.0, -7.0, -4.0, -2.0, FZ - 0.1, FZ + 4.1));
    parts.push(hull(&[bx(-9.0, -7.0, -4.0, -2.0, FZ + 4.0, FZ + 4.1), bx(-11.0, -5.0, -5.5, -0.5, FZ + 6.8, FZ + 7.8)]));
    parts.push(pot(cfg, -9.6, -3.4, FZ + 7.8, 1.1, 1.5));
    parts.push(cyl(-8.0, 1.6, FZ - 0.1, 1.6, 4.6, cfg.seg(24)));
    // log stack by the fireplace
    let lr = 0.9;
    for [y, z] in [[-7.8, FZ + lr - 0.2], [-6.2, FZ + lr - 0.2], [-7.0, FZ + lr + 1.2]] {
        parts.push(rod(v(4.0, y, z), v(8.4, y, z), lr, cfg.seg(16)));
    }
    parts.push(fireplace(cfg, rng));
    // own generator: the rest keeps its sequence
    parts.extend(cabin_fittings(cfg, &mut Rng::new(1224)));
    union(&parts)
}

fn woodpile(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (x0, x1) = (-13.4, -6.8);
    let (y0, y1) = (-CY - LR - 3.4, -CY - LR + 0.2);
    let mut parts = Vec::new();
    let r = 0.95;
    for row in 0..3 {
        let z = SNOW + r + row as f64 * 1.75;
        let off = if row % 2 == 0 { 0.0 } else { 0.95 };
        for x in arange(x0 + r + off, x1 - r + 0.01, 1.9) {
            parts.push(rod(v(x, y0, z), v(x, y1, z), r * rng.uniform(0.9, 1.05), cfg.seg(12)));
        }
    }
    parts.push(bx(x0 + 0.6, x1 - 0.6, y0 + 0.4, y1, SNOW - 0.1, SNOW + 2.0));
    parts.push(snow_cap(
        cfg,
        (x0 + x1) / 2.0,
        (y0 + y1) / 2.0,
        SNOW + 2.0 * r + 2.0 * 1.75 - 0.4,
        (x1 - x0) / 2.0,
        1.6,
        cfg.pick(0.8, 1.0),
    ));
    // chopping block with an axe
    let (bx_, by) = (-18.0, -18.5);
    parts.push(cyl(bx_, by, SNOW - 0.2, 2.2, 4.4, cfg.seg(32)));
    let hr = cfg.r_haft(0.5);
    parts.push(rod(v(bx_ + 0.3, by, SNOW + 4.0), v(bx_ + 4.2, by - 1.2, SNOW + 6.6), hr, cfg.seg(12)));
    parts.push(bx(-0.9, 0.9, -0.3, 0.3, SNOW + 3.0, SNOW + 4.8).rotate(0.0, 0.0, -17.0).translate(bx_, by, 0.0));
    parts.push(snow_cap(cfg, bx_ - 0.6, by + 0.6, SNOW + 4.35, 1.2, 1.0, 0.5));
    union(&parts)
}

fn cabin_drifts(cfg: &Cfg) -> Manifold {
    let h = WZ0 - SNOW - 0.6;
    let d = vec![
        drift(cfg, 0.0, CY + LR, SNOW - 0.2, CX + 5.0, 9.5, h, 0.0),
        drift(cfg, -CX - LR, 0.0, SNOW - 0.2, CY + 6.0, 8.5, h, 90.0),
        drift(cfg, CX + LR, 4.0, SNOW - 0.2, 11.0, 5.5, 8.0, 90.0),
        drift(cfg, 13.5, -CY - LR, SNOW - 0.2, 8.0, 7.5, h, 0.0),
        drift(cfg, -CX - LR, -CY - LR, SNOW - 0.2, 4.0, 3.0, 4.5, 45.0),
    ];
    &diff(&union(&d), &[bx(-IX, IX, -IY, IY, 0.0, 100.0)]) ^ &bx(-G + 0.7, G - 0.7, -G + 0.7, G - 0.7, 0.0, 100.0)
}

/// Snowshoe hung flat on the right wall (inner face at x = xw): an oval frame plate with a
/// turned-up toe, lacing grooves on resin, on a peg.
fn snowshoe(cfg: &Cfg, y: f64, zc: f64, xw: f64, lace: bool) -> Manifold {
    let t = cfg.pick(0.8, 1.2);
    let mut plate = cylinder(t, 1.0, 1.0, cfg.seg(32)).scale(3.6, 1.6, 1.0).rotate(0.0, -90.0, 0.0).translate(xw + 0.1, y, zc);
    // after the rotation the plate spans x in [xw + 0.1 - t, xw + 0.1], y +-1.6, z zc +-3.6 (upright)
    if lace && !cfg.fdm {
        let rim =
            cylinder(1.0, 1.0, 1.0, cfg.seg(32)).scale(3.0, 1.0, 1.0).rotate(0.0, -90.0, 0.0).translate(xw - t + 0.35, y, zc);
        let lace = [zc - 1.6, zc, zc + 1.6]
            .into_iter()
            .map(|z| bx(xw - t - 0.5, xw - t + 0.35, y - 1.2, y + 1.2, z - 0.15, z + 0.15))
            .collect::<Vec<_>>();
        plate =
            diff(&plate, &[&rim - &union(&[lace, vec![bx(xw - t - 1.0, xw, y - 0.15, y + 0.15, zc - 3.0, zc + 3.0)]].concat())]);
    }
    // into the wall
    let peg = cyl_x(y, zc + 3.0, cfg.r_haft(0.4), xw - t - 1.0, IX + 0.3, 12);
    union(&[plate, peg])
}

/// Detail pass (#1224): a lidded chest with a lantern on it and a shelf of pots over it on the back
/// wall, two snowshoes on pegs on the right wall beside the fireplace, a pelt hung on the left wall
/// and a hide rug on the floor. Clear of the door leaf, the bunk and the table.
fn cabin_fittings(cfg: &Cfg, rng: &mut Rng) -> Vec<Manifold> {
    let mut parts = Vec::new();
    // chest against the back wall, between the bunk and the fireplace side
    let (cx0, cx1, cy0, cy1) = (1.0, 6.0, IY - 3.2, IY + 0.1);
    let ch = 3.6;
    parts.push(bx(cx0, cx1, cy0, cy1, FZ - 0.4, FZ + ch));
    parts.push(hull(&[
        bx(cx0, cx1, cy0, cy1, FZ + ch - 0.01, FZ + ch),
        bx(cx0 + 0.5, cx1 - 0.5, cy0, cy1, FZ + ch + 0.8, FZ + ch + 0.81),
    ]));
    let band = cfg.pick(0.7, 1.0);
    parts.extend(
        [cx0 + 1.0, cx1 - 1.0].into_iter().map(|x| bx(x - band / 2.0, x + band / 2.0, cy0 - 0.3, cy1, FZ - 0.4, FZ + ch + 0.2)),
    );
    // lantern on the lid: base, glass, cap and ring
    let (lx, ly, lz) = (cx0 + 2.5, cy0 + 1.6, FZ + ch + 0.75);
    parts.extend([
        cyl(lx, ly, lz - 0.05, 0.9, 0.5, cfg.seg(16)),
        cyl(lx, ly, lz + 0.4, 0.7, 1.6, cfg.seg(12)),
        cone(lx, ly, lz + 1.95, 0.95, 0.3, 0.7, cfg.seg(16)),
        cyl(lx, ly, lz + 2.6, cfg.pick(0.35, 0.5), 0.6, cfg.seg(12)),
    ]);
    // shelf on the back wall over the chest, on two 45-degree brackets, with pots
    let st = cfg.pick(0.9, 1.2);
    let zs = FZ + 12.0;
    parts.push(bx(0.5, 8.0, IY - 2.2, IY + 0.2, zs - st, zs));
    for x in [1.2, 7.3] {
        parts.push(prism(&[[IY + 0.2, zs - st + 0.01], [IY - 1.8, zs - st + 0.01], [IY + 0.2, zs - st - 2.0]], x - 0.5, x + 0.5));
    }
    // solid jars with necks
    parts.extend([v(1.8, 0.8, 1.4), v(4.2, 0.8, 1.4), v(6.6, 0.7, 2.2)].into_iter().map(|V3([x, r, h])| {
        union(&[cyl(x, IY - 1.1, zs - 0.1, r, h, cfg.seg(20)), cyl(x, IY - 1.1, zs + h - 0.15, r * 0.6, 0.6, cfg.seg(16))])
    }));
    // snowshoes on the right wall north of the fireplace, hung as a pair on one peg each
    // a pair, one over the other
    parts.extend([snowshoe(cfg, 6.4, FZ + 11.0, IX, false), snowshoe(cfg, 7.2, FZ + 10.4, IX - cfg.pick(0.8, 1.2) + 0.4, true)]);
    // pelt hung on two pegs on the left wall, south of the window
    let pt = cfg.pick(0.8, 1.2);
    let pelt = hull(&[
        bx(-IX - 0.1, -IX + pt, -8.4, -4.0, FZ + 16.0, FZ + 16.01),
        bx(-IX - 0.1, -IX + pt, -7.6, -4.6, FZ + 9.0, FZ + 9.01),
        bx(-IX - 0.1, -IX + pt, -6.6, -5.8, FZ + 7.6, FZ + 7.61),
    ]);
    parts.push(pelt);
    parts.extend([-7.6, -4.8].into_iter().map(|y| cyl_x(y, FZ + 15.0, cfg.r_haft(0.4), -IX - 0.1, -IX + pt + 1.0, 12)));
    // hide rug in the middle of the floor, sunk below the plank grooves
    parts.push(fur(cfg, -2.4, 4.2, -4.8, 2.6, FZ - 0.4, rng));
    parts
}

fn cabin_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let keep = union(&[bx(-CX - 9.0, CX + 9.0, -CY - 6.0, CY + 10.0, 0.0, 80.0), bx(-21.0, -5.0, -22.0, -10.0, 0.0, 80.0)]);
    let plate = snow_plate(cfg, G, rng, &keep, 3, 2, None);
    let walls = cabin_walls(cfg, rng);
    let mut cuts = vec![bx(-DW, DW, -CY - 3.0, -IY + 0.5, SNOW - 0.1, SNOW + DH)];
    let mut dress = vec![door_dress(cfg)];
    for (side, c, hw) in CABIN_WINDOWS.iter().copied() {
        let (wc, wd) = window(cfg, hw);
        cuts.push(face(&wc, side, c));
        dress.push(face(&wd, side, c));
    }
    let walls = diff(&walls, &cuts);
    let base = union(
        &[
            vec![
                plate,
                walls,
                cabin_drifts(cfg),
                chimney(cfg, rng),
                cabin_interior(cfg, rng),
                woodpile(cfg, rng),
                lip(cfg, -IX, IX, -IY, IY, ZW, 0.0),
            ],
            dress,
        ]
        .concat(),
    );
    clip_plate(&base)
}

fn cabin_roof(cfg: &Cfg) -> Manifold {
    let (ye, xe, e) = (CY + LR + 2.4, CX + LR + 2.4, 1.8);
    let ztop = |y: f64| ZW + e + ye - y.abs();
    let roof = xprism(&section(&[[-ye, ZW], [ye, ZW], [ye, ZW + e], [0.0, ZW + e + ye], [-ye, ZW + e]]), -xe, xe);
    let mut cuts = Vec::new();
    if !cfg.fdm {
        // plank ends on the eave fascias
        for x in arange(-xe + 2.4, xe - 0.5, 2.4) {
            for yf in [-ye, ye] {
                cuts.push(bx(x - 0.17, x + 0.17, yf - 0.3, yf + 0.3, ZW - 0.1, ZW + e + 0.4));
            }
        }
        let tri = xprism(&section(&[[-ye + 0.8, ZW + e], [ye - 0.8, ZW + e], [0.0, ZW + e + ye - 0.8]]), -xe - 1.0, xe + 1.0);
        // gable boards
        for xf in [-xe, xe] {
            for y in arange(-ye + 2.4, ye - 0.5, 2.4) {
                cuts.push(&bx(xf - 0.3, xf + 0.3, y - 0.17, y + 0.17, ZW, ZW + e + ye) ^ &tri);
            }
        }
    }
    let roof = diff(&roof, &cuts);
    let mut parts = vec![roof];
    // purlin and ridge-pole ends standing out of both gables
    let pr = cfg.pick(1.0, 1.1);
    for yo in [-7.0, 0.0, 7.0] {
        let zc = ztop(yo) - 2.2;
        parts.push(cyl_x(yo, zc, pr, -xe - 1.0, xe + 1.0, cfg.seg(20)));
    }
    // snow blanket
    let s = cfg.fdm_min(1.0, 1.2);
    let (sy, sx) = (ye - 1.0, xe - 0.6);
    parts.push(xprism(
        &section(&[[-sy, ztop(sy) - 0.4], [sy, ztop(sy) - 0.4], [sy, ztop(sy) + s], [0.0, ztop(0.0) + s], [-sy, ztop(sy) + s]]),
        -sx,
        sx,
    ));
    let rr = s * 0.8;
    for yo in [-sy, sy] {
        parts.push(rod(v(-sx, yo, ztop(sy) + s - rr), v(sx, yo, ztop(sy) + s - rr), rr, cfg.seg(20)));
    }
    for xo in [-sx, sx] {
        for yo in [-sy, sy] {
            parts.push(rod(v(xo, yo, ztop(sy) + s - rr), v(xo, 0.0, ztop(0.0) + s - rr), rr, cfg.seg(20)));
        }
        parts.push(sphere(rr, cfg.seg(20)).translate(xo, 0.0, ztop(0.0) + s - rr));
    }
    let beta = 45.0;
    for [x, yo, a, b] in [
        [-12.0, -4.0, 3.2, 1.6],
        [-5.0, 5.5, 3.6, 1.5],
        [2.5, -8.5, 3.0, 1.4],
        [9.0, 3.0, 3.4, 1.6],
        [-15.0, 9.5, 2.4, 1.3],
        [5.0, 10.5, 2.8, 1.3],
        [-7.5, -10.5, 2.6, 1.3],
        [13.5, -6.0, 2.2, 1.2],
    ] {
        let zc = ztop(yo) + s - 0.2;
        let tilt = if yo > 0.0 { beta } else { -beta };
        parts.push(sphere(1.0, cfg.seg(32)).scale(a, b, 0.7).rotate(tilt, 0.0, 0.0).translate(x, yo, zc));
    }
    let cavity = xprism(&section(&[[-IY + 1.4, ZW - 1.0], [IY - 1.4, ZW - 1.0], [0.0, ZW + IY - 1.4]]), -IX + 1.4, IX - 1.4);
    let notch = bx(CHX0 - cfg.pick(0.9, 0.4), 40.0, -CHY - 0.4, CHY + 0.4, ZW - 2.0, ZW + 40.0);
    diff(&union(&parts), &[cavity, notch, lip(cfg, -IX, IX, -IY, IY, ZW, lip_gap(cfg))])
}

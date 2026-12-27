//! Japan-Inspired Village (#230): Road Checkpoint (#250, `jp_checkpoint`, 3x1).
//!
//! A guarded road barrier: a roofed timber gate with a barrier pole across the road, a small guard hut
//! with a tiled hip-and-gable roof, a timber fence running off from the gate, a spear rack on the hut
//! wall and a notice board; two loose modular fence segments. Pieces: walls (base, gate, fixed fence,
//! hut walls, spear rack, notice board), roof (hut roof), fence_a, fence_b. Original design; not a copy
//! of a specific building.
use crate::geom::v;
use crate::kits::japan::{pits, sliding_door};
use crate::kits::village::{
    arange, bevel_plate, bx, cone, cyl, cyl_x, diff, hull, minmax, on_face, prism, rod, sign, union, Opening, DRESS, FLOOR, T,
};
use crate::kits::village_hip::{gable_outline, hip_roof};
use crate::kits::village_masonry::lattice_screen;
use crate::kits::village_walls::walls;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// top of the base plate
const ZB: f64 = 1.2;
/// gate post center |x| and post top
const GX: f64 = 7.0;
/// gate post center |x| and post top
const GH: f64 = 34.0;
const HWID: f64 = 20.0;
const HDEP: f64 = 15.0;
const HH: f64 = 35.0;
/// guard hut center
const HX: f64 = 25.5;
/// guard hut center
const HY: f64 = 3.0;
const OE: f64 = 2.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(250);
    // base: packed earth with a gravel road along Y through the gate
    let base = bevel_plate(-37.9, 37.9, -12.5, 12.5, ZB, cfg.pick(0.6, 0.3));
    let pits_ = &pits(cfg, -37.0, 37.0, -12.0, 12.0, ZB, &mut rng, cfg.pick(0.2, 0.0)) - &bx(-5.5, 5.5, -13.0, 13.0, 0.0, 5.0);
    let ruts = [-3.2, 3.2]
        .into_iter()
        .map(|xr| bx(xr - 0.6, xr + 0.6, -12.6, 12.6, ZB - cfg.pick(0.4, 0.2), ZB + 1.0))
        .collect::<Vec<_>>();
    let base = diff(&base, &[vec![pits_], ruts].concat());
    // gate: posts on stone footings, lintel, tie beam, plaque, roof cap, barrier pole
    let mut gate: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        gate.push(bx(s * GX - 1.3, s * GX + 1.3, -1.3, 1.3, ZB - 0.2, GH));
        gate.push(bx(s * GX - 2.0, s * GX + 2.0, -2.0, 2.0, ZB - 0.2, ZB + 1.6));
        gate.push(bx(s * GX - 1.6, s * GX + 1.6, -3.1, -1.1, ZB + 11.6, ZB + 14.4));
    }
    gate.push(bx(-10.0, 10.0, -1.2, 1.2, GH - 2.6, GH));
    gate.push(bx(-GX, GX, -0.9, 0.9, GH - 8.0, GH - 6.4));
    gate.push(bx(-3.0, 3.0, -0.8 - cfg.fdm_min(0.7, 1.0), -0.8, GH - 6.6, GH - 2.4));
    let cap = vec![
        [-1.2, GH - 0.2],
        [1.2, GH - 0.2],
        [4.2, GH + 2.8],
        [4.2, GH + 3.6],
        [0.0, GH + 6.2],
        [-4.2, GH + 3.6],
        [-4.2, GH + 2.8],
    ];
    gate.push(prism(&cap, -10.0, 10.0));
    gate.push(cyl_x(-1.9, ZB + 13.0, cfg.r_haft(0.9).max(0.9), -GX + 1.0, GX - 1.0, cfg.seg(48)));
    gate.push(bx(GX - 1.2, GX + 1.2, -3.2, -1.0, ZB + 6.0, ZB + 9.0));
    // fences off the gate
    let fences = vec![fence(cfg, -36.5, -9.0, 0.0, ZB), fence(cfg, 9.0, 15.5, 0.0, ZB)];
    // guard hut
    let win = Opening { kind: "window", u: 0.0, z0: 17.0, w: 7.0, h: 7.0, shutters: false, ..Opening::default() };
    let faces = vec![
        ("front", vec![Opening { kind: "door", u: -2.0, z0: FLOOR, w: 10.0, h: 30.0, ..Opening::default() }]),
        ("back", vec![win.clone()]),
        ("right", vec![win]),
    ];
    let mut hut = walls(cfg, HWID, HDEP, HH, &faces, "timber", &mut rng, 3.0, 0.0, T, FLOOR);
    for &(face, ref ops) in &faces {
        for o in ops {
            if o.kind != "window" {
                continue;
            }
            hut = &hut - &on_face(&bx(o.u - o.w / 2.0, o.u + o.w / 2.0, -0.1, T + 0.1, o.z0, o.z0 + o.h), face, HWID, HDEP);
            hut = &hut + &on_face(&lattice_screen(cfg, o.u, o.z0, o.w, o.h, T), face, HWID, HDEP);
        }
    }
    let x0 = -2.0 + 5.0 + 1.7;
    let door = &sliding_door(cfg, x0, x0 + 10.0, FLOOR + 0.2, FLOOR + 30.0) ^ &bx(-10.0, 10.0, -5.0, 1.0, 0.0, 40.0);
    let hut = &hut + &on_face(&door, "front", HWID, HDEP);
    let (ix0, ix1, iy0, iy1) = (-HWID / 2.0 + T, HWID / 2.0 - T, -HDEP / 2.0 + T, HDEP / 2.0 - T);
    let g = cfg.pick(0.4, 0.6);
    let floor = bx(ix0 - 0.1, ix1 + 0.1, iy0 - 0.1, iy1 + 0.1, FLOOR - 0.2, FLOOR + 0.6);
    let grooves = arange(iy0 + 1.3, iy1, 2.6)
        .into_iter()
        .map(|y| bx(ix0 - 1.0, ix1 + 1.0, y - g / 2.0, y + g / 2.0, FLOOR + 0.3, FLOOR + 1.0))
        .collect::<Vec<_>>();
    let floor = diff(&floor, &grooves);
    let bench = bx(ix0 - 0.1, ix0 + 4.0, iy0 + 1.0, iy1 - 1.0, FLOOR + 0.4, FLOOR + 5.5);
    let brazier =
        diff(&cone(4.0, 3.0, FLOOR + 0.4, 1.8, 2.2, 3.4, cfg.seg(48)), &[cyl(4.0, 3.0, FLOOR + 2.8, 1.4, 2.0, cfg.seg(48))]);
    let rr = cfg.r_haft(0.45).max(cfg.pick(0.0, 0.55));
    let mut rack = vec![bx(-6.0, 6.0, -1.4, 0.05, 20.0, 21.6), bx(-6.0, 6.0, -1.4, 0.05, 3.0, 4.2)];
    for u_ in [-4.5, -1.5, 1.5, 4.5] {
        rack.push(rod(v(u_, -1.0, 3.2), v(u_ + 0.6, -1.0, 27.0), rr, 8));
        rack.push(cone(0.0, 0.0, 0.0, cfg.pick(0.75, 1.0), cfg.pick(0.0, 0.4), 3.0, 8).translate(u_ + 0.6, -1.0, 26.6));
    }
    let rack = on_face(&union(&rack), "left", HWID, HDEP);
    let hut = union(&[hut, floor, bench, brazier, rack]).translate(HX, HY, 0.0);
    // notice board with three notices under a small roof
    let mut board =
        [-22.0, -14.0].into_iter().map(|xp| bx(xp - 0.7, xp + 0.7, -7.7, -6.3, ZB - 0.2, ZB + 24.0)).collect::<Vec<_>>();
    board.push(bx(-23.0, -13.0, -7.6, -6.4, ZB + 12.0, ZB + 21.0));
    for [sx, sw, sz, sh] in [[-22.0, 3.0, ZB + 16.0, 4.0], [-18.5, 2.6, ZB + 14.0, 3.4], [-15.2, 1.8, ZB + 16.4, 3.6]] {
        board.push(bx(sx, sx + sw, -7.6 - cfg.fdm_min(0.3, 0.6), -7.5, sz, sz + sh));
    }
    board.push(prism(
        &[[-8.4, ZB + 21.0], [-6.0, ZB + 21.0], [-6.0, ZB + 24.4], [-9.6, ZB + cfg.pick(23.0, 23.5)], [-9.6, ZB + 22.2]],
        -23.6,
        -12.4,
    ));
    // detail pass: paper lanterns on the gate posts, a road marker, a stool and hat, fire buckets
    let extras = vec![
        paper_lantern(cfg, -GX, GH - 9.4),
        paper_lantern(cfg, GX, GH - 9.4),
        road_marker(cfg, 11.8, -8.6, &mut rng),
        stool_hat(cfg, 19.6, -8.4),
        fire_buckets(cfg, 31.0, -5.7),
    ];
    let walls_piece = union(&[vec![base], gate, fences, vec![hut], board, extras].concat());
    // roof: tiled hip-and-gable; board grooves in the gable triangles
    let (roof, info) = hip_roof(cfg, HWID, HDEP, HH, "tile", Some(6.0), OE, 0.5, 1.5, 1.6, 1.2, None, T, 3.0, Some(1.6), DRESS);
    let (xg, b) = (info.gable_x, info.b);
    let outline = gable_outline(&info, 32);
    let zg = outline[0][1];
    let tri = outline.iter().copied().map(|[y, z]| [sign(y) * (y.abs() - 1.0).max(0.0), z - 1.0]).collect::<Vec<_>>();
    let gw = cfg.pick(0.34, 0.6);
    let mut cuts: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let xo = s * xg;
        let gp = prism(&tri, xo - 1.0, xo + 1.0);
        for y in arange(-b + 2.4, b - 1.0, 2.4) {
            let [gx0, gx1] = minmax(xo, xo - s * 0.3);
            cuts.push(&bx(gx0 - 0.01, gx1 + 0.01, y - gw / 2.0, y + gw / 2.0, zg - 1.0, zg + 40.0) ^ &gp);
        }
    }
    let roof = diff(&roof, &cuts).translate(HX, HY, 0.0);
    Ok(Built {
        pieces: vec![
            ("walls", walls_piece),
            ("roof", roof),
            ("fence_a", fence_piece(cfg, -36.5, -14.0, 8.5)),
            ("fence_b", fence_piece(cfg, -36.5, -25.0, -10.0)),
        ],
        info: Vec::new(),
    })
}

/// Timber fence run along X standing on z0: post-and-rail segments of 9 mm with upright boards
/// (a solid plank panel in FDM) and a diagonal brace.
fn fence(cfg: &Cfg, x0: f64, x1: f64, y: f64, z0: f64) -> Manifold {
    let mut n = (((x1 - x0) / 9.0).floor() as i64).max(1);
    if (x1 - x0 - 9.0 * n as f64) >= 4.0 {
        n += 1;
    }
    let edges = [(0..n).map(|i| x0 + 9.0 * i as f64).collect::<Vec<_>>(), vec![x1]].concat();
    let rb = cfg.fdm_min(0.6, 1.0).max(0.6);
    let [pw, cw, ch] = cfg.choose([0.8, 1.0, 0.6], [1.0, 1.2, 1.6]);
    let rd = cfg.pick(0.5, 1.0);
    let mut parts: Vec<Manifold> = Vec::new();
    for (xa, xb) in edges.windows(2).map(|w| (w[0], w[1])) {
        for xp in [xa, xb] {
            parts.push(bx(xp - pw, xp + pw, y - pw, y + pw, z0 - 0.2, z0 + 16.0));
            parts.push(bx(xp - cw, xp + cw, y - cw, y + cw, z0 + 16.0, z0 + 16.0 + ch));
        }
        for z in [z0 + 5.0, z0 + 12.5] {
            parts.push(bx(xa, xb, y - rd, y + rd, z, z + cfg.fdm_min(1.2, 1.4)));
        }
        if cfg.fdm {
            parts.push(bx(xa, xb, y - 0.8, y + 0.8, z0 + 2.0, z0 + 14.5));
        } else {
            for x in arange(xa + 1.2, xb, 2.4) {
                if (x - xa).abs() < 1.2 || (x - xb).abs() < 1.2 {
                    continue;
                }
                parts.push(bx(x - 0.8, x + 0.8, y - 0.4, y + 0.4, z0 + 2.0, z0 + 14.5));
            }
        }
        parts.push(rod(v(xa + 1.0, y - 0.6, z0 + 5.6), v(xb - 1.0, y - 0.6, z0 + 12.9), rb, 8));
    }
    union(&parts)
}

/// Paper lantern hung from an L bracket on the front face of a gate post at x = px: barrel body with
/// rib rings (resin), dark caps top and bottom (the bottom a 45-degree cone) and a cord.
fn paper_lantern(cfg: &Cfg, px: f64, z_arm: f64) -> Manifold {
    let rr = cfg.r_haft(0.45);
    let ya = -1.3;
    let yl = -4.0;
    let mut parts = vec![
        bx(px - 0.6, px + 0.6, ya - 0.6, ya + 0.4, z_arm - 2.2, z_arm + 0.6),
        rod(v(px, ya, z_arm), v(px, yl, z_arm), cfg.r_haft(0.5), 8),
        rod(v(px, ya, z_arm - 2.0), v(px, yl + 1.2, z_arm), rr, 8),
    ];
    let zt = z_arm - 1.2;
    parts.push(rod(v(px, yl, z_arm), v(px, yl, zt), rr, 8));
    let zb = zt - 4.6;
    let mut body = cyl(px, yl, zb + 0.5, 1.7, 3.6, 24);
    // shallow rib grooves
    if !cfg.fdm {
        body = diff(
            &body,
            &[zb + 1.4, zb + 2.3, zb + 3.2]
                .into_iter()
                .map(|z| &cyl(px, yl, z - 0.15, 2.0, 0.3, 24) - &cyl(px, yl, z - 1.0, 1.5, 3.0, 24))
                .collect::<Vec<_>>(),
        );
    }
    let caps = vec![cyl(px, yl, zt - 0.6, 1.1, 0.6, 24), cone(px, yl, zb - 0.6, 0.3, 1.25, 1.15, 24)];
    union(&[parts, vec![body], caps].concat())
}

/// Square stone road-marker pillar on a footing with a pyramid top and raised abstract marks (not real
/// characters) down its road face.
fn road_marker(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let mut parts = vec![
        bx(x - 1.9, x + 1.9, y - 1.9, y + 1.9, ZB - 0.2, ZB + 1.0),
        bx(x - 1.3, x + 1.3, y - 1.3, y + 1.3, ZB + 0.9, ZB + 12.0),
    ];
    parts.push(hull(&[
        bx(x - 1.3, x + 1.3, y - 1.3, y + 1.3, ZB + 11.99, ZB + 12.0),
        bx(x - 0.2, x + 0.2, y - 0.2, y + 0.2, ZB + 13.4, ZB + 13.41),
    ]));
    let mk = cfg.pick(0.35, 0.6);
    for k in 0..5 {
        let z = ZB + 10.2 - k as f64 * 1.6;
        let l = rng.uniform(0.7, 1.6);
        let xo = rng.uniform(-0.8, 0.8 - l * 0.5);
        if cfg.fdm {
            break;
        }
        parts.push(bx(x + xo, x + xo + l, y + 1.25, y + 1.55, z - mk / 2.0, z + mk / 2.0));
    }
    union(&parts)
}

/// Guard's stool by the hut door with a conical straw hat resting on it.
fn stool_hat(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let rl = cfg.r_haft(0.5);
    let zt = ZB + 4.6;
    let mut parts = vec![cyl(x, y, zt - 0.8, 1.7, 0.8, 24)];
    for a in [45.0_f64, 135.0, 225.0, 315.0] {
        let ar = a.to_radians();
        parts.push(rod(
            v(x + 0.9 * ar.cos(), y + 0.9 * ar.sin(), zt - 0.7),
            v(x + 1.4 * ar.cos(), y + 1.4 * ar.sin(), ZB - 0.2),
            rl,
            8,
        ));
    }
    let bt = cfg.pick(0.6, 1.0);
    // brim
    parts.push(cyl(x + 0.3, y, zt - 0.05, 2.6, bt, 32));
    parts.push(cone(x + 0.3, y, zt - 0.05 + bt - 0.01, 2.0, 0.25, 1.3, 32));
    parts.push(cyl(x + 0.3, y, zt - 0.05 + bt + 1.2, 0.35, 0.3, 12));
    union(&parts)
}

/// Fire buckets stacked in a pyramid (three, two, one) on a low stand against the hut.
fn fire_buckets(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let (r, h) = (1.15, 1.9);
    let w = cfg.pick(0.6, 1.0);
    let mut parts = vec![bx(x - 3.8, x + 3.8, y - 1.5, y + 1.5, ZB - 0.2, ZB + 1.0)];
    for (row, n) in [3, 2, 1].into_iter().enumerate() {
        for k in 0..n {
            let bx_ = x + (k as f64 - (n as f64 - 1.0) / 2.0) * 2.4;
            let z = ZB + 1.0 - 0.05 + row as f64 * (h - 0.1);
            let b = &cone(bx_, y, z, r * 0.88, r, h, 24) - &cone(bx_, y, z + 0.6, r * 0.88 - w + 0.07, r - w, h, 24);
            let hoop = &cyl(bx_, y, z + h * 0.7, r + 0.1, cfg.pick(0.35, 0.6), 24) - &cyl(bx_, y, z, r - w, 3.0, 24);
            parts.extend([b, hoop]);
        }
    }
    union(&parts)
}

/// Loose modular fence segment on a flat strip; the peg at the right end plugs into the socket at
/// the left end of the next one.
fn fence_piece(cfg: &Cfg, x0: f64, x1: f64, y: f64) -> Manifold {
    let [sw, sh] = cfg.choose([1.6, 1.0], [2.0, 1.4]);
    let strip =
        diff(&bx(x0, x1, y - sw, y + sw, ZB, ZB + sh), &[bx(x0 - 0.1, x0 + 1.5, y - 0.9, y + 0.9, ZB - 0.1, ZB + sh + 0.1)]);
    let peg = bx(x1 - 0.2, x1 + 1.2, y - 0.6, y + 0.6, ZB, ZB + sh);
    let mut out = union(&[strip, peg, fence(cfg, x0 + 2.0, x1 - 0.9, y, ZB + sh)]);
    for l in [2.0, 1.4, 1.0, 0.7] {
        if out.num_tri() >= 2400 {
            break;
        }
        out = out.refine_to_length(l);
    }
    out
}

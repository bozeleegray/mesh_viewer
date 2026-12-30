//! Japan-Inspired Village (#230): Road Checkpoint (#250, `jp_checkpoint`, 3x1).
//!
//! A guarded road barrier: a roofed timber gate with a barrier pole across the road, a small guard hut
//! with a tiled hip-and-gable roof, a timber fence running off from the gate, a spear rack on the hut
//! wall and a notice board; two loose modular fence segments. Pieces: walls (base, gate, fixed fence,
//! hut walls, spear rack, notice board), roof (hut roof), fence_a, fence_b. Original design; not a copy
//! of a specific building.
//!
//! Detail pass (#2697): three raccoon dogs stand on each other's shoulders under one traveler's cloak and show the guard a
//! leaf as their pass. He bends down to read it and scratches his head; behind his back the smallest one creeps under the
//! barrier with the luggage.
use crate::geom::{rot, v};
use crate::kits::japan::{pits, sliding_door};
use crate::kits::place::{two_bone, Local};
use crate::kits::village::{
    arange, bevel_plate, bx, cone, cyl, cyl_x, diff, hull, minmax, on_face, prism, rod, sign, solid, union, Opening, DRESS, FLOOR,
    T,
};
use crate::kits::village_hip::{gable_outline, hip_roof};
use crate::kits::village_masonry::lattice_screen;
use crate::kits::village_walls::walls;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Field, Op, Sphere};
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
    let travelers = [tower(cfg), guard(cfg), creeper(cfg)].iter().map(|ops| sculpted(cfg, ops)).collect::<Vec<_>>();
    let walls_piece = union(&[vec![base], gate, fences, vec![hut], board, extras, travelers].concat());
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

// ---------------------------------------------------------------- three raccoon dogs and one pass
fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// Head of a raccoon dog, face toward -y: broad cheeks, a short snout, the eye mask as a groove (resin).
fn dog_head(cfg: &Cfg, h: &Local) -> Vec<Op> {
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [2.0, 1.8, 1.7]), 0.15),
        add(h.ell([0.0, -1.8, -0.5], [0.9, 1.2, 0.7]), 0.15),
        add(h.sphere([0.0, -2.9, -0.25], 0.45), 0.05),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([1.4 * s, 0.0, -0.5], [1.0, 0.85, 1.0]), 0.12));
        o.push(add(h.ell([1.3 * s, 0.1, 1.6], [0.65, 0.5, 0.9]), 0.1));
        o.push(add(h.sphere([0.75 * s, -1.5, 0.35], cfg.pick(0.45, 0.6)), 0.04));
        if !cfg.fdm {
            o.push(sub(h.sphere([0.77 * s, -1.96, 0.35], 0.17), 0.02));
            o.push(sub(h.vine(&[[0.4 * s, -1.72, -0.2], [0.95 * s, -1.6, -0.25], [1.5 * s, -1.2, -0.1]], &[0.14; 3]), 0.03));
        }
    }
    o
}

/// The traveler, facing the guard (+X), 26 mm to the tip of the hat: the lowest dog walks and looks out of the cloak at the
/// height of its knees, the second holds the cloak shut below its chin, the third wears the hat, its ears through the
/// straw, and holds up the leaf. The left sleeve is empty. Two tails have slipped out behind.
fn tower(cfg: &Cfg) -> Vec<Op> {
    // -x toward the front of the plate
    let k = Local::new(v(-5.2, -8.3, ZB), rot(0.0, 0.0, 90.0), 1.0);
    let finger = cfg.r_feature(0.34);
    let mut o = vec![
        // cloak, bulging over the two below
        add(k.disc([0.0, 0.0, 2.9], [0.0, 0.0, 17.5], 3.5, 2.6, 0.3), 0.0),
        add(k.ell([0.0, 0.2, 6.6], [3.6, 3.9, 3.6]), 0.6),
        add(k.ell([0.0, 0.1, 13.2], [3.3, 3.5, 3.0]), 0.6),
        add(k.ell([0.0, 0.0, 17.4], [3.0, 2.6, 1.9]), 0.5),
    ];
    if !cfg.fdm {
        // folds above the hem
        for a in [-35.0_f64, -5.0, 25.0, 55.0, 125.0, 155.0, 185.0, 215.0] {
            let (y, x) = a.to_radians().sin_cos();
            o.push(sub(k.cone([3.7 * x, 3.7 * y, 2.6], [3.85 * x, 3.95 * y, 7.5], 0.32, 0.12), 0.15));
        }
    }
    // the front edges of the cloak, and the two gaps with a face in each
    let seam = cfg.pick(0.25, 0.4);
    o.push(sub(k.cone([0.0, -3.7, 2.6], [0.0, -4.0, 5.5], seam, seam), 0.05));
    o.push(sub(k.cone([0.0, -3.8, 8.5], [0.0, -3.5, 11.8], seam, seam), 0.05));
    o.push(sub(k.ell([0.0, -4.4, 7.1], [2.3, 1.9, 2.4]), 0.15));
    o.push(sub(k.ell([0.0, -4.0, 13.3], [2.1, 1.8, 2.1]), 0.15));
    o.extend(dog_head(cfg, &Local::new(k.p(0.0, -2.9, 7.0), k.r, 0.85)));
    o.extend(dog_head(cfg, &Local::new(k.p(0.0, -2.7, 13.3), k.r, 0.8)));

    for s in [-1.0, 1.0] {
        // paws of the second dog on the edges of the cloak
        o.push(add(k.ell([0.75 * s, -3.6, 10.9], [0.75, 0.7, 0.6]), 0.1));
        for x in cfg.choose(vec![0.35, 0.8, 1.2], vec![0.75]) {
            o.push(add(k.cone([x * s, -4.0, 11.0], [x * s, -4.1, 10.5], finger, finger), 0.04));
        }
        // hind legs of the lowest one
        o.push(add(k.cone([1.6 * s, 0.0, 3.8], [1.7 * s, -0.3, 0.9], 1.15, 0.9), 0.2));
        o.push(add(k.ell([1.7 * s, -1.0, 0.45], [0.95, 1.7, 0.65]), 0.15));
        for x in [-0.55, 0.0, 0.55] {
            o.push(add(k.cone([1.7 * s + x, -2.1, 0.35], [1.7 * s + 1.1 * x, -2.7, 0.3], 0.4, finger), 0.05));
        }
    }
    // tails
    o.push(add(
        k.vine(&[[0.0, 3.0, 4.8], [-0.9, 4.5, 3.4], [-1.8, 5.2, 3.6], [-2.3, 5.0, 5.4]], &[0.9, 1.3, 1.3, cfg.r_feature(0.4)]),
        0.15,
    ));
    o.push(add(
        k.vine(&[[0.3, 2.9, 12.6], [1.0, 4.5, 11.9], [1.5, 5.3, 12.9], [1.4, 5.2, 14.7]], &[0.8, 1.15, 1.1, cfg.r_feature(0.4)]),
        0.15,
    ));

    // empty left sleeve; right sleeve with the paw that holds the leaf
    o.push(add(k.vine(&[[2.3, 0.0, 17.4], [3.2, -0.4, 15.0], [3.3, -0.5, 12.8]], &[1.1, 0.95, 1.05]), 0.15));
    o.push(add(k.cone([-2.1, -0.6, 17.4], [-2.4, -2.8, 16.1], 1.2, 1.15), 0.25));
    o.push(add(k.cone([-2.4, -2.8, 16.1], [-1.8, -4.4, 16.9], 1.15, 1.25), 0.15));
    o.push(add(k.ell([-1.5, -5.4, 17.3], [0.8, 0.95, 0.75]), 0.12));
    let leaf = Local::new(k.p(-1.3, -6.4, 19.7), k.r * rot(0.0, 0.0, 25.0), 1.0);
    o.push(add(leaf.ell([0.0, 0.0, 0.0], [1.7, cfg.pick(0.42, 0.6), 2.1]), 0.05));
    o.push(add(leaf.cone([0.0, 0.0, 1.5], [0.0, 0.0, 2.7], 0.45, finger), 0.15));
    // stalk and midrib
    o.push(add(Cone(k.p(-1.5, -5.6, 17.4), leaf.p(0.0, 0.0, -1.3), 0.42, 0.42), 0.08));
    if !cfg.fdm {
        for s in [-1.0, 1.0] {
            for z in [-0.9, 0.0, 0.9] {
                let y = 0.42 * s;
                o.push(sub(leaf.vine(&[[-1.1, 0.75 * y, z + 0.6], [0.0, 1.05 * y, z], [1.1, 0.75 * y, z + 0.6]], &[0.1; 3]), 0.02));
            }
        }
    }

    // scarf, head, hat; the ears come through the straw
    o.push(add(k.ell([0.0, -0.2, 19.2], [2.2, 2.1, 0.95]), 0.15));
    let (hat, rim) = (3.0, cfg.pick(0.5, 0.8));
    let y = -0.7;
    o.extend(dog_head(cfg, &Local::new(k.p(0.0, y, 21.1), k.r, 1.0)));
    o.push(add(k.disc([0.0, y, 22.1], [0.0, y, 22.1 + rim], hat, hat, 0.1), 0.05));
    o.push(add(k.disc([0.0, y, 22.0 + rim], [0.0, y, 24.4 + rim], hat - 0.15, 0.4, 0.1), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([1.45 * s, y + 0.1, 23.9], [0.7, 0.5, 1.2]), 0.08));
    }
    o
}

/// The guard, facing the traveler (-X), 24 mm tall: he bends toward the leaf, the right hand on his hip, and scratches the
/// back of his head with the left. His hat lies on the stool.
fn guard(cfg: &Cfg) -> Vec<Op> {
    // +x (his left) toward the front of the plate
    let k = Local::new(v(7.4, -8.8, ZB), rot(0.0, 0.0, -90.0), 1.0);
    let finger = cfg.r_feature(0.34);
    let mut o = vec![
        add(k.ell([0.0, 0.2, 12.3], [2.4, 1.8, 1.8]), 0.0),
        add(k.cone([0.0, 0.1, 12.8], [0.0, -1.0, 17.0], 1.85, 2.0), 0.4),
        add(k.ell([0.0, -1.0, 17.0], [2.6, 1.8, 2.2]), 0.4),
        // sash
        add(k.disc([0.0, 0.05, 12.9], [0.0, -0.3, 14.2], 2.25, 2.2, 0.15), 0.06),
        add(k.cone([0.0, -1.3, 18.4], [0.0, -2.1, 20.6], 1.0, 0.9), 0.3),
    ];
    for s in [-1.0, 1.0] {
        // wide trousers tied below the knee, foot on a sandal
        o.push(add(k.cone([1.2 * s, 0.3, 11.8], [1.6 * s, 0.0, 6.6], 1.7, 1.6), 0.3));
        o.push(add(k.cone([1.6 * s, 0.0, 6.6], [1.7 * s, 0.2, 4.6], 1.55, 1.15), 0.2));
        o.push(add(k.cone([1.7 * s, 0.2, 5.0], [1.7 * s, 0.2, 1.0], 1.0, 0.8), 0.1));
        o.push(add(k.ell([1.7 * s, -0.8, 0.5], [0.9, 1.8, 0.7]), 0.15));
        if !cfg.fdm {
            for x in [0.9, 1.7, 2.5] {
                o.push(sub(k.cone([x * s, -1.45, 10.6], [x * s, -1.6, 6.8], 0.16, 0.16), 0.06));
            }
            // edges of the jacket, crossed on the chest
            o.push(sub(k.cone([1.0 * s, -2.7, 18.2], [-0.4 * s, -2.55, 14.6], 0.14, 0.14), 0.05));
        }
    }
    // two swords through the sash, on his left
    for (x, z, back) in [(2.2, 14.0, 3.0), (2.0, 12.7, 1.6)] {
        o.push(add(k.cone([x, -1.6, z], [x + 0.3, back, z - 1.8], 0.55, cfg.r_haft(0.48)), 0.06));
        o.push(add(k.cone([x, -1.6, z], [x - 0.15, -3.4, z + 0.8], cfg.r_haft(0.48), cfg.r_haft(0.45)), 0.03));
        let guard_ = k.disc([x, -1.5, z - 0.05], [x - 0.04, -1.5 - cfg.pick(0.45, 0.8), z + 0.15], 0.85, 0.85, 0.08);
        o.push(add(guard_, 0.03));
    }

    // left arm, the hand at the back of his head
    let (shoulder, wrist) = (k.p(2.1, -1.0, 18.1), k.p(1.8, -0.9, 22.3));
    let (elbow, _) = two_bone(shoulder, wrist, 4.0, 3.9, v(1.0, 0.0, 0.2));
    o.push(add(Cone(shoulder, elbow, 1.15, 1.1), 0.25));
    o.push(add(Cone(elbow, elbow.lerp(wrist, 0.5), 1.05, 1.15), 0.15));
    o.push(add(Cone(elbow, wrist, 0.65, 0.6), 0.1));
    o.push(add(Sphere(k.p(1.5, -1.3, 22.7), 0.8), 0.12));
    for z in cfg.choose(vec![-0.45, 0.0, 0.45], vec![0.0]) {
        o.push(add(k.cone([1.4, -1.5, 23.0 + z], [0.7, -1.7, 23.5 + z], finger, finger), 0.05));
    }
    // right arm, the fist on his hip; this shoulder hangs lower, clear of the lantern
    let (shoulder, wrist) = (k.p(-1.95, -1.0, 17.2), k.p(-2.3, -0.3, 13.7));
    let (elbow, _) = two_bone(shoulder, wrist, 3.7, 3.5, v(1.0, 0.2, 0.0));
    o.push(add(Cone(shoulder, elbow, 1.15, 1.05), 0.25));
    o.push(add(Cone(elbow, elbow.lerp(wrist, 0.5), 1.0, 1.1), 0.15));
    o.push(add(Cone(elbow, wrist, 0.65, 0.6), 0.1));
    o.push(add(Sphere(k.p(-2.3, -0.7, 13.5), 0.8), 0.12));

    // head: shaved pate, topknot, one brow up, the mouth drawn to one side
    let h = Local::new(k.p(0.0, -2.6, 21.9), k.r * rot(10.0, 0.0, 0.0), 1.0);
    o.extend([
        add(h.ell([0.0, 0.0, 0.0], [1.65, 1.8, 1.95]), 0.15),
        add(h.ell([0.0, -0.5, -1.1], [1.15, 1.2, 1.0]), 0.25),
        add(h.cone([0.0, -1.7, 0.3], [0.0, -2.05, -0.25], 0.32, 0.42), 0.08),
        add(h.ell([0.0, 0.6, -0.1], [1.9, 1.6, 1.75]), 0.05),
        add(h.vine(&[[0.0, 1.5, 1.0], [0.0, 1.1, 2.2], [0.0, -0.5, 2.15]], &[0.6, 0.55, 0.5]), 0.08),
    ]);
    if !cfg.fdm {
        o.push(sub(h.cone([-0.1, -1.68, -1.15], [0.65, -1.5, -0.95], 0.16, 0.14), 0.03));
    }
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([1.65 * s, -0.15, -0.2], [0.4, 0.45, 0.65]), 0.06));
        o.push(add(h.sphere([0.68 * s, -1.4, 0.3], cfg.pick(0.45, 0.52)), 0.04));
        if !cfg.fdm {
            o.push(sub(h.sphere([0.7 * s, -1.88, 0.3], 0.17), 0.02));
        }
        let up = if s > 0.0 { 0.35 } else { 0.0 };
        o.push(add(h.cone([0.35 * s, -1.6, 1.0 + up], [1.15 * s, -1.25, 0.9 + up], finger, finger), 0.05));
    }
    o
}

/// The smallest raccoon dog on tiptoe under the barrier, facing +Y, the luggage in a cloth on its back. It looks round to
/// the left, toward its friends.
fn creeper(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(0.3, 0.5, ZB), rot(0.0, 0.0, 180.0), 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.8, 3.1], [1.75, 2.0, 1.6]), 0.0),
        add(k.ell([0.0, -1.2, 3.2], [1.5, 1.9, 1.45]), 0.5),
        add(k.cone([0.0, -2.0, 3.6], [0.1, -3.4, 4.6], 1.1, 0.95), 0.3),
        add(
            k.vine(&[[0.0, 2.2, 3.5], [0.2, 3.8, 3.3], [0.4, 4.9, 4.3], [0.3, 5.0, 6.0]], &[0.8, 1.2, 1.15, cfg.r_feature(0.4)]),
            0.15,
        ),
    ];
    // legs: hip, paw
    for (hip, paw) in [
        ([-1.0, -1.8, 2.8], [-1.0, -3.4, 0.4]),
        ([1.0, -1.6, 2.8], [1.1, -1.5, 0.4]),
        ([-1.1, 1.2, 2.7], [-1.2, 0.5, 0.4]),
        ([1.1, 1.3, 2.7], [1.2, 2.5, 0.4]),
    ] {
        o.push(add(k.cone(hip, paw, 0.95, 0.6), 0.2));
        o.push(add(k.ell([paw[0], paw[1] - 0.4, paw[2]], [0.65, 0.95, 0.55]), 0.1));
    }
    // luggage: a round bundle, its knot with two ends, the cloth tied round the chest
    o.push(add(k.ell([0.0, 0.4, 5.3], [1.6, 1.5, 1.3]), 0.08));
    o.push(add(k.sphere([0.0, 0.4, 6.6], 0.5), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.0, 0.4, 6.6], [1.0 * s, 0.3, 7.3], 0.42, cfg.r_feature(0.36)), 0.08));
        o.push(add(k.vine(&[[1.0 * s, -0.4, 5.1], [1.35 * s, -1.6, 4.0], [0.8 * s, -2.4, 2.6]], &[cfg.r_feature(0.4); 3]), 0.06));
    }
    o.extend(dog_head(cfg, &Local::new(k.p(0.1, -3.7, 5.3), k.r * rot(0.0, 0.0, 105.0), 0.8)));
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// Each figure is one body that reaches into the ground and stays on the plate, and none of them touches another, the
    /// gate, the lanterns, the notice board or the road marker.
    #[test]
    fn the_travelers_have_room() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let figures = [("tower", tower(cfg)), ("guard", guard(cfg)), ("creeper", creeper(cfg))]
                .map(|(name, ops)| (name, sculpted(cfg, &ops)));
            let around = [
                ("left lantern", paper_lantern(cfg, -GX, GH - 9.4)),
                ("right lantern", paper_lantern(cfg, GX, GH - 9.4)),
                ("road marker", road_marker(cfg, 11.8, -8.6, &mut Rng::new(1))),
                ("barrier", bx(-9.0, 9.0, -3.2, 2.0, ZB + 11.6, ZB + 14.4)),
                ("left post", bx(-GX - 2.0, -GX + 2.0, -3.2, 2.0, ZB, GH)),
                ("right post", bx(GX - 2.0, GX + 2.0, -3.2, 2.0, ZB, GH)),
                ("notice board", bx(-23.6, -12.4, -9.6, -6.0, ZB, ZB + 24.4)),
            ];
            for (i, (name, m)) in figures.iter().enumerate() {
                m.status().unwrap();
                assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "{name}, fdm {fdm}");
                let b = bounds(m);
                assert!(b[2] < ZB - 0.05 && b[2] > 0.1, "{name} {b:?}, fdm {fdm}");
                assert!(b[1] > -12.5 && b[4] < 12.5, "{name} {b:?}, fdm {fdm}");
                for (other, n) in figures[i + 1..].iter().chain(&around) {
                    assert!((m ^ n).is_empty(), "{name} and {other}, fdm {fdm}");
                }
            }
        }
    }
}

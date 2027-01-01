//! Japan-Inspired Village (#230): Shop with Curtains (#245, `jp_shop`, 2x2).
//!
//! A small two-story street shop. Ground story: timber frame with white plaster panels on a stone
//! footing; the street front is a wide open shopfront whose doorway carries a split fabric curtain
//! hanging from a rod, beside a two-tier plank display shelf set out in front with bowls, jars and bolts
//! of cloth; a hanging sign board and a small tiled pent roof run along the front above the shopfront.
//! Inside: an earth-floor entry, a raised plank sales floor with a low counter and shelves of goods
//! along the back wall. Upper story (removable): a low plastered story with a wide wooden lattice
//! window on the street and small lattice windows at the sides, floorboards and a locating lip into
//! the ground story. Roof (removable): round-tile hip-and-gable (curved roof kit, village_hip::hip_roof,
//! #136). Three pieces: walls (with base and interior), upper, roof. Original design; not a copy of
//! a specific building.
use crate::geom::{linspace, v};
use crate::kits::japan::{curtain, pent, pits};
use crate::kits::village::{
    arange, bx, cone, cyl, cyl_x, cylinder, diff, face_ops, minmax, on_face, prism, rod, sign, sphere, union, CLEAR, DRESS,
    FLOOR, T,
};
use crate::kits::village_hip::{gable_outline, hip_roof};
use crate::kits::village_masonry::{lattice_screen, plaster_timber_texture};
use crate::kits::village_walls::{floorboards, lip_frame, shell};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// ground-story wall top (above its own floor base); 38 before #552
const H1: f64 = 34.0;
/// story footprint
const W: f64 = 36.0;
/// story footprint
const D: f64 = 26.0;
/// shopfront opening: center (face-local u), width
const SFU: f64 = -4.0;
/// shopfront opening: center (face-local u), width
const SFW: f64 = 24.0;
/// shopfront opening height above the floor (30.5 before #552)
const SF_H: f64 = 28.0;
/// doorway (curtained) within the shopfront: center, width
const DU: f64 = -10.0;
/// doorway (curtained) within the shopfront: center, width
const DWD: f64 = 10.0;
/// raised sales floor
const Z_RAISED: f64 = 5.0;
/// house center on the plate (street to the front, -Y)
const CX: f64 = 0.0;
/// house center on the plate (street to the front, -Y)
const CY: f64 = 5.0;
/// upper-story wall height (above its floor underside); 17 before #552
const H2: f64 = 15.0;
const OE: f64 = 3.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(245);
    let za_ = za(cfg);
    // top of the ground-story walls
    let z1 = za_ + 2.0 - FLOOR + H1;
    let walls_ = walls(cfg, &mut rng);
    let upper_ = upper(cfg).translate(CX, CY, z1);
    let roof_ = roof(cfg).translate(CX, CY, z1);
    Ok(Built { pieces: vec![("walls", walls_), ("upper", upper_), ("roof", roof_)], info: Vec::new() })
}

fn za(cfg: &Cfg) -> f64 {
    cfg.pick(1.2, 1.8)
}

fn interior(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (ix, iy) = (W / 2.0 - T, D / 2.0 - T);
    // raised floor starts right of the entry
    let xs = DU + DWD / 2.0 + 1.0;
    let parts = vec![bx(-ix + 0.01, ix - 0.01, iy - 12.0, iy, FLOOR - 0.1, Z_RAISED), bx(xs, ix, -iy, iy, FLOOR - 0.1, Z_RAISED)];
    let raised = diff(
        &union(&parts),
        &arange(xs + 3.0, ix, 3.0)
            .into_iter()
            .map(|x| bx(x - 0.15, x + 0.15, -iy - 1.0, iy + 1.0, Z_RAISED - 0.3, Z_RAISED + 1.0))
            .collect::<Vec<_>>(),
    );
    let step = bx(xs - 2.2, xs + 0.1, -6.0, 0.0, FLOOR - 0.1, FLOOR + 1.6);
    // low counter on the raised floor, facing the shopfront
    let counter = bx(xs + 3.0, ix - 2.0, -iy + 4.0, -iy + 7.0, Z_RAISED - 0.1, Z_RAISED + 6.0);
    let abacus = bx(xs + 5.0, xs + 9.0, -iy + 4.6, -iy + 6.4, Z_RAISED + 5.9, Z_RAISED + 6.6);
    // shelves of goods along the back wall
    let mut sh: Vec<Manifold> = Vec::new();
    let pt = cfg.fdm_min(1.0, 1.2);
    for z in [Z_RAISED + 7.0, Z_RAISED + 14.0, Z_RAISED + 21.0] {
        sh.push(bx(-ix + 0.01, ix - 0.01, iy - 4.0, iy + 0.01, z - pt, z));
        for x in arange(-ix + 2.5, ix - 1.5, 3.4) {
            let r = rng.uniform(0.9, 1.3);
            if rng.unit() < 0.5 {
                sh.push(cyl(x, iy - 2.0, z - 0.05, r, rng.uniform(2.0, 3.2), 16));
            } else {
                sh.push(bx(x - r, x + r, iy - 3.4, iy - 0.6, z - 0.05, z + rng.uniform(1.8, 3.0)));
            }
        }
    }
    for x in [-ix + 0.01, ix - 1.2] {
        sh.push(bx(x, x + 1.2, iy - 4.0, iy + 0.01, Z_RAISED - 0.1, Z_RAISED + 21.0));
    }
    union(&[vec![raised, step, counter, abacus], sh].concat())
}

/// Three-tier stepped plank display shelf on legs (#552: the two-tier shelf was small beside the
/// shopfront): bowls and lidded jars on the front tier, a basket of fruit and stacked bowls on the
/// middle tier, bolts of cloth on the top tier, and a lidded tub on the ground beside it.
fn shelf(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, za: f64) -> Manifold {
    let pt = cfg.fdm_min(1.0, 1.2);
    let dy = (y1 - y0) / 3.0;
    let tiers = vec![[za + 4.5, y0], [za + 8.0, y0 + dy], [za + 11.5, y0 + 2.0 * dy]];
    let mut parts: Vec<Manifold> = Vec::new();
    for [zt, ya] in tiers.iter().copied() {
        parts.push(bx(x0, x1, ya, y1, zt - pt, zt));
    }
    for ([zt, ya], [zn, _]) in tiers[1..].iter().copied().zip(tiers[..tiers.len() - 1].iter().copied()) {
        // risers
        parts.push(bx(x0, x1, ya, ya + cfg.pick(0.9, 1.1), zn - 0.1, zt - pt + 0.1));
    }
    let lw = cfg.pick(0.9, 1.1);
    for x in [x0 + 0.3, x1 - 0.3 - lw, (x0 + x1 - lw) / 2.0] {
        for y in [y0 + 0.3, y1 - 0.3 - lw] {
            parts.push(bx(x, x + lw, y, y + lw, za - 0.2, tiers[0][0] - pt + 0.1));
        }
    }
    // front tier: bowls and lidded jars alternating
    let [zt, ya] = tiers[0];
    let yc = ya + dy / 2.0;
    for (i, x) in linspace(x0 + 1.8, x1 - 1.8, 6).enumerate() {
        if i % 2 == 0 {
            let bowl = cone(x, yc, zt - 0.05, 0.9, 1.5, 1.0, 20);
            // FDM: shallow dish, rim >= 1 mm
            let bi = cfg.choose([0.8, 1.3], [0.4, 0.5]);
            parts.push(&bowl - &cone(x, yc, zt + 0.5, bi[0], bi[1], 1.0, 20));
        } else {
            parts.extend([cone(x, yc, zt - 0.05, 1.2, 0.9, 2.4, 20), cyl(x, yc, zt + 2.3, 1.0, 0.6, 16)]);
        }
    }
    // middle tier: a basket heaped with fruit, and two stacks of bowls
    let [zt, ya] = tiers[1];
    let yc = ya + dy / 2.0;
    let bx_ = x0 + (x1 - x0) * 0.3;
    let basket = cone(bx_, yc, zt - 0.05, 1.9, 2.3, 1.6, 24);
    let ki = cfg.choose([1.5, 1.9], [0.9, 1.3]);
    parts.push(&basket - &cone(bx_, yc, zt + 0.6, ki[0], ki[1], 1.2, 24));
    let fr = cfg.pick(0.75, 0.9);
    for k in 0..5 {
        let a = 2.0 * PI * k as f64 / 5.0;
        parts.push(sphere(fr, 12).translate(bx_ + 1.1 * a.cos(), yc + 1.1 * a.sin(), zt + 1.6));
    }
    parts.push(sphere(fr, 12).translate(bx_, yc, zt + 2.3));
    // a stack of three bowls: one flared block with two grooves marking the rims
    for sx in [x0 + (x1 - x0) * 0.62, x0 + (x1 - x0) * 0.85] {
        let mut stack = cone(sx, yc, zt - 0.05, 0.95, 1.35, 2.3, 20);
        let gd = cfg.pick(0.25, 0.4);
        for zg in [0.8, 1.55] {
            let r = 0.95 + 0.4 * zg / 2.3;
            stack = &stack
                - &(&cyl(sx, yc, zt + zg - 0.15, r + 1.0, cfg.pick(0.3, 0.5), 20) - &cyl(sx, yc, zt + zg - 0.2, r - gd, 1.0, 20));
        }
        parts.push(stack);
    }
    // top tier: bolts of cloth lying front to back
    let [zt, ya] = tiers[2];
    for x in arange(x0 + 1.8, x1 - 1.3, 2.9) {
        parts.push(cylinder(y1 - ya - 0.8, 1.25, 1.25, 20).rotate(-90.0, 0.0, 0.0).translate(x, ya + 0.4, zt + 1.15));
    }
    // lidded tub on the ground at the shelf's street-side corner
    let (tx, ty) = (x1 + 2.6, y0 + 2.4);
    parts.extend([
        cone(tx, ty, za - 0.1, 2.0, 2.2, 4.0, 24),
        cyl(tx, ty, za + 3.8, 2.4, 0.8, 24),
        cyl(tx, ty, za + 4.5, 0.6, 0.7, 12),
    ]);
    let hoop = cfg.pick(0.3, 0.5);
    for z in [0.8, 2.8] {
        parts.push(cyl(tx, ty, za + z, 2.1 + 0.1 * z / 4.0 + hoop, cfg.fdm_min(0.6, 1.0), 24));
    }
    union(&parts)
}

fn walls(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (w, d_) = (W, D);
    let za_ = za(cfg);
    let plate = &bx(-25.3, 25.3, -25.3, 25.3, 0.0, za_) - &pits(cfg, -25.0, 25.0, -25.0, 25.0, za_, rng, 0.15);
    let footing = bx(-w / 2.0 - 0.7, w / 2.0 + 0.7, -d_ / 2.0 - 0.7, d_ / 2.0 + 0.7, 0.4, za_ + 2.0);
    // house base so its floor top sits on the footing
    let zf = za_ + 2.0 - FLOOR;
    let mut body = shell(w, d_, H1, T, FLOOR, 0.0);
    let sf_cut = bx(SFU - SFW / 2.0, SFU + SFW / 2.0, -0.1, T + 0.1, FLOOR, FLOOR + SF_H);
    let win_l = bx(-3.0, 3.0, -0.1, T + 0.1, 14.0, 22.0);
    let cuts = vec![("front", vec![sf_cut]), ("left", vec![win_l.clone()]), ("right", vec![win_l]), ("back", Vec::new())];
    let mut adds: Vec<Manifold> = Vec::new();
    for face in ["front", "right", "back", "left"] {
        let l = if matches!(face, "front" | "back") { w } else { d_ };
        let tex = plaster_timber_texture(cfg, l, FLOOR, H1, face_ops(&cuts, face), 9.0, 0.6, true, 0.62);
        adds.push(on_face(&tex, face, w, d_));
        for c in face_ops(&cuts, face) {
            body = &body - &on_face(c, face, w, d_);
        }
        if matches!(face, "left" | "right") {
            adds.push(on_face(&lattice_screen(cfg, 0.0, 14.0, 6.0, 8.0, T), face, w, d_));
        }
    }
    // shopfront: a heavy lintel, posts at the ends and between the doorway and the display bay
    let bw = cfg.pick(1.6, 1.8);
    let mut front = vec![bx(SFU - SFW / 2.0 - 1.0, SFU + SFW / 2.0 + 1.0, -0.8, T, FLOOR + SF_H, FLOOR + SF_H + 2.5)];
    for u_ in [SFU - SFW / 2.0 - bw / 2.0, DU + DWD / 2.0 + bw / 2.0, SFU + SFW / 2.0 + bw / 2.0] {
        front.push(bx(u_ - bw / 2.0 - 0.2, u_ + bw / 2.0 + 0.2, -0.8, T, FLOOR, FLOOR + SF_H + 0.1));
    }
    // display bay below the counter line: a low plank board across the bay
    let (bx0, bx1) = (DU + DWD / 2.0 + bw, SFU + SFW / 2.0);
    let board = bx(bx0, bx1, 0.0, T, FLOOR, FLOOR + 6.0);
    let g = cfg.pick(0.34, 0.6);
    let board = diff(
        &board,
        &arange(bx0 + 2.4, bx1 - 0.8, 2.4)
            .into_iter()
            .map(|x| bx(x - g / 2.0, x + g / 2.0, -0.1, 0.3, FLOOR - 0.1, FLOOR + 6.1))
            .collect::<Vec<_>>(),
    );
    front.extend([board, curtain(cfg, DU - DWD / 2.0 + 0.2, DU + DWD / 2.0 - 0.2, FLOOR + SF_H - 2.5, 10.0, 3)]);
    // sign board hanging from two chains (rods) under the pent roof, over the display bay
    let sx = (bx0 + bx1) / 2.0;
    let st = cfg.fdm_min(1.0, 1.2);
    let zs = FLOOR + SF_H - 7.5;
    let sign = bx(sx - 5.0, sx + 5.0, -5.4 - st, -5.4, zs, zs + 3.0);
    let frame_in = bx(sx - 4.3, sx + 4.3, -5.4 - st - 0.5, -5.4 - st + cfg.pick(0.3, 0.45), zs + 0.6, zs + 2.4);
    let sign = &sign - &frame_in;
    let marks = (0..4)
        .map(|k| {
            bx(
                sx - 3.4 + 2.2 * k as f64,
                sx - 2.4 + 2.2 * k as f64,
                -5.4 - st - 0.1,
                -5.4 - st + cfg.pick(0.3, 0.45) + 0.05,
                zs + 0.9,
                zs + 2.1,
            )
        })
        .collect::<Vec<_>>();
    let hangers = [-1.0, 1.0]
        .into_iter()
        .map(|s| rod(v(sx + s * 4.0, -5.4 - st / 2.0, zs + 2.9), v(sx + s * 4.0, -3.0, H1 - 4.2), cfg.r_haft(0.45), cfg.seg(24)))
        .collect::<Vec<_>>();
    front.push(sign);
    front.extend(marks);
    front.extend(hangers);
    front.push(pent(cfg, -w / 2.0 + 0.4, w / 2.0 - 0.4, H1 - 0.3, 4.5, 2.0));
    adds.push(on_face(&union(&front), "front", w, d_));
    let body = union(&[vec![body], adds].concat());
    let body = diff(&body, &[floorboards(w, d_, FLOOR, T, 3.0)]);
    let body = union(&[body, interior(cfg, rng)]);
    let body = &body - &pits(cfg, -w / 2.0 + T, DU + DWD / 2.0 + 0.9, -d_ / 2.0 + T, d_ / 2.0 - T - 12.0, FLOOR, rng, 0.3);
    let house = body.translate(CX, CY, zf);
    // display shelf out on the street in front of the bay, and a stepping stone at the doorway
    let yf = CY - d_ / 2.0;
    let shelf_ = shelf(cfg, CX + bx0 + 0.2, CX + bx1 + 0.6, yf - 9.0, yf - 0.9, za_);
    let stone = bx(CX + DU - 4.0, CX + DU + 4.0, yf - 4.0, yf + 0.1, 0.0, za_ + 1.2);
    union(&[plate, footing.translate(CX, CY, 0.0), house, shelf_, stone])
}

fn upper(cfg: &Cfg) -> Manifold {
    let (w, d_) = (W, D);
    let mut base = shell(w, d_, H2, T, FLOOR, 0.0);
    let fw = bx(-11.0, 11.0, -0.1, T + 0.1, FLOOR + 3.5, FLOOR + 10.5);
    let sw = bx(-3.0, 3.0, -0.1, T + 0.1, FLOOR + 4.0, FLOOR + 10.0);
    let per = vec![
        ("front", vec![(fw, 0.0, 22.0, FLOOR + 3.5, 7.0)]),
        ("back", vec![(sw.clone(), 0.0, 6.0, FLOOR + 4.0, 6.0)]),
        ("left", vec![(sw.clone(), 0.0, 6.0, FLOOR + 4.0, 6.0)]),
        ("right", vec![(sw, 0.0, 6.0, FLOOR + 4.0, 6.0)]),
    ];
    let mut adds: Vec<Manifold> = Vec::new();
    for &(face, ref ops) in &per {
        let l = if matches!(face, "front" | "back") { w } else { d_ };
        let c = ops.iter().map(|o| o.0.clone()).collect::<Vec<_>>();
        adds.push(on_face(&plaster_timber_texture(cfg, l, 0.0, H2, &c, 12.0, 0.6, true, 0.3), face, w, d_));
        for &(ref cut, u_, ww, z0, hh) in ops {
            base = &base - &on_face(cut, face, w, d_);
            // wide street lattice: close vertical slats over a square lattice behind
            if face == "front" {
                let bw = cfg.fdm_min(0.7, 1.0);
                let pitch = cfg.pick(1.6, 2.2);
                let slats = arange(u_ - ww / 2.0 + pitch / 2.0, u_ + ww / 2.0, pitch)
                    .into_iter()
                    .map(|x| bx(x - bw / 2.0, x + bw / 2.0, -0.4, T * 0.3 + 0.05, z0 - 0.1, z0 + hh + 0.1))
                    .collect::<Vec<_>>();
                let rail = vec![bx(
                    u_ - ww / 2.0 - 0.1,
                    u_ + ww / 2.0 + 0.1,
                    -0.4,
                    T * 0.3 + 0.05,
                    z0 + hh / 2.0 - bw / 2.0,
                    z0 + hh / 2.0 + bw / 2.0,
                )];
                let frame = &bx(u_ - ww / 2.0 - 1.0, u_ + ww / 2.0 + 1.0, -0.9, 0.05, z0 - 1.0, z0 + hh + 1.0)
                    - &bx(u_ - ww / 2.0, u_ + ww / 2.0, -2.0, 1.0, z0, z0 + hh);
                adds.push(on_face(&union(&[slats, rail, vec![frame]].concat()), face, w, d_));
            } else {
                adds.push(on_face(&lattice_screen(cfg, u_, z0, ww, hh, T), face, w, d_));
            }
        }
    }
    let up = union(&[vec![base], adds].concat());
    let up = diff(&up, &[floorboards(w, d_, FLOOR, T, 3.0)]);
    // living room: a low clothes chest with drawer pulls and two rolled bedding rolls
    let (ix, iy) = (w / 2.0 - T, d_ / 2.0 - T);
    let chest = bx(ix - 9.0, ix - 0.01, iy - 4.5, iy - 0.01, FLOOR - 0.1, FLOOR + 6.0);
    let pulls = {
        let mut list = Vec::new();
        for x in [ix - 6.8, ix - 2.2] {
            for z in [FLOOR + 1.6, FLOOR + 4.0] {
                list.push(cylinder(0.7, 0.6, 0.6, cfg.seg(24)).rotate(90.0, 0.0, 0.0).translate(x, iy - 4.4, z));
            }
        }
        list
    };
    let rolls = (0..2)
        .map(|k| cyl_x(iy - 2.2 - 3.4 * k as f64, FLOOR + 1.6, 1.8, -ix + 0.5, -ix + 11.0, cfg.seg(40)))
        .collect::<Vec<_>>();
    let ties = {
        let mut list = Vec::new();
        for k in 0..2 {
            for x in [-ix + 3.0, -ix + 8.5] {
                list.push(cyl_x(iy - 2.2 - 3.4 * k as f64, FLOOR + 1.6, 2.0, x - 0.4, x + 0.4, cfg.seg(40)));
            }
        }
        list
    };
    let lip = lip_frame(w, d_, 0.01, 2.5, T, 1.6, 0.0);
    // ceiling joists under the floor (#552): run front to back between the lip's long sides, 2.5 mm
    // deep (flush with the lip's lower edge) at a 5.2 mm pitch, so in FDM the floor bridges 4 mm
    // between them instead of 30 mm inside the lip; a beam along the middle carries them visually
    let jw = cfg.pick(1.2, 1.4);
    let (lx, ly) = (w / 2.0 - T - CLEAR - 1.0, d_ / 2.0 - T - CLEAR - 1.0);
    let joists = arange(-lx + 4.0, lx - 2.0, 5.2)
        .into_iter()
        .map(|x| bx(x - jw / 2.0, x + jw / 2.0, -ly, ly, -2.49, 0.05))
        .collect::<Vec<_>>();
    let beam = bx(-lx, lx, -jw * 0.75, jw * 0.75, -2.49, 0.05);
    union(&[vec![up, chest, lip, beam], joists, pulls, rolls, ties].concat())
}

fn roof(cfg: &Cfg) -> Manifold {
    let (roof, info) = hip_roof(cfg, W, D, H2, "tile", Some(7.0), OE, 0.5, 1.4, 1.6, 1.2, None, T, 3.0, Some(1.6), DRESS);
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
    diff(&roof, &cuts)
}

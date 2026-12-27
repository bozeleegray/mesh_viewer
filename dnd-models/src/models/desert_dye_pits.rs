//! Dye Pits (3x2). Pieces: base (plate, pit platform, drying lines, shed walls and fittings), roof.
use crate::geom::{linspace, v};
use crate::kits::desert::{
    basket, civic_vigas, door, flagstones, heap, open_sack, pebbles, pointed_lattice, quern, rbox, roof_lid, rug_stack, shelf,
    shell, works_clip,
};
use crate::kits::village::{arange, bx, cone, cyl, cyl_x, diff, hull, jar, rod, section, sign, sphere, union, G, T};
use crate::kits::village_terrain::sand_plate;
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const DP_ZT: f64 = 36.0;
/// interior floor level
const ZF: f64 = 3.6;
/// shed center
const DP_CX: f64 = 22.0;
/// shed center
const DP_CY: f64 = 13.0;
const DP_HX: f64 = 13.5;
const DP_HY: f64 = 10.0;
const DP_R: f64 = 3.5;
/// sand plate top
const PH: f64 = 2.0;
const PIT_X: [f64; 4] = [-31.5, -21.5, -11.5, -1.5];
const PIT_Y: [f64; 3] = [-16.0, -6.0, 4.0];
/// pit platform top
const PZT: f64 = 5.0;
const PIT_R: f64 = 3.4;
const LINE_Y: [f64; 3] = [-20.5, -13.0, -5.5];
const LINE_X: [f64; 2] = [9.6, 36.2];
/// drying-line height
const ZL: f64 = 27.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(288);
    let zb = DP_ZT - 4.0;
    let faces = vec![
        ("front", vec![door(cfg, -3.0, ZF, 12.0, 31.0, 1.4), (None, civic_vigas(cfg, &[7.5], zb))]),
        ("left", vec![pointed_lattice(cfg, 0.0, ZF + 12.0, 5.0, 11.0, T), (None, civic_vigas(cfg, &[-4.5, 4.5], zb))]),
        ("right", vec![pointed_lattice(cfg, 0.0, ZF + 14.0, 5.0, 10.0, T), (None, civic_vigas(cfg, &[-4.5, 4.5], zb))]),
        ("back", vec![(None, civic_vigas(cfg, &[-8.0, -3.0, 3.0, 8.0], zb))]),
    ];
    let shell_ = shell(cfg, DP_CX, DP_CY, DP_HX, DP_HY, DP_R, DP_ZT, &faces);
    let (fx, fy) = (1.5 * G - 0.2, G - 0.2);
    // back strip behind the platform: storage jars of dye, baskets, sacks and a heap of madder root
    let mut back = [-34.4, -29.4, -24.4].into_iter().map(|x| jar(cfg, x, 21.0, PH - 0.1, 2.3, 6.4, false)).collect::<Vec<_>>();
    back.extend([
        basket(cfg, -18.6, 21.0, PH, 2.4, 2.4, true),
        basket(cfg, -13.4, 21.4, PH, 2.0, 2.0, true),
        open_sack(cfg, -8.4, 21.0, PH, 2.0, 3.8),
        heap(cfg, -1.6, 18.6, PH - 0.1, 3.4, 2.2),
    ]);
    let keep = [
        [-34.4, -29.4, -24.4].into_iter().map(|x| [x, 21.0, 2.6]).collect::<Vec<_>>(),
        vec![[-18.6, 21.0, 2.6], [-13.4, 21.4, 2.2], [-8.4, 21.0, 2.2], [-1.6, 18.6, 3.6]],
    ]
    .concat();
    let plate = sand_plate(cfg, -fx, fx, -fy, fy, &mut rng, &keep, &[[-fx + 1.0, 3.5, 11.0, fy - 1.0]], 2.4);
    let paving = union(&[
        flagstones(4.4, 8.2, -fy + 0.8, fy - 0.8, PH, &mut rng, 3.6),
        flagstones(8.2, fx - 0.8, -3.6, DP_CY - DP_HY - 0.2, PH, &mut rng, 3.6),
    ]);
    let peb = pebbles(cfg, &[[9.0, 36.0, -24.6, -22.6, PH], [-37.0, 3.0, -24.6, -22.6, PH]], &mut rng, 12.0);
    let base = union(
        &[
            vec![
                plate,
                paving,
                peb,
                shell_,
                dp_platform(cfg, &mut rng),
                dp_lines(cfg, &mut rng),
                dp_shed_interior(cfg, &mut rng),
            ],
            back,
        ]
        .concat(),
    );
    let (roof, z1) = roof_lid(cfg, DP_HX, DP_HY, DP_R, DP_ZT, false);
    // two cloths spread flat on the roof to dry, one with its corner folded back
    let st = cfg.pick(0.8, 1.1);
    let mut sheets = vec![
        bx(-9.6, -1.4, -5.6, 3.4, z1 - 0.1, z1 + st),
        bx(1.2, 9.4, -2.6, 5.4, z1 - 0.1, z1 + st),
        hull(&[
            bx(1.2, 4.6, -2.6, -2.59, z1 + st - 0.01, z1 + 2.0 * st),
            bx(1.2, 1.21, -2.6, 0.8, z1 + st - 0.01, z1 + 2.0 * st),
        ]),
    ];
    // a basket of skeins and two jars of mordant set out on the roof
    sheets.extend([
        basket(cfg, -6.0, 6.0, z1, 2.0, 1.8, true),
        jar(cfg, -1.6, 6.2, z1 - 0.1, 1.7, 4.4, false),
        jar(cfg, 5.8, -6.0, z1 - 0.1, 1.5, 3.8, false),
        jar(cfg, 9.0, -5.2, z1 - 0.1, 1.4, 3.4, false),
    ]);
    let roof = union(&[vec![roof], sheets].concat()).translate(DP_CX, DP_CY, 0.0);
    Ok(Built { pieces: vec![("base", works_clip(&base, 3.0, 2.0)), ("roof", roof)], info: Vec::new() })
}

/// One ripple ring on a round liquid surface of radius > r + 1.6.
fn ring_ripple(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, rng: &mut Rng) -> Manifold {
    let rw = cfg.pick(0.7, 1.1);
    let (cx, cy) = (x + rng.uniform(-0.8, 0.8), y + rng.uniform(-0.8, 0.8));
    &cyl(cx, cy, z - 0.1, r + rw / 2.0, 0.35, cfg.seg(48)) - &cyl(cx, cy, z - 1.0, r - rw / 2.0, 3.0, cfg.seg(48))
}

/// Plastered platform holding the 4 x 3 grid of round dye pits (liquid at varied depths, one pit
/// drained), raised rims, two stirring poles, a bucket and a basket of skeins.
fn dp_platform(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (x0, x1) = (PIT_X[0] - 5.2, PIT_X[3] + 5.2);
    let (y0, y1) = (PIT_Y[0] - 5.2, PIT_Y[2] + 5.2);
    let plat = rbox(cfg, x0, x1, y0, y1, PH - 0.3, PZT, 2.0);
    let rw = cfg.pick(1.0, 1.3);
    let (mut rims, mut cuts, mut adds) = (Vec::new(), Vec::new(), Vec::new());
    for (i, py) in PIT_Y.into_iter().enumerate() {
        for (j, px) in PIT_X.into_iter().enumerate() {
            rims.push(&cyl(px, py, PZT - 0.1, PIT_R + rw, 0.9, cfg.seg(48)) - &cyl(px, py, PZT - 1.0, PIT_R, 3.0, cfg.seg(48)));
            // the drained pit
            let zl: f64;
            if j == 2 && i == 1 {
                zl = PZT - 2.6;
            } else {
                zl = PZT - rng.uniform(0.8, 1.7);
                adds.push(ring_ripple(cfg, px, py, zl, 1.4, rng));
            }
            cuts.push(cyl(px, py, zl, PIT_R, 10.0, cfg.seg(48)));
        }
    }
    let top = diff(&union(&[vec![plat], rims].concat()), &cuts);
    let rp = cfg.r_haft(0.55);
    for ([j, i], [dx, dy]) in [([1, 0], [3.6, -3.6]), ([3, 2], [-3.4, -3.8])] {
        let (px, py) = (PIT_X[j as usize], PIT_Y[i as usize]);
        adds.push(rod(v(px + 0.6 * sign(dx), py, PZT - 1.8), v(px + dx, py + dy, PZT + 13.0), rp, cfg.seg(12)));
        // paddle grip knob
        adds.push(cyl(px + dx, py + dy, PZT + 12.4, 1.3, 1.6, cfg.seg(16)));
    }
    // drained pit: residue lumps on its floor
    let (px, py) = (PIT_X[2], PIT_Y[1]);
    for _ in 0..4 {
        adds.push(sphere(1.0, cfg.seg(12)).scale(1.0, 0.8, 0.45).translate(
            px + rng.uniform(-1.6, 1.6),
            py + rng.uniform(-1.6, 1.6),
            PZT - 2.65,
        ));
    }
    // bucket at the platform front corner, basket of dyed skeins on the right edge
    let sg = cfg.seg(32);
    let (bx_, by) = (x1 - 2.6, y0 + 2.4);
    adds.push(&cone(bx_, by, PZT - 0.1, 1.7, 2.0, 2.6, sg) - &cyl(bx_, by, PZT + 0.6, 2.0 - cfg.pick(0.7, 1.1), 3.0, sg));
    adds.push(basket(cfg, x1 - 2.6, PIT_Y[1] + 5.0, PZT, 2.0, 1.8, true));
    union(&[vec![top], adds].concat())
}

/// Length of dyed cloth hanging over a line at (y, ZL) down to the ground: a wavy (folded) strip
/// from the ground to the line, a rounded fold over the line, a pooled foot on the ground and two
/// proud resist-dyed bands across it.
fn cloth(cfg: &Cfg, x0: f64, x1: f64, y: f64, rng: &mut Rng) -> Manifold {
    let ct = cfg.pick(1.0, 1.4);
    let (lam, amp, ph) = (rng.uniform(4.2, 5.0), 0.5, rng.uniform(0.0, 2.0 * PI));
    let xs = linspace(x0, x1, (((x1 - x0) / 0.5) as i64).max(8) as usize).collect::<Vec<_>>();
    let strip = |th: f64, z0: f64, z1: f64| -> Manifold {
        let mid = xs
            .iter()
            .copied()
            .map(|x| x - x0)
            .map(|x| 2.0 * PI * x)
            .map(|x| x / lam)
            .map(|x| x + ph)
            .map(|x| x.sin())
            .map(|x| amp * x)
            .map(|x| y + x)
            .collect::<Vec<_>>();
        let pts = [
            xs.iter().copied().zip(mid.iter().copied()).map(|(x, m)| [x, m - th / 2.0]).collect::<Vec<_>>(),
            xs.iter().rev().cloned().zip(mid.iter().rev().cloned()).map(|(x, m)| [x, m + th / 2.0]).collect::<Vec<_>>(),
        ]
        .concat();
        Manifold::extrude(&section(&pts), z1 - z0).translate(0.0, 0.0, z0)
    };
    let mut parts = vec![strip(ct, PH - 0.1, ZL + 0.2)];
    parts.push(cyl_x(y, ZL, ct / 2.0 + amp + 0.6, x0, x1, cfg.seg(20)));
    // rolled selvedges: round hems up both edges (no knife-edged corners)
    for x in [x0, x1] {
        let ym = y + amp * (2.0 * PI * (x - x0) / lam + ph).sin();
        parts.push(cyl(x, ym, PH - 0.1, ct / 2.0 + 0.3, ZL - PH + 0.3, cfg.seg(16)));
    }
    parts.push(hull(&[
        bx(x0 + 0.3, x1 - 0.3, y - 2.6, y + 1.0, PH - 0.1, PH + 0.4),
        bx(x0, x1, y - 0.9, y + 0.9, PH - 0.1, PH + 1.6),
    ]));
    for _ in 0..2 {
        let z = rng.uniform(PH + 5.0, ZL - 5.0);
        parts.push(strip(ct + 0.6, z, z + 1.2));
    }
    union(&parts)
}

/// Three drying lines on palm-trunk posts, with cloth hanging to the ground.
fn dp_lines(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let rp = cfg.pick(1.0, 1.1);
    let rl = cfg.r_haft(0.45);
    let spans = vec![
        vec![[11.8, 18.4], [20.6, 26.8], [28.8, 34.2]],
        vec![[12.2, 20.2], [23.0, 30.4]],
        vec![[11.6, 17.4], [19.8, 27.4], [29.4, 34.0]],
    ];
    let mut parts: Vec<Manifold> = Vec::new();
    for (y, sp) in LINE_Y.into_iter().zip(spans.iter()) {
        for x in LINE_X {
            parts.push(cyl(x, y, PH - 0.3, rp, ZL + 1.6 - PH + 0.3, cfg.seg(20)));
            parts.push(sphere(rp + 0.3, cfg.seg(16)).translate(x, y, ZL + 1.6));
        }
        parts.push(rod(v(LINE_X[0], y, ZL), v(LINE_X[1], y, ZL), rl, cfg.seg(12)));
        for [a, b] in sp.iter().copied() {
            parts.push(cloth(cfg, a, b, y, rng));
        }
    }
    union(&parts)
}

/// Dye shed: stove with a cauldron of dye and a paddle, a shelf of dye jars, sacks of dyestuff, a
/// hand quern for grinding the dyes and a stack of finished cloth.
fn dp_shed_interior(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (ix0, ix1) = (DP_CX - DP_HX + T, DP_CX + DP_HX - T);
    let (iy0, iy1) = (DP_CY - DP_HY + T, DP_CY + DP_HY - T);
    let mut parts: Vec<Manifold> = Vec::new();
    let (sx0, sx1, sy0, sy1) = (ix1 - 9.0, ix1 + 0.2, iy1 - 9.2, iy1 + 0.2);
    let zs = ZF + 5.0;
    let stove = rbox(cfg, sx0, sx1, sy0, sy1, ZF - 0.1, zs, 1.5);
    let stoke = pointed_shape(cfg, (sx0 + sx1) / 2.0, ZF, 3.6, 3.8, sy0 - 1.0, sy0 + 2.6, 0.0, Some(cfg.seg(24)));
    parts.push(diff(&stove, &[stoke]));
    for dx in [-0.9, 0.0, 0.9] {
        parts.push(sphere(0.8, cfg.seg(12)).translate((sx0 + sx1) / 2.0 + dx, sy0 + 1.6, ZF + 0.4));
    }
    let (cx, cy) = ((sx0 + sx1) / 2.0, (sy0 + sy1) / 2.0);
    let sg = cfg.seg(48);
    let wt = cfg.pick(0.8, 1.1);
    parts.push(&cone(cx, cy, zs - 0.1, 3.4, 3.8, 3.4, sg) - &cone(cx, cy, zs + 1.0, 3.8 - wt, 3.8 - wt + 0.2, 4.0, sg));
    let zl = zs + 2.4;
    parts.push(cone(cx, cy, zs + 0.9, 3.8 - wt + 0.05, 3.8 - wt + 0.15, zl - zs - 0.9, sg));
    parts.push(ring_ripple(cfg, cx, cy, zl, 1.2, rng));
    parts.push(rod(v(cx - 0.8, cy, zl - 0.2), v(cx - 4.6, cy - 3.0, zl + 9.0), cfg.r_haft(0.55), cfg.seg(12)));
    // shelf of dye jars on the back wall, left of the stove
    let zsh = ZF + 15.0;
    parts.push(shelf(ix0 + 0.2, sx0 - 1.0, iy1, zsh, -1.0, 3.0));
    for x in arange(ix0 + 1.6, sx0 - 1.8, 2.7) {
        parts.push(jar(cfg, x, iy1 - 1.5, zsh + 0.85, 1.1, 3.0, false));
    }
    parts.push(quern(cfg, ix0 + 3.0, iy0 + 3.2, ZF));
    parts.push(open_sack(cfg, ix1 - 2.2, iy0 + 2.2, ZF, 1.9, 3.6));
    parts.push(open_sack(cfg, ix1 - 6.2, iy0 + 1.9, ZF, 1.7, 3.2));
    parts.push(rug_stack(cfg, ix0 + 4.2, iy1 - 7.0, ZF, 6.0, 4.2, 4));
    union(&parts)
}

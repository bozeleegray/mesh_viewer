//! Dye Pits (3x2). Pieces: base (plate, pit platform, drying lines, shed walls and fittings), roof.
//!
//! Detail pass (#2559): the dyer dyes the wool while it is still on the sheep. One soaks in a front pit; one hangs over
//! the front line to dry, pegged by the tail, with the same two bands as the cloths; one has fled to the shed roof and
//! peers over the parapet from under a cloth. The ram, next in turn, has butted the dyer into a pit bottom first and
//! stands behind them on the rims of the drained one.
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::desert::{
    basket, civic_vigas, door, flagstones, heap, open_sack, pebbles, pointed_lattice, quern, rbox, roof_lid, rug_stack, shelf,
    shell, works_clip,
};
use crate::kits::desert_folk::turban;
use crate::kits::folk::{face, Mouth};
use crate::kits::place::Local;
use crate::kits::sculpt::vine;
use crate::kits::sheep::{fleece, head, leg};
use crate::kits::village::{arange, bx, cone, cyl, cyl_x, diff, hull, jar, rod, section, sign, solid, sphere, union, G, T};
use crate::kits::village_terrain::sand_plate;
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Ellipsoid, Field, Op, Ring, Sphere};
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
/// top of the raised rim round a pit
const RIM: f64 = PZT + 0.8;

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
                sculpted(cfg, &soaker(cfg)),
                sculpted(cfg, &drier(cfg)),
                sculpted(cfg, &ram(cfg)),
                sculpted(cfg, &dyer(cfg)),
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
    sheets.push(&sculpted(cfg, &fugitive(cfg, z1)) ^ &bx(-20.0, 20.0, -20.0, 20.0, z1 - 0.3, z1 + 20.0));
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

// ---------------------------------------------------------------- the sheep and the dyer
fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// Radius of the curls of a fleece.
fn curl(cfg: &Cfg) -> f64 {
    cfg.pick(0.62, 0.85)
}

/// The sheep in the front left pit, turned toward the dyer: up to the chest in the dye, forehooves on the rim.
fn soaker(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(PIT_X[0], PIT_Y[0], PZT), rot(0.0, 0.0, 40.0), 1.0);
    let mut o = Vec::new();
    // the rump stands on the floor of the pit, below any level of the dye
    fleece(&mut o, k.ell([0.0, 0.4, 1.4], [2.3, 2.2, 3.6]), curl(cfg), 0.0);
    fleece(&mut o, k.ell([0.1, -0.6, 5.0], [1.6, 1.5, 1.9]), curl(cfg), 0.3);
    for s in [-1.0, 1.0] {
        let hoof = k.p(1.6 * s, -3.65, RIM - PZT + 0.5);
        o.extend(leg(cfg, [k.p(1.2 * s, -1.3, 3.0), k.p(1.6 * s, -2.9, 3.3), hoof], 0.85, k.dir(0.0, -1.0, 0.0)));
    }
    o.extend(head(cfg, &Local::new(k.p(0.2, -1.7, 7.3), rot(4.0, 0.0, 48.0), 1.6), true));
    o
}

/// The sheep on the front line, astride the middle cloth, its head to the left and its face to the front. The rolls of the
/// cloths over the line carry it.
fn drier(cfg: &Cfg) -> Vec<Op> {
    // -y runs along the line to the left, +x to the front
    let k = Local::new(v(25.4, LINE_Y[0], ZL), rot(0.0, 0.0, -90.0), 1.0);
    let (r, l, z) = (2.3, 4.4, 2.3);
    let mut o = Vec::new();
    fleece(&mut o, k.ell([0.0, 0.0, z], [r, l, r]), curl(cfg), 0.0);
    // the bands of the cloths, proud of the curls
    for y in [-1.3, 1.3] {
        let at = r * (1.0 - (y / l) * (y / l)).sqrt();
        o.push(add(Ring(k.p(0.0, y, z), k.dir(0.0, 1.0, 0.0), at + 0.2, cfg.pick(0.5, 0.7)), 0.05));
    }
    for s in [-1.0, 1.0] {
        for (y, thick) in [(-2.9, 0.85), (2.6, 0.95)] {
            let toe = k.dir(0.0, -0.4, -1.0);
            let (x, slack) = (1.75 * s, 0.3 * s);
            o.extend(dangling(cfg, [k.p(1.2 * s, y, 1.6), k.p(x + 0.1 * s, y, -0.8), k.p(x, y + slack, -3.9)], thick, toe));
        }
    }
    // neck and head, hanging down to the front
    o.push(add(k.cone([0.0, -3.0, 2.9], [0.6, -5.0, 2.7], 1.6, 1.2), 0.3));
    o.extend(head(cfg, &Local::new(k.p(0.8, -5.5, 2.5), rot(30.0, 0.0, -30.0), 1.6), true));
    // the tail, and the peg that holds it to the line: a wooden fork over the roll of the next cloth
    o.push(add(k.cone([0.0, 3.9, 2.7], [0.0, 5.7, 1.5], 0.75, 0.6), 0.15));
    let t = cfg.pick(0.42, 0.55);
    o.push(add(k.cuboid([0.0, 5.4, 2.0], [2.1 + t, 0.6, 0.6], 0.12), 0.0));
    for s in [-1.0, 1.0] {
        o.push(add(k.cuboid([2.1 * s, 5.4, 0.2], [t, 0.6, 2.0], 0.12), 0.0));
    }
    o
}

/// Leg that hangs free: its hoof points down.
fn dangling(cfg: &Cfg, pts: [V3; 3], thick: f64, toe: V3) -> Vec<Op> {
    let r = cfg.r_haft(0.45);
    vec![
        add(vine(&pts, &[thick, r, r]), 0.12),
        add(Cone(pts[2], pts[2] + toe.unit() * 0.5, r + 0.1, r + 0.05), 0.04),
    ]
}

/// The ram stands across the drained pit, hooves on its rim, and looks down its nose at the dyer.
fn ram(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(PIT_X[2], PIT_Y[1] + 1.0, RIM), M3::ID, 1.0);
    let mut o = Vec::new();
    fleece(&mut o, k.ell([0.0, 0.0, 5.0], [2.5, 4.2, 2.7]), curl(cfg), 0.0);
    fleece(&mut o, k.ell([0.0, -2.8, 7.9], [1.7, 1.6, 2.6]), curl(cfg), 0.3);
    let toe = v(0.0, -1.0, 0.0);
    for s in [-1.0, 1.0] {
        o.extend(leg(cfg, [k.p(1.3 * s, -2.9, 3.2), k.p(1.35 * s, -3.8, 2.1), k.p(1.2 * s, -4.8, 0.5)], 1.0, toe));
        o.extend(leg(cfg, [k.p(1.4 * s, 2.7, 3.4), k.p(1.5 * s, 3.4, 2.1), k.p(1.2 * s, 2.8, 0.5)], 1.1, toe));
    }
    o.push(add(k.cone([0.0, 3.8, 6.2], [0.0, 4.8, 4.6], 0.8, 0.65), 0.15));
    let h = Local::new(k.p(0.0, -3.4, 11.2), rot(20.0, 0.0, 0.0), 1.65);
    o.extend(head(cfg, &h, true));
    // horns: back from the brow, down behind the ears and forward again beside the cheeks
    let radii = [0.5, 0.52, 0.48, 0.42, 0.36, 0.3, 0.24].map(|r| (r * h.s).max(cfg.r_haft(0.4)));
    for s in [-1.0, 1.0] {
        let pts = [
            [0.5, 0.05, 0.75], [1.1, 0.75, 1.05], [1.65, 1.2, 0.35], [1.95, 0.95, -0.6], [2.1, 0.1, -0.95], [2.25, -0.55, -0.45],
            [2.45, -0.5, 0.2],
        ]
        .map(|[x, y, z]| h.p(s * x, y, z));
        o.push(add(vine(&pts, &radii), 0.08));
        if !cfg.fdm {
            // growth rings
            for i in 1..5 {
                o.push(add(Ring(pts[i], (pts[i + 1] - pts[i - 1]).unit(), radii[i], 0.16), 0.04));
            }
        }
    }
    o
}

/// The dyer in the pit in front of the ram, folded up like a cloth: knees over the rim, soles to the front, hands in the
/// air. The tunic has bellied out over the rim and closes the pit.
fn dyer(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(PIT_X[2], PIT_Y[0], PZT), M3::ID, 1.0);
    let hem = cfg.pick(0.75, 0.85);
    let mut o = vec![
        // fills the pit, so that no hollow is left under the tunic
        add(k.disc([0.0, 0.0, -2.3], [0.0, 0.0, 1.2], PIT_R + 0.15, PIT_R + 0.15, 0.1), 0.0),
        add(Ring(k.p(0.0, 0.0, 1.1), v(0.0, 0.0, 1.0), PIT_R - 0.1, hem), 0.15),
        add(k.ell([0.0, 0.5, 3.2], [2.8, 2.0, 2.7]), 0.4),
        add(k.cone([0.0, 0.5, 4.8], [0.0, 0.2, 7.0], 1.15, 1.0), 0.35),
    ];
    let finger = cfg.r_feature(0.36);
    for s in [-1.0, 1.0] {
        // arm: the elbow rests outside the rim, the hand is thrown up
        let (shoulder, elbow, wrist) = (k.p(2.5 * s, 0.6, 4.7), k.p(5.0 * s, 0.4, 1.6), k.p(5.3 * s, -0.7, 7.4));
        o.push(add(Sphere(shoulder, 1.15), 0.35));
        o.push(add(Cone(shoulder, elbow, 1.1, 0.9), 0.25));
        o.push(add(Cone(elbow, elbow.lerp(wrist, 0.45), 0.9, 1.05), 0.12)); // sleeve
        o.push(add(Cone(elbow, wrist, 0.75, 0.6), 0.1));
        let palm = wrist + v(0.1 * s, -0.1, 0.9);
        o.push(add(Ellipsoid(palm, v(0.85, 0.5, 0.95), M3::ID), 0.15));
        for a in cfg.choose(vec![-32.0, -10.0, 12.0, 34.0], vec![-34.0, 0.0, 34.0]) {
            let (sn, cs) = f64::to_radians(a).sin_cos();
            o.push(add(Cone(palm + v(0.8 * sn, 0.0, 0.5 * cs), palm + v(2.3 * sn, -0.25, 2.3 * cs), finger, finger), 0.06));
        }
        let thumb = palm + v(-1.6 * s, -0.5, 0.3);
        o.push(add(Cone(palm, thumb, finger, finger), 0.06));

        // leg: bare from the knee
        let (hip, knee, ankle) = (k.p(1.3 * s, -0.9, 1.0), k.p(2.0 * s, -4.9, 5.2), k.p(3.3 * s, -6.0, 10.0));
        o.push(add(Cone(hip, knee, 1.7, 1.25), 0.3));
        o.push(add(Ring(hip.lerp(knee, 0.85), (knee - hip).unit(), 1.15, cfg.pick(0.4, 0.5)), 0.05));
        o.push(add(Cone(knee, ankle, 1.05, 0.65), 0.15));
        o.push(add(Sphere(knee.lerp(ankle, 0.35) + v(0.0, 0.25, 0.0), 0.95), 0.3));
        // foot: x out of the sole, z to the toes, which spread
        let f = Local::new(ankle + v(0.1 * s, -0.5, 0.3), rot(0.0, -14.0, -90.0 + 12.0 * s), 1.0);
        o.push(add(f.sphere([0.0, 0.0, 0.0], 0.8), 0.15));
        o.push(add(f.cone([0.0, 0.0, 0.1], [0.1, 0.0, 2.8], 0.72, 0.85), 0.15));
        o.push(add(f.ell([0.1, 0.0, 2.9], [0.55, 1.15, 0.75]), 0.15));
        let big = -s;
        for (y, z, r) in cfg.choose(
            vec![(0.85, 4.0, 0.5), (0.2, 4.0, 0.36), (-0.3, 3.85, 0.34), (-0.75, 3.65, 0.32), (-1.12, 3.4, 0.3)],
            vec![(0.75, 4.0, 0.6), (-0.2, 3.9, 0.5), (-1.0, 3.6, 0.5)],
        ) {
            o.push(add(f.cone([0.1, 0.8 * y * big, 3.1], [0.0, y * big, z], r, r), 0.05));
        }
    }
    // the eyes turn up to the ram
    let h = Local::new(k.p(0.0, 0.0, 8.7), M3::ID, 0.95);
    o.extend(face(cfg, &h, Mouth::Grit, (0.0, 0.2), (0.6, 0.45), 0.0));
    o.extend(turban(cfg, &h));
    // what went over: runs down the front of the platform into a puddle on the sand
    let front = PIT_Y[0] - 5.2;
    for (x, z) in [(-14.2, 2.4), (-12.4, 3.2), (-9.9, 2.2), (-8.3, 3.5)] {
        o.push(add(Cone(v(x, front + 0.1, PZT - 0.3), v(x, front - 0.05, z), 0.4, 0.6), 0.05));
    }
    o.push(add(Ellipsoid(v(-12.0, front - 1.5, PH), v(3.9, 1.7, 0.5), M3::ID), 0.1));
    o
}

/// The sheep on the shed roof, in the frame of the roof (floor at z): it lies under the cloth that was spread there and has
/// its chin and forehooves on the front parapet.
fn fugitive(cfg: &Cfg, z: f64) -> Vec<Op> {
    let k = Local::new(v(-5.5, -3.4, z), M3::ID, 1.0);
    let mut o = vec![
        // the cloth over its back, its edge spread on the floor, and a hood of it behind the ears
        add(k.ell([0.0, 0.0, 0.7], [2.7, 3.7, 2.7]), 0.0),
        add(k.ell([0.0, 0.1, 0.1], [3.7, 4.4, 0.9]), 0.5),
        add(k.cone([0.0, -2.0, 2.2], [0.0, -4.1, 4.4], 1.9, 1.6), 0.5),
    ];
    // folds from the back down to the edge
    let r = cfg.pick(0.32, 0.5);
    for s in [-1.0, 1.0] {
        for (y, dy) in [(-1.6, -0.6), (0.2, 0.1), (1.9, 0.9)] {
            let w = f64::sqrt(1.0 - (y / 3.7) * (y / 3.7));
            let pts = [[1.4 * w, y, 3.0 * w], [2.5 * w, y + 0.4 * dy, 1.8 * w], [3.3 * w, y + dy, 0.6]];
            o.push(add(vine(&pts.map(|[x, y, z]| k.p(s * x, y, z)), &[r; 3]), 0.25));
        }
    }
    let toe = v(0.0, -1.0, 0.0);
    for s in [-1.0, 1.0] {
        o.extend(leg(cfg, [k.p(1.3 * s, -2.6, 2.0), k.p(2.0 * s, -4.3, 3.6), k.p(2.1 * s, -5.8, 3.05)], 0.8, toe));
    }
    o.extend(head(cfg, &Local::new(k.p(0.0, -4.9, 4.4), rot(6.0, 0.0, 0.0), 1.6), false));
    o
}

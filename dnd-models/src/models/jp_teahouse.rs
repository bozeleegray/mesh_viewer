//! Japan-Inspired Village (#230): Teahouse (#238, `jp_teahouse`, 2x2).
//!
//! A small timber-and-plaster teahouse set in the back right of its square, under a removable tiled
//! hip-and-gable roof with lifted corners (curved roof kit, village_hip::hip_roof, #136). Guests come up a
//! stepping-stone path through a raked-gravel garden, past a stone lantern, rinse at a low stone basin
//! fed by a bamboo spout, and crawl in through a low guest entrance under its own small pent roof. A
//! plank veranda runs along the front with a full-height sliding lattice screen (the doorway a Medium
//! mini fits through). Inside: a tatami floor with a sunken hearth and kettle, and a raised alcove with a
//! hanging scroll and a vase. Two pieces: walls (with base, garden and interior) and the roof.
//! Original design; not a copy of a specific building.
use crate::geom::v;
use crate::kits::japan::{basin, pent, pits, stone, teahouse_lantern};
use crate::kits::village::{
    arange, bx, cone, cyl, cyl_x, diff, make_room, minmax, on_face, prism, rod, sign, sphere, union, Opening, DRESS, FLOOR, T,
};
use crate::kits::village_hip::{gable_outline, hip_roof};
use crate::kits::village_masonry::{lattice_screen, shoji_panel};
use crate::kits::village_walls::walls;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// wall shell; the roof adds a 4 mm eave all round
const W: f64 = 30.0;
/// wall shell; the roof adds a 4 mm eave all round
const D: f64 = 24.0;
/// wall shell; the roof adds a 4 mm eave all round
const HW: f64 = 37.0;
/// tatami floor and veranda deck
const Z_IN: f64 = 4.5;
/// house center in the 2x2 square (garden to the front and left)
const CX: f64 = 5.0;
/// house center in the 2x2 square (garden to the front and left)
const CY: f64 = 5.0;
const OE: f64 = 4.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(238);
    let (w, d_, hw) = (W, D, HW);
    // front doorway: center, width
    let (du, dw) = (-5.0, 11.0);
    // crawl entrance on the left face
    let (cu, cw, ch) = (-5.0, 9.0, 12.0);
    let win = Opening { kind: "window", z0: 16.0, w: 9.0, h: 9.0, shutters: false, ..Opening::default() };
    let faces = vec![
        ("front", vec![Opening { kind: "door", u: du, z0: Z_IN, w: dw, h: 30.0, ..Opening::default() }]),
        (
            "left",
            vec![
                Opening { kind: "door", u: cu, z0: Z_IN, w: cw, h: ch, ..Opening::default() },
                Opening { u: 6.0, w: 6.0, ..win.clone() },
            ],
        ),
        ("right", vec![Opening { u: 0.0, ..win }]),
        ("back", vec![Opening { kind: "round", u: 6.0, z0: 14.0, w: 9.0, h: 9.0, ..Opening::default() }]),
    ];
    let mut body = walls(cfg, w, d_, hw, &faces, "timber", &mut rng, 3.0, 0.0, T, FLOOR);
    for &(face, ref ops) in &faces {
        for o in ops {
            if o.kind != "window" {
                continue;
            }
            body = &body - &on_face(&bx(o.u - o.w / 2.0, o.u + o.w / 2.0, -0.1, T + 0.1, o.z0, o.z0 + o.h), face, w, d_);
            body = &body + &on_face(&lattice_screen(cfg, o.u, o.z0, o.w, o.h, T), face, w, d_);
        }
    }
    let sx0 = du + dw / 2.0 + 1.7;
    let body = &body + &on_face(&shoji_panel(cfg, sx0, sx0 + dw, Z_IN + 0.2, Z_IN + 30.0, 13.0), "front", w, d_);
    let kx0 = cu + cw / 2.0 + 1.7;
    let body = &body + &on_face(&shutter(cfg, kx0, kx0 + cw, Z_IN + 0.2, Z_IN + ch), "left", w, d_);
    let body = &body + &on_face(&pent(cfg, cu - cw / 2.0 - 3.0, cu + cw / 2.0 + 3.0, Z_IN + ch + 12.0, 5.0, 2.5), "left", w, d_);
    let (ix0, ix1, iy0, iy1) = (-w / 2.0 + T, w / 2.0 - T, -d_ / 2.0 + T, d_ / 2.0 - T);
    // tatami floor: mat seams as grooves, a sunken hearth with an iron kettle
    let floor = bx(ix0 - 0.1, ix1 + 0.1, iy0 - 0.1, iy1 + 0.1, FLOOR - 0.2, Z_IN);
    let g = cfg.pick(0.4, 0.6);
    let xm = ix0 + 9.0;
    let seams = vec![
        bx(xm - g / 2.0, xm + g / 2.0, iy0 - 1.0, iy1 + 1.0, Z_IN - 0.3, Z_IN + 1.0),
        bx(ix0 - 1.0, xm, -g / 2.0, g / 2.0, Z_IN - 0.3, Z_IN + 1.0),
        bx(xm, ix1 + 1.0, iy0 + 9.0 - g / 2.0, iy0 + 9.0 + g / 2.0, Z_IN - 0.3, Z_IN + 1.0),
        bx(xm + 9.0 - g / 2.0, xm + 9.0 + g / 2.0, iy0 - 1.0, iy0 + 9.0, Z_IN - 0.3, Z_IN + 1.0),
    ];
    let (hx, hy, a) = (xm + 4.5, iy0 + 4.5, 2.8);
    let zb = Z_IN - 1.8;
    let pit = bx(hx - a, hx + a, hy - a, hy + a, zb, Z_IN + 1.0);
    let floor = diff(&floor, &[seams, vec![pit]].concat());
    let fw = cfg.fdm_min(0.8, 1.1);
    let frame = &bx(hx - a - fw, hx + a + fw, hy - a - fw, hy + a + fw, Z_IN - 0.4, Z_IN + 0.3)
        - &bx(hx - a, hx + a, hy - a, hy + a, zb, Z_IN + 2.0);
    let ash = &sphere(1.0, cfg.seg(40)).scale(a * 0.85, a * 0.85, 0.8).translate(hx, hy, zb)
        ^ &bx(hx - a, hx + a, hy - a, hy + a, zb - 0.1, zb + 2.0);
    let kettle = &sphere(1.0, cfg.seg(40)).scale(2.0, 2.0, 1.7).translate(hx, hy, zb + 1.6)
        ^ &bx(hx - 3.0, hx + 3.0, hy - 3.0, hy + 3.0, zb + 0.4, zb + 4.0);
    let lid = &cyl(hx, hy, zb + 3.1, 1.1, 0.5, cfg.seg(48)) + &cyl(hx, hy, zb + 3.5, 0.55, 0.7, cfg.seg(48));
    let lugs = [-1.0, 1.0]
        .into_iter()
        .map(|s| bx(hx + s * 2.0 - 0.5, hx + s * 2.0 + 0.5, hy - 0.5, hy + 0.5, zb + 1.2, zb + 2.6))
        .collect::<Vec<_>>();
    // alcove: a raised dais at the back right with an edge beam, a hanging scroll and a vase
    let (ax0, ay0) = (3.0, iy1 - 5.0);
    let dais = bx(ax0, ix1 + 0.1, ay0, iy1 + 0.1, FLOOR - 0.2, Z_IN + 1.6);
    let beam = bx(ax0 - 0.3, ix1 + 0.1, ay0 - 0.3, ay0 + cfg.fdm_min(1.0, 1.2), Z_IN, Z_IN + 1.9);
    // alcove post
    let post = bx(ax0 - 0.3, ax0 + 1.4, ay0 - 0.3, iy1 + 0.1, Z_IN, hw);
    let st = cfg.fdm_min(0.6, 1.0);
    let scx = (ax0 + 1.4 + ix1) / 2.0;
    let scroll = bx(scx - 2.4, scx + 2.4, iy1 - st, iy1 + 0.1, Z_IN + 5.0, Z_IN + 22.0);
    let rr = cfg.fdm_min(0.6, 0.8);
    let rollers = [Z_IN + 5.0, Z_IN + 22.0]
        .into_iter()
        .map(|z| cyl_x(iy1 - rr, z, rr, scx - 3.0, scx + 3.0, cfg.seg(48)))
        .collect::<Vec<_>>();
    let vase = &cone(ax0 + 3.2, ay0 + 2.4, Z_IN + 1.5, 1.2, 0.7, 3.2, cfg.seg(48))
        + &cyl(ax0 + 3.2, ay0 + 2.4, Z_IN + 4.5, 0.8, 0.8, cfg.seg(48));
    let stem = rod(v(ax0 + 3.2, ay0 + 2.4, Z_IN + 5.0), v(ax0 + 3.9, ay0 + 2.0, Z_IN + 8.0), cfg.r_haft(0.45), cfg.seg(24));
    let body = union(
        &[vec![body, floor, frame, ash, kettle, lid], lugs, vec![dais, beam, post, scroll], rollers, vec![vase, stem]].concat(),
    );
    let house = body.translate(CX, CY, 0.0);
    // veranda along the front, on a stone footing (world coordinates from here on)
    let (x0w, x1w, yfw) = (CX - w / 2.0, CX + w / 2.0, CY - d_ / 2.0);
    let vy0 = yfw - 6.0;
    let deck = bx(x0w, x1w, vy0, yfw + 0.1, 0.0, Z_IN);
    let dg = arange(x0w + 2.4, x1w - 0.5, 2.4)
        .into_iter()
        .map(|x| bx(x - g / 2.0, x + g / 2.0, vy0 - 1.0, yfw, Z_IN - 0.3, Z_IN + 1.0))
        .collect::<Vec<_>>();
    let deck = diff(&deck, &dg);
    let nosing = bx(x0w, x1w, vy0 - 0.5, vy0 + 1.2, Z_IN - 1.4, Z_IN);
    let footing = arange(x0w, x1w - 0.5, 6.0)
        .into_iter()
        .map(|xa| bx(xa, (xa + 5.6).min(x1w), vy0 - 0.4, vy0 + 1.0, 0.0, 2.2))
        .collect::<Vec<_>>();
    // garden: raked gravel, stepping-stone path, crawl-entrance step stones, lantern, basin
    let za = cfg.pick(1.0, 1.6);
    let apron = bx(-25.3, 25.3, -25.3, 25.3, 0.0, za);
    let (rp, rw, rd) = (cfg.pick(1.6, 2.4), cfg.pick(0.6, 1.0), cfg.pick(0.4, 0.5));
    let rakes = arange(-24.0, 25.0, rp)
        .into_iter()
        .map(|y| bx(-25.4, 25.4, y - rw / 2.0, y + rw / 2.0, za - rd, za + 1.0))
        .collect::<Vec<_>>();
    // no raking under the house
    let keep = bx(x0w - 0.5, 26.0, vy0 - 1.0, 26.0, -1.0, 5.0);
    let apron = diff(&apron, &[&union(&rakes) - &keep]);
    // crawl entrance center (world y)
    let zcr = CY + -cu;
    // branch to the veranda
    // front stone at the basin
    let stones = vec![
        stone(cfg, -20.5, -21.0, 2.6, 2.1, za + 1.2, &mut rng),
        stone(cfg, -15.8, -16.4, 2.4, 2.0, za + 1.2, &mut rng),
        stone(cfg, -13.6, -10.2, 2.5, 2.1, za + 1.2, &mut rng),
        stone(cfg, -15.4, -4.2, 2.3, 2.0, za + 1.2, &mut rng),
        stone(cfg, -15.0, 2.0, 2.4, 2.1, za + 1.4, &mut rng),
        stone(cfg, -8.6, -20.0, 2.3, 1.9, za + 1.2, &mut rng),
        stone(cfg, -2.4, -21.3, 2.2, 1.9, za + 1.2, &mut rng),
        stone(cfg, -17.3, 15.6, 2.0, 1.8, za + 1.2, &mut rng),
    ];
    // tall shoe stone at the crawl entrance
    let step_hi = bx(x0w - 4.6, x0w + 0.1, zcr - 3.2, zcr + 3.2, 0.0, Z_IN - 1.0);
    let step_lo = stone(cfg, x0w - 8.4, zcr - 0.6, 2.3, 2.5, za + 1.4, &mut rng);
    // step up to the veranda
    let door_step = bx(CX + du - 4.0, CX + du + 4.0, vy0 - 3.8, vy0 - 0.3, 0.0, 3.0);
    let lantern_ = teahouse_lantern(cfg, -21.0, -9.0);
    let basin_ = basin(cfg, -20.6, 19.8);
    let moss = pits(cfg, -25.3, -12.0, 10.0, 25.3, za + 0.01, &mut rng, 0.15);
    let walls_piece = union(
        &[vec![diff(&apron, &[moss]), house, deck, nosing], footing, stones, vec![step_hi, step_lo, door_step, lantern_, basin_]]
            .concat(),
    );
    // roof: tiled hip-and-gable with lifted corners; board grooves in the gable triangles
    let (roof, info) = hip_roof(cfg, w, d_, hw, "tile", Some(7.0), OE, 0.5, 1.5, 1.6, 1.6, None, T, 3.0, Some(2.0), DRESS);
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
    let roof = diff(&roof, &cuts).translate(CX, CY, 0.0);
    let mut pieces = vec![("walls", walls_piece), ("roof", roof)];
    make_room(&mut pieces, "roof", "walls", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Face-local plank shutter of the crawl-through entrance, slid aside on a short rail.
fn shutter(cfg: &Cfg, x0: f64, x1: f64, z0: f64, z1: f64) -> Manifold {
    let y0 = cfg.pick(-1.0, -1.3);
    let panel = bx(x0, x1, y0, 0.05, z0, z1);
    let g = cfg.pick(0.34, 0.6);
    let grooves = arange(x0 + 2.2, x1 - 1.0, 2.2)
        .into_iter()
        .map(|x| bx(x - g / 2.0, x + g / 2.0, y0 - 0.1, y0 + 0.3, z0 - 0.1, z1 + 0.1))
        .collect::<Vec<_>>();
    let batten = bx(x0 + 0.5, x1 - 0.5, y0 - 0.5, y0 + 0.1, z0 + 4.0, z0 + 4.0 + cfg.fdm_min(1.0, 1.2));
    let rail = bx(x0 - 11.0, x1 + 0.5, y0 - 0.6, 0.05, z1 + 0.3, z1 + 1.6);
    union(&[diff(&panel, &grooves), batten, rail])
}

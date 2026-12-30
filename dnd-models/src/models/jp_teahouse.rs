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
//!
//! Detail pass (#2686): an oni has come to tea. It does not fit through the guest entrance, so it sits on the veranda with a
//! bowl far too small for it, its club put aside and its sandals off, as manners ask. The samurai who was there first leaves
//! through the guest entrance on his hands and knees, a finger on his lips.
use crate::geom::{rot, v, V3};
use crate::kits::japan::{basin, pent, pits, stone, teahouse_lantern};
use crate::kits::place::{two_bone, Disc, Local};
use crate::kits::village::{
    arange, bx, cone, cyl, cyl_x, diff, make_room, minmax, on_face, prism, rod, sign, solid, sphere, union, Opening, DRESS, FLOOR,
    T,
};
use crate::kits::village_hip::{gable_outline, hip_roof};
use crate::kits::village_masonry::{lattice_screen, shoji_panel};
use crate::kits::village_walls::walls;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Field, Op, Ring, Sphere};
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
    let guests = [oni(cfg, za), club(cfg, za), sandals(cfg, za), sweets(cfg), samurai(cfg), left_behind(cfg)];
    let guests = guests.iter().map(|ops| sculpted(cfg, ops)).collect::<Vec<_>>();
    let walls_piece = union(
        &[
            vec![diff(&apron, &[moss]), house, deck, nosing],
            footing,
            stones,
            vec![step_hi, step_lo, door_step, lantern_, basin_],
            guests,
        ]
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

// ---------------------------------------------------------------- an oni has come to tea
/// Seat of the oni: on the edge of the veranda, its back against the lattice screen.
const SEAT: V3 = V3([12.6, -10.3, Z_IN]);

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// The oni on the veranda, facing -Y, its feet on the gravel at `za`: about 18 mm from the seat to the tips of its horns. A
/// tea bowl stands on its left palm; the right hand holds the rim with two fingers, the little finger raised.
fn oni(cfg: &Cfg, za: f64) -> Vec<Op> {
    let k = Local::new(SEAT, rot(0.0, 0.0, 0.0), 1.0);
    let finger = cfg.r_feature(0.4);
    let mut o = vec![
        // belly, chest, neck
        add(k.ell([0.0, -0.4, 3.4], [3.3, 2.8, 3.0]), 0.0),
        add(k.cone([0.0, -0.2, 4.0], [0.0, 0.0, 8.0], 2.6, 2.5), 0.5),
        add(k.ell([0.0, 0.0, 8.6], [3.9, 2.4, 2.9]), 0.6),
        add(k.cone([0.0, 0.0, 10.2], [0.0, -1.0, 13.0], 1.9, 1.5), 0.5),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([1.6 * s, -1.6, 9.0], [1.8, 1.1, 1.3]), 0.25));
        // leg, the knee as high as its belly
        let (hip, ankle) = (k.p(1.7 * s, -0.8, 1.9), k.p(2.9 * s, -8.2, za + 0.85 - Z_IN));
        let (knee, _) = two_bone(hip, ankle, 7.0, 7.0, v(0.35 * s, -0.3, 1.0));
        o.push(add(Cone(hip, knee, 1.85, 1.45), 0.3));
        o.push(add(Cone(knee, knee.lerp(ankle, 0.45), 1.3, 1.45), 0.25));
        o.push(add(Cone(knee, ankle, 1.2, 0.95), 0.25));
        // bare foot with three clawed toes
        let f = Local::new(ankle, rot(0.0, 0.0, 8.0 * s), 1.0);
        o.push(add(f.ell([0.0, -1.1, -0.3], [1.3, 2.2, 0.85]), 0.3));
        for x in [-0.9, 0.0, 0.9] {
            o.push(add(f.cone([0.8 * x, -2.2, -0.5], [x, -3.2, -0.5], 0.6, 0.55), 0.12));
            o.push(add(f.cone([x, -3.4, -0.35], [1.05 * x, -4.1, -0.65], cfg.r_feature(0.35), cfg.tip(0.18)), 0.04));
        }
        // the tiger skin round its thigh, with stripes
        o.push(add(Disc::new(hip, hip.lerp(knee, 0.52), 2.2, 2.05), 0.2));
        if !cfg.fdm {
            for t in [0.2, 0.33, 0.46] {
                o.push(sub(Ring(hip.lerp(knee, t), (knee - hip).unit(), 2.17, 0.17), 0.05));
            }
        }
    }
    // the skin round its hips and between its thighs
    o.push(add(k.ell([0.0, -0.4, 1.7], [3.6, 2.9, 2.0]), 0.2));
    o.push(add(k.cone([0.0, -2.0, 1.8], [0.0, -4.2, 1.2], 1.5, 1.0), 0.3));

    // left arm, the palm flat under the bowl
    let (shoulder, wrist) = (k.p(4.2, 0.0, 10.2), k.p(1.6, -4.6, 8.3));
    let (elbow, _) = two_bone(shoulder, wrist, 5.2, 4.9, v(1.0, 0.3, -0.8));
    o.push(add(Sphere(shoulder, 1.75), 0.4));
    o.push(add(Cone(shoulder, elbow, 1.5, 1.15), 0.25));
    o.push(add(Cone(elbow, elbow.lerp(wrist, 0.4), 1.15, 1.25), 0.2));
    o.push(add(Cone(elbow, wrist, 1.05, 0.75), 0.2));
    o.push(add(k.ell([0.2, -5.3, 8.65], [1.6, 1.4, 0.6]), 0.2));
    for d in cfg.choose(vec![-0.9, -0.3, 0.3, 0.9], vec![-0.8, 0.0, 0.8]) {
        o.push(add(k.cone([-0.8, -5.4 + d, 8.6], [-2.0, -5.4 + 1.1 * d, 8.9], finger, finger), 0.06));
    }
    o.push(add(k.cone([0.9, -6.2, 8.6], [0.3, -7.0, 9.1], 0.5, finger), 0.1));

    // the bowl
    o.push(add(k.disc([0.0, -5.4, 9.0], [0.0, -5.4, 10.6], 0.8, 1.3, 0.08), 0.03));
    o.push(sub(k.ell([0.0, -5.4, 10.75], [cfg.pick(0.85, 0.7), cfg.pick(0.85, 0.7), cfg.pick(0.75, 0.5)]), 0.03));

    // right arm, the hand at the rim
    let (shoulder, wrist) = (k.p(-4.2, 0.0, 10.2), k.p(-3.5, -4.3, 10.9));
    let (elbow, _) = two_bone(shoulder, wrist, 5.2, 4.9, v(-1.0, 0.3, -0.7));
    o.push(add(Sphere(shoulder, 1.75), 0.4));
    o.push(add(Cone(shoulder, elbow, 1.5, 1.15), 0.25));
    o.push(add(Cone(elbow, elbow.lerp(wrist, 0.4), 1.15, 1.25), 0.2));
    o.push(add(Cone(elbow, wrist, 1.05, 0.75), 0.2));
    o.push(add(k.ell([-2.8, -5.0, 11.0], [0.95, 1.05, 0.75]), 0.2));
    // thumb and first finger, two bent fingers, the little finger
    o.push(add(k.cone([-2.3, -4.6, 10.7], [-1.2, -4.9, 10.4], 0.48, finger), 0.06));
    o.push(add(k.cone([-2.3, -5.7, 10.9], [-1.2, -5.9, 10.5], 0.48, finger), 0.06));
    o.push(add(k.cone([-2.7, -5.9, 11.1], [-2.0, -6.5, 10.7], 0.48, finger), 0.06));
    o.push(add(k.vine(&[[-3.1, -5.6, 11.2], [-3.3, -6.5, 11.7], [-3.4, -7.0, 12.9]], &[0.48, finger, finger]), 0.06));

    o.extend(oni_head(cfg, &Local::new(k.p(0.0, -1.4, 14.3), rot(8.0, 0.0, 0.0), 1.0)));
    o
}

/// Head of the oni, face toward -y: eyes shut in delight, a broad smile between two tusks.
fn oni_head(cfg: &Cfg, h: &Local) -> Vec<Op> {
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.3], [2.1, 2.1, 2.2]), 0.2),
        add(h.ell([0.0, -0.7, -1.2], [1.8, 1.6, 1.3]), 0.3),
        add(h.ell([0.0, -2.1, -0.1], [0.75, 0.7, 0.55]), 0.12),
        sub(h.vine(&[[-1.25, -1.8, -1.0], [-0.6, -2.3, -1.5], [0.6, -2.3, -1.5], [1.25, -1.8, -1.0]], &[cfg.pick(0.18, 0.25); 4]), 0.04),
    ];
    // curls, all but the face
    for (el, n) in [(8.0_f64, 7), (42.0, 6), (76.0, 3)] {
        let e = el.to_radians();
        for i in 0..n {
            let a = (-105.0 + 210.0 * i as f64 / (n - 1) as f64).to_radians();
            let c = [2.05 * e.cos() * a.sin(), 0.2 + 2.0 * e.cos() * a.cos(), 0.6 + 2.0 * e.sin()];
            o.push(add(h.sphere(c, 0.8), 0.06));
        }
    }
    for s in [-1.0, 1.0] {
        // cheek, closed eye, high brow
        o.push(add(h.sphere([1.15 * s, -1.45, -0.45], 0.7), 0.15));
        o.push(add(h.sphere([0.85 * s, -1.6, 0.5], 0.52), 0.08));
        if !cfg.fdm {
            // lids closed in an upward curve
            o.push(sub(h.vine(&[[0.45 * s, -1.98, 0.36], [0.87 * s, -2.12, 0.62], [1.27 * s, -1.85, 0.36]], &[0.13; 3]), 0.03));
        }
        o.push(add(h.cone([0.45 * s, -1.85, 1.35], [1.45 * s, -1.5, 1.45], 0.42, cfg.r_feature(0.32)), 0.08));
        // tusk, ear, horn
        o.push(add(h.cone([0.85 * s, -2.0, -1.65], [0.95 * s, -2.3, -0.65], cfg.r_feature(0.32), cfg.tip(0.16)), 0.04));
        o.push(add(h.cone([1.9 * s, 0.0, 0.0], [3.0 * s, 0.4, 0.6], 0.65, cfg.r_feature(0.3)), 0.1));
        o.push(add(
            h.vine(&[[1.0 * s, -0.7, 1.9], [1.5 * s, -1.0, 3.0], [1.4 * s, -1.2, 4.1]], &[0.7, 0.5, cfg.r_feature(0.22)]),
            0.08,
        ));
    }
    o
}

/// The studded club, head down on the gravel, leaning against the right-hand wall at its front corner.
fn club(cfg: &Cfg, za: f64) -> Vec<Op> {
    let (a, b) = (v(22.6, -8.6, za + 0.3), v(20.6, -5.2, za + 16.0));
    let axis = (b - a).unit();
    let neck = a.lerp(b, 0.6);
    let mut o = vec![
        add(Disc::new(a, neck, 1.9, 1.2), 0.0),
        add(Cone(neck, b, 0.7, 0.65), 0.15),
        add(Sphere(b, 0.95), 0.08),
    ];
    let u = v(1.0, 0.0, 0.0).perp(axis);
    let w = axis.cross(u);
    for (i, t) in [0.13, 0.27, 0.41, 0.54].into_iter().enumerate() {
        let r = 1.9 - 0.7 * t / 0.6;
        for j in 0..6 {
            let g = (60.0 * j as f64 + 30.0 * (i % 2) as f64).to_radians();
            let out = u * g.cos() + w * g.sin();
            let c = a.lerp(b, t) + out * (r - 0.05);
            o.push(add(Cone(c, c + out * 0.35, 0.45, cfg.r_feature(0.22)), 0.04));
        }
    }
    o
}

/// The oni's straw sandals beside the step, side by side, their toes toward the garden.
fn sandals(cfg: &Cfg, za: f64) -> Vec<Op> {
    let strap = cfg.r_feature(0.3);
    let mut o = Vec::new();
    for x in [4.9, 6.95] {
        let k = Local::new(v(x, -16.5, za), rot(0.0, 0.0, 0.0), 1.0);
        o.push(add(k.ell([0.0, -0.9, 0.0], [1.0, 1.8, 0.75]), 0.0));
        o.push(add(k.ell([0.0, 0.9, 0.0], [0.9, 1.7, 0.75]), 0.3));
        if !cfg.fdm {
            for y in [-2.0, -1.3, 1.3, 2.0] {
                o.push(sub(k.cone([-1.2, y, 0.72], [1.2, y, 0.72], 0.14, 0.14), 0.03));
            }
        }
        for s in [-1.0, 1.0] {
            o.push(add(k.vine(&[[0.75 * s, 0.7, 0.3], [0.5 * s, -0.4, 0.95], [0.0, -1.5, 0.6]], &[strap; 3]), 0.05));
        }
    }
    // the rims of the two soles touch
    o.push(add(Cone(v(4.9, -16.7, za - 0.2), v(6.95, -16.7, za - 0.2), 0.4, 0.4), 0.05));
    o
}

/// A dish with three sweets on the veranda, on the oni's left.
fn sweets(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(18.4, -11.6, Z_IN), rot(0.0, 0.0, 0.0), 1.0);
    let mut o = vec![add(k.disc([0.0, 0.0, -0.3], [0.0, 0.0, 0.6], 1.2, 1.45, 0.1), 0.0)];
    for (x, y) in [(-0.55, -0.35), (0.55, -0.35), (0.0, 0.55)] {
        o.push(add(k.sphere([x, y, 0.95], cfg.pick(0.6, 0.65)), 0.04));
    }
    o
}

/// The samurai in the guest entrance, on his knees and one hand, facing -X. His knees are on the mats, his right hand is on
/// the shoe stone; he looks round to his left, toward the front, with a finger on his lips.
fn samurai(cfg: &Cfg) -> Vec<Op> {
    // x to his left, z from the ground
    let k = Local::new(v(-5.0, CY + 5.0, 0.0), rot(0.0, 0.0, -90.0), 1.0);
    let finger = cfg.r_feature(0.34);
    let mut o = vec![
        add(k.ell([0.0, 0.8, 11.9], [2.3, 2.2, 2.0]), 0.0),
        add(k.cone([0.0, 0.5, 11.9], [0.0, -6.0, 11.2], 1.9, 1.9), 0.4),
        add(k.ell([0.0, -7.0, 11.0], [2.8, 2.4, 1.9]), 0.4),
        // sash with its knot on the back
        add(k.disc([0.0, -0.7, 11.8], [0.0, -2.2, 11.6], 2.25, 2.2, 0.15), 0.06),
        add(k.ell([0.0, -1.4, 13.9], [1.1, 0.8, 0.6]), 0.1),
        // neck
        add(k.cone([0.0, -8.2, 11.4], [0.0, -10.2, 12.2], 1.05, 0.95), 0.3),
    ];
    for s in [-1.0, 1.0] {
        // wide trousers: thigh and shin, the sole of a sock behind them
        let (hip, knee, ankle) = ([1.2 * s, 0.9, 11.4], [1.5 * s, 0.0, 5.7], [1.4 * s, 4.9, 5.4]);
        o.push(add(k.cone(hip, knee, 1.7, 1.45), 0.3));
        o.push(add(k.cone(knee, ankle, 1.4, 1.35), 0.3));
        o.push(add(k.cone([1.4 * s, 5.4, 5.3], [1.2 * s, 7.3, 5.1], 0.8, 0.7), 0.1));
        if !cfg.fdm {
            for x in [0.7, 1.5, 2.3] {
                o.push(sub(k.cone([x * s, -1.2, 10.4], [x * s, -1.5, 6.2], 0.16, 0.16), 0.06));
            }
        }
        // stiff wing of the vest over the shoulder
        o.push(add(k.ell_r([3.1 * s, -7.4, 12.3], [1.9, 1.7, cfg.pick(0.45, 0.6)], rot(0.0, -12.0 * s, 0.0)), 0.12));
    }

    // right arm, down to the shoe stone
    let (shoulder, wrist) = (k.p(-2.6, -7.8, 11.0), k.p(-2.3, -7.6, 4.5));
    let (elbow, _) = two_bone(shoulder, wrist, 4.3, 4.1, v(-1.0, 0.0, 0.0));
    o.push(add(Cone(shoulder, elbow, 1.3, 1.1), 0.25));
    o.push(add(Cone(elbow, elbow.lerp(wrist, 0.6), 1.05, 1.2), 0.15));
    o.push(add(Cone(elbow, wrist, 0.65, 0.6), 0.1));
    o.push(add(k.ell([-2.3, -8.0, 3.9], [0.95, 0.9, 0.55]), 0.15));
    for d in cfg.choose(vec![-0.75, -0.25, 0.25, 0.75], vec![-0.65, 0.0, 0.65]) {
        o.push(add(k.cone([-2.3 + d, -8.5, 3.8], [-2.3 + 1.3 * d, -9.4, 3.75], finger, finger), 0.05));
    }

    // left arm, the finger on his lips
    let (shoulder, wrist) = (k.p(2.6, -7.8, 11.0), k.p(2.6, -12.0, 9.1));
    let (elbow, _) = two_bone(shoulder, wrist, 4.3, 4.1, v(1.0, 0.2, -1.0));
    o.push(add(Cone(shoulder, elbow, 1.3, 1.1), 0.25));
    o.push(add(Cone(elbow, elbow.lerp(wrist, 0.6), 1.05, 1.2), 0.15));
    o.push(add(Cone(elbow, wrist, 0.65, 0.6), 0.1));
    let h = Local::new(k.p(0.0, -10.6, 12.6), rot(0.0, 0.0, -50.0), 1.0);
    let fist = h.p(0.1, -2.55, -2.5);
    o.push(add(Cone(wrist, fist, 0.6, 0.8), 0.12));
    o.push(add(Sphere(fist, 0.9), 0.1));
    o.push(add(Cone(fist, h.p(0.0, -2.05, -0.55), 0.45, finger), 0.05));

    // head: shaved pate, topknot, wide eyes
    o.extend([
        add(h.ell([0.0, 0.0, 0.0], [1.65, 1.8, 1.95]), 0.15),
        add(h.ell([0.0, -0.5, -1.1], [1.15, 1.2, 1.0]), 0.25),
        add(h.cone([0.0, -1.7, 0.3], [0.0, -2.05, -0.25], 0.32, 0.42), 0.08),
        add(h.ell([0.0, 0.6, -0.1], [1.9, 1.6, 1.75]), 0.05),
        add(h.vine(&[[0.0, 1.5, 1.0], [0.0, 1.1, 2.2], [0.0, -0.5, 2.15]], &[0.6, 0.55, 0.5]), 0.08),
    ]);
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([1.65 * s, -0.15, -0.2], [0.4, 0.45, 0.65]), 0.06));
        o.push(add(h.sphere([0.68 * s, -1.4, 0.3], cfg.pick(0.45, 0.52)), 0.04));
        if !cfg.fdm {
            o.push(sub(h.sphere([0.7 * s, -1.88, 0.3], 0.17), 0.02));
        }
        o.push(add(h.cone([0.35 * s, -1.6, 1.15], [1.15 * s, -1.25, 0.95], finger, finger), 0.05));
    }
    o
}

/// What the samurai has left at the hearth: a cushion and a bowl on its side.
fn left_behind(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(4.6, 5.8, Z_IN), rot(0.0, 0.0, 14.0), 1.0);
    let mut o = vec![add(k.ell([0.0, 0.0, 0.3], [1.9, 1.9, 0.85]), 0.0)];
    for (x, y) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        o.push(add(k.cone([0.7 * x, 0.7 * y, 0.3], [1.7 * x, 1.7 * y, 0.25], 0.7, 0.45), 0.2));
    }
    // the bowl leans on the cushion, its mouth toward the door
    let wide = cfg.pick(0.85, 0.7);
    o.push(add(k.disc([-1.6, -0.6, 0.85], [-2.9, -1.1, 0.8], 0.75, 1.2, 0.08), 0.03));
    o.push(sub(k.ell_r([-3.0, -1.14, 0.8], [0.6, wide, wide], rot(0.0, 0.0, 21.0)), 0.03));
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    fn bodies(m: &Manifold) -> usize {
        m.status().unwrap();
        m.decompose().iter().filter(|b| b.volume() > 0.01).count()
    }

    /// Each part is one body that reaches into what it stands on and stays on the plot; the oni stays outside the
    /// house and below the eave, the samurai fits the guest entrance, and none of them touch each other.
    #[test]
    fn the_guests_have_room() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let za = cfg.pick(1.0, 1.6);
            let parts = [
                ("oni", oni(cfg, za), za),
                ("club", club(cfg, za), za),
                ("sandals", sandals(cfg, za), za),
                ("sweets", sweets(cfg), Z_IN),
                ("samurai", samurai(cfg), Z_IN - 1.0),
                ("cushion", left_behind(cfg), Z_IN),
            ]
            .map(|(name, ops, ground)| (name, sculpted(cfg, &ops), ground));
            for (i, (name, m, ground)) in parts.iter().enumerate() {
                assert_eq!(bodies(m), 1, "{name}, fdm {fdm}");
                let b = bounds(m);
                assert!(b[2] < ground - 0.05 && b[2] > 0.1, "{name} {b:?}, fdm {fdm}");
                assert!(b[0] > -25.0 && b[1] > -25.0 && b[3] < 25.3 && b[4] < 25.0, "{name} {b:?}, fdm {fdm}");
                for (other, n, _) in &parts[i + 1..] {
                    assert!((m ^ n).is_empty(), "{name} and {other}, fdm {fdm}");
                }
            }
            let b = bounds(&parts[0].1);
            assert!(b[4] < CY - D / 2.0 - 0.2 && b[5] < 30.0, "oni {b:?}, fdm {fdm}");
            // the samurai inside the wall
            let x = CX - W / 2.0;
            let b = bounds(&(&parts[4].1 ^ &bx(x, x + T, 0.0, 20.0, 0.0, 30.0)));
            assert!(b[1] > 5.5 && b[4] < 14.5 && b[2] > Z_IN && b[5] < Z_IN + 12.0, "samurai {b:?}, fdm {fdm}");
        }
    }
}

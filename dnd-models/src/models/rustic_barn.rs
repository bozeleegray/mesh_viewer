//! Large plank barn: board-and-batten walls on a stone plinth, double cart doors in the long front
//! wall (one leaf open), a hayloft over the east half reached by a ladder, a hayloft door in the east
//! gable end with a hoist beam and pulley above it, and a steep shingled roof with a ridge cupola.
//! Three pieces: walls, loft floor (drops onto corbels and the summer beam) and roof.
//!
//! Detail pass (#2830): the cow has climbed the hayloft ladder and eats the hay off the loft, the hen's nest first. The hen
//! sits on the bare boards beside her eggs, wings up. Below, the milkmaid has not let that disturb her and milks on: one teat
//! into the pail, the other into the mouth of the barn cat.
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::cog::hen;
use crate::kits::folk::{Clip, Local, grip, hoop, kerchief_head, plait, shoe, sleeved, two_bone};
use crate::kits::place::Disc;
use crate::kits::rustic_village::{door, hay_bale, hoist, win};
use crate::kits::village::{
    CLEAR, FLOOR, G, Opening, T, arange, bx, cyl, cyl_y, diff, face_ops, hull, on_face, rod, solid, sphere, union,
};
use crate::kits::village_walls::{
    door_leaf, face_len, floorboards, gable_roof, grow, opening_cut, opening_dress, planks, shell, stone_texture,
};
use crate::rng::Rng;
use crate::sdf::{Cone, Field, Op, Sphere, add, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Top of the loft floor.
const LOFT: f64 = 38.0;
/// Thickness of the loft floor.
const SLAB: f64 = 2.4;
/// +X face of the summer beam under the loft's open edge.
const EDGE: f64 = -4.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 148;
    let mut rng = Rng::new(seed as u64);
    // 62.2 x 54.2; the hoist end leaves room for the hoist beam
    let (w, d) = (3.0 * G - 14.0, 3.0 * G - 22.0);
    let hw = 54.0;
    let plinth = 7.0;
    let (lz, lt, xl) = (LOFT, SLAB, EDGE);
    let (cart_u, cart_w, cart_h) = (10.0, 22.0, 32.0);
    let faces = vec![
        (
            "front",
            vec![
                Opening { kind: "door", u: cart_u, z0: FLOOR, w: cart_w, h: cart_h, leaf: "", ..Default::default() },
                win(-24.0, 16.0, 6.0, 8.0, false),
            ],
        ),
        ("back", vec![door(14.0, 12.0, 31.0, Some("right")), win(-12.0, 16.0, 6.0, 8.0, false)]),
        (
            "right",
            vec![
                win(-11.0, 15.0, 7.0, 9.0, true),
                win(11.0, 15.0, 7.0, 9.0, true),
                Opening { kind: "round", u: 0.0, z0: 42.0, w: 7.0, h: 7.0, ..Default::default() },
            ],
        ),
        (
            "left",
            vec![
                Opening { kind: "door", u: 0.0, z0: lz + 0.5, w: 12.0, h: 13.0, leaf: "both", ..Default::default() },
                win(-14.0, 15.0, 6.0, 8.0, false),
            ],
        ),
    ];
    let body = bb_walls(cfg, w, d, hw, &faces, &mut rng, plinth);
    let body = &body - &floorboards(w, d, FLOOR, 2.4, 3.2);
    let body = &body + &on_face(&cart_doors(cfg, cart_u, cart_w, cart_h), "front", w, d);
    // loft supports: corbels on the three walls round the loft, a summer beam on two posts with knee braces
    let zu = lz - lt;
    let xi = -w / 2.0 + T;
    let yi = d / 2.0 - T;
    let sup = vec![
        corbel_x(xi - 0.1, xl, -yi, 1.0, zu, 1.8),
        corbel_x(xi - 0.1, xl, yi, -1.0, zu, 1.8),
        hull(&[bx(xi - 0.1, xi, -yi, yi, zu - 1.8, zu), bx(xi, xi + 1.8, -yi, yi, zu - 0.01, zu)]),
    ];
    let beam = bx(xl - 3.0, xl, -yi - 0.1, yi + 0.1, zu - 2.6, zu);
    // toe board: stops the loft sliding off its supports
    let lip = bx(xl - 1.2, xl, -yi - 0.1, yi + 0.1, zu - 0.01, lz - 1.0);
    let mut posts = Vec::new();
    let mut knees = Vec::new();
    for y in [-12.0, 12.0] {
        posts.push(bx(xl - 2.6, xl - 0.4, y - 1.1, y + 1.1, FLOOR - 0.3, zu - 2.5));
        for s in [-1.0, 1.0] {
            knees.push(hull(&[
                bx(xl - 2.4, xl - 0.6, y - 0.01, y + 0.01, zu - 9.0, zu - 2.5),
                bx(xl - 2.4, xl - 0.6, y.min(y + s * 6.5), y.max(y + s * 6.5), zu - 2.61, zu - 2.5),
            ]));
        }
    }
    // two stall partitions and a manger against the back wall at the far end from the loft
    let pt = cfg.fdm_min(1.0, 1.2);
    let mut stalls = Vec::new();
    for x in [13.0, 23.0] {
        stalls.push(
            &planks(-6.0, 0.0, FLOOR, FLOOR + 15.0, 0.0, pt, true, 2.6, 0.3).rotate(0.0, 0.0, 90.0).translate(
                x + pt / 2.0,
                yi - 0.1 + 0.0,
                0.0,
            ) ^ &bx(x - 1.0, x + 1.0, yi - 15.0, yi + 0.1, 0.0, 30.0),
        );
        stalls.push(bx(x - 0.8, x + 0.8, yi - 15.5, yi - 14.0, FLOOR - 0.3, FLOOR + 17.0));
    }
    let tw = cfg.fdm_min(0.9, 1.2);
    let manger = diff(
        &bx(9.0, w / 2.0 - T + 0.1, yi - 5.0, yi + 0.1, FLOOR + 6.0, FLOOR + 11.0),
        &[bx(9.0 + tw, w / 2.0 - T - tw, yi - 5.0 + tw, yi - tw, FLOOR + 7.5, FLOOR + 12.0)],
    );
    let mslope = hull(&[
        bx(9.0, w / 2.0 - T + 0.1, yi - 0.1, yi + 0.1, FLOOR + 1.0, FLOOR + 6.0),
        bx(9.0, w / 2.0 - T + 0.1, yi - 5.0, yi + 0.1, FLOOR + 5.99, FLOOR + 6.0),
    ]);
    let walls_piece = union(&[vec![body, beam, lip, manger, mslope], sup, posts, knees, ladder(cfg), stalls, milking(cfg)].concat());
    // loft floor piece: planks, a stack of bales and a loose hay heap by the hayloft door
    let (lx0, lx1) = (xi + CLEAR, xl - 1.2 - CLEAR);
    let ly = yi - CLEAR;
    let loft = bx(lx0, lx1, -ly, ly, zu, lz);
    let loft = diff(
        &loft,
        &arange(-ly + 3.0, ly - 1.5, 3.0)
            .into_iter()
            .map(|y| bx(lx0 - 1.0, lx1 + 1.0, y - 0.17, y + 0.17, lz - 0.3, lz + 1.0))
            .collect::<Vec<_>>(),
    );
    let mut rng_h = Rng::new((seed + 7) as u64);
    let mut bales = Vec::new();
    let (bl, bwid, bh) = (8.0, 4.4, 3.6);
    for V3([x, y, z]) in [
        v(-21.0, 16.0, 0.0),
        v(-21.0, 20.5, 0.0),
        v(-12.5, 20.5, 0.0),
        v(-12.5, 16.0, 0.0),
        v(-21.0, 18.25, 1.0),
        v(-12.5, 18.25, 1.0),
        v(-16.75, 18.25, 2.0),
    ] {
        bales.push(hay_bale(cfg, x, y, lz - 0.2 + z * (bh - 0.3), bl, bwid, bh, &mut rng_h, true));
    }
    for [x, y] in [[-22.0, -17.0], [-22.0, -21.5]] {
        bales.push(hay_bale(cfg, x, y, lz - 0.2, bwid, bl, bh, &mut rng_h, false));
    }
    let heap = sphere(1.0, cfg.seg(48)).scale(5.5, 7.5, 3.2).translate(-21.0, -3.0, lz - 0.6);
    let heap = &heap ^ &bx(-40.0, 40.0, -40.0, 40.0, lz - 0.2, 60.0);
    // lumpy surface: small flattened tufts on the heap (no thin slits)
    let mut lumps = Vec::new();
    for _ in 0..14 {
        let a = rng_h.uniform(0.0, 2.0 * PI);
        let r = rng_h.uniform(0.1, 0.75);
        let (cx, cy) = (-21.0 + 5.5 * r * a.cos(), -3.0 + 7.5 * r * a.sin());
        let cz = lz - 0.6 + 3.2 * (1.0 - r * r).max(0.0).sqrt() - 0.6;
        lumps.push(sphere(1.0, cfg.seg(24)).scale(rng_h.uniform(1.4, 2.2), rng_h.uniform(1.4, 2.2), 1.0).translate(cx, cy, cz));
    }
    let heap = &union(&[vec![heap.clone()], lumps].concat()) ^ &bx(-40.0, 40.0, -40.0, 40.0, lz - 0.2, 60.0);
    let loft = union(&[vec![loft.clone(), heap], bales, robbed_nest(cfg)].concat());
    // roof: steep shingles, plank gables, ridge cupola, hoist beam out of the hayloft gable over the hayloft door
    let mut rng_r = Rng::new((seed + 1) as u64);
    let (roof, info) = gable_roof(cfg, w, d, hw, &mut rng_r, 50.0, "shingle", 2.6, 2.0, 2.4, "plank", None, None, 3.0, None);
    let roof = union(&[roof.clone(), hoist(cfg, -w / 2.0, hw + 13.0), cupola(6.0, info.ridge_top)]);
    // modelled with the hayloft at -X, then mirrored so the hayloft gable faces east (+X), the end the
    // four-view sheet shows; Manifold.mirror keeps the winding consistent
    let pieces = [("walls", walls_piece), ("loft", loft), ("roof", roof)];
    let pieces = pieces.into_iter().map(|(k, m)| (k, m.mirror([1.0, 0.0, 0.0]))).collect();
    Ok(Built { pieces, info: Vec::new() })
}

/// Ladder from the threshing floor up to the loft edge.
fn ladder(cfg: &Cfg) -> Vec<Manifold> {
    let (lz, zu, xl) = (LOFT, LOFT - SLAB, EDGE);
    let mut lad = Vec::new();
    let (ya, yb) = (-4.0, 4.0);
    let (xb0, xt0) = (xl + 9.0, xl + 0.2);
    let rr = cfg.r_haft(0.6);
    for y in [ya, yb] {
        lad.push(rod(v(xb0, y, FLOOR - 0.2), v(xt0, y, lz + 1.5), rr, cfg.seg(24)));
    }
    for k in 1..12 {
        let f = k as f64 / 12.0;
        let zz = FLOOR + f * (lz + 1.5 - FLOOR);
        if zz > zu - 2.8 && zz < lz {
            continue;
        }
        let xx = xb0 + f * (xt0 - xb0);
        lad.push(rod(v(xx, ya, zz), v(xx, yb, zz), cfg.r_haft(0.45), cfg.seg(24)));
    }
    lad
}

/// Board-and-batten cladding: vertical battens proud of the boards, corner boards and a drip
/// board over the stone plinth. Battens stop short of the openings' frames.
fn batten_texture(cfg: &Cfg, l: f64, z0: f64, z1: f64, cuts: &[Manifold], rng: &mut Rng) -> Manifold {
    let bw = cfg.fdm_min(1.0, 1.2);
    let mut parts = Vec::new();
    let mut x = -l / 2.0 + 2.6 + rng.uniform(0.0, 0.6);
    while x < l / 2.0 - 2.6 {
        parts.push(bx(x - bw / 2.0, x + bw / 2.0, -0.55, 0.3, z0 + 1.4, z1));
        x += rng.uniform(3.3, 3.7);
    }
    parts.extend([bx(-l / 2.0 - 0.6, -l / 2.0 + 2.0, -0.8, 0.3, z0, z1), bx(l / 2.0 - 2.0, l / 2.0 + 0.6, -0.8, 0.3, z0, z1)]);
    let drip = bx(-l / 2.0 - 0.6, l / 2.0 + 0.6, -0.9, 0.3, z0, z0 + 1.4);
    let out = diff(&union(&parts), &grow(cuts, 1.6));
    union(&[out, diff(&drip, cuts)])
}

/// Wall shell like vkit.walls(), clad in board-and-batten over a stone plinth.
fn bb_walls(cfg: &Cfg, w: f64, d: f64, hw: f64, faces: &[(&'static str, Vec<Opening>)], rng: &mut Rng, plinth: f64) -> Manifold {
    let s = shell(w, d, hw, 2.4, 2.0, 0.0);
    let mut cuts = Vec::new();
    let mut adds = Vec::new();
    for (i, face) in ["front", "right", "back", "left"].into_iter().enumerate() {
        let ops = face_ops(faces, face).to_vec();
        let l = face_len(face, w, d);
        let lc = ops.iter().copied().map(|o| opening_cut(cfg, &o, 2.4)).collect::<Vec<_>>();
        let tex = vec![
            stone_texture(l, 0.0, plinth, rng, (i % 2) as i64, [3.0, 3.8], [4.0, 7.5], 0.35, [0.3, 0.6], false, 0.0),
            batten_texture(cfg, l, plinth, hw, &lc, rng),
        ];
        adds.push(on_face(&diff(&union(&tex), &lc), face, w, d));
        adds.extend(ops.iter().copied().map(|o| on_face(&opening_dress(cfg, &o, "plank", 2.4), face, w, d)));
        cuts.extend(lc.iter().map(|c| on_face(c, face, w, d)));
    }
    union(&[vec![diff(&s, &cuts)], adds].concat())
}

/// Double cart doors in face-local coords: the left leaf swung open flat against the wall, the
/// right leaf shut in the opening (set 0.6 mm back from the face) with ledges and a diagonal brace.
fn cart_doors(cfg: &Cfg, u: f64, w: f64, h: f64) -> Manifold {
    let lw = w / 2.0;
    let x1 = u - w / 2.0 - 1.9;
    let open_leaf = door_leaf(cfg, x1 - lw, x1, FLOOR, FLOOR + h);
    // shut leaf, hung on the right-hand jamb
    let (xa, xb) = (u + 0.3, u + w / 2.0 + 0.05);
    let shut = planks(xa, xb, FLOOR, FLOOR + h, 0.6, T, true, cfg.pick(2.6, 2.8), 0.3);
    let yb = cfg.pick(0.0, -0.3);
    let ledges = [FLOOR + 3.0, FLOOR + h - 4.6].into_iter().map(|z| bx(xa, xb, yb, 0.7, z, z + 1.6)).collect::<Vec<_>>();
    let (za, zb) = (FLOOR + 4.6, FLOOR + h - 4.6);
    let l = (xb - xa - 1.0).hypot(zb - za);
    let ang = (zb - za).atan2(xb - xa - 1.0).to_degrees();
    let brace =
        &bx(0.0, l, yb, 0.7, -0.8, 0.8).rotate(0.0, -ang, 0.0).translate(xa + 0.5, 0.0, za) ^ &bx(xa, xb, -2.0, 2.0, za, zb);
    let hinges = [FLOOR + 3.0, FLOOR + h - 4.6]
        .into_iter()
        .map(|z| bx(xb - 6.0, xb + 1.6, yb - 0.4, 0.7, z + 0.3, z + 1.3))
        .collect::<Vec<_>>();
    let handle = cyl_y(xa + 1.6, FLOOR + h / 2.0, 0.8, yb - 0.6, 0.7, 16);
    union(&[vec![open_leaf, shut, brace, handle], ledges, hinges].concat())
}

/// 45-degree ledge along X on the inner face of a wall at y = y_wall; s = +1 if the room is at +Y.
fn corbel_x(x0: f64, x1: f64, y_wall: f64, s: f64, z_top: f64, depth: f64) -> Manifold {
    let a = bx(x0, x1, y_wall.min(y_wall - s * 0.1), y_wall.max(y_wall - s * 0.1), z_top - depth, z_top);
    let b = bx(x0, x1, y_wall.min(y_wall + s * depth), y_wall.max(y_wall + s * depth), z_top - 0.01, z_top);
    hull(&[a, b])
}

/// Louvred ventilator on the ridge with a small 50-degree pyramid roof.
fn cupola(x: f64, r_top: f64) -> Manifold {
    let s = 4.5;
    let z0 = r_top - 3.0;
    let zt = r_top + 7.0;
    let body = bx(x - s, x + s, -s, s, z0, zt);
    let mut louv = Vec::new();
    for zz in arange(r_top + 1.8, zt - 1.0, 1.5) {
        louv.extend([
            bx(x - s + 1.4, x + s - 1.4, -s - 1.0, -s + 0.4, zz, zz + 0.5),
            bx(x - s + 1.4, x + s - 1.4, s - 0.4, s + 1.0, zz, zz + 0.5),
            bx(x - s - 1.0, x - s + 0.4, -s + 1.4, s - 1.4, zz, zz + 0.5),
            bx(x + s - 0.4, x + s + 1.0, -s + 1.4, s - 1.4, zz, zz + 0.5),
        ]);
    }
    let body = diff(&body, &louv);
    let eave = s + 1.2;
    let pyr = hull(&[
        bx(x - eave, x + eave, -eave, eave, zt, zt + 0.9),
        bx(x - 0.3, x + 0.3, -0.3, 0.3, zt + 0.9 + eave * 1.19, zt + 1.0 + eave * 1.19),
    ]);
    let finial = &cyl(x, 0.0, zt + eave * 1.19, 0.6, 4.0, 16) + &sphere(1.0, 16).translate(x, 0.0, zt + eave * 1.19 + 4.0);
    union(&[body, pyr, finial])
}

// ---------------------------------------------------------------- the cow on the ladder

/// The milkmaid's seat over the floor.
const SEAT: f64 = 4.2;
/// The teats in her hands, front and rear, in the cow's frame: root and tip.
const TEATS: [[[f64; 3]; 2]; 2] = [[[1.4, 9.8, 10.4], [1.4, 9.6, 7.2]], [[1.4, 12.2, 10.4], [1.4, 12.2, 7.2]]];
/// The cat's open mouth, in its frame.
const GULLET: [f64; 3] = [0.0, -1.75, 5.1];

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.11), 0.6))
}

/// Everything on the threshing floor.
fn milking(cfg: &Cfg) -> Vec<Manifold> {
    [cow(cfg), milkmaid(cfg), pail(cfg), cat(cfg)].iter().map(|o| sculpted(cfg, o)).collect()
}

/// The cow's frame: she faces the ladder (-X). Local y is the barn's x, local +x her side toward the cart doors, z = 0 the floor.
fn cow_place() -> Local {
    Local::new(v(0.0, 0.0, FLOOR), rot(0.0, 0.0, -90.0), 1.0)
}

/// The milkmaid's frame, on her stool between the cart doors and the ladder, facing the udder; z = 0 is the seat.
fn maid_place() -> Local {
    Local::new(v(5.6, -8.9, FLOOR + SEAT), rot(0.0, 0.0, 144.6), 1.0)
}

/// The cat's frame: it faces the rear teat.
fn cat_place() -> Local {
    Local::new(v(14.2, -8.6, FLOOR), rot(0.0, 0.0, 195.5), 1.0)
}

/// Middle of the upper side of rung k of the ladder, in the cow's frame.
fn rung(cfg: &Cfg, k: usize) -> [f64; 2] {
    let f = k as f64 / 12.0;
    let (foot, head) = (EDGE + 9.0, EDGE + 0.2);
    [foot + f * (head - foot), f * (LOFT + 1.5 - FLOOR) + cfg.r_haft(0.45)]
}

/// The cow, upright on her hind legs, 42 mm to the tips of her horns: front hooves on two rungs, muzzle over the edge of the loft.
fn cow(cfg: &Cfg) -> Vec<Op> {
    let k = cow_place();
    let mut o = vec![
        // rump, belly, chest
        add(k.cone([0.0, 15.8, 15.2], [0.0, 12.4, 21.2], 4.6, 5.5), 0.0),
        add(k.cone([0.0, 12.4, 21.2], [0.0, 9.2, 27.2], 5.5, 4.8), 0.8),
        // backbone and withers
        add(k.vine(&[[0.0, 19.2, 17.6], [0.0, 17.1, 23.9], [0.0, 13.3, 29.7], [0.0, 10.4, 32.4]], &[0.9, 0.7, 0.8, 1.0]), 0.9),
        // neck and dewlap
        add(k.cone([0.0, 8.6, 29.4], [0.0, 4.9, 36.2], 3.7, 2.3), 1.2),
        add(k.cone([0.0, 4.6, 26.4], [0.0, 3.6, 33.2], 1.0, 0.8), 1.2),
        // udder
        add(k.ell([0.0, 11.2, 12.9], [3.2, 3.2, 3.0]), 0.5),
        // tail, its tuft against the hock
        add(k.vine(&[[0.0, 19.2, 17.0], [0.6, 21.5, 14.6], [1.8, 21.5, 10.4], [2.9, 20.0, 6.6]], &[0.9, 0.62, 0.56, 0.6]), 0.3),
        add(k.cone([2.7, 20.3, 7.4], [3.3, 19.6, 4.6], 0.95, 0.55), 0.2),
    ];
    // patches in the coat stand a little proud of it
    let rise = cfg.pick(0.18, 0.3);
    for (c, r) in [([5.2, 13.4, 22.4], 3.3), ([3.8, 16.6, 15.8], 2.3), ([-4.6, 9.4, 27.6], 3.0), ([-4.6, 15.4, 18.4], 3.2)] {
        for (a, b, ra, rb) in [([0.0, 15.8, 15.2], [0.0, 12.4, 21.2], 4.6, 5.5), ([0.0, 12.4, 21.2], [0.0, 9.2, 27.2], 5.5, 4.8)] {
            let blob = k.ell_r(c, [r, 0.8 * r, 1.15 * r], rot(30.0, 0.0, 0.0));
            o.push(add(Clip(k.cone(a, b, ra + rise, rb + rise), blob, 0.12), 0.04));
        }
    }
    let cleft = cfg.pick(0.16, 0.24);
    let hoof = |o: &mut Vec<Op>, fetlock: V3, sole: V3| {
        let d = (sole - fetlock).unit();
        o.push(add(hoop(fetlock + d * 0.3, d, 0.95, cfg.pick(0.32, 0.45)), 0.12));
        o.push(add(Disc::new(fetlock + d * 0.3, sole, 1.05, 1.45), 0.06));
        // cloven at the toes
        let toes = k.dir(0.0, -1.0, 0.0).perp(d).unit();
        o.push(sub(Cone(fetlock + d * 0.9 + toes * 1.25, sole + d * 0.2 + toes * 1.5, cleft, cleft), 0.04));
    };
    for s in [-1.0, 1.0] {
        // hip bone, haunch, shank, hind hoof
        o.push(add(k.sphere([2.9 * s, 17.7, 18.2], 1.3), 0.9));
        let [hip, knee, hock, fetlock] = [[2.6 * s, 16.4, 14.2], [3.1 * s, 14.9, 9.8], [3.3 * s, 18.6, 6.2], [3.3 * s, 17.4, 2.0]].map(|q| k.at(V3(q)));
        o.push(add(Cone(hip, knee, 3.1, 1.8), 0.7));
        o.push(add(Cone(knee, hock, 1.75, 1.15), 0.4));
        o.push(add(Cone(hock, fetlock, 1.1, 0.9), 0.2));
        hoof(&mut o, fetlock, k.p(3.3 * s, 16.9, -0.15));
        // shoulder and foreleg; her hoof toward the doors is one rung higher
        o.push(add(k.ell_r([3.0 * s, 8.6, 27.6], [1.9, 2.7, 3.7], rot(30.0, 0.0, 0.0)), 0.7));
        let [y, z] = rung(cfg, if s > 0.0 { 8 } else { 7 });
        let (sole, fetlock) = (k.p(1.9 * s, y, z - 0.25), k.p(2.0 * s, y + 1.3, z + 1.7));
        let shoulder = k.p(2.9 * s, 7.6, 26.2);
        let (joint, fetlock) = two_bone(shoulder, fetlock, 4.6, 4.2, k.dir(0.0, -0.4, 1.0));
        o.push(add(Cone(shoulder, joint, 1.9, 1.25), 0.5));
        o.push(add(Sphere(joint, 1.3), 0.2));
        o.push(add(Cone(joint, fetlock, 1.15, 0.9), 0.2));
        hoof(&mut o, fetlock, sole);
        // the teats that nobody milks
        for y in [9.8, 12.2] {
            o.push(add(k.cone([-1.4, y, 10.6], [-1.4, y - 0.1, 8.4], 0.65, cfg.pick(0.45, 0.55)), 0.25));
        }
    }
    // milk: straight down into the pail, and in an arc to the cat, whose head it goes into
    let jet = cfg.pick(0.42, 0.55);
    for [root, tip] in TEATS {
        o.push(add(k.cone(root, tip, 0.65, 0.5), 0.25));
    }
    let [a, b] = TEATS.map(|t| k.at(V3(t[1])));
    o.push(add(Cone(a + UP * 0.3, v(a[0], a[1], FLOOR + 3.4), jet, jet), 0.03));
    let end = cat_place().at(V3(GULLET));
    let arc: Vec<V3> = linspace(0.0, 1.0, 7).map(|t| b.lerp(end, t) + UP * (4.0 * 0.9 * t * (1.0 - t) + 0.25 * (1.0 - t))).collect();
    for w in arc.windows(2) {
        o.push(add(Cone(w[0], w[1], jet, jet), 0.03));
    }

    // collar with a bell at the throat
    let axis = k.dir(0.0, -0.48, 0.88);
    o.push(add(hoop(k.p(0.0, 6.6, 33.1), axis, 3.05, cfg.pick(0.42, 0.52)), 0.06));
    o.push(add(k.sphere([0.0, 3.6, 31.6], 0.65), 0.1));
    o.push(add(k.disc([0.0, 3.4, 31.5], [0.0, 3.2, 29.0], 0.75, 1.3, 0.15), 0.06));
    o.push(add(k.sphere([0.0, 3.2, 28.9], 0.6), 0.05));
    o.extend(cow_face(cfg, &k));
    o
}

/// She enjoys it: eyes half shut, hay out of both corners of her mouth.
fn cow_face(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let h = Local::new(k.p(0.0, 4.2, 37.2), k.r, 1.0);
    let mut o = vec![
        add(h.ell([0.0, -0.6, 0.0], [2.5, 2.7, 2.5]), 0.6),
        add(h.cone([0.0, -1.5, 0.0], [0.0, -6.2, -0.8], 2.1, 1.5), 0.5),
        add(h.cone([0.0, -1.0, -1.4], [0.0, -5.8, -1.7], 1.5, 1.0), 0.4),
        add(h.ell([0.0, -7.1, -0.9], [1.95, 1.35, 1.45]), 0.35),
        sub(h.vine(&[[-2.1, -5.9, -1.5], [-1.3, -8.0, -1.55], [0.0, -8.6, -1.5], [1.3, -8.0, -1.55], [2.1, -5.9, -1.5]], &[cfg.pick(0.16, 0.24)]), 0.05),
        // curls on the forehead
        add(h.ell([0.0, -1.2, 2.3], [1.3, 1.3, 0.7]), 0.2),
    ];
    let tip = cfg.pick(0.38, 0.5);
    for (x, y, z) in [(-0.8, -3.0, 1.75), (0.0, -3.4, 1.7), (0.8, -3.0, 1.75)] {
        o.push(add(h.cone([0.5 * x, -1.6, 2.6], [x, y, z], 0.55, tip), 0.12));
    }
    for s in [-1.0, 1.0] {
        o.push(sub(h.ell_r([0.85 * s, -8.3, -0.4], [0.34, 0.5, 0.36], rot(0.0, 0.0, 28.0 * s)), 0.08));
        o.push(add(h.sphere([1.65 * s, -2.9, 0.75], 0.72), 0.05));
        o.push(add(h.ell_r([1.7 * s, -2.9, 1.2], [0.8, 0.95, 0.5], rot(0.0, 12.0 * s, 0.0)), 0.06));
        if !cfg.fdm {
            o.push(sub(h.sphere([2.32 * s, -3.15, 0.6], 0.2), 0.02));
        }
        // ear, held out to the side
        o.push(add(h.cone([1.9 * s, 0.1, 0.9], [2.9 * s, 0.2, 0.9], 0.75, 0.75), 0.2));
        o.push(add(h.ell_r([4.1 * s, 0.2, 0.7], [1.9, 0.62, 1.0], rot(0.0, 10.0 * s, 0.0)), 0.15));
        o.push(sub(h.ell_r([4.2 * s, -0.42, 0.7], [1.25, 0.35, 0.55], rot(0.0, 10.0 * s, 0.0)), 0.06));
        // horn
        o.push(add(h.vine(&[[1.2 * s, 0.0, 1.7], [2.6 * s, 0.0, 2.6], [3.5 * s, -0.3, 3.6], [3.4 * s, -0.8, 4.9]], &[0.85, 0.75, 0.6, tip]), 0.12));
        // hay
        let r = cfg.pick(0.38, 0.5);
        for (y, z) in cfg.choose(vec![(-5.6, -2.2), (-6.6, -3.0), (-7.3, -3.6)], vec![(-5.8, -2.6), (-7.2, -3.4)]) {
            o.push(add(h.cone([1.0 * s, -6.6, -1.6], [2.8 * s, y, z], r, r), 0.05));
        }
    }
    o
}

/// The pail under the udder, full to 1 mm below its rim.
fn pail(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(10.1, -0.1, FLOOR), M3::ID, 1.0);
    let radius = |z: f64| 2.1 + 0.11 * z;
    let mut o = vec![add(k.disc([0.0, 0.0, -0.2], [0.0, 0.0, 4.8], radius(-0.2), radius(4.8), 0.12), 0.0)];
    let inner = cfg.pick(1.95, 1.8);
    o.push(sub(k.disc([0.0, 0.0, 3.8], [0.0, 0.0, 6.0], inner, inner + 0.2, 0.1), 0.04));
    let r = cfg.pick(0.14, 0.2);
    let n = cfg.choose(14, 10);
    for i in 0..n {
        let (s, c) = (2.0 * PI * i as f64 / n as f64).sin_cos();
        o.push(sub(k.cone([radius(0.0) * c, radius(0.0) * s, 0.0], [radius(4.8) * c, radius(4.8) * s, 4.8], r, r), 0.03));
    }
    for z in [1.0, 3.7] {
        o.push(add(hoop(k.p(0.0, 0.0, z), UP, radius(z), cfg.pick(0.28, 0.42)), 0.04));
    }
    o
}

/// The milkmaid on her three-legged stool, leaning forward, whistling; she watches the cat.
fn milkmaid(cfg: &Cfg) -> Vec<Op> {
    let k = maid_place();
    let cow = cow_place();
    let mut o = vec![
        // stool
        add(k.disc([0.0, 0.3, -0.9], [0.0, 0.3, 0.1], 2.5, 2.6, 0.15), 0.0),
        // skirt over the seat, body, bosom, shoulders, neck
        add(k.ell([0.0, 0.2, 1.3], [2.8, 2.5, 1.7]), 0.1),
        add(k.cone([0.0, 0.2, 1.8], [0.0, -1.3, 6.2], 2.35, 1.95), 0.5),
        add(k.ell([0.0, -2.3, 5.7], [1.95, 1.3, 1.25]), 0.4),
        add(k.ell([0.0, -1.8, 7.0], [2.8, 1.6, 1.35]), 0.6),
        add(k.cone([0.0, -2.0, 7.6], [0.0, -2.6, 9.4], 1.1, 0.95), 0.3),
        // the skirt falls from the knees
        add(k.ell([0.0, -3.7, -0.6], [2.7, 1.5, 2.8]), 0.6),
        // apron band
        add(hoop(k.p(0.0, -0.35, 3.6), k.dir(0.0, -0.23, 1.0), 2.25, cfg.pick(0.42, 0.52)), 0.08),
    ];
    for a in [90.0, 210.0, 330.0f64] {
        let (s, c) = a.to_radians().sin_cos();
        let r = cfg.r_haft(0.6);
        o.push(add(k.cone([1.5 * c, 0.3 + 1.5 * s, -0.7], [2.2 * c, 0.3 + 2.2 * s, -SEAT - 0.05], r, r), 0.08));
    }
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([1.3 * s, -0.2, 1.4], [1.5 * s, -3.7, 1.7], 1.8, 1.55), 0.5));
        o.extend(shoe(k.p(1.4 * s, -3.4, 1.0 - SEAT), k.dir(0.0, -1.0, 0.0), 0.9));
        // bow of the apron at her back
        o.push(add(k.ell_r([0.95 * s, 1.95, 3.6], [1.0, 0.5, 0.7], rot(0.0, 20.0 * s, 0.0)), 0.08));
        o.push(add(k.cone([0.2 * s, 2.0, 3.4], [0.8 * s, 2.55, 1.6], 0.42, 0.52), 0.1));
    }
    o.push(add(k.sphere([0.0, 2.1, 3.6], 0.6), 0.06));
    if !cfg.fdm {
        // folds of the skirt
        for x in [-1.6, -0.55, 0.55, 1.6] {
            let front = |z: f64| -3.7 - 1.5 * (1.0 - (x / 2.7f64).powi(2) - ((z + 0.6) / 2.8f64).powi(2)).max(0.0).sqrt();
            let fold: Vec<[f64; 3]> = linspace(0.6, -2.2, 5).map(|z| [x, front(z), z]).collect();
            o.push(sub(k.tube(&fold, &[0.13, 0.2]), 0.12));
        }
    }

    // left hand on the front teat, its elbow tucked in beside the ladder; right hand on the rear one
    for (s, [root, tip], pole) in [(1.0, TEATS[0], k.dir(-0.2, 0.0, -1.0)), (-1.0, TEATS[1], k.dir(-0.8, 0.0, -1.0))] {
        let (a, b) = (cow.at(V3(root)), cow.at(V3(tip)));
        let (c, axis) = (a.lerp(b, 0.62), (b - a).unit());
        let back = k.dir(0.0, 1.0, 0.0);
        let out = back.perp(axis).unit();
        o.extend(grip(cfg, c, axis, out, 0.55, 0.85, -1.0));
        let (sh, wrist) = (k.p(2.45 * s, -1.9, 7.0), c + out * 1.7 + UP * 0.2);
        let (elbow, wrist) = two_bone(sh, wrist, 4.3, 4.1, pole);
        o.extend(sleeved(cfg, sh, elbow, wrist, 0.82));
        o.push(add(Cone(wrist, c + out * 0.95, 0.55, 0.6), 0.15));
    }

    // the head, turned to the cat
    let h = Local::new(k.p(0.0, -2.8, 11.0), k.r * rot(4.0, 0.0, -38.0), 0.88);
    o.extend(kerchief_head(cfg, &h, (0.0, -0.05), [(0.62, 0.28), (0.62, 0.28)], &[[-0.1, -2.05, -1.34], [0.05, -2.06, -1.34], [0.2, -2.05, -1.34]]));
    o.push(add(h.ell([0.05, -2.02, -1.34], [0.42, 0.36, 0.36]), 0.08));
    o.push(sub(h.sphere([0.05, -2.42, -1.34], cfg.pick(0.17, 0.22)), 0.04));
    // plait down her back
    let braid = [[0.0, -0.9, 9.6], [0.3, -0.2, 8.2], [0.5, 0.3, 7.0], [0.6, 0.9, 5.6], [0.6, 1.6, 4.4]].map(|q| k.at(V3(q)));
    o.extend(plait(cfg, &braid, k.dir(0.0, 1.0, 0.2), 0.75));
    o
}

/// The barn cat sits up, paws in the air, and catches the milk; it faces -Y in its frame, 7 high.
fn cat(cfg: &Cfg) -> Vec<Op> {
    let k = cat_place();
    let thin = cfg.pick(0.4, 0.52);
    let mut o = vec![
        add(k.ell([0.0, 0.5, 1.4], [1.6, 1.7, 1.6]), 0.0),
        add(k.cone([0.0, 0.2, 2.2], [0.0, -0.3, 4.1], 1.25, 0.9), 0.4),
        add(k.vine(&[[0.0, 1.8, 0.6], [1.2, 2.8, 0.45], [2.6, 2.2, 0.5], [3.0, 0.9, 0.9]], &[0.55, 0.52, 0.5, 0.5]), 0.15),
        // head thrown back
        add(k.ell([0.0, -0.4, 5.6], [1.35, 1.25, 1.15]), 0.2),
        add(k.ell([0.0, -1.5, 5.75], [0.75, 0.6, 0.42]), 0.12),
        add(k.cone([0.0, -0.7, 4.8], [0.0, -1.5, 4.4], 0.6, thin), 0.12),
        add(k.sphere([0.0, -2.05, 6.0], cfg.pick(0.22, 0.32)), 0.04),
        sub(k.ell(GULLET, [0.5, 0.55, 0.4]), 0.05),
        // the tongue meets the milk
        add(k.cone([0.0, -1.0, 4.9], GULLET, 0.45, 0.45), 0.05),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.7 * s, -0.1, 6.3], [1.05 * s, 0.25, 7.4], 0.55, thin * 0.8), 0.08));
        o.push(add(k.ell([1.1 * s, -0.2, 1.0], [0.75, 1.3, 1.1]), 0.2));
        o.push(add(k.ell([1.0 * s, -1.4, 0.25], [0.5, 0.95, 0.42]), 0.12));
        // paws in the air
        o.push(add(k.vine(&[[0.8 * s, -0.4, 3.8], [1.25 * s, -1.5, 3.3], [1.1 * s, -2.2, 4.0]], &[0.6, 0.5, 0.52]), 0.12));
        if !cfg.fdm {
            // eyes shut with pleasure
            o.push(sub(k.tube(&[[0.3 * s, -1.5, 6.25], [0.6 * s, -1.3, 6.45], [0.95 * s, -1.15, 6.2]], &[0.12]), 0.03));
        }
    }
    o
}

// ---------------------------------------------------------------- the hen in the loft

/// The hen's frame: on the boards at the edge of the loft, facing the cow.
fn hen_place() -> Local {
    Local::new(v(-10.6, 1.2, LOFT - 0.35), rot(0.0, 0.0, 90.0), 0.95)
}

/// The hen with her wings up, her eggs on the bare boards, and what the cow has left of the nest.
fn robbed_nest(cfg: &Cfg) -> Vec<Manifold> {
    let k = hen_place();
    let mut wings = vec![add(k.ell([0.0, 0.3, 1.8], [1.7, 2.3, 1.5]), 0.0)];
    let r = cfg.pick(0.42, 0.52);
    for s in [-1.0, 1.0] {
        let shoulder = [1.3 * s, -0.5, 2.6];
        wings.push(add(k.cone(shoulder, [3.0 * s, -0.2, 4.4], 0.8, 0.6), 0.2));
        for (x, y, z) in cfg.choose(vec![(3.5, -0.4, 6.2), (4.2, 0.4, 5.6), (4.5, 1.2, 4.7), (4.1, 1.9, 3.7)], vec![(3.6, -0.3, 6.0), (4.4, 0.8, 5.0), (4.1, 1.8, 3.7)]) {
            wings.push(add(k.cone([2.2 * s, 0.1, 3.4], [x * s, y, z], 0.75, r), 0.15));
        }
    }
    let mut out = vec![hen(cfg, &k), sculpted(cfg, &wings)];
    for (x, y, turn) in [(-7.6, -2.6, 20.0), (-9.4, -4.4, -50.0), (-8.0, 5.4, 75.0)] {
        out.push(sphere(1.0, cfg.seg(28)).scale(1.25, 0.95, 0.95).rotate(0.0, 0.0, turn).translate(x, y, LOFT + 0.65));
    }
    // straws lying on the boards
    let t = cfg.pick(0.4, 0.55);
    for (x, y, turn, l) in [(-7.4, 1.0, 80.0, 4.4), (-8.4, -6.8, 15.0, 4.0), (-12.6, 5.6, -35.0, 5.0), (-13.6, -3.4, 60.0, 4.6), (-7.2, 8.4, 110.0, 3.6)] {
        out.push(bx(-l / 2.0, l / 2.0, -t, t, -0.35, t).rotate(0.0, 0.0, turn).translate(x, y, LOFT));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// One body, without a sealed hollow (which would be a body with a negative volume).
    fn whole(m: &Manifold) -> bool {
        let parts = m.decompose();
        parts.iter().filter(|b| b.volume() > 0.01).count() == 1 && parts.iter().all(|b| b.volume() > -1e-3)
    }

    /// The cow stands on the floor and on two rungs and leaves the loft free to be lifted; the milkmaid has her by the teats,
    /// and the milk reaches the pail and the cat.
    #[test]
    fn she_milks_on() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let [cow, maid, pail, cat] = [cow(cfg), milkmaid(cfg), pail(cfg), cat(cfg)].map(|o| sculpted(cfg, &o));
            for (name, m) in [("cow", &cow), ("maid", &maid), ("pail", &pail), ("cat", &cat)] {
                assert!(whole(m), "{name} {:?}, fdm {fdm}", bounds(m));
            }
            let floor = bx(-30.0, 28.7, -24.7, 24.7, 0.0, FLOOR);
            let rungs = union(&ladder(cfg));
            let scene = union(&[floor.clone(), rungs.clone(), cow.clone(), maid.clone(), pail.clone(), cat.clone()]);
            assert!(whole(&scene), "scene, fdm {fdm}");

            // hooves
            for s in [-1.0, 1.0] {
                let c = cow_place().p(3.3 * s, 16.9, 0.0);
                assert!((&cow ^ &(&floor ^ &cyl(c[0], c[1], 0.0, 2.0, 5.0, 24))).volume() > 0.05, "hind hoof {s}, fdm {fdm}");
                let [y, z] = rung(cfg, if s > 0.0 { 8 } else { 7 });
                let c = cow_place().p(1.9 * s, y, z);
                assert!((&(&cow ^ &rungs) ^ &sphere(1.8, 24).translate(c[0], c[1], c[2])).volume() > 0.02, "front hoof {s}, fdm {fdm}");
            }
            // clear of the loft floor, the stalls and the walls
            let e = bounds(&cow);
            assert!(e[0] > EDGE - 1.2 && e[3] < 27.0 && e[4] < 8.5 && e[5] < 50.0, "cow {e:?}, fdm {fdm}");
            let nest = bounds(&union(&robbed_nest(cfg)));
            assert!(nest[3] < EDGE - 1.2 - CLEAR && nest[5] < 50.0, "nest {nest:?}, fdm {fdm}");

            // only her hands touch the cow, both of them, and her feet and the stool stand on the floor
            let hands = &maid ^ &cow;
            let e = bounds(&hands);
            assert!(e[0] > 8.0 && e[3] < 14.5 && e[2] > FLOOR + 5.5 && e[5] < FLOOR + 11.5, "hands {e:?}, fdm {fdm}");
            assert!(e[0] < 10.2 && e[3] > 11.7, "one hand is empty {e:?}, fdm {fdm}");
            let e = bounds(&maid);
            assert!(e[2] < FLOOR && e[2] > 0.5 && e[5] < FLOOR + 19.0, "maid {e:?}, fdm {fdm}");
            assert!((&maid ^ &rungs).is_empty() && (&maid ^ &pail).is_empty() && (&maid ^ &cat).is_empty(), "maid in the way, fdm {fdm}");

            assert!(!(&cow ^ &pail).is_empty() && !(&cow ^ &cat).is_empty(), "the milk misses, fdm {fdm}");
            assert!(bounds(&cat)[2] < FLOOR, "cat in the air, fdm {fdm}");
        }
    }

    /// The hen and her eggs lie on the boards of the loft.
    #[test]
    fn the_nest_is_on_the_loft() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let boards = bx(-28.0, EDGE - 1.5, -24.0, 24.0, LOFT - SLAB, LOFT);
            for m in robbed_nest(cfg) {
                assert!(whole(&(&m + &boards)), "{:?}, fdm {fdm}", bounds(&m));
            }
        }
    }
}

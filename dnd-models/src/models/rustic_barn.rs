//! Large plank barn: board-and-batten walls on a stone plinth, double cart doors in the long front
//! wall (one leaf open), a hayloft over the east half reached by a ladder, a hayloft door in the east
//! gable end with a hoist beam and pulley above it, and a steep shingled roof with a ridge cupola.
//! Three pieces: walls, loft floor (drops onto corbels and the summer beam) and roof.
use crate::geom::{V3, v};
use crate::kits::rustic_village::{door, hay_bale, hoist, win};
use crate::kits::village::{
    CLEAR, FLOOR, G, Opening, T, arange, bx, cyl, cyl_y, diff, face_ops, hull, on_face, rod, sphere, union,
};
use crate::kits::village_walls::{
    door_leaf, face_len, floorboards, gable_roof, grow, opening_cut, opening_dress, planks, shell, stone_texture,
};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 148;
    let mut rng = Rng::new(seed as u64);
    // 62.2 x 54.2; the hoist end leaves room for the hoist beam
    let (w, d) = (3.0 * G - 14.0, 3.0 * G - 22.0);
    let hw = 54.0;
    let plinth = 7.0;
    // loft floor top
    let lz = 38.0;
    // loft slab
    let lt = 2.4;
    // +X face of the summer beam under the loft's open edge
    let xl = -4.0;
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
    // ladder from the threshing floor up to the loft edge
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
    let walls_piece = union(&[vec![body, beam, lip, manger, mslope], sup, posts, knees, lad, stalls].concat());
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
    let loft = union(&[vec![loft.clone(), heap], bales].concat());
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

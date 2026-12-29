//! Haunted Gothic Town (#141), batch 3: Crypt and Catacomb (#148), 2x2. A columned mausoleum over a burial vault.
//!
//! Units mm, Z up, front = -Y. Prints: vault (a block cut out of the ground, open at the top), tomb (stands on the pins of
//! the vault, or on the table without it), lid (loose on the sarcophagus), roof.
use crate::geom::{V3, v};
use crate::kits::capital::{fluted_column, relief, shelf};
use crate::kits::eth_house::courses;
use crate::kits::gothic::{
    Coffin, Roof, Wear, ZF, ZG, boarded, coffin, dead_ivy, doorway, fence, gate, grave, stair, stone_skin, storey, wet_plate,
    window,
};
use crate::kits::infernal::{bone, bones};
use crate::kits::mountain::{face_xf, flag_joints};
use crate::kits::underdark::{filled, urn};
use crate::kits::village::{CLEAR, G, T, arange, bx, cone, cyl, cyl_x, diff, hull, prism, rope, sphere, union};
use crate::kits::village_props::skull;
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Top of the vault; its floor; half width of the block without the strata that stand proud of it.
const ZV: f64 = 34.0;
const ZB: f64 = 3.0;
const E: f64 = 24.6;
/// The vault [x0, x1, y0, y1]: room between the walls of niches, stairwell on its right.
const V: [f64; 4] = [-14.5, 11.6, -20.6, 13.5];
const XS: [f64; 2] = [11.6, 19.6];
/// Steps of the vault: foot, head, number. One more step follows in the floor of the tomb.
const STAIR: ([f64; 2], [f64; 2], usize) = ([-17.0, ZB], [12.7, ZV], 11);
/// Thickness of the ground under the tomb: the tomb is modeled with its ground at z = ZG and raised by ZV + SLAB.
const SLAB: f64 = 2.0;
/// Locating pins; one is out of line, so the tomb fits one way only.
const PINS: [[f64; 2]; 4] = [[-22.2, -22.6], [22.2, -22.6], [22.2, 22.6], [-22.2, 16.0]];
const PIN: [f64; 2] = [1.2, 1.6];
/// Walls of the mausoleum, front of its portico, wall head.
const R: [f64; 4] = [-22.0, 22.0, -9.0, 23.4];
const YP: f64 = -20.5;
const ZH: f64 = 39.0;
/// Underside of the portico's arcade, on the columns.
const ZA: f64 = 26.0;
/// Middle of the sarcophagus, its half sizes and height.
const SC: [f64; 2] = [-5.0, 8.5];
const SH: [f64; 3] = [4.8, 11.0, 8.0];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(148);
    let rng = &mut rng;
    let up = |m: Manifold| m.translate(0.0, 0.0, ZV + SLAB);
    let roof = Roof {
        r: [R[0], R[1], YP, R[3]],
        z: ZH,
        pitch: 48.0,
        sag: 1.2,
        over: [1.4, 1.0],
        gable: "stone",
        window: Some(window(0.0, ZH + 5.0, 4.6, 10.0)),
        stack: None,
        lost: &[[1.0, -8.0, 4.0, 5.0], [1.0, 8.0, 7.0, 4.4], [-1.0, 4.0, 3.0, 5.0], [-1.0, -10.0, 8.0, 4.4], [1.0, 14.0, 2.0, 4.0]],
    }
    .build(cfg, rng);
    let cross = grave(cfg, 2, 13.0).translate(0.0, YP + T / 2.0, ZH + 25.2);
    filled(vec![
        ("vault", vault(cfg, rng)),
        ("tomb", up(tomb(cfg, rng))),
        ("lid", up(lid(cfg))),
        ("roof", up(&roof + &cross)),
    ])
}

/// Gabled burial niche in a face, middle of its foot at (u, z), w wide: 45-degree head, so it prints without supports.
fn loculus(u: f64, z: f64, w: f64, depth: f64) -> Manifold {
    let q = w / 2.0;
    relief(&[[u - q, z], [u + q, z], [u + q, z + 4.2], [u, z + 4.2 + q], [u - q, z + 4.2]], 1.0, depth)
}

/// Pointed niche and the molding round it.
fn niche(cfg: &Cfg, u: f64, z: f64, w: f64, h: f64, depth: f64) -> [Manifold; 2] {
    let ring = &pointed_shape(cfg, u, z, w, h, -0.5, 0.3, 1.1, None) - &pointed_shape(cfg, u, z - 1.0, w, h + 1.0, -2.0, 1.0, 0.0, None);
    [pointed_shape(cfg, u, z, w, h, -1.0, depth, 0.0, None), ring]
}

/// Sealed grave: a slab with a sunk border and a cross on it.
fn tablet(cfg: &Cfg, u: f64, z: f64, w: f64, h: f64) -> Manifold {
    let g = cfg.pick(0.5, 0.7);
    let plate = |d: f64, y0: f64, y1: f64| bx(u - w / 2.0 + d, u + w / 2.0 - d, y0, y1, z + d, z + h - d);
    let border = &plate(0.9, -2.0, -0.5) - &plate(0.9 + g, -3.0, 0.0);
    let (c, zm) = (cfg.pick(0.45, 0.6), z + h * 0.58);
    let sign = [bx(u - c, u + c, -1.3, 0.0, z + h * 0.24, z + h * 0.8), bx(u - 1.7, u + 1.7, -1.3, 0.0, zm - c, zm + c)];
    union(&[vec![&plate(0.0, -0.8, 0.3) - &border], sign.to_vec()].concat())
}

/// Skeleton on its back along x, skull at -x (`turned`: at +x), on z = 0; s stretches it (1 = 12.4 mm).
fn skeleton(cfg: &Cfg, s: f64, turned: bool) -> Manifold {
    let k = cfg.pick(0.5, 0.65);
    let mut m = vec![
        skull(cfg, -4.9 * s, 0.0, 1.25, 2.9, 12.0),
        cyl_x(0.0, 0.55, k + 0.1, -4.4 * s, 1.8 * s, 12),
        sphere(1.0, 16).scale(0.9, 1.8, 1.0).translate(1.7 * s, 0.0, 0.5),
    ];
    // ribs
    m.extend((0..4).map(|i| {
        let x = (-3.4 + 1.15 * i as f64) * s;
        cyl_x(0.0, 0.3, 1.75 - 0.12 * i as f64, x, x + cfg.pick(0.65, 1.0), 20)
    }));
    for y in [-1.0, 1.0] {
        m.push(bone(cfg, v(2.0 * s, y * 1.1, k), v(5.6 * s, y * 0.9, k), k));
        m.push(bone(cfg, v(-3.0 * s, y * 2.1, k), v(0.8 * s, y * 2.2, k), k));
    }
    let m = union(&m).translate(0.0, 0.0, -0.1);
    if turned { m.mirror([1.0, 0.0, 0.0]) } else { m }
}

/// Heap of skulls against the back of a niche, facing out: n in the lowest row.
fn skulls(cfg: &Cfg, u: f64, y: f64, z: f64, n: usize, rows: usize, rng: &mut Rng) -> Vec<Manifold> {
    let mut m = Vec::new();
    for j in 0..rows.min(n) {
        for i in 0..n - j {
            let x = u + (i as f64 - (n - j - 1) as f64 / 2.0) * 2.4;
            m.push(skull(cfg, x, y, z + 1.3 + 2.05 * j as f64, 2.9, rng.uniform(-14.0, 14.0)));
        }
    }
    m
}

/// Side of the block of ground: beds of earth, stones, roots, a skull and the end of a coffin.
fn earth(cfg: &Cfg, k: usize, rng: &mut Rng) -> Manifold {
    let l = E - 0.1;
    let mut m = Vec::new();
    for (p, top, a) in [(0.75, 9.0, 1.3), (0.4, 20.0, 1.8)] {
        let (f, ph) = (rng.uniform(0.16, 0.24), rng.uniform(0.0, 6.0));
        let mut poly = vec![[l + p, 0.0], [-l - p, 0.0]];
        poly.extend(arange(-l - p, l + p - 0.5, 1.6).into_iter().map(|x| [x, top + a * (f * x + ph).sin()]));
        poly.push([l + p, top]);
        m.push(relief(&poly, p, 0.3));
    }
    // topsoil, held by the roots
    m.push(prism(&[[0.3, ZV - 4.0], [0.0, ZV - 4.0], [-0.6, ZV - 3.4], [-0.6, ZV], [0.3, ZV]], -l - 0.6, l + 0.6));
    for _ in 0..16 {
        let (x, z, q) = (rng.uniform(-22.0, 22.0), rng.uniform(3.0, 27.0), rng.uniform(0.9, 2.0));
        m.push(sphere(1.0, 14).scale(q * 1.3, 0.9, q).rotate(0.0, rng.uniform(-25.0, 25.0), 0.0).translate(x, -0.1, z));
    }
    for _ in 0..4 {
        let (mut x, mut z) = (rng.uniform(-20.0, 20.0), ZV - 0.8);
        let mut pts = vec![v(x, -0.3, z)];
        for _ in 0..rng.integers(3, 6) {
            x += rng.uniform(-2.0, 2.0);
            z -= rng.uniform(2.6, 3.8);
            pts.push(v(x, -0.2, z));
        }
        m.push(rope(&pts, cfg.pick(0.55, 0.7)));
    }
    let x = [-10.0, 12.0, -14.0, 9.0][k];
    m.push(skull(cfg, x, 1.0, 23.6, 3.6, 0.0));
    m.push(bone(cfg, v(x + 3.2, -0.2, 21.4), v(x + 7.6, -0.2, 23.4), 0.6));
    let end = |g: f64| [[-2.0 - g, 0.0 - g], [2.0 + g, 0.0 - g], [3.2 + g, 4.4], [2.6 + g, 5.4 + g], [-2.6 - g, 5.4 + g], [-3.2 - g, 4.4]];
    let at = |poly: [[f64; 2]; 6]| poly.map(|q| [q[0] - x * 0.6, q[1] + 12.0]);
    m.push(&relief(&at(end(0.0)), 0.8, 0.3) - &(&relief(&at(end(-0.6)), 2.0, -0.45) - &relief(&at(end(-0.6 - cfg.pick(0.5, 0.7))), 3.0, 0.0)));
    union(&m)
}

/// Burial vault: niches in the left and the back wall, sealed graves in front, the stair along the right wall.
fn vault(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let block = bx(-E, E, -E, E, 0.0, ZV);
    let room = bx(V[0], V[1], V[2], V[3], ZB, ZV + 1.0);
    let well = bx(XS[0] - 0.1, XS[1], V[2], STAIR.1[0], ZB, ZV + 1.0);
    let mut cuts = vec![room, well];
    cuts.extend(flag_joints(cfg, V[0], XS[0], V[2], STAIR.1[0] - 0.1, ZB, rng, 5.4, &[]));
    let mut dress = Vec::new();
    let joints = |l: f64, rng: &mut Rng| {
        courses(cfg, l, ZB + 0.2, ZV, rng, 0.3, cfg.choose([3.4, 4.0], [4.4, 5.0]), cfg.choose([5.0, 9.0], [8.0, 12.0]))
    };
    // the dead lie in the left wall, the older bones are heaped in the niches above them
    let left = |m: &Manifold| face_xf(m, "right", -E, V[0], V[2], V[3]);
    cuts.push(left(&joints(V[3] - V[2], rng)));
    for (k, (u, z)) in [(-8.2, ZB + 1.4), (8.2, ZB + 1.4), (-8.2, 18.6), (8.2, 18.6)].into_iter().enumerate() {
        cuts.push(left(&loculus(u, z, 13.2, 6.0)));
        let dead = match k {
            0 | 3 => skeleton(cfg, 1.0, k == 3).translate(u, 3.0, z),
            _ => union(&skulls(cfg, u, 2.8, z, 5, 2, rng)),
        };
        dress.push(left(&dead));
    }
    let back = |m: &Manifold| face_xf(m, "front", V[0], V[1], V[3], E);
    cuts.push(back(&joints(V[1] - V[0], rng)));
    for (k, z) in [ZB + 2.0, 19.4].into_iter().enumerate() {
        for (i, u) in [-8.6, 0.0, 8.6].into_iter().enumerate() {
            let [cut, ring] = niche(cfg, u, z, 5.8, 10.0, 5.5);
            cuts.push(back(&cut));
            dress.push(back(&ring));
            let what = match (k + i) % 3 {
                // long bones, their ends to the room
                0 => {
                    let ends = [[-1.6, 0.6], [0.0, 0.6], [1.6, 0.6], [-0.8, 1.65], [0.8, 1.65]];
                    union(&ends.map(|[x, h]| bone(cfg, v(u + x, 1.2, z + h), v(u + x, 5.2, z + h), 0.62)))
                }
                1 => union(&skulls(cfg, u, 2.6, z, 2, 2, rng)),
                _ => urn(cfg, u, 2.8, z, 1.8, 5.4),
            };
            dress.push(back(&what));
        }
    }
    let front = |m: &Manifold| face_xf(m, "back", V[0], V[1], -E, V[2]);
    cuts.push(front(&joints(V[1] - V[0], rng)));
    for u in [-8.0, 0.0, 8.0] {
        dress.push(front(&tablet(cfg, u, ZB + 3.0, 6.0, 10.0)));
        dress.push(front(&tablet(cfg, u, ZB + 16.0, 6.0, 10.0)));
    }
    let right = |m: &Manifold| face_xf(m, "left", XS[1], E, V[2], STAIR.1[0]);
    cuts.push(right(&joints(STAIR.1[0] - V[2], rng)));
    // the stair is solid, with a niche under its upper half
    let steps = stair(XS[0], XS[1] + 0.2, STAIR.0, [STAIR.1[0] + 0.1, STAIR.1[1]], STAIR.2);
    let side = |m: &Manifold| face_xf(m, "left", XS[0], XS[1], V[2], V[3]);
    let [cut, ring] = niche(cfg, -10.2, ZB + 3.0, 5.4, 11.0, 5.2);
    let steps = &steps - &side(&cut);
    let u0 = -10.2;
    dress.extend([side(&ring), side(&union(&skulls(cfg, u0, 2.6, ZB + 3.0, 2, 1, rng))), steps]);
    // a broken coffin and bones on the floor
    let left_in_it = [skull(cfg, 0.0, 13.4, 2.3, 2.9, 20.0), bone(cfg, v(-0.6, 3.4, 1.5), v(0.9, 9.0, 1.5), 0.55)];
    let broken = union(&[vec![coffin(cfg, 17.0, 6.4, 4.0, Coffin::Open)], left_in_it.to_vec()].concat());
    dress.push(broken.rotate(0.0, 0.0, 14.0).translate(3.4, -13.0, ZB - 0.2));
    dress.push(bones(cfg, -8.6, -14.6, rng, ZB));
    dress.push(bones(cfg, -8.0, 7.4, rng, ZB));
    for (k, face) in ["front", "right", "back", "left"].into_iter().enumerate() {
        dress.push(face_xf(&earth(cfg, k, rng), face, -E, E, -E, E));
    }
    let [r, h] = PIN;
    let m = &union(&[vec![diff(&block, &cuts)], dress].concat()) ^ &bx(-G, G, -G, G, 0.0, ZV);
    let pins = PINS.map(|[x, y]| cone(x, y, ZV - 0.3, r, r - 0.3, h + 0.3, cfg.seg(24)));
    union(&[vec![m], pins.to_vec()].concat())
}

/// Mausoleum on its piece of churchyard.
fn tomb(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let porch = [-22.6, 22.6, -22.6, R[2] + 0.2];
    let ground = &wet_plate(cfg, G, G, rng, &[R, porch], &[], 16) + &bx(-G, G, -G, G, -SLAB, 0.5);
    let mut parts = vec![ground, cella(cfg, rng), portico(cfg, porch, rng)];
    parts.push(sarcophagus(cfg));
    // inside: urns and a skull on shelves, grave tablets between the windows
    let yw = R[3] - T;
    for (x0, x1) in [(-19.4, -10.6), (4.2, 10.2)] {
        parts.push(shelf(x0, x1, yw, ZF + 14.0, 3.0, 1.0));
        parts.push(urn(cfg, x0 + 1.9, yw - 1.4, ZF + 15.0, 1.3, 4.4));
        parts.push(skull(cfg, x0 + 4.5, yw - 1.5, ZF + 16.2, 2.9, 8.0));
    }
    parts.push(urn(cfg, -12.3, yw - 1.4, ZF + 15.0, 1.2, 3.6));
    for (face, x0, x1) in [("right", R[0], R[0] + T), ("left", R[1] - T, R[1])] {
        parts.push(face_xf(&tablet(cfg, 0.0, ZF + 11.0, 6.4, 11.0), face, x0, x1, R[2], R[3]));
    }
    // railings of the churchyard at both sides of the steps
    for x in [-25.0, 10.4] {
        parts.push(fence(cfg, x, x + 14.6, ZG, 8.0).translate(0.0, -24.2, 0.0));
    }
    let m = union(&parts);
    // the way down, with one step in the thickness of the floor; a rail along it
    let ye = STAIR.1[0];
    let run = (ye - STAIR.0[0]) / STAIR.2 as f64;
    let mut cuts = vec![
        bx(XS[0], XS[1], R[2] + T + 1.6, ye, -SLAB - 1.0, ZF + 1.0),
        bx(XS[0], XS[1], ye - 0.1, ye + run, (ZF - SLAB) / 2.0, ZF + 1.0),
    ];
    let [r, h] = PIN;
    cuts.extend(PINS.map(|[x, y]| cyl(x, y, -SLAB - 1.0, r + CLEAR, h + 1.3, cfg.seg(24))));
    let rail = fence(cfg, R[2] + T + 1.0, ye, ZF, 8.0).rotate(0.0, 0.0, 90.0).translate(XS[0] - 1.0, 0.0, 0.0);
    &diff(&m, &cuts) + &rail
}

/// Walls of the burial chamber, with the iron gate in its doorway: one leaf shut, the other pushed in.
fn cella(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let rear = window(0.0, 16.0, 6.0, 15.0);
    let side = [window(-7.4, 14.0, 5.0, 14.0), window(7.4, 14.0, 5.0, 14.0)];
    let ops = [("front", vec![doorway(0.0, ZF, 11.0, 30.0)]), ("left", side.to_vec()), ("right", side.to_vec()), ("back", vec![rear])];
    let crack = |u: f64, z: f64| Wear::Crack(vec![[u, z], [u + 1.2, z - 3.4], [u - 0.8, z - 6.2], [u + 1.0, z - 10.4]]);
    let wear = [("left", vec![crack(12.0, 37.0)]), ("right", vec![crack(-12.4, 36.0)]), ("back", vec![crack(7.6, 37.0)])];
    let skin = stone_skin(cfg, 1.5, ZH);
    let shell = storey(cfg, R, [1.4, ZH, ZF], &ops, &wear, "stone", &skin, rng);
    // the lip of the roof runs through above the front wall
    let mut cuts: Vec<Manifold> = [-1.0, 1.0].map(|s| bx(s * 18.5 - 1.3, s * 18.5 + 1.3, R[2] - 1.0, R[2] + T + 1.0, ZH - 3.4, ZH + 1.0)).to_vec();
    cuts.extend(flag_joints(cfg, R[0] + T, XS[0], R[2] + T, R[3] - T, ZF, rng, 5.8, &[]));
    let mut parts = vec![diff(&shell, &cuts)];
    // stepped buttresses, `d` deep
    let buttress = |u: f64, d: f64| {
        let side = [[0.3, 1.4], [-d, 1.4], [-d, 17.0], [-d * 0.55, 17.0 + d * 0.7], [-d * 0.55, 29.0], [0.0, 29.0 + d * 0.8], [0.3, 29.0 + d * 0.8]];
        prism(&side, u - 1.3, u + 1.3)
    };
    for face in ["left", "right"] {
        for u in [-14.6, 0.0, 14.6] {
            parts.push(face_xf(&buttress(u, 2.4), face, R[0], R[1], R[2], R[3]));
        }
    }
    let ivy = [[-9.0, 2.0], [-10.6, 9.0], [-8.8, 16.0], [-10.4, 23.0], [-9.2, 30.0]];
    for m in [buttress(-15.6, 1.6), buttress(15.6, 1.6), boarded(cfg, &rear, 3, rng), dead_ivy(cfg, &ivy, rng)] {
        parts.push(face_xf(&m, "back", R[0], R[1], R[2], R[3]));
    }
    let y = R[2] + T / 2.0;
    let leaf = gate(cfg, 5.35, ZF, 19.0);
    parts.push(leaf.translate(-5.6, y, 0.0));
    parts.push(leaf.mirror([1.0, 0.0, 0.0]).rotate(0.0, 0.0, -68.0).translate(5.6, y, 0.0));
    union(&parts)
}

/// Four fluted columns with a pointed arcade; the roof lies on it and on the walls.
fn portico(cfg: &Cfg, [x0, x1, y0, y1]: [f64; 4], rng: &mut Rng) -> Manifold {
    let floor = diff(&bx(x0, x1, y0, y1, 1.2, ZF), &flag_joints(cfg, x0 + 0.6, x1 - 0.6, y0 + 0.6, R[2] - 0.8, ZF, rng, 4.8, &[]));
    let mut parts = vec![floor, bx(-9.4, 9.4, -24.9, y0 + 0.1, 1.2, (ZG + ZF) / 2.0)];
    parts.extend([-19.4, -7.6, 7.6, 19.4].map(|x| fluted_column(cfg, x, YP + T / 2.0, ZF, ZA, 1.6)));
    let ya = YP + T - 0.1;
    // (face, rectangle, length, arches [middle, width, apex])
    let screens: [(&str, f64, Vec<[f64; 3]>); 3] = [
        ("front", R[1] - R[0], vec![[-13.5, 7.0, 32.0], [0.0, 11.0, 35.4], [13.5, 7.0, 32.0]]),
        ("right", R[2] + 0.2 - ya, vec![[0.6, 7.0, 32.0]]),
        ("left", R[2] + 0.2 - ya, vec![[-0.6, 7.0, 32.0]]),
    ];
    for (face, l, arches) in screens {
        let (mut cuts, mut rings) = (Vec::new(), Vec::new());
        let above = bx(-l / 2.0, l / 2.0, -3.0, T + 1.0, ZA, ZH);
        for [u, w, top] in arches {
            cuts.push(pointed_shape(cfg, u, 12.0, w, top - 12.0, -3.0, T + 1.0, 0.0, None));
            let ring = pointed_shape(cfg, u, 12.0, w, top - 12.0, -0.6, 0.3, 1.2, None);
            rings.push(&(&ring - &cuts[cuts.len() - 1]) ^ &above);
        }
        let string = prism(&[[0.3, ZH - 2.9], [0.0, ZH - 2.9], [-0.6, ZH - 2.3], [-0.6, ZH - 1.3], [0.3, ZH - 1.3]], -l / 2.0, l / 2.0);
        rings.push(&string - &cuts[0]);
        let wall = diff(&bx(-l / 2.0, l / 2.0, 0.0, T, ZA - 0.02, ZH), &cuts);
        let m = union(&[vec![wall], rings].concat());
        parts.push(if face == "front" { m.translate(0.0, YP, 0.0) } else { face_xf(&m, face, R[0], R[1], ya, R[2] + 0.2) });
    }
    // a skull over the middle arch and one over each inner column
    for (x, z) in [(0.0, 37.2), (-7.6, 31.6), (7.6, 31.6)] {
        parts.push(skull(cfg, x, YP - 0.2, z, 3.2, 0.0));
    }
    union(&parts)
}

/// Stone chest with blind arches on its sides and a skeleton in it.
fn sarcophagus(cfg: &Cfg) -> Manifold {
    let ([a, b, h], t) = (SH, 1.5);
    let slab = |g: f64, z0: f64, z1: f64| bx(-a - g, a + g, -b - g, b + g, ZF + z0, ZF + z1);
    let foot = hull(&[slab(0.8, -0.5, 0.8), slab(0.1, -0.5, 1.5)]);
    let head = hull(&[slab(0.0, h - 1.7, h), slab(0.6, h - 1.1, h)]);
    let body = &union(&[slab(0.0, -0.5, h), foot, head]) - &slab(-t, 2.4, h + 1.0);
    let mut arches = Vec::new();
    for (face, us) in [("left", vec![-8.0, -4.0, 0.0, 4.0, 8.0]), ("right", vec![-8.0, -4.0, 0.0, 4.0, 8.0]), ("front", vec![-2.0, 2.0]), ("back", vec![-2.0, 2.0])] {
        for u in us {
            arches.push(face_xf(&pointed_shape(cfg, u, ZF + 1.9, 2.6, 4.0, -1.0, 0.45, 0.0, None), face, -a, a, -b, b));
        }
    }
    let dead = skeleton(cfg, 1.45, true).translate(0.0, 0.0, ZF + 2.4);
    (&diff(&body, &arches) + &dead.rotate(0.0, 0.0, 90.0)).translate(SC[0], SC[1], 0.0)
}

/// Lid of the sarcophagus with the figure of the dead knight, pushed askew.
fn lid(cfg: &Cfg) -> Manifold {
    let [a, b, h] = SH;
    let slab = |g: f64, z0: f64, z1: f64| bx(-a - g, a + g, -b - g, b + g, z0, z1);
    let ball = |x: f64, y: f64, z: f64, r: V3| sphere(1.0, 24).scale(r[0], r[1], r[2]).translate(x, y, z);
    let k = cfg.pick(0.5, 0.65);
    let mut m = vec![
        hull(&[slab(0.6, 0.0, 1.1), slab(-0.3, 0.0, 2.0)]),
        // pillow, head in a mail hood
        hull(&[ball(-1.8, 8.2, 2.2, v(0.9, 1.5, 0.9)), ball(1.8, 8.2, 2.2, v(0.9, 1.5, 0.9))]),
        ball(0.0, 8.0, 3.3, v(1.3, 1.6, 1.3)),
        // shoulders to hips, skirt to feet
        hull(&[ball(-1.7, 4.8, 2.4, v(1.1, 1.3, 1.2)), ball(1.7, 4.8, 2.4, v(1.1, 1.3, 1.2)), ball(0.0, -0.6, 2.3, v(1.9, 1.2, 1.2))]),
        hull(&[ball(0.0, -0.6, 2.2, v(1.9, 1.2, 1.2)), ball(-1.0, -7.4, 2.1, v(1.2, 0.8, 0.9)), ball(1.0, -7.4, 2.1, v(1.2, 0.8, 0.9))]),
        ball(-1.0, -8.0, 2.6, v(0.75, 0.7, 1.5)),
        ball(1.0, -8.0, 2.6, v(0.75, 0.7, 1.5)),
        // sword on the body: blade, guard, grip, pommel
        bx(-k, k, -7.0, 2.6, 2.4, 3.9),
        bx(-1.7, 1.7, 2.2, 2.2 + 2.0 * k, 2.6, 4.1),
        ball(0.0, 5.0, 3.8, v(0.75, 0.75, 0.75)),
        // hands on the grip
        ball(0.0, 3.6, 3.7, v(1.0, 0.9, 0.7)),
    ];
    for s in [-1.0, 1.0] {
        m.push(hull(&[ball(s * 2.6, 4.6, 2.5, v(0.75, 0.9, 0.9)), ball(s * 2.7, 1.8, 2.5, v(0.7, 0.8, 0.8))]));
        m.push(hull(&[ball(s * 2.7, 1.8, 2.5, v(0.7, 0.8, 0.8)), ball(s * 0.6, 3.4, 3.5, v(0.65, 0.65, 0.6))]));
    }
    union(&m).rotate(0.0, 0.0, -14.0).translate(SC[0] + 2.8, SC[1] - 0.8, ZF + h)
}

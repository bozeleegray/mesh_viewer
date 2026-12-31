//! Smokehouse (2x1). Pieces: base, roof.
//!
//! Detail pass (#2708): a polar bear cub has found the warmest seat in the village and sits on the smoke hole, eyes shut.
//! The smoke now comes out of the door, and with it the fish smoker, on her knees and coughing. A second cub sits on the
//! woodpile and complains that it is its turn. An arctic fox trots off with a fish.
use crate::geom::{rot, v, V3};
use crate::kits::arctic_village::{G, drift, lying_fish, plank_floor, snow_cap};
use crate::kits::desert::basket;
use crate::kits::snow::{icicles, snow_pass};
use crate::kits::swamp::{fish, hearth};
use crate::kits::place::{Local, two_bone};
use crate::kits::village::{T, arange, bx, cyl, cyl_x, diff, hull, make_room, on_face, rod, solid, sphere, union};
use crate::kits::village_masonry::log_walls;
use crate::kits::village_terrain::{SNOW, snow_plate};
use crate::kits::village_walls::{door_leaf, gable_roof};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Field, Op, Sphere, add, sub};
use crate::{Built, Cfg, Manifold, Result};

const H: f64 = G / 2.0;
const S_W: f64 = 28.0;
const S_D: f64 = 16.0;
const S_HW: f64 = 15.0;
const S_CX: f64 = -7.0;
const S_CY: f64 = 1.0;
/// hearth and smoke hole x (cabin-local)
const S_HX: f64 = 2.0;
/// half-size of the smoke hole, thickness of the curb round it and its height over the ridge
const HOLE: f64 = 2.4;
const CURB: f64 = 1.2;
const CURB_H: f64 = 3.2;
/// where the second cub sits; the top row of the woodpile ends at z = 9.0
const PILE_SEAT: V3 = V3([17.0, -1.0, 9.6]);
/// middle of the door
const DOOR_X: f64 = S_CX - 6.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 198;
    let mut rng = Rng::new(seed as u64);
    let mut pieces = vec![("base", smoke_base(cfg, &mut rng)), ("roof", smoke_roof(cfg, &mut Rng::new((seed + 1) as u64)))];
    make_room(&mut pieces, "base", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Meat haunch hanging by a cord from z_top: bone knuckle and shank over a tapering joint.
fn meat(cfg: &Cfg, x: f64, y: f64, z_top: f64, l: f64) -> Manifold {
    let s = sphere(1.0, cfg.seg(20));
    let zk = z_top - 1.2;
    union(&[
        rod(v(x, y, z_top), v(x, y, zk), cfg.r_haft(0.35), 24),
        s.scale(0.7, 0.7, 0.7).translate(x, y, zk - 0.4),
        rod(v(x, y, zk - 0.4), v(x, y, zk - 1.8), cfg.pick(0.5, 0.6), 24),
        hull(&[s.scale(0.9, 0.8, 0.9).translate(x, y, zk - 1.9), s.scale(1.6, 1.3, 1.5).translate(x, y, zk - l + 0.2)]),
    ])
}

/// Chopping block by the woodpile with a hatchet stuck in its top and two split billets beside it.
fn s_block(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let zt = SNOW + 2.8;
    let mut parts = vec![cyl(x, y, SNOW - 0.3, 1.7, 3.1, cfg.seg(20))];
    parts.push(rod(v(x + 0.2, y, zt + 0.5), v(x - 1.8, y - 0.6, zt + 3.4), cfg.r_haft(0.45), cfg.seg(10)));
    let hb = cfg.pick(0.6, 1.0);
    parts.push(hull(&[
        bx(x - 0.4, x + 0.8, y - hb / 2.0, y + hb / 2.0, zt - 0.4, zt + 0.9),
        bx(x + 1.4, x + 1.6, y - hb / 2.0, y + hb / 2.0, zt - 0.8, zt + 1.3),
    ]));
    for (k, [dx, a]) in [[2.6, 20.0], [3.4, -35.0]].into_iter().enumerate() {
        let bil = &cyl_x(0.0, 0.8, 0.9, -1.6, 1.6, 12) ^ &bx(-2.0, 2.0, -1.0, 1.0, 0.1, 2.0);
        parts.push(bil.rotate(0.0, 0.0, a).translate(x + dx, y - 0.6 - k as f64 * 0.6, SNOW - 0.4));
    }
    union(&parts)
}

/// A pair of snowshoes leaning on a wall (face at y = y_wall, shoes on its +y side): oval frames with
/// a cross bar and a solid webbing panel.
fn snowshoes(cfg: &Cfg, x: f64, y_wall: f64) -> Manifold {
    let mut parts = Vec::new();
    let t = cfg.pick(0.7, 1.0);
    for (k, dx) in [-1.9, 1.9].into_iter().enumerate() {
        let fr = sphere(1.0, cfg.seg(24)).scale(1.7, t / 2.0 + 0.2, 4.2);
        let web = fr.scale(0.85, 1.0, 0.9);
        let shoe = union(&[&fr - &web.scale(1.0, 3.0, 1.0), web.scale(1.0, 0.7, 1.0)]);
        let shoe = &shoe ^ &bx(-3.0, 3.0, -2.0, 2.0, -4.4, 4.4);
        let shoe = shoe.rotate(-12.0, 0.0, 0.0).translate(x + dx, y_wall + 1.3 + 0.2 * k as f64, SNOW + 3.9);
        parts.push(shoe);
        // toe bar
        parts.push(bx(x + dx - 1.4, x + dx + 1.4, y_wall + 0.6, y_wall + 1.9, SNOW + 2.0, SNOW + 2.6));
    }
    union(&parts)
}

fn smoke_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (w, d, hw) = (S_W, S_D, S_HW);
    let fz = 0.8;
    let walls = log_walls(cfg, w, d, hw, 1.3, 2.5, 1.6);
    let (du, dw, dh) = (-6.0, 6.0, 12.0);
    let cut = on_face(&bx(du - dw / 2.0, du + dw / 2.0, -4.0, T + 3.0, fz, dh), "front", w, d);
    let lintel = on_face(&cyl_x(-0.4, dh + 0.9, 1.1, du - dw / 2.0 - 1.5, du + dw / 2.0 + 1.5, cfg.seg(20)), "front", w, d);
    let jambs = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            on_face(&bx(du + s * (dw / 2.0 + 0.5) - 0.6, du + s * (dw / 2.0 + 0.5) + 0.6, -1.3, 0.5, 0.0, dh), "front", w, d)
        })
        .collect::<Vec<_>>();
    let leaf = on_face(
        &door_leaf(cfg, du + dw / 2.0 + 1.2, du + dw / 2.0 + 1.2 + dw, fz, dh - 0.3).translate(0.0, -0.8, 0.0),
        "front",
        w,
        d,
    );
    let walls = diff(&union(&[vec![walls, lintel], jambs].concat()), &[cut]);
    let mut inner = vec![plank_floor(cfg, w, d, fz), hearth(cfg, S_HX, 0.0, 2.6, 7, false).translate(0.0, 0.0, fz)];
    let zp = hw - 4.5;
    let pr = cfg.r_haft(0.5);
    for py in [-3.0, 3.0] {
        inner.push(cyl_x(py, zp, pr, -w / 2.0 + 0.8, w / 2.0 - 0.8, cfg.seg(16)));
    }
    let ix = w / 2.0 - T;
    for (k, x) in arange(-ix + 1.6, ix - 1.0, 2.4).into_iter().enumerate() {
        for (j, py) in [-3.0, 3.0].into_iter().enumerate() {
            if (k + j) % 3 == 1 {
                inner.push(meat(cfg, x, py, zp, 4.4));
            } else {
                inner.push(fish(cfg, x, py, zp, 3.6, 0.0));
            }
        }
    }
    let hut = union(&[vec![walls, leaf], inner].concat()).translate(S_CX, S_CY, SNOW - 0.3);
    // firewood stack beside the hut, snow on top
    let stack = log_stack_x(cfg, 10.5, 23.5, -9.5, rng, 1.5, &[5, 4, 3]).translate(0.0, 0.0, SNOW - 0.4);
    let zs = SNOW - 0.4 + 1.5 + 2.0 * 2.2 + 1.5;
    let caps = vec![snow_cap(cfg, 17.0, -3.0, zs - 0.9, 5.6, 3.6, 1.1), drift(cfg, 17.0, 6.0, SNOW - 0.1, 4.5, 1.6, 1.4, 0.0)];
    let drifts = vec![
        drift(cfg, S_CX + 4.0, S_CY + S_D / 2.0 + 1.8, SNOW - 0.1, 6.0, 1.8, 2.0, 0.0),
        drift(cfg, S_CX - S_W / 2.0 - 1.2, S_CY + 3.0, SNOW - 0.1, 3.5, 1.4, 1.6, 90.0),
    ];
    let keep = union(&[
        bx(S_CX - S_W / 2.0 - 2.5, S_CX + S_W / 2.0 + 2.5, S_CY - S_D / 2.0 - 6.0, S_CY + S_D / 2.0 + 3.0, 0.0, 60.0),
        bx(9.0, 25.0, -11.0, 9.0, 0.0, 60.0),
    ]);
    let plate = snow_plate(cfg, G, rng, &keep, 2, 1, Some(H));
    // detail pass: a basket of fish by the door, a chopping block with a hatchet by the woodpile, snowshoes
    // leaning on the back wall
    let mut yard = vec![
        basket(cfg, S_CX - 11.6, S_CY - S_D / 2.0 - 3.0, SNOW - 0.2, 2.0, 2.0, false),
        lying_fish(cfg, S_CX - 12.0, S_CY - S_D / 2.0 - 3.0, SNOW + 1.6, 40.0, 3.4),
        lying_fish(cfg, S_CX - 11.2, S_CY - S_D / 2.0 - 2.7, SNOW + 1.9, -60.0, 3.2),
        s_block(cfg, 3.0, -10.6),
    ];
    // resin only: the frames and webbing are below the FDM minimum
    if !cfg.fdm {
        yard.push(snowshoes(cfg, -12.0, S_CY + S_D / 2.0));
    }
    yard.extend([smoke(cfg), smoker(cfg), waiting_cub(cfg), fox(cfg)].iter().map(|ops| sculpted(cfg, ops)));
    &union(&[vec![plate, hut, stack], caps, drifts, yard].concat()) ^ &bx(-G, G, -H, H, 0.0, 200.0)
}

fn smoke_roof(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (w, d, hw) = (S_W, S_D, S_HW);
    let (roof, info) = gable_roof(cfg, w, d, hw, rng, 45.0, "shingle", 2.2, 1.6, 2.4, "plank", None, None, 3.0, None);
    let r_top = info.ridge_top;
    let tp = 1.0;
    let (hx, hy, c) = (HOLE, HOLE, CURB);
    let z_in = r_top - (hy + c) * tp - 0.5;
    let hole = bx(S_HX - hx, S_HX + hx, -hy, hy, hw - 6.0, r_top + 12.0);
    let curb = &bx(S_HX - hx - c, S_HX + hx + c, -hy - c, hy + c, z_in, r_top + CURB_H)
        - &bx(S_HX - hx, S_HX + hx, -hy, hy, z_in - 1.0, r_top + 13.0);
    debug_assert!(z_in > r_top - T / 45f64.to_radians().cos() - (hy + c) * tp);
    let roof = union(&[diff(&roof, &[hole]), curb]);
    // snow-cover pass (#139): slopes, ridge and curb top
    let mut roof = snow_pass(cfg, &roof, rng);
    // gable_roof eave soffit height
    let sf = cfg.pick(0.9, 1.4);
    // soffit underside (oe = 2.2 at 45 degrees)
    let zs = hw - 2.2 + sf;
    let (ye, xe) = (d / 2.0 + 2.2 - 0.45, w / 2.0 + 1.6 - 1.0);
    for sg in [-1.0, 1.0] {
        roof = union(&[
            roof,
            icicles(cfg, v(-xe, sg * ye, zs), v(xe, sg * ye, zs), rng, 2.0, [1.0, 2.6], Some(hw - 3.0 + 0.3), 0.4, 0.75),
        ]);
    }
    (&roof + &sculpted(cfg, &warm_cub(cfg, r_top))).translate(S_CX, S_CY, SNOW - 0.3)
}

/// Firewood stack with logs along X, laid against a wall face at y_wall (stack toward +y).
fn log_stack_x(cfg: &Cfg, x0: f64, x1: f64, y_wall: f64, rng: &mut Rng, r: f64, rows: &[usize]) -> Manifold {
    let mut logs = Vec::new();
    for (row, &n) in rows.iter().enumerate() {
        let row = row as f64;
        let zc = r + row * (2.0 * r - 0.8);
        for k in 0..n {
            let yc = y_wall + r + row * (r - 0.1) + k as f64 * (2.0 * r - 0.3);
            let (xa, xb) = (x0 + rng.uniform(0.0, 1.0), x1 - rng.uniform(0.0, 1.0));
            let mut lg = cyl_x(yc, zc, r * rng.uniform(0.95, 1.0), xa, xb, cfg.seg(32));
            if !cfg.fdm {
                for xe in [xa, xb] {
                    let ring = &cyl_x(yc, zc, r * 0.55, xe - 0.25, xe + 0.25, 24)
                        - &cyl_x(yc, zc, r * 0.55 - 0.3, xe - 1.0, xe + 1.0, 24);
                    lg = &lg - &ring;
                }
            }
            logs.push(lg);
        }
    }
    &union(&logs) ^ &bx(-200.0, 200.0, -200.0, 200.0, 0.0, 100.0)
}

// ---------------------------------------------------------------- the warmest seat in the village
fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// What the two cubs share: a sitting body with its coat, neck and stub tail. The seat is at z = -1 of the frame.
fn cub_body(cfg: &Cfg, k: &Local, seed: u64) -> Vec<Op> {
    let n = Noise3::new(1.0, seed);
    let amp = cfg.pick(0.18, 0.1);
    let coat = move |p: V3| amp * n.at(v(1.7 * p[0], 1.7 * p[1], 0.5 * p[2]));
    vec![
        add(Displace(k.ell([0.0, 0.0, 2.0], [3.6, 3.4, 3.0]), coat.clone(), 0.2), 0.0),
        add(Displace(k.ell([0.0, -0.3, 3.8], [2.9, 2.7, 2.7]), coat.clone(), 0.2), 0.8),
        add(Displace(k.cone([0.0, -0.2, 4.6], [0.0, -0.5, 6.9], 2.3, 1.95), coat.clone(), 0.2), 0.7),
        add(Displace(k.cone([0.0, -0.5, 7.0], [0.0, -0.8, 8.8], 1.65, 1.45), coat, 0.2), 0.6),
        add(k.sphere([0.0, 3.4, 2.3], 0.85), 0.3),
    ]
}

/// Head of a cub, face toward -y: round ears, short muzzle; `content` shuts the eyes and the mouth, or else it calls out.
fn cub_head(cfg: &Cfg, h: &Local, content: bool) -> Vec<Op> {
    let g = cfg.pick(0.16, 0.24);
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [2.05, 1.95, 1.8]), 0.4),
        add(h.cone([0.0, -1.2, -0.35], [0.0, -2.6, -0.55], 1.15, 0.85), 0.3),
        add(h.ell([0.0, -3.35, -0.25], [0.52, 0.36, 0.4]), 0.05),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([1.05 * s, -0.5, -0.6], [0.9, 1.0, 0.85]), 0.25));
        o.push(add(h.ell([1.5 * s, 0.3, 1.5], [0.7, cfg.pick(0.45, 0.55), 0.7]), 0.12));
        if !cfg.fdm {
            o.push(sub(h.sphere([1.55 * s, -0.25, 1.65], 0.36), 0.05));
        }
        if content {
            o.push(sub(h.vine(&[[0.45 * s, -1.86, 0.35], [0.85 * s, -1.68, 0.62], [1.25 * s, -1.5, 0.35]], &[g; 3]), 0.03));
        } else {
            o.push(add(h.sphere([0.85 * s, -1.5, 0.5], cfg.pick(0.38, 0.45)), 0.03));
            // brow, raised in the middle
            o.push(add(h.cone([0.4 * s, -1.6, 1.15], [1.2 * s, -1.25, 0.85], 0.3, 0.3), 0.1));
        }
    }
    if content {
        let smile = [[-0.95, -1.9, -0.95], [-0.6, -2.9, -1.0], [0.0, -3.3, -0.95], [0.6, -2.9, -1.0], [0.95, -1.9, -0.95]];
        o.push(sub(h.vine(&smile, &[g; 5]), 0.04));
    } else {
        o.push(sub(h.ell([0.0, -3.0, -1.2], [0.52, 0.65, 0.42]), 0.05));
    }
    o
}

/// Foreleg of a cub with the toes of its paw; the toes lie toward `front`.
fn cub_arm(cfg: &Cfg, k: &Local, [shoulder, elbow, paw]: [[f64; 3]; 3], front: [f64; 3]) -> Vec<Op> {
    let mut o = vec![
        add(k.cone(shoulder, elbow, 1.3, 1.0), 0.4),
        add(k.cone(elbow, paw, 1.0, 0.8), 0.25),
        add(k.sphere(paw, 0.95), 0.2),
    ];
    let (f, side) = (V3(front).unit(), V3(front).cross(v(0.3, 0.2, 1.0)).unit());
    for d in [-0.55, 0.0, 0.55] {
        o.push(add(k.sphere((V3(paw) + f * 0.75 + side * d).0, cfg.pick(0.36, 0.42)), 0.06));
    }
    o
}

/// The cub on the smoke hole (frame of the roof), facing the front: its rump closes the hole, its legs hang over the curb,
/// both paws lie on its belly.
fn warm_cub(cfg: &Cfg, r_top: f64) -> Vec<Op> {
    let k = Local::new(v(S_HX, 0.0, r_top + CURB_H - 0.2), rot(0.0, 0.0, 0.0), 1.0);
    let mut o = cub_body(cfg, &k, 2708);
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([1.9 * s, -0.8, 1.8], [2.4 * s, -3.4, 1.9], 1.6, 1.3), 0.4));
        o.push(add(k.cone([2.4 * s, -3.4, 1.9], [2.4 * s, -4.2, -1.0], 1.25, 0.95), 0.3));
        let f = Local::new(k.p(2.45 * s, -4.7, -1.6), k.r * rot(0.0, 0.0, 12.0 * s), 1.0);
        o.push(add(f.ell([0.0, 0.0, 0.0], [1.0, 1.25, 0.8]), 0.25));
        for x in [-0.55, 0.0, 0.55] {
            o.push(add(f.sphere([x, -1.1 + 0.4 * x * x, -0.05], cfg.pick(0.36, 0.42)), 0.05));
        }
        o.extend(cub_arm(cfg, &k, [[2.0 * s, -0.9, 6.5], [3.2 * s, -1.6, 4.4], [1.35 * s, -3.0, 4.5]], [-s, -0.2, 0.0]));
    }
    o.extend(cub_head(cfg, &Local::new(k.p(0.0, -1.0, 9.9), k.r * rot(-12.0, 0.0, -8.0), 1.0), true));
    o
}

/// The cub on the woodpile, turned to the roof: one paw on the logs, the other one up, its soles toward the hut.
fn waiting_cub(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(PILE_SEAT, rot(0.0, 0.0, -75.0), 1.0);
    let mut o = cub_body(cfg, &k, 2709);
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([1.9 * s, -0.8, 1.6], [2.4 * s, -3.0, 1.3], 1.6, 1.3), 0.4));
        o.push(add(k.cone([2.4 * s, -3.0, 1.3], [2.4 * s, -4.6, 0.35], 1.25, 0.95), 0.3));
        // sole with its pads
        o.push(add(k.ell([2.45 * s, -4.9, 0.4], [1.05, 0.8, 1.2]), 0.25));
        o.push(add(k.ell([2.45 * s, -5.55, 0.05], [0.6, 0.35, 0.45]), 0.04));
        for x in [-0.6, 0.0, 0.6] {
            o.push(add(k.sphere([2.45 * s + x, -5.2, 1.35 - 0.5 * x * x], cfg.pick(0.38, 0.45)), 0.05));
        }
    }
    o.extend(cub_arm(cfg, &k, [[2.0, -0.9, 6.5], [3.3, -0.7, 3.6], [3.6, -1.6, 0.15]], [0.2, -1.0, -0.2]));
    o.extend(cub_arm(cfg, &k, [[-2.0, -0.9, 6.5], [-3.5, -2.4, 7.4], [-2.9, -4.3, 9.9]], [0.1, -0.5, 1.0]));
    o.extend(cub_head(cfg, &Local::new(k.p(0.0, -1.0, 9.9), k.r * rot(-32.0, 0.0, 0.0), 1.0), false));
    o
}

/// The smoke that cannot leave through the roof: it rolls out under the lintel, below the icicles of the eave.
fn smoke(cfg: &Cfg) -> Vec<Op> {
    let puffs = [
        (-2.1, -7.6, 12.3, 1.3),
        (-0.7, -7.4, 12.6, 1.2),
        (0.8, -7.6, 12.6, 1.2),
        (2.1, -7.6, 12.2, 1.3),
        (-2.8, -8.6, 11.3, 1.0),
        (2.7, -8.6, 11.4, 1.0),
        (1.9, -9.0, 12.6, 0.9),
        (-1.7, -8.9, 12.7, 0.85),
        (3.4, -9.2, 12.3, 0.7),
    ];
    puffs.iter().map(|&(x, y, z, r)| add(Sphere(v(DOOR_X + x, y, z), r), cfg.pick(0.1, 0.25))).collect()
}

/// The fish smoker (`fish_smoker`) on her knees in the low door: one mitten on the snow, the other one before her mouth.
fn smoker(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(DOOR_X, 0.0, 0.0), rot(0.0, 0.0, 0.0), 1.0);
    let mut o = vec![
        // hips, back and shoulders in a thick coat; its fur collar
        add(k.ell([0.0, -4.6, 4.7], [2.5, 2.0, 2.0]), 0.0),
        add(k.cone([0.0, -5.0, 5.4], [0.0, -7.7, 8.0], 2.1, 2.1), 0.5),
        add(k.ell([0.0, -8.2, 8.3], [2.7, 1.8, 1.8]), 0.5),
        add(k.ell([0.0, -8.7, 9.4], [1.8, 1.6, 0.9]), 0.15),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([1.2 * s, -4.8, 4.4], [1.4 * s, -8.3, 3.4], 1.6, 1.5), 0.4));
        o.push(add(k.cone([1.4 * s, -8.3, 3.1], [1.3 * s, -4.2, 3.3], 1.1, 0.95), 0.2));
    }
    let arms = [([-2.4, -8.7, 8.4], [-2.2, -11.0, 2.6], v(-0.8, 0.5, 0.0)), ([2.4, -8.7, 8.4], [0.5, -11.5, 9.1], v(0.5, -0.1, -1.0))];
    for (shoulder, hand, pole) in arms {
        let (shoulder, hand) = (k.at(V3(shoulder)), k.at(V3(hand)));
        let (elbow, _) = two_bone(shoulder, hand, 3.6, 3.5, pole);
        o.push(add(Sphere(shoulder, 1.25), 0.3));
        o.push(add(Cone(shoulder, elbow, 1.2, 1.0), 0.25));
        o.push(add(Cone(elbow, hand, 1.0, 0.75), 0.2));
        // cuff and mitten with its thumb
        o.push(add(Cone(elbow.lerp(hand, 0.62), elbow.lerp(hand, 0.74), 1.0, 1.0), 0.06));
        o.push(add(Sphere(hand, 0.95), 0.15));
        o.push(add(Sphere(hand + v(0.75, -0.1, 0.4), 0.45), 0.12));
    }

    let h = Local::new(k.p(0.0, -9.6, 11.1), rot(8.0, 0.0, 0.0), 1.0);
    o.extend([
        add(h.ell([0.0, 0.0, 0.0], [1.6, 1.75, 1.85]), 0.15),
        add(h.ell([0.0, -0.5, -1.05], [1.15, 1.15, 0.95]), 0.25),
        add(h.cone([0.0, -1.65, 0.25], [0.0, -2.0, -0.25], 0.32, 0.42), 0.08),
    ]);
    for s in [-1.0, 1.0] {
        // cheek blown up, eye squeezed shut under the brow
        o.push(add(h.ell([0.85 * s, -1.15, -0.55], [0.6, 0.55, 0.6]), 0.15));
        o.push(add(h.sphere([0.68 * s, -1.35, 0.3], 0.38), 0.05));
        let t = cfg.r_feature(0.32);
        o.push(add(h.cone([0.35 * s, -1.6, 0.68], [1.15 * s, -1.2, 0.95], t, t), 0.06));
        if !cfg.fdm {
            o.push(sub(h.cone([0.4 * s, -1.72, 0.18], [1.05 * s, -1.5, 0.35], 0.12, 0.12), 0.03));
            // the marks of her sooty fingers
            for z in [-0.4, -0.72] {
                o.push(sub(h.cone([0.75 * s, -1.72, z], [1.25 * s, -1.45, z - 0.08], 0.1, 0.1), 0.03));
            }
        }
    }
    // headscarf, its edge round the face, the knot and two ends at the nape
    o.push(add(h.ell([0.0, 0.45, 0.35], [1.95, 1.8, 1.9]), 0.05));
    let edge = [[-1.4, -0.7, -1.4], [-1.75, -0.7, 0.0], [-1.1, -1.15, 1.2], [0.0, -1.35, 1.5], [1.1, -1.15, 1.2], [1.75, -0.7, 0.0], [1.4, -0.7, -1.4]];
    o.push(add(h.vine(&edge, &[0.38; 7]), 0.06));
    o.push(add(h.sphere([0.0, 2.1, -0.8], 0.65), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(h.cone([0.2 * s, 2.1, -0.9], [0.95 * s, 2.0, -2.3], 0.45, 0.5), 0.1));
    }
    o
}

/// The arctic fox in front of the open door leaf, on its way to the right, a fish across its jaws.
fn fox(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(-5.0, -10.7, SNOW), rot(0.0, 0.0, 90.0), 1.0);
    let leg = cfg.r_haft(0.48);
    let mut o = vec![
        add(k.cone([0.0, 1.7, 2.6], [0.0, -1.2, 2.7], 1.05, 1.0), 0.0),
        add(k.ell([0.0, -1.3, 2.6], [1.05, 1.0, 1.15]), 0.3),
        add(k.cone([0.0, -1.3, 3.0], [0.0, -2.2, 3.8], 0.9, 0.8), 0.3),
        // the brush is longer than the back
        add(k.vine(&[[0.0, 2.2, 2.9], [0.0, 3.0, 2.9], [0.0, 3.7, 2.6], [0.0, 4.2, 2.1]], &[0.5, 0.85, 0.85, 0.5]), 0.15),
    ];
    // (side, hip, paw): the pairs step crosswise
    for (s, hip, paw) in [(-1.0, -1.3_f64, -2.1), (1.0, -1.3, -0.8), (-1.0, 1.6, 2.3), (1.0, 1.6, 1.0)] {
        let (top, end) = ([0.5 * s, hip, 2.2], [0.55 * s, paw, 0.25]);
        let knee = [0.6 * s, (hip + paw) / 2.0 - 0.15 * hip.signum(), 1.2];
        o.push(add(k.cone(top, knee, 0.75, leg), 0.2));
        o.push(add(k.cone(knee, end, leg, leg), 0.08));
        o.push(add(k.ell([end[0], end[1] - 0.12, 0.2], [0.5, 0.6, 0.4]), 0.08));
    }
    // a look at the viewer
    let h = Local::new(k.p(0.0, -2.4, 4.1), k.r * rot(0.0, 0.0, -20.0), 1.0);
    o.extend([
        add(h.ell([0.0, 0.0, 0.0], [1.1, 1.05, 1.0]), 0.2),
        add(h.cone([0.0, -0.7, -0.15], [0.0, -1.7, -0.3], 0.62, 0.42), 0.2),
        add(h.sphere([0.0, -2.05, -0.18], 0.3), 0.04),
        // fish: body and tail fin
        add(h.ell([0.15, -1.5, -0.8], [1.25, cfg.pick(0.46, 0.55), 0.6]), 0.03),
        add(h.cone([1.1, -1.5, -0.8], [1.8, -1.5, -0.45], cfg.r_feature(0.32), cfg.r_feature(0.32)), 0.06),
        add(h.cone([1.1, -1.5, -0.8], [1.8, -1.5, -1.2], cfg.r_feature(0.32), cfg.r_feature(0.32)), 0.06),
    ]);
    for s in [-1.0, 1.0] {
        o.push(add(h.cone([0.6 * s, 0.1, 0.65], [0.78 * s, 0.2, 1.45], 0.46, cfg.r_feature(0.3)), 0.08));
        o.push(add(h.sphere([0.5 * s, -0.86, 0.28], cfg.pick(0.24, 0.32)), 0.02));
    }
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

    /// Each guest is one body, reaches into what it sits or stands on, stays on the plate and clear of the roof and of
    /// the things in the yard.
    #[test]
    fn the_guests_have_their_places() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            // the cub closes the smoke hole and rests on the curb on all four sides
            let r_top = S_HW + S_D / 2.0 + 2.4 * 2f64.sqrt();
            let cub = sculpted(cfg, &warm_cub(cfg, r_top));
            assert_eq!(bodies(&cub), 1, "cub on the roof, fdm {fdm}");
            let z = r_top + CURB_H;
            for a in [0.0, 90.0, 180.0, 270.0] {
                let side = bx(-1.0, 1.0, HOLE, HOLE + CURB, z - 1.0, z).rotate(0.0, 0.0, a).translate(S_HX, 0.0, 0.0);
                assert!((&cub ^ &side).volume() > 0.02, "curb at {a}, fdm {fdm}");
            }
            assert!(bounds(&cub)[2] > r_top - 1.0, "feet in the roof, fdm {fdm}");

            // seat of the second cub: the woodpile as in `smoke_base`
            let pile = log_stack_x(cfg, 10.5, 23.5, -9.5, &mut Rng::new(1), 1.5, &[5, 4, 3]).translate(0.0, 0.0, SNOW - 0.4);
            let plate = bx(-G, G, -H, H, 0.0, SNOW);
            let lintel = cyl_x(S_CY - S_D / 2.0 - 0.4, 12.9 + SNOW - 0.3, 1.1, DOOR_X - 4.5, DOOR_X + 4.5, 20);
            let parts = [
                ("cub", sculpted(cfg, &waiting_cub(cfg)), pile),
                ("smoke", sculpted(cfg, &smoke(cfg)), lintel),
                ("smoker", sculpted(cfg, &smoker(cfg)), plate.clone()),
                ("fox", sculpted(cfg, &fox(cfg)), plate),
            ];
            for (name, m, ground) in &parts {
                assert_eq!(bodies(m), 1, "{name}, fdm {fdm}");
                assert!((m ^ ground).volume() > 0.05, "{name} floats, fdm {fdm}");
                let b = bounds(m);
                assert!(b[0] > -G && b[1] > -H && b[3] < G && b[4] < H && b[2] > 0.8, "{name} {b:?}, fdm {fdm}");
                // beside the roof or below its eave and icicles
                assert!(b[0] > S_CX + S_W / 2.0 + 1.7 || b[5] < 14.0, "{name} {b:?} is in the roof, fdm {fdm}");
                assert!((m ^ &s_block(cfg, 3.0, -10.6)).is_empty(), "{name} in the chopping block, fdm {fdm}");
            }
            assert!((&parts[2].1 ^ &parts[3].1).is_empty(), "smoker and fox, fdm {fdm}");
        }
    }
}

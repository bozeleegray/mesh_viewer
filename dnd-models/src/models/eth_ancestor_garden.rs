//! Ancestors' Garden (#1506), 2x2. One piece.
//!
//! Detail pass (#2701): a goblin has come for the offerings. The old lady they belong to, spectacles on her nose and a knitting
//! needle through her bun, leans out of her memorial, has him by the ear and shakes a finger at him. He stands on tiptoe on a
//! stone of his own, one hand on the ear, a candle in the other; his sack with the rest of the loot lies in the mist. On the
//! bench the ghost of a mouse sleeps against the ghost of the cat.
use crate::geom::{V3, linspace, rot, v};
use crate::kits::eth::{Drift, bank, curl, drift, extrude, mark, mist_plate, sector, spirit, star, upright, wisp};
use crate::kits::eth_house::{LIM2, fade, lantern, star_disc, star_finial};
use crate::kits::goblin::{Mood, Trunk, foot_ops, grip_hand_ops, head_ears};
use crate::kits::limbs::FlatCone;
use crate::kits::place::{Local, two_bone};
use crate::kits::sculpt::vine;
use crate::kits::underdark::{Area, PH, ball, crystal, filled, frustum, lathe, polar, turn};
use crate::kits::village::{bx, chain, cone, cyl, diff, hull_points, union};
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::sdf::{Cone, Field, Op, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Middle of the paved circle, wide enough for a 25 mm base.
const C: [f64; 2] = [7.6, -9.0];
/// Its radius.
const RC: f64 = 13.4;
/// Top of the garden wall.
const ZW: f64 = PH + 9.0;
/// The memorial of the old lady: x, y, radius, height.
const HERS: [f64; 4] = [-19.0, -5.6, 2.9, 17.0];
/// The stone the thief stands on: x, y, radius; its top.
const STONE: [f64; 3] = [-10.0, -11.6, 3.2];
const Z_STONE: f64 = PH + 0.7;
/// His sack: x, y.
const SACK: [f64; 2] = [-15.4, -16.2];

/// Direction from p to the middle of the circle, 0 = front.
fn facing(p: [f64; 2]) -> f64 {
    (C[0] - p[0]).atan2(p[1] - C[1]).to_degrees()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1506;
    let mut rng = Rng::new(seed);
    let l = LIM2;
    let mut ops = Vec::new();
    for [x, y, q, h] in [
        [-22.4, -13.4, 3.2, 3.0],
        [23.0, -22.6, 3.6, 3.8],
        [-22.0, 4.8, 3.4, 3.6],
        [-9.6, 21.0, 3.6, 3.4],
        [3.8, 20.6, 3.4, 3.0],
        [16.8, 10.0, 3.0, 2.8],
        [-22.6, -23.0, 3.0, 2.6],
    ] {
        ops.extend(bank(x, y, q, h, &mut rng, 6));
    }
    let stones = [[-17.4, -21.6, 3.0], [-11.8, -19.6, 2.7], [-6.4, -17.4, 2.8]];
    let mut flat = vec![Area::Disc([C[0], C[1], RC + 0.4])];
    flat.extend(stones.iter().chain(&[STONE]).map(|&[x, y, r]| Area::Disc([x, y, r + 0.3])));
    let plate = mist_plate(
        cfg,
        2,
        2,
        seed,
        &flat,
        &[[-14.6, -11.6, 3.8, 1.0], [-3.0, 10.4, 3.4, -1.0], [22.0, 1.6, 3.0, 1.0]],
        ops,
        0.3,
    )?;
    let mut parts = vec![plate, wall(cfg, &mut rng), circle(cfg)];
    // stepping stones, every one a little different
    for (k, [x, y, r]) in stones.into_iter().enumerate() {
        let stone = cone(0.0, 0.0, PH - 0.8, r + 0.3, r, 1.5, 9).scale(1.0, 0.86, 1.0).rotate(0.0, 0.0, 27.0 * k as f64);
        parts.push(stone.translate(x, y, 0.0));
        let s = star(cfg, r * 0.6, 4, 0.4);
        parts.push(extrude(&s, PH + 0.3, PH + 1.05).rotate(0.0, 0.0, 20.0 * k as f64).translate(x, y, 0.0));
    }
    parts.push(his_stone());
    // the five memorials: x, y, radius, height
    for (k, [x, y, r, h]) in [
        HERS,
        [-17.0, 15.2, 3.3, 24.0],
        [-3.4, 18.2, 3.0, 19.0],
        [10.4, 17.4, 3.2, 21.5],
        [20.4, 8.0, 2.8, 15.5],
    ]
    .into_iter()
    .enumerate()
    {
        parts.push(turn(&memorial(cfg, r, h, k, &mut rng), 0.0, 0.0, facing([x, y])).translate(x, y, 0.0));
    }
    parts.push(bench(cfg));
    parts.push(spirits(cfg)?);
    for ops in [old_lady(cfg), thief(cfg), loot(cfg), mouse(cfg)] {
        parts.push(sculpted(cfg, &ops)?);
    }
    // ribbons of mist wind up round both of them
    for (x, y, a0) in [(-12.4, 5.2, 60.0), (3.8, 10.6, 200.0)] {
        for k in 0..2 {
            let p = |a: f64, r: f64, z: f64| -> V3 {
                let [px, py] = polar(x, y, r, a0 + 180.0 * k as f64 + a);
                v(px, py, z)
            };
            parts.push(wisp(cfg, &[p(0.0, 5.0, PH), p(60.0, 4.0, PH + 2.2), p(130.0, 3.3, PH + 5.4), p(200.0, 2.9, PH + 9.0)], 1.2, 0.7, 14));
        }
    }
    parts.extend([
        drift(
            cfg,
            &[v(13.0, 24.0, PH + 2.0), v(18.6, 23.6, 8.0), v(22.6, 21.6, 14.5), v(21.4, 17.8, 21.0)],
            &mut rng,
            Drift { n: 4, size: [4.2, 2.4], r: 1.0, end: 5.0, ang: 180.0 },
        ),
        drift(
            cfg,
            &[v(9.6, 24.0, PH + 6.0), v(13.4, 23.4, 13.0), v(17.4, 22.6, 17.6)],
            &mut rng,
            Drift { n: 2, size: [3.4, 2.4], r: 0.9, end: 3.8, ang: 0.0 },
        ),
        curl(cfg, v(22.8, -21.0, PH + 0.8), 6.6, 100.0, 0.95),
        curl(cfg, v(-21.8, 3.4, PH + 0.8), 6.0, 90.0, 0.9),
        curl(cfg, v(-9.6, 20.4, PH + 0.8), 5.4, 0.0, 0.9),
    ]);
    filled(vec![("garden", &union(&parts) ^ &bx(-l, l, -l, l, 0.0, 90.0))])
}

/// Paved circle: a star inlay in a ring of small stars, level enough for a base.
fn circle(cfg: &Cfg) -> Manifold {
    let [x, y] = C;
    let mut m = vec![star_disc(cfg, x, y, PH, RC, 0.35, true, 22.5)];
    for k in 0..8 {
        let a = 45.0 * k as f64;
        let [px, py] = polar(x, y, RC - 2.7, a);
        m.push(extrude(&star(cfg, 1.3, 4, 0.4), PH - 0.4, PH + 0.35).rotate(0.0, 0.0, a).translate(px, py, 0.0));
    }
    union(&m)
}

/// Garden wall along the left side and the rear, with pointed openings and a sloped coping; its right end breaks up.
fn wall(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (o, t) = (LIM2 - 0.1, 2.3);
    // a run along x from a to b, its outer face at y = o; turned for the left side
    let run = |a: f64, b: f64, n: usize| {
        let step = (b - a) / n as f64;
        let mut cut = Vec::new();
        let mut add = Vec::new();
        for k in 0..n {
            let u = a + step * (k as f64 + 0.5);
            cut.push(pointed_shape(cfg, u, PH + 2.0, step - 2.2, 5.8, o - t - 1.0, o + 1.0, 0.0, None));
            // a star on every pier, inside and outside
            if k > 0 {
                let s = star(cfg, 0.95, 4, 0.4);
                for y in [o - t - 0.35, o - 0.4] {
                    add.push(upright(&s, y, y + 0.75).translate(u - step / 2.0, 0.0, PH + 7.6));
                }
            }
        }
        let coping = hull_points(
            &[a, b]
                .into_iter()
                .flat_map(|x| {
                    [[o - t, ZW - 0.6], [o - t - 0.6, ZW], [o - t - 0.6, ZW + 0.5], [o - t / 2.0, ZW + 1.5], [o + 0.1, ZW + 0.5], [o + 0.1, ZW - 0.6]]
                        .into_iter()
                        .map(move |[y, z]| v(x, y, z))
                })
                .collect::<Vec<_>>(),
        );
        union(&[vec![diff(&bx(a, b, o - t, o, PH - 0.6, ZW), &cut), coping], add].concat())
    };
    let pier = |x: f64, y: f64, h: f64| {
        union(&[
            bx(x - 1.8, x + 1.8, y - 1.8, y + 1.8, PH - 0.6, h),
            frustum(&[x - 1.8, x + 1.8, y - 1.8, y + 1.8], h - 0.01, &[x - 0.7, x + 0.7, y - 0.7, y + 0.7], h + 1.5),
            star_finial(cfg, x, y, h + 1.4, 2.2, 0.9),
        ])
    };
    let m = union(&[run(-o, o, 10), run(-14.0, o, 8).rotate(0.0, 0.0, 90.0)]);
    let m = fade(
        &m,
        [o, o],
        [PH - 0.5, ZW + 2.0],
        &|z: f64| 5.0 + 1.3 * (z - PH).max(0.0),
        rng,
        [4.2, 4.2, 3.0],
        0.0,
        2.0,
        [-1.0, -1.0],
        t + 0.8,
    );
    union(&[m, pier(-23.4, 23.4, PH + 14.0), pier(-23.4, -13.4, PH + 15.0), lantern(cfg, -23.2, -14.9, PH + 13.4, 4.0, 0.0, 1.0)])
}

/// Memorial, its face to the front: a flat, tall crystal on two six-sided steps with an invented mark on either side,
/// smaller crystals at its foot and an offering.
fn memorial(cfg: &Cfg, r: f64, h: f64, k: usize, rng: &mut Rng) -> Manifold {
    let z = PH + 2.6;
    let mut m = vec![
        cone(0.0, 0.0, PH - 0.8, r + 1.3, r + 1.1, 2.1, 6),
        cone(0.0, 0.0, PH + 1.2, r + 0.8, r + 0.4, 1.5, 6),
        cone(0.0, 0.0, z - 0.2, r * 0.9, r, h * 0.72 + 0.2, 6),
        cone(0.0, 0.0, z + h * 0.72 - 0.01, r, r * 0.16, h * 0.28, 6),
    ];
    for [s, q, e] in [[-1.0, 0.95, 0.34], [1.0, 0.8, 0.24], [1.0, 0.75, 0.4]] {
        let y = if e > 0.3 { 0.8 } else { -0.7 };
        m.push(crystal(cfg, s * r * 0.95, y, z - 0.6, q, h * e, rng.uniform(4.0, 9.0), s * 90.0, rng.uniform(0.0, 60.0)));
    }
    let m = union(&m).scale(1.3, 0.85, 1.0);
    // the marks lie on the flat faces, which lean out a little
    let (zm, f) = (z + h * 0.42, 0.85 * 0.866 * r * 0.958);
    let relief = |k: usize| mark(cfg, k, r * 0.56, -f - 0.5, -f + 0.6).translate(0.0, 0.0, zm);
    let sign = upright(&star(cfg, r * 0.36, 4, 0.4), -f - 0.5, -f + 0.7).translate(0.0, 0.0, z + h * 0.16);
    let mut out = vec![m, relief(k), turn(&relief(k + 1), 0.0, 0.0, 180.0), sign.clone(), turn(&sign, 0.0, 0.0, 180.0)];
    // on the step in front: candle, bowl or flowers
    let (y, zs) = (-0.85 * 0.866 * (r + 1.1) + 0.3, PH + 1.2);
    out.push(match k % 3 {
        0 => {
            let c = cfg.pick(0.6, 0.75);
            union(&[
                cyl(1.4, y, zs - 0.4, c, 2.6, 14),
                ball(cfg, 1.4, y, zs + 2.4, c, [0.9, 0.9, 1.6], 12),
                cyl(-0.2, y, zs - 0.4, c, 1.7, 14),
                ball(cfg, -0.2, y, zs + 1.5, c, [0.9, 0.9, 1.6], 12),
            ])
        }
        1 => lathe(cfg, &[[0.0, -0.4], [0.8, -0.4], [0.8, 0.4], [1.6, 1.3], [1.6, 1.8], [0.0, 2.2]], -0.9, y, zs, 20),
        _ => {
            let e = cfg.pick(0.6, 0.75);
            union(&[-0.9, 0.0, 0.9].map(|x| ball(cfg, x, y + 0.1 * x.abs(), zs + 0.3 + 0.35 * (1.0 - x.abs()), e, [1.0, 1.0, 1.1], 12)))
        }
    });
    union(&out)
}

/// Where on the circle the cat sleeps, degrees; it is turned by the same angle.
const CAT: f64 = 240.0;

/// Curved bench along the circle with pointed knee holes and stars on both sides of its back. The ghost of a cat sleeps on it.
fn bench(cfg: &Cfg) -> Manifold {
    let [x, y] = C;
    let (a0, a1) = (206.0, 262.0);
    let zs = PH + 5.0;
    let ring = |r0: f64, r1: f64, z0: f64, z1: f64, g: f64| sector(x, y, r0, r1, a0, a1, z0, z1, g);
    let mut holes = Vec::new();
    let mut stars = Vec::new();
    for k in 0..4 {
        let a = a0 + (a1 - a0) * (k as f64 + 0.5) / 4.0;
        holes.push(turn(&pointed_shape(cfg, 0.0, PH + 0.6, 2.6, 3.2, -16.6, -14.0, 0.0, None), x, y, a));
        let s = star(cfg, 1.15, 8, 0.4);
        for (y0, y1) in [(-18.0, -17.0), (-18.9, -18.0)] {
            stars.push(turn(&upright(&s, y0, y1).translate(0.0, 0.0, zs + 1.9), x, y, a));
        }
    }
    let m = union(&[
        diff(&ring(15.4, 18.0, PH - 0.6, zs - 0.8, 0.5), &holes),
        ring(15.1, 18.3, zs - 1.1, zs - 0.79, 0.2),
        ring(14.8, 18.6, zs - 0.8, zs, 0.0),
        ring(17.3, 18.6, zs - 0.1, zs + 3.6, 0.0),
        ring(17.0, 18.8, zs + 3.2, zs + 3.9, 0.0),
    ]);
    let [cx, cy] = polar(x, y, 16.1, CAT);
    let e = cfg.pick(0.55, 0.7);
    let tail = [[1.5, 0.3], [1.3, -0.7], [0.4, -1.15], [-0.6, -1.1]].map(|[a, b]| v(a, b, 0.45));
    let cat = union(&[
        ball(cfg, 0.2, 0.0, 0.5, 1.5, [1.0, 0.75, 0.75], 24),
        ball(cfg, -1.3, -0.3, 0.7, 0.85, [1.0, 1.0, 0.9], 18),
        cone(-1.65, -0.65, 1.15, e, 0.3, 0.9, 10),
        cone(-1.35, 0.15, 1.15, e, 0.3, 0.9, 10),
        chain(&tail, &[e], 12),
    ]);
    union(&[vec![m], stars, vec![turn(&cat, 0.0, 0.0, CAT).translate(cx, cy, zs)]].concat())
}

/// Two ancestors who have risen from the mist: one reaches over the bench to stroke the cat, one bids the visitor welcome.
fn spirits(cfg: &Cfg) -> Result<Manifold> {
    let foot = |x: f64, y: f64, z: f64| -> Vec<Op> {
        vec![add(Cone(v(x, y, PH - 0.4), v(x, y, PH + 3.4), 4.4, 2.9), 0.0), add(Cone(v(x, y, PH + 3.0), v(x, y, z), 2.9, 3.0), 1.4)]
    };
    let mut ops = foot(-12.4, 5.2, PH + 7.0);
    ops.extend(spirit(
        cfg,
        v(-11.6, 4.6, 23.0),
        54.0,
        16.0,
        0.95,
        0.0,
        &[
            (1.0, v(-9.0, 4.4, 14.6), v(-7.0, -0.1, 12.0), v(0.35, -0.3, -0.8)),
            (-1.0, v(-15.0, 0.9, 14.6), v(-12.0, 0.6, 15.4), v(0.8, -0.5, 0.3)),
        ],
        v(-12.4, 5.2, PH + 7.0),
    ));
    let mut two = foot(3.8, 10.6, PH + 8.0);
    two.extend(spirit(
        cfg,
        v(4.0, 10.0, 25.4),
        11.0,
        -4.0,
        0.98,
        0.25,
        &[
            (-1.0, v(-1.8, 9.4, 17.2), v(-3.0, 6.2, 21.0), v(-0.6, -0.6, 0.6)),
            (1.0, v(9.2, 11.0, 17.2), v(11.2, 7.8, 21.0), v(0.6, -0.6, 0.6)),
        ],
        v(3.8, 10.6, PH + 8.0),
    ));
    let solid = |ops: &[Op]| Field::from_ops(ops, cfg.vox(0.16), 1.0).to_solid();
    Ok(&solid(&ops)? + &solid(&two)?)
}

// ---------------------------------------------------------------- a thief among the offerings
fn sculpted(cfg: &Cfg, ops: &[Op]) -> Result<Manifold> {
    Field::from_ops(ops, cfg.vox(0.1), 0.6).to_solid()
}

/// Stepping stone beside the mist eddy, before the old lady's memorial.
fn his_stone() -> Manifold {
    let [x, y, r] = STONE;
    cone(0.0, 0.0, PH - 0.8, r + 0.3, r, 1.5, 9).scale(1.0, 0.95, 1.0).rotate(0.0, 0.0, 12.0).translate(x, y, 0.0)
}

/// Frame of the thief: he faces the front, a little to his left; the soles are at the origin.
fn thief_frame() -> Local {
    Local::new(v(STONE[0], STONE[1], Z_STONE), rot(0.0, 0.0, 15.0), 1.0)
}

/// His head, pulled over to the right by the ear.
fn thief_head() -> Local {
    let k = thief_frame();
    Local::new(k.p(-0.35, -0.35, 12.35), k.r * rot(4.0, 16.0, 0.0), 0.92)
}

/// Tip of his right ear in the frame of his head: out, back, up.
const EAR: [f64; 3] = [3.0, 1.5, 3.6];

/// The old lady, smaller than the other spirits. She comes out of the front of the crystal and stoops over the thief.
fn old_lady(cfg: &Cfg) -> Vec<Op> {
    const S: f64 = 0.8;
    let c = v(-15.0, -8.3, 22.8);
    let (yaw, pitch) = (56.0, 24.0);
    let l = Local::new(c, rot(0.0, 0.0, yaw) * rot(pitch, 0.0, 0.0), S);
    // point before the crystal, d in front of its axis
    let before = |d: f64, z: f64| {
        let [x, y] = polar(HERS[0], HERS[1], d, facing([HERS[0], HERS[1]]));
        v(x, y, z)
    };
    // she drifts out of the stone in a point, clear of the candles on its step
    let root = before(0.8, 11.0);
    let mut o = vec![add(Cone(before(1.0, 7.4), root, 0.9, 3.3 * S), 0.0)];
    // right hand: the ear between her fingers
    let tip = thief_head().p(-EAR[0], EAR[1], EAR[2]);
    let palm = v(0.62, -0.2, -0.6).unit();
    let hand = tip - palm * 1.2;
    let (elbow, _) = two_bone(l.p(-2.6, 0.9, -4.4), hand, 4.3, 4.1, v(-0.4, -0.8, -0.4));
    o.extend(spirit(cfg, c, yaw, pitch, S, 0.0, &[(-1.0, elbow, hand, palm)], root));

    // left hand: a fist with the first finger up
    let (shoulder, fist) = (l.p(2.6, 0.9, -4.4), l.p(3.6, -3.6, -1.2));
    let (elbow, _) = two_bone(shoulder, fist, 3.6, 3.5, v(0.6, 0.5, -0.8));
    let finger = cfg.pick(0.4, 0.6);
    o.push(add(Cone(shoulder, elbow, 1.35 * S, 1.05 * S), 0.6));
    o.push(add(Cone(elbow, fist, 1.05 * S, cfg.pick(0.72, 0.8)), 0.3));
    o.push(add(Cone(elbow - v(0.0, 0.0, 0.3), elbow - v(0.0, 0.0, 2.4), 0.9 * S, cfg.pick(0.4, 0.55)), 0.7));
    let f = Local::new(fist + v(0.0, 0.0, 0.5), rot(0.0, 0.0, yaw), 1.0);
    o.push(add(f.ell([0.0, 0.0, 0.0], [0.95, 0.85, 0.95]), 0.25));
    o.push(add(f.cone([-0.5, -0.3, 0.5], [-0.65, -0.5, 3.1], finger, finger * 0.9), 0.12));
    for x in cfg.choose(vec![-0.05, 0.4, 0.85], vec![0.35]) {
        o.push(add(f.cone([x, -0.8, 0.55], [x, -0.95, -0.25], finger * 0.9, finger * 0.9), 0.05));
    }
    o.push(add(f.cone([-0.85, -0.2, -0.2], [-0.3, -1.1, 0.1], finger, finger), 0.08));

    // shawl with a knot
    o.push(add(l.ell([0.0, 0.8, -5.7], [3.9, 2.5, 1.1]), 0.15));
    o.push(add(l.sphere([0.0, -1.8, -5.5], 0.65), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(l.cone([0.0, -1.8, -5.6], [0.75 * s, -2.0, -7.3], 0.45, 0.6), 0.1));
    }
    // bun with a knitting needle
    o.push(add(l.sphere([0.0, 2.6, 2.0], 1.4), 0.12));
    let needle = cfg.r_haft(0.4);
    o.push(add(Cone(l.p(-2.6, 2.3, 1.0), l.p(2.9, 2.7, 3.1), needle, needle), 0.05));
    o.push(add(Sphere(l.p(2.9, 2.7, 3.1), cfg.pick(0.62, 0.75)), 0.05));
    if !cfg.fdm {
        // spectacles round the hollow eyes
        for s in [-1.0, 1.0] {
            o.push(add(Ring(l.p(0.98 * s, -2.2, 0.15), l.dir(0.12 * s, -1.0, 0.0), 0.96 * S, 0.3), 0.03));
        }
    }
    o
}

/// The goblin, on tiptoe: his right hand holds the ear by its root, the left one a candle that still burns.
fn thief(cfg: &Cfg) -> Vec<Op> {
    let k = thief_frame();
    // his body, raised by what he stands on tiptoe
    let b = Local::new(k.p(0.0, 0.0, 1.1), k.r, 1.0);
    let t = Trunk::new(b);
    let thin = cfg.r_haft(0.45);
    let mut o = vec![
        add(b.ell([0.0, 0.4, 4.5], [1.7, 1.45, 1.3]), 0.0),
        add(b.ell([0.0, -0.15, 5.9], [1.8, 1.75, 1.5]), 0.5),
        add(b.ell_r([0.0, -0.05, 7.8], [2.0, 1.45, 1.7], rot(9.0, 0.0, 0.0)), 0.5),
        add(b.cone([0.0, 0.0, 8.8], [-0.2, -0.3, 10.4], 1.05, 0.95), 0.4),
    ];
    let mut toes = Vec::new();
    for s in [-1.0, 1.0] {
        // knees together
        let (hip, knee, ankle) = (k.p(0.8 * s, 0.4, 5.3), k.p(0.85 * s, -0.6, 3.6), k.p(1.05 * s, 0.6, 1.9));
        o.push(add(Cone(hip, knee, 1.05, 0.68), 0.35));
        o.push(add(Cone(knee, ankle, 0.66, thin), 0.15));
        let (foot, det) = foot_ops(cfg, ankle, k.dir(0.15 * s, -1.0, 0.0), Z_STONE - 0.15, -s, 1.15, 0.8, knee - ankle);
        o.extend(foot);
        toes.extend(det);
        o.push(add(b.sphere([1.85 * s, 0.0, 8.6], 0.85), 0.3)); // shoulder
    }
    o.extend(toes);

    // belt and loincloth
    let belt: Vec<V3> = linspace(0.0, 2.0 * PI, 17).map(|w| t.on(w, 4.9, 0.05)).collect();
    o.push(add(vine(&belt, &[cfg.r_feature(0.34)]), 0.05));
    let (across, cloth) = (k.dir(1.0, 0.0, 0.0), cfg.pick(0.65, 1.0));
    o.push(add(FlatCone::new(t.on(0.0, 4.7, 0.1), b.p(0.0, -1.25, 2.6), 0.85, 0.95, cloth, across), 0.08));
    o.push(add(FlatCone::new(t.on(PI, 4.7, 0.1), b.p(0.0, 1.9, 2.4), 0.95, 1.05, cloth, across), 0.08));

    let h = thief_head();
    o.extend(head_ears(cfg, &h, Mood::Wince, [EAR, [3.7, 1.0, 0.5]]));

    // right hand on the ear, a little above its root
    let ear = h.p(-1.75, 0.35, 0.3).lerp(h.p(-EAR[0], EAR[1], EAR[2]), 0.42);
    let palm = ear + k.dir(-1.0, 0.0, 0.0) * 0.75;
    let (elbow, _) = two_bone(b.p(-1.85, 0.0, 8.6), palm, 3.0, 2.9, k.dir(-1.0, -0.5, -0.3));
    o.push(add(Cone(b.p(-1.85, 0.0, 8.6), elbow, 0.78, 0.58), 0.2));
    o.push(add(Cone(elbow, palm, 0.58, thin), 0.1));
    o.push(add(Sphere(palm, 0.68), 0.15));
    let finger = cfg.pick(0.3, 0.5);
    for z in cfg.choose(vec![-0.6, 0.0, 0.6], vec![-0.4, 0.5]) {
        let at = |x: f64, y: f64| ear + k.r * v(x, y, z);
        o.push(add(Cone(at(-0.7, -0.35), at(-0.1, -0.8), finger, finger), 0.06));
        o.push(add(Cone(at(-0.1, -0.8), at(0.65, -0.6), finger, finger), 0.04));
    }

    // left hand with the candle, its flame below his face
    let (grip, axis, out) = (k.p(1.6, -3.0, 7.6), k.dir(0.1, -0.12, 1.0), k.dir(1.0, 0.1, 0.0));
    let r = cfg.pick(0.55, 0.65);
    let (elbow, wrist) = two_bone(b.p(1.85, 0.0, 8.6), grip + out * (r + 0.7), 2.85, 2.85, k.dir(1.0, 0.4, -0.6));
    o.push(add(Cone(b.p(1.85, 0.0, 8.6), elbow, 0.78, 0.56), 0.2));
    o.push(add(Cone(elbow, wrist, 0.56, thin), 0.1));
    o.push(add(Sphere(grip + out * (r + 0.15), 0.45), 0.1));
    o.push(add(Cone(grip - axis * 1.7, grip + axis * 2.0, r, r), 0.03));
    // wax that has run down, the flame
    o.push(add(Sphere(grip + axis * 1.9 - out * 0.35, 0.45), 0.08));
    o.push(add(Cone(grip + axis * 2.4, grip + axis * 3.6, cfg.pick(0.5, 0.6), cfg.pick(0.18, 0.4)), 0.05));
    o.extend(grip_hand_ops(cfg, grip, axis, out, r, 1.0, 235.0));
    o
}

/// His sack, open: a candle and a few flowers look out of it.
fn loot(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(SACK[0], SACK[1], PH), rot(0.0, 0.0, 20.0), 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 1.5], [1.9, 1.75, 1.65]), 0.0),
        add(k.ell([0.2, 0.0, 0.5], [2.05, 1.9, 1.0]), 0.4),
        add(k.disc([0.0, -0.1, 2.4], [0.0, -0.25, 3.8], 1.0, 1.2, 0.1), 0.4),
        add(Ring(k.p(0.0, -0.25, 3.8), k.dir(0.0, -0.2, 1.0), 1.15, cfg.pick(0.36, 0.52)), 0.12),
    ];
    if !cfg.fdm {
        // folds below the mouth
        for w in linspace(0.0, 2.0 * PI, 9).take(8) {
            let (s, c) = w.sin_cos();
            o.push(sub(k.cone([1.2 * s, 1.15 * c - 0.1, 3.0], [1.85 * s, 1.7 * c, 1.9], 0.16, 0.1), 0.1));
        }
    }
    o.push(sub(k.ell([0.0, -0.3, 4.2], [0.9, 0.9, 0.9]), 0.05));
    for q in [[-0.5, -0.5, 3.75], [-0.4, 0.35, 3.9], [0.35, -0.65, 3.7]] {
        o.push(add(k.sphere(q, 0.55), 0.03));
    }
    o.push(add(k.cone([0.25, 0.0, 2.6], [0.9, 0.4, 5.4], cfg.pick(0.5, 0.6), cfg.pick(0.5, 0.6)), 0.03));
    o.push(add(k.cone([0.9, 0.4, 5.4], [1.05, 0.5, 6.1], 0.35, cfg.r_feature(0.3)), 0.05));
    o
}

/// The ghost of a mouse, asleep against the back of the cat.
fn mouse(cfg: &Cfg) -> Vec<Op> {
    // the frame of the cat, x away from its head
    let [x, y] = polar(C[0], C[1], 16.1, CAT);
    let k = Local::new(v(x, y, PH + 5.0), rot(0.0, 0.0, CAT), 1.0);
    let thin = cfg.r_feature(0.3);
    let mut o = vec![
        add(k.ell([2.5, 0.1, 0.35], [1.0, 0.7, 0.7]), 0.0),
        add(k.sphere([3.3, -0.2, 0.4], 0.52), 0.2),
        add(k.cone([3.5, -0.4, 0.35], [3.7, -0.85, 0.25], 0.36, thin), 0.12),
        add(k.vine(&[[1.9, 0.5, 0.2], [2.6, 0.95, 0.2], [3.5, 0.85, 0.2], [4.2, 0.3, 0.2]], &[thin; 4]), 0.08),
    ];
    for q in [[2.95, -0.45, 0.95], [3.4, 0.15, 0.95]] {
        o.push(add(k.sphere(q, cfg.pick(0.34, 0.5)), 0.06));
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// Each part is one body that reaches into what carries it; the old lady holds the ear and touches nothing else but her
    /// memorial; the paved circle stays free for a 25 mm base.
    #[test]
    fn the_thief_is_caught() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let [lady, thief, loot, mouse] = [old_lady(cfg), thief(cfg), loot(cfg), mouse(cfg)].map(|ops| sculpted(cfg, &ops).unwrap());
            for (name, m) in [("lady", &lady), ("thief", &thief), ("loot", &loot), ("mouse", &mouse)] {
                assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "{name}, fdm {fdm}");
                let b = bounds(m);
                assert!(b[2] > 0.1 && b[0] > -LIM2 && b[1] > -LIM2, "{name} {b:?}, fdm {fdm}");
                let base = cyl(C[0], C[1], PH + 0.4, 12.5, 40.0, 64);
                assert!((m ^ &base).is_empty(), "{name} on the circle, fdm {fdm}");
            }
            let [x, y, r, h] = HERS;
            let hers = turn(&memorial(cfg, r, h, 0, &mut Rng::new(1)), 0.0, 0.0, facing([x, y])).translate(x, y, 0.0);
            let (bench, others) = (bench(cfg), spirits(cfg).unwrap());
            for (name, a, b, meet) in [
                ("lady, memorial", &lady, &hers, true),
                ("lady, ear", &lady, &thief, true),
                ("thief, stone", &thief, &his_stone(), true),
                ("mouse, bench", &mouse, &bench, true),
                ("lady, bench", &lady, &bench, false),
                ("lady, spirits", &lady, &others, false),
                ("thief, bench", &thief, &bench, false),
                ("thief, memorial", &thief, &hers, false),
                ("thief, sack", &thief, &loot, false),
                ("mouse, spirits", &mouse, &others, false),
            ] {
                assert_eq!((a ^ b).is_empty(), !meet, "{name}, fdm {fdm}");
            }
            assert!(bounds(&loot)[2] < PH - 0.2, "sack, fdm {fdm}");
        }
    }
}

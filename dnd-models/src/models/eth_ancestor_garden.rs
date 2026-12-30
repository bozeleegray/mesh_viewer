//! Ancestors' Garden (#1506), 2x2. One piece.
use crate::geom::{V3, v};
use crate::kits::eth::{Drift, bank, curl, drift, extrude, mark, mist_plate, sector, spirit, star, upright, wisp};
use crate::kits::eth_house::{LIM2, fade, lantern, star_disc, star_finial};
use crate::kits::underdark::{Area, PH, ball, crystal, filled, frustum, lathe, polar, turn};
use crate::kits::village::{bx, chain, cone, cyl, diff, hull_points, union};
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::sdf::{Cone, Field, Op, add};
use crate::{Built, Cfg, Manifold, Result};

/// Middle of the paved circle, wide enough for a 25 mm base.
const C: [f64; 2] = [7.6, -9.0];
/// Its radius.
const RC: f64 = 13.4;
/// Top of the garden wall.
const ZW: f64 = PH + 9.0;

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
    flat.extend(stones.iter().map(|&[x, y, r]| Area::Disc([x, y, r + 0.3])));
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
    // the five memorials: x, y, radius, height
    for (k, [x, y, r, h]) in [
        [-19.0, -5.6, 2.9, 17.0],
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
    let [cx, cy] = polar(x, y, 16.1, 240.0);
    let e = cfg.pick(0.55, 0.7);
    let tail = [[1.5, 0.3], [1.3, -0.7], [0.4, -1.15], [-0.6, -1.1]].map(|[a, b]| v(a, b, 0.45));
    let cat = union(&[
        ball(cfg, 0.2, 0.0, 0.5, 1.5, [1.0, 0.75, 0.75], 24),
        ball(cfg, -1.3, -0.3, 0.7, 0.85, [1.0, 1.0, 0.9], 18),
        cone(-1.65, -0.65, 1.15, e, 0.3, 0.9, 10),
        cone(-1.35, 0.15, 1.15, e, 0.3, 0.9, 10),
        chain(&tail, &[e], 12),
    ]);
    union(&[vec![m], stars, vec![turn(&cat, 0.0, 0.0, 240.0).translate(cx, cy, zs)]].concat())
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

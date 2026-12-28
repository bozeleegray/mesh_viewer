//! Web Bridge (#114), 3x1. Pieces: abutments, deck, clip.
use crate::geom::{linspace, v, M3, V3};
use crate::kits::cavern::{cable, cocoon, flags, niche, skull, HY, WALK};
use crate::kits::underdark::{ball, bracket, cave_plate, crystals, filled, fungi, lathe, polar, spire, turn, up, PH};
use crate::kits::village::{bx, cyl, diff, hull_points, make_room, union};
use crate::kits::village_join::{dogbone_clip, dogbone_socket};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cuboid, Displace};
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 114;
    let mut rng = Rng::new(seed as u64);
    let n = Noise3::new(3.2, seed as u64);
    let disp = move |V3([gx, gy, gz]): V3| 0.7 * n.at(v(gx, gy, gz * 0.5));
    let mut ops = Vec::new();
    for s in [-1, 1] {
        ops.extend([
            add(
                Displace(
                    Cuboid(v(s as f64 * 32.6, 0.0, WALK / 2.0), v(6.6, 10.8, WALK / 2.0 + 1.0), 0.8, M3::ID),
                    disp.clone(),
                    0.8,
                ),
                1.6,
            ),
            add(Displace(Cuboid(v(s as f64 * 26.0, 0.0, 15.6), v(4.6, 9.4, 18.0), 0.8, M3::ID), disp.clone(), 0.8), 1.6),
        ]);
        for (i, [x, y, h, r]) in [
            [28.6, -10.2, 50.0, 3.0],
            [28.6, 10.2, 48.0, 3.0],
            [35.6, -10.4, 30.0, 2.6],
            [35.4, 10.4, 26.0, 2.6],
            [22.4, 0.0, 17.0, 2.6],
            [23.0, -8.6, 24.0, 2.4],
        ]
        .into_iter()
        .enumerate()
        {
            ops.push(add(
                spire(
                    s as f64 * x,
                    y,
                    &[[0.0, r * 1.5], [h * 0.25, r], [h * 0.7, r * 0.72], [h - 4.0, r * 0.45], [h, 0.7]],
                    seed + (13 * i) as i64 + i64::from(s > 0),
                    7.0,
                    0.6,
                    [0.0, 0.0],
                ),
                1.2,
            ));
        }
    }
    let plate = cave_plate(
        cfg,
        3.0,
        1.0,
        seed,
        &[],
        &[[8.0, -5.6, 5.6, 3.0]],
        &[[-13.8, 8.4, 9.0, 1.8], [13.6, 7.6, 12.0, 2.0], [-15.6, -8.8, 6.0, 1.5]],
        ops,
        0.7,
        0.2,
    );
    let lim = bx(-37.9, 37.9, -HY, HY, 0.0, 200.0);
    // deck half length and thickness
    let (lx, th) = (26.6, 2.6);
    let c = cfg.pick(0.3, 0.4);
    let mut fr = Vec::new();
    let mut cu = Vec::new();
    let mut inn = Vec::new();
    for s in [-1, 1] {
        for a in [0.0, 180.0] {
            let (f, k, i) = niche(
                cfg,
                s as f64 * 32.0 * (if a == 0.0 { 1 } else { -1 }) as f64,
                12.0,
                5.0,
                14.0,
                -11.2,
                2.4,
                if a == 0.0 { "crescent" } else { "spider" },
                &mut rng,
            );
            fr.push(turn(&f, 0.0, 0.0, a));
            cu.push(turn(&k, 0.0, 0.0, a));
            inn.extend(i.iter().map(|q| turn(q, 0.0, 0.0, a)));
        }
    }
    let m = diff(
        &union(&[vec![&plate ^ &lim], fr].concat()),
        &[
            cu,
            vec![
                bx(-lx - c, lx + c, -20.0, 20.0, WALK - th, 100.0),
                bx(-60.0, 60.0, -8.2, 8.2, WALK, 100.0),
                flags(cfg, -37.9, -lx, -8.0, 8.0, WALK, 1),
                flags(cfg, lx, 37.9, -8.0, 8.0, WALK, 2),
            ],
        ]
        .concat(),
    );
    // taut anchor strands with wrapped remains, tied back to the abutments at 45 degrees
    let r = cfg.pick(0.7, 0.85);
    let zt = WALK - th - 0.4;
    let mut hang = Vec::new();
    for (x, y, zc, rr, h, kind) in [
        (-8.4, 2.0, 9.0, 3.0, 15.0, "body"),
        (4.6, 5.0, 14.0, 2.0, 8.0, "sac"),
        (11.6, -3.4, 15.0, 1.8, 7.4, "sac"),
        (0.4, -7.6, 17.0, 1.5, 6.0, "sac"),
    ] {
        hang.push(cyl(x, y, PH - 0.4, r, zt - PH, 14));
        hang.push(lathe(cfg, &[[0.0, -0.4], [2.0, -0.4], [r, 2.4], [0.0, 2.4]], x, y, PH, 14));
        // ground guys
        for a in [30.0, 150.0, 270.0] {
            let [gx_, gy_] = polar(x, y, 4.0, a);
            hang.push(cable(cfg, &[v(x, y, PH + 5.4), v(gx_, gy_.min(11.4).max(-11.4), PH + 0.1)], r, 12));
        }
        let mut cc = vec![cocoon(cfg, x, y, zc, rr, h, 20.0, 0.0)];
        // a wrapped adventurer: feet, shoulders, half-covered skull
        if kind == "body" {
            cc.extend([
                ball(cfg, x, y, zc + h * 0.62, 3.3, [1.15, 0.8, 0.9], 20),
                lathe(cfg, &[[0.0, -2.8], [r, -2.8], [2.3, 0.4], [0.0, 1.2]], x, y, zc + 1.2, 20),
                skull(cfg, x, y - 0.3, zc + h - 0.8, 2.0, -14.0),
                cable(
                    cfg,
                    &(0..361)
                        .step_by(30)
                        .map(|a| up(polar(x, y, 3.3, a as f64), zc + h * 0.5 + 3.2 * a as f64 / 360.0))
                        .collect::<Vec<_>>(),
                    0.6,
                    12,
                ),
                cable(
                    cfg,
                    &(0..361)
                        .step_by(30)
                        .map(|a| up(polar(x, y, 3.1, a as f64), zc + h * 0.24 + 3.2 * a as f64 / 360.0))
                        .collect::<Vec<_>>(),
                    0.6,
                    12,
                ),
            ]);
        } else {
            cc.push(lathe(cfg, &[[0.0, -1.6], [r, -1.6], [rr * 0.6, 0.1], [0.0, 0.6]], x, y, zc, 20));
        }
        hang.extend(cc);
        let s = if x > 0.0 { 1 } else { -1 };
        let d = 24.5 - x.abs();
        hang.push(cable(cfg, &[v(x, y, zt - 0.8), v(s as f64 * 24.5, y, zt - 0.8 - d * 1.02)], r, 12));
        let d = (24.5 + x.abs()).min(27.0);
        hang.push(cable(cfg, &[v(x, y, zt - 0.8), v(x - s as f64 * d, y * 0.8, zt - 0.8 - d * 1.02)], r, 12));
    }
    let grow = vec![
        bracket(cfg, 34.6, -11.6, 30.0, 1.9, 0.0),
        bracket(cfg, -29.6, -11.6, 31.0, 1.8, 0.0),
        fungi(cfg, 17.4, 2.0, PH, &mut rng, 4, 0.7, 3.2),
        crystals(cfg, -17.6, 1.4, PH, 5, 8.0, &mut rng, 1.1, 1.8, 26.0),
        skull(cfg, 3.0, -1.6, PH - 0.2, 1.7, 30.0),
    ];
    let mut wraps = Vec::new();
    // silk lashings on the head stalagmites
    for s in [-1, 1] {
        for y in [-10.2, 10.2] {
            wraps.extend(
                [WALK + 3.0, WALK + 4.6].into_iter().map(|z| {
                    lathe(cfg, &[[0.0, -0.7], [2.4, -0.7], [3.0, 0.0], [2.4, 0.7], [0.0, 0.7]], s as f64 * 28.9, y, z, 24)
                }),
            );
        }
    }
    let base = diff(
        &(&union(&[vec![m], inn, hang, grow, wraps].concat()) ^ &lim),
        &[
            bx(-lx - c, lx + c, -20.0, 20.0, WALK - th, WALK + 0.8),
            dogbone_socket(cfg, [38.1, 1.6, 0.0], WALK, 3.0, 2.4, 2.2, 4.0),
            dogbone_socket(cfg, [-38.1, 1.6, 180.0], WALK, 3.0, 2.4, 2.2, 4.0),
        ],
    );
    // deck: a woven mat that prints flat, railings of half orb webs under a sagging hand cable
    let z0 = WALK - th;
    let (w, t) = (cfg.pick(1.3, 1.5), cfg.pick(1.2, 1.4));
    let yr = 11.4;
    let mut mat = Vec::new();
    let ny = 8;
    // long cables, round on top
    for k in 0..ny + 1 {
        let y = -9.4 + 18.8 * k as f64 / ny as f64;
        mat.push(hull_points(
            &[-lx, lx]
                .into_iter()
                .flat_map(|x| {
                    [
                        [-w / 2.0, z0],
                        [w / 2.0, z0],
                        [-w / 2.0, z0 + 1.9],
                        [w / 2.0, z0 + 1.9],
                        [-w * 0.25, WALK],
                        [w * 0.25, WALK],
                    ]
                    .into_iter()
                    .map(move |[q, z]| v(x, y + q, z))
                })
                .collect::<Vec<_>>(),
        ));
    }
    let nx = 15;
    // cross strands, alternately high and low
    for k in 0..nx + 1 {
        let x = -lx + t / 2.0 + (2.0 * lx - t) * k as f64 / nx as f64;
        mat.push(bx(x - t / 2.0, x + t / 2.0, -yr - 0.9, yr + 0.9, z0, z0 + (if k % 2 != 0 { 1.5 } else { 2.2 })));
    }
    let mut rail = Vec::new();
    let rr = cfg.pick(0.65, 0.8);
    let top = |x: f64| WALK + 8.6 + 2.6 * (x / lx).powi(2);
    for s in [-1, 1] {
        rail.push(bx(-lx, lx, s as f64 * yr - 1.0, s as f64 * yr + 1.0, z0, WALK + 0.2));
        // twisted edge rope
        let n = 24;
        for k in 0..n {
            let (a, b) =
                (-lx + 0.6 + (2.0 * lx - 1.2) * k as f64 / n as f64, -lx + 0.6 + (2.0 * lx - 1.2) * (k as f64 + 0.8) / n as f64);
            rail.push(hull_points(
                &[[a, z0 + 0.3], [b, WALK - 0.1]]
                    .into_iter()
                    .flat_map(|[q, z]| {
                        [0.0, 1.0]
                            .into_iter()
                            .flat_map(move |d| [s as f64 * yr, s as f64 * (yr + 1.1)].into_iter().map(move |y| v(q + d, y, z)))
                    })
                    .collect::<Vec<_>>(),
            ));
        }
        let xs = linspace(-lx + 1.0, lx - 1.0, 13).collect::<Vec<_>>();
        rail.push(cable(
            cfg,
            &xs.iter().copied().map(|x| v(x, s as f64 * yr, top(x))).collect::<Vec<_>>(),
            cfg.pick(0.9, 1.0),
            14,
        ));
        for xc in [-17.4, 0.0, 17.4] {
            rail.push(half_orb(cfg, xc, s as f64 * yr, WALK - 0.2, top(xc) - WALK + 0.2, rr, 0.0));
        }
        for x in [-lx + 1.0, -8.7, 8.7, lx - 1.0] {
            rail.extend([
                cable(cfg, &[v(x, s as f64 * yr, WALK - 0.5), v(x, s as f64 * yr, top(x))], cfg.pick(0.9, 1.0), 14),
                ball(cfg, x, s as f64 * yr, top(x), 1.3, [1.0, 1.0, 1.0], 16),
            ]);
        }
    }
    let deck = &union(&[mat, rail].concat()) ^ &bx(-lx, lx, -HY, HY, 0.0, 200.0);
    let mut pieces =
        vec![("abutments", base), ("deck", deck), ("clip", dogbone_clip(cfg, -32.2, 0.0, WALK + 0.01, 90.0, 3.0, 2.4, 2.2, 4.0))];
    make_room(&mut pieces, "abutments", "deck", 60.0, 80.0);
    filled(pieces)
}

/// Half orb web standing in the plane y: five spokes from a hub on the deck edge and two sagging cross strands.
fn half_orb(cfg: &Cfg, xc: f64, y: f64, z: f64, r: f64, r_: f64, _tilt: f64) -> Manifold {
    let a_ = [14.0, 48.0, 90.0, 132.0, 166.0].into_iter().map(f64::to_radians).collect::<Vec<_>>();
    let p = |q: f64, a: f64| v(xc + q * a.cos(), y, z + q * a.sin());
    let mut out = a_
        .iter()
        .copied()
        .map(|a| {
            cable(
                cfg,
                &[p(0.0, 0.0), p(r * (if 40.0 < a.to_degrees() && a.to_degrees() < 140.0 { 1.0 } else { 0.86 }), a)],
                r_,
                12,
            )
        })
        .collect::<Vec<_>>();
    for q in [0.42, 0.78] {
        for (a, b) in a_[..a_.len() - 1].iter().copied().zip(a_[1..].iter().copied()) {
            out.push(cable(cfg, &[p(r * q, a), p(r * q * 0.86, (a + b) / 2.0), p(r * q, b)], r_, 12));
        }
    }
    union(&out)
}

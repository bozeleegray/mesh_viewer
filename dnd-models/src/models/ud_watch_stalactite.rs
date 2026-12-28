//! Watch Spire (#113), 1x1. One piece: a slim spire with an exterior spiral stair to a landing door, a
//! square platform with a clear 25 mm circle, corner stalagmites, and a crystal in an iron cradle.
use crate::geom::{modulo, v, V3};
use crate::kits::cavern::HY;
use crate::kits::underdark::{
    ball, bracket, cave_plate, crystal, crystals, filled, lathe, polar, profile, rock, spire, toadstool, turn, up, PH,
};
use crate::kits::village::{bx, cyl, diff, hull, hull_points, union};
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::sdf::add;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 113;
    let mut rng = Rng::new(seed as u64);
    let zp = 74.0;
    let pf = vec![[0.0, 9.4], [4.0, 8.2], [30.0, 6.4], [50.0, 6.3], [60.0, 7.2]];
    let r = |z: f64| profile(&pf, z);
    let ops = vec![
        add(spire(0.0, 0.0, &pf, seed, 9.0, 0.6, [0.0, 0.0]), 1.0),
        add(spire(-9.6, -9.8, &[[0.0, 2.8], [4.0, 1.8], [12.0, 0.6]], seed + 3, 5.0, 0.4, [0.0, 0.0]), 0.8),
        add(spire(10.0, 9.4, &[[0.0, 3.0], [4.0, 2.0], [15.0, 0.6]], seed + 4, 5.0, 0.4, [0.0, 0.0]), 0.8),
    ];
    let plate = cave_plate(cfg, 1.0, 1.0, seed, &[], &[], &[], ops, 0.7, 0.2);
    let b = HY;
    // clipped platform corners
    let ch = 2.4;
    let octo = |q: f64, z: f64, c: f64| {
        [-1.0, 1.0]
            .into_iter()
            .flat_map(|sx| {
                [-1.0, 1.0]
                    .into_iter()
                    .flat_map(move |sy| [0.0, 1.0].into_iter().map(move |k| v(sx * (q - c * k), sy * (q - c * (1.0 - k)), z)))
            })
            .collect::<Vec<_>>()
    };
    let head = vec![
        hull_points(
            &[(0..360).step_by(20).map(|a| up(polar(0.0, 0.0, 7.0, a as f64), 58.0)).collect::<Vec<_>>(), octo(b, zp - 3.6, ch)]
                .concat(),
        ),
        hull_points(&[octo(b, zp - 3.61, ch), octo(b, zp, ch)].concat()),
    ];
    let ribs = [0, 90, 180, 270]
        .into_iter()
        .map(|a| {
            turn(
                &hull_points(
                    &[-0.9, 0.9]
                        .into_iter()
                        .flat_map(|q| {
                            [[-6.0, 54.0], [-7.4, 55.0], [-b - 0.0, zp - 6.0], [-b - 0.0, zp - 3.0], [-6.0, zp - 3.0]]
                                .into_iter()
                                .map(move |[y, z]| v(q, y, z))
                        })
                        .collect::<Vec<_>>(),
                ),
                0.0,
                0.0,
                a as f64,
            )
        })
        .collect::<Vec<_>>();
    let mut fr = Vec::new();
    let mut cu = Vec::new();
    let mut inn = Vec::new();
    // spiral stair: wedge steps growing out of the spire, undersides steeper than 45 degrees
    let (n, da, rise) = (27, 15.0, 1.5);
    let a0 = -30.0;
    let mut step = Vec::new();
    for k in 0..n {
        let (a, z) = (a0 + da * k as f64, PH + 1.4 + rise * k as f64);
        let (ri, ro) = (r(z) - 1.0, 11.9);
        let q = vec![polar(0.0, 0.0, ro, a - da * 0.62), polar(0.0, 0.0, ro, a + da * 0.62)];
        let p = vec![polar(0.0, 0.0, ri, a - da * 0.8), polar(0.0, 0.0, ri, a + da * 0.8)];
        step.push(hull_points(
            &[
                {
                    let mut list = Vec::new();
                    for c in q.iter().copied() {
                        for w in [z - 1.4, z] {
                            list.push(up(c, w));
                        }
                    }
                    list
                },
                {
                    let mut list = Vec::new();
                    for c in p.iter().copied() {
                        for w in [(z - 1.4 - (ro - ri) * 1.05).max(0.5), z] {
                            list.push(up(c, w));
                        }
                    }
                    list
                },
            ]
            .concat(),
        ));
    }
    let stair = &union(&step) ^ &cyl(0.0, 0.0, 0.0, 12.4, 100.0, cfg.seg(96));
    // landing and door
    let al = a0 + da * (n - 1) as f64 + 14.0;
    let zl = PH + 1.4 + rise * (n - 1) as f64;
    let land = &hull_points(
        &[
            [-16.0, 0.0, 16.0, 28.0]
                .into_iter()
                .flat_map(|d| [zl - 1.5, zl].into_iter().map(move |w| up(polar(0.0, 0.0, 11.9, al + d), w)))
                .collect::<Vec<_>>(),
            [-24.0, 0.0, 36.0]
                .into_iter()
                .flat_map(|d| [zl - 9.0, zl].into_iter().map(move |w| up(polar(0.0, 0.0, 5.0, al + d), w)))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    ) ^ &cyl(0.0, 0.0, 0.0, 12.4, 100.0, cfg.seg(96));
    let ad = al + 6.0;
    // small carved door into the inner shaft
    let dz = 13.0;
    fr.push(turn(&pointed_shape(cfg, 0.0, zl - 0.3, 6.0, dz, -r(zl) - 1.0, -2.0, 1.4, None), 0.0, 0.0, ad));
    cu.push(turn(&pointed_shape(cfg, 0.0, zl, 6.0, dz, -20.0, -r(zl) + 1.4, 0.0, None), 0.0, 0.0, ad));
    inn.push(turn(
        &union(
            &[
                [-1.8, 0.0, 1.8]
                    .into_iter()
                    .map(|q| bx(q - cfg.pick(0.35, 0.55), q + cfg.pick(0.35, 0.55), -r(zl) + 0.9, -r(zl) + 1.7, zl, zl + 9.0))
                    .collect::<Vec<_>>(),
                vec![ball(cfg, 1.9, -r(zl) + 1.3, zl + 5.4, 0.75, [1.0, 1.0, 1.0], 12)],
            ]
            .concat(),
        ),
        0.0,
        0.0,
        ad,
    ));
    // slit windows on every side, at two levels where the stair leaves room
    for (a, z) in [(0, 27.0), (90, 33.0), (180, 13.0), (-90, 19.5), (0, 48.0), (180, 48.0), (-90, 46.5)] {
        if z > zl - 14.0 && (modulo(a as f64 - ad + 180.0, 360.0) - 180.0).abs() < 40.0 {
            continue;
        }
        let (w, h) = (1.9, if z > 40.0 { 8.0 } else { 7.0 });
        fr.push(turn(&pointed_shape(cfg, 0.0, z, w, h, -r(z) - 1.1, -2.0, cfg.pick(1.2, 1.5), None), 0.0, 0.0, a as f64));
        fr.push(turn(
            &hull_points(&{
                let mut list = Vec::new();
                for s in [-1.0, 1.0] {
                    for V3([q, y, zz]) in [
                        v(2.7, -r(z) - 1.6, z - 1.2),
                        v(2.7, -r(z) - 1.6, z + 0.05),
                        v(2.7, -3.0, z + 0.05),
                        v(2.0, -r(z) + 0.8, z - 3.8),
                    ] {
                        list.push(v(s * q, y, zz));
                    }
                }
                list
            }),
            0.0,
            0.0,
            a as f64,
        ));
        cu.push(turn(&pointed_shape(cfg, 0.0, z, w, h, -20.0, -r(z) + 2.2, 0.0, None), 0.0, 0.0, a as f64));
    }
    let m = diff(&union(&[vec![plate], head, ribs, vec![stair, land], fr].concat()), &cu);
    // platform: flagged floor, hatch, corner spires, cradle
    let g = cfg.pick(0.35, 0.5);
    let mut fl = [
        vec![&cyl(0.0, 0.0, zp - 0.4, 9.0 + g / 2.0, 2.0, 64) - &cyl(0.0, 0.0, zp - 1.0, 9.0 - g / 2.0, 4.0, 64)],
        (15..375)
            .step_by(30)
            .map(|a| turn(&bx(-g / 2.0, g / 2.0, -30.0, -9.0, zp - 0.4, zp + 2.0), 0.0, 0.0, a as f64))
            .collect::<Vec<_>>(),
    ]
    .concat();
    fl.extend([&bx(-3.4, 3.4, -3.4, 3.4, zp - 0.4, zp + 1.0) - &bx(-3.4 + g, 3.4 - g, -3.4 + g, 3.4 - g, zp - 1.0, zp + 2.0)]);
    fl.extend([-1.1, 1.1].into_iter().map(|q| bx(-2.9, 2.9, q - g / 2.0, q + g / 2.0, zp - 0.4, zp + 1.0)));
    let m = diff(&m, &fl);
    let mut top = Vec::new();
    for (i, V3([sx, sy, h])) in [v(1.0, -1.0, 9.0), v(-1.0, 1.0, 8.0), v(1.0, 1.0, 10.0)].into_iter().enumerate() {
        let (x, y) = (sx * 10.7, sy * 10.7);
        top.push(rock(
            cfg,
            &[add(
                spire(x, y, &[[zp - 0.5, 1.75], [zp + 3.0, 1.35], [zp + h, 0.6]], seed + 20 + i as i64, 5.0, 0.3, [0.0, 0.0]),
                0.0,
            )],
            0.25,
        ));
    }
    let (x, y) = (-9.8, -9.8);
    let rr = cfg.pick(0.6, 0.75);
    top.extend([
        lathe(cfg, &[[0.0, -0.5], [1.35, -0.5], [1.2, 1.0], [1.1, 6.0], [2.3, 7.6], [2.3, 8.8], [0.0, 8.8]], x, y, zp, 24),
        crystal(cfg, x, y, zp + 8.7, 1.6, 11.0, 0.0, 0.0, 0.0),
        crystal(cfg, x + 0.5, y + 0.6, zp + 8.6, 0.9, 5.6, 14.0, 130.0, 0.0),
        crystal(cfg, x - 0.5, y - 0.6, zp + 8.6, 0.8, 4.6, 14.0, 310.0, 0.0),
    ]);
    let (lx, ly) = (x, y);
    for a in [0, 90, 180, 270] {
        let p = [[1.6, 7.6], [2.15, 10.6], [1.95, 14.2]]
            .into_iter()
            .map(|[q, w]| up(polar(lx, ly, q, a as f64 + 45.0), zp + w))
            .collect::<Vec<_>>();
        top.extend([0, 1].into_iter().map(|i| {
            hull(&[
                {
                    let p = p[i as usize];
                    ball(cfg, p[0], p[1], p[2], rr * (1.15 - 0.1 * i as f64), [1.0, 1.0, 1.0], 12)
                },
                {
                    let p = p[(i + 1) as usize];
                    ball(cfg, p[0], p[1], p[2], rr * (1.05 - 0.1 * i as f64), [1.0, 1.0, 1.0], 12)
                },
            ])
        }));
    }
    top.push(diff(&cyl(lx, ly, zp + 10.0, 2.15 + rr, 1.3, 32), &[cyl(lx, ly, zp + 9.0, 2.15 - rr, 4.0, 32)]));
    let grow = vec![
        crystals(cfg, 10.2, -10.0, PH, 4, 6.0, &mut rng, 0.9, 1.4, 26.0),
        toadstool(cfg, -10.2, 9.8, PH, 2.8, 1.8, None, None, 32),
        {
            let p = polar(0.0, 0.0, r(24.0) + 0.3, 150.0);
            bracket(cfg, p[0], p[1], 26.0, 1.7, 150.0)
        },
        {
            let p = polar(0.0, 0.0, r(24.0) + 0.3, 142.0);
            bracket(cfg, p[0], p[1], 22.4, 1.4, 142.0)
        },
    ];
    let lim = &bx(-12.6, 12.6, -12.6, 12.6, 0.0, zp - 0.01) + &bx(-12.65, 12.65, -12.65, 12.65, zp - 0.02, 200.0);
    filled(vec![("tower", &union(&[vec![m], inn, top, grow].concat()) ^ &lim)])
}

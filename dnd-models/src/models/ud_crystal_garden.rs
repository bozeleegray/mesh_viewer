//! Crystal Garden (#119), 2x2. One piece of solid scenery; the main crystal is about 58 mm tall.
use crate::geom::{v, M3, V3};
use crate::kits::underdark::{
    ball, cave_plate, crescent, crystal, crystals, filled, fungi, lathe, puffball, spire, toadstool, trumpet, turn, PH,
};
use crate::kits::village::{bx, cyl, cyl_y, diff, hull_points, union};
use crate::kits::village_walls::pointed_shape;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Displace, Ellipsoid};
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 119;
    let mut rng = Rng::new(seed as u64);
    let n = Noise3::new(2.6, seed as u64);
    let disp = move |V3([gx, gy, gz]): V3| 0.6 * n.at(v(gx, gy, gz));
    let mut ops = vec![
        add(Displace(Ellipsoid(v(0.0, 0.0, 1.0), v(9.4, 9.0, 6.4), M3::ID), disp.clone(), 0.6), 0.8),
        add(Displace(Ellipsoid(v(3.0, 2.0, 5.0), v(5.4, 5.0, 4.4), M3::ID), disp.clone(), 0.6), 1.6),
    ];
    ops.extend(
        [
            [-23.4, 23.2, 24.0, 3.0],
            [-19.0, 23.8, 13.0, 2.0],
            [-23.8, 18.6, 11.0, 1.8],
            [23.6, -23.4, 15.0, 2.4],
            [19.8, -24.0, 7.0, 1.6],
        ]
        .into_iter()
        .enumerate()
        .map(|(i, [x, y, h, r])| {
            add(spire(x, y, &[[0.0, r * 1.5], [h * 0.3, r], [h, 0.7]], seed + i as i64, 6.0, 0.5, [0.0, 0.0]), 1.0)
        }),
    );
    let (r0, r1) = (11.0, 19.6);
    let plate = cave_plate(cfg, 2.0, 2.0, seed, &[], &[], &[], ops, 0.7, 0.2);
    let lim = bx(-25.2, 25.2, -25.2, 25.2, 0.0, 200.0);
    let zf = PH + 1.5;
    let ring = &cyl(0.0, 0.0, 0.5, r1, zf - 0.5, cfg.seg(128)) - &cyl(0.0, 0.0, 0.0, r0, 9.0, 96);
    let curb = &lathe(
        cfg,
        &[[r1 - 0.6, 0.5], [r1 + 0.9, 0.5], [r1 + 0.9, zf + 0.3], [r1 + 0.4, zf + 0.8], [r1 - 0.6, zf + 0.8]],
        0.0,
        0.0,
        0.0,
        cfg.seg(128),
    ) + &lathe(
        cfg,
        &[[r0 - 1.2, 0.5], [r0 + 0.5, 0.5], [r0 + 0.5, zf + 0.8], [r0 - 0.7, zf + 0.8], [r0 - 1.2, zf + 0.3]],
        0.0,
        0.0,
        0.0,
        96,
    );
    let g = cfg.pick(0.5, 0.7);
    let n_ = 12;
    let joints = (0..n_)
        .map(|k| {
            turn(&bx(-g / 2.0, g / 2.0, -r1 - 2.0, -r0 + 1.0, zf - 0.6, zf + 3.0), 0.0, 0.0, 360.0 * (k as f64 + 0.5) / n_ as f64)
        })
        .collect::<Vec<_>>();
    let m = diff(&union(&[plate, ring, curb]), &joints);
    let mut carve = Vec::new();
    let rm = (r0 + r1) / 2.0 + 0.1;
    let t = cfg.pick(0.55, 0.75);
    // one sign per flagstone, cut 0.5 mm deep
    for k in 0..n_ {
        let a = (360 * k) as f64 / n_ as f64;
        let q;
        if k % 4 == 0 {
            q = crescent(cfg, 2.5, -0.5, 1.0, 90.0);
        } else if k % 4 == 1 {
            // eight-legged star
            q = union(
                &[
                    [0.0, 45.0, 90.0, 135.0]
                        .into_iter()
                        .map(|d| bx(-t / 2.0, t / 2.0, -0.5, 1.0, -2.7, 2.7).rotate(0.0, d, 0.0))
                        .collect::<Vec<_>>(),
                    vec![cyl_y(0.0, 0.0, 1.2, -0.5, 1.0, 16)],
                ]
                .concat(),
            );
        } else if k % 4 == 2 {
            // nested lozenge
            let lz = |p: f64| {
                hull_points(
                    &[-0.5, 1.0]
                        .into_iter()
                        .flat_map(|y| {
                            [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]]
                                .into_iter()
                                .map(move |[u, w]| v(p * u, y, p * 1.4 * w))
                        })
                        .collect::<Vec<_>>(),
                )
            };
            q = &(&lz(2.0 + t) - &lz(2.0 - 0.1).scale(1.0, 3.0, 1.0)) + &lz(0.8);
        } else {
            // ripple rings
            q = union(
                &[
                    [2.6]
                        .into_iter()
                        .map(|p| &cyl_y(0.0, 0.0, p, -0.5, 1.0, 32) - &cyl_y(0.0, 0.0, p - t, -3.0, 3.0, 32))
                        .collect::<Vec<_>>(),
                    vec![cyl_y(0.0, 0.0, 0.9, -0.5, 1.0, 16)],
                ]
                .concat(),
            );
        }
        carve.push(turn(&q.rotate(90.0, 0.0, 0.0).translate(0.0, -rm, zf), 0.0, 0.0, a));
    }
    let m = diff(&m, &carve);
    let mut x = Vec::new();
    // the giant crystal and its court
    x.extend([
        crystal(cfg, 0.6, 0.6, 3.0, 5.6, 55.0, 3.0, 200.0, 0.0),
        crystal(cfg, -3.6, 1.6, 2.6, 3.3, 36.0, 14.0, 285.0, 0.0),
        crystal(cfg, 4.6, -1.6, 2.6, 3.4, 32.0, 17.0, 65.0, 0.0),
        crystal(cfg, 1.4, 5.0, 3.0, 2.9, 29.0, 16.0, 170.0, 0.0),
        crystal(cfg, -1.6, -4.6, 2.2, 2.6, 24.0, 19.0, -25.0, 0.0),
        crystal(cfg, 5.0, 3.6, 3.0, 2.2, 21.0, 25.0, 120.0, 0.0),
        crystal(cfg, -5.2, -2.4, 2.0, 2.0, 16.0, 27.0, -70.0, 0.0),
        crystal(cfg, 3.0, -5.6, 1.6, 1.7, 12.0, 27.0, 25.0, 0.0),
        crystal(cfg, -4.4, 5.4, 2.0, 1.8, 14.0, 27.0, 222.0, 0.0),
        crystal(cfg, -6.6, 1.6, 1.6, 1.4, 9.0, 32.0, 280.0, 0.0),
    ]);
    let d = 23.0 / 2.0_f64.sqrt();
    x.extend([bench(cfg, -d - 0.2, -d - 0.2, PH - 0.1, 135.0, 14.0), bench(cfg, d + 0.2, d + 0.2, PH - 0.1, -45.0, 14.0)]);
    x.extend([
        crystals(cfg, -15.6, 21.8, PH - 0.1, 5, 12.0, &mut rng, 1.4, 2.4, 26.0),
        crystals(cfg, -22.2, 9.0, PH - 0.1, 5, 9.0, &mut rng, 1.2, 2.0, 26.0),
        crystals(cfg, 22.2, -11.4, PH - 0.1, 6, 13.0, &mut rng, 1.5, 2.4, 26.0),
        crystals(cfg, 11.4, -22.4, PH - 0.1, 5, 8.0, &mut rng, 1.2, 2.0, 26.0),
        crystals(cfg, 3.0, 23.0, PH - 0.1, 4, 7.0, &mut rng, 1.1, 1.8, 26.0),
    ]);
    x.extend([
        toadstool(cfg, 17.8, -18.4, PH - 0.1, 11.0, 4.6, Some(1.5), Some(&mut rng), 40),
        toadstool(cfg, 21.8, -17.6, PH - 0.1, 5.0, 2.4, None, None, 32),
        puffball(cfg, 14.6, -20.8, PH - 0.2, 1.7),
        toadstool(cfg, -18.6, 17.4, PH - 0.1, 13.0, 5.0, Some(1.6), Some(&mut rng), 40),
        toadstool(cfg, -22.0, 14.0, PH - 0.1, 5.4, 2.6, None, None, 32),
        puffball(cfg, -14.4, 17.0, PH - 0.2, 1.6),
        trumpet(cfg, -1.6, 23.0, PH - 0.1, 5.0, 2.0),
        trumpet(cfg, 0.6, -23.2, PH - 0.1, 4.6, 1.9),
        fungi(cfg, -3.6, -23.0, PH - 0.1, &mut rng, 3, 0.9, 2.8),
        fungi(cfg, 23.0, 2.0, PH - 0.1, &mut rng, 3, 0.9, 2.6),
        puffball(cfg, -23.0, 0.6, PH - 0.2, 1.5),
        toadstool(cfg, -23.0, -2.8, PH - 0.1, 3.6, 1.8, None, None, 32),
    ]);
    filled(vec![("garden", &union(&[vec![m], x].concat()) ^ &lim)])
}

/// High-backed stone bench facing local -Y: pointed blind arches in the back, scroll ends.
fn bench(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64, w: f64) -> Manifold {
    let mut b = vec![bx(-w / 2.0, w / 2.0, -2.6, 2.2, 5.4, 7.4)];
    b.extend([-1.0, 1.0].into_iter().map(|s| {
        hull_points(
            &[-1.1, 1.1]
                .into_iter()
                .flat_map(|a| {
                    [[-2.0, -0.3], [2.6, -0.3], [-2.6, 5.5], [2.6, 5.5]]
                        .into_iter()
                        .map(move |[y0, zz]| v(s * (w / 2.0 - 1.0) + a, y0, zz))
                })
                .collect::<Vec<_>>(),
        )
    }));
    b.extend([bx(-1.0, 1.0, -1.4, 2.2, -0.3, 5.5)]);
    let bk = &bx(-w / 2.0, w / 2.0, 1.6, 4.0, -0.3, 13.0)
        + &hull_points(
            &[1.6, 4.0]
                .into_iter()
                .flat_map(|y0| {
                    [[-w / 2.0, 12.9], [w / 2.0, 12.9], [-w * 0.28, 14.6], [w * 0.28, 14.6], [0.0, 17.2]]
                        .into_iter()
                        .map(move |[q, zz]| v(q, y0, zz))
                })
                .collect::<Vec<_>>(),
        );
    let cu = [
        [-4.4, 0.0, 4.4]
            .into_iter()
            .map(|q| pointed_shape(cfg, q, 7.4 + 0.7, 3.0, 5.0, -5.0, 1.6 + 0.6, 0.0, None))
            .collect::<Vec<_>>(),
        [-4.4, 0.0, 4.4].into_iter().map(|q| pointed_shape(cfg, q, 2.0, 3.0, 8.0, 3.4, 9.0, 0.0, None)).collect::<Vec<_>>(),
    ]
    .concat();
    b.push(diff(&bk, &cu));
    b.extend([-1.0, 1.0].into_iter().map(|s| cyl_y(s * (w / 2.0 - 0.6), 9.6, 1.5, -2.6, 2.4, 20)));
    b.extend([-1.0, 1.0].into_iter().map(|s| bx(s * (w / 2.0 - 0.6) - 0.9, s * (w / 2.0 - 0.6) + 0.9, -2.2, 2.4, 7.0, 9.6)));
    b.push(ball(cfg, 0.0, 2.8, 17.0, 1.3, [1.0, 1.0, 1.0], 16));
    turn(&union(&b).translate(0.0, 0.0, z), x, y, ang)
}

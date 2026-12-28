//! Ore Lift and Crusher (#109), 2x2. One piece: open hoist and stamp mill between two riveted slab walls.
use crate::geom::{v, V3};
use crate::kits::cavern::{heap, lump};
use crate::kits::deepworks::{chain, on_side, rivet, side_len, slab_joints, straps};
use crate::kits::underdark::{
    ball, basket, cave_plate, crystal, crystals, filled, frustum, glow_lamp, inset, lathe, spire, stool, toadstool, turn, Area,
    PH,
};
use crate::kits::village::{arange, bx, cone, cyl_x, cyl_y, diff, hull_points, minmax, rod, union};
use crate::rng::Rng;
use crate::sdf::add;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 109;
    let mut rng = Rng::new(seed as u64);
    // shaft axis
    let (sx, sy) = (-11.6, 9.0);
    let ops = [[-22.4, -22.6, 2.6, 13.0], [-17.8, -23.4, 1.7, 7.0], [22.8, 5.4, 2.2, 11.0]]
        .into_iter()
        .enumerate()
        .map(|(k, [x, y, a, h])| {
            add(spire(x, y, &[[0.0, a], [h * 0.35, a * 0.6], [h, 0.6]], seed + k as i64, 6.0, 0.5, [0.0, 0.0]), 1.0)
        })
        .collect::<Vec<_>>();
    let plate = cave_plate(cfg, 2.0, 2.0, seed, &[Area::Rect([-26.0, 26.0, -26.0, 26.0])], &[], &[], ops, 0.7, 0.2);
    let mut out = vec![plate];
    // back wall and west wall: battered slabs, strapped both sides
    let (_t, zt, bt) = (3.6, 34.0, 0.7);
    let rb = [-24.2, 24.2, 19.9, 24.2];
    let rw = [-24.2, -20.2, -6.0, 24.2];
    for (rr, sides, zz) in [(rb, ("front", "back"), zt), (rw, ("left", "right"), 26.0)] {
        let mut m = frustum(&rr, PH - 0.3, &inset(rr, bt), zz);
        let s = bt / (zz - PH + 0.3);
        for sd in [sides.0, sides.1] {
            let l = side_len(sd, rr);
            m = &m - &on_side(&slab_joints(cfg, l, PH, zz, s, &mut rng, 8.5, &[]), sd, rr);
        }
        let dress = [sides.0, sides.1]
            .into_iter()
            .flat_map(|sd| {
                [PH + 3.0, zz - 9.5]
                    .into_iter()
                    .map(move |z| on_side(&straps(cfg, side_len(sd, rr) - 1.6, z, 2.4, s, PH, 0.7, 5.2, true), sd, rr))
            })
            .collect::<Vec<_>>();
        let cap = &frustum(&inset(rr, bt), zz - 0.02, &inset(rr, bt - 0.8), zz + 0.8)
            + &{
                let p = inset(rr, bt - 0.8);
                bx(p[0], p[1], p[2], p[3], zz + 0.78, zz + 2.6)
            };
        out.push(union(&[vec![m, cap], dress].concat()));
    }
    out.push(
        &frustum(&[-24.4, -20.0, -7.6, -4.4], PH - 0.3, &[-23.8, -20.6, -7.0, -5.0], 29.0)
            + &lathe(cfg, &[[0.0, 0.0], [1.6, 0.0], [2.2, 1.0], [2.2, 2.0], [0.0, 4.4]], -22.2, -6.0, 28.9, 6),
    );
    // shaft: octagonal strapped kerb round a dark pit with rungs
    let rk = 7.6;
    let k8 = 1.0 / (PI / 8.0).cos();
    let o = |r0: f64, z0: f64, h: f64, r1: Option<f64>| {
        cone(sx, sy, z0, r0 * k8, r1.unwrap_or(r0) * k8, h, 8)
            .translate(-sx, -sy, 0.0)
            .rotate(0.0, 0.0, 22.5)
            .translate(sx, sy, 0.0)
    };
    let pit = diff(
        &union(
            &[
                vec![
                    o(rk + 0.9, PH - 0.3, 1.4, None),
                    o(rk, PH, 6.0, None),
                    o(rk, PH + 4.6, 0.7, Some(rk + 0.7)),
                    o(rk + 0.7, PH + 5.28, 1.4, None),
                ],
                (0..360)
                    .step_by(45)
                    .flat_map(|a| {
                        [-2.0, 2.0].into_iter().map(move |u| turn(&rivet(cfg, u, PH + 3.0, -rk, 0.75), sx, sy, a as f64))
                    })
                    .collect::<Vec<_>>(),
            ]
            .concat(),
        ),
        &[],
    );
    out.push(pit);
    let cut = vec![o(rk - 2.0, 0.9, 20.0, None)];
    let rungs =
        [2.0, 4.4, 6.8].into_iter().map(|z| bx(sx - 1.8, sx + 1.8, sy + rk - 3.4, sy + rk - 1.8, z, z + 1.1)).collect::<Vec<_>>();
    // hoist: two slab legs, head beam, sheave, winch drum with crank, chain, bucket
    let zb = 40.0;
    let mut h = Vec::new();
    for s in [-1.0, 1.0] {
        let x = sx + s * 7.7;
        h.extend([frustum(&[x - 1.3, x + 1.3, sy - 3.4, sy + 3.4], PH - 0.3, &[x - 1.0, x + 1.0, sy - 1.3, sy + 1.3], zb)]);
        h.extend([14.0, 20.0, 34.0].into_iter().flat_map(|z| {
            (if s > 0.0 { vec![1.2] } else { vec![-1.2] })
                .into_iter()
                .map(move |q| ball(cfg, x + q, sy, z, 0.7, [1.0, 1.0, 1.0], 10))
        }));
    }
    h.extend([
        bx(sx - 9.8, sx + 9.8, sy - 1.5, sy + 1.5, zb - 0.1, zb + 2.6),
        hull_points(
            &[-1.5, 1.5]
                .into_iter()
                .flat_map(|v_| {
                    [[-9.8, zb + 2.5], [9.8, zb + 2.5], [-6.0, zb + 4.4], [6.0, zb + 4.4]]
                        .into_iter()
                        .map(move |[u, z]| v(sx + u, sy + v_, z))
                })
                .collect::<Vec<_>>(),
        ),
    ]);
    h.extend([-1.0, 1.0].into_iter().map(|s| {
        hull_points(
            &[-0.9, 0.9]
                .into_iter()
                .flat_map(|v_| {
                    [[7.2, 32.4], [7.2, 34.6], [2.0, zb], [4.2, zb]].into_iter().map(move |[a, z]| v(sx + s * a, sy + v_, z))
                })
                .collect::<Vec<_>>(),
        )
    }));
    h.extend([cyl_x(sy, 26.0, 1.9, sx - 7.4, sx + 7.4, cfg.seg(28)), cyl_x(sy, 26.0, 0.9, sx + 7.0, sx + 11.6, 16)]);
    h.extend([-5.6, 4.4].into_iter().map(|a| cyl_x(sy, 26.0, 2.7, sx + a, sx + a + 1.2, cfg.seg(28))));
    h.extend([-3.4, -1.3, 0.8, 2.6].into_iter().map(|a| cyl_x(sy, 26.0, 2.3, sx + a, sx + a + 1.1, cfg.seg(28))));
    h.extend([
        bx(sx + 10.4, sx + 11.6, sy - 0.8, sy + 0.8, 20.6, 26.4),
        cyl_x(sy, 20.8, cfg.pick(0.7, 0.8), sx + 10.5, sx + 14.0, 12),
    ]);
    h.push(chain(cfg, sx, sy - 1.6, 15.8, 26.0));
    // bucket: steep keel, hoops, bail
    let zq = 9.4;
    let bk = diff(
        &lathe(cfg, &[[0.0, -3.4], [0.5, -3.4], [3.2, 0.0], [3.9, 5.0], [0.0, 5.0]], sx, sy - 1.6, zq, 28),
        &[lathe(cfg, &[[0.0, 3.4], [2.6, 3.4], [2.9, 6.0], [0.0, 6.0]], sx, sy - 1.6, zq, 28)],
    );
    h.extend([
        bk,
        lathe(cfg, &[[2.6, 3.4], [4.0, 3.4], [4.4, 3.8], [4.4, 5.2], [2.9, 5.2]], sx, sy - 1.6, zq, 28),
        heap(cfg, sx, sy - 1.6, zq + 3.4, 2.4, &mut rng, 6, 1.0),
    ]);
    h.extend(
        [-1.0, 1.0]
            .into_iter()
            .map(|s| rod(v(sx + s * 3.7, sy - 1.6, zq + 4.8), v(sx, sy - 1.6, zq + 9.2), cfg.pick(0.6, 0.7), 12)),
    );
    h.extend([ball(cfg, sx, sy - 1.6, zq + 9.2, 1.0, [1.0, 1.0, 1.0], 12)]);
    // stamp mill
    let (mx, my) = (11.6, 15.6);
    let mut ml =
        vec![frustum(&[mx - 8.6, mx + 8.6, my - 3.4, my + 3.2], PH - 0.3, &[mx - 8.2, mx + 8.2, my - 3.0, my + 3.2], PH + 4.4)];
    for s in [-1.0, 1.0] {
        let x = mx + s * 8.6;
        ml.extend([
            frustum(&[x - 1.4, x + 1.4, my - 3.2, my + 3.0], PH - 0.3, &[x - 1.1, x + 1.1, my - 1.6, my + 2.0], 31.0),
            bx(x - 1.5, x + 1.5, my - 5.6, my, PH - 0.3, PH + 11.6),
        ]);
        ml.extend([PH + 3.0, PH + 7.0].into_iter().map(|z| ball(cfg, x, my - 5.6, z, 0.75, [1.0, 0.7, 1.0], 12)));
    }
    for z in [20.4, 29.0] {
        ml.push(bx(mx - 9.6, mx + 9.6, my - 1.5, my + 1.9, z, z + 2.4));
        ml.extend([-8.6, -2.8, 2.8, 8.6].into_iter().map(|u| ball(cfg, mx + u, my - 1.5, z + 1.2, 0.75, [1.0, 0.7, 1.0], 12)));
    }
    ml.push(frustum(&[mx - 9.6, mx + 9.6, my - 1.5, my + 1.9], 31.39, &[mx - 8.4, mx + 8.4, my - 0.5, my + 0.9], 33.0));
    let lifts = v(0.6, 5.2, 2.8);
    for (u, q) in [-5.4, 0.0, 5.4].into_iter().zip(lifts.0) {
        let z = PH + 4.4 + q;
        let x = mx + u;
        ml.extend([
            frustum(&[x - 1.0, x + 1.0, my - 1.2, my + 1.2], z - 0.4, &[x - 2.0, x + 2.0, my - 2.2, my + 2.2], z + 0.8),
            bx(x - 2.0, x + 2.0, my - 2.2, my + 2.2, z + 0.79, z + 5.4),
            frustum(&[x - 2.0, x + 2.0, my - 2.2, my + 2.2], z + 5.38, &[x - 1.0, x + 1.0, my - 1.0, my + 1.0], z + 6.4),
        ]);
        ml.extend([
            bx(x - 1.0, x + 1.0, my - 0.8, my + 1.0, z + 5.0, 34.2 + q),
            bx(x - 1.3, x + 1.3, my - 3.4, my + 0.4, z + 9.0, z + 10.6),
            hull_points(
                &[-1.3, 1.3]
                    .into_iter()
                    .flat_map(|a| {
                        [[my - 3.4, z + 9.01], [my - 0.7, z + 9.01], [my - 0.7, z + 6.4]]
                            .into_iter()
                            .map(move |[y, zz]| v(x + a, y, zz))
                    })
                    .collect::<Vec<_>>(),
            ),
        ]);
        ml.extend([-1.6, 1.4].into_iter().map(|a| lump(x + a, my - 2.4, PH + 4.3, 0.95, &mut rng, 0.8)));
        if q > 0.0 {
            ml.push(bx(x - 1.0, x + 1.0, my - 0.8, my + 0.8, PH + 4.0, z));
        }
    }
    // cam shaft with lifting arms and a flywheel at its east end
    let (zc, yc) = (PH + 11.0, my - 4.4);
    ml.push(cyl_x(yc, zc, 1.3, mx - 9.6, mx + 13.2, cfg.seg(24)));
    for (u, a) in [-5.4, 0.0, 5.4].into_iter().zip([200.0, 70.0, 320.0].into_iter()) {
        ml.extend([
            cyl_x(yc, zc, 1.9, mx + u - 1.2, mx + u + 1.2, cfg.seg(24)),
            hull_points(
                &[-0.8, 0.8]
                    .into_iter()
                    .flat_map(|b| {
                        [[-40.0, 1.8], [40.0, 1.8], [-9.0, 3.3], [9.0, 3.3]].into_iter().map(move |[d, r]: [f64; 2]| {
                            v(mx + u + b, yc + (a + d).to_radians().cos() * r, zc + (a + d).to_radians().sin() * r)
                        })
                    })
                    .collect::<Vec<_>>(),
            ),
        ]);
    }
    let fx = mx + 11.6;
    let wr = 11.0;
    let whl =
        diff(&cyl_x(yc, zc, wr, fx - 0.9, fx + 0.9, cfg.seg(64)), &[cyl_x(yc, zc, wr - 1.8, fx - 3.0, fx + 3.0, cfg.seg(64))]);
    ml.extend([whl, cyl_x(yc, zc, 2.4, fx - 1.4, fx + 1.4, cfg.seg(24))]);
    ml.extend(
        [15.0, 75.0, 135.0]
            .into_iter()
            .map(|a| bx(fx - 0.7, fx + 0.7, -wr + 0.6, wr - 0.6, -0.8, 0.8).rotate(a, 0.0, 0.0).translate(0.0, yc, zc)),
    );
    // rails, cart, sorting table
    let ry = -10.4;
    let mut tk = arange(-22.6, 23.5, 4.5)
        .into_iter()
        .map(|x| bx(x - 1.1, x + 1.1, ry - 5.2, ry + 5.2, PH - 0.4, PH + 0.9))
        .collect::<Vec<_>>();
    for s in [-1.0, 1.0] {
        let y = ry + s * 2.7;
        tk.extend([
            bx(-24.0, 24.0, y - 0.55, y + 0.55, PH - 0.3, PH + 2.0),
            if !cfg.fdm {
                bx(-24.0, 24.0, y - 0.75, y + 0.75, PH + 1.3, PH + 2.0)
            } else {
                bx(-24.0, 24.0, y - 0.6, y + 0.6, PH, PH + 2.0)
            },
        ]);
    }
    tk.push(frustum(&[-24.6, -22.4, ry - 4.4, ry + 4.4], PH - 0.3, &[-24.4, -23.0, ry - 4.0, ry + 4.0], PH + 6.0));
    let ct = ore_cart(cfg, -9.0, ry, PH + 1.95, &mut rng, true);
    let (tx, ty) = (10.6, -20.4);
    let mut tb = [
        vec![bx(tx - 9.0, tx + 9.0, ty - 3.8, ty + 3.8, PH + 7.6, PH + 9.0)],
        [tx - 6.8, tx + 6.8]
            .into_iter()
            .map(|x| {
                frustum(&[x - 1.6, x + 1.6, ty - 3.2, ty + 3.2], PH - 0.3, &[x - 1.0, x + 1.0, ty - 3.4, ty + 3.4], PH + 7.7)
            })
            .collect::<Vec<_>>(),
    ]
    .concat();
    tb.extend([
        diff(
            &bx(tx - 9.4, tx + 9.4, ty - 4.2, ty + 4.2, PH + 7.6, PH + 10.2),
            &[bx(tx - 8.4, tx + 8.4, ty - 3.2, ty + 3.2, PH, PH + 20.0)],
        ),
        bx(tx - 0.6, tx + 0.6, ty - 3.6, ty + 3.6, PH + 8.9, PH + 10.2),
    ]);
    tb.extend([
        heap(cfg, tx - 5.6, ty + 0.4, PH + 8.9, 2.4, &mut rng, 8, 1.1),
        lump(tx - 2.2, ty - 1.4, PH + 8.9, 1.0, &mut rng, 0.8),
        crystals(cfg, tx + 4.2, ty + 0.2, PH + 8.9, 7, 5.2, &mut rng, 0.9, 2.2, 26.0),
        crystal(cfg, tx + 7.0, ty - 1.4, PH + 8.9, 0.8, 2.8, 10.0, 40.0, 0.0),
    ]);
    let misc = vec![
        basket(cfg, -1.4, -21.2, PH, 2.4, 4.0, None),
        glow_lamp(cfg, -11.0, -21.0, PH, 11.0),
        crystals(cfg, 21.6, -3.0, PH, 5, 7.5, &mut rng, 1.2, 2.4, 26.0),
        heap(cfg, 1.8, 1.8, PH, 3.2, &mut rng, 10, 1.4),
        stool(cfg, 1.6, -17.6, PH, 4.6, 1.8),
        rod(v(6.4, 1.4, PH), v(9.4, 3.0, PH + 12.5), cfg.pick(0.6, 0.7), 12),
        hull_points(
            &[
                v(-3.2, -0.4, -1.8),
                v(-3.2, 0.4, -1.8),
                v(3.2, -0.4, -1.8),
                v(3.2, 0.4, -1.8),
                v(-0.9, -0.8, 0.9),
                v(0.9, 0.8, 0.9),
                v(-0.9, 0.8, -0.8),
                v(0.9, -0.8, -0.8),
            ]
            .into_iter()
            .map(|V3([a, b, c])| v(9.4 + a, 3.0 + b, PH + 12.4 + c))
            .collect::<Vec<_>>(),
        ),
        toadstool(cfg, -20.4, -17.8, PH, 3.0, 2.0, None, None, 32),
    ];
    let body = diff(&union(&out), &cut);
    filled(vec![(
        "works",
        &union(&[vec![body], rungs, h, ml, tk, vec![ct], tb, misc].concat()) ^ &bx(-25.2, 25.2, -25.2, 25.2, 0.0, 200.0),
    )])
}

/// Riveted ore cart on four wheels, axis along X; wheels stand on z.
fn ore_cart(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng, load: bool) -> Manifold {
    let zb = z + 2.6;
    let (a, b) = ([-5.0, 5.0, -3.2, 3.2], [-6.2, 6.2, -4.2, 4.2]);
    let m = diff(&frustum(&a, zb, &b, zb + 6.4), &[frustum(&inset(a, 1.0), zb + 4.2, &inset(b, 1.2), zb + 6.5)]);
    let mut m = vec![
        m.clone(),
        diff(&bx(-6.6, 6.6, -4.6, 4.6, zb + 5.2, zb + 6.8), &[bx(-5.0, 5.0, -3.0, 3.0, zb, zb + 9.0)]),
        frustum(&[-6.0, 6.0, -4.0, 4.0], zb + 4.6, &[-6.6, 6.6, -4.6, 4.6], zb + 5.21),
    ];
    for s in [-1.0, 1.0] {
        for u in [-3.4, 0.0, 3.4] {
            m.push(hull_points(
                &[-0.7, 0.7]
                    .into_iter()
                    .flat_map(|q| {
                        [[3.0, zb], [3.7, zb], [4.4, zb + 5.4], [3.0, zb + 5.4]]
                            .into_iter()
                            .map(move |[v_, zz]| v(u + q, s * v_, zz))
                    })
                    .collect::<Vec<_>>(),
            ));
            m.extend([1.4, 3.6].into_iter().map(|q| ball(cfg, u, s * (3.75 + 0.1 * q), zb + q, 0.6, [1.0, 1.0, 1.0], 10)));
        }
        m.extend([-2.9, 2.9].into_iter().map(|u| {
            let p = minmax(s * 1.9, s * 3.3);
            cyl_y(u, z + 1.9, 2.0, p[0], p[1], cfg.seg(24))
        }));
        m.extend([-2.9, 2.9].into_iter().map(|u| {
            let p = minmax(s * 1.9, s * 4.0);
            cyl_y(u, z + 1.9, 0.8, p[0], p[1], 14)
        }));
        m.push(
            &bx(s * 7.2 - 0.6, s * 7.2 + 0.6, -1.0, 1.0, zb + 0.2, zb + 2.0)
                + &{
                    let p = minmax(s * 4.6, s * 7.4);
                    bx(p[0], p[1], -1.0, 1.0, zb + 0.2, zb + 1.6)
                },
        );
    }
    m.push(bx(-4.6, 4.6, -2.2, 2.2, z + 1.2, zb + 0.2));
    if load {
        m.extend([heap(cfg, 0.0, 0.0, zb + 5.0, 3.0, rng, 9, 1.35)]);
        m.extend({
            let mut list = Vec::new();
            for u in [-3.6, 3.6] {
                for v_ in [-1.6, 1.6] {
                    list.push(lump(u, v_, zb + 5.0, 1.4, rng, 0.8));
                }
            }
            list
        });
        m.extend([crystal(cfg, 3.0, 0.4, zb + 5.4, 0.8, 3.6, 20.0, 60.0, 0.0)]);
    }
    union(&m).translate(x, y, 0.0)
}

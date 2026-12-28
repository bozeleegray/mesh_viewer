//! Lake Dock (#116), 3x2. One piece.
use crate::geom::{interp, linspace, v, V3};
use crate::kits::cavern::{cable, cask, flags};
use crate::kits::deepworks::chain;
use crate::kits::underdark::{
    ball, basket, crystals, filled, fungi, glow_lamp, lathe, polar, rock, spire, toadstool, trumpet, turn, up, urn,
};
use crate::kits::village::{bx, cyl, cyl_x, diff, hull_points, revolve, rod, union};
use crate::kits::village_walls::pointed_shape;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Func};
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::CrossSection;
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 116;
    let mut rng = Rng::new(seed as u64);
    let (n1, n2, n3) = (Noise3::new(9.0, seed as u64), Noise3::new(2.2, (seed + 1) as u64), Noise3::new(4.0, (seed + 2) as u64));
    // shore, shallow shelf, deep water
    let (zs, za, zb) = (7.0, 3.6, 2.2);
    let (hx, hy) = (37.9, 25.2);
    let centers = vec![[-26.0, -18.0], [12.0, -21.5], [31.0, -4.0]];
    let h = move |gx: f64, gy: f64| {
        let z0 = 0.0 * gx + 0.0 * gy;
        let ys = 9.6 + 2.0 * n1.at(v(gx, z0, z0)) + 0.0035 * gx * gx;
        let yd = -2.0 + 2.6 * n1.at(v(gx * 0.8, z0 + 30.0, z0)) + 0.006 * gx * gx - 3.0;
        let e1 = ((gy - ys) / 2.0 + 0.5).clamp(0.0, 1.0);
        let e2 = ((gy - yd) / 1.1 + 0.5).clamp(0.0, 1.0);
        let mut rip = z0;
        for [cx, cy] in centers.iter().copied() {
            let q = ((gx - cx).powi(2) + (gy - cy).powi(2)).sqrt();
            rip = rip + 0.22 * (q * 2.0 * PI / 3.4).cos() * (-q / 13.0).exp();
        }
        let sw = 0.18 * ((gy + 2.0 * n3.at(v(gx, gy, z0))) * 2.0 * PI / 4.2).sin();
        let water = zb + (za - zb) * e2 + rip + sw * (1.0 - 0.4 * e2);
        let land = zs + 0.6 * n1.at(v(gx, gy, z0)) + 0.45 * n2.at(v(gx, gy, z0));
        return water * (1.0 - e1) + land * e1;
    };
    let fn_ = move |V3([gx, gy, gz]): V3| {
        let d = (gz - h(gx, gy)) * 0.75;
        let ed = (hx - gx.abs()).min(hy - gy.abs());
        return (d).max(-ed);
    };
    let mut ops = vec![add(Func(fn_, v(-hx, -hy, -1.0), v(hx, hy, zs + 2.0)), 0.0)];
    ops.extend(
        [
            [-35.0, 22.4, 27.0, 3.4],
            [-29.8, 23.4, 17.0, 2.4],
            [-36.0, 15.0, 15.0, 2.2],
            [35.0, 22.6, 22.0, 3.0],
            [36.2, 15.8, 14.0, 2.0],
            [-35.4, -22.8, 11.0, 2.2],
            [35.6, -23.0, 9.0, 1.9],
            [-31.0, -23.6, 6.0, 1.5],
        ]
        .into_iter()
        .enumerate()
        .map(|(i, [x, y, hh, r])| {
            add(spire(x, y, &[[0.0, r * 1.5], [3.0 + 0.2 * hh, r], [hh, 0.7]], seed + i as i64, 6.0, 0.6, [0.0, 0.0]), 1.0)
        }),
    );
    let lim = bx(-hx, hx, -hy, hy, 0.0, 200.0);
    let mut out = vec![&rock(cfg, &ops, 0.3) ^ &lim];
    // stone jetty: slab deck on pointed arches
    let (jx0, jx1, jy0, zj) = (-9.5, 9.5, -20.4, 11.0);
    let jet = bx(jx0, jx1, jy0, 13.0, 1.0, zj);
    let g = cfg.pick(0.4, 0.6);
    let mut face = Vec::new();
    for sx in [jx0, jx1] {
        let _s = if sx < 0.0 { -1.0 } else { 1.0 };
        face.extend([4.6, 8.4].into_iter().map(|z| bx(sx - 0.3, sx + 0.3, jy0 - 1.0, 13.0, z - g / 2.0, z + g / 2.0)));
        face.extend(
            [
                vec![v(-17.8, 4.6, 8.4), v(-6.8, 4.6, 8.4), v(5.0, 4.6, 8.4)],
                [-15.4, -10.2, -4.6, 1.0, 7.4].into_iter().map(|q| v(q, 8.4, 11.5)).collect::<Vec<_>>(),
            ]
            .concat()
            .into_iter()
            .map(|V3([q, a, b])| bx(sx - 0.3, sx + 0.3, q - g / 2.0, q + g / 2.0, a, b)),
        );
    }
    face.extend([4.6, 8.4].into_iter().map(|z| bx(jx0 - 1.0, jx1 + 1.0, jy0 - 0.3, jy0 + 0.3, z - g / 2.0, z + g / 2.0)));
    face.extend(
        [v(-4.6, 1.0, 4.6), v(4.6, 1.0, 4.6), v(0.0, 4.6, 8.4), v(-5.4, 8.4, 12.0), v(4.4, 8.4, 12.0)]
            .into_iter()
            .map(|V3([q, a, b])| bx(q - g / 2.0, q + g / 2.0, jy0 - 0.3, jy0 + 0.3, a, b)),
    );
    let keel = [-12.6, -1.0]
        .into_iter()
        .map(|q| pointed_shape(cfg, q, 2.0, 6.4, 6.4, -40.0, 40.0, 0.0, Some(48)).rotate(0.0, 0.0, 90.0))
        .collect::<Vec<_>>();
    let jet = diff(&jet, &[vec![flags(cfg, jx0, jx1, jy0, 13.0, zj, 9)], face, keel].concat());
    let mut cop = [[jx0, -1.0], [jx1, 1.0]]
        .into_iter()
        .map(|[sx, s]| {
            hull_points(
                &[jy0 - 0.6, 12.0]
                    .into_iter()
                    .flat_map(|y| {
                        [
                            [sx - s * 0.2, zj - 1.7],
                            [sx + s * 0.7, zj - 1.0],
                            [sx + s * 0.7, zj + 0.9],
                            [sx - s * 1.5, zj + 0.9],
                            [sx - s * 1.5, zj - 1.0],
                        ]
                        .into_iter()
                        .map(move |[x, z]| v(x, y, z))
                    })
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<Vec<_>>();
    cop.push(hull_points(
        &[jx0 - 0.7, jx1 + 0.7]
            .into_iter()
            .flat_map(|x| {
                [
                    [jy0 + 0.2, zj - 1.7],
                    [jy0 - 0.7, zj - 1.0],
                    [jy0 - 0.7, zj + 0.9],
                    [jy0 + 1.5, zj + 0.9],
                    [jy0 + 1.5, zj - 1.0],
                ]
                .into_iter()
                .map(move |[y, z]| v(x, y, z))
            })
            .collect::<Vec<_>>(),
    ));
    out.extend([jet]);
    out.extend(cop);
    let rg = vec![
        v(jx1 + 0.6, -6.8, 90.0),
        v(jx1 + 0.6, 5.0, 90.0),
        v(jx0 - 0.6, -6.8, -90.0),
        v(-4.6, jy0 - 0.6, 0.0),
        v(4.8, jy0 - 0.6, 0.0),
    ];
    out.extend(rg.iter().copied().map(|V3([x, y, a])| ring(cfg, x, y, 6.4, 1.8, cfg.pick(0.55, 0.65), a)));
    out.extend(rg.iter().copied().map(|V3([x, y, a])| turn(&bx(-1.3, 1.3, -0.75, 1.4, 7.0, 9.6), x, y, a)));
    // bollards with a cast line
    for [x, y] in [[7.4, -17.9], [-7.4, -17.9], [7.4, 1.2]] {
        out.push(lathe(
            cfg,
            &[[0.0, -0.3], [1.9, -0.3], [1.2, 0.8], [1.1, 3.2], [1.9, 4.2], [1.9, 4.8], [1.0, 5.6], [0.0, 5.8]],
            x,
            y,
            zj,
            20,
        ));
    }
    out.push(lathe(cfg, &[[0.9, 1.2], [1.9, 1.2], [2.1, 1.7], [1.9, 2.2], [0.9, 2.2]], 7.4, -17.9, zj, 20));
    // punt on the east side, moored by a line that sags to the coping
    out.push(punt(cfg, 19.0, -9.2, 2.6, 27.0, 9.6, 6.0));
    out.push(cable(cfg, &[v(8.9, -17.6, zj + 1.6), v(12.4, -18.6, zj - 0.6), v(17.0, -20.4, 7.6)], cfg.pick(0.55, 0.7), 12));
    // crane on the west edge: post, braced jib, windlass, net bag just clearing the slabs
    let (kx, ky) = (-5.6, 6.2);
    out.extend([
        hull_points(
            &[[zj - 0.4, 2.0], [zj + 3.0, 1.5]]
                .into_iter()
                .flat_map(|[z, w]| [-w, w].into_iter().flat_map(move |a| [-w, w].into_iter().map(move |b| v(kx + a, ky + b, z))))
                .collect::<Vec<_>>(),
        ),
        bx(kx - 1.4, kx + 1.4, ky - 1.4, ky + 1.4, zj, zj + 27.0),
        lathe(cfg, &[[0.0, 0.0], [2.1, 0.0], [2.1, 1.0], [0.0, 3.4]], kx, ky, zj + 26.9, 8),
    ]);
    let tip = -9.6;
    out.extend([
        bx(kx - 1.0, kx + 1.0, tip - 1.4, ky + 4.0, zj + 22.0, zj + 24.4),
        hull_points(
            &[-0.8, 0.8]
                .into_iter()
                .flat_map(|a| {
                    [[ky - 1.0, zj + 9.6], [ky - 1.0, zj + 12.4], [tip + 3.8, zj + 22.1], [tip + 6.8, zj + 22.1]]
                        .into_iter()
                        .map(move |[y, z]| v(kx + a, y, z))
                })
                .collect::<Vec<_>>(),
        ),
        hull_points(
            &[-0.8, 0.8]
                .into_iter()
                .flat_map(|a| {
                    [[ky + 1.2, zj + 18.2], [ky + 1.2, zj + 20.2], [ky + 4.0, zj + 22.1], [ky + 2.4, zj + 22.1]]
                        .into_iter()
                        .map(move |[y, z]| v(kx + a, y, z))
                })
                .collect::<Vec<_>>(),
        ),
    ]);
    out.extend([
        cyl_x(tip, zj + 22.6, 2.3, kx - 1.5, kx + 1.5, 28),
        cyl_x(tip, zj + 22.6, 0.9, kx - 2.2, kx + 2.2, 14),
        cable(cfg, &[v(kx, tip + 1.8, zj + 24.2), v(kx, ky - 1.2, zj + 26.2)], cfg.pick(0.5, 0.65), 12),
    ]);
    out.extend([cyl_x(ky + 3.0, zj + 6.0, 1.7, kx - 2.6, kx + 2.6, 24)]);
    out.extend([kx - 2.4, kx + 2.4].into_iter().map(|q| cyl_x(ky + 3.0, zj + 6.0, 2.5, q - 0.6, q + 0.6, 24)));
    out.extend([-1.0, 1.0].into_iter().map(|s| {
        hull_points(
            &[-0.7, 0.7]
                .into_iter()
                .flat_map(|a| {
                    [[ky + 1.0, zj + 1.6], [ky + 1.0, zj + 6.6], [ky + 3.8, zj + 5.0], [ky + 3.8, zj + 7.0]]
                        .into_iter()
                        .map(move |[y, z]| v(kx + s * 0.9 + a, y, z))
                })
                .collect::<Vec<_>>(),
        )
    }));
    out.extend([
        bx(kx + 2.8, kx + 4.0, ky + 2.4, ky + 3.6, zj + 5.4, zj + 9.4),
        cyl_x(ky + 3.0, zj + 9.0, 0.7, kx + 3.0, kx + 6.2, 12),
    ]);
    out.push(chain(cfg, kx, tip, zj + 14.6, zj + 21.0));
    let zn = zj;
    let prof = vec![[0.5, 0.0], [3.4, 3.0], [4.4, 6.0], [4.0, 8.6], [2.4, 11.6], [0.9, 14.0], [0.9, 15.2]];
    let r_ = |z: f64| {
        interp(
            z,
            &prof.iter().copied().map(|q| q[1]).collect::<Vec<_>>(),
            &prof.iter().copied().map(|q| q[0]).collect::<Vec<_>>(),
        )
    };
    let bag = lathe(
        cfg,
        &[
            vec![[0.0, -0.3]],
            prof.iter().copied().map(|[a, b]| [if a > 1.0 { a - 0.8 } else { a }, b]).collect::<Vec<_>>(),
            vec![[0.0, 15.2]],
        ]
        .concat(),
        kx,
        tip,
        zn,
        32,
    );
    let mut net = Vec::new();
    let rr = cfg.pick(0.42, 0.55);
    for k in 0..7 {
        for s in [-1.0, 1.0] {
            net.push(cable(
                cfg,
                &linspace(0.3, 14.0, 9)
                    .map(|z| up(polar(kx, tip, r_(z), 360.0 / 7.0 * k as f64 + s * 9.0 * z), zn + z))
                    .collect::<Vec<_>>(),
                rr,
                8,
            ));
        }
    }
    let fs = [
        [10.0, 4.4, 70.0, 20.0],
        [75.0, 6.8, 100.0, -25.0],
        [140.0, 4.6, 80.0, 30.0],
        [205.0, 7.0, 95.0, -20.0],
        [265.0, 4.8, 75.0, 25.0],
        [325.0, 7.6, 110.0, -30.0],
    ]
    .into_iter()
    .map(|[a, z, b, t]| {
        let p = polar(kx, tip, r_(z) + 0.25, a);
        fish(cfg, p[0], p[1], zn + z, 6.6, a + b, t)
    })
    .collect::<Vec<_>>();
    out.extend([bag]);
    out.extend(net);
    out.extend(fs);
    out.extend([lathe(cfg, &[[0.0, 0.0], [1.6, 0.0], [1.9, 0.7], [1.6, 1.4], [0.0, 1.4]], kx, tip, zn + 13.0, 16)]);
    // shore: drying rack with split fish, casks, crates, lamp, growths
    let (rx, ry) = (24.0, 19.0);
    out.extend([-1.0, 1.0].into_iter().map(|s| cyl(rx + s * 7.0, ry, zs - 1.0, 0.95, 16.0, 14)));
    out.extend([cyl_x(ry, zs + 13.6, 0.8, rx - 8.2, rx + 8.2, 14)]);
    out.extend(
        [-1.0, 1.0]
            .into_iter()
            .map(|s| cable(cfg, &[v(rx + s * 7.0, ry + 3.6, zs - 0.4), v(rx + s * 7.0, ry, zs + 6.0)], 0.75, 12)),
    );
    // fish hung by the tail, nose down
    for q in [-4.6, -1.6, 1.4, 4.4] {
        out.push(hull_points(
            &[-0.55, 0.55]
                .into_iter()
                .flat_map(|b| {
                    [[-0.3, 3.6], [0.3, 3.6], [-1.15, 6.6], [1.15, 6.6], [-0.45, 10.6], [0.45, 10.6], [-1.2, 13.0], [1.2, 13.0]]
                        .into_iter()
                        .map(move |[a, z]| v(rx + q + a, ry + b, zs + z))
                })
                .collect::<Vec<_>>(),
        ));
    }
    out.extend([
        cask(cfg, -17.4, 18.6, zs - 0.4, 2.6, 7.0, 0.0, false, false),
        cask(cfg, -22.6, 20.0, zs - 0.4, 2.3, 6.2, 0.0, false, false),
        cask(cfg, -20.6, 14.6, zs - 0.6, 2.2, 6.0, 30.0, true, false),
    ]);
    let cr = diff(
        &bx(-3.0, 3.0, -2.6, 2.6, 0.0, 5.0),
        &[
            vec![bx(-1.9, 1.9, -1.5, 1.5, 3.8, 6.0)],
            [1.5, 3.1]
                .into_iter()
                .map(|z| &bx(-4.0, 4.0, -4.0, 4.0, z, z + 0.4) - &bx(-2.8, 2.8, -2.4, 2.4, 0.0, 9.0))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    out.extend([
        cr.rotate(0.0, 0.0, 14.0).translate(13.4, 20.6, zs - 0.4),
        fish(cfg, 12.8, 20.4, zs + 4.3, 4.6, 60.0, 0.0),
        fish(cfg, 14.2, 21.0, zs + 4.4, 4.2, 110.0, 0.0),
    ]);
    out.extend([
        glow_lamp(cfg, -13.0, 14.6, zs - 0.2, 11.0),
        glow_lamp(cfg, 12.6, 13.6, zs - 0.4, 9.0),
        toadstool(cfg, -27.6, 15.6, zs - 0.4, 9.0, 4.6, Some(1.5), Some(&mut rng), 40),
        fungi(cfg, 30.6, 14.6, zs - 0.7, &mut rng, 3, 0.95, 3.2),
        crystals(cfg, -32.6, 9.0, 5.0, 6, 9.0, &mut rng, 1.2, 2.4, 26.0),
        trumpet(cfg, 3.0, 21.6, zs - 0.2, 5.0, 2.2),
        urn(cfg, 6.4, 18.8, zs - 0.2, 1.7, 4.4),
        crystals(cfg, -25.0, -10.0, 2.0, 5, 7.0, &mut rng, 1.1, 2.4, 26.0),
    ]);
    filled(vec![("dock", &union(&out) ^ &lim)])
}

/// Eyeless cave fish, nose to local -Y: smooth head, thick lips, dorsal and tail fins.
fn fish(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, ang: f64, tilt: f64) -> Manifold {
    let t = cfg.pick(0.4, 0.55);
    let mut m = vec![
        ball(cfg, 0.0, 0.0, 0.0, l * 0.42, [0.36, 1.0, 0.5], 20),
        ball(cfg, 0.0, -l * 0.36, -l * 0.02, l * 0.11, [1.0, 0.7, 0.7], 12),
    ];
    m.extend([
        hull_points(
            &[-1.0, 1.0]
                .into_iter()
                .flat_map(|s| {
                    [[l * 0.3, -l * 0.05], [l * 0.3, l * 0.05], [l * 0.56, -l * 0.17], [l * 0.56, l * 0.17], [l * 0.46, 0.0]]
                        .into_iter()
                        .map(move |[a, b]| v(s * t, a, b))
                })
                .collect::<Vec<_>>(),
        ),
        hull_points(
            &[-1.0, 1.0]
                .into_iter()
                .flat_map(|s| {
                    [[-l * 0.12, l * 0.12], [l * 0.18, l * 0.1], [l * 0.1, l * 0.28]]
                        .into_iter()
                        .map(move |[a, b]| v(s * t, a, b))
                })
                .collect::<Vec<_>>(),
        ),
    ]);
    union(&m).rotate(tilt, 0.0, 0.0).rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Mooring ring hanging flat against a face, outward -Y at ang 0, with its staple.
fn ring(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, t: f64, ang: f64) -> Manifold {
    let m = revolve(&cyl_section(r, t), cfg.seg(28)).rotate(90.0, 0.0, 0.0);
    turn(&union(&[m.translate(0.0, -t * 0.6, z), bx(-0.9, 0.9, -t * 2.2, 0.8, z + r - 0.9, z + r + 0.9)]), x, y, ang)
}

fn cyl_section(r: f64, t: f64) -> CrossSection {
    CrossSection::circle(t, 14 as i32).translate(r, 0.0)
}

/// Flat-bottomed boat, sloping ends towards local +-Y: strakes, thwarts, pole, bow lantern, a catch basket.
fn punt(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, w: f64, ang: f64) -> Manifold {
    let h = 4.6;
    let o = |w_: f64, l0: f64, l1: f64, z0: f64, z1: f64| {
        hull_points(
            &[-1.0, 1.0]
                .into_iter()
                .flat_map(|sx| {
                    [-1.0, 1.0].into_iter().flat_map(move |sy| {
                        [z0, z1].into_iter().map(move |zz| {
                            v(sx * w_ * (if zz == z1 { 1.0 } else { 0.86 }), sy * (if zz == z1 { l1 } else { l0 }), zz)
                        })
                    })
                })
                .collect::<Vec<_>>(),
        )
    };
    let t = cfg.pick(1.2, 1.5);
    let m = diff(&o(w / 2.0, l / 2.0 - 4.0, l / 2.0, -0.6, h), &[o(w / 2.0 - t, l / 2.0 - 5.0, l / 2.0 - 1.6, 1.0, h + 0.1)]);
    let mut m = vec![
        m.clone(),
        &bx(-w / 2.0 - 0.5, w / 2.0 + 0.5, -l / 2.0 - 0.5, l / 2.0 + 0.5, h - 1.0, h + 0.4)
            - &bx(-w / 2.0 + t, w / 2.0 - t, -l / 2.0 + 1.6, l / 2.0 - 1.6, h - 2.0, h + 1.0),
    ];
    m.extend([-l * 0.24, l * 0.16].into_iter().map(|y0| bx(-w / 2.0 + 0.6, w / 2.0 - 0.6, y0 - 1.1, y0 + 1.1, h - 1.7, h - 0.4)));
    m.extend([[-l / 2.0, -l / 2.0 + 3.2], [l / 2.0 - 3.2, l / 2.0]].into_iter().map(|[a, b]| {
        &bx(-w / 2.0 + 0.6, w / 2.0 - 0.6, a, b, 0.8, h + 0.4) ^ &o(w / 2.0, l / 2.0 - 4.0, l / 2.0, -0.6, h + 0.4)
    }));
    m.extend([
        cyl(0.0, -l / 2.0 + 1.8, h, cfg.pick(0.6, 0.7), 5.0, 12),
        lathe(cfg, &[[0.0, 4.4], [0.6, 4.4], [1.5, 5.4], [1.5, 7.4], [0.4, 9.0], [0.0, 9.0]], 0.0, -l / 2.0 + 1.8, h, 12),
    ]);
    m.extend([
        rod(v(-1.8, -l * 0.36, h + 0.3), v(1.2, l * 0.46, h + 0.9), cfg.pick(0.6, 0.7), 12),
        basket(cfg, 0.0, l * 0.02, 1.0, 1.9, 3.0, None),
        fish(cfg, 0.2, l * 0.02, 4.6, 4.2, 40.0, 0.0),
    ]);
    union(&m).rotate(0.0, 0.0, ang).translate(x, y, z)
}

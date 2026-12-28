//! Prison Pits (#118), 2x2. Pieces: base, grate_left, grate_right. Cavern floor at ZF, cells cut down to PH.
use crate::geom::{linspace, v, M3, V3};
use crate::kits::cavern::{cable, cask, flags, lump, niche, skull};
use crate::kits::underdark::filled;
use crate::kits::underdark::{
    ball, bracket, cave_plate, crystals, emblem, fungi, glow_lamp, lancet, lathe, puffball, rock, shackles, spire, stool,
    toadstool, turn, PH,
};
use crate::kits::village::{bx, cyl, cyl_x, cyl_y, diff, hull_points, minmax, rod, union};
use crate::kits::village_walls::pointed_shape;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cuboid, Displace};
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 118;
    let mut rng = Rng::new(seed as u64);
    let n = Noise3::new(3.0, seed as u64);
    let disp = move |V3([gx, gy, gz]): V3| 0.7 * n.at(v(gx, gy, gz * 0.7));
    let zf = 25.0;
    let mut ops =
        vec![add(Displace(Cuboid(v(0.0, 0.0, zf / 2.0), v(24.0, 24.0, zf / 2.0 + 1.0), 0.6, M3::ID), disp.clone(), 0.8), 1.2)];
    ops.extend(
        [
            [-23.4, 23.4, 48.0, 4.2],
            [23.6, -23.6, 33.0, 2.8],
            [-23.6, -23.6, 36.0, 3.0],
            [0.0, -24.0, 20.0, 2.4],
            [23.8, 4.0, 18.0, 2.4],
            [-23.8, 2.0, 15.0, 2.2],
        ]
        .into_iter()
        .enumerate()
        .map(|(i, [x, y, h, r])| {
            add(spire(x, y, &[[0.0, r * 1.4], [h * 0.3, r], [h, 0.7]], seed + i as i64, 6.0, 0.6, [0.0, 0.0]), 1.2)
        }),
    );
    let plate = cave_plate(cfg, 2.0, 2.0, seed, &[], &[], &[], ops, 0.7, 0.2);
    let lim = bx(-25.2, 25.2, -25.2, 25.2, 0.0, 200.0);
    // guard post
    let (gx_, gy_) = (-14.2, 14.6);
    let post = vec![add(
        spire(
            gx_,
            gy_,
            &[[zf - 2.0, 9.8], [zf + 6.0, 9.2], [zf + 28.0, 8.2], [zf + 38.0, 5.2], [zf + 48.0, 1.8], [zf + 53.0, 0.7]],
            seed + 30,
            13.0,
            0.7,
            [0.0, 0.0],
        ),
        0.0,
    )];
    let m = &plate
        ^ &(&lim
            ^ &(&(&(&bx(-60.0, 60.0, -60.0, 60.0, 0.0, zf) + &cyl(-23.4, 23.4, 0.0, 4.0, 90.0, cfg.seg(48)))
                + &cyl(23.6, -23.6, 0.0, 3.4, 90.0, cfg.seg(48)))
                + &cyl(-23.6, -23.6, 0.0, 3.4, 90.0, cfg.seg(48))));
    let mut ps = Vec::new();
    let mut pc = Vec::new();
    ps.push(pointed_shape(cfg, gx_, zf - 0.3, 12.0, 31.0, 5.2, 14.0, 1.7, None));
    pc.push(&pointed_shape(cfg, gx_, zf, 12.0, 31.0, -40.0, 21.0, 0.0, None) ^ &bx(-60.0, 60.0, 4.0, 60.0, 0.0, 100.0));
    // slit windows round the hut
    for a in [90.0, 180.0, -90.0] {
        let (f, c0) = lancet(cfg, gx_, gy_, a, zf + 11.0, 3.4, 13.0, 9.6, 4.0, true, 0.7, 0.04, 0.0);
        ps.push(f.clone());
        pc.push(c0);
    }
    let m = diff(&union(&[vec![m.clone(), rock(cfg, &post, 0.3)], ps].concat()), &pc);
    let px = 1.4;
    let mut pits = Vec::new();
    let c = cfg.pick(0.3, 0.4);
    // rebate depth for the grates
    let rb = 2.6;
    for s in [-1.0, 1.0] {
        let [x0, x1] = minmax(s * px, s * 21.6);
        pits.push(&bx(x0, x1, -21.0, 3.4, PH, 60.0) ^ &bx(-60.0, 60.0, -60.0, 60.0, 0.0, zf + 1.0));
        pits.push(bx(
            x0 - (if s < 0.0 { 0.7 } else { 0.0 }),
            x1 + (if s > 0.0 { 0.7 } else { 0.0 }),
            -22.2,
            4.6,
            zf - rb,
            zf + 1.0,
        ));
    }
    // steep stair from the ground at the back up to the floor
    let n_ = 9;
    let st = (0..n_)
        .map(|k| {
            bx(
                10.0,
                22.0,
                9.4 + 1.75 * k as f64,
                60.0,
                if k < n_ - 1 { zf - (k + 1) as f64 * (zf - PH) / n_ as f64 } else { PH },
                60.0,
            )
        })
        .collect::<Vec<_>>();
    // barred cell windows through the front and side rock
    let mut wn = Vec::new();
    let mut wc = Vec::new();
    let mut wb = Vec::new();
    let r = cfg.pick(0.75, 0.85);
    for (a, us) in [(0.0, [-15.8, -7.6, 7.6, 15.8].to_vec()), (90.0, [-12.6, -4.6].to_vec()), (-90.0, [4.6, 12.6].to_vec())] {
        for u in us.iter().copied() {
            let (w, h, z) = (4.6, 12.0, 8.0);
            wn.push(turn(&pointed_shape(cfg, u, z, w, h, -25.0, -22.0, 1.3, None), 0.0, 0.0, a));
            wn.push(turn(
                &hull_points(
                    &[-1.0, 1.0]
                        .into_iter()
                        .flat_map(|q| {
                            [
                                v(w / 2.0 + 1.7, -25.2, z - 1.6),
                                v(w / 2.0 + 1.7, -25.2, z + 0.05),
                                v(w / 2.0 + 1.7, -22.0, z + 0.05),
                                v(w / 2.0 + 1.0, -22.6, z - 4.4),
                            ]
                            .into_iter()
                            .map(move |V3([p, y, zz])| v(u + q * p, y, zz))
                        })
                        .collect::<Vec<_>>(),
                ),
                0.0,
                0.0,
                a,
            ));
            wc.push(turn(&pointed_shape(cfg, u, z, w, h, -40.0, -20.0, 0.0, None), 0.0, 0.0, a));
            wb.push(turn(
                &(&union(
                    &[
                        [-1.05, 1.05].into_iter().map(|q| cyl(u + q, -23.6, z - 0.4, r, h - 0.6, 14)).collect::<Vec<_>>(),
                        vec![cyl_x(-23.6, z + 5.4, r, u - 2.8, u + 2.8, 14)],
                    ]
                    .concat(),
                ) ^ &pointed_shape(cfg, u, z - 0.5, w, h + 0.5, -30.0, -20.0, 0.5, None)),
                0.0,
                0.0,
                a,
            ));
        }
    }
    let fl = vec![flags(cfg, -24.0, -20.0 + 44.0, 5.6, 9.0, zf, 2)];
    let m = diff(&union(&[vec![m.clone()], wn].concat()), &[pits, st, wc, fl].concat());
    let mut x = Vec::new();
    x.extend(wb);
    // cells: chains, cots of straw, bowls, bones
    for s in [-1.0, 1.0] {
        x.extend([
            shackles(cfg, s * 6.4, 3.4, zf - rb - 2.2, 6.6, 0.0),
            shackles(cfg, if s < 0.0 { s * 21.6 } else { 21.6 }, -9.0, zf - rb - 2.6, 5.0, if s < 0.0 { -90.0 } else { 90.0 }),
        ]);
    }
    x.extend([
        shackles(cfg, -15.6, 3.4, zf - rb - 2.2, 8.0, 0.0),
        skull(cfg, -6.0, -4.0, PH - 0.1, 1.8, 30.0),
        rod(v(-9.6, -5.6, PH + 0.5), v(-13.0, -3.4, PH + 0.5), 0.75, 12),
        rod(v(-9.0, -3.4, PH + 0.5), v(-12.4, -6.0, PH + 0.5), 0.75, 12),
    ]);
    x.extend([bx(-20.8, -14.0, -20.4, -8.0, PH - 0.2, PH + 1.6)]);
    x.extend((0..6).map(|_| lump(rng.uniform(-19.6, -15.2), rng.uniform(-19.0, -9.4), PH + 1.2, 1.3, &mut rng, 0.6)));
    x.extend([bx(3.0, 14.6, -20.6, -14.4, PH - 0.2, PH + 1.6)]);
    x.extend((0..6).map(|_| lump(rng.uniform(4.2, 13.4), rng.uniform(-19.4, -15.6), PH + 1.2, 1.3, &mut rng, 0.6)));
    x.extend([
        lathe(cfg, &[[0.0, -0.1], [1.3, -0.1], [1.9, 1.5], [1.1, 1.5], [0.8, 1.0], [0.0, 1.0]], 5.0, -9.4, PH, 20),
        puffball(cfg, 19.4, -18.6, PH, 1.7),
    ]);
    x.push(ladder(cfg, 15.6, -3.4, PH, 2.7, zf - rb - 0.6, 6.0, 7));
    // guard post: stool, key rack beside the door, lantern, emblem
    x.push(stool(cfg, gx_ - 2.6, 17.6, zf, 5.2, 2.0));
    let kr =
        vec![&bx(-5.7, 5.7, 0.0, 1.9, 9.4, 20.0) - &bx(-4.6, 4.6, -1.0, 0.6, 10.5, 19.2), bx(-5.9, 5.9, -0.6, 1.7, 19.6, 21.0)];
    let mut kr = vec![diff(
        &union(&kr),
        &[-2.7, 0.0, 2.7].into_iter().map(|q| bx(q - 0.3, q + 0.3, 1.2, 3.0, 9.0, 19.6)).collect::<Vec<_>>(),
    )];
    kr.extend([-1.0, 1.0].into_iter().map(|q| {
        hull_points(
            &[-0.9, 0.9]
                .into_iter()
                .flat_map(|a| {
                    [[0.1, 0.0], [1.4, 0.0], [0.1, 20.0], [1.4, 20.0]].into_iter().map(move |[b, z]| v(q * 5.0 + a, b, z))
                })
                .collect::<Vec<_>>(),
        )
    }));
    // big keys on hooks: ring bow, shank, bit
    for [u, l] in [[-3.0, 5.0], [0.0, 5.8], [3.0, 4.6]] {
        let t0 = cfg.pick(0.45, 0.55);
        let bow = &cyl_y(u, 17.0, 1.35, -0.5, 0.8, 20) - &cyl_y(u, 16.8, cfg.pick(0.55, 0.45), -2.0, 0.45, 14);
        kr.extend([
            bow,
            cyl_y(u, 18.2, 0.6, -1.0, 0.8, 12),
            bx(u - t0, u + t0, -0.5, 0.8, 16.0 - l, 16.0),
            bx(u - t0, u + 1.3, -0.5, 0.8, 16.0 - l, 17.2 - l),
            bx(u - t0, u + 1.0, -0.5, 0.8, 18.0 - l, 19.0 - l),
        ]);
    }
    x.push(union(&kr).translate(1.0, 6.4, zf - 0.1));
    x.push(emblem(cfg, 3.0, 7.4, 11.0).translate(gx_, 0.0, zf + 36.6));
    // winch crane with the chain hooked back to its post
    let (kx, ky) = (12.4, 7.0);
    let h_ = 25.0;
    x.extend([
        bx(kx - 1.4, kx + 1.4, ky - 1.4, ky + 1.4, zf - 0.3, zf + h_),
        hull_points(
            &[-1.0, 1.0]
                .into_iter()
                .flat_map(|a| {
                    [-1.0, 1.0].into_iter().flat_map(move |b| {
                        [[2.1, zf - 0.2], [1.4, zf + 3.4]].into_iter().map(move |[w, z]| v(kx + a * w, ky + b * w, z))
                    })
                })
                .collect::<Vec<_>>(),
        ),
        lathe(cfg, &[[0.0, 0.0], [2.1, 0.0], [2.1, 0.9], [0.0, 3.2]], kx, ky, zf + h_ - 0.1, 8),
    ]);
    let tip = -9.0;
    x.extend([
        bx(kx - 1.0, kx + 1.0, tip - 1.4, ky, zf + h_ - 4.4, zf + h_ - 2.0),
        hull_points(
            &[-0.8, 0.8]
                .into_iter()
                .flat_map(|a| {
                    [
                        [ky - 1.0, zf + h_ - 15.8],
                        [ky - 1.0, zf + h_ - 13.0],
                        [tip + 3.6, zf + h_ - 4.3],
                        [tip + 6.6, zf + h_ - 4.3],
                    ]
                    .into_iter()
                    .map(move |[y, z]| v(kx + a, y, z))
                })
                .collect::<Vec<_>>(),
        ),
    ]);
    x.extend([cyl_x(tip, zf + h_ - 3.6, 2.2, kx - 1.5, kx + 1.5, 28), cyl_x(tip, zf + h_ - 3.6, 0.9, kx - 2.2, kx + 2.2, 14)]);
    let (a, b) = (v(kx + 1.1, tip + 1.4, zf + h_ - 5.0), v(kx + 1.1, ky - 1.2, zf + h_ - 19.4));
    let k = 13;
    x.extend((0..k + 1).map(|i| {
        let p = a + (b - a) * i as f64 / k as f64;
        ball(cfg, p[0], p[1], p[2], 1.05, if i % 2 != 0 { [1.0, 0.8, 0.8] } else { [0.7, 1.0, 1.0] }, 12)
    }));
    x.push(cable(
        cfg,
        &[
            v(kx + 1.1, ky - 2.6, zf + 6.2),
            v(kx + 1.1, ky - 3.6, zf + 4.6),
            v(kx + 1.1, ky - 2.6, zf + 3.2),
            v(kx + 1.1, ky - 1.3, zf + 3.8),
        ],
        0.8,
        12,
    ));
    let dz = zf + 9.0;
    x.extend([cyl_x(ky, dz, 2.2, kx - 4.6, kx - 1.2, 24)]);
    x.extend([kx - 4.4, kx - 1.9].into_iter().map(|q| cyl_x(ky, dz, 3.0, q - 0.6, q + 0.6, 24)));
    x.extend([
        bx(kx - 6.0, kx - 4.8, ky - 0.7, ky + 0.7, dz - 0.6, dz + 4.4),
        cyl_x(ky, dz + 3.8, 0.7, kx - 7.6, kx - 5.2, 12),
        hull_points(
            &[-1.0, 1.0]
                .into_iter()
                .flat_map(|b| {
                    [[0.0, dz - 7.0], [0.4, dz - 7.0], [0.0, dz], [3.6, dz - 1.6], [3.6, dz]]
                        .into_iter()
                        .map(move |[q, zz]| v(kx - 1.0 - q, ky + b, zz))
                })
                .collect::<Vec<_>>(),
        ),
    ]);
    x.extend([
        glow_lamp(cfg, -0.6, 17.6, zf - 0.1, 11.0),
        cask(cfg, 5.6, 19.6, zf - 0.1, 2.4, 6.4, 0.0, false, false),
        fungi(cfg, -3.2, 21.0, zf - 0.2, &mut rng, 3, 0.95, 3.2),
        crystals(cfg, -4.6, -24.2, PH - 0.2, 4, 6.0, &mut rng, 0.9, 1.4, 26.0),
        bracket(cfg, -24.4, 16.0, 13.0, 2.0, -90.0),
        bracket(cfg, -24.4, 18.6, 17.6, 1.7, -90.0),
        bracket(cfg, 24.4, 15.0, 13.0, 2.0, 90.0),
        bracket(cfg, 24.4, 11.6, 9.6, 1.7, 90.0),
        toadstool(cfg, 3.4, 24.0, zf - 0.2, 2.6, 1.6, None, None, 32),
    ]);
    // back face between stair and spire: carved crescent niche
    let (f, c2, i2) = niche(cfg, 7.0, 5.0, 7.0, 15.0, -24.0, 2.2, "web", &mut rng);
    let base = &union(
        &[
            vec![diff(&union(&[m, turn(&f, 0.0, 0.0, 180.0)]), &[turn(&c2, 0.0, 0.0, 180.0)])],
            i2.iter().map(|q| turn(q, 0.0, 0.0, 180.0)).collect::<Vec<_>>(),
            x,
        ]
        .concat(),
    ) ^ &lim;
    // grates: flat iron lattices with a hinged hatch, lock and lifting ring
    let mut out = vec![("base", base)];
    for (s, name) in [(-1.0, "grate_left"), (1.0, "grate_right")] {
        let [x0, x1] = minmax(s * px, s * 22.3);
        let (x0, x1, y0, y1) = (x0 + c, x1 - c, -22.2 + c, 4.6 - c);
        let (z0, z1) = (zf - rb, zf - 0.2);
        let w = 2.0;
        let mut fr = vec![&bx(x0, x1, y0, y1, z0, z1) - &bx(x0 + w, x1 - w, y0 + w, y1 - w, 0.0, 99.0)];
        let bw = cfg.pick(1.4, 1.5);
        let (nx, ny) = (5, 6);
        fr.extend(
            linspace(x0 + w / 2.0, x1 - w / 2.0, (nx + 1) as usize).collect::<Vec<_>>()
                [1..linspace(x0 + w / 2.0, x1 - w / 2.0, (nx + 1) as usize).collect::<Vec<_>>().len() - 1]
                .iter()
                .copied()
                .map(|q| bx(q - bw / 2.0, q + bw / 2.0, y0 + 1.0, y1 - 1.0, z0, z1 - 0.3)),
        );
        fr.extend(
            linspace(y0 + w / 2.0, y1 - w / 2.0, (ny + 1) as usize).collect::<Vec<_>>()
                [1..linspace(y0 + w / 2.0, y1 - w / 2.0, (ny + 1) as usize).collect::<Vec<_>>().len() - 1]
                .iter()
                .copied()
                .map(|q| bx(x0 + 1.0, x1 - 1.0, q - bw / 2.0, q + bw / 2.0, z0, z1 - 0.9)),
        );
        fr.extend(linspace(x0 + w / 2.0, x1 - w / 2.0, (nx + 1) as usize).flat_map(|q| {
            [y0 + w / 2.0, y1 - w / 2.0].into_iter().map(move |p| ball(cfg, q, p, z1 - 0.2, 0.8, [1.0, 1.0, 0.8], 20))
        }));
        let cx = (x0 + x1) / 2.0;
        fr.extend([
            bx(cx - 2.6, cx + 2.6, y0 + 2.4, y0 + 5.4, z0, z1 + 0.6),
            &cyl(cx, y0 + 3.9, z1 + 0.5, 1.1, 0.8, 18) - &bx(cx - 0.35, cx + 0.35, y0 + 3.0, y0 + 4.8, z1 + 0.7, z1 + 3.0),
        ]);
        let yr = y0 + 13.2;
        fr.push(&cyl(cx, yr, z0, 3.4, z1 + 0.5 - z0, 32) - &cyl(cx, yr, 0.0, 3.4 - cfg.pick(1.1, 1.3), 99.0, 32));
        fr.extend([cx - 5.6, cx + 5.6].into_iter().map(|q| bx(q - 1.6, q + 1.6, y1 - 1.6 - 1.6, y1 - 0.2, z0, z1 + 0.7)));
        out.push((name, union(&fr)));
    }
    filled(out)
}

/// Ladder leaning from (y0, z0) up to (y1, z1).
fn ladder(cfg: &Cfg, x: f64, y0: f64, z0: f64, y1: f64, z1: f64, w: f64, n: i64) -> Manifold {
    let r = cfg.pick(0.7, 0.8);
    let mut m = [-1.0, 1.0]
        .into_iter()
        .map(|s| rod(v(x + s * w / 2.0, y0, z0), v(x + s * w / 2.0, y1, z1), r + 0.1, 14))
        .collect::<Vec<_>>();
    for i in 0..n {
        let f = (i as f64 + 0.7) / (n as f64 + 0.2);
        m.push(rod(
            v(x - w / 2.0, y0 + (y1 - y0) * f, z0 + (z1 - z0) * f),
            v(x + w / 2.0, y0 + (y1 - y0) * f, z0 + (z1 - z0) * f),
            r,
            12,
        ));
    }
    union(&m)
}

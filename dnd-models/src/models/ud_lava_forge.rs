//! Magma Forge (#108), 3x2. Pieces: base, roof.
use crate::geom::{linspace, v};
use crate::kits::cavern::{cask, heap, lump};
use crate::kits::deepworks::Face;
use crate::kits::deepworks::{fort, oct_slab, on_side, side_len, straps};
use crate::kits::underdark::{
    ball, cave_plate, chest, crystals, filled, frustum, glow_lamp, inset, lathe, lava, seat_hole, seat_plate, spire, turn, Area,
    PH,
};
use crate::kits::village::{arange, bx, cyl, cyl_y, diff, hull, hull_points, rod, union};
use crate::rng::Rng;
use crate::sdf::add;
use crate::{Built, Cfg, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 108;
    let mut rng = Rng::new(seed as u64);
    let zw = 38.0;
    let r = [-36.6, 21.4, -9.6, 23.8];
    let ops = [
        (33.0, 21.2, 5.2, 34.0),
        (26.6, 22.4, 3.4, 20.0),
        (35.4, 13.2, 2.8, 15.0),
        (35.6, -23.0, 2.6, 13.0),
        (-35.8, -23.2, 2.4, 12.0),
    ]
    .into_iter()
    .enumerate()
    .map(|(k, (x, y, a, h))| {
        add(
            spire(x, y, &[[0.0, a], [h * 0.3, a * 0.62], [h * 0.7, a * 0.35], [h, 0.6]], seed + k as i64, 7.0, 0.6, [0.0, 0.0]),
            1.2,
        )
    })
    .collect::<Vec<_>>();
    let plate = cave_plate(cfg, 3.0, 2.0, seed, &[Area::Rect([-38.0, 38.0, -26.0, 26.0])], &[], &[], ops, 0.7, 0.2);
    // door axis
    let dx = -8.0;
    let slits = |us: &[f64], z: f64| us.iter().map(|&u| Face::Slit { u, z, h: 13.0 }).collect::<Vec<_>>();
    let faces = [
        ("front", [vec![Face::Door(dx - (r[0] + r[1]) / 2.0)], slits(&[-22.5, 12.5, 22.5], 14.0)].concat()),
        ("left", slits(&[-8.0, 8.0], 14.0)),
        ("back", slits(&[-20.0, 0.0, 20.0], 16.0)),
    ];
    let (walls, mut cuts, inn) = fort(cfg, r, PH - 0.3, zw, 1.8, 3.4, &mut rng, &faces, true);
    // hearth arch in the east wall
    let hy = 2.6;
    let arch = turn(&oct_slab(0.0, PH, 11.0, 13.0, -1.0, 6.0, 2.4, None), r[1], hy, 90.0);
    cuts.push(turn(&oct_slab(0.0, PH + 1.0, 11.0, 12.0, -6.0, 9.0, 0.0, None), r[1], hy, 90.0));
    // magma channel: from the rock at the back right, past the hearth, round the corner and along the front
    let zl = PH + 1.0;
    let (ch_x, ch_y) = ([24.6, 31.4], [-20.9, -14.1]);
    let lv = vec![
        lava(ch_x[0], ch_x[1], ch_y[0], 20.0, zl, &mut rng),
        lava(-34.0, ch_x[0] + 0.1, ch_y[0], ch_y[1], zl, &mut rng),
        lava(inn[1] - 3.0, ch_x[0] + 0.1, hy - 5.5, hy + 5.5, zl, &mut rng),
    ];
    let mut curb = Vec::new();
    let kerb = |x0: f64, x1: f64, y0: f64, y1: f64, curb: &mut Vec<_>, rng: &mut Rng| {
        let along = x1 - x0 > y1 - y0;
        let l = if along { x1 - x0 } else { y1 - y0 };
        let n = ((l / 5.5).round_ties_even() as i64).max(1);
        for k in 0..n {
            let (a, b) = (l * k as f64 / n as f64 + 0.0, l * (k + 1) as f64 / n as f64);
            let h = 3.0 + rng.uniform(-0.25, 0.35);
            let q = if along { [x0 + a, x0 + b, y0, y1] } else { [x0, x1, y0 + a, y0 + b] };
            curb.push(frustum(&q, PH - 0.3, &inset(q, 0.35), PH + h));
        }
    };
    kerb(-36.0, 34.0, ch_y[0] - 2.2, ch_y[0], &mut curb, &mut rng);
    kerb(-36.0, ch_x[0], ch_y[1], ch_y[1] + 2.2, &mut curb, &mut rng);
    kerb(ch_x[1], ch_x[1] + 2.2, ch_y[0], 17.0, &mut curb, &mut rng);
    kerb(ch_x[0] - 2.2, ch_x[0], ch_y[1] + 2.2, hy - 7.8, &mut curb, &mut rng);
    kerb(ch_x[0] - 2.2, ch_x[0], hy + 7.8, 17.0, &mut curb, &mut rng);
    kerb(-36.2, -34.0, ch_y[0], ch_y[1], &mut curb, &mut rng);
    // grated bridge
    let zb = PH + 3.0;
    let (b0, b1) = (dx - 6.2, dx + 6.2);
    let grate = bx(b0, b1, ch_y[0] - 2.2, ch_y[1] + 2.2, zb, zb + 1.6);
    let bw = cfg.pick(1.0, 1.2);
    let (nx, ny) = (5, 4);
    let mut holes = Vec::new();
    for i in 0..nx {
        for j in 0..ny {
            let (ax, ay) = (
                b0 + 1.4 + (b1 - b0 - 2.8 + bw) * i as f64 / nx as f64,
                ch_y[0] + (ch_y[1] - ch_y[0] + bw) * j as f64 / ny as f64,
            );
            holes.push(bx(
                ax,
                ax + (b1 - b0 - 2.8 + bw) / nx as f64 - bw,
                ay,
                ay + (ch_y[1] - ch_y[0] + bw) / ny as f64 - bw,
                zb - 1.0,
                zb + 3.0,
            ));
        }
    }
    let mut br = vec![diff(&grate, &holes)];
    for s in [-1.0, 1.0] {
        let x = dx + s * 5.6;
        br.push(bx(x - 0.7, x + 0.7, ch_y[0] - 2.0, ch_y[1] + 2.0, zb + 7.6, zb + 8.9));
        for y in [ch_y[0] - 1.3, (ch_y[0] + ch_y[1]) / 2.0, ch_y[1] + 1.3] {
            br.extend([
                bx(x - 0.7, x + 0.7, y - 0.7, y + 0.7, zb, zb + 8.8),
                ball(cfg, x, y, zb + 9.2, 1.1, [1.0, 1.0, 1.0], 16),
            ]);
        }
        br.extend([0, 1].into_iter().map(|k| {
            hull_points(
                &[-0.6, 0.6]
                    .into_iter()
                    .flat_map(|a| {
                        [[k as f64, 0.0], [k as f64 + 0.22, 0.0], [k as f64 + 0.78, 1.0], [(k + 1) as f64, 1.0]]
                            .into_iter()
                            .map(|[q, c]| [ch_y[0] - 1.8 + (6.8 + 3.6) * 0.5 * q, zb + 0.8 + 6.8 * c])
                            .collect::<Vec<_>>()
                            .into_iter()
                            .map(move |[y, z]| v(x + a, y, z))
                    })
                    .collect::<Vec<_>>(),
            )
        }));
    }
    br.extend([
        bx(b0 + 0.4, b1 - 0.4, ch_y[1] + 2.1, r[2] + 0.9, PH - 0.3, PH + 1.6),
        bx(b0 + 0.4, b1 - 0.4, -24.6, ch_y[0] - 2.1, PH - 0.3, PH + 1.6),
    ]);
    let base = diff(&union(&[plate, walls, arch]), &[seat_hole(inn, PH, zw, 2.2), cuts].concat());
    let g = cfg.pick(0.35, 0.5);
    let flags = [
        arange(inn[0] + 7.0, inn[1] - 14.0, 7.4)
            .into_iter()
            .map(|x| bx(x - g / 2.0, x + g / 2.0, inn[2], inn[3], PH - 0.3, PH + 0.5))
            .collect::<Vec<_>>(),
        arange(inn[2] + 6.0, inn[3] - 2.0, 6.6)
            .into_iter()
            .map(|y| bx(inn[0], inn[1] - 14.5, y - g / 2.0, y + g / 2.0, PH - 0.3, PH + 0.5))
            .collect::<Vec<_>>(),
    ]
    .concat();
    let base = diff(&base, &[union(&flags)]);
    // interior
    let hx = inn[1];
    let mut fur = Vec::new();
    // hearth: kerbed bay of magma against the east wall, stone breast above
    fur.extend([
        bx(hx - 5.2, hx - 3.0, hy - 7.6, hy + 7.6, PH - 0.3, PH + 5.4),
        bx(hx - 5.2, hx + 0.5, hy + 5.5, hy + 7.7, PH - 0.3, PH + 5.4),
        bx(hx - 5.2, hx + 0.5, hy - 7.7, hy - 5.5, PH - 0.3, PH + 5.4),
    ]);
    fur.push(bx(hx - 5.6, hx - 2.8, hy - 8.0, hy + 8.0, PH + 5.3, PH + 6.6));
    fur.push(hull_points(
        &[-1.0, 1.0]
            .into_iter()
            .flat_map(|s| {
                [
                    (hx + 0.5, PH + 15.0),
                    (hx + 0.5, zw - 3.0),
                    (hx - 0.6, PH + 15.0),
                    (hx - 5.4, PH + 20.0),
                    (hx - 5.4, PH + 23.0),
                    (hx - 2.0, zw - 3.0),
                ]
                .into_iter()
                .map(move |(x, z)| v(x, hy + s * 8.0, z))
            })
            .collect::<Vec<_>>(),
    ));
    fur.extend([-6.0, -2.0, 2.0, 6.0].into_iter().map(|q| ball(cfg, hx - 5.4, hy + q, PH + 21.5, 0.8, [1.0, 1.0, 1.0], 12)));
    // anvil on its block
    let (ax, ay) = (1.0, 1.6);
    let zt = PH + 6.0;
    fur.extend([
        lathe(cfg, &[[0.0, -0.3], [4.4, -0.3], [3.8, 1.2], [3.6, 6.0], [0.0, 6.0]], ax, ay, PH, 8),
        lathe(cfg, &[[3.0, 2.6], [4.4, 2.6], [4.4, 3.9], [3.0, 3.9]], ax, ay, PH, 8),
    ]);
    fur.extend([
        frustum(&[ax - 3.0, ax + 3.0, ay - 1.9, ay + 1.9], zt - 0.1, &[ax - 1.7, ax + 1.7, ay - 1.1, ay + 1.1], zt + 1.6),
        frustum(&[ax - 1.7, ax + 1.7, ay - 1.1, ay + 1.1], zt + 1.55, &[ax - 3.6, ax + 3.4, ay - 1.7, ay + 1.7], zt + 3.2),
        bx(ax - 3.6, ax + 3.4, ay - 1.7, ay + 1.7, zt + 3.1, zt + 4.6),
        hull_points(
            &[
                [-1.0, 1.0]
                    .into_iter()
                    .flat_map(|s| [zt + 2.7, zt + 4.6].into_iter().map(move |z| v(ax + 3.3, ay + s * 1.6, z)))
                    .collect::<Vec<_>>(),
                [-1.0, 1.0]
                    .into_iter()
                    .flat_map(|s| [zt + 3.9, zt + 4.6].into_iter().map(move |z| v(ax + 7.0, ay + s * 0.5, z)))
                    .collect::<Vec<_>>(),
            ]
            .concat(),
        ),
        bx(ax - 1.2, ax + 3.0, ay - 0.6, ay + 0.6, zt + 4.5, zt + 5.4),
        bx(ax - 3.0, ax - 0.8, ay - 1.3, ay + 1.3, zt + 4.5, zt + 6.4),
    ]);
    // quench trough
    let (qx, qy) = (-9.0, 15.4);
    let tr = frustum(&[qx - 6.0, qx + 6.0, qy - 2.9, qy + 2.9], PH - 0.3, &[qx - 6.6, qx + 6.6, qy - 3.5, qy + 3.5], PH + 7.0);
    fur.extend([diff(&tr, &[bx(qx - 5.0, qx + 5.0, qy - 1.9, qy + 1.9, PH + 5.4, PH + 9.0)])]);
    fur.extend([-4.2, 0.0, 4.2].into_iter().map(|u| bx(qx + u - 0.7, qx + u + 0.7, qy - 3.7, qy + 3.7, PH - 0.3, PH + 6.0)));
    fur.extend([
        rod(v(qx + 2.5, qy + 0.4, PH + 5.0), v(qx + 6.8, qy - 3.0, PH + 12.0), cfg.pick(0.6, 0.7), 12),
        cyl_y(qx - 2.4, PH + 5.3, 0.5, qy - 1.95, qy + 1.95, 10),
    ]);
    // tool wall on the back wall: rail and hanging tools
    let yw = inn[3];
    fur.extend([PH + 21.0, PH + 11.0].into_iter().map(|z| bx(-33.0, -17.5, yw - 1.2, yw + 0.5, z, z + 1.5)));
    fur.extend([PH + 21.05, PH + 11.05].into_iter().map(|z0| {
        hull_points(
            &[-33.0, -17.5]
                .into_iter()
                .flat_map(|x| [(yw - 1.2, z0), (yw + 0.4, z0), (yw + 0.4, z0 - 1.8)].into_iter().map(move |(y, z)| v(x, y, z)))
                .collect::<Vec<_>>(),
        )
    }));
    let rt = cfg.pick(0.6, 0.7);
    let ty = yw - 1.0;
    for (k, u) in [-31.6, -28.2, -24.8, -21.4, -18.6].into_iter().enumerate() {
        fur.push(cyl(u, ty - 0.2, PH + 12.0, rt, 11.6, 12));
        if k % 2 == 0 {
            fur.extend([
                hull_points(
                    &[-1.0, 1.0]
                        .into_iter()
                        .flat_map(|sx| {
                            [ty - 1.3, yw]
                                .into_iter()
                                .flat_map(move |y| [PH + 23.4, PH + 25.6].into_iter().map(move |z| v(u + sx * 1.6, y, z)))
                        })
                        .collect::<Vec<_>>(),
                ),
                hull_points(
                    &[-1.0, 1.0]
                        .into_iter()
                        .flat_map(|sx| {
                            [(ty - 1.3, PH + 23.5), (yw, PH + 23.5), (yw, PH + 21.9)]
                                .into_iter()
                                .map(move |(y, z)| v(u + sx * 1.6, y, z))
                        })
                        .collect::<Vec<_>>(),
                ),
            ]);
        } else if k == 1 {
            fur.extend([
                rod(v(u, ty - 0.2, PH + 23.0), v(u - 1.2, ty - 0.2, PH + 26.0), rt, 12),
                rod(v(u, ty - 0.2, PH + 23.0), v(u + 1.2, ty - 0.2, PH + 26.0), rt, 12),
            ]);
        } else {
            fur.push(cyl_y(u, PH + 24.6, 1.9, ty - 0.9, yw, 20));
        }
    }
    // bench below
    let mut wb = [
        vec![bx(-33.4, -17.2, yw - 6.0, yw + 0.3, PH + 7.4, PH + 8.9)],
        [-32.2, -25.4, -18.4]
            .into_iter()
            .map(|x| bx(x - 1.0, x + 1.0, yw - 5.6, yw + 0.3, PH - 0.3, PH + 7.5))
            .collect::<Vec<_>>(),
    ]
    .concat();
    wb.extend([
        bx(-31.5, -28.0, yw - 4.6, yw - 2.2, PH + 8.8, PH + 10.0),
        lump(-24.0, yw - 3.4, PH + 8.8, 1.3, &mut rng, 0.8),
        rod(v(-22.4, yw - 5.0, PH + 9.4), v(-18.8, yw - 2.8, PH + 9.4), 0.7, 12),
    ]);
    fur.extend(wb);
    // lever bellows blowing into the hearth
    let (bx_, by, zq) = (9.6, 14.2, PH + 6.0);
    fur.extend([
        bx(bx_ - 6.2, bx_ - 4.4, by - 3.2, by + 3.2, PH - 0.3, PH + 6.2),
        bx(bx_ - 0.6, bx_ + 1.2, by - 2.8, by + 2.8, PH - 0.3, PH + 6.2),
    ]);
    let lo = hull_points(
        &[
            [zq, zq + 1.3].into_iter().map(|z| v(bx_ - 7.0, by - 4.2, z)).collect::<Vec<_>>(),
            [zq, zq + 1.3].into_iter().map(|z| v(bx_ - 7.0, by + 4.2, z)).collect::<Vec<_>>(),
            [-1.0, 1.0]
                .into_iter()
                .flat_map(|s| [zq, zq + 1.3].into_iter().map(move |z| v(bx_ + 3.4, by + s * 1.4, z)))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let mut folds = Vec::new();
    for k in 0..3 {
        let g_ = if k % 2 == 0 { 0.35 } else { 0.0 };
        let (z_a, z_b) = (zq + 1.2 + 1.5 * k as f64, zq + 1.2 + 1.5 * (k + 1) as f64);
        folds.push(hull_points(
            &[
                [-1.0, 1.0]
                    .into_iter()
                    .flat_map(|s| [z_a, z_b].into_iter().map(move |z| v(bx_ - 6.6 + g_, by + s * (3.8 - g_), z)))
                    .collect::<Vec<_>>(),
                [-1.0, 1.0]
                    .into_iter()
                    .flat_map(|s| {
                        [k as f64, k as f64 + 1.0].into_iter().map(move |q| v(bx_ + 3.2, by + s * 1.2, zq + 1.2 + 0.9 * q))
                    })
                    .collect::<Vec<_>>(),
            ]
            .concat(),
        ));
    }
    let up = hull_points(
        &[
            [-1.0, 1.0]
                .into_iter()
                .flat_map(|s| [zq + 5.6, zq + 6.9].into_iter().map(move |z| v(bx_ - 7.0, by + s * 4.2, z)))
                .collect::<Vec<_>>(),
            [-1.0, 1.0]
                .into_iter()
                .flat_map(|s| [zq + 3.8, zq + 5.1].into_iter().map(move |z| v(bx_ + 3.4, by + s * 1.4, z)))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let noz = hull_points(
        &[
            [-1.0, 1.0]
                .into_iter()
                .flat_map(|s| [zq + 0.4, zq + 3.6].into_iter().map(move |z| v(bx_ + 3.0, by + s * 1.2, z)))
                .collect::<Vec<_>>(),
            [-1.0, 1.0]
                .into_iter()
                .flat_map(|s| [zq - 0.4, zq + 1.6].into_iter().map(move |z| v(hx - 2.4 + s * 0.9, hy + 7.2, z)))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    fur.extend([lo]);
    fur.extend(folds);
    fur.extend([up, noz, bx(bx_ + 2.4, bx_ + 4.2, by - 1.4, by + 1.4, PH - 0.3, zq + 0.8)]);
    let post = vec![
        bx(bx_ - 1.0, bx_ + 0.6, by - 6.2, by - 4.6, PH - 0.3, PH + 21.0),
        bx(bx_ - 1.8, bx_ + 1.4, by - 6.9, by - 3.9, PH - 0.3, PH + 1.6),
    ];
    let lev = vec![
        rod(v(bx_ - 10.6, by - 4.4, PH + 14.4), v(bx_ + 4.4, by - 4.4, PH + 21.6), cfg.pick(0.75, 0.85), 14),
        ball(cfg, bx_ - 10.8, by - 4.4, PH + 14.3, 1.2, [1.0, 1.0, 1.0], 14),
        cyl_y(bx_ - 0.2, PH + 19.4, 1.1, by - 6.8, by - 3.2, 16),
        bx(bx_ - 7.0, bx_ - 5.4, by - 5.1, by - 3.4, zq + 5.6, PH + 17.4),
    ];
    fur.extend(post);
    fur.extend(lev);
    fur.extend([
        cask(cfg, -31.0, -3.4, PH, 2.7, 7.2, 0.0, false, false),
        heap(cfg, -24.8, -2.6, PH, 3.0, &mut rng, 9, 1.4),
        chest(cfg, -19.0, -4.0, PH, 0.0, 6.4, 4.0, 3.4),
    ]);
    let fur = &union(&fur) ^ &bx(inn[0] - 0.6, inn[1] + 0.6, inn[2] - 0.6, inn[3] + 0.6, PH - 0.4, zw - 2.4);
    let yard = vec![
        glow_lamp(cfg, -30.6, -11.8, PH, 10.0),
        heap(cfg, 16.0, -10.6, PH, 1.8, &mut rng, 6, 1.0),
        crystals(cfg, 35.6, 5.0, PH, 4, 7.0, &mut rng, 1.1, 1.8, 26.0),
    ];
    let lim = bx(-37.9, 37.9, -25.2, 25.2, 0.0, 200.0);
    let base = &union(&[vec![base.clone(), fur], lv, curb, br, yard].concat()) ^ &lim;
    // stone slab roof: hipped at 45 degrees, straps on the hips, flue over the hearth
    let top = inset(r, 1.8);
    let hr = (top[3] - top[2]) / 2.0 - 3.4;
    let e = inset(top, -1.0);
    let mut m = vec![
        frustum(&top, zw, &e, zw + 1.0),
        frustum(&e, zw + 0.99, &e, zw + 2.4),
        frustum(&e, zw + 2.39, &inset(e, hr), zw + 2.4 + hr),
        seat_plate(inn, zw, 2.2),
    ];
    // overlapping slab courses
    let k = 4;
    for i in 1..k {
        let q = hr * i as f64 / k as f64;
        m.push(frustum(&inset(e, q - 0.75), zw + 2.4 + q - 0.0, &inset(e, q + 1.6), zw + 2.4 + q + 2.35));
        m.push(frustum(&inset(e, q), zw + 1.65 + q, &inset(e, q - 0.75), zw + 2.41 + q));
    }
    let rf = union(&m);
    let g = cfg.pick(0.45, 0.65);
    // joints between the slabs
    let mut jc = Vec::new();
    for side in ["front", "back", "left", "right"] {
        let l = side_len(side, e);
        for i in 0..k {
            let (q0, q1) = (hr * i as f64 / k as f64, hr * (i + 1) as f64 / k as f64);
            let n = ((l - 2.0 * q1) / 9.5) as i64;
            for j in 0..n + 1 {
                let u = (j as f64 - n as f64 / 2.0 + (if i % 2 != 0 { 0.25 } else { -0.25 })) * 9.5;
                if u.abs() < l / 2.0 - q1 - 2.5 {
                    jc.push(on_side(
                        &hull_points(
                            &[-1.0, 1.0]
                                .into_iter()
                                .flat_map(|s| {
                                    [
                                        (q0 + 0.2, zw + 2.4 + q0 + (if i != 0 { 0.75 } else { 0.1 })),
                                        (q1 - 0.4, zw + 2.4 + q1 - 0.1),
                                        (q0 + 0.2 - 3.0, zw + 2.4 + q0 + 3.0),
                                        (q1 - 3.4, zw + 2.4 + q1 + 3.0),
                                    ]
                                    .into_iter()
                                    .map(move |(y, z)| v(u + s * g / 2.0, y, z))
                                })
                                .collect::<Vec<_>>(),
                        ),
                        side,
                        e,
                    ));
                }
            }
        }
    }
    let rf = diff(&rf, &jc);
    let zr = zw + 2.4 + hr;
    let mut hips = Vec::new();
    let tr_ = inset(e, hr);
    for (x, y) in [(0, 2), (1, 2), (0, 3), (1, 3)] {
        let (a, b) = (v(e[x as usize], e[y as usize], zw + 2.2), v(tr_[x as usize], tr_[y as usize], zr));
        let w = 1.5;
        hips.push(hull(
            &[a + (b - a) * 0.04, b].into_iter().map(|p| ball(cfg, p[0], p[1], p[2], w, [1.0, 1.0, 1.0], 8)).collect::<Vec<_>>(),
        ));
        hips.extend([0.2, 0.4, 0.6, 0.8].into_iter().map(|q| {
            let p = a + (b - a) * q + v(0.0, 0.0, 1.2);
            ball(cfg, p[0], p[1], p[2], 1.0, [1.0, 1.0, 1.0], 12)
        }));
    }
    let ridge = [
        vec![frustum(&inset(tr_, -1.6), zr - 1.0, &inset(tr_, -0.6), zr + 1.6)],
        linspace(tr_[0], tr_[1], 6)
            .flat_map(|x| {
                [tr_[2] + 0.6, tr_[3] - 0.6].into_iter().map(move |y| ball(cfg, x, y, zr + 1.6, 0.9, [1.0, 1.0, 1.0], 12))
            })
            .collect::<Vec<_>>(),
    ]
    .concat();
    let (fx, fy) = (13.0, 4.0);
    let mut flue = vec![
        frustum(&[fx - 4.0, fx + 4.0, fy - 4.0, fy + 4.0], zw + 8.0, &[fx - 3.4, fx + 3.4, fy - 3.4, fy + 3.4], zr + 9.0),
        frustum(&[fx - 3.4, fx + 3.4, fy - 3.4, fy + 3.4], zr + 8.9, &[fx - 4.6, fx + 4.6, fy - 4.6, fy + 4.6], zr + 10.2),
        bx(fx - 4.6, fx + 4.6, fy - 4.6, fy + 4.6, zr + 10.1, zr + 11.8),
    ];
    for s in ["front", "back", "left", "right"] {
        flue.push(on_side(
            &straps(cfg, 7.0, zr + 4.4, 1.8, 0.0, 0.0, 0.6, 2.6, true),
            s,
            [fx - 3.6, fx + 3.6, fy - 3.6, fy + 3.6],
        ));
    }
    let mut vents = Vec::new();
    for vx in [-24.0, -12.0] {
        vents.extend([
            frustum(&[vx - 2.6, vx + 2.6, 4.9, 10.1], zr - 2.0, &[vx - 2.2, vx + 2.2, 5.3, 9.7], zr + 4.2),
            frustum(&[vx - 2.2, vx + 2.2, 5.3, 9.7], zr + 4.1, &[vx - 3.2, vx + 3.2, 4.3, 10.7], zr + 5.1),
            bx(vx - 3.2, vx + 3.2, 4.3, 10.7, zr + 5.09, zr + 6.2),
            frustum(&[vx - 3.2, vx + 3.2, 4.3, 10.7], zr + 6.19, &[vx - 1.0, vx + 1.0, 6.5, 8.5], zr + 8.0),
        ]);
    }
    let b = inset(inn, 2.0);
    let hb = (b[3] - b[2]) / 2.0 - 1.6;
    let core = vec![
        bx(b[0], b[1], b[2], b[3], zw - 6.0, zw + 0.6),
        frustum(&b, zw + 0.59, &inset(b, hb), zw + 0.6 + hb),
        frustum(&[fx - 2.0, fx + 2.0, fy - 2.0, fy + 2.0], zw + 5.0, &[fx - 2.0, fx + 2.0, fy - 2.0, fy + 2.0], zr + 20.0),
    ];
    let roof = diff(&union(&[vec![rf], hips, ridge, flue, vents].concat()), &core);
    filled(vec![("base", base), ("roof", &roof ^ &lim)])
}

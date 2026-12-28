//! Fungus Farm (#101), 3x2. Pieces: base, shed_roof.
use crate::geom::{interp, v, M3, V3};
use crate::kits::cavern::{path, paving};
use crate::kits::underdark::{
    ball, basket, bracket, cave_plate, crystals, fungi, glow_lamp, lancet, lathe, morel, polar, portal, puffball, rock, room,
    seat_cut, seat_plug, spire, toadstool, trumpet, turn, urn, Area, PH,
};
use crate::kits::village::{arange, bx, cone, cyl, cyl_y, diff, hull, on_face, rod, union};
use crate::kits::village_walls::{face_len, stone_texture};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Displace, Ellipsoid, Func};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 101;
    let mut rng = Rng::new(seed as u64);
    let (sx, sy, zs) = (21.8, 8.0, 40.0);
    let prof = vec![[0.0, 12.8], [6.0, 11.5], [22.0, 10.7], [zs, 10.4]];
    let plate = cave_plate(
        cfg,
        3.0,
        2.0,
        seed,
        &[Area::Disc([sx, -8.0, 7.0])],
        &[[27.5, -18.5, 6.5, 3.6]],
        &[
            [35.6, -22.8, 10.0, 2.0],
            [35.8, -9.5, 7.0, 1.7],
            [36.0, 22.6, 13.0, 2.2],
            [13.0, 23.0, 8.0, 1.9],
            [18.5, -23.0, 5.0, 1.4],
        ],
        vec![add(spire(sx, sy, &prof, seed, 15.0, 0.7, [0.0, 0.0]), 1.5)],
        0.7,
        0.2,
    );
    // terraces: three stepped beds
    let (x0, x1) = (-37.4, 0.4);
    let beds = vec![v(-7.5, 3.5, 6.0), v(3.5, 14.0, 11.0), v(14.0, 24.9, 16.0)];
    let mut out = vec![plate];
    for (k, V3([y0, y1, z])) in beds.iter().copied().enumerate() {
        let sides = |side: &'static str| if k == 2 { vec!["front", side, "back"] } else { vec!["front", side] };
        out.push(drystone(cfg, x0, x1, y0, 24.9, PH - 0.4, z, &mut rng, &sides("left")));
        out.push(soil(cfg, x0 + 1.8, x1 - 0.6, y0 + 1.9, (y1 + 0.2).min(23.4), z - 0.4, z + 0.5, seed + k as i64));
        // coping slabs
        let mut xs = x0 - 0.2;
        while xs < x1 - 0.5 {
            let xe = (xs + rng.uniform(cfg.choose([4.5, 7.5], [6.5, 9.5])[0], cfg.choose([4.5, 7.5], [6.5, 9.5])[1])).min(x1);
            let xe = if x1 - xe < 3.5 { x1 } else { xe };
            out.push(bx(xs + 0.2, xe - 0.2, y0 - 0.9, y0 + 1.9, z - 0.3, z + 1.0 + rng.uniform(0.0, 0.4)));
            xs = xe;
        }
    }
    let [b1, b2, b3] = [beds[0][2] + 0.4, beds[1][2] + 0.4, beds[2][2] + 0.4];
    let mut big = vec![
        toadstool(cfg, -29.0, 19.2, b3.clone(), 13.0, 6.6, Some(2.0), Some(&mut rng), 48),
        toadstool(cfg, -13.5, 20.2, b3.clone(), 18.0, 5.0, Some(1.6), Some(&mut rng), 48),
        toadstool(cfg, -20.2, 18.4, b3.clone(), 7.5, 3.6, None, Some(&mut rng), 32),
        toadstool(cfg, -4.8, 19.6, b3.clone(), 9.0, 4.2, None, Some(&mut rng), 32),
        toadstool(cfg, -34.2, 22.0, b3.clone(), 5.0, 2.2, None, None, 32),
        toadstool(cfg, -9.0, 17.6, b3, 4.0, 1.9, None, None, 32),
    ];
    big.extend([
        trumpet(cfg, -31.5, 8.6, b2.clone(), 10.5, 4.2),
        trumpet(cfg, -23.0, 9.4, b2.clone(), 13.0, 4.8),
        trumpet(cfg, -14.5, 8.4, b2.clone(), 9.0, 3.8),
        trumpet(cfg, -6.5, 9.2, b2.clone(), 11.5, 4.2),
        trumpet(cfg, -27.0, 6.9, b2.clone(), 5.0, 2.0),
        trumpet(cfg, -18.6, 7.0, b2.clone(), 5.6, 2.2),
        trumpet(cfg, -10.4, 7.1, b2.clone(), 5.0, 2.0),
        trumpet(cfg, -2.2, 7.3, b2, 5.2, 2.0),
    ]);
    big.extend([
        puffball(cfg, -32.0, -1.5, b1.clone(), 3.2),
        puffball(cfg, -26.2, -2.6, b1.clone(), 2.2),
        puffball(cfg, -22.6, 0.4, b1.clone(), 2.7),
        morel(cfg, -16.6, -2.0, b1.clone(), 9.5, 2.9),
        morel(cfg, -11.6, 0.2, b1.clone(), 7.0, 2.3),
        morel(cfg, -8.0, -3.0, b1.clone(), 5.4, 1.9),
        puffball(cfg, -3.6, -0.8, b1, 2.6),
    ]);
    out.extend(big);
    // irrigation: spring basin, stepped cascade, channel along the front, sluice
    let (cx0, cx1) = (0.4, 7.4);
    let mut cas = Vec::new();
    for (k, V3([y0, _, z])) in beds.iter().copied().enumerate() {
        let sides: &[&str] = if k == 2 { &["front", "right", "back"] } else { &["front", "right"] };
        cas.push(drystone(cfg, cx0, cx1, y0, 24.9, PH - 0.4, z + 1.6, &mut rng, sides));
    }
    let chan = drystone(cfg, x0, cx1, -14.0, -7.4, PH - 0.4, PH + 3.4, &mut rng, &["front", "left", "right"]);
    let cx = (cx0 + cx1) / 2.0;
    let cw = 1.9;
    let mut cut = beds
        .iter()
        .copied()
        .map(|V3([y0, y1, z])| bx(cx - cw, cx + cw, y0 - 2.0, (y1 + 0.1).min(22.4), z + 0.2, z + 9.0))
        .collect::<Vec<_>>();
    cut.extend([
        bx(x0 + 2.4, cx + cw, -12.4, -9.0, PH + 1.6, PH + 9.0),
        bx(cx - cw, cx + cw, -12.4, -7.3, PH + 1.6, PH + 20.0),
        cyl(cx, 19.6, beds[2][2] + 0.2, 2.6, 9.0, cfg.seg(32)),
    ]);
    let mut water = [v(-7.5, PH + 1.4, 6.0), v(3.5, 6.0, 11.0), v(14.0, 11.0, 16.0)]
        .into_iter()
        .map(|V3([y0, z0, z1])| {
            hull(&[
                bx(cx - cw + 0.1, cx + cw - 0.1, y0 - 1.7, y0 + 0.4, z0, z0 + 0.1),
                bx(cx - cw + 0.1, cx + cw - 0.1, y0 - 0.5, y0 + 0.4, z1 + 0.5, z1 + 0.6),
            ])
        })
        .collect::<Vec<_>>();
    // ripples
    water.extend(arange(x0 + 5.0, cx1 - 6.0, 3.1).into_iter().map(|x| cyl_y(x, PH + 1.3, 0.55, -12.4, -9.0, 12)));
    water.extend({
        let mut list = Vec::new();
        for V3([y0, y1, z]) in beds.iter().copied() {
            for q in [-0.9, 0.7] {
                list.push(cyl_y(cx + q, z + 0.05, 0.4, y0 + 0.5, y1.min(22.0), 10));
            }
        }
        list
    });
    out.extend([diff(&union(&[cas, vec![chan]].concat()), &cut)]);
    out.extend(water);
    // sluice gate
    let gx = -6.0;
    out.extend([-13.0, -8.4].into_iter().map(|y| bx(gx - 0.9, gx + 0.9, y - 1.0, y + 1.0, PH, PH + 12.0)));
    out.extend([
        bx(gx - 1.2, gx + 1.2, -14.4, -7.0, PH + 11.4, PH + 13.2),
        bx(gx - 0.6, gx + 0.6, -12.6, -8.8, PH + 1.2, PH + 8.2),
    ]);
    out.extend([3.0, 6.6].into_iter().map(|q| bx(gx - 0.9, gx + 0.9, -12.6, -8.8, PH + q, PH + q + 1.1)));
    out.extend([
        cyl(gx, -10.7, PH + 7.5, cfg.pick(0.7, 0.8), 8.4, 16),
        cyl_y(gx, PH + 15.4, cfg.pick(0.6, 0.75), -12.9, -8.5, 16),
    ]);
    // slab bridge
    out.push(&bx(-20.5, -13.5, -14.6, -6.8, PH + 3.2, PH + 4.6) - &bx(-17.2, -16.8, -20.0, 0.0, PH + 4.2, PH + 9.0));
    out.push(bx(-19.8, -14.2, -16.8, -14.2, PH - 0.3, PH + 2.2));
    let base = union(&out);
    // tool shed in a hollow stalk
    let (r0, r1) = (8.6, 7.5);
    let (ps, pc) = portal(cfg, 11.0, 31.0, sy - 13.4, sy - 5.0, PH, sx, "knob");
    let ws = [90.0, 180.0, -90.0]
        .into_iter()
        .map(|a| lancet(cfg, sx, sy, a, 14.0, 3.0, 12.0, 11.4, 7.0, false, 0.7, 0.0, 0.0))
        .collect::<Vec<_>>();
    let base = diff(
        &union(&[vec![base.clone(), ps], ws.iter().cloned().map(|(f, _)| f).collect::<Vec<_>>()].concat()),
        &[
            vec![
                room(cfg, sx, sy, r0, PH, r1, zs + 1.0, 10, 0.4),
                seat_cut(cfg, sx, sy, r1, zs, 180.0),
                pc,
                paving(cfg, sx, sy, r0, PH, &mut rng),
            ],
            ws.iter().cloned().map(|(_, c)| c.clone()).collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let mut fur = vec![
        &bx(-r0 - 1.0, r0 + 1.0, 5.2, 9.5, 30.0, 31.6) ^ &cyl(0.0, 0.0, 0.0, r0 + 0.8, 60.0, 48),
        &hull(&[bx(-6.4, 6.4, 7.0, 9.5, 27.0, 27.1), bx(-6.4, 6.4, 5.2, 9.5, 30.0, 30.1)])
            ^ &cyl(0.0, 0.0, 0.0, r0 + 0.8, 60.0, 48),
    ];
    fur.extend([-3.0, 0.0, 3.0].into_iter().map(|q| urn(cfg, q, 6.6, 31.5, 1.2, 3.2)));
    let mut fur = fur.iter().map(|m| m.translate(sx, sy, 0.0)).collect::<Vec<_>>();
    fur.extend([
        tool(cfg, "rake", v(sx - 5.2, sy + 1.0, PH + 0.1), v(sx - 7.3, sy + 2.4, PH + 21.0), 0.0),
        tool(cfg, "hoe", v(sx + 5.4, sy + 1.6, PH + 0.1), v(sx + 7.4, sy + 2.8, PH + 19.0), 0.0),
        basket(cfg, sx + 2.6, sy + 4.6, PH, 2.4, 3.6, Some("fungi")),
        ball(cfg, sx - 2.8, sy + 5.0, PH + 1.7, 2.3, [1.0, 0.85, 1.1], 20),
        cone(sx - 2.8, sy + 5.0, PH + 3.6, 0.8, 1.3, 1.6, 16),
    ]);
    // yard: baskets, compost heap, lamp
    let mut yard = vec![
        basket(cfg, 1.4, -18.6, PH, 3.2, 4.6, Some("fungi")),
        basket(cfg, -5.0, -20.2, PH, 2.7, 4.0, None),
        basket(cfg, 6.2, -22.2, PH, 2.2, 3.4, Some("fungi")),
    ];
    let (hx, hy) = (-28.5, -19.6);
    let bw = cfg.fdm_min(1.4, 1.5);
    let bin = vec![
        bx(hx - 7.0, hx + 7.0, hy + 4.2 - bw, hy + 4.2, PH - 0.4, PH + 6.0),
        bx(hx - 7.0, hx - 7.0 + bw, hy - 4.4, hy + 4.2, PH - 0.4, PH + 5.0),
        bx(hx + 7.0 - bw, hx + 7.0, hy - 4.4, hy + 4.2, PH - 0.4, PH + 5.0),
    ];
    let mut bin = vec![diff(
        &union(&bin),
        &[1.7, 3.6]
            .into_iter()
            .map(|q| {
                &bx(hx - 9.0, hx + 9.0, hy - 9.0, hy + 9.0, PH + q, PH + q + 0.35)
                    - &bx(hx - 6.75, hx + 6.75, hy - 4.2, hy + 3.95, 0.0, 20.0)
            })
            .collect::<Vec<_>>(),
    )];
    bin.extend(
        [-6.4, 6.4]
            .into_iter()
            .flat_map(|sx_| [-4.2, 3.6].into_iter().map(move |sy_| cyl(hx + sx_, hy + sy_, PH - 0.4, 1.0, 7.4, 12))),
    );
    let n = Noise3::new(1.8, (seed + 9) as u64);
    let heap = &rock(
        cfg,
        &[add(
            Displace(
                Ellipsoid(v(hx, hy - 0.2, PH + 0.4), v(6.2, 4.4, 5.8), M3::ID),
                move |V3([gx_, gy, gz]): V3| { 0.7 * n.at(v(gx_, gy, gz)) }.clone(),
                0.7,
            ),
            0.0,
        )],
        0.35,
    ) ^ &bx(-37.0, 37.0, -25.0, 25.0, PH - 0.4, 40.0);
    let scraps = [v(-3.4, -1.0, 4.4), v(2.8, 0.8, 4.8), v(0.4, -2.4, 4.7)]
        .into_iter()
        .map(|V3([a, b, c])| {
            if cfg.fdm {
                ball(cfg, hx + a, hy + b, PH + c + 0.6, 1.3, [1.0, 1.2, 0.8], 20)
            } else {
                toadstool(cfg, hx + a, hy + b, PH + c, 1.2, 1.4, Some(0.5), None, 32)
            }
        })
        .collect::<Vec<_>>();
    yard.extend(bin);
    yard.extend([heap]);
    yard.extend(scraps);
    yard.extend([
        tool(cfg, "spade", v(hx + 1.2, hy + 0.4, PH + 4.2), v(hx + 3.6, hy + 1.6, PH + 19.0), 0.0),
        glow_lamp(cfg, 10.6, -12.0, PH, 11.0),
        path(&[[21.8, -8.2], [19.6, -13.0], [15.4, -16.4], [11.0, -19.4]], &mut rng, PH, [1.9, 2.7]),
        fungi(cfg, 33.0, -3.6, PH + 0.2, &mut rng, 4, 1.1, 3.2),
        crystals(cfg, 33.6, 16.8, PH, 6, 9.0, &mut rng, 1.3, 2.4, 26.0),
    ]);
    yard.extend(
        [
            v(52.0, 24.0, 2.4),
            v(60.0, 19.5, 1.9),
            v(135.0, 29.0, 2.4),
            v(142.0, 24.0, 2.0),
            v(-50.0, 30.0, 2.2),
            v(-140.0, 28.0, 2.2),
        ]
        .into_iter()
        .map(|V3([a, z, r])| {
            let p = polar(sx, sy, 10.9, a);
            bracket(cfg, p[0], p[1], z, r, a)
        }),
    );
    let base = union(&[vec![base.clone()], fur, yard].concat());
    // mushroom-cap roof
    let (rc, zr) = (14.6, zs + 14.6 - 10.0);
    let cap = lathe(
        cfg,
        &[
            [0.0, zs],
            [10.0, zs],
            [rc, zr],
            [rc, zr + 1.2],
            [rc * 0.95, zr + 4.0],
            [rc * 0.82, zr + 7.2],
            [rc * 0.6, zr + 10.0],
            [rc * 0.34, zr + 11.9],
            [rc * 0.12, zr + 12.8],
            [0.0, zr + 13.0],
        ],
        sx,
        sy,
        0.0,
        128,
    );
    let gills = if !cfg.fdm {
        (0..40)
            .map(|k| {
                &turn(&bx(-0.3, 0.3, -rc - 1.0, -10.6, zs - 1.0, zr + 0.6), sx, sy, (360 * k) as f64 / 40.0)
                    .translate(0.0, 0.0, 0.0)
                    ^ &lathe(
                        cfg,
                        &[[9.0, zs - 2.0], [rc + 1.0, zr - 0.6 + 0.6], [rc + 1.0, zr + 0.8], [9.0, zs + 0.4]],
                        sx,
                        sy,
                        0.0,
                        64,
                    )
            })
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let mut dots = Vec::new();
    for [a, q] in
        (0..12).map(|k| [rng.uniform(0.0, 30.0) + (30 * k) as f64, [0.93, 0.7, 0.8, 0.45][(k % 4) as usize]]).collect::<Vec<_>>()
    {
        let z = zr + interp(q, &[0.12, 0.34, 0.6, 0.82, 0.95], &[12.8, 11.9, 10.0, 7.2, 4.0]);
        dots.push({
            let p = polar(sx, sy, rc * q, a);
            ball(cfg, p[0], p[1], z - 0.2, rng.uniform(1.1, 2.0), [1.0, 1.0, 0.75], 20)
        });
    }
    let vent = vec![lathe(cfg, &[[0.0, 0.0], [1.9, 0.0], [1.5, 3.0], [2.4, 3.9], [2.4, 4.8], [0.0, 6.4]], sx, sy, zr + 12.4, 32)];
    let lim = bx(-37.9, 37.9, -25.2, 25.2, 0.0, 200.0);
    let roof = &union(&[vec![diff(&cap, &gills)], dots, vent, vec![seat_plug(cfg, sx, sy, r1, zs, 180.0, 5.4)]].concat()) ^ &lim;
    Ok(Built { pieces: vec![("base", &base ^ &lim), ("shed_roof", roof)], info: Vec::new() })
}

/// Raked growing bed: lumpy mulch in long furrows.
fn soil(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64, seed: i64) -> Manifold {
    let n1 = Noise3::new(2.4, seed as u64);
    let fn_ = move |V3([gx, gy, gz]): V3| {
        let h = z1 + 0.45 * n1.at(v(gx, gy, 0.0 * gx + 0.0 * gy)) + 0.45 * ((gy - y0) * 2.0 * PI / 3.2).cos();
        return (gz - h) * 0.7;
    };
    &rock(cfg, &[add(Func(fn_, v(x0, y0, z0 - 1.0), v(x1, y1, z1 + 1.2)), 0.0)], 0.35) ^ &bx(x0, x1, y0, y1, z0, z1 + 5.0)
}

/// Bed block faced with dry-laid stones on the given sides.
fn drystone(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64, rng: &mut Rng, sides: &[&'static str]) -> Manifold {
    let (w, d) = (x1 - x0, y1 - y0);
    let mut m = vec![bx(x0, x1, y0, y1, z0, z1)];
    for f in sides.iter().copied() {
        let t = stone_texture(
            face_len(f, w, d),
            z0,
            z1,
            rng,
            0,
            cfg.choose([2.4, 3.2], [3.4, 4.2]),
            cfg.choose([3.2, 6.5], [5.0, 9.0]),
            cfg.pick(0.35, 0.7),
            cfg.choose([0.25, 0.7], [0.3, 0.5]),
            false,
            2.8,
        );
        m.push(on_face(&t, f, w, d).translate((x0 + x1) / 2.0, (y0 + y1) / 2.0, 0.0));
    }
    union(&m)
}

/// Long-handled tool from its head at a to the end of the haft at b.
fn tool(cfg: &Cfg, kind: &'static str, a: V3, b: V3, _ang: f64) -> Manifold {
    let r = cfg.pick(0.5, 0.6);
    let (a, b) = (a, b);
    let mut out = vec![rod(a, b, r, 12), ball(cfg, b[0], b[1], b[2], r * 1.25, [1.0, 1.0, 1.0], 12)];
    let V3([x, y, z]) = a;
    if kind == "rake" {
        out.push(bx(x - 2.4, x + 2.4, y - 0.6, y + 0.6, z - 0.2, z + 1.0));
        out.extend([0.0, 1.9, 3.8].into_iter().map(|q| bx(x - 2.4 + q, x - 1.4 + q, y - 1.5, y + 0.5, z - 0.2, z + 0.9)));
    } else if kind == "hoe" {
        out.push(hull(&[
            bx(x - 0.8, x + 0.8, y - 0.6, y + 0.6, z + 0.6, z + 1.8),
            bx(x - 1.7, x + 1.7, y - 2.6, y - 1.6, z - 0.3, z + 0.7),
        ]));
    } else {
        out.push(hull(&[
            bx(x - 1.6, x + 1.6, y - 0.5, y + 0.5, z + 0.8, z + 4.0),
            bx(x - 0.8, x + 0.8, y - 0.5, y + 0.5, z - 0.4, z + 5.4),
        ]));
    }
    union(&out)
}

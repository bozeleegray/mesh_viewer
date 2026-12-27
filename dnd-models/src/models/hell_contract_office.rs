//! Contract Archive (#242), 2x2. Pieces: base, roof.
use crate::geom::{v, V3};
use crate::kits::infernal::{
    chained_figure, glyph, hip_cover, hook, horn, horned_mask, horned_skull, inner, mark, outer, shell, soul_face, tip, torch,
    wraith, PH,
};
use crate::kits::underdark::{ball, frustum, inset, lathe, turn};
use crate::kits::village::{bx, chain, cyl, cyl_x, cyl_y, diff, hull_points, rod, union};
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(242);
    let zw = 50.0;
    let r = [-22.2, 22.2, -22.2, 22.3];
    // (-19.2, 19.2, -19.2, 19.3)
    let inn = inset(r, 3.0);
    let lim = bx(-25.2, 25.2, -25.2, 25.2, 0.0, 200.0);
    // door axis, vault axis
    let (du, vx) = (-3.0, 10.6);
    let nb = |u_: f64, z0: f64, w: f64, h: f64| pointed_shape(cfg, u_, z0, w, h, -9.0, 9.0, 2.0, None);
    let clear = vec![
        ("front", vec![bx(9.2, 19.0, -9.0, 9.0, 9.4, 38.0)]),
        ("back", vec![bx(-vx - 9.6, -vx + 9.6, -9.0, 9.0, 0.0, 23.0), nb(11.0, 5.0, 10.0, 20.0)]),
        ("left", vec![nb(-11.4, 6.0, 10.4, 21.0), nb(11.4, 6.0, 10.4, 21.0), bx(-4.6, 4.6, -9.0, 9.0, 13.0, 38.5)]),
    ];
    let wins = vec![
        ("front", -16.6, 21.0, 3.4, 13.0),
        ("back", -vx, 27.0, 4.0, 12.0),
        ("right", -10.6, 21.0, 4.0, 14.0),
        ("right", 10.6, 21.0, 4.0, 14.0),
    ];
    let [m, cut, mut ins] = shell(
        cfg,
        r,
        zw,
        &mut rng,
        [du, 15.0, 33.0],
        &wins,
        &[],
        &clear,
        &[("right", 0.0, 42.0), ("right", 19.6, 30.0), ("right", -19.6, 30.0)],
        2.0,
        [25.2, 25.2],
        0xeee7d8951cde,
    );
    let mut add: Vec<Manifold> = Vec::new();
    // signatories in chains on the blind walls, each in a pointed niche
    for (f, u_) in [("left", -11.4), ("left", 11.4), ("back", 11.0)] {
        let fr = diff(
            &union(&[
                pointed_shape(cfg, u_, 4.6, 10.0, 20.4, -1.5, 0.5, 1.2, None),
                pointed_shape(cfg, u_, 4.6, 10.0, 20.4, -0.9, 0.5, 2.4, None),
            ]),
            &[pointed_shape(cfg, u_, 5.8, 10.0, 19.2, -9.0, 9.0, 0.0, None)],
        );
        add.push(outer(&union(&[fr, chained_figure(cfg, if u_ > 0.0 { 1 } else { 2 }).translate(u_, 0.1, 5.7)]), f, r));
        add.push(outer(
            &union(&[
                hull_points(&{
                    let mut list = Vec::new();
                    for s in [-1.0, 1.0] {
                        for [a, y, z] in [[3.4, 0.3, 19.4], [3.4, -0.9, 19.4], [0.6, 0.3, 22.6], [0.6, -0.9, 22.6]] {
                            list.push(v(u_ + s * a, y, z));
                        }
                    }
                    list
                }),
                glyph(cfg, 6, 2.4, 2.4, -1.4, -0.4, None).translate(u_, 0.0, 19.6),
            ]),
            f,
            r,
        ));
    }
    add.extend([
        outer(&contract_relief(cfg, 7.6, 24.0, 0.0).translate(14.1, 0.0, 12.0), "front", r),
        outer(&contract_relief(cfg, 7.0, 21.0, 0.0).translate(0.0, 0.0, 15.6), "left", r),
    ]);
    ins.push(outer(&horned_mask(cfg, 0.86).translate(du, -1.2, PH + 35.6), "front", r));
    // letter box: a mask with an open mouth under the front window
    add.push(outer(
        &union(&[
            horned_mask(cfg, 0.8).translate(-17.4, -0.2, 12.6),
            bx(-20.4, -14.4, -1.0, 0.4, 4.0, 7.2),
            bx(-19.6, -15.2, -1.7, 0.4, 5.0, 6.2),
        ]),
        "front",
        r,
    ));
    // strong room: riveted plates over the vault, chained shut
    let mut sr = [
        vec![bx(-vx - 9.0, -vx + 9.0, -1.0, 0.4, PH - 0.3, 22.0)],
        [-8.1, 0.0, 8.1].into_iter().map(|a| bx(-vx + a - 0.9, -vx + a + 0.9, -1.7, 0.4, PH - 0.3, 22.0)).collect::<Vec<_>>(),
        [PH, 11.0, 20.4].into_iter().map(|z| bx(-vx - 9.0, -vx + 9.0, -1.7, 0.4, z, z + 1.8)).collect::<Vec<_>>(),
    ]
    .concat();
    for a in [-8.1, -4.0, 0.0, 4.0, 8.1] {
        for z in [PH, 11.0, 20.4] {
            sr.push(ball(cfg, -vx + a, -1.7, z + 0.9, 0.7, [1.0, 1.0, 1.0], 10));
        }
    }
    for a in [-8.1, 8.1] {
        for z in [7.4, 16.6] {
            sr.push(ball(cfg, -vx + a, -1.7, z, 0.7, [1.0, 1.0, 1.0], 10));
        }
    }
    sr.extend([
        hull_points(&{
            let mut list = Vec::new();
            for s in [-1.0, 1.0] {
                for [y, z] in [[0.0, 9.4], [-2.4, 9.4], [0.0, 14.4], [-2.4, 14.4]] {
                    list.push(v(-vx + s * 2.6, y, z));
                }
            }
            list
        }),
        cyl_y(-vx, 12.4, 0.95, -2.9, 0.0, 14),
        hull_points(&{
            let mut list = Vec::new();
            for y in [-2.9, 0.0] {
                for [a, z] in [[-0.35, 12.0], [0.35, 12.0], [-0.75, 10.0], [0.75, 10.0]] {
                    list.push(v(-vx + a, y, z));
                }
            }
            list
        }),
    ]);
    for s in [-1.0, 1.0] {
        sr.push(chain(&[v(-vx + s * 1.7, -1.5, 14.0), v(-vx + s * 1.7, -1.5, 16.0), v(-vx, -1.5, 17.4)], &[0.75], 12));
    }
    for [s, t] in [[-1.0, 1.0], [1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]] {
        let n = 6;
        for k in 0..(n + 1) as usize {
            sr.push(ball(
                cfg,
                -vx + s * (2.4 + 5.6 * k as f64 / n as f64),
                -1.5,
                12.0 + t * (1.6 + 6.4 * k as f64 / n as f64),
                0.95,
                if k % 2 != 0 { [1.15, 0.8, 0.7] } else { [0.8, 0.8, 1.1] },
                12,
            ));
        }
    }
    add.push(outer(&union(&sr), "back", r));
    for (f, q) in [
        ("right", [-10.6, 10.0, 1.0, 1.0, 4.0]),
        ("right", [10.6, 10.0, 2.0, 1.0, -5.0]),
        ("back", [11.0, 32.0, 1.0, 1.0, 0.0]),
        ("left", [-11.4, 33.4, 0.0, 0.95, -6.0]),
        ("left", [11.4, 33.4, 0.0, 0.95, 6.0]),
        ("front", [14.1, 7.0, 0.0, 0.8, 0.0]),
    ] {
        add.push(outer(&soul_face(cfg, q[0], q[1], q[2] as i64, q[3], q[4]), f, r));
    }
    // interior
    let ztop = zw - 4.8;
    // rolls that found no hole
    for [a, b, q, k] in [
        [-16.8, -14.6, 8.0_f64, 4.4],
        [-16.6, -8.0, -12.0, 5.6],
        [-17.2, -1.4, 20.0, 4.8],
        [-16.6, 6.2, 4.0, 5.4],
        [-16.8, 12.6, -18.0, 5.0],
        [-9.4, 16.8, 80.0, 5.2],
        [-2.6, 17.0, 100.0, 4.6],
    ] {
        let v_ = [0.5 * k * q.to_radians().sin(), 0.5 * k * q.to_radians().cos()];
        ins.push(rod(v(a - v_[0], b - v_[1], ztop + 0.9), v(a + v_[0], b + v_[1], ztop + 0.9), 1.05, 16));
    }
    ins.extend([
        inner(&scroll_case(cfg, 33.0, ztop, &mut rng, PH, 4.1, None).translate(-1.0, 0.0, 0.0), "left", inn),
        inner(&scroll_case(cfg, 15.6, ztop, &mut rng, PH + 26.0, 4.1, Some(3.0)).translate(-6.6, 0.0, 0.0), "back", inn),
    ]);
    ins.extend([
        clerk_desk(cfg, &mut rng).translate(-4.4, 8.4, PH),
        ladder(cfg, [-14.0, -16.9, PH - 0.2], [-15.0, -16.9, PH + 34.0], 4.4),
    ]);
    ins.push(inner(&vault_door(cfg, 6.4).translate(vx - 0.2, 0.0, PH + 9.6), "back", inn));
    ins.extend([
        inner(&bench(cfg, 18.0).translate(5.0, 0.0, PH), "right", inn),
        queue_rail(cfg, &[[11.9, -13.0], [11.9, -8.2], [11.9, -3.4], [11.9, 1.4]], PH),
    ]);
    ins.push(wraith(cfg, 16.6, -1.6, -90.0, 1.0, PH, 0.72));
    // notices over the bench, a torch, faces between the vault and the window
    ins.push(inner(
        &union(
            &[
                vec![bx(-6.0, 6.0, -0.8, 0.5, PH + 13.6, PH + 18.0)],
                [-4.0, 0.0, 4.0]
                    .into_iter()
                    .map(|u_| bx(u_ - 1.4, u_ + 1.4, -1.5, 0.3, PH + 14.2, PH + 17.4))
                    .collect::<Vec<_>>(),
                [(2, -4.0), (7, 0.0), (12, 4.0)]
                    .into_iter()
                    .map(|(k, u_)| glyph(cfg, k, 1.9, 2.2, -2.1, -1.0, Some(cfg.pick(0.62, 0.95))).translate(u_, 0.0, PH + 14.7))
                    .collect::<Vec<_>>(),
            ]
            .concat(),
        )
        .translate(5.0, 0.0, 0.0),
        "right",
        inn,
    ));
    for (f, u_) in [("right", 0.0), ("front", -9.0)] {
        ins.push(inner(&torch(cfg, PH + 25.0).translate(u_, 0.0, 0.0), f, inn));
    }
    for (f, q) in [
        ("right", [-14.6, 12.0, 0.0, 0.9, 5.0]),
        ("right", [0.0, 37.0, 0.0, 0.9, 0.0]),
        ("front", [-13.6, 14.0, 1.0, 0.8, 4.0]),
        ("front", [-12.0, 38.0, 0.0, 0.9, -5.0]),
        ("front", [15.0, 26.0, 0.0, 0.85, 4.0]),
    ] {
        ins.push(inner(&soul_face(cfg, q[0], q[1], q[2] as i64, q[3], q[4]), f, inn));
    }
    // umbrella-stand of rejected scrolls by the door
    ins.push(lathe(
        cfg,
        &[[0.0, -0.3], [2.0, -0.3], [2.4, 3.0], [2.4, 4.4], [1.5, 4.4], [1.5, 3.6], [0.0, 3.6]],
        11.0,
        -17.2,
        PH,
        22,
    ));
    for [a, b, h] in [[1.1, 0.2, 8.6], [-0.9, 0.8, 9.6], [-0.1, -1.1, 7.6]] {
        ins.push(rod(v(11.0 + a * 0.4, -17.2 + b * 0.4, PH + 2.6), v(11.0 + a, -17.2 + b, PH + h), 0.8, 12));
    }
    let base = &union(&[vec![diff(&union(&[m, add].concat()), &cut)], ins].concat()) ^ &lim;
    // roof: steep hip under a great balance
    let yc = (r[2] + r[3]) / 2.0;
    let rd = [-3.0, 3.0, yc - 3.0, yc + 3.0];
    let [roof, core] = hip_cover(cfg, r, inn, zw, 24.0, rd, &mut rng, 6, 1.7, 1.7, [vec![0.0], vec![yc]]);
    let zt = zw + 27.0;
    let mut x = vec![
        frustum(&[-3.9, 3.9, yc - 3.9, yc + 3.9], zt - 2.2, &[-3.9, 3.9, yc - 3.9, yc + 3.9], zt - 0.4),
        frustum(&[-3.9, 3.9, yc - 3.9, yc + 3.9], zt - 0.41, &[-2.4, 2.4, yc - 2.4, yc + 2.4], zt + 1.6),
    ];
    for k in 0..4 {
        x.push(
            turn(
                &horn(cfg, &[v(0.0, -3.2, zt - 1.4), v(0.0, -4.8, zt + 0.4), v(0.0, -4.6, zt + 4.0)], 1.1, tip(cfg), 0, 12, 1.0),
                0.0,
                0.0,
                90.0 * k as f64 + 45.0,
            )
            .translate(0.0, yc, 0.0),
        );
    }
    x.push(balance(cfg, 13.0, 9.6, 0.35).translate(0.0, yc, zt + 1.4));
    // dormers with a hanging seal
    for k in 0..4 {
        let g = diff(
            &union(&[
                pointed_shape(cfg, 0.0, zw + 5.0, 6.4, 10.4, -18.2, -5.0, 1.3, None),
                hull_points(&{
                    let mut list = Vec::new();
                    for q in [-5.0, 5.0] {
                        for [y, z] in [[-18.7, zw + 4.4], [-18.7, zw + 5.8], [-8.0, zw + 4.4], [-8.0, zw + 5.8]] {
                            list.push(v(q, y, z));
                        }
                    }
                    list
                }),
            ]),
            &[pointed_shape(cfg, 0.0, zw + 5.9, 6.0, 9.2, -30.0, -17.0, 0.0, None)],
        );
        let g = union(
            &[
                vec![
                    g,
                    if k % 2 != 0 {
                        soul_face(cfg, 0.0, zw + 10.0, 0, 0.8, 0.0).translate(0.0, -17.2, 0.0)
                    } else {
                        mark(cfg, k / 2 * 2 + 1, 2.0, -18.2, -16.8, false, None).translate(0.0, 0.0, zw + 9.4)
                    },
                ],
                [-1.0, 1.0]
                    .into_iter()
                    .map(|q| {
                        hook(
                            cfg,
                            &[v(q * 3.6, -16.6, zw + 11.0), v(q * 6.6, -17.4, zw + 12.0), v(q * 5.4, -17.0, zw + 16.4)],
                            1.15,
                            tip(cfg),
                            9,
                            12,
                        )
                    })
                    .collect::<Vec<_>>(),
            ]
            .concat(),
        );
        x.push(turn(&g, 0.0, 0.0, 90.0 * k as f64).translate(0.0, yc, 0.0));
    }
    let roof = &diff(&union(&[vec![roof], x].concat()), &[core]) ^ &(&lim ^ &bx(-99.0, 99.0, -99.0, 99.0, zw - 1.7, 200.0));
    Ok(Built { pieces: vec![("base", base), ("roof", roof)], info: Vec::new() })
}

/// Unrolled contract hung on a face: rollers at the head and foot, lines of letters, a wax seal with ribbons; foot at z = 0.
fn contract_relief(cfg: &Cfg, w: f64, h: f64, y: f64) -> Manifold {
    let mut m = vec![hull_points(&{
        let mut list = Vec::new();
        for s in [-1.0, 1.0] {
            for [a, z] in [[0.4, 0.6], [-0.9, 0.6], [0.4, h - 0.6], [-0.9, h - 0.6]] {
                list.push(v(s * w / 2.0, y + a, z));
            }
        }
        list
    })];
    for z in [0.6, h - 0.6] {
        m.push(cyl_x(y - 0.7, z, 1.15, -w / 2.0 - 0.7, w / 2.0 + 0.7, 18));
    }
    for s in [-1.0, 1.0] {
        for z in [0.6, h - 0.6] {
            m.push(ball(cfg, s * (w / 2.0 + 0.9), y - 0.7, z, 0.95, [1.0, 1.0, 1.0], 12));
        }
    }
    let g = cfg.pick(2.0, 2.6);
    let lw = cfg.pick(0.62, 1.0);
    let n = (((w - 1.2) / (g + 0.5)) as i64).max(2);
    let (mut z, mut k) = (h - 2.6 - g, 0.0);
    while z > 5.6 {
        for i in 0..if z > 9.0 { n } else { n - 1 } {
            m.push(glyph(cfg, (k + 5.0 * i as f64) as usize, g - 0.1, g, y - 1.45, y - 0.5, Some(lw)).translate(
                (i as f64 - (n as f64 - 1.0) / 2.0) * (w - 1.0) / n as f64,
                0.0,
                z,
            ));
        }
        z -= g + 0.75;
        k += 3.0;
    }
    m.extend([cyl_y(w * 0.2, 3.6, 2.0, y - 1.8, y, 20), cyl_y(w * 0.2, 3.6, 1.15, y - 2.3, y, 6)]);
    for s in [-1.0, 1.0] {
        m.push(hull_points(&{
            let mut list = Vec::new();
            for b in [-1.3, 0.0] {
                for [a, c] in [[-0.6, 3.0], [0.6, 3.0], [s * 0.7 - 0.6, -1.0], [s * 0.7 + 0.6, -0.4]] {
                    list.push(v(w * 0.2 + s * 0.4 + a, y + b, c));
                }
            }
            list
        }));
    }
    union(&m)
}

/// Pigeonhole case against an inner wall (face-local), L long, from the floor to z1: pointed holes full of rolled contracts,
/// some with a hanging seal, on a plinth with claw feet, under a cornice.
fn scroll_case(cfg: &Cfg, l: f64, z1: f64, rng: &mut Rng, z0: f64, dep: f64, cols: Option<f64>) -> Manifold {
    let n = cols.unwrap_or((((l - 1.0) / cfg.pick(5.0, 5.6)).round_ties_even() as i64).max(2) as f64);
    let p = (l - 1.0) / n;
    let k = (((z1 - z0 - 4.6) / cfg.pick(5.2, 5.8)) as i64).max(2);
    let q = (z1 - z0 - 4.6) / k as f64;
    let t = cfg.pick(0.9, 1.2);
    let (mut m, mut cut, mut roll) = (Vec::new(), Vec::new(), Vec::new());
    m.extend([
        bx(-l / 2.0, l / 2.0, -dep, 0.4, z0 - 0.3, z1 - 1.2),
        hull_points(&{
            let mut list = Vec::new();
            for s in [-1.0, 1.0] {
                for [a, y, z] in [
                    [l / 2.0, -dep - 0.4, z0 - 0.3],
                    [l / 2.0, 0.4, z0 - 0.3],
                    [l / 2.0, -dep - 0.4, z0 + 1.2],
                    [l / 2.0, 0.4, z0 + 1.2],
                    [l / 2.0, -dep, z0 + 2.0],
                    [l / 2.0, 0.4, z0 + 2.0],
                ] {
                    list.push(v(s * a, y, z));
                }
            }
            list
        }),
    ]);
    // hung over something: a 45-degree corbel
    if z0 > PH {
        m.push(hull_points(&{
            let mut list = Vec::new();
            for s in [-1.0, 1.0] {
                for [y, z] in [[-dep - 0.4, z0], [0.4, z0], [-0.2, z0 - dep - 0.5], [0.4, z0 - dep - 0.5]] {
                    list.push(v(s * l / 2.0, y, z));
                }
            }
            list
        }));
    }
    m.push(hull_points(&{
        let mut list = Vec::new();
        for s in [-1.0, 1.0] {
            for [y, z] in
                [[-dep, z1 - 2.4], [0.4, z1 - 2.4], [-dep - 0.8, z1 - 1.6], [0.4, z1 - 1.6], [-dep - 0.8, z1], [0.4, z1]]
            {
                list.push(v(s * l / 2.0, y, z));
            }
        }
        list
    }));
    let h = q - t;
    let w = p - t;
    for i in 0..n as i64 {
        for j in 0..k {
            let (x, z) = (-l / 2.0 + 0.5 + p * (i as f64 + 0.5), z0 + 2.4 + q * j as f64);
            cut.push(hull_points(&{
                let mut list = Vec::new();
                for y in [-dep - 2.0, -1.2] {
                    for [a, b] in [[-w / 2.0, 0.0], [w / 2.0, 0.0], [w / 2.0, h - w * 0.42], [-w / 2.0, h - w * 0.42], [0.0, h]] {
                        list.push(v(x + a, y, z + b));
                    }
                }
                list
            }));
            let c = rng.unit();
            let f = |rng: &mut Rng| -dep - rng.uniform(-0.7, 0.9);
            if c < 0.09 && !cfg.fdm {
                continue;
            }
            if cfg.fdm {
                roll.push(cyl_y(x, z + w * 0.42, w * 0.46, f(rng), 0.0, 18));
            } else {
                // ledgers on edge
                if c < 0.24 {
                    let b = w / 3.0;
                    for g in 0..3 {
                        roll.push(bx(
                            x - w / 2.0 + b * g as f64 + 0.06,
                            x - w / 2.0 + b * (g as f64 + 1.0) - 0.06,
                            -dep + rng.uniform(0.1, 0.9),
                            0.0,
                            z - 0.1,
                            z + h * rng.uniform(0.55, 0.72),
                        ));
                    }
                } else {
                    let r = w * 0.245;
                    for [a, b] in [[-0.25, r], [0.25, r], [0.0, r * 2.72]] {
                        roll.push(cyl_y(x + a * w, z + b, r + 0.06, f(rng), 0.0, 14));
                    }
                    // a seal on its ribbon
                    if c > 0.7 {
                        let y = -dep - 0.4;
                        roll.push(cyl_y(x, z + r * 0.4, 0.85, y - 0.6, y + 0.9, 14));
                    }
                }
            }
        }
    }
    let mut m = [vec![diff(&union(&m), &cut)], roll].concat();
    for i in 0..(n + 1.0) as i64 {
        if 0 < i && (i as f64) < n {
            m.push(ball(cfg, -l / 2.0 + 0.5 + p * i as f64, -dep - 0.8, z1 - 0.8, 0.62, [1.0, 1.0, 1.0], 10));
        }
    }
    union(&m)
}

/// Pair of scales h tall, arms a long, foot at z = 0: a heap of coins outweighs a skull. stout: added to every radius, for a
/// balance that stands in the open.
fn balance(cfg: &Cfg, h: f64, a: f64, stout: f64) -> Manifold {
    let r = cfg.pick(0.5, 0.65) + stout;
    let mut m = vec![
        lathe(
            cfg,
            &[
                [0.0, -0.3],
                [1.9 + stout, -0.3],
                [1.9 + stout, 0.5],
                [0.9 + stout, 1.2],
                [0.62 + stout, 2.0],
                [0.62 + stout, h - 0.6],
                [0.0, h - 0.6],
            ],
            0.0,
            0.0,
            0.0,
            24,
        ),
        ball(cfg, 0.0, 0.0, h, 0.95 + stout, [1.0, 1.0, 1.0], 14),
    ];
    for i in [-1.0, 1.0] {
        m.push(horn(
            cfg,
            &[v(i * 0.4, 0.0, h + 0.4), v(i * 1.0, 0.0, h + 1.1), v(i * 0.7, 0.0, h + 2.1)],
            0.5,
            cfg.pick(0.4, 0.52),
            0,
            10,
            1.0,
        ));
    }
    for [i, dz] in [[-1.0, -0.7], [1.0, 0.7]] {
        let (x, z) = (i * a, h + dz);
        let zp = z - h * 0.52;
        m.extend([
            chain(&[v(0.0, 0.0, h), v(i * a * 0.5, 0.0, h + dz * 0.5 + 0.35), v(x, 0.0, z)], &[r + 0.15, r + 0.05, r], 10),
            ball(cfg, x, 0.0, z, r + 0.2, [1.0, 1.0, 1.0], 10),
        ]);
        let w = a * 0.46;
        for t in [0.5, 2.6, 4.7] {
            m.push(rod(v(x, 0.0, z), v(x + w * f64::cos(t), w * f64::sin(t), zp + 0.3), cfg.pick(0.36, 0.52) + 0.6 * stout, 8));
        }
        m.push(lathe(cfg, &[[0.0, -0.9], [w * 0.4, -0.9], [w + 0.45, 0.0], [w + 0.45, 0.7], [0.0, 0.7]], x, 0.0, zp, 20));
        if i < 0.0 {
            m.push(ball(cfg, x, 0.0, zp + 0.8, w * 0.72, [1.0, 1.0, 0.7], 12));
        } else {
            m.push(horned_skull(cfg, x, 0.1, zp + 0.5, w * 0.62, 0.0, false));
        }
    }
    union(&m)
}

/// The tall desk: 18 x 7 mm, 15 mm high, its front (-y) hung with an iron mark; on it a balance, a wax pot, seals, a contract
/// unrolled over the front edge and a stack of signed ones. A step and a high-backed seat behind it. Foot at z = 0.
fn clerk_desk(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (w, d_, h) = (9.0, 3.4, 15.0);
    let mut m = vec![
        frustum(&[-w, w, -d_ - 0.5, d_], -0.3, &[-w, w, -d_ - 0.5, d_], 1.0),
        frustum(&[-w, w, -d_ - 0.5, d_], 0.99, &[-w + 0.8, w - 0.8, -d_ + 0.3, d_], 1.8),
        bx(-w + 0.8, w - 0.8, -d_ + 0.3, d_, 1.5, h - 1.5),
        frustum(&[-w + 0.8, w - 0.8, -d_ + 0.3, d_], h - 2.7, &[-w - 0.2, w + 0.2, -d_ - 0.7, d_ + 0.4], h - 1.6),
        bx(-w - 0.2, w + 0.2, -d_ - 0.7, d_ + 0.4, h - 1.61, h),
    ];
    let y = -d_ + 0.3;
    // sunk panels with letters
    for [u_, q] in [[-5.4, 2.6], [5.4, 2.6]] {
        m[2] = diff(&m[2], &[bx(u_ - q, u_ + q, y - 1.0, y + 0.6, 3.0, 11.0)]);
        for (k, z) in [(if u_ < 0.0 { 1 } else { 4 }, 7.6), (if u_ < 0.0 { 6 } else { 9 }, 3.5)] {
            m.push(glyph(cfg, k, 3.0, 3.0, y - 0.1, y + 0.8, Some(cfg.pick(0.8, 1.1))).translate(u_, 0.0, z));
        }
    }
    m.extend([
        mark(cfg, 1, 2.3, y - 0.8, y + 0.3, true, None).translate(0.0, 0.0, 8.6),
        hook(cfg, &[v(0.0, y + 0.2, 5.8), v(0.0, y - 1.4, 5.4), v(0.0, y - 0.9, 2.6)], 0.8, tip(cfg), 7, 10),
    ]);
    for s in [-1.0, 1.0] {
        m.push(horn(
            cfg,
            &[
                v(s * (w - 0.6), y + 0.6, 1.4),
                v(s * (w - 0.4), y - 0.9, 5.0),
                v(s * (w - 0.6), y + 0.1, 10.0),
                v(s * (w - 0.2), y - 1.0, h - 1.4),
            ],
            0.95,
            0.8,
            0,
            12,
            1.0,
        ));
    }
    // contract over the edge
    m.extend([
        bx(-2.4, 2.0, -d_ - 1.3, 0.6, h - 0.1, h + 0.55),
        bx(-2.4, 2.0, -d_ - 1.35, -d_ - 0.5, h - 4.0, h + 0.55),
        cyl_x(-d_ - 1.2, h - 4.1, 0.85, -2.7, 2.3, 14),
        cyl_x(0.8, h + 0.75, 0.85, -2.7, 2.3, 14),
    ]);
    for z in if !cfg.fdm { vec![h - 1.2, h - 2.4] } else { vec![h - 1.9] } {
        m.push(bx(-1.8, 1.4, -d_ - 1.7, -d_ - 1.0, z, z + cfg.pick(0.5, 0.7)));
    }
    if !cfg.fdm {
        for [a, q] in [[1.4, -2.6], [0.6, -1.2]] {
            m.push(bx(-1.8, a, q, q + 0.55, h + 0.2, h + 0.85));
        }
    }
    m.push(balance(cfg, 8.4, 3.9, 0.0).rotate(0.0, 0.0, 8.0).translate(-5.6, 0.2, h));
    // stack of signed contracts, wax pot with a ladle, two seals, a candle
    for i in 0..3 {
        m.push(bx(-1.9, 1.9, -1.4, 1.4, 0.0, 0.95).rotate(0.0, 0.0, rng.uniform(-14.0, 14.0)).translate(
            6.4,
            1.2,
            h - 0.05 + 0.9 * i as f64,
        ));
    }
    m.push(cyl(6.6, 1.1, h + 2.6, 0.95, 0.9, 16));
    m.extend([
        lathe(cfg, &[[0.0, -0.1], [1.0, -0.1], [1.3, 0.8], [1.3, 1.6], [0.75, 1.6], [0.75, 1.1], [0.0, 1.1]], 4.2, -2.0, h, 20),
        rod(v(4.3, -2.0, h + 1.2), v(5.4, -2.6, h + 3.2), cfg.pick(0.42, 0.55), 10),
    ]);
    for [x, q] in [[7.4, -2.5], [3.4, 1.6]] {
        m.push(lathe(
            cfg,
            &[[0.0, -0.1], [0.9, -0.1], [0.9, 0.6], [0.55, 1.0], [0.55, 1.8], [0.85, 2.4], [0.0, 2.9]],
            x,
            q,
            h,
            16,
        ));
    }
    // step and seat
    m.extend([bx(-5.4, 5.4, d_ - 0.1, d_ + 8.0, -0.3, 2.4), bx(-6.4, 6.4, d_ - 0.1, d_ + 8.0, -0.3, 1.2)]);
    let ys = d_ + 5.4;
    m.extend([
        bx(-3.0, 3.0, ys - 2.2, ys + 1.6, 2.2, 9.0),
        bx(-3.4, 3.4, ys - 2.6, ys + 1.6, 8.2, 9.4),
        hull_points(&{
            let mut list = Vec::new();
            for s in [-1.0, 1.0] {
                for q in [ys + 0.4, ys + 2.0] {
                    for [a, z] in [[3.2, 9.0], [3.4, 19.0], [1.2, 23.0]] {
                        list.push(v(s * a, q, z));
                    }
                }
            }
            list
        }),
    ]);
    for s in [-1.0, 1.0] {
        m.push(horn(
            cfg,
            &[v(s * 3.0, ys + 1.2, 18.0), v(s * 4.6, ys + 1.0, 20.0), v(s * 4.0, ys + 1.0, 24.4)],
            1.0,
            tip(cfg),
            0,
            12,
            1.0,
        ));
    }
    m.push(mark(cfg, 2, 1.9, ys - 0.4, ys + 0.8, false, None).translate(0.0, 0.0, 17.6));
    for s in [-1.0, 1.0] {
        m.push(bx(s * 3.0 - 0.7, s * 3.0 + 0.7, ys - 2.4, ys + 1.0, 9.0, 12.0));
    }
    union(&m)
}

/// Ladder w wide between its rails, its middle line from the foot p to the head q.
fn ladder(cfg: &Cfg, p: [f64; 3], q: [f64; 3], w: f64) -> Manifold {
    let (p, q) = (V3(p), V3(q));
    let d = q - p;
    let l = d.len();
    let e = d.cross(v(0.0, 0.0, 1.0));
    let e = e / e.len() * w / 2.0;
    let r = cfg.pick(0.6, 0.7);
    let n = (l / 3.4) as i64;
    let mut m = [-1.0, 1.0].into_iter().map(|s| rod(p + e * s, q + e * s, r + 0.1, 12)).collect::<Vec<_>>();
    for k in 0..n {
        m.push(rod(p + d * (k as f64 + 0.6) / n as f64 - e, p + d * (k as f64 + 0.6) / n as f64 + e, r, 10));
    }
    union(&m)
}

/// Round vault door in its iron frame (face-local, centerd on (0, 0)): stepped plates, twelve bolts, a claw-spoked wheel, two
/// hinges.
fn vault_door(cfg: &Cfg, big_r: f64) -> Manifold {
    let r = cfg.pick(0.6, 0.72);
    let mut m = vec![
        bx(-big_r - 2.2, big_r + 2.2, -1.0, 0.5, -big_r - 2.0, big_r + 2.2),
        cyl_y(0.0, 0.0, big_r + 1.4, -1.8, 0.5, 48),
        cyl_y(0.0, 0.0, big_r, -2.8, 0.5, 48),
        cyl_y(0.0, 0.0, big_r * 0.72, -3.5, 0.5, 40),
    ];
    for s in [-1.0, 1.0] {
        for t in [-1.0, 1.0] {
            m.push(ball(cfg, s * (big_r + 1.2), -1.0, t * (big_r + 1.1), 0.8, [1.0, 1.0, 1.0], 12));
        }
    }
    for k in 0..12 {
        let a = 2.0 * PI * k as f64 / 12.0;
        m.push(ball(cfg, big_r * 0.86 * a.cos(), -2.8, big_r * 0.86 * a.sin(), 0.72, [1.0, 1.0, 1.0], 10));
    }
    for k in 0..5 {
        let a = 2.0 * PI * k as f64 / 5.0 + 0.3;
        let (c, s) = (a.cos(), a.sin());
        m.push(horn(
            cfg,
            &[v(0.4 * c, -4.6, 0.4 * s), v(2.2 * c, -4.8, 2.2 * s), v(big_r * 0.62 * c, -4.8, big_r * 0.62 * s)],
            r + 0.1,
            r,
            0,
            10,
            1.0,
        ));
        m.push(ball(cfg, big_r * 0.62 * c, -4.8, big_r * 0.62 * s, 0.95, [1.0, 1.0, 1.0], 12));
    }
    m.extend([cyl_y(0.0, 0.0, 1.5, -5.4, -3.0, 20), cyl_y(0.0, 0.0, 2.2, -4.0, -3.0, 20)]);
    for z in [-big_r * 0.42, big_r * 0.42] {
        m.push(bx(-big_r - 2.4, -big_r * 0.45, -3.3, 0.5, z - 0.9, z + 0.9));
    }
    for z in [-big_r * 0.42, big_r * 0.42] {
        m.push(cyl(-big_r - 1.4, -1.6, z - 1.7, 1.2, 3.4, 16));
    }
    union(&m)
}

/// Waiting bench against a wall (face-local): plank seat on claw feet under a studded back board.
fn bench(cfg: &Cfg, l: f64) -> Manifold {
    let mut m = vec![
        bx(-l / 2.0, l / 2.0, -4.2, 0.4, 4.4, 5.8),
        bx(-l / 2.0, l / 2.0, -0.8, 0.4, 5.6, 11.0),
        cyl_x(-0.5, 11.0, 0.95, -l / 2.0, l / 2.0, 14),
    ];
    for u_ in [-l / 2.0 + 1.6, 0.0, l / 2.0 - 1.6] {
        m.extend([
            hull_points(&{
                let mut list = Vec::new();
                for a in [-0.8, 0.8] {
                    for [y, z] in [[0.4, -0.3], [-2.6, -0.3], [-4.0, 4.6], [0.4, 4.6]] {
                        list.push(v(u_ + a, y, z));
                    }
                }
                list
            }),
            ball(cfg, u_, -2.9, 0.4, 1.0, [1.1, 1.2, 0.8], 12),
            ball(cfg, u_, -0.8, 8.4, 0.75, [1.0, 1.0, 1.0], 10),
        ]);
    }
    union(&m)
}

/// Rail on turned posts along pts: horned finials, an iron bar at hand height and a chain-look bar below it.
fn queue_rail(cfg: &Cfg, pts: &[[f64; 2]], z: f64) -> Manifold {
    let r = cfg.pick(0.55, 0.66);
    let mut m: Vec<Manifold> = Vec::new();
    for [x, y] in pts.iter().copied() {
        m.extend([
            lathe(
                cfg,
                &[[0.0, -0.3], [1.5, -0.3], [1.5, 0.5], [0.8, 1.2], [0.7, 7.6], [1.1, 8.1], [1.1, 8.9], [0.0, 8.9]],
                x,
                y,
                z,
                18,
            ),
            horned_skull(cfg, x, y, z + 8.8, cfg.pick(1.15, 1.35), 0.0, false),
        ]);
    }
    for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
        m.extend([
            rod(v(a[0], a[1], z + 7.6), v(b[0], b[1], z + 7.6), r, 12),
            rod(v(a[0], a[1], z + 4.0), v(b[0], b[1], z + 4.0), r, 12),
        ]);
        let n = (((a[0] - b[0]).hypot(a[1] - b[1]) / 1.7) as i64).max(2);
        for k in 0..n {
            m.push(ball(
                cfg,
                a[0] + (b[0] - a[0]) * (k as f64 + 0.5) / n as f64,
                a[1] + (b[1] - a[1]) * (k as f64 + 0.5) / n as f64,
                z + 4.0,
                r + 0.22,
                [1.0, 1.0, 1.0],
                10,
            ));
        }
    }
    union(&m)
}
